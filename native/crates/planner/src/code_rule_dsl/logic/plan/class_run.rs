//! Thin planner façade for `rerail-class-exec`, multi-stratum `ConeGraph` fusion, and `CraneliftJit` dispatch.
//!
//! Centralizes the scoped switches (`RERAIL_CLASS_EXEC`, `RERAIL_CONE_EXEC`, `RERAIL_CLASS_JIT`), executor
//! construction, and convex cone discovery so `plan.rs` stays minimal and conflict-free across worktrees.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use rerail_exec::cones::{ConeGraph, FusedCone, StratumNode};
use rerail_exec::gpu_plan::{
    ATOM_FLAG_NEG, COL_NO_VAR, GPU_PLAN_MAX_ATOMS, JoinAtomDesc, LIT_FILTER, LIT_NEG, LIT_POS, NO_VAR,
    PlanBatchBlock, PlanBlock, PlanColStat, PlanLitDesc, PlanRelStat, RelPlanStats, plan_batch_dp, plan_block_cpu,
};
use rerail_exec::pipeline::{JitRegistry, NoJit, PlanOpDesc};

use super::base::Step;
use super::body::{Body, RuleKey, Versions};
use super::fields::Fields;
use super::search::Model;
use super::stratum_reads;
use super::super::program_image::{Lit, TermRef};

#[inline]
fn switch_on(name: &str) -> bool {
    matches!(
        rerail_prof::code_rule_dsl::logic::profile::var(name).as_deref(),
        Ok("on" | "1" | "true")
    )
}

#[inline]
fn switch_default_on(name: &str) -> bool {
    !matches!(
        rerail_prof::code_rule_dsl::logic::profile::var(name).as_deref(),
        Ok("off" | "0" | "false")
    )
}

#[inline]
pub(super) fn cone_capture_on() -> bool {
    rerail_prof::code_rule_dsl::logic::profile::var("RERAIL_CONE_CAPTURE").is_ok_and(|d| !d.is_empty())
}

/// Maximum positive body atoms for default `class_exec` / `cone_exec` dispatch.
/// Deep multi-way joins (>= 8 positive atoms, e.g. 10-atom cross-phase `rr_probe_*` joins) have
/// compounding static cardinality uncertainty and benefit from `setfix`'s adaptive mid-join replanner
/// (decision 0206); explicit `RERAIL_CLASS_EXEC=on` / `RERAIL_CONE_EXEC=on` still overrides this.
pub(super) const MAX_STATIC_JOIN_ATOMS: usize = 7;

pub(super) fn has_deep_join(run_vs: &Versions, rules: &[RuleKey]) -> bool {
    rules.iter().any(|&rk| {
        let (_, r) = run_vs.rule_at(rk);
        r.body()
            .filter(|l| matches!(l.view(), super::super::program_image::Lit::Atom(a) if !a.neg()))
            .count()
            > MAX_STATIC_JOIN_ATOMS
    })
}

pub(super) fn class_exec_any_on() -> bool {
    !cone_capture_on() && switch_default_on("RERAIL_CLASS_EXEC")
}

pub(super) fn cone_exec_on() -> bool {
    !cone_capture_on() && switch_default_on("RERAIL_CONE_EXEC")
}

pub(super) fn class_jit_on() -> bool {
    switch_default_on("RERAIL_CLASS_JIT")
}

#[inline]
fn gpu_disabled() -> bool {
    matches!(
        rerail_prof::code_rule_dsl::logic::profile::var("RERAIL_GPU").as_deref(),
        Ok("none" | "off" | "0" | "cpu")
    )
}

pub(super) fn gpu_plan_on() -> bool {
    switch_default_on("RERAIL_GPU_PLAN")
}

#[inline]
fn gpu_plan_force() -> bool {
    matches!(
        rerail_prof::code_rule_dsl::logic::profile::var("RERAIL_GPU_PLAN").as_deref(),
        Ok("force")
    )
}

pub(super) fn jit_registry() -> Arc<dyn JitRegistry> {
    if class_jit_on() {
        rerail_class_exec::jit::CraneliftJit::shared()
    } else {
        Arc::new(NoJit)
    }
}

