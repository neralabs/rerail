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
    let mut fx = Fx::new();
    let d = fx.doc(crate::L0, "bootstrap-l0.rerail");
    let p2 = fx.rows(&d, 1).unwrap();
    let mut heads = [None; 8];
    for (k, rs) in p2.iter().enumerate().filter(|(_, rs)| !rs.is_empty()) {
        let mut t = Trace::new(&shape(k)).unwrap();
        let pairs: Vec<(&[i64], i32)> = rs.iter().map(|r| (&r[..], 1)).collect();
        heads[k] = Some(push_layer(&fx.ops, &mut fx.dir, &mut t, &pairs).unwrap());
    }
    let ch = chains(&fx.ops, &mut fx.dir, &heads, fx.atoms.0).unwrap();
    assert_eq!((ch.answer.single, ch.answer.unported), (13, 0), "l0's thirteen single-file rules, each its chain");
    let doc = crate::k0::K0Doc { module: 1, src: fx.place(&d.ids.source), tape: fx.place(&d.ids.tape), syms: fx.place(&d.syms).block };
    let docs = crate::k0::DocsIn::of(&fx.ops, &mut fx.dir, &[doc]).unwrap();
    let lang = crate::intern::language(&fx.ops, &mut fx.dir).unwrap();
    let runs: [BlockId; 8] = core::array::from_fn(|k| Trace::new(&shape(k)).unwrap().open(&mut fx.dir, p2[k].len() + 64));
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
        assert_eq!(got, p2[k], "{}: P2's rows", RELATIONS[k].0);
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
    let heads: [Option<BlockId>; 8] = l1.heads().try_into().unwrap();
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

/// Two cross-file rules over two input relations (J3: the Rebuild Plan's §10, step 1): a self-join, and a join with a
/// filter.
const TWO_RULES: &str = "two(x, z) :- edge(x, y), edge(y, z).\ntagged(x, t) :- edge(x, y), label(y, t), t != 3.\n";

/// `TWO_RULES`' ports: `edge` and `label` in, `two` and `tagged` out, each two columns.
struct TwoRules;

fn pair() -> rerail_blocks::layer::Shape {
    rerail_blocks::layer::Shape::run(vec![rerail_blocks::layer::ColType::I64; 2], vec![0, 1], None)
}

impl crate::contract::PortSet for TwoRules {
    const INS: usize = 2;
    const GLOBALS: usize = 0;
    const OUTS: usize = 2;

    fn ports() -> crate::contract::Ports {
        use crate::contract::{Port, Ports};
        Ports { ins: vec![Port { name: "edge", shape: pair() }, Port { name: "label", shape: pair() }], globals: Vec::new(), outs: vec![Port { name: "two", shape: pair() }, Port { name: "tagged", shape: pair() }] }
    }
}

/// The program of `docs` lowered into its chains on `fx`: its K-form read by L1, then `chains`.
fn lowered(fx: &mut Fx, docs: &[(&str, &str)]) -> Chains {
    let mut rows: [Vec<Vec<i64>>; 8] = Default::default();
    for (k, &(path, src)) in docs.iter().enumerate() {
        let d = fx.doc(src, path);
        for (r, got) in fx.rows(&d, k as i64 + 1).unwrap().into_iter().enumerate() {
            rows[r].extend(got);
        }
    }
    let mut heads = [None; 8];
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

/// J3's check: two rules over a few facts as a delta operator, its every law (L1 against the reference, L2, L3 against
/// a cold run, L4, L5) over chains of fact edits, its cache dropped at several steps.
#[test]
fn two_rules_over_a_few_facts_keep_the_laws() {
    let mut fx = Fx::new();
    let ch = lowered(&mut fx, &[("two.rerail", TWO_RULES)]);
    assert_eq!((ch.answer.single, ch.answer.refused), (0, 0), "both rules cross-file");
    let op: Cross<TwoRules> = Cross { chains: ch, ins: vec![fx.s("edge") as u32, fx.s("label") as u32], outs: vec![fx.s("two") as u32, fx.s("tagged") as u32], docs: None, ports: core::marker::PhantomData };
    let mut bench = crate::contract::Bench { ops: fx.ops, dir: fx.dir, blobs: fx.blobs };
    for seed in 0..4 {
        let chain = fact_chain(seed, 2, 10);
        for drop_at in [1, 3] {
            let (mut ins, heads) = crate::contract::inputs_of(&mut bench, &[pair(), pair()], &chain).unwrap();
            // The cold rows against the rules joined here, at every state.
            cold_rows_are(&op, &mut bench, &ins, &heads, &chain, |live| {
                let (edge, label) = (&live[0], &live[1]);
                let two = edge.iter().flat_map(|a| edge.iter().filter(move |b| b[0] == a[1]).map(move |b| vec![a[0], b[1]])).collect();
                let tagged = edge.iter().flat_map(|a| label.iter().filter(move |b| b[0] == a[1] && b[1] != 3).map(move |b| vec![a[0], b[1]])).collect();
                vec![two, tagged]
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

/// `k_order`'s ports: `boot(path, k)` and the document set in, `k_order(d, k)` out.
struct Order;

fn boot_shape() -> rerail_blocks::layer::Shape {
    use rerail_blocks::layer::{ColType, IndexSpec, Shape};
    let mut s = Shape::run(vec![ColType::I32, ColType::I32], vec![0, 1], None);
    s.indexes = vec![IndexSpec::Hash(vec![0]), IndexSpec::Hash(vec![1])];
    s
}

impl crate::contract::PortSet for Order {
    const INS: usize = 2;
    const GLOBALS: usize = 0;
    const OUTS: usize = 1;

    fn ports() -> crate::contract::Ports {
        use crate::contract::{Port, Ports};
        Ports { ins: vec![Port { name: "boot", shape: boot_shape() }, Port { name: "doc", shape: crate::l1::tape_shape() }], globals: Vec::new(), outs: vec![Port { name: "k_order", shape: shape(7) }] }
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
    let op: Cross<Order> = Cross { ins: vec![fx.s("boot") as u32, fx.s("doc") as u32], outs: vec![fx.s("k_order") as u32], docs: Some(1), chains: ch, ports: core::marker::PhantomData };
    let mut bench = crate::contract::Bench { ops: fx.ops, dir: fx.dir, blobs: fx.blobs };
    for drop_at in [1, 4] {
        let (mut ins, heads) = crate::contract::inputs_of(&mut bench, &[boot_shape(), crate::l1::tape_shape()], &chain).unwrap();
        cold_rows_are(&op, &mut bench, &ins, &heads, &chain, |live| {
            vec![live[0].iter().flat_map(|b| live[1].iter().filter(move |t| t[crate::l1::TAPE_PATH] == b[0]).map(move |t| vec![t[0], b[1]])).collect()]
        });
        let globals = vec![Vec::new(); heads.len()];
        if let Err(b) = crate::contract::harness_on(&op, &mut bench, &mut ins, &heads, &globals, drop_at, None) {
            panic!("cache dropped at {drop_at}: {b:?}");
        }
    }
}
