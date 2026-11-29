//! The parts: a source of chunks, steps over them, and the end that writes a class's rows.

use crate::chunk::{CHUNK, Chunk, WORDS};
use crate::rowprog::{BATCH, Bind, Read, RowProg, Rows, Src};
use rerail_blocks::relation::Relation;

/// What makes a class's chunks: its first step.
pub trait Source<const S: usize> {
    type Setup<'a>;
    /// Each chunk it makes, given to `next`.
    fn each<N: FnMut(&mut Chunk<S>)>(s: &Self::Setup<'_>, c: &mut Chunk<S>, next: &mut N);
}

/// A step over a chunk: what it makes from the chunk's live rows given to `next` (the chunk itself, for a test).
pub trait Step<const S: usize> {
    type Setup<'a>;
    fn run<N: FnMut(&mut Chunk<S>)>(s: &Self::Setup<'_>, c: &mut Chunk<S>, next: &mut N);
    /// Its source done: what it holds back given to `next` (a probe's chunk of matches not yet full).
    #[inline(always)]
    fn end<N: FnMut(&mut Chunk<S>)>(_s: &Self::Setup<'_>, _next: &mut N) {}
}

/// A relation's rows, its dead rows not live, through its row program (`prog`, its columns `cols` of the relation):
/// a chunk of its columns read where they lie, its tests and operations over them, its binds into their slots.
pub struct Scan;
pub struct ScanSetup<'a> {
    pub rel: &'a Relation,
    pub cols: Vec<usize>,
    pub prog: RowProg,
    /// Its plain binds, each `(relation column, slot)`, read straight into their slots (`RowProg::is_plain`).
    plain: Option<Vec<(usize, usize)>>,
    /// A chunk of its columns, a column of `CHUNK` each, where its program is not plain.
    scratch: core::cell::RefCell<Vec<i64>>,
    /// Its rows (the first), and each passed count (`RowProg::filter`).
    pub passed: core::cell::RefCell<Vec<u64>>,
}

impl<'a> ScanSetup<'a> {
    pub fn new(rel: &'a Relation, cols: Vec<usize>, prog: RowProg) -> Self {
        let plain = prog.is_plain().then(|| prog.binds.iter().map(|&(b, slot)| match b {
            Bind::Read(Read { src: Src::Col(c), .. }) => (cols[c], slot),
            _ => unreachable!("a plain program's binds are columns"),
        }).collect());
        let scratch = if plain.is_some() { Vec::new() } else { vec![0; cols.len() * CHUNK] };
        let passed = vec![0; 1 + prog.passed.len()];
        ScanSetup { rel, cols, prog, plain, scratch: core::cell::RefCell::new(scratch), passed: core::cell::RefCell::new(passed) }
    }

    /// A scan of `rel`'s columns `binds`, each `(column, slot)`, and nothing else.
    pub fn binding(rel: &'a Relation, binds: &[(usize, usize)]) -> Self {
        let prog = RowProg { binds: binds.iter().enumerate().map(|(i, &(_, slot))| (Bind::Read(Read { src: Src::Col(i), doc: false }), slot)).collect(), ..RowProg::default() };
        ScanSetup::new(rel, binds.iter().map(|b| b.0).collect(), prog)
    }
}

/// A chunk of a scan's rows, as its row program reads them.
struct Scanned<'m> {
    cols: &'m [i64],
}

impl Rows for Scanned<'_> {
    #[inline(always)]
    fn slot(&self, _j: usize, _k: usize) -> i64 {
        unreachable!("a scan's program reads no slot: none is bound before it")
    }
    #[inline(always)]
    fn col(&self, j: usize, c: usize) -> i64 {
        self.cols[c * CHUNK + j]
    }
}

impl<const S: usize> Source<S> for Scan {
    type Setup<'a> = ScanSetup<'a>;
    #[inline(always)]
    fn each<N: FnMut(&mut Chunk<S>)>(s: &ScanSetup<'_>, c: &mut Chunk<S>, next: &mut N) {
        let rows = &s.rel.rows;
        let n = rows.len() as usize;
        let dead = s.rel.own_dead();
        let mut scratch = s.scratch.borrow_mut();
        let mut at = 0usize;
        while at < n {
            let len = (n - at).min(CHUNK);
            match &s.plain {
                Some(binds) => {
                    for &(col, slot) in binds {
                        rows.read_range(col, at as u32, &mut c.cols[slot][..len]);
                    }
                }
                None => {
                    for (i, &col) in s.cols.iter().enumerate() {
                        rows.read_range(col, at as u32, &mut scratch[i * CHUNK..i * CHUNK + len]);
                    }
                }
            }
            c.set_all_live(len);
            // Its dead rows' bits, a word at a time (`at` is a multiple of 64: CHUNK is).
            let first = at / 64;
            for k in 0..len.div_ceil(64).min(WORDS) {
                if let Some(&d) = dead.get(first + k) {
                    c.live[k] &= !d;
                }
            }
            if s.plain.is_none() {
                let r = Scanned { cols: &scratch };
                let mut keep = [0u64; BATCH / 64];
                s.prog.tested(&r, len, &mut keep);
                for (k, l) in keep.iter_mut().zip(&c.live) {
                    *k &= l;
                }
                s.prog.filter(&r, len, &mut keep, &mut s.passed.borrow_mut());
                c.live = keep;
                for k in 0..len.div_ceil(64) {
                    let mut w = keep[k];
                    while w != 0 {
                        let j = k * 64 + w.trailing_zeros() as usize;
                        s.prog.bind(&r, j, |slot, v| c.cols[slot][j] = v);
                        w &= w - 1;
                    }
                }
            } else {
                s.passed.borrow_mut()[0] += c.live_count() as u64;
            }
            next(c);
            at += len;
        }
    }
}

/// A comparison's operator (a test's).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Eq,
    Ne,
    Lt,
    Le,
}

/// A test of slot `a` against slot `b` or a constant, at its comparison point: rows it fails are no longer live.
pub struct Cmp;
pub struct CmpSetup {
    pub op: Op,
    pub a: usize,
    /// The other side: a slot, or a constant.
    pub b: Result<usize, i64>,
}

impl<const S: usize> Step<S> for Cmp {
    type Setup<'a> = CmpSetup;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &CmpSetup, c: &mut Chunk<S>, next: &mut N) {
        let words = c.n.div_ceil(64);
        let a = &c.cols[s.a];
        // A word of verdicts at a time, ANDed into the live mask; the loop over a word's 64 rows has no branch.
        for k in 0..words {
            let mut keep = 0u64;
            for i in 0..64 {
                let r = k * 64 + i;
                let (x, y) = (a[r], match s.b {
                    Ok(b) => c.cols[b][r],
                    Err(v) => v,
                });
                let t = match s.op {
                    Op::Eq => x == y,
                    Op::Ne => x != y,
                    Op::Lt => x < y,
                    Op::Le => x <= y,
                };
                keep |= (t as u64) << i;
            }
            c.live[k] &= keep;
        }
        next(c);
    }
}

/// A filter's row program over a chunk's live rows (the program's `FILTER` stage: its one candidate each binding,
/// its columns the binding's slots): its operations' last bit, its arithmetic made, its binds into their slots.
pub struct Filter;
pub struct FilterSetup {
    pub prog: RowProg,
    /// Its rows in (the first), and each passed count (`RowProg::filter`).
    pub passed: core::cell::RefCell<Vec<u64>>,
}

impl FilterSetup {
    pub fn new(prog: RowProg) -> Self {
        let passed = vec![0; 1 + prog.passed.len()];
        FilterSetup { prog, passed: core::cell::RefCell::new(passed) }
    }
}

/// A chunk's live rows, as a filter's program reads them: match `j` its `j`th live row.
struct Live<'m, const S: usize> {
    c: &'m Chunk<S>,
    at: &'m [u16],
}

impl<const S: usize> Rows for Live<'_, S> {
    #[inline(always)]
    fn slot(&self, j: usize, k: usize) -> i64 {
        self.c.cols[k][self.at[j] as usize]
    }
    #[inline(always)]
    fn col(&self, _j: usize, _c: usize) -> i64 {
        unreachable!("a filter reads no relation's column")
    }
}