pub(super) fn cone_hybrid_auto() -> bool {
    !gpu_disabled()
        && matches!(
            rerail_prof::code_rule_dsl::logic::profile::var("RERAIL_CONE_HYBRID").as_deref(),
            Ok("auto")
        )
}

pub(super) fn cone_gpu_force() -> bool {
    matches!(
        rerail_prof::code_rule_dsl::logic::profile::var("RERAIL_CONE_GPU").as_deref(),
        Ok("force")
    )
}

pub(super) fn cone_gpu_fraction() -> f32 {
    if switch_on("RERAIL_CONE_GPU") || cone_gpu_force() {
        1.0
    } else if switch_on("RERAIL_CONE_HYBRID") {
        0.5
    } else {
        0.0
    }
}

/// Lightweight reference `Program` descriptor for querying `rerail_accel::cost_model::predict_batch` to calibrate
/// `PlacementTracker` (`PlacementModel::from_predictions`) from the machine's trained `CostModel` forests.
struct RefConeProgram {
    name: &'static str,
    units: f64,
}

impl rerail_accel::kernel::Program for RefConeProgram {
    fn name(&self) -> &'static str {
        self.name
    }
    fn units(&self) -> f64 {
        self.units
    }
    fn per_unit(&self, _lane: rerail_accel::lanes::Lane) -> Option<f64> {
        None
    }
    fn run(&self, _lane: rerail_accel::lanes::Lane) -> Result<rerail_accel::kernel::ProgramOutput, String> {
        Err("reference cost query only".into())
    }
}

/// Seeds the shared `UklConeCache`'s `PlacementTracker` from the installed `rerail_accel::cost_model` (if any),
/// deduplicated by the installed model's identity so the hot path is a single atomic check.
fn sync_cost_model_to_placement() {
    use rerail_accel::kernel::{Kernel, ProgramKernel};
    use rerail_accel::lanes::Lane;
    use rerail_exec::pipeline::PlacementModel;

    let Some(model) = rerail_accel::cost_model::current() else {
        return;
    };
    let version = (Arc::as_ptr(&model) as *const () as usize as u64).max(1);
    let cache = rerail_class_exec::ukl_cone::UklConeCache::shared();
    if cache.placement_tracker().seeded_version() == version {
        return;
    }
    const REF_UNITS: f64 = 65_536.0;
    let load = cache.placement_model(1).machine_load;
    let ref_kernels: Vec<Kernel> = ["join (sort and probe)", "count table (pairs)", "cone_ukl"]
        .into_iter()
        .map(|name| Kernel::Program(ProgramKernel(Arc::new(RefConeProgram { name, units: REF_UNITS }))))
        .collect();
    let batch: Vec<(&Kernel, Vec<Lane>)> = ref_kernels
        .iter()
        .map(|k| (k, vec![Lane::Cpu, Lane::Gpu]))
        .collect();
    let preds = rerail_accel::cost_model::predict_batch(&batch, load);
    for row in preds {
        if let (Some(cpu_p), Some(gpu_p)) = (row[Lane::Cpu.index()], row[Lane::Gpu.index()])
            && cpu_p.wall > 0.0
            && gpu_p.wall > 0.0
        {
            let pm = PlacementModel::from_predictions(
                cpu_p.wall,
                gpu_p.wall,
                gpu_p.cpu,
                REF_UNITS,
                load,
                1,
            );
            cache.seed_placement_model(pm, version);
            return;
        }
    }
}

pub(super) fn class_executor(allow_requests: bool) -> rerail_class_exec::ClassExecutor {
    if cone_capture_on() {
        return rerail_class_exec::ClassExecutor::declining();
    }
    let mut ce = rerail_class_exec::ClassExecutor::executing(jit_registry());
    ce.allow_requests = allow_requests;
    ce.gpu_fraction = cone_gpu_fraction();
    ce.auto_hybrid = cone_hybrid_auto();
    ce.honor_work_floor = !cone_gpu_force();
    if ce.auto_hybrid {
        sync_cost_model_to_placement();
    }
    ce
}

