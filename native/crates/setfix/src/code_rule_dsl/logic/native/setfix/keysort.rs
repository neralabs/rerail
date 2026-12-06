//! A chunk's keys put in order by packed integers and SIMD lanes (`sorted_slots`): a probe through a relation's sorted
//! runs (`class_site::Ordered`'s `Form::Runs`) searches a chunk's keys in its order's order, the keys sorted first.
//!
//! Sorted by a comparison of their columns in turn, each comparison a closure over the columns, the sort took 24 of
//! the 312 samples in those probes in the dead-code program (the planner's order for `flow0`, on an M3); sorted here,
//! 13 to 17 of 285 to 301.
//!
//! Each key's columns less their least, and its slot, are packed side by side in a u64 (as `runs::sort_keyed` packs a
//! run's rows), so the packed keys order as the keys do, ties by slot. A column whose high half varies (a `node_path`,
//! its base's atom above its steps) is packed as its two halves, each less its least. A column still too wide is
//! replaced by its values' ranks in the chunk, found by the same sort of that column alone. Keys already
//! in order (a chunk's bindings that arrive in the order's order) are taken as they are. Else blocks of 128 are sorted
//! in lanes: sixteen vectors of eight, a sorting network across the vectors (each lane's sixteen keys sorted), each
//! lane then a run of sixteen; the runs merged in pairs, without branches, until one.

use rerail_join_classes::CHUNK;
use rerail_simd::prelude::*;

/// Keys a block sorted in lanes holds: `ROWS` vectors of `LANES`.
const LANES: usize = 8;
const ROWS: usize = 16;
const BLOCK: usize = LANES * ROWS;

/// Below this many keys a sort of the packed keys as they are: the lanes' setup costs more than it saves.
const SMALL: usize = 32;

/// Columns a chunk's keys may have ranked in place of their values.
const RANKED: usize = 2;

/// Batcher's odd-even merge sort of `ROWS` inputs: its compare-exchanges, each `(lo, hi)`, in order.
const NET: [(u8, u8); 63] = net();

const fn net() -> [(u8, u8); 63] {
    let mut out = [(0u8, 0u8); 63];
    let n = ROWS;
    let mut at = 0;
    let mut p = 1;
    while p < n {
        let mut k = p;
        while k >= 1 {
            let mut j = k % p;
            while j + k < n {
                let mut i = 0;
                while i < k && i + j + k < n {
                    if (i + j) / (p * 2) == (i + j + k) / (p * 2) {
                        out[at] = ((i + j) as u8, (i + j + k) as u8);
                        at += 1;
                    }
                    i += 1;
                }
                j += 2 * k;
            }
            k /= 2;
        }
        p *= 2;
    }
    assert!(at == 63, "Batcher's network of sixteen has 63 compare-exchanges");
    out
}

/// A column packed as its two halves (`sorted_slots`): the high half's least, the low half's least, and the low half's
/// bits.
#[derive(Clone, Copy)]
struct Split {
    high: i64,
    low: i64,
    wl: u32,
}

/// A value's halves: the high one its bits from `HALF`, the low one under `LOW_MASK`.
const HALF: u32 = 32;
const LOW_MASK: i64 = 0xffff_ffff;

/// A column's span: its greatest value less its least.
fn column_span(col: &[i64]) -> u64 {
    let (l, h) = col.iter().fold((i64::MAX, i64::MIN), |(l, h), &v| (l.min(v), h.max(v)));
    h.wrapping_sub(l) as u64
}

/// The bits a span of `span` needs.
fn bits(span: u64) -> u32 {
    64 - span.leading_zeros()
}

