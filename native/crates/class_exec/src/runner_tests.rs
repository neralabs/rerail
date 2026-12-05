//! Unit tests for `runner::run_cone` and `ClassExecutor::executing`:
//! - S5: non-recursive joins, filters, semi/anti, ByValue/Group/KeyLed/RunsKeyLed/Ranged forms
//! - Cones: zero-materialization `HeadRole::Streamed`, `HeadRole::Local` diamond, `HeadRole::Exit` publishing
//! - JIT compatibility: step-level `StepJitFn` and whole-cone `ConeJitFn` via `JitRegistry`
//! - S6: recursive transitive closure with cycles and cone-local internal recursion
//! - S7: aggregates (`count`, `sum`, `min`, `max`), text ops (`cat`, `split`, `func`, `text_test`), and `HeldView`

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use rerail_blocks::vector::Vector;
use rerail_exec::orders::Lying;
use rerail_exec::pipeline::{
    ConeJitFn, ConePlan, FlatChunk, JitRegistry, LIVE_WORDS, NoJit, StepJitFn,
};
use rerail_exec::plan_at::held::{HeldRel, HeldView};
use rerail_exec::plan_at::{
    ColumnSketch, InputAt, KeptOrder, Part, PlanAt, ReadFacts, Switches, ViewAt, plan_component,
    plan_component_with_roles,
};
use rerail_exec::spec::{
    Arg, ComponentSpec, Est, Extreme, HeadTok, JoinItem, JoinSpec, Line as SLine, Source, Start as SStart, Tok,
};
use rerail_exec::{Counts, Executor, HeadRole, Ran, ReadSeen, RunAt};
use rerail_logic_core::code_rule_dsl::facts::rows::{Life, Rows};
use rerail_logic_core::code_rule_dsl::facts::vtab;

use crate::{CLASS_LIMITS, ClassExecutor, runner};

/// In-memory `PlanAt` + `RunAt` test harness over real `facts_base::Rows` blocks (zero setfix).
struct TestRun {
    rels: HashMap<String, Arc<HeldRel>>,
    exits: HashMap<String, HeldRel>,
    atoms: Vec<String>,
    counts: Arc<Counts>,
    observed: Vec<(String, u64, u64)>,
}

impl TestRun {
    fn new() -> Self {
        TestRun {
            rels: HashMap::new(),
            exits: HashMap::new(),
            atoms: Vec::new(),
            counts: Arc::new(Counts::default()),
            observed: Vec::new(),
        }
    }

    fn intern(&mut self, s: &str) -> i64 {
        if let Some(i) = self.atoms.iter().position(|a| a == s) {
            return i as i64;
        }
        self.atoms.push(s.to_owned());
        (self.atoms.len() - 1) as i64
    }

    /// Adds a relation stored in `facts_base::Rows` with recorded `lying` runs (optionally building a `NODE_ROWS`
    /// by-value index or block hash index in its block!).
    fn add_rel(&mut self, name: &str, k: usize, rows_in: &[&[i64]], lying: Vec<(u32, u32, Vec<usize>)>, base: bool) -> Arc<HeldRel> {
        let mut r = Rows::living(k, Life::Run);
        let flat: Vec<i64> = rows_in.iter().flat_map(|row| row.iter().copied()).collect();
        if !flat.is_empty() {
            r.extend_from_slice(&flat);
        }
        let n = rows_in.len();
        let frozen = r.freeze(n);
        let held = Arc::new(HeldRel {
            name: Some(name.to_owned()),
            k,
            base,
            types: vec![b'i'; k],
            rows: frozen,
            n,
            ndead: 0,
            dead: Vector::new(),
            lying,
            kept: Vec::new(),
            sketches: Vec::new(),
            view: None,
            keyed: None,
            from: None,
            start: None,
        });
        self.rels.insert(name.to_owned(), Arc::clone(&held));
        held
    }

    fn exit_rows(&self, name: &str) -> BTreeSet<Vec<i64>> {
        let rel = self.exits.get(name).unwrap_or_else(|| panic!("missing exit {name}"));
        let mut out = BTreeSet::new();
        for id in 0..rel.n as u32 {
            if rel.ndead > 0 && rel.dead.get((id as usize) >> 6).is_some_and(|&w| (w >> (id & 63)) & 1 != 0) {
                continue;
            }
            let row: Vec<i64> = (0..rel.k).map(|c| rel.rows.get(id, c)).collect();
            out.insert(row);
        }
        out
    }
}

impl PlanAt for TestRun {
    fn relation(&self, s: &Source) -> Option<Vec<Part<'_>>> {
        let Source::Native(n) = s else { return None };
        let r = self.rels.get(n)?;
        if r.view.is_some() {
            return None;
        }
        Some(r.rows.parts().map(|p| Part { rel: p.rel(), skip: p.skip(), len: p.len() }).collect())
    }
    fn view(&self, s: &Source) -> Option<ViewAt> {
        let Source::Native(n) = s else { return None };
        let r = self.rels.get(n)?;
        let v = r.view.as_ref()?;
        Some(ViewAt { src: Arc::clone(&v.src), cols: v.cols.to_vec(), eqs: v.eqs.clone(), ids: v.ids.is_some(), dead: r.ndead > 0, keyed: r.keyed })
    }
    fn lying(&self, s: &Source) -> Option<Lying> {
        let Source::Native(n) = s else { return None };
        let r = self.rels.get(n)?;
        Some(r.lying())
    }
    fn dead(&self, s: &Source) -> bool {
        let Source::Native(n) = s else { return false };
        self.rels.get(n).is_some_and(|r| r.ndead > 0)
    }
    fn sketch(&self, _: &Source, _: usize) -> Option<ColumnSketch> { None }
    fn atom(&mut self, x: &str) -> i64 { self.intern(x) }
    fn text(&self, c: i64) -> String { self.atoms.get(c as usize).cloned().unwrap_or_default() }
    fn is_text(&self, c: i64, x: &str) -> bool { self.atoms.get(c as usize).is_some_and(|a| a == x) }
    fn one_row(&self, _: &Source, _: &[usize]) -> bool { false }
    fn input(&self, s: &Source) -> Option<InputAt> {
        let Source::Native(n) = s else { return None };
        let r = self.rels.get(n)?;
        Some(InputAt { name: r.name.clone(), k: r.k, base: r.base })
    }
    fn read_facts(&self, s: &Source, _: &[usize]) -> Option<ReadFacts> {
        let Source::Native(n) = s else { return None };
        let r = self.rels.get(n)?;
        Some(ReadFacts { distinct: r.len().max(1) as f64, produced: !r.base })
    }
    fn kept(&self, _: &Source) -> Vec<KeptOrder> { Vec::new() }
    fn recorded(&self, _: &str, _: usize, _: &[usize]) -> Option<rerail_exec::orders::Seen> { None }
    fn device_fn(&self, _: &str) -> Option<rerail_exec::rule::DeviceFn> { None }
    fn device_text(&self, _: &str) -> bool { false }
    fn switches(&self) -> Switches {
        Switches { row_programs: true, view_tests: true, keyed: true, latest: true, by_value: true }
    }
}

impl RunAt for TestRun {
    fn held(&mut self, s: &Source) -> Result<Arc<HeldRel>, String> {
        let Source::Native(n) = s else { return Err(format!("unsupported source {s:?}")) };
        self.rels.get(n).cloned().ok_or_else(|| format!("missing rel {n}"))
    }
    fn atom(&mut self, x: &str) -> i64 { self.intern(x) }
    fn text(&self, c: i64) -> String { self.atoms.get(c as usize).cloned().unwrap_or_default() }
    fn publish_exit(&mut self, _head: usize, rel: HeldRel) -> anyhow::Result<()> {
        let name = rel.name.clone().expect("named exit");
        self.exits.insert(name, rel);
        Ok(())
    }
    fn observe(&mut self, read: ReadSeen) {
        self.observed.push((read.rel.to_owned(), read.probes, read.found));
    }
    fn count(&self) -> Arc<Counts> {
        Arc::clone(&self.counts)
    }
}

fn jspec(items: Vec<JoinItem>) -> JoinSpec {
    JoinSpec { items, from: Vector::new(), plan_steps: 0 }
}

