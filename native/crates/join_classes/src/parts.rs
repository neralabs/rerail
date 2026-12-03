//! The parts: a source of chunks, steps over them, and the end that writes a class's rows.

use crate::chunk::{CHUNK, Chunk, WORDS};
use crate::rowprog::{BATCH, Bind, Read, RowProg, Rows, Src};
use rerail_blocks::relation::{Relation, RelationW};
use rerail_blocks::rows::RowsW;

/// The rest of a class's chain after a part, a chunk at a time: a type (`Then`'s nesting, `run_chain!`'s), so each
/// part's code is compiled for its class with the parts after it known, a class's whole chain one loop.
pub trait Rest<const S: usize> {
    /// A chunk's live rows, through the rest of the chain.
    fn take(&mut self, c: &mut Chunk<S>);
    /// The source done: each part's end (what it holds back) through the parts after it, in the chain's order.
    fn ends(&mut self);
}

/// The chain's end past its last part (`Emit`'s next): takes nothing.
pub struct Done;

impl<const S: usize> Rest<S> for Done {
    #[inline(always)]
    fn take(&mut self, _c: &mut Chunk<S>) {}
    #[inline(always)]
    fn ends(&mut self) {}
}

/// Step `T` (setup `s`, at place `at` of the chain: its counts' index, its clock's `at + 1`) before the rest of the
/// chain `next`: the rows it takes counted, its own time charged to its place on `clock`.
pub struct Then<'s, 'a, 'k, T: Step<S>, N: Rest<S>, K: Clock, const S: usize> {
    pub s: &'s T::Setup<'a>,
    pub next: N,
    pub at: usize,
    pub counts: &'k [core::cell::Cell<u64>; STEPS_MOST],
    pub clock: &'k K,
}

impl<T: Step<S>, N: Rest<S>, K: Clock, const S: usize> Rest<S> for Then<'_, '_, '_, T, N, K, S> {
    #[inline(always)]
    fn take(&mut self, c: &mut Chunk<S>) {
        let n = &self.counts[self.at];
        n.set(n.get() + c.live_count() as u64);
        let was = self.clock.to(self.at + 1);
        T::run(self.s, c, &mut self.next);
        self.clock.to(was);
    }
    #[inline(always)]
    fn ends(&mut self) {
        let was = self.clock.to(self.at + 1);
        T::end(self.s, &mut self.next);
        self.clock.to(was);
        self.next.ends();
    }
}

/// What makes a class's chunks: its first step.
pub trait Source<const S: usize> {
    type Setup<'a>;
    /// Each chunk it makes, given to `next`.
    fn each<N: Rest<S>>(s: &Self::Setup<'_>, c: &mut Chunk<S>, next: &mut N);
}

/// A step over a chunk: what it makes from the chunk's live rows given to `next` (the chunk itself, for a test).
pub trait Step<const S: usize> {
    type Setup<'a>;
    fn run<N: Rest<S>>(s: &Self::Setup<'_>, c: &mut Chunk<S>, next: &mut N);
    /// Its source done: what it holds back given to `next` (a probe's chunk of matches not yet full).
    #[inline(always)]
    fn end<N: Rest<S>>(_s: &Self::Setup<'_>, _next: &mut N) {}
}

/// A relation's rows, its dead rows not live, through its row program (`prog`, its columns `cols` of the relation):
/// a chunk of its columns read where they lie, its tests and operations over them, its binds into their slots.
pub struct Scan<D: Site = Program>(core::marker::PhantomData<D>);
pub struct ScanSetup<'a, D: Site = Program> {
    pub rel: D::Rows<'a>,
    pub cols: Vec<usize>,
    pub prog: RowProg,
    /// Its plain binds, each `(relation column, slot)`, read straight into their slots (`RowProg::is_plain`).
    plain: Option<Vec<(usize, usize)>>,
    /// A chunk of its columns, a column of `CHUNK` each, where its program is not plain.
    scratch: core::cell::RefCell<Vec<i64>>,
    /// Its rows (the first), and each passed count (`RowProg::filter`).
    pub passed: core::cell::RefCell<Vec<u64>>,
}

impl<'a, D: Site> ScanSetup<'a, D> {
    /// A scan of `rel`'s rows (as its site holds them): its columns `cols` read, through its row program `prog`.
    pub fn over(rel: D::Rows<'a>, cols: Vec<usize>, prog: RowProg) -> Self {
        let plain = prog.is_plain().then(|| prog.binds.iter().map(|&(b, slot)| match b {
            Bind::Read(Read { src: Src::Col(c), .. }) => (cols[c], slot),
            _ => unreachable!("a plain program's binds are columns"),
        }).collect());
        let scratch = if plain.is_some() { Vec::new() } else { vec![0; cols.len() * CHUNK] };
        let passed = vec![0; 1 + prog.passed.len()];
        ScanSetup { rel, cols, prog, plain, scratch: core::cell::RefCell::new(scratch), passed: core::cell::RefCell::new(passed) }
    }

    /// A scan of `rel`'s columns `binds`, each `(column, slot)`, and nothing else.
    pub fn binding_over(rel: D::Rows<'a>, binds: &[(usize, usize)]) -> Self {
        let prog = RowProg { binds: binds.iter().enumerate().map(|(i, &(_, slot))| (Bind::Read(Read { src: Src::Col(i), doc: false }), slot)).collect(), ..RowProg::default() };
        ScanSetup::over(rel, binds.iter().map(|b| b.0).collect(), prog)
    }
}

impl<'a> ScanSetup<'a, Program> {
    /// `over` a relation in its block (the program's site).
    pub fn new(rel: &'a Relation, cols: Vec<usize>, prog: RowProg) -> Self {
        ScanSetup::over(rel, cols, prog)
    }

