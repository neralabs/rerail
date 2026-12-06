//! The class and cone executor (`ClassExecutor`, Class Executor plan S4d6c + cone execution):
//!
//! Depends on `rerail-exec`, `rerail-join-classes`, `rerail-join-site`, `rerail-join-gen`, `rerail-blocks`, and
//! `rerail-logic-core` — NEVER on `rerail-setfix`.
//!
//! - `prepare(&CompPlan)` computes each rule's `ClassSig` from its pre-ask `RulePlan` and `WriterPlan`
//!   (`rerail_exec::rule::sig::signature`), checks whether its chain is in `rerail_join_classes::class::BUILT`,
//!   and reports `Unfit::Form` or `Unfit::Unbuilt`.
//! - In S4d6c (`ClassExecutor::declining()`), `Prepared::run` returns `Ran::Declined` so setfix still executes
//!   every stratum while signature coverage and unfit/unbuilt counts are gathered.

pub mod aot;
pub mod gpu;
pub mod gpu_plan;
pub mod jit;
pub mod ops;
pub mod runner;
pub mod tape;
pub mod ukl_cone;
#[cfg(test)]
mod runner_tests;

use std::sync::Arc;

use rerail_exec::pipeline::{ConePlan, JitRegistry, NoJit};
use rerail_exec::rule::sig::{Sig, SigRun, signature};
use rerail_exec::{CompPlan, Executor, Prepared, Ran, RulePlan, RunAt, Unfit, WriterPlan};
use rerail_logic_core::code_rule_dsl::logic::access::{ClassPrices, Prices};

/// Limits for CPU class chains (matching `rerail_join_classes` constants).
pub const CLASS_LIMITS: rerail_exec::plan_at::Limits = rerail_exec::plan_at::Limits {
    slots: rerail_join_classes::class::SLOTS,
    steps: rerail_join_classes::parts::STEPS_MOST,
    witness_probes: 3,
    stage_keys: 8,
    stage_tests: 8,
};

/// Result of signing one rule of a `CompPlan`.
#[derive(Clone, Debug)]
pub struct SignedRule {
    pub rule: usize,
    pub writer: usize,
    pub sig: Sig,
    pub names: Vec<String>,
    pub built: bool,
}

/// Computes `rp`'s class signature against `wp`, checks every part name against `join_gen::check`, and checks whether
/// the chain is statically compiled into `rerail_join_classes::class::BUILT`.
pub fn sign_rule(rp: &RulePlan, wp: &WriterPlan, lattice: bool) -> Result<SignedRule, Unfit> {
    let chain = match &rp.chain {
        Ok(c) => c,
        Err(refused) => {
            return Err(Unfit::Form {
                rule: rp.rule,
                unfit: rerail_join_forms::Unfit { step: refused.at.unwrap_or(0), part: "Chain", why: refused.why },
            });
        }
    };
    let run = SigRun { once: true, written: true, lattice, ..SigRun::default() };
    let sig = signature(chain, &rp.analysed.steps, &rp.analysed.ranges, wp, &run)
        .map_err(|unfit| Unfit::Form { rule: rp.rule, unfit })?;
    let names: Vec<String> = sig.sig.parts.iter().map(|p| p.to_string()).collect();
    let built = rerail_join_classes::class::built(&names);
    Ok(SignedRule { rule: rp.rule, writer: rp.writer, sig, names, built })
}

