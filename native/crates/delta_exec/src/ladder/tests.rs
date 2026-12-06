//! The ladder's tests on the CPU's twins: the oracle's own (hand-computed rows), R0 (the programs J3 and J4 checked
//! against their own oracles, through the ladder's), and each rung's grid.

use super::check::{R0_PROGRAMS, grid_case, laws_against, program_case};
use super::draw::Rng;
use super::spec::{NoTexts, parse};
use crate::contract::Bench;
use crate::sym::Atoms;
use std::collections::{BTreeMap, BTreeSet};

fn rows(rs: &[&[i64]]) -> BTreeSet<Vec<i64>> {
    rs.iter().map(|r| r.to_vec()).collect()
}

fn db(rels: &[(&str, &[&[i64]])]) -> super::spec::Db {
    rels.iter().map(|(n, rs)| (n.to_string(), rows(rs))).collect()
}

/// The oracle by hand: a join, a projection's counts, a filter, a negation, a wildcard and a repeated variable.
#[test]
fn the_oracle_joins_counts_filters_and_negates() {
    let p = parse("q(x, z) :- e(x, y), e(y, z).\np(x) :- e(x, y), !f(y, _), x != 2.\nr(x, x) :- e(x, x).\ns(x, y, 7) :- e(x, y), g(_).\n").unwrap();
    let e = p.eval(&db(&[("e", &[&[1, 2], &[2, 3], &[1, 3], &[3, 3]]), ("f", &[&[3, 0]]), ("g", &[&[5], &[6]])]), &NoTexts::default()).unwrap();
    assert_eq!(e.rows["q"], rows(&[&[1, 3], &[2, 3], &[3, 3]]));
    // q(1, 3) twice: through 2 and through 3.
    assert_eq!(e.counts["q"], [(vec![1, 3], 2), (vec![2, 3], 1), (vec![3, 3], 1)].into_iter().collect::<BTreeMap<_, _>>());
    // e(1, 2): 2 has no f; e(2, 3): x = 2; e(1, 3), e(3, 3): 3 has.
    assert_eq!(e.rows["p"], rows(&[&[1]]));
    assert_eq!(e.counts["p"], [(vec![1], 1)].into_iter().collect::<BTreeMap<_, _>>());
    assert_eq!(e.rows["r"], rows(&[&[3, 3]]));
    assert!(!p.counted("r"), "a head that reads every variable is a set head");
    // `g(_)` projects g's column away: s is counted, each of g's two rows a derivation of each of its rows.
    assert_eq!(e.rows["s"], rows(&[&[1, 2, 7], &[2, 3, 7], &[1, 3, 7], &[3, 3, 7]]));
    assert!(p.counted("s"));
    assert!(e.counts["s"].values().all(|&c| c == 2), "{:?}", e.counts["s"]);
}

/// The oracle's levels: a closure's rows by the pass that made them, the ring's, and a witness only from below.
#[test]
fn the_oracle_levels_a_closure_and_finds_witnesses_from_below() {
    let p = parse("q(x, y) :- e(x, y).\nq(x, z) :- q(x, y), e(y, z).\n").unwrap();
    // x → 1 → 2 → 3 → 1: a ring entered from 0.
    let input = db(&[("e", &[&[0, 1], &[1, 2], &[2, 3], &[3, 1]])]);
    let e = p.eval(&input, &NoTexts::default()).unwrap();
    assert!(p.recursive("q") && !p.counted("q"));
    let l = &e.levels["q"];
    assert_eq!((l[&vec![0, 1]], l[&vec![0, 2]], l[&vec![0, 3]]), (1, 2, 3));
    assert_eq!(l[&vec![1, 1]], 3, "1 → 2 → 3 → 1");
    // With e(0, 1) gone, q(0, 1)'s other derivation reads q(0, 3), of a higher level: no witness from below.
    let mut after = input.clone();
    after.get_mut("e").unwrap().remove(&vec![0, 1]);
    let mut db_after = e.rows.clone();
    db_after.insert("e".into(), after["e"].clone());
    assert!(p.witness("q", &[0, 1], 1, &db_after, &e.levels, &NoTexts::default()).is_none(), "the ring keeps no support from below");
    assert!(p.witness("q", &[1, 2], 1, &db_after, &e.levels, &NoTexts::default()).is_some(), "e(1, 2) still derives q(1, 2) at level 1");
    // The ring's rows are gone from the program's rows over the inputs after.
    let gone = p.eval(&after, &NoTexts::default()).unwrap();
    assert!(gone.rows["q"].iter().all(|r| r[0] != 0), "nothing reaches from 0");
}

/// The oracle refuses a negation inside its own cycle.
#[test]
fn the_oracle_refuses_a_negation_in_a_cycle() {
    let p = parse("p(x) :- g(x), !q(x, x).\nq(x, x) :- p(x).\n").unwrap();
    assert!(p.eval(&db(&[("g", &[&[1]])]), &NoTexts::default()).unwrap_err().contains("negation"));
}

/// A program's text is the engine's input and the oracle's: printed and parsed, it is the same program.
#[test]
fn a_programs_text_parses_back() {
    for seed in 0..32 {
        let p = super::draw::program(&mut Rng::new(seed), super::draw::Features::of(7));
        assert_eq!(parse(&p.to_string()).unwrap(), p, "{p}");
    }
}

/// C14: what the engine cannot run is refused by name, at lowering: a head `_`, a head variable no atom binds, a
/// comparison of a variable nothing binds.
#[test]
fn r0_refusals_are_named() {
    for text in ["p(_) :- e(x, y).", "p(z) :- e(x, y).", "p(x) :- e(x, y), z < 3."] {
        let (mut bench, atoms) = bench();
        let e = super::op(&mut bench, atoms, &parse(text).unwrap()).err().unwrap_or_else(|| panic!("{text}: lowered"));
        assert!(e.contains("refused") && e.contains("rule"), "{text}: {e}");
    }
}

/// C14 at R1: a program refused for each reason a rule's text over the schema can have (`chains::WHY`), each refusal
/// naming its reason. A step or head wider than a chain is built for, a comparison of no known operator and an argument
/// that is no term have no text over the schema (its arities are 1 to 3; the parser takes no other); recursion through
/// negation is R11's (`r11_recursion_through_negation_is_refused`).
#[test]
fn r1_each_refusal_names_its_reason() {
    use rerail_delta_twins::chains::{MAX_STEPS, WHY, WHY_CMP_UNBOUND, WHY_CROSS_VIEW, WHY_HEAD_UNBOUND, WHY_NOT_UNBOUND, WHY_TOO_LONG};
    let long = format!("p(x) :- {}.", vec!["e(x, y)"; MAX_STEPS + 1].join(", "));
    let cases = [
        ("p(x) :- e(x, y), !f(z, _).".to_string(), WHY_NOT_UNBOUND),
        ("p(x) :- e(x, y), z < 3.".into(), WHY_CMP_UNBOUND),
        ("p(z) :- e(x, y).".into(), WHY_HEAD_UNBOUND),
        ("p(n) :- kind(d, n, 4), e(n, n).".into(), WHY_CROSS_VIEW),
        (long, WHY_TOO_LONG),
    ];
    for (text, why) in cases {
        let (mut bench, atoms) = bench();
        let prog = parse(&text).unwrap_or_else(|e| panic!("{text}: {e}"));
        let e = super::op(&mut bench, atoms, &prog).err().unwrap_or_else(|| panic!("{text}: lowered"));
        assert!(e.contains(WHY[why as usize]) && e.contains("refused"), "{text}: want {:?}, got {e}", WHY[why as usize]);
    }
}

fn bench() -> (Bench, Atoms) {
    super::bench().unwrap_or_else(|e| panic!("a ladder's bench: {e}"))
}

/// R13: a ladder bench's atoms hold `TEXTS` first, each at `TEXT_FIRST` plus its place, so every drawn value is one of
/// them, and their copies `COPY` after them, so C8's copy of a state is texts too.
#[test]
fn the_ladders_texts_have_their_ids() {
    let (bench, atoms) = bench();
    for (k, t) in super::TEXTS.iter().enumerate() {
        assert_eq!(atoms.find(&bench.dir, t), Some(super::TEXT_FIRST + k as i64), "{t:?}");
    }
    for (k, t) in super::TEXTS.iter().enumerate() {
        let copy = super::copy_text(t);
        assert!(!super::TEXTS.contains(&copy.as_str()), "{copy:?}: a copy is no text");
        assert_eq!(atoms.find(&bench.dir, &copy), Some(super::TEXT_FIRST + super::COPY + k as i64), "{copy:?}");
    }
    assert!(super::draw::DOMAIN.1 <= super::TEXTS.len() as i64, "every value drawn from R13 a text");
}

fn r0_over(text: &str) {
    for seed in 0..4 {
        let (mut bench, atoms) = bench();
        program_case(&mut bench, atoms, text, seed).unwrap_or_else(|e| panic!("{e}"));
    }
}

/// R0: J3's rules through the ladder.
#[test]
fn r0_j3s_rules_keep_every_invariant() {
    r0_over(R0_PROGRAMS[0]);
}

/// R0: J4's negations through the ladder.
#[test]
fn r0_j4s_negations_keep_every_invariant() {
    r0_over(R0_PROGRAMS[1]);
}

/// `keyed`: a join reached by keys from every seed in some order (the planner's), or not.
#[test]
fn keyed_programs_reach_every_atom_by_a_key() {
    let keyed = |t: &str| parse(t).unwrap().keyed();
    assert!(keyed("q(x, z) :- e(x, y), e(y, z)."));
    assert!(keyed("p(x) :- e(x, 0), f(0, z)."), "a constant is a key");
    assert!(!keyed("q(3, v) :- g(3), e(_, v)."), "from g(3), e is read whole");
    assert!(!keyed("p(x) :- e(x, y), f(z, _)."));
    assert!(keyed("p(x) :- e(x, y), !f(y, _)."), "a negation is no join");
    assert!(!keyed("p(x) :- e(x, y), !g(4)."), "g(4)'s change flips every derivation");
    assert!(!keyed("q(y, x) :- f(_, y), e(x, 0), !e(x, x)."), "from e(x, x)'s change, no order reaches f by a key");
    assert!(keyed("p(x) :- a(x), c(y), b(x, y)."), "from a's change, b before c: not body order");
    assert!(!keyed("p(x) :- a(x), c(y), b(x, z)."), "c shares no variable");
    assert!(keyed("q(y, x) :- e(x, 0), f(x, y), !e(x, x)."));
}

/// The checkers catch a wrong engine: a join on the wrong column, a lost filter, a lost negation, a count of one.
#[test]
fn the_checkers_catch_a_wrong_engine() {
    let wrong = [
        ("q(x, z) :- e(x, y), e(y, z).", "q(x, z) :- e(y, x), e(y, z)."),
        ("r(x, t) :- e(x, y), f(y, t), t != 3.", "r(x, t) :- e(x, y), f(y, t)."),
        ("q(x, y) :- e(x, y), !f(y, _).", "q(x, y) :- e(x, y)."),
        ("p(x) :- e(x, y).", "p(x) :- e(x, x)."),
    ];
    // Rows each flaw shows on: e not symmetric, f(y, 3) beside e(x, y), f(y, _) beside e(x, y), e(1, 2) not e(1, 1).
    let c = super::draw::parse_chain("+e(1, 2) +e(2, 3) +e(3, 3) +f(2, 3) +f(3, 1); -e(3, 3); +e(4, 2)").unwrap();
    for (right, engine) in wrong {
        let (mut bench, atoms) = bench();
        let b = laws_against(&mut bench, atoms, &parse(engine).unwrap(), &parse(right).unwrap(), &c).expect_err(engine);
        assert_eq!(b.id, "C1", "{engine}: {}", b.what);
    }
}

