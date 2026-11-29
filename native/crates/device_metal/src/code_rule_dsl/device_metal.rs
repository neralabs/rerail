//! Metal, as the engine's device (`rerail-device-metal`): the implementations of the logic's and the transducer's
//! device interfaces (`logic::device::{Device, SolverDevice}`, `transducer::packed::device::MatcherDevice`) over the Metal
//! code, registered as the engine loads (`crate::install_devices`). macOS only; the core never names it.
use crate::code_rule_dsl::logic::device::{Ahead, ColumnStats, Device, JoinPlan, Refused, Report, SolverDevice, StatColumn, lattice, nearest};
use crate::code_rule_dsl::logic::native::setfix::{Fresh, Interner, JoinRule, Store, device as joins};
use crate::code_rule_dsl::transducer::packed::{self, Error};

/// The Metal device.
pub(crate) struct Metal;

/// The one instance the registries hold.
pub(crate) static METAL: Metal = Metal;

/// Registers Metal as the logic's and the transducer's device.
/// Test hook: the device path's indexes built so far, ahead of the strata that probe them (decision 0707) and by a
/// stratum's own batch.
pub fn index_builds_for_tests() -> [u64; 2] {
    joins::index_builds()
}

/// Test hook: each index a stratum's own batch built so far, by what (`rel (cols) by [keys]`) and stratum.
#[cfg(feature = "test-hooks")]
pub fn stratum_index_builds_for_tests() -> Vec<(String, String)> {
    joins::stratum_builds()
}

pub fn register() {
    crate::code_rule_dsl::logic::device::register("rerail-device-metal", &METAL);
    crate::code_rule_dsl::transducer::packed::device::register(&METAL);
    crate::code_rule_dsl::transducer::packed::compile_matcher::WAVES.register("rerail-device-metal", &METAL);
    // Kind-set axes solved on the device in a batch's chunk block (decision 0289 §2).
    crate::code_rule_dsl::facts::nearest::AXIS_SOLVE.register("rerail-device-metal", packed::metal_join::axis_in_place);
    crate::code_rule_dsl::prof::register_device_memory(|| (packed::metal_backend::reserved_mb(), packed::metal_backend::driver_mb()));
}

/// This crate's own test binary, which the engine does not load: Metal and the language packs its tests read are
/// registered as the binary loads, as the engine registers them (`crate::install_devices`, `install_languages`), so
/// the device's tests run on the device and no test's CPU worker meets a document before its pack is registered.
/// What a job carries of its run is the logic's (`logic::CARRIERS`, which the engine's composition registers): a
/// stratum's jobs on the pool carry it (`run_state::Carry::here`). Strict mode on every connection and the core names,
/// as boot registers them: without them its device tests stopped at their first job.
#[cfg(test)]
mod test_load {
    extern "C" fn load() {
        rerail_blocks::maps::install();
        crate::code_rule_dsl::logic::profile::strict_on_every_connection();
        crate::code_rule_dsl::logic::run_state::CARRIERS.register("rerail-device-metal's tests", rerail_logic::code_rule_dsl::logic::CARRIERS);
        crate::code_rule_dsl::logic::plan::keeps::CORE_NAMES.register("rerail-device-metal's tests", crate::code_rule_dsl::logic::rr::core_names);
        super::register();
        // The compiled CPU, which the device's tests compare it with, as boot registers it (`install_devices`).
        crate::code_rule_dsl::transducer::packed::native_cpu::register();
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        crate::test_languages();
    }
    #[used]
    #[cfg_attr(target_vendor = "apple", unsafe(link_section = "__DATA,__mod_init_func"))]
    #[cfg_attr(windows, unsafe(link_section = ".CRT$XCU"))]
    #[cfg_attr(not(any(target_vendor = "apple", windows)), unsafe(link_section = ".init_array"))]
    static LOAD: extern "C" fn() = load;
}

fn refused(error: Error) -> Refused {
    match error {
        Error::UnsupportedBackend => Refused::NoDevice,
        other => Refused::Failed(format!("{other:?}")),
    }
}

/// `run` of a stratum's joins, again where the system stopped its submissions (`Error::BackendPreempted`: macOS's GPU
/// watchdog, the display waiting while other work held the GPU), at most `PREEMPTED_RUNS` times in all, each from
/// nothing: the stopped run's rows (`fresh`) dropped, as the CPU's run after a failure drops them. Past them, a
/// failure; any other failure is the caller's. The CPU never runs a stratum the system stopped on the device.
fn preempted_again<T>(fresh: &mut [Fresh], mut run: impl FnMut(&mut [Fresh]) -> Result<T, String>) -> Result<T, String> {
    let stopped_why = format!("{:?}", Error::BackendPreempted);
    let mut stopped = 0;
    loop {
        match run(fresh) {
            Err(why) if why == stopped_why && stopped + 1 < rerail_accel::gpu::PREEMPTED_RUNS => {
                stopped += 1;
                crate::code_rule_dsl::prof::count("device strata stopped by the system, run again", 1);
                fresh.iter_mut().for_each(|f| *f = Fresh::default());
            }
            Err(why) if why == stopped_why => return Err(format!("stopped by the system each of its {} runs", rerail_accel::gpu::PREEMPTED_RUNS)),
            r => return r,
        }
    }
}

