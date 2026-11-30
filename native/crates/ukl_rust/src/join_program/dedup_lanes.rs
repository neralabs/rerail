//! A dedup's and an index's per-row work at `N` lanes (decision 0567): `N` rows' hashes an operation (their columns
//! `N` consecutive values a load, `crate::lanes::key_mix`), their probes of a table's places gathers and compares
//! of `N` places, each lane's probe masked past its end. A claim's compare-and-swap is each lane's (no CPU has a
//! vector one): its places come from the lanes' hashes.
//!
//! Each lane's result is `dedup_held`'s, `dedup_claim_one`'s, `dedup_place`'s and `ix_key`'s for its row; the dedup's
//! mark is its composition's (`dedup::mark`).

use super::*;
use crate::lanes as ln;
use rerail_simd::{LaneCount, SupportedLaneCount};

type I<const N: usize> = Simd<i64, N>;
type U<const N: usize> = Simd<u64, N>;
type R<const N: usize> = Simd<u32, N>;
type W<const N: usize> = Mask<i32, N>;

#[inline(always)]
fn sr<const N: usize>(v: u32) -> R<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    Simd::splat(v)
}

/// The first `n` values at `p` (`n` at most `N`), 0 past them.
#[inline(always)]
unsafe fn load<const N: usize>(p: *const i64, n: u32) -> I<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    if n as usize >= N {
        return Simd::from_array((p as *const [i64; N]).read_unaligned());
    }
    let mut a = [0i64; N];
    core::ptr::copy_nonoverlapping(p, a.as_mut_ptr(), n as usize);
    Simd::from_array(a)
}

/// The lanes' numbers.
#[inline(always)]
fn iota<const N: usize>() -> R<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    let mut v = [0u32; N];
    for (i, v) in v.iter_mut().enumerate() {
        *v = i as u32;
    }
    Simd::from_array(v)
}

/// The lanes `0..n`.
fn first<const N: usize>(n: u32) -> W<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    Mask::from_bitmask(if n as usize >= N { u64::MAX } else { (1u64 << n) - 1 })
}

/// A set's map's codec (decision 0747, step 3; the kernels' `SET_*`, a dedup's `sorted` bits 4 on, a set job's
/// `LatP::level`): how a row is kept in a place, `slot_words` words a place, an empty place all 0.
/// - `SET_IDFP`: [its row + 1, its row hash's high half]: placed by its high half (a growth reads no other word), a row
///   read where the halves are equal;
/// - `SET_P32`: [its packed key | `SET_HIGH`] (`pack`, 31 bits at most);
/// - `SET_P64`: [its packed key's low half, its high half | `SET_HIGH`] (63 bits at most).
///
/// A packed key holds its row whole: equal keys are equal rows, and no row is read. Its row hash is its key's
/// (`bloom::key` of one value), placed by its low half. A place is taken by a compare-and-swap of the word never 0
/// where it is held (an IdFp's first, a packed key's high one): a phase places distinct rows, so a place taken is
/// passed by, and its other word is written before any reader's phase.
pub(super) const SET_IDFP: u32 = 0;
pub(super) const SET_P32: u32 = 1;
pub(super) const SET_P64: u32 = 2;
pub(super) const SET_HIGH: u32 = 0x8000_0000;

/// Words a place of codec `codec`'s map.
#[inline(always)]
pub(super) const fn slot_words(codec: u32) -> u32 {
    if codec == SET_P32 { 1 } else { 2 }
}

