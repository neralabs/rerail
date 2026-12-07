//! The single-file wave's checks (J2): P2 reading l0's tape gives P2.

use super::*;
use crate::chains::chains;
use crate::contract::push_layer;
use crate::kform::shape;
use crate::tests::Fx;
use crate::trace::Trace;
use std::collections::BTreeSet;

/// The self-reading check (B§5): P2, the program L1 made from l0 (`k0_pass`'s rows), run as a program over l0's own
/// tape, gives P2's rows again, each once: each relation its single-file rules derive (all but `k_order`, whose rule
/// reads `boot` across files: J3).
#[test]
fn p2_reads_p2() {
    p2_reads_as_k0_does(crate::L0, "bootstrap-l0.rerail");
}

/// P2 over a document of aggregates gives the K0 pass's rows of it (§11): l0's rules for an aggregate on either side of
/// `=`, an implied `count`, a value, and a body of each literal's kind, keyed under it.
#[test]
fn p2_reads_aggregates_as_k0_does() {
    p2_reads_as_k0_does(
        "n(x, c) :- e(x, _), c = count : { f(x, y), y > 2, !g(y) }.\nm(x) :- e(x, _), min y : { f(x, y), z = y + 1, w = @add(z, 1) } = 3.\nk(x, s) :- e(x, _), s = sum y : { f(x, y) }.\n",
        "aggs.rerail",
    );
}

/// P2, the program L1 made from l0, run as a program over document `text`'s tape, gives the K0 pass's rows of it,
/// each once.
fn p2_reads_as_k0_does(text: &str, path: &str) {
    let mut fx = Fx::new();
    let l0 = fx.doc(crate::L0, "bootstrap-l0.rerail");
    let p2 = fx.rows(&l0, 1).unwrap();
    let d = if text == crate::L0 { l0 } else { fx.doc(text, path) };
    let want = fx.rows(&d, 1).unwrap();
    let mut heads = [None; crate::kform::RELATIONS.len()];
    for (k, rs) in p2.iter().enumerate().filter(|(_, rs)| !rs.is_empty()) {
        let mut t = Trace::new(&shape(k)).unwrap();
        let pairs: Vec<(&[i64], i32)> = rs.iter().map(|r| (&r[..], 1)).collect();
        heads[k] = Some(push_layer(&fx.ops, &mut fx.dir, &mut t, &pairs).unwrap());
    }
    let ch = chains(&fx.ops, &mut fx.dir, &heads, fx.atoms.0).unwrap();
    assert_eq!((ch.answer.single, ch.answer.unported), (crate::L0_RULES as u32 - 1, 0), "l0's single-file rules, each its chain");
    let doc = crate::k0::K0Doc { module: 1, src: fx.place(&d.ids.source), tape: fx.place(&d.ids.tape), syms: fx.place(&d.syms).block };
    let docs = crate::k0::DocsIn::of(&fx.ops, &mut fx.dir, &[doc]).unwrap();
    let lang = crate::intern::language(&fx.ops, &mut fx.dir).unwrap();
    let runs: [BlockId; crate::kform::RELATIONS.len()] = core::array::from_fn(|k| Trace::new(&shape(k)).unwrap().open(&mut fx.dir, want[k].len() + 64));
    single_file(&fx.ops, &mut fx.dir, &ch, docs.first, lang, &runs).unwrap();
    for k in 0..7 {
        let l = fx.dir.read("t", &[runs[k]]).unwrap();
        let r = Runs::new(l.block(0));
        let got: BTreeSet<Vec<i64>> = (0..r.len())
            .map(|i| {
                assert_eq!(r.diff(i), 1);
                (0..RELATIONS[k].1).map(|c| r.get(i, c)).collect()
            })
            .collect();
        assert_eq!(got.len(), r.len(), "{}: each row once", RELATIONS[k].0);
        assert_eq!(got, want[k], "{}: the K0 pass's rows", RELATIONS[k].0);
    }
}

/// `crate::ukl::SINGLE_AGGS`: each checked against `k_arg`'s rows (each clause's children, the same wave's plain rows)
/// aggregated here, over two documents run in one wave, whose groups stay apart.
use crate::ukl::SINGLE_AGGS;

/// `single_file`'s rows of `SINGLE_AGGS` over the documents `texts` (modules 1, 2, …), by relation.
fn single_aggs_rows(texts: &[&str]) -> Vec<BTreeSet<Vec<i64>>> {
    let mut fx = Fx::new();
    let prog = fx.doc(SINGLE_AGGS, "aggs.rerail");
    let p = fx.rows(&prog, 1).unwrap();
    let mut heads = [None; crate::kform::RELATIONS.len()];
    for (k, rs) in p.iter().enumerate().filter(|(_, rs)| !rs.is_empty()) {
        let mut t = Trace::new(&shape(k)).unwrap();
        let pairs: Vec<(&[i64], i32)> = rs.iter().map(|r| (&r[..], 1)).collect();
        heads[k] = Some(push_layer(&fx.ops, &mut fx.dir, &mut t, &pairs).unwrap());
    }
    let ch = chains(&fx.ops, &mut fx.dir, &heads, fx.atoms.0).unwrap();
    assert_eq!((ch.answer.refused, ch.answer.unported), (0, 0), "the rules lowered, their heads K-form relations");
    let docs: Vec<crate::k0::K0Doc> = texts
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let d = fx.doc(t, &format!("m{i}.rerail"));
            crate::k0::K0Doc { module: i as i64 + 1, src: fx.place(&d.ids.source), tape: fx.place(&d.ids.tape), syms: fx.place(&d.syms).block }
        })
        .collect();
    let docs = crate::k0::DocsIn::of(&fx.ops, &mut fx.dir, &docs).unwrap();
    let lang = crate::intern::language(&fx.ops, &mut fx.dir).unwrap();
    let runs: [BlockId; crate::kform::RELATIONS.len()] = core::array::from_fn(|k| Trace::new(&shape(k)).unwrap().open(&mut fx.dir, 64));
    single_file(&fx.ops, &mut fx.dir, &ch, docs.first, lang, &runs).unwrap();
    (0..RELATIONS.len())
        .map(|k| {
            // A run no head wrote is begun by none: no rows.
            if !fx.dir.begun(runs[k]) {
                return BTreeSet::new();
            }
            let l = fx.dir.read("t", &[runs[k]]).unwrap();
            let r = Runs::new(l.block(0));
            let got: BTreeSet<Vec<i64>> = (0..r.len())
                .map(|i| {
                    assert_eq!(r.diff(i), 1);
                    (0..RELATIONS[k].1).map(|c| r.get(i, c)).collect()
                })
                .collect();
            assert_eq!(got.len(), r.len(), "{}: each row once", RELATIONS[k].0);
            got
        })
        .collect()
}

#[test]
fn single_file_aggregates_group_each_documents_rows() {
    let got = single_aggs_rows(&["a(x) :- b(x), c(x, y), d(y).\ne(x, z) :- f(x), g(z).\n", "h(x) :- i(x).\n"]);
    let rel = |name: &str| RELATIONS.iter().position(|r| r.0 == name).unwrap();
    // Each clause's children (d, p) → [(n, x)], from `k_arg`.
    let mut kids: std::collections::BTreeMap<(i64, i64), Vec<(i64, i64)>> = std::collections::BTreeMap::new();
    for r in &got[rel("k_arg")] {
        kids.entry((r[0], r[1])).or_default().push((r[2], r[3]));
    }
    assert_eq!(kids.keys().map(|k| k.0).collect::<BTreeSet<_>>(), BTreeSet::from([1, 2]), "both documents' clauses");
    assert_eq!(kids.len(), 3, "three clauses");
    // A clause's rows, by its document, its node and its children.
    type Rows<'a> = dyn Fn(i64, i64, &[(i64, i64)]) -> Vec<Vec<i64>> + 'a;
    let per = |f: &Rows<'_>| -> BTreeSet<Vec<i64>> { kids.iter().flat_map(|(&(d, p), c)| f(d, p, c)).collect() };
    assert_eq!(got[rel("k_num")], per(&|d, p, c| vec![vec![d, p, c.len() as i64]]), "count");
    assert_eq!(got[rel("k_str")], per(&|d, p, c| vec![vec![d, p, c.iter().map(|k| k.1).sum()]]), "sum");
    assert_eq!(got[rel("k_var")], per(&|d, p, c| vec![vec![d, p, c.iter().map(|k| k.0).min().unwrap()]]), "min");
    assert_eq!(got[rel("k_rule")], per(&|d, p, c| vec![vec![d, p, c.iter().map(|k| k.0).max().unwrap()]]), "max");
    let past10 = |c: &[(i64, i64)]| c.iter().filter(|k| k.0 > 10).count() as i64;
    assert!(kids.values().any(|c| past10(c) == 0) && kids.values().any(|c| past10(c) > 0), "an empty group and a full one: {kids:?}");
    assert_eq!(got[rel("k_step")], per(&|d, p, c| c.iter().map(|&(n, x)| vec![d, p, n, x, c.iter().filter(|k| k.1 < x).count() as i64, past10(c)]).collect()), "rank, and a count with empty groups (0)");
    assert_eq!(got[rel("k_arg")], per(&|d, p, c| c.iter().map(|&(n, x)| vec![d, p, n, x, c.iter().filter(|k| k.1 < x).map(|k| k.1).sum(), 0]).collect()), "a sum over a context's range (0 below the first)");
}

