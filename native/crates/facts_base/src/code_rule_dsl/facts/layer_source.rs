//! Zero-copy `Source` adapter over committed `rerail_blocks::layer::Layer` blocks (decision 0736, Option A).
//!
//! A `LayerBlock` holds a `Frozen` `rerail_blocks::block::Block` (either mmap'd read-only from a `.blk` file via
//! `Block::open_file` or frozen in anonymous memory) whose body is a committed `LayerHead` (`LAYER_MAGIC`, `COMMITTED`).
//! Its `LayerSource` exposes:
//! - `in_block()` -> `Some(InBlock)` pointing directly at `head.rows`'s `rerail_blocks::relation::Relation` so both CPU
//!   (`setfix`) and GPU (`device_metal`, via `DevRel::in_block`) read the block in place with zero copy;
//! - `statistics()` -> O(1) column `(rows, ndv, sq, sq)` directly from the `Layer`'s embedded `Sketch`es;
//! - `col_bounds()` -> O(1) `[min, max]` directly from the `Layer`'s `ColStats`;
//! - `lookup()` / `lookup_all()` -> O(log n) searches over canonical prefix order (`prefix_range`), fenced/printed
//!   sorted orders (`order_range`), and partition index (`part_rows`), gated by any Bloom index (`may_hold`);
//! - `part_range()` / `part_entry()` -> O(log P) per-partition access (`doc_id` slices and digests).

use super::rows::{Facts, InBlock};
use super::vtab::Source;
use rerail_blocks::block::{Block, Frozen, kind};
use rerail_blocks::layer::{ENC_OPEN, Layer, Shape, write_open_layer};
use rerail_blocks::vector::Vector;
use std::ops::Range;
use std::path::Path;
use std::sync::Arc;

/// A committed single-layer `rerail_blocks::layer::Layer` block held frozen in memory or mmap'd from a `.blk` file.
#[derive(Clone)]
pub struct LayerBlock {
    frozen: Frozen,
    facts: Arc<Facts>,
    rows_at: usize,
    arity: usize,
    len: usize,
    open: bool,
    state_digest: u64,
    nparts: usize,
    partition_col: Option<usize>,
    order_col0: usize,
}

impl LayerBlock {
    /// Opens a frozen `.blk` `Layer` file read-only via mmap (`Block::open_file`) and validates its `LayerHead`.
    pub fn open(path: &Path) -> Result<Self, String> {
        let frozen = Block::open_file(path, kind::FACTS)?;
        Self::from_frozen(frozen)
    }

    /// Wraps an already-frozen `Block` whose body is a committed `Layer`.
    pub fn from_frozen(frozen: Frozen) -> Result<Self, String> {
        let bytes = frozen.bytes(0, frozen.used());
        let layer = Layer::new(bytes).map_err(|e| e.to_string())?;
        let head = layer.head;
        let arity = head.shape.arity();
        let len = layer.n();
        let open = head.shape.encoding == ENC_OPEN;
        let rows_at = head.rows as usize;
        let state_digest = head.state_digest;
        let nparts = head.nparts as usize;
        let partition_col = head.shape.partition();
        let order_col0 = usize::from(head.shape.order()[0]);
        let facts = Facts::from_frozen(frozen.clone());
        Ok(Self {
            frozen,
            facts,
            rows_at,
            arity,
            len,
            open,
            state_digest,
            nparts,
            partition_col,
            order_col0,
        })
    }

    /// Writes a new committed `Layer` block (disk-backed if `path` is `Some`, anonymous memory if `None`) and returns
    /// it wrapped as a `LayerBlock`.
    pub fn write(
        path: Option<&Path>,
        shape: &Shape,
        n: usize,
        already_sorted: bool,
        build_indexes: bool,
        get_cell: &(impl Fn(usize, usize) -> i64 + Sync),
    ) -> Result<Self, String> {
        let frozen = write_open_layer(path, shape, n, already_sorted, build_indexes, get_cell)?;
        Self::from_frozen(frozen)
    }

