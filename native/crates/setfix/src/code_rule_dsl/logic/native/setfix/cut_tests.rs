//! Decision 0206: a probe's work budget, its cut at a delta row, and the wave going on from there.
use rerail_blocks::vector::Vector;
use super::spec::hex;
use super::*;

/// Serializes tests that trigger cuts or read the process-global `left_read_in_order` / `morsels_walked` counters.
fn serial_cut_counter() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn connection() -> Connection {
    let path = crate::code_rule_dsl::fixtures::temp();
    drop(crate::content_store::ContentStore::open(&path).unwrap());
    let db = Connection::open(path).unwrap();
    crate::code_rule_dsl::logic::native::register(&db).unwrap();
    db
}

/// A test of the walk's cut (decision 0206), run by setfix's walk: decision 0724's classes count their work as their
/// lookups and rows (`class_site::class_work`), so a class reaches none of these budgets and makes no cut.
fn walked(test: fn()) {
    with_join_classes(false, test)
}

fn pairs(db: &Connection, sql: &str) -> Vec<(i64, i64)> {
    db.prepare(sql).unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap()
}

/// Decision 0206: a probe that spends its budget is cut at the delta row it is at, and its wave goes on from there
/// with the probe's body as it is then (here another order), over only the rows it left: the fixpoint is the
/// unlimited run's, and no row is read twice.
#[test]
fn a_probe_cut_at_its_budget_hands_its_rows_left_to_another_order() {
    let _guard = serial_cut_counter();
    // The rule's join class (decision 0724): it cuts between the windows of its scan.
    super::with_join_classes(true, || {
        let edges: Vec<String> = (0..300).flat_map(|i| [format!("({i}, {})", i + 1), format!("({i}, {})", (i * 7) % 300)]).collect();
        let setup = |db: &Connection| {
            db.execute_batch(&format!("CREATE TABLE edge(c0, c1); INSERT INTO edge VALUES {};\nCREATE TABLE path(c0, c1); INSERT INTO path SELECT c0, c1 FROM edge;\nCREATE TABLE node(c0); INSERT INTO node SELECT DISTINCT c1 FROM edge;", edges.join(", "))).unwrap();
        };
        let input = format!("t:b:{}:{}:ii", hex("edge"), hex("c0, c1"));
        // Semi-naive, not as a closure (decision 0098 §1): the probe's waves are what is cut.
        closure::semi_naive_here(true);
        let node = format!("t:b:{}:{}:i", hex("node"), hex("c0"));
        let delta_first = format!("pos d0 v0 v1\npos {input} v1 v2\npos {node} v2\nhead v0 v2");
        let edge_first = format!("pos {input} v1 v2\npos d0 v0 v1\npos {node} v2\nhead v0 v2");
        let spec = format!("name cut\nrel path ii\njoin 0 0 {}", hex(&delta_first));
        let rows = |db: &Connection| -> Vec<(i64, i64)> { pairs(db, "SELECT DISTINCT c0, c1 FROM path ORDER BY c0, c1") };
        let whole = {
            let db = connection();
            setup(&db);
            open(&db, &spec).unwrap();
            assert_eq!(run(&db, "cut", 0).unwrap().split_whitespace().last(), Some("1"));
            close(&db, "cut").unwrap();
            rows(&db)
        };
        let db = connection();
        setup(&db);
        open(&db, &spec).unwrap();
        let component = set_budgets;
        component(&db, "cut", &[(0, Some(300))]).unwrap();
        let report = run(&db, "cut", 1).unwrap();
        assert_eq!(report.split_whitespace().last(), Some("5"), "cut: {report}");
        let cut = take_cut(&db, "cut").unwrap().expect("a cut");
        let n0: i64 = db.query_row("SELECT COUNT(*) FROM (SELECT DISTINCT c0, c1 FROM path)", [], |r| r.get(0)).unwrap();
        assert!(cut.led && cut.done > 0 && cut.left > 0 && (cut.done + cut.left) as i64 == n0, "{cut:?} of {n0}");
        let first: i64 = step_counts(&db, "cut").unwrap()[0][0].1;
        // The same order again over its rows left, to the wave's end: each delta row read once. The class cuts between
        // the windows of its scan (each sized to the budget left), so no row is read twice; the walk read its cut row
        // twice.
        let report = run(&db, "cut", 1).unwrap();
        assert_eq!(report.split_whitespace().last(), Some("0"), "the wave finished: {report}");
        let then: i64 = step_counts(&db, "cut").unwrap()[0][0].1;
        assert_eq!(first + then, n0, "{cut:?}: {first} + {then}");
        // A cut again in the next wave, then another order over the rows left, to the fixpoint.
        component(&db, "cut", &[(0, Some(200))]).unwrap();
        let report = run(&db, "cut", 0).unwrap();
        assert_eq!(report.split_whitespace().last(), Some("5"), "cut: {report}");
        assert!(take_cut(&db, "cut").unwrap().is_some_and(|c| c.left > 0));
        // Decision 0207: trials over a sample of the rows the cut left. Both orders make the same rows from it, at their
        // own work; a budget under that work cuts the trial. Nothing is added, and the probe's counts are as they were.
        let other_spec = JoinSpec::parse(&edge_first).unwrap().encode();
        // Read (and so reset) the counts first: trials leave them at nothing.
        step_counts(&db, "cut").unwrap();
        let own = trial(&db, "cut", 0, None, None, 64, u64::MAX / 2).unwrap().expect("a trial of its own body");
        let swapped = trial(&db, "cut", 0, Some(other_spec.get()), None, 64, u64::MAX / 2).unwrap().expect("the delta is placed in the other order");
        assert!(!own.cut && !swapped.cut && own.rows == swapped.rows && own.rows <= 64 && own.rows > 0, "{own:?} {swapped:?}");
        assert_eq!(own.made, swapped.made, "the same rows from the same sample: {own:?} {swapped:?}");
        assert_ne!(own.work, swapped.work);
        let short = trial(&db, "cut", 0, Some(other_spec.get()), None, 64, swapped.work / 2).unwrap().unwrap();
        assert!(short.cut && short.work <= swapped.work / 2 + 1, "{short:?}");
        assert!(step_counts(&db, "cut").unwrap()[0].iter().all(|&(a, b)| a == 0 && b == 0), "the probe's counts are as they were");
        let other = Reprobe::Join(JoinSpec::parse(&edge_first).unwrap().encode());
        reprobe_spec(&db, "cut", 0, &other).unwrap();
        assert_eq!(run(&db, "cut", 0).unwrap().split_whitespace().last(), Some("1"));
        close(&db, "cut").unwrap();
        assert_eq!(rows(&db), whole, "the fixpoint is the unlimited run's");
        closure::semi_naive_here(false);
    })
}

/// O168 and O169: a probe's whole plan (its delta is all its relation, in the first wave) is cut at its budget too,
/// and goes on as its whole plan. Trials over the rows it left run the whole body; the first to finish keeps its
/// rows for the wave, and its sample leaves the rows left. Handed to another whole order, the fixpoint is the
/// unlimited run's.
#[test]
fn a_whole_plan_is_cut_and_a_finished_trial_keeps_its_rows() {
    let _guard = serial_cut_counter();
    // The walk's own mechanism (a rule's join class runs it otherwise, decision 0724): the walk, as the join lab's reference.
    super::with_join_classes(false, || {
        closure::semi_naive_here(true);
        let edges: Vec<String> = (0..300).flat_map(|i| [format!("({i}, {})", i + 1), format!("({i}, {})", (i * 7) % 300)]).collect();
        let setup = |db: &Connection| {
            db.execute_batch(&format!("CREATE TABLE edge(c0, c1); INSERT INTO edge VALUES {};\nCREATE TABLE path(c0, c1); INSERT INTO path SELECT c0, c1 FROM edge;\nCREATE TABLE node(c0); INSERT INTO node SELECT DISTINCT c1 FROM edge;", edges.join(", "))).unwrap();
        };
        let input = format!("t:b:{}:{}:ii", hex("edge"), hex("c0, c1"));
        let node = format!("t:b:{}:{}:i", hex("node"), hex("c0"));
        let delta = format!("pos d0 v0 v1\npos {input} v1 v2\npos {node} v2\nhead v0 v2");
        let whole = format!("pos c0 v0 v1\npos {input} v1 v2\npos {node} v2\nhead v0 v2");
        let other = format!("pos {input} v1 v2\npos c0 v0 v1\npos {node} v2\nhead v0 v2");
        let spec = format!("name wcut\nrel path ii\njoin 0 0 {} {}", hex(&delta), hex(&whole));
        let rows = |db: &Connection| -> Vec<(i64, i64)> { pairs(db, "SELECT DISTINCT c0, c1 FROM path ORDER BY c0, c1") };
        let unlimited = {
            let db = connection();
            setup(&db);
            open(&db, &spec).unwrap();
            assert_eq!(run(&db, "wcut", 0).unwrap().split_whitespace().last(), Some("1"));
            close(&db, "wcut").unwrap();
            rows(&db)
        };
        let db = connection();
        setup(&db);
        open(&db, &spec).unwrap();
        set_budgets(&db, "wcut", &[(0, Some(300))]).unwrap();
        assert_eq!(run(&db, "wcut", 1).unwrap().split_whitespace().last(), Some("5"));
        let cut = take_cut(&db, "wcut").unwrap().expect("a cut");
        assert!(cut.whole && cut.led && cut.left > 64, "{cut:?}");
        let other_spec = JoinSpec::parse(&other).unwrap().encode();
        let own = trial(&db, "wcut", 0, None, None, 32, u64::MAX / 2).unwrap().expect("its whole body");
        let swapped = trial(&db, "wcut", 0, Some(other_spec.get()), None, 32, u64::MAX / 2).unwrap().expect("placed");
        assert_eq!(own.made, swapped.made, "{own:?} {swapped:?}");
        let kept = keep_trial_rows(&db, "wcut").unwrap();
        assert_eq!(kept, own.made, "the first finished trial's rows");
        assert_eq!(keep_trial_rows(&db, "wcut").unwrap(), 0, "kept once");
        // The rows left in their order are those left: the sample's are in neither. A reader of the order alone (a
        // class's scan going on from the cut) read them again, and made their rows twice.
        {
            let comp = component(&db, "wcut").unwrap();
            let comp = comp.lock().unwrap();
            let left = comp.cut.as_ref().and_then(|c| c.left.as_ref()).expect("the rows the cut left");
            let order = left.order.as_ref().expect("the order they were to be read in");
            assert!(order.iter().all(|&id| left.has(id)), "every row of the order is left");
            assert_eq!(order.len() as u64, left.n, "every row left is in the order");
        }
        reprobe_spec(&db, "wcut", 0, &Reprobe::Whole(other_spec.clone())).unwrap();
        assert_eq!(run(&db, "wcut", 0).unwrap().split_whitespace().last(), Some("1"));
        close(&db, "wcut").unwrap();
        assert_eq!(rows(&db), unlimited, "the fixpoint is the unlimited run's");
        closure::semi_naive_here(false);
    })
}

