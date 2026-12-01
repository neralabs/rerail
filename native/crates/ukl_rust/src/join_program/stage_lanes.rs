//! A relational stage's count and scatter at `N` lanes (decision 0567), as a GPU's threads expand a join's work.
//!
//! A tile of bindings (`TILE`) first finds its groups `N` bindings an operation: their keys read from their slots'
//! columns (one load each), hashed, screened and looked up in the relation's index together. Their groups' places
//! are then expanded into one stream of candidates (`CANDS` a chunk), every lane a candidate of some binding, so no
//! lane waits on another's walk; consecutive candidates of a group are consecutive places of the index's rows, read
//! with one load. Each `N` candidates' rows are found once in their relation, each column read once, their keys,
//! tests, binds and row program vectors of the lanes' values. A count is each binding's sum of its candidates'
//! verdicts (prefix sums over the stream); a scatter writes the rows that pass in their order, a stream compaction
//! from the range's first offset (each binding's rows follow the one before's: its offset is their scan). The
//! stages it takes (`runs_at_lanes`) probe a relation by keys (or read all its rows): no view, text or aggregate.
//!
//! Each binding's result is `stage_count_one`'s and `stage_scatter_one`'s, row for row (the tests of
//! `setfix::device` run every stage through both).

use super::*;
use crate::lanes as ln;
use core::cell::{Cell, UnsafeCell};
use core::mem::MaybeUninit;
use rerail_simd::{LaneCount, SupportedLaneCount};

/// The lanes a step: 8 (four 128-bit registers of 64-bit lanes: NEON, SSE).
pub(super) const LANES: usize = 8;

/// Bindings a tile, candidates a chunk; `SLACK`: room past each for a last step's whole vector (`N` at most 64).
const TILE: usize = 256;
const CANDS: usize = 512;
const SLACK: usize = 64;

/// A scratch array of `K` words, unwritten: every place a read reaches is written first (none zeroed, as a GPU's
/// threadgroup memory: zeroing a walk's arrays at each range was 13% of a launch's samples).
type Scratch<const K: usize> = [MaybeUninit<u32>; K];

#[inline(always)]
fn scratch<const K: usize>() -> Scratch<K> {
    [const { MaybeUninit::uninit() }; K]
}

/// A scratch array's first word, for the lanes' loads and stores.
#[inline(always)]
fn sp<const K: usize>(a: &mut Scratch<K>) -> *mut u32 {
    a.as_mut_ptr().cast()
}

type I<const N: usize> = Simd<i64, N>;
type U<const N: usize> = Simd<u64, N>;
type R<const N: usize> = Simd<u32, N>;
type W<const N: usize> = Mask<i64, N>;

/// Whether stage `s` runs at lanes: a join, a semi-join or an anti-join of a relation in its block or a view read in
/// place, probed by its keys through its index (or every row), with no walk of the tape (`has`, a parent's children),
/// text, aggregate or text test. Its lookups (`Stage::nlooks`) are each matched lane's, found by its probe
/// (`St::looks_rows`).
pub(super) fn runs_at_lanes(s: &Stage) -> bool {
    s.v_has == 0 && s.v_parent == 0 && s.mode <= 2 && s.nkeys <= 8 && s.nslots <= 16
}

#[inline(always)]
fn si<const N: usize>(v: i64) -> I<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    Simd::splat(v)
}

#[inline(always)]
fn sr<const N: usize>(v: u32) -> R<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    Simd::splat(v)
}

/// The lanes' numbers.
#[inline(always)]
fn lane<const N: usize>() -> R<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    let mut v = [0u32; N];
    for (i, v) in v.iter_mut().enumerate() {
        *v = i as u32;
    }
    Simd::from_array(v)
}

/// Each lane's count of the set lanes of `bits` below it (an exclusive prefix sum of one bit a lane).
#[inline(always)]
fn ranks<const N: usize>(bits: u64) -> R<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    let below = (sr::<N>(1) << lane::<N>()) - sr(1);
    (sr::<N>(bits as u32) & below).count_ones()
}

/// `N` words at `p`.
#[inline(always)]
unsafe fn ld<const N: usize>(p: *const u32) -> R<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    Simd::from_array((p as *const [u32; N]).read_unaligned())
}

/// `v` as `N` words at `p`.
#[inline(always)]
unsafe fn st<const N: usize>(p: *mut u32, v: R<N>)
where
    LaneCount<N>: SupportedLaneCount,
{
    (p as *mut [u32; N]).write_unaligned(v.to_array());
}

/// `lane_of`: the low `w` bits, sign-extended (16, 32), or the whole value.
#[inline(always)]
fn lanes_of<const N: usize>(v: I<N>, w: u32) -> I<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    match w {
        16 => (v << si(48)) >> si(48),
        32 => (v << si(32)) >> si(32),
        _ => v,
    }
}

/// Lanes as 0 or 1.
#[inline(always)]
fn ones<const N: usize>(m: W<N>) -> I<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    m.select(si(1), si(0))
}

/// A stage's reads at `N` lanes.
struct Lanes<'a> {
    st: &'a St<'a>,
    /// The relation's descriptor (`r + r_at`), its dead rows' (`r + r_dead`).
    d: *const u8,
    dead: *const u8,
    /// The block its far base lies in (`far_block`).
    far: *const u8,
}

/// Each lane's binding (`t`), its slots read once: a slot's values at its first use, one load where the lanes are `N`
/// consecutive bindings (`run`), else a gather.
struct BindAt<const N: usize>
where
    LaneCount<N>: SupportedLaneCount,
{
    t: R<N>,
    run: bool,
    l: *const i64,
    cap: u32,
    have: Cell<u32>,
    v: UnsafeCell<[MaybeUninit<I<N>>; 16]>,
}

impl<const N: usize> BindAt<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    #[inline(always)]
    fn new(l: &Lanes, t: R<N>, run: bool) -> Self {
        BindAt { t, run, l: l.st.l, cap: l.st.s.cap_in, have: Cell::new(0), v: UnsafeCell::new([MaybeUninit::uninit(); 16]) }
    }

    /// Slot `k` (below 16) of each lane's binding.
    #[inline(always)]
    fn slot(&self, k: u32) -> I<N> {
        let k = k & 15;
        // SAFETY: the bindings' own cache, a slot's place written before its bit is set; each lane's binding below
        // the stage's input rows, its slots in their columns.
        unsafe {
            let v = &mut *self.v.get();
            if self.have.get() >> k & 1 != 0 {
                return v[k as usize].assume_init();
            }
            let x = if self.run {
                Simd::from_array((colp(self.l, k, self.cap, self.t[0]) as *const [i64; N]).read_unaligned())
            } else {
                ln::gather64_ix(colp(self.l, k, self.cap, 0).cast::<u8>(), self.t, 3).cast::<i64>()
            };
            v[k as usize].write(x);
            self.have.set(self.have.get() | 1 << k);
            x
        }
    }
}

