use rerail_blocks::block::{Block, kind};
use rerail_blocks::relation::{RelationW, Spec};
use rerail_blocks::rows::RowsW;

use super::*;
use crate::rule::{Key, Of};

/// A relation of two columns in `block`, `n` rows: row `i` is `(i / 4, i % 4)`.
fn relation(block: &Block, n: u32) -> &Relation {
    let spec = Spec { widths: vec![8, 8], sort: None, indexes: Vec::new(), min_log: rerail_blocks::rows::MIN_LOG };
    let r = Relation::try_create(block, &spec, None).expect("a relation");
    if n == 0 {
        return r;
    }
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
    assert_eq!(lies_on(&[Part::whole(r)], &[0]), None, "no recorded order: none");
    // SAFETY: its descriptor is this test's alone.
    assert!(unsafe { r.try_set_known(&b, &[(0, 64, &[0, 1])]) });
    assert_eq!(lies_on(&[Part::whole(r)], &[0]), Some(Lying { key: vec![0], next: Some(1), runs: 1 }));
    assert_eq!(lies_on(&[Part::whole(r)], &[1, 0]), Some(Lying { key: vec![0, 1], next: None, runs: 1 }));
    assert_eq!(lies_on(&[Part::whole(r)], &[1]), None);
    assert_eq!(lies_on(&[Part::whole(r)], &[]), None);
}

/// Rows recorded as several runs of one order lie in it in that many runs (`Runs<KeyLed>`); runs of other orders, or
/// rows no range records, do not lie in one.
#[test]
fn several_recorded_runs_or_none() {
    let b = block();
    let r = relation(&b, 64);
    // SAFETY: its descriptor is this test's alone.
    assert!(unsafe { r.try_set_known(&b, &[(0, 32, &[0, 1]), (32, 64, &[0, 1])]) });
    assert_eq!(lies_on(&[Part::whole(r)], &[0]), Some(Lying { key: vec![0], next: Some(1), runs: 2 }));

    let mixed = relation(&b, 64);
    // SAFETY: as above.
    assert!(unsafe { mixed.try_set_known(&b, &[(0, 32, &[0, 1]), (32, 64, &[0])]) });
    assert_eq!(lies_on(&[Part::whole(mixed)], &[0]), Some(Lying { key: vec![0], next: None, runs: 2 }), "the next column, where every run has it");
    assert_eq!(lies_on(&[Part::whole(mixed)], &[0, 1]), None);

    let gap = relation(&b, 64);
    // SAFETY: as above.
    assert!(unsafe { gap.try_set_known(&b, &[(0, 32, &[0, 1])]) });
    assert_eq!(lies_on(&[Part::whole(gap)], &[0]), None, "rows 32.. lie in no recorded order");
}

/// A relation's rows in several parts lie on a key where each part's do, its recorded ranges cut to its rows: the
/// runs every part's. A part a range of its relation reads only the ranges within it.
#[test]
fn rows_in_parts_lie_part_by_part() {
    let b = block();
    let r = relation(&b, 64);
    // SAFETY: its descriptor is this test's alone.
    assert!(unsafe { r.try_set_known(&b, &[(0, 32, &[0, 1])]) });
    assert_eq!(lies_on(&[Part::whole(r)], &[0]), None, "rows 32.. lie in no recorded order");
    let head = Part { rel: r, skip: 0, len: 32 };
    assert_eq!(lies_on(&[head], &[0]), Some(Lying { key: vec![0], next: Some(1), runs: 1 }), "the part's rows 0..32 do");
    assert_eq!(lies_on(&[Part { rel: r, skip: 8, len: 16 }], &[0]), Some(Lying { key: vec![0], next: Some(1), runs: 1 }), "a range within the recorded one");
    assert_eq!(lies_on(&[Part { rel: r, skip: 16, len: 32 }], &[0]), None, "a range past it");

    let other = relation(&b, 16);
    // SAFETY: as above.
    assert!(unsafe { other.try_set_known(&b, &[(0, 16, &[0])]) });
    let empty = relation(&b, 0);
    assert_eq!(lies_on(&[head, Part::whole(empty), Part::whole(other)], &[0]), Some(Lying { key: vec![0], next: None, runs: 2 }), "a run a part, an empty part none; its next column not in every run");
    assert_eq!(lies_on(&[Part::whole(empty)], &[0]), None, "no rows");
}

