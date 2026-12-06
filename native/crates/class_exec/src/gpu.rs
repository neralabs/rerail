//! Direct `ConePlan` → GPU UKL execution (`rerail_join_classes::device`) and simultaneous Hybrid CPU+GPU
//! execution over shared `rerail_blocks` `Facts` blocks (zero copy, zero `rerail-setfix` dependency).
//!
//! - **Shared blocks & views (A1):** GPU UKL kernels read frozen `InBlock`s (including dead rows via
//!   `ClassPart::killed` and multi-block linked relations via `fars`), block-backed `HeldView`s (`in_block_whole()`),
//!   and device-resident syntax `HeldView`s (`device_view()` / `ViewBinds` / `ClassPart::viewed`), writing output rows
//!   directly into a `FactsPart` adopted zero-copy by `LocalRel::append_fresh_part`.
//! - **GPU-side hash index building & GPU-resident recursive cones (A2):** missing hash indexes are reserved in the
//!   shared `Facts` block and built on the GPU via `RuleRun::indexes` (`class_index`) inside the same command buffer
//!   with RAII cleanup; `ConeStage::Recursive` cones stay GPU-resident across delta rounds via `device::run_rounds`.
//! - **Universal GPU stage interpreter & arena block packing (A3):** unseen chain shapes fall back to `class_interp`
//!   (never silently dropping to CPU); `ArenaBlockPacker` packs small read-only relations into one arena `Facts` block
//!   whenever distinct input blocks approach Metal's 31-buffer (`UKL_BLOCKS = 20`) ceiling.
//! - **Wave command-buffer batching & learned upfront sizing (A4):** `GpuConeWave` encodes multiple cones into one GPU
//!   `Pass` via `Launch::encode` / `Launch::after`, and sizes initial output/queue rooms from `PlanOpDesc` estimates.
//! - **Simultaneous Hybrid CPU+GPU (`run_cone_hybrid`):** partitions a root `Scan` `[0..N)` into disjoint `ScanWindow`s
//!   `[0..split)` (GPU UKL) and `[split..N)` (CPU SIMD Cranelift JIT / AOT), running BOTH concurrently inside
//!   `std::thread::scope` over the exact same frozen read-only input blocks.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;

use rerail_blocks::relation::{IndexRoom, RelationW};
use rerail_exec::local::LocalRels;
use rerail_exec::pipeline::{
    AggKind, ConePlan, ConeStage, JitRegistry, KeyPlan, OpPlan, PLACEMENT_CPU, PLACEMENT_GPU, PLACEMENT_HYBRID,
    PlacementDecision, PlacementModel, PlanOpDesc, ProbeSrc, ScanSrc, ScanWindow, SinkPlan, TermPlan,
    choose_placement, choose_placement_with,
};
use rerail_exec::plan_at::held::HeldRel;
use rerail_exec::{HeadRole, RunAt};
use rerail_join_classes::class::DEVICE_SLOTS;
use rerail_join_classes::classes::KERNELS;
use rerail_join_classes::device::{
    CPW_KIND, CPW_OWN, CPW_PARENT, CPW_ROWS, CPW_UNIT, ClassPart, can_interp_chain, offset, reads_block,
};
use rerail_join_classes::parts::Val;
use rerail_jp_rowprog::{Bind, Read, RowProg, Src};
use rerail_logic_core::code_rule_dsl::facts::rows::{InBlock, Part as FactsPart};
#[cfg(feature = "device")]
use rerail_logic_core::code_rule_dsl::facts::vtab::{KindTableAt, ViewInPlace};

use crate::runner;

/// Maximum distinct input blocks before `ArenaBlockPacker` packs small relations into one shared arena block to stay
/// comfortably under Metal's 31-buffer (`UKL_BLOCKS = 20`) limit.
const MAX_SAFE_GPU_BLOCKS: usize = 16;

/// View read-kind codes (`rerail_facts::vtab::syntax::device_chunk::read_kind`), duplicated here to keep
/// `rerail-class-exec` free of any `rerail-facts` dependency.
const VKIND_NODE: u32 = 1;
const VKIND_CHILD: u32 = 2;
const VKIND_FIELD: u32 = 3;
const VKIND_LOC_LINE: u32 = 6;
const VKIND_LOC_DOCOF: u32 = 9;
const VKIND_UNIT: u32 = 21;

/// Summary of one GPU or Hybrid CPU+GPU cone execution.
#[derive(Clone, Copy, Debug, Default)]
pub struct GpuExecutionReport {
    pub decision: PlacementDecision,
    pub gpu_rows: u32,
    pub cpu_rows: u32,
    pub merged_rows: u32,
    pub gpu_launches: u32,
    pub gpu_seconds: f64,
    pub wall_ns: u64,
}

#[inline]
fn trace_gpu() -> bool {
    std::env::var_os("RERAIL_CONE_GPU_TRACE").is_some()
}

#[inline]
fn check_gpu() -> bool {
    std::env::var_os("RERAIL_CONE_GPU_CHECK").is_some()
}

fn verify_gpu_against_cpu<R: RunAt + ?Sized>(
    path: &str,
    plan: &ConePlan,
    at: &mut R,
    jit: &dyn JitRegistry,
    gpu_locals: &LocalRels,
) {
    let Ok(cpu_locals) = runner::run_cone_windowed(plan, at, jit, ScanWindow::ALL) else {
        return;
    };
    for (h, info) in plan.heads.iter().enumerate() {
        if info.role != HeadRole::Exit {
            continue;
        }
        let g = gpu_locals.get(h).map_or(0, |r| r.len());
        let c = cpu_locals.get(h).map_or(0, |r| r.len());
        if g != c {
            let mut gset: std::collections::HashSet<Vec<i64>> = std::collections::HashSet::new();
            let mut cset: std::collections::HashSet<Vec<i64>> = std::collections::HashSet::new();
            if let Some(gr) = gpu_locals.get(h) {
                for id in 0..gr.n {
                    if !gr.is_dead(id) {
                        gset.insert((0..gr.k).map(|col| gr.rows.get(id, col)).collect());
                    }
                }
            }
            if let Some(cr) = cpu_locals.get(h) {
                for id in 0..cr.n {
                    if !cr.is_dead(id) {
                        cset.insert((0..cr.k).map(|col| cr.rows.get(id, col)).collect());
                    }
                }
            }
            let only_g: Vec<&Vec<i64>> = gset.difference(&cset).collect();
            let only_c: Vec<&Vec<i64>> = cset.difference(&gset).collect();
            eprintln!(
                "[GPU-MISMATCH] path={path} name={} head={} gpu_n={g} (uniq={}) cpu_n={c} (uniq={}) only_g={} only_c={} roots={}",
                plan.name,
                info.name,
                gset.len(),
                cset.len(),
                only_g.len(),
                only_c.len(),
                plan.pipelines.len()
            );
            for sample in only_g.iter().take(4) {
                eprintln!("  only_g sample={sample:?}");
            }
            for sample in only_c.iter().take(4) {
                eprintln!("  only_c sample={sample:?}");
            }
            for (pi, p) in plan.pipelines.iter().enumerate() {
                eprintln!("  pipe[{pi}] head={} ops={:?}", p.head, p.ops);
            }
            for (ii, inp) in plan.inputs.iter().enumerate() {
                if let Ok(r) = at.held(inp) {
                    let far = r.rows.in_one_block().or_else(|| r.rows.in_block()).is_some_and(|ib| ib.far().is_some());
                    eprintln!("  inp[{ii}]={inp:?} n={} ndead={} view={} far={}", r.n, r.ndead, r.view.is_some(), far);
                }
            }
        }
    }
}

/// Returns `true` if a non-CPU GPU device (Metal, CUDA, OpenCL) is available in this process.
pub fn gpu_available() -> bool {
    #[cfg(feature = "device")]
    {
        rerail_accel_gpu::gpu::join::device().is_ok_and(|d| !d.is_cpu())
    }
    #[cfg(not(feature = "device"))]
    {
        false
    }
}

#[inline]
fn to_val(k: KeyPlan) -> Val {
    match k {
        KeyPlan::Slot(s) => Val::Slot(s),
        KeyPlan::Const(v) => Val::Const(v),
    }
}

#[inline]
fn to_read(k: KeyPlan) -> Read {
    match k {
        KeyPlan::Slot(s) => Read { src: Src::Slot(s), doc: false },
        KeyPlan::Const(v) => Read { src: Src::Const(v), doc: false },
    }
}

#[inline]
fn to_doc_read(k: KeyPlan) -> Read {
    match k {
        KeyPlan::Slot(s) => Read { src: Src::Slot(s), doc: true },
        KeyPlan::Const(v) => Read { src: Src::Const(v), doc: true },
    }
}

/// Estimates expected output rows from `PlanOpDesc` selectivities to size GPU head chunks & queues accurately up front
/// and avoid overflow-abort-relaunch cycles (A4).
pub fn estimate_output_rows(descs: &[PlanOpDesc], scan_rows: u32) -> usize {
    if scan_rows == 0 {
        return 16;
    }
    let mut est = f64::from(scan_rows);
    for d in descs {
        est = (est * f64::from(d.sel_ppm) / 1_000_000.0).max(1.0);
    }
    // Add 25% headroom to absorb skew without triggering an overflow retry.
    ((est * 1.25).ceil() as usize).clamp(64, 1_048_576)
}

/// Builds the GPU UKL chain names for pipeline `pi`, accepting both AOT `KERNELS` and the universal GPU stage
/// interpreter (`class_interp`, A3), as well as intra-cone `HeadFull`/`HeadDelta` sources for recursive rounds (A2).
pub fn gpu_chain_names(plan: &ConePlan, pi: usize) -> Option<Vec<&'static str>> {
    let p = plan.pipelines.get(pi)?;
    if p.ops.is_empty() || p.nslots > DEVICE_SLOTS {
        return None;
    }
    match &p.sink {
        SinkPlan::Head { out, .. } => {
            if out.is_empty() || out.len() > DEVICE_SLOTS || out.iter().any(|t| matches!(t, TermPlan::Cat(..))) {
                return None;
            }
        }
        SinkPlan::Stream { .. } => return None,
    }
    let mut names: Vec<&'static str> = Vec::with_capacity(p.ops.len());
    match &p.ops[0] {
        OpPlan::Scan { src: ScanSrc::Input(_) | ScanSrc::HeadFull(_) | ScanSrc::HeadDelta(_), range: None, .. } => {
            names.push("Scan");
        }
        _ => return None,
    }
    for op in &p.ops[1..] {
        match op {
            OpPlan::Probe {
                src: ProbeSrc::Input(_) | ProbeSrc::HeadFull(_) | ProbeSrc::HeadDelta(_),
                keys,
                range: None,
                neg,
                semi,
                ..
            } if !keys.is_empty() => {
                names.push(if *neg {
                    "Anti"
                } else if *semi {
                    "Semi"
                } else {
                    "Probe"
                });
            }
            OpPlan::Agg {
                src: ProbeSrc::Input(_) | ProbeSrc::HeadFull(_) | ProbeSrc::HeadDelta(_),
                keys,
                kind: AggKind::Count | AggKind::Sum | AggKind::Min | AggKind::Max,
                bound: None,
                ..
            } if !keys.is_empty() => {
                names.push("Agg");
            }
            OpPlan::Eq { .. } | OpPlan::Ne { .. } | OpPlan::Lt { .. } | OpPlan::Doc { .. } => names.push("Filter"),
            OpPlan::Let { .. } | OpPlan::DocOf { bind: true, .. } => names.push("Map"),
            _ => return None,
        }
    }
    if !KERNELS.iter().any(|c| *c == names.as_slice()) && !can_interp_chain(&names) {
        return None;
    }
    Some(names)
}

/// Returns `true` if pipeline `pi` of `plan` has either a pre-generated GPU UKL kernel (`KERNELS` / `class_interp`)
/// or lowers cleanly through the general `ConePlan` → UKL (`ukl_vec` SSA / Metal / CUDA / OpenCL / WGSL) compiler.
pub fn is_gpu_pipeline_eligible(plan: &ConePlan, pi: usize) -> bool {
    gpu_chain_names(plan, pi).is_some() || crate::ukl_cone::lower_cone_to_ukl(plan, pi).is_some()
}

/// RAII guard for a hash index room reserved in a shared `Facts` block to be built on the GPU (`class_index`).
/// Calling `commit` marks the index visible to future readers; dropping without committing gives the room back.
pub struct ReservedGpuIndex {
    ib: InBlock,
    room: IndexRoom,
    key: Vec<u16>,
    committed: bool,
}

impl ReservedGpuIndex {
    fn index_build(&self, block_idx: usize) -> rerail_join_classes::device::IndexBuild {
        rerail_join_classes::device::IndexBuild {
            block: block_idx,
            rel: offset(&self.ib.facts.block, self.ib.relation()) as u32,
            first: self.room.from,
            n: self.ib.rows,
            key: self.key.clone(),
            mask: self.room.mask as u32,
            offs: self.room.offs as u32,
            rows: self.room.rows as u32,
            marks: self.room.marks as u32,
        }
    }

    fn commit(&mut self) {
        if self.committed {
            return;
        }
        let _g = self.ib.facts.ix.lock().unwrap_or_else(|e| e.into_inner());
        // SAFETY: GPU `class_index` finished writing all buckets, rows, and marks for `self.room`.
        unsafe { self.ib.relation().index_built(&self.room) };
        self.committed = true;
    }
}

impl Drop for ReservedGpuIndex {
    fn drop(&mut self) {
        if !self.committed {
            let _g = self.ib.facts.ix.lock().unwrap_or_else(|e| e.into_inner());
            // SAFETY: room was never published; return it to the block's relation directory.
            unsafe { self.ib.relation().give_back_index(&self.ib.facts.block, &self.room) };
        }
    }
}

/// Resolved GPU binding for one relation-reading operator (`Scan`, `Probe`, `Semi`, `Anti`, `Agg`).
enum BoundInput {
    /// Shared `InBlock` (regular relation, dead-row delta, multi-block linked relation, or block-backed `HeldView`).
    Block {
        ib: InBlock,
        /// Optional existing or reserved hash index number.
        index: Option<usize>,
        /// If `Some`, the GPU builds this index in-pass via `RuleRun::indexes` (A2: zero host CPU hashing).
        gpu_build: Option<ReservedGpuIndex>,
        /// Optional column remapping for a projected `HeldView`.
        col_map: Option<Vec<usize>>,
        /// Constant filters inherited from a filtered `HeldView`.
        eqs: Vec<(usize, i64)>,
    },
    /// Device-resident syntax `HeldView` read in place through `ViewBinds` + `ClassPart::viewed` (A1).
    #[cfg(feature = "device")]
    View {
        dir: u64,
        kind: u32,
        rows: u32,
        in_place: ViewInPlace,
        kind_table: Option<KindTableAt>,
        col_map: Vec<usize>,
        eqs: Vec<(usize, i64)>,
    },
}