/// The device's own plans of `rules`, each with its rule and head relation.
fn plans<'a>(rules: &[(&'a JoinPlan, &'a JoinRule, usize)]) -> Result<Vec<(&'a joins::Plan, &'a JoinRule, usize)>, String> {
    rules
        .iter()
        .map(|(plan, join, head)| {
            let plan = plan.0.downcast_ref::<joins::Plan>().ok_or_else(|| "a join plan of another device".to_owned())?;
            Ok((plan, *join, *head))
        })
        .collect()
}

impl Device for Metal {
    fn take_report(&self) -> Option<Report> {
        joins::take_report()
    }

    fn lattice(&self, system: &lattice::System<'_>) -> Result<lattice::Solved, Refused> {
        packed::metal_lattice::solve(system).map_err(refused)
    }

    fn nearest(&self, nodes: usize, target: &[u32], done: &[u8], how: nearest::Buffers) -> Result<nearest::Solved, Refused> {
        packed::metal_nearest::solve_with(nodes, target, done, how).map_err(refused)
    }
}

impl SolverDevice for Metal {
    fn join_available(&self) -> bool {
        packed::metal_join::available()
    }

    fn compile_join(&self, join: &JoinRule, spec: &str, own_texts: &[(usize, usize)], own_syms: &[(usize, usize)], head: usize) -> Result<JoinPlan, String> {
        joins::compile(join, spec, own_texts, own_syms, head).map(|plan| JoinPlan(std::sync::Arc::new(plan)))
    }

    fn made_columns(&self, plan: &JoinPlan) -> Vec<usize> {
        plan.0.downcast_ref::<joins::Plan>().map(joins::Plan::made_columns).unwrap_or_default()
    }

    fn refuse(&self, why: String) {
        joins::refuse(why);
    }

    fn run_joins(&self, rules: &[(&JoinPlan, &JoinRule, usize)], store: &Store, names: &Interner, fresh: &mut [Fresh]) -> Result<rerail_blocks::vector::Vector<u64>, String> {
        let plans = plans(rules)?;
        preempted_again(fresh, |fresh| joins::run(&plans, store, names, fresh))
    }

    fn submit(&self, rules: &[(&JoinPlan, &JoinRule, usize)], store: &Store, names: &Interner) -> Result<Option<u64>, String> {
        joins::submit(&plans(rules)?, store, names)
    }

    fn submit_units(&self, units: &[(&[(&JoinPlan, &JoinRule, usize)], &Store)], names: &Interner, now: bool) -> Result<Option<Vec<u64>>, String> {
        let plans: Vec<Vec<(&joins::Plan, &JoinRule, usize)>> = units.iter().map(|(rules, _)| plans(rules)).collect::<Result<_, _>>()?;
        let units: Vec<(&[(&joins::Plan, &JoinRule, usize)], &Store)> = plans.iter().zip(units).map(|(p, (_, s))| (&p[..], *s)).collect();
        joins::submit_units(&units, names, now)
    }

    fn resume(&self, ticket: u64, rules: &[(&JoinPlan, &JoinRule, usize)], store: &Store, names: &Interner, fresh: &mut [Fresh]) -> Result<rerail_blocks::vector::Vector<u64>, String> {
        let plans = plans(rules)?;
        // Its submission's again where the system stopped it: the same joins run anew.
        let mut ticket = Some(ticket);
        preempted_again(fresh, |fresh| match ticket.take() {
            Some(t) => joins::resume(t, &plans, store, names, fresh),
            None => joins::run(&plans, store, names, fresh),
        })
    }

    fn index_items(&self, plans: &[&JoinPlan]) -> Result<Vec<Ahead>, String> {
        let mut items = Vec::new();
        for p in plans {
            let plan = p.0.downcast_ref::<joins::Plan>().ok_or_else(|| "a join plan of another device".to_owned())?;
            for (stage, look, key, rows) in joins::index_stages(plan) {
                let p = (*p).clone();
                // An index's sort: about 30 ns a row.
                items.push(Ahead { key, seconds: rows as f64 * 30e-9, build: Box::new(move || joins::build_index(p.0.downcast_ref::<joins::Plan>().expect("a plan of this device"), stage, look)) });
            }
        }
        Ok(items)
    }