/// `SINGLE_AGGS` as the file grain's reader (S4d), over a document on disk edited (a clause's children changed, one
/// clause gone and one come): the step's change is the diff of two cold runs (L1's law), every aggregate's rows among
/// those it changes, and nothing kept between the runs but the K-form rows.
#[test]
fn single_file_aggregates_step_as_the_diff_of_two_cold_runs() {
    use crate::boot::DocSet;
    use crate::contract::{Bench, GlobalIn, Instance, oracle_rows, reference};
    use crate::files::World;
    use crate::files::tests::{root, write};
    const V1: &str = "a(x) :- b(x), c(x, y), d(y).\ne(x, z) :- f(x), g(z).\n";
    const V2: &str = "a(x) :- b(x), d(x).\nh(x) :- i(x), j(x), k(x), l(x).\n";
    let mut bench = Bench::new().unwrap();
    let atoms = crate::sym::Atoms::new(&mut bench.dir);
    let rows = |bench: &Bench, inst: &Instance| -> Vec<BTreeSet<Vec<i64>>> { inst.outs.iter().map(|t| oracle_rows(&bench.dir, t, t.head()).unwrap()).collect() };
    // The program: L1 over the rules' file, cold.
    let (r1, s1) = root("s4d-prog");
    write(&r1.join("aggs.rerail"), SINGLE_AGGS, 60);
    let mut l1_docs = DocSet::new(World::new(r1, s1, &bench.dir, [None; 3]).unwrap(), &bench.dir, None, None).unwrap();
    let mut l1 = Instance::new(&crate::l1::L1, &mut bench.dir).unwrap();
    crate::boot::run(&crate::l1::L1, &mut l1, "aggs.rerail", "aggs", atoms, &mut l1_docs, &mut bench, None).unwrap();
    let heads: [Option<BlockId>; crate::kform::RELATIONS.len()] = l1.heads().try_into().unwrap();
    let ch = chains(&bench.ops, &mut bench.dir, &heads, atoms.0).unwrap();
    assert_eq!((ch.answer.refused, ch.answer.unported), (0, 0));
    let lang = crate::intern::language(&bench.ops, &mut bench.dir).unwrap();
    let wave = crate::l1::FileGrain(Wave { chains: ch, lang });
    // The wave over the document, cold.
    let (root2, s2) = root("s4d-wave");
    write(&root2.join("m.rerail"), V1, 60);
    let mut docs = DocSet::new(World::new(root2.clone(), s2, &bench.dir, [None; 3]).unwrap(), &bench.dir, None, None).unwrap();
    let mut inst = Instance::new(&wave, &mut bench.dir).unwrap();
    let (pins, ..) = crate::boot::run(&wave, &mut inst, "m.rerail", "m", atoms, &mut docs, &mut bench, None).unwrap();
    let cold = rows(&bench, &inst);
    let rel = |name: &str| RELATIONS.iter().position(|r| r.0 == name).unwrap();
    assert_eq!(cold[rel("k_num")].len(), 2, "a count a clause: {:?}", cold[rel("k_num")]);
    // The document edited.
    write(&root2.join("m.rerail"), V2, 20);
    let (tape0, atoms0) = (docs.tape.head(), u64::from(atoms.count(&bench.dir)));
    let _before = bench.dir.block(tape0.unwrap()).unwrap();
    let (_, doc, _) = crate::boot::run(&wave, &mut inst, "m.rerail", "m", atoms, &mut docs, &mut bench, Some(&pins)).unwrap();
    assert!(!doc.is_identity());
    let ins = [(&docs.tape, tape0, docs.tape.head())];
    let g = [GlobalIn { block: atoms.0, before: Some(atoms0), after: u64::from(atoms.count(&bench.dir)) }];
    let want = reference(&wave, &mut bench.cx(), &ins, &g).unwrap();
    let after = rows(&bench, &inst);
    for k in 0..RELATIONS.len() {
        let (b, a) = (&cold[k], &after[k]);
        let (added, gone): (BTreeSet<_>, BTreeSet<_>) = (a.difference(b).cloned().collect(), b.difference(a).cloned().collect());
        assert_eq!((&added, &gone), (&want[k].added, &want[k].gone), "{}", RELATIONS[k].0);
    }
    for name in ["k_num", "k_str", "k_var", "k_rule", "k_step"] {
        assert_ne!(cold[rel(name)], after[rel(name)], "{name}: the edit changed its aggregate's rows");
    }
}

/// The wave as a delta operator (B§4's file grain, its reader the wave), over l0 on disk: P2, the K-form L1 makes of
/// l0, read by its wave over its own copy of l0, cold, gives L1's rows of l0 (but `k_order`'s, the cross-file wave's);
/// and an edited l0's delta is the diff of two cold runs (L1's law), the gone tape's rows retracted, the new read.
#[test]
fn p2s_wave_over_an_edited_l0_is_the_diff_of_two_cold_runs() {
    use crate::boot::DocSet;
    use crate::contract::{Bench, GlobalIn, Instance, oracle_rows, reference};
    use crate::files::World;
    use crate::files::tests::{root, write};
    const PATH: &str = "bootstrap-l0.rerail";
    const MODULE: &str = "bootstrap-l0";
    let mut bench = Bench::new().unwrap();
    let atoms = crate::sym::Atoms::new(&mut bench.dir);
    let rows = |bench: &Bench, inst: &Instance| -> Vec<BTreeSet<Vec<i64>>> { inst.outs.iter().map(|t| oracle_rows(&bench.dir, t, t.head()).unwrap()).collect() };
    // P2: L1 over l0, cold.
    let (r1, s1) = root("j2-p2");
    let mut l1_docs = DocSet::new(World::new(r1, s1, &bench.dir, [None; 3]).unwrap(), &bench.dir, None, None).unwrap();
    let mut l1 = Instance::new(&crate::l1::L1, &mut bench.dir).unwrap();
    crate::boot::run(&crate::l1::L1, &mut l1, PATH, MODULE, atoms, &mut l1_docs, &mut bench, None).unwrap();
    let p2 = rows(&bench, &l1);
    let heads: [Option<BlockId>; crate::kform::RELATIONS.len()] = l1.heads().try_into().unwrap();
    let ch = chains(&bench.ops, &mut bench.dir, &heads, atoms.0).unwrap();
    let lang = crate::intern::language(&bench.ops, &mut bench.dir).unwrap();
    let wave = crate::l1::FileGrain(Wave { chains: ch, lang });
    // The wave over its own copy of l0, cold.
    let (root2, s2) = root("j2-wave");
    let mut docs = DocSet::new(World::new(root2.clone(), s2, &bench.dir, [None; 3]).unwrap(), &bench.dir, None, None).unwrap();
    let mut inst = Instance::new(&wave, &mut bench.dir).unwrap();
    let (pins, ..) = crate::boot::run(&wave, &mut inst, PATH, MODULE, atoms, &mut docs, &mut bench, None).unwrap();
    let cold = rows(&bench, &inst);
    for k in 0..7 {
        assert_eq!(cold[k], p2[k], "{}: the wave's rows of l0 are L1's", RELATIONS[k].0);
    }
    assert!(cold[7].is_empty(), "k_order: the cross-file wave's");
    // l0 edited: a rule changed.
    let [_, changed, _] = crate::boot::chain_edits();
    write(&root2.join(PATH), &changed, 20);
    let (tape0, atoms0) = (docs.tape.head(), u64::from(atoms.count(&bench.dir)));
    // The run's before, held as a reader holds a generation (the run rolls it up at its end).
    let _before = bench.dir.block(tape0.unwrap()).unwrap();
    let (_, doc, work) = crate::boot::run(&wave, &mut inst, PATH, MODULE, atoms, &mut docs, &mut bench, Some(&pins)).unwrap();
    assert!(!doc.is_identity());
    assert_eq!(work.rows_read, 2, "the gone document's kept rows retracted, the new tape read whole: {work:?}");
    let ins = [(&docs.tape, tape0, docs.tape.head())];
    let g = [GlobalIn { block: atoms.0, before: Some(atoms0), after: u64::from(atoms.count(&bench.dir)) }];
    let want = reference(&wave, &mut bench.cx(), &ins, &g).unwrap();
    let after = rows(&bench, &inst);
    let mut changes = 0;
    for k in 0..RELATIONS.len() {
        let (b, a) = (&cold[k], &after[k]);
        let (added, gone): (BTreeSet<_>, BTreeSet<_>) = (a.difference(b).cloned().collect(), b.difference(a).cloned().collect());
        assert_eq!((&added, &gone), (&want[k].added, &want[k].gone), "{}", RELATIONS[k].0);
        changes += added.len() + gone.len();
    }
    assert!(changes > 0, "the edit changed the wave's rows");
}

/// Four cross-file rules over two input relations (J3: the Rebuild Plan's §10, step 1): a self-join, a join with a
/// filter and a source of `_`, each projecting a column away (`y` or `_`: counted heads, AD-020); and a join keeping
/// every variable (a set head, rechecked).
const TWO_RULES: &str = "two(x, z) :- edge(x, y), edge(y, z).\ntagged(x, t) :- edge(x, y), label(y, t), t != 3.\nlink(x, y, t) :- edge(x, y), label(y, t).\nstarts(x) :- edge(x, _).\n";

/// A counts port's symbol: never a rule's relation (a counts entry is found by its head's entry, not by name).
const COUNTS: u32 = u32::MAX - 1;

/// `TWO_RULES`' ports: `edge` and `label` in; `two`, `tagged`, `link` and `starts` out, then `two`'s, `tagged`'s and `starts`'
/// counts (their columns and a count).
struct TwoRules;

fn cols(n: usize) -> rerail_blocks::layer::Shape {
    rerail_blocks::layer::Shape::run(vec![rerail_blocks::layer::ColType::I64; n], (0..n as u16).collect(), None)
}

fn pair() -> rerail_blocks::layer::Shape {
    cols(2)
}

impl crate::contract::PortSet for TwoRules {
    const INS: usize = 2;
    const GLOBALS: usize = 0;
    const OUTS: usize = 7;

    fn ports() -> crate::contract::Ports {
        use crate::contract::{Port, Ports};
        let outs = vec![
            Port { name: "two", shape: pair() },
            Port { name: "tagged", shape: pair() },
            Port { name: "link", shape: cols(3) },
            Port { name: "starts", shape: cols(1) },
            Port { name: "two#counts", shape: cols(3) },
            Port { name: "tagged#counts", shape: cols(3) },
            Port { name: "starts#counts", shape: cols(2) },
        ];
        Ports { ins: vec![Port { name: "edge", shape: pair() }, Port { name: "label", shape: pair() }], globals: Vec::new(), outs }
    }
}

/// `TWO_RULES` as the cross-file wave's operator.
fn two_rules_op(fx: &mut Fx) -> Cross<TwoRules> {
    let ch = lowered(fx, &[("two.rerail", TWO_RULES)]);
    assert_eq!((ch.answer.single, ch.answer.refused), (0, 0), "every rule cross-file");
    let outs = vec![fx.s("two") as u32, fx.s("tagged") as u32, fx.s("link") as u32, fx.s("starts") as u32, COUNTS, COUNTS, COUNTS];
    Cross { chains: ch, ins: vec![fx.s("edge") as u32, fx.s("label") as u32], outs, docs: None, counts: vec![Some(4), Some(5), None, Some(6)], select: crate::wave::Select::ALL, ports: core::marker::PhantomData }
}