/// The class/cone executor behind `rerail_exec::Executor`.
pub struct ClassExecutor {
    /// When `false` (S4d6c), `prepare` computes signatures and `Unfit` counts, and `run` returns `Ran::Declined`.
    pub execute: bool,
    /// When `true` (S5+ / non-specialized cones), rules and cones not in `BUILT` run via the JIT-compatible generic
    /// chunk-pipeline runner (`runner::run_cone`). When `false` (S4d6c), unbuilt signatures return `Err(Unfit::Unbuilt)`.
    pub allow_generic: bool,
    /// When `false`, components with external `Request` lines return `Err(Unfit::Unbuilt)` (used when the host's
    /// answer delivery still targets setfix's component map rather than `RunAt`'s `Held` relations).
    pub allow_requests: bool,
    /// Optional JIT registry for step-level (`StepJitFn`) and whole-cone (`ConeJitFn`) native kernels.
    pub jit: Arc<dyn JitRegistry>,
    /// Fraction of eligible root scan rows dispatched to GPU UKL (`0.0` = CPU only, `1.0` = 100% GPU UKL,
    /// `0.0 < f < 1.0` = simultaneous Hybrid CPU+GPU over shared `Facts` blocks).
    pub gpu_fraction: f32,
    /// When `true` (`RERAIL_CONE_HYBRID=auto`), dynamically solves the equilibrium CPU+GPU split ratio using the
    /// live EWMA [`ukl_cone::PlacementTracker`] model inside `ukl_cache`.
    pub auto_hybrid: bool,
    /// When `true` (default for real runs), enforces work-size and cold-shader-compile floors so tiny strata stay on
    /// fast multi-core CPU instead of stalling `MTLCompilerService`; set `false` for `RERAIL_CONE_GPU=force`.
    pub honor_work_floor: bool,
    /// Persistent cache of lowered general UKL cone programs and shared-block `LocalOrderBlock`s.
    pub ukl_cache: Arc<ukl_cone::UklConeCache>,
}

impl ClassExecutor {
    /// S4d6c mode: signs every rule, counts `class unfit` and `class unbuilt`, and declines every stratum.
    pub fn declining() -> Self {
        ClassExecutor {
            execute: false,
            allow_generic: false,
            allow_requests: false,
            jit: Arc::new(NoJit),
            gpu_fraction: 0.0,
            auto_hybrid: false,
            honor_work_floor: true,
            ukl_cache: ukl_cone::UklConeCache::shared(),
        }
    }

    /// S5+ / Cone execution mode: executes strata and non-specialized cones via the JIT-compatible chunk runner
    /// (with optional step-level and whole-cone JIT kernels from `jit`).
    pub fn executing(jit: Arc<dyn JitRegistry>) -> Self {
        ClassExecutor {
            execute: true,
            allow_generic: true,
            allow_requests: true,
            jit,
            gpu_fraction: 0.0,
            auto_hybrid: false,
            honor_work_floor: true,
            ukl_cache: ukl_cone::UklConeCache::shared(),
        }
    }
}

struct PreparedDecline;

impl<R: RunAt + ?Sized> Prepared<R> for PreparedDecline {
    fn run(&mut self, _at: &mut R) -> anyhow::Result<Ran> {
        Ok(Ran::Declined)
    }
}

struct PreparedCone {
    plan: Arc<ConePlan>,
    state: runner::ConeState,
    jit: Arc<dyn JitRegistry>,
    gpu_fraction: f32,
    auto_hybrid: bool,
    honor_work_floor: bool,
    ukl_cache: Arc<ukl_cone::UklConeCache>,
}

// SAFETY: `PreparedCone` is created on one thread and resumed on one thread at a time (matching `OnSetfix`).
unsafe impl Send for PreparedCone {}