    /// `binding_over` a relation in its block.
    pub fn binding(rel: &'a Relation, binds: &[(usize, usize)]) -> Self {
        ScanSetup::binding_over(rel, binds)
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

impl<const S: usize, D: Site> Source<S> for Scan<D> {
    type Setup<'a> = ScanSetup<'a, D>;
    #[inline(never)]
    fn each<N: Rest<S>>(s: &ScanSetup<'_, D>, c: &mut Chunk<S>, next: &mut N) {
        let rows = &s.rel;
        let n = rows.len();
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
                c.live[k] &= !rows.dead_word(first + k);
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
            next.take(c);
            at += len;
        }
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
    #[inline(never)]
    fn run<N: Rest<S>>(s: &FilterSetup, c: &mut Chunk<S>, next: &mut N) {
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
        next.take(c);
    }
}

/// A map of a chunk's rows (the program's `stage_map_range`): each bind's slot a column of its own or a constant
/// (`doc`: its document, `docs`), over every row.
pub struct Map;
pub struct MapSetup {
    pub binds: Vec<(crate::rowprog::Read, usize)>,
    /// A based cell's document, where its rule's chunk has cells (`rowprog::Docs`).
    pub docs: Option<crate::rowprog::Docs>,
}

impl<const S: usize> Step<S> for Map {
    type Setup<'a> = MapSetup;
    #[inline(never)]
    fn run<N: Rest<S>>(s: &MapSetup, c: &mut Chunk<S>, next: &mut N) {
        let n = c.n;
        let doc = |v: i64| crate::rowprog::doc_of(s.docs.as_ref(), v);
        for &(x, slot) in &s.binds {
            match x.src {
                Src::Const(v) => c.cols[slot][..n].fill(if x.doc { doc(v) } else { v }),
                Src::Slot(k) if k == slot => {
                    if x.doc {
                        c.cols[slot][..n].iter_mut().for_each(|v| *v = doc(*v));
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
                        *t = if x.doc { doc(f) } else { f };
                    }
                }
                Src::Col(_) => unreachable!("a map reads no relation's column"),
            }
        }
        next.take(c);
    }
}

/// A stage that does nothing to its rows (a step the plan covers with another's).
pub struct Pass;

impl<const S: usize> Step<S> for Pass {
    type Setup<'a> = ();
    #[inline(never)]
    fn run<N: Rest<S>>(_s: &(), c: &mut Chunk<S>, next: &mut N) {
        next.take(c);
    }
}

/// Address space a class's rows reserve (nothing resident until written; a relation block's, `rerail_blocks::long`'s
/// reservation): 4 GiB, 256 MiB where there is no mapping.
#[cfg(any(unix, windows))]
const OUT_RESERVE: usize = 1 << 32;
#[cfg(not(any(unix, windows)))]
const OUT_RESERVE: usize = 256 << 20;

/// A class's rows: written into the table its consumer reads them from (`Out::into_cols`: column-major, a column's room
/// `cap` rows after another's), past its room into a relation of its own; or into that relation alone (`Out::new`).
/// Its relation holds a column a slot of its rows, in chunks that grow by quarter steps (`rerail_blocks::rows`),
/// reserved for the rows the program guesses when its first rows are claimed: rows past the guess grow its chunks (no
/// column copied), and rows short of it leave room unwritten (never resident).
pub struct Out {
    width: usize,
    /// The consumer's table: column `c`'s row `r` at `dst + at[c] * cap + r`; null, none.
    dst: *mut i64,
    /// The consumer's table's rows a column (`cap`), and those of them it may write from `dst` (`room`).
    cap: usize,
    room: usize,
    at: Vec<usize>,
    /// It counts its rows and holds none (`counting`): a class job's count phase.
    count_only: bool,
    /// Its rows in the consumer's table: rows `[0, held)`; rows past them, `held..`, its own relation's from its first.
    held: core::cell::Cell<usize>,
    own: core::cell::OnceCell<Own>,
    /// The rows its own relation reserves when made.
    guess: usize,
}

/// A class's own relation: its rows past the consumer's table (all its rows, with none).
struct Own {
    block: rerail_blocks::block::Block,
    rel: *const Relation,
    /// The relation's lock, which a claim past the rows reserved makes chunks under (`Rows::claim`).
    lock: std::sync::Mutex<()>,
}

impl Out {
    /// Room for a class's rows of `width` slots, its own: chunks for `rows` of them made when first claimed.
    pub fn new(width: usize, rows: usize) -> Out {
        Out { width, dst: core::ptr::null_mut(), cap: 0, room: 0, at: Vec::new(), count_only: false, held: core::cell::Cell::new(0), own: core::cell::OnceCell::new(), guess: rows }
    }

    /// A class's rows of `width` slots counted, none held (its `len` their count): a class job's count, whose scatter
    /// writes them where the count placed its table (`into_cols_from`).
    pub fn counting(width: usize) -> Out {
        Out { count_only: true, ..Out::new(width, 0) }
    }

    /// `into`, its column `c` the table's column `at[c]` (a stage's table, a column a slot: its rows' slots `at`).
    ///
    /// # Safety
    /// `dst` holds `(max(at) + 1) * cap` values, its columns `at` written by nothing else while the `Out` lives.
    pub unsafe fn into_cols(at: &[usize], dst: *mut i64, cap: usize) -> Out {
        Out { dst, cap, room: cap, at: at.to_vec(), ..Out::new(at.len(), cap) }
    }

    /// `into_cols`, its rows from row `from` of the table (`cap` rows a column): a class job's scatter, where its
    /// count placed it.
    ///
    /// # Safety
    /// As `into_cols`'s, its rows `from..cap` of columns `at` written by nothing else while the `Out` lives.
    pub unsafe fn into_cols_from(at: &[usize], dst: *mut i64, cap: usize, from: usize) -> Out {
        let from = from.min(cap);
        // SAFETY: the caller's: `dst` holds `cap` rows a column, `from` of them within.
        Out { dst: unsafe { dst.add(from) }, cap, room: cap - from, at: at.to_vec(), ..Out::new(at.len(), cap - from) }
    }

    fn own(&self) -> &Own {
        self.own.get_or_init(|| {
            let block = rerail_blocks::block::Block::anon(rerail_blocks::block::kind::FACTS, OUT_RESERVE);
            // A class of no slots counts its rows (a column held, never written).
            let spec = rerail_blocks::relation::Spec { widths: vec![8; self.width.max(1)], sort: None, indexes: Vec::new(), min_log: rerail_blocks::rows::MIN_LOG };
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
        let fit = if self.dst.is_null() || self.own.get().is_some() { 0 } else { n.min(self.room - h) };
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
        let fit = if self.dst.is_null() || self.own.get().is_some() { 0 } else { n.min(self.room - h) };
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

/// Where a class's rows go, as its site takes them: the program's table (`Out`), setfix's fresh rows (its own, in
/// `rerail_setfix`). A chunk's live rows' slots `slots`, in order.
pub trait Sink {
    fn take<const S: usize>(&self, slots: &[usize], c: &Chunk<S>);
}

/// A class's rows: its live rows' slots `slots`, in order, taken by its site's sink (`Sink::take`).
pub struct Emit<D: Site = Program>(core::marker::PhantomData<D>);
pub struct EmitSetup<'o, D: Site = Program> {
    pub slots: Vec<usize>,
    pub out: &'o D::Sink<'o>,
}

impl<const S: usize, D: Site> Step<S> for Emit<D> {
    type Setup<'a> = EmitSetup<'a, D>;
    #[inline(never)]
    fn run<N: Rest<S>>(s: &EmitSetup<'_, D>, c: &mut Chunk<S>, _next: &mut N) {
        s.out.take(&s.slots, c);
    }
}

/// The program's rows: each slot's written to its column of the `Out` (only counted, where it counts).
impl Sink for Out {
    #[inline(always)]
    fn take<const S: usize>(&self, slots: &[usize], c: &Chunk<S>) {
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        if n == 0 {
            return;
        }
        let out = self;
        if out.count_only {
            out.held.set(out.held.get() + n);
            return;
        }
        // A column at a time, into its room where it lies: a chunk all live (and kept), its column written as it
        // is; else its live rows gathered. Written before read (never zeroed): each room's `[0, n)`.
        if n == c.n {
            out.put_cols(n, |k| &c.cols[slots[k]][..n]);
        } else {
            out.put(n, |k, first, room| {
                let col = &c.cols[slots[k]];
                for (x, &r) in room.iter_mut().zip(&at[first..n]) {
                    x.write(col[r as usize & (CHUNK - 1)]);
                }
            });
        }
    }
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
    #[inline(never)]
    fn run<N: Rest<S>>(s: &TextLenSetup, c: &mut Chunk<S>, next: &mut N) {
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
        next.take(c);
    }
}

/// Lanes a vector of the key hash takes (`mix_lanes`).
const MIX_LANES: usize = 8;

/// Each of `h`'s hashes with its key's next value `vals` mixed in (`rerail_blocks::mix`), `MIX_LANES` keys a vector
/// (`rerail_ukl_rust::lanes::key_mix`: 32-bit multiplies), the rest one at a time. A key's hash is its values mixed
/// in turn into `rerail_blocks::SEED`, a value a pass over its keys.
#[inline(never)]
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Val {
    Slot(usize),
    Const(i64),
}

/// What a probe's matches are read through: column `c` of the match at place `p` (the probe's columns: its keys',
/// then its binds'). A view's chunk of matches (`Flat`), or a relation's index read where it lies (`Probed`).
pub trait At {
    fn at(&self, p: u32, c: usize) -> i64;
    /// Column `c` at places `ps`, into `out` (as long).
    #[inline(always)]
    fn gather(&self, c: usize, ps: &[u32], out: &mut [i64]) {
        for (o, &p) in out.iter_mut().zip(ps) {
            *o = self.at(p, c);
        }
    }
}

/// A chunk's matches gathered row-major, `w` values a match (a view's scratch, `view::ViewSetup`).
pub(crate) struct Flat<'t> {
    pub t: &'t [i64],
    pub w: usize,
}

impl At for Flat<'_> {
    #[inline(always)]
    fn at(&self, p: u32, c: usize) -> i64 {
        self.t[p as usize * self.w + c]
    }
}

/// A relation's index as a site holds it, read where it lies: each key's candidate places, and each place's
/// columns (`At`). The device's hashed index (`InPlace`), or setfix's orders (its `Site`).
pub trait Probed: At {
    /// Whether every candidate holds its key (a sorted order's range): none is compared.
    const EXACT: bool;
    /// Whether it holds no row.
    fn empty(&self) -> bool;
    /// Whether every candidate holds its key, decided by the probe as built (`EXACT`, or a form whose candidate is
    /// the answer of a membership test: setfix's `Tested`).
    #[inline(always)]
    fn exact(&self) -> bool {
        Self::EXACT
    }
    /// Each of the `n` rows' candidate places (their keys' values key by key in `kv`, `CHUNK` a key, then the
    /// probe's `ends`' values likewise), as
    /// `(row's place in the n, first place, past the last)`, in the rows' order, into `spans`.
    fn spans(&self, nkeys: usize, kv: &[i64], n: usize, spans: &mut Vec<(u16, u32, u32)>);
}

/// Where a class's relations and indexes lie: the parts that read them are generic over it, each site's class
/// monomorphised over its own (`Program`, the join program's; setfix's walk's, in `rerail_setfix`).
pub trait Site: 'static {
    type Rows<'a>: RelRows;
    type Probed<'a>: Probed;
    type Sink<'a>: Sink;
    /// A view's rows as the site reads them (a view part's, `view::ViewRead`).
    type View<'a>: crate::view::ViewRead;
}

/// A relation's rows as a site holds them, read where they lie: a scan's (`Scan`).
pub trait RelRows {
    /// Its rows (a scan reads `0..len`).
    fn len(&self) -> usize;
    /// Column `c` of rows `from..from + out.len()`.
    fn read_range(&self, c: usize, from: u32, out: &mut [i64]);
    /// Its dead rows `64 w..64 w + 64`, a bit a row from its first (0 past its words).
    fn dead_word(&self, w: usize) -> u64;
}

impl RelRows for &Relation {
    #[inline(always)]
    fn len(&self) -> usize {
        self.rows.len() as usize
    }
    #[inline(always)]
    fn read_range(&self, c: usize, from: u32, out: &mut [i64]) {
        self.rows.read_range(c, from, out);
    }
    #[inline(always)]
    fn dead_word(&self, w: usize) -> u64 {
        self.own_dead().get(w).copied().unwrap_or(0)
    }
}

/// The join program's site: a relation in its block and its hashed index there (`InPlace`).
pub struct Program;

impl Site for Program {
    type Rows<'a> = &'a Relation;
    type Probed<'a> = InPlace<'a>;
    type Sink<'a> = Out;
    type View<'a> = crate::view::NoView;
}

/// A relation's hashed index read where it lies, as the program's stage reads it: a key's bucket by its hash
/// (`Index::offs`, `mask`), its places' rows (`Index::rows`), each column of a row read in the relation's rows.
pub struct InPlace<'a> {
    rows: &'a [u32],
    offs: &'a [u32],
    mask: u64,
    /// A reader of each column the probe reads (its keys', then its binds').
    cols: Vec<rerail_blocks::rows::ColRead>,
    _rel: core::marker::PhantomData<&'a Relation>,
}

impl<'a> InPlace<'a> {
    /// `rel`'s index `index`, its columns `cols` read.
    pub fn new(rel: &'a Relation, index: usize, cols: &[usize]) -> Self {
        let ix = rel.index_at(index);
        InPlace { rows: ix.rows.as_slice(), offs: ix.offs.as_slice(), mask: ix.mask, cols: cols.iter().map(|&c| rel.rows.reader(c)).collect(), _rel: core::marker::PhantomData }
    }
}

impl At for InPlace<'_> {
    #[inline(always)]
    fn at(&self, p: u32, c: usize) -> i64 {
        self.cols[c].get(self.rows[p as usize])
    }
}

impl Probed for InPlace<'_> {
    const EXACT: bool = false;
    fn empty(&self) -> bool {
        self.offs.is_empty()
    }
    #[inline(never)]
    fn spans(&self, nkeys: usize, kv: &[i64], n: usize, spans: &mut Vec<(u16, u32, u32)>) {
        let mut h = [rerail_blocks::SEED; CHUNK];
        for i in 0..nkeys {
            mix_lanes(&mut h[..n], &kv[i * CHUNK..i * CHUNK + n]);
        }
        spans.extend(h[..n].iter().enumerate().map(|(j, &h)| {
            let b = (h & self.mask) as usize;
            (j as u16, self.offs[b], self.offs[b + 1])
        }));
    }
}

/// A chunk's distinct keys (`of`): a table of the keys seen in the chunk, each slot the chunk it was written in
/// (`stamp`) and the key's place, so a chunk starts with none seen and nothing is cleared. Where chunk after chunk
/// shares no key (`unshared` of them running), the next `SKIP` take each row's key as its own (`skip` left): the
/// table costs a hash and a probe a row, and saves nothing there.
pub(crate) struct Distinct {
    stamp: u32,
    slots: Vec<(u32, u16)>,
    unshared: u32,
    skip: u32,
}

/// The chunks of none shared in a row after which `Distinct` stops looking, and how many it then takes as they come.
const UNSHARED: u32 = 2;
const SKIP: u32 = 32;

impl Default for Distinct {
    fn default() -> Self {
        Distinct { stamp: 0, slots: vec![(0, 0); 2 * CHUNK], unshared: 0, skip: 0 }
    }
}

impl Distinct {
    /// The distinct keys of `n` rows (`kv`'s, `width` values a row, `CHUNK` apart), moved to the front of `kv` in the
    /// order first seen; each row's key's place among them into `of`. How many.
    #[inline(never)]
    ///
    /// Taking each row's key as its own (`skip`) is the same answer: every reader of `of` reads a row's answer at its
    /// key's place, so a key two rows share is looked up twice, not once, and nothing else changes.
    pub(crate) fn of(&mut self, kv: &mut [i64], width: usize, n: usize, of: &mut [u16; CHUNK]) -> usize {
        #[cfg(debug_assertions)]
        let rows: Vec<i64> = (0..width).flat_map(|q| kv[q * CHUNK..q * CHUNK + n].to_vec()).collect();
        let nd = self.places(kv, width, n, of);
        // Each row's place holds its key, and each place is one of the `nd`.
        #[cfg(debug_assertions)]
        for j in 0..n {
            let d = of[j] as usize;
            debug_assert!(d < nd, "row {j}'s key's place {d} of {nd}");
            debug_assert!((0..width).all(|q| kv[q * CHUNK + d] == rows[q * n + j]), "row {j}'s key at its place {d}");
        }
        nd
    }

