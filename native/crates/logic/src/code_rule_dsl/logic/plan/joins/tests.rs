use rerail_section::Section;
use rerail_blocks::vector::Vector;
use super::*;
use crate::code_rule_dsl::logic::plan::{KeepPlans, Model, Stats, body};
use crate::code_rule_dsl::logic::plan::Inputs;
use crate::code_rule_dsl::logic::program_image::{Lit, TermRef, Version};
use crate::code_rule_dsl::logic::rr::parse_version as parse;
use std::collections::{BTreeSet, HashSet};

/// The relations `v`'s rules derive.
fn derived_of(v: &Version) -> HashSet<String> {
    v.rules().map(|r| v.rel_name(r.head().rel()).to_owned()).collect()
}

/// An argument of a test rule's atom, as a test runs the rule by hand: an integer, a variable by name, or another.
enum Arg {
    Int(i64),
    Var(String),
    Other,
}

/// The body atoms of `v`'s first rule, in order, each its relation and its arguments (`None` for another literal).
fn atoms(v: &Version) -> Vec<Option<(String, Vec<Arg>)>> {
    let r = v.rules().next().expect("a rule");
    r.body()
        .map(|l| match l.view() {
            Lit::Atom(a) => Some((
                v.rel_name(a.rel()).to_owned(),
                a.args()
                    .map(|t| match t {
                        TermRef::Int(i) => Arg::Int(i),
                        TermRef::Var(x) => Arg::Var(v.text(r.var(x)).to_owned()),
                        _ => Arg::Other,
                    })
                    .collect(),
            )),
            _ => None,
        })
        .collect()
}

/// The memo is the process's: tests that write it take turns.
static SERIAL: parking_lot::Mutex<()> = parking_lot::Mutex::new(());

#[test]
fn notes_and_exact_statistics_read_back_as_written() {
    let n = Note {
        rule: 7,
        runs: 3,
        slow: 1,
        critical: 0.25,
        est: 100.0,
        ran: 5e5,
        wants_search: true,
        tried: vec![Tried { order: vec![(0, None), (2, Some(Mode::Range)), (1, None)], ratio: 12.5, runs: 2 }],
        proposals: vec![Proposal(vec![(2, None), (0, None), (1, Some(Mode::Climb)), (3, None), (4, None)], 80.0)],
        exact: Vec::new(),
        raised: Vec::new(),
        walked: 2.5e5,
    };
    let key: PlanKey = (5u128 << 70) | 9;
    let held = Section::of(&n);
    assert_eq!(of_note_row(&note_row(key, held.get())), Some((key, n.clone())));
    // Decision 0243: a row stored before the walked work was kept ends at its proposals, and reads as priced.
    let row = note_row(key, held.get());
    assert_eq!(of_note_row(&row[..row.len() - 1]), Some((key, Note { walked: 0.0, ..n })));
    let sig: Sig = ("rel".into(), vec![(0, None), (2, Some(Constant::Int(-4))), (3, Some(Constant::Str("a=b".into())))]);
    let (ints, rel, cols, c) = exact_row(key, 7, &sig, [40, 400]);
    assert_eq!(of_exact_row(&ints, &rel, &cols, c), Some((key, 7, sig, [40, 400])));
}

#[test]
fn random_orders_are_distinct_connected_and_start_where_asked() {
    // a(x,y), b(y,z), c(z,w), d(q): d shares nothing, so it comes last.
    let vars = [0b0011u128, 0b0110, 0b1100, 0b1_0000];
    let mut rng = Rng(12345);
    let orders = random_orders(&vars, Some(1), 20, &mut rng);
    assert!(orders.len() >= 2, "{orders:?}");
    let distinct: FxHashSet<&Vector<usize>> = orders.iter().collect();
    assert_eq!(distinct.len(), orders.len());
    for o in &orders {
        assert_eq!(o[0], 1);
        assert_eq!(o.len(), 4);
        assert_eq!(o[3], 3, "the unconnected join is placed once nothing connected is left: {o:?}");
        let mut bound = vars[o[0]];
        for &j in &o[1..3] {
            assert!(vars[j] & bound != 0, "connected: {o:?}");
            bound |= vars[j];
        }
    }
}

#[test]
fn the_critical_path_is_the_heaviest_chain_and_its_heavy_lines_are_noted() {
    let _serial = SERIAL.lock();
    let _own = own();
    // s0 -> s1 -> s3 (work 10 + 200k + 10), s0 -> s2 -> s3 (10 + 50k + 10).
    let names: Vec<String> = ["s0", "s1", "s2", "s3"].map(String::from).to_vec();
    let producers = vec![rerail_blocks::vector![], rerail_blocks::vector![0], rerail_blocks::vector![0], rerail_blocks::vector![1, 2]];
    let line = |stratum: &str, key: PlanKey, work: f64, est: f64| LineRun { stratum: stratum.into(), key, rule: key as u64, order: vec![(0, None), (1, None)], work, est, ..Default::default() };
    let runs = vec![line("s0", 100, 10.0, 10.0), line("s1", 101, 200_000.0, 1_000.0), line("s2", 102, 50_000.0, 50_000.0), line("s3", 103, 10.0, 10.0)];
    let path = critical(&names, &producers, &runs);
    assert_eq!(path.strata, vec![0, 1, 3]);
    assert_eq!(path.work, 200_020.0);
    assert_eq!(path.lines.iter().map(|l| l.0).collect::<Vec<_>>(), vec![101], "s2 is off the path, s0 and s3 too light");
    let n = note(&101).expect("noted");
    assert!(n.critical > 0.99 && n.wants_search, "{n:?}");
    assert_eq!(n.tried.len(), 1);
    assert!((n.tried[0].ratio - 200.0).abs() < 1e-6, "measured over priced: {n:?}");
    assert!(note(&102).is_none() && note(&100).is_none());
}

#[test]
fn a_choice_is_corrected_by_what_its_order_measured_and_rounds_choose_together() {
    let _serial = SERIAL.lock();
    let _own = own();
    let order = |at: &[usize]| at.iter().map(|&a| Step { at: a, mode: None }).collect::<Vec<_>>();
    let candidates = vec![Candidate { order: order(&[0, 1]), est: 100.0, steps: Vec::new(), crosses: false }, Candidate { order: order(&[1, 0]), est: 300.0, steps: Vec::new(), crosses: false }];
    // Not noted: the search's best.
    let mut round = vec![Choice { key: 200, candidates: candidates.clone(), chosen: 9, why: "" }];
    choose(&mut round);
    assert_eq!(round[0].chosen, 0);
    // The best order measured 20 times its price: the other is cheaper, corrected.
    critical(&["s".into()], &[rerail_blocks::vector![]], &[LineRun { stratum: "s".into(), key: 200, rule: 1, order: steps(&order(&[0, 1])), work: 2e6, est: 1e5, ..Default::default() }]);
    let mut round = vec![Choice { key: 200, candidates: candidates.clone(), chosen: 0, why: "" }];
    choose(&mut round);
    assert_eq!(round[0].chosen, 1, "{}", round[0].why);
    // In a round, the choices are recorded and made together at its end.
    let round = vec![Choice { key: 200, candidates: candidates.clone(), chosen: 0, why: "" }, Choice { key: 201, candidates, chosen: 0, why: "" }];
    let made = finish_round(round);
    assert_eq!(made.iter().map(|c| c.chosen).collect::<Vec<_>>(), vec![1, 0]);
}

#[test]
fn a_downward_ratio_on_a_worse_order_never_starves_an_unmeasured_search_best() {
    let _serial = SERIAL.lock();
    let _own = own();
    let order = |at: &[usize]| at.iter().map(|&a| Step { at: a, mode: None }).collect::<Vec<_>>();
    let good = order(&[0, 3, 1, 2, 4]);
    let bad = order(&[1, 0, 3, 4, 2]);
    let candidates = vec![
        Candidate { order: good.clone(), est: 21_000.0, steps: Vec::new(), crosses: false },
        Candidate { order: bad.clone(), est: 333_657.0, steps: Vec::new(), crosses: false },
    ];
    // `bad` ran first and measured far under its overestimated price (15,974 / 333,657 = 0.048), while `good` has
    // never been measured. `choose` must still measure `good` rather than locking onto `bad` forever.
    critical(&["s".into()], &[rerail_blocks::vector![]], &[LineRun { stratum: "s".into(), key: 205, rule: 1, order: steps(&bad), work: 15_974.0, est: 333_657.0, ..Default::default() }]);
    let mut round = vec![Choice { key: 205, candidates: candidates.clone(), chosen: 0, why: "" }];
    choose(&mut round);
    assert_eq!(round[0].chosen, 0, "unmeasured search-best must not be starved by a downward-corrected worse order: {}", round[0].why);
    // Once `good` is measured (4,000 / 21,000 = 0.19), both orders compare fairly in measured units and `good` wins.
    critical(&["s".into()], &[rerail_blocks::vector![]], &[LineRun { stratum: "s".into(), key: 205, rule: 1, order: steps(&good), work: 4_000.0, est: 21_000.0, ..Default::default() }]);
    let mut round = vec![Choice { key: 205, candidates, chosen: 0, why: "" }];
    choose(&mut round);
    assert_eq!(round[0].chosen, 0, "measured good order beats measured bad order: {}", round[0].why);
}

