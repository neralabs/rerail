//! Sorting for freeze and pack: a least-significant-digit radix sort of 64-bit keys, with 32-bit ids alongside.
//!
//! A canonical order compares rows column by column. Freeze packs a row's order key into one `u64` instead: each
//! column's value less the column's minimum, in the bits its range needs, the first column highest. The packed
//! keys sort as the rows do, and equal keys are equal rows. A radix sort of them reads and writes each key a few
//! times (one pass per 11 bits the keys use) and compares nothing: no branch on the data and no comparator call.
//!
//! A large sort runs on every thread: one pass by its top bits splits the keys into buckets of about `BUCKET`
//! keys (in parallel, by pieces), and each bucket is then sorted by the rest of its bits on its own, in cache.

/// Bits a digit takes: 2,048 buckets a pass, so a pass's counts stay in L1.
const DIGIT: u32 = 11;
const BUCKETS: usize = 1 << DIGIT;
/// Keys at most sorted by insertion.
const INSERTION: usize = 64;
/// Keys a sort takes before it runs in parallel.
const PAR_MIN: usize = 1 << 18;
/// Keys a piece of the parallel split reads.
const PIECE: usize = 1 << 16;
/// Keys a bucket of the parallel split holds, about: a bucket's sort stays in a core's cache.
const BUCKET: usize = 1 << 15;

/// Sorts `keys`, with `ids` moved alongside, by their low `bits` bits, stably. `tk` and `ti` are room for as many
/// keys and ids. `par`: many keys split over the host's cores (`split_par`); else every pass on this thread (a kept
/// put's, off the run's path: the split took about 3x the cycles for 1.3-1.6x the wall).
pub fn radix_pairs(keys: &mut [u64], ids: &mut [u32], bits: u32, tk: &mut [u64], ti: &mut [u32], par: bool) {
    let n = keys.len();
    assert!(ids.len() == n && tk.len() >= n && ti.len() >= n);
    // Many keys (the parallel split's) in ascending runs (a descent at most every `RUN` keys) and of few values
    // beside their count: one pass by the whole key, whose moves follow the runs (`count_pairs`). Keys at random, or
    // in short runs, scatter over its table, and sort as fast by digits; fewer keys sort as fast by two passes in
    // cache (kept_lab_sort on m3: 680K keys of 18 bits in runs of about 16 to 40, 2.5-3.0 ns a key against 6.0;
    // 200K, none faster).
    if n >= PAR_MIN && bits > DIGIT && bits <= COUNT_BITS && (1usize << bits) <= 2 * n {
        let descents = keys.windows(2).fold(0usize, |d, w| d + usize::from(w[1] < w[0]));
        if descents * RUN <= n {
            return count_pairs(keys, ids, bits, tk, ti);
        }
    }
    if par && n >= PAR_MIN && bits > DIGIT {
        return split_par(keys, ids, bits, &mut tk[..n], &mut ti[..n]);
    }
    let passes = bits.div_ceil(DIGIT) as usize;
    if n < 2 || passes == 0 {
        return;
    }
    // A few keys: a stable insertion sort, where a radix pass's counts (2,048 a digit, set and summed) cost more than
    // the keys.
    if n <= INSERTION {
        let mask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
        for i in 1..n {
            let (k, id) = (keys[i], ids[i]);
            let mut j = i;
            while j > 0 && keys[j - 1] & mask > k & mask {
                keys[j] = keys[j - 1];
                ids[j] = ids[j - 1];
                j -= 1;
            }
            keys[j] = k;
            ids[j] = id;
        }
        return;
    }
    // The passes' bits shared evenly (18 bits: two passes of 9, not 11 and 7): as many passes, but a pass scatters
    // its keys and ids to as few buckets as they allow, each bucket's next line kept in cache.
    let digit = bits.div_ceil(passes as u32);
    let buckets = 1usize << digit;
    // Every pass's counts in one read of the keys (on the stack: 48 KB at most), pass `p`'s at `[p * buckets..]`,
    // only the passes' own set.
    let mut all = [const { core::mem::MaybeUninit::<u32>::uninit() }; BUCKETS * 64usize.div_ceil(DIGIT as usize)];
    let used = &mut all[..passes * buckets];
    used.fill(core::mem::MaybeUninit::new(0));
    // SAFETY: every count of `used` was set just now.
    let counts = unsafe { &mut *(core::ptr::from_mut(used) as *mut [u32]) };
    for &k in keys.iter() {
        for p in 0..passes {
            counts[p * buckets + (((k >> (p as u32 * digit)) as usize) & (buckets - 1))] += 1;
        }
    }
    let (mut sk, mut si, mut dk, mut di) = (&mut keys[..], &mut ids[..], &mut tk[..n], &mut ti[..n]);
    let mut swapped = false;
    for (p, c) in counts.chunks_exact_mut(buckets).enumerate() {
        // A pass whose digit is the same for every key moves nothing.
        if c.iter().any(|&x| x as usize == n) {
            continue;
        }
        let mut at = 0u32;
        for x in c.iter_mut() {
            let here = *x;
            *x = at;
            at += here;
        }
        let shift = p as u32 * digit;
        for (&k, &id) in sk.iter().zip(si.iter()) {
            let b = ((k >> shift) as usize) & (buckets - 1);
            let to = c[b] as usize;
            c[b] += 1;
            dk[to] = k;
            di[to] = id;
        }
        std::mem::swap(&mut sk, &mut dk);
        std::mem::swap(&mut si, &mut di);
        swapped = !swapped;
    }
    if swapped {
        // The sorted run is in the room: copy it home.
        dk.copy_from_slice(sk); // copy: not block data (the sort's own room, its run moved back home)
        di.copy_from_slice(si);
    }
}