/// The slots `0..n` of a chunk's keys (column `q` of slot `i` at `kv[q * CHUNK + i]`) in the order of their columns
/// `cols` in turn, ties by slot, into `by[..n]`; `false` (nothing done) where the packed keys need more than 63 bits.
pub(super) fn sorted_slots(kv: &[i64], cols: &[usize], n: usize, by: &mut [u16]) -> bool {
    debug_assert!(n <= CHUNK && by.len() >= n);
    if n == 0 {
        return true;
    }
    // Each column's least and greatest value, eight slots at a time, and its halves' (`Split`).
    let mut lo = [0i64; 8];
    let mut w = [0u32; 8];
    let mut split: [Option<Split>; 8] = [None; 8];
    if cols.len() > lo.len() {
        return false;
    }
    let ib = bits((n - 1) as u64);
    let mut total = ib;
    for (t, &q) in cols.iter().enumerate() {
        let col = &kv[q * CHUNK..q * CHUNK + n];
        let (mut l, mut h) = (i64x8::splat(i64::MAX), i64x8::splat(i64::MIN));
        let (mut hl, mut hh) = (l, h);
        let (mut ll, mut lh) = (l, h);
        let (high, low) = (i64x8::splat(HALF as i64), i64x8::splat(LOW_MASK));
        let mut lanes = col.chunks_exact(LANES);
        for c in &mut lanes {
            let v = i64x8::from_slice(c);
            l = l.simd_min(v);
            h = h.simd_max(v);
            let (a, b) = (v >> high, v & low);
            hl = hl.simd_min(a);
            hh = hh.simd_max(a);
            ll = ll.simd_min(b);
            lh = lh.simd_max(b);
        }
        let least = |x: i64x8| x.to_array().into_iter().min().unwrap_or(i64::MAX);
        let most = |x: i64x8| x.to_array().into_iter().max().unwrap_or(i64::MIN);
        let (mut l, mut h, mut hl, mut hh, mut ll, mut lh) = (least(l), most(h), least(hl), most(hh), least(ll), most(lh));
        for &v in lanes.remainder() {
            l = l.min(v);
            h = h.max(v);
            hl = hl.min(v >> HALF);
            hh = hh.max(v >> HALF);
            ll = ll.min(v & LOW_MASK);
            lh = lh.max(v & LOW_MASK);
        }
        lo[t] = l;
        w[t] = bits(h.wrapping_sub(l) as u64);
        // A value orders as its high half and then its low (`node_path`'s base atom above its steps): packed as two
        // fields where they take fewer bits than the value's span, which a varying high half puts past 32.
        let (wh, wl) = (bits(hh.wrapping_sub(hl) as u64), bits(lh.wrapping_sub(ll) as u64));
        if wh + wl < w[t] {
            split[t] = Some(Split { high: hl, low: ll, wl });
            w[t] = wh + wl;
        }
        total += w[t];
    }
    // Past 63 bits u64::MAX is no longer above every key (a block's padding): the widest columns each replaced by
    // its values' ranks in the chunk, which take no more bits than the slot does. (Hashed document keys needed it in
    // thousands of the dead-code program's chunks, before AD-017; a `node_path`'s whole value in under 64, before its
    // halves.)
    let mut ranked: Vec<i64> = if total > 63 { Vec::with_capacity(RANKED * n) } else { Vec::new() };
    let mut rank_of = [0usize; RANKED];
    let mut nranked = 0;
    while total > 63 {
        let t = (0..cols.len()).max_by_key(|&t| w[t]).unwrap_or(0);
        let whole = if split[t].is_some() { bits(column_span(&kv[cols[t] * CHUNK..cols[t] * CHUNK + n])) } else { w[t] };
        if nranked == RANKED || w[t] <= ib || whole + ib > 63 {
            return false;
        }
        ranked.resize((nranked + 1) * n, 0);
        let rw = rank(&kv[cols[t] * CHUNK..cols[t] * CHUNK + n], lo[t], ib, &mut ranked[nranked * n..]);
        total = total - w[t] + rw;
        (w[t], lo[t], split[t]) = (rw, 0, None);
        rank_of[nranked] = t;
        nranked += 1;
    }
    let mut src: [&[i64]; 8] = [&[]; 8];
    for (t, &q) in cols.iter().enumerate() {
        src[t] = &kv[q * CHUNK..q * CHUNK + n];
    }
    for (r, &t) in ranked.chunks_exact(n).zip(&rank_of[..nranked]) {
        src[t] = r;
    }
    // The packed keys: the columns less their least, the first highest, the slot lowest.
    let mut keys = [0u64; CHUNK];
    let mut shift = [0u32; 8];
    let mut at = ib;
    for t in (0..cols.len()).rev() {
        shift[t] = at;
        at += w[t];
    }
    let slots = u64x8::from_array([0, 1, 2, 3, 4, 5, 6, 7]);
    let full = n - n % LANES;
    for b in (0..full).step_by(LANES) {
        let mut k = slots + u64x8::splat(b as u64);
        for t in 0..cols.len() {
            if w[t] == 0 {
                continue;
            }
            let v = i64x8::from_slice(&src[t][b..b + LANES]);
            let v = match split[t] {
                None => v - i64x8::splat(lo[t]),
                Some(sp) => ((v >> i64x8::splat(HALF as i64)) - i64x8::splat(sp.high)) << i64x8::splat(i64::from(sp.wl)) | ((v & i64x8::splat(LOW_MASK)) - i64x8::splat(sp.low)),
            };
            k |= v.cast::<u64>() << u64x8::splat(u64::from(shift[t]));
        }
        k.copy_to_slice(&mut keys[b..b + LANES]);
    }
    for (i, key) in keys[full..n].iter_mut().enumerate() {
        let i = full + i;
        let mut k = i as u64;
        for t in 0..cols.len() {
            if w[t] > 0 {
                let v = src[t][i];
                let v = match split[t] {
                    None => v.wrapping_sub(lo[t]),
                    Some(sp) => ((v >> HALF) - sp.high) << sp.wl | ((v & LOW_MASK) - sp.low),
                };
                k |= (v as u64) << shift[t];
            }
        }
        *key = k;
    }
    let keys = &mut keys[..n];
    // In order as they came: the slots as they are.
    if !keys.windows(2).any(|p| p[0] > p[1]) {
        for (i, b) in by[..n].iter_mut().enumerate() {
            *b = i as u16;
        }
        return true;
    }
    if n < SMALL {
        keys.sort_unstable();
    } else {
        sort_lanes(keys);
    }
    let mask = (1u64 << ib) - 1;
    for (b, &k) in by[..n].iter_mut().zip(keys.iter()) {
        *b = (k & mask) as u16;
    }
    true
}