#[test]
fn a_noted_line_explores_untried_orders_within_the_margin() {
    let _serial = SERIAL.lock();
    let _own = own();
    let order = |at: &[usize]| at.iter().map(|&a| Step { at: a, mode: None }).collect::<Vec<_>>();
    let candidates = vec![
        Candidate { order: order(&[0, 1, 2]), est: 100.0, steps: Vec::new(), crosses: false },
        Candidate { order: order(&[1, 0, 2]), est: 150.0, steps: Vec::new(), crosses: false },
        Candidate { order: order(&[2, 1, 0]), est: 10_000.0, steps: Vec::new(), crosses: false },
    ];
    // 400 lines, each noted on its run's path: the draw is a line's and its measures' (Q314), so a share of the
    // lines explore, and a line chooses the same at every plan until it measures more.
    let mut explored = [0usize; 3];
    for key in 300..700u128 {
        critical(&["s".into()], &[rerail_blocks::vector![]], &[LineRun { stratum: "s".into(), key, rule: 1, order: steps(&order(&[0, 1, 2])), work: 1e6, est: 1e6, ..Default::default() }]);
        let pick = || {
            let mut round = vec![Choice { key, candidates: candidates.clone(), chosen: 0, why: "" }];
            choose(&mut round);
            round[0].chosen
        };
        let first = pick();
        assert_eq!(pick(), first, "line {key} chooses the same at each plan");
        explored[first] += 1;
    }
    assert!(explored[1] > 0, "an untried order within the margin is tried by some lines: {explored:?}");
    assert_eq!(explored[2], 0, "never one past the margin");
    assert!(explored[0] > explored[1], "mostly the best: {explored:?}");
}

/// Decision 0038: a noted line never explores a cross product while a connected join remains (`Candidate::crosses`):
/// within the margin by its price, `rf_qn`'s read 11 M rows for 89 on all. The other untried order is explored. Nor
/// does a correction take one no run measured.
#[test]
fn a_noted_line_never_explores_a_cross_product() {
    let _serial = SERIAL.lock();
    let _own = own();
    let order = |at: &[usize]| at.iter().map(|&a| Step { at: a, mode: None }).collect::<Vec<_>>();
    let candidates = vec![
        Candidate { order: order(&[0, 1, 2]), est: 100.0, steps: Vec::new(), crosses: false },
        Candidate { order: order(&[0, 2, 1]), est: 110.0, steps: Vec::new(), crosses: true },
        Candidate { order: order(&[1, 0, 2]), est: 150.0, steps: Vec::new(), crosses: false },
    ];
    let mut explored = [0usize; 3];
    for key in 700..1100u128 {
        critical(&["s".into()], &[rerail_blocks::vector![]], &[LineRun { stratum: "s".into(), key, rule: 1, order: steps(&order(&[0, 1, 2])), work: 1e6, est: 1e6, ..Default::default() }]);
        let mut round = vec![Choice { key, candidates: candidates.clone(), chosen: 0, why: "" }];
        choose(&mut round);
        explored[round[0].chosen] += 1;
    }
    assert_eq!(explored[1], 0, "never the cross product: {explored:?}");
    assert!(explored[2] > 0, "the connected order within the margin is explored: {explored:?}");
    // The search's best measured at 20 times its price: corrected to the connected order, not to the cheaper-priced
    // cross product, which no run measured.
    critical(&["s".into()], &[rerail_blocks::vector![]], &[LineRun { stratum: "s".into(), key: 1200, rule: 1, order: steps(&order(&[0, 1, 2])), work: 2e6, est: 1e5, ..Default::default() }]);
    let mut round = vec![Choice { key: 1200, candidates: candidates.clone(), chosen: 0, why: "" }];
    choose(&mut round);
    assert_eq!(round[0].chosen, 2, "{}", round[0].why);
}

/// `Body::crosses`: `rf_qn`'s recursive rule, its delta first. `d` before `n` reads every definition for each delta
/// row while `n`, which shares `s` with it, remains: a cross product. `n` before `d` joins at each step, and a lone
/// first step crosses nothing.
#[test]
fn an_order_reading_an_unconnected_join_while_a_connected_one_remains_crosses() {
    let v = parse(".decl q(f: node, p: symbol)\n.decl d(f: node, x: symbol)\n.decl n(f: node, s: node)\n.input d\n.input n\nq(f, x) :- d(f, x).\nq(f, x) :- q(s, p), n(f, s), d(f, x).\n.output q\n").unwrap();
    let k = (0..v.rules().count()).find(|&k| body::nth(&v, k).len() > 1).expect("the recursive rule");
    let b = body::nth(&v, k);
    let at = |rel: &str| (0..b.len()).find(|&i| b.plain_atom(i).is_some_and(|a| b.rel(a) == rel)).unwrap_or_else(|| panic!("{rel} in the body"));
    let order = |rels: &[&str]| rels.iter().map(|r| Step { at: at(r), mode: None }).collect::<Vec<_>>();
    assert!(!b.crosses(&order(&["q", "n", "d"])), "the delta, then n by s, then d by f");
    assert!(b.crosses(&order(&["q", "d", "n"])), "d shares nothing with the delta while n does");
    assert!(!b.crosses(&order(&["d", "n", "q"])), "d, then n by f, then the delta by s");
}

/// `h(x, z) :- a(x, y), b(y, z)`: priced from its statistics, `a` (50 rows) leads and each probes `b` by `y` for a
/// row. Exact statistics show `b` holds 1,000 rows a value of `a`'s: `b` leads once they are measured. And a line
/// noted with its best order measured far over its price takes the other at its next plan, its wider search left to
/// the background.
#[test]
fn a_run_that_changes_no_decision_writes_no_notes() {
    let _serial = SERIAL.lock();
    let _own = own();
    let order = vec![Step { at: 1, mode: None }, Step { at: 0, mode: None }];
    let line = |work: f64| LineRun { stratum: "s".into(), key: 220, rule: 1, order: steps(&order), work, est: 1e5, ..Default::default() };
    critical(&["s".into()], &[rerail_blocks::vector![]], &[line(2e5)]);
    assert!(to_store().is_some(), "a new note is written");
    // The same line run again, measuring within a quarter octave: its runs and shares change, no decision does.
    critical(&["s".into()], &[rerail_blocks::vector![]], &[line(2.05e5)]);
    assert!(to_store().is_none(), "nothing the planner reads changed");
    // Measured at four times: its order's ratio moves, and the note is written.
    critical(&["s".into()], &[rerail_blocks::vector![]], &[line(8e5)]);
    assert!(to_store().is_some(), "a changed measure is written");
}

#[test]
fn walked_orders_are_costed_against_the_walked_order_that_ran() {
    let _serial = SERIAL.lock();
    let _own = own();
    let order = |at: &[usize]| at.iter().map(|&a| Step { at: a, mode: None }).collect::<Vec<_>>();
    // The order that ran measured twice its price; the other is priced ten times higher.
    critical(&["s".into()], &[rerail_blocks::vector![]], &[LineRun { stratum: "s".into(), key: 210, rule: 1, order: steps(&order(&[0, 1])), work: 2e5, est: 1e5, ..Default::default() }]);
    let candidates = vec![Candidate { order: order(&[0, 1]), est: 100.0, steps: Vec::new(), crosses: false }, Candidate { order: order(&[1, 0]), est: 1000.0, steps: Vec::new(), crosses: false }];
    let mut round = vec![Choice { key: 210, candidates: candidates.clone(), chosen: 9, why: "" }];
    choose(&mut round);
    assert_eq!(round[0].chosen, 0, "priced: {}", round[0].why);
    // The background walked the other at a quarter of the one that ran: 50 in the run's units, against its 200.
    propose(210, vec![(steps(&order(&[0, 1])), 4e5), (steps(&order(&[1, 0])), 1e5)], Some(4e5));
    let mut round = vec![Choice { key: 210, candidates: candidates.clone(), chosen: 9, why: "" }];
    choose(&mut round);
    assert_eq!(round[0].chosen, 1, "walked: {}", round[0].why);
    // Decision 0247: walked at 0.8 of the one that ran, within the walks' spread: not taken on its walk.
    propose(210, vec![(steps(&order(&[0, 1])), 4e5), (steps(&order(&[1, 0])), 3.2e5)], Some(4e5));
    let mut round = vec![Choice { key: 210, candidates, chosen: 9, why: "" }];
    choose(&mut round);
    // An untried order within the margin is still explored now and then (`explore_rate`, a draw): that is not its walk
    // taken.
    assert!(round[0].chosen == 0 || round[0].why.starts_with("explored"), "within the walks' spread: {}", round[0].why);
}

#[test]
fn exact_statistics_and_the_memo_change_the_plan() {
    let _serial = SERIAL.lock();
    let _own = own();
    let p = parse(".decl a(x: number, y: number)\n.decl b(y: number, z: number)\n.decl h(x: number, z: number)\nh(x, z) :- a(x, y), b(y, z).\n.output h\n").unwrap();
    let placed = body::Placed::whole(p.clone());
    let pf = placed.fields().unwrap();
    let inputs = Inputs { facts: "main.".into(), stats: "main.".into(), atoms: Some([0; 3]), native: BTreeSet::new(), batch: HashMap::new(), given: None, kept: BTreeSet::new() };
    let derived: HashSet<String> = derived_of(&p);
    let mut model = Model { shapes: Default::default(), docs_by_shift: false, analysis: Default::default(), stats: Stats::empty_of(&pf), ndv: Default::default(), docof: Default::default(), view_src: Default::default(), inputs: inputs.into(), derived: derived.iter().collect() };
    for (rel, rows) in [("a", 50.0), ("b", 100.0)] {
        model.stats.card.insert(rel, rows);
        for c in 0..2 {
            model.ndv.insert((rel, c), rows);
            model.stats.fan.insert((rel, c), 1.0);
        }
    }
    let b = body::nth(&p, 0);
    let lead = |order: &[Step]| b.rel(b.atom(order[0].at).unwrap()).to_owned();
    let ((order, work, _), _) = model.plan_inner(pf, &b, None, None, false).unwrap();
    assert_eq!(lead(&order), "a", "{work}");
    let mut bound = body::VarSet::new();
    (0..b.len()).filter(|&i| b.atom(i).is_some()).take(1).for_each(|i| bound.extend(b.vars(i)));
    put_exact(1, b.observed_key(), vec![(b.sig(1, &bound), [50, 50_000])]);
    let ((order, work, _), _) = model.plan_inner(pf, &b, None, None, false).unwrap();
    assert_eq!(lead(&order), "b", "exact: {work}");
    clear();

    // The memo: the line's best order ran 10,000 times its price; its next plan takes the other.
    let _plans = KeepPlans::start();
    let key = model.reused_key(&b, None);
    let ((best, _, _), _) = model.plan_rule_reused(pf, &b, None).unwrap();
    assert_eq!(lead(&best), "a");
    critical(&["h".into()], &[rerail_blocks::vector![]], &[LineRun { stratum: "h".into(), key, rule: b.observed_key(), order: steps(&best), work: 1e6, est: 100.0, ..Default::default() }]);
    assert!(pending(&key), "a wider search is wanted");
    let ((order, _, _), _) = model.plan_rule_reused(pf, &b, None).unwrap();
    assert_eq!(lead(&order), "b", "corrected by what `a` first measured");
    let n = note(&key).unwrap();
    // Decision 0243: the wider search is the background's, asked for at the line's end; the plan makes none.
    assert!(n.wants_search && n.proposals.is_empty(), "no wider search at the plan: {n:?}");
}

