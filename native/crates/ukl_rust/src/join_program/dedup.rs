//! A set's dedup as a composition (decision 0747): `Dedup<C, S, W, H>`, a codec (`Codec`: what a candidate is
//! compared as), a split (`Split`: one part, its table's cells shared), duplicates within the batch (`Within`) and the
//! rows its relation holds (`Held`). Every combination runs the dedup's phases (`SetDedup::phase`) as the program
//! encodes them: clear, claim or key, mark, scatter. Its mark and scatter are written once (`mark`, `scatter`), over
//! the positions the `Within` orders its candidates in (a claim's: its rows; a sort's: its sorted keys).
//!
//! The combinations (`phase`, by the dedup's words):
//!
//! | `sorted` | `seen` | combination                              |
//! |---|---|---|
//! | 0 | 0      | `Dedup<Cols, Whole, Claim, NoHeld>`             |
//! | 0 | 1 or 2 | `Dedup<Cols, Whole, Claim, Map>`                |
//! | 1 | 0      | `Dedup<Packed, Whole, Sort, NoHeld>`            |
//! | 1 | 1 or 2 | `Dedup<Packed, Whole, Sort, Bits>`              |

use super::dedup_lanes::{self, Rows};
use super::*;
/// The dedup's words, as the program encodes them (`Dedup` there; here `Dedup` is the composition).
use super::Dedup as Words;
use core::marker::PhantomData;

/// The lanes a dedup's work takes at once.
const N: usize = stage_lanes::LANES;
type Lanes = Mask<i32, N>;

/// What a dedup's phase reads and writes, for one range of its items.
pub(super) struct Cx<'a> {
    pub(super) d: &'a Words,
    /// Its rows in.
    pub(super) t: *const i64,
    pub(super) totals: *mut u32,
    /// Its scratch: a claim's places, or a sort's region (`WideAt`).
    pub(super) h: *mut u32,
    /// Its counts, then their offsets.
    pub(super) c: *mut u32,
    /// Its rows out.
    pub(super) o: *mut i64,
    /// The head relation's block.
    pub(super) rel: *const u8,
    /// Its relation's map or bitmap's block.
    pub(super) vc: *mut u8,
    /// A sort's packed key (`HeadKeyP`); null for a claim.
    pub(super) key: *const u32,
    pub(super) eb: u32,
}

impl Cx<'_> {
    /// Its rows in.
    unsafe fn n(&self) -> u32 {
        (*self.totals.add(self.d.in_slot as usize)).min(self.d.cap)
    }
    unsafe fn head_key(&self) -> &HeadKeyP {
        &*(self.key as *const HeadKeyP)
    }
    /// A sort's keys: in (`which` 0) or sorted (its passes' last pair, `HeadKeyP::odd`).
    unsafe fn keys(&self, sorted: bool) -> *mut u64 {
        let p = self.head_key();
        wide_at(self.h, p.total).keys[if sorted { p.odd as usize } else { 0 }].add(self.eb as usize)
    }
}

/// How a table's slot is claimed: here every thread's, by a relaxed compare-and-swap (the phases' barriers order the
/// claims before their reads).
pub(super) trait Cells {
    /// `v` put in an empty slot (`NONE`), else the value there.
    unsafe fn claim(slot: *mut u32, v: u32) -> Result<(), u32>;
    /// The slot's value lowered to `v` at most.
    unsafe fn lower(slot: *mut u32, v: u32);
}

/// Every thread's slots, claimed by atomics.
pub(super) struct Shared;

impl Cells for Shared {
    #[inline(always)]
    unsafe fn claim(slot: *mut u32, v: u32) -> Result<(), u32> {
        at(slot).compare_exchange(NONE, v, Ordering::Relaxed, Ordering::Relaxed).map(|_| ())
    }
    #[inline(always)]
    unsafe fn lower(slot: *mut u32, v: u32) {
        at(slot).fetch_min(v, Ordering::Relaxed);
    }
}

/// How a round's candidates are cut into parts, and how a part's table cells are written.
pub(super) trait Split {
    type Cells: Cells;
}

/// One part, every thread's: its cells shared.
pub(super) struct Whole;

