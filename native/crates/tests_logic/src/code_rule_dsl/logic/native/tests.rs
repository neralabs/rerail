use rerail_blocks::vector::Vector;
use super::{TOP, register};
use rusqlite::Connection;

/// A connection to a new content store, whose `atoms` table holds the symbols.
fn connection() -> Connection {
    let path = crate::code_rule_dsl::fixtures::temp();
    drop(crate::content_store::ContentStore::open(&path).unwrap());
    let db = Connection::open(path).unwrap();
    register(&db).unwrap();
    db
}

/// SQL views may decode or intern symbols while a component loads its input batch.
#[test]
fn computed_sql_inputs_do_not_reenter_a_held_symbol_lock() {
    let (send, receive) = std::sync::mpsc::channel();
    let caller = crate::code_rule_dsl::logic::profile::caller();
    std::thread::spawn(move || {
        let _caller = caller.enter();
        let db = connection();
        super::register_symbols(&db).unwrap();
        let atom: i64 = db.query_row("SELECT sym_atom('kept')", [], |r| r.get(0)).unwrap();
        db.execute_batch(&format!("CREATE TEMP VIEW computed AS SELECT sym_atom(sym_text({atom})) AS c0;
            CREATE TEMP VIEW recomputed AS SELECT sym_atom(sym_text({atom})) AS c0;
            CREATE TEMP TABLE result(c0 INTEGER PRIMARY KEY);")).unwrap();
        let hex = |s: &str| s.bytes().map(|b| format!("{b:02x}")).collect::<String>();
        let join = |name: &str| format!("pos t:b:{}:{}:i v0\nhead v0", hex(name), hex("c0"));
        super::setfix::open(&db, &format!("name reentrant\nrel result i empty\nseed 0 {}", hex(&join("computed")))).unwrap();
        super::setfix::reprobe(&db, "reentrant", 0, "join", &hex(&join("recomputed"))).unwrap();
        super::setfix::run(&db, "reentrant", 0).unwrap();
        let actual: i64 = db.query_row("SELECT c0 FROM result", [], |r| r.get(0)).unwrap();
        assert_eq!(actual, atom);
        super::setfix::close(&db, "reentrant").unwrap();
        send.send(()).unwrap();
    });
    receive.recv_timeout(std::time::Duration::from_secs(5)).expect("computed SQL input did not finish; see the worker panic or timeout");
}

/// A run's symbols are its store's atoms. A run, then the store deleted and created again at its path with other
/// atoms (by another process: a copy of a store made elsewhere), then a run again: the second run reads the new
/// store's symbols, not those this process held for the old one.
#[test]
fn a_store_created_again_at_its_path_gives_a_run_its_symbols() {
    use crate::content_store::ContentStore;
    let (path, elsewhere) = (crate::code_rule_dsl::fixtures::temp(), crate::code_rule_dsl::fixtures::temp());
    // A run interns its symbols (catching up with the store's atoms), then reads them.
    let run = |sql: &[&str]| -> Vec<String> {
        let store = ContentStore::open(&path).unwrap();
        let db = Connection::open(&path).unwrap();
        super::register_symbols(&db).unwrap();
        let out = sql.iter().map(|sql| db.query_row(sql, [], |r| r.get(0)).unwrap()).collect();
        drop(db);
        store.flush_atoms().unwrap();
        out
    };
    assert_eq!(run(&["SELECT CAST(sym_atom('first') AS TEXT)"]), ["1"]);
    {
        let other = ContentStore::open(&elsewhere).unwrap();
        assert_eq!(other.intern_atoms(&["second", "first"]).unwrap(), [1, 2]);
    }
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
    }
    Connection::open(&elsewhere).unwrap().execute("VACUUM INTO ?1", [path.to_str().unwrap()]).unwrap();
    crate::content_store::atoms::copy_blocks(&elsewhere, &path).unwrap();
    assert_eq!(run(&["SELECT CAST(sym_atom('first') AS TEXT)", "SELECT sym_text(1)"]), ["2", "second"]);
}

/// A run in a process that never held a store's atoms reads them: `sym_text` and `sym_cat` of atoms the store holds,
/// before the run interns anything.
#[test]
fn a_fresh_arena_reads_the_stores_atoms() {
    use crate::content_store::ContentStore;
    let (path, elsewhere) = (crate::code_rule_dsl::fixtures::temp(), crate::code_rule_dsl::fixtures::temp());
    {
        let other = ContentStore::open(&elsewhere).unwrap();
        assert_eq!(other.intern_atoms(&["a", "b"]).unwrap(), [1, 2]);
    }
    // A copy at a path this process never opened: its arena starts empty.
    Connection::open(&elsewhere).unwrap().execute("VACUUM INTO ?1", [path.to_str().unwrap()]).unwrap();
    crate::content_store::atoms::copy_blocks(&elsewhere, &path).unwrap();
    let db = Connection::open(&path).unwrap();
    super::register_symbols(&db).unwrap();
    let text: String = db.query_row("SELECT sym_text(2) || ',' || sym_text(sym_cat(1, 2))", [], |r| r.get(0)).unwrap();
    assert_eq!(text, "b,a.b");
}

fn pairs(db: &Connection, sql: &str) -> Vec<(i64, i64)> {
    let mut statement = db.prepare(sql).unwrap();
    statement.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap()
}

/// Copies carry a value along their edges, a binary transfer combines two, and two different values meet at TOP.
#[test]
fn flat_lattice_fixpoint_joins_copies_and_transfers() {
    let db = connection();
    db.execute_batch(
        "CREATE TEMP TABLE p_seed(c0, c1); INSERT INTO p_seed VALUES (0, 2), (1, 3), (5, 7);
         CREATE TEMP TABLE p_copy(c0, c1); INSERT INTO p_copy VALUES (2, 0), (3, 2), (4, 0), (4, 1), (6, 6);
         CREATE TEMP TABLE p_bin(c0, c1, c2, c3); INSERT INTO p_bin VALUES (5, '+', 0, 1), (7, '*', 3, 1);",
    )
    .unwrap();
    let report: String = db.query_row("SELECT lattice_fixpoint('p')", [], |r| r.get(0)).unwrap();
    assert_eq!(report.split(' ').next(), Some("7"), "{report}");
    // 5 is seeded 7 and gets 2 + 3: TOP. 6 copies only itself and stays bottom (no row).
    assert_eq!(pairs(&db, "SELECT c0, c1 FROM p_out ORDER BY c0"), [(0, 2), (1, 3), (2, 2), (3, 2), (4, TOP), (5, TOP), (7, 6)]);
    assert_eq!(db.query_row("SELECT flat_join(v) FROM (SELECT 4 v UNION ALL SELECT 4)", [], |r| r.get::<_, i64>(0)).unwrap(), 4);
}

/// An in-memory result answers point lookups through `lattice_result`.
#[test]
fn a_named_lattice_result_is_a_virtual_table() {
    let db = connection();
    db.execute_batch(
        "CREATE TEMP TABLE q_seed(c0, c1); INSERT INTO q_seed VALUES (1, 10);
         CREATE TEMP TABLE q_copy(c0, c1); INSERT INTO q_copy VALUES (3, 1);
         CREATE TEMP TABLE q_bin(c0, c1, c2, c3);",
    )
    .unwrap();
    db.query_row("SELECT lattice_fixpoint('q', '@q')", [], |r| r.get::<_, String>(0)).unwrap();
    db.execute_batch("CREATE VIRTUAL TABLE temp.qv USING lattice_result(q)").unwrap();
    assert_eq!(pairs(&db, "SELECT c0, c1 FROM qv WHERE c0 = 3"), [(3, 10)]);
    assert_eq!(pairs(&db, "SELECT c0, c1 FROM qv ORDER BY c0"), [(1, 10), (3, 10)]);
}

/// A linear rule (one recursive atom joined with an edge table) runs natively to the transitive closure, and the
/// new tuples are written to the relation's table at the fixpoint.
#[test]
fn set_fixpoint_closes_a_linear_rule_over_its_edges() {
    let db = connection();
    db.execute_batch(
        "CREATE TEMP TABLE edge(c0, c1); INSERT INTO edge VALUES (1, 2), (2, 3), (3, 4), (4, 2);
         CREATE TEMP TABLE path(c0, c1); INSERT INTO path SELECT c0, c1 FROM edge;",
    )
    .unwrap();
    let spec = "name tc\nrel path ii\nrule 0 0 edge ii key v1 ; ecols v2 ; pat v0 v1 ; head v0 v2";
    db.query_row("SELECT set_fixpoint_open(?1)", [spec], |r| r.get::<_, String>(0)).unwrap();
    let report: String = db.query_row("SELECT set_fixpoint_run('tc')", [], |r| r.get(0)).unwrap();
    let fields: Vec<&str> = report.split(' ').collect();
    assert_eq!(fields.last(), Some(&"1"), "at the fixpoint: {report}");
    db.query_row("SELECT set_fixpoint_close('tc')", [], |r| r.get::<_, i64>(0)).unwrap();
    let closure = pairs(&db, "SELECT c0, c1 FROM path ORDER BY c0, c1");
    let mut expected = vec![(1, 2), (1, 3), (1, 4)];
    expected.extend([2, 3, 4].iter().flat_map(|&a| [(a, 2), (a, 3), (a, 4)]));
    assert_eq!(closure, expected);
}

/// A later wave can make the first substantial delta after the seed-statistics checkpoint. A bounded run
/// must return those statistics before its multi-relation consumer runs with an empty-input estimate.
#[test]
fn set_fixpoint_yields_before_late_join_demands_outgrow_the_planning_statistics() {
    let hex = |s: &str| s.bytes().map(|b| format!("{b:02x}")).collect::<String>();
    for bounded in [true, false] {
        let db = connection();
        db.execute_batch("CREATE TABLE initial(c0); INSERT INTO initial VALUES (1),(2),(3);\n\
            CREATE TABLE later(c0); CREATE TABLE result(c0);\n\
            CREATE TABLE allowed(c0); INSERT INTO allowed VALUES (1),(3);").unwrap();
        let join = format!("pos d1 v0\npos t:b:{}:{}:i v0\nhead v0",hex("allowed"),hex("c0"));
        let spec = format!("name late\nrel initial i\nrel later i empty\nrel result i empty\n\
            rule 1 0 - - key ; ecols ; pat v0 ; head v0\njoin 2 1 {}",hex(&join));
        super::setfix::open(&db,&spec).unwrap();
        let report = super::setfix::run(&db,"late",if bounded {8} else {0}).unwrap();
        if bounded {
            assert_eq!(report.split_whitespace().last(),Some("0"),"return for planning, not the fixpoint: {report}");
            let stats=super::setfix::stats(&db,"late").unwrap();
            assert_eq!(stats.lines().nth(1).unwrap().split_whitespace().next(),Some("3"));
            assert_eq!(stats.lines().nth(2).unwrap().split_whitespace().next(),Some("0"),"the consumer must not run before its demand's statistics are available");
            let report=super::setfix::run(&db,"late",0).unwrap();
            assert_eq!(report.split_whitespace().last(),Some("1"));
        } else {
            assert_eq!(report.split_whitespace().last(),Some("1"),"unbounded callers need no planning checkpoints");
        }
        super::setfix::close(&db,"late").unwrap();
        let got:Vec<i64>=db.prepare("SELECT c0 FROM result ORDER BY c0").unwrap().query_map([],|r|r.get(0)).unwrap().collect::<rusqlite::Result<_>>().unwrap();
        assert_eq!(got,[1,3],"pausing must preserve the delta and final rows");
    }
}

/// A chain that keeps rising (a counter around a cycle) needs `widen`; with it, the cycle's nodes widen to the
/// lattice's top after k changes. Min is the same with the order reversed.
#[test]
fn unbounded_lattices_run_only_with_widen() {
    let db = connection();
    db.execute_batch(
        "CREATE TEMP TABLE c_seed(c0, c1); INSERT INTO c_seed VALUES (0, 1), (2, 1);
         CREATE TEMP TABLE c_copy(c0, c1); INSERT INTO c_copy VALUES (1, 0);
         CREATE TEMP TABLE c_bin(c0, c1, c2, c3); INSERT INTO c_bin VALUES (0, '+', 1, 2), (3, '-', 2, 1);",
    )
    .unwrap();
    let unbounded = db.query_row("SELECT lattice_fixpoint('c', NULL, 'max')", [], |r| r.get::<_, String>(0));
    assert!(unbounded.unwrap_err().to_string().contains("unbounded lattice"));
    db.query_row("SELECT lattice_fixpoint('c', NULL, 'max', 3)", [], |r| r.get::<_, String>(0)).unwrap();
    // 0 = max(1, 1 + 2's 1) rises with 1 around the cycle until it widens; 3 = 2 - 1 then absorbs TOP.
    assert_eq!(pairs(&db, "SELECT c0, c1 FROM c_out ORDER BY c0"), [(0, TOP), (1, TOP), (2, 1), (3, TOP)]);
    db.execute_batch("UPDATE c_bin SET c1 = '-' WHERE c0 = 0").unwrap();
    db.query_row("SELECT lattice_fixpoint('c', NULL, 'min', 3)", [], |r| r.get::<_, String>(0)).unwrap();
    assert_eq!(pairs(&db, "SELECT c0, c1 FROM c_out ORDER BY c0"), [(0, -TOP), (1, -TOP), (2, 1), (3, -TOP)]);
}

/// A finite lattice declared by the logic runs without `widen`.
#[test]
fn a_declared_lattice_replaces_the_join() {
    struct Or;
    impl super::Lattice for Or {
        fn lub(&self, a: i64, b: i64) -> i64 { a | b }
        fn top(&self) -> i64 { 0b111 }
        fn finite(&self) -> bool { true }
    }
    // The test's run holds the lattice it declares (decision 0442).
    let _run = crate::code_rule_dsl::logic::run::scope(crate::code_rule_dsl::logic::native::width::Settings::from_env);
    super::declare("bits", std::sync::Arc::new(Or));
    let db = connection();
    db.execute_batch(
        "CREATE TEMP TABLE b_seed(c0, c1); INSERT INTO b_seed VALUES (0, 1), (1, 2);
         CREATE TEMP TABLE b_copy(c0, c1); INSERT INTO b_copy VALUES (2, 0), (2, 1), (0, 2);
         CREATE TEMP TABLE b_bin(c0, c1, c2, c3);",
    )
    .unwrap();
    db.query_row("SELECT lattice_fixpoint('b', NULL, 'bits')", [], |r| r.get::<_, String>(0)).unwrap();
    assert_eq!(pairs(&db, "SELECT c0, c1 FROM b_out ORDER BY c0"), [(0, 3), (1, 2), (2, 3)]);
}

/// Symbol columns hold the store's atoms: text read from a table is interned, a rule's `cat` creates new atoms,
/// and the rows written back are atom ids that join with the `atoms` table.
#[test]
fn symbols_are_the_stores_atoms() {
    let db = connection();
    db.execute_batch(
        "CREATE TEMP TABLE member(c0, c1); INSERT INTO member VALUES ('pkg', 'mod'), ('mod', 'f');
         CREATE TEMP TABLE qual(c0, c1); INSERT INTO qual VALUES ('pkg', 'pkg');",
    )
    .unwrap();
    // qual(child, parent_qual "." child) :- qual(parent, parent_qual), member(parent, child)
    let spec = "name q\nrel qual ss\nrule 0 0 member ss key v0 ; ecols v2 ; pat v0 v1 ; head v2 cat:v1:v2";
    db.query_row("SELECT set_fixpoint_open(?1)", [spec], |r| r.get::<_, String>(0)).unwrap();
    db.query_row("SELECT set_fixpoint_run('q')", [], |r| r.get::<_, String>(0)).unwrap();
    db.query_row("SELECT set_fixpoint_close('q')", [], |r| r.get::<_, i64>(0)).unwrap();
    let names: Vec<(String, String)> = db
        .prepare("SELECT a.value, b.value FROM qual JOIN atoms a ON a.atom = qual.c0 JOIN atoms b ON b.atom = qual.c1 WHERE typeof(qual.c1) = 'integer' ORDER BY 2")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(names, [("mod".to_owned(), "pkg.mod".to_owned()), ("f".to_owned(), "pkg.mod.f".to_owned())]);
    let atoms: i64 = db.query_row("SELECT count(*) FROM atoms WHERE value IN ('pkg', 'mod', 'f', 'pkg.mod', 'pkg.mod.f')", [], |r| r.get(0)).unwrap();
    assert_eq!(atoms, 5);
}

/// The device work queue's file-local FIX (list step 17) solves the CPU's system: many components (as
/// files), with chains, cycles, transfers and conflicting seeds, and one long counting chain,
/// give the same values on both.
#[cfg(all(any(target_os = "macos", target_os = "linux", windows), feature = "metal-tests"))]
#[test]
fn the_device_fix_waves_reach_the_cpus_fixpoint() {
    let db = connection();
    let (mut seeds, mut copies, mut bins) = (Vec::new(), Vec::new(), Vec::new());
    // 300 components of 40 cells: a chain with a back edge (a cycle), a fork, and transfers.
    let mut state = 7_u64;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        state >> 33
    };
    for component in 0..300_i64 {
        let base = component * 40;
        seeds.push(format!("({base}, {})", next() % 5));
        if component % 3 == 0 {
            seeds.push(format!("({}, {})", base + 20, next() % 5));
        }
        for at in 1..40 {
            copies.push(format!("({}, {})", base + at, base + at - 1));
        }
        copies.push(format!("({base}, {})", base + 39));
        for _ in 0..5 {
            let (cell, left, right) = (base + (next() % 40) as i64, base + (next() % 40) as i64, base + (next() % 40) as i64);
            let op = ["+", "-", "*", "/"][(next() % 4) as usize];
            bins.push(format!("({cell}, '{op}', {left}, {right})"));
        }
    }
    // One long component, the queue's case: a 20,000-cell chain counting up from 0
    // (`cell = previous + one`), each value distinct, so a stale read shows.
    let (chain, one) = (12_000_i64, 32_000_i64);
    seeds.push(format!("({chain}, 0)"));
    seeds.push(format!("({one}, 1)"));
    for at in 1..20_000 {
        bins.push(format!("({}, '+', {}, {one})", chain + at, chain + at - 1));
    }
    db.execute_batch(&format!(
        "CREATE TEMP TABLE d_seed(c0, c1); INSERT INTO d_seed VALUES {};
         CREATE TEMP TABLE d_copy(c0, c1); INSERT INTO d_copy VALUES {};
         CREATE TEMP TABLE d_bin(c0, c1, c2, c3); INSERT INTO d_bin VALUES {};
         CREATE TEMP TABLE cpu_out(c0 INTEGER PRIMARY KEY, c1); CREATE TEMP TABLE metal_out(c0 INTEGER PRIMARY KEY, c1);
         CREATE TEMP TABLE metal_warm(c0 INTEGER PRIMARY KEY, c1);",
        seeds.join(","),
        copies.join(","),
        bins.join(",")
    ))
    .unwrap();
    let on_cpu = db.query_row("SELECT lattice_fixpoint('d', 'cpu_out')", [], |r| r.get::<_, String>(0)).unwrap();
    let on_metal = db.query_row("SELECT lattice_fixpoint('d', 'metal_out', 'flat', NULL, 'metal')", [], |r| r.get::<_, String>(0)).unwrap();
    // Again, with the pipeline built.
    let warm = db.query_row("SELECT lattice_fixpoint('d', 'metal_warm', 'flat', NULL, 'metal')", [], |r| r.get::<_, String>(0)).unwrap();
    // rows, waves (on Metal: launches), visits, solve ms, total ms.
    eprintln!("lattice FIX: cpu {on_cpu}; metal {on_metal}; metal warm {warm}");
    let cpu = pairs(&db, "SELECT c0, c1 FROM cpu_out ORDER BY c0");
    assert_eq!(cpu.len(), 32_001, "every cell is reached");
    assert_eq!(cpu[31_999], (31_999, 19_999), "the chain counts");
    assert!(cpu.iter().any(|&(_, v)| v == TOP) && cpu.iter().any(|&(_, v)| v != TOP));
    assert_eq!(pairs(&db, "SELECT c0, c1 FROM metal_out ORDER BY c0"), cpu);
    assert_eq!(pairs(&db, "SELECT c0, c1 FROM metal_warm ORDER BY c0"), cpu);
}