impl<const S: usize> Step<S> for Filter {
    type Setup<'a> = FilterSetup;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &FilterSetup, c: &mut Chunk<S>, next: &mut N) {
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        let mut keep = [0u64; BATCH / 64];
        crate::rowprog::set_first(&mut keep, n);
        let mut binds = [(0usize, 0i64); 16];
        {
            let r = Live { c, at: &at[..n] };
            s.prog.filter(&r, n, &mut keep, &mut s.passed.borrow_mut());
        }
        // Its live rows less those it drops; its binds of those it keeps, in place.
        let mut live = [0u64; WORDS];
        for j in 0..n {
            if keep[j / 64] >> (j % 64) & 1 == 0 {
                continue;
            }
            let row = at[j] as usize;
            live[row / 64] |= 1 << (row % 64);
            if !s.prog.binds.is_empty() {
                let mut m = 0;
                s.prog.bind(&Live { c, at: &at[..n] }, j, |slot, v| {
                    binds[m] = (slot, v);
                    m += 1;
                });
                for &(slot, v) in &binds[..m] {
                    c.cols[slot][row] = v;
                }
            }
        }
        c.live = live;
        next(c);
    }
}

/// A map of a chunk's rows (the program's `stage_map_range`): each bind's slot a column of its own or a constant
/// (`doc`: its top half), over every row.
pub struct Map;
pub struct MapSetup {
    pub binds: Vec<(crate::rowprog::Read, usize)>,
}

impl<const S: usize> Step<S> for Map {
    type Setup<'a> = MapSetup;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &MapSetup, c: &mut Chunk<S>, next: &mut N) {
        let n = c.n;
        for &(x, slot) in &s.binds {
            match x.src {
                Src::Const(v) => c.cols[slot][..n].fill(if x.doc { v >> 32 } else { v }),
                Src::Slot(k) if k == slot => {
                    if x.doc {
                        c.cols[slot][..n].iter_mut().for_each(|v| *v >>= 32);
                    }
                }
                Src::Slot(k) => {
                    let (from, to) = if k < slot {
                        let (a, b) = c.cols.split_at_mut(slot);
                        (&a[k], &mut b[0])
                    } else {
                        let (a, b) = c.cols.split_at_mut(k);
                        (&b[0], &mut a[slot])
                    };
                    for (t, &f) in to[..n].iter_mut().zip(&from[..n]) {
                        *t = if x.doc { f >> 32 } else { f };
                    }
                }
                Src::Col(_) => unreachable!("a map reads no relation's column"),
            }
        }
        next(c);
    }
}

/// A stage that does nothing to its rows (a step the plan covers with another's).
pub struct Pass;

impl<const S: usize> Step<S> for Pass {
    type Setup<'a> = ();
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(_s: &(), c: &mut Chunk<S>, next: &mut N) {
        next(c);
    }
}

/// Address space a class's rows reserve (nothing resident until written; a relation block's, `rerail_blocks::long`'s
/// reservation): 4 GiB, 256 MiB where there is no mapping.
#[cfg(any(unix, windows))]
const OUT_RESERVE: usize = 1 << 32;
#[cfg(not(any(unix, windows)))]
const OUT_RESERVE: usize = 256 << 20;

/// A class's rows: written into the table its consumer reads them from (`Out::into`: column-major, a column's room
/// `cap` rows after another's), past its room into a relation of its own; or into that relation alone (`Out::new`).
/// Its relation holds a column a slot of its rows, in chunks that grow by quarter steps (`rerail_blocks::rows`),
/// reserved for the rows the program guesses when its first rows are claimed: rows past the guess grow its chunks (no
/// column copied), and rows short of it leave room unwritten (never resident). Made distinct (`Out::distinct`), it
/// holds each row once, the first of its rows equal in its slots, in order.
pub struct Out {
    width: usize,
    /// The consumer's table: column `c`'s row `r` at `dst + at[c] * cap + r`; null, none.
    dst: *mut i64,
    cap: usize,
    at: Vec<usize>,
    /// Its rows in the consumer's table: rows `[0, held)`; rows past them, `held..`, its own relation's from its first.
    held: core::cell::Cell<usize>,
    own: core::cell::OnceCell<Own>,
    /// The rows its own relation reserves when made.
    guess: usize,
    distinct: Option<core::cell::RefCell<Distinct>>,
}

/// A class's own relation: its rows past the consumer's table (all its rows, with none).
struct Own {
    block: rerail_blocks::block::Block,
    rel: *const Relation,
    /// The relation's lock, which a claim past the rows reserved makes chunks under (`Rows::claim`).
    lock: std::sync::Mutex<()>,
}

/// The rows an `Out` holds, each by its hash: an open-addressed table of `(hash's high 32 bits) << 32 | row + 1`
/// (0 empty), its bucket the hash's high bits, grown at half full (its entries placed again by their own bits).
struct Distinct {
    slots: Vec<u64>,
    n: usize,
}

impl Distinct {
    fn new(rows: usize) -> Distinct {
        // Empty buckets are 0: the allocator's fresh pages (`calloc`), never a reused buffer set.
        Distinct { slots: vec![0; rows.max(512).next_power_of_two() * 2], n: 0 }
    }

    fn grow(&mut self) {
        let mut slots = vec![0u64; self.slots.len() * 2];
        let mask = slots.len() - 1;
        for &e in self.slots.iter().filter(|&&e| e != 0) {
            let mut i = (e >> 32) as usize & mask;
            while slots[i] != 0 {
                i = (i + 1) & mask;
            }
            slots[i] = e;
        }
        self.slots = slots;
    }
}

impl Out {
    /// Room for a class's rows of `width` slots, its own: chunks for `rows` of them made when first claimed.
    pub fn new(width: usize, rows: usize) -> Out {
        Out { width, dst: core::ptr::null_mut(), cap: 0, at: Vec::new(), held: core::cell::Cell::new(0), own: core::cell::OnceCell::new(), guess: rows, distinct: None }
    }

    /// A class's rows of `width` slots written into its consumer's table at `dst` (column-major, `cap` rows a
    /// column), past its room into its own relation (`Out::new`'s, reserving `cap` rows).
    ///
    /// # Safety
    /// `dst` holds `width * cap` values, written by nothing else while the `Out` lives.
    pub unsafe fn into(width: usize, dst: *mut i64, cap: usize) -> Out {
        Out { dst, cap, at: (0..width).collect(), ..Out::new(width, cap) }
    }

    /// `into`, its column `c` the table's column `at[c]` (a stage's table, a column a slot: its rows' slots `at`).
    ///
    /// # Safety
    /// `dst` holds `(max(at) + 1) * cap` values, its columns `at` written by nothing else while the `Out` lives.
    pub unsafe fn into_cols(at: &[usize], dst: *mut i64, cap: usize) -> Out {
        Out { dst, cap, at: at.to_vec(), ..Out::new(at.len(), cap) }
    }

    /// The same, its rows made distinct as they are written: a row equal in its slots to one written before is not.
    /// `rows`: the rows it guesses it holds.
    pub fn distinct(self, rows: usize) -> Out {
        Out { distinct: Some(core::cell::RefCell::new(Distinct::new(rows))), ..self }
    }

    fn own(&self) -> &Own {
        self.own.get_or_init(|| {
            let block = rerail_blocks::block::Block::anon(rerail_blocks::block::kind::FACTS, OUT_RESERVE);
            // A class of no slots counts its rows (a column held, never written).
            let spec = rerail_blocks::relation::Spec { widths: vec![8; self.width.max(1)], order: Vec::new(), indexes: Vec::new(), min_log: rerail_blocks::rows::MIN_LOG };
            let rel: *const Relation = Relation::create(&block, &spec, None);
            // SAFETY: the relation lies in `block`, which `Own` holds (its mapping never moves).
            unsafe { &*rel }.rows.reserve(&block, self.guess.max(1) as u64);
            Own { block, rel, lock: std::sync::Mutex::new(()) }
        })
    }