/// Sorts `keys` stably by their low `bits` bits alone, the bits above moving with them (a row packed a word, its
/// sort column lowest: `packed::sorted_columns`): keys only, no ids. One counting pass where those bits' values are
/// few beside the keys (`count_pairs`'s test; the counts on this thread's scratch), else a pass a digit, the bits
/// shared evenly over passes as `radix_pairs` shares them. `tk` is room for as many keys. Returns whichever of the
/// two holds the keys sorted (no copy home).
pub fn radix_keys<'a>(keys: &'a mut [u64], bits: u32, tk: &'a mut [u64]) -> &'a mut [u64] {
    let n = keys.len();
    if n < 2 || bits == 0 {
        return keys;
    }
    let mask = if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 };
    if n <= INSERTION {
        for i in 1..n {
            let k = keys[i];
            let mut j = i;
            while j > 0 && keys[j - 1] & mask > k & mask {
                keys[j] = keys[j - 1];
                j -= 1;
            }
            keys[j] = k;
        }
        return keys;
    }
    let tk = &mut tk[..n];
    if bits <= COUNT_BITS && (1usize << bits) <= 2 * n {
        crate::scratch::with(|s| {
            let at: &mut [u32] = s.take(1 << bits);
            at.fill(0);
            for &k in keys.iter() {
                at[(k & mask) as usize] += 1;
            }
            let mut sum = 0u32;
            for x in at.iter_mut() {
                (*x, sum) = (sum, sum + *x);
            }
            for &k in keys.iter() {
                let to = &mut at[(k & mask) as usize];
                tk[*to as usize] = k;
                *to += 1;
            }
        });
        return tk;
    }
    let passes = bits.div_ceil(DIGIT) as usize;
    let digit = bits.div_ceil(passes as u32);
    let buckets = 1usize << digit;
    let mut all = [const { core::mem::MaybeUninit::<u32>::uninit() }; BUCKETS * 64usize.div_ceil(DIGIT as usize)];
    let used = &mut all[..passes * buckets];
    used.fill(core::mem::MaybeUninit::new(0));
    // SAFETY: every count of `used` was set just now.
    let counts = unsafe { &mut *(core::ptr::from_mut(used) as *mut [u32]) };
    let digit_of = |k: u64, p: usize| (((k & mask) >> (p as u32 * digit)) as usize) & (buckets - 1);
    for &k in keys.iter() {
        for p in 0..passes {
            counts[p * buckets + digit_of(k, p)] += 1;
        }
    }
    let (mut sk, mut dk) = (keys, tk);
    for (p, c) in counts.chunks_exact_mut(buckets).enumerate() {
        // A pass whose digit is the same for every key moves nothing.
        if c.iter().any(|&x| x as usize == n) {
            continue;
        }
        let mut at = 0u32;
        for x in c.iter_mut() {
            (*x, at) = (at, at + *x);
        }
        for &k in sk.iter() {
            let b = digit_of(k, p);
            dk[c[b] as usize] = k;
            c[b] += 1;
        }
        std::mem::swap(&mut sk, &mut dk);
    }
    sk
}