/// S5: non-recursive join + filter + anti-join + semi-join + map, over KeyLed, multi-run RunsKeyLed, and ByValue!
#[test]
fn s5_non_recursive_join_filter_semi_anti_and_forms() {
    let mut run = TestRun::new();
    // a(x, y): sorted on [0, 1]
    run.add_rel("a", 2, &[&[1, 10], &[2, 20], &[3, 30], &[4, 40]], vec![(0, 4, vec![0, 1])], true);
    // b(y, z): two recorded runs (Runs<KeyLed>!)
    run.add_rel("b", 2, &[&[10, 100], &[30, 300], &[20, 200], &[40, 400]], vec![(0, 2, vec![0, 1]), (2, 4, vec![0, 1])], true);
    // banned(x): by-value index built in block!
    let banned = run.add_rel("banned", 1, &[&[3]], vec![(0, 1, vec![0])], true);
    let _ = banned.rows.in_one_block_unlinked().unwrap().own_node_rows(0);
    // allowed(z): semi-join filter
    run.add_rel("allowed", 1, &[&[100], &[200], &[300]], vec![(0, 3, vec![0])], false);

    // out(x, z) :- a(x, y), b(y, z), !banned(x), allowed(z), x < 4.
    let join = jspec(vec![
        JoinItem::Atom { neg: false, src: Source::Native("a".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
        JoinItem::Atom { neg: false, src: Source::Native("b".into()), args: vec![Arg::Tok(Tok::Slot(1)), Arg::Tok(Tok::Slot(2))] },
        JoinItem::Atom { neg: true, src: Source::Native("banned".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
        JoinItem::Atom { neg: false, src: Source::Native("allowed".into()), args: vec![Arg::Tok(Tok::Slot(2))] },
        JoinItem::Lt { a: Tok::Slot(0), b: Tok::Int(4), or_eq: false },
        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(2))]),
    ]);
    let cs = ComponentSpec {
        name: "s5_join".into(),
        lines: vec![
            SLine::Rel { name: "out".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed { head: 0, join: join.encode(), est: Est(rerail_blocks::vector![4.0]) },
        ],
    };
    let planned = plan_component(&cs.encode(), &mut run, CLASS_LIMITS).expect("plan");
    let exec = ClassExecutor::executing(Arc::new(NoJit));
    let mut prep = exec.prepare(&planned.as_comp_plan()).expect("prepare");
    let ran = prep.run(&mut run).expect("run");
    assert!(matches!(ran, Ran::Done));

    let got = run.exit_rows("out");
    let want: BTreeSet<Vec<i64>> = [vec![1, 100], vec![2, 200]].into_iter().collect();
    assert_eq!(got, want);
    assert!(run.observed.iter().any(|(n, probes, _)| n == "allowed" && *probes > 0), "observed derived probe");
}

/// Cone execution: `mid` is `HeadRole::Streamed` (zero materialization), `shared` is `HeadRole::Local` (diamond read
/// by two rules, never published), and `exit` is `HeadRole::Exit` (published zero-copy).
#[test]
fn cone_streamed_chain_and_local_diamond_publishes_only_exits() {
    let mut run = TestRun::new();
    run.add_rel("raw", 2, &[&[1, 10], &[2, 20], &[3, 30]], vec![(0, 3, vec![0, 1])], true);
    run.add_rel("w", 2, &[&[10, 5], &[20, 6]], vec![(0, 2, vec![0, 1])], true);

    // head 0: mid(x, y) :- raw(x, y).                       [Streamed -> feeds shared]
    // head 1: shared(x, z) :- mid(x, y), w(y, z).           [Local diamond -> read twice by exit]
    // head 2: exit(x, z) :- shared(x, z), z > 5.            [Exit]
    // head 2: exit(x, x) :- shared(x, _).                   [Exit, second consumer of shared!]
    let r0 = jspec(vec![
        JoinItem::Atom { neg: false, src: Source::Native("raw".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
    ]);
    let r1 = jspec(vec![
        JoinItem::Atom { neg: false, src: Source::Full(0), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
        JoinItem::Atom { neg: false, src: Source::Native("w".into()), args: vec![Arg::Tok(Tok::Slot(1)), Arg::Tok(Tok::Slot(2))] },
        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(2))]),
    ]);
    let r2 = jspec(vec![
        JoinItem::Atom { neg: false, src: Source::Full(1), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
        JoinItem::Lt { a: Tok::Int(5), b: Tok::Slot(1), or_eq: false },
        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
    ]);
    let r3 = jspec(vec![
        JoinItem::Atom { neg: false, src: Source::Full(1), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Wild)] },
        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(0))]),
    ]);
    let cs = ComponentSpec {
        name: "cone_diamond".into(),
        lines: vec![
            SLine::Rel { name: "mid".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Rel { name: "shared".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Rel { name: "exit".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed { head: 0, join: r0.encode(), est: Est(rerail_blocks::vector![3.0]) },
            SLine::Seed { head: 1, join: r1.encode(), est: Est(rerail_blocks::vector![2.0]) },
            SLine::Seed { head: 2, join: r2.encode(), est: Est(rerail_blocks::vector![2.0]) },
            SLine::Seed { head: 2, join: r3.encode(), est: Est(rerail_blocks::vector![2.0]) },
        ],
    };
    let roles = [HeadRole::Streamed, HeadRole::Local, HeadRole::Exit];
    let planned = plan_component_with_roles(&cs.encode(), &mut run, CLASS_LIMITS, Some(&roles)).expect("plan");
    let exec = ClassExecutor::executing(Arc::new(NoJit));
    let mut prep = exec.prepare(&planned.as_comp_plan()).expect("prepare");
    assert!(matches!(prep.run(&mut run).expect("run"), Ran::Done));

    assert!(!run.exits.contains_key("mid"), "Streamed head is never published");
    assert!(!run.exits.contains_key("shared"), "Local diamond head is never published");
    // shared = {(1, 5), (2, 6)} -> exit = {(2, 6), (1, 1), (2, 2)}
    let want: BTreeSet<Vec<i64>> = [vec![1, 1], vec![2, 2], vec![2, 6]].into_iter().collect();
    assert_eq!(run.exit_rows("exit"), want);
}

/// JIT compatibility: both step-level (`StepJitFn`) and whole-cone (`ConeJitFn`) kernels execute via `JitRegistry`.
#[test]
fn jit_step_and_whole_cone_kernels_dispatch_cleanly() {
    static STEP_HITS: AtomicUsize = AtomicUsize::new(0);
    static CONE_HITS: AtomicUsize = AtomicUsize::new(0);

    unsafe extern "C" fn jit_step_lt(_ctx: *mut u8, chunk: *mut FlatChunk) -> u32 {
        STEP_HITS.fetch_add(1, Ordering::Relaxed);
        let c = unsafe { &mut *chunk };
        let mut kept = 0u32;
        for wi in 0..LIVE_WORDS {
            let mut m = c.live[wi];
            let mut out = 0u64;
            let base = wi * 64;
            while m != 0 {
                let b = m.trailing_zeros() as usize;
                m &= m - 1;
                if c.get(0, base + b) < 3 {
                    out |= 1u64 << b;
                    kept += 1;
                }
            }
            c.live[wi] = out;
        }
        kept
    }

    unsafe extern "C" fn jit_whole_cone(ctx_ptr: *mut u8) -> i32 {
        CONE_HITS.fetch_add(1, Ordering::Relaxed);
        let ctx = unsafe { &mut *(ctx_ptr.cast::<runner::ConeRuntimeCtx<'_, TestRun>>()) };
        let loc = ctx.locals.get_mut(0).expect("exit head");
        loc.push_unique(&[42, 99]);
        0
    }

    struct StepJit {
        target_step: u64,
    }
    impl JitRegistry for StepJit {
        fn step_kernel(&self, step_digest: u64) -> Option<(StepJitFn, *mut u8)> {
            (step_digest == self.target_step).then_some((jit_step_lt, std::ptr::null_mut()))
        }
    }

    struct ConeJit {
        target_cone: u64,
    }
    impl JitRegistry for ConeJit {
        fn cone_kernel(&self, cone_digest: u64) -> Option<(ConeJitFn, *mut u8)> {
            (cone_digest == self.target_cone).then_some((jit_whole_cone, std::ptr::null_mut()))
        }
    }

    let mut run = TestRun::new();
    run.add_rel("nums", 2, &[&[1, 10], &[2, 20], &[3, 30], &[4, 40]], vec![(0, 4, vec![0, 1])], true);
    let join = jspec(vec![
        JoinItem::Atom { neg: false, src: Source::Native("nums".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
        JoinItem::Lt { a: Tok::Slot(0), b: Tok::Int(3), or_eq: false },
        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
    ]);
    let cs = ComponentSpec {
        name: "jit_test".into(),
        lines: vec![
            SLine::Rel { name: "out".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed { head: 0, join: join.encode(), est: Est(rerail_blocks::vector![4.0]) },
        ],
    };
    let planned = plan_component(&cs.encode(), &mut run, CLASS_LIMITS).expect("plan");
    let cone = ConePlan::from_comp_plan("jit_test", &planned.as_comp_plan()).expect("cone");

    // 1. Step-level JIT on the `Lt` op (step 1).
    let lt_digest = cone.pipelines[0].step_digests[1];
    runner::run_cone(&cone, &mut run, &StepJit { target_step: lt_digest }).expect("step jit run");
    assert_eq!(STEP_HITS.load(Ordering::Relaxed), 1);
    assert_eq!(run.exit_rows("out"), [vec![1, 10], vec![2, 20]].into_iter().collect());

    // 2. Whole-cone JIT keyed by `cone.digest`.
    run.exits.clear();
    runner::run_cone(&cone, &mut run, &ConeJit { target_cone: cone.digest }).expect("cone jit run");
    assert_eq!(CONE_HITS.load(Ordering::Relaxed), 1);
    assert_eq!(run.exit_rows("out"), [vec![42, 99]].into_iter().collect());
}

/// S6: recursive transitive closure with a cycle, using semi-naive `lo..hi` delta ranges (no delta tables).
#[test]
fn s6_recursive_transitive_closure_with_cycle() {
    let mut run = TestRun::new();
    // Graph: 1->2->3->1 (cycle) and 3->4
    run.add_rel("edge", 2, &[&[1, 2], &[2, 3], &[3, 1], &[3, 4]], vec![(0, 4, vec![0, 1])], true);

    let seed = jspec(vec![
        JoinItem::Atom { neg: false, src: Source::Native("edge".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
    ]);
    let step = jspec(vec![
        JoinItem::Atom { neg: false, src: Source::Delta(0), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
        JoinItem::Atom { neg: false, src: Source::Native("edge".into()), args: vec![Arg::Tok(Tok::Slot(1)), Arg::Tok(Tok::Slot(2))] },
        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(2))]),
    ]);
    let cs = ComponentSpec {
        name: "s6_tc".into(),
        lines: vec![
            SLine::Rel { name: "reach".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed { head: 0, join: seed.encode(), est: Est(rerail_blocks::vector![4.0]) },
            SLine::Join { head: 0, delta: 0, join: step.encode(), whole: None, est: Est(rerail_blocks::vector![8.0]) },
        ],
    };
    let planned = plan_component(&cs.encode(), &mut run, CLASS_LIMITS).expect("plan");
    let exec = ClassExecutor::executing(Arc::new(NoJit));
    let mut prep = exec.prepare(&planned.as_comp_plan()).expect("prepare");
    assert!(matches!(prep.run(&mut run).expect("run"), Ran::Done));

    let mut want = BTreeSet::new();
    for s in [1, 2, 3] {
        for t in [1, 2, 3, 4] {
            want.insert(vec![s, t]);
        }
    }
    assert_eq!(run.exit_rows("reach"), want);
}

/// S7: aggregates (`count`, `max`), text ops (`Cat`, `Split`, `Func`), and `HeldView` scan/probe.
#[test]
fn s7_aggregates_text_ops_and_held_view() {
    struct MemSource(Vec<[i64; 2]>);
    impl vtab::Source for MemSource {
        fn columns(&self) -> Vec<String> { vec!["k".into(), "v".into()] }
        fn len(&self) -> usize { self.0.len() }
        fn value(&self, row: usize, column: usize) -> i64 { self.0[row][column] }
        fn indexed(&self, _column: usize) -> bool { false }
        fn lookup(&self, _column: usize, _values: &[i64]) -> Option<Vector<usize>> { None }
        fn estimated_matches(&self, _column: usize, _batch: bool) -> usize { self.0.len() }
        fn laid(&self) -> rerail_blocks::order::Laid { rerail_blocks::order::Laid::no_rows() }
    }

    let mut run = TestRun::new();
    let foo = run.intern("foo");
    let bar = run.intern("bar");
    let foobar = run.intern("foo.bar");

    // HeldView over MemSource: (foo, 10), (foo, 25), (bar, 7)
    let src: Arc<dyn vtab::Source> = Arc::new(MemSource(vec![[foo, 10], [foo, 25], [bar, 7]]));
    let view = Arc::new(HeldView::new(src, rerail_blocks::vector![0, 1], None, Vec::new(), Some(Arc::from("items"))));
    run.rels.insert(
        "items".into(),
        Arc::new(HeldRel {
            name: Some("items".into()),
            k: 2,
            base: true,
            types: vec![b'i', b'i'],
            rows: Rows::living(2, Life::Run),
            n: 0,
            ndead: 0,
            dead: Vector::new(),
            lying: Vec::new(),
            kept: Vec::new(),
            sketches: Vec::new(),
            view: Some(view),
            keyed: None,
            from: None,
            start: None,
        }),
    );
    run.add_rel("keys", 2, &[&[foo, bar]], vec![(0, 1, vec![0, 1])], true);

    // out(cat(a, b), max_v) :- keys(a, b), max_v = max(items(a, _)[1]).
    let join = jspec(vec![
        JoinItem::Atom { neg: false, src: Source::Native("keys".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
        JoinItem::Cat { out: Tok::Slot(2), a: Tok::Slot(0), b: Tok::Slot(1) },
        JoinItem::Extreme {
            op: Extreme::Max,
            src: Source::Native("items".into()),
            args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Wild)],
            col: 1,
            out: Tok::Slot(3),
            bound: None,
        },
        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(2)), HeadTok::Tok(Tok::Slot(3))]),
    ]);
    let cs = ComponentSpec {
        name: "s7_agg_text_view".into(),
        lines: vec![
            SLine::Rel { name: "out".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed { head: 0, join: join.encode(), est: Est(rerail_blocks::vector![2.0]) },
        ],
    };
    let planned = plan_component(&cs.encode(), &mut run, CLASS_LIMITS).expect("plan");
    let exec = ClassExecutor::executing(Arc::new(NoJit));
    let mut prep = exec.prepare(&planned.as_comp_plan()).expect("prepare");
    assert!(matches!(prep.run(&mut run).expect("run"), Ran::Done));

    assert_eq!(run.exit_rows("out"), [vec![foobar, 25]].into_iter().collect());
}

/// S8a: recursive `min` lattice (shortest path over weighted graph with a cycle) converges with superseded rows dead.
#[test]
fn s8_lattice_min_shortest_path_with_cycle() {
    let mut run = TestRun::new();
    // Weighted edges: (1->2, 10), (1->3, 2), (3->2, 3), (2->1, 1) (cycle!)
    run.add_rel("wedge", 3, &[&[1, 2, 10], &[1, 3, 2], &[3, 2, 3], &[2, 1, 1]], vec![(0, 4, vec![0, 1, 2])], true);
    run.add_rel("start", 2, &[&[1, 0]], vec![(0, 1, vec![0, 1])], true);

    // dist(x, d) [lattice min, keys=1]:
    //   dist(x, d) :- start(x, d).
    //   dist(y, d2) :- delta(dist)(x, d), wedge(x, y, w), d2 = add(d, w).
    let seed = jspec(vec![
        JoinItem::Atom { neg: false, src: Source::Native("start".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
    ]);
    let step = jspec(vec![
        JoinItem::Atom { neg: false, src: Source::Delta(0), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
        JoinItem::Atom { neg: false, src: Source::Native("wedge".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(2)), Arg::Tok(Tok::Slot(3))] },
        JoinItem::Func { name: "rr_add".into(), out: Tok::Slot(4), args: vec![Tok::Slot(1), Tok::Slot(3)] },
        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(2)), HeadTok::Tok(Tok::Slot(4))]),
    ]);
    let cs = ComponentSpec {
        name: "s8_lattice".into(),
        lines: vec![
            SLine::Rel { name: "dist".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Lattice { rel: 0, keys: 1, name: "min".into(), widen: None },
            SLine::Seed { head: 0, join: seed.encode(), est: Est(rerail_blocks::vector![1.0]) },
            SLine::Join { head: 0, delta: 0, join: step.encode(), whole: None, est: Est(rerail_blocks::vector![4.0]) },
        ],
    };
    let planned = plan_component(&cs.encode(), &mut run, CLASS_LIMITS).expect("plan");
    let exec = ClassExecutor::executing(Arc::new(NoJit));
    let mut prep = exec.prepare(&planned.as_comp_plan()).expect("prepare");
    assert!(matches!(prep.run(&mut run).expect("run"), Ran::Done));

    // Optimal distances from node 1: (1, 0), (3, 2), (2, 5) — (2, 10) was superseded by (2, 5)!
    let want: BTreeSet<Vec<i64>> = [vec![1, 0], vec![2, 5], vec![3, 2]].into_iter().collect();
    assert_eq!(run.exit_rows("dist"), want);
}

/// S8b: gated negation waits for `quiet` recursion to converge, copies `src` to `done`, then runs `after`.
#[test]
fn s8_gated_negation_fires_after_quiet_converges() {
    let mut run = TestRun::new();
    run.add_rel("nodes", 1, &[&[1], &[2], &[3], &[4]], vec![(0, 4, vec![0])], true);
    run.add_rel("edge", 2, &[&[1, 2], &[2, 3]], vec![(0, 2, vec![0, 1])], true);
    run.add_rel("root", 1, &[&[1]], vec![(0, 1, vec![0])], true);

    // head 0: seen(x) :- root(x). ; seen(y) :- delta(seen)(x), edge(x, y).
    // head 1: gate_done(x) [filled from head 0 when head 0 is quiet!]
    // head 2: unreached(x) :- nodes(x), !seen(x) [gated by gate.after = [2]]
    let r_seed = jspec(vec![
        JoinItem::Atom { neg: false, src: Source::Native("root".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0))]),
    ]);
    let r_step = jspec(vec![
        JoinItem::Atom { neg: false, src: Source::Delta(0), args: vec![Arg::Tok(Tok::Slot(0))] },
        JoinItem::Atom { neg: false, src: Source::Native("edge".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(1))]),
    ]);
    let r_after = jspec(vec![
        JoinItem::Atom { neg: false, src: Source::Native("nodes".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
        JoinItem::Atom { neg: true, src: Source::Full(1), args: vec![Arg::Tok(Tok::Slot(0))] },
        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0))]),
    ]);
    let cs = ComponentSpec {
        name: "s8_gate".into(),
        lines: vec![
            SLine::Rel { name: "seen".into(), types: "i".into(), start: SStart::Empty },
            SLine::Rel { name: "gate_done".into(), types: "i".into(), start: SStart::Empty },
            SLine::Rel { name: "unreached".into(), types: "i".into(), start: SStart::Empty },
            SLine::Gate { done: 1, src: Some(0), quiet: rerail_blocks::vector![0], after: rerail_blocks::vector![2] },
            SLine::Seed { head: 0, join: r_seed.encode(), est: Est(rerail_blocks::vector![1.0]) },
            SLine::Join { head: 0, delta: 0, join: r_step.encode(), whole: None, est: Est(rerail_blocks::vector![3.0]) },
            SLine::Seed { head: 2, join: r_after.encode(), est: Est(rerail_blocks::vector![1.0]) },
        ],
    };
    let planned = plan_component(&cs.encode(), &mut run, CLASS_LIMITS).expect("plan");
    let exec = ClassExecutor::executing(Arc::new(NoJit));
    let mut prep = exec.prepare(&planned.as_comp_plan()).expect("prepare");
    assert!(matches!(prep.run(&mut run).expect("run"), Ran::Done));

    assert_eq!(run.exit_rows("unreached"), [vec![4]].into_iter().collect());
}

/// S8c: request relation suspends with `Ran::Asking(tickets)` and resumes cleanly to `Ran::Done`.
#[test]
fn s8_request_suspends_with_asking_and_resumes() {
    struct ReqRun {
        inner: TestRun,
        posted: Vec<Vec<i64>>,
    }
    impl RunAt for ReqRun {
        fn held(&mut self, s: &Source) -> Result<Arc<HeldRel>, String> { self.inner.held(s) }
        fn atom(&mut self, x: &str) -> i64 { RunAt::atom(&mut self.inner, x) }
        fn text(&self, c: i64) -> String { RunAt::text(&self.inner, c) }
        fn publish_exit(&mut self, head: usize, rel: HeldRel) -> anyhow::Result<()> { self.inner.publish_exit(head, rel) }
        fn post_requests(&mut self, _rel: usize, rows: &rerail_exec::local::LocalRel) -> anyhow::Result<Vector<u64>> {
            let mut tickets = Vector::new();
            for id in 0..rows.len() {
                self.posted.push((0..rows.k).map(|c| rows.get(id, c)).collect());
                tickets.push(100 + u64::from(id));
            }
            Ok(tickets)
        }
        fn observe(&mut self, read: ReadSeen) { self.inner.observe(read) }
        fn count(&self) -> Arc<Counts> { self.inner.count() }
    }

    let mut base = TestRun::new();
    base.add_rel("want", 1, &[&[7], &[8]], vec![(0, 2, vec![0])], true);
    let seed = jspec(vec![
        JoinItem::Atom { neg: false, src: Source::Native("want".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0))]),
    ]);
    let cs = ComponentSpec {
        name: "s8_req".into(),
        lines: vec![
            SLine::Rel { name: "req".into(), types: "i".into(), start: SStart::Empty },
            SLine::Request(0),
            SLine::Seed { head: 0, join: seed.encode(), est: Est(rerail_blocks::vector![2.0]) },
        ],
    };
    let planned = plan_component(&cs.encode(), &mut base, CLASS_LIMITS).expect("plan");
    let exec = ClassExecutor::executing(Arc::new(NoJit));
    let mut prep = exec.prepare(&planned.as_comp_plan()).expect("prepare");
    let mut rrun = ReqRun { inner: base, posted: Vec::new() };

    match prep.run(&mut rrun).expect("first run") {
        Ran::Asking(tickets) => assert_eq!(tickets.as_slice(), &[100, 101]),
        _ => panic!("expected Ran::Asking"),
    }
    assert_eq!(rrun.posted, vec![vec![7], vec![8]]);

    // Resume after answers arrive.
    assert!(matches!(prep.run(&mut rrun).expect("resume"), Ran::Done));
    assert_eq!(rrun.inner.exit_rows("req"), [vec![7], vec![8]].into_iter().collect());
}