    /// `of`'s work: the table's, or each row's own place while skipping.
    #[inline(always)]
    fn places(&mut self, kv: &mut [i64], width: usize, n: usize, of: &mut [u16; CHUNK]) -> usize {
        if self.skip > 0 {
            self.skip -= 1;
            for (j, o) in of[..n].iter_mut().enumerate() {
                *o = j as u16;
            }
            return n;
        }
        let nd = self.table(kv, width, n, of);
        if nd == n {
            self.unshared += 1;
            if self.unshared >= UNSHARED {
                (self.unshared, self.skip) = (0, SKIP);
            }
        } else {
            self.unshared = 0;
        }
        nd
    }

    /// `of` by the table.
    fn table(&mut self, kv: &mut [i64], width: usize, n: usize, of: &mut [u16; CHUNK]) -> usize {
        self.stamp = self.stamp.wrapping_add(1);
        if self.stamp == 0 {
            self.slots.iter_mut().for_each(|s| s.0 = 0);
            self.stamp = 1;
        }
        let mask = self.slots.len() - 1;
        let mut nd = 0usize;
        for j in 0..n {
            let h = (0..width).fold(rerail_blocks::SEED, |h, q| rerail_blocks::mix(h, kv[q * CHUNK + j]));
            let mut s = (h as usize) & mask;
            let d = loop {
                let (stamp, d) = self.slots[s];
                if stamp != self.stamp {
                    // A key not seen: moved to place `nd` (none after `j` read yet; `nd <= j`).
                    for q in 0..width {
                        kv[q * CHUNK + nd] = kv[q * CHUNK + j];
                    }
                    self.slots[s] = (self.stamp, nd as u16);
                    nd += 1;
                    break nd - 1;
                }
                if (0..width).all(|q| kv[q * CHUNK + d as usize] == kv[q * CHUNK + j]) {
                    break d as usize;
                }
                s = (s + 1) & mask;
            };
            of[j] = d as u16;
        }
        nd
    }
}

/// A probe of a relation by one of its indexes, read where it lies (`D::Probed`): each key's value (`keys`, matched
/// to the probe's columns' first), and what its row program reads of a match (`prog`, its columns the probe's: the
/// keys' first, then the binds').
/// A part's lookups, as a profile reads them: the rows whose keys it looked up (`asks`), the candidates those
/// lookups gave (`walked`), those holding their row's keys (`found`); and, counting (`counting`), each distinct key
/// it looked up (its keys' values, then a range's ends). Counted a chunk at a time, the keys only where counting.
#[derive(Default)]
pub struct Lookups {
    pub asks: core::cell::Cell<u64>,
    pub walked: core::cell::Cell<u64>,
    pub found: core::cell::Cell<u64>,
    pub keys: core::cell::RefCell<Option<std::collections::HashSet<Vec<i64>>>>,
    /// Noting (`noting`): each key it looks up with the candidates that key read, and the rows a chunk's key
    /// answered beside the row it was asked for (`Note`): a site's measure of repeated lookups.
    note: core::cell::RefCell<Option<Box<dyn FnMut(Note<'_>) + Send>>>,
    noting: core::cell::Cell<bool>,
}

/// A lookup as a part notes it (`Lookups::noting`).
pub enum Note<'k> {
    /// A key looked up (its keys' values, then a range's ends), and how many candidates it read.
    Key(&'k [i64], u64),
    /// Rows whose key another row of their chunk had: answered by that row's lookup, looked up once.
    Shared(u64),
}

impl Lookups {
    /// Counting each distinct key it looks up, too.
    pub fn counting(&self) {
        *self.keys.borrow_mut() = Some(Default::default());
    }

    /// `n` lookups that gave `walked` candidates, of which `found` held their keys.
    #[inline(always)]
    pub fn add(&self, n: u64, walked: u64, found: u64) {
        self.asks.set(self.asks.get() + n);
        self.walked.set(self.walked.get() + walked);
        self.found.set(self.found.get() + found);
    }

    /// Where counting, the keys of a chunk's `n` rows (`kv`'s, `width` values a row, `CHUNK` apart).
    #[inline(never)]
    pub fn keys_of(&self, kv: &[i64], width: usize, n: usize) {
        if let Some(k) = self.keys.borrow_mut().as_mut() {
            for j in 0..n {
                k.insert((0..width).map(|q| kv[q * CHUNK + j]).collect());
            }
        }
    }

    /// Where counting, one key.
    #[inline(always)]
    pub fn key(&self, kv: &[i64]) {
        if let Some(k) = self.keys.borrow_mut().as_mut() {
            k.insert(kv.to_vec());
        }
    }

    /// Noting each lookup in `f` (`Note`).
    pub fn noting(&self, f: Box<dyn FnMut(Note<'_>) + Send>) {
        *self.note.borrow_mut() = Some(f);
        self.noting.set(true);
    }

    /// Where noting, a chunk's lookups: its `n` rows' `nd` distinct keys (`kv`'s, `width` values a key, `CHUNK`
    /// apart), each with the candidates of its spans (`(key, first, past the last)`).
    #[inline(always)]
    pub fn note_chunk(&self, kv: &[i64], width: usize, n: usize, nd: usize, spans: &[(u16, u32, u32)]) {
        if self.noting.get() {
            self.note_chunk_now(kv, width, n, nd, spans);
        }
    }

    #[inline(never)]
    fn note_chunk_now(&self, kv: &[i64], width: usize, n: usize, nd: usize, spans: &[(u16, u32, u32)]) {
        let mut read = vec![0u64; nd];
        for &(d, lo, hi) in spans {
            if let Some(r) = read.get_mut(d as usize) {
                *r += u64::from(hi - lo);
            }
        }
        let mut note = self.note.borrow_mut();
        let Some(f) = note.as_mut() else { return };
        let mut key = vec![0i64; width];
        for (d, &r) in read.iter().enumerate() {
            for (q, x) in key.iter_mut().enumerate() {
                *x = kv[q * CHUNK + d];
            }
            f(Note::Key(&key, r));
        }
        f(Note::Shared(n.saturating_sub(nd) as u64));
    }

    /// Whether it notes its lookups (`noting`): a caller that gathers a key's values only to note it asks first.
    #[inline(always)]
    pub fn is_noting(&self) -> bool {
        self.noting.get()
    }

    /// Where noting, one key looked up that read `read` candidates.
    #[inline(always)]
    pub fn note_key(&self, kv: &[i64], read: u64) {
        if self.noting.get() && let Some(f) = self.note.borrow_mut().as_mut() {
            f(Note::Key(kv, read));
        }
    }

    /// Where noting, rows answered by a key another row of their chunk looked up.
    #[inline(always)]
    pub fn note_shared(&self, n: u64) {
        if self.noting.get() && let Some(f) = self.note.borrow_mut().as_mut() {
            f(Note::Shared(n));
        }
    }

    /// Its distinct keys, where counting.
    pub fn distinct(&self) -> Option<u64> {
        self.keys.borrow().as_ref().map(|k| k.len() as u64)
    }
}

pub struct ProbeSetup<'a, const S: usize, D: Site = Program> {
    pub probed: D::Probed<'a>,
    pub keys: Vec<(Val, usize)>,
    /// Values its probed reads after the keys' (`kv` past them, `CHUNK` a value): the ends of a range it narrows
    /// each key's candidates to (`bounded`). Empty: none.
    pub ends: Vec<Val>,
    /// Its row program: its tests, operations and binds of a match.
    pub prog: RowProg,
    /// The slots a match carries from its row: those bound before it (every slot, unless `carrying` says).
    pub carry: Vec<usize>,
    /// Its row program's plain binds, each `(probe column, slot)`, where it has nothing else (`RowProg::is_plain`).
    plain: Option<Vec<(usize, usize)>>,
    /// Its matches not yet given on (a join's), and how many.
    out: core::cell::RefCell<crate::chunk::Boxed<S>>,
    /// A chunk's matches: each its row's place in the chunk and the match's place in the index.
    pairs: core::cell::RefCell<Vec<(u16, u32)>>,
    /// A chunk's live rows' keys' values, key by key (`CHUNK` a key), and their candidates' spans.
    kv: core::cell::RefCell<Vec<i64>>,
    spans: core::cell::RefCell<Vec<(u16, u32, u32)>>,
    /// A chunk's distinct keys (`Distinct`), and the places that hold each, a key's after the one before's.
    distinct: core::cell::RefCell<Distinct>,
    held: core::cell::RefCell<Vec<u32>>,
    /// Its matches (the first), and each passed count (`RowProg::filter`): the program's stage counters.
    pub passed: core::cell::RefCell<Vec<u64>>,
    /// Its lookups (a profile's).
    pub lookups: Lookups,
    /// A plain probe's held matches' bound columns (`held_binds`), and a column's values at them.
    flat: core::cell::RefCell<Vec<i64>>,
    gathered: core::cell::RefCell<Vec<i64>>,
    /// SPIKE: its held places by key, kept across its chunks (`remembering`).
    remember: core::cell::RefCell<Option<Remembering>>,
}

/// A batch of a probe's matches, as its row program reads them.
pub(crate) struct Matches<'m, X, const S: usize> {
    c: &'m Chunk<S>,
    pairs: &'m [(u16, u32)],
    x: &'m X,
}

impl<X: At, const S: usize> Rows for Matches<'_, X, S> {
    #[inline(always)]
    fn slot(&self, j: usize, k: usize) -> i64 {
        self.c.cols[k][self.pairs[j].0 as usize]
    }
    #[inline(always)]
    fn col(&self, j: usize, c: usize) -> i64 {
        self.x.at(self.pairs[j].1, c)
    }
}

