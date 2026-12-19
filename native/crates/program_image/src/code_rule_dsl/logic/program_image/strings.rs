//! A string table (decision 0173 §4): the bytes, each string's end offset, and a linear hash table of 64-byte
//! buckets, text → id. The table grows one bucket at a time: an insert splits at most one bucket, so no insert
//! rebuilds it. The same three regions are read in place from an image (`find_in`).
//!
//! A bucket is eight words: seven (tag << 32 | id) slots, then (next overflow bucket + 1) << 32 | count.

use rerail_blocks::vector::Vector;
pub const SLOTS: usize = 7;
/// Mean entries a bucket before the table grows by one.
const LOAD: u64 = 5;
const START_LEVEL: u32 = 3;

pub fn hash(bytes: &[u8]) -> u64 {
    use std::hash::BuildHasher;
    foldhash::quality::FixedState::with_seed(0x0173_5172).hash_one(bytes)
}

#[derive(Clone)]
pub struct Table {
    pub buckets: Vector<[u64; 8]>,
    pub over: Vector<[u64; 8]>,
    pub level: u32,
    pub split: u32,
    pub count: u64,
}

impl Default for Table {
    fn default() -> Self {
        Table { buckets: rerail_blocks::vector![[0; 8]; 1 << START_LEVEL], over: rerail_blocks::vector::Vector::new(), level: START_LEVEL, split: 0, count: 0 }
    }
}

#[inline]
fn address(h: u64, level: u32, split: u32) -> usize {
    let b = h & ((1u64 << level) - 1);
    (if b < split as u64 { h & ((1u64 << (level + 1)) - 1) } else { b }) as usize
}

fn count(b: &[u64; 8]) -> usize {
    (b[7] & 0xff) as usize
}
fn next(b: &[u64; 8]) -> u32 {
    (b[7] >> 32) as u32
}

/// Bitmask (bits 0..7) of slots in a 7-slot bucket whose upper-32-bit tag equals `tag`.
#[inline(always)]
fn match_tags_7(b: &[u64; 8], tag: u32, n: usize) -> u32 {
    use rerail_simd::prelude::*;
    let tags = u32x8::from_array([
        (b[0] >> 32) as u32,
        (b[1] >> 32) as u32,
        (b[2] >> 32) as u32,
        (b[3] >> 32) as u32,
        (b[4] >> 32) as u32,
        (b[5] >> 32) as u32,
        (b[6] >> 32) as u32,
        0,
    ]);
    (tags.simd_eq(u32x8::splat(tag)).to_bitmask() as u32) & ((1u32 << n) - 1)
}

/// The id of the entry whose hash is `h` and for which `eq` holds, in the table of these regions.
pub fn find_in(buckets: &[[u64; 8]], over: &[[u64; 8]], level: u32, split: u32, h: u64, eq: impl Fn(u32) -> bool) -> Option<u32> {
    if buckets.is_empty() || level >= 63 {
        return None;
    }
    let tag = (h >> 32) as u32;
    let mut b = buckets.get(address(h, level, split))?;
    let mut steps = 0usize;
    loop {
        let n = count(b).min(SLOTS);
        let mut hits = match_tags_7(b, tag, n);
        while hits != 0 {
            let i = hits.trailing_zeros() as usize;
            hits &= hits - 1;
            let id = b[i] as u32;
            if eq(id) {
                return Some(id);
            }
        }
        if steps >= over.len() {
            return None;
        }
        steps += 1;
        match next(b) {
            0 => return None,
            n => b = over.get(n as usize - 1)?,
        }
    }
}

impl Table {
    fn put(&mut self, at: usize, tag: u32, id: u32) {
        // `None`: the main bucket `at`; `Some(i)`: overflow bucket i.
        let mut cur: Option<usize> = None;
        loop {
            let b = match cur {
                None => &mut self.buckets[at],
                Some(i) => &mut self.over[i],
            };
            let c = count(b);
            if c < SLOTS {
                b[c] = (tag as u64) << 32 | id as u64;
                b[7] = (b[7] & !0xff) | (c as u64 + 1);
                return;
            }
            match next(b) {
                0 => {
                    let n = self.over.len();
                    let b = match cur {
                        None => &mut self.buckets[at],
                        Some(i) => &mut self.over[i],
                    };
                    b[7] = (b[7] & 0xffff_ffff) | ((n as u64 + 1) << 32);
                    self.over.push([0; 8]);
                    cur = Some(n);
                }
                n => cur = Some(n as usize - 1),
            }
        }
    }
    /// Adds `id` under hash `h`, then grows by one bucket if the load passed its bound.
    pub fn insert(&mut self, h: u64, id: u32, hash_of: impl Fn(u32) -> u64) {
        let at = address(h, self.level, self.split);
        self.put(at, (h >> 32) as u32, id);
        self.count += 1;
        if self.count > LOAD * self.buckets.len() as u64 {
            self.split_one(hash_of);
        }
    }
    /// Splits the bucket at the split point into it and one new bucket at the end. Its overflow buckets are left
    /// unused (a rebuild drops them).
    fn split_one(&mut self, hash_of: impl Fn(u32) -> u64) {
        let s = self.split as usize;
        let mut entries = Vec::new();
        let mut b = self.buckets[s];
        loop {
            entries.extend_from_slice(&b[..count(&b)]);
            match next(&b) {
                0 => break,
                n => b = self.over[n as usize - 1],
            }
        }
        self.buckets[s] = [0; 8];
        self.buckets.push([0; 8]);
        self.split += 1;
        if self.split == 1 << self.level {
            self.level += 1;
            self.split = 0;
        }
        for slot in entries {
            let id = slot as u32;
            let at = address(hash_of(id), self.level, self.split);
            self.put(at, (slot >> 32) as u32, id);
        }
    }
}