/// A node-keyed index of every row on a column is a by-value read of it; a block hash index on a key's columns, in
/// their order, is a `Group` read.
#[test]
fn node_and_hash_indexes_found_on_their_columns() {
    let b = block();
    let r = relation(&b, 256);
    assert!(!by_value(&[Part::whole(r)], 0) && !hash_index(&[Part::whole(r)], &[0]));
    // SAFETY: its descriptor is this test's alone, its rows `0..256` written.
    unsafe {
        r.try_add_node_index(&b, 0, 256, true).expect("a node index on column 0");
        let room = r.try_reserve_index_buckets(&b, &[1, 0], 256, 256).expect("an index's room");
        r.build_index(&room);
        r.index_built(&room);
    }
    assert!(by_value(&[Part::whole(r)], 0) && !by_value(&[Part::whole(r)], 1));
    assert!(hash_index(&[Part::whole(r)], &[1, 0]) && !hash_index(&[Part::whole(r)], &[0, 1]) && !hash_index(&[Part::whole(r)], &[0]));
    let bare = relation(&b, 8);
    assert!(!by_value(&[Part::whole(r), Part::whole(bare)], 0) && !hash_index(&[Part::whole(r), Part::whole(bare)], &[1, 0]), "every part's, or none");
    assert!(!by_value(&[], 0) && !hash_index(&[], &[1, 0]), "no rows, no index");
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

/// A run of native relations by name (`r:`), each in parts, each part a relation in a block of its own kept for the
/// test, and its symbols.
struct Run {
    rels: Vec<(Source, Vec<&'static Relation>)>,
    atoms: Vec<String>,
}

impl Run {
    /// Native relations `named`, each in parts of their rows counts.
    fn of(named: &[(&str, &[u32])]) -> Run {
        let rels = named.iter().map(|&(name, parts)| {
            let parts = parts.iter().map(|&n| relation(Box::leak(Box::new(block())), n)).collect();
            (Source::Native(name.to_owned()), parts)
        }).collect();
        Run { rels, atoms: Vec::new() }
    }
}

impl PlanAt for Run {
    fn relation(&self, s: &Source) -> Option<Vec<Part<'_>>> {
        self.rels.iter().find(|(x, _)| x == s).map(|(_, r)| r.iter().map(|&r| Part::whole(r)).collect())
    }
    fn view(&self, _: &Source) -> bool {
        false
    }
    fn atom(&mut self, x: &str) -> i64 {
        let at = self.atoms.iter().position(|a| a == x).unwrap_or_else(|| {
            self.atoms.push(x.to_owned());
            self.atoms.len() - 1
        });
        at as i64 + 1
    }
    fn text(&self, c: i64) -> String {
        self.atoms[c as usize - 1].clone()
    }
    fn recorded(&self, _: &str, _: usize, _: &[usize]) -> Option<Seen> {
        None
    }
    fn device_fn(&self, _: &str) -> Option<DeviceFn> {
        None
    }
    fn device_text(&self, _: &str) -> bool {
        false
    }
}

/// `text`'s spec compiled over `run` (`Compiling`): its steps and items dropped, or why not.
fn compiled(run: &mut Run, text: &str) -> Result<crate::rule::compile::Compiled, String> {
    let join = crate::spec::JoinSpec::parse(text).expect("a join's text").encode();
    match crate::rule::compile::compile(&join, &mut Compiling { at: run }, &[], None) {
        Ok(c) => Ok(c),
        Err(crate::rule::compile::Refused::Spec(m)) => Err(format!("spec: {m}")),
        Err(crate::rule::compile::Refused::Input(m)) => Err(format!("input: {m}")),
    }
}

/// `edge` and `gone` as a spec names them (`r:` and the name's hex).
const EDGE: &str = "r:65646765";
const GONE: &str = "r:676f6e65";

/// A join over the run's relations (each in parts): each atom an input bound where its item is, its keys in item order, a symbol
/// interned as the run interns it; an anti-join of a relation the run holds with no rows is dropped.
#[test]
fn a_spec_compiles_over_the_run() {
    let mut run = Run::of(&[("edge", &[8, 4]), ("gone", &[0, 0])]);
    let c = compiled(&mut run, &format!("pos {EDGE} v0 v1\npos {EDGE} v1 v0\nneg {GONE} v0\nhead v0 v1")).expect("its steps");
    assert_eq!(c.dropped, vec![2], "the anti-join of `gone`, held with no rows in either part");
    assert_eq!(c.steps.len(), 2);
    let crate::rule::Step::Atom { keys, .. } = &c.steps[1] else { panic!("an atom") };
    assert_eq!(keys, &vec![(0, Key::Slot(1)), (1, Key::Slot(0))], "its keys in item order");
    let c = compiled(&mut run, &format!("pos {EDGE} x:61 v1\nhead v1")).expect("its steps");
    let crate::rule::Step::Atom { keys, .. } = &c.steps[0] else { panic!("an atom") };
    assert_eq!(keys, &vec![(0, Key::Const(1))], "`a`, the run's first symbol");
    assert_eq!(run.text(1), "a");
}

/// An input the run holds no relation of refuses the spec, naming it.
#[test]
fn an_input_the_run_lacks_refuses() {
    let mut run = Run::of(&[("edge", &[8])]);
    let why = compiled(&mut run, &format!("pos {EDGE} v0 v1\npos {GONE} v1\nhead v0")).err().expect("refused");
    assert!(why.starts_with("input: no relation of Native(\"gone\")"), "{why}");
}
