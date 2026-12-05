//! A sorted hash (t50 step 5; the user's choice of 2026-11-23, measured): an index of a relation's rows by a key of
//! its columns, the row ids in the order of a 64-bit hash of the key, the hashes beside them. A key is placed by its
//! hash's high bits and galloped to its first equal hash: a probe is a few loads, where an index's runs search a
//! 64-id block and read each row through its id (100–285 ns a probe on `walk`'s and `look`'s tests, against 29–77 ns
//! here: `runs/index_spike.rs`). It holds 12 bytes a row, no value of a row: the rows are read where they lie, each
//! candidate's key checked against them (equal hashes are candidates, not answers).

/// The ids of a relation's rows in the order of their key's hash (`hash_key`), the hashes beside them.
pub(super) struct SortedHash {
    hashes: Box<[u64]>,
    ids: Box<[u32]>,
}

/// A key's hash: its values in the index's column order, by the one key hash every index and kernel uses
/// (`rerail_blocks::key_hash`: the block's index, both device engines and the JIT), so the CPU classes' hashed probe
/// and the device's read one layout. Both its halves see every bit of the key, so its high bits place a probe.
#[inline]
pub(super) fn hash_key(key: impl IntoIterator<Item = i64>) -> u64 {
    key.into_iter().fold(rerail_blocks::SEED, rerail_blocks::mix)
}

impl SortedHash {
    /// Of `n` rows, row `id`'s key hashed by `key_of`. Placed, not sorted: each row goes to the bucket of its hash's
    /// top bits (a bucket a row or so, the hashes uniform), the buckets laid out by a count of each, then each
    /// bucket's few rows put in order of their hashes in place. Two passes over the rows: a comparison sort of them
    /// was half its build.
    pub(super) fn new(n: usize, key_of: impl Fn(u32) -> u64) -> SortedHash {
        SortedHash::of_hashes((0..n as u32).map(&key_of).collect())
    }

    /// `new`'s, of `n` rows of `k` values (`RowData`) by their columns `cols`: each column read where it lies, a range
    /// of rows at a time (`RowData::values`), and folded into the rows' hashes as `hash_key` folds a row's, column by
    /// column. A read of each value by its row (`RowData::value`) found its chunk and decoded it once a value: 520
    /// instructions a row hashed on the slice (17 G of its joins).
    pub(super) fn of_columns(rows: &impl super::runs::RowData, n: usize, k: usize, cols: &[usize]) -> SortedHash {
        const CHUNK: usize = 1024;
        let mut hs = vec![rerail_blocks::SEED; n];
        let mut buf = [0i64; CHUNK];
        for &c in cols {
            for (at, h) in hs.chunks_mut(CHUNK).enumerate() {
                let vals = &mut buf[..h.len()];
                rows.values((at * CHUNK) as u32, k, c, vals);
                for (h, &v) in h.iter_mut().zip(vals.iter()) {
                    *h = rerail_blocks::mix(*h, v);
                }
            }
        }
        SortedHash::of_hashes(hs)
    }

    /// Of rows whose keys' hashes are `hs`, by row id.
    fn of_hashes(hs: Vec<u64>) -> SortedHash {
        let n = hs.len();
        if n < 2 {
            return SortedHash { hashes: hs.into_boxed_slice(), ids: (0..n as u32).collect() };
        }
        let bits = n.next_power_of_two().trailing_zeros();
        let bucket = |h: u64| (h >> (64 - bits)) as usize;
        // Each bucket's end, then (counted down) its start.
        let mut at = vec![0u32; (1usize << bits) + 1];
        for &h in &hs {
            at[bucket(h) + 1] += 1;
        }
        for b in 1..at.len() {
            at[b] += at[b - 1];
        }
        let (mut hashes, mut ids) = (vec![0u64; n], vec![0u32; n]);
        for (id, &h) in hs.iter().enumerate() {
            let b = bucket(h);
            let t = at[b] as usize;
            at[b] += 1;
            hashes[t] = h;
            ids[t] = id as u32;
        }
        // Each bucket (now `at[b - 1]..at[b]`, `at[b]` its end) in order of its hashes: its rows came in order of
        // their ids, and an equal hash moves none past another, so equal hashes stay in order of their ids.
        let mut lo = 0usize;
        for &end in &at[..at.len() - 1] {
            let end = end as usize;
            for i in lo + 1..end {
                let (h, id) = (hashes[i], ids[i]);
                let mut j = i;
                while j > lo && hashes[j - 1] > h {
                    hashes[j] = hashes[j - 1];
                    ids[j] = ids[j - 1];
                    j -= 1;
                }
                hashes[j] = h;
                ids[j] = id;
            }
            lo = end;
        }
        SortedHash { hashes: hashes.into_boxed_slice(), ids: ids.into_boxed_slice() }
    }

    /// The ids whose key hashes to `h`: candidates, each to be checked against its row.
    #[inline]
    pub(super) fn candidates(&self, h: u64) -> &[u32] {
        let n = self.hashes.len();
        if n == 0 {
            return &[];
        }
        let guess = ((u128::from(h) * n as u128) >> 64) as usize;
        let s = super::runs::gallop(&self.hashes, guess, |&x| x < h);
        let e = s + self.hashes[s..].iter().take_while(|&&x| x == h).count();
        &self.ids[s..e]
    }

