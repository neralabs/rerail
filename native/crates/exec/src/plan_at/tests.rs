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
/// test, and its symbols; its views, the keys its record holds one row a value, and its switches.
struct Run {
    rels: Vec<(Source, Vec<&'static Relation>)>,
    atoms: Vec<String>,
    views: Vec<(Source, ViewAt)>,
    ones: Vec<(Source, Vec<usize>)>,
    sw: Switches,
    kept: Vec<(Source, KeptOrder)>,
    sketches: Vec<(Source, usize, ColumnSketch)>,
    dead: Vec<Source>,
    base: Vec<Source>,
}

impl Run {
    /// Native relations `named`, each in parts of their rows counts.
    fn of(named: &[(&str, &[u32])]) -> Run {
        let rels = named.iter().map(|&(name, parts)| {
            let parts = parts.iter().map(|&n| relation(Box::leak(Box::new(block())), n)).collect();
            (Source::Native(name.to_owned()), parts)
        }).collect();
        Run { rels, atoms: Vec::new(), views: Vec::new(), ones: Vec::new(), sw: Switches { row_programs: true, view_tests: true, keyed: true, latest: true, by_value: false }, kept: Vec::new(), sketches: Vec::new(), dead: Vec::new(), base: Vec::new() }
    }
}

impl PlanAt for Run {
    fn relation(&self, s: &Source) -> Option<Vec<Part<'_>>> {
        self.rels.iter().find(|(x, _)| x == s).map(|(_, r)| r.iter().map(|&r| Part::whole(r)).collect())
    }
    fn view(&self, s: &Source) -> Option<ViewAt> {
        self.views.iter().find(|(x, _)| x == s).map(|(_, v)| v.clone())
    }
    /// A view's rows lie as 7 in one run on its first column; a relation's, as its parts' blocks record them.
    fn lying(&self, s: &Source) -> Option<crate::orders::Lying> {
        match self.view(s) {
            Some(_) => Some(crate::orders::Lying { runs: vec![(0, 7, vec![0])], len: 7 }),
            None => self.relation(s).map(|parts| lying_of(&parts)),
        }
    }
    fn dead(&self, s: &Source) -> bool {
        self.dead.contains(s)
    }
    fn sketch(&self, s: &Source, c: usize) -> Option<ColumnSketch> {
        self.sketches.iter().find(|(x, at, _)| x == s && *at == c).map(|&(_, _, k)| k)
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
    fn is_text(&self, c: i64, x: &str) -> bool {
        self.atoms.iter().position(|a| a == x).is_some_and(|at| at as i64 + 1 == c)
    }
    fn one_row(&self, s: &Source, cols: &[usize]) -> bool {
        self.ones.iter().any(|(x, k)| x == s && k.iter().all(|c| cols.contains(c)))
    }
    /// A native relation by its name, two columns wide (`relation`'s); a view of its columns; a base input where
    /// named so.
    fn input(&self, s: &Source) -> Option<InputAt> {
        let name = match s {
            Source::Native(t) => Some(t.clone()),
            _ => None,
        };
        let k = match self.view(s) {
            Some(v) => v.cols.len(),
            None => self.relation(s).map(|_| 2)?,
        };
        Some(InputAt { name, k, base: self.base.contains(s) })
    }
    fn read_facts(&self, _: &Source, _: &[usize]) -> Option<ReadFacts> {
        None
    }
    fn kept(&self, s: &Source) -> Vec<KeptOrder> {
        self.kept.iter().filter(|(x, _)| x == s).map(|(_, o)| o.clone()).collect()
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
    fn switches(&self) -> Switches {
        self.sw
    }
}

/// `text`'s spec compiled over `run` (`Compiling`): its steps and items dropped, or why not.
fn compiled(run: &mut Run, text: &str) -> Result<crate::rule::compile::Compiled, String> {
    let join = crate::spec::JoinSpec::parse(text).expect("a join's text").encode();
    match crate::rule::compile::compile(&join, &mut Compiling::new(run), &[], None) {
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

/// `text`'s spec compiled and analysed over `run`.
fn analysed_over(run: &mut Run, text: &str) -> Analysed {
    let join = crate::spec::JoinSpec::parse(text).expect("a join's text").encode();
    let mut facts = Compiling::new(run);
    let Ok(c) = crate::rule::compile::compile(&join, &mut facts, &[], None) else { panic!("its steps") };
    let srcs = facts.srcs;
    super::analysed(&c.steps, &c.out, &c.multi, &srcs, run)
}

/// A source of nodes (`n`, `p`, `c`): read by its own id in `n`, one row a value of `n`, one row a parent and place.
struct Nodes;

impl vtab::Source for Nodes {
    fn columns(&self) -> Vec<String> {
        vec!["n".into(), "p".into(), "c".into()]
    }
    fn len(&self) -> usize {
        0
    }
    fn estimated_matches(&self, _: usize, _: bool) -> usize {
        0
    }
    fn indexed(&self, _: usize) -> bool {
        false
    }
    fn lookup(&self, _: usize, _: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> {
        None
    }
    fn value(&self, _: usize, _: usize) -> i64 {
        0
    }
    fn laid(&self) -> rerail_blocks::order::Laid {
        rerail_blocks::order::Laid::no_rows()
    }
    fn read_own_batch(&self, column: usize, _: &[i64], _: &[usize], _: &mut [i64], _: &mut [u8], _: &mut vtab::ProbeCursor) -> bool {
        column == 0
    }
    fn keys_rows(&self, column: usize) -> bool {
        column == 0
    }
    fn names_one_row(&self, keyed: &[(usize, Option<i64>)]) -> vtab::OneRow {
        let has = |c: usize, constant: bool| keyed.iter().any(|&(x, v)| x == c && (!constant || v.is_some()));
        if has(1, false) && has(2, true) { vtab::OneRow::Shape } else { vtab::OneRow::No }
    }
}

/// A view's facts are its source's, through its columns: its own read and one row a value by `n`, one row by a parent
/// and a place its constant holds; whole with no constants or id list, a batch's read while its columns fit one.
#[test]
fn a_views_facts_are_its_sources() {
    let v = ViewAt { src: Arc::new(Nodes), cols: vec![0, 1], eqs: Vec::new(), ids: false, dead: false, keyed: None };
    assert!(v.whole() && v.own_batch() && v.reads_own(0) && !v.reads_own(1) && v.keys_rows(0) && !v.keys_rows(1));
    assert!(!v.names_one_row(&[(1, Key::Slot(0))]), "a parent alone");
    let placed = ViewAt { eqs: vec![(2, 0)], ..v.clone() };
    assert!(placed.names_one_row(&[(1, Key::Slot(0))]) && !placed.whole() && placed.own_batch(), "a parent, its place a constant");
    let picked = ViewAt { ids: true, ..v.clone() };
    assert!(!picked.whole() && !picked.read_by_own() && !picked.own_batch(), "an id list chooses its rows");
    let wide = ViewAt { cols: vec![0; READ + 1], ..v };
    assert!(!wide.own_batch(), "more columns than a batch reads");
}

/// A view's atom keyed by its own-read column is a lookup; a derived input's key is one row a value, and its atom a
/// lookup, where the run's record says so (`PlanAt::one_row`), and not where it holds none.
#[test]
fn single_rows_from_the_runs_record() {
    let text = format!("pos {EDGE} v0 v1\npos {GONE} v1 v2\nhead v0 v2");
    let mut run = Run::of(&[("edge", &[8]), ("gone", &[8])]);
    let a = analysed_over(&mut run, &text);
    assert_eq!((a.one[1], a.lookups[1]), (false, false), "no record: many");
    run.ones.push((Source::Native("gone".into()), vec![0]));
    let a = analysed_over(&mut run, &text);
    assert_eq!((a.one[1], a.lookups[1]), (true, true), "recorded: one row, a lookup");

    let mut run = Run::of(&[("edge", &[8])]);
    run.views.push((Source::Native("gone".into()), ViewAt { src: Arc::new(Nodes), cols: vec![0, 1], eqs: Vec::new(), ids: false, dead: false, keyed: None }));
    let a = analysed_over(&mut run, &text);
    assert!(a.one[1] && a.lookups[1], "a view read by its own id");
}

/// A ranged read of a derived input reads its key's order then the range's column where its open makes an order its
/// key leads (`read_at`): with no read recorded, rows in several parts; not rows in one part (a block hash index made
/// at its first probe). No range where its key names one row.
#[test]
fn a_ranged_read_in_its_keys_order() {
    let text = format!("pos {EDGE} v0 v1\npos {GONE} v0 v2\nlt v1 v2\nhead v0 v2");
    let mut run = Run::of(&[("edge", &[8]), ("gone", &[8, 4])]);
    let a = analysed_over(&mut run, &text);
    assert_eq!(a.ranges[1].map(|r| r.col), Some(1));
    assert_eq!(a.ordered, vec![(1, 1)], "its key then column 1");
    let mut one = Run::of(&[("edge", &[8]), ("gone", &[8])]);
    assert_eq!(analysed_over(&mut one, &text).ordered, Vec::new(), "a hash index: no order");
    run.ones.push((Source::Native("gone".into()), vec![0]));
    let a = analysed_over(&mut run, &text);
    assert_eq!(a.ranges[1], None, "one row: nothing to range");
}

/// A keyed read as its open makes it, in setfix's order: a block hash index on the key; a kept order answering it; a
/// view's row a key by its keyed column, else its source's lookup; its rows in place; with no record, a block hash
/// index over one part, an order over several, read by value for a one-column key where the run does so.
#[test]
fn a_reads_form_as_its_open_makes_it() {
    use crate::orders::Listing;
    let gone = Source::Native("gone".into());
    let mut run = Run::of(&[("gone", &[64])]);
    let r = |run: &Run, cols: &[usize], then| read_at(run, &gone, cols, then).map(|r| (r.form, r.listing));
    assert_eq!(r(&run, &[0], None), Some((ReadForm::Hash, Listing::Rows)), "no record, one part");
    let hashed = read_at(&run, &gone, &[0], None).expect("its read");
    assert!(hashed.asked && hashed.planned.is_none(), "a derived input's read no earlier form takes asks the planner");
    run.base.push(gone.clone());
    assert!(!read_at(&run, &gone, &[0], None).expect("its read").asked, "a base input's read asks no planner");
    run.base.clear();
    assert_eq!(r(&run, &[], None), None, "no key");
    run.kept.push((gone.clone(), KeptOrder { cols: vec![1, 0], hashed: 0, runs: 3, rows: 64 }));
    assert_eq!(r(&run, &[1], None), Some((ReadForm::Kept(0), Listing::Led { cols: vec![0], runs: 3, past: false })));
    assert_eq!(r(&run, &[0], None).map(|x| x.0), Some(ReadForm::Hash), "a kept order not led by the key");
    run.kept.push((gone.clone(), KeptOrder { cols: vec![9, 0, 1], hashed: 1, runs: 1, rows: 64 }));
    assert_eq!(r(&run, &[0], None).map(|x| x.0), Some(ReadForm::Hash), "a hash-led one whose hashed column the key lacks");
    // Rows recorded in an order on [0, 1]: in place, led by the range's column after the key; by value with none.
    let b: &'static Block = Box::leak(Box::new(block()));
    let placed_rel = relation(b, 64);
    // SAFETY: its descriptor is this test's alone.
    assert!(unsafe { placed_rel.try_set_known(b, &[(0, 64, &[0, 1])]) });
    let mut placed = Run::of(&[]);
    placed.rels.push((gone.clone(), vec![placed_rel]));
    assert_eq!(r(&placed, &[0], Some(1)), Some((ReadForm::InPlace, Listing::Led { cols: vec![1], runs: 1, past: false })));
    let inplace = read_at(&placed, &gone, &[0], Some(1)).expect("its read");
    assert_eq!((inplace.key, inplace.asked), (vec![0], false), "in place: its order's key, the planner not asked");
    placed.sw.by_value = true;
    assert_eq!(r(&placed, &[0], None).map(|x| x.0), Some(ReadForm::InPlace), "no node index built: no read by value");
    // SAFETY: its descriptor is this test's alone, its rows `0..64` written.
    unsafe { placed_rel.try_add_node_index(b, 0, 64, true).expect("a node index on column 0") };
    assert_eq!(read_at(&placed, &gone, &[0], None).map(|r| (r.form, r.by_value, r.listing)), Some((ReadForm::InPlace, true, Listing::Rows)), "by value over its order in place");
    placed.dead.push(gone.clone());
    assert_eq!(r(&placed, &[0], None).map(|x| x.0), Some(ReadForm::InPlace), "dead rows: no read by value");
    placed.dead.clear();
    // A block hash index on the key, in its block, first.
    // SAFETY: its descriptor is this test's alone, its rows `0..64` written.
    unsafe {
        let room = placed_rel.try_reserve_index_buckets(b, &[0], 64, 64).expect("an index's room");
        placed_rel.build_index(&room);
        placed_rel.index_built(&room);
    }
    assert_eq!(r(&placed, &[0], None), Some((ReadForm::Block, Listing::Rows)));
    let mut two = Run::of(&[("gone", &[8, 4])]);
    assert_eq!(r(&two, &[0], Some(1)), Some((ReadForm::Order, Listing::Led { cols: vec![1], runs: 1, past: false })), "rows in two parts: an order made");
    two.sw.by_value = true;
    assert_eq!(r(&two, &[0], None).map(|x| x.0), Some(ReadForm::Order), "by value only over one part");
    run.views.push((Source::Native("seen".into()), ViewAt { src: Arc::new(Nodes), cols: vec![0, 1], eqs: Vec::new(), ids: false, dead: false, keyed: Some(0) }));
    let seen = Source::Native("seen".into());
    assert_eq!(read_at(&run, &seen, &[0, 1], None).map(|r| r.listing), Some(Listing::One), "its keyed column");
    let viewed = read_at(&run, &seen, &[1], None).expect("a view's read");
    assert_eq!((viewed.form, viewed.listing), (ReadForm::View, Listing::Rows));
    assert_eq!(viewed.lying, run.lying(&seen).expect("its lying"), "a view's rows lie as the run reads them through it");
}

/// A key of several columns over a kept order grouping the rows by one of them, whose probe gives few candidates (its
/// values' mean rows and the mean a probe meets both at most 8): that order, led by its columns past the key's; a
/// skewed column, or a key of one column, is no lead.
#[test]
fn a_key_led_by_a_selective_kept_order() {
    use crate::orders::Listing;
    let gone = Source::Native("gone".into());
    let mut run = Run::of(&[("gone", &[64])]);
    let r = |run: &Run, cols: &[usize]| read_at(run, &gone, cols, None).map(|r| (r.form, r.listing));
    run.kept.push((gone.clone(), KeptOrder { cols: vec![0], hashed: 0, runs: 2, rows: 64 }));
    assert_eq!(r(&run, &[0, 1]).map(|x| x.0), Some(ReadForm::Hash), "unmeasured: no lead");
    // Column 0: 16 values of 4 rows each.
    run.sketches.push((gone.clone(), 0, ColumnSketch { ndv: 16, sq: 16 * 16 }));
    assert_eq!(r(&run, &[0, 1]), Some((ReadForm::KeptLead(0, 0), Listing::Led { cols: vec![], runs: 2, past: false })));
    assert_eq!(r(&run, &[0]).map(|x| x.0), Some(ReadForm::Kept(0)), "a key it answers");
    // Skewed: probes falling as the rows do meet 40 rows.
    run.sketches[0].2 = ColumnSketch { ndv: 16, sq: 40 * 64 };
    assert_eq!(r(&run, &[0, 1]).map(|x| x.0), Some(ReadForm::Hash));
    run.sketches[0].2 = ColumnSketch { ndv: 16, sq: 16 * 16 };
    run.kept[0].1.rows = 32;
    assert_eq!(r(&run, &[0, 1]).map(|x| x.0), Some(ReadForm::Hash), "an order holding some rows only");
}

/// A split whose second part a later test requires to hold no "." is at the last ".", the run's "." symbol; a test of
/// a constant the run holds no "." for leaves it.
#[test]
fn a_last_split_by_the_runs_dot() {
    let steps = |dot: i64| vec![
        Step::Split { whole: Key::Slot(0), a: Some(1), b: Some(2), ka: Key::Slot(1), kb: Key::Slot(2), last: false },
        Step::Test { op: "contains".into(), s: Key::Slot(2), p: Key::Const(dot), matcher: false, test: None, want: false },
    ];
    let mut run = Run::of(&[]);
    let dot = run.atom(".");
    let other = run.atom("x");
    let a = super::analysed(&steps(dot), &[Term::Slot(0), Term::Slot(1)], &[], &[], &run);
    assert!(matches!(a.steps[0], Step::Split { last: true, .. }) && matches!(a.steps[1], Step::Unused { .. }));
    let a = super::analysed(&steps(other), &[Term::Slot(0), Term::Slot(1)], &[], &[], &run);
    assert!(matches!(a.steps[0], Step::Split { last: false, .. }) && matches!(a.steps[1], Step::Test { .. }));
}

/// A class's limits as setfix's (`SLOTS`, `STEPS_MOST`, `WITNESS_PROBES`, `STAGE_KEYS`, `STAGE_TESTS`).
const LIMITS: Limits = Limits { slots: 24, steps: 32, witness_probes: 3, stage_keys: 8, stage_tests: 8 };

/// `text`'s spec compiled, analysed and chained over `run`.
fn chained_over(run: &mut Run, text: &str) -> Result<crate::rule::Chain<Box<Fused>>, crate::rule::Refused> {
    let join = crate::spec::JoinSpec::parse(text).expect("a join's text").encode();
    let mut facts = Compiling::new(run);
    let Ok(c) = crate::rule::compile::compile(&join, &mut facts, &[], None) else { panic!("its steps") };
    let srcs = facts.srcs;
    let a = super::analysed(&c.steps, &c.out, &c.multi, &srcs, run);
    super::chained(&a, &c.out, c.nslots, &srcs, run, LIMITS)
}

/// A probe of an input with the filter after it fused: its part spans both steps, its program the filter's. Past the
/// tail, it is the cut's semi-join.
#[test]
fn a_probe_with_its_filter_fused() {
    use crate::rule::Kind;
    let mut run = Run::of(&[("edge", &[8]), ("gone", &[8, 4])]);
    let Ok(c) = chained_over(&mut run, &format!("pos {EDGE} v0 v1\npos {GONE} v1 v2\nne v2 v0\nhead v0 v2")) else { panic!("a chain") };
    assert_eq!(c.kinds, Some(vec![Kind::Scan, Kind::Probe]));
    assert_eq!(c.steps, vec![(0, 1), (1, 2)], "the probe and its filter");
    assert_eq!(c.fused[1].as_ref().map(|f| f.steps), Some(1));
    let Ok(c) = chained_over(&mut run, &format!("pos {EDGE} v0 v1\npos {GONE} v1 v2\nne v2 v0\nhead v0")) else { panic!("a chain") };
    assert_eq!((c.kinds, c.cut), (Some(vec![Kind::Scan, Kind::Probe]), Some(vec![Kind::Scan, Kind::Semi])), "past the tail, a semi-join whose match passes the filter");
}

/// A CPU class reads no view in place: a view's atom is a plain part. A view with dead rows is read by no part.
#[test]
fn a_views_atom_a_plain_part() {
    use crate::rule::Kind;
    let text = format!("pos {EDGE} v0 v1\npos {GONE} v1 v2\nhead v0 v2");
    let mut run = Run::of(&[("edge", &[8])]);
    let v = ViewAt { src: Arc::new(Nodes), cols: vec![0, 1], eqs: Vec::new(), ids: false, dead: false, keyed: None };
    run.views.push((Source::Native("gone".into()), v.clone()));
    let Ok(c) = chained_over(&mut run, &text) else { panic!("a chain") };
    assert_eq!(c.kinds, Some(vec![Kind::Scan, Kind::Probe]), "no view part");
    run.views[0].1 = ViewAt { dead: true, ..v };
    let r = chained_over(&mut run, &text).err().expect("refused");
    assert_eq!((r.why, r.at), ("a view with dead rows", Some(1)));
}

/// A least of an input's column by a group, then a join of the same input back at it by the group's key and the
/// least: no part reads it (the walk binds its rows from the group's). Another input's join, or the switch off: it does.
#[test]
fn a_least_joined_back_at_its_extreme() {
    use rerail_logic_core::code_rule_dsl::logic::analysis::scalars::Kind as ScalarKind;
    let run = |latest: bool| {
        let mut r = Run::of(&[("edge", &[8]), ("gone", &[8])]);
        r.sw.latest = latest;
        r
    };
    let steps = vec![
        Step::Atom { src: Src::In(0), neg: false, keys: Vec::new(), binds: vec![(0, 0)], tests: Vec::new() },
        Step::Scalar { src: Src::In(1), keys: vec![(0, Key::Slot(0))], tests: Vec::new(), col: Some(1), kind: ScalarKind::Min, out: 1, bind: true, bag: false, bound: None },
        Step::Atom { src: Src::In(2), neg: false, keys: vec![(0, Key::Slot(0)), (1, Key::Slot(1))], binds: Vec::new(), tests: Vec::new() },
    ];
    let a = Analysed { steps, multi: Vec::new(), ranges: vec![None; 3], ordered: Vec::new(), bags: Vec::new(), probes: vec![0; 3], one: vec![false; 3], lookups: vec![false; 3] };
    let (edge, gone) = (Some(Source::Native("edge".into())), Some(Source::Native("gone".into())));
    let out = [Term::Slot(0), Term::Slot(1)];
    let chained = |srcs: &[Option<Source>], latest: bool| super::chained(&a, &out, 2, srcs, &run(latest), LIMITS).err().map(|r| (r.why, r.at));
    assert_eq!(chained(&[edge.clone(), gone.clone(), gone.clone()], true), Some(("an aggregate joined back at its extreme", Some(1))));
    assert_eq!(chained(&[edge.clone(), gone.clone(), edge.clone()], true), None, "another input");
    assert_eq!(chained(&[edge, gone.clone(), gone], false), None, "the switch off");
}

/// Component relation 0 as it opens: 8 rows on one order `[0, 1]`, its delta rows 4..8 (a run each), every row
/// recorded in that order.
fn head8() -> HeadAt {
    HeadAt {
        k: 2,
        planned: false,
        orders: vec![HeadOrder { cols: vec![0, 1], hashed: 0, runs: 2, delta_runs: 1 }],
        n: 8,
        delta: (4, 8),
        past: false,
        lying: crate::orders::Lying { runs: vec![(0, 8, vec![0, 1])], len: 8 },
    }
}

/// `text`'s spec compiled and analysed over `run`, as a writer of relation 0 (no join plan kept), planned over the
/// heads `heads`.
fn order_planned(run: &mut Run, text: &str, heads: &[HeadAt]) -> (crate::orders::Writer<'static>, crate::OrderPlan) {
    let join = crate::spec::JoinSpec::parse(text).expect("a join's text").encode();
    let mut facts = Compiling::new(run);
    let Ok(c) = crate::rule::compile::compile(&join, &mut facts, &[], None) else { panic!("its steps") };
    let srcs = facts.srcs;
    let a = super::analysed(&c.steps, &c.out, &c.multi, &srcs, run);
    let w = WriterAt { plan: None, head: 0, rows: 1.0, analysed: &a, srcs: &srcs };
    let writer = writer_at(run, heads, &w);
    let writer = crate::orders::Writer { plan: None, head: writer.head, rows: writer.rows, steps: writer.steps, layouts: writer.layouts };
    let (plan, _) = order_plan(run, heads, &[w], Vec::new());
    (writer, plan)
}

/// A writer's steps over the run: a component relation's delta scanned in its record's order, one run; an input
/// probed as its open makes it (a block hash index made at its first probe: rows); a component relation probed
/// through its order, led by its column past the key over its runs. Its layouts: none for a scan, a base input's in
/// place where its rows lie on the key, a component relation's key-led. The plan's reads: the derived input's keyed
/// read, no form planned (no record); its laid inputs: those read in row order with a record.
#[test]
fn a_writers_plan_over_the_run() {
    use crate::arrives::{Arrives, Runs};
    use crate::orders::{Listing, Scan, Step as Read};
    use rerail_join_forms::Form;
    let edge = Source::Native("edge".into());
    let mut run = Run::of(&[("edge", &[8])]);
    let heads = [head8()];
    let (w, plan) = order_planned(&mut run, &format!("pos d0 v0 v1\npos {EDGE} v1 v2\npos c0 v2 v3\nhead v0 v3"), &heads);
    let one = Arrives::on(&[0, 1]).expect("an order");
    assert_eq!(w.steps[0], Read::Atom { keyed: false, listing: Listing::Rows, order: Some(one.clone()), scan: Scan::Rel { r: 0, delta: true, range: None } });
    assert!(matches!(&w.steps[1], Read::Atom { keyed: true, listing: Listing::Rows, scan: Scan::Input(Err(_)), .. }), "{:?}", w.steps[1]);
    assert_eq!(w.steps[2], Read::Atom { keyed: true, listing: Listing::Led { cols: vec![1], runs: 2, past: false }, order: Some(Arrives { runs: Runs::Many, ..Arrives::on(&[1, 0]).expect("an order") }), scan: Scan::Rel { r: 0, delta: false, range: None } });
    let layout = |w: &crate::orders::Writer<'_>, k: usize| w.layouts.iter().find(|(s, _)| *s == k).map(|(_, l)| l.clone()).expect("a layout");
    assert!(layout(&w, 0).form.is_err(), "a scan: no key");
    assert_eq!(layout(&w, 1).form, Err("a read with no planned form (no record of it): no form"));
    assert_eq!((layout(&w, 2).form, layout(&w, 2).next, layout(&w, 2).key), (Ok(Form::SearchKeyLed), Some(1), vec![0]));
    assert_eq!(plan.reads, vec![crate::ReadPlan { input: "edge".into(), k: 2, cols: vec![0], form: None, planned: false }]);
    assert!(plan.laid.is_empty(), "edge's rows recorded in no order");
    assert_eq!(plan.writers.len(), 1);

    // Rows of edge recorded in an order on [0, 1], a base input: in place, its laid runs stated, no read planned.
    let b: &'static Block = Box::leak(Box::new(block()));
    let placed = relation(b, 8);
    // SAFETY: its descriptor is this test's alone.
    assert!(unsafe { placed.try_set_known(b, &[(0, 8, &[0, 1])]) });
    let mut run = Run::of(&[]);
    run.rels.push((edge.clone(), vec![placed]));
    run.base.push(edge.clone());
    let (w, plan) = order_planned(&mut run, &format!("pos d0 v0 v1\npos {EDGE} v1 v2\nhead v0 v2"), &heads);
    assert_eq!(w.steps[1], Read::Atom { keyed: true, listing: Listing::Led { cols: vec![], runs: 1, past: false }, order: Some(one), scan: Scan::Input(Err("probed by a key".into())) });
    assert_eq!((layout(&w, 1).form, layout(&w, 1).next, layout(&w, 1).key), (Ok(Form::SearchKeyLed), Some(1), vec![0]));
    assert!(plan.reads.is_empty(), "a base input's reads are planned by no record");
    assert_eq!(plan.laid.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), vec!["edge"]);

    // A first scan of an input under a range of its column 1: through an order on that column, one run.
    let mut run = Run::of(&[("edge", &[8])]);
    let (w, _) = order_planned(&mut run, &format!("pos {EDGE} v0 v1\nlt v1 i:3\nhead v0 v1"), &heads);
    assert!(matches!(&w.steps[0], Read::Atom { keyed: false, listing: Listing::Led { cols, runs: 1, past: false }, .. } if *cols == vec![1]), "{:?}", w.steps[0]);
}

/// A projection omitting a per-run constant column (`run_constant_cols`, e.g. `kind` projecting `[1, 2]` from `node`'s
/// per-document `Order::on(0, &[1])` runs) inherits the remaining column's order without reading or comparing any rows;
/// and keyed probes of filtered or `made_on_lookup` views skip `lying` so neither `ids()` nor `solved()` is forced.
#[test]
fn view_laid_skips_per_run_constant_col_and_lazy_probe_avoids_lying() {
    use super::held::HeldView;
    use crate::orders::Listing;
    use rerail_blocks::order::{Laid, Order};

    struct ConstDocNode;
    impl vtab::Source for ConstDocNode {
        fn columns(&self) -> Vec<String> { vec!["d".into(), "n".into(), "k".into()] }
        fn len(&self) -> usize { 5 }
        fn estimated_matches(&self, _: usize, _: bool) -> usize { 1 }
        fn indexed(&self, _: usize) -> bool { true }
        fn lookup(&self, _: usize, _: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> { None }
        fn value(&self, _: usize, _: usize) -> i64 { panic!("HeldView::laid must not read/compare rows when run_constant_cols carries the order") }
        fn laid(&self) -> Laid {
            let mut l = Laid::no_rows();
            l.push(3, Order::on(0, &[1]));
            l.push(2, Order::on(0, &[1]));
            l
        }
        fn run_constant_cols(&self) -> &[usize] { &[0] }
    }

    let view = HeldView::new(Arc::new(ConstDocNode), rerail_blocks::vector![1, 2], None, Vec::new(), None);
    let lying = view.lying();
    assert_eq!(lying.len, 5);
    assert_eq!(lying.runs, vec![(0, 3, vec![0]), (3, 5, vec![0])]);

    // A keyed probe on a filtered (`ids: true`) or `made_on_lookup` view returns empty `lying` without forcing it.
    struct LazySource;
    impl vtab::Source for LazySource {
        fn columns(&self) -> Vec<String> { vec!["n".into(), "a".into()] }
        fn len(&self) -> usize { 4 }
        fn estimated_matches(&self, _: usize, _: bool) -> usize { 1 }
        fn indexed(&self, _: usize) -> bool { true }
        fn made_on_lookup(&self) -> bool { true }
        fn lookup(&self, _: usize, _: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> { None }
        fn value(&self, _: usize, _: usize) -> i64 { 0 }
        fn laid(&self) -> Laid { panic!("must not call laid() on a made_on_lookup view probe") }
    }

    let mut run = Run::of(&[]);
    let filtered = Source::Native("filt".into());
    run.views.push((filtered.clone(), ViewAt { src: Arc::new(Nodes), cols: vec![0, 1], eqs: vec![(1, 7)], ids: true, dead: false, keyed: None }));
    let rf = read_at(&run, &filtered, &[0], None).expect("filtered view probe");
    assert_eq!((rf.form, rf.listing), (ReadForm::View, Listing::Rows));
    assert!(rf.lying.runs.is_empty());

    let lazy = Source::Native("within".into());
    run.views.push((lazy.clone(), ViewAt { src: Arc::new(LazySource), cols: vec![0, 1], eqs: Vec::new(), ids: false, dead: false, keyed: None }));
    let rl = read_at(&run, &lazy, &[1], None).expect("lazy view probe");
    assert_eq!((rl.form, rl.listing), (ReadForm::View, Listing::Rows));
    assert!(rl.lying.runs.is_empty());
}