pub(super) fn cone_executor() -> rerail_class_exec::ClassExecutor {
    let mut ce = rerail_class_exec::ClassExecutor::executing(jit_registry());
    ce.allow_requests = false;
    ce.gpu_fraction = cone_gpu_fraction();
    ce.auto_hybrid = cone_hybrid_auto();
    ce.honor_work_floor = !cone_gpu_force();
    if ce.auto_hybrid {
        sync_cost_model_to_placement();
    }
    ce
}

/// Discovers non-specialized multi-stratum convex cones over `sccs` BEFORE `seal_only`/`loads`/`unloads`/`after_last`
/// are computed, excluding both SQL `views` and in-place `held_views` from `fusable`, and extending `last` for every
/// external relation (and any `held_view`'s base relations) read by deferred strata to `exit_at` so inputs stay loaded
/// and live until the cone's exit stratum runs without leaking them into `pinned` for the rest of the run.
#[allow(clippy::too_many_arguments)]
pub(super) fn discover_cones(
    f0: Fields<'_>,
    run_vs: &Versions,
    sccs: &super::super::front::Components,
    by_stratum: &[Vec<RuleKey>],
    views: &HashSet<String>,
    held_views: &HashSet<String>,
    stratum_of: &HashMap<&str, usize>,
    last: &mut HashMap<String, usize>,
    pinned: &BTreeSet<String>,
) -> (HashSet<usize>, HashMap<usize, FusedCone>) {
    let mut cone_deferred: HashSet<usize> = HashSet::new();
    let mut cone_at_exit: HashMap<usize, FusedCone> = HashMap::new();
    let rec_mode = rerail_prof::code_rule_dsl::logic::profile::var("RERAIL_CONE_RECURSIVE");
    let fuse_recursive_exit = matches!(rec_mode.as_deref(), Ok("exit"));
    let fuse_recursive = fuse_recursive_exit || switch_on("RERAIL_CONE_RECURSIVE");
    let mut recursive_exits: Vec<String> = Vec::new();
    let nodes: Vec<StratumNode> = sccs
        .iter()
        .enumerate()
        .map(|(i, scc)| {
            let rules = &by_stratum[i];
            let reads = stratum_reads(f0, run_vs, scc, rules);
            // Recursive strata must materialize into a `LocalRel` (never `HeadRole::Streamed`) and have unpredictable
            // cardinalities until fixpoint; keeping them as cone boundaries (or exit-only via `RERAIL_CONE_RECURSIVE=exit`)
            // ensures downstream consumers are planned with real `live_stats` rather than blind speculative estimates.
            let is_recursive = scc.len() > 1
                || rules.iter().any(|&rk| {
                    let (v, r) = run_vs.rule_at(rk);
                    r.body().any(|l| {
                        matches!(
                            l.view(),
                            super::super::program_image::Lit::Atom(a) if !a.neg() && scc.contains(v.rel_name(a.rel()))
                        )
                    })
                });
            if is_recursive && fuse_recursive_exit {
                recursive_exits.extend(scc.iter().map(str::to_owned));
            }
            let force_cone = switch_on("RERAIL_CONE_EXEC");
            let fusable = !scc.is_empty()
                && !rules.is_empty()
                && (fuse_recursive || !is_recursive)
                && (force_cone || !has_deep_join(run_vs, rules))
                && scc.iter().all(|r| {
                    !views.contains(r)
                        && !held_views.contains(r)
                        && !f0.produced(r)
                        && !f0.request(r)
                        && !f0.has_facts(r)
                        && f0.native(r).is_none()
                        && !f0.gate(r)
                });
            StratumNode {
                id: i,
                heads: scc.iter().map(str::to_owned).collect(),
                reads: reads.into_iter().collect(),
                fusable,
            }
        })
        .collect();
    let leaving: BTreeSet<String> = f0
        .outputs()
        .map(str::to_owned)
        .chain(pinned.iter().cloned())
        .chain(recursive_exits)
        .collect();
    for cone in ConeGraph::discover(&nodes, &leaving) {
        if let Some(&exit_at) = cone.strata.last() {
            for &m in &cone.strata {
                if m != exit_at {
                    cone_deferred.insert(m);
                }
                for r in &nodes[m].reads {
                    if !cone.internals.contains(r) {
                        last.entry(r.clone()).and_modify(|l| *l = (*l).max(exit_at)).or_insert(exit_at);
                        if held_views.contains(r)
                            && let Some(&vi) = stratum_of.get(r.as_str())
                        {
                            for base in &nodes[vi].reads {
                                last.entry(base.clone()).and_modify(|l| *l = (*l).max(exit_at)).or_insert(exit_at);
                            }
                        }
                    }
                }
            }
            cone_at_exit.insert(exit_at, cone);
        }
    }
    (cone_deferred, cone_at_exit)
}

