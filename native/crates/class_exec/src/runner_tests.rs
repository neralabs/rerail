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
    width_cap: usize,
    width_cut: bool,
    cuts: Vec<String>,
    tapes: Vec<rerail_exec::pipeline::TapeHandle>,
}

impl TestRun {
    fn new() -> Self {
        TestRun {
            rels: HashMap::new(),
            exits: HashMap::new(),
            atoms: Vec::new(),
            counts: Arc::new(Counts::default()),
            observed: Vec::new(),
            width_cap: usize::MAX,
            width_cut: false,
            cuts: Vec::new(),
            tapes: Vec::new(),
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
            shared_orders: Arc::default(),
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
    fn tape_handle(&self, tape_id: usize) -> Option<rerail_exec::pipeline::TapeHandle> {
        self.tapes.get(tape_id).copied()
    }
    fn width_limits(&self) -> (usize, bool) {
        (self.width_cap, self.width_cut)
    }
    fn on_width_cap(&mut self, table: &str, cap: usize, cut: bool) -> anyhow::Result<()> {
        if cut {
            self.cuts.push(table.to_owned());
            Ok(())
        } else {
            Err(anyhow::anyhow!("`{table}` reached {cap} rows"))
        }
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
            shared_orders: Arc::default(),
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
static AOT_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn aot_built_fast_path_dispatches_join_anti_and_streamed_cone() {
    let _aot_guard = AOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    crate::aot::set_enabled(true);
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

#[test]
fn aot_to_head_agg_and_map_parity() {
    use rerail_exec::spec::Extreme;

    // 1) Multi-rule head: rule 0 writes via direct `Emit<ToHead>` (`HeadOut` + lazy `dedup_stale`),
    //    rule 1 writes overlapping rows via `Emit<ToOut>` + `push_dense_unique` (must trigger lazy dedup resync!).
    let mut run_aot = TestRun::new();
    let mut run_gen = TestRun::new();
    let p_rows: Vec<&[i64]> = vec![&[1, 10], &[2, 20], &[3, 30]];
    let q_rows: Vec<&[i64]> = vec![&[2, 20], &[3, 30], &[4, 40]];
    run_aot.add_rel("p", 2, &p_rows, vec![(0, 3, vec![0, 1])], true);
    run_aot.add_rel("q", 2, &q_rows, vec![(0, 3, vec![0, 1])], true);
    run_gen.add_rel("p", 2, &p_rows, vec![(0, 3, vec![0, 1])], true);
    run_gen.add_rel("q", 2, &q_rows, vec![(0, 3, vec![0, 1])], true);

    let spec = ComponentSpec {
        name: "multi_head".into(),
        lines: vec![
            SLine::Rel { name: "u".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("p".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
                ]).encode(),
                est: Est(rerail_blocks::vector![3.0]),
            },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("q".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
                ]).encode(),
                est: Est(rerail_blocks::vector![3.0]),
            },
        ],
    };
    let enc = spec.encode();
    let planned = plan_component(&enc, &mut run_aot, CLASS_LIMITS).expect("plan");
    let exec = ClassExecutor::executing(Arc::new(NoJit));

    let _aot_guard = AOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    crate::aot::set_enabled(true);
    crate::aot::reset_aot_hits();
    exec.prepare(&planned.as_comp_plan()).unwrap().run(&mut run_aot).unwrap();
    assert!(crate::aot::aot_hits() >= 2, "both rules should hit AOT BUILT");

    crate::aot::set_enabled(false);
    exec.prepare(&planned.as_comp_plan()).unwrap().run(&mut run_gen).unwrap();
    crate::aot::set_enabled(true);

    let want: BTreeSet<Vec<i64>> = [vec![1, 10], vec![2, 20], vec![3, 30], vec![4, 40]].into_iter().collect();
    assert_eq!(run_aot.exit_rows("u"), want);
    assert_eq!(run_gen.exit_rows("u"), want);
    assert_eq!(run_aot.exits["u"].n, 4, "no duplicate rows after lazy dedup resync");

    // 2) `Agg<Search<KeyLed>>` (Max) and `Map` (`DocOf`) through AOT `BUILT` vs generic runner.
    let mut r_aot = TestRun::new();
    let mut r_gen = TestRun::new();
    let keys_rows: Vec<&[i64]> = vec![&[1], &[2], &[3]];
    let vals_rows: Vec<&[i64]> = vec![&[1, 10], &[1, 25], &[2, 7], &[2, 42], &[2, 13]];
    r_aot.add_rel("k", 1, &keys_rows, vec![(0, 3, vec![0])], true);
    r_aot.add_rel("v", 2, &vals_rows, vec![(0, 5, vec![0, 1])], true);
    r_gen.add_rel("k", 1, &keys_rows, vec![(0, 3, vec![0])], true);
    r_gen.add_rel("v", 2, &vals_rows, vec![(0, 5, vec![0, 1])], true);

    let agg_spec = ComponentSpec {
        name: "aot_agg_map".into(),
        lines: vec![
            SLine::Rel { name: "max_v".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Rel { name: "copied".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("k".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                    JoinItem::Extreme {
                        op: Extreme::Max,
                        src: Source::Native("v".into()),
                        args: vec![Arg::Tok(Tok::Slot(0)), Arg::Local("v".into())],
                        col: 1,
                        out: Tok::Slot(1),
                        bound: None,
                    },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
                ]).encode(),
                est: Est(rerail_blocks::vector![3.0]),
            },
            SLine::Seed {
                head: 1,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("k".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                    JoinItem::DocOf { out: Tok::Slot(1), n: Tok::Slot(0) },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
                ]).encode(),
                est: Est(rerail_blocks::vector![3.0]),
            },
        ],
    };
    let enc2 = agg_spec.encode();
    let planned2 = plan_component(&enc2, &mut r_aot, CLASS_LIMITS).expect("plan2");
    crate::aot::set_enabled(true);
    crate::aot::reset_aot_hits();
    exec.prepare(&planned2.as_comp_plan()).unwrap().run(&mut r_aot).unwrap();
    assert!(crate::aot::aot_hits() >= 2, "Agg<Search<KeyLed>> and Map should both hit AOT BUILT");

    crate::aot::set_enabled(false);
    exec.prepare(&planned2.as_comp_plan()).unwrap().run(&mut r_gen).unwrap();
    crate::aot::set_enabled(true);

    assert_eq!(r_aot.exit_rows("max_v"), r_gen.exit_rows("max_v"));
    assert_eq!(r_aot.exit_rows("max_v"), [vec![1, 25], vec![2, 42]].into_iter().collect());
    assert_eq!(r_aot.exit_rows("copied"), r_gen.exit_rows("copied"));
}

/// Release-mode benchmark comparing:
/// 1. Generic chunk runner vs AOT `BUILT` fast-path on a 25k-row 3-way join + anti-join.
/// 2. Per-stratum execution vs Fused multi-stratum cones (`ConeGraph::discover` + `fuse_specs` + `Streamed`/`Local`
///    + AOT `BUILT`) on a 4-stratum chain (30k rows), a 4-stratum diamond (20k rows), and a mixed recursive cone.
///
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
    // Also measure W2 with Cranelift Tier 2 Cone JIT (inlined Probes + Anti + 3 Streamed edges!).
    let w2_jit = Arc::new(crate::jit::CraneliftJit::new().expect("w2 jit"));
    let exec_w2_jit = ClassExecutor::executing(Arc::clone(&w2_jit) as Arc<dyn JitRegistry>);
    let mut t_fused_jit = Vec::new();
    let mut fused_jit_rows = BTreeSet::new();
    for iter in 0..6 {
        let mut rj = make_run2();
        let t0 = Instant::now();
        let pf = plan_component_with_roles(&enc_fused, &mut rj, CLASS_LIMITS, Some(&fused.roles)).expect("plan fj");
        let mut prep = exec_w2_jit.prepare(&pf.as_comp_plan()).expect("prep fj");
        assert!(matches!(prep.run(&mut rj).expect("run fj"), Ran::Done));
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        if iter == 0 {
            fused_jit_rows = rj.exit_rows("out");
        } else {
            t_fused_jit.push(ms);
        }
    }
    assert_eq!(per_rows, fused_rows, "W2 parity mismatch");
    assert_eq!(per_rows, fused_jit_rows, "W2 Cranelift JIT parity mismatch");
    let m_per = median_ms(t_per);
    let m_fused = median_ms(t_fused);
    let m_fused_jit = median_ms(t_fused_jit);
    println!(
        "[W2 30k 4-stratum chain (3 Streamed)] rows={} | per_stratum={m_per:.2} ms | fused_cone={m_fused:.2} ms | fused_cone_JIT={m_fused_jit:.2} ms | speedup={:.2}x",
        per_rows.len(),
        m_per / m_fused_jit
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

    // --- Workload 4: 100,000-row Filter + Checked Arithmetic pipeline (Generic vs Cranelift Tier 2 Cone JIT) ---
    let n4 = 100_000i64;
    let mut w4_rows: Vec<Vec<i64>> = Vec::with_capacity(n4 as usize);
    for i in 0..n4 {
        w4_rows.push(vec![i, (i * 7) % 97 + 1]);
    }
    let w4_refs: Vec<&[i64]> = w4_rows.iter().map(Vec::as_slice).collect();
    let w4_spec = ComponentSpec {
        name: "w4_arith_filter".into(),
        lines: vec![
            SLine::Rel { name: "res".into(), types: "iii".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom {
                        neg: false,
                        src: Source::Native("src".into()),
                        args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))],
                    },
                    JoinItem::Lt { a: Tok::Int(10), b: Tok::Slot(1), or_eq: true },
                    JoinItem::Func { name: "rr_add".into(), out: Tok::Slot(2), args: vec![Tok::Slot(0), Tok::Slot(1)] },
                    JoinItem::Func { name: "rr_mul".into(), out: Tok::Slot(3), args: vec![Tok::Slot(2), Tok::Int(3)] },
                    JoinItem::Func { name: "mod".into(), out: Tok::Slot(4), args: vec![Tok::Slot(3), Tok::Int(11)] },
                    JoinItem::In { a: Tok::Slot(4), want: true, set: vec![Tok::Int(0), Tok::Int(3), Tok::Int(7)] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(3)), HeadTok::Tok(Tok::Slot(4))]),
                ]).encode(),
                est: Est(rerail_blocks::vector![n4 as f64]),
            },
        ],
    };
    let enc_w4 = w4_spec.encode();
    let mut r4_plan = TestRun::new();
    r4_plan.add_rel("src", 2, &w4_refs, vec![(0, n4 as u32, vec![0, 1])], true);
    let planned_w4 = plan_component(&enc_w4, &mut r4_plan, CLASS_LIMITS).expect("plan w4");

    let jit = Arc::new(crate::jit::CraneliftJit::new().expect("cranelift jit"));
    let exec_gen = ClassExecutor::executing(Arc::new(NoJit));
    let exec_jit = ClassExecutor::executing(Arc::clone(&jit) as Arc<dyn JitRegistry>);

    let mut t4_gen = Vec::new();
    let mut t4_jit = Vec::new();
    let mut w4_gen_rows = BTreeSet::new();
    let mut w4_jit_rows = BTreeSet::new();
    for iter in 0..6 {
        let mut rg = TestRun::new();
        rg.rels.insert("src".into(), Arc::clone(&r4_plan.rels["src"]));
        let t0 = Instant::now();
        let mut pg = exec_gen.prepare(&planned_w4.as_comp_plan()).expect("prep w4 gen");
        assert!(matches!(pg.run(&mut rg).expect("run w4 gen"), Ran::Done));
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        if iter == 0 {
            w4_gen_rows = rg.exit_rows("res");
        } else {
            t4_gen.push(ms);
        }

        let mut rj = TestRun::new();
        rj.rels.insert("src".into(), Arc::clone(&r4_plan.rels["src"]));
        let t0 = Instant::now();
        let mut pj = exec_jit.prepare(&planned_w4.as_comp_plan()).expect("prep w4 jit");
        assert!(matches!(pj.run(&mut rj).expect("run w4 jit"), Ran::Done));
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        if iter == 0 {
            w4_jit_rows = rj.exit_rows("res");
        } else {
            t4_jit.push(ms);
        }
    }
    assert_eq!(w4_gen_rows, w4_jit_rows, "W4 Cranelift JIT parity mismatch");
    assert!(jit.compiled_cones() >= 1 && jit.cone_cache_hits() >= 5, "W4 must compile once and hit cache");
    let m4_gen = median_ms(t4_gen);
    let m4_jit = median_ms(t4_jit);
    println!(
        "[W4 100k filter+arith+inset] rows={} | generic={m4_gen:.2} ms | cranelift_cone_JIT={m4_jit:.2} ms | speedup={:.2}x",
        w4_gen_rows.len(),
        m4_gen / m4_jit
    );

    // --- Workload 5: 40,000-node format-16 AST Tape linear `AstMatch` (Generic Rust vs Inlined CLIF Cranelift JIT) ---
    {
        use rerail_exec::HeadInfo;
        use rerail_exec::pipeline::{AstInst, ConeStage, KeyPlan, OpPlan, PipelinePlan, ScanSrc, SinkPlan, TapeCode, TapeHandle, TermPlan};
        use rerail_join_forms::{Emit, Form};
        use rerail_tape_format::f16;
        use rerail_tape_format::newlines::Terminators;
        use rerail_tape_format::tape::{CodeTable, Entry};

        const N_CALLS: usize = 10_000; // 1 root + 10_000 * 4 = 40_001 nodes
        let codes = [
            TapeCode { kind: 1, field: 0, flags: 1, _pad: [0; 3] },
            TapeCode { kind: 10, field: 0, flags: 1, _pad: [0; 3] },
            TapeCode { kind: 20, field: 1, flags: 1, _pad: [0; 3] },
            TapeCode { kind: 30, field: 2, flags: 1, _pad: [0; 3] },
            TapeCode { kind: 40, field: 0, flags: 1, _pad: [0; 3] },
        ];
        let entries: Vec<Entry> = codes
            .iter()
            .map(|c| Entry { kind: c.kind, field: c.field, flags: c.flags, alias: None, classes: Vec::new() })
            .collect();
        let lang = f16::Lang::new(CodeTable::new(entries), [4, 2, 2], 1).expect("lang");
        let total_nodes = 1 + N_CALLS * 4;
        let src_bytes = vec![b'a'; total_nodes * 2];
        let mut nodes_spec = Vec::with_capacity(total_nodes);
        nodes_spec.push(f16::Node { number: 0, start: 0, end: (total_nodes * 2) as u64, subtree_end: total_nodes });
        for i in 0..N_CALLS {
            let base = 1 + i * 4;
            let p = (base * 2) as u64;
            nodes_spec.push(f16::Node { number: 1, start: p, end: p + 8, subtree_end: base + 4 });
            nodes_spec.push(f16::Node { number: 2, start: p, end: p + 2, subtree_end: base + 2 });
            nodes_spec.push(f16::Node { number: 3, start: p + 2, end: p + 8, subtree_end: base + 4 });
            nodes_spec.push(f16::Node { number: 4, start: p + 4, end: p + 6, subtree_end: base + 4 });
        }
        let written = f16::write(&lang, nodes_spec.len(), &src_bytes, Terminators::Lf, 0, false, |i| nodes_spec[i])
            .expect("write");
        let f16::Written::F16(tape16) = written else { panic!("f16") };
        let tape_bytes = tape16.as_bytes();
        let view = f16::view_in_place(tape_bytes, &lang).expect("view");
        let handle = TapeHandle {
            bytes_ptr: tape_bytes.as_ptr(),
            bytes_len: tape_bytes.len(),
            view: &view as *const _,
            cache: std::ptr::null(),
            codes_ptr: codes.as_ptr(),
            codes_len: codes.len() as u32,
            node_base: 0,
            doc_id: 1,
        };
        let all_nodes: Vec<[i64; 1]> = (0..total_nodes as i64).map(|i| [i]).collect();
        let all_refs: Vec<&[i64]> = all_nodes.iter().map(|r| r.as_slice()).collect();
        let mut r_tpl = TestRun::new();
        r_tpl.add_rel("nodes", 1, &all_refs, vec![(0, total_nodes as u32, vec![0])], true);
        let nodes_held = Arc::clone(&r_tpl.rels["nodes"]);

        let prog = vec![
            AstInst::Kind(10),
            AstInst::SaveCursor(0),
            AstInst::FirstChild { named: false },
            AstInst::Kind(20),
            AstInst::Field(1),
            AstInst::Capture(0),
            AstInst::NextSibling { named: false },
            AstInst::Kind(30),
            AstInst::Field(2),
            AstInst::FirstChild { named: false },
            AstInst::Kind(40),
            AstInst::Capture(1),
            AstInst::RestoreCursor(0),
            AstInst::Capture(2),
            AstInst::Emit,
        ];
        let p5 = PipelinePlan {
            id: 0,
            head: 0,
            delta: None,
            rule: 0,
            nslots: 4,
            ops: vec![
                OpPlan::Scan {
                    src: ScanSrc::Input(0),
                    form: Form::OneRun,
                    binds: vec![(0, 0)],
                    consts: vec![],
                    tests: vec![],
                    range: None,
                },
                OpPlan::AstMatch {
                    tape: 0,
                    root: KeyPlan::Slot(0),
                    program: prog,
                    captures: vec![(2, 1), (0, 2), (1, 3)],
                    max_matches: 0,
                },
            ],
            step_digests: vec![],
            sink: SinkPlan::Head {
                head: 0,
                out: vec![TermPlan::Slot(1), TermPlan::Slot(2), TermPlan::Slot(3)],
                emit: Emit::Planned,
            },
            digest: 0,
        }
        .finalize();
        let cone5 = ConePlan {
            name: "w5_ast_match".into(),
            inputs: vec![Source::Native("nodes".into())],
            heads: vec![HeadInfo {
                name: "calls".into(),
                k: 3,
                types: vec![b'i'; 3],
                role: HeadRole::Exit,
                ordered: false,
                kept: false,
                lattice: None,
            }],
            first_orders: vec![vec![0, 1, 2]],
            producer_writes: vec![],
            gates: vec![],
            requests: vec![],
            pipelines: vec![p5],
            stages: vec![ConeStage::Acyclic { roots: vec![0] }],
            digest: 0x0505_5555,
        };
        let mut t5_gen = Vec::new();
        let mut t5_jit = Vec::new();
        let mut w5_rows = 0usize;
        for iter in 0..6 {
            let mut rg = TestRun::new();
            rg.tapes.push(handle);
            rg.rels.insert("nodes".into(), Arc::clone(&nodes_held));
            let t0 = Instant::now();
            runner::run_cone(&cone5, &mut rg, &NoJit).expect("w5 gen");
            let ms = t0.elapsed().as_secs_f64() * 1e3;
            if iter == 0 { w5_rows = rg.exits["calls"].n; } else { t5_gen.push(ms); }

            let mut rj = TestRun::new();
            rj.tapes.push(handle);
            rj.rels.insert("nodes".into(), Arc::clone(&nodes_held));
            let t0 = Instant::now();
            runner::run_cone(&cone5, &mut rj, &*jit).expect("w5 jit");
            let ms = t0.elapsed().as_secs_f64() * 1e3;
            if iter == 0 {
                assert_eq!(rg.exit_rows("calls"), rj.exit_rows("calls"), "W5 parity");
            } else {
                t5_jit.push(ms);
            }
        }
        let m5_gen = median_ms(t5_gen);
        let m5_jit = median_ms(t5_jit);
        println!(
            "[W5 40k-node AST tape linear AstMatch] matches={w5_rows} | generic_rust={m5_gen:.2} ms | clif_inlined_JIT={m5_jit:.2} ms | speedup={:.2}x",
            m5_gen / m5_jit
        );
    }

    // --- Workload 6: 100,000-row 3-way join + anti-join (CPU Generic vs CPU AOT vs 100% GPU UKL vs Simultaneous Hybrid CPU+GPU) ---
    {
        let n6 = 100_000i64;
        let a_data: Vec<[i64; 2]> = (0..n6).map(|i| [i, i * 2]).collect();
        let b_data: Vec<[i64; 2]> = (0..n6).map(|i| [i * 2, i * 3 + 1]).collect();
        let c_data: Vec<[i64; 2]> = (0..n6).filter(|i| i % 2 == 0).map(|i| [i * 3 + 1, i + 42]).collect();
        let ban_data: Vec<[i64; 1]> = (0..n6).filter(|i| i % 5 == 0).map(|i| [i]).collect();
        let a_refs: Vec<&[i64]> = a_data.iter().map(|r| r.as_slice()).collect();
        let b_refs: Vec<&[i64]> = b_data.iter().map(|r| r.as_slice()).collect();
        let c_refs: Vec<&[i64]> = c_data.iter().map(|r| r.as_slice()).collect();
        let ban_refs: Vec<&[i64]> = ban_data.iter().map(|r| r.as_slice()).collect();

        let mut r6_tpl = TestRun::new();
        let ah = r6_tpl.add_rel("a", 2, &a_refs, vec![(0, a_refs.len() as u32, vec![0, 1])], true);
        let bh = r6_tpl.add_rel("b", 2, &b_refs, vec![(0, b_refs.len() as u32, vec![0, 1])], true);
        let ch = r6_tpl.add_rel("c", 2, &c_refs, vec![(0, c_refs.len() as u32, vec![0, 1])], true);
        let banh = r6_tpl.add_rel("ban", 1, &ban_refs, vec![(0, ban_refs.len() as u32, vec![0])], true);
        // Pre-build shared block hash indexes once (realistic steady-state).
        let _ = bh.rows.in_one_block_unlinked().unwrap().own_index(&[0]);
        let _ = ch.rows.in_one_block_unlinked().unwrap().own_index(&[0]);
        let _ = banh.rows.in_one_block_unlinked().unwrap().own_index(&[0]);

        let w6_spec = ComponentSpec {
            name: "w6_gpu_hybrid".into(),
            lines: vec![
                SLine::Rel { name: "out".into(), types: "ii".into(), start: SStart::Empty },
                SLine::Seed {
                    head: 0,
                    join: jspec(vec![
                        JoinItem::Atom { neg: false, src: Source::Native("a".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                        JoinItem::Atom { neg: false, src: Source::Native("b".into()), args: vec![Arg::Tok(Tok::Slot(1)), Arg::Tok(Tok::Slot(2))] },
                        JoinItem::Atom { neg: false, src: Source::Native("c".into()), args: vec![Arg::Tok(Tok::Slot(2)), Arg::Tok(Tok::Slot(3))] },
                        JoinItem::Atom { neg: true, src: Source::Native("ban".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(3))]),
                    ]).encode(),
                    est: Est(rerail_blocks::vector![n6 as f64]),
                },
            ],
        };
        let planned6 = plan_component(&w6_spec.encode(), &mut r6_tpl, CLASS_LIMITS).expect("plan w6");
        let cone6 = ConePlan::from_comp_plan("w6_gpu_hybrid", &planned6.as_comp_plan()).expect("cone w6");
        let clone_run = || {
            let mut r = TestRun::new();
            r.rels.insert("a".into(), Arc::clone(&ah));
            r.rels.insert("b".into(), Arc::clone(&bh));
            r.rels.insert("c".into(), Arc::clone(&ch));
            r.rels.insert("ban".into(), Arc::clone(&banh));
            r
        };

        let mut t6_aot = Vec::new();
        let mut t6_gpu = Vec::new();
        let mut t6_hyb = Vec::new();
        let mut w6_rows = 0usize;
        for iter in 0..6 {
            let mut ra = clone_run();
            let t0 = Instant::now();
            runner::run_cone(&cone6, &mut ra, &NoJit).expect("w6 aot");
            let ms = t0.elapsed().as_secs_f64() * 1e3;
            if iter == 0 { w6_rows = ra.exits["out"].n; } else { t6_aot.push(ms); }

            let mut rg = clone_run();
            let t0 = Instant::now();
            let _ = crate::gpu::run_cone_gpu(&cone6, &mut rg, &*jit).expect("w6 gpu");
            let ms = t0.elapsed().as_secs_f64() * 1e3;
            if iter == 0 {
                assert_eq!(ra.exit_rows("out"), rg.exit_rows("out"), "W6 GPU parity");
            } else { t6_gpu.push(ms); }

            let mut rh = clone_run();
            let t0 = Instant::now();
            let _ = crate::gpu::run_cone_hybrid(&cone6, &mut rh, &*jit, 0.5).expect("w6 hyb");
            let ms = t0.elapsed().as_secs_f64() * 1e3;
            if iter == 0 {
                assert_eq!(ra.exit_rows("out"), rh.exit_rows("out"), "W6 Hybrid parity");
            } else { t6_hyb.push(ms); }
        }
        let m6_aot = median_ms(t6_aot);
        let m6_gpu = median_ms(t6_gpu);
        let m6_hyb = median_ms(t6_hyb);
        println!(
            "[W6 100k 3-way+anti GPU/Hybrid] rows={w6_rows} | cpu_AOT={m6_aot:.2} ms | gpu_UKL={m6_gpu:.2} ms ({:.2}x) | hybrid_CPU+GPU={m6_hyb:.2} ms ({:.2}x)",
            m6_aot / m6_gpu,
            m6_aot / m6_hyb
        );
    }

    // --- Workload 7: General ConePlan → UKL (`Streamed` + `InSet` + arith + `Probe` + `Anti` + `Agg::Max` over shared-block `LocalOrderBlock`) ---
    #[cfg(feature = "device")]
    {
        use rerail_exec::HeadInfo;
        use rerail_exec::pipeline::{
            AggKind, ConeStage, KeyPlan, OfPlan, OpPlan, PipelinePlan, ProbeSrc, ScanSrc, SinkPlan, TermPlan,
        };
        use rerail_join_forms::{Emit, Form};

        const N7: i64 = 50_000;
        let src_rows: Vec<[i64; 2]> = (0..N7).map(|i| [i, (i * 7 + 3) % 97]).collect();
        let lkp_rows: Vec<[i64; 2]> = (0..N7).filter(|i| i % 2 == 0).map(|i| [i, i * 5 + 11]).collect();
        let ban_rows: Vec<[i64; 1]> = (0..N7).filter(|i| i % 10 == 0).map(|i| [i]).collect();
        let scr_rows: Vec<[i64; 2]> = (0..N7 * 2).map(|j| [j / 2, (j * 13) % 500]).collect();

        let src_refs: Vec<&[i64]> = src_rows.iter().map(|r| r.as_slice()).collect();
        let lkp_refs: Vec<&[i64]> = lkp_rows.iter().map(|r| r.as_slice()).collect();
        let ban_refs: Vec<&[i64]> = ban_rows.iter().map(|r| r.as_slice()).collect();
        let scr_refs: Vec<&[i64]> = scr_rows.iter().map(|r| r.as_slice()).collect();

        let mut r7_tpl = TestRun::new();
        let sh = r7_tpl.add_rel("src", 2, &src_refs, vec![(0, src_refs.len() as u32, vec![0, 1])], true);
        let lh = r7_tpl.add_rel("lkp", 2, &lkp_refs, vec![(0, lkp_refs.len() as u32, vec![0, 1])], true);
        let bh = r7_tpl.add_rel("ban", 1, &ban_refs, vec![(0, ban_refs.len() as u32, vec![0])], true);
        let ch = r7_tpl.add_rel("scr", 2, &scr_refs, vec![(0, scr_refs.len() as u32, vec![0, 1])], true);

        let p0 = PipelinePlan {
            id: 0,
            head: 0,
            delta: None,
            rule: 0,
            nslots: 5,
            ops: vec![
                OpPlan::Scan {
                    src: ScanSrc::Input(0),
                    form: Form::OneRun,
                    binds: vec![(0, 0), (1, 1)],
                    consts: vec![],
                    tests: vec![],
                    range: None,
                },
                OpPlan::Func {
                    name: "mod".into(),
                    kinds: vec![OfPlan::Number, OfPlan::Number],
                    out: 2,
                    args: vec![KeyPlan::Slot(1), KeyPlan::Const(11)],
                    bind: true,
                    texts: false,
                },
                OpPlan::InSet { a: KeyPlan::Slot(2), want: true, set: vec![0, 2, 5, 7, 9] },
                OpPlan::Func {
                    name: "add".into(),
                    kinds: vec![OfPlan::Number, OfPlan::Number],
                    out: 3,
                    args: vec![KeyPlan::Slot(0), KeyPlan::Slot(1)],
                    bind: true,
                    texts: false,
                },
                OpPlan::Func {
                    name: "mul".into(),
                    kinds: vec![OfPlan::Number, OfPlan::Number],
                    out: 4,
                    args: vec![KeyPlan::Slot(3), KeyPlan::Const(3)],
                    bind: true,
                    texts: false,
                },
            ],
            step_digests: vec![],
            sink: SinkPlan::Stream {
                consumer: 1,
                out: vec![TermPlan::Slot(0), TermPlan::Slot(1), TermPlan::Slot(4)],
                target_binds: vec![(0, 0), (1, 1), (2, 2)],
                target_consts: vec![],
                target_tests: vec![],
            },
            digest: 0,
        }
        .finalize();
        let p1 = PipelinePlan {
            id: 1,
            head: 1,
            delta: None,
            rule: 1,
            nslots: 5,
            ops: vec![
                OpPlan::Scan {
                    src: ScanSrc::Streamed,
                    form: Form::OneRun,
                    binds: vec![(0, 0), (1, 1), (2, 2)],
                    consts: vec![],
                    tests: vec![],
                    range: None,
                },
                OpPlan::Probe {
                    src: ProbeSrc::Input(1),
                    form: Form::OneRun,
                    keys: vec![(0, KeyPlan::Slot(0))],
                    binds: vec![(1, 3)],
                    tests: vec![],
                    range: None,
                    neg: false,
                    semi: false,
                },
                OpPlan::Probe {
                    src: ProbeSrc::Input(2),
                    form: Form::OneRun,
                    keys: vec![(0, KeyPlan::Slot(0))],
                    binds: vec![],
                    tests: vec![],
                    range: None,
                    neg: true,
                    semi: false,
                },
                OpPlan::Agg {
                    src: ProbeSrc::Input(3),
                    form: Form::OneRun,
                    keys: vec![(0, KeyPlan::Slot(0))],
                    tests: vec![],
                    col: Some(1),
                    out: 4,
                    bind: true,
                    kind: AggKind::Max,
                    bound: Some((KeyPlan::Const(400), true)),
                },
            ],
            step_digests: vec![],
            sink: SinkPlan::Head {
                head: 1,
                out: vec![TermPlan::Slot(0), TermPlan::Slot(2), TermPlan::Slot(3), TermPlan::Slot(4)],
                emit: Emit::Planned,
            },
            digest: 0,
        }
        .finalize();
        let cone7 = ConePlan {
            name: "w7_general_ukl_streamed".into(),
            inputs: vec![
                Source::Native("src".into()),
                Source::Native("lkp".into()),
                Source::Native("ban".into()),
                Source::Native("scr".into()),
            ],
            heads: vec![
                HeadInfo {
                    name: "mid".into(),
                    k: 3,
                    types: vec![b'i'; 3],
                    role: HeadRole::Streamed,
                    ordered: false,
                    kept: false,
                    lattice: None,
                },
                HeadInfo {
                    name: "out".into(),
                    k: 4,
                    types: vec![b'i'; 4],
                    role: HeadRole::Exit,
                    ordered: false,
                    kept: false,
                    lattice: None,
                },
            ],
            first_orders: vec![vec![], vec![0, 1, 2, 3]],
            producer_writes: vec![],
            gates: vec![],
            requests: vec![],
            pipelines: vec![p0, p1],
            stages: vec![ConeStage::Acyclic { roots: vec![0] }],
            digest: 0x0707_7777,
        };
        let clone_r7 = || {
            let mut r = TestRun::new();
            r.rels.insert("src".into(), Arc::clone(&sh));
            r.rels.insert("lkp".into(), Arc::clone(&lh));
            r.rels.insert("ban".into(), Arc::clone(&bh));
            r.rels.insert("scr".into(), Arc::clone(&ch));
            r
        };
        let mut t7_gen = Vec::new();
        let mut t7_jit = Vec::new();
        let mut t7_gpu = Vec::new();
        let mut t7_hyb = Vec::new();
        let mut w7_rows = 0usize;
        let w7_cache = crate::ukl_cone::UklConeCache::new();
        for iter in 0..6 {
            let mut r0 = clone_r7();
            let t0 = Instant::now();
            runner::run_cone(&cone7, &mut r0, &NoJit).expect("w7 gen");
            let ms = t0.elapsed().as_secs_f64() * 1e3;
            if iter == 0 { w7_rows = r0.exits["out"].n; } else { t7_gen.push(ms); }

            let mut rj = clone_r7();
            let t0 = Instant::now();
            runner::run_cone(&cone7, &mut rj, &*jit).expect("w7 jit");
            let ms = t0.elapsed().as_secs_f64() * 1e3;
            if iter == 0 {
                assert_eq!(r0.exit_rows("out"), rj.exit_rows("out"), "W7 JIT parity");
            } else { t7_jit.push(ms); }

            let mut rg = clone_r7();
            let t0 = Instant::now();
            let _ = crate::gpu::run_cone_ukl_hybrid_cached(&cone7, &mut rg, &*jit, 1.0, &w7_cache).expect("w7 gpu");
            let ms = t0.elapsed().as_secs_f64() * 1e3;
            if iter == 0 {
                assert_eq!(r0.exit_rows("out"), rg.exit_rows("out"), "W7 GPU UKL parity");
            } else { t7_gpu.push(ms); }

            let mut rh = clone_r7();
            let t0 = Instant::now();
            let _ = crate::gpu::run_cone_ukl_hybrid_cached(&cone7, &mut rh, &*jit, 0.5, &w7_cache).expect("w7 hyb");
            let ms = t0.elapsed().as_secs_f64() * 1e3;
            if iter == 0 {
                assert_eq!(r0.exit_rows("out"), rh.exit_rows("out"), "W7 Hybrid UKL parity");
            } else { t7_hyb.push(ms); }
        }
        let cstats = w7_cache.stats();
        assert_eq!(cstats.order_builds, 3, "W7 must build each of the 3 LocalOrderBlocks exactly once");
        assert!(cstats.order_hits >= 30 && cstats.program_hits >= 10, "W7 must hit UklConeCache: {cstats:?}");
        let m7_gen = median_ms(t7_gen);
        let m7_jit = median_ms(t7_jit);
        let m7_gpu = median_ms(t7_gpu);
        let m7_hyb = median_ms(t7_hyb);
        println!(
            "[W7 50k general Streamed+InSet+Arith+Probe+Anti+AggMax UKL (cached LocalOrderBlock)] rows={w7_rows} | gen={m7_gen:.2} ms | clif_JIT={m7_jit:.2} ms ({:.2}x) | gpu_UKL={m7_gpu:.2} ms ({:.2}x) | hyb_UKL={m7_hyb:.2} ms ({:.2}x)",
            m7_gen / m7_jit,
            m7_gen / m7_gpu,
            m7_gen / m7_hyb
        );
    }
}