impl<R: RunAt + ?Sized> Prepared<R> for PreparedCone {
    fn run(&mut self, at: &mut R) -> anyhow::Result<Ran> {
        // Dense cell node IDs (`< 1 << 32`, decision 0724 §9) require `cells_of(db)` to map node -> doc;
        // GPU/hybrid kernels lower `Doc`/`DocOf` to `v >> 32`, so bypass GPU/hybrid for plans that use
        // `Doc`/`DocOf` under dense cells and execute them soundly via cell-aware CPU `runner::run_cone_state`.
        let cell_blocks_gpu = at.has_cells()
            && self.plan.pipelines.iter().any(|p| {
                p.ops.iter().any(|op| {
                    matches!(
                        op,
                        rerail_exec::pipeline::OpPlan::Doc { .. } | rerail_exec::pipeline::OpPlan::DocOf { .. }
                    )
                })
            });
        if !cell_blocks_gpu
            && (self.auto_hybrid || self.gpu_fraction > 0.0)
            && self.state.stage_idx == 0
            && !self.state.seeded
            && self.plan.requests.is_empty()
            && self.plan.gates.is_empty()
        {
            if self.auto_hybrid {
                let model = self.ukl_cache.placement_model(1);
                gpu::run_cone_hybrid_with_model_cached(
                    &self.plan,
                    at,
                    &*self.jit,
                    None,
                    &model,
                    self.honor_work_floor,
                    &self.ukl_cache,
                )?;
            } else {
                let model = self.ukl_cache.placement_model(1);
                gpu::run_cone_hybrid_with_model_cached(
                    &self.plan,
                    at,
                    &*self.jit,
                    Some(self.gpu_fraction),
                    &model,
                    self.honor_work_floor,
                    &self.ukl_cache,
                )?;
            }
            return Ok(Ran::Done);
        }
        runner::run_cone_state(&self.plan, &mut self.state, at, &*self.jit)
    }
}