/// AOT BUILT fast-path: verifies monomorphic `rerail_join_classes::class::run_site` fires for BUILT shapes
/// (`Scan<OneRun>,Probe<Search<KeyLed>>,Anti<Search<KeyLed>>` and streamed cone producer) and produces exact rows.
#[test]
fn aot_built_fast_path_dispatches_join_anti_and_streamed_cone() {
    let mut run = TestRun::new();
    let mut a_rows = Vec::new();
    let mut b_rows = Vec::new();
    let mut c_rows = Vec::new();
    for i in 0..400i64 {
        a_rows.push(vec![i, i % 50]);
        b_rows.push(vec![i % 50, i * 2]);
        if i % 5 == 0 {
            c_rows.push(vec![i]);
        }
    }
    let a_refs: Vec<&[i64]> = a_rows.iter().map(Vec::as_slice).collect();
    let b_refs: Vec<&[i64]> = b_rows.iter().map(Vec::as_slice).collect();
    let c_refs: Vec<&[i64]> = c_rows.iter().map(Vec::as_slice).collect();
    run.add_rel("a", 2, &a_refs, vec![(0, 400, vec![0, 1])], true);
    run.add_rel("b", 2, &b_refs, vec![], true);
    run.add_rel("c", 1, &c_refs, vec![(0, c_refs.len() as u32, vec![0])], true);

    // Cone: mid(x, z) [Streamed] :- a(x, y), b(y, z), !c(x).
    //       out(x, z) [Exit]     :- mid(x, z), x < z.
    let r_mid = jspec(vec![
        JoinItem::Atom { neg: false, src: Source::Native("a".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
        JoinItem::Atom { neg: false, src: Source::Native("b".into()), args: vec![Arg::Tok(Tok::Slot(1)), Arg::Tok(Tok::Slot(2))] },
        JoinItem::Atom { neg: true, src: Source::Native("c".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(2))]),
    ]);
    let r_out = jspec(vec![
        JoinItem::Atom { neg: false, src: Source::Full(0), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
        JoinItem::Lt { a: Tok::Slot(0), b: Tok::Slot(1), or_eq: false },
        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
    ]);
    let cs = ComponentSpec {
        name: "aot_cone".into(),
        lines: vec![
            SLine::Rel { name: "mid".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Rel { name: "out".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed { head: 0, join: r_mid.encode(), est: Est(rerail_blocks::vector![800.0]) },
            SLine::Seed { head: 1, join: r_out.encode(), est: Est(rerail_blocks::vector![400.0]) },
        ],
    };
    let planned = plan_component_with_roles(
        &cs.encode(),
        &mut run,
        CLASS_LIMITS,
        Some(&[HeadRole::Streamed, HeadRole::Exit]),
    )
    .expect("plan");
    let before = crate::aot::aot_hits();
    let exec = ClassExecutor::executing(Arc::new(NoJit));
    let mut prep = exec.prepare(&planned.as_comp_plan()).expect("prepare");
    assert!(matches!(prep.run(&mut run).expect("run"), Ran::Done));
    let after = crate::aot::aot_hits();
    assert!(after > before, "expected AOT BUILT fast-path to execute (before={before}, after={after})");
    assert!(!run.exits.contains_key("mid"), "Streamed internal head must not be published");

    let mut want: BTreeSet<Vec<i64>> = BTreeSet::new();
    for x in 0..400i64 {
        if x % 5 == 0 {
            continue;
        }
        let y = x % 50;
        for j in (0..400i64).filter(|j| j % 50 == y) {
            let z = j * 2;
            if x < z {
                want.insert(vec![x, z]);
            }
        }
    }
    assert_eq!(run.exit_rows("out"), want);
}

/// Multi-stratum non-specialized cone end-to-end: `ConeGraph::discover` -> `fuse_specs` -> `plan_component_with_roles`
/// -> `ClassExecutor::executing` over a 4-stratum diamond + streamed tail AND a 3-stratum acyclic+recursive+streamed cone.
#[test]
fn fused_multi_stratum_cones_discover_stream_recurse_and_match_per_stratum() {
    use rerail_exec::cones::{ConeGraph, StratumNode, fuse_specs};

    // --- Part A: 4-stratum diamond + streamed tail ---
    // s0: a(x, y)   :- base(x, y), x < 50.          (read by s1 & s2 -> Local)
    // s1: b(x, z)   :- a(x, y), edge(y, z).         (read once as lead by s3 -> Streamed!)
    // s2: c(x)      :- a(x, _), tag(x).             (read by s3 as probe -> Local)
    // s3: out(x, z) :- b(x, z), c(x).               (Exit!)
    let mut run = TestRun::new();
    let mut base_rows = Vec::new();
    let mut edge_rows = Vec::new();
    let mut tag_rows = Vec::new();
    for i in 0..80i64 {
        base_rows.push(vec![i, i % 10]);
        edge_rows.push(vec![i % 10, (i % 10) * 10 + (i / 10)]);
        if i % 3 == 0 {
            tag_rows.push(vec![i]);
        }
    }
    let br: Vec<&[i64]> = base_rows.iter().map(Vec::as_slice).collect();
    let er: Vec<&[i64]> = edge_rows.iter().map(Vec::as_slice).collect();
    let tr: Vec<&[i64]> = tag_rows.iter().map(Vec::as_slice).collect();
    run.add_rel("base", 2, &br, vec![(0, br.len() as u32, vec![0, 1])], true);
    run.add_rel("edge", 2, &er, vec![], true);
    run.add_rel("tag", 1, &tr, vec![(0, tr.len() as u32, vec![0])], true);

    let s0 = ComponentSpec {
        name: "s0".into(),
        lines: vec![
            SLine::Rel { name: "a".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("base".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Lt { a: Tok::Slot(0), b: Tok::Int(50), or_eq: false },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
                ]).encode(),
                est: Est(rerail_blocks::vector![50.0]),
            },
        ],
    };
    let s1 = ComponentSpec {
        name: "s1".into(),
        lines: vec![
            SLine::Rel { name: "b".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("a".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Atom { neg: false, src: Source::Native("edge".into()), args: vec![Arg::Tok(Tok::Slot(1)), Arg::Tok(Tok::Slot(2))] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(2))]),
                ]).encode(),
                est: Est(rerail_blocks::vector![200.0]),
            },
        ],
    };
    let s2 = ComponentSpec {
        name: "s2".into(),
        lines: vec![
            SLine::Rel { name: "c".into(), types: "i".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("a".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Wild)] },
                    JoinItem::Atom { neg: false, src: Source::Native("tag".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0))]),
                ]).encode(),
                est: Est(rerail_blocks::vector![20.0]),
            },
        ],
    };
    let s3 = ComponentSpec {
        name: "s3".into(),
        lines: vec![
            SLine::Rel { name: "out".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("b".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Atom { neg: false, src: Source::Native("c".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
                ]).encode(),
                est: Est(rerail_blocks::vector![100.0]),
            },
        ],
    };

    let nodes = vec![
        StratumNode { id: 0, heads: vec!["a".into()], reads: vec!["base".into()], fusable: true },
        StratumNode { id: 1, heads: vec!["b".into()], reads: vec!["a".into(), "edge".into()], fusable: true },
        StratumNode { id: 2, heads: vec!["c".into()], reads: vec!["a".into(), "tag".into()], fusable: true },
        StratumNode { id: 3, heads: vec!["out".into()], reads: vec!["b".into(), "c".into()], fusable: true },
    ];
    let leaving: BTreeSet<String> = ["out".to_owned()].into_iter().collect();
    let cones = ConeGraph::discover(&nodes, &leaving);
    assert_eq!(cones.len(), 1);
    assert_eq!(cones[0].strata, vec![0, 1, 2, 3]);

    let fused = fuse_specs("diamond4", &[&s0, &s1, &s2, &s3], &leaving).expect("fuse");
    assert_eq!(fused.roles, vec![HeadRole::Local, HeadRole::Streamed, HeadRole::Local, HeadRole::Exit]);

    let planned = plan_component_with_roles(&fused.spec.encode(), &mut run, CLASS_LIMITS, Some(&fused.roles)).expect("plan");
    let exec = ClassExecutor::executing(Arc::new(NoJit));
    let mut prep = exec.prepare(&planned.as_comp_plan()).expect("prepare");
    assert!(matches!(prep.run(&mut run).expect("run"), Ran::Done));

    // Only `out` is published; `a`, `b`, `c` stay internal/streamed!
    assert!(!run.exits.contains_key("a") && !run.exits.contains_key("b") && !run.exits.contains_key("c"));
    let mut want: BTreeSet<Vec<i64>> = BTreeSet::new();
    for x in 0..50i64 {
        if x % 3 != 0 {
            continue;
        }
        let y = x % 10;
        for row in &edge_rows {
            if row[0] == y {
                want.insert(vec![x, row[1]]);
            }
        }
    }
    assert_eq!(run.exit_rows("out"), want);

    // --- Part B: 3-stratum mixed acyclic + recursive + streamed post-stage cone ---
    // r0: seed_n(x) :- tag(x), x < 10.                              (Local)
    // r1: reach(x) :- seed_n(x). ; reach(y) :- delta(reach)(x), g(x, y). (Recursive, Local)
    // r2: big(x)   :- reach(x), x >= 3.                             (Exit, post-recursive Acyclic stage!)
    let mut run2 = TestRun::new();
    run2.add_rel("tag", 1, &[&[0], &[6], &[15]], vec![(0, 3, vec![0])], true);
    run2.add_rel("g", 2, &[&[0, 1], &[1, 3], &[3, 5], &[5, 1], &[6, 9]], vec![(0, 5, vec![0, 1])], true);

    let r0 = ComponentSpec {
        name: "r0".into(),
        lines: vec![
            SLine::Rel { name: "seed_n".into(), types: "i".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("tag".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                    JoinItem::Lt { a: Tok::Slot(0), b: Tok::Int(10), or_eq: false },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0))]),
                ]).encode(),
                est: Est(rerail_blocks::vector![2.0]),
            },
        ],
    };
    let r1 = ComponentSpec {
        name: "r1".into(),
        lines: vec![
            SLine::Rel { name: "reach".into(), types: "i".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("seed_n".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0))]),
                ]).encode(),
                est: Est(rerail_blocks::vector![2.0]),
            },
            SLine::Join {
                head: 0,
                delta: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Delta(0), args: vec![Arg::Tok(Tok::Slot(0))] },
                    JoinItem::Atom { neg: false, src: Source::Native("g".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(1))]),
                ]).encode(),
                whole: None,
                est: Est(rerail_blocks::vector![5.0]),
            },
        ],
    };
    let r2 = ComponentSpec {
        name: "r2".into(),
        lines: vec![
            SLine::Rel { name: "big".into(), types: "i".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("reach".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                    JoinItem::Lt { a: Tok::Int(3), b: Tok::Slot(0), or_eq: true },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0))]),
                ]).encode(),
                est: Est(rerail_blocks::vector![4.0]),
            },
        ],
    };
    let exits2: BTreeSet<String> = ["big".to_owned()].into_iter().collect();
    let fused2 = fuse_specs("mixed_rec_cone", &[&r0, &r1, &r2], &exits2).expect("fuse2");
    let planned2 = plan_component_with_roles(&fused2.spec.encode(), &mut run2, CLASS_LIMITS, Some(&fused2.roles)).expect("plan2");
    let mut prep2 = exec.prepare(&planned2.as_comp_plan()).expect("prepare2");
    assert!(matches!(prep2.run(&mut run2).expect("run2"), Ran::Done));
    assert!(!run2.exits.contains_key("seed_n") && !run2.exits.contains_key("reach"));
    let want2: BTreeSet<Vec<i64>> = [vec![3], vec![5], vec![6], vec![9]].into_iter().collect();
    assert_eq!(run2.exit_rows("big"), want2);
}

