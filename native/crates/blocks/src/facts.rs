//! A `Facts` block: a phase's relations (or a run's outputs: the same form), in stratum order. Each stratum's
//! structures are one range of the block, because they are all written while that stratum runs.
//!
//! A `Facts` block is full, or a delta of a full one (its `base`). A delta is cumulative: the next run carries
//! it forward into a new delta of the same base. It has no roll-up of its own: the roll-up is the trace's
//! (decision 0736 O5, *Delta-first engine primitives* §13: "its own full/cumulative-delta roll-up goes"), geometric,
//! merging layers as they fill and reading the rest where they lie.

use crate::relation::RelationW;
use crate::block::{Block, Frozen, kind};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_delta_core::flat::{Rel, RelSpan};
use crate::relation::{self, FreezeStats, RelW, Relation, Spec, View};
use crate::structure;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
pub struct RelDef {
    pub name: String,
    pub stratum: usize,
    pub spec: Spec,
}

/// The relations a block holds: by number, each in its stratum. The program owns it; blocks hold numbers.
#[derive(Debug)]
pub struct Schema {
    pub rels: Vec<RelDef>,
    pub nstrata: usize,
}

impl Schema {
    pub fn id(&self, name: &str) -> usize {
        self.rels.iter().position(|r| r.name == name).unwrap_or_else(|| panic!("no relation {name}"))
    }

    pub fn in_stratum(&self, s: usize) -> impl Iterator<Item = usize> + '_ {
        self.rels.iter().enumerate().filter(move |(_, r)| r.stratum == s).map(|(i, _)| i)
    }
}

structure! {
    pub struct Range { pub start: AtomicU64, pub end: AtomicU64 }
}

structure! {
    pub struct FactsRoot {
        pub phase: u32,
        pub nrel: u32,
        pub rels: RelSpan<Rel<Relation>>,
        pub strata: RelSpan<Range>,
        /// A chunk's documents (empty in a phase's facts).
        pub docs: RelSpan<crate::chunk::Doc>,
        /// A chunk's memo hits, each its entry where it lies in a journal; `nhits` of them used.
        pub hits: RelSpan<crate::chunk::Far>,
        pub nhits: AtomicU32,
        pub pad: u32,
    }
}

/// An open `Facts` block: one run writes it.
pub struct Facts {
    pub block: Block,
    pub schema: Arc<Schema>,
    locks: Vec<Mutex<()>>,
    pub base: Option<FrozenFacts>,
}

/// A frozen `Facts` block, and the full block it is a delta of.
#[derive(Clone)]
pub struct FrozenFacts {
    pub block: Frozen,
    pub schema: Arc<Schema>,
    pub base: Option<Box<FrozenFacts>>,
}

pub fn root_of(b: &Block) -> &FactsRoot {
    b.root()
}

fn rel_in(b: &Block, r: usize) -> Option<&Relation> {
    let ext = b.extent_bytes();
    root_of(b).rels.as_slice_in(ext)[r].get_in(ext)
}

impl Range {
    pub fn get(&self) -> (usize, usize) {
        (self.start.load(Relaxed) as usize, self.end.load(Relaxed) as usize)
    }

    pub fn set(&self, start: usize, end: usize) {
        self.start.store(start as u64, Relaxed);
        self.end.store(end as u64, Relaxed);
    }
}

impl Facts {
    /// A new block: full, or a delta of `base` (which must be full).
    pub fn open(kind: u32, phase: u32, schema: Arc<Schema>, reserve: usize, base: Option<FrozenFacts>) -> Facts {
        if let Some(b) = &base {
            assert!(b.base.is_none(), "a delta names a full block, never another delta");
        }
        let block = crate::alloc::host(kind, reserve);
        let root: *mut FactsRoot = block.alloc_t(1);
        let rels: *mut Rel<Relation> = block.alloc_t(schema.rels.len());
        let strata: *mut crate::facts::Range = block.alloc_t(schema.nstrata);
        unsafe {
            (*root).phase = phase;
            (*root).nrel = schema.rels.len() as u32;
            block.span(&raw const (*root).rels, rels, schema.rels.len());
            block.span(&raw const (*root).strata, strata, schema.nstrata);
            if base.is_some() {
                block.header_mut().delta = 1;
            }
        }
        block.set_root(root);
        let locks = (0..schema.rels.len()).map(|_| Mutex::new(())).collect();
        Facts { block, schema, locks, base }
    }

