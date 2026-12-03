//! A call graph's own names (design "Reference Graph in One Sweep", P3 step 3a): the names its files' summaries and
//! its links use, numbered densely, made by (family, parent, last segment) and dropped with the graph, not the shared
//! object's `Names`. The links run on all cores and derive names, so the table takes new names through `&self`:
//! entries in chunks that never move (each a `OnceLock`, set once), found through sharded open-addressed tables of
//! integers (`(hash << 32) | id + 1`, 0 empty), a shard's lock held only to probe or place.

use crate::code_rule_dsl::language::Family;
use parking_lot::RwLock;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};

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
const SHARDS: usize = 64;

#[derive(Default)]
struct Shard {
    slots: Vec<u64>,
    len: usize,
}

pub struct LinkNames {
    chunks: [OnceLock<Box<[OnceLock<Entry>]>>; CHUNKS],
    next: AtomicU32,
    shards: Box<[RwLock<Shard>]>,
}

impl Default for LinkNames {
    fn default() -> Self {
        Self {
            chunks: std::array::from_fn(|_| OnceLock::new()),
            next: AtomicU32::new(0),
            shards: (0..SHARDS).map(|_| RwLock::default()).collect(),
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
        self.chunks[chunk].get().and_then(|chunk| chunk[at].get()).expect("a name of this table")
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
    fn probe(&self, slots: &[u64], h: u32, family: Family, parent: u32, segment: &str) -> Result<u32, usize> {
        let mask = slots.len() - 1;
        let mut at = (h as usize >> 6) & mask;
        loop {
            let slot = slots[at];
            if slot == 0 {
                return Err(at);
            }
            if (slot >> 32) as u32 == h && self.is(slot as u32 - 1, family, parent, segment) {
                return Ok(slot as u32 - 1);
            }
            at = (at + 1) & mask;
        }
    }

    /// `segment` under `parent` in `family`, if the table holds it.
    #[inline]
    pub fn find_child(&self, family: Family, parent: Option<LinkId>, segment: &str) -> Option<LinkId> {
        let parent = parent.map_or(NONE, |parent| parent.0);
        let h = hash(family, parent, segment);
        let shard = self.shards[Self::shard(h)].read();
        if shard.slots.is_empty() {
            return None;
        }
        self.probe(&shard.slots, h, family, parent, segment).ok().map(LinkId)
    }

    /// `segment` (no dot) under `parent` in `family`, made if new.
    pub fn child(&self, family: Family, parent: Option<LinkId>, segment: &str) -> LinkId {
        let parent_id = parent.map_or(NONE, |parent| parent.0);
        let h = hash(family, parent_id, segment);
        let lock = &self.shards[Self::shard(h)];
        {
            let shard = lock.read();
            if !shard.slots.is_empty()
                && let Ok(id) = self.probe(&shard.slots, h, family, parent_id, segment)
            {
                return LinkId(id);
            }
        }
        let mut shard = lock.write();
        if shard.slots.is_empty() {
            shard.slots = vec![0; 64];
        }
        let at = match self.probe(&shard.slots, h, family, parent_id, segment) {
            Ok(id) => return LinkId(id),
            Err(at) => at,
        };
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
        let id = self.next.fetch_add(1, Ordering::AcqRel);
        let (chunk, offset) = chunk_of(id);
        let chunk = self.chunks[chunk].get_or_init(|| (0..BASE << chunk).map(|_| OnceLock::new()).collect());
        let set = chunk[offset].set(Entry {
            family,
            parent: parent_id,
            root: if root == NONE { id } else { root },
            segment: start,
            text: text.into_boxed_str(),
        });
        debug_assert!(set.is_ok(), "each id is set once");
        shard.slots[at] = (u64::from(h) << 32) | u64::from(id + 1);
        shard.len += 1;
        if shard.len * 2 > shard.slots.len() {
            let size = shard.slots.len() * 2;
            let old = std::mem::replace(&mut shard.slots, vec![0; size]);
            let mask = size - 1;
            for slot in old.into_iter().filter(|&slot| slot != 0) {
                let mut at = ((slot >> 32) as usize >> 6) & mask;
                while shard.slots[at] != 0 {
                    at = (at + 1) & mask;
                }
                shard.slots[at] = slot;
            }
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
}