impl<'a, const S: usize> ProbeSetup<'a, S, Program> {
    /// A probe of `rel` by its index `index`: its `keys`, the probe's columns after them `cols` (the relation's), and
    /// its row program `prog` over them.
    pub fn new(rel: &'a Relation, index: usize, keys: Vec<(Val, usize)>, cols: Vec<usize>, prog: RowProg) -> Self {
        let all: Vec<usize> = keys.iter().map(|k| k.1).chain(cols.iter().copied()).collect();
        ProbeSetup::over(InPlace::new(rel, index, &all), keys, prog)
    }

    /// A probe of `rel` by its index `index`, its matches' columns `binds` each `(column, slot)`, and nothing else.
    pub fn binding(rel: &'a Relation, index: usize, keys: Vec<(Val, usize)>, binds: &[(usize, usize)]) -> Self {
        let nk = keys.len();
        let prog = RowProg { binds: binds.iter().enumerate().map(|(i, &(_, slot))| (Bind::Read(Read { src: Src::Col(nk + i), doc: false }), slot)).collect(), ..RowProg::default() };
        ProbeSetup::new(rel, index, keys, binds.iter().map(|b| b.0).collect(), prog)
    }
}

impl<'a, const S: usize, D: Site> ProbeSetup<'a, S, D> {
    /// A probe through `probed` (its columns the keys', then the binds'), its `keys` and row program `prog`.
    pub fn over(probed: D::Probed<'a>, keys: Vec<(Val, usize)>, prog: RowProg) -> Self {
        let mut out = Chunk::<S>::boxed();
        out.n = 0;
        let kv = vec![0; keys.len() * CHUNK];
        let plain = prog.is_plain().then(|| prog.binds.iter().map(|&(b, slot)| match b {
            Bind::Read(Read { src: Src::Col(c), .. }) => (c, slot),
            _ => unreachable!("a plain program's binds are columns"),
        }).collect());
        let passed = vec![0; 1 + prog.passed.len()];
        ProbeSetup { probed, keys, ends: Vec::new(), prog, carry: (0..S).collect(), plain, out: core::cell::RefCell::new(out), pairs: Default::default(), kv: core::cell::RefCell::new(kv), spans: Default::default(), distinct: Default::default(), held: Default::default(), passed: core::cell::RefCell::new(passed), lookups: Lookups::default(), flat: Default::default(), gathered: Default::default(), remember: Default::default() }
    }

    /// It, its probed handed the values `ends` after the keys' (`Probed::spans`'s `kv`, past `nkeys`): a range's ends.
    pub fn bounded(mut self, ends: Vec<Val>) -> Self {
        self.kv.get_mut().resize((self.keys.len() + ends.len()) * CHUNK, 0);
        self.ends = ends;
        self
    }

    /// SPIKE: it, its held places kept by key across its chunks in `to`'s way (`Remember`). Only a probe whose relation
    /// is fixed while `to` is kept.
    pub fn remembering(self, to: std::sync::Arc<Remembered>) -> Self {
        let width = self.keys.len() + self.ends.len();
        *self.remember.borrow_mut() = Some(Remembering::new(to, width));
        self
    }

    /// It, its matches carrying only `slots` of their rows (those bound before it: the rest are bound after, or
    /// never read).
    pub fn carrying(mut self, slots: Vec<usize>) -> Self {
        self.carry = slots;
        self
    }

    /// `c`'s live rows' places into `at`, their distinct keys' values key by key into `kv` (`Distinct::of`: each
    /// row's key's place there into `of`), and each distinct key's candidates' spans into `spans`, in its place's
    /// order: how many rows, and how many distinct keys. A key a chunk's rows share is looked up once. A chunk all
    /// live, each key's column is copied whole; else gathered at the places.
    #[inline(never)]
    fn spans(&self, c: &Chunk<S>, at: &mut [u16; CHUNK], of: &mut [u16; CHUNK], kv: &mut [i64], spans: &mut Vec<(u16, u32, u32)>) -> (usize, usize) {
        spans.clear();
        let n = c.live_rows(at);
        if self.probed.empty() || n == 0 {
            return (0, 0);
        }
        let dense = n == c.n;
        for (i, v) in self.keys.iter().map(|k| k.0).chain(self.ends.iter().copied()).enumerate() {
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
        }
        let nd = self.distinct.borrow_mut().of(kv, self.keys.len() + self.ends.len(), n, of);
        self.probed.spans(self.keys.len(), kv, nd, spans);
        (n, nd)
    }

    /// Each distinct key's places that hold it (`held`, a key's after the one before's: key `d`'s from `from[d]` to
    /// `from[d + 1]`), from `spans` (`spans`'s, in key order); only its first where `first`. How many candidates
    /// were tried.
    #[inline(never)]
    fn holding(&self, spans: &[(u16, u32, u32)], kv: &[i64], nd: usize, first: bool, held: &mut Vec<u32>, from: &mut [u32; CHUNK + 1]) -> u64 {
        held.clear();
        let most: usize = spans.iter().map(|&(_, lo, hi)| (hi - lo) as usize).sum();
        held.reserve(most);
        let room = &mut held.spare_capacity_mut()[..most];
        let (mut k, mut tried, mut next) = (0usize, 0u64, 0usize);
        for &(d, lo, hi) in spans {
            let d = d as usize;
            while next <= d {
                from[next] = k as u32;
                next += 1;
            }
            if first && k > from[d] as usize {
                continue;
            }
            for p in lo..hi {
                tried += 1;
                room[k].write(p);
                if self.holds(p, kv, d) {
                    k += 1;
                    if first {
                        break;
                    }
                }
            }
        }
        while next <= nd {
            from[next] = k as u32;
            next += 1;
        }
        // SAFETY: places [0, k) of `held` are written above, `k <= most` its room's.
        unsafe { held.set_len(k) };
        tried
    }

