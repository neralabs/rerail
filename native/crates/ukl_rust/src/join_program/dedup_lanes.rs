//! A dedup's and an index's per-row work at `N` lanes (decision 0567): `N` rows' hashes an operation (their columns
//! `N` consecutive values a load, `crate::lanes::key_mix`), their probes of a table's places gathers and compares
//! of `N` places, each lane's probe masked past its end. A claim's compare-and-swap is each lane's (no CPU has a
//! vector one): its places come from the lanes' hashes.
//!
//! Each lane's result is `dedup_mark_held`'s, `dedup_claim_one`'s, `dedup_place`'s and `ix_key`'s for its row.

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

/// `N` rows `x..x + n` of a dedup's table: each column's values, and their hashes (`row_hash`, unmasked).
struct Rows<const N: usize>
where
    LaneCount<N>: SupportedLaneCount,
{
    v: [I<N>; 16],
    h: R<N>,
}

impl<const N: usize> Rows<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    unsafe fn of(d: &Dedup, t: *const i64, x: u32, n: u32) -> Self {
        let mut v = [I::splat(0); 16];
        let mut h = U::splat(KEY_SEED);
        for (c, v) in v.iter_mut().enumerate().take(d.ncols.min(16) as usize) {
            *v = load(colp(t, d.cols[c], d.cap, x), n);
            h = ln::key_mix(h, v.cast::<u64>());
        }
        Rows { v, h: h.cast::<u32>() }
    }

    /// The lanes whose row the relation holds (`dedup_held`): each lane's walk of the map from its hash's place.
    unsafe fn held(&self, d: &Dedup, rel: *const u8, hb: *const u8, on: W<N>) -> W<N> {
        let m = hb.add(d.h_at as usize) as *const u32;
        let rd = rel.wrapping_add(d.r_at as usize);
        let (mut at, mut go, mut held) = (self.h & sr(d.hmask), on, Mask::splat(false));
        for _ in 0..=d.hmask {
            if !go.any() {
                break;
            }
            // Each lane's place, walking or not, is one of the map's.
            let y = go.select(ln::gather32_ix(m.cast::<u8>(), at * sr(3), 2), sr(NONE));
            go &= y.simd_ne(sr(NONE));
            let Some(f) = go.first_set() else { break };
            // A lane done reads the first walking lane's row: every read is of a row there is.
            let y = go.select(y, sr(y[f]));
            // The set's own relation, one part in its block: no far base.
            let row = ln::rel_at(rd, y, rd);
            let mut same = go;
            for c in 0..d.ncols.min(16) as usize {
                same &= row.get(c as u32).cast::<i64>().simd_eq(self.v[c]).cast::<i32>();
            }
            held |= same;
            go &= !same;
            at = (at + sr(1)) & sr(d.hmask);
        }
        held
    }
}

/// Rows `x0..x1` of a dedup (all below its rows): each kept (1) where its place (its claim's, past the places) holds
/// it, the least of its equal rows, and, less a relation's (`Dedup::seen`), the relation holds no equal row.
#[allow(clippy::too_many_arguments)]
pub(super) unsafe fn dedup_mark_lanes<const N: usize>(t: *const i64, p: *const u32, counts: *mut u32, rel: *const u8, hb: *const u8, d: &Dedup, x0: u32, x1: u32)
where
    LaneCount<N>: SupportedLaneCount,
{
    let mut x = x0;
    while x < x1 {
        let n = (x1 - x).min(N as u32);
        let me = sr::<N>(x) + iota::<N>();
        let mut a = [NONE; N];
        core::ptr::copy_nonoverlapping(p.add((d.places + x) as usize), a.as_mut_ptr(), n as usize);
        let at = Simd::from_array(a);
        let on = at.simd_ne(sr(NONE));
        // A lane with no place reads place 0, and is not kept.
        let y = ln::gather32_ix(p.cast::<u8>(), on.select(at, sr(0)), 2);
        let mut keep = on & y.simd_eq(me);
        if d.seen != 0 && keep.any() {
            keep &= !Rows::<N>::of(d, t, x, n).held(d, rel, hb, keep);
        }
        let c: [u32; N] = keep.select(sr(1), sr(0)).to_array();
        core::ptr::copy_nonoverlapping(c.as_ptr(), counts.add(x as usize), n as usize);
        x += n;
    }
}

