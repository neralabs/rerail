//! A join's class at the walk's site (`class_site`, the "Drop-in Join Classes" design's setfix equivalence): each rule
//! of a shape a class is built of runs walked, then by its class, on the same inputs; the relations they make and each
//! probe's step counts must be the same, and the check mode (each class held to the walk at each call) must pass.
use super::spec::hex;
use super::*;

fn connection() -> Connection {
    let path = crate::code_rule_dsl::fixtures::temp();
    drop(crate::content_store::ContentStore::open(&path).unwrap());
    let db = Connection::open(path).unwrap();
    crate::code_rule_dsl::logic::native::register(&db).unwrap();
    db
}

fn setup(db: &Connection) {
    let edges: Vec<String> = (0..400).flat_map(|i| [format!("({i}, {})", i + 1), format!("({i}, {})", (i * 7) % 400)]).collect();
    let nodes: Vec<String> = (0..400).filter(|i| i % 3 != 0).map(|i| format!("({i})")).collect();
    let blocked: Vec<String> = (0..400).filter(|i| i % 11 == 0).map(|i| format!("({i})")).collect();
    db.execute_batch(&format!(
        "CREATE TABLE path(c0, c1); CREATE TABLE reach(c0); CREATE TABLE two(c0, c1); CREATE TABLE kept(c0, c1); CREATE TABLE range(c0, c1); CREATE TABLE open(c0, c1); CREATE TABLE mapped(c0, c1); CREATE TABLE cnt(c0, c1); CREATE TABLE mx(c0, c1); CREATE TABLE sm(c0, c1);\nCREATE TABLE edge(c0, c1); INSERT INTO edge VALUES {};\nCREATE TABLE node(c0); INSERT INTO node VALUES {};\nCREATE TABLE blocked(c0); INSERT INTO blocked VALUES {};",
        edges.join(", "),
        nodes.join(", "),
        blocked.join(", ")
    ))
    .unwrap();
}

/// The component: a closure over `edge` and rules over its delta and whole, one of each chain built of the walk's
/// parts.
fn spec() -> String {
    let edge = format!("t:b:{}:{}:ii", hex("edge"), hex("c0, c1"));
    let node = format!("t:b:{}:{}:i", hex("node"), hex("c0"));
    let blocked = format!("t:b:{}:{}:i", hex("blocked"), hex("c0"));
    let j = |body: String| hex(&body);
    [
        "name cls".to_owned(),
        format!("rel path ii from {}", hex("SELECT c0, c1 FROM edge WHERE c0 < 40")),
        "rel reach i".to_owned(),
        "rel two ii".to_owned(),
        "rel kept ii".to_owned(),
        "rel range ii".to_owned(),
        "rel open ii".to_owned(),
        "rel mapped ii".to_owned(),
        "rel cnt ii".to_owned(),
        "rel mx ii".to_owned(),
        "rel sm ii".to_owned(),
        // Scan, Probe: the closure's step.
        format!("join 0 0 {}", j(format!("pos d0 v0 v1\npos {edge} v1 v2\nhead v0 v2"))),
        // Scan, Semi, Anti: a reach to a node not blocked.
        format!("join 1 0 {}", j(format!("pos d0 v0 v1\npos {node} v1\nneg {blocked} v1\nhead v0"))),
        // Scan, Probe, Probe: two steps on.
        format!("join 2 0 {}", j(format!("pos d0 v0 v1\npos {edge} v1 v2\npos {edge} v2 v3\nhead v0 v3"))),
        // Scan, Probe, Semi: a step on to a node.
        format!("join 3 0 {}", j(format!("pos d0 v0 v1\npos {edge} v1 v2\npos {node} v2\nhead v0 v2"))),
        // Scan, Filter, Filter, Filter, Probe: comparisons, then a step on.
        format!("join 4 0 {}", j(format!("pos d0 v0 v1\nlt v0 v1\nne v0 i:5\nle v1 i:250\npos {edge} v1 v2\nhead v0 v2"))),
        // Scan, Probe, Anti: a step on to a node not blocked.
        format!("join 5 0 {}", j(format!("pos d0 v0 v1\npos {edge} v1 v2\nneg {blocked} v2\nhead v1 v2"))),
        // Scan, Map, Semi, Probe, Filter: a slot set to another's (`Let`), then a node, a step on and a comparison.
        format!("join 6 0 {}", j(format!("pos d0 v0 v1\neq v3 v1\npos {node} v3\npos {edge} v3 v2\nlt v0 v2\nhead v0 v2"))),
        // Scan, Agg: each row's count of steps on (none counted 0), the most a step reaches, their sum.
        format!("join 7 0 {}", j(format!("pos d0 v0 v1\ncount {edge} v1 _ v2\nhead v0 v2"))),
        format!("join 8 0 {}", j(format!("pos d0 v0 v1\nmax {edge} v1 _ 1 v2\nhead v1 v2"))),
        format!("join 9 0 {}", j(format!("pos d0 v0 v1\nsum {edge} v1 _ 1 v2\nhead v0 v2"))),
    ]
    .join("\n")
}

