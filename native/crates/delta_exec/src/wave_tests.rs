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
