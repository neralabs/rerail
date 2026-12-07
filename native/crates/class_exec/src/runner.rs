//! Generic JIT-compatible chunk-at-a-time pipeline & cone runner (`ConeRunner`).
//!
//! Executes any `ConePlan` (single stratum OR multi-stratum cone with streamed edges, diamonds, and internal
//! recursion) directly over `RunAt` and `LocalRels` with zero setfix calls:
//! - Checks `jit.cone_kernel(plan.digest)` for a whole-cone JIT image first;
//! - At each in-place operator, checks `jit.step_kernel(step_digest)` for a step-level JIT kernel (`StepJitFn`);
//! - Reads inputs directly where they lie (`Rows` blocks, `NODE_ROWS` by-value indexes, block hash indexes `Group`,
//!   recorded key-led `lying` runs, `LocalOrder`s, and `HeldView`s with reusable `ProbeCursor` / `NO_MEMO`);
//! - Streams `HeadRole::Streamed` internals chunk-to-chunk via `SinkPlan::Stream` with zero materialization;
//! - Publishes only `HeadRole::Exit` heads via `RunAt::publish_exit` zero-copy.

use std::cmp::Ordering;
use std::sync::Arc;
use std::time::Instant;

use rerail_exec::local::{LocalOrder, LocalRel, LocalRels};
use rerail_exec::pipeline::{
    AggKind, CHUNK, ChunkBuf, ConeJitFn, ConePlan, ConeStage, FlatChunk, JitConeVtable, JitContFn, JitRegistry,
    KeyPlan, LIVE_WORDS, NoJit, OpPlan, PipelinePlan, ProbeSrc, RangePlan, ScanSrc, ScanWindow, SinkPlan, StepJitFn,
    TapeHandle, TermPlan,
};
use rerail_exec::plan_at::held::{HeldRel, HeldView};
use rerail_exec::{HeadRole, Ran, ReadSeen, RunAt};
use rerail_join_forms::Form;
use rerail_logic_core::code_rule_dsl::facts::rows::InBlock;
use rerail_logic_core::code_rule_dsl::facts::vtab::{NO_MEMO, NodeMemo, ProbeCursor, Source as VtabSource};

#[inline]
fn is_doc_op(op: &OpPlan) -> bool {
    matches!(op, OpPlan::Doc { .. } | OpPlan::DocOf { .. })
}

fn op_mentions_slot(op: &OpPlan, s: usize) -> bool {
    let kp = |k: KeyPlan| matches!(k, KeyPlan::Slot(x) if x == s);
    let rng = |r: Option<RangePlan>| {
        r.is_some_and(|rp| rp.lo.is_some_and(|(k, _)| kp(k)) || rp.hi.is_some_and(|(k, _)| kp(k)))
    };
    match op {
        OpPlan::Scan { binds, range, .. } => binds.iter().any(|&(_, dst)| dst == s) || rng(*range),
        OpPlan::Probe { keys, binds, range, .. } => {
            keys.iter().any(|&(_, k)| kp(k)) || binds.iter().any(|&(_, dst)| dst == s) || rng(*range)
        }
        OpPlan::Eq { a, b } | OpPlan::Ne { a, b } | OpPlan::Lt { a, b, .. } | OpPlan::Doc { a, b, .. } => {
            kp(*a) || kp(*b)
        }
        OpPlan::InSet { a, .. } => kp(*a),
        OpPlan::Let { out, src } => *out == s || kp(*src),
        OpPlan::DocOf { out, n, .. } => *out == s || kp(*n),
        OpPlan::Cat { out, a, b, .. } => *out == s || kp(*a) || kp(*b),
        OpPlan::Split { whole, a, b, ka, kb, .. } => {
            kp(*whole) || *a == Some(s) || *b == Some(s) || kp(*ka) || kp(*kb)
        }
        OpPlan::Func { args, out, .. } => *out == s || args.iter().any(|&k| kp(k)),
        OpPlan::TextTest { s: a, p, .. } => kp(*a) || kp(*p),
        OpPlan::Agg { keys, out, bound, .. } => {
            *out == s || keys.iter().any(|&(_, k)| kp(k)) || bound.is_some_and(|(k, _)| kp(k))
        }
        OpPlan::StrJoin { keys, out, .. } => *out == s || keys.iter().any(|&(_, k)| kp(k)),
        OpPlan::TapeAxis { node, out, .. } => *out == s || kp(*node),
        OpPlan::AstMatch { root, captures, .. } => kp(*root) || captures.iter().any(|&(_, dst)| dst == s),
    }
}

fn sink_mentions_slot(sink: &SinkPlan, s: usize) -> bool {
    let tp = |t: TermPlan| match t {
        TermPlan::Slot(x) => x == s,
        TermPlan::Const(_) => false,
        TermPlan::Cat(a, b) => a == s || b == s,
    };
    match sink {
        SinkPlan::Head { out, .. } => out.iter().any(|&t| tp(t)),
        SinkPlan::Stream { out, .. } => out.iter().any(|&t| tp(t)),
    }
}

/// Returns `true` if `p` contains a `Doc` or `DocOf` whose result can differ between `v >> 32` and `cell_doc(v)`
/// given that all dense cells have document key `<= max_doc`.
///
/// The ubiquitous hiding guard (`$d = @doc($n), $d < HIDDEN_KEYS`) leaves `$d` dead outside that comparison; when
/// `max_doc < HIDDEN_KEYS`, `(v >> 32) < HIDDEN_KEYS` agrees with `cell_doc(v) < HIDDEN_KEYS` for every `i64` `v`,
/// keeping AOT `BUILT`, Tier 1/2 JIT, and GPU enabled.
pub(crate) fn pipeline_needs_cell_doc(p: &PipelinePlan, max_doc: i64) -> bool {
    for (i, op) in p.ops.iter().enumerate() {
        match *op {
            OpPlan::Doc { .. } | OpPlan::DocOf { bind: false, .. } => return true,
            OpPlan::DocOf { out, bind: true, .. } => {
                if sink_mentions_slot(&p.sink, out) {
                    return true;
                }
                for (j, other) in p.ops.iter().enumerate() {
                    if j == i {
                        continue;
                    }
                    if j > i
                        && let OpPlan::Lt { a: KeyPlan::Slot(sa), b: KeyPlan::Const(k), or_eq } = *other
                        && sa == out
                        && k >= 1
                        && if or_eq { max_doc <= k } else { max_doc < k }
                    {
                        continue;
                    }
                    if op_mentions_slot(other, out) {
                        return true;
                    }
                }
            }
            _ => {}
        }
    }
    false
}

#[inline]
pub(crate) fn plan_needs_cell_doc(plan: &ConePlan, max_doc: i64) -> bool {
    plan.pipelines.iter().any(|p| pipeline_needs_cell_doc(p, max_doc))
}

#[inline]
fn doc_of_cached(
    cell_doc: Option<&(dyn Fn(i64) -> (i64, i64, i64) + Send + Sync)>,
    cache: &mut (i64, i64, i64),
    v: i64,
) -> i64 {
    if let Some(f) = cell_doc
        && rerail_blocks::located::is_based_cell(v)
    {
        if v >= cache.0 && v < cache.1 {
            return cache.2;
        }
        let (d, lo, hi) = f(v);
        *cache = (lo, hi, d);
        return d;
    }
    rerail_jp_rowprog::doc_of(v)
}

/// Resumable execution state for `PreparedCone` across `Ran::Asking` request suspensions (S8).
pub struct ConeState {
    pub locals: LocalRels,
    pub stage_idx: usize,
    pub seeded: bool,
    pub gates_fired: Vec<bool>,
    pub posted_upto: Vec<u32>,
    pub total_rounds: u64,
    /// Pre-compiled fused Tier 1 step-run JIT kernels indexed by `[pipeline][op_idx] -> (run_len, fn, ctx)`.
    pub step_runs: Vec<Vec<Option<(usize, StepJitFn, *mut u8)>>>,
    /// Pre-compiled Tier 2 whole-cone Cranelift JIT kernel (taking `*mut JitConeVtable`).
    pub compiled_cone: Option<ConeJitFn>,
    pub cone_jit_checked: bool,
    pub step_jit_checked: bool,
}

impl ConeState {
    pub fn new(plan: &ConePlan) -> Self {
        let locals = LocalRels::for_heads(&plan.heads, &plan.first_orders, &plan.producer_writes);
        ConeState {
            locals,
            stage_idx: 0,
            seeded: false,
            gates_fired: vec![false; plan.gates.len()],
            posted_upto: vec![0; plan.requests.len()],
            total_rounds: 0,
            step_runs: Vec::new(),
            compiled_cone: None,
            cone_jit_checked: false,
            step_jit_checked: false,
        }
    }

    /// Lazily resolves a Tier 2 whole-cone JIT kernel once we know the cone is eligible (`!prefer_aot && all_stored`)
    /// and its estimated root-scan rows (`est_scan_rows`): cache hits always reuse the native kernel; fresh compiles
    /// only trigger when `est_scan_rows` clears both `jit.min_rows()` and a compile-cost break-even scaled by total
    /// ops (`total_ops * 256`) so large multi-pipeline cones with small inputs do not pay Cranelift compile overhead.
    pub fn ensure_cone_jit(&mut self, plan: &ConePlan, jit: &dyn JitRegistry, est_scan_rows: usize) -> Option<ConeJitFn> {
        if !self.cone_jit_checked {
            self.cone_jit_checked = true;
            if plan.gates.is_empty() && plan.requests.is_empty() {
                let min_rows = jit.min_rows();
                let thresh = if min_rows == 0 {
                    0
                } else {
                    let total_ops: usize = plan.pipelines.iter().map(|p| p.ops.len()).sum();
                    min_rows.max(total_ops.saturating_mul(256))
                };
                if let Some((cfn, _)) = jit.cached_cone(plan) {
                    self.compiled_cone = Some(cfn);
                } else if est_scan_rows >= thresh
                    && let Some((cfn, _)) = jit.compile_cone(plan)
                {
                    self.compiled_cone = Some(cfn);
                }
            }
        }
        self.compiled_cone
    }

    /// Lazily resolves Tier 1 fused step-run JIT kernels only when executing the generic/AOT stage loop (never
    /// compiled when Tier 2 `compiled_cone` handled the cone), gated per pipeline on `pipe_rows` vs `jit.min_rows()`
    /// and a compile-cost break-even (`nops * 256`) on cache misses.
    pub fn ensure_step_jit(
        &mut self,
        plan: &ConePlan,
        jit: &dyn JitRegistry,
        inputs: &[Arc<HeldRel>],
        est_scan_rows: usize,
        cell_max_doc: Option<i64>,
    ) {
        if self.step_jit_checked {
            return;
        }
        self.step_jit_checked = true;
        let min_rows = jit.min_rows();
        let mut any_step = false;
        let mut all_runs: Vec<Vec<Option<(usize, StepJitFn, *mut u8)>>> = Vec::with_capacity(plan.pipelines.len());
        for p in &plan.pipelines {
            let block_doc = cell_max_doc.is_some_and(|m| pipeline_needs_cell_doc(p, m));
            let step_ok = |op: &OpPlan| jit.supports_step_op(op) && !(block_doc && is_doc_op(op));
            let nops = p.ops.len();
            let pipe_rows = match p.ops.first() {
                Some(OpPlan::Scan { src: ScanSrc::Input(i), .. }) => inputs[*i].n,
                _ => est_scan_rows,
            };
            let thresh = if min_rows == 0 {
                0
            } else {
                min_rows.max(nops.saturating_mul(256))
            };
            let allow_compile = pipe_rows >= thresh;
            let mut row = vec![None; nops];
            let mut i = 1usize;
            while i < nops {
                if step_ok(&p.ops[i]) {
                    let mut end = i + 1;
                    while end < nops && step_ok(&p.ops[end]) {
                        end += 1;
                    }
                    let got = jit
                        .cached_step_run(&p.ops[i..end])
                        .or_else(|| allow_compile.then(|| jit.compile_step_run(&p.ops[i..end])).flatten());
                    if let Some((f, c)) = got {
                        row[i] = Some((end - i, f, c));
                        any_step = true;
                    }
                    i = end;
                } else {
                    i += 1;
                }
            }
            all_runs.push(row);
        }
        if any_step {
            self.step_runs = all_runs;
        }
    }
}

#[derive(Default, Clone)]
pub struct MixBuildHasher;

pub struct MixHasher(u64);

impl std::hash::Hasher for MixHasher {
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        let mut h = self.0;
        for &b in bytes {
            h = rerail_blocks::mix(h, i64::from(b));
        }
        self.0 = h;
    }
    #[inline]
    fn write_i64(&mut self, i: i64) {
        self.0 = rerail_blocks::mix(self.0, i);
    }
    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }
}

impl std::hash::BuildHasher for MixBuildHasher {
    type Hasher = MixHasher;
    #[inline]
    fn build_hasher(&self) -> MixHasher {
        MixHasher(rerail_blocks::SEED)
    }
}

type FastMap<K, V> = std::collections::HashMap<K, V, MixBuildHasher>;

/// Flat arena-backed chained-list backing store for `ViewHashMap`: stores all row indices in one contiguous `rows`
/// buffer and per-entry links in `next`, eliminating one heap `Vec<u32>` allocation per distinct key while preserving
/// exact insertion order.
pub struct FlatChain {
    rows: Vec<u32>,
    next: Vec<u32>,
}

impl FlatChain {
    fn new() -> Self {
        Self { rows: Vec::new(), next: Vec::new() }
    }

    fn with_capacity(cap: usize) -> Self {
        Self { rows: Vec::with_capacity(cap), next: Vec::with_capacity(cap) }
    }

    #[inline(always)]
    fn push(&mut self, entry: &mut u64, sr: u32) {
        let idx = self.rows.len() as u32;
        self.rows.push(sr);
        self.next.push(u32::MAX);
        if *entry == u64::MAX {
            *entry = (idx as u64) | ((idx as u64) << 32);
        } else {
            let tail = (*entry >> 32) as usize;
            self.next[tail] = idx;
            *entry = (*entry & 0xffff_ffff) | ((idx as u64) << 32);
        }
    }

    #[inline(always)]
    fn extend_matches(&self, ht: u64, matches: &mut Vec<u32>) {
        let head = ht as u32;
        let tail = (ht >> 32) as u32;
        if head == tail {
            matches.push(self.rows[head as usize]);
            return;
        }
        let mut cur = head;
        while cur != u32::MAX {
            matches.push(self.rows[cur as usize]);
            cur = self.next[cur as usize];
        }
    }
}

/// Lazy hash index built on demand when probing a `HeldView` whose underlying `vtab::Source` does not expose an
/// index on any probe key column (e.g., cross-file export tables), or promoted 2-competitively when filtered index
/// probes reject more candidates than a full view pass (`Counting` -> `One`/`Two`/`Many`/`Shared`).
pub enum ViewHashMap {
    /// Accumulating rejected candidate reads before promoting to a full hash index.
    Counting(usize),
    One(FastMap<i64, u64>, FlatChain),
    Two(FastMap<[i64; 2], u64>, FlatChain),
    Many(FastMap<Vec<i64>, u64>, FlatChain),
    Shared(Arc<ViewHashMap>),
}

impl ViewHashMap {
    #[inline]
    fn probe(&self, key_vals: &[i64], matches: &mut Vec<u32>) {
        match self {
            ViewHashMap::Counting(_) => {}
            ViewHashMap::One(m, chain) => {
                if let Some(&ht) = m.get(&key_vals[0]) {
                    chain.extend_matches(ht, matches);
                }
            }
            ViewHashMap::Two(m, chain) => {
                if let Some(&ht) = m.get(&[key_vals[0], key_vals[1]]) {
                    chain.extend_matches(ht, matches);
                }
            }
            ViewHashMap::Many(m, chain) => {
                if let Some(&ht) = m.get(key_vals) {
                    chain.extend_matches(ht, matches);
                }
            }
            ViewHashMap::Shared(inner) => inner.probe(key_vals, matches),
        }
    }
}

pub(crate) struct SharedViewHashSlot {
    src: std::sync::Weak<dyn VtabSource>,
    rev: u64,
    len: usize,
    view_cols: Vec<usize>,
    eqs: Vec<(usize, i64)>,
    key_cols: Vec<usize>,
    cell: Arc<std::sync::OnceLock<Arc<ViewHashMap>>>,
}

pub struct ViewHashIndex {
    pub cols: Vec<usize>,
    pub map: ViewHashMap,
}

impl ViewHashIndex {
    #[inline]
    fn is_built(&self) -> bool {
        !matches!(self.map, ViewHashMap::Counting(_))
    }

    /// Returns a shared single-flight `ViewHashIndex` for large immutable cross-chunk `HeldView`s,
    /// falling back to a cone-local build for tiny (< 1024 rows) or dead/custom-ids views.
    fn get_or_build(rel: &HeldRel, view: &HeldView, key_cols: &[usize]) -> Self {
        let len = view.src.len();
        if rel.ndead != 0 || len < 128 || (view.ids.is_some() && view.eqs.is_empty()) {
            return Self::build(rel, view, key_cols);
        }
        let rev = view.src.revision().unwrap_or(0);
        let weak_src = Arc::downgrade(&view.src);
        let shared_cache = crate::ukl_cone::UklConeCache::shared();
        let cell = {
            let mut cache = shared_cache.view_hash.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            cache.retain(|s| s.src.strong_count() > 0);
            let hit = cache.iter().find(|s| {
                s.len == len
                    && s.view_cols.as_slice() == view.cols.as_slice()
                    && s.eqs.as_slice() == view.eqs.as_slice()
                    && s.key_cols.as_slice() == key_cols
                    && if rev != 0 {
                        s.rev == rev
                    } else {
                        s.rev == 0 && std::sync::Weak::ptr_eq(&s.src, &weak_src)
                    }
            });
            if let Some(s) = hit {
                Arc::clone(&s.cell)
            } else {
                if cache.len() >= 64 {
                    cache.remove(0);
                }
                let cell = Arc::new(std::sync::OnceLock::new());
                cache.push(SharedViewHashSlot {
                    src: weak_src,
                    rev,
                    len,
                    view_cols: view.cols.iter().copied().collect(),
                    eqs: view.eqs.clone(),
                    key_cols: key_cols.to_vec(),
                    cell: Arc::clone(&cell),
                });
                cell
            }
        };
        let shared = cell.get_or_init(|| Arc::new(Self::build(rel, view, key_cols).map));
        ViewHashIndex { cols: key_cols.to_vec(), map: ViewHashMap::Shared(Arc::clone(shared)) }
    }

    /// Returns a shared single-flight whole-source single-column hash index (`src_col -> src_row: u32`) for large
    /// unindexed `HeldView` sources scanned with constant filters (`view.eqs` or `consts`, e.g. `op(n, "=")` across
    /// dozens of rules), avoiding repeated O(N) `for_rows_in` scans on every rule.
    fn get_or_build_src_col(src: &Arc<dyn VtabSource>, src_col: usize) -> Option<Arc<ViewHashMap>> {
        let len = src.len();
        if !(1024..=2_000_000).contains(&len) {
            return None;
        }
        let rev = src.revision().unwrap_or(0);
        let weak_src = Arc::downgrade(src);
        let shared_cache = crate::ukl_cone::UklConeCache::shared();
        let cell = {
            let mut cache = shared_cache.view_hash.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            cache.retain(|s| s.src.strong_count() > 0);
            let hit = cache.iter().find(|s| {
                s.len == len
                    && s.view_cols.as_slice() == [src_col]
                    && s.eqs.is_empty()
                    && s.key_cols.as_slice() == [0]
                    && if rev != 0 {
                        s.rev == rev
                    } else {
                        s.rev == 0 && std::sync::Weak::ptr_eq(&s.src, &weak_src)
                    }
            });
            if let Some(s) = hit {
                Arc::clone(&s.cell)
            } else {
                // 2-competitive: register on the 1st unindexed scan and let it run `for_rows_in` directly;
                // build & share the hash map on the 2nd+ scan so one-shot scans never pay build cost.
                if cache.len() >= 64 {
                    cache.remove(0);
                }
                cache.push(SharedViewHashSlot {
                    src: weak_src,
                    rev,
                    len,
                    view_cols: vec![src_col],
                    eqs: Vec::new(),
                    key_cols: vec![0],
                    cell: Arc::new(std::sync::OnceLock::new()),
                });
                return None;
            }
        };
        let shared = cell.get_or_init(|| {
            let mut m: FastMap<i64, u64> = FastMap::with_capacity_and_hasher(64, MixBuildHasher);
            let mut chain = FlatChain::with_capacity(len);
            src.for_rows_in(0..len, &[src_col], &mut |r, vals| {
                let e = m.entry(vals[0]).or_insert(u64::MAX);
                chain.push(e, r as u32);
                true
            });
            Arc::new(ViewHashMap::One(m, chain))
        });
        Some(Arc::clone(shared))
    }

    /// Builds a hash index mapping `key_cols` values to **`src_row: u32`** (source row indices, already filtered by
    /// `is_dead` and `view.eqs`). Uses `for_rows` on whole/unindexed views so documents are walked once instead of
    /// point-read row by row, and avoids forcing `view.ids()` when `eqs` has no indexed column.
    fn build(rel: &HeldRel, view: &HeldView, key_cols: &[usize]) -> Self {
        let nk = key_cols.len();
        let src_cols: Vec<usize> = key_cols.iter().map(|&c| view.cols[c]).collect();
        let direct_whole = rel.ndead == 0 && view.ids.is_none();
        let direct_unindexed_eq = rel.ndead == 0
            && !view.eqs.is_empty()
            && view.ids.as_ref().and_then(|c| c.get()).is_none()
            && !view.eqs.iter().any(|&(c, _)| view.src.indexed(c));

        macro_rules! build_map {
            ($insert:expr) => {{
                if direct_whole {
                    view.src.for_rows_in(0..view.src.len(), &src_cols, &mut |r, vals| {
                        $insert(vals, r as u32);
                        true
                    });
                } else if direct_unindexed_eq {
                    let mut all_cols = src_cols.clone();
                    for &(ec, _) in &view.eqs {
                        all_cols.push(ec);
                    }
                    view.src.for_rows_in(0..view.src.len(), &all_cols, &mut |r, vals| {
                        if view.eqs.iter().enumerate().all(|(j, &(_, ev))| vals[nk + j] == ev) {
                            $insert(&vals[..nk], r as u32);
                        }
                        true
                    });
                } else {
                    let mut row = vec![0i64; nk];
                    let mut memo = NO_MEMO;
                    let ids_opt = view.ids();
                    let count = ids_opt.map_or_else(|| view.src.len(), |ids| ids.len());
                    for idx in 0..count {
                        if is_dead(rel, idx as u32) {
                            continue;
                        }
                        let src_row = ids_opt.map_or(idx, |ids| ids[idx] as usize);
                        view.src.row_at_memo(src_row, &src_cols, &mut row, &mut memo);
                        $insert(&row, src_row as u32);
                    }
                }
            }};
        }

        let map = match nk {
            1 => {
                let mut m: FastMap<i64, u64> = FastMap::default();
                let mut chain = FlatChain::new();
                build_map!(|vals: &[i64], sr: u32| {
                    let e = m.entry(vals[0]).or_insert(u64::MAX);
                    chain.push(e, sr);
                });
                ViewHashMap::One(m, chain)
            }
            2 => {
                let mut m: FastMap<[i64; 2], u64> = FastMap::default();
                let mut chain = FlatChain::new();
                build_map!(|vals: &[i64], sr: u32| {
                    let e = m.entry([vals[0], vals[1]]).or_insert(u64::MAX);
                    chain.push(e, sr);
                });
                ViewHashMap::Two(m, chain)
            }
            _ => {
                let mut m: FastMap<Vec<i64>, u64> = FastMap::default();
                let mut chain = FlatChain::new();
                build_map!(|vals: &[i64], sr: u32| {
                    let e = m.entry(vals.to_vec()).or_insert(u64::MAX);
                    chain.push(e, sr);
                });
                ViewHashMap::Many(m, chain)
            }
        };
        ViewHashIndex { cols: key_cols.to_vec(), map }
    }

    #[inline]
    fn probe(&self, key_vals: &[i64], matches: &mut Vec<u32>) {
        self.map.probe(key_vals, matches);
    }
}

/// Maximum single-key candidate fanout before a multi-key probe on a non-`made_on_lookup` `HeldView`
/// switches from lead-index scan to `ViewHashIndex` / shared block index.
/// Scales with `view_len` so large syntax views (~100K rows like `child` / `field` / `op_at`) do not materialize
/// a multi-MB full-view hash index on the first AST node with >8 children, while genuine hub keys (high fraction
/// of the view or >4096 rows) still promote immediately and repeated medium-fanout probes promote 2-competitively
/// via `note_rejected_view`.
#[inline]
fn skew_max_cands(view_len: usize) -> usize {
    (view_len / 16).clamp(8, 4096)
}

/// 2-competitive online switch: tracks rejected candidates from filtered index lookups and promotes to a
/// `ViewHashIndex` once cumulative wasted reads exceed one pass over the view, eliminating O(N²) blowups.
#[inline]
fn note_rejected_view(
    rel: &HeldRel,
    view: &HeldView,
    view_indexes: &mut Vec<ViewHashIndex>,
    key_cols: &[usize],
    rejected: usize,
) {
    if rejected < 8 {
        return;
    }
    let view_len = view.src.len();
    if view_len > 2_000_000 {
        return;
    }
    let threshold = view_len.max(4096);
    let pos = if let Some(pos) = view_indexes.iter().position(|vi| vi.cols == key_cols) {
        pos
    } else {
        view_indexes.push(ViewHashIndex { cols: key_cols.to_vec(), map: ViewHashMap::Counting(0) });
        view_indexes.len() - 1
    };
    if let ViewHashMap::Counting(total) = &mut view_indexes[pos].map {
        *total = total.saturating_add(rejected);
        if *total >= threshold {
            view_indexes[pos] = ViewHashIndex::get_or_build(rel, view, key_cols);
        }
    }
}

