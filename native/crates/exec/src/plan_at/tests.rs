use rerail_blocks::block::{Block, kind};
use rerail_blocks::relation::{RelationW, Spec};
use rerail_blocks::rows::RowsW;

use super::*;
use crate::rule::{Key, Of};

/// A relation of two columns in `block`, `n` rows: row `i` is `(i / 4, i % 4)`.
fn relation(block: &Block, n: u32) -> &Relation {
    let spec = Spec { widths: vec![8, 8], sort: None, indexes: Vec::new(), min_log: rerail_blocks::rows::MIN_LOG };
    let r = Relation::try_create(block, &spec, None).expect("a relation");
    assert!(r.rows.try_reserve(block, u64::from(n)));
    // SAFETY: its rows `0..n`, reserved above, written once here, nothing reading them yet.
    unsafe {
        r.rows.claim_reserved(n);
        for i in 0..n {
            r.rows.put(i, 0, i64::from(i / 4));
            r.rows.put(i, 1, i64::from(i % 4));
        }
    }
    r
}

fn block() -> Block {
    Block::anon(kind::FACTS, 16 << 20).with_free_list()
}

/// Rows recorded as one run in an order on `[0, 1]`: a key on column 0 lies in it, its next column 1; a key on both
/// columns, in either order, lies in it in the order's order; a key on column 1 alone does not lead it.
#[test]
fn rows_lie_in_their_recorded_order_led_by_the_key() {
    let b = block();
    let r = relation(&b, 64);
    assert_eq!(lies_on(r, &[0]), None, "no recorded order: none");
    // SAFETY: its descriptor is this test's alone.
    assert!(unsafe { r.try_set_known(&b, &[(0, 64, &[0, 1])]) });
    assert_eq!(lies_on(r, &[0]), Some(Lying { key: vec![0], next: Some(1), runs: 1 }));
    assert_eq!(lies_on(r, &[1, 0]), Some(Lying { key: vec![0, 1], next: None, runs: 1 }));
    assert_eq!(lies_on(r, &[1]), None);
    assert_eq!(lies_on(r, &[]), None);
}

/// Rows recorded as several runs of one order lie in it in that many runs (`Runs<KeyLed>`); runs of other orders, or
/// rows no range records, do not lie in one.
#[test]
fn several_recorded_runs_or_none() {
    let b = block();
    let r = relation(&b, 64);
    // SAFETY: its descriptor is this test's alone.
    assert!(unsafe { r.try_set_known(&b, &[(0, 32, &[0, 1]), (32, 64, &[0, 1])]) });
    assert_eq!(lies_on(r, &[0]), Some(Lying { key: vec![0], next: Some(1), runs: 2 }));

    let mixed = relation(&b, 64);
    // SAFETY: as above.
    assert!(unsafe { mixed.try_set_known(&b, &[(0, 32, &[0, 1]), (32, 64, &[0])]) });
    assert_eq!(lies_on(mixed, &[0]), Some(Lying { key: vec![0], next: None, runs: 2 }), "the next column, where every run has it");
    assert_eq!(lies_on(mixed, &[0, 1]), None);

    let gap = relation(&b, 64);
    // SAFETY: as above.
    assert!(unsafe { gap.try_set_known(&b, &[(0, 32, &[0, 1])]) });
    assert_eq!(lies_on(gap, &[0]), None, "rows 32.. lie in no recorded order");
}

/// A node-keyed index of every row on a column is a by-value read of it; a block hash index on a key's columns, in
/// their order, is a `Group` read.
#[test]
fn node_and_hash_indexes_found_on_their_columns() {
    let b = block();
    let r = relation(&b, 256);
    assert!(!by_value(r, 0) && !hash_index(r, &[0]));
    // SAFETY: its descriptor is this test's alone, its rows `0..256` written.
    unsafe {
        r.try_add_node_index(&b, 0, 256, true).expect("a node index on column 0");
        let room = r.try_reserve_index_buckets(&b, &[1, 0], 256, 256).expect("an index's room");
        r.build_index(&room);
        r.index_built(&room);
    }
    assert!(by_value(r, 0) && !by_value(r, 1));
    assert!(hash_index(r, &[1, 0]) && !hash_index(r, &[0, 1]) && !hash_index(r, &[0]));
}

/// The catalogue: a function's argument kinds, the text tests, the node reads; a kept text only for a device text
/// function of a slot's text and constants.
#[test]
fn the_catalogue_is_logic_cores() {
    assert_eq!(catalogue::signature("qname"), Some(vec![Of::Text, Of::Text]));
    assert_eq!(catalogue::signature("pkg_up"), Some(vec![Of::Text, Of::Number]));
    assert_eq!(catalogue::signature("no_such_function"), None);
    let tests = rerail_logic_core::code_rule_dsl::logic::strings::TESTS;
    assert!(tests.iter().all(|t| catalogue::test_op(t)) && !catalogue::test_op("qname"));
    let reads = rerail_logic_core::code_rule_dsl::facts::vtab::NODE_READS;
    assert!(reads.iter().all(|n| catalogue::node_read(n)) && !catalogue::node_read("qname"));
    assert_eq!(catalogue::kept("pkg_up", false, &[Key::Slot(0), Key::Const(1)]), None, "not the device's text function");
    assert_eq!(catalogue::kept("pkg_up", true, &[Key::Const(0), Key::Const(1)]), None, "no slot's text");
    assert_eq!(catalogue::kept("pkg_up", true, &[Key::Slot(0), Key::Slot(1)]), None, "an argument no constant");
}