/// A step's rows, found once (in their relation, `RowAt`, or each lane's in its view, `super::Row`), each column
/// read once.
struct Row<const N: usize>
where
    LaneCount<N>: SupportedLaneCount,
{
    at: Found<N>,
    have: Cell<u32>,
    v: UnsafeCell<[MaybeUninit<I<N>>; 16]>,
    /// Each lane's lookups' rows (`St::looks_rows`; `NONE`: none, or a lane that did not match), where the stage
    /// has lookups: found for a step's matched lanes (`looks`), before its program reads them (`LOOK`, `LOOKED`).
    lk: Cell<[R<N>; 3]>,
}

/// Where a step's rows are found: a relation's rows, or a view's, each lane's row found in its document.
enum Found<const N: usize>
where
    LaneCount<N>: SupportedLaneCount,
{
    Rel(ln::RowAt<N>),
    View([LaneRow; N]),
}

/// A lane's row of a view: found in its document, whose reads (`reads::At`, its document's `Doc`) select its node once
/// for all its columns; or a placed view's tail relation's row.
#[derive(Clone)]
enum LaneRow {
    At(super::reads::At<'static>),
    Rel(super::Row),
}

impl LaneRow {
    #[inline(always)]
    unsafe fn get(&self, c: u32) -> i64 {
        match self {
            LaneRow::At(at) => at.col(c) as i64,
            // A relation's row reads no document.
            LaneRow::Rel(row) => unsafe { row.get(c, &mut super::Found::new()) },
        }
    }
}

impl<const N: usize> Found<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    #[inline(always)]
    unsafe fn get(&self, c: u32) -> I<N> {
        match self {
            Found::Rel(at) => at.get(c).cast::<i64>(),
            // SAFETY: the caller's.
            Found::View(rows) => Simd::from_array(core::array::from_fn(|j| unsafe { rows[j].get(c) })),
        }
    }
}

impl<const N: usize> Row<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    /// A walk's row, filled for each step (`fill`): one a walk, not one a step (a step's of 8 lanes is over a
    /// kilobyte, copied out of each construction).
    #[inline(always)]
    fn empty(l: &Lanes) -> Self {
        let at = if l.st.s.r_view == 0 {
            Found::Rel(ln::RowAt::none())
        } else {
            Found::View(core::array::from_fn(|_| LaneRow::Rel(super::Row::Rel(core::ptr::null(), 0, 0, core::ptr::null()))))
        };
        Row { at, have: Cell::new(0), v: UnsafeCell::new([MaybeUninit::uninit(); 16]), lk: Cell::new([sr(NONE); 3]) }
    }

    /// The lanes' rows `id` of the stage's relation (`l.d`), or of its view: each lane's found once, a lane whose
    /// row repeats the one before's (consecutive candidates of one row) taking it. No column read yet.
    #[inline(always)]
    unsafe fn fill(&mut self, l: &Lanes, id: R<N>) {
        let s = l.st.s;
        self.have.set(0);
        match &mut self.at {
            Found::Rel(at) => *at = ln::rel_at(l.d, id, l.far),
            Found::View(rows) => {
                // Each lane's row found from the lane before's document (`super::Found`'s hint), its document's reads
                // made once for the lanes in it.
                let mut f = super::Found::new();
                for j in 0..N {
                    let row = if j > 0 && id[j] == id[j - 1] {
                        rows[j - 1].clone()
                    } else {
                        match super::vrow(s.r_view, l.st.dir, id[j], &f) {
                            super::Row::View(d, lo, k, i) => {
                                let doc = match j.checked_sub(1).map(|p| &rows[p]) {
                                    Some(LaneRow::At(a)) if f.d == d && f.lo == lo => a.doc().clone(),
                                    _ => super::doc(d, super::view_rows(d).add(lo as usize)),
                                };
                                (f.d, f.lo) = (d, lo);
                                LaneRow::At(super::reads::at(doc, k, i))
                            }
                            row => LaneRow::Rel(row),
                        }
                    };
                    rows[j] = row;
                }
            }
        }
    }

    /// The lookups' rows of each lane of `m` (each lane's binding `b`, its row `id`), the other lanes' none: a probe a
    /// lane, as each lane's view row is found (`fill`).
    #[inline(always)]
    unsafe fn looks(&self, l: &Lanes, b: &BindAt<N>, id: R<N>, m: W<N>) {
        let mut rows = [[NONE; N]; 3];
        for j in 0..N {
            if m.test(j) {
                let r = l.st.looks_rows(b.t[j], id[j]);
                for (k, x) in r.iter().enumerate() {
                    rows[k][j] = *x;
                }
            }
        }
        self.lk.set(rows.map(Simd::from_array));
    }

    /// Column `c` of each lane's row.
    #[inline(always)]
    fn get(&self, c: u32) -> I<N> {
        // SAFETY: the row's own cache, a column's place written before its bit is set; each lane's row one the
        // relation has.
        unsafe {
            if c >= 16 {
                return self.at.get(c);
            }
            let v = &mut *self.v.get();
            if self.have.get() >> c & 1 != 0 {
                return v[c as usize].assume_init();
            }
            let x = self.at.get(c);
            v[c as usize].write(x);
            self.have.set(self.have.get() | 1 << c);
            x
        }
    }
}

/// What a walk does with its candidates (`Lanes::walk`).
trait Visit<const N: usize>
where
    LaneCount<N>: SupportedLaneCount,
{
    /// A tile of `nt` bindings begins: each one's group's first place and length (places to `nt` rounded up to `N`
    /// written).
    unsafe fn tile(&mut self, _nt: u32, _first: *const u32, _len: *const u32) {}
    /// Candidates `k..k + N` of a chunk: each lane's binding and row, `m` the lanes whose row matches.
    unsafe fn each(&mut self, l: &Lanes, b: &BindAt<N>, row: &Row<N>, m: W<N>, k: u32);
    /// A chunk's `n` candidates are done: the tile's bindings `lo..hi` had theirs at `sk[i]..ek[i]` of it.
    unsafe fn chunk(&mut self, _n: u32, _lo: u32, _hi: u32, _sk: &[u32], _ek: &[u32]) {}
    /// The tile of `nt` bindings from `ta` is done.
    unsafe fn tile_end(&mut self, _ta: u32, _nt: u32) {}
}