/// Creates per-input `ProbeCursor`s sharing one `NodeMemo` cell across the cone so consecutive probes of the same
/// node id (`kind`, `field`, `within`, etc.) reuse the granule/tape search result.
fn init_view_cursors(n: usize) -> Vec<ProbeCursor> {
    let shared_node = std::rc::Rc::new(std::cell::Cell::new(NodeMemo::default()));
    (0..n)
        .map(|_| ProbeCursor { node: Some(std::rc::Rc::clone(&shared_node)), ..ProbeCursor::default() })
        .collect()
}

/// C-ABI-visible runtime context passed to whole-cone JIT kernels (`ConeJitFn`) and owned by the generic chunk runner.
#[repr(C)]
pub struct ConeRuntimeCtx<'a, R: RunAt + ?Sized> {
    pub plan: &'a ConePlan,
    pub at: &'a mut R,
    pub inputs: Vec<Arc<HeldRel>>,
    /// Cached `Arc<LocalOrder>` handles per input (backed by `HeldRel::shared_orders` across chunks/cones).
    pub input_orders: Vec<Vec<Arc<LocalOrder>>>,
    /// Lazy per-input `lying`-run fence arrays (`FENCE = 64` stride over each run's leading column) for fast binary search.
    pub input_lying_fences: Vec<Vec<Vec<i64>>>,
    /// Lazy per-input hash indexes for unindexed `HeldView` inputs (and 2-competitive online promotion).
    pub input_view_indexes: Vec<Vec<ViewHashIndex>>,
    /// Persistent per-input `ProbeCursor`s for `HeldView` `test_at` / `lookup_read_at` probes (sharing a `NodeMemo`).
    pub input_view_cursors: Vec<ProbeCursor>,
    pub locals: LocalRels,
    /// True while executing the semi-naive step loop of a `ConeStage::Recursive` stage: `HeadFull` / `HeadDelta`
    /// reads stay pinned to `loc.round_start` so mid-round emits never trigger repeated full re-sorts.
    pub in_recursive: bool,
    /// Borrowed pre-compiled fused Tier 1 step-run table (empty when no step JIT is installed).
    pub step_runs: &'a [Vec<Option<(usize, StepJitFn, *mut u8)>>],
    /// Optional row-id window restricting root `Scan`s for morsel / hybrid CPU+GPU execution (`ScanWindow::ALL` = full).
    pub scan_window: ScanWindow,
    /// Reusable per-chunk scratch `Vec<u32>` / `Vec<i64>` pools so probe joins and semi/anti steps avoid per-chunk malloc churn.
    u32_pool: Vec<Vec<u32>>,
    i64_pool: Vec<Vec<i64>>,
    /// Cached `ViewProbePlan`s per `[pipeline][op_idx]` so `HeldView` probes/semi/anti avoid per-chunk planning & retain `block_index`.
    view_probe_plans: Vec<Vec<Option<ViewProbePlan>>>,
    /// Cell-aware `@doc(n)` resolver for dense cell node IDs (`< 1 << 32`, decision 0724 §9).
    cell_doc: Option<Arc<dyn Fn(i64) -> (i64, i64, i64) + Send + Sync>>,
    /// Upper bound on document keys present in dense cells (`None` when the run has no dense cells).
    cell_max_doc: Option<i64>,
    /// Single-entry `(lo, hi, doc_key)` range cache for `cell_doc` across consecutive lanes & chunks.
    cell_doc_cache: (i64, i64, i64),
}

impl<'a, R: RunAt + ?Sized> ConeRuntimeCtx<'a, R> {
    #[inline]
    fn take_u32(&mut self) -> Vec<u32> {
        let mut v = self.u32_pool.pop().unwrap_or_default();
        v.clear();
        v
    }

    #[inline]
    fn put_u32(&mut self, mut v: Vec<u32>) {
        if v.capacity() > 0 && self.u32_pool.len() < 16 {
            v.clear();
            self.u32_pool.push(v);
        }
    }

    #[inline]
    fn take_i64(&mut self) -> Vec<i64> {
        let mut v = self.i64_pool.pop().unwrap_or_default();
        v.clear();
        v
    }

    #[inline]
    fn put_i64(&mut self, mut v: Vec<i64>) {
        if v.capacity() > 0 && self.i64_pool.len() < 16 {
            v.clear();
            self.i64_pool.push(v);
        }
    }

    #[inline]
    #[allow(clippy::too_many_arguments)]
    fn take_view_probe_plan(
        &mut self,
        pi: usize,
        op_idx: usize,
        rel: &HeldRel,
        view: &HeldView,
        key_cols: &[usize],
        binds: &[(usize, usize)],
        tests: &[(usize, usize)],
        range: Option<RangePlan>,
    ) -> ViewProbePlan {
        if let Some(slot) = self.view_probe_plans.get_mut(pi).and_then(|v| v.get_mut(op_idx))
            && let Some(plan) = slot.take()
        {
            return plan;
        }
        ViewProbePlan::new(rel, view, key_cols, binds, tests, range)
    }

    #[inline]
    fn put_view_probe_plan(&mut self, pi: usize, op_idx: usize, plan: ViewProbePlan) {
        if self.view_probe_plans.is_empty() {
            self.view_probe_plans.resize_with(self.plan.pipelines.len(), Vec::new);
        }
        let ops = &mut self.view_probe_plans[pi];
        if ops.is_empty() {
            ops.resize_with(self.plan.pipelines[pi].ops.len(), || None);
        }
        ops[op_idx] = Some(plan);
    }

    pub fn new(plan: &'a ConePlan, at: &'a mut R) -> anyhow::Result<Self> {
        let mut inputs = Vec::with_capacity(plan.inputs.len());
        for s in &plan.inputs {
            let rel = at.held(s).map_err(|e| anyhow::anyhow!("cone {}: bind {s:?}: {e}", plan.name))?;
            inputs.push(rel);
        }
        let input_orders = vec![Vec::new(); inputs.len()];
        let input_lying_fences = vec![Vec::new(); inputs.len()];
        let input_view_indexes = (0..inputs.len()).map(|_| Vec::new()).collect();
        let input_view_cursors = init_view_cursors(inputs.len());
        let locals = LocalRels::for_heads(&plan.heads, &plan.first_orders, &plan.producer_writes);
        let cell_doc = at.cell_doc();
        let cell_max_doc = at.cell_max_doc();
        Ok(ConeRuntimeCtx {
            plan,
            at,
            inputs,
            input_orders,
            input_lying_fences,
            input_view_indexes,
            input_view_cursors,
            locals,
            in_recursive: false,
            step_runs: &[],
            scan_window: ScanWindow::ALL,
            u32_pool: Vec::new(),
            i64_pool: Vec::new(),
            view_probe_plans: Vec::new(),
            cell_doc,
            cell_max_doc,
            cell_doc_cache: (i64::MAX, i64::MIN, -1),
        })
    }
}

/// Runs `plan` restricted to root scan `window` without publishing exits, returning the populated `LocalRels`.
/// Used by multi-window CPU morsels and hybrid simultaneous CPU+GPU execution over shared `Facts` blocks.
pub fn run_cone_windowed<R: RunAt + ?Sized>(
    plan: &ConePlan,
    at: &mut R,
    jit: &dyn JitRegistry,
    window: ScanWindow,
) -> anyhow::Result<LocalRels> {
    let mut state = ConeState::new(plan);
    run_cone_state_inner(plan, &mut state, at, jit, window, false)?;
    Ok(state.locals)
}

/// Runs only the specified acyclic `roots` of `plan` without publishing exits, returning the populated `LocalRels`.
/// Used by multi-root hybrid `GpuConeWave` execution to run CPU-assigned roots concurrently with a GPU wave pass.
pub(crate) fn run_cone_roots<R: RunAt + ?Sized>(
    plan: &ConePlan,
    roots: &[usize],
    at: &mut R,
    jit: &dyn JitRegistry,
) -> anyhow::Result<LocalRels> {
    let mut inputs = Vec::with_capacity(plan.inputs.len());
    for s in &plan.inputs {
        inputs.push(at.held(s).map_err(|e| anyhow::anyhow!("cone {}: bind {s:?}: {e}", plan.name))?);
    }
    let est_scan_rows: usize = roots
        .iter()
        .map(|&pi| match plan.pipelines[pi].ops.first() {
            Some(OpPlan::Scan { src: ScanSrc::Input(i), .. }) => inputs[*i].n,
            _ => 0,
        })
        .fold(0usize, usize::saturating_add);
    let cell_doc = at.cell_doc();
    let cell_max_doc = at.cell_max_doc();
    let mut state = ConeState::new(plan);
    state.ensure_step_jit(plan, jit, &inputs, est_scan_rows, cell_max_doc);
    let (width_cap, width_cut) = at.width_limits();
    let mut locals = LocalRels::for_heads(&plan.heads, &plan.first_orders, &plan.producer_writes);
    locals.set_row_cap_all(width_cap);
    let mut cap_reported: Vec<String> = Vec::new();
    let mut ctx = ConeRuntimeCtx {
        plan,
        at,
        inputs,
        input_orders: vec![Vec::new(); plan.inputs.len()],
        input_lying_fences: vec![Vec::new(); plan.inputs.len()],
        input_view_indexes: (0..plan.inputs.len()).map(|_| Vec::new()).collect(),
        input_view_cursors: init_view_cursors(plan.inputs.len()),
        locals,
        in_recursive: false,
        step_runs: &state.step_runs,
        scan_window: ScanWindow::ALL,
        u32_pool: Vec::new(),
        i64_pool: Vec::new(),
        view_probe_plans: Vec::new(),
        cell_doc,
        cell_max_doc,
        cell_doc_cache: (i64::MAX, i64::MIN, -1),
    };
    for &pi in roots {
        run_root_pipeline(&mut ctx, pi, jit)?;
        check_width_caps(&mut ctx, width_cap, width_cut, &mut cap_reported)?;
    }
    Ok(ctx.locals)
}

/// Executes an acyclic single-stage `ConePlan` by partitioning its root input scan `[0..N)` into `morsels` disjoint
/// `ScanWindow`s over shared `Facts` blocks, merging the per-window `LocalRels` zero-copy, and publishing exits.
/// Falls back seamlessly to `run_cone` for recursive, multi-stage, gated, or tiny cones.
pub fn run_cone_morsels<R: RunAt + ?Sized>(
    plan: &ConePlan,
    at: &mut R,
    jit: &dyn JitRegistry,
    morsels: usize,
) -> anyhow::Result<()> {
    let t0 = Instant::now();
    if morsels <= 1 || plan.stages.len() != 1 || !plan.gates.is_empty() || !plan.requests.is_empty() {
        return run_cone(plan, at, jit);
    }
    let ConeStage::Acyclic { roots } = &plan.stages[0] else {
        return run_cone(plan, at, jit);
    };
    if roots.len() != 1 {
        return run_cone(plan, at, jit);
    }
    let root_pi = roots[0];
    let Some(OpPlan::Scan { src: ScanSrc::Input(inp_idx), .. }) = plan.pipelines[root_pi].ops.first() else {
        return run_cone(plan, at, jit);
    };
    let rel = at.held(&plan.inputs[*inp_idx]).map_err(|e| anyhow::anyhow!("cone {}: bind: {e}", plan.name))?;
    if rel.view.is_some() || rel.n < morsels * CHUNK {
        return run_cone(plan, at, jit);
    }
    let total = rel.n as u32;
    let stride = total.div_ceil(morsels as u32);
    let (cap, cut) = at.width_limits();
    let mut merged = LocalRels::for_heads(&plan.heads, &plan.first_orders, &plan.producer_writes);
    merged.set_row_cap_all(cap);

    let mut state = ConeState::new(plan);
    let mut reported: Vec<String> = Vec::new();
    for m in 0..morsels {
        let lo = (m as u32).saturating_mul(stride);
        if lo >= total {
            break;
        }
        let hi = lo.saturating_add(stride).min(total);
        // Reset per-morsel working state while keeping compiled Tier 1 / Tier 2 JIT kernels warm!
        state.locals = LocalRels::for_heads(&plan.heads, &plan.first_orders, &plan.producer_writes);
        state.stage_idx = 0;
        state.seeded = false;
        run_cone_state_inner(plan, &mut state, at, jit, ScanWindow { lo, hi }, false)?;
        for h in 0..plan.heads.len() {
            if let (Some(dst), Some(src)) = (merged.get_mut(h), state.locals.get(h)) {
                dst.merge_from(src);
            }
        }
        for tbl in merged.capped_heads() {
            if !reported.contains(&tbl) {
                reported.push(tbl.clone());
                at.on_width_cap(&tbl, cap, cut)?;
            }
        }
    }
    let mut rows = 0u64;
    for (h, info) in plan.heads.iter().enumerate() {
        if info.role == HeadRole::Exit {
            if let Some(held) = merged.take_exit(h) {
                rows += held.n as u64;
                at.publish_exit(h, held)?;
            }
        }
    }
    let ns = t0.elapsed().as_nanos() as u64;
    at.count().exec(&plan.name, plan.pipelines.len() as u64, 1, rows, ns);
    Ok(())
}

/// Runs `plan` over `at`, consulting `jit` for whole-cone and per-step native kernels.
pub fn run_cone<R: RunAt + ?Sized>(plan: &ConePlan, at: &mut R, jit: &dyn JitRegistry) -> anyhow::Result<()> {
    let mut state = ConeState::new(plan);
    match run_cone_state(plan, &mut state, at, jit)? {
        Ran::Done => Ok(()),
        Ran::Asking(_) => Err(anyhow::anyhow!("cone {} suspended on requests in synchronous run_cone", plan.name)),
        Ran::Declined | Ran::Waiting => Ok(()),
    }
}

/// Resumable driver for `PreparedCone::run`: executes stages of `plan` using persistent `state`, suspending with
/// `Ran::Asking(tickets)` whenever a request relation gains new rows, and publishing exits when complete.
pub fn run_cone_state<R: RunAt + ?Sized>(
    plan: &ConePlan,
    state: &mut ConeState,
    at: &mut R,
    jit: &dyn JitRegistry,
) -> anyhow::Result<Ran> {
    run_cone_state_inner(plan, state, at, jit, ScanWindow::ALL, true)
}

fn check_width_caps<R: RunAt + ?Sized>(
    ctx: &mut ConeRuntimeCtx<'_, R>,
    cap: usize,
    cut: bool,
    reported: &mut Vec<String>,
) -> anyhow::Result<()> {
    for tbl in ctx.locals.capped_heads() {
        if !reported.contains(&tbl) {
            reported.push(tbl.clone());
            ctx.at.on_width_cap(&tbl, cap, cut)?;
        }
    }
    Ok(())
}

