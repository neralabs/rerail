//! Per-document compiled-cone VM executor (`Executor` implementation for `CompiledCone`).

use super::ir::*;
use super::store::{AggIndexData, RelStore, SharedGlobalRel, SmallKey, StoreKind, SymInterner};
use super::tape::{DocTape, DocTapeBuf, NO_ID, NONE, TapeCodeCache};
use crate::code_rule_dsl::facts::vtab::Source as VtabSource;
use crate::code_rule_dsl::facts::vtab::syntax::cones::{ExecCall, Executor};
use crate::code_rule_dsl::facts::vtab::syntax::Batch;
use crate::code_rule_dsl::facts::vtab::syntax::forms::FormRows;
use crate::code_rule_dsl::logic::profile::CarriedExt;
use crate::code_rule_dsl::logic::program_image::CmpOp;
use crate::code_rule_dsl::logic::strings;
use crate::code_rule_dsl::logic::strings::functions as sfn;
use rusqlite::types::Value as SqlVal;
use rustc_hash::{FxHashMap, FxHashSet};
use std::any::Any;
use std::sync::{Arc, OnceLock, Weak};

/// Number of batch executions of compiled `cone_vm` executors (checked by oracle parity tests).
pub static CONE_VM_RUNS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Fast zero-alloc matcher evaluator for dynamic `StrTest` patterns (`glob`, `iglob`, `rx`, `irx`, `word`, `iword`):
/// L1 shard-local map keyed by `(op_tag, pattern_sym_id)` (zero locks, zero allocs), backed by L2 cross-batch cache
/// on `CompiledCone` so external globs/regexes (e.g. `references_include`) compile ONCE across all 65 chunks!
#[inline]
fn eval_dynamic_str_test(cone: &CompiledCone, op: &str, sid: u32, pid: u32, syms: &mut SymInterner) -> bool {
    let op_tag: u8 = match op {
        "glob" => 1,
        "iglob" => 2,
        "rx" => 3,
        "irx" => 4,
        "word" => 5,
        "iword" => 6,
        _ => 0,
    };
    if op_tag != 0 {
        let key = (op_tag, pid);
        if let Some(opt) = syms.dyn_matchers.get(&key) {
            return opt.as_ref().is_some_and(|m| m.is_match(syms.get(sid)));
        }
        let pat = syms.get(pid);
        let shared = {
            let guard = cone.dyn_matchers.read().unwrap();
            guard.get(&(op_tag, pat.to_owned())).cloned()
        };
        let compiled = match shared {
            Some(opt) => opt,
            None => {
                let pats: Vec<String> = pat.split(strings::SET_SEP).map(str::to_owned).collect();
                let m = CompiledMatcher::compile(op, &pats).ok();
                let mut guard = cone.dyn_matchers.write().unwrap();
                if guard.len() < 4096 {
                    guard.insert((op_tag, pat.to_owned()), m.clone());
                }
                m
            }
        };
        let hit = compiled.as_ref().is_some_and(|m| m.is_match(syms.get(sid)));
        syms.dyn_matchers.insert(key, compiled);
        return hit;
    }
    strings::test(op, syms.get(sid), syms.get(pid))
}

/// Output of one document inside a rayon shard (local node IDs, shard-local sym IDs).
struct DocOut {
    doc_idx: usize,
    /// Packed `nrows * width` values per exit in `CompiledCone::exit_rel_ids` order.
    exits: Vec<Vec<i64>>,
}

/// Output of one rayon shard sharing a single `SymInterner` (minimizes interning & allocations!).
struct ShardOut {
    syms: Vec<String>,
    docs: Vec<DocOut>,
}

/// Batch value produced by `CompiledCone::run` and cached in `Batch::cone_value` / `cones::HELD`.
pub struct ConeValue {
    shards: Vec<ShardOut>,
}

/// Compact per-document cached rows for cross-phase `RunDocCache` sharing (e.g. `py_names` -> `main`).
enum CachedRows {
    /// Empty relation (0 rows).
    Empty,
    /// Zero-arity relation with 1 empty row.
    Unit,
    /// Compact 4 bytes/cell whenever every cell fits in `u32` (all `Node` and `Sym` columns!).
    U32(Vec<u32>),
    /// Full 8 bytes/cell when any `Int` cell falls outside `0..=u32::MAX`.
    I64(Vec<i64>),
}

impl CachedRows {
    fn est_bytes(&self) -> usize {
        match self {
            CachedRows::Empty | CachedRows::Unit => 0,
            CachedRows::U32(v) => v.len() * 4,
            CachedRows::I64(v) => v.len() * 8,
        }
    }
}

/// One document's published `pure_doc_pkg` cone relations stored in `RunDocCache`.
struct CachedDocRels {
    /// Content hashes of external `doc` and `pkg` rows read by the producer (`None` if the producer did not read it).
    doc_ext_hash: Option<u64>,
    pkg_ext_hash: Option<u64>,
    /// Flat-packed document-local string table referenced by `ColType::Sym` cells in `rels`:
    /// string `i` is `&sym_buf[sym_offs[i]..sym_offs[i + 1]]` (1 allocation per doc instead of 1 per symbol!).
    sym_buf: String,
    sym_offs: Vec<u32>,
    /// Published `(rel_fp, rows)` pairs (always holding canonical projected local node IDs `0..p.len()`).
    rels: Vec<(u128, CachedRows)>,
}

impl CachedDocRels {
    #[inline]
    fn sym_len(&self) -> usize {
        self.sym_offs.len().saturating_sub(1)
    }

    #[inline]
    fn sym(&self, i: usize) -> &str {
        let a = self.sym_offs[i] as usize;
        let b = self.sym_offs[i + 1] as usize;
        &self.sym_buf[a..b]
    }
}

/// Batch-level `RunDocCache` configuration computed once per `CompiledCone::run`.
struct DocCachePlan {
    read_enabled: bool,
    write_enabled: bool,
    /// Relation IDs to publish on cache miss (core `publish_rel_ids` unioned with `wanted_fps`).
    publish_rids: Vec<usize>,
    /// Fast mask of `publish_rids` so `stratum_dead_rels` keeps them alive until end of `run_doc`.
    keep_for_publish: Vec<bool>,
    /// Whether the cone declares `"doc"` / `"pkg"`, and their resolved index into `externals` (if non-empty in batch).
    has_doc_ext: bool,
    has_pkg_ext: bool,
    doc_ext_idx: Option<usize>,
    pkg_ext_idx: Option<usize>,
}

#[derive(Default)]
struct DocCacheStats {
    hit_docs: u64,
    full_hit_docs: u64,
    tape_skipped_docs: u64,
    strata_skipped: u64,
    published_docs: u64,
    matched_exit_hits: u64,
}

fn hash_ext_rows(ext: &BatchExternal, file_key: i64) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = rustc_hash::FxHasher::default();
    if let ExtRows::ByDoc(map) = &ext.rows
        && let Some(rows) = map.get(&file_key)
    {
        let w = ext.cols.len();
        rows.len().hash(&mut h);
        if w > 0 {
            for row in rows.chunks_exact(w) {
                for (&v, &ct) in row.iter().zip(&ext.cols) {
                    match ct {
                        ColType::Sym => ext.strs[v as usize].hash(&mut h),
                        _ => v.hash(&mut h),
                    }
                }
            }
        }
    }
    h.finish()
}

fn doc_cache_key(p: &crate::code_rule_dsl::facts::vtab::syntax::Projected, doc_key: i64) -> [u8; 32] {
    use sha2::Digest as _;
    let mut h = sha2::Sha256::new();
    h.update(b"rerail.cone_vm.doc/v1\0");
    h.update(doc_key.to_le_bytes());
    h.update(i64::from(p.file()).to_le_bytes());
    h.update(p.len().to_le_bytes());
    h.update([p.place_kind() as u8, u8::from(p.tape_ids()), p.facts.tag]);
    h.update((p.facts.source.len() as u64).to_le_bytes());
    h.finalize().into()
}

fn materialize_cached_rows(
    rows: &CachedRows,
    cols: &[ColType],
    sym_map: &[u32],
) -> Vec<i64> {
    let w = cols.len();
    match rows {
        CachedRows::Empty => Vec::new(),
        CachedRows::Unit => vec![1],
        CachedRows::U32(v) => {
            let mut out = Vec::with_capacity(v.len());
            if w > 0 && cols.contains(&ColType::Sym) {
                for chunk in v.chunks_exact(w) {
                    for (c, &ct) in cols.iter().enumerate() {
                        let val = chunk[c];
                        out.push(if ct == ColType::Sym { i64::from(sym_map[val as usize]) } else { i64::from(val) });
                    }
                }
            } else {
                out.extend(v.iter().map(|&x| i64::from(x)));
            }
            out
        }
        CachedRows::I64(v) => {
            let mut out = Vec::with_capacity(v.len());
            if w > 0 && cols.contains(&ColType::Sym) {
                for chunk in v.chunks_exact(w) {
                    for (c, &ct) in cols.iter().enumerate() {
                        let val = chunk[c];
                        out.push(if ct == ColType::Sym { i64::from(sym_map[val as usize]) } else { val });
                    }
                }
            } else {
                out.extend_from_slice(v);
            }
            out
        }
    }
}

fn insert_cached_into_store(
    rows: &CachedRows,
    cols: &[ColType],
    sym_map: &[u32],
    st: &mut RelStore,
) {
    let w = cols.len();
    match rows {
        CachedRows::Empty => {}
        CachedRows::Unit => {
            st.insert(&[]);
        }
        CachedRows::U32(v) => {
            if w == 0 {
                return;
            }
            let has_sym = cols.contains(&ColType::Sym);
            let mut buf = [0i64; 16];
            if w <= buf.len() {
                for chunk in v.chunks_exact(w) {
                    if has_sym {
                        for (c, &ct) in cols.iter().enumerate() {
                            buf[c] = if ct == ColType::Sym { i64::from(sym_map[chunk[c] as usize]) } else { i64::from(chunk[c]) };
                        }
                    } else {
                        for c in 0..w {
                            buf[c] = i64::from(chunk[c]);
                        }
                    }
                    st.insert(&buf[..w]);
                }
            } else {
                let mut vbuf = vec![0i64; w];
                for chunk in v.chunks_exact(w) {
                    for (c, &ct) in cols.iter().enumerate() {
                        vbuf[c] = if ct == ColType::Sym { i64::from(sym_map[chunk[c] as usize]) } else { i64::from(chunk[c]) };
                    }
                    st.insert(&vbuf);
                }
            }
        }
        CachedRows::I64(v) => {
            if w == 0 {
                return;
            }
            let has_sym = cols.contains(&ColType::Sym);
            let mut buf = [0i64; 16];
            if !has_sym {
                for chunk in v.chunks_exact(w) {
                    st.insert(chunk);
                }
            } else if w <= buf.len() {
                for chunk in v.chunks_exact(w) {
                    for (c, &ct) in cols.iter().enumerate() {
                        buf[c] = if ct == ColType::Sym { i64::from(sym_map[chunk[c] as usize]) } else { chunk[c] };
                    }
                    st.insert(&buf[..w]);
                }
            } else {
                let mut vbuf = vec![0i64; w];
                for chunk in v.chunks_exact(w) {
                    for (c, &ct) in cols.iter().enumerate() {
                        vbuf[c] = if ct == ColType::Sym { i64::from(sym_map[chunk[c] as usize]) } else { chunk[c] };
                    }
                    st.insert(&vbuf);
                }
            }
        }
    }
}

fn pack_store_for_cache(
    st: &RelStore,
    cols: &[ColType],
    sparse_local: &[u32],
    shard_syms: &SymInterner,
    sym_buf: &mut String,
    sym_offs: &mut Vec<u32>,
    sym_remap: &mut FxHashMap<u32, u32>,
) -> CachedRows {
    if st.kind == StoreKind::NodeBits {
        if st.node_list.is_empty() {
            return CachedRows::Empty;
        }
        let v: Vec<u32> = if sparse_local.is_empty() {
            st.node_list.clone()
        } else {
            st.node_list.iter().map(|&n| sparse_local[n as usize]).collect()
        };
        return CachedRows::U32(v);
    }
    if st.width == 0 {
        return if st.has_empty_row { CachedRows::Unit } else { CachedRows::Empty };
    }
    if st.rows.is_empty() {
        return CachedRows::Empty;
    }
    let w = cols.len();
    let has_sym = cols.contains(&ColType::Sym);
    let has_node = !sparse_local.is_empty() && cols.contains(&ColType::Node);
    let mut fits_u32 = true;
    if cols.contains(&ColType::Int) || cols.contains(&ColType::Node) {
        for chunk in st.rows.chunks_exact(w) {
            for (c, &ct) in cols.iter().enumerate() {
                if matches!(ct, ColType::Int | ColType::Node) && (chunk[c] < 0 || chunk[c] > i64::from(u32::MAX)) {
                    fits_u32 = false;
                    break;
                }
            }
            if !fits_u32 {
                break;
            }
        }
    }
    let mut map_sym = |sid: u32| -> u32 {
        *sym_remap.entry(sid).or_insert_with(|| {
            let id = (sym_offs.len() - 1) as u32;
            sym_buf.push_str(shard_syms.get(sid));
            sym_offs.push(sym_buf.len() as u32);
            id
        })
    };
    if fits_u32 {
        let mut out = Vec::with_capacity(st.rows.len());
        if !has_sym && !has_node {
            out.extend(st.rows.iter().map(|&x| x as u32));
        } else {
            for chunk in st.rows.chunks_exact(w) {
                for (c, &ct) in cols.iter().enumerate() {
                    let v = chunk[c];
                    out.push(match ct {
                        ColType::Sym => map_sym(v as u32),
                        ColType::Node if has_node => sparse_local[v as usize],
                        _ => v as u32,
                    });
                }
            }
        }
        CachedRows::U32(out)
    } else {
        let mut out = Vec::with_capacity(st.rows.len());
        for chunk in st.rows.chunks_exact(w) {
            for (c, &ct) in cols.iter().enumerate() {
                let v = chunk[c];
                out.push(match ct {
                    ColType::Sym => i64::from(map_sym(v as u32)),
                    ColType::Node if has_node && v >= 0 => i64::from(sparse_local[v as usize]),
                    _ => v,
                });
            }
        }
        CachedRows::I64(out)
    }
}

/// Single-flight cache entry for a read-only `SharedGlobalRel` (at most 1 entry per `rel_id` on `CompiledCone`).
pub(super) struct GlobalCacheSlot {
    rel_id: usize,
    rev: u64,
    nrows: usize,
    src: Weak<dyn VtabSource>,
    cell: Arc<OnceLock<Result<Arc<SharedGlobalRel>, String>>>,
}

impl GlobalCacheSlot {
    pub(super) fn is_source_alive(&self) -> bool {
        self.src.strong_count() > 0
    }
}

/// External batch input decoded once per batch (strings resolved in one batch call, flat-packed with zero per-row Vecs).
enum ExtRows {
    /// Partitioned by `file_key` (e.g. `doc`, `pkg`, `unpackaged`, `tape_error`, `*_rr_dk`), flat `nrows * w` per doc.
    ByDoc(FxHashMap<i64, Vec<i64>>),
    /// Partitioned by `doc_idx` in O(rows) via `Batch::cell_at`, flat `nrows * w` per doc, `ColType::Node` already local.
    ByDocIdx(Vec<Vec<i64>>),
    /// Shared read-only global store built ONCE across all chunks and worker threads (zero per-worker copies!).
    Global(Arc<SharedGlobalRel>),
}

struct BatchExternal {
    rel_id: usize,
    cols: Vec<ColType>,
    /// Batch-local strings referenced by `ColType::Sym` cells in `ByDoc`/`ByDocIdx` rows.
    strs: Vec<String>,
    rows: ExtRows,
}

/// Per-worker execution scratch disjoint from `tape_buf` and `stores`.
struct ExecScratch {
    syms: SymInterner,
    pending: Vec<i64>,
    regs: Vec<i64>,
    step_one: Vec<u32>,
    step_touched: Vec<u32>,
}

/// Reusable per-worker scratch buffers pooled on `CompiledCone` across chunks & documents.
pub(super) struct WorkerState {
    tape_cache: TapeCodeCache,
    tape_buf: DocTapeBuf,
    stores: Vec<RelStore>,
    is_static_rel: Vec<bool>,
    delta_ranges: Vec<(usize, usize)>,
    scratch: ExecScratch,
    tape_ns: u64,
    stratum_ns: Option<Vec<u64>>,
    stratum_rows: Option<Vec<u64>>,
}

impl WorkerState {
    fn new(cone: &CompiledCone) -> Self {
        let mut syms = SymInterner::default();
        for s in cone.const_strs.iter().skip(1) {
            let id = syms.intern(s);
            debug_assert!((id as usize) < cone.const_strs.len());
        }
        let mut stores: Vec<RelStore> = cone
            .rels
            .iter()
            .map(|rm| RelStore::new(rm.cols.len(), rm.store_kind, 0))
            .collect();
        let mut is_static_rel = vec![false; cone.rels.len()];
        // Populate immutable static fact tables ONCE per pooled worker (Sym IDs already match 0..const_strs.len()!).
        for sf in &cone.static_facts {
            is_static_rel[sf.rel_id] = true;
            let st = &mut stores[sf.rel_id];
            for row in &sf.rows {
                st.insert(row);
            }
        }
        let delta_ranges = vec![(0, 0); stores.len()];
        WorkerState {
            tape_cache: TapeCodeCache::new(),
            tape_buf: DocTapeBuf::default(),
            stores,
            is_static_rel,
            delta_ranges,
            scratch: ExecScratch {
                syms,
                pending: Vec::with_capacity(1024),
                regs: vec![0i64; 64],
                step_one: Vec::new(),
                step_touched: Vec::new(),
            },
            tape_ns: 0,
            stratum_ns: None,
            stratum_rows: None,
        }
    }

    fn acquire(cone: &CompiledCone, externals: &[BatchExternal], prof: bool) -> Self {
        let mut ws = {
            let mut pool = cone.worker_pool.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            pool.pop()
        }
        .unwrap_or_else(|| WorkerState::new(cone));
        for ext in externals {
            if let ExtRows::Global(shared) = &ext.rows {
                ws.is_static_rel[ext.rel_id] = true;
                ws.stores[ext.rel_id].shared_global = Some(Arc::clone(shared));
            }
        }
        ws.tape_ns = 0;
        if prof {
            if let Some(v) = &mut ws.stratum_ns {
                v.fill(0);
            } else {
                ws.stratum_ns = Some(vec![0u64; cone.strata.len()]);
            }
            if let Some(v) = &mut ws.stratum_rows {
                v.fill(0);
            } else {
                ws.stratum_rows = Some(vec![0u64; cone.strata.len()]);
            }
        } else {
            ws.stratum_ns = None;
            ws.stratum_rows = None;
        }
        ws
    }

    fn finish_and_recycle(
        mut self,
        cone: &CompiledCone,
        externals: &[BatchExternal],
    ) -> (Vec<String>, u64, Option<Vec<u64>>, Option<Vec<u64>>) {
        for ext in externals {
            if matches!(&ext.rows, ExtRows::Global(_)) {
                self.stores[ext.rel_id].shared_global = None;
            }
        }
        for (i, st) in self.stores.iter_mut().enumerate() {
            if !self.is_static_rel[i] {
                st.shrink_if_huge();
            }
        }
        self.tape_buf.shrink_if_huge();
        if self.scratch.pending.capacity() > 4_096 {
            self.scratch.pending = Vec::with_capacity(1024);
        }
        if self.scratch.step_one.capacity() > 4_096 {
            self.scratch.step_one = Vec::new();
        }
        if self.scratch.step_touched.capacity() > 4_096 {
            self.scratch.step_touched = Vec::new();
        }
        let syms = self.scratch.syms.take_and_reset(&cone.const_strs);
        let tns = self.tape_ns;
        let sns = self.stratum_ns.clone();
        let srows = self.stratum_rows.clone();
        let cap = crate::code_rule_dsl::logic::profile::on_cores(rayon::current_num_threads).clamp(4, 16);
        let mut pool = cone.worker_pool.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if pool.len() < cap {
            pool.push(self);
        }
        (syms, tns, sns, srows)
    }
}