    /// Its own relation's rows (its rows past the consumer's table), where made.
    fn spilled(&self) -> Option<&rerail_blocks::rows::Rows> {
        // SAFETY: as `own`'s: the relation lies in the block it holds.
        self.own.get().map(|o| unsafe { &(*o.rel).rows })
    }

    /// Its rows past its consumer's table (all of them, with none): rows `held()..len()`.
    pub fn past(&self) -> usize {
        self.spilled().map_or(0, |r| r.len() as usize)
    }

    /// Its rows in its consumer's table: rows `[0, held)`.
    pub fn held(&self) -> usize {
        self.held.get()
    }

    /// Its slots a row.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Its rows.
    pub fn len(&self) -> usize {
        self.held() + self.past()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Row `i`'s slot `c`.
    pub fn get(&self, i: usize, c: usize) -> i64 {
        let h = self.held();
        if i < h {
            // SAFETY: row `i` of the consumer's table, within its room and written (`i < held`).
            unsafe { *self.dst.add(self.at[c] * self.cap + i) }
        } else {
            self.spilled().expect("a row past its table's").get((i - h) as u32, c)
        }
    }

    /// Column `c`'s rows `from..from + out.len()`, a chunk at a time.
    pub fn read(&self, c: usize, from: usize, out: &mut [i64]) {
        let h = self.held();
        let mid = h.saturating_sub(from).min(out.len());
        if mid > 0 {
            // SAFETY: rows `[from, from + mid)` of the consumer's table, within `[0, held)`.
            out[..mid].copy_from_slice(unsafe { core::slice::from_raw_parts(self.dst.add(self.at[c] * self.cap + from), mid) });
        }
        if mid < out.len() {
            self.spilled().expect("rows past its table's").read_range(c, (from + mid - h) as u32, &mut out[mid..]);
        }
    }

    /// Its columns, each whole (a test's or the lab's comparison).
    pub fn cols(&self) -> Vec<Vec<i64>> {
        (0..self.width)
            .map(|c| {
                let mut v = vec![0; self.len()];
                self.read(c, 0, &mut v);
                v
            })
            .collect()
    }

    /// `n` rows' room claimed, each column's written by `write(column, first, room)`: its rows `first..` of the
    /// `n`, as many as `room` holds. Into the consumer's table as far as its room, none past it before; the rest at
    /// the end of its own relation.
    fn put(&self, n: usize, mut write: impl FnMut(usize, usize, &mut [core::mem::MaybeUninit<i64>])) {
        let h = self.held();
        let fit = if self.dst.is_null() || self.own.get().is_some() { 0 } else { n.min(self.cap - h) };
        if fit > 0 {
            for c in 0..self.width {
                // SAFETY: rows `[h, h + fit)` of column `c` lie in the consumer's table (`h + fit <= cap`), which only
                // this `Out` writes (`into`'s contract); nothing reads them before they are written.
                write(c, 0, unsafe { core::slice::from_raw_parts_mut(self.dst.add(self.at[c] * self.cap + h).cast(), fit) });
            }
            self.held.set(h + fit);
        }
        if fit == n {
            return;
        }
        let own = self.own();
        // SAFETY: as `own`'s: the relation lies in the block it holds.
        let rows = unsafe { &(*own.rel).rows };
        let first = rows.claim(&own.block, &own.lock, (n - fit) as u32);
        let mut buf = [core::mem::MaybeUninit::<i64>::uninit(); CHUNK];
        for c in 0..self.width {
            write(c, fit, &mut buf[..n - fit]);
            // SAFETY: `write` wrote `buf[..n - fit]` just above.
            rows.write_range(c, first, unsafe { core::slice::from_raw_parts(buf.as_ptr().cast::<i64>(), n - fit) });
        }
    }

    /// `put`, each column's `n` values `col(column)` as they lie (a chunk's column all live).
    fn put_cols<'c>(&self, n: usize, col: impl Fn(usize) -> &'c [i64]) {
        let h = self.held();
        let fit = if self.dst.is_null() || self.own.get().is_some() { 0 } else { n.min(self.cap - h) };
        if fit > 0 {
            for c in 0..self.width {
                // SAFETY: as `put`'s.
                unsafe { core::slice::from_raw_parts_mut(self.dst.add(self.at[c] * self.cap + h), fit) }.copy_from_slice(&col(c)[..fit]);
            }
            self.held.set(h + fit);
        }
        if fit == n {
            return;
        }
        let own = self.own();
        // SAFETY: as `own`'s: the relation lies in the block it holds.
        let rows = unsafe { &(*own.rel).rows };
        let first = rows.claim(&own.block, &own.lock, (n - fit) as u32);
        for c in 0..self.width {
            rows.write_range(c, first, &col(c)[fit..n]);
        }
    }
}

/// A class's rows: its live rows' slots `slots`, in order, each slot's written to its column of `out`; of rows equal
/// in them, the first alone where `out` is made distinct (each row's hash over its slots a column at a time, a
/// vector of rows, `mix_lanes`; then each looked up among the rows written before, and this chunk's kept before it).
pub struct Emit;
pub struct EmitSetup<'o> {
    pub slots: Vec<usize>,
    pub out: &'o Out,
}

impl<const S: usize> Step<S> for Emit {
    type Setup<'a> = EmitSetup<'a>;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &EmitSetup<'_>, c: &mut Chunk<S>, _next: &mut N) {
        let mut at = [0u16; CHUNK];
        let mut n = c.live_rows(&mut at);
        if n == 0 {
            return;
        }
        let out = s.out;
        if let Some(d) = &out.distinct {
            n = distinct(&mut d.borrow_mut(), out, &s.slots, c, &mut at, n);
            if n == 0 {
                return;
            }
        }
        // A column at a time, into its room where it lies: a chunk all live (and kept), its column written as it
        // is; else its live rows gathered. Written before read (never zeroed): each room's `[0, n)`.
        if n == c.n {
            out.put_cols(n, |k| &c.cols[s.slots[k]][..n]);
        } else {
            out.put(n, |k, first, room| {
                let col = &c.cols[s.slots[k]];
                for (x, &r) in room.iter_mut().zip(&at[first..n]) {
                    x.write(col[r as usize & (CHUNK - 1)]);
                }
            });
        }
    }
}

/// The chunk's live rows `at[..n]` less those equal in `slots` to a row `out` holds or one kept before them: the
/// rows kept, in order, in `at[..m]`; `m`. Each kept row entered in `d` as the row it is written as.
#[inline(never)]
fn distinct<const S: usize>(d: &mut Distinct, out: &Out, slots: &[usize], c: &Chunk<S>, at: &mut [u16; CHUNK], n: usize) -> usize {
    let mut h = [rerail_blocks::SEED; CHUNK];
    let mut vals = [0i64; CHUNK];
    for &slot in slots {
        let col = &c.cols[slot];
        // A chunk all live hashes its column as it lies; else its live rows gathered.
        if n == c.n {
            mix_lanes(&mut h[..n], &col[..n]);
            continue;
        }
        for (v, &r) in vals[..n].iter_mut().zip(&at[..n]) {
            *v = col[r as usize & (CHUNK - 1)];
        }
        mix_lanes(&mut h[..n], &vals[..n]);
    }
    let base = out.len();
    // Room for the chunk's rows at once (grown before, never within the chunk), then each row's bucket read ahead
    // of the probes: their loads independent of each other, their misses overlap (a plain load, no target's
    // prefetch), and the probes find them in cache.
    while 2 * (d.n + n) > d.slots.len() {
        d.grow();
    }
    let mask = d.slots.len() - 1;
    let mut m = 0;
    for t in 0..n {
        let tag = h[t] >> 32;
        let row = at[t] as usize & (CHUNK - 1);
        let mut i = tag as usize & mask;
        let found = loop {
            let e = d.slots[i];
            if e == 0 {
                break false;
            }
            if e >> 32 == tag {
                let r = (e as u32 - 1) as usize;
                // A row written before is read where it lies; one of this chunk's kept, from the chunk.
                let same = if r >= base {
                    let k = at[r - base] as usize & (CHUNK - 1);
                    slots.iter().all(|&s| c.cols[s][k] == c.cols[s][row])
                } else {
                    slots.iter().enumerate().all(|(x, &s)| out.get(r, x) == c.cols[s][row])
                };
                if same {
                    break true;
                }
            }
            i = (i + 1) & mask;
        };
        if !found {
            d.slots[i] = tag << 32 | (base + m + 1) as u64;
            d.n += 1;
            at[m] = at[t];
            m += 1;
        }
    }
    m
}