/// Decision 0203 §3 at a whole plan's cut: the planner's statistics are of the whole plan's order, so its steps' histograms
/// are read in the whole join, not the delta join, whose step at the same place is another atom. Read there, a key
/// column past that atom's width was out of bounds (a panic in the cross-file part over PostHog).
#[test]
fn a_whole_plans_step_histograms_are_read_in_its_whole_join() {
    walked(a_whole_plans_step_histograms_are_read_in_its_whole_join_walked)
}

fn a_whole_plans_step_histograms_are_read_in_its_whole_join_walked() {
    let db = connection();
    db.execute_batch("CREATE TABLE edge(c0, c1); INSERT INTO edge VALUES (1, 2), (2, 3), (3, 3);\nCREATE TABLE path(c0, c1); INSERT INTO path SELECT c0, c1 FROM edge;\nCREATE TABLE node(c0); INSERT INTO node VALUES (2), (3);").unwrap();
    let input = format!("t:b:{}:{}:ii", hex("edge"), hex("c0, c1"));
    let node = format!("t:b:{}:{}:i", hex("node"), hex("c0"));
    let delta = format!("pos d0 v0 v1\npos {input} v1 v2\npos {node} v2\nhead v0 v2");
    let whole = format!("pos {node} v2\npos {input} v1 v2\npos c0 v0 v1\nhead v0 v2");
    open(&db, &format!("name whist\nrel path ii\njoin 0 0 {} {}", hex(&delta), hex(&whole))).unwrap();
    // Step 0 by column 0: the whole plan's is `node` (one column, 2 rows); the delta join's is `path` (3 rows).
    let of = |whole: bool, wanted: &[(usize, Vector<usize>)]| step_histograms(&db, "whist", 0, whole, wanted, 1 << 20).unwrap();
    assert_eq!(of(true, &[(0, rerail_blocks::vector![0])])[0].as_ref().map(|h| h.0), Some(2));
    assert_eq!(of(false, &[(0, rerail_blocks::vector![0])])[0].as_ref().map(|h| h.0), Some(3));
    // The whole plan's step 2 is `path`, by its second column: in the delta join that step is `node`, of one column.
    assert_eq!(of(true, &[(2, rerail_blocks::vector![1])])[0].as_ref().map(|h| (h.0, h.1.len())), Some((3, 2)));
    close(&db, "whist").unwrap();
}

/// A histogram's counts lie in a block of the run's (`Counts`, decision 0353): each key's count as added, through its
/// table's growth, scaled for a strided read, and 0 for a key no row has.
#[test]
fn a_histograms_counts_are_each_keys_through_growth() {
    walked(a_histograms_counts_are_each_keys_through_growth_walked)
}

fn a_histograms_counts_are_each_keys_through_growth_walked() {
    let mut c = super::Counts::new();
    for k in 0..5000u64 {
        for _ in 0..(k % 3 + 1) {
            c.add(k.wrapping_mul(0x1000_0001) ^ 7, 1);
        }
    }
    assert_eq!(c.len(), 5000);
    c.scale(4);
    for k in (0..5000u64).step_by(37) {
        assert_eq!(c.get(k.wrapping_mul(0x1000_0001) ^ 7), 4 * (k % 3 + 1), "key {k}");
    }
    assert_eq!(c.get(u64::MAX), 0);
    assert_eq!(c.iter().map(|(_, n)| n).sum::<u64>(), 4 * (0..5000u64).map(|k| k % 3 + 1).sum::<u64>());
}

/// Decision 0206, a first step fused with its filters (`rowcode`): a cut inside a chunk stops the chunk at the row it
/// is at, so the rows after it are left and read by the wave going on. Before, the chunk's loop went on naming each
/// row it passed over as reached: the cut left one row, and the fixpoint lost what the rest derive.
#[test]
fn a_fused_first_step_cut_leaves_the_rows_after_its_row() {
    let _guard = serial_cut_counter();
    // The walk's own mechanism (a rule's join class runs it otherwise, decision 0724): the walk, as the join lab's reference.
    super::with_join_classes(false, || {
        let edges: Vec<String> = (0..300).flat_map(|i| [format!("({i}, {})", i + 1), format!("({i}, {})", (i * 7) % 300)]).collect();
        let setup = |db: &Connection| {
            db.execute_batch(&format!("CREATE TABLE edge(c0, c1); INSERT INTO edge VALUES {};\nCREATE TABLE path(c0, c1); INSERT INTO path SELECT c0, c1 FROM edge;\nCREATE TABLE node(c0); INSERT INTO node SELECT DISTINCT c1 FROM edge;", edges.join(", "))).unwrap();
        };
        let input = format!("t:b:{}:{}:ii", hex("edge"), hex("c0, c1"));
        let node = format!("t:b:{}:{}:i", hex("node"), hex("c0"));
        closure::semi_naive_here(true);
        // `ne v0 v1` after the delta: the first step is fused with it into a row program.
        let fused_first = format!("pos d0 v0 v1\nne v0 v1\npos {input} v1 v2\npos {node} v2\nhead v0 v2");
        let spec = format!("name cutf\nrel path ii\njoin 0 0 {}", hex(&fused_first));
        let rows = |db: &Connection| -> Vec<(i64, i64)> { pairs(db, "SELECT DISTINCT c0, c1 FROM path ORDER BY c0, c1") };
        let whole = {
            let db = connection();
            setup(&db);
            open(&db, &spec).unwrap();
            assert_eq!(run(&db, "cutf", 0).unwrap().split_whitespace().last(), Some("1"));
            close(&db, "cutf").unwrap();
            rows(&db)
        };
        let db = connection();
        setup(&db);
        open(&db, &spec).unwrap();
        assert!(matches!(&component(&db, "cutf").unwrap().lock().unwrap().probes[0].body, Body::Join(j) if j.fused[0].is_some()), "the first step is fused");
        set_budgets(&db, "cutf", &[(0, Some(300))]).unwrap();
        let report = run(&db, "cutf", 1).unwrap();
        assert_eq!(report.split_whitespace().last(), Some("5"), "cut: {report}");
        let cut = take_cut(&db, "cutf").unwrap().expect("a cut");
        assert!(cut.left > 1 && cut.done < 300, "a cut in the chunk leaves the rows after its row: {cut:?}");
        assert_eq!(run(&db, "cutf", 0).unwrap().split_whitespace().last(), Some("1"));
        close(&db, "cutf").unwrap();
        assert_eq!(rows(&db), whole, "the fixpoint is the unlimited run's");
        closure::semi_naive_here(false);
    })
}

/// Decision 0206 over a fused first step (an atom with the test after it run a chunk of rows at a time, `rowcode`):
/// a cut inside a chunk leaves the chunk's rows from the one it stopped at. Before, the chunk's loop went on past the
/// cut, moving the row it stopped at to the chunk's last, so the rows between were reported done and never run (a
/// fixpoint short of rows: typescript-eslint's no-shadow flagged valid code, its `count : { … } = 0` missing them).
#[test]
fn a_cut_inside_a_fused_chunk_leaves_the_rows_it_did_not_run() {
    walked(a_cut_inside_a_fused_chunk_leaves_the_rows_it_did_not_run_walked)
}

