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
//! | 2 | 0      | `Dedup<Cols, ByHash, Table, NoHeld>` (the CPU's) |
//! | 2 | 1 or 2 | `Dedup<Cols, ByHash, Table, Map>` (the CPU's)    |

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
    /// Where its claim kept its rows' hashes (`dedup_lanes::row_hash`): their low halves, then their high, by row.
    unsafe fn hashes(cx: &Cx) -> (*mut u32, *mut u32);
}

/// One part, every thread's: its cells shared.
pub(super) struct Whole;

impl Split for Whole {
    type Cells = Shared;
    /// Past its places and its rows' places (`h_place`'s 4 arrays).
    #[inline(always)]
    unsafe fn hashes(cx: &Cx) -> (*mut u32, *mut u32) {
        let p = cx.d.places as usize;
        (cx.h.add(2 * p), cx.h.add(3 * p))
    }
}

/// One thread's slots: plain loads and stores.
pub(super) struct Owned;

impl Cells for Owned {
    #[inline(always)]
    unsafe fn claim(slot: *mut u32, v: u32) -> Result<(), u32> {
        match *slot {
            NONE => {
                *slot = v;
                Ok(())
            }
            seen => Err(seen),
        }
    }
    #[inline(always)]
    unsafe fn lower(slot: *mut u32, v: u32) {
        *slot = (*slot).min(v);
    }
}

/// Parts by the hash's top bits (`Dedup::sorted` 2, the CPU's), each one thread's: its rows' list and its own table,
/// sized to its rows, so its claims are plain stores and its table lies in its core's cache.
pub(super) struct ByHash;

impl Split for ByHash {
    type Cells = Owned;
    #[inline(always)]
    unsafe fn hashes(cx: &Cx) -> (*mut u32, *mut u32) {
        let sp = SplitAt::of(cx);
        (sp.lo, sp.hi)
    }
}

/// A part's rows at most, as its parts are chosen (`ByHash`): about a core's L2 of its table's slots.
const PART_ROWS: u32 = 8192;
/// The most parts (`metal_join`'s `PARTS_MAX`).
pub(super) const PARTS_MAX: u32 = 256;
/// A split dedup's mark's threads a part: part `p` thread `p PART_THREADS`'s, so each part is an item of its own (the
/// program's groups, `GROUP`).
const PART_THREADS: u32 = 256;

/// A split's layout in its scratch (`Cx::h`), for its `n` rows: its parts (a power of two), its parts' counts and
/// cursors, its rows' hashes (their low halves, then their high), its parts' lists, each listed row's slot in its
/// part's table, then its parts' tables (two words a slot: its row, its fingerprint; part `p`'s at slot
/// `4 before(p) + 16 p`, `before` the rows of the parts before it). 12 words a row and 34 a part: a split's scratch is
/// 9 words a place (`h_place`'s `arrays`), its places twice its rows and 16 at least.
struct SplitAt {
    parts: u32,
    bits: u32,
    counts: *mut u32,
    cursors: *mut u32,
    lo: *mut u32,
    hi: *mut u32,
    list: *mut u32,
    slots: *mut u32,
    tables: *mut u32,
}

impl SplitAt {
    unsafe fn of(cx: &Cx) -> SplitAt {
        let n = cx.n();
        let parts = (n / PART_ROWS).clamp(1, PARTS_MAX).next_power_of_two().min(PARTS_MAX);
        let h = cx.h;
        let (p, n) = (parts as usize, n as usize);
        SplitAt { parts, bits: parts.trailing_zeros(), counts: h, cursors: h.add(p), lo: h.add(2 * p), hi: h.add(2 * p + n), list: h.add(2 * p + 2 * n), slots: h.add(2 * p + 3 * n), tables: h.add(2 * p + 4 * n) }
    }
    /// A row's part, from its hash's low half: its top bits.
    #[inline(always)]
    fn part(&self, lo: u32) -> u32 {
        if self.bits == 0 { 0 } else { lo >> (32 - self.bits) }
    }
    /// Each part's first in the list.
    unsafe fn before(&self) -> [u32; PARTS_MAX as usize] {
        let mut b = [0u32; PARTS_MAX as usize];
        let mut sum = 0;
        for p in 0..self.parts as usize {
            b[p] = sum;
            sum += *self.counts.add(p);
        }
        b
    }
}