    /// Borrows the committed `Layer` view directly over the frozen block bytes.
    #[inline]
    pub fn layer(&self) -> Layer<'_> {
        Layer::new(self.frozen.bytes(0, self.frozen.used())).expect("validated committed layer")
    }

    /// Underlying frozen block handle.
    pub fn frozen(&self) -> &Frozen {
        &self.frozen
    }

    pub fn arity(&self) -> usize {
        self.arity
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn state_digest(&self) -> u64 {
        self.state_digest
    }

    pub fn nparts(&self) -> usize {
        self.nparts
    }

    pub fn partition_col(&self) -> Option<usize> {
        self.partition_col
    }

    /// O(log P) range of own row IDs belonging to partition `part`.
    pub fn part_rows(&self, part: i64) -> Range<u32> {
        self.layer().part_rows(part)
    }

    /// O(log P) partition summary `(digest, added, gone)` for `part`, if present.
    pub fn part_entry(&self, part: i64) -> Option<(u64, u32, u32)> {
        self.layer().part_entry(part)
    }

    /// Reads cell `(row, col)` directly from the frozen block.
    #[inline]
    pub fn get(&self, row: u32, col: usize) -> i64 {
        self.layer().get(row, col)
    }

    /// Reads row `row` into `out` (`out.len() == self.arity`).
    #[inline]
    pub fn row_into(&self, row: u32, out: &mut [i64]) {
        let l = self.layer();
        for (c, slot) in out.iter_mut().enumerate() {
            *slot = l.get(row, c);
        }
    }

    /// Zero-copy `Source` over this `LayerBlock` with column names `names`.
    pub fn source(&self, names: Vec<String>) -> Arc<dyn Source> {
        debug_assert_eq!(names.len(), self.arity);
        Arc::new(LayerSource { block: self.clone(), names, shared_inrels: parking_lot::Mutex::new(Vec::new()) })
    }

    /// `InBlock` pointing at the `Layer`'s open `Relation` for CPU/GPU in-place binding.
    pub fn in_block(&self) -> Option<InBlock> {
        if !self.open {
            return None;
        }
        Some(InBlock {
            facts: Arc::clone(&self.facts),
            at: self.rows_at,
            rows: self.len as u32,
            dead: 0,
            kills: None,
            part: None,
        })
    }
}

/// `Source` implementation backed directly by a committed `LayerBlock`.
pub struct LayerSource {
    block: LayerBlock,
    names: Vec<String>,
    /// Shared per-`(base, types)` `Arc<InRel>` cache so all chunk workers reading a phase export
    /// share its `idx` (`SortedHash`, `Order`, block indexes) instead of rebuilding them per chunk.
    shared_inrels: parking_lot::Mutex<Vec<(bool, Vec<u8>, Arc<dyn std::any::Any + Send + Sync>)>>,
}

impl LayerSource {
    pub fn block(&self) -> &LayerBlock {
        &self.block
    }

    /// Look up or build a shared `Arc<T>` keyed by `(base, types)` for concurrent chunk workers.
    pub fn shared_inrel<T: Send + Sync + 'static>(&self, base: bool, types: &[u8], make: impl FnOnce() -> Arc<T>) -> Arc<T> {
        let mut cache = self.shared_inrels.lock();
        if let Some((_, _, any)) = cache.iter().find(|(b, t, _)| *b == base && t.as_slice() == types)
            && let Some(got) = Arc::clone(any).downcast::<T>().ok()
        {
            return got;
        }
        let built = make();
        cache.push((base, types.to_vec(), Arc::clone(&built) as Arc<dyn std::any::Any + Send + Sync>));
        built
    }
}