/// Each row's derivations among `derived` (a row once a derivation): the rows, and their counts as `(row, count)`.
fn counted(derived: impl Iterator<Item = Vec<i64>>) -> (BTreeSet<Vec<i64>>, BTreeSet<Vec<i64>>) {
    let mut n = std::collections::BTreeMap::<Vec<i64>, i64>::new();
    for r in derived {
        *n.entry(r).or_default() += 1;
    }
    (n.keys().cloned().collect(), n.into_iter().map(|(mut r, c)| {
        r.push(c);
        r
    }).collect())
}

/// `TWO_RULES`' rows over `edge` and `label`, in its ports' order.
fn two_rules_rows(edge: &BTreeSet<Vec<i64>>, label: &BTreeSet<Vec<i64>>) -> Vec<BTreeSet<Vec<i64>>> {
    let (two, two_n) = counted(edge.iter().flat_map(|a| edge.iter().filter(move |b| b[0] == a[1]).map(move |b| vec![a[0], b[1]])));
    let (tagged, tagged_n) = counted(edge.iter().flat_map(|a| label.iter().filter(move |b| b[0] == a[1] && b[1] != 3).map(move |b| vec![a[0], b[1]])));
    let link = edge.iter().flat_map(|a| label.iter().filter(move |b| b[0] == a[1]).map(move |b| vec![a[0], a[1], b[1]])).collect();
    let (starts, starts_n) = counted(edge.iter().map(|a| vec![a[0]]));
    vec![two, tagged, link, starts, two_n, tagged_n, starts_n]
}

/// The program of `docs` lowered into its chains on `fx`: its K-form read by L1, then `chains`.
fn lowered(fx: &mut Fx, docs: &[(&str, &str)]) -> Chains {
    let mut rows: [Vec<Vec<i64>>; crate::kform::RELATIONS.len()] = Default::default();
    for (k, &(path, src)) in docs.iter().enumerate() {
        let d = fx.doc(src, path);
        for (r, got) in fx.rows(&d, k as i64 + 1).unwrap().into_iter().enumerate() {
            rows[r].extend(got);
        }
    }
    let mut heads = [None; crate::kform::RELATIONS.len()];
    for (k, rs) in rows.iter().enumerate().filter(|(_, rs)| !rs.is_empty()) {
        let mut t = Trace::new(&shape(k)).unwrap();
        let pairs: Vec<(&[i64], i32)> = rs.iter().map(|r| (&r[..], 1)).collect();
        heads[k] = Some(push_layer(&fx.ops, &mut fx.dir, &mut t, &pairs).unwrap());
    }
    chains(&fx.ops, &mut fx.dir, &heads, fx.atoms.0).unwrap()
}

/// A chain of edits of `ports` input relations of pairs over a small domain (so rows join, come and go): each step
/// some rows gone and some added, every fourth the identity.
fn fact_chain(seed: u64, ports: usize, steps: usize) -> crate::contract::Chain {
    let mut z = seed;
    let mut next = move || {
        z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
        rerail_blocks::layer::mix(z)
    };
    let mut live: Vec<BTreeSet<Vec<i64>>> = vec![BTreeSet::new(); ports];
    (0..steps)
        .map(|s| {
            (0..ports)
                .map(|p| {
                    let mut step: Vec<(Vec<i64>, i32)> = Vec::new();
                    if s % 4 == 3 {
                        return step;
                    }
                    let gone: Vec<Vec<i64>> = live[p].iter().filter(|_| next().is_multiple_of(3)).cloned().collect();
                    for r in gone {
                        live[p].remove(&r);
                        step.push((r, -1));
                    }
                    for _ in 0..next() % 6 + 1 {
                        let r = vec![(next() % 5) as i64, (next() % 5) as i64];
                        if !live[p].contains(&r) && !step.iter().any(|(x, _)| *x == r) {
                            live[p].insert(r.clone());
                            step.push((r, 1));
                        }
                    }
                    step
                })
                .collect()
        })
        .collect()
}

/// J3's check: four rules over a few facts as a delta operator, its every law (L1 against the reference, L2, L3 against
/// a cold run, L4, L5) over chains of fact edits, its cache dropped at several steps.
#[test]
fn two_rules_over_a_few_facts_keep_the_laws() {
    let mut fx = Fx::new();
    let op = two_rules_op(&mut fx);
    let mut bench = crate::contract::Bench { ops: fx.ops, dir: fx.dir, blobs: fx.blobs };
    for seed in 0..4 {
        let chain = fact_chain(seed, 2, 10);
        for drop_at in [1, 3] {
            let (mut ins, heads) = crate::contract::inputs_of(&mut bench, &[pair(), pair()], &chain).unwrap();
            // The cold rows against the rules joined here, at every state.
            cold_rows_are(&op, &mut bench, &ins, &heads, &chain, |live| two_rules_rows(&live[0], &live[1]));
            let globals = vec![Vec::new(); heads.len()];
            if let Err(b) = crate::contract::harness_on(&op, &mut bench, &mut ins, &heads, &globals, drop_at, None) {
                panic!("seed {seed}, cache dropped at {drop_at}: {b:?}");
            }
        }
    }
}

/// Two rules with negations (J4: the Rebuild Plan's §10, step 2, an anti-join whose matches come and go): a set head
/// whose negation has a `_`, and a counted head whose negations have a constant and read `edge` against itself (so a
/// term's steps read a negation on the kept side).
const NEG_RULES: &str = "lone(x, y) :- edge(x, y), !label(y, _).\nbare(x) :- edge(x, y), !label(y, 3), !edge(y, x).\n";

/// `NEG_RULES`' ports: `edge` and `label` in; `lone`, `bare` and `bare`'s counts out.
struct NegRules;

impl crate::contract::PortSet for NegRules {
    const INS: usize = 2;
    const GLOBALS: usize = 0;
    const OUTS: usize = 3;

    fn ports() -> crate::contract::Ports {
        use crate::contract::{Port, Ports};
        let outs = vec![Port { name: "lone", shape: pair() }, Port { name: "bare", shape: cols(1) }, Port { name: "bare#counts", shape: pair() }];
        Ports { ins: vec![Port { name: "edge", shape: pair() }, Port { name: "label", shape: pair() }], globals: Vec::new(), outs }
    }
}

/// J4's check of negation: `NEG_RULES` as a delta operator over chains of fact edits (labels and reverse edges come and
/// go, so the negations' matches do), every law kept, its cold rows the rules'.
#[test]
fn negations_whose_matches_come_and_go_keep_the_laws() {
    let mut fx = Fx::new();
    let ch = lowered(&mut fx, &[("neg.rerail", NEG_RULES)]);
    assert_eq!((ch.answer.single, ch.answer.refused), (0, 0), "both rules cross-file");
    let outs = vec![fx.s("lone") as u32, fx.s("bare") as u32, COUNTS];
    let op: Cross<NegRules> = Cross { chains: ch, ins: vec![fx.s("edge") as u32, fx.s("label") as u32], outs, docs: None, counts: vec![None, Some(2)], select: crate::wave::Select::ALL, ports: core::marker::PhantomData };
    let mut bench = crate::contract::Bench { ops: fx.ops, dir: fx.dir, blobs: fx.blobs };
    for seed in 0..4 {
        let chain = fact_chain(seed, 2, 10);
        for drop_at in [1, 3] {
            let (mut ins, heads) = crate::contract::inputs_of(&mut bench, &[pair(), pair()], &chain).unwrap();
            cold_rows_are(&op, &mut bench, &ins, &heads, &chain, |live| {
                let (edge, label) = (&live[0], &live[1]);
                let lone = edge.iter().filter(|a| !label.iter().any(|l| l[0] == a[1])).cloned().collect();
                let (bare, bare_n) = counted(edge.iter().filter(|a| !label.contains(&vec![a[1], 3]) && !edge.contains(&vec![a[1], a[0]])).map(|a| vec![a[0]]));
                vec![lone, bare, bare_n]
            });
            let globals = vec![Vec::new(); heads.len()];
            if let Err(b) = crate::contract::harness_on(&op, &mut bench, &mut ins, &heads, &globals, drop_at, None) {
                panic!("seed {seed}, cache dropped at {drop_at}: {b:?}");
            }
        }
    }
}

/// Each port's live rows at each state of `chain` (the first, ∅).
fn live_states(chain: &crate::contract::Chain) -> Vec<Vec<BTreeSet<Vec<i64>>>> {
    let ports = chain.first().map_or(0, Vec::len);
    let mut live = vec![BTreeSet::new(); ports];
    let mut out = vec![live.clone()];
    for step in chain {
        for (p, rows) in step.iter().enumerate() {
            for (r, d) in rows {
                if *d > 0 {
                    assert!(live[p].insert(r.clone()), "a chain adds a live row");
                } else {
                    assert!(live[p].remove(r), "a chain removes a row not live");
                }
            }
        }
        out.push(live.clone());
    }
    out
}

/// The operator's cold run at each state of `chain` gives the rows `want` derives from that state's live rows.
fn cold_rows_are<O: crate::contract::DeltaOp>(op: &O, bench: &mut crate::contract::Bench, ins: &[Trace], heads: &[Vec<Option<BlockId>>], chain: &crate::contract::Chain, want: impl Fn(&[BTreeSet<Vec<i64>>]) -> Vec<BTreeSet<Vec<i64>>>) {
    let mut cx = crate::contract::Cx { ops: &bench.ops, dir: &mut bench.dir, blobs: &bench.blobs };
    for (k, live) in live_states(chain).iter().enumerate() {
        let at: Vec<(&Trace, Option<BlockId>)> = ins.iter().zip(&heads[k]).map(|(t, h)| (t, *h)).collect();
        let got = crate::contract::apply(op, &mut cx, &at, &[]).unwrap();
        assert_eq!(got, want(live), "the cold rows at state {k}");
    }
}

/// `k_order`'s ports: `boot(path, k)` and the document set in, `k_order(d, k)` out and its counts.
struct Order;

/// `k_order`'s counts' shape: its columns and a count.
fn order_counts() -> rerail_blocks::layer::Shape {
    let mut s = shape(7);
    s.columns.push(rerail_blocks::layer::ColType::I64);
    s.order.push(2);
    s
}

fn boot_shape() -> rerail_blocks::layer::Shape {
    use rerail_blocks::layer::{ColType, IndexSpec, Shape};
    let mut s = Shape::run(vec![ColType::I32, ColType::I32], vec![0, 1], None);
    s.indexes = vec![IndexSpec::Hash(vec![0]), IndexSpec::Hash(vec![1])];
    s
}

impl crate::contract::PortSet for Order {
    const INS: usize = 2;
    const GLOBALS: usize = 0;
    const OUTS: usize = 2;