/// A row's packed key (`held_index`): each part of key `k` less its least, end to end, by its columns' values `v`.
#[inline(always)]
pub(super) fn pack<const N: usize>(v: &[I<N>], k: &HeadKeyP) -> U<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    let mut x = U::splat(0);
    for part in &k.part[..k.nparts.min(16) as usize] {
        let w = part[1];
        if w == 0 || w >= 64 {
            continue;
        }
        let least = U::splat(u64::from(part[2]) | u64::from(part[3]) << 32);
        x = x << U::splat(u64::from(w)) | (v[part[0] as usize].cast::<u64>() - least);
    }
    // A key on a key of its head (decision 0747, step 3: `KeyOf`): its other columns (`pad[1]`, a mask) hashed to 32
    // bits below its parts, so a second row of a key with other columns is another key.
    let rest = k.pad[1];
    if rest != 0 {
        let mut h = U::splat(0x9E37_79B9_7F4A_7C15);
        for c in 0..16 {
            if rest >> c & 1 != 0 {
                h = (h ^ v[c].cast::<u64>()) * U::splat(0xFF51_AFD7_ED55_8CCD);
                h ^= h >> U::splat(29);
            }
        }
        x = x << U::splat(32) | h >> U::splat(32);
    }
    x
}

/// A packed key's place words (`SET_P32`'s first alone; `SET_P64`'s two).
#[inline(always)]
pub(super) fn packed_words(codec: u32, k: u64) -> (u32, u32) {
    (k as u32 | if codec == SET_P32 { SET_HIGH } else { 0 }, (k >> 32) as u32 | SET_HIGH)
}

/// The packed key a held place's words hold.
#[inline(always)]
pub(super) fn packed_of(codec: u32, a: u32, b: u32) -> u64 {
    if codec == SET_P32 { u64::from(a & !SET_HIGH) } else { u64::from(a) | u64::from(b & !SET_HIGH) << 32 }
}

/// A place taken in map `m` (codec `codec`'s, `mask` its places less one) from place `a` on: its words `w0`, `w1`
/// (`SET_P32`'s `w0` alone). Relaxed: the phases' barriers order its readers after it.
#[inline(always)]
pub(super) unsafe fn set_put(m: *mut u32, codec: u32, mask: u32, mut a: u32, w0: u32, w1: u32) {
    let sw = slot_words(codec) as usize;
    let claim = if codec == SET_P64 { 1 } else { 0 };
    for _ in 0..=mask {
        let at = m.add(sw * a as usize);
        if super::at(at.add(claim)).compare_exchange(0, if claim == 1 { w1 } else { w0 }, Ordering::Relaxed, Ordering::Relaxed).is_ok() {
            if sw == 2 {
                super::at(at.add(1 - claim)).store(if claim == 1 { w0 } else { w1 }, Ordering::Relaxed);
            }
            return;
        }
        a = (a + 1) & mask;
    }
}

/// A row's home place in a set's map of `mask + 1` places (a power of two): its row hash's high half's top bits, for
/// every codec. A map is so in its rows' hash order: a split's part (`dedup::SplitAt::part`, the same half's top bits)
/// probes one run of its places, its shard (decision 0747, step 4: `Sharded`), and a growth keeps each row's order.
#[inline(always)]
pub(super) fn set_home(hi: u32, mask: u32) -> u32 {
    if mask == 0 { 0 } else { hi >> mask.leading_zeros() }
}

/// `set_home` in lanes.
#[inline(always)]
fn set_home_lanes<const N: usize>(hi: R<N>, mask: u32) -> R<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    if mask == 0 { sr(0) } else { hi >> sr(mask.leading_zeros()) }
}

/// A row placed in map `m`: row `id` (`SET_IDFP`) or packed key `k`, of row hash `(_, hi)`, from its home
/// (`set_home`).
#[inline(always)]
pub(super) unsafe fn set_place_row(m: *mut u32, codec: u32, mask: u32, id: u32, k: u64, _lo: u32, hi: u32) {
    if codec == SET_IDFP {
        set_put(m, codec, mask, set_home(hi, mask), id + 1, hi);
    } else {
        let (a, b) = packed_words(codec, k);
        set_put(m, codec, mask, set_home(hi, mask), a, b);
    }
}

