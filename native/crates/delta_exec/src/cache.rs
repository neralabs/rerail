//! An operator's cache, on the host: handles only (P§2, L5, P§11.3; *0736: Operations* §6.1, §10).
//!
//! A delta operator holds one or more cache blocks across its runs, each a mutable block of kind `CACHE`, never
//! frozen, with no generations: one state, mutated in place, its header naming that state. They come into its
//! operations as slots: read for an operation that probes the cache, read-write for one that adds to it, so the
//! regions' checks give the one-writer rule (two operations writing one cache block cannot run together). Its layout
//! and its operations' twins are `rerail_delta_twins::cache`:
//!
//! - `cache_open` (rw the cache): a header open, or naming another state than the run's before, is reset to ∅ where it
//!   lies; then the header is marked open;
//! - `order` (read a layer, rw the cache): a layer's row ids in a column order, with fences, added where a plan probes
//!   the layer so and the cache does not hold them; the cache grows within its reservation (`Capacity(Grow)`);
//! - `cache_commit` (rw the cache): the after state's digest written and the mark cleared, last.
//!
//! Dropping a cache is always correct (L5): a new one is ∅, and its operator's answers do not change.

use crate::dir::{BlockId, Directory};
use crate::op::{Across, Bound, Found, Independence, Inside, Output, Over, ParamsLayout, Phase, Registry, Runner, Signature, Tiling, Unit, Version};
use rerail_blocks::block::kind;
use rerail_blocks::gens::Table;
use rerail_delta_twins::Params;
use rerail_delta_twins::cache::{self as twin, CACHE_BYTES, CacheP, OrderP};

const fn one(name: &'static str, inside: Inside, output: Output, bounds: &'static [Bound]) -> Phase {
    Phase { name, found: Found::Fixed, unit: Unit::Threadgroup, inside, across: Across::Nothing, output, bounds }
}

static OPEN_PHASE: [Phase; 1] = [one("open", Inside::Nothing, Output::InPlace, &[])];
static COMMIT_PHASE: [Phase; 1] = [one("commit", Inside::Nothing, Output::InPlace, &[])];
/// A sort (14) of a layer's ids, with its runs' fences (15), in a group's memory; appended at the cache's cursor, which
/// grows the cache within its reservation.
static ORDER_PHASE: [Phase; 1] = [one("order", Inside::GroupMemory, Output::WriterState, &[Bound::Capacity(Over::Grow)])];

/// The UKL version's shape (`ukl/cache.uglykl`): the entry opened (one lane), the ids ranked in their chunks (a lane
/// an id), merge passes of 16 runs (rounds, bounded at 6 turns: 2^30 ids), the fences (a lane each), the entry
/// counted (one lane).
pub(crate) static ORDER_UKL: [Phase; 5] = [
    Phase { name: "open", unit: Unit::Lane, inside: Inside::Nothing, ..ORDER_PHASE[0] },
    Phase { name: "rank", unit: Unit::Lane, inside: Inside::Nothing, output: Output::ByIndex, bounds: &[], ..ORDER_PHASE[0] },
    Phase { name: "passes", unit: Unit::Lane, inside: Inside::Nothing, across: Across::Rounds, output: Output::ByIndex, bounds: &[Bound::Turns(6)], ..ORDER_PHASE[0] },
    Phase { name: "fences", unit: Unit::Lane, inside: Inside::Nothing, output: Output::ByIndex, bounds: &[], ..ORDER_PHASE[0] },
    Phase { name: "seal", unit: Unit::Lane, inside: Inside::Nothing, bounds: &[], ..ORDER_PHASE[0] },
];

/// `cache_open`: rw the cache: reset to ∅ unless it holds the run's before, then marked open.
pub static CACHE_OPEN: Signature = Signature::of(
    &crate::op::interfaces::CACHE_OPEN,
    ParamsLayout::of::<CacheP>(),
    &OPEN_PHASE,
    Independence::Along("one cache"),
    cache_facts,
);

/// `cache_commit`: rw the cache: the after state's digest, then the mark cleared, last.
pub static CACHE_COMMIT: Signature = Signature::of(
    &crate::op::interfaces::CACHE_COMMIT,
    ParamsLayout::of::<CacheP>(),
    &COMMIT_PHASE,
    Independence::Along("one cache"),
    cache_facts,
);