#[test]
fn cranelift_jit_tier1_step_and_tier2_cone_parity() {
    // Tests both Tier 1 (fused StepJitFn after a Probe) and Tier 2 (whole-cone ConeJitFn over Scan + filters/arith/
    // Doc/DocOf/InSet + overflow & div-by-zero edge cases) against the generic chunk runner.
    let jit = Arc::new(crate::jit::CraneliftJit::new().expect("cranelift jit"));
    let exec_gen = ClassExecutor::executing(Arc::new(NoJit));
    let exec_jit = ClassExecutor::executing(Arc::clone(&jit) as Arc<dyn JitRegistry>);

    // --- Part A: Tier 2 whole-cone JIT including overflow, div-by-zero, i64::MIN / -1, Doc, DocOf, InSet ---
    // Include >= 32 rows so word 0 exercises the dense `I64X2` SIMD path (`popcnt >= 16`) alongside edge cases!
    let mut rows_a: Vec<Vec<i64>> = vec![
        vec![10, 3],
        vec![10, 0],            // div/mod by 0 -> dropped
        vec![i64::MAX, 1],      // add overflow -> dropped
        vec![i64::MIN, -1],     // div/mod overflow -> dropped
        vec![(2i64 << 32) | 5, 4],
        vec![(2i64 << 32) | 9, 4],
        vec![-15, 4],
        vec![7, 2],
    ];
    for i in 0..32i64 {
        rows_a.push(vec![i * 11 - 50, (i % 5) + 1]);
    }
    rows_a.push(vec![i64::MIN, 1]); // sub/add safe, div safe
    rows_a.push(vec![i64::MAX - 2, 4]); // add overflow -> dropped in dense SIMD path!
    let refs_a: Vec<&[i64]> = rows_a.iter().map(Vec::as_slice).collect();
    let spec_a = ComponentSpec {
        name: "jit_tier2_edge".into(),
        lines: vec![
            SLine::Rel { name: "out_a".into(), types: "iiii".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom {
                        neg: false,
                        src: Source::Native("nums".into()),
                        args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))],
                    },
                    JoinItem::Func { name: "rr_add".into(), out: Tok::Slot(2), args: vec![Tok::Slot(0), Tok::Slot(1)] },
                    JoinItem::Func { name: "rr_div".into(), out: Tok::Slot(3), args: vec![Tok::Slot(0), Tok::Slot(1)] },
                    JoinItem::Func { name: "mod".into(), out: Tok::Slot(4), args: vec![Tok::Slot(0), Tok::Slot(1)] },
                    JoinItem::Func { name: "min".into(), out: Tok::Slot(5), args: vec![Tok::Slot(3), Tok::Slot(4)] },
                    JoinItem::DocOf { out: Tok::Slot(6), n: Tok::Slot(0) },
                    JoinItem::In { a: Tok::Slot(1), want: true, set: vec![Tok::Int(2), Tok::Int(3), Tok::Int(4)] },
                    JoinItem::Head(vec![
                        HeadTok::Tok(Tok::Slot(2)),
                        HeadTok::Tok(Tok::Slot(5)),
                        HeadTok::Tok(Tok::Slot(6)),
                        HeadTok::Tok(Tok::Slot(1)),
                    ]),
                ]).encode(),
                est: Est(rerail_blocks::vector![8.0]),
            },
        ],
    };
    let enc_a = spec_a.encode();
    let mut ra_gen = TestRun::new();
    let mut ra_jit = TestRun::new();
    ra_gen.add_rel("nums", 2, &refs_a, vec![], true);
    ra_jit.add_rel("nums", 2, &refs_a, vec![], true);
    let pa = plan_component(&enc_a, &mut ra_gen, CLASS_LIMITS).expect("plan a");
    exec_gen.prepare(&pa.as_comp_plan()).unwrap().run(&mut ra_gen).unwrap();
    exec_jit.prepare(&pa.as_comp_plan()).unwrap().run(&mut ra_jit).unwrap();
    assert_eq!(ra_gen.exit_rows("out_a"), ra_jit.exit_rows("out_a"), "Tier 2 cone JIT parity");
    assert_eq!(jit.compiled_cones(), 1, "Tier 2 must compile the cone");

    // Second run must hit the cone cache!
    let mut ra_jit2 = TestRun::new();
    ra_jit2.add_rel("nums", 2, &refs_a, vec![], true);
    exec_jit.prepare(&pa.as_comp_plan()).unwrap().run(&mut ra_jit2).unwrap();
    assert_eq!(ra_gen.exit_rows("out_a"), ra_jit2.exit_rows("out_a"));
    assert_eq!(jit.cone_cache_hits(), 1, "second prepare must hit cone cache");

    // --- Part B: Tier 2 whole-cone JIT over expanding Probe + Anti + checked Arith + multi-stratum Streamed remap ---
    // Tests both `jit_probe_expand`, `jit_semi_anti`, and zero-alias SIMD `emit_stream_remap` (slot swap 0 <-> 1)!
    let mut rb_gen = TestRun::new();
    let mut rb_jit = TestRun::new();
    let p_rows: Vec<&[i64]> = vec![&[1, 10], &[2, 20], &[3, 30], &[4, 40]];
    let q_rows: Vec<&[i64]> = vec![&[1, 5], &[2, 0], &[3, 7], &[4, 8]];
    let ban_rows: Vec<&[i64]> = vec![&[3]];
    rb_gen.add_rel("p", 2, &p_rows, vec![(0, 4, vec![0, 1])], true);
    rb_gen.add_rel("q", 2, &q_rows, vec![(0, 4, vec![0, 1])], true);
    rb_gen.add_rel("ban", 1, &ban_rows, vec![(0, 1, vec![0])], true);
    rb_jit.add_rel("p", 2, &p_rows, vec![(0, 4, vec![0, 1])], true);
    rb_jit.add_rel("q", 2, &q_rows, vec![(0, 4, vec![0, 1])], true);
    rb_jit.add_rel("ban", 1, &ban_rows, vec![(0, 1, vec![0])], true);

    let s_prod = ComponentSpec {
        name: "jit_stream_prod".into(),
        lines: vec![
            SLine::Rel { name: "mid".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("p".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Atom { neg: false, src: Source::Native("q".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(2))] },
                    JoinItem::Atom { neg: true, src: Source::Native("ban".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                    JoinItem::Func { name: "rr_sub".into(), out: Tok::Slot(3), args: vec![Tok::Slot(1), Tok::Slot(2)] },
                    // Emit (slot 3, slot 0) so consumer reads swapped order (slot 0 = diff, slot 1 = key)!
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(3)), HeadTok::Tok(Tok::Slot(0))]),
                ]).encode(),
                est: Est(rerail_blocks::vector![4.0]),
            },
        ],
    };
    let s_cons = ComponentSpec {
        name: "jit_stream_cons".into(),
        lines: vec![
            SLine::Rel { name: "out_b".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("mid".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Func { name: "rr_mul".into(), out: Tok::Slot(2), args: vec![Tok::Slot(0), Tok::Int(2)] },
                    JoinItem::Lt { a: Tok::Int(15), b: Tok::Slot(2), or_eq: false },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(1)), HeadTok::Tok(Tok::Slot(2))]),
                ]).encode(),
                est: Est(rerail_blocks::vector![4.0]),
            },
        ],
    };
    let exits_b: BTreeSet<String> = ["out_b".to_owned()].into_iter().collect();
    let fused_b = rerail_exec::cones::fuse_specs("jit_probe_stream", &[&s_prod, &s_cons], &exits_b).expect("fuse b");
    let enc_b = fused_b.spec.encode();
    let pb = plan_component_with_roles(&enc_b, &mut rb_gen, CLASS_LIMITS, Some(&fused_b.roles)).expect("plan b");
    exec_gen.prepare(&pb.as_comp_plan()).unwrap().run(&mut rb_gen).unwrap();
    let cones_before = jit.compiled_cones();
    exec_jit.prepare(&pb.as_comp_plan()).unwrap().run(&mut rb_jit).unwrap();
    assert_eq!(rb_gen.exit_rows("out_b"), rb_jit.exit_rows("out_b"), "Tier 2 probe+anti+stream cone JIT parity");
    assert!(jit.compiled_cones() > cones_before, "Tier 2 must compile probe+anti+streamed cone");
    let want_b: BTreeSet<Vec<i64>> = [vec![2, 40], vec![4, 64]].into_iter().collect();
    assert_eq!(rb_jit.exit_rows("out_b"), want_b);
}