/// Merges runs of `keys` (`ends`: each run's end, the last `keys.len()`), each sorted, with `ids` moved alongside,
/// into one sorted run, stably: a key equal to another's keeps its run's place before later runs'. Merged in pairs, a
/// pass over every key a round (`ends.len()` runs take its logarithm's rounds), between the keys and ids and `tk`
/// and `ti` (room for as many). Returns whichever holds the keys merged; the ids merged are in `ids`.
pub fn merge_runs<'a>(keys: &'a mut [u64], ids: &mut [u32], ends: &[u32], tk: &'a mut [u64], ti: &mut [u32]) -> &'a mut [u64] {
    let n = keys.len();
    debug_assert_eq!(ends.last().map_or(0, |&e| e as usize), n, "the runs end at the last key");
    let (tk, ti) = (&mut tk[..n], &mut ti[..n]);
    let mut bounds: Vec<usize> = std::iter::once(0).chain(ends.iter().map(|&e| e as usize)).collect();
    let (mut sk, mut dk): (&'a mut [u64], &'a mut [u64]) = (keys, tk);
    let (mut si, mut di): (&mut [u32], &mut [u32]) = (ids, ti);
    let mut swapped = false;
    while bounds.len() > 2 {
        let mut next = Vec::with_capacity(bounds.len() / 2 + 2);
        next.push(0);
        let mut r = 0;
        while r + 1 < bounds.len() {
            let (lo, mid) = (bounds[r], bounds[r + 1]);
            let hi = bounds.get(r + 2).copied().unwrap_or(mid);
            let (mut i, mut j, mut o) = (lo, mid, lo);
            while i < mid && j < hi {
                // The right run's key first only where it is less: equal keys keep the left run's first.
                let right = sk[j] < sk[i];
                let at = if right { j } else { i };
                (dk[o], di[o]) = (sk[at], si[at]);
                (i, j) = if right { (i, j + 1) } else { (i + 1, j) };
                o += 1;
            }
            dk[o..o + mid - i].copy_from_slice(&sk[i..mid]);
            di[o..o + mid - i].copy_from_slice(&si[i..mid]);
            o += mid - i;
            dk[o..hi].copy_from_slice(&sk[j..hi]);
            di[o..hi].copy_from_slice(&si[j..hi]);
            next.push(hi);
            r += 2;
        }
        bounds = next;
        std::mem::swap(&mut sk, &mut dk);
        std::mem::swap(&mut si, &mut di);
        swapped = !swapped;
    }
    if swapped {
        // The ids merged are in the room: copy them home (the keys are returned where they lie).
        di.copy_from_slice(si); // copy: not block data (the merge's own room, its ids moved back home)
    }
    sk
}

/// Key bits a counting sort (`count_pairs`) takes at most: a table of 2^20 counts, 4 MB.
const COUNT_BITS: u32 = 20;
/// Keys a run in order holds at least, on average, for a counting sort (`count_pairs`).
const RUN: usize = 16;