/// Slot `to` of each live row: the characters of the atom slot `from` names (`strlen` of a symbol, the program's
/// `names` stage). An id no run of the atoms holds has none: its row's value is 0 and the setup's `unheld` counts it
/// (the program's stage then runs on the host).
pub struct TextLen;
pub struct TextLenSetup {
    /// The atoms' directory (`rerail_blocks::atoms::str_in`'s), as the launch holds it.
    pub atoms: *const u8,
    pub from: usize,
    pub to: usize,
    pub unheld: core::cell::Cell<u64>,
}

impl<const S: usize> Step<S> for TextLen {
    type Setup<'a> = TextLenSetup;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &TextLenSetup, c: &mut Chunk<S>, next: &mut N) {
        let mut unheld = 0;
        for r in 0..c.n {
            let v = c.cols[s.from][r];
            let t = if (0..=u32::MAX as i64).contains(&v) {
                // SAFETY: the launch's atoms directory, its blocks mapped while the class runs (its setup's maker's).
                unsafe { rerail_blocks::atoms::str_in(s.atoms, v as u32) }
            } else {
                None
            };
            c.cols[s.to][r] = match t {
                Some(t) => t.iter().filter(|&&b| b & 0xc0 != 0x80).count() as i64,
                None => {
                    unheld += c.is_live(r) as u64;
                    0
                }
            };
        }
        s.unheld.set(s.unheld.get() + unheld);
        next(c);
    }
}

/// Lanes a vector of the key hash takes (`mix_lanes`).
const MIX_LANES: usize = 8;

/// Each of `h`'s hashes with its key's next value `vals` mixed in (`rerail_blocks::mix`), `MIX_LANES` keys a vector
/// (`rerail_ukl_rust::lanes::key_mix`: 32-bit multiplies), the rest one at a time. A key's hash is its values mixed
/// in turn into `rerail_blocks::SEED`, a value a pass over its keys.
#[inline(always)]
pub fn mix_lanes(h: &mut [u64], vals: &[i64]) {
    use rerail_ukl_rust::lanes::{V, key_mix};
    let (mut hs, mut vs) = (h.chunks_exact_mut(MIX_LANES), vals.chunks_exact(MIX_LANES));
    for (h, v) in (&mut hs).zip(&mut vs) {
        let v: [u64; MIX_LANES] = core::array::from_fn(|i| v[i] as u64);
        key_mix(V::<MIX_LANES>::from_slice(h), V::<MIX_LANES>::from_slice(&v)).copy_to_slice(h);
    }
    for (h, &v) in hs.into_remainder().iter_mut().zip(vs.remainder()) {
        *h = rerail_blocks::mix(*h, v);
    }
}

/// A key's value: a slot's, or a constant.
#[derive(Clone, Copy, Debug)]
pub enum Val {
    Slot(usize),
    Const(i64),
}

/// A value of a probe's table (`Table`): 32 bits where every value it holds fits them, else 64.
pub(crate) trait Lane: Copy {
    fn wide(self) -> i64;
}
impl Lane for u32 {
    #[inline(always)]
    fn wide(self) -> i64 {
        self as i64
    }
}
impl Lane for i64 {
    #[inline(always)]
    fn wide(self) -> i64 {
        self
    }
}

/// The columns a probe reads of its relation (its keys', then its binds'), a row of them a place of its index
/// (`Index::rows`' order), row-major: a bucket's candidates and everything read of them one run of memory, in the
/// order the walk reads it, the index's own rows not read again. 32 bits a value where every value fits them.
enum Table {
    N(Vec<u32>),
    W(Vec<i64>),
}

impl Table {
    /// `cols` of `rel`, a row a place of `rows` (its index's): each column decoded a chunk at a time where it lies
    /// (`read_range`) and each value put at its row's place, nothing of the relation decoded whole.
    fn of(rel: &Relation, rows: &[u32], cols: &[usize]) -> Table {
        let (n, w, m) = (rel.rows.len() as usize, cols.len(), rows.len());
        // Each row's place in the index's order (`NO_PLACE`: a row it does not hold).
        const NO_PLACE: u32 = u32::MAX;
        let mut place = vec![NO_PLACE; n];
        for (p, &r) in rows.iter().enumerate() {
            assert!(place[r as usize] == NO_PLACE, "an index's row at one place");
            place[r as usize] = p as u32;
        }
        // Narrow first; past a value 32 bits do not hold, made again wide.
        fn fill<T: Copy>(rel: &Relation, place: &[u32], cols: &[usize], m: usize, fits: fn(&[i64]) -> bool, of: fn(i64) -> T) -> Option<Vec<T>> {
            let (n, w) = (place.len(), cols.len());
            let mut out: Vec<T> = Vec::with_capacity(m * w);
            let dst = out.as_mut_ptr();
            let mut buf = [0i64; CHUNK];
            for (c, &col) in cols.iter().enumerate() {
                let (mut at, mut put) = (0, 0);
                while at < n {
                    let len = (n - at).min(CHUNK);
                    rel.rows.read_range(col, at as u32, &mut buf[..len]);
                    // A chunk's values held to the lane in one pass (a vector's), before any is put.
                    if !fits(&buf[..len]) {
                        return None;
                    }
                    for (&v, &p) in buf[..len].iter().zip(&place[at..at + len]) {
                        if p != NO_PLACE {
                            // SAFETY: `p * w + c` is below `m * w` (a place of `m`), the capacity; each written once.
                            unsafe { dst.add(p as usize * w + c).write(of(v)) };
                            put += 1;
                        }
                    }
                    at += len;
                }
                assert_eq!(put, m, "every place of the index a row of its relation");
            }
            // SAFETY: every place's every column written (each column put `m` values, at distinct places).
            unsafe { out.set_len(m * w) };
            Some(out)
        }
        let _ = w;
        // Every value below 2^32 where the chunk's largest, unsigned (a negative one past them all), is.
        let narrow: fn(&[i64]) -> bool = |b| b.iter().fold(0u64, |m, &v| m.max(v as u64)) <= u32::MAX as u64;
        match fill(rel, &place, cols, m, narrow, |v| v as u32) {
            Some(t) => Table::N(t),
            None => Table::W(fill(rel, &place, cols, m, |_| true, |v| v).expect("every value 64 bits")),
        }
    }

    fn bytes(&self) -> usize {
        match self {
            Table::N(t) => 4 * t.len(),
            Table::W(t) => 8 * t.len(),
        }
    }
}

/// A probe of a relation by one of its hashed indexes: each key's value (`keys`, matched to the relation's column
/// `rcols`), and what its row program reads of a match (`prog`, its columns the table's: the keys' first, then
/// `cols`), laid out once a run in its index's order (`Table`).
pub struct ProbeSetup<'a, const S: usize> {
    pub rel: &'a Relation,
    pub index: usize,
    pub keys: Vec<(Val, usize)>,
    /// Its row program: its tests, operations and binds of a match.
    pub prog: RowProg,
    /// The slots a match carries from its row: those bound before it (every slot, unless `carrying` says).
    pub carry: Vec<usize>,
    /// Its keys' columns, then `cols`, a row a place of its index.
    table: Table,
    /// Its table's columns.
    width: usize,
    /// Its row program's plain binds, each `(table column, slot)`, where it has nothing else (`RowProg::is_plain`).
    plain: Option<Vec<(usize, usize)>>,
    /// Its matches not yet given on (a join's), and how many.
    out: core::cell::RefCell<Box<Chunk<S>>>,
    /// A chunk's matches: each its row's place in the chunk and the match's place in the index's order.
    pairs: core::cell::RefCell<Vec<(u16, u32)>>,
    /// A chunk's live rows' keys' values, key by key (`CHUNK` a key).
    kv: core::cell::RefCell<Vec<i64>>,
    /// Its matches (the first), and each passed count (`RowProg::filter`): the program's stage counters.
    pub passed: core::cell::RefCell<Vec<u64>>,
}

