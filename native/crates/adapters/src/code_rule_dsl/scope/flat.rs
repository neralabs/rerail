//! A scope table's bindings, flat (design "Reference Graph in One Sweep", §3): a file's names once each in one byte
//! arena, numbered; each scope's bindings of a name one chain, found by (scope, name number) in one open-addressed
//! table of integers. A lookup hashes a name's text once (`FileNames::id`), then probes integers per scope.
//!
//! Sized from the file's length up front (`with_source_len`): a table grown from empty by doubling, per file, was a
//! sixth of the build (realloc and rehash, idc_db28n on m3).

use super::{Binding, Chain};

const EMPTY: u32 = u32::MAX;

/// An open-addressed table of `(key, number + 1)` pairs (0: an empty slot, so a new table is a zeroed allocation,
/// nothing written), linear probing, at most half full: a probe reads one slot's key in place, not a key array beside
/// it.
#[derive(Default)]
struct Slots {
    table: Vec<(u64, u32)>,
    len: usize,
}

impl Slots {
    fn with_capacity(n: usize) -> Self {
        let size = (n * 2).next_power_of_two().max(16);
        Self { table: vec![(0, 0); size], len: 0 }
    }
    /// The slot of `key` (hashed `hash`): its number, or the empty slot where it would go.
    #[inline]
    fn probe(&self, key: u64, hash: u64) -> Result<u32, usize> {
        let mask = self.table.len() - 1;
        let mut at = (hash as usize) & mask;
        loop {
            let (k, n) = self.table[at];
            if n == 0 {
                return Err(at);
            }
            if k == key {
                return Ok(n - 1);
            }
            at = (at + 1) & mask;
        }
    }
    #[inline]
    fn find(&self, key: u64, hash: u64) -> Option<u32> {
        if self.table.is_empty() {
            return None;
        }
        self.probe(key, hash).ok()
    }
    /// Places `n` under `key` at the empty slot `at` the probe found, growing (and rehashing by `spread`) past half full.
    fn place(&mut self, at: usize, key: u64, n: u32, spread: impl Fn(u64) -> u64) {
        self.table[at] = (key, n + 1);
        self.len += 1;
        if self.len * 2 > self.table.len() {
            let size = self.table.len() * 2;
            let old = std::mem::replace(&mut self.table, vec![(0, 0); size]);
            let mask = size - 1;
            for (k, m) in old.into_iter().filter(|&(_, m)| m != 0) {
                let mut at = (spread(k) as usize) & mask;
                while self.table[at].1 != 0 {
                    at = (at + 1) & mask;
                }
                self.table[at] = (k, m);
            }
        }
    }
    fn ensure(&mut self) {
        if self.table.is_empty() {
            *self = Self::with_capacity(8);
        }
    }
}