fn a_cut_inside_a_fused_chunk_leaves_the_rows_it_did_not_run_walked() {
    let _guard = serial_cut_counter();
    let edges: Vec<String> = (0..300).flat_map(|i| [format!("({i}, {})", i + 1), format!("({i}, {})", (i * 7) % 300)]).collect();
    let setup = |db: &Connection| {
        db.execute_batch(&format!("CREATE TABLE edge(c0, c1); INSERT INTO edge VALUES {};\nCREATE TABLE path(c0, c1); INSERT INTO path SELECT c0, c1 FROM edge;\nCREATE TABLE node(c0); INSERT INTO node SELECT DISTINCT c1 FROM edge;", edges.join(", "))).unwrap();
    };
    let input = format!("t:b:{}:{}:ii", hex("edge"), hex("c0, c1"));
    closure::semi_naive_here(true);
    let node = format!("t:b:{}:{}:i", hex("node"), hex("c0"));
    // The delta's atom, then a test of its own columns: fused.
    let fused_first = format!("pos d0 v0 v1\nne v0 v1\npos {input} v1 v2\npos {node} v2\nhead v0 v2");
    let spec = format!("name cutf\nrel path ii\njoin 0 0 {}", hex(&fused_first));
    let rows = |db: &Connection| -> Vec<(i64, i64)> { pairs(db, "SELECT DISTINCT c0, c1 FROM path ORDER BY c0, c1") };
    let whole = {
        let db = connection();
        setup(&db);
        open(&db, &spec).unwrap();
        assert_eq!(run(&db, "cutf", 0).unwrap().split_whitespace().last(), Some("1"));
        close(&db, "cutf").unwrap();
        rows(&db)
    };
    let db = connection();
    setup(&db);
    open(&db, &spec).unwrap();
    let (mut cuts, mut done, mut last) = (0, false, String::new());
    for _ in 0..10_000 {
        set_budgets(&db, "cutf", &[(0, Some(300))]).unwrap();
        last = run(&db, "cutf", 0).unwrap();
        match last.split_whitespace().last() {
            Some("1") => { done = true; break }
            Some("5") => { cuts += 1; take_cut(&db, "cutf").unwrap(); }
            _ => {}
        }
    }
    close(&db, "cutf").unwrap();
    assert!(done && cuts > 10, "to the fixpoint, cut often: {cuts} cuts, last {last}");
    assert_eq!(rows(&db), whole, "the fixpoint is the unlimited run's");
    closure::semi_naive_here(false);
}

/// Decision 0206 over a fused first step whose chunks' rows all fail its tests: a cut after such chunks has still
/// run them, so the walk going on starts past them. Before, the row a cut stopped at was only ever a row that passed
/// the tests: chunks of rows that all failed left every row, and each run read the same chunks again and was cut
/// there again (UP034's `attempt` over 300 files: 153,543 runs of 14,336 rows each, 0 done, 352 s for 0.9 s).
#[test]
fn a_cut_after_fused_chunks_that_pass_nothing_makes_progress() {
    walked(a_cut_after_fused_chunks_that_pass_nothing_makes_progress_walked)
}

fn a_cut_after_fused_chunks_that_pass_nothing_makes_progress_walked() {
    let _guard = serial_cut_counter();
    // Self-loops first, which `ne v0 v1` rejects: several chunks (`rowcode::CHUNK`) of rows that pass nothing.
    let mut edges: Vec<String> = (0..5000).map(|i| format!("({i}, {i})")).collect();
    edges.extend((0..300).map(|i| format!("({i}, {})", i + 1)));
    let setup = |db: &Connection| {
        db.execute_batch(&format!("CREATE TABLE edge(c0, c1); INSERT INTO edge VALUES {};\nCREATE TABLE path(c0, c1); INSERT INTO path SELECT c0, c1 FROM edge;\nCREATE TABLE node(c0); INSERT INTO node SELECT DISTINCT c1 FROM edge;", edges.join(", "))).unwrap();
    };
    let input = format!("t:b:{}:{}:ii", hex("edge"), hex("c0, c1"));
    closure::semi_naive_here(true);
    let node = format!("t:b:{}:{}:i", hex("node"), hex("c0"));
    let fused_first = format!("pos d0 v0 v1\nne v0 v1\npos {input} v1 v2\npos {node} v2\nhead v0 v2");
    let spec = format!("name cutn\nrel path ii\njoin 0 0 {}", hex(&fused_first));
    let rows = |db: &Connection| -> Vec<(i64, i64)> { pairs(db, "SELECT DISTINCT c0, c1 FROM path ORDER BY c0, c1") };
    let whole = {
        let db = connection();
        setup(&db);
        open(&db, &spec).unwrap();
        assert_eq!(run(&db, "cutn", 0).unwrap().split_whitespace().last(), Some("1"));
        close(&db, "cutn").unwrap();
        rows(&db)
    };
    let db = connection();
    setup(&db);
    open(&db, &spec).unwrap();
    assert!(matches!(&component(&db, "cutn").unwrap().lock().unwrap().probes[0].body, Body::Join(j) if j.fused[0].is_some()), "the first step is fused");
    let (mut cuts, mut done, mut last) = (0, false, String::new());
    for _ in 0..200 {
        set_budgets(&db, "cutn", &[(0, Some(1500))]).unwrap();
        last = run(&db, "cutn", 0).unwrap();
        match last.split_whitespace().last() {
            Some("1") => { done = true; break }
            Some("5") => {
                cuts += 1;
                let cut = take_cut(&db, "cutn").unwrap().expect("a cut");
                assert!(cut.done > 0, "a cut after chunks that passed nothing has still run them: {cut:?}");
            }
            _ => {}
        }
    }
    close(&db, "cutn").unwrap();
    assert!(done && cuts > 0, "to the fixpoint: {cuts} cuts, last {last}");
    assert_eq!(rows(&db), whole, "the fixpoint is the unlimited run's");
    closure::semi_naive_here(false);
}

/// A first step that scans many rows is walked in morsels on the pool (`run_join_in_each`'s `morsels`): the same
/// fixpoint and step counts as one walk's. Under a budget, each morsel stops at its share of it: the cut's rows done
/// and left are all the delta's, and the wave going on from the rows left reaches the same fixpoint.
#[test]
fn a_scan_walked_in_morsels_makes_one_walks_rows_and_cuts_within_its_budget() {
    // The walk's own mechanism (a rule's join class runs it otherwise, decision 0724): the walk, as the join lab's reference.
    super::with_join_classes(false, || {
        if crate::threads::max() < 2 {
            return;
        }
        let _guard = serial_cut_counter();
        // A run of its own: the rows left read in order are the run's count (decision 0442).
        let _run = crate::code_rule_dsl::logic::run::scope(crate::code_rule_dsl::logic::native::width::Settings::from_env);
        // Chains of three: 0 → 1 → 2, 3 → 4 → 5, …: 40,000 edges, each node reaching at most two others.
        let edges: Vec<String> = (0..60_000).filter(|i| i % 3 != 2).map(|i| format!("({i}, {})", i + 1)).collect();
        let setup = |db: &Connection| {
            db.execute_batch(&format!("CREATE TABLE edge(c0, c1); INSERT INTO edge VALUES {};\nCREATE TABLE path(c0, c1); INSERT INTO path SELECT c0, c1 FROM edge;", edges.join(", "))).unwrap();
        };
        let input = format!("t:b:{}:{}:ii", hex("edge"), hex("c0, c1"));
        closure::semi_naive_here(true);
        // The scan is of `edge`, the probe of `path`'s delta, whose waves keep its orders: the scan is sorted by their
        // key (decision 0294). An input's probes go to its block's hash index (decision 0478 step 5), for which no scan
        // is sorted.
        let spec = format!("name mors\nrel path ii\njoin 0 0 {}", hex(&format!("pos {input} v0 v1\npos d0 v1 v2\nhead v0 v2")));
        let rows = |db: &Connection| -> Vec<(i64, i64)> { pairs(db, "SELECT DISTINCT c0, c1 FROM path ORDER BY c0, c1") };
        let unlimited = |whole: bool| {
            let db = connection();
            setup(&db);
            open(&db, &spec).unwrap();
            let before = morsels_walked();
            let go = || run(&db, "mors", 0).unwrap();
            let report = if whole { walks_whole(go) } else { go() };
            assert_eq!(report.split_whitespace().last(), Some("1"), "{report}");
            let walked = morsels_walked() - before;
            let counts = step_counts(&db, "mors").unwrap();
            close(&db, "mors").unwrap();
            (rows(&db), counts, walked)
        };
        let (one, one_counts, none) = unlimited(true);
        let (many, many_counts, walked) = unlimited(false);
        assert_eq!(none, 0, "under walks_whole, no morsels");
        assert!(walked > 0, "the first wave's scan of 40,000 rows is walked in morsels");
        assert_eq!(many, one, "the same fixpoint");
        assert_eq!(one.len(), 60_000, "each chain's three pairs");
        assert_eq!(many_counts, one_counts, "the same step counts");
        // Under a budget: cut, the morsels' rows left read on, to the same fixpoint.
        let db = connection();
        setup(&db);
        open(&db, &spec).unwrap();
        set_budgets(&db, "mors", &[(0, Some(30_000))]).unwrap();
        let before = morsels_walked();
        let report = run(&db, "mors", 1).unwrap();
        assert_eq!(report.split_whitespace().last(), Some("5"), "cut: {report}");
        assert!(morsels_walked() > before, "the cut walk ran in morsels");
        let cut = take_cut(&db, "mors").unwrap().expect("a cut");
        assert!(cut.led && cut.done > 0 && cut.left > 0 && cut.done + cut.left == 40_000, "{cut:?}");
        // The walk's work is what the planner counts of it, and its counts reach the budget (decision 0294), as one
        // walk's: each morsel's own entry into the first step counted once for the walk, and the one step a cut walk is
        // refused once. Short of it, the planner gave the line a budget of a few rows more, and judged its work so far
        // by the few rows that walk read.
        let counted = crate::code_rule_dsl::logic::profile::plan_work(&step_counts(&db, "mors").unwrap()[0].iter().map(|&(a, b)| (a as u64, b as u64)).collect::<Vec<_>>());
        assert_eq!(cut.work, counted + 1, "{cut:?}");
        assert!(counted >= 30_000, "{cut:?}: {counted}");
        set_budgets(&db, "mors", &[(0, None)]).unwrap();
        // The walk going on reads the rows left in the order the cut walk was to read them, which is its scan's key
        // order: none sorted again (decision 0294).
        let in_order = left_read_in_order();
        assert_eq!(run(&db, "mors", 0).unwrap().split_whitespace().last(), Some("1"));
        assert_eq!(left_read_in_order() - in_order, cut.left, "{cut:?}");
        close(&db, "mors").unwrap();
        assert_eq!(rows(&db), one, "the fixpoint is the unlimited run's");
        closure::semi_naive_here(false);
    })
}