/// `order`: read a layer · rw the cache.
pub static ORDER: Signature = Signature::of(
    &crate::op::interfaces::ORDER,
    ParamsLayout::of::<OrderP>(),
    &ORDER_PHASE,
    Independence::Not("one order a launch, appended at the cache's cursor"),
    cache_facts,
);

/// A cache's facts by meaning: its header's state, open mark and what the last open found; then each order it holds,
/// by its layer and columns, as its ids and fences; and each document's sizes, by the document. Compared as `Facts`.
pub fn cache_facts(_: &Table<'_>, _: usize, bytes: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
    let mut out = vec![vec![-1, twin::state(bytes) as i64, i64::from(twin::is_open(bytes)), i64::from(twin::held(bytes))]];
    out.extend(
        twin::entries(bytes)
            .filter(|e| !e.index && e.cols.is_empty() && e.layer != twin::DEAD)
            .map(|e| std::iter::once(-2).chain(std::iter::once(i64::from(e.layer))).chain(twin::sizes(bytes, e.layer).unwrap_or(&[]).iter().map(|&n| i64::from(n))).collect()),
    );
    // The index is how they are found, not one of them.
    out.extend(twin::entries(bytes).filter(|e| !e.index && !e.cols.is_empty()).map(|e| {
        let o = twin::order(bytes, e.layer, &e.cols).expect("an entry the cache holds");
        let mut r = vec![i64::from(e.layer)];
        r.extend(e.cols.iter().map(|&c| i64::from(c)));
        r.extend(o.ids.iter().map(|&i| i64::from(i)));
        r.extend(o.fences);
        r
    }));
    out
}

/// A cache body of documents' sizes (a per-file operator's, L1's): each document's rows by output port.
pub struct Sizes;

/// `Sizes` read where they lie.
pub struct SizesRead<'a>(&'a [u8]);

impl SizesRead<'_> {
    /// Document `d`'s sizes, if the cache holds them (a test's reading).
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn of(&self, d: u32) -> Option<&[u32]> {
        twin::sizes(self.0, d)
    }
}

impl crate::contract::CacheBody for Sizes {
    type Read<'a> = SizesRead<'a>;
    fn read(bytes: &[u8]) -> SizesRead<'_> {
        SizesRead(bytes)
    }
}

/// A cache body of orders: layers' row ids in other column orders, with fences (`order`).
pub struct Orders;

/// `Orders` read where they lie.
pub struct OrdersRead<'a>(&'a [u8]);

impl<'a> OrdersRead<'a> {
    /// Layer `layer`'s order by `cols`, if the cache holds it.
    pub fn order(&self, layer: BlockId, cols: &[u16]) -> Option<twin::Order<'a>> {
        twin::order(self.0, layer.0, cols)
    }
}

impl crate::contract::CacheBody for Orders {
    type Read<'a> = OrdersRead<'a>;
    fn read(bytes: &[u8]) -> OrdersRead<'_> {
        OrdersRead(bytes)
    }
}

/// The module's operations declared, each from its UKL interface, and their twins registered as references: the
/// runner's registry (`Runner::new`), the one place they are registered.
pub(crate) fn register(reg: &mut Registry) -> Result<(), String> {
    let open = reg.declare(&CACHE_OPEN)?;
    reg.register_reference(Version::twin(open, "cache_open twin", twin::CACHE_OPEN, &OPEN_PHASE))?;
    let commit = reg.declare(&CACHE_COMMIT)?;
    reg.register_reference(Version::twin(commit, "cache_commit twin", twin::CACHE_COMMIT, &COMMIT_PHASE))?;
    let order = reg.declare(&ORDER)?;
    reg.register_reference(Version::twin(order, "order twin", twin::ORDER, &ORDER_PHASE))?;
    Ok(())
}

/// The state a cache names (AD-003 B3): its operator's inputs' heads (then its want's), whose state digest words the
/// cache's operations read where the heads lie, and the host's own part, its globals' counts. The host compares no
/// digest: `cache_open` does, on the device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CacheKey {
    pub state: u64,
    pub heads: Vec<Option<BlockId>>, // copy: not block data (the heads' ids)
}

