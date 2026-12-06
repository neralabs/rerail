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

/// Lazy per-cone hash index built on demand when probing an unindexed `HeldView` key or when an
/// unselective single-column index lookup rejects more candidates than a full view pass (`Counting` -> `One`/`Two`/`Many`).
pub enum ViewKeyMap {
    /// Tracks rejected candidates on a filtered index lookup before promoting to a hash map (2-competitive online).
    Counting { cols: Vec<usize>, rejected: usize },
    One { col: usize, map: FastMap<i64, Vec<u32>> },
    Two { cols: [usize; 2], map: FastMap<[i64; 2], Vec<u32>> },
    Many { cols: Vec<usize>, map: FastMap<Vec<i64>, Vec<u32>> },
}

impl ViewKeyMap {
    fn matches_cols(&self, key_cols: &[usize]) -> bool {
        match self {
            ViewKeyMap::Counting { cols, .. } => cols.as_slice() == key_cols,
            ViewKeyMap::One { col, .. } => key_cols.len() == 1 && key_cols[0] == *col,
            ViewKeyMap::Two { cols, .. } => key_cols.len() == 2 && key_cols[0] == cols[0] && key_cols[1] == cols[1],
            ViewKeyMap::Many { cols, .. } => cols.as_slice() == key_cols,
        }
    }

    fn is_built(&self) -> bool {
        !matches!(self, ViewKeyMap::Counting { .. })
    }

    fn build(rel: &HeldRel, view: &HeldView, src_cols: &[usize], key_cols: &[usize]) -> Self {
        let ids_opt = view.ids();
        let count = ids_opt.map_or_else(|| view.src.len(), |ids| ids.len());
        let mut memo = NO_MEMO;
        match key_cols.len() {
            1 => {
                let col = key_cols[0];
                let src_col = src_cols[col];
                let mut map: FastMap<i64, Vec<u32>> = FastMap::default();
                map.reserve(count.min(1 << 20));
                for idx in 0..count {
                    if is_dead(rel, idx as u32) {
                        continue;
                    }
                    let src_row = ids_opt.map_or(idx, |ids| ids[idx] as usize);
                    let k = view.src.value_memo(src_row, src_col, &mut memo);
                    map.entry(k).or_default().push(idx as u32);
                }
                ViewKeyMap::One { col, map }
            }
            2 => {
                let cols = [key_cols[0], key_cols[1]];
                let key_src_cols = [src_cols[cols[0]], src_cols[cols[1]]];
                let mut map: FastMap<[i64; 2], Vec<u32>> = FastMap::default();
                map.reserve(count.min(1 << 20));
                let mut key_buf = [0i64; 2];
                for idx in 0..count {
                    if is_dead(rel, idx as u32) {
                        continue;
                    }
                    let src_row = ids_opt.map_or(idx, |ids| ids[idx] as usize);
                    view.src.row_at_memo(src_row, &key_src_cols, &mut key_buf, &mut memo);
                    map.entry(key_buf).or_default().push(idx as u32);
                }
                ViewKeyMap::Two { cols, map }
            }
            _ => {
                let mut map: FastMap<Vec<i64>, Vec<u32>> = FastMap::default();
                map.reserve(count.min(1 << 20));
                let key_src_cols: Vec<usize> = key_cols.iter().map(|&c| src_cols[c]).collect();
                let mut key_buf = vec![0i64; key_cols.len()];
                for idx in 0..count {
                    if is_dead(rel, idx as u32) {
                        continue;
                    }
                    let src_row = ids_opt.map_or(idx, |ids| ids[idx] as usize);
                    view.src.row_at_memo(src_row, &key_src_cols, &mut key_buf, &mut memo);
                    if let Some(bucket) = map.get_mut(key_buf.as_slice()) {
                        bucket.push(idx as u32);
                    } else {
                        map.insert(key_buf.clone(), vec![idx as u32]);
                    }
                }
                ViewKeyMap::Many { cols: key_cols.to_vec(), map }
            }
        }
    }