/// A request relation pauses the fixpoint; the rows the caller adds to a produced relation are the next wave's delta,
/// and the run goes on from there (decision 0065 §2a). Here each request `x` is answered `got(x, x + 1)`, up to 5.
#[test]
fn a_fixpoint_pauses_for_requests_and_resumes_with_their_answers() {
    let db = connection();
    db.execute_batch("CREATE TEMP TABLE want(c0); INSERT INTO want VALUES (1); CREATE TEMP TABLE req(c0); CREATE TEMP TABLE got(c0, c1);").unwrap();
    let spec = "name asks\nrel want i\nrel req i empty\nrel got ii empty\nrequest 1\nproduced 2\n\
                rule 1 0 - - key ; ecols ; pat v0 ; head v0\nrule 0 2 - - key ; ecols ; pat v0 v1 ; head v1";
    super::setfix::open(&db, spec).unwrap();
    let mut pauses = 0;
    loop {
        let report = super::setfix::run(&db, "asks", 0).unwrap();
        match report.rsplit(' ').next() {
            Some("2") => {
                pauses += 1;
                let mut answer: Vec<rerail_blocks::vector::Vector<i64>> = Vec::new();
                for (table, rows) in super::setfix::pending(&db, "asks").unwrap() {
                    assert_eq!(table, "req");
                    answer.extend(rows.iter().filter(|r| r[0] < 5).map(|r| rerail_blocks::vector![r[0], r[0] + 1]));
                }
                super::setfix::add(&db, "asks", "got", &super::setfix::Given::from(answer)).unwrap();
            }
            Some("1") => break,
            other => panic!("unexpected status {other:?}: {report}"),
        }
    }
    assert_eq!(pauses, 5, "one pause per request, as each answer makes the next");
    let ints = |sql: &str| -> Vector<i64> { db.prepare(sql).unwrap().query_map([], |r| r.get::<_, i64>(0)).unwrap().collect::<rusqlite::Result<_>>().unwrap() };
    assert_eq!(ints("SELECT c0 FROM want ORDER BY c0"), [1, 2, 3, 4, 5]);
    assert_eq!(ints("SELECT c0 FROM req ORDER BY c0"), [1, 2, 3, 4, 5]);
    // A produced relation is the caller's to write: the fixpoint writes none of its rows.
    assert_eq!(ints("SELECT count(*) FROM got"), [0]);
    super::setfix::close(&db, "asks").unwrap();
}

