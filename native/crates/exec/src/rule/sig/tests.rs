use super::*;
use crate::rule::Src;

/// A chain of `kinds`, a part a step, none fused.
fn chain(kinds: &[Kind]) -> Chain<Box<Fused<()>>> {
    Chain {
        kinds: Some(kinds.to_vec()),
        cut: Some(kinds.to_vec()),
        before: vec![Vec::new(); kinds.len()],
        steps: (0..kinds.len()).map(|i| (i, 1)).collect(),
        fused: (0..kinds.len()).map(|_| None).collect(),
        texts: (0..kinds.len()).map(|_| None).collect(),
        made_head: Vec::new(),
        cat_head: Vec::new(),
        anti: Vec::new(),
    }
}

/// A scan of component relation 0 binding slots 0 and 1, then a probe of input 0 by slot 0 binding slot 2.
fn steps() -> Vec<Step> {
    vec![
        Step::Atom { src: Src::Full(0), neg: false, keys: Vec::new(), binds: vec![(0, 0), (1, 1)], tests: Vec::new() },
        Step::Atom { src: Src::In(0), neg: false, keys: vec![(0, Key::Slot(0))], binds: vec![(1, 2)], tests: Vec::new() },
    ]
}

/// A read planned by `form`, its planned order's next column `next`.
fn read(form: Result<Form, &'static str>, next: Option<usize>) -> StepRead {
    StepRead { rows: Ok(()), form, next, key: Vec::new(), ranged: false, merge: false }
}

/// A first scan's read: every row (a scan has no keyed form).
fn rows() -> StepRead {
    read(Err("a read of no key"), None)
}

fn writer(layouts: Vec<(usize, StepRead)>) -> WriterPlan {
    WriterPlan { head: 0, steps: Vec::new(), arrives: None, why: None, emit: Emit::Planned, layouts }
}

fn once() -> SigRun<'static> {
    SigRun { once: true, written: true, ..SigRun::default() }
}

fn sig(w: &WriterPlan, ranges: &[Option<Ranged>], run: &SigRun<'_>) -> Result<String, Unfit> {
    signature(&chain(&[Kind::Scan, Kind::Probe]), &steps(), ranges, w, run).map(|s| s.sig.to_string())
}

/// A scan's rows as they lie, a probe through the order planned leading with its key, the head written as the writer
/// planned.
#[test]
fn a_planned_probe_reads_its_key_led_order() {
    let w = writer(vec![(0, rows()), (1, read(Ok(Form::SearchKeyLed), Some(1)))]);
    assert_eq!(sig(&w, &[], &once()), Ok("Scan<OneRun> · Probe<Search<KeyLed>> · Emit<Planned>".to_owned()));
}

/// Each planned form is its part's: a by-value read, an order its rows lie in as several recorded runs
/// (`Runs<KeyLed>`), a producer's hash-led order, a block hash index (`Group`).
#[test]
fn each_planned_form_is_its_parts() {
    for (form, name) in [(Form::ByValue, "ByValue"), (Form::RunsKeyLed, "Runs<KeyLed>"), (Form::SearchHashLed, "Search<HashLed>"), (Form::Group, "Group")] {
        let w = writer(vec![(0, rows()), (1, read(Ok(form), None))]);
        assert_eq!(sig(&w, &[], &once()), Ok(format!("Scan<OneRun> · Probe<{name}> · Emit<Planned>")));
    }
}

/// A probe whose planned order's next column is its range's reads the range's rows (`Ranged`); a range on another
/// column, or on a hash-led order, does not.
#[test]
fn a_probe_ranged_on_its_planned_orders_next_column() {
    let ranges = [None, Some(Ranged { col: 1, lo: Some((Key::Const(3), true)), hi: None, doc: false })];
    let w = writer(vec![(0, rows()), (1, read(Ok(Form::SearchKeyLed), Some(1)))]);
    assert_eq!(sig(&w, &ranges, &once()), Ok("Scan<OneRun> · Probe<Ranged> · Emit<Planned>".to_owned()));
    let other = writer(vec![(0, rows()), (1, read(Ok(Form::SearchKeyLed), Some(2)))]);
    assert_eq!(sig(&other, &ranges, &once()), Ok("Scan<OneRun> · Probe<Search<KeyLed>> · Emit<Planned>".to_owned()));
    let hashed = writer(vec![(0, rows()), (1, read(Ok(Form::SearchHashLed), Some(1)))]);
    assert_eq!(sig(&hashed, &ranges, &once()), Ok("Scan<OneRun> · Probe<Search<HashLed>> · Emit<Planned>".to_owned()));
}