/// Each relation's rows, then each probe's step counts, after the component runs to its fixpoint in `mode` (1 walked,
/// 2 by class, 3 both, held to each other: `class_site::Mode`), under `budget` where given; and each probe's runs of
/// its class (`class_runs`).
fn ran(mode: u8, budget: Option<u64>) -> (Vec<Vec<(i64, i64)>>, Vec<Vec<(i64, i64)>>, Vec<u64>) {
    let m = match mode {
        1 => class_site::Mode::Off,
        2 => class_site::Mode::On,
        _ => class_site::Mode::Check,
    };
    class_site::with_mode(m, || ran_in(mode, budget))
}

fn ran_in(mode: u8, budget: Option<u64>) -> (Vec<Vec<(i64, i64)>>, Vec<Vec<(i64, i64)>>, Vec<u64>) {
    let db = connection();
    setup(&db);
    open(&db, &spec()).unwrap();
    if let Some(b) = budget {
        set_budgets(&db, "cls", &(0..10).map(|p| (p, Some(b))).collect::<Vec<_>>()).unwrap();
        // To the fixpoint (`1`): a cut (`5`) goes on from its rows left.
        let mut cuts = 0;
        loop {
            let report = run(&db, "cls", 0).unwrap();
            match report.split_whitespace().last() {
                Some("1") => break,
                Some("5") => cuts += 1,
                _ => panic!("{report}"),
            }
            assert!(cuts < 10_000, "cut on and on");
        }
        assert!(cuts > 0, "the budget cut a probe");
    } else {
        run(&db, "cls", 0).unwrap();
    }
    let counts = step_counts(&db, "cls").unwrap();
    let classes: Vec<u64> = class_runs(&db, "cls").unwrap().iter().copied().collect();
    close(&db, "cls").unwrap();
    let rows: Vec<Vec<(i64, i64)>> = ["path", "reach", "two", "kept", "range", "open", "mapped", "cnt", "mx", "sm"]
        .iter()
        .map(|t| {
            let cols = if *t == "reach" { "c0, 0" } else { "c0, c1" };
            db.prepare(&format!("SELECT DISTINCT {cols} FROM {t} ORDER BY 1, 2")).unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap()
        })
        .collect();
    // Each rule's rows as SQL makes them from the closure's: every row of `path` was a delta once.
    let oracle = |sql: &str| -> Vec<(i64, i64)> { db.prepare(sql).unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap() };
    let want = [
        "SELECT DISTINCT p.c0, 0 FROM p0 p WHERE p.c1 IN (SELECT c0 FROM node) AND p.c1 NOT IN (SELECT c0 FROM blocked) ORDER BY 1, 2",
        "SELECT DISTINCT p.c0, b.c1 FROM p0 p JOIN edge a ON a.c0 = p.c1 JOIN edge b ON b.c0 = a.c1 ORDER BY 1, 2",
        "SELECT DISTINCT p.c0, a.c1 FROM p0 p JOIN edge a ON a.c0 = p.c1 WHERE a.c1 IN (SELECT c0 FROM node) ORDER BY 1, 2",
        "SELECT DISTINCT p.c0, a.c1 FROM p0 p JOIN edge a ON a.c0 = p.c1 WHERE p.c0 < p.c1 AND p.c0 != 5 AND p.c1 <= 250 ORDER BY 1, 2",
        "SELECT DISTINCT a.c0, a.c1 FROM p0 p JOIN edge a ON a.c0 = p.c1 WHERE a.c1 NOT IN (SELECT c0 FROM blocked) ORDER BY 1, 2",
        "SELECT DISTINCT p.c0, a.c1 FROM p0 p JOIN edge a ON a.c0 = p.c1 WHERE p.c1 IN (SELECT c0 FROM node) AND p.c0 < a.c1 ORDER BY 1, 2",
        "SELECT DISTINCT p.c0, (SELECT count(*) FROM edge a WHERE a.c0 = p.c1) FROM p0 p ORDER BY 1, 2",
        "SELECT DISTINCT p.c1, (SELECT max(a.c1) FROM edge a WHERE a.c0 = p.c1) FROM p0 p WHERE EXISTS (SELECT 1 FROM edge a WHERE a.c0 = p.c1) ORDER BY 1, 2",
        "SELECT DISTINCT p.c0, (SELECT coalesce(sum(a.c1), 0) FROM edge a WHERE a.c0 = p.c1) FROM p0 p ORDER BY 1, 2",
    ];
    for (i, sql) in want.iter().enumerate() {
        // `path`'s start rows (its `from`) are not written back: its rows as the rules read them.
        let want = oracle(&format!("WITH p0(c0, c1) AS (SELECT c0, c1 FROM path UNION SELECT c0, c1 FROM edge WHERE c0 < 40) {sql}"));
        let (got, all): (std::collections::BTreeSet<_>, std::collections::BTreeSet<_>) = (rows[i + 1].iter().copied().collect(), want.iter().copied().collect());
        assert!(got == all, "mode {mode}: rule {} against SQL: {} rows, SQL's {}; only made {:?}; only SQL's {:?}", i + 1, got.len(), all.len(), got.difference(&all).take(5).collect::<Vec<_>>(), all.difference(&got).take(5).collect::<Vec<_>>());
    }
    (rows, counts, classes)
}

