//! Thin planner façade for `rerail-class-exec`, multi-stratum `ConeGraph` fusion, and `CraneliftJit` dispatch.
//!
//! Centralizes the scoped switches (`RERAIL_CLASS_EXEC`, `RERAIL_CONE_EXEC`, `RERAIL_CLASS_JIT`), executor
//! construction, and convex cone discovery so `plan.rs` stays minimal and conflict-free across worktrees.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use rerail_exec::cones::{ConeGraph, FusedCone, StratumNode};
use rerail_exec::pipeline::{JitRegistry, NoJit};

use super::body::{RuleKey, Versions};
use super::fields::Fields;
use super::stratum_reads;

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

pub(super) fn class_exec_on() -> bool {
    switch_on("RERAIL_CLASS_EXEC")
}

pub(super) fn cone_exec_on() -> bool {
    switch_default_on("RERAIL_CONE_EXEC")
}

pub(super) fn class_jit_on() -> bool {
    switch_default_on("RERAIL_CLASS_JIT")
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