impl Split for Whole {
    type Cells = Shared;
}

/// What a candidate is compared as, at a position of its `Within`'s order.
pub(super) trait Codec {
    /// Positions `x..x + n`'s keys, as its `Held` reads them.
    type Keys;
    unsafe fn keys(cx: &Cx, x: u32, n: u32) -> Self::Keys;
    /// The kept candidates at positions `x..x + len`, written as rows `a..a + len` out.
    unsafe fn emit(cx: &Cx, x: u32, a: u32, len: u32);
}

/// A row's columns, compared column by column: its positions are its rows in.
pub(super) struct Cols;

impl Codec for Cols {
    type Keys = Rows<N>;
    #[inline(always)]
    unsafe fn keys(cx: &Cx, x: u32, n: u32) -> Rows<N> {
        Rows::of(cx.d, cx.t, x, n)
    }
    unsafe fn emit(cx: &Cx, x: u32, a: u32, len: u32) {
        let d = cx.d;
        for c in 0..d.ncols.min(16) {
            copy_col(colp(cx.t, d.cols[c as usize], d.cap, x), colp_mut(cx.o, c, d.ocap, a), len, false);
        }
    }
}

/// A row packed into one 64-bit key by its columns' bounds (`HeadKeyP`, `head_key`): its positions are its sorted
/// keys'.
pub(super) struct Packed;

impl Codec for Packed {
    type Keys = Simd<u64, N>;
    #[inline(always)]
    unsafe fn keys(cx: &Cx, x: u32, n: u32) -> Simd<u64, N> {
        let mut k = [0u64; N];
        core::ptr::copy_nonoverlapping(cx.keys(true).add(x as usize), k.as_mut_ptr(), n as usize);
        Simd::from_array(k)
    }
    unsafe fn emit(cx: &Cx, x: u32, a: u32, len: u32) {
        let (k, p) = (cx.keys(true), cx.head_key());
        for i in 0..len {
            head_row(*k.add((x + i) as usize), p, cx.o, cx.d.ocap, a + i);
        }
    }
}

/// Duplicates within the batch: which positions are their key's first.
pub(super) trait Within<C: Codec> {
    /// Its scratch cleared (`PK_DEDUP_CLEAR`): threads `t0..t1` clear places `4 t0..4 t1`, within those its rows use
    /// (`dedup_mask`).
    unsafe fn clear(cx: &Cx, t0: u32, t1: u32) {
        let end = dedup_mask(cx.totals, cx.d) as u64 + 1;
        let (a, z) = ((4 * t0 as u64).min(end) as u32, (4 * t1 as u64).min(end) as u32);
        fill_u32(cx.h, a, z, NONE)
    }
    /// Rows `x0..x1` made ready to tell their firsts (`PK_DEDUP_CLAIM`, `PK_DEDUP_KEY`).
    unsafe fn prepare<S: Split>(cx: &Cx, x0: u32, x1: u32);
    /// Positions `x..x + n`: the lanes that are their key's first.
    unsafe fn firsts(cx: &Cx, x: u32, n: u32) -> Lanes;
}

/// A table of places each row claims from its hash; an equal row there keeps the least (`dedup_claim_lanes`).
pub(super) struct Claim;

impl Within<Cols> for Claim {
    unsafe fn prepare<S: Split>(cx: &Cx, x0: u32, x1: u32) {
        let n = cx.n();
        dedup_lanes::dedup_claim_lanes::<S::Cells, N>(cx.t, cx.h, cx.d, dedup_mask(cx.totals, cx.d), x0.min(n), x1.min(n))
    }
    /// A row whose place (its claim's, past the places) holds it.
    #[inline(always)]
    unsafe fn firsts(cx: &Cx, x: u32, n: u32) -> Lanes {
        let me = Simd::<u32, N>::splat(x) + iota();
        let mut a = [NONE; N];
        core::ptr::copy_nonoverlapping(cx.h.add((cx.d.places + x) as usize), a.as_mut_ptr(), n as usize);
        let at = Simd::from_array(a);
        let on = at.simd_ne(Simd::splat(NONE));
        // A lane with no place reads place 0, and is not kept.
        let y = ln::gather32_ix(cx.h.cast::<u8>(), on.select(at, Simd::splat(0)), 2);
        on & y.simd_eq(me)
    }
}

