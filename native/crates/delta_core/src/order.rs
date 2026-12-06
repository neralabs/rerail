//! A sorted order's search, written once (t56 step 3): the ids of a relation sorted by some of its columns, and beside
//! them, in the relation's block (`relation::Relation::try_add_order`, decision 0478 step 5b), the leading value of
//! every `FENCE`th id (`fences`), and each id's 8-bit print of its whole key (`prints`, an order probed by whole keys). The set engine's runs
//! (`setfix::runs::Run`) and the batch's relations (`facts::vtab::Relation`) both search their orders here.
//!
//! A probe by a whole key reads the fences, then the span's prints, eight a word, and then only the rows
//! whose print is the key's: about one row read a probe, where a bisection read about eight, each a decode of the
//! row's sealed chunk.

use core::cmp::Ordering;

/// Ids between fences.
pub const FENCE: usize = 64;
/// The widest span `within` reads by its prints (four fences, 32 words of prints); a wider one is bisected.
pub const PRINTED_SPAN_MOST: usize = 4 * FENCE;

/// A print's hash: its seed, and the multiplier each value is mixed in by (the device's prints too).
pub const PRINT_SEED: u64 = 0x2545_F491_4F6C_DD1D;
pub const PRINT_MUL: u64 = 0xD6E8_FEB8_6659_FD93;

/// A key's print: 8 bits of a hash of its values in order.
#[inline]
pub fn print_vals(vals: impl Iterator<Item = i64>) -> u8 {
    let h = vals.fold(PRINT_SEED, |h, v| (h ^ v as u64).wrapping_mul(PRINT_MUL));
    (h >> 56) as u8
}

/// A whole key's print (its values in the order's column order), as its rows' are.
#[inline]
pub fn print_of_key(key: &[i64]) -> u8 {
    print_vals(key.iter().copied())
}

/// Each byte of `w` equal to `b`, as its top bit (the lowest set bit marks the first exactly).
#[inline]
fn bytes_eq(w: u64, b: u8) -> u64 {
    let x = w ^ (b as u64 * 0x0101_0101_0101_0101);
    x.wrapping_sub(0x0101_0101_0101_0101) & !x & 0x8080_8080_8080_8080
}

/// The word of `prints` at `at` (bytes past `to` read as `pad`): eight prints a word.
#[inline]
fn word(prints: &[u8], at: usize, to: usize, pad: u8) -> u64 {
    if at + 8 <= to {
        return u64::from_le_bytes(prints[at..at + 8].try_into().expect("eight prints"));
    }
    let mut b = [pad; 8];
    // Eight prints into a register.
    b[..to - at].copy_from_slice(&prints[at..to]);
    u64::from_le_bytes(b)
}

