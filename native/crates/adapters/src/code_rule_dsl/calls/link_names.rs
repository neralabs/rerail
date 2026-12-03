//! A call graph's own names (design "Reference Graph in One Sweep", P3 step 3a): the names its files' summaries and
//! its links use, numbered densely, made by (family, parent, last segment) and dropped with the graph, not the shared
//! object's `Names`. The links run on all cores and derive names, so the table takes new names through `&self`:
//! entries in chunks that never move (allocated, not written, until an entry is placed), found through sharded
//! open-addressed tables of
//! integers (`(hash << 32) | id + 1`, 0 empty). A reader takes no lock: a shard's table is atomics behind a pointer;
//! a writer holds the shard's mutex, publishes a slot with a release store, and swaps in a grown table, keeping the
//! old one until the names drop (a reader may still be probing it). Readers had queued behind the writers' locks: 540
//! of `link_python`'s 1,533 samples on idc_db28n were `lock_shared_slow` and yields. A writer holds its shard's lock
//! only to probe, number and place: the text is built before, and a chunk is an uninitialized allocation installed by
//! a swap (each entry a `OnceLock`, chunks made under the lock, had writers queue: 1,800 samples as every file's names
//! were made at once).

use crate::code_rule_dsl::language::Family;
use parking_lot::Mutex;
use std::mem::MaybeUninit;
use std::sync::atomic::{AtomicPtr, AtomicU32, AtomicU64, Ordering};

/// A name of a graph's table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LinkId(pub u32);

impl LinkId {
    #[inline]
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

const NONE: u32 = u32::MAX;

struct Entry {
    family: Family,
    parent: u32,
    root: u32,
    /// Where the last segment starts in `text`.
    segment: u32,
    text: Box<str>,
}

/// The first chunk's entries; chunk `b` holds `BASE << b`.
const BASE: usize = 1024;
const CHUNKS: usize = 22;
const SHARDS: usize = 256;

/// A shard's table of slots: published whole behind a pointer, never written but by its shard's writer.
struct Table {
    slots: Box<[AtomicU64]>,
}

impl Table {
    fn new(size: usize) -> *mut Table {
        Box::into_raw(Box::new(Table { slots: (0..size).map(|_| AtomicU64::new(0)).collect() }))
    }
}

struct Shard {
    /// The current table: read without a lock.
    table: AtomicPtr<Table>,
    /// Held to place a name: how many the table holds, and the tables grown out of (freed with the names, as a
    /// reader may still be probing one).
    write: Mutex<(usize, Vec<*mut Table>)>,
}

// The tables are the shard's own, freed only when the names drop (`Drop for LinkNames`).
unsafe impl Send for Shard {}
unsafe impl Sync for Shard {}

impl Shard {
    fn new() -> Self {
        Self { table: AtomicPtr::new(Table::new(64)), write: Mutex::new((0, Vec::new())) }
    }

    #[inline]
    fn current(&self) -> (*mut Table, &[AtomicU64]) {
        let table = self.table.load(Ordering::Acquire);
        // Never freed while `self` lives.
        (table, unsafe { &(*table).slots })
    }
}

// The entries and tables are the names' own (raw pointers they free on drop).
unsafe impl Send for LinkNames {}
unsafe impl Sync for LinkNames {}

impl Drop for LinkNames {
    fn drop(&mut self) {
        let len = *self.next.get_mut();
        for id in 0..len {
            let (chunk, at) = chunk_of(id);
            unsafe { (*self.chunks[chunk].get_mut().add(at)).assume_init_drop() };
        }
        for (chunk, first) in self.chunks.iter_mut().enumerate() {
            if !first.get_mut().is_null() {
                drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(*first.get_mut(), BASE << chunk)) });
            }
        }
        for shard in self.shards.iter_mut() {
            let (_, retired) = &mut *shard.write.lock();
            for table in retired.drain(..).chain([*shard.table.get_mut()]) {
                drop(unsafe { Box::from_raw(table) });
            }
        }
    }
}

pub struct LinkNames {
    /// Chunk `b`'s first entry (`BASE << b` of them), null until made. An entry is written once, before the slot that
    /// gives its id is published; ids below `next` are all written once no writer runs.
    chunks: [AtomicPtr<MaybeUninit<Entry>>; CHUNKS],
    next: AtomicU32,
    shards: Box<[Shard]>,
}

impl Default for LinkNames {
    fn default() -> Self {
        Self {
            chunks: std::array::from_fn(|_| AtomicPtr::new(std::ptr::null_mut())),
            next: AtomicU32::new(0),
            shards: (0..SHARDS).map(|_| Shard::new()).collect(),
        }
    }
}

impl std::fmt::Debug for LinkNames {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "LinkNames({})", self.len())
    }
}

#[inline]
fn chunk_of(id: u32) -> (usize, usize) {
    let n = id as usize / BASE + 1;
    let chunk = (usize::BITS - 1 - n.leading_zeros()) as usize;
    (chunk, id as usize - BASE * ((1 << chunk) - 1))
}

