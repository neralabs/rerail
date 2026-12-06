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
        "CREATE TABLE path(c0, c1); CREATE TABLE reach(c0); CREATE TABLE two(c0, c1); CREATE TABLE kept(c0, c1); CREATE TABLE range(c0, c1); CREATE TABLE open(c0, c1); CREATE TABLE mapped(c0, c1); CREATE TABLE cnt(c0, c1); CREATE TABLE mx(c0, c1); CREATE TABLE sm(c0, c1); CREATE TABLE back(c0, c1); CREATE TABLE wit(c0, c1);\nCREATE TABLE edge(c0, c1); INSERT INTO edge VALUES {};\nCREATE TABLE node(c0); INSERT INTO node VALUES {};\nCREATE TABLE blocked(c0); INSERT INTO blocked VALUES {};",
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
        "rel back ii".to_owned(),
        "rel wit ii".to_owned(),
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
        // Scan, Semi of every column of the component's `reach` (its first order unbuilt): the set answers it.
        format!("join 10 0 {}", j("pos d0 v0 v1\npos c1 v1\nhead v0 v1".to_owned())),
        // Scan, Semi: past the tail (the head reads no slot `edge` binds) a step on whose comparison reads what it
        // binds, fused into it: a semi-join whose match passes the comparison (`RowProg::filters`).
        format!("join 11 0 {}", j(format!("pos d0 v0 v1\npos {edge} v1 v2\nlt v2 v0\nhead v0 v1"))),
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
        set_budgets(&db, "cls", &(0..12).map(|p| (p, Some(b))).collect::<Vec<_>>()).unwrap();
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
    let rows: Vec<Vec<(i64, i64)>> = ["path", "reach", "two", "kept", "range", "open", "mapped", "cnt", "mx", "sm", "back", "wit"]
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
    // Rules 1 to 9, and 11: rule 10 (`back`) reads `path`'s delta against `reach` whole, its rows as the waves meet
    // them, no SQL closure; they are held to the walk's.
    for (i, sql) in want.iter().enumerate() {
        let rule = if i < 9 { i + 1 } else { i + 2 };
        // `path`'s start rows (its `from`) are not written back: its rows as the rules read them.
        let want = oracle(&format!("WITH p0(c0, c1) AS (SELECT c0, c1 FROM path UNION SELECT c0, c1 FROM edge WHERE c0 < 40) {sql}"));
        let (got, all): (std::collections::BTreeSet<_>, std::collections::BTreeSet<_>) = (rows[rule].iter().copied().collect(), want.iter().copied().collect());
        assert!(got == all, "mode {mode}: rule {rule} against SQL: {} rows, SQL's {}; only made {:?}; only SQL's {:?}", got.len(), all.len(), got.difference(&all).take(5).collect::<Vec<_>>(), all.difference(&got).take(5).collect::<Vec<_>>());
    }
    // Rule 11 (`wit`), a semi-join past the tail whose match passes a comparison, against SQL.
    let want = oracle("WITH p0(c0, c1) AS (SELECT c0, c1 FROM path UNION SELECT c0, c1 FROM edge WHERE c0 < 40) SELECT DISTINCT p.c0, p.c1 FROM p0 p WHERE EXISTS (SELECT 1 FROM edge a WHERE a.c0 = p.c1 AND a.c1 < p.c0) ORDER BY 1, 2");
    assert!(rows[11] == want, "mode {mode}: rule 11 against SQL: {} rows, SQL's {}", rows[11].len(), want.len());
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

/// Every rule's chain is one a class is built of: each runs by its class, none walked (rule 11 a semi-join past the
/// tail, its comparison fused; rule 9 a sum, run once offering: `Plan::sums`).
#[test]
fn each_rule_of_the_component_has_a_class() {
    let (_, _, classes) = ran(2, None);
    assert_eq!(classes.len(), 12, "a probe per rule");
    assert!(classes.iter().all(|&n| n > 0), "every rule run by its class: {classes:?}");
}

/// Each rule's class run names its chain by its signature (`class_site::signature`): its parts as the plan and the
/// generator name them, each reader's form by the layout it reads as it lies, and the head's write.
#[test]
fn a_class_runs_chain_line_names_each_parts_form() {
    let chains = class_site::with_mode(class_site::Mode::On, || {
        let db = connection();
        setup(&db);
        open(&db, &spec()).unwrap();
        run(&db, "cls", 0).unwrap();
        let chains = class_chains(&db, "cls").unwrap();
        close(&db, "cls").unwrap();
        chains
    });
    let chains: Vec<String> = chains.into_iter().map(|c| c.expect("every rule run by its class")).collect();
    for c in &chains {
        println!("{c}");
    }
    // Each part that reads rows names its form; a filter none.
    for c in &chains {
        let line = c.strip_prefix(class_site::CHAIN).expect("a chain line");
        for part in line.split(" · ") {
            let name = part.split('<').next().unwrap();
            let reads = matches!(name, "Scan" | "Probe" | "Semi" | "Anti" | "Agg" | "Emit");
            assert_eq!(part.contains('<'), reads, "{part} in {line}");
        }
    }
    // Each rule's, as today's layouts lie: `edge`, `node` and `blocked`, each probed by one column, through their
    // value-keyed index in their block, as the walk reads them (`ByValue`: decided at the component's open, S3, where
    // the order a probe holds is built); `reach`, the component's, through its one key-led run (`Search<KeyLed>`); a probe whose column after its keys a later comparison ranges narrowed to the
    // range (`Ranged`); rule 4's first scan reads its run whole, its comparisons fused into it. The head's write as its plan
    // opens it (AD-015: each relation's first order fixed when made): led by its first column where the rows arrive
    // so, written sorted where they lead with none of it.
    let want = [
        "Scan<OneRun> · Probe<ByValue> · Emit<Led<1>>",
        "Scan<OneRun> · Semi<ByValue> · Anti<ByValue> · Emit<Planned>",
        "Scan<OneRun> · Probe<ByValue> · Probe<ByValue> · Emit<Led<1>>",
        "Scan<OneRun> · Probe<ByValue> · Semi<ByValue> · Emit<Led<1>>",
        "Scan<OneRun> · Probe<ByValue> · Emit<Led<1>>",
        "Scan<OneRun> · Probe<ByValue> · Anti<ByValue> · Emit<WriterSorted>",
        "Scan<OneRun> · Map · Semi<ByValue> · Probe<Ranged> · Emit<Led<1>>",
        "Scan<OneRun> · Agg<ByValue> · Emit<Led<1>>",
        "Scan<OneRun> · Agg<ByValue> · Emit<WriterSorted>",
        "Scan<OneRun> · Agg<ByValue> · Emit<Led<1>>",
        "Scan<OneRun> · Semi<Search<KeyLed>> · Emit<Planned>",
        "Scan<OneRun> · Semi<Ranged> · Emit<Planned>",
    ];
    let got: Vec<&str> = chains.iter().map(|c| c.strip_prefix(class_site::CHAIN).unwrap()).collect();
    assert_eq!(got, want);
}

