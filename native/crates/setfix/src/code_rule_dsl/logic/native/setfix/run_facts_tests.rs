//! The Class Executor plan, S4d6a: the run's records of its held relations (`plan_at::held`) state what setfix's held
//! relations state of themselves (`OverInputs`), read with no code of setfix's; a map's change files them again.

use std::sync::Arc;

use rerail_blocks::vector::Vector;
use rerail_exec::plan_at::held::Held;
use rerail_exec::spec::Source;

use super::{InRel, OverInputs, held_record, run_facts_differ};

/// `n` rows of two columns: `(id % 7, id)`.
fn rows(n: usize) -> Vector<i64> {
    (0..n as i64).flat_map(|id| [id % 7, id]).collect()
}

/// A derived relation of `n` rows `(id % 7, id)`, asked for an order on column 1 too, every `dead`th row killed
/// (none for 0), moved to the run as a component's close moves it: its kept orders in its block's directory.
fn moved(n: usize, dead: usize) -> Arc<InRel> {
    let mut rel = super::Rel::new("edge", b"ii", &[0, 1]);
    rel.want_planning(&[1]);
    for r in rows(n).as_chunks::<2>().0 {
        rel.push(r);
    }
    if dead > 0 {
        for id in (0..n as u32).step_by(dead) {
            if rel.kill_row(id) {
                rel.ndead += 1;
            }
        }
    }
    Arc::new(InRel::moved(rel))
}

/// `rows(n)` in two parts: half frozen, the rest another relation's appended after them.
fn two_parts(n: usize) -> Arc<InRel> {
    let mut held = crate::code_rule_dsl::facts::rows::Rows::frozen(2, rows(n / 2), n / 2);
    let mut rest = crate::code_rule_dsl::facts::rows::Rows::new(2);
    rest.extend_from_slice(&rows(n)[n..]);
    held.append_part(rest.parts().last().expect("its rows' part").clone());
    InRel::held(held.freeze(n), n, vec![b'i'; 2], Vector::new())
}

/// Each relation as setfix holds it, filed by its table (`Held::sync_derived`): its facts through the run's records
/// are its own, every one of them, for every key it may be read by.
#[test]
fn a_held_relations_facts_through_the_runs_records_are_its_own() {
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    let in_order = InRel::from_flat_in_order(rows(900), 900, vec![b'i'; 2], &[1]);
    let rels: Vec<(&str, Arc<InRel>)> = vec![("in_order", in_order), ("moved", moved(2000, 0)), ("dead", moved(1000, 5)), ("two_parts", two_parts(3000))];
    let mut map: rustc_hash::FxHashMap<String, Arc<InRel>> = Default::default();
    for (t, rel) in &rels {
        let _ = rel.name.set((*t).to_owned());
        map.insert((*t).to_owned(), Arc::clone(rel));
    }
    let held = Arc::new(Held::default());
    held.sync_derived(&map, held_record);
    let keys = vec![vec![0], vec![1], vec![0, 1], vec![1, 0]];
    for (t, rel) in &rels {
        let s = Source::Native((*t).to_owned());
        let over = OverInputs::of(vec![(s.clone(), &**rel)]);
        let differ = run_facts_differ(Arc::clone(&held), &over, &[(s, keys.clone())]);
        assert!(differ.is_empty(), "{t}: {differ:?}");
    }
    // The facts compared are there to compare.
    let rec = |t: &str| held.derived(t).expect("filed");
    assert!(!rec("moved").kept.is_empty(), "the moved relation's kept orders");
    assert!(rec("dead").ndead > 0, "the dead rows");
    assert_eq!(rec("two_parts").rows.parts().count(), 2, "two parts");
    assert!(!rec("in_order").lying.is_empty(), "its recorded order");
    // A single lying run ordered on a unique column (`in_order` on `[1]`) is measured as one row per key without
    // requiring a prior setfix `at_most_one` call, so `first_for` / `attr_of` remain fused lookups.
    let s_in_order = Source::Native("in_order".into());
    let over_in_order = OverInputs::of(vec![(s_in_order.clone(), &*rels[0].1)]);
    assert!(rerail_exec::plan_at::PlanAt::one_row(&over_in_order, &s_in_order, &[1]));
    assert!(!rerail_exec::plan_at::PlanAt::one_row(&over_in_order, &s_in_order, &[0]));
}