/// Rung `rung`'s grid over `seeds` seeds, or `RERAIL_LADDER_SEEDS` (a sweep's, run by hand).
fn grid(rung: u32, seeds: u64) {
    let seeds = std::env::var("RERAIL_LADDER_SEEDS").ok().and_then(|s| s.parse().ok()).unwrap_or(seeds);
    let (mut failed, mut compared, mut k) = (Vec::new(), 0, (0.0, 0, 0));
    // C8's k for each body length (the ladder's R4): the largest k an atom over the programs whose longest body is that
    // long.
    let mut by_atoms = std::collections::BTreeMap::<usize, (f64, u64)>::new();
    for seed in 0..seeds {
        let (mut bench, atoms) = bench();
        match grid_case(&mut bench, atoms, rung, seed) {
            Ok((c, ck, n, longest)) => {
                compared += u64::from(c);
                if ck / n as f64 > k.0 {
                    k = (ck / n as f64, n, seed);
                }
                let e = by_atoms.entry(longest).or_insert((0.0, seed));
                if ck / n as f64 > e.0 {
                    *e = (ck / n as f64, seed);
                }
            }
            Err(e) => failed.push(e),
        }
    }
    eprintln!("R{rung}: C8 compared {compared} of {seeds} cases; k {:.2} for each atom at most (seed {}, {} atoms)", k.0, k.2, k.1);
    let lengths: Vec<String> = by_atoms.iter().map(|(n, (k, seed))| format!("{n}: {k:.2} (seed {seed})")).collect();
    eprintln!("R{rung}: k an atom by longest body: {}", lengths.join(", "));
    assert!(failed.is_empty(), "{} of {seeds} cases broke:\n\n{}", failed.len(), failed.join("\n\n"));
    // C8 must have compared work in one case in eight at least, or it says little of the rung.
    assert!(8 * compared >= seeds, "C8 compared {compared} of {seeds} cases");
}

/// The *Priced Chain Orders* page's P1: every order a chain's joins run in gives the same answers. Each chain's joins
/// lowered in an order drawn for it (`chains::with_drawn_orders`), its tests where their variables are bound, each
/// step's side by its place in key order; the oracle and the laws hold over every rung's draws.
#[test]
fn every_order_gives_the_same_answers() {
    let mut failed = Vec::new();
    for rung in [2, 4, 6, 8, 9, 10, 11] {
        for seed in 0..6u64 {
            let (prog, chain, edits, _) = super::check::drawn_case(rung, seed);
            let (mut bench, atoms) = bench();
            let order = 1 + seed * 7919 + u64::from(rung);
            if let Err(b) = crate::chains::with_drawn_orders(order, || super::check::answers(&mut bench, atoms, &prog, &chain)) {
                failed.push(format!("R{rung} seed {seed}, order {order}: {} broken: {}\n{}", b.id, b.what, super::check::pasted(&prog, &chain, &edits)));
            }
        }
    }
    assert!(failed.is_empty(), "{} cases broke under drawn orders:\n\n{}", failed.len(), failed.join("\n\n"));
}

/// R1's grid: one atom (projection, constants, wildcards, a repeated variable, a constant in the head).
#[test]
fn r1_grid() {
    grid(1, 16);
}