/// An equality of a bound variable and a call is a test of the variable only where the call's own variables are bound
/// too (`pass_at`): `split_dot(r, x, f)` (`$r = @cat($x, $f)`) with `x` and `f` unbound splits `r`, a row or more for
/// each, and is priced as a filter's share, not as one of `r`'s 3,500 values. Priced so, `rf_class_field`'s `rf_hit`
/// passed 0.3 of its 6,209 rows, and its plan took a cross product with `rf_class_own`'s second part (46.7 M rows on
/// `all`, 3,397 made).
#[test]
fn a_split_of_a_bound_value_passes_its_rows_and_is_no_test_of_the_value() {
    let _serial = SERIAL.lock();
    let _own = own();
    let p = parse(".decl a(q: number, r: symbol)\n.decl h(q: number, x: symbol, f: symbol)\nh(q, x, f) :- a(q, r), split_dot(r, x, f).\n.output h\n").unwrap();
    let placed = body::Placed::whole(p.clone());
    let pf = placed.fields().unwrap();
    let inputs = Inputs { facts: "main.".into(), stats: "main.".into(), atoms: Some([0; 3]), native: BTreeSet::new(), batch: HashMap::new(), given: None, kept: BTreeSet::new() };
    let derived: HashSet<String> = derived_of(&p);
    let mut model = Model { shapes: Default::default(), docs_by_shift: false, analysis: Default::default(), stats: Stats::empty_of(&pf), ndv: Default::default(), docof: Default::default(), view_src: Default::default(), inputs: inputs.into(), derived: derived.iter().collect() };
    model.stats.card.insert("a", 6000.0);
    for (c, ndv) in [(0, 6000.0), (1, 3500.0)] {
        model.ndv.insert(("a", c), ndv);
        model.stats.fan.insert(("a", c), 6000.0 / ndv);
    }
    let b = body::nth(&p, 0);
    let ((_, work, rows), _) = model.plan_inner(pf, &b, None, None, false).unwrap();
    assert!(rows >= 6000.0 * 0.1, "the split passes a filter's share of a's rows, not 1/ndv(r): {rows} rows, {work} work");
}

/// A wider search asked for is run by the upkeep job's step (here on the test's thread): its orders are the line's
/// proposals.
#[test]
fn a_requested_search_proposes_its_orders() {
    let _serial = SERIAL.lock();
    let _own = own();
    {
        let held = joins();
        let mut m = held.memo.write();
        noted_mut(&mut m, 400, 1, |n| n.wants_search = true);
    }
    request(400, 1.0, false, Box::new(|_| Searched { orders: vec![(vec![(1, None), (0, None)], 5.0), (vec![(0, None), (1, None)], 3.0)], walked: None }));
    assert_eq!(requests(), 1);
    assert!(!wants_request(&400), "one request a line");
    assert!(search_one(&|| false));
    assert!(!search_one(&|| false));
    let n = note(&400).unwrap();
    assert_eq!(n.proposals.iter().map(|p| p.1).collect::<Vec<_>>(), vec![3.0, 5.0]);
    assert!(!n.wants_search);
}

/// Decision 0272 (O167): a one-shot process serves its waiting searches at its run's end, so their proposals are
/// written with the memo; without `drain_at_end` (a long-lived process) they wait for the idle job.
#[test]
fn a_one_shot_run_serves_its_waiting_searches_at_its_end() {
    let _serial = SERIAL.lock();
    let _own = own();
    drain_at_end(false);
    noted_mut(&mut joins().memo.write(), 410, 1, |n| n.wants_search = true);
    request(410, 1.0, false, Box::new(|_| Searched { orders: vec![(vec![(1, None), (0, None)], 5.0)], walked: None }));
    drain();
    assert_eq!(requests(), 1, "a long-lived process leaves the search to the idle job");
    drain_at_end(true);
    drain();
    drain_at_end(false);
    assert_eq!(requests(), 0, "a one-shot run serves it at its end");
    assert_eq!(note(&410).unwrap().proposals.iter().map(|p| p.1).collect::<Vec<_>>(), vec![5.0]);
}

/// Decision 0207: a line's orders are trialled once in a process, and once more after a flag; each trial's ratio is
/// kept as an order tried, as a run's is.
#[test]
fn trials_are_taken_once_and_their_ratios_kept() {
    let _serial = SERIAL.lock();
    let _own = own();
    assert!(!take_trial(500), "decision 0274: a line not seen on a critical path is not trialled");
    noted_mut(&mut joins().memo.write(), 500, 1, |n| n.critical = 0.5);
    assert!(take_trial(500) && !take_trial(500), "once");
    flag_slow(500, 1, &[Step { at: 0, mode: None }, Step { at: 1, mode: None }], 10.0, 1e6);
    assert!(take_trial(500), "again after a flag");
    let order = vec![Step { at: 1, mode: None }, Step { at: 0, mode: None }];
    put_tried(500, 1, &order, 4.0);
    put_tried(500, 1, &order, 16.0);
    let n = note(&500).unwrap();
    let t = n.tried.iter().find(|t| t.order == steps(&order)).expect("tried");
    // Decision 0247: a trial moves the ratio a quarter of the way (in logs), as a run would half of it.
    let quarter = 4f64.powf(0.75) * 16f64.powf(0.25);
    assert!((t.ratio - quarter).abs() < 1e-9 && t.runs == 2, "a trial weighs a quarter: {t:?}");
}

/// Q80: a slow line keeps what it measured. Its flag measures its rule's exact statistics, which no longer key its
/// plans anew: the line's note, flag and measured order stay under its key. Its next choice prices the order it ran
/// at what it measured, and takes another; a flag holds for the order it flagged.
#[test]
fn a_slow_lines_measure_outlives_its_exact_statistics() {
    let _serial = SERIAL.lock();
    let _own = own();
    let order = |at: &[usize]| at.iter().map(|&a| Step { at: a, mode: None }).collect::<Vec<_>>();
    let (ran, other) = (order(&[0, 1, 2]), order(&[1, 0, 2]));
    // `pre_546` on hogql: priced 400 for its first rows, 102 K rows of work.
    flag_slow(700, 9, &ran, 400.0, 102_000.0);
    assert!(!check(700, 2e5, &ran), "flagged in the order it runs");
    assert!(check(700, 2e5, &other), "another order of the line is checked again");
    put_exact(700, 9, vec![(("r".into(), vec![(0, None), (1, None)]), [10, 100])]);
    assert!(pending(&700) && note(&700).is_some_and(|n| n.slow == 1), "the note is the line's after its exact statistics");
    assert!(!check(700, 1e6, &ran), "and so is its flag");
    let tried = note(&700).unwrap().tried;
    assert!(tried.iter().any(|t| t.order == steps(&ran) && (t.ratio - 255.0).abs() < 1e-9), "its order's measure is kept: {tried:?}");
    // The search's best is the order it ran, at its price; the next order is priced 12 times it, under its measure.
    let mut round = [Choice { key: 700, candidates: vec![Candidate { order: ran.clone(), est: 400.0, steps: Vec::new(), crosses: false }, Candidate { order: other.clone(), est: 5_000.0, steps: Vec::new(), crosses: false }], chosen: 0, why: "" }];
    choose(&mut round);
    assert_eq!(round[0].chosen, 1, "the order it ran is priced at its measure");
    // At its check, planned again into the order it runs: a runner-up priced under that order's measure for the rows
    // left (102 K over 10 rows, for 4,000 left) goes on; one priced over it does not.
    assert_eq!(over_measured(&[(other.clone(), 5_000.0)], 102_000.0, 10, 4_000), Some(other.clone()));
    assert_eq!(over_measured(&[(other.clone(), 5e7)], 102_000.0, 10, 4_000), None);
    assert_eq!(over_measured(&[(other.clone(), 5e4)], 102_000.0, 0, 4_000), Some(other), "no row done: at least its work again");
}

/// Q80 measures the running order by every cut it ran, not its last. `public_candidate` on the data layer's
/// `idc_tree_new`: its lead rows (`hierarchy`) heavier towards their end, its order cut eight times, 17 rows of work a
/// lead row at the first cut and 987 at the last. By the last cut alone, its 7,112 rows left measured 7.0 M, and a
/// runner-up priced 2.5 M (`declarations` by module before `decl_class`) went on, and ran worse; by every cut, 41 rows
/// a lead row, 295 K for the rows left, under the runner-up's price: the order stays.
#[test]
fn a_slow_orders_measure_is_every_cut_it_ran() {
    let order = |at: &[usize]| at.iter().map(|&a| Step { at: a, mode: None }).collect::<Vec<_>>();
    let runner_up = order(&[0, 7, 1, 2, 4, 5, 6, 3]);
    let cuts: [(u64, u64); 8] = [(102_789, 5_887), (89_302, 4_607), (76_266, 4_351), (121_337, 2_047), (51_525, 2_047), (46_310, 2_047), (193_852, 1_279), (251_649, 255)];
    let mut under = UnderOrder::default();
    let mut measured = (0.0, 0);
    for (work, done) in cuts {
        measured = under.cut(work, done);
    }
    assert_eq!(measured, (933_030.0, 22_520), "every cut's work and lead rows");
    let left = 7_112;
    assert_eq!(over_measured(&[(runner_up.clone(), 2_477_003.6)], measured.0, measured.1, left), None, "the order's measure over every cut stays");
    assert_eq!(over_measured(&[(runner_up.clone(), 2_477_003.6)], 251_649.0, 255, left), Some(runner_up.clone()), "by the last cut alone the runner-up went on");
    // An order put in place starts its own measure.
    under.placed();
    assert_eq!(under.cut(1_000, 10), (1_000.0, 10), "the new order's own cuts");
}

