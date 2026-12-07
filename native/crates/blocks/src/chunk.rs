//! A `Chunk` block: a chunk's documents and every relation made from them, and the memo entries its documents hit.
//! It is a `Facts` block of kind `CHUNK` whose root also holds `docs` and `hits`.
//!
//! A document's tape and a memo entry are read where they lie, never copied in. The chunk names each by a reference
//! of two parts (decision 0736, *Block References Across Blocks*): the block it lies in, by its row in the table of
//! blocks the chunk's readers bind (`Bound`: its documents' tapes, the journals its hits are in), and a byte offset
//! there. No address is in the block, so it reads the same wherever each block is placed.
//!
//! A memo entry is one document's rows of the relations the memo keeps, as relations of their own, written where
//! they are kept: in the journal (`journal::Journal::add_entry`).

use crate::block::{Frozen, Block, kind};
use crate::facts::{Facts, Schema, root_of};
use rerail_delta_core::flat::{Rel, RelSpan};
use crate::relation::{Relation, View};
use crate::structure;
use std::sync::Arc;

structure! {
    /// Bytes in another block: the block, by its row in the readers' table (`Bound`), and their offset there.
    pub struct Far { pub block: u32, pub at: u32 }
}

structure! {
    /// One document: its key, and its tape's columns where the tape lies.
    pub struct Doc {
        pub key: u32,
        pub nodes: u32,
        pub kind: Far,
        pub parent: Far,
        pub name: Far,
    }
}

structure! {
    pub struct MemoEntry {
        pub key: u32,
        pub nrel: u32,
        pub digest: u64,
        pub rels: RelSpan<Rel<Relation>>,
    }
}

impl MemoEntry {
    pub fn rel(&self, i: usize) -> View<'_> {
        View::full(self.rels.as_slice()[i].get().expect("entry relation"))
    }

    /// Relation `i` of this memo entry, bounds-checked against the backing block slice `base` when `!TRUST_MAPPED`.
    pub fn rel_in<'a>(&'a self, base: &'a [u8], i: usize) -> View<'a> {
        View::full(self.rels.as_slice_in(base)[i].get_in(base).expect("entry relation"))
    }
}

/// The blocks a chunk's references name, by row: the table its readers bind, as a launch binds its slots.
pub type Bound<'a> = &'a [Frozen];

/// `n` `T`s at `f`, where they lie in the block `bound` names.
fn far<'t, T>(bound: Bound<'t>, f: &Far, n: usize) -> &'t [T] {
    let b = &bound[f.block as usize];
    let start = f.at as usize;
    let span = n.checked_mul(size_of::<T>()).expect("Far length overflow");
    let end = start.checked_add(span).expect("Far offset overflow");
    let bytes = b.bytes(start, end);
    assert!(bytes.as_ptr().cast::<T>().is_aligned(), "a reference at {} of block row {}, unaligned", f.at, f.block);
    // SAFETY: in the block's written bytes, aligned, and the block frozen: nothing writes them while it is bound.
    unsafe { std::slice::from_raw_parts(bytes.as_ptr().cast::<T>(), n) }
}

impl Doc {
    pub fn kind<'t>(&self, bound: Bound<'t>) -> &'t [u16] {
        far(bound, &self.kind, self.nodes as usize)
    }

    pub fn parent<'t>(&self, bound: Bound<'t>) -> &'t [u32] {
        far(bound, &self.parent, self.nodes as usize)
    }

    pub fn name<'t>(&self, bound: Bound<'t>) -> &'t [u32] {
        far(bound, &self.name, self.nodes as usize)
    }
}

/// A document as a chunk is handed it: its key and node count, and its tape's three columns, each an offset in the
/// block at row `block` of the chunk's table.
pub struct DocIn {
    pub key: u32,
    pub nodes: u32,
    pub block: u32,
    pub kind: usize,
    pub parent: usize,
    pub name: usize,
}

/// A reference to `at` of the block at row `block`: past 32 bits it is refused (a tape block past 4 GiB).
fn far_of(block: u32, at: usize) -> Far {
    Far { block, at: u32::try_from(at).unwrap_or_else(|_| panic!("a reference at {at} of block row {block}, past 32 bits")) }
}

/// Opens a chunk for its documents and up to `nhits` memo hits.
pub fn open(schema: Arc<Schema>, reserve: usize, docs: &[DocIn], nhits: usize) -> Facts {
    let f = Facts::open(kind::CHUNK, 0, schema, reserve, None);
    let b = &f.block;
    let dp: *mut Doc = b.alloc_t(docs.len().max(1));
    let hp: *mut Far = b.alloc_t(nhits.max(1));
    for (i, d) in docs.iter().enumerate() {
        // SAFETY: row `i` of the documents just allocated, written before the block is read.
        unsafe {
            *dp.add(i) = Doc { key: d.key, nodes: d.nodes, kind: far_of(d.block, d.kind), parent: far_of(d.block, d.parent), name: far_of(d.block, d.name) };
        }
    }
    let root = root_of(b) as *const _ as *mut crate::facts::FactsRoot;
    unsafe {
        b.span(&raw const (*root).docs, dp, docs.len());
        b.span(&raw const (*root).hits, hp, nhits);
    }
    f
}

pub fn docs(b: &Block) -> &[Doc] {
    root_of(b).docs.as_slice_in(b.extent_bytes())
}

/// The memo entries the chunk's documents hit, where they lie in the journals `bound` names.
pub fn hits<'b, 't>(b: &'b Block, bound: Bound<'t>) -> impl Iterator<Item = &'t MemoEntry> + use<'b, 't> {
    let r = root_of(b);
    let hits = r.hits.as_slice_in(b.extent_bytes());
    let nhits = (r.nhits.load(std::sync::atomic::Ordering::Acquire) as usize).min(hits.len());
    hits[..nhits].iter().map(move |h| &far::<MemoEntry>(bound, h, 1)[0])
}

/// Records a hit among the chunk's: the entry at `entry` of the journal at row `journal` of its table, read there.
pub fn add_hit(f: &Facts, journal: u32, entry: usize) {
    let root = root_of(&f.block);
    let i = root.nhits.fetch_add(1, std::sync::atomic::Ordering::AcqRel) as usize;
    assert!(i < root.hits.len(), "hits past the chunk's room for them");
    // SAFETY: slot `i` was just claimed: nothing reads it before this one write.
    unsafe { *(root.hits.as_ptr().add(i) as *mut Far) = far_of(journal, entry) };
}