/// Packs a rule [`Body`] and its live [`Model`] statistics (`card`, `ndv`, `docof` functional dependencies, and
/// index coverage) into a single shared [`PlanBlock`] (`rerail_blocks::Block`) for GPU-native join-order &
/// placement planning (`cone_plan_ukl`), returning `(PlanBlock, atom_lit_indices, filter_lit_indices)`.
pub(super) fn build_body_plan_block(
    model: &Model,
    b: &Body<'_>,
    first: Option<usize>,
) -> Option<(PlanBlock, Vec<usize>, Vec<usize>)> {
    if b.len() == 0 {
        return None;
    }
    let mut slot_to_var: HashMap<u32, u8> = HashMap::new();
    let mut intern_var = |slot: u32| -> Option<u8> {
        if let Some(&v) = slot_to_var.get(&slot) {
            return Some(v);
        }
        let next = slot_to_var.len();
        if next >= 64 {
            return None;
        }
        let id = next as u8;
        slot_to_var.insert(slot, id);
        Some(id)
    };

    let mut rel_map: HashMap<&str, u32> = HashMap::new();
    let mut rels: Vec<RelPlanStats> = Vec::new();
    let mut atoms: Vec<JoinAtomDesc> = Vec::new();
    let mut atom_lits: Vec<usize> = Vec::new();
    let mut filter_lits: Vec<usize> = Vec::new();
    let mut start_vars: u64 = 0;

    if let Some(fi) = first {
        let fa = b.plain_atom(fi)?;
        if fa.neg() {
            return None;
        }
        for t in b.args(fi) {
            if let TermRef::Var(slot) = *t {
                let vid = intern_var(slot.0)?;
                start_vars |= 1u64 << vid;
            }
        }
    }

    for i in 0..b.len() {
        if Some(i) == first {
            continue;
        }
        if let Some(a) = b.plain_atom(i) {
            if atoms.len() >= GPU_PLAN_MAX_ATOMS {
                return None;
            }
            let rname = b.rel(a);
            let args = b.args(i);
            if args.len() > 8 {
                return None;
            }
            let rel_idx = if let Some(&ri) = rel_map.get(rname) {
                ri
            } else {
                let card = model.stats.card.get(rname).copied().unwrap_or(100.0).max(1.0) as u64;
                let mut st = RelPlanStats { rows: card, ..Default::default() };
                for c in 0..args.len().min(4) {
                    let ndv = model.ndv.at(rname, c).copied().unwrap_or(card as f64).max(1.0) as u64;
                    st.ndv[c] = ndv.min(card);
                    st.sq[c] = 1;
                }
                if let Some(d) = model.docof.get(rname) {
                    let doc_col = d.1 as usize;
                    if doc_col < 32 {
                        st.fd_mask |= 1u32 << doc_col;
                    }
                }
                // Derived and base relations support hash/sorted index probes on any bound column (`LocalOrder` / `Facts`).
                st.indexed_col_mask = if args.is_empty() { 0 } else { (1u32 << args.len().min(31)) - 1 };
                let ri = rels.len() as u32;
                rels.push(st);
                rel_map.insert(rname, ri);
                ri
            };
            let mut desc = JoinAtomDesc {
                rel_idx,
                arity: args.len() as u32,
                flags: if a.neg() { ATOM_FLAG_NEG } else { 0 },
                ..Default::default()
            };
            for (c, t) in args.iter().enumerate() {
                match *t {
                    TermRef::Var(slot) => {
                        let vid = intern_var(slot.0)?;
                        desc.col_var[c] = vid;
                        desc.var_mask |= 1u64 << vid;
                    }
                    TermRef::Wild | TermRef::Top => {
                        desc.col_var[c] = COL_NO_VAR;
                    }
                    TermRef::Int(_) | TermRef::Str(_) | TermRef::Branded(_) => {
                        desc.col_var[c] = COL_NO_VAR;
                        desc.const_col_mask |= 1u32 << c;
                    }
                    TermRef::Call(..) => return None,
                }
            }
            if let Some(d) = model.docof.get(rname) {
                let nc = d.0 as usize;
                let dc = d.1 as usize;
                if nc < args.len()
                    && dc < args.len()
                    && desc.col_var[nc] != COL_NO_VAR
                    && desc.col_var[dc] != COL_NO_VAR
                {
                    desc.fd_col_mask |= 1u32 << dc;
                }
            }
            atoms.push(desc);
            atom_lits.push(i);
        } else if !b.is_join(i) {
            // Pure filter/comparison literal: only allow if every variable it touches can be mapped cleanly.
            for slot in b.vars(i).iter() {
                let _ = intern_var(slot.0)?;
            }
            filter_lits.push(i);
        } else {
            return None;
        }
    }

    if atoms.is_empty() {
        return None;
    }
    let total_rows = rels.iter().map(|r| r.rows).min().unwrap_or(1).min(u32::MAX as u64) as u32;
    let ops: Vec<PlanOpDesc> = atoms
        .iter()
        .enumerate()
        .map(|(idx, a)| PlanOpDesc {
            op_tag: if idx == 0 {
                0
            } else if (a.flags & ATOM_FLAG_NEG) != 0 {
                3
            } else {
                1
            },
            src_rows: rels[a.rel_idx as usize].rows.min(u32::MAX as u64) as u32,
            sel_ppm: a.sel_ppm,
            arity: a.arity,
            gpu_capable: 1,
            _pad: 0,
            cost_weight: u64::from(a.cost_weight.max(1)),
        })
        .collect();
    let gpu_avail = rerail_class_exec::gpu::gpu_available();
    let pb = PlanBlock::build(&rels, &atoms, &ops, start_vars, total_rows, gpu_avail, cone_gpu_fraction());
    Some((pb, atom_lits, filter_lits))
}