    fn probe(&self, key_vals: &[i64], matches: &mut Vec<u32>) {
        match self {
            ViewKeyMap::Counting { .. } => {}
            ViewKeyMap::One { map, .. } => {
                if let Some(rows) = map.get(&key_vals[0]) {
                    matches.extend_from_slice(rows);
                }
            }
            ViewKeyMap::Two { map, .. } => {
                if let Some(rows) = map.get(&[key_vals[0], key_vals[1]]) {
                    matches.extend_from_slice(rows);
                }
            }
            ViewKeyMap::Many { map, .. } => {
                if let Some(rows) = map.get(key_vals) {
                    matches.extend_from_slice(rows);
                }
            }
        }
    }
}

use rerail_exec::local::{LocalOrder, LocalRel, LocalRels};
use rerail_exec::pipeline::{
    AggKind, CHUNK, ChunkBuf, ConeJitFn, ConePlan, ConeStage, FlatChunk, JitConeVtable, JitContFn, JitRegistry,
    KeyPlan, LIVE_WORDS, NoJit, OpPlan, PipelinePlan, ProbeSrc, RangePlan, ScanSrc, ScanWindow, SinkPlan, StepJitFn,
    TapeHandle, TermPlan,
};
use rerail_exec::plan_at::held::{HeldRel, HeldView};
use rerail_exec::{HeadRole, Ran, ReadSeen, RunAt};
use rerail_join_forms::Form;
use rerail_logic_core::code_rule_dsl::facts::vtab::NO_MEMO;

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
    pub jit_prepared: bool,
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
            jit_prepared: false,
        }
    }

    /// Pre-compiles/retrieves cached Tier 1 fused step-run kernels and Tier 2 whole-cone kernel once per prepare/run.
    pub fn prepare_jit(&mut self, plan: &ConePlan, jit: &dyn JitRegistry) {
        if self.jit_prepared {
            return;
        }
        self.jit_prepared = true;
        if plan.gates.is_empty() && plan.requests.is_empty() {
            if let Some((cfn, _)) = jit.compile_cone(plan) {
                self.compiled_cone = Some(cfn);
            }
        }
        let mut any_step = false;
        let mut all_runs: Vec<Vec<Option<(usize, StepJitFn, *mut u8)>>> = Vec::with_capacity(plan.pipelines.len());
        for p in &plan.pipelines {
            let nops = p.ops.len();
            let mut row = vec![None; nops];
            let mut i = 1usize;
            while i < nops {
                if jit.supports_step_op(&p.ops[i]) {
                    let mut end = i + 1;
                    while end < nops && jit.supports_step_op(&p.ops[end]) {
                        end += 1;
                    }
                    if let Some((f, c)) = jit.compile_step_run(&p.ops[i..end]) {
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

/// C-ABI-visible runtime context passed to whole-cone JIT kernels (`ConeJitFn`) and owned by the generic chunk runner.
#[repr(C)]
pub struct ConeRuntimeCtx<'a, R: RunAt + ?Sized> {
    pub plan: &'a ConePlan,
    pub at: &'a mut R,
    pub inputs: Vec<Arc<HeldRel>>,
    /// Lazy fallback `LocalOrder` cache per input (only built if an input probe has no in-block index or `lying` order).
    pub input_orders: Vec<Vec<LocalOrder>>,
    /// Lazy per-input `lying`-run fence arrays (`FENCE = 64` stride over each run's leading column) for fast binary search.
    pub input_lying_fences: Vec<Vec<Vec<i64>>>,
    /// Lazy per-input hash indexes for unindexed `HeldView` probes and 2-competitive online promotion.
    pub input_view_maps: Vec<Vec<ViewKeyMap>>,
    pub locals: LocalRels,
    /// Borrowed pre-compiled fused Tier 1 step-run table (empty when no step JIT is installed).
    pub step_runs: &'a [Vec<Option<(usize, StepJitFn, *mut u8)>>],
    /// Optional row-id window restricting root `Scan`s for morsel / hybrid CPU+GPU execution (`ScanWindow::ALL` = full).
    pub scan_window: ScanWindow,
    /// True while executing the semi-naive step loop of a `ConeStage::Recursive` stage: `HeadFull` / `HeadDelta`
    /// reads stay pinned to `loc.round_start` so mid-round emits never trigger repeated full re-sorts.
    pub in_recursive: bool,
}

impl<'a, R: RunAt + ?Sized> ConeRuntimeCtx<'a, R> {
    pub fn new(plan: &'a ConePlan, at: &'a mut R) -> anyhow::Result<Self> {
        let mut inputs = Vec::with_capacity(plan.inputs.len());
        for s in &plan.inputs {
            let rel = at.held(s).map_err(|e| anyhow::anyhow!("cone {}: bind {s:?}: {e}", plan.name))?;
            inputs.push(rel);
        }
        let input_orders = vec![Vec::new(); inputs.len()];
        let input_lying_fences = vec![Vec::new(); inputs.len()];
        let input_view_maps = (0..inputs.len()).map(|_| Vec::new()).collect();
        let locals = LocalRels::for_heads(&plan.heads, &plan.first_orders, &plan.producer_writes);
        Ok(ConeRuntimeCtx {
            plan,
            at,
            inputs,
            input_orders,
            input_lying_fences,
            input_view_maps,
            locals,
            step_runs: &[],
            scan_window: ScanWindow::ALL,
            in_recursive: false,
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
    state.prepare_jit(plan, jit);
    run_cone_state_inner(plan, &mut state, at, jit, window, false)?;
    Ok(state.locals)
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
    state.prepare_jit(plan, jit);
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
    state.prepare_jit(plan, jit);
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
    state.prepare_jit(plan, jit);
    let mut inputs = Vec::with_capacity(plan.inputs.len());
    for s in &plan.inputs {
        let rel = at.held(s).map_err(|e| anyhow::anyhow!("cone {}: bind {s:?}: {e}", plan.name))?;
        inputs.push(rel);
    }
    let input_orders = vec![Vec::new(); inputs.len()];
    let input_lying_fences = vec![Vec::new(); inputs.len()];
    let input_view_maps = (0..inputs.len()).map(|_| Vec::new()).collect();
    let (width_cap, width_cut) = at.width_limits();
    let mut locals = std::mem::replace(&mut state.locals, LocalRels::for_heads(&[], &[], &[]));
    locals.set_row_cap_all(width_cap);
    let step_runs_ref: &[Vec<Option<(usize, StepJitFn, *mut u8)>>] = &state.step_runs;
    let mut ctx = ConeRuntimeCtx {
        plan,
        at,
        inputs,
        input_orders,
        input_lying_fences,
        input_view_maps,
        locals,
        step_runs: step_runs_ref,
        scan_window,
        in_recursive: false,
    };
    let mut cap_reported: Vec<String> = Vec::new();

    // Whole-cone JIT fast path (only when fresh, no gates/requests).
    if state.stage_idx == 0 && !state.seeded && plan.gates.is_empty() && plan.requests.is_empty() {
        // 1) Custom pre-registered `cone_kernel` (takes `*mut ConeRuntimeCtx`).
        if let Some((cone_fn, _jctx)) = jit.cone_kernel(plan.digest) {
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
        // 2) Cranelift Tier 2 `compile_cone` (takes `*mut JitConeVtable`) when all scanned root inputs are stored rows
        //    (when AOT `BUILT` is enabled, let single-pipeline non-streamed probe-only shapes keep their zero-copy
        //    `Emit<ToHead>` AOT fast path; streamed cones, arith/InSet cones, and non-BUILT shapes run Tier 2 JIT!).
        if let Some(cone_fn) = state.compiled_cone {
            let prefer_aot = crate::aot::is_enabled()
                && plan.pipelines.len() == 1
                && matches!(plan.pipelines[0].sink, SinkPlan::Head { .. })
                && plan.pipelines[0].ops[1..].iter().any(|op| matches!(op, OpPlan::Probe { .. }))
                && !plan.pipelines[0].ops[1..]
                    .iter()
                    .any(|op| matches!(op, OpPlan::Func { .. } | OpPlan::InSet { .. }));
            let all_stored = !prefer_aot
                && plan.pipelines.iter().all(|p| match p.ops.first() {
                    Some(OpPlan::Scan { src: ScanSrc::Input(i), .. }) => {
                        let rel = &ctx.inputs[*i];
                        rel.view.is_none() && rel.k > 0
                    }
                    Some(OpPlan::Scan { src: ScanSrc::HeadFull(h), .. }) => {
                        ctx.locals.get(*h).is_none_or(|l| l.k > 0)
                    }
                    Some(OpPlan::Scan { src: ScanSrc::Streamed, .. }) => true,
                    _ => false,
                });
            if all_stored {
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
    }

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
                            let _ = loc.advance_round();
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
                            if loc.advance_round() {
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
                                        let _ = done_loc.advance_round();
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
                                        if loc.advance_round() {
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
                let _ = loc.advance_round();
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
    if !has_step_jit && crate::aot::try_run_built(ctx, pi, jit)? {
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

/// Scans a `HeldView` directly through its `vtab::Source` (`row_at_memo`), keeping a forward memo across rows.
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
    let ncols = view.cols.len();
    let src_cols: Vec<usize> = view.cols.iter().copied().collect();
    let mut row = vec![0i64; ncols];
    let mut memo = NO_MEMO;
    let mut lane = 0usize;
    buf.as_chunk_mut().clear();

    // Indexed scan fast path when `consts` constrains an indexed source column on a whole or `eqs`-filtered view.
    let direct_src = rel.ndead == 0 && (view.ids.is_none() || !view.eqs.is_empty());
    if direct_src
        && !consts.is_empty()
        && let Some((_, &(vc, lead_val))) = consts
            .iter()
            .enumerate()
            .filter(|&(_, &(c, _))| view.src.indexed(src_cols[c]))
            .min_by_key(|&(_, &(c, _))| view.src.estimated_matches(src_cols[c], false))
    {
        let lead_col = src_cols[vc];
        let mut emit_src_row = |src_row: usize, check_eqs: bool| -> anyhow::Result<()> {
            if check_eqs && !view.eqs.iter().all(|&(ec, ev)| view.src.value_memo(src_row, ec, &mut memo) == ev) {
                return Ok(());
            }
            view.src.row_at_memo(src_row, &src_cols, &mut row, &mut memo);
            if !consts.iter().all(|&(c, v)| row[c] == v) {
                return Ok(());
            }
            if !tests.iter().all(|&(a, b)| row[a] == row[b]) {
                return Ok(());
            }
            if let Some(r) = range
                && !range_match(row[r.col], r, None)
            {
                return Ok(());
            }
            let chunk = buf.as_chunk_mut();
            for &(col, slot) in binds {
                chunk.set(slot, lane, row[col]);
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

    let ids_opt = view.ids();
    let count = ids_opt.map_or_else(|| view.src.len(), |ids| ids.len());
    let (start_idx, end_idx) = ctx.scan_window.clamp(0, count as u32);
    for idx in (start_idx as usize)..(end_idx as usize) {
        if is_dead(rel, idx as u32) {
            continue;
        }
        let src_row = ids_opt.map_or(idx, |ids| ids[idx] as usize);
        view.src.row_at_memo(src_row, &src_cols, &mut row, &mut memo);
        if !consts.iter().all(|&(c, v)| row[c] == v) {
            continue;
        }
        if !tests.iter().all(|&(a, b)| row[a] == row[b]) {
            continue;
        }
        if let Some(r) = range
            && !range_match(row[r.col], r, None)
        {
            continue;
        }
        let chunk = buf.as_chunk_mut();
        for &(col, slot) in binds {
            chunk.set(slot, lane, row[col]);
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
                    exec_semi_or_anti(ctx, *src, *form, keys, tests, *range, *neg, chunk);
                    idx += 1;
                } else {
                    // Expanding inner join: collect matches into a child `ChunkBuf` and recurse to `idx + 1`.
                    return exec_probe_join(ctx, pi, idx, *src, *form, keys, binds, tests, *range, chunk, jit);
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
                filter_lanes(chunk, |c, l| {
                    let same = rerail_jp_rowprog::doc_of(eval_key(c, l, a)) == rerail_jp_rowprog::doc_of(eval_key(c, l, b));
                    if eq { same } else { !same }
                });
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
                if bind {
                    map_lanes(chunk, |c, l| {
                        let d = rerail_jp_rowprog::doc_of(eval_key(c, l, n));
                        c.set(out, l, d);
                    });
                } else {
                    filter_lanes(chunk, |c, l| rerail_jp_rowprog::doc_of(eval_key(c, l, n)) == c.get(out, l));
                }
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
    memo: &mut u32,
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
            let hashed = form == Form::SearchHashLed;
            let in_rec = ctx.in_recursive;
            if let Some(loc) = ctx.locals.get_mut(h) {
                let delta = loc.delta;
                if delta.0 >= delta.1 {
                    return false;
                }
                if key_cols.is_empty() {
                    matches.extend(delta.0..delta.1);
                } else {
                    let limit = if in_rec { loc.round_start } else { loc.len() };
                    let oi = loc.ensure_order_upto(key_cols, hashed, limit);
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
                    loc.orders[oi].probe(&loc.rows, kv, Some(delta), matches);
                }
                if loc.ndead > 0 {
                    matches.retain(|&id| !loc.is_dead(id));
                }
            }
            false
        }
        ProbeSrc::Input(inp_idx) => {
            if ctx.inputs[inp_idx].view.is_some() {
                let rel = &ctx.inputs[inp_idx];
                let view_maps = &mut ctx.input_view_maps[inp_idx];
                return probe_held_view(rel, view_maps, key_cols, key_vals, matches, memo);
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
            // Fast path 1: ByValue (`NODE_ROWS` in block).
            if form == Form::ByValue && key_cols.len() == 1 && rel.ndead == 0 {
                if let Some(ib) = rel.rows.in_one_block_unlinked().filter(|b| b.rows as usize == rel.n) {
                    if let Some(ix) = ib.relation().find_node_index(rerail_blocks::relation::NODE_ROWS, key_cols[0] as u16, ib.rows) {
                        let ni = ib.relation().node_index(ix);
                        let mut hint = 0u32;
                        matches.extend_from_slice(ni.rows(key_vals[0], &mut hint));
                        return false;
                    }
                }
            }
            // Fast path 2: Group (block hash index in block).
            if form == Form::Group && rel.ndead == 0 {
                if let Some(ib) = rel.rows.in_one_block_unlinked().filter(|b| b.rows as usize == rel.n) {
                    let mut c16_stack = [0u16; 8];
                    let c16_dyn: Vec<u16>;
                    let c16: &[u16] = if key_cols.len() <= 8 {
                        for (i, &c) in key_cols.iter().enumerate() {
                            c16_stack[i] = c as u16;
                        }
                        &c16_stack[..key_cols.len()]
                    } else {
                        c16_dyn = key_cols.iter().map(|&c| c as u16).collect();
                        &c16_dyn
                    };
                    let r = ib.relation();
                    if r.find_index_from(c16, 0, ib.rows).is_some() {
                        let (iter, _) = rerail_blocks::relation::own_matching(r, c16, key_vals);
                        matches.extend(iter);
                        return false;
                    }
                }
            }
            // Fast path 3: Fenced key-led binary search over recorded `lying` runs (handles `SearchKeyLed`,
            // `MergeKeyLed`, `RunsKeyLed` with ZERO index sorting!). Bounded to small run counts (<= 4) so
            // cross-file multi-file exports with thousands of per-file runs build a single cached `LocalOrder`
            // instead of binary-searching every run on every probe.
            if matches!(form, Form::SearchKeyLed | Form::MergeKeyLed | Form::RunsKeyLed | Form::Ranged)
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
            // Fallback: build/reuse a cached cone-local `LocalOrder` over this input's `Rows` (works for `WaveOrder`,
            // `WaveHashOrder`, `Order`, or any unindexed input!).
            let hashed = form == Form::SearchHashLed;
            let orders = &mut ctx.input_orders[inp_idx];
            let oi = if let Some(i) = orders.iter().position(|o| o.answers(key_cols) && (o.hashed > 0) == hashed) {
                i
            } else {
                let mut cols = key_cols.to_vec();
                for c in 0..rel.k {
                    if !cols.contains(&c) {
                        cols.push(c);
                    }
                }
                let mut o = if hashed {
                    LocalOrder::hash_led(cols, key_cols.len())
                } else {
                    LocalOrder::key_led_with_keys(cols, key_cols.len())
                };
                o.sync(&rel.rows, rel.k, rel.n as u32);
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

/// Probes a `HeldView` using `vtab::Source` indexed lookups for both whole views and constant-filtered (`eqs`) views
/// without materializing `view.ids()` or linearly scanning the source, falling back to a lazy O(1) per-cone
/// `ViewKeyMap` hash index when no source column in `key_cols` is indexed or an unselective lookup triggers
/// 2-competitive online promotion. Returns `true` when `matches` holds raw `view.src` row ids directly, or `false`
/// when `matches` holds view row indices.
fn probe_held_view(
    rel: &HeldRel,
    view_maps: &mut Vec<ViewKeyMap>,
    key_cols: &[usize],
    key_vals: &[i64],
    matches: &mut Vec<u32>,
    memo: &mut u32,
) -> bool {
    let Some(view) = &rel.view else { return false };
    if key_cols.is_empty() {
        let ids_opt = view.ids();
        let count = ids_opt.map_or_else(|| view.src.len(), |ids| ids.len());
        for idx in 0..count {
            let id = idx as u32;
            if !is_dead(rel, id) {
                matches.push(id);
            }
        }
        return false;
    }
    let ncols = view.cols.len();
    let mut sc_stack = [0usize; 8];
    let sc_dyn: Vec<usize>;
    let src_cols: &[usize] = if ncols <= 8 {
        for (i, &c) in view.cols.iter().enumerate() {
            sc_stack[i] = c;
        }
        &sc_stack[..ncols]
    } else {
        sc_dyn = view.cols.iter().copied().collect();
        &sc_dyn
    };

    // If a hash map was already built for `key_cols` (either unindexed fallback or promoted after excess rejects), use it in O(1).
    if let Some(m) = view_maps.iter().find(|m| m.is_built() && m.matches_cols(key_cols)) {
        m.probe(key_vals, matches);
        return false;
    }

    // Helper: track rejected candidates from a filtered index lookup and promote to `ViewKeyMap` once cumulative
    // wasted reads exceed one pass over the view (2-competitive online switch, eliminating O(N²) blowups).
    let note_rejected = |view_maps: &mut Vec<ViewKeyMap>, rejected: usize| {
        if rejected < 64 {
            return;
        }
        let view_len = view.src.len();
        if view_len > 2_000_000 {
            return;
        }
        let threshold = view_len.max(4096);
        let pos = if let Some(pos) = view_maps.iter().position(|m| m.matches_cols(key_cols)) {
            pos
        } else {
            view_maps.push(ViewKeyMap::Counting { cols: key_cols.to_vec(), rejected: 0 });
            view_maps.len() - 1
        };
        if let ViewKeyMap::Counting { rejected: total, .. } = &mut view_maps[pos] {
            *total = total.saturating_add(rejected);
            if *total >= threshold {
                view_maps[pos] = ViewKeyMap::build(rel, view, src_cols, key_cols);
            }
        }
    };

    // Fast path: whole view OR constant-filtered view (`!view.eqs.is_empty()`), with no dead rows.
    // Probes `view.src` directly via indexed lookup (`lookup_in` / `lookup_columns` / `lookup_eq` / `lookup_each`),
    // avoiding O(N) `view.ids()` materialization and O(N²) linear scans on `field`/`kind`/`nearest` views.
    let direct_src = rel.ndead == 0 && (view.ids.is_none() || !view.eqs.is_empty());
    if direct_src {
        let eqs = &view.eqs;
        // Document-kept lookup (also applies to eqs-filtered views by checking `eqs` on the narrowed doc candidates).
        if let Some(dc) = view.src.doc_column()
            && let Some(j) = key_cols.iter().position(|&c| src_cols[c] == dc)
            && let Some(i) = key_cols.iter().position(|&c| view.src.kept_to_doc(src_cols[c]))
            && let Some(cands) = view.src.lookup_in(src_cols[key_cols[i]], &[key_vals[i]], key_vals[j])
        {
            let mut rejected = 0usize;
            for r in cands {
                if eqs.iter().all(|&(ec, ev)| view.src.value_memo(r, ec, memo) == ev)
                    && key_cols.iter().zip(key_vals).enumerate().all(|(idx, (&c, &v))| idx == i || idx == j || view.src.value_memo(r, src_cols[c], memo) == v)
                {
                    matches.push(r as u32);
                } else {
                    rejected += 1;
                }
            }
            note_rejected(view_maps, rejected);
            return true;
        }
        // Multi-column source lookup (also applies to eqs-filtered views).
        if key_cols.len() > 1 {
            let mut ksc_stack = [0usize; 8];
            let ksc_dyn: Vec<usize>;
            let ksc: &[usize] = if key_cols.len() <= 8 {
                for (i, &c) in key_cols.iter().enumerate() {
                    ksc_stack[i] = src_cols[c];
                }
                &ksc_stack[..key_cols.len()]
            } else {
                ksc_dyn = key_cols.iter().map(|&c| src_cols[c]).collect();
                &ksc_dyn
            };
            if let Some(cands) = view.src.lookup_columns(ksc, key_vals) {
                let mut rejected = 0usize;
                for r in cands {
                    if eqs.iter().all(|&(ec, ev)| view.src.value_memo(r, ec, memo) == ev) {
                        matches.push(r as u32);
                    } else {
                        rejected += 1;
                    }
                }
                note_rejected(view_maps, rejected);
                return true;
            }
        }
        if let Some((ki, &vc)) = key_cols
            .iter()
            .enumerate()
            .filter(|&(_, &c)| view.src.indexed(src_cols[c]))
            .min_by_key(|&(_, &c)| view.src.estimated_matches(src_cols[c], false))
        {
            let lead_col = src_cols[vc];
            let lead_val = key_vals[ki];
            if !eqs.is_empty()
                && let Some(cands) = view.src.lookup_eq(lead_col, lead_val, eqs)
            {
                let mut rejected = 0usize;
                for r in cands {
                    if key_cols.iter().zip(key_vals).enumerate().all(|(idx, (&c, &v))| idx == ki || view.src.value_memo(r, src_cols[c], memo) == v) {
                        matches.push(r as u32);
                    } else {
                        rejected += 1;
                    }
                }
                note_rejected(view_maps, rejected);
                return true;
            }
            let mut ran = false;
            let mut rejected = 0usize;
            if view.src.lookup_each(lead_col, &[lead_val], &mut |r| {
                if eqs.iter().all(|&(ec, ev)| view.src.value_memo(r, ec, memo) == ev)
                    && key_cols.iter().zip(key_vals).enumerate().all(|(idx, (&c, &v))| idx == ki || view.src.value_memo(r, src_cols[c], memo) == v)
                {
                    matches.push(r as u32);
                } else {
                    rejected += 1;
                }
            }) {
                ran = true;
            }
            if ran {
                note_rejected(view_maps, rejected);
                return true;
            }
            if let Some(cands) = view.src.lookup(lead_col, &[lead_val]) {
                let mut rejected = 0usize;
                for r in cands {
                    if eqs.iter().all(|&(ec, ev)| view.src.value_memo(r, ec, memo) == ev)
                        && key_cols.iter().zip(key_vals).enumerate().all(|(idx, (&c, &v))| idx == ki || view.src.value_memo(r, src_cols[c], memo) == v)
                    {
                        matches.push(r as u32);
                    } else {
                        rejected += 1;
                    }
                }
                note_rejected(view_maps, rejected);
                return true;
            }
        }
    } else if let Some((ki, &vc)) = key_cols
        .iter()
        .enumerate()
        .filter(|&(_, &c)| view.src.indexed(src_cols[c]))
        .min_by_key(|&(_, &c)| view.src.estimated_matches(src_cols[c], false))
        && let Some(cands) = view.src.lookup(src_cols[vc], &[key_vals[ki]])
    {
        if let Some(ids) = view.ids() {
            for r in cands {
                let Ok(idx) = ids.binary_search(&(r as u32)) else { continue };
                let id = idx as u32;
                if is_dead(rel, id) {
                    continue;
                }
                if key_cols.iter().zip(key_vals).all(|(&c, &v)| view.src.value_memo(r, src_cols[c], memo) == v) {
                    matches.push(id);
                }
            }
            return false;
        }
    }

    // Fallback when no source index applies: build a lazy O(1) per-cone hash index on `key_cols` once
    // instead of scanning the entire view on every probe.
    let mi = if let Some(pos) = view_maps.iter().position(|m| m.matches_cols(key_cols)) {
        if !view_maps[pos].is_built() {
            view_maps[pos] = ViewKeyMap::build(rel, view, src_cols, key_cols);
        }
        pos
    } else {
        view_maps.push(ViewKeyMap::build(rel, view, src_cols, key_cols));
        view_maps.len() - 1
    };
    view_maps[mi].probe(key_vals, matches);
    false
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
                let src_row = if src_rows { id as usize } else { v.ids().map_or(id as usize, |ids| ids[id as usize] as usize) };
                v.src.value_memo(src_row, v.cols[col], memo)
            } else {
                rel.rows.get(id, col)
            }
        }
    }
}

fn exec_semi_or_anti<R: RunAt + ?Sized>(
    ctx: &mut ConeRuntimeCtx<'_, R>,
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
    let mut kv_stack = [0i64; 8];
    let mut kv_dyn = if nk > 8 { vec![0i64; nk] } else { Vec::new() };
    let mut matches = Vec::new();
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
    chunk: &FlatChunk,
    jit: &dyn JitRegistry,
) -> anyhow::Result<()> {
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
    let mut kv_stack = [0i64; 8];
    let mut kv_dyn = if nk > 8 { vec![0i64; nk] } else { Vec::new() };
    let mut matches = Vec::new();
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
    observe_probe(ctx, src, key_cols, probes, found_total, false);
    if out_lane > 0 {
        run_steps(ctx, pi, op_idx + 1, child.as_chunk_mut(), jit)?;
    }
    Ok(())
}

fn observe_probe<R: RunAt + ?Sized>(ctx: &mut ConeRuntimeCtx<'_, R>, src: ProbeSrc, key_cols: &[usize], probes: u64, found: u64, test: bool) {
    if probes == 0 || key_cols.is_empty() {
        return;
    }
    if let ProbeSrc::Input(i) = src {
        let rel = Arc::clone(&ctx.inputs[i]);
        if !rel.base {
            if let Some(name) = rel.name.as_deref() {
                ctx.at.observe(ReadSeen { rel: name, k: rel.k, cols: key_cols, probes, found, test, class: true, rows: rel.len() as u64 });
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
    exec_semi_or_anti(ctx, *src, *form, keys, tests, *range, *neg, chunk);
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