/// A relation replaced in the map is filed again, one dropped from it is dropped, and one the map holds unchanged
/// keeps its record.
#[test]
fn a_relation_replaced_or_dropped_is_filed_again_or_dropped() {
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    let held = Held::default();
    let mut map: rustc_hash::FxHashMap<String, Arc<InRel>> = Default::default();
    map.insert("a".into(), moved(100, 0));
    map.insert("b".into(), moved(200, 0));
    held.sync_derived(&map, held_record);
    let b = held.derived("b").expect("b filed");
    assert_eq!(held.derived("a").expect("a filed").n, 100);
    map.insert("a".into(), moved(300, 0));
    held.sync_derived(&map, held_record);
    assert_eq!(held.derived("a").expect("a filed again").n, 300);
    assert!(Arc::ptr_eq(&b, &held.derived("b").expect("b kept")), "b's record kept, not filed again");
    map.remove("b");
    held.sync_derived(&map, held_record);
    assert!(held.derived("b").is_none(), "b dropped");
}

/// A connection on a fresh database, the engine's functions registered, and its sources' modules.
fn connection() -> (rusqlite::Connection, crate::code_rule_dsl::facts::vtab::Modules) {
    let path = crate::code_rule_dsl::fixtures::temp();
    drop(crate::content_store::ContentStore::open(&path).unwrap());
    let db = rusqlite::Connection::open(path).unwrap();
    crate::code_rule_dsl::logic::native::register(&db).unwrap();
    (db, crate::code_rule_dsl::facts::vtab::Modules::default())
}

/// A base input's key: `SELECT <cols> FROM <sql>`.
fn key(base: bool, sql: &str, cols: &str, types: &str) -> rerail_exec::spec::InputKey {
    rerail_exec::spec::InputKey { base, sql: sql.into(), cols: cols.into(), types: types.into() }
}

/// Input `k` as setfix's open reads it (`input_of`), its texts interned in the run's atoms.
fn setfix_input(db: &rusqlite::Connection, k: &rerail_exec::spec::InputKey) -> Arc<InRel> {
    let shared = super::symbols(db).unwrap();
    let mut syms = super::Interner::for_loading(&shared);
    super::input_of(db, k, &mut syms).unwrap()
}

/// S4d6a2: a base input over a bound source is bound in place, the run's view of it; one its constants filter finds
/// its rows on first ask. Setfix's relation for it reads the record's view.
#[test]
fn an_input_over_a_bound_source_is_read_in_place_and_filtered() {
    use crate::code_rule_dsl::facts::vtab::Scoped as _;
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    let (db, modules) = connection();
    let src = crate::code_rule_dsl::logic::native::component::columns_source(vec!["c0".into(), "c1".into()], vec![Some(rerail_blocks::vector![1, 2, 1, 3]), Some(rerail_blocks::vector![10, 20, 30, 40])], rerail_blocks::order::Order::on(0, &[]));
    modules.bind(&db, "e", src).unwrap();
    let held = Held::of(db.db().data());
    let no_text = &mut |x: &str| -> i64 { panic!("no text to intern: {x}") };
    let whole = held.bind(Some(db.db()), &Source::Input(key(true, "main.e", "c0,c1", "ii")), no_text).unwrap();
    let v = whole.view.as_ref().expect("read in place");
    assert!(v.whole() && v.len() == 4 && whole.len() == 4);
    let k = key(true, "main.e WHERE c0 = 1", "c1", "i");
    let one = held.bind(Some(db.db()), &Source::Input(k.clone()), no_text).unwrap();
    let v = one.view.as_ref().expect("read in place");
    assert_eq!((v.eqs.as_slice(), v.cols.as_slice()), (&[(0, 1)][..], &[1][..]));
    assert_eq!(v.ids(), Some(&[0u32, 2][..]), "its rows found on first ask");
    let rel = setfix_input(&db, &k);
    assert!(Arc::ptr_eq(rel.view.as_ref().expect("a view").held(), v), "setfix's relation reads the record's view");
    assert!(Arc::ptr_eq(&held.input(&k).expect("filed"), &one), "and files it back");
}