impl Source for LayerSource {
    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }

    fn kept(&self) -> bool {
        true
    }

    fn laid(&self) -> rerail_blocks::order::Laid {
        if self.block.len == 0 {
            return rerail_blocks::order::Laid::no_rows();
        }
        let l = self.block.layer();
        let ord: Vec<usize> = l.head.shape.order().iter().map(|&c| usize::from(c)).collect();
        rerail_blocks::order::Laid::one(
            self.block.len as u32,
            rerail_blocks::order::Order::on(ord[0], &ord[1..]),
        )
    }

    fn sorted_range(&self, column: usize, value: i64) -> Option<Range<u32>> {
        if column != self.block.order_col0 && self.block.partition_col != Some(column) {
            return None;
        }
        let l = self.block.layer();
        if self.block.partition_col == Some(column) {
            Some(l.part_rows(value))
        } else {
            l.prefix_range(&[column as u16], &[value])
        }
    }

    fn revision(&self) -> Option<u64> {
        Some(self.block.state_digest)
    }

    fn columns(&self) -> Vec<String> {
        self.names.clone()
    }

    fn len(&self) -> usize {
        self.block.len
    }

    #[inline]
    fn value(&self, row: usize, column: usize) -> i64 {
        self.block.layer().get(row as u32, column)
    }

    fn row_at(&self, row: usize, columns: &[usize], out: &mut [i64]) {
        let l = self.block.layer();
        let id = row as u32;
        for (slot, &c) in out.iter_mut().zip(columns) {
            *slot = l.get(id, c);
        }
    }

    fn for_rows_in(&self, range: Range<usize>, columns: &[usize], each: &mut dyn FnMut(usize, &[i64]) -> bool) {
        let l = self.block.layer();
        let end = range.end.min(self.block.len);
        let mut row = vec![0i64; columns.len()];
        for r in range.start..end {
            let id = r as u32;
            for (slot, &c) in row.iter_mut().zip(columns) {
                *slot = l.get(id, c);
            }
            if !each(r, &row) {
                return;
            }
        }
    }

    fn in_block(&self) -> Option<InBlock> {
        self.block.in_block()
    }

    fn col_bounds(&self, column: usize) -> Option<[i64; 2]> {
        let l = self.block.layer();
        let s = l.rows.stats.as_slice().get(column)?;
        Some([s.min, s.max])
    }

    fn statistics(&self) -> Option<Vec<(String, i64, i64, i64, i64)>> {
        let l = self.block.layer();
        let rows = self.block.len as i64;
        let mut out = Vec::with_capacity(self.names.len());
        for (c, name) in self.names.iter().enumerate() {
            let Some(reading) = l.reading(c) else {
                return None;
            };
            let ndv = (reading.ndv as i64).min(rows).max(i64::from(rows > 0));
            let sq = (reading.sq as i64).max(rows);
            out.push((name.clone(), rows, ndv, sq, sq));
        }
        Some(out)
    }

    fn indexed(&self, c: usize) -> bool {
        if c == self.block.order_col0 || self.block.partition_col == Some(c) {
            return true;
        }
        let l = self.block.layer();
        let cu = c as u16;
        l.rows.orders().any(|x| {
            let ix = l.rows.index_at(x);
            ix.ncols >= 1 && ix.key[0] == cu
        })
    }

    fn lookup(&self, c: usize, values: &[i64]) -> Option<Vector<usize>> {
        if !self.indexed(c) {
            return None;
        }
        let l = self.block.layer();
        let cu = c as u16;
        let mut out = Vector::new();
        for &v in values {
            if !l.may_hold(&[cu], &[v]) {
                continue;
            }
            if self.block.partition_col == Some(c) {
                let r = l.part_rows(v);
                out.extend((r.start..r.end).map(|id| id as usize));
            } else if let Some(r) = l.prefix_range(&[cu], &[v]) {
                out.extend((r.start..r.end).map(|id| id as usize));
            } else if let Some(ids) = l.order_range(&[cu], &[v]) {
                out.extend(ids.iter().map(|&id| id as usize));
            } else {
                return None;
            }
        }
        if values.len() > 1 {
            out.sort_unstable();
            out.dedup();
        }
        Some(out)
    }

    fn lookup_all(&self, equal: &[(usize, i64)]) -> Option<Vector<usize>> {
        if equal.is_empty() {
            return None;
        }
        let l = self.block.layer();
        let cols: Vec<u16> = equal.iter().map(|&(c, _)| c as u16).collect();
        let key: Vec<i64> = equal.iter().map(|&(_, v)| v).collect();
        if !l.may_hold(&cols, &key) {
            return Some(Vector::new());
        }
        if let Some(r) = l.prefix_range(&cols, &key) {
            return Some((r.start..r.end).map(|id| id as usize).collect());
        }
        if let Some(ids) = l.order_range(&cols, &key) {
            let mut out: Vector<usize> = ids.iter().map(|&id| id as usize).collect();
            out.sort_unstable();
            return Some(out);
        }
        None
    }

    fn estimated_matches(&self, c: usize, batch: bool) -> usize {
        let ndv = self
            .block
            .layer()
            .reading(c)
            .map(|r| (r.ndv as usize).max(1))
            .unwrap_or(1);
        let one = self.block.len.div_ceil(ndv);
        if batch { one * 8 } else { one }
    }
}