impl Lanes<'_> {
    /// Program column `k`'s values: a candidate's column, a slot, or a fused call's (`CALL`, as `St::colval`).
    #[inline(always)]
    fn colval<const N: usize>(&self, b: &BindAt<N>, row: &Row<N>, k: u32) -> I<N>
    where
        LaneCount<N>: SupportedLaneCount,
    {
        let s = self.st.s;
        match s.col_kind[k as usize] {
            2 => {
                let (v, ok) = self.arith(b, row, s.col_idx[k as usize]);
                ok.select(v, si(0))
            }
            3 => {
                let (_, ok) = self.arith(b, row, s.col_idx[k as usize]);
                ok.select(si(1), si(0))
            }
            _ => self.colval0(b, row, k),
        }
    }

    /// A column a call reads (`arith`): a candidate's or a slot, never another call's.
    #[inline(always)]
    fn colval0<const N: usize>(&self, b: &BindAt<N>, row: &Row<N>, k: u32) -> I<N>
    where
        LaneCount<N>: SupportedLaneCount,
    {
        let (s, k) = (self.st.s, k as usize);
        let v = match s.col_kind[k] {
            0 => row.get(s.col_idx[k]),
            // A lookup's column, each lane's row's (`St::look_value`); whether it found one (`St::looked`).
            4 => {
                let w = s.col_idx[k];
                let rows = row.lk.get()[(w >> 16) as usize & 3];
                // SAFETY: each lane's row one its lookup found (`Row::looks`), or none.
                Simd::from_array(core::array::from_fn(|j| unsafe { self.st.look_value(w, rows[j]) }))
            }
            5 => {
                let x = s.col_idx[k] as usize & 3;
                let rows = row.lk.get()[x];
                // SAFETY: lookup `x` one of the stage's (`Stage::nlooks`).
                Simd::from_array(core::array::from_fn(|j| i64::from(unsafe { self.st.looked(x, rows[j]) })))
            }
            _ => b.slot(s.col_idx[k]),
        };
        if s.col_doc[k] != 0 { self.docs(v) } else { v }
    }

    /// Each lane's node cell's document's key (`super::cell_doc`, decision 0724 §9: a based cell's by its page in the
    /// stage's directory, a keyed one's its high word).
    #[inline(always)]
    fn docs<const N: usize>(&self, v: I<N>) -> I<N>
    where
        LaneCount<N>: SupportedLaneCount,
    {
        let d = self.st.dir;
        // SAFETY: the stage's directory, bound for the stage's run (or none: `cell_doc` reads none of a null one).
        Simd::from_array(v.to_array().map(|x| unsafe { super::cell_doc(d, x) }))
    }

    #[inline(always)]
    fn parval<const N: usize>(&self, b: &BindAt<N>, k: u32) -> I<N>
    where
        LaneCount<N>: SupportedLaneCount,
    {
        let (s, k) = (self.st.s, k as usize);
        let v = if s.par_kind[k] == 0 { si(s.par_const[k]) } else { b.slot(s.par_slot[k]) };
        if s.par_doc[k] != 0 { self.docs(v) } else { v }
    }

    #[inline(always)]
    fn key<const N: usize>(&self, b: &BindAt<N>, k: u32) -> I<N>
    where
        LaneCount<N>: SupportedLaneCount,
    {
        let (s, k) = (self.st.s, k as usize);
        if s.key_kind[k] == 1 { b.slot(s.key_slot[k]) } else { si(s.key_const[k]) }
    }

    /// The lanes whose row's column `rng_col` lies in the stage's range (`St::in_range`), its ends each lane's
    /// binding's values past its keys.
    #[inline(always)]
    unsafe fn in_range<const N: usize>(&self, b: &BindAt<N>, row: &Row<N>) -> W<N>
    where
        LaneCount<N>: SupportedLaneCount,
    {
        let s = self.st.s;
        let (x, at) = (row.get(s.rng_col), s.nkeys);
        // A document's nodes: those whose cells' document is the lane's (`docs`).
        if s.rng & RNG_DOC != 0 {
            let d = self.key(b, at);
            return d.simd_ge(si(0)) & self.docs(x).simd_eq(d);
        }
        let mut m = W::<N>::splat(true);
        let mut k = at;
        if s.rng & RNG_LO != 0 {
            let a = self.key(b, k);
            m &= if s.rng & RNG_LO_IN != 0 { x.simd_ge(a) } else { x.simd_gt(a) };
            k += 1;
        }
        if s.rng & RNG_HI != 0 {
            let c = self.key(b, k);
            m &= if s.rng & RNG_HI_IN != 0 { x.simd_le(c) } else { x.simd_lt(c) };
        }
        m
    }

    /// Arithmetic bind `j`'s values and the lanes where they are defined (no overflow, no zero divisor), as `arith`.
    /// A product's, a quotient's and a remainder's overflow has no vector test on NEON: their lanes each.
    fn arith<const N: usize>(&self, b: &BindAt<N>, row: &Row<N>, j: u32) -> (I<N>, W<N>)
    where
        LaneCount<N>: SupportedLaneCount,
    {
        let a = &self.st.s.arith[j as usize];
        let x = if a[3] & 1 != 0 { self.parval(b, a[1]) } else { self.colval0(b, row, a[1]) };
        let y = if a[3] & 2 != 0 { self.parval(b, a[2]) } else { self.colval0(b, row, a[2]) };
        let each = |f: fn(i64, i64) -> Option<i64>| {
            let (xs, ys) = (x.to_array(), y.to_array());
            let r: [Option<i64>; N] = core::array::from_fn(|i| f(xs[i], ys[i]));
            (Simd::from_array(r.map(|v| v.unwrap_or(0))), Mask::from_array(r.map(|v| v.is_some())))
        };
        match a[0] {
            0 => {
                let r = x + y;
                (r, !((x ^ r) & (y ^ r)).is_negative())
            }
            1 => {
                let r = x - y;
                (r, !((x ^ y) & (x ^ r)).is_negative())
            }
            2 => each(i64::checked_mul),
            3 => each(i64::checked_div),
            4 => each(i64::checked_rem),
            5 => (x.simd_max(y), Mask::splat(true)),
            6 => (x.simd_min(y), Mask::splat(true)),
            // A node's text, as a test reads it: the lanes whose node has one (the head's bind makes it, `write_rows`).
            8 => {
                let xs = x.to_array();
                // SAFETY: the stage's node view, bound for it (`Batch::bind_node_texts`), held for the launch.
                let r: [bool; N] = core::array::from_fn(|i| unsafe { super::node_txt(self.st.ndir, xs[i], true).is_ok() });
                (si(0), Mask::from_array(r))
            }
            // A node's preorder key (`ARITH_NODE_ORDER`): each lane's node read off its tape through the stage's
            // node view; the lanes' rows are mostly one document's, found once and tried first for the next.
            _ => {
                let (xs, mut memo) = (x.to_array(), u32::MAX);
                // SAFETY: the stage's node view, bound for it (`Batch::bind_node_texts`), held for the launch.
                let r: [Option<i64>; N] = core::array::from_fn(|i| unsafe { super::node_order(self.st.dir, xs[i], &mut memo) });
                (Simd::from_array(r.map(|v| v.unwrap_or(0))), Mask::from_array(r.map(|v| v.is_some())))
            }
        }
    }

    #[inline(always)]
    fn defined<const N: usize>(&self, b: &BindAt<N>, row: &Row<N>) -> W<N>
    where
        LaneCount<N>: SupportedLaneCount,
    {
        let s = self.st.s;
        let mut ok = Mask::splat(true);
        for k in 0..s.nbinds.min(16) as usize {
            if s.bind_kind[k] == 3 {
                ok &= self.arith(b, row, s.bind_idx[k]).1;
            }
        }
        ok
    }

    /// The row program: bit x of each lane's value is operation x's.
    #[inline(always)]
    fn eval<const N: usize>(&self, b: &BindAt<N>, row: &Row<N>) -> U<N>
    where
        LaneCount<N>: SupportedLaneCount,
    {
        let s = self.st.s;
        let mut v = U::splat(0);
        for x in 0..s.nops.min(64) {
            let o = &s.ops[x as usize];
            let bit = |k: u32| (v >> U::splat(u64::from(k & 63))) & U::splat(1);
            let r: U<N> = match o[0] {
                0 => {
                    let w = (o[3] >> 8) & 255;
                    let a = lanes_of(self.colval(b, row, o[1]), w);
                    let c = if o[2] & 0x8000_0000 != 0 { self.parval(b, o[2] & 0xffff) } else { self.colval(b, row, o[2]) };
                    let c = lanes_of(c, w);
                    let m = match o[3] & 255 {
                        0 => a.simd_eq(c),
                        1 => a.simd_ne(c),
                        2 => a.simd_lt(c),
                        _ => a.simd_le(c),
                    };
                    m.select(U::splat(1), U::splat(0))
                }
                1 => U::splat(u64::from(o[1] != 0)),
                2 => bit(o[1]) ^ U::splat(1),
                3 => bit(o[1]) & bit(o[2]),
                4 => bit(o[1]) | bit(o[2]),
                5 => bit(o[1]) ^ bit(o[2]),
                _ => bit(o[1]) & !bit(o[2]) & U::splat(1),
            };
            v |= r << U::splat(u64::from(x));
        }
        v
    }

    #[inline(always)]
    fn out_bit<const N: usize>(&self, v: U<N>, k: u32) -> W<N>
    where
        LaneCount<N>: SupportedLaneCount,
    {
        ((v >> U::splat(u64::from(self.st.s.outputs[k as usize] & 63))) & U::splat(1)).simd_ne(U::splat(0))
    }

    /// The lanes whose row passes the stage's last output (or all, with none).
    #[inline(always)]
    fn passes<const N: usize>(&self, b: &BindAt<N>, row: &Row<N>) -> W<N>
    where
        LaneCount<N>: SupportedLaneCount,
    {
        let s = self.st.s;
        let ok = self.defined(b, row);
        if s.last == NONE {
            return ok;
        }
        ok & self.out_bit(self.eval(b, row), s.last)
    }

    /// Each lane's binding's group of candidate places (where `live`): its keys' hash's group of the relation's index
    /// (none where the screen holds no key), or every row with no keys; its first place and its end.
    #[inline(always)]
    unsafe fn group<const N: usize>(&self, f: *const u8, b: &BindAt<N>, live: W<N>) -> (R<N>, R<N>)
    where
        LaneCount<N>: SupportedLaneCount,
    {
        let s = self.st.s;
        let nk = s.nkeys.min(8);
        if nk == 0 {
            let first = sr(s.r_from);
            return (first, first + live.cast::<i32>().select(sr(self.st.rows()), sr(0)));
        }
        let mut h = U::splat(KEY_SEED);
        for k in 0..nk {
            h = ln::key_mix(h, self.key(b, k).cast::<u64>());
        }
        let mut go = live;
        if s.screen != 0 && s.screen <= nk {
            let (lo, hi) = ln::bloom_hash(self.key(b, s.screen - 1).cast::<u64>());
            go &= ln::bloom_may(f.add(s.screen_at as usize), lo, hi).cast::<i64>();
        }
        let (first, len) = ln::rel_group(self.d, s.r_index, h);
        (first, first + go.cast::<i32>().select(len, sr(0)))
    }

    /// The lanes of `m` whose row (`id`, found in `row`) is live, has the binding's keys, passes the relation's column
    /// tests and lies in the stage's range (`St::matches`).
    #[inline(always)]
    unsafe fn matched<const N: usize>(&self, b: &BindAt<N>, row: &Row<N>, id: R<N>, mut m: W<N>) -> W<N>
    where
        LaneCount<N>: SupportedLaneCount,
    {
        let s = self.st.s;
        if s.r_dead != 0 {
            m &= !ln::rel_dead(self.dead, id).cast::<i64>();
        }
        for k in 0..s.nkeys.min(8) as usize {
            m &= row.get(s.key_rcol[k]).simd_eq(self.key(b, k as u32));
        }
        for k in 0..s.ntests.min(8) as usize {
            m &= row.get(s.test_a[k]).simd_eq(row.get(s.test_b[k]));
        }
        if s.rng != 0 {
            m &= self.in_range(b, row);
        }
        m
    }

    /// Bindings `t0..t1`' candidates, a tile of bindings at a time: their groups found `N` bindings a step, their
    /// places expanded into chunks of candidates, `N` candidates a step for `v`.
    unsafe fn walk<const N: usize>(&self, f: *const u8, t0: u32, t1: u32, v: &mut impl Visit<N>)
    where
        LaneCount<N>: SupportedLaneCount,
    {
        let s = self.st.s;
        let nk = s.nkeys.min(8) as usize;
        let iota = lane::<N>();
        // Unwritten scratch: `first` and `len` written to the tile's bindings rounded up to `N`, `cb` and `cq` to a
        // chunk's candidates and a step past; `sk` and `ek`, read a step past a chunk's bindings, zeroed.
        let (mut first, mut len) = (scratch::<{ TILE + SLACK }>(), scratch::<{ TILE + SLACK }>());
        let (first, len) = (sp(&mut first), sp(&mut len));
        let (mut cb, mut cq) = (scratch::<{ CANDS + SLACK }>(), scratch::<{ CANDS + SLACK }>());
        let (cb, cq) = (sp(&mut cb), sp(&mut cq));
        let (mut sk, mut ek) = ([0u32; TILE + SLACK], [0u32; TILE + SLACK]);
        let mut row = Row::empty(self);
        let mut ta = t0;
        while ta < t1 {
            let nt = (t1 - ta).min(TILE as u32);
            // The tile's groups, `N` bindings a step: their keys one load each, hashed, screened and found together.
            let mut g = 0;
            while g < nt {
                let t = sr::<N>(ta + g) + iota;
                let live = t.simd_lt(sr(ta + nt));
                let b = BindAt::new(self, live.select(t, sr(ta + g)), live.all());
                let (a, e) = self.group(f, &b, live.cast::<i64>());
                st(first.add(g as usize), a);
                st(len.add(g as usize), e - a);
                g += N as u32;
            }
            v.tile(nt, first, len);
            // The candidates, `CANDS` a chunk: each binding's group's places in order (a group longer than the room
            // left goes on in the next chunk).
            let (mut i, mut j) = (0u32, 0u32);
            while i < nt {
                let lo = i;
                let mut n = 0u32;
                while i < nt && n < CANDS as u32 {
                    let take = (*len.add(i as usize) - j).min(CANDS as u32 - n);
                    sk[i as usize] = n;
                    let mut c = 0;
                    while c < take {
                        st(cb.add((n + c) as usize), sr::<N>(i));
                        st(cq.add((n + c) as usize), sr::<N>(*first.add(i as usize) + j + c) + iota);
                        c += N as u32;
                    }
                    n += take;
                    j += take;
                    ek[i as usize] = n;
                    if j < *len.add(i as usize) {
                        break;
                    }
                    i += 1;
                    j = 0;
                }
                let hi = if j > 0 { i + 1 } else { i };
                // A step past the chunk's candidates written: a last step's lanes past them read written words,
                // which `valid` sets aside.
                st(cb.add(n as usize), sr::<N>(0));
                st(cq.add(n as usize), sr::<N>(0));
                let mut k = 0;
                while k < n {
                    let valid = (sr::<N>(k) + iota).simd_lt(sr(n));
                    let (bi, q) = (ld::<N>(cb.add(k as usize)), ld::<N>(cq.add(k as usize)));
                    let (bi, q) = (valid.select(bi, sr(bi[0])), valid.select(q, sr(q[0])));
                    let b = BindAt::new(self, sr::<N>(ta) + bi, false);
                    // A whole step of one group's consecutive places: its rows one load.
                    let id = if nk == 0 {
                        q
                    } else if valid.all() && q.simd_eq(sr::<N>(q[0]) + iota).all() {
                        ln::rel_group_rows(self.d, s.r_index, q[0])
                    } else {
                        ln::rel_group_row(self.d, s.r_index, q)
                    };
                    row.fill(self, id);
                    let m = self.matched(&b, &row, id, valid.cast::<i64>());
                    if s.nlooks > 0 {
                        row.looks(self, &b, id, m);
                    }
                    v.each(self, &b, &row, m, k);
                    k += N as u32;
                }
                v.chunk(n, lo, hi, &sk, &ek);
            }
            v.tile_end(ta, nt);
            ta += nt;
        }
    }

    /// The lanes `m`'s nodes whose text a bind of the stage makes and the node view does not hold, noted in the
    /// stage's `unheld` (`St::texts_unheld`, its counter's word past its counts).
    #[inline(always)]
    unsafe fn texts_unheld<const N: usize>(&self, b: &BindAt<N>, row: &Row<N>, m: W<N>)
    where
        LaneCount<N>: SupportedLaneCount,
    {
        let s = self.st.s;
        for k in 0..s.nbinds.min(16) as usize {
            let i = s.bind_idx[k];
            if s.bind_kind[k] != 0 || !self.st.makes_text(i) {
                continue;
            }
            let a = &s.arith[(s.col_idx[i as usize] & 7) as usize];
            let xs = if a[3] & 1 != 0 { self.parval(b, a[1]) } else { self.colval0(b, row, a[1]) }.to_array();
            if (0..N).any(|j| m.test(j) && super::node_txt(self.st.ndir, xs[j], true).is_err()) {
                self.st.unheld.set(true);
            }
        }
    }

    /// Each lane's row's slots and binds, each column's values given to `out` with the column. A node's text a bind
    /// makes (`St::makes_text`) is made for the lanes written (`w`) alone, each into the arena.
    #[inline(always)]
    unsafe fn write_rows<const N: usize>(&self, b: &BindAt<N>, row: &Row<N>, w: W<N>, mut out: impl FnMut(I<N>, u32))
    where
        LaneCount<N>: SupportedLaneCount,
    {
        let s = self.st.s;
        for k in 0..s.nslots.min(16) {
            out(b.slot(k), k);
        }
        for k in 0..s.nbinds.min(16) as usize {
            let i = s.bind_idx[k];
            let v = match s.bind_kind[k] {
                0 if self.st.makes_text(i) => {
                    let a = &s.arith[(s.col_idx[i as usize] & 7) as usize];
                    let xs = if a[3] & 1 != 0 { self.parval(b, a[1]) } else { self.colval0(b, row, a[1]) }.to_array();
                    Simd::from_array(core::array::from_fn(|j| if w.test(j) { self.st.made_of(xs[j]) } else { 0 }))
                }
                3 => {
                    let (v, ok) = self.arith(b, row, i);
                    ok.select(v, si(0))
                }
                0 => self.colval(b, row, i),
                1 => self.parval(b, i),
                _ => row.get(i),
            };
            out(v, s.bind_slot[k]);
        }
    }
}