    /// `candidates` of a word's hashes at once (`hs[r]` for each `r` set in `live`): each one's candidates' place
    /// and count in `out[r]`. Its places guessed and loaded for every hash first, so their loads overlap; then each
    /// galloped to its first equal hash from there.
    #[inline]
    pub(super) fn candidates_word(&self, hs: &[u64; 64], live: u64, out: &mut [(u32, u32); 64]) {
        let n = self.hashes.len();
        if n == 0 {
            out.fill((0, 0));
            return;
        }
        let mut near = [0u64; 64];
        let mut m = live;
        while m != 0 {
            let r = m.trailing_zeros() as usize;
            m &= m - 1;
            let guess = ((u128::from(hs[r]) * n as u128) >> 64) as usize;
            near[r] = self.hashes[guess];
            out[r].0 = guess as u32;
        }
        let mut m = live;
        while m != 0 {
            let r = m.trailing_zeros() as usize;
            m &= m - 1;
            let h = hs[r];
            let guess = out[r].0 as usize;
            let s = if near[r] == h && (guess == 0 || self.hashes[guess - 1] < h) { guess } else { super::runs::gallop(&self.hashes, guess, |&x| x < h) };
            let e = s + self.hashes[s..].iter().take_while(|&&x| x == h).count();
            out[r] = (s as u32, (e - s) as u32);
        }
    }

    /// The ids of candidates `(at, len)` (`candidates_word`'s).
    #[inline]
    pub(super) fn ids(&self, (at, len): (u32, u32)) -> &[u32] {
        &self.ids[at as usize..(at + len) as usize]
    }

    /// Its bytes.
    pub(super) fn bytes(&self) -> usize {
        self.hashes.len() * 12
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every key's rows are among its candidates, and a key no row holds has none of its own.
    #[test]
    fn a_sorted_hash_finds_every_keys_rows() {
        let rows: Vec<[i64; 2]> = (0..5000i64).map(|i| [(i * 7919) % 613, i % 37]).collect();
        let ix = SortedHash::new(rows.len(), |id| hash_key(rows[id as usize]));
        for (id, r) in rows.iter().enumerate() {
            let found: Vec<u32> = ix.candidates(hash_key(*r)).iter().copied().filter(|&c| rows[c as usize] == *r).collect();
            let want: Vec<u32> = rows.iter().enumerate().filter(|(_, q)| *q == r).map(|(i, _)| i as u32).collect();
            let mut found = found;
            found.sort_unstable();
            assert_eq!(found, want, "row {id}'s key");
        }
        assert!(ix.candidates(hash_key([-1, -1])).iter().all(|&c| rows[c as usize] != [-1, -1]));
        assert_eq!(ix.bytes(), 12 * rows.len());
    }

    /// Built from the rows' columns, a range at a time, it is the sorted hash of each row's key read whole.
    #[test]
    fn a_sorted_hash_of_columns_is_its_rows_keys() {
        for n in [0usize, 1, 2, 1023, 1024, 1025, 3000] {
            let k = 3;
            let flat: rerail_blocks::vector::Vector<i64> = (0..n as i64).flat_map(|i| [i % 17, i * 31 % 101, -i]).collect();
            for cols in [&[1usize][..], &[2, 0], &[0, 1, 2]] {
                let by_rows = SortedHash::new(n, |id| hash_key(cols.iter().map(|&c| flat[id as usize * k + c])));
                let by_cols = SortedHash::of_columns(&flat, n, k, cols);
                assert_eq!((by_cols.hashes.to_vec(), by_cols.ids.to_vec()), (by_rows.hashes.to_vec(), by_rows.ids.to_vec()), "{n} rows by {cols:?}");
            }
        }
    }

    /// Placed, its rows are in order of their hashes, equal ones in order of their ids: as a sort of them lays them.
    #[test]
    fn a_sorted_hash_is_its_rows_in_hash_order() {
        for n in [0usize, 1, 2, 3, 100, 5000] {
            // Few keys, so many hashes are equal; and keys of one column, so hashes cluster nowhere in particular.
            let key = |id: u32| hash_key([i64::from(id % 7), i64::from(id % 3)]);
            let ix = SortedHash::new(n, key);
            let mut want: Vec<(u64, u32)> = (0..n as u32).map(|id| (key(id), id)).collect();
            want.sort_unstable();
            assert_eq!(ix.hashes.to_vec(), want.iter().map(|p| p.0).collect::<Vec<_>>(), "{n} rows' hashes");
            assert_eq!(ix.ids.to_vec(), want.iter().map(|p| p.1).collect::<Vec<_>>(), "{n} rows' ids");
            let distinct = SortedHash::new(n, |id| hash_key([i64::from(id)]));
            assert!(distinct.hashes.windows(2).all(|w| w[0] <= w[1]), "{n} distinct keys in order");
        }
    }

    /// A key's hash is the one every index and kernel computes (`rerail_blocks::key_hash`), and its high bits spread:
    /// keys differing in one column land in many of the 256 places a probe is placed among by its top byte.
    #[test]
    fn the_sorted_hash_is_the_one_key_hash() {
        for k in [[0i64, 0], [1, 2], [-1, i64::MAX], [7 << 32, 3]] {
            assert_eq!(hash_key(k), rerail_blocks::key_hash(&k));
        }
        let mut seen = [false; 256];
        for i in 0..4096i64 {
            seen[(hash_key([i, 5]) >> 56) as usize] = true;
        }
        assert!(seen.iter().filter(|&&s| s).count() > 240, "the top byte spreads");
    }
}