/// A batch of a probe's matches, as its row program reads them.
pub(crate) struct Matches<'m, T, const S: usize> {
    c: &'m Chunk<S>,
    pairs: &'m [(u16, u32)],
    t: &'m [T],
    w: usize,
}

impl<T: Lane, const S: usize> Rows for Matches<'_, T, S> {
    #[inline(always)]
    fn slot(&self, j: usize, k: usize) -> i64 {
        self.c.cols[k][self.pairs[j].0 as usize]
    }
    #[inline(always)]
    fn col(&self, j: usize, c: usize) -> i64 {
        self.t[self.pairs[j].1 as usize * self.w + c].wide()
    }
}

impl<'a, const S: usize> ProbeSetup<'a, S> {
    /// A probe of `rel` by its index `index`: its `keys`, the table's columns after them `cols` (the relation's), and
    /// its row program `prog` over them.
    pub fn new(rel: &'a Relation, index: usize, keys: Vec<(Val, usize)>, cols: Vec<usize>, prog: RowProg) -> Self {
        let all: Vec<usize> = keys.iter().map(|k| k.1).chain(cols.iter().copied()).collect();
        let table = Table::of(rel, rel.index_at(index).rows.as_slice(), &all);
        let mut out = Chunk::<S>::boxed();
        out.n = 0;
        let kv = vec![0; keys.len() * CHUNK];
        let plain = prog.is_plain().then(|| prog.binds.iter().map(|&(b, slot)| match b {
            Bind::Read(Read { src: Src::Col(c), .. }) => (c, slot),
            _ => unreachable!("a plain program's binds are columns"),
        }).collect());
        let passed = vec![0; 1 + prog.passed.len()];
        ProbeSetup { rel, index, keys, prog, carry: (0..S).collect(), width: all.len(), table, plain, out: core::cell::RefCell::new(out), pairs: Default::default(), kv: core::cell::RefCell::new(kv), passed: core::cell::RefCell::new(passed) }
    }

    /// A probe of `rel` by its index `index`, its matches' columns `binds` each `(column, slot)`, and nothing else.
    pub fn binding(rel: &'a Relation, index: usize, keys: Vec<(Val, usize)>, binds: &[(usize, usize)]) -> Self {
        let nk = keys.len();
        let prog = RowProg { binds: binds.iter().enumerate().map(|(i, &(_, slot))| (Bind::Read(Read { src: Src::Col(nk + i), doc: false }), slot)).collect(), ..RowProg::default() };
        ProbeSetup::new(rel, index, keys, binds.iter().map(|b| b.0).collect(), prog)
    }

    /// The bytes its table holds.
    pub fn table_bytes(&self) -> usize {
        self.table.bytes()
    }

    /// It, its matches carrying only `slots` of their rows (those bound before it: the rest are bound after, or
    /// never read).
    pub fn carrying(mut self, slots: Vec<usize>) -> Self {
        self.carry = slots;
        self
    }

    /// `c`'s live rows' places into `at`, their keys' values key by key into `kv`, and each one's bucket's bounds
    /// into `span`: how many. A chunk all live, each key's column is copied whole; else gathered at the places.
    #[inline(always)]
    fn spans(&self, c: &Chunk<S>, at: &mut [u16; CHUNK], kv: &mut [i64], span: &mut [(u32, u32); CHUNK]) -> usize {
        let n = c.live_rows(at);
        let ix = self.rel.index_at(self.index);
        let offs = ix.offs.as_slice();
        if offs.is_empty() || n == 0 {
            return 0;
        }
        let dense = n == c.n;
        let mut h = [rerail_blocks::SEED; CHUNK];
        for (i, &(v, _)) in self.keys.iter().enumerate() {
            let vals = &mut kv[i * CHUNK..i * CHUNK + n];
            match v {
                Val::Slot(k) if dense => vals.copy_from_slice(&c.cols[k][..n]),
                Val::Slot(k) => {
                    let col = &c.cols[k];
                    for (x, &r) in vals.iter_mut().zip(&at[..n]) {
                        *x = col[r as usize & (CHUNK - 1)];
                    }
                }
                Val::Const(x) => vals.fill(x),
            }
            mix_lanes(&mut h[..n], vals);
        }
        for (sp, &h) in span[..n].iter_mut().zip(&h[..n]) {
            let b = (h & ix.mask) as usize;
            *sp = (offs[b], offs[b + 1]);
        }
        n
    }

    /// The matches of `c`'s live rows, each its row's place and the match's place, in the rows' order and each one's
    /// bucket's, into `pairs`; only each row's first where `first`. A pass over the rows a step: their keys' hashes,
    /// their buckets' bounds, then their buckets' places, so no row's loads wait on another's.
    #[inline(always)]
    fn find(&self, c: &Chunk<S>, first: bool, pairs: &mut Vec<(u16, u32)>) {
        let mut at = [0u16; CHUNK];
        let mut span = [(0u32, 0u32); CHUNK];
        let mut kv = self.kv.borrow_mut();
        let n = self.spans(c, &mut at, &mut kv, &mut span);
        if n == 0 {
            return;
        }
        match &self.table {
            Table::N(t) => self.walk(t, &at[..n], &span[..n], &kv, first, pairs),
            Table::W(t) => self.walk(t, &at[..n], &span[..n], &kv, first, pairs),
        }
    }

    /// Whether place `p` of table `t` holds row `j`'s keys (`kv`'s, key by key).
    #[inline(always)]
    fn holds<T: Lane>(&self, t: &[T], p: u32, kv: &[i64], j: usize) -> bool {
        let (w, nk) = (self.width, self.keys.len());
        let row = &t[p as usize * w..p as usize * w + nk];
        match nk {
            1 => row[0].wide() == kv[j],
            2 => (row[0].wide() == kv[j]) & (row[1].wide() == kv[CHUNK + j]),
            3 => (row[0].wide() == kv[j]) & (row[1].wide() == kv[CHUNK + j]) & (row[2].wide() == kv[2 * CHUNK + j]),
            _ => row.iter().enumerate().fold(true, |ok, (i, x)| ok & (x.wide() == kv[i * CHUNK + j])),
        }
    }

    /// Each row's bucket's places whose keys are its keys, into `pairs`: every place of a bucket compared, each one
    /// written and kept as far as its compare (no branch a place); only the first kept where `first`. Room for every
    /// place of the buckets is made once.
    #[inline(always)]
    fn walk<T: Lane>(&self, t: &[T], at: &[u16], span: &[(u32, u32)], kv: &[i64], first: bool, pairs: &mut Vec<(u16, u32)>) {
        let most: usize = span.iter().map(|&(lo, hi)| (hi - lo) as usize).sum();
        let base = pairs.len();
        pairs.reserve(most);
        let room = &mut pairs.spare_capacity_mut()[..most];
        let mut k = 0;
        for (j, (&r, &(lo, hi))) in at.iter().zip(span).enumerate() {
            let from = k;
            for p in lo..hi {
                room[k].write((r, p));
                let take = self.holds(t, p, kv, j) & !(first & (k > from));
                k += take as usize;
            }
        }
        // SAFETY: places [base, base + k) of `pairs` are written above, `k <= most` its room's.
        unsafe { pairs.set_len(base + k) };
    }