    fn reads_own(&self, plan: &JoinPlan) -> bool {
        plan.0.downcast_ref::<joins::Plan>().is_some_and(joins::reads_own)
    }

    fn rebased(&self, plan: &JoinPlan, by: usize) -> Option<JoinPlan> {
        plan.0.downcast_ref::<joins::Plan>().map(|p| JoinPlan(std::sync::Arc::new(joins::rebased(p, by))))
    }

    fn fixpoint(
        &self,
        seeds: &[(&JoinPlan, &JoinRule, usize)],
        deltas: &[(&JoinPlan, &JoinRule, usize)],
        heads: &[usize],
        store: &Store,
        names: &Interner,
        fresh: &mut [Fresh],
    ) -> Result<(rerail_blocks::vector::Vector<u64>, bool), String> {
        let (seeds, deltas) = (plans(seeds)?, plans(deltas)?);
        preempted_again(fresh, |fresh| joins::fixpoint(&seeds, &deltas, heads, store, names, fresh))
    }

    fn column_stats(&self, cols: &[StatColumn<'_>], k: usize) -> Result<(Vec<ColumnStats>, usize), Refused> {
        joins::column_stats(cols, k).map_err(Refused::Failed)
    }

    fn kernels_on_cpu(&self) -> bool {
        rerail_device::device::cpu_chosen()
    }
}

pub mod matcher {
    use std::collections::BTreeSet;

    use crate::code_rule_dsl::tape::TapeDoc;
    use crate::code_rule_dsl::transducer::packed::compile_matcher::WaveDevice;
    use crate::code_rule_dsl::transducer::packed::device::{Engine, MatcherDevice, Outcome, RootJobs};
    use crate::code_rule_dsl::transducer::packed::{
        BatchOutcome, Error, ExecutionBackend, LoweredMatcher, Budget, LoweredWave, PackedExecution, Program, matcher_metal,
        metal_program_backend as programs,
    };

    impl WaveDevice for super::Metal {
        fn matcher_roots(&self, matcher: &LoweredMatcher, tapes: &[TapeDoc]) -> Result<(Vec<BTreeSet<u32>>, Outcome), Error> {
            matcher_metal::matcher_roots(matcher, tapes)
        }

        fn wave_roots(&self, wave: &LoweredWave, tapes: &[TapeDoc], roots: crate::code_rule_dsl::transducer::packed::device::ClauseRoots<'_>) -> Result<(Vec<Vec<BTreeSet<u32>>>, Outcome), Error> {
            matcher_metal::wave_roots(wave, tapes, roots)
        }

        fn wave_labelled(&self, wave: &LoweredWave, tapes: &[TapeDoc], active: &[Vec<bool>], roots: Option<&RootJobs<'_>>) -> Result<(Vec<TapeDoc>, Outcome), Error> {
            matcher_metal::wave_labelled(wave, tapes, active, roots)
        }

        fn wave_pattern_sources(&self, wave: &LoweredWave, format: u32) -> Result<Vec<String>, Error> {
            matcher_metal::wave_pattern_sources(wave, format)
        }
    }

    impl MatcherDevice for super::Metal {
        fn execute_packed(&self, engine: Engine, batch: &[Program], files: &[TapeDoc], anchors: &[Vec<rerail_blocks::vector::Vector<u32>>], result_limits: Option<&[u32]>, budget: Budget) -> Result<PackedExecution, Error> {
            match engine {
                Engine::Interpreter => {
                    let engine = programs::compile_interpreter()?;
                    programs::execute_packed_budgeted(&engine, batch, files, anchors, result_limits, budget)
                }
                Engine::Jit => {
                    let engine = crate::code_rule_dsl::prof::time("roots.jit", || programs::compile_jit_cached(batch))?;
                    let _run = crate::code_rule_dsl::prof::Stage::start("roots.metal");
                    programs::execute_packed_budgeted(&engine, batch, files, anchors, result_limits, budget)
                }
            }
        }

        fn execute_outcomes(&self, backend: ExecutionBackend, batch: &[Program], files: &[TapeDoc], anchors: &[Vec<rerail_blocks::vector::Vector<u32>>]) -> Result<BatchOutcome, Error> {
            match backend {
                ExecutionBackend::MetalInterpreter => {
                    let engine = programs::compile_interpreter()?;
                    programs::execute_outcomes(&engine, batch, files, anchors)
                }
                ExecutionBackend::MetalJit => {
                    let engine = programs::compile_jit_cached(batch)?;
                    programs::execute_outcomes(&engine, batch, files, anchors)
                }
                _ => Err(Error::UnsupportedBackend),
            }
        }