/// `radix_pairs` in one pass, by the whole key, where the keys' values are few beside the keys (at most twice as
/// many): a count a value, their offsets, then each key and id moved to its key's place, stably. Keys that lie in
/// ascending runs (a relation's rows as derived) move in runs: a run's go to consecutive places. The counts lie in
/// this thread's scratch, set to zero once a sort (a kept put's sort keeps its pages from put to put,
/// `scratch::holding`): a fresh table from the heap was its megabytes faulted in at each sort.
fn count_pairs(keys: &mut [u64], ids: &mut [u32], bits: u32, tk: &mut [u64], ti: &mut [u32]) {
    let n = keys.len();
    crate::scratch::with(|s| {
        let at: &mut [u32] = s.take(1 << bits);
        at.fill(0);
        for &k in keys.iter() {
            at[k as usize] += 1;
        }
        let mut sum = 0u32;
        for x in at.iter_mut() {
            let here = *x;
            *x = sum;
            sum += here;
        }
        for (&k, &id) in keys.iter().zip(ids.iter()) {
            let to = &mut at[k as usize];
            tk[*to as usize] = k;
            ti[*to as usize] = id;
            *to += 1;
        }
    });
    // copy: not block data (the sort's own room, its keys and ids moved back home)
    keys.copy_from_slice(&tk[..n]);
    ids.copy_from_slice(&ti[..n]);
}

/// A pointer written through by several threads, at places no two of them share.
#[derive(Clone, Copy)]
struct Shared<T>(*mut T);
// SAFETY: every write through it is to a place one thread owns (the split's offsets are disjoint).
unsafe impl<T> Send for Shared<T> {}
unsafe impl<T> Sync for Shared<T> {}