/// The first position in `from..to` whose print is `p` (`eq`) or is not (`!eq`); `to` if none.
/// Uses NEON 16-byte `vceqq_u8` + `vshrn_n_u16` on aarch64, AVX2 32-byte / SSE2 16-byte on x86_64,
/// and 8-byte SWAR for short tails.
#[inline]
fn first_print(prints: &[u8], from: usize, to: usize, p: u8, eq: bool) -> usize {
    let mut at = from;
    #[cfg(target_arch = "aarch64")]
    {
        use core::arch::aarch64::{
            vceqq_u8, vdupq_n_u8, vget_lane_u64, vld1q_u8, vmvnq_u8, vreinterpret_u64_u8, vreinterpretq_u16_u8,
            vshrn_n_u16,
        };
        // SAFETY: NEON is mandatory on all AArch64 targets, and `at + 16 <= to <= prints.len()`.
        unsafe {
            let vp = vdupq_n_u8(p);
            while at + 16 <= to {
                let v = vld1q_u8(prints.as_ptr().add(at));
                let cmp = vceqq_u8(v, vp);
                let cmp = if eq { cmp } else { vmvnq_u8(cmp) };
                // Pack 16 comparison bytes (0x00 / 0xff) into 16 4-bit nibbles in one u64 (`vshrn_n_u16`).
                let nibbles = vget_lane_u64::<0>(vreinterpret_u64_u8(vshrn_n_u16::<4>(vreinterpretq_u16_u8(cmp))));
                if nibbles != 0 {
                    return at + (nibbles.trailing_zeros() as usize >> 2);
                }
                at += 16;
            }
        }
    }
    #[cfg(target_arch = "x86_64")]
    {
        if to - at >= 64 && crate::col::cpu::has_avx512() {
            #[target_feature(enable = "avx512f,avx512bw")]
            unsafe fn find_avx512(prints: &[u8], mut at: usize, to: usize, p: u8, eq: bool) -> (usize, bool) {
                use core::arch::x86_64::*;
                unsafe {
                    let needle = _mm512_set1_epi8(p as i8);
                    while at + 64 <= to {
                        let v = _mm512_loadu_si512(prints.as_ptr().add(at).cast());
                        let m = _mm512_cmpeq_epi8_mask(v, needle);
                        let hit = if eq { m } else { !m };
                        if hit != 0 {
                            return (at + hit.trailing_zeros() as usize, true);
                        }
                        at += 64;
                    }
                    (at, false)
                }
            }
            let (pos, found) = unsafe { find_avx512(prints, at, to, p, eq) };
            if found {
                return pos;
            }
            at = pos;
        }
        if to - at >= 32 && crate::col::cpu::has_avx2() {
            #[target_feature(enable = "avx2")]
            unsafe fn find_avx2(prints: &[u8], mut at: usize, to: usize, p: u8, eq: bool) -> (usize, bool) {
                use core::arch::x86_64::*;
                unsafe {
                    let needle = _mm256_set1_epi8(p as i8);
                    while at + 32 <= to {
                        let v = _mm256_loadu_si256(prints.as_ptr().add(at).cast());
                        let m = _mm256_movemask_epi8(_mm256_cmpeq_epi8(v, needle)) as u32;
                        let hit = if eq { m } else { !m };
                        if hit != 0 {
                            return (at + hit.trailing_zeros() as usize, true);
                        }
                        at += 32;
                    }
                    (at, false)
                }
            }
            let (pos, found) = unsafe { find_avx2(prints, at, to, p, eq) };
            if found {
                return pos;
            }
            at = pos;
        }
    }
    #[cfg(target_arch = "x86_64")]
    {
        use core::arch::x86_64::{_mm_cmpeq_epi8, _mm_loadu_si128, _mm_movemask_epi8, _mm_set1_epi8};
        // SAFETY: SSE2 is mandatory on all x86_64 targets, and `at + 16 <= to <= prints.len()`.
        unsafe {
            let vp = _mm_set1_epi8(p as i8);
            while at + 16 <= to {
                let v = _mm_loadu_si128(prints.as_ptr().add(at).cast());
                let raw = _mm_movemask_epi8(_mm_cmpeq_epi8(v, vp)) as u32;
                let m = if eq { raw } else { (!raw) & 0xffff };
                if m != 0 {
                    return at + m.trailing_zeros() as usize;
                }
                at += 16;
            }
        }
    }
    while at < to {
        let w = word(prints, at, to, if eq { !p } else { p });
        let m = if eq { bytes_eq(w, p) } else { !bytes_eq(w, p) & 0x8080_8080_8080_8080 };
        if m != 0 {
            return (at + (m.trailing_zeros() / 8) as usize).min(to);
        }
        at += 8;
    }
    to
}

/// The span of positions `lo..hi` whose ids hold the whole key printed `p` (`is_key` reads a position's row): the
/// first print `p` that is the key starts it, and it ends at the last such before the prints stop being `p`. A
/// key's ids are next to each other in the order, so only prints equal by chance (one in 256) are read besides
/// the span's ends.
#[inline]
pub fn print_span(prints: &[u8], lo: usize, hi: usize, p: u8, is_key: impl Fn(usize) -> bool) -> (usize, usize) {
    let mut at = lo;
    let s = loop {
        let q = first_print(prints, at, hi, p, true);
        if q >= hi {
            return (hi, hi);
        }
        if is_key(q) {
            break q;
        }
        at = q + 1;
    };
    let mut e = first_print(prints, s + 1, hi, p, false);
    while e > s + 1 && !is_key(e - 1) {
        e -= 1;
    }
    (s, e)
}

/// The first position of `v` (partitioned: `less` holds before it, not from it) not `less`: a galloping search from
/// `start`, forward or back, so its cost grows with the distance from `start`, not with `v`'s length.
#[inline]
pub fn gallop<T>(v: &[T], start: usize, less: impl Fn(&T) -> bool) -> usize {
    let n = v.len();
    let start = start.min(n);
    if start < n && less(&v[start]) {
        // Forward: the first not `less` is past `start`.
        let mut step = 1;
        let mut lo = start + 1;
        while lo + step <= n && less(&v[lo + step - 1]) {
            lo += step;
            step *= 2;
        }
        let hi = (lo + step).min(n);
        lo + v[lo..hi].partition_point(|x| less(x))
    } else {
        // Back: the first not `less` is at or before `start`.
        let mut step = 1;
        let mut hi = start;
        while hi >= step && !less(&v[hi - step]) {
            hi -= step;
            step *= 2;
        }
        let lo = hi.saturating_sub(step);
        lo + v[lo..hi].partition_point(|x| less(x))
    }
}