impl<R: RunAt + ?Sized> Executor<R> for ClassExecutor {
    fn name(&self) -> &'static str {
        "class"
    }

    fn prices(&self) -> &dyn Prices {
        &ClassPrices
    }

    fn prepare(&self, c: &CompPlan) -> Result<Box<dyn Prepared<R>>, Unfit> {
        if c.planned.is_empty() {
            return Err(Unfit::Unbuilt { rule: 0, names: "unplanned".to_owned() });
        }
        if !self.allow_requests && !c.requests.is_empty() {
            return Err(Unfit::Unbuilt { rule: 0, names: "requests".to_owned() });
        }
        // Check that any declared lattice has a built-in fold op.
        for (h, lat) in c.lattice.iter().enumerate() {
            if let Some(l) = lat {
                if rerail_exec::local::LatticeOp::from_name(&l.name).is_none() {
                    return Err(Unfit::Unbuilt { rule: h, names: format!("lattice:{}", l.name) });
                }
            }
        }
        if !self.allow_generic {
            for rp in c.planned {
                let Some(wp) = c.orders.writers.get(rp.writer) else {
                    return Err(Unfit::Unbuilt { rule: rp.rule, names: "no writer plan".to_owned() });
                };
                let is_lattice = c.lattice.get(rp.head).and_then(Option::as_ref).is_some();
                let signed = sign_rule(rp, wp, is_lattice)?;
                if !signed.built {
                    return Err(Unfit::Unbuilt { rule: rp.rule, names: signed.names.join(",") });
                }
            }
        }
        if !self.execute {
            return Ok(Box::new(PreparedDecline));
        }
        if let Some(why) = c.unsupported {
            return Err(Unfit::Unbuilt { rule: 0, names: why.to_owned() });
        }
        let name = c.heads.first().map_or("cone", |h| h.name.as_str());
        let plan = Arc::new(ConePlan::from_comp_plan(name, c)?);
        for pipe in &plan.pipelines {
            for op in &pipe.ops {
                if let rerail_exec::pipeline::OpPlan::Func { name, .. } = op
                    && !rerail_exec::plan_at::catalogue::node_read(name)
                    && !rerail_exec::plan_at::catalogue::has_func(name)
                {
                    return Err(Unfit::Unbuilt { rule: pipe.rule, names: format!("func:{name}") });
                }
            }
        }
        let state = runner::ConeState::new(&plan);
        Ok(Box::new(PreparedCone {
            plan,
            state,
            jit: Arc::clone(&self.jit),
            gpu_fraction: self.gpu_fraction,
            auto_hybrid: self.auto_hybrid,
            honor_work_floor: self.honor_work_floor,
            ukl_cache: Arc::clone(&self.ukl_cache),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeSet, VecDeque};
    use std::path::PathBuf;

    /// Requirement §1 (cargo-tree invariant): `rerail-class-exec` and every workspace crate it transitively depends
    /// on must NEVER depend on `rerail-setfix`.
    #[test]
    fn class_exec_never_reaches_rerail_setfix() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let mut seen = BTreeSet::new();
        let mut queue = VecDeque::new();
        queue.push_back(root.canonicalize().expect("manifest dir"));
        while let Some(dir) = queue.pop_front() {
            if !seen.insert(dir.clone()) {
                continue;
            }
            let toml = std::fs::read_to_string(dir.join("Cargo.toml")).expect("read Cargo.toml");
            let mut in_dev = false;
            for line in toml.lines() {
                let t = line.trim();
                if t.starts_with('[') {
                    in_dev = t.contains("dev-dependencies");
                    continue;
                }
                if in_dev || t.starts_with('#') {
                    continue;
                }
                if t.starts_with("rerail-setfix") {
                    panic!("crate {} depends on rerail-setfix: {t}", dir.display());
                }
                if let Some(idx) = t.find("path = \"") {
                    let rest = &t[idx + 8..];
                    if let Some(end) = rest.find('"') {
                        let dep_dir = dir.join(&rest[..end]);
                        if let Ok(canon) = dep_dir.canonicalize() {
                            if canon.join("Cargo.toml").exists() {
                                queue.push_back(canon);
                            }
                        }
                    }
                }
            }
        }
        assert!(seen.len() >= 5, "walked transitive workspace crates ({})", seen.len());
    }

    #[test]
    fn prepare_signs_built_chain_and_declines_in_s4d6c() {
        use rerail_blocks::block::{Block, kind};
        use rerail_blocks::relation::{Relation, RelationW, Spec as RelSpec};
        use rerail_blocks::rows::RowsW;
        use rerail_exec::orders::Lying;
        use rerail_exec::plan_at::{ColumnSketch, InputAt, KeptOrder, Part, PlanAt, ReadFacts, Switches, ViewAt, lying_of, plan_component};
        use rerail_exec::spec::{Arg, ComponentSpec, Est, HeadTok, JoinItem, Line as SLine, Source, Start as SStart, Tok};
        use std::collections::HashMap;

        struct MemPlan<'b> {
            block: &'b Block,
            rels: HashMap<String, &'b Relation>,
        }
        impl<'b> MemPlan<'b> {
            fn add_rel(&mut self, name: &str, rows: &[[i64; 2]]) {
                let spec = RelSpec { widths: vec![8, 8], sort: None, indexes: Vec::new(), min_log: rerail_blocks::rows::MIN_LOG };
                let r = Relation::try_create(self.block, &spec, None).expect("rel");
                let n = rows.len() as u32;
                assert!(r.rows.try_reserve(self.block, u64::from(n)));
                unsafe {
                    r.rows.claim_reserved(n);
                    for (i, row) in rows.iter().enumerate() {
                        r.rows.put(i as u32, 0, row[0]);
                        r.rows.put(i as u32, 1, row[1]);
                    }
                    assert!(r.try_set_known(self.block, &[(0, n, &[0, 1])]));
                }
                self.rels.insert(name.to_owned(), r);
            }
        }
        impl PlanAt for MemPlan<'_> {
            fn relation(&self, s: &Source) -> Option<Vec<Part<'_>>> {
                let Source::Native(n) = s else { return None };
                Some(vec![Part::whole(self.rels.get(n)?)])
            }
            fn view(&self, _: &Source) -> Option<ViewAt> { None }
            fn lying(&self, s: &Source) -> Option<Lying> { Some(lying_of(&self.relation(s)?)) }
            fn dead(&self, _: &Source) -> bool { false }
            fn sketch(&self, _: &Source, _: usize) -> Option<ColumnSketch> { None }
            fn atom(&mut self, _: &str) -> i64 { 0 }
            fn text(&self, _: i64) -> String { String::new() }
            fn is_text(&self, _: i64, _: &str) -> bool { false }
            fn one_row(&self, _: &Source, _: &[usize]) -> bool { false }
            fn input(&self, s: &Source) -> Option<InputAt> {
                let Source::Native(n) = s else { return None };
                let _ = self.rels.get(n)?;
                Some(InputAt { name: Some(n.clone()), k: 2, base: true })
            }
            fn read_facts(&self, s: &Source, _: &[usize]) -> Option<ReadFacts> {
                let Source::Native(n) = s else { return None };
                let r = self.rels.get(n)?;
                Some(ReadFacts { distinct: r.rows.len().max(1) as f64, produced: false })
            }
            fn kept(&self, _: &Source) -> Vec<KeptOrder> { Vec::new() }
            fn recorded(&self, _: &str, _: usize, _: &[usize]) -> Option<rerail_exec::orders::Seen> { None }
            fn device_fn(&self, _: &str) -> Option<rerail_exec::rule::DeviceFn> { None }
            fn device_text(&self, _: &str) -> bool { false }
            fn switches(&self) -> Switches {
                Switches { row_programs: true, view_tests: true, keyed: true, latest: true, by_value: false }
            }
        }

        struct DummyRun(std::sync::Arc<rerail_exec::Counts>);
        impl RunAt for DummyRun {
            fn held(&mut self, _: &Source) -> Result<std::sync::Arc<rerail_exec::plan_at::held::HeldRel>, String> { Err("unused".into()) }
            fn atom(&mut self, _: &str) -> i64 { 0 }
            fn text(&self, _: i64) -> String { String::new() }
            fn publish_exit(&mut self, _: usize, _: rerail_exec::plan_at::held::HeldRel) -> anyhow::Result<()> { Ok(()) }
            fn observe(&mut self, _: rerail_exec::ReadSeen) {}
            fn count(&self) -> std::sync::Arc<rerail_exec::Counts> { std::sync::Arc::clone(&self.0) }
        }

        let block = Block::anon(kind::FACTS, 16 << 20).with_free_list();
        let mut at = MemPlan { block: &block, rels: HashMap::new() };
        at.add_rel("a", &[[1, 10], [2, 20]]);
        at.add_rel("b", &[[10, 100], [20, 200]]);
        let join = rerail_exec::spec::JoinSpec {
            items: vec![
                JoinItem::Atom { neg: false, src: Source::Native("a".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                JoinItem::Atom { neg: false, src: Source::Native("b".into()), args: vec![Arg::Tok(Tok::Slot(1)), Arg::Tok(Tok::Slot(2))] },
                JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(2))]),
            ],
            from: rerail_blocks::vector::Vector::new(),
            plan_steps: 0,
        };
        let cs = ComponentSpec {
            name: "c_sig".into(),
            lines: vec![
                SLine::Rel { name: "out".into(), types: "ii".into(), start: SStart::Empty },
                SLine::Seed { head: 0, join: join.encode(), est: Est(rerail_blocks::vector![2.0]) },
            ],
        };
        let planned = plan_component(&cs.encode(), &mut at, CLASS_LIMITS).expect("plan_component");
        let cp = planned.as_comp_plan();

        let signed = sign_rule(&cp.planned[0], &cp.orders.writers[0], false).expect("signed");
        for name in &signed.names {
            rerail_join_gen::check(name).unwrap_or_else(|e| panic!("join_gen::check({name}): {e}"));
        }
        assert_eq!(signed.names, vec!["Scan<OneRun>", "Probe<Search<KeyLed>>"]);
        assert!(signed.built, "Scan<OneRun>, Probe<Search<KeyLed>> is in BUILT");

        let exec = ClassExecutor::declining();
        let mut prep = exec.prepare(&cp).expect("prepare succeeds for built chain");
        let mut run = DummyRun(std::sync::Arc::new(rerail_exec::Counts::default()));
        assert!(matches!(prep.run(&mut run).expect("run"), Ran::Declined));
    }
}