/// Decision 0274: trials follow the critical path as runs observe it. A line with a share of the measured path is
/// trialled (once a process); a line off it is not, and one that leaves it stops being trialled within a few runs,
/// as its moving share halves each run.
#[test]
fn trials_are_for_lines_observed_on_the_critical_path() {
    let _serial = SERIAL.lock();
    let _own = own();
    let order = vec![Step { at: 0, mode: None }, Step { at: 1, mode: None }];
    let run = |key: PlanKey, work: f64| LineRun { stratum: "s".into(), key, rule: 1, order: steps(&order), work, est: 0.0, wall: 0.0 };
    let strata = ["s".to_owned()];
    // A first run: no line has been seen on a path, so none is trialled.
    assert!(!trial_due(&600) && !take_trial(600));
    // The run's path is its one stratum: line 600 holds nearly all of it, 601 under `critical_share`.
    critical(&strata, &[rerail_blocks::vector![]], &[run(600, 1e6), run(601, 1e3)]);
    assert!(on_critical_path(&600) && !on_critical_path(&601));
    assert!(trial_due(&600) && take_trial(600) && !trial_due(&600), "trialled once in a process");
    assert!(!take_trial(601));
    // 600 is made faster and 602 is now the path: 600's share halves each run, and it leaves within five.
    let mut runs = 0;
    while on_critical_path(&600) {
        critical(&strata, &[rerail_blocks::vector![]], &[run(600, 1e2), run(602, 1e6)]);
        runs += 1;
        assert!(runs <= 5, "a line off the path stops being trialled");
    }
    assert!(on_critical_path(&602) && trial_due(&602), "the new path's line is trialled");
}

/// A trial cut at its budget measured only part of its order's work: the cut work over the order's price is no
/// ratio, and kept as one it made a cross product look cheap. On PostHog's `posthog/`, `attr_of`'s order that scans
/// `text` before the `field` that binds its key was priced 27 M rows of work, cut at a few thousand in a trial, and
/// then chosen as "corrected by what its orders measured": 1.17 B rows and 56 s, against 0.1 s.
#[test]
fn a_trial_cut_at_its_budget_never_makes_its_order_look_cheaper_than_priced() {
    let _serial = SERIAL.lock();
    let _own = own();
    let good = vec![Step { at: 0, mode: None }, Step { at: 1, mode: None }, Step { at: 2, mode: None }];
    let cross = vec![Step { at: 0, mode: None }, Step { at: 2, mode: None }, Step { at: 1, mode: None }];
    // Over a sample: the good order priced 100, measured 300, ran to its end; the cross product priced 1e6, cut at
    // twice the good order's work.
    put_trial(300, 1, &good, 300.0, 100.0, false);
    put_trial(300, 1, &cross, 600.0, 1e6, true);
    let mut round = vec![Choice { key: 300, candidates: vec![Candidate { order: good.clone(), est: 16_000.0, steps: Vec::new(), crosses: false }, Candidate { order: cross.clone(), est: 2.7e7, steps: Vec::new(), crosses: false }], chosen: 0, why: "" }];
    choose(&mut round);
    assert_eq!(round[0].chosen, 0, "the order that ran to its end, measured 3x its price, over one cut short: {}", round[0].why);
    let n = note(&300).unwrap();
    let ratio = |o: &[Step]| n.tried.iter().find(|t| t.order == steps(o)).map(|t| t.ratio);
    assert_eq!(ratio(&good), Some(3.0));
    assert!(ratio(&cross).is_none_or(|r| r >= 1.0), "a cut trial is at least its price: {:?}", ratio(&cross));
    // A cut trial that measured more than its price already says so: kept, as a floor.
    put_trial(301, 1, &cross, 5e6, 1e6, true);
    assert_eq!(note(&301).unwrap().tried[0].ratio, 5.0);
}

/// A trial cut at its budget measured a floor of its work (decision 0267): under its price it says nothing, so an
/// order keeps what it measured; over it, it raises the order's ratio, never lowers it.
#[test]
fn a_cut_trial_is_a_floor_of_its_ratio() {
    let _serial = SERIAL.lock();
    let _own = own();
    let cheap = vec![Step { at: 0, mode: None }, Step { at: 1, mode: None }];
    let dear = vec![Step { at: 1, mode: None }, Step { at: 0, mode: None }];
    // The trials over a sample (pre_570's at 35 files): the running order 3,736 rows of work against its price of
    // 1,718; the dear one cut at 7,601 against 12.7 M.
    put_trial(501, 1, &cheap, 3_736.0, 1_718.0, false);
    put_trial(501, 1, &dear, 7_601.0, 12_723_043.0, true);
    let n = note(&501).unwrap();
    assert!(n.tried.iter().all(|t| t.order != steps(&dear)), "a floor under the price is not a measure: {:?}", n.tried);
    // The line's choice over its rows left, priced a hundred times apart.
    let mut round = vec![Choice { key: 501, candidates: vec![Candidate { order: cheap.clone(), est: 10_000.0, steps: Vec::new(), crosses: false }, Candidate { order: dear.clone(), est: 1_000_000.0, steps: Vec::new(), crosses: false }], chosen: 0, why: "" }];
    choose(&mut round);
    assert_eq!(round[0].chosen, 0, "the dear order is not made the least by its cut trial");
    // An order measured under its price is not pulled up by a cut trial under its price.
    put_trial(502, 1, &cheap, 50.0, 100.0, false);
    put_trial(502, 1, &cheap, 80.0, 100.0, true);
    assert_eq!(note(&502).unwrap().tried[0].ratio, 0.5);
    // Floors over the price raise the kept ratio, and a lower floor after a higher one leaves it.
    put_trial(501, 1, &cheap, 3.0, 1.0, true);
    put_trial(501, 1, &cheap, 2.0, 1.0, true);
    let n = note(&501).unwrap();
    let t = n.tried.iter().find(|t| t.order == steps(&cheap)).unwrap();
    assert!((t.ratio - 3.0).abs() < 1e-9 && t.runs == 1, "a floor raises the ratio, never lowers it: {t:?}");
}

/// Decision 0271: a slow line is bounded on every path. One a trial cannot sample (pre_570: 0 of 423 lead rows done
/// in 201,431 rows of work) is planned again at its check; a line in a handoff is judged by it. At a replacement's
/// second cut, the order that goes on keeps a finite limit, from its own measured rate, or twice its work where it
/// has done no row.
#[test]
fn a_slow_line_is_bounded_on_every_path() {
    assert!(trials_on(), "the tests run with trials on");
    assert!(!measured_below(false, false), "a slow line no trial samples is planned again now");
    assert!(measured_below(true, false) && measured_below(false, true));
    let f = slow_factor();
    // The replacement goes on at 2 rows of work a row, having done 100, with 50 rows left.
    assert_eq!(limit_again(2.0, 100.0, 50.0, 300.0), 100.0 + f * 2.0 * 50.0);
    // The old order placed back starts again from no work.
    assert_eq!(limit_again(1.5, 0.0, 50.0, 300.0), f * 1.5 * 50.0);
    // Neither order has done a row: the one that goes on may double its work before the next comparison.
    assert_eq!(limit_again(f64::INFINITY, 201_431.0, 423.0, 201_431.0), 2.0 * 201_431.0);
    assert_eq!(limit_again(f64::INFINITY, 0.0, 423.0, 0.0), 2.0);
    // A replacement that starts its counts again (`base` 0) and is cut with no row done at each limit: the limit grows
    // with each cut, so a row that costs a million rows of work is reached within 20 cuts, never cut at 2 for ever.
    let (mut limit, mut cuts) = (2.0, 0);
    while limit < 1e6 {
        limit = limit_again(f64::INFINITY, 0.0, 209.0, limit);
        cuts += 1;
    }
    assert!(cuts <= 20, "{cuts} cuts");
    for (rate, base, left, work) in [(0.0, 0.0, 0.0, 0.0), (f64::INFINITY, 0.0, 0.0, 7.0), (1e9, 1e9, 1e9, 1e9)] {
        assert!(limit_again(rate, base, left, work).is_finite(), "no order goes on unlimited: {rate} {base} {left} {work}");
    }
}