/// Pre-builds every `KeyIndex` (as a compact `PackedKeyIndex`) and `AggIndex` referenced by `cone.strata` for
/// read-only global relation `rel_id`, then drops unused dedup tables and shrinks `store.rows`.
fn prebuild_global_indexes(cone: &CompiledCone, rel_id: usize, store: &mut RelStore) {
    if store.is_empty() {
        return;
    }
    let mut needs_contains = false;
    let mut scan_ops = |ops: &[Op]| {
        for op in ops {
            match op {
                Op::ProbeRel { rel_id: r, delta_only: false, key_cols, eq_checks, .. } if *r == rel_id => {
                    if !key_cols.is_empty() {
                        if key_cols.len() == store.width && eq_checks.is_empty() {
                            needs_contains = true;
                        } else {
                            store.ensure_packed_index(key_cols);
                        }
                    }
                }
                Op::AntiRel { rel_id: r, key_cols, .. } if *r == rel_id => {
                    if !key_cols.is_empty() {
                        if key_cols.len() == store.width {
                            needs_contains = true;
                        } else {
                            store.ensure_packed_index(key_cols);
                        }
                    }
                }
                Op::AggRel { rel_id: r, index_key, .. } if *r == rel_id => {
                    store.ensure_agg_index(index_key);
                }
                _ => {}
            }
        }
    };
    for stratum in &cone.strata {
        match stratum {
            StratumPlan::NonRecursive { rules, .. } => {
                for rule in rules {
                    scan_ops(&rule.ops);
                }
            }
            StratumPlan::Recursive { seed_rules, rec_rules, .. } => {
                for rule in seed_rules {
                    scan_ops(&rule.ops);
                }
                for rule in rec_rules {
                    scan_ops(&rule.ops);
                    for (_, d_ops) in &rule.delta_variants {
                        scan_ops(d_ops);
                    }
                }
            }
            StratumPlan::KeyedWalk(kw) => {
                for rule in &kw.seed_rules {
                    scan_ops(&rule.ops);
                }
                for rule in &kw.post_rules {
                    scan_ops(&rule.ops);
                }
            }
        }
    }
    store.finalize_global(needs_contains);
}

/// Looks up an already-built `SharedGlobalRel` cache hit without inserting a new slot.
fn find_cached_global_rel(
    cone: &CompiledCone,
    ext: &ExternalRead,
    src: &Arc<dyn VtabSource>,
) -> Option<Result<Arc<SharedGlobalRel>, String>> {
    let nrows = src.len();
    let rev = src.revision().unwrap_or(0);
    let weak_src = Arc::downgrade(src);
    let cell = {
        let cache = cone.global_cache.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        cache
            .iter()
            .find(|s| {
                s.rel_id == ext.rel_id
                    && s.nrows == nrows
                    && if rev != 0 {
                        s.rev == rev
                    } else {
                        s.rev == 0 && s.src.strong_count() > 0 && Weak::ptr_eq(&s.src, &weak_src)
                    }
            })
            .map(|s| Arc::clone(&s.cell))
    }?;
    cell.get().cloned()
}

/// Builds an uncached, path-filtered `SharedGlobalRel` containing ONLY rows whose `path_col` matches one of the
/// current small batch's document paths (avoids allocating hundreds of MB of full-corpus hash tables on 1-file edits).
fn build_path_filtered_global_rel(
    cone: &CompiledCone,
    ext: &ExternalRead,
    pc: usize,
    src: &dyn VtabSource,
    call: &ExecCall<'_>,
) -> Result<Option<Arc<SharedGlobalRel>>, String> {
    let batch = call.batch();
    let ndocs = batch.docs.len();
    let mut batch_paths: FxHashSet<&str> = FxHashSet::default();
    for di in 0..ndocs {
        if !batch.docs.withheld(di) && batch.docs[di].len() > 0 {
            batch_paths.insert(batch.docs.path(di));
        }
    }
    if batch_paths.is_empty() {
        return Ok(None);
    }
    let nrows = src.len();
    let mut seen_atoms: FxHashSet<i64> = FxHashSet::default();
    let mut unique_p: Vec<i64> = Vec::new();
    let mut last_atom: Option<i64> = None;
    src.for_rows_in(0..nrows, &[pc], &mut |_r, vals| {
        let v = vals[0];
        if last_atom != Some(v) {
            last_atom = Some(v);
            if seen_atoms.insert(v) {
                unique_p.push(v);
            }
        }
        true
    });
    if unique_p.is_empty() {
        return Ok(None);
    }
    let p_strs = (call.call.texts)(&unique_p)?;
    let matching_p: FxHashSet<i64> = unique_p
        .into_iter()
        .zip(p_strs.iter())
        .filter_map(|(a, s)| batch_paths.contains(s.as_str()).then_some(a))
        .collect();
    if matching_p.is_empty() {
        return Ok(None);
    }
    let w = ext.cols.len();
    let all_cols: Vec<usize> = (0..w).collect();
    let has_sym = ext.cols.contains(&ColType::Sym);
    let mut flat: Vec<i64> = Vec::new();
    let mut atom_to_idx: FxHashMap<i64, usize> = FxHashMap::default();
    let mut unique_atoms: Vec<i64> = Vec::new();
    src.for_rows_in(0..nrows, &all_cols, &mut |_r, row| {
        if !matching_p.contains(&row[pc]) {
            return true;
        }
        for (c, &ct) in ext.cols.iter().enumerate() {
            let v = row[c];
            if has_sym && ct == ColType::Sym {
                let idx = *atom_to_idx.entry(v).or_insert_with(|| {
                    let next = unique_atoms.len();
                    unique_atoms.push(v);
                    next
                });
                flat.push(idx as i64);
            } else {
                flat.push(v);
            }
        }
        true
    });
    if flat.is_empty() {
        return Ok(None);
    }
    let mut syms = SymInterner::default();
    for s in cone.const_strs.iter().skip(1) {
        syms.intern(s);
    }
    let sym_map: Vec<i64> = if unique_atoms.is_empty() {
        Vec::new()
    } else {
        let strs = (call.call.texts)(&unique_atoms)?;
        strs.iter().map(|s| i64::from(syms.intern(s))).collect()
    };
    let mut store = RelStore::new(w, StoreKind::Table, 0);
    if !has_sym {
        for row in flat.chunks_exact(w) {
            store.insert(row);
        }
    } else {
        let mut row_buf = vec![0i64; w];
        for raw in flat.chunks_exact(w) {
            for (c, &ct) in ext.cols.iter().enumerate() {
                row_buf[c] = if ct == ColType::Sym { sym_map[raw[c] as usize] } else { raw[c] };
            }
            store.insert(&row_buf);
        }
    }
    prebuild_global_indexes(cone, ext.rel_id, &mut store);
    Ok(Some(Arc::new(SharedGlobalRel { cols: ext.cols.clone(), syms, store })))
}

/// Builds or retrieves the cross-chunk shared read-only `SharedGlobalRel` for an `ExtRows::Global` external.
fn get_or_build_global_rel(
    cone: &CompiledCone,
    ext: &ExternalRead,
    src: Arc<dyn VtabSource>,
    call: &ExecCall<'_>,
) -> Result<Arc<SharedGlobalRel>, String> {
    let nrows = src.len();
    let rev = src.revision().unwrap_or(0);
    let weak_src = Arc::downgrade(&src);
    let cell = {
        let mut cache = cone.global_cache.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let hit = cache.iter().find(|s| {
            s.rel_id == ext.rel_id
                && s.nrows == nrows
                && if rev != 0 {
                    s.rev == rev
                } else {
                    s.rev == 0 && s.src.strong_count() > 0 && Weak::ptr_eq(&s.src, &weak_src)
                }
        });
        if let Some(s) = hit {
            Arc::clone(&s.cell)
        } else {
            let cell = Arc::new(OnceLock::new());
            if let Some(existing) = cache.iter_mut().find(|s| s.rel_id == ext.rel_id) {
                *existing = GlobalCacheSlot {
                    rel_id: ext.rel_id,
                    rev,
                    nrows,
                    src: weak_src,
                    cell: Arc::clone(&cell),
                };
            } else {
                cache.push(GlobalCacheSlot {
                    rel_id: ext.rel_id,
                    rev,
                    nrows,
                    src: weak_src,
                    cell: Arc::clone(&cell),
                });
            }
            cell
        }
    };
    let built = cell.get_or_init(|| {
        let w = ext.cols.len();
        let all_cols: Vec<usize> = (0..w).collect();
        let has_sym = ext.cols.contains(&ColType::Sym);
        let mut syms = SymInterner::default();
        for s in cone.const_strs.iter().skip(1) {
            syms.intern(s);
        }
        let mut store = RelStore::new(w, StoreKind::Table, 0);
        if w == 0 {
            if nrows > 0 {
                store.insert(&[]);
            }
        } else if !has_sym {
            store.rows.reserve_exact(nrows * w);
            src.for_rows_in(0..nrows, &all_cols, &mut |_r, row| {
                store.insert(row);
                true
            });
        } else {
            let mut flat = Vec::with_capacity(nrows * w);
            let mut atom_to_idx: FxHashMap<i64, usize> = FxHashMap::default();
            let mut unique_atoms: Vec<i64> = Vec::new();
            src.for_rows_in(0..nrows, &all_cols, &mut |_r, row| {
                for (c, &ct) in ext.cols.iter().enumerate() {
                    let v = row[c];
                    if ct == ColType::Sym {
                        let idx = *atom_to_idx.entry(v).or_insert_with(|| {
                            let next = unique_atoms.len();
                            unique_atoms.push(v);
                            next
                        });
                        flat.push(idx as i64);
                    } else {
                        flat.push(v);
                    }
                }
                true
            });
            drop(atom_to_idx);
            let sym_map: Vec<i64> = if unique_atoms.is_empty() {
                Vec::new()
            } else {
                let strs = (call.call.texts)(&unique_atoms)?;
                strs.iter().map(|s| i64::from(syms.intern(s))).collect()
            };
            drop(unique_atoms);
            store.rows.reserve_exact(nrows * w);
            let mut row_buf = vec![0i64; w];
            for raw in flat.chunks_exact(w) {
                for (c, &ct) in ext.cols.iter().enumerate() {
                    row_buf[c] = if ct == ColType::Sym { sym_map[raw[c] as usize] } else { raw[c] };
                }
                store.insert(&row_buf);
            }
        }
        prebuild_global_indexes(cone, ext.rel_id, &mut store);
        Ok(Arc::new(SharedGlobalRel { cols: ext.cols.clone(), syms, store }))
    });
    built.clone()
}

/// Decodes all external batch reads ONCE per batch, pre-filtering per-doc inputs BEFORE resolving symbol atoms,
/// packing rows flat (zero per-row Vecs), and sharing `Global` externals via `SharedGlobalRel` across all chunks!
fn load_batch_externals(cone: &CompiledCone, call: &ExecCall<'_>) -> Result<Vec<BatchExternal>, String> {
    let batch = call.batch();
    let ndocs = batch.docs.len();
    let mut out = Vec::with_capacity(cone.externals.len());
    for ext in &cone.externals {
        let Some(src) = call.read_opt(&ext.name) else {
            continue;
        };
        let nrows = src.len();
        if nrows == 0 {
            continue;
        }
        let w = ext.cols.len();
        let all_cols: Vec<usize> = (0..w).collect();
        let has_sym = ext.cols.contains(&ColType::Sym);

        if let Some(nc) = ext.node_col {
            // 1. Pre-filter rows belonging to this batch's documents FIRST (skips ~99% of cross-chunk corpus rows!).
            let mut matched: Vec<(usize, u32, usize)> = Vec::new();
            let mut memo = 0u32;
            src.for_rows_in(0..nrows, &[nc], &mut |r, vals| {
                let raw_n = vals[0];
                if let Some((di, low)) = batch.cell_at(raw_n, &mut memo)
                    && di < ndocs
                {
                    let p = &batch.docs[di];
                    if let Some(local) = p.local_of(low)
                        && local < p.len()
                    {
                        matched.push((di, local, r));
                    }
                }
                true
            });
            if matched.is_empty() {
                continue;
            }
            let mut by_doc: Vec<Vec<i64>> = vec![Vec::new(); ndocs];
            let mut atom_to_idx: FxHashMap<i64, i64> = FxHashMap::default();
            let mut unique_atoms: Vec<i64> = Vec::new();
            let mut rbuf = vec![0i64; w];
            let mut row_memo = crate::code_rule_dsl::facts::vtab::NO_MEMO;
            for (di, local, r) in matched {
                src.row_at_memo(r, &all_cols, &mut rbuf, &mut row_memo);
                let dst = &mut by_doc[di];
                for (c, &ct) in ext.cols.iter().enumerate() {
                    if c == nc {
                        dst.push(i64::from(local));
                    } else if has_sym && ct == ColType::Sym {
                        let a = rbuf[c];
                        let idx = *atom_to_idx.entry(a).or_insert_with(|| {
                            let next = unique_atoms.len() as i64;
                            unique_atoms.push(a);
                            next
                        });
                        dst.push(idx);
                    } else {
                        dst.push(rbuf[c]);
                    }
                }
            }
            let strs = if unique_atoms.is_empty() { Vec::new() } else { (call.call.texts)(&unique_atoms)? };
            out.push(BatchExternal { rel_id: ext.rel_id, cols: ext.cols.clone(), strs, rows: ExtRows::ByDocIdx(by_doc) });
        } else if let Some(dc) = ext.doc_col {
            // 2. Pre-filter by this batch's document file keys (using `src.lookup` when indexed & selective!).
            let mut key_set: FxHashSet<i64> = FxHashSet::default();
            let mut key_vec: Vec<i64> = Vec::with_capacity(ndocs);
            for di in 0..ndocs {
                if !batch.docs.withheld(di) && batch.docs[di].len() > 0 {
                    let fk = i64::from(batch.docs[di].file());
                    if key_set.insert(fk) {
                        key_vec.push(fk);
                    }
                }
            }
            if key_vec.is_empty() {
                continue;
            }
            let mut map: FxHashMap<i64, Vec<i64>> = FxHashMap::default();
            let mut atom_to_idx: FxHashMap<i64, i64> = FxHashMap::default();
            let mut unique_atoms: Vec<i64> = Vec::new();
            let mut push_row = |row: &[i64]| {
                let dk = row[dc];
                let dst = map.entry(dk).or_default();
                for (c, &ct) in ext.cols.iter().enumerate() {
                    if has_sym && ct == ColType::Sym {
                        let a = row[c];
                        let idx = *atom_to_idx.entry(a).or_insert_with(|| {
                            let next = unique_atoms.len() as i64;
                            unique_atoms.push(a);
                            next
                        });
                        dst.push(idx);
                    } else {
                        dst.push(row[c]);
                    }
                }
            };
            if src.indexed(dc)
                && key_vec.len() * 4 < nrows
                && let Some(cand_rows) = src.lookup(dc, &key_vec)
            {
                let mut rbuf = vec![0i64; w];
                let mut row_memo = crate::code_rule_dsl::facts::vtab::NO_MEMO;
                for r in cand_rows {
                    src.row_at_memo(r, &all_cols, &mut rbuf, &mut row_memo);
                    push_row(&rbuf);
                }
            } else {
                src.for_rows_in(0..nrows, &all_cols, &mut |_r, row| {
                    if key_set.contains(&row[dc]) {
                        push_row(row);
                    }
                    true
                });
            }
            if map.is_empty() {
                continue;
            }
            let strs = if unique_atoms.is_empty() { Vec::new() } else { (call.call.texts)(&unique_atoms)? };
            out.push(BatchExternal { rel_id: ext.rel_id, cols: ext.cols.clone(), strs, rows: ExtRows::ByDoc(map) });
        } else if let Some(pc) = ext.path_col
            && ndocs <= 4
            && nrows >= 4_096
        {
            // 3a. Small incremental edit chunk: reuse warm cache if already built, else filter by the 1..4 doc paths
            // in this batch instead of allocating a full-corpus `SharedGlobalRel`.
            let shared = if let Some(hit) = find_cached_global_rel(cone, ext, src) {
                Some(hit?)
            } else {
                build_path_filtered_global_rel(cone, ext, pc, src.as_ref(), call)?
            };
            if let Some(shared) = shared {
                out.push(BatchExternal {
                    rel_id: ext.rel_id,
                    cols: ext.cols.clone(),
                    strs: Vec::new(),
                    rows: ExtRows::Global(shared),
                });
            }
        } else {
            // 3b. Shared read-only global external built ONCE across all chunks and workers!
            let shared = get_or_build_global_rel(cone, ext, Arc::clone(src), call)?;
            out.push(BatchExternal {
                rel_id: ext.rel_id,
                cols: ext.cols.clone(),
                strs: Vec::new(),
                rows: ExtRows::Global(shared),
            });
        }
    }
    Ok(out)
}