    /// Of `c`'s live rows, those whose bucket holds a place with their keys: a bit each, every place of a bucket
    /// compared and or-ed in (no pairs, no branch a place).
    #[inline(always)]
    fn found<T: Lane>(&self, t: &[T], at: &[u16], span: &[(u32, u32)], kv: &[i64], found: &mut [u64; WORDS]) {
        for (j, (&r, &(lo, hi))) in at.iter().zip(span).enumerate() {
            let mut any = false;
            for p in lo..hi {
                any |= self.holds(t, p, kv, j);
            }
            found[(r as usize / 64) & (WORDS - 1)] |= (any as u64) << (r % 64);
        }
    }

    /// Of `pairs`, those its row program keeps (`kept`).
    fn kept(&self, c: &Chunk<S>, pairs: &mut Vec<(u16, u32)>, exists: bool) {
        let mut passed = self.passed.borrow_mut();
        match &self.table {
            Table::N(t) => kept(&self.prog, c, pairs, t, self.width, exists, &mut passed),
            Table::W(t) => kept(&self.prog, c, pairs, t, self.width, exists, &mut passed),
        }
    }

    /// Column `col` of the table's place `p`.
    #[inline(always)]
    fn at(&self, p: u32, col: usize) -> i64 {
        match &self.table {
            Table::N(t) => t[p as usize * self.width + col].wide(),
            Table::W(t) => t[p as usize * self.width + col],
        }
    }

    /// Of `c`'s live rows, those with a match (that passes the program's tests) no longer live where `no`, else
    /// those with none.
    fn exists(&self, c: &mut Chunk<S>, no: bool) {
        let mut found = [0u64; WORDS];
        if self.prog.tests.is_empty() && self.prog.range.is_none() {
            let mut at = [0u16; CHUNK];
            let mut span = [(0u32, 0u32); CHUNK];
            let mut kv = self.kv.borrow_mut();
            let n = self.spans(c, &mut at, &mut kv, &mut span);
            match &self.table {
                Table::N(t) => self.found(t, &at[..n], &span[..n], &kv, &mut found),
                Table::W(t) => self.found(t, &at[..n], &span[..n], &kv, &mut found),
            }
        } else {
            let mut pairs = self.pairs.borrow_mut();
            pairs.clear();
            self.find(c, false, &mut pairs);
            self.kept(c, &mut pairs, true);
            for &(r, _) in pairs.iter() {
                found[(r as usize / 64) & (WORDS - 1)] |= 1u64 << (r % 64);
            }
        }
        for (l, f) in c.live.iter_mut().zip(found) {
            *l &= if no { !f } else { f };
        }
    }
}

/// Of `pairs` (each a chunk row's place in `c` and its match's row of table `t`, `w` columns a row), those `prog`
/// keeps (its tests passed; a join's, its operations' last bit and its arithmetic made too), in order: `pairs` cut to
/// them, its passed counts added to `passed`. `exists`: a semi- or anti-join's, its tests only.
pub(crate) fn kept<T: Lane, const S: usize>(prog: &RowProg, c: &Chunk<S>, pairs: &mut Vec<(u16, u32)>, t: &[T], w: usize, exists: bool, passed: &mut [u64]) {
    let mut put = 0;
    let mut at = 0;
    while at < pairs.len() {
        let m = (pairs.len() - at).min(BATCH);
        let mut keep = [0u64; BATCH / 64];
        {
            let r = Matches { c, pairs: &pairs[at..at + m], t, w };
            prog.tested(&r, m, &mut keep);
            if !exists {
                prog.filter(&r, m, &mut keep, passed);
            }
        }
        for j in 0..m {
            if keep[j / 64] >> (j % 64) & 1 != 0 {
                pairs[put] = pairs[at + j];
                put += 1;
            }
        }
        at += m;
    }
    pairs.truncate(put);
}

/// A join's matches `pairs` (as `kept`'s) given on as rows out, a full chunk `o` at a time: each its row's slots
/// `carry` and its binds (`plain`'s, each `(table column, slot)`, else `prog`'s), a column at a time.
#[inline(always)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn give<T: Lane, const S: usize, N: FnMut(&mut Chunk<S>)>(carry: &[usize], plain: Option<&[(usize, usize)]>, prog: &RowProg, t: &[T], w: usize, c: &Chunk<S>, pairs: &[(u16, u32)], o: &mut Chunk<S>, next: &mut N) {
    let mut done = 0;
    while done < pairs.len() {
        let take = (CHUNK - o.n).min(pairs.len() - done);
        let (p, at) = (&pairs[done..done + take], o.n);
        // Matches of consecutive rows, one a row (a probe's fan-out of one over a run of live rows): each carried
        // column a copy of the run; else a gather. The test is one pass of compares and ands (a vector's).
        let r0 = p[0].0 as usize;
        let run = r0 + take <= CHUNK && p.iter().enumerate().fold(true, |ok, (i, &(r, _))| ok & (r as usize == r0 + i));
        for &k in carry {
            let (from, to) = (&c.cols[k], &mut o.cols[k][at..at + take]);
            if run {
                to.copy_from_slice(&from[r0..r0 + take]);
            } else {
                // A row's place is below `CHUNK`: masked, its load needs no bound's branch, so the loop unrolls.
                let from: &[i64; CHUNK] = from;
                for (x, &(r, _)) in to.iter_mut().zip(p) {
                    *x = from[r as usize & (CHUNK - 1)];
                }
            }
        }
        match plain {
            Some(binds) => {
                for &(col, slot) in binds {
                    for (x, &(_, pl)) in o.cols[slot][at..at + take].iter_mut().zip(p) {
                        *x = t[pl as usize * w + col].wide();
                    }
                }
            }
            None => {
                let m = Matches { c, pairs: p, t, w };
                let mut vals = [(0usize, 0i64); 16];
                for j in 0..take {
                    let mut n = 0;
                    prog.bind(&m, j, |slot: usize, v: i64| {
                        vals[n] = (slot, v);
                        n += 1;
                    });
                    for &(slot, v) in &vals[..n] {
                        o.cols[slot][at + j] = v;
                    }
                }
            }
        }
        o.n += take;
        done += take;
        if o.n == CHUNK {
            o.set_all_live(CHUNK);
            next(o);
            o.n = 0;
        }
    }
}

/// A join's probe: each live row's matches its row program keeps, each a row of its slots and the match's binds,
/// given on a full chunk at a time.
pub struct Probe;

impl<const S: usize> Step<S> for Probe {
    type Setup<'a> = ProbeSetup<'a, S>;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &ProbeSetup<'_, S>, c: &mut Chunk<S>, next: &mut N) {
        // The chunk's matches first, each its row's place and the match's place (`pairs`), those its program keeps,
        // then the rows out a column at a time, a chunk of them full at a time.
        let mut pairs = s.pairs.borrow_mut();
        pairs.clear();
        s.find(c, false, &mut pairs);
        if s.plain.is_none() {
            s.kept(c, &mut pairs, false);
        } else {
            s.passed.borrow_mut()[0] += pairs.len() as u64;
        }
        let mut held = s.out.borrow_mut();
        match &s.table {
            Table::N(t) => give(&s.carry, s.plain.as_deref(), &s.prog, t, s.width, c, &pairs, &mut held, next),
            Table::W(t) => give(&s.carry, s.plain.as_deref(), &s.prog, t, s.width, c, &pairs, &mut held, next),
        }
    }

    fn end<N: FnMut(&mut Chunk<S>)>(s: &ProbeSetup<'_, S>, next: &mut N) {
        let mut held = s.out.borrow_mut();
        let o: &mut Chunk<S> = &mut held;
        if o.n > 0 {
            let n = o.n;
            o.set_all_live(n);
            next(o);
            o.n = 0;
        }
    }
}

/// An anti-join's probe: rows with a match are no longer live.
pub struct Anti;

impl<const S: usize> Step<S> for Anti {
    type Setup<'a> = ProbeSetup<'a, S>;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &ProbeSetup<'_, S>, c: &mut Chunk<S>, next: &mut N) {
        s.exists(c, true);
        next(c);
    }
}