/// A state's outputs by hand: each output's name and its rows.
type Hand<'a> = &'a [(&'a str, &'a [&'a [i64]])];

/// A named case (§1): `program` over `chain` (`draw::chain_text`'s form), its outputs at each state after the first
/// written by hand (`hand`: each output's rows, by name, `p` to `s` and `p#counts` to `s#counts`; one not named holds
/// none), the oracle held to them; then every checker over the chain, and `edits` over its last state at N and 2N.
fn named_case(program: &str, chain: &str, edits: &str, hand: &[Hand<'_>]) {
    let hand: Vec<Vec<(String, Vec<Vec<i64>>)>> = hand.iter().map(|st| st.iter().map(|(n, rs)| (n.to_string(), rs.iter().map(|r| r.to_vec()).collect())).collect()).collect();
    named_case_by(program, chain, edits, &|_| hand.clone());
}

/// The hand-written rows of a named case's states (`named_case_by`): each output's, by name.
type HandRows = Vec<Vec<(String, Vec<Vec<i64>>)>>;

/// A named case's hand-written rows given each text's atom id after the run (`named_case_by`).
type HandOf<'a> = &'a dyn Fn(&dyn Fn(&str) -> i64) -> HandRows;

/// R13's hand-written states: each output's rows, by name, of values (`V`).
type TextStates<'a> = &'a [&'a [(&'a str, &'a [&'a [V]])]];

/// `named_case` whose hand-written rows name texts (R13): `hand` gives them, given each text's atom id after the run
/// (a text the run made: the id it was interned at; none: the case fails). With the bench after the run.
fn named_case_by(program: &str, chain: &str, edits: &str, hand: HandOf<'_>) -> (Bench, Atoms) {
    let prog = parse(program).unwrap();
    let states = super::draw::states(&super::draw::parse_chain(chain).unwrap());
    let (mut bench, atoms) = bench();
    let (compared, k) = super::check::named(&mut bench, atoms, program, chain, edits).unwrap_or_else(|e| panic!("{e}"));
    let texts = super::AtomTexts::of(&bench.dir, atoms);
    let id = |t: &str| atoms.find(&bench.dir, t).unwrap_or_else(|| panic!("{t:?}: no atom after the run"));
    let hand = hand(&id);
    assert_eq!(states.len() - 1, hand.len(), "a hand-written state for each step");
    let names: Vec<String> = super::OUTPUTS.iter().map(|o| o.0.to_string()).chain(super::OUTPUTS.iter().map(|o| format!("{}#counts", o.0))).collect();
    for (k, (live, want)) in states[1..].iter().zip(&hand).enumerate() {
        let got = super::check::expected(&prog, live, &texts).unwrap();
        for (name, rows_got) in names.iter().zip(&got) {
            let w: BTreeSet<Vec<i64>> = want.iter().find(|(n, _)| n == name).map_or_else(BTreeSet::new, |(_, rs)| rs.iter().cloned().collect());
            assert_eq!(*rows_got, w, "state {k}: {name}");
        }
    }
    eprintln!("C8 compared: {compared}; k {k:.2} ({} atoms, the longest body {})", prog.atoms(), prog.longest());
    drop(texts);
    (bench, atoms)
}

/// R1: a projection's counts (a counted head) through an add, a remove and two rewrites: one that keeps the count,
/// its derivation swapped, and one that moves a derivation from one row to another.
#[test]
fn r1_a_projections_counts_through_add_remove_and_rewrite() {
    named_case(
        "p(x) :- e(x, _).\n",
        "+e(1, 2) +e(1, 3) +e(2, 5); +e(1, 4); -e(2, 5); -e(1, 2) +e(1, 6); -e(1, 3) +e(3, 3); -e(1, 4) -e(1, 6)",
        "+e(7, 1) +e(7, 2); -e(7, 1); +e(3, 4) -e(3, 3)",
        &[
            &[("p", &[&[1], &[2]]), ("p#counts", &[&[1, 2], &[2, 1]])],
            &[("p", &[&[1], &[2]]), ("p#counts", &[&[1, 3], &[2, 1]])],
            &[("p", &[&[1]]), ("p#counts", &[&[1, 3]])],
            &[("p", &[&[1]]), ("p#counts", &[&[1, 3]])],
            &[("p", &[&[1], &[3]]), ("p#counts", &[&[1, 2], &[3, 1]])],
            &[("p", &[&[3]]), ("p#counts", &[&[3, 1]])],
        ],
    );
}

/// R1: a repeated variable filters its atom's rows, in a pair and in a triple: rows whose columns differ derive
/// nothing, and a row removed that passed takes its head row.
#[test]
fn r1_a_repeated_variables_filter() {
    named_case(
        "p(x) :- e(x, x).\nr(x, y) :- h(x, y, x).\n",
        "+e(1, 1) +e(1, 2) +e(2, 2) +h(1, 2, 1) +h(1, 2, 3) +h(4, 4, 4); +e(3, 4) +h(2, 3, 4); -e(2, 2) -h(4, 4, 4)",
        "+e(5, 5) +h(5, 6, 5); -e(5, 5); +h(6, 6, 7)",
        &[
            &[("p", &[&[1], &[2]]), ("r", &[&[1, 2], &[4, 4]])],
            &[("p", &[&[1], &[2]]), ("r", &[&[1, 2], &[4, 4]])],
            &[("p", &[&[1]]), ("r", &[&[1, 2]])],
        ],
    );
}

/// R1: `e(x, x)` on the change side: a step whose change holds rows that pass the filter and rows that do not; a
/// rewrite that turns a match into none on its key, and one that turns none into a match; then every row gone.
#[test]
fn r1_a_repeated_variable_on_the_change_side() {
    named_case(
        "p(x) :- e(x, x).\n",
        "+e(1, 1) +e(2, 3); +e(2, 2) +e(3, 4); -e(2, 2) +e(2, 4); -e(2, 3) +e(3, 3); -e(1, 1) -e(2, 4) -e(3, 3) -e(3, 4)",
        "+e(6, 6) +e(6, 7); -e(6, 6) +e(7, 7); -e(6, 7)",
        &[&[("p", &[&[1]])], &[("p", &[&[1], &[2]])], &[("p", &[&[1]])], &[("p", &[&[1], &[3]])], &[]],
    );
}

/// R1: a constant in the head, before its variables. Its counts and its rows are found by the whole row, not by its
/// first columns, which every row of the head shares: the work of an edit is the same over the state doubled (the grid's
/// R1 seed 12, C8: the head's probe walked every row the constants began).
#[test]
fn r1_a_constant_in_the_head_is_found_by_its_whole_row() {
    named_case(
        "s(3, 0, x) :- f(x, y).\nq(2, x) :- e(x, 3).\n",
        "+f(1, 2) +f(1, 3) +f(2, 2) +e(4, 3) +e(5, 3) +e(6, 1); -f(1, 2) +e(6, 3); -f(1, 3) -e(4, 3)",
        "+f(1, 7) +f(8, 8) +e(9, 3); -f(8, 8); -e(9, 3) +e(9, 4)",
        &[
            &[("q", &[&[2, 4], &[2, 5]]), ("s", &[&[3, 0, 1], &[3, 0, 2]]), ("s#counts", &[&[3, 0, 1, 2], &[3, 0, 2, 1]])],
            &[("q", &[&[2, 4], &[2, 5], &[2, 6]]), ("s", &[&[3, 0, 1], &[3, 0, 2]]), ("s#counts", &[&[3, 0, 1, 1], &[3, 0, 2, 1]])],
            &[("q", &[&[2, 5], &[2, 6]]), ("s", &[&[3, 0, 2]]), ("s#counts", &[&[3, 0, 2, 1]])],
        ],
    );
}

/// R1: a set head whose first column is a constant, its rows gone and added again on their keys (the grid's R1 seed
/// 123, C8: a probe of the before state by the constant and one variable walked the rows that shared them).
#[test]
fn r1_a_set_head_after_a_constant_is_found_by_its_whole_row() {
    named_case(
        "s(2, y, x) :- f(x, y).\n",
        "+f(7, 1) +f(6, 2) +f(5, 0) +f(0, 4); +f(1, 2) +f(1, 7); -f(0, 4) -f(1, 2) -f(1, 7) -f(5, 0) -f(6, 2) -f(7, 1); +f(0, 4) +f(1, 2) +f(1, 7) +f(5, 0) +f(6, 2) +f(7, 1)",
        "+f(3, 6) +f(5, 8); -f(3, 6) -f(5, 8); +f(3, 6)",
        &[
            &[("s", &[&[2, 1, 7], &[2, 2, 6], &[2, 0, 5], &[2, 4, 0]])],
            &[("s", &[&[2, 1, 7], &[2, 2, 6], &[2, 0, 5], &[2, 4, 0], &[2, 2, 1], &[2, 7, 1]])],
            &[],
            &[("s", &[&[2, 1, 7], &[2, 2, 6], &[2, 0, 5], &[2, 4, 0], &[2, 2, 1], &[2, 7, 1]])],
        ],
    );
}

/// R2: both sides of a join changed in one step, each tuple counted once: a counted head (`y` projected) and a set head
/// keeping every variable over the same join. A tuple whose two rows both come in one step is one derivation, not two
/// (`q(4, 6)`, then `q(1, 3)`'s second); both of a tuple's rows gone in one step take it once; a rewrite of both sides.
#[test]
fn r2_both_sides_changed_in_one_step_count_each_tuple_once() {
    named_case(
        "q(x, z) :- e(x, y), f(y, z).\ns(x, y, z) :- e(x, y), f(y, z).\n",
        "+e(1, 2) +f(2, 3); +e(4, 5) +f(5, 6) +e(1, 5) +f(2, 7); -e(4, 5) -f(5, 6) -e(1, 5) +e(1, 9) +f(9, 3); -e(1, 9) +e(4, 9) -f(2, 3) +f(2, 8)",
        "+e(5, 9) +f(9, 4); -e(5, 9) -f(2, 7); +f(2, 7)",
        &[
            &[("q", &[&[1, 3]]), ("q#counts", &[&[1, 3, 1]]), ("s", &[&[1, 2, 3]])],
            &[
                ("q", &[&[1, 3], &[1, 6], &[1, 7], &[4, 6]]),
                ("q#counts", &[&[1, 3, 1], &[1, 6, 1], &[1, 7, 1], &[4, 6, 1]]),
                ("s", &[&[1, 2, 3], &[1, 2, 7], &[1, 5, 6], &[4, 5, 6]]),
            ],
            &[("q", &[&[1, 3], &[1, 7]]), ("q#counts", &[&[1, 3, 2], &[1, 7, 1]]), ("s", &[&[1, 2, 3], &[1, 2, 7], &[1, 9, 3]])],
            &[
                ("q", &[&[1, 7], &[1, 8], &[4, 3]]),
                ("q#counts", &[&[1, 7, 1], &[1, 8, 1], &[4, 3, 1]]),
                ("s", &[&[1, 2, 7], &[1, 2, 8], &[4, 9, 3]]),
            ],
        ],
    );
}

/// R2: a cross product's change, a join with no key. A set head over `e` and `g`, and a counted head over `g` and
/// `f(_, _)`, each of `f`'s rows a derivation of each of its rows: one side changed, the other, both, and one side to ∅.
#[test]
fn r2_a_cross_products_change() {
    named_case(
        "s(x, y, z) :- e(x, y), g(z).\np(x) :- g(x), f(_, _).\n",
        "+e(1, 2) +g(5) +f(1, 1); +g(6) +f(2, 3); +e(3, 4) -f(1, 1); -g(5) +e(7, 7) +f(4, 4); -f(2, 3) -f(4, 4)",
        "+f(9, 9) +g(9); -g(6); +g(6) -e(7, 7)",
        &[
            &[("p", &[&[5]]), ("p#counts", &[&[5, 1]]), ("s", &[&[1, 2, 5]])],
            &[("p", &[&[5], &[6]]), ("p#counts", &[&[5, 2], &[6, 2]]), ("s", &[&[1, 2, 5], &[1, 2, 6]])],
            &[("p", &[&[5], &[6]]), ("p#counts", &[&[5, 1], &[6, 1]]), ("s", &[&[1, 2, 5], &[1, 2, 6], &[3, 4, 5], &[3, 4, 6]])],
            &[("p", &[&[6]]), ("p#counts", &[&[6, 2]]), ("s", &[&[1, 2, 6], &[3, 4, 6], &[7, 7, 6]])],
            &[("s", &[&[1, 2, 6], &[3, 4, 6], &[7, 7, 6]])],
        ],
    );
}

/// R2's grid: two atoms (a key, two keys, none).
#[test]
fn r2_grid() {
    grid(2, 16);
}

/// R3: a filter that a rewrite flips, between two variables (`x < y`, a set head) and against a constant (`y != 3`, a
/// counted head): a rewrite on a row's key that turns a pass into a fail, one that turns a fail into a pass, and one
/// that does both on two keys.
#[test]
fn r3_a_filter_that_a_rewrite_flips() {
    named_case(
        "q(x, y) :- e(x, y), x < y.\np(x) :- e(x, y), y != 3.\n",
        "+e(1, 2) +e(2, 3) +e(4, 1); -e(2, 3) +e(2, 5); -e(4, 1) +e(4, 9); -e(1, 2) +e(1, 0); -e(2, 5) +e(2, 3)",
        "+e(5, 6) +e(6, 3); -e(5, 6) +e(5, 4); -e(6, 3)",
        &[
            &[("q", &[&[1, 2], &[2, 3]]), ("p", &[&[1], &[4]]), ("p#counts", &[&[1, 1], &[4, 1]])],
            &[("q", &[&[1, 2], &[2, 5]]), ("p", &[&[1], &[2], &[4]]), ("p#counts", &[&[1, 1], &[2, 1], &[4, 1]])],
            &[("q", &[&[1, 2], &[2, 5], &[4, 9]]), ("p", &[&[1], &[2], &[4]]), ("p#counts", &[&[1, 1], &[2, 1], &[4, 1]])],
            &[("q", &[&[2, 5], &[4, 9]]), ("p", &[&[1], &[2], &[4]]), ("p#counts", &[&[1, 1], &[2, 1], &[4, 1]])],
            &[("q", &[&[2, 3], &[4, 9]]), ("p", &[&[1], &[4]]), ("p#counts", &[&[1, 1], &[4, 1]])],
        ],
    );
}

/// R3: a fully bound atom, a test (a semi-join), whose row comes and goes: `f(y, x)` bound by `e`, and `g(3)`, a
/// constant's row, under every row of `e`. Its row comes, goes on one key and comes on another, and comes again in the
/// step that takes a row of the other side.
#[test]
fn r3_a_fully_bound_atoms_row_comes_and_goes() {
    named_case(
        "q(x, y) :- e(x, y), f(y, x).\nr(x, y) :- e(x, y), g(3).\n",
        "+e(1, 2) +e(2, 3) +f(2, 1); +g(3); -f(2, 1) +f(3, 2); -g(3) +g(4); +g(3) -e(1, 2)",
        "+e(5, 6) +f(6, 5); -g(3); +g(3) -f(6, 5)",
        &[
            &[("q", &[&[1, 2]])],
            &[("q", &[&[1, 2]]), ("r", &[&[1, 2], &[2, 3]])],
            &[("q", &[&[2, 3]]), ("r", &[&[1, 2], &[2, 3]])],
            &[("q", &[&[2, 3]])],
            &[("q", &[&[2, 3]]), ("r", &[&[2, 3]])],
        ],
    );
}

/// R3's grid: comparisons and fully bound atoms.
#[test]
fn r3_grid() {
    grid(3, 16);
}

/// R4: a self-join whose relation changes, a term for each of its reads: `e` read twice (a counted head) and three
/// times (a triangle, a set head). A loop `e(1, 1)` added meets itself on both reads, one derivation (`q(1, 1)`
/// count 1); a rewrite moves the loop; the triangle's rows come and go with one of its edges.
#[test]
fn r4_a_self_join_whose_relation_changes() {
    named_case(
        "q(x, z) :- e(x, y), e(y, z).\ns(x, y, z) :- e(x, y), e(y, z), e(z, x).\n",
        "+e(1, 2) +e(2, 3); +e(3, 1); +e(1, 1); -e(1, 1) +e(2, 2); -e(2, 2) -e(3, 1)",
        "+e(5, 5); +e(3, 1) -e(5, 5); -e(1, 2)",
        &[
            &[("q", &[&[1, 3]]), ("q#counts", &[&[1, 3, 1]])],
            &[
                ("q", &[&[1, 3], &[2, 1], &[3, 2]]),
                ("q#counts", &[&[1, 3, 1], &[2, 1, 1], &[3, 2, 1]]),
                ("s", &[&[1, 2, 3], &[2, 3, 1], &[3, 1, 2]]),
            ],
            &[
                ("q", &[&[1, 1], &[1, 2], &[1, 3], &[2, 1], &[3, 1], &[3, 2]]),
                ("q#counts", &[&[1, 1, 1], &[1, 2, 1], &[1, 3, 1], &[2, 1, 1], &[3, 1, 1], &[3, 2, 1]]),
                ("s", &[&[1, 1, 1], &[1, 2, 3], &[2, 3, 1], &[3, 1, 2]]),
            ],
            &[
                ("q", &[&[1, 2], &[1, 3], &[2, 1], &[2, 2], &[2, 3], &[3, 2]]),
                ("q#counts", &[&[1, 2, 1], &[1, 3, 1], &[2, 1, 1], &[2, 2, 1], &[2, 3, 1], &[3, 2, 1]]),
                ("s", &[&[1, 2, 3], &[2, 2, 2], &[2, 3, 1], &[3, 1, 2]]),
            ],
            &[("q", &[&[1, 3]]), ("q#counts", &[&[1, 3, 1]])],
        ],
    );
}

/// R4: a body whose terms run in another order than its key order, every one of its three relations changed in one
/// step: the middle term starts from `h`, reads `e` before it in key order (its rows kept) and `f` past it (its sign's
/// side). Every term reaches each atom by a key (`x`), so C8 compares. A derivation of `r(1, 4)` swapped for another
/// in one step, one row gone and two come on two other atoms, keeps its count.
#[test]
fn r4_a_body_whose_term_order_differs_from_its_key_order() {
    named_case(
        "r(x, w) :- e(x, y), h(x, y, w), f(x, w).\n",
        "+e(1, 2) +h(1, 2, 4) +f(1, 4); -e(1, 2) +e(1, 3) +h(1, 3, 4) +h(1, 3, 5) -f(1, 4) +f(1, 5); +e(1, 2) +f(1, 4) -h(1, 3, 5) +h(1, 2, 5); -e(1, 3) +e(1, 4) +h(1, 4, 4) -f(1, 5) +f(1, 6) +h(1, 2, 6); -e(1, 2) -e(1, 4) +e(9, 9)",
        "+e(8, 2) +h(8, 2, 4) +f(8, 4); -h(1, 3, 4) -e(9, 9); +e(9, 9)",
        &[
            &[("r", &[&[1, 4]]), ("r#counts", &[&[1, 4, 1]])],
            &[("r", &[&[1, 5]]), ("r#counts", &[&[1, 5, 1]])],
            &[("r", &[&[1, 4], &[1, 5]]), ("r#counts", &[&[1, 4, 2], &[1, 5, 1]])],
            &[("r", &[&[1, 4], &[1, 6]]), ("r#counts", &[&[1, 4, 2], &[1, 6, 1]])],
            &[],
        ],
    );
}

/// A heavy key (the *Priced Chain Orders* page, §5a, P7): `e(1, _)` a hundred rows, `f(1, _)` three. `g(1)` coming
/// binds `x`; `e` binds `y`, and `f`, which holds `y` and probes by `x`, is in its group: `f` proposes (three rows, fewer
/// than `e`'s hundred), each probing `e` by its whole key. The term walks three rows, not a hundred: C8's k holds at N
/// and 2N (each edit's work within six an atom of its measure), where key order's walk of `e` breaks it.
#[test]
fn p7_a_heavy_key_is_proposed_by_its_smaller_atom() {
    let (program, chain, edits) = super::check::heavy_key_case();
    named_case(
        program,
        &chain,
        edits,
        &[&[("q", &[&[2, 3]])], &[("q", &[&[1, 3], &[1, 7], &[2, 3]])], &[("q", &[&[1, 3], &[1, 9], &[2, 3]])], &[("q", &[&[2, 3]])]],
    );
}

/// A join shape hint (the *Priced Chain Orders* page, P8; decision 0137) carried from the program's text to the planner:
/// `.shape f bound y` read by `k0_pass` into `k_shape`, and `g`'s term planned with `f` after `e`. Every checker holds,
/// the hint changing no answer. (`ukl::tests::a_join_shape_hint_binds_the_search` reads the orders planned.)
#[test]
fn p8_a_join_shape_hint_is_carried_to_the_plan() {
    let (program, chain, edits) = super::check::hint_case();
    named_case(
        program,
        chain,
        edits,
        &[
            &[],
            &[("q", &[&[1, 2], &[1, 3]]), ("q#counts", &[&[1, 2, 2], &[1, 3, 2]])],
            &[("q", &[&[1, 2], &[1, 3]]), ("q#counts", &[&[1, 2, 1], &[1, 3, 1]])],
            &[("q", &[&[1, 3], &[2, 4]]), ("q#counts", &[&[1, 3, 1], &[2, 4, 1]])],
        ],
    );
}

/// R4: five atoms round one key (`x`), each term keyed whichever atom it starts from, so C8 compares and records k at
/// five atoms: `e` read twice, a test `g(x)`, and `h` binding the pair `e` read. A count is the pairs `(a, b)`: they go
/// with `g`, come back swapped, and halve with one of `e`'s rows.
#[test]
fn r4_five_atoms_round_one_key() {
    named_case(
        "q(x, y) :- e(x, a), e(x, b), f(x, y), g(x), h(x, a, b).\n",
        "+e(1, 2) +e(1, 3) +f(1, 7) +g(1) +h(1, 2, 3) +h(1, 3, 3) +h(1, 2, 2); -g(1); +g(1) +e(1, 4) +h(1, 4, 2) -h(1, 3, 3); +f(1, 8) -e(1, 3); +e(5, 5) +g(5) +h(5, 5, 5) +f(5, 7)",
        "+e(6, 6) +g(6) +h(6, 6, 6) +f(6, 1); -h(1, 2, 2); +h(1, 2, 2) -g(5)",
        &[
            &[("q", &[&[1, 7]]), ("q#counts", &[&[1, 7, 3]])],
            &[],
            &[("q", &[&[1, 7]]), ("q#counts", &[&[1, 7, 3]])],
            &[("q", &[&[1, 7], &[1, 8]]), ("q#counts", &[&[1, 7, 2], &[1, 8, 2]])],
            &[("q", &[&[1, 7], &[1, 8], &[5, 7]]), ("q#counts", &[&[1, 7, 2], &[1, 8, 2], &[5, 7, 1]])],
        ],
    );
}

/// R4: a body of five atoms (the generator's are four at most, §2): `e` read four times, a walk of four edges, then `f`.
/// Each count is the number of walks, which a loop and a cycle's edges multiply: `q(3, _)`'s three walks at the end.
/// Its terms are keyed in a planned order (`Program::keyed`, by connectivity), so C8 compares it: k is 32 over the five
/// atoms at `+e(6, 1)`, which derives nothing (measure 1) and walks the dead end 1→2→3→{3, 4} that every order walks;
/// it raised K_PER_ATOM to 6.5 (AD-028).
#[test]
fn r4_a_five_atom_body() {
    let q = |ys: &[(i64, i64)]| -> Vec<Vec<i64>> { ys.iter().flat_map(|&(x, n)| [vec![x, 8, n], vec![x, 9, n]]).collect() };
    let (s3, s4, s5) = (q(&[(3, 1), (4, 1), (5, 1)]), q(&[(5, 1)]), q(&[(1, 1), (2, 2), (3, 3), (4, 1), (5, 1)]));
    let rows = |c: &[Vec<i64>]| -> Vec<Vec<i64>> { c.iter().map(|r| r[..2].to_vec()).collect() };
    let (r3, r4, r5) = (rows(&s3), rows(&s4), rows(&s5));
    fn as_ref(v: &[Vec<i64>]) -> Vec<&[i64]> {
        v.iter().map(Vec::as_slice).collect()
    }
    let (c3, c4, c5, w3, w4, w5) = (as_ref(&s3), as_ref(&s4), as_ref(&s5), as_ref(&r3), as_ref(&r4), as_ref(&r5));
    named_case(
        "q(x, y) :- e(x, a), e(a, b), e(b, c), e(c, d), f(d, y).\n",
        "+e(1, 2) +e(2, 3) +e(3, 4) +e(4, 5) +f(5, 9); +e(5, 5); +f(5, 8) -e(2, 3); +e(2, 3) +e(3, 3) -e(4, 5); +e(4, 5)",
        "+e(6, 1); -e(3, 3); +e(3, 3) -f(5, 8)",
        &[
            &[("q", &[&[1, 9]]), ("q#counts", &[&[1, 9, 1]])],
            &[("q", &[&[1, 9], &[2, 9], &[3, 9], &[4, 9], &[5, 9]]), ("q#counts", &[&[1, 9, 1], &[2, 9, 1], &[3, 9, 1], &[4, 9, 1], &[5, 9, 1]])],
            &[("q", &w3), ("q#counts", &c3)],
            &[("q", &w4), ("q#counts", &c4)],
            &[("q", &w5), ("q#counts", &c5)],
        ],
    );
}

/// R4's grid: bodies of up to four atoms, self-joins (a five-atom body is `r4_a_five_atom_body`).
#[test]
fn r4_grid() {
    grid(4, 16);
}

/// R5: a row derived by two rules, one lost: its count drops by one and the row stays. `p` is counted, one of its
/// rules projecting (`e(x, _)`); a derivation lost from each rule in turn, one swapped across them in one step.
#[test]
fn r5_a_row_derived_by_two_rules_one_lost() {
    named_case(
        "p(x) :- e(x, _).\np(x) :- g(x).\n",
        "+e(1, 2) +g(1) +g(3); -g(1); +g(1) -e(1, 2); -g(1)",
        "+e(5, 5) +g(5); -e(5, 5); -g(3)",
        &[
            &[("p", &[&[1], &[3]]), ("p#counts", &[&[1, 2], &[3, 1]])],
            &[("p", &[&[1], &[3]]), ("p#counts", &[&[1, 1], &[3, 1]])],
            &[("p", &[&[1], &[3]]), ("p#counts", &[&[1, 1], &[3, 1]])],
            &[("p", &[&[3]]), ("p#counts", &[&[3, 1]])],
        ],
    );
}

/// R5: a set head's recheck finds the other rule: `q`'s rules keep every variable, so its row lost from one rule is
/// rechecked (0328) and kept by the other's; lost from both, it goes.
#[test]
fn r5_a_set_heads_recheck_finds_the_other_rule() {
    named_case(
        "q(x, y) :- e(x, y).\nq(x, y) :- f(x, y).\n",
        "+e(1, 2) +e(2, 3) +f(2, 3); -e(2, 3); -f(2, 3); -e(1, 2)",
        "+e(4, 4) +f(4, 4); -f(4, 4); -e(4, 4)",
        &[&[("q", &[&[1, 2], &[2, 3]])], &[("q", &[&[1, 2], &[2, 3]])], &[("q", &[&[1, 2]])], &[]],
    );
}

/// R5: a set head's row lost and found again in one step (0328's gain rule: a candidate that is also a gain is kept,
/// with no recheck): its derivation moves from one rule to the other, then both rows swap rules at once.
#[test]
fn r5_a_set_heads_row_lost_and_found_in_one_step() {
    named_case(
        "q(x, y) :- e(x, y).\nq(x, y) :- f(x, y).\n",
        "+e(1, 2) +e(3, 4); -e(1, 2) +f(1, 2); -f(1, 2) +e(1, 2) -e(3, 4) +f(3, 4); -e(1, 2) -f(3, 4)",
        "+e(5, 6); -e(5, 6) +f(5, 6); -f(5, 6)",
        &[&[("q", &[&[1, 2], &[3, 4]])], &[("q", &[&[1, 2], &[3, 4]])], &[("q", &[&[1, 2], &[3, 4]])], &[]],
    );
}

/// R5's grid: several rules of one head.
#[test]
fn r5_grid() {
    grid(5, 16);
}

/// R6's grid: heads read by later rules, the strata in order (Δphase).
#[test]
fn r6_grid() {
    grid(6, 16);
}

/// R6: an edit that changes stratum 0 and cancels in stratum 1, so stratum 2 is cut off (no work).
#[test]
fn r6_a_change_that_cancels_cuts_the_next_stratum_off() {
    let prog = parse(super::check::R6_PROGRAM).unwrap();
    // e(1, 2) added beside e(1, 1): q changes, r does not, so s's stratum reads only identities.
    let chain = vec![
        vec![vec![(vec![1, 1], 1)], Vec::new(), Vec::new(), Vec::new()],
        vec![vec![(vec![1, 2], 1)], Vec::new(), Vec::new(), Vec::new()],
        vec![vec![(vec![1, 1], -1)], Vec::new(), Vec::new(), Vec::new()],
    ];
    let (mut bench, atoms) = bench();
    let steps = super::check::strata_run(&mut bench, atoms, &prog, &chain).unwrap_or_else(|b| panic!("{} broken: {}", b.id, b.what));
    // Strata: q (0); r and p (1); s (2). Step 1 (e(1, 2) added) changes q, not r: s's stratum does no work (its
    // launches find r's change empty on the device: the host reads no word to skip them, AD-004).
    let rows = |s: &(crate::contract::Work, u64, Vec<super::check::PhaseRow>, u64)| s.0.rows_read + s.0.probes + s.0.rows_written + s.2.iter().map(|p| p.3).sum::<u64>();
    assert_eq!(steps.len(), 3);
    assert!(rows(&steps[1][0]) > 0 && rows(&steps[1][1]) > 0, "q's and r's strata work");
    assert_eq!(rows(&steps[1][2]), 0, "s's stratum is cut off: {:?}", steps[1][2]);
    assert!(rows(&steps[2][2]) > 0, "e(1, 1) gone: r loses (1, 1), so s's stratum works");
}

/// R6: a counted head read by a set head. `p` projects `e` (counted); `q(x, x) :- p(x)` keeps every variable (a set
/// head) in the next stratum. `p(1)`'s count rises and falls with `q` unchanged (its stratum reads the identity), then
/// its last derivation goes and `q(1, 1)` with it.
#[test]
fn r6_a_counted_head_read_by_a_set_head() {
    named_case(
        "p(x) :- e(x, _).\nq(x, x) :- p(x).\n",
        "+e(1, 2) +e(2, 2); +e(1, 3); -e(1, 2); -e(1, 3)",
        "+e(5, 5); +e(5, 6); -e(5, 5); -e(5, 6)",
        &[
            &[("p", &[&[1], &[2]]), ("p#counts", &[&[1, 1], &[2, 1]]), ("q", &[&[1, 1], &[2, 2]])],
            &[("p", &[&[1], &[2]]), ("p#counts", &[&[1, 2], &[2, 1]]), ("q", &[&[1, 1], &[2, 2]])],
            &[("p", &[&[1], &[2]]), ("p#counts", &[&[1, 1], &[2, 1]]), ("q", &[&[1, 1], &[2, 2]])],
            &[("p", &[&[2]]), ("p#counts", &[&[2, 1]]), ("q", &[&[2, 2]])],
        ],
    );
}

/// R6's program over random chains, every checker.
#[test]
fn r6_three_strata_keep_every_invariant() {
    r0_over(super::check::R6_PROGRAM);
}

/// R7's grid: negations.
#[test]
fn r7_grid() {
    grid(7, 16);
}

/// R7's *flip* edit (`draw::Kind::Flip`): over chains of flips alone, nearly every step changes a row whose key a row
/// of another input holds, so a negation over it flips.
#[test]
fn r7_flips_make_and_take_matches() {
    use super::draw::{Kind, chain_of, states};
    let (mut steps, mut flipped) = (0, 0);
    for seed in 0..32 {
        let (chain, _) = chain_of(&mut Rng::new(seed), 8, &[Kind::Flip]);
        let live = states(&chain);
        for (k, step) in chain.iter().enumerate().skip(1) {
            steps += 1;
            let keyed = |q: usize, r: &Vec<i64>| (0..2).filter(|&p| p != q).any(|p| live[k + 1][p].iter().chain(&live[k][p]).any(|o| if q == 2 { o[0] == r[0] } else { o == r }));
            flipped += usize::from((0..3).any(|q| step[q].iter().any(|(r, _)| keyed(q, r))));
        }
    }
    assert!(flipped * 10 >= steps * 8, "{flipped} of {steps} flip steps change a matched key");
}

/// R7: D3's flips both ways. `p` projects `e` where `!f(x, _)` holds: `f(1, _)`'s match comes, one of its two matches
/// goes (no flip), its last goes (the row back), then `f(2, 1)` comes on the other key.
#[test]
fn r7_a_negations_flips_both_ways() {
    named_case(
        "p(x) :- e(x, _), !f(x, _).\n",
        "+e(1, 2) +e(2, 3); +f(1, 7) +f(1, 8); -f(1, 7); -f(1, 8); +f(2, 1)",
        "+e(5, 5); +f(5, 0); -f(5, 0)",
        &[
            &[("p", &[&[1], &[2]]), ("p#counts", &[&[1, 1], &[2, 1]])],
            &[("p", &[&[2]]), ("p#counts", &[&[2, 1]])],
            &[("p", &[&[2]]), ("p#counts", &[&[2, 1]])],
            &[("p", &[&[1], &[2]]), ("p#counts", &[&[1, 1], &[2, 1]])],
            &[("p", &[&[1]]), ("p#counts", &[&[1, 1]])],
        ],
    );
}

/// R7: a negation's kept side, no match before or after. `e`'s changes probe `f`'s kept rows: `(3, 5)` meets none,
/// `(3, 4)` meets `f(3, 4)`; `f`'s change `(9, 9)` meets no row of `e`.
#[test]
fn r7_a_negations_kept_side() {
    named_case(
        "q(x, y) :- e(x, y), !f(x, y).\n",
        "+e(1, 2) +f(3, 4); +e(3, 5); +e(3, 4); -e(1, 2) +f(9, 9)",
        "+e(6, 6) +f(7, 7); -e(6, 6)",
        &[&[("q", &[&[1, 2]])], &[("q", &[&[1, 2], &[3, 5]])], &[("q", &[&[1, 2], &[3, 5]])], &[("q", &[&[3, 5]])]],
    );
}

/// R7: a negation whose relation is derived in the stratum below and changes in the same step. `q` reads `f` where
/// `!p(x)`, `p` projecting `e`: `p` moves from 1 to 2, then `p(1)` comes back as `f(1, 6)` comes, in one step.
#[test]
fn r7_a_negation_of_a_lower_strata_head_that_changes_in_the_same_step() {
    named_case(
        "p(x) :- e(x, _).\nq(x, y) :- f(x, y), !p(x).\n",
        "+e(1, 1) +f(1, 2) +f(2, 3); -e(1, 1) +e(2, 5); +e(1, 4) +f(1, 6)",
        "+e(7, 7) +f(7, 1); -e(7, 7)",
        &[
            &[("p", &[&[1]]), ("p#counts", &[&[1, 1]]), ("q", &[&[2, 3]])],
            &[("p", &[&[2]]), ("p#counts", &[&[2, 1]]), ("q", &[&[1, 2]])],
            &[("p", &[&[1], &[2]]), ("p#counts", &[&[1, 1], &[2, 1]])],
        ],
    );
}

use super::check::R8_PROGRAM as CLOSURE;

/// A chain over `e` alone: each step's rows added.
fn e_adds(steps: &[Vec<(i64, i64)>]) -> crate::contract::Chain {
    steps.iter().map(|rows| {
        let mut step = vec![Vec::new(); super::INPUTS.len()];
        step[0] = rows.iter().map(|&(a, b)| (vec![a, b], 1)).collect();
        step
    }).collect()
}

/// R8: a closure over a 40-edge path, from ∅: 40 rounds, past one batch of 32 (the host reads one word after each), its
/// levels the oracle's cold levels (C13), every row's level a derivation from below; then an edge more.
#[test]
fn r8_a_closure_over_a_40_edge_chain() {
    let prog = parse(CLOSURE).unwrap();
    let chain = e_adds(&[(0..40).map(|i| (i, i + 1)).collect(), vec![(40, 41)]]);
    let (mut bench, atoms) = bench();
    let steps = super::check::strata_run(&mut bench, atoms, &prog, &chain).unwrap_or_else(|b| panic!("{} broken: {}", b.id, b.what));
    assert_eq!(steps.len(), 2);
    // C11: no turn launched past the fixpoint. On the CPU a turn of the rounds' loop (UglyCL's, the wave's program) reads
    // its guard and its park's word, the run its words once at its end: the first edit's 40 rounds, the second's 2.
    let st = super::staged::<true>(&mut bench, atoms, &prog).unwrap();
    let wide: crate::contract::Chain = chain.iter().map(|s| s.iter().cloned().chain(std::iter::repeat_n(Vec::new(), super::OUTPUTS.len())).collect()).collect();
    let (ins, heads) = crate::contract::inputs_of(&mut bench, &st.shapes, &wide).unwrap();
    let mut inst = crate::contract::Instance::new(&st.waves[0], &mut bench.dir).unwrap();
    let mut reads = Vec::new();
    for k in 0..chain.len() {
        let ports: Vec<crate::contract::InPort<'_>> = st.wires[0].iter().map(|w| match *w {
            crate::contract::Wire::Input(p) => (&ins[p], heads[k][p], heads[k + 1][p]),
            _ => unreachable!("one stratum"),
        }).collect();
        let before = bench.dir.range_reads();
        inst.step(&st.waves[0], &mut bench.cx(), &ports, &[], None).unwrap();
        let after = bench.dir.range_reads();
        reads.push(after.iter().map(|&(op, n)| (op, n - before.iter().find(|b| b.0 == op).map_or(0, |b| b.1))).filter(|r| r.1 > 0).collect::<Vec<_>>());
    }
    // An attempt reads its runs' counters once (AD-004's room check); one that stops for room (Δfix's FIX_STOP) runs
    // again. Each attempt reads the candidates' header once, after its run; its control words twice a turn and once at
    // its end, its turns its rounds and one.
    let of = |k: usize, op: &str| reads[k].iter().find(|r| r.0 == op).map_or(0, |r| r.1);
    let attempts = |k: usize| of(k, "a runs block's counters") / of(1, "a runs block's counters");
    assert_eq!(attempts(1), 1, "{reads:?}");
    assert_eq!(of(1, "a wave's candidates"), 1, "one word after the run: {reads:?}");
    assert_eq!(of(0, "a wave's candidates"), attempts(0), "one word an attempt: {reads:?}");
    assert_eq!(of(1, "a program's control words"), 2 * 3 + 1, "2 rounds, 3 turns: {reads:?}");
    assert!(of(0, "a program's control words") <= attempts(0) * (2 * 41 + 1), "40 rounds at most, 41 turns: {reads:?}");
}