/// Plans join order for rule [`Body`] directly on GPU via [`rerail_class_exec::gpu_plan::plan_block_gpu`] over a
/// shared [`PlanBlock`] (falling back to bit-exact [`plan_block_cpu`] when no GPU is present), eagerly interleaving
/// pure filter literals as soon as their variables become bound!
pub(super) fn plan_body_gpu(model: &Model, b: &Body<'_>, first: Option<usize>) -> Option<Vec<Step>> {
    let (pb, atom_lits, filter_lits) = build_body_plan_block(model, b, first)?;
    let res = rerail_class_exec::gpu_plan::plan_block_gpu(&pb).unwrap_or_else(|_| plan_block_cpu(&pb));
    let n = res.n_order as usize;
    if n != atom_lits.len() {
        return None;
    }

    let mut steps: Vec<Step> = Vec::with_capacity(b.len());
    let mut bound = super::body::VarSet::new();
    let mut filter_used = vec![false; filter_lits.len()];
    let mut flush_filters = |steps: &mut Vec<Step>, bound: &mut super::body::VarSet| {
        let mut progressed = true;
        while progressed {
            progressed = false;
            for (fi, &lit_idx) in filter_lits.iter().enumerate() {
                if !filter_used[fi] && b.vars(lit_idx).is_subset(bound) {
                    filter_used[fi] = true;
                    steps.push(Step { at: lit_idx, mode: None });
                    bound.extend(b.vars(lit_idx));
                    progressed = true;
                }
            }
        }
    };

    if let Some(fi) = first {
        steps.push(Step { at: fi, mode: None });
        bound.extend(b.vars(fi));
        flush_filters(&mut steps, &mut bound);
    }
    for &ai in &res.order[..n] {
        let lit_idx = *atom_lits.get(ai as usize)?;
        steps.push(Step { at: lit_idx, mode: None });
        bound.extend(b.vars(lit_idx));
        flush_filters(&mut steps, &mut bound);
    }
    for (fi, &lit_idx) in filter_lits.iter().enumerate() {
        if !filter_used[fi] {
            steps.push(Step { at: lit_idx, mode: None });
        }
    }
    if steps.len() != b.len() {
        return None;
    }
    Some(steps)
}