/// An aggregate over each live row's matches (the program's `aggregate`, mode `AGG`): their count, or the sum, least
/// or most of their column `col`; bound into `slot` (`bind`), else a row whose slot `slot` is not it no longer live.
/// A least or most of no match is no row; a sum past 64 bits sets `over` (the program's counter: its stratum's rows
/// are then the host's).
pub struct Agg;
pub struct AggSetup<'a, const S: usize> {
    pub probe: ProbeSetup<'a, S>,
    /// 0 a count, 1 a sum, 2 the least, 3 the most.
    pub kind: u32,
    /// The table's column of the value folded (none for a count).
    pub col: Option<usize>,
    pub bind: bool,
    pub slot: usize,
    pub over: core::cell::Cell<bool>,
}

impl<const S: usize> Step<S> for Agg {
    type Setup<'a> = AggSetup<'a, S>;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &AggSetup<'_, S>, c: &mut Chunk<S>, next: &mut N) {
        let p = &s.probe;
        let mut pairs = p.pairs.borrow_mut();
        pairs.clear();
        p.find(c, false, &mut pairs);
        if !p.prog.tests.is_empty() || p.prog.range.is_some() {
            p.kept(c, &mut pairs, true);
        }
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        // Each live row's matches, in its order: the pairs are in the rows' order.
        let mut q = 0;
        for &r in &at[..n] {
            let (mut cnt, mut sum, mut mn, mut mx, mut any, mut over) = (0i64, 0i64, 0i64, 0i64, false, false);
            while q < pairs.len() && pairs[q].0 == r {
                cnt += 1;
                if let Some(col) = s.col {
                    let x = p.at(pairs[q].1, col);
                    let (y, o) = sum.overflowing_add(x);
                    over |= o;
                    sum = y;
                    mn = if any { mn.min(x) } else { x };
                    mx = if any { mx.max(x) } else { x };
                    any = true;
                }
                q += 1;
            }
            let r = r as usize;
            let v = match s.kind {
                1 if over => {
                    s.over.set(true);
                    None
                }
                2 | 3 if !any => None,
                0 => Some(cnt),
                1 => Some(sum),
                2 => Some(mn),
                _ => Some(mx),
            };
            let keep = match v {
                Some(v) if s.bind => {
                    c.cols[s.slot][r] = v;
                    true
                }
                Some(v) => c.cols[s.slot][r] == v,
                None => false,
            };
            if !keep {
                c.live[r / 64] &= !(1 << (r % 64));
            }
        }
        next(c);
    }
}

/// A semi-join's probe: rows with no match are no longer live.
pub struct Semi;

impl<const S: usize> Step<S> for Semi {
    type Setup<'a> = ProbeSetup<'a, S>;
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &ProbeSetup<'_, S>, c: &mut Chunk<S>, next: &mut N) {
        s.exists(c, false);
        next(c);
    }
}

/// A class: a source and its steps, run over each chunk in turn.
pub struct Join<T>(core::marker::PhantomData<T>);

macro_rules! join {
    ($src:ident $(, $step:ident)*) => {
        #[allow(non_snake_case)]
        impl<$src, $($step),*> Join<($src, $($step,)*)> {
            /// The class's work over `S` slots: every chunk of its source through its steps, in one loop a step.
            pub fn run<const S: usize>($src: &<$src as Source<S>>::Setup<'_>, $($step: &<$step as Step<S>>::Setup<'_>),*)
            where
                $src: Source<S>,
                $($step: Step<S>,)*
            {
                let counts: [core::cell::Cell<u64>; STEPS_MOST] = Default::default();
                Self::run_counted::<S>(&counts, $src, $($step),*)
            }

            /// `run`, the live rows each step takes added to `counts` (its first step's at 0): the rows out of the part
            /// before it, as the program's stage counts them.
            pub fn run_counted<const S: usize>(counts: &[core::cell::Cell<u64>; STEPS_MOST], $src: &<$src as Source<S>>::Setup<'_>, $($step: &<$step as Step<S>>::Setup<'_>),*)
            where
                $src: Source<S>,
                $($step: Step<S>,)*
            {
                let mut c = Chunk::<S>::boxed();
                let counts = &counts[..];
                join!(@chain $src, c, counts; $($step),*);
                join!(@ends counts; $($step),*);
            }
        }
    };
    (@chain $src:ident, $c:ident, $n:ident; $($step:ident),*) => {
        <$src as Source<S>>::each($src, &mut $c, &mut |c: &mut Chunk<S>| join!(@steps c, $n; $($step),*));
    };
    (@ends $n:ident; ) => {};
    (@ends $n:ident; $first:ident $(, $rest:ident)*) => {
        {
            let next = &$n[1..];
            <$first as Step<S>>::end($first, &mut |c: &mut Chunk<S>| { join!(@steps c, next; $($rest),*); });
            join!(@ends next; $($rest),*);
        }
    };
    (@steps $c:ident, $n:ident; ) => {
        let _ = ($c, $n);
    };
    (@steps $c:ident, $n:ident; $first:ident $(, $rest:ident)*) => {
        {
            $n[0].set($n[0].get() + $c.live_count() as u64);
            let next = &$n[1..];
            <$first as Step<S>>::run($first, $c, &mut |c: &mut Chunk<S>| { join!(@steps c, next; $($rest),*); })
        }
    };
}

/// The most steps a class has (`Join::run_counted`'s counts).
pub const STEPS_MOST: usize = 16;

join!(A, B);
join!(A, B, C);
join!(A, B, C, D);
join!(A, B, C, D, E);
join!(A, B, C, D, E, F);
join!(A, B, C, D, E, F, G);
join!(A, B, C, D, E, F, G, H);
join!(A, B, C, D, E, F, G, H, I);
join!(A, B, C, D, E, F, G, H, I, J);
join!(A, B, C, D, E, F, G, H, I, J, K);
join!(A, B, C, D, E, F, G, H, I, J, K, L);
join!(A, B, C, D, E, F, G, H, I, J, K, L, M);
join!(A, B, C, D, E, F, G, H, I, J, K, L, M, N);
join!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O);
join!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P);

#[cfg(test)]
mod tests {
    use super::*;
    use rerail_blocks::block::{Block, kind};
    use rerail_blocks::relation::{RelW, Spec};
    use std::sync::Mutex;

    /// A class's rows, row by row.
    fn rows(out: &Out) -> Vec<i64> {
        let cols = out.cols();
        (0..out.len()).flat_map(|r| cols.iter().map(move |c| c[r])).collect()
    }

    /// A relation of `n` rows of 3 columns, `(i, i % 7, i % 5)`.
    fn rel(block: &Block, n: i64) -> &Relation {
        let spec = Spec { widths: vec![8; 3], order: Vec::new(), indexes: Vec::new(), min_log: 4 };
        let rel = Relation::create(block, &spec, None);
        let lock = Mutex::new(());
        let flat: Vec<i64> = (0..n).flat_map(|i| [i, i % 7, i % 5]).collect();
        RelW { block, rel, lock: &lock }.extend(&flat);
        rel
    }

    /// `Scan`, `Cmp` and `Emit` over more than a chunk: the rows a filter keeps, as the rows themselves say.
    #[test]
    fn a_scan_and_its_tests_emit_the_rows_that_pass() {
        let block = Block::anon(kind::FACTS, 16 << 20);
        let n = 5_000;
        let r = rel(&block, n);
        let out = Out::new(2, 16);
        let scan = ScanSetup::binding(r, &[(0, 0), (1, 1), (2, 2)]);
        let eq = CmpSetup { op: Op::Eq, a: 1, b: Err(3) };
        let lt = CmpSetup { op: Op::Lt, a: 2, b: Ok(1) };
        let emit = EmitSetup { slots: vec![0, 2], out: &out };
        Join::<(Scan, Cmp, Cmp, Emit)>::run::<3>(&scan, &eq, &lt, &emit);
        drop(emit);
        let out = rows(&out);
        let want: Vec<i64> = (0..n).filter(|i| i % 7 == 3 && i % 5 < i % 7).flat_map(|i| [i, i % 5]).collect();
        assert_eq!((out.len(), out[..8.min(out.len())].to_vec()), (want.len(), want[..8].to_vec()));
        assert!(out == want);
    }

