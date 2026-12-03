//! A scope table's bindings, flat (design "Reference Graph in One Sweep", §3): a file's names once each in one byte
//! arena, numbered; each scope's bindings of a name one chain, found by (scope, name number) in one open-addressed
//! table of integers. A lookup hashes a name's text once (`FileNames::id`), then probes integers per scope.

use super::{Binding, Chain};

/// The numbers of `table`'s slots: an open-addressed table of `u32` (0 empty, else a number plus one), linear probing,
/// at most half full.
#[derive(Default)]
struct Slots {
    table: Vec<u32>,
    len: usize,
}

impl Slots {
    /// The number `hash` finds where `is(n)` holds, or the empty slot where it would go.
    #[inline]
    fn probe(&self, hash: u64, is: impl Fn(u32) -> bool) -> Result<u32, usize> {
        let mask = self.table.len() - 1;
        let mut at = (hash as usize) & mask;
        loop {
            match self.table[at] {
                0 => return Err(at),
                n if is(n - 1) => return Ok(n - 1),
                _ => at = (at + 1) & mask,
            }
        }
    }
    fn find(&self, hash: u64, is: impl Fn(u32) -> bool) -> Option<u32> {
        if self.len == 0 {
            return None;
        }
        self.probe(hash, is).ok()
    }
    /// Places number `n` at `hash` (not there yet), growing first; `rehash(m)` is number `m`'s hash.
    fn insert(&mut self, hash: u64, n: u32, rehash: impl Fn(u32) -> u64) {
        if (self.len + 1) * 2 > self.table.len() {
            let size = (self.table.len() * 2).max(16);
            let old = std::mem::replace(&mut self.table, vec![0; size]);
            let mask = size - 1;
            for m in old.into_iter().filter(|&m| m != 0) {
                let mut at = (rehash(m - 1) as usize) & mask;
                while self.table[at] != 0 {
                    at = (at + 1) & mask;
                }
                self.table[at] = m;
            }
        }
        let Err(at) = self.probe(hash, |_| false) else { unreachable!() };
        self.table[at] = n + 1;
        self.len += 1;
    }
}

#[inline]
fn hash_text(text: &str) -> u64 {
    // FNV-1a over the bytes, then a multiply to spread the low bits the mask takes.
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for b in text.bytes() {
        h = (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    h.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 16
}

#[inline]
fn hash_key(scope: u32, name: u32) -> u64 {
    (u64::from(scope) << 32 | u64::from(name)).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 20
}

/// A file's names: each text once in one arena, numbered in order of first use.
#[derive(Default)]
pub struct FileNames {
    bytes: String,
    ends: Vec<u32>,
    slots: Slots,
}

impl FileNames {
    /// Name `id`'s text.
    #[inline]
    pub fn text(&self, id: u32) -> &str {
        let end = self.ends[id as usize] as usize;
        let start = if id == 0 { 0 } else { self.ends[id as usize - 1] as usize };
        &self.bytes[start..end]
    }
    /// The number of `text`, if the file uses it.
    #[inline]
    pub fn id(&self, text: &str) -> Option<u32> {
        self.slots.find(hash_text(text), |n| self.text(n) == text)
    }
    /// The number of `text`, numbered now if new.
    pub fn intern(&mut self, text: &str) -> u32 {
        let hash = hash_text(text);
        if self.slots.len != 0
            && let Ok(n) = self.slots.probe(hash, |n| self.text(n) == text)
        {
            return n;
        }
        let n = self.ends.len() as u32;
        self.bytes.push_str(text);
        self.ends.push(self.bytes.len() as u32);
        let (bytes, ends) = (&self.bytes, &self.ends);
        let text_of = |m: u32| {
            let end = ends[m as usize] as usize;
            let start = if m == 0 { 0 } else { ends[m as usize - 1] as usize };
            &bytes[start..end]
        };
        self.slots.insert(hash, n, |m| hash_text(text_of(m)));
        n
    }
    pub fn len(&self) -> usize {
        self.ends.len()
    }
    pub fn is_empty(&self) -> bool {
        self.ends.is_empty()
    }
}

/// A table's bindings: one chain per (scope, name), numbered in order of first binding; each scope's chains listed.
#[derive(Default)]
pub struct Bindings {
    pub names: FileNames,
    /// Each chain's scope and name.
    keys: Vec<(u32, u32)>,
    chains: Vec<Chain>,
    slots: Slots,
    /// Each scope's chains, in order of first binding.
    by_scope: Vec<Vec<u32>>,
}

impl Bindings {
    /// The chain of name `name` in scope `scope`.
    #[inline]
    pub fn chain_id(&self, scope: u32, name: u32) -> Option<u32> {
        self.slots.find(hash_key(scope, name), |n| self.keys[n as usize] == (scope, name))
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
        let hash = hash_key(scope, id);
        if self.slots.len != 0
            && let Ok(n) = self.slots.probe(hash, |n| self.keys[n as usize] == (scope, id))
        {
            self.chains[n as usize].push(binding);
            return;
        }
        let n = self.chains.len() as u32;
        self.keys.push((scope, id));
        self.chains.push(Chain::One(binding));
        let keys = &self.keys;
        self.slots.insert(hash, n, |m| {
            let (s, i) = keys[m as usize];
            hash_key(s, i)
        });
        if self.by_scope.len() <= scope as usize {
            self.by_scope.resize_with(scope as usize + 1, Vec::new);
        }
        self.by_scope[scope as usize].push(n);
    }
    /// `scope`'s names and their bindings, in order of first binding.
    pub fn in_scope(&self, scope: u32) -> impl Iterator<Item = (&str, &[Binding])> + '_ {
        self.by_scope.get(scope as usize).into_iter().flatten().map(move |&n| {
            (self.names.text(self.keys[n as usize].1), &*self.chains[n as usize])
        })
    }
    /// `scope`'s chains, mutable, with their names.
    pub fn in_scope_mut(&mut self, scope: u32) -> impl Iterator<Item = (&str, &mut [Binding])> + '_ {
        let (names, keys) = (&self.names, &self.keys);
        let wanted: &[u32] = self.by_scope.get(scope as usize).map_or(&[], Vec::as_slice);
        // Chains are numbered in order of first binding, and a scope's list is in that order: one pass over the
        // chains picks the scope's.
        let mut next = wanted.iter().peekable();
        self.chains.iter_mut().enumerate().filter_map(move |(n, chain)| {
            (next.next_if(|&&w| w as usize == n).is_some()).then(|| (names.text(keys[n].1), &mut **chain))
        })
    }
    /// Whether `scope` binds any name.
    pub fn any_in(&self, scope: u32) -> bool {
        self.by_scope.get(scope as usize).is_some_and(|list| !list.is_empty())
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