    /// Whether place `p` holds row `j`'s keys (`kv`'s, key by key).
    #[inline(always)]
    fn holds(&self, p: u32, kv: &[i64], j: usize) -> bool {
        let x = &self.probed;
        if <D::Probed<'a> as Probed>::EXACT || x.exact() {
            return true;
        }
        match self.keys.len() {
            1 => x.at(p, 0) == kv[j],
            2 => (x.at(p, 0) == kv[j]) & (x.at(p, 1) == kv[CHUNK + j]),
            3 => (x.at(p, 0) == kv[j]) & (x.at(p, 1) == kv[CHUNK + j]) & (x.at(p, 2) == kv[2 * CHUNK + j]),
            nk => (0..nk).fold(true, |ok, i| ok & (x.at(p, i) == kv[i * CHUNK + j])),
        }
    }

    /// The matches of `c`'s live rows, each its row's place and the match's place, in the rows' order and each one's
    /// candidates', into `pairs`; only each row's first where `first`. A pass over the rows a step: their keys, their
    /// candidates' spans, then their places, so no row's loads wait on another's.
    #[inline(never)]
    fn find(&self, c: &Chunk<S>, first: bool, pairs: &mut Vec<(u16, u32)>) {
        self.matched(c, first, pairs, false);
    }

    /// `find`, or where `by_held`, each pair's second its match's place in `held` (its key's, read once however many
    /// rows share the key), not the match's place.
    #[inline(always)]
    fn matched(&self, c: &Chunk<S>, first: bool, pairs: &mut Vec<(u16, u32)>, by_held: bool) {
        if !first && self.remember.borrow().as_ref().is_some_and(Remembering::on) {
            return self.matched_remembered(c, pairs, by_held);
        }
        with_probe_rows(|rows| self.matched_in(c, first, pairs, by_held, rows))
    }

    #[inline(always)]
    fn matched_in(&self, c: &Chunk<S>, first: bool, pairs: &mut Vec<(u16, u32)>, by_held: bool, rows: &mut ProbeRows) {
        let ProbeRows { at, of, from } = rows;
        let mut kv = self.kv.borrow_mut();
        let mut spans = self.spans.borrow_mut();
        let (n, nd) = self.spans(c, at, of, &mut kv, &mut spans);
        if n == 0 {
            return;
        }
        let mut held = self.held.borrow_mut();
        let tried = self.holding(&spans, &kv, nd, first, &mut held, from);
        let base = pairs.len();
        for (&r, &d) in at[..n].iter().zip(&of[..n]) {
            let (lo, hi) = (from[d as usize], from[d as usize + 1]);
            if by_held {
                pairs.extend((lo..hi).map(|t| (r, t)));
            } else {
                pairs.extend(held[lo as usize..hi as usize].iter().map(|&p| (r, p)));
            }
        }
        self.lookups.add(nd as u64, tried, (pairs.len() - base) as u64);
        self.lookups.keys_of(&kv, self.keys.len() + self.ends.len(), nd);
        self.lookups.note_chunk(&kv, self.keys.len() + self.ends.len(), n, nd, &spans);
    }

    /// SPIKE: `matched` (every match), each distinct key's held places from the probe's table where it holds the key;
    /// the others searched (`Probed::spans`, `holding`) and kept.
    #[inline(never)]
    fn matched_remembered(&self, c: &Chunk<S>, pairs: &mut Vec<(u16, u32)>, by_held: bool) {
        let mut at = [0u16; CHUNK];
        let mut of = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        if self.probed.empty() || n == 0 {
            return;
        }
        let width = self.keys.len() + self.ends.len();
        let mut kv = self.kv.borrow_mut();
        let dense = n == c.n;
        for (i, v) in self.keys.iter().map(|k| k.0).chain(self.ends.iter().copied()).enumerate() {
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
        }
        let nd = self.distinct.borrow_mut().of(&mut kv, width, n, &mut of);
        let mut rb = self.remember.borrow_mut();
        let rm = rb.as_mut().expect("a remembering probe");
        // Each distinct key held, or gathered among the keys to search (`miss_kv`, the `u`th at `miss_of[u]`).
        let mut key = [0i64; 16];
        let key = &mut key[..width.min(16)];
        rm.got.clear();
        rm.miss_of.clear();
        for d in 0..nd {
            for (q, x) in key.iter_mut().enumerate() { *x = kv[q * CHUNK + d]; }
            let hit = rm.get(key);
            if hit.is_none() {
                let u = rm.miss_of.len();
                for q in 0..width { rm.miss_kv[q * CHUNK + u] = kv[q * CHUNK + d]; }
                rm.miss_of.push(d as u16);
            }
            rm.got.push(hit);
        }
        let nm = rm.miss_of.len();
        let mut spans = self.spans.borrow_mut();
        spans.clear();
        let mut from_m = [0u32; CHUNK + 1];
        let mut tried = 0;
        if nm > 0 {
            self.probed.spans(self.keys.len(), &rm.miss_kv, nm, &mut spans);
            let mut held_m = std::mem::take(&mut rm.held);
            tried = self.holding(&spans, &rm.miss_kv, nm, false, &mut held_m, &mut from_m);
            for u in 0..nm {
                for (q, x) in key.iter_mut().enumerate() { *x = rm.miss_kv[q * CHUNK + u]; }
                let places: std::sync::Arc<[u32]> = held_m[from_m[u] as usize..from_m[u + 1] as usize].into();
                let d = rm.miss_of[u] as usize;
                rm.got[d] = Some(places.clone());
                rm.put(key, places);
            }
            rm.held = held_m;
        }
        // Every distinct key's places, in its order (`held`, `from`), as `holding` gives them.
        let mut held = self.held.borrow_mut();
        held.clear();
        let mut from = [0u32; CHUNK + 1];
        for d in 0..nd {
            from[d] = held.len() as u32;
            held.extend_from_slice(rm.got[d].as_deref().unwrap_or(&[]));
        }
        from[nd] = held.len() as u32;
        let base = pairs.len();
        for (&r, &d) in at[..n].iter().zip(&of[..n]) {
            let (lo, hi) = (from[d as usize], from[d as usize + 1]);
            if by_held {
                pairs.extend((lo..hi).map(|t| (r, t)));
            } else {
                pairs.extend(held[lo as usize..hi as usize].iter().map(|&p| (r, p)));
            }
        }
        self.lookups.add(nd as u64, tried, (pairs.len() - base) as u64);
    }

    /// A join's plain binds (`plain`, each `(probe column, slot)`) of the chunk's matches: the pairs (`matched`'s by
    /// `held`), and each held match's bound columns read once into `flat` (`w` wide, row-major), a column at a time.
    #[inline(never)]
    fn held_binds(&self, c: &Chunk<S>, binds: &[(usize, usize)], pairs: &mut Vec<(u16, u32)>, flat: &mut Vec<i64>) -> usize {
        self.matched(c, false, pairs, true);
        let held = self.held.borrow();
        let w = binds.iter().map(|&(col, _)| col + 1).max().unwrap_or(0);
        // Grown, not cleared: only the bound columns are written and read (`Flat`), so a chunk zeroes none of it (a
        // clear and fill a chunk was annotation_reachable's second largest cost by class).
        if flat.len() < held.len() * w {
            flat.resize(held.len() * w, 0);
        }
        let mut vals = self.gathered.borrow_mut();
        vals.resize(held.len(), 0);
        for &(col, _) in binds {
            self.probed.gather(col, &held, &mut vals);
            for (t, &v) in vals.iter().enumerate() {
                flat[t * w + col] = v;
            }
        }
        w
    }

    /// Of `pairs`, those its row program keeps (`kept`).
    fn kept(&self, c: &Chunk<S>, pairs: &mut Vec<(u16, u32)>, exists: bool) {
        kept(&self.prog, c, pairs, &self.probed, exists, &mut self.passed.borrow_mut());
    }

    /// Column `col` of the probe's place `p`.
    #[inline(always)]
    fn at(&self, p: u32, col: usize) -> i64 {
        self.probed.at(p, col)
    }

    /// `exists`'s rows of a probe with no tests: each distinct key's first holding candidate, the rows whose key it is
    /// set in `found`.
    #[inline(always)]
    fn exists_any(&self, c: &Chunk<S>, found: &mut [u64; WORDS], rows: &mut ProbeRows) {
        let ProbeRows { at, of, .. } = rows;
        let mut kv = self.kv.borrow_mut();
        let mut spans = self.spans.borrow_mut();
        let (n, nd) = self.spans(c, at, of, &mut kv, &mut spans);
        // Each distinct key's first holding candidate, and no candidate past it.
        let mut any = [0u64; WORDS];
        let (mut tried, mut held) = (0u64, 0u64);
        for &(d, lo, hi) in spans.iter() {
            let d = d as usize;
            if any[d / 64] >> (d % 64) & 1 != 0 {
                continue;
            }
            for p in lo..hi {
                tried += 1;
                if self.holds(p, &kv, d) {
                    any[d / 64] |= 1 << (d % 64);
                    break;
                }
            }
        }
        for (&r, &d) in at[..n].iter().zip(&of[..n]) {
            let hit = any[d as usize / 64] >> (d % 64) & 1;
            held += hit;
            found[(r as usize / 64) & (WORDS - 1)] |= hit << (r % 64);
        }
        self.lookups.add(nd as u64, tried, held);
        self.lookups.keys_of(&kv, self.keys.len() + self.ends.len(), nd);
        self.lookups.note_chunk(&kv, self.keys.len() + self.ends.len(), n, nd, &spans);
    }

    /// Of `c`'s live rows, those with a match (that passes the program's tests) no longer live where `no`, else
    /// those with none.
    #[inline(never)]
    fn exists(&self, c: &mut Chunk<S>, no: bool) {
        let mut found = [0u64; WORDS];
        // A program that filters (`RowProg::filters`: a probe's fused filters, its part made a semi-join past the
        // tail) is run on each match, as a join's matches are kept: a match exists where one passes it.
        let filters = self.prog.filters();
        if self.prog.tests.is_empty() && !filters {
            with_probe_rows(|rows| self.exists_any(c, &mut found, rows));
        } else {
            let mut pairs = self.pairs.borrow_mut();
            pairs.clear();
            self.find(c, false, &mut pairs);
            if filters {
                // As the walk's fused probe counts them: every match its program ran on (`passed[0]`, the walk's batch
                // of a binding's candidates), the rows with one it kept the part's rows out.
                let mut scratch = vec![0u64; 1 + self.prog.passed.len()];
                let n = pairs.len() as u64;
                kept(&self.prog, c, &mut pairs, &self.probed, false, &mut scratch);
                for &(r, _) in pairs.iter() {
                    found[(r as usize / 64) & (WORDS - 1)] |= 1u64 << (r % 64);
                }
                self.passed.borrow_mut()[0] += n;
            } else {
                self.kept(c, &mut pairs, true);
                for &(r, _) in pairs.iter() {
                    found[(r as usize / 64) & (WORDS - 1)] |= 1u64 << (r % 64);
                }
            }
        }
        for (l, f) in c.live.iter_mut().zip(found) {
            *l &= if no { !f } else { f };
        }
    }
}

/// A probe's places a chunk (`ProbeSetup::spans`, `holding`): each live row's place and its distinct key's, and each
/// key's first held match; each place read is one the probe set. Zeroed at each chunk's probe (8 KB), they cost more
/// than a probe of a few keys; a probe setup's own, allocated with it, cost more again (setups outnumber chunks).
struct ProbeRows {
    at: [u16; CHUNK],
    of: [u16; CHUNK],
    from: [u32; CHUNK + 1],
}

impl Default for ProbeRows {
    fn default() -> Self {
        ProbeRows { at: [0; CHUNK], of: [0; CHUNK], from: [0; CHUNK + 1] }
    }
}

std::thread_local! {
    /// The thread's probe places (`ProbeRows`), zeroed once.
    static PROBE_ROWS: core::cell::RefCell<Box<ProbeRows>> = core::cell::RefCell::new(Box::default());
}

/// `f` of the thread's probe places; a probe inside another's (a lookup's rows made by a join of their own) its own.
fn with_probe_rows<R>(f: impl FnOnce(&mut ProbeRows) -> R) -> R {
    let mut f = Some(f);
    let r = PROBE_ROWS.try_with(|cell| cell.try_borrow_mut().ok().map(|mut rows| (f.take().expect("once"))(&mut rows)));
    match r {
        Ok(Some(r)) => r,
        _ => (f.take().expect("once"))(&mut ProbeRows::default()),
    }
}