/// A count's walk: each binding's rows out (a semi-join's and an anti-join's 0 or 1) into `counts`, the rows matched
/// and passed into `p0` and `q`. A candidate's verdict is a bit of the chunk's exclusive prefix sums (`pre`); a
/// binding's count, the sums at its candidates' end less at their start.
struct Count<const N: usize>
where
    LaneCount<N>: SupportedLaneCount,
{
    counts: *mut u32,
    /// The tile's counts, zeroed a step past its bindings at each tile (`chunk` adds a whole step); the chunk's
    /// prefix sums, written to its candidates rounded up to `N` and at its end. Neither zeroed at its making.
    cnt: Scratch<{ TILE + SLACK }>,
    pre: Scratch<{ CANDS + SLACK + 1 }>,
    run: u32,
    p0: I<N>,
    q: [I<N>; 16],
    /// A join's finds (`V`, `stage_count_one`'s; null: none kept): the tile's bindings' first places (`NONE` where
    /// their groups are longer than `FINDS_MAX`), their bits, their candidates in the chunks before, and the chunk's
    /// verdicts, a bit a candidate.
    v: *mut i64,
    /// Each written at each tile to its bindings rounded up to `N`, where finds are kept.
    lo: Scratch<{ TILE + SLACK }>,
    bits: Scratch<{ TILE + SLACK }>,
    seen: Scratch<{ TILE + SLACK }>,
    pb: [u64; (CANDS + SLACK) / 64 + 2],
}