/// Decision 0208: the path as the strata ran. s1 does the most work but ran as a job beside s2, which took longer:
/// the measured path is s0, s2, s3 (s3 waited on s2, ending last), not the predicted s0, s1, s3; the loop's thread
/// ran s0 then s2, so s2 also waited on s0 there. The measured path is reported; lines are noted by their work on
/// the predicted one (Q314: the seconds made every run's notes, and so its plans, the clock's).
#[test]
fn the_measured_critical_path_follows_what_each_stratum_waited_for() {
    let _serial = SERIAL.lock();
    let _own = own();
    let names: Vec<String> = ["s0", "s1", "s2", "s3"].map(String::from).to_vec();
    let producers = vec![rerail_blocks::vector![], rerail_blocks::vector![0], rerail_blocks::vector![0], rerail_blocks::vector![1, 2]];
    let timeline = vec![Some((0.0, 0.1, 0)), Some((0.1, 0.3, 1)), Some((0.12, 0.9, 0)), Some((0.95, 1.0, 0))];
    let m = measured_path(&producers, &timeline).unwrap();
    assert_eq!(m.strata, vec![0, 2, 3]);
    assert!((m.busy - (0.1 + 0.78 + 0.05)).abs() < 1e-9 && (m.waited - (0.02 + 0.05)).abs() < 1e-9 && (m.span - 1.0).abs() < 1e-9, "{m:?}");
    let line = |stratum: &str, key: PlanKey, work: f64, wall: f64| LineRun { stratum: stratum.into(), key, rule: key as u64, order: vec![(0, None), (1, None)], work, est: work, wall };
    let runs = vec![line("s1", 701, 500_000.0, 0.19), line("s2", 702, 20_000.0, 0.7), line("s3", 703, 20_000.0, 0.04)];
    let path = critical_timed(&names, &producers, &runs, Some(&timeline));
    assert_eq!(path.strata, vec![0, 1, 3], "predicted by work");
    let measured = path.measured.as_ref().unwrap();
    assert_eq!((measured.strata.clone(), measured.shared), (rerail_blocks::vector![0, 2, 3], 2));
    let noted: Vec<PlanKey> = path.lines.iter().map(|l| l.0).collect();
    assert_eq!(noted, vec![701], "the lines on the predicted path, by work (s3's is under the share): {:?}", path.lines);
    assert!(note(&702).is_none(), "s2 is off the predicted path, though the measured one waited on it");
    assert!((path.lines[0].1 - 500_000.0 / 520_000.0).abs() < 1e-9);
    // The same runs, timed otherwise, note the same.
    clear();
    let other = vec![Some((0.0, 0.1, 0)), Some((0.1, 0.9, 1)), Some((0.12, 0.2, 0)), Some((0.95, 1.0, 0))];
    let again = critical_timed(&names, &producers, &runs, Some(&other));
    assert_eq!(again.lines, path.lines);
    clear();
}

/// Decision 0209 §4: `h(a, b, c) :- r(f, a), r(f, b), r(f, c)` over a key of 100 values of one row and one of 300. A
/// fanout (sq / rows) prices the third atom as the second: 20.3 M rows. Its heavy values price each step by the
/// binding drawn through the atoms before it, so the third reads cube / sq a binding: Σ count³, 27.0 M, exact. (The
/// head reads `c`: one that did not would need one witness of the third atom a binding, Q240.)
#[test]
fn heavy_values_price_a_skewed_three_way_self_join_by_its_third_moment() {
    let p = parse(".decl r(f: number, x: number)\n.decl h(a: number, b: number, c: number)\nh(a, b, c) :- r(f, a), r(f, b), r(f, c).\n.output h\n").unwrap();
    let placed = body::Placed::whole(p.clone());
    let pf = placed.fields().unwrap();
    let inputs = Inputs { facts: "main.".into(), stats: "main.".into(), atoms: Some([0; 3]), native: BTreeSet::new(), batch: HashMap::new(), given: None, kept: BTreeSet::new() };
    let derived: HashSet<String> = derived_of(&p);
    let mut model = Model { shapes: Default::default(), docs_by_shift: false, analysis: Default::default(), stats: Stats::empty_of(&pf), ndv: Default::default(), docof: Default::default(), view_src: Default::default(), inputs: inputs.into(), derived: derived.iter().collect() };
    let counts: Vec<(i64, u64)> = (0..100).map(|v| (v, 1)).chain([(1000, 300)]).collect();
    let h = crate::code_rule_dsl::logic::plan::table::HeavyCol::of_counts(counts);
    model.stats.card.insert("r", h.rows);
    model.ndv.insert(("r", 0), h.ndv);
    model.stats.fan.insert(("r", 0), h.sq / h.rows);
    model.ndv.insert(("r", 1), h.rows);
    model.stats.fan.insert(("r", 1), 1.0);
    let b = body::nth(&p, 0);
    let last = |m: &Model| *m.plan_rule_step_rows(pf, &b, None).unwrap().1.last().unwrap();
    let by_fan = last(&model);
    assert!((by_fan / (h.sq * h.sq / h.rows) - 1.0).abs() < 0.01, "{by_fan}");
    let cube = h.cube;
    model.stats.heavy.insert(("r", 0), std::sync::Arc::new(h));
    let by_heavy = last(&model);
    assert!((by_heavy / cube - 1.0).abs() < 0.01, "{by_heavy} against {cube}");
}

/// Decision 0232: an order's work per lead row, by a walk of sampled bindings (`Walker`), is the work of running the
/// order, exactly where the sample holds every binding: a filter, a chain, and the atom closing a triangle
/// (`e(n, j)`, over two variables that two other atoms bound) each measured at the row's key. Two functions of one
/// size and one count of calls, with unlike edges among their nodes, have unlike work.
#[test]
fn an_orders_work_by_a_walk_is_its_run_through_a_triangle() {
    use crate::code_rule_dsl::logic::native::component::InRel;
    use crate::code_rule_dsl::logic::plan::{Step, Walker};
    use std::collections::HashMap;
    let p = parse(".decl r(f: number, x: number)\n.decl k(x: number, t: number)\n.decl e(a: number, b: number)\n.decl h(f: number, n: number)\nh(f, n) :- r(f, n), k(n, 1), r(f, m), k(m, 2), r(f, j), e(n, j), k(j, 3).\n.output h\n").unwrap();
    let rb = body::nth(&p, 0);
    // Two functions of 30 nodes: 3 calls (kind 1), 2 returns (kind 2), the rest identifiers (kind 3). Function 1's
    // calls have an edge to every node; function 2's, one each.
    let (mut r, mut k, mut e): (Vector<[i64; 2]>, Vector<[i64; 2]>, Vector<[i64; 2]>) = (rerail_blocks::vector::Vector::new(), rerail_blocks::vector::Vector::new(), rerail_blocks::vector::Vector::new());
    for f in [1i64, 2] {
        let nodes: Vector<i64> = (0..30).map(|i| f * 1000 + i).collect();
        for (i, &n) in nodes.iter().enumerate() {
            r.push([f, n]);
            k.push([n, if i < 3 { 1 } else if i < 5 { 2 } else { 3 }]);
        }
        for &c in &nodes[..3] {
            if f == 1 { for &j in &nodes { e.push([c, j]) } } else { e.push([c, nodes[10]]) }
        }
    }
    let rel = |rows: &[[i64; 2]]| InRel::from_flat(rows.iter().flatten().copied().collect(), rows.len(), vec![b'i'; 2]);
    let rels: HashMap<&str, std::sync::Arc<InRel>> = [("r", rel(&r)), ("k", rel(&k)), ("e", rel(&e))].into_iter().collect();
    let order: Vec<Step> = [3, 2, 0, 1, 4, 5, 6].into_iter().map(|at| Step { at, mode: None }).collect();
    // The order run by hand: every binding enumerated, each step adding the bindings it reads.
    let body_atoms = atoms(&p);
    let run = |start: [i64; 2]| -> f64 {
        let mut binds: Vec<HashMap<String, i64>> = vec![[("m".to_owned(), start[0])].into_iter().collect()];
        let mut work = 0.0;
        for s in order.iter().skip(1) {
            work += binds.len() as f64;
            let (rel, args) = body_atoms[s.at].as_ref().expect("an atom");
            let rows = match rel.as_str() { "r" => &r, "k" => &k, _ => &e };
            let mut next = Vec::new();
            for b in &binds {
                for row in rows.iter() {
                    let mut nb = b.clone();
                    let ok = args.iter().zip(row).all(|(t, &v)| match t {
                        Arg::Int(i) => *i == v,
                        Arg::Var(x) => match nb.get(x.as_str()) { Some(&w) => w == v, None => { nb.insert(x.clone(), v); true } },
                        Arg::Other => true,
                    });
                    if ok { next.push(nb) }
                }
            }
            binds = next;
        }
        // Decision 0273: and the rows the last step makes, as the engine counts a line's work.
        work + binds.len() as f64
    };
    let walker = Walker::new(&rb, 3, 1 << 16, &|n| rels.get(n).cloned(), &|_| None, &|_, _| None);
    for f in [1i64, 2] {
        let start = [f * 1000 + 3, 2];
        assert_eq!(walker.work(&order, &[rerail_blocks::vector::Vector::from(&start[..])]), run(start), "function {f}");
    }
    let (w1, w2) = (walker.work(&order, &[rerail_blocks::vector![1003, 2]]), walker.work(&order, &[rerail_blocks::vector![2003, 2]]));
    // The same size and calls; the difference is the edges the triangle's atom passes: 90 in function 1, 3 in 2.
    // And the rows they make (decision 0273): 75 in function 1, 3 in 2.
    assert_eq!((w1, w2), (290.0, 131.0), "the triangle's edges, measured at the key");
    // A narrow walk (16 bindings a step, of up to 90) is unbiased: its mean over walks is the work.
    let narrow = Walker::new(&rb, 3, 16, &|n| rels.get(n).cloned(), &|_| None, &|_, _| None);
    let walks = 400;
    let est = (0..walks).map(|_| narrow.work(&order, &[rerail_blocks::vector![1003, 2]])).sum::<f64>() / walks as f64;
    assert!((est / w1 - 1.0).abs() < 0.05, "{est} against {w1}");
    // Decision 0236: narrower still (2 bindings a step, 32 before checks), the triangle's 90 edges pass the probes'
    // limit and are drawn by position (`InRel::probe_sample`); the mean is still the work.
    let thin = Walker::new(&rb, 3, 2, &|n| rels.get(n).cloned(), &|_| None, &|_, _| None);
    let est = (0..2000).map(|_| thin.work(&order, &[rerail_blocks::vector![1003, 2]])).sum::<f64>() / 2000.0;
    assert!((est / w1 - 1.0).abs() < 0.05, "{est} against {w1}");
}

/// A walk plans each step's probes before it probes (`Reuse`): from whether the step's key reads the binding, and
/// the planner's distinct values of the columns that bound it.
#[test]
fn a_walks_step_reuses_its_probes_as_planned() {
    use crate::code_rule_dsl::logic::plan::Reuse;
    assert_eq!(Reuse::plan(false, None, 100), Reuse::Once, "a key of constants alone, or of variables the walk does not bind");
    assert_eq!(Reuse::plan(true, Some(10.0), 100), Reuse::ByKey(10), "100 bindings of 10 keys");
    assert_eq!(Reuse::plan(true, Some(60.0), 100), Reuse::Each, "fewer than two bindings a key: no map");
    assert_eq!(Reuse::plan(true, None, 100), Reuse::Each, "no count of the key's values");
}