/// Runs a `CompiledCone` on one document `doc_idx`, returning its exit rows.
fn run_doc(
    cone: &CompiledCone,
    batch: &Batch,
    doc_idx: usize,
    externals: &[BatchExternal],
    cache_plan: &DocCachePlan,
    cache_stats: &mut DocCacheStats,
    ws: &mut WorkerState,
) -> DocOut {
    let p = &batch.docs[doc_idx];
    let doc_key = i64::from(batch.docs.key(doc_idx));
    let prof_on = ws.stratum_ns.is_some();

    // Cross-phase `RunDocCache` lookup for `pure_doc_pkg` host cones (`py_names` -> `main`).
    let can_cache = cone.pure_doc_pkg && !p.is_anchored() && p.key() == p.file() && (cache_plan.read_enabled || cache_plan.write_enabled);
    let cache_key = if can_cache { Some(doc_cache_key(p, doc_key)) } else { None };
    let doc_ext_hash = if can_cache && cache_plan.has_doc_ext {
        Some(cache_plan.doc_ext_idx.map_or_else(
            || std::hash::Hasher::finish(&rustc_hash::FxHasher::default()),
            |i| hash_ext_rows(&externals[i], i64::from(p.file())),
        ))
    } else {
        None
    };
    let pkg_ext_hash = if can_cache && cache_plan.has_pkg_ext {
        Some(cache_plan.pkg_ext_idx.map_or_else(
            || std::hash::Hasher::finish(&rustc_hash::FxHasher::default()),
            |i| hash_ext_rows(&externals[i], i64::from(p.file())),
        ))
    } else {
        None
    };

    let mut cached_entry: Option<Arc<CachedDocRels>> = None;
    let mut cached_rel: Vec<Option<usize>> = Vec::new();
    let mut cached_sym_map: Vec<u32> = Vec::new();
    let mut run_stratum: Option<Vec<bool>> = None;
    let mut need_tape = true;

    if cache_plan.read_enabled
        && let Some(key) = cache_key
        && let Some(entry) = crate::code_rule_dsl::facts::layer_source::RunDocCache::get::<CachedDocRels>("cone_vm", key, 0)
    {
        let doc_ok = doc_ext_hash.is_none_or(|h| entry.doc_ext_hash == Some(h));
        let pkg_ok = pkg_ext_hash.is_none_or(|h| entry.pkg_ext_hash == Some(h));
        if doc_ok && pkg_ok {
            let nrels = cone.rels.len();
            let mut crel: Vec<Option<usize>> = vec![None; nrels];
            let mut any_match = false;
            for (ci, &(fp, _)) in entry.rels.iter().enumerate() {
                if let Some(&rid) = cone.fp_to_rel.get(&fp) {
                    crel[rid] = Some(ci);
                    any_match = true;
                }
            }
            if any_match {
                let nstrata = cone.strata.len();
                let mut needed_rel = vec![false; nrels];
                let mut rstrat = vec![false; nstrata];
                let mut queue: Vec<usize> = Vec::new();
                let mut matched_exits = 0u64;
                for &erid in &cone.exit_rel_ids {
                    if crel[erid].is_some() {
                        matched_exits += 1;
                    } else {
                        needed_rel[erid] = true;
                        queue.push(erid);
                    }
                }
                while let Some(rid) = queue.pop() {
                    if let Some(si) = cone.rel_producer[rid]
                        && !rstrat[si]
                    {
                        rstrat[si] = true;
                        for &dep in &cone.stratum_reads[si] {
                            // If this cone uses sparse mode and will read the tape, intermediate cached relations
                            // use canonical local node IDs rather than sparse indices, so recompute them if needed.
                            let can_use_intermediate = crel[dep].is_some() && cone.tape_schema.sparse_root_kinds.is_empty();
                            if !can_use_intermediate && !needed_rel[dep] {
                                needed_rel[dep] = true;
                                queue.push(dep);
                            }
                        }
                    }
                }
                let any_run = rstrat.iter().any(|&x| x);
                let skipped_count = rstrat.iter().filter(|&&x| !x).count() as u64;
                cache_stats.hit_docs += 1;
                cache_stats.matched_exit_hits += matched_exits;
                cache_stats.strata_skipped += skipped_count;

                // Map document-local cached symbols into this shard's `SymInterner` once.
                let nsyms = entry.sym_len();
                let mut smap = Vec::with_capacity(nsyms);
                for i in 0..nsyms {
                    smap.push(ws.scratch.syms.intern(entry.sym(i)));
                }

                // Fast path: every exit is satisfied by `RunDocCache` — skip `DocTape::read_into` AND all strata!
                if !any_run {
                    cache_stats.full_hit_docs += 1;
                    cache_stats.tape_skipped_docs += 1;
                    let mut exits = Vec::with_capacity(cone.exit_rel_ids.len());
                    for &erid in &cone.exit_rel_ids {
                        let ci = crel[erid].expect("all exits satisfied on full cache hit");
                        exits.push(materialize_cached_rows(&entry.rels[ci].1, &cone.rels[erid].cols, &smap));
                    }
                    return DocOut { doc_idx, exits };
                }

                need_tape = (0..nstrata).any(|si| rstrat[si] && (cone.stratum_uses_tape[si] || !cone.stratum_req_kinds[si].is_empty()));
                if !need_tape {
                    cache_stats.tape_skipped_docs += 1;
                }
                cached_entry = Some(entry);
                cached_rel = crel;
                cached_sym_map = smap;
                run_stratum = Some(rstrat);
            }
        }
    }

    let mut tape = if need_tape {
        let t_tape = prof_on.then(std::time::Instant::now);
        let t = DocTape::read_into(&mut ws.tape_buf, batch, doc_idx, p, doc_key, &cone.tape_schema, &cone.code_tables, &mut ws.tape_cache);
        if let Some(t0) = t_tape {
            ws.tape_ns += t0.elapsed().as_nanos() as u64;
        }
        t
    } else {
        DocTape::dummy(&mut ws.tape_buf, batch, doc_idx, p, doc_key)
    };

    // Reset reusable per-document stores in O(|rows|) time (static fact tables & shared globals stay intact!).
    // When `need_tape == false`, size node-indexed stores to `p.len()` so loaded cached relations index cleanly.
    let tape_n = if need_tape { tape.n } else { p.len() as usize };
    for (rid, st) in ws.stores.iter_mut().enumerate() {
        if !ws.is_static_rel[rid] {
            st.reset(tape_n);
        }
    }

    // Populate any cached relations that are read by remaining strata (when partial cache hit).
    if let (Some(entry), Some(rstrat)) = (&cached_entry, &run_stratum) {
        let mut loaded = vec![false; cone.rels.len()];
        for (si, &do_run) in rstrat.iter().enumerate() {
            if !do_run {
                continue;
            }
            for &dep in &cone.stratum_reads[si] {
                if !loaded[dep]
                    && let Some(ci) = cached_rel[dep]
                    && cone.tape_schema.sparse_root_kinds.is_empty()
                {
                    loaded[dep] = true;
                    insert_cached_into_store(&entry.rels[ci].1, &cone.rels[dep].cols, &cached_sym_map, &mut ws.stores[dep]);
                }
            }
        }
    }

    // Populate per-document external inputs (`ExtRows::Global` is already bound via zero-copy `shared_global`).
    let mut row_buf = [0i64; 16];
    for ext in externals {
        let (rows_slice, node_already_local): (&[i64], bool) = match &ext.rows {
            ExtRows::ByDoc(map) => match map.get(&tape.file_key) {
                Some(v) if !v.is_empty() => (v.as_slice(), false),
                _ => continue,
            },
            ExtRows::ByDocIdx(by_doc) => {
                let v = &by_doc[doc_idx];
                if v.is_empty() {
                    continue;
                }
                (v.as_slice(), true)
            }
            ExtRows::Global(_) => continue,
        };
        let st = &mut ws.stores[ext.rel_id];
        let w = ext.cols.len();
        if w == 0 {
            continue;
        }
        for src_row in rows_slice.chunks_exact(w) {
            let mut valid = true;
            for (c, &ct) in ext.cols.iter().enumerate() {
                let v = src_row[c];
                let mapped = match ct {
                    ColType::Sym => i64::from(ws.scratch.syms.intern(&ext.strs[v as usize])),
                    ColType::Node if node_already_local || v < 0 => v,
                    ColType::Node => match p.local_of(v as u32) {
                        Some(l) if (l as usize) < tape_n => i64::from(l),
                        _ => {
                            valid = false;
                            break;
                        }
                    },
                    ColType::Int => v,
                };
                if c < row_buf.len() {
                    row_buf[c] = mapped;
                }
            }
            if valid {
                if w <= row_buf.len() {
                    st.insert(&row_buf[..w]);
                } else {
                    let mut vrow = Vec::with_capacity(w);
                    for (c, &ct) in ext.cols.iter().enumerate() {
                        let v = src_row[c];
                        vrow.push(match ct {
                            ColType::Sym => i64::from(ws.scratch.syms.intern(&ext.strs[v as usize])),
                            ColType::Node if node_already_local || v < 0 => v,
                            ColType::Node => i64::from(p.local_of(v as u32).unwrap_or(0)),
                            ColType::Int => v,
                        });
                    }
                    st.insert(&vrow);
                }
            }
        }
    }

    // Execute strata in topological order (skipping strata already satisfied by `RunDocCache`!).
    let stores = &mut ws.stores;
    let delta_ranges = &mut ws.delta_ranges;
    let scratch = &mut ws.scratch;
    let will_publish = cache_plan.write_enabled && cache_key.is_some() && !cache_plan.publish_rids.is_empty() && cached_entry.is_none();
    let mut unpublishable = if will_publish { vec![false; cone.rels.len()] } else { Vec::new() };
    for (si, stratum) in cone.strata.iter().enumerate() {
        if let Some(rstrat) = &run_stratum
            && !rstrat[si]
        {
            continue;
        }
        let req_kinds = &cone.stratum_req_kinds[si];
        let req_rels = &cone.stratum_req_rels[si];
        let skip_by_kind = !req_kinds.is_empty() && req_kinds.iter().all(|&k| tape.nodes_of_kind(k).is_empty());
        let skip_by_rel = !req_rels.is_empty() && req_rels.iter().all(|&r| stores[r].is_empty());
        let skip = skip_by_kind || skip_by_rel;
        if will_publish {
            let demand_skip = (skip_by_kind && cone.stratum_kind_is_demand[si]) || skip_by_rel;
            let dep_unpub = !skip && cone.stratum_reads[si].iter().any(|&dep| unpublishable[dep]);
            if demand_skip || dep_unpub {
                let heads: &[usize] = match stratum {
                    StratumPlan::NonRecursive { heads, .. } | StratumPlan::Recursive { heads, .. } => heads,
                    StratumPlan::KeyedWalk(kw) => std::slice::from_ref(&kw.walk_rel),
                };
                for &h in heads {
                    unpublishable[h] = true;
                }
            }
        }
        if !skip {
            let t0 = if prof_on { Some(std::time::Instant::now()) } else { None };
            match stratum {
                StratumPlan::NonRecursive { rules, .. } => {
                    for rule in rules {
                        run_rule_ops(cone, rule, &rule.ops, &mut tape, stores, delta_ranges, scratch);
                    }
                }
                StratumPlan::Recursive { heads, seed_rules, rec_rules } => {
                    for rule in seed_rules {
                        run_rule_ops(cone, rule, &rule.ops, &mut tape, stores, delta_ranges, scratch);
                    }
                    let mut d_start_stack = [0usize; 8];
                    let mut d_start_heap: Vec<usize> = if heads.len() > d_start_stack.len() { vec![0; heads.len()] } else { Vec::new() };
                    let d_start: &mut [usize] = if heads.len() <= d_start_stack.len() { &mut d_start_stack[..heads.len()] } else { &mut d_start_heap };
                    loop {
                        let mut any_new = false;
                        for (hi, &h) in heads.iter().enumerate() {
                            let end = stores[h].len();
                            delta_ranges[h] = (d_start[hi], end);
                            if d_start[hi] < end {
                                any_new = true;
                            }
                            d_start[hi] = end;
                        }
                        if !any_new {
                            break;
                        }
                        for rule in rec_rules {
                            for (d_rel, d_ops) in &rule.delta_variants {
                                let (lo, hi) = delta_ranges[*d_rel];
                                if lo >= hi {
                                    continue;
                                }
                                run_rule_ops(cone, rule, d_ops, &mut tape, stores, delta_ranges, scratch);
                            }
                        }
                    }
                    for &h in heads {
                        delta_ranges[h] = (0, 0);
                    }
                }
                StratumPlan::KeyedWalk(kw) => {
                    run_keyed_walk(cone, kw, &mut tape, stores, delta_ranges, scratch);
                }
            }
            if let (Some(t0), Some(ns)) = (t0, ws.stratum_ns.as_mut()) {
                ns[si] += t0.elapsed().as_nanos() as u64;
                if let Some(rc) = ws.stratum_rows.as_mut() {
                    let heads: &[usize] = match stratum {
                        StratumPlan::NonRecursive { heads, .. } | StratumPlan::Recursive { heads, .. } => heads,
                        StratumPlan::KeyedWalk(kw) => std::slice::from_ref(&kw.walk_rel),
                    };
                    for &h in heads {
                        rc[si] += stores[h].len() as u64;
                    }
                }
            }
        }
        // Reset dead internal relations immediately after their final consumer stratum finishes (except relations
        // scheduled for publication into `RunDocCache` at the end of `run_doc`), releasing only mega-file outlier
        // capacities (`> 64k` elements) per-doc while normal capacities stay warm across the shard.
        for &rid in &cone.stratum_dead_rels[si] {
            if !ws.is_static_rel[rid] && !(will_publish && cache_plan.keep_for_publish[rid]) {
                let st = &mut stores[rid];
                st.reset(0);
                st.shrink_if_outlier();
            }
        }
    }

    // Publish compact `CachedDocRels` into `RunDocCache` before moving exit stores out!
    let sparse_local = tape.sparse_local;
    if will_publish
        && let Some(key) = cache_key
    {
        let mut sym_buf = String::new();
        let mut sym_offs: Vec<u32> = vec![0];
        let mut sym_remap: FxHashMap<u32, u32> = FxHashMap::default();
        let mut rels_out: Vec<(u128, CachedRows)> = Vec::with_capacity(cache_plan.publish_rids.len());
        let mut est_bytes = 96usize;
        for &rid in &cache_plan.publish_rids {
            if unpublishable[rid] {
                continue;
            }
            let packed = pack_store_for_cache(
                &stores[rid],
                &cone.rels[rid].cols,
                sparse_local,
                &scratch.syms,
                &mut sym_buf,
                &mut sym_offs,
                &mut sym_remap,
            );
            est_bytes += 32 + packed.est_bytes();
            rels_out.push((cone.rel_fp[rid], packed));
        }
        sym_buf.shrink_to_fit();
        sym_offs.shrink_to_fit();
        est_bytes += sym_buf.len() + sym_offs.len() * 4;
        let entry = Arc::new(CachedDocRels {
            doc_ext_hash,
            pkg_ext_hash,
            sym_buf,
            sym_offs,
            rels: rels_out,
        });
        crate::code_rule_dsl::facts::layer_source::RunDocCache::put("cone_vm", key, 0, entry, est_bytes);
        cache_stats.published_docs += 1;
    }

    // Extract ONLY exit relations (direct from cache on hit, or zero-copy `std::mem::take` from stores)!
    let mut exits = Vec::with_capacity(cone.exit_rel_ids.len());
    for &rid in &cone.exit_rel_ids {
        if let Some(entry) = &cached_entry
            && let Some(ci) = cached_rel[rid]
        {
            exits.push(materialize_cached_rows(&entry.rels[ci].1, &cone.rels[rid].cols, &cached_sym_map));
            continue;
        }
        let st = &mut stores[rid];
        if st.kind == StoreKind::NodeBits {
            let mut packed = Vec::with_capacity(st.node_list.len());
            if sparse_local.is_empty() {
                for &n in &st.node_list {
                    packed.push(i64::from(n));
                }
            } else {
                for &n in &st.node_list {
                    packed.push(i64::from(sparse_local[n as usize]));
                }
            }
            exits.push(packed);
        } else if st.width == 0 {
            exits.push(if st.has_empty_row { vec![1] } else { Vec::new() });
        } else if st.rows.is_empty() {
            exits.push(Vec::new());
        } else {
            // For small exit buffers keep `st.rows` capacity warm on the worker and hand off an exact-sized Vec;
            // for larger exits move zero-copy and trim >2x overallocation so `ConeValue` stays compact in flight.
            let mut rows = if st.rows.len() <= 256 {
                st.rows.clone()
            } else {
                let mut taken = std::mem::take(&mut st.rows);
                if taken.capacity() > taken.len().saturating_mul(2) {
                    taken.shrink_to_fit();
                }
                taken
            };
            if !sparse_local.is_empty() && !rows.is_empty() {
                let cols = &cone.rels[rid].cols;
                let w = cols.len();
                if cols.contains(&ColType::Node) {
                    for row in rows.chunks_exact_mut(w) {
                        for (c, &ct) in cols.iter().enumerate() {
                            if ct == ColType::Node && row[c] >= 0 {
                                row[c] = i64::from(sparse_local[row[c] as usize]);
                            }
                        }
                    }
                }
            }
            exits.push(rows);
        }
    }
    DocOut { doc_idx, exits }
}

/// Stage B Specializer #1: Tight in-register keyed functional-parent walk loop (e.g., `walk` LEGB chain!).
fn run_keyed_walk(
    cone: &CompiledCone,
    kw: &KeyedWalkPlan,
    tape: &mut DocTape<'_>,
    stores: &mut [RelStore],
    delta_ranges: &[(usize, usize)],
    ws: &mut ExecScratch,
) {
    // 1. Run seed rules for `walk_rel`.
    for sr in &kw.seed_rules {
        run_rule_ops(cone, sr, &sr.ops, tape, stores, delta_ranges, ws);
    }
    let seed_len = stores[kw.walk_rel].len();
    if seed_len == 0 || stores[kw.step_rel].is_empty() {
        for pr in &kw.post_rules {
            run_rule_ops(cone, pr, &pr.ops, tape, stores, delta_ranges, ws);
        }
        return;
    }

    // 2. Build O(1) array step table `step_one[from] = to` reusing `ws.step_one` (zero per-doc heap alloc!).
    let step_st = &stores[kw.step_rel];
    let step_w = step_st.width;
    let step_n = step_st.len();
    if ws.step_one.len() < tape.n {
        ws.step_one.resize(tape.n, NONE);
    }
    ws.step_touched.clear();
    let mut step_extra: FxHashMap<u32, Vec<u32>> = FxHashMap::default();
    for r in 0..step_n {
        let row = &step_st.rows[r * step_w..(r + 1) * step_w];
        let from = row[kw.step_from_col] as u32;
        let to = row[kw.step_to_col] as u32;
        if (from as usize) < tape.n {
            if ws.step_one[from as usize] == NONE {
                ws.step_one[from as usize] = to;
                ws.step_touched.push(from);
            } else {
                step_extra.entry(from).or_default().push(to);
            }
        }
    }

    // 3. Chase parent chains directly from `walk_st.rows[0..seed_len]` with ZERO `seeds.clone()` allocation!
    let walk_w = stores[kw.walk_rel].width;
    let mut cur_stack = [0i64; 16];
    let mut cur_heap: Vec<i64> = if walk_w > 16 { vec![0i64; walk_w] } else { Vec::new() };
    let mut gbuf = [0i64; 16];
    let mut worklist: Vec<Vec<i64>> = Vec::new();
    let max_depth = tape.n + 1;

    let mut walk_st = std::mem::replace(
        &mut stores[kw.walk_rel],
        RelStore::new(0, StoreKind::Table, 0),
    );
    let n_const = cone.const_strs.len();
    let can_step = |row: &[i64], stores: &[RelStore], syms: &SymInterner, gbuf: &mut [i64; 16]| -> bool {
        let holds = |st: &RelStore, cols: &[usize], gbuf: &mut [i64; 16]| -> bool {
            if st.is_empty() {
                return false;
            }
            if let Some(g) = &st.shared_global {
                if cols.len() == 2 {
                    let Some(a) = to_global_val(row[cols[0]], g.cols[0], n_const, syms, &g.syms) else {
                        return false;
                    };
                    let Some(b) = to_global_val(row[cols[1]], g.cols[1], n_const, syms, &g.syms) else {
                        return false;
                    };
                    return g.store.contains_2(a, b);
                }
                for (i, &wc) in cols.iter().enumerate() {
                    let Some(gv) = to_global_val(row[wc], g.cols[i], n_const, syms, &g.syms) else {
                        return false;
                    };
                    gbuf[i] = gv;
                }
                return g.store.contains_exact(&gbuf[..cols.len()]);
            }
            if cols.len() == 2 {
                return st.contains_2(row[cols[0]], row[cols[1]]);
            }
            for (i, &wc) in cols.iter().enumerate() {
                gbuf[i] = row[wc];
            }
            st.contains_exact(&gbuf[..cols.len()])
        };
        kw.step_guards.iter().any(|clause| {
            clause.pos_guards.iter().all(|(rid, cols)| holds(&stores[*rid], cols, gbuf))
                && clause.neg_guards.iter().all(|(rid, cols)| !holds(&stores[*rid], cols, gbuf))
        })
    };

    let step_one = &ws.step_one;
    for s_idx in 0..seed_len {
        let cur_row: &mut [i64] = if walk_w <= 16 {
            &mut cur_stack[..walk_w]
        } else {
            &mut cur_heap[..]
        };
        if matches!(walk_st.kind, StoreKind::NodeBits) {
            cur_row[0] = i64::from(walk_st.node_list[s_idx]);
        } else {
            cur_row.copy_from_slice(&walk_st.rows[s_idx * walk_w..(s_idx + 1) * walk_w]);
        }
        let mut depth = 0usize;
        loop {
            if depth >= max_depth || !can_step(cur_row, stores, &ws.syms, &mut gbuf) {
                break;
            }
            depth += 1;
            let cur_s = cur_row[kw.state_col] as u32;
            if (cur_s as usize) >= tape.n {
                break;
            }
            let next_s = step_one[cur_s as usize];
            if next_s == NONE {
                break;
            }
            if !step_extra.is_empty()
                && let Some(extras) = step_extra.get(&cur_s)
            {
                for &ex in extras {
                    let mut branch = cur_row.to_vec();
                    branch[kw.state_col] = i64::from(ex);
                    let ins = if walk_w == 3 {
                        walk_st.insert_3(branch[0], branch[1], branch[2])
                    } else if walk_w == 2 {
                        walk_st.insert_2(branch[0], branch[1])
                    } else {
                        walk_st.insert(&branch)
                    };
                    if ins {
                        worklist.push(branch);
                    }
                }
            }
            cur_row[kw.state_col] = i64::from(next_s);
            let ins = if walk_w == 3 {
                walk_st.insert_3(cur_row[0], cur_row[1], cur_row[2])
            } else if walk_w == 2 {
                walk_st.insert_2(cur_row[0], cur_row[1])
            } else {
                walk_st.insert(cur_row)
            };
            if !ins {
                break;
            }
        }
        while let Some(mut branch) = worklist.pop() {
            let mut bdepth = 0usize;
            loop {
                if bdepth >= max_depth || !can_step(&branch, stores, &ws.syms, &mut gbuf) {
                    break;
                }
                bdepth += 1;
                let cur_s = branch[kw.state_col] as u32;
                if (cur_s as usize) >= tape.n {
                    break;
                }
                let next_s = step_one[cur_s as usize];
                if next_s == NONE {
                    break;
                }
                if let Some(extras) = step_extra.get(&cur_s) {
                    for &ex in extras {
                        let mut b2 = branch.clone();
                        b2[kw.state_col] = i64::from(ex);
                        if walk_st.insert(&b2) {
                            worklist.push(b2);
                        }
                    }
                }
                branch[kw.state_col] = i64::from(next_s);
                if !walk_st.insert(&branch) {
                    break;
                }
            }
        }
    }
    for &f in &ws.step_touched {
        ws.step_one[f as usize] = NONE;
    }
    stores[kw.walk_rel] = walk_st;

    for pr in &kw.post_rules {
        run_rule_ops(cone, pr, &pr.ops, tape, stores, delta_ranges, ws);
    }
}

