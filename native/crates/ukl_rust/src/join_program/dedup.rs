//! A set's dedup as a composition (decision 0747): `Dedup<C, S, W, H>`, a codec (`Codec`: what a candidate is
//! compared as), a split (`Split`: one part, its table's cells shared), duplicates within the batch (`Within`) and the
//! rows its relation holds (`Held`). Every combination runs the dedup's phases (`SetDedup::phase`) as the program
//! encodes them: clear, claim or key, mark, scatter. Its mark and scatter are written once (`mark`, `scatter`), over
//! the positions the `Within` orders its candidates in (a claim's: its rows; a sort's: its sorted keys).
//!
//! The combinations (`phase`, by the dedup's words: `sorted`'s method, its low 4 bits, and its map's codec, its bits
//! 4 on, `dedup_lanes::SET_*`):
//!
//! | method | `seen` | combination                                                  |
//! |---|---|---|
//! | 0 | 0      | `Dedup<IdFp, Whole, Claim, NoHeld>`                               |
//! | 0 | 1 or 2 | `Dedup<C, Whole, Claim, Map>`, `C` its codec: `IdFp`, `Packed32`, `Packed64` |
//! | 1 | 0      | `Dedup<Bitmap, Whole, Sort, NoHeld>`                              |
//! | 1 | 1 or 2 | `Dedup<Bitmap, Whole, Sort, Bits>`                                |
//! | 2 | 0      | `Dedup<IdFp, ByHash, Table, NoHeld>` (the CPU's)                   |
//! | 2 | 1 or 2 | `Dedup<C, ByHash, Table, Map>` (the CPU's)                        |
//! | 3, 4 | 1 or 2 | `Dedup<C, Whole, Proven, Map>`, `Dedup<C, Whole, One, Map>`         |
//! | 5 | 1 or 2 | `Dedup<Bitmap, Whole, Sort, SortedRun>`: its packed keys sorted, its map probed by them (the CPU's) |
//!
//! A held map's with `DEDUP_FILTERED` (bit 8) holds `Filtered` in its `Map`'s stead: its held filter before its map,
//! where its round's hash pass estimates few of its rows held (`filter_round`).

use super::dedup_lanes::{self, Rows, SET_HIGH, SET_IDFP, SET_P32, SET_P64};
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
    /// Its key (`HeadKeyP`): a sort's, or a packed codec's map's; null for another claim.
    pub(super) key: *const u32,
    pub(super) eb: u32,
    /// Its statistics (`ST_*`, the host's `Words::stats`).
    pub(super) st: *mut u32,
    /// A `SortedRun`'s held run (`RUN_*`): its relation's keys, sorted, as its round's start made them from its map.
    pub(super) run: *mut u32,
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
/// A part's shard of its relation's map at most (`Sharded`): its bytes, with its own table's, within a core's L2.
const SHARD_BYTES: u64 = 256 << 10;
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
    /// Its parts: a part `PART_ROWS` rows at most, and where it reads its relation's map (`seen`), its shard of the map
    /// (`dedup_lanes::set_home`: the places of its hashes' top bits) `SHARD_BYTES` at most. Its shards' parts at most
    /// one an 8 rows, so its parts' words (34 a part) stay within its scratch (`SplitAt`).
    unsafe fn of(cx: &Cx) -> SplitAt {
        let n = cx.n();
        let rows = (n / PART_ROWS).clamp(1, PARTS_MAX).next_power_of_two().min(PARTS_MAX);
        let shards = if cx.d.seen == 0 {
            0
        } else {
            let bytes = (u64::from(cx.d.hmask) + 1) * 4 * u64::from(dedup_lanes::slot_words(codec(cx.d)));
            (bytes / SHARD_BYTES).min(u64::from(n / 8)).min(u64::from(PARTS_MAX)) as u32
        };
        // Its shards' parts a power of two at most theirs.
        let parts = rows.max(if shards == 0 { 0 } else { 1 << (31 - shards.leading_zeros()) });
        let h = cx.h;
        let (p, n) = (parts as usize, n as usize);
        SplitAt { parts, bits: parts.trailing_zeros(), counts: h, cursors: h.add(p), lo: h.add(2 * p), hi: h.add(2 * p + n), list: h.add(2 * p + 2 * n), slots: h.add(2 * p + 3 * n), tables: h.add(2 * p + 4 * n) }
    }
    /// A row's part, from its hash's high half: its top bits, as its home in its relation's map (`set_home`), so a
    /// part's rows' homes are one run of the map's places.
    #[inline(always)]
    fn part(&self, hi: u32) -> u32 {
        if self.bits == 0 { 0 } else { hi >> (32 - self.bits) }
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
        h[at.part(*at.hi.add(x as usize)) as usize] += 1;
    }
    h
}

/// A dedup's statistics' words (decision 0747; the host's `Words::stats`, `ST_*` there): its round's held hits; its
/// last round's rows in, firsts, held hits and kept; its round's rows its held filter may hold, and its last round's;
/// its rounds; whether its hash pass keeps registers; its held filter's words; its batch's HyperLogLog registers
/// (`Sketch`'s format, a word each); its held filter (`bloom`'s format, two words a filter word). Its last round's
/// numbers estimate its next round's: its registers its distinct rows, and its held filter's hits, before any probe,
/// the rows its relation holds.
pub(super) const ST_HELD: usize = 0;
pub(super) const ST_LAST: usize = 1;
pub(super) const ST_MAY: usize = 5;
pub(super) const ST_LAST_MAY: usize = 6;
pub(super) const ST_ROUNDS: usize = 7;
pub(super) const ST_HASHED: usize = 8;
pub(super) const ST_HFW: usize = 9;
/// Its keys sampled, by their hash (`sampled`): 1 in `2^ST_SAMPLE` (0: every key). A key is in or out of the sample
/// wherever it is seen, so a sample's distinct keys and shared keys are its whole's over `2^ST_SAMPLE`.
pub(super) const ST_SAMPLE: usize = 10;
pub(super) const ST_REG: usize = 12;
pub(super) const ST_HF: usize = ST_REG + 256;