/// The lanes whose packed key `k` (of hash high half `fp`) the relation's map of packed codec `codec` holds (`Rows::held`'s,
/// and a sorted key's: `dedup::SortedRun`): each lane's walk of the map from its home, until an empty place; a key
/// compared whole, no row read.
#[inline(always)]
pub(super) unsafe fn held_packed<const N: usize>(d: &Dedup, codec: u32, hb: *const u8, k: U<N>, fp: R<N>, on: W<N>) -> W<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    let m = hb.add(d.h_at as usize) as *const u32;
    let a = k.cast::<u32>() | sr(if codec == SET_P32 { SET_HIGH } else { 0 });
    let b = (k >> U::splat(32)).cast::<u32>() | sr(SET_HIGH);
    let (sw, claim) = (slot_words(codec), u32::from(codec == SET_P64));
    let (mut at, mut go, mut held) = (set_home_lanes(fp, d.hmask), on, Mask::splat(false));
    for _ in 0..=d.hmask {
        if !go.any() {
            break;
        }
        // Each lane's place, walking or not, is one of the map's.
        let w = go.select(ln::gather32_ix(m.cast::<u8>(), at * sr(sw) + sr(claim), 2), sr(0));
        go &= w.simd_ne(sr(0));
        let mut same = go & w.simd_eq(if codec == SET_P32 { a } else { b });
        if codec == SET_P64 && same.any() {
            same &= ln::gather32_ix(m.cast::<u8>(), same.select(at * sr(2), sr(0)), 2).simd_eq(a);
        }
        held |= same;
        go &= !same;
        at = (at + sr(1)) & sr(d.hmask);
    }
    held
}

/// `N` rows `x..x + n` of a dedup's table: each column's values, and their hashes (`row_hash`, or a packed codec's
/// `pack`'s): the low half, a place's, and the high, the fingerprint an IdFp map's place keeps beside its row.
pub(super) struct Rows<const N: usize>
where
    LaneCount<N>: SupportedLaneCount,
{
    v: [I<N>; 16],
    h: R<N>,
    fp: R<N>,
}

/// A set's row hash (decision 0747): `rerail_blocks::bloom::key` of its columns, the filters' and sketches' hash (one
/// column's value hashed as a filter hashes it; several folded by the index's key hash first), as its low and high
/// halves. A map's place is from the low half, and its fingerprint (kept in its place's second word beside its row,
/// so a probe reads a row only where the fingerprints are equal) is the high half; a filter's bits are from the low
/// half and its word from the high, and a HyperLogLog register is the high half's top byte (`Sketch`'s format).
#[inline(always)]
pub(super) fn row_hash<const N: usize>(v: &[I<N>], ncols: u32) -> (R<N>, R<N>)
where
    LaneCount<N>: SupportedLaneCount,
{
    if ncols == 1 {
        return ln::bloom_hash(v[0].cast::<u64>());
    }
    let mut h = U::splat(KEY_SEED);
    for v in v.iter().take(ncols.min(16) as usize) {
        h = ln::key_mix(h, v.cast::<u64>());
    }
    ln::bloom_hash(h)
}