/// Rows `x0..x1` of a dedup (all below its rows) claim their places: each lane's compare-and-swap from its hash's
/// place, as `dedup_claim_one`.
pub(super) unsafe fn dedup_claim_lanes<const N: usize>(t: *const i64, p: *mut u32, d: &Dedup, mask: u32, x0: u32, x1: u32)
where
    LaneCount<N>: SupportedLaneCount,
{
    let mut x = x0;
    while x < x1 {
        let n = (x1 - x).min(N as u32);
        let at0 = (Rows::<N>::of(d, t, x, n).h & sr(mask)).to_array();
        for (i, &a0) in at0.iter().enumerate().take(n as usize) {
            let me = x + i as u32;
            let (mut a, mut ended) = (a0, NONE);
            for _ in 0..=mask {
                let place = at(p.add(a as usize));
                match place.compare_exchange(NONE, me, SeqCst, SeqCst) {
                    Ok(_) => {
                        ended = a;
                        break;
                    }
                    Err(seen) if same_row(d, t, seen, me) => {
                        place.fetch_min(me, SeqCst);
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

/// Kept rows `x..x + n` of a dedup placed in its relation's map (`Dedup::seen`) as rows `id..id + n`: each lane's
/// compare-and-swap from its hash's place, as `dedup_place`.
pub(super) unsafe fn dedup_place_lanes<const N: usize>(t: *const i64, hb: *mut u8, d: &Dedup, x: u32, n: u32, id: u32)
where
    LaneCount<N>: SupportedLaneCount,
{
    let m = hb.add(d.h_at as usize) as *mut u32;
    let mut k = 0;
    while k < n {
        let c = (n - k).min(N as u32);
        let at0 = (Rows::<N>::of(d, t, x + k, c).h & sr(d.hmask)).to_array();
        for (i, &a0) in at0.iter().enumerate().take(c as usize) {
            let mut a = a0;
            for _ in 0..=d.hmask {
                if at(m.add(3 * a as usize)).compare_exchange(NONE, id + k + i as u32, SeqCst, SeqCst).is_ok() {
                    break;
                }
                a = (a + 1) & d.hmask;
            }
        }
        k += c;
    }
}

/// `ix_key`'s of a view's rows `t0..t1` at `N` lanes, and each row's tag at `t` of `tags` (`ix_keys_lanes`'): each
/// document found once and its rows read in order, through its reads (`Doc`), which walk its numbering from row to row
/// (`Numbering::nodes_at`) rather than select each row's node; `N` rows' keys hashed an operation. A placed view's rows
/// past its directory's (its tail relation's) are `ix_hash64`'s.
pub(super) unsafe fn ix_keys_view_lanes<const N: usize>(bb: *const u8, far: *const u8, out: *mut u32, tags: *mut u32, p: &IxP, kb: u32, eb: u32, t0: u32, t1: u32)
where
    LaneCount<N>: SupportedLaneCount,
{
    let pdir = p.dir.c();
    let (mut kind, mut d, mut lim) = (p.kind as u32, pdir, t1);
    if kind & VIEW_PLACED != 0 {
        let pd = d as *const PlacedDir;
        (kind, d, lim) = (kind & !VIEW_PLACED, (*pd).dir, t1.min((*pd).rows));
    }
    let (k, nk) = (kind - 1, (p.ncols & !IX_LIVE).min(8) as usize);
    let rows = view_rows(d);
    let (mut t, mut memo) = (t0, NONE);
    while t < lim {
        let a = ViewDir::doc_of_row(d, k, t, memo);
        memo = a;
        let e = rows.add(a as usize);
        let first = (*e).rows[k as usize];
        let stop = super::view_rows_end(d, e, k as usize, lim).min(lim);
        if stop <= t {
            let h = ix_hash64(bb, far, p, pdir, t, &mut Found::new());
            *out.add((eb + t) as usize) = kb.wrapping_add((h & p.mask) as u32);
            *tags.add(t as usize) = mark_tag(h);
            t += 1;
            continue;
        }
        let doc = doc(d, e);
        let mut units = rerail_reads::units::UnitWalk::new();
        while t < stop {
            let n = (stop - t).min(N as u32);
            // Each key column's values of the lanes' rows (0 past them, their keys not written).
            let mut v = [[0u64; N]; 8];
            for j in 0..n as usize {
                let r = t - first + j as u32;
                for (c, &col) in v[..nk].iter_mut().zip(&p.cols) {
                    c[j] = reads::col(&doc, &mut units, k.min(reads::LAST_VIEW), r, col);
                }
            }
            let mut h = U::<N>::splat(KEY_SEED);
            for c in &v[..nk] {
                h = ln::key_mix(h, U::from_array(*c));
            }
            let keys: [u32; N] = ((h & U::splat(p.mask)).cast::<u32>() + sr(kb)).to_array();
            core::ptr::copy_nonoverlapping(keys.as_ptr(), out.add((eb + t) as usize), n as usize);
            let g: [u32; N] = ((h >> U::splat(32)).cast::<u32>() & sr(!MARK_SAME)).to_array();
            core::ptr::copy_nonoverlapping(g.as_ptr(), tags.add(t as usize), n as usize);
            t += n;
        }
    }
    let mut f = Found::new();
    for t in lim.max(t0)..t1 {
        let h = ix_hash64(bb, far, p, pdir, t, &mut f);
        *out.add((eb + t) as usize) = kb.wrapping_add((h & p.mask) as u32);
        *tags.add(t as usize) = mark_tag(h);
    }
}

/// Rows `t0..t1` of an index's relation (rows in its block, no view): each one's key hash, masked, plus `kb`, at
/// `eb + t` of `out`, and its tag at `t` of `tags`, as `ix_key`'s.
pub(super) unsafe fn ix_keys_lanes<const N: usize>(bb: *const u8, far: *const u8, out: *mut u32, tags: *mut u32, p: &IxP, kb: u32, eb: u32, t0: u32, t1: u32)
where
    LaneCount<N>: SupportedLaneCount,
{
    let d = bb.wrapping_add(p.at as usize);
    let mut t = t0;
    while t < t1 {
        let n = (t1 - t).min(N as u32);
        // Lanes past the rows read the first one's: every read is of a row there is.
        let row = first::<N>(n).select(sr(p.from.wrapping_add(t)) + iota::<N>(), sr(p.from.wrapping_add(t)));
        let at = ln::rel_at(d, row, far);
        let mut h = U::splat(KEY_SEED);
        for i in 0..(p.ncols & !IX_LIVE).min(8) as usize {
            h = ln::key_mix(h, at.get(p.cols[i]));
        }
        let k: [u32; N] = ((h & U::splat(p.mask)).cast::<u32>() + sr(kb)).to_array();
        core::ptr::copy_nonoverlapping(k.as_ptr(), out.add((eb + t) as usize), n as usize);
        let g: [u32; N] = ((h >> U::splat(32)).cast::<u32>() & sr(!MARK_SAME)).to_array();
        core::ptr::copy_nonoverlapping(g.as_ptr(), tags.add(t as usize), n as usize);
        t += n;
    }
}