impl<const N: usize> Visit<N> for Count<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    unsafe fn tile(&mut self, nt: u32, first: *const u32, len: *const u32) {
        // A step past the bindings: `chunk` adds to a whole step's counts.
        sp(&mut self.cnt).write_bytes(0, nt as usize + N);
        if self.v.is_null() {
            return;
        }
        let mut i = 0;
        while i < nt as usize {
            // The tile's arrays, `SLACK` past its bindings; `first` and `len` written to them rounded up to `N`.
            let short = ld::<N>(len.add(i)).simd_le(sr(FINDS_MAX));
            st(sp(&mut self.lo).add(i), short.select(ld::<N>(first.add(i)), sr(NONE)));
            st(sp(&mut self.bits).add(i), sr(0));
            st(sp(&mut self.seen).add(i), sr(0));
            i += N;
        }
        // And a step past: `chunk` reads a whole step from a binding not a multiple of `N`.
        st(sp(&mut self.lo).add(i), sr(NONE));
        st(sp(&mut self.bits).add(i), sr(0));
        st(sp(&mut self.seen).add(i), sr(0));
    }

    unsafe fn each(&mut self, l: &Lanes, b: &BindAt<N>, row: &Row<N>, m: W<N>, k: u32) {
        let s = l.st.s;
        let pass = if s.mode != 0 || !m.any() {
            m
        } else {
            self.p0 += ones(m);
            let ok = m & l.defined(b, row);
            l.texts_unheld(b, row, m);
            let v = if s.nops > 0 { l.eval(b, row) } else { U::splat(0) };
            for (q, &bit) in self.q.iter_mut().zip(&s.passed).take(s.npassed.min(16) as usize) {
                *q += ones(if bit == NONE { ok } else { ok & l.out_bit(v, bit) });
            }
            if s.last == NONE { ok } else { ok & l.out_bit(v, s.last) }
        };
        let bits = pass.to_bitmask();
        st(sp(&mut self.pre).add(k as usize), sr::<N>(self.run) + ranks::<N>(bits));
        self.run += bits.count_ones();
        if !self.v.is_null() {
            // `k` is a multiple of `N`, a power of two below 64: its bits in one word.
            self.pb[k as usize / 64] |= bits << (k % 64);
        }
    }

    unsafe fn chunk(&mut self, n: u32, lo: u32, hi: u32, sk: &[u32], ek: &[u32]) {
        let pre = sp(&mut self.pre);
        *pre.add(n as usize) = self.run;
        self.run = 0;
        let mut i = lo;
        while i < hi {
            let on = (sr::<N>(i) + lane::<N>()).simd_lt(sr(hi)).cast::<isize>();
            let (a, e) = (ld::<N>(sk.as_ptr().add(i as usize)), ld::<N>(ek.as_ptr().add(i as usize)));
            // A binding's candidates' ends, at most `n`: places of `pre` this chunk wrote.
            let pre = Simd::splat(pre.cast_const());
            let got = R::gather_select_ptr(pre.wrapping_add(e.cast::<usize>()), on, sr(0)) - R::gather_select_ptr(pre.wrapping_add(a.cast::<usize>()), on, sr(0));
            let c = sp(&mut self.cnt).add(i as usize);
            st(c, ld::<N>(c) + got);
            if !self.v.is_null() {
                // Each binding's verdicts here, its candidates `a..e` of the chunk: a field of at most `FINDS_MAX`
                // bits (a longer group's, unread), past the bits of its candidates in the chunks before.
                let w = ln::gather64_ix(self.pb.as_ptr().cast::<u8>(), a >> sr(3), 0);
                let n = (e - a).cast::<u64>();
                let field = (w >> (a & sr(7)).cast::<u64>()) & ((Simd::splat(1u64) << n) - Simd::splat(1));
                let (bp, pp) = (sp(&mut self.bits).add(i as usize), sp(&mut self.seen).add(i as usize));
                let seen = ld::<N>(pp);
                let bits = ld::<N>(bp) | (field << seen.cast::<u64>()).cast::<u32>();
                st(bp, on.cast::<i32>().select(bits, ld::<N>(bp)));
                st(pp, on.cast::<i32>().select(seen + (e - a), seen));
            }
            i += N as u32;
        }
        if !self.v.is_null() {
            self.pb.fill(0);
        }
    }

    unsafe fn tile_end(&mut self, ta: u32, nt: u32) {
        core::ptr::copy_nonoverlapping(sp(&mut self.cnt).cast_const(), self.counts.add(ta as usize), nt as usize);
        if self.v.is_null() {
            return;
        }
        let (lo, bits) = (sp(&mut self.lo), sp(&mut self.bits));
        for i in 0..nt as usize {
            let (lo, bits) = (*lo.add(i), *bits.add(i));
            *self.v.add(ta as usize + i) = if lo == NONE { FINDS_WALK } else { (u64::from(lo) | u64::from(bits) << 32) as i64 };
        }
    }
}