/// The dense ranks of `col`'s values (`lo` its least, `ib` the bits of a slot) into `out`, by a sort of its values
/// and slots packed; the bits the greatest rank takes.
fn rank(col: &[i64], lo: i64, ib: u32, out: &mut [i64]) -> u32 {
    let n = col.len();
    let mut keys = [0u64; CHUNK];
    let keys = &mut keys[..n];
    for (i, (k, &v)) in keys.iter_mut().zip(col).enumerate() {
        *k = (v.wrapping_sub(lo) as u64) << ib | i as u64;
    }
    if n < SMALL {
        keys.sort_unstable();
    } else {
        sort_lanes(keys);
    }
    let mask = (1u64 << ib) - 1;
    let (mut r, mut prev) = (0i64, keys[0] >> ib);
    for &k in keys.iter() {
        r += i64::from(k >> ib != prev);
        prev = k >> ib;
        out[(k & mask) as usize] = r;
    }
    bits(r as u64)
}

/// `keys` (at most `CHUNK`, each below u64::MAX) sorted: blocks of `BLOCK` sorted in lanes (the last padded with
/// u64::MAX), then their runs merged.
fn sort_lanes(keys: &mut [u64]) {
    let n = keys.len();
    let padded = n.div_ceil(BLOCK) * BLOCK;
    let (mut a, mut b) = ([u64::MAX; CHUNK], [u64::MAX; CHUNK]);
    a[..n].copy_from_slice(keys);
    // Each block: its sixteen vectors' lanes each sorted by the network, then each lane written out as a run.
    // On SME2 (512-bit svmin_u64/svmax_u64 + ZA 64-bit tile transpose) or AVX-512F (_mm512_min/max_epu64),
    // dispatch directly to hardware 512-bit sorting networks.
    if !rerail_ukl_lanes::wide_ops::try_sort_u64_blocks_16x8(&a[..padded], &mut b[..padded]) {
        for blk in (0..padded).step_by(BLOCK) {
            let mut v = [u64x8::splat(0); ROWS];
            for (r, x) in v.iter_mut().enumerate() {
                *x = u64x8::from_slice(&a[blk + r * LANES..blk + (r + 1) * LANES]);
            }
            for &(i, j) in NET.iter() {
                let (i, j) = (usize::from(i), usize::from(j));
                let (x, y) = (v[i], v[j]);
                v[i] = x.simd_min(y);
                v[j] = x.simd_max(y);
            }
            for (r, x) in v.iter().enumerate() {
                for (l, &k) in x.as_array().iter().enumerate() {
                    b[blk + l * ROWS + r] = k;
                }
            }
        }
    }
    // Runs of `ROWS` merged in pairs, back and forth between the two buffers, until one run.
    let mut run = ROWS;
    let (mut from, mut to) = (&mut b, &mut a);
    while run < padded {
        for at in (0..padded).step_by(2 * run) {
            let mid = (at + run).min(padded);
            let end = (at + 2 * run).min(padded);
            merge(&from[at..mid], &from[mid..end], &mut to[at..end]);
        }
        std::mem::swap(&mut from, &mut to);
        run *= 2;
    }
    keys.copy_from_slice(&from[..n]);
}