/// Run-scoped, sharded per-document cache shared across phases of the same outer corpus run
/// (e.g., `sources` -> `py_names` -> `main`): shares `python.scopes` cone outputs and Python string annotations
/// without recomputing identical per-file analysis across phases. Automatically dropped when the outer run ends.
#[derive(Clone, Default)]
pub struct RunDocCache(Option<Arc<RunDocCacheInner>>);

struct RunDocCacheInner {
    shards: [parking_lot::Mutex<rustc_hash::FxHashMap<(&'static str, [u8; 32], u64), (Arc<dyn std::any::Any + Send + Sync>, usize)>>; 16],
    bytes: std::sync::atomic::AtomicUsize,
    writing: std::sync::atomic::AtomicBool,
}

impl Default for RunDocCacheInner {
    fn default() -> Self {
        Self {
            shards: std::array::from_fn(|_| parking_lot::Mutex::new(rustc_hash::FxHashMap::default())),
            bytes: std::sync::atomic::AtomicUsize::new(0),
            writing: std::sync::atomic::AtomicBool::new(true),
        }
    }
}

impl RunDocCache {
    /// Binds a fresh `RunDocCache` for the outer corpus run if none is already bound.
    pub fn enter() -> Option<rerail_prof::code_rule_dsl::logic::profile::Bound> {
        let cur = crate::code_rule_dsl::logic::profile::bound::<Self>();
        if cur.0.is_some() {
            return None;
        }
        Some(crate::code_rule_dsl::logic::profile::bind(Self(Some(Arc::new(RunDocCacheInner::default())))))
    }

    /// Disables further writes (called once upstream phases finish and `main` begins, so `main` only reads).
    pub fn stop_writing() {
        if let Some(inner) = crate::code_rule_dsl::logic::profile::bound::<Self>().0 {
            inner.writing.store(false, std::sync::atomic::Ordering::Release);
        }
    }

    /// Returns whether the cache is currently accepting writes (true during upstream phases).
    pub fn is_writing() -> bool {
        crate::code_rule_dsl::logic::profile::bound::<Self>()
            .0
            .is_some_and(|inner| inner.writing.load(std::sync::atomic::Ordering::Acquire))
    }

    /// Looks up a cached value for `(kind, digest, extra)`.
    pub fn get<T: Send + Sync + 'static>(kind: &'static str, digest: [u8; 32], extra: u64) -> Option<Arc<T>> {
        let inner = crate::code_rule_dsl::logic::profile::bound::<Self>().0?;
        let shard = usize::from(digest[0]) & 15;
        let map = inner.shards[shard].lock();
        let (val, _) = map.get(&(kind, digest, extra))?;
        Arc::clone(val).downcast::<T>().ok()
    }

    /// Inserts a value if writing is active and total cache bytes stay within the budget-scaled cap.
    pub fn put<T: Send + Sync + 'static>(kind: &'static str, digest: [u8; 32], extra: u64, val: Arc<T>, est_bytes: usize) {
        let Some(inner) = crate::code_rule_dsl::logic::profile::bound::<Self>().0 else { return };
        if !inner.writing.load(std::sync::atomic::Ordering::Acquire) {
            return;
        }
        let cap = rerail_accel::budget::share(256 << 20);
        let cur = inner.bytes.load(std::sync::atomic::Ordering::Relaxed);
        if cur.saturating_add(est_bytes) > cap {
            return;
        }
        let shard = usize::from(digest[0]) & 15;
        let mut map = inner.shards[shard].lock();
        if map.insert((kind, digest, extra), (val, est_bytes)).is_none() {
            inner.bytes.fetch_add(est_bytes, std::sync::atomic::Ordering::Relaxed);
        }
    }
}