impl<const N: usize> Rows<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    /// Rows `x..x + n`, hashed by codec `codec` (`SET_*`; a packed one's by its key `key`).
    pub(super) unsafe fn of(d: &Dedup, t: *const i64, x: u32, n: u32, codec: u32, key: *const u32) -> Self {
        let mut v = [I::splat(0); 16];
        for (c, v) in v.iter_mut().enumerate().take(d.ncols.min(16) as usize) {
            *v = load(colp(t, d.cols[c], d.cap, x), n);
        }
        let (h, fp) = if codec == SET_IDFP { row_hash(&v, d.ncols) } else { ln::bloom_hash(pack(&v, &*(key as *const HeadKeyP))) };
        Rows { v, h, fp }
    }

    /// Rows `x..x + n`'s columns alone (no hash: a packing's).
    pub(super) unsafe fn of_cols(d: &Dedup, t: *const i64, x: u32, n: u32) -> Self {
        let mut v = [I::splat(0); 16];
        for (c, v) in v.iter_mut().enumerate().take(d.ncols.min(16) as usize) {
            *v = load(colp(t, d.cols[c], d.cap, x), n);
        }
        Rows { v, h: sr(0), fp: sr(0) }
    }

    /// Its packed keys (`pack`).
    pub(super) fn packed(&self, key: *const u32) -> U<N> {
        // SAFETY: a packed codec's dedup has its key (`HeadKeyP`).
        pack(&self.v, unsafe { &*(key as *const HeadKeyP) })
    }

    /// Rows `x..x + n`, their hashes' halves as their claim kept them (`lo`, `hi`, by row): no hash again.
    pub(super) unsafe fn kept(d: &Dedup, t: *const i64, x: u32, n: u32, lo: *const u32, hi: *const u32) -> Self {
        let mut v = [I::splat(0); 16];
        for (c, v) in v.iter_mut().enumerate().take(d.ncols.min(16) as usize) {
            *v = load(colp(t, d.cols[c], d.cap, x), n);
        }
        let (mut h, mut fp) = ([0u32; N], [0u32; N]);
        core::ptr::copy_nonoverlapping(lo.add(x as usize), h.as_mut_ptr(), n.min(N as u32) as usize);
        core::ptr::copy_nonoverlapping(hi.add(x as usize), fp.as_mut_ptr(), n.min(N as u32) as usize);
        Rows { v, h: Simd::from_array(h), fp: Simd::from_array(fp) }
    }

    /// Its hashes' low halves (a place's).
    pub(super) fn lo(&self) -> R<N> {
        self.h
    }
    /// Its fingerprints (`fingerprint`).
    pub(super) fn fp(&self) -> R<N> {
        self.fp
    }

    /// Rows `xs` of a dedup's table, not consecutive (a part's, `dedup::ByHash`), with their hashes' halves as kept:
    /// a lane past them (`on` clear) reads row `xs`' first.
    pub(super) unsafe fn gathered(d: &Dedup, t: *const i64, xs: R<N>, h: R<N>, fp: R<N>) -> Self {
        let mut v = [I::splat(0); 16];
        for (c, v) in v.iter_mut().enumerate().take(d.ncols.min(16) as usize) {
            *v = ln::gather64_ix(colp(t, d.cols[c], d.cap, 0).cast::<u8>(), xs, 3).cast::<i64>();
        }
        Rows { v, h, fp }
    }

    /// The lanes whose row the relation holds (`dedup_held`), its map of codec `codec` (`SET_*`): each lane's walk of
    /// the map from its place, until an empty one. An IdFp map's row read only where its place's fingerprint is the
    /// lane's; a packed key compared whole (its key `key`).
    pub(super) unsafe fn held(&self, d: &Dedup, codec: u32, key: *const u32, rel: *const u8, hb: *const u8, on: W<N>) -> W<N> {
        let m = hb.add(d.h_at as usize) as *const u32;
        if codec != SET_IDFP {
            return held_packed(d, codec, hb, self.packed(key), self.fp, on);
        }
        let rd = rel.wrapping_add(d.r_at as usize);
        let (mut at, mut go, mut held) = (set_home_lanes(self.fp, d.hmask), on, Mask::splat(false));
        for _ in 0..=d.hmask {
            if !go.any() {
                break;
            }
            // Each lane's place, walking or not, is one of the map's.
            let y = go.select(ln::gather32_ix(m.cast::<u8>(), at * sr(2), 2), sr(0));
            go &= y.simd_ne(sr(0));
            if !go.any() {
                break;
            }
            let fp = go.select(ln::gather32_ix(m.cast::<u8>(), at * sr(2) + sr(1), 2), !self.fp);
            let maybe = go & fp.simd_eq(self.fp);
            if let Some(f) = maybe.first_set() {
                // A lane not compared reads the first compared lane's row: every read is of a row there is.
                let y = maybe.select(y, sr(y[f])) - sr(1);
                // The head relation in its own block: no far base.
                let row = ln::rel_at(rd, y, rel);
                let mut same = maybe;
                for c in 0..d.ncols.min(16) as usize {
                    same &= row.get(c as u32).cast::<i64>().simd_eq(self.v[c]).cast::<i32>();
                }
                held |= same;
                go &= !same;
            }
            at = (at + sr(1)) & sr(d.hmask);
        }
        held
    }
}

