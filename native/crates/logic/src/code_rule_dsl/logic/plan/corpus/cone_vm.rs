//! Generic per-document compiled-cone VM (`cone_vm`).
//!
//! Discovers maximal compilable per-file syntax cones in any `.rerail` program, compiles their stratified Datalog
//! rules (with static type inference, binding-aware join planning, dense per-document `u32` stores, Stage B fused
//! keyed functional-parent walks, and sorted-slice bounded aggregates) into a `CompiledCone` implementing
//! `cones::Executor`, and caches compiled executors by content digest.

pub mod compile;
pub mod exec;
pub mod ir;
pub mod store;
pub mod tape;

use crate::code_rule_dsl::facts::vtab::syntax::cones::{self, Executor};
use crate::code_rule_dsl::logic::program_image::analyses::Strata;
use crate::code_rule_dsl::logic::program_image::{About, RelId, Version};
use rustc_hash::FxHashMap;
use std::collections::BTreeSet;
use std::sync::{Arc, LazyLock, Mutex};

static COMPILED_CACHE: LazyLock<Mutex<FxHashMap<[u8; 32], (Arc<ir::CompiledCone>, &'static dyn Executor)>>> =
    LazyLock::new(|| Mutex::new(FxHashMap::default()));

/// Releases idle pooled `WorkerState`s and prunes (or clears, when `clear_globals` is set) `global_cache` entries
/// across all compiled cones (called when a phase or corpus run finishes its chunks so prior phases do not pin peak
/// memory into `stats`/`cross`/`write`).
pub fn release_caches(clear_globals: bool) {
    let cones: Vec<Arc<ir::CompiledCone>> = COMPILED_CACHE
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .values()
        .map(|(c, _)| Arc::clone(c))
        .collect();
    for c in cones {
        c.release_caches(clear_globals);
    }
}

/// A per-file cone automatically discovered and compiled into an `Executor`.
pub struct AutoSwapped {
    pub executor: &'static dyn Executor,
    pub relations: BTreeSet<RelId>,
    pub exits: Vec<RelId>,
    pub keep_rules: BTreeSet<RelId>,
    /// External base reads to bind on each exit's `.form` (same list on every exit so `cones::value_in` runs the
    /// cone ONCE per batch across all exits, never including `ann_host`!).
    pub reads: Vec<String>,
}

/// Discovers and compiles maximal per-file cones in `v` (excluding `already_taken`).
/// If a single rule fails scheduling inside `compile_cone`, only its relation is excluded and discovery retries so
/// one exotic rule never aborts a whole pack's cone.
pub fn compile_auto_cones(
    v: &Version,
    about: &About,
    strata: &Strata,
    already_taken: &BTreeSet<RelId>,
) -> Vec<AutoSwapped> {
    let mut excluded = already_taken.clone();
    for _attempt in 0..16 {
        let discovered = compile::discover_per_file_cones(v, about, strata, &excluded);
        if discovered.is_empty() {
            return Vec::new();
        }
        let mut out = Vec::with_capacity(discovered.len());
        let mut retry_bad: Option<RelId> = None;
        for disc in discovered {
            let executor = {
                let cached = COMPILED_CACHE
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .get(&disc.digest)
                    .map(|(_, e)| *e);
                match cached {
                    Some(e) => e,
                    None => match compile::compile_cone(v, strata, &disc) {
                        Ok(cc) => {
                            let cc = Arc::new(cc);
                            let e = cones::register_owned(Box::new(exec::ArcCone(Arc::clone(&cc))));
                            COMPILED_CACHE
                                .lock()
                                .unwrap_or_else(|p| p.into_inner())
                                .insert(disc.digest, (cc, e));
                            e
                        }
                        Err((Some(bad_rel), err)) => {
                            crate::code_rule_dsl::logic::profile::decision("cone_vm: excluded relation", || {
                                format!("{} ({err})", v.rel_name(bad_rel))
                            });
                            retry_bad = Some(bad_rel);
                            break;
                        }
                        Err((None, err)) => {
                            crate::code_rule_dsl::logic::profile::decision("cone_vm: skipped cone", || err.clone());
                            continue;
                        }
                    },
                }
            };
            out.push(AutoSwapped {
                executor,
                relations: disc.relations,
                exits: disc.exits,
                keep_rules: disc.keep_rules,
                reads: disc.all_reads,
            });
        }
        if let Some(bad) = retry_bad {
            if !excluded.insert(bad) {
                return out;
            }
            continue;
        }
        return out;
    }
    Vec::new()
}