/// A read no planned form reads (value bitmaps, no record of it, a view's rows), or the plan does not state, names
/// its step and why.
#[test]
fn an_unplanned_read_is_unfit_at_its_step() {
    let why = "a read with no planned form (no record of it): no form";
    let w = writer(vec![(0, rows()), (1, read(Err(why), None))]);
    assert_eq!(sig(&w, &[], &once()), Err(Unfit { step: 1, part: "Probe", why }));
    let view = "a view's rows: no form reads a view until the node forms";
    let viewed = writer(vec![(0, StepRead { rows: Err(view), ..rows() }), (1, read(Ok(Form::SearchKeyLed), None))]);
    assert_eq!(sig(&viewed, &[], &once()), Err(Unfit { step: 0, part: "Scan", why: view }));
    let unstated = writer(vec![(0, rows())]);
    assert_eq!(sig(&unstated, &[], &once()), Err(Unfit { step: 1, part: "Probe", why: "a step's read the plan does not state: no form" }));
}

/// A first scan under a range through its planned order led by the range's column (`Ranged`), unless the walk screens
/// or a cut lists its rows (`Listed`, written sorted); a range end of a slot no preset holds is unfit.
#[test]
fn a_ranged_scan_by_its_planned_order_or_listed() {
    let ranged = StepRead { ranged: true, ..rows() };
    let w = writer(vec![(0, ranged), (1, read(Ok(Form::SearchKeyLed), None))]);
    let ranges = [Some(Ranged { col: 0, lo: Some((Key::Const(3), false)), hi: None, doc: false }), None];
    assert_eq!(sig(&w, &ranges, &once()), Ok("Scan<Ranged> · Probe<Search<KeyLed>> · Emit<Planned>".to_owned()));
    let unordered = writer(vec![(0, rows()), (1, read(Ok(Form::SearchKeyLed), None))]);
    assert_eq!(sig(&unordered, &ranges, &once()), Ok("Scan<OneRun> · Probe<Search<KeyLed>> · Emit<Planned>".to_owned()));
    let screened = SigRun { screened: true, ..once() };
    assert_eq!(sig(&w, &ranges, &screened), Ok("Scan<Listed> · Probe<Search<KeyLed>> · Emit<WriterSorted>".to_owned()));
    let by_slot = [Some(Ranged { col: 0, lo: Some((Key::Slot(5), false)), hi: None, doc: false }), None];
    assert_eq!(sig(&w, &by_slot, &once()).map_err(|u| u.why), Err("a first scan's range of a slot no preset holds: no form"));
}

/// A key-led read whose bindings arrive led by its key merges (`Merge<KeyLed>`), in a run once from its own scan; a
/// run for each binding reads a caller's bindings, in no order the plan knows, so searches.
#[test]
fn a_planned_merge_where_the_walk_is_its_own() {
    let merging = StepRead { merge: true, ..read(Ok(Form::SearchKeyLed), Some(1)) };
    let w = writer(vec![(0, rows()), (1, merging.clone())]);
    assert_eq!(sig(&w, &[], &once()), Ok("Scan<OneRun> · Probe<Merge<KeyLed>> · Emit<Planned>".to_owned()));
    let each = SigRun { once: false, ys: &[0], written: true, ..SigRun::default() };
    let w = writer(vec![(0, read(Ok(Form::SearchKeyLed), None)), (1, merging)]);
    assert_eq!(sig(&w, &[], &each), Ok("Scan<Bindings> · Probe<Search<KeyLed>> · Probe<Search<KeyLed>> · Emit<WriterSorted>".to_owned()));
}

/// A run for each binding scans its bindings, its first atom then probed; a collected run's head is collected.
#[test]
fn bindings_first_and_collected() {
    let w = writer(vec![(0, read(Ok(Form::SearchKeyLed), Some(1))), (1, read(Ok(Form::SearchKeyLed), None))]);
    let each = SigRun { once: false, ys: &[0], written: true, ..SigRun::default() };
    assert_eq!(sig(&w, &[], &each), Ok("Scan<Bindings> · Probe<Search<KeyLed>> · Probe<Search<KeyLed>> · Emit<WriterSorted>".to_owned()));
    let collected = SigRun { collects: true, ..once() };
    assert_eq!(sig(&w, &[], &collected).map(|s| s.ends_with("Emit<Collect>")), Ok(true));
}