/// The closure form (decision 0098 §1): a linear recursion that walks one column along an edge gives the rows
/// semi-naive gives, by chains (one successor per node) and by bit rows (a node with two successors, a cycle).
#[test]
fn a_walk_along_an_edge_runs_as_its_closure() {
    let hex = |s: &str| s.bytes().map(|b| format!("{b:02x}")).collect::<String>();
    for (case, edges) in [
        ("chain", vec![(1, 2), (2, 3), (3, 4), (5, 3), (6, 6)]),
        ("dag", vec![(1, 2), (1, 3), (2, 4), (3, 4), (4, 5), (5, 4), (7, 1)]),
    ] {
        let db = connection();
        db.execute_batch("CREATE TABLE s(c0, c1); INSERT INTO s VALUES (1, 10), (5, 20), (6, 30), (7, 40), (9, 50); CREATE TABLE e(c0, c1);").unwrap();
        for (a, b) in &edges {
            db.execute("INSERT INTO e VALUES (?1, ?2)", [a, b]).unwrap();
        }
        db.execute_batch("CREATE TABLE r(c0, c1)").unwrap();
        let src = |t: &str| format!("t:b:{}:{}:ii", hex(t), hex("c0, c1"));
        let seed = format!("pos {} v0 v1\nhead v0 v1", src("s"));
        let walk = format!("pos d0 v0 v1\npos {} v0 v2\nhead v2 v1", src("e"));
        let name = format!("walk_{case}");
        super::setfix::open(&db, &format!("name {name}\nrel r ii empty\nseed 0 {}\njoin 0 0 {}", hex(&seed), hex(&walk))).unwrap();
        let report = super::setfix::run(&db, &name, 0).unwrap();
        assert!(report.ends_with(" 1"), "{report}");
        let mut got = pairs(&db, "SELECT c0, c1 FROM r ORDER BY c0, c1");
        got.sort();
        // Reachability by search: each seed's node, and every node a path of one or more edges leads to.
        let mut want = Vec::new();
        for (n, t) in [(1, 10), (5, 20), (6, 30), (7, 40), (9, 50)] {
            let mut seen = std::collections::BTreeSet::from([n]);
            let mut todo = vec![n];
            while let Some(v) = todo.pop() {
                for &(a, b) in &edges {
                    if a == v && seen.insert(b) {
                        todo.push(b);
                    }
                }
            }
            want.extend(seen.into_iter().map(|v| (v, t)));
        }
        want.sort();
        assert_eq!(got, want, "{case}");
        super::setfix::close(&db, &name).unwrap();
    }
}