/// Rows `x0..x1` of a dedup (all below its rows) claim their places: each lane's claim (`M`'s) from its hash's place,
/// as `dedup_claim_one`. Each row's hash kept, its halves at `lo` and `hi` (by row), for its mark and its placing.
#[allow(clippy::too_many_arguments)]
pub(super) unsafe fn dedup_claim_lanes<M: super::dedup::Cells, const N: usize>(t: *const i64, p: *mut u32, d: &Dedup, codec: u32, key: *const u32, mask: u32, lo: *mut u32, hi: *mut u32, x0: u32, x1: u32)
where
    LaneCount<N>: SupportedLaneCount,
{
    let mut x = x0;
    while x < x1 {
        let n = (x1 - x).min(N as u32);
        let rows = Rows::<N>::of(d, t, x, n, codec, key);
        let (h, fp) = (rows.h.to_array(), rows.fp.to_array());
        core::ptr::copy_nonoverlapping(h.as_ptr(), lo.add(x as usize), n as usize);
        core::ptr::copy_nonoverlapping(fp.as_ptr(), hi.add(x as usize), n as usize);
        let at0 = (rows.h & sr(mask)).to_array();
        for (i, &a0) in at0.iter().enumerate().take(n as usize) {
            let me = x + i as u32;
            let (mut a, mut ended) = (a0, NONE);
            for _ in 0..=mask {
                let place = p.add(a as usize);
                match M::claim(place, me) {
                    Ok(()) => {
                        ended = a;
                        break;
                    }
                    Err(seen) if same_row(d, t, seen, me) => {
                        M::lower(place, me);
                        ended = a;
                        break;
                    }
                    Err(_) => a = (a + 1) & mask,
                }
            }
            // Its place, past the places: its mark's.
            *p.add((d.places + me) as usize) = ended;
        }
        x += n;
    }
}

/// Kept rows `x..x + n` of a dedup placed in its relation's map (`Dedup::seen`, codec `codec`) as rows `id..id + n`,
/// from their hashes as their claim kept them (`lo`, `hi`, by row), and a packed codec's keys (`pack`, of their
/// columns in `t`, its key `key`): each one's compare-and-swap from its place, as `dedup_place`.
#[allow(clippy::too_many_arguments)]
pub(super) unsafe fn dedup_place_kept(t: *const i64, key: *const u32, lo: *const u32, hi: *const u32, hb: *mut u8, d: &Dedup, codec: u32, x: u32, n: u32, id: u32) {
    let m = hb.add(d.h_at as usize) as *mut u32;
    let mut i = 0;
    while i < n {
        let c = (n - i).min(8);
        let ks = if codec == SET_IDFP { [0u64; 8] } else { Rows::<8>::of_cols(d, t, x + i, c).packed(key).to_array() };
        for j in 0..c {
            let r = (x + i + j) as usize;
            set_place_row(m, codec, d.hmask, id + i + j, ks[j as usize], *lo.add(r), *hi.add(r));
        }
        i += c;
    }
}

/// Each lane's key's tag (`mark_tag`): its hash's high 32 bits but `MARK_SAME`'s.
#[inline(always)]
fn tag_lanes<const N: usize>(h: U<N>) -> R<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    (h >> U::splat(32)).cast::<u32>() & sr(!MARK_SAME)
}

