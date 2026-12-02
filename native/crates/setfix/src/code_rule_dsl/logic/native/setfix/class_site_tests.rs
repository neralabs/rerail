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