/// The first position in `lo..hi` where `less` stops holding (it holds before it, not from it).
#[inline]
pub fn split_at_pos(mut lo: usize, mut hi: usize, less: impl Fn(usize) -> bool) -> usize {
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if less(mid) { lo = mid + 1 } else { hi = mid }
    }
    lo
}

/// Branchless lower-bound (`first i where v[i] >= target`) on sorted `&[i64]`: compiles to `cmp` +
/// conditional select (`csel`/`cmov`) eliminating ~7.5 branch mispredictions per probe over large
/// fence tables (`fence_span`, `Run::find_at`).
#[inline]
pub fn lower_bound_i64(v: &[i64], target: i64) -> usize {
    let mut len = v.len();
    if len == 0 {
        return 0;
    }
    let mut base = 0usize;
    let ptr = v.as_ptr();
    while len > 1 {
        let half = len >> 1;
        let mid = base + half;
        // SAFETY: `mid < base + len <= v.len()`.
        let less = unsafe { *ptr.add(mid) < target };
        base = if less { mid } else { base };
        len -= half;
    }
    // SAFETY: `base < v.len()`.
    base + usize::from(unsafe { *ptr.add(base) < target })
}

/// Branchless upper-bound (`first i where v[i] > target`) on sorted `&[i64]`.
#[inline]
pub fn upper_bound_i64(v: &[i64], target: i64) -> usize {
    let mut len = v.len();
    if len == 0 {
        return 0;
    }
    let mut base = 0usize;
    let ptr = v.as_ptr();
    while len > 1 {
        let half = len >> 1;
        let mid = base + half;
        let le = unsafe { *ptr.add(mid) <= target };
        base = if le { mid } else { base };
        len -= half;
    }
    base + usize::from(unsafe { *ptr.add(base) <= target })
}

/// Branchless galloping lower-bound (`first i where v[i] >= target`) from `start`: when the target
/// is near `start` (sorted probe batches), reads only `O(log d)` nearby fences; when far (random
/// hash-led probes), falls back immediately to branchless `lower_bound_i64` without mispredictions.
#[inline]
pub fn gallop_i64(v: &[i64], start: usize, target: i64) -> usize {
    let n = v.len();
    if n == 0 {
        return 0;
    }
    let start = start.min(n);
    if start < n && v[start] < target {
        let mut step = 1usize;
        let mut lo = start + 1;
        while lo + step <= n && v[lo + step - 1] < target {
            lo += step;
            step <<= 1;
            if step >= 64 {
                return lo + lower_bound_i64(&v[lo..], target);
            }
        }
        let hi = (lo + step).min(n);
        lo + lower_bound_i64(&v[lo..hi], target)
    } else {
        let mut step = 1usize;
        let mut hi = start;
        while hi >= step && v[hi - step] >= target {
            hi -= step;
            step <<= 1;
            if step >= 64 {
                return lower_bound_i64(&v[..hi], target);
            }
        }
        let lo = hi.saturating_sub(step);
        lo + lower_bound_i64(&v[lo..hi], target)
    }
}

/// The positions of an order of `n` ids that hold leading value `lead`, by its fences: from the block before the
/// first fence at or past it, to the block of the first fence past it. An order that keeps no fences: all of them.
#[inline]
pub fn fence_span(fences: &[i64], n: usize, lead: i64) -> (usize, usize) {
    if fences.is_empty() {
        return (0, n);
    }
    let a = lower_bound_i64(fences, lead);
    // Most keys (and 100% of hashed orders) span 0 or 1 fence: skip a full second search in 1 compare.
    let b = if a >= fences.len() || fences[a] != lead {
        a
    } else if a + 1 >= fences.len() || fences[a + 1] != lead {
        a + 1
    } else {
        a + 2 + upper_bound_i64(&fences[a + 2..], lead)
    };
    (a.saturating_sub(1) * FENCE, (b * FENCE).min(n))
}