/// A walk whose reader is a lattice relation (a summary of the walk's rows, folded one row a key) does not take the
/// closure form: the closure writes rows by distinct node and pends its seeds, where a lattice folds each row it is
/// given. It runs semi-naive, the lattice holding each node's least tag (typed_corpus's dependency summaries).
#[test]
fn a_walk_read_by_a_lattice_runs_semi_naive() {
    let hex = |s: &str| s.bytes().map(|b| format!("{b:02x}")).collect::<String>();
    let db = connection();
    db.execute_batch("CREATE TABLE s(c0, c1); INSERT INTO s VALUES (1, 10), (3, 5); CREATE TABLE e(c0, c1); INSERT INTO e VALUES (1, 2), (2, 3), (3, 4); CREATE TABLE r(c0, c1); CREATE TABLE m(c0, c1);").unwrap();
    let src = |t: &str| format!("t:b:{}:{}:ii", hex(t), hex("c0, c1"));
    let seed = format!("pos {} v0 v1\nhead v0 v1", src("s"));
    let walk = format!("pos d0 v0 v1\npos {} v0 v2\nhead v2 v1", src("e"));
    let least = "pos d0 v0 v1\nhead v0 v1";
    let spec = format!("name lat_walk\nrel r ii empty\nrel m ii empty\nlattice 1 1 {} -\nseed 0 {}\njoin 0 0 {}\njoin 1 0 {}", hex("min"), hex(&seed), hex(&walk), hex(least));
    super::setfix::open(&db, &spec).unwrap();
    let report = super::setfix::run(&db, "lat_walk", 0).unwrap();
    assert!(report.ends_with(" 1"), "{report}");
    assert_eq!(pairs(&db, "SELECT c0, c1 FROM r ORDER BY c0, c1"), [(1, 10), (2, 10), (3, 5), (3, 10), (4, 5), (4, 10)]);
    assert_eq!(pairs(&db, "SELECT c0, c1 FROM m ORDER BY c0"), [(1, 10), (2, 10), (3, 5), (4, 5)], "each node's least tag");
    super::setfix::close(&db, "lat_walk").unwrap();
}

/// The closure form over a reach graph of many components (decision 0098 §1): chains, small cyclic components packed
/// into pieces of bit rows (several launches), and a component past the bit rows' limit walked on the host. Its rows
/// are semi-naive's and search's. Run inside a device wave, its run waits for the wave (`3`), and the run after the
/// flush finishes it with the same rows.
#[test]
fn a_closure_over_many_components_runs_in_pieces_like_semi_naive() {
    let hex = |s: &str| s.bytes().map(|b| format!("{b:02x}")).collect::<String>();
    let mut edges: Vec<(i64, i64)> = Vec::new();
    let mut seeds: Vec<(i64, i64)> = Vec::new();
    // 300 small components of 7 nodes: a third chains, the rest with a fork and a cycle back to their first node.
    for c in 0..300i64 {
        let b = 1_000 + c * 10;
        for i in 0..6 {
            edges.push((b + i, b + i + 1));
        }
        if c % 3 != 0 {
            edges.push((b, b + 2));
            edges.push((b + 3, b + 5));
            edges.push((b + 6, b));
        }
        seeds.push((b, c));
        seeds.push((b + 4, c + 1_000));
    }
    // One component past 16,384 nodes: a binary tree of 17,000 nodes with its last node leading back to the root.
    let (root, big) = (100_000i64, 17_000i64);
    assert!(big as usize > super::setfix::closure::MAX_DENSE);
    for i in 0..big {
        for k in [2 * i + 1, 2 * i + 2] {
            if k < big {
                edges.push((root + i, root + k));
            }
        }
    }
    edges.push((root + big - 1, root));
    seeds.extend([(root, 7), (root + 5, 8), (root + big - 1, 9)]);
    let rows = |semi_naive: bool, wave: bool| -> Vec<(i64, i64)> {
        let db = connection();
        db.execute_batch("CREATE TABLE s(c0, c1); CREATE TABLE e(c0, c1); CREATE TABLE r(c0, c1);").unwrap();
        // The rows in one transaction: the store is a file, and a commit a row (35,000 of them) waits on the disk's
        // journal each time (minutes on an ext4 host).
        db.execute_batch("BEGIN").unwrap();
        for (a, b) in &seeds {
            db.execute("INSERT INTO s VALUES (?1, ?2)", [a, b]).unwrap();
        }
        for (a, b) in &edges {
            db.execute("INSERT INTO e VALUES (?1, ?2)", [a, b]).unwrap();
        }
        db.execute_batch("COMMIT").unwrap();
        let src = |t: &str| format!("t:b:{}:{}:ii", hex(t), hex("c0, c1"));
        let seed = format!("pos {} v0 v1\nhead v0 v1", src("s"));
        let walk = format!("pos d0 v0 v1\npos {} v0 v2\nhead v2 v1", src("e"));
        super::setfix::closure::semi_naive_here(semi_naive);
        super::setfix::open(&db, &format!("name pieces\nrel r ii empty\nseed 0 {}\njoin 0 0 {}", hex(&seed), hex(&walk))).unwrap();
        super::setfix::closure::semi_naive_here(false);
        let before = crate::code_rule_dsl::logic::lanes::wave::flushed();
        let report = if wave {
            let first = {
                let _w = crate::code_rule_dsl::logic::lanes::wave::suspendable();
                super::setfix::run(&db, "pieces", 0).unwrap()
            };
            assert!(first.ends_with(" 3"), "inside a wave the run waits for it: {first}");
            let launches = crate::code_rule_dsl::logic::lanes::wave::flush(1).unwrap();
            assert!(launches >= 2, "the small components are packed into several pieces: {launches}");
            let after = crate::code_rule_dsl::logic::lanes::wave::flushed();
            assert_eq!((after.0 - before.0, after.1 - before.1), (1, launches as u64), "one wave of every piece");
            super::setfix::run(&db, "pieces", 0).unwrap()
        } else {
            super::setfix::run(&db, "pieces", 0).unwrap()
        };
        assert!(report.ends_with(" 1"), "{report}");
        let mut got = pairs(&db, "SELECT c0, c1 FROM r");
        super::setfix::close(&db, "pieces").unwrap();
        got.sort();
        got
    };
    // Reachability by search: each seed's node, and every node a path of one or more edges leads to.
    let mut out: std::collections::HashMap<i64, Vector<i64>> = std::collections::HashMap::new();
    for &(a, b) in &edges {
        out.entry(a).or_default().push(b);
    }
    let mut want = Vec::new();
    for &(n, t) in &seeds {
        let mut seen = std::collections::HashSet::from([n]);
        let mut todo = vec![n];
        while let Some(v) = todo.pop() {
            for &w in out.get(&v).into_iter().flatten() {
                if seen.insert(w) {
                    todo.push(w);
                }
            }
        }
        want.extend(seen.into_iter().map(|v| (v, t)));
    }
    want.sort();
    let semi = rows(true, false);
    assert_eq!(semi.len(), want.len(), "semi-naive is reachability");
    assert!(semi == want, "semi-naive is reachability");
    let closure = rows(false, false);
    assert_eq!(closure.len(), semi.len());
    assert!(closure == semi, "the closure in pieces gives semi-naive's rows");
    let waved = rows(false, true);
    assert!(waved == semi, "the closure after its wave gives semi-naive's rows");
}

/// The keyed closure (decision 0570): the scope walk's shape. A walk climbs one column along an edge while a test of
/// the row's other columns holds (`!bound(s, x)`), and a second step climbs on where another does (`late(n, x, s)`).
/// It runs in one wave, each row's steps tested as the row is made, and gives semi-naive's rows and a search's.
#[test]
fn a_keyed_walk_along_an_edge_runs_as_a_closure_in_one_wave() {
    let hex = |s: &str| s.bytes().map(|b| format!("{b:02x}")).collect::<String>();
    // Scopes as a tree: each scope's parent.
    let up = [(2, 1), (3, 2), (4, 3), (5, 1), (6, 5), (7, 6), (8, 7)];
    // The names each scope binds.
    let bound = [(1, 100), (3, 200), (5, 100), (8, 300)];
    // A read (n, x) and the scope it starts in; one read starts in two scopes.
    let starts = [(1000, 100, 4), (1001, 200, 4), (1002, 100, 6), (1003, 300, 7), (1004, 400, 8), (1005, 200, 8), (1005, 200, 3)];
    // A read that goes on past a scope that binds its name.
    let late = [(1001, 200, 3)];
    let rows = |semi_naive: bool| -> (Vec<(i64, i64, i64)>, String) {
        let db = connection();
        db.execute_batch("CREATE TABLE st(c0, c1, c2); CREATE TABLE up(c0, c1); CREATE TABLE bound(c0, c1); CREATE TABLE late(c0, c1, c2); CREATE TABLE walk(c0, c1, c2);").unwrap();
        for (a, b, c) in starts {
            db.execute("INSERT INTO st VALUES (?1, ?2, ?3)", [a, b, c]).unwrap();
        }
        for (a, b, c) in late {
            db.execute("INSERT INTO late VALUES (?1, ?2, ?3)", [a, b, c]).unwrap();
        }
        for (a, b) in up {
            db.execute("INSERT INTO up VALUES (?1, ?2)", [a, b]).unwrap();
        }
        for (a, b) in bound {
            db.execute("INSERT INTO bound VALUES (?1, ?2)", [a, b]).unwrap();
        }
        let src = |t: &str, cols: &str, ty: &str| format!("t:b:{}:{}:{ty}", hex(t), hex(cols));
        let seed = format!("pos {} v0 v1 v2\nhead v0 v1 v2", src("st", "c0, c1, c2", "iii"));
        let step = format!("pos d0 v0 v1 v2\nneg {} v2 v1\npos {} v2 v3\nhead v0 v1 v3", src("bound", "c0, c1", "ii"), src("up", "c0, c1", "ii"));
        let past = format!("pos d0 v0 v1 v2\npos {} v0 v1 v2\npos {} v2 v3\nhead v0 v1 v3", src("late", "c0, c1, c2", "iii"), src("up", "c0, c1", "ii"));
        super::setfix::closure::semi_naive_here(semi_naive);
        super::setfix::open(&db, &format!("name keyed\nrel walk iii empty\nseed 0 {}\njoin 0 0 {}\njoin 0 0 {}", hex(&seed), hex(&step), hex(&past))).unwrap();
        super::setfix::closure::semi_naive_here(false);
        let report = super::setfix::run(&db, "keyed", 0).unwrap();
        assert!(report.ends_with(" 1"), "{report}");
        let mut got: Vec<(i64, i64, i64)> =
            db.prepare("SELECT c0, c1, c2 FROM walk").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap();
        super::setfix::close(&db, "keyed").unwrap();
        got.sort();
        (got, report)
    };
    // By search: from each start, up while the scope does not bind the name, or the read is late there.
    let mut want = Vec::new();
    for (n, x, s0) in starts {
        let mut s = s0;
        loop {
            want.push((n, x, s));
            let on = !bound.contains(&(s, x)) || late.contains(&(n, x, s));
            match up.iter().find(|e| e.0 == s) {
                Some(&(_, p)) if on => s = p,
                _ => break,
            }
        }
    }
    want.sort();
    want.dedup();
    let (semi, semi_report) = rows(true);
    assert_eq!(semi, want, "semi-naive is the search");
    let waves = |r: &str| r.split(' ').nth(1).unwrap().parse::<u32>().unwrap();
    assert!(waves(&semi_report) > 2, "semi-naive climbs a scope a wave: {semi_report}");
    let (keyed, report) = rows(false);
    assert_eq!(keyed, semi, "the keyed closure gives semi-naive's rows");
    assert_eq!(waves(&report), 1, "the keyed closure runs in one wave: {report}");
}