/// S4d6a2: an input bound whole over a held relation's source (an export the chunks handed on) is that relation's
/// rows, its record; two names of the same rows are one relation.
#[test]
fn a_held_relation_under_another_name_is_its_rows() {
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    let (db, modules) = connection();
    let rel = moved(500, 0);
    modules.bind(&db, "x", super::Derived::source(Arc::clone(&rel), None)).unwrap();
    modules.bind(&db, "y", super::Derived::source(Arc::clone(&rel), None)).unwrap();
    let (kx, ky) = (key(true, "main.x", "c0,c1", "ii"), key(true, "main.y", "c0,c1", "ii"));
    let (x, y) = (setfix_input(&db, &kx), setfix_input(&db, &ky));
    assert!(x.view.is_none(), "its rows bound where they lie, not a view");
    assert!(Arc::ptr_eq(&x, &y), "one relation for one set of rows");
    use crate::code_rule_dsl::facts::vtab::Scoped as _;
    let rec = Held::of(db.db().data()).input(&kx).expect("filed");
    assert!(rec.from.is_some() && rec.n == 500 && rec.name.as_deref() == Some("main.x"));
    let parts = |r: &crate::code_rule_dsl::facts::rows::Rows| r.parts().map(|p| std::ptr::from_ref(p.rel()) as usize).collect::<Vec<_>>();
    assert_eq!(parts(&rec.rows), parts(&rel.rows), "the held relation's rows, shared");
}

/// S4d6a2: an input the run loads by SQL, from a table in no order: written in order on every column, its texts
/// interned as the run's atoms, its record's order the whole of its rows.
#[test]
fn a_load_in_no_order_is_written_in_order_its_texts_interned() {
    use crate::code_rule_dsl::facts::vtab::Scoped as _;
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    let (db, _modules) = connection();
    db.execute_batch("CREATE TABLE t(a INTEGER, b TEXT); INSERT INTO t VALUES (3, 'x'), (1, 'y'), (2, 'x');").unwrap();
    let held = Held::of(db.db().data());
    let atom = &mut |x: &str| -> i64 { if x == "x" { 7 } else { 8 } };
    let rec = held.bind(Some(db.db()), &Source::Input(key(false, "main.t", "a, b", "is")), atom).unwrap();
    assert!(rec.view.is_none() && rec.n == 3);
    let rows: Vec<Vec<i64>> = (0..3).map(|r| rec.rows.row(r, 2).to_vec()).collect();
    assert_eq!(rows, vec![vec![1, 8], vec![2, 7], vec![3, 7]]);
    assert_eq!(rec.lying, vec![(0, 3, vec![0, 1])]);
    assert_eq!(rec.name.as_deref(), Some("main.t"), "a derived load is named");
}

/// S4d6a2: a native relation's versions, made by the run from its record's start, state what setfix's own versions
/// state (`version_view`), fact by fact; `Minus` and `Plus` hold the rows gone and added since.
#[test]
fn a_held_relations_versions_from_its_start_are_setfixs() {
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    // A twentieth of its rows dead: `Rel::based` starts from none with more than an eighth.
    let old = moved(300, 20);
    let mut rel = super::Rel::based("edge", b"ii", &old, None).expect("based on the old relation");
    for id in (1..300u32).step_by(11) {
        if rel.kill_row(id) {
            rel.ndead += 1;
        }
    }
    for r in rows(400).as_chunks::<2>().0[300..].iter() {
        rel.push(r);
    }
    let now = Arc::new(InRel::moved(rel));
    let mut map: rustc_hash::FxHashMap<String, Arc<InRel>> = Default::default();
    map.insert("edge".into(), Arc::clone(&now));
    let held = Arc::new(Held::default());
    held.sync_derived(&map, held_record);
    for (ver, mine) in [(rerail_exec::spec::Ver::Old, super::Ver::Old), (rerail_exec::spec::Ver::Minus, super::Ver::Minus), (rerail_exec::spec::Ver::Plus, super::Ver::Plus)] {
        let s = Source::Version("edge".into(), ver);
        let theirs = now.version_view(mine).expect("a version");
        let over = OverInputs::of(vec![(s.clone(), &*theirs)]);
        let differ = run_facts_differ(Arc::clone(&held), &over, &[(s.clone(), vec![vec![0], vec![1], vec![0, 1]])]);
        assert!(differ.is_empty(), "{ver:?}: {differ:?}");
        let rec = held.version("edge", ver).unwrap();
        if let Some(ids) = now.version_ids(mine) {
            assert_eq!(rec.view.as_ref().expect("a view of its rows").ids(), Some(ids.as_slice()), "{ver:?}");
            assert!(!ids.is_empty(), "{ver:?}: rows to compare");
        }
        assert!(Arc::ptr_eq(&rec, &held.version("edge", ver).unwrap()), "made once");
    }
}