impl CacheKey {
    /// A key of no heads: `state` itself (the tests' caches).
    pub fn state(state: u64) -> CacheKey {
        CacheKey { state, heads: Vec::new() }
    }

    fn params(&self) -> Result<CacheP, String> {
        if self.heads.len() > twin::KEY_HEADS {
            return Err(format!("a cache's key of {} heads: it reads at most {}", self.heads.len(), twin::KEY_HEADS));
        }
        let ids: Vec<u32> = self.heads.iter().map(|h| h.map_or(rerail_blocks::layer::NONE, |b| b.0)).collect(); // copy: not block data (the heads' ids)
        Ok(CacheP::of(self.state, &ids))
    }

    /// `op` over the cache block `cache` under this key: its heads reached through a key block that refers to them
    /// (made, referred and frozen for the launch, then let go).
    fn launch(&self, ops: &Runner, dir: &mut Directory, op: &'static Signature, cache: BlockId) -> Result<(), String> {
        let mut p = [0u8; CacheP::SIZE];
        self.params()?.write(&mut p);
        let key = dir.make(kind::CONTROL, 8);
        let refs: Vec<(BlockId, usize)> = self.heads.iter().flatten().map(|&h| (h, rerail_blocks::gens::BODY_AT)).collect(); // copy: not block data (the heads' ids)
        let ran = (|| {
            if !refs.is_empty() {
                ops.refer(dir, key, &refs)?;
            }
            dir.freeze(key)?;
            ops.run(dir, op, &[cache, key], &p, Tiling::WHOLE)
        })();
        dir.release(key);
        ran
    }

    /// Its key, the heads' digest words read on the host (a test's reading: `twin::key`'s).
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn digest(&self, dir: &Directory) -> Result<u64, String> {
        let p = self.params()?;
        let ids: Vec<BlockId> = self.heads.iter().flatten().copied().collect(); // copy: not block data (the heads' ids)
        let l = dir.read("a cache's key", &ids)?;
        let table = l.table();
        Ok(twin::key(&p, |h| table.block(h)))
    }
}

/// A cache block's first capacity, and its reservation (address space only: nothing is resident until written).
pub const CACHE_CAPACITY: usize = 64 << 10;
pub const CACHE_RESERVE: usize = 1 << 30;

/// One block of an operator's cache, by its id: made ∅, kept across runs by the operator's instance, dropped at will.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OpCache(pub BlockId);

impl OpCache {
    /// A new cache block: ∅ (its header names state 0 and no entries).
    pub fn new(dir: &mut Directory) -> OpCache {
        OpCache(dir.make_capped(kind::CACHE, CACHE_BYTES, CACHE_CAPACITY, CACHE_RESERVE))
    }

    /// A run begins: the header marked open, the cache reset to ∅ unless it holds `from`, the state the run starts
    /// from. True when it held it (a test's reading).
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn open(self, ops: &Runner, dir: &mut Directory, from: &CacheKey) -> Result<bool, String> {
        self.begin(ops, dir, from)?;
        Ok(twin::held(dir.read("cache", &[self.0])?.block(0)))
    }

    /// `open`'s launch alone: whether it held `from` is not read (AD-002: a run's writer opens it, and reads nothing).
    pub fn begin(self, ops: &Runner, dir: &mut Directory, from: &CacheKey) -> Result<(), String> {
        from.launch(ops, dir, &CACHE_OPEN, self.0)
    }

    /// A run ends: `to`, the state it made, in the header, and the mark cleared, last.
    pub fn commit(self, ops: &Runner, dir: &mut Directory, to: &CacheKey) -> Result<(), String> {
        to.launch(ops, dir, &CACHE_COMMIT, self.0)
    }

    /// Adds layer `layer`'s order by `cols` to the cache, unless it holds it (`order`).
    pub fn order(self, ops: &Runner, dir: &Directory, layer: BlockId, cols: &[u16]) -> Result<(), String> {
        let mut p = [0u8; OrderP::SIZE];
        twin::order_params(layer.0, cols).write(&mut p);
        ops.run(dir, &ORDER, &[layer, self.0], &p, Tiling::WHOLE)
    }
}

#[cfg(test)]
#[path = "cache_tests.rs"]
mod tests;