/// The climb's ends (decision 0561): `look` and `miss`, each made from the walk's rows one at a time, are in the walk's
/// component (after the walk in the relations' order, as a stratum's names sort). The keyed climb answers them at each
/// row as it makes it: in one wave, with semi-naive's rows of all three relations.
#[test]
fn a_walks_readers_are_answered_in_its_climb() {
    let hex = |s: &str| s.bytes().map(|b| format!("{b:02x}")).collect::<String>();
    let up = [(2, 1), (3, 2), (4, 3), (5, 1), (6, 5), (7, 6), (8, 7)];
    let bound = [(1, 100), (3, 200), (5, 100), (8, 300)];
    let starts = [(1000, 100, 4), (1001, 200, 4), (1002, 100, 6), (1003, 300, 7), (1004, 400, 8), (1005, 200, 8), (1005, 200, 3)];
    let late = [(1001, 200, 3)];
    type Rows = (Vec<(i64, i64, i64)>, Vec<(i64, i64)>, Vec<(i64, i64, i64)>);
    let rows = |semi_naive: bool, inner: bool| -> (Rows, String) {
        let db = connection();
        db.execute_batch("CREATE TABLE st(c0, c1, c2); CREATE TABLE up(c0, c1); CREATE TABLE bound(c0, c1); CREATE TABLE late(c0, c1, c2); CREATE TABLE look(c0, c1, c2); CREATE TABLE miss(c0, c1); CREATE TABLE walk(c0, c1, c2);").unwrap();
        for (a, b, c) in starts {
            db.execute("INSERT INTO st VALUES (?1, ?2, ?3)", [a, b, c]).unwrap();
        }
        for (a, b, c) in late {
            db.execute("INSERT INTO late VALUES (?1, ?2, ?3)", [a, b, c]).unwrap();
        }
        for (a, b) in up {
            db.execute("INSERT INTO up VALUES (?1, ?2)", [a, b]).unwrap();
        }
        for (a, b) in bound {
            db.execute("INSERT INTO bound VALUES (?1, ?2)", [a, b]).unwrap();
        }
        let src = |t: &str, cols: &str, ty: &str| format!("t:b:{}:{}:{ty}", hex(t), hex(cols));
        let (st, upr, bnd, lat) = (src("st", "c0, c1, c2", "iii"), src("up", "c0, c1", "ii"), src("bound", "c0, c1", "ii"), src("late", "c0, c1, c2", "iii"));
        // walk is relation 2, look 0, miss 1.
        let seed = format!("pos {st} v0 v1 v2\nhead v0 v1 v2");
        let step = format!("pos d2 v0 v1 v2\nneg {bnd} v2 v1\npos {upr} v2 v3\nhead v0 v1 v3");
        let past = format!("pos d2 v0 v1 v2\npos {lat} v0 v1 v2\npos {upr} v2 v3\nhead v0 v1 v3");
        let look = format!("pos d2 v0 v1 v2\npos {bnd} v2 v1\nneg {lat} v0 v1 v2\nhead v0 v1 v2");
        let miss = format!("pos d2 v0 v1 v2\nneg {bnd} v2 v1\nneg {upr} v2 _\nhead v0 v1");
        super::setfix::closure::semi_naive_here(semi_naive);
        let spec = format!("name ends\nrel look iii empty\nrel miss ii empty\nrel walk iii empty\nseed 2 {}\njoin 2 2 {}\njoin 2 2 {}\njoin 0 2 {}\njoin 1 2 {}{}", hex(&seed), hex(&step), hex(&past), hex(&look), hex(&miss), if inner { "\ninner 2" } else { "" });
        super::setfix::open(&db, &spec).unwrap();
        super::setfix::closure::semi_naive_here(false);
        let report = super::setfix::run(&db, "ends", 0).unwrap();
        assert!(report.ends_with(" 1"), "{report}");
        let three = |t: &str| -> Vec<(i64, i64, i64)> {
            let mut v: Vec<_> = db.prepare(&format!("SELECT c0, c1, c2 FROM {t}")).unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap();
            v.sort();
            v
        };
        let mut miss: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM miss").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap();
        miss.sort();
        let got = (three("look"), miss, three("walk"));
        super::setfix::close(&db, "ends").unwrap();
        (got, report)
    };
    // By search: each read climbs while its scope does not bind the name or the read is late there; it is looked up
    // where a scope binds it (not late), and missed where the climb leaves the root unbound.
    let (mut look, mut miss, mut walk) = (Vec::new(), Vec::new(), Vec::new());
    for (n, x, s0) in starts {
        let mut s = s0;
        loop {
            walk.push((n, x, s));
            let binds = bound.contains(&(s, x));
            let is_late = late.contains(&(n, x, s));
            if binds && !is_late {
                look.push((n, x, s));
            }
            let parent = up.iter().find(|e| e.0 == s).map(|e| e.1);
            if !binds && parent.is_none() {
                miss.push((n, x));
            }
            match parent {
                Some(p) if !binds || is_late => s = p,
                _ => break,
            }
        }
    }
    for v in [&mut look, &mut walk] {
        v.sort();
        v.dedup();
    }
    miss.sort();
    miss.dedup();
    let want = (look, miss, walk);
    let (semi, semi_report) = rows(true, false);
    assert_eq!(semi, want, "semi-naive is the search");
    let waves = |r: &str| r.split(' ').nth(1).unwrap().parse::<u32>().unwrap();
    assert!(waves(&semi_report) > 2, "semi-naive climbs a scope a wave: {semi_report}");
    let (keyed, report) = rows(false, false);
    assert_eq!(keyed, semi, "the climb answers its readers with semi-naive's rows");
    assert_eq!(waves(&report), 1, "the climb and its readers run in one wave: {report}");
    // The walk inner (the design's S4): its ends the same; its start joined in the climb and its rows climbed in
    // scratch, so its relation wrote none.
    let (inner, report) = rows(false, true);
    assert_eq!((&inner.0, &inner.1), (&semi.0, &semi.1), "an inner walk's ends are semi-naive's");
    assert!(inner.2.is_empty(), "an inner walk's relation wrote none: {:?}", inner.2);
    assert_eq!(waves(&report), 1, "{report}");
}