/// Ensures every lazy `KeyIndex` and `AggIndex` referenced by `ops` is up-to-date BEFORE entering the inner loop,
/// allowing `stores` to be borrowed immutably (`&[RelStore]`) during execution!
fn prepare_indexes(cone: &CompiledCone, ops: &[Op], stores: &mut [RelStore]) {
    for op in ops {
        match op {
            Op::ProbeRel { rel_id, delta_only: false, key_cols, eq_checks, .. } => {
                let st = &mut stores[*rel_id];
                if st.shared_global.is_some() || st.is_empty() || st.kind == StoreKind::NodeBits {
                    continue;
                }
                if key_cols.len() == st.width && eq_checks.is_empty() {
                    // Exact full-row check uses `contains_exact` directly — no KeyIndex needed!
                    continue;
                }
                if st.kind == StoreKind::NodeIndexed
                    && key_cols.first() == Some(&0)
                    && (key_cols.len() == 1 || !st.is_node_overflow())
                {
                    continue;
                }
                let is_node_col = key_cols.len() == 1
                    && cone.rels[*rel_id].cols.get(key_cols[0] as usize) == Some(&ColType::Node);
                st.ensure_index_typed(key_cols, is_node_col);
            }
            Op::AntiRel { rel_id, key_cols, .. } => {
                let st = &mut stores[*rel_id];
                if st.shared_global.is_some() || st.is_empty() || st.kind == StoreKind::NodeBits || key_cols.is_empty() {
                    continue;
                }
                if key_cols.len() == st.width {
                    // Exact full-row lookup uses `contains_exact` directly — no index needed!
                    continue;
                }
                if st.kind == StoreKind::NodeIndexed
                    && key_cols.first() == Some(&0)
                    && (key_cols.len() == 1 || !st.is_node_overflow())
                {
                    continue;
                }
                let is_node_col = key_cols.len() == 1
                    && cone.rels[*rel_id].cols.get(key_cols[0] as usize) == Some(&ColType::Node);
                st.ensure_index_typed(key_cols, is_node_col);
            }
            Op::AggRel { rel_id, index_key, .. } => {
                if stores[*rel_id].shared_global.is_none() {
                    stores[*rel_id].ensure_agg_index(index_key);
                }
            }
            Op::AggStrJoin { rel_id, key_cols, .. } => {
                let st = &mut stores[*rel_id];
                if st.is_empty() || key_cols.is_empty() {
                    continue;
                }
                if st.kind == StoreKind::NodeIndexed
                    && key_cols.first() == Some(&0)
                    && (key_cols.len() == 1 || !st.is_node_overflow())
                {
                    continue;
                }
                let is_node_col = key_cols.len() == 1
                    && cone.rels[*rel_id].cols.get(key_cols[0] as usize) == Some(&ColType::Node);
                st.ensure_index_typed(key_cols, is_node_col);
            }
            _ => {}
        }
    }
}

#[inline]
fn to_global_val(v: i64, ct: ColType, n_const: usize, worker_syms: &SymInterner, g_syms: &SymInterner) -> Option<i64> {
    if ct != ColType::Sym || (v as usize) < n_const {
        return Some(v);
    }
    g_syms.lookup(worker_syms.get(v as u32)).map(i64::from)
}

#[inline]
fn from_global_val(v: i64, ct: ColType, n_const: usize, worker_syms: &mut SymInterner, g_syms: &SymInterner) -> i64 {
    if ct != ColType::Sym || (v as usize) < n_const {
        return v;
    }
    i64::from(worker_syms.intern(g_syms.get(v as u32)))
}

#[inline]
fn apply_global_col_bind(
    bind: ColBind,
    raw_val: i64,
    ct: ColType,
    n_const: usize,
    regs: &mut [i64],
    worker_syms: &mut SymInterner,
    g_syms: &SymInterner,
) -> bool {
    match bind {
        ColBind::Wild | ColBind::Key(_) => true,
        ColBind::Check(rc) => to_global_val(read_rc(rc, regs), ct, n_const, worker_syms, g_syms) == Some(raw_val),
        ColBind::Bind(r) => {
            regs[r as usize] = from_global_val(raw_val, ct, n_const, worker_syms, g_syms);
            true
        }
    }
}

#[inline]
fn make_global_small_key(
    key_cols: &[u8],
    key_srcs: &[RegOrConst],
    g: &SharedGlobalRel,
    n_const: usize,
    regs: &[i64],
    worker_syms: &SymInterner,
) -> Option<SmallKey> {
    let k = key_srcs.len();
    if k <= 8 {
        let mut buf = [0i64; 8];
        for i in 0..k {
            let v = read_rc(key_srcs[i], regs);
            buf[i] = to_global_val(v, g.cols[key_cols[i] as usize], n_const, worker_syms, &g.syms)?;
        }
        Some(SmallKey::from_slice(&buf[..k]))
    } else {
        let mut v = Vec::with_capacity(k);
        for i in 0..k {
            let rv = read_rc(key_srcs[i], regs);
            v.push(to_global_val(rv, g.cols[key_cols[i] as usize], n_const, worker_syms, &g.syms)?);
        }
        Some(SmallKey::Many(v))
    }
}

/// Executes one compiled rule (or semi-naive delta variant) and flushes newly produced head rows into `stores[head_rel]`.
fn run_rule_ops(
    cone: &CompiledCone,
    rule: &RulePlan,
    ops: &[Op],
    tape: &mut DocTape<'_>,
    stores: &mut [RelStore],
    delta_ranges: &[(usize, usize)],
    ws: &mut ExecScratch,
) {
    // Fast skip: if any positive ScanRel/ProbeRel/ScanKind/CheckInKs/ScanInKs reads an empty set, yield 0 rows!
    let mut reads_head = false;
    for op in ops {
        match op {
            Op::ScanRel { rel_id, delta_only, .. } | Op::ProbeRel { rel_id, delta_only, .. } => {
                if *rel_id == rule.head_rel {
                    reads_head = true;
                }
                if *delta_only {
                    let (lo, hi) = delta_ranges[*rel_id];
                    if lo >= hi {
                        return;
                    }
                } else if stores[*rel_id].is_empty() {
                    return;
                }
            }
            Op::AntiRel { rel_id, .. } | Op::AggRel { rel_id, .. } => {
                if *rel_id == rule.head_rel {
                    reads_head = true;
                }
            }
            Op::ScanKind { kind_id, .. } | Op::CheckKind { kind_id, neg: false, .. } => {
                if tape.nodes_of_kind(*kind_id).is_empty() {
                    return;
                }
            }
            Op::CheckInKs { ks, .. }
            | Op::NearestFromAnc { ks, .. }
            | Op::ScanNearest { ks, .. }
            | Op::ScanInsideKs { ks, .. }
            | Op::ScanHasKs { ks, .. }
            | Op::NearChildFromAnc { ks, .. }
            | Op::InsideKsFromAnc { ks, .. } => {
                if tape.ks_is_absent(*ks) {
                    return;
                }
            }
            Op::ScanInKs { kind_ids, .. } => {
                if kind_ids.iter().all(|&kid| tape.nodes_of_kind(kid).is_empty()) {
                    return;
                }
            }
            Op::NodeStart { max_doc_lt, require_host, scope_not_rel, .. }
            | Op::ScanNodeStart { max_doc_lt, require_host, scope_not_rel, .. }
                if (*require_host && tape.is_guest)
                    || tape.doc_key >= *max_doc_lt
                    || scope_not_rel.is_some_and(|r| stores[r].contains_exact(&[tape.doc_key])) =>
            {
                return;
            }
            Op::NodeSpanCmp { neg: false, max_doc_lt, require_host, scope_not_rel, .. }
            | Op::CheckIsOrWithin { neg: false, max_doc_lt, require_host, scope_not_rel, .. }
            | Op::IsOrWithinAncestors { max_doc_lt, require_host, scope_not_rel, .. }
            | Op::IsOrWithinDescendants { max_doc_lt, require_host, scope_not_rel, .. }
                if (*require_host && tape.is_guest)
                    || tape.doc_key >= *max_doc_lt
                    || scope_not_rel.is_some_and(|r| stores[r].contains_exact(&[tape.doc_key])) =>
            {
                return;
            }
            _ => {}
        }
    }

    // Fast-path document-level anti-guard (e.g. `d = @doc(n), !p1_rr_scope_not(d)`): if the current document is
    // out of scope, skip `prepare_indexes` and the entire rule in O(1).
    if let [
        Op::EvalBind { dst, expr: Expr::DocOf },
        Op::AntiRel { rel_id, key_cols, key_srcs, const_checks, reg_checks, eq_checks },
        ..,
    ] = ops
        && key_cols.as_slice() == [0]
        && matches!(key_srcs.as_slice(), [RegOrConst::Reg(r)] if r == dst)
        && const_checks.is_empty()
        && reg_checks.is_empty()
        && eq_checks.is_empty()
        && stores[*rel_id].contains_exact(&[tape.doc_key])
    {
        return;
    }

    prepare_indexes(cone, ops, stores);
    // For hot rules scanning >= n/16 nodes and querying `Op::Nearest` / `Op::ScanNearest` (e.g. `wstart_tape`
    // scanning 6.86M `nameref` rows), build a flat `near[node]` table in one linear preorder pass (`par[l] < l`)
    // so every lookup is an O(1) array load instead of chasing 6-15 parent pointers.
    if tape.n >= 32 {
        let hot_scan = match ops.first() {
            Some(Op::ScanNearest { .. }) => true,
            Some(Op::ScanRel { rel_id, delta_only: false, .. }) => stores[*rel_id].len() >= (tape.n >> 4).max(16),
            Some(Op::ScanKind { kind_id, .. }) => tape.nodes_of_kind(*kind_id).len() >= (tape.n >> 4).max(16),
            _ => false,
        };
        if hot_scan {
            for op in ops {
                match op {
                    Op::Nearest { ks, neg: false, .. } | Op::ScanNearest { ks, .. } => {
                        tape.ensure_near_table(*ks);
                    }
                    _ => {}
                }
            }
        }
    }
    if ws.regs.len() < rule.n_regs {
        ws.regs.resize(rule.n_regs, 0);
    }

    let head_fast = rule.head_fast.as_deref();
    if !reads_head {
        // Non-recursive rule: swap out `stores[head_rel]` and insert DIRECTLY inside `eval_step`,
        // eliminating `ws.pending` buffer copies across >200 strata!
        let mut head_st = std::mem::replace(&mut stores[rule.head_rel], RelStore::new(0, StoreKind::Table, 0));
        eval_step(
            cone,
            ops,
            0,
            &rule.head_args,
            head_fast,
            tape,
            stores,
            delta_ranges,
            &mut ws.regs,
            &mut ws.syms,
            EmitOut::Direct(&mut head_st),
        );
        stores[rule.head_rel] = head_st;
    } else {
        ws.pending.clear();
        eval_step(
            cone,
            ops,
            0,
            &rule.head_args,
            head_fast,
            tape,
            stores,
            delta_ranges,
            &mut ws.regs,
            &mut ws.syms,
            EmitOut::Pending(&mut ws.pending),
        );
        let head_st = &mut stores[rule.head_rel];
        let w = head_st.width;
        if w == 0 {
            if !ws.pending.is_empty() {
                head_st.insert(&[]);
            }
        } else if w == 2 {
            for chunk in ws.pending.as_chunks::<2>().0 {
                head_st.insert_2(chunk[0], chunk[1]);
            }
        } else if w == 3 {
            for chunk in ws.pending.as_chunks::<3>().0 {
                head_st.insert_3(chunk[0], chunk[1], chunk[2]);
            }
        } else {
            for chunk in ws.pending.chunks_exact(w) {
                head_st.insert(chunk);
            }
        }
    }
}

enum EmitOut<'a> {
    Direct(&'a mut RelStore),
    Pending(&'a mut Vec<i64>),
}

impl<'a> EmitOut<'a> {
    #[inline(always)]
    fn reborrow(&mut self) -> EmitOut<'_> {
        match self {
            EmitOut::Direct(st) => EmitOut::Direct(st),
            EmitOut::Pending(p) => EmitOut::Pending(p),
        }
    }
}

#[inline]
fn read_rc(rc: RegOrConst, regs: &[i64]) -> i64 {
    match rc {
        RegOrConst::Reg(r) => regs[r as usize],
        RegOrConst::Const(c) => c,
    }
}

#[inline]
fn apply_col_bind(cb: ColBind, val: i64, regs: &mut [i64]) -> bool {
    match cb {
        ColBind::Wild => true,
        ColBind::Bind(r) => {
            regs[r as usize] = val;
            true
        }
        ColBind::Check(rc) | ColBind::Key(rc) => val == read_rc(rc, regs),
    }
}

#[inline]
fn apply_sym_bind(cb: ColBind, s: &str, regs: &mut [i64], syms: &mut SymInterner) -> bool {
    match cb {
        ColBind::Wild => true,
        ColBind::Bind(r) => {
            regs[r as usize] = i64::from(syms.intern(s));
            true
        }
        ColBind::Check(rc) | ColBind::Key(rc) => {
            let expected = read_rc(rc, regs) as u32;
            syms.get(expected) == s
        }
    }
}

#[inline]
fn make_small_key(srcs: &[RegOrConst], regs: &[i64]) -> SmallKey {
    match srcs {
        [a] => SmallKey::One(read_rc(*a, regs)),
        [a, b] => SmallKey::Two(read_rc(*a, regs), read_rc(*b, regs)),
        [a, b, c] => SmallKey::Three(read_rc(*a, regs), read_rc(*b, regs), read_rc(*c, regs)),
        _ => SmallKey::Many(srcs.iter().map(|&rc| read_rc(rc, regs)).collect()),
    }
}

#[inline]
fn eval_expr(cone: &CompiledCone, expr: &Expr, tape: &DocTape<'_>, regs: &[i64], syms: &mut SymInterner) -> Option<i64> {
    match expr {
        Expr::Reg(r) => Some(regs[*r as usize]),
        Expr::ConstInt(n) => Some(*n),
        Expr::ConstSym(id) => Some(i64::from(*id)),
        Expr::DocOf => Some(tape.doc_key),
        Expr::TextLen(inner) => {
            let n = eval_expr(cone, inner, tape, regs, syms)? as u32;
            ((n as usize) < tape.n).then(|| tape.text(n).chars().count() as i64)
        }
        Expr::NodeText(inner) => {
            let n = eval_expr(cone, inner, tape, regs, syms)? as u32;
            ((n as usize) < tape.n).then(|| i64::from(syms.intern(tape.text(n))))
        }
        Expr::NodeName(inner) => {
            let n = eval_expr(cone, inner, tape, regs, syms)? as u32;
            if (n as usize) >= tape.n {
                return None;
            }
            let s = tape.batch.node_read_local(tape.doc_idx, tape.local_id(n), tape.tape_id(n), "rr_node_name", None)?;
            Some(i64::from(syms.intern(&s)))
        }
        Expr::NodeStr(inner) => {
            let n = eval_expr(cone, inner, tape, regs, syms)? as u32;
            if (n as usize) >= tape.n {
                return None;
            }
            let s = tape.batch.node_read_local(tape.doc_idx, tape.local_id(n), tape.tape_id(n), "rr_node_str", None)?;
            Some(i64::from(syms.intern(&s)))
        }
        Expr::NodeValue(inner) => {
            let n = eval_expr(cone, inner, tape, regs, syms)? as u32;
            if (n as usize) >= tape.n {
                return None;
            }
            let s = tape.batch.node_read_local(tape.doc_idx, tape.local_id(n), tape.tape_id(n), "rr_node_value", None)?;
            Some(i64::from(syms.intern(&s)))
        }
        Expr::NodeOpAt(node_e, idx_e) => {
            let n = eval_expr(cone, node_e, tape, regs, syms)? as u32;
            let i = eval_expr(cone, idx_e, tape, regs, syms)?;
            if (n as usize) >= tape.n {
                return None;
            }
            let s = tape.batch.node_read_local(tape.doc_idx, tape.local_id(n), tape.tape_id(n), "rr_node_op_at", Some(i))?;
            Some(i64::from(syms.intern(&s)))
        }
        Expr::NodeOrder(inner) => {
            let n = eval_expr(cone, inner, tape, regs, syms)? as u32;
            ((n as usize) < tape.n).then(|| tape.node_order(n))
        }
        Expr::DotCat(a, b) => {
            let aid = eval_expr(cone, a, tape, regs, syms)? as u32;
            let bid = eval_expr(cone, b, tape, regs, syms)? as u32;
            Some(i64::from(syms.intern_dot_cat(aid, bid)))
        }
        Expr::Concat(parts) => {
            let mut ids = [0u32; 8];
            if parts.len() <= 8 {
                for (i, p) in parts.iter().enumerate() {
                    ids[i] = eval_expr(cone, p, tape, regs, syms)? as u32;
                }
                Some(i64::from(syms.intern_concat(&ids[..parts.len()])))
            } else {
                let mut v = Vec::with_capacity(parts.len());
                for p in parts {
                    v.push(eval_expr(cone, p, tape, regs, syms)? as u32);
                }
                Some(i64::from(syms.intern_concat(&v)))
            }
        }
        Expr::InSymSet(subj, set) => {
            let id = eval_expr(cone, subj, tape, regs, syms)? as u32;
            Some(i64::from(set.contains(&id)))
        }
        Expr::StrTest { op, subject, pattern, prefilter } => {
            let sid = eval_expr(cone, subject, tape, regs, syms)? as u32;
            if !prefilter.is_empty() {
                for pf in prefilter {
                    let Some(pf_id) = eval_expr(cone, pf, tape, regs, syms) else {
                        return Some(0);
                    };
                    let pf_s = syms.get(pf_id as u32);
                    if !pf_s.is_empty()
                        && !pf_s.bytes().any(|b| {
                            matches!(
                                b,
                                b'.' | b'?'
                                    | b'*'
                                    | b'+'
                                    | b'('
                                    | b')'
                                    | b'['
                                    | b']'
                                    | b'{'
                                    | b'}'
                                    | b'|'
                                    | b'^'
                                    | b'$'
                                    | b'\\'
                            )
                        })
                        && !syms.get(sid).contains(pf_s)
                    {
                        return Some(0);
                    }
                }
            }
            let pid = eval_expr(cone, pattern, tape, regs, syms)? as u32;
            let hit = if op == "equals" {
                sid == pid
            } else {
                eval_dynamic_str_test(cone, op, sid, pid, syms)
            };
            Some(i64::from(hit))
        }
        Expr::StrTestConst { matcher, subject } => {
            let sid = eval_expr(cone, subject, tape, regs, syms)? as u32;
            Some(i64::from(matcher.is_match(syms.get(sid))))
        }
        Expr::Call { name, args, ret } => {
            let mut text_ids = [0u32; 8];
            let mut n_texts = 0usize;
            let mut nums = [0i64; 8];
            let mut n_nums = 0usize;
            for (arg_e, is_text) in args {
                let v = eval_expr(cone, arg_e, tape, regs, syms)?;
                if *is_text {
                    text_ids[n_texts] = v as u32;
                    n_texts += 1;
                } else {
                    nums[n_nums] = v;
                    n_nums += 1;
                }
            }
            let mut text_refs = [""; 8];
            for i in 0..n_texts {
                text_refs[i] = syms.get(text_ids[i]);
            }
            let val = sfn::eval(name, &text_refs[..n_texts], &nums[..n_nums]);
            match (val, ret) {
                (SqlVal::Null, _) => None,
                (SqlVal::Integer(i), _) => Some(i),
                (SqlVal::Text(s), ColType::Sym) => Some(i64::from(syms.intern(&s))),
                (SqlVal::Text(s), _) => s.parse::<i64>().ok(),
                _ => None,
            }
        }
    }
}