    fn ports() -> crate::contract::Ports {
        use crate::contract::{Port, Ports};
        let outs = vec![Port { name: "k_order", shape: shape(7) }, Port { name: "k_order#counts", shape: order_counts() }];
        Ports { ins: vec![Port { name: "boot", shape: boot_shape() }, Port { name: "doc", shape: crate::l1::tape_shape() }], globals: Vec::new(), outs }
    }
}

/// J3's check over a program's own data: l0's `k_order(d, k) :- boot(p, k), doc(d, p, _)` lowered with l0's other
/// rules, run as the cross-file wave over a `boot` trace and the document set (l0 and two of the data-layer lint
/// programs, each in two versions): a chain of edits of both, every law kept, its cold rows the join's.
#[test]
fn k_order_over_boot_and_doc_keeps_the_laws() {
    let mut fx = Fx::new();
    let ch = lowered(&mut fx, &[("bootstrap-l0.rerail", crate::L0)]);
    let datalog = |src: &'static str| src.lines().filter(|l| !l.trim_start().starts_with(['.', '#'])).map(|l| format!("{l}\n")).collect::<String>();
    let files = [
        ("bootstrap-l0.rerail", crate::L0.to_string()),
        ("data-layer-classvar-check.rerail", datalog(include_str!("../../../../packs/data-layer/upstream/lint/publish/authored/packs/data-layer/candidates/datalog/data-layer-classvar-check.rerail"))),
        ("data-layer-forwardref.rerail", datalog(include_str!("../../../../packs/data-layer/upstream/lint/publish/authored/packs/data-layer/candidates/datalog/data-layer-forwardref.rerail"))),
    ];
    // Each file's tape row in two versions (the second edited), as document `d`.
    let mut rows = Vec::new();
    for (k, (path, src)) in files.iter().enumerate() {
        let d = k as i64 + 1;
        let versions: Vec<Vec<i64>> = [src.clone(), format!("{src}\n// edited\n")]
            .iter()
            .map(|v| {
                let doc = fx.doc(v, path);
                crate::l1::tape_row(d, fx.s(path), 0, &doc.ids, &doc.syms).to_vec()
            })
            .collect();
        rows.push(versions);
    }
    let path = |k: usize| fx.s(files[k].0);
    let boot = |k: usize, s: i64| vec![path(k), s];
    let (doc, edit) = (|k: usize| rows[k][0].clone(), |k: usize| rows[k][1].clone());
    let chain: crate::contract::Chain = vec![
        vec![vec![(boot(0, 0), 1), (boot(1, 1), 1)], vec![(doc(0), 1), (doc(1), 1)]],
        vec![vec![(boot(2, 2), 1)], vec![]],
        vec![vec![], vec![(doc(2), 1)]],
        vec![vec![], vec![(doc(1), -1), (edit(1), 1)]],
        vec![vec![(boot(1, 1), -1), (boot(1, 5), 1)], vec![]],
        vec![vec![], vec![(doc(0), -1)]],
        vec![vec![], vec![]],
        vec![vec![(boot(0, 0), -1), (boot(2, 2), -1), (boot(2, 3), 1)], vec![(doc(2), -1), (edit(2), 1), (doc(0), 1)]],
        vec![vec![(boot(1, 5), -1)], vec![(edit(1), -1)]],
    ];
    let op: Cross<Order> = Cross { ins: vec![fx.s("boot") as u32, fx.s("doc") as u32], outs: vec![fx.s("k_order") as u32, COUNTS], docs: Some(1), counts: vec![Some(1)], chains: ch, select: crate::wave::Select::ALL, ports: core::marker::PhantomData };
    let mut bench = crate::contract::Bench { ops: fx.ops, dir: fx.dir, blobs: fx.blobs };
    for drop_at in [1, 4] {
        let (mut ins, heads) = crate::contract::inputs_of(&mut bench, &[boot_shape(), crate::l1::tape_shape()], &chain).unwrap();
        cold_rows_are(&op, &mut bench, &ins, &heads, &chain, |live| {
            let (rows, counts) = counted(live[0].iter().flat_map(|b| live[1].iter().filter(move |t| t[crate::l1::TAPE_PATH] == b[0]).map(move |t| vec![t[0], b[1]])));
            vec![rows, counts]
        });
        let globals = vec![Vec::new(); heads.len()];
        if let Err(b) = crate::contract::harness_on(&op, &mut bench, &mut ins, &heads, &globals, drop_at, None) {
            panic!("cache dropped at {drop_at}: {b:?}");
        }
    }
}

/// P1's doubling test ("Deltas at the core", §15): the same chain of edits over a state of N facts, and over one of 2N
/// (a disjoint copy beside them, its values offset so that nothing of it joins the edits' rows): each edit's work
/// (the rows its steps read, its probes, the rows it wrote) is the same, not doubled. The first step, which loads the
/// state, is left out.
#[test]
fn work_is_the_edits_not_the_state() {
    let mut fx = Fx::new();
    let op = two_rules_op(&mut fx);
    let mut bench = crate::contract::Bench { ops: fx.ops, dir: fx.dir, blobs: fx.blobs };
    // A state of facts over a domain of 5 (the live rows after a few edits), then edits of it (rows gone and added).
    let live = live_states(&fact_chain(7, 2, 6)).pop().unwrap();
    let first: Vec<Vec<(Vec<i64>, i32)>> = live.iter().map(|rows| rows.iter().map(|r| (r.clone(), 1)).collect()).collect();
    let mut edits = fact_chain(11, 2, 9);
    edits.remove(0);
    // Each edit restricted to what it can do to the base's live rows: gone rows live, added rows not.
    let mut now = live.clone();
    for step in &mut edits {
        for (p, rows) in step.iter_mut().enumerate() {
            rows.retain(|(r, d)| if *d > 0 { now[p].insert(r.clone()) } else { now[p].remove(r) });
        }
    }
    let copy: Vec<Vec<(Vec<i64>, i32)>> = first.iter().map(|rows| rows.iter().map(|(r, d)| (r.iter().map(|v| v + 1000).collect(), *d)).collect()).collect();
    let doubled: Vec<Vec<(Vec<i64>, i32)>> = first.iter().zip(&copy).map(|(a, b)| a.iter().chain(b).cloned().collect()).collect();
    let mut works = Vec::new();
    for first in [first.clone(), doubled] {
        let chain: crate::contract::Chain = std::iter::once(first).chain(edits.iter().cloned()).collect();
        let (ins, heads) = crate::contract::inputs_of(&mut bench, &[pair(), pair()], &chain).unwrap();
        let mut inst = crate::contract::Instance::new(&op, &mut bench.dir).unwrap();
        let mut w = Vec::new();
        for k in 0..chain.len() {
            let ports: Vec<crate::contract::InPort<'_>> = ins.iter().enumerate().map(|(p, t)| (t, heads[k][p], heads[k + 1][p])).collect();
            let got = inst.step(&op, &mut bench.cx(), &ports, &[], None).unwrap();
            w.push((got.rows_read, got.probes, got.rows_written));
        }
        works.push(w);
    }
    eprintln!("(rows read, probes, rows written) a step, at N: {:?}\nat 2N: {:?}", works[0], works[1]);
    assert!(works[0][1..].iter().any(|w| w.1 > 0), "the edits probe: {:?}", works[0]);
    assert_eq!(works[0][1..], works[1][1..], "each edit's (rows read, probes, rows written), at N and at 2N");
    assert!(works[1][0].2 > works[0][0].2, "the first step loads twice the state: {:?} {:?}", works[0][0], works[1][0]);
}

/// The joins design pass §4.7: a wave's scratch blocks are kept between its runs, not made a run. Each step of a
/// chain runs the same blocks, at the capacity the runs before it grew them to.
#[test]
fn a_waves_scratch_blocks_are_kept_between_runs() {
    let mut fx = Fx::new();
    let op = two_rules_op(&mut fx);
    let mut bench = crate::contract::Bench { ops: fx.ops, dir: fx.dir, blobs: fx.blobs };
    let chain: crate::contract::Chain = fact_chain(7, 2, 6);
    let (ins, heads) = crate::contract::inputs_of(&mut bench, &[pair(), pair()], &chain).unwrap();
    let mut inst = crate::contract::Instance::new(&op, &mut bench.dir).unwrap();
    let mut kept: Option<(Vec<crate::dir::BlockId>, Vec<usize>)> = None;
    for k in 0..chain.len() {
        let ports: Vec<crate::contract::InPort<'_>> = ins.iter().enumerate().map(|(p, t)| (t, heads[k][p], heads[k + 1][p])).collect();
        inst.step(&op, &mut bench.cx(), &ports, &[], None).unwrap();
        let s = bench.dir.wave_scratch.expect("the wave's scratch, kept by the directory after a run");
        let ids: Vec<crate::dir::BlockId> = s.frames.into_iter().chain([s.ends, s.set, s.cands, s.map, s.pick, s.vals, s.texts]).collect();
        let caps: Vec<usize> = ids.iter().map(|&b| bench.dir.capacity(b)).collect();
        if let Some((was, was_caps)) = &kept {
            assert_eq!(&ids, was, "step {k}: the scratch blocks the runs before it used");
            assert!(caps.iter().zip(was_caps).all(|(c, w)| c >= w), "step {k}: a kept block's capacity never shrinks: {was_caps:?} then {caps:?}");
        }
        kept = Some((ids, caps));
    }
}

/// R14 S2: a range probe's bounds (`range_bounds`) hold exactly where its comparison does, its operand either side, at
/// the ends of the signed order (an empty range where none does).
#[test]
fn range_bounds_hold_where_the_comparison_does() {
    use rerail_delta_twins::wave::range_bounds;
    let vals = [i64::MIN, i64::MIN + 1, -7, -1, 0, 1, 5, i64::MAX - 1, i64::MAX];
    for code in 2..=5u32 {
        for first in [true, false] {
            for &v in &vals {
                let (lo, hi) = range_bounds(code, first, v);
                for &x in &vals {
                    let (a, b) = if first { (x, v) } else { (v, x) };
                    let holds = match code {
                        2 => a < b,
                        3 => a <= b,
                        4 => a > b,
                        _ => a >= b,
                    };
                    assert_eq!((lo..=hi).contains(&x), holds, "x {x}, code {code}, v {v}, first {first}");
                }
            }
        }
    }
}

