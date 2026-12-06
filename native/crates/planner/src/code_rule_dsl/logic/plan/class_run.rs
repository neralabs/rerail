//! Thin planner façade for `rerail-class-exec`, multi-stratum `ConeGraph` fusion, and `CraneliftJit` dispatch.
//!
//! Centralizes the scoped switches (`RERAIL_CLASS_EXEC`, `RERAIL_CONE_EXEC`, `RERAIL_CLASS_JIT`), executor
//! construction, and convex cone discovery so `plan.rs` stays minimal and conflict-free across worktrees.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use rerail_exec::cones::{ConeGraph, FusedCone, StratumNode};
use rerail_exec::gpu_plan::{
    ATOM_FLAG_NEG, COL_NO_VAR, GPU_PLAN_MAX_ATOMS, JoinAtomDesc, PlanBlock, RelPlanStats, plan_block_cpu,
};
use rerail_exec::pipeline::{JitRegistry, NoJit, PlanOpDesc};

use super::base::Step;
use super::body::{Body, RuleKey, Versions};
use super::fields::Fields;
use super::search::Model;
use super::stratum_reads;
use super::super::program_image::TermRef;

#[inline]
fn switch_on(name: &str) -> bool {
    matches!(
        rerail_prof::code_rule_dsl::logic::profile::var(name).as_deref(),
        Ok("on" | "1" | "true")
    )
}

pub(super) fn class_exec_on() -> bool {
    switch_on("RERAIL_CLASS_EXEC")
}

pub(super) fn cone_exec_on() -> bool {
    switch_on("RERAIL_CONE_EXEC")
}

pub(super) fn class_jit_on() -> bool {
    switch_on("RERAIL_CLASS_JIT")
}

pub(super) fn gpu_plan_on() -> bool {
    switch_on("RERAIL_GPU_PLAN")
}

pub(super) fn jit_registry() -> Arc<dyn JitRegistry> {
    if class_jit_on() {
        rerail_class_exec::jit::CraneliftJit::shared()
    } else {
        Arc::new(NoJit)
    }
}

pub(super) fn cone_gpu_fraction() -> f32 {
    if switch_on("RERAIL_CONE_GPU") {
        1.0
    } else if switch_on("RERAIL_CONE_HYBRID") {
        0.5
    } else {
        0.0
    }
}

pub(super) fn class_executor(allow_requests: bool) -> rerail_class_exec::ClassExecutor {
    if class_exec_on() {
        let mut ce = rerail_class_exec::ClassExecutor::executing(jit_registry());
        ce.allow_requests = allow_requests;
        ce.gpu_fraction = cone_gpu_fraction();
        ce
    } else {
        rerail_class_exec::ClassExecutor::declining()
    }
}

pub(super) fn cone_executor() -> rerail_class_exec::ClassExecutor {
    let mut ce = rerail_class_exec::ClassExecutor::executing(jit_registry());
    ce.allow_requests = false;
    ce.gpu_fraction = cone_gpu_fraction();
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
    let fuse_recursive = switch_on("RERAIL_CONE_RECURSIVE");
    let nodes: Vec<StratumNode> = sccs
        .iter()
        .enumerate()
        .map(|(i, scc)| {
            let rules = &by_stratum[i];
            let reads = stratum_reads(f0, run_vs, scc, rules);
            // Recursive strata must materialize into a `LocalRel` (never `HeadRole::Streamed`) and have unpredictable
            // cardinalities until fixpoint; keeping them as cone boundaries ensures every recursive stratum and its
            // downstream consumers are planned with real `live_stats` rather than blind speculative estimates.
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
            let fusable = !scc.is_empty()
                && !rules.is_empty()
                && (fuse_recursive || !is_recursive)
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
    let leaving: BTreeSet<String> = f0.outputs().map(str::to_owned).chain(pinned.iter().cloned()).collect();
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
