//! The order planner's functions over data: each read's order by its form, a writer's head order, each relation's
//! first order, each writer's write, and the plan's digest.

use super::*;

fn lying(runs: &[(u32, u32, &[usize])], len: u32) -> Lying {
    Lying { runs: runs.iter().map(|&(a, b, c)| (a, b, c.to_vec())).collect(), len }
}

fn on(cols: &[usize]) -> Arrives {
    Arrives::on(cols).expect("columns")
}

fn many(cols: &[usize]) -> Arrives {
    Arrives { runs: Runs::Many, ..on(cols) }
}

/// One row a key: in every order of the read's columns.
#[test]
fn one_row_a_key_is_in_every_order() {
    assert_eq!(read_order(&Listing::One, 3, &Lying::default()), Some(on(&[0, 1, 2])));
}

/// A key-led order: its columns past the key, then the rows' own order's other columns where every row lies in one
/// run; on its columns alone where they do not (its ties listed by id, in no one order).
#[test]
fn a_key_led_order_gives_its_columns_past_the_key() {
    let led = Listing::Led { cols: vec![2], runs: 1, past: false };
    assert_eq!(read_order(&led, 3, &lying(&[(0, 10, &[0, 1, 2])], 10)), Some(on(&[2, 0, 1])));
    assert_eq!(read_order(&led, 3, &lying(&[(0, 4, &[0, 1, 2]), (4, 10, &[1, 0, 2])], 10)), Some(on(&[2])), "rows in two runs: the order's columns alone");
    assert_eq!(read_order(&led, 3, &Lying::default()), Some(on(&[2])), "no recorded run: the order's columns alone");
}

/// A key-led order of several runs, or with rows past it, gives a key's rows in order run by run: known, `Many`.
#[test]
fn a_key_led_order_of_several_runs_is_in_order_run_by_run() {
    let lies = lying(&[(0, 10, &[0, 1])], 10);
    assert_eq!(read_order(&Listing::Led { cols: vec![1], runs: 3, past: false }, 2, &lies), Some(many(&[1, 0])));
    assert_eq!(read_order(&Listing::Led { cols: vec![1], runs: 1, past: true }, 2, &lies), Some(many(&[1, 0])), "rows pushed past the order");
    assert_eq!(read_order(&Listing::Led { cols: vec![1], runs: 0, past: false }, 2, &lies), Some(many(&[1, 0])), "no run yet: no one run");
}

/// Ids in row order: the source's order as its rows lie, one run where every row is in one, `Many` where its runs
/// share an order, none where they lie in different orders.
#[test]
fn ids_in_row_order_give_the_rows_order_as_they_lie() {
    assert_eq!(read_order(&Listing::Rows, 2, &lying(&[(0, 10, &[1, 0])], 10)), Some(on(&[1, 0])));
    assert_eq!(read_order(&Listing::Rows, 2, &lying(&[(0, 4, &[1, 0]), (4, 10, &[1, 0])], 10)), Some(many(&[1, 0])));
    assert_eq!(read_order(&Listing::Rows, 2, &lying(&[(0, 4, &[1, 0]), (4, 10, &[0, 1])], 10)), None, "runs of two orders");
    assert_eq!(read_order(&Listing::Rows, 2, &lying(&[(0, 4, &[1, 0])], 10)), Some(many(&[1, 0])), "rows past the recorded run");
}

/// A view's first scan read by its source's range lookup by value (`RangeListing::Value`, setfix's `listing_of`): on
/// the range's column, its ties in row order, so on the rows' order past it where they lie in one.
#[test]
fn a_range_lookup_by_value_is_on_its_column_then_as_the_rows_lie() {
    let by_value = Listing::Led { cols: vec![1], runs: 1, past: false };
    assert_eq!(read_order(&by_value, 2, &lying(&[(0, 10, &[0, 1])], 10)), Some(on(&[1, 0])));
    assert_eq!(read_order(&by_value, 2, &lying(&[(0, 4, &[0, 1]), (4, 10, &[0, 1])], 10)), Some(on(&[1])), "rows in several runs: its column alone");
}

/// A later step's order is carried into a head's only where a key's rows come in one run.
#[test]
fn only_one_runs_order_is_carried() {
    assert_eq!(carried(Some(&on(&[1]))), Some(on(&[1])));
    assert_eq!(carried(Some(&many(&[1]))), None);
    assert_eq!(carried(None), None);
}

/// A writer's write: planned where its rows hold the first order, led where they hold its first columns, sorted by
/// its writer where they hold none of it or carry no order.
#[test]
fn a_writers_write_is_the_planners() {
    assert_eq!(emit(Some(&on(&[0, 1])), &[0, 1]), Emit::Planned);
    assert_eq!(emit(Some(&on(&[0, 2])), &[0, 1]), Emit::Led(1));
    assert_eq!(emit(Some(&on(&[1, 0])), &[0, 1]), Emit::WriterSorted);
    assert_eq!(emit(None, &[0, 1]), Emit::WriterSorted);
}

fn spec_of(text: &str) -> JoinSpec {
    JoinSpec::parse(text).expect("a join's text")
}