/// Decision 0279 §7: a scan whose join only reads texts (here a split whose parts are looked up) walks in morsels, and
/// makes one walk's rows. Decision 0292 §1: one that makes atoms (the parts in its head, interned) walks in morsels too,
/// each deferring its new texts, interned at the merge in the morsels' order: one walk's rows, under the atoms one
/// walk gives them (each walk's connection has an arena of its own).
#[test]
fn a_join_that_reads_texts_or_makes_atoms_walks_in_morsels_and_makes_one_walks_atoms() {
    walked(a_join_that_reads_texts_or_makes_atoms_walks_in_morsels_and_makes_one_walks_atoms_walked)
}

fn a_join_that_reads_texts_or_makes_atoms_walks_in_morsels_and_makes_one_walks_atoms_walked() {
    if crate::threads::max() < 2 {
        return;
    }
    let _guard = serial_cut_counter();
    let setup = |db: &Connection| {
        register_symbols(db).unwrap();
        let w: Vec<String> = (0..40_000).map(|i| format!("('m{i}.x{}')", i % 50)).collect();
        let p: Vec<String> = (0..40_000).filter(|i| i % 3 == 0).map(|i| format!("('m{i}', 'x{}')", i % 50)).collect();
        db.execute_batch(&format!("CREATE TABLE w(c0); INSERT INTO w VALUES {};\nCREATE TABLE p(c0, c1); INSERT INTO p VALUES {};\nCREATE TABLE res(c0, c1); CREATE TABLE one(c0);", w.join(", "), p.join(", "))).unwrap();
    };
    let (w, p) = (format!("t:b:{}:{}:s", hex("w"), hex("c0")), format!("t:b:{}:{}:ss", hex("p"), hex("c0, c1")));
    // `rel`: the table and its types; the rows read back as two texts (the second empty for one column).
    let walk = |join: &str, rel: &str, whole: bool| {
        let db = connection();
        setup(&db);
        open(&db, &format!("name txt\nrel {rel} empty\nseed 0 {}", hex(join))).unwrap();
        let before = morsels_walked();
        let go = || run(&db, "txt", 0).unwrap();
        if whole { walks_whole(go) } else { go() };
        let walked = morsels_walked() - before;
        let text = |c: &str| format!("CASE typeof({c}) WHEN 'integer' THEN sym_text({c}) ELSE {c} END");
        let (table, second) = if rel.starts_with("one ") { ("one", "''".to_owned()) } else { ("res", text("c1")) };
        let rows: Vec<(String, String)> = db.prepare(&format!("SELECT {}, {second} FROM {table} ORDER BY 1, 2", text("c0"))).unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap();
        // Each text with the value it is stored under: the atom where it is one.
        let atoms: Vec<(String, String)> = db.prepare(&format!("SELECT {}, CAST(c0 AS TEXT) FROM {table} ORDER BY 1, 2", text("c0"))).unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap();
        close(&db, "txt").unwrap();
        // Each column's bytes a row, in each block relation its rows lie in.
        let mut widths = Vec::new();
        held(&db, table).expect("the head").rows.each_part_rows(|r| widths.push((0..r.ncols as usize).map(|c| r.col(c).width & 0xffff).collect::<Vec<u32>>()));
        (rows, walked, atoms, widths)
    };
    // The head reads the whole, not the parts: they are only keys of `p`.
    let looked_up = format!("pos {w} v0\ncat v0 v1 v2\npos {p} v1 v2\nhead v0");
    let (one, _, _, _) = walk(&looked_up, "one s", true);
    let (many, walked, _, _) = walk(&looked_up, "one s", false);
    assert!(walked > 0, "the split's parts are only looked up: its scan walks in morsels");
    assert_eq!(one.len(), 13_334, "every third name's parts are a row of p");
    assert_eq!(many, one, "the same rows");
    let interned = format!("pos {w} v0\ncat v0 v1 v2\nhead v1 v2");
    let (whole, none, whole_atoms, _) = walk(&interned, "res ss", true);
    let (made, walked, made_atoms, widths) = walk(&interned, "res ss", false);
    assert_eq!(none, 0, "under walks_whole, no morsels");
    assert!(walked > 0, "parts in the head are deferred in each morsel: the walk is in morsels");
    assert_eq!(whole.len(), 40_000 * 2, "each name at its start and at its dot");
    assert_eq!(made, whole, "the same rows");
    assert!(whole_atoms.iter().any(|(t, v)| t != v), "the parts are atoms");
    assert_eq!(made_atoms, whole_atoms, "the same atom for each text: interned in one walk's order");
    // Texts made are atoms or a morsel's deferred values, all within 32 bits (`bounds::written`): the head's columns
    // are held 4 bytes a row, the morsels' deferred values in them until settled.
    assert!(!widths.is_empty() && widths.iter().all(|w| w == &[4, 4]), "the head's texts held 4 bytes a value: {widths:?}");
}

/// Q36: a profiled walk times each of its steps, and last its head's rows made (`StepClock`), scaled to its
/// thread's CPU; `step_cpu` takes them as `step_counts` takes the counts. Unprofiled, nothing is timed.
#[test]
fn a_profiled_walk_times_each_step_and_its_heads_rows() {
    walked(a_profiled_walk_times_each_step_and_its_heads_rows_walked)
}

fn a_profiled_walk_times_each_step_and_its_heads_rows_walked() {
    let edges: Vec<String> = (0..300).flat_map(|i| [format!("({i}, {})", i + 1), format!("({i}, {})", (i * 7) % 300)]).collect();
    let setup = |db: &Connection| {
        db.execute_batch(&format!("CREATE TABLE edge(c0, c1); INSERT INTO edge VALUES {};\nCREATE TABLE path(c0, c1); INSERT INTO path SELECT c0, c1 FROM edge;\nCREATE TABLE node(c0); INSERT INTO node SELECT DISTINCT c1 FROM edge;", edges.join(", "))).unwrap();
    };
    let input = format!("t:b:{}:{}:ii", hex("edge"), hex("c0, c1"));
    closure::semi_naive_here(true);
    let node = format!("t:b:{}:{}:i", hex("node"), hex("c0"));
    let body = format!("pos d0 v0 v1\npos {input} v1 v2\npos {node} v2\nhead v0 v2");
    let spec = format!("name clock\nrel path ii\njoin 0 0 {}", hex(&body));
    for profiled in [false, true] {
        crate::code_rule_dsl::logic::profile::set(profiled);
        let db = connection();
        setup(&db);
        open(&db, &spec).unwrap();
        assert_eq!(run(&db, "clock", 0).unwrap().split_whitespace().last(), Some("1"));
        let counts = step_counts(&db, "clock").unwrap();
        let cpu = step_cpu(&db, "clock").unwrap();
        assert_eq!(cpu[0].len(), counts[0].len() + 1, "each step and the head's rows: {cpu:?}");
        assert!(cpu[0].iter().all(|c| c.is_finite() && *c >= 0.0), "{cpu:?}");
        if profiled {
            assert!(cpu[0].iter().sum::<f64>() > 0.0, "a walk of {counts:?} took no time: {cpu:?}");
            assert!(step_cpu(&db, "clock").unwrap()[0].iter().all(|&c| c == 0.0), "taken, the clocks start again");
        } else {
            assert!(cpu[0].iter().all(|&c| c == 0.0), "unprofiled, nothing is timed: {cpu:?}");
        }
        close(&db, "clock").unwrap();
    }
    crate::code_rule_dsl::logic::profile::set(false);
}