/// R8: the recursion depth limit. Reach from 0 over a path of 1,030 edges takes a round an edge; past
/// `MAX_ROUNDS` (1,024) the gate refuses the run by name (`WHY_DEPTH`), on the device, after its last round.
#[test]
fn r8_a_recursion_past_the_depth_limit_is_refused() {
    let prog = parse("p(y) :- e(0, y).\np(y) :- p(x), e(x, y).").unwrap();
    let chain = e_adds(&[(0..1030).map(|i| (i, i + 1)).collect()]);
    let (mut bench, atoms) = bench();
    let b = super::check::strata_run(&mut bench, atoms, &prog, &chain).expect_err("a run past the depth limit");
    assert!(b.what.contains(rerail_delta_twins::wave::WHY[rerail_delta_twins::wave::WHY_DEPTH as usize]), "{}: {}", b.id, b.what);
}

/// R8: an edge that joins two closed parts: every row from the first part's nodes to the second's comes at once, each
/// levelled by the derivation that made it (C13: a witness from below).
#[test]
fn r8_an_edge_joining_two_closed_parts() {
    let prog = parse(CLOSURE).unwrap();
    let chain = e_adds(&[(0..5).map(|i| (i, i + 1)).chain((10..15).map(|i| (i, i + 1))).collect(), vec![(5, 10)], vec![(15, 0)]]);
    let (mut bench, atoms) = bench();
    super::check::strata_run(&mut bench, atoms, &prog, &chain).unwrap_or_else(|b| panic!("{} broken: {}", b.id, b.what));
}