/// Each rule's class makes the walk's rows and counts.
#[test]
fn a_rules_class_makes_the_walks_rows_and_counts() {
    let walked = ran(1, None);
    assert!(walked.0.iter().all(|r| !r.is_empty()), "every rule makes rows: {:?}", walked.0.iter().map(Vec::len).collect::<Vec<_>>());
    let by_class = ran(2, None);
    assert_eq!(by_class.0, walked.0, "the relations");
    for (p, (c, w)) in by_class.1.iter().zip(&walked.1).enumerate() {
        assert_eq!(c, w, "probe {p}'s step counts, by class then walked");
    }
    assert_eq!(by_class.1.len(), walked.1.len());
    // Each call held to the walk (it panics where they differ).
    let checked = ran(3, None);
    assert_eq!(checked.0, walked.0);
}

/// Measured (`RERAIL_REPEATS`), each rule's class counts its steps' asks as the walk does: a chunk's distinct keys
/// each an ask, new or repeated across chunks and runs; the asks a key its chunk asked for another row answered apart
/// (the walk asks each), so that the two add up to the walk's; a scan's rows by their ids.
#[test]
fn a_rules_class_counts_the_walks_repeats() {
    let measured = |mode: class_site::Mode| super::with_repeats(|| class_site::with_mode(mode, || {
        let db = connection();
        setup(&db);
        open(&db, &spec()).unwrap();
        run(&db, "cls", 0).unwrap();
        let r = super::step_repeats(&db, "cls").unwrap();
        close(&db, "cls").unwrap();
        r
    }));
    let (walked, by_class) = (measured(class_site::Mode::Off), measured(class_site::Mode::On));
    let asks = |c: &[u64; REPEAT_COUNTS]| c[..4].iter().sum::<u64>();
    // The sum (rule 9) is walked either way.
    for (p, (w, c)) in walked.iter().zip(&by_class).enumerate().take(9) {
        assert!(w.iter().any(|s| asks(s) > 0), "probe {p}: the walk's asks: {w:?}");
        for (i, (ws, cs)) in w.iter().zip(c).enumerate() {
            assert_eq!(asks(cs) + cs[8], asks(ws), "probe {p} step {i}: the class's asks and those its chunks shared, the walk's: {cs:?} against {ws:?}");
            assert_eq!(cs[0], ws[0], "probe {p} step {i}: new keys; walked {w:?}, by class {c:?}");
        }
    }
    assert!(by_class.iter().flatten().any(|s| s[8] > 0), "a chunk shared a key");
}

/// Every rule's chain is one a class is built of: each runs by its class, none walked; but the sum (rule 9), which
/// the walk makes (`part_at`: a sum may pass 64 bits, the walk's pending sum), its rows still held to the SQL's.
#[test]
fn each_rule_of_the_component_has_a_class() {
    let (_, _, classes) = ran(2, None);
    assert_eq!(classes.len(), 10, "a probe per rule");
    assert!(classes[..9].iter().all(|&n| n > 0), "every rule but the sum run by its class: {classes:?}");
}

/// Under a budget (decision 0206), cut a chunk of first-step rows at a time and gone on from the rows left, the
/// class makes the relations the walk makes.
#[test]
fn a_class_cut_at_its_budget_makes_the_walks_rows() {
    let walked = ran(1, None);
    let walked_cut = ran(1, Some(3000));
    assert_eq!(walked_cut.0, walked.0, "the walk's relations, cut");
    let cut = ran(2, Some(3000));
    assert_eq!(cut.0, walked.0, "the relations");
    // Checked under the budget: the walk the run's, each call it finished held to the class.
    let checked = ran(3, Some(3000));
    assert_eq!(checked.0, walked.0, "the relations, checked");
}