/// Phase 3 verification:
/// 1. `LocalOrder` allocates `ids`/`fences`/`prints` in shared `Facts` blocks (`LocalOrderView` pointers match).
/// 2. `run_cone_morsels` partitions root scans across disjoint `ScanWindow`s under both generic/AOT and Tier 2
///    Cranelift JIT with 100% parity against single-window `run_cone`.
/// 3. Width cap (`width_limits` / `on_width_cap`) stops on `!cut` and cleanly truncates + records cuts on `cut`.
#[test]
fn shared_block_order_morsels_and_width_cap() {
    // 1) Shared-block `LocalOrder` + `LocalOrderView` pointer integrity.
    let head_info = rerail_exec::HeadInfo {
        name: "ord_test".into(),
        k: 2,
        types: vec![b'i', b'i'],
        role: HeadRole::Exit,
        ordered: false,
        kept: false,
        lattice: None,
    };
    let mut loc = rerail_exec::local::LocalRel::new(&head_info, &[0, 1], &[]);
    for i in (0..200i64).rev() {
        loc.push_unique(&[i, i * 10]);
    }
    let oi = loc.ensure_order(&[0], false);
    let ord = &loc.orders[oi];
    let ob = ord.order_block().expect("shared rerail_blocks::Block for LocalOrder");
    let view = ord.view();
    assert_eq!(view.len, 200);
    assert_eq!(view.ids_ptr, ord.ids().as_ptr());
    assert_eq!(view.fences_ptr, ord.fences().as_ptr());
    assert_eq!(view.prints_ptr, ord.prints().as_ptr());
    assert!(ob.block().holds(view.ids_ptr));
    assert!(ob.block().holds(view.fences_ptr));
    assert!(ob.block().holds(view.prints_ptr));
    assert_eq!(view.fences_len as usize, 200usize.div_ceil(rerail_blocks::order::FENCE));
    // Sorted order must begin with row holding value 0 (pushed last = id 199).
    assert_eq!(loc.get(ord.ids()[0], 0), 0);
    assert_eq!(loc.get(ord.ids()[199], 0), 199);

    // 2) `run_cone_morsels` over 4 disjoint `ScanWindow`s (2,000 rows -> 4 × 500) on a 2-stratum streamed cone:
    //    single-window vs 4-morsel generic vs 4-morsel Cranelift Tier 2 JIT!
    let n = 2_000i64;
    let p_data: Vec<[i64; 2]> = (0..n).map(|i| [i, i * 3 + 1]).collect();
    let p_refs: Vec<&[i64]> = p_data.iter().map(|r| r.as_slice()).collect();
    let q_data: Vec<[i64; 2]> = (0..n).filter(|i| i % 2 == 0).map(|i| [i, i + 7]).collect();
    let q_refs: Vec<&[i64]> = q_data.iter().map(|r| r.as_slice()).collect();

    let s1 = ComponentSpec {
        name: "m_prod".into(),
        lines: vec![
            SLine::Rel { name: "mid".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("p".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Atom { neg: false, src: Source::Native("q".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(2))] },
                    JoinItem::Func { name: "rr_add".into(), out: Tok::Slot(3), args: vec![Tok::Slot(1), Tok::Slot(2)] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(3))]),
                ]).encode(),
                est: Est(rerail_blocks::vector![n as f64]),
            },
        ],
    };
    let s2 = ComponentSpec {
        name: "m_cons".into(),
        lines: vec![
            SLine::Rel { name: "out_m".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("mid".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Func { name: "rr_mul".into(), out: Tok::Slot(2), args: vec![Tok::Slot(1), Tok::Int(2)] },
                    JoinItem::Lt { a: Tok::Int(200), b: Tok::Slot(2), or_eq: false },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(2))]),
                ]).encode(),
                est: Est(rerail_blocks::vector![n as f64]),
            },
        ],
    };
    let exits: BTreeSet<String> = ["out_m".to_owned()].into_iter().collect();
    let fused = rerail_exec::cones::fuse_specs("morsel_cone", &[&s1, &s2], &exits).expect("fuse");
    let enc = fused.spec.encode();

    let mut r_single = TestRun::new();
    let mut r_morsel = TestRun::new();
    let mut r_morsel_jit = TestRun::new();
    for r in [&mut r_single, &mut r_morsel, &mut r_morsel_jit] {
        r.add_rel("p", 2, &p_refs, vec![(0, p_refs.len() as u32, vec![0, 1])], true);
        r.add_rel("q", 2, &q_refs, vec![(0, q_refs.len() as u32, vec![0, 1])], true);
    }
    let planned = plan_component_with_roles(&enc, &mut r_single, CLASS_LIMITS, Some(&fused.roles)).expect("plan");
    let cone_plan = ConePlan::from_comp_plan("morsel_cone", &planned.as_comp_plan()).expect("cone_plan");
    assert_eq!(cone_plan.stages.len(), 1, "streamed cone must be 1 stage so morsels partition it");
    let jit = crate::jit::CraneliftJit::new().expect("jit");

    runner::run_cone(&cone_plan, &mut r_single, &NoJit).expect("single");
    runner::run_cone_morsels(&cone_plan, &mut r_morsel, &NoJit, 4).expect("morsels generic");
    runner::run_cone_morsels(&cone_plan, &mut r_morsel_jit, &jit, 4).expect("morsels jit");
    assert_eq!(r_single.exit_rows("out_m"), r_morsel.exit_rows("out_m"), "4-morsel generic parity");
    assert_eq!(r_single.exit_rows("out_m"), r_morsel_jit.exit_rows("out_m"), "4-morsel Tier 2 JIT parity");
    assert!(r_single.exits["out_m"].n > 900);

    // 3) Width cap: `!cut` stops with error, `cut` truncates to `<= cap` and records cut!
    let mut r_stop = TestRun::new();
    r_stop.width_cap = 100;
    r_stop.width_cut = false;
    r_stop.add_rel("p", 2, &p_refs, vec![(0, p_refs.len() as u32, vec![0, 1])], true);
    r_stop.add_rel("q", 2, &q_refs, vec![(0, q_refs.len() as u32, vec![0, 1])], true);
    let err = runner::run_cone(&cone_plan, &mut r_stop, &NoJit).expect_err("must stop at width cap");
    assert!(err.to_string().contains("`out_m` reached 100 rows"), "unexpected err: {err}");

    let mut r_cut = TestRun::new();
    r_cut.width_cap = 100;
    r_cut.width_cut = true;
    r_cut.add_rel("p", 2, &p_refs, vec![(0, p_refs.len() as u32, vec![0, 1])], true);
    r_cut.add_rel("q", 2, &q_refs, vec![(0, q_refs.len() as u32, vec![0, 1])], true);
    runner::run_cone(&cone_plan, &mut r_cut, &NoJit).expect("cut must continue");
    assert_eq!(r_cut.exits["out_m"].n, 100);
    assert_eq!(r_cut.cuts, vec!["out_m".to_owned()]);
}

/// Phase 4 verification: first-class `OpPlan::TapeAxis` (scalar inlined CLIF + expanding continuations) and
/// `OpPlan::AstMatch` (linear inlined CLIF + branching packed-word VM) over a real format-16 `TapeView` block,
/// fused directly with Datalog `Probe` joins — 100% parity between generic Rust runner and Tier 2 Cranelift JIT!
#[test]
fn tape_axis_and_ast_match_jit_parity() {
    use rerail_exec::HeadInfo;
    use rerail_exec::pipeline::{
        AstInst, ConeStage, KeyPlan, OpPlan, PipelinePlan, ProbeSrc, ScanSrc, SinkPlan, TapeAxisKind, TapeCode,
        TapeHandle, TermPlan,
    };
    use rerail_join_forms::{Emit, Form};
    use rerail_tape_format::f16;
    use rerail_tape_format::newlines::Terminators;
    use rerail_tape_format::tape::{CodeTable, Entry};

    // Kind/field constants for a synthetic Python-like module AST:
    //   0: MODULE (0..10)
    //     1: CALL (0..10) [kind=10]
    //       2: IDENT "foo" (0..3) [kind=20, field=1, named]
    //       3: ARGS "(1,2)" (3..10) [kind=30, field=2, named]
    //         4: INT "1" (4..5) [kind=40, named]
    //         5: PUNCT "," (5..6) [kind=50, unnamed]
    //         6: INT "2" (6..7) [kind=40, named]
    //     7: CALL (10..20) [kind=10]
    //       8: IDENT "bar" (10..13) [kind=20, field=1, named]
    //       9: ARGS "(3)" (13..20) [kind=30, field=2, named]
    //         10: INT "3" (14..15) [kind=40, named]
    const K_MOD: u16 = 1;
    const K_CALL: u16 = 10;
    const K_IDENT: u16 = 20;
    const K_ARGS: u16 = 30;
    const K_INT: u16 = 40;
    const K_PUNCT: u16 = 50;
    const F_FUNC: u16 = 1;
    const F_ARGS: u16 = 2;

    let codes = [
        TapeCode { kind: K_MOD, field: 0, flags: 1, _pad: [0; 3] },   // code 0
        TapeCode { kind: K_CALL, field: 0, flags: 1, _pad: [0; 3] },  // code 1
        TapeCode { kind: K_IDENT, field: F_FUNC, flags: 1, _pad: [0; 3] }, // code 2
        TapeCode { kind: K_ARGS, field: F_ARGS, flags: 1, _pad: [0; 3] },  // code 3
        TapeCode { kind: K_INT, field: 0, flags: 1, _pad: [0; 3] },   // code 4
        TapeCode { kind: K_PUNCT, field: 0, flags: 0, _pad: [0; 3] }, // code 5 (unnamed!)
    ];
    let entries: Vec<Entry> = codes
        .iter()
        .map(|c| Entry { kind: c.kind, field: c.field, flags: c.flags, alias: None, classes: Vec::new() })
        .collect();
    let lang = f16::Lang::new(CodeTable::new(entries), [2, 2, 2], 1).expect("lang");
    let source = b"foo(1,2)  bar(3)    ";
    let nodes_spec: Vec<f16::Node> = vec![
        f16::Node { number: 0, start: 0, end: 20, subtree_end: 11 }, // 0: MODULE
        f16::Node { number: 1, start: 0, end: 8, subtree_end: 7 },   // 1: CALL #1
        f16::Node { number: 2, start: 0, end: 3, subtree_end: 3 },   // 2: IDENT "foo"
        f16::Node { number: 3, start: 3, end: 8, subtree_end: 7 },   // 3: ARGS "(1,2)"
        f16::Node { number: 4, start: 4, end: 5, subtree_end: 5 },   // 4: INT "1"
        f16::Node { number: 5, start: 5, end: 6, subtree_end: 6 },   // 5: PUNCT ","
        f16::Node { number: 4, start: 6, end: 7, subtree_end: 7 },   // 6: INT "2"
        f16::Node { number: 1, start: 10, end: 16, subtree_end: 11 }, // 7: CALL #2
        f16::Node { number: 2, start: 10, end: 13, subtree_end: 9 },  // 8: IDENT "bar"
        f16::Node { number: 3, start: 13, end: 16, subtree_end: 11 }, // 9: ARGS "(3)"
        f16::Node { number: 4, start: 14, end: 15, subtree_end: 11 }, // 10: INT "3"
    ];
    let written = f16::write(&lang, nodes_spec.len(), source, Terminators::Lf, 0, false, |i| nodes_spec[i])
        .expect("f16::write");
    let f16::Written::F16(tape16) = written else { panic!("expected F16") };
    let tape_bytes = tape16.as_bytes();
    let view = f16::view_in_place(tape_bytes, &lang).expect("view_in_place");

    let node_base = 100u32;
    let handle = TapeHandle {
        bytes_ptr: tape_bytes.as_ptr(),
        bytes_len: tape_bytes.len(),
        view: &view as *const _,
        cache: std::ptr::null(),
        codes_ptr: codes.as_ptr(),
        codes_len: codes.len() as u32,
        node_base,
        doc_id: 1,
    };

    // Input candidate nodes (100..111) and an interesting-callees relation {102 ("foo") -> 999, 108 ("bar") -> 777}.
    let all_nodes: Vec<[i64; 1]> = (0..11i64).map(|i| [i64::from(node_base) + i]).collect();
    let all_refs: Vec<&[i64]> = all_nodes.iter().map(|r| r.as_slice()).collect();
    let callee_tag: Vec<&[i64]> = vec![&[102, 999], &[108, 777]];

    let make_run = || {
        let mut r = TestRun::new();
        r.tapes.push(handle);
        r.add_rel("nodes", 1, &all_refs, vec![(0, all_refs.len() as u32, vec![0])], true);
        r.add_rel("callee_tag", 2, &callee_tag, vec![(0, 2, vec![0, 1])], true);
        r
    };

    let jit = crate::jit::CraneliftJit::new().expect("jit");

    // --- Test 1: Scalar `TapeAxis` (FirstChild + NextSibling + Size + Start + Parent) inlined via `rerail_clif::reads` ---
    // For every node $n: if $n has Kind==K_CALL, bind $fn = FirstChild($n), $args = NextSibling($fn),
    // $first_arg = FirstChild($args, named_only=true), $second_arg = NextSibling($first_arg, named_only=true),
    // $st = Start($second_arg) -> emit ($n, $fn, $second_arg, $st).
    // Only CALL #1 (101) has a second named arg (106, skipping unnamed PUNCT 105!), with Start = 6!
    let p_scalar = PipelinePlan {
        id: 0,
        head: 0,
        delta: None,
        rule: 0,
        nslots: 6,
        ops: vec![
            OpPlan::Scan {
                src: ScanSrc::Input(0),
                form: Form::OneRun,
                binds: vec![(0, 0)],
                consts: vec![],
                tests: vec![],
                range: None,
            },
            OpPlan::TapeAxis {
                tape: 0,
                axis: TapeAxisKind::FirstChild,
                node: KeyPlan::Slot(0),
                out: 1,
                bind: true,
                kind_filter: Some(K_IDENT),
                field_filter: Some(F_FUNC),
                named_only: true,
            },
            OpPlan::TapeAxis {
                tape: 0,
                axis: TapeAxisKind::NextSibling,
                node: KeyPlan::Slot(1),
                out: 2,
                bind: true,
                kind_filter: Some(K_ARGS),
                field_filter: Some(F_ARGS),
                named_only: true,
            },
            OpPlan::TapeAxis {
                tape: 0,
                axis: TapeAxisKind::FirstChild,
                node: KeyPlan::Slot(2),
                out: 3,
                bind: true,
                kind_filter: Some(K_INT),
                field_filter: None,
                named_only: true,
            },
            OpPlan::TapeAxis {
                tape: 0,
                axis: TapeAxisKind::NextSibling,
                node: KeyPlan::Slot(3),
                out: 4,
                bind: true,
                kind_filter: Some(K_INT),
                field_filter: None,
                named_only: true,
            },
            OpPlan::TapeAxis {
                tape: 0,
                axis: TapeAxisKind::Start,
                node: KeyPlan::Slot(4),
                out: 5,
                bind: true,
                kind_filter: None,
                field_filter: None,
                named_only: false,
            },
        ],
        step_digests: vec![],
        sink: SinkPlan::Head {
            head: 0,
            out: vec![TermPlan::Slot(0), TermPlan::Slot(1), TermPlan::Slot(4), TermPlan::Slot(5)],
            emit: Emit::Planned,
        },
        digest: 0,
    }
    .finalize();
    let cone_scalar = ConePlan {
        name: "tape_scalar".into(),
        inputs: vec![Source::Native("nodes".into())],
        heads: vec![HeadInfo {
            name: "out_scalar".into(),
            k: 4,
            types: vec![b'i'; 4],
            role: HeadRole::Exit,
            ordered: false,
            kept: false,
            lattice: None,
        }],
        first_orders: vec![vec![0, 1, 2, 3]],
        producer_writes: vec![],
        gates: vec![],
        requests: vec![],
        pipelines: vec![p_scalar],
        stages: vec![ConeStage::Acyclic { roots: vec![0] }],
        digest: 0x51a1_0001,
    };
    let mut r1_gen = make_run();
    let mut r1_jit = make_run();
    runner::run_cone(&cone_scalar, &mut r1_gen, &NoJit).expect("scalar gen");
    runner::run_cone(&cone_scalar, &mut r1_jit, &jit).expect("scalar jit");
    let want_scalar: BTreeSet<Vec<i64>> = [vec![101, 102, 106, 6]].into_iter().collect();
    assert_eq!(r1_gen.exit_rows("out_scalar"), want_scalar);
    assert_eq!(r1_jit.exit_rows("out_scalar"), want_scalar, "inlined CLIF TapeAxis parity");
    assert_eq!(jit.compiled_cones(), 1, "scalar TapeAxis cone must compile to Tier 2 JIT");

    // --- Test 2: Linear `AstMatch` (inlined CLIF!) fused directly with Datalog `Probe` on `callee_tag` ---
    let linear_prog = vec![
        AstInst::Kind(K_CALL),
        AstInst::MinSize(3),
        AstInst::SaveCursor(0),
        AstInst::FirstChild { named: false },
        AstInst::Kind(K_IDENT),
        AstInst::Field(F_FUNC),
        AstInst::Capture(0), // $callee
        AstInst::NextSibling { named: false },
        AstInst::Kind(K_ARGS),
        AstInst::Field(F_ARGS),
        AstInst::Capture(1), // $args
        AstInst::RestoreCursor(0),
        AstInst::Capture(2), // $call
        AstInst::Emit,
    ];
    assert!(AstInst::is_linear_program(&linear_prog));
    let p_linear = PipelinePlan {
        id: 0,
        head: 0,
        delta: None,
        rule: 0,
        nslots: 5,
        ops: vec![
            OpPlan::Scan {
                src: ScanSrc::Input(0),
                form: Form::OneRun,
                binds: vec![(0, 0)],
                consts: vec![],
                tests: vec![],
                range: None,
            },
            OpPlan::AstMatch {
                tape: 0,
                root: KeyPlan::Slot(0),
                program: linear_prog,
                captures: vec![(0, 1), (1, 2), (2, 3)],
                max_matches: 0,
            },
            OpPlan::Probe {
                src: ProbeSrc::Input(1),
                form: Form::SearchKeyLed,
                keys: vec![(0, KeyPlan::Slot(1))],
                binds: vec![(1, 4)],
                tests: vec![],
                range: None,
                neg: false,
                semi: false,
            },
        ],
        step_digests: vec![],
        sink: SinkPlan::Head {
            head: 0,
            out: vec![TermPlan::Slot(3), TermPlan::Slot(1), TermPlan::Slot(2), TermPlan::Slot(4)],
            emit: Emit::Planned,
        },
        digest: 0,
    }
    .finalize();
    let cone_linear = ConePlan {
        name: "ast_linear_join".into(),
        inputs: vec![Source::Native("nodes".into()), Source::Native("callee_tag".into())],
        heads: vec![HeadInfo {
            name: "out_linear".into(),
            k: 4,
            types: vec![b'i'; 4],
            role: HeadRole::Exit,
            ordered: false,
            kept: false,
            lattice: None,
        }],
        first_orders: vec![vec![0, 1, 2, 3]],
        producer_writes: vec![],
        gates: vec![],
        requests: vec![],
        pipelines: vec![p_linear],
        stages: vec![ConeStage::Acyclic { roots: vec![0] }],
        digest: 0x51a1_0002,
    };
    let mut r2_gen = make_run();
    let mut r2_jit = make_run();
    runner::run_cone(&cone_linear, &mut r2_gen, &NoJit).expect("linear ast gen");
    runner::run_cone(&cone_linear, &mut r2_jit, &jit).expect("linear ast jit");
    let want_linear: BTreeSet<Vec<i64>> = [vec![101, 102, 103, 999], vec![107, 108, 109, 777]].into_iter().collect();
    assert_eq!(r2_gen.exit_rows("out_linear"), want_linear);
    assert_eq!(r2_jit.exit_rows("out_linear"), want_linear, "inlined CLIF linear AstMatch + Probe parity");
    assert_eq!(jit.compiled_cones(), 2, "linear AstMatch + Probe cone must compile to Tier 2 JIT");

    // --- Test 3: Expanding `TapeAxis::Descendants` + Branching `AstMatch` decoded from packed `u32` transducer words ---
    // Packed words (matching `rerail_compiler::program::word`):
    //   0: KIND(K_CALL)           = 0x01 | (0 << 8) | (10 << 16)
    //   1: SAVE_CURSOR(0)         = 0x15 | (0 << 8) | (0 << 16)
    //   2: EACH_CHILD(named=1)    = 0x10 | (1 << 8) | (0 << 16)
    //   3: KIND(K_ARGS)           = 0x01 | (0 << 8) | (30 << 16)
    //   4: DESCEND(named=1)       = 0x13 | (1 << 8) | (0 << 16)
    //   5: KIND(K_INT)            = 0x01 | (0 << 8) | (40 << 16)
    //   6: CAPTURE(0)             = 0x20 | (0 << 8) | (0 << 16)
    //   7: RESTORE_CURSOR(0)      = 0x16 | (0 << 8) | (0 << 16)
    //   8: CAPTURE(1)             = 0x20 | (0 << 8) | (1 << 16)
    //   9: EMIT                   = 0x40
    let w = |op: u8, mode: u8, arg: u16| u32::from(op) | (u32::from(mode) << 8) | (u32::from(arg) << 16);
    let packed_words = vec![
        w(0x01, 0, K_CALL),
        w(0x15, 0, 0),
        w(0x10, 1, 0),
        w(0x01, 0, K_ARGS),
        w(0x13, 1, 0),
        w(0x01, 0, K_INT),
        w(0x20, 0, 0),
        w(0x16, 0, 0),
        w(0x20, 0, 1),
        w(0x40, 0, 0),
    ];
    let branch_prog = AstInst::from_packed_words(&packed_words).expect("decode packed words");
    assert!(!AstInst::is_linear_program(&branch_prog));

    let p_branch = PipelinePlan {
        id: 0,
        head: 0,
        delta: None,
        rule: 0,
        nslots: 4,
        ops: vec![
            OpPlan::Scan {
                src: ScanSrc::Input(0),
                form: Form::OneRun,
                binds: vec![(0, 0)],
                consts: vec![(0, i64::from(node_base))], // start from root MODULE (100) only!
                tests: vec![],
                range: None,
            },
            OpPlan::TapeAxis {
                tape: 0,
                axis: TapeAxisKind::Descendants,
                node: KeyPlan::Slot(0),
                out: 1,
                bind: true,
                kind_filter: Some(K_CALL),
                field_filter: None,
                named_only: true,
            },
            OpPlan::AstMatch {
                tape: 0,
                root: KeyPlan::Slot(1),
                program: branch_prog,
                captures: vec![(1, 2), (0, 3)],
                max_matches: 0,
            },
        ],
        step_digests: vec![],
        sink: SinkPlan::Head {
            head: 0,
            out: vec![TermPlan::Slot(2), TermPlan::Slot(3)],
            emit: Emit::Planned,
        },
        digest: 0,
    }
    .finalize();
    let cone_branch = ConePlan {
        name: "ast_branch_packed".into(),
        inputs: vec![Source::Native("nodes".into())],
        heads: vec![HeadInfo {
            name: "out_branch".into(),
            k: 2,
            types: vec![b'i'; 2],
            role: HeadRole::Exit,
            ordered: false,
            kept: false,
            lattice: None,
        }],
        first_orders: vec![vec![0, 1]],
        producer_writes: vec![],
        gates: vec![],
        requests: vec![],
        pipelines: vec![p_branch],
        stages: vec![ConeStage::Acyclic { roots: vec![0] }],
        digest: 0x51a1_0003,
    };
    let mut r3_gen = make_run();
    let mut r3_jit = make_run();
    runner::run_cone(&cone_branch, &mut r3_gen, &NoJit).expect("branch ast gen");
    runner::run_cone(&cone_branch, &mut r3_jit, &jit).expect("branch ast jit");
    // CALL #1 (101) has INT args 104 and 106; CALL #2 (107) has INT arg 110!
    let want_branch: BTreeSet<Vec<i64>> = [vec![101, 104], vec![101, 106], vec![107, 110]].into_iter().collect();
    assert_eq!(r3_gen.exit_rows("out_branch"), want_branch);
    assert_eq!(r3_jit.exit_rows("out_branch"), want_branch, "expanding TapeAxis + packed-word AstMatch JIT parity");
    assert_eq!(jit.compiled_cones(), 3, "branching AstMatch cone must compile to Tier 2 JIT");
}