/// The steps' plans on a walk of 100 bindings, each through a negation `!d(…, _)` of 500 rows a key, every binding
/// reaching it and none passing it:
/// - `!d(7, _)` reads no variable (`reexport`'s `!declared_fq(fq)`: its key empty, it read the same 80 K rows on
///   each of 2,048 probes): one probe, 99 answered;
/// - `!d(g, _)`, `g` from a column of 2 values: a probe a value, 98 answered;
/// - `!d(a, _)`, `a` from a column of 100: a probe a binding, none kept.
#[test]
fn a_walks_step_probes_once_a_key_its_plan_repeats() {
    use crate::code_rule_dsl::logic::native::component::InRel;
    use crate::code_rule_dsl::logic::plan::{Step, Walker};
    use std::collections::HashMap;
    let s_rows: Vec<i64> = (0..100).flat_map(|a| [a, 7 + a % 2]).collect();
    let d_rows: Vec<i64> = (0..500).flat_map(|y| [7, y]).chain((0..500).flat_map(|y| [8, y])).chain((0..100).flat_map(|a| [a, 0])).collect();
    let rels: HashMap<&str, std::sync::Arc<InRel>> = [
        ("s", InRel::from_flat(s_rows.iter().copied().collect(), 100, vec![b'i'; 2])),
        ("d", InRel::from_flat(d_rows.iter().copied().collect(), 1100, vec![b'i'; 2])),
    ].into_iter().collect();
    let ndv = |r: &str, c: usize| (r == "s").then_some([100.0, 2.0][c]);
    let starts: Vec<Vector<i64>> = (0..100).map(|i| rerail_blocks::vector![s_rows[2 * i], s_rows[2 * i + 1]]).collect();
    let order: Vec<Step> = [0, 1].into_iter().map(|at| Step { at, mode: None }).collect();
    for (neg, hits) in [("d(7, _)", 99), ("d(g, _)", 98), ("d(a, _)", 0)] {
        let p = parse(&format!(".decl s(a: number, g: number)\n.decl d(x: number, y: number)\n.decl h(a: number)\nh(a) :- s(a, g), !{neg}.\n.output h\n")).unwrap();
        let rb = body::nth(&p, 0);
        let walker = Walker::new(&rb, 0, 1 << 10, &|n| rels.get(n).cloned(), &|_| None, &ndv);
        let work = walker.work(&order, &starts);
        assert!((work - 1.0).abs() < 1e-9, "{neg}: every binding reaches the negation, none passes it: {work}");
        assert_eq!(walker.repeats(), vec![(1, 100, hits)], "{neg}");
    }
}

/// Decision 0236: a probe with more candidates than its limit reads that many, drawn by position, and estimates its
/// matches from their share; with fewer, it reads them all and is exact.
#[test]
fn a_sampled_probe_reads_its_limit_and_estimates_its_matches() {
    use crate::code_rule_dsl::logic::native::component::InRel;
    // Key 7: 10,000 rows, every fourth of kind 1. Key 8: 50 rows, all kind 1.
    let mut rows: Vector<i64> = rerail_blocks::vector::Vector::new();
    for i in 0..10_000i64 { rows.extend([7, i, (i % 4 == 0) as i64]) }
    for i in 0..50i64 { rows.extend([8, i, 1]) }
    let rel = InRel::from_flat(rows, 10_050, vec![b'i'; 3]);
    let mut seed = 0x5eed_u64;
    let mut draw = || { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; seed };
    let mut seen = 0;
    assert_eq!(rel.probe_sample(&[0], &[8], 64, &mut draw, &mut |_| seen += 1), 50.0);
    assert_eq!(seen, 50, "all of a small probe's matches");
    let (mut sum, mut seen) = (0.0, 0);
    for _ in 0..200 { sum += rel.probe_sample(&[0], &[7], 64, &mut draw, &mut |_| seen += 1) }
    assert_eq!(seen, 200 * 64, "the limit's rows, not the key's");
    assert!((sum / 200.0 / 10_000.0 - 1.0).abs() < 0.01, "{}", sum / 200.0);
    // Two columns: the index's candidates are the key's rows of kind 1; a quarter of key 7's.
    let mut sum = 0.0;
    for _ in 0..200 { sum += rel.probe_sample(&[2, 0], &[1, 7], 64, &mut draw, &mut |row| assert_eq!((row(0), row(2)), (7, 1))) }
    assert!((sum / 200.0 / 2_500.0 - 1.0).abs() < 0.03, "{}", sum / 200.0);
}

/// Decision 0243: a background search walks its orders over the line's relations as its request kept them
/// (`WalkSnap`), each from its own lead: their walked work over the line is the work of running each from every one
/// of its lead's rows, exactly where the samples hold every row, and it ranks them where their prices misled.
#[test]
fn a_background_search_ranks_its_orders_by_their_walked_work_over_the_line() {
    use crate::code_rule_dsl::logic::native::component::InRel;
    use crate::code_rule_dsl::logic::plan::{Step, WalkSnap};
    use std::collections::HashMap;
    let p = parse(".decl r(f: number, x: number)\n.decl k(x: number, t: number)\n.decl e(a: number, b: number)\n.decl h(f: number, n: number)\nh(f, n) :- r(f, n), k(n, 1), r(f, m), k(m, 2), r(f, j), e(n, j), k(j, 3).\n.output h\n").unwrap();
    let rb = body::nth(&p, 0);
    // The triangle's functions (decision 0232's test): 30 nodes each, 3 calls, 2 returns; function 1's calls have an
    // edge to every node, function 2's one each.
    let (mut r, mut k, mut e): (Vector<[i64; 2]>, Vector<[i64; 2]>, Vector<[i64; 2]>) = (rerail_blocks::vector::Vector::new(), rerail_blocks::vector::Vector::new(), rerail_blocks::vector::Vector::new());
    for f in [1i64, 2] {
        let nodes: Vector<i64> = (0..30).map(|i| f * 1000 + i).collect();
        for (i, &n) in nodes.iter().enumerate() {
            r.push([f, n]);
            k.push([n, if i < 3 { 1 } else if i < 5 { 2 } else { 3 }]);
        }
        for &c in &nodes[..3] {
            if f == 1 { for &j in &nodes { e.push([c, j]) } } else { e.push([c, nodes[10]]) }
        }
    }
    let table = |rel: &str| -> &Vector<[i64; 2]> { match rel { "r" => &r, "k" => &k, _ => &e } };
    // An order run by hand from every row of its lead, each step adding the bindings it reads.
    let body_atoms = atoms(&p);
    let run = |order: &[usize]| -> f64 {
        let lead = body_atoms[order[0]].as_ref().expect("an atom");
        let bind = |b: &HashMap<String, i64>, args: &[Arg], row: &[i64; 2]| -> Option<HashMap<String, i64>> {
            let mut nb = b.clone();
            for (t, &v) in args.iter().zip(row) {
                match t {
                    Arg::Int(i) if *i != v => return None,
                    Arg::Var(x) => match nb.get(x.as_str()) { Some(&w) if w != v => return None, Some(_) => {}, None => { nb.insert(x.clone(), v); } },
                    _ => {}
                }
            }
            Some(nb)
        };
        let mut binds: Vec<HashMap<String, i64>> = table(&lead.0).iter().filter_map(|row| bind(&HashMap::new(), &lead.1, row)).collect();
        let mut work = 0.0;
        for &at in &order[1..] {
            work += binds.len() as f64;
            let (rel, args) = body_atoms[at].as_ref().expect("an atom");
            binds = binds.iter().flat_map(|b| table(rel).iter().filter_map(|row| bind(b, args, row)).collect::<Vec<_>>()).collect();
        }
        // Decision 0273: and the rows the last step makes.
        work + binds.len() as f64
    };
    let rel = |rows: &[[i64; 2]]| InRel::from_flat(rows.iter().flatten().copied().collect(), rows.len(), vec![b'i'; 2]);
    let snap = WalkSnap { rels: [("r", rel(&r)), ("k", rel(&k)), ("e", rel(&e))].into_iter().map(|(n, x)| (n.to_owned(), x)).collect(), syms: HashMap::new(), delta: None, heavy: HashMap::new(), ndv: HashMap::new() };
    let steps = |o: &[usize]| -> Vec<Step> { o.iter().map(|&at| Step { at, mode: None }).collect() };
    // From the returns, and from every node; the second priced as if far cheaper, and the order that ran.
    let (good, poor) = ([3usize, 2, 0, 1, 4, 5, 6], [0usize, 5, 6, 4, 2, 3, 1]);
    // And the good order with its lead and first check swapped: from every node, the returns' check first.
    let checked = [2usize, 3, 0, 1, 4, 5, 6];
    let found = snap.walk(&rb, None, &steps(&poor), vec![(steps(&poor), 1.0), (steps(&good), 100.0), (steps(&checked), 50.0)], &|| false);
    let of = |o: &[usize]| found.orders.iter().find(|w| w.0 == steps_of(o)).map(|w| w.1);
    assert_eq!(of(&checked), Some(run(&checked)), "from the lead's rows past its check, with the check's work");
    let (ran, best) = (found.walked.expect("walked"), found.orders.iter().min_by(|a, b| a.1.total_cmp(&b.1)).expect("orders"));
    assert_eq!(best.0, steps_of(&good), "the walks rank the orders");
    // The good order's samples hold every binding: exact. The poor one's expansions pass the walk's width, and are
    // sampled.
    assert_eq!(best.1, run(&good), "the good order's work over the line, from every row of its lead");
    assert!((ran / run(&poor) - 1.0).abs() < 0.05, "{ran} against {}", run(&poor));
    // The poor order does 3.5 times the good one's work: the rows they both make (decision 0273) narrow the ratio.
    assert!(ran > 3.0 * best.1, "{ran} against {}", best.1);
}

