//! The UKL versions' checks that need no device: the layout header the kernels read is the twins'.

use crate::dir::Directory;
use crate::op::Runner;

/// The checked-in layout header is the one the twins' constants give.
#[test]
fn the_layout_header_is_the_twins() {
    let path = &format!("{}/../ukl/lib/ukl/delta/layout.h", std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let want = super::layout_h();
    if std::env::var_os("RERAIL_WRITE_LAYOUT").is_some() {
        std::fs::write(path, &want).unwrap();
    }
    assert_eq!(include_str!("../../ukl/lib/ukl/delta/layout.h"), want, "RERAIL_WRITE_LAYOUT=1 writes it again");
}

/// The *Priced Chain Orders* page's P8: `a_line_is_put_in_its_cheapest_order`'s rule with `.shape c bound y` (decision
/// 0137). `a`'s term would be cheaper with `c` before `b`; the hint holds `c` back until `b` binds `y`, so it keeps key
/// order. With `.shape c after b`, the same. A hint that no order can meet (`b` waiting on `c` and `c` on `b`) is
/// planned without: `c` first, as unhinted.
#[test]
fn a_join_shape_hint_binds_the_search() {
    use rerail_delta_twins::chains as twin;
    let cpu = Runner::new().unwrap();
    for (hints, want) in [("", ["a", "c", "b"]), (".shape c bound y\n", ["a", "b", "c"]), (".shape c after b\n", ["a", "b", "c"]), (".shape b after c\n.shape c after b\n", ["a", "c", "b"])] {
        let mut dir = Directory::default();
        let x = super::skewed_rules_of(&mut dir, hints);
        let (chains, atoms) = (x.chains.block, x.chains.atoms);
        let case = super::plan_launch(&mut dir, x, 0);
        cpu.run(&dir, &crate::chains::PLAN_ORDER, &case.slots, &case.params, crate::op::Tiling::WHOLE).unwrap();
        let memo = case.slots[twin::MEMO];
        let l = dir.read("plan", &[chains, memo]).unwrap();
        let (ch, m) = (l.block(0), l.block(1));
        let sym = |s: &str| crate::sym::Atoms(atoms).find(&dir, s).unwrap() as u32;
        let mut found = false;
        for xx in 0..twin::answer(ch).chains as usize {
            let w: Vec<u32> = twin::chain_words_at(ch, twin::chain_at(ch, xx)).collect();
            if w[5] != twin::WAVE_CROSS || w[4] != 0 {
                continue;
            }
            let (mut s, mut rels) = (twin::CHAIN_WORDS, Vec::new());
            for _ in 0..w[6] {
                rels.push(w[s + 1]);
                s += twin::STEP_WORDS + twin::COL_WORDS * w[s + 2] as usize;
            }
            let e = twin::MEMO_AT + twin::MEMO_ENTRY * xx;
            let word64 = |at: usize| u64::from_le_bytes(m[at..at + 8].try_into().unwrap());
            assert!(word64(e + twin::ME_PRICE) <= word64(e + twin::ME_KEY_PRICE), "{hints:?}: never above key order");
            assert_eq!(rels, want.map(sym).to_vec(), "{hints:?}: a's term in order {want:?}");
            found = true;
        }
        assert!(found, "{hints:?}: a's term");
    }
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
    let rels = crate::wave::rels_block(&mut dir, &x.binds, &x.shapes, crate::wave::Select::ALL).unwrap();
    crate::chains::plan_order(&cpu, &mut dir, &x.chains, rels, 0, false).unwrap();
    // The same chains over `b` grown.
    let grown = super::rule_over(&mut dir, src, &ins(&big), 3);
    let rels = crate::wave::rels_block(&mut dir, &grown.binds, &grown.shapes, crate::wave::Select::ALL).unwrap();
    crate::chains::plan_lines(&cpu, &mut dir, &x.chains, rels, false).unwrap();
    let due = |r: &str| memo_word(&dir, &x.chains, term_of(&dir, &x.chains, r), twin::ME_DUE, 4) as u32;
    assert_eq!(due("a"), twin::DUE_GREEDY, "a's term: b grew 300 times");
    assert_eq!(memo_word(&dir, &x.chains, term_of(&dir, &x.chains, "a"), twin::ME_ROWS + 4, 4), 4, "b's rows when a's term was priced");
    assert_eq!(due("c"), twin::DUE_GREEDY, "c's term: b grew 300 times");
    assert_eq!(due("b"), twin::DUE_NONE, "b's term: a and c did not grow");
}

/// P9: a line is priced again once a relation its order was priced over has doubled, whatever its work: its next run is
/// driven by its change, which its last work does not bound. `a`'s and `c`'s terms are priced over `b` of 4 rows; at 7
/// (under twice) they are not due (their work, none yet, grown 1.75 times, is under a search's), at 10 they are. `b`'s
/// term joins `a` and `c`, which did not grow: not due. Its own step (the change) has no price, so its growth is not
/// counted.
#[test]
fn a_line_whose_relation_doubled_is_priced_again() {
    use rerail_delta_twins::chains as twin;
    let cpu = Runner::new().unwrap();
    for (per, want) in [(2, twin::DUE_NONE), (3, twin::DUE_GREEDY)] {
        let mut dir = Directory::default();
        let (x, g) = super::doubled_rule(&mut dir, per);
        let rels = crate::wave::rels_block(&mut dir, &g.binds, &g.shapes, crate::wave::Select::ALL).unwrap();
        crate::chains::plan_lines(&cpu, &mut dir, &x.chains, rels, false).unwrap();
        let due = |r: &str| memo_word(&dir, &x.chains, term_of(&dir, &x.chains, r), twin::ME_DUE, 4) as u32;
        assert_eq!((due("a"), due("c"), due("b")), (want, want, twin::DUE_NONE), "b of {} rows", 3 * per + 1);
    }
}

/// `x`'s line from `rel`'s change (a term of the cross-file wave), planned over its inputs: its state, its relations in
/// the order its chain runs them, its price and key order's.
fn term_planned(dir: &mut Directory, x: &super::Cross, rel: &str) -> (u32, Vec<String>, u64, u64) {
    use rerail_delta_twins::chains as twin;
    let cpu = Runner::new().unwrap();
    let rels = crate::wave::rels_block(dir, &x.binds, &x.shapes, crate::wave::Select::ALL).unwrap();
    crate::chains::plan_order(&cpu, dir, &x.chains, rels, 0, false).unwrap();
    let t = term_of(dir, &x.chains, rel);
    let l = dir.read("plan", &[x.chains.block]).unwrap();
    let w: Vec<u32> = twin::chain_words_at(l.block(0), twin::chain_at(l.block(0), t)).collect();
    let (mut s, mut order) = (twin::CHAIN_WORDS, Vec::new());
    for _ in 0..w[6] {
        order.push(crate::sym::Atoms(x.chains.atoms).name(dir, i64::from(w[s + 1])));
        s += twin::STEP_WORDS + twin::COL_WORDS * w[s + 2] as usize;
    }
    drop(l);
    let state = memo_word(dir, &x.chains, t, twin::ME_STATE, 4) as u32;
    (state, order, memo_word(dir, &x.chains, t, twin::ME_PRICE, 8), memo_word(dir, &x.chains, t, twin::ME_KEY_PRICE, 8))
}

/// P9: a comparison reads no relation, and a line holding one is priced (it was refused a price: the comparison has no
/// entry among the relations bound, and every rule with one ran in key order).
#[test]
fn a_rule_with_a_comparison_is_priced() {
    use rerail_delta_twins::chains as twin;
    let mut dir = Directory::default();
    let a: Vec<Vec<i64>> = (1..=3).map(|x| vec![x]).collect();
    let b: Vec<Vec<i64>> = (1..=3).flat_map(|x| (0..5).map(move |y| vec![x, y])).collect();
    let x = super::rule_over(&mut dir, "p(x, y) :- a(x), b(x, y), y > 3.\n", &[("a", a, vec![(vec![4], 1)]), ("b", b, vec![(vec![4, 4], 1)])], 2);
    let (state, ..) = term_planned(&mut dir, &x, "a");
    assert_ne!(state, twin::PLANNED_UNPRICED, "a's term priced");
}

/// P9: an order with fewer cross products is chosen over a cheaper one. `p(x) :- a(x), c(y), b(x, y)` from `a`'s change:
/// key order reads `c` whole (one row) and tests `b`; probing `b` by `x` walks twenty-one rows a binding, then tests
/// `c`. Key order is priced cheaper now, but its work grows with `c` and the keyed order's does not.
#[test]
fn an_order_with_fewer_cross_products_is_chosen() {
    use rerail_delta_twins::chains as twin;
    let mut dir = Directory::default();
    let a: Vec<Vec<i64>> = (1..=3).map(|x| vec![x]).collect();
    let b: Vec<Vec<i64>> = (1..=3).flat_map(|x| (0..20).chain([50]).map(move |y| vec![x, y])).collect();
    let x = super::rule_over(&mut dir, "p(x) :- a(x), c(y), b(x, y).\n", &[("a", a, vec![(vec![4], 1)]), ("c", vec![vec![50]], vec![(vec![51], 1)]), ("b", b, vec![(vec![4, 50], 1)])], 1);
    let (state, order, price, key) = term_planned(&mut dir, &x, "a");
    assert_eq!((state, order.as_slice()), (twin::PLANNED_PRICED, ["a", "b", "c"].map(String::from).as_slice()), "b by x before c");
    assert!(price > key, "the keyed order priced above key order's cross product: {price} against {key}");
}

/// P9: a planned order wider than key order's widens the frame: `p(x, z) :- a(x, y), e(y, z), !g(z)` from `g`'s flip
/// joins `e` by `z`, then `a` by `y` (two frame columns past the change's, where key order joined `a` and tested `e`).
#[test]
fn a_wider_planned_order_widens_the_frame() {
    use rerail_delta_twins::chains as twin;
    let mut dir = Directory::default();
    let case = super::plan_wider_case(&mut dir);
    let (block, before) = {
        let l = dir.read("chains", &[case.slots[twin::CHAIN_BLOCK]]).unwrap();
        (case.slots[twin::CHAIN_BLOCK], rerail_blocks::gens::word::<u32>(l.block(0), twin::CH_WIDEST_AT))
    };
    Runner::new().unwrap().run(&dir, &crate::chains::PLAN_ORDER, &case.slots, &case.params, crate::op::Tiling::WHOLE).unwrap();
    let l = dir.read("chains", &[block]).unwrap();
    assert_eq!((before, rerail_blocks::gens::word::<u32>(l.block(0), twin::CH_WIDEST_AT)), (2, 3), "key order's widest, then the planned flip's");
}

/// C8's no growth (AD-028): the wave's join reading a state by no key counts the rows it reads so
/// (`wave::CD_SCANNED_AT`). `q(x, y) :- g(x), g(y)` with `g(5)` added: the join from either change reads `g`'s side
/// whole; a change's own rows are not counted.
#[test]
fn a_join_by_no_key_counts_its_rows() {
    use rerail_delta_twins::wave as twin;
    let mut dir = Directory::default();
    let case = super::wave_join_cross(&mut dir);
    Runner::new().unwrap().run(&dir, &crate::wave::JOIN, &case.slots, &case.params, crate::op::Tiling::WHOLE).unwrap();
    let l = dir.read("cands", &[case.slots[twin::F_CANDS]]).unwrap();
    let [read, _, _, scanned] = twin::work_of(l.block(0));
    // The launch's frame: each term's source (its change's row, read by its key: the change) and its join of the other
    // `g` by no key, the signed side's five rows and the kept side's four.
    assert_eq!((read, scanned), (11, 9), "the joins' rows read by no key, the changes' not");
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
    let rels = crate::wave::rels_block(&mut dir, &x.binds, &x.shapes, crate::wave::Select::ALL).unwrap();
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

/// The *Priced Chain Orders* page's §5 (P5): `p(x, y, z, v) :- a(x, y), b(y, z, v), c(x, z).` over traces indexed by
/// their canonical order alone: `a` fifty rows an `x`, `b` one row a `z`. Key order's `c` term probes `a` by its first
/// column, fifty rows a binding, then `b` by its first two; planned, it probes `b` by its second column (one row, its
/// index priced at its build), then tests `a`. The patterns' table, rebuilt from the chains as planned, gains `b`'s
/// second column and drops `a`'s first and `b`'s first two (no line reads them now), and lists `a`, `b` and `c` for their
/// whole fold (`a`'s second column, `b`'s term's; `b`'s new one; `c`'s second, the count of `b`'s term's group, §5a),
/// unserved. Folded whole with the table's orders, each serves its patterns; planned again over the folded states, no
/// relation is listed. `b` binds `v` too, which `a` does not hold, so neither order groups `a` with `b`: a group's
/// members' patterns before it are read by its count, so the triangle's (`b(y, z)`) would all stay.
#[test]
fn a_reordered_lines_pattern_is_built_before_it_runs_and_an_unread_one_dropped() {
    use rerail_delta_twins::chains as twin;
    let mut dir = Directory::default();
    let cpu = Runner::new().unwrap();
    let a: Vec<Vec<i64>> = (0..2).flat_map(|x| (0..50).map(move |y| vec![x, y])).collect();
    let b: Vec<Vec<i64>> = (0..50).flat_map(|y| (0..2).map(move |k| vec![y, 2 * y + k, 0])).collect();
    let c: Vec<Vec<i64>> = vec![vec![0, 0]];
    let (x, mut traces) = super::bare_rule_over(
        &mut dir,
        "p(x, y, z, v) :- a(x, y), b(y, z, v), c(x, z).\n",
        &[("a", a, vec![(vec![7, 70], 1)]), ("b", b, vec![(vec![70, 200, 0], 1)]), ("c", c, vec![(vec![1, 4], 1)])],
        4,
    );
    let before: Vec<(u32, u32, u32)> = {
        let l = dir.read("chains", &[x.chains.block]).unwrap();
        twin::patterns(l.block(0)).map(|(r, a, m, _)| (r, a, m)).collect()
    };
    let rels = super::waved(&mut dir, &x);
    crate::chains::plan_lines(&cpu, &mut dir, &x.chains, rels, false).unwrap();
    crate::chains::plan_order(&cpu, &mut dir, &x.chains, rels, 0, false).unwrap();
    let sym = |dir: &Directory, s: &str| crate::sym::Atoms(x.chains.atoms).find(dir, s).unwrap() as u32;
    let (sa, sb) = (sym(&dir, "a"), sym(&dir, "b"));
    // `c`'s term: `b` first (key place 1), then `a`.
    let t = term_of(&dir, &x.chains, "c");
    let state = memo_word(&dir, &x.chains, t, twin::ME_STATE, 4) as u32;
    assert!(matches!(state, twin::PLANNED_PRICED | twin::PLANNED_SEARCHED), "c's term planned, not key order: {state}");
    assert_eq!((0..2).map(|y| memo_word(&dir, &x.chains, t, twin::ME_ORDER + y, 1)).collect::<Vec<_>>(), vec![1, 0], "b, then a");
    let (table, folds) = {
        let l = dir.read("chains", &[x.chains.block, x.chains.memo]).unwrap();
        let (ch, memo) = (l.block(0), l.block(1));
        let table: Vec<(u32, u32, u32)> = twin::patterns(ch).map(|(r, a, m, _)| (r, a, m)).collect();
        let at = twin::memo_folds_at(twin::answer(ch).chains as usize);
        let n = u32::from_le_bytes(memo[twin::MH_FOLDS_AT..twin::MH_FOLDS_AT + 4].try_into().unwrap()) as usize;
        let folds: Vec<u32> = (0..n).map(|i| u32::from_le_bytes(memo[at + 4 * i..at + 4 * i + 4].try_into().unwrap())).collect();
        (table, folds)
    };
    let sc = sym(&dir, "c");
    assert!(table.contains(&(sb, 3, 0b010)), "b by its second column, the planned line's: {table:?}");
    assert!(before.contains(&(sa, 2, 0b01)) && !table.contains(&(sa, 2, 0b01)), "a by its first column, key order's c term's, read by no line now: {table:?}");
    assert!(before.contains(&(sb, 3, 0b011)) && !table.contains(&(sb, 3, 0b011)), "b by its first two, key order's c term's, read by no line now: {table:?}");
    let mut listed = folds.clone();
    listed.sort_unstable();
    let mut want = vec![sa, sb, sc];
    want.sort_unstable();
    assert_eq!(listed, want, "a, b and c folded whole: their states serve no probe by their second column");
    // Each listed trace folded whole, its orders the table's: it serves every pattern of it.
    let mut binds = x.binds.clone();
    for (s, tr) in traces.iter_mut().filter(|(s, _)| folds.contains(s)) {
        tr.set_patterns(x.chains.block, *s);
        let head = tr.fold_whole(&cpu, &mut dir, crate::op::Tiling::WHOLE).unwrap().unwrap();
        let l = dir.read("a folded state", &[head]).unwrap();
        let reach = l.table();
        let w = x.binds.iter().find(|b| b.sym == *s).unwrap().arity;
        let st = rerail_blocks::layer::State::chain(&reach, Some(head.0), w).unwrap();
        for &(r, _, mask) in table.iter().filter(|p| p.0 == *s) {
            let cols: Vec<u16> = (0..w as u16).filter(|&c| mask >> c & 1 != 0).collect();
            assert!(st.serves(&cols), "{s}'s pattern {mask:#b} served after its whole fold ({r})");
        }
        let bind = binds.iter_mut().find(|b| b.sym == *s).unwrap();
        (bind.before, bind.after) = (None, Some(head));
    }
    let x2 = super::Cross { binds, ..x };
    let rels2 = crate::wave::rels_block(&mut dir, &x2.binds, &x2.shapes, crate::wave::Select::ALL).unwrap();
    crate::chains::plan_order(&cpu, &mut dir, &x2.chains, rels2, 0, false).unwrap();
    let l = dir.read("memo", &[x2.chains.memo]).unwrap();
    let n = u32::from_le_bytes(l.block(0)[twin::MH_FOLDS_AT..twin::MH_FOLDS_AT + 4].try_into().unwrap());
    assert_eq!(n, 0, "every pattern served: no whole fold");
}

/// A chain's head and its steps' marks (`chain_marks`).
type ChainMarks = (String, Vec<(String, u32, bool)>);

/// Each chain of a chain block: its head's relation, and each step's relation (its name; a filter's, its code), its
/// range's distance (`WH_RANGE_*`) and whether it is marked own (`WH_OWN`).
fn chain_marks(dir: &Directory, ch: crate::dir::BlockId, atoms: crate::dir::BlockId) -> Vec<ChainMarks> {
    use rerail_delta_twins::chains as twin;
    let l = dir.read("chains", &[ch]).unwrap();
    let b = l.block(0);
    let name = |s: u32| crate::sym::Atoms(atoms).name(dir, i64::from(s));
    (0..twin::answer(b).chains as usize)
        .map(|x| {
            let w: Vec<u32> = twin::chain_words_at(b, twin::chain_at(b, x)).collect();
            let (mut s, mut steps) = (twin::CHAIN_WORDS, Vec::new());
            for _ in 0..w[6] {
                let (op, rel, wh) = (w[s], w[s + 1], w[s + 3]);
                let what = if op == twin::OP_FILTER { format!("cmp{}", wh & 0xFF) } else { name(rel) };
                steps.push((what, (wh & twin::WH_RANGE_MASK) >> twin::WH_RANGE_SHIFT, wh & twin::WH_OWN != 0));
                s += twin::STEP_WORDS + twin::COL_WORDS * w[s + 2] as usize;
            }
            (name(w[2]), steps)
        })
        .collect()
}

/// R14 S2: the lowering marks a range probe on a trace step whose column a comparison right after it reads against a
/// term bound before it (its distance to the comparison), its pattern its key's columns then the range's; a read of the
/// rule's own recursive part a comparison reads is marked own and not ranged.
#[test]
fn the_lowering_marks_range_probes() {
    use rerail_delta_twins::chains as twin;
    let mut dir = Directory::default();
    let cpu = Runner::new().unwrap();
    let k = super::kform_of(&mut dir, &[("range.rerail", super::RANGES)]);
    let x = crate::chains::chains(&cpu, &mut dir, &k.heads, k.atoms).unwrap();
    let marks = chain_marks(&dir, x.block, k.atoms);
    use std::collections::BTreeSet;
    let ranged = |head: &str, rel: &str| marks.iter().filter(|(h, _)| h == head).flat_map(|(_, s)| s.iter()).filter(|(r, _, _)| r == rel).map(|&(_, d, own)| (d, own)).collect::<BTreeSet<_>>();
    // q: `e` after `g`'s change ranged by the comparison right after it; from `e`'s change, nothing to range.
    assert!(ranged("q", "e").contains(&(1, false)), "q's e ranged at 1: {marks:?}");
    // r: `f` ranged by its second filter (`w != 3` first).
    assert!(ranged("r", "f").contains(&(2, false)), "r's f ranged at 2: {marks:?}");
    // s: the cold chain's source `e` of no key, ranged on `y`.
    assert!(ranged("s", "e").contains(&(1, false)), "s's cold e ranged at 1: {marks:?}");
    // t: its own `t` marked own, never ranged; `e` from `t`'s change ranged.
    assert!(ranged("t", "t").iter().all(|&(d, _)| d == 0) && ranged("t", "t").contains(&(0, true)), "t's own read marked, not ranged: {marks:?}");
    assert!(ranged("t", "e").contains(&(1, false)), "t's e from t's change ranged: {marks:?}");
    let l = dir.read("chains", &[x.block]).unwrap();
    let sym = |s: &str| crate::sym::Atoms(k.atoms).find(&dir, s).unwrap() as u32;
    let table: BTreeSet<(u32, u32, u32, u32)> = twin::patterns(l.block(0)).collect();
    for want in [(sym("e"), 2, 0b01, 2), (sym("f"), 3, 0b010, 1), (sym("e"), 2, 0, 2), (sym("e"), 2, 0b10, 1)] {
        assert!(table.contains(&want), "pattern {want:?} in {table:?}");
    }
}

/// `x`'s term from `rel`'s change: its rows walked and bindings seen after a wave (`ME_RAN`), and the output's rows.
fn ran_and_out(dir: &mut Directory, x: &super::Cross, rel: &str) -> (u64, Vec<Vec<i64>>) {
    use rerail_delta_twins::chains as twin;
    let cpu = Runner::new().unwrap();
    let rels = super::waved(dir, x);
    crate::chains::plan_lines(&cpu, dir, &x.chains, rels, false).unwrap();
    let ran = memo_word(dir, &x.chains, term_of(dir, &x.chains, rel), twin::ME_RAN, 8);
    let l = dir.read("out", &[x.runs[0]]).unwrap();
    let r = rerail_blocks::layer::Runs::of(l.block(0)).unwrap();
    let mut out: Vec<Vec<i64>> = (0..r.len()).map(|i| (0..3).map(|c| r.get(i, c)).chain([i64::from(r.diff(i))]).collect()).collect();
    out.sort();
    (ran, out)
}

/// R14 S2, the range probe's bound (§11's table: O(log + the rows in range)): `g(1, 5)` added under
/// `p(x, y, z) :- g(x, y), e(x, z), z < y.` with `e(1, _)` a thousand rows. Its term probes `e` by `x` and seeks `z`
/// below 5 in `e`'s canonical order: five rows walked, not a thousand; the same rows out.
#[test]
fn a_range_probe_walks_its_range_alone() {
    let mut dir = Directory::default();
    let e: Vec<Vec<i64>> = (0..1000).map(|z| vec![1, z]).collect();
    let (x, _) = super::bare_rule_over(&mut dir, "p(x, y, z) :- g(x, y), e(x, z), z < y.\n", &[("g", vec![vec![2, 9]], vec![(vec![1, 5], 1)]), ("e", e, vec![(vec![9, 9], 1)])], 3);
    let (ran, out) = ran_and_out(&mut dir, &x, "g");
    assert_eq!(out, (0..5).map(|z| vec![1, 5, z, 1]).collect::<Vec<_>>());
    assert!(ran < 30, "g's term walked its range of e, not e(1, _) whole: {ran}");
}

/// R14 S2: the range's column before its key's, the comparison turned (`y >= z`): `e(z, x)` probed by `x`, ranged on
/// `z`. Its pattern asks the order [1, 0], which `e`'s canonical order does not lead; `e` folded whole with the table's
/// patterns serves it, and the term then walks its range alone.
#[test]
fn a_turned_range_probe_seeks_the_order_its_pattern_builds() {
    use rerail_delta_twins::chains as twin;
    let mut dir = Directory::default();
    let cpu = Runner::new().unwrap();
    let e: Vec<Vec<i64>> = (0..1000).map(|z| vec![z, 1]).collect();
    let (x, mut traces) = super::bare_rule_over(&mut dir, "p(x, y, z) :- g(x, y), e(z, x), y >= z.\n", &[("g", vec![vec![2, 9]], vec![(vec![1, 5], 1)]), ("e", e, vec![(vec![9, 9], 1)])], 3);
    let se = crate::sym::Atoms(x.chains.atoms).find(&dir, "e").unwrap() as u32;
    {
        let l = dir.read("chains", &[x.chains.block]).unwrap();
        let table: Vec<_> = twin::patterns(l.block(0)).filter(|p| p.0 == se).collect();
        assert!(table.contains(&(se, 2, 0b10, 1)), "e by its second column, ranged on its first: {table:?}");
    }
    let mut binds = x.binds.clone();
    let (_, tr) = traces.iter_mut().find(|(s, _)| *s == se).unwrap();
    tr.set_patterns(x.chains.block, se);
    let head = tr.fold_whole(&cpu, &mut dir, crate::op::Tiling::WHOLE).unwrap().unwrap();
    {
        let l = dir.read("e folded", &[head]).unwrap();
        let reach = l.table();
        let st = rerail_blocks::layer::State::chain(&reach, Some(head.0), 2).unwrap();
        assert!(st.serves(&[1, 0]), "e's fold built the order [1, 0]");
    }
    let bind = binds.iter_mut().find(|b| b.sym == se).unwrap();
    (bind.before, bind.after) = (Some(head), Some(head));
    let x2 = super::Cross { binds, ..x };
    let (ran, out) = ran_and_out(&mut dir, &x2, "g");
    assert_eq!(out, (0..=5).map(|z| vec![1, 5, z, 1]).collect::<Vec<_>>());
    assert!(ran < 30, "g's term walked its range of e, not e's thousand rows: {ran}");
}