/// `ix_key`'s of a view's rows `t0..t1` at `N` lanes: each document found once and its rows walked in order
/// (`reads::Rows`: each one's tape node the next of its numbering's, not selected again), `N` rows' keys hashed an
/// operation. A placed view's rows past its directory's (its tail relation's) are `ix_hash`'s.
pub(super) unsafe fn ix_keys_view_lanes<const N: usize>(bb: *const u8, bf: *const u8, out: *mut u32, tags: *mut u32, p: &IxP, kb: u32, eb: u32, t0: u32, t1: u32)
where
    LaneCount<N>: SupportedLaneCount,
{
    let (mut kind, mut d, mut lim) = (p.kind as u32, p.dir, t1);
    if kind & VIEW_PLACED != 0 {
        let pd = d as *const PlacedDir;
        (kind, d, lim) = (kind & !VIEW_PLACED, (*pd).dir, t1.min((*pd).rows));
    }
    let (k, nk) = (kind - 1, (p.ncols & !IX_LIVE).min(8) as usize);
    let (ndocs, rows) = ((*d).ndocs, view_rows(d));
    let (mut t, mut memo) = (t0, NONE);
    while t < lim {
        let a = ViewDir::doc_of_row(d, k, t, memo);
        memo = a;
        let e = rows.add(a as usize);
        let first = (*e).rows[k as usize];
        let stop = if a + 1 < ndocs { (*rows.add(a as usize + 1)).rows[k as usize].min(lim) } else { lim };
        if stop <= t {
            ix_key_tag(bb, bf, out, tags, p, kb, eb, t);
            t += 1;
            continue;
        }
        let mut w = doc(d, e).rows_from(k.min(super::reads::LAST_VIEW), t - first);
        while t < stop {
            let n = (stop - t).min(N as u32);
            // Each key column's values of the lanes' rows (0 past them, their keys not written).
            let mut v = [[0u64; N]; 8];
            for j in 0..n as usize {
                let at = w.next();
                for (c, &col) in v[..nk].iter_mut().zip(&p.cols) {
                    c[j] = at.col(col);
                }
            }
            let mut h = U::<N>::splat(KEY_SEED);
            for c in &v[..nk] {
                h = ln::key_mix(h, U::from_array(*c));
            }
            let keys: [u32; N] = ((h & U::splat(p.mask)).cast::<u32>() + sr(kb)).to_array();
            core::ptr::copy_nonoverlapping(keys.as_ptr(), out.add((eb + t) as usize), n as usize);
            let tg: [u32; N] = tag_lanes(h).to_array();
            core::ptr::copy_nonoverlapping(tg.as_ptr(), tags.add((eb + t) as usize), n as usize);
            t += n;
        }
    }
    for t in lim.max(t0)..t1 {
        ix_key_tag(bb, bf, out, tags, p, kb, eb, t);
    }
}

/// Rows `t0..t1` of an index's relation (rows in its block, no view): each one's key hash, masked, plus `kb`, at
/// `eb + t` of `out`, as `ix_key`'s.
pub(super) unsafe fn ix_keys_lanes<const N: usize>(bb: *const u8, bf: *const u8, out: *mut u32, tags: *mut u32, p: &IxP, kb: u32, eb: u32, t0: u32, t1: u32)
where
    LaneCount<N>: SupportedLaneCount,
{
    let d = bb.wrapping_add(p.at as usize);
    let mut t = t0;
    while t < t1 {
        let n = (t1 - t).min(N as u32);
        // Lanes past the rows read the first one's: every read is of a row there is.
        let row = first::<N>(n).select(sr(p.from.wrapping_add(t)) + iota::<N>(), sr(p.from.wrapping_add(t)));
        let at = ln::rel_at(d, row, bf);
        let mut h = U::splat(KEY_SEED);
        for i in 0..(p.ncols & !IX_LIVE).min(8) as usize {
            h = ln::key_mix(h, at.get(p.cols[i]));
        }
        let k: [u32; N] = ((h & U::splat(p.mask)).cast::<u32>() + sr(kb)).to_array();
        core::ptr::copy_nonoverlapping(k.as_ptr(), out.add((eb + t) as usize), n as usize);
        let tg: [u32; N] = tag_lanes(h).to_array();
        core::ptr::copy_nonoverlapping(tg.as_ptr(), tags.add((eb + t) as usize), n as usize);
        t += n;
    }
}