fn run_cone_state_inner<R: RunAt + ?Sized>(
    plan: &ConePlan,
    state: &mut ConeState,
    at: &mut R,
    jit: &dyn JitRegistry,
    scan_window: ScanWindow,
    publish: bool,
) -> anyhow::Result<Ran> {
    let t0 = Instant::now();
    let mut inputs = Vec::with_capacity(plan.inputs.len());
    for s in &plan.inputs {
        let rel = at.held(s).map_err(|e| anyhow::anyhow!("cone {}: bind {s:?}: {e}", plan.name))?;
        inputs.push(rel);
    }
    let est_scan_rows: usize = plan
        .pipelines
        .iter()
        .map(|p| match p.ops.first() {
            Some(OpPlan::Scan { src: ScanSrc::Input(i), .. }) => inputs[*i].n,
            Some(OpPlan::Scan { src: ScanSrc::HeadFull(h), .. }) => state.locals.get(*h).map_or(0, |l| l.len() as usize),
            _ => 0,
        })
        .fold(0usize, usize::saturating_add);
    let input_orders = vec![Vec::new(); inputs.len()];
    let input_lying_fences = vec![Vec::new(); inputs.len()];
    let input_view_indexes = (0..inputs.len()).map(|_| Vec::new()).collect();
    let input_view_cursors = init_view_cursors(inputs.len());
    let (width_cap, width_cut) = at.width_limits();
    let mut locals = std::mem::replace(&mut state.locals, LocalRels::for_heads(&[], &[], &[]));
    locals.set_row_cap_all(width_cap);
    let mut cap_reported: Vec<String> = Vec::new();

    let cell_doc = at.cell_doc();
    let cell_max_doc = at.cell_max_doc();
    let cell_blocks_jit = cell_max_doc.is_some_and(|m| plan_needs_cell_doc(plan, m));

    // Whole-cone JIT fast path (only when fresh, no gates/requests). Check eligibility (`!prefer_aot && all_stored`)
    // BEFORE invoking Cranelift so AOT-preferred, `HeldView`-scanning, or tiny strata never waste compile time.
    if !cell_blocks_jit && state.stage_idx == 0 && !state.seeded && plan.gates.is_empty() && plan.requests.is_empty() {
        // 1) Custom pre-registered `cone_kernel` (takes `*mut ConeRuntimeCtx`).
        if let Some((cone_fn, _jctx)) = jit.cone_kernel(plan.digest) {
            let mut ctx = ConeRuntimeCtx {
                plan,
                at,
                inputs,
                input_orders,
                input_lying_fences,
                input_view_indexes,
                input_view_cursors,
                locals,
                in_recursive: false,
                step_runs: &[],
                scan_window,
                u32_pool: Vec::new(),
                i64_pool: Vec::new(),
                view_probe_plans: Vec::new(),
                cell_doc: cell_doc.clone(),
                cell_max_doc,
                cell_doc_cache: (i64::MAX, i64::MIN, -1),
            };
            let rc = unsafe { cone_fn((&mut ctx as *mut ConeRuntimeCtx<'_, R>).cast::<u8>()) };
            if rc != 0 {
                state.locals = ctx.locals;
                return Err(anyhow::anyhow!("cone JIT kernel {} failed with status {rc}", plan.name));
            }
            if let Err(e) = check_width_caps(&mut ctx, width_cap, width_cut, &mut cap_reported) {
                state.locals = ctx.locals;
                return Err(e);
            }
            let res = if publish { finish_exits(&mut ctx, 1, t0) } else { Ok(()) };
            state.locals = ctx.locals;
            res?;
            return Ok(Ran::Done);
        }
        // 2) Cranelift Tier 2 `compile_cone` (takes `*mut JitConeVtable`) when all scanned root inputs are stored rows.
        //    When AOT `BUILT` is enabled, keep cones whose active pipelines ALL match a compiled `BUILT` chain on
        //    monomorphic AOT; any cone missing a `BUILT` chain proceeds to Cranelift Tier 2 JIT instead of falling back
        //    to the generic interpreter!
        let active_count = plan.pipelines.iter().filter(|p| !p.ops.is_empty()).count();
        let prefer_aot = crate::aot::is_enabled() && crate::aot::cone_matches_built(plan, &inputs);
        let all_stored = !prefer_aot
            && active_count > 0
            && plan.pipelines.iter().filter(|p| !p.ops.is_empty()).all(|p| match p.ops.first() {
                Some(OpPlan::Scan { src: ScanSrc::Input(i), .. }) => {
                    let rel = &inputs[*i];
                    rel.view.is_none() && rel.k > 0
                }
                Some(OpPlan::Scan { src: ScanSrc::HeadFull(h), .. }) => {
                    locals.get(*h).is_none_or(|l| l.k > 0)
                }
                Some(OpPlan::Scan { src: ScanSrc::Streamed, .. }) => true,
                _ => false,
            });
        if all_stored
            && let Some(cone_fn) = state.ensure_cone_jit(plan, jit, est_scan_rows)
        {
            let mut ctx = ConeRuntimeCtx {
                plan,
                at,
                inputs,
                input_orders,
                input_lying_fences,
                input_view_indexes,
                input_view_cursors,
                locals,
                in_recursive: false,
                step_runs: &[],
                scan_window,
                u32_pool: Vec::new(),
                i64_pool: Vec::new(),
                view_probe_plans: Vec::new(),
                cell_doc: cell_doc.clone(),
                cell_max_doc,
                cell_doc_cache: (i64::MAX, i64::MIN, -1),
            };
            let max_slots = plan.pipelines.iter().map(|p| p.nslots).max().unwrap_or(1).max(1);
            let mut chunk_buf = ChunkBuf::new(max_slots);
            let mut vtable = JitConeVtable {
                ctx: (&mut ctx as *mut ConeRuntimeCtx<'_, R>).cast::<u8>(),
                chunk: chunk_buf.as_chunk_mut() as *mut FlatChunk,
                scan_next: jit_scan_next::<R>,
                semi_anti: jit_semi_anti::<R>,
                probe_expand: jit_probe_expand::<R>,
                emit_head: jit_emit_head::<R>,
                advance_all: jit_advance_all::<R>,
                tape_handle: jit_tape_handle::<R>,
                tape_expand: jit_tape_expand::<R>,
                ast_match: jit_ast_match::<R>,
            };
            let rc = unsafe { cone_fn((&mut vtable as *mut JitConeVtable).cast::<u8>()) };
            if rc != 0 {
                state.locals = ctx.locals;
                return Err(anyhow::anyhow!("compiled cone JIT {} failed with status {rc}", plan.name));
            }
            if let Err(e) = check_width_caps(&mut ctx, width_cap, width_cut, &mut cap_reported) {
                state.locals = ctx.locals;
                return Err(e);
            }
            let res = if publish { finish_exits(&mut ctx, plan.stages.len() as u64, t0) } else { Ok(()) };
            state.locals = ctx.locals;
            res?;
            return Ok(Ran::Done);
        }
    }

    // Falling through to the stage loop: lazily resolve Tier 1 fused step-run kernels only now (gated by `min_rows`).
    state.ensure_step_jit(plan, jit, &inputs, est_scan_rows, cell_max_doc);
    let step_runs_ref: &[Vec<Option<(usize, StepJitFn, *mut u8)>>] = &state.step_runs;
    let mut ctx = ConeRuntimeCtx {
        plan,
        at,
        inputs,
        input_orders,
        input_lying_fences,
        input_view_indexes,
        input_view_cursors,
        locals,
        in_recursive: false,
        step_runs: step_runs_ref,
        scan_window,
        u32_pool: Vec::new(),
        i64_pool: Vec::new(),
        view_probe_plans: Vec::new(),
        cell_doc,
        cell_max_doc,
        cell_doc_cache: (i64::MAX, i64::MIN, -1),
    };

    while state.stage_idx < plan.stages.len() {
        match &plan.stages[state.stage_idx] {
            ConeStage::Acyclic { roots } => {
                state.total_rounds += 1;
                for &pi in roots {
                    if let Err(e) = run_root_pipeline(&mut ctx, pi, jit) {
                        state.locals = ctx.locals;
                        return Err(e);
                    }
                    if let Err(e) = check_width_caps(&mut ctx, width_cap, width_cut, &mut cap_reported) {
                        state.locals = ctx.locals;
                        return Err(e);
                    }
                }
                let _ = ctx.locals.advance_all();
                state.stage_idx += 1;
            }
            ConeStage::Recursive { heads, seeds, steps } => {
                if !state.seeded {
                    state.total_rounds += 1;
                    for &pi in seeds {
                        if let Err(e) = run_root_pipeline(&mut ctx, pi, jit) {
                            state.locals = ctx.locals;
                            return Err(e);
                        }
                        if let Err(e) = check_width_caps(&mut ctx, width_cap, width_cut, &mut cap_reported) {
                            state.locals = ctx.locals;
                            return Err(e);
                        }
                    }
                    for &h in heads {
                        if let Some(loc) = ctx.locals.get_mut(h) {
                            let _ = loc.advance_round_lazy();
                        }
                    }
                    state.seeded = true;
                    // Check if seeds produced any request rows to post before proceeding.
                    if let Some(tickets) = check_requests(&mut ctx, &mut state.posted_upto)? {
                        state.locals = ctx.locals;
                        return Ok(Ran::Asking(tickets));
                    }
                    let _ = drain_answers(&mut ctx, heads);
                } else {
                    // Resuming after `Ran::Asking`: inject any arrived answers for SCC-internal heads.
                    let _ = drain_answers(&mut ctx, heads);
                }

                ctx.in_recursive = true;
                loop {
                    let mut ran_any = false;
                    let any_delta = heads.iter().any(|&h| ctx.locals.get(h).is_some_and(|l| l.delta.1 > l.delta.0));
                    if any_delta {
                        state.total_rounds += 1;
                        for &pi in steps {
                            let head = plan.pipelines[pi].head;
                            // Hold back pipelines gated by an unfired gate (`gate.after`).
                            let blocked = plan.gates.iter().enumerate().any(|(gi, g)| !state.gates_fired[gi] && g.after.contains(&head));
                            if blocked {
                                continue;
                            }
                            if let Err(e) = run_root_pipeline(&mut ctx, pi, jit) {
                                ctx.in_recursive = false;
                                state.locals = ctx.locals;
                                return Err(e);
                            }
                            if let Err(e) = check_width_caps(&mut ctx, width_cap, width_cut, &mut cap_reported) {
                                state.locals = ctx.locals;
                                return Err(e);
                            }
                            ran_any = true;
                        }
                    }

                    let mut grew = false;
                    for &h in heads {
                        if let Some(loc) = ctx.locals.get_mut(h) {
                            if loc.advance_round_lazy() {
                                grew = true;
                            }
                        }
                    }

                    // Check request heads for newly produced rows.
                    if let Some(tickets) = check_requests(&mut ctx, &mut state.posted_upto)? {
                        ctx.in_recursive = false;
                        state.locals = ctx.locals;
                        return Ok(Ran::Asking(tickets));
                    }
                    if drain_answers(&mut ctx, heads) {
                        grew = true;
                    }

                    // If no delta grew, check whether any unfired gate whose `quiet` relations are quiet can fire now.
                    if !grew {
                        let mut gate_fired = false;
                        for (gi, g) in plan.gates.iter().enumerate() {
                            if state.gates_fired[gi] {
                                continue;
                            }
                            let quiet_done = g.quiet.iter().all(|&q| ctx.locals.get(q).is_none_or(|l| l.delta.0 == l.delta.1));
                            if quiet_done {
                                state.gates_fired[gi] = true;
                                gate_fired = true;
                                // Copy rows from `g.src` into `g.done` (if present) so `g.after` rules see them.
                                if let Some(src_h) = g.src {
                                    let rows_to_copy: Vec<Vec<i64>> = ctx
                                        .locals
                                        .get(src_h)
                                        .map(|s| {
                                            (0..s.len())
                                                .filter(|&id| !s.is_dead(id))
                                                .map(|id| (0..s.k).map(|c| s.get(id, c)).collect())
                                                .collect()
                                        })
                                        .unwrap_or_default();
                                    if let Some(done_loc) = ctx.locals.get_mut(g.done) {
                                        for row in rows_to_copy {
                                            done_loc.push_unique(&row);
                                        }
                                        let _ = done_loc.advance_round_lazy();
                                    }
                                }
                                // Run `after` rules now that this gate opened!
                                state.total_rounds += 1;
                                for &pi in steps {
                                    if g.after.contains(&plan.pipelines[pi].head) {
                                        if let Err(e) = run_root_pipeline(&mut ctx, pi, jit) {
                                            ctx.in_recursive = false;
                                            state.locals = ctx.locals;
                                            return Err(e);
                                        }
                                    }
                                }
                                for &h in heads {
                                    if let Some(loc) = ctx.locals.get_mut(h) {
                                        if loc.advance_round_lazy() {
                                            grew = true;
                                        }
                                    }
                                }
                            }
                        }
                        if !grew && (!gate_fired || !ran_any) {
                            break;
                        }
                    }
                }
                ctx.in_recursive = false;
                state.stage_idx += 1;
                state.seeded = false;
            }
        }
    }

    let res = if publish { finish_exits(&mut ctx, state.total_rounds, t0) } else { Ok(()) };
    state.locals = ctx.locals;
    res?;
    Ok(Ran::Done)
}

fn check_requests<R: RunAt + ?Sized>(
    ctx: &mut ConeRuntimeCtx<'_, R>,
    posted_upto: &mut [u32],
) -> anyhow::Result<Option<rerail_blocks::vector::Vector<u64>>> {
    let mut tickets = rerail_blocks::vector::Vector::new();
    for (ri, req) in ctx.plan.requests.iter().enumerate() {
        let cur_n = ctx.locals.get(req.rel).map_or(0, LocalRel::len);
        if cur_n > posted_upto[ri] {
            posted_upto[ri] = cur_n;
            if let Some(loc) = ctx.locals.get(req.rel) {
                let more = ctx.at.post_requests(req.rel, loc)?;
                for t in more {
                    tickets.push(t);
                }
            }
        }
    }
    Ok((!tickets.is_empty()).then_some(tickets))
}

fn drain_answers<R: RunAt + ?Sized>(ctx: &mut ConeRuntimeCtx<'_, R>, heads: &[usize]) -> bool {
    let mut any = false;
    for &h in heads {
        let name = ctx.plan.heads[h].name.clone();
        let rows = ctx.at.take_answers(&name);
        if !rows.is_empty() {
            if let Some(loc) = ctx.locals.get_mut(h) {
                for r in rows {
                    if loc.push_unique(&r).is_some() {
                        any = true;
                    }
                }
                let _ = loc.advance_round_lazy();
            }
        }
    }
    any
}

fn finish_exits<R: RunAt + ?Sized>(ctx: &mut ConeRuntimeCtx<'_, R>, rounds: u64, t0: Instant) -> anyhow::Result<()> {
    let mut rows = 0u64;
    for (h, info) in ctx.plan.heads.iter().enumerate() {
        if info.role == HeadRole::Exit {
            if let Some(held) = ctx.locals.take_exit(h) {
                rows += held.n as u64;
                ctx.at.publish_exit(h, held)?;
            }
        }
    }
    let ns = t0.elapsed().as_nanos() as u64;
    ctx.at.count().exec(&ctx.plan.name, ctx.plan.pipelines.len() as u64, rounds, rows, ns);
    Ok(())
}

/// Runs a root pipeline (starts with `OpPlan::Scan` reading an input or head relation, or a 0-atom constant rule).
fn run_root_pipeline<R: RunAt + ?Sized>(ctx: &mut ConeRuntimeCtx<'_, R>, pi: usize, jit: &dyn JitRegistry) -> anyhow::Result<()> {
    let plan = ctx.plan;
    let p = &plan.pipelines[pi];
    // Fast path: dispatch through a pre-compiled monomorphic `BUILT` join class (`rerail_join_classes::class::run_site`)
    // whenever no step-level JIT override is installed for this pipeline.
    let has_step_jit = p.ops.iter().zip(&p.step_digests).any(|(op, &d)| op.is_in_place() && jit.step_kernel(d).is_some());
    let cell_blocks_aot = ctx.cell_max_doc.is_some_and(|m| pipeline_needs_cell_doc(p, m));
    if !has_step_jit && !cell_blocks_aot && crate::aot::try_run_built(ctx, pi, jit)? {
        return Ok(());
    }

    let mut buf = ChunkBuf::new(p.nslots);
    let Some(first) = p.ops.first() else {
        // 0-atom rule: emit a single row from constants.
        buf.as_chunk_mut().set_live_prefix(1);
        return emit_sink(ctx, p, buf.as_chunk(), jit);
    };
    let OpPlan::Scan { src, binds, consts, tests, range, .. } = first else {
        // No leading scan (e.g. leading Let/Filter): start with 1 empty live lane.
        buf.as_chunk_mut().set_live_prefix(1);
        return run_steps(ctx, pi, 0, buf.as_chunk_mut(), jit);
    };
    let src = *src;
    let range = *range;

    match src {
        ScanSrc::Input(inp_idx) => {
            let rel = Arc::clone(&ctx.inputs[inp_idx]);
            scan_held_rel(ctx, &rel, binds, consts, tests, range, &mut buf, |ctx, chunk| {
                run_steps(ctx, pi, 1, chunk, jit)
            })?;
        }
        ScanSrc::HeadFull(h) => {
            let n = ctx.locals.get(h).map_or(0, |l| if ctx.in_recursive { l.round_start } else { l.len() });
            scan_local_range(ctx, h, 0, n, binds, consts, tests, range, &mut buf, |ctx, chunk| {
                run_steps(ctx, pi, 1, chunk, jit)
            })?;
        }
        ScanSrc::HeadDelta(h) => {
            let (lo, hi) = ctx.locals.get(h).map_or((0, 0), |l| l.delta);
            scan_local_range(ctx, h, lo, hi, binds, consts, tests, range, &mut buf, |ctx, chunk| {
                run_steps(ctx, pi, 1, chunk, jit)
            })?;
        }
        ScanSrc::Streamed => {
            // Streamed pipelines are invoked inline by their upstream producer's `SinkPlan::Stream`.
        }
    }
    Ok(())
}

#[inline]
fn eval_key(c: &FlatChunk, lane: usize, k: KeyPlan) -> i64 {
    match k {
        KeyPlan::Slot(s) => c.get(s, lane),
        KeyPlan::Const(v) => v,
    }
}

#[inline]
fn range_match(val: i64, r: RangePlan, c: Option<(&FlatChunk, usize)>) -> bool {
    let val_of = |k: KeyPlan| match k {
        KeyPlan::Const(v) => v,
        KeyPlan::Slot(s) => c.map_or(0, |(ch, l)| ch.get(s, l)),
    };
    if let Some((lo, inc)) = r.lo {
        let lv = val_of(lo);
        if if inc { val < lv } else { val <= lv } {
            return false;
        }
    }
    if let Some((hi, inc)) = r.hi {
        let hv = val_of(hi);
        if if inc { val > hv } else { val >= hv } {
            return false;
        }
    }
    true
}

#[inline]
fn is_dead(rel: &HeldRel, id: u32) -> bool {
    if rel.ndead == 0 {
        return false;
    }
    let wi = (id as usize) >> 6;
    rel.dead.get(wi).is_some_and(|&w| (w >> (id & 63)) & 1 != 0)
}

/// Scans a `HeldRel` (either `HeldView` or `Rows` blocks) in chunks of `CHUNK` rows, checking `consts`, `tests`, and
/// `range` inline before handing each full chunk to `on_chunk`.
fn scan_held_rel<R: RunAt + ?Sized>(
    ctx: &mut ConeRuntimeCtx<'_, R>,
    rel: &HeldRel,
    binds: &[(usize, usize)],
    consts: &[(usize, i64)],
    tests: &[(usize, usize)],
    range: Option<RangePlan>,
    buf: &mut ChunkBuf,
    mut on_chunk: impl FnMut(&mut ConeRuntimeCtx<'_, R>, &mut FlatChunk) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    if let Some(view) = &rel.view {
        return scan_held_view(ctx, view, rel, binds, consts, tests, range, buf, on_chunk);
    }
    let n = rel.n as u32;
    if n == 0 {
        return Ok(());
    }
    // Check if ranged scan can narrow to a slice on a single recorded `lying` run, then clamp by `scan_window`.
    let (start_id, end_id) = ranged_scan_bounds(rel, range);
    let (start_id, end_id) = ctx.scan_window.clamp(start_id, end_id);
    if start_id >= end_id {
        return Ok(());
    }
    // Fast bulk path: contiguous columnar copy per CHUNK when unfiltered and no dead rows.
    if rel.ndead == 0 && consts.is_empty() && tests.is_empty() && range.is_none() {
        let mut id = start_id;
        while id < end_id {
            let len = ((end_id - id) as usize).min(CHUNK);
            let chunk = buf.as_chunk_mut();
            for &(col, slot) in binds {
                rel.rows.read_range(col, id, &mut chunk.col_mut(slot)[..len]);
            }
            chunk.set_live_prefix(len);
            on_chunk(ctx, chunk)?;
            id += len as u32;
        }
        return Ok(());
    }
    let mut lane = 0usize;
    buf.as_chunk_mut().clear();

    for id in start_id..end_id {
        if is_dead(rel, id) {
            continue;
        }
        if !consts.iter().all(|&(c, v)| rel.rows.get(id, c) == v) {
            continue;
        }
        if !tests.iter().all(|&(a, b)| rel.rows.get(id, a) == rel.rows.get(id, b)) {
            continue;
        }
        if let Some(r) = range
            && !range_match(rel.rows.get(id, r.col), r, None)
        {
            continue;
        }
        let chunk = buf.as_chunk_mut();
        for &(col, slot) in binds {
            chunk.set(slot, lane, rel.rows.get(id, col));
        }
        chunk.set_live(lane);
        lane += 1;
        if lane == CHUNK {
            on_chunk(ctx, buf.as_chunk_mut())?;
            buf.as_chunk_mut().clear();
            lane = 0;
        }
    }
    if lane > 0 {
        on_chunk(ctx, buf.as_chunk_mut())?;
    }
    Ok(())
}

/// Binary-searches a single recorded `lying` run when `range` has constant bounds on the run's leading column.
fn ranged_scan_bounds(rel: &HeldRel, range: Option<RangePlan>) -> (u32, u32) {
    let n = rel.n as u32;
    let Some(r) = range else { return (0, n) };
    if rel.lying.len() != 1 {
        return (0, n);
    }
    let (rlo, rhi, ref ord) = rel.lying[0];
    if rlo != 0 || rhi != n || ord.first() != Some(&r.col) {
        return (0, n);
    }
    let lo_id = match r.lo {
        Some((KeyPlan::Const(v), true)) => lower_bound_rows(&rel.rows, r.col, 0, n, v),
        Some((KeyPlan::Const(v), false)) => upper_bound_rows(&rel.rows, r.col, 0, n, v),
        _ => 0,
    };
    let hi_id = match r.hi {
        Some((KeyPlan::Const(v), true)) => upper_bound_rows(&rel.rows, r.col, lo_id, n, v),
        Some((KeyPlan::Const(v), false)) => lower_bound_rows(&rel.rows, r.col, lo_id, n, v),
        _ => n,
    };
    (lo_id, hi_id)
}

fn lower_bound_rows(rows: &rerail_logic_core::code_rule_dsl::facts::rows::Rows, col: usize, mut lo: u32, mut hi: u32, val: i64) -> u32 {
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if rows.get(mid, col) < val {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

fn upper_bound_rows(rows: &rerail_logic_core::code_rule_dsl::facts::rows::Rows, col: usize, mut lo: u32, mut hi: u32, val: i64) -> u32 {
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if rows.get(mid, col) <= val {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

/// Scans a `HeldView` directly through its `vtab::Source`: uses `for_rows_in` for whole views (walking each
/// document's tape once instead of point-reading per row) and reads only the compact set of referenced columns.
fn scan_held_view<R: RunAt + ?Sized>(
    ctx: &mut ConeRuntimeCtx<'_, R>,
    view: &HeldView,
    rel: &HeldRel,
    binds: &[(usize, usize)],
    consts: &[(usize, i64)],
    tests: &[(usize, usize)],
    range: Option<RangePlan>,
    buf: &mut ChunkBuf,
    mut on_chunk: impl FnMut(&mut ConeRuntimeCtx<'_, R>, &mut FlatChunk) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    if view.known_empty() {
        return Ok(());
    }
    let full_window = ctx.scan_window.lo == 0 && ctx.scan_window.hi == u32::MAX;
    let direct_src = rel.ndead == 0 && (view.ids.is_none() || !view.eqs.is_empty());
    let direct_whole = rel.ndead == 0 && view.ids.is_none();
    let direct_unindexed_eq = full_window
        && rel.ndead == 0
        && !view.eqs.is_empty()
        && view.ids.as_ref().and_then(|c| c.get()).is_none()
        && !view.eqs.iter().any(|&(c, _)| view.src.indexed(c));

    // Indexed scan fast path when `consts` constrains an indexed source column on a whole or `eqs`-filtered view
    // (e.g. `kind(n, "function_definition")`, `name(l, "sys.version_info")`, `field(n, "name", c)`).
    if full_window
        && direct_src
        && !consts.is_empty()
        && let Some((lead_idx, &(vc, lead_val))) = consts
            .iter()
            .enumerate()
            .filter(|&(_, &(c, _))| view.src.indexed(view.cols[c]))
            .min_by_key(|&(_, &(c, _))| view.src.estimated_matches(view.cols[c], false))
    {
        let lead_col = view.cols[vc];
        let mut need_src: Vec<usize> = Vec::with_capacity(consts.len() + tests.len() * 2 + binds.len() + view.eqs.len());
        let mut add_src = |sc: usize| -> usize {
            if let Some(p) = need_src.iter().position(|&c| c == sc) {
                p
            } else {
                need_src.push(sc);
                need_src.len() - 1
            }
        };
        let eq_pos: Vec<(usize, i64)> = view.eqs.iter().map(|&(sc, v)| (add_src(sc), v)).collect();
        let other_const_pos: Vec<(usize, i64)> = consts
            .iter()
            .enumerate()
            .filter(|&(i, _)| i != lead_idx)
            .map(|(_, &(c, v))| (add_src(view.cols[c]), v))
            .collect();
        let test_pos: Vec<(usize, usize)> = tests.iter().map(|&(a, b)| (add_src(view.cols[a]), add_src(view.cols[b]))).collect();
        let range_pos: Option<(usize, RangePlan)> = range.map(|r| (add_src(view.cols[r.col]), r));
        let bind_pos: Vec<(usize, usize)> = binds.iter().map(|&(c, slot)| (add_src(view.cols[c]), slot)).collect();

        let mut row = vec![0i64; need_src.len()];
        let mut memo = NO_MEMO;
        let mut lane = 0usize;
        buf.as_chunk_mut().clear();

        let mut emit_src_row = |ctx: &mut ConeRuntimeCtx<'_, R>, src_row: usize, check_eqs: bool| -> anyhow::Result<()> {
            if !need_src.is_empty() {
                view.src.row_at_memo(src_row, &need_src, &mut row, &mut memo);
            }
            if check_eqs && !eq_pos.iter().all(|&(p, v)| row[p] == v) {
                return Ok(());
            }
            if !other_const_pos.iter().all(|&(p, v)| row[p] == v) {
                return Ok(());
            }
            if !test_pos.iter().all(|&(a, b)| row[a] == row[b]) {
                return Ok(());
            }
            if let Some((rp, r)) = range_pos
                && !range_match(row[rp], r, None)
            {
                return Ok(());
            }
            let chunk = buf.as_chunk_mut();
            for &(p, slot) in &bind_pos {
                chunk.set(slot, lane, row[p]);
            }
            chunk.set_live(lane);
            lane += 1;
            if lane == CHUNK {
                on_chunk(ctx, buf.as_chunk_mut())?;
                buf.as_chunk_mut().clear();
                lane = 0;
            }
            Ok(())
        };

        let check_eqs = !view.eqs.is_empty();
        if check_eqs
            && let Some(cands) = view.src.lookup_eq(lead_col, lead_val, &view.eqs)
        {
            for r in cands {
                emit_src_row(ctx, r, false)?;
            }
            if lane > 0 {
                on_chunk(ctx, buf.as_chunk_mut())?;
            }
            return Ok(());
        }
        if let Some(sr) = view.src.sorted_range(lead_col, lead_val) {
            for r in sr {
                emit_src_row(ctx, r as usize, check_eqs)?;
            }
            if lane > 0 {
                on_chunk(ctx, buf.as_chunk_mut())?;
            }
            return Ok(());
        }
        if let Some(srows) = view.src.sorted_rows(lead_col, lead_val) {
            for &r in srows {
                emit_src_row(ctx, r as usize, check_eqs)?;
            }
            if lane > 0 {
                on_chunk(ctx, buf.as_chunk_mut())?;
            }
            return Ok(());
        }
        let mut cb_err: Option<anyhow::Error> = None;
        let ran = view.src.lookup_each(lead_col, &[lead_val], &mut |r| {
            if cb_err.is_none()
                && let Err(e) = emit_src_row(ctx, r, check_eqs)
            {
                cb_err = Some(e);
            }
        });
        if ran {
            if let Some(e) = cb_err {
                return Err(e);
            }
            if lane > 0 {
                on_chunk(ctx, buf.as_chunk_mut())?;
            }
            return Ok(());
        }
        if let Some(cands) = view.src.lookup(lead_col, &[lead_val]) {
            for r in cands {
                emit_src_row(ctx, r, check_eqs)?;
            }
            if lane > 0 {
                on_chunk(ctx, buf.as_chunk_mut())?;
            }
            return Ok(());
        }
    }

    // Compact deduplicated source-column list for only the columns actually needed by this scan.
    let mut need_src: Vec<usize> = Vec::with_capacity(consts.len() + tests.len() * 2 + binds.len() + view.eqs.len() + 1);
    let mut add_src = |sc: usize| -> usize {
        if let Some(p) = need_src.iter().position(|&c| c == sc) {
            p
        } else {
            need_src.push(sc);
            need_src.len() - 1
        }
    };
    let eq_pos: Vec<(usize, i64)> = if direct_unindexed_eq {
        view.eqs.iter().map(|&(sc, v)| (add_src(sc), v)).collect()
    } else {
        Vec::new()
    };
    let const_pos: Vec<(usize, i64)> = consts.iter().map(|&(c, v)| (add_src(view.cols[c]), v)).collect();
    let test_pos: Vec<(usize, usize)> = tests.iter().map(|&(a, b)| (add_src(view.cols[a]), add_src(view.cols[b]))).collect();
    let range_pos: Option<(usize, RangePlan)> = range.map(|r| (add_src(view.cols[r.col]), r));
    let bind_pos: Vec<(usize, usize)> = binds.iter().map(|&(c, slot)| (add_src(view.cols[c]), slot)).collect();

    let mut lane = 0usize;
    buf.as_chunk_mut().clear();

    // Indexed scan fast path when `consts` constrains an indexed source column on a whole or `eqs`-filtered view
    // under a full window, avoiding an O(N) full scan over the source.
    let direct_src = full_window && rel.ndead == 0 && (view.ids.is_none() || !view.eqs.is_empty());
    if direct_src
        && !consts.is_empty()
        && let Some((_, &(vc, lead_val))) = consts
            .iter()
            .enumerate()
            .filter(|&(_, &(c, _))| view.src.indexed(view.cols[c]))
            .min_by_key(|&(_, &(c, _))| view.src.estimated_matches(view.cols[c], false))
    {
        let lead_col = view.cols[vc];
        let mut row = vec![0i64; need_src.len()];
        let mut memo = NO_MEMO;
        let mut emit_src_row = |src_row: usize, check_eqs: bool| -> anyhow::Result<()> {
            if check_eqs && !view.eqs.iter().all(|&(ec, ev)| view.src.value_memo(src_row, ec, &mut memo) == ev) {
                return Ok(());
            }
            if !need_src.is_empty() {
                view.src.row_at_memo(src_row, &need_src, &mut row, &mut memo);
            }
            if !const_pos.iter().all(|&(p, v)| row[p] == v) {
                return Ok(());
            }
            if !test_pos.iter().all(|&(a, b)| row[a] == row[b]) {
                return Ok(());
            }
            if let Some((rp, r)) = range_pos
                && !range_match(row[rp], r, None)
            {
                return Ok(());
            }
            let chunk = buf.as_chunk_mut();
            for &(p, slot) in &bind_pos {
                chunk.set(slot, lane, row[p]);
            }
            chunk.set_live(lane);
            lane += 1;
            if lane == CHUNK {
                on_chunk(ctx, buf.as_chunk_mut())?;
                buf.as_chunk_mut().clear();
                lane = 0;
            }
            Ok(())
        };
        if !view.eqs.is_empty()
            && let Some(cands) = view.src.lookup_eq(lead_col, lead_val, &view.eqs)
        {
            for r in cands {
                emit_src_row(r, false)?;
            }
            if lane > 0 {
                on_chunk(ctx, buf.as_chunk_mut())?;
            }
            return Ok(());
        }
        let mut cb_err: Option<anyhow::Error> = None;
        let ran = view.src.lookup_each(lead_col, &[lead_val], &mut |r| {
            if cb_err.is_none()
                && let Err(e) = emit_src_row(r, !view.eqs.is_empty())
            {
                cb_err = Some(e);
            }
        });
        if ran {
            if let Some(e) = cb_err {
                return Err(e);
            }
            if lane > 0 {
                on_chunk(ctx, buf.as_chunk_mut())?;
            }
            return Ok(());
        }
        if let Some(cands) = view.src.lookup(lead_col, &[lead_val]) {
            for r in cands {
                emit_src_row(r, !view.eqs.is_empty())?;
            }
            if lane > 0 {
                on_chunk(ctx, buf.as_chunk_mut())?;
            }
            return Ok(());
        }
    }

    // Shared single-flight hash index for unindexed `view.eqs` or `consts` scans on large views (e.g. `op(n, "=")`
    // across 50+ Python rules): builds the postings map once per source column instead of scanning all rows per rule.
    if full_window && (direct_unindexed_eq || (direct_whole && !consts.is_empty())) {
        let lead = if direct_unindexed_eq {
            Some(view.eqs[0])
        } else {
            consts.first().map(|&(c, v)| (view.cols[c], v))
        };
        if let Some((lead_sc, lead_val)) = lead
            && let Some(shared_map) = ViewHashIndex::get_or_build_src_col(&view.src, lead_sc)
        {
            let mut hits = ctx.take_u32();
            shared_map.probe(&[lead_val], &mut hits);
            let mut row = vec![0i64; need_src.len()];
            let mut memo = NO_MEMO;
            let mut res = Ok(());
            for &sr in &hits {
                if !need_src.is_empty() {
                    view.src.row_at_memo(sr as usize, &need_src, &mut row, &mut memo);
                }
                if !eq_pos.iter().all(|&(p, v)| row[p] == v) {
                    continue;
                }
                if !const_pos.iter().all(|&(p, v)| row[p] == v) {
                    continue;
                }
                if !test_pos.iter().all(|&(a, b)| row[a] == row[b]) {
                    continue;
                }
                if let Some((rp, r)) = range_pos
                    && !range_match(row[rp], r, None)
                {
                    continue;
                }
                let chunk = buf.as_chunk_mut();
                for &(p, slot) in &bind_pos {
                    chunk.set(slot, lane, row[p]);
                }
                chunk.set_live(lane);
                lane += 1;
                if lane == CHUNK {
                    if let Err(e) = on_chunk(ctx, buf.as_chunk_mut()) {
                        res = Err(e);
                        break;
                    }
                    buf.as_chunk_mut().clear();
                    lane = 0;
                }
            }
            ctx.put_u32(hits);
            res?;
            if lane > 0 {
                on_chunk(ctx, buf.as_chunk_mut())?;
            }
            return Ok(());
        }
    }

    if direct_whole || direct_unindexed_eq {
        let total = view.src.len();
        let (start_idx, end_idx) = ctx.scan_window.clamp(0, total as u32);
        let mut err: Option<anyhow::Error> = None;
        view.src.for_rows_in((start_idx as usize)..(end_idx as usize), &need_src, &mut |_r, row| {
            if !eq_pos.iter().all(|&(p, v)| row[p] == v) {
                return true;
            }
            if !const_pos.iter().all(|&(p, v)| row[p] == v) {
                return true;
            }
            if !test_pos.iter().all(|&(a, b)| row[a] == row[b]) {
                return true;
            }
            if let Some((rp, r)) = range_pos
                && !range_match(row[rp], r, None)
            {
                return true;
            }
            let chunk = buf.as_chunk_mut();
            for &(p, slot) in &bind_pos {
                chunk.set(slot, lane, row[p]);
            }
            chunk.set_live(lane);
            lane += 1;
            if lane == CHUNK {
                if let Err(e) = on_chunk(ctx, buf.as_chunk_mut()) {
                    err = Some(e);
                    return false;
                }
                buf.as_chunk_mut().clear();
                lane = 0;
            }
            true
        });
        if let Some(e) = err {
            return Err(e);
        }
        if lane > 0 {
            on_chunk(ctx, buf.as_chunk_mut())?;
        }
        return Ok(());
    }

    let mut row = vec![0i64; need_src.len()];
    let mut memo = NO_MEMO;
    let ids_opt = view.ids();
    let count = ids_opt.map_or_else(|| view.src.len(), |ids| ids.len());
    let (start_idx, end_idx) = ctx.scan_window.clamp(0, count as u32);
    for idx in (start_idx as usize)..(end_idx as usize) {
        if is_dead(rel, idx as u32) {
            continue;
        }
        let src_row = ids_opt.map_or(idx, |ids| ids[idx] as usize);
        if !need_src.is_empty() {
            view.src.row_at_memo(src_row, &need_src, &mut row, &mut memo);
        }
        if !const_pos.iter().all(|&(p, v)| row[p] == v) {
            continue;
        }
        if !test_pos.iter().all(|&(a, b)| row[a] == row[b]) {
            continue;
        }
        if let Some((rp, r)) = range_pos
            && !range_match(row[rp], r, None)
        {
            continue;
        }
        let chunk = buf.as_chunk_mut();
        for &(p, slot) in &bind_pos {
            chunk.set(slot, lane, row[p]);
        }
        chunk.set_live(lane);
        lane += 1;
        if lane == CHUNK {
            on_chunk(ctx, buf.as_chunk_mut())?;
            buf.as_chunk_mut().clear();
            lane = 0;
        }
    }
    if lane > 0 {
        on_chunk(ctx, buf.as_chunk_mut())?;
    }
    Ok(())
}

/// Scans `LocalRel[h]` over row ids `lo..hi` in chunks of `CHUNK`.
fn scan_local_range<R: RunAt + ?Sized>(
    ctx: &mut ConeRuntimeCtx<'_, R>,
    h: usize,
    lo: u32,
    hi: u32,
    binds: &[(usize, usize)],
    consts: &[(usize, i64)],
    tests: &[(usize, usize)],
    range: Option<RangePlan>,
    buf: &mut ChunkBuf,
    mut on_chunk: impl FnMut(&mut ConeRuntimeCtx<'_, R>, &mut FlatChunk) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    let (lo, hi) = ctx.scan_window.clamp(lo, hi);
    if lo >= hi {
        return Ok(());
    }
    let fast_bulk = consts.is_empty()
        && tests.is_empty()
        && range.is_none()
        && ctx.locals.get(h).is_some_and(|l| l.ndead == 0);
    if fast_bulk {
        let mut id = lo;
        while id < hi {
            let len = ((hi - id) as usize).min(CHUNK);
            {
                let loc = ctx.locals.get(h).expect("materialized local head");
                let chunk = buf.as_chunk_mut();
                for &(col, slot) in binds {
                    loc.rows.read_range(col, id, &mut chunk.col_mut(slot)[..len]);
                }
                chunk.set_live_prefix(len);
            }
            on_chunk(ctx, buf.as_chunk_mut())?;
            id += len as u32;
        }
        return Ok(());
    }
    let mut lane = 0usize;
    buf.as_chunk_mut().clear();
    let mut id = lo;
    while id < hi {
        {
            let loc = ctx.locals.get(h).expect("materialized local head");
            while id < hi && lane < CHUNK {
                let ok = !loc.is_dead(id)
                    && consts.iter().all(|&(c, v)| loc.get(id, c) == v)
                    && tests.iter().all(|&(a, b)| loc.get(id, a) == loc.get(id, b))
                    && range.is_none_or(|r| range_match(loc.get(id, r.col), r, None));
                if ok {
                    let chunk = buf.as_chunk_mut();
                    for &(col, slot) in binds {
                        chunk.set(slot, lane, loc.get(id, col));
                    }
                    chunk.set_live(lane);
                    lane += 1;
                }
                id += 1;
            }
        }
        if lane > 0 {
            on_chunk(ctx, buf.as_chunk_mut())?;
            buf.as_chunk_mut().clear();
            lane = 0;
        }
    }
    Ok(())
}

/// Drives steps `op_idx..` of pipeline `pi` over `chunk`, calling step-level JIT kernels when present, and emitting
/// into `pipeline.sink` at the end.
pub(crate) fn run_steps<R: RunAt + ?Sized>(
    ctx: &mut ConeRuntimeCtx<'_, R>,
    pi: usize,
    op_idx: usize,
    chunk: &mut FlatChunk,
    jit: &dyn JitRegistry,
) -> anyhow::Result<()> {
    if chunk.is_empty() {
        return Ok(());
    }
    let plan = ctx.plan;
    let p = &plan.pipelines[pi];
    let nops = p.ops.len();
    let mut idx = op_idx;
    while idx < nops {
        if chunk.is_empty() {
            return Ok(());
        }
        let step_digest = p.step_digests[idx];
        let op = &p.ops[idx];

        // Step-level JIT hooks for in-place operators:
        // 1) Pre-compiled fused Tier 1 step run (zero locks, executes `run_len` ops in one native loop).
        if let Some((run_len, step_fn, step_ctx)) = ctx.step_runs.get(pi).and_then(|v| v.get(idx)).and_then(|x| *x) {
            let kept = unsafe { step_fn(step_ctx, chunk as *mut FlatChunk) };
            if kept == 0 {
                return Ok(());
            }
            idx += run_len;
            continue;
        }
        // 2) Single-op pre-registered `step_kernel` override.
        if op.is_in_place() {
            if let Some((step_fn, step_ctx)) = jit.step_kernel(step_digest) {
                let kept = unsafe { step_fn(step_ctx, chunk as *mut FlatChunk) };
                if kept == 0 {
                    return Ok(());
                }
                idx += 1;
                continue;
            }
        }

        match op {
            OpPlan::Scan { .. } => {
                idx += 1;
            }
            OpPlan::Probe { src, form, keys, binds, tests, range, neg, semi } => {
                if *neg || *semi {
                    exec_semi_or_anti(ctx, pi, idx, *src, *form, keys, tests, *range, *neg, chunk);
                    idx += 1;
                } else if exec_probe_join(ctx, pi, idx, *src, *form, keys, binds, tests, *range, chunk, jit)? {
                    // Handled in-place (1-to-1 `read_own_batch` lookup): continue straight to `idx + 1`.
                    idx += 1;
                } else {
                    // Expanding inner join already recursed to `idx + 1` on child chunks.
                    return Ok(());
                }
            }
            OpPlan::Eq { a, b } => {
                let (a, b) = (*a, *b);
                filter_lanes(chunk, |c, l| eval_key(c, l, a) == eval_key(c, l, b));
                idx += 1;
            }
            OpPlan::Ne { a, b } => {
                let (a, b) = (*a, *b);
                filter_lanes(chunk, |c, l| eval_key(c, l, a) != eval_key(c, l, b));
                idx += 1;
            }
            OpPlan::Lt { a, b, or_eq } => {
                let (a, b, or_eq) = (*a, *b, *or_eq);
                if or_eq {
                    filter_lanes(chunk, |c, l| eval_key(c, l, a) <= eval_key(c, l, b));
                } else {
                    filter_lanes(chunk, |c, l| eval_key(c, l, a) < eval_key(c, l, b));
                }
                idx += 1;
            }
            OpPlan::Doc { a, b, eq } => {
                let (a, b, eq) = (*a, *b, *eq);
                let cd = ctx.cell_doc.as_deref();
                let mut cache = ctx.cell_doc_cache;
                filter_lanes(chunk, |c, l| {
                    let da = doc_of_cached(cd, &mut cache, eval_key(c, l, a));
                    let db = doc_of_cached(cd, &mut cache, eval_key(c, l, b));
                    let same = da == db;
                    if eq { same } else { !same }
                });
                ctx.cell_doc_cache = cache;
                idx += 1;
            }
            OpPlan::InSet { a, set, want } => {
                let (a, want) = (*a, *want);
                filter_lanes(chunk, |c, l| {
                    let v = eval_key(c, l, a);
                    set.contains(&v) == want
                });
                idx += 1;
            }
            OpPlan::Let { out, src } => {
                let (out, src) = (*out, *src);
                map_lanes(chunk, |c, l| {
                    let v = eval_key(c, l, src);
                    c.set(out, l, v);
                });
                idx += 1;
            }
            OpPlan::DocOf { out, n, bind } => {
                let (out, n, bind) = (*out, *n, *bind);
                let cd = ctx.cell_doc.as_deref();
                let mut cache = ctx.cell_doc_cache;
                if bind {
                    map_lanes(chunk, |c, l| {
                        let d = doc_of_cached(cd, &mut cache, eval_key(c, l, n));
                        c.set(out, l, d);
                    });
                } else {
                    filter_lanes(chunk, |c, l| doc_of_cached(cd, &mut cache, eval_key(c, l, n)) == c.get(out, l));
                }
                ctx.cell_doc_cache = cache;
                idx += 1;
            }
            OpPlan::Cat { out, a, b, bind } => {
                exec_cat(ctx, chunk, *out, *a, *b, *bind);
                idx += 1;
            }
            OpPlan::Split { whole, a, b, ka, kb, last } => {
                return exec_split(ctx, pi, idx, chunk, *whole, *a, *b, *ka, *kb, *last, jit);
            }
            OpPlan::Func { name, args, out, bind, .. } => {
                exec_func(ctx, chunk, name, args, *out, *bind)?;
                idx += 1;
            }
            OpPlan::TextTest { op, s, p, want } => {
                exec_text_test(ctx, chunk, op, *s, *p, *want)?;
                idx += 1;
            }
            OpPlan::Agg { src, form, keys, tests, col, kind, out, bind, bound } => {
                exec_agg(ctx, chunk, *src, *form, keys, tests, *col, *kind, *out, *bind, *bound);
                idx += 1;
            }
            OpPlan::StrJoin { src, keys, tests, x, by, sep, out, bind } => {
                exec_str_join(ctx, chunk, *src, keys, tests, *x, by, *sep, *out, *bind);
                idx += 1;
            }
            OpPlan::TapeAxis { tape, axis, node, out, bind, kind_filter, field_filter, named_only } => {
                let Some(handle) = ctx.at.tape_handle(*tape) else {
                    chunk.clear();
                    return Ok(());
                };
                if axis.is_scalar() {
                    crate::tape::exec_tape_axis_scalar(
                        &handle,
                        *axis,
                        *node,
                        *out,
                        *bind,
                        *kind_filter,
                        *field_filter,
                        *named_only,
                        chunk,
                    );
                    idx += 1;
                } else {
                    let nslots = p.nslots;
                    return crate::tape::exec_tape_axis_expand(
                        &handle,
                        *axis,
                        *node,
                        *out,
                        *bind,
                        *kind_filter,
                        *field_filter,
                        *named_only,
                        chunk,
                        nslots,
                        |child| run_steps(ctx, pi, idx + 1, child, jit),
                    );
                }
            }
            OpPlan::AstMatch { tape, root, program, captures, max_matches } => {
                let Some(handle) = ctx.at.tape_handle(*tape) else {
                    chunk.clear();
                    return Ok(());
                };
                let nslots = p.nslots;
                return crate::tape::exec_ast_match(
                    &handle,
                    *root,
                    program,
                    captures,
                    *max_matches,
                    chunk,
                    nslots,
                    |child| run_steps(ctx, pi, idx + 1, child, jit),
                );
            }
        }
    }
    if !chunk.is_empty() {
        emit_sink(ctx, p, chunk, jit)?;
    }
    Ok(())
}

#[inline]
fn filter_lanes(chunk: &mut FlatChunk, mut pred: impl FnMut(&FlatChunk, usize) -> bool) {
    for wi in 0..LIVE_WORDS {
        let mut m = chunk.live[wi];
        let mut out = 0u64;
        let base = wi * 64;
        while m != 0 {
            let b = m.trailing_zeros() as usize;
            m &= m - 1;
            if pred(chunk, base + b) {
                out |= 1u64 << b;
            }
        }
        chunk.live[wi] = out;
    }
}

#[inline]
fn map_lanes(chunk: &mut FlatChunk, mut f: impl FnMut(&mut FlatChunk, usize)) {
    for wi in 0..LIVE_WORDS {
        let mut m = chunk.live[wi];
        let base = wi * 64;
        while m != 0 {
            let b = m.trailing_zeros() as usize;
            m &= m - 1;
            f(chunk, base + b);
        }
    }
}

/// Probes `src` for a single key `key_vals` (on columns `key_cols`) using the planned `form` in place, appending
/// matching row ids to `matches`. Returns `true` when `matches` holds raw `vtab::Source` row ids directly (bypassing
/// `HeldView::ids()` materialization for constant-filtered views).
fn probe_source<R: RunAt + ?Sized>(
    ctx: &mut ConeRuntimeCtx<'_, R>,
    src: ProbeSrc,
    form: Form,
    key_cols: &[usize],
    key_vals: &[i64],
    matches: &mut Vec<u32>,
    _memo: &mut u32,
) -> bool {
    matches.clear();
    match src {
        ProbeSrc::HeadFull(h) => {
            let hashed = form == Form::SearchHashLed;
            let in_rec = ctx.in_recursive;
            if let Some(loc) = ctx.locals.get_mut(h) {
                let limit = if in_rec { loc.round_start } else { loc.len() };
                if key_cols.is_empty() {
                    matches.extend(0..limit);
                } else {
                    let oi = loc.ensure_order_upto(key_cols, hashed, limit);
                    // Reorder `key_vals` to match `loc.orders[oi].cols[..key_cols.len()]`.
                    let ord_cols = &loc.orders[oi].cols[..key_cols.len()];
                    let mut reordered = [0i64; 8];
                    let kv: &[i64] = if ord_cols == key_cols {
                        key_vals
                    } else {
                        for (pos, &oc) in ord_cols.iter().enumerate() {
                            let src_pos = key_cols.iter().position(|&c| c == oc).unwrap_or(0);
                            reordered[pos] = key_vals[src_pos];
                        }
                        &reordered[..key_cols.len()]
                    };
                    let id_range = if loc.orders[oi].upto > limit { Some((0, limit)) } else { None };
                    loc.orders[oi].probe(&loc.rows, kv, id_range, matches);
                }
                if loc.ndead > 0 {
                    matches.retain(|&id| !loc.is_dead(id));
                }
            }
            false
        }
        ProbeSrc::HeadDelta(h) => {
            if let Some(loc) = ctx.locals.get_mut(h) {
                loc.probe_delta(key_cols, key_vals, matches);
                if loc.ndead > 0 {
                    matches.retain(|&id| !loc.is_dead(id));
                }
            }
            false
        }
        ProbeSrc::Input(inp_idx) => {
            if ctx.inputs[inp_idx].view.is_some() {
                let rel = &ctx.inputs[inp_idx];
                let view_indexes = &mut ctx.input_view_indexes[inp_idx];
                let cursor = &mut ctx.input_view_cursors[inp_idx];
                probe_held_view(rel, view_indexes, cursor, key_cols, key_vals, matches);
                return true;
            }
            let rel = &ctx.inputs[inp_idx];
            if key_cols.is_empty() {
                for id in 0..rel.n as u32 {
                    if !is_dead(rel, id) {
                        matches.push(id);
                    }
                }
                return false;
            }
            if rel.n == 0 {
                return false;
            }
            // Fast path 1 (lock-free): existing in-block `NODE_ROWS` (`ByValue`) index for any 1-col probe.
            let one_block = (rel.ndead == 0)
                .then(|| {
                    rel.rows
                        .in_one_block_unlinked()
                        .filter(|b| b.rows as usize == rel.n && b.relation().base_rows == 0)
                })
                .flatten();
            if key_cols.len() == 1
                && let Some(ib) = &one_block
                && let Some(ix) = ib.relation().find_node_index(rerail_blocks::relation::NODE_ROWS, key_cols[0] as u16, ib.rows)
            {
                let ni = ib.relation().node_index(ix);
                let mut hint = 0u32;
                matches.extend_from_slice(ni.rows(key_vals[0], &mut hint));
                return false;
            }
            // Fast path 2 (lock-free): existing in-block `Group` hash index on `key_cols` (reused across all strata/threads).
            // Probe the exact multi-column hash bucket directly via `group_of_tag` (NOT `own_matching`, which ignores
            // a multi-column hash index whenever one of the key columns happens to match `rel.sort_col()`).
            let mut c16_stack = [0u16; 8];
            let can_block_hash = one_block.is_some() && key_cols.len() <= rerail_blocks::relation::MAX_KEY.min(8);
            if can_block_hash {
                for (i, &c) in key_cols.iter().enumerate() {
                    c16_stack[i] = c as u16;
                }
                let c16 = &c16_stack[..key_cols.len()];
                let r = one_block.as_ref().unwrap().relation();
                if let Some(idx_num) = r.find_index_from(c16, 0, one_block.as_ref().unwrap().rows) {
                    let h = rerail_blocks::key_hash(key_vals);
                    r.group_of_tag(idx_num, h, |id| {
                        if c16.iter().zip(key_vals).all(|(&c, &k)| r.own(id, c as usize) == k) {
                            matches.push(id);
                        }
                    });
                    return false;
                }
            }
            // Fast path 3: Fenced key-led binary search over recorded `lying` runs (handles `SearchKeyLed`,
            // `MergeKeyLed`, `RunsKeyLed` with ZERO index sorting!). Bounded to small run counts (<= 4) so
            // cross-file multi-file exports with thousands of per-file runs build a single shared index instead.
            if form != Form::Group
                && !rel.lying.is_empty()
                && rel.lying.len() <= 4
                && rel.lying.iter().all(|(_, _, ord)| ord.len() >= key_cols.len() && key_cols.iter().all(|c| ord[..key_cols.len()].contains(c)))
            {
                let mut covered = 0u32;
                let all_covered = rel.lying.iter().all(|&(lo, hi, _)| {
                    let ok = lo == covered;
                    covered = hi;
                    ok
                }) && covered == rel.n as u32;
                if all_covered {
                    let fences_slot = &mut ctx.input_lying_fences[inp_idx];
                    if fences_slot.is_empty() {
                        fences_slot.reserve(rel.lying.len());
                        for &(rlo, rhi, ref ord) in &rel.lying {
                            let c0 = ord[0];
                            let nrun = (rhi - rlo) as usize;
                            let mut f = Vec::with_capacity(nrun.div_ceil(rerail_blocks::order::FENCE));
                            let mut pos = 0usize;
                            while pos < nrun {
                                f.push(rel.rows.get(rlo + pos as u32, c0));
                                pos += rerail_blocks::order::FENCE;
                            }
                            fences_slot.push(f);
                        }
                    }
                    for (ri, &(rlo, rhi, ref ord)) in rel.lying.iter().enumerate() {
                        let ord_k = &ord[..key_cols.len()];
                        let mut kv = [0i64; 8];
                        for (pos, &oc) in ord_k.iter().enumerate() {
                            let sp = key_cols.iter().position(|&c| c == oc).unwrap_or(0);
                            kv[pos] = key_vals[sp];
                        }
                        let nrun = (rhi - rlo) as usize;
                        let (flo, fhi) = rerail_blocks::order::fence_span(&fences_slot[ri], nrun, kv[0]);
                        let wlo = rlo + flo as u32;
                        let whi = rlo + fhi as u32;
                        let a = partition_point_range(wlo, whi, |id| cmp_rows(&rel.rows, id, ord_k, &kv[..key_cols.len()]) == Ordering::Less);
                        let b = partition_point_range(a, whi, |id| cmp_rows(&rel.rows, id, ord_k, &kv[..key_cols.len()]) == Ordering::Equal);
                        if rel.ndead == 0 {
                            matches.extend(a..b);
                        } else {
                            for id in a..b {
                                if !is_dead(rel, id) {
                                    matches.push(id);
                                }
                            }
                        }
                    }
                    return false;
                }
            }
            // Fast path 4: check cached cone-local `LocalOrder`; on miss, try building a shared in-block `NODE_ROWS`
            // or `Group` hash index FIRST (so all future probes and downstream strata hit lock-free fast paths 1/2
            // in O(1) without sorting!). Fall back to `LocalOrder::sync` only when the block cannot hold the index.
            let hashed = form == Form::SearchHashLed;
            let orders = &mut ctx.input_orders[inp_idx];
            let oi = if let Some(i) = orders.iter().position(|o| o.answers(key_cols) && (o.hashed > 0) == hashed) {
                i
            } else {
                if form == Form::ByValue
                    && key_cols.len() == 1
                    && let Some(ib) = &one_block
                    && let Some(ix) = ib.own_node_rows(key_cols[0] as u16)
                {
                    let ni = ib.relation().node_index(ix);
                    let mut hint = 0u32;
                    matches.extend_from_slice(ni.rows(key_vals[0], &mut hint));
                    return false;
                }
                if can_block_hash
                    && let Some(ib) = &one_block
                {
                    let c16 = &c16_stack[..key_cols.len()];
                    if let Some(idx_num) = ib.own_index(c16) {
                        let r = ib.relation();
                        let h = rerail_blocks::key_hash(key_vals);
                        r.group_of_tag(idx_num, h, |id| {
                            if c16.iter().zip(key_vals).all(|(&c, &k)| r.own(id, c as usize) == k) {
                                matches.push(id);
                            }
                        });
                        return false;
                    }
                }
                let Some(o) = rel.get_or_build_order(key_cols, None, hashed) else {
                    return false;
                };
                orders.push(o);
                orders.len() - 1
            };
            let ord = &orders[oi];
            let ord_cols = &ord.cols[..key_cols.len()];
            let mut kv = [0i64; 8];
            for (pos, &oc) in ord_cols.iter().enumerate() {
                let sp = key_cols.iter().position(|&c| c == oc).unwrap_or(0);
                kv[pos] = key_vals[sp];
            }
            ord.probe(&rel.rows, &kv[..key_cols.len()], None, matches);
            if rel.ndead > 0 {
                matches.retain(|&id| !is_dead(rel, id));
            }
            false
        }
    }
}

/// Finds (or builds when `build_if_missing`) a shared in-block hash index on `key_src` for a whole, unfiltered
/// `HeldView` (mirroring `setfix` paths 5 & 12: e.g. cross-chunk `vtab::Relation` phase exports like
/// `py_names__asked_at` / `py_names__reads_at`, `setfix::Held`, and `MadeRows`).
fn find_view_block_index(view: &HeldView, key_src: &[usize], build_if_missing: bool) -> Option<(InBlock, usize)> {
    if view.ids.is_some()
        || !view.eqs.is_empty()
        || key_src.is_empty()
        || key_src.len() > rerail_blocks::relation::MAX_KEY
    {
        return None;
    }
    for i in 0..key_src.len() {
        if key_src[i + 1..].contains(&key_src[i]) {
            return None;
        }
    }
    let valid_ib = |ib: &InBlock| ib.rows as usize == view.src.len() && ib.relation().base_rows == 0 && ib.far().is_none();
    if let Some((ib, idx)) = view.src.own_index(key_src)
        && valid_ib(&ib)
    {
        return Some((ib, idx));
    }
    if let Some(ib) = view.src.in_block().filter(valid_ib) {
        let mut c16 = [0u16; rerail_blocks::relation::MAX_KEY];
        for (i, &c) in key_src.iter().enumerate() {
            c16[i] = c as u16;
        }
        let cols = &c16[..key_src.len()];
        if let Some(idx) = ib.relation().find_index_from(cols, 0, ib.rows) {
            return Some((ib, idx));
        }
        if build_if_missing && let Some(idx) = ib.own_index(cols) {
            return Some((ib, idx));
        }
    }
    None
}

/// Precomputed column-access plan for probing a `HeldView` without per-probe allocations, repeated `row_at` calls,
/// or forcing lazy `view.ids()` materialization on constant-filtered views (`!view.eqs.is_empty()`).
struct ViewProbePlan {
    direct_src: bool,
    lead: Option<usize>,
    lead_src: usize,
    /// `(ki_col, ki_doc)` when `direct_src` and the source supports `lookup_in`.
    doc_in: Option<(usize, usize)>,
    use_lookup_columns: bool,
    use_lookup_all: bool,
    /// True when `lead` supports batched 1-to-1 id lookup (`vtab::Source::read_own_batch`).
    use_read_own_batch: bool,
    /// True when 2-key semi/anti check supports `vtab::Source::holds_batch`.
    use_holds_batch: bool,
    /// Shared in-block hash index (`vtab::Source::own_index` / `in_block().own_index`) reused across chunks/strata.
    block_index: Option<(InBlock, usize)>,
    /// All key source columns (length = `key_cols.len()`).
    key_src: Vec<usize>,
    /// Compact deduplicated source columns to fetch via `lookup_read_at` or `row_at_memo`.
    read_src: Vec<usize>,
    /// `(key_idx, pos_in_read_src)` for every non-lead key (and any duplicate-col key).
    other_key_pos: Vec<(usize, usize)>,
    /// `(pos_in_read_src, eq_val)` for every `(sc, val)` in `view.eqs` (non-empty only when `direct_src`).
    eq_pos: Vec<(usize, i64)>,
    /// `(pos_a, pos_b)` in `read_src` for each intra-row equality test.
    test_pos: Vec<(usize, usize)>,
    /// `Some((pos, range))` in `read_src` if `range` is present.
    range_pos: Option<(usize, RangePlan)>,
    /// For each bind `(col, slot)`: either `Ok(pos_in_read_src)` or `Err(key_idx)` when the bound column equals a key.
    bind_src: Vec<(Result<usize, usize>, usize)>,
}

impl ViewProbePlan {
    fn new(
        rel: &HeldRel,
        view: &HeldView,
        key_cols: &[usize],
        binds: &[(usize, usize)],
        tests: &[(usize, usize)],
        range: Option<RangePlan>,
    ) -> Self {
        let direct_src = rel.ndead == 0 && (view.ids.is_none() || !view.eqs.is_empty());
        let key_src: Vec<usize> = key_cols.iter().map(|&c| view.cols[c]).collect();
        let read_by_own = direct_src && (view.ids.is_none() || view.src.reads_own_whenever());
        let own_lead = if read_by_own {
            let mut probe_cur = ProbeCursor::default();
            key_src
                .iter()
                .position(|&sc| view.src.read_own_batch(sc, &[], &[], &mut [], &mut [], &mut probe_cur))
        } else {
            None
        };
        let use_read_own_batch = own_lead.is_some();
        // For multi-column probes (`key_src.len() > 1`), only lead with a single-column index when that column is
        // selective (`estimated_matches <= LEAD_MATCHES`, matching `setfix::Rel::lead`) or `made_on_lookup()`.
        // Otherwise let multi-column `HeldView` probes (e.g. `KeptSource` cross-file tables like `ans_pub(_, m2, x)`)
        // fall through to a single-build O(1) `ViewHashIndex` instead of scanning thousands of candidates per probe.
        const LEAD_MATCHES: usize = 8;
        let lead = own_lead.or_else(|| {
            key_src
                .iter()
                .enumerate()
                .filter(|&(_, &sc)| view.src.indexed(sc))
                .map(|(ki, &sc)| (view.src.estimated_matches(sc, false), ki))
                .filter(|&(m, _)| key_src.len() <= 1 || (!view.src.kept() && m <= LEAD_MATCHES) || view.src.made_on_lookup())
                .min_by_key(|&(m, _)| m)
                .map(|(_, ki)| ki)
        });
        let lead_src = lead.map_or(0, |l| key_src[l]);
        let use_holds_batch = direct_src
            && view.eqs.is_empty()
            && tests.is_empty()
            && range.is_none()
            && key_src.len() == 2
            && view.src.holds_batch([key_src[0], key_src[1]], &[], &mut []);
        let doc_in = if direct_src && view.eqs.is_empty() {
            view.src.doc_column().and_then(|dc| {
                let ki_doc = key_src.iter().position(|&sc| sc == dc)?;
                let ki_col = key_src.iter().position(|&sc| view.src.kept_to_doc(sc))?;
                Some((ki_col, ki_doc))
            })
        } else {
            None
        };
        let use_lookup_columns = direct_src && key_cols.len() >= 2 && view.src.looks_up_columns();
        let use_lookup_all = direct_src && key_cols.len() + view.eqs.len() >= 2 && view.src.composite();
        let block_index = if direct_src && !use_read_own_batch && !use_holds_batch && !use_lookup_columns && !use_lookup_all && doc_in.is_none() {
            find_view_block_index(view, &key_src, lead.is_none())
        } else {
            None
        };

        let mut read_src: Vec<usize> = Vec::with_capacity(key_cols.len() + view.eqs.len() + tests.len() * 2 + binds.len() + 1);
        let mut add = |sc: usize| -> usize {
            if let Some(p) = read_src.iter().position(|&c| c == sc) {
                p
            } else {
                read_src.push(sc);
                read_src.len() - 1
            }
        };
        let mut other_key_pos = Vec::new();
        for (ki, &sc) in key_src.iter().enumerate() {
            if Some(ki) != lead {
                other_key_pos.push((ki, add(sc)));
            }
        }
        let eq_pos: Vec<(usize, i64)> = if direct_src {
            view.eqs.iter().map(|&(sc, v)| (add(sc), v)).collect()
        } else {
            Vec::new()
        };
        let test_pos: Vec<(usize, usize)> = tests.iter().map(|&(a, b)| (add(view.cols[a]), add(view.cols[b]))).collect();
        let range_pos = range.map(|r| (add(view.cols[r.col]), r));
        let bind_src: Vec<(Result<usize, usize>, usize)> = binds
            .iter()
            .map(|&(col, slot)| {
                let sc = view.cols[col];
                if let Some(ki) = key_src.iter().position(|&ksc| ksc == sc) {
                    (Err(ki), slot)
                } else {
                    (Ok(add(sc)), slot)
                }
            })
            .collect();

        ViewProbePlan {
            direct_src,
            lead,
            lead_src,
            doc_in,
            use_lookup_columns,
            use_lookup_all,
            use_read_own_batch,
            use_holds_batch,
            block_index,
            key_src,
            read_src,
            other_key_pos,
            eq_pos,
            test_pos,
            range_pos,
            bind_src,
        }
    }

    /// Returns `false` if duplicate key columns or `view.eqs` already contradict `key_vals`.
    #[inline]
    fn keys_consistent(&self, view: &HeldView, key_vals: &[i64]) -> bool {
        if self.direct_src {
            for &(ec, ev) in &view.eqs {
                for (ki, &sc) in self.key_src.iter().enumerate() {
                    if sc == ec && key_vals[ki] != ev {
                        return false;
                    }
                }
            }
        }
        if let Some(l) = self.lead {
            for (ki, &sc) in self.key_src.iter().enumerate() {
                if ki != l && sc == self.lead_src && key_vals[ki] != key_vals[l] {
                    return false;
                }
            }
        }
        true
    }

    #[inline]
    fn row_passes(&self, vals: &[i64], key_vals: &[i64], chunk: &FlatChunk, lane: usize, check_other_keys: bool, check_eqs: bool) -> bool {
        if check_other_keys && !self.other_key_pos.iter().all(|&(ki, p)| vals[p] == key_vals[ki]) {
            return false;
        }
        if check_eqs && !self.eq_pos.iter().all(|&(p, ev)| vals[p] == ev) {
            return false;
        }
        if !self.test_pos.iter().all(|&(a, b)| vals[a] == vals[b]) {
            return false;
        }
        if let Some((rp, r)) = self.range_pos
            && !range_match(vals[rp], r, Some((chunk, lane)))
        {
            return false;
        }
        true
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SortedLead {
    Handled,
    Skewed,
    None,
}

#[inline]
fn for_sorted_lead_cands(
    src: &dyn VtabSource,
    col: usize,
    val: i64,
    max_cands: usize,
    mut f: impl FnMut(usize) -> bool,
) -> SortedLead {
    if let Some(range) = src.sorted_range(col, val) {
        if range.len() > max_cands {
            return SortedLead::Skewed;
        }
        for r in range {
            if !f(r as usize) {
                break;
            }
        }
        return SortedLead::Handled;
    }
    if let Some(rows) = src.sorted_rows(col, val) {
        if rows.len() > max_cands {
            return SortedLead::Skewed;
        }
        for &r in rows {
            if !f(r as usize) {
                break;
            }
        }
        return SortedLead::Handled;
    }
    SortedLead::None
}

#[inline]
fn lookup_view_hash<'a>(
    rel: &HeldRel,
    view: &HeldView,
    view_indexes: &'a mut Vec<ViewHashIndex>,
    key_cols: &[usize],
) -> &'a ViewHashIndex {
    let idx = if let Some(pos) = view_indexes.iter().position(|vi| vi.cols == key_cols) {
        if !view_indexes[pos].is_built() {
            view_indexes[pos] = ViewHashIndex::get_or_build(rel, view, key_cols);
        }
        pos
    } else {
        view_indexes.push(ViewHashIndex::get_or_build(rel, view, key_cols));
        view_indexes.len() - 1
    };
    &view_indexes[idx]
}

/// Fast `HeldView` semi/anti probe using `holds`, `test_at`, `lookup_in`, `lookup_columns`, `lookup_all`,
/// `lookup_read_at` (with persistent `ProbeCursor` and `cursor.also`), and `ViewHashIndex` without forcing
/// `view.ids()` on constant-filtered views.
#[allow(clippy::too_many_arguments)]
fn exec_semi_or_anti_view(
    rel: &HeldRel,
    view: &HeldView,
    plan: &mut ViewProbePlan,
    cursor: &mut ProbeCursor,
    view_indexes: &mut Vec<ViewHashIndex>,
    keys: &[(usize, KeyPlan)],
    key_cols: &[usize],
    tests: &[(usize, usize)],
    range: Option<RangePlan>,
    neg: bool,
    chunk: &mut FlatChunk,
) -> (u64, u64) {
    let nk = keys.len();
    let mut kv_stack = [0i64; 8];
    let mut kv_dyn = if nk > 8 { vec![0i64; nk] } else { Vec::new() };
    let mut row_stack = [0i64; 16];
    let mut row_dyn = if plan.read_src.len() > 16 { vec![0i64; plan.read_src.len()] } else { Vec::new() };
    let mut memo = NO_MEMO;
    let mut probes = 0u64;
    let mut found_total = 0u64;
    let mut hash_hits = Vec::new();
    let known_empty = view.known_empty();
    let no_extra = tests.is_empty() && range.is_none();

    // Chunk-batched fast path 1: `holds_batch` (decision 0706 E5: e.g. `within(n, a)` over all live lanes at once).
    // Chunk-batched fast path 2: `read_own_batch` (decision 0706 E1: e.g. `kind(n, k)` / `docof(n, d)` / `nearest(n, a)`).
    let mut batch_decided = [2u8; CHUNK]; // 0 = false, 1 = true, 2 = unresolved (single-lane fallback)
    if !known_empty && (plan.use_holds_batch || plan.use_read_own_batch) {
        let mut live_lanes = [0usize; CHUNK];
        let mut n_live = 0usize;
        for wi in 0..LIVE_WORDS {
            let mut m = chunk.live[wi];
            let base = wi * 64;
            while m != 0 {
                let b = m.trailing_zeros() as usize;
                m &= m - 1;
                live_lanes[n_live] = base + b;
                n_live += 1;
            }
        }
        if n_live > 0 {
            if plan.use_holds_batch {
                let mut pairs = [0i64; CHUNK * 2];
                let mut out_flags = [2u8; CHUNK];
                let kp0 = keys[0].1;
                let kp1 = keys[1].1;
                for i in 0..n_live {
                    let l = live_lanes[i];
                    pairs[i * 2] = eval_key(chunk, l, kp0);
                    pairs[i * 2 + 1] = eval_key(chunk, l, kp1);
                }
                if view.src.holds_batch([plan.key_src[0], plan.key_src[1]], &pairs[..n_live * 2], &mut out_flags[..n_live]) {
                    for i in 0..n_live {
                        batch_decided[live_lanes[i]] = out_flags[i];
                    }
                }
            } else if plan.use_read_own_batch {
                let lead = plan.lead.unwrap();
                let lead_kp = keys[lead].1;
                let mut lead_vals = [0i64; CHUNK];
                for i in 0..n_live {
                    lead_vals[i] = eval_key(chunk, live_lanes[i], lead_kp);
                }
                let mcols = plan.read_src.len();
                let mut own_stack = [0i64; CHUNK * 4];
                let mut own_dyn = if mcols > 4 { vec![0i64; n_live * mcols] } else { Vec::new() };
                let own_out: &mut [i64] = if mcols <= 4 { &mut own_stack[..n_live * mcols] } else { &mut own_dyn[..] };
                let mut found = [2u8; CHUNK];
                if view.src.read_own_batch(plan.lead_src, &lead_vals[..n_live], &plan.read_src, own_out, &mut found[..n_live], cursor) {
                    for i in 0..n_live {
                        let lane = live_lanes[i];
                        match found[i] {
                            0 => batch_decided[lane] = 0,
                            1 => {
                                let key_vals: &mut [i64] = if nk <= 8 { &mut kv_stack[..nk] } else { &mut kv_dyn[..nk] };
                                for (ki, &(_, kp)) in keys.iter().enumerate() {
                                    key_vals[ki] = eval_key(chunk, lane, kp);
                                }
                                let ok = plan.keys_consistent(view, key_vals)
                                    && plan.row_passes(&own_out[i * mcols..(i + 1) * mcols], key_vals, chunk, lane, true, true);
                                batch_decided[lane] = u8::from(ok);
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    }

    // Pre-build `other_src` for `test_at` / `lookup_read_at` when `no_extra && plan.direct_src`.
    let mut other_src_arr = [0usize; 8];
    let mut other_key_idx_arr = [0usize; 8];
    let mut n_other_keys = 0usize;
    let mut n_other_total = 0usize;
    let can_direct_test = plan.direct_src && no_extra && plan.lead.is_some() && (nk - 1 + view.eqs.len() <= 8);
    if can_direct_test {
        let lead = plan.lead.unwrap();
        for (ki, &sc) in plan.key_src.iter().enumerate() {
            if ki != lead {
                other_src_arr[n_other_total] = sc;
                other_key_idx_arr[n_other_keys] = ki;
                n_other_keys += 1;
                n_other_total += 1;
            }
        }
        for &(ec, _) in &view.eqs {
            other_src_arr[n_other_total] = ec;
            n_other_total += 1;
        }
    }

    for wi in 0..LIVE_WORDS {
        let mut m = chunk.live[wi];
        let mut out_mask = 0u64;
        let base = wi * 64;
        while m != 0 {
            let b = m.trailing_zeros() as usize;
            m &= m - 1;
            let lane = base + b;
            probes += 1;
            let pre = batch_decided[lane];
            let matched = if pre != 2 {
                pre == 1
            } else {
            let key_vals: &mut [i64] = if nk <= 8 { &mut kv_stack[..nk] } else { &mut kv_dyn[..nk] };
            for (ki, &(_, kp)) in keys.iter().enumerate() {
                key_vals[ki] = eval_key(chunk, lane, kp);
            }

            if known_empty || !plan.keys_consistent(view, key_vals) {
                false
            } else if nk == 0 {
                // 0-key view existence check: stop at first surviving row.
                let mut hit = false;
                if plan.direct_src && view.ids.is_none() {
                    view.src.for_rows_in(0..view.src.len(), &plan.read_src, &mut |_r, vals| {
                        if plan.row_passes(vals, key_vals, chunk, lane, false, false) {
                            hit = true;
                            return false;
                        }
                        true
                    });
                } else {
                    let ids_opt = view.ids();
                    let count = ids_opt.map_or_else(|| view.src.len(), |ids| ids.len());
                    let rbuf: &mut [i64] = if plan.read_src.len() <= 16 {
                        &mut row_stack[..plan.read_src.len()]
                    } else {
                        &mut row_dyn[..]
                    };
                    for idx in 0..count {
                        if is_dead(rel, idx as u32) {
                            continue;
                        }
                        if !plan.read_src.is_empty() {
                            let sr = ids_opt.map_or(idx, |ids| ids[idx] as usize);
                            view.src.row_at_memo(sr, &plan.read_src, rbuf, &mut memo);
                        }
                        if plan.row_passes(rbuf, key_vals, chunk, lane, false, false) {
                            hit = true;
                            break;
                        }
                    }
                }
                hit
            } else {
                let mut decided: Option<bool> = None;

                // 1) `holds` (e.g. O(1) interval test for `within(n, a)` when all columns are bound).
                if plan.direct_src && no_extra && nk + view.eqs.len() <= 16 {
                    let mut pairs = [(0usize, 0i64); 16];
                    let mut np = 0usize;
                    for (ki, &sc) in plan.key_src.iter().enumerate() {
                        pairs[np] = (sc, key_vals[ki]);
                        np += 1;
                    }
                    for &ev in &view.eqs {
                        pairs[np] = ev;
                        np += 1;
                    }
                    decided = view.src.holds(&pairs[..np]);
                }

                // 2) `test_at` (direct O(1) bitset / node membership test with persistent `ProbeCursor`).
                if decided.is_none() && can_direct_test {
                    let lead = plan.lead.unwrap();
                    let mut want = [0i64; 8];
                    for j in 0..n_other_keys {
                        want[j] = key_vals[other_key_idx_arr[j]];
                    }
                    for (j, &(_, ev)) in view.eqs.iter().enumerate() {
                        want[n_other_keys + j] = ev;
                    }
                    decided = view.src.test_at(
                        plan.lead_src,
                        key_vals[lead],
                        &other_src_arr[..n_other_total],
                        &want[..n_other_total],
                        cursor,
                    );
                }

                // 3) `lookup_in` / `lookup_columns` / `lookup_all` when supported by the source.
                if decided.is_none() && plan.direct_src {
                    let mut used_lookup_all = false;
                    let cands_opt = if let Some((ki_col, ki_doc)) = plan.doc_in {
                        view.src.lookup_in(plan.key_src[ki_col], &[key_vals[ki_col]], key_vals[ki_doc])
                    } else if plan.use_lookup_columns {
                        view.src.lookup_columns(&plan.key_src, key_vals)
                    } else if plan.use_lookup_all && nk + view.eqs.len() <= 16 {
                        used_lookup_all = true;
                        let mut pairs = [(0usize, 0i64); 16];
                        let mut np = 0usize;
                        for (ki, &sc) in plan.key_src.iter().enumerate() {
                            pairs[np] = (sc, key_vals[ki]);
                            np += 1;
                        }
                        for &ev in &view.eqs {
                            pairs[np] = ev;
                            np += 1;
                        }
                        view.src.lookup_all(&pairs[..np])
                    } else {
                        None
                    };
                    if let Some(cands) = cands_opt {
                        let check_eqs = !used_lookup_all && !plan.eq_pos.is_empty();
                        let need_check = check_eqs
                            || if plan.doc_in.is_some() {
                                nk > 2 || !no_extra
                            } else {
                                !no_extra
                            };
                        if !need_check {
                            decided = Some(!cands.is_empty());
                        } else {
                            let rbuf: &mut [i64] = if plan.read_src.len() <= 16 {
                                &mut row_stack[..plan.read_src.len()]
                            } else {
                                &mut row_dyn[..]
                            };
                            let mut hit = false;
                            for r in cands {
                                if !plan.read_src.is_empty() {
                                    view.src.row_at_memo(r, &plan.read_src, rbuf, &mut memo);
                                }
                                if plan.row_passes(rbuf, key_vals, chunk, lane, plan.doc_in.is_some(), check_eqs) {
                                    hit = true;
                                    break;
                                }
                            }
                            decided = Some(hit);
                        }
                    }
                }

                // 3b) Shared in-block hash index (`vtab::Source::own_index` / `in_block().own_index`, O(1) across chunks).
                if decided.is_none()
                    && let Some((ib, idx_num)) = &plan.block_index
                {
                    let r = ib.relation();
                    let h = rerail_blocks::key_hash(key_vals);
                    let mut hit = false;
                    if no_extra {
                        r.group_of_tag(*idx_num, h, |id| {
                            if !hit && plan.key_src.iter().zip(key_vals.iter()).all(|(&sc, &kv)| r.own(id, sc) == kv) {
                                hit = true;
                            }
                        });
                    } else {
                        let rbuf: &mut [i64] = if plan.read_src.len() <= 16 {
                            &mut row_stack[..plan.read_src.len()]
                        } else {
                            &mut row_dyn[..]
                        };
                        r.group_of_tag(*idx_num, h, |id| {
                            if !hit && plan.key_src.iter().zip(key_vals.iter()).all(|(&sc, &kv)| r.own(id, sc) == kv) {
                                for (p, &sc) in plan.read_src.iter().enumerate() {
                                    rbuf[p] = r.own(id, sc);
                                }
                                if plan.row_passes(rbuf, key_vals, chunk, lane, false, false) {
                                    hit = true;
                                }
                            }
                        });
                    }
                    decided = Some(hit);
                }

                // 4) `lookup_read_at` (single streaming pass with persistent `ProbeCursor` & `cursor.also`).
                if decided.is_none() && plan.direct_src && plan.lead.is_some() && plan.read_src.len() <= 8 {
                    let lead = plan.lead.unwrap();
                    cursor.also = if let Some(&eq0) = view.eqs.first() {
                        Some(eq0)
                    } else if plan.other_key_pos.len() == 1 {
                        let (ki, p) = plan.other_key_pos[0];
                        Some((plan.read_src[p], key_vals[ki]))
                    } else {
                        None
                    };
                    let mut hit = false;
                    let ok = view.src.lookup_read_at(
                        plan.lead_src,
                        key_vals[lead],
                        &plan.read_src,
                        cursor,
                        &mut |_r, got| {
                            if !hit && plan.row_passes(got, key_vals, chunk, lane, true, true) {
                                hit = true;
                            }
                        },
                    );
                    cursor.also = None;
                    if ok {
                        decided = Some(hit);
                    }
                }

                // 5) Indexed `sorted_range` / `sorted_rows` / `lookup` fallback (with persistent `memo`, compact
                //    `read_src`, and adaptive promotion to `ViewHashIndex` on skewed multi-key probes).
                let skew_promote = nk >= 2 && !view.src.made_on_lookup();
                if decided.is_none()
                    && let Some(lead) = plan.lead
                    && !(skew_promote && view_indexes.iter().any(|vi| vi.cols == key_cols && vi.is_built()))
                {
                    let max_cands = if skew_promote { skew_max_cands(view.src.len()) } else { usize::MAX };
                    let rbuf: &mut [i64] = if plan.read_src.len() <= 16 {
                        &mut row_stack[..plan.read_src.len()]
                    } else {
                        &mut row_dyn[..]
                    };
                    let mut hit = false;
                    let mut rejected = 0usize;
                    let mut check_cand = |r: usize| -> bool {
                        if plan.direct_src {
                            if !plan.read_src.is_empty() {
                                view.src.row_at_memo(r, &plan.read_src, rbuf, &mut memo);
                            }
                            if plan.row_passes(rbuf, key_vals, chunk, lane, true, true) {
                                hit = true;
                                return false;
                            }
                            rejected += 1;
                        } else if let Some(ids) = view.ids() {
                            let Ok(idx) = ids.binary_search(&(r as u32)) else { return true };
                            if is_dead(rel, idx as u32) {
                                return true;
                            }
                            if !plan.read_src.is_empty() {
                                view.src.row_at_memo(r, &plan.read_src, rbuf, &mut memo);
                            }
                            if plan.row_passes(rbuf, key_vals, chunk, lane, true, false) {
                                hit = true;
                                return false;
                            }
                        } else {
                            if is_dead(rel, r as u32) {
                                return true;
                            }
                            if !plan.read_src.is_empty() {
                                view.src.row_at_memo(r, &plan.read_src, rbuf, &mut memo);
                            }
                            if plan.row_passes(rbuf, key_vals, chunk, lane, true, false) {
                                hit = true;
                                return false;
                            }
                        }
                        true
                    };
                    match for_sorted_lead_cands(&*view.src, plan.lead_src, key_vals[lead], max_cands, &mut check_cand) {
                        SortedLead::Handled => {
                            if plan.direct_src {
                                note_rejected_view(rel, view, view_indexes, key_cols, rejected);
                            }
                            decided = Some(hit);
                        }
                        SortedLead::Skewed => {}
                        SortedLead::None => {
                            if let Some(cands) = view.src.lookup(plan.lead_src, &[key_vals[lead]])
                                && cands.len() <= max_cands
                            {
                                for r in cands {
                                    if !check_cand(r) {
                                        break;
                                    }
                                }
                                if plan.direct_src {
                                    note_rejected_view(rel, view, view_indexes, key_cols, rejected);
                                }
                                decided = Some(hit);
                            }
                        }
                    }
                }
                if let Some(ans) = decided {
                    ans
                } else if let Some((ib, idx_num)) = plan.block_index.as_ref().cloned().or_else(|| {
                    let built = find_view_block_index(view, &plan.key_src, true);
                    if let Some(b) = &built {
                        plan.block_index = Some(b.clone());
                    }
                    built
                }) {
                    // 6a) Skew-promoted shared in-block hash index (reused lock-free across all subsequent lanes/chunks).
                    let r = ib.relation();
                    let h = rerail_blocks::key_hash(key_vals);
                    let mut hit = false;
                    if no_extra {
                        r.group_of_tag(idx_num, h, |id| {
                            if !hit && plan.key_src.iter().zip(key_vals.iter()).all(|(&sc, &kv)| r.own(id, sc) == kv) {
                                hit = true;
                            }
                        });
                    } else {
                        let rbuf: &mut [i64] = if plan.read_src.len() <= 16 {
                            &mut row_stack[..plan.read_src.len()]
                        } else {
                            &mut row_dyn[..]
                        };
                        r.group_of_tag(idx_num, h, |id| {
                            if !hit && plan.key_src.iter().zip(key_vals.iter()).all(|(&sc, &kv)| r.own(id, sc) == kv) {
                                for (p, &sc) in plan.read_src.iter().enumerate() {
                                    rbuf[p] = r.own(id, sc);
                                }
                                if plan.row_passes(rbuf, key_vals, chunk, lane, false, false) {
                                    hit = true;
                                }
                            }
                        });
                    }
                    hit
                } else {
                    // 6b) Unindexed / skew-promoted fallback: O(1) `ViewHashIndex` (already filtered `is_dead` and `view.eqs`).
                    hash_hits.clear();
                    let hi = lookup_view_hash(rel, view, view_indexes, key_cols);
                    hi.probe(key_vals, &mut hash_hits);
                    if no_extra {
                        !hash_hits.is_empty()
                    } else {
                        let rbuf: &mut [i64] = if plan.read_src.len() <= 16 {
                            &mut row_stack[..plan.read_src.len()]
                        } else {
                            &mut row_dyn[..]
                        };
                        let mut hit = false;
                        for &sr in &hash_hits {
                            if !plan.read_src.is_empty() {
                                view.src.row_at_memo(sr as usize, &plan.read_src, rbuf, &mut memo);
                            }
                            if plan.row_passes(rbuf, key_vals, chunk, lane, false, false) {
                                hit = true;
                                break;
                            }
                        }
                        hit
                    }
                }
            }
            };

            if matched {
                found_total += 1;
            }
            if matched != neg {
                out_mask |= 1u64 << b;
            }
        }
        chunk.live[wi] = out_mask;
    }
    (probes, found_total)
}

/// Probes a `HeldView` for one input lane and appends `binds.len()` i64 values per matching row into `out_binds`
/// in a single pass (`lookup_read_at` / `lookup_in` / `lookup_columns` / `lookup_all` / persistent `memo`),
/// returning the number of matching rows found. Never forces `view.ids()` when `plan.direct_src`.
#[allow(clippy::too_many_arguments)]
fn view_probe_collect_lane(
    rel: &HeldRel,
    view: &HeldView,
    plan: &mut ViewProbePlan,
    cursor: &mut ProbeCursor,
    view_indexes: &mut Vec<ViewHashIndex>,
    key_cols: &[usize],
    key_vals: &[i64],
    chunk: &FlatChunk,
    lane: usize,
    memo: &mut u32,
    row_buf: &mut [i64],
    hash_hits: &mut Vec<u32>,
    out_binds: &mut Vec<i64>,
) -> u64 {
    if view.known_empty() || !plan.keys_consistent(view, key_vals) {
        return 0;
    }
    let nk = key_cols.len();
    let mut emitted = 0u64;

    macro_rules! push_binds {
        ($vals:expr) => {{
            let vals: &[i64] = $vals;
            for &(bs, _) in &plan.bind_src {
                let v = match bs {
                    Ok(p) => vals[p],
                    Err(ki) => key_vals[ki],
                };
                out_binds.push(v);
            }
            emitted += 1;
        }};
    }

    if nk == 0 {
        if plan.direct_src && view.ids.is_none() {
            view.src.for_rows_in(0..view.src.len(), &plan.read_src, &mut |_r, vals| {
                if plan.row_passes(vals, key_vals, chunk, lane, false, false) {
                    push_binds!(vals);
                }
                true
            });
        } else {
            let ids_opt = view.ids();
            let count = ids_opt.map_or_else(|| view.src.len(), |ids| ids.len());
            for idx in 0..count {
                if is_dead(rel, idx as u32) {
                    continue;
                }
                if !plan.read_src.is_empty() {
                    let sr = ids_opt.map_or(idx, |ids| ids[idx] as usize);
                    view.src.row_at_memo(sr, &plan.read_src, row_buf, memo);
                }
                if plan.row_passes(row_buf, key_vals, chunk, lane, false, false) {
                    push_binds!(row_buf);
                }
            }
        }
        return emitted;
    }

    // 0) If a promoted `ViewHashIndex` was already built for `key_cols`, use it in O(1).
    if let Some(hi) = view_indexes.iter().find(|vi| vi.is_built() && vi.cols == key_cols) {
        hash_hits.clear();
        hi.probe(key_vals, hash_hits);
        for &sr in hash_hits.iter() {
            if !plan.read_src.is_empty() {
                view.src.row_at_memo(sr as usize, &plan.read_src, row_buf, memo);
            }
            if plan.row_passes(row_buf, key_vals, chunk, lane, false, false) {
                push_binds!(row_buf);
            }
        }
        return emitted;
    }

    // 1) `lookup_in` / `lookup_columns` / `lookup_all` when supported by the source.
    if plan.direct_src {
        let mut used_lookup_all = false;
        let cands_opt = if let Some((ki_col, ki_doc)) = plan.doc_in {
            view.src.lookup_in(plan.key_src[ki_col], &[key_vals[ki_col]], key_vals[ki_doc])
        } else if plan.use_lookup_columns {
            view.src.lookup_columns(&plan.key_src, key_vals)
        } else if plan.use_lookup_all && nk + view.eqs.len() <= 16 {
            used_lookup_all = true;
            let mut pairs = [(0usize, 0i64); 16];
            let mut np = 0usize;
            for (ki, &sc) in plan.key_src.iter().enumerate() {
                pairs[np] = (sc, key_vals[ki]);
                np += 1;
            }
            for &ev in &view.eqs {
                pairs[np] = ev;
                np += 1;
            }
            view.src.lookup_all(&pairs[..np])
        } else {
            None
        };
        if let Some(cands) = cands_opt {
            let check_other = plan.doc_in.is_some() && nk > 2;
            let check_eqs = !used_lookup_all && !plan.eq_pos.is_empty();
            let mut rejected = 0usize;
            for r in cands {
                if !plan.read_src.is_empty() {
                    view.src.row_at_memo(r, &plan.read_src, row_buf, memo);
                }
                if plan.row_passes(row_buf, key_vals, chunk, lane, check_other, check_eqs) {
                    push_binds!(row_buf);
                } else {
                    rejected += 1;
                }
            }
            note_rejected_view(rel, view, view_indexes, key_cols, rejected);
            return emitted;
        }
    }

    // 1b) Shared in-block hash index (`vtab::Source::own_index` / `in_block().own_index`, O(1) across chunks).
    if let Some((ib, idx_num)) = &plan.block_index {
        let r = ib.relation();
        let h = rerail_blocks::key_hash(key_vals);
        r.group_of_tag(*idx_num, h, |id| {
            if plan.key_src.iter().zip(key_vals.iter()).all(|(&sc, &kv)| r.own(id, sc) == kv) {
                for (p, &sc) in plan.read_src.iter().enumerate() {
                    row_buf[p] = r.own(id, sc);
                }
                if plan.row_passes(row_buf, key_vals, chunk, lane, false, false) {
                    push_binds!(row_buf);
                }
            }
        });
        return emitted;
    }

    // 2) `lookup_read_at` (single streaming pass directly from tape/index with persistent `ProbeCursor` & `cursor.also`).
    if plan.direct_src && let Some(lead) = plan.lead && plan.read_src.len() <= 8 {
        cursor.also = if let Some(&eq0) = view.eqs.first() {
            Some(eq0)
        } else if plan.other_key_pos.len() == 1 {
            let (ki, p) = plan.other_key_pos[0];
            Some((plan.read_src[p], key_vals[ki]))
        } else {
            None
        };
        let mut rejected = 0usize;
        let ok = view.src.lookup_read_at(
            plan.lead_src,
            key_vals[lead],
            &plan.read_src,
            cursor,
            &mut |_r, got| {
                if plan.row_passes(got, key_vals, chunk, lane, true, true) {
                    push_binds!(got);
                } else {
                    rejected += 1;
                }
            },
        );
        cursor.also = None;
        if ok {
            note_rejected_view(rel, view, view_indexes, key_cols, rejected);
            return emitted;
        }
    }

    // 3) Indexed `sorted_range` / `sorted_rows` / `lookup` fallback (compact `read_src`, persistent `memo`,
    //    2-competitive `note_rejected_view`, and adaptive promotion on skewed multi-key hub keys).
    let skew_promote = nk >= 2 && !view.src.made_on_lookup();
    if let Some(lead) = plan.lead
        && !(skew_promote && view_indexes.iter().any(|vi| vi.cols == key_cols && vi.is_built()))
    {
        let max_cands = if skew_promote { skew_max_cands(view.src.len()) } else { usize::MAX };
        let mut rejected = 0usize;
        let mut handle_cand = |r: usize| -> bool {
            if plan.direct_src {
                if !plan.read_src.is_empty() {
                    view.src.row_at_memo(r, &plan.read_src, row_buf, memo);
                }
                if plan.row_passes(row_buf, key_vals, chunk, lane, true, true) {
                    push_binds!(row_buf);
                } else {
                    rejected += 1;
                }
            } else if let Some(ids) = view.ids() {
                if let Ok(idx) = ids.binary_search(&(r as u32))
                    && !is_dead(rel, idx as u32)
                {
                    if !plan.read_src.is_empty() {
                        view.src.row_at_memo(r, &plan.read_src, row_buf, memo);
                    }
                    if plan.row_passes(row_buf, key_vals, chunk, lane, true, false) {
                        push_binds!(row_buf);
                    }
                }
            } else if !is_dead(rel, r as u32) {
                if !plan.read_src.is_empty() {
                    view.src.row_at_memo(r, &plan.read_src, row_buf, memo);
                }
                if plan.row_passes(row_buf, key_vals, chunk, lane, true, false) {
                    push_binds!(row_buf);
                }
            }
            true
        };
        match for_sorted_lead_cands(&*view.src, plan.lead_src, key_vals[lead], max_cands, &mut handle_cand) {
            SortedLead::Handled => {
                if plan.direct_src {
                    note_rejected_view(rel, view, view_indexes, key_cols, rejected);
                }
                return emitted;
            }
            SortedLead::Skewed => {}
            SortedLead::None => {
                if let Some(cands) = view.src.lookup(plan.lead_src, &[key_vals[lead]])
                    && cands.len() <= max_cands
                {
                    for r in cands {
                        handle_cand(r);
                    }
                    if plan.direct_src {
                        note_rejected_view(rel, view, view_indexes, key_cols, rejected);
                    }
                    return emitted;
                }
            }
        }
    }

    // 4a) Skew-promoted shared in-block hash index (reused lock-free across all subsequent lanes/chunks).
    if let Some((ib, idx_num)) = find_view_block_index(view, &plan.key_src, true) {
        let r = ib.relation();
        let h = rerail_blocks::key_hash(key_vals);
        r.group_of_tag(idx_num, h, |id| {
            if plan.key_src.iter().zip(key_vals.iter()).all(|(&sc, &kv)| r.own(id, sc) == kv) {
                for (p, &sc) in plan.read_src.iter().enumerate() {
                    row_buf[p] = r.own(id, sc);
                }
                if plan.row_passes(row_buf, key_vals, chunk, lane, false, false) {
                    push_binds!(row_buf);
                }
            }
        });
        plan.block_index = Some((ib, idx_num));
        return emitted;
    }

    // 4b) Unindexed `ViewHashIndex` fallback (`src_row`s already filtered by `is_dead` and `view.eqs`).
    hash_hits.clear();
    let hi = lookup_view_hash(rel, view, view_indexes, key_cols);
    hi.probe(key_vals, hash_hits);
    for &sr in hash_hits.iter() {
        if !plan.read_src.is_empty() {
            view.src.row_at_memo(sr as usize, &plan.read_src, row_buf, memo);
        }
        if plan.row_passes(row_buf, key_vals, chunk, lane, false, false) {
            push_binds!(row_buf);
        }
    }
    emitted
}

/// Probes a `HeldView` returning matching **`src_row: u32`** source row indices (used by `exec_agg` / `exec_str_join`).
/// Never forces `view.ids()` when `direct_src` (`rel.ndead == 0 && (view.ids.is_none() || !view.eqs.is_empty())`).
fn probe_held_view(
    rel: &HeldRel,
    view_indexes: &mut Vec<ViewHashIndex>,
    cursor: &mut ProbeCursor,
    key_cols: &[usize],
    key_vals: &[i64],
    matches: &mut Vec<u32>,
) {
    let Some(view) = &rel.view else { return };
    if view.known_empty() {
        return;
    }
    let direct_src = rel.ndead == 0 && (view.ids.is_none() || !view.eqs.is_empty());
    if key_cols.is_empty() {
        if direct_src && view.ids.is_none() {
            matches.extend(0..view.src.len() as u32);
        } else {
            let ids_opt = view.ids();
            let count = ids_opt.map_or_else(|| view.src.len(), |ids| ids.len());
            for idx in 0..count {
                if !is_dead(rel, idx as u32) {
                    let sr = ids_opt.map_or(idx as u32, |ids| ids[idx]);
                    matches.push(sr);
                }
            }
        }
        return;
    }
    let plan = ViewProbePlan::new(rel, view, key_cols, &[], &[], None);
    if !plan.keys_consistent(view, key_vals) {
        return;
    }
    let nk = key_cols.len();
    let mut row_stack = [0i64; 16];
    let mut row_dyn = if plan.read_src.len() > 16 { vec![0i64; plan.read_src.len()] } else { Vec::new() };
    let rbuf: &mut [i64] = if plan.read_src.len() <= 16 {
        &mut row_stack[..plan.read_src.len()]
    } else {
        &mut row_dyn[..]
    };
    let mut memo = NO_MEMO;

    if let Some(hi) = view_indexes.iter().find(|vi| vi.is_built() && vi.cols == key_cols) {
        hi.probe(key_vals, matches);
        return;
    }

    if direct_src {
        let mut used_lookup_all = false;
        let cands_opt = if let Some((ki_col, ki_doc)) = plan.doc_in {
            view.src.lookup_in(plan.key_src[ki_col], &[key_vals[ki_col]], key_vals[ki_doc])
        } else if plan.use_lookup_columns {
            view.src.lookup_columns(&plan.key_src, key_vals)
        } else if plan.use_lookup_all && nk + view.eqs.len() <= 16 {
            used_lookup_all = true;
            let mut pairs = [(0usize, 0i64); 16];
            let mut np = 0usize;
            for (ki, &sc) in plan.key_src.iter().enumerate() {
                pairs[np] = (sc, key_vals[ki]);
                np += 1;
            }
            for &ev in &view.eqs {
                pairs[np] = ev;
                np += 1;
            }
            view.src.lookup_all(&pairs[..np])
        } else {
            None
        };
        if let Some(cands) = cands_opt {
            let check_other = plan.doc_in.is_some() && nk > 2;
            let check_eqs = !used_lookup_all && !plan.eq_pos.is_empty();
            let mut rejected = 0usize;
            for r in cands {
                if check_other || check_eqs {
                    view.src.row_at_memo(r, &plan.read_src, rbuf, &mut memo);
                    if (check_other && !plan.other_key_pos.iter().all(|&(ki, p)| rbuf[p] == key_vals[ki]))
                        || (check_eqs && !plan.eq_pos.iter().all(|&(p, ev)| rbuf[p] == ev))
                    {
                        rejected += 1;
                        continue;
                    }
                }
                matches.push(r as u32);
            }
            note_rejected_view(rel, view, view_indexes, key_cols, rejected);
            return;
        }
        if let Some((ib, idx_num)) = &plan.block_index {
            let r = ib.relation();
            let h = rerail_blocks::key_hash(key_vals);
            r.group_of_tag(*idx_num, h, |id| {
                if plan.key_src.iter().zip(key_vals.iter()).all(|(&sc, &kv)| r.own(id, sc) == kv) {
                    matches.push(id);
                }
            });
            return;
        }
        if let Some(lead) = plan.lead && plan.read_src.len() <= 8 {
            cursor.also = if let Some(&eq0) = view.eqs.first() {
                Some(eq0)
            } else if plan.other_key_pos.len() == 1 {
                let (ki, p) = plan.other_key_pos[0];
                Some((plan.read_src[p], key_vals[ki]))
            } else {
                None
            };
            let mut rejected = 0usize;
            let ok = view.src.lookup_read_at(
                plan.lead_src,
                key_vals[lead],
                &plan.read_src,
                cursor,
                &mut |r, got| {
                    if plan.other_key_pos.iter().all(|&(ki, p)| got[p] == key_vals[ki])
                        && plan.eq_pos.iter().all(|&(p, ev)| got[p] == ev)
                    {
                        matches.push(r as u32);
                    } else {
                        rejected += 1;
                    }
                },
            );
            cursor.also = None;
            if ok {
                note_rejected_view(rel, view, view_indexes, key_cols, rejected);
                return;
            }
        }
    }

    let skew_promote = nk >= 2 && !view.src.made_on_lookup();
    if let Some(lead) = plan.lead
        && !(skew_promote && view_indexes.iter().any(|vi| vi.cols == key_cols && vi.is_built()))
    {
        let max_cands = if skew_promote { skew_max_cands(view.src.len()) } else { usize::MAX };
        let mut rejected = 0usize;
        let mut handle_cand = |r: usize| -> bool {
            if direct_src {
                if !plan.read_src.is_empty() {
                    view.src.row_at_memo(r, &plan.read_src, rbuf, &mut memo);
                }
                if plan.other_key_pos.iter().all(|&(ki, p)| rbuf[p] == key_vals[ki])
                    && plan.eq_pos.iter().all(|&(p, ev)| rbuf[p] == ev)
                {
                    matches.push(r as u32);
                } else {
                    rejected += 1;
                }
            } else if let Some(ids) = view.ids() {
                if let Ok(idx) = ids.binary_search(&(r as u32))
                    && !is_dead(rel, idx as u32)
                {
                    if !plan.read_src.is_empty() {
                        view.src.row_at_memo(r, &plan.read_src, rbuf, &mut memo);
                    }
                    if plan.other_key_pos.iter().all(|&(ki, p)| rbuf[p] == key_vals[ki]) {
                        matches.push(r as u32);
                    }
                }
            } else if !is_dead(rel, r as u32) {
                if !plan.read_src.is_empty() {
                    view.src.row_at_memo(r, &plan.read_src, rbuf, &mut memo);
                }
                if plan.other_key_pos.iter().all(|&(ki, p)| rbuf[p] == key_vals[ki]) {
                    matches.push(r as u32);
                }
            }
            true
        };
        match for_sorted_lead_cands(&*view.src, plan.lead_src, key_vals[lead], max_cands, &mut handle_cand) {
            SortedLead::Handled => {
                if direct_src {
                    note_rejected_view(rel, view, view_indexes, key_cols, rejected);
                }
                return;
            }
            SortedLead::Skewed => {}
            SortedLead::None => {
                if let Some(cands) = view.src.lookup(plan.lead_src, &[key_vals[lead]])
                    && cands.len() <= max_cands
                {
                    for r in cands {
                        handle_cand(r);
                    }
                    if direct_src {
                        note_rejected_view(rel, view, view_indexes, key_cols, rejected);
                    }
                    return;
                }
            }
        }
    }

    if let Some((ib, idx_num)) = find_view_block_index(view, &plan.key_src, true) {
        let r = ib.relation();
        let h = rerail_blocks::key_hash(key_vals);
        r.group_of_tag(idx_num, h, |id| {
            if plan.key_src.iter().zip(key_vals.iter()).all(|(&sc, &kv)| r.own(id, sc) == kv) {
                matches.push(id);
            }
        });
        return;
    }

    let hi = lookup_view_hash(rel, view, view_indexes, key_cols);
    hi.probe(key_vals, matches);
}

#[inline]
fn partition_point_range(mut lo: u32, mut hi: u32, mut pred: impl FnMut(u32) -> bool) -> u32 {
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if pred(mid) {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

#[inline]
fn cmp_rows(rows: &rerail_logic_core::code_rule_dsl::facts::rows::Rows, id: u32, cols: &[usize], key: &[i64]) -> Ordering {
    for (&c, &v) in cols.iter().zip(key) {
        let o = rows.get(id, c).cmp(&v);
        if o != Ordering::Equal {
            return o;
        }
    }
    Ordering::Equal
}

#[inline]
fn read_src_val<R: RunAt + ?Sized>(ctx: &ConeRuntimeCtx<'_, R>, src: ProbeSrc, id: u32, col: usize, src_rows: bool, memo: &mut u32) -> i64 {
    match src {
        ProbeSrc::HeadFull(h) | ProbeSrc::HeadDelta(h) => ctx.locals.get(h).map_or(0, |l| l.get(id, col)),
        ProbeSrc::Input(i) => {
            let rel = &ctx.inputs[i];
            if let Some(v) = &rel.view {
                // `probe_held_view` and `ViewHashIndex` always yield actual `src_row: u32` (never forcing `v.ids()`).
                let _ = src_rows;
                v.src.value_memo(id as usize, v.cols[col], memo)
            } else {
                rel.rows.get(id, col)
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn exec_semi_or_anti<R: RunAt + ?Sized>(
    ctx: &mut ConeRuntimeCtx<'_, R>,
    pi: usize,
    op_idx: usize,
    src: ProbeSrc,
    form: Form,
    keys: &[(usize, KeyPlan)],
    tests: &[(usize, usize)],
    range: Option<RangePlan>,
    neg: bool,
    chunk: &mut FlatChunk,
) {
    let nk = keys.len();
    let mut kc_stack = [0usize; 8];
    let kc_dyn: Vec<usize>;
    let key_cols: &[usize] = if nk <= 8 {
        for (i, &(c, _)) in keys.iter().enumerate() {
            kc_stack[i] = c;
        }
        &kc_stack[..nk]
    } else {
        kc_dyn = keys.iter().map(|&(c, _)| c).collect();
        &kc_dyn
    };

    if let ProbeSrc::Input(inp_idx) = src
        && ctx.inputs[inp_idx].view.is_some()
    {
        let rel = Arc::clone(&ctx.inputs[inp_idx]);
        let view = Arc::clone(rel.view.as_ref().unwrap());
        let mut plan = ctx.take_view_probe_plan(pi, op_idx, &rel, &view, key_cols, &[], tests, range);
        let (probes, found_total) = exec_semi_or_anti_view(
            &rel,
            &view,
            &mut plan,
            &mut ctx.input_view_cursors[inp_idx],
            &mut ctx.input_view_indexes[inp_idx],
            keys,
            key_cols,
            tests,
            range,
            neg,
            chunk,
        );
        ctx.put_view_probe_plan(pi, op_idx, plan);
        observe_probe(ctx, src, key_cols, probes, found_total, true);
        return;
    }

    // Fast path: hoist `HeadFull` order lookup and key permutation outside the 1,024-lane loop when no extra
    // post-filters or dead rows need materializing matched IDs.
    if let ProbeSrc::HeadFull(h) = src
        && tests.is_empty()
        && range.is_none()
        && nk > 0
        && nk <= 8
        && ctx.locals.get(h).is_some_and(|loc| loc.ndead == 0)
    {
        let hashed = form == Form::SearchHashLed;
        let in_rec = ctx.in_recursive;
        let mut probes = 0u64;
        let mut found_total = 0u64;
        if let Some(loc) = ctx.locals.get_mut(h) {
            let limit = if in_rec { loc.round_start } else { loc.len() };
            let oi = loc.ensure_order_upto(key_cols, hashed, limit);
            let ord = &loc.orders[oi];
            let ord_cols = &ord.cols[..nk];
            let mut perm = [0usize; 8];
            let identity = ord_cols == key_cols;
            if !identity {
                for (pos, &oc) in ord_cols.iter().enumerate() {
                    perm[pos] = key_cols.iter().position(|&c| c == oc).unwrap_or(0);
                }
            }
            let id_range = if ord.upto > limit { Some((0, limit)) } else { None };
            let mut kv_stack = [0i64; 8];
            let mut reordered = [0i64; 8];
            for wi in 0..LIVE_WORDS {
                let mut m = chunk.live[wi];
                let mut out_mask = 0u64;
                let base = wi * 64;
                while m != 0 {
                    let b = m.trailing_zeros() as usize;
                    m &= m - 1;
                    let lane = base + b;
                    for (ki, &(_, kp)) in keys.iter().enumerate() {
                        kv_stack[ki] = eval_key(chunk, lane, kp);
                    }
                    let kv: &[i64] = if identity {
                        &kv_stack[..nk]
                    } else {
                        for pos in 0..nk {
                            reordered[pos] = kv_stack[perm[pos]];
                        }
                        &reordered[..nk]
                    };
                    probes += 1;
                    let matched = ord.exists(&loc.rows, kv, id_range);
                    if matched {
                        found_total += 1;
                    }
                    if matched != neg {
                        out_mask |= 1u64 << b;
                    }
                }
                chunk.live[wi] = out_mask;
            }
        }
        observe_probe(ctx, src, key_cols, probes, found_total, true);
        return;
    }

    let mut kv_stack = [0i64; 8];
    let mut kv_dyn = if nk > 8 { vec![0i64; nk] } else { Vec::new() };
    let mut matches = ctx.take_u32();
    let mut memo = NO_MEMO;
    let mut probes = 0u64;
    let mut found_total = 0u64;

    for wi in 0..LIVE_WORDS {
        let mut m = chunk.live[wi];
        let mut out_mask = 0u64;
        let base = wi * 64;
        while m != 0 {
            let b = m.trailing_zeros() as usize;
            m &= m - 1;
            let lane = base + b;
            let key_vals: &mut [i64] = if nk <= 8 { &mut kv_stack[..nk] } else { &mut kv_dyn[..nk] };
            for (ki, &(_, kp)) in keys.iter().enumerate() {
                key_vals[ki] = eval_key(chunk, lane, kp);
            }
            probes += 1;
            let src_rows = probe_source(ctx, src, form, key_cols, key_vals, &mut matches, &mut memo);
            let mut matched = false;
            for &id in &matches {
                let ok = tests.iter().all(|&(a, b)| read_src_val(ctx, src, id, a, src_rows, &mut memo) == read_src_val(ctx, src, id, b, src_rows, &mut memo))
                    && range.is_none_or(|r| range_match(read_src_val(ctx, src, id, r.col, src_rows, &mut memo), r, Some((chunk, lane))));
                if ok {
                    matched = true;
                    found_total += 1;
                    break;
                }
            }
            if matched != neg {
                out_mask |= 1u64 << b;
            }
        }
        chunk.live[wi] = out_mask;
    }
    ctx.put_u32(matches);
    observe_probe(ctx, src, key_cols, probes, found_total, true);
}

#[allow(clippy::too_many_arguments)]
fn exec_probe_join<R: RunAt + ?Sized>(
    ctx: &mut ConeRuntimeCtx<'_, R>,
    pi: usize,
    op_idx: usize,
    src: ProbeSrc,
    form: Form,
    keys: &[(usize, KeyPlan)],
    binds: &[(usize, usize)],
    tests: &[(usize, usize)],
    range: Option<RangePlan>,
    chunk: &mut FlatChunk,
    jit: &dyn JitRegistry,
) -> anyhow::Result<bool> {
    let nslots = ctx.plan.pipelines[pi].nslots;
    let nk = keys.len();
    let mut kc_stack = [0usize; 8];
    let kc_dyn: Vec<usize>;
    let key_cols: &[usize] = if nk <= 8 {
        for (i, &(c, _)) in keys.iter().enumerate() {
            kc_stack[i] = c;
        }
        &kc_stack[..nk]
    } else {
        kc_dyn = keys.iter().map(|&(c, _)| c).collect();
        &kc_dyn
    };

    if let ProbeSrc::Input(inp_idx) = src
        && ctx.inputs[inp_idx].view.is_some()
    {
        let rel = Arc::clone(&ctx.inputs[inp_idx]);
        let view = Arc::clone(rel.view.as_ref().unwrap());
        let mut plan = ctx.take_view_probe_plan(pi, op_idx, &rel, &view, key_cols, binds, tests, range);
        let mut kv_stack = [0i64; 8];
        let mut kv_dyn = if nk > 8 { vec![0i64; nk] } else { Vec::new() };
        let mut row_stack = [0i64; 16];
        let mut row_dyn = if plan.read_src.len() > 16 { vec![0i64; plan.read_src.len()] } else { Vec::new() };
        let mut memo = NO_MEMO;
        let mut probes = 0u64;
        let mut found_total = 0u64;
        let nb = binds.len();

        // Chunk-batched fast path (`read_own_batch`, decision 0706 E1): look up all live lanes' 1-to-1 id keys in one
        // batch call. When every lane resolves 1-to-1 (`found[i] <= 1`, the 99.9% case for `kind`/`parent`/`tape`/
        // `docof`/`field`/`text`), mutate `chunk` in-place with zero `ChunkBuf` copy or recursion!
        if plan.use_read_own_batch && !view.known_empty() {
            let mut live_lanes = [0usize; CHUNK];
            let mut n_live = 0usize;
            for wi in 0..LIVE_WORDS {
                let mut m = chunk.live[wi];
                let base = wi * 64;
                while m != 0 {
                    let b = m.trailing_zeros() as usize;
                    m &= m - 1;
                    live_lanes[n_live] = base + b;
                    n_live += 1;
                }
            }
            if n_live > 0 {
                let lead = plan.lead.unwrap();
                let lead_kp = keys[lead].1;
                let mut lead_vals = [0i64; CHUNK];
                for i in 0..n_live {
                    lead_vals[i] = eval_key(chunk, live_lanes[i], lead_kp);
                }
                let mcols = plan.read_src.len();
                let mut own_stack = [0i64; CHUNK * 4];
                let mut own_dyn = if mcols > 4 { vec![0i64; n_live * mcols] } else { Vec::new() };
                let own_out: &mut [i64] = if mcols <= 4 { &mut own_stack[..n_live * mcols] } else { &mut own_dyn[..] };
                let mut found = [2u8; CHUNK];
                if view.src.read_own_batch(
                    plan.lead_src,
                    &lead_vals[..n_live],
                    &plan.read_src,
                    own_out,
                    &mut found[..n_live],
                    &mut ctx.input_view_cursors[inp_idx],
                ) {
                    probes = n_live as u64;
                    let all_single = found[..n_live].iter().all(|&f| f <= 1);
                    if all_single {
                        let mut new_live = [0u64; LIVE_WORDS];
                        for i in 0..n_live {
                            if found[i] != 1 {
                                continue;
                            }
                            let lane = live_lanes[i];
                            let key_vals: &mut [i64] = if nk <= 8 { &mut kv_stack[..nk] } else { &mut kv_dyn[..nk] };
                            for (ki, &(_, kp)) in keys.iter().enumerate() {
                                key_vals[ki] = eval_key(chunk, lane, kp);
                            }
                            let vals = &own_out[i * mcols..(i + 1) * mcols];
                            if plan.keys_consistent(&view, key_vals)
                                && plan.row_passes(vals, key_vals, chunk, lane, true, true)
                            {
                                found_total += 1;
                                for &(bs, slot) in &plan.bind_src {
                                    let v = match bs {
                                        Ok(p) => vals[p],
                                        Err(ki) => key_vals[ki],
                                    };
                                    chunk.set(slot, lane, v);
                                }
                                new_live[lane >> 6] |= 1u64 << (lane & 63);
                            }
                        }
                        chunk.live = new_live;
                        ctx.put_view_probe_plan(pi, op_idx, plan);
                        observe_probe(ctx, src, key_cols, probes, found_total, false);
                        return Ok(true);
                    }
                    let mut hash_hits = ctx.take_u32();
                    let mut out_binds = ctx.take_i64();
                    let mut child = ChunkBuf::new(nslots);
                    let mut out_lane = 0usize;
                    let mut res = Ok(());
                    for i in 0..n_live {
                        let lane = live_lanes[i];
                        match found[i] {
                            0 => {}
                            1 => {
                                let key_vals: &mut [i64] = if nk <= 8 { &mut kv_stack[..nk] } else { &mut kv_dyn[..nk] };
                                for (ki, &(_, kp)) in keys.iter().enumerate() {
                                    key_vals[ki] = eval_key(chunk, lane, kp);
                                }
                                let vals = &own_out[i * mcols..(i + 1) * mcols];
                                if plan.keys_consistent(&view, key_vals)
                                    && plan.row_passes(vals, key_vals, chunk, lane, true, true)
                                {
                                    found_total += 1;
                                    let dst = child.as_chunk_mut();
                                    dst.copy_lane_from(out_lane, chunk, lane, nslots);
                                    for &(bs, slot) in &plan.bind_src {
                                        let v = match bs {
                                            Ok(p) => vals[p],
                                            Err(ki) => key_vals[ki],
                                        };
                                        dst.set(slot, out_lane, v);
                                    }
                                    out_lane += 1;
                                    if out_lane == CHUNK {
                                        if let Err(e) = run_steps(ctx, pi, op_idx + 1, child.as_chunk_mut(), jit) {
                                            res = Err(e);
                                            break;
                                        }
                                        child.as_chunk_mut().clear();
                                        out_lane = 0;
                                    }
                                }
                            }
                            _ => {
                                let key_vals: &mut [i64] = if nk <= 8 { &mut kv_stack[..nk] } else { &mut kv_dyn[..nk] };
                                for (ki, &(_, kp)) in keys.iter().enumerate() {
                                    key_vals[ki] = eval_key(chunk, lane, kp);
                                }
                                out_binds.clear();
                                let rbuf: &mut [i64] = if mcols <= 16 { &mut row_stack[..mcols] } else { &mut row_dyn[..] };
                                let n_found = view_probe_collect_lane(
                                    &rel,
                                    &view,
                                    &mut plan,
                                    &mut ctx.input_view_cursors[inp_idx],
                                    &mut ctx.input_view_indexes[inp_idx],
                                    key_cols,
                                    key_vals,
                                    chunk,
                                    lane,
                                    &mut memo,
                                    rbuf,
                                    &mut hash_hits,
                                    &mut out_binds,
                                );
                                found_total += n_found;
                                for mi in 0..(n_found as usize) {
                                    let dst = child.as_chunk_mut();
                                    dst.copy_lane_from(out_lane, chunk, lane, nslots);
                                    let off = mi * nb;
                                    for (bi, &(_, slot)) in binds.iter().enumerate() {
                                        dst.set(slot, out_lane, out_binds[off + bi]);
                                    }
                                    out_lane += 1;
                                    if out_lane == CHUNK {
                                        if let Err(e) = run_steps(ctx, pi, op_idx + 1, child.as_chunk_mut(), jit) {
                                            res = Err(e);
                                            break;
                                        }
                                        child.as_chunk_mut().clear();
                                        out_lane = 0;
                                    }
                                }
                                if res.is_err() {
                                    break;
                                }
                            }
                        }
                    }
                    ctx.put_view_probe_plan(pi, op_idx, plan);
                    ctx.put_u32(hash_hits);
                    ctx.put_i64(out_binds);
                    res?;
                    observe_probe(ctx, src, key_cols, probes, found_total, false);
                    if out_lane > 0 {
                        run_steps(ctx, pi, op_idx + 1, child.as_chunk_mut(), jit)?;
                    }
                    return Ok(false);
                }
            }
        }

        let mut hash_hits = ctx.take_u32();
        let mut out_binds = ctx.take_i64();
        let mut child = ChunkBuf::new(nslots);
        let mut out_lane = 0usize;
        let mut res = Ok(());
        'view_words: for wi in 0..LIVE_WORDS {
            let mut m = chunk.live[wi];
            let base = wi * 64;
            while m != 0 {
                let b = m.trailing_zeros() as usize;
                m &= m - 1;
                let lane = base + b;
                let key_vals: &mut [i64] = if nk <= 8 { &mut kv_stack[..nk] } else { &mut kv_dyn[..nk] };
                for (ki, &(_, kp)) in keys.iter().enumerate() {
                    key_vals[ki] = eval_key(chunk, lane, kp);
                }
                probes += 1;
                out_binds.clear();
                let rbuf: &mut [i64] = if plan.read_src.len() <= 16 {
                    &mut row_stack[..plan.read_src.len()]
                } else {
                    &mut row_dyn[..]
                };
                let n_found = view_probe_collect_lane(
                    &rel,
                    &view,
                    &mut plan,
                    &mut ctx.input_view_cursors[inp_idx],
                    &mut ctx.input_view_indexes[inp_idx],
                    key_cols,
                    key_vals,
                    chunk,
                    lane,
                    &mut memo,
                    rbuf,
                    &mut hash_hits,
                    &mut out_binds,
                );
                found_total += n_found;
                for mi in 0..(n_found as usize) {
                    let dst = child.as_chunk_mut();
                    dst.copy_lane_from(out_lane, chunk, lane, nslots);
                    let off = mi * nb;
                    for (bi, &(_, slot)) in binds.iter().enumerate() {
                        dst.set(slot, out_lane, out_binds[off + bi]);
                    }
                    out_lane += 1;
                    if out_lane == CHUNK {
                        if let Err(e) = run_steps(ctx, pi, op_idx + 1, child.as_chunk_mut(), jit) {
                            res = Err(e);
                            break 'view_words;
                        }
                        child.as_chunk_mut().clear();
                        out_lane = 0;
                    }
                }
            }
        }
        ctx.put_view_probe_plan(pi, op_idx, plan);
        ctx.put_u32(hash_hits);
        ctx.put_i64(out_binds);
        res?;
        observe_probe(ctx, src, key_cols, probes, found_total, false);
        if out_lane > 0 {
            run_steps(ctx, pi, op_idx + 1, child.as_chunk_mut(), jit)?;
        }
        return Ok(false);
    }

    let mut kv_stack = [0i64; 8];
    let mut kv_dyn = if nk > 8 { vec![0i64; nk] } else { Vec::new() };
    let mut matches = ctx.take_u32();
    let mut memo = NO_MEMO;
    let mut child = ChunkBuf::new(nslots);
    let mut out_lane = 0usize;
    let mut probes = 0u64;
    let mut found_total = 0u64;

    for wi in 0..LIVE_WORDS {
        let mut m = chunk.live[wi];
        let base = wi * 64;
        while m != 0 {
            let b = m.trailing_zeros() as usize;
            m &= m - 1;
            let lane = base + b;
            let key_vals: &mut [i64] = if nk <= 8 { &mut kv_stack[..nk] } else { &mut kv_dyn[..nk] };
            for (ki, &(_, kp)) in keys.iter().enumerate() {
                key_vals[ki] = eval_key(chunk, lane, kp);
            }
            probes += 1;
            let src_rows = probe_source(ctx, src, form, key_cols, key_vals, &mut matches, &mut memo);
            for &id in &matches {
                if !tests.iter().all(|&(a, b)| read_src_val(ctx, src, id, a, src_rows, &mut memo) == read_src_val(ctx, src, id, b, src_rows, &mut memo)) {
                    continue;
                }
                if let Some(r) = range
                    && !range_match(read_src_val(ctx, src, id, r.col, src_rows, &mut memo), r, Some((chunk, lane)))
                {
                    continue;
                }
                found_total += 1;
                let dst = child.as_chunk_mut();
                dst.copy_lane_from(out_lane, chunk, lane, nslots);
                for &(col, slot) in binds {
                    dst.set(slot, out_lane, read_src_val(ctx, src, id, col, src_rows, &mut memo));
                }
                out_lane += 1;
                if out_lane == CHUNK {
                    run_steps(ctx, pi, op_idx + 1, child.as_chunk_mut(), jit)?;
                    child.as_chunk_mut().clear();
                    out_lane = 0;
                }
            }
        }
    }
    ctx.put_u32(matches);
    observe_probe(ctx, src, key_cols, probes, found_total, false);
    if out_lane > 0 {
        run_steps(ctx, pi, op_idx + 1, child.as_chunk_mut(), jit)?;
    }
    Ok(false)
}

/// Non-forcing row count for `observe_probe`: never initializes a lazy `HeldView::ids` `OnceLock`.
#[inline]
fn observed_rel_rows(rel: &HeldRel) -> u64 {
    match &rel.view {
        None => rel.n as u64,
        Some(v) => match &v.ids {
            None => v.src.estimated_len() as u64,
            Some(cell) => cell.get().map_or_else(|| v.src.estimated_len() as u64, |ids| ids.len() as u64),
        },
    }
}

fn observe_probe<R: RunAt + ?Sized>(ctx: &mut ConeRuntimeCtx<'_, R>, src: ProbeSrc, key_cols: &[usize], probes: u64, found: u64, test: bool) {
    if probes == 0 || key_cols.is_empty() {
        return;
    }
    if let ProbeSrc::Input(i) = src {
        let rel = Arc::clone(&ctx.inputs[i]);
        if !rel.base {
            if let Some(name) = rel.name.as_deref() {
                ctx.at.observe(ReadSeen { rel: name, k: rel.k, cols: key_cols, probes, found, test, class: true, rows: observed_rel_rows(&rel) });
            }
        }
    }
}

fn exec_cat<R: RunAt + ?Sized>(ctx: &mut ConeRuntimeCtx<'_, R>, chunk: &mut FlatChunk, out: usize, a: KeyPlan, b: KeyPlan, bind: bool) {
    for wi in 0..LIVE_WORDS {
        let mut m = chunk.live[wi];
        let mut out_mask = 0u64;
        let base = wi * 64;
        while m != 0 {
            let bit = m.trailing_zeros() as usize;
            m &= m - 1;
            let l = base + bit;
            let sa = ctx.at.text(eval_key(chunk, l, a));
            let sb = ctx.at.text(eval_key(chunk, l, b));
            let joined = if sa.is_empty() { sb } else { format!("{sa}.{sb}") };
            let id = ctx.at.atom(&joined);
            if bind {
                chunk.set(out, l, id);
                out_mask |= 1u64 << bit;
            } else if chunk.get(out, l) == id {
                out_mask |= 1u64 << bit;
            }
        }
        chunk.live[wi] = out_mask;
    }
}

#[allow(clippy::too_many_arguments)]
fn exec_split<R: RunAt + ?Sized>(
    ctx: &mut ConeRuntimeCtx<'_, R>,
    pi: usize,
    op_idx: usize,
    chunk: &FlatChunk,
    whole: KeyPlan,
    a: Option<usize>,
    b: Option<usize>,
    ka: KeyPlan,
    kb: KeyPlan,
    last: bool,
    jit: &dyn JitRegistry,
) -> anyhow::Result<()> {
    let nslots = ctx.plan.pipelines[pi].nslots;
    let mut child = ChunkBuf::new(nslots);
    let mut out_lane = 0usize;
    for wi in 0..LIVE_WORDS {
        let mut m = chunk.live[wi];
        let base = wi * 64;
        while m != 0 {
            let bit = m.trailing_zeros() as usize;
            m &= m - 1;
            let l = base + bit;
            let w = ctx.at.text(eval_key(chunk, l, whole));
            let splits: Vec<Option<usize>> = if last {
                match w.rfind('.') {
                    None => vec![None],
                    Some(0) => Vec::new(),
                    Some(p) => vec![Some(p)],
                }
            } else {
                std::iter::once(None)
                    .chain(w.match_indices('.').filter(|(i, _)| *i > 0).map(|(i, _)| Some(i)))
                    .collect()
            };
            for p in splits {
                let (sa, sb) = match p {
                    Some(i) => (&w[..i], &w[i + 1..]),
                    None => ("", w.as_str()),
                };
                let va = ctx.at.atom(sa);
                let vb = ctx.at.atom(sb);
                if a.is_none() && va != eval_key(chunk, l, ka) {
                    continue;
                }
                if b.is_none() && vb != eval_key(chunk, l, kb) {
                    continue;
                }
                let dst = child.as_chunk_mut();
                dst.copy_lane_from(out_lane, chunk, l, nslots);
                if let Some(s) = a {
                    dst.set(s, out_lane, va);
                }
                if let Some(s) = b {
                    dst.set(s, out_lane, vb);
                }
                out_lane += 1;
                if out_lane == CHUNK {
                    run_steps(ctx, pi, op_idx + 1, child.as_chunk_mut(), jit)?;
                    child.as_chunk_mut().clear();
                    out_lane = 0;
                }
            }
        }
    }
    if out_lane > 0 {
        run_steps(ctx, pi, op_idx + 1, child.as_chunk_mut(), jit)?;
    }
    Ok(())
}

fn exec_func<R: RunAt + ?Sized>(
    ctx: &mut ConeRuntimeCtx<'_, R>,
    chunk: &mut FlatChunk,
    name: &str,
    args: &[KeyPlan],
    out: usize,
    bind: bool,
) -> anyhow::Result<()> {
    use rerail_exec::plan_at::catalogue::{EvalVal, eval_func, node_read};
    let is_node_read = node_read(name);
    for wi in 0..LIVE_WORDS {
        let mut m = chunk.live[wi];
        let mut out_mask = 0u64;
        let base = wi * 64;
        while m != 0 {
            let bit = m.trailing_zeros() as usize;
            m &= m - 1;
            let l = base + bit;
            let vals: Vec<i64> = args.iter().map(|&k| eval_key(chunk, l, k)).collect();
            let eval = if is_node_read {
                vals.first().and_then(|&n| ctx.at.node_read(name, n, &vals[1..]))
            } else {
                eval_func(name, &vals, |a| ctx.at.text(a))
            };
            let res: Option<i64> = match eval {
                Some(EvalVal::Int(n)) => Some(n),
                Some(EvalVal::Text(s)) => Some(ctx.at.atom(&s)),
                None => None,
            };
            if let Some(v) = res {
                if bind {
                    chunk.set(out, l, v);
                    out_mask |= 1u64 << bit;
                } else if chunk.get(out, l) == v {
                    out_mask |= 1u64 << bit;
                }
            }
        }
        chunk.live[wi] = out_mask;
    }
    Ok(())
}

fn exec_text_test<R: RunAt + ?Sized>(
    ctx: &mut ConeRuntimeCtx<'_, R>,
    chunk: &mut FlatChunk,
    op: &str,
    s: KeyPlan,
    p: KeyPlan,
    want: bool,
) -> anyhow::Result<()> {
    for wi in 0..LIVE_WORDS {
        let mut m = chunk.live[wi];
        let mut out_mask = 0u64;
        let base = wi * 64;
        while m != 0 {
            let bit = m.trailing_zeros() as usize;
            m &= m - 1;
            let l = base + bit;
            let text = ctx.at.text(eval_key(chunk, l, s));
            let pat = ctx.at.text(eval_key(chunk, l, p));
            let hit = rerail_exec::plan_at::catalogue::eval_text_test(op, &text, &pat);
            if hit == want {
                out_mask |= 1u64 << bit;
            }
        }
        chunk.live[wi] = out_mask;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn exec_agg<R: RunAt + ?Sized>(
    ctx: &mut ConeRuntimeCtx<'_, R>,
    chunk: &mut FlatChunk,
    src: ProbeSrc,
    form: Form,
    keys: &[(usize, KeyPlan)],
    tests: &[(usize, usize)],
    col: Option<usize>,
    kind: AggKind,
    out: usize,
    bind: bool,
    bound: Option<(KeyPlan, bool)>,
) {
    let key_cols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
    let mut key_vals = vec![0i64; keys.len()];
    let mut matches = Vec::new();
    let mut memo = NO_MEMO;
    for wi in 0..LIVE_WORDS {
        let mut m = chunk.live[wi];
        let mut out_mask = 0u64;
        let base = wi * 64;
        while m != 0 {
            let bit = m.trailing_zeros() as usize;
            m &= m - 1;
            let l = base + bit;
            for (ki, &(_, kp)) in keys.iter().enumerate() {
                key_vals[ki] = eval_key(chunk, l, kp);
            }
            let src_rows = probe_source(ctx, src, form, &key_cols, &key_vals, &mut matches, &mut memo);
            let mut count = 0i64;
            let mut sum = 0i64;
            let mut prod = 1i64;
            let mut best: Option<i64> = None;
            let bval = bound.map(|(k, inc)| (eval_key(chunk, l, k), inc));
            for &id in &matches {
                if !tests.iter().all(|&(a, b)| read_src_val(ctx, src, id, a, src_rows, &mut memo) == read_src_val(ctx, src, id, b, src_rows, &mut memo)) {
                    continue;
                }
                let v = col.map_or(1, |c| read_src_val(ctx, src, id, c, src_rows, &mut memo));
                if let Some((bv, strict)) = bval {
                    let ok = match kind {
                        AggKind::Min => if strict { v > bv } else { v >= bv },
                        AggKind::Max => if strict { v < bv } else { v <= bv },
                        _ => true,
                    };
                    if !ok {
                        continue;
                    }
                }
                count += 1;
                sum = sum.wrapping_add(v);
                prod = prod.saturating_mul(v);
                best = Some(match (best, kind) {
                    (None, _) => v,
                    (Some(cur), AggKind::Min) => cur.min(v),
                    (Some(cur), AggKind::Max) => cur.max(v),
                    (Some(cur), _) => cur,
                });
            }
            let val = match kind {
                AggKind::Count => Some(count),
                AggKind::Sum => Some(sum),
                AggKind::Product => Some(prod),
                AggKind::Exists => Some(i64::from(count > 0)),
                AggKind::Min | AggKind::Max => best,
                AggKind::OrderedJoin => None,
            };
            if let Some(v) = val {
                if bind {
                    chunk.set(out, l, v);
                    out_mask |= 1u64 << bit;
                } else if chunk.get(out, l) == v {
                    out_mask |= 1u64 << bit;
                }
            }
        }
        chunk.live[wi] = out_mask;
    }
}

#[allow(clippy::too_many_arguments)]
fn exec_str_join<R: RunAt + ?Sized>(
    ctx: &mut ConeRuntimeCtx<'_, R>,
    chunk: &mut FlatChunk,
    src: ProbeSrc,
    keys: &[(usize, KeyPlan)],
    tests: &[(usize, usize)],
    x: (usize, bool),
    by: &[(usize, bool)],
    sep: i64,
    out: usize,
    bind: bool,
) {
    let key_cols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
    let mut key_vals = vec![0i64; keys.len()];
    let mut matches = Vec::new();
    let mut memo = NO_MEMO;
    let sep_s = ctx.at.text(sep);
    for wi in 0..LIVE_WORDS {
        let mut m = chunk.live[wi];
        let mut out_mask = 0u64;
        let base = wi * 64;
        while m != 0 {
            let bit = m.trailing_zeros() as usize;
            m &= m - 1;
            let l = base + bit;
            for (ki, &(_, kp)) in keys.iter().enumerate() {
                key_vals[ki] = eval_key(chunk, l, kp);
            }
            #[derive(PartialEq, Eq, PartialOrd, Ord)]
            enum SortKey {
                Num(i64),
                Text(String),
            }
            let form = if key_cols.is_empty() { Form::All } else { Form::SearchKeyLed };
            let src_rows = probe_source(ctx, src, form, &key_cols, &key_vals, &mut matches, &mut memo);
            let mut items: Vec<(Vec<SortKey>, String)> = Vec::new();
            for &id in &matches {
                if !tests.iter().all(|&(a, b)| read_src_val(ctx, src, id, a, src_rows, &mut memo) == read_src_val(ctx, src, id, b, src_rows, &mut memo)) {
                    continue;
                }
                let sort_k: Vec<SortKey> = by
                    .iter()
                    .chain(std::iter::once(&x))
                    .map(|&(c, is_text)| {
                        let v = read_src_val(ctx, src, id, c, src_rows, &mut memo);
                        if is_text { SortKey::Text(ctx.at.text(v)) } else { SortKey::Num(v) }
                    })
                    .collect();
                let v = read_src_val(ctx, src, id, x.0, src_rows, &mut memo);
                let s = if x.1 { ctx.at.text(v) } else { v.to_string() };
                items.push((sort_k, s));
            }
            items.sort();
            items.dedup();
            let joined: String = items.into_iter().map(|(_, s)| s).collect::<Vec<_>>().join(&sep_s);
            let atom = ctx.at.atom(&joined);
            if bind {
                chunk.set(out, l, atom);
                out_mask |= 1u64 << bit;
            } else if chunk.get(out, l) == atom {
                out_mask |= 1u64 << bit;
            }
        }
        chunk.live[wi] = out_mask;
    }
}

/// Evaluates `pipeline.sink`: either materializes distinct rows into `LocalRel[head]` or streams chunks directly into
/// the downstream consumer pipeline (`SinkPlan::Stream`) with zero intermediate allocation.
fn emit_sink<R: RunAt + ?Sized>(
    ctx: &mut ConeRuntimeCtx<'_, R>,
    p: &PipelinePlan,
    chunk: &FlatChunk,
    jit: &dyn JitRegistry,
) -> anyhow::Result<()> {
    match &p.sink {
        SinkPlan::Head { head, out, emit } => {
            let k = out.len();
            let is_lat = ctx.locals.get(*head).is_some_and(LocalRel::is_lattice);
            let has_cat = out.iter().any(|t| matches!(t, TermPlan::Cat(..)));
            if !is_lat && !has_cat && k > 0 {
                let has_const = out.iter().any(|t| matches!(t, TermPlan::Const(_)));
                if !has_const && k <= 16 {
                    let mut slices: [&[i64]; 16] = [&[]; 16];
                    for (i, term) in out.iter().enumerate() {
                        let TermPlan::Slot(s) = *term else { unreachable!() };
                        slices[i] = chunk.col(s);
                    }
                    if let Some(loc) = ctx.locals.get_mut(*head) {
                        loc.push_chunk_unique(&slices[..k], &chunk.live);
                    }
                } else {
                    let mut const_bufs: Vec<[i64; CHUNK]> = Vec::new();
                    for term in out {
                        if let TermPlan::Const(v) = *term {
                            const_bufs.push([v; CHUNK]);
                        }
                    }
                    let mut slices: Vec<&[i64]> = Vec::with_capacity(k);
                    let mut ci = 0usize;
                    for term in out {
                        match *term {
                            TermPlan::Slot(s) => slices.push(chunk.col(s)),
                            TermPlan::Const(_) => {
                                slices.push(&const_bufs[ci]);
                                ci += 1;
                            }
                            TermPlan::Cat(..) => unreachable!(),
                        }
                    }
                    if let Some(loc) = ctx.locals.get_mut(*head) {
                        loc.push_chunk_unique(&slices, &chunk.live);
                    }
                }
            } else {
                let mut stack_row = [0i64; 32];
                let mut dyn_row = if k > 32 { vec![0i64; k] } else { Vec::new() };
                for wi in 0..LIVE_WORDS {
                    let mut m = chunk.live[wi];
                    let base = wi * 64;
                    while m != 0 {
                        let b = m.trailing_zeros() as usize;
                        m &= m - 1;
                        let lane = base + b;
                        let row: &mut [i64] = if k <= 32 { &mut stack_row[..k] } else { &mut dyn_row[..k] };
                        for (ci, term) in out.iter().enumerate() {
                            row[ci] = eval_term(ctx, chunk, lane, *term);
                        }
                        if is_lat {
                            let at = &*ctx.at;
                            if let Some(loc) = ctx.locals.get_mut(*head) {
                                loc.fold_row(row, &|c| at.text(c));
                            }
                        } else if let Some(loc) = ctx.locals.get_mut(*head) {
                            loc.push_unique(row);
                        }
                    }
                }
            }
            ctx.at.count().run(*emit);
        }
        SinkPlan::Stream { consumer, out, target_binds, target_consts, target_tests } => {
            let consumer = *consumer;
            let c_slots = ctx.plan.pipelines[consumer].nslots;
            let k = out.len();
            let mut next = ChunkBuf::new(c_slots);
            let mut out_lane = 0usize;
            let mut stack_row = [0i64; 32];
            let mut dyn_row = if k > 32 { vec![0i64; k] } else { Vec::new() };
            for wi in 0..LIVE_WORDS {
                let mut m = chunk.live[wi];
                let base = wi * 64;
                while m != 0 {
                    let b = m.trailing_zeros() as usize;
                    m &= m - 1;
                    let lane = base + b;
                    let row: &mut [i64] = if k <= 32 { &mut stack_row[..k] } else { &mut dyn_row[..k] };
                    for (ci, term) in out.iter().enumerate() {
                        row[ci] = eval_term(ctx, chunk, lane, *term);
                    }
                    if !target_consts.iter().all(|&(c, v)| row[c] == v) {
                        continue;
                    }
                    if !target_tests.iter().all(|&(a, b)| row[a] == row[b]) {
                        continue;
                    }
                    let dst = next.as_chunk_mut();
                    for &(col, slot) in target_binds {
                        dst.set(slot, out_lane, row[col]);
                    }
                    dst.set_live(out_lane);
                    out_lane += 1;
                    if out_lane == CHUNK {
                        run_steps(ctx, consumer, 1, next.as_chunk_mut(), jit)?;
                        next.as_chunk_mut().clear();
                        out_lane = 0;
                    }
                }
            }
            if out_lane > 0 {
                run_steps(ctx, consumer, 1, next.as_chunk_mut(), jit)?;
            }
        }
    }
    Ok(())
}

#[inline]
fn eval_term<R: RunAt + ?Sized>(ctx: &mut ConeRuntimeCtx<'_, R>, chunk: &FlatChunk, lane: usize, term: TermPlan) -> i64 {
    match term {
        TermPlan::Slot(s) => chunk.get(s, lane),
        TermPlan::Const(v) => v,
        TermPlan::Cat(a, b) => {
            let sa = ctx.at.text(chunk.get(a, lane));
            let sb = ctx.at.text(chunk.get(b, lane));
            let s = if sa.is_empty() { sb } else { format!("{sa}.{sb}") };
            ctx.at.atom(&s)
        }
    }
}

/// Tier 2 whole-cone JIT trampoline: scans up to `CHUNK` rows of root pipeline `pi` into `chunk`, advancing `*cursor`.
unsafe extern "C" fn jit_scan_next<R: RunAt + ?Sized>(
    ctx_raw: *mut u8,
    pi: u32,
    cursor: *mut u64,
    chunk_ptr: *mut FlatChunk,
) -> i32 {
    // SAFETY: called from Cranelift `ConeJitFn` with valid pointers created in `run_cone_state`.
    let ctx = unsafe { &mut *ctx_raw.cast::<ConeRuntimeCtx<'_, R>>() };
    let chunk = unsafe { &mut *chunk_ptr };
    let cur = unsafe { &mut *cursor };
    let p = &ctx.plan.pipelines[pi as usize];
    let OpPlan::Scan { src, binds, consts, tests, range, .. } = &p.ops[0] else {
        return -1;
    };
    chunk.clear();
    match *src {
        ScanSrc::Input(i) => {
            let rel = &ctx.inputs[i];
            let (start_id, end_id) = ranged_scan_bounds(rel, *range);
            let (start_id, end_id) = ctx.scan_window.clamp(start_id, end_id);
            let mut id = if *cur == 0 { start_id } else { (*cur as u32).max(start_id) };
            if id >= end_id {
                return 0;
            }
            if rel.ndead == 0 && consts.is_empty() && tests.is_empty() && range.is_none() {
                let len = ((end_id - id) as usize).min(CHUNK);
                for &(col, slot) in binds {
                    rel.rows.read_range(col, id, &mut chunk.col_mut(slot)[..len]);
                }
                chunk.set_live_prefix(len);
                *cur = u64::from(id + len as u32);
                return len as i32;
            }
            let mut lane = 0usize;
            while id < end_id && lane < CHUNK {
                let ok = !is_dead(rel, id)
                    && consts.iter().all(|&(c, v)| rel.rows.get(id, c) == v)
                    && tests.iter().all(|&(a, b)| rel.rows.get(id, a) == rel.rows.get(id, b))
                    && range.is_none_or(|r| range_match(rel.rows.get(id, r.col), r, None));
                if ok {
                    for &(col, slot) in binds {
                        chunk.set(slot, lane, rel.rows.get(id, col));
                    }
                    chunk.set_live(lane);
                    lane += 1;
                }
                id += 1;
            }
            *cur = u64::from(id);
            lane as i32
        }
        ScanSrc::HeadFull(h) => {
            let Some(loc) = ctx.locals.get(h) else { return 0 };
            let (start_id, end_id) = ctx.scan_window.clamp(0, loc.n);
            let mut id = if *cur == 0 { start_id } else { (*cur as u32).max(start_id) };
            if id >= end_id {
                return 0;
            }
            if loc.ndead == 0 && consts.is_empty() && tests.is_empty() && range.is_none() {
                let len = ((end_id - id) as usize).min(CHUNK);
                for &(col, slot) in binds {
                    loc.rows.read_range(col, id, &mut chunk.col_mut(slot)[..len]);
                }
                chunk.set_live_prefix(len);
                *cur = u64::from(id + len as u32);
                return len as i32;
            }
            let mut lane = 0usize;
            while id < end_id && lane < CHUNK {
                let ok = !loc.is_dead(id)
                    && consts.iter().all(|&(c, v)| loc.get(id, c) == v)
                    && tests.iter().all(|&(a, b)| loc.get(id, a) == loc.get(id, b))
                    && range.is_none_or(|r| range_match(loc.get(id, r.col), r, None));
                if ok {
                    for &(col, slot) in binds {
                        chunk.set(slot, lane, loc.get(id, col));
                    }
                    chunk.set_live(lane);
                    lane += 1;
                }
                id += 1;
            }
            *cur = u64::from(id);
            lane as i32
        }
        _ => -1,
    }
}

/// Tier 2 whole-cone JIT trampoline: executes an in-place `Semi` or `Anti` probe at `(pi, op_idx)` over `chunk`.
unsafe extern "C" fn jit_semi_anti<R: RunAt + ?Sized>(
    ctx_raw: *mut u8,
    pi: u32,
    op_idx: u32,
    chunk_ptr: *mut FlatChunk,
) -> i32 {
    // SAFETY: called from Cranelift `ConeJitFn` with valid pointers created in `run_cone_state`.
    let ctx = unsafe { &mut *ctx_raw.cast::<ConeRuntimeCtx<'_, R>>() };
    let chunk = unsafe { &mut *chunk_ptr };
    let OpPlan::Probe { src, form, keys, tests, range, neg, semi, .. } = &ctx.plan.pipelines[pi as usize].ops[op_idx as usize] else {
        return 0;
    };
    debug_assert!(*neg || *semi);
    exec_semi_or_anti(ctx, pi as usize, op_idx as usize, *src, *form, keys, tests, *range, *neg, chunk);
    chunk.live_count() as i32
}

/// Tier 2 whole-cone JIT trampoline: expands an inner `Probe` at `(pi, op_idx)` into child chunks and invokes the
/// Cranelift-compiled native continuation `cont(vtable, child_chunk)` on every filled batch.
/// Carefully drops the `&mut ConeRuntimeCtx` borrow before each `cont` call so there is zero mutable aliasing.
unsafe extern "C" fn jit_probe_expand<R: RunAt + ?Sized>(
    vtable_raw: *mut u8,
    pi: u32,
    op_idx: u32,
    chunk_ptr: *const FlatChunk,
    cont: JitContFn,
) -> i32 {
    // SAFETY: `vtable_raw` points to the live `JitConeVtable` created on the stack in `run_cone_state`.
    let ctx_raw = unsafe { (*vtable_raw.cast::<JitConeVtable>()).ctx };
    let chunk = unsafe { &*chunk_ptr };
    let (nslots, child_slots, nk, src, form, range) = {
        let ctx = unsafe { &*ctx_raw.cast::<ConeRuntimeCtx<'_, R>>() };
        let p = &ctx.plan.pipelines[pi as usize];
        let OpPlan::Probe { src, form, keys, range, .. } = &p.ops[op_idx as usize] else {
            return -1;
        };
        (p.nslots, (chunk.nslots as usize).max(p.nslots), keys.len(), *src, *form, *range)
    };
    let mut kv_stack = [0i64; 8];
    let mut kv_dyn = if nk > 8 { vec![0i64; nk] } else { Vec::new() };
    let mut kc_stack = [0usize; 8];
    let mut kc_dyn = if nk > 8 { vec![0usize; nk] } else { Vec::new() };
    {
        let ctx = unsafe { &*ctx_raw.cast::<ConeRuntimeCtx<'_, R>>() };
        let OpPlan::Probe { keys, .. } = &ctx.plan.pipelines[pi as usize].ops[op_idx as usize] else {
            return -1;
        };
        let key_cols: &mut [usize] = if nk <= 8 { &mut kc_stack[..nk] } else { &mut kc_dyn[..nk] };
        for (i, &(c, _)) in keys.iter().enumerate() {
            key_cols[i] = c;
        }
    }
    let key_cols: &[usize] = if nk <= 8 { &kc_stack[..nk] } else { &kc_dyn[..nk] };
    // Fast path for `HeldView` probes inside Tier 2 JIT cones (`lookup_read_at` / `ProbeCursor`, single pass).
    let view_fast = if let ProbeSrc::Input(inp_idx) = src {
        let ctx = unsafe { &mut *ctx_raw.cast::<ConeRuntimeCtx<'_, R>>() };
        if let Some(view) = &ctx.inputs[inp_idx].view {
            let OpPlan::Probe { binds, tests, .. } = &ctx.plan.pipelines[pi as usize].ops[op_idx as usize] else {
                return -1;
            };
            let rel = Arc::clone(&ctx.inputs[inp_idx]);
            let v = Arc::clone(view);
            let plan = ctx.take_view_probe_plan(pi as usize, op_idx as usize, &rel, &v, key_cols, binds, tests, range);
            let bind_slots: Vec<usize> = binds.iter().map(|&(_, s)| s).collect();
            Some((inp_idx, rel, v, plan, bind_slots))
        } else {
            None
        }
    } else {
        None
    };
    if let Some((inp_idx, rel, view, mut plan, bind_slots)) = view_fast {
        let nb = bind_slots.len();
        let mut row_stack = [0i64; 16];
        let mut row_dyn = if plan.read_src.len() > 16 { vec![0i64; plan.read_src.len()] } else { Vec::new() };
        let mut memo = NO_MEMO;
        let mut hash_hits = Vec::new();
        let mut out_binds = Vec::new();
        let mut child = ChunkBuf::new(child_slots);
        let mut out_lane = 0usize;
        let mut probes = 0u64;
        let mut found_total = 0u64;

        for wi in 0..LIVE_WORDS {
            let mut m = chunk.live[wi];
            let base = wi * 64;
            while m != 0 {
                let b = m.trailing_zeros() as usize;
                m &= m - 1;
                let lane = base + b;
                let key_vals: &mut [i64] = if nk <= 8 { &mut kv_stack[..nk] } else { &mut kv_dyn[..nk] };
                let n_found = {
                    let ctx = unsafe { &mut *ctx_raw.cast::<ConeRuntimeCtx<'_, R>>() };
                    let OpPlan::Probe { keys, .. } = &ctx.plan.pipelines[pi as usize].ops[op_idx as usize] else {
                        ctx.put_view_probe_plan(pi as usize, op_idx as usize, plan);
                        return -1;
                    };
                    for (ki, &(_, kp)) in keys.iter().enumerate() {
                        key_vals[ki] = eval_key(chunk, lane, kp);
                    }
                    probes += 1;
                    out_binds.clear();
                    let rbuf: &mut [i64] = if plan.read_src.len() <= 16 {
                        &mut row_stack[..plan.read_src.len()]
                    } else {
                        &mut row_dyn[..]
                    };
                    view_probe_collect_lane(
                        &rel,
                        &view,
                        &mut plan,
                        &mut ctx.input_view_cursors[inp_idx],
                        &mut ctx.input_view_indexes[inp_idx],
                        key_cols,
                        key_vals,
                        chunk,
                        lane,
                        &mut memo,
                        rbuf,
                        &mut hash_hits,
                        &mut out_binds,
                    )
                };
                found_total += n_found;
                for mi in 0..(n_found as usize) {
                    let dst = child.as_chunk_mut();
                    dst.copy_lane_from(out_lane, chunk, lane, nslots);
                    let off = mi * nb;
                    for (bi, &slot) in bind_slots.iter().enumerate() {
                        dst.set(slot, out_lane, out_binds[off + bi]);
                    }
                    out_lane += 1;
                    if out_lane == CHUNK {
                        let rc = unsafe { cont(vtable_raw, child.as_chunk_mut() as *mut FlatChunk) };
                        if rc != 0 {
                            let ctx = unsafe { &mut *ctx_raw.cast::<ConeRuntimeCtx<'_, R>>() };
                            ctx.put_view_probe_plan(pi as usize, op_idx as usize, plan);
                            return rc;
                        }
                        child.as_chunk_mut().clear();
                        out_lane = 0;
                    }
                }
            }
        }
        let ctx = unsafe { &mut *ctx_raw.cast::<ConeRuntimeCtx<'_, R>>() };
        ctx.put_view_probe_plan(pi as usize, op_idx as usize, plan);
        if out_lane > 0 {
            let rc = unsafe { cont(vtable_raw, child.as_chunk_mut() as *mut FlatChunk) };
            if rc != 0 {
                return rc;
            }
        }
        let ctx = unsafe { &mut *ctx_raw.cast::<ConeRuntimeCtx<'_, R>>() };
        observe_probe(ctx, src, key_cols, probes, found_total, false);
        return 0;
    }

    let mut matches = Vec::new();
    let mut child = ChunkBuf::new(child_slots);
    let mut out_lane = 0usize;
    let mut probes = 0u64;
    let mut found_total = 0u64;
    let mut memo = NO_MEMO;

    for wi in 0..LIVE_WORDS {
        let mut m = chunk.live[wi];
        let base = wi * 64;
        while m != 0 {
            let b = m.trailing_zeros() as usize;
            m &= m - 1;
            let lane = base + b;
            let key_vals: &mut [i64] = if nk <= 8 { &mut kv_stack[..nk] } else { &mut kv_dyn[..nk] };
            let src_rows = {
                let ctx = unsafe { &mut *ctx_raw.cast::<ConeRuntimeCtx<'_, R>>() };
                let OpPlan::Probe { keys, .. } = &ctx.plan.pipelines[pi as usize].ops[op_idx as usize] else {
                    return -1;
                };
                for (ki, &(_, kp)) in keys.iter().enumerate() {
                    key_vals[ki] = eval_key(chunk, lane, kp);
                }
                probes += 1;
                probe_source(ctx, src, form, key_cols, key_vals, &mut matches, &mut memo)
            };
            let mut mi = 0usize;
            while mi < matches.len() {
                let mut filled = false;
                {
                    let ctx = unsafe { &mut *ctx_raw.cast::<ConeRuntimeCtx<'_, R>>() };
                    let OpPlan::Probe { binds, tests, .. } = &ctx.plan.pipelines[pi as usize].ops[op_idx as usize] else {
                        return -1;
                    };
                    while mi < matches.len() {
                        let id = matches[mi];
                        mi += 1;
                        if !tests.iter().all(|&(a, b)| read_src_val(ctx, src, id, a, src_rows, &mut memo) == read_src_val(ctx, src, id, b, src_rows, &mut memo)) {
                            continue;
                        }
                        if let Some(r) = range
                            && !range_match(read_src_val(ctx, src, id, r.col, src_rows, &mut memo), r, Some((chunk, lane)))
                        {
                            continue;
                        }
                        found_total += 1;
                        let dst = child.as_chunk_mut();
                        dst.copy_lane_from(out_lane, chunk, lane, nslots);
                        for &(col, slot) in binds {
                            dst.set(slot, out_lane, read_src_val(ctx, src, id, col, src_rows, &mut memo));
                        }
                        out_lane += 1;
                        if out_lane == CHUNK {
                            filled = true;
                            break;
                        }
                    }
                }
                if filled {
                    let rc = unsafe { cont(vtable_raw, child.as_chunk_mut() as *mut FlatChunk) };
                    if rc != 0 {
                        return rc;
                    }
                    child.as_chunk_mut().clear();
                    out_lane = 0;
                }
            }
        }
    }
    if out_lane > 0 {
        let rc = unsafe { cont(vtable_raw, child.as_chunk_mut() as *mut FlatChunk) };
        if rc != 0 {
            return rc;
        }
    }
    let ctx = unsafe { &mut *ctx_raw.cast::<ConeRuntimeCtx<'_, R>>() };
    observe_probe(ctx, src, key_cols, probes, found_total, false);
    0
}

/// Tier 2 whole-cone JIT trampoline: emits `chunk`'s live rows into root pipeline `pi`'s `SinkPlan::Head`.
unsafe extern "C" fn jit_emit_head<R: RunAt + ?Sized>(
    ctx_raw: *mut u8,
    pi: u32,
    chunk_ptr: *const FlatChunk,
) -> i32 {
    // SAFETY: called from Cranelift `ConeJitFn` with valid pointers created in `run_cone_state`.
    let ctx = unsafe { &mut *ctx_raw.cast::<ConeRuntimeCtx<'_, R>>() };
    let chunk = unsafe { &*chunk_ptr };
    let p = &ctx.plan.pipelines[pi as usize];
    match emit_sink(ctx, p, chunk, &NoJit) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

/// Tier 2 whole-cone JIT trampoline: advances working head rounds after an acyclic stage.
unsafe extern "C" fn jit_advance_all<R: RunAt + ?Sized>(ctx_raw: *mut u8) -> i32 {
    // SAFETY: called from Cranelift `ConeJitFn` with valid pointer created in `run_cone_state`.
    let ctx = unsafe { &mut *ctx_raw.cast::<ConeRuntimeCtx<'_, R>>() };
    let _ = ctx.locals.advance_all();
    0
}

/// Tier 2 whole-cone JIT trampoline: resolves a shared `TapeHandle` for `tape_id` into `*out`.
unsafe extern "C" fn jit_tape_handle<R: RunAt + ?Sized>(
    ctx_raw: *mut u8,
    tape_id: u32,
    out: *mut TapeHandle,
) -> i32 {
    // SAFETY: called from Cranelift `ConeJitFn` with valid `ctx_raw` and stack-allocated `out`.
    let ctx = unsafe { &*ctx_raw.cast::<ConeRuntimeCtx<'_, R>>() };
    if let Some(h) = ctx.at.tape_handle(tape_id as usize) {
        unsafe { *out = h };
        1
    } else {
        0
    }
}

/// Tier 2 whole-cone JIT trampoline: executes an expanding `OpPlan::TapeAxis` (`Children`/`Descendants`/`Ancestors`)
/// and streams filled child `FlatChunk`s into the Cranelift continuation `cont(vtable, child_chunk)`.
unsafe extern "C" fn jit_tape_expand<R: RunAt + ?Sized>(
    vtable_raw: *mut u8,
    pi: u32,
    op_idx: u32,
    chunk_ptr: *const FlatChunk,
    cont: JitContFn,
) -> i32 {
    let ctx_raw = unsafe { (*vtable_raw.cast::<JitConeVtable>()).ctx };
    let chunk = unsafe { &*chunk_ptr };
    let (handle, axis, node, out, bind, kind_filter, field_filter, named_only, nslots) = {
        let ctx = unsafe { &*ctx_raw.cast::<ConeRuntimeCtx<'_, R>>() };
        let p = &ctx.plan.pipelines[pi as usize];
        let OpPlan::TapeAxis { tape, axis, node, out, bind, kind_filter, field_filter, named_only } =
            &p.ops[op_idx as usize]
        else {
            return -1;
        };
        let Some(h) = ctx.at.tape_handle(*tape) else {
            return 0;
        };
        (h, *axis, *node, *out, *bind, *kind_filter, *field_filter, *named_only, p.nslots)
    };
    let mut rc = 0i32;
    let _ = crate::tape::exec_tape_axis_expand(
        &handle,
        axis,
        node,
        out,
        bind,
        kind_filter,
        field_filter,
        named_only,
        chunk,
        nslots,
        |child| {
            let r = unsafe { cont(vtable_raw, child as *mut FlatChunk) };
            if r != 0 {
                rc = r;
                anyhow::bail!("cont failed");
            }
            Ok(())
        },
    );
    rc
}

/// Tier 2 whole-cone JIT trampoline: executes a branching `OpPlan::AstMatch` over `TapeView` and streams matched
/// captures into the Cranelift continuation `cont(vtable, child_chunk)`.
unsafe extern "C" fn jit_ast_match<R: RunAt + ?Sized>(
    vtable_raw: *mut u8,
    pi: u32,
    op_idx: u32,
    chunk_ptr: *const FlatChunk,
    cont: JitContFn,
) -> i32 {
    let ctx_raw = unsafe { (*vtable_raw.cast::<JitConeVtable>()).ctx };
    let chunk = unsafe { &*chunk_ptr };
    let (handle, root, program, captures, max_matches, nslots) = {
        let ctx = unsafe { &*ctx_raw.cast::<ConeRuntimeCtx<'_, R>>() };
        let p = &ctx.plan.pipelines[pi as usize];
        let OpPlan::AstMatch { tape, root, program, captures, max_matches } = &p.ops[op_idx as usize] else {
            return -1;
        };
        let Some(h) = ctx.at.tape_handle(*tape) else {
            return 0;
        };
        (h, *root, program.clone(), captures.clone(), *max_matches, p.nslots)
    };
    let mut rc = 0i32;
    let _ = crate::tape::exec_ast_match(
        &handle,
        root,
        &program,
        &captures,
        max_matches,
        chunk,
        nslots,
        |child| {
            let r = unsafe { cont(vtable_raw, child as *mut FlatChunk) };
            if r != 0 {
                rc = r;
                anyhow::bail!("cont failed");
            }
            Ok(())
        },
    );
    rc
}