/// Of `pairs` (each a chunk row's place in `c` and its match's place, read through `x`), those `prog` keeps (its
/// tests passed; a join's, its operations' last bit and its arithmetic made too), in order: `pairs` cut to them, its
/// passed counts added to `passed`. `exists`: a semi- or anti-join's, its tests only.
pub(crate) fn kept<X: At, const S: usize>(prog: &RowProg, c: &Chunk<S>, pairs: &mut Vec<(u16, u32)>, x: &X, exists: bool, passed: &mut [u64]) {
    let mut put = 0;
    let mut at = 0;
    while at < pairs.len() {
        let m = (pairs.len() - at).min(BATCH);
        let mut keep = [0u64; BATCH / 64];
        {
            let r = Matches { c, pairs: &pairs[at..at + m], x };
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
/// `carry` and its binds (`plain`'s, each `(probe column, slot)`, else `prog`'s), a column at a time.
#[inline(always)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn give<X: At, N: Rest<S>, const S: usize>(carry: &[usize], plain: Option<&[(usize, usize)]>, prog: &RowProg, x: &X, c: &Chunk<S>, pairs: &[(u16, u32)], o: &mut Chunk<S>, next: &mut N) {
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
                for (v, &(r, _)) in to.iter_mut().zip(p) {
                    *v = from[r as usize & (CHUNK - 1)];
                }
            }
        }
        match plain {
            Some(binds) => {
                for &(col, slot) in binds {
                    for (v, &(_, pl)) in o.cols[slot][at..at + take].iter_mut().zip(p) {
                        *v = x.at(pl, col);
                    }
                }
            }
            None => {
                let m = Matches { c, pairs: p, x };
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
            next.take(o);
            o.n = 0;
        }
    }
}

/// A join's probe: each live row's matches its row program keeps, each a row of its slots and the match's binds,
/// given on a full chunk at a time.
pub struct Probe<D: Site = Program>(core::marker::PhantomData<D>);

impl<const S: usize, D: Site> Step<S> for Probe<D> {
    type Setup<'a> = ProbeSetup<'a, S, D>;
    #[inline(never)]
    fn run<N: Rest<S>>(s: &ProbeSetup<'_, S, D>, c: &mut Chunk<S>, next: &mut N) {
        // The chunk's matches first, each its row's place and the match's place (`pairs`), those its program keeps,
        // then the rows out a column at a time, a chunk of them full at a time.
        let mut pairs = s.pairs.borrow_mut();
        pairs.clear();
        let mut out = s.out.borrow_mut();
        match s.plain.as_deref() {
            // Plain binds: each held match's columns read once, its rows given from them (`Flat`) however many
            // rows share its key (a probe by a constant: every row's).
            Some(binds) => {
                let mut flat = s.flat.borrow_mut();
                let w = s.held_binds(c, binds, &mut pairs, &mut flat);
                s.passed.borrow_mut()[0] += pairs.len() as u64;
                give(&s.carry, Some(binds), &s.prog, &Flat { t: &flat, w }, c, &pairs, &mut out, next);
            }
            None => {
                s.find(c, false, &mut pairs);
                s.kept(c, &mut pairs, false);
                give(&s.carry, None, &s.prog, &s.probed, c, &pairs, &mut out, next);
            }
        }
    }

    fn end<N: Rest<S>>(s: &ProbeSetup<'_, S, D>, next: &mut N) {
        let mut held = s.out.borrow_mut();
        let o: &mut Chunk<S> = &mut held;
        if o.n > 0 {
            let n = o.n;
            o.set_all_live(n);
            next.take(o);
            o.n = 0;
        }
    }
}

/// An anti-join's probe: rows with a match are no longer live.
pub struct Anti<D: Site = Program>(core::marker::PhantomData<D>);

impl<const S: usize, D: Site> Step<S> for Anti<D> {
    type Setup<'a> = ProbeSetup<'a, S, D>;
    #[inline(never)]
    fn run<N: Rest<S>>(s: &ProbeSetup<'_, S, D>, c: &mut Chunk<S>, next: &mut N) {
        s.exists(c, true);
        next.take(c);
    }
}

/// An aggregate over each live row's matches (the program's `aggregate`, mode `AGG`): their count, or the sum, least
/// or most of their column `col`; bound into `slot` (`bind`), else a row whose slot `slot` is not it no longer live.
/// A least or most of no match is no row; a sum past 64 bits sets `over` (the program's counter: its stratum's rows
/// are then the host's).
pub struct Agg<D: Site = Program>(core::marker::PhantomData<D>);
pub struct AggSetup<'a, const S: usize, D: Site = Program> {
    pub probe: ProbeSetup<'a, S, D>,
    /// 0 a count, 1 a sum, 2 the least, 3 the most.
    pub kind: u32,
    /// The probe's column of the value folded (none for a count).
    pub col: Option<usize>,
    pub bind: bool,
    pub slot: usize,
    pub over: core::cell::Cell<bool>,
    /// A bounded least or most (decision 0511): the bound's value, and whether it is strict. Only the values on its
    /// side are folded (below it for the most, above it for the least), as the walk's bounded step folds them. A probe's
    /// range may narrow its matches to it (`class_site`'s aggregate); each is tested here all the same.
    pub bound: Option<(Val, bool)>,
    /// A chunk's distinct keys' folds (`Agg::run`'s), each key's value and whether it has one: kept, grown not cleared.
    pub folds: core::cell::RefCell<Vec<(i64, bool)>>,
}

impl<const S: usize, D: Site> Step<S> for Agg<D> {
    type Setup<'a> = AggSetup<'a, S, D>;
    #[inline(never)]
    fn run<N: Rest<S>>(s: &AggSetup<'_, S, D>, c: &mut Chunk<S>, next: &mut N) {
        let p = &s.probe;
        // No test of a match against its row: each distinct key's matches folded once (`holding`, a key the chunk's
        // rows share read once), each row given its key's fold, as the walk's summary of a key (`Summary`, its bag)
        // is made once. A row a pair each match and a fold each row read a key's group again for every row holding
        // it: `import_last`'s max over its own key, 1.13 s against the walk's 0.05 s on `all`. Not a bounded least or
        // most (`bound`): its bound is each row's, and only the values on its side are folded.
        if p.prog.tests.is_empty() && s.bound.is_none() {
            Self::by_key(s, c);
            next.take(c);
            return;
        }
        let mut pairs = p.pairs.borrow_mut();
        pairs.clear();
        p.find(c, false, &mut pairs);
        if !p.prog.tests.is_empty() {
            p.kept(c, &mut pairs, true);
        }
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        // Each live row's matches, in its order: the pairs are in the rows' order.
        let mut q = 0;
        for &r in &at[..n] {
            let (mut cnt, mut sum, mut mn, mut mx, mut any, mut over) = (0i64, 0i64, 0i64, 0i64, false, false);
            // The bound's value for this row, and which side of it is folded: below for the most, above for the least.
            let limit = s.bound.map(|(v, strict)| {
                let l = match v {
                    Val::Slot(x) => c.cols[x][r as usize],
                    Val::Const(k) => k,
                };
                (l, strict)
            });
            let most = s.kind == 3;
            while q < pairs.len() && pairs[q].0 == r {
                if let (Some((l, strict)), Some(col)) = (limit, s.col) {
                    let x = p.at(pairs[q].1, col);
                    let inside = match (most, strict) {
                        (true, true) => x < l,
                        (true, false) => x <= l,
                        (false, true) => x > l,
                        (false, false) => x >= l,
                    };
                    if !inside {
                        q += 1;
                        continue;
                    }
                }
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
        next.take(c);
    }
}

impl<D: Site> Agg<D> {
    /// `run`'s fold of a chunk whose matches pass no test against their rows: the chunk's distinct keys' matches
    /// (`ProbeSetup::spans`, `holding`), each key's folded once, then each live row its key's value.
    #[inline(never)]
    fn by_key<const S: usize>(s: &AggSetup<'_, S, D>, c: &mut Chunk<S>) {
        let p = &s.probe;
        // The chunk's places, the thread's (`with_probe_rows`).
        with_probe_rows(|rows| {
            let ProbeRows { at, of, from } = rows;
            let mut kv = p.kv.borrow_mut();
            let mut spans = p.spans.borrow_mut();
            let (m, nd) = p.spans(c, at, of, &mut kv, &mut spans);
            // No candidates (`spans`: an empty probed): every live row's group is empty.
            let n = if m == 0 { c.live_rows(at) } else { m };
            let mut folds = s.folds.borrow_mut();
            if folds.len() < nd {
                folds.resize(nd, (0, false));
            }
            if m > 0 {
                let mut held = p.held.borrow_mut();
                let tried = p.holding(&spans, &kv, nd, false, &mut held, from);
                for (d, f) in folds[..nd].iter_mut().enumerate() {
                    let group = &held[from[d] as usize..from[d + 1] as usize];
                    *f = match (s.kind, s.col) {
                        (0, _) => (group.len() as i64, true),
                        (_, None) => (0, false),
                        (1, Some(col)) => {
                            let (mut sum, mut over) = (0i64, false);
                            for &q in group {
                                let (y, o) = sum.overflowing_add(p.probed.at(q, col));
                                over |= o;
                                sum = y;
                            }
                            if over {
                                s.over.set(true);
                            }
                            (sum, !over)
                        }
                        (2, Some(col)) => group.iter().map(|&q| p.probed.at(q, col)).min().map_or((0, false), |v| (v, true)),
                        (_, Some(col)) => group.iter().map(|&q| p.probed.at(q, col)).max().map_or((0, false), |v| (v, true)),
                    };
                }
                let matches: u64 = of[..n].iter().map(|&d| u64::from(from[d as usize + 1] - from[d as usize])).sum();
                p.lookups.add(nd as u64, tried, matches);
                p.lookups.keys_of(&kv, p.keys.len() + p.ends.len(), nd);
                p.lookups.note_chunk(&kv, p.keys.len() + p.ends.len(), m, nd, &spans);
            }
            for (&r, &d) in at[..n].iter().zip(&of[..n]) {
                let (v, has) = if m == 0 { (0, s.kind == 0) } else { folds[d as usize] };
                let r = r as usize;
                let keep = has
                    && if s.bind {
                        c.cols[s.slot][r] = v;
                        true
                    } else {
                        c.cols[s.slot][r] == v
                    };
                if !keep {
                    c.live[r / 64] &= !(1 << (r % 64));
                }
            }
        });
    }
}

/// A semi-join's probe: rows with no match are no longer live.
pub struct Semi<D: Site = Program>(core::marker::PhantomData<D>);

impl<const S: usize, D: Site> Step<S> for Semi<D> {
    type Setup<'a> = ProbeSetup<'a, S, D>;
    #[inline(never)]
    fn run<N: Rest<S>>(s: &ProbeSetup<'_, S, D>, c: &mut Chunk<S>, next: &mut N) {
        s.exists(c, false);
        next.take(c);
    }
}

/// A class: a source and its steps, run over each chunk in turn.
pub struct Join<T>(core::marker::PhantomData<T>);

/// Where a class's time goes, step by step (a site's step clock: setfix's `StepClock`): `to` enters place `at` (the
/// source 0, part `k` after it `k`, the sink last) and gives back the place it left. `()` keeps none, and its calls
/// are no code.
pub trait Clock {
    fn to(&self, at: usize) -> usize;
}

impl Clock for () {
    #[inline(always)]
    fn to(&self, _at: usize) -> usize {
        0
    }
}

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
                Self::run_clocked::<S, ()>(counts, &(), $src, $($step),*)
            }