    pub fn full(phase: u32, schema: Arc<Schema>, reserve: usize) -> Facts {
        Facts::open(kind::FACTS, phase, schema, reserve, None)
    }

    pub fn root(&self) -> &FactsRoot {
        root_of(&self.block)
    }

    fn strata(&self) -> &[crate::facts::Range] {
        self.root().strata.as_slice_in(self.block.extent_bytes())
    }

    pub fn begin(&self, s: usize) {
        self.strata()[s].start.store(self.block.mark(64) as u64, Relaxed);
    }

    pub fn end(&self, s: usize) {
        self.strata()[s].end.store(self.block.used() as u64, Relaxed);
    }

    fn base_rel(&self, r: usize) -> Option<&Relation> {
        self.base.as_ref().map(|b| b.rel(r))
    }

    /// Makes relation `r` in the current stratum: a delta of the base's `r` when this block is a delta.
    pub fn create(&self, r: usize) -> &Relation {
        assert!(self.rel(r).is_none(), "{} made twice", self.schema.rels[r].name);
        let rel = Relation::create(&self.block, &self.schema.rels[r].spec, self.base_rel(r));
        let slot = &self.root().rels.as_slice()[r] as *const Rel<Relation> as *mut Rel<Relation>;
        unsafe { self.block.rel(slot, rel) };
        rel
    }

    pub fn rel(&self, r: usize) -> Option<&Relation> {
        rel_in(&self.block, r)
    }

    /// Relation `r` as readers see it: this block's, over its base's.
    pub fn view(&self, r: usize) -> View<'_> {
        View::new(self.base_rel(r), self.rel(r).unwrap_or_else(|| panic!("{} not made", self.schema.rels[r].name)))
    }

    pub fn w(&self, r: usize) -> RelW<'_> {
        RelW { block: &self.block, rel: self.rel(r).expect("made"), lock: &self.locks[r] }
    }

    pub fn freeze_rel(&self, r: usize) -> FreezeStats {
        relation::freeze(&self.block, self.rel(r).expect("made"), &self.schema.rels[r].spec, self.base_rel(r))
    }

    /// Makes relation `r` by carrying `old`'s (a delta of the same base) forward, open for this run's changes:
    /// its rows pushed again in id order and its kills repeated, so every id stays what it was.
    pub fn carry(&self, old: &FrozenFacts, r: usize) -> usize {
        let rel = self.create(r);
        let o = old.rel(r);
        assert_eq!(o.base_rows, rel.base_rows);
        let w = self.w(r);
        let a = o.arity as usize;
        let mut flat = Vec::with_capacity(o.rows.len() as usize * a);
        for i in 0..o.rows.len() {
            for c in 0..a {
                flat.push(o.rows.get(i, c));
            }
        }
        w.extend(&flat);
        for id in 0..o.base_rows + o.rows.len() {
            if o.dead_bit(id) {
                w.kill(id);
            }
        }
        o.rows.value_bytes() + o.dead.len() * 8
    }

    pub fn freeze(self) -> FrozenFacts {
        for (r, d) in self.schema.rels.iter().enumerate() {
            if let Some(rel) = self.rel(r) {
                assert!(rel.is_frozen(), "{} still open at the block's freeze", d.name);
            }
        }
        FrozenFacts { block: self.block.freeze(), schema: self.schema, base: self.base.map(Box::new) }
    }
}

impl FrozenFacts {
    pub fn rel(&self, r: usize) -> &Relation {
        rel_in(&self.block, r).unwrap_or_else(|| panic!("{} not in the block", self.schema.rels[r].name))
    }

    pub fn view(&self, r: usize) -> View<'_> {
        View::new(self.base.as_ref().map(|b| b.rel(r)), self.rel(r))
    }

    pub fn is_delta(&self) -> bool {
        self.base.is_some()
    }

    /// Whether stratum `s` of this delta changes its base: rows added or killed.
    pub fn changed(&self, s: usize) -> bool {
        self.schema.in_stratum(s).any(|r| {
            let rel = self.rel(r);
            !rel.rows.is_empty() || !rel.killed.is_empty()
        })
    }
}