/// A closure's reader (decision 0561) whose rest's first atom is a view a constant filters (`main.lab WHERE c2 = 1`, a
/// bound source's), probed by the walked column for each row the walk made (`run_join_each_row`): the probe gives the
/// view's source's rows (`Form::Source`, as the walk's `Rows::Source`), which the scan reads as they are, not as the
/// view's places (class_site.rs:299, index out of bounds, on the data layer's rules over 50 files:
/// `main.field WHERE f = …`). Its rows are the same by class and walked, and SQL's.
#[test]
fn a_closure_readers_filtered_view_is_read_by_its_sources_rows() {
    let edge = format!("t:b:{}:{}:ii", hex("edge"), hex("c0, c1"));
    let lab = format!("t:b:{}:{}:ii", hex("main.lab WHERE c2 = 1"), hex("c0, c1"));
    let spec = [
        "name kc".to_owned(),
        "rel r ii".to_owned(),
        "rel o ii".to_owned(),
        // The seeds a join (`SEED`), as the closure form takes them: each node under 30, itself.
        format!("join 0 {} {}", usize::MAX, hex(&format!("pos {edge} v0 v1\nlt v0 i:30\nhead v0 v0"))),
        format!("join 0 0 {}", hex(&format!("pos d0 v0 v1\npos {edge} v1 v2\nhead v0 v2"))),
        // The reader: each walked row's node's steps two on, through the filtered view.
        format!("join 1 0 {}", hex(&format!("pos d0 v0 v1\npos {lab} v1 v2\nhead v0 v2"))),
    ]
    .join("\n");
    let made = |mode: class_site::Mode| class_site::with_mode(mode, || {
        let db = connection();
        // Every node's step to the next (`edge`); in `lab` its step to the next and to two on, those to the next
        // filtered out of the view (`c2` 0): the view's places are not its source's rows.
        let edges: Vec<String> = (0..300).map(|i| format!("({i}, {})", i + 1)).collect();
        db.execute_batch(&format!("CREATE TABLE r(c0, c1); CREATE TABLE o(c0, c1); CREATE TABLE edge(c0, c1); INSERT INTO edge VALUES {};", edges.join(", "))).unwrap();
        let (mut c0, mut c1, mut c2) = (Vec::new(), Vec::new(), Vec::new());
        for i in 0..300i64 {
            for (y, z) in [(i + 1, 0), (i + 2, 1)] {
                c0.push(i);
                c1.push(y);
                c2.push(z);
            }
        }
        let col = |v: Vec<i64>| Some(v.into_iter().collect::<rerail_blocks::vector::Vector<i64>>());
        let modules = crate::code_rule_dsl::facts::vtab::Modules::default();
        modules.bind(&db, "lab", crate::code_rule_dsl::logic::native::component::columns_source(vec!["c0".into(), "c1".into(), "c2".into()], vec![col(c0), col(c1), col(c2)])).unwrap();
        open(&db, &spec).unwrap();
        run(&db, "kc", 0).unwrap();
        let classes: u64 = class_runs(&db, "kc").unwrap().iter().sum();
        close(&db, "kc").unwrap();
        let got: Vec<(i64, i64)> = db.prepare("SELECT DISTINCT c0, c1 FROM o ORDER BY 1, 2").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap();
        (got, classes)
    });
    // Each walked row (x, y), its seed's too: y two on.
    let want: Vec<(i64, i64)> = (0..30).flat_map(|x| (x..300).map(move |y| (x, y + 2))).collect();
    let walked = made(class_site::Mode::Off);
    assert_eq!(walked.0, want, "walked");
    let by_class = made(class_site::Mode::On);
    assert!(by_class.1 > 0, "the reader runs by its class");
    assert_eq!(by_class.0, want, "by class");
    assert_eq!(made(class_site::Mode::Check).0, want, "checked");
}

/// A source read a value at a time (the class's `Data::View`: no block, tape or host view), as the data layer's node
/// sources are: its columns, each row's values, and its lookups by a scan of a column.
struct ByValue {
    names: Vec<String>,
    cols: Vec<Vec<i64>>,
    /// The columns it answers no lookup of (`lookup`'s `None`: a scan's), as a made relation of the data layer's.
    scans: Vec<usize>,
}

