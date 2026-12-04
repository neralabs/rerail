//! The UKL versions' checks that need no device: the layout header the kernels read is the twins'.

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