/// Sorted `x` and `y` merged into `out` (their lengths' sum), a key a step without a branch on the keys.
#[inline(always)]
fn merge(x: &[u64], y: &[u64], out: &mut [u64]) {
    let (mut i, mut j) = (0, 0);
    let mut o = 0;
    while i < x.len() && j < y.len() {
        let (a, b) = (x[i], y[j]);
        let take_y = b < a;
        out[o] = if take_y { b } else { a };
        i += usize::from(!take_y);
        j += usize::from(take_y);
        o += 1;
    }
    out[o..o + x.len() - i].copy_from_slice(&x[i..]);
    o += x.len() - i;
    out[o..].copy_from_slice(&y[j..]);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A chunk's slots in its keys' order, against a sort by comparison, at every size and spread a probe's chunk has:
    /// sorted, reversed, ties, wide and negative values, one column and three.
    #[test]
    fn slots_sort_as_their_keys_compare() {
        let mut seed = 0x9e3779b97f4a7c15u64;
        let mut rand = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for n in [0, 1, 2, 7, 8, 9, 31, 32, 33, 127, 128, 129, 300, 640, 1000, 1024] {
            for (ncols, spread, shape) in [(1, 1 << 40, 0), (3, 1 << 30, 0), (2, 1 << 50, 0), (3, 1 << 25, 3), (2, 0, 4), (3, 0, 4), (1, 0, 5), (2, 0, 5), (2, 1000, 0), (2, 3, 0), (3, 50, 0), (2, 1 << 20, 1), (2, 1 << 20, 2), (1, 1, 0)] {
                let mut kv = vec![0i64; 3 * CHUNK];
                for q in 0..ncols {
                    for i in 0..n {
                        kv[q * CHUNK + i] = match shape {
                            1 => i as i64 * 7 - 500,
                            2 => (n - i) as i64 * 3,
                            3 => ((rand() % 40) as i64) << 30,
                            4 => ((rand() % 300_000) as i64 + 100_000) << 32 | (rand() % 4) as i64,
                            5 => -(((rand() % 300) as i64) << 32 | (rand() % 70_000) as i64),
                            _ => (rand() % spread) as i64 - (spread / 2) as i64,
                        };
                    }
                }
                let cols: Vec<usize> = (0..ncols).rev().collect();
                let mut by = [0u16; CHUNK];
                assert!(sorted_slots(&kv, &cols, n, &mut by), "{n} {ncols} {spread}");
                let mut want: Vec<u16> = (0..n as u16).collect();
                want.sort_by(|&a, &b| cols.iter().map(|&q| kv[q * CHUNK + a as usize].cmp(&kv[q * CHUNK + b as usize])).find(|o| o.is_ne()).unwrap_or(a.cmp(&b)));
                assert_eq!(&by[..n], &want[..], "{n} keys, {ncols} columns, spread {spread}, shape {shape}");
            }
        }
    }

    /// Keys whose packed form needs more than 63 bits are left to the caller.
    #[test]
    fn keys_past_63_bits_are_refused() {
        let mut kv = vec![0i64; 2 * CHUNK];
        kv[0] = i64::MIN;
        kv[1] = i64::MAX;
        let mut by = [0u16; CHUNK];
        assert!(!sorted_slots(&kv, &[0], 2, &mut by));
    }
}