/// Bindings `t0..t1` of a relational stage (`runs_at_lanes`), all below its input's rows: each one's count of rows
/// out (a semi-join's and an anti-join's 0 or 1) into `counts`, its rows matched and passed into `acc`.
pub(super) unsafe fn stage_count_lanes<const N: usize>(st: &St, j: &Job, counts: *mut u32, v: *mut i64, t0: u32, t1: u32, acc: &mut [u32; 17])
where
    LaneCount<N>: SupportedLaneCount,
{
    let s = st.s;
    let l = Lanes { st, d: (st.r as *const u8).wrapping_add(s.r_at as usize), dead: (st.r as *const u8).wrapping_add(s.r_dead as usize), far: st.far };
    let v = if s.mode == 0 { v } else { core::ptr::null_mut() };
    let mut v = Count::<N> {
        counts,
        cnt: scratch(),
        pre: scratch(),
        run: 0,
        p0: si(0),
        q: [si(0); 16],
        v,
        lo: scratch(),
        bits: scratch(),
        seen: scratch(),
        pb: [0; (CANDS + SLACK) / 64 + 2],
    };
    if s.mode != 0 {
        // A semi-join's binding is 1 where its walk found a row, an anti-join's where it found none.
        struct Exists<'c, const N: usize>(&'c mut Count<N>, bool)
        where
            LaneCount<N>: SupportedLaneCount;
        impl<const N: usize> Visit<N> for Exists<'_, N>
        where
            LaneCount<N>: SupportedLaneCount,
        {
            unsafe fn tile(&mut self, nt: u32, first: *const u32, len: *const u32) {
                self.0.tile(nt, first, len);
            }
            unsafe fn each(&mut self, l: &Lanes, b: &BindAt<N>, row: &Row<N>, m: W<N>, k: u32) {
                self.0.each(l, b, row, m, k);
            }
            unsafe fn chunk(&mut self, n: u32, lo: u32, hi: u32, sk: &[u32], ek: &[u32]) {
                self.0.chunk(n, lo, hi, sk, ek);
            }
            unsafe fn tile_end(&mut self, ta: u32, nt: u32) {
                let anti = self.1;
                let cnt = sp(&mut self.0.cnt);
                for i in 0..nt as usize {
                    *cnt.add(i) = u32::from((*cnt.add(i) > 0) != anti);
                }
                self.0.tile_end(ta, nt);
            }
        }
        // The count held where it was made: moved, its scratch was a copy of 8 KB each range.
        let mut e = Exists(&mut v, s.mode == 2);
        l.walk(j.f, t0, t1, &mut e);
        return;
    }
    l.walk(j.f, t0, t1, &mut v);
    acc[0] += v.p0.reduce_sum() as u32;
    for (a, q) in acc[1..].iter_mut().zip(&v.q).take(s.npassed.min(16) as usize) {
        *a += q.reduce_sum() as u32;
    }
}

/// A join's scatter's walk: the rows that pass, in their order, each at the next place from the range's first
/// offset (a stream compaction), below the stage's room.
struct Scatter {
    o: *mut i64,
    run: u32,
    /// The range's last place and the stage's room, the lesser: the places this range's rows may take.
    end: u32,
}

/// For each 8 lanes' bits, the bytes of 8 64-bit lanes that move the lanes of the bits to the front, in their order
/// (the rest, lane 0's): a stream compaction's table lookup (`swizzle_dyn`).
const PACK64: [[u8; 64]; 256] = {
    let mut t = [[0u8; 64]; 256];
    let mut bits = 0;
    while bits < 256 {
        let (mut k, mut i) = (0, 0);
        while i < 8 {
            if bits >> i & 1 != 0 {
                let mut b = 0;
                while b < 8 {
                    t[bits][8 * k + b] = (8 * i + b) as u8;
                    b += 1;
                }
                k += 1;
            }
            i += 1;
        }
        bits += 1;
    }
    t
};

/// The 8 values of `v` (`N` is 8) of the lanes of `bits`, in their order, at `p`, and values past them up to `p + 8`
/// (places a later row takes).
#[inline(always)]
unsafe fn pack8<const N: usize>(v: I<N>, ix: Simd<u8, 64>, p: *mut i64)
where
    LaneCount<N>: SupportedLaneCount,
{
    let b = Simd::<u8, 64>::from_array(core::mem::transmute_copy::<I<N>, [u8; 64]>(&v));
    p.cast::<[u8; 64]>().write_unaligned(b.swizzle_dyn(ix).to_array());
}

