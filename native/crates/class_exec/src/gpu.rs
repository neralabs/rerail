//! Direct `ConePlan` → GPU UKL execution (`rerail_join_classes::device`) and simultaneous Hybrid CPU+GPU
//! execution over shared `rerail_blocks` `Facts` blocks (zero copy, zero `rerail-setfix` dependency).
//!
//! - **Shared blocks:** GPU UKL kernels read the exact same frozen `InBlock` (`Facts` block + `Relation` + hash index)
//!   as CPU AOT `BUILT` and Cranelift SIMD JIT, and write output rows directly into a `FactsPart` adopted zero-copy
//!   by `LocalRel::append_fresh_part`.
//! - **Simultaneous Hybrid CPU+GPU (`run_cone_hybrid`):** partitions a root `Scan` `[0..N)` into disjoint `ScanWindow`s
//!   `[0..split)` (GPU UKL) and `[split..N)` (CPU SIMD Cranelift JIT / AOT), running BOTH concurrently inside
//!   `std::thread::scope` over the exact same read-only input blocks and merging outputs zero-copy.
//! - **GPU-capable placement (`PlanOpDesc` / `choose_placement`):** computes CPU vs GPU vs Hybrid split decisions
//!   from flat C-ABI `PlanOpDesc` arrays in `rerail_blocks::vector::Vector`.

use std::sync::Arc;
use std::time::Instant;

use rerail_exec::local::LocalRels;
use rerail_exec::pipeline::{
    AggKind, ConePlan, ConeStage, JitRegistry, KeyPlan, OpPlan, PLACEMENT_CPU, PLACEMENT_GPU, PLACEMENT_HYBRID,
    PlacementDecision, ProbeSrc, ScanSrc, ScanWindow, SinkPlan, TermPlan, choose_placement,
};
use rerail_exec::plan_at::held::HeldRel;
use rerail_exec::{HeadRole, RunAt};
use rerail_join_classes::class::DEVICE_SLOTS;
use rerail_join_classes::classes::KERNELS;
use rerail_join_classes::device::{ClassPart, offset, reads_block};
use rerail_join_classes::parts::Val;
use rerail_jp_rowprog::{Bind, Read, RowProg, Src};
use rerail_logic_core::code_rule_dsl::facts::rows::{InBlock, Part as FactsPart};

use crate::runner;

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

