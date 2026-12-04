//! The UKL versions' checks that need no device: the layout header the kernels read is the twins'.

use crate::dir::Directory;
use crate::op::Runner;

/// The checked-in layout header is the one the twins' constants give.
#[test]
fn the_layout_header_is_the_twins() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../ukl/lib/ukl/delta/layout.h");
    let want = super::layout_h();
    if std::env::var_os("RERAIL_WRITE_LAYOUT").is_some() {
        std::fs::write(path, &want).unwrap();
    }
    assert_eq!(include_str!("../../ukl/lib/ukl/delta/layout.h"), want, "RERAIL_WRITE_LAYOUT=1 writes it again");
}

/// The *Priced Chain Orders* page's P3: `plan_order` over `p(x, y, z) :- a(x), b(x, y), c(x, z).`, each `x` a hundred
/// rows of `b` and one of `c`. `a`'s term is priced cheaper with `c` before `b`, chosen, and its chain rewritten so;
/// `b`'s and `c`'s terms have one join left and keep key order; the cold chain and the recheck are priced too.
#[test]
fn a_line_is_put_in_its_cheapest_order() {
    use crate::dir::Directory;
    use crate::op::Runner;
    use rerail_delta_twins::chains as twin;
    let mut dir = Directory::default();
    let x = super::skewed_rules(&mut dir);
    let (chains, atoms) = (x.chains.block, x.chains.atoms);
    let case = super::plan_launch(&mut dir, x, 0);
    let cpu = Runner::new().unwrap();
    cpu.run(&dir, &crate::chains::PLAN_ORDER, &case.slots, &case.params, crate::op::Tiling::WHOLE).unwrap();
    let memo = case.slots[twin::MEMO];
    let l = dir.read("plan", &[chains, memo]).unwrap();
    let (ch, m) = (l.block(0), l.block(1));
    let sym = |s: &str| crate::sym::Atoms(atoms).find(&dir, s).unwrap() as u32;
    let (a, b, c) = (sym("a"), sym("b"), sym("c"));
    let mut seen = Vec::new();
    for xx in 0..twin::answer(ch).chains as usize {
        let w: Vec<u32> = twin::chain_words_at(ch, twin::chain_at(ch, xx)).collect();
        // Each step's relation, in the order the chain runs them.
        let (mut s, mut rels) = (twin::CHAIN_WORDS, Vec::new());
        for _ in 0..w[6] {
            rels.push(w[s + 1]);
            s += twin::STEP_WORDS + twin::COL_WORDS * w[s + 2] as usize;
        }
        let e = twin::MEMO_AT + twin::MEMO_ENTRY * xx;
        let word32 = |at: usize| u32::from_le_bytes(m[at..at + 4].try_into().unwrap());
        let word64 = |at: usize| u64::from_le_bytes(m[at..at + 8].try_into().unwrap());
        let (state, price, key) = (word32(e + twin::ME_STATE), word64(e + twin::ME_PRICE), word64(e + twin::ME_KEY_PRICE));
        assert!(price <= key, "chain {xx}: never above key order ({price} over {key})");
        seen.push((w[4], w[5], rels.clone(), state, price, key));
        if w[5] == twin::WAVE_CROSS && w[4] == 0 {
            // `a`'s term: its change, then `c` by `x` (one row), then `b` (a hundred).
            assert_eq!(rels, vec![a, c, b], "a's term in its priced order");
            assert_eq!(state, twin::PLANNED_PRICED, "priced cheaper than key order: {price} against {key}");
            assert!(price < key);
        }
    }
    assert!(seen.iter().any(|s| s.0 == 0 && s.1 == twin::WAVE_CROSS), "a's term among {seen:?}");
    assert!(seen.iter().all(|s| s.3 != twin::PLANNED_UNPRICED), "every line priced: {seen:?}");
}