/// Phase 5 & 6 verification:
/// 1. GPU-capable flat C-ABI planning descriptors (`ConePlan::plan_descriptors` + `choose_placement`).
/// 2. 100% GPU UKL cone execution (`gpu::run_cone_gpu`) over shared `rerail_blocks` `Facts` blocks on real GPU hardware.
/// 3. Simultaneous Hybrid CPU+GPU execution (`gpu::run_cone_hybrid`) splitting `[0..split)` onto GPU UKL and
///    `[split..N)` onto CPU SIMD Cranelift JIT / AOT concurrently over the exact same frozen `Facts` blocks, with
///    zero-copy `FactsPart` adoption + 100% bit-exact parity across 3-way join+anti-join AND `Agg(Max)`!
#[test]
fn gpu_ukl_and_simultaneous_hybrid_cpu_gpu_parity() {
    use rerail_exec::pipeline::{PLACEMENT_CPU, PLACEMENT_GPU, PLACEMENT_HYBRID, choose_placement};

    let n = 10_000i64;
    let a_data: Vec<[i64; 2]> = (0..n).map(|i| [i, i * 2]).collect();
    let b_data: Vec<[i64; 2]> = (0..n).map(|i| [i * 2, i * 3 + 1]).collect();
    let c_data: Vec<[i64; 2]> = (0..n).filter(|i| i % 2 == 0).map(|i| [i * 3 + 1, i + 42]).collect();
    let ban_data: Vec<[i64; 1]> = (0..n).filter(|i| i % 5 == 0).map(|i| [i]).collect();

    let a_refs: Vec<&[i64]> = a_data.iter().map(|r| r.as_slice()).collect();
    let b_refs: Vec<&[i64]> = b_data.iter().map(|r| r.as_slice()).collect();
    let c_refs: Vec<&[i64]> = c_data.iter().map(|r| r.as_slice()).collect();
    let ban_refs: Vec<&[i64]> = ban_data.iter().map(|r| r.as_slice()).collect();

    // out(x, w) :- a(x, y), b(y, z), c(z, w), !ban(x).
    let join_spec = ComponentSpec {
        name: "gpu_3way_anti".into(),
        lines: vec![
            SLine::Rel { name: "out".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("a".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Atom { neg: false, src: Source::Native("b".into()), args: vec![Arg::Tok(Tok::Slot(1)), Arg::Tok(Tok::Slot(2))] },
                    JoinItem::Atom { neg: false, src: Source::Native("c".into()), args: vec![Arg::Tok(Tok::Slot(2)), Arg::Tok(Tok::Slot(3))] },
                    JoinItem::Atom { neg: true, src: Source::Native("ban".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(3))]),
                ]).encode(),
                est: Est(rerail_blocks::vector![n as f64]),
            },
        ],
    };

    let make_run = || {
        let mut r = TestRun::new();
        r.add_rel("a", 2, &a_refs, vec![(0, a_refs.len() as u32, vec![0, 1])], true);
        r.add_rel("b", 2, &b_refs, vec![(0, b_refs.len() as u32, vec![0, 1])], true);
        r.add_rel("c", 2, &c_refs, vec![(0, c_refs.len() as u32, vec![0, 1])], true);
        r.add_rel("ban", 1, &ban_refs, vec![(0, ban_refs.len() as u32, vec![0])], true);
        r
    };

    let mut r_cpu = make_run();
    let enc = join_spec.encode();
    let planned = plan_component(&enc, &mut r_cpu, CLASS_LIMITS).expect("plan");
    let cone_plan = ConePlan::from_comp_plan("gpu_3way_anti", &planned.as_comp_plan()).expect("cone_plan");
    assert!(crate::gpu::is_gpu_pipeline_eligible(&cone_plan, 0), "3-way join + anti must have GPU UKL kernel");

    // 1) Verify flat C-ABI GPU-capable placement descriptors (`PlanOpDesc` + `choose_placement`).
    let descs = cone_plan.plan_descriptors(0, &[n as u32, n as u32, (n / 2) as u32, (n / 5) as u32]);
    assert_eq!(descs.len(), 4);
    assert!(descs.iter().all(|d| d.gpu_capable == 1));
    assert_eq!(choose_placement(&descs, n as u32, false, 0.5).target, PLACEMENT_CPU);
    assert_eq!(choose_placement(&descs, n as u32, true, 1.0).target, PLACEMENT_GPU);
    let hyb_dec = choose_placement(&descs, n as u32, true, 0.5);
    assert_eq!(hyb_dec.target, PLACEMENT_HYBRID);
    assert_eq!(hyb_dec.split, (n / 2) as u32);

    // 2) Run CPU AOT/generic vs CPU SIMD Cranelift JIT vs 100% GPU UKL vs Simultaneous Hybrid CPU+GPU!
    let jit = crate::jit::CraneliftJit::new().expect("jit");
    let mut r_jit = make_run();
    let mut r_gpu = make_run();
    let mut r_hyb = make_run();

    runner::run_cone(&cone_plan, &mut r_cpu, &NoJit).expect("cpu run");
    runner::run_cone(&cone_plan, &mut r_jit, &jit).expect("jit run");
    let rep_gpu = crate::gpu::run_cone_gpu(&cone_plan, &mut r_gpu, &jit).expect("gpu run");
    let rep_hyb = crate::gpu::run_cone_hybrid(&cone_plan, &mut r_hyb, &jit, 0.5).expect("hybrid run");

    let want = r_cpu.exit_rows("out");
    assert_eq!(want.len(), 4_000, "even indices not divisible by 5 => 4,000 rows");
    assert_eq!(r_jit.exit_rows("out"), want, "CPU JIT parity");
    assert_eq!(r_gpu.exit_rows("out"), want, "100% GPU UKL parity");
    assert_eq!(r_hyb.exit_rows("out"), want, "Simultaneous Hybrid CPU+GPU parity");

    if crate::gpu::gpu_available() {
        assert_eq!(rep_gpu.decision.target, PLACEMENT_GPU);
        assert_eq!(rep_gpu.gpu_rows, 4_000, "GPU must produce all 4,000 rows directly into FactsPart");
        assert_eq!(rep_hyb.decision.target, PLACEMENT_HYBRID);
        assert_eq!(rep_hyb.gpu_rows, 2_000, "Hybrid GPU half [0..5000) produces 2,000 rows");
        assert_eq!(rep_hyb.cpu_rows, 2_000, "Hybrid CPU half [5000..10000) produces 2,000 rows");
        assert_eq!(rep_hyb.merged_rows, 4_000, "Merged zero-copy output holds all 4,000 rows");
    }

    // 3) Also verify `Scan` + `Agg(Max)` on GPU UKL and Simultaneous Hybrid CPU+GPU!
    let keys_data: Vec<[i64; 1]> = (0..4_000i64).map(|i| [i]).collect();
    let vals_data: Vec<[i64; 2]> = (0..4_000i64)
        .flat_map(|i| [[i, i * 2], [i, i * 5 + 3], [i, i + 1]])
        .collect();
    let k_refs: Vec<&[i64]> = keys_data.iter().map(|r| r.as_slice()).collect();
    let v_refs: Vec<&[i64]> = vals_data.iter().map(|r| r.as_slice()).collect();

    let agg_spec = ComponentSpec {
        name: "gpu_agg_max".into(),
        lines: vec![
            SLine::Rel { name: "max_v".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("k".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                    JoinItem::Extreme {
                        op: Extreme::Max,
                        src: Source::Native("v".into()),
                        args: vec![Arg::Tok(Tok::Slot(0)), Arg::Local("v".into())],
                        col: 1,
                        out: Tok::Slot(1),
                        bound: None,
                    },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
                ]).encode(),
                est: Est(rerail_blocks::vector![4_000.0]),
            },
        ],
    };
    let make_agg_run = || {
        let mut r = TestRun::new();
        r.add_rel("k", 1, &k_refs, vec![(0, k_refs.len() as u32, vec![0])], true);
        r.add_rel("v", 2, &v_refs, vec![(0, v_refs.len() as u32, vec![0, 1])], true);
        r
    };
    let mut ra_cpu = make_agg_run();
    let mut ra_gpu = make_agg_run();
    let mut ra_hyb = make_agg_run();
    let planned_agg = plan_component(&agg_spec.encode(), &mut ra_cpu, CLASS_LIMITS).expect("plan agg");
    let cone_agg = ConePlan::from_comp_plan("gpu_agg_max", &planned_agg.as_comp_plan()).expect("cone agg");
    assert!(crate::gpu::is_gpu_pipeline_eligible(&cone_agg, 0), "Scan+Agg must have GPU UKL kernel");

    runner::run_cone(&cone_agg, &mut ra_cpu, &NoJit).expect("agg cpu");
    let _ = crate::gpu::run_cone_gpu(&cone_agg, &mut ra_gpu, &jit).expect("agg gpu");
    let rep_agg_hyb = crate::gpu::run_cone_hybrid(&cone_agg, &mut ra_hyb, &jit, 0.5).expect("agg hybrid");
    assert_eq!(ra_gpu.exit_rows("max_v"), ra_cpu.exit_rows("max_v"), "GPU Agg(Max) parity");
    assert_eq!(ra_hyb.exit_rows("max_v"), ra_cpu.exit_rows("max_v"), "Hybrid CPU+GPU Agg(Max) parity");
    if crate::gpu::gpu_available() {
        assert_eq!(rep_agg_hyb.gpu_rows, 2_000);
        assert_eq!(rep_agg_hyb.cpu_rows, 2_000);
    }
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
            shared_orders: Arc::default(),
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
            shared_orders: Arc::default(),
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
            shared_orders: Arc::default(),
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

#[test]
fn bounded_min_max_strict_and_non_strict() {
    let exec = ClassExecutor::executing(Arc::new(NoJit));
    // Group 1 has values {10, 20, 30}. Bound is 20.
    // mingt(20) [strict=true]  => 30; minge(20) [strict=false] => 20
    // maxlt(20) [strict=true]  => 10; maxle(20) [strict=false] => 20
    let run_case = |op: Extreme, strict: bool| -> BTreeSet<Vec<i64>> {
        let mut r = TestRun::new();
        r.add_rel("keys", 2, &[&[1, 20]], vec![(0, 1, vec![0, 1])], false);
        r.add_rel("vals", 2, &[&[1, 10], &[1, 20], &[1, 30]], vec![(0, 3, vec![0, 1])], false);
        let spec = ComponentSpec {
            name: "bounded_agg".into(),
            lines: vec![
                SLine::Rel { name: "out".into(), types: "ii".into(), start: SStart::Empty },
                SLine::Seed {
                    head: 0,
                    join: jspec(vec![
                        JoinItem::Atom { neg: false, src: Source::Native("keys".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                        JoinItem::Extreme {
                            op,
                            src: Source::Native("vals".into()),
                            args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Wild)],
                            col: 1,
                            out: Tok::Slot(2),
                            bound: Some((Tok::Slot(1), strict)),
                        },
                        JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(2))]),
                    ])
                    .encode(),
                    est: Est(rerail_blocks::vector![1.0]),
                },
            ],
        };
        let enc = spec.encode();
        let p = plan_component(&enc, &mut r, CLASS_LIMITS).expect("plan bounded_agg");
        let mut prep = exec.prepare(&p.as_comp_plan()).expect("prep bounded_agg");
        assert!(matches!(prep.run(&mut r).expect("run bounded_agg"), Ran::Done));
        r.exit_rows("out")
    };
    assert_eq!(run_case(Extreme::Min, true), BTreeSet::from([vec![1, 30]]), "mingt(20) must be 30");
    assert_eq!(run_case(Extreme::Min, false), BTreeSet::from([vec![1, 20]]), "minge(20) must be 20");
    assert_eq!(run_case(Extreme::Max, true), BTreeSet::from([vec![1, 10]]), "maxlt(20) must be 10");
    assert_eq!(run_case(Extreme::Max, false), BTreeSet::from([vec![1, 20]]), "maxle(20) must be 20");
}