/// A chain of edits of one relation of singletons over a small domain: each step some rows gone and some added, every
/// fourth the identity.
fn set_chain(seed: u64, steps: usize) -> Vec<Vec<(Vec<i64>, i32)>> {
    let mut z = seed ^ 0x5157;
    let mut next = move || {
        z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
        rerail_blocks::layer::mix(z)
    };
    let mut live = BTreeSet::new();
    (0..steps)
        .map(|s| {
            let mut step = Vec::new();
            if s % 4 == 3 {
                return step;
            }
            for x in 0..6i64 {
                match next() % 3 {
                    0 if live.remove(&x) => step.push((vec![x], -1)),
                    1 if live.insert(x) => step.push((vec![x], 1)),
                    _ => {}
                }
            }
            step
        })
        .collect()
}

/// A chain of edits of an aggregate's `G` (R14, S4): a row a key at most, its value never 0 (a group's value 0 is no
/// row). Each step some keys gone, some given a new value (their row gone, the new one added), some added; every fourth
/// the identity.
fn cell_chain(seed: u64, steps: usize) -> Vec<Vec<(Vec<i64>, i32)>> {
    let mut z = seed ^ 0xce11;
    let mut next = move || {
        z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
        rerail_blocks::layer::mix(z)
    };
    let mut live = std::collections::BTreeMap::<i64, i64>::new();
    (0..steps)
        .map(|s| {
            let mut step = Vec::new();
            if s % 4 == 3 {
                return step;
            }
            for x in 0..6i64 {
                let v = (next() % 4) as i64 + 1;
                match (next() % 4, live.get(&x).copied()) {
                    (0, Some(old)) => {
                        live.remove(&x);
                        step.push((vec![x, old], -1));
                    }
                    (1, Some(old)) if old != v => {
                        live.insert(x, v);
                        step.push((vec![x, old], -1));
                        step.push((vec![x, v], 1));
                    }
                    (2, None) => {
                        live.insert(x, v);
                        step.push((vec![x, v], 1));
                    }
                    _ => {}
                }
            }
            step
        })
        .collect()
}

/// A rule with a `count`, its own stage (R14, S4): `a` and the aggregate's `G` in, `p` out.
struct AggOwn;

impl crate::contract::PortSet for AggOwn {
    const INS: usize = 2;
    const GLOBALS: usize = 0;
    const OUTS: usize = 1;

    fn ports() -> crate::contract::Ports {
        use crate::contract::{Port, Ports};
        Ports { ins: vec![Port { name: "a", shape: cols(1) }, Port { name: "G0.0", shape: pair() }], globals: Vec::new(), outs: vec![Port { name: "p", shape: pair() }] }
    }
}

/// S4a's check of the empty cell: `p(x, n) :- a(x), n = count : { b(x, y) }.`'s own stage over chains of edits of `a`
/// and of the aggregate's `G` (each key's value coming, changing and going), every law kept, its cold rows each `x` of
/// `a` with its group's value, 0 where `G` holds no row of it. The stage runs its rule's own chains alone: the body's
/// read `b`, which it binds nothing for.
#[test]
fn an_aggregates_empty_cell_reads_as_0_and_keeps_the_laws() {
    let mut fx = Fx::new();
    let ch = lowered(&mut fx, &[("agg.rerail", "p(x, n) :- a(x), n = count : { b(x, y) }.\n")]);
    assert_eq!((ch.answer.single, ch.answer.refused), (0, 0), "a cross-file rule");
    let g = rerail_delta_twins::chains::agg_rel(0, 0, rerail_delta_twins::chains::AGG_G);
    let op: Cross<AggOwn> = Cross { chains: ch, ins: vec![fx.s("a") as u32, g], outs: vec![fx.s("p") as u32], docs: None, counts: vec![None], select: Select::ALL, ports: core::marker::PhantomData };
    let mut bench = crate::contract::Bench { ops: fx.ops, dir: fx.dir, blobs: fx.blobs };
    for seed in 0..4 {
        let (a, cells) = (set_chain(seed, 12), cell_chain(seed, 12));
        let chain: crate::contract::Chain = a.into_iter().zip(cells).map(|(a, g)| vec![a, g]).collect();
        let (mut ins, heads) = crate::contract::inputs_of(&mut bench, &[cols(1), pair()], &chain).unwrap();
        cold_rows_are(&op, &mut bench, &ins, &heads, &chain, |live| {
            let cell = |x: i64| live[1].iter().find(|r| r[0] == x).map_or(0, |r| r[1]);
            vec![live[0].iter().map(|r| vec![r[0], cell(r[0])]).collect()]
        });
        let globals = vec![Vec::new(); heads.len()];
        if let Err(b) = crate::contract::harness_on(&op, &mut bench, &mut ins, &heads, &globals, 2, None) {
            panic!("seed {seed}: {b:?}");
        }
    }
}

/// A rule with a context, its contexts' stage (R14, S4): `b` in, the context `C` and its counts out.
struct AggContexts;

impl crate::contract::PortSet for AggContexts {
    const INS: usize = 1;
    const GLOBALS: usize = 0;
    const OUTS: usize = 2;

    fn ports() -> crate::contract::Ports {
        use crate::contract::{Port, Ports};
        Ports { ins: vec![Port { name: "b", shape: pair() }], globals: Vec::new(), outs: vec![Port { name: "C0.0", shape: pair() }, Port { name: "C0.0#counts", shape: cols(3) }] }
    }
}

/// S4a's check of a stage's part: `p(x, n) :- b(x, j), n = count : { b(x, i), i < j }.`'s contexts' stage, its context
/// `C(x, j)` (the rule's `b(x, j)`, which binds the tested `j`) counted, over chains of edits of `b`, every law kept.
/// It runs the context's chains alone: the rule's own and the body's write `p` and `G`, which it binds nothing for.
#[test]
fn a_stage_of_contexts_runs_its_part_alone_and_keeps_the_laws() {
    let mut fx = Fx::new();
    let ch = lowered(&mut fx, &[("ctx.rerail", "p(x, n) :- b(x, j), n = count : { b(x, i), i < j }.\n")]);
    assert_eq!((ch.answer.single, ch.answer.refused), (0, 0), "a cross-file rule");
    let c = rerail_delta_twins::chains::agg_rel(0, 0, rerail_delta_twins::chains::AGG_C);
    let select = Select { stratum: None, part: rerail_delta_twins::chains::PART_CONTEXT };
    let op: Cross<AggContexts> = Cross { chains: ch, ins: vec![fx.s("b") as u32], outs: vec![c, COUNTS], docs: None, counts: vec![Some(1), None], select, ports: core::marker::PhantomData };
    let mut bench = crate::contract::Bench { ops: fx.ops, dir: fx.dir, blobs: fx.blobs };
    for seed in 0..4 {
        let chain = fact_chain(seed, 1, 10);
        for drop_at in [1, 3] {
            let (mut ins, heads) = crate::contract::inputs_of(&mut bench, &[pair()], &chain).unwrap();
            cold_rows_are(&op, &mut bench, &ins, &heads, &chain, |live| vec![live[0].clone(), live[0].iter().map(|r| vec![r[0], r[1], 1]).collect()]);
            let globals = vec![Vec::new(); heads.len()];
            if let Err(b) = crate::contract::harness_on(&op, &mut bench, &mut ins, &heads, &globals, drop_at, None) {
                panic!("seed {seed}, cache dropped at {drop_at}: {b:?}");
            }
        }
    }
}

/// An aggregate's bodies' stage (R14, S4): `b` in, its `G` out.
struct AggBodies;

impl crate::contract::PortSet for AggBodies {
    const INS: usize = 1;
    const GLOBALS: usize = 0;
    const OUTS: usize = 1;

    fn ports() -> crate::contract::Ports {
        use crate::contract::{Port, Ports};
        Ports { ins: vec![Port { name: "b", shape: pair() }], globals: Vec::new(), outs: vec![Port { name: "G0.0", shape: pair() }] }
    }
}

/// S4b's check of `group` for `count` and `sum`: rule `src`'s bodies' stage over chains of edits of `b`, every law
/// kept, its cold rows each group's value `value(its rows' second columns)` where it is not 0 (`G` holds no 0). Groups
/// come, go, change, and (for `sum`) reach 0 with rows left (each `y` 0).
fn groups_keep_the_laws(src: &str, value: fn(&[i64]) -> i64) {
    let mut fx = Fx::new();
    let ch = lowered(&mut fx, &[("agg.rerail", src)]);
    assert_eq!((ch.answer.single, ch.answer.refused), (0, 0), "a cross-file rule");
    let g = rerail_delta_twins::chains::agg_rel(0, 0, rerail_delta_twins::chains::AGG_G);
    let select = Select { stratum: None, part: rerail_delta_twins::chains::PART_BODY };
    let op: Cross<AggBodies> = Cross { chains: ch, ins: vec![fx.s("b") as u32], outs: vec![g], docs: None, counts: vec![None], select, ports: core::marker::PhantomData };
    let mut bench = crate::contract::Bench { ops: fx.ops, dir: fx.dir, blobs: fx.blobs };
    for seed in 0..6 {
        let chain = fact_chain(seed, 1, 12);
        for drop_at in [1, 3] {
            let (mut ins, heads) = crate::contract::inputs_of(&mut bench, &[pair()], &chain).unwrap();
            cold_rows_are(&op, &mut bench, &ins, &heads, &chain, |live| {
                let mut groups = std::collections::BTreeMap::<i64, Vec<i64>>::new();
                for r in &live[0] {
                    groups.entry(r[0]).or_default().push(r[1]);
                }
                vec![groups.into_iter().map(|(x, ys)| vec![x, value(&ys)]).filter(|r| r[1] != 0).collect()]
            });
            let globals = vec![Vec::new(); heads.len()];
            if let Err(b) = crate::contract::harness_on(&op, &mut bench, &mut ins, &heads, &globals, drop_at, None) {
                panic!("seed {seed}, cache dropped at {drop_at}: {b:?}");
            }
        }
    }
}

#[test]
fn a_count_groups_its_bodys_bindings_and_keeps_the_laws() {
    groups_keep_the_laws("p(x, n) :- a(x), n = count : { b(x, y) }.\n", |ys| ys.len() as i64);
}

#[test]
fn a_sum_groups_its_bodys_values_and_keeps_the_laws() {
    groups_keep_the_laws("p(x, t) :- a(x), t = sum y : { b(x, y) }.\n", |ys| ys.iter().sum());
}

/// Two rules' aggregates in one bodies' stage (R14, S4): `b` in, the `count`'s `G` (rule 0) and the `sum`'s (rule 1)
/// out.
struct TwoGroups;

impl crate::contract::PortSet for TwoGroups {
    const INS: usize = 1;
    const GLOBALS: usize = 0;
    const OUTS: usize = 2;