fn plan_of<'a>(spec: &'a JoinSpec, items: &'a [usize]) -> JoinPlan<'a> {
    JoinPlan { spec, pre: &[], skip: None, items }
}

fn scan(order: &[usize]) -> Step {
    Step::Atom { keyed: false, listing: Listing::Rows, order: Some(on(order)), scan: Scan::Input(Ok(on(order))) }
}

/// A writer's head order: its scan's order, each later step's where a key's rows come in one run; a key's rows over
/// several runs order nothing past its key.
#[test]
fn a_writers_head_order_extends_by_one_run_steps_only() {
    let spec = spec_of("pos d0 v0 v1\npos c1 v1 v2\nhead v0 v1 v2");
    let plan = plan_of(&spec, &[0, 1]);
    let probe = |order: Arrives| Step::Atom { keyed: true, listing: Listing::Led { cols: vec![1], runs: 1, past: false }, order: Some(order), scan: Scan::Input(Err("probed".into())) };
    let w = |p: Step| Writer { plan: Some(plan), head: 0, rows: 10.0, steps: vec![scan(&[0, 1]), p], layouts: Vec::new() };
    let rels = [Rel { k: 3, planned: true, orders: vec![vec![0, 1, 2]] }];
    let firsts = [vec![0, 1, 2]];
    assert_eq!(w(probe(on(&[1]))).arrives(&rels, &firsts), Ok(on(&[0, 1, 2])));
    assert_eq!(w(probe(many(&[1]))).arrives(&rels, &firsts), Ok(on(&[0, 1])), "a probe's rows over several runs");
    let reads_first = Writer { plan: Some(plan), head: 0, rows: 10.0, steps: vec![Step::Reads, scan(&[0, 1])], layouts: Vec::new() };
    assert!(reads_first.arrives(&rels, &firsts).is_err(), "a step before the scan reads rows");
}

/// Each relation's first order: its writers' order where writing in its readers' would sort their rows; a relation
/// not taking a planned order keeps its own.
#[test]
fn a_relation_takes_its_writers_order() {
    // The writer's rows arrive on its head's columns 1 then 0 (`head v1 v0` of rows in order on v0, v1).
    let spec = spec_of("pos d0 v0 v1\nhead v1 v0");
    let plan = plan_of(&spec, &[0]);
    let writer = Writer { plan: Some(plan), head: 0, rows: 1000.0, steps: vec![scan(&[0, 1])], layouts: Vec::new() };
    let planned = [Rel { k: 2, planned: true, orders: vec![vec![0, 1]] }];
    assert_eq!(heads(&planned, std::slice::from_ref(&writer)), vec![(vec![1, 0], Some(0.0))]);
    let kept = [Rel { k: 2, planned: false, orders: vec![vec![0, 1]] }];
    assert_eq!(heads(&kept, std::slice::from_ref(&writer)), vec![(vec![0, 1], None)]);
    // Its write in the order planned: as its rows arrive.
    let (plan, _) = super::plan(&planned, std::slice::from_ref(&writer), Vec::new(), Vec::new(), Vec::new());
    assert_eq!(plan.heads, vec![vec![1, 0]]);
    assert_eq!(plan.writers[0].emit, Emit::Planned);
    assert_eq!(plan.writers[0].steps, vec![(0, Listing::Rows)]);
}

/// The plan's digest: the same plan, the same digest; any field changed, another.
#[test]
fn the_plans_digest_is_its_value() {
    let spec = spec_of("pos d0 v0 v1\nhead v1 v0");
    let plan = plan_of(&spec, &[0]);
    let writer = Writer { plan: Some(plan), head: 0, rows: 1000.0, steps: vec![scan(&[0, 1])], layouts: Vec::new() };
    let rels = [Rel { k: 2, planned: true, orders: vec![vec![0, 1]] }];
    let a = super::plan(&rels, std::slice::from_ref(&writer), Vec::new(), Vec::new(), Vec::new()).0;
    let b = super::plan(&rels, std::slice::from_ref(&writer), Vec::new(), Vec::new(), Vec::new()).0;
    assert_eq!(a.digest(), b.digest());
    let mut c = a.clone();
    c.heads[0] = vec![0, 1];
    assert_ne!(a.digest(), c.digest());
}

/// A producer's first order answers a key set its leading columns are; a hash-led one's past the hash of columns all
/// of the key's.
#[test]
fn a_first_order_answers_its_leading_key_sets() {
    let led = Produced { name: "r", k: 3, distinct: vec![None; 3], first: &[1, 0, 2], hash: &[] };
    assert!(led.answers(&[1]) && led.answers(&[0, 1]) && led.answers(&[0, 1, 2]));
    assert!(!led.answers(&[0]) && !led.answers(&[]), "a set not leading it, or none");
    let hashed = Produced { name: "r", k: 3, distinct: vec![None; 3], first: &[1, 0, 2], hash: &[1] };
    assert!(hashed.answers(&[1]) && hashed.answers(&[0, 1]));
    assert!(!hashed.answers(&[0]), "a key lacking a column its lead hashes");
}