/// Packs multiple small read-only `InBlock`s into a single shared `Facts` arena block whenever distinct bound blocks
/// would exceed `MAX_SAFE_GPU_BLOCKS`, keeping total buffer bindings well below Metal's 31-buffer (`UKL_BLOCKS = 20`)
/// ceiling (A3).
pub struct ArenaBlockPacker;

impl ArenaBlockPacker {
    /// Copies `ib` (arity `k`) into a fresh contiguous `Rows` arena block, returning an `InBlock` in that arena.
    pub fn compact_in_block(ib: &InBlock, k: usize) -> Option<InBlock> {
        let n = ib.rows as usize;
        if k == 0 || n == 0 || ib.dead != 0 {
            return None;
        }
        let mut rows = rerail_logic_core::code_rule_dsl::facts::rows::Rows::new(k);
        let src_rel = ib.relation();
        let mut row = vec![0i64; k];
        for r in 0..ib.rows {
            for (c, slot) in row.iter_mut().enumerate() {
                *slot = src_rel.get(r, c);
            }
            rows.extend_from_slice(&row);
        }
        rows.in_block()
    }

    /// Counts distinct `Facts` block pointers across `blocks`.
    pub fn distinct_blocks(blocks: &[&rerail_blocks::block::Block]) -> usize {
        let mut seen: HashSet<usize> = HashSet::with_capacity(blocks.len());
        for b in blocks {
            seen.insert((*b as *const rerail_blocks::block::Block) as usize);
        }
        seen.len()
    }
}

/// Pre-resolved shared input blocks, views, and GPU/host hash indexes for a GPU UKL pipeline launch.
/// Holding this before spawning simultaneous CPU+GPU threads ensures every input `Block` is completely frozen and
/// read-only during concurrent CPU and GPU access.
pub struct PreparedGpuPipeline {
    chain: Vec<&'static str>,
    head: usize,
    head_k: usize,
    /// Per `reads_block` op in `chain` order: `(op_idx, BoundInput)`.
    bound: Vec<(usize, BoundInput)>,
    /// Short-circuit to 0 rows when an inner `Scan`, `Probe`, or `Semi` input is empty.
    empty_short_circuit: bool,
    /// Estimated output rows from `PlanOpDesc` selectivities (A4).
    est_rows: usize,
}

// SAFETY: `PreparedGpuPipeline` holds immutable `InBlock`s, `ViewInPlace` handles, and exclusively-owned
// `ReservedGpuIndex` rooms whose commit/drop synchronizes through `Facts::ix`.
unsafe impl Send for PreparedGpuPipeline {}
unsafe impl Sync for PreparedGpuPipeline {}

/// Resolves a single `HeldRel` into a GPU-bindable `InBlock` or `DeviceView` (A1).
fn resolve_held_rel(rel: &HeldRel) -> Option<BoundInput> {
    if rel.k == 0 {
        return None;
    }
    if let Some(view) = &rel.view {
        // Path 1: block-backed whole view (e.g. `LayerSource`, materialized `FactRows`), zero-copy.
        if view.whole() && rel.ndead == 0 {
            if let Some(ib) = view.src.in_block_whole().filter(|b| b.dead == 0) {
                let col_map: Vec<usize> = view.cols.iter().copied().collect();
                let is_id = col_map.len() == rel.k && col_map.iter().enumerate().all(|(i, &c)| i == c);
                return Some(BoundInput::Block {
                    ib,
                    index: None,
                    gpu_build: None,
                    col_map: (!is_id).then_some(col_map),
                    eqs: view.eqs.clone(),
                });
            }
        }
        // Path 2: device-resident syntax view (`node`, `child`, `field`, `loc_*`, `unit`) read in place via `ViewBinds`.
        #[cfg(feature = "device")]
        if rel.ndead == 0 {
            if let Some(dv) = view.src.device_view() {
                if let Some(dir) = dv.in_place.dir_ref() {
                    // Whole views and eq-filtered views can both be evaluated directly in place on GPU!
                    if view.whole() || !view.eqs.is_empty() {
                        return Some(BoundInput::View {
                            dir,
                            kind: dv.in_place.kind,
                            rows: dv.rows as u32,
                            in_place: dv.in_place,
                            kind_table: view.src.kind_table(),
                            col_map: view.cols.iter().copied().collect(),
                            eqs: view.eqs.clone(),
                        });
                    }
                }
            }
        }
        return None;
    }
    // Regular relation: supports dead rows (`in_block_dead` -> `ClassPart::killed`).
    // Restrict to single-segment relations (`far().is_none() && base_rows == 0`) because `parts.uglykl`'s
    // `cp_scan` bounds-checks against `clif_rel_len(b, p->rel)` (the local segment's length, excluding `base_rows`).
    let ib = if rel.ndead > 0 {
        rel.rows.in_block_dead(&rel.dead)?
    } else {
        rel.rows.in_one_block_unlinked()?
    };
    if ib.rows as usize != rel.n || ib.far().is_some() || ib.relation().base_rows != 0 {
        return None;
    }
    Some(BoundInput::Block { ib, index: None, gpu_build: None, col_map: None, eqs: Vec::new() })
}

/// Resolves or reserves a hash index on `cols` for `ib`.
/// When `gpu_index_build` is `true` and no index exists yet, reserves room for the GPU `class_index` kernel (A2) so
/// zero host CPU is spent building the hash table!
fn resolve_or_reserve_index(
    ib: &InBlock,
    cols: &[u16],
    gpu_index_build: bool,
) -> Option<(usize, Option<ReservedGpuIndex>)> {
    if let Some(idx) = ib.found_index(cols) {
        return Some((idx, None));
    }
    // Dead-row deltas (`ib.dead != 0`) or hybrid CPU+GPU mode build/reuse via `own_index` or reserve on base block.
    if gpu_index_build && ib.dead == 0 && ib.far().is_none() && ib.relation().base_rows == 0 && !cols.is_empty() && cols.len() <= rerail_blocks::relation::MAX_KEY {
        let _g = ib.facts.ix.lock().unwrap_or_else(|e| e.into_inner());
        let r = ib.relation();
        if let Some(idx) = r.find_index(cols, ib.rows) {
            return Some((idx, None));
        }
        // SAFETY: under `ib.facts.ix` lock; rows `0..ib.rows` are frozen; room committed only after GPU finishes.
        if let Some(room) = unsafe { r.try_reserve_index_from(&ib.facts.block, cols, 0, ib.rows) } {
            let idx = room.index;
            let guard = ReservedGpuIndex { ib: ib.clone(), room, key: cols.to_vec(), committed: false };
            return Some((idx, Some(guard)));
        }
    }
    // Fallback when block is read-only or shared with concurrent CPU thread: host `own_index`.
    let idx = ib.own_index(cols)?;
    Some((idx, None))
}

/// Resolves all shared `InBlock`s, views, and hash indexes for pipeline `pi` (defaulting to host-safe index prep for
/// compatibility with both GPU-only and concurrent hybrid CPU+GPU callers).
pub fn prepare_gpu_pipeline(
    plan: &ConePlan,
    pi: usize,
    inputs: &[Arc<HeldRel>],
) -> anyhow::Result<Option<PreparedGpuPipeline>> {
    prepare_gpu_pipeline_with(plan, pi, inputs, false)
}

/// Resolves all shared `InBlock`s, views (A1), and hash indexes for pipeline `pi`.
/// When `gpu_index_build` is `true`, missing probe/agg hash indexes are reserved for GPU `class_index` construction
/// inside the same command buffer (A2) instead of hashing synchronously on the host CPU.
pub fn prepare_gpu_pipeline_with(
    plan: &ConePlan,
    pi: usize,
    inputs: &[Arc<HeldRel>],
    gpu_index_build: bool,
) -> anyhow::Result<Option<PreparedGpuPipeline>> {
    let Some(chain) = gpu_chain_names(plan, pi) else {
        return Ok(None);
    };
    let p = &plan.pipelines[pi];
    let SinkPlan::Head { head, out, .. } = &p.sink else {
        return Ok(None);
    };
    let mut bound: Vec<(usize, BoundInput)> = Vec::new();
    let mut empty_short_circuit = false;

    for (op_idx, (op, &part_name)) in p.ops.iter().zip(&chain).enumerate() {
        if !reads_block(part_name) {
            continue;
        }
        match op {
            OpPlan::Scan { src: ScanSrc::Input(inp_idx), .. } => {
                let rel = &inputs[*inp_idx];
                if rel.n == 0 && rel.view.as_ref().is_none_or(|v| v.holds_none()) {
                    empty_short_circuit = true;
                    break;
                }
                let Some(bi) = resolve_held_rel(rel) else {
                    return Ok(None);
                };
                bound.push((op_idx, bi));
            }
            OpPlan::Probe { src: ProbeSrc::Input(inp_idx), keys, neg, .. } => {
                let rel = &inputs[*inp_idx];
                if rel.n == 0 && rel.view.as_ref().is_none_or(|v| v.holds_none()) {
                    if !*neg {
                        empty_short_circuit = true;
                        break;
                    } else {
                        return Ok(None);
                    }
                }
                let Some(mut bi) = resolve_held_rel(rel) else {
                    return Ok(None);
                };
                if let BoundInput::Block { ref ib, ref mut index, ref mut gpu_build, ref col_map, .. } = bi {
                    let c16: Vec<u16> = keys
                        .iter()
                        .map(|&(c, _)| col_map.as_ref().map_or(c, |m| m[c]) as u16)
                        .collect();
                    let Some((idx, res)) = resolve_or_reserve_index(ib, &c16, gpu_index_build) else {
                        return Ok(None);
                    };
                    *index = Some(idx);
                    *gpu_build = res;
                }
                bound.push((op_idx, bi));
            }
            OpPlan::Agg { src: ProbeSrc::Input(inp_idx), keys, .. } => {
                let rel = &inputs[*inp_idx];
                if rel.n == 0 && rel.view.as_ref().is_none_or(|v| v.holds_none()) {
                    return Ok(None);
                }
                let Some(mut bi) = resolve_held_rel(rel) else {
                    return Ok(None);
                };
                if let BoundInput::Block { ref ib, ref mut index, ref mut gpu_build, ref col_map, .. } = bi {
                    let c16: Vec<u16> = keys
                        .iter()
                        .map(|&(c, _)| col_map.as_ref().map_or(c, |m| m[c]) as u16)
                        .collect();
                    let Some((idx, res)) = resolve_or_reserve_index(ib, &c16, gpu_index_build) else {
                        return Ok(None);
                    };
                    *index = Some(idx);
                    *gpu_build = res;
                }
                bound.push((op_idx, bi));
            }
            _ => return Ok(None),
        }
    }

    let input_rows: Vec<u32> = inputs.iter().map(|r| r.n as u32).collect();
    let scan_rows = match &p.ops[0] {
        OpPlan::Scan { src: ScanSrc::Input(i), .. } => input_rows[*i],
        _ => 0,
    };
    let descs = plan.plan_descriptors(pi, &input_rows);
    let est_rows = estimate_output_rows(&descs, scan_rows);

    Ok(Some(PreparedGpuPipeline {
        chain,
        head: *head,
        head_k: out.len(),
        bound,
        empty_short_circuit,
        est_rows,
    }))
}

#[inline]
fn remap_col(c: usize, col_map: Option<&[usize]>) -> usize {
    col_map.map_or(c, |m| m[c])
}

fn build_scan_part(
    rel_off: u64,
    lo: u32,
    hi: u32,
    binds: &[(usize, usize)],
    consts: &[(usize, i64)],
    tests: &[(usize, usize)],
    col_map: Option<&[usize]>,
    extra_eqs: &[(usize, i64)],
) -> anyhow::Result<ClassPart> {
    let mut rel_cols: Vec<usize> = Vec::new();
    let mut col_idx = |rc: usize| -> usize {
        if let Some(i) = rel_cols.iter().position(|&c| c == rc) {
            i
        } else {
            rel_cols.push(rc);
            rel_cols.len() - 1
        }
    };
    let mut prog = RowProg::default();
    for &(a, b) in tests {
        let ca = col_idx(remap_col(a, col_map));
        let cb = col_idx(remap_col(b, col_map));
        prog.tests.push((ca, cb));
    }
    for (rc, val) in consts.iter().map(|&(c, v)| (remap_col(c, col_map), v)).chain(extra_eqs.iter().copied()) {
        let ci = col_idx(rc);
        let c_slot = prog.cols.len() as u32;
        prog.cols.push(Read { src: Src::Col(ci), doc: false });
        let p_slot = prog.pars.len() as u32;
        prog.pars.push(Read { src: Src::Const(val), doc: false });
        let cmp_op = prog.ops.len() as u32;
        prog.ops.push([0, c_slot, p_slot | 0x8000_0000, 64 << 8]);
        prog.last = Some(match prog.last {
            None => cmp_op,
            Some(prev) => {
                let and_op = prog.ops.len() as u32;
                prog.ops.push([3, prev, cmp_op, 0]);
                and_op
            }
        });
    }
    for &(rc, slot) in binds {
        let ci = col_idx(remap_col(rc, col_map));
        prog.binds.push((Bind::Read(Read { src: Src::Col(ci), doc: false }), slot));
    }
    let part = ClassPart::scan(rel_off, &rel_cols, &prog)
        .map_err(|e| anyhow::anyhow!("gpu ClassPart::scan: {e}"))?
        .rows(lo, hi);
    Ok(part)
}

fn build_probe_prog(
    keys: &[(usize, KeyPlan)],
    binds: &[(usize, usize)],
    tests: &[(usize, usize)],
    extra_col: Option<usize>,
    col_map: Option<&[usize]>,
    extra_eqs: &[(usize, i64)],
    keys_pre_mapped: bool,
) -> (Vec<(Val, usize)>, Vec<usize>, RowProg, Option<usize>) {
    let key_map = if keys_pre_mapped { None } else { col_map };
    let mut all_cols: Vec<usize> = keys.iter().map(|&(c, _)| remap_col(c, key_map)).collect();
    let kv: Vec<(Val, usize)> = keys.iter().map(|&(c, k)| (to_val(k), remap_col(c, key_map))).collect();
    let mut at = |rc: usize| -> usize {
        if let Some(i) = all_cols.iter().position(|&c| c == rc) {
            i
        } else {
            all_cols.push(rc);
            all_cols.len() - 1
        }
    };
    let mut prog = RowProg::default();
    for &(a, b) in tests {
        let ca = at(remap_col(a, col_map));
        let cb = at(remap_col(b, col_map));
        prog.tests.push((ca, cb));
    }
    for &(rc, val) in extra_eqs {
        let ci = at(rc);
        let c_slot = prog.cols.len() as u32;
        prog.cols.push(Read { src: Src::Col(ci), doc: false });
        let p_slot = prog.pars.len() as u32;
        prog.pars.push(Read { src: Src::Const(val), doc: false });
        let cmp_op = prog.ops.len() as u32;
        prog.ops.push([0, c_slot, p_slot | 0x8000_0000, 64 << 8]);
        prog.last = Some(match prog.last {
            None => cmp_op,
            Some(prev) => {
                let and_op = prog.ops.len() as u32;
                prog.ops.push([3, prev, cmp_op, 0]);
                and_op
            }
        });
    }
    for &(rc, slot) in binds {
        let ci = at(remap_col(rc, col_map));
        prog.binds.push((Bind::Read(Read { src: Src::Col(ci), doc: false }), slot));
    }
    let extra_idx = extra_col.map(|c| at(remap_col(c, col_map)));
    let extra_cols = all_cols[keys.len()..].to_vec();
    (kv, extra_cols, prog, extra_idx)
}