/// Release-mode benchmark comparing:
/// 1. Generic chunk runner vs AOT `BUILT` fast-path on a 25k-row 3-way join + anti-join.
/// 2. Per-stratum execution vs Fused multi-stratum cones (`ConeGraph::discover` + `fuse_specs` + `Streamed`/`Local`
///    + AOT `BUILT`) on a 4-stratum chain (30k rows), a 4-stratum diamond (20k rows), and a mixed recursive cone.
/// Run with: `nice -n 19 cargo test -p rerail-class-exec --lib --release bench_aot_vs_generic_and_fused_cones -- --ignored --nocapture`
#[test]
#[ignore]
fn bench_aot_vs_generic_and_fused_cones() {
    use rerail_exec::cones::{ConeGraph, StratumNode, fuse_specs};
    use std::time::Instant;

    fn median_ms(mut samples: Vec<f64>) -> f64 {
        samples.sort_by(|a, b| a.total_cmp(b));
        samples[samples.len() / 2]
    }

    // --- Workload 1: 25,000-row Join + Anti-Join (BUILT shape) ---
    let n1 = 25_000i64;
    let mut a_rows = Vec::with_capacity(n1 as usize);
    let mut b_rows = Vec::with_capacity(n1 as usize);
    let mut c_rows = Vec::new();
    for i in 0..n1 {
        a_rows.push(vec![i, i % 5_000]);
        b_rows.push(vec![i % 5_000, i * 3 + 1]);
        if i % 4 == 0 {
            c_rows.push(vec![i]);
        }
    }
    let ar: Vec<&[i64]> = a_rows.iter().map(Vec::as_slice).collect();
    let br: Vec<&[i64]> = b_rows.iter().map(Vec::as_slice).collect();
    let cr: Vec<&[i64]> = c_rows.iter().map(Vec::as_slice).collect();

    let join1 = jspec(vec![
        JoinItem::Atom { neg: false, src: Source::Native("a".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
        JoinItem::Atom { neg: false, src: Source::Native("b".into()), args: vec![Arg::Tok(Tok::Slot(1)), Arg::Tok(Tok::Slot(2))] },
        JoinItem::Atom { neg: true, src: Source::Native("c".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(2))]),
    ]);
    let cs1 = ComponentSpec {
        name: "w1".into(),
        lines: vec![
            SLine::Rel { name: "out".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed { head: 0, join: join1.encode(), est: Est(rerail_blocks::vector![100_000.0]) },
        ],
    };
    let enc1 = cs1.encode();
    let mut base_run1 = TestRun::new();
    base_run1.add_rel("a", 2, &ar, vec![(0, ar.len() as u32, vec![0, 1])], true);
    base_run1.add_rel("b", 2, &br, vec![], true);
    base_run1.add_rel("c", 1, &cr, vec![(0, cr.len() as u32, vec![0])], true);
    let planned1 = plan_component(&enc1, &mut base_run1, CLASS_LIMITS).expect("plan1");
    let exec = ClassExecutor::executing(Arc::new(NoJit));

    let mut t_gen = Vec::new();
    let mut t_aot = Vec::new();
    let mut gen_n = 0usize;
    let mut aot_n = 0usize;
    for iter in 0..6 {
        // Generic (AOT off)
        crate::aot::set_enabled(false);
        base_run1.exits.clear();
        let mut prep = exec.prepare(&planned1.as_comp_plan()).expect("prep");
        let t0 = Instant::now();
        assert!(matches!(prep.run(&mut base_run1).expect("run"), Ran::Done));
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        gen_n = base_run1.exits["out"].n;
        if iter > 0 {
            t_gen.push(ms);
        }

        // AOT BUILT (AOT on)
        crate::aot::set_enabled(true);
        crate::aot::reset_aot_hits();
        base_run1.exits.clear();
        let mut prep = exec.prepare(&planned1.as_comp_plan()).expect("prep");
        let t0 = Instant::now();
        assert!(matches!(prep.run(&mut base_run1).expect("run"), Ran::Done));
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        aot_n = base_run1.exits["out"].n;
        assert!(crate::aot::aot_hits() > 0, "AOT should fire");
        if iter > 0 {
            t_aot.push(ms);
        }
    }
    assert_eq!(gen_n, aot_n, "W1 parity mismatch");
    let m_gen = median_ms(t_gen);
    let m_aot = median_ms(t_aot);
    println!(
        "[W1 25k 3-way join+anti] rows={gen_n} | generic={m_gen:.2} ms | AOT_BUILT={m_aot:.2} ms | speedup={:.2}x",
        m_gen / m_aot
    );

    // --- Workload 2: 4-stratum chain (30,000 rows, 3 Streamed internals) ---
    // s0: m1(x, y) :- p0(x, y), x < 28000.
    // s1: m2(x, z) :- m1(x, y), p1(y, z).
    // s2: m3(x, z) :- m2(x, z), !bad(x).
    // s3: out(x, z) :- m3(x, z), p2(z, _).
    let n2 = 30_000i64;
    let p0_v: Vec<Vec<i64>> = (0..n2).map(|i| vec![i, i % 10_000]).collect();
    let p1_v: Vec<Vec<i64>> = (0..10_000i64).map(|i| vec![i, (i * 7) % 12_000]).collect();
    let p2_v: Vec<Vec<i64>> = (0..6_000i64).map(|i| vec![i * 2, i]).collect();
    let bad_v: Vec<Vec<i64>> = (0..n2).step_by(3).map(|i| vec![i]).collect();
    let p0_r: Vec<&[i64]> = p0_v.iter().map(Vec::as_slice).collect();
    let p1_r: Vec<&[i64]> = p1_v.iter().map(Vec::as_slice).collect();
    let p2_r: Vec<&[i64]> = p2_v.iter().map(Vec::as_slice).collect();
    let bad_r: Vec<&[i64]> = bad_v.iter().map(Vec::as_slice).collect();

    let s0 = ComponentSpec {
        name: "s0".into(),
        lines: vec![
            SLine::Rel { name: "m1".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("p0".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Lt { a: Tok::Slot(0), b: Tok::Int(28_000), or_eq: false },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
                ]).encode(),
                est: Est(rerail_blocks::vector![28_000.0]),
            },
        ],
    };
    let s1 = ComponentSpec {
        name: "s1".into(),
        lines: vec![
            SLine::Rel { name: "m2".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("m1".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Atom { neg: false, src: Source::Native("p1".into()), args: vec![Arg::Tok(Tok::Slot(1)), Arg::Tok(Tok::Slot(2))] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(2))]),
                ]).encode(),
                est: Est(rerail_blocks::vector![28_000.0]),
            },
        ],
    };
    let s2 = ComponentSpec {
        name: "s2".into(),
        lines: vec![
            SLine::Rel { name: "m3".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("m2".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Atom { neg: true, src: Source::Native("bad".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
                ]).encode(),
                est: Est(rerail_blocks::vector![19_000.0]),
            },
        ],
    };
    let s3 = ComponentSpec {
        name: "s3".into(),
        lines: vec![
            SLine::Rel { name: "out".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("m3".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Atom { neg: false, src: Source::Native("p2".into()), args: vec![Arg::Tok(Tok::Slot(1)), Arg::Tok(Tok::Wild)] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
                ]).encode(),
                est: Est(rerail_blocks::vector![10_000.0]),
            },
        ],
    };

    let enc_strata = [s0.encode(), s1.encode(), s2.encode(), s3.encode()];
    let leaving: BTreeSet<String> = ["out".to_owned()].into_iter().collect();
    let nodes = vec![
        StratumNode { id: 0, heads: vec!["m1".into()], reads: vec!["p0".into()], fusable: true },
        StratumNode { id: 1, heads: vec!["m2".into()], reads: vec!["m1".into(), "p1".into()], fusable: true },
        StratumNode { id: 2, heads: vec!["m3".into()], reads: vec!["m2".into(), "bad".into()], fusable: true },
        StratumNode { id: 3, heads: vec!["out".into()], reads: vec!["m3".into(), "p2".into()], fusable: true },
    ];
    let cones = ConeGraph::discover(&nodes, &leaving);
    assert_eq!(cones.len(), 1);
    let fused = fuse_specs("chain4", &[&s0, &s1, &s2, &s3], &leaving).expect("fuse");
    assert_eq!(fused.roles, vec![HeadRole::Streamed, HeadRole::Streamed, HeadRole::Streamed, HeadRole::Exit]);
    let enc_fused = fused.spec.encode();

    let make_run2 = || {
        let mut r = TestRun::new();
        r.add_rel("p0", 2, &p0_r, vec![(0, p0_r.len() as u32, vec![0, 1])], true);
        r.add_rel("p1", 2, &p1_r, vec![(0, p1_r.len() as u32, vec![0, 1])], true);
        r.add_rel("p2", 2, &p2_r, vec![(0, p2_r.len() as u32, vec![0, 1])], true);
        r.add_rel("bad", 1, &bad_r, vec![(0, bad_r.len() as u32, vec![0])], true);
        r
    };

    let mut t_per = Vec::new();
    let mut t_fused = Vec::new();
    let mut per_rows = BTreeSet::new();
    let mut fused_rows = BTreeSet::new();
    crate::aot::set_enabled(true);
    for iter in 0..6 {
        // Per-stratum execution (materializing m1, m2, m3 between strata)
        let mut r = make_run2();
        let t0 = Instant::now();
        for (si, es) in enc_strata.iter().enumerate() {
            let p = plan_component(es, &mut r, CLASS_LIMITS).expect("plan s");
            let mut prep = exec.prepare(&p.as_comp_plan()).expect("prep s");
            assert!(matches!(prep.run(&mut r).expect("run s"), Ran::Done));
            // Expose published exit as input for next stratum (matching planner's Held::publish_derived).
            let name = ["m1", "m2", "m3", "out"][si];
            if si < 3 {
                let held = Arc::new(r.exits.remove(name).unwrap());
                r.rels.insert(name.to_owned(), held);
            }
        }
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        if iter == 0 {
            per_rows = r.exit_rows("out");
        } else {
            t_per.push(ms);
        }

        // Fused multi-stratum cone (m1, m2, m3 all Streamed -> ZERO intermediate materialization!)
        let mut r2 = make_run2();
        let t0 = Instant::now();
        let pf = plan_component_with_roles(&enc_fused, &mut r2, CLASS_LIMITS, Some(&fused.roles)).expect("plan f");
        let mut prep = exec.prepare(&pf.as_comp_plan()).expect("prep f");
        assert!(matches!(prep.run(&mut r2).expect("run f"), Ran::Done));
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        assert!(!r2.exits.contains_key("m1") && !r2.exits.contains_key("m2") && !r2.exits.contains_key("m3"));
        if iter == 0 {
            fused_rows = r2.exit_rows("out");
        } else {
            t_fused.push(ms);
        }
    }
    assert_eq!(per_rows, fused_rows, "W2 parity mismatch");
    let m_per = median_ms(t_per);
    let m_fused = median_ms(t_fused);
    println!(
        "[W2 30k 4-stratum chain (3 Streamed, generic fused)] rows={} | per_stratum={m_per:.2} ms | fused_cone={m_fused:.2} ms | speedup={:.2}x",
        per_rows.len(),
        m_per / m_fused
    );

    // --- Workload 3: 3-stratum cone collapsing into ONE monomorphic AOT BUILT class ---
    // s0: k1(x, z) :- p0(x, y), p1(y, z).        (Streamed)
    // s1: k2(x, w) :- k1(x, z), p2(z, w).        (Streamed)
    // s2: out(x, w) :- k2(x, w), !bad(x).        (Exit)
    // Inlined chain: Scan<OneRun>,Probe<Search<KeyLed>>,Probe<Search<KeyLed>>,Anti<Search<KeyLed>> (in BUILT!)
    let w3_s0 = ComponentSpec {
        name: "w3_s0".into(),
        lines: vec![
            SLine::Rel { name: "k1".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("p0".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Atom { neg: false, src: Source::Native("p1".into()), args: vec![Arg::Tok(Tok::Slot(1)), Arg::Tok(Tok::Slot(2))] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(2))]),
                ]).encode(),
                est: Est(rerail_blocks::vector![30_000.0]),
            },
        ],
    };
    let w3_s1 = ComponentSpec {
        name: "w3_s1".into(),
        lines: vec![
            SLine::Rel { name: "k2".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("k1".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Atom { neg: false, src: Source::Native("p2".into()), args: vec![Arg::Tok(Tok::Slot(1)), Arg::Tok(Tok::Slot(2))] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(2))]),
                ]).encode(),
                est: Est(rerail_blocks::vector![15_000.0]),
            },
        ],
    };
    let w3_s2 = ComponentSpec {
        name: "w3_s2".into(),
        lines: vec![
            SLine::Rel { name: "out".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("k2".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Atom { neg: true, src: Source::Native("bad".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
                ]).encode(),
                est: Est(rerail_blocks::vector![10_000.0]),
            },
        ],
    };
    let enc_w3 = [w3_s0.encode(), w3_s1.encode(), w3_s2.encode()];
    let fused_w3 = fuse_specs("w3_built_cone", &[&w3_s0, &w3_s1, &w3_s2], &leaving).expect("fuse w3");
    let enc_w3_fused = fused_w3.spec.encode();

    let mut t3_per = Vec::new();
    let mut t3_fused = Vec::new();
    let mut w3_per_rows = BTreeSet::new();
    let mut w3_fused_rows = BTreeSet::new();
    for iter in 0..6 {
        let mut r = make_run2();
        let t0 = Instant::now();
        for (si, es) in enc_w3.iter().enumerate() {
            let p = plan_component(es, &mut r, CLASS_LIMITS).expect("plan w3");
            let mut prep = exec.prepare(&p.as_comp_plan()).expect("prep w3");
            assert!(matches!(prep.run(&mut r).expect("run w3"), Ran::Done));
            let name = ["k1", "k2", "out"][si];
            if si < 2 {
                let held = Arc::new(r.exits.remove(name).unwrap());
                r.rels.insert(name.to_owned(), held);
            }
        }
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        if iter == 0 {
            w3_per_rows = r.exit_rows("out");
        } else {
            t3_per.push(ms);
        }

        let mut r2 = make_run2();
        crate::aot::reset_aot_hits();
        let t0 = Instant::now();
        let pf = plan_component_with_roles(&enc_w3_fused, &mut r2, CLASS_LIMITS, Some(&fused_w3.roles)).expect("plan w3f");
        let mut prep = exec.prepare(&pf.as_comp_plan()).expect("prep w3f");
        assert!(matches!(prep.run(&mut r2).expect("run w3f"), Ran::Done));
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        assert_eq!(crate::aot::aot_hits(), 1, "entire 3-stratum fused cone must run as ONE monomorphic AOT BUILT class!");
        if iter == 0 {
            w3_fused_rows = r2.exit_rows("out");
        } else {
            t3_fused.push(ms);
        }
    }
    assert_eq!(w3_per_rows, w3_fused_rows, "W3 parity mismatch");
    let m3_per = median_ms(t3_per);
    let m3_fused = median_ms(t3_fused);
    println!(
        "[W3 30k 3-stratum cone -> 1 AOT BUILT class] rows={} | per_stratum={m3_per:.2} ms | fused_cone_AOT={m3_fused:.2} ms | speedup={:.2}x",
        w3_per_rows.len(),
        m3_per / m3_fused
    );
}