/// The rows' packed keys, sorted by the program's radix passes: a key is its run's first where it is not the one
/// before it.
pub(super) struct Sort;

impl Within<Packed> for Sort {
    unsafe fn prepare<S: Split>(cx: &Cx, x0: u32, x1: u32) {
        let (k, p) = (cx.keys(false), cx.head_key());
        for x in x0..x1.min(cx.n()) {
            *k.add(x as usize) = head_key(cx.t, cx.d, p, x);
        }
    }
    #[inline(always)]
    unsafe fn firsts(cx: &Cx, x: u32, n: u32) -> Lanes {
        let k = cx.keys(true);
        let (mut now, mut before) = ([0u64; N], [0u64; N]);
        core::ptr::copy_nonoverlapping(k.add(x as usize), now.as_mut_ptr(), n as usize);
        if x > 0 {
            core::ptr::copy_nonoverlapping(k.add(x as usize - 1), before.as_mut_ptr(), n as usize);
        }
        let mut first = Simd::from_array(now).simd_ne(Simd::from_array(before)).cast::<i32>();
        if x == 0 {
            first.set(0, true);
        }
        first
    }
}

/// The rows the head relation holds, as membership.
pub(super) trait Held<C: Codec> {
    /// Whether it is read at all: none reads no keys.
    const ANY: bool = true;
    /// The lanes of `on` whose row it holds.
    unsafe fn held(cx: &Cx, k: &C::Keys, on: Lanes) -> Lanes;
    /// The kept candidates at positions `x..x + len`, rows `a..a + len` out, placed in it where it is placed as the
    /// dedup writes them.
    unsafe fn place(cx: &Cx, x: u32, a: u32, len: u32);
}

/// No relation's rows: every first is kept.
pub(super) struct NoHeld;

impl<C: Codec> Held<C> for NoHeld {
    const ANY: bool = false;
    unsafe fn held(_: &Cx, _: &C::Keys, _: Lanes) -> Lanes {
        Mask::splat(false)
    }
    unsafe fn place(_: &Cx, _: u32, _: u32, _: u32) {}
}

/// The relation's map (`Dedup::seen`): each row's place from its hash, its rows read to compare. Seen 1: the kept rows
/// placed as written; 2: after its head's gate (code 7 of `lat_rehash_one`).
pub(super) struct Map;

impl Held<Cols> for Map {
    #[inline(always)]
    unsafe fn held(cx: &Cx, k: &Rows<N>, on: Lanes) -> Lanes {
        k.held(cx.d, cx.rel, cx.vc, on)
    }
    unsafe fn place(cx: &Cx, x: u32, a: u32, len: u32) {
        if cx.d.seen == 1 {
            let had = rows_len(cx.rel, cx.d.r_rows_at);
            dedup_lanes::dedup_place_lanes::<N>(cx.t, cx.vc, cx.d, x, len, had + a);
        }
    }
}

/// The relation's held bitmap (t58 increment A): a key's bit at its index (its key's low bits).
pub(super) struct Bits;

impl Held<Packed> for Bits {
    #[inline(always)]
    unsafe fn held(cx: &Cx, k: &Simd<u64, N>, on: Lanes) -> Lanes {
        let Some((bits, mask)) = held_bits(cx.d, cx.vc) else { return Mask::splat(false) };
        let x = *k & Simd::splat(mask);
        let w = ln::gather32_ix(bits.cast::<u8>(), on.select((x >> Simd::splat(5)).cast::<u32>(), Simd::splat(0)), 2);
        on & ((w >> (x & Simd::splat(31)).cast::<u32>()) & Simd::splat(1)).simd_ne(Simd::splat(0))
    }
    unsafe fn place(cx: &Cx, x: u32, _: u32, len: u32) {
        let Some((bits, mask)) = held_bits(cx.d, cx.vc) else { return };
        let k = cx.keys(true);
        for i in 0..len {
            let b = *k.add((x + i) as usize) & mask;
            at(bits.add((b >> 5) as usize)).fetch_or(1 << (b & 31), Ordering::Relaxed);
        }
    }
}