/// Chooses the GPU view walk (`CPW_*`) for a device-resident syntax view (A1), mirroring `setfix::class_site`.
#[cfg(feature = "device")]
fn choose_view_walk(
    kind: u32,
    dir: u64,
    keyed_cols: &[usize],
    by_cols: &[usize],
    kind_table: Option<KindTableAt>,
) -> Option<(u32, u64)> {
    let own = if (VKIND_LOC_LINE..=VKIND_LOC_DOCOF).contains(&kind) || kind == VKIND_UNIT {
        0
    } else if kind == VKIND_FIELD {
        2
    } else {
        1
    };
    let owns = kind == VKIND_NODE || kind == VKIND_CHILD || kind == VKIND_FIELD || own == 0;
    let table = kind_table.filter(|t| dir != 0 && t.dir == dir);
    if (kind == VKIND_CHILD || kind == VKIND_FIELD) && by_cols.first() == Some(&0) && !by_cols.contains(&own) {
        Some((CPW_PARENT, 0))
    } else if owns && by_cols.contains(&own) {
        Some((CPW_OWN, 0))
    } else if kind == VKIND_UNIT && by_cols == [1] {
        Some((CPW_UNIT, 0))
    } else if kind == VKIND_NODE && keyed_cols.contains(&2) && !keyed_cols.contains(&1) {
        table.map(|t| (CPW_KIND, dir - t.dir_at + t.at))
    } else if by_cols.is_empty() {
        Some((CPW_ROWS, 0))
    } else {
        None
    }
}

fn build_filter_part(a: Read, b: Read, cmp: u32) -> anyhow::Result<ClassPart> {
    let prog = RowProg {
        cols: vec![a],
        pars: vec![b],
        ops: vec![[0, 0, 0x8000_0000, cmp | (64 << 8)]],
        last: Some(0),
        ..RowProg::default()
    };
    ClassPart::filter(&prog).map_err(|e| anyhow::anyhow!("gpu ClassPart::filter: {e}"))
}

/// Output of a single GPU UKL pipeline execution (`FactsPart` written directly by the GPU, ready for zero-copy
/// adoption by `LocalRel::append_fresh_part`).
pub struct GpuPipelineOut {
    pub part: FactsPart,
    pub rows: u32,
    pub launches: u32,
    pub seconds: f64,
}

/// Builds `ClassPart`s, block references, view bindings, and GPU `IndexBuild` descriptors for `prep`.
#[cfg(feature = "device")]
struct BuiltGpuRule<'a> {
    parts: Vec<ClassPart>,
    blocks: Vec<&'a rerail_blocks::block::Block>,
    far_holders: Vec<Option<(Arc<rerail_logic_core::code_rule_dsl::facts::rows::Facts>, u32)>>,
    indexes: Vec<rerail_join_classes::device::IndexBuild>,
    views: Option<rerail_join_classes::device::ViewBinds>,
    view_checks: Vec<&'a ViewInPlace>,
    head_part: FactsPart,
    guess: usize,
}

#[cfg(feature = "device")]
fn build_gpu_rule<'a>(
    plan: &ConePlan,
    pi: usize,
    inputs: &[Arc<HeldRel>],
    prep: &'a PreparedGpuPipeline,
    window: ScanWindow,
) -> anyhow::Result<Option<BuiltGpuRule<'a>>> {
    let p = &plan.pipelines[pi];
    let scan_n = match &p.ops[0] {
        OpPlan::Scan { src: ScanSrc::Input(scan_inp), .. } => match &prep.bound[0].1 {
            BoundInput::View { rows, .. } => *rows,
            BoundInput::Block { ib, .. } => ib.rows.min(inputs[*scan_inp].n as u32),
        },
        _ => return Ok(None),
    };
    let (scan_lo, scan_hi) = window.clamp(0, scan_n);
    if scan_lo >= scan_hi {
        return Ok(None);
    }

    let window_frac = f64::from(scan_hi - scan_lo) / f64::from(scan_n.max(1));
    let init_cap = ((prep.est_rows as f64 * window_frac).ceil() as usize).clamp(64, 1_048_576);
    let head_part = FactsPart::for_writes_with_room(prep.head_k, init_cap, 0).map_err(|e| anyhow::anyhow!("{e}"))?;
    let head_off = offset(&head_part.facts().block, head_part.rel());

    let mut parts: Vec<ClassPart> = Vec::with_capacity(p.ops.len() + 1);
    let mut blocks: Vec<&rerail_blocks::block::Block> = Vec::with_capacity(prep.bound.len());
    let mut far_holders: Vec<Option<(Arc<rerail_logic_core::code_rule_dsl::facts::rows::Facts>, u32)>> =
        Vec::with_capacity(prep.bound.len());
    let mut indexes: Vec<rerail_join_classes::device::IndexBuild> = Vec::new();
    let mut view_in_places: Vec<&ViewInPlace> = Vec::new();

    let mut bound_cursor = 0usize;
    for (op_idx, op) in p.ops.iter().enumerate() {
        match op {
            OpPlan::Scan { binds, consts, tests, .. } => {
                let (b_op, ref bi) = prep.bound[bound_cursor];
                debug_assert_eq!(b_op, op_idx);
                bound_cursor += 1;
                match bi {
                    BoundInput::Block { ib, col_map, eqs, .. } => {
                        let rel_off = offset(&ib.facts.block, ib.relation());
                        let mut cp = build_scan_part(
                            rel_off,
                            scan_lo,
                            scan_hi,
                            binds,
                            consts,
                            tests,
                            col_map.as_deref(),
                            eqs,
                        )?;
                        if ib.dead != 0 {
                            cp = cp.killed(ib.dead as u64);
                        }
                        parts.push(cp);
                        blocks.push(&ib.facts.block);
                        far_holders.push(ib.far().zip(ib.far_link_at()).map(|(f, a)| (f, a as u32)));
                    }
                    BoundInput::View { dir, kind, rows, in_place, kind_table, col_map, eqs } => {
                        // Windowed sub-range over a view falls back to full-view scan on GPU only when full window.
                        if scan_lo != 0 || scan_hi != *rows {
                            return Ok(None);
                        }
                        let mut vkeys: Vec<(usize, KeyPlan)> = consts
                            .iter()
                            .map(|&(c, v)| (col_map[c], KeyPlan::Const(v)))
                            .collect();
                        vkeys.extend(eqs.iter().map(|&(c, v)| (c, KeyPlan::Const(v))));
                        let keyed: Vec<usize> = vkeys.iter().map(|&(c, _)| c).collect();
                        let Some((walk, table)) = choose_view_walk(*kind, *dir, &keyed, &[], *kind_table) else {
                            return Ok(None);
                        };
                        let (kv, extra_cols, prog, _) =
                            build_probe_prog(&vkeys, binds, tests, None, Some(col_map), &[], true);
                        let cp = ClassPart::probe(0, 0, &kv, &extra_cols, &prog)
                            .map_err(|e| anyhow::anyhow!("gpu view scan: {e}"))?
                            .viewed(*dir, *kind, *rows, walk, table, 0);
                        parts.push(cp);
                        view_in_places.push(in_place);
                    }
                }
            }
            OpPlan::Probe { keys, binds, tests, neg, semi, .. } => {
                let (b_op, ref bi) = prep.bound[bound_cursor];
                debug_assert_eq!(b_op, op_idx);
                bound_cursor += 1;
                let use_binds: &[(usize, usize)] = if *neg || *semi { &[] } else { binds };
                match bi {
                    BoundInput::Block { ib, index, gpu_build, col_map, eqs } => {
                        let idx = index.expect("probe hash index");
                        let block_slot = blocks.len();
                        if let Some(res) = gpu_build {
                            indexes.push(res.index_build(block_slot));
                        }
                        let rel_off = offset(&ib.facts.block, ib.relation());
                        let (kv, extra_cols, prog, _) =
                            build_probe_prog(keys, use_binds, tests, None, col_map.as_deref(), eqs, false);
                        let mut cp = ClassPart::probe(rel_off, idx, &kv, &extra_cols, &prog)
                            .map_err(|e| anyhow::anyhow!("gpu ClassPart::probe: {e}"))?;
                        if ib.dead != 0 {
                            cp = cp.killed(ib.dead as u64);
                        }
                        parts.push(cp);
                        blocks.push(&ib.facts.block);
                        far_holders.push(ib.far().zip(ib.far_link_at()).map(|(f, a)| (f, a as u32)));
                    }
                    BoundInput::View { dir, kind, rows, in_place, kind_table, col_map, eqs } => {
                        let by: Vec<usize> = keys.iter().map(|&(c, _)| col_map[c]).collect();
                        let mut vkeys: Vec<(usize, KeyPlan)> = keys.iter().map(|&(c, k)| (col_map[c], k)).collect();
                        vkeys.extend(eqs.iter().map(|&(c, v)| (c, KeyPlan::Const(v))));
                        let keyed: Vec<usize> = vkeys.iter().map(|&(c, _)| c).collect();
                        let Some((walk, table)) = choose_view_walk(*kind, *dir, &keyed, &by, *kind_table) else {
                            return Ok(None);
                        };
                        let (kv, extra_cols, prog, _) =
                            build_probe_prog(&vkeys, use_binds, tests, None, Some(col_map), &[], true);
                        let cp = ClassPart::probe(0, 0, &kv, &extra_cols, &prog)
                            .map_err(|e| anyhow::anyhow!("gpu view probe: {e}"))?
                            .viewed(*dir, *kind, *rows, walk, table, 0);
                        parts.push(cp);
                        view_in_places.push(in_place);
                    }
                }
            }
            OpPlan::Agg { kind, keys, tests, col, out, bind, .. } => {
                let (b_op, ref bi) = prep.bound[bound_cursor];
                debug_assert_eq!(b_op, op_idx);
                bound_cursor += 1;
                let kind_u32 = match kind {
                    AggKind::Count => 0u32,
                    AggKind::Sum => 1u32,
                    AggKind::Min => 2u32,
                    AggKind::Max => 3u32,
                    _ => return Ok(None),
                };
                let extra = if kind_u32 == 0 { None } else { *col };
                match bi {
                    BoundInput::Block { ib, index, gpu_build, col_map, eqs } => {
                        let idx = index.expect("agg hash index");
                        let block_slot = blocks.len();
                        if let Some(res) = gpu_build {
                            indexes.push(res.index_build(block_slot));
                        }
                        let rel_off = offset(&ib.facts.block, ib.relation());
                        let (kv, extra_cols, prog, col_idx) =
                            build_probe_prog(keys, &[], tests, extra, col_map.as_deref(), eqs, false);
                        let mut cp = ClassPart::agg(rel_off, idx, &kv, &extra_cols, &prog, kind_u32, col_idx, *bind, *out)
                            .map_err(|e| anyhow::anyhow!("gpu ClassPart::agg: {e}"))?;
                        if ib.dead != 0 {
                            cp = cp.killed(ib.dead as u64);
                        }
                        parts.push(cp);
                        blocks.push(&ib.facts.block);
                        far_holders.push(ib.far().zip(ib.far_link_at()).map(|(f, a)| (f, a as u32)));
                    }
                    BoundInput::View { dir, kind: vkind, rows, in_place, kind_table, col_map, eqs } => {
                        let by: Vec<usize> = keys.iter().map(|&(c, _)| col_map[c]).collect();
                        let mut vkeys: Vec<(usize, KeyPlan)> = keys.iter().map(|&(c, k)| (col_map[c], k)).collect();
                        vkeys.extend(eqs.iter().map(|&(c, v)| (c, KeyPlan::Const(v))));
                        let keyed: Vec<usize> = vkeys.iter().map(|&(c, _)| c).collect();
                        let Some((walk, table)) = choose_view_walk(*vkind, *dir, &keyed, &by, *kind_table) else {
                            return Ok(None);
                        };
                        let (kv, extra_cols, prog, col_idx) =
                            build_probe_prog(&vkeys, &[], tests, extra, Some(col_map), &[], true);
                        let cp = ClassPart::agg(0, 0, &kv, &extra_cols, &prog, kind_u32, col_idx, *bind, *out)
                            .map_err(|e| anyhow::anyhow!("gpu view agg: {e}"))?
                            .viewed(*dir, *vkind, *rows, walk, table, 0);
                        parts.push(cp);
                        view_in_places.push(in_place);
                    }
                }
            }
            OpPlan::Eq { a, b } => parts.push(build_filter_part(to_read(*a), to_read(*b), 0)?),
            OpPlan::Ne { a, b } => parts.push(build_filter_part(to_read(*a), to_read(*b), 1)?),
            OpPlan::Lt { a, b, or_eq } => {
                parts.push(build_filter_part(to_read(*a), to_read(*b), if *or_eq { 3 } else { 2 })?)
            }
            OpPlan::Doc { a, b, eq } => {
                parts.push(build_filter_part(to_doc_read(*a), to_doc_read(*b), if *eq { 0 } else { 1 })?)
            }
            OpPlan::Let { out, src } => {
                parts.push(
                    ClassPart::map(&[(to_read(*src), *out)]).map_err(|e| anyhow::anyhow!("gpu ClassPart::map: {e}"))?,
                );
            }
            OpPlan::DocOf { out, n, bind: true } => {
                parts.push(
                    ClassPart::map(&[(to_doc_read(*n), *out)])
                        .map_err(|e| anyhow::anyhow!("gpu ClassPart::map: {e}"))?,
                );
            }
            _ => return Ok(None),
        }
    }

    // Check Metal 31-buffer (`UKL_BLOCKS = 20`) ceiling before emitting!
    if ArenaBlockPacker::distinct_blocks(&blocks) > MAX_SAFE_GPU_BLOCKS {
        return Ok(None);
    }

    let SinkPlan::Head { out: terms, .. } = &p.sink else {
        return Ok(None);
    };
    let emit_vals: Vec<Val> = terms
        .iter()
        .map(|t| match *t {
            TermPlan::Slot(s) => Val::Slot(s),
            TermPlan::Const(c) => Val::Const(c),
            TermPlan::Cat(..) => unreachable!(),
        })
        .collect();
    parts.push(ClassPart::emit_of(head_off, &emit_vals).map_err(|e| anyhow::anyhow!("gpu ClassPart::emit_of: {e}"))?);

    let views = if view_in_places.is_empty() {
        None
    } else {
        let mut vb = rerail_join_classes::device::ViewBinds::default();
        let first_fmt = view_in_places[0].format;
        vb.format = if view_in_places.iter().all(|v| v.format == first_fmt) { first_fmt } else { 0 };
        if vb.format != 0 {
            let at = std::mem::offset_of!(rerail_clif::view::TapeView, format);
            vb.prelude = format!("#define clif_view(v,a) (((a)=={at}u)?{}u:(v)[(a)/4u])\n", vb.format);
        }
        for v in &view_in_places {
            vb.reads.extend(v.buffers.iter().cloned());
            vb.fixed.extend(v.fixed.iter().cloned());
            vb.caches.extend(v.caches.iter().filter_map(|z| z.buffer.clone()));
        }
        Some(vb)
    };

    Ok(Some(BuiltGpuRule {
        parts,
        blocks,
        far_holders,
        indexes,
        views,
        view_checks: view_in_places,
        head_part,
        guess: init_cap,
    }))
}