    fn ports() -> crate::contract::Ports {
        use crate::contract::{Port, Ports};
        Ports { ins: vec![Port { name: "b", shape: pair() }], globals: Vec::new(), outs: vec![Port { name: "G0.0", shape: pair() }, Port { name: "G1.0", shape: pair() }] }
    }
}

/// S4b: a `count` and a `sum` over the same body relation, two rules' groups in one stage (each `G` named by its rule's
/// item: C9's `wave_head_groups` binds them so), every law kept.
#[test]
fn two_rules_groups_in_one_stage_keep_the_laws() {
    let mut fx = Fx::new();
    let ch = lowered(&mut fx, &[("group.rerail", "p(x, n) :- a(x), n = count : { b(x, y) }.\nq(x, t) :- a(x), t = sum y : { b(x, y) }.\n")]);
    let g = |item| rerail_delta_twins::chains::agg_rel(item, 0, rerail_delta_twins::chains::AGG_G);
    let select = Select { stratum: None, part: rerail_delta_twins::chains::PART_BODY };
    let op: Cross<TwoGroups> = Cross { chains: ch, ins: vec![fx.s("b") as u32], outs: vec![g(0), g(1)], docs: None, counts: vec![None, None], select, ports: core::marker::PhantomData };
    let mut bench = crate::contract::Bench { ops: fx.ops, dir: fx.dir, blobs: fx.blobs };
    for seed in 0..4 {
        let chain = fact_chain(seed, 1, 12);
        let (mut ins, heads) = crate::contract::inputs_of(&mut bench, &[pair()], &chain).unwrap();
        cold_rows_are(&op, &mut bench, &ins, &heads, &chain, |live| {
            let mut groups = std::collections::BTreeMap::<i64, Vec<i64>>::new();
            for r in &live[0] {
                groups.entry(r[0]).or_default().push(r[1]);
            }
            let of = |f: fn(&[i64]) -> i64| groups.iter().map(|(x, ys)| vec![*x, f(ys)]).filter(|r| r[1] != 0).collect();
            vec![of(|ys| ys.len() as i64), of(|ys| ys.iter().sum())]
        });
        let globals = vec![Vec::new(); heads.len()];
        if let Err(b) = crate::contract::harness_on(&op, &mut bench, &mut ins, &heads, &globals, 2, None) {
            panic!("seed {seed}: {b:?}");
        }
    }
}

/// A context's rule's bodies' stage (R14, S4): `b` and the context `C` in, `G(x, j, n)` out.
struct CtxBodies;

impl crate::contract::PortSet for CtxBodies {
    const INS: usize = 2;
    const GLOBALS: usize = 0;
    const OUTS: usize = 1;

    fn ports() -> crate::contract::Ports {
        use crate::contract::{Port, Ports};
        Ports { ins: vec![Port { name: "b", shape: pair() }, Port { name: "C0.0", shape: pair() }], globals: Vec::new(), outs: vec![Port { name: "G0.0", shape: cols(3) }] }
    }
}

/// A context's rule's own stage (R14, S4): `b` and `G(x, j, n)` in, `r(x, j, n)` out.
struct CtxOwn;

impl crate::contract::PortSet for CtxOwn {
    const INS: usize = 2;
    const GLOBALS: usize = 0;
    const OUTS: usize = 1;

    fn ports() -> crate::contract::Ports {
        use crate::contract::{Port, Ports};
        Ports { ins: vec![Port { name: "b", shape: pair() }, Port { name: "G0.0", shape: cols(3) }], globals: Vec::new(), outs: vec![Port { name: "r", shape: cols(3) }] }
    }
}

/// A rule's chains a stage of its program's: the one lowering's, its part `part` of every stratum.
fn part_of<P: crate::contract::PortSet>(ch: &Chains, ins: Vec<u32>, outs: Vec<u32>, counts: Vec<Option<usize>>, part: u32) -> Cross<P> {
    let chains = Chains { block: ch.block, answer: ch.answer, patterns: ch.patterns.clone(), kform: ch.kform, atoms: ch.atoms, memo: ch.memo };
    Cross { chains, ins, outs, docs: None, counts, select: Select { stratum: None, part }, ports: core::marker::PhantomData }
}

/// A rule's rows at a state, from its live inputs' rows.
type Oracle<'a> = dyn Fn(&[BTreeSet<Vec<i64>>]) -> BTreeSet<Vec<i64>> + 'a;

/// `stages` wired by `wires` over the pipeline's inputs of `shapes`, stepped through `chain`'s states (L6 at each),
/// the last stage's first output at each state `want`'s rows of that state's live inputs.
fn stages_give(bench: &mut crate::contract::Bench, stages: &mut [Box<dyn crate::contract::Stage + '_>], wires: &[Vec<crate::contract::Wire>], shapes: &[rerail_blocks::layer::Shape], chain: &crate::contract::Chain, want: &Oracle<'_>) {
    let mut live: Vec<BTreeSet<Vec<i64>>> = vec![BTreeSet::new(); shapes.len()];
    let mut states = vec![live.clone()];
    for step in chain {
        for (p, rows) in step.iter().enumerate() {
            for (r, s) in rows {
                if *s > 0 { live[p].insert(r.clone()) } else { live[p].remove(r) };
            }
        }
        states.push(live.clone());
    }
    let mut feed = crate::contract::Feed::new(shapes, &vec![None; shapes.len()], chain).unwrap();
    let last = stages.len() - 1;
    let n = stages.len();
    let mut check = |k: usize, composed: &[Vec<BTreeSet<Vec<i64>>>], _: &[crate::contract::StageStep], whole: &[Vec<BTreeSet<Vec<i64>>>]| -> Result<(), crate::contract::Broken> {
        let w = want(&states[k]);
        if composed[last][0] != w || whole[last][0] != w {
            return Err(crate::contract::Broken { law: "oracle", step: k, what: format!("state {k}: composed {:?}, threaded {:?}, want {w:?}", composed[last][0], whole[last][0]) });
        }
        Ok(())
    };
    if let Err(b) = crate::contract::pipeline_laws_with(bench, &mut feed, &vec![Vec::new(); chain.len() + 1], stages, wires, &vec![Vec::new(); n], &mut check, &mut |_, _, _| Ok(())) {
        panic!("{b:?}");
    }
}

/// S4b's named cases through the three stages (bodies, then the rule's own; no context here), `count` and `sum`: a
/// group's first row, a group emptied (its value 0, read by the empty cell), a row moving between groups, a key of `a`
/// added with no group and one taken away, a group's sum reaching 0 with rows left; then the identity.
fn groups_through_stages(src: &str, value: fn(&[i64]) -> i64) {
    use crate::contract::Wire;
    let mut fx = Fx::new();
    let ch = lowered(&mut fx, &[("agg.rerail", src)]);
    let (a, b, p) = (fx.s("a") as u32, fx.s("b") as u32, fx.s(if src.starts_with('p') { "p" } else { "q" }) as u32);
    let g = rerail_delta_twins::chains::agg_rel(0, 0, rerail_delta_twins::chains::AGG_G);
    let bodies: Cross<AggBodies> = part_of(&ch, vec![b], vec![g], vec![None], rerail_delta_twins::chains::PART_BODY);
    let own: Cross<AggOwn> = part_of(&ch, vec![a, g], vec![p], vec![None], rerail_delta_twins::chains::PART_RULE);
    let row = |r: &[i64], s: i32| (r.to_vec(), s);
    let chain: crate::contract::Chain = vec![
        vec![vec![row(&[1], 1), row(&[2], 1), row(&[3], 1)], vec![row(&[1, 5], 1), row(&[1, 6], 1), row(&[2, 7], 1)]],
        vec![vec![], vec![row(&[3, 1], 1)]],
        vec![vec![], vec![row(&[2, 7], -1)]],
        vec![vec![], vec![row(&[1, 5], -1), row(&[3, 5], 1)]],
        vec![vec![row(&[1], -1), row(&[4], 1)], vec![]],
        vec![vec![], vec![row(&[3, -6], 1)]],
        vec![vec![], vec![]],
    ];
    let mut bench = crate::contract::Bench { ops: fx.ops, dir: fx.dir, blobs: fx.blobs };
    let mut stages: Vec<Box<dyn crate::contract::Stage + '_>> = vec![Box::new(crate::contract::Staged::new(&bodies, &mut bench.dir).unwrap()), Box::new(crate::contract::Staged::new(&own, &mut bench.dir).unwrap())];
    let wires = vec![vec![Wire::Input(1)], vec![Wire::Input(0), Wire::Stage(0, 0)]];
    stages_give(&mut bench, &mut stages, &wires, &[cols(1), pair()], &chain, &|live| {
        live[0].iter().map(|x| {
            let ys: Vec<i64> = live[1].iter().filter(|r| r[0] == x[0]).map(|r| r[1]).collect();
            vec![x[0], value(&ys)]
        }).collect()
    });
}

#[test]
fn a_counts_stages_give_its_rules_rows() {
    groups_through_stages("p(x, n) :- a(x), n = count : { b(x, y) }.\n", |ys| ys.len() as i64);
}

#[test]
fn a_sums_stages_give_its_rules_rows() {
    groups_through_stages("q(x, t) :- a(x), t = sum y : { b(x, y) }.\n", |ys| ys.iter().sum());
}

/// S4b's context cases through all three stages: `r(x, j, n) :- b(x, j), n = count : { b(x, i), i < j }.`, its
/// context `C(x, j)` (the rule's `b(x, j)`, which binds the tested `j`) counted, then the body `C ⋈ b` grouped, then
/// the rule. A context key added (a row below others moves their counts), one taken away, a group whose context has
/// no binding below it (its count 0), a row added at the bottom of a group; then the identity.
#[test]
fn a_contexts_stages_give_its_rules_rows() {
    use crate::contract::Wire;
    let mut fx = Fx::new();
    let ch = lowered(&mut fx, &[("ctx.rerail", "r(x, j, n) :- b(x, j), n = count : { b(x, i), i < j }.\n")]);
    let (b, r) = (fx.s("b") as u32, fx.s("r") as u32);
    let part = |p| rerail_delta_twins::chains::agg_rel(0, 0, p);
    let (c, g) = (part(rerail_delta_twins::chains::AGG_C), part(rerail_delta_twins::chains::AGG_G));
    let contexts: Cross<AggContexts> = part_of(&ch, vec![b], vec![c, COUNTS], vec![Some(1), None], rerail_delta_twins::chains::PART_CONTEXT);
    let bodies: Cross<CtxBodies> = part_of(&ch, vec![b, c], vec![g], vec![None], rerail_delta_twins::chains::PART_BODY);
    let own: Cross<CtxOwn> = part_of(&ch, vec![b, g], vec![r], vec![None], rerail_delta_twins::chains::PART_RULE);
    let row = |r: &[i64], s: i32| (r.to_vec(), s);
    let chain: crate::contract::Chain = vec![
        vec![vec![row(&[1, 1], 1), row(&[1, 3], 1), row(&[2, 5], 1)]],
        vec![vec![row(&[1, 2], 1)]],
        vec![vec![row(&[1, 1], -1), row(&[1, 2], -1)]],
        vec![vec![row(&[2, 0], 1), row(&[3, 9], 1)]],
        vec![vec![]],
    ];
    let mut bench = crate::contract::Bench { ops: fx.ops, dir: fx.dir, blobs: fx.blobs };
    let mut stages: Vec<Box<dyn crate::contract::Stage + '_>> = vec![
        Box::new(crate::contract::Staged::new(&contexts, &mut bench.dir).unwrap()),
        Box::new(crate::contract::Staged::new(&bodies, &mut bench.dir).unwrap()),
        Box::new(crate::contract::Staged::new(&own, &mut bench.dir).unwrap()),
    ];
    let wires = vec![vec![Wire::Input(0)], vec![Wire::Input(0), Wire::Stage(0, 0)], vec![Wire::Input(0), Wire::Stage(1, 0)]];
    stages_give(&mut bench, &mut stages, &wires, &[pair()], &chain, &|live| {
        live[0].iter().map(|x| vec![x[0], x[1], live[0].iter().filter(|y| y[0] == x[0] && y[1] < x[1]).count() as i64]).collect()
    });
}