/// Regression test: a fused cone spanning two dependent recursive SCCs (`walk`/`miss` -> `sym`, where `miss` is
/// driven by `HeadDelta(walk)` and `sym`'s seed reads `HeadFull(miss)`) must stage them into two separate
/// `ConeStage::Recursive` stages in topological order so `miss` reaches fixpoint before `sym`'s seed runs.
#[test]
fn multi_scc_cone_stages_separate_recursive_strata_in_topological_order() {
    use rerail_exec::pipeline::{ConePlan, ConeStage};

    // Stratum 1 (SCC 1): `walk` transitive closure + `miss` driven by `delta(walk)` on sink nodes.
    let s1 = ComponentSpec {
        name: "walk_scc".into(),
        lines: vec![
            SLine::Rel { name: "walk".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Rel { name: "miss".into(), types: "i".into(), start: SStart::Empty },
            // Seed: walk(n, s) :- start(n, s).
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("start".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
                ])
                .encode(),
                est: Est(rerail_blocks::vector![2.0]),
            },
            // Step: walk(n, p) :- delta(walk)(n, s), up(s, p).
            SLine::Join {
                head: 0,
                delta: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Delta(0), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Atom { neg: false, src: Source::Native("up".into()), args: vec![Arg::Tok(Tok::Slot(1)), Arg::Tok(Tok::Slot(2))] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(2))]),
                ])
                .encode(),
                whole: None,
                est: Est(rerail_blocks::vector![2.0, 2.0]),
            },
            // Delta-driven non-recursive member of SCC 1: miss(n) :- delta(walk)(n, m), top(m).
            SLine::Join {
                head: 1,
                delta: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Delta(0), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Atom { neg: false, src: Source::Native("top".into()), args: vec![Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0))]),
                ])
                .encode(),
                whole: None,
                est: Est(rerail_blocks::vector![2.0, 1.0]),
            },
        ],
    };

    // Stratum 2 (SCC 2): recursive `sym(n)` seeded from `miss(n)` and stepping along `alias(n, m)`.
    let s2 = ComponentSpec {
        name: "sym_scc".into(),
        lines: vec![
            SLine::Rel { name: "sym".into(), types: "i".into(), start: SStart::Empty },
            // Seed: sym(n) :- miss(n).
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("miss".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0))]),
                ])
                .encode(),
                est: Est(rerail_blocks::vector![2.0]),
            },
            // Step: sym(m) :- delta(sym)(n), alias(n, m).
            SLine::Join {
                head: 0,
                delta: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Delta(0), args: vec![Arg::Tok(Tok::Slot(0))] },
                    JoinItem::Atom { neg: false, src: Source::Native("alias".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(1))]),
                ])
                .encode(),
                whole: None,
                est: Est(rerail_blocks::vector![2.0, 2.0]),
            },
        ],
    };

    let exits: BTreeSet<String> = ["sym".to_owned()].into_iter().collect();
    let fused = rerail_exec::cones::fuse_specs("multi_scc", &[&s1, &s2], &exits).expect("fuse");
    let enc = fused.spec.encode();

    let mut r = TestRun::new();
    // Node 10 starts at scope 1 -> up(1, 2) -> up(2, 3), top(3) => miss(10) => sym(10) -> alias(10, 20) => sym(20).
    // Node 11 starts at scope 100 (no path to top) => not in miss/sym.
    r.add_rel("start", 2, &[&[10, 1], &[11, 100]], vec![(0, 2, vec![0, 1])], true);
    r.add_rel("up", 2, &[&[1, 2], &[2, 3]], vec![(0, 2, vec![0, 1])], true);
    r.add_rel("top", 1, &[&[3]], vec![(0, 1, vec![0])], true);
    r.add_rel("alias", 2, &[&[10, 20]], vec![(0, 2, vec![0, 1])], true);

    let planned = plan_component_with_roles(&enc, &mut r, CLASS_LIMITS, Some(&fused.roles)).expect("plan");
    let cone = ConePlan::from_comp_plan("multi_scc", &planned.as_comp_plan()).expect("cone_plan");
    let rec_stages = cone.stages.iter().filter(|s| matches!(s, ConeStage::Recursive { .. })).count();
    assert_eq!(rec_stages, 2, "dependent recursive SCCs must be staged separately: {:?}", cone.stages);

    runner::run_cone(&cone, &mut r, &NoJit).expect("run_cone");
    assert_eq!(r.exit_rows("sym"), BTreeSet::from([vec![10], vec![20]]));
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn cranelift_jit_min_rows_skips_tiny_compiles_and_reuses_warm_cache() {
    let jit = Arc::new(crate::jit::CraneliftJit::with_min_rows(1000).expect("jit"));

    let make_run = |n: i64| -> (TestRun, ComponentSpec) {
        let mut r = TestRun::new();
        let rows_owned: Vec<[i64; 2]> = (0..n).map(|i| [i, i * 2]).collect();
        let rows_ref: Vec<&[i64]> = rows_owned.iter().map(|row| row.as_slice()).collect();
        r.add_rel("a", 2, &rows_ref, vec![(0, n as u32, vec![0, 1])], true);
        let join = jspec(vec![
            JoinItem::Atom { neg: false, src: Source::Native("a".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
            JoinItem::Lt { a: Tok::Slot(0), b: Tok::Int(10), or_eq: false },
            JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
        ]);
        let cs = ComponentSpec {
            name: "jit_gate_test".into(),
            lines: vec![
                SLine::Rel { name: "out".into(), types: "ii".into(), start: SStart::Empty },
                SLine::Seed { head: 0, join: join.encode(), est: Est(rerail_blocks::vector![n as f64]) },
            ],
        };
        (r, cs)
    };

    let want: BTreeSet<Vec<i64>> = (0..10).map(|i| vec![i, i * 2]).collect();

    // 1) Small input (16 rows < 1000): skips fresh Cranelift compile, produces exact output.
    let (mut r_small, cs_small) = make_run(16);
    let planned_small = plan_component(&cs_small.encode(), &mut r_small, CLASS_LIMITS).expect("plan small");
    let exec = ClassExecutor::executing(Arc::clone(&jit) as Arc<dyn JitRegistry>);
    let mut prep = exec.prepare(&planned_small.as_comp_plan()).expect("prepare small");
    assert!(matches!(prep.run(&mut r_small).expect("run small"), Ran::Done));
    assert_eq!(r_small.exit_rows("out"), want);
    assert_eq!(jit.compiled_cones(), 0, "tiny input must not trigger fresh Tier 2 compile");
    assert_eq!(jit.compiled_steps(), 0, "tiny input must not trigger fresh Tier 1 compile");

    // 2) Large input (1024 rows >= 1000): compiles Tier 2 cone once and skips Tier 1 step compile.
    let (mut r_big, cs_big) = make_run(1024);
    let planned_big = plan_component(&cs_big.encode(), &mut r_big, CLASS_LIMITS).expect("plan big");
    let mut prep_big = exec.prepare(&planned_big.as_comp_plan()).expect("prepare big");
    assert!(matches!(prep_big.run(&mut r_big).expect("run big"), Ran::Done));
    assert_eq!(r_big.exit_rows("out"), want);
    assert_eq!(jit.compiled_cones(), 1, "large input must compile Tier 2 cone once");
    assert_eq!(jit.compiled_steps(), 0, "Tier 2 cone must not eagerly compile Tier 1 step runs");

    // 3) Subsequent small input (16 rows < 1000): reuses already-compiled Tier 2 kernel from cache.
    let (mut r_small2, cs_small2) = make_run(16);
    let planned_small2 = plan_component(&cs_small2.encode(), &mut r_small2, CLASS_LIMITS).expect("plan small2");
    let mut prep_small2 = exec.prepare(&planned_small2.as_comp_plan()).expect("prepare small2");
    assert!(matches!(prep_small2.run(&mut r_small2).expect("run small2"), Ran::Done));
    assert_eq!(r_small2.exit_rows("out"), want);
    assert_eq!(jit.compiled_cones(), 1, "cache hit must not recompile");
    assert_eq!(jit.cone_cache_hits(), 1, "small input must reuse cached Tier 2 kernel");
}

#[test]
fn held_view_fast_paths_avoid_ids_materialization_and_row_at_reads() {
    struct FastViewSource {
        rows: Vec<[i64; 3]>,
        row_at_calls: AtomicUsize,
        lookup_read_at_calls: AtomicUsize,
        test_at_calls: AtomicUsize,
        for_rows_in_calls: AtomicUsize,
    }
    impl vtab::Source for FastViewSource {
        fn columns(&self) -> Vec<String> {
            vec!["p".into(), "f".into(), "c".into()]
        }
        fn len(&self) -> usize {
            self.rows.len()
        }
        fn value(&self, row: usize, column: usize) -> i64 {
            self.rows[row][column]
        }
        fn row_at(&self, row: usize, columns: &[usize], out: &mut [i64]) {
            self.row_at_calls.fetch_add(1, Ordering::Relaxed);
            for (o, &c) in out.iter_mut().zip(columns) {
                *o = self.rows[row][c];
            }
        }
        fn indexed(&self, column: usize) -> bool {
            column == 0
        }
        fn lookup(&self, column: usize, values: &[i64]) -> Option<Vector<usize>> {
            if column != 0 {
                return None;
            }
            let mut out = Vector::new();
            for (i, r) in self.rows.iter().enumerate() {
                if values.contains(&r[0]) {
                    out.push(i);
                }
            }
            Some(out)
        }
        fn lookup_read_at(
            &self,
            column: usize,
            value: i64,
            columns: &[usize],
            _cursor: &mut vtab::ProbeCursor,
            each: &mut dyn FnMut(usize, &[i64]),
        ) -> bool {
            if column != 0 {
                return false;
            }
            self.lookup_read_at_calls.fetch_add(1, Ordering::Relaxed);
            let mut buf = [0i64; 8];
            for (i, r) in self.rows.iter().enumerate() {
                if r[0] == value {
                    for (j, &c) in columns.iter().enumerate() {
                        buf[j] = r[c];
                    }
                    each(i, &buf[..columns.len()]);
                }
            }
            true
        }
        fn test_at(
            &self,
            column: usize,
            value: i64,
            columns: &[usize],
            want: &[i64],
            _cursor: &mut vtab::ProbeCursor,
        ) -> Option<bool> {
            if column != 0 {
                return None;
            }
            self.test_at_calls.fetch_add(1, Ordering::Relaxed);
            Some(
                self.rows
                    .iter()
                    .any(|r| r[0] == value && columns.iter().zip(want).all(|(&c, &w)| r[c] == w)),
            )
        }
        fn for_rows_in(&self, range: std::ops::Range<usize>, columns: &[usize], each: &mut dyn FnMut(usize, &[i64]) -> bool) {
            self.for_rows_in_calls.fetch_add(1, Ordering::Relaxed);
            let mut buf = [0i64; 8];
            for i in range {
                for (j, &c) in columns.iter().enumerate() {
                    buf[j] = self.rows[i][c];
                }
                if !each(i, &buf[..columns.len()]) {
                    break;
                }
            }
        }
        fn estimated_matches(&self, column: usize, _batch: bool) -> usize {
            if column == 0 { 1 } else { self.rows.len() }
        }
        fn laid(&self) -> rerail_blocks::order::Laid {
            rerail_blocks::order::Laid::no_rows()
        }
    }

    let src = Arc::new(FastViewSource {
        rows: vec![[1, 100, 10], [1, 200, 99], [2, 100, 20], [3, 200, 30]],
        row_at_calls: AtomicUsize::new(0),
        lookup_read_at_calls: AtomicUsize::new(0),
        test_at_calls: AtomicUsize::new(0),
        for_rows_in_calls: AtomicUsize::new(0),
    });
    // Constant-filtered view: field(p, c) where src col 1 == 100, projecting cols [0, 2], with lazy OnceLock `ids`.
    let filtered_view = Arc::new(HeldView::new(
        Arc::clone(&src) as Arc<dyn vtab::Source>,
        rerail_blocks::vector![0, 2],
        Some(std::sync::OnceLock::new()),
        vec![(1, 100)],
        Some(Arc::from("field_100")),
    ));
    let whole_view = Arc::new(HeldView::new(
        Arc::clone(&src) as Arc<dyn vtab::Source>,
        rerail_blocks::vector![0, 1, 2],
        None,
        Vec::new(),
        Some(Arc::from("field_all")),
    ));

    let mut run = TestRun::new();
    run.add_rel("seeds", 1, &[&[1], &[2], &[3]], vec![(0, 3, vec![0])], true);
    run.rels.insert(
        "field_100".into(),
        Arc::new(HeldRel {
            name: Some("field_100".into()),
            k: 2,
            base: false,
            types: vec![b'i', b'i'],
            rows: Rows::living(2, Life::Run),
            n: 0,
            ndead: 0,
            dead: Vector::new(),
            lying: Vec::new(),
            kept: Vec::new(),
            sketches: Vec::new(),
            view: Some(Arc::clone(&filtered_view)),
            keyed: None,
            from: None,
            start: None,
            shared_orders: Arc::default(),
        }),
    );
    run.rels.insert(
        "field_all".into(),
        Arc::new(HeldRel {
            name: Some("field_all".into()),
            k: 3,
            base: true,
            types: vec![b'i', b'i', b'i'],
            rows: Rows::living(3, Life::Run),
            n: 0,
            ndead: 0,
            dead: Vector::new(),
            lying: Vec::new(),
            kept: Vec::new(),
            sketches: Vec::new(),
            view: Some(whole_view),
            keyed: None,
            from: None,
            start: None,
            shared_orders: Arc::default(),
        }),
    );

    // 1) Probe join + semi-join against lazy constant-filtered `field_100`:
    //    out_join(p, c) :- seeds(p), field_100(p, c).
    //    out_semi(p)    :- seeds(p), field_100(p, _).
    //    out_scan(p, c) :- field_all(p, 100, c).
    let cs = ComponentSpec {
        name: "held_view_fast".into(),
        lines: vec![
            SLine::Rel { name: "out_join".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Rel { name: "out_semi".into(), types: "i".into(), start: SStart::Empty },
            SLine::Rel { name: "out_scan".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("seeds".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                    JoinItem::Atom { neg: false, src: Source::Native("field_100".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
                ])
                .encode(),
                est: Est(rerail_blocks::vector![3.0, 3.0]),
            },
            SLine::Seed {
                head: 1,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("seeds".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                    JoinItem::Atom { neg: false, src: Source::Native("field_100".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Wild)] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0))]),
                ])
                .encode(),
                est: Est(rerail_blocks::vector![3.0, 3.0]),
            },
            SLine::Seed {
                head: 2,
                join: jspec(vec![
                    JoinItem::Atom {
                        neg: false,
                        src: Source::Native("field_all".into()),
                        args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Int(100)), Arg::Tok(Tok::Slot(1))],
                    },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
                ])
                .encode(),
                est: Est(rerail_blocks::vector![4.0]),
            },
        ],
    };

    let planned = plan_component(&cs.encode(), &mut run, CLASS_LIMITS).expect("plan");
    let exec = ClassExecutor::executing(Arc::new(NoJit));
    let mut prep = exec.prepare(&planned.as_comp_plan()).expect("prepare");
    assert!(matches!(prep.run(&mut run).expect("run"), Ran::Done));

    assert_eq!(run.exit_rows("out_join"), BTreeSet::from([vec![1, 10], vec![2, 20]]));
    assert_eq!(run.exit_rows("out_semi"), BTreeSet::from([vec![1], vec![2]]));
    assert_eq!(run.exit_rows("out_scan"), BTreeSet::from([vec![1, 10], vec![2, 20]]));
    assert!(
        filtered_view.ids.as_ref().unwrap().get().is_none(),
        "lazy constant-filtered HeldView::ids must NOT be materialized during probe or observe_probe"
    );
    assert_eq!(src.row_at_calls.load(Ordering::Relaxed), 0, "fast paths must not fall back to point row_at");
    assert!(src.lookup_read_at_calls.load(Ordering::Relaxed) >= 3, "probe join must use lookup_read_at");
    assert!(src.test_at_calls.load(Ordering::Relaxed) >= 3, "semi probe must use test_at");
    assert!(src.for_rows_in_calls.load(Ordering::Relaxed) >= 1, "whole view scan must use for_rows_in");
}

#[cfg(feature = "device")]
#[test]
fn general_cone_ukl_ssa_gpu_and_hybrid_parity() {
    use rerail_exec::HeadInfo;
    use rerail_exec::pipeline::{
        AggKind, AstInst, ConeStage, KeyPlan, OfPlan, OpPlan, PLACEMENT_GPU, PLACEMENT_HYBRID, PipelinePlan, ProbeSrc,
        ScanSrc, SinkPlan, TapeAxisKind, TapeCode, TapeHandle, TermPlan,
    };
    use rerail_join_forms::{Emit, Form};
    use rerail_tape_format::f16;
    use rerail_tape_format::newlines::Terminators;
    use rerail_tape_format::tape::{CodeTable, Entry};

    let _guard = AOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let jit = Arc::new(crate::jit::CraneliftJit::new().expect("cranelift jit"));

    // --- Case A: Multi-stage Streamed cone (Scan -> InSet + int Func -> Stream -> Probe + Anti + bounded Agg::Max) ---
    // Exercises shared-block `LocalOrderBlock` zero-copy probes on GPU + simultaneous Hybrid CPU+GPU!
    {
        const N: i64 = 4_096;
        let src_rows: Vec<[i64; 2]> = (0..N).map(|i| [i, (i * 5 + 1) % 31]).collect();
        let lkp_rows: Vec<[i64; 2]> = (0..N).filter(|i| i % 2 == 0).map(|i| [i, i * 3 + 7]).collect();
        let ban_rows: Vec<[i64; 1]> = (0..N).filter(|i| i % 8 == 0).map(|i| [i]).collect();
        let scr_rows: Vec<[i64; 2]> = (0..N * 2).map(|j| [j / 2, (j * 17) % 120]).collect();

        let src_refs: Vec<&[i64]> = src_rows.iter().map(|r| r.as_slice()).collect();
        let lkp_refs: Vec<&[i64]> = lkp_rows.iter().map(|r| r.as_slice()).collect();
        let ban_refs: Vec<&[i64]> = ban_rows.iter().map(|r| r.as_slice()).collect();
        let scr_refs: Vec<&[i64]> = scr_rows.iter().map(|r| r.as_slice()).collect();

        let mut tpl = TestRun::new();
        let sh = tpl.add_rel("src", 2, &src_refs, vec![(0, src_refs.len() as u32, vec![0, 1])], true);
        let lh = tpl.add_rel("lkp", 2, &lkp_refs, vec![(0, lkp_refs.len() as u32, vec![0, 1])], true);
        let bh = tpl.add_rel("ban", 1, &ban_refs, vec![(0, ban_refs.len() as u32, vec![0])], true);
        let ch = tpl.add_rel("scr", 2, &scr_refs, vec![(0, scr_refs.len() as u32, vec![0, 1])], true);

        let p0 = PipelinePlan {
            id: 0,
            head: 0,
            delta: None,
            rule: 0,
            nslots: 5,
            ops: vec![
                OpPlan::Scan {
                    src: ScanSrc::Input(0),
                    form: Form::OneRun,
                    binds: vec![(0, 0), (1, 1)],
                    consts: vec![],
                    tests: vec![],
                    range: None,
                },
                OpPlan::Func {
                    name: "mod".into(),
                    kinds: vec![OfPlan::Number, OfPlan::Number],
                    out: 2,
                    args: vec![KeyPlan::Slot(1), KeyPlan::Const(11)],
                    bind: true,
                    texts: false,
                },
                OpPlan::InSet { a: KeyPlan::Slot(2), want: true, set: vec![0, 3, 7] },
                OpPlan::Func {
                    name: "add".into(),
                    kinds: vec![OfPlan::Number, OfPlan::Number],
                    out: 3,
                    args: vec![KeyPlan::Slot(0), KeyPlan::Slot(1)],
                    bind: true,
                    texts: false,
                },
                OpPlan::Func {
                    name: "mul".into(),
                    kinds: vec![OfPlan::Number, OfPlan::Number],
                    out: 4,
                    args: vec![KeyPlan::Slot(3), KeyPlan::Const(3)],
                    bind: true,
                    texts: false,
                },
            ],
            step_digests: vec![],
            sink: SinkPlan::Stream {
                consumer: 1,
                out: vec![TermPlan::Slot(0), TermPlan::Slot(1), TermPlan::Slot(4)],
                target_binds: vec![(0, 0), (1, 1), (2, 2)],
                target_consts: vec![],
                target_tests: vec![],
            },
            digest: 0,
        }
        .finalize();
        let p1 = PipelinePlan {
            id: 1,
            head: 1,
            delta: None,
            rule: 1,
            nslots: 5,
            ops: vec![
                OpPlan::Scan {
                    src: ScanSrc::Streamed,
                    form: Form::OneRun,
                    binds: vec![(0, 0), (1, 1), (2, 2)],
                    consts: vec![],
                    tests: vec![],
                    range: None,
                },
                OpPlan::Probe {
                    src: ProbeSrc::Input(1),
                    form: Form::OneRun,
                    keys: vec![(0, KeyPlan::Slot(0))],
                    binds: vec![(1, 3)],
                    tests: vec![],
                    range: None,
                    neg: false,
                    semi: false,
                },
                OpPlan::Probe {
                    src: ProbeSrc::Input(2),
                    form: Form::OneRun,
                    keys: vec![(0, KeyPlan::Slot(0))],
                    binds: vec![],
                    tests: vec![],
                    range: None,
                    neg: true,
                    semi: false,
                },
                OpPlan::Agg {
                    src: ProbeSrc::Input(3),
                    form: Form::OneRun,
                    keys: vec![(0, KeyPlan::Slot(0))],
                    tests: vec![],
                    col: Some(1),
                    out: 4,
                    bind: true,
                    kind: AggKind::Max,
                    bound: Some((KeyPlan::Const(90), true)),
                },
            ],
            step_digests: vec![],
            sink: SinkPlan::Head {
                head: 1,
                out: vec![TermPlan::Slot(0), TermPlan::Slot(2), TermPlan::Slot(3), TermPlan::Slot(4)],
                emit: Emit::Planned,
            },
            digest: 0,
        }
        .finalize();
        let cone = ConePlan {
            name: "test_general_ukl_streamed".into(),
            inputs: vec![
                Source::Native("src".into()),
                Source::Native("lkp".into()),
                Source::Native("ban".into()),
                Source::Native("scr".into()),
            ],
            heads: vec![
                HeadInfo {
                    name: "mid".into(),
                    k: 3,
                    types: vec![b'i'; 3],
                    role: HeadRole::Streamed,
                    ordered: false,
                    kept: false,
                    lattice: None,
                },
                HeadInfo {
                    name: "out".into(),
                    k: 4,
                    types: vec![b'i'; 4],
                    role: HeadRole::Exit,
                    ordered: false,
                    kept: false,
                    lattice: None,
                },
            ],
            first_orders: vec![vec![], vec![0, 1, 2, 3]],
            producer_writes: vec![],
            gates: vec![],
            requests: vec![],
            pipelines: vec![p0, p1],
            stages: vec![ConeStage::Acyclic { roots: vec![0] }],
            digest: 0xABCD_1001,
        };

        // 1) Verify `ukl_vec` SSA lowering + SSA verifier + WGSL codegen!
        let prog = crate::ukl_cone::lower_cone_to_ukl(&cone, 0).expect("lower_cone_to_ukl Case A");
        let ssa = crate::ukl_cone::compile_ukl_cone_ssa(&prog).expect("compile_ukl_cone_ssa Case A");
        assert!(ssa.funcs >= 1 && ssa.ssa_blocks > 0 && ssa.ssa_insts > 0, "Case A SSA must be non-empty: {ssa:?}");

        let mk_run = || {
            let mut r = TestRun::new();
            r.rels.insert("src".into(), Arc::clone(&sh));
            r.rels.insert("lkp".into(), Arc::clone(&lh));
            r.rels.insert("ban".into(), Arc::clone(&bh));
            r.rels.insert("scr".into(), Arc::clone(&ch));
            r
        };

        let mut r_gen = mk_run();
        runner::run_cone(&cone, &mut r_gen, &NoJit).expect("Case A generic");
        let want = r_gen.exit_rows("out");
        assert!(!want.is_empty(), "Case A must produce rows");

        let mut r_jit = mk_run();
        runner::run_cone(&cone, &mut r_jit, &*jit).expect("Case A jit");
        assert_eq!(r_jit.exit_rows("out"), want, "Case A Cranelift JIT parity");

        let mut r_gpu = mk_run();
        let case_a_cache = crate::ukl_cone::UklConeCache::new();
        let rep_gpu = crate::gpu::run_cone_ukl_hybrid_cached(&cone, &mut r_gpu, &*jit, 1.0, &case_a_cache)
            .expect("Case A gpu");
        assert_eq!(r_gpu.exit_rows("out"), want, "Case A 100% GPU UKL parity");
        if crate::gpu::gpu_available() {
            assert_eq!(rep_gpu.decision.target, PLACEMENT_GPU, "Case A must run on GPU: {rep_gpu:?}");
            assert!(rep_gpu.gpu_rows > 0, "Case A GPU must emit rows");
            assert_eq!(case_a_cache.stats().order_builds, 3, "first run builds 3 LocalOrderBlocks");
        }

        let mut r_hyb = mk_run();
        let rep_hyb = crate::gpu::run_cone_ukl_hybrid_cached(&cone, &mut r_hyb, &*jit, 0.5, &case_a_cache)
            .expect("Case A hybrid");
        assert_eq!(r_hyb.exit_rows("out"), want, "Case A Hybrid CPU+GPU UKL parity");
        if crate::gpu::gpu_available() {
            assert_eq!(rep_hyb.decision.target, PLACEMENT_HYBRID, "Case A must run Hybrid: {rep_hyb:?}");
            assert!(rep_hyb.gpu_rows > 0 && rep_hyb.cpu_rows > 0, "Case A Hybrid must split across GPU and CPU: {rep_hyb:?}");
            let st_after = case_a_cache.stats();
            assert_eq!(st_after.order_builds, 3, "second run must NOT rebuild cached LocalOrderBlocks");
            assert_eq!(st_after.order_hits, 3, "second run must hit all 3 cached LocalOrderBlocks");
            assert_eq!(st_after.program_hits, 1, "second run must hit cached UklConeProgram");
        }
    }

    // --- Case B: `TapeAxis` (named_only scalar + expanding) & branching `AstMatch` on format-16 tape ---
    {
        const N_GROUPS: usize = 1_500; // 1 root + 1500 * 5 = 7501 nodes (> GPU placement threshold)
        // Code 0: root (kind=1, named)
        // Code 1: group/call (kind=10, named)
        // Code 2: unnamed punct token (kind=99, flags=0 -> UNNAMED!)
        // Code 3: fn name (kind=20, field=1, named)
        // Code 4: arg list (kind=30, field=2, named)
        // Code 5: arg leaf (kind=40, named)
        let codes = [
            TapeCode { kind: 1, field: 0, flags: 1, _pad: [0; 3] },
            TapeCode { kind: 10, field: 0, flags: 1, _pad: [0; 3] },
            TapeCode { kind: 99, field: 0, flags: 0, _pad: [0; 3] },
            TapeCode { kind: 20, field: 1, flags: 1, _pad: [0; 3] },
            TapeCode { kind: 30, field: 2, flags: 1, _pad: [0; 3] },
            TapeCode { kind: 40, field: 0, flags: 1, _pad: [0; 3] },
        ];
        let entries: Vec<Entry> = codes
            .iter()
            .map(|c| Entry { kind: c.kind, field: c.field, flags: c.flags, alias: None, classes: Vec::new() })
            .collect();
        let lang = f16::Lang::new(CodeTable::new(entries), [4, 2, 2], 1).expect("lang");
        let total_nodes = 1 + N_GROUPS * 5;
        let src_bytes = vec![b'x'; total_nodes * 2];
        let mut nodes_spec = Vec::with_capacity(total_nodes);
        nodes_spec.push(f16::Node { number: 0, start: 0, end: (total_nodes * 2) as u64, subtree_end: total_nodes });
        for i in 0..N_GROUPS {
            let base = 1 + i * 5;
            let p = (base * 2) as u64;
            // group node (base + 0): children are unnamed punct (base+1), fn (base+2), args (base+3 -> leaf base+4)
            nodes_spec.push(f16::Node { number: 1, start: p, end: p + 10, subtree_end: base + 5 });
            nodes_spec.push(f16::Node { number: 2, start: p, end: p + 2, subtree_end: base + 2 });
            nodes_spec.push(f16::Node { number: 3, start: p + 2, end: p + 4, subtree_end: base + 3 });
            nodes_spec.push(f16::Node { number: 4, start: p + 4, end: p + 10, subtree_end: base + 5 });
            nodes_spec.push(f16::Node { number: 5, start: p + 6, end: p + 8, subtree_end: base + 5 });
        }
        let written = f16::write(&lang, nodes_spec.len(), &src_bytes, Terminators::Lf, 0, false, |i| nodes_spec[i])
            .expect("write f16");
        let f16::Written::F16(tape16) = written else { panic!("f16") };
        let tape_bytes = tape16.as_bytes();
        let view = f16::view_in_place(tape_bytes, &lang).expect("view f16");
        let handle = TapeHandle {
            bytes_ptr: tape_bytes.as_ptr(),
            bytes_len: tape_bytes.len(),
            view: &view as *const _,
            cache: std::ptr::null(),
            codes_ptr: codes.as_ptr(),
            codes_len: codes.len() as u32,
            node_base: 100, // non-zero node_base to verify global/local offset math!
            doc_id: 7,
        };
        let all_nodes: Vec<[i64; 1]> = (0..total_nodes as i64).map(|i| [i + 100]).collect();
        let all_refs: Vec<&[i64]> = all_nodes.iter().map(|r| r.as_slice()).collect();
        let mut tpl = TestRun::new();
        let nh = tpl.add_rel("nodes", 1, &all_refs, vec![(0, total_nodes as u32, vec![0])], true);

        let mk_tape_run = || {
            let mut r = TestRun::new();
            r.tapes.push(handle);
            r.rels.insert("nodes".into(), Arc::clone(&nh));
            r
        };

        // B1: `TapeAxis` (named_only FirstChild skipping unnamed punct + NextSibling + Start + expanding Children)
        let p_axis = PipelinePlan {
            id: 0,
            head: 0,
            delta: None,
            rule: 0,
            nslots: 5,
            ops: vec![
                OpPlan::Scan {
                    src: ScanSrc::Input(0),
                    form: Form::OneRun,
                    binds: vec![(0, 0)],
                    consts: vec![],
                    tests: vec![],
                    range: None,
                },
                OpPlan::TapeAxis {
                    tape: 0,
                    axis: TapeAxisKind::Kind,
                    node: KeyPlan::Slot(0),
                    out: 1,
                    bind: true,
                    kind_filter: None,
                    field_filter: None,
                    named_only: false,
                },
                OpPlan::Eq { a: KeyPlan::Slot(1), b: KeyPlan::Const(10) },
                OpPlan::TapeAxis {
                    tape: 0,
                    axis: TapeAxisKind::FirstChild,
                    node: KeyPlan::Slot(0),
                    out: 2,
                    bind: true,
                    kind_filter: None,
                    field_filter: None,
                    named_only: true, // MUST skip unnamed code 2 and land on code 3 (kind 20)!
                },
                OpPlan::TapeAxis {
                    tape: 0,
                    axis: TapeAxisKind::NextSibling,
                    node: KeyPlan::Slot(2),
                    out: 3,
                    bind: true,
                    kind_filter: None,
                    field_filter: None,
                    named_only: true, // lands on code 4 (kind 30)
                },
                OpPlan::TapeAxis {
                    tape: 0,
                    axis: TapeAxisKind::Children,
                    node: KeyPlan::Slot(3),
                    out: 4,
                    bind: true,
                    kind_filter: None,
                    field_filter: None,
                    named_only: true, // expands to leaf code 5 (kind 40)
                },
            ],
            step_digests: vec![],
            sink: SinkPlan::Head {
                head: 0,
                out: vec![TermPlan::Slot(0), TermPlan::Slot(2), TermPlan::Slot(4)],
                emit: Emit::Planned,
            },
            digest: 0,
        }
        .finalize();
        let cone_axis = ConePlan {
            name: "test_tape_axis_ukl".into(),
            inputs: vec![Source::Native("nodes".into())],
            heads: vec![HeadInfo {
                name: "axis_out".into(),
                k: 3,
                types: vec![b'i'; 3],
                role: HeadRole::Exit,
                ordered: false,
                kept: false,
                lattice: None,
            }],
            first_orders: vec![vec![0, 1, 2]],
            producer_writes: vec![],
            gates: vec![],
            requests: vec![],
            pipelines: vec![p_axis],
            stages: vec![ConeStage::Acyclic { roots: vec![0] }],
            digest: 0xABCD_2002,
        };
        let prog_axis = crate::ukl_cone::lower_cone_to_ukl(&cone_axis, 0).expect("lower TapeAxis");
        let ssa_axis = crate::ukl_cone::compile_ukl_cone_ssa(&prog_axis).expect("ssa TapeAxis");
        assert!(ssa_axis.ssa_insts > 0, "TapeAxis SSA must be non-empty");

        let mut r_ag = mk_tape_run();
        runner::run_cone(&cone_axis, &mut r_ag, &NoJit).expect("TapeAxis cpu");
        let want_axis = r_ag.exit_rows("axis_out");
        assert_eq!(want_axis.len(), N_GROUPS, "TapeAxis must match all {N_GROUPS} groups");

        let mut r_agpu = mk_tape_run();
        let rep_agpu = crate::gpu::run_cone_ukl_hybrid(&cone_axis, &mut r_agpu, &*jit, 1.0).expect("TapeAxis gpu");
        assert_eq!(r_agpu.exit_rows("axis_out"), want_axis, "TapeAxis GPU UKL parity");
        if crate::gpu::gpu_available() {
            assert_eq!(rep_agpu.decision.target, PLACEMENT_GPU);
        }

        let mut r_ahyb = mk_tape_run();
        let rep_ahyb = crate::gpu::run_cone_ukl_hybrid(&cone_axis, &mut r_ahyb, &*jit, 0.5).expect("TapeAxis hybrid");
        assert_eq!(r_ahyb.exit_rows("axis_out"), want_axis, "TapeAxis Hybrid UKL parity");
        if crate::gpu::gpu_available() {
            assert_eq!(rep_ahyb.decision.target, PLACEMENT_HYBRID);
            assert!(rep_ahyb.gpu_rows > 0 && rep_ahyb.cpu_rows > 0);
        }

        // B2: Branching `AstMatch` (`EachChild { named: true }` + `Fork` + `Capture` + `Emit`)
        let ast_prog = vec![
            AstInst::Kind(10),                   // 0
            AstInst::Capture(0),                 // 1
            AstInst::EachChild { named: true },  // 2
            AstInst::Fork { target: 8, greedy: true }, // 3 -> branch 2 at pc=8
            AstInst::Kind(20),                   // 4
            AstInst::Field(1),                   // 5
            AstInst::Capture(1),                 // 6
            AstInst::Emit,                       // 7 (branch 1 emits [group, fn])
            AstInst::Kind(30),                   // 8 (branch 2 matches args -> leaf)
            AstInst::FirstChild { named: true }, // 9
            AstInst::Kind(40),                   // 10
            AstInst::Capture(1),                 // 11
            AstInst::Emit,                       // 12 (branch 2 emits [group, leaf])
        ];
        let p_ast = PipelinePlan {
            id: 0,
            head: 0,
            delta: None,
            rule: 0,
            nslots: 3,
            ops: vec![
                OpPlan::Scan {
                    src: ScanSrc::Input(0),
                    form: Form::OneRun,
                    binds: vec![(0, 0)],
                    consts: vec![],
                    tests: vec![],
                    range: None,
                },
                OpPlan::AstMatch {
                    tape: 0,
                    root: KeyPlan::Slot(0),
                    program: ast_prog,
                    captures: vec![(0, 1), (1, 2)],
                    max_matches: 0,
                },
            ],
            step_digests: vec![],
            sink: SinkPlan::Head {
                head: 0,
                out: vec![TermPlan::Slot(1), TermPlan::Slot(2)],
                emit: Emit::Planned,
            },
            digest: 0,
        }
        .finalize();
        let cone_ast = ConePlan {
            name: "test_branching_ast_match_ukl".into(),
            inputs: vec![Source::Native("nodes".into())],
            heads: vec![HeadInfo {
                name: "ast_out".into(),
                k: 2,
                types: vec![b'i'; 2],
                role: HeadRole::Exit,
                ordered: false,
                kept: false,
                lattice: None,
            }],
            first_orders: vec![vec![0, 1]],
            producer_writes: vec![],
            gates: vec![],
            requests: vec![],
            pipelines: vec![p_ast],
            stages: vec![ConeStage::Acyclic { roots: vec![0] }],
            digest: 0xABCD_3003,
        };
        let prog_ast = crate::ukl_cone::lower_cone_to_ukl(&cone_ast, 0).expect("lower AstMatch");
        let ssa_ast = crate::ukl_cone::compile_ukl_cone_ssa(&prog_ast).expect("ssa AstMatch");
        assert!(ssa_ast.ssa_insts > 0, "Branching AstMatch SSA must be non-empty");

        let mut r_mg = mk_tape_run();
        runner::run_cone(&cone_ast, &mut r_mg, &NoJit).expect("AstMatch cpu");
        let want_ast = r_mg.exit_rows("ast_out");
        assert_eq!(want_ast.len(), N_GROUPS * 2, "Branching AstMatch must emit 2 matches per group");

        let mut r_mj = mk_tape_run();
        runner::run_cone(&cone_ast, &mut r_mj, &*jit).expect("AstMatch jit");
        assert_eq!(r_mj.exit_rows("ast_out"), want_ast, "AstMatch JIT parity");

        let mut r_mgpu = mk_tape_run();
        let rep_mgpu = crate::gpu::run_cone_ukl_hybrid(&cone_ast, &mut r_mgpu, &*jit, 1.0).expect("AstMatch gpu");
        assert_eq!(r_mgpu.exit_rows("ast_out"), want_ast, "Branching AstMatch 100% GPU UKL parity");
        if crate::gpu::gpu_available() {
            assert_eq!(rep_mgpu.decision.target, PLACEMENT_GPU);
        }

        let mut r_mhyb = mk_tape_run();
        let rep_mhyb = crate::gpu::run_cone_ukl_hybrid(&cone_ast, &mut r_mhyb, &*jit, 0.5).expect("AstMatch hybrid");
        assert_eq!(r_mhyb.exit_rows("ast_out"), want_ast, "Branching AstMatch Hybrid UKL parity");
        if crate::gpu::gpu_available() {
            assert_eq!(rep_mhyb.decision.target, PLACEMENT_HYBRID);
            assert!(rep_mhyb.gpu_rows > 0 && rep_mhyb.cpu_rows > 0);
        }
    }
}