#[inline]
fn hash(family: Family, parent: u32, segment: &str) -> u32 {
    use std::hash::BuildHasher;
    let h = foldhash::fast::FixedState::with_seed(0x51).hash_one((family as u8, parent, segment));
    // Never 0 in the high half: a slot is 0 only when empty.
    ((h >> 32) as u32) | 1
}

impl LinkNames {
    /// How many names the table holds.
    pub fn len(&self) -> usize {
        self.next.load(Ordering::Acquire) as usize
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline]
    fn entry(&self, id: LinkId) -> &Entry {
        let (chunk, at) = chunk_of(id.0);
        let first = self.chunks[chunk].load(Ordering::Acquire);
        debug_assert!(!first.is_null() && id.0 < self.next.load(Ordering::Acquire), "a name of this table");
        // An id is only had once its entry is written (published by its slot's release store, or by its writer).
        unsafe { (*first.add(at)).assume_init_ref() }
    }

    /// Chunk `chunk`'s first entry, made if no writer has.
    fn chunk(&self, chunk: usize) -> *mut MaybeUninit<Entry> {
        let first = self.chunks[chunk].load(Ordering::Acquire);
        if !first.is_null() {
            return first;
        }
        let made = Box::into_raw(Box::<[Entry]>::new_uninit_slice(BASE << chunk)) as *mut MaybeUninit<Entry>;
        match self.chunks[chunk].compare_exchange(std::ptr::null_mut(), made, Ordering::AcqRel, Ordering::Acquire) {
            Ok(_) => made,
            Err(held) => {
                drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(made, BASE << chunk)) });
                held
            }
        }
    }

    #[inline]
    pub fn text(&self, id: LinkId) -> &str {
        &self.entry(id).text
    }

    /// The last segment of `id`'s text.
    #[inline]
    pub fn segment(&self, id: LinkId) -> &str {
        let entry = self.entry(id);
        &entry.text[entry.segment as usize..]
    }

    #[inline]
    pub fn family(&self, id: LinkId) -> Family {
        self.entry(id).family
    }

    /// The name of `id`'s text up to its last dot.
    #[inline]
    pub fn parent(&self, id: LinkId) -> Option<LinkId> {
        let parent = self.entry(id).parent;
        (parent != NONE).then_some(LinkId(parent))
    }

    /// The name of `id`'s text up to its first dot (`id` itself where it has none).
    #[inline]
    pub fn root(&self, id: LinkId) -> LinkId {
        LinkId(self.entry(id).root)
    }

    /// `id`, its parent, its parent's, and so on.
    pub fn lineage(&self, id: LinkId) -> impl Iterator<Item = LinkId> + '_ {
        std::iter::successors(Some(id), move |&id| self.parent(id))
    }

    #[inline]
    fn is(&self, id: u32, family: Family, parent: u32, segment: &str) -> bool {
        let entry = self.entry(LinkId(id));
        entry.parent == parent && entry.family == family && &entry.text[entry.segment as usize..] == segment
    }

    #[inline]
    fn shard(h: u32) -> usize {
        h as usize & (SHARDS - 1)
    }

    /// The slot of the key: its id, or the empty slot where it goes.
    #[inline]
    fn probe(&self, slots: &[AtomicU64], h: u32, family: Family, parent: u32, segment: &str) -> Result<u32, usize> {
        let mask = slots.len() - 1;
        let mut at = (h as usize >> 6) & mask;
        loop {
            let slot = slots[at].load(Ordering::Acquire);
            if slot == 0 {
                return Err(at);
            }
            if (slot >> 32) as u32 == h && self.is(slot as u32 - 1, family, parent, segment) {
                return Ok(slot as u32 - 1);
            }
            at = (at + 1) & mask;
        }
    }

    /// The key's id, read without a lock: a miss in a table a writer has since replaced is probed again in the new
    /// one (a name placed after the swap is only there).
    #[inline]
    fn find(&self, shard: &Shard, h: u32, family: Family, parent: u32, segment: &str) -> Option<u32> {
        loop {
            let (table, slots) = shard.current();
            match self.probe(slots, h, family, parent, segment) {
                Ok(id) => return Some(id),
                Err(_) if shard.table.load(Ordering::Acquire) == table => return None,
                Err(_) => {}
            }
        }
    }

    /// `segment` under `parent` in `family`, if the table holds it.
    #[inline]
    pub fn find_child(&self, family: Family, parent: Option<LinkId>, segment: &str) -> Option<LinkId> {
        let parent = parent.map_or(NONE, |parent| parent.0);
        let h = hash(family, parent, segment);
        self.find(&self.shards[Self::shard(h)], h, family, parent, segment).map(LinkId)
    }

    /// `segment` (no dot) under `parent` in `family`, made if new.
    pub fn child(&self, family: Family, parent: Option<LinkId>, segment: &str) -> LinkId {
        let parent_id = parent.map_or(NONE, |parent| parent.0);
        let h = hash(family, parent_id, segment);
        let shard = &self.shards[Self::shard(h)];
        if let Some(id) = self.find(shard, h, family, parent_id, segment) {
            return LinkId(id);
        }
        let (text, start, root) = match parent {
            Some(parent) => {
                let held = self.entry(parent);
                let mut text = String::with_capacity(held.text.len() + 1 + segment.len());
                text.push_str(&held.text);
                text.push('.');
                text.push_str(segment);
                (text, held.text.len() as u32 + 1, held.root)
            }
            None => (segment.to_owned(), 0, NONE),
        };
        let text = text.into_boxed_str();
        let mut write = shard.write.lock();
        // Under the lock the table is not replaced.
        let (_, slots) = shard.current();
        let at = match self.probe(slots, h, family, parent_id, segment) {
            Ok(id) => return LinkId(id),
            Err(at) => at,
        };
        let id = self.next.fetch_add(1, Ordering::AcqRel);
        let (chunk, offset) = chunk_of(id);
        let first = self.chunk(chunk);
        unsafe {
            (*first.add(offset)).write(Entry {
                family,
                parent: parent_id,
                root: if root == NONE { id } else { root },
                segment: start,
                text,
            });
        }
        // The entry is set before the slot that finds it is published.
        slots[at].store((u64::from(h) << 32) | u64::from(id + 1), Ordering::Release);
        write.0 += 1;
        if write.0 * 2 > slots.len() {
            let size = slots.len() * 2;
            let grown = Table::new(size);
            let mask = size - 1;
            let new = unsafe { &(*grown).slots };
            for slot in slots.iter().map(|slot| slot.load(Ordering::Relaxed)).filter(|&slot| slot != 0) {
                let mut at = ((slot >> 32) as usize >> 6) & mask;
                while new[at].load(Ordering::Relaxed) != 0 {
                    at = (at + 1) & mask;
                }
                new[at].store(slot, Ordering::Relaxed);
            }
            let old = shard.table.swap(grown, Ordering::AcqRel);
            write.1.push(old);
        }
        LinkId(id)
    }

    /// `text`'s name in `family`, made with its dotted prefixes if new.
    pub fn intern(&self, family: Family, text: &str) -> LinkId {
        let mut name = None;
        for segment in text.split('.') {
            name = Some(self.child(family, name, segment));
        }
        name.expect("split yields a segment")
    }

    /// `rest` (dotted) under `under`, made if new: `under`'s text, a dot, then `rest`.
    pub fn under(&self, under: LinkId, rest: &str) -> LinkId {
        let family = self.family(under);
        let mut name = under;
        for segment in rest.split('.') {
            name = self.child(family, Some(name), segment);
        }
        name
    }

    /// `text`'s name in `family`, if the table holds it.
    pub fn get(&self, family: Family, text: &str) -> Option<LinkId> {
        let mut name = None;
        for segment in text.split('.') {
            name = Some(self.find_child(family, name, segment)?);
        }
        name
    }

    /// `rest` (dotted) under `under`, if the table holds it.
    pub fn find_under(&self, under: LinkId, rest: &str) -> Option<LinkId> {
        let family = self.family(under);
        let mut name = under;
        for segment in rest.split('.') {
            name = self.find_child(family, Some(name), segment)?;
        }
        Some(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_by_parent_and_segment() {
        let names = LinkNames::default();
        let abc = names.intern(Family::Python, "a.b.c");
        let ab = names.get(Family::Python, "a.b").unwrap();
        assert_eq!(names.parent(abc), Some(ab));
        assert_eq!(names.text(abc), "a.b.c");
        assert_eq!(names.segment(abc), "c");
        assert_eq!(names.root(abc), names.get(Family::Python, "a").unwrap());
        assert_eq!(names.under(ab, "c"), abc);
        assert_eq!(names.get(Family::Php, "a.b"), None);
        assert_eq!(names.lineage(abc).count(), 3);
        for i in 0..5000 {
            let id = names.intern(Family::Python, &format!("m{}.x{i}", i % 7));
            assert_eq!(names.text(id), format!("m{}.x{i}", i % 7));
        }
        assert_eq!(names.intern(Family::Python, "a.b.c"), abc);
    }

    /// Threads making the same names at once get one id each, and every name reads back.
    #[test]
    fn names_made_at_once() {
        let names = LinkNames::default();
        let made: Vec<Vec<LinkId>> = std::thread::scope(|scope| {
            let workers = (0..8)
                .map(|_| scope.spawn(|| (0..20_000).map(|i| names.intern(Family::Python, &format!("p{}.q{}.r{i}", i % 13, i % 101))).collect()))
                .collect::<Vec<_>>();
            workers.into_iter().map(|worker| worker.join().unwrap()).collect()
        });
        assert!(made.iter().all(|ids| *ids == made[0]));
        for (i, id) in made[0].iter().enumerate() {
            assert_eq!(names.text(*id), format!("p{}.q{}.r{i}", i % 13, i % 101));
        }
    }
}