#[test]
fn a_background_walk_splits_its_lead_rows_by_a_heavy_key() {
    use crate::code_rule_dsl::logic::native::component::InRel;
    use crate::code_rule_dsl::logic::plan::{Step, WalkSnap};
    use std::collections::HashMap;
    // From the calls: each call's function, then the function's nodes, then their kinds.
    let p = parse(".decl r(f: number, x: number)\n.decl k(x: number, t: number)\n.decl h(f: number, n: number)\nh(f, n) :- k(n, 1), r(f, n), r(f, m), k(m, 2).\n.output h\n").unwrap();
    let rb = body::nth(&p, 0);
    // 1,000 functions of 30 nodes with 5 calls, and 2 of 2,000 nodes with 50: 2% of the calls, 56% of the work.
    let (mut r, mut k): (Vector<[i64; 2]>, Vector<[i64; 2]>) = (rerail_blocks::vector::Vector::new(), rerail_blocks::vector::Vector::new());
    let mut add = |f: i64, nodes: i64, calls: i64| for i in 0..nodes {
        r.push([f, f * 10_000 + i]);
        k.push([f * 10_000 + i, if i < calls { 1 } else { 2 }]);
    };
    for f in 1..=1000 { add(f, 30, 5) }
    for f in [5001, 5002] { add(f, 2000, 50) }
    // Work by step after the lead: each call's function, each call's function's nodes, and their kinds; and the rows
    // the last step makes, each call's function's nodes of kind 2 (decision 0273).
    let truth = 5100.0 + 5100.0 + (1000.0 * 5.0 * 30.0 + 2.0 * 50.0 * 2000.0) + (1000.0 * 5.0 * 25.0 + 2.0 * 50.0 * 1950.0);
    let rel = |rows: &[[i64; 2]]| InRel::from_flat(rows.iter().flatten().copied().collect(), rows.len(), vec![b'i'; 2]);
    // The function column's heavy values: both large functions, and some of the rest (their rows tie).
    let heavy: Vector<i64> = [5001, 5002].into_iter().chain(1..=10).collect();
    let snap = WalkSnap { rels: [("r", rel(&r)), ("k", rel(&k))].into_iter().map(|(n, x)| (n.to_owned(), x)).collect(), syms: HashMap::new(), delta: None, heavy: [(("r".to_owned(), 0), heavy)].into_iter().collect(), ndv: HashMap::new() };
    let order: Vec<Step> = [0usize, 1, 2, 3].iter().map(|&at| Step { at, mode: None }).collect();
    let st = snap.starts(&rb, &order, None).expect("measured");
    let (hot, n) = st.hot.as_ref().expect("split by the function's heavy values");
    // The heavy values' calls: the large functions' 100, and 5 for each of the 10 others.
    assert!((n / 150.0 - 1.0).abs() < 0.15, "{n} hot calls, {} drawn", hot.len());
    assert!(hot.len() >= 64, "{} hot rows to walk", hot.len());
    let found = snap.walk(&rb, None, &order, vec![(order.clone(), 1.0)], &|| false);
    let walked = found.walked.expect("walked");
    let plain = WalkSnap { heavy: HashMap::new(), ..snap };
    let unsplit = plain.walk(&rb, None, &order, vec![(order.clone(), 1.0)], &|| false).walked.expect("walked");
    // Split, 1.07 of the work; drawn whole, 0.88 (with the rows made, decision 0273; 1.08 and 0.89 without them, and
    // 1.76 unsplit before decision 0247 thinned by each step's size).
    assert!((walked / truth - 1.0).abs() < 0.15, "{walked} against {truth}");
    assert!((unsplit / truth - 1.0).abs() < 0.15, "unsplit {unsplit} against {truth}");
}

#[test]
fn a_walk_past_a_rare_check_starts_from_the_checks_rows() {
    use crate::code_rule_dsl::logic::native::component::InRel;
    use crate::code_rule_dsl::logic::plan::{Step, WalkSnap};
    use std::collections::HashMap;
    // From every node, a check on a kind 10 nodes of 30,000 have, then the function's nodes and their kinds.
    let p = parse(".decl r(f: number, x: number)\n.decl k(x: number, t: number)\n.decl h(f: number, n: number)\nh(f, n) :- r(f, n), k(n, 9), r(f, m), k(m, 2).\n.output h\n").unwrap();
    let rb = body::nth(&p, 0);
    let (mut r, mut k): (Vector<[i64; 2]>, Vector<[i64; 2]>) = (rerail_blocks::vector::Vector::new(), rerail_blocks::vector::Vector::new());
    for f in 1..=1000i64 {
        for i in 0..30 {
            let n = f * 100 + i;
            r.push([f, n]);
            k.push([n, if i == 0 && f <= 10 { 9 } else if i < 20 { 2 } else { 3 }]);
        }
    }
    let rel = |rows: &[[i64; 2]]| InRel::from_flat(rows.iter().flatten().copied().collect(), rows.len(), vec![b'i'; 2]);
    let snap = WalkSnap { rels: [("r", rel(&r)), ("k", rel(&k))].into_iter().map(|(n, x)| (n.to_owned(), x)).collect(), syms: HashMap::new(), delta: None, heavy: HashMap::new(), ndv: HashMap::new() };
    let order: Vec<Step> = [0usize, 1, 2, 3].iter().map(|&at| Step { at, mode: None }).collect();
    // Decision 0248: the draw of 8,192 rows finds about 3 past the check, too few to measure; through the check's 10
    // rows, every lead row past it is found.
    let found = snap.walk(&rb, None, &order, vec![(order.clone(), 1.0)], &|| false);
    // Each node read by the check; the 10 past it, read by the function's step; their functions' 30 nodes each; and
    // the 19 of kind 2 of each that the last step makes (decision 0273).
    assert_eq!(found.walked, Some(30_000.0 + 10.0 + 300.0 + 190.0));
}

#[test]
fn a_wildcard_in_a_check_is_no_column_of_its_probe() {
    use crate::code_rule_dsl::logic::native::component::InRel;
    use crate::code_rule_dsl::logic::plan::{Step, WalkSnap};
    use std::collections::HashMap;
    // 100 functions of 10 nodes; half the nodes have a kind, whatever it is (`k(n, _)`).
    let p = parse(".decl r(f: number, x: number)\n.decl k(x: number, t: number)\n.decl h(f: number, m: number)\nh(f, m) :- r(f, n), k(n, _), r(f, m).\n.output h\n").unwrap();
    let rb = body::nth(&p, 0);
    let (mut r, mut k): (Vector<[i64; 2]>, Vector<[i64; 2]>) = (rerail_blocks::vector::Vector::new(), rerail_blocks::vector::Vector::new());
    for f in 1..=100i64 {
        for i in 0..10 {
            let n = f * 100 + i;
            r.push([f, n]);
            if i < 5 { k.push([n, 7 + i]); }
        }
    }
    let rel = |rows: &[[i64; 2]]| InRel::from_flat(rows.iter().flatten().copied().collect(), rows.len(), vec![b'i'; 2]);
    let snap = WalkSnap { rels: [("r", rel(&r)), ("k", rel(&k))].into_iter().map(|(n, x)| (n.to_owned(), x)).collect(), syms: HashMap::new(), delta: None, heavy: HashMap::new(), ndv: HashMap::new() };
    let order: Vec<Step> = [0usize, 1, 2].iter().map(|&at| Step { at, mode: None }).collect();
    // The check reads every node and passes half; the function's step reads those 500, and makes their functions'
    // 10 nodes each (decision 0273). Probed with the wildcard's column keyed by a value, no node passed it.
    let found = snap.walk(&rb, None, &order, vec![(order.clone(), 1.0)], &|| false);
    // Weighted bindings sum in floating point.
    assert!(found.walked.is_some_and(|w| (w - 6_500.0).abs() < 1e-6), "{:?}", found.walked);
}

fn steps_of(o: &[usize]) -> Vec<StoredStep> {
    o.iter().map(|&at| (at as u16, None)).collect()
}