/// A large sort on every thread. The top `tb` bits (enough for buckets of about `BUCKET` keys, at most a digit)
/// split the keys into `tk`, stably: each piece counts its top digits, the offsets run bucket by bucket and within
/// a bucket piece by piece, then each piece moves its keys to its offsets. Each bucket, its keys equal in the top
/// bits, is then sorted by the rest on its own (its place in `keys` the room) and copied home. When the low bits
/// are a whole number of digits, this is as many passes as one thread's sort; else one more.
fn split_par(keys: &mut [u64], ids: &mut [u32], bits: u32, tk: &mut [u64], ti: &mut [u32]) {
    use rayon::prelude::*;
    let n = keys.len();
    let want = (n / BUCKET).max(2).ilog2().min(DIGIT);
    // The low bits a whole number of digits, when that leaves the top between `want` bits and a digit.
    let low = ((bits - want) / DIGIT) * DIGIT;
    let low = if bits - low > DIGIT { bits - want } else { low };
    let nb = 1usize << (bits - low);
    let top = |k: u64| ((k >> low) as usize) & (nb - 1);
    let pieces = n.div_ceil(PIECE);
    let mut hist = vec![0u32; pieces * nb];
    rerail_context::on_cores(|| {
        hist.par_chunks_mut(nb).zip(keys.par_chunks(PIECE)).for_each(|(h, ks)| {
            for &k in ks {
                h[top(k)] += 1;
            }
        })
    });
    let mut starts = Vec::with_capacity(nb + 1);
    let mut at = 0u32;
    for b in 0..nb {
        starts.push(at as usize);
        for q in 0..pieces {
            let x = hist[q * nb + b];
            hist[q * nb + b] = at;
            at += x;
        }
    }
    starts.push(n);
    let (kp, ip) = (Shared(tk.as_mut_ptr()), Shared(ti.as_mut_ptr()));
    rerail_context::on_cores(|| {
        hist.par_chunks_mut(nb).zip(keys.par_chunks(PIECE).zip(ids.par_chunks(PIECE))).for_each(|(h, (ks, is))| {
            for (&k, &id) in ks.iter().zip(is) {
                let b = top(k);
                let to = h[b] as usize;
                h[b] += 1;
                // SAFETY: `to` is below `n` and this piece's alone (the offsets above).
                unsafe {
                    *{ kp }.0.add(to) = k;
                    *{ ip }.0.add(to) = id;
                }
            }
        })
    });
    // Each bucket by its low bits, with its place in `keys` as room, then home.
    type Part<'a> = (&'a mut [u64], &'a mut [u32], &'a mut [u64], &'a mut [u32]);
    let mut parts: Vec<Part> = Vec::with_capacity(nb);
    let (mut k, mut i, mut rk, mut ri) = (&mut keys[..], &mut ids[..], &mut tk[..], &mut ti[..]);
    for w in starts.windows(2) {
        let len = w[1] - w[0];
        let (a, b) = std::mem::take(&mut k).split_at_mut(len);
        let (c, d) = std::mem::take(&mut i).split_at_mut(len);
        let (e, f) = std::mem::take(&mut rk).split_at_mut(len);
        let (g, h) = std::mem::take(&mut ri).split_at_mut(len);
        parts.push((a, c, e, g));
        (k, i, rk, ri) = (b, d, f, h);
    }
    rerail_context::on_cores(|| {
        parts.into_par_iter().for_each(|(home_k, home_i, sk, si)| {
            radix_pairs(sk, si, low, home_k, home_i, false);
            home_k.copy_from_slice(sk); // copy: not block data (the sort's own room, its run moved back home)
            home_i.copy_from_slice(si);
        })
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs of keys, each sorted, merged with their ids: as a stable sort orders them (one run; two; many, some of
    /// one key; an odd count).
    #[test]
    fn runs_merge_as_a_stable_sort_orders_them() {
        let mut x: u64 = 0x1234_5678_9ABC_DEF1;
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        for (n, runs) in [(1usize, 1usize), (500, 1), (500, 2), (5000, 7), (5000, 64), (777, 3)] {
            let mut ends: Vec<u32> = (1..runs).map(|_| (next() % n as u64) as u32).collect();
            ends.push(n as u32);
            ends.sort_unstable();
            let mut keys: Vec<u64> = (0..n).map(|_| next() % 50).collect();
            let mut lo = 0;
            for &e in &ends {
                keys[lo..e as usize].sort_unstable();
                lo = e as usize;
            }
            let mut want: Vec<(u64, u32)> = keys.iter().copied().zip(0..).collect();
            want.sort_by_key(|p| p.0);
            let mut ids: Vec<u32> = (0..n as u32).collect();
            let (mut tk, mut ti) = (vec![0u64; n], vec![0u32; n]);
            let got = merge_runs(&mut keys, &mut ids, &ends, &mut tk, &mut ti).to_vec();
            assert_eq!(got.into_iter().zip(ids).collect::<Vec<_>>(), want, "{n} keys in {runs} runs");
        }
    }

    /// Keys sorted by their low bits alone, the bits above moving with them (`radix_keys`): a few (insertion), dense
    /// low values (one counting pass) and sparse ones (digits), each as a stable sort on the low bits orders them.
    #[test]
    fn keys_sort_on_their_low_bits_as_a_stable_sort_does() {
        let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        for (n, bits) in [(50usize, 9u32), (10_000, 12), (10_000, 22), (100_000, 17), (70_000, 33)] {
            let mask = (1u64 << bits) - 1;
            let keys: Vec<u64> = (0..n).map(|_| next() & !(mask & !(next() & mask))).collect();
            let mut want = keys.clone();
            want.sort_by_key(|k| k & mask);
            let (mut got, mut tk) = (keys, vec![0u64; n]);
            assert_eq!(radix_keys(&mut got, bits, &mut tk), &want[..], "{n} keys on {bits} bits");
        }
    }

    /// Many keys in ascending runs, values repeated across runs (sorted in one pass by the whole key,
    /// `count_pairs`), and the same keys shuffled (by digits): as a stable sort orders them.
    #[test]
    fn keys_in_runs_sort_as_a_stable_sort_does() {
        let mut x: u64 = 0x2545_F491_4F6C_DD1D;
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        let n = PAR_MIN + 12_345;
        let mut runs: Vec<u64> = Vec::with_capacity(n);
        while runs.len() < n {
            let (start, len) = (next() % 200_000, 1 + next() % 79);
            runs.extend((0..len).map(|j| (start + j / 3).min((1 << 18) - 1)).take(n - runs.len()));
        }
        let mut shuffled = runs.clone();
        for i in (1..n).rev() {
            shuffled.swap(i, (next() % (i as u64 + 1)) as usize);
        }
        for (how, keys) in [("in runs", runs), ("shuffled", shuffled)] {
            let mut keys = keys;
            let mut ids: Vec<u32> = (0..n as u32).collect();
            let mut want: Vec<(u64, u32)> = keys.iter().copied().zip(ids.iter().copied()).collect();
            want.sort_by_key(|p| p.0);
            let (mut tk, mut ti) = (vec![0; n], vec![0; n]);
            radix_pairs(&mut keys, &mut ids, 18, &mut tk, &mut ti, true);
            let got: Vec<(u64, u32)> = keys.into_iter().zip(ids).collect();
            assert!(got == want, "keys {how}");
        }
    }

    #[test]
    fn radix_sorts_as_a_stable_sort_does() {
        let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
        let cases = [(3u32, 2), (17, 5), (12, 64), (12, 65), (64, 40), (1u32, 5_000), (7, 5_000), (11, 5_000), (12, 5_000), (33, 5_000), (49, 5_000), (64, 5_000), (40, 300_000), (13, 300_000), (64, 300_000)];
        for (bits, n) in cases {
            let mask = if bits == 64 { u64::MAX } else { (1u64 << bits) - 1 };
            let mut keys: Vec<u64> = (0..n)
                .map(|_| {
                    x ^= x << 13;
                    x ^= x >> 7;
                    x ^= x << 17;
                    // Many repeats (the low bits few), the key within its `bits` (the sort's: "by their low
                    // `bits` bits").
                    (x & mask & !0xF | (x & 3)) & mask
                })
                .collect();
            let mut ids: Vec<u32> = (0..keys.len() as u32).collect();
            let mut want: Vec<(u64, u32)> = keys.iter().copied().zip(ids.iter().copied()).collect();
            want.sort_by_key(|p| p.0);
            let (mut tk, mut ti) = (vec![0; keys.len()], vec![0; keys.len()]);
            radix_pairs(&mut keys, &mut ids, bits, &mut tk, &mut ti, true);
            let got: Vec<(u64, u32)> = keys.into_iter().zip(ids).collect();
            assert_eq!(got, want, "{bits} bits, {n} keys");
        }
    }

    #[test]
    fn a_skewed_parallel_sort_is_stable() {
        // Nine keys in ten in one top bucket: its sort is large enough to split again.
        let n = 600_000;
        let mut x: u64 = 0x2545_F491_4F6C_DD1D;
        let mut keys: Vec<u64> = (0..n)
            .map(|i| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                if i % 10 == 0 { x & ((1 << 40) - 1) } else { x & 0x0FFF_FFFF }
            })
            .collect();
        let mut ids: Vec<u32> = (0..n as u32).collect();
        let mut want: Vec<(u64, u32)> = keys.iter().copied().zip(ids.iter().copied()).collect();
        want.sort_by_key(|p| p.0);
        let (mut tk, mut ti) = (vec![0; n], vec![0; n]);
        radix_pairs(&mut keys, &mut ids, 40, &mut tk, &mut ti, true);
        assert_eq!(keys.into_iter().zip(ids).collect::<Vec<_>>(), want);
    }
}