    /// `Emit` into its consumer's table, made distinct: each row once, the first of its equals, in order; the rows
    /// past the table's room in its own relation, read on from the table's.
    #[test]
    fn a_distinct_emit_writes_each_row_once_into_its_table_and_past_it() {
        let block = Block::anon(kind::FACTS, 16 << 20);
        let n = 5_000;
        let r = rel(&block, n);
        let scan = ScanSetup::binding(r, &[(0, 0), (1, 1), (2, 2)]);
        let (cap, mut table) = (20, vec![-1i64; 2 * 20]);
        // SAFETY: `table` holds 2 columns of `cap` rows and outlives `out`; nothing else writes it.
        let out = unsafe { Out::into(2, table.as_mut_ptr(), cap) }.distinct(8);
        let emit = EmitSetup { slots: vec![1, 2], out: &out };
        Join::<(Scan, Emit)>::run::<3>(&scan, &emit);
        drop(emit);
        // (i % 7, i % 5) differ for i in 0..35 and repeat after.
        let want: Vec<i64> = (0..35).flat_map(|i| [i % 7, i % 5]).collect();
        assert_eq!((out.held(), out.past()), (cap, 35 - cap));
        assert!(rows(&out) == want);
        drop(out);
        assert_eq!(table[..cap].to_vec(), (0..20).map(|i| i % 7).collect::<Vec<i64>>());
        // A class of no slots: one row, the rows' existence.
        let none = Out::new(0, 4).distinct(4);
        let emit = EmitSetup { slots: vec![], out: &none };
        Join::<(Scan, Emit)>::run::<3>(&scan, &emit);
        drop(emit);
        assert_eq!(none.len(), 1);
    }

    /// A relation of `rows`, its hashed index on its column 0 built (`node_keyed`'s tests').
    fn indexed<'b>(block: &'b Block, rows: &[[i64; 2]]) -> &'b Relation {
        let spec = Spec { widths: vec![8; 2], order: Vec::new(), indexes: Vec::new(), min_log: 4 };
        let rel = Relation::create(block, &spec, None);
        let lock = Mutex::new(());
        RelW { block, rel, lock: &lock }.extend(&rows.iter().flatten().copied().collect::<Vec<_>>());
        let n = rel.rows.len();
        // SAFETY: one thread; the rows are written.
        let room = unsafe { rel.try_reserve_index(block, &[0], n) }.expect("room");
        unsafe {
            rel.build_index(&room);
            rel.index_built(&room);
        }
        rel
    }

    /// A probe's matches, a row each in its bucket's order (the relation's ids'), past chunks' ends; an anti-join's
    /// rows those with none.
    #[test]
    fn a_probe_fans_out_and_an_anti_join_keeps_the_rows_with_no_match() {
        let block = Block::anon(kind::FACTS, 16 << 20);
        let n = 5_000;
        let a = rel(&block, n);
        let bb = Block::anon(kind::FACTS, 16 << 20);
        let b = indexed(&bb, &(0..300).map(|j| [j % 50, j]).collect::<Vec<_>>());
        let cb = Block::anon(kind::FACTS, 16 << 20);
        let c = indexed(&cb, &[[7, 0], [100, 0], [205, 1]]);
        let out = Out::new(2, 16);
        let scan = ScanSetup::binding(a, &[(0, 0), (1, 1), (2, 2)]);
        let probe = ProbeSetup::<4>::binding(b, 0, vec![(Val::Slot(1), 0)], &[(1, 3)]);
        let anti = ProbeSetup::<4>::binding(c, 0, vec![(Val::Slot(3), 0)], &[]);
        let emit = EmitSetup { slots: vec![0, 3], out: &out };
        Join::<(Scan, Probe, Anti, Emit)>::run::<4>(&scan, &probe, &anti, &emit);
        drop(emit);
        let out = rows(&out);
        let bs: Vec<(i64, i64)> = (0..b.rows.len()).map(|r| (b.get(r, 0), b.get(r, 1))).collect();
        let want: Vec<i64> = (0..n)
            .flat_map(|i| bs.iter().filter(move |&&(k, _)| k == i % 7).map(move |&(_, v)| (i, v)))
            .filter(|&(_, v)| ![7, 100, 205].contains(&v))
            .flat_map(|(i, v)| [i, v])
            .collect();
        assert!(want.len() > 2 * CHUNK, "matches past a chunk");
        assert_eq!((out.len(), out[..8.min(out.len())].to_vec()), (want.len(), want[..8].to_vec()));
        assert!(out == want);
    }

    /// A stage's row program as the program's stages run it: a filter's compare of a slot with a constant, a probe's
    /// compare of its row's column with one, its checked arithmetic bound, its passed counts, and a semi-join's rows
    /// those with a match.
    #[test]
    fn a_row_program_filters_binds_and_counts_as_the_stages_do() {
        use crate::rowprog::{Bind, Read, RowProg, Src};
        let rd = |src| Read { src, doc: false };
        let block = Block::anon(kind::FACTS, 16 << 20);
        let n = 5_000;
        let a = rel(&block, n);
        let bb = Block::anon(kind::FACTS, 16 << 20);
        let b = indexed(&bb, &(0..300).map(|j| [j % 50, j]).collect::<Vec<_>>());
        let cb = Block::anon(kind::FACTS, 16 << 20);
        let hits: Vec<i64> = (0..400).map(|x| x * 13).collect();
        let c = indexed(&cb, &hits.iter().map(|&h| [h, 0]).collect::<Vec<_>>());
        let out = Out::new(2, 16);
        let scan = ScanSetup::binding(a, &[(0, 0), (1, 1), (2, 2)]);
        // Slot 2 (`i % 5`) not 0.
        let filter = FilterSetup::new(RowProg {
            cols: vec![rd(Src::Slot(2))],
            pars: vec![rd(Src::Const(0))],
            ops: vec![[0, 0, 0x8000_0000, (64 << 8) | 1]],
            last: Some(0),
            ..RowProg::default()
        });
        // Its row's column 1 below 150; slot 3 its column 1 plus slot 0.
        let probe = ProbeSetup::<4>::new(
            b,
            0,
            vec![(Val::Slot(1), 0)],
            vec![1],
            RowProg {
                cols: vec![rd(Src::Col(1)), rd(Src::Slot(0))],
                pars: vec![rd(Src::Const(150))],
                ops: vec![[0, 0, 0x8000_0000, (64 << 8) | 2]],
                arith: vec![[0, 0, 1, 0]],
                binds: vec![(Bind::Arith(0), 3)],
                last: Some(0),
                passed: vec![None, Some(0)],
                ..RowProg::default()
            },
        );
        let semi = ProbeSetup::<4>::binding(c, 0, vec![(Val::Slot(3), 0)], &[]);
        let emit = EmitSetup { slots: vec![0, 3], out: &out };
        Join::<(Scan, Filter, Probe, Semi, Emit)>::run::<4>(&scan, &filter, &probe, &semi, &emit);
        drop(emit);
        let out = rows(&out);
        let bs: Vec<(i64, i64)> = (0..b.rows.len()).map(|r| (b.get(r, 0), b.get(r, 1))).collect();
        let matched: Vec<(i64, i64)> = (0..n).filter(|i| i % 5 != 0).flat_map(|i| bs.iter().filter(move |&&(k, _)| k == i % 7).map(move |&(_, v)| (i, v))).collect();
        let kept: Vec<(i64, i64)> = matched.iter().copied().filter(|&(_, v)| v < 150).collect();
        let want: Vec<i64> = kept.iter().map(|&(i, v)| (i, v + i)).filter(|(_, x)| hits.contains(x)).flat_map(|(i, x)| [i, x]).collect();
        assert!(!want.is_empty());
        assert!(out == want, "{} rows, want {}", out.len() / 2, want.len() / 2);
        assert_eq!(*probe.passed.borrow(), vec![matched.len() as u64, matched.len() as u64, kept.len() as u64]);
        // A filter's matches: every row it took.
        assert_eq!(filter.passed.borrow()[0], n as u64);
    }
}