#[cfg(feature = "device")]
#[test]
fn gpu_planning_on_shared_block_matches_cpu_and_avoids_cross_products() {
    use rerail_exec::gpu_plan::{
        ATOM_FLAG_NEG, ATOM_FLAG_RECHECK, COL_NO_VAR, JoinAtomDesc, PLANNER_MODE_DP, PLANNER_MODE_GREEDY, PlanBlock,
        RelPlanStats, plan_block_cpu,
    };
    use rerail_exec::local::LocalOrder;
    use rerail_exec::pipeline::{PLACEMENT_HYBRID, PlanOpDesc};

    let _guard = AOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    let mk_atom = |rel_idx: u32, vars: &[Option<u8>], flags: u32| -> JoinAtomDesc {
        let mut a = JoinAtomDesc {
            rel_idx,
            arity: vars.len() as u32,
            flags,
            ..Default::default()
        };
        for (c, &v) in vars.iter().enumerate() {
            if let Some(id) = v {
                a.col_var[c] = id;
                a.var_mask |= 1u64 << id;
            } else {
                a.col_var[c] = COL_NO_VAR;
            }
        }
        a
    };

    // 1) Verify `cone_plan_ukl` itself compiles through `ukl_vec` SSA + passes SSA verifier!
    let ssa = crate::gpu_plan::compile_gpu_plan_ssa().expect("compile_gpu_plan_ssa");
    assert!(ssa.funcs >= 1 && ssa.ssa_blocks > 0 && ssa.ssa_insts > 0, "GPU planner SSA: {ssa:?}");

    // 2) Build real `RelPlanStats` directly from `HeldRel` + shared-block `LocalOrder`!
    let mut r = TestRun::new();
    let seed_data: Vec<[i64; 2]> = (0..500i64).map(|i| [i, i / 10]).collect(); // (node, doc): FD node -> doc
    let edge_data: Vec<[i64; 2]> = (0..20_000i64).map(|i| [i % 5_000, i % 4_000]).collect();
    let huge_data: Vec<[i64; 2]> = (0..100_000i64).map(|i| [i % 4_000, i % 3_000]).collect();
    let ban_data: Vec<[i64; 1]> = (0..200i64).map(|i| [i * 2]).collect();

    let seed_refs: Vec<&[i64]> = seed_data.iter().map(|x| x.as_slice()).collect();
    let edge_refs: Vec<&[i64]> = edge_data.iter().map(|x| x.as_slice()).collect();
    let huge_refs: Vec<&[i64]> = huge_data.iter().map(|x| x.as_slice()).collect();
    let ban_refs: Vec<&[i64]> = ban_data.iter().map(|x| x.as_slice()).collect();

    let h_seed = r.add_rel("seed", 2, &seed_refs, vec![(0, seed_refs.len() as u32, vec![0, 1])], true);
    let h_edge = r.add_rel("edge", 2, &edge_refs, vec![(0, edge_refs.len() as u32, vec![0, 1])], true);
    let h_huge = r.add_rel("huge", 2, &huge_refs, vec![(0, huge_refs.len() as u32, vec![0, 1])], true);
    let h_ban = r.add_rel("ban", 1, &ban_refs, vec![(0, ban_refs.len() as u32, vec![0])], true);

    let mut ord_edge = LocalOrder::key_led_with_keys(vec![0, 1], 1);
    ord_edge.sync(&h_edge.rows, 2, h_edge.n as u32);
    let mut ord_ban = LocalOrder::key_led_with_keys(vec![0], 1);
    ord_ban.sync(&h_ban.rows, 1, h_ban.n as u32);

    let mut s_seed = RelPlanStats::from_held_rel(&h_seed, &[], 1 << 1); // col 1 ($doc) FD from col 0 ($node)
    s_seed.ndv[0] = 500;
    s_seed.ndv[1] = 50;
    let mut s_edge = RelPlanStats::from_held_rel(&h_edge, &[ord_edge], 0);
    s_edge.ndv[0] = 5_000;
    s_edge.ndv[1] = 4_000;
    let mut s_huge = RelPlanStats::from_held_rel(&h_huge, &[], 0);
    s_huge.ndv[0] = 4_000;
    s_huge.ndv[1] = 3_000;
    let mut s_ban = RelPlanStats::from_held_rel(&h_ban, &[ord_ban], 0);
    s_ban.ndv[0] = 200;

    // Atoms (exact DP mode: 3 positive + 1 deferred Anti):
    //   0: huge(v2, v3) [ATOM_FLAG_RECHECK] -- disconnected if picked first or before edge!
    //   1: edge(v0, v2)                     -- connects seed(v0) -> v2
    //   2: seed(v0, v1)                     -- smallest starting atom (500 rows)
    //   3: !ban(v0) [ATOM_FLAG_NEG]         -- deferred anti-join; MUST schedule right after atom 2 binds v0!
    let atoms = vec![
        mk_atom(2, &[Some(2), Some(3)], ATOM_FLAG_RECHECK),
        mk_atom(1, &[Some(0), Some(2)], 0),
        mk_atom(0, &[Some(0), Some(1)], 0),
        mk_atom(3, &[Some(0)], ATOM_FLAG_NEG),
    ];
    let ops = vec![
        PlanOpDesc { op_tag: 0, src_rows: 100_000, sel_ppm: 1_000_000, arity: 2, gpu_capable: 1, cost_weight: 2, _pad: 0 },
        PlanOpDesc { op_tag: 1, src_rows: 100_000, sel_ppm: 500_000, arity: 1, gpu_capable: 1, cost_weight: 8, _pad: 0 },
        PlanOpDesc { op_tag: 3, src_rows: 100_000, sel_ppm: 800_000, arity: 1, gpu_capable: 1, cost_weight: 6, _pad: 0 },
    ];

    let pb = PlanBlock::build(&[s_seed, s_edge, s_huge, s_ban], &atoms, &ops, 0, 100_000, true, 0.5);
    let cpu_res = plan_block_cpu(&pb);
    // Reset result region so GPU must write it fresh in-place!
    pb.write_result(Default::default());
    let gpu_res = crate::gpu_plan::plan_block_gpu(&pb).expect("plan_block_gpu DP");

    assert_eq!(gpu_res, cpu_res, "GPU PlanBlock DP result must be bit-exact equal to CPU reference");
    assert_eq!(gpu_res.planner_mode, PLANNER_MODE_DP);
    assert_eq!(gpu_res.n_order, 4);
    assert_eq!(
        &gpu_res.order[..4],
        &[2, 3, 1, 0],
        "planner must start with seed(2), eagerly fire !ban(3) once v0 binds, then edge(1), then huge(0) last!"
    );
    assert_eq!(gpu_res.placement.target, PLACEMENT_HYBRID);
    assert_eq!(gpu_res.placement.split, 50_000);

    // 3) Greedy mode (> 8 positive atoms): 10 positive atoms + 1 deferred Anti
    let mut greedy_rels = Vec::new();
    let mut greedy_atoms = Vec::new();
    for i in 0..10u32 {
        let rows = if i == 5 { 100 } else { 10_000 + u64::from(i) * 500 };
        let mut st = RelPlanStats {
            rows,
            indexed_col_mask: 1,
            ..Default::default()
        };
        st.ndv[0] = rows.max(1);
        st.ndv[1] = (rows / 2).max(1);
        greedy_rels.push(st);
        greedy_atoms.push(mk_atom(i, &[Some(i as u8), Some((i + 1) as u8)], 0));
    }
    greedy_atoms.push(mk_atom(0, &[Some(5)], ATOM_FLAG_NEG));

    let pb_g = PlanBlock::build(&greedy_rels, &greedy_atoms, &ops, 0, 100_000, true, 1.0);
    let cpu_g = plan_block_cpu(&pb_g);
    pb_g.write_result(Default::default());
    let gpu_g = crate::gpu_plan::plan_block_gpu(&pb_g).expect("plan_block_gpu Greedy");
    assert_eq!(gpu_g, cpu_g, "GPU PlanBlock Greedy result must be bit-exact equal to CPU reference");
    assert_eq!(gpu_g.planner_mode, PLANNER_MODE_GREEDY);
    assert_eq!(gpu_g.n_order, 11);
    assert_eq!(gpu_g.order[0], 5, "greedy must pick smallest relation (atom 5) first");
    assert_eq!(gpu_g.order[1], 10, "greedy must eagerly schedule !neg(v5) right after atom 5 binds v5");
}

#[cfg(feature = "device")]
#[test]
fn batched_stratum_gpu_plan_with_flat_forest_matches_cpu() {
    use rerail_exec::gpu_plan::{
        FlatPredictNode, LIT_NEG, LIT_POS, NO_VAR, PlanBatchBlock, PlanColStat, PlanLitDesc, PlanRelStat, StepKey,
        StepSharedBuckets, eval_flat_forest, plan_batch_dp,
    };

    let _guard = AOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());

    // 1) Verify `plan_batch_ukl` compiles through `ukl_vec` SSA + passes `ssa::verify`!
    let ssa = crate::gpu_plan::compile_gpu_batch_plan_ssa().expect("compile_gpu_batch_plan_ssa");
    assert!(ssa.funcs >= 1 && ssa.ssa_blocks > 0 && ssa.ssa_insts > 0, "batched GPU planner SSA: {ssa:?}");

    // 2) Build a multi-rule stratum batch + trained `FlatPredictNode` forest:
    //    Tree: if rel_id <= 0 (r_trap), predict +4.0 log residual (~55x fanout blowup); else 0.0.
    let nodes = [
        FlatPredictNode { feature_or_leaf: 0, split_bucket: 0, right_child: 2, leaf_value: 0.0 },
        FlatPredictNode { feature_or_leaf: -1, split_bucket: 0, right_child: 0, leaf_value: 4.0 },
        FlatPredictNode { feature_or_leaf: -1, split_bucket: 0, right_child: 0, leaf_value: 0.0 },
    ];
    let roots = [0u32];

    let mut batch = PlanBatchBlock::new();
    let r_trap = batch.push_rel(PlanRelStat { rel_id: 0, arity: 2, card: 2_000, index_mask: 0b11, solving: 0, is_view: 0 });
    batch.push_col(PlanColStat { rel_id: r_trap, col: 0, ndv: 2_000, sq_x1000: 1000, const_sel_ppm: 1_000_000, flags: 0 });
    let r_safe = batch.push_rel(PlanRelStat { rel_id: 1, arity: 2, card: 4_000, index_mask: 0b11, solving: 0, is_view: 0 });
    batch.push_col(PlanColStat { rel_id: r_safe, col: 0, ndv: 4_000, sq_x1000: 1000, const_sel_ppm: 1_000_000, flags: 0 });
    let r_small = batch.push_rel(PlanRelStat { rel_id: 2, arity: 2, card: 500, index_mask: 0b11, solving: 0, is_view: 0 });
    batch.push_col(PlanColStat { rel_id: r_small, col: 0, ndv: 500, sq_x1000: 1000, const_sel_ppm: 1_000_000, flags: 0 });
    let r_neg = batch.push_rel(PlanRelStat { rel_id: 3, arity: 1, card: 1_000, index_mask: 0b1, solving: 0, is_view: 0 });
    batch.push_col(PlanColStat { rel_id: r_neg, col: 0, ndv: 1_000, sq_x1000: 1000, const_sel_ppm: 1_000_000, flags: 0 });

    // Rule 0: anchor + r_trap + r_safe (forest residual MUST flip r_safe before r_trap!)
    let rule0 = [
        PlanLitDesc { rel_id: r_small, kind: LIT_POS, arity: 2, const_sel_ppm: 1_000_000, var_mask: 0b1, const_mask: 0, arg_vars: [0, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR] },
        PlanLitDesc { rel_id: r_trap, kind: LIT_POS, arity: 2, const_sel_ppm: 1_000_000, var_mask: 0b11, const_mask: 0, arg_vars: [0, 1, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR] },
        PlanLitDesc { rel_id: r_safe, kind: LIT_POS, arity: 2, const_sel_ppm: 1_000_000, var_mask: 0b101, const_mask: 0, arg_vars: [0, 2, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR] },
    ];
    batch.push_rule(10, true, Some(0), 50, &rule0);

    // Rule 1: wide + !neg + small (MUST start with small, then !neg, then wide!)
    let rule1 = [
        PlanLitDesc { rel_id: r_safe, kind: LIT_POS, arity: 2, const_sel_ppm: 1_000_000, var_mask: 0b11, const_mask: 0, arg_vars: [0, 1, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR] },
        PlanLitDesc { rel_id: r_neg, kind: LIT_NEG, arity: 1, const_sel_ppm: 1_000_000, var_mask: 0b01, const_mask: 0, arg_vars: [0, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR] },
        PlanLitDesc { rel_id: r_small, kind: LIT_POS, arity: 2, const_sel_ppm: 1_000_000, var_mask: 0b101, const_mask: 0, arg_vars: [0, 2, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR, NO_VAR] },
    ];
    batch.push_rule(20, true, None, 51, &rule1);

    let cpu_outs = plan_batch_dp(&batch, None, |f| {
        let k = StepKey::from_features(f, StepSharedBuckets { seed: f.seed, steps: f.steps });
        eval_flat_forest(&nodes, &roots, &k.0)
    });
    let gpu_outs = crate::gpu_plan::plan_batch_gpu(&batch, &nodes, &roots).expect("plan_batch_gpu");
    assert_eq!(gpu_outs.len(), 2);
    assert_eq!(gpu_outs[0].order[..3], cpu_outs[0].order[..3], "Rule 0 GPU batch order must match CPU");
    assert_eq!(gpu_outs[0].order[..3], [0, 2, 1], "FlatPredictNode forest on GPU must flip r_safe before r_trap");
    assert_eq!(gpu_outs[1].order[..3], cpu_outs[1].order[..3], "Rule 1 GPU batch order must match CPU");
    assert_eq!(gpu_outs[1].order[..3], [2, 1, 0], "Rule 1 must schedule small -> !neg -> wide");
}