/// Emit a head tuple directly into `Direct(&mut RelStore)` (zero-copy fast path for non-recursive rules)
/// or into `Pending(&mut Vec<i64>)` (for recursive rules).
#[inline]
#[allow(clippy::too_many_arguments)]
fn emit_head(
    cone: &CompiledCone,
    head_args: &[Expr],
    head_fast: Option<&[RegOrConst]>,
    tape: &DocTape<'_>,
    regs: &[i64],
    syms: &mut SymInterner,
    out: &mut EmitOut<'_>,
) {
    if head_args.is_empty() {
        match out {
            EmitOut::Direct(st) => { st.insert(&[]); }
            EmitOut::Pending(p) => p.push(1),
        }
        return;
    }
    if let Some(hf) = head_fast {
        match out {
            EmitOut::Direct(st) => match hf {
                [a] => { st.insert(&[read_rc(*a, regs)]); }
                [a, b] => { st.insert_2(read_rc(*a, regs), read_rc(*b, regs)); }
                [a, b, c] => { st.insert_3(read_rc(*a, regs), read_rc(*b, regs), read_rc(*c, regs)); }
                _ => {
                    let mut buf = [0i64; 16];
                    if hf.len() <= 16 {
                        for (i, &rc) in hf.iter().enumerate() {
                            buf[i] = read_rc(rc, regs);
                        }
                        st.insert(&buf[..hf.len()]);
                    } else {
                        let v: Vec<i64> = hf.iter().map(|&rc| read_rc(rc, regs)).collect();
                        st.insert(&v);
                    }
                }
            },
            EmitOut::Pending(p) => {
                for &rc in hf {
                    p.push(read_rc(rc, regs));
                }
            }
        }
        return;
    }
    match out {
        EmitOut::Direct(st) => {
            let mut buf = [0i64; 16];
            if head_args.len() <= 16 {
                for (i, ha) in head_args.iter().enumerate() {
                    let Some(v) = eval_expr(cone, ha, tape, regs, syms) else { return };
                    buf[i] = v;
                }
                match head_args.len() {
                    2 => { st.insert_2(buf[0], buf[1]); }
                    3 => { st.insert_3(buf[0], buf[1], buf[2]); }
                    n => { st.insert(&buf[..n]); }
                }
            } else {
                let mut v = Vec::with_capacity(head_args.len());
                for ha in head_args {
                    let Some(x) = eval_expr(cone, ha, tape, regs, syms) else { return };
                    v.push(x);
                }
                st.insert(&v);
            }
        }
        EmitOut::Pending(p) => {
            let start = p.len();
            for ha in head_args {
                let Some(v) = eval_expr(cone, ha, tape, regs, syms) else {
                    p.truncate(start);
                    return;
                };
                p.push(v);
            }
        }
    }
}

