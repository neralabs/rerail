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