#[cfg(feature = "device")]
#[test]
fn ukl_cone_wave_multi_root_and_recursive_scc_gpu_parity() {
    use rerail_exec::HeadInfo;
    use rerail_exec::pipeline::{
        ConeStage, KeyPlan, OfPlan, OpPlan, PipelinePlan, ProbeSrc, ScanSrc, SinkPlan, TermPlan,
    };
    use rerail_join_forms::{Emit, Form};

    let _guard = AOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let jit = Arc::new(crate::jit::CraneliftJit::new().expect("cranelift jit"));
    let cache = crate::ukl_cone::UklConeCache::new();

    // --- 1) Multi-root acyclic wave cone (`UklConeWave`: 2 roots in ONE GPU command buffer) ---
    {
        let a_rows: Vec<[i64; 2]> = (0..1_024i64).map(|i| [i, i * 2]).collect();
        let b_rows: Vec<[i64; 2]> = (0..1_024i64).map(|i| [i + 500, i * 3 + 1]).collect();
        let a_refs: Vec<&[i64]> = a_rows.iter().map(|r| r.as_slice()).collect();
        let b_refs: Vec<&[i64]> = b_rows.iter().map(|r| r.as_slice()).collect();
        let mut tpl = TestRun::new();
        let ah = tpl.add_rel("a", 2, &a_refs, vec![(0, a_refs.len() as u32, vec![0, 1])], true);
        let bh = tpl.add_rel("b", 2, &b_refs, vec![(0, b_refs.len() as u32, vec![0, 1])], true);

        let p0 = PipelinePlan {
            id: 0,
            head: 0,
            delta: None,
            rule: 0,
            nslots: 3,
            ops: vec![
                OpPlan::Scan {
                    src: ScanSrc::Input(0),
                    form: Form::OneRun,
                    binds: vec![(0, 0), (1, 1)],
                    consts: vec![],
                    tests: vec![],
                    range: None,
                },
                OpPlan::Func {
                    name: "mod".into(),
                    kinds: vec![OfPlan::Number, OfPlan::Number],
                    args: vec![KeyPlan::Slot(0), KeyPlan::Const(7)],
                    out: 2,
                    bind: true,
                    texts: false,
                },
                OpPlan::InSet { a: KeyPlan::Slot(2), want: true, set: vec![0, 2] },
            ],
            step_digests: vec![],
            sink: SinkPlan::Head {
                head: 0,
                out: vec![TermPlan::Slot(0), TermPlan::Slot(1)],
                emit: Emit::Planned,
            },
            digest: 0,
        }
        .finalize();
        let p1 = PipelinePlan {
            id: 1,
            head: 0,
            delta: None,
            rule: 1,
            nslots: 3,
            ops: vec![
                OpPlan::Scan {
                    src: ScanSrc::Input(1),
                    form: Form::OneRun,
                    binds: vec![(0, 0), (1, 1)],
                    consts: vec![],
                    tests: vec![],
                    range: None,
                },
                OpPlan::Func {
                    name: "add".into(),
                    kinds: vec![OfPlan::Number, OfPlan::Number],
                    args: vec![KeyPlan::Slot(1), KeyPlan::Const(10)],
                    out: 2,
                    bind: true,
                    texts: false,
                },
            ],
            step_digests: vec![],
            sink: SinkPlan::Head {
                head: 0,
                out: vec![TermPlan::Slot(0), TermPlan::Slot(2)],
                emit: Emit::Planned,
            },
            digest: 0,
        }
        .finalize();
        let wave_cone = ConePlan {
            name: "test_multi_root_ukl_wave".into(),
            inputs: vec![Source::Native("a".into()), Source::Native("b".into())],
            heads: vec![HeadInfo {
                name: "union_out".into(),
                k: 2,
                types: vec![b'i'; 2],
                role: HeadRole::Exit,
                ordered: false,
                kept: false,
                lattice: None,
            }],
            first_orders: vec![vec![0, 1]],
            producer_writes: vec![],
            gates: vec![],
            requests: vec![],
            pipelines: vec![p0, p1],
            stages: vec![ConeStage::Acyclic { roots: vec![0, 1] }],
            digest: 0xBEEF_1111,
        };
        let mk_run = || {
            let mut r = TestRun::new();
            r.rels.insert("a".into(), Arc::clone(&ah));
            r.rels.insert("b".into(), Arc::clone(&bh));
            r
        };
        let mut r_cpu = mk_run();
        runner::run_cone(&wave_cone, &mut r_cpu, &NoJit).expect("wave cpu");
        let mut r_gpu = mk_run();
        let rep = crate::gpu::run_cone_ukl_hybrid_cached(&wave_cone, &mut r_gpu, &*jit, 1.0, &cache)
            .expect("wave gpu");
        assert_eq!(r_gpu.exit_rows("union_out"), r_cpu.exit_rows("union_out"), "multi-root wave parity");
        if crate::gpu::gpu_available() {
            assert!(rep.gpu_rows > 0, "multi-root wave must run on GPU");
        }
    }

    // --- 2) Recursive SCC transitive closure with cycle + InSet filter via `run_cone_recursive_ukl` ---
    {
        // Directed graph with cycle (0->1->2->3->1) plus chain (3->4->5) and filtered-out edge (weight 99).
        let edges: Vec<[i64; 3]> = vec![
            [0, 1, 1],
            [1, 2, 1],
            [2, 3, 2],
            [3, 1, 1], // cycle!
            [3, 4, 2],
            [4, 5, 1],
            [5, 6, 99], // filtered out by InSet {1, 2}
        ];
        let edge_refs: Vec<&[i64]> = edges.iter().map(|r| r.as_slice()).collect();
        let mut tpl = TestRun::new();
        let eh = tpl.add_rel("edge", 3, &edge_refs, vec![(0, edge_refs.len() as u32, vec![0, 1, 2])], true);

        let seed_p = PipelinePlan {
            id: 0,
            head: 0,
            delta: None,
            rule: 0,
            nslots: 3,
            ops: vec![
                OpPlan::Scan {
                    src: ScanSrc::Input(0),
                    form: Form::OneRun,
                    binds: vec![(0, 0), (1, 1), (2, 2)],
                    consts: vec![],
                    tests: vec![],
                    range: None,
                },
                OpPlan::InSet { a: KeyPlan::Slot(2), want: true, set: vec![1, 2] },
            ],
            step_digests: vec![],
            sink: SinkPlan::Head {
                head: 0,
                out: vec![TermPlan::Slot(0), TermPlan::Slot(1)],
                emit: Emit::Planned,
            },
            digest: 0,
        }
        .finalize();
        let step_p = PipelinePlan {
            id: 1,
            head: 0,
            delta: Some(0),
            rule: 1,
            nslots: 4,
            ops: vec![
                OpPlan::Scan {
                    src: ScanSrc::HeadDelta(0),
                    form: Form::OneRun,
                    binds: vec![(0, 0), (1, 1)],
                    consts: vec![],
                    tests: vec![],
                    range: None,
                },
                OpPlan::Probe {
                    src: ProbeSrc::Input(0),
                    form: Form::OneRun,
                    keys: vec![(0, KeyPlan::Slot(1))],
                    binds: vec![(1, 2), (2, 3)],
                    tests: vec![],
                    range: None,
                    neg: false,
                    semi: false,
                },
                OpPlan::InSet { a: KeyPlan::Slot(3), want: true, set: vec![1, 2] },
            ],
            step_digests: vec![],
            sink: SinkPlan::Head {
                head: 0,
                out: vec![TermPlan::Slot(0), TermPlan::Slot(2)],
                emit: Emit::Planned,
            },
            digest: 0,
        }
        .finalize();
        let rec_cone = ConePlan {
            name: "test_recursive_ukl_scc".into(),
            inputs: vec![Source::Native("edge".into())],
            heads: vec![HeadInfo {
                name: "reach".into(),
                k: 2,
                types: vec![b'i'; 2],
                role: HeadRole::Exit,
                ordered: false,
                kept: false,
                lattice: None,
            }],
            first_orders: vec![vec![0, 1]],
            producer_writes: vec![],
            gates: vec![],
            requests: vec![],
            pipelines: vec![seed_p, step_p],
            stages: vec![ConeStage::Recursive { heads: vec![0], seeds: vec![0], steps: vec![1] }],
            digest: 0xBEEF_2222,
        };
        let mk_run = || {
            let mut r = TestRun::new();
            r.rels.insert("edge".into(), Arc::clone(&eh));
            r
        };
        let mut r_cpu = mk_run();
        runner::run_cone(&rec_cone, &mut r_cpu, &NoJit).expect("rec cpu");
        let want = r_cpu.exit_rows("reach");
        assert!(want.contains(&vec![0, 5]) && !want.contains(&vec![0, 6]), "expected reachability closure");

        let mut r_gpu = mk_run();
        let rep = crate::gpu::run_cone_ukl_hybrid_cached(&rec_cone, &mut r_gpu, &*jit, 1.0, &cache)
            .expect("rec gpu");
        assert_eq!(r_gpu.exit_rows("reach"), want, "recursive SCC GPU UKL parity mismatch");
        if crate::gpu::gpu_available() {
            assert!(rep.gpu_launches >= 2, "recursive SCC must run seed + delta rounds on GPU: {rep:?}");
        }
    }

    // --- 3) Live `PlacementTracker` EWMA calibration + auto equilibrium split ---
    {
        let tr = cache.placement_tracker();
        tr.record_cpu(100_000, 1_500_000); // 15 ns/unit
        tr.record_gpu(100_000, 400_000);   // ~2 ns/unit after 200us dispatch
        let model = cache.placement_model(1);
        assert_eq!(tr.samples(), (1, 1));
        assert!(model.cpu_ns_per_unit > model.gpu_ns_per_unit, "live tracker must reflect faster GPU: {model:?}");
        let frac = model.equilibrium_gpu_fraction(100_000.0);
        assert!(frac > 0.5 && frac < 0.99, "equilibrium split must shift toward faster GPU: {frac}");
    }
}

#[test]
fn held_view_batched_read_own_and_holds_batch_dispatch_with_fallback() {
    struct BatchedSource {
        own_rows: Vec<[i64; 2]>, // (id, tag) — unique on col 0
        own_batch_calls: AtomicUsize,
        holds_batch_calls: AtomicUsize,
    }
    impl vtab::Source for BatchedSource {
        fn columns(&self) -> Vec<String> {
            vec!["id".into(), "tag".into()]
        }
        fn len(&self) -> usize {
            self.own_rows.len()
        }
        fn value(&self, row: usize, column: usize) -> i64 {
            self.own_rows[row][column]
        }
        fn indexed(&self, column: usize) -> bool {
            column == 0
        }
        fn lookup(&self, column: usize, values: &[i64]) -> Option<Vector<usize>> {
            if column != 0 {
                return None;
            }
            let mut out = Vector::new();
            for (i, r) in self.own_rows.iter().enumerate() {
                if values.contains(&r[0]) {
                    out.push(i);
                }
            }
            Some(out)
        }
        fn read_own_batch(
            &self,
            column: usize,
            values: &[i64],
            reads: &[usize],
            out: &mut [i64],
            found: &mut [u8],
            _cursor: &mut vtab::ProbeCursor,
        ) -> bool {
            if column != 0 {
                return false;
            }
            if values.is_empty() {
                return true;
            }
            self.own_batch_calls.fetch_add(1, Ordering::Relaxed);
            let m = reads.len();
            for (i, &v) in values.iter().enumerate() {
                // Force id == 3 through the `found == 2` single-lane fallback to test mixed batch + fallback!
                if v == 3 {
                    found[i] = 2;
                    continue;
                }
                if let Some(row) = self.own_rows.iter().find(|r| r[0] == v) {
                    found[i] = 1;
                    for (j, &c) in reads.iter().enumerate() {
                        out[i * m + j] = row[c];
                    }
                } else {
                    found[i] = 0;
                }
            }
            true
        }
        fn holds_batch(&self, cols: [usize; 2], pairs: &[i64], out: &mut [u8]) -> bool {
            if cols != [0, 1] {
                return false;
            }
            if pairs.is_empty() {
                return true;
            }
            self.holds_batch_calls.fetch_add(1, Ordering::Relaxed);
            for i in 0..out.len() {
                let (a, b) = (pairs[i * 2], pairs[i * 2 + 1]);
                if a == 3 {
                    out[i] = 2; // exercise single-lane fallback
                } else {
                    out[i] = u8::from(self.own_rows.iter().any(|r| r[0] == a && r[1] == b));
                }
            }
            true
        }
        fn estimated_matches(&self, column: usize, _batch: bool) -> usize {
            if column == 0 { 1 } else { self.own_rows.len() }
        }
        fn laid(&self) -> rerail_blocks::order::Laid {
            rerail_blocks::order::Laid::no_rows()
        }
    }

    let src = Arc::new(BatchedSource {
        own_rows: vec![[1, 10], [2, 20], [3, 30]],
        own_batch_calls: AtomicUsize::new(0),
        holds_batch_calls: AtomicUsize::new(0),
    });
    let view = Arc::new(HeldView::new(
        Arc::clone(&src) as Arc<dyn vtab::Source>,
        rerail_blocks::vector![0, 1],
        None,
        Vec::new(),
        Some(Arc::from("node_tag")),
    ));
    let mut run = TestRun::new();
    run.add_rel("probe_ids", 2, &[&[1, 10], &[2, 99], &[3, 30], &[4, 40]], vec![(0, 4, vec![0, 1])], true);
    run.rels.insert(
        "node_tag".into(),
        Arc::new(HeldRel {
            name: Some("node_tag".into()),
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
            shared_orders: Arc::default(),
        }),
    );

    let cs = ComponentSpec {
        name: "batched_view_test".into(),
        lines: vec![
            SLine::Rel { name: "joined".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Rel { name: "held_ok".into(), types: "ii".into(), start: SStart::Empty },
            // 1) read_own_batch probe join: joined(id, tag) :- probe_ids(id, _), node_tag(id, tag).
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("probe_ids".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Wild)] },
                    JoinItem::Atom { neg: false, src: Source::Native("node_tag".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
                ])
                .encode(),
                est: Est(rerail_blocks::vector![4.0, 4.0]),
            },
            // 2) holds_batch semi-join: held_ok(id, tag) :- probe_ids(id, tag), node_tag(id, tag).
            SLine::Seed {
                head: 1,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("probe_ids".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Atom { neg: false, src: Source::Native("node_tag".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
                ])
                .encode(),
                est: Est(rerail_blocks::vector![4.0, 4.0]),
            },
        ],
    };

    let planned = plan_component(&cs.encode(), &mut run, CLASS_LIMITS).expect("plan");
    let exec = ClassExecutor::executing(Arc::new(NoJit));
    let mut prep = exec.prepare(&planned.as_comp_plan()).expect("prepare");
    assert!(matches!(prep.run(&mut run).expect("run"), Ran::Done));

    assert_eq!(run.exit_rows("joined"), BTreeSet::from([vec![1, 10], vec![2, 20], vec![3, 30]]));
    assert_eq!(run.exit_rows("held_ok"), BTreeSet::from([vec![1, 10], vec![3, 30]]));
    assert_eq!(src.own_batch_calls.load(Ordering::Relaxed), 1, "probe join must execute in 1 read_own_batch call");
    assert_eq!(src.holds_batch_calls.load(Ordering::Relaxed), 1, "2-key semi join must execute in 1 holds_batch call");
}

#[test]
fn held_view_high_fanout_multi_key_uses_view_hash_via_for_rows_in() {
    struct HighFanoutKeptSource {
        rows: Vec<[i64; 3]>, // (doc, mod, sym)
        lookup_calls: AtomicUsize,
        for_rows_in_calls: AtomicUsize,
        sorted_rows_calls: AtomicUsize,
        by_col1: HashMap<i64, Vec<u32>>,
    }

    impl vtab::Source for HighFanoutKeptSource {
        fn columns(&self) -> Vec<String> {
            vec!["d".into(), "m".into(), "x".into()]
        }
        fn len(&self) -> usize {
            self.rows.len()
        }
        fn value(&self, row: usize, col: usize) -> i64 {
            self.rows[row][col]
        }
        fn for_rows_in(&self, range: std::ops::Range<usize>, columns: &[usize], each: &mut dyn FnMut(usize, &[i64]) -> bool) {
            self.for_rows_in_calls.fetch_add(1, Ordering::Relaxed);
            let mut buf = vec![0i64; columns.len()];
            for r in range {
                for (i, &c) in columns.iter().enumerate() {
                    buf[i] = self.rows[r][c];
                }
                if !each(r, &buf) {
                    break;
                }
            }
        }
        fn indexed(&self, _col: usize) -> bool {
            true
        }
        fn estimated_matches(&self, _col: usize, _batch: bool) -> usize {
            // Exceeds LEAD_MATCHES (8): multi-column probes must build ViewHashIndex instead of scanning candidates.
            64
        }
        fn sorts_rows(&self, col: usize) -> bool {
            col == 1
        }
        fn sorted_rows(&self, col: usize, val: i64) -> Option<&[u32]> {
            if col == 1 {
                self.sorted_rows_calls.fetch_add(1, Ordering::Relaxed);
                Some(self.by_col1.get(&val).map_or(&[][..], Vec::as_slice))
            } else {
                None
            }
        }
        fn lookup(&self, _col: usize, _vals: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> {
            self.lookup_calls.fetch_add(1, Ordering::Relaxed);
            panic!("should not fall back to allocating lookup() on high-fanout 2-key probe or sorted_rows 1-key probe");
        }
        fn laid(&self) -> rerail_blocks::order::Laid {
            rerail_blocks::order::Laid::no_rows()
        }
    }

    let mut rows = Vec::new();
    let mut by_col1: HashMap<i64, Vec<u32>> = HashMap::new();
    for x in 0..32i64 {
        let r = rows.len() as u32;
        rows.push([1, 10, x]);
        by_col1.entry(10).or_default().push(r);
    }
    let src = Arc::new(HighFanoutKeptSource {
        rows,
        lookup_calls: AtomicUsize::new(0),
        for_rows_in_calls: AtomicUsize::new(0),
        sorted_rows_calls: AtomicUsize::new(0),
        by_col1,
    });
    let view = Arc::new(HeldView::new(
        Arc::clone(&src) as Arc<dyn vtab::Source>,
        rerail_blocks::vector![0, 1, 2],
        None,
        Vec::new(),
        Some(Arc::from("ans_pub")),
    ));
    let mut run = TestRun::new();
    run.add_rel("probes", 2, &[&[10, 5], &[10, 99], &[20, 5]], vec![(0, 3, vec![0, 1])], true);
    run.add_rel("mods", 1, &[&[10], &[20]], vec![(0, 2, vec![0])], true);
    run.rels.insert(
        "ans_pub".into(),
        Arc::new(HeldRel {
            name: Some("ans_pub".into()),
            k: 3,
            base: true,
            types: vec![b'i', b'i', b'i'],
            rows: Rows::living(3, Life::Run),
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
            shared_orders: Arc::default(),
        }),
    );

    let cs = ComponentSpec {
        name: "high_fanout_view_test".into(),
        lines: vec![
            SLine::Rel { name: "multi_ok".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Rel { name: "single_ok".into(), types: "i".into(), start: SStart::Empty },
            // 1) 2-key semi-join on high-fanout KeptSource-like view: must build ViewHashIndex via `for_rows_in`.
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("probes".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Atom { neg: false, src: Source::Native("ans_pub".into()), args: vec![Arg::Tok(Tok::Wild), Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
                ])
                .encode(),
                est: Est(rerail_blocks::vector![3.0, 3.0]),
            },
            // 2) 1-key semi-join on sorted column: must use zero-alloc `sorted_rows` without calling `lookup`.
            SLine::Seed {
                head: 1,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("mods".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                    JoinItem::Atom { neg: false, src: Source::Native("ans_pub".into()), args: vec![Arg::Tok(Tok::Wild), Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Wild)] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0))]),
                ])
                .encode(),
                est: Est(rerail_blocks::vector![2.0, 2.0]),
            },
        ],
    };

    let planned = plan_component(&cs.encode(), &mut run, CLASS_LIMITS).expect("plan");
    let exec = ClassExecutor::executing(Arc::new(NoJit));
    let mut prep = exec.prepare(&planned.as_comp_plan()).expect("prepare");
    assert!(matches!(prep.run(&mut run).expect("run"), Ran::Done));

    assert_eq!(run.exit_rows("multi_ok"), BTreeSet::from([vec![10, 5]]));
    assert_eq!(run.exit_rows("single_ok"), BTreeSet::from([vec![10]]));
    assert_eq!(src.for_rows_in_calls.load(Ordering::Relaxed), 1, "2-key high-fanout probe must build ViewHashIndex via for_rows_in");
    assert_eq!(src.sorted_rows_calls.load(Ordering::Relaxed), 2, "1-key sorted probe must use zero-alloc sorted_rows");
    assert_eq!(src.lookup_calls.load(Ordering::Relaxed), 0);
}