/// A sum past 64 bits is the walk's (its pending sum, an error where a step or the head reads it): the class runs the
/// rule, leaves it to the walk after it where a binding's sum passes them (`class_site::run`'s `None`), and the run
/// ends as the walk's does. A sum within them is the class's, its rows the walk's.
#[test]
fn a_sum_past_64_bits_is_left_to_the_walk() {
    let ran = |mode: class_site::Mode, big: i64| {
        class_site::with_mode(mode, || {
            let db = connection();
            db.execute_batch(&format!(
                "CREATE TEMP TABLE k (c0); INSERT INTO k VALUES (1), (2); CREATE TEMP TABLE v (c0, c1); INSERT INTO v VALUES (1, {big}), (1, 3), (2, 5), (2, 7); CREATE TEMP TABLE h0 (c0, c1);"
            ))
            .unwrap();
            let k = format!("t:x:{}:{}:i", hex("temp.k"), hex("c0"));
            let v = format!("t:x:{}:{}:ii", hex("temp.v"), hex("c0, c1"));
            let rule = format!("pos {k} v0\nsum {v} v0 _ 1 v1\nhead v0 v1");
            let spec = ["name sums".to_owned(), "rel h0 ii empty".into(), format!("seed 0 {}", hex(&rule))].join("\n");
            open(&db, &spec).unwrap();
            let ended = run(&db, "sums", 0).map(|_| ()).map_err(|e| e.to_string());
            let classes: u64 = class_runs(&db, "sums").unwrap().iter().sum();
            if ended.is_err() {
                return (ended.map(|()| Vec::new()), classes);
            }
            close(&db, "sums").unwrap();
            let rows: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM temp.h0 ORDER BY 1").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
            (Ok(rows), classes)
        })
    };
    let (walked, _) = ran(class_site::Mode::Off, 10);
    assert_eq!(walked, Ok(vec![(1, 13), (2, 12)]), "each key's sum");
    let (by_class, classes) = ran(class_site::Mode::On, 10);
    assert_eq!(by_class, walked, "the class's rows");
    assert!(classes > 0, "the sum ran by its class");
    let (walked, _) = ran(class_site::Mode::Off, i64::MAX);
    assert!(walked.is_err(), "the head reads a sum past 64 bits: {walked:?}");
    let (by_class, classes) = ran(class_site::Mode::On, i64::MAX);
    assert_eq!(by_class, walked, "the walk's ending, after the class");
    assert!(classes > 0, "the class ran first");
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


/// A text a rule builds (`str_concat`), compared by `ne`, then the key of a probe (reach_edges' `probe1-exists` of a
/// cat): the class reads the text's atom, `NO_ATOM` where the store holds none, as the probe's key (`Plan::anti`), and
/// makes the walk's rows.
#[test]
fn a_built_text_keys_a_later_probe_by_its_atom() {
    let ran = |mode: class_site::Mode| {
        class_site::with_mode(mode, || {
            let db = connection();
            crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
            let names: Vec<String> = (0..300).map(|i| format!("('n{i}', {i})")).collect();
            // Every third name's `_x` form is a symbol `m` holds; every fifth's is a symbol no relation holds.
            let held: Vec<String> = (0..300).filter(|i| i % 3 == 0).map(|i| format!("('n{i}_x')")).collect();
            db.execute_batch(&format!(
                "CREATE TEMP TABLE n (c0, c1); INSERT INTO n VALUES {}; CREATE TEMP TABLE m (c0); INSERT INTO m VALUES {}; CREATE TEMP TABLE h0 (c0, c1);",
                names.join(", "),
                held.join(", ")
            ))
            .unwrap();
            let syms = symbols(&db).unwrap();
            for i in (0..300).filter(|i| i % 5 == 0) {
                syms.write().unwrap().id(&format!("n{i}_x"));
            }
            let n = format!("t:x:{}:{}:si", hex("temp.n"), hex("c0, c1"));
            let m = format!("t:x:{}:{}:s", hex("temp.m"), hex("c0"));
            let rule = format!("pos {n} v0 v1\nfunc str_concat v2 v0 x:{}\nne v2 v0\npos {m} v2\nhead v0 v1", hex("_x"));
            let spec = ["name built".to_owned(), "rel h0 si empty".into(), format!("seed 0 {}", hex(&rule))].join("\n");
            open(&db, &spec).unwrap();
            run(&db, "built", 0).unwrap();
            let classes: Vec<u64> = class_runs(&db, "built").unwrap().iter().copied().collect();
            close(&db, "built").unwrap();
            let rows: Vec<i64> = db.prepare("SELECT c1 FROM temp.h0 ORDER BY 1").unwrap().query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect();
            (rows, classes)
        })
    };
    let (walked, _) = ran(class_site::Mode::Off);
    assert_eq!(walked, (0..300).filter(|i| i % 3 == 0).collect::<Vec<i64>>(), "the names whose `_x` form `m` holds");
    let (by_class, classes) = ran(class_site::Mode::On);
    assert_eq!(by_class, walked, "the class's rows");
    assert!(classes.iter().any(|&n| n > 0), "the rule ran by its class: {classes:?}");
    ran(class_site::Mode::Check);
}

/// `split_dot(q, m, x)`'s split at the last "." (`$q = @cat($m, $x)`, `@contains($x, ".") = 0`: `Step::Split::last`)
/// past a scan, by class: each part a text made of the whole (`Make::LastDot`). Its parts only looked up (a probe of
/// `p` by both), made into the head, one compared with a constant, one no step reads (`rf_walk`'s `split_dot(p, p2,
/// _)`), and one a later function reads (whose `Kind::Func` has no CPU class since d56d445326:
/// `class_code_calls_nothing_of_setfix`, so that form walks, counted unfit, while its rows remain the walk's). Wholes
/// with no ".", a "." first (no row), several, and one last (an empty second part). The class's rows are the walk's,
/// and the check (each class held to the walk at each call) passes.
#[test]
fn a_split_at_the_last_dot_runs_by_its_class_in_each_form_of_its_parts() {
    let dot = hex(".");
    let forms = [
        ("looked up", format!("cat v0 v1 v2\ntest contains v2 x:{dot} 0\npos P v1 v2\nhead v0"), "s", true),
        ("made", format!("cat v0 v1 v2\ntest contains v2 x:{dot} 0\nhead v1 v2"), "ss", true),
        ("compared", format!("cat v0 x:{} v2\ntest contains v2 x:{dot} 0\nhead v0 v2", hex("m3")), "ss", true),
        ("one unread", format!("cat v0 v1 v2\ntest contains v2 x:{dot} 0\nhead v0 v1"), "ss", true),
        // A part read by a later function (`py_qlast`'s `@rr_strlen(m)`): bound by the split; `Kind::Func` has no CPU
        // class since d56d445326 (`class_code_calls_nothing_of_setfix`), so it walks, counted unfit.
        ("read by a function", format!("cat v0 v1 v2\ntest contains v2 x:{dot} 0\nfunc rr_strlen v3 v1\nlt v3 i:3\nhead v1 v2"), "ss", false),
    ];
    for (what, rest, cols, runs_by_class) in forms {
        let ran = |mode: class_site::Mode| {
            class_site::with_mode(mode, || {
                let db = connection();
                crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
                let w: Vec<String> = (0..300)
                    .flat_map(|i| [format!("('m{}.x{}')", i % 7, i % 11), format!("('a{i}')"), format!("('.h{i}')"), format!("('p{i}.q.r{}')", i % 5), format!("('t{}.')", i % 13)])
                    .collect();
                let p: Vec<String> = (0..7).flat_map(|m| (0..11).filter(move |x| (m + x) % 2 == 0).map(move |x| format!("('m{m}', 'x{x}')"))).chain((0..300).filter(|i| i % 3 == 0).map(|i| format!("('p{i}.q', 'r{}')", i % 5))).collect();
                db.execute_batch(&format!("CREATE TEMP TABLE w (c0); INSERT INTO w VALUES {}; CREATE TEMP TABLE p (c0, c1); INSERT INTO p VALUES {}; CREATE TEMP TABLE h0 (c0, c1); CREATE TEMP TABLE h1 (c0);", w.join(", "), p.join(", "))).unwrap();
                let (wt, pt) = (format!("t:x:{}:{}:s", hex("temp.w"), hex("c0")), format!("t:x:{}:{}:ss", hex("temp.p"), hex("c0, c1")));
                let rule = format!("pos {wt} v0\n{}", rest.replace("pos P", &format!("pos {pt}")));
                let head = if cols == "s" { "h1" } else { "h0" };
                let spec = ["name split".to_owned(), format!("rel {head} {cols} empty"), format!("seed 0 {}", hex(&rule))].join("\n");
                open(&db, &spec).unwrap();
                run(&db, "split", 0).unwrap();
                let classes: u64 = class_runs(&db, "split").unwrap().iter().sum();
                close(&db, "split").unwrap();
                let text = |c: &str| format!("CASE typeof({c}) WHEN 'integer' THEN sym_text({c}) ELSE {c} END");
                let second = if cols == "s" { "''".to_owned() } else { text("c1") };
                let rows: Vec<(String, String)> = db.prepare(&format!("SELECT {}, {second} FROM temp.{head} ORDER BY 1, 2", text("c0"))).unwrap()
                    .query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap();
                (rows, classes)
            })
        };
        let (walked, _) = ran(class_site::Mode::Off);
        assert!(!walked.is_empty(), "{what}: the walk made rows");
        assert!(!walked.iter().any(|(a, b)| a.starts_with(".h") || b.starts_with(".h")), "{what}: a \".\" first splits into no row");
        let (by_class, classes) = ran(class_site::Mode::On);
        assert_eq!(by_class, walked, "{what}: the class's rows are the walk's");
        assert_eq!(classes > 0, runs_by_class, "{what}: class runs {classes} (expected by class: {runs_by_class})");
        ran(class_site::Mode::Check);
    }
}

/// A closure over edges that repeat under labels no rule reads (`e3(a, b, label)`, each edge under three labels):
/// `lp(x, z) :- lp(x, y), e3(y, z, _), x != z`. The class passes over a candidate equal on the columns the rule reads
/// to the one before it (`Ordered::repeat`): it makes the walk's rows from fewer bindings, and the walk passes over
/// none.
#[test]
fn a_candidate_repeating_the_columns_its_rule_reads_is_passed_over() {
    let e3 = format!("t:b:{}:{}:iii", hex("e3"), hex("c0, c1, c2"));
    let spec = [
        "name rep".to_owned(),
        format!("rel lp ii from {}", hex("SELECT c0, c1 FROM e3 WHERE c0 < 20")),
        // `x != z`, as flow0's step past a node: a join, not the closure's own algorithm (`closure`).
        format!("join 0 0 {}", hex(&format!("pos d0 v0 v1\npos {e3} v1 v2 _\nne v0 v2\nhead v0 v2"))),
    ]
    .join("\n");
    let run_mode = |mode: class_site::Mode| -> (Vec<(i64, i64)>, u64) {
        class_site::with_mode(mode, || {
            let db = connection();
            let rows: Vec<String> = (0..200).flat_map(|i| [format!("({i}, {}, 0)", i + 1), format!("({i}, {}, 1)", i + 1), format!("({i}, {}, 2)", i + 1), format!("({i}, {}, 0)", (i * 7) % 200)]).collect();
            db.execute_batch(&format!("CREATE TABLE lp(c0, c1); CREATE TABLE e3(c0, c1, c2); INSERT INTO e3 VALUES {};", rows.join(", "))).unwrap();
            open(&db, &spec).unwrap();
            class_site::take_repeats();
            run(&db, "rep", 0).unwrap();
            let repeats = class_site::take_repeats();
            close(&db, "rep").unwrap();
            let got = db.prepare("SELECT DISTINCT c0, c1 FROM lp ORDER BY 1, 2").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap();
            (got, repeats)
        })
    };
    let (walked, walk_repeats) = run_mode(class_site::Mode::Off);
    assert!(walked.len() > 1000, "the closure's rows: {}", walked.len());
    assert_eq!(walk_repeats, 0, "the walk passes over none");
    let (by_class, class_repeats) = run_mode(class_site::Mode::On);
    assert_eq!(by_class, walked, "the class's rows, the walk's");
    assert!(class_repeats > 0, "the class passed over the edges' repeats under other labels");
    // Each call held to the walk: its rows (not its counts: fewer bindings past the repeats).
    let (checked, _) = run_mode(class_site::Mode::Check);
    assert_eq!(checked, walked);
}

/// A lookup that binds of a view chosen by a constant (`child WHERE c2 = 7` by its parent) reads each key's matches as
/// the walk's probe does (`View::find_read`, `Form::Read`): the source's read hands each match with its values, and
/// none is read again a value a call. A list of the matches, each then read a value at a time (`Form::Source`'s), was
/// `rf_in`'s `near_child WHERE f = …`, twice the walk's CPU. The class's rows are the walk's.
/// A view made on lookup whose rows lie in no block is read by no class: a class reading it would call its source
/// (setfix's), which class code never does (`class_code_calls_nothing_of_setfix`). Its rule walks, counted unfit.
#[test]
fn a_lookup_of_a_view_chosen_by_a_constant_reads_its_matches_as_found() {
    use crate::code_rule_dsl::facts::vtab::Source;
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    static VALUES: AtomicU64 = AtomicU64::new(0);
    static READS: AtomicU64 = AtomicU64::new(0);
    // Each parent p < 60 has children 100p + i under field 7 (i < p % 4) and 100p + 50 + i under field 8 (i < 3).
    struct Child(Vec<[i64; 3]>);
    impl Source for Child {
        fn laid(&self) -> rerail_blocks::order::Laid {
            rerail_blocks::order::Laid::stated(self.0.len() as u32, rerail_blocks::order::Order::every(3), &|r, c| self.0[r as usize][c])
        }
        fn columns(&self) -> Vec<String> {
            vec!["c0".into(), "c1".into(), "c2".into()]
        }
        fn len(&self) -> usize {
            self.0.len()
        }
        fn estimated_matches(&self, _column: usize, _batch: bool) -> usize {
            4
        }
        fn indexed(&self, column: usize) -> bool {
            column == 0
        }
        fn lookup(&self, column: usize, values: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> {
            Some((0..self.0.len()).filter(|&r| values.contains(&self.0[r][column])).collect())
        }
        fn lookup_read(&self, column: usize, value: i64, columns: &[usize], each: &mut dyn FnMut(usize, &[i64])) -> bool {
            READS.fetch_add(1, Relaxed);
            for (r, row) in self.0.iter().enumerate().filter(|(_, row)| row[column] == value) {
                let vals: Vec<i64> = columns.iter().map(|&c| row[c]).collect();
                each(r, &vals);
            }
            true
        }
        fn value(&self, row: usize, column: usize) -> i64 {
            VALUES.fetch_add(1, Relaxed);
            self.0[row][column]
        }
    }
    let rows: Vec<[i64; 3]> = (0..60).flat_map(|p| (0..p % 4).map(move |i| [p, 100 * p + i, 7]).chain((0..3).map(move |i| [p, 100 * p + 50 + i, 8]))).collect();
    let child = Arc::new(Child(rows));
    let run_as = |m: class_site::Mode| {
        class_site::with_mode(m, || {
            let db = connection();
            let seeds: Vec<String> = (0..60).map(|i| format!("({i}, {i})")).collect();
            db.execute_batch(&format!("CREATE TABLE seed(c0, c1); INSERT INTO seed VALUES {}; CREATE TABLE out(c0, c1);", seeds.join(", "))).unwrap();
            let modules = crate::code_rule_dsl::facts::vtab::Modules::default();
            modules.bind(&db, "under", Arc::clone(&child) as Arc<dyn Source>).unwrap();
            let view = format!("t:b:{}:{}:ii", hex("main.under WHERE c2 = 7"), hex("c0, c1"));
            let spec = [
                "name kids".to_owned(),
                format!("rel seed ii from {}", hex("SELECT c0, c1 FROM seed")),
                "rel out ii".to_owned(),
                format!("join 1 0 {}", hex(&format!("pos d0 v0 v9\npos {view} v0 v1\nhead v0 v1"))),
            ]
            .join("\n");
            open(&db, &spec).unwrap();
            VALUES.store(0, Relaxed);
            READS.store(0, Relaxed);
            run(&db, "kids", 0).unwrap();
            let classes: Vec<u64> = class_runs(&db, "kids").unwrap().iter().copied().collect();
            let (values, reads) = (VALUES.load(Relaxed), READS.load(Relaxed));
            close(&db, "kids").unwrap();
            let mut out: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM out").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap();
            out.sort_unstable();
            (out, classes, values, reads)
        })
    };
    let (walked, _, _, _) = run_as(class_site::Mode::Off);
    let (by_class, classes, values, reads) = run_as(class_site::Mode::On);
    let want: usize = (0..60).map(|p| (p % 4) as usize).sum();
    assert_eq!(walked.len(), want, "each parent's field-7 children");
    assert_eq!(by_class, walked, "the class's rows are the walk's");
    assert_eq!(classes.iter().sum::<u64>(), 0, "a view made on lookup read by no class: {classes:?} ({reads} reads, {values} values)");
}

/// A lookup that binds of a view chosen by a constant, keyed on the column its source reads its rows by their own id
/// in (a node's: `near_child WHERE f = …` by its child), is the walk's node read a chunk at once (`Form::Own`,
/// `read_own_batch`): the constant's column read with the others and checked. Refused it (a view with constants),
/// `rf_in`'s class looked each node up alone, twice the walk's CPU. The class's rows are the walk's.
/// A view made on lookup whose rows lie in no block is read by no class: a class reading it would call its source
/// (setfix's), which class code never does (`class_code_calls_nothing_of_setfix`). Its rule walks, counted unfit.
#[test]
fn a_node_read_of_a_view_chosen_by_a_constant_reads_a_chunk_at_once() {
    use crate::code_rule_dsl::facts::vtab::{ProbeCursor, Source};
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    static VALUES: AtomicU64 = AtomicU64::new(0);
    static BATCHES: AtomicU64 = AtomicU64::new(0);
    // Node 100p + i is parent p's child under field 7 (i < p % 4) or 8 (50 ≤ i < 53): a row a node, by its id.
    struct Nodes(Vec<[i64; 3]>);
    impl Nodes {
        fn row_of(&self, node: i64) -> Option<usize> {
            self.0.iter().position(|r| r[1] == node)
        }
    }
    impl Source for Nodes {
        fn laid(&self) -> rerail_blocks::order::Laid {
            rerail_blocks::order::Laid::stated(self.0.len() as u32, rerail_blocks::order::Order::every(3), &|r, c| self.0[r as usize][c])
        }
        fn columns(&self) -> Vec<String> {
            vec!["c0".into(), "c1".into(), "c2".into()]
        }
        fn len(&self) -> usize {
            self.0.len()
        }
        fn estimated_matches(&self, _column: usize, _batch: bool) -> usize {
            1
        }
        fn indexed(&self, _column: usize) -> bool {
            true
        }
        fn lookup(&self, column: usize, values: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> {
            Some((0..self.0.len()).filter(|&r| values.contains(&self.0[r][column])).collect())
        }
        fn read_own_batch(&self, column: usize, values: &[i64], reads: &[usize], out: &mut [i64], found: &mut [u8], _cursor: &mut ProbeCursor) -> bool {
            if column != 1 {
                return false;
            }
            if !values.is_empty() {
                BATCHES.fetch_add(1, Relaxed);
            }
            for (j, &node) in values.iter().enumerate() {
                found[j] = 0;
                if let Some(r) = self.row_of(node) {
                    found[j] = 1;
                    for (q, &c) in reads.iter().enumerate() {
                        out[j * reads.len() + q] = self.0[r][c];
                    }
                }
            }
            true
        }
        fn value(&self, row: usize, column: usize) -> i64 {
            VALUES.fetch_add(1, Relaxed);
            self.0[row][column]
        }
    }
    let rows: Vec<[i64; 3]> = (0..60).flat_map(|p| (0..p % 4).map(move |i| [p, 100 * p + i, 7]).chain((50..53).map(move |i| [p, 100 * p + i, 8]))).collect();
    let nodes: Vec<i64> = rows.iter().map(|r| r[1]).collect();
    let source = Arc::new(Nodes(rows));
    let run_as = |m: class_site::Mode| {
        class_site::with_mode(m, || {
            let db = connection();
            let seeds: Vec<String> = nodes.iter().map(|n| format!("(0, {n})")).collect();
            db.execute_batch(&format!("CREATE TABLE seed(c0, c1); INSERT INTO seed VALUES {}; CREATE TABLE out(c0, c1);", seeds.join(", "))).unwrap();
            let modules = crate::code_rule_dsl::facts::vtab::Modules::default();
            modules.bind(&db, "under", Arc::clone(&source) as Arc<dyn Source>).unwrap();
            let view = format!("t:b:{}:{}:ii", hex("main.under WHERE c2 = 7"), hex("c0, c1"));
            let spec = [
                "name nodes".to_owned(),
                format!("rel seed ii from {}", hex("SELECT c0, c1 FROM seed")),
                "rel out ii".to_owned(),
                format!("join 1 0 {}", hex(&format!("pos d0 v9 v1\npos {view} v0 v1\nhead v0 v1"))),
            ]
            .join("\n");
            open(&db, &spec).unwrap();
            VALUES.store(0, Relaxed);
            BATCHES.store(0, Relaxed);
            run(&db, "nodes", 0).unwrap();
            let classes: Vec<u64> = class_runs(&db, "nodes").unwrap().iter().copied().collect();
            let (values, batches) = (VALUES.load(Relaxed), BATCHES.load(Relaxed));
            close(&db, "nodes").unwrap();
            let mut out: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM out").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap();
            out.sort_unstable();
            (out, classes, values, batches)
        })
    };
    let (walked, _, _, _) = run_as(class_site::Mode::Off);
    let (by_class, classes, values, batches) = run_as(class_site::Mode::On);
    let want: usize = (0..60).map(|p| (p % 4) as usize).sum();
    assert_eq!(walked.len(), want, "each field-7 node with its parent");
    assert_eq!(by_class, walked, "the class's rows are the walk's");
    assert_eq!(classes.iter().sum::<u64>(), 0, "a view made on lookup read by no class: {classes:?} ({batches} batches, {values} values)");
}

/// A negated node read of a view chosen by a constant (`!kind(n, "identifier")`), past the tail after a probe that
/// binds its node (rf_expr's `rf_bind(x, n), !kind(n, k)`): a row whose node the view holds is no witness. Its class
/// (a witness of the probe and its negation, `Kind::Witness`) took every row: the class's rows must be the walk's.
/// A view made on lookup whose rows lie in no block is read by no class: a class reading it would call its source
/// (setfix's), which class code never does (`class_code_calls_nothing_of_setfix`). Its rule walks, counted unfit.
#[test]
fn a_negated_node_read_past_the_tail_refuses_the_nodes_it_holds() {
    use crate::code_rule_dsl::facts::vtab::{ProbeCursor, Source};
    // Node n's kind: 7 for n % 3 == 0, else 8.
    struct Kinds(Vec<[i64; 2]>);
    impl Source for Kinds {
        fn laid(&self) -> rerail_blocks::order::Laid {
            rerail_blocks::order::Laid::stated(self.0.len() as u32, rerail_blocks::order::Order::every(2), &|r, c| self.0[r as usize][c])
        }
        fn columns(&self) -> Vec<String> {
            vec!["c0".into(), "c1".into()]
        }
        fn len(&self) -> usize {
            self.0.len()
        }
        fn estimated_matches(&self, _column: usize, _batch: bool) -> usize {
            1
        }
        fn indexed(&self, _column: usize) -> bool {
            true
        }
        fn lookup(&self, column: usize, values: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> {
            Some((0..self.0.len()).filter(|&r| values.contains(&self.0[r][column])).collect())
        }
        fn read_own_batch(&self, column: usize, values: &[i64], reads: &[usize], out: &mut [i64], found: &mut [u8], _cursor: &mut ProbeCursor) -> bool {
            if column != 0 {
                return false;
            }
            for (j, &node) in values.iter().enumerate() {
                found[j] = 0;
                if let Some(r) = self.0.iter().position(|r| r[0] == node) {
                    found[j] = 1;
                    for (q, &c) in reads.iter().enumerate() {
                        out[j * reads.len() + q] = self.0[r][c];
                    }
                }
            }
            true
        }
        fn value(&self, row: usize, column: usize) -> i64 {
            self.0[row][column]
        }
    }
    let source = Arc::new(Kinds((0..900).map(|n| [n, if n % 3 == 0 { 7 } else { 8 }]).collect()));
    let run_as = |m: class_site::Mode| {
        class_site::with_mode(m, || {
            let db = connection();
            let seeds: Vec<String> = (0..300).map(|i| format!("({}, {i})", i % 5)).collect();
            let links: Vec<String> = (0..300).map(|i| format!("({i}, {})", (i * 7) % 900)).collect();
            db.execute_batch(&format!(
                "CREATE TABLE seed(c0, c1); INSERT INTO seed VALUES {}; CREATE TABLE link(c0, c1); INSERT INTO link VALUES {}; CREATE TABLE out(c0, c1);",
                seeds.join(", "),
                links.join(", ")
            ))
            .unwrap();
            let modules = crate::code_rule_dsl::facts::vtab::Modules::default();
            modules.bind(&db, "kinds", Arc::clone(&source) as Arc<dyn Source>).unwrap();
            let view = format!("t:b:{}:{}:ii", hex("main.kinds"), hex("c0, c1"));
            let link = format!("t:b:{}:{}:ii", hex("link"), hex("c0, c1"));
            let spec = [
                "name negs".to_owned(),
                format!("rel seed ii from {}", hex("SELECT c0, c1 FROM seed")),
                "rel out ii".to_owned(),
                format!("join 1 0 {}", hex(&format!("pos d0 v0 v1\npos {link} v1 v2\nneg {view} v2 i:7\nhead v0 v1"))),
            ]
            .join("\n");
            open(&db, &spec).unwrap();
            run(&db, "negs", 0).unwrap();
            let classes: Vec<u64> = class_runs(&db, "negs").unwrap().iter().copied().collect();
            close(&db, "negs").unwrap();
            let mut out: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM out").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap();
            out.sort_unstable();
            (out, classes)
        })
    };
    let (walked, _) = run_as(class_site::Mode::Off);
    let want = (0..300).filter(|i| (i * 7) % 900 % 3 != 0).count();
    assert_eq!(walked.len(), want, "each seed whose link's node is not of kind 7");
    let (by_class, classes) = run_as(class_site::Mode::On);
    assert_eq!(by_class, walked, "the class's rows are the walk's");
    assert_eq!(classes.iter().sum::<u64>(), 0, "a view made on lookup read by no class: {classes:?}");
    run_as(class_site::Mode::Check);
}

/// A lookup past the tail and three negations after it, one a node read by a constant (rf_expr's `rf_bind(d, e, x, n),
/// !kind(n, "identifier"), !defn(d, n, x), !param(d, n, x)`): one witness of the lookup and its negations
/// (`Kind::Witness`), each negation refusing the rows it holds. The class's rows are the walk's.
/// A view made on lookup whose rows lie in no block is read by no class: a class reading it would call its source
/// (setfix's), which class code never does (`class_code_calls_nothing_of_setfix`). Its rule walks, counted unfit.
#[test]
fn a_lookups_witness_with_three_negations_refuses_the_rows_each_holds() {
    use crate::code_rule_dsl::facts::vtab::{ProbeCursor, Source};
    // Node n's kind: 7 for n % 3 == 0, else 8.
    struct Kinds(Vec<[i64; 2]>);
    impl Source for Kinds {
        fn laid(&self) -> rerail_blocks::order::Laid {
            rerail_blocks::order::Laid::stated(self.0.len() as u32, rerail_blocks::order::Order::every(2), &|r, c| self.0[r as usize][c])
        }
        fn columns(&self) -> Vec<String> {
            vec!["c0".into(), "c1".into()]
        }
        fn len(&self) -> usize {
            self.0.len()
        }
        fn estimated_matches(&self, _column: usize, _batch: bool) -> usize {
            1
        }
        fn indexed(&self, _column: usize) -> bool {
            true
        }
        fn lookup(&self, column: usize, values: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> {
            Some((0..self.0.len()).filter(|&r| values.contains(&self.0[r][column])).collect())
        }
        fn read_own_batch(&self, column: usize, values: &[i64], reads: &[usize], out: &mut [i64], found: &mut [u8], _cursor: &mut ProbeCursor) -> bool {
            if column != 0 {
                return false;
            }
            for (j, &node) in values.iter().enumerate() {
                found[j] = 0;
                if let Some(r) = self.0.iter().position(|r| r[0] == node) {
                    found[j] = 1;
                    for (q, &c) in reads.iter().enumerate() {
                        out[j * reads.len() + q] = self.0[r][c];
                    }
                }
            }
            true
        }
        fn value(&self, row: usize, column: usize) -> i64 {
            self.0[row][column]
        }
    }
    let source = Arc::new(Kinds((0..2000).map(|n| [n, if n % 3 == 0 { 7 } else { 8 }]).collect()));
    let run_as = |m: class_site::Mode| {
        class_site::with_mode(m, || {
            let db = connection();
            // seed(d, e, f); bind(d, e, x, n) one row a (d, e); defn(d, n, x) and param(d, n, x) some of them.
            let seeds: Vec<String> = (0..600).map(|i| format!("({}, {i}, {})", i % 4, i % 9)).collect();
            let binds: Vec<String> = (0..600).map(|i| format!("({}, {i}, {}, {})", i % 4, i % 13, (i * 7) % 2000)).collect();
            let defns: Vec<String> = (0..600).filter(|i| i % 5 == 0).map(|i| format!("({}, {}, {})", i % 4, (i * 7) % 2000, i % 13)).collect();
            let params: Vec<String> = (0..600).filter(|i| i % 7 == 1).map(|i| format!("({}, {}, {})", i % 4, (i * 7) % 2000, i % 13)).collect();
            db.execute_batch(&format!(
                "CREATE TABLE seed(c0, c1, c2); INSERT INTO seed VALUES {}; CREATE TABLE bnd(c0, c1, c2, c3); INSERT INTO bnd VALUES {}; CREATE TABLE defn(c0, c1, c2); INSERT INTO defn VALUES {}; CREATE TABLE param(c0, c1, c2); INSERT INTO param VALUES {}; CREATE TABLE out(c0, c1, c2);",
                seeds.join(", "),
                binds.join(", "),
                defns.join(", "),
                params.join(", ")
            ))
            .unwrap();
            let modules = crate::code_rule_dsl::facts::vtab::Modules::default();
            modules.bind(&db, "kinds", Arc::clone(&source) as Arc<dyn Source>).unwrap();
            let view = format!("t:b:{}:{}:ii", hex("main.kinds"), hex("c0, c1"));
            let bnd = format!("t:b:{}:{}:iiii", hex("bnd"), hex("c0, c1, c2, c3"));
            let defn = format!("t:b:{}:{}:iii", hex("defn"), hex("c0, c1, c2"));
            let param = format!("t:b:{}:{}:iii", hex("param"), hex("c0, c1, c2"));
            let spec = [
                "name negs3".to_owned(),
                format!("rel seed iii from {}", hex("SELECT c0, c1, c2 FROM seed")),
                "rel out iii".to_owned(),
                format!("join 1 0 {}", hex(&format!("pos d0 v0 v1 v2\npos {bnd} v0 v1 v3 v4\nneg {view} v4 i:7\nneg {defn} v0 v4 v3\nneg {param} v0 v4 v3\nhead v0 v1 v2"))),
            ]
            .join("\n");
            open(&db, &spec).unwrap();
            run(&db, "negs3", 0).unwrap();
            let classes: Vec<u64> = class_runs(&db, "negs3").unwrap().iter().copied().collect();
            close(&db, "negs3").unwrap();
            let mut out: Vec<(i64, i64, i64)> = db.prepare("SELECT c0, c1, c2 FROM out").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap();
            out.sort_unstable();
            (out, classes)
        })
    };
    let (walked, _) = run_as(class_site::Mode::Off);
    let want = (0..600i64)
        .filter(|&i| {
            let (d, x, n) = (i % 4, i % 13, (i * 7) % 2000);
            let held = |m: i64, r: i64| (0..600i64).any(|k| k % m == r && k % 4 == d && (k * 7) % 2000 == n && k % 13 == x);
            n % 3 != 0 && !held(5, 0) && !held(7, 1)
        })
        .count();
    assert_eq!(walked.len(), want, "each seed whose bound node is of no kind 7, no definition and no parameter");
    let (by_class, classes) = run_as(class_site::Mode::On);
    assert_eq!(by_class, walked, "the class's rows are the walk's");
    assert_eq!(classes.iter().sum::<u64>(), 0, "a view made on lookup read by no class: {classes:?}");
    run_as(class_site::Mode::Check);
}

/// A bounded least or most (decision 0511: `u = max t : { at(s, t), t < r }`) runs by its class (`AggSetup::bound`),
/// folding only its group's values on the bound's side: each of the four forms gives the walk's rows. Refused a part,
/// `rf_fn_seen`'s rule ran walked under classes, 906 k folds of a group each probed alone.
#[test]
fn a_bounded_least_or_most_runs_by_its_class_and_gives_the_walks_rows() {
    // Group g holds values when g % 7 != 0, some twice (ties); probes each side of every group's values.
    let vals: Vec<String> = (0..3_000i64).filter(|i| (i % 100) % 7 != 0).map(|i| format!("({}, {})", i % 100, (i * 7919) % 1000 / (1 + i % 3))).collect();
    let probes: Vec<String> = (0..3_000i64).map(|i| format!("({i}, {}, {})", (i * 31) % 100, (i * 104_729) % 1100 - 50)).collect();
    let run_as = |m: class_site::Mode, step: &str| {
        class_site::with_mode(m, || {
            let db = connection();
            db.execute_batch(&format!("CREATE TABLE vals(c0, c1); INSERT INTO vals VALUES {}; CREATE TABLE probes(c0, c1, c2); INSERT INTO probes VALUES {}; CREATE TABLE out(c0, c1);", vals.join(", "), probes.join(", "))).unwrap();
            let src = format!("t:b:{}:{}:ii", hex("vals"), hex("c0, c1"));
            let spec = [
                "name bnd".to_owned(),
                format!("rel probes iii from {}", hex("SELECT c0, c1, c2 FROM probes")),
                "rel out ii".to_owned(),
                format!("join 1 0 {}", hex(&format!("pos d0 v0 v1 v2\n{step} {src} v1 _ 1 v2 v3\nhead v0 v3"))),
            ]
            .join("\n");
            open(&db, &spec).unwrap();
            run(&db, "bnd", 0).unwrap();
            let classes: u64 = class_runs(&db, "bnd").unwrap().iter().sum();
            close(&db, "bnd").unwrap();
            let mut out: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM out").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap();
            out.sort_unstable();
            (out, classes)
        })
    };
    for step in ["maxlt", "maxle", "mingt", "minge"] {
        let (walked, _) = run_as(class_site::Mode::Off, step);
        let (by_class, classes) = run_as(class_site::Mode::On, step);
        assert!(walked.len() > 1_000 && walked.len() < 3_000, "{step}: probes with and without a value ({})", walked.len());
        assert!(classes > 0, "{step}: the rule ran by its class");
        assert_eq!(by_class, walked, "{step}: the class's rows are the walk's");
    }
}

/// A chain of parts the shipped rules' run asked for (`Scan, Anti, Anti, Anti`, one of the 236 that once walked: "no
/// class of its parts built", 13 s of the run's 40 s of joins) runs by its generated class (`classes::BUILT`, no chain
/// wired as it runs): the walk's rows.
#[test]
fn a_chain_of_three_antis_runs_by_its_generated_class() {
    let pairs: Vec<String> = (0..2_000i64).map(|i| format!("({i}, {})", (i * 37) % 500)).collect();
    let b: Vec<String> = (0..2_000i64).filter(|i| i % 3 == 0).map(|i| format!("({i})")).collect();
    let c: Vec<String> = (0..500i64).filter(|i| i % 5 == 0).map(|i| format!("({i})")).collect();
    let e: Vec<String> = (0..2_000i64).filter(|i| i % 7 == 0).map(|i| format!("({i})")).collect();
    let f: Vec<String> = (0..2_000i64).filter(|i| i % 11 == 0).map(|i| format!("({i})")).collect();
    let run_as = |m: class_site::Mode| {
        class_site::with_mode(m, || {
            let db = connection();
            db.execute_batch(&format!(
                "CREATE TABLE pairs(c0, c1); INSERT INTO pairs VALUES {}; CREATE TABLE b(c0); INSERT INTO b VALUES {}; CREATE TABLE c(c0); INSERT INTO c VALUES {}; CREATE TABLE e(c0); INSERT INTO e VALUES {}; CREATE TABLE f(c0); INSERT INTO f VALUES {}; CREATE TABLE out(c0, c1);",
                pairs.join(", "),
                b.join(", "),
                c.join(", "),
                e.join(", "),
                f.join(", ")
            ))
            .unwrap();
            let t = |n: &str| format!("t:b:{}:{}:i", hex(n), hex("c0"));
            let spec = [
                "name anti3".to_owned(),
                format!("rel pairs ii from {}", hex("SELECT c0, c1 FROM pairs")),
                "rel out ii".to_owned(),
                format!("join 1 0 {}", hex(&format!("pos d0 v0 v1\nneg {} v0\nneg {} v1\nneg {} v0\nneg {} v0\nhead v0 v1", t("b"), t("c"), t("e"), t("f")))),
            ]
            .join("\n");
            open(&db, &spec).unwrap();
            run(&db, "anti3", 0).unwrap();
            let classes: u64 = class_runs(&db, "anti3").unwrap().iter().sum();
            close(&db, "anti3").unwrap();
            let mut out: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM out").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap();
            out.sort_unstable();
            (out, classes)
        })
    };
    let (walked, _) = run_as(class_site::Mode::Off);
    let (by_class, classes) = run_as(class_site::Mode::On);
    let want = (0..2_000i64).filter(|i| i % 3 != 0 && i % 7 != 0 && i % 11 != 0 && ((i * 37) % 500) % 5 != 0).count();
    assert_eq!(walked.len(), want, "each pair none of b, c, e, f holds");
    assert_eq!(by_class, walked, "the class's rows are the walk's");
    assert!(classes > 0, "the rule ran by its class");
    assert!(rerail_join_classes::class::built_kinds(&["Scan", "Anti", "Anti", "Anti"]), "a chain the generator built a class of");
}

/// `RERAIL_CLASS_DUMP` (`walked`): a join that walks with classes on is written at its component's close, with what
/// the join lab needs to give it a class (`join-lab walked`): the rule as the step profile names it, why it walked
/// and how often, the step its chain refused at, and per step the planner's estimate, the rows in and out, the CPU
/// and lookups. `r(y) :- 3 = x, edge(x, y)`: its first step is not an atom.
#[test]
fn a_join_that_walks_with_classes_on_is_dumped_with_its_reason_and_feedback() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("dump");
    let _ = std::fs::remove_dir_all(&dir);
    class_site::with_mode(class_site::Mode::On, || {
        super::walked::with_dump(&dir, || {
            let db = connection();
            let edges: Vec<String> = (0..300).map(|i| format!("({}, {i})", i % 10)).collect();
            db.execute_batch(&format!("CREATE TABLE edge(c0, c1); INSERT INTO edge VALUES {}; CREATE TABLE r(c0);", edges.join(", "))).unwrap();
            let edge = format!("t:b:{}:{}:ii", hex("edge"), hex("c0, c1"));
            let join = format!("eq v0 i:3\npos {edge} v0 v1\nhead v1");
            open(&db, &format!("name dumped\nrel r i empty\nseed 0 {}", hex(&join))).unwrap();
            run(&db, "dumped", 0).unwrap();
            close(&db, "dumped").unwrap();
            let n: i64 = db.query_row("SELECT COUNT(*) FROM r", [], |r| r.get(0)).unwrap();
            assert_eq!(n, 30, "each edge from 3");
        })
    });
    let lines: Vec<serde_json::Value> = std::fs::read_dir(&dir)
        .unwrap()
        .flat_map(|e| std::fs::read_to_string(e.unwrap().path()).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect::<Vec<_>>())
        .collect();
    let rec = lines.iter().find(|r| r["component"] == "dumped").unwrap_or_else(|| panic!("the walked join's record: {lines:?}"));
    assert_eq!(rec["head"], "r");
    assert_eq!(rec["why"][0]["reason"], "a first step not an atom", "{rec}");
    assert!(rec["why"][0]["runs"].as_u64().unwrap() >= 1 && rec["runs"].as_u64().unwrap() >= 1, "{rec}");
    assert_eq!(rec["refused_step"], 0, "its chain refused at its first step: {rec}");
    assert_eq!(rec["rule"].as_str().unwrap().split(" , ").count(), 2, "the rule as the step profile names it, a step each: {rec}");
    assert_eq!(rec["probe"], "seed", "{rec}");
    let steps = rec["steps"].as_array().unwrap();
    assert_eq!(steps.len(), 2, "{rec}");
    assert_eq!(steps[1]["rows_out"], 30, "the atom's rows out: {rec}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A keyed closure's rests leading with a filter of the row's slots (as hiding's `@doc(x) < key` leads `look_rr_dk`'s)
/// run by their class over the batch of rows (`run_join_batch`): a scan of the bindings whose program is the filters
/// (`Kind::Bindings`), then the first atom's probe by the slots it bound. Its rows and its steps' counts are the
/// walk's.
#[test]
fn a_rest_leading_with_filters_of_its_rows_runs_by_its_class_over_the_batch() {
    let run_as = |mode: class_site::Mode| {
        class_site::with_mode(mode, || {
            let db = connection();
            let seeds: Vec<String> = (0..400).map(|i| format!("({}, {})", (i * 7919) % 97, i % 40)).collect();
            let edges = |f: &dyn Fn(i64) -> i64| (0..60i64).map(|i| format!("({i}, {})", f(i))).collect::<Vec<_>>().join(", ");
            db.execute_batch(&format!(
                "CREATE TABLE s(c0, c1); INSERT INTO s VALUES {};\nCREATE TABLE e(c0, c1); INSERT INTO e VALUES {};\nCREATE TABLE f(c0, c1); INSERT INTO f VALUES {};\nCREATE TABLE lead(c0, c1);",
                seeds.join(", "),
                edges(&|i| (i * 13 + 1) % 60),
                edges(&|i| (i * 7 + 3) % 60)
            ))
            .unwrap();
            let src = |t: &str| format!("t:b:{}:{}:ii", hex(t), hex("c0, c1"));
            let seed = format!("pos {} v0 v1\nhead v0 v1", src("s"));
            let walk_e = format!("pos d0 v0 v1\nlt v1 i:30\npos {} v1 v2\nhead v0 v2", src("e"));
            let walk_f = format!("pos d0 v0 v1\nne v1 i:7\nlt v1 i:50\npos {} v1 v2\nhead v0 v2", src("f"));
            open(&db, &format!("name lead\nrel lead ii empty\nseed 0 {}\njoin 0 0 {}\njoin 0 0 {}", hex(&seed), hex(&walk_e), hex(&walk_f))).unwrap();
            let form = component(&db, "lead").unwrap().lock().unwrap().form.as_ref().map(|f| f.name().to_string());
            assert_eq!(form.as_deref(), Some("keyed walk"), "the component runs as its keyed closure");
            run(&db, "lead", 0).unwrap();
            // Each keyed rest's counts by step, and whether its class ran.
            let rests: Vec<(Vec<[u64; 2]>, u64)> = {
                let comp = component(&db, "lead").unwrap();
                let comp = comp.lock().unwrap();
                let form = comp.form.as_ref().expect("the closure's form");
                form.joins().into_iter().filter(|&(_, _, what)| what == "keyed probe").map(|(j, _, _)| (j.counts.iter().map(|c| [c[0].get(), c[1].get()]).collect(), j.class_runs.get())).collect()
            };
            close(&db, "lead").unwrap();
            let mut rows: Vec<(i64, i64)> = db.prepare("SELECT * FROM lead").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
            rows.sort_unstable();
            (rows, rests)
        })
    };
    let (walked, walks) = run_as(class_site::Mode::Off);
    let (classed, classes) = run_as(class_site::Mode::On);
    assert!(walked.len() > 400, "the walks made rows past their seeds: {}", walked.len());
    assert_eq!(classed, walked, "the class's rows are the walk's");
    assert_eq!(walks.len(), 2, "two keyed rests");
    for ((wc, wruns), (cc, cruns)) in walks.iter().zip(&classes) {
        assert_eq!(*wruns, 0, "walked with classes off");
        assert!(*cruns > 0, "each rest ran by its class: {classes:?}");
        assert_eq!(cc, wc, "its steps' counts are the walk's, the leading filters' too");
        assert!(wc[0][1] < wc[0][0], "a leading filter dropped bindings: {wc:?}");
    }
}

/// A keyed closure's rests leading with negations keyed by the row's slots (rf_head_open's `!kind(h, …)` twice)
/// run by their class over the batch of rows: a scan of the bindings with no filter (`Kind::Bindings`), each binding
/// tested by the negations' anti-joins, then the probe by the slots they kept. Its rows and its steps' counts are the
/// walk's.
#[test]
fn a_rest_leading_with_negations_of_its_rows_runs_by_its_class_over_the_batch() {
    let run_as = |mode: class_site::Mode| {
        class_site::with_mode(mode, || {
            let db = connection();
            let seeds: Vec<String> = (0..400).map(|i| format!("({}, {})", (i * 7919) % 97, i % 40)).collect();
            let edges = (0..60i64).map(|i| format!("({i}, {})", (i * 13 + 1) % 60)).collect::<Vec<_>>().join(", ");
            let ones = |m: i64| (0..100i64).filter(|i| i % m == 0).map(|i| format!("({i})")).collect::<Vec<_>>().join(", ");
            db.execute_batch(&format!(
                "CREATE TABLE s(c0, c1); INSERT INTO s VALUES {};\nCREATE TABLE e(c0, c1); INSERT INTO e VALUES {edges};\nCREATE TABLE b(c0); INSERT INTO b VALUES {};\nCREATE TABLE c(c0); INSERT INTO c VALUES {};\nCREATE TABLE lead(c0, c1);",
                seeds.join(", "),
                ones(3),
                ones(7)
            ))
            .unwrap();
            let src = |t: &str| format!("t:b:{}:{}:ii", hex(t), hex("c0, c1"));
            let one = |t: &str| format!("t:b:{}:{}:i", hex(t), hex("c0"));
            let seed = format!("pos {} v0 v1\nhead v0 v1", src("s"));
            let walk = format!("pos d0 v0 v1\nneg {} v1\nneg {} v0\npos {} v1 v2\nhead v0 v2", one("b"), one("c"), src("e"));
            open(&db, &format!("name lead\nrel lead ii empty\nseed 0 {}\njoin 0 0 {}", hex(&seed), hex(&walk))).unwrap();
            run(&db, "lead", 0).unwrap();
            let rests: Vec<(Vec<[u64; 2]>, u64)> = {
                let comp = component(&db, "lead").unwrap();
                let comp = comp.lock().unwrap();
                let form = comp.form.as_ref().expect("the closure's form");
                form.joins().into_iter().filter(|&(_, _, what)| what == "keyed probe").map(|(j, _, _)| (j.counts.iter().map(|c| [c[0].get(), c[1].get()]).collect(), j.class_runs.get())).collect()
            };
            close(&db, "lead").unwrap();
            let mut rows: Vec<(i64, i64)> = db.prepare("SELECT * FROM lead").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
            rows.sort_unstable();
            (rows, rests)
        })
    };
    let (walked, walks) = run_as(class_site::Mode::Off);
    let (classed, classes) = run_as(class_site::Mode::On);
    assert!(walked.len() > 400, "the walk made rows past its seeds: {}", walked.len());
    assert_eq!(classed, walked, "the class's rows are the walk's");
    assert_eq!(walks.len(), 1, "one keyed rest");
    let ((wc, wruns), (cc, cruns)) = (&walks[0], &classes[0]);
    assert_eq!(*wruns, 0, "walked with classes off");
    assert!(*cruns > 0, "the rest ran by its class: {classes:?}");
    assert_eq!(cc, wc, "its steps' counts are the walk's, the negations' too");
    assert!(wc[0][1] < wc[0][0] && wc[1][1] < wc[1][0], "each negation dropped bindings: {wc:?}");
}

/// A first scan a later comparison ranges, of an input laid in the ranged column's order, reads only the range's
/// rows (its ids narrowed by two searches, as the walk's `cands::scan_within`): its rows and its steps' counts are the
/// walk's, the check holding each call to the walk.
#[test]
fn a_first_scan_ranged_over_rows_laid_in_its_columns_order_reads_only_the_range() {
    let run_as = |m: class_site::Mode| {
        class_site::with_mode(m, || {
            let db = connection();
            let mut pts: Vec<(i64, i64)> = (0..2_000i64).map(|i| (i, (i * 7919) % 1000)).collect();
            pts.sort_by_key(|&(a, b)| (b, a));
            let rows: Vec<String> = pts.iter().map(|(a, b)| format!("({a}, {b})")).collect();
            db.execute_batch(&format!("CREATE TABLE pts(c0, c1); INSERT INTO pts VALUES {}; CREATE TABLE src(c0); INSERT INTO src VALUES (1); CREATE TABLE out(c0, c1);", rows.join(", "))).unwrap();
            let pts = format!("t:b:{}:{}:ii", hex("pts"), hex("c1, c0"));
            let spec = [
                "name rng".to_owned(),
                "rel out ii empty".to_owned(),
                format!("seed 0 {}", hex(&format!("pos {pts} v1 v0\nlt i:500 v1\nlt v1 i:620\nhead v0 v1"))),
            ]
            .join("\n");
            open(&db, &spec).unwrap();
            run(&db, "rng", 0).unwrap();
            let chains = class_chains(&db, "rng").unwrap();
            let counts = step_counts(&db, "rng").unwrap();
            close(&db, "rng").unwrap();
            let mut out: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM out").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap();
            out.sort_unstable();
            (out, chains, counts)
        })
    };
    let (walked, _, walk_counts) = run_as(class_site::Mode::Off);
    let (by_class, chains, counts) = run_as(class_site::Mode::On);
    run_as(class_site::Mode::Check);
    println!("{chains:?} {counts:?}");
    assert_eq!(walked.len(), (0..2_000i64).filter(|i| (501..620).contains(&((i * 7919) % 1000))).count(), "the range's rows");
    assert_eq!(by_class, walked, "the class's rows are the walk's");
    assert_eq!(counts, walk_counts, "the class's counts are the walk's");
    assert!(chains[0].is_some(), "the ranged rule run by its class");
    assert_eq!(counts[0][0].1 as usize, walked.len(), "the first scan read only the range's rows: {counts:?}");
}

/// A closure whose probe of an input finds many rows a key (47 a node, as a tree's reach over its edges finds a
/// parent's children): its class's rows and counts are the walk's, the check holding each call to the walk.
#[test]
fn a_closures_probe_of_many_rows_a_key_makes_the_walks_rows() {
    let run_as = |m: class_site::Mode| {
        class_site::with_mode(m, || {
            let db = connection();
            let edges: Vec<String> = (0..3_000i64).flat_map(|i| (0..47i64).map(move |d| format!("({i}, {})", (i * 13 + d * 61 + d * d) % 3_000))).collect();
            db.execute_batch(&format!("CREATE TABLE wide(c0, c1); INSERT INTO wide VALUES {}; CREATE TABLE reach(c0); CREATE TABLE seen(c0);", edges.join(", "))).unwrap();
            let wide = format!("t:b:{}:{}:ii", hex("wide"), hex("c0, c1"));
            let spec = [
                "name many".to_owned(),
                format!("rel reach i from {}", hex("SELECT 7 AS c0 UNION SELECT 9 UNION SELECT 2000")),
                "rel seen i empty".to_owned(),
                // Not a closure (decision 0098: a component of one relation): `seen` beside it.
                format!("join 0 0 {}", hex(&format!("pos d0 v0\npos {wide} v0 v1\nhead v1"))),
                format!("join 1 0 {}", hex(&format!("pos d0 v0\npos {wide} v0 v1\nlt v1 i:100\nhead v1"))),
            ]
            .join("\n");
            open(&db, &spec).unwrap();
            run(&db, "many", 0).unwrap();
            let chains = class_chains(&db, "many").unwrap();
            let counts = step_counts(&db, "many").unwrap();
            close(&db, "many").unwrap();
            let mut out: Vec<i64> = db.prepare("SELECT c0 FROM reach").unwrap().query_map([], |r| r.get(0)).unwrap().collect::<rusqlite::Result<_>>().unwrap();
            out.sort_unstable();
            (out, chains, counts)
        })
    };
    let (walked, _, walk_counts) = run_as(class_site::Mode::Off);
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("dump");
    let _ = std::fs::remove_dir_all(&dir);
    let (by_class, chains, counts) = super::walked::with_dump(&dir, || run_as(class_site::Mode::On));
    let dumped: Vec<String> = std::fs::read_dir(&dir).map(|d| d.flat_map(|e| std::fs::read_to_string(e.unwrap().path()).unwrap().lines().map(|l| l.chars().take(600).collect()).collect::<Vec<_>>()).collect()).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    println!("{chains:?} {counts:?} {walk_counts:?} {} rows", walked.len());
    assert!(chains[0].is_some(), "the closure run by its class: {dumped:?}");
    assert_eq!(by_class, walked, "the class's rows are the walk's");
    assert_eq!(counts, walk_counts, "the class's counts are the walk's");
    run_as(class_site::Mode::Check);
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
        modules.bind(&db, "lab", crate::code_rule_dsl::logic::native::component::columns_source(vec!["c0".into(), "c1".into(), "c2".into()], vec![col(c0), col(c1), col(c2)], rerail_blocks::order::Order::on(0, &[1, 2]))).unwrap();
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
    /// One run in order on its columns in turn: its rows are made so (column 0 rising, each value once).
    fn laid(&self) -> rerail_blocks::order::Laid {
        let mut laid = rerail_blocks::order::Laid::no_rows();
        laid.push(self.len() as u32, rerail_blocks::order::Order::on(0, &(1..self.cols.len()).collect::<Vec<_>>()));
        laid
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
                crate::code_rule_dsl::logic::native::component::columns_source(names, vec![col(c0), col(c1), col(c2)], rerail_blocks::order::Order::on(0, &[1, 2]))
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
/// against the walk's 844, the class's witness cut placed past the probe. Its chain is uncut: by class it runs whole,
/// the head's dedup dropping the rows made again. Its rows are the walk's, by class and checked.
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
