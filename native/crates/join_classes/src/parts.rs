//! The parts: a source of chunks, steps over them, and the end that writes a class's rows.

use crate::chunk::{CHUNK, Chunk, WORDS};
use crate::few::Few;
use crate::rowprog::{BATCH, Bind, Read, RowProg, Rows, Src};
use crate::site::{ProgramSite, Site};
use core::marker::PhantomData;

/// What makes a class's chunks: its first step.
pub trait Source<const S: usize> {
    type Setup<'a>;
    /// What it writes while its run runs (`Join::run_timed` makes it on the run's stack, before the first chunk): its
    /// setup only reads.
    type Room;
    fn room() -> Self::Room;
    /// Each chunk it makes, given to `next`.
    fn each<N: FnMut(&mut Chunk<S>)>(s: &Self::Setup<'_>, room: &mut Self::Room, c: &mut Chunk<S>, next: &mut N);
}

/// A step over a chunk: what it makes from the chunk's live rows given to `next` (the chunk itself, for a test).
pub trait Step<const S: usize> {
    type Setup<'a>;
    /// What it writes while its run runs (`Source::Room`'s).
    type Room;
    fn room() -> Self::Room;
    fn run<N: FnMut(&mut Chunk<S>)>(s: &Self::Setup<'_>, room: &mut Self::Room, c: &mut Chunk<S>, next: &mut N);
    /// Its source done: what it holds back given to `next` (a probe's chunk of matches not yet full).
    #[inline(always)]
    fn end<N: FnMut(&mut Chunk<S>)>(_s: &Self::Setup<'_>, _room: &mut Self::Room, _next: &mut N) {}
}

/// A relation's rows, its dead rows not live, through its row program (`prog`, its columns `cols` of the relation):
/// a chunk of its columns read where they lie (as its site holds them, `D`), its tests and operations over them, its
/// binds into their slots.
pub struct Scan<D = ProgramSite>(PhantomData<D>);
pub struct ScanSetup<'a, D: Site = ProgramSite> {
    pub rel: D::Rel<'a>,
    pub cols: Few<usize, SCAN_COLS>,
    pub prog: RowProg<'a>,
    /// Its plain binds, each `(relation column, slot)`, read straight into their slots (`RowProg::is_plain`).
    plain: Option<Few<(usize, usize), 16>>,
    /// Its rows (the first), and each passed count (`RowProg::filter`).
    pub passed: core::cell::RefCell<Few<u64, PASSED>>,
}

/// A part's counters at most: its matches, then each passed count (`RowProg::passed`'s 16).
pub const PASSED: usize = 17;

/// A part's counters, all 0: its matches, then each of `prog`'s passed counts.
fn counters(prog: &RowProg) -> core::cell::RefCell<Few<u64, PASSED>> {
    core::cell::RefCell::new((0..=prog.npassed()).map(|_| 0).collect())
}

impl<'a, D: Site> ScanSetup<'a, D> {
    pub fn new(rel: D::Rel<'a>, cols: &[usize], prog: RowProg<'a>) -> Self {
        let plain = prog.is_plain().then(|| prog.binds().iter().map(|&(b, slot)| match b {
            Bind::Read(Read { src: Src::Col(c), .. }) => (cols[c], slot),
            _ => unreachable!("a plain program's binds are columns"),
        }).collect());
        let passed = counters(&prog);
        ScanSetup { rel, cols: Few::of(cols), prog, plain, passed }
    }

    /// A scan of `rel` by a record of binds alone (`rowprog::plain_record`'s), and nothing else.
    pub fn binding(rel: D::Rel<'a>, rec: &'a rerail_ukl_rust::join_program::Stage) -> Self {
        let (cols, prog) = crate::class::record_prog(rec, &[]).expect("a record of binds");
        ScanSetup::new(rel, &cols, prog)
    }
}

/// The columns a scan's program reads at most (its room's).
pub const SCAN_COLS: usize = 24;

/// A scan's room (`Source::Room`, on its run's stack): a chunk of its columns, a column of `CHUNK` each, where its
/// program is not plain; each written before read.
pub struct ScanRoom {
    cols: core::mem::MaybeUninit<[i64; SCAN_COLS * CHUNK]>,
}

impl ScanRoom {
    #[inline(always)]
    pub fn new() -> Self {
        ScanRoom { cols: core::mem::MaybeUninit::uninit() }
    }