/// P4's memo entry of the cross-file term of `chains` whose first step reads `rel` (`atoms`' symbol): its number.
#[cfg(test)]
fn term_of(dir: &crate::dir::Directory, chains: &crate::chains::Chains, rel: &str) -> usize {
    use rerail_delta_twins::chains as twin;
    let sym = crate::sym::Atoms(chains.atoms).find(dir, rel).unwrap() as u32;
    let l = dir.read("chains", &[chains.block]).unwrap();
    let ch = l.block(0);
    (0..twin::answer(ch).chains as usize)
        .find(|&x| {
            let w: Vec<u32> = twin::chain_words_at(ch, twin::chain_at(ch, x)).collect();
            w[5] == twin::WAVE_CROSS && w[4] != twin::NONE32 && w[twin::CHAIN_WORDS + 1] == sym
        })
        .unwrap_or_else(|| panic!("{rel}'s term"))
}

/// A memo entry's words: `(at, bytes)` read as a u32 or a u64.
#[cfg(test)]
fn memo_word(dir: &crate::dir::Directory, chains: &crate::chains::Chains, x: usize, at: usize, bytes: usize) -> u64 {
    use rerail_delta_twins::chains as twin;
    let l = dir.read("memo", &[chains.memo]).unwrap();
    let e = twin::MEMO_AT + twin::MEMO_ENTRY * x + at;
    let b = &l.block(0)[e..e + bytes];
    match bytes {
        8 => u64::from_le_bytes(b.try_into().unwrap()),
        4 => u64::from(u32::from_le_bytes(b.try_into().unwrap())),
        _ => u64::from(b[0]),
    }
}

/// The *Priced Chain Orders* page's P4: a wave's frame operators count each line's steps into its memo, and
/// `plan_lines` folds them: `p(x, y, z) :- a(x), b(x, y), c(x, z).`, its change `a(4)` meeting one `c(4, _)` and one
/// `b(4, _)`. `a`'s term observed one match a binding at `b` and at `c` (each bound by `x`, its first column), its
/// work each step's bindings and matches, its first step one binding; not yet planned and its change has rows, so
/// due, greedy (0123 §9).
#[test]
fn a_line_measures_its_steps_and_is_due_when_its_change_first_has_rows() {
    use rerail_delta_twins::chains as twin;
    let mut dir = Directory::default();
    let cpu = Runner::new().unwrap();
    let x = super::skewed_rules(&mut dir);
    let rels = super::waved(&mut dir, &x);
    crate::chains::plan_lines(&cpu, &mut dir, &x.chains, rels, false).unwrap();
    let t = term_of(&dir, &x.chains, "a");
    let w = |at: usize, n: usize| memo_word(&dir, &x.chains, t, at, n);
    // Key places: a 0, b 1, c 2.
    for kp in [1usize, 2] {
        assert_eq!((w(twin::ME_OBS + 8 * kp, 8), w(twin::ME_OBS_MASK + 4 * kp, 4)), (twin::Q, 1), "key place {kp}: one match a binding, bound by x");
    }
    assert_eq!((w(twin::ME_OBS, 8), w(twin::ME_OBS_MASK, 4)), (twin::Q, 0), "the change: one row, read by no bound column");
    assert_eq!(w(twin::ME_FIRST, 4), 1, "one row of change");
    assert!(w(twin::ME_RAN, 8) >= 6, "a binding and a match at each of three steps at least: {}", w(twin::ME_RAN, 8));
    assert_eq!(w(twin::ME_DUE, 4), u64::from(twin::DUE_GREEDY));
    for at in [twin::ME_SEEN, twin::ME_FOUND] {
        assert!((0..twin::MAX_STEPS).all(|q| w(at + 4 * q, 4) == 0), "the counts read again from none");
    }
}