/// Texts, each once, with their ids: an image's string table as it is built.
#[derive(Clone, Default)]
pub struct Strings {
    bytes: Vec<u8>,
    ends: Vector<u32>,
    hashes: Vector<u64>,
    table: Table,
}

impl Strings {
    pub fn len(&self) -> usize {
        self.ends.len()
    }
    pub fn is_empty(&self) -> bool {
        self.ends.is_empty()
    }
    fn get(&self, id: u32) -> &[u8] {
        let start = if id == 0 { 0 } else { self.ends[id as usize - 1] as usize };
        &self.bytes[start..self.ends[id as usize] as usize]
    }
    /// The text of `id`.
    pub fn text(&self, id: u32) -> &str {
        // SAFETY: entries came from &str, a checked image copy, or the explicit trust-mapped contract.
        unsafe { std::str::from_utf8_unchecked(self.get(id)) }
    }
    /// The hash of `id`'s text (`hash`), as the table keeps it.
    pub fn hash_of(&self, id: u32) -> u64 {
        self.hashes[id as usize]
    }
    pub fn find(&self, s: &str) -> Option<u32> {
        let t = &self.table;
        find_in(&t.buckets, &t.over, t.level, t.split, hash(s.as_bytes()), |id| self.get(id) == s.as_bytes())
    }
    /// The id of `s`, given one if it has none.
    pub fn intern(&mut self, s: &str) -> u32 {
        let h = hash(s.as_bytes());
        let t = &self.table;
        if let Some(id) = find_in(&t.buckets, &t.over, t.level, t.split, h, |id| self.get(id) == s.as_bytes()) {
            return id;
        }
        let id = u32::try_from(self.ends.len()).expect("a string id fits u32");
        let end = u32::try_from(self.bytes.len() + s.len()).expect("string-table bytes fit u32");
        self.bytes.extend_from_slice(s.as_bytes());
        self.ends.push(end);
        self.hashes.push(h);
        let hashes = &self.hashes;
        self.table.insert(h, id, |i| hashes[i as usize]);
        id
    }
    pub fn table(&self) -> &Table {
        &self.table
    }
    /// Its bytes, ends and table, as an image's regions hold them (`Encoder::finish`).
    pub fn parts(&self) -> (&[u8], &[u32], &Table) {
        (&self.bytes, &self.ends, &self.table)
    }
    /// An image's owned string pool, without interning every entry again. Copy shared bytes before checking them,
    /// unless trust-mapped explicitly opts out. Unused trailing region bytes are not part of any string.
    pub fn of_image(image: &super::Image) -> Strings {
        use super::{R, meta};
        let ends: Vector<u32> = image.u32s(R::StrEnds).iter().copied().collect();
        let used = ends.last().copied().unwrap_or(0) as usize;
        let bytes = image.u8s(R::StrBytes)[..used].to_vec();
        let mut start = 0;
        let hashes: Vector<u64> = ends
            .iter()
            .map(|&e| {
                let text = &bytes[start..e as usize];
                if !image.owned_utf8_checked && !cfg!(feature = "trust-mapped") {
                    std::str::from_utf8(text).expect("a copied image string is valid UTF-8");
                }
                let h = hash(text);
                start = e as usize;
                h
            })
            .collect();
        let table = Table {
            buckets: image.buckets(R::StrBuckets).iter().copied().collect(),
            over: image.buckets(R::StrOver).iter().copied().collect(),
            level: image.meta(meta::HASH_LEVEL) as u32,
            split: image.meta(meta::HASH_SPLIT) as u32,
            count: ends.len() as u64,
        };
        Strings { bytes, ends, hashes, table }
    }
}

#[cfg(test)]
mod hardening_tests {
    use super::*;

    #[test]
    fn find_in_handles_overflow_cycle_and_bad_level() {
        // Overflow bucket 0 points back to itself (next = 1 -> over[0]): must terminate, never infinite-loop!
        let mut buckets = [[0u64; 8]; 8];
        buckets[0][7] = (1u64 << 32) | 1;
        let mut over = [[0u64; 8]; 1];
        over[0][7] = (1u64 << 32) | 1;
        assert_eq!(find_in(&buckets, &over, 3, 0, 0, |_| false), None);
        // Invalid hash level >= 63 must return None without shift overflow.
        assert_eq!(find_in(&buckets, &over, 64, 0, 0, |_| true), None);
    }
}