/// Whether a round of `n` rows keeps its hash pass's estimates: its statistics have registers, and it has rows (a
/// round of none leaves the last round's of rows).
#[inline(always)]
unsafe fn hashed(st: *const u32, n: u32) -> bool {
    n > 0 && *st.add(ST_HASHED) != 0
}

/// Whether a key of hash low half `lo` is in its statistics' sample (`ST_SAMPLE`): its top bits 0.
#[inline(always)]
pub(super) unsafe fn sampled(st: *const u32, lo: u32) -> bool {
    let s = *st.add(ST_SAMPLE);
    s == 0 || lo >> (32 - s) == 0
}

/// Its held filter (its words, their number), where it has one.
#[inline(always)]
pub(super) unsafe fn held_filter(st: *mut u32) -> Option<(*mut u32, u32)> {
    match *st.add(ST_HFW) {
        0 => None,
        hw => Some((st.add(ST_HF), hw)),
    }
}

/// A key's word and bits in a filter of `words` words (`rerail_blocks::bloom::place`): its word from its hash's high
/// half, its five bits from 6-bit fields of the low, as the two 32-bit words they lie in.
#[inline(always)]
fn filter_at(words: u32, lo: u32, hi: u32) -> (usize, [u32; 2]) {
    let m = (0..5).fold(0u64, |m, i| m | 1u64 << ((lo >> (6 * i)) & 63));
    (2 * (hi & (words - 1)) as usize, [m as u32, (m >> 32) as u32])
}

/// A key of hash `(lo, hi)` added to filter `f` of `words` words, each 32-bit half by an atomic or where a bit is not
/// set yet.
#[inline(always)]
pub(super) unsafe fn filter_add(f: *mut u32, words: u32, lo: u32, hi: u32) {
    let (w, m) = filter_at(words, lo, hi);
    for (k, b) in m.into_iter().enumerate() {
        let p = f.add(w + k);
        if b != 0 && *p & b != b {
            at(p).fetch_or(b, Ordering::Relaxed);
        }
    }
}

/// Whether filter `f` may hold the key of hash `(lo, hi)`.
#[inline(always)]
unsafe fn filter_may(f: *const u32, words: u32, lo: u32, hi: u32) -> bool {
    let (w, [a, b]) = filter_at(words, lo, hi);
    *f.add(w) & a == a && *f.add(w + 1) & b == b
}

/// A key's HyperLogLog register and rank (`Sketch::add_counted`): its hash's top byte, and its leading zeros past it.
#[inline(always)]
fn hll(lo: u32, hi: u32) -> (usize, u32) {
    let h = u64::from(lo) | u64::from(hi) << 32;
    ((hi >> 24) as usize, ((h << 8) | 0x80).leading_zeros() + 1)
}

/// Its statistics' registers emptied (`PK_DEDUP_CLEAR`, threads `t0..t1`). Its clear's threads are its rows and 4 (its
/// count's, `Batch::flush`'s `clears`): thread `t` its register `t`, and on by them.
unsafe fn clear_stats(cx: &Cx, t0: u32, t1: u32) {
    let n = cx.n();
    if !hashed(cx.st, n) {
        return;
    }
    let step = n + 4;
    for t in t0..t1.min(step) {
        let mut r = t;
        while r < 256 {
            *cx.st.add(ST_REG + r as usize) = 0;
            r += step;
        }
    }
}

/// Rows `x0..x1`' hashes (as their claim kept them), those of its sample, into its batch's registers, and those its held filter may hold counted: the hash pass's estimates of its distinct rows and of
/// the rows its relation holds.
unsafe fn hash_stats(cx: &Cx, lo: *const u32, hi: *const u32, x0: u32, x1: u32) {
    if !hashed(cx.st, cx.n()) || x0 >= x1 {
        return;
    }
    let reg = cx.st.add(ST_REG);
    let hf = held_filter(cx.st);
    let mut may = 0u32;
    for x in x0 as usize..x1 as usize {
        let (l, h) = (*lo.add(x), *hi.add(x));
        if !sampled(cx.st, l) {
            continue;
        }
        // A register raised only where its rank passes it: past a round's first rows, few do.
        let (r, rho) = hll(l, h);
        if *reg.add(r) < rho {
            at(reg.add(r)).fetch_max(rho, Ordering::Relaxed);
        }
        if let Some((f, hw)) = hf {
            may += u32::from(filter_may(f, hw, l, h));
        }
    }
    if may > 0 {
        at(cx.st.add(ST_MAY)).fetch_add(may, Ordering::Relaxed);
    }
}

/// Its round's held hits counted (a range's, at once).
#[inline(always)]
unsafe fn count_held(cx: &Cx, held: u64) {
    if held > 0 {
        at(cx.st.add(ST_HELD)).fetch_add(held as u32, Ordering::Relaxed);
    }
}

/// Its round's numbers kept as its last (its scatter's first thread, its mark done): its rows in, its firsts (its kept
/// rows and its held hits), its held hits, its kept rows, its held filter's hits; its round's emptied for its next. A
/// round of no rows (a fixpoint's last) tells its next nothing: counted, its last kept.
unsafe fn end_round(cx: &Cx, n: u32, kept: u32) {
    *cx.st.add(ST_ROUNDS) += 1;
    if n == 0 {
        return;
    }
    let held = *cx.st.add(ST_HELD);
    for (i, v) in [n, kept + held, held, kept].into_iter().enumerate() {
        *cx.st.add(ST_LAST + i) = v;
    }
    *cx.st.add(ST_LAST_MAY) = *cx.st.add(ST_MAY);
    *cx.st.add(ST_HELD) = 0;
    *cx.st.add(ST_MAY) = 0;
}

/// What a candidate is compared as, at a position of its `Within`'s order.
pub(super) trait Codec {
    /// Positions `x..x + n`'s keys, as its `Held` reads them.
    type Keys;
    unsafe fn keys(cx: &Cx, x: u32, n: u32) -> Self::Keys;
    /// The kept candidates at positions `x..x + len`, written as rows `a..a + len` out.
    unsafe fn emit(cx: &Cx, x: u32, a: u32, len: u32);
}