#[test]
fn held_view_skewed_multi_key_promotes_to_view_hash_on_hub_key() {
    struct SkewedDerivedSource {
        rows: Vec<[i64; 4]>, // (m, l, m2, x) like `fwd`
        lookup_calls: AtomicUsize,
        for_rows_in_calls: AtomicUsize,
        row_at_calls: AtomicUsize,
    }

    impl vtab::Source for SkewedDerivedSource {
        fn columns(&self) -> Vec<String> {
            vec!["m".into(), "l".into(), "m2".into(), "x".into()]
        }
        fn len(&self) -> usize {
            self.rows.len()
        }
        fn value(&self, row: usize, col: usize) -> i64 {
            self.rows[row][col]
        }
        fn row_at(&self, row: usize, columns: &[usize], out: &mut [i64]) {
            self.row_at_calls.fetch_add(1, Ordering::Relaxed);
            for (o, &c) in out.iter_mut().zip(columns) {
                *o = self.rows[row][c];
            }
        }
        fn for_rows_in(&self, range: std::ops::Range<usize>, columns: &[usize], each: &mut dyn FnMut(usize, &[i64]) -> bool) {
            self.for_rows_in_calls.fetch_add(1, Ordering::Relaxed);
            let mut buf = vec![0i64; columns.len()];
            for r in range {
                for (i, &c) in columns.iter().enumerate() {
                    buf[i] = self.rows[r][c];
                }
                if !each(r, &buf) {
                    break;
                }
            }
        }
        fn indexed(&self, _col: usize) -> bool {
            true
        }
        fn estimated_matches(&self, _col: usize, _batch: bool) -> usize {
            // Small average (<= LEAD_MATCHES) hiding a skewed hub key (Zipf distribution).
            2
        }
        fn lookup(&self, col: usize, vals: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> {
            self.lookup_calls.fetch_add(1, Ordering::Relaxed);
            let mut out = rerail_blocks::vector::Vector::new();
            for (r, row) in self.rows.iter().enumerate() {
                if vals.contains(&row[col]) {
                    out.push(r);
                }
            }
            Some(out)
        }
        fn laid(&self) -> rerail_blocks::order::Laid {
            rerail_blocks::order::Laid::no_rows()
        }
    }

    // 50 rows on hub module m2=10, plus 1 row on m2=20.
    let mut rows = Vec::new();
    for x in 0..50i64 {
        rows.push([100 + x, 200 + x, 10, x]);
    }
    rows.push([900, 901, 20, 7]);
    let src = Arc::new(SkewedDerivedSource {
        rows,
        lookup_calls: AtomicUsize::new(0),
        for_rows_in_calls: AtomicUsize::new(0),
        row_at_calls: AtomicUsize::new(0),
    });
    let view = Arc::new(HeldView::new(
        Arc::clone(&src) as Arc<dyn vtab::Source>,
        rerail_blocks::vector![0, 1, 2, 3],
        None,
        Vec::new(),
        Some(Arc::from("fwd")),
    ));
    let mut run = TestRun::new();
    // 10 probes on hub module m2=10 (x=0..10), plus 1 on non-hub m2=20.
    let mut ask_rows = Vec::new();
    for x in 0..10i64 {
        ask_rows.push([10, x, 1000 + x]);
    }
    ask_rows.push([20, 7, 2000]);
    let ask_refs: Vec<&[i64]> = ask_rows.iter().map(|r| &r[..]).collect();
    run.add_rel("asked", 3, &ask_refs, vec![(0, ask_rows.len() as u32, vec![0, 1, 2])], true);
    run.rels.insert(
        "fwd".into(),
        Arc::new(HeldRel {
            name: Some("fwd".into()),
            k: 4,
            base: true,
            types: vec![b'i', b'i', b'i', b'i'],
            rows: Rows::living(4, Life::Run),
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
            shared_orders: Arc::default(),
        }),
    );

    let cs = ComponentSpec {
        name: "skewed_hub_promotion_test".into(),
        lines: vec![
            SLine::Rel { name: "out".into(), types: "iii".into(), start: SStart::Empty },
            // out(m, l, q) :- asked(m2, x, q), fwd(m, l, m2, x).
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("asked".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1)), Arg::Tok(Tok::Slot(2))] },
                    JoinItem::Atom { neg: false, src: Source::Native("fwd".into()), args: vec![Arg::Tok(Tok::Slot(3)), Arg::Tok(Tok::Slot(4)), Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(3)), HeadTok::Tok(Tok::Slot(4)), HeadTok::Tok(Tok::Slot(2))]),
                ])
                .encode(),
                est: Est(rerail_blocks::vector![11.0, 11.0]),
            },
        ],
    };

    let planned = plan_component(&cs.encode(), &mut run, CLASS_LIMITS).expect("plan");
    let exec = ClassExecutor::executing(Arc::new(NoJit));
    let mut prep = exec.prepare(&planned.as_comp_plan()).expect("prepare");
    assert!(matches!(prep.run(&mut run).expect("run"), Ran::Done));

    let mut expected = BTreeSet::new();
    for x in 0..10i64 {
        expected.insert(vec![100 + x, 200 + x, 1000 + x]);
    }
    expected.insert(vec![900, 901, 2000]);
    assert_eq!(run.exit_rows("out"), expected);
    assert_eq!(src.for_rows_in_calls.load(Ordering::Relaxed), 1, "must promote to ViewHashIndex once on hub key");
    assert_eq!(src.lookup_calls.load(Ordering::Relaxed), 1, "must only call lookup once before promoting");
    assert_eq!(src.row_at_calls.load(Ordering::Relaxed), 11, "must read only the 11 matched rows, never the 50-row hub bucket");
}

#[test]
fn held_view_shared_in_block_index_reused_across_runs() {
    use rerail_logic_core::code_rule_dsl::facts::vtab::Relation;

    let mut rel_raw = Relation::new(&["p", "k", "v"], rerail_blocks::order::Order::on(0, &[]));
    // High-fanout on col 0 (20 rows for p=1) and col 1 (20 rows for k=10), unique on (p, k).
    let mut flat = Vec::new();
    for p in 1..=20i64 {
        for k in 1..=20i64 {
            flat.push([p, k, p * 1000 + k]);
        }
    }
    for r in &flat {
        rel_raw.push(r);
    }
    let rel_src = Arc::new(rel_raw);
    let ib = vtab::Source::in_block(&*rel_src).expect("Relation::in_block");
    assert!(ib.relation().find_index_from(&[0, 1], 0, ib.rows).is_none(), "no block index before first run");

    let view = Arc::new(HeldView::new(
        Arc::clone(&rel_src) as Arc<dyn vtab::Source>,
        rerail_blocks::vector![0, 1, 2],
        None,
        Vec::new(),
        Some(Arc::from("py_names__asked_at")),
    ));

    let make_run = |probes: &[&[i64]]| {
        let mut run = TestRun::new();
        run.add_rel("probes", 2, probes, vec![(0, probes.len() as u32, vec![0, 1])], true);
        run.rels.insert(
            "py_names__asked_at".into(),
            Arc::new(HeldRel {
                name: Some("py_names__asked_at".into()),
                k: 3,
                base: true,
                types: vec![b'i', b'i', b'i'],
                rows: Rows::living(3, Life::Run),
                n: 0,
                ndead: 0,
                dead: Vector::new(),
                lying: Vec::new(),
                kept: Vec::new(),
                sketches: Vec::new(),
                view: Some(Arc::clone(&view)),
                keyed: None,
                from: None,
                start: None,
                shared_orders: Arc::default(),
            }),
        );
        run
    };

    let cs = ComponentSpec {
        name: "shared_block_view_test".into(),
        lines: vec![
            SLine::Rel { name: "joined".into(), types: "iii".into(), start: SStart::Empty },
            SLine::Rel { name: "semi".into(), types: "ii".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("probes".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Atom { neg: false, src: Source::Native("py_names__asked_at".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1)), Arg::Tok(Tok::Slot(2))] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1)), HeadTok::Tok(Tok::Slot(2))]),
                ])
                .encode(),
                est: Est(rerail_blocks::vector![2.0, 2.0]),
            },
            SLine::Seed {
                head: 1,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("probes".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1))] },
                    JoinItem::Atom { neg: false, src: Source::Native("py_names__asked_at".into()), args: vec![Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(1)), Arg::Tok(Tok::Wild)] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(1))]),
                ])
                .encode(),
                est: Est(rerail_blocks::vector![2.0, 2.0]),
            },
        ],
    };

    // Run 1: builds shared in-block index on [0, 1].
    let mut run1 = make_run(&[&[3, 7], &[99, 1]]);
    let planned1 = plan_component(&cs.encode(), &mut run1, CLASS_LIMITS).expect("plan1");
    let exec = ClassExecutor::executing(Arc::new(NoJit));
    let mut prep1 = exec.prepare(&planned1.as_comp_plan()).expect("prep1");
    assert!(matches!(prep1.run(&mut run1).expect("run1"), Ran::Done));
    assert_eq!(run1.exit_rows("joined"), BTreeSet::from([vec![3, 7, 3007]]));
    assert_eq!(run1.exit_rows("semi"), BTreeSet::from([vec![3, 7]]));
    let idx_after_run1 = ib
        .relation()
        .find_index_from(&[0, 1], 0, ib.rows)
        .expect("run 1 must build shared in-block hash index on [0, 1]");

    // Run 2 (separate chunk / ConeRuntimeCtx): reuses the exact same in-block index lock-free!
    let mut run2 = make_run(&[&[15, 19], &[1, 99]]);
    let planned2 = plan_component(&cs.encode(), &mut run2, CLASS_LIMITS).expect("plan2");
    let mut prep2 = exec.prepare(&planned2.as_comp_plan()).expect("prep2");
    assert!(matches!(prep2.run(&mut run2).expect("run2"), Ran::Done));
    assert_eq!(run2.exit_rows("joined"), BTreeSet::from([vec![15, 19, 15019]]));
    assert_eq!(run2.exit_rows("semi"), BTreeSet::from([vec![15, 19]]));
    assert_eq!(ib.relation().find_index_from(&[0, 1], 0, ib.rows), Some(idx_after_run1));
}

#[test]
fn held_rel_shared_orders_reused_across_chunks_and_aot() {
    // Build a multi-part / non-single-lying `HeldRel` (like a cross-chunk `py_names` export unwrapped from `Derived`)
    // and verify that two independent chunk runs (via AOT & generic paths) share the exact same `Arc<LocalOrder>`.
    let mut rows = Rows::living(3, rerail_logic_core::code_rule_dsl::facts::rows::Life::Run);
    for a in 0..40i64 {
        rows.extend_from_slice(&[a, (a * 7) % 13, a * 100]);
    }
    let frozen_rows = rows.freeze(40);
    let shared_export = Arc::new(HeldRel {
        name: Some("py_names__denotes".into()),
        k: 3,
        base: false,
        types: vec![b'i', b'i', b'i'],
        rows: frozen_rows,
        n: 40,
        ndead: 0,
        dead: Vector::new(),
        lying: Vec::new(), // multi-run / unsorted on col 1 -> forces `LocalOrder`
        kept: Vec::new(),
        sketches: Vec::new(),
        view: None,
        keyed: None,
        from: None,
        start: None,
        shared_orders: Arc::default(),
    });

    let make_run = |probe_rows: &[&[i64]]| {
        let mut run = TestRun::new();
        run.add_rel("probes", 1, probe_rows, vec![(0, probe_rows.len() as u32, vec![0])], true);
        // Clone the `HeldRel` as `bind_input` does across separate chunks (sharing `shared_orders`).
        run.rels.insert("py_names__denotes".into(), Arc::new((*shared_export).clone()));
        run
    };

    let cs = ComponentSpec {
        name: "shared_order_test".into(),
        lines: vec![
            SLine::Rel { name: "out".into(), types: "iii".into(), start: SStart::Empty },
            SLine::Seed {
                head: 0,
                join: jspec(vec![
                    JoinItem::Atom { neg: false, src: Source::Native("probes".into()), args: vec![Arg::Tok(Tok::Slot(0))] },
                    JoinItem::Atom { neg: false, src: Source::Native("py_names__denotes".into()), args: vec![Arg::Tok(Tok::Slot(1)), Arg::Tok(Tok::Slot(0)), Arg::Tok(Tok::Slot(2))] },
                    JoinItem::Head(vec![HeadTok::Tok(Tok::Slot(1)), HeadTok::Tok(Tok::Slot(0)), HeadTok::Tok(Tok::Slot(2))]),
                ])
                .encode(),
                est: Est(rerail_blocks::vector![2.0, 4.0]),
            },
        ],
    };

    let exec = ClassExecutor::executing(Arc::new(NoJit));

    // Chunk 1 builds and caches the `LocalOrder` on col 1 inside `shared_orders`.
    let mut run1 = make_run(&[&[3]]);
    let planned1 = plan_component(&cs.encode(), &mut run1, CLASS_LIMITS).expect("plan1");
    let mut prep1 = exec.prepare(&planned1.as_comp_plan()).expect("prep1");
    assert!(matches!(prep1.run(&mut run1).expect("run1"), Ran::Done));
    let expected_3: BTreeSet<Vec<i64>> = (0..40i64).filter(|&a| (a * 7) % 13 == 3).map(|a| vec![a, 3, a * 100]).collect();
    assert_eq!(run1.exit_rows("out"), expected_3);

    let ord_after_1 = shared_export
        .get_or_build_order(&[1], None, false)
        .expect("order on col 1 must be cached");
    let ptr_after_1 = Arc::as_ptr(&ord_after_1);

    // Chunk 2 (fresh `ConeRuntimeCtx` and cloned `HeldRel`) must reuse the exact same `Arc<LocalOrder>`.
    let mut run2 = make_run(&[&[5]]);
    let planned2 = plan_component(&cs.encode(), &mut run2, CLASS_LIMITS).expect("plan2");
    let mut prep2 = exec.prepare(&planned2.as_comp_plan()).expect("prep2");
    assert!(matches!(prep2.run(&mut run2).expect("run2"), Ran::Done));
    let expected_5: BTreeSet<Vec<i64>> = (0..40i64).filter(|&a| (a * 7) % 13 == 5).map(|a| vec![a, 5, a * 100]).collect();
    assert_eq!(run2.exit_rows("out"), expected_5);

    let ord_after_2 = shared_export
        .get_or_build_order(&[1], None, false)
        .expect("order on col 1 still cached");
    assert_eq!(Arc::as_ptr(&ord_after_2), ptr_after_1, "chunk 2 must reuse chunk 1's shared LocalOrder");
}

#[test]
fn placement_tracker_samples_live_load_and_batches_wave_amortization() {
    let tracker = crate::ukl_cone::PlacementTracker::default();
    tracker.record_cpu(10_000, 200_000); // 20 ns/unit
    tracker.record_gpu(10_000, 230_000); // ~3 ns/unit after 200 us dispatch floor
    let m1 = tracker.snapshot(1);
    let m4 = tracker.snapshot(4);
    assert!(m1.machine_load >= 1.0 && m1.machine_load <= 16.0, "live machine_load in bounds: {}", m1.machine_load);
    assert_eq!(m1.wave_batch_size, 1);
    assert_eq!(m4.wave_batch_size, 4);
    // Wave batching (4 cones sharing one GPU Pass) amortizes dispatch latency and raises equilibrium GPU share.
    let f1 = m1.equilibrium_gpu_fraction(15_000.0);
    let f4 = m4.equilibrium_gpu_fraction(15_000.0);
    assert!(f4 >= f1, "wave batching must not lower GPU share: f1={f1}, f4={f4}");
}

#[test]
fn multi_root_acyclic_cone_wave_matches_cpu_with_dedup_parity() {
    use rerail_exec::HeadInfo;
    use rerail_exec::pipeline::{
        ConeStage, KeyPlan, OpPlan, PipelinePlan, ProbeSrc, ScanSrc, SinkPlan, TermPlan,
    };
    use rerail_join_forms::{Emit, Form};

    let _guard = AOT_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let jit = Arc::new(NoJit);
    let cache = crate::ukl_cone::UklConeCache::new();

    // Two overlapping Scan+Probe roots writing to the SAME Exit head (testing union + dedup via `GpuConeWave`).
    let a_rows: Vec<[i64; 2]> = (0..512i64).map(|i| [i, i % 64]).collect();
    let b_rows: Vec<[i64; 2]> = (256..768i64).map(|i| [i, i % 64]).collect();
    let c_rows: Vec<[i64; 2]> = (0..64i64).map(|k| [k, k * 10 + 1]).collect();
    let a_refs: Vec<&[i64]> = a_rows.iter().map(|r| r.as_slice()).collect();
    let b_refs: Vec<&[i64]> = b_rows.iter().map(|r| r.as_slice()).collect();
    let c_refs: Vec<&[i64]> = c_rows.iter().map(|r| r.as_slice()).collect();

    let make_run = || {
        let mut r = TestRun::new();
        r.add_rel("a", 2, &a_refs, vec![(0, a_refs.len() as u32, vec![0, 1])], true);
        r.add_rel("b", 2, &b_refs, vec![(0, b_refs.len() as u32, vec![0, 1])], true);
        r.add_rel("c", 2, &c_refs, vec![(0, c_refs.len() as u32, vec![0, 1])], true);
        r
    };

    let make_pipe = |id: usize, scan_inp: usize| {
        PipelinePlan {
            id,
            head: 0,
            delta: None,
            rule: id,
            nslots: 3,
            ops: vec![
                OpPlan::Scan {
                    src: ScanSrc::Input(scan_inp),
                    form: Form::OneRun,
                    binds: vec![(0, 0), (1, 1)],
                    consts: vec![],
                    tests: vec![],
                    range: None,
                },
                OpPlan::Probe {
                    src: ProbeSrc::Input(2),
                    form: Form::OneRun,
                    keys: vec![(0, KeyPlan::Slot(1))],
                    binds: vec![(1, 2)],
                    tests: vec![],
                    range: None,
                    neg: false,
                    semi: false,
                },
            ],
            step_digests: vec![],
            sink: SinkPlan::Head {
                head: 0,
                out: vec![TermPlan::Slot(0), TermPlan::Slot(2)],
                emit: Emit::Planned,
            },
            digest: 0,
        }
        .finalize()
    };

    let cone = ConePlan {
        name: "test_multi_root_gpu_wave_dedup".into(),
        inputs: vec![Source::Native("a".into()), Source::Native("b".into()), Source::Native("c".into())],
        heads: vec![HeadInfo {
            name: "u".into(),
            k: 2,
            types: vec![b'i'; 2],
            role: HeadRole::Exit,
            ordered: false,
            kept: false,
            lattice: None,
        }],
        first_orders: vec![vec![0, 1]],
        producer_writes: vec![],
        pipelines: vec![make_pipe(0, 0), make_pipe(1, 1)],
        stages: vec![ConeStage::Acyclic { roots: vec![0, 1] }],
        gates: vec![],
        requests: vec![],
        digest: 0xBEEF_2222,
    };

    let mut cpu_run = make_run();
    crate::runner::run_cone(&cone, &mut cpu_run, &*jit).expect("cpu run");
    let expected = cpu_run.exit_rows("u");
    assert_eq!(expected.len(), 768, "0..768 deduplicated union");

    let mut wave_run = make_run();
    let model = cache.placement_model(2);
    let rep = crate::gpu::run_cone_hybrid_with_model_cached(
        &cone,
        &mut wave_run,
        &*jit,
        Some(1.0),
        &model,
        false,
        &cache,
    )
    .expect("wave run");
    assert_eq!(wave_run.exit_rows("u"), expected, "GpuConeWave union must match CPU bit-for-bit (rep={rep:?})");
}

#[test]
fn placement_tracker_seeds_from_cost_model_predictions_without_clobbering_ewma() {
    let cache = crate::ukl_cone::UklConeCache::new();
    let tr = cache.placement_tracker();
    assert_eq!(tr.seeded_version(), 0);

    // Seed from `PlacementModel::from_predictions` (simulating `rerail_accel::cost_model::predict_batch`):
    // 65,536 units taking 1.31 ms CPU (20 ns/unit at load=1), 0.15 ms GPU wall (150 us dispatch), 42 us GPU host CPU.
    let seeded = rerail_exec::pipeline::PlacementModel::from_predictions(0.00131072, 0.00025, 0.000042, 65_536.0, 1.0, 1);
    assert!(cache.seed_placement_model(seeded, 1), "first non-zero version seeds tracker");
    assert!(!cache.seed_placement_model(seeded, 1), "same version is a fast no-op");
    assert_eq!(tr.seeded_version(), 1);

    let snap = cache.placement_model(1);
    assert!((snap.gpu_dispatch_us - seeded.gpu_dispatch_us).abs() < 0.01);
    assert!((snap.host_cpu_dispatch_us - seeded.host_cpu_dispatch_us).abs() < 0.01);
    assert!((snap.cpu_ns_per_unit - seeded.cpu_ns_per_unit).abs() < 0.01);
    assert!((snap.gpu_ns_per_unit - seeded.gpu_ns_per_unit).abs() < 0.01);

    // Once live EWMA samples arrive, a newer CostModel version updates dispatch latencies without erasing live rates.
    tr.record_cpu(4_096, 4_096 * 30);
    let after_ewma = cache.placement_model(1);
    assert!((after_ewma.cpu_ns_per_unit - 30.0).abs() < 0.1);

    let seeded_v2 = rerail_exec::pipeline::PlacementModel::from_predictions(0.00065536, 0.00012, 0.000025, 65_536.0, 1.0, 1);
    assert!(cache.seed_placement_model(seeded_v2, 2), "newer version updates dispatch latencies");
    let snap2 = cache.placement_model(1);
    assert!((snap2.gpu_dispatch_us - seeded_v2.gpu_dispatch_us).abs() < 0.01);
    assert!((snap2.host_cpu_dispatch_us - seeded_v2.host_cpu_dispatch_us).abs() < 0.01);
    assert!((snap2.cpu_ns_per_unit - 30.0).abs() < 0.1, "live CPU EWMA sample must be preserved");
}