impl<const N: usize> Visit<N> for Scatter
where
    LaneCount<N>: SupportedLaneCount,
{
    unsafe fn each(&mut self, l: &Lanes, b: &BindAt<N>, row: &Row<N>, m: W<N>, _: u32) {
        if !m.any() {
            return;
        }
        self.put(l, b, row, m & l.passes(b, row));
    }
}

impl Scatter {
    /// The rows of lanes `w` out, in their order, from the next place.
    #[inline(always)]
    unsafe fn put<const N: usize>(&mut self, l: &Lanes, b: &BindAt<N>, row: &Row<N>, w: W<N>)
    where
        LaneCount<N>: SupportedLaneCount,
    {
        let bits = w.to_bitmask();
        if bits == 0 {
            return;
        }
        let (o, cap) = (self.o, l.st.s.cap_out as usize);
        if N == 8 && self.run + 8 <= self.end {
            // Room for all 8 in this range: each column's lanes packed to the front and stored, 8 places at once.
            let ix = Simd::<u8, 64>::from_array(PACK64[bits as usize]);
            let at = self.run as usize;
            l.write_rows(b, row, w, |v, c| pack8(v, ix, o.add(c as usize * cap + at)));
        } else {
            let a = sr::<N>(self.run) + ranks::<N>(bits);
            let on = (w & a.simd_lt(sr(l.st.s.cap_out)).cast::<i64>()).to_bitmask();
            l.write_rows(b, row, w, |v, c| ln::scatter64_ix(v.cast::<u64>(), o.add(c as usize * cap).cast::<u8>(), a, 3, on));
        }
        self.run += bits.count_ones();
    }
}

/// Bindings `t0..t1` of a join (`runs_at_lanes`, mode 0), all its live bindings from `t0`: their rows out from `t0`'s
/// offset (`offsets`, less `o0`; each binding's follow the one before's), below the stage's room.
pub(super) unsafe fn stage_scatter_lanes<const N: usize>(st: &St, j: &Job, offsets: *const u32, o: *mut i64, finds: *const i64, t0: u32, t1: u32)
where
    LaneCount<N>: SupportedLaneCount,
{
    let s = st.s;
    let l = Lanes { st, d: (st.r as *const u8).wrapping_add(s.r_at as usize), dead: (st.r as *const u8).wrapping_add(s.r_dead as usize), far: st.far };
    let o0 = *offsets;
    let end = (*offsets.add(t1 as usize)).wrapping_sub(o0).min(s.cap_out);
    let mut v = Scatter { o, run: (*offsets.add(t0 as usize)).wrapping_sub(o0), end };
    if N != 8 {
        l.walk::<N>(j.f, t0, t1, &mut v);
        return;
    }
    // A tile at a time: its bindings' finds (`stage_count_one`'s) where each has them, else its walk again.
    let mut ta = t0;
    while ta < t1 {
        let nt = (t1 - ta).min(TILE as u32);
        let f = finds.add(ta as usize);
        if (0..nt as usize).any(|i| *f.add(i) as u32 == NONE) {
            l.walk::<N>(j.f, ta, ta + nt, &mut v);
        } else {
            l.found::<N>(f, ta, nt, &mut v);
        }
        ta += nt;
    }
}

/// For each byte, the places of its set bits in order (the rest 0): a binding's finds' candidates, 8 bits a read.
const PLACES8: [[u32; 8]; 256] = {
    let mut t = [[0u32; 8]; 256];
    let mut bits = 0;
    while bits < 256 {
        let (mut k, mut i) = (0, 0);
        while i < 8 {
            if bits >> i & 1 != 0 {
                t[bits][k] = i as u32;
                k += 1;
            }
            i += 1;
        }
        bits += 1;
    }
    t
};

impl Lanes<'_> {
    /// A tile's `nt` bindings from `ta` out by their finds (`f`, every one's kept): their candidates that are rows
    /// out, expanded into chunks in their order, `N` (8) rows a step, none probed or tested again.
    unsafe fn found<const N: usize>(&self, f: *const i64, ta: u32, nt: u32, v: &mut Scatter)
    where
        LaneCount<N>: SupportedLaneCount,
    {
        let s = self.st.s;
        let iota = lane::<N>();
        // Unwritten scratch: written to a chunk's candidates and a step past, as `walk`'s.
        let (mut cb, mut cq) = (scratch::<{ CANDS + SLACK }>(), scratch::<{ CANDS + SLACK }>());
        let (cb, cq) = (sp(&mut cb), sp(&mut cq));
        let mut row = Row::empty(self);
        let mut i = 0u32;
        while i < nt {
            // The rows out of bindings from `i`, while a chunk has room for another's `FINDS_MAX`.
            let mut n = 0u32;
            while i < nt && n <= (CANDS as u32) - FINDS_MAX {
                let w = *f.add(i as usize) as u64;
                let (mut at, mut bits) = (w as u32, (w >> 32) as u32);
                while bits != 0 {
                    let byte = (bits & 255) as usize;
                    st(cq.add(n as usize), sr::<N>(at) + Simd::from_slice(&PLACES8[byte]));
                    st(cb.add(n as usize), sr::<N>(i));
                    n += byte.count_ones();
                    bits >>= 8;
                    at += 8;
                }
                i += 1;
            }
            st(cb.add(n as usize), sr::<N>(0));
            st(cq.add(n as usize), sr::<N>(0));
            let mut k = 0;
            while k < n {
                let valid = (sr::<N>(k) + iota).simd_lt(sr(n));
                let (bi, q) = (ld::<N>(cb.add(k as usize)), ld::<N>(cq.add(k as usize)));
                let (bi, q) = (valid.select(bi, sr(bi[0])), valid.select(q, sr(q[0])));
                let b = BindAt::new(self, sr::<N>(ta) + bi, false);
                let id = if s.nkeys == 0 {
                    q
                } else if valid.all() && q.simd_eq(sr::<N>(q[0]) + iota).all() {
                    ln::rel_group_rows(self.d, s.r_index, q[0])
                } else {
                    ln::rel_group_row(self.d, s.r_index, q)
                };
                row.fill(self, id);
                if s.nlooks > 0 {
                    row.looks(self, &b, id, valid.cast::<i64>());
                }
                v.put(self, &b, &row, valid.cast::<i64>());
                k += N as u32;
            }
        }
    }
}

/// The ranges of scans carrying lookups run at lanes (`scan_count_lanes`, `scan_scatter_lanes`), for a test to know
/// the path it ran (test hooks alone).
#[cfg(feature = "test-hooks")]
pub static SCAN_LOOKS_AT_LANES: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

/// The ranges of scans carrying lookups run at lanes so far (`SCAN_LOOKS_AT_LANES`).
#[cfg(feature = "test-hooks")]
pub fn scan_looks_at_lanes() -> u64 {
    SCAN_LOOKS_AT_LANES.load(core::sync::atomic::Ordering::Relaxed)
}