/// P4, 0122 §1: a kept order stands while its work, grown by its relations' growth since it was priced, is under a
/// search's; past it, the line is due. `a`'s term is priced over `b` of 4 rows (3, and its edit's), then `b` has 1,201:
/// its work (none yet, so one row) grown 300 times passes 250, as `c`'s term's does (it joins `b` too). `b`'s term joins
/// `a` and `c`, which did not grow: not due.
#[test]
fn a_line_whose_relations_grew_past_a_search_is_due() {
    use rerail_delta_twins::chains as twin;
    let mut dir = Directory::default();
    let cpu = Runner::new().unwrap();
    let a: Vec<Vec<i64>> = (1..=3).map(|x| vec![x]).collect();
    let c: Vec<Vec<i64>> = (1..=3).map(|x| vec![x, 7]).collect();
    let small: Vec<Vec<i64>> = (1..=3).map(|x| vec![x, 0]).collect();
    let big: Vec<Vec<i64>> = (1..=3).flat_map(|x| (0..400).map(move |y| vec![x, y])).collect();
    let src = "p(x, y, z) :- a(x), b(x, y), c(x, z).\n";
    let ins = |b: &Vec<Vec<i64>>| vec![("a", a.clone(), vec![(vec![4], 1)]), ("b", b.clone(), vec![(vec![4, 0], 1)]), ("c", c.clone(), vec![(vec![4, 7], 1)])];
    let x = super::rule_over(&mut dir, src, &ins(&small), 3);
    let rels = crate::wave::rels_block(&mut dir, &x.binds, &x.shapes, None).unwrap();
    crate::chains::plan_order(&cpu, &mut dir, &x.chains, rels, 0, false).unwrap();
    // The same chains over `b` grown.
    let grown = super::rule_over(&mut dir, src, &ins(&big), 3);
    let rels = crate::wave::rels_block(&mut dir, &grown.binds, &grown.shapes, None).unwrap();
    crate::chains::plan_lines(&cpu, &mut dir, &x.chains, rels, false).unwrap();
    let due = |r: &str| memo_word(&dir, &x.chains, term_of(&dir, &x.chains, r), twin::ME_DUE, 4) as u32;
    assert_eq!(due("a"), twin::DUE_GREEDY, "a's term: b grew 300 times");
    assert_eq!(memo_word(&dir, &x.chains, term_of(&dir, &x.chains, "a"), twin::ME_ROWS + 4, 4), 4, "b's rows when a's term was priced");
    assert_eq!(due("c"), twin::DUE_GREEDY, "c's term: b grew 300 times");
    assert_eq!(due("b"), twin::DUE_NONE, "b's term: a and c did not grow");
}

/// P4, 0123 §7: a line priced under a search's work that ran a search's work or more is searched at its next plan.
/// `b(4, _)` has 300 rows among 5,000 keys of one row each: its sketch prices a binding of `x` at about 18 rows, so `a`'s
/// term (its change `a(4)`) is priced under 250; it walks 300.
#[test]
fn a_line_that_ran_past_its_price_is_searched() {
    use rerail_delta_twins::chains as twin;
    let mut dir = Directory::default();
    let cpu = Runner::new().unwrap();
    let a: Vec<Vec<i64>> = (1..=3).map(|x| vec![x]).collect();
    let b: Vec<Vec<i64>> = (1000..6000).map(|x| vec![x, 0]).chain((0..300).map(|y| vec![4, y])).collect();
    let c: Vec<Vec<i64>> = vec![vec![4, 7]];
    let x = super::rule_over(&mut dir, "p(x, y, z) :- a(x), b(x, y), c(x, z).\n", &[("a", a, vec![(vec![4], 1)]), ("b", b, vec![(vec![9999, 1], 1)]), ("c", c, vec![(vec![5, 7], 1)])], 3);
    let rels = crate::wave::rels_block(&mut dir, &x.binds, &x.shapes, None).unwrap();
    crate::chains::plan_order(&cpu, &mut dir, &x.chains, rels, 0, false).unwrap();
    let t = term_of(&dir, &x.chains, "a");
    let price = memo_word(&dir, &x.chains, t, twin::ME_PRICE, 8);
    assert!(price < twin::SEARCH_WORK, "a's term priced under a search: {price}");
    let rels = super::waved(&mut dir, &x);
    crate::chains::plan_lines(&cpu, &mut dir, &x.chains, rels, false).unwrap();
    let ran = memo_word(&dir, &x.chains, t, twin::ME_RAN, 8);
    assert!(ran >= twin::SEARCH_WORK, "it walked b's 300: {ran}");
    assert_eq!(memo_word(&dir, &x.chains, t, twin::ME_DUE, 4) as u32, twin::DUE_SEARCH);
    // Planned again, listed: priced now with what it observed, no longer due.
    crate::chains::plan_order(&cpu, &mut dir, &x.chains, rels, 0, true).unwrap();
    assert_eq!(memo_word(&dir, &x.chains, t, twin::ME_DUE, 4) as u32, twin::DUE_NONE);
    let now = memo_word(&dir, &x.chains, t, twin::ME_PRICE, 8);
    assert!(now >= 300, "priced by b's observed 300 a binding: {now}");
}