/// A row's columns, compared column by column, kept in its relation's map by codec `SLOT` (`dedup_lanes::SET_*`): its
/// positions are its rows in. Its claim (`Claim`, `Table`) compares its rows' columns whatever its codec; its codec is
/// its row hash (its columns', or its packed key's) and its map's places (`Map`).
pub(super) struct RowKeys<const SLOT: u32>;
/// A row id and its hash's high half a place (`SET_IDFP`): a row read where the halves are equal.
pub(super) type IdFp = RowKeys<SET_IDFP>;
/// A row packed into 31 bits by its columns' bounds (`SET_P32`): its key compared whole.
pub(super) type Packed32 = RowKeys<SET_P32>;
/// A row packed into 63 bits (`SET_P64`).
pub(super) type Packed64 = RowKeys<SET_P64>;

impl<const SLOT: u32> Codec for RowKeys<SLOT> {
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
            copy_col(colp(cx.t, d.cols[c as usize], d.cap, x), colp_mut(cx.o, c, d.ocap, a), len, false);
        }
    }
}

/// A row packed into one 64-bit key by its columns' bounds (`HeadKeyP`, `head_key`), sorted, and held in a bitmap at
/// its index: its positions are its sorted keys'.
pub(super) struct Bitmap;

impl Codec for Bitmap {
    type Keys = Simd<u64, N>;
    #[inline(always)]
    unsafe fn keys(cx: &Cx, x: u32, n: u32) -> Simd<u64, N> {
        if n as usize == N {
            return ld::<u64, N>(cx.keys(true).add(x as usize));
        }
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
    /// Whether its candidates lie sorted by their keys, a first where its key differs from the one before (`Sort`):
    /// its mark is then `mark_sorted`'s.
    const SORTED: bool = false;
    /// Rows `x0..x1` made ready to tell their firsts (`PK_DEDUP_CLAIM`, `PK_DEDUP_KEY`).
    unsafe fn prepare<S: Split>(cx: &Cx, x0: u32, x1: u32);
    /// Positions `x..x + n`: the lanes that are their key's first.
    unsafe fn firsts(cx: &Cx, x: u32, n: u32) -> Lanes;
}

/// A table of places each row claims from its hash; an equal row there keeps the least (`dedup_claim_lanes`).
pub(super) struct Claim;

impl<const SLOT: u32> Within<RowKeys<SLOT>> for Claim {
    unsafe fn prepare<S: Split>(cx: &Cx, x0: u32, x1: u32) {
        let n = cx.n();
        let (lo, hi) = S::hashes(cx);
        dedup_lanes::dedup_claim_lanes::<S::Cells, N>(cx.t, cx.h, cx.d, SLOT, cx.key, dedup_mask(cx.totals, cx.d), lo, hi, x0.min(n), x1.min(n));
        hash_stats(cx, lo, hi, x0.min(n), x1.min(n));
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

/// Rows `x0..x1`'s hashes kept where split `S` keeps them (`Split::hashes`): their low halves, then their high, by row;
/// and the hash pass's estimates (`hash_stats`).
unsafe fn keep_hashes<const SLOT: u32, S: Split>(cx: &Cx, x0: u32, x1: u32) {
    let n = cx.n();
    let (lo, hi) = S::hashes(cx);
    let (mut x, end) = (x0.min(n), x1.min(n));
    let first = x;
    while x < end {
        let m = (end - x).min(N as u32);
        let rows = Rows::<N>::of(cx.d, cx.t, x, m, SLOT, cx.key);
        let (l, h) = (rows.lo().to_array(), rows.fp().to_array());
        core::ptr::copy_nonoverlapping(l.as_ptr(), lo.add(x as usize), m as usize);
        core::ptr::copy_nonoverlapping(h.as_ptr(), hi.add(x as usize), m as usize);
        x += m;
    }
    hash_stats(cx, lo, hi, first, end);
}

/// Each rule's rows distinct, and one rule into the head (`DEDUP_PROVEN`, the host's `makes_distinct_rows`): every
/// candidate its key's first. No places claimed or cleared; its hashes kept for its held probe and its placing.
pub(super) struct Proven;

impl<const SLOT: u32> Within<RowKeys<SLOT>> for Proven {
    unsafe fn clear(_: &Cx, _: u32, _: u32) {}
    unsafe fn prepare<S: Split>(cx: &Cx, x0: u32, x1: u32) {
        keep_hashes::<SLOT, S>(cx, x0, x1);
    }
    #[inline(always)]
    unsafe fn firsts(_: &Cx, _: u32, n: u32) -> Lanes {
        first_lanes(n)
    }
}

/// Every candidate the same row (`DEDUP_ONE`: a head of constants): its first alone kept. As `Proven`, no places.
pub(super) struct One;

impl<const SLOT: u32> Within<RowKeys<SLOT>> for One {
    unsafe fn clear(_: &Cx, _: u32, _: u32) {}
    unsafe fn prepare<S: Split>(cx: &Cx, x0: u32, x1: u32) {
        keep_hashes::<SLOT, S>(cx, x0, x1);
    }
    #[inline(always)]
    unsafe fn firsts(_: &Cx, x: u32, n: u32) -> Lanes {
        first_lanes(n.min(u32::from(x == 0)))
    }
}

/// The rows' packed keys, sorted by the program's radix passes: a key is its run's first where it is not the one
/// before it.
pub(super) struct Sort;

impl Within<Bitmap> for Sort {
    const SORTED: bool = true;
    unsafe fn prepare<S: Split>(cx: &Cx, x0: u32, x1: u32) {
        let (k, p) = (cx.keys(false), cx.head_key());
        let (mut x, end) = (x0, x1.min(cx.n()));
        while x + N as u32 <= end {
            head_keys::<N>(cx.t, cx.d, p, x).copy_to_slice(core::slice::from_raw_parts_mut(k.add(x as usize), N));
            x += N as u32;
        }
        for x in x..end {
            *k.add(x as usize) = head_key(cx.t, cx.d, p, x);
        }
    }
    #[inline(always)]
    unsafe fn firsts(cx: &Cx, x: u32, n: u32) -> Lanes {
        let k = cx.keys(true);
        // A whole batch past the first position: its keys and the keys before them, loaded whole.
        if n as usize == N && x > 0 {
            return ld::<u64, N>(k.add(x as usize)).simd_ne(ld::<u64, N>(k.add(x as usize - 1))).cast::<i32>();
        }
        let (mut now, mut before) = ([0u64; N], [0u64; N]);
        core::ptr::copy_nonoverlapping(k.add(x as usize), now.as_mut_ptr(), n as usize);
        // Each lane's key before it: at the batch's first position, lane 0 has none (it is a first), and lanes 1.. the
        // keys before them.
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
    /// `held`, for a mark that walks its positions in order (`mark`), `cur` its range's cursor (`u32::MAX` before
    /// its first): a sorted run's merge (`SortedRun`).
    #[inline(always)]
    unsafe fn held_in_order(cx: &Cx, k: &C::Keys, on: Lanes, _cur: &mut u32) -> Lanes {
        Self::held(cx, k, on)
    }
    /// Its round's start, once (its keys' phase's first range): a sorted run made (`SortedRun`).
    #[inline(always)]
    unsafe fn start(_cx: &Cx) {}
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

/// A held map's rows behind its held filter (decision 0747, step 6: `Filtered<Map>`): a lane its filter rules out is
/// not probed in its map, in a round its hash pass estimates few of its rows held (`filter_round`); its placing its
/// map's (which adds to its filter). Its filter holds its sample's keys (`ST_SAMPLE`): a lane past its sample is
/// probed.
pub(super) struct Filtered;

/// Whether a round of `n` rows reads its held filter before its map: its filter kept (`ST_HFW`) and its hash pass's
/// estimates (`ST_HASHED`), and its rows its filter may hold (`ST_MAY`, its sample's, scaled) under an eighth of them.
/// Its hash pass (`PK_DEDUP_CLAIM`) is done before its mark reads it.
#[inline(always)]
pub(super) unsafe fn filter_round(st: *const u32, n: u32) -> bool {
    n > 0 && *st.add(ST_HASHED) != 0 && *st.add(ST_HFW) != 0 && (u64::from(*st.add(ST_MAY)) << *st.add(ST_SAMPLE)) * 8 < u64::from(n)
}

impl<const SLOT: u32> Held<RowKeys<SLOT>> for Filtered {
    #[inline(always)]
    unsafe fn held(cx: &Cx, k: &Rows<N>, on: Lanes) -> Lanes {
        let mut on = on;
        if let Some((f, hw)) = held_filter(cx.st).filter(|_| filter_round(cx.st, cx.n())) {
            let (lo, hi) = (k.lo().to_array(), k.fp().to_array());
            for (i, (&l, &h)) in lo.iter().zip(&hi).enumerate() {
                if on.test(i) && sampled(cx.st, l) && !filter_may(f, hw, l, h) {
                    on.set(i, false);
                }
            }
        }
        <Map as Held<RowKeys<SLOT>>>::held(cx, k, on)
    }
    unsafe fn place<S: Split>(cx: &Cx, x: u32, a: u32, len: u32) {
        <Map as Held<RowKeys<SLOT>>>::place::<S>(cx, x, a, len)
    }
}

/// The relation's map (`Dedup::seen`), its places its codec's (`RowKeys`): each row's place from its hash, an IdFp's rows
/// read to compare, a packed key compared whole. Seen 1: the kept rows placed as written; 2: after its head's gate
/// (code 7, `place_range`), from their hashes (a packed codec's keys), which the dedup writes in its rows out's column
/// past its columns (`Dedup::ncols`: a derived fact, written once where it is made).
pub(super) struct Map;

impl<const SLOT: u32> Held<RowKeys<SLOT>> for Map {
    #[inline(always)]
    unsafe fn held(cx: &Cx, k: &Rows<N>, on: Lanes) -> Lanes {
        k.held(cx.d, SLOT, cx.key, cx.rel, cx.vc, on)
    }
    unsafe fn place<S: Split>(cx: &Cx, x: u32, a: u32, len: u32) {
        let (lo, hi) = S::hashes(cx);
        match cx.d.seen {
            1 => {
                let had = rows_len(cx.rel, cx.d.r_rows_at);
                dedup_lanes::dedup_place_kept(cx.t, cx.key, lo, hi, cx.vc, cx.d, SLOT, x, len, had + a);
                if let Some((f, hw)) = held_filter(cx.st) {
                    for x in x as usize..(x + len) as usize {
                        if sampled(cx.st, *lo.add(x)) {
                            filter_add(f, hw, *lo.add(x), *hi.add(x));
                        }
                    }
                }
            }
            2 => {
                let col = colp_mut(cx.o, cx.d.ncols, cx.d.ocap, a);
                if SLOT == SET_IDFP {
                    for i in 0..len as usize {
                        let x = x as usize + i;
                        *col.add(i) = (u64::from(*lo.add(x)) | u64::from(*hi.add(x)) << 32) as i64;
                    }
                } else {
                    let mut i = 0;
                    while i < len {
                        let c = (len - i).min(N as u32);
                        let k = Rows::<N>::of_cols(cx.d, cx.t, x + i, c).packed(cx.key).to_array();
                        for j in 0..c as usize {
                            *col.add(i as usize + j) = k[j] as i64;
                        }
                        i += c;
                    }
                }
            }
            _ => {}
        }
    }
}

/// The relation's held bitmap (t58 increment A): a key's bit at its index (its key's low bits).
pub(super) struct Bits;

impl Held<Bitmap> for Bits {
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

/// The relation's rows merged with a round's sorted keys (decision 0747, step 6: `SortedRun`, the CPU's, where a large
/// round meets a held set small beside it): its candidates' keys (its map's packed key, its tag above it, `Dedup::sorted`
/// 5, ranked in its level's wide sort) sorted, a first where its key differs from the one before (`Sort`), so no table
/// of places is claimed. At its round's start its map's keys are made a sorted run (`RUN_*`, its tag above each, as its
/// candidates' keys sort), and each range of its firsts is merged with it: one search for its first key, then a cursor
/// that only moves forward. A run its buffer cannot hold (its map grown past it within a submission) is not made, and
/// its firsts are probed in its map by their packed keys. Its kept rows are placed in its map from their keys, its held
/// filter added to as a map's placing adds (`Map::place`): the map holds every row of its head, whichever rule's.
pub(super) struct SortedRun;

/// A sorted run's words (`Cx::run`): its keys' number (`RUN_NONE` where it was not made), then its keys (`u64`) from
/// word `RUN_KEYS`, as many as its buffer's capacity (`HeadKeyP::pad[0]`, its host's).
const RUN_LEN: usize = 0;
const RUN_KEYS: usize = 2;
const RUN_NONE: u32 = u32::MAX;

impl SortedRun {
    /// A sorted key's packed key, its map's: its parts' bits, its tag and rank above them cut.
    #[inline(always)]
    fn index_mask(p: &HeadKeyP) -> u64 {
        let bits: u32 = Self::index_bits(p);
        if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 }
    }
    #[inline(always)]
    fn index_bits(p: &HeadKeyP) -> u32 {
        p.part[..p.nparts.min(16) as usize].iter().map(|q| q[1]).sum()
    }
    /// A sorted key without its rank: its tag and packed key, the order of its run.
    #[inline(always)]
    fn unranked(p: &HeadKeyP) -> u64 {
        if p.rank_shift >= 64 { u64::MAX } else { (1u64 << p.rank_shift) - 1 }
    }
    /// A map's packed key `k`'s run key (`head_key` less its rank): its first part's column's tag above it, where its
    /// key is tagged.
    #[inline(always)]
    fn run_key(p: &HeadKeyP, k: u64) -> u64 {
        if p.tagged == 0 {
            return k;
        }
        let bits = Self::index_bits(p);
        let first = p.part[0];
        let w = first[1];
        let below = bits - w;
        let v = if w == 0 { 0 } else if w >= 64 { k } else { (k >> below) & ((1u64 << w) - 1) };
        let col = v.wrapping_add(u64::from(first[2]) | u64::from(first[3]) << 32);
        let tag = col.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 48;
        tag << bits | k
    }
    /// Its run, where its round's start made it: its keys.
    #[inline(always)]
    unsafe fn run<'a>(cx: &Cx<'a>) -> Option<&'a [u64]> {
        let len = *cx.run.add(RUN_LEN);
        (len != RUN_NONE).then(|| core::slice::from_raw_parts(cx.run.add(RUN_KEYS) as *const u64, len as usize))
    }
    /// Its first lanes `on` probed in its map by their packed keys (a run not made).
    #[inline(always)]
    unsafe fn probe(cx: &Cx, k: &Simd<u64, N>, on: Lanes) -> Lanes {
        let key = *k & Simd::splat(Self::index_mask(cx.head_key()));
        let (_, fp) = ln::bloom_hash(key);
        dedup_lanes::held_packed(cx.d, codec(cx.d), cx.vc, key, fp, on)
    }
}

impl Held<Bitmap> for SortedRun {
    #[inline(always)]
    unsafe fn held(cx: &Cx, k: &Simd<u64, N>, on: Lanes) -> Lanes {
        Self::probe(cx, k, on)
    }
    /// Its lanes' keys rise (a range of its sorted keys, one rank) to its last lane `on`: each run key from the cursor
    /// up to that last key compared with every lane at once, the cursor left at the first run key not below it (the
    /// next batch's keys are not below it). The cursor's first place is sought (`u32::MAX`, its range's first batch).
    #[inline(always)]
    unsafe fn held_in_order(cx: &Cx, k: &Simd<u64, N>, on: Lanes, cur: &mut u32) -> Lanes {
        let Some(run) = Self::run(cx) else { return Self::probe(cx, k, on) };
        let bits = on.to_bitmask();
        if bits == 0 {
            return on;
        }
        let u = *k & Simd::splat(Self::unranked(cx.head_key()));
        let (lo, hi) = (u[bits.trailing_zeros() as usize], u[63 - bits.leading_zeros() as usize]);
        let mut c = if *cur == u32::MAX { run.partition_point(|&r| r < lo) } else { *cur as usize };
        let mut held = Mask::splat(false);
        while let Some(&r) = run.get(c) {
            held |= u.simd_eq(Simd::splat(r));
            if r >= hi {
                break;
            }
            c += 1;
        }
        *cur = c as u32;
        held.cast::<i32>() & on
    }
    /// Its map's keys, each with its tag (`run_key`), sorted: its round's run. Not made where its buffer cannot hold
    /// them (`RUN_NONE`).
    unsafe fn start(cx: &Cx) {
        let (p, codec) = (cx.head_key(), codec(cx.d));
        let (cap, places) = (p.pad[0] as usize, cx.d.hmask as usize + 1);
        let m = cx.vc.add(cx.d.h_at as usize) as *const u32;
        let keys = cx.run.add(RUN_KEYS) as *mut u64;
        let mut len = 0usize;
        for i in 0..places {
            let k = if codec == SET_P32 {
                let w = *m.add(i);
                if w & SET_HIGH == 0 {
                    continue;
                }
                u64::from(w & !SET_HIGH)
            } else {
                let b = *m.add(2 * i + 1);
                if b & SET_HIGH == 0 {
                    continue;
                }
                u64::from(b & !SET_HIGH) << 32 | u64::from(*m.add(2 * i))
            };
            if len == cap {
                *cx.run.add(RUN_LEN) = RUN_NONE;
                return;
            }
            *keys.add(len) = Self::run_key(p, k);
            len += 1;
        }
        core::slice::from_raw_parts_mut(keys, len).sort_unstable();
        *cx.run.add(RUN_LEN) = len as u32;
    }
    unsafe fn place<S: Split>(cx: &Cx, x: u32, a: u32, len: u32) {
        let (ks, mask, codec) = (cx.keys(true), Self::index_mask(cx.head_key()), codec(cx.d));
        match cx.d.seen {
            1 => {
                let (m, hf) = (cx.vc.add(cx.d.h_at as usize) as *mut u32, held_filter(cx.st));
                for i in 0..len {
                    let k = *ks.add((x + i) as usize) & mask;
                    let h = super::bloom_hash(core::ptr::null(), 0, k);
                    let (lo, hi) = (h as u32, (h >> 32) as u32);
                    dedup_lanes::set_place_row(m, codec, cx.d.hmask, a + i, k, lo, hi);
                    if let Some((f, hw)) = hf.filter(|_| sampled(cx.st, lo)) {
                        filter_add(f, hw, lo, hi);
                    }
                }
            }
            // Its packed keys past its columns, which its head's gate places (code 7, `place_range`).
            2 => {
                let col = colp_mut(cx.o, cx.d.ncols, cx.d.ocap, a);
                for i in 0..len as usize {
                    *col.add(i) = (*ks.add(x as usize + i) & mask) as i64;
                }
            }
            _ => {}
        }
    }
}

/// Positions `x0..x1` (all below its cap's end): each kept (1) where it is its key's first and its relation holds no
/// equal row.
unsafe fn mark<C: Codec, W: Within<C>, H: Held<C>>(cx: &Cx, x0: u32, x1: u32) {
    if W::SORTED {
        return mark_sorted::<C, H>(cx, x0, x1);
    }
    let x1 = x1.min(cx.d.cap.saturating_add(1));
    let n = cx.n();
    fill_u32(cx.c, x0.max(n), x1, 0);
    let (mut x, end) = (x0.min(n), x1.min(n));
    let prof = crate::stage_prof::on();
    let (mut firsts, mut held, mut cur) = (0u64, 0u64, u32::MAX);
    while x < end {
        let m = (end - x).min(N as u32);
        let mut keep = W::firsts(cx, x, m) & first_lanes(m);
        if H::ANY && keep.any() {
            let h = H::held_in_order(cx, &C::keys(cx, x, m), keep, &mut cur);
            held += u64::from(h.to_bitmask().count_ones());
            keep &= !h;
        }
        if prof {
            firsts += u64::from(keep.to_bitmask().count_ones());
        }
        let c: Simd<u32, N> = keep.select(Simd::splat(1), Simd::splat(0));
        if m as usize == N {
            c.copy_to_slice(core::slice::from_raw_parts_mut(cx.c.add(x as usize), N));
        } else {
            core::ptr::copy_nonoverlapping(c.to_array().as_ptr(), cx.c.add(x as usize), m as usize);
        }
        x += m;
    }
    count_held(cx, held);
    // Its candidates that were their key's first, and of those the ones its relation held (`stage_prof`: kinds past
    // the program's, no time).
    if prof {
        let now = crate::stage_prof::counts();
        let read = prof_read(cx.d);
        crate::stage_prof::add(PROF_FIRSTS, read, now, firsts + held);
        crate::stage_prof::add(PROF_HELD, read, now, held);
    }
}

/// `mark` of sorted candidates (`Within::SORTED`): blocks of 64 positions, each one's first (its key not the one
/// before) written by a plain compare that LLVM vectorizes, the block's firsts or'd; only a block that has one reads its
/// relation's rows (`Held::held_in_order`, `N` lanes at a time). Its firsts are few beside its rows (a round's
/// duplicates): 0.85 ns a row in lanes, 0.50 so, on a run's own keys (decision 0747).
unsafe fn mark_sorted<C: Codec, H: Held<C>>(cx: &Cx, x0: u32, x1: u32) {
    let x1 = x1.min(cx.d.cap.saturating_add(1));
    let n = cx.n();
    fill_u32(cx.c, x0.max(n), x1, 0);
    let (x0, end) = (x0.min(n) as usize, x1.min(n) as usize);
    let (k, c) = (cx.keys(true) as *const u64, cx.c);
    let prof = crate::stage_prof::on();
    let (mut firsts, mut held, mut cur) = (0u64, 0u64, u32::MAX);
    let mut b = x0;
    while b < end {
        let e = (b + 64).min(end);
        let mut any = 0u32;
        let mut i = b;
        if i == 0 {
            *c = 1;
            any = 1;
            i = 1;
        }
        while i < e {
            let f = u32::from(*k.add(i) != *k.add(i - 1));
            *c.add(i) = f;
            any |= f;
            i += 1;
        }
        if any != 0 {
            let mut x = b;
            while x < e {
                let m = (e - x).min(N);
                let mut f = [0u32; N];
                core::ptr::copy_nonoverlapping(c.add(x), f.as_mut_ptr(), m);
                let mut keep: Lanes = Simd::from_array(f).simd_ne(Simd::splat(0));
                if H::ANY && keep.any() {
                    let h = H::held_in_order(cx, &C::keys(cx, x as u32, m as u32), keep, &mut cur);
                    if h.any() {
                        held += u64::from(h.to_bitmask().count_ones());
                        keep &= !h;
                        let kept: [u32; N] = keep.select(Simd::splat(1), Simd::splat(0)).to_array();
                        core::ptr::copy_nonoverlapping(kept.as_ptr(), c.add(x), m);
                    }
                }
                if prof {
                    firsts += u64::from(keep.to_bitmask().count_ones());
                }
                x += m;
            }
        }
        b = e;
    }
    count_held(cx, held);
    if prof {
        let now = crate::stage_prof::counts();
        let read = prof_read(cx.d);
        crate::stage_prof::add(PROF_FIRSTS, read, now, firsts + held);
        crate::stage_prof::add(PROF_HELD, read, now, held);
    }
}

/// A dedup's codec (`SET_*`: its `sorted` word's bits 4..8) and method (bits 0..4: 0 claim, 1 sort, 2 parts by hash,
/// 3 `Proven`, 4 `One`; the kernels' `dedup_method`).
#[inline(always)]
pub(super) fn codec(d: &Words) -> u32 {
    (d.sorted >> 4) & 15
}
pub(super) const DEDUP_PROVEN: u32 = 3;
pub(super) const DEDUP_ONE: u32 = 4;
/// A held map's read behind its held filter (`Filtered`): the host's choice, where its map is far past a core's cache.
pub(super) const DEDUP_FILTERED: u32 = 1 << 8;
/// A round's packed keys sorted, its map probed by them (`SortedRun`, the CPU's).
pub(super) const DEDUP_SORTED_RUN: u32 = 5;

/// A dedup's read word in `stage_prof`: held through a map (`seen`) at bits 0..2, sorted at 2, split at 3, its columns
/// at 4..8, its codec at 8..10, filtered at 10, its method at 12..16.
pub(super) fn prof_read(d: &Words) -> u32 {
    let m = d.sorted & 15;
    d.seen.min(3) | u32::from(m == 1 || m == DEDUP_SORTED_RUN) << 2 | u32::from(m == 2) << 3 | d.ncols.min(15) << 4 | codec(d).min(3) << 8 | u32::from(d.sorted & DEDUP_FILTERED != 0) << 10 | m << 12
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
        let kept = (*cx.c.add(n as usize)).wrapping_sub(o0);
        *cx.totals.add(cx.d.out_slot as usize) = kept;
        end_round(cx, n, kept);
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
            PK_DEDUP_CLEAR => {
                W::clear(cx, t0, t1);
                clear_stats(cx, t0, t1);
            }
            PK_DEDUP_CLAIM | PK_DEDUP_KEY => {
                if t0 == 0 && t1 > 0 {
                    H::start(cx);
                }
                W::prepare::<Whole>(cx, t0, t1)
            }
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
/// same fingerprint and columns there keeps the least of the two (`Owned`'s plain stores). A row at a time: an insert
/// in lanes (each lane's slot gathered, compared, an empty one written) was 14% slower on flow0 (decision 0747, step
/// 4), its gathers each lane's own load (`lanes::gather32_ix`), so the lanes add their packing to the same loads.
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

impl<const SLOT: u32> Within1<RowKeys<SLOT>> for Table {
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

impl<const SLOT: u32, W: Within1<RowKeys<SLOT>>, H: Held<RowKeys<SLOT>>> SetDedup for Dedup<RowKeys<SLOT>, ByHash, W, H> {
    unsafe fn phase(kind: u32, cx: &Cx, t0: u32, t1: u32) {
        let sp = SplitAt::of(cx);
        let n = cx.n();
        match kind {
            // Its parts' counts and cursors: threads `t` clear words `4 t..4 t + 4` of them.
            PK_DEDUP_CLEAR => {
                fill_u32(cx.h, (4 * t0).min(2 * sp.parts), (4 * t1).min(2 * sp.parts), 0);
                clear_stats(cx, t0, t1);
            }
            // Its rows' hashes kept, and its parts counted.
            PK_DEDUP_CLAIM => {
                keep_hashes::<SLOT, ByHash>(cx, t0, t1);
                let h = hist(&sp, t0.min(n), t1.min(n));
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
                    let p = sp.part(*sp.hi.add(x as usize)) as usize;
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
                    mark_part::<SLOT, W, H>(cx, &sp, rows, table, slots);
                }
            }
            PK_DEDUP_SCATTER => scatter::<RowKeys<SLOT>, ByHash, H>(cx, t0, t1),
            _ => unreachable!("a split dedup's phase"),
        }
    }
}

/// A part's firsts the relation holds not kept: `N` firsts at once, their rows gathered and their kept hashes read.
unsafe fn mark_part<const SLOT: u32, W: Within1<RowKeys<SLOT>>, H: Held<RowKeys<SLOT>>>(cx: &Cx, sp: &SplitAt, rows: &[u32], table: *const u32, slots: *const u32) {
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
            held += u64::from(h.to_bitmask().count_ones());
            keep &= !h;
        }
        if prof {
            firsts += u64::from(keep.to_bitmask().count_ones());
        }
        for (k, &x) in xs.iter().enumerate().take(m) {
            *cx.c.add(x as usize) = u32::from(keep.test(k));
        }
    }
    count_held(cx, held);
    if prof && !rows.is_empty() {
        let now = crate::stage_prof::counts();
        let read = prof_read(cx.d);
        crate::stage_prof::add(PROF_FIRSTS, read, now, firsts + held);
        crate::stage_prof::add(PROF_HELD, read, now, held);
    }
}

/// Phase `kind` of the dedup `cx` describes, for items `t0..t1`: its combination chosen by its words (the table in
/// this module's comment), once a range.
pub(super) unsafe fn phase(kind: u32, cx: &Cx, t0: u32, t1: u32) {
    match (cx.d.sorted & 15, cx.d.seen != 0) {
        (0, false) => Dedup::<IdFp, Whole, Claim, NoHeld>::phase(kind, cx, t0, t1),
        (1, false) => Dedup::<Bitmap, Whole, Sort, NoHeld>::phase(kind, cx, t0, t1),
        (1, true) => Dedup::<Bitmap, Whole, Sort, Bits>::phase(kind, cx, t0, t1),
        (DEDUP_SORTED_RUN, true) => Dedup::<Bitmap, Whole, Sort, SortedRun>::phase(kind, cx, t0, t1),
        (_, false) => Dedup::<IdFp, ByHash, Table, NoHeld>::phase(kind, cx, t0, t1),
        (_, true) if cx.d.sorted & DEDUP_FILTERED != 0 => held_phase::<Filtered>(kind, cx, t0, t1),
        (_, true) => held_phase::<Map>(kind, cx, t0, t1),
    }
}

/// A held map's dedup (`seen` 1 or 2), its held rows read through `H` (`Map`, or `Filtered`), by its method and
/// codec.
unsafe fn held_phase<H: Held<IdFp> + Held<Packed32> + Held<Packed64>>(kind: u32, cx: &Cx, t0: u32, t1: u32) {
    match (cx.d.sorted & 15, codec(cx.d)) {
        (DEDUP_PROVEN, SET_P32) => Dedup::<Packed32, Whole, Proven, H>::phase(kind, cx, t0, t1),
        (DEDUP_PROVEN, SET_P64) => Dedup::<Packed64, Whole, Proven, H>::phase(kind, cx, t0, t1),
        (DEDUP_PROVEN, _) => Dedup::<IdFp, Whole, Proven, H>::phase(kind, cx, t0, t1),
        (DEDUP_ONE, SET_P32) => Dedup::<Packed32, Whole, One, H>::phase(kind, cx, t0, t1),
        (DEDUP_ONE, SET_P64) => Dedup::<Packed64, Whole, One, H>::phase(kind, cx, t0, t1),
        (DEDUP_ONE, _) => Dedup::<IdFp, Whole, One, H>::phase(kind, cx, t0, t1),
        (0, SET_P32) => Dedup::<Packed32, Whole, Claim, H>::phase(kind, cx, t0, t1),
        (0, SET_P64) => Dedup::<Packed64, Whole, Claim, H>::phase(kind, cx, t0, t1),
        (0, _) => Dedup::<IdFp, Whole, Claim, H>::phase(kind, cx, t0, t1),
        (_, SET_P32) => Dedup::<Packed32, ByHash, Table, H>::phase(kind, cx, t0, t1),
        (_, SET_P64) => Dedup::<Packed64, ByHash, Table, H>::phase(kind, cx, t0, t1),
        (_, _) => Dedup::<IdFp, ByHash, Table, H>::phase(kind, cx, t0, t1),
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
/// - code 6: rows `s` of the first `n`, each its bit in the held bitmap (`held_index`).
///
/// Each row of a map's (codes 4, 7) also into its head's held filter, where its statistics are given (`had` 1: `st`).
#[allow(clippy::too_many_arguments)]
pub(super) unsafe fn place_range(r: *const u8, t: *const i64, ob: *const u8, hb: *mut u8, st: *mut u32, p: &LatP, s0: u32, s1: u32) {
    let h = hb.add(p.h_at as usize) as *mut u32;
    let hf = if p.had == 1 && p.code != 6 { held_filter(st) } else { None };
    if p.code == 7 {
        let first = rows_len(r, p.r_rows_at);
        let n = (*(ob.add(p.h0_at as usize) as *const u32)).min(p.n);
        let col = colp(t, p.top as u32, p.pmask, 0);
        for s in s0.min(n)..s1.min(n) {
            let v = *col.add(s as usize) as u64;
            let k = if p.level == SET_IDFP { v } else { super::bloom_hash(core::ptr::null(), 0, v) };
            dedup_lanes::set_place_row(h, p.level, p.hmask, first + s, v, k as u32, (k >> 32) as u32);
            if let Some((f, hw)) = hf.filter(|_| sampled(st, k as u32)) {
                filter_add(f, hw, k as u32, (k >> 32) as u32);
            }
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
        let mut v = [Simd::<i64, N>::splat(0); 8];
        for (c, v) in v.iter_mut().enumerate().take(p.nkeys.min(8) as usize) {
            *v = row.get(c as u32).cast::<i64>();
        }
        if p.code == 6 {
            let x = dedup_lanes::pack(&v, &*((p as *const LatP).add(1) as *const HeadKeyP));
            for &x in x.to_array().iter().take(m as usize) {
                at(h.add((x >> 5) as usize)).fetch_or(1 << (x & 31), Ordering::Relaxed);
            }
        } else {
            // Its row hash: its columns' (IdFp), or its packed key's under the key past `p`.
            let (k, (lo, hi)) = if p.level == SET_IDFP {
                (Simd::<u64, N>::splat(0), dedup_lanes::row_hash(&v, p.nkeys.min(8)))
            } else {
                let k = dedup_lanes::pack(&v, &*((p as *const LatP).add(1) as *const HeadKeyP));
                (k, ln::bloom_hash(k))
            };
            let (k, lo, hi, ids) = (k.to_array(), lo.to_array(), hi.to_array(), rows.to_array());
            for i in 0..m as usize {
                dedup_lanes::set_place_row(h, p.level, p.hmask, ids[i], k[i], lo[i], hi[i]);
                if let Some((f, hw)) = hf.filter(|_| sampled(st, lo[i])) {
                    filter_add(f, hw, lo[i], hi[i]);
                }
            }
        }
        s += m;
    }
}

/// A set's map made (code 4's first phase, `PK_LAT_HCLEAR`): its held filter emptied with it (`had` 1), place `i` of
/// the map's thread word `i` of the filter, and on by the map's places.
pub(super) unsafe fn clear_held_filter(st: *mut u32, p: &LatP, i0: u32, i1: u32) {
    if p.code != 4 || p.had != 1 {
        return;
    }
    let Some((f, hw)) = held_filter(st) else { return };
    let step = p.hmask.saturating_add(1);
    for i in i0..i1.min(step) {
        let mut w = i;
        while w < hw {
            *f.add(2 * w as usize) = 0;
            *f.add(2 * w as usize + 1) = 0;
            w += step;
        }
    }
}

/// A set's map grown (code 8, the program's tail, `Batch::lattice_tail`): places `s0..s1` of the old map (at `h0_at`
/// of `ob`, `omask` its places less one, its codec `level`) each placed again in the new from its words (an IdFp's high
/// half, a packed key's hash): no row read.
pub(super) unsafe fn grow_range(ob: *const u8, hb: *mut u8, p: &LatP, s0: u32, s1: u32) {
    let (old, h) = (ob.add(p.h0_at as usize) as *const u32, hb.add(p.h_at as usize) as *mut u32);
    let (codec, sw) = (p.level, dedup_lanes::slot_words(p.level) as usize);
    for s in s0..s1.min(p.omask.saturating_add(1)) {
        let o = old.add(sw * s as usize);
        let (a, b) = (*o, if sw == 2 { *o.add(1) } else { 0 });
        if (if codec == SET_P64 { b } else { a }) == 0 {
            continue;
        }
        let hi = if codec == SET_IDFP { b } else { (super::bloom_hash(core::ptr::null(), 0, dedup_lanes::packed_of(codec, a, b)) >> 32) as u32 };
        dedup_lanes::set_put(h, codec, p.hmask, dedup_lanes::set_home(hi, p.hmask), a, b);
    }
}