/// Whether a scan (`scan_count_range`'s) runs at lanes: its candidates its relation's rows in order (walk 0), read
/// where they lie or in its view, with no walk of the tape (`has`, a parent's children); not one that keeps every
/// candidate (`scan_keeps_all`), whose counts are ones. A scan carrying lookups (`Stage::nlooks`) is one: each
/// matched lane's found by its probe (`St::looks_rows`), as a join's.
pub(super) fn scan_at_lanes(s: &Stage, c: &ScanCands) -> bool {
    c.how == 0 && s.v_has == 0 && s.v_parent == 0 && s.nkeys <= 8 && s.nslots <= 16 && !scan_keeps_all(s, c)
}

/// A scan's candidates `r..` up to `r1`, `N` a step: each step's lanes, its rows' ids (a lane past `r1` lane 0's).
#[inline(always)]
fn scan_step<const N: usize>(c: &ScanCands, r: u32, r1: u32) -> (W<N>, R<N>)
where
    LaneCount<N>: SupportedLaneCount,
{
    let valid = (sr::<N>(r) + lane::<N>()).simd_lt(sr(r1));
    let id0 = c.lo.wrapping_add(r);
    (valid.cast::<i64>(), valid.select(sr::<N>(id0) + lane::<N>(), sr(id0)))
}

/// A scan's lookups' rows a candidate (`metal_join`'s `look_words`): past its four words of candidates (`ScanCands`, at
/// `v`), lookup `k`'s row of candidate `r` at `k * nr + r`.
#[inline(always)]
unsafe fn scan_looks_at(v: *mut i64, s: &Stage, k: usize, r: u32) -> *mut u32 {
    v.cast::<u32>().add(4 + k * s.nr as usize + r as usize)
}

/// A scan's (`scan_at_lanes`) candidates `r0..r1`, all below its candidates' count: each one's count (`scan_count_one`'s,
/// 0 or 1) into `counts`, its stage's counters added to `acc`, and its lookups' rows (`NONE` for a candidate not
/// passed) past its words at `v` (`scan_looks_at`) for its scatter. Its binding is the job's one (thread 0's slots).
pub(super) unsafe fn scan_count_lanes<const N: usize>(st: &St, c: &ScanCands, counts: *mut u32, v: *mut i64, r0: u32, r1: u32, acc: &mut [u32; 17])
where
    LaneCount<N>: SupportedLaneCount,
{
    let s = st.s;
    #[cfg(feature = "test-hooks")]
    if s.nlooks > 0 {
        SCAN_LOOKS_AT_LANES.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
    }
    let l = Lanes { st, d: (st.r as *const u8).wrapping_add(s.r_at as usize), dead: (st.r as *const u8).wrapping_add(s.r_dead as usize), far: st.far };
    let b = BindAt::new(&l, sr(0), false);
    let mut row = Row::empty(&l);
    let unheld = s.counter != NONE && st.makes_texts();
    let (mut p0, mut q) = (si::<N>(0), [si::<N>(0); 16]);
    let mut r = r0;
    while r < r1 {
        let (valid, id) = scan_step::<N>(c, r, r1);
        row.fill(&l, id);
        let m = l.matched(&b, &row, id, valid);
        let mut pass = m;
        if m.any() {
            if s.nlooks > 0 {
                row.looks(&l, &b, id, m);
            }
            let v = if s.nops > 0 { l.eval(&b, &row) } else { U::splat(0) };
            if unheld {
                l.texts_unheld(&b, &row, m);
            }
            if s.counter != NONE {
                p0 += ones(m);
                for (q, &bit) in q.iter_mut().zip(&s.passed).take(s.npassed.min(16) as usize) {
                    *q += ones(if bit == NONE { m } else { m & l.out_bit(v, bit) });
                }
            }
            if s.last != NONE {
                pass &= l.out_bit(v, s.last);
            }
        }
        crate::stage_prof::tally(8, u64::from(valid.to_bitmask().count_ones()));
        crate::stage_prof::tally(9, u64::from(m.to_bitmask().count_ones()));
        let k = ones(pass).cast::<u32>();
        let lk = row.lk.get();
        let full = r + N as u32 <= r1;
        if full {
            self::st(counts.add(r as usize), k);
        } else {
            for x in 0..(r1 - r) as usize {
                *counts.add(r as usize + x) = k[x];
            }
        }
        // The passed candidates' lookups' rows, for the scatter (its rows out are these).
        for (q, rows) in lk.iter().enumerate().take(s.nlooks.min(3) as usize) {
            let rows = pass.cast::<i32>().select(*rows, sr(NONE));
            let at = scan_looks_at(v, s, q, r);
            if full {
                self::st(at, rows);
            } else {
                for x in 0..(r1 - r) as usize {
                    *at.add(x) = rows[x];
                }
            }
        }
        r += N as u32;
    }
    acc[0] += p0.reduce_sum() as u32;
    for (a, q) in acc[1..].iter_mut().zip(&q).take(s.npassed.min(16) as usize) {
        *a += q.reduce_sum() as u32;
    }
}

/// A scan's (`scan_at_lanes`) candidates `r0..r1`, all below its candidates' count: the kept ones (their scanned
/// counts, `offsets`, less `o0`) out in their order from `r0`'s place, below the stage's room. A step of none kept
/// reads no row.
pub(super) unsafe fn scan_scatter_lanes<const N: usize>(st: &St, c: &ScanCands, offsets: *const u32, o: *mut i64, v: *mut i64, r0: u32, r1: u32)
where
    LaneCount<N>: SupportedLaneCount,
{
    let s = st.s;
    #[cfg(feature = "test-hooks")]
    if s.nlooks > 0 {
        SCAN_LOOKS_AT_LANES.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
    }
    let l = Lanes { st, d: (st.r as *const u8).wrapping_add(s.r_at as usize), dead: (st.r as *const u8).wrapping_add(s.r_dead as usize), far: st.far };
    let b = BindAt::new(&l, sr(0), false);
    let mut row = Row::empty(&l);
    let o0 = *offsets;
    let end = (*offsets.add(r1 as usize)).wrapping_sub(o0).min(s.cap_out);
    let mut out = Scatter { o, run: (*offsets.add(r0 as usize)).wrapping_sub(o0), end };
    let mut r = r0;
    while r < r1 {
        let (valid, id) = scan_step::<N>(c, r, r1);
        let kept = if r + N as u32 <= r1 {
            (ld::<N>(offsets.add(r as usize + 1)) - ld::<N>(offsets.add(r as usize))).simd_ne(sr(0)).cast::<i64>()
        } else {
            let at = |x: usize| if r as usize + x < r1 as usize { *offsets.add(r as usize + x + 1) != *offsets.add(r as usize + x) } else { false };
            W::<N>::from_array(core::array::from_fn(at))
        };
        let w = kept & valid;
        if w.any() {
            row.fill(&l, id);
            if s.nlooks > 0 {
                // The rows its count found (`scan_count_lanes`), not probed again.
                let mut lk = [sr::<N>(NONE); 3];
                for (q, rows) in lk.iter_mut().enumerate().take(s.nlooks.min(3) as usize) {
                    let at = scan_looks_at(v, s, q, r);
                    *rows = if r + N as u32 <= r1 { ld::<N>(at) } else { Simd::from_array(core::array::from_fn(|x| if r + (x as u32) < r1 { *at.add(x) } else { NONE })) };
                }
                row.lk.set(lk);
            }
            out.put(&l, &b, &row, w);
        }
        r += N as u32;
    }
}