/// R8: the closure over random chains that only add, every checker.
#[test]
fn r8_a_closure_keeps_every_invariant() {
    for seed in 0..4 {
        let prog = parse(CLOSURE).unwrap();
        let mut rng = Rng::new(seed);
        let (chain, kinds) = super::draw::chain_of(&mut rng, 8, &super::draw::kinds(super::draw::Features::of(8)));
        let (edits, _) = super::draw::chain_of(&mut rng, 5, &super::draw::kinds(super::draw::Features::of(8)));
        let (mut bench, atoms) = bench();
        super::check::strata_laws(&mut bench, atoms, &prog, &chain, &edits, &format!("closure seed {seed}"))
            .unwrap_or_else(|b| panic!("seed {seed}: {} broken: {}\nkinds: {kinds:?}\n{}", b.id, b.what, super::check::pasted(&prog, &chain, &edits)));
    }
}

/// R8: what the rounds cannot run is refused by name at lowering: a rule that negates its recursive part (not
/// stratified).
#[test]
fn r8_refusals_are_named() {
    let (text, why) = ("q(x, y) :- e(x, y), !q(y, x).", "negation of its own recursive part");
    let (mut bench, atoms) = bench();
    let e = super::staged::<true>(&mut bench, atoms, &parse(text).unwrap()).err().unwrap_or_else(|| panic!("{text}: staged"));
    assert!(e.contains("refused") && e.contains(why), "{text}: {e}");
}