/// Hybrid iterative/recursive nested-loop VM evaluator: linear 1-to-1/filter ops advance `pc += 1; continue;`
/// in place with zero call overhead; branching scan/probe ops recurse for `pc + 1` and fall through to `return`.
#[allow(clippy::too_many_arguments)]
fn eval_step(
    cone: &CompiledCone,
    ops: &[Op],
    mut pc: usize,
    head_args: &[Expr],
    head_fast: Option<&[RegOrConst]>,
    tape: &DocTape<'_>,
    stores: &[RelStore],
    delta_ranges: &[(usize, usize)],
    regs: &mut [i64],
    syms: &mut SymInterner,
    mut out: EmitOut<'_>,
) {
    loop {
        if pc >= ops.len() {
            emit_head(cone, head_args, head_fast, tape, regs, syms, &mut out);
            return;
        }

        match &ops[pc] {
        Op::EvalBind { dst, expr } => {
            let Some(v) = eval_expr(cone, expr, tape, regs, syms) else { return };
            regs[*dst as usize] = v;
            pc += 1;
            continue;
        }
        Op::BindSymSet { dst, syms: sym_ids } => {
            for &sid in sym_ids {
                regs[*dst as usize] = i64::from(sid);
                eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
            }
        }
        Op::Cmp { l, op, r, ty } => {
            let Some(lv) = eval_expr(cone, l, tape, regs, syms) else { return };
            let Some(rv) = eval_expr(cone, r, tape, regs, syms) else { return };
            let ok = if *ty == ColType::Sym && !matches!(op, CmpOp::Eq | CmpOp::Ne) {
                let ls = syms.get(lv as u32);
                let rs = syms.get(rv as u32);
                match op {
                    CmpOp::Lt => ls < rs,
                    CmpOp::Le => ls <= rs,
                    CmpOp::Gt => ls > rs,
                    CmpOp::Ge => ls >= rs,
                    _ => unreachable!(),
                }
            } else {
                match op {
                    CmpOp::Eq => lv == rv,
                    CmpOp::Ne => lv != rv,
                    CmpOp::Lt => lv < rv,
                    CmpOp::Le => lv <= rv,
                    CmpOp::Gt => lv > rv,
                    CmpOp::Ge => lv >= rv,
                }
            };
            if ok {
                pc += 1;
                continue;
            }
        }
        Op::ScanKind { kind_id, node_reg } => {
            for &n in tape.nodes_of_kind(*kind_id) {
                regs[*node_reg as usize] = i64::from(n);
                eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
            }
        }
        Op::ScanInKs { kind_ids, node_reg } => {
            for &kid in kind_ids {
                for &n in tape.nodes_of_kind(kid) {
                    regs[*node_reg as usize] = i64::from(n);
                    eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                }
            }
        }
        Op::ScanKindVar { kind_reg, node_reg } => {
            let sid = regs[*kind_reg as usize] as usize;
            if sid < cone.const_sym_kind_id.len() && cone.const_sym_kind_id[sid] != NO_ID {
                let kid = cone.const_sym_kind_id[sid];
                for &n in tape.nodes_of_kind(kid) {
                    regs[*node_reg as usize] = i64::from(n);
                    eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                }
            } else {
                let target = syms.get(sid as u32).to_owned();
                if let Some(&kid) = cone.tape_schema.kind_index.get(&target) {
                    for &n in tape.nodes_of_kind(kid) {
                        regs[*node_reg as usize] = i64::from(n);
                        eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                    }
                } else {
                    for l in 0..tape.n {
                        if tape.kind_name[l] == target {
                            regs[*node_reg as usize] = l as i64;
                            eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                        }
                    }
                }
            }
        }
        Op::ScanField { field_id, field_bind, parent_bind, child_bind } => {
            for c in 0..tape.n {
                let p = tape.par[c];
                if p == NONE {
                    continue;
                }
                if let Some(fid) = *field_id {
                    if tape.field_id[c] != fid {
                        continue;
                    }
                } else {
                    let fname = tape.field_name[c];
                    if fname.is_empty() || !apply_sym_bind(*field_bind, fname, regs, syms) {
                        continue;
                    }
                }
                if apply_col_bind(*parent_bind, i64::from(p), regs)
                    && apply_col_bind(*child_bind, c as i64, regs)
                {
                    eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                }
            }
        }
        Op::ScanChild { parent_bind, child_bind, idx_bind } => {
            for c in 0..tape.n {
                if !tape.counts_in_place[c] || tape.par[c] == NONE {
                    continue;
                }
                if apply_col_bind(*idx_bind, i64::from(tape.idx[c]), regs)
                    && apply_col_bind(*parent_bind, i64::from(tape.par[c]), regs)
                    && apply_col_bind(*child_bind, c as i64, regs)
                {
                    eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                }
            }
        }
        Op::ScanTape { node_bind, parent_bind } => {
            for n in 0..tape.n {
                let pv = if tape.par[n] == NONE { -1 } else { i64::from(tape.par[n]) };
                if apply_col_bind(*parent_bind, pv, regs)
                    && apply_col_bind(*node_bind, n as i64, regs)
                {
                    eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                }
            }
        }
        Op::ScanText { node_reg, sym_src } => {
            let target = syms.get(read_rc(*sym_src, regs) as u32).to_owned();
            let tlen = target.len() as u32;
            for l in 0..tape.n {
                if tape.stop[l] - tape.start[l] == tlen && tape.text(l as u32) == target {
                    regs[*node_reg as usize] = l as i64;
                    eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                }
            }
        }
        Op::NearestFromAnc { anc_reg, ks, node_reg } => {
            if tape.ks_is_absent(*ks) {
                return;
            }
            let a = regs[*anc_reg as usize] as u32;
            let ai = a as usize;
            if ai < tape.n && tape.in_ks(a, *ks) {
                let a_end = tape.sub_end[ai] as usize;
                // Fast path (e.g. `qualname`: `delta_qualname(s, p) -> NearestFromAnc(s -> f, scope) -> ProbeRel(def_name, f)`):
                // when immediately followed by a single-column col-0 probe on `node_reg` into a small per-doc
                // node-indexed/node-bits relation (`|rel| * 4 < subtree_size`), iterate ONLY the distinct candidate
                // nodes in that relation and verify `ai < cur < a_end && near_of(ks, cur) == a`, instead of walking
                // thousands of non-matching AST nodes inside `s`'s body!
                if let Some(Op::ProbeRel { rel_id, delta_only: false, key_cols, key_srcs, .. }) = ops.get(pc + 1)
                    && key_cols.as_slice() == [0]
                    && matches!(key_srcs.as_slice(), [RegOrConst::Reg(r)] if *r == *node_reg)
                {
                    let st = &stores[*rel_id];
                    if st.shared_global.is_none() {
                        if st.is_empty() {
                            return;
                        }
                        let sub_span = a_end.saturating_sub(ai);
                        // Checking `cur > ai && cur < a_end` over dense `u32` node lists costs ~1 ns/entry vs
                        // ~20 ns/node for calling `eval_step` + `ProbeRel` across every AST node in `ai+1..a_end`.
                        if st.len() < sub_span.saturating_mul(2) {
                            match st.kind {
                                StoreKind::NodeBits => {
                                    for &cand in &st.node_list {
                                        let cur = cand as usize;
                                        if cur > ai && cur < a_end && tape.near_of(*ks, cur) == a {
                                            regs[*node_reg as usize] = cur as i64;
                                            eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                                        }
                                    }
                                    return;
                                }
                                StoreKind::NodeIndexed => {
                                    if st.head_indexed {
                                        for &cand in &st.touched_nodes {
                                            let cur = cand as usize;
                                            if cur > ai && cur < a_end && tape.near_of(*ks, cur) == a {
                                                regs[*node_reg as usize] = cur as i64;
                                                eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                                            }
                                        }
                                        return;
                                    } else {
                                        let w = st.width;
                                        let nrows = st.rows.len() / w;
                                        for r in 0..nrows {
                                            let cand = st.rows[r * w];
                                            if (0..r).any(|p| st.rows[p * w] == cand) {
                                                continue;
                                            }
                                            let cur = cand as usize;
                                            if cur > ai && cur < a_end && tape.near_of(*ks, cur) == a {
                                                regs[*node_reg as usize] = cur as i64;
                                                eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                                            }
                                        }
                                        return;
                                    }
                                }
                                StoreKind::Table => {}
                            }
                        }
                    }
                }
                let mut cur = ai + 1;
                while cur < a_end {
                    regs[*node_reg as usize] = cur as i64;
                    eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                    if tape.in_ks(cur as u32, *ks) {
                        cur = tape.sub_end[cur] as usize;
                    } else {
                        cur += 1;
                    }
                }
            }
        }
        Op::ScanNearest { ks, node_reg, anc_bind } => {
            if tape.ks_is_absent(*ks) {
                return;
            }
            for l in 0..tape.n {
                let a = tape.near_of(*ks, l);
                if a != NONE {
                    regs[*node_reg as usize] = l as i64;
                    if apply_col_bind(*anc_bind, i64::from(a), regs) {
                        eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                    }
                }
            }
        }
        Op::ScanInsideKs { ks, node_reg, anc_bind } => {
            if tape.ks_is_absent(*ks) {
                return;
            }
            if matches!(anc_bind, ColBind::Wild) {
                for l in 0..tape.n {
                    if tape.near_of(*ks, l) != NONE {
                        regs[*node_reg as usize] = l as i64;
                        eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                    }
                }
            } else {
                for l in 0..tape.n {
                    let mut cur = tape.par[l];
                    while cur != NONE {
                        if tape.in_ks(cur, *ks) {
                            regs[*node_reg as usize] = l as i64;
                            if apply_col_bind(*anc_bind, i64::from(cur), regs) {
                                eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                            }
                        }
                        cur = tape.par[cur as usize];
                    }
                }
            }
        }
        Op::ScanHasKs { ks, node_bind, anc_bind } => {
            if tape.ks_is_absent(*ks) {
                return;
            }
            for l in 0..tape.n {
                if !tape.in_ks(l as u32, *ks) {
                    continue;
                }
                if !apply_col_bind(*node_bind, l as i64, regs) {
                    continue;
                }
                let mut cur = tape.par[l];
                while cur != NONE {
                    if apply_col_bind(*anc_bind, i64::from(cur), regs) {
                        eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                    }
                    cur = tape.par[cur as usize];
                }
            }
        }
        Op::NearChildFromAnc { anc_reg, ks, node_reg, child_bind, field_id, field_bind } => {
            if tape.ks_is_absent(*ks) {
                return;
            }
            let a = regs[*anc_reg as usize] as u32;
            let ai = a as usize;
            if ai < tape.n && tape.in_ks(a, *ks) {
                // Filter direct children `c` of `a` by `field_id` / `field_bind` / `child_bind` ONCE, then scan ONLY
                // matching child subtrees `(ci + 1)..sub_end[ci]`, skipping nested `ks` subtrees in O(1)!
                for &c in tape.children(a) {
                    let ci = c as usize;
                    if tape.in_ks(c, *ks) {
                        continue;
                    }
                    let f_ok = if let Some(fid) = *field_id {
                        tape.field_id[ci] == fid
                    } else if matches!(field_bind, ColBind::Wild) {
                        true
                    } else {
                        apply_sym_bind(*field_bind, tape.field_name[ci], regs, syms)
                    };
                    if !f_ok || !apply_col_bind(*child_bind, i64::from(c), regs) {
                        continue;
                    }
                    let c_end = tape.sub_end[ci] as usize;
                    let mut cur = ci + 1;
                    while cur < c_end {
                        regs[*node_reg as usize] = cur as i64;
                        eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                        if tape.in_ks(cur as u32, *ks) {
                            cur = tape.sub_end[cur] as usize;
                        } else {
                            cur += 1;
                        }
                    }
                }
            }
        }
        Op::InsideKsFromAnc { anc_reg, ks, node_reg } => {
            let a = regs[*anc_reg as usize] as u32;
            let ai = a as usize;
            if ai < tape.n && tape.in_ks(a, *ks) {
                let a_end = tape.sub_end[ai] as usize;
                for cur in (ai + 1)..a_end {
                    regs[*node_reg as usize] = cur as i64;
                    eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                }
            }
        }
        Op::ScanAllNodes { doc_bind, node_reg, kind_bind, start_bind, stop_bind } => {
            if !apply_col_bind(*doc_bind, tape.doc_key, regs) {
                return;
            }
            for l in 0..tape.n {
                if let Some(nr) = *node_reg {
                    regs[nr as usize] = l as i64;
                }
                if !matches!(kind_bind, ColBind::Wild) && !apply_sym_bind(*kind_bind, tape.kind_name[l], regs, syms) {
                    continue;
                }
                if !apply_col_bind(*start_bind, i64::from(tape.start[l]), regs) {
                    continue;
                }
                if !apply_col_bind(*stop_bind, i64::from(tape.stop[l]), regs) {
                    continue;
                }
                eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
            }
        }
        Op::CheckKind { node_reg, kind_id, neg } => {
            let n = regs[*node_reg as usize] as usize;
            let hit = n < tape.n && tape.kind_id[n] == *kind_id;
            if hit != *neg {
                pc += 1;
                continue;
            }
        }
        Op::CheckInKs { node_reg, ks } => {
            let n = regs[*node_reg as usize] as u32;
            if tape.in_ks(n, *ks) {
                pc += 1;
                continue;
            }
        }
        Op::ReadKindSym { node_reg, sym_bind } => {
            let n = regs[*node_reg as usize] as usize;
            if n < tape.n && apply_sym_bind(*sym_bind, tape.kind_name[n], regs, syms) {
                pc += 1;
                continue;
            }
        }
        Op::ReadNode { node_reg, doc_bind, kind_bind, start_bind, stop_bind } => {
            let n = regs[*node_reg as usize] as usize;
            if n < tape.n
                && apply_col_bind(*doc_bind, tape.doc_key, regs)
                && (matches!(kind_bind, ColBind::Wild) || apply_sym_bind(*kind_bind, tape.kind_name[n], regs, syms))
                && apply_col_bind(*start_bind, i64::from(tape.start[n]), regs)
                && apply_col_bind(*stop_bind, i64::from(tape.stop[n]), regs)
            {
                pc += 1;
                continue;
            }
        }
        Op::NodeOrder { node_reg, ord_bind } => {
            let n = regs[*node_reg as usize] as u32;
            if (n as usize) < tape.n && apply_col_bind(*ord_bind, tape.node_order(n), regs) {
                pc += 1;
                continue;
            }
        }
        Op::NodeStart { node_reg, start_bind, is_end, max_doc_lt, require_host, scope_not_rel } => {
            let n = regs[*node_reg as usize] as usize;
            if (!*require_host || !tape.is_guest)
                && tape.doc_key < *max_doc_lt
                && scope_not_rel.is_none_or(|r| !stores[r].contains_exact(&[tape.doc_key]))
                && n < tape.n
                && apply_col_bind(*start_bind, i64::from(if *is_end { tape.stop[n] } else { tape.start[n] }), regs)
            {
                pc += 1;
                continue;
            }
        }
        Op::ScanNodeStart { node_bind, start_bind, is_end, max_doc_lt, require_host, scope_not_rel } => {
            if (*require_host && tape.is_guest)
                || tape.doc_key >= *max_doc_lt
                || scope_not_rel.is_some_and(|r| stores[r].contains_exact(&[tape.doc_key]))
            {
                return;
            }
            for l in 0..tape.n {
                let pos = i64::from(if *is_end { tape.stop[l] } else { tape.start[l] });
                if apply_col_bind(*node_bind, l as i64, regs) && apply_col_bind(*start_bind, pos, regs) {
                    eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                }
            }
        }
        Op::NodeSpanCmp { a_reg, a_end, op, b_reg, b_end, neg, max_doc_lt, require_host, scope_not_rel } => {
            let a = regs[*a_reg as usize] as usize;
            let b = regs[*b_reg as usize] as usize;
            let guard_ok = (!*require_host || !tape.is_guest)
                && tape.doc_key < *max_doc_lt
                && scope_not_rel.is_none_or(|r| !stores[r].contains_exact(&[tape.doc_key]));
            let holds = guard_ok
                && a < tape.n
                && b < tape.n
                && {
                    let va = if *a_end { tape.stop[a] } else { tape.start[a] };
                    let vb = if *b_end { tape.stop[b] } else { tape.start[b] };
                    match op {
                        CmpOp::Lt => va < vb,
                        CmpOp::Le => va <= vb,
                        CmpOp::Gt => va > vb,
                        CmpOp::Ge => va >= vb,
                        CmpOp::Eq => va == vb,
                        CmpOp::Ne => va != vb,
                    }
                };
            if holds != *neg {
                pc += 1;
                continue;
            }
        }
        Op::DocOfNode { doc_bind } => {
            if apply_col_bind(*doc_bind, tape.file_key, regs) {
                pc += 1;
                continue;
            }
        }
        Op::CheckNotGuest => {
            if !tape.is_guest {
                pc += 1;
                continue;
            }
        }
        Op::TextOfNode { node_reg, sym_bind } => {
            let n = regs[*node_reg as usize] as u32;
            if (n as usize) < tape.n && apply_sym_bind(*sym_bind, tape.text(n), regs, syms) {
                pc += 1;
                continue;
            }
        }
        Op::AntiText { node_reg, sym_src } => {
            let n = regs[*node_reg as usize] as u32;
            let hit = (n as usize) < tape.n
                && match sym_src {
                    None => true,
                    Some(src) => tape.text(n) == syms.get(read_rc(*src, regs) as u32),
                };
            if !hit {
                pc += 1;
                continue;
            }
        }
        Op::NameOfNode { node_reg, sym_bind } => {
            let n = regs[*node_reg as usize] as u32;
            if (n as usize) < tape.n
                && let Some(s) = tape.batch.node_read_local(tape.doc_idx, tape.local_id(n), tape.tape_id(n), "rr_node_name", None)
                && apply_sym_bind(*sym_bind, &s, regs, syms)
            {
                pc += 1;
                continue;
            }
        }
        Op::AntiNodeName { node_reg, sym_src } => {
            let n = regs[*node_reg as usize] as u32;
            let hit = (n as usize) < tape.n
                && match tape.batch.node_read_local(tape.doc_idx, tape.local_id(n), tape.tape_id(n), "rr_node_name", None) {
                    None => false,
                    Some(s) => match sym_src {
                        None => true,
                        Some(src) => s.as_str() == syms.get(read_rc(*src, regs) as u32),
                    },
                };
            if !hit {
                pc += 1;
                continue;
            }
        }
        Op::OpAtOfNode { node_reg, idx_src, sym_bind } => {
            let n = regs[*node_reg as usize] as u32;
            let idx = read_rc(*idx_src, regs);
            if (n as usize) < tape.n
                && let Some(s) = tape.batch.node_read_local(tape.doc_idx, tape.local_id(n), tape.tape_id(n), "rr_node_op_at", Some(idx))
                && !s.is_empty()
                && apply_sym_bind(*sym_bind, &s, regs, syms)
            {
                pc += 1;
                continue;
            }
        }
        Op::AntiOpAt { node_reg, idx_src, sym_src } => {
            let n = regs[*node_reg as usize] as u32;
            let idx = read_rc(*idx_src, regs);
            let hit = (n as usize) < tape.n
                && match tape.batch.node_read_local(tape.doc_idx, tape.local_id(n), tape.tape_id(n), "rr_node_op_at", Some(idx)) {
                    None => false,
                    Some(s) if s.is_empty() => false,
                    Some(s) => match sym_src {
                        None => true,
                        Some(src) => s.as_str() == syms.get(read_rc(*src, regs) as u32),
                    },
                };
            if !hit {
                pc += 1;
                continue;
            }
        }
        Op::StrOfNode { node_reg, sym_bind } => {
            let n = regs[*node_reg as usize] as u32;
            if (n as usize) < tape.n
                && let Some(s) = tape.batch.node_read_local(tape.doc_idx, tape.local_id(n), tape.tape_id(n), "rr_node_str", None)
                && apply_sym_bind(*sym_bind, &s, regs, syms)
            {
                pc += 1;
                continue;
            }
        }
        Op::AntiStrOfNode { node_reg, sym_src } => {
            let n = regs[*node_reg as usize] as u32;
            let hit = (n as usize) < tape.n
                && match tape.batch.node_read_local(tape.doc_idx, tape.local_id(n), tape.tape_id(n), "rr_node_str", None) {
                    None => false,
                    Some(s) => match sym_src {
                        None => true,
                        Some(src) => s.as_str() == syms.get(read_rc(*src, regs) as u32),
                    },
                };
            if !hit {
                pc += 1;
                continue;
            }
        }
        Op::ValueOfNode { node_reg, sym_bind } => {
            let n = regs[*node_reg as usize] as u32;
            if (n as usize) < tape.n
                && let Some(s) = tape.batch.node_read_local(tape.doc_idx, tape.local_id(n), tape.tape_id(n), "rr_node_value", None)
                && apply_sym_bind(*sym_bind, &s, regs, syms)
            {
                pc += 1;
                continue;
            }
        }
        Op::AntiValueOfNode { node_reg, sym_src } => {
            let n = regs[*node_reg as usize] as u32;
            let hit = (n as usize) < tape.n
                && match tape.batch.node_read_local(tape.doc_idx, tape.local_id(n), tape.tape_id(n), "rr_node_value", None) {
                    None => false,
                    Some(s) => match sym_src {
                        None => true,
                        Some(src) => s.as_str() == syms.get(read_rc(*src, regs) as u32),
                    },
                };
            if !hit {
                pc += 1;
                continue;
            }
        }
        Op::FieldFromParent { parent_reg, field_id, field_bind, child_bind } => {
            let p = regs[*parent_reg as usize] as u32;
            if (p as usize) >= tape.n {
                return;
            }
            for &c in tape.children(p) {
                let ci = c as usize;
                if let Some(fid) = *field_id {
                    if tape.field_id[ci] != fid {
                        continue;
                    }
                } else {
                    let fname = tape.field_name[ci];
                    if fname.is_empty() || !apply_sym_bind(*field_bind, fname, regs, syms) {
                        continue;
                    }
                }
                if apply_col_bind(*child_bind, i64::from(c), regs) {
                    eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                }
            }
        }
        Op::FieldFromChild { child_reg, field_id, field_bind, parent_bind } => {
            let c = regs[*child_reg as usize] as usize;
            if c >= tape.n {
                return;
            }
            let p = tape.par[c];
            if p == NONE {
                return;
            }
            if let Some(fid) = *field_id {
                if tape.field_id[c] != fid {
                    return;
                }
            } else {
                let fname = tape.field_name[c];
                if fname.is_empty() || !apply_sym_bind(*field_bind, fname, regs, syms) {
                    return;
                }
            }
            if apply_col_bind(*parent_bind, i64::from(p), regs) {
                pc += 1;
                continue;
            }
        }
        Op::AntiField { parent_reg, child_reg, field_id, field_check } => {
            let exists = if let Some(cr) = *child_reg {
                let c = regs[cr as usize] as usize;
                if c >= tape.n || tape.par[c] == NONE {
                    false
                } else {
                    let p_ok = parent_reg.is_none_or(|pr| i64::from(tape.par[c]) == regs[pr as usize]);
                    let f_ok = if let Some(fid) = *field_id {
                        tape.field_id[c] == fid
                    } else if let Some(fc) = *field_check {
                        let fname = tape.field_name[c];
                        !fname.is_empty() && syms.get(read_rc(fc, regs) as u32) == fname
                    } else {
                        tape.field_id[c] != NO_ID || (!tape.field_name.is_empty() && !tape.field_name[c].is_empty())
                    };
                    p_ok && f_ok
                }
            } else if let Some(pr) = *parent_reg {
                let p = regs[pr as usize] as u32;
                (p as usize) < tape.n
                    && tape.children(p).iter().any(|&c| {
                        let ci = c as usize;
                        if let Some(fid) = *field_id {
                            tape.field_id[ci] == fid
                        } else if let Some(fc) = *field_check {
                            let fname = tape.field_name[ci];
                            !fname.is_empty() && syms.get(read_rc(fc, regs) as u32) == fname
                        } else {
                            tape.field_id[ci] != NO_ID || (!tape.field_name.is_empty() && !tape.field_name[ci].is_empty())
                        }
                    })
            } else {
                false
            };
            if !exists {
                pc += 1;
                continue;
            }
        }
        Op::ChildFromParent { parent_reg, child_bind, idx_bind } => {
            let p = regs[*parent_reg as usize] as u32;
            if (p as usize) >= tape.n {
                return;
            }
            for &c in tape.children(p) {
                let ci = c as usize;
                if !tape.counts_in_place[ci] {
                    continue;
                }
                if apply_col_bind(*idx_bind, i64::from(tape.idx[ci]), regs)
                    && apply_col_bind(*child_bind, i64::from(c), regs)
                {
                    eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                }
            }
        }
        Op::ChildFromChild { child_reg, parent_bind, idx_bind } => {
            let c = regs[*child_reg as usize] as usize;
            if c < tape.n && tape.counts_in_place[c] && tape.par[c] != NONE
                && apply_col_bind(*parent_bind, i64::from(tape.par[c]), regs)
                && apply_col_bind(*idx_bind, i64::from(tape.idx[c]), regs)
            {
                pc += 1;
                continue;
            }
        }
        Op::AntiChild { parent_reg, child_reg, idx_check } => {
            let exists = if let Some(cr) = *child_reg {
                let c = regs[cr as usize] as usize;
                c < tape.n
                    && tape.counts_in_place[c]
                    && tape.par[c] != NONE
                    && parent_reg.is_none_or(|pr| i64::from(tape.par[c]) == regs[pr as usize])
                    && idx_check.is_none_or(|ic| i64::from(tape.idx[c]) == read_rc(ic, regs))
            } else if let Some(pr) = *parent_reg {
                let p = regs[pr as usize] as u32;
                (p as usize) < tape.n
                    && tape.children(p).iter().any(|&c| {
                        let ci = c as usize;
                        tape.counts_in_place[ci]
                            && idx_check.is_none_or(|ic| i64::from(tape.idx[ci]) == read_rc(ic, regs))
                    })
            } else {
                false
            };
            if !exists {
                pc += 1;
                continue;
            }
        }
        Op::TapeFromNode { node_reg, parent_bind } => {
            let n = regs[*node_reg as usize] as usize;
            if n < tape.n {
                let pv = if tape.par[n] == NONE { -1 } else { i64::from(tape.par[n]) };
                if apply_col_bind(*parent_bind, pv, regs) {
                    pc += 1;
                    continue;
                }
            }
        }
        Op::TapeFromParent { parent_reg, node_bind } => {
            let pv = regs[*parent_reg as usize];
            if pv == -1 {
                for n in 0..tape.n {
                    if tape.par[n] == NONE && apply_col_bind(*node_bind, n as i64, regs) {
                        eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                    }
                }
            } else if pv >= 0 && (pv as usize) < tape.n {
                for &c in tape.children(pv as u32) {
                    if apply_col_bind(*node_bind, i64::from(c), regs) {
                        eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                    }
                }
            }
        }
        Op::Nearest { node_reg, ks, anc_bind, neg } => {
            let n = regs[*node_reg as usize] as usize;
            let a = tape.near_of(*ks, n);
            if *neg {
                let hit = a != NONE && match *anc_bind {
                    ColBind::Wild => true,
                    ColBind::Check(rc) | ColBind::Key(rc) => i64::from(a) == read_rc(rc, regs),
                    ColBind::Bind(_) => true,
                };
                if !hit {
                    pc += 1;
                    continue;
                }
            } else if a != NONE && apply_col_bind(*anc_bind, i64::from(a), regs) {
                pc += 1;
                continue;
            }
        }
        Op::NearChild { node_reg, ks, anc_bind, child_bind, field_id, field_bind, neg } => {
            let n = regs[*node_reg as usize] as usize;
            let (a, c) = tape.near_and_child_of(*ks, n);
            // `rr_near_child` requires `n` strictly below `c` (so `c != n as u32`); `c` need not have a field unless constrained.
            let has_row = a != NONE && c != NONE && (c as usize) != n && match *field_id {
                Some(fid) => tape.field_id[c as usize] == fid,
                None => true,
            };
            if *neg {
                let hit = has_row
                    && match *anc_bind {
                        ColBind::Wild => true,
                        ColBind::Check(rc) | ColBind::Key(rc) => i64::from(a) == read_rc(rc, regs),
                        ColBind::Bind(_) => true,
                    }
                    && match *child_bind {
                        ColBind::Wild => true,
                        ColBind::Check(rc) | ColBind::Key(rc) => i64::from(c) == read_rc(rc, regs),
                        ColBind::Bind(_) => true,
                    }
                    && (field_id.is_some()
                        || matches!(field_bind, ColBind::Wild)
                        || match *field_bind {
                            ColBind::Check(rc) | ColBind::Key(rc) => {
                                syms.get(read_rc(rc, regs) as u32) == tape.field_name[c as usize]
                            }
                            _ => true,
                        });
                if !hit {
                    pc += 1;
                    continue;
                }
            } else if has_row
                && apply_col_bind(*anc_bind, i64::from(a), regs)
                && apply_col_bind(*child_bind, i64::from(c), regs)
                && (field_id.is_some()
                    || matches!(field_bind, ColBind::Wild)
                    || apply_sym_bind(*field_bind, tape.field_name[c as usize], regs, syms))
            {
                pc += 1;
                continue;
            }
        }
        Op::InsideKs { node_reg, ks, anc_bind, neg } => {
            let n = regs[*node_reg as usize] as usize;
            if n >= tape.n || tape.ks_is_absent(*ks) {
                if *neg {
                    pc += 1;
                    continue;
                }
                return;
            }
            if *neg {
                let mut cur = tape.par[n];
                let mut hit = false;
                while cur != NONE {
                    if tape.in_ks(cur, *ks) {
                        let ok = match *anc_bind {
                            ColBind::Wild => true,
                            ColBind::Check(rc) | ColBind::Key(rc) => i64::from(cur) == read_rc(rc, regs),
                            ColBind::Bind(_) => true,
                        };
                        if ok {
                            hit = true;
                            break;
                        }
                    }
                    cur = tape.par[cur as usize];
                }
                if !hit {
                    pc += 1;
                    continue;
                }
            } else {
                let mut cur = tape.par[n];
                while cur != NONE {
                    if tape.in_ks(cur, *ks) && apply_col_bind(*anc_bind, i64::from(cur), regs) {
                        eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                    }
                    cur = tape.par[cur as usize];
                }
            }
        }
        Op::HasKs { node_reg, anc_reg, ks, other_bind, neg } => {
            if *neg {
                let hit = match (*node_reg, *anc_reg) {
                    (Some(nr), Some(ar)) => {
                        let n = regs[nr as usize] as u32;
                        let a = regs[ar as usize] as u32;
                        tape.in_ks(n, *ks) && tape.within(n, a)
                    }
                    (Some(nr), None) => {
                        let n = regs[nr as usize] as u32;
                        (n as usize) < tape.n && tape.in_ks(n, *ks) && tape.par[n as usize] != NONE
                    }
                    (None, Some(ar)) => {
                        let a = regs[ar as usize] as usize;
                        if a >= tape.n || tape.ks_is_absent(*ks) {
                            false
                        } else {
                            let a_end = tape.sub_end[a] as usize;
                            let mut found = false;
                            for cur in (a + 1)..a_end {
                                if tape.in_ks(cur as u32, *ks) {
                                    found = true;
                                    break;
                                }
                            }
                            found
                        }
                    }
                    (None, None) => false,
                };
                if !hit {
                    pc += 1;
                    continue;
                }
            } else if let Some(nr) = *node_reg {
                let n = regs[nr as usize] as u32;
                if (n as usize) < tape.n && tape.in_ks(n, *ks) {
                    let mut cur = tape.par[n as usize];
                    while cur != NONE {
                        if apply_col_bind(*other_bind, i64::from(cur), regs) {
                            eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                        }
                        cur = tape.par[cur as usize];
                    }
                }
            } else if let Some(ar) = *anc_reg {
                let a = regs[ar as usize] as usize;
                if a < tape.n && !tape.ks_is_absent(*ks) {
                    let a_end = tape.sub_end[a] as usize;
                    for cur in (a + 1)..a_end {
                        if tape.in_ks(cur as u32, *ks) && apply_col_bind(*other_bind, cur as i64, regs) {
                            eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                        }
                    }
                }
            }
        }
        Op::CheckWithin { node_reg, anc_reg, neg } => {
            let n = regs[*node_reg as usize] as u32;
            let a = regs[*anc_reg as usize] as u32;
            if tape.within(n, a) != *neg {
                pc += 1;
                continue;
            }
        }
        Op::WithinAncestors { node_reg, anc_reg } => {
            let n = regs[*node_reg as usize] as usize;
            if n < tape.n {
                let mut cur = tape.par[n];
                while cur != NONE {
                    regs[*anc_reg as usize] = i64::from(cur);
                    eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                    cur = tape.par[cur as usize];
                }
            }
        }
        Op::WithinDescendants { anc_reg, node_reg } => {
            let a = regs[*anc_reg as usize] as usize;
            if a < tape.n {
                let a_end = tape.sub_end[a] as usize;
                for cur in (a + 1)..a_end {
                    regs[*node_reg as usize] = cur as i64;
                    eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                }
            }
        }
        Op::CheckIsOrWithin { node_reg, anc_reg, neg, max_doc_lt, require_host, scope_not_rel } => {
            let n = regs[*node_reg as usize] as u32;
            let a = regs[*anc_reg as usize] as u32;
            let doc_ok = (!*require_host || !tape.is_guest)
                && tape.doc_key < *max_doc_lt
                && scope_not_rel.is_none_or(|r| !stores[r].contains_exact(&[tape.doc_key]));
            let hit = doc_ok && (n as usize) < tape.n && (a as usize) < tape.n && (n == a || tape.within(n, a));
            if hit != *neg {
                pc += 1;
                continue;
            }
        }
        Op::IsOrWithinAncestors { node_reg, anc_reg, max_doc_lt, require_host, scope_not_rel } => {
            let doc_ok = (!*require_host || !tape.is_guest)
                && tape.doc_key < *max_doc_lt
                && scope_not_rel.is_none_or(|r| !stores[r].contains_exact(&[tape.doc_key]));
            let n = regs[*node_reg as usize] as usize;
            if doc_ok && n < tape.n {
                let mut cur = n as u32;
                while cur != NONE {
                    regs[*anc_reg as usize] = i64::from(cur);
                    eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                    cur = tape.par[cur as usize];
                }
            }
        }
        Op::IsOrWithinDescendants { anc_reg, node_reg, max_doc_lt, require_host, scope_not_rel } => {
            let doc_ok = (!*require_host || !tape.is_guest)
                && tape.doc_key < *max_doc_lt
                && scope_not_rel.is_none_or(|r| !stores[r].contains_exact(&[tape.doc_key]));
            let a = regs[*anc_reg as usize] as usize;
            if doc_ok && a < tape.n {
                let a_end = tape.sub_end[a] as usize;
                for cur in a..a_end {
                    regs[*node_reg as usize] = cur as i64;
                    eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                }
            }
        }
        Op::CheckPrecedes { a_reg, b_reg, neg } => {
            let a = regs[*a_reg as usize] as usize;
            let b = regs[*b_reg as usize] as usize;
            let hit = a < tape.n
                && b < tape.n
                && tape.par[a] != NONE
                && tape.par[a] == tape.par[b]
                && tape.counts_in_place[a]
                && tape.counts_in_place[b]
                && tape.idx[a] < tape.idx[b];
            if hit != *neg {
                pc += 1;
                continue;
            }
        }
        Op::SplitDot { q_bind, m_bind, x_bind, neg } => {
            match (*q_bind, *m_bind, *x_bind) {
                (ColBind::Check(qrc) | ColBind::Key(qrc), _, _) => {
                    let qid = read_rc(qrc, regs) as u32;
                    let q_str = syms.get(qid);
                    let dot = q_str.rfind('.');
                    if *neg {
                        let hit = dot.is_some_and(|pos| {
                            let m = &q_str[..pos];
                            let x = &q_str[pos + 1..];
                            (matches!(m_bind, ColBind::Wild)
                                || matches!(*m_bind, ColBind::Check(rc) | ColBind::Key(rc) if syms.get(read_rc(rc, regs) as u32) == m))
                                && (matches!(x_bind, ColBind::Wild)
                                    || matches!(*x_bind, ColBind::Check(rc) | ColBind::Key(rc) if syms.get(read_rc(rc, regs) as u32) == x))
                        });
                        if !hit {
                            pc += 1;
                            continue;
                        }
                    } else if let Some(pos) = dot {
                        let qlen = q_str.len();
                        let m_ok = match *m_bind {
                            ColBind::Wild => true,
                            ColBind::Bind(r) => {
                                regs[r as usize] = i64::from(syms.intern_slice_of(qid, 0, pos));
                                true
                            }
                            ColBind::Check(rc) | ColBind::Key(rc) => syms.get(read_rc(rc, regs) as u32) == &syms.get(qid)[..pos],
                        };
                        if m_ok {
                            let x_ok = match *x_bind {
                                ColBind::Wild => true,
                                ColBind::Bind(r) => {
                                    regs[r as usize] = i64::from(syms.intern_slice_of(qid, pos + 1, qlen));
                                    true
                                }
                                ColBind::Check(rc) | ColBind::Key(rc) => syms.get(read_rc(rc, regs) as u32) == &syms.get(qid)[pos + 1..],
                            };
                            if x_ok {
                                pc += 1;
                                continue;
                            }
                        }
                    }
                }
                (_, ColBind::Check(mrc) | ColBind::Key(mrc), ColBind::Check(xrc) | ColBind::Key(xrc)) => {
                    let mid = read_rc(mrc, regs) as u32;
                    let xid = read_rc(xrc, regs) as u32;
                    let valid = !syms.get(xid).contains('.');
                    if *neg {
                        let hit = valid
                            && (matches!(q_bind, ColBind::Wild)
                                || matches!(*q_bind, ColBind::Check(rc) | ColBind::Key(rc) if syms.eq_dot_cat(read_rc(rc, regs) as u32, mid, xid)));
                        if !hit {
                            pc += 1;
                            continue;
                        }
                    } else if valid {
                        let q_ok = match *q_bind {
                            ColBind::Wild => true,
                            ColBind::Bind(r) => {
                                // Note: `m_str` may be empty (`".x"`), unlike `DotCat` which elides `.` on empty `m`.
                                let q_id = if syms.get(mid).is_empty() {
                                    let x_s = syms.get(xid);
                                    let mut tmp = String::with_capacity(1 + x_s.len());
                                    tmp.push('.');
                                    tmp.push_str(x_s);
                                    syms.intern(&tmp)
                                } else {
                                    syms.intern_dot_cat(mid, xid)
                                };
                                regs[r as usize] = i64::from(q_id);
                                true
                            }
                            ColBind::Check(rc) | ColBind::Key(rc) => syms.eq_dot_cat(read_rc(rc, regs) as u32, mid, xid),
                        };
                        if q_ok {
                            pc += 1;
                            continue;
                        }
                    }
                }
                _ => {}
            }
        }
        Op::DotSplit { whole_src, a_bind, b_bind } => {
            let w_str = syms.get(read_rc(*whole_src, regs) as u32).to_owned();
            if apply_sym_bind(*a_bind, "", regs, syms) && apply_sym_bind(*b_bind, &w_str, regs, syms) {
                eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
            }
            for (p, ch) in w_str.bytes().enumerate() {
                if ch == b'.' && p > 0 {
                    let a = &w_str[..p];
                    let b = &w_str[p + 1..];
                    if apply_sym_bind(*a_bind, a, regs, syms) && apply_sym_bind(*b_bind, b, regs, syms) {
                        eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                    }
                }
            }
        }
        Op::ScanRel { rel_id, delta_only, cols, eq_checks } => {
            let st = &stores[*rel_id];
            if let Some(g) = &st.shared_global {
                let nrows = g.store.len();
                if nrows == 0 || *delta_only {
                    return;
                }
                if g.store.width == 0 {
                    pc += 1;
                    continue;
                }
                let w = g.store.width;
                let n_const = cone.const_strs.len();
                'grows: for r in 0..nrows {
                    let row = &g.store.rows[r * w..(r + 1) * w];
                    for &(a, b) in eq_checks {
                        if row[a as usize] != row[b as usize] {
                            continue 'grows;
                        }
                    }
                    for (c, &cb) in cols.iter().enumerate() {
                        if !apply_global_col_bind(cb, row[c], g.cols[c], n_const, regs, syms, &g.syms) {
                            continue 'grows;
                        }
                    }
                    eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                }
                return;
            }
            let (lo, hi) = if *delta_only { delta_ranges[*rel_id] } else { (0, st.len()) };
            if lo >= hi {
                return;
            }
            if st.kind == StoreKind::NodeBits {
                for &n in &st.node_list[lo..hi] {
                    if apply_col_bind(cols[0], i64::from(n), regs) {
                        eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                    }
                }
            } else if st.width == 0 {
                pc += 1;
                continue;
            } else {
                let w = st.width;
                'rows: for r in lo..hi {
                    let row = &st.rows[r * w..(r + 1) * w];
                    for &(a, b) in eq_checks {
                        if row[a as usize] != row[b as usize] {
                            continue 'rows;
                        }
                    }
                    for (c, &cb) in cols.iter().enumerate() {
                        if !apply_col_bind(cb, row[c], regs) {
                            continue 'rows;
                        }
                    }
                    eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                }
            }
        }
        Op::ProbeRel { rel_id, delta_only, key_cols, key_srcs, cols, eq_checks } => {
            let st = &stores[*rel_id];
            if let Some(g) = &st.shared_global {
                if *delta_only || g.store.is_empty() {
                    return;
                }
                let n_const = cone.const_strs.len();
                let w = g.store.width;
                if key_cols.len() == w && eq_checks.is_empty() {
                    let mut buf = [0i64; 16];
                    let hit = if w <= 16 {
                        for (i, &rc) in key_srcs.iter().enumerate() {
                            let c = key_cols[i] as usize;
                            let Some(gv) = to_global_val(read_rc(rc, regs), g.cols[c], n_const, syms, &g.syms) else {
                                return;
                            };
                            buf[c] = gv;
                        }
                        g.store.contains_exact(&buf[..w])
                    } else {
                        let mut v = vec![0i64; w];
                        for (i, &rc) in key_srcs.iter().enumerate() {
                            let c = key_cols[i] as usize;
                            let Some(gv) = to_global_val(read_rc(rc, regs), g.cols[c], n_const, syms, &g.syms) else {
                                return;
                            };
                            v[c] = gv;
                        }
                        g.store.contains_exact(&v)
                    };
                    if hit {
                        pc += 1;
                        continue;
                    }
                    return;
                }
                let Some(ix) = g.store.indexes.iter().find(|ix| ix.cols.as_slice() == key_cols.as_slice()) else {
                    return;
                };
                let Some(key) = make_global_small_key(key_cols, key_srcs, g, n_const, regs, syms) else {
                    return;
                };
                'gmrows: for &r in ix.probe(&key, &g.store.rows, w) {
                    let row = &g.store.rows[r as usize * w..(r as usize + 1) * w];
                    for &(a, b) in eq_checks {
                        if row[a as usize] != row[b as usize] {
                            continue 'gmrows;
                        }
                    }
                    for (c, &cb) in cols.iter().enumerate() {
                        if matches!(cb, ColBind::Key(_) | ColBind::Wild) {
                            continue;
                        }
                        if !apply_global_col_bind(cb, row[c], g.cols[c], n_const, regs, syms, &g.syms) {
                            continue 'gmrows;
                        }
                    }
                    eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                }
                return;
            }
            if *delta_only {
                let (lo, hi) = delta_ranges[*rel_id];
                if lo >= hi {
                    return;
                }
                if st.kind == StoreKind::NodeBits {
                    let target = read_rc(key_srcs[0], regs) as u32;
                    if st.node_list[lo..hi].contains(&target) {
                        pc += 1;
                        continue;
                    }
                } else {
                    let w = st.width;
                    'drows: for r in lo..hi {
                        let row = &st.rows[r * w..(r + 1) * w];
                        for &(a, b) in eq_checks {
                            if row[a as usize] != row[b as usize] {
                                continue 'drows;
                            }
                        }
                        for (c, &cb) in cols.iter().enumerate() {
                            if !apply_col_bind(cb, row[c], regs) {
                                continue 'drows;
                            }
                        }
                        eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                    }
                }
                return;
            }
            if st.kind == StoreKind::NodeBits {
                let target = read_rc(key_srcs[0], regs) as u32;
                if st.contains_node(target) {
                    pc += 1;
                    continue;
                }
                return;
            }
            if key_cols.len() == st.width && eq_checks.is_empty() {
                let hit = if st.width == 2 {
                    let (a, b) = if key_cols[0] == 0 {
                        (read_rc(key_srcs[0], regs), read_rc(key_srcs[1], regs))
                    } else {
                        (read_rc(key_srcs[1], regs), read_rc(key_srcs[0], regs))
                    };
                    st.contains_2(a, b)
                } else if st.width <= 16 {
                    let mut buf = [0i64; 16];
                    for (i, &rc) in key_srcs.iter().enumerate() {
                        buf[key_cols[i] as usize] = read_rc(rc, regs);
                    }
                    st.contains_exact(&buf[..st.width])
                } else {
                    let mut v = vec![0i64; st.width];
                    for (i, &rc) in key_srcs.iter().enumerate() {
                        v[key_cols[i] as usize] = read_rc(rc, regs);
                    }
                    st.contains_exact(&v)
                };
                if hit {
                    pc += 1;
                    continue;
                }
                return;
            }
            if st.kind == StoreKind::NodeIndexed && key_cols.first() == Some(&0) {
                let node = read_rc(key_srcs[0], regs) as u32;
                let w = st.width;
                if !st.head_indexed {
                    let target = i64::from(node);
                    for row in st.rows.chunks_exact(w) {
                        if row[0] != target {
                            continue;
                        }
                        let mut ok = true;
                        for &(a, b) in eq_checks {
                            if row[a as usize] != row[b as usize] {
                                ok = false;
                                break;
                            }
                        }
                        if ok {
                            for (c, &cb) in cols.iter().enumerate() {
                                if c == 0 {
                                    continue;
                                }
                                if !apply_col_bind(cb, row[c], regs) {
                                    ok = false;
                                    break;
                                }
                            }
                        }
                        if ok {
                            eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                        }
                    }
                    return;
                }
                let ni = node as usize;
                if ni >= st.head_by_node.len() || st.head_by_node[ni] == u32::MAX {
                    return;
                }
                if key_cols.len() == 1 || !st.is_node_overflow() {
                    let mut cur = st.head_by_node[ni];
                    while cur != u32::MAX {
                        let row = &st.rows[cur as usize * w..(cur as usize + 1) * w];
                        let mut ok = true;
                        for &(a, b) in eq_checks {
                            if row[a as usize] != row[b as usize] {
                                ok = false;
                                break;
                            }
                        }
                        if ok {
                            for (c, &cb) in cols.iter().enumerate() {
                                if c == 0 {
                                    continue;
                                }
                                if !apply_col_bind(cb, row[c], regs) {
                                    ok = false;
                                    break;
                                }
                            }
                        }
                        if ok {
                            eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
                        }
                        cur = st.next_row[cur as usize];
                    }
                    return;
                }
            }
            let Some(ix) = st.indexes.iter().find(|ix| ix.cols.as_slice() == key_cols.as_slice()) else {
                return;
            };
            let key = make_small_key(key_srcs, regs);
            let w = st.width;
            'mrows: for &r in ix.probe(&key, &st.rows, w) {
                let row = &st.rows[r as usize * w..(r as usize + 1) * w];
                for &(a, b) in eq_checks {
                    if row[a as usize] != row[b as usize] {
                        continue 'mrows;
                    }
                }
                for (c, &cb) in cols.iter().enumerate() {
                    if matches!(cb, ColBind::Key(_) | ColBind::Wild) {
                        continue;
                    }
                    if !apply_col_bind(cb, row[c], regs) {
                        continue 'mrows;
                    }
                }
                eval_step(cone, ops, pc + 1, head_args, head_fast, tape, stores, delta_ranges, regs, syms, out.reborrow());
            }
        }
        Op::AntiRel { rel_id, key_cols, key_srcs, const_checks, reg_checks, eq_checks } => {
            let st = &stores[*rel_id];
            if st.is_empty() {
                pc += 1;
                continue;
            }
            if let Some(g) = &st.shared_global {
                let n_const = cone.const_strs.len();
                let w = g.store.width;
                let exists = if key_cols.is_empty() {
                    true
                } else if key_cols.len() == w {
                    let mut buf = [0i64; 16];
                    if w <= 16 {
                        let mut ok = true;
                        for (i, &rc) in key_srcs.iter().enumerate() {
                            let c = key_cols[i] as usize;
                            let Some(gv) = to_global_val(read_rc(rc, regs), g.cols[c], n_const, syms, &g.syms) else {
                                ok = false;
                                break;
                            };
                            buf[c] = gv;
                        }
                        ok && g.store.contains_exact(&buf[..w])
                    } else {
                        let mut v = vec![0i64; w];
                        let mut ok = true;
                        for (i, &rc) in key_srcs.iter().enumerate() {
                            let c = key_cols[i] as usize;
                            let Some(gv) = to_global_val(read_rc(rc, regs), g.cols[c], n_const, syms, &g.syms) else {
                                ok = false;
                                break;
                            };
                            v[c] = gv;
                        }
                        ok && g.store.contains_exact(&v)
                    }
                } else if let Some(ix) = g.store.indexes.iter().find(|ix| ix.cols.as_slice() == key_cols.as_slice()) {
                    if let Some(key) = make_global_small_key(key_cols, key_srcs, g, n_const, regs, syms) {
                        if const_checks.is_empty() && reg_checks.is_empty() && eq_checks.is_empty() {
                            !ix.probe(&key, &g.store.rows, w).is_empty()
                        } else {
                            ix.probe(&key, &g.store.rows, w).iter().any(|&r| {
                                let row = &g.store.rows[r as usize * w..(r as usize + 1) * w];
                                const_checks.iter().all(|&(c, v)| row[c as usize] == v)
                                    && reg_checks.iter().all(|&(c, reg)| {
                                        to_global_val(regs[reg as usize], g.cols[c as usize], n_const, syms, &g.syms) == Some(row[c as usize])
                                    })
                                    && eq_checks.iter().all(|&(a, b)| row[a as usize] == row[b as usize])
                            })
                        }
                    } else {
                        false
                    }
                } else {
                    false
                };
                if !exists {
                    pc += 1;
                    continue;
                }
                return;
            }
            let exists = if key_cols.is_empty() {
                true
            } else if st.kind == StoreKind::NodeBits {
                st.contains_node(read_rc(key_srcs[0], regs) as u32)
            } else if key_cols.len() == st.width {
                if st.width == 2 {
                    let (a, b) = if key_cols[0] == 0 {
                        (read_rc(key_srcs[0], regs), read_rc(key_srcs[1], regs))
                    } else {
                        (read_rc(key_srcs[1], regs), read_rc(key_srcs[0], regs))
                    };
                    st.contains_2(a, b)
                } else if st.width <= 16 {
                    let mut buf = [0i64; 16];
                    for (i, &rc) in key_srcs.iter().enumerate() {
                        buf[key_cols[i] as usize] = read_rc(rc, regs);
                    }
                    st.contains_exact(&buf[..st.width])
                } else {
                    let mut v = vec![0i64; st.width];
                    for (i, &rc) in key_srcs.iter().enumerate() {
                        v[key_cols[i] as usize] = read_rc(rc, regs);
                    }
                    st.contains_exact(&v)
                }
            } else if st.kind == StoreKind::NodeIndexed
                && key_cols.first() == Some(&0)
                && (key_cols.len() == 1 || !st.is_node_overflow())
            {
                let node = read_rc(key_srcs[0], regs) as u32;
                let w = st.width;
                let mut found = false;
                if !st.head_indexed {
                    let target = i64::from(node);
                    for row in st.rows.chunks_exact(w) {
                        if row[0] == target
                            && const_checks.iter().all(|&(c, v)| row[c as usize] == v)
                            && reg_checks.iter().all(|&(c, r)| row[c as usize] == regs[r as usize])
                            && eq_checks.iter().all(|&(a, b)| row[a as usize] == row[b as usize])
                        {
                            found = true;
                            break;
                        }
                    }
                } else {
                    let ni = node as usize;
                    if ni < st.head_by_node.len() {
                        let mut cur = st.head_by_node[ni];
                        while cur != u32::MAX {
                            let row = &st.rows[cur as usize * w..(cur as usize + 1) * w];
                            let ok = const_checks.iter().all(|&(c, v)| row[c as usize] == v)
                                && reg_checks.iter().all(|&(c, r)| row[c as usize] == regs[r as usize])
                                && eq_checks.iter().all(|&(a, b)| row[a as usize] == row[b as usize]);
                            if ok {
                                found = true;
                                break;
                            }
                            cur = st.next_row[cur as usize];
                        }
                    }
                }
                found
            } else if let Some(ix) = st.indexes.iter().find(|ix| ix.cols.as_slice() == key_cols.as_slice()) {
                let key = make_small_key(key_srcs, regs);
                !ix.probe(&key, &st.rows, st.width).is_empty()
            } else {
                false
            };
            if !exists {
                pc += 1;
                continue;
            }
        }
        Op::AggRel { rel_id, index_key, group_srcs, bounded, out_reg, bind_out } => {
            let st = &stores[*rel_id];
            let (agg, key_opt) = if let Some(g) = &st.shared_global {
                let Some(agg) = g.store.agg_indexes.get(index_key) else { return };
                (agg, make_global_small_key(&index_key.group_cols, group_srcs, g, cone.const_strs.len(), regs, syms))
            } else {
                let Some(agg) = st.agg_indexes.get(index_key) else { return };
                (agg, Some(make_small_key(group_srcs, regs)))
            };
            let result: Option<i64> = match agg {
                AggIndexData::Scalar(map) => match key_opt.as_ref().and_then(|k| map.get(k).copied()) {
                    Some(v) => Some(v),
                    None if index_key.kind == 0 || index_key.kind == 3 => Some(0),
                    None => None,
                },
                AggIndexData::Sorted(map) => {
                    let Some(key) = key_opt.as_ref() else { return };
                    let Some(vals) = map.get(key) else { return };
                    let (is_max, bound_rc, strict) = bounded.unwrap();
                    let bound = read_rc(bound_rc, regs);
                    if is_max {
                        let idx = if strict {
                            vals.partition_point(|&v| v < bound)
                        } else {
                            vals.partition_point(|&v| v <= bound)
                        };
                        (idx > 0).then(|| vals[idx - 1])
                    } else {
                        let idx = if strict {
                            vals.partition_point(|&v| v <= bound)
                        } else {
                            vals.partition_point(|&v| v < bound)
                        };
                        vals.get(idx).copied()
                    }
                }
            };
            let Some(val) = result else { return };
            if *bind_out {
                regs[*out_reg as usize] = val;
                pc += 1;
                continue;
            } else if regs[*out_reg as usize] == val {
                pc += 1;
                continue;
            }
        }
        Op::AggStrJoin {
            rel_id,
            key_cols,
            group_srcs,
            const_filters,
            eq_filters,
            x_col,
            by_cols,
            sep_sym,
            out_reg,
            bind_out,
        } => {
            #[derive(PartialEq, Eq, PartialOrd, Ord)]
            enum Sortable {
                Number(i64),
                Text(String),
            }
            let st = &stores[*rel_id];
            let mut got: Vec<(Vec<Sortable>, String)> = Vec::new();
            if !st.is_empty() {
                let w = st.width;
                let mut push_row = |row: &[i64]| {
                    for &(c, v) in const_filters {
                        if row[c as usize] != v {
                            return;
                        }
                    }
                    for &(a, b) in eq_filters {
                        if row[a as usize] != row[b as usize] {
                            return;
                        }
                    }
                    let val_s = if x_col.1 {
                        syms.get(row[x_col.0 as usize] as u32).to_owned()
                    } else {
                        row[x_col.0 as usize].to_string()
                    };
                    let mut sk = Vec::with_capacity(by_cols.len() + 1);
                    for &(bc, is_sym) in by_cols.iter().chain(std::iter::once(x_col)) {
                        let v = row[bc as usize];
                        sk.push(if is_sym {
                            Sortable::Text(syms.get(v as u32).to_owned())
                        } else {
                            Sortable::Number(v)
                        });
                    }
                    got.push((sk, val_s));
                };
                if key_cols.is_empty() {
                    for r in 0..st.len() {
                        push_row(&st.rows[r * w..(r + 1) * w]);
                    }
                } else if st.kind == StoreKind::NodeIndexed
                    && key_cols.first() == Some(&0)
                    && (key_cols.len() == 1 || !st.is_node_overflow())
                {
                    let node = read_rc(group_srcs[0], regs) as u32;
                    if !st.head_indexed {
                        let target = i64::from(node);
                        for row in st.rows.chunks_exact(w) {
                            if row[0] == target
                                && key_cols.iter().zip(group_srcs.iter()).skip(1).all(|(&kc, &gs)| row[kc as usize] == read_rc(gs, regs))
                            {
                                push_row(row);
                            }
                        }
                    } else {
                        let ni = node as usize;
                        if ni < st.head_by_node.len() {
                            let mut cur = st.head_by_node[ni];
                            while cur != u32::MAX {
                                let row = &st.rows[cur as usize * w..(cur as usize + 1) * w];
                                if key_cols.iter().zip(group_srcs.iter()).skip(1).all(|(&kc, &gs)| row[kc as usize] == read_rc(gs, regs)) {
                                    push_row(row);
                                }
                                cur = st.next_row[cur as usize];
                            }
                        }
                    }
                } else if let Some(ix) = st.indexes.iter().find(|ix| ix.cols.as_slice() == key_cols.as_slice()) {
                    let key = make_small_key(group_srcs, regs);
                    for &ri in ix.probe(&key, &st.rows, w) {
                        push_row(&st.rows[ri as usize * w..(ri as usize + 1) * w]);
                    }
                }
            }
            got.sort();
            got.dedup();
            let joined = if got.is_empty() {
                String::new()
            } else {
                let sep = syms.get(*sep_sym);
                let mut buf = String::new();
                for (i, (_, v)) in got.into_iter().enumerate() {
                    if i > 0 {
                        buf.push_str(sep);
                    }
                    buf.push_str(&v);
                }
                buf
            };
            let out_id = i64::from(syms.intern(&joined));
            if *bind_out {
                regs[*out_reg as usize] = out_id;
                pc += 1;
                continue;
            } else if regs[*out_reg as usize] == out_id {
                pc += 1;
                continue;
            }
        }
        Op::AggChildCount { parent_reg, idx_check, out_reg, bind_out } => {
            let p = regs[*parent_reg as usize] as u32;
            let cnt = if (p as usize) < tape.n {
                tape.children(p)
                    .iter()
                    .filter(|&&c| {
                        let ci = c as usize;
                        tape.counts_in_place[ci]
                            && idx_check.is_none_or(|ic| i64::from(tape.idx[ci]) == read_rc(ic, regs))
                    })
                    .count() as i64
            } else {
                0
            };
            if *bind_out {
                regs[*out_reg as usize] = cnt;
                pc += 1;
                continue;
            } else if regs[*out_reg as usize] == cnt {
                pc += 1;
                continue;
            }
        }
        }
        return;
    }
}

