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
use std::cmp::Ordering;
use std::ops::Range;
use std::path::Path;
use std::sync::{Arc, OnceLock, RwLock};

type MultiIndexCache = Vec<(Box<[u16]>, Arc<Vector<u32>>)>;

/// A committed single-layer `rerail_blocks::layer::Layer` block held frozen in memory or mmap'd from a `.blk` file.
#[derive(Clone)]
pub struct LayerBlock {
    frozen: Frozen,
    facts: Arc<Facts>,
    rows_at: usize,
    arity: usize,
    len: usize,
    open: bool,
    has_indexes: bool,
    state_digest: u64,
    nparts: usize,
    partition_col: Option<usize>,
    order_col0: usize,
    order: Arc<[u16]>,
    /// Lazy per-column sorted indexes shared across all clones and `LayerSource`s created from this `LayerBlock`.
    by_col: Arc<[OnceLock<(Vector<i64>, Vector<u32>)>]>,
    /// Lazy multi-column sorted row-id indexes for non-prefix composite probes, shared across all chunks.
    by_multi: Arc<RwLock<MultiIndexCache>>,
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
        if arity == 0 {
            return Err("layer has 0 columns".into());
        }
        let len = layer.n();
        let open = head.shape.encoding == ENC_OPEN;
        let has_indexes = head.shape.nidx > 0;
        let rows_at = usize::try_from(head.rows).map_err(|_| "layer rows offset overflow".to_string())?;
        let state_digest = head.state_digest;
        let nparts = head.nparts as usize;
        let partition_col = head.shape.partition();
        let order: Arc<[u16]> = head.shape.order().iter().map(|&c| u16::from(c)).collect();
        let order_col0 = usize::from(order[0]);
        let facts = Facts::from_frozen(frozen.clone());
        let by_col: Arc<[OnceLock<(Vector<i64>, Vector<u32>)>]> = (0..arity).map(|_| OnceLock::new()).collect();
        let by_multi = Arc::new(RwLock::new(Vec::new()));
        Ok(Self {
            frozen,
            facts,
            rows_at,
            arity,
            len,
            open,
            has_indexes,
            state_digest,
            nparts,
            partition_col,
            order_col0,
            order,
            by_col,
            by_multi,
        })
    }

    /// Direct reference to the open `Relation` inside the frozen block (zero header-validation overhead).
    #[inline]
    fn open_rel(&self) -> Option<&rerail_blocks::relation::Relation> {
        if !self.open {
            return None;
        }
        if !rerail_blocks::TRUST_MAPPED {
            return rerail_blocks::relation::Relation::at(self.facts.block.extent_bytes(), self.rows_at);
        }
        // SAFETY: `from_frozen` validated `head.rows` as a frozen `Relation` in `self.facts.block` at `self.rows_at`.
        Some(unsafe { &*self.facts.block.ptr::<rerail_blocks::relation::Relation>(self.rows_at) })
    }

    /// Lazily builds and caches column `col`'s sorted `(values, row_ids)` index, shared across every chunk.
    fn by(&self, col: usize) -> &(Vector<i64>, Vector<u32>) {
        self.by_col[col].get_or_init(|| {
            let mut pairs: Vec<(i64, u32)> = Vec::with_capacity(self.len);
            if let Some(rel) = self.open_rel() {
                let base = rel.base_rows;
                for r in 0..self.len as u32 {
                    pairs.push((rel.own(base + r, col), r));
                }
            } else {
                let l = self.layer();
                let base = l.start();
                for r in 0..self.len as u32 {
                    pairs.push((l.get(base + r, col), r));
                }
            }
            pairs.sort_unstable();
            pairs.into_iter().unzip()
        })
    }

    /// Row IDs whose `col` equals `value` from the shared lazy per-column sorted index (ascending row order).
    #[inline]
    fn sorted_col(&self, col: usize, value: i64) -> &[u32] {
        let (values, rows) = self.by(col);
        let lo = values.partition_point(|&v| v < value);
        if values.get(lo) != Some(&value) {
            return &[];
        }
        let hi = lo + 1 + values[lo + 1..].partition_point(|&v| v == value);
        &rows[lo..hi]
    }

    /// Lazily builds and caches a sorted row-id index for an arbitrary sorted column set `cols`.
    fn multi_index(&self, cols: &[u16]) -> Arc<Vector<u32>> {
        {
            let guard = self.by_multi.read().unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some((_, rows)) = guard.iter().find(|(k, _)| k.as_ref() == cols) {
                return Arc::clone(rows);
            }
        }
        let built: Arc<Vector<u32>> = if cols.len() == 2 {
            let (c0, c1) = (usize::from(cols[0]), usize::from(cols[1]));
            let mut entries: Vec<(i64, i64, u32)> = Vec::with_capacity(self.len);
            if let Some(rel) = self.open_rel() {
                let base = rel.base_rows;
                for r in 0..self.len as u32 {
                    let id = base + r;
                    entries.push((rel.own(id, c0), rel.own(id, c1), r));
                }
            } else {
                let l = self.layer();
                let base = l.start();
                for r in 0..self.len as u32 {
                    let id = base + r;
                    entries.push((l.get(id, c0), l.get(id, c1), r));
                }
            }
            entries.sort_unstable();
            let mut rows = Vector::with_capacity(self.len);
            for (_, _, r) in entries {
                rows.push(r);
            }
            Arc::new(rows)
        } else {
            let mut rows: Vector<u32> = (0..self.len as u32).collect();
            if let Some(rel) = self.open_rel() {
                let base = rel.base_rows;
                rows.sort_unstable_by(|&a, &b| {
                    for &c in cols {
                        let cu = usize::from(c);
                        let ord = rel.own(base + a, cu).cmp(&rel.own(base + b, cu));
                        if ord.is_ne() {
                            return ord;
                        }
                    }
                    a.cmp(&b)
                });
            } else {
                let l = self.layer();
                let base = l.start();
                rows.sort_unstable_by(|&a, &b| {
                    for &c in cols {
                        let cu = usize::from(c);
                        let ord = l.get(base + a, cu).cmp(&l.get(base + b, cu));
                        if ord.is_ne() {
                            return ord;
                        }
                    }
                    a.cmp(&b)
                });
            }
            Arc::new(rows)
        };
        let mut guard = self.by_multi.write().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some((_, existing)) = guard.iter().find(|(k, _)| k.as_ref() == cols) {
            return Arc::clone(existing);
        }
        guard.push((cols.into(), Arc::clone(&built)));
        built
    }

    #[inline]
    fn cmp_open_key(rel: &rerail_blocks::relation::Relation, base: u32, row: u32, cols: &[u16], key: &[i64]) -> Ordering {
        let id = base + row;
        for (&c, &v) in cols.iter().zip(key) {
            let ord = rel.own(id, usize::from(c)).cmp(&v);
            if ord.is_ne() {
                return ord;
            }
        }
        Ordering::Equal
    }

    /// Binary search over the open layer's canonical order prefix `self.order[..k]` for `key[..k]`.
    #[inline]
    fn open_prefix_lo(&self, rel: &rerail_blocks::relation::Relation, k: usize, key: &[i64]) -> usize {
        let base = rel.base_rows;
        let cols = &self.order[..k];
        let mut lo = 0usize;
        let mut hi = self.len;
        while lo < hi {
            let mid = lo + ((hi - lo) >> 1);
            if Self::cmp_open_key(rel, base, mid as u32, cols, key) == Ordering::Less {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        lo
    }

    #[inline]
    fn open_prefix_range(&self, rel: &rerail_blocks::relation::Relation, k: usize, key: &[i64]) -> Range<u32> {
        let lo = self.open_prefix_lo(rel, k, key);
        if lo >= self.len {
            return lo as u32..lo as u32;
        }
        let base = rel.base_rows;
        let cols = &self.order[..k];
        if Self::cmp_open_key(rel, base, lo as u32, cols, key) != Ordering::Equal {
            return lo as u32..lo as u32;
        }
        let mut l = lo + 1;
        let mut r = self.len;
        while l < r {
            let mid = l + ((r - l) >> 1);
            if Self::cmp_open_key(rel, base, mid as u32, cols, key) == Ordering::Equal {
                l = mid + 1;
            } else {
                r = mid;
            }
        }
        lo as u32..l as u32
    }

    /// Deduplicates `equal` into `(col, val)` pairs, returning `Err(false)` on contradiction (same col, different vals)
    /// or `Err(true)` if any column is out of bounds.
    fn normalize_equal(&self, equal: &[(usize, i64)], stack: &mut [(u16, i64); 8], overflow: &mut Vec<(u16, i64)>) -> Result<usize, bool> {
        let mut n = 0usize;
        for &(c, v) in equal {
            if c >= self.arity {
                return Err(true);
            }
            let cu = c as u16;
            let slice: &[(u16, i64)] = if overflow.is_empty() { &stack[..n] } else { overflow.as_slice() };
            if let Some(&(_, prev)) = slice.iter().find(|&&(ec, _)| ec == cu) {
                if prev != v {
                    return Err(false);
                }
                continue;
            }
            if overflow.is_empty() && n < 8 {
                stack[n] = (cu, v);
                n += 1;
            } else {
                if overflow.is_empty() {
                    overflow.extend_from_slice(&stack[..n]);
                }
                overflow.push((cu, v));
                n += 1;
            }
        }
        Ok(n)
    }

    /// If `pairs` (distinct columns) is a permutation of `prefix[..pairs.len()]`, fills `key_out[..k]` in `prefix` order.
    #[inline]
    fn permute_to_prefix(pairs: &[(u16, i64)], prefix: &[u16], key_out: &mut [i64]) -> bool {
        let k = pairs.len();
        if k == 0 || k > prefix.len() {
            return false;
        }
        for i in 0..k {
            let want = prefix[i];
            let Some(&(_, v)) = pairs.iter().find(|&&(c, _)| c == want) else {
                return false;
            };
            key_out[i] = v;
        }
        true
    }

    /// Checks whether any row satisfies `equal` with zero heap allocation on canonical prefixes and secondary indexes.
    fn holds_equal(&self, equal: &[(usize, i64)]) -> Option<bool> {
        if equal.is_empty() {
            return Some(self.len > 0);
        }
        if self.len == 0 {
            return Some(false);
        }
        let mut stack = [(0u16, 0i64); 8];
        let mut overflow = Vec::new();
        let k = match self.normalize_equal(equal, &mut stack, &mut overflow) {
            Ok(k) => k,
            Err(false) => return Some(false),
            Err(true) => return None,
        };
        let pairs: &[(u16, i64)] = if overflow.is_empty() { &stack[..k] } else { overflow.as_slice() };

        // 1) Canonical order prefix (in any column permutation).
        if k <= self.order.len() {
            let mut key_stack = [0i64; 8];
            let mut key_dyn = if k > 8 { vec![0i64; k] } else { Vec::new() };
            let key: &mut [i64] = if k <= 8 { &mut key_stack[..k] } else { &mut key_dyn[..] };
            if Self::permute_to_prefix(pairs, &self.order, key) {
                if !self.has_indexes
                    && let Some(rel) = self.open_rel()
                {
                    let lo = self.open_prefix_lo(rel, k, key);
                    return Some(lo < self.len && Self::cmp_open_key(rel, rel.base_rows, lo as u32, &self.order[..k], key) == Ordering::Equal);
                }
                let l = self.layer();
                if !l.may_hold(&self.order[..k], key) {
                    return Some(false);
                }
                if k == 1 && self.partition_col == Some(usize::from(self.order[0])) {
                    return Some(!l.part_rows(key[0]).is_empty());
                }
                if let Some(r) = l.prefix_range(&self.order[..k], key) {
                    return Some(!r.is_empty());
                }
            }
        }

        // 2) Single non-leading column: shared lazy sorted column index.
        if k == 1 {
            let (cu, v) = pairs[0];
            if self.has_indexes && !self.layer().may_hold(&[cu], &[v]) {
                return Some(false);
            }
            if self.partition_col == Some(usize::from(cu)) {
                return Some(!self.layer().part_rows(v).is_empty());
            }
            return Some(!self.sorted_col(usize::from(cu), v).is_empty());
        }

        // 3) Pre-built secondary `Order` index (permuted).
        if self.has_indexes {
            let l = self.layer();
            let mut key_stack = [0i64; 8];
            let mut key_dyn = if k > 8 { vec![0i64; k] } else { Vec::new() };
            let key: &mut [i64] = if k <= 8 { &mut key_stack[..k] } else { &mut key_dyn[..] };
            for x in l.rows.orders() {
                let ix = l.rows.index_at(x);
                let ik = &ix.key[..ix.ncols as usize];
                if Self::permute_to_prefix(pairs, ik, key) {
                    if !l.may_hold(&ik[..k], key) {
                        return Some(false);
                    }
                    if let Some(ids) = l.order_range(&ik[..k], key) {
                        return Some(!ids.is_empty());
                    }
                }
            }
        }

        // 4) Lazy shared multi-column sorted index (normalized ascending by column).
        let mut sorted_pairs: Vec<(u16, i64)> = pairs.to_vec();
        sorted_pairs.sort_unstable_by_key(|&(c, _)| c);
        let cols: Vec<u16> = sorted_pairs.iter().map(|&(c, _)| c).collect();
        let vals: Vec<i64> = sorted_pairs.iter().map(|&(_, v)| v).collect();
        let ids = self.multi_index(&cols);
        if let Some(rel) = self.open_rel() {
            let base = rel.base_rows;
            let lo = ids.partition_point(|&r| Self::cmp_open_key(rel, base, r, &cols, &vals) == Ordering::Less);
            Some(lo < ids.len() && Self::cmp_open_key(rel, base, ids[lo], &cols, &vals) == Ordering::Equal)
        } else {
            let l = self.layer();
            let base = l.start();
            let lo = ids.partition_point(|&r| l.cmp_key(base + r, &cols, &vals) == Ordering::Less);
            Some(lo < ids.len() && l.cmp_key(base + ids[lo], &cols, &vals) == Ordering::Equal)
        }
    }

    /// Returns all row IDs (strictly ascending) matching `equal`.
    fn lookup_equal(&self, equal: &[(usize, i64)]) -> Option<Vector<usize>> {
        if equal.is_empty() {
            return None;
        }
        if self.len == 0 {
            return Some(Vector::new());
        }
        let mut stack = [(0u16, 0i64); 8];
        let mut overflow = Vec::new();
        let k = match self.normalize_equal(equal, &mut stack, &mut overflow) {
            Ok(k) => k,
            Err(false) => return Some(Vector::new()),
            Err(true) => return None,
        };
        let pairs: &[(u16, i64)] = if overflow.is_empty() { &stack[..k] } else { overflow.as_slice() };

        // 1) Canonical order prefix (in any column permutation).
        if k <= self.order.len() {
            let mut key_stack = [0i64; 8];
            let mut key_dyn = if k > 8 { vec![0i64; k] } else { Vec::new() };
            let key: &mut [i64] = if k <= 8 { &mut key_stack[..k] } else { &mut key_dyn[..] };
            if Self::permute_to_prefix(pairs, &self.order, key) {
                if !self.has_indexes
                    && let Some(rel) = self.open_rel()
                {
                    let r = self.open_prefix_range(rel, k, key);
                    return Some((r.start..r.end).map(|id| id as usize).collect());
                }
                let l = self.layer();
                if !l.may_hold(&self.order[..k], key) {
                    return Some(Vector::new());
                }
                if k == 1 && self.partition_col == Some(usize::from(self.order[0])) {
                    let base = l.start();
                    let r = l.part_rows(key[0]);
                    return Some((r.start..r.end).map(|id| (id - base) as usize).collect());
                }
                if let Some(r) = l.prefix_range(&self.order[..k], key) {
                    let base = l.start();
                    return Some((r.start..r.end).map(|id| (id - base) as usize).collect());
                }
            }
        }

        // 2) Single non-leading column: shared lazy sorted column index.
        if k == 1 {
            let (cu, v) = pairs[0];
            if self.has_indexes && !self.layer().may_hold(&[cu], &[v]) {
                return Some(Vector::new());
            }
            if self.partition_col == Some(usize::from(cu)) {
                let l = self.layer();
                let base = l.start();
                let r = l.part_rows(v);
                return Some((r.start..r.end).map(|id| (id - base) as usize).collect());
            }
            let rows = self.sorted_col(usize::from(cu), v);
            return Some(rows.iter().map(|&r| r as usize).collect());
        }

        // 3) Pre-built secondary `Order` index (permuted).
        if self.has_indexes {
            let l = self.layer();
            let base = l.start();
            let mut key_stack = [0i64; 8];
            let mut key_dyn = if k > 8 { vec![0i64; k] } else { Vec::new() };
            let key: &mut [i64] = if k <= 8 { &mut key_stack[..k] } else { &mut key_dyn[..] };
            for x in l.rows.orders() {
                let ix = l.rows.index_at(x);
                let ik = &ix.key[..ix.ncols as usize];
                if Self::permute_to_prefix(pairs, ik, key) {
                    if !l.may_hold(&ik[..k], key) {
                        return Some(Vector::new());
                    }
                    if let Some(ids) = l.order_range(&ik[..k], key) {
                        let mut out: Vector<usize> = ids.iter().map(|&id| (id - base) as usize).collect();
                        out.sort_unstable();
                        return Some(out);
                    }
                }
            }
        }

        // 4) Lazy shared multi-column sorted index (strictly ascending row IDs).
        let mut sorted_pairs: Vec<(u16, i64)> = pairs.to_vec();
        sorted_pairs.sort_unstable_by_key(|&(c, _)| c);
        let cols: Vec<u16> = sorted_pairs.iter().map(|&(c, _)| c).collect();
        let vals: Vec<i64> = sorted_pairs.iter().map(|&(_, v)| v).collect();
        let ids = self.multi_index(&cols);
        let (lo, hi) = if let Some(rel) = self.open_rel() {
            let base = rel.base_rows;
            let lo = ids.partition_point(|&r| Self::cmp_open_key(rel, base, r, &cols, &vals) == Ordering::Less);
            if lo >= ids.len() || Self::cmp_open_key(rel, base, ids[lo], &cols, &vals) != Ordering::Equal {
                return Some(Vector::new());
            }
            let hi = lo + 1 + ids[lo + 1..].partition_point(|&r| Self::cmp_open_key(rel, base, r, &cols, &vals) == Ordering::Equal);
            (lo, hi)
        } else {
            let l = self.layer();
            let base = l.start();
            let lo = ids.partition_point(|&r| l.cmp_key(base + r, &cols, &vals) == Ordering::Less);
            if lo >= ids.len() || l.cmp_key(base + ids[lo], &cols, &vals) != Ordering::Equal {
                return Some(Vector::new());
            }
            let hi = lo + 1 + ids[lo + 1..].partition_point(|&r| l.cmp_key(base + r, &cols, &vals) == Ordering::Equal);
            (lo, hi)
        };
        Some(ids[lo..hi].iter().map(|&r| r as usize).collect())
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
        if let Some(rel) = self.open_rel() {
            rel.own(rel.base_rows + row, col)
        } else {
            let l = self.layer();
            l.get(l.start() + row, col)
        }
    }

    /// Reads row `row` into `out` (`out.len() == self.arity`).
    #[inline]
    pub fn row_into(&self, row: u32, out: &mut [i64]) {
        if let Some(rel) = self.open_rel() {
            let id = rel.base_rows + row;
            for (c, slot) in out.iter_mut().enumerate() {
                *slot = rel.own(id, c);
            }
        } else {
            let l = self.layer();
            let id = l.start() + row;
            for (c, slot) in out.iter_mut().enumerate() {
                *slot = l.get(id, c);
            }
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
        let ord: Vec<usize> = self.block.order.iter().map(|&c| usize::from(c)).collect();
        rerail_blocks::order::Laid::one(
            self.block.len as u32,
            rerail_blocks::order::Order::on(ord[0], &ord[1..]),
        )
    }

    fn sorted_range(&self, column: usize, value: i64) -> Option<Range<u32>> {
        if column != self.block.order_col0 && self.block.partition_col != Some(column) {
            return None;
        }
        if self.block.len == 0 {
            return Some(0..0);
        }
        if self.block.partition_col == Some(column) {
            let l = self.block.layer();
            let base = l.start();
            let r = l.part_rows(value);
            return Some(r.start - base..r.end - base);
        }
        if !self.block.has_indexes
            && let Some(rel) = self.block.open_rel()
        {
            return Some(self.block.open_prefix_range(rel, 1, &[value]));
        }
        let l = self.block.layer();
        if !l.may_hold(&[column as u16], &[value]) {
            return Some(0..0);
        }
        let base = l.start();
        l.prefix_range(&[column as u16], &[value]).map(|r| r.start - base..r.end - base)
    }

    fn sorted_range_at(&self, column: usize, value: i64, at: &mut u32) -> Option<Range<u32>> {
        if column != self.block.order_col0 || self.block.partition_col == Some(column) {
            return self.sorted_range(column, value);
        }
        let n = self.block.len;
        if n == 0 {
            *at = 0;
            return Some(0..0);
        }
        if !self.block.has_indexes
            && let Some(rel) = self.block.open_rel()
        {
            let base = rel.base_rows;
            let hint = (*at as usize).min(n);
            let (mut lo, mut hi) = if hint < n
                && (hint == 0 || rel.own(base + hint as u32 - 1, column) < value)
            {
                let v_hint = rel.own(base + hint as u32, column);
                if v_hint >= value {
                    (hint, hint)
                } else {
                    // Exponential gallop forward from `hint` (`rel.own(hint) < value`).
                    let mut lo_g = hint + 1;
                    let mut step = 1usize;
                    let mut hi_g = (lo_g + step).min(n);
                    while hi_g < n && rel.own(base + hi_g as u32, column) < value {
                        lo_g = hi_g + 1;
                        step <<= 1;
                        hi_g = (lo_g + step).min(n);
                    }
                    (lo_g, hi_g)
                }
            } else {
                (0, n)
            };
            while lo < hi {
                let mid = lo + ((hi - lo) >> 1);
                if rel.own(base + mid as u32, column) < value {
                    lo = mid + 1;
                } else {
                    hi = mid;
                }
            }
            *at = lo as u32;
            if lo >= n || rel.own(base + lo as u32, column) != value {
                return Some(lo as u32..lo as u32);
            }
            let mut l = lo + 1;
            let mut r = n;
            while l < r {
                let mid = l + ((r - l) >> 1);
                if rel.own(base + mid as u32, column) == value {
                    l = mid + 1;
                } else {
                    r = mid;
                }
            }
            return Some(lo as u32..l as u32);
        }
        let r = self.sorted_range(column, value)?;
        *at = r.start;
        Some(r)
    }

    fn sorted_rows(&self, column: usize, value: i64) -> Option<&[u32]> {
        if column >= self.block.arity || column == self.block.order_col0 || self.block.partition_col == Some(column) {
            return None;
        }
        if self.block.has_indexes && !self.block.layer().may_hold(&[column as u16], &[value]) {
            return Some(&[]);
        }
        Some(self.block.sorted_col(column, value))
    }

    fn sorts_rows(&self, column: usize) -> bool {
        column < self.block.arity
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
        self.block.get(row as u32, column)
    }

    #[inline]
    fn row_at(&self, row: usize, columns: &[usize], out: &mut [i64]) {
        if let Some(rel) = self.block.open_rel() {
            let id = rel.base_rows + row as u32;
            for (slot, &c) in out.iter_mut().zip(columns) {
                *slot = rel.own(id, c);
            }
        } else {
            let l = self.block.layer();
            let id = l.start() + row as u32;
            for (slot, &c) in out.iter_mut().zip(columns) {
                *slot = l.get(id, c);
            }
        }
    }

    fn for_rows_in(&self, range: Range<usize>, columns: &[usize], each: &mut dyn FnMut(usize, &[i64]) -> bool) {
        let end = range.end.min(self.block.len);
        let mut stack = [0i64; 16];
        let mut dyn_buf = if columns.len() > 16 { vec![0i64; columns.len()] } else { Vec::new() };
        let row: &mut [i64] = if columns.len() <= 16 { &mut stack[..columns.len()] } else { &mut dyn_buf[..] };
        if let Some(rel) = self.block.open_rel() {
            let base = rel.base_rows;
            for r in range.start..end {
                let id = base + r as u32;
                for (slot, &c) in row.iter_mut().zip(columns) {
                    *slot = rel.own(id, c);
                }
                if !each(r, row) {
                    return;
                }
            }
        } else {
            let l = self.block.layer();
            let base = l.start();
            for r in range.start..end {
                let id = base + r as u32;
                for (slot, &c) in row.iter_mut().zip(columns) {
                    *slot = l.get(id, c);
                }
                if !each(r, row) {
                    return;
                }
            }
        }
    }

    fn columns_in(&self, range: Range<usize>, columns: &[usize], out: &mut [i64], stride: usize, at: usize) {
        let end = range.end.min(self.block.len);
        if let Some(rel) = self.block.open_rel() {
            let base = rel.base_rows;
            for (k, &c) in columns.iter().enumerate() {
                let dst = &mut out[k * stride + at..k * stride + at + (end - range.start)];
                for (i, r) in (range.start..end).enumerate() {
                    dst[i] = rel.own(base + r as u32, c);
                }
            }
        } else {
            super::vtab::columns_by_rows(self, range, columns, out, stride, at);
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
        c < self.block.arity
    }

    /// Returns `false` so multi-column join probes in `setfix` and `class_exec` build/share O(1) hash indexes
    /// (`view_index` / `ViewHashIndex`) rather than allocating per-probe `Vector<usize>` binary-search results via
    /// `lookup_all()` (or being routed through single-column `stream_probe`). Direct `holds()`, `sorted_range_at()`,
    /// `sorted_rows()`, and `lookup_all()` remain supported.
    fn composite(&self) -> bool {
        false
    }

    fn holds(&self, equal: &[(usize, i64)]) -> Option<bool> {
        self.block.holds_equal(equal)
    }

    fn lookup(&self, c: usize, values: &[i64]) -> Option<Vector<usize>> {
        if c >= self.block.arity {
            return None;
        }
        let mut out = Vector::new();
        for &v in values {
            if let Some(r) = self.sorted_range(c, v) {
                out.extend((r.start..r.end).map(|id| id as usize));
            } else if let Some(rows) = self.sorted_rows(c, v) {
                out.extend(rows.iter().map(|&id| id as usize));
            }
        }
        if values.len() > 1 {
            out.sort_unstable();
            out.dedup();
        }
        Some(out)
    }

    fn lookup_each(&self, c: usize, values: &[i64], each: &mut dyn FnMut(usize)) -> bool {
        if c >= self.block.arity {
            return false;
        }
        if values.len() == 1 {
            let v = values[0];
            if let Some(r) = self.sorted_range(c, v) {
                for id in r {
                    each(id as usize);
                }
            } else if let Some(rows) = self.sorted_rows(c, v) {
                for &id in rows {
                    each(id as usize);
                }
            }
            return true;
        }
        match self.lookup(c, values) {
            Some(rows) => {
                for r in rows {
                    each(r);
                }
                true
            }
            None => false,
        }
    }

    fn lookup_all(&self, equal: &[(usize, i64)]) -> Option<Vector<usize>> {
        self.block.lookup_equal(equal)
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
    wanted_fps: parking_lot::Mutex<rustc_hash::FxHashSet<u128>>,
}

impl Default for RunDocCacheInner {
    fn default() -> Self {
        Self {
            shards: std::array::from_fn(|_| parking_lot::Mutex::new(rustc_hash::FxHashMap::default())),
            bytes: std::sync::atomic::AtomicUsize::new(0),
            writing: std::sync::atomic::AtomicBool::new(true),
            wanted_fps: parking_lot::Mutex::new(rustc_hash::FxHashSet::default()),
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

    /// Releases all cached entries (called after the outer run's local chunks finish, before cross/write).
    pub fn clear() {
        if let Some(inner) = crate::code_rule_dsl::logic::profile::bound::<Self>().0 {
            inner.writing.store(false, std::sync::atomic::Ordering::Release);
            for shard in &inner.shards {
                let mut map = shard.lock();
                map.clear();
                map.shrink_to_fit();
            }
            inner.bytes.store(0, std::sync::atomic::Ordering::Relaxed);
            inner.wanted_fps.lock().clear();
        }
    }

    /// Returns whether a `RunDocCache` is active in the current run context.
    pub fn is_active() -> bool {
        crate::code_rule_dsl::logic::profile::bound::<Self>().0.is_some()
    }

    /// Returns whether the cache is currently accepting writes (true during upstream phases).
    pub fn is_writing() -> bool {
        crate::code_rule_dsl::logic::profile::bound::<Self>()
            .0
            .is_some_and(|inner| inner.writing.load(std::sync::atomic::Ordering::Acquire))
    }

    /// Registers semantic relation fingerprints wanted by a compiled cone in this run (e.g. `main`'s `python.scopes`
    /// exits registered during concurrent `prepare` so upstream `py_names` publishes those exact relations).
    pub fn register_wanted_fps(fps: &[u128]) {
        if fps.is_empty() {
            return;
        }
        if let Some(inner) = crate::code_rule_dsl::logic::profile::bound::<Self>().0 {
            let mut g = inner.wanted_fps.lock();
            g.extend(fps.iter().copied());
        }
    }

    /// Snapshots all registered wanted relation fingerprints once per batch.
    pub fn snapshot_wanted_fps() -> rustc_hash::FxHashSet<u128> {
        crate::code_rule_dsl::logic::profile::bound::<Self>()
            .0
            .map(|inner| inner.wanted_fps.lock().clone())
            .unwrap_or_default()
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
        let cap = rerail_accel::budget::share(256 << 20).min(256 << 20);
        let cur = inner.bytes.load(std::sync::atomic::Ordering::Relaxed);
        if cur.saturating_add(est_bytes) > cap {
            return;
        }
        let shard = usize::from(digest[0]) & 15;
        let mut map = inner.shards[shard].lock();
        if let Some((_, old_bytes)) = map.insert((kind, digest, extra), (val, est_bytes)) {
            if est_bytes >= old_bytes {
                inner.bytes.fetch_add(est_bytes - old_bytes, std::sync::atomic::Ordering::Relaxed);
            } else {
                inner.bytes.fetch_sub(old_bytes - est_bytes, std::sync::atomic::Ordering::Relaxed);
            }
        } else {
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

    #[test]
    fn layer_source_composite_holds_permuted_and_shared_lazy_indexes() {
        // Unindexed open layer (as written by phase handoff & corpus memo): canonical order [0, 1, 2].
        let shape = Shape::run(vec![ColType::I64; 3], vec![0, 1, 2], None);
        let input: Vec<[i64; 3]> = vec![
            [10, 200, 7],
            [10, 100, 5],
            [20, 100, 5],
            [20, 100, 9],
            [30, 200, 7],
        ];
        let block = LayerBlock::write(None, &shape, input.len(), false, false, &|r, c| input[r][c]).unwrap();
        // Rows in canonical sorted order:
        // 0: [10, 100, 5]
        // 1: [10, 200, 7]
        // 2: [20, 100, 5]
        // 3: [20, 100, 9]
        // 4: [30, 200, 7]
        let src_a = block.source(vec!["a".into(), "b".into(), "c".into()]);
        let src_b = block.clone().source(vec!["a".into(), "b".into(), "c".into()]);

        assert!(!src_a.composite());
        for c in 0..3 {
            assert!(src_a.indexed(c));
            assert!(src_a.sorts_rows(c));
        }

        // Leading column uses `sorted_range` / `sorted_range_at`; non-leading columns use shared `sorted_rows`.
        assert_eq!(src_a.sorted_range(0, 20), Some(2..4));
        assert_eq!(src_a.sorted_rows(0, 20), None);
        let mut at = 0u32;
        assert_eq!(src_a.sorted_range_at(0, 10, &mut at), Some(0..2));
        assert_eq!(src_a.sorted_range_at(0, 20, &mut at), Some(2..4));
        assert_eq!(src_a.sorted_range_at(0, 25, &mut at), Some(4..4));
        assert_eq!(src_a.sorted_range_at(0, 30, &mut at), Some(4..5));
        // Stale cursor (past target) must still return the exact range.
        assert_eq!(src_a.sorted_range_at(0, 10, &mut at), Some(0..2));

        // Lazy `sorted_rows` on non-leading col 1 is built once and shared across cloned `LayerBlock` sources.
        assert_eq!(src_a.sorted_range(1, 100), None);
        let rows_a = src_a.sorted_rows(1, 100).unwrap();
        let rows_b = src_b.sorted_rows(1, 100).unwrap();
        assert_eq!(rows_a, &[0, 2, 3]);
        assert_eq!(rows_a.as_ptr(), rows_b.as_ptr(), "cloned LayerBlock sources must share lazy column index");

        // Canonical prefix composite probes work in both canonical order and permuted column order.
        assert_eq!(src_a.holds(&[(0, 20), (1, 100)]), Some(true));
        assert_eq!(src_a.holds(&[(1, 100), (0, 20)]), Some(true));
        assert_eq!(src_a.holds(&[(1, 200), (0, 20)]), Some(false));
        assert_eq!(src_a.lookup_all(&[(0, 20), (1, 100)]).unwrap().as_slice(), &[2, 3]);
        assert_eq!(src_a.lookup_all(&[(1, 100), (0, 20)]).unwrap().as_slice(), &[2, 3]);
        assert_eq!(src_a.lookup_all(&[(2, 5), (0, 20), (1, 100)]).unwrap().as_slice(), &[2]);

        // Non-prefix composite probes (`(1, 2)` and `(2, 1)`) use shared lazy multi-column index in ascending row order.
        assert_eq!(src_a.holds(&[(1, 100), (2, 5)]), Some(true));
        assert_eq!(src_a.holds(&[(2, 5), (1, 100)]), Some(true));
        assert_eq!(src_a.holds(&[(1, 200), (2, 5)]), Some(false));
        assert_eq!(src_a.lookup_all(&[(1, 100), (2, 5)]).unwrap().as_slice(), &[0, 2]);
        assert_eq!(src_b.lookup_all(&[(2, 7), (1, 200)]).unwrap().as_slice(), &[1, 4]);

        // Duplicate column contradictions return empty / false.
        assert_eq!(src_a.holds(&[(0, 10), (0, 20)]), Some(false));
        assert!(src_a.lookup_all(&[(0, 10), (0, 20)]).unwrap().is_empty());
        assert_eq!(src_a.lookup_all(&[(0, 10), (0, 10), (1, 100)]).unwrap().as_slice(), &[0]);
    }

    #[test]
    fn layer_source_sorted_range_at_gallop_edge_cases() {
        let shape = Shape::run(vec![ColType::I64; 2], vec![0, 1], None);
        let mut input = Vec::new();
        for k in 0..100i64 {
            input.push([k * 2, k]);
            input.push([k * 2, k + 1000]);
        }
        let block = LayerBlock::write(None, &shape, input.len(), true, false, &|r, c| input[r][c]).unwrap();
        let src = block.source(vec!["k".into(), "v".into()]);
        let mut at = 0u32;
        for q in [-5, 0, 0, 1, 2, 14, 15, 98, 198, 198, 199, 250, 6, 196] {
            let expected = src.sorted_range(0, q).unwrap();
            let got = src.sorted_range_at(0, q, &mut at).unwrap();
            assert_eq!(got, expected, "mismatch for q={q}");
        }
    }
}