/// R8's grid: a linear recursion, its edits only adding.
#[test]
fn r8_grid() {
    grid(8, 16);
}

/// A chain over `e` alone: each step's rows, each with its diff (+1 added, −1 gone).
fn e_edits(steps: &[Vec<(i64, i64, i32)>]) -> crate::contract::Chain {
    steps.iter().map(|rows| {
        let mut step = vec![Vec::new(); super::INPUTS.len()];
        step[0] = rows.iter().map(|&(a, b, d)| (vec![a, b], d)).collect();
        step
    }).collect()
}

/// `chain` run as strata against the oracle at every state, C13 among the checks.
fn run_closure(chain: &crate::contract::Chain) {
    let prog = parse(CLOSURE).unwrap();
    let (mut bench, atoms) = bench();
    super::check::strata_run(&mut bench, atoms, &prog, chain).unwrap_or_else(|b| panic!("{} broken: {}", b.id, b.what));
}

/// R9: the ring (0364's reason for levels). 0 → 1, and 1 → … → 6 → 1. Removing e(0, 1) takes every q(0, _): each
/// has a derivation only through the ring, from rows of its own level or above. A recheck alone would keep all six.
#[test]
fn r9_the_ring() {
    let ring: Vec<(i64, i64, i32)> = std::iter::once((0, 1, 1)).chain((1..6).map(|i| (i, i + 1, 1))).chain([(6, 1, 1)]).collect();
    run_closure(&e_edits(&[ring, vec![(0, 1, -1)], vec![(0, 1, 1)]]));
}

/// R9: a deep cut. A 20-edge path, its middle edge removed (every row across the cut goes, a level a round), then
/// added back (each comes back, levelled again).
#[test]
fn r9_a_deep_cut_and_its_undo() {
    let path: Vec<(i64, i64, i32)> = (0..20).map(|i| (i, i + 1, 1)).collect();
    run_closure(&e_edits(&[path, vec![(10, 11, -1)], vec![(10, 11, 1)]]));
}

/// R9: a diamond. 0 → 1 → 3 and 0 → 2 → 3, then 3 → 4 → 5. One path's cut leaves the other's rows (q(0, 3) is
/// derived again from below); the second cut takes q(0, 3) and what it reached.
#[test]
fn r9_a_diamond() {
    let diamond = vec![(0, 1, 1), (0, 2, 1), (1, 3, 1), (2, 3, 1), (3, 4, 1), (4, 5, 1)];
    run_closure(&e_edits(&[diamond, vec![(1, 3, -1)], vec![(2, 3, -1)], vec![(1, 3, 1), (2, 3, 1)]]));
}

/// R9: a removal and an add in one step: a node's way in moves (its rows gone for now come back at their new levels).
#[test]
fn r9_a_way_in_moves() {
    let path: Vec<(i64, i64, i32)> = (0..8).map(|i| (i, i + 1, 1)).chain([(20, 21, 1)]).collect();
    run_closure(&e_edits(&[path, vec![(3, 4, -1), (21, 4, 1)], vec![(0, 20, 1)]]));
}

/// R9's *ring* and *deep cut* edits (`draw::Kind::Ring`, `Kind::DeepCut`): over chains of one kind alone, every step
/// after the first changes a row, and at least a third take a row: a ring's way in, or a long path's middle edge.
#[test]
fn r9_rings_and_deep_cuts_take_their_rows() {
    use super::draw::{Kind, chain_of};
    for kind in [Kind::Ring, Kind::DeepCut] {
        let (mut steps, mut empty, mut taken) = (0, 0, 0);
        for seed in 0..32 {
            let (chain, _) = chain_of(&mut Rng::new(seed), 8, &[kind]);
            for step in chain.iter().skip(1) {
                steps += 1;
                empty += usize::from(step.iter().all(Vec::is_empty));
                taken += usize::from(step.iter().flatten().any(|(_, d)| *d < 0));
            }
        }
        assert_eq!(empty, 0, "{kind:?}: {empty} of {steps} steps empty");
        assert!(taken * 3 >= steps, "{kind:?}: {taken} of {steps} steps take a row");
    }
}

/// R9: the closure over random chains that add and remove, every checker.
#[test]
fn r9_a_closure_keeps_every_invariant() {
    for seed in 0..4 {
        let prog = parse(CLOSURE).unwrap();
        let mut rng = Rng::new(seed);
        let (chain, kinds) = super::draw::chain(&mut rng, 8);
        let (edits, _) = super::draw::chain(&mut rng, 5);
        let (mut bench, atoms) = bench();
        super::check::strata_laws(&mut bench, atoms, &prog, &chain, &edits, &format!("closure seed {seed}"))
            .unwrap_or_else(|b| panic!("seed {seed}: {} broken: {}\nkinds: {kinds:?}\n{}", b.id, b.what, super::check::pasted(&prog, &chain, &edits)));
    }
}

/// R9's grid: a linear recursion, with negation over the strata below, its edits adding and removing.
#[test]
fn r9_grid() {
    grid(9, 16);
}


/// Chains over `e` and `f`: each step's rows, each with its relation (0 `e`, 1 `f`) and diff.
fn ef_edits(steps: &[Vec<(usize, i64, i64, i32)>]) -> crate::contract::Chain {
    steps.iter().map(|rows| {
        let mut step = vec![Vec::new(); super::INPUTS.len()];
        for &(k, a, b, d) in rows {
            step[k].push((vec![a, b], d));
        }
        step
    }).collect()
}

/// R10: mutual recursion: a ring through both relations, cut and restored.
#[test]
fn r10_mutual_recursion() {
    let prog = parse(super::check::R10_PROGRAMS[0]).unwrap();
    let start: Vec<(usize, i64, i64, i32)> = vec![(0, 0, 1, 1), (1, 1, 2, 1), (0, 2, 3, 1), (1, 3, 4, 1), (0, 4, 1, 1), (0, 9, 2, 1)];
    let chain = ef_edits(&[start, vec![(0, 0, 1, -1)], vec![(1, 3, 4, -1), (0, 0, 1, 1)], vec![(1, 3, 4, 1)]]);
    let (mut bench, atoms) = bench();
    super::check::strata_run(&mut bench, atoms, &prog, &chain).unwrap_or_else(|b| panic!("{} broken: {}", b.id, b.what));
}


/// R10: the non-linear closure over a path, cut in its middle, a way round added, and the cut undone.
#[test]
fn r10_non_linear_recursion() {
    let prog = parse(super::check::R10_PROGRAMS[1]).unwrap();
    let path: Vec<(i64, i64, i32)> = (0..9).map(|i| (i, i + 1, 1)).collect();
    let chain = e_edits(&[path, vec![(4, 5, -1)], vec![(2, 7, 1)], vec![(4, 5, 1), (8, 0, 1)], vec![(2, 7, -1), (1, 2, -1)]]);
    let (mut bench, atoms) = bench();
    super::check::strata_run(&mut bench, atoms, &prog, &chain).unwrap_or_else(|b| panic!("{} broken: {}", b.id, b.what));
}

/// R10: other support. `0 → 1 → 2` and `0 → 2`: `q(0, 2)` is level 1 by its edge. The edge removed, `q(0, 2)` goes
/// for now and comes back at level 2, from `q(0, 1)` and `q(1, 2)`; then the edge back, and it is level 1 again.
#[test]
fn r10_other_support() {
    let prog = parse(super::check::R10_PROGRAMS[1]).unwrap();
    let chain = e_edits(&[vec![(0, 1, 1), (1, 2, 1), (0, 2, 1), (2, 3, 1)], vec![(0, 2, -1)], vec![(0, 2, 1)]]);
    let (mut bench, atoms) = bench();
    super::check::strata_run(&mut bench, atoms, &prog, &chain).unwrap_or_else(|b| panic!("{} broken: {}", b.id, b.what));
}

/// R10: a row back at its old level. `0 → 1 → 3`: `q(0, 3)` is level 2. One step removes `1 → 3` and adds `0 → 2 → 3`:
/// `q(0, 3)` goes for now and comes back at level 2, so its change cancels at commit, while `q(1, 3)` goes.
#[test]
fn r10_a_row_back_at_its_old_level() {
    let prog = parse(super::check::R10_PROGRAMS[1]).unwrap();
    let chain = e_edits(&[vec![(0, 1, 1), (1, 3, 1), (3, 4, 1)], vec![(1, 3, -1), (0, 2, 1), (2, 3, 1)], vec![(1, 3, 1)]]);
    let (mut bench, atoms) = bench();
    super::check::strata_run(&mut bench, atoms, &prog, &chain).unwrap_or_else(|b| panic!("{} broken: {}", b.id, b.what));
}

/// R10's grid: mutual and non-linear recursion, with negation over the strata below, its edits adding and removing.
#[test]
fn r10_grid() {
    grid(10, 16);
}

/// Chains over any inputs: each step's rows, each with its input (`INPUTS`' place), its columns and its diff.
fn edits(steps: &[Vec<(usize, Vec<i64>, i32)>]) -> crate::contract::Chain {
    steps.iter().map(|rows| {
        let mut step = vec![Vec::new(); super::INPUTS.len()];
        for (k, r, d) in rows {
            step[*k].push((r.clone(), *d));
        }
        step
    }).collect()
}

/// R11: an edit below the part flips a negation inside it. A path `0 → … → 5`; `g(2)` added makes `p(2)`, so every
/// `q(_, 2)` and every row through 2 goes (and `r`'s counts and `s`'s negation follow); `g(2)` gone again brings them
/// back; then `g(4)` comes as `g(7)` goes.
#[test]
fn r11_an_edit_below_flips_a_negation() {
    let prog = parse(super::check::R11_PROGRAM).unwrap();
    let (e, g) = (0, 2);
    let path: Vec<(usize, Vec<i64>, i32)> = (0..5).map(|i| (e, vec![i, i + 1], 1)).chain([(e, vec![3, 1], 1), (g, vec![7], 1)]).collect();
    let chain = edits(&[path, vec![(g, vec![2], 1)], vec![(g, vec![2], -1)], vec![(g, vec![4], 1), (g, vec![7], -1)]]);
    let (mut bench, atoms) = bench();
    super::check::strata_run(&mut bench, atoms, &prog, &chain).unwrap_or_else(|b| panic!("{} broken: {}", b.id, b.what));
}