            /// `run_counted`, each part's own time charged to its place on `clock` (`Clock`): the time in a part
            /// less the time in the parts it hands its rows to.
            pub fn run_clocked<const S: usize, Clk: Clock>(counts: &[core::cell::Cell<u64>; STEPS_MOST], clock: &Clk, $src: &<$src as Source<S>>::Setup<'_>, $($step: &<$step as Step<S>>::Setup<'_>),*)
            where
                $src: Source<S>,
                $($step: Step<S>,)*
            {
                let chain = join!(@then counts, clock, 0usize; $($step),*);
                drive::<$src, _, Clk, S>(counts, clock, $src, chain);
            }
        }
    };
    (@then $n:ident, $k:ident, $at:expr; ) => { Done };
    (@then $n:ident, $k:ident, $at:expr; $first:ident $(, $rest:ident)*) => {
        Then::<$first, _, Clk, S> { s: $first, at: $at, counts: $n, clock: $k, next: join!(@then $n, $k, $at + 1; $($rest),*) }
    };
}

/// A class's chain run (`Join::run_clocked`'s work, over `S` slots): every chunk of source `Src` (its setup `src`)
/// through `chain` (`Then`'s nesting of its steps), then each step's end through the steps after it. The source's time
/// is charged to place 0 of `clock`. Compiled for each class: its steps' code with the steps after them known.
#[inline(always)]
pub fn drive<Src: Source<S>, N: Rest<S>, K: Clock, const S: usize>(_counts: &[core::cell::Cell<u64>; STEPS_MOST], clock: &K, src: &Src::Setup<'_>, mut chain: N) {
    // From the thread's pool (`Chunk::boxed`), its memory the pool's again when dropped.
    let mut c = Chunk::<S>::boxed();
    let was = clock.to(0);
    Src::each(src, &mut c, &mut chain);
    chain.ends();
    clock.to(was);
}

/// A class's chain (`drive`'s, over `SLOTS` slots): `counts` and `clock`, then each part's type and setup, the
/// source's first and the emit's last. The generated classes expand it each in a module of its own (`classes::c<i>`).
macro_rules! run_chain {
    ($counts:expr, $clock:expr; ($st:ty, $s:expr) $(, ($t:ty, $v:expr))*) => {{
        let (counts, clock) = ($counts, $clock);
        let chain = $crate::parts::run_chain!(@then counts, clock, 0usize; $(($t, $v)),*);
        $crate::parts::drive::<$st, _, _, SLOTS>(counts, clock, $s, chain);
    }};
    (@then $n:ident, $k:ident, $at:expr; ) => { $crate::parts::Done };
    (@then $n:ident, $k:ident, $at:expr; ($t:ty, $v:expr) $(, ($rt:ty, $rv:expr))*) => {
        $crate::parts::Then::<$t, _, _, SLOTS> { s: $v, at: $at, counts: $n, clock: $k, next: $crate::parts::run_chain!(@then $n, $k, $at + 1; $(($rt, $rv)),*) }
    };
}
pub(crate) use run_chain;