/// Rank `a` of rule item `item`'s form set in the chain block (R14, S5: `AR_FORM`): the rank's, or the range's.
fn rank_form(dir: &crate::dir::Directory, ch: &Chains, item: usize, a: usize, rank: bool) {
    use rerail_delta_twins::chains::{AR_FORM, AR_RANK, FORM_RANK, agg_word, set_agg_word};
    let b = dir.block(ch.block).expect("the chain block");
    let mut w = rerail_blocks::region::pin_block(&b, "the chain block", true).expect("a write pin");
    let bytes = w.bytes_mut().expect("a write pin");
    assert_ne!(agg_word(bytes, item, a, AR_RANK), 0, "a rank");
    set_agg_word(bytes, item, a, AR_FORM, if rank { FORM_RANK } else { 0 });
}

/// A rank's bodies' stage over a body of three columns (R14, S5): `e` and the context `C` in, `G(x, j, n)` out.
struct RankBodies3;

impl crate::contract::PortSet for RankBodies3 {
    const INS: usize = 2;
    const GLOBALS: usize = 0;
    const OUTS: usize = 1;

    fn ports() -> crate::contract::Ports {
        use crate::contract::{Port, Ports};
        Ports { ins: vec![Port { name: "e", shape: cols(3) }, Port { name: "C0.0", shape: pair() }], globals: Vec::new(), outs: vec![Port { name: "G0.0", shape: cols(3) }] }
    }
}

/// S5's check of a rank's forms: rule `src`'s bodies' stage (a rank `count : { b(x, i), i op j }`, its context `C(x,
/// j)`; with `wide`, its body `e(x, i, _)`, each of whose rows counts) over chains of edits of its body's relation and of
/// `C`, in the rank's form and the range's. Its cold rows are each `C` row's count of the body's rows of its `x` whose
/// `i` holds `cmp(i, j)`, where it is not 0; every law kept (a delta's terms are the range form's in both, a cold run
/// the form's). Groups with ties, empty groups and groups of one key come of the small domain.
fn ranks_keep_the_laws(src: &str, cmp: fn(i64, i64) -> bool, wide: bool) {
    let mut fx = Fx::new();
    let ch = lowered(&mut fx, &[("rank.rerail", src)]);
    assert_eq!((ch.answer.single, ch.answer.refused), (0, 0), "a cross-file rule");
    let (body, c, g) = (fx.s(if wide { "e" } else { "b" }) as u32, rerail_delta_twins::chains::agg_rel(0, 0, rerail_delta_twins::chains::AGG_C), rerail_delta_twins::chains::agg_rel(0, 0, rerail_delta_twins::chains::AGG_G));
    let select = Select { stratum: None, part: rerail_delta_twins::chains::PART_BODY };
    let mut bench = crate::contract::Bench { ops: fx.ops, dir: fx.dir, blobs: fx.blobs };
    // A body row `(x, v)` of the chain, wide: `(x, v % 3, v / 3)` (a bijection: each edit stays one).
    let widen = |r: &[i64]| if wide { vec![r[0], r[1] % 3, r[1] / 3] } else { r.to_vec() };
    let want = |live: &[BTreeSet<Vec<i64>>]| {
        let rows: BTreeSet<Vec<i64>> = live[1].iter().filter_map(|cr| {
            let n = live[0].iter().filter(|b| b[0] == cr[0] && cmp(b[1], cr[1])).count() as i64;
            (n != 0).then(|| vec![cr[0], cr[1], n])
        }).collect();
        vec![rows]
    };
    for rank in [true, false] {
        rank_form(&bench.dir, &ch, 0, 0, rank);
        for seed in 0..4 {
            let pairs = fact_chain(seed, 2, 12);
            let chain: crate::contract::Chain = pairs.iter().map(|step| vec![step[0].iter().map(|(r, d)| (widen(r), *d)).collect(), step[1].clone()]).collect();
            let shapes = [if wide { cols(3) } else { pair() }, pair()];
            let (mut ins, heads) = crate::contract::inputs_of(&mut bench, &shapes, &chain).unwrap();
            let globals = vec![Vec::new(); heads.len()];
            let chains = Chains { block: ch.block, answer: ch.answer, patterns: ch.patterns.clone(), kform: ch.kform, atoms: ch.atoms, memo: ch.memo };
            let laws = if wide {
                let op: Cross<RankBodies3> = Cross { chains, ins: vec![body, c], outs: vec![g], docs: None, counts: vec![None], select, ports: core::marker::PhantomData };
                cold_rows_are(&op, &mut bench, &ins, &heads, &chain, want);
                crate::contract::harness_on(&op, &mut bench, &mut ins, &heads, &globals, 2, None)
            } else {
                let op: Cross<CtxBodies> = Cross { chains, ins: vec![body, c], outs: vec![g], docs: None, counts: vec![None], select, ports: core::marker::PhantomData };
                cold_rows_are(&op, &mut bench, &ins, &heads, &chain, want);
                crate::contract::harness_on(&op, &mut bench, &mut ins, &heads, &globals, 2, None)
            };
            if let Err(b) = laws {
                panic!("{src}, rank form {rank}, seed {seed}: {b:?}");
            }
        }
    }
}

#[test]
fn a_ranks_forms_give_its_counts_below_and_above() {
    ranks_keep_the_laws("r(x, j, n) :- b(x, j), n = count : { b(x, i), i < j }.\n", |i, j| i < j, false);
    ranks_keep_the_laws("r(x, j, n) :- b(x, j), n = count : { b(x, i), i >= j }.\n", |i, j| i >= j, false);
}

#[test]
fn a_ranks_forms_give_its_counts_with_its_comparison_either_way() {
    ranks_keep_the_laws("r(x, j, n) :- b(x, j), n = count : { b(x, i), j > i }.\n", |i, j| j > i, false);
    ranks_keep_the_laws("r(x, j, n) :- b(x, j), n = count : { b(x, i), j <= i }.\n", |i, j| j <= i, false);
    ranks_keep_the_laws("r(x, j, n) :- b(x, j), n = count : { b(x, i), i <= j }.\n", |i, j| i <= j, false);
    ranks_keep_the_laws("r(x, j, n) :- b(x, j), n = count : { b(x, i), i > j }.\n", |i, j| i > j, false);
}

/// S5: a body with a `_` (`e(x, i, _)`): each of its rows counts, its rank chain's `K` a column of the `_`'s.
#[test]
fn a_ranks_body_with_a_wildcard_counts_each_row() {
    ranks_keep_the_laws("r(x, j, n) :- b(x, j), n = count : { e(x, i, _), i < j }.\n", |i, j| i < j, true);
}

/// C8's named case for S5: a rank's bodies' cold run over one group of `g` keys (`b(0, 0..g)`, its context the same
/// keys), at `g` and `2g`. The range form walks each key's range (its rows read about g²/2, four times at twice the
/// keys); the rank form reads each body row and each context row once (twice), each count two binary searches.
#[test]
fn a_ranks_cold_run_grows_as_its_keys_in_the_rank_form() {
    let mut fx = Fx::new();
    let ch = lowered(&mut fx, &[("rank.rerail", "r(x, j, n) :- b(x, j), n = count : { b(x, i), i < j }.\n")]);
    let (b, c, g) = (fx.s("b") as u32, rerail_delta_twins::chains::agg_rel(0, 0, rerail_delta_twins::chains::AGG_C), rerail_delta_twins::chains::agg_rel(0, 0, rerail_delta_twins::chains::AGG_G));
    let select = Select { stratum: None, part: rerail_delta_twins::chains::PART_BODY };
    let gshape = cols(3).encode().unwrap();
    let read = |fx: &mut Fx, keys: i64, rank: bool| {
        rank_form(&fx.dir, &ch, 0, 0, rank);
        let rows: Vec<(Vec<i64>, i32)> = (0..keys).map(|k| (vec![0, k], 1)).collect();
        let mut traces = [Trace::new(&pair()).unwrap(), Trace::new(&pair()).unwrap()];
        let heads: Vec<BlockId> = traces.iter_mut().map(|t| push_layer(&fx.ops, &mut fx.dir, t, &rows).unwrap()).collect();
        let binds = [
            Bind { sym: b, arity: 2, before: None, after: Some(heads[0]), out: None, docs: None, counts: None },
            Bind { sym: c, arity: 2, before: None, after: Some(heads[1]), out: None, docs: None, counts: None },
            Bind { sym: g, arity: 3, before: None, after: None, out: Some(0), docs: None, counts: None },
        ];
        let runs = crate::trace::open_runs(&mut fx.dir, &gshape, keys as usize);
        let work = cross_file(&fx.ops, &mut fx.dir, &ch, &binds, &[gshape], &[runs], select, true, None).unwrap();
        fx.dir.release(runs);
        for mut t in traces {
            t.clear(&mut fx.dir);
        }
        work.rows_read
    };
    let (rank, range) = ([read(&mut fx, 40, true), read(&mut fx, 80, true)], [read(&mut fx, 40, false), read(&mut fx, 80, false)]);
    eprintln!("rows read at 40 keys and 80: the rank form {rank:?}, the range form {range:?}");
    assert!(range[1] >= 7 * range[0] / 2, "the range form's rows read grow as the keys' square: {range:?}");
    assert!(rank[1] <= 2 * rank[0] + 4, "the rank form's grow as the keys: {rank:?}");
    assert!(rank[1] < range[1] / 10, "at 80 keys, the rank form reads a tenth of the range form's: {rank:?} {range:?}");
}