/// Rows `x0..x1`' parts counted, each part's once a range (its counts' atomics a part a range).
unsafe fn hist(at: &SplitAt, x0: u32, x1: u32) -> [u32; PARTS_MAX as usize] {
    let mut h = [0u32; PARTS_MAX as usize];
    for x in x0..x1 {
        h[at.part(*at.lo.add(x as usize)) as usize] += 1;
    }
    h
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
    /// Its rows' columns, and their hashes as their claim kept them (`Whole`'s: a split's mark reads its own).
    #[inline(always)]
    unsafe fn keys(cx: &Cx, x: u32, n: u32) -> Rows<N> {
        let (lo, hi) = Whole::hashes(cx);
        Rows::kept(cx.d, cx.t, x, n, lo, hi)
    }
    unsafe fn emit(cx: &Cx, x: u32, a: u32, len: u32) {
        let d = cx.d;
        for c in 0..d.ncols.min(16) {
            copy_col(colp(cx.t, d.cols[c as usize], d.cap, x), colp_mut(cx.o, c, d.ocap, a), len, None);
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
        let (lo, hi) = S::hashes(cx);
        dedup_lanes::dedup_claim_lanes::<S::Cells, N>(cx.t, cx.h, cx.d, dedup_mask(cx.totals, cx.d), lo, hi, x0.min(n), x1.min(n))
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
        // Each lane's key before it: the first position's has none (its lane is a first), and every other lane's is
        // the one before, at the first block too (lanes 1.. of position 0's block read positions 0..).
        if x > 0 {
            core::ptr::copy_nonoverlapping(k.add(x as usize - 1), before.as_mut_ptr(), n as usize);
        } else if n > 1 {
            core::ptr::copy_nonoverlapping(k, before.as_mut_ptr().add(1), n as usize - 1);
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
    /// dedup writes them (from their hashes as split `S` kept them).
    unsafe fn place<S: Split>(cx: &Cx, x: u32, a: u32, len: u32);
}

/// No relation's rows: every first is kept.
pub(super) struct NoHeld;

impl<C: Codec> Held<C> for NoHeld {
    const ANY: bool = false;
    unsafe fn held(_: &Cx, _: &C::Keys, _: Lanes) -> Lanes {
        Mask::splat(false)
    }
    unsafe fn place<S: Split>(_: &Cx, _: u32, _: u32, _: u32) {}
}

/// The relation's map (`Dedup::seen`): each row's place from its hash, its rows read to compare. Seen 1: the kept rows
/// placed as written; 2: after its head's gate (code 7, `place_range`), from their hashes, which the dedup writes in
/// its rows out's column past its columns (`Dedup::ncols`: a derived fact, written once where it is made).
pub(super) struct Map;

impl Map {
    /// Row `id` placed in map `m` (`mask` its places less one) from place `a` on, a place of its own: its row in the
    /// place's first word, its hash's halves (`dedup_lanes::row_hash`) in its second (the high, its fingerprint) and
    /// third (the low, its place's: a growth places it again from there, no row read, code 8). They are written after
    /// the claim, in the same phase; the map's readers read them in a later one.
    #[inline(always)]
    pub(super) unsafe fn put(m: *mut u32, mask: u32, mut a: u32, id: u32, hi: u32, lo: u32) {
        for _ in 0..=mask {
            if Shared::claim(m.add(3 * a as usize), id).is_ok() {
                at(m.add(3 * a as usize + 1)).store(hi, Ordering::Relaxed);
                at(m.add(3 * a as usize + 2)).store(lo, Ordering::Relaxed);
                return;
            }
            a = (a + 1) & mask;
        }
    }
}

impl Held<Cols> for Map {
    #[inline(always)]
    unsafe fn held(cx: &Cx, k: &Rows<N>, on: Lanes) -> Lanes {
        k.held(cx.d, cx.rel, cx.vc, on)
    }
    unsafe fn place<S: Split>(cx: &Cx, x: u32, a: u32, len: u32) {
        let (lo, hi) = S::hashes(cx);
        match cx.d.seen {
            1 => {
                let had = rows_len(cx.rel, cx.d.r_rows_at);
                dedup_lanes::dedup_place_kept(lo, hi, cx.vc, cx.d, x, len, had + a);
            }
            2 => {
                let col = colp_mut(cx.o, cx.d.ncols, cx.d.ocap, a);
                for i in 0..len as usize {
                    let x = x as usize + i;
                    *col.add(i) = (u64::from(*lo.add(x)) | u64::from(*hi.add(x)) << 32) as i64;
                }
            }
            _ => {}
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
    unsafe fn place<S: Split>(cx: &Cx, x: u32, _: u32, len: u32) {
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
    // Its counts are its rows' and one (`level_sizes`): none past them written.
    fill_u32(cx.c, x0.max(n), x1.min(n + 1), 0);
    let (mut x, end) = (x0.min(n), x1.min(n));
    let prof = crate::stage_prof::on();
    let (mut firsts, mut held) = (0u64, 0u64);
    while x < end {
        let m = (end - x).min(N as u32);
        let mut keep = W::firsts(cx, x, m) & first_lanes(m);
        if H::ANY && keep.any() {
            let h = H::held(cx, &C::keys(cx, x, m), keep);
            if prof {
                held += u64::from(h.to_bitmask().count_ones());
            }
            keep &= !h;
        }
        if prof {
            firsts += u64::from(keep.to_bitmask().count_ones());
        }
        let c: [u32; N] = keep.select(Simd::splat(1), Simd::splat(0)).to_array();
        core::ptr::copy_nonoverlapping(c.as_ptr(), cx.c.add(x as usize), m as usize);
        x += m;
    }
    // Its candidates that were their key's first, and of those the ones its relation held (`stage_prof`: kinds past
    // the program's, no time).
    if prof {
        let now = crate::stage_prof::counts();
        let read = cx.d.seen.min(3) | cx.d.sorted.min(1) << 2 | cx.d.ncols.min(15) << 4;
        crate::stage_prof::add(PROF_FIRSTS, read, now, firsts + held);
        crate::stage_prof::add(PROF_HELD, read, now, held);
    }
}

/// `stage_prof`'s kinds for a mark's firsts and held hits (past the program's item kinds).
pub(super) const PROF_FIRSTS: u32 = 64;
pub(super) const PROF_HELD: u32 = 65;

/// Positions `x0..x1`' kept candidates written in their order, and placed in their relation's rows where it places
/// them as written.
unsafe fn scatter<C: Codec, S: Split, H: Held<C>>(cx: &Cx, x0: u32, x1: u32) {
    let o0 = *cx.c;
    let n = cx.n();
    if x0 == 0 && x1 > 0 {
        *cx.totals.add(cx.d.out_slot as usize) = (*cx.c.add(n as usize)).wrapping_sub(o0);
    }
    kept_runs(cx.c, o0, x0, x1.min(n), |x, a, len| {
        let len = below(a, len, cx.d.ocap);
        C::emit(cx, x, a, len);
        H::place::<S>(cx, x, a, len);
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

impl<C: Codec, W: Within<C>, H: Held<C>> SetDedup for Dedup<C, Whole, W, H> {
    #[inline(always)]
    unsafe fn phase(kind: u32, cx: &Cx, t0: u32, t1: u32) {
        match kind {
            PK_DEDUP_CLEAR => W::clear(cx, t0, t1),
            PK_DEDUP_CLAIM | PK_DEDUP_KEY => W::prepare::<Whole>(cx, t0, t1),
            PK_DEDUP_MARK => mark::<C, W, H>(cx, t0, t1),
            PK_DEDUP_SCATTER => scatter::<C, Whole, H>(cx, t0, t1),
            _ => unreachable!("a dedup's phase"),
        }
    }
}

/// Duplicates within one part of a split (`ByHash`), by its one thread, in its own table (`mask` its slots less one),
/// its rows' hashes' halves kept at `lo` and `hi`.
pub(super) trait Within1<C: Codec> {
    /// Part `rows` (its list) claimed in its table, each one's slot kept (`slots`, by its place in the list).
    unsafe fn claim(cx: &Cx, rows: &[u32], table: *mut u32, mask: u32, lo: *const u32, hi: *const u32, slots: *mut u32);
    /// Whether row `x`, of slot `slot` in its part's table, is its key's first.
    unsafe fn first(x: u32, slot: u32, table: *const u32) -> bool;
}

/// A part's own table: each row claims a slot from its hash's low half, its row and fingerprint there; a row of the
/// same fingerprint and columns there keeps the least of the two (`Owned`'s plain stores).
pub(super) struct Table;

impl Table {
    /// Row `x`'s slot: the first empty from its hash's, or the one of its fingerprint and columns.
    #[inline(always)]
    unsafe fn slot(cx: &Cx, x: u32, table: *const u32, mask: u32, lo: *const u32, hi: *const u32) -> u32 {
        let (mut a, fp) = (*lo.add(x as usize) & mask, *hi.add(x as usize));
        loop {
            let at = table.add(2 * a as usize);
            let y = *at;
            if y == NONE || (*at.add(1) == fp && same_row(cx.d, cx.t, y, x)) {
                return a;
            }
            a = (a + 1) & mask;
        }
    }
}

impl Within1<Cols> for Table {
    unsafe fn claim(cx: &Cx, rows: &[u32], table: *mut u32, mask: u32, lo: *const u32, hi: *const u32, slots: *mut u32) {
        for a in 0..=mask {
            *table.add(2 * a as usize) = NONE;
        }
        for (i, &x) in rows.iter().enumerate() {
            let a = Table::slot(cx, x, table, mask, lo, hi);
            *slots.add(i) = a;
            let at = table.add(2 * a as usize);
            if Owned::claim(at, x).is_ok() {
                *at.add(1) = *hi.add(x as usize);
            } else {
                Owned::lower(at, x);
            }
        }
    }
    #[inline(always)]
    unsafe fn first(x: u32, slot: u32, table: *const u32) -> bool {
        *table.add(2 * slot as usize) == x
    }
}

impl<W: Within1<Cols>, H: Held<Cols>> SetDedup for Dedup<Cols, ByHash, W, H> {
    unsafe fn phase(kind: u32, cx: &Cx, t0: u32, t1: u32) {
        let sp = SplitAt::of(cx);
        let n = cx.n();
        match kind {
            // Its parts' counts and cursors: threads `t` clear words `4 t..4 t + 4` of them.
            PK_DEDUP_CLEAR => fill_u32(cx.h, (4 * t0).min(2 * sp.parts), (4 * t1).min(2 * sp.parts), 0),
            // Its rows' hashes kept, and its parts counted.
            PK_DEDUP_CLAIM => {
                let (mut x, end) = (t0.min(n), t1.min(n));
                let x0 = x;
                while x < end {
                    let m = (end - x).min(N as u32);
                    let rows = Rows::<N>::of(cx.d, cx.t, x, m);
                    let (lo, hi) = (rows.lo().to_array(), rows.fp().to_array());
                    core::ptr::copy_nonoverlapping(lo.as_ptr(), sp.lo.add(x as usize), m as usize);
                    core::ptr::copy_nonoverlapping(hi.as_ptr(), sp.hi.add(x as usize), m as usize);
                    x += m;
                }
                let h = hist(&sp, x0, end);
                for p in 0..sp.parts as usize {
                    if h[p] > 0 {
                        super::at(sp.counts.add(p)).fetch_add(h[p], Ordering::Relaxed);
                    }
                }
            }
            // Its rows into their parts' lists: a range's place in each part taken at once.
            PK_DEDUP_PART => {
                let (x0, end) = (t0.min(n), t1.min(n));
                if x0 >= end {
                    return;
                }
                let (h, before) = (hist(&sp, x0, end), sp.before());
                let mut next = [0u32; PARTS_MAX as usize];
                for p in 0..sp.parts as usize {
                    if h[p] > 0 {
                        next[p] = before[p] + super::at(sp.cursors.add(p)).fetch_add(h[p], Ordering::Relaxed);
                    }
                }
                for x in x0..end {
                    let p = sp.part(*sp.lo.add(x as usize)) as usize;
                    *sp.list.add(next[p] as usize) = x;
                    next[p] += 1;
                }
            }
            // Thread `p PART_THREADS` part `p`'s: its rows' firsts in its own table, those the relation holds not kept.
            // Part 0's also the counts past its rows to its group's end, 0, as an unsplit mark's threads past its rows
            // (its scan reads its counts to its rows' and one).
            PK_DEDUP_MARK => {
                let before = sp.before();
                for p in t0.div_ceil(PART_THREADS)..t1.div_ceil(PART_THREADS).min(PARTS_MAX) {
                    if p == 0 {
                        let end = (n / PART_THREADS + 1).saturating_mul(PART_THREADS).min(cx.d.cap.saturating_add(1));
                        fill_u32(cx.c, n, end, 0);
                    }
                    if p >= sp.parts {
                        continue;
                    }
                    let c = *sp.counts.add(p as usize);
                    let rows = core::slice::from_raw_parts(sp.list.add(before[p as usize] as usize), c as usize);
                    let mask = (2 * c).next_power_of_two().max(16) - 1;
                    let table = sp.tables.add(2 * (4 * before[p as usize] + 16 * p) as usize);
                    let slots = sp.slots.add(before[p as usize] as usize);
                    W::claim(cx, rows, table, mask, sp.lo, sp.hi, slots);
                    mark_part::<W, H>(cx, &sp, rows, table, slots);
                }
            }
            PK_DEDUP_SCATTER => scatter::<Cols, ByHash, H>(cx, t0, t1),
            _ => unreachable!("a split dedup's phase"),
        }
    }
}

/// A part's firsts the relation holds not kept: `N` firsts at once, their rows gathered and their kept hashes read.
unsafe fn mark_part<W: Within1<Cols>, H: Held<Cols>>(cx: &Cx, sp: &SplitAt, rows: &[u32], table: *const u32, slots: *const u32) {
    let prof = crate::stage_prof::on();
    let (mut firsts, mut held) = (0u64, 0u64);
    let mut i = 0;
    while i < rows.len() {
        // The next `N` firsts.
        let (mut xs, mut m) = ([0u32; N], 0);
        while i < rows.len() && m < N {
            let x = rows[i];
            if W::first(x, *slots.add(i), table) {
                xs[m] = x;
                m += 1;
            } else {
                *cx.c.add(x as usize) = 0;
            }
            i += 1;
        }
        if m == 0 {
            break;
        }
        for k in m..N {
            xs[k] = xs[0];
        }
        let on = first_lanes(m as u32);
        let mut keep = on;
        if H::ANY {
            let x = Simd::from_array(xs);
            let lo = ln::gather32_ix(sp.lo.cast::<u8>(), x, 2);
            let hi = ln::gather32_ix(sp.hi.cast::<u8>(), x, 2);
            let h = H::held(cx, &Rows::<N>::gathered(cx.d, cx.t, x, lo, hi), on);
            if prof {
                held += u64::from(h.to_bitmask().count_ones());
            }
            keep &= !h;
        }
        if prof {
            firsts += u64::from(keep.to_bitmask().count_ones());
        }
        for (k, &x) in xs.iter().enumerate().take(m) {
            *cx.c.add(x as usize) = u32::from(keep.test(k));
        }
    }
    if prof && !rows.is_empty() {
        let now = crate::stage_prof::counts();
        let read = cx.d.seen.min(3) | 8 | cx.d.ncols.min(15) << 4;
        crate::stage_prof::add(PROF_FIRSTS, read, now, firsts + held);
        crate::stage_prof::add(PROF_HELD, read, now, held);
    }
}

/// Phase `kind` of the dedup `cx` describes, for items `t0..t1`: its combination chosen by its words (the table in
/// this module's comment), once a range.
pub(super) unsafe fn phase(kind: u32, cx: &Cx, t0: u32, t1: u32) {
    match (cx.d.sorted, cx.d.seen != 0) {
        (0, false) => Dedup::<Cols, Whole, Claim, NoHeld>::phase(kind, cx, t0, t1),
        (0, true) => Dedup::<Cols, Whole, Claim, Map>::phase(kind, cx, t0, t1),
        (1, false) => Dedup::<Packed, Whole, Sort, NoHeld>::phase(kind, cx, t0, t1),
        (1, true) => Dedup::<Packed, Whole, Sort, Bits>::phase(kind, cx, t0, t1),
        (_, false) => Dedup::<Cols, ByHash, Table, NoHeld>::phase(kind, cx, t0, t1),
        (_, true) => Dedup::<Cols, ByHash, Table, Map>::phase(kind, cx, t0, t1),
    }
}

/// Whether a lattice job of code `code` is a set's held rows placed (`place_range`).
pub(super) fn places(code: u32) -> bool {
    matches!(code, 4 | 6 | 7)
}

/// A set's held rows placed (`Held`'s insert, the program's `PK_LAT_REHASH` and `PK_SET_PLACE` of a set's code), rows
/// `s0..s1` of the job, `N` a step:
///
/// - code 4: rows `s` of the relation's first `n`, each in its map, its key read where the relation holds it and
///   hashed in lanes (`dedup_lanes::row_hash`);
/// - code 7: a round's new rows, past the relation's rows, as many as the word at `h0_at` of `ob` (at most `n`), in its
///   map after its head's gate, from their hashes as their dedup wrote them: column `top` of its rows out `t` (`pmask`
///   its rows' room; `Map::place`'s seen 2). No row is read and none hashed again;
/// - code 6: rows `s` of the first `n`, each its bit in the held bitmap, at its index among every row its key's
///   bounds allow (its parts less their least, end to end, in lanes).
pub(super) unsafe fn place_range(r: *const u8, t: *const i64, ob: *const u8, hb: *mut u8, p: &LatP, s0: u32, s1: u32) {
    let h = hb.add(p.h_at as usize) as *mut u32;
    if p.code == 7 {
        let first = rows_len(r, p.r_rows_at);
        let n = (*(ob.add(p.h0_at as usize) as *const u32)).min(p.n);
        let col = colp(t, p.top as u32, p.pmask, 0);
        for s in s0.min(n)..s1.min(n) {
            let k = *col.add(s as usize) as u64;
            Map::put(h, p.hmask, k as u32 & p.hmask, first + s, (k >> 32) as u32, k as u32);
        }
        return;
    }
    let n = p.n;
    let (mut s, end) = (s0.min(n), s1.min(n));
    let rd = r.wrapping_add(p.r_at as usize);
    while s < end {
        let m = (end - s).min(N as u32);
        // Lanes past the rows read the first one's: every read is of a row there is.
        let rows = first_lanes(m).select(Simd::splat(s) + iota(), Simd::splat(s));
        let row = ln::rel_at(rd, rows, r);
        if p.code == 6 {
            let k = &*((p as *const LatP).add(1) as *const HeadKeyP);
            let mut x = Simd::<u64, N>::splat(0);
            for part in &k.part[..k.nparts.min(16) as usize] {
                let w = part[1];
                if w == 0 || w >= 64 {
                    continue;
                }
                let least = Simd::splat(u64::from(part[2]) | u64::from(part[3]) << 32);
                x = x << Simd::splat(u64::from(w)) | (row.get(part[0]) - least);
            }
            for &x in x.to_array().iter().take(m as usize) {
                at(h.add((x >> 5) as usize)).fetch_or(1 << (x & 31), Ordering::Relaxed);
            }
        } else {
            let mut v = [Simd::<i64, N>::splat(0); 8];
            for (c, v) in v.iter_mut().enumerate().take(p.nkeys.min(8) as usize) {
                *v = row.get(c as u32).cast::<i64>();
            }
            let (lo, hi) = dedup_lanes::row_hash(&v, p.nkeys.min(8));
            let (lo, hi, ids) = (lo.to_array(), hi.to_array(), rows.to_array());
            for i in 0..m as usize {
                Map::put(h, p.hmask, lo[i] & p.hmask, ids[i], hi[i], lo[i]);
            }
        }
        s += m;
    }
}

/// A set's map grown (code 8, the program's tail, `Batch::lattice_tail`): places `s0..s1` of the old map (at `h0_at`
/// of `ob`, `omask` its places less one) each placed again in the new from the hash's low half it keeps (`Map::put`):
/// no row read, none hashed again.
pub(super) unsafe fn grow_range(ob: *const u8, hb: *mut u8, p: &LatP, s0: u32, s1: u32) {
    let (old, h) = (ob.add(p.h0_at as usize) as *const u32, hb.add(p.h_at as usize) as *mut u32);
    for s in s0..s1.min(p.omask.saturating_add(1)) {
        let o = old.add(3 * s as usize);
        if *o != NONE {
            Map::put(h, p.hmask, *o.add(2) & p.hmask, *o, *o.add(1), *o.add(2));
        }
    }
}