/// The most steps a class has (`Join::run_counted`'s counts).
pub const STEPS_MOST: usize = 20;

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

    /// A chunk's lookups as noted (`Lookups::noting`): each distinct key (two columns, `CHUNK` apart) with the
    /// candidates its spans hold, then the rows that shared a key; nothing where not noting.
    #[test]
    fn a_chunks_lookups_are_noted_key_by_key_with_the_rows_that_shared_them() {
        let mut kv = vec![0i64; 2 * CHUNK];
        (kv[0], kv[CHUNK]) = (7, 70);
        (kv[1], kv[CHUNK + 1]) = (8, 80);
        // Key 0's candidates in two spans (3 and 2), key 1's in one (4); five rows asked them.
        let spans = [(0u16, 10u32, 13u32), (1, 20, 24), (0, 30, 32)];
        let quiet = Lookups::default();
        quiet.note_chunk(&kv, 2, 5, 2, &spans);
        let got = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let l = Lookups::default();
        let into = got.clone();
        l.noting(Box::new(move |n| into.lock().unwrap().push(match n {
            Note::Key(k, r) => format!("{k:?} {r}"),
            Note::Shared(m) => format!("shared {m}"),
        })));
        l.note_chunk(&kv, 2, 5, 2, &spans);
        assert_eq!(*got.lock().unwrap(), ["[7, 70] 5", "[8, 80] 4", "shared 3"]);
    }

    /// `Distinct::of` over chunks of keys all distinct, then of few keys each shared by many rows: every row's place
    /// holds its key, while it looks for shared keys and while it skips; after the skip it finds the shared ones again.
    #[test]
    fn distinct_places_hold_each_rows_key_whether_it_looks_or_skips() {
        let mut d = Distinct::default();
        let width = 2;
        let (distinct_chunks, shared) = (10usize, 7i64);
        let mut skipped = 0;
        for chunk in 0..(distinct_chunks + 3 * SKIP as usize) {
            let mut kv = vec![0i64; width * CHUNK];
            for j in 0..CHUNK {
                let k = if chunk < distinct_chunks { (chunk * CHUNK + j) as i64 } else { j as i64 % shared };
                kv[j] = k;
                kv[CHUNK + j] = -k - 1;
            }
            let rows = kv.clone();
            let mut of = [0u16; CHUNK];
            let nd = d.of(&mut kv, width, CHUNK, &mut of);
            for j in 0..CHUNK {
                let p = of[j] as usize;
                assert!(p < nd, "chunk {chunk} row {j}: place {p} of {nd}");
                assert_eq!((kv[p], kv[CHUNK + p]), (rows[j], rows[CHUNK + j]), "chunk {chunk} row {j}'s key at its place");
            }
            if chunk >= distinct_chunks && nd == CHUNK {
                skipped += 1;
            }
            // Past the longest a skip that began among the distinct chunks lasts, the shared keys are found.
            if chunk > distinct_chunks + SKIP as usize {
                assert_eq!(nd, shared as usize, "chunk {chunk}: the shared keys, looked for again");
            }
        }
        assert!(skipped <= SKIP as usize, "at most one skip's chunks taken as they come: {skipped}");
    }

    /// A class's rows, row by row.
    fn rows(out: &Out) -> Vec<i64> {
        let cols = out.cols();
        (0..out.len()).flat_map(|r| cols.iter().map(move |c| c[r])).collect()
    }

    /// A relation of `n` rows of 3 columns, `(i, i % 7, i % 5)`.
    fn rel(block: &Block, n: i64) -> &Relation {
        let spec = Spec { widths: vec![8; 3], sort: None, indexes: Vec::new(), min_log: 4 };
        let rel = Relation::create(block, &spec, None);
        let lock = Mutex::new(());
        let flat: Vec<i64> = (0..n).flat_map(|i| [i, i % 7, i % 5]).collect();
        RelW { block, rel, lock: &lock }.extend(&flat);
        rel
    }

    /// `Scan`, `Filter` and `Emit` over more than a chunk: the rows a filter keeps, as the rows themselves say.
    #[test]
    fn a_scan_and_its_tests_emit_the_rows_that_pass() {
        let block = Block::anon(kind::FACTS, 16 << 20);
        let n = 5_000;
        let r = rel(&block, n);
        let out = Out::new(2, 16);
        let scan = ScanSetup::binding(r, &[(0, 0), (1, 1), (2, 2)]);
        // Slot 1 equal to 3, and slot 2 less than slot 1: two compares and their and.
        let read = |src| crate::rowprog::Read { src, doc: false };
        let prog = RowProg {
            cols: vec![read(Src::Slot(1)), read(Src::Slot(2))],
            pars: vec![read(Src::Const(3))],
            ops: vec![[0, 0, 0x8000_0000, 64 << 8], [0, 1, 0, 2 | 64 << 8], [3, 0, 1, 0]],
            last: Some(2),
            passed: vec![Some(0), Some(2)],
            ..RowProg::default()
        };
        let filter = FilterSetup::new(prog);
        let emit = EmitSetup { slots: vec![0, 2], out: &out };
        Join::<(Scan, Filter, Emit)>::run::<3>(&scan, &filter, &emit);
        drop(emit);
        let out = rows(&out);
        let want: Vec<i64> = (0..n).filter(|i| i % 7 == 3 && i % 5 < i % 7).flat_map(|i| [i, i % 5]).collect();
        assert_eq!((out.len(), out[..8.min(out.len())].to_vec()), (want.len(), want[..8].to_vec()));
        assert!(out == want);
        let eq = (0..n).filter(|i| i % 7 == 3).count() as u64;
        assert_eq!(*filter.passed.borrow(), vec![n as u64, eq, want.len() as u64 / 2]);
    }

    /// A relation of `rows`, its hashed index on its column 0 built (`node_keyed`'s tests').
    fn indexed<'b>(block: &'b Block, rows: &[[i64; 2]]) -> &'b Relation {
        let spec = Spec { widths: vec![8; 2], sort: None, indexes: Vec::new(), min_log: 4 };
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

    /// `Scan, Agg` over more than a chunk, each key held by many rows (`rel`'s `i % 7`) and key 0 by no match: each
    /// fold (a count, a sum, the least, the most) bound, and a count tested, as each row's own group gives it; each
    /// chunk's distinct keys looked up once (`Agg::by_key`), not a row at a time, and every row's matches counted.
    #[test]
    fn an_aggregate_folds_each_distinct_key_once_and_gives_each_row_its_keys_fold() {
        let block = Block::anon(kind::FACTS, 16 << 20);
        let n = 5_000;
        let a = rel(&block, n);
        // Key k holds k rows, `(k, 10 k + r)`: key 0 none.
        let group: Vec<[i64; 2]> = (0..7).flat_map(|k| (0..k).map(move |r| [k, 10 * k + r])).collect();
        let bb = Block::anon(kind::FACTS, 16 << 20);
        let b = indexed(&bb, &group);
        let fold = |kind: u32, k: i64| -> Option<i64> {
            let vs: Vec<i64> = group.iter().filter(|g| g[0] == k).map(|g| g[1]).collect();
            match kind {
                0 => Some(vs.len() as i64),
                1 => Some(vs.iter().sum()),
                2 => vs.iter().copied().min(),
                _ => vs.iter().copied().max(),
            }
        };
        for (kind, bind) in [(0, true), (1, true), (2, true), (3, true), (0, false)] {
            let out = Out::new(2, 16);
            let scan = ScanSetup::binding(a, &[(0, 0), (1, 1), (2, 2)]);
            // Bound into slot 3; tested against slot 2 (`i % 5`).
            let slot = if bind { 3 } else { 2 };
            let probe = ProbeSetup::<4>::new(b, 0, vec![(Val::Slot(1), 0)], vec![1], RowProg::default());
            probe.lookups.counting();
            let agg = AggSetup { probe, kind, col: (kind != 0).then_some(1), bind, slot, over: Default::default(), bound: None, folds: Default::default() };
            let emit = EmitSetup { slots: vec![0, slot], out: &out };
            Join::<(Scan, Agg, Emit)>::run::<4>(&scan, &agg, &emit);
            drop(emit);
            let want: Vec<i64> = (0..n)
                .filter_map(|i| {
                    let v = fold(kind, i % 7)?;
                    (bind || v == i % 5).then_some([i, v])
                })
                .flatten()
                .collect();
            assert!(rows(&out) == want, "fold {kind}, bind {bind}: {} values against {}", rows(&out).len(), want.len());
            let chunks = (n as usize).div_ceil(CHUNK) as u64;
            assert_eq!(agg.probe.lookups.asks.get(), 7 * chunks, "fold {kind}: a chunk's seven keys looked up once each");
            let matches: u64 = (0..n).map(|i| (i % 7) as u64).sum();
            assert_eq!(agg.probe.lookups.found.get(), matches, "fold {kind}: every row's matches counted");
        }
    }

    /// A document read (`Read::doc`) reads the site's documents (`Docs`), in a map and in a filter: a node cell's
    /// document is its page's, which its value's top half is not (decision 0724 §9). Read as the top half, every cell
    /// of a based chunk was document 0, and `docof($f) < $d` kept rows the walk dropped.
    #[test]
    fn a_document_read_reads_the_sites_documents() {
        use crate::rowprog::{Docs, Read, RowProg, Src};
        let block = Block::anon(kind::FACTS, 16 << 20);
        let n = 1_000;
        let a = rel(&block, n);
        // A page of 100 cells a document, as a chunk's cells number them.
        let docs = Some(Docs(std::sync::Arc::new(|v: i64| v / 100)));
        let doc_of = |k| Read { src: Src::Slot(k), doc: true };
        let out = Out::new(2, 16);
        let scan = ScanSetup::binding(a, &[(0, 0), (1, 1), (2, 2)]);
        let map = MapSetup { binds: vec![(doc_of(0), 3)], docs: docs.clone() };
        // The document of slot 0 below 3.
        let filter = FilterSetup::new(RowProg {
            cols: vec![doc_of(0)],
            pars: vec![Read { src: Src::Const(3), doc: false }],
            ops: vec![[0, 0, 0x8000_0000, (64 << 8) | 2]],
            last: Some(0),
            docs,
            ..RowProg::default()
        });
        let emit = EmitSetup { slots: vec![0, 3], out: &out };
        Join::<(Scan, Map, Filter, Emit)>::run::<4>(&scan, &map, &filter, &emit);
        drop(emit);
        let want: Vec<i64> = (0..300).flat_map(|i| [i, i / 100]).collect();
        assert_eq!(rows(&out), want);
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

/// SPIKE (searches shared across chunks, "Pricing a Join's Searches" step 6): a probe's held places by key, kept
/// across its chunks (`ProbeSetup::remembering`), so a key a later chunk asks again is not searched again. Only for a
/// relation fixed while the probe's runs last (the site's to say). Where the table lives is its coordination cost:
/// - `Run`: the probe's own, for its run's chunks: no coordination;
/// - `Walk`: its own, read after a table its step's earlier runs left (`frozen`), read without a lock; its keys merged
///   in once, as its run ends (one lock, a copy);
/// - `Shared`: the step's one table, each ask and each new key under its lock.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Remember { Run, Walk, Shared }

type Places<V> = std::collections::HashMap<Box<[i64]>, V, foldhash::fast::FixedState>;

/// A step's tables across its runs (`Remember::Walk`, `Shared`), and their counts.
pub struct Remembered<V = std::sync::Arc<[u32]>> {
    pub mode: Remember,
    frozen: std::sync::Mutex<Option<std::sync::Arc<Places<V>>>>,
    shared: std::sync::Mutex<Places<V>>,
    /// Keys answered by the table, by a frozen table of earlier runs, searched; merges, and ns in merges and locks.
    pub tally: std::sync::Mutex<RememberTally>,
    /// Off for the rest of the run: its first `TRIAL` asks hit less than a quarter of the time (`Remembering::get`).
    pub off: std::sync::atomic::AtomicBool,
    /// Whether it is let go where its first asks rarely hit (`off`): not where its step was chosen for it.
    pub trial: bool,
}

/// The asks a table is tried for before it is kept or let go (`Remembered::off`).
pub const TRIAL: u64 = 4096;

#[derive(Default, Clone, Copy, Debug)]
pub struct RememberTally { pub hits: u64, pub frozen_hits: u64, pub misses: u64, pub merges: u64, pub merge_ns: u64, pub lock_ns: u64 }

impl<V> Remembered<V> {
    pub fn new(mode: Remember, trial: bool) -> Self {
        Remembered { mode, frozen: Default::default(), shared: std::sync::Mutex::new(Places::default()), tally: Default::default(), off: Default::default(), trial }
    }
    /// Its tables emptied: the relation they answer changed.
    pub fn forget(&self) {
        *self.frozen.lock().unwrap() = None;
        self.shared.lock().unwrap().clear();
    }
}

/// A probe's own table (`ProbeSetup::remember`).
pub(crate) struct Remembering<V: Clone = std::sync::Arc<[u32]>> {
    to: std::sync::Arc<Remembered<V>>,
    mine: Places<V>,
    frozen: Option<std::sync::Arc<Places<V>>>,
    tally: RememberTally,
    /// A chunk's keys not held, gathered key by key (`CHUNK` a key), and each one's distinct key there.
    pub(crate) miss_kv: Vec<i64>,
    pub(crate) miss_of: Vec<u16>,
    held: Vec<u32>,
    pub(crate) got: Vec<Option<V>>,
}

impl<V: Clone> Remembering<V> {
    pub(crate) fn new(to: std::sync::Arc<Remembered<V>>, width: usize) -> Self {
        let frozen = (to.mode == Remember::Walk).then(|| to.frozen.lock().unwrap().clone()).flatten();
        Remembering { to, mine: Places::default(), frozen, tally: RememberTally::default(), miss_kv: vec![0; width * CHUNK], miss_of: Vec::new(), held: Vec::new(), got: Vec::new() }
    }

    /// Whether the table is still asked (`Remembered::off`).
    pub(crate) fn on(&self) -> bool { !self.to.off.load(std::sync::atomic::Ordering::Relaxed) }

    pub(crate) fn get(&mut self, key: &[i64]) -> Option<V> {
        let asks = self.tally.hits + self.tally.misses;
        if self.to.trial && asks == TRIAL && self.tally.hits * 4 < asks {
            self.to.off.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        match self.to.mode {
            Remember::Shared => {
                let t0 = std::time::Instant::now();
                let hit = self.to.shared.lock().unwrap().get(key).cloned();
                self.tally.lock_ns += t0.elapsed().as_nanos() as u64;
                if hit.is_some() { self.tally.hits += 1 } else { self.tally.misses += 1 }
                hit
            }
            Remember::Run | Remember::Walk => {
                if let Some(a) = self.mine.get(key) {
                    self.tally.hits += 1;
                    return Some(a.clone());
                }
                if let Some(a) = self.frozen.as_ref().and_then(|m| m.get(key)) {
                    self.tally.hits += 1;
                    self.tally.frozen_hits += 1;
                    return Some(a.clone());
                }
                self.tally.misses += 1;
                None
            }
        }
    }
    pub(crate) fn put(&mut self, key: &[i64], places: V) {
        match self.to.mode {
            Remember::Shared => {
                let t0 = std::time::Instant::now();
                self.to.shared.lock().unwrap().insert(key.into(), places);
                self.tally.lock_ns += t0.elapsed().as_nanos() as u64;
            }
            Remember::Run | Remember::Walk => { self.mine.insert(key.into(), places); }
        }
    }
}

impl<V: Clone> Drop for Remembering<V> {
    fn drop(&mut self) {
        if self.to.mode == Remember::Walk && !self.mine.is_empty() {
            let t0 = std::time::Instant::now();
            let mut g = self.to.frozen.lock().unwrap();
            let mut m: Places<V> = match g.take() {
                Some(m) => std::sync::Arc::try_unwrap(m).unwrap_or_else(|m| (*m).clone()),
                None => Places::default(),
            };
            for (k, v) in self.mine.drain() { m.entry(k).or_insert(v); }
            *g = Some(std::sync::Arc::new(m));
            drop(g);
            self.tally.merge_ns += t0.elapsed().as_nanos() as u64;
            self.tally.merges += 1;
        }
        let t = self.tally;
        let mut s = self.to.tally.lock().unwrap();
        s.hits += t.hits;
        s.frozen_hits += t.frozen_hits;
        s.misses += t.misses;
        s.merges += t.merges;
        s.merge_ns += t.merge_ns;
        s.lock_ns += t.lock_ns;
    }
}