/// A count step that many bindings reach is answered from a count table (decision 0098 §1), exactly as walking counts:
/// per row of the join's first scan when the key comes from it, else from the relation's histogram by its key.
#[test]
#[ignore = "the scalar summaries' memo now answers this count once per key, so its walks never cost a table (decision 0100, open)"]
fn a_count_many_bindings_reach_reads_its_count_table() {
    let hex = |s: &str| s.bytes().map(|b| format!("{b:02x}")).collect::<String>();
    let db = connection();
    db.execute_batch(
        "CREATE TABLE l(c0, c1); CREATE TABLE b(c0, c1, c2); CREATE TABLE k(c0);
         WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < 19999) INSERT INTO l SELECT i % 100, i % 7 FROM n;
         WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < 29999) INSERT INTO b SELECT (i * 3) % 100, i % 7, i FROM n; CREATE INDEX b_key ON b(c0, c1);
         INSERT INTO k SELECT DISTINCT c0 FROM l;
         CREATE TABLE r1(c0, c1, c2); CREATE TABLE r2(c0, c1, c2);",
    )
    .unwrap();
    let src = |t: &str, cols: &str, types: &str| format!("t:b:{}:{}:{types}", hex(t), hex(cols));
    let (l, b, k) = (src("l", "c0, c1", "ii"), src("b", "c0, c1, c2", "iii"), src("k", "c0", "i"));
    // Integration's per-key memo makes a repeated key's walk free, so here the walks never cost a table's build: the
    // tables are built at the first probe, to check that what they count is what walking counts.
    super::setfix::count_tables_at_once(true);
    let before = super::setfix::tables_built();
    // The key from the first step, a scan: counts per row.
    let per_row = format!("pos {l} v0 v1\ncount {b} v0 v1 _ v2\nhead v0 v1 v2");
    // The key from two steps: the histogram.
    let histogram = format!("pos {k} v0\npos {l} v0 v1\ncount {b} v0 v1 _ v2\nhead v0 v1 v2");
    for (name, rel, join) in [("per_row", "r1", &per_row), ("histogram", "r2", &histogram)] {
        super::setfix::open(&db, &format!("name {name}\nrel {rel} iii empty\nseed 0 {}", hex(join))).unwrap();
        let report = super::setfix::run(&db, name, 0).unwrap();
        assert!(report.ends_with(" 1"), "{report}");
        super::setfix::close(&db, name).unwrap();
        let rows = |sql: &str| db.prepare(sql).unwrap().query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?))).unwrap().map(Result::unwrap).collect::<Vec<_>>();
        let got = rows(&format!("SELECT c0, c1, c2 FROM {rel} ORDER BY 1, 2"));
        let want = rows("SELECT DISTINCT l.c0, l.c1, (SELECT count(*) FROM b WHERE b.c0 = l.c0 AND b.c1 = l.c1) FROM l ORDER BY 1, 2");
        assert_eq!(got.len(), want.len(), "{name}");
        assert!(got == want, "{name}: the counts differ from walking's");
    }
    let after = super::setfix::tables_built();
    assert!(after.1 > before.1, "counts per row were built");
    assert!(after.0 > before.0, "a histogram was built");
    super::setfix::count_tables_at_once(false);
}

/// A triangle (`pfn`'s shape: `p(c, o, m)`, `d(o, k)`, `f(k, m)`), in the order that rejects late: `p` by `$o` binds
/// `$c`, read by the head alone, and `$m`, which `f` tests. Once `f` fails for an `($o, $m)`, `p`'s other rows with it are
/// passed over (`setfix::factored`): `f` is entered once per failing group and once per row that joins, not once per
/// row of `p`, and the rows are those SQL gives. The steps' counts are still the join's rows, as with no factoring.
#[test]
fn a_late_test_rejects_once_per_group_of_what_it_reads() {
    // The walk's own mechanism (a rule's join class runs it otherwise, decision 0724): the walk, as the join lab's reference.
    super::setfix::with_join_classes(false, || {
        let hex = |s: &str| s.bytes().map(|b| format!("{b:02x}")).collect::<String>();
        let db = connection();
        db.execute_batch(
            "CREATE TABLE d(c0, c1); CREATE TABLE p(c0, c1, c2); CREATE TABLE f(c0, c1); CREATE TABLE r(c0, c1);
             WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < 9) INSERT INTO d SELECT i, i FROM n;
             WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < 9999) INSERT INTO p SELECT i, i % 10, (i / 10) % 5 FROM n;
             INSERT INTO f VALUES (0, 4), (2, 4), (4, 4), (6, 4), (8, 4), (1, 9);",
        )
        .unwrap();
        let src = |t: &str, cols: &str, types: &str| format!("t:b:{}:{}:{types}", hex(t), hex(cols));
        let (d, p, f) = (src("d", "c0, c1", "ii"), src("p", "c0, c1, c2", "iii"), src("f", "c0, c1", "ii"));
        let join = format!("pos {d} v0 v1\npos {p} v2 v0 v3\npos {f} v1 v3\nhead v2 v0");
        super::setfix::open(&db, &format!("name tri\nrel r ii empty\nseed 0 {}", hex(&join))).unwrap();
        let report = super::setfix::run(&db, "tri", 0).unwrap();
        assert!(report.ends_with(" 1"), "{report}");
        let steps = super::setfix::steps(&db, "tri").unwrap();
        let passed_over = super::setfix::passed_over(&db, "tri").unwrap();
        super::setfix::close(&db, "tri").unwrap();
        let rows = |sql: &str| db.prepare(sql).unwrap().query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))).unwrap().map(Result::unwrap).collect::<Vec<_>>();
        let got = rows("SELECT c0, c1 FROM r ORDER BY 1, 2");
        let want = rows("SELECT DISTINCT p.c0, p.c1 FROM d JOIN p ON p.c1 = d.c0 JOIN f ON f.c0 = d.c1 AND f.c1 = p.c2 ORDER BY 1, 2");
        assert_eq!(want.len(), 1000);
        assert!(got == want, "the rows SQL gives: {} against {}", got.len(), want.len());
        // `f` is entered by the 1,000 rows that join and once by each of the 45 failing (o, m) groups, of 10,000 rows:
        // the other 8,955 are passed over. The counts are the join's: 10,000 rows into `f`, as the device counts them.
        let into_f: u64 = steps.lines().next().unwrap().split(',').nth(2).unwrap().split(':').next().unwrap().parse().unwrap();
        assert_eq!(into_f, 10_000, "{steps}");
        assert_eq!(passed_over, [8_955], "{steps}");
    })
}