/// P4, the search: `p(x, y, w) :- s(x), c(x, w), a(x, y), b(y).` After a wave in key order, each `x` was seen to meet
/// two `c` rows and ten `a` rows, and one `y` in ten to meet a `b` row (observed fan-outs 2, 10 and 0.1). Greedy takes
/// `c` first (2 is less than 10) and so carries twice the bindings into `a` and `b`: 47 a binding of `s`, key order's
/// too. The search finds `a` (its `b` tested at once) then `c`: 25. Ten rows of change price greedy past a search's
/// work, so it searches.
#[test]
fn a_search_finds_the_order_greedy_misses() {
    use rerail_delta_twins::chains as twin;
    let mut dir = Directory::default();
    let cpu = Runner::new().unwrap();
    let xs = 1..=10i64;
    let s: Vec<Vec<i64>> = vec![vec![99]];
    let a: Vec<Vec<i64>> = xs.clone().flat_map(|x| (0..10).map(move |y| vec![x, y])).collect();
    let c: Vec<Vec<i64>> = xs.clone().flat_map(|x| (0..2).map(move |w| vec![x, w])).collect();
    let b: Vec<Vec<i64>> = vec![vec![0]];
    let edit: Vec<(Vec<i64>, i32)> = xs.map(|x| (vec![x], 1)).collect();
    let x = super::rule_over(&mut dir, "p(x, y, w) :- s(x), c(x, w), a(x, y), b(y).\n", &[("s", s, edit), ("c", c, vec![(vec![99, 0], 1)]), ("a", a, vec![(vec![99, 0], 1)]), ("b", b, vec![(vec![50], 1)])], 3);
    let rels = super::waved(&mut dir, &x);
    crate::chains::plan_lines(&cpu, &mut dir, &x.chains, rels, false).unwrap();
    let t = term_of(&dir, &x.chains, "s");
    assert_eq!(memo_word(&dir, &x.chains, t, twin::ME_FIRST, 4), 10, "ten rows of change");
    // Key places: s 0, c 1, a 2, b 3.
    let obs = |kp: usize| memo_word(&dir, &x.chains, t, twin::ME_OBS + 8 * kp, 8);
    assert_eq!((obs(1), obs(2), obs(3)), (2 * twin::Q, 10 * twin::Q, twin::Q / 10), "observed fan-outs");
    crate::chains::plan_order(&cpu, &mut dir, &x.chains, rels, 0, false).unwrap();
    let state = memo_word(&dir, &x.chains, t, twin::ME_STATE, 4) as u32;
    let order: Vec<u64> = (0..2).map(|y| memo_word(&dir, &x.chains, t, twin::ME_ORDER + y, 1)).collect();
    assert_eq!(state, twin::PLANNED_SEARCHED, "a search's order, cheaper than greedy's and key order's");
    // The joins in the order they run: `a`, then `c`; `b` is a test, run as soon as `a` binds `y`.
    assert_eq!((order, memo_word(&dir, &x.chains, t, twin::ME_JOINS, 4)), (vec![2, 1], 2), "a (b tested), then c");
    let (price, key) = (memo_word(&dir, &x.chains, t, twin::ME_PRICE, 8), memo_word(&dir, &x.chains, t, twin::ME_KEY_PRICE, 8));
    assert!(price < key, "{price} under key order's {key}");
}