/// R11: recursion through negation is refused by the lowering, by name: a rule that negates its own head, and one
/// that negates a head whose rules read its own.
#[test]
fn r11_recursion_through_negation_is_refused() {
    for text in ["q(x, y) :- e(x, y), !q(y, x).", "q(x, y) :- e(x, y), !r(x, y).\nr(x, y) :- q(x, y), f(x, y)."] {
        let (mut bench, atoms) = bench();
        let e = super::staged::<true>(&mut bench, atoms, &parse(text).unwrap()).err().unwrap_or_else(|| panic!("{text}: staged"));
        assert!(e.contains("chains refused") && e.contains("negation of its own recursive part"), "{text}: {e}");
    }
}

/// R11's grid: a recursive part over a negated lower stratum, read above it counted or negated.
#[test]
fn r11_grid() {
    grid(11, 16);
}

/// R12's documents: `n` of them in pairs, document `d` holding `e(d, 10 + d)`, `e(d, d ^ 1)` (an edge to its pair's
/// document), `f(d, 10 + d)` and `g(d)`: a pair's rows reach each other's, no other pair's.
fn documents(n: i64) -> Vec<(usize, Vec<i64>, i32)> {
    (0..n).flat_map(|d| [(0, vec![d, 10 + d], 1), (0, vec![d, d ^ 1], 1), (1, vec![d, 10 + d], 1), (2, vec![d], 1)]).collect()
}

/// R12, L7 (partition work): one document of many edited. Document 0's rows change (`e(0, 10)` gone, `e(0, 12)`
/// added); each stage's work for the edit is the same over 4 documents as over 8: the pairs it leaves alone cost
/// nothing.
#[test]
fn r12_one_document_of_many_edited() {
    let prog = parse(super::check::R12_PROGRAM).unwrap();
    let edit = vec![(0, vec![0, 10], -1), (0, vec![0, 12], 1)];
    let work = |n: i64| {
        let (mut bench, atoms) = bench();
        let w = super::check::strata_run(&mut bench, atoms, &prog, &edits(&[documents(n), edit.clone()])).unwrap_or_else(|b| panic!("{n} documents: {} broken: {}", b.id, b.what));
        w[1].iter().map(|s| (s.0.rows_read, s.0.probes, s.0.rows_written, s.1, s.2.iter().map(|p| p.3).sum::<u64>())).collect::<Vec<_>>()
    };
    assert_eq!(work(4), work(8), "L7: an edit of one document costs work with the documents it leaves alone");
}

/// R12, D5: a document gone. Every row of document 1 leaves every input; each head's rows from it alone go (C1 at every
/// state: none is left), those another document also derives stay; then it comes back.
#[test]
fn r12_a_document_gone() {
    let prog = parse(super::check::R12_PROGRAM).unwrap();
    let start = documents(4);
    let gone: Vec<(usize, Vec<i64>, i32)> = start.iter().filter(|(_, r, _)| r[0] == 1).map(|(k, r, _)| (*k, r.clone(), -1)).collect();
    let back: Vec<(usize, Vec<i64>, i32)> = gone.iter().map(|(k, r, _)| (*k, r.clone(), 1)).collect();
    let (mut bench, atoms) = bench();
    super::check::strata_run(&mut bench, atoms, &prog, &edits(&[start, gone, back])).unwrap_or_else(|b| panic!("{} broken: {}", b.id, b.what));
}

/// R12: a cross-file row whose support moves from one document to another. `p(5)` is derived from `e(1, 5)`; one step
/// removes it and adds `e(2, 5)`: `p(5)` stays (its change cancels), while `q` and `r` move with the edge.
#[test]
fn r12_support_moves_between_documents() {
    let prog = parse(super::check::R12_PROGRAM).unwrap();
    let mut start = documents(3);
    start.push((0, vec![1, 5], 1));
    let moved = vec![(0, vec![1, 5], -1), (0, vec![2, 5], 1)];
    let (mut bench, atoms) = bench();
    super::check::strata_run(&mut bench, atoms, &prog, &edits(&[start, moved.clone(), moved.iter().map(|(k, r, d)| (*k, r.clone(), -d)).collect()])).unwrap_or_else(|b| panic!("{} broken: {}", b.id, b.what));
}

/// R12's grid: every feature to R11, its edits of documents too: one edited, one gone, a row moved between two.
#[test]
fn r12_grid() {
    grid(12, 16);
}

/// R13's hand-written rows: each state's outputs, by name, as rows of values (`v`: a number, or a text by `id`); each
/// counted output's counts (`#counts`) too, every row derived once.
fn texts_hand(states: TextStates<'_>, id: &dyn Fn(&str) -> i64) -> HandRows {
    let value = |v: &V| match v {
        V::N(n) => *n,
        V::T(t) => id(t),
    };
    states
        .iter()
        .map(|st| {
            st.iter()
                .flat_map(|(n, rs)| {
                    let rows: Vec<Vec<i64>> = rs.iter().map(|r| r.iter().map(value).collect()).collect();
                    let counts = rows.iter().map(|r| r.iter().copied().chain([1]).collect()).collect();
                    [(n.to_string(), rows), (format!("{n}#counts"), counts)]
                })
                .collect()
        })
        .collect()
}

