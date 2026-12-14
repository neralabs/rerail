//! A `Journal` block: a wave's writes, in a file (decision 0260 §8). Each entry is written where it is kept, by its
//! maker (`Journal::add_entry`, or `place` and the maker's own writes), never built elsewhere and moved in. The
//! block is frozen (truncated, header last), and the OS writes the pages back.
//! A journal that does not check when read back (not frozen, or short) is refused, and its wave is redone.

use crate::block::{Block, Frozen, kind};
use crate::chunk::MemoEntry;
use crate::relation::{self, Relation, RelationW, Spec, View};
use rerail_delta_core::flat::{Rel, RelSpan};
use crate::structure;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering::{AcqRel, Acquire}};

structure! {
    /// One memo entry's place: its document key and content digest, its range, and its offset.
    pub struct EntryLoc {
        pub key: u32,
        pub pad: u32,
        pub digest: u64,
        pub start: u64,
        pub end: u64,
        pub entry: u64,
    }
}

structure! {
    pub struct JournalRoot {
        pub n: AtomicU32,
        pub pad: u32,
        pub entries: RelSpan<EntryLoc>,
    }
}

pub struct Journal {
    pub block: Block,
    /// One entry written at a time, so that each entry's bytes are one range (its `EntryLoc`).
    one: Mutex<()>,
}

impl Journal {
    pub fn create(path: &Path, reserve: usize, cap: usize) -> std::io::Result<Journal> {
        let block = Block::file(path, kind::JOURNAL, reserve)?;
        init(&block, cap);
        Ok(Journal { block, one: Mutex::new(()) })
    }

    /// Writes one document's memo entry where it is kept, under `key` and `digest`: for each of `rels`, the rows
    /// `ids` of `from`, in that order, a relation of the entry frozen with its spec. The entry is the journal's stored
    /// form of those rows, as a kept file's packed rows are (decision 0353 row 12). Safe from many threads at once.
    pub fn add_entry(&self, key: u32, digest: u64, rels: &[(&Spec, View<'_>, &[u32])]) {
        let _one = self.one.lock().unwrap();
        let b = &self.block;
        let start = b.mark(64);
        let e: *mut MemoEntry = b.alloc_t(1);
        let tbl: *mut Rel<Relation> = b.alloc_t(rels.len().max(1));
        let lock = Mutex::new(());
        for (i, (spec, from, ids)) in rels.iter().enumerate() {
            let r = Relation::create(b, spec, None);
            let w = relation::RelW { block: b, rel: r, lock: &lock };
            let a = from.arity();
            let mut row = [0i64; 8];
            assert!(a <= row.len(), "an entry's relation of {a} columns");
            for &id in *ids {
                for (c, v) in row[..a].iter_mut().enumerate() {
                    *v = from.get(id, c);
                }
                w.push(&row[..a]);
            }
            relation::freeze(b, r, spec, None);
            // SAFETY: row `i` of the table just allocated.
            unsafe { b.rel(tbl.add(i), r) };
        }
        // SAFETY: the entry just allocated, written before its place is recorded.
        unsafe {
            (*e).key = key;
            (*e).nrel = rels.len() as u32;
            (*e).digest = digest;
            b.span(&raw const (*e).rels, tbl, rels.len());
        }
        record(b, EntryLoc { key, pad: 0, digest, start: start as u64, end: b.used() as u64, entry: b.offset_of(e) as u64 });
    }

    pub fn freeze(self) -> Frozen {
        self.block.freeze()
    }
}

/// Makes `block` (a journal's kind, just made: a file, or a deferrable slab of the pool) a journal of room for
/// `cap` entries.
pub fn init(block: &Block, cap: usize) {
    let root: *mut JournalRoot = block.alloc_t(1);
    let locs: *mut EntryLoc = block.alloc_t(cap.max(1));
    unsafe { block.span(&raw const (*root).entries, locs, cap.max(1)) };
    block.set_root(root);
}

/// Records an entry's place in the journal's table.
fn record(journal: &Block, loc: EntryLoc) {
    let root: &JournalRoot = journal.root();
    let entries = root.entries.as_slice_in(journal.extent_bytes());
    let i = root.n.fetch_add(1, AcqRel) as usize;
    assert!(i < entries.len(), "journal entries past its capacity");
    // SAFETY: the slot was just claimed: nothing reads it before this one write.
    unsafe { *(entries.as_ptr().add(i) as *mut EntryLoc) = loc };
}

/// Room for one entry of `len` bytes in a journal block (`init`) at `align`, its place recorded under `key` and
/// `digest`: its offset, the caller to write it (`Block::ptr`) before the block is sealed. `None` when the block
/// has no room for it (or its table none for another entry). Safe from many threads at once.
pub fn place(journal: &Block, len: usize, align: usize, key: u32, digest: u64) -> Option<usize> {
    let root: &JournalRoot = journal.root();
    if root.n.load(Acquire) as usize >= root.entries.len() {
        return None;
    }
    let dst = journal.try_alloc(len, align)?;
    record(journal, EntryLoc { key, pad: 0, digest, start: dst as u64, end: (dst + len) as u64, entry: dst as u64 });
    Some(dst)
}

/// The bytes `init`, `cap` entries and `place`s of `lens` at `align` take, at most: a block's reservation for them.
pub fn reserve_for(cap: usize, lens: impl Iterator<Item = usize>, align: usize) -> usize {
    let head = size_of::<crate::block::Header>().next_multiple_of(8) + size_of::<JournalRoot>().next_multiple_of(8) + cap.max(1) * size_of::<EntryLoc>();
    head + lens.map(|l| l + align).sum::<usize>() + align
}

pub fn entries(b: &Block) -> &[EntryLoc] {
    let r: &JournalRoot = b.root();
    let entries = r.entries.as_slice_in(b.extent_bytes());
    let n = (r.n.load(Acquire) as usize).min(entries.len());
    &entries[..n]
}

pub fn open(path: &Path) -> Result<Frozen, String> {
    Block::open_file(path, kind::JOURNAL)
}