impl CompiledCone {
    /// Frees heap strings in `syms` not referenced by any `ColType::Sym` column of `docs`'s exits so dead
    /// intermediate-stratum strings do not stay pinned in `ConeValue` across concurrent chunks.
    fn prune_unused_shard_syms(&self, syms: &mut Vec<String>, docs: &[DocOut]) {
        if syms.is_empty() {
            return;
        }
        let sym_exits: Vec<(usize, usize, Vec<usize>)> = self
            .exit_rel_ids
            .iter()
            .enumerate()
            .filter_map(|(ei, &rid)| {
                let cols = &self.rels[rid].cols;
                let sc: Vec<usize> = cols
                    .iter()
                    .enumerate()
                    .filter_map(|(c, &ct)| (ct == ColType::Sym).then_some(c))
                    .collect();
                (!sc.is_empty()).then_some((ei, cols.len(), sc))
            })
            .collect();
        if sym_exits.is_empty() {
            *syms = Vec::new();
            return;
        }
        let mut used = vec![0u64; syms.len().div_ceil(64)];
        let mut any = false;
        for doc in docs {
            for (ei, w, sc) in &sym_exits {
                let rows = &doc.exits[*ei];
                if rows.is_empty() || *w == 0 {
                    continue;
                }
                for row in rows.chunks_exact(*w) {
                    for &c in sc {
                        let idx = row[c] as usize;
                        if idx < syms.len() {
                            used[idx >> 6] |= 1u64 << (idx & 63);
                            any = true;
                        }
                    }
                }
            }
        }
        if !any {
            *syms = Vec::new();
            return;
        }
        for (i, s) in syms.iter_mut().enumerate() {
            if (used[i >> 6] & (1u64 << (i & 63))) == 0 && !s.is_empty() {
                *s = String::new();
            }
        }
    }
}