/// The positions of an order of `n` ids whose rows hold `key` on the order's first `key.len()` columns (`key` not
/// empty): `cmp(i, m)` compares position `i`'s row on the order's first `m` columns with `key[..m]`. The span by the
/// fences; within it, `within`'s.
#[inline]
pub fn find(n: usize, fences: &[i64], prints: &[u8], printed: usize, key: &[i64], cmp: impl Fn(usize, usize) -> Ordering) -> (usize, usize) {
    let (lo, hi) = fence_span(fences, n, key[0]);
    within(lo, hi, prints, printed, key, cmp)
}

/// The positions in `lo..hi` (a span the key's rows lie in) whose rows hold `key`. Where the order prints its first
/// `printed` columns (`prints`, a print a position) and the key holds them, the span of their print is found by the
/// prints, eight a word, reading only the rows whose print is the key's (`print_span`); a longer key is then bisected
/// within that span alone. Else the span is bisected. Bisection reads a row a step, a sealed chunk's decode: the prints
/// leave one row read where there were about seven (t56 step 7 C). A span past `PRINTED_SPAN_MOST` positions is bisected
/// instead: the prints are read a word a step through the whole span, and an order whose leading column holds few
/// values (a chain led by a two-valued `kind`) left each probe a span of most of the relation, its prints read whole
/// (120,798 probes at 9 µs each, `import_last` on the data layer, 2026-12-02; 849 ms of `import_last`'s 1,061 on
/// `idc_tree_new`), where a bisection reads about 34 rows.
#[inline]
pub fn within(lo: usize, hi: usize, prints: &[u8], printed: usize, key: &[i64], cmp: impl Fn(usize, usize) -> Ordering) -> (usize, usize) {
    let m = key.len();
    let (lo, hi) = if !prints.is_empty() && printed > 0 && m >= printed && hi - lo <= PRINTED_SPAN_MOST {
        let (s, e) = print_span(prints, lo, hi, print_of_key(&key[..printed]), |i| cmp(i, printed).is_eq());
        if m == printed || s == e {
            return (s, e);
        }
        (s, e)
    } else {
        (lo, hi)
    };
    let s = split_at_pos(lo, hi, |i| cmp(i, m) == Ordering::Less);
    let e = split_at_pos(s, hi, |i| cmp(i, m) == Ordering::Equal);
    (s, e)
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::vec::Vec;

    /// An order led by a column of two values: a key's span by the fences is half the order. `within` finds the key's
    /// rows there by bisection, reading a few rows (two a halving), not by the prints of the whole span (made all
    /// the key's, a scan of them reads every row before it); and over a span of a fence by the prints, reading the
    /// key's rows alone. The rows found are the same either way.
    #[test]
    fn a_wide_span_is_bisected_and_a_narrow_one_read_by_its_prints() {
        // Rows (lead, a, b) sorted: lead 0 or 1, 20,000 rows each, every (a, b) twice.
        let rows: Vec<[i64; 3]> = (0..2).flat_map(|l| (0..20_000i64).map(move |i| [l, i / 2, i / 2 * 7])).collect();
        let prints: Vec<u8> = rows.iter().map(|r| print_vals(r.iter().copied())).collect();
        let reads = std::cell::Cell::new(0usize);
        let cmp = |key: [i64; 3]| {
            let reads = &reads;
            let rows = &rows;
            move |i: usize, m: usize| { reads.set(reads.get() + 1); rows[i][..m].cmp(&key[..m]) }
        };
        let key = [1i64, 9_000, 63_000];
        let fences: Vec<i64> = rows.iter().step_by(FENCE).map(|r| r[0]).collect();
        let (lo, hi) = fence_span(&fences, rows.len(), key[0]);
        assert!(hi - lo > PRINTED_SPAN_MOST, "a wide span: {lo}..{hi}");
        // Every print the key's (prints equal by chance, as any may be): a scan of them reads each row to the key's.
        let same = std::vec![print_of_key(&key); rows.len()];
        let found = within(lo, hi, &same, 3, &key, cmp(key));
        assert_eq!(found, (20_000 + 18_000, 20_000 + 18_002), "the key's two rows");
        assert!(reads.get() <= 2 * 64, "bisected: {} rows read", reads.get());
        // A narrow span, a fence about the key's rows: by the prints.
        reads.set(0);
        let near = within(found.0 - 30, found.0 + 30, &prints, 3, &key, cmp(key));
        assert_eq!(near, found, "the same rows by the prints");
        assert!(reads.get() <= 8, "by the prints, the key's rows read: {}", reads.get());
    }
}