/// Dispatches `prep` on the GPU over shared input blocks/views restricted to `window` `[lo..hi)`.
/// Returns `Ok(None)` if the device is unavailable, a 64-bit `Sum` overflowed, or a 16z view cache missed.
#[cfg(feature = "device")]
pub fn run_prepared_gpu(
    plan: &ConePlan,
    pi: usize,
    inputs: &[Arc<HeldRel>],
    prep: &PreparedGpuPipeline,
    window: ScanWindow,
) -> anyhow::Result<Option<GpuPipelineOut>> {
    use rerail_join_classes::device::{HeadRun, RuleRun, run_stratum};

    if prep.empty_short_circuit {
        let part = FactsPart::for_writes_with_room(prep.head_k, 16, 0).map_err(|e| anyhow::anyhow!("{e}"))?;
        return Ok(Some(GpuPipelineOut { part, rows: 0, launches: 0, seconds: 0.0 }));
    }
    let scan_n = match &plan.pipelines[pi].ops[0] {
        OpPlan::Scan { src: ScanSrc::Input(scan_inp), .. } => match &prep.bound[0].1 {
            BoundInput::View { rows, .. } => *rows,
            BoundInput::Block { ib, .. } => ib.rows.min(inputs[*scan_inp].n as u32),
        },
        _ => return Ok(None),
    };
    let (scan_lo, scan_hi) = window.clamp(0, scan_n);
    if scan_lo >= scan_hi {
        let part = FactsPart::for_writes_with_room(prep.head_k, 16, 0).map_err(|e| anyhow::anyhow!("{e}"))?;
        return Ok(Some(GpuPipelineOut { part, rows: 0, launches: 0, seconds: 0.0 }));
    }
    // Any `Ok(None)` from `build_gpu_rule` (e.g. a sub-window over a device view, unsupported view walk, or exceeding
    // `MAX_SAFE_GPU_BLOCKS`) means the GPU declined this rule and MUST return `Ok(None)` so callers fall back to CPU!
    let Some(built) = build_gpu_rule(plan, pi, inputs, prep, window)? else {
        return Ok(None);
    };

    let fars: Vec<Option<(&rerail_blocks::block::Block, u32)>> =
        built.far_holders.iter().map(|opt| opt.as_ref().map(|(f, a)| (f.block.as_ref(), *a))).collect();
    let rule = RuleRun {
        chain: &prep.chain,
        parts: &built.parts,
        blocks: built.blocks,
        fars,
        head: 0,
        guess: built.guess,
        atoms: None,
        automata: None,
        kept: None,
        indexes: &built.indexes,
        screens: Vec::new(),
        views: built.views.as_ref(),
    };
    let head_run = HeadRun {
        block: &built.head_part.facts().block,
        rel: built.head_part.rel(),
        held: None,
        rows: 0,
        sort: None,
        lat: None,
    };
    let ran = match run_stratum(&[rule], &[head_run]) {
        Ok(r) => r,
        Err(e) => return Err(anyhow::anyhow!("gpu run_stratum: {e}")),
    };
    if ran.over || built.view_checks.iter().any(|v| v.cache_failed() > v.failed) {
        return Ok(None);
    }
    let written = ran.rows.first().copied().unwrap_or(0);
    debug_assert_eq!(built.head_part.len(), written);
    Ok(Some(GpuPipelineOut { part: built.head_part, rows: written, launches: ran.launches, seconds: ran.seconds }))
}

#[cfg(not(feature = "device"))]
pub fn run_prepared_gpu(
    _plan: &ConePlan,
    _pi: usize,
    _inputs: &[Arc<HeldRel>],
    _prep: &PreparedGpuPipeline,
    _window: ScanWindow,
) -> anyhow::Result<Option<GpuPipelineOut>> {
    Ok(None)
}

/// Commits any GPU-built hash indexes (`ReservedGpuIndex`) held by `prep` once the GPU command buffer has completed.
fn commit_gpu_indexes(prep: &mut PreparedGpuPipeline) {
    for (_, bi) in &mut prep.bound {
        if let BoundInput::Block { gpu_build: Some(res), .. } = bi {
            res.commit();
        }
    }
}

/// Wave command-buffer batcher (A4): encodes multiple independent prepared GPU pipelines into ONE shared GPU `Pass`
/// (`Launch::encode` -> single `pass.commit_wait()` -> `Launch::after`), amortizing Metal's ~200 µs wall / ~85 µs host
/// CPU submission cost across all pipelines in the wave.
pub struct GpuConeWave<'a> {
    items: Vec<(&'a ConePlan, usize, &'a [Arc<HeldRel>], &'a PreparedGpuPipeline, ScanWindow)>,
}

impl<'a> Default for GpuConeWave<'a> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> GpuConeWave<'a> {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn push(
        &mut self,
        plan: &'a ConePlan,
        pi: usize,
        inputs: &'a [Arc<HeldRel>],
        prep: &'a PreparedGpuPipeline,
        window: ScanWindow,
    ) {
        self.items.push((plan, pi, inputs, prep, window));
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Executes every queued pipeline in as few GPU command buffers as possible (1 `Pass` when no queue overflows).
    #[cfg(feature = "device")]
    pub fn run(self) -> anyhow::Result<Vec<Option<GpuPipelineOut>>> {
        use rerail_accel_gpu::gpu::join::Pass;
        use rerail_join_classes::device::{HeadRun, Launch, RuleRun};

        let n = self.items.len();
        let mut results: Vec<Option<GpuPipelineOut>> = (0..n).map(|_| None).collect();
        if n == 0 {
            return Ok(results);
        }

        struct Pending<'a> {
            idx: usize,
            prep: &'a PreparedGpuPipeline,
            built: BuiltGpuRule<'a>,
            launch: Option<Launch>,
        }

        let mut active: Vec<Pending<'a>> = Vec::with_capacity(n);
        for (idx, (plan, pi, inputs, prep, window)) in self.items.into_iter().enumerate() {
            if prep.empty_short_circuit {
                let part = FactsPart::for_writes_with_room(prep.head_k, 16, 0).map_err(|e| anyhow::anyhow!("{e}"))?;
                results[idx] = Some(GpuPipelineOut { part, rows: 0, launches: 0, seconds: 0.0 });
                continue;
            }
            let Some(built) = build_gpu_rule(plan, pi, inputs, prep, window)? else {
                continue;
            };
            active.push(Pending { idx, prep, built, launch: None });
        }

        // Enter an evaluation launch scope (decision 0601): re-entrant if the caller is already inside one, and
        // required when `GpuConeWave::run` executes on a `std::thread::scope` worker thread alongside CPU roots.
        let _evaluation = rerail_accel_gpu::gpu::launch::LaunchScope::enter();

        // Loop until every pending cone in the wave finishes (normally 1 single shared `Pass`!).
        while !active.is_empty() {
            let pass = Pass::new().map_err(|e| anyhow::anyhow!("gpu wave Pass::new: {e}"))?;
            for item in &mut active {
                let fars: Vec<Option<(&rerail_blocks::block::Block, u32)>> = item
                    .built
                    .far_holders
                    .iter()
                    .map(|opt| opt.as_ref().map(|(f, a)| (f.block.as_ref(), *a)))
                    .collect();
                let rules = [RuleRun {
                    chain: &item.prep.chain,
                    parts: &item.built.parts,
                    blocks: item.built.blocks.clone(),
                    fars,
                    head: 0,
                    guess: item.built.guess,
                    atoms: None,
                    automata: None,
                    kept: None,
                    indexes: &item.built.indexes,
                    screens: Vec::new(),
                    views: item.built.views.as_ref(),
                }];
                let heads = [HeadRun {
                    block: &item.built.head_part.facts().block,
                    rel: item.built.head_part.rel(),
                    held: None,
                    rows: 0,
                    sort: None,
                    lat: None,
                }];
                if item.launch.is_none() {
                    item.launch = Some(
                        Launch::new(&rules, &heads)
                            .map_err(|e| anyhow::anyhow!("gpu wave Launch::new: {e}"))?,
                    );
                }
                item.launch
                    .as_mut()
                    .expect("launch initialized")
                    .encode(&rules, &heads, &pass)
                    .map_err(|e| anyhow::anyhow!("gpu wave Launch::encode: {e}"))?;
            }
            let seconds = pass.commit_wait().map_err(|e| anyhow::anyhow!("gpu wave commit_wait: {e}"))?;
            let per_item_sec = seconds / (active.len() as f64).max(1.0);

            let mut next_active = Vec::new();
            for mut item in active {
                let done = {
                    let fars: Vec<Option<(&rerail_blocks::block::Block, u32)>> = item
                        .built
                        .far_holders
                        .iter()
                        .map(|opt| opt.as_ref().map(|(f, a)| (f.block.as_ref(), *a)))
                        .collect();
                    let rules = [RuleRun {
                        chain: &item.prep.chain,
                        parts: &item.built.parts,
                        blocks: item.built.blocks.clone(),
                        fars,
                        head: 0,
                        guess: item.built.guess,
                        atoms: None,
                        automata: None,
                        kept: None,
                        indexes: &item.built.indexes,
                        screens: Vec::new(),
                        views: item.built.views.as_ref(),
                    }];
                    let heads = [HeadRun {
                        block: &item.built.head_part.facts().block,
                        rel: item.built.head_part.rel(),
                        held: None,
                        rows: 0,
                        sort: None,
                        lat: None,
                    }];
                    item.launch
                        .as_mut()
                        .expect("launch initialized")
                        .after(&rules, &heads, per_item_sec)
                        .map_err(|e| anyhow::anyhow!("gpu wave Launch::after: {e}"))?
                };
                if let Some(ran) = done {
                    if !ran.over && !item.built.view_checks.iter().any(|v| v.cache_failed() > v.failed) {
                        let written = ran.rows.first().copied().unwrap_or(0);
                        results[item.idx] = Some(GpuPipelineOut {
                            part: item.built.head_part,
                            rows: written,
                            launches: ran.launches,
                            seconds: ran.seconds,
                        });
                    }
                } else {
                    next_active.push(item);
                }
            }
            active = next_active;
        }
        Ok(results)
    }

    #[cfg(not(feature = "device"))]
    pub fn run(self) -> anyhow::Result<Vec<Option<GpuPipelineOut>>> {
        Ok((0..self.items.len()).map(|_| None).collect())
    }
}