#[inline]
fn hash_text(text: &str) -> u64 {
    // FNV-1a over the bytes, then a multiply to spread the low bits the mask takes.
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for b in text.bytes() {
        h = (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    spread(h)
}

#[inline]
fn spread(key: u64) -> u64 {
    key.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 20
}

#[inline]
fn pair(scope: u32, name: u32) -> u64 {
    u64::from(scope) << 32 | u64::from(name)
}

/// A file's names: each text once in one arena, numbered in order of first use. A slot's key is the text's full hash;
/// equal hashes compare the texts.
#[derive(Default)]
pub struct FileNames {
    bytes: String,
    ends: Vec<u32>,
    slots: Slots,
}

impl FileNames {
    fn with_capacity(names: usize, bytes: usize) -> Self {
        Self { bytes: String::with_capacity(bytes), ends: Vec::with_capacity(names), slots: Slots::with_capacity(names) }
    }
    /// Name `id`'s text.
    #[inline]
    pub fn text(&self, id: u32) -> &str {
        let end = self.ends[id as usize] as usize;
        let start = if id == 0 { 0 } else { self.ends[id as usize - 1] as usize };
        &self.bytes[start..end]
    }
    /// The slot of `text`: its number, or the empty slot where it goes. Texts whose hashes collide fully are told
    /// apart by their bytes, past the first slot of the hash.
    #[inline]
    fn slot(&self, text: &str, hash: u64) -> Result<u32, usize> {
        let mask = self.slots.table.len() - 1;
        let mut at = (hash as usize) & mask;
        loop {
            let (k, n) = self.slots.table[at];
            if n == 0 {
                return Err(at);
            }
            if k == hash && self.text(n - 1) == text {
                return Ok(n - 1);
            }
            at = (at + 1) & mask;
        }
    }
    /// The number of `text`, if the file uses it.
    #[inline]
    pub fn id(&self, text: &str) -> Option<u32> {
        if self.slots.table.is_empty() {
            return None;
        }
        self.slot(text, hash_text(text)).ok()
    }
    /// The number of `text`, numbered now if new.
    pub fn intern(&mut self, text: &str) -> u32 {
        self.slots.ensure();
        let hash = hash_text(text);
        let at = match self.slot(text, hash) {
            Ok(n) => return n,
            Err(at) => at,
        };
        let n = self.ends.len() as u32;
        self.bytes.push_str(text);
        self.ends.push(self.bytes.len() as u32);
        // A slot's key is the text's hash already spread: growing places it where the hash says.
        self.slots.place(at, hash, n, |k| k);
        n
    }
    pub fn len(&self) -> usize {
        self.ends.len()
    }
    pub fn is_empty(&self) -> bool {
        self.ends.is_empty()
    }
}

/// A table's bindings: one chain per (scope, name), numbered in order of first binding; each scope's chains linked
/// in that order (`first`, `next`), no list per scope.
#[derive(Default)]
pub struct Bindings {
    pub names: FileNames,
    /// Each chain's scope and name.
    keys: Vec<(u32, u32)>,
    chains: Vec<Chain>,
    /// Each chain's next in its scope (`EMPTY`: the last).
    next: Vec<u32>,
    /// Each scope's first and last chain (`EMPTY`: none).
    ends: Vec<(u32, u32)>,
    slots: Slots,
}

impl Bindings {
    /// Room for most of a file of `len` source bytes: a name a 128 bytes, a chain a 96 (a file binding more grows).
    pub fn with_source_len(len: usize) -> Self {
        let (names, chains) = (len / 128 + 8, len / 96 + 8);
        Self {
            names: FileNames::with_capacity(names, names * 6),
            keys: Vec::with_capacity(chains),
            chains: Vec::with_capacity(chains),
            next: Vec::with_capacity(chains),
            ends: Vec::new(),
            slots: Slots::with_capacity(chains),
        }
    }
    /// The chain of name `name` in scope `scope`.
    #[inline]
    pub fn chain_id(&self, scope: u32, name: u32) -> Option<u32> {
        let key = pair(scope, name);
        self.slots.find(key, spread(key))
    }
    /// `scope`'s bindings of name number `name`, in order.
    #[inline]
    pub fn of_id(&self, scope: u32, name: u32) -> Option<&[Binding]> {
        self.chain_id(scope, name).map(|n| &*self.chains[n as usize])
    }
    /// `scope`'s bindings of `name`, in order.
    #[inline]
    pub fn of(&self, scope: u32, name: &str) -> Option<&[Binding]> {
        self.of_id(scope, self.names.id(name)?)
    }
    pub fn of_mut(&mut self, scope: u32, name: &str) -> Option<&mut [Binding]> {
        let n = self.chain_id(scope, self.names.id(name)?)?;
        Some(&mut self.chains[n as usize])
    }
    /// Adds `binding` of `name` to `scope`'s chain of it.
    pub fn push(&mut self, scope: u32, name: &str, binding: Binding) {
        let id = self.names.intern(name);
        self.slots.ensure();
        let key = pair(scope, id);
        let at = match self.slots.probe(key, spread(key)) {
            Ok(n) => {
                self.chains[n as usize].push(binding);
                return;
            }
            Err(at) => at,
        };
        let n = self.chains.len() as u32;
        self.keys.push((scope, id));
        self.chains.push(Chain::One(binding));
        self.next.push(EMPTY);
        self.slots.place(at, key, n, spread);
        if self.ends.len() <= scope as usize {
            self.ends.resize(scope as usize + 1, (EMPTY, EMPTY));
        }
        let (first, last) = &mut self.ends[scope as usize];
        if *first == EMPTY {
            *first = n;
        } else {
            self.next[*last as usize] = n;
        }
        *last = n;
    }
    /// `scope`'s chains, in order of first binding.
    fn chain_ids(&self, scope: u32) -> impl Iterator<Item = u32> + '_ {
        let first = self.ends.get(scope as usize).map_or(EMPTY, |&(first, _)| first);
        std::iter::successors((first != EMPTY).then_some(first), |&n| {
            let next = self.next[n as usize];
            (next != EMPTY).then_some(next)
        })
    }
    /// `scope`'s names and their bindings, in order of first binding.
    pub fn in_scope(&self, scope: u32) -> impl Iterator<Item = (&str, &[Binding])> + '_ {
        self.chain_ids(scope).map(move |n| (self.names.text(self.keys[n as usize].1), &*self.chains[n as usize]))
    }
    /// Whether `scope` binds any name.
    pub fn any_in(&self, scope: u32) -> bool {
        self.ends.get(scope as usize).is_some_and(|&(first, _)| first != EMPTY)
    }
    /// Every chain, mutable.
    pub fn every_mut(&mut self) -> impl Iterator<Item = &mut [Binding]> + '_ {
        self.chains.iter_mut().map(|chain| &mut **chain)
    }
    /// Every chain with its scope and name.
    pub fn every(&self) -> impl Iterator<Item = (u32, &str, &[Binding])> + '_ {
        self.keys.iter().zip(&self.chains).map(|(&(scope, name), chain)| (scope, self.names.text(name), &**chain))
    }
}