/// t56 step 1: a probe that makes something inside it (a batch's rows, an index, a solve: a span) does not charge
/// that to its step. The span has the make, and the step has the reads alone. Before, a step was charged everything
/// its probes ran, and `text`'s 709 ns a row on `all` was mostly the batch made inside its first probe.
#[test]
fn a_make_inside_a_probe_is_its_spans_not_the_steps() {
    // The walk's own mechanism (a rule's join class runs it otherwise, decision 0724): the walk, as the join lab's reference.
    super::with_join_classes(false, || {
        use crate::code_rule_dsl::facts::vtab::{Relation, Source};
        use crate::code_rule_dsl::logic::profile;
        /// Spins until this thread has taken `seconds` of CPU.
        fn burn(seconds: f64) {
            let start = profile::now();
            let mut x = 0u64;
            while profile::now() - start < seconds {
                x = std::hint::black_box(x.wrapping_mul(6364136223846793005).wrapping_add(1));
            }
        }
        /// A relation whose first probe makes something first, in a span (as `Batch::ensure` makes the batch's rows).
        struct Slow(Relation, std::sync::OnceLock<()>);
        impl Slow {
            fn made(&self) {
                profile::once(&self.1, "test: made inside a probe", || burn(0.2));
            }
        }
        impl Source for Slow {
            fn laid(&self) -> rerail_blocks::order::Laid { self.0.laid() }
            fn columns(&self) -> Vec<String> { self.0.columns() }
            fn len(&self) -> usize { self.0.len() }
            fn estimated_matches(&self, column: usize, batch: bool) -> usize { self.0.estimated_matches(column, batch) }
            fn indexed(&self, column: usize) -> bool { self.0.indexed(column) }
            fn lookup(&self, column: usize, values: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> {
                self.made();
                self.0.lookup(column, values)
            }
            fn lookup_read(&self, column: usize, value: i64, columns: &[usize], each: &mut dyn FnMut(usize, &[i64])) -> bool {
                self.made();
                self.0.lookup_read(column, value, columns, each)
            }
            fn value(&self, row: usize, column: usize) -> i64 { self.0.value(row, column) }
        }
        let _run = crate::code_rule_dsl::logic::run::scope(crate::code_rule_dsl::logic::native::width::Settings::from_env);
        profile::set(true);
        let mut r = Relation::new(&["c0", "c1"], rerail_blocks::order::Order::on(0, &[]));
        for i in 0..300i64 {
            r.push(&[i, i + 1]);
        }
        let db = connection();
        db.execute_batch(&format!("CREATE TABLE edge(c0, c1); INSERT INTO edge VALUES {};", (0..300).map(|i| format!("({i}, {})", (i * 7) % 300)).collect::<Vec<_>>().join(", "))).unwrap();
        hold_source(&db, "slow", Arc::new(Slow(r, std::sync::OnceLock::new())), b"ii".to_vec());
        let input = format!("t:b:{}:{}:ii", hex("edge"), hex("c0, c1"));
        let body = format!("pos {input} v0 v1\npos r:{} v1 v2\nhead v0 v2", hex("slow"));
        open(&db, &format!("name probed\nrel probed_out ii empty\nnowrite\nseed 0 {}", hex(&body))).unwrap();
        run(&db, "probed", 0).unwrap();
        let steps: f64 = step_cpu(&db, "probed").unwrap().iter().flatten().sum();
        close(&db, "probed").unwrap();
        let made = profile::merged().spans.iter().filter(|(p, _)| p.ends_with("test: made inside a probe")).map(|(_, t)| t.total).sum::<f64>();
        profile::set(false);
        assert!(made >= 0.18, "the make is its span's: {made} s");
        assert!(steps < 0.1, "the steps are charged their reads, not the make inside a probe: {steps} s");
    })
}

/// A literal that makes two steps (`$k = @sub(@strlen($d), 1)`) is one plan step: its counts are the bindings into
/// its first step and out of its last, its CPU both steps'; the head's computed terms' steps go to the head, and a
/// plan step that made no step passes its rows on. Zipped by place, the steps after it were their neighbours'.
#[test]
fn counts_and_cpu_are_reported_by_the_plan_step_that_made_the_steps() {
    walked(counts_and_cpu_are_reported_by_the_plan_step_that_made_the_steps_walked)
}

fn counts_and_cpu_are_reported_by_the_plan_step_that_made_the_steps_walked() {
    // Plan steps: 0 (an atom), 1 (two steps), 2 (none), 3 (an atom); then a head's `@pkg_up` (one step).
    let from = [0, 1, 1, 3, 4];
    let counts = [(1, 10), (10, 10), (10, 8), (8, 3), (3, 3)];
    assert_eq!(plan_counts(&from, 4, &counts), vec![(1, 10), (10, 8), (8, 8), (8, 3)]);
    let cpu = [1.0, 2.0, 4.0, 8.0, 16.0, 32.0];
    assert_eq!(plan_cpu(&from, 4, &cpu), vec![1.0, 6.0, 0.0, 8.0, 48.0]);
    // A spec read from text: each step its own plan step.
    let from: Vector<usize> = (0..3).collect();
    assert_eq!(plan_counts(&from, 3, &counts[..3]), counts[..3].to_vec());
}

/// Work queue Q240: past the step that binds the head's last slot (`tail`), a fused step (an atom with its filters,
/// a chunk of candidates at a time) ends its loop at the first row made, as the row-by-row walk does.
/// `r(d) :- k(d), m(d, n), d != n, l(n)`: each of 20 documents needs one node of its 500 that `l` holds. Before, the
/// fused `m` step passed every node on (10,000 rows into `l`); the planner, pricing that step as one witness, then
/// took a cross product there (1.4 G rows on PostHog).
#[test]
fn a_fused_step_past_the_bound_head_stops_at_its_first_witness() {
    walked(a_fused_step_past_the_bound_head_stops_at_its_first_witness_walked)
}

fn a_fused_step_past_the_bound_head_stops_at_its_first_witness_walked() {
    let setup = |db: &Connection| {
        let k: Vec<String> = (0..20).map(|d| format!("({d})")).collect();
        let m: Vec<String> = (0..20).flat_map(|d| (0..500).map(move |i| format!("({d}, {})", 1_000 + d * 500 + i))).collect();
        let l: Vec<String> = (0..10_000).map(|n| format!("({})", 1_000 + n)).collect();
        db.execute_batch(&format!("CREATE TABLE k(c0); INSERT INTO k VALUES {};\nCREATE TABLE m(c0, c1); INSERT INTO m VALUES {};\nCREATE TABLE l(c0); INSERT INTO l VALUES {};\nCREATE TABLE r(c0);", k.join(", "), m.join(", "), l.join(", "))).unwrap();
    };
    let (k, m, l) = (format!("t:b:{}:{}:i", hex("k"), hex("c0")), format!("t:b:{}:{}:ii", hex("m"), hex("c0, c1")), format!("t:b:{}:{}:i", hex("l"), hex("c0")));
    let join = format!("pos {k} v0\npos {m} v0 v1\nne v0 v1\npos {l} v1\nhead v0");
    let db = connection();
    setup(&db);
    open(&db, &format!("name wit\nrel r i empty\nseed 0 {}", hex(&join))).unwrap();
    assert!(matches!(&component(&db, "wit").unwrap().lock().unwrap().probes[0].body, Body::Join(j) if j.fused.iter().any(|f| f.is_some())), "a step is fused");
    walks_whole(|| run(&db, "wit", 0).unwrap());
    let counts = step_counts(&db, "wit").unwrap();
    close(&db, "wit").unwrap();
    let n: i64 = db.query_row("SELECT COUNT(DISTINCT c0) FROM r", [], |r| r.get(0)).unwrap();
    assert_eq!(n, 20, "a row a document");
    let into_l = counts[0].last().expect("the steps").0;
    assert!(into_l <= 40, "one witness a document reaches `l`, not each of its nodes: {:?}", counts[0]);
}

/// The first shape kernel (the design's layer 5): a scan and the tests on the nodes it binds, asked of their inputs a
/// chunk at a time inside the fused row program (`rowcode::Test`), a negation's too. The rows are the rule's, and each
/// test step's counts are the rows that reached it and those it passed, as the walk counts them row by row.
/// `r(d, n) :- k(d), m(d, n), d != n, a(n), !b(n)`: 20 documents of 50 nodes; `a` holds the even nodes, `b` those
/// divisible by 3.
#[test]
fn a_scans_tests_on_its_nodes_are_asked_a_chunk_at_a_time() {
    walked(a_scans_tests_on_its_nodes_are_asked_a_chunk_at_a_time_walked)
}

fn a_scans_tests_on_its_nodes_are_asked_a_chunk_at_a_time_walked() {
    let nodes = |d: i64| (0..50).map(move |i| 1_000 + d * 50 + i);
    let k: Vec<String> = (0..20).map(|d| format!("({d})")).collect();
    let m: Vec<String> = (0..20).flat_map(|d| nodes(d).map(move |n| format!("({d}, {n})"))).collect();
    let a: Vec<String> = (0..20).flat_map(nodes).filter(|n| n % 2 == 0).map(|n| format!("({n})")).collect();
    let b: Vec<String> = (0..20).flat_map(nodes).filter(|n| n % 3 == 0).map(|n| format!("({n})")).collect();
    let db = connection();
    db.execute_batch(&format!("CREATE TABLE k(c0); INSERT INTO k VALUES {};\nCREATE TABLE m(c0, c1); INSERT INTO m VALUES {};\nCREATE TABLE a(c0); INSERT INTO a VALUES {};\nCREATE TABLE b(c0); INSERT INTO b VALUES {};\nCREATE TABLE r(c0, c1);",
        k.join(", "), m.join(", "), a.join(", "), b.join(", "))).unwrap();
    let rel = |t: &str, cols: &str, kinds: &str| format!("t:b:{}:{}:{kinds}", hex(t), hex(cols));
    let join = format!("pos {} v0\npos {} v0 v1\nne v0 v1\npos {} v1\nneg {} v1\nhead v0 v1", rel("k", "c0", "i"), rel("m", "c0, c1", "ii"), rel("a", "c0", "i"), rel("b", "c0", "i"));
    open(&db, &format!("name kern\nrel r ii empty\nseed 0 {}", hex(&join))).unwrap();
    {
        let comp = component(&db, "kern").unwrap();
        let comp = comp.lock().unwrap();
        let Body::Join(j) = &comp.probes[0].body else { panic!("a join") };
        assert!((0..j.steps.len()).filter_map(|i| j.fused_at(i)).any(|f| f.tests.len() == 2), "both tests fused into the scan's chunk");
    }
    walks_whole(|| run(&db, "kern", 0).unwrap());
    let counts = step_counts(&db, "kern").unwrap();
    close(&db, "kern").unwrap();
    let want: Vec<(i64, i64)> = (0..20).flat_map(|d| nodes(d).filter(|n| n % 2 == 0 && n % 3 != 0).map(move |n| (d, n))).collect();
    let mut got: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM r").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
    got.sort_unstable();
    assert_eq!(got, want);
    // Into `a` every node (1,000), out of it the even ones; out of `!b` those `b` does not hold.
    let c = &counts[0];
    assert_eq!(c[3], (1_000, 500), "the test of `a`: {c:?}");
    assert_eq!(c[4], (500, want.len() as i64), "the negated test of `b`: {c:?}");
}

/// A fused test whose key reads a slot a fused `let` set (`$e = $d`, `$d` bound before the scan): the walk sets that
/// slot only for a row that passes the chunk, so the test is given its value from the parameter, not the slot as the
/// last row left it. `r(d, n) :- k(d), m(d, n), d != n, e = d, c(e, n)`; `c` holds each document's nodes divisible by 5.
#[test]
fn a_fused_tests_key_from_a_let_is_the_bound_value() {
    walked(a_fused_tests_key_from_a_let_is_the_bound_value_walked)
}

fn a_fused_tests_key_from_a_let_is_the_bound_value_walked() {
    let nodes = |d: i64| (0..50).map(move |i| 1_000 + d * 50 + i);
    let k: Vec<String> = (0..20).map(|d| format!("({d})")).collect();
    let m: Vec<String> = (0..20).flat_map(|d| nodes(d).map(move |n| format!("({d}, {n})"))).collect();
    let c: Vec<String> = (0..20).flat_map(|d| nodes(d).filter(|n| n % 5 == 0).map(move |n| format!("({d}, {n})"))).collect();
    let db = connection();
    db.execute_batch(&format!("CREATE TABLE k(c0); INSERT INTO k VALUES {};\nCREATE TABLE m(c0, c1); INSERT INTO m VALUES {};\nCREATE TABLE c(c0, c1); INSERT INTO c VALUES {};\nCREATE TABLE r(c0, c1);",
        k.join(", "), m.join(", "), c.join(", "))).unwrap();
    let rel = |t: &str, cols: &str, kinds: &str| format!("t:b:{}:{}:{kinds}", hex(t), hex(cols));
    let join = format!("pos {} v0\npos {} v0 v1\nne v0 v1\neq v2 v0\npos {} v2 v1\nhead v0 v1", rel("k", "c0", "i"), rel("m", "c0, c1", "ii"), rel("c", "c0, c1", "ii"));
    open(&db, &format!("name klet\nrel r ii empty\nseed 0 {}", hex(&join))).unwrap();
    {
        let comp = component(&db, "klet").unwrap();
        let comp = comp.lock().unwrap();
        let Body::Join(j) = &comp.probes[0].body else { panic!("a join") };
        assert!((0..j.steps.len()).filter_map(|i| j.fused_at(i)).any(|f| f.tests.iter().any(|t| t.slots.iter().any(|(_, b)| matches!(b, rowcode::Bind::Param(_))))), "the test reads the let's slot from a parameter");
    }
    walks_whole(|| run(&db, "klet", 0).unwrap());
    close(&db, "klet").unwrap();
    let want: Vec<(i64, i64)> = (0..20).flat_map(|d| nodes(d).filter(|n| n % 5 == 0).map(move |n| (d, n))).collect();
    let mut got: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM r").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
    got.sort_unstable();
    assert_eq!(got, want);
}

/// Decisions 0206 and 0098 §1: a component run as its closure runs its seeds first, and a seed that spends its budget
/// is cut there as any seed is: the run returns `5`, and the next goes on from the rows it left, then runs the
/// closure. Its seeds ran unlimited before: corpus0 (2026-11-21), `open_tuple`'s seed (a cross product, 41 M rows a
/// stratum under a budget of 100,000) was never cut, so decision 0203 never checked it against its price.
#[test]
fn a_closures_seed_is_cut_at_its_budget_and_goes_on_from_its_rows_left() {
    let _guard = serial_cut_counter();
    // The walk's own mechanism (a rule's join class runs it otherwise, decision 0724): the walk, as the join lab's reference.
    super::with_join_classes(false, || {
        let setup = |db: &Connection| {
            let seeds: Vec<String> = (0..2_000).map(|i| format!("({}, {i})", i % 50)).collect();
            let edges: Vec<String> = (0..60).map(|i| format!("({i}, {})", i + 1)).collect();
            db.execute_batch(&format!("CREATE TABLE s(c0, c1); INSERT INTO s VALUES {};\nCREATE TABLE e(c0, c1); INSERT INTO e VALUES {};\nCREATE TABLE r(c0, c1);", seeds.join(", "), edges.join(", "))).unwrap();
        };
        let src = |t: &str| format!("t:b:{}:{}:ii", hex(t), hex("c0, c1"));
        let seed = format!("pos {} v0 v1\nhead v0 v1", src("s"));
        let walk = format!("pos d0 v0 v1\npos {} v0 v2\nhead v2 v1", src("e"));
        let spec = format!("name cutc\nrel r ii empty\nseed 0 {}\njoin 0 0 {}", hex(&seed), hex(&walk));
        let rows = |db: &Connection| -> Vec<(i64, i64)> { pairs(db, "SELECT DISTINCT c0, c1 FROM r ORDER BY c0, c1") };
        let whole = {
            let db = connection();
            setup(&db);
            open(&db, &spec).unwrap();
            assert_eq!(run(&db, "cutc", 0).unwrap().split_whitespace().last(), Some("1"));
            close(&db, "cutc").unwrap();
            rows(&db)
        };
        let db = connection();
        setup(&db);
        open(&db, &spec).unwrap();
        assert!(component(&db, "cutc").unwrap().lock().unwrap().form.as_ref().is_some_and(|f| f.name() == "reach" || f.name() == "keyed walk"), "the component runs as its closure");
        let (mut cuts, mut done, mut last) = (0, false, String::new());
        for _ in 0..1_000 {
            set_budgets(&db, "cutc", &[(0, Some(300))]).unwrap();
            last = run(&db, "cutc", 0).unwrap();
            match last.split_whitespace().last() {
                Some("1") => { done = true; break }
                Some("5") => {
                    cuts += 1;
                    let cut = take_cut(&db, "cutc").unwrap().expect("a cut");
                    assert!(cut.probe == 0 && cut.led && cut.left > 0, "the seed, cut at a row of its first atom: {cut:?}");
                }
                _ => {}
            }
        }
        close(&db, "cutc").unwrap();
        assert!(done && cuts > 1, "to the fixpoint, the seed cut on the way: {cuts} cuts, last {last}");
        assert_eq!(rows(&db), whole, "the fixpoint is the unlimited run's");
    })
}

/// Decision 0122: a probe's whole plan made when its wave comes (`wholes_due`). The run returns for it (`done 4`)
/// before the wave whose delta is all its relation's rows, names it (`wholes_pending`), and goes on with it once it is
/// given; its steps are counted apart from the probe's own (`whole_step_counts`), and the fixpoint is the one with the
/// whole plan given at open. A seed has no whole plan to mark.
#[test]
fn a_whole_plan_due_is_asked_for_before_its_wave_and_its_work_counted() {
    walked(a_whole_plan_due_is_asked_for_before_its_wave_and_its_work_counted_walked)
}

fn a_whole_plan_due_is_asked_for_before_its_wave_and_its_work_counted_walked() {
    closure::semi_naive_here(true);
    let edges: Vec<String> = (0..60).flat_map(|i| [format!("({i}, {})", i + 1), format!("({i}, {})", (i * 7) % 60)]).collect();
    let setup = |db: &Connection| {
        db.execute_batch(&format!("CREATE TABLE edge(c0, c1); INSERT INTO edge VALUES {};\nCREATE TABLE path(c0, c1); INSERT INTO path SELECT c0, c1 FROM edge;\nCREATE TABLE node(c0); INSERT INTO node SELECT DISTINCT c1 FROM edge;", edges.join(", "))).unwrap();
    };
    let input = format!("t:b:{}:{}:ii", hex("edge"), hex("c0, c1"));
    let node = format!("t:b:{}:{}:i", hex("node"), hex("c0"));
    let delta = format!("pos d0 v0 v1\npos {input} v1 v2\npos {node} v2\nhead v0 v2");
    let whole = format!("pos c0 v0 v1\npos {input} v1 v2\npos {node} v2\nhead v0 v2");
    let rows = |db: &Connection| -> Vec<(i64, i64)> { pairs(db, "SELECT DISTINCT c0, c1 FROM path ORDER BY c0, c1") };
    let given = {
        let db = connection();
        setup(&db);
        open(&db, &format!("name wgiven\nrel path ii\njoin 0 0 {} {}", hex(&delta), hex(&whole))).unwrap();
        assert_eq!(run(&db, "wgiven", 0).unwrap().split_whitespace().last(), Some("1"));
        close(&db, "wgiven").unwrap();
        rows(&db)
    };
    let db = connection();
    setup(&db);
    open(&db, &format!("name wdue\nrel path ii\njoin 0 0 {}", hex(&delta))).unwrap();
    assert!(wholes_pending(&db, "wdue").unwrap().is_empty(), "none wanted yet");
    wholes_due(&db, "wdue", &[0], true).unwrap();
    let report = run(&db, "wdue", 0).unwrap();
    assert_eq!(report.split_whitespace().last(), Some("4"), "returned for its whole plan: {report}");
    assert_eq!(wholes_pending(&db, "wdue").unwrap(), vec![0]);
    assert!(step_counts(&db, "wdue").unwrap()[0].iter().all(|&(a, _)| a == 0), "no wave ran before it");
    reprobe_spec(&db, "wdue", 0, &Reprobe::Whole(JoinSpec::parse(&whole).unwrap().encode())).unwrap();
    assert!(wholes_pending(&db, "wdue").unwrap().is_empty(), "given, it is due no more");
    assert_eq!(run(&db, "wdue", 0).unwrap().split_whitespace().last(), Some("1"));
    let counted = whole_step_counts(&db, "wdue").unwrap();
    assert!(counted[0].first().is_some_and(|&(a, _)| a > 0), "its whole plan's steps are counted: {counted:?}");
    assert!(whole_step_counts(&db, "wdue").unwrap()[0].iter().all(|&(a, b)| a == 0 && b == 0), "and restart");
    close(&db, "wdue").unwrap();
    assert_eq!(rows(&db), given, "the fixpoint is the one with its whole plan given at open");
    // Marked and then not wanted (its plan leads with its delta): the run goes on with its probe's own join.
    let db = connection();
    setup(&db);
    open(&db, &format!("name wnone\nrel path ii\njoin 0 0 {}", hex(&delta))).unwrap();
    wholes_due(&db, "wnone", &[0], true).unwrap();
    assert_eq!(run(&db, "wnone", 0).unwrap().split_whitespace().last(), Some("4"));
    wholes_due(&db, "wnone", &[0], false).unwrap();
    assert_eq!(run(&db, "wnone", 0).unwrap().split_whitespace().last(), Some("1"));
    close(&db, "wnone").unwrap();
    assert_eq!(rows(&db), given);
    // A seed has no whole plan.
    let db = connection();
    setup(&db);
    open(&db, &format!("name wseed\nrel path ii\nseed 0 {}\njoin 0 0 {}", hex(&format!("pos {input} v0 v1\nhead v0 v1")), hex(&delta))).unwrap();
    assert!(wholes_due(&db, "wseed", &[0], true).is_err());
    close(&db, "wseed").unwrap();
    closure::semi_naive_here(false);
}

/// A profiled walk's step clock takes its own switches' cost off the steps (`StepClock::own`, `switch_ticks`): a step
/// entered often that does nothing is charged nearly nothing, where it was charged a switch an entry, and a step that
/// works keeps its time. Measured on the clock itself, one thread, in ticks.
#[test]
fn a_step_clocks_switches_are_no_steps_time() {
    walked(a_step_clocks_switches_are_no_steps_time_walked)
}

fn a_step_clocks_switches_are_no_steps_time_walked() {
    let fresh = |cost: f64| StepClock { ticks: rerail_blocks::vector![0; 4], switches: rerail_blocks::vector![0; 4], at: 3, last: ticks(), t0: 0, cpu0: 0.0, acc: crate::code_rule_dsl::logic::profile::accounted_ticks(), acc0: (0, 0.0), cost, word: None };
    // Empty steps 0 and 1, entered in turn: their charge is the switches'. They are made by the code the cost is
    // measured on (`switch_between_empty`): a loop here costs what this module's code costs, and that time is between
    // the switches, the steps' own. Ticks are the wall's: each round measures the cost just before its switches, and
    // the round that kept least of its ticks is compared (a round the thread moved or was slowed in keeps more, never
    // less).
    let (raw, own, cost) = (0..8)
        .map(|_| {
            let cost = measure_switch_ticks();
            assert!(cost > 0.0 && cost.is_finite(), "{cost}");
            let mut c = fresh(cost);
            switch_between_empty(&mut c, 25_000);
            ((c.ticks[0] + c.ticks[1]) as f64, c.own(0) + c.own(1), cost)
        })
        .fold((1.0, f64::INFINITY, 0.0), |best, round| if round.1 / round.0 < best.1 / best.0 { round } else { best });
    assert!(raw > 0.0 && own <= 0.2 * raw, "empty steps: {own} of {raw} ticks kept (a switch {cost} ticks)");
    // Step 2 works between its switches: its time is kept.
    let mut c = fresh(measure_switch_ticks());
    let mut x = 1u64;
    for _ in 0..2_000 {
        c.to(2);
        for i in 0..2_000u64 {
            x = std::hint::black_box(x.wrapping_mul(6364136223846793005).wrapping_add(i));
        }
        c.to(0);
    }
    let (raw, own) = (c.ticks[2] as f64, c.own(2));
    assert!(own >= 0.9 * raw, "a working step: {own} of {raw} ticks kept ({x})");
}

/// A scan's chunk asks a derived input's lookup and test once a chunk (`cands::ask_chunk`): the lookup's one row a
/// key by its value-keyed index, the test's bit in its node-keyed one, each a loop over the chunk's key column.
/// `r(d, x) :- k(d), m(d, n), d != n, l(n, x), !b(n)`: `l` has one row each even node (`x` its place times 10), so
/// its key is measured as one row (`Csr::at_most_one`) and read as a lookup; `b` holds the nodes at places divisible
/// by 3. The rows are the rule's.
#[test]
fn a_chunk_asks_a_derived_lookup_and_test_a_chunk_at_a_time() {
    // The walk's own mechanism (a rule's join class runs it otherwise, decision 0724): the walk, as the join lab's reference.
    super::with_join_classes(false, || {
        let _run = crate::code_rule_dsl::logic::profile::test_run();
        let node = |d: i64, l: i64| d << 32 | l;
        let flat = |rows: Vec<Vec<i64>>| {
            let (n, k) = (rows.len(), rows.first().map_or(1, Vec::len));
            InRel::from_flat(rows.into_iter().flatten().collect(), n, vec![b'i'; k])
        };
        let db = connection();
        adopt(&db, "ck_k", flat((0..4).map(|d| vec![d]).collect()));
        adopt(&db, "ck_m", flat((0..4).flat_map(|d| (0..300).map(move |l| vec![d, node(d, l)])).collect()));
        adopt(&db, "ck_l", flat((0..4).flat_map(|d| (0..300).filter(|l| l % 2 == 0).map(move |l| vec![node(d, l), l * 10])).collect()));
        adopt(&db, "ck_b", flat((0..4).flat_map(|d| (0..300).filter(|l| l % 3 == 0).map(move |l| vec![node(d, l)])).collect()));
        db.execute_batch("CREATE TABLE r(c0, c1);").unwrap();
        let rel = |t: &str| format!("r:{}", hex(t));
        let join = format!("pos {} v0\npos {} v0 v1\nne v0 v1\npos {} v1 v2\nneg {} v1\nhead v0 v2", rel("ck_k"), rel("ck_m"), rel("ck_l"), rel("ck_b"));
        open(&db, &format!("name chunk\nrel r ii empty\nseed 0 {}", hex(&join))).unwrap();
        {
            let comp = component(&db, "chunk").unwrap();
            let comp = comp.lock().unwrap();
            let Body::Join(j) = &comp.probes[0].body else { panic!("a join") };
            assert!(j.plan.one.get(3).copied().unwrap_or(false) && j.lookups.get(3).copied().unwrap_or(false), "`l` by `n`: one row, a lookup");
            assert!((0..j.steps.len()).filter_map(|i| j.fused_at(i)).any(|f| f.tests.len() == 2 && f.tests.iter().any(|t| !t.reads.is_empty())), "the lookup and the test fused into the scan's chunk");
            // Built ahead, as the level's build ahead builds them (decision 0706 §5; a reader builds none): `l`'s rows by
            // its key's value and `b`'s node bits.
            for (i, bits) in [(3, false), (4, true)] {
                let Step::Atom { src: Src::In(rel, ix), .. } = &j.steps[i] else { panic!("an input's atom") };
                let ib = j.src_in(rel, ix).0.in_block().expect("an input in a block");
                if bits { ib.own_node_bits(0) } else { ib.own_node_rows(0) }.expect("room");
            }
        }
        walks_whole(|| run(&db, "chunk", 0).unwrap());
        close(&db, "chunk").unwrap();
        let asks = &run_counts().chunk_asks;
        // The test asked by its node bits (0) or, where they don't pay their build (decision 0706, `looks_again`), by its
        // key's hash (2, `cands::ask_derived_chunk`); the lookup by its rows by value (1): each a chunk at a time.
        let got = |k: usize| asks[k].load(std::sync::atomic::Ordering::Relaxed);
        assert!(got(0) + got(2) > 0 && got(1) > 0, "asked a chunk at a time: {asks:?}");
        let want: Vec<(i64, i64)> = (0..4).flat_map(|d| (0..300).filter(|l| l % 2 == 0 && l % 3 != 0).map(move |l| (d, l * 10))).collect();
        let mut got = pairs(&db, "SELECT c0, c1 FROM r");
        got.sort_unstable();
        assert_eq!(got, want);
    })
}

/// A chunk asks a derived input by its whole key at once, by hash (`cands::ask_derived_chunk`): `p` by two columns
/// (`d`, `n`), a lookup of one row each even node; `q` tested by its node and a constant (`!q(n, 7)`), holding the
/// nodes at places divisible by 3 with 7 and every node with 8. The rows are the rule's.
#[test]
fn a_chunk_asks_a_derived_inputs_whole_key_by_its_hash() {
    // The walk's own mechanism (a rule's join class runs it otherwise, decision 0724): the walk, as the join lab's reference.
    super::with_join_classes(false, || {
        let _run = crate::code_rule_dsl::logic::profile::test_run();
        let node = |d: i64, l: i64| d << 32 | l;
        let flat = |rows: Vec<Vec<i64>>| {
            let (n, k) = (rows.len(), rows.first().map_or(1, Vec::len));
            InRel::from_flat(rows.into_iter().flatten().collect(), n, vec![b'i'; k])
        };
        let db = connection();
        adopt(&db, "hk_k", flat((0..4).map(|d| vec![d]).collect()));
        adopt(&db, "hk_m", flat((0..4).flat_map(|d| (0..300).map(move |l| vec![d, node(d, l)])).collect()));
        adopt(&db, "hk_p", flat((0..4).flat_map(|d| (0..300).filter(|l| l % 2 == 0).map(move |l| vec![d, node(d, l), l * 10])).collect()));
        adopt(&db, "hk_q", flat((0..4).flat_map(|d| (0..300).flat_map(move |l| [vec![node(d, l), 8]].into_iter().chain((l % 3 == 0).then(|| vec![node(d, l), 7])))).collect()));
        db.execute_batch("CREATE TABLE r(c0, c1);").unwrap();
        let rel = |t: &str| format!("r:{}", hex(t));
        let join = format!("pos {} v0\npos {} v0 v1\nne v0 v1\npos {} v0 v1 v2\nneg {} v1 i:7\nhead v0 v2", rel("hk_k"), rel("hk_m"), rel("hk_p"), rel("hk_q"));
        open(&db, &format!("name hashed\nrel r ii empty\nseed 0 {}", hex(&join))).unwrap();
        walks_whole(|| run(&db, "hashed", 0).unwrap());
        close(&db, "hashed").unwrap();
        assert!(run_counts().chunk_asks[2].load(std::sync::atomic::Ordering::Relaxed) > 0, "asked by hash a chunk at a time");
        let want: Vec<(i64, i64)> = (0..4).flat_map(|d| (0..300).filter(|l| l % 2 == 0 && l % 3 != 0).map(move |l| (d, l * 10))).collect();
        let mut got = pairs(&db, "SELECT c0, c1 FROM r");
        got.sort_unstable();
        assert_eq!(got, want);
    })
}

/// A seed whose first step is keyed by constants (a class's `ViewScan`), cut at its budget and run again over the rows
/// it left (decision 0206), checked against its class (`class_site::Mode::Check`): the class run aside reads the rows
/// the cut left, not the scan's every row again. Read whole (no budget of its own, so not windowed), it made all 667
/// rows each rerun where the walk made the rest (dead code's `imported_module` on `all`: 108,078 against 8,097).
#[test]
fn a_checked_class_reads_the_rows_a_cut_seed_left() {
    let _guard = serial_cut_counter();
    let db = connection();
    db.execute_batch("CREATE TABLE imp(c0, c1); WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < 1999) INSERT INTO imp SELECT i, i % 3 FROM n; CREATE TABLE r_imp(c0);").unwrap();
    let imp = format!("t:b:{}:{}:ii", hex("imp"), hex("c0, c1"));
    let join = format!("pos {imp} v0 i:1\nhead v0");
    open(&db, &format!("name cimp\nrel r_imp i empty\nseed 0 {}", hex(&join))).unwrap();
    set_budgets(&db, "cimp", &[(0, Some(100))]).unwrap();
    let mut cuts = 0;
    loop {
        let report = checking_join_classes(|| run(&db, "cimp", 1)).unwrap();
        match report.split_whitespace().last() {
            Some("5") => cuts += 1,
            Some("1") => break,
            _ => {}
        }
        assert!(cuts < 100, "the seed finishes: {report}");
    }
    close(&db, "cimp").unwrap();
    let n: i64 = db.query_row("SELECT COUNT(DISTINCT c0) FROM r_imp", [], |r| r.get(0)).unwrap();
    assert!(cuts > 0, "the seed is cut at its budget");
    assert_eq!(n, 667, "every row of the key, after {cuts} cuts");
}

/// Decision 0206 over a fused first step whose filters pass none of a chunk's rows: the chunk's rows are all run, so
/// a cut after it leaves the rows past it. Before, the row a cut stopped at moved only with a row that passed, and a
/// line cut after such chunks was run again from the same row at each cut, its work all done again: UP034's
/// `attempt` (`child($m, $n, 0)` then its kinds, 1 row in 150 passing) cut about 4,000 times a line over 5 files.
#[test]
fn a_cut_after_a_fused_chunk_none_of_whose_rows_passed_goes_on_past_it() {
    walked(a_cut_after_a_fused_chunk_none_of_whose_rows_passed_goes_on_past_it_walked)
}

fn a_cut_after_a_fused_chunk_none_of_whose_rows_passed_goes_on_past_it_walked() {
    let _guard = serial_cut_counter();
    // Every delta row has `v0 = v1`: `ne v0 v1`, fused with the first step, passes none.
    let same: Vec<String> = (0..2000).map(|i| format!("({i}, {i})")).collect();
    let db = connection();
    db.execute_batch(&format!("CREATE TABLE edge(c0, c1); INSERT INTO edge VALUES (1, 2);\nCREATE TABLE path(c0, c1); INSERT INTO path VALUES {};", same.join(", "))).unwrap();
    let input = format!("t:b:{}:{}:ii", hex("edge"), hex("c0, c1"));
    closure::semi_naive_here(true);
    let fused_first = format!("pos d0 v0 v1\nne v0 v1\npos {input} v1 v2\nhead v0 v2");
    open(&db, &format!("name cutn\nrel path ii\njoin 0 0 {}", hex(&fused_first))).unwrap();
    assert!(matches!(&component(&db, "cutn").unwrap().lock().unwrap().probes[0].body, Body::Join(j) if j.fused[0].is_some()), "the first step is fused");
    let (mut cuts, mut done, mut last) = (0, false, String::new());
    for _ in 0..1_000 {
        set_budgets(&db, "cutn", &[(0, Some(300))]).unwrap();
        last = run(&db, "cutn", 0).unwrap();
        match last.split_whitespace().last() {
            Some("1") => { done = true; break }
            Some("5") => {
                cuts += 1;
                let cut = take_cut(&db, "cutn").unwrap().expect("a cut");
                assert!(cut.done > 0, "a cut after chunks run leaves the rows past them: {cut:?}");
            }
            _ => {}
        }
    }
    close(&db, "cutn").unwrap();
    closure::semi_naive_here(false);
    assert!(done && cuts > 0, "to the fixpoint: {cuts} cuts, last {last}");
    assert_eq!(pairs(&db, "SELECT COUNT(*), COUNT(DISTINCT c0) FROM path"), vec![(2000, 2000)], "nothing derived");
}