        fn warm(&self, batch: &[Program]) -> Result<(), Error> {
            programs::compile_jit_cached(batch).map(|_| ())
        }

        fn jit_ready(&self, batch: &[Program]) -> Result<bool, Error> {
            programs::jit_ready(batch)
        }

        fn compile_interpreter(&self) -> Result<(), Error> {
            programs::compile_interpreter_cached().map(|_| ())
        }

        fn compile_background(&self, batch: &[Program]) -> Result<(), Error> {
            programs::compile_sweep_cached(crate::code_rule_dsl::transducer::packed::metal_program_backend::label_passes::run_format())?;
            programs::compile_jit_cached(batch).map(|_| ())
        }

        fn pattern_variant(&self, format: u32) -> usize {
            crate::code_rule_dsl::transducer::packed::metal_program_backend::label_passes::pattern_variant(format)
        }

        fn patterns_ready(&self, sources: &[String], format: u32) -> bool {
            crate::code_rule_dsl::transducer::packed::metal_program_backend::label_passes::patterns_ready(sources, format)
        }

        fn warm_labels(&self) {
            matcher_metal::warm();
        }

        fn kernels_ahead(&self) -> Vec<crate::code_rule_dsl::transducer::packed::device::KernelAhead> {
            let mut v = crate::code_rule_dsl::transducer::packed::metal_join::kernels_ahead();
            v.extend(programs::kernels_ahead());
            v
        }

        fn drop_label_pipelines(&self) {
            programs::label_passes::drop_pipelines();
        }
        fn span_ends(&self, natives: &[&rerail_compiler::block_native::BlockNative], batch: &[crate::code_rule_dsl::transducer::packed::block::BatchFile<'_>]) -> Result<Option<Vec<rerail_blocks::vector::Vector<u64>>>, Error> {
            use programs::block_program::serial::{Segments, compiled, run_serial_split};
            // The forward carry (decision 0540 step 7): no group waits on another. Each set of patterns is a kernel
            // of its own: until its compile (on a thread of its own) is done, the cores run the batch, so no launch
            // waits on the compiler.
            if !compiled(natives) {
                return Ok(None);
            }
            // A form Metal lacks is refused before anything runs (decision 0202): the cores'. Every other error is the
            // run's (decision 0382).
            match run_serial_split(natives, batch, Segments { blocks: 29, warm: 1 }) {
                Ok(run) => Ok(Some(run.run.files.into_iter().map(|mut r| r.outputs.swap_remove(0)).collect())),
                Err(Error::UnsupportedBackend) => Ok(None),
                Err(error) => Err(error),
            }
        }
        fn set_steps(&self, files: &[(u32, u32)], len: u32, slots: usize, leaves: &[(usize, &[u64])], steps: &[crate::code_rule_dsl::transducer::packed::device::SetStep], outputs: &[usize]) -> Result<Vec<rerail_blocks::vector::Vector<u64>>, Error> {
            programs::set_steps::run(files, len, slots, leaves, steps, outputs)
        }
        fn execution_metrics(&self) -> (usize, usize) {
            #[cfg(any(test, feature = "test-hooks"))]
            return programs::metrics();
            #[cfg(not(any(test, feature = "test-hooks")))]
            (0, 0)
        }
        fn reset_execution_metrics(&self) {
            #[cfg(any(test, feature = "test-hooks"))]
            programs::reset_metrics();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stratum the system stops runs again, at most `PREEMPTED_RUNS` times in all; another failure is
    /// not run again.
    #[test]
    fn a_stratum_the_system_stops_runs_again_from_nothing() {
        let stopped = format!("{:?}", Error::BackendPreempted);
        let mut fresh = vec![Fresh::default(); 2];
        let mut runs = 0;
        let got = preempted_again(&mut fresh, |f| {
            runs += 1;
            assert_eq!(f.len(), 2, "each run is given the stratum's relations' rows");
            if runs < 3 { Err(stopped.clone()) } else { Ok(runs) }
        });
        assert_eq!(got, Ok(3));
        let mut runs = 0;
        let got = preempted_again(&mut fresh, |_| -> Result<(), String> {
            runs += 1;
            Err(stopped.clone())
        });
        assert!(got.is_err_and(|e| e.contains("stopped by the system")));
        assert_eq!(runs, rerail_accel::gpu::PREEMPTED_RUNS);
        let mut runs = 0;
        let got = preempted_again(&mut fresh, |_| -> Result<(), String> {
            runs += 1;
            Err(format!("{:?}", Error::BackendFailure))
        });
        assert_eq!((got, runs), (Err(format!("{:?}", Error::BackendFailure)), 1));
    }
}