impl crate::code_rule_dsl::facts::vtab::Source for ByValue {
    fn columns(&self) -> Vec<String> {
        self.names.clone()
    }
    fn len(&self) -> usize {
        self.cols[0].len()
    }
    fn estimated_matches(&self, _column: usize, _batch: bool) -> usize {
        2
    }
    fn indexed(&self, column: usize) -> bool {
        !self.scans.contains(&column)
    }
    fn lookup(&self, column: usize, values: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> {
        if self.scans.contains(&column) {
            return None;
        }
        Some(self.cols[column].iter().enumerate().filter(|(_, v)| values.contains(v)).map(|(r, _)| r).collect())
    }
    fn value(&self, row: usize, column: usize) -> i64 {
        self.cols[column][row]
    }
}

/// A closure whose rest reads only the walked node (`tgt(c) :- tgt(t), kind(t, k), patkind(k), child(t, c, _)`, the
/// Python library's targets), its rest run for each node reached (`run_join_each`), its first atom a view read a value
/// at a time keyed by the node: each node's rows read anew, not the node's before (`Scanned::read`, kept by its place
/// alone: every node read the first's kind, on the data layer's rules over 50 files). Its rows are the same walked, by
/// class and checked.
#[test]
fn a_closures_rest_keyed_by_the_node_makes_the_walks_rows() {
    // Two of its source's three columns, as the data layer's `kind` (`main.kind`'s node and kind).
    let kind = format!("t:b:{}:{}:ii", hex("main.kd"), hex("c1, c2"));
    let child = format!("t:b:{}:{}:iii", hex("main.ch"), hex("c0, c1, c2"));
    let patkind = format!("t:b:{}:{}:i", hex("patkind"), hex("c0"));
    let seeds = format!("t:b:{}:{}:i", hex("seed"), hex("c0"));
    let spec = [
        "name tg".to_owned(),
        "rel tgt i".to_owned(),
        format!("join 0 {} {}", usize::MAX, hex(&format!("pos {seeds} v0\nhead v0"))),
        format!("join 0 0 {}", hex(&format!("pos d0 v0\npos {kind} v0 v1\npos {patkind} v1\npos {child} v0 v2 v3\nhead v2"))),
        // As the library's second (`kind(t, "as_pattern_target")`): two walks, the keyed form (decision 0570), each
        // rest run for each row made (`run_join_each_row`).
        format!("join 0 0 {}", hex(&format!("pos d0 v0\npos {kind} v0 i:2\npos {child} v0 v1 v2\nhead v1"))),
    ]
    .join("\n");
    let made = |mode: class_site::Mode| class_site::with_mode(mode, || {
        let db = connection();
        // A tree of 1,200 nodes, each node's two children; a node's kind its id mod 3, kind 1 a pattern.
        let n = 1200i64;
        let modules = crate::code_rule_dsl::facts::vtab::Modules::default();
        let names = |k: usize| (0..k).map(|c| format!("c{c}")).collect::<Vec<String>>();
        modules.bind(&db, "kd", std::sync::Arc::new(ByValue { names: names(3), cols: vec![(0..n).map(|i| i / 100).collect(), (0..n).collect(), (0..n).map(|i| i % 3).collect()], scans: Vec::new() })).unwrap();
        let edges: Vec<(i64, i64, i64)> = (0..n).flat_map(|p| [(p, 2 * p + 1, 0), (p, 2 * p + 2, 1)]).filter(|e| e.1 < n).collect();
        modules.bind(&db, "ch", std::sync::Arc::new(ByValue { names: names(3), cols: vec![edges.iter().map(|e| e.0).collect(), edges.iter().map(|e| e.1).collect(), edges.iter().map(|e| e.2).collect()], scans: Vec::new() })).unwrap();
        db.execute_batch("CREATE TABLE tgt(c0); CREATE TABLE patkind(c0); INSERT INTO patkind VALUES (1); CREATE TABLE seed(c0); INSERT INTO seed VALUES (1), (4), (7), (10);").unwrap();
        open(&db, &spec).unwrap();
        run(&db, "tg", 0).unwrap();
        close(&db, "tg").unwrap();
        let got: Vec<i64> = db.prepare("SELECT DISTINCT c0 FROM tgt ORDER BY 1").unwrap().query_map([], |r| r.get(0)).unwrap().collect::<rusqlite::Result<_>>().unwrap();
        got
    });
    let walked = made(class_site::Mode::Off);
    assert!(walked.len() > 10, "the walk reaches nodes: {walked:?}");
    assert_eq!(made(class_site::Mode::On), walked, "by class");
    assert_eq!(made(class_site::Mode::Check), walked, "checked");
}

/// A chunk's node cells as a test makes them: based cells (below 2^32), node `n` of document `n / 100`.
struct Hundreds;

impl crate::code_rule_dsl::facts::vtab::Cells for Hundreds {
    fn document(&self, cell: i64) -> Option<i64> {
        (cell >= 0).then_some(cell / 100)
    }
    fn range(&self, doc: i64) -> Option<[i64; 2]> {
        Some([doc * 100, doc * 100 + 100])
    }
    fn located(&self, cell: i64) -> i64 {
        cell
    }
    fn cell_of(&self, v: i64) -> i64 {
        v
    }
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    fn node_view(&self, _keep: std::sync::Arc<dyn std::any::Any + Send + Sync>) -> Option<crate::code_rule_dsl::facts::vtab::ViewInPlace> {
        None
    }
}

/// A rule that reads nodes' documents (`docof`, a same-document test) where the chunk's nodes are based cells
/// (`JoinRule::cells`): a based cell's document is the cells' (`Cells::document`), not its value's top half, which
/// is 0 for every one. The data layer's rules over 50 files: `wrapper_node`'s document range made 8,133 rows by
/// class against the walk's 8,126. Its rows are the walk's, and SQL's, by class and checked.
#[test]
fn a_based_cells_document_is_the_cells() {
    let pairs = format!("t:b:{}:{}:ii", hex("pairs"), hex("c0, c1"));
    let spec = ["name dc".to_owned(), "rel same ii".to_owned(), format!("join 0 {} {}", usize::MAX, hex(&format!("pos {pairs} v0 v1\ndocof v2 v0\ndocof v2 v1\nhead v0 v1")))].join("\n");
    let made = |mode: class_site::Mode| class_site::with_mode(mode, || {
        let db = connection();
        let rows: Vec<String> = (0..400).map(|i| format!("({i}, {})", (i * 37) % 400)).collect();
        db.execute_batch(&format!("CREATE TABLE same(c0, c1); CREATE TABLE pairs(c0, c1); INSERT INTO pairs VALUES {};", rows.join(", "))).unwrap();
        crate::code_rule_dsl::facts::vtab::bind_cells(&db, Some(std::sync::Arc::new(Hundreds)));
        open(&db, &spec).unwrap();
        run(&db, "dc", 0).unwrap();
        close(&db, "dc").unwrap();
        let got: Vec<(i64, i64)> = db.prepare("SELECT DISTINCT c0, c1 FROM same ORDER BY 1, 2").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap();
        got
    });
    let want: Vec<(i64, i64)> = (0..400).map(|i| (i, (i * 37) % 400)).filter(|&(a, b)| a / 100 == b / 100).collect();
    assert_eq!(made(class_site::Mode::Off), want, "walked");
    assert_eq!(made(class_site::Mode::On), want, "by class");
    assert_eq!(made(class_site::Mode::Check), want, "checked");
}

/// A probe of a view a constant filters, keyed by a column not its first (`main.rr_near_child_ks6 WHERE f = …`,
/// keyed by its second column, on the data layer's rules over 50 files: none of the walk's 1,239 rows by class). Where
/// its source answers no lookup of that column, the walk probes the view's own index of its places
/// (`InRel::view_index`), and so does the class (`Form::Places`), not the source. Its rows are the walk's, by class and
/// checked.
#[test]
fn a_probe_of_a_filtered_view_by_its_second_column_finds_the_walks_rows() {
    // Its source held whole, answering every lookup, and answering none of the key's column: the last as the data
    // layer's, probed by the view's own index of its places (`InRel::view_index`).
    for scans in [None, Some(Vec::new()), Some(vec![1])] {
        let starts = format!("t:b:{}:{}:i", hex("starts"), hex("c0"));
        let near = format!("t:b:{}:{}:ii", hex("main.near WHERE c2 = 1"), hex("c0, c1"));
        let spec = ["name fv".to_owned(), "rel out ii".to_owned(), format!("join 0 {} {}", usize::MAX, hex(&format!("pos {starts} v0\npos {near} v1 v0\nhead v0 v1")))].join("\n");
        let made = |mode: class_site::Mode| class_site::with_mode(mode, || {
            let db = connection();
            let (mut c0, mut c1, mut c2) = (Vec::new(), Vec::new(), Vec::new());
            for i in 0..600i64 {
                c0.push(i);
                c1.push(i % 50);
                c2.push(i % 3 / 2);
            }
            let modules = crate::code_rule_dsl::facts::vtab::Modules::default();
            let names: Vec<String> = ["c0", "c1", "c2"].map(String::from).to_vec();
            let source: std::sync::Arc<dyn crate::code_rule_dsl::facts::vtab::Source> = if let Some(scans) = scans.clone() {
                std::sync::Arc::new(ByValue { names, cols: vec![c0, c1, c2], scans })
            } else {
                let col = |v: Vec<i64>| Some(v.into_iter().collect::<rerail_blocks::vector::Vector<i64>>());
                crate::code_rule_dsl::logic::native::component::columns_source(names, vec![col(c0), col(c1), col(c2)])
            };
            modules.bind(&db, "near", source).unwrap();
            let starts: Vec<String> = (0..50).step_by(3).map(|i| format!("({i})")).collect();
            db.execute_batch(&format!("CREATE TABLE out(c0, c1); CREATE TABLE starts(c0); INSERT INTO starts VALUES {};", starts.join(", "))).unwrap();
            open(&db, &spec).unwrap();
            run(&db, "fv", 0).unwrap();
            close(&db, "fv").unwrap();
            let got: Vec<(i64, i64)> = db.prepare("SELECT DISTINCT c0, c1 FROM out ORDER BY 1, 2").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap();
            got
        });
        let mut want: Vec<(i64, i64)> = (0..600i64).filter(|i| i % 3 / 2 == 1 && (i % 50) % 3 == 0).map(|i| (i % 50, i)).collect();
        want.sort_unstable();
        assert_eq!(made(class_site::Mode::Off), want, "walked, scans {scans:?}");
        assert_eq!(made(class_site::Mode::On), want, "by class, scans {scans:?}");
        assert_eq!(made(class_site::Mode::Check), want, "checked, scans {scans:?}");
    }
}

/// A rule whose head is bound by its first step, then a probe that binds a slot the head never reads, a test of it,
/// and a witness (an atom that binds, then its tests): the walk takes one witness from the tail, a head row a
/// binding. The data layer's `demand_p50_rr_h_cover` (a probe of `p50_reset` past its tail) made 1,810 rows by class
/// against the walk's 844, the class's witness cut placed past the probe. Its rows and their count are the walk's,
/// checked.
#[test]
fn a_witness_past_a_probe_past_the_tail_makes_a_row_a_binding() {
    let a = format!("t:b:{}:{}:ii", hex("ta"), hex("c0, c1"));
    let b = format!("t:b:{}:{}:ii", hex("tb"), hex("c0, c1"));
    let c = format!("t:b:{}:{}:i", hex("tc"), hex("c0"));
    let body = format!("pos {a} v0 v1\npos {b} v1 v2\npos {c} v2\npos {b} v1 v3\npos {c} v3\nhead v0 v1");
    let spec = ["name wt".to_owned(), "rel out ii".to_owned(), format!("join 0 {} {}", usize::MAX, hex(&body))].join("\n");
    let made = |mode: class_site::Mode| class_site::with_mode(mode, || {
        let db = connection();
        let ta: Vec<String> = (0..40).map(|i| format!("({i}, {})", i % 10)).collect();
        // Each key has five rows, three of them held by `tc`.
        let tb: Vec<String> = (0..10).flat_map(|k| (0..5).map(move |x| format!("({k}, {})", k * 10 + x))).collect();
        let tc: Vec<String> = (0..10).flat_map(|k| (0..3).map(move |x| format!("({})", k * 10 + x))).collect();
        db.execute_batch(&format!("CREATE TABLE out(c0, c1); CREATE TABLE ta(c0, c1); CREATE TABLE tb(c0, c1); CREATE TABLE tc(c0); INSERT INTO ta VALUES {}; INSERT INTO tb VALUES {}; INSERT INTO tc VALUES {};", ta.join(", "), tb.join(", "), tc.join(", "))).unwrap();
        open(&db, &spec).unwrap();
        run(&db, "wt", 0).unwrap();
        close(&db, "wt").unwrap();
        let got: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM out ORDER BY 1, 2").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap();
        got
    });
    let want: Vec<(i64, i64)> = (0..40).map(|i| (i, i % 10)).collect();
    assert_eq!(made(class_site::Mode::Off), want, "walked");
    assert_eq!(made(class_site::Mode::On), want, "by class");
    assert_eq!(made(class_site::Mode::Check), want, "checked");
}

/// A rule whose first step reads an input by a constant key (a view's scan, `Kind::ViewScan`), cut under a budget
/// (decision 0206) and checked: the class runs aside over the rows the cut left (`run_aside`'s `only`, no budget of
/// its own), not every row of its key. The dead-code program's `imports` by its kind read 108,078 rows by class
/// against the walk's 8,097 left. Its rows are the walk's, by class and checked.
#[test]
fn a_first_scan_by_a_constant_cut_under_a_budget_reads_the_rows_left() {
    let t = format!("t:b:{}:{}:iii", hex("tk"), hex("c0, c1, c2"));
    let spec = ["name vc".to_owned(), "rel out ii".to_owned(), format!("join 0 {} {}", usize::MAX, hex(&format!("pos {t} i:7 v0 v1\nhead v0 v1")))].join("\n");
    let made = |mode: class_site::Mode| class_site::with_mode(mode, || {
        let db = connection();
        let rows: Vec<String> = (0..6000).map(|i| format!("({}, {i}, {})", 7 + i % 2, i % 13)).collect();
        db.execute_batch(&format!("CREATE TABLE out(c0, c1); CREATE TABLE tk(c0, c1, c2); INSERT INTO tk VALUES {};", rows.join(", "))).unwrap();
        open(&db, &spec).unwrap();
        set_budgets(&db, "vc", &[(0, Some(1000))]).unwrap();
        let mut cuts = 0;
        loop {
            let report = run(&db, "vc", 0).unwrap();
            match report.split_whitespace().last() {
                Some("1") => break,
                Some("5") => cuts += 1,
                _ => panic!("{report}"),
            }
            assert!(cuts < 10_000, "cut on and on");
        }
        assert!(cuts > 0, "the budget cut the probe");
        close(&db, "vc").unwrap();
        let got: Vec<(i64, i64)> = db.prepare("SELECT DISTINCT c0, c1 FROM out ORDER BY 1, 2").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap();
        got
    });
    let mut want: Vec<(i64, i64)> = (0..6000i64).filter(|i| i % 2 == 0).map(|i| (i, i % 13)).collect();
    want.sort_unstable();
    assert_eq!(made(class_site::Mode::Off), want, "walked");
    assert_eq!(made(class_site::Mode::On), want, "by class");
    assert_eq!(made(class_site::Mode::Check), want, "checked");
}

/// A rule whose witness past its tail probes a relation of its own recursion (`c0`, its rows so far): the dead-code
/// program's `flow0(m)`, past `decl_class` binding the head, `dead_traits` binding `$pn` then `flow_dispatch(c, pn)`.
/// The class's witness reads it as any probe (`witness_reader`); such a rule walked, 316 ms of the run, where the
/// order a directive forced ran by class. It runs by class, its rows the walk's, checked.
#[test]
fn a_witness_probing_its_recursions_relation_runs_by_class() {
    let edge = format!("t:b:{}:{}:ii", hex("edge"), hex("c0, c1"));
    let dc = format!("t:b:{}:{}:ii", hex("dc"), hex("c0, c1"));
    let dt = format!("t:b:{}:{}:ii", hex("dt"), hex("c0, c1"));
    let spec = [
        "name wr".to_owned(),
        "rel fd ii".to_owned(),
        "rel out i".to_owned(),
        format!("join 0 {} {}", usize::MAX, hex(&format!("pos {edge} v0 v1\nhead v0 v1"))),
        format!("join 0 0 {}", hex(&format!("pos d0 v0 v1\npos {edge} v1 v2\nhead v0 v2"))),
        // out(m) :- fd(n, c) new, dc(n, m), dt(m, p), fd(c, p).
        format!("join 1 0 {}", hex(&format!("pos d0 v0 v1\npos {dc} v0 v2\npos {dt} v2 v3\npos c0 v1 v3\nhead v2"))),
    ]
    .join("\n");
    let made = |mode: class_site::Mode| class_site::with_mode(mode, || {
        let db = connection();
        // A chain of 20 steps; each node n's m is n + 100, whose p are n + 3 (reached from n's successors while n + 3
        // is on the chain) and n + 50 (never).
        let edges: Vec<String> = (0..20).map(|i| format!("({i}, {})", i + 1)).collect();
        let dcs: Vec<String> = (0..20).map(|n| format!("({n}, {})", n + 100)).collect();
        let dts: Vec<String> = (0..20).flat_map(|n| [format!("({}, {})", n + 100, n + 3), format!("({}, {})", n + 100, n + 50)]).collect();
        db.execute_batch(&format!(
            "CREATE TABLE fd(c0, c1); CREATE TABLE out(c0); CREATE TABLE edge(c0, c1); CREATE TABLE dc(c0, c1); CREATE TABLE dt(c0, c1); INSERT INTO edge VALUES {}; INSERT INTO dc VALUES {}; INSERT INTO dt VALUES {};",
            edges.join(", "),
            dcs.join(", "),
            dts.join(", ")
        ))
        .unwrap();
        open(&db, &spec).unwrap();
        run(&db, "wr", 0).unwrap();
        let classes: Vec<u64> = class_runs(&db, "wr").unwrap().iter().copied().collect();
        close(&db, "wr").unwrap();
        let got: Vec<i64> = db.prepare("SELECT c0 FROM out ORDER BY 1").unwrap().query_map([], |r| r.get(0)).unwrap().collect::<rusqlite::Result<_>>().unwrap();
        (got, classes)
    });
    let want: Vec<i64> = (0..=17).map(|n| n + 100).collect();
    assert_eq!(made(class_site::Mode::Off).0, want, "walked");
    let (by_class, classes) = made(class_site::Mode::On);
    assert_eq!(by_class, want, "by class");
    assert!(classes.get(2).is_some_and(|&n| n > 0), "the rule run by its class: {classes:?}");
    assert_eq!(made(class_site::Mode::Check).0, want, "checked");
}