/// S5's choice: `plan_order` prices a rank's cold run in its two forms over its inputs (`b` and the context `C`, each
/// `groups` groups of `keys` keys) and writes the cheaper (`AR_FORM`): the rank form over one group of 200 keys (the
/// range form's walks about 200²/2 rows, the rank form's 200 bindings and 200 binary searches), the range form over 200
/// groups of one key (a probe and a row each, against the rank form's fold and searches).
#[test]
fn the_planner_takes_a_ranks_form_by_its_groups() {
    use rerail_delta_twins::chains::{AGG_C, AR_FORM, CH_AGGS_AT, FORM_RANK, ME_BINDS, ME_PRICE, ME_ROWS, MEMO_AT, MEMO_ENTRY, agg_rel, agg_word, list};
    let form = |groups: i64, keys: i64| -> u32 {
        let mut fx = Fx::new();
        let ch = lowered(&mut fx, &[("rank.rerail", "r(x, j, n) :- b(x, j), n = count : { b(x, i), i < j }.\n")]);
        let rows: Vec<(Vec<i64>, i32)> = (0..groups).flat_map(|g| (0..keys).map(move |k| (vec![g, k], 1))).collect();
        let mut traces = [Trace::new(&pair()).unwrap(), Trace::new(&pair()).unwrap()];
        let heads: Vec<BlockId> = traces.iter_mut().map(|t| push_layer(&fx.ops, &mut fx.dir, t, &rows).unwrap()).collect();
        let binds = [
            Bind { sym: fx.s("b") as u32, arity: 2, before: None, after: Some(heads[0]), out: None, docs: None, counts: None },
            Bind { sym: agg_rel(0, 0, AGG_C), arity: 2, before: None, after: Some(heads[1]), out: None, docs: None, counts: None },
        ];
        let rels = crate::wave::rels_block(&mut fx.dir, &binds, &[], Select { stratum: None, part: rerail_delta_twins::chains::PART_BODY }).unwrap();
        crate::chains::plan_order(&fx.ops, &mut fx.dir, &ch, rels, 0, false).unwrap();
        let l = fx.dir.read("the chains and memo", &[ch.block, ch.memo]).unwrap();
        let (b, memo) = (l.block(0), l.block(1));
        let lines: Vec<String> = list(b, CH_AGGS_AT)
            .map(|x| {
                let e = MEMO_AT + MEMO_ENTRY * x as usize;
                let w = |at: usize| rerail_blocks::gens::word::<u64>(memo, e + at);
                format!("{x}: price {} binds {} rows₀ {}", w(ME_PRICE), w(ME_BINDS), rerail_blocks::gens::word::<u32>(memo, e + ME_ROWS))
            })
            .collect();
        let f = agg_word(b, 0, 0, AR_FORM);
        eprintln!("{groups} groups of {keys} keys: form {f}; {lines:?}");
        f
    };
    assert_eq!(form(1, 200), FORM_RANK, "one group of 200 keys: the rank form");
    assert_eq!(form(200, 1), 0, "200 groups of one key: the range form");
}

/// Every `min` or `max` aggregate's window room (`cap₀`) in the chain block set to `cap0` (R14, S4c's tests: a room of
/// 2 crosses the window in a few rows), written into its record where the lowering put it.
fn window_room(dir: &crate::dir::Directory, ch: &Chains, items: &[(usize, usize)], cap0: u32) {
    let b = dir.block(ch.block).expect("the chain block");
    let mut w = rerail_blocks::region::pin_block(&b, "the chain block", true).expect("a write pin");
    let bytes = w.bytes_mut().expect("a write pin");
    for &(item, a) in items {
        rerail_delta_twins::chains::set_agg_word(bytes, item, a, rerail_delta_twins::chains::AR_CAP0, cap0);
    }
}

/// Each group's extreme of `live`'s pairs `(x, y)`: `min` (`least`) or `max`.
fn extremes(live: &BTreeSet<Vec<i64>>, least: bool) -> BTreeSet<Vec<i64>> {
    let mut g = std::collections::BTreeMap::<i64, i64>::new();
    for r in live {
        let e = g.entry(r[0]).or_insert(r[1]);
        *e = if least { (*e).min(r[1]) } else { (*e).max(r[1]) };
    }
    g.into_iter().map(|(x, v)| vec![x, v]).collect()
}

/// S4c's check of `group` for `min` and `max`: rule `src`'s bodies' stage, its window's room 2, over chains of edits
/// of `b` (groups of up to five values: windows filled past their room, emptied with values past them, rederived at
/// twice their room), every law kept (L1 to L5: the cache dropped at a step, rebuilt from the before states), its cold
/// rows each group's extreme.
fn windows_keep_the_laws(src: &str, least: bool) {
    let mut fx = Fx::new();
    let ch = lowered(&mut fx, &[("agg.rerail", src)]);
    assert_eq!((ch.answer.single, ch.answer.refused, ch.answer.derives), (0, 0, 1), "a cross-file rule, its seeded body chain");
    window_room(&fx.dir, &ch, &[(0, 0)], 2);
    let g = rerail_delta_twins::chains::agg_rel(0, 0, rerail_delta_twins::chains::AGG_G);
    let select = Select { stratum: None, part: rerail_delta_twins::chains::PART_BODY };
    let op: Cross<AggBodies> = Cross { chains: ch, ins: vec![fx.s("b") as u32], outs: vec![g], docs: None, counts: vec![None], select, ports: core::marker::PhantomData };
    let mut bench = crate::contract::Bench { ops: fx.ops, dir: fx.dir, blobs: fx.blobs };
    for seed in 0..6 {
        let chain = fact_chain(seed, 1, 12);
        for drop_at in [1, 3] {
            let (mut ins, heads) = crate::contract::inputs_of(&mut bench, &[pair()], &chain).unwrap();
            cold_rows_are(&op, &mut bench, &ins, &heads, &chain, |live| vec![extremes(&live[0], least)]);
            let globals = vec![Vec::new(); heads.len()];
            if let Err(b) = crate::contract::harness_on(&op, &mut bench, &mut ins, &heads, &globals, drop_at, None) {
                panic!("seed {seed}, cache dropped at {drop_at}: {b:?}");
            }
        }
    }
}

#[test]
fn a_min_windows_its_groups_and_keeps_the_laws() {
    windows_keep_the_laws("p(x, m) :- a(x), m = min y : { b(x, y) }.\n", true);
}

#[test]
fn a_max_windows_its_groups_and_keeps_the_laws() {
    windows_keep_the_laws("p(x, m) :- a(x), m = max y : { b(x, y) }.\n", false);
}

/// S4c's named cases through the stages (bodies, then the rule's own), the window's room 2, for `min` (`least`) or
/// `max` (the values mirrored): a cold build past the room (group 1's six values, group 2's three); the extreme removed
/// and the next read; the extreme removed `cap + 1` times (the window emptied with values past it: a rederive at room
/// 4, then the next read from it); a value past the window added and taken away (`n` alone moves); a group emptied and
/// started again; a key of `a` taken away; then the identity.
fn windows_through_stages(src: &str, least: bool) {
    use crate::contract::Wire;
    let mut fx = Fx::new();
    let ch = lowered(&mut fx, &[("agg.rerail", src)]);
    window_room(&fx.dir, &ch, &[(0, 0)], 2);
    let (a, b, p) = (fx.s("a") as u32, fx.s("b") as u32, fx.s("p") as u32);
    let g = rerail_delta_twins::chains::agg_rel(0, 0, rerail_delta_twins::chains::AGG_G);
    let bodies: Cross<AggBodies> = part_of(&ch, vec![b], vec![g], vec![None], rerail_delta_twins::chains::PART_BODY);
    let own: Cross<AggOwn> = part_of(&ch, vec![a, g], vec![p], vec![None], rerail_delta_twins::chains::PART_RULE);
    let v = |y: i64| if least { y } else { -y };
    let row = |x: i64, y: Option<i64>, s: i32| (y.map_or(vec![x], |y| vec![x, v(y)]), s);
    let chain: crate::contract::Chain = vec![
        vec![vec![row(1, None, 1), row(2, None, 1)], (5..=10).map(|y| row(1, Some(y), 1)).chain((1..=3).map(|y| row(2, Some(y), 1))).collect()],
        vec![vec![], vec![row(1, Some(5), -1)]],
        vec![vec![], vec![row(1, Some(6), -1)]],
        vec![vec![], vec![row(1, Some(7), -1)]],
        vec![vec![], vec![row(2, Some(9), 1)]],
        vec![vec![], vec![row(2, Some(9), -1)]],
        vec![vec![], (1..=3).map(|y| row(2, Some(y), -1)).collect()],
        vec![vec![], vec![row(2, Some(4), 1)]],
        vec![vec![row(1, None, -1)], vec![]],
        vec![vec![], vec![]],
    ];
    let mut bench = crate::contract::Bench { ops: fx.ops, dir: fx.dir, blobs: fx.blobs };
    let mut stages: Vec<Box<dyn crate::contract::Stage + '_>> = vec![Box::new(crate::contract::Staged::new(&bodies, &mut bench.dir).unwrap()), Box::new(crate::contract::Staged::new(&own, &mut bench.dir).unwrap())];
    let wires = vec![vec![Wire::Input(1)], vec![Wire::Input(0), Wire::Stage(0, 0)]];
    stages_give(&mut bench, &mut stages, &wires, &[cols(1), pair()], &chain, &|live| {
        let g = extremes(&live[1], least);
        live[0].iter().filter_map(|x| g.iter().find(|r| r[0] == x[0]).cloned()).collect()
    });
}

#[test]
fn a_mins_stages_give_its_rules_rows() {
    windows_through_stages("p(x, m) :- a(x), m = min y : { b(x, y) }.\n", true);
}

#[test]
fn a_maxs_stages_give_its_rules_rows() {
    windows_through_stages("p(x, m) :- a(x), m = max y : { b(x, y) }.\n", false);
}