/// Packs an ENTIRE stratum's candidate rules (`lines: &[(&Body, Option<usize>)]`) into ONE [`PlanBatchBlock`] and
/// dispatches [`rerail_class_exec::gpu_plan::plan_batch_gpu`] in a single GPU launch (amortizing dispatch latency
/// across all rules in the stratum; falls back cleanly to CPU [`plan_batch_dp`] if no GPU is available).
/// Returns a map from `line_index -> Vec<Step>` for every rule eligible for flat GPU batch planning!
pub(super) fn plan_stratum_gpu(
    model: &Model,
    lines: &[(&Body<'_>, Option<usize>)],
) -> HashMap<usize, Vec<Step>> {
    let mut out = HashMap::new();
    if lines.is_empty() {
        return out;
    }
    let mut batch = PlanBatchBlock::new();
    let mut rel_ids: HashMap<&str, u32> = HashMap::new();
    let mut encoded: Vec<(usize, Vec<usize>)> = Vec::new();

    for (line_idx, &(b, first)) in lines.iter().enumerate() {
        // 1–2 literal rules have trivial orderings solved in < 200 ns by `plan_rule_reused` (and kept-plan cached).
        if b.len() < 3 || b.len() > rerail_exec::gpu_plan::MAX_EXACT_DP_LITS {
            continue;
        }
        let mut slot_to_var: HashMap<u32, u16> = HashMap::new();
        let mut pos_var_mask: u64 = 0;
        let mut lits: Vec<PlanLitDesc> = Vec::with_capacity(b.len());
        let mut lit_map: Vec<usize> = Vec::with_capacity(b.len());
        let mut ok = true;
        let mut anchor_local: Option<u32> = None;

        for i in 0..b.len() {
            if Some(i) == first {
                anchor_local = Some(lits.len() as u32);
            }
            if let Some(a) = b.plain_atom(i) {
                let rname = b.rel(a);
                let args = b.args(i);
                // Virtual/tape views and range/axis relations have specialized vtab index availability and `Mode::Range`
                // access paths; let `plan_rule_reused` handle them with exact vtab index pricing.
                if args.len() > 8
                    || model.view_src.contains_key(rname)
                    || matches!(rname, "docof" | "within" | "nearest" | "range" | "child" | "field" | "kind" | "node")
                    || model.stats.card.get(rname).is_none()
                {
                    ok = false;
                    break;
                }
                let card_f = model.card(rname).max(1.0);
                let rid = if let Some(&id) = rel_ids.get(rname) {
                    id
                } else {
                    let card = card_f as u64;
                    let idx_mask = if let Some(pb) = model.stats.probed_by.get(rname) {
                        let mut m = 0u64;
                        for c in 0..args.len().min(63) {
                            let cname = format!("c{c}");
                            if pb.0.iter().any(|p| p.as_str() == cname) {
                                m |= 1u64 << c;
                            }
                        }
                        m
                    } else if args.is_empty() {
                        0u64
                    } else {
                        (1u64 << args.len().min(63)) - 1
                    };
                    let id = batch.push_rel(PlanRelStat {
                        rel_id: 0,
                        arity: args.len() as u32,
                        card,
                        index_mask: idx_mask,
                        solving: u32::from(model.stats.solving.contains(rname)),
                        is_view: 0,
                    });
                    for c in 0..args.len().min(8) {
                        let uniform_ndv = (card_f / model.unknown_constant_rows(rname, c).max(1.0)).max(1.0);
                        // Use posting-weighted fanout (`sq / rows`) when measured so skewed columns are not over-trusted.
                        let eff_ndv = if let Some(&fan) = model.stats.fan.at(rname, c) {
                            (card_f / fan.max(1.0)).min(uniform_ndv).max(1.0)
                        } else {
                            uniform_ndv
                        };
                        let ndv = (eff_ndv as u64).clamp(1, card);
                        batch.push_col(PlanColStat {
                            rel_id: id,
                            col: c as u32,
                            ndv,
                            sq_x1000: 1000,
                            const_sel_ppm: 1_000_000,
                            flags: 0,
                        });
                    }
                    rel_ids.insert(rname, id);
                    id
                };
                let mut desc = PlanLitDesc {
                    rel_id: rid,
                    kind: if a.neg() { LIT_NEG } else { LIT_POS },
                    arity: args.len() as u32,
                    const_sel_ppm: 1_000_000,
                    var_mask: 0,
                    const_mask: 0,
                    arg_vars: [NO_VAR; 8],
                };
                let mut sel_f = 1.0f64;
                for (c, t) in args.iter().enumerate() {
                    match *t {
                        TermRef::Var(slot) => {
                            let next = slot_to_var.len();
                            let v = if let Some(&v) = slot_to_var.get(&slot.0) {
                                v
                            } else if next < 64 {
                                let id = next as u16;
                                slot_to_var.insert(slot.0, id);
                                id
                            } else {
                                ok = false;
                                break;
                            };
                            desc.arg_vars[c] = v;
                            desc.var_mask |= 1u64 << v;
                            if !a.neg() {
                                pos_var_mask |= 1u64 << v;
                            }
                        }
                        TermRef::Wild | TermRef::Top => {}
                        TermRef::Int(_) | TermRef::Str(_) | TermRef::Branded(_) => {
                            desc.const_mask |= 1u64 << c;
                            let measured = b.constant(*t).and_then(|k| {
                                if let Some(freq) = model.stats.dfreq.at(rname, c) {
                                    Some(freq.get(&k).copied().unwrap_or(0) as f64)
                                } else {
                                    let col_name = format!("c{c}");
                                    model.stats.memo.get(rname, &col_name).and_then(|m| m.get(&k)).map(|n| *n as f64)
                                }
                            });
                            let est_rows = measured.unwrap_or_else(|| model.unknown_constant_rows(rname, c)).max(1.0);
                            sel_f *= (est_rows / card_f).clamp(1e-6, 1.0);
                        }
                        TermRef::Call(..) => {
                            ok = false;
                            break;
                        }
                    }
                }
                if !ok {
                    break;
                }
                desc.const_sel_ppm = ((sel_f * 1_000_000.0) as u32).clamp(1, 1_000_000);
                lits.push(desc);
                lit_map.push(i);
            } else if !b.is_join(i) {
                // Only encode pure comparison tests (`Lit::Cmp` without `TermRef::Call`); skip `Func`/`Let`/`Split`
                // literals that bind new variables and require directed dataflow ordering.
                let is_pure_cmp = matches!(
                    b.view(i),
                    Lit::Cmp { l, r, .. } if !matches!(l, TermRef::Call(..)) && !matches!(r, TermRef::Call(..))
                );
                if !is_pure_cmp {
                    ok = false;
                    break;
                }
                let mut vmask = 0u64;
                for slot in b.vars(i).iter() {
                    let next = slot_to_var.len();
                    let v = if let Some(&v) = slot_to_var.get(&slot.0) {
                        v
                    } else if next < 64 {
                        let id = next as u16;
                        slot_to_var.insert(slot.0, id);
                        id
                    } else {
                        ok = false;
                        break;
                    };
                    vmask |= 1u64 << v;
                }
                if !ok {
                    break;
                }
                lits.push(PlanLitDesc {
                    rel_id: 0,
                    kind: LIT_FILTER,
                    arity: 0,
                    const_sel_ppm: 500_000,
                    var_mask: vmask,
                    const_mask: 0,
                    arg_vars: [NO_VAR; 8],
                });
                lit_map.push(i);
            } else {
                ok = false;
                break;
            }
        }
        // Ensure every filter and negated atom only references variables bound by positive atoms.
        if ok {
            for lit in &lits {
                if lit.kind != LIT_POS && (lit.var_mask & !pos_var_mask) != 0 {
                    ok = false;
                    break;
                }
            }
        }
        if !ok || lits.is_empty() {
            continue;
        }
        batch.push_rule(line_idx as u32, first.is_none(), anchor_local, 0, &lits);
        encoded.push((line_idx, lit_map));
    }

    if encoded.is_empty() {
        return out;
    }
    let flat_forest = super::joins::flat_residual_forest();
    let (flat_nodes, flat_roots): (Vec<rerail_exec::gpu_plan::FlatPredictNode>, &[u32]) = match flat_forest.as_deref() {
        Some((raw_nodes, roots)) if !raw_nodes.is_empty() && !roots.is_empty() => (
            raw_nodes
                .iter()
                .map(|&(feature_or_leaf, split_bucket, right_child, leaf_value)| {
                    rerail_exec::gpu_plan::FlatPredictNode {
                        feature_or_leaf,
                        split_bucket,
                        right_child,
                        leaf_value,
                    }
                })
                .collect(),
            roots.as_slice(),
        ),
        _ => (Vec::new(), &[]),
    };
    // Total DP transition work across the batch: CPU `plan_batch_dp` runs at ~10 ns/state without a forest (~25,000
    // states = 250 us Metal dispatch floor; ~65,536 states amortizes cold shader compile), and at ~2 us/state with a
    // trained `FlatPredictNode` forest (`>= 4,096` states wins on GPU). `RERAIL_GPU_PLAN=force` always dispatches GPU.
    let dp_work: usize = batch
        .rules
        .iter()
        .map(|r| {
            let m = (r.lit_count as usize).min(10);
            m.saturating_mul(1usize << m)
        })
        .sum();
    let use_gpu = (super::placement::device_on()
        && !gpu_disabled()
        && (dp_work >= 65_536 || (!flat_nodes.is_empty() && dp_work >= 4_096)))
        || gpu_plan_force();
    let planned = if use_gpu {
        rerail_class_exec::gpu_plan::plan_batch_gpu(&batch, &flat_nodes, flat_roots).unwrap_or_else(|_| {
            let mut memo = rerail_exec::gpu_plan::StepMemo::new();
            plan_batch_dp(&batch, Some(&mut memo), |f| {
                if flat_nodes.is_empty() {
                    0.0
                } else {
                    let k = rerail_exec::gpu_plan::StepKey::from_features(
                        f,
                        rerail_exec::gpu_plan::StepSharedBuckets { seed: f.seed, steps: f.steps },
                    );
                    rerail_exec::gpu_plan::eval_flat_forest(&flat_nodes, flat_roots, &k.0)
                }
            })
        })
    } else {
        let mut memo = rerail_exec::gpu_plan::StepMemo::new();
        plan_batch_dp(&batch, Some(&mut memo), |f| {
            if flat_nodes.is_empty() {
                0.0
            } else {
                let k = rerail_exec::gpu_plan::StepKey::from_features(
                    f,
                    rerail_exec::gpu_plan::StepSharedBuckets { seed: f.seed, steps: f.steps },
                );
                rerail_exec::gpu_plan::eval_flat_forest(&flat_nodes, flat_roots, &k.0)
            }
        })
    };
    for ((line_idx, lit_map), res) in encoded.into_iter().zip(planned) {
        let m = res.lit_count as usize;
        if m != lit_map.len() || !res.total_cost.is_finite() {
            continue;
        }
        let mut steps = Vec::with_capacity(m);
        let mut valid = true;
        for &local_idx in &res.order[..m] {
            if let Some(&orig_lit) = lit_map.get(local_idx as usize) {
                steps.push(Step { at: orig_lit, mode: None });
            } else {
                valid = false;
                break;
            }
        }
        if valid && steps.len() == m {
            out.insert(line_idx, steps);
        }
    }
    out
}