/// Run-scoped shared `WorkingSet` of parsed `(Arc<core::Facts>, Option<TapeDoc>)` across phases (`sources`,
/// `py_names`, `main`), bounded automatically by `WorkingSet`'s budget cap and dropped when the outer run ends.
#[derive(Clone, Default)]
pub struct SharedBuiltSources(Option<Arc<crate::content_store::working_set::WorkingSet>>);

impl SharedBuiltSources {
    pub fn enter() -> Option<rerail_prof::code_rule_dsl::logic::profile::Bound> {
        let cur = crate::code_rule_dsl::logic::profile::bound::<Self>();
        if cur.0.is_some() {
            return None;
        }
        Some(crate::code_rule_dsl::logic::profile::bind(Self(Some(Arc::new(
            crate::content_store::working_set::WorkingSet::default(),
        )))))
    }

    pub fn current() -> Arc<crate::content_store::working_set::WorkingSet> {
        crate::code_rule_dsl::logic::profile::bound::<Self>()
            .0
            .unwrap_or_else(|| Arc::new(crate::content_store::working_set::WorkingSet::default()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rerail_blocks::layer::{ColType, IndexSpec, Layer, Shape};
    use rerail_blocks::relation::RelationW;

    #[test]
    fn layer_block_file_roundtrip_partitioned_and_in_block() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("layers/00000001.blk");
        // Partitioned on column 0 (doc_id: I32), column 1 (key: I64), column 2 (val: I64).
        let mut shape = Shape::run(vec![ColType::I32, ColType::I64, ColType::I64], vec![0, 1, 2], Some(0));
        shape.indexes.push(IndexSpec::Order { key: vec![1], fences: true, prints: true });
        shape.indexes.push(IndexSpec::Bloom(vec![1]));
        let input: Vec<[i64; 3]> = vec![
            [20, 200, 2],
            [10, 100, 1],
            [10, 100, 1], // duplicate, should deduplicate
            [10, 300, 3],
            [20, 100, 4],
        ];
        let written = LayerBlock::write(Some(&path), &shape, input.len(), false, true, &|r, c| input[r][c]).unwrap();
        assert_eq!(written.len(), 4);
        assert_eq!(written.nparts(), 2);
        drop(written);

        // Re-open via mmap (`Block::open_file`) and verify canonical `Layer::new` + `LayerSource`.
        let opened = LayerBlock::open(&path).unwrap();
        assert_eq!(opened.len(), 4);
        assert_eq!(opened.arity(), 3);
        let l = Layer::new(opened.frozen().bytes(0, opened.frozen().used())).unwrap();
        assert_eq!(l.n(), 4);
        assert_eq!(opened.part_rows(10), 0..2);
        assert_eq!(opened.part_rows(20), 2..4);
        assert_eq!(opened.part_rows(99), 0..0);
        assert_eq!(opened.part_entry(10).map(|(_, a, g)| (a, g)), Some((2, 0)));
        assert_eq!(opened.part_entry(20).map(|(_, a, g)| (a, g)), Some((2, 0)));

        let src = opened.source(vec!["c0".into(), "c1".into(), "c2".into()]);
        assert_eq!(src.len(), 4);
        // Lookup on partition col 0 and indexed col 1 (via Order + Bloom).
        assert_eq!(src.lookup(0, &[20]).unwrap().as_slice(), &[2, 3]);
        assert_eq!(src.lookup(1, &[100]).unwrap().as_slice(), &[0, 2]);
        assert!(src.lookup(1, &[999]).unwrap().is_empty());
        // O(1) statistics from embedded sketches.
        let stats = src.statistics().unwrap();
        assert_eq!(stats.len(), 3);
        assert_eq!(stats[0].1, 4); // rows
        assert_eq!(stats[0].2, 2); // ndv(doc_id) == 2
        assert_eq!(stats[1].2, 3); // ndv(key) == 3
        // `in_block()` points directly at the frozen Relation and refuses mutations cleanly.
        let ib = src.in_block().expect("open layer exposes InBlock");
        assert_eq!(ib.rows, 4);
        assert!(!ib.facts.block.is_writable());
        let reserve = unsafe { ib.relation().try_reserve_index(&ib.facts.block, &[1], 4) };
        assert!(reserve.is_none(), "read-only frozen layer must refuse in-place index writes");
    }
}