/// `shortlex_min` keeps the shorter symbol, then the lesser by bytes; `TOP` and an atom the run does not hold absorb.
#[test]
fn shortlex_min_orders_symbols_by_length_then_bytes() {
    use super::Lattice;
    let dir = std::env::temp_dir().join(format!("rerail-shortlex-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let _ = std::fs::remove_file(dir.join("atoms.sqlite"));
    // A store's atoms (an arena belongs to a store of one identity).
    let store = crate::content_store::ContentStore::open(&dir.join("atoms.sqlite")).unwrap();
    let atoms = store.atoms_handle();
    let s = atoms.intern_all(&["b.c", "zz", "ab", "é"]).unwrap();
    let (bc, zz, ab, e) = (i64::from(s[0]), i64::from(s[1]), i64::from(s[2]), i64::from(s[3]));
    let l = super::ShortlexMin(atoms);
    assert_eq!(l.lub(bc, zz), zz, "shorter first");
    assert_eq!(l.lub(zz, ab), ab, "then by bytes");
    assert_eq!(l.lub(ab, zz), ab, "either order");
    assert_eq!(l.lub(e, ab), e, "length in characters: é is one");
    assert_eq!(l.lub(ab, TOP), TOP);
    assert_eq!(l.lub(ab, i64::from(u32::MAX)), TOP, "an atom not held");
    assert!(l.finite());
    // The store closes (and flushes its atoms) before its folder goes.
    drop(l);
    drop(store);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A split (`t = @cat(m, x)` with `t` bound) whose parts are only looked up: each text is cut at every "." with a
/// part before it, and at its start (`"" . t`). A part that is no atom ends that cut, read under the same read of the
/// arena as the whole (decision 0279 §6). Only the cuts whose two parts are a row of `p` make one.
#[test]
fn a_split_looks_its_parts_up_and_skips_those_that_are_no_atom() {
    let db = connection();
    super::register_symbols(&db).unwrap();
    db.execute_batch("CREATE TABLE w(c0); INSERT INTO w VALUES ('a.b.c'), ('x.y'), ('u.v'), ('q'), ('.z');
        CREATE TABLE p(c0, c1); INSERT INTO p VALUES ('a', 'b.c'), ('a.b', 'c'), ('x', 'y'), ('', 'q'), ('a', 'zz');
        CREATE TEMP TABLE result(c0, c1);").unwrap();
    let hex = |s: &str| s.bytes().map(|b| format!("{b:02x}")).collect::<String>();
    let (w, p) = (format!("t:b:{}:{}:s", hex("w"), hex("c0")), format!("t:b:{}:{}:ss", hex("p"), hex("c0, c1")));
    let seed = format!("pos {w} v0\ncat v0 v1 v2\npos {p} v1 v2\nhead v1 v2");
    super::setfix::open(&db, &format!("name split\nrel result ss empty\nseed 0 {}", hex(&seed))).unwrap();
    super::setfix::run(&db, "split", 0).unwrap();
    let text = |c: &str| format!("CASE typeof({c}) WHEN 'integer' THEN sym_text({c}) ELSE {c} END");
    let rows: Vec<(String, String)> = db.prepare(&format!("SELECT {}, {} FROM result ORDER BY 1, 2", text("c0"), text("c1"))).unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap();
    super::setfix::close(&db, "split").unwrap();
    let want: Vec<(String, String)> = [("", "q"), ("a", "b.c"), ("a.b", "c"), ("x", "y")].iter().map(|&(a, b)| (a.to_owned(), b.to_owned())).collect();
    assert_eq!(rows, want);
}

/// Each specialized executor (setfix's `forms::EXECUTORS`) and each shape the planner groups for one
/// (`plan::join_shapes::SHAPES`), with its oracle cases: the tests that run it against the generic evaluation of the
/// same rules (its switch off, or semi-naive) and compare the rows. An entry without a case fails
/// `every_executor_and_shape_has_an_oracle_case`.
const ORACLE_CASES: &[(&str, &[&str])] = &[
    ("closure", &["a_walk_along_an_edge_runs_as_its_closure", "a_closure_over_many_components_runs_in_pieces_like_semi_naive", "a_keyed_walk_along_an_edge_runs_as_a_closure_in_one_wave", "a_walks_readers_are_answered_in_its_climb"]),
    ("climb ends", &["a_walks_readers_are_answered_in_its_climb", "plan::climb_tests::a_reader_that_joins_out_from_the_walks_row_is_not_a_climb_end"]),
    ("inner walk", &["a_walks_readers_are_answered_in_its_climb", "plan::climb_tests::a_walk_its_ends_alone_read_is_inner"]),
];

/// The registry's rule (the design "Registering an executor for a join shape"): no executor or shape runs without a
/// test of its rows against the generic route's.
#[test]
fn every_executor_and_shape_has_an_oracle_case() {
    let names = super::setfix::executor_names().into_iter().chain(crate::code_rule_dsl::logic::plan::shape_names());
    for name in names {
        assert!(ORACLE_CASES.iter().any(|(n, cases)| *n == name && !cases.is_empty()), "{name} has no oracle case in ORACLE_CASES");
    }
}

/// Setfix's join classes make texts as its walk makes them (the device's text parts, setfix's symbols): cats and
/// `str_concat`s held where they are only compared and made where the head or a probe reads them, `str_between`,
/// `sql_replace`, `rr_to_string`, a text made of made texts, a made text found as the atom a probe reads, and one
/// compared with a bound slot. Each rule run by its walk, by its class and checked (the rows and counts compared
/// inside the run) makes the same rows and counts; the class ran where it was asked to.
#[test]
fn setfix_join_classes_make_the_walks_texts() {
    let hex = |s: &str| s.bytes().map(|b| format!("{b:02x}")).collect::<String>();
    let db = connection();
    super::register_symbols(&db).unwrap();
    let mut x = 5u64;
    let mut next = |m: u64| {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (x >> 33) % m
    };
    let parts = ["foo", "bar", "Src", "src/lib", "test", "_", ".ts", "αβ", "x9", "TODO", "a_b", "/", "a", "b", "<", ">"];
    db.execute_batch("CREATE TABLE n (c0, c1); CREATE TABLE m (c0);").unwrap();
    for k in 0..3000 {
        let len = 1 + next(if k % 50 == 0 { 30 } else { 5 });
        let name: String = (0..len).map(|_| parts[next(parts.len() as u64) as usize]).collect();
        db.execute("INSERT INTO n VALUES (?1, ?2)", rusqlite::params![name, k]).unwrap();
    }
    for k in 0..80 {
        let len = 1 + next(4);
        let name: String = (0..len).map(|_| parts[next(parts.len() as u64) as usize]).collect();
        db.execute("INSERT INTO m VALUES (?1)", rusqlite::params![if k == 0 { String::new() } else { name }]).unwrap();
    }
    // The cats of `m`'s names and ".ts" that a probe finds: some of `m`'s names are those cats.
    db.execute_batch("INSERT INTO m SELECT c0 || '.ts' FROM n WHERE c1 % 7 = 0; INSERT INTO m SELECT c0 || '!' FROM n WHERE c1 % 11 = 0;").unwrap();
    let n = format!("t:b:{}:{}:si", hex("n"), hex("c0, c1"));
    let m = format!("t:b:{}:{}:s", hex("m"), hex("c0"));
    let sym = |t: &str| format!("x:{}", hex(t));
    // Each rule, its head's width, and whether its class runs (its chain of parts built; cross-joins with no key and
    // `rx_replace` `Kind::Func` are unfit on CPU classes since d56d445326: `class_code_calls_nothing_of_setfix`).
    let rules = [
        // A held cat compared: with a constant, and not equal (filters fused before and after).
        (format!("pos {n} v0 v1\ncat v2 v0 {}\neq v2 {}\nhead v0 v1", sym("ts"), sym("foo.ts")), 2, true),
        (format!("pos {n} v0 v1\nlt v1 i:100\ncat v2 v0 {}\nne v2 {}\nlt v1 i:90\nhead v0 v1", sym("x9"), sym("foo.x9")), 2, true),
        (format!("pos {n} v0 v1\nfunc str_concat v2 v0 {}\neq v2 {}\nhead v0 v1", sym("ts"), sym("foots")), 2, true),
        // Made, the head's: a concatenation, a name between two texts, replaced, a number's digits.
        (format!("pos {n} v0 v1\nlt v1 i:300\nfunc str_concat v2 v0 {}\nhead v2 v1", sym("!")), 2, true),
        (format!("pos {n} v0 v1\nfunc str_between v2 v0 {} {}\nhead v2 v1", sym("a"), sym("b")), 2, true),
        (format!("pos {n} v0 v1\nfunc sql_replace v2 v0 {} {}\nhead v2 v1", sym("_"), sym("--")), 2, true),
        (format!("pos {n} v0 v1\nlt v1 i:500\nfunc rr_sub v3 i:250 v1\nfunc rr_to_string v2 v3\nhead v2 v1"), 2, true),
        (format!("pos {n} v0 v1\nlt v1 i:500\nfunc zero_pad v2 v1 i:5\nhead v2 v1"), 2, true),
        // A text made of a held one, the head's.
        (format!("pos {n} v0 v1\nfunc str_concat v2 v0 {}\nfunc str_concat v3 v2 {}\nhead v3 v1", sym("<"), sym(">")), 2, true),
        // A cat found as the atom a probe reads; a made text found likewise.
        (format!("pos {n} v0 v1\ncat v2 v0 {}\npos {m} v2\nhead v0 v1", sym("ts")), 2, true),
        (format!("pos {n} v0 v1\nfunc str_concat v2 v0 {}\npos {m} v2\nhead v0 v1", sym("!")), 2, true),
        // A made text compared with a bound slot (a slot of the class's own, then `TextIs`).
        (format!("pos {n} v0 v1\nfunc str_concat v2 v0 {}\nfunc str_between v0 v2 {} {}\nhead v0 v1", sym("<"), sym(""), sym("<")), 2, true),
        // Literal tests over a cross-join (a probe of no key has no CPU class form since d56d445326: walks, unfit).
        (format!("pos {m} v0\npos {n} v1 v2\nlt v2 i:300\nfunc str_concat v3 v0 {}\ntest prefix v1 v3 1\nhead v0 v2", sym("_")), 2, false),
        (format!("pos {m} v0\npos {n} v1 v2\nlt v2 i:300\ntest suffix v1 v0 0\nhead v1 v2"), 2, false),
        // A regex's replacement (`Kind::Func`, no CPU class since d56d445326: walks, unfit), compared with a text.
        (format!("pos {n} v0 v1\nfunc rx_replace v2 v0 {} {}\nne v2 {}\nhead v2", sym(r"[a-z]+$"), sym(""), sym("")), 1, false),
        (format!("pos {m} v0\nfunc rx_replace v1 v0 {} {}\nne v1 {}\nhead v1", sym(r"\.?[^.]+$"), sym(""), sym("")), 1, false),
    ];
    for (k, (join, width, runs_by_class)) in rules.iter().enumerate() {
        let mut runs = Vec::new();
        for how in ["walk", "class", "check"] {
            let (name, rel) = (format!("t{k}_{how}"), format!("r_t{k}_{how}"));
            let cols = (0..*width).map(|i| format!("c{i}")).collect::<Vec<_>>().join(", ");
            db.execute_batch(&format!("CREATE TABLE {rel}({cols})")).unwrap();
            super::setfix::open(&db, &format!("name {name}\nrel {rel} {} empty\nseed 0 {}", "i".repeat(*width), hex(join))).unwrap();
            let run = || super::setfix::run(&db, &name, 0).unwrap();
            let report = match how {
                "walk" => super::setfix::with_join_classes(false, run),
                "class" => super::setfix::with_join_classes(true, run),
                _ => super::setfix::checking_join_classes(run),
            };
            assert!(report.ends_with(" 1"), "rule {k} by {how}: {report}");
            let steps = super::setfix::steps(&db, &name).unwrap();
            let class_runs: u64 = super::setfix::class_runs(&db, &name).unwrap().iter().sum();
            super::setfix::close(&db, &name).unwrap();
            let order = (1..=*width).map(|i| i.to_string()).collect::<Vec<_>>().join(", ");
            let mut stmt = db.prepare(&format!("SELECT * FROM {rel} ORDER BY {order}")).unwrap();
            let rows: Vec<Vec<i64>> = stmt.query_map([], |r| (0..*width).map(|i| r.get::<_, i64>(i)).collect()).unwrap().map(Result::unwrap).collect();
            assert_eq!(class_runs > 0, how != "walk" && *runs_by_class, "rule {k} by {how}: its class ran {class_runs} times\n{join}");
            runs.push((how, rows, steps));
        }
        let (_, rows, steps) = &runs[0];
        assert!(!rows.is_empty(), "rule {k}: the walk makes rows\n{join}");
        for (how, r, s) in &runs[1..] {
            assert!(r == rows, "rule {k} by {how}: {} rows against the walk's {}\n{join}", r.len(), rows.len());
            assert_eq!(s, steps, "rule {k} by {how}: its counts\n{join}");
        }
    }
}

/// A class's work is what it did (decision 0206's budget, `class_site::class_work`), not the walk's counts: 10,000
/// scanned rows of `p` probe `d` by `v1`, ten values, so each chunk of the scan's looks up its ten distinct keys once.
/// The work: the first step once, its lookups, and the head's rows; the walk's counts would have it 10,000 lookups.
#[test]
fn a_setfix_classs_work_is_its_lookups_and_rows() {
    let hex = |s: &str| s.bytes().map(|b| format!("{b:02x}")).collect::<String>();
    let db = connection();
    db.execute_batch(
        "CREATE TABLE d(c0, c1); CREATE TABLE p(c0, c1, c2); CREATE TABLE r_work(c0, c1);
         WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < 9) INSERT INTO d SELECT i, i + 100 FROM n;
         WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < 9999) INSERT INTO p SELECT i, i % 10, 0 FROM n;",
    )
    .unwrap();
    let src = |t: &str, cols: &str, types: &str| format!("t:b:{}:{}:{types}", hex(t), hex(cols));
    let join = format!("pos {} v0 v1 _\npos {} v1 v2\nhead v0 v2", src("p", "c0, c1, c2", "iii"), src("d", "c0, c1", "ii"));
    super::setfix::open(&db, &format!("name work\nrel r_work ii empty\nseed 0 {}", hex(&join))).unwrap();
    let report = super::setfix::with_join_classes(true, || super::setfix::run(&db, "work", 0).unwrap());
    assert!(report.ends_with(" 1"), "{report}");
    let work: u64 = super::setfix::class_work(&db, "work").unwrap().iter().sum();
    super::setfix::close(&db, "work").unwrap();
    let rows: i64 = db.query_row("SELECT count(*) FROM r_work", [], |r| r.get(0)).unwrap();
    assert_eq!(rows, 10_000);
    // A chunk is 1,024 rows (`rerail_join_classes::CHUNK`).
    let chunks = 10_000u64.div_ceil(1024);
    assert_eq!(work, 1 + 10 * chunks + 10_000, "the first step once, ten lookups a chunk, the head's rows");
}

/// Setfix's join classes are drop-in replacements for its walk (the design "Drop-in Join Classes"): each shape below,
/// run by its walk, by its class, and checked (both, their rows, rows made and counts asserted equal inside the run),
/// makes the same rows with the same step counts, and its class ran where it was asked to. The shapes: a scan and
/// two probes, the last a witness past the tail; a first step keyed by a constant; a probe narrowed by a later
/// comparison's range; an anti-join; a comparison of two slots (fused into the scan, as the device fuses it); a
/// semi-join; an arithmetic function and a comparison of its value (two filters, the device's); a count and a most of
/// each binding's matches; a witness past the tail (an atom that binds, then a semi- and an anti-join keyed by its
/// columns, the device's `Witness`).
#[test]
fn setfix_join_classes_make_the_walks_rows_and_counts() {
    let hex = |s: &str| s.bytes().map(|b| format!("{b:02x}")).collect::<String>();
    let db = connection();
    db.execute_batch(
        "CREATE TABLE d(c0, c1); CREATE TABLE p(c0, c1, c2); CREATE TABLE f(c0, c1);
         WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < 9) INSERT INTO d SELECT i, i FROM n;
         WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < 9999) INSERT INTO p SELECT i, i % 10, (i / 10) % 5 FROM n;
         INSERT INTO f VALUES (0, 4), (2, 4), (4, 4), (6, 4), (8, 4), (1, 9);",
    )
    .unwrap();
    let src = |t: &str, cols: &str, types: &str| format!("t:b:{}:{}:{types}", hex(t), hex(cols));
    let (d, p, f) = (src("d", "c0, c1", "ii"), src("p", "c0, c1, c2", "iii"), src("f", "c0, c1", "ii"));
    let shapes = [
        ("tri", 2, format!("pos {d} v0 v1\npos {p} v2 v0 v3\npos {f} v1 v3\nhead v2 v0")),
        ("keyed", 2, format!("pos {p} v0 i:3 v1\npos {d} v1 v2\nhead v0 v2")),
        ("range", 2, format!("pos {d} v0 v1\npos {p} v2 v0 v3\nlt v3 v1\nhead v2 v3")),
        ("anti", 1, format!("pos {d} v0 v1\nneg {f} v1 i:4\nhead v0")),
        ("cmp", 1, format!("pos {p} v0 v1 v2\nne v1 v2\nhead v0")),
        ("semi", 1, format!("pos {d} v0 v1\npos {p} _ v0 _\nhead v0")),
        ("arith", 2, format!("pos {d} v0 v1\nfunc rr_add v2 v0 i:3\nlt v2 i:9\nhead v0 v2")),
        ("count", 2, format!("pos {d} v0 v1\ncount {p} _ v0 _ v2\nhead v0 v2")),
        ("max", 2, format!("pos {d} v0 v1\nmax {p} _ v0 _ 0 v2\nhead v0 v2")),
        ("witness", 1, format!("pos {d} v0 v1\npos {p} v2 v0 v3\npos {f} v3 _\nneg {f} v2 i:4\nhead v0")),
    ];
    for (shape, width, join) in &shapes {
        let mut runs = Vec::new();
        for how in ["walk", "class", "check"] {
            let (name, rel) = (format!("{shape}_{how}"), format!("r_{shape}_{how}"));
            let cols = (0..*width).map(|i| format!("c{i}")).collect::<Vec<_>>().join(", ");
            db.execute_batch(&format!("CREATE TABLE {rel}({cols})")).unwrap();
            super::setfix::open(&db, &format!("name {name}\nrel {rel} {} empty\nseed 0 {}", "i".repeat(*width), hex(join))).unwrap();
            let run = || super::setfix::run(&db, &name, 0).unwrap();
            let report = match how {
                "walk" => super::setfix::with_join_classes(false, run),
                "class" => super::setfix::with_join_classes(true, run),
                _ => super::setfix::checking_join_classes(run),
            };
            assert!(report.ends_with(" 1"), "{shape} by {how}: {report}");
            let steps = super::setfix::steps(&db, &name).unwrap();
            let class_runs: u64 = super::setfix::class_runs(&db, &name).unwrap().iter().sum();
            super::setfix::close(&db, &name).unwrap();
            let order = (1..=*width).map(|i| i.to_string()).collect::<Vec<_>>().join(", ");
            let mut stmt = db.prepare(&format!("SELECT * FROM {rel} ORDER BY {order}")).unwrap();
            let rows: Vec<Vec<i64>> = stmt.query_map([], |r| (0..*width).map(|i| r.get::<_, i64>(i)).collect()).unwrap().map(Result::unwrap).collect();
            assert_eq!(class_runs > 0, how != "walk", "{shape} by {how}: its class ran {class_runs} times");
            runs.push((how, rows, steps));
        }
        let (_, rows, steps) = &runs[0];
        assert!(!rows.is_empty(), "{shape}: the walk makes rows");
        for (how, r, s) in &runs[1..] {
            assert!(r == rows, "{shape} by {how}: {} rows against the walk's {}", r.len(), rows.len());
            assert_eq!(s, steps, "{shape} by {how}: its counts");
        }
    }
}