/// Builds the GPU UKL chain names (`KERNELS`) for pipeline `pi`, or `None` if not GPU-lowerable.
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
        OpPlan::Scan { src: ScanSrc::Input(_), range: None, .. } => names.push("Scan"),
        _ => return None,
    }
    for op in &p.ops[1..] {
        match op {
            OpPlan::Probe { src: ProbeSrc::Input(_), keys, range: None, neg, semi, .. } if !keys.is_empty() => {
                names.push(if *neg {
                    "Anti"
                } else if *semi {
                    "Semi"
                } else {
                    "Probe"
                });
            }
            OpPlan::Agg {
                src: ProbeSrc::Input(_),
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
    if !KERNELS.iter().any(|c| *c == names.as_slice()) {
        return None;
    }
    Some(names)
}

/// Returns `true` if pipeline `pi` of `plan` has either a pre-generated GPU UKL kernel in `KERNELS` or lowers
/// cleanly through the general `ConePlan` → UKL (`ukl_vec` SSA / Metal / CUDA / OpenCL / WGSL) compiler.
pub fn is_gpu_pipeline_eligible(plan: &ConePlan, pi: usize) -> bool {
    gpu_chain_names(plan, pi).is_some() || crate::ukl_cone::lower_cone_to_ukl(plan, pi).is_some()
}

/// Pre-resolved shared input blocks and in-block hash indexes for a GPU UKL pipeline launch.
/// Holding this before spawning simultaneous CPU+GPU threads ensures every input `Block` is completely frozen and
/// read-only during concurrent CPU and GPU access (zero data races, zero copies).
pub struct PreparedGpuPipeline {
    chain: Vec<&'static str>,
    head: usize,
    head_k: usize,
    /// Per `reads_block` op in `chain` order: `(op_idx, in_block, optional_hash_index)`.
    bound: Vec<(usize, InBlock, Option<usize>)>,
    /// Short-circuit to 0 rows when an inner `Scan`, `Probe`, or `Semi` input is empty.
    empty_short_circuit: bool,
}

// SAFETY: `PreparedGpuPipeline` holds only immutable `InBlock` handles (`Arc<Facts>` + frozen offsets) whose hash
// indexes were already built and finalized before sharing across threads.
unsafe impl Send for PreparedGpuPipeline {}
unsafe impl Sync for PreparedGpuPipeline {}

/// Resolves all shared `InBlock`s and builds/reuses in-block hash indexes (`own_index`) for pipeline `pi`.
/// Returns `Ok(None)` if any input is a `HeldView`, multi-block without link, has dead rows, or lacks index room.
pub fn prepare_gpu_pipeline(
    plan: &ConePlan,
    pi: usize,
    inputs: &[Arc<HeldRel>],
) -> anyhow::Result<Option<PreparedGpuPipeline>> {
    let Some(chain) = gpu_chain_names(plan, pi) else {
        return Ok(None);
    };
    let p = &plan.pipelines[pi];
    let SinkPlan::Head { head, out, .. } = &p.sink else {
        return Ok(None);
    };
    let mut bound: Vec<(usize, InBlock, Option<usize>)> = Vec::new();
    let mut empty_short_circuit = false;

    for (op_idx, (op, &part_name)) in p.ops.iter().zip(&chain).enumerate() {
        if !reads_block(part_name) {
            continue;
        }
        match op {
            OpPlan::Scan { src: ScanSrc::Input(inp_idx), .. } => {
                let rel = &inputs[*inp_idx];
                if rel.view.is_some() || rel.k == 0 || rel.ndead > 0 {
                    return Ok(None);
                }
                if rel.n == 0 {
                    empty_short_circuit = true;
                    break;
                }
                let Some(ib) = rel.rows.in_one_block_unlinked().filter(|b| b.rows as usize == rel.n) else {
                    return Ok(None);
                };
                bound.push((op_idx, ib, None));
            }
            OpPlan::Probe { src: ProbeSrc::Input(inp_idx), keys, neg, .. } => {
                let rel = &inputs[*inp_idx];
                if rel.view.is_some() || rel.k == 0 || rel.ndead > 0 {
                    return Ok(None);
                }
                if rel.n == 0 {
                    if !*neg {
                        empty_short_circuit = true;
                        break;
                    } else {
                        return Ok(None);
                    }
                }
                let Some(ib) = rel.rows.in_one_block_unlinked().filter(|b| b.rows as usize == rel.n) else {
                    return Ok(None);
                };
                let c16: Vec<u16> = keys.iter().map(|&(c, _)| c as u16).collect();
                let Some(idx) = ib.own_index(&c16) else {
                    return Ok(None);
                };
                bound.push((op_idx, ib, Some(idx)));
            }
            OpPlan::Agg { src: ProbeSrc::Input(inp_idx), keys, .. } => {
                let rel = &inputs[*inp_idx];
                if rel.view.is_some() || rel.k == 0 || rel.ndead > 0 || rel.n == 0 {
                    return Ok(None);
                }
                let Some(ib) = rel.rows.in_one_block_unlinked().filter(|b| b.rows as usize == rel.n) else {
                    return Ok(None);
                };
                let c16: Vec<u16> = keys.iter().map(|&(c, _)| c as u16).collect();
                let Some(idx) = ib.own_index(&c16) else {
                    return Ok(None);
                };
                bound.push((op_idx, ib, Some(idx)));
            }
            _ => return Ok(None),
        }
    }

    Ok(Some(PreparedGpuPipeline {
        chain,
        head: *head,
        head_k: out.len(),
        bound,
        empty_short_circuit,
    }))
}

fn build_scan_part(
    rel_off: u64,
    lo: u32,
    hi: u32,
    binds: &[(usize, usize)],
    consts: &[(usize, i64)],
    tests: &[(usize, usize)],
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
        let ca = col_idx(a);
        let cb = col_idx(b);
        prog.tests.push((ca, cb));
    }
    for &(rc, val) in consts {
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
        let ci = col_idx(rc);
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
) -> (Vec<(Val, usize)>, Vec<usize>, RowProg, Option<usize>) {
    let mut all_cols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
    let kv: Vec<(Val, usize)> = keys.iter().map(|&(c, k)| (to_val(k), c)).collect();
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
        let ca = at(a);
        let cb = at(b);
        prog.tests.push((ca, cb));
    }
    for &(rc, slot) in binds {
        let ci = at(rc);
        prog.binds.push((Bind::Read(Read { src: Src::Col(ci), doc: false }), slot));
    }
    let extra_idx = extra_col.map(&mut at);
    let extra_cols = all_cols[keys.len()..].to_vec();
    (kv, extra_cols, prog, extra_idx)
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

/// Dispatches `prep` on the GPU over shared input blocks restricted to `window` `[lo..hi)`.
/// Returns `Ok(None)` if the device is unavailable or a 64-bit `Sum` aggregate overflowed (`ran.over`).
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
    let p = &plan.pipelines[pi];
    let OpPlan::Scan { src: ScanSrc::Input(scan_inp), .. } = &p.ops[0] else {
        return Ok(None);
    };
    let scan_n = inputs[*scan_inp].n as u32;
    let (scan_lo, scan_hi) = window.clamp(0, scan_n);
    if scan_lo >= scan_hi {
        let part = FactsPart::for_writes_with_room(prep.head_k, 16, 0).map_err(|e| anyhow::anyhow!("{e}"))?;
        return Ok(Some(GpuPipelineOut { part, rows: 0, launches: 0, seconds: 0.0 }));
    }

    let init_cap = (scan_hi - scan_lo).clamp(64, 65_536) as usize;
    let head_part = FactsPart::for_writes_with_room(prep.head_k, init_cap, 0).map_err(|e| anyhow::anyhow!("{e}"))?;
    let head_off = offset(&head_part.facts().block, head_part.rel());

    let mut parts: Vec<ClassPart> = Vec::with_capacity(p.ops.len() + 1);
    let mut blocks: Vec<&rerail_blocks::block::Block> = Vec::with_capacity(prep.bound.len());
    let mut far_holders: Vec<Option<(Arc<rerail_logic_core::code_rule_dsl::facts::rows::Facts>, u32)>> =
        Vec::with_capacity(prep.bound.len());

    let mut bound_cursor = 0usize;
    for (op_idx, op) in p.ops.iter().enumerate() {
        match op {
            OpPlan::Scan { binds, consts, tests, .. } => {
                let (b_op, ref ib, _) = prep.bound[bound_cursor];
                debug_assert_eq!(b_op, op_idx);
                bound_cursor += 1;
                let rel_off = offset(&ib.facts.block, ib.relation());
                parts.push(build_scan_part(rel_off, scan_lo, scan_hi, binds, consts, tests)?);
                blocks.push(&ib.facts.block);
                far_holders.push(ib.far().zip(ib.far_link_at()).map(|(f, a)| (f, a as u32)));
            }
            OpPlan::Probe { keys, binds, tests, neg, semi, .. } => {
                let (b_op, ref ib, idx) = prep.bound[bound_cursor];
                debug_assert_eq!(b_op, op_idx);
                bound_cursor += 1;
                let idx = idx.expect("probe hash index");
                let rel_off = offset(&ib.facts.block, ib.relation());
                let use_binds: &[(usize, usize)] = if *neg || *semi { &[] } else { binds };
                let (kv, extra_cols, prog, _) = build_probe_prog(keys, use_binds, tests, None);
                let cp = ClassPart::probe(rel_off, idx, &kv, &extra_cols, &prog)
                    .map_err(|e| anyhow::anyhow!("gpu ClassPart::probe: {e}"))?;
                parts.push(cp);
                blocks.push(&ib.facts.block);
                far_holders.push(ib.far().zip(ib.far_link_at()).map(|(f, a)| (f, a as u32)));
            }
            OpPlan::Agg { kind, keys, tests, col, out, bind, .. } => {
                let (b_op, ref ib, idx) = prep.bound[bound_cursor];
                debug_assert_eq!(b_op, op_idx);
                bound_cursor += 1;
                let idx = idx.expect("agg hash index");
                let rel_off = offset(&ib.facts.block, ib.relation());
                let kind_u32 = match kind {
                    AggKind::Count => 0u32,
                    AggKind::Sum => 1u32,
                    AggKind::Min => 2u32,
                    AggKind::Max => 3u32,
                    _ => return Ok(None),
                };
                let extra = if kind_u32 == 0 { None } else { *col };
                let (kv, extra_cols, prog, col_idx) = build_probe_prog(keys, &[], tests, extra);
                let cp = ClassPart::agg(rel_off, idx, &kv, &extra_cols, &prog, kind_u32, col_idx, *bind, *out)
                    .map_err(|e| anyhow::anyhow!("gpu ClassPart::agg: {e}"))?;
                parts.push(cp);
                blocks.push(&ib.facts.block);
                far_holders.push(ib.far().zip(ib.far_link_at()).map(|(f, a)| (f, a as u32)));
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

    let fars: Vec<Option<(&rerail_blocks::block::Block, u32)>> =
        far_holders.iter().map(|opt| opt.as_ref().map(|(f, a)| (f.block.as_ref(), *a))).collect();
    let rule = RuleRun {
        chain: &prep.chain,
        parts: &parts,
        blocks,
        fars,
        head: 0,
        guess: (scan_hi - scan_lo) as usize,
        atoms: None,
        automata: None,
        kept: None,
        indexes: &[],
        screens: Vec::new(),
        views: None,
    };
    let head_run = HeadRun {
        block: &head_part.facts().block,
        rel: head_part.rel(),
        held: None,
        rows: 0,
        sort: None,
        lat: None,
    };
    let ran = match run_stratum(&[rule], &[head_run]) {
        Ok(r) => r,
        Err(e) => return Err(anyhow::anyhow!("gpu run_stratum: {e}")),
    };
    if ran.over {
        return Ok(None);
    }
    let written = ran.rows.first().copied().unwrap_or(0);
    // `run_stratum` already advances `head_part.rel().rows.len` to `written` on the device.
    debug_assert_eq!(head_part.len(), written);
    Ok(Some(GpuPipelineOut { part: head_part, rows: written, launches: ran.launches, seconds: ran.seconds }))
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

/// Runs `plan` 100% on the GPU over shared `Facts` blocks (and shared `LocalOrderBlock`s / `TapeView`s) when eligible
/// and a GPU is available, else falls back cleanly to CPU `runner::run_cone`.
pub fn run_cone_gpu<R: RunAt + ?Sized>(
    plan: &ConePlan,
    at: &mut R,
    jit: &dyn JitRegistry,
) -> anyhow::Result<GpuExecutionReport> {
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
/// - Tries pre-compiled `BUILT` UKL (`join_classes::device`) first, then general `ConePlan` → UKL (`ukl_cone`),
///   handling `InSet`, arithmetic `Func`, `Probe`/`Semi`/`Anti`/`Agg` over shared `LocalOrderBlock`s, `TapeAxis`,
///   `AstMatch`, and fused `Streamed` multi-stage cones!
/// - In `Gpu` mode: dispatches 100% on GPU UKL and adopts output rows into `LocalRel`.
/// - In `Hybrid` mode: spawns the GPU UKL dispatch on `[0..split)` and runs the CPU SIMD Cranelift JIT / AOT
///   worker on `[split..total)` **simultaneously** inside `std::thread::scope` over the exact same frozen input
///   blocks, `LocalOrderBlock`s, and tapes, then merges outputs with full deduplication & width caps!
pub fn run_cone_hybrid<R: RunAt + ?Sized>(
    plan: &ConePlan,
    at: &mut R,
    jit: &dyn JitRegistry,
    gpu_fraction: f32,
) -> anyhow::Result<GpuExecutionReport> {
    run_cone_hybrid_inner(plan, at, jit, gpu_fraction, false)
}

/// Like [`run_cone_hybrid`], but forces the general `ConePlan` → UKL (`ukl_cone`) path even when a `BUILT` chain
/// exists (used to test and benchmark general UKL + shared `LocalOrderBlock` execution directly).
pub fn run_cone_ukl_hybrid<R: RunAt + ?Sized>(
    plan: &ConePlan,
    at: &mut R,
    jit: &dyn JitRegistry,
    gpu_fraction: f32,
) -> anyhow::Result<GpuExecutionReport> {
    run_cone_hybrid_inner(plan, at, jit, gpu_fraction, true)
}

fn run_cone_hybrid_inner<R: RunAt + ?Sized>(
    plan: &ConePlan,
    at: &mut R,
    jit: &dyn JitRegistry,
    gpu_fraction: f32,
    force_general_ukl: bool,
) -> anyhow::Result<GpuExecutionReport> {
    let t0 = Instant::now();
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

    let mut inputs = Vec::with_capacity(plan.inputs.len());
    for s in &plan.inputs {
        inputs.push(at.held(s).map_err(|e| anyhow::anyhow!("cone {}: bind {s:?}: {e}", plan.name))?);
    }
    let input_rows: Vec<u32> = inputs.iter().map(|r| r.n as u32).collect();
    let total_rows = input_rows[*scan_inp];
    let descs = plan.plan_descriptors(root_pi, &input_rows);
    let has_gpu = if force_general_ukl {
        rerail_gpu::shared::get().is_some()
    } else {
        gpu_available()
    };
    let decision = choose_placement(&descs, total_rows, has_gpu, gpu_fraction);

    if decision.target == PLACEMENT_CPU {
        runner::run_cone(plan, at, jit)?;
        return Ok(GpuExecutionReport { decision, wall_ns: t0.elapsed().as_nanos() as u64, ..Default::default() });
    }

    // Prepare frozen shared blocks & build any missing in-block hash indexes or shared-block `LocalOrderBlock`s ONCE
    // before spawning concurrent CPU+GPU reads!
    let mut input_orders: Vec<Vec<rerail_exec::local::LocalOrder>> = vec![Vec::new(); inputs.len()];
    let backend_plan = if !force_general_ukl {
        if let Some(p) = prepare_gpu_pipeline(plan, root_pi, &inputs)? {
            Some(GpuBackendPlan::Built(p))
        } else {
            crate::ukl_cone::prepare_ukl_cone(plan, root_pi, &inputs, None, &mut input_orders, |ti| {
                at.tape_handle(ti)
            })?
            .map(GpuBackendPlan::GeneralUkl)
        }
    } else {
        crate::ukl_cone::prepare_ukl_cone(plan, root_pi, &inputs, None, &mut input_orders, |ti| {
            at.tape_handle(ti)
        })?
        .map(GpuBackendPlan::GeneralUkl)
    };
    let Some(backend) = backend_plan else {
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

    let (gpu_out, cpu_locals_opt) = if decision.target == PLACEMENT_GPU {
        let g = backend.run(plan, root_pi, &inputs, ScanWindow { lo: 0, hi: total_rows })?;
        (g, None)
    } else {
        debug_assert_eq!(decision.target, PLACEMENT_HYBRID);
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
        // Rare GPU fallback (e.g. 64-bit Sum overflow): run cleanly on CPU.
        runner::run_cone(plan, at, jit)?;
        return Ok(GpuExecutionReport {
            decision: PlacementDecision { target: PLACEMENT_CPU, split: 0, ..decision },
            wall_ns: t0.elapsed().as_nanos() as u64,
            ..Default::default()
        });
    };

    let gpu_rows = gout.rows;
    let mut cpu_rows = 0u32;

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
    at.count().exec(&plan.name, plan.pipelines.len() as u64, 1, u64::from(merged_rows), wall_ns);
    Ok(GpuExecutionReport {
        decision,
        gpu_rows,
        cpu_rows,
        merged_rows,
        gpu_launches: gout.launches,
        gpu_seconds: gout.seconds,
        wall_ns,
    })
}