#[test]
fn a_maintenance_rule_starts_from_its_source_rules_order() {
    use crate::code_rule_dsl::logic::plan::body::{Placed, RuleKey, Versions};
    use crate::code_rule_dsl::logic::plan::{Step, source_order};
    use crate::code_rule_dsl::logic::program_image::{Builder, T};
    // The run's version: `h(x, y) :- e(x, y), q(y)`. Its form (decision 0241) holds an overdelete of `e`'s position,
    // written as `maintain::write_ir` writes it: the source's literals, `e`'s over its lost rows, and a test the
    // rewrite adds.
    let p = parse(".decl e(x: number, y: number)\n.decl q(y: number)\n.decl h(x: number, y: number)\nh(x, y) :- e(x, y), q(y).\n.decl a(x: number)\n.decl c(y: number, z: number)\n.decl g(x: number, z: number)\ng(x, z) :- a(x), e(x, y), c(y, z).\n.output h\n.output g\n").unwrap();
    let placed = Placed::whole(p.clone());
    let src_id = placed.id(0);
    let mut b = Builder::under(&placed.v);
    let (x, y) = (T::Var("x"), T::Var("y"));
    b.rule().head("h__del", &[x.clone(), y.clone()]).atom("q", std::slice::from_ref(&y)).atom("e__minus", &[x.clone(), y.clone()]).not("h__old", &[x.clone(), y.clone()]).source(src_id).finish().unwrap();
    // A rule written with no source has no origin.
    b.rule().head("h__ins", &[x.clone(), y.clone()]).atom("e__plus", &[x.clone(), y.clone()]).atom("q", std::slice::from_ref(&y)).finish().unwrap();
    // An insert of `g`'s first position, its delta `a__plus`.
    let z = T::Var("z");
    b.rule().head("g__ins", &[x.clone(), z.clone()]).atom("a__plus", std::slice::from_ref(&x)).atom("e", &[x.clone(), y.clone()]).atom("c", &[y.clone(), z.clone()]).source(placed.id(1)).finish().unwrap();
    let (form, _) = b.finish().unwrap();
    let mut vs = Versions::of_placed(placed);
    let k = vs.push(Placed::whole(form));
    let del = vs.at(RuleKey::new(k, 0));
    let src = del.origin().expect("the overdelete's source rule");
    assert_eq!(src.rel(src.head()), "h");
    assert!(vs.at(RuleKey::new(k, 1)).origin().is_none());
    // `q(y)` is the source's second literal, `e__minus(x, y)` its first's lost rows; `!h__old(x, y)` is no source's.
    let map = del.source_map(&src);
    assert_eq!(map, vec![Some(1), Some(0), None]);
    // A seed keeps the source's lead: the source ran `e` first, then `q`, so the overdelete runs `e__minus` where `e`
    // stood, tests `h__old` as soon as that binds its terms, then joins `q`.
    let steps = |o: &[usize]| o.iter().map(|&at| Step { at, mode: None }).collect::<Vec<_>>();
    let got = source_order(&del, &src, &map, &steps(&[0, 1]), None).expect("an order");
    assert_eq!(got.iter().map(|s| s.at).collect::<Vec<_>>(), vec![1, 2, 0]);
    let got = source_order(&del, &src, &map, &steps(&[1, 0]), None).expect("an order");
    assert_eq!(got.iter().map(|s| s.at).collect::<Vec<_>>(), vec![0, 1, 2]);
    // With a delta, the delta leads.
    let got = source_order(&del, &src, &map, &steps(&[0, 1]), Some(0)).expect("an order");
    assert_eq!(got.iter().map(|s| s.at).collect::<Vec<_>>(), vec![0, 1, 2]);
    // `g`'s source ran `c` first, then `e`, then `a`. Led by its delta `a__plus(x)`, the insert joins `e(x, y)`, which
    // shares `x`, before `c(y, z)`, which shares nothing yet: no cross product while a connected join remains.
    let ins = vs.at(RuleKey::new(k, 2));
    let gsrc = ins.origin().expect("the insert's source rule");
    let gmap = ins.source_map(&gsrc);
    assert_eq!(gmap, vec![Some(0), Some(1), Some(2)]);
    let got = source_order(&ins, &gsrc, &gmap, &steps(&[2, 1, 0]), Some(0)).expect("an order");
    assert_eq!(got.iter().map(|s| s.at).collect::<Vec<_>>(), vec![0, 1, 2]);
}

/// A running line against its order's step rows (`step_miss`): the widest step blown up past `slow_factor` (8) times
/// its price, a step far under a high price, each per row the lead step made; noise and misaligned steps left alone.
#[test]
fn a_line_misses_its_step_rows_by_a_blow_up_or_an_over_estimate() {
    use super::{Miss, step_miss};
    // As priced: no miss.
    assert_eq!(step_miss(&[100.0, 1_000.0, 500.0], &[(0, 100), (100, 1_000), (1_000, 500)], 250.0), None);
    // Part way through its lead rows, in proportion: no miss.
    assert_eq!(step_miss(&[1_000.0, 8_000.0], &[(0, 100), (100, 800)], 250.0), None);
    // The widest step priced at 200 rows made 50,000: blown up (past 8 x a search's 250 too).
    assert_eq!(step_miss(&[100.0, 200.0, 100.0], &[(0, 100), (100, 200), (200, 50_000)], 250.0), Some(Miss::Wide { est: 200.0, ran: 50_000.0 }));
    // 21 lead rows of 3,265 made 33,877 where the whole order was priced at 69,024 (corpus0's `rr_diagnostic` lines):
    // a few lead rows are not a sample of them, so not judged; past 8 x the whole order's price they are.
    assert_eq!(step_miss(&[3_265.0, 2_979.0, 69_024.0], &[(0, 21), (21, 21), (21, 33_877)], 250.0), None);
    assert_eq!(
        step_miss(&[3_265.0, 2_979.0, 69_024.0], &[(0, 21), (21, 21), (21, 600_000)], 250.0),
        Some(Miss::Wide { est: 21.0 / 3_265.0 * 69_024.0, ran: 600_000.0 })
    );
    // Under 8 x a search's work, a blow-up costs less than replanning it: left.
    assert_eq!(step_miss(&[100.0, 10.0], &[(0, 100), (100, 1_500)], 250.0), None);
    // A step priced at 1,000 rows a binding (100,000 rows) made 5 a binding: over-estimated.
    assert_eq!(step_miss(&[100.0, 100_000.0, 10.0], &[(0, 100), (100, 500), (500, 10)], 250.0), Some(Miss::Over { at: 1, est: 1_000.0, ran: 5.0 }));
    // The expansion before it priced as it came; the last step priced to multiply by 4, it cut to 1 in 100: over.
    assert_eq!(
        step_miss(&[100.0, 50_000.0, 200_000.0], &[(0, 100), (100, 50_000), (50_000, 500)], 250.0),
        Some(Miss::Over { at: 2, est: 4.0, ran: 0.01 })
    );
    // Entered with 10 bindings only: noise, not judged.
    assert_eq!(step_miss(&[10.0, 100_000.0], &[(0, 10), (10, 5)], 250.0), None);
    // Steps that are not the order's one for one, or no lead rows yet: not judged.
    assert_eq!(step_miss(&[100.0, 100_000.0], &[(0, 100)], 250.0), None);
    assert_eq!(step_miss(&[100.0, 100_000.0], &[(0, 0), (0, 0)], 250.0), None);
}

/// Clears the test's own memo (`own`), in the middle of a test: its relations keep their numbers.
fn clear() {
    let joins = joins();
    *joins.memo.write() = Memo::default();
    joins.noted.store(false, Relaxed);
    joins.exact.store(false, Relaxed);
    joins.requests.lock().clear();
}

/// A shared object of the test's own, so its memo is empty and no other test's (decision 0442).
fn own() -> impl Drop {
    crate::code_rule_dsl::logic::profile::within(crate::code_rule_dsl::logic::profile::Shared::new())
}

/// Q314: a chunk's writes enter the run's memo when it is filed, each line's in the order the chunk wrote them; the
/// order its jobs wrote different lines in (the threads') changes nothing, and until it is filed the run's memo is as
/// it was.
#[test]
fn a_chunks_notes_enter_the_memo_at_its_filing_whatever_its_threads_order() {
    let _serial = SERIAL.lock();
    let _own = own();
    let o = |a: u16| vec![(a, None), (a + 1, None)];
    let tried = |key: PlanKey, a: u16, ratio: f64| Op::Tried { key, rule: key as u64, order: o(a), ratio, weight: TRIAL_WEIGHT };
    let ops = vec![tried(801, 0, 2.0), tried(802, 0, 3.0), tried(801, 0, 8.0), Op::Slow { key: 802, rule: 802, order: o(0), est: 10.0, ran: 90.0 }, tried(801, 2, 0.5)];
    let rows = || [801, 802].map(|k| note(&k).map(|n| note_row(k, Section::of(&n).get())));
    let chunk = chunk_memo(&snapshot());
    for op in &ops {
        op.apply(&mut chunk.memo.write());
        chunk.ops.lock().push(op.clone());
    }
    assert_eq!(rows(), [None, None], "the run's memo is unchanged until the chunk is filed");
    file_ops(ops_of(&chunk));
    let filed = rows();
    assert!(filed.iter().all(Option::is_some));
    // The same writes, the lines interleaved otherwise (each line's own in its order).
    clear();
    let mut other: Vec<Op> = ops.iter().filter(|op| op.key() == 802).cloned().collect();
    other.extend(ops.iter().filter(|op| op.key() == 801).cloned());
    file_ops(other);
    assert_eq!(rows(), filed);
    clear();
}

/// Decision 0243, as `WalkSnap::take` keeps it: a request holds its line's relations, never a view held in place
/// (`hold_view_in_place`), whose rows are its source's: held, it held the source whole, and a batch's view the chunk's
/// every relation, in its block of sources, until the search ran (61 MB at a 300-file run's peak, on the M3). A line
/// reading a view is priced; a negated view is not held, and the line is walked over the rest.
#[test]
fn a_held_walk_never_holds_a_view_in_place() {
    use crate::code_rule_dsl::logic::native::{self, component};
    use crate::code_rule_dsl::logic::plan::WalkSnap;
    let path = crate::code_rule_dsl::fixtures::temp();
    let _store = crate::content_store::ContentStore::open(&path).unwrap();
    let db = rusqlite::Connection::open(&path).unwrap();
    native::register(&db).unwrap();
    native::register_symbols(&db).unwrap();
    component::retain(&db, "r", vec![rerail_blocks::vector![1, 2], rerail_blocks::vector![2, 3]], vec![b'i'; 2]).unwrap();
    let source = component::columns_source(vec!["a".into(), "b".into()], vec![Some(rerail_blocks::vector![2, 3]), Some(rerail_blocks::vector![5, 6])], rerail_blocks::order::Order::on(0, &[]));
    component::hold_view_in_place(&db, "v", std::sync::Arc::clone(&source), rerail_blocks::vector![0, 1], vec![b'i'; 2]);
    let held = |rule: &str| -> Option<Vec<String>> {
        let p = parse(&format!(".decl r(x: number, y: number)\n.decl v(x: number, y: number)\n.decl h(x: number)\n{rule}\n.output h\n")).unwrap();
        let b = body::nth(&p, 0);
        let snap = WalkSnap::take(crate::code_rule_dsl::facts::vtab::Db::of(&db), "h", 0, &b, None, &|_, _| None, &|_, _| None)?;
        let mut rels: Vec<String> = snap.rels.into_keys().collect();
        rels.sort();
        Some(rels)
    };
    assert_eq!(held("h(x) :- r(x, y), r(y, _)."), Some(vec!["r".to_owned()]), "a line of held relations is held");
    assert_eq!(held("h(x) :- r(x, y), v(y, _)."), None, "a line reading a view is priced, not held");
    assert_eq!(held("h(x) :- r(x, y), !v(y, y)."), Some(vec!["r".to_owned()]), "a negated view is not held");
    // The view's source is held by the run alone: no request keeps it.
    assert_eq!(std::sync::Arc::strong_count(&source), 2, "the run's view and this test's");
}