/// A value of a hand-written row (R13): a number, or a text.
enum V {
    N(i64),
    T(&'static str),
}
use V::{N, T};

/// The atoms of `bench` named `t`: one, for a text a run made however often it was made, lost and made again.
fn atoms_named(bench: &Bench, atoms: Atoms, t: &str) -> usize {
    (1..=i64::from(atoms.count(&bench.dir))).filter(|&v| atoms.name(&bench.dir, v) == t).count()
}

/// R13: a made text interned by two documents. Documents 1 and 2 each make `"az"` (`"a"` then `"z"`, a text no document
/// holds) in one step; one goes, the other keeps it; then neither, then one again. One atom of it, whoever made it.
#[test]
fn r13_a_made_text_interned_by_two_documents() {
    let (bench, atoms) = named_case_by(super::check::R13_CASES[0].0, super::check::R13_CASES[0].1, super::check::R13_CASES[0].2, &|id| {
        texts_hand(
            &[
                &[("q", &[&[N(1), T("az")], &[N(2), T("az")], &[N(2), T("bz")]])],
                &[("q", &[&[N(2), T("az")], &[N(2), T("bz")]])],
                &[("q", &[&[N(2), T("bz")]])],
                &[("q", &[&[N(1), T("az")], &[N(2), T("bz")]])],
            ],
            id,
        )
    });
    assert_eq!(atoms_named(&bench, atoms, "az"), 1, "one atom of a text two documents made");
}

/// R13: a text gone and back keeps its atom. `"XA"`, the upper case of `"xa"`, made, its one row gone, then made
/// again: the rows at the first state and the last name the same atom (C1 holds both to the atoms after the run), and
/// there is one.
#[test]
fn r13_a_text_gone_and_back_keeps_its_atom() {
    let (bench, atoms) = named_case_by(super::check::R13_CASES[1].0, super::check::R13_CASES[1].1, super::check::R13_CASES[1].2, &|id| {
        texts_hand(&[&[("q", &[&[N(1), T("XA")], &[N(1), T("B")]])], &[("q", &[&[N(1), T("B")]])], &[("q", &[&[N(1), T("XA")], &[N(1), T("B")]])]], id)
    });
    assert_eq!(atoms_named(&bench, atoms, "XA"), 1, "a text gone and back keeps its atom");
}

/// R13: an arithmetic filter flipped by a rewrite. `q` keeps `e(x, y)` where `y` is `x + 2` (a call tested, both
/// sides bound), `p` the `x` whose `y * 2` passes 10 (a call bound, then filtered); rewrites move rows in and out of
/// both.
#[test]
fn r13_an_arithmetic_filter_flipped_by_a_rewrite() {
    named_case(
        super::check::R13_CASES[2].0,
        super::check::R13_CASES[2].1,
        super::check::R13_CASES[2].2,
        &[
            &[("q", &[&[1, 3], &[4, 6]]), ("p", &[&[4]]), ("p#counts", &[&[4, 1]])],
            &[("q", &[&[1, 3], &[2, 4], &[4, 6]]), ("p", &[&[4]]), ("p#counts", &[&[4, 1]])],
            &[("q", &[&[2, 4], &[4, 6]]), ("p", &[&[1], &[4]]), ("p#counts", &[&[1, 1], &[4, 1]])],
            &[("q", &[&[2, 4]]), ("p", &[&[1]]), ("p#counts", &[&[1, 1]])],
        ],
    );
}

/// R13: a concatenation run backwards. `q` binds `s`, the text that `"b"` follows to make `t`: the call's inverse (a
/// suffix taken off), no row where `t` does not end so; rewrites change `t`, and so `s`.
#[test]
fn r13_a_concatenation_run_backwards() {
    named_case_by(super::check::R13_CASES[3].0, super::check::R13_CASES[3].1, super::check::R13_CASES[3].2, &|id| {
        texts_hand(
            &[
                &[("q", &[&[N(1), T("a")], &[N(2), T("x")]])],
                &[("q", &[&[N(1), T("a")], &[N(2), T("x")], &[N(3), T("ba")]])],
                &[("q", &[&[N(1), T("ab")], &[N(2), T("x")], &[N(3), T("ba")]])],
                &[("q", &[&[N(1), T("ab")], &[N(3), T("ba")]])],
            ],
            id,
        )
    });
}

/// R13 T10: `match` over a text, its whole text (`^(?:re)$`): `q` binds its group (`"aab"` gives `"aa"`, `"bab"` and
/// `"abab"` nothing), `r` reads the group `f` bound, and `p` keeps the documents with a text that does not match.
#[test]
fn r13_a_match_binds_reads_and_negates_its_groups() {
    let c = super::check::R13_CASES[4];
    named_case_by(c.0, c.1, c.2, &|id| {
        texts_hand(
            &[
                &[("q", &[&[N(1), T("a")], &[N(3), T("aa")]]), ("p", &[&[N(2)]]), ("r", &[&[N(1), T("a")]])],
                &[("q", &[&[N(1), T("a")], &[N(3), T("aa")]]), ("p", &[&[N(2)]]), ("r", &[&[N(1), T("a")], &[N(3), T("aa")]])],
                &[("q", &[&[N(1), T("a")]]), ("p", &[&[N(2)]]), ("r", &[&[N(1), T("a")]])],
                &[("q", &[&[N(1), T("a")], &[N(2), T("a")]]), ("p", &[&[N(2)]]), ("r", &[&[N(1), T("a")]])],
            ],
            id,
        )
    });
}

/// R13 T10: `match_all`'s rows: `s` each match's ordinal and its group (`"abab"` two, `"abb"` one: matches never
/// overlap), `r` each run of `b`s by where it starts.
#[test]
fn r13_match_alls_rows_bind_ordinals_starts_and_groups() {
    let c = super::check::R13_CASES[5];
    named_case_by(c.0, c.1, c.2, &|id| {
        texts_hand(
            &[
                &[("s", &[&[N(1), N(0), T("a")], &[N(1), N(1), T("a")], &[N(2), N(0), T("a")]]), ("r", &[&[N(1), N(1)], &[N(1), N(3)], &[N(2), N(0)], &[N(2), N(2)]])],
                &[("s", &[&[N(1), N(0), T("a")], &[N(1), N(1), T("a")], &[N(3), N(0), T("b")]]), ("r", &[&[N(1), N(1)], &[N(1), N(3)], &[N(3), N(0)]])],
                &[("s", &[&[N(1), N(0), T("a")], &[N(3), N(0), T("b")]]), ("r", &[&[N(1), N(1)], &[N(3), N(0)]])],
            ],
            id,
        )
    });
}

/// R13 T10: the regex functions. `rx_replace` reads `$1` (an empty group gives `"[]"`); `irx` folds case; `rx` of a
/// pattern regex refuses is 0; `count_matches` takes its pattern first; `rx_extract` has no value without a match.
/// `s` reads every body column, so it is not counted.
#[test]
fn r13_the_regex_functions_as_regex_means_them() {
    let c = super::check::R13_CASES[6];
    named_case_by(c.0, c.1, c.2, &|id| {
        let mut hand = texts_hand(
            &[
                &[
                    ("q", &[&[N(1), T("AB")], &[N(2), T("b[b]")], &[N(3), T("[]B")]]),
                    ("p", &[&[N(1)], &[N(3)]]),
                    ("r", &[&[N(1), N(0)], &[N(2), N(1)], &[N(3), N(1)]]),
                    ("s", &[&[N(2), T("bab"), T("b")]]),
                ],
                &[
                    ("q", &[&[N(1), T("AB")], &[N(2), T("[b][b]")], &[N(3), T("[]B")]]),
                    ("p", &[&[N(1)], &[N(2)], &[N(3)]]),
                    ("r", &[&[N(1), N(0)], &[N(2), N(2)], &[N(3), N(1)]]),
                    ("s", &[&[N(2), T("abab"), T("b")]]),
                ],
                &[
                    ("q", &[&[N(1), T("x[]")], &[N(2), T("[b][b]")], &[N(3), T("[]B")]]),
                    ("p", &[&[N(2)], &[N(3)]]),
                    ("r", &[&[N(1), N(1)], &[N(2), N(2)], &[N(3), N(1)]]),
                    ("s", &[&[N(2), T("abab"), T("b")]]),
                ],
            ],
            id,
        );
        for st in &mut hand {
            st.retain(|(n, _)| n != "s#counts");
        }
        hand
    });
}

/// R13 T10: patterns from data: `p` keeps a document whose text `f`'s pattern matches whole, `s` counts each pattern's
/// matches (`"aba"` none in `"ab"`); `rx_group` by name and `replace_all` beside them.
#[test]
fn r13_patterns_from_data_and_groups_by_name() {
    let c = super::check::R13_CASES[7];
    named_case_by(c.0, c.1, c.2, &|id| {
        texts_hand(
            &[
                &[("q", &[&[N(1), T("b")], &[N(2), T("b")]]), ("r", &[&[N(1), T("xax")], &[N(2), T("axa")]]), ("p", &[&[N(2)]]), ("s", &[&[N(1), T("b"), N(2)], &[N(2), T("aba"), N(1)]])],
                &[("q", &[&[N(1), T("b")], &[N(2), T("b")]]), ("r", &[&[N(1), T("xax")], &[N(2), T("axa")]]), ("p", &[&[N(2)]]), ("s", &[&[N(1), T("b"), N(2)], &[N(1), T("ab"), N(1)], &[N(2), T("aba"), N(1)]])],
                &[("q", &[&[N(1), T("b")]]), ("r", &[&[N(1), T("xax")], &[N(2), T("ax")]]), ("s", &[&[N(1), T("b"), N(2)], &[N(1), T("ab"), N(1)], &[N(2), T("aba"), N(0)]])],
                &[("q", &[&[N(1), T("b")]]), ("r", &[&[N(1), T("xax")], &[N(2), T("ax")]]), ("s", &[&[N(1), T("ab"), N(1)], &[N(2), T("aba"), N(0)]])],
            ],
            id,
        )
    });
}

/// R13's draw: its grid's programs hold calls of every function, each form among them (a result bound, a result
/// tested, an operand bound backwards), none in a recursive rule; its chains change keys' texts (`Kind::Retext`).
#[test]
fn r13_draws_calls_of_every_form() {
    use super::spec::{Fun, Lit, Term};
    let (mut funs, mut forms, mut retexts) = (BTreeSet::new(), BTreeSet::new(), 0);
    for seed in 0..16 {
        let (prog, _, _, kinds) = super::check::drawn_case(13, seed);
        retexts += kinds.iter().filter(|k| **k == super::draw::Kind::Retext).count();
        for r in &prog.rules {
            let mut bound: BTreeSet<&str> = BTreeSet::new();
            for l in &r.body {
                if let Lit::Atom { args, neg: false, .. } = l {
                    bound.extend(args.iter().filter_map(|t| if let Term::Var(v) = t { Some(v.as_str()) } else { None }));
                }
            }
            for l in &r.body {
                if let Lit::Call { f, args, out } = l {
                    let part = prog.strata().into_iter().find(|p| p.contains(&r.head)).unwrap_or_default();
                    let reads_own = r.body.iter().any(|l| matches!(l, Lit::Atom { rel, .. } if part.contains(rel)));
                    assert!(!reads_own, "a call in a recursive rule of {}: {r:?}", r.head);
                    funs.insert(f.name());
                    let free = |t: &Term| matches!(t, Term::Var(v) if !bound.contains(v.as_str()));
                    forms.insert(if args.iter().any(free) {
                        "backwards"
                    } else if free(out) {
                        "bound"
                    } else {
                        "tested"
                    });
                    for t in args.iter().chain([out]) {
                        if let Term::Var(v) = t {
                            bound.insert(v.as_str());
                        }
                    }
                }
            }
        }
    }
    let all: BTreeSet<&str> = Fun::ALL.iter().map(|f| f.name()).collect();
    assert_eq!(funs, all, "every function called");
    assert_eq!(forms, ["backwards", "bound", "tested"].into_iter().collect(), "every form of call");
    assert!(retexts > 0, "a key's text changed");
}

/// R13's grid: every feature to R12, and calls: arithmetic and texts bound, tested, and run backwards, over values
/// that are texts, with edits that change a key's text.
#[test]
fn r13_grid() {
    grid(13, 16);
}

/// The trace mode's sweep (`super::trace`), run by hand: every rung's grid over `RERAIL_LADDER_SEEDS` seeds (16 by
/// default) and the named programs over 4, each case traced to `RERAIL_LADDER_TRACE`, every broken case gathered, not
/// the first: then `scripts/check/ladder_trace.py FILE` ranks where the work goes.
///
/// `RERAIL_LADDER_TRACE=FILE cargo test -p rerail-delta-exec --lib --features test-hooks -- --ignored --exact ladder::tests::trace_sweep`
#[test]
#[ignore = "the trace mode's sweep: run by hand with RERAIL_LADDER_TRACE"]
fn trace_sweep() {
    use super::check::{R0_PROGRAMS, R6_PROGRAM, R8_PROGRAM, R10_PROGRAMS, R11_PROGRAM, R12_PROGRAM};
    assert!(super::trace::on(), "the sweep traces to RERAIL_LADDER_TRACE: set it to a file");
    let seeds = std::env::var("RERAIL_LADDER_SEEDS").ok().and_then(|s| s.parse().ok()).unwrap_or(16);
    let mut failed = Vec::new();
    let named = R0_PROGRAMS.into_iter().chain([R6_PROGRAM, R8_PROGRAM]).chain(R10_PROGRAMS).chain([R11_PROGRAM, R12_PROGRAM]);
    for text in named {
        for seed in 0..4 {
            let (mut bench, atoms) = bench();
            if let Err(e) = program_case(&mut bench, atoms, text, seed) {
                failed.push(e.lines().next().unwrap_or_default().to_string());
            }
        }
    }
    for rung in 1..=12 {
        for seed in 0..seeds {
            let (mut bench, atoms) = bench();
            if let Err(e) = grid_case(&mut bench, atoms, rung, seed) {
                failed.push(e.lines().next().unwrap_or_default().chars().take(200).collect());
            }
        }
    }
    eprintln!("the sweep: {} cases broke (each a row of the trace):\n{}", failed.len(), failed.join("\n"));
}

/// P9: a negation's flip in a recursive rule, planned to join `e` by the flipped `z` before `q` by `y` (the change binds
/// `z`): the planned order adds a frame column key order did not (`e` a join where key order tested it), so the frame
/// is widened past key order's widest. With the frame not widened, the flip's removals all read one `q` row.
#[test]
fn r11_a_planned_flip_widens_the_frame() {
    let prog = parse("q(x, y) :- e(x, y), !g(y).\nq(x, z) :- q(x, y), e(y, z), !g(z).\n").unwrap();
    let (e, g) = (0, 2);
    let path: Vec<(usize, Vec<i64>, i32)> = (0..5).map(|i| (e, vec![i, i + 1], 1)).chain([(e, vec![3, 1], 1), (g, vec![7], 1)]).collect();
    let chain = edits(&[path, vec![(g, vec![2], 1)], vec![(g, vec![2], -1)], vec![(g, vec![4], 1), (g, vec![7], -1)]]);
    let (mut bench, atoms) = bench();
    super::check::strata_run(&mut bench, atoms, &prog, &chain).unwrap_or_else(|b| panic!("{} broken: {}", b.id, b.what));
}

/// C8's no growth (AD-028): a read of a state by no key is counted, and is growth where C8 compares. `q(x, y) :- g(x),
/// g(y)` from a change of `g` reads all of `g` for its other atom: at 2N its copy too. The program is not connected,
/// so C8 does not compare it in a run; here its counts are checked, and C8 compares them as it would a connected
/// program's.
#[test]
fn c8_counts_a_read_by_no_key_as_growth() {
    let prog = parse("q(x, y) :- g(x), g(y).\n").unwrap();
    let base = super::draw::parse_chain("+g(1) +g(2) +g(3)").unwrap();
    let edits = super::draw::parse_chain("+g(4)").unwrap();
    let (mut bench, atoms) = bench();
    let (works, amortized, _) = super::check::doubling(&mut bench, atoms, &prog, &base, &edits, "no key").unwrap();
    let (n, n2) = (works[0][1].5, works[1][1].5);
    assert!(n >= 3 && n2 >= n + 3, "g read whole by no key: its 3 rows at N, and the copy's 3 more at 2N: {n}, {n2}");
    let broke = super::check::guarantees(&prog, &super::check::doubled(&base, &edits), &works, &amortized, true, &super::AtomTexts::of(&bench.dir, atoms)).unwrap_err();
    assert!(broke.what.contains(&format!("edit 1 at 2N read {n2} rows of a state by no key")), "{}", broke.what);
}