impl Executor for CompiledCone {
    fn name(&self) -> &'static str {
        self.name
    }
    fn version(&self) -> u32 {
        1
    }
    fn relations(&self) -> &'static [(&'static str, u64)] {
        &[]
    }
    fn exits(&self) -> &'static [(&'static str, &'static [&'static str])] {
        self.exits_static
    }
    fn reads(&self) -> &'static [&'static str] {
        self.reads_static
    }
    fn run(&self, call: &ExecCall<'_>) -> Result<Arc<dyn Any + Send + Sync>, String> {
        CONE_VM_RUNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let batch = call.batch();
        let externals = load_batch_externals(self, call)?;
        let active: Vec<usize> = (0..batch.docs.len())
            .filter(|&di| !batch.docs.withheld(di) && batch.docs[di].len() > 0)
            .collect();

        let cache_plan = if self.pure_doc_pkg && crate::code_rule_dsl::facts::layer_source::RunDocCache::is_active() {
            let write_enabled = crate::code_rule_dsl::facts::layer_source::RunDocCache::is_writing();
            let mut keep_for_publish = vec![false; self.rels.len()];
            let mut publish_rids: Vec<usize> = Vec::new();
            if write_enabled {
                for &rid in &self.publish_rel_ids {
                    if !keep_for_publish[rid] {
                        keep_for_publish[rid] = true;
                        publish_rids.push(rid);
                    }
                }
                let wanted = crate::code_rule_dsl::facts::layer_source::RunDocCache::snapshot_wanted_fps();
                for fp in wanted {
                    if let Some(&rid) = self.fp_to_rel.get(&fp)
                        && self.rel_producer[rid].is_some()
                        && !keep_for_publish[rid]
                    {
                        keep_for_publish[rid] = true;
                        publish_rids.push(rid);
                    }
                }
            }
            let doc_ext = self.externals.iter().find(|e| e.name == "doc");
            let pkg_ext = self.externals.iter().find(|e| e.name == "pkg");
            let doc_ext_idx = doc_ext.and_then(|e| externals.iter().position(|be| be.rel_id == e.rel_id));
            let pkg_ext_idx = pkg_ext.and_then(|e| externals.iter().position(|be| be.rel_id == e.rel_id));
            DocCachePlan {
                read_enabled: true,
                write_enabled,
                publish_rids,
                keep_for_publish,
                has_doc_ext: doc_ext.is_some(),
                has_pkg_ext: pkg_ext.is_some(),
                doc_ext_idx,
                pkg_ext_idx,
            }
        } else {
            DocCachePlan {
                read_enabled: false,
                write_enabled: false,
                publish_rids: Vec::new(),
                keep_for_publish: Vec::new(),
                has_doc_ext: false,
                has_pkg_ext: false,
                doc_ext_idx: None,
                pkg_ext_idx: None,
            }
        };

        let prof = std::env::var_os("RERAIL_CONE_VM_PROF").is_some();
        let mut tot_tape_ns = 0u64;
        let mut tot_stratum_ns = if prof { vec![0u64; self.strata.len()] } else { Vec::new() };
        let mut tot_stratum_rows = if prof { vec![0u64; self.strata.len()] } else { Vec::new() };
        let mut tot_cache_stats = DocCacheStats::default();

        let parallel = active.len() >= 2 && (active.len() >= 64 || active.len() * self.strata.len() >= 512);
        let shards: Vec<ShardOut> = if parallel {
            use rayon::prelude::*;
            let shard_sz = if active.len() >= 64 { 32 } else { (active.len() / 8).clamp(1, 8) };
            let raw: Vec<(ShardOut, u64, Option<Vec<u64>>, Option<Vec<u64>>, DocCacheStats)> = crate::code_rule_dsl::logic::profile::on_cores(|| {
                active
                    .par_chunks(shard_sz)
                    .carried()
                    .map(|doc_chunk| {
                        let mut ws = WorkerState::acquire(self, &externals, prof);
                        let mut cstats = DocCacheStats::default();
                        let mut docs = Vec::with_capacity(doc_chunk.len());
                        for &di in doc_chunk {
                            docs.push(run_doc(self, batch, di, &externals, &cache_plan, &mut cstats, &mut ws));
                        }
                        let (mut syms, tns, sns, srows) = ws.finish_and_recycle(self, &externals);
                        self.prune_unused_shard_syms(&mut syms, &docs);
                        (ShardOut { syms, docs }, tns, sns, srows, cstats)
                    })
                    .collect()
            });
            let mut shards = Vec::with_capacity(raw.len());
            for (sh, tns, sns, srows, cs) in raw {
                shards.push(sh);
                tot_tape_ns += tns;
                tot_cache_stats.hit_docs += cs.hit_docs;
                tot_cache_stats.full_hit_docs += cs.full_hit_docs;
                tot_cache_stats.tape_skipped_docs += cs.tape_skipped_docs;
                tot_cache_stats.strata_skipped += cs.strata_skipped;
                tot_cache_stats.published_docs += cs.published_docs;
                tot_cache_stats.matched_exit_hits += cs.matched_exit_hits;
                if let (Some(sv), Some(rv)) = (sns, srows) {
                    for i in 0..sv.len() {
                        tot_stratum_ns[i] += sv[i];
                        tot_stratum_rows[i] += rv[i];
                    }
                }
            }
            shards
        } else {
            let mut ws = WorkerState::acquire(self, &externals, prof);
            let mut docs = Vec::with_capacity(active.len());
            for &di in &active {
                docs.push(run_doc(self, batch, di, &externals, &cache_plan, &mut tot_cache_stats, &mut ws));
            }
            let (mut syms, tns, sns, srows) = ws.finish_and_recycle(self, &externals);
            self.prune_unused_shard_syms(&mut syms, &docs);
            tot_tape_ns = tns;
            if let (Some(sv), Some(rv)) = (sns, srows) {
                tot_stratum_ns = sv;
                tot_stratum_rows = rv;
            }
            vec![ShardOut { syms, docs }]
        };
        if prof {
            let tot_s: u64 = tot_stratum_ns.iter().sum();
            let kw_cnt = self.strata.iter().filter(|s| matches!(s, StratumPlan::KeyedWalk(_))).count();
            eprintln!(
                "[cone_vm prof] {} docs={} rels={} exits={} strata={} (KeyedWalk={}, sparse={}) tape={:.2}ms strata={:.2}ms cache(hits={} full={} tape_skip={} strata_skip={} pub={} exit_hits={})",
                self.name, active.len(), self.rels.len(), self.exit_rel_ids.len(), self.strata.len(), kw_cnt,
                self.tape_schema.sparse_root_kinds.len(),
                tot_tape_ns as f64 / 1e6, tot_s as f64 / 1e6,
                tot_cache_stats.hit_docs, tot_cache_stats.full_hit_docs, tot_cache_stats.tape_skipped_docs,
                tot_cache_stats.strata_skipped, tot_cache_stats.published_docs, tot_cache_stats.matched_exit_hits
            );
            let mut order: Vec<usize> = (0..self.strata.len()).collect();
            order.sort_by(|&a, &b| tot_stratum_ns[b].cmp(&tot_stratum_ns[a]));
            for &si in order.iter().take(15) {
                let kind = match &self.strata[si] {
                    StratumPlan::NonRecursive { .. } => "NR",
                    StratumPlan::Recursive { .. } => "REC",
                    StratumPlan::KeyedWalk(_) => "KW",
                };
                let names: Vec<&str> = match &self.strata[si] {
                    StratumPlan::NonRecursive { heads, .. } | StratumPlan::Recursive { heads, .. } => {
                        heads.iter().map(|&h| self.rels[h].name.as_str()).collect()
                    }
                    StratumPlan::KeyedWalk(kw) => vec![self.rels[kw.walk_rel].name.as_str()],
                };
                eprintln!(
                    "  {:6.2}ms  rows={:7}  {:3}  {}",
                    tot_stratum_ns[si] as f64 / 1e6,
                    tot_stratum_rows[si],
                    kind,
                    names.join(",")
                );
            }
        }
        Ok(Arc::new(ConeValue { shards }))
    }

    fn rows(&self, batch: &Batch, value: &(dyn Any + Send + Sync), exit: usize, out: &mut FormRows) -> Result<(), String> {
        let val = value.downcast_ref::<ConeValue>().ok_or("cone_vm: wrong value type")?;
        let rid = self.exit_rel_ids[exit];
        let cols = &self.rels[rid].cols;
        let w = cols.len();
        let has_sym = cols.contains(&ColType::Sym);
        let total_cells: usize = val
            .shards
            .iter()
            .flat_map(|s| s.docs.iter())
            .map(|d| d.exits[exit].len())
            .sum();
        if total_cells == 0 {
            return Ok(());
        }
        if w > 0 {
            out.cells.reserve(total_cells);
        }
        let all_node_2 = cols.as_slice() == [ColType::Node, ColType::Node];
        let all_node_1 = cols.as_slice() == [ColType::Node];
        let mut buf = if all_node_1 || all_node_2 { Vec::new() } else { vec![0i64; w] };

        for shard in &val.shards {
            if !shard.docs.iter().any(|d| !d.exits[exit].is_empty()) {
                continue;
            }
            let mut sym_map: Vec<i64> = if has_sym { vec![i64::MIN; shard.syms.len()] } else { Vec::new() };
            for doc in &shard.docs {
                let rows = &doc.exits[exit];
                if rows.is_empty() {
                    continue;
                }
                let p = &batch.docs[doc.doc_idx];
                if w == 0 {
                    out.push(&[]);
                    continue;
                }
                if all_node_2 {
                    for chunk in rows.as_chunks::<2>().0 {
                        let a = chunk[0];
                        let b = chunk[1];
                        out.cells.push(if a < 0 { a } else { p.global(a as u32) });
                        out.cells.push(if b < 0 { b } else { p.global(b as u32) });
                    }
                    continue;
                }
                if all_node_1 {
                    for &v in rows {
                        out.cells.push(if v < 0 { v } else { p.global(v as u32) });
                    }
                    continue;
                }
                for chunk in rows.chunks_exact(w) {
                    for (c, &ct) in cols.iter().enumerate() {
                        let v = chunk[c];
                        buf[c] = match ct {
                            ColType::Node => if v < 0 { v } else { p.global(v as u32) },
                            ColType::Sym => {
                                let idx = v as usize;
                                let mut mapped = sym_map[idx];
                                if mapped == i64::MIN {
                                    mapped = out.text(shard.syms[idx].clone());
                                    sym_map[idx] = mapped;
                                }
                                mapped
                            }
                            ColType::Int => v,
                        };
                    }
                    out.push(&buf);
                }
            }
        }
        Ok(())
    }
}

/// Thin `Arc<CompiledCone>` wrapper implementing `Executor` so `COMPILED_CACHE` retains a handle for
/// releasing idle `worker_pool` / dead `global_cache` entries between phases and runs.
pub(super) struct ArcCone(pub Arc<CompiledCone>);

impl Executor for ArcCone {
    fn name(&self) -> &'static str {
        self.0.name()
    }
    fn version(&self) -> u32 {
        self.0.version()
    }
    fn relations(&self) -> &'static [(&'static str, u64)] {
        self.0.relations()
    }
    fn exits(&self) -> &'static [(&'static str, &'static [&'static str])] {
        self.0.exits()
    }
    fn reads(&self) -> &'static [&'static str] {
        self.0.reads()
    }
    fn run(&self, call: &ExecCall<'_>) -> Result<Arc<dyn Any + Send + Sync>, String> {
        self.0.run(call)
    }
    fn rows(&self, batch: &Batch, value: &(dyn Any + Send + Sync), exit: usize, out: &mut FormRows) -> Result<(), String> {
        self.0.rows(batch, value, exit, out)
    }
}
