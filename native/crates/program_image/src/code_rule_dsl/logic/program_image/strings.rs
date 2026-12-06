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
    let valid_mask = (1u32 << n) - 1;
    #[cfg(target_arch = "aarch64")]
    unsafe {
        use std::arch::aarch64::*;
        let p = b.as_ptr().cast::<u32>();
        let v0 = vld1q_u32(p);
        let v1 = vld1q_u32(p.add(4));
        let v2 = vld1q_u32(p.add(8));
        let v3 = vld1q_u32(p.add(12));
        // Upper 32 bits of slots 0..4 and 4..8 are the odd u32 lanes (1, 3, 5, 7, 9, 11, 13, 15).
        let t0 = vuzp2q_u32(v0, v1);
        let t1 = vuzp2q_u32(v2, v3);
        let vt = vdupq_n_u32(tag);
        let m0 = vceqq_u32(t0, vt);
        let m1 = vceqq_u32(t1, vt);
        // Pack 8 lane masks into bits 0..7 via weighted horizontal add.
        let bits0 = vld1q_u32([1u32, 2, 4, 8].as_ptr());
        let bits1 = vld1q_u32([16u32, 32, 64, 0].as_ptr());
        let acc = vorrq_u32(vandq_u32(m0, bits0), vandq_u32(m1, bits1));
        return vaddvq_u32(acc) & valid_mask;
    }
    #[cfg(target_arch = "x86_64")]
    unsafe {
        use std::arch::x86_64::*;
        let p = b.as_ptr().cast::<__m128i>();
        let v0 = _mm_loadu_si128(p);
        let v1 = _mm_loadu_si128(p.add(1));
        let v2 = _mm_loadu_si128(p.add(2));
        let v3 = _mm_loadu_si128(p.add(3));
        // Gather odd u32 lanes (tags of slots 0..4 and 4..8) via shufps 0xDD.
        let t0 = _mm_castps_si128(_mm_shuffle_ps::<0xDD>(_mm_castsi128_ps(v0), _mm_castsi128_ps(v1)));
        let t1 = _mm_castps_si128(_mm_shuffle_ps::<0xDD>(_mm_castsi128_ps(v2), _mm_castsi128_ps(v3)));
        let vt = _mm_set1_epi32(tag as i32);
        let m0 = _mm_movemask_ps(_mm_castsi128_ps(_mm_cmpeq_epi32(t0, vt))) as u32;
        let m1 = _mm_movemask_ps(_mm_castsi128_ps(_mm_cmpeq_epi32(t1, vt))) as u32;
        return (m0 | (m1 << 4)) & valid_mask;
    }
    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    {
        let mut mask = 0u32;
        for (i, &slot) in b[..n].iter().enumerate() {
            if (slot >> 32) as u32 == tag {
                mask |= 1u32 << i;
            }
        }
        mask
    }
}

/// The id of the entry whose hash is `h` and for which `eq` holds, in the table of these regions.
pub fn find_in(buckets: &[[u64; 8]], over: &[[u64; 8]], level: u32, split: u32, h: u64, eq: impl Fn(u32) -> bool) -> Option<u32> {
    if buckets.is_empty() {
        return None;
    }
    let tag = (h >> 32) as u32;
    let mut b = buckets.get(address(h, level, split))?;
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
        // SAFETY: every entry was interned from a `&str`.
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
        let id = self.ends.len() as u32;
        self.bytes.extend_from_slice(s.as_bytes());
        self.ends.push(self.bytes.len() as u32);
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
    /// The table of an image's regions (`parts`, as `Encoder::finish` wrote them), its hashes made again: what
    /// interning its texts in id order makes, which is how the image's table was made, without a lookup and an insert
    /// a text (`Encoder::with_ids_of`, each derivation's first step: 5% of the 50-file data layer's main thread).
    pub fn of_parts(bytes: &[u8], ends: &[u32], buckets: &[[u64; 8]], over: &[[u64; 8]], level: u32, split: u32) -> Strings {
        let mut start = 0;
        let hashes: Vector<u64> = ends
            .iter()
            .map(|&e| {
                let h = hash(&bytes[start..e as usize]);
                start = e as usize;
                h
            })
            .collect();
        let table = Table { buckets: buckets.iter().copied().collect(), over: over.iter().copied().collect(), level, split, count: ends.len() as u64 };
        Strings { bytes: bytes.to_vec(), ends: ends.iter().copied().collect(), hashes, table }
    }
}