    /// Its columns: plain integers, a column's `[0, len)` written (`read_range`) before the program reads it.
    #[inline(always)]
    fn cols(&mut self) -> &mut [i64; SCAN_COLS * CHUNK] {
        // SAFETY: as above: no value is read before it is written.
        unsafe { &mut *self.cols.as_mut_ptr() }
    }
}

impl Default for ScanRoom {
    fn default() -> Self {
        Self::new()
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
    type Room = ScanRoom;
    #[inline(always)]
    fn room() -> ScanRoom {
        ScanRoom::new()
    }
    #[inline(always)]
    fn each<N: FnMut(&mut Chunk<S>)>(s: &ScanSetup<'_, D>, room: &mut ScanRoom, c: &mut Chunk<S>, next: &mut N) {
        let n = D::len(s.rel);
        let scratch = room.cols();
        let mut at = 0usize;
        while at < n {
            let len = (n - at).min(CHUNK);
            match &s.plain {
                Some(binds) => {
                    for &(col, slot) in binds {
                        D::read_range(s.rel, col, at as u32, &mut c.cols[slot][..len]);
                    }
                }
                None => {
                    for (i, &col) in s.cols.iter().enumerate() {
                        D::read_range(s.rel, col, at as u32, &mut scratch[i * CHUNK..i * CHUNK + len]);
                    }
                }
            }
            c.set_all_live(len);
            // Its dead rows' bits, a word at a time (`at` is a multiple of 64: CHUNK is).
            let first = at / 64;
            for k in 0..len.div_ceil(64).min(WORDS) {
                c.live[k] &= !D::dead(s.rel, first + k);
            }
            if s.plain.is_none() {
                let r = Scanned { cols: &scratch[..] };
                let mut keep = [0u64; BATCH / 64];
                s.prog.tested(&r, len, &mut keep);
                for (k, l) in keep.iter_mut().zip(&c.live) {
                    *k &= l;
                }
                s.prog.filter(&r, len, &mut keep, &mut s.passed.borrow_mut());
                c.live = keep;
                let binds = s.prog.binds();
                for (k, &w) in keep.iter().enumerate().take(len.div_ceil(64)) {
                    let mut w = w;
                    while w != 0 {
                        let j = k * 64 + w.trailing_zeros() as usize;
                        s.prog.bind(&binds, &r, j, |slot, v| c.cols[slot][j] = v);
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
    type Room = ();
    #[inline(always)]
    fn room() {}
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &CmpSetup, _: &mut Self::Room, c: &mut Chunk<S>, next: &mut N) {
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
pub struct FilterSetup<'a> {
    pub prog: RowProg<'a>,
    /// Its rows in (the first), and each passed count (`RowProg::filter`).
    pub passed: core::cell::RefCell<Few<u64, PASSED>>,
}

impl<'a> FilterSetup<'a> {
    pub fn new(prog: RowProg<'a>) -> Self {
        let passed = counters(&prog);
        FilterSetup { prog, passed }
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
    type Setup<'a> = FilterSetup<'a>;
    type Room = ();
    #[inline(always)]
    fn room() {}
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &FilterSetup<'_>, _: &mut Self::Room, c: &mut Chunk<S>, next: &mut N) {
        let at = c.live();
        let n = at.len();
        let mut keep = [0u64; BATCH / 64];
        crate::rowprog::set_first(&mut keep, n);
        let mut binds = [(0usize, 0i64); 17];
        {
            let r = Live { c, at: &at[..n] };
            s.prog.filter(&r, n, &mut keep, &mut s.passed.borrow_mut());
        }
        // Its live rows less those it drops; its binds of those it keeps, in place.
        let mut live = [0u64; WORDS];
        let pb = s.prog.binds();
        for j in 0..n {
            if keep[j / 64] >> (j % 64) & 1 == 0 {
                continue;
            }
            let row = at[j] as usize;
            live[row / 64] |= 1 << (row % 64);
            if !pb.is_empty() {
                let mut m = 0;
                s.prog.bind(&pb, &Live { c, at: &at[..n] }, j, |slot, v| {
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
    pub binds: Few<(crate::rowprog::Read, usize), 16>,
}

impl<const S: usize> Step<S> for Map {
    type Setup<'a> = MapSetup;
    type Room = ();
    #[inline(always)]
    fn room() {}
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &MapSetup, _: &mut Self::Room, c: &mut Chunk<S>, next: &mut N) {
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
    type Room = ();
    #[inline(always)]
    fn room() {}
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(_s: &(), _: &mut Self::Room, c: &mut Chunk<S>, next: &mut N) {
        next(c);
    }
}

/// A class's rows, where its consumer reads them: written into the table its job's count placed (`Out::into_cols`:
/// column-major, a column's room `cap` rows after another's), as many as its room holds, the rows past it counted and
/// not written (a grown table's: the gate then runs it again at its count); or counted alone (`Out::counting`: a
/// count's, the table placed from it). It holds no rows of its own.
/// The slots a class's rows have at most (`Out`'s, `EmitSetup`'s).
pub const OUT_SLOTS: usize = 16;

pub struct Out {
    width: usize,
    /// The consumer's table: column `c`'s row `r` at `dst + at[c] * cap + r`; null, none.
    dst: *mut i64,
    cap: usize,
    at: Few<usize, OUT_SLOTS>,
    /// The rows it writes there at most (`cap`, or fewer: `with_room`).
    room: usize,
    /// Its rows: the first `min(n, room)` written.
    n: core::cell::Cell<usize>,
}

impl Out {
    /// A class's rows of `width` slots, counted.
    pub fn counting(width: usize) -> Out {
        Out { width, dst: core::ptr::null_mut(), cap: 0, at: Few::new(), room: 0, n: core::cell::Cell::new(0) }
    }

    /// A class's rows written into its consumer's table at `dst`, its column `c` the table's column `at[c]` (a stage's
    /// table, a column a slot: its rows' slots `at`), `cap` rows a column; past them, counted.
    ///
    /// # Safety
    /// `dst` holds `(max(at) + 1) * cap` values, its columns `at` written by nothing else while the `Out` lives.
    pub unsafe fn into_cols(at: &[usize], dst: *mut i64, cap: usize) -> Out {
        Out { width: at.len(), dst, cap, at: Few::of(at), room: cap, n: core::cell::Cell::new(0) }
    }

    /// The same, writing `room` rows at most (`room <= cap`): a table's rows from a row past its first (`dst` that
    /// row's in its first column), its columns still `cap` apart.
    pub fn with_room(self, room: usize) -> Out {
        assert!(room <= self.cap, "a room within its columns' stride");
        Out { room, ..self }
    }

    /// Its rows in its consumer's table: rows `[0, held)`.
    pub fn held(&self) -> usize {
        self.n.get().min(self.room)
    }

    /// Its slots a row.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Its rows, those past its room too.
    pub fn len(&self) -> usize {
        self.n.get()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Row `i`'s slot `c`, of those it holds (`i < held`).
    pub fn get(&self, i: usize, c: usize) -> i64 {
        assert!(i < self.held(), "a row it holds");
        // SAFETY: row `i` of the consumer's table, within its room and written (`i < held`).
        unsafe { *self.dst.add(self.at[c] * self.cap + i) }
    }

    /// Its columns, each its rows held whole (a test's comparison).
    pub fn cols(&self) -> Vec<Vec<i64>> {
        (0..self.width).map(|c| (0..self.held()).map(|i| self.get(i, c)).collect()).collect()
    }

    /// `n` rows more, each column's written by `write(column, room)`: its first rows of the `n`, as many as the room
    /// left holds; the rest counted.
    fn put(&self, n: usize, mut write: impl FnMut(usize, &mut [core::mem::MaybeUninit<i64>])) {
        let h = self.n.get();
        self.n.set(h + n);
        let fit = n.min(self.room.saturating_sub(h));
        if fit == 0 || self.dst.is_null() {
            return;
        }
        for c in 0..self.width {
            // SAFETY: rows `[h, h + fit)` of column `c` lie in the consumer's table (`h + fit <= room <= cap`), which only
            // this `Out` writes (`into_cols`' contract); nothing reads them before they are written.
            write(c, unsafe { core::slice::from_raw_parts_mut(self.dst.add(self.at[c] * self.cap + h).cast(), fit) });
        }
    }
}

/// A class's rows: its live rows' slots `slots`, in order, each slot's written to its column of `out`.
pub struct Emit<D = ProgramSite>(PhantomData<D>);
pub struct EmitSetup<'o, D: Site = ProgramSite> {
    pub slots: Few<usize, OUT_SLOTS>,
    /// Where its rows go, as its site holds it (the program's: an `Out`).
    pub out: D::Sink<'o>,
}

impl<const S: usize, D: Site> Step<S> for Emit<D> {
    type Setup<'a> = EmitSetup<'a, D>;
    type Room = ();
    #[inline(always)]
    fn room() {}
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &EmitSetup<'_, D>, _: &mut Self::Room, c: &mut Chunk<S>, _next: &mut N) {
        let at = c.live();
        let n = at.len();
        if n == 0 {
            return;
        }
        D::emit(&s.out, &s.slots, c, &at, n);
    }
}

/// The program's site's emit (`ProgramSite::emit`): the chunk's live rows `at[..n]`, their slots `slots`, into `out`.
/// A column at a time, into its room where it lies: a chunk all live, its column written as it is; else its live rows
/// gathered. Written before read (never zeroed): each room's `[0, n)`.
#[inline(always)]
pub(crate) fn emit_into<const S: usize>(out: &Out, slots: &[usize], c: &Chunk<S>, at: &[u16], n: usize) {
    let all = n == c.n;
    out.put(n, |k, room| {
        let col = &c.cols[slots[k]];
        if all {
            for (x, &v) in room.iter_mut().zip(&col[..n]) {
                x.write(v);
            }
        } else {
            for (x, &r) in room.iter_mut().zip(&at[..n]) {
                x.write(col[r as usize & (CHUNK - 1)]);
            }
        }
    });
}

/// Slot `to` of each live row: the characters of the atom slot `from` names (`strlen` of a symbol, the program's
/// `names` stage). An id no run of the atoms holds has none: its row's value is 0 and the setup's `unheld` counts it
/// (the program's stage then runs on the host).
pub struct TextLen<D = ProgramSite>(PhantomData<D>);
pub struct TextLenSetup<'a, D: Site = ProgramSite> {
    /// Its symbols' texts, as its site holds them.
    pub texts: D::Texts<'a>,
    pub from: usize,
    pub to: usize,
    pub unheld: core::cell::Cell<u64>,
}

impl<const S: usize, D: Site> Step<S> for TextLen<D> {
    type Setup<'a> = TextLenSetup<'a, D>;
    type Room = ();
    #[inline(always)]
    fn room() {}
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &TextLenSetup<'_, D>, _: &mut Self::Room, c: &mut Chunk<S>, next: &mut N) {
        use crate::text::TextSite as _;
        let mut unheld = 0;
        let at = c.live();
        let n = at.len();
        for &r in &at[..n] {
            let r = r as usize;
            c.cols[s.to][r] = s.texts.sym(c.cols[s.from][r], |t| match t {
                Some(t) => t.iter().filter(|&&b| b & 0xc0 != 0x80).count() as i64,
                None => {
                    unheld += 1;
                    0
                }
            });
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
    let ((hs, hr), (vs, vr)) = (h.as_chunks_mut::<MIX_LANES>(), vals.as_chunks::<MIX_LANES>());
    for (h, v) in hs.iter_mut().zip(vs) {
        let v: [u64; MIX_LANES] = v.map(|x| x as u64);
        key_mix(V::<MIX_LANES>::from_slice(h), V::<MIX_LANES>::from_slice(&v)).copy_to_slice(h);
    }
    for (h, &v) in hr.iter_mut().zip(vr) {
        *h = rerail_blocks::mix(*h, v);
    }
}

/// A key's value: a slot's, or a constant.
#[derive(Clone, Copy, Debug)]
pub enum Val {
    Slot(usize),
    Const(i64),
}

/// What a part's row program reads of its matches: a match's column `c`, the match `p` (a relation's row, or a place
/// in a view part's table of its chunk's matches).
pub(crate) trait Cols: Copy {
    fn col(&self, p: u32, c: usize) -> i64;
    /// Column `c` of each of `pairs`' matches into `out`, as `col` reads each.
    #[inline(always)]
    fn gather(&self, pairs: &[(u16, u32)], c: usize, out: &mut [i64]) {
        for (o, &(_, p)) in out.iter_mut().zip(pairs) {
            *o = self.col(p, c);
        }
    }
}

/// A relation's rows as its site holds them, read where they lie: a match's column `c` its column `cols[c]`.
pub(crate) struct RelCols<'r, 'c, D: Site> {
    rel: D::Rel<'r>,
    cols: &'c [usize],
}

impl<D: Site> Clone for RelCols<'_, '_, D> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<D: Site> Copy for RelCols<'_, '_, D> {}

impl<D: Site> Cols for RelCols<'_, '_, D> {
    #[inline(always)]
    fn col(&self, p: u32, c: usize) -> i64 {
        D::get(self.rel, p, self.cols[c])
    }
    #[inline(always)]
    fn gather(&self, pairs: &[(u16, u32)], c: usize, out: &mut [i64]) {
        D::gather(self.rel, pairs, self.cols[c], out)
    }
}

/// A probe of a relation by one of its orders (`D::Order`, a hashed index for the program): each key's value (`keys`,
/// matched to the relation's column `rcols`), and what its row program reads of a match (`prog`, its columns the
/// keys' first, then `cols`), each read in the relation where it lies.
pub struct ProbeSetup<'a, const S: usize, D: Site = ProgramSite> {
    pub rel: D::Rel<'a>,
    pub order: D::Order<'a>,
    pub keys: Few<(Val, usize), KEYS>,
    /// Its row program: its tests, operations and binds of a match.
    pub prog: RowProg<'a>,
    /// The slots a match carries from its row: those bound before it (every slot, unless `carrying` says).
    pub carry: Few<usize, S>,
    /// The relation's columns its program reads: its keys', then `cols`.
    all: Few<usize, { KEYS + SCAN_COLS }>,
    /// Its row program's plain binds, each `(program column, slot)`, where it has nothing else (`RowProg::is_plain`).
    plain: Option<Few<(usize, usize), 16>>,
    /// Its matches (the first), and each passed count (`RowProg::filter`): the program's stage counters.
    pub passed: core::cell::RefCell<Few<u64, PASSED>>,
}

/// The matches a part holds at once (`Pairs`): a chunk's, so its rows out fill a chunk at a time.
pub const PAIRS: usize = CHUNK;

/// A part's matches held at once, each its row's place in its chunk and the match's row (or its place in a view
/// part's table): what a site's `find` gives it, `PAIRS` at a time (`Site::find`'s `full`), however many a key has.
pub type Pairs = Few<(u16, u32), PAIRS>;

/// A chunk's probe keys' values, key by key, each one's a value a live row (`Site::find`'s): a key's column read where
/// the chunk holds it when every row is live, else gathered (or a constant's filled) into the probe's room.
pub struct Keys<'k> {
    cols: Few<&'k [i64], KEYS>,
}

impl Keys<'_> {
    /// Key `i`'s value of the `j`th live row.
    #[inline(always)]
    pub fn get(&self, i: usize, j: usize) -> i64 {
        self.cols[i][j]
    }

    /// Its keys' count.
    #[inline(always)]
    pub fn len(&self) -> usize {
        self.cols.len()
    }

    /// Whether it has no keys.
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.cols.is_empty()
    }

    /// Key `i`'s values, a live row each.
    #[inline(always)]
    pub fn col(&self, i: usize) -> &[i64] {
        self.cols[i]
    }
}

/// The keys a probe has at most (its room's `kv`): a stage record's 8, or a walk's step's keys, its range's ends and
/// its pairs' group.
pub const KEYS: usize = 10;

/// A probe's room (`Step::Room`, on its run's stack): its matches not yet given on (a join's), a chunk's matches (each
/// its row's place in the chunk and the match's row), and a chunk's live rows' keys' values (key by key, `CHUNK` a
/// key). Each written before read.
pub struct ProbeRoom<const S: usize> {
    out: Chunk<S>,
    pairs: Pairs,
    kv: [i64; KEYS * CHUNK],
}

impl<const S: usize> ProbeRoom<S> {
    #[inline(always)]
    pub fn new() -> Self {
        let mut r = core::mem::MaybeUninit::<ProbeRoom<S>>::uninit();
        // SAFETY: `out` and `pairs` written here; `kv` plain integers, each key's `[0, n)` written before `find` reads
        // them.
        unsafe {
            let p = r.as_mut_ptr();
            core::ptr::addr_of_mut!((*p).out).write(Chunk::empty());
            core::ptr::addr_of_mut!((*p).pairs).write(Pairs::new());
            r.assume_init()
        }
    }
}

impl<const S: usize> Default for ProbeRoom<S> {
    fn default() -> Self {
        Self::new()
    }
}

/// A batch of a probe's matches, as its row program reads them.
pub(crate) struct Matches<'m, M, const S: usize> {
    c: &'m Chunk<S>,
    pairs: &'m [(u16, u32)],
    m: M,
}

impl<M: Cols, const S: usize> Rows for Matches<'_, M, S> {
    #[inline(always)]
    fn slot(&self, j: usize, k: usize) -> i64 {
        self.c.cols[k][self.pairs[j].0 as usize]
    }
    #[inline(always)]
    fn col(&self, j: usize, c: usize) -> i64 {
        self.m.col(self.pairs[j].1, c)
    }
}

impl<'a, const S: usize, D: Site> ProbeSetup<'a, S, D> {
    /// A probe of `rel` by its order `order`: its `keys`, the relation's columns after them its program reads `cols`,
    /// and its row program `prog` over them.
    pub fn new(rel: D::Rel<'a>, order: D::Order<'a>, keys: &[(Val, usize)], cols: &[usize], prog: RowProg<'a>) -> Self {
        assert!(keys.len() <= KEYS, "a probe of {} keys, past its room's {KEYS}", keys.len());
        let all = keys.iter().map(|k| k.1).chain(cols.iter().copied()).collect();
        let plain = prog.is_plain().then(|| prog.binds().iter().map(|&(b, slot)| match b {
            Bind::Read(Read { src: Src::Col(c), .. }) => (c, slot),
            _ => unreachable!("a plain program's binds are columns"),
        }).collect());
        let passed = counters(&prog);
        ProbeSetup { rel, order, keys: Few::of(keys), prog, carry: (0..S).collect(), all, plain, passed }
    }

    /// A probe of `rel` by its order `order`, its matches bound by a record of binds alone (`rowprog::plain_record`'s),
    /// and nothing else.
    pub fn binding(rel: D::Rel<'a>, order: D::Order<'a>, keys: &[(Val, usize)], rec: &'a rerail_ukl_rust::join_program::Stage) -> Self {
        let keyed: Few<usize, KEYS> = keys.iter().map(|k| k.1).collect();
        let (cols, prog) = crate::class::record_prog(rec, &keyed).expect("a record of binds");
        ProbeSetup::new(rel, order, keys, &cols, prog)
    }

    /// It, its matches carrying only `slots` of their rows (those bound before it: the rest are bound after, or
    /// never read).
    pub fn carrying(mut self, slots: &[usize]) -> Self {
        self.carry = Few::of(slots);
        self
    }

    /// Its matches' columns, as its program reads them: the relation's, where they lie.
    #[inline(always)]
    fn cols(&self) -> RelCols<'a, '_, D> {
        RelCols { rel: self.rel, cols: &self.all }
    }

    /// The matches of `c`'s live rows, each its row's place and the match's row, in the rows' order and each one's
    /// in the order's, into `pairs`, given to `full` each time it is full (`Site::find`); only each row's first where
    /// `first`. A chunk all live, each key's column is copied whole; else gathered at its live rows' places.
    #[inline(always)]
    fn find<F: FnMut(&mut Pairs)>(&self, c: &Chunk<S>, first: bool, kv: &mut [i64; KEYS * CHUNK], pairs: &mut Pairs, full: &mut F) {
        let at = c.live();
        let n = at.len();
        if n == 0 {
            return;
        }
        let dense = n == c.n;
        for (i, &(v, _)) in self.keys.iter().enumerate() {
            let vals = &mut kv[i * CHUNK..i * CHUNK + n];
            match v {
                // Read where the chunk holds it (below).
                Val::Slot(_) if dense => {}
                Val::Slot(k) => {
                    let col = &c.cols[k];
                    for (x, &r) in vals.iter_mut().zip(&at[..n]) {
                        *x = col[r as usize & (CHUNK - 1)];
                    }
                }
                Val::Const(x) => vals.fill(x),
            }
        }
        let kv: &[i64; KEYS * CHUNK] = kv;
        let keys = Keys {
            cols: self.keys.iter().enumerate().map(|(i, &(v, _))| match v {
                Val::Slot(k) if dense => &c.cols[k][..n],
                _ => &kv[i * CHUNK..i * CHUNK + n],
            }).collect(),
        };
        D::find(self.rel, self.order, &self.all[..self.keys.len()], &keys, &at[..n], first, pairs, full);
    }

    /// Of `pairs`, those its row program keeps (`kept`).
    fn kept(&self, c: &Chunk<S>, pairs: &mut Pairs, exists: bool) {
        kept(&self.prog, c, pairs, self.cols(), exists, &mut self.passed.borrow_mut())
    }

    /// Column `col` of its program's columns of match `p`.
    #[inline(always)]
    fn at(&self, p: u32, col: usize) -> i64 {
        self.cols().col(p, col)
    }

    /// Of `c`'s live rows, those with a match (that passes the program's tests) no longer live where `no`, else
    /// those with none.
    fn exists(&self, room: &mut ProbeRoom<S>, c: &mut Chunk<S>, no: bool) {
        let mut found = [0u64; WORDS];
        let ProbeRoom { pairs, kv, .. } = room;
        pairs.clear();
        let tested = self.prog.ntests() > 0 || self.prog.range().is_some();
        {
            let c: &Chunk<S> = c;
            let mut mark = |pairs: &mut Pairs| {
                if tested {
                    self.kept(c, pairs, true);
                }
                for &(r, _) in pairs.iter() {
                    found[(r as usize / 64) & (WORDS - 1)] |= 1u64 << (r % 64);
                }
                pairs.clear();
            };
            // Untested, each row's first match is all it needs.
            self.find(c, !tested, kv, pairs, &mut mark);
            mark(pairs);
        }
        for (l, f) in c.live.iter_mut().zip(found) {
            *l &= if no { !f } else { f };
        }
    }
}

/// Of `pairs` (each a chunk row's place in `c` and its match, its columns `m`'s), those `prog` keeps (its tests
/// passed; a join's, its operations' last bit and its arithmetic made too), in order: `pairs` cut to them, its passed
/// counts added to `passed`. `exists`: a semi- or anti-join's, its tests only.
pub(crate) fn kept<M: Cols, const S: usize>(prog: &RowProg, c: &Chunk<S>, pairs: &mut Pairs, m: M, exists: bool, passed: &mut [u64]) {
    let mut put = 0;
    let mut at = 0;
    while at < pairs.len() {
        let k = (pairs.len() - at).min(BATCH);
        let mut keep = [0u64; BATCH / 64];
        {
            let r = Matches { c, pairs: &pairs[at..at + k], m };
            prog.tested(&r, k, &mut keep);
            if !exists {
                prog.filter(&r, k, &mut keep, passed);
            }
        }
        for j in 0..k {
            if keep[j / 64] >> (j % 64) & 1 != 0 {
                pairs[put] = pairs[at + j];
                put += 1;
            }
        }
        at += k;
    }
    pairs.truncate(put);
}

/// A join's matches `pairs` (as `kept`'s, their columns `m`'s) given on as rows out, a full chunk `o` at a time: each
/// its row's slots `carry` and its binds (`plain`'s, each `(program column, slot)`, else `prog`'s), a column at a time.
#[inline(always)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn give<M: Cols, const S: usize, N: FnMut(&mut Chunk<S>)>(carry: &[usize], plain: Option<&[(usize, usize)]>, prog: &RowProg, m: M, c: &Chunk<S>, pairs: &[(u16, u32)], o: &mut Chunk<S>, next: &mut N) {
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
                // A column at a time, its matches' values read at once (`Cols::gather`).
                for &(col, slot) in binds {
                    m.gather(p, col, &mut o.cols[slot][at..at + take]);
                }
            }
            None => {
                let ms = Matches { c, pairs: p, m };
                let mut vals = [(0usize, 0i64); 17];
                let pb = prog.binds();
                for j in 0..take {
                    let mut n = 0;
                    prog.bind(&pb, &ms, j, |slot: usize, v: i64| {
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
pub struct Probe<D = ProgramSite>(PhantomData<D>);

impl<const S: usize, D: Site> Step<S> for Probe<D> {
    type Setup<'a> = ProbeSetup<'a, S, D>;
    type Room = ProbeRoom<S>;
    #[inline(always)]
    fn room() -> ProbeRoom<S> {
        ProbeRoom::new()
    }
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &ProbeSetup<'_, S, D>, room: &mut ProbeRoom<S>, c: &mut Chunk<S>, next: &mut N) {
        // The chunk's matches first, each its row's place and the match's row (`pairs`), those its program keeps,
        // then the rows out a column at a time, a chunk of them full at a time.
        let ProbeRoom { out, pairs, kv } = room;
        pairs.clear();
        let mut take = |pairs: &mut Pairs| {
            if s.plain.is_none() {
                s.kept(c, pairs, false);
            } else {
                s.passed.borrow_mut()[0] += pairs.len() as u64;
            }
            give(&s.carry, s.plain.as_deref(), &s.prog, s.cols(), c, pairs, out, next);
            pairs.clear();
        };
        s.find(c, false, kv, pairs, &mut take);
        take(pairs);
    }

    fn end<N: FnMut(&mut Chunk<S>)>(_s: &ProbeSetup<'_, S, D>, room: &mut ProbeRoom<S>, next: &mut N) {
        let o = &mut room.out;
        if o.n > 0 {
            let n = o.n;
            o.set_all_live(n);
            next(o);
            o.n = 0;
        }
    }
}

/// An anti-join's probe: rows with a match are no longer live.
pub struct Anti<D = ProgramSite>(PhantomData<D>);

impl<const S: usize, D: Site> Step<S> for Anti<D> {
    type Setup<'a> = ProbeSetup<'a, S, D>;
    type Room = ProbeRoom<S>;
    #[inline(always)]
    fn room() -> ProbeRoom<S> {
        ProbeRoom::new()
    }
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &ProbeSetup<'_, S, D>, room: &mut ProbeRoom<S>, c: &mut Chunk<S>, next: &mut N) {
        s.exists(room, c, true);
        next(c);
    }
}

/// An aggregate over each live row's matches (the program's `aggregate`, mode `AGG`): their count, or the sum, least
/// or most of their column `col`; bound into `slot` (`bind`), else a row whose slot `slot` is not it no longer live.
/// A least or most of no match is no row; a sum past 64 bits sets `over` (the program's counter: its stratum's rows
/// are then the host's).
pub struct Agg<D = ProgramSite>(PhantomData<D>);
pub struct AggSetup<'a, const S: usize, D: Site = ProgramSite> {
    pub probe: ProbeSetup<'a, S, D>,
    /// 0 a count, 1 a sum, 2 the least, 3 the most.
    pub kind: u32,
    /// The program's column of the value folded (none for a count).
    pub col: Option<usize>,
    pub bind: bool,
    pub slot: usize,
    pub over: core::cell::Cell<bool>,
}

impl<const S: usize, D: Site> Step<S> for Agg<D> {
    type Setup<'a> = AggSetup<'a, S, D>;
    type Room = ProbeRoom<S>;
    #[inline(always)]
    fn room() -> ProbeRoom<S> {
        ProbeRoom::new()
    }
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &AggSetup<'_, S, D>, room: &mut ProbeRoom<S>, c: &mut Chunk<S>, next: &mut N) {
        let p = &s.probe;
        let ProbeRoom { pairs, kv, .. } = room;
        pairs.clear();
        let at = c.live();
        let n = at.len();
        // Each live row's fold at its place: its count, sum, least and most; whether it has a value, whether its sum
        // passed 64 bits (a bit a place). Written for its live rows before any match is folded in.
        let mut acc = [core::mem::MaybeUninit::<[i64; 4]>::uninit(); CHUNK];
        let (mut any, mut over) = ([0u64; WORDS], [0u64; WORDS]);
        for &r in &at[..n] {
            acc[r as usize].write([0; 4]);
        }
        let tested = p.prog.ntests() > 0 || p.prog.range().is_some();
        {
            let c: &Chunk<S> = c;
            let mut fold = |pairs: &mut Pairs| {
                if tested {
                    p.kept(c, pairs, true);
                }
                for &(r, row) in pairs.iter() {
                    let r = r as usize & (CHUNK - 1);
                    // SAFETY: a match's row is live: its fold written above.
                    let a = unsafe { acc[r].assume_init_mut() };
                    a[0] += 1;
                    if let Some(col) = s.col {
                        let x = p.at(row, col);
                        let (y, o) = a[1].overflowing_add(x);
                        over[r / 64] |= u64::from(o) << (r % 64);
                        a[1] = y;
                        let had = any[r / 64] >> (r % 64) & 1 != 0;
                        a[2] = if had { a[2].min(x) } else { x };
                        a[3] = if had { a[3].max(x) } else { x };
                        any[r / 64] |= 1 << (r % 64);
                    }
                }
                pairs.clear();
            };
            p.find(c, false, kv, pairs, &mut fold);
            fold(pairs);
        }
        for &r in &at[..n] {
            let r = r as usize;
            // SAFETY: a live row's fold, written above.
            let [cnt, sum, mn, mx] = unsafe { acc[r].assume_init() };
            let (any, over) = (any[r / 64] >> (r % 64) & 1 != 0, over[r / 64] >> (r % 64) & 1 != 0);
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
pub struct Semi<D = ProgramSite>(PhantomData<D>);

impl<const S: usize, D: Site> Step<S> for Semi<D> {
    type Setup<'a> = ProbeSetup<'a, S, D>;
    type Room = ProbeRoom<S>;
    #[inline(always)]
    fn room() -> ProbeRoom<S> {
        ProbeRoom::new()
    }
    #[inline(always)]
    fn run<N: FnMut(&mut Chunk<S>)>(s: &ProbeSetup<'_, S, D>, room: &mut ProbeRoom<S>, c: &mut Chunk<S>, next: &mut N) {
        s.exists(room, c, false);
        next(c);
    }
}

/// A class: a source and its steps, run over each chunk in turn.
pub struct Join<T>(core::marker::PhantomData<T>);

macro_rules! join {
    ($src:ident $(, $step:ident)*) => {
        #[allow(non_snake_case)]
        #[allow(clippy::too_many_arguments, reason = "a chain's parts' setups, one argument a part: the class is its chain")]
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
                Self::run_timed::<S, NoClock>(counts, &NoClock, $src, $($step),*)
            }

            /// `run_counted`, each part's time charged by `clock` (`Clock::to`): the source's at place 0, each step's
            /// at its place in the chain (the last, the emit, at the steps' count).
            pub fn run_timed<const S: usize, Ck: Clock>(counts: &[core::cell::Cell<u64>; STEPS_MOST], clock: &Ck, $src: &<$src as Source<S>>::Setup<'_>, $($step: &<$step as Step<S>>::Setup<'_>),*)
            where
                $src: Source<S>,
                $($step: Step<S>,)*
            {
                // The run's rooms, on its stack: its chunk, then each part's (`Step::Room`), each a pair of its setup and
                // its room.
                let mut c = Chunk::<S>::empty();
                let mut $src = ($src, <$src as Source<S>>::room());
                $(let mut $step = ($step, <$step as Step<S>>::room());)*
                let counts = &counts[..];
                let was = clock.to(0);
                join!(@chain $src, c, counts, clock; $($step),*);
                join!(@ends counts, clock; $($step),*);
                clock.to(was);
            }
        }
    };
    (@chain $src:ident, $c:ident, $n:ident, $k:ident; $($step:ident),*) => {
        <$src as Source<S>>::each($src.0, &mut $src.1, &mut $c, &mut |c: &mut Chunk<S>| join!(@steps c, $n, $k; $($step),*));
    };
    (@ends $n:ident, $k:ident; ) => {};
    (@ends $n:ident, $k:ident; $first:ident $(, $rest:ident)*) => {
        {
            let next = &$n[1..];
            let was = $k.to(STEPS_MOST - next.len());
            <$first as Step<S>>::end($first.0, &mut $first.1, &mut |c: &mut Chunk<S>| { join!(@steps c, next, $k; $($rest),*); });
            $k.to(was);
            join!(@ends next, $k; $($rest),*);
        }
    };
    (@steps $c:ident, $n:ident, $k:ident; ) => {
        let _ = ($c, $n, $k);
    };
    (@steps $c:ident, $n:ident, $k:ident; $first:ident $(, $rest:ident)*) => {
        {
            $n[0].set($n[0].get() + $c.live_count() as u64);
            let next = &$n[1..];
            // The part's place: its step's in the chain (the source's 0, the first step's 1).
            let was = $k.to(STEPS_MOST - next.len());
            <$first as Step<S>>::run($first.0, &mut $first.1, $c, &mut |c: &mut Chunk<S>| { join!(@steps c, next, $k; $($rest),*); });
            $k.to(was);
        }
    };
}

/// A class's clock (`Join::run_timed`): `to(k)` charges the time since its last call to the place it was at and moves
/// to place `k` (a part's, the source's 0), returning the place it left. A site's profiling (setfix's per-step CPU).
pub trait Clock {
    fn to(&self, k: usize) -> usize;
}

/// No clock: `Join::run_counted`'s.
pub struct NoClock;

impl Clock for NoClock {
    #[inline(always)]
    fn to(&self, _k: usize) -> usize {
        0
    }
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
    use rerail_blocks::relation::{RelW, Relation, Spec};
    use std::sync::Mutex;

    /// A class's rows, row by row.
    fn rows(out: &Out) -> Vec<i64> {
        let cols = out.cols();
        (0..out.held()).flat_map(|r| cols.iter().map(move |c| c[r])).collect()
    }

    /// A table of `cap` rows of `width` slots (a consumer's), and an `Out` into it.
    fn table(width: usize, cap: usize) -> (Vec<i64>, Out) {
        let mut t = vec![-1i64; width.max(1) * cap];
        // SAFETY: `t` holds `width` columns of `cap` rows; its buffer stays where it is when `t` moves, and the tests
        // drop the `Out` first.
        let out = unsafe { Out::into_cols(&(0..width).collect::<Vec<_>>(), t.as_mut_ptr(), cap) };
        (t, out)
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
        let (_t, out) = table(2, 1 << 14);
        let rec = crate::rowprog::plain_record(&[(0, 0), (1, 1), (2, 2)], &[]);
        let scan = ScanSetup::binding(r, &rec);
        let eq = CmpSetup { op: Op::Eq, a: 1, b: Err(3) };
        let lt = CmpSetup { op: Op::Lt, a: 2, b: Ok(1) };
        let emit = EmitSetup { slots: Few::of(&[0, 2]), out: &out };
        Join::<(Scan, Cmp, Cmp, Emit)>::run::<3>(&scan, &eq, &lt, &emit);
        drop(emit);
        let out = rows(&out);
        let want: Vec<i64> = (0..n).filter(|i| i % 7 == 3 && i % 5 < i % 7).flat_map(|i| [i, i % 5]).collect();
        assert_eq!((out.len(), out[..8.min(out.len())].to_vec()), (want.len(), want[..8].to_vec()));
        assert!(out == want);
    }

    /// `Emit` into its consumer's table: its rows in order as far as its room, those past it counted and not written;
    /// counted alone, its rows' count, of a class of no slots too.
    #[test]
    fn an_emit_writes_its_rooms_rows_and_counts_past_it() {
        let block = Block::anon(kind::FACTS, 16 << 20);
        let n = 5_000;
        let r = rel(&block, n);
        let rec = crate::rowprog::plain_record(&[(0, 0), (1, 1), (2, 2)], &[]);
        let scan = ScanSetup::binding(r, &rec);
        let (cap, mut t) = (20, vec![-1i64; 2 * 20 + 1]);
        // SAFETY: `t` holds 2 columns of `cap` rows and outlives `out`; nothing else writes it.
        let out = unsafe { Out::into_cols(&[0, 1], t.as_mut_ptr(), cap) };
        let emit = EmitSetup { slots: Few::of(&[1, 2]), out: &out };
        Join::<(Scan, Emit)>::run::<3>(&scan, &emit);
        drop(emit);
        assert_eq!((out.len(), out.held()), (n as usize, cap));
        let want: Vec<i64> = (0..cap as i64).flat_map(|i| [i % 7, i % 5]).collect();
        assert!(rows(&out) == want);
        drop(out);
        assert_eq!(t[..cap].to_vec(), (0..20).map(|i| i % 7).collect::<Vec<i64>>());
        assert_eq!(t[2 * cap], -1, "nothing written past its room");
        // Counted: a class of no slots too.
        for slots in [&[0, 1][..], &[]] {
            let counted = Out::counting(slots.len());
            let emit = EmitSetup { slots: Few::of(slots), out: &counted };
            Join::<(Scan, Emit)>::run::<3>(&scan, &emit);
            drop(emit);
            assert_eq!((counted.len(), counted.held()), (n as usize, 0));
        }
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
        let (_t, out) = table(2, 1 << 16);
        let (ra, rb, rc) = (crate::rowprog::plain_record(&[(0, 0), (1, 1), (2, 2)], &[]), crate::rowprog::plain_record(&[(1, 3)], &[]), crate::rowprog::plain_record(&[], &[]));
        let scan = ScanSetup::binding(a, &ra);
        let probe = ProbeSetup::<4>::binding(b, 0, &[(Val::Slot(1), 0)], &rb);
        let anti = ProbeSetup::<4>::binding(c, 0, &[(Val::Slot(3), 0)], &rc);
        let emit = EmitSetup { slots: Few::of(&[0, 3]), out: &out };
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
        use rerail_ukl_rust::join_program::rec::{BIND_ARITH, LEFT, NONE, RIGHT};
        let block = Block::anon(kind::FACTS, 16 << 20);
        let n = 5_000;
        let a = rel(&block, n);
        let bb = Block::anon(kind::FACTS, 16 << 20);
        let b = indexed(&bb, &(0..300).map(|j| [j % 50, j]).collect::<Vec<_>>());
        let cb = Block::anon(kind::FACTS, 16 << 20);
        let hits: Vec<i64> = (0..400).map(|x| x * 13).collect();
        let c = indexed(&cb, &hits.iter().map(|&h| [h, 0]).collect::<Vec<_>>());
        let (_t, out) = table(2, 1 << 16);
        let (ra, rc) = (crate::rowprog::plain_record(&[(0, 0), (1, 1), (2, 2)], &[]), crate::rowprog::plain_record(&[], &[]));
        let scan = ScanSetup::binding(a, &ra);
        // Slot 2 (`i % 5`) not 0: its column 0 slot 2, its parameter 0 the constant 0, its operation's bit its last.
        let mut rf = crate::rowprog::plain_record(&[], &[]);
        (rf.col_kind[0], rf.col_idx[0], rf.ncols) = (LEFT, 2, 1);
        (rf.par_const[0], rf.nparams) = (0, 1);
        (rf.ops[0], rf.nops, rf.last) = ([0, 0, 0x8000_0000, (64 << 8) | 1], 1, 0);
        let filter = FilterSetup::new(crate::class::record_prog(&rf, &[]).expect("a filter's record").1);
        // Its row's column 1 below 150; slot 3 its column 1 plus slot 0.
        let mut rb = crate::rowprog::plain_record(&[], &[]);
        (rb.col_kind[0], rb.col_idx[0], rb.col_kind[1], rb.col_idx[1], rb.ncols) = (RIGHT, 1, LEFT, 0, 2);
        (rb.par_const[0], rb.nparams) = (150, 1);
        (rb.ops[0], rb.nops, rb.arith[0]) = ([0, 0, 0x8000_0000, (64 << 8) | 2], 1, [0, 0, 1, 0]);
        (rb.bind_kind[0], rb.bind_idx[0], rb.bind_slot[0], rb.nbinds) = (BIND_ARITH, 0, 3, 1);
        (rb.last, rb.passed[0], rb.passed[1], rb.npassed) = (0, NONE, 0, 2);
        let (cols, prog) = crate::class::record_prog(&rb, &[0]).expect("a probe's record");
        let probe = ProbeSetup::<4>::new(b, 0, &[(Val::Slot(1), 0)], &cols, prog);
        let semi = ProbeSetup::<4>::binding(c, 0, &[(Val::Slot(3), 0)], &rc);
        let emit = EmitSetup { slots: Few::of(&[0, 3]), out: &out };
        Join::<(Scan, Filter, Probe, Semi, Emit)>::run::<4>(&scan, &filter, &probe, &semi, &emit);
        drop(emit);
        let out = rows(&out);
        let bs: Vec<(i64, i64)> = (0..b.rows.len()).map(|r| (b.get(r, 0), b.get(r, 1))).collect();
        let matched: Vec<(i64, i64)> = (0..n).filter(|i| i % 5 != 0).flat_map(|i| bs.iter().filter(move |&&(k, _)| k == i % 7).map(move |&(_, v)| (i, v))).collect();
        let kept: Vec<(i64, i64)> = matched.iter().copied().filter(|&(_, v)| v < 150).collect();
        let want: Vec<i64> = kept.iter().map(|&(i, v)| (i, v + i)).filter(|(_, x)| hits.contains(x)).flat_map(|(i, x)| [i, x]).collect();
        assert!(!want.is_empty());
        assert!(out == want, "{} rows, want {}", out.len() / 2, want.len() / 2);
        assert_eq!(probe.passed.borrow()[..], [matched.len() as u64, matched.len() as u64, kept.len() as u64]);
        // A filter's matches: every row it took.
        assert_eq!(filter.passed.borrow()[0], n as u64);
    }
}