/// Constant-filtered `HeldView` (`!view.eqs.is_empty()`): probing must use indexed source lookups
/// on the most selective column (never materializing `view.ids()` by scanning/looking up the
/// unselective constant filter column).
#[test]
fn s7_held_view_constant_eqs_uses_selective_indexed_lookup() {
    struct IndexedSource {
        rows: Vec<[i64; 3]>,
        kind_lookups: Arc<AtomicUsize>,
        node_lookups: Arc<AtomicUsize>,
    }
    impl vtab::Source for IndexedSource {
        fn columns(&self) -> Vec<String> { vec!["kind".into(), "node".into(), "parent".into()] }
        fn len(&self) -> usize { self.rows.len() }
        fn value(&self, row: usize, column: usize) -> i64 { self.rows[row][column] }
        fn indexed(&self, column: usize) -> bool { column == 0 || column == 1 }
        fn lookup(&self, column: usize, values: &[i64]) -> Option<Vector<usize>> {
            if column == 0 {
                self.kind_lookups.fetch_add(1, Ordering::Relaxed);
            } else if column == 1 {
                self.node_lookups.fetch_add(1, Ordering::Relaxed);
            }
            let mut out = Vector::new();
            for (r, row) in self.rows.iter().enumerate() {
                if values.contains(&row[column]) {
                    out.push(r);
                }
            }
            Some(out)
        }
        fn estimated_matches(&self, column: usize, _batch: bool) -> usize {
            match column {
                0 => 1000, // unselective kind column
                1 => 1,    // unique node column
                _ => self.rows.len(),
            }
        }
        fn laid(&self) -> rerail_blocks::order::Laid { rerail_blocks::order::Laid::no_rows() }
    }

    let kind_lookups = Arc::new(AtomicUsize::new(0));
    let node_lookups = Arc::new(AtomicUsize::new(0));
    let src: Arc<dyn vtab::Source> = Arc::new(IndexedSource {
        rows: vec![
            [7, 10, 100], // matches eqs (kind == 7)
            [8, 20, 200], // wrong kind
            [7, 30, 300], // matches eqs (kind == 7)
            [7, 40, 400], // matches eqs, not queried
        ],
        kind_lookups: Arc::clone(&kind_lookups),
        node_lookups: Arc::clone(&node_lookups),
    });
    // View exposes (node, parent) filtered to kind == 7.
    let view = Arc::new(HeldView::new(
        src,
        rerail_blocks::vector![1, 2],
        None,
        vec![(0, 7)],
        Some(Arc::from("filtered_nodes")),
    ));
    let mut run = TestRun::new();
    run.rels.insert(
        "filtered_nodes".into(),
        Arc::new(HeldRel {
            name: Some("filtered_nodes".into()),
            k: 2,
            base: true,
            types: vec![b'i', b'i'],
            rows: Rows::living(2, Life::Run),
            n: 0,
            ndead: 0,
            dead: Vector::new(),
            lying: Vec::new(),
            kept: Vec::new(),
            sketches: Vec::new(),
            view: Some(view),
            keyed: None,
            from: None,
            start: None,
        }),
    );
    run.add_rel("probe_ids", 1, &[&[10], &[20], &[30]], vec![(0, 3, vec![0])], true);

    // out(n, p) :- probe_ids(n), filtered_nodes(n, p).
    let join = jspec(vec![
        JoinItem::Atom { neg: false, src: Source::Native("probe_ids".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
        JoinItem::Atom { neg: false, src: Source::Native("filtered_nodes".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
    ]);
    let cs = ComponentSpec {
        name: "s7_eqs_view".into(),
        lines: vec![
            SLine::Rel { name: "out".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed { head: 0, join: join.encode(), est: Est(rerail_blocks::vector![3.0]) },
        ],
    };
    let planned = plan_component(&cs.encode(), &mut run, CLASS_LIMITS).expect("plan");
    let exec = ClassExecutor::executing(Arc::new(NoJit));
    let mut prep = exec.prepare(&planned.as_comp_plan()).expect("prepare");
    let ran = prep.run(&mut run).expect("run");
    assert!(matches!(ran, Ran::Done));

    let got = run.exit_rows("out");
    let want: BTreeSet<Vec<i64>> = [vec![10, 100], vec![30, 300]].into_iter().collect();
    assert_eq!(got, want);
    assert!(node_lookups.load(Ordering::Relaxed) >= 3, "expected indexed lookups on selective node col");
    assert_eq!(kind_lookups.load(Ordering::Relaxed), 0, "must not materialize view via unselective eqs col");
}

/// Unindexed `HeldView` probing must build a lazy `ViewKeyMap` in a single pass rather than
/// linearly scanning the entire view on every probe, and indexed `scan_held_view` constants
/// must probe the index instead of scanning every source row.
#[test]
fn s7_held_view_unindexed_probe_uses_lazy_map_and_const_scan_uses_index() {
    struct CountingSource {
        rows: Vec<[i64; 2]>,
        value_reads: Arc<AtomicUsize>,
        indexed_col: Option<usize>,
        lookups: Arc<AtomicUsize>,
    }
    impl vtab::Source for CountingSource {
        fn columns(&self) -> Vec<String> { vec!["k".into(), "v".into()] }
        fn len(&self) -> usize { self.rows.len() }
        fn value(&self, row: usize, column: usize) -> i64 {
            self.value_reads.fetch_add(1, Ordering::Relaxed);
            self.rows[row][column]
        }
        fn indexed(&self, column: usize) -> bool { self.indexed_col == Some(column) }
        fn lookup(&self, column: usize, values: &[i64]) -> Option<Vector<usize>> {
            if self.indexed_col != Some(column) {
                return None;
            }
            self.lookups.fetch_add(1, Ordering::Relaxed);
            let mut out = Vector::new();
            for (r, row) in self.rows.iter().enumerate() {
                if values.contains(&row[column]) {
                    out.push(r);
                }
            }
            Some(out)
        }
        fn estimated_matches(&self, column: usize, _batch: bool) -> usize {
            if self.indexed_col == Some(column) { 1 } else { self.rows.len() }
        }
        fn laid(&self) -> rerail_blocks::order::Laid { rerail_blocks::order::Laid::no_rows() }
    }

    // Part 1: 100-row unindexed view probed 50 times must read each key once (~100 reads + matches), not 50*100 = 5000.
    let reads = Arc::new(AtomicUsize::new(0));
    let src: Arc<dyn vtab::Source> = Arc::new(CountingSource {
        rows: (0..100i64).map(|i| [i, i * 10]).collect(),
        value_reads: Arc::clone(&reads),
        indexed_col: None,
        lookups: Arc::new(AtomicUsize::new(0)),
    });
    let view = Arc::new(HeldView::new(src, rerail_blocks::vector![0, 1], None, Vec::new(), Some(Arc::from("unidx"))));
    let mut run = TestRun::new();
    run.rels.insert(
        "unidx".into(),
        Arc::new(HeldRel {
            name: Some("unidx".into()),
            k: 2,
            base: true,
            types: vec![b'i', b'i'],
            rows: Rows::living(2, Life::Run),
            n: 0,
            ndead: 0,
            dead: Vector::new(),
            lying: Vec::new(),
            kept: Vec::new(),
            sketches: Vec::new(),
            view: Some(view),
            keyed: None,
            from: None,
            start: None,
        }),
    );
    let probes: Vec<Vec<i64>> = (0..50i64).map(|i| vec![i * 2]).collect();
    let probe_refs: Vec<&[i64]> = probes.iter().map(Vec::as_slice).collect();
    run.add_rel("keys", 1, &probe_refs, vec![(0, 50, vec![0])], true);
    let join = jspec(vec![
        JoinItem::Atom { neg: false, src: Source::Native("keys".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
        JoinItem::Atom { neg: false, src: Source::Native("unidx".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
    ]);
    let cs = ComponentSpec {
        name: "s7_unidx_view".into(),
        lines: vec![
            SLine::Rel { name: "out".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed { head: 0, join: join.encode(), est: Est(rerail_blocks::vector![50.0]) },
        ],
    };
    let planned = plan_component(&cs.encode(), &mut run, CLASS_LIMITS).expect("plan");
    let exec = ClassExecutor::executing(Arc::new(NoJit));
    let mut prep = exec.prepare(&planned.as_comp_plan()).expect("prepare");
    assert!(matches!(prep.run(&mut run).expect("run"), Ran::Done));
    let got = run.exit_rows("out");
    assert_eq!(got.len(), 50);
    assert!(got.contains(&vec![20, 200]));
    // 100 reads to build ViewKeyMap + 50 matched value reads = 150 (vs 5000+ without ViewKeyMap).
    assert!(reads.load(Ordering::Relaxed) <= 300, "expected single-pass ViewKeyMap, got {} reads", reads.load(Ordering::Relaxed));

    // Part 2: scan_held_view with a constant on an indexed column uses `lookup`, not a 200-row scan.
    let scan_reads = Arc::new(AtomicUsize::new(0));
    let scan_lookups = Arc::new(AtomicUsize::new(0));
    let src2: Arc<dyn vtab::Source> = Arc::new(CountingSource {
        rows: (0..200i64).map(|i| [i, i + 1000]).collect(),
        value_reads: Arc::clone(&scan_reads),
        indexed_col: Some(0),
        lookups: Arc::clone(&scan_lookups),
    });
    let view2 = Arc::new(HeldView::new(src2, rerail_blocks::vector![0, 1], None, Vec::new(), Some(Arc::from("idxscan"))));
    let mut run2 = TestRun::new();
    run2.rels.insert(
        "idxscan".into(),
        Arc::new(HeldRel {
            name: Some("idxscan".into()),
            k: 2,
            base: true,
            types: vec![b'i', b'i'],
            rows: Rows::living(2, Life::Run),
            n: 0,
            ndead: 0,
            dead: Vector::new(),
            lying: Vec::new(),
            kept: Vec::new(),
            sketches: Vec::new(),
            view: Some(view2),
            keyed: None,
            from: None,
            start: None,
        }),
    );
    let join2 = jspec(vec![
        JoinItem::Atom { neg: false, src: Source::Native("idxscan".into()), args: vec![Arg::Tok(Tok::Int(42)), Arg::Tok(Tok::Slot(0))] },
        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0))]),
    ]);
    let cs2 = ComponentSpec {
        name: "s7_idx_scan".into(),
        lines: vec![
            SLine::Rel { name: "out2".into(), types: "i".into(), start: SStart::Empty },
            SLine::Seed { head: 0, join: join2.encode(), est: Est(rerail_blocks::vector![1.0]) },
        ],
    };
    let planned2 = plan_component(&cs2.encode(), &mut run2, CLASS_LIMITS).expect("plan2");
    let mut prep2 = exec.prepare(&planned2.as_comp_plan()).expect("prepare2");
    assert!(matches!(prep2.run(&mut run2).expect("run2"), Ran::Done));
    assert_eq!(run2.exit_rows("out2"), [vec![1042]].into_iter().collect());
    assert!(scan_lookups.load(Ordering::Relaxed) >= 1, "expected indexed lookup in scan_held_view");
    assert!(scan_reads.load(Ordering::Relaxed) <= 10, "expected O(1) reads via index, got {}", scan_reads.load(Ordering::Relaxed));
}