/// Positions `x0..x1` (all below its cap's end): each kept (1) where it is its key's first and its relation holds no
/// equal row.
unsafe fn mark<C: Codec, W: Within<C>, H: Held<C>>(cx: &Cx, x0: u32, x1: u32) {
    let x1 = x1.min(cx.d.cap.saturating_add(1));
    let n = cx.n();
    fill_u32(cx.c, x0.max(n), x1, 0);
    let (mut x, end) = (x0.min(n), x1.min(n));
    while x < end {
        let m = (end - x).min(N as u32);
        let mut keep = W::firsts(cx, x, m) & first_lanes(m);
        if H::ANY && keep.any() {
            keep &= !H::held(cx, &C::keys(cx, x, m), keep);
        }
        let c: [u32; N] = keep.select(Simd::splat(1), Simd::splat(0)).to_array();
        core::ptr::copy_nonoverlapping(c.as_ptr(), cx.c.add(x as usize), m as usize);
        x += m;
    }
}

/// Positions `x0..x1`' kept candidates written in their order, and placed in their relation's rows where it places
/// them as written.
unsafe fn scatter<C: Codec, H: Held<C>>(cx: &Cx, x0: u32, x1: u32) {
    let o0 = *cx.c;
    let n = cx.n();
    if x0 == 0 && x1 > 0 {
        *cx.totals.add(cx.d.out_slot as usize) = (*cx.c.add(n as usize)).wrapping_sub(o0);
    }
    kept_runs(cx.c, o0, x0, x1.min(n), |x, a, len| {
        let len = below(a, len, cx.d.ocap);
        C::emit(cx, x, a, len);
        H::place(cx, x, a, len);
    });
}

/// The lanes `0..n`.
#[inline(always)]
fn first_lanes(n: u32) -> Lanes {
    Mask::from_bitmask(if n as usize >= N { u64::MAX } else { (1u64 << n) - 1 })
}

#[inline(always)]
fn iota() -> Simd<u32, N> {
    let mut v = [0u32; N];
    for (i, v) in v.iter_mut().enumerate() {
        *v = i as u32;
    }
    Simd::from_array(v)
}

/// A dedup's phases: one interface, whatever its parts.
pub(super) trait SetDedup {
    unsafe fn phase(kind: u32, cx: &Cx, t0: u32, t1: u32);
}

/// A dedup of codec `C`, split `S`, duplicates within `W` and held rows `H`.
pub(super) struct Dedup<C, S, W, H>(PhantomData<(C, S, W, H)>);

impl<C: Codec, S: Split, W: Within<C>, H: Held<C>> SetDedup for Dedup<C, S, W, H> {
    #[inline(always)]
    unsafe fn phase(kind: u32, cx: &Cx, t0: u32, t1: u32) {
        match kind {
            PK_DEDUP_CLEAR => W::clear(cx, t0, t1),
            PK_DEDUP_CLAIM | PK_DEDUP_KEY => W::prepare::<S>(cx, t0, t1),
            PK_DEDUP_MARK => mark::<C, W, H>(cx, t0, t1),
            PK_DEDUP_SCATTER => scatter::<C, H>(cx, t0, t1),
            _ => unreachable!("a dedup's phase"),
        }
    }
}

/// Phase `kind` of the dedup `cx` describes, for items `t0..t1`: its combination chosen by its words (the table in
/// this module's comment), once a range.
pub(super) unsafe fn phase(kind: u32, cx: &Cx, t0: u32, t1: u32) {
    match (cx.d.sorted != 0, cx.d.seen != 0) {
        (false, false) => Dedup::<Cols, Whole, Claim, NoHeld>::phase(kind, cx, t0, t1),
        (false, true) => Dedup::<Cols, Whole, Claim, Map>::phase(kind, cx, t0, t1),
        (true, false) => Dedup::<Packed, Whole, Sort, NoHeld>::phase(kind, cx, t0, t1),
        (true, true) => Dedup::<Packed, Whole, Sort, Bits>::phase(kind, cx, t0, t1),
    }
}