/// Executes a `ConeStage::Recursive` cone 100% GPU-resident across delta rounds via `join_classes::device::run_rounds`
/// (`ClassPart::over_head`, `MapOf`) with zero CPU round-trips between iterations (A2).
/// Returns `Ok(Some(report))` if handled on GPU, or `Ok(None)` to fall back cleanly to CPU `runner::run_cone`.
#[cfg(feature = "device")]
pub fn run_cone_recursive_gpu<R: RunAt + ?Sized>(
    plan: &ConePlan,
    at: &mut R,
) -> anyhow::Result<Option<GpuExecutionReport>> {
    use rerail_join_classes::device::{HeadRun, MapOf, RuleRun, run_rounds};

    let t0 = Instant::now();
    if plan.stages.len() != 1 || !plan.gates.is_empty() || !plan.requests.is_empty() || !gpu_available() {
        return Ok(None);
    }
    let ConeStage::Recursive { heads: rec_heads, seeds, steps: deltas } = &plan.stages[0] else {
        return Ok(None);
    };
    if rec_heads.is_empty() || seeds.is_empty() || deltas.is_empty() {
        return Ok(None);
    }
    if rec_heads.iter().any(|&h| plan.heads[h].lattice.is_some() || plan.heads[h].k == 0 || plan.heads[h].k > 8) {
        return Ok(None);
    }

    // Check every seed and delta pipeline is GPU-lowerable (`KERNELS` or `class_interp`).
    let mut seed_chains: Vec<Vec<&'static str>> = Vec::with_capacity(seeds.len());
    for &pi in seeds {
        let Some(c) = gpu_chain_names(plan, pi) else { return Ok(None) };
        seed_chains.push(c);
    }
    let mut delta_chains: Vec<Vec<&'static str>> = Vec::with_capacity(deltas.len());
    for &pi in deltas {
        let Some(c) = gpu_chain_names(plan, pi) else { return Ok(None) };
        delta_chains.push(c);
    }

    let mut inputs = Vec::with_capacity(plan.inputs.len());
    for s in &plan.inputs {
        inputs.push(at.held(s).map_err(|e| anyhow::anyhow!("cone {}: bind {s:?}: {e}", plan.name))?);
    }
    let mut input_blocks: Vec<Option<InBlock>> = Vec::with_capacity(inputs.len());
    for rel in &inputs {
        let ib = match resolve_held_rel(rel) {
            Some(BoundInput::Block { ib, col_map: None, eqs, .. }) if eqs.is_empty() => Some(ib),
            _ => None,
        };
        input_blocks.push(ib);
    }

    // Allocate one GPU-writable `FactsPart` per recursive head.
    let (cap, cut) = at.width_limits();
    let head_cap = cap.clamp(256, 262_144);
    let mut head_parts: Vec<FactsPart> = Vec::with_capacity(rec_heads.len());
    let mut head_pos = vec![usize::MAX; plan.heads.len()];
    for (local_h, &h) in rec_heads.iter().enumerate() {
        head_pos[h] = local_h;
        head_parts.push(
            FactsPart::for_writes_with_room(plan.heads[h].k, head_cap, 0).map_err(|e| anyhow::anyhow!("{e}"))?,
        );
    }

    let mut maps: Vec<MapOf> = Vec::new();
    let mut map_for = |local_h: usize, cols: &[u32], delta: bool| -> usize {
        if let Some(pos) = maps.iter().position(|m| m.head == local_h && m.cols == cols && m.delta == delta) {
            pos
        } else {
            maps.push(MapOf { head: local_h, cols: cols.to_vec(), delta });
            maps.len() - 1
        }
    };

    let build_rec_rule = |pi: usize,
                          chain: &[&'static str],
                          maps_fn: &mut dyn FnMut(usize, &[u32], bool) -> usize|
     -> anyhow::Result<Option<(Vec<ClassPart>, Vec<usize>, Vec<Option<usize>>, usize)>> {
        let p = &plan.pipelines[pi];
        let SinkPlan::Head { head, out: terms, .. } = &p.sink else { return Ok(None) };
        let lh = head_pos[*head];
        if lh == usize::MAX {
            return Ok(None);
        }
        let mut parts: Vec<ClassPart> = Vec::with_capacity(p.ops.len() + 1);
        // Each entry is `Some(inp_idx)` for an input block or `None` with `head_blk_idx` for a head block.
        let mut blk_refs: Vec<usize> = Vec::new();
        let mut is_head_blk: Vec<Option<usize>> = Vec::new();

        for (op, &_name) in p.ops.iter().zip(chain) {
            match op {
                OpPlan::Scan { src, binds, consts, tests, .. } => match *src {
                    ScanSrc::Input(inp_idx) => {
                        let Some(ref ib) = input_blocks[inp_idx] else { return Ok(None) };
                        let rel_off = offset(&ib.facts.block, ib.relation());
                        let mut cp = build_scan_part(rel_off, 0, ib.rows, binds, consts, tests, None, &[])?;
                        if ib.dead != 0 {
                            cp = cp.killed(ib.dead as u64);
                        }
                        parts.push(cp);
                        blk_refs.push(inp_idx);
                        is_head_blk.push(None);
                    }
                    ScanSrc::HeadFull(h) | ScanSrc::HeadDelta(h) => {
                        let is_delta = matches!(src, ScanSrc::HeadDelta(_));
                        let src_lh = head_pos[h];
                        if src_lh == usize::MAX || !consts.is_empty() {
                            return Ok(None);
                        }
                        let hp = &head_parts[src_lh];
                        let rel_off = offset(&hp.facts().block, hp.rel());
                        let cp = build_scan_part(rel_off, 0, 0, binds, &[], tests, None, &[])?
                            .over_head(src_lh, is_delta, None);
                        parts.push(cp);
                        blk_refs.push(0);
                        is_head_blk.push(Some(src_lh));
                    }
                    ScanSrc::Streamed => return Ok(None),
                },
                OpPlan::Probe { src, keys, binds, tests, neg, semi, .. } => {
                    let use_binds: &[(usize, usize)] = if *neg || *semi { &[] } else { binds };
                    match *src {
                        ProbeSrc::Input(inp_idx) => {
                            let Some(ref ib) = input_blocks[inp_idx] else { return Ok(None) };
                            let c16: Vec<u16> = keys.iter().map(|&(c, _)| c as u16).collect();
                            let Some(idx) = ib.own_index(&c16) else { return Ok(None) };
                            let rel_off = offset(&ib.facts.block, ib.relation());
                            let (kv, extra_cols, prog, _) = build_probe_prog(keys, use_binds, tests, None, None, &[], false);
                            let mut cp = ClassPart::probe(rel_off, idx, &kv, &extra_cols, &prog)
                                .map_err(|e| anyhow::anyhow!("gpu rec probe: {e}"))?;
                            if ib.dead != 0 {
                                cp = cp.killed(ib.dead as u64);
                            }
                            parts.push(cp);
                            blk_refs.push(inp_idx);
                            is_head_blk.push(None);
                        }
                        ProbeSrc::HeadFull(h) | ProbeSrc::HeadDelta(h) => {
                            let is_delta = matches!(src, ProbeSrc::HeadDelta(_));
                            let src_lh = head_pos[h];
                            if src_lh == usize::MAX {
                                return Ok(None);
                            }
                            let cols_u32: Vec<u32> = keys.iter().map(|&(c, _)| c as u32).collect();
                            let mid = maps_fn(src_lh, &cols_u32, is_delta);
                            let hp = &head_parts[src_lh];
                            let rel_off = offset(&hp.facts().block, hp.rel());
                            let (kv, extra_cols, prog, _) = build_probe_prog(keys, use_binds, tests, None, None, &[], false);
                            let cp = ClassPart::probe(rel_off, 0, &kv, &extra_cols, &prog)
                                .map_err(|e| anyhow::anyhow!("gpu rec head probe: {e}"))?
                                .over_head(src_lh, is_delta, Some(mid));
                            parts.push(cp);
                            blk_refs.push(0);
                            is_head_blk.push(Some(src_lh));
                        }
                    }
                }
                OpPlan::Eq { a, b } => parts.push(build_filter_part(to_read(*a), to_read(*b), 0)?),
                OpPlan::Ne { a, b } => parts.push(build_filter_part(to_read(*a), to_read(*b), 1)?),
                OpPlan::Lt { a, b, or_eq } => {
                    parts.push(build_filter_part(to_read(*a), to_read(*b), if *or_eq { 3 } else { 2 })?)
                }
                OpPlan::Doc { a, b, eq } => {
                    parts.push(build_filter_part(to_doc_read(*a), to_doc_read(*b), if *eq { 0 } else { 1 })?)
                }
                OpPlan::Let { out, src } => {
                    parts.push(ClassPart::map(&[(to_read(*src), *out)]).map_err(|e| anyhow::anyhow!("{e}"))?);
                }
                OpPlan::DocOf { out, n, bind: true } => {
                    parts.push(ClassPart::map(&[(to_doc_read(*n), *out)]).map_err(|e| anyhow::anyhow!("{e}"))?);
                }
                _ => return Ok(None),
            }
        }
        let head_off = offset(&head_parts[lh].facts().block, head_parts[lh].rel());
        let emit_vals: Vec<Val> = terms
            .iter()
            .map(|t| match *t {
                TermPlan::Slot(s) => Val::Slot(s),
                TermPlan::Const(c) => Val::Const(c),
                TermPlan::Cat(..) => unreachable!(),
            })
            .collect();
        parts.push(ClassPart::emit_of(head_off, &emit_vals).map_err(|e| anyhow::anyhow!("{e}"))?);
        Ok(Some((parts, blk_refs, is_head_blk, lh)))
    };

    let mut seed_built = Vec::with_capacity(seeds.len());
    for (&pi, chain) in seeds.iter().zip(&seed_chains) {
        let Some(b) = build_rec_rule(pi, chain, &mut map_for)? else { return Ok(None) };
        seed_built.push(b);
    }
    let mut delta_built = Vec::with_capacity(deltas.len());
    for (&pi, chain) in deltas.iter().zip(&delta_chains) {
        let Some(b) = build_rec_rule(pi, chain, &mut map_for)? else { return Ok(None) };
        delta_built.push(b);
    }

    let head_runs: Vec<HeadRun<'_>> = head_parts
        .iter()
        .map(|hp| HeadRun { block: &hp.facts().block, rel: hp.rel(), held: None, rows: 0, sort: None, lat: None })
        .collect();

    let mut seed_runs: Vec<RuleRun<'_>> = Vec::with_capacity(seed_built.len());
    for (chain, (parts, blk_refs, is_head_blk, lh)) in seed_chains.iter().zip(&seed_built) {
        let mut blocks: Vec<&rerail_blocks::block::Block> = Vec::with_capacity(blk_refs.len());
        for (&inp_idx, &h_opt) in blk_refs.iter().zip(is_head_blk) {
            if let Some(sh) = h_opt {
                blocks.push(head_parts[sh].facts().block.as_ref());
            } else {
                blocks.push(input_blocks[inp_idx].as_ref().expect("input block").facts.block.as_ref());
            }
        }
        seed_runs.push(RuleRun {
            chain,
            parts,
            blocks,
            fars: Vec::new(),
            head: *lh,
            guess: 256,
            atoms: None,
            automata: None,
            kept: None,
            indexes: &[],
            screens: Vec::new(),
            views: None,
        });
    }
    let mut delta_runs: Vec<RuleRun<'_>> = Vec::with_capacity(delta_built.len());
    for (chain, (parts, blk_refs, is_head_blk, lh)) in delta_chains.iter().zip(&delta_built) {
        let mut blocks: Vec<&rerail_blocks::block::Block> = Vec::with_capacity(blk_refs.len());
        for (&inp_idx, &h_opt) in blk_refs.iter().zip(is_head_blk) {
            if let Some(sh) = h_opt {
                blocks.push(head_parts[sh].facts().block.as_ref());
            } else {
                blocks.push(input_blocks[inp_idx].as_ref().expect("input block").facts.block.as_ref());
            }
        }
        delta_runs.push(RuleRun {
            chain,
            parts,
            blocks,
            fars: Vec::new(),
            head: *lh,
            guess: 256,
            atoms: None,
            automata: None,
            kept: None,
            indexes: &[],
            screens: Vec::new(),
            views: None,
        });
    }

    let ran = match run_rounds(&seed_runs, &delta_runs, &head_runs, &maps, 0, &mut |_| true, None) {
        Ok(r) => r,
        Err(_) => return Ok(None),
    };
    if ran.over {
        return Ok(None);
    }

    let mut merged = LocalRels::for_heads(&plan.heads, &plan.first_orders, &plan.producer_writes);
    merged.set_row_cap_all(cap);
    let mut total_gpu_rows = 0u32;
    for (local_h, (hp, &rows)) in head_parts.into_iter().zip(&ran.rows).enumerate() {
        let h = rec_heads[local_h];
        total_gpu_rows = total_gpu_rows.saturating_add(rows);
        if let Some(dst) = merged.get_mut(h) {
            if rows > 0 && rows <= dst.row_cap {
                dst.append_fresh_part(hp, rows);
            } else if rows > dst.row_cap {
                let k = dst.k;
                let mut row = vec![0i64; k];
                for id in 0..dst.row_cap {
                    for (c, slot) in row.iter_mut().enumerate() {
                        *slot = hp.rel().get(id, c);
                    }
                    dst.push_unique(&row);
                }
                dst.capped = true;
            }
        }
    }
    for tbl in merged.capped_heads() {
        at.on_width_cap(&tbl, cap, cut)?;
    }
    if check_gpu() {
        verify_gpu_against_cpu("rec_built", plan, at, &rerail_exec::pipeline::NoJit, &merged);
    }
    let mut merged_rows = 0u32;
    for (h, info) in plan.heads.iter().enumerate() {
        if info.role == HeadRole::Exit {
            if let Some(held) = merged.take_exit(h) {
                merged_rows += held.n as u32;
                at.publish_exit(h, held)?;
            }
        }
    }
    let wall_ns = t0.elapsed().as_nanos() as u64;
    at.count().exec(&plan.name, plan.pipelines.len() as u64, ran.rounds as u64, u64::from(merged_rows), wall_ns);
    Ok(Some(GpuExecutionReport {
        decision: PlacementDecision {
            target: PLACEMENT_GPU,
            split: total_gpu_rows,
            est_cpu_cost: 0,
            est_gpu_cost: 0,
        },
        gpu_rows: total_gpu_rows,
        cpu_rows: 0,
        merged_rows,
        gpu_launches: ran.launches,
        gpu_seconds: ran.seconds,
        wall_ns,
    }))
}

#[cfg(not(feature = "device"))]
pub fn run_cone_recursive_gpu<R: RunAt + ?Sized>(
    _plan: &ConePlan,
    _at: &mut R,
) -> anyhow::Result<Option<GpuExecutionReport>> {
    Ok(None)
}

/// Runs `plan` 100% on the GPU over shared `Facts` blocks (and syntax views / GPU-resident recursive rounds /
/// shared `LocalOrderBlock`s / `TapeView`s) when eligible and a GPU is available, else falls back cleanly to CPU `runner::run_cone`.
pub fn run_cone_gpu<R: RunAt + ?Sized>(
    plan: &ConePlan,
    at: &mut R,
    jit: &dyn JitRegistry,
) -> anyhow::Result<GpuExecutionReport> {
    if matches!(plan.stages.as_slice(), [ConeStage::Recursive { .. }]) {
        if let Some(rep) = run_cone_recursive_gpu(plan, at)? {
            return Ok(rep);
        }
    }
    run_cone_hybrid(plan, at, jit, 1.0)
}

/// Unified GPU backend dispatch plan: either a pre-compiled `BUILT` chain (`join_classes::device`) or a dynamically
/// lowered general `ConePlan` → UKL (`ukl_cone`, supporting `InSet`, arith `Func`, `Probe`/`Semi`/`Anti`/`Agg` over
/// shared `LocalOrderBlock`s, `TapeAxis`, `AstMatch`, and fused `Streamed` multi-stage cones).
enum GpuBackendPlan {
    Built(PreparedGpuPipeline),
    GeneralUkl(crate::ukl_cone::PreparedUklCone),
}

impl GpuBackendPlan {
    fn head(&self) -> usize {
        match self {
            GpuBackendPlan::Built(p) => p.head,
            GpuBackendPlan::GeneralUkl(p) => p.prog.head,
        }
    }

    fn is_deduped(&self) -> bool {
        matches!(self, GpuBackendPlan::Built(_))
    }

    fn run(
        &self,
        plan: &ConePlan,
        root_pi: usize,
        inputs: &[Arc<HeldRel>],
        window: ScanWindow,
    ) -> anyhow::Result<Option<GpuPipelineOut>> {
        match self {
            GpuBackendPlan::Built(p) => run_prepared_gpu(plan, root_pi, inputs, p, window),
            GpuBackendPlan::GeneralUkl(p) => {
                let out = crate::ukl_cone::run_prepared_ukl_cone(p, window)?;
                Ok(Some(GpuPipelineOut {
                    part: out.part,
                    rows: out.rows,
                    launches: out.launches,
                    seconds: out.seconds,
                }))
            }
        }
    }
}

/// Simultaneous Hybrid CPU+GPU scheduler over a `ConePlan` using shared `rerail_blocks` `Facts` blocks, shared-block
/// `LocalOrderBlock`s, and shared `TapeView` blocks:
/// - Evaluates `ConePlan::plan_descriptors` + `choose_placement` (`Cpu`, `Gpu`, or `Hybrid { split }`).
/// - Tries pre-compiled `BUILT` / `class_interp` UKL (`join_classes::device`, including views, dead rows & GPU
///   `class_index` builds) first, then general `ConePlan` → UKL (`ukl_cone`), handling `InSet`, arithmetic `Func`,
///   `Probe`/`Semi`/`Anti`/`Agg` over shared `LocalOrderBlock`s, `TapeAxis`, `AstMatch`, and fused `Streamed` cones!
/// - In `Gpu` mode: builds missing hash indexes ON GPU via `RuleRun::indexes` (`class_index`), dispatches 100% on GPU
///   UKL, commits GPU-built indexes, and adopts output rows into `LocalRel`.
/// - In `Hybrid` mode: spawns the GPU UKL dispatch on `[0..split)` and runs the CPU SIMD Cranelift JIT / AOT
///   worker on `[split..total)` **simultaneously** inside `std::thread::scope` over the exact same frozen input
///   blocks, `LocalOrderBlock`s, and tapes, then merges outputs with full deduplication & width caps!
pub fn run_cone_hybrid<R: RunAt + ?Sized>(
    plan: &ConePlan,
    at: &mut R,
    jit: &dyn JitRegistry,
    gpu_fraction: f32,
) -> anyhow::Result<GpuExecutionReport> {
    run_cone_hybrid_inner(plan, at, jit, Some(gpu_fraction), &PlacementModel::default(), false, false, None)
}

/// Simultaneous Hybrid CPU+GPU scheduler using an explicit [`crate::ukl_cone::UklConeCache`] (for `ClassExecutor`
/// and steady-state benchmarks reusing compiled UKL programs and shared-block `LocalOrderBlock`s).
pub fn run_cone_hybrid_cached<R: RunAt + ?Sized>(
    plan: &ConePlan,
    at: &mut R,
    jit: &dyn JitRegistry,
    gpu_fraction: f32,
    cache: &crate::ukl_cone::UklConeCache,
) -> anyhow::Result<GpuExecutionReport> {
    run_cone_hybrid_inner(plan, at, jit, Some(gpu_fraction), &PlacementModel::default(), false, false, Some(cache))
}

/// Simultaneous Hybrid CPU+GPU scheduler parameterized by a measured/learned `PlacementModel` (B3/C2).
/// Pass `gpu_fraction_override: None` to compute the dynamic equilibrium CPU+GPU split ratio from `model`!
pub fn run_cone_hybrid_with_model<R: RunAt + ?Sized>(
    plan: &ConePlan,
    at: &mut R,
    jit: &dyn JitRegistry,
    gpu_fraction_override: Option<f32>,
    model: &PlacementModel,
) -> anyhow::Result<GpuExecutionReport> {
    run_cone_hybrid_inner(plan, at, jit, gpu_fraction_override, model, false, false, None)
}

/// Like [`run_cone_hybrid_with_model`], using an explicit persistent [`crate::ukl_cone::UklConeCache`] and
/// optional `honor_work_floor` gating (preventing cold `MTLCompilerService` shader compilation on tiny strata).
pub fn run_cone_hybrid_with_model_cached<R: RunAt + ?Sized>(
    plan: &ConePlan,
    at: &mut R,
    jit: &dyn JitRegistry,
    gpu_fraction_override: Option<f32>,
    model: &PlacementModel,
    honor_work_floor: bool,
    cache: &crate::ukl_cone::UklConeCache,
) -> anyhow::Result<GpuExecutionReport> {
    run_cone_hybrid_inner(plan, at, jit, gpu_fraction_override, model, false, honor_work_floor, Some(cache))
}

/// Like [`run_cone_hybrid`], but forces the general `ConePlan` → UKL (`ukl_cone`) path even when a `BUILT` chain
/// exists (used to test and benchmark general UKL + shared `LocalOrderBlock` execution directly).
pub fn run_cone_ukl_hybrid<R: RunAt + ?Sized>(
    plan: &ConePlan,
    at: &mut R,
    jit: &dyn JitRegistry,
    gpu_fraction: f32,
) -> anyhow::Result<GpuExecutionReport> {
    run_cone_hybrid_inner(plan, at, jit, Some(gpu_fraction), &PlacementModel::default(), true, false, None)
}

/// Like [`run_cone_ukl_hybrid`], using an explicit [`crate::ukl_cone::UklConeCache`] to reuse lowered UKL programs
/// and shared-block `LocalOrderBlock`s across runs.
pub fn run_cone_ukl_hybrid_cached<R: RunAt + ?Sized>(
    plan: &ConePlan,
    at: &mut R,
    jit: &dyn JitRegistry,
    gpu_fraction: f32,
    cache: &crate::ukl_cone::UklConeCache,
) -> anyhow::Result<GpuExecutionReport> {
    run_cone_hybrid_inner(plan, at, jit, Some(gpu_fraction), &PlacementModel::default(), true, false, Some(cache))
}

/// Executes a multi-root acyclic cone (`roots.len() > 1`) in ONE batched GPU command buffer via `UklConeWave`,
/// deduplicating each root's output into its target `LocalRel` and publishing exits. Returns `Ok(None)` if any root
/// cannot lower to UKL, uses unsupported features, or falls below `min_rows_floor` / `cold_rows_floor`.
pub fn run_cone_wave_ukl<R: RunAt + ?Sized>(
    plan: &ConePlan,
    roots: &[usize],
    at: &mut R,
    cache: &crate::ukl_cone::UklConeCache,
) -> anyhow::Result<Option<GpuExecutionReport>> {
    run_cone_wave_ukl_gated(plan, roots, at, cache, 0, 0)
}

fn run_cone_wave_ukl_gated<R: RunAt + ?Sized>(
    plan: &ConePlan,
    roots: &[usize],
    at: &mut R,
    cache: &crate::ukl_cone::UklConeCache,
    min_rows_floor: u64,
    cold_rows_floor: u64,
) -> anyhow::Result<Option<GpuExecutionReport>> {
    let t0 = Instant::now();
    if roots.is_empty() || !plan.gates.is_empty() || !plan.requests.is_empty() {
        return Ok(None);
    }
    for &pi in roots {
        let exit_h = plan.flatten_streamed_pipeline(pi).map_or(plan.pipelines[pi].head, |f| f.head);
        if plan.heads[exit_h].lattice.is_some() {
            return Ok(None);
        }
    }
    let mut inputs = Vec::with_capacity(plan.inputs.len());
    for s in &plan.inputs {
        inputs.push(at.held(s).map_err(|e| anyhow::anyhow!("cone {}: bind {s:?}: {e}", plan.name))?);
    }
    if min_rows_floor > 0 || cold_rows_floor > 0 {
        let mut total_scan: u64 = 0;
        let mut all_compiled = true;
        for &pi in roots {
            if let Some(OpPlan::Scan { src: ScanSrc::Input(inp), .. }) = plan.pipelines[pi].ops.first() {
                total_scan = total_scan.saturating_add(inputs[*inp].n as u64);
            }
            if !cache.is_kernel_compiled(plan.digest, pi) {
                all_compiled = false;
            }
        }
        let needed = if all_compiled { min_rows_floor } else { cold_rows_floor.max(min_rows_floor) };
        if total_scan < needed {
            return Ok(None);
        }
    }
    let mut input_orders: Vec<Vec<rerail_exec::local::LocalOrder>> = vec![Vec::new(); inputs.len()];
    let mut preps = Vec::with_capacity(roots.len());
    for &pi in roots {
        let Some(p) = crate::ukl_cone::prepare_ukl_cone_cached(
            plan,
            pi,
            &inputs,
            None,
            &mut input_orders,
            Some(cache),
            |ti| at.tape_handle(ti),
        )? else {
            return Ok(None);
        };
        preps.push(p);
    }

    let mut wave = crate::ukl_cone::UklConeWave::new();
    for p in &preps {
        wave.push(p, p.default_window);
    }
    let outs = wave.run()?;
    for &pi in roots {
        cache.mark_kernel_compiled(plan.digest, pi);
    }

    let (cap, cut) = at.width_limits();
    let mut merged = LocalRels::for_heads(&plan.heads, &plan.first_orders, &plan.producer_writes);
    merged.set_row_cap_all(cap);

    let mut gpu_rows = 0u32;
    let mut gpu_launches = 0u32;
    let mut gpu_seconds = 0.0f64;
    for (p, gout) in preps.iter().zip(outs) {
        gpu_rows = gpu_rows.saturating_add(gout.rows);
        gpu_launches = gpu_launches.saturating_add(gout.launches);
        gpu_seconds += gout.seconds;
        if let Some(dst) = merged.get_mut(p.prog.head)
            && gout.rows > 0
        {
            let k = dst.k;
            let mut row = vec![0i64; k];
            for id in 0..gout.rows {
                for (c, slot) in row.iter_mut().enumerate() {
                    *slot = gout.part.rel().get(id, c);
                }
                if dst.n >= dst.row_cap {
                    dst.capped = true;
                    break;
                }
                dst.push_unique(&row);
            }
        }
    }
    for tbl in merged.capped_heads() {
        at.on_width_cap(&tbl, cap, cut)?;
    }
    if check_gpu() {
        verify_gpu_against_cpu("wave_ukl", plan, at, &rerail_exec::pipeline::NoJit, &merged);
    }
    let mut merged_rows = 0u32;
    for (h, info) in plan.heads.iter().enumerate() {
        if info.role == HeadRole::Exit
            && let Some(held) = merged.take_exit(h)
        {
            merged_rows += held.n as u32;
            at.publish_exit(h, held)?;
        }
    }
    Ok(Some(GpuExecutionReport {
        decision: PlacementDecision { target: PLACEMENT_GPU, split: gpu_rows, est_cpu_cost: 0, est_gpu_cost: 0 },
        gpu_rows,
        cpu_rows: 0,
        merged_rows,
        gpu_launches,
        gpu_seconds,
        wall_ns: t0.elapsed().as_nanos() as u64,
    }))
}

/// Executes a single-stage recursive SCC cone (`ConeStage::Recursive { heads, seeds, steps }`) via general `ukl_cone`
/// + `UklConeWave` (1 GPU command buffer for all seeds + 1 GPU command buffer per semi-naive `HeadDelta` fixpoint
/// round over shared `LocalRel` blocks & `LocalOrderBlock`s!). Supports `InSet`, int-arith `Func`, `TapeAxis`,
/// `AstMatch`, and fused `Streamed` pipelines inside recursive fixpoints!
pub fn run_cone_recursive_ukl<R: RunAt + ?Sized>(
    plan: &ConePlan,
    at: &mut R,
    cache: &crate::ukl_cone::UklConeCache,
) -> anyhow::Result<Option<GpuExecutionReport>> {
    run_cone_recursive_ukl_gated(plan, at, cache, 0, 0)
}

fn run_cone_recursive_ukl_gated<R: RunAt + ?Sized>(
    plan: &ConePlan,
    at: &mut R,
    cache: &crate::ukl_cone::UklConeCache,
    min_rows_floor: u64,
    cold_rows_floor: u64,
) -> anyhow::Result<Option<GpuExecutionReport>> {
    let t0 = Instant::now();
    if !plan.gates.is_empty() || !plan.requests.is_empty() {
        return Ok(None);
    }
    let [ConeStage::Recursive { seeds, steps, .. }] = plan.stages.as_slice() else {
        return Ok(None);
    };
    if seeds.is_empty() || steps.is_empty() {
        return Ok(None);
    }
    for info in &plan.heads {
        if info.lattice.is_some() {
            return Ok(None);
        }
    }

    let mut inputs = Vec::with_capacity(plan.inputs.len());
    for s in &plan.inputs {
        inputs.push(at.held(s).map_err(|e| anyhow::anyhow!("cone {}: bind {s:?}: {e}", plan.name))?);
    }
    if min_rows_floor > 0 || cold_rows_floor > 0 {
        let mut seed_scan: u64 = 0;
        let mut all_compiled = true;
        for &pi in seeds {
            if let Some(OpPlan::Scan { src: ScanSrc::Input(inp), .. }) = plan.pipelines[pi].ops.first() {
                seed_scan = seed_scan.saturating_add(inputs[*inp].n as u64);
            }
            if !cache.is_kernel_compiled(plan.digest, pi) {
                all_compiled = false;
            }
        }
        for &pi in steps {
            if !cache.is_kernel_compiled(plan.digest, pi) {
                all_compiled = false;
            }
        }
        let needed = if all_compiled { min_rows_floor } else { cold_rows_floor.max(min_rows_floor) };
        if seed_scan < needed {
            return Ok(None);
        }
    }
    // Verify all seed & step pipelines lower cleanly to UKL before running.
    for &pi in seeds.iter().chain(steps.iter()) {
        if cache.lower_cached(plan, pi).is_none() {
            return Ok(None);
        }
    }
    let mut input_orders: Vec<Vec<rerail_exec::local::LocalOrder>> = vec![Vec::new(); inputs.len()];

    let (cap, cut) = at.width_limits();
    let mut locals = LocalRels::for_heads(&plan.heads, &plan.first_orders, &plan.producer_writes);
    locals.set_row_cap_all(cap);

    let mut gpu_rows = 0u32;
    let mut gpu_launches = 0u32;
    let mut gpu_seconds = 0.0f64;

    let mut append_wave = |preps: &[crate::ukl_cone::PreparedUklCone],
                           outs: Vec<crate::ukl_cone::UklConeOut>,
                           locals: &mut LocalRels| {
        for (p, gout) in preps.iter().zip(outs) {
            gpu_rows = gpu_rows.saturating_add(gout.rows);
            gpu_launches = gpu_launches.saturating_add(gout.launches);
            gpu_seconds += gout.seconds;
            if let Some(dst) = locals.get_mut(p.prog.head)
                && gout.rows > 0
            {
                let k = dst.k;
                let mut row = vec![0i64; k];
                for id in 0..gout.rows {
                    for (c, slot) in row.iter_mut().enumerate() {
                        *slot = gout.part.rel().get(id, c);
                    }
                    if dst.n >= dst.row_cap {
                        dst.capped = true;
                        break;
                    }
                    dst.push_unique(&row);
                }
            }
        }
    };

    // 1) Batched seed wave.
    let mut seed_preps = Vec::with_capacity(seeds.len());
    for &pi in seeds {
        let Some(p) = crate::ukl_cone::prepare_ukl_cone_cached(
            plan,
            pi,
            &inputs,
            Some(&mut locals),
            &mut input_orders,
            Some(cache),
            |ti| at.tape_handle(ti),
        )? else {
            return Ok(None);
        };
        seed_preps.push(p);
    }
    let mut wave = crate::ukl_cone::UklConeWave::new();
    for p in &seed_preps {
        wave.push(p, p.default_window);
    }
    let seed_outs = wave.run()?;
    append_wave(&seed_preps, seed_outs, &mut locals);

    // 2) Semi-naive delta rounds until fixpoint!
    const MAX_ROUNDS: usize = 10_000;
    let mut rounds = 0usize;
    while locals.advance_all() {
        rounds += 1;
        if rounds > MAX_ROUNDS || !locals.capped_heads().is_empty() {
            break;
        }
        let mut step_preps = Vec::with_capacity(steps.len());
        for &pi in steps {
            let Some(p) = crate::ukl_cone::prepare_ukl_cone_cached(
                plan,
                pi,
                &inputs,
                Some(&mut locals),
                &mut input_orders,
                Some(cache),
                |ti| at.tape_handle(ti),
            )? else {
                // If a HeadFull/HeadDelta spilled across multiple blocks, fall back cleanly on host for remainder.
                return Ok(None);
            };
            if p.default_window.lo < p.default_window.hi {
                step_preps.push(p);
            }
        }
        if step_preps.is_empty() {
            break;
        }
        let mut rwave = crate::ukl_cone::UklConeWave::new();
        for p in &step_preps {
            rwave.push(p, p.default_window);
        }
        let r_outs = rwave.run()?;
        append_wave(&step_preps, r_outs, &mut locals);
    }

    for &pi in seeds.iter().chain(steps.iter()) {
        cache.mark_kernel_compiled(plan.digest, pi);
    }
    for tbl in locals.capped_heads() {
        at.on_width_cap(&tbl, cap, cut)?;
    }
    let mut merged_rows = 0u32;
    for (h, info) in plan.heads.iter().enumerate() {
        if info.role == HeadRole::Exit
            && let Some(held) = locals.take_exit(h)
        {
            merged_rows += held.n as u32;
            at.publish_exit(h, held)?;
        }
    }
    Ok(Some(GpuExecutionReport {
        decision: PlacementDecision { target: PLACEMENT_GPU, split: gpu_rows, est_cpu_cost: 0, est_gpu_cost: 0 },
        gpu_rows,
        cpu_rows: 0,
        merged_rows,
        gpu_launches,
        gpu_seconds,
        wall_ns: t0.elapsed().as_nanos() as u64,
    }))
}

/// Runs a multi-root acyclic stage (`roots.len() > 1`) by batching all GPU-chosen root pipelines into ONE
/// [`GpuConeWave`] command buffer (`Pass`) with `wave_batch_size = roots.len()` while running any CPU-chosen roots
/// concurrently inside `std::thread::scope`, then merging and deduplicating all head outputs into `LocalRels`.
#[allow(clippy::too_many_arguments)]
fn run_multi_root_wave<R: RunAt + ?Sized>(
    plan: &ConePlan,
    roots: &[usize],
    at: &mut R,
    jit: &dyn JitRegistry,
    gpu_fraction_override: Option<f32>,
    model: &PlacementModel,
    honor_work_floor: bool,
    active_cache: &crate::ukl_cone::UklConeCache,
    min_gpu_rows: u64,
    min_gpu_work: u64,
    t0: Instant,
) -> anyhow::Result<Option<GpuExecutionReport>> {
    // Only batch direct non-streamed `Scan(Input)` -> non-lattice `HeadRole::Exit` roots.
    for &pi in roots {
        let p = &plan.pipelines[pi];
        if !matches!(p.ops.first(), Some(OpPlan::Scan { src: ScanSrc::Input(_), .. }))
            || !matches!(p.sink, SinkPlan::Head { .. })
            || plan.heads[p.head].role != HeadRole::Exit
            || plan.heads[p.head].lattice.is_some()
        {
            return Ok(None);
        }
    }

    // Fast-path row floor BEFORE touching Metal (~140ms cold init) or binding non-scan inputs.
    if honor_work_floor {
        let mut any_big = false;
        for &pi in roots {
            if let Some(OpPlan::Scan { src: ScanSrc::Input(inp), .. }) = plan.pipelines[pi].ops.first()
                && let Ok(rel) = at.held(&plan.inputs[*inp])
                && (rel.n as u64) >= min_gpu_rows
            {
                any_big = true;
                break;
            }
        }
        if !any_big {
            return Ok(None);
        }
    }

    let has_gpu = gpu_available();
    if !has_gpu {
        return Ok(None);
    }

    let mut inputs = Vec::with_capacity(plan.inputs.len());
    for s in &plan.inputs {
        inputs.push(at.held(s).map_err(|e| anyhow::anyhow!("cone {}: bind {s:?}: {e}", plan.name))?);
    }
    let input_rows: Vec<u32> = inputs.iter().map(|r| r.n as u32).collect();

    let mut wave_model = *model;
    wave_model.wave_batch_size = roots.len().max(1) as u32;
    let per_root_work_floor = min_gpu_work / (roots.len().max(1) as u64);

    // Count how many roots probe each input index so two pipelines in one wave never race on GPU index reservation.
    let mut probe_use_count = vec![0usize; inputs.len()];
    for &pi in roots {
        for op in &plan.pipelines[pi].ops[1..] {
            if let OpPlan::Probe { src: ProbeSrc::Input(i), .. } | OpPlan::Agg { src: ProbeSrc::Input(i), .. } = op {
                probe_use_count[*i] += 1;
            }
        }
    }

    let mut gpu_items: Vec<(usize, PreparedGpuPipeline, u32, u64)> = Vec::new();
    let mut cpu_roots: Vec<usize> = Vec::new();
    let mut agg_cpu_cost = 0u64;
    let mut agg_gpu_cost = 0u64;

    for &pi in roots {
        let Some(OpPlan::Scan { src: ScanSrc::Input(scan_inp), .. }) = plan.pipelines[pi].ops.first() else {
            cpu_roots.push(pi);
            continue;
        };
        let total_rows = input_rows[*scan_inp];
        let descs = plan.plan_descriptors(pi, &input_rows);
        let work_units: u64 = {
            let mut cr = u64::from(total_rows);
            let mut wu = 0u64;
            for d in &descs {
                wu = wu.saturating_add(cr.saturating_mul(d.cost_weight.max(1)));
                cr = cr.saturating_mul(u64::from(d.sel_ppm)) / 1_000_000;
                if cr == 0 && total_rows > 0 {
                    cr = 1;
                }
            }
            wu
        };
        let dec = choose_placement_with(&descs, total_rows, true, gpu_fraction_override, &wave_model);
        agg_cpu_cost = agg_cpu_cost.saturating_add(dec.est_cpu_cost);
        agg_gpu_cost = agg_gpu_cost.saturating_add(dec.est_gpu_cost);
        let allow_gpu = dec.target != PLACEMENT_CPU && (!honor_work_floor || work_units >= per_root_work_floor);
        if allow_gpu {
            let exclusive_probes = plan.pipelines[pi].ops[1..].iter().all(|op| match op {
                OpPlan::Probe { src: ProbeSrc::Input(i), .. } | OpPlan::Agg { src: ProbeSrc::Input(i), .. } => {
                    probe_use_count[*i] <= 1
                }
                _ => true,
            });
            if let Some(prep) = prepare_gpu_pipeline_with(plan, pi, &inputs, exclusive_probes)? {
                gpu_items.push((pi, prep, total_rows, work_units));
                continue;
            }
        }
        cpu_roots.push(pi);
    }

    if gpu_items.is_empty() {
        return Ok(None);
    }

    // Run ALL GPU-assigned roots in ONE batched `GpuConeWave` (`Pass`) while running any CPU roots concurrently!
    let (wave_outs, cpu_locals_opt) = std::thread::scope(|scope| -> anyhow::Result<(Vec<Option<GpuPipelineOut>>, Option<LocalRels>)> {
        let gpu_items_ref = &gpu_items;
        let inputs_ref = &inputs;
        let gpu_task = scope.spawn(move || {
            let mut wave = GpuConeWave::new();
            for (pi, prep, total_rows, _) in gpu_items_ref {
                wave.push(plan, *pi, inputs_ref, prep, ScanWindow { lo: 0, hi: *total_rows });
            }
            wave.run()
        });
        let cpu_res = if cpu_roots.is_empty() {
            None
        } else {
            Some(runner::run_cone_roots(plan, &cpu_roots, at, jit)?)
        };
        let gpu_res = gpu_task.join().map_err(|_| anyhow::anyhow!("GPU wave worker thread panicked"))??;
        Ok((gpu_res, cpu_res))
    })?;

    let (cap, cut) = at.width_limits();
    let mut merged = LocalRels::for_heads(&plan.heads, &plan.first_orders, &plan.producer_writes);
    merged.set_row_cap_all(cap);

    let mut fallback_roots: Vec<usize> = Vec::new();
    let mut gpu_rows = 0u32;
    let mut gpu_launches = 0u32;
    let mut gpu_seconds = 0.0f64;
    let mut gpu_work_done = 0u64;

    for ((pi, mut prep, _rows, work_units), out_opt) in gpu_items.into_iter().zip(wave_outs) {
        let Some(gout) = out_opt else {
            fallback_roots.push(pi);
            continue;
        };
        commit_gpu_indexes(&mut prep);
        gpu_rows = gpu_rows.saturating_add(gout.rows);
        gpu_launches = gpu_launches.saturating_add(gout.launches);
        gpu_seconds += gout.seconds;
        gpu_work_done = gpu_work_done.saturating_add(work_units);
        if let Some(dst) = merged.get_mut(prep.head)
            && gout.rows > 0
        {
            if dst.n == 0 && gout.rows <= dst.row_cap {
                dst.append_fresh_part(gout.part, gout.rows);
            } else {
                let k = dst.k;
                let mut row = vec![0i64; k];
                for id in 0..gout.rows {
                    for (c, slot) in row.iter_mut().enumerate() {
                        *slot = gout.part.rel().get(id, c);
                    }
                    if dst.n >= dst.row_cap {
                        dst.capped = true;
                        break;
                    }
                    dst.push_unique(&row);
                }
            }
        }
    }

    if gpu_work_done > 0 && gpu_seconds > 0.0 {
        active_cache
            .placement_tracker()
            .record_gpu(gpu_work_done, (gpu_seconds * 1e9) as u64);
    }

    let mut cpu_rows = 0u32;
    if let Some(cpu_locals) = cpu_locals_opt {
        for h in 0..plan.heads.len() {
            if let Some(src) = cpu_locals.get(h)
                && let Some(dst) = merged.get_mut(h)
            {
                cpu_rows = cpu_rows.saturating_add(src.len());
                dst.merge_from(src);
            }
        }
    }
    if !fallback_roots.is_empty() {
        let fb_locals = runner::run_cone_roots(plan, &fallback_roots, at, jit)?;
        for h in 0..plan.heads.len() {
            if let Some(src) = fb_locals.get(h)
                && let Some(dst) = merged.get_mut(h)
            {
                cpu_rows = cpu_rows.saturating_add(src.len());
                dst.merge_from(src);
            }
        }
    }

    for tbl in merged.capped_heads() {
        at.on_width_cap(&tbl, cap, cut)?;
    }

    if check_gpu() {
        verify_gpu_against_cpu("multi_wave", plan, at, jit, &merged);
    }
    let mut merged_rows = 0u32;
    for (h, info) in plan.heads.iter().enumerate() {
        if info.role == HeadRole::Exit
            && let Some(held) = merged.take_exit(h)
        {
            merged_rows += held.n as u32;
            at.publish_exit(h, held)?;
        }
    }
    let wall_ns = t0.elapsed().as_nanos() as u64;
    at.count().exec(&plan.name, plan.pipelines.len() as u64, 1, u64::from(merged_rows), wall_ns);
    let target = if cpu_roots.is_empty() && fallback_roots.is_empty() {
        PLACEMENT_GPU
    } else {
        PLACEMENT_HYBRID
    };
    Ok(Some(GpuExecutionReport {
        decision: PlacementDecision {
            target,
            split: gpu_rows,
            est_cpu_cost: agg_cpu_cost,
            est_gpu_cost: agg_gpu_cost,
        },
        gpu_rows,
        cpu_rows,
        merged_rows,
        gpu_launches,
        gpu_seconds,
        wall_ns,
    }))
}

fn run_cone_hybrid_inner<R: RunAt + ?Sized>(
    plan: &ConePlan,
    at: &mut R,
    jit: &dyn JitRegistry,
    gpu_fraction_override: Option<f32>,
    model: &PlacementModel,
    force_general_ukl: bool,
    honor_work_floor: bool,
    cache: Option<&crate::ukl_cone::UklConeCache>,
) -> anyhow::Result<GpuExecutionReport> {
    const MIN_GPU_ROWS: u64 = 4_096;
    const MIN_GPU_WORK: u64 = 25_000;
    const REC_COLD_UKL_ROWS: u64 = 16_384;
    const COLD_UKL_ROWS: u64 = 32_768;
    const COLD_UKL_WORK: u64 = 150_000;

    let t0 = Instant::now();
    let shared_cache;
    let active_cache = match cache {
        Some(c) => c,
        None => {
            shared_cache = crate::ukl_cone::UklConeCache::shared();
            &*shared_cache
        }
    };
    let want_gpu = gpu_fraction_override.is_none_or(|f| f > 0.0);
    let (wave_min, wave_cold, rec_cold) = if honor_work_floor && !force_general_ukl {
        (MIN_GPU_ROWS, COLD_UKL_ROWS, REC_COLD_UKL_ROWS)
    } else {
        (0, 0, 0)
    };
    let log_gpu_trace = |kind: &str, rep: &GpuExecutionReport| {
        if rep.gpu_launches > 0
            && std::env::var_os("RERAIL_CONE_GPU_TRACE").is_some_and(|v| !v.is_empty() && v != "0")
        {
            eprintln!(
                "[cone-gpu] kind={kind} cone={} target={} gpu_rows={} cpu_rows={} merged={} launches={} gpu_ms={:.2} wall_ms={:.2}",
                plan.name,
                rep.decision.target,
                rep.gpu_rows,
                rep.cpu_rows,
                rep.merged_rows,
                rep.gpu_launches,
                rep.gpu_seconds * 1e3,
                rep.wall_ns as f64 / 1e6,
            );
        }
    };
    // Recursive cones: stay GPU-resident across delta rounds via `join_classes::device` or general `ukl_cone`!
    // Check scan-row floor BEFORE calling `gpu_available()` so small strata never pay ~140ms Metal cold init!
    if let [ConeStage::Recursive { seeds, steps, .. }] = plan.stages.as_slice()
        && want_gpu
    {
        let mut rec_scan_ok = wave_min == 0;
        if !rec_scan_ok {
            let mut seed_scan: u64 = 0;
            for &pi in seeds {
                if let Some(OpPlan::Scan { src: ScanSrc::Input(inp), .. }) = plan.pipelines[pi].ops.first()
                    && let Ok(rel) = at.held(&plan.inputs[*inp])
                {
                    seed_scan = seed_scan.saturating_add(rel.n as u64);
                }
            }
            rec_scan_ok = seed_scan >= wave_min;
        }
        if rec_scan_ok {
            if !force_general_ukl
                && let Some(rep) = run_cone_recursive_gpu(plan, at)?
            {
                if trace_gpu() {
                    eprintln!("[cone_gpu] rec_built name={} rows={} launches={}", plan.name, rep.merged_rows, rep.gpu_launches);
                }
                return Ok(rep);
            }
            let all_compiled = seeds
                .iter()
                .chain(steps.iter())
                .all(|&pi| active_cache.is_kernel_compiled(plan.digest, pi));
            let needed = if all_compiled { wave_min } else { rec_cold.max(wave_min) };
            let mut seed_scan: u64 = 0;
            if needed > 0 {
                for &pi in seeds {
                    if let Some(OpPlan::Scan { src: ScanSrc::Input(inp), .. }) = plan.pipelines[pi].ops.first()
                        && let Ok(rel) = at.held(&plan.inputs[*inp])
                    {
                        seed_scan = seed_scan.saturating_add(rel.n as u64);
                    }
                }
            }
            if seed_scan >= needed {
                let has_dev = if force_general_ukl {
                    rerail_gpu::shared::get().is_some()
                } else {
                    gpu_available()
                };
                if has_dev
                    && let Some(rep) = run_cone_recursive_ukl_gated(plan, at, active_cache, wave_min, rec_cold)?
                {
                    if trace_gpu() {
                        eprintln!("[cone_gpu] rec_ukl name={} rows={} launches={}", plan.name, rep.merged_rows, rep.gpu_launches);
                    }
                    return Ok(rep);
                }
            }
        }
    }
    // Multi-root single-stage acyclic cones: batch all roots into ONE GPU wave (`UklConeWave`)!
    // Check scan-row floor BEFORE calling `gpu_available()` so small strata never pay ~140ms Metal cold init!
    if let [ConeStage::Acyclic { roots }] = plan.stages.as_slice()
        && roots.len() > 1
        && want_gpu
    {
        let mut wave_ok = wave_min == 0;
        if !wave_ok {
            let all_compiled = roots.iter().all(|&pi| active_cache.is_kernel_compiled(plan.digest, pi));
            let needed = if all_compiled { wave_min } else { wave_cold.max(wave_min) };
            let mut total_scan: u64 = 0;
            for &pi in roots {
                if let Some(OpPlan::Scan { src: ScanSrc::Input(inp), .. }) = plan.pipelines[pi].ops.first()
                    && let Ok(rel) = at.held(&plan.inputs[*inp])
                {
                    total_scan = total_scan.saturating_add(rel.n as u64);
                }
            }
            wave_ok = total_scan >= needed;
        }
        if wave_ok {
            let has_dev = if force_general_ukl {
                rerail_gpu::shared::get().is_some()
            } else {
                gpu_available()
            };
            if has_dev
                && let Some(rep) = run_cone_wave_ukl_gated(plan, roots, at, active_cache, wave_min, wave_cold)?
            {
                if trace_gpu() {
                    eprintln!("[cone_gpu] wave_ukl name={} roots={} rows={} launches={}", plan.name, roots.len(), rep.merged_rows, rep.gpu_launches);
                }
                return Ok(rep);
            }
        }
    }
    // Multi-root acyclic non-lattice cones: batch all GPU-eligible roots into ONE `GpuConeWave` (`Pass`) with
    // wave-amortized `PlacementModel`, running any CPU-assigned roots concurrently via `std::thread::scope`.
    if plan.stages.len() == 1
        && plan.gates.is_empty()
        && plan.requests.is_empty()
        && want_gpu
        && !force_general_ukl
        && let ConeStage::Acyclic { roots } = &plan.stages[0]
        && roots.len() > 1
        && let Some(rep) = run_multi_root_wave(
            plan,
            roots,
            at,
            jit,
            gpu_fraction_override,
            model,
            honor_work_floor,
            active_cache,
            MIN_GPU_ROWS,
            MIN_GPU_WORK,
            t0,
        )?
    {
        if trace_gpu() {
            eprintln!("[cone_gpu] multi_wave name={} roots={} gpu={} cpu={} merged={}", plan.name, roots.len(), rep.gpu_rows, rep.cpu_rows, rep.merged_rows);
        }
        return Ok(rep);
    }

    // Single-stage single-root acyclic non-lattice cones (including multi-stage `SinkPlan::Stream` chains fused into
    // one root!) partition cleanly across GPU+CPU `ScanWindow`s.
    let eligible_shape = plan.stages.len() == 1
        && plan.gates.is_empty()
        && plan.requests.is_empty()
        && matches!(&plan.stages[0], ConeStage::Acyclic { roots } if roots.len() == 1);
    if !eligible_shape {
        runner::run_cone(plan, at, jit)?;
        return Ok(GpuExecutionReport { wall_ns: t0.elapsed().as_nanos() as u64, ..Default::default() });
    }
    let ConeStage::Acyclic { roots } = &plan.stages[0] else { unreachable!() };
    let root_pi = roots[0];
    let Some(OpPlan::Scan { src: ScanSrc::Input(scan_inp), .. }) = plan.pipelines[root_pi].ops.first() else {
        runner::run_cone(plan, at, jit)?;
        return Ok(GpuExecutionReport { wall_ns: t0.elapsed().as_nanos() as u64, ..Default::default() });
    };
    let exit_head = plan
        .flatten_streamed_pipeline(root_pi)
        .map_or(plan.pipelines[root_pi].head, |f| f.head);
    if plan.heads[exit_head].lattice.is_some() {
        runner::run_cone(plan, at, jit)?;
        return Ok(GpuExecutionReport { wall_ns: t0.elapsed().as_nanos() as u64, ..Default::default() });
    }

    // Fast-path: check root scan cardinality BEFORE binding all inputs or initializing Metal (~140ms cold init)!
    if honor_work_floor && !force_general_ukl {
        let scan_rel = at
            .held(&plan.inputs[*scan_inp])
            .map_err(|e| anyhow::anyhow!("cone {}: bind {:?}: {e}", plan.name, plan.inputs[*scan_inp]))?;
        if (scan_rel.n as u64) < MIN_GPU_ROWS {
            runner::run_cone(plan, at, jit)?;
            return Ok(GpuExecutionReport {
                decision: PlacementDecision { target: PLACEMENT_CPU, split: 0, est_cpu_cost: 0, est_gpu_cost: 0 },
                wall_ns: t0.elapsed().as_nanos() as u64,
                ..Default::default()
            });
        }
    }

    let mut inputs = Vec::with_capacity(plan.inputs.len());
    for s in &plan.inputs {
        inputs.push(at.held(s).map_err(|e| anyhow::anyhow!("cone {}: bind {s:?}: {e}", plan.name))?);
    }
    let input_rows: Vec<u32> = inputs.iter().map(|r| r.n as u32).collect();
    let total_rows = input_rows[*scan_inp];
    let descs = plan.plan_descriptors(root_pi, &input_rows);
    let total_work_units: u64 = {
        let mut cr = u64::from(total_rows);
        let mut wu = 0u64;
        for d in &descs {
            wu = wu.saturating_add(cr.saturating_mul(d.cost_weight.max(1)));
            cr = cr.saturating_mul(u64::from(d.sel_ppm)) / 1_000_000;
            if cr == 0 && total_rows > 0 {
                cr = 1;
            }
        }
        wu
    };
    if honor_work_floor && !force_general_ukl && total_work_units < MIN_GPU_WORK {
        let tc0 = Instant::now();
        runner::run_cone(plan, at, jit)?;
        let cpu_ns = tc0.elapsed().as_nanos() as u64;
        active_cache.placement_tracker().record_cpu(total_work_units, cpu_ns);
        return Ok(GpuExecutionReport {
            decision: PlacementDecision { target: PLACEMENT_CPU, split: 0, est_cpu_cost: 0, est_gpu_cost: 0 },
            wall_ns: t0.elapsed().as_nanos() as u64,
            ..Default::default()
        });
    }
    let has_gpu = if force_general_ukl {
        rerail_gpu::shared::get().is_some()
    } else {
        gpu_available()
    };
    let decision = match gpu_fraction_override {
        Some(f) if *model == PlacementModel::default() => choose_placement(&descs, total_rows, has_gpu, f),
        other => choose_placement_with(&descs, total_rows, has_gpu, other, model),
    };

    if decision.target == PLACEMENT_CPU {
        let tc0 = Instant::now();
        runner::run_cone(plan, at, jit)?;
        let cpu_ns = tc0.elapsed().as_nanos() as u64;
        active_cache.placement_tracker().record_cpu(total_work_units, cpu_ns);
        return Ok(GpuExecutionReport {
            decision: PlacementDecision { target: PLACEMENT_CPU, split: 0, ..decision },
            wall_ns: t0.elapsed().as_nanos() as u64,
            ..Default::default()
        });
    }

    // Prepare frozen shared blocks & build/reuse in-block hash indexes (on GPU in 100% GPU mode via
    // `class_index`, or host-built in Hybrid mode) or cached shared-block `LocalOrderBlock`s ONCE before spawning
    // concurrent CPU+GPU reads!
    let gpu_only = decision.target == PLACEMENT_GPU;
    let mut input_orders: Vec<Vec<rerail_exec::local::LocalOrder>> = vec![Vec::new(); inputs.len()];
    let mut used_general_ukl = false;
    let backend_plan = if !force_general_ukl {
        if let Some(p) = prepare_gpu_pipeline_with(plan, root_pi, &inputs, gpu_only)? {
            Some(GpuBackendPlan::Built(p))
        } else if honor_work_floor
            && !active_cache.is_kernel_compiled(plan.digest, root_pi)
            && total_work_units < COLD_UKL_WORK
        {
            // Avoid ~15ms cold `MTLCompilerService` shader compilation when CPU AOT / JIT finishes in < 1ms.
            None
        } else {
            used_general_ukl = true;
            crate::ukl_cone::prepare_ukl_cone_cached(
                plan,
                root_pi,
                &inputs,
                None,
                &mut input_orders,
                Some(active_cache),
                |ti| at.tape_handle(ti),
            )?
            .map(GpuBackendPlan::GeneralUkl)
        }
    } else {
        used_general_ukl = true;
        crate::ukl_cone::prepare_ukl_cone_cached(
            plan,
            root_pi,
            &inputs,
            None,
            &mut input_orders,
            Some(active_cache),
            |ti| at.tape_handle(ti),
        )?
        .map(GpuBackendPlan::GeneralUkl)
    };
    let Some(mut backend) = backend_plan else {
        runner::run_cone(plan, at, jit)?;
        return Ok(GpuExecutionReport {
            decision: PlacementDecision { target: PLACEMENT_CPU, split: 0, ..decision },
            wall_ns: t0.elapsed().as_nanos() as u64,
            ..Default::default()
        });
    };

    let (cap, cut) = at.width_limits();
    let mut merged = LocalRels::for_heads(&plan.heads, &plan.first_orders, &plan.producer_writes);
    merged.set_row_cap_all(cap);

    // Device-resident syntax views (`BoundInput::View`) cannot be sub-windowed (`build_gpu_rule` requires the full
    // `[0..rows)` range), so resolve a `PLACEMENT_HYBRID` decision on a view root cleanly into full GPU (when cheaper)
    // or full CPU without launching a doomed sub-window split.
    let view_root = matches!(
        &backend,
        GpuBackendPlan::Built(p) if matches!(p.bound.first(), Some((_, BoundInput::View { .. })))
    );
    let effective_target = if decision.target == PLACEMENT_HYBRID && view_root {
        if decision.est_gpu_cost < decision.est_cpu_cost {
            PLACEMENT_GPU
        } else {
            runner::run_cone(plan, at, jit)?;
            return Ok(GpuExecutionReport {
                decision: PlacementDecision { target: PLACEMENT_CPU, split: 0, ..decision },
                wall_ns: t0.elapsed().as_nanos() as u64,
                ..Default::default()
            });
        }
    } else {
        decision.target
    };

    let (gpu_out, cpu_locals_opt) = if effective_target == PLACEMENT_GPU {
        let g = backend.run(plan, root_pi, &inputs, ScanWindow { lo: 0, hi: total_rows })?;
        if g.is_some() {
            if let GpuBackendPlan::Built(ref mut prep) = backend {
                commit_gpu_indexes(prep);
            }
        }
        (g, None)
    } else {
        debug_assert_eq!(effective_target, PLACEMENT_HYBRID);
        let split = decision.split;
        let gpu_win = ScanWindow { lo: 0, hi: split };
        let cpu_win = ScanWindow { lo: split, hi: total_rows };
        // Simultaneous CPU + GPU execution over the EXACT same frozen input `Facts` blocks, `LocalOrderBlock`s & tapes!
        std::thread::scope(|scope| -> anyhow::Result<(Option<GpuPipelineOut>, Option<LocalRels>)> {
            let gpu_task = scope.spawn(|| backend.run(plan, root_pi, &inputs, gpu_win));
            let cpu_res = runner::run_cone_windowed(plan, at, jit, cpu_win);
            let gpu_res = gpu_task.join().map_err(|_| anyhow::anyhow!("GPU worker thread panicked"))?;
            Ok((gpu_res?, Some(cpu_res?)))
        })?
    };

    let Some(gout) = gpu_out else {
        runner::run_cone(plan, at, jit)?;
        return Ok(GpuExecutionReport {
            decision: PlacementDecision { target: PLACEMENT_CPU, split: 0, ..decision },
            wall_ns: t0.elapsed().as_nanos() as u64,
            ..Default::default()
        });
    };
    if used_general_ukl {
        active_cache.mark_kernel_compiled(plan.digest, root_pi);
    }

    let gpu_rows = gout.rows;
    let mut cpu_rows = 0u32;
    if total_rows > 0 && gout.seconds > 0.0 {
        let gpu_share_units = if decision.target == PLACEMENT_HYBRID {
            total_work_units.saturating_mul(u64::from(decision.split)) / u64::from(total_rows)
        } else {
            total_work_units
        };
        active_cache
            .placement_tracker()
            .record_gpu(gpu_share_units, (gout.seconds * 1e9) as u64);
    }

    if let Some(dst) = merged.get_mut(backend.head()) {
        if gout.rows > 0 {
            if backend.is_deduped() && gout.rows <= dst.row_cap {
                // Zero-copy adoption of already-deduplicated GPU-written `FactsPart` directly into `LocalRel`!
                dst.append_fresh_part(gout.part, gout.rows);
            } else {
                // Deduplicate GPU-emitted rows into `dst` while enforcing `dst.row_cap`.
                let k = dst.k;
                let mut row = vec![0i64; k];
                for id in 0..gout.rows {
                    for (c, slot) in row.iter_mut().enumerate() {
                        *slot = gout.part.rel().get(id, c);
                    }
                    if dst.n >= dst.row_cap {
                        dst.capped = true;
                        break;
                    }
                    dst.push_unique(&row);
                }
            }
        }
        if let Some(ref cpu_locals) = cpu_locals_opt {
            if let Some(src) = cpu_locals.get(backend.head()) {
                cpu_rows = src.len();
                dst.merge_from(src);
            }
        }
    }

    for tbl in merged.capped_heads() {
        at.on_width_cap(&tbl, cap, cut)?;
    }

    if check_gpu() {
        verify_gpu_against_cpu(if used_general_ukl { "single_ukl" } else { "single_built" }, plan, at, jit, &merged);
    }
    let mut merged_rows = 0u32;
    for (h, info) in plan.heads.iter().enumerate() {
        if info.role == HeadRole::Exit {
            if let Some(held) = merged.take_exit(h) {
                merged_rows += held.n as u32;
                at.publish_exit(h, held)?;
            }
        }
    }
    let wall_ns = t0.elapsed().as_nanos() as u64;
    if trace_gpu() {
        eprintln!(
            "[cone_gpu] single_{} name={} target={} split={}/{} gpu={} cpu={} merged={}",
            if used_general_ukl { "ukl" } else { "built" },
            plan.name,
            effective_target,
            decision.split,
            total_rows,
            gpu_rows,
            cpu_rows,
            merged_rows
        );
    }
    at.count().exec(&plan.name, plan.pipelines.len() as u64, 1, u64::from(merged_rows), wall_ns);
    let rep = GpuExecutionReport {
        decision,
        gpu_rows,
        cpu_rows,
        merged_rows,
        gpu_launches: gout.launches,
        gpu_seconds: gout.seconds,
        wall_ns,
    };
    log_gpu_trace(if used_general_ukl { "single-ukl" } else { "single-built" }, &rep);
    Ok(rep)
}
