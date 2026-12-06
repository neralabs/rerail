//! B2's checks (*0736: Operations* §7, §10; P§1, P§11–§12): a trace of random runs against a brute-force set, its
//! states and changes read where the layers lie; the committed state readable while the next layer is written; a
//! change's partitions in its size; compose and invert; the sketches; consolidate's refusals; a roll-up, and the
//! merged generations let go (a referenced generation lives until its referrer is rolled up); the same layer at
//! every tiling and order.

use super::*;
use crate::op::{Status, Tiling};
use rerail_blocks::bistate::{ColumnIndex, Read, States, check};
use rerail_blocks::layer::{ColType, RunsW};
use rerail_blocks::ids::RowId;
use rerail_blocks::layer::mix;
use std::collections::BTreeSet;

type Rows = BTreeSet<Vec<i64>>;

/// Three columns: a partition (32 bits), a 64-bit value, a 32-bit value; sorted partition first.
fn shape() -> Shape {
    Shape::run(vec![ColType::I32, ColType::I64, ColType::I32], vec![0, 1, 2], Some(0))
}

/// A trace that keeps a layer a run (`RollUp::Never`): its tests read every state it was at, each a head kept.
fn setup() -> (crate::op::Runner, Directory, Trace) {
    setup_of(&shape())
}

fn setup_of(s: &Shape) -> (crate::op::Runner, Directory, Trace) {
    let reg = crate::op::Runner::new().unwrap();
    (reg, Directory::default(), Trace::new(s).unwrap().with_roll_up(RollUp::Never))
}

fn rng(seed: u64) -> impl FnMut() -> u64 {
    let mut z = seed;
    move || {
        z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
        mix(z)
    }
}

/// A run's δ runs: `pairs` pushed by a writer, in the order given.
fn runs(dir: &mut Directory, t: &Trace, pairs: &[(Vec<i64>, i32)]) -> BlockId {
    let id = t.open(dir, pairs.len());
    let pin = dir.runs_pin(id, t.shape(), "writer").unwrap();
    let w = RunsW::new(&pin);
    for (r, d) in pairs {
        w.push(r, *d).expect("room");
    }
    id
}

fn row(s: &impl Read, id: RowId) -> Vec<i64> {
    ColumnIndex::all(s.arity()).map(|c| s.get(id, c)).collect()
}

fn rows_of(s: &impl Read) -> Rows {
    s.scan().map(|id| row(s, id)).collect()
}

/// A random run against `set`: some rows gone, some new rows added, and a new row added and taken back (+1, −1).
fn random_run(r: &mut impl FnMut() -> u64, set: &Rows) -> (Vec<(Vec<i64>, i32)>, Rows) {
    let mut next = set.clone();
    let mut pairs = Vec::new();
    for x in set.iter() {
        if r().is_multiple_of(4) {
            pairs.push((x.clone(), -1));
            next.remove(x);
        }
    }
    for _ in 0..(r() % 300 + 1) {
        let x = vec![(r() % 7) as i64, (r() % 100_000) as i64 - 50_000, (r() % 1000) as i64];
        if !set.contains(&x) && next.insert(x.clone()) {
            pairs.push((x, 1));
        }
    }
    let undo = vec![99, 1, 1];
    if !set.contains(&undo) && !next.contains(&undo) {
        pairs.push((undo.clone(), 1));
        pairs.push((undo, -1));
    }
    // The writers' order: shuffled.
    for i in (1..pairs.len()).rev() {
        pairs.swap(i, (r() % (i as u64 + 1)) as usize);
    }
    (pairs, next)
}

/// `random_run`, and the cases a chain's dedup is for: rows held killed and added again in the same run (no change),
/// and rows killed in an earlier round added back (`gone_before`: each one's dead copy lies in a layer below, and the
/// new one is live).
fn random_run_with_history(r: &mut impl FnMut() -> u64, set: &Rows, gone_before: &Rows) -> (Vec<(Vec<i64>, i32)>, Rows) {
    let (mut pairs, mut next) = random_run(r, set);
    for x in set.iter() {
        if next.contains(x) && r().is_multiple_of(9) {
            pairs.push((x.clone(), -1));
            pairs.push((x.clone(), 1));
        }
    }
    for x in gone_before.iter() {
        if !set.contains(x) && !next.contains(x) && r().is_multiple_of(3) {
            pairs.push((x.clone(), 1));
            next.insert(x.clone());
        }
    }
    for i in (1..pairs.len()).rev() {
        pairs.swap(i, (r() % (i as u64 + 1)) as usize);
    }
    (pairs, next)
}

fn parts_of(rows: &Rows) -> BTreeSet<i64> {
    rows.iter().map(|x| x[0]).collect()
}

/// The partitions whose rows differ between two sets.
fn changed(a: &Rows, b: &Rows) -> Vec<i64> {
    let mut p: Vec<i64> = a.symmetric_difference(b).map(|x| x[0]).collect();
    p.sort();
    p.dedup();
    p
}

/// A random chain of runs against a brute-force set: each state's rows, each change's rows gone and added and its
/// counts, each partition restricted, the changed partitions, a probe, the sketches' counts, at varied tilings.
#[test]
fn a_random_trace_reads_as_its_set() {
    // The rebuild plan's B2: "24 rounds of pushes and kills, 7 seeds".
    std::thread::scope(|sc| {
        for seed in [42, 7, 13, 99, 1234, 5, 77] {
            sc.spawn(move || random_trace(&shape(), seed, 24));
        }
    });
}

fn random_trace(s: &Shape, seed: u64, rounds: usize) {
    let (reg, mut dir, mut t) = setup_of(s);
    let mut r = rng(seed);
    let mut sets: Vec<Rows> = vec![Rows::new()];
    let mut heads: Vec<Option<BlockId>> = vec![None];
    let mut gone_before = Rows::new();
    let tilings = [Tiling::WHOLE, Tiling { tile: 1, seed: 9 }, Tiling { tile: 5, seed: 0 }, Tiling { tile: 2, seed: 4 }];
    for step in 0..rounds {
        let set = sets.last().unwrap().clone();
        let (pairs, next) = random_run_with_history(&mut r, &set, &gone_before);
        gone_before.extend(set.difference(&next).cloned());
        let id = runs(&mut dir, &t, &pairs);
        let h = t.consolidate(&reg, &mut dir, id, tilings[step % tilings.len()]).map(|h| h.expect("a head")).unwrap_or_else(|e| panic!("seed {seed}, step {step}: {e}"));
        sets.push(next);
        heads.push(Some(h));
    }
    let l = t.read(&dir, &[t.head()]).unwrap();
    let table = l.table();
    for (k, set) in sets.iter().enumerate() {
        let s = t.state(&table, heads[k]).unwrap();
        assert_eq!(&rows_of(&s), set, "seed {seed}: state {k} is its set");
        for p in parts_of(set).into_iter().chain([3, 99]) {
            let want: Rows = set.iter().filter(|x| x[0] == p).cloned().collect();
            assert_eq!(rows_of(&rerail_blocks::bistate::States::restrict(&s, p)), want, "seed {seed}: state {k}, partition {p}");
        }
        if let Some(x) = set.iter().next() {
            let cols: Vec<ColumnIndex> = ColumnIndex::all(3).collect();
            let found: Vec<RowId> = s.matching(&cols, x).collect();
            assert_eq!(found.len(), 1, "a probe finds the one live row");
            assert_eq!(&row(&s, found[0]), x);
        }
        for c in ColumnIndex::all(3) {
            let st = s.stats(c);
            assert_eq!(st.rows, set.len() as u64, "seed {seed}: state {k}: the sketch counts the live rows");
            let ndv = set.iter().map(|x| x[c.get()]).collect::<BTreeSet<_>>().len() as f64;
            // Exact while the sketch keeps exact counts; past them a HyperLogLog's, about 6.5% off (the sketch's own
            // test allows 20%).
            assert!((st.ndv as f64 - ndv).abs() <= 0.2 * ndv, "state {k}: the sketch's distinct values, {} against {ndv}", st.ndv);
            if let Some(m) = set.iter().map(|x| x[c.get()]).min() {
                assert!(st.min <= m, "the sketch's min bounds the live rows'");
            }
        }
    }
    // Each round's change from the one before (its before the previous state), and changes across several layers.
    for k in 1..sets.len() {
        let spans = [k - 1, k.saturating_sub(6)];
        for j in spans.into_iter().collect::<BTreeSet<_>>() {
            let b = t.change(&table, heads[j], heads[k]).unwrap();
            check(&b);
            let gone: Rows = b.gone().map(|id| row(b.before().unwrap(), id)).collect();
            let added: Rows = b.added().map(|id| row(b.after(), id)).collect();
            assert_eq!(b.counts(), (gone.len(), added.len()));
            // A round's change (a trace's two states) is the least one. A change across several layers is by id: a
            // row killed in one and added back in a later one is gone under its old id and added under its new one,
            // the same values; by value, the two cancel.
            let back: Rows = gone.intersection(&added).cloned().collect();
            if j == k - 1 {
                // `bistate::is_least`, by the values' sets: no row gone has the values of a row added.
                assert!(back.is_empty(), "seed {seed}: {j}→{k} is the least change");
            }
            assert!(back.iter().all(|x| sets[j].contains(x) && sets[k].contains(x)), "seed {seed}: {j}→{k}: a row gone and added is live at both");
            assert_eq!(gone.difference(&back).cloned().collect::<Rows>(), sets[j].difference(&sets[k]).cloned().collect::<Rows>(), "seed {seed}: {j}→{k}: gone");
            assert_eq!(added.difference(&back).cloned().collect::<Rows>(), sets[k].difference(&sets[j]).cloned().collect::<Rows>(), "seed {seed}: {j}→{k}: added");
            let mut ps = Vec::new();
            b.changed_parts(&mut |p| ps.push(p));
            ps.sort();
            // The partitions changed by digest: a row gone and back moves its partition's digest by nothing.
            assert_eq!(ps, changed(&sets[j], &sets[k]), "seed {seed}: {j}→{k}: the changed partitions");
            // Each partition's restriction, of each round's change (a span's is the same read over more layers).
            if j + 1 < k {
                continue;
            }
            for p in parts_of(&sets[j]).union(&parts_of(&sets[k])) {
                let rb = b.restrict(*p);
                check(&rb);
                let want = sets[k].iter().filter(|x| x[0] == *p).count() + sets[j].iter().filter(|x| x[0] == *p).count();
                let (g, a) = rb.counts();
                assert!(g + a <= want, "a restriction's change is within its partition");
            }
        }
    }
}

/// A delta on the chain (AD-004): `pairs` pushed by a writer into a runs block, which refers to the head below it and
/// is frozen (a delta that is a before is written no more). Its block, the chain's new head.
fn delta(reg: &crate::op::Runner, dir: &mut Directory, t: &Trace, below: Option<BlockId>, pairs: &[(Vec<i64>, i32)]) -> BlockId {
    let id = runs(dir, t, pairs);
    if let Some(b) = below {
        reg.refer(dir, id, &[(b, BODY_AT)]).unwrap();
    }
    dir.freeze(id).unwrap();
    id
}

/// AD-004 step 1: a random chain of layers, then deltas stacked on them (runs blocks as their writers left them, read
/// by their value index), reads as its set at every state: each state's rows, each partition restricted, a probe, and
/// each change between two states (L1, its rows gone and added, the least one between neighbours, its partitions).
#[test]
fn a_chain_of_layers_and_deltas_reads_as_its_set() {
    std::thread::scope(|sc| {
        for seed in [42, 7] {
            sc.spawn(move || layers_and_deltas(seed, 4, 5));
        }
        // Deltas alone: a chain no layer is under.
        sc.spawn(move || layers_and_deltas(3, 0, 5));
    });
}

fn layers_and_deltas(seed: u64, layers: usize, deltas: usize) {
    let (reg, mut dir, mut t) = setup();
    let mut r = rng(seed);
    let mut sets: Vec<Rows> = vec![Rows::new()];
    let mut heads: Vec<Option<BlockId>> = vec![None];
    let mut gone_before = Rows::new();
    for step in 0..layers + deltas {
        let set = sets.last().unwrap().clone();
        let (pairs, next) = random_run_with_history(&mut r, &set, &gone_before);
        gone_before.extend(set.difference(&next).cloned());
        let h = if step < layers {
            let id = runs(&mut dir, &t, &pairs);
            t.consolidate(&reg, &mut dir, id, Tiling::WHOLE).map(|h| h.expect("a head")).unwrap_or_else(|e| panic!("seed {seed}, step {step}: {e}"))
        } else {
            delta(&reg, &mut dir, &t, *heads.last().unwrap(), &pairs)
        };
        sets.push(next);
        heads.push(Some(h));
    }
    let l = t.read(&dir, &[*heads.last().unwrap()]).unwrap();
    let table = l.table();
    for (k, set) in sets.iter().enumerate() {
        let s = t.state(&table, heads[k]).unwrap();
        assert_eq!(&rows_of(&s), set, "seed {seed}: state {k} is its set");
        assert_eq!(s.scan().count(), set.len(), "seed {seed}: state {k}: a scan gives each row once");
        let live = (0..Read::end(&s).get()).filter(|&i| Read::live(&s, RowId::new(i))).count();
        assert_eq!(live, set.len(), "seed {seed}: state {k}: its live ids are its rows");
        for p in parts_of(set).into_iter().chain([3, 99]) {
            let want: Rows = set.iter().filter(|x| x[0] == p).cloned().collect();
            assert_eq!(rows_of(&States::restrict(&s, p)), want, "seed {seed}: state {k}, partition {p}");
            assert_eq!(States::restrict(&s, p).scan().count(), want.len(), "seed {seed}: state {k}, partition {p}: each row once");
        }
        let cols: Vec<ColumnIndex> = ColumnIndex::all(3).collect();
        for x in set.iter().step_by(17) {
            let found: Vec<RowId> = s.matching(&cols, x).collect();
            assert_eq!(found.len(), 1, "seed {seed}: state {k}: a probe finds the one live row {x:?}");
            assert_eq!(&row(&s, found[0]), x);
        }
        for x in gone_before.iter().filter(|x| !set.contains(*x)).take(20) {
            assert_eq!(s.matching(&cols, x).count(), 0, "seed {seed}: state {k}: a probe finds no gone row {x:?}");
        }
    }
    for k in 1..sets.len() {
        for j in [k - 1, k.saturating_sub(4), 0].into_iter().collect::<BTreeSet<_>>() {
            let b = t.change(&table, heads[j], heads[k]).unwrap();
            check(&b);
            let gone: Rows = b.gone().map(|id| row(b.before().unwrap(), id)).collect();
            let added: Rows = b.added().map(|id| row(b.after(), id)).collect();
            assert_eq!(b.counts(), (gone.len(), added.len()), "seed {seed}: {j}→{k}: its counts");
            let back: Rows = gone.intersection(&added).cloned().collect();
            if j + 1 == k {
                assert!(back.is_empty(), "seed {seed}: {j}→{k} is the least change");
            }
            assert_eq!(gone.difference(&back).cloned().collect::<Rows>(), sets[j].difference(&sets[k]).cloned().collect::<Rows>(), "seed {seed}: {j}→{k}: gone");
            assert_eq!(added.difference(&back).cloned().collect::<Rows>(), sets[k].difference(&sets[j]).cloned().collect::<Rows>(), "seed {seed}: {j}→{k}: added");
            let mut ps = Vec::new();
            b.changed_parts(&mut |p| ps.push(p));
            ps.sort();
            assert_eq!(ps, changed(&sets[j], &sets[k]), "seed {seed}: {j}→{k}: the changed partitions");
            if j + 1 == k {
                for p in parts_of(&sets[j]).union(&parts_of(&sets[k])) {
                    check(&b.restrict(*p));
                }
            }
        }
    }
    // The state's digest as a set: a delta's pairs' moves on its newest layer's.
    for (k, set) in sets.iter().enumerate() {
        let want = set.iter().fold(0u64, |a, x| a.wrapping_add(rerail_blocks::row_digest(x.iter().copied())));
        assert_eq!(t.state(&table, heads[k]).unwrap().state().digest(), want, "seed {seed}: state {k}'s digest is its set's");
    }
}

/// A fold (AD-004 step 2): the newest `count` members of the chain at `head` merged into one layer over `below` (a
/// layer: a fold takes every delta), as `Trace::roll_up` launches it; its room the members' items (a layer's rows and
/// kills, a delta's pairs). The new head.
fn fold(reg: &crate::op::Runner, dir: &mut Directory, t: &Trace, head: BlockId, count: u32, below: Option<BlockId>, tiling: Tiling) -> BlockId {
    let items: usize = {
        let l = t.read(dir, &[Some(head)]).unwrap();
        let table = l.table();
        let s = t.state(&table, Some(head)).unwrap().state();
        s.members().take(count as usize).map(|(_, m)| m.n() + m.layer().map_or(0, |l| l.kills().len())).sum()
    };
    let out = dir.make_placed(t.shape().placement, kind::FACTS, out_bytes(items), layer_room(t.shape(), items)).unwrap();
    if let Some(b) = below {
        dir.refer(out, b, BODY_AT).unwrap();
    }
    let scratch = scratch_slot(dir, items);
    let mut params = [0u8; MergeP::SIZE];
    MergeP { head: head.0, count, below: below.map_or(NONE, |b| b.0), below_at: BODY_AT as u32, sym: 0 }.write(&mut params);
    let pat = dir.make(kind::CONTROL, 8);
    reg.run(dir, &MERGE, &[head, out, scratch, pat], &params, tiling).unwrap_or_else(|e| panic!("a fold of {count}: {e}"));
    dir.release(scratch);
    dir.release(pat);
    dir.freeze(out).unwrap();
    out
}

/// AD-004 step 2: a random chain of layers, then deltas on them, folded at every depth (every delta, and none or
/// more of the layers below them), at varied tilings: each fold's state is the newest set, its rows one layer over the
/// layers it kept, and the change from each kept state to it is the sets' (L1).
#[test]
fn a_fold_of_deltas_and_layers_reads_as_before_it() {
    std::thread::scope(|sc| {
        for seed in [42, 7] {
            sc.spawn(move || folds(seed, 3, 4));
        }
        sc.spawn(move || folds(3, 0, 4));
    });
}

fn folds(seed: u64, layers: usize, deltas: usize) {
    let (reg, mut dir, mut t) = setup();
    let mut r = rng(seed);
    let mut sets: Vec<Rows> = vec![Rows::new()];
    let mut heads: Vec<Option<BlockId>> = vec![None];
    let mut gone_before = Rows::new();
    for step in 0..layers + deltas {
        let set = sets.last().unwrap().clone();
        let (pairs, next) = random_run_with_history(&mut r, &set, &gone_before);
        gone_before.extend(set.difference(&next).cloned());
        let h = if step < layers {
            let id = runs(&mut dir, &t, &pairs);
            t.consolidate(&reg, &mut dir, id, Tiling::WHOLE).map(|h| h.expect("a head")).unwrap()
        } else {
            delta(&reg, &mut dir, &t, *heads.last().unwrap(), &pairs)
        };
        sets.push(next);
        heads.push(Some(h));
    }
    let head = heads.last().unwrap().unwrap();
    let tilings = [Tiling::WHOLE, Tiling { tile: 1, seed: 9 }, Tiling { tile: 5, seed: 0 }];
    for kept in 0..=layers {
        let count = (layers + deltas - kept) as u32;
        let out = fold(&reg, &mut dir, &t, head, count, heads[kept], tilings[kept % tilings.len()]);
        let l = t.read(&dir, &[Some(out)]).unwrap();
        let table = l.table();
        let s = t.state(&table, Some(out)).unwrap();
        assert_eq!(&rows_of(&s), sets.last().unwrap(), "seed {seed}: a fold over {kept} layers is the newest set");
        assert_eq!(s.scan().count(), sets.last().unwrap().len(), "seed {seed}: a fold over {kept}: each row once");
        assert_eq!(s.state().members().count(), kept + 1, "seed {seed}: one layer over the {kept} kept");
        assert!(s.state().members().all(|(_, m)| m.layer().is_some()), "seed {seed}: a fold leaves layers only");
        let want = sets.last().unwrap().iter().fold(0u64, |a, x| a.wrapping_add(rerail_blocks::row_digest(x.iter().copied())));
        assert_eq!(s.state().digest(), want, "seed {seed}: a fold's digest is its set's");
        let b = t.change(&table, heads[kept], Some(out)).unwrap();
        check(&b);
        let gone: Rows = b.gone().map(|id| row(b.before().unwrap(), id)).collect();
        let added: Rows = b.added().map(|id| row(b.after(), id)).collect();
        assert!(gone.is_disjoint(&added), "seed {seed}: a fold over {kept} is the least change from it");
        assert_eq!(gone, sets[kept].difference(sets.last().unwrap()).cloned().collect::<Rows>(), "seed {seed}: {kept}: gone");
        assert_eq!(added, sets.last().unwrap().difference(&sets[kept]).cloned().collect::<Rows>(), "seed {seed}: {kept}: added");
        drop(l);
        dir.release(out);
    }
}

/// P§1: compose and invert. Two changes in turn compose to the change across both; a change then its inverse is the
/// identity; an inverse swaps gone and added.
#[test]
fn changes_compose_and_invert() {
    let (reg, mut dir, mut t) = setup();
    let mut r = rng(5);
    let mut set = Rows::new();
    let mut heads = vec![None];
    for _ in 0..3 {
        let (pairs, next) = random_run(&mut r, &set);
        let id = runs(&mut dir, &t, &pairs);
        heads.push(Some(t.consolidate(&reg, &mut dir, id, Tiling::WHOLE).map(|h| h.expect("a head")).unwrap()));
        set = next;
    }
    let l = t.read(&dir, &[t.head()]).unwrap();
    let table = l.table();
    let ch = |a: usize, b: usize| t.change(&table, heads[a], heads[b]).unwrap();
    let ids = |b: &Bistate<_>| (b.gone().collect::<Vec<_>>(), b.added().collect::<Vec<_>>());
    let c = ch(1, 2).compose(ch(2, 3)).unwrap();
    check(&c);
    assert_eq!(ids(&c), ids(&ch(1, 3)), "1→2 then 2→3 is 1→3");
    assert!(ch(1, 2).compose(ch(1, 3)).is_err(), "a composed change starts where the first ends");
    let inv = ch(1, 3).invert();
    check(&inv);
    let (g, a) = ids(&ch(1, 3));
    assert_eq!(ids(&inv), (a, g), "the inverse swaps gone and added");
    let undo = ch(1, 3).compose(ch(1, 3).invert()).unwrap();
    check(&undo);
    assert!(undo.is_identity(), "a change and its undo compose to the identity");
    let cold = ch(0, 2).compose(ch(2, 3)).unwrap();
    check(&cold);
    assert_eq!(rows_of(cold.after()), set);
}

/// The committed state stays readable while the next layer is written: a reader's launch holds the head while a commit
/// runs over it, and reads the same rows after.
#[test]
fn the_committed_state_is_readable_while_the_next_is_written() {
    let (reg, mut dir, mut t) = setup();
    let mut r = rng(11);
    let (pairs, set) = random_run(&mut r, &Rows::new());
    let id = runs(&mut dir, &t, &pairs);
    let h1 = t.consolidate(&reg, &mut dir, id, Tiling::WHOLE).map(|h| h.expect("a head")).unwrap();
    let reader = t.read(&dir, &[Some(h1)]).unwrap();
    let (pairs, next) = random_run(&mut r, &set);
    let id = runs(&mut dir, &t, &pairs);
    let h2 = t.consolidate(&reg, &mut dir, id, Tiling { tile: 3, seed: 1 }).map(|h| h.expect("a head")).expect("a commit beside a reader of the state below");
    let table = reader.table();
    assert_eq!(rows_of(&t.state(&table, Some(h1)).unwrap()), set, "the reader's state is as it was");
    drop(reader);
    let l = t.read(&dir, &[Some(h2)]).unwrap();
    assert_eq!(rows_of(&t.state(&l.table(), Some(h2)).unwrap()), next);
}

/// consolidate refuses what is not a set change, into control, and the head stays: a row gone that is not live, a row
/// added that is, a row's diffs past ±1; a run that outgrew its runs block is refused with the size to rerun at.
#[test]
fn consolidate_refuses_what_is_not_a_set_change() {
    let (reg, mut dir, mut t) = setup();
    let id = runs(&mut dir, &t, &[(vec![1, 2, 3], 1), (vec![1, 2, 4], 1)]);
    let h = t.consolidate(&reg, &mut dir, id, Tiling::WHOLE).map(|h| h.expect("a head")).unwrap();
    for (pairs, why) in [
        (vec![(vec![1, 2, 5], -1)], "a row gone is not live"),
        (vec![(vec![1, 2, 3], 1)], "a row added is already live"),
        (vec![(vec![1, 2, 6], 1), (vec![1, 2, 6], 1)], "diffs sum past ±1"),
    ] {
        let id = runs(&mut dir, &t, &pairs);
        let e = t.consolidate(&reg, &mut dir, id, Tiling::WHOLE).map(|h| h.expect("a head")).unwrap_err();
        assert!(e.contains(why), "{e}");
        assert_eq!(t.head(), Some(h), "the head stays");
    }
    let id = t.open(&mut dir, 1);
    // Its room is the block's (AD-003 A4: at least the one asked).
    let room = dir.noted(id) as i64;
    {
        let pin = dir.runs_pin(id, t.shape(), "writer").unwrap();
        let w = RunsW::new(&pin);
        for k in 0..room {
            assert!(w.push(&[1, 1, 100 + k], 1).is_some());
        }
        assert!(w.push(&[1, 1, 2], 1).is_none(), "past its room a push is counted, not written");
        assert!(w.push(&[1, 1, 3], 1).is_none());
    }
    let e = t.consolidate(&reg, &mut dir, id, Tiling::WHOLE).map(|h| h.expect("a head")).unwrap_err();
    assert!(e.contains(&format!("rerun at {}", room + 2)), "{e}");
    let l = t.read(&dir, &[t.head()]).unwrap();
    assert_eq!(rows_of(&t.state(&l.table(), t.head()).unwrap()), [vec![1, 2, 3], vec![1, 2, 4]].into_iter().collect());
}

/// A roll-up merges the newest layers into one over the layer below them, with the same state, an add and its later
/// kill cancelled. A referenced generation lives until its referrer is rolled up; then it lives only while a reader
/// holds it.
#[test]
fn a_roll_up_merges_layers_and_lets_the_merged_generations_go() {
    let (reg, mut dir, mut t) = setup();
    let mut r = rng(77);
    let mut set = Rows::new();
    let mut heads = Vec::new();
    for _ in 0..4 {
        let (pairs, next) = random_run(&mut r, &set);
        let id = runs(&mut dir, &t, &pairs);
        heads.push(t.consolidate(&reg, &mut dir, id, Tiling::WHOLE).map(|h| h.expect("a head")).unwrap());
        set = next;
    }
    assert!(heads.iter().all(|&h| dir.alive(h)), "each generation lives: the head refers to the one below, and so on");
    let reader = t.read(&dir, &[Some(heads[3])]).unwrap();
    let m = t.roll_up(&reg, &mut dir, 3, Tiling { tile: 2, seed: 8 }).unwrap();
    assert_eq!(dir.refs(m), vec![heads[0]], "the merged layer refers to the layer below the merged ones");
    assert!(dir.alive(heads[0]));
    assert!(dir.alive(heads[3]) && dir.alive(heads[1]), "a reader holds the merged generations");
    drop(reader);
    dir.sweep();
    assert!(!dir.alive(heads[3]) && !dir.alive(heads[2]) && !dir.alive(heads[1]), "rolled up, nothing holds them");
    let l = t.read(&dir, &[Some(m)]).unwrap();
    let table = l.table();
    let s = t.state(&table, Some(m)).unwrap();
    assert_eq!(rows_of(&s), set, "the roll-up's state is the state it rolled up");
    let (_, layer) = s.layers().next().unwrap();
    assert!(layer.n() <= set.len() + rows_of(&t.state(&table, Some(heads[0])).unwrap()).len(), "adds and their kills cancelled");
    check(&t.change(&table, Some(heads[0]), Some(m)).unwrap());
    drop(l);
    let m2 = t.roll_up(&reg, &mut dir, 2, Tiling::WHOLE).unwrap();
    assert!(!dir.alive(heads[0]) && !dir.alive(m), "a referenced generation lives until its referrer is rolled up");
    let l = t.read(&dir, &[Some(m2)]).unwrap();
    assert_eq!(rows_of(&t.state(&l.table(), Some(m2)).unwrap()), set);
}

/// O§13 for consolidate: the same layer, by its facts, at two tilings and with its tiles in shuffled order: the
/// check a version is registered by.
#[test]
fn consolidate_writes_the_same_layer_at_every_tiling() {
    let mut reg = crate::op::Runner::new().unwrap();
    let mut r = rng(3);
    let (pairs, _) = random_run(&mut r, &Rows::new());
    let s = shape();
    let tiled = Version { status: Status::Default, ..Version::twin(reg.op(&CONSOLIDATE).unwrap(), "consolidate, tiled", rerail_delta_twins::trace::CONSOLIDATE, &PIPELINE) };
    let checked = reg.registry().check(&tiled, &consolidate_case(&s, &pairs), &[Tiling::WHOLE, Tiling { tile: 1, seed: 2 }, Tiling { tile: 4, seed: 6 }]).unwrap();
    reg.register(tiled, checked).unwrap();
}

/// A run block's trace refuses what the plan puts elsewhere, saying where: levels (Δfix, after L1), encodings other
/// than Open (a block that leaves its run), kept files and pinned slabs (after L1), the operator cache's retention
/// (B3) and History's named frontiers (two states). A partition not first in the order, or wider than 32 bits, is
/// refused.
#[test]
fn a_shape_the_plan_puts_elsewhere_is_refused_saying_where() {
    use rerail_blocks::layer::{Encoding, Retention};
    let refused = |f: &dyn Fn(&mut Shape), why: &str| {
        let mut s = shape();
        f(&mut s);
        let e = Trace::new(&s).err().unwrap();
        assert!(e.contains(why), "{e}");
    };
    // A level column is the last, 32 bits, last in the order (`levels_are_a_column_one_live_a_key`).
    refused(
        &|s| {
            s.levels = true;
            s.columns[2] = ColType::I64;
        },
        "level column",
    );
    // A permutation is a packed layer's, on one column the order does not lead.
    refused(
        &|s| {
            s.encoding = Encoding::Packed;
            s.indexes = vec![rerail_blocks::layer::IndexSpec::Perm(vec![0])];
        },
        "does not lead",
    );
    refused(&|s| s.retention = Retention::History, "two states");
    refused(&|s| s.indexes = vec![rerail_blocks::layer::IndexSpec::Perm(vec![2])], "packed's permutation");
    let s = Shape::run(vec![ColType::I32, ColType::I64], vec![1, 0], Some(0));
    assert!(Trace::new(&s).err().unwrap().contains("first"));
    let s = Shape::run(vec![ColType::I64, ColType::I32], vec![0, 1], Some(0));
    assert!(Trace::new(&s).err().unwrap().contains("32 bits"));
}

/// The shape's indexes (P§11.2): an order with fences and prints, a hashed index and a Bloom filter,
/// written by consolidate and merge, at any tiling, and read by the probes: every probe of a random trace finds the
/// brute-force set's rows; a Bloom filter holds every key of its layer and rules out most absent keys.
#[test]
fn every_index_kind_answers_its_probes() {
    use rerail_blocks::layer::{IndexSpec, Layer};
    let mut s = shape();
    s.indexes = vec![
        IndexSpec::Order { key: vec![1], fences: true, prints: true },
        IndexSpec::Hash(vec![2, 1]),
        IndexSpec::Hash(vec![2]),
        IndexSpec::Bloom(vec![1, 2]),
    ];
    let reg = crate::op::Runner::new().unwrap();
    let mut dir = Directory::default();
    // A layer a run: probes across five layers, then three of them rolled up by hand.
    let mut t = Trace::new(&s).unwrap().with_roll_up(RollUp::Never);
    let mut r = rng(21);
    let mut set = Rows::new();
    let tilings = [Tiling::WHOLE, Tiling { tile: 1, seed: 5 }, Tiling { tile: 3, seed: 0 }];
    for step in 0..5 {
        let (mut pairs, next) = random_run(&mut r, &set);
        // Many rows sharing a value of column 1, so its runs cross fences.
        for k in 0..200 {
            let x = vec![1, 7, k];
            if !set.contains(&x) && !next.contains(&x) && step == 0 {
                pairs.push((x, 1));
            }
        }
        let next: Rows = if step == 0 { next.into_iter().chain((0..200).map(|k| vec![1, 7, k])).collect() } else { next };
        let id = runs(&mut dir, &t, &pairs);
        t.consolidate(&reg, &mut dir, id, tilings[step % 3]).map(|h| h.expect("a head")).unwrap();
        set = next;
    }
    let check_probes = |dir: &Directory, t: &Trace, set: &Rows| {
        let l = t.read(dir, &[t.head()]).unwrap();
        let table = l.table();
        let st = t.state(&table, t.head()).unwrap();
        let probes: [&[u16]; 5] = [&[1], &[2, 1], &[2], &[1, 2], &[0, 1]];
        let mut keys: Vec<Vec<i64>> = set.iter().take(40).cloned().collect();
        keys.push(vec![1, 7, 3]);
        keys.push(vec![5, 123_456, 999]);
        for cols in probes {
            let cs: Vec<ColumnIndex> = cols.iter().map(|&c| ColumnIndex::new(c)).collect();
            for x in &keys {
                let key: Vec<i64> = cols.iter().map(|&c| x[c as usize]).collect();
                let got: Rows = st.matching(&cs, &key).map(|id| row(&st, id)).collect();
                let want: Rows = set.iter().filter(|y| cols.iter().zip(&key).all(|(&c, &k)| y[c as usize] == k)).cloned().collect();
                assert_eq!(got, want, "probe {cols:?} = {key:?}");
            }
        }
        // The Bloom filter: every key of a layer may be held; most absent keys are ruled out.
        let (mut present, mut ruled_out) = (0, 0);
        for (_, layer) in st.layers() {
            let layer: Layer<'_> = layer;
            for i in layer.rows.ids() {
                assert!(layer.may_hold(&[1, 2], &[layer.get(i, 1), layer.get(i, 2)]), "a layer's own key");
                present += 1;
            }
            ruled_out += (0..1000).filter(|k| !layer.may_hold(&[1, 2], &[-1_000_000 - k, 5])).count();
        }
        assert!(present > 0 && ruled_out > 900 * st.layers().count(), "most absent keys ruled out: {ruled_out}");
    };
    check_probes(&dir, &t, &set);
    t.roll_up(&reg, &mut dir, 3, Tiling { tile: 2, seed: 9 }).unwrap();
    check_probes(&dir, &t, &set);

    // The same indexed layer at every tiling and order.
    let (pairs, _) = random_run(&mut rng(8), &Rows::new());
    let tiled = Version { status: Status::Default, ..Version::twin(reg.op(&CONSOLIDATE).unwrap(), "consolidate, tiled", rerail_delta_twins::trace::CONSOLIDATE, &PIPELINE) };
    reg.registry().check(&tiled, &consolidate_case(&s, &pairs), &[Tiling::WHOLE, Tiling { tile: 1, seed: 2 }, Tiling { tile: 5, seed: 6 }]).unwrap();
}

/// What a plan prices a probe and a column by (the *Priced Chain Orders* page, §4; P2), read from a trace in place: a
/// probe by columns an index answers costs 1 a layer, one by columns none answers every row of each; a column's
/// reading is the newest layer's sketch's, which is the state's whole (`stats_of`, every live row read).
#[test]
fn a_probe_is_priced_by_its_members_indexes_and_a_column_read_by_its_sketch() {
    use rerail_blocks::layer::IndexSpec;
    let mut s = shape();
    s.indexes = vec![IndexSpec::Order { key: vec![1], fences: true, prints: true }, IndexSpec::Hash(vec![2, 1]), IndexSpec::Bloom(vec![1, 2])];
    let reg = crate::op::Runner::new().unwrap();
    let mut dir = Directory::default();
    let mut t = Trace::new(&s).unwrap().with_roll_up(RollUp::Never);
    let mut r = rng(33);
    let mut set = Rows::new();
    for _ in 0..4 {
        let (pairs, next) = random_run(&mut r, &set);
        let id = runs(&mut dir, &t, &pairs);
        t.consolidate(&reg, &mut dir, id, Tiling::WHOLE).map(|h| h.expect("a head")).unwrap();
        set = next;
    }
    let l = t.read(&dir, &[t.head()]).unwrap();
    let table = l.table();
    let st = t.state(&table, t.head()).unwrap();
    let floor = st.floor().expect("a trace's state");
    let members: Vec<u64> = floor.members().map(|(_, m)| m.n() as u64).collect();
    let (layers, rows) = (members.len() as u64, members.iter().sum::<u64>());
    assert!(layers == 4 && rows > 0, "four layers: {members:?}");
    // The canonical order (partition first), the order on 1, the hash on (2, 1): each a layer's one search.
    for cols in [&[0u16][..], &[0, 1], &[1], &[2, 1]] {
        assert_eq!(floor.probe_price(cols), layers, "{cols:?}: a search a layer");
    }
    // No index on 2 alone (the hash's key is (2, 1)), nor (1, 2) (the order's key is 1 alone, the Bloom filter answers
    // no probe): every row of every layer walked; of no key, every row.
    for cols in [&[2u16][..], &[1, 2], &[]] {
        assert_eq!(floor.probe_price(cols), rows, "{cols:?}: every row");
    }
    for c in 0..3 {
        let whole = rerail_blocks::bistate::stats_of(&st, ColumnIndex::new(c as u16));
        let got = floor.reading(c);
        assert_eq!((got.rows, got.ndv, got.sq), (whole.rows, whole.ndv, whole.sq), "column {c}: the newest layer's sketch reads as the state's every row");
    }
    // A value's exact rows (P3's postings), where the sketch keeps them: each the set's count, an absent value none.
    let mut exact = 0;
    for c in 0..3 {
        let values: BTreeSet<i64> = set.iter().map(|x| x[c]).chain([i64::MIN + 7]).collect();
        for v in values {
            if let Some(n) = floor.count(c, v) {
                assert_eq!(n, set.iter().filter(|x| x[c] == v).count() as u64, "column {c}, value {v}: its exact rows");
                exact += 1;
            }
        }
    }
    assert!(exact > 0, "some column's sketch keeps exact counts");
}

/// A chain of any depth is read whole: 14 layers with no roll-up scan, probe and change as their set does, and a
/// roll-up of 12 layers into one keeps the state.
#[test]
fn a_deep_chain_reads_as_its_set() {
    let (reg, mut dir, mut t) = setup();
    let mut r = rng(99);
    let mut sets = vec![Rows::new()];
    let mut heads = vec![None];
    for _ in 0..14 {
        let (pairs, next) = random_run(&mut r, sets.last().unwrap());
        let id = runs(&mut dir, &t, &pairs);
        heads.push(Some(t.consolidate(&reg, &mut dir, id, Tiling::WHOLE).map(|h| h.expect("a head")).unwrap()));
        sets.push(next);
    }
    {
        let l = t.read(&dir, &[t.head()]).unwrap();
        let table = l.table();
        assert_eq!(rows_of(&t.state(&table, t.head()).unwrap()), sets[14]);
        for j in [0, 1, 5] {
            let b = t.change(&table, heads[j], heads[14]).unwrap();
            check(&b);
            let mut ps = Vec::new();
            b.changed_parts(&mut |p| ps.push(p));
            ps.sort();
            assert_eq!(ps, changed(&sets[j], &sets[14]), "{j}→14 across {} layers", 14 - j);
        }
    }
    t.roll_up(&reg, &mut dir, 12, Tiling { tile: 4, seed: 1 }).unwrap();
    let l = t.read(&dir, &[t.head()]).unwrap();
    assert_eq!(rows_of(&t.state(&l.table(), t.head()).unwrap()), sets[14]);
}

/// The kill search's bound on steps (a layer a step, 64): a trace never rolled up fails its commit past 64 layers
/// below, saying so; the same commits under the geometric roll-up keep their layers few and pass.
#[test]
fn a_kill_search_past_64_layers_fails_its_bound() {
    for roll in [RollUp::Never, RollUp::Geometric] {
        let (reg, mut dir, t) = setup();
        let mut t = t.with_roll_up(roll);
        let mut last = Ok(None);
        for k in 0..66 {
            let id = runs(&mut dir, &t, &[(vec![1, k, 0], 1)]);
            last = t.consolidate(&reg, &mut dir, id, Tiling::WHOLE).map(|h| h.expect("a head")).map(Some);
            if last.is_err() {
                assert_eq!((roll, k), (RollUp::Never, 65), "the 66th commit searches 65 layers");
                break;
            }
        }
        match roll {
            RollUp::Never => {
                let e = last.unwrap_err();
                assert!(e.contains("consolidate: phase kills: an item's steps reached 65, past its bound of 64"), "{e}");
            }
            RollUp::Geometric => {
                last.unwrap();
            }
        }
    }
}

/// O§13 for merge: the same rolled-up layer at every tiling and with its tiles in shuffled order, by the registry's
/// check, over layers with every index kind.
#[test]
fn merge_writes_the_same_layer_at_every_tiling() {
    use rerail_blocks::layer::IndexSpec;
    let mut s = shape();
    s.indexes = vec![IndexSpec::Order { key: vec![1], fences: true, prints: true }, IndexSpec::Hash(vec![2]), IndexSpec::Bloom(vec![1, 2])];
    let mut r = rng(31);
    let (mut set, mut runs) = (Rows::new(), Vec::new());
    for _ in 0..4 {
        let (pairs, next) = random_run(&mut r, &set);
        runs.push(pairs);
        set = next;
    }
    let mut reg = crate::op::Runner::new().unwrap();
    let tiled = Version { status: Status::Default, ..Version::twin(reg.op(&MERGE).unwrap(), "merge, tiled", rerail_delta_twins::trace::MERGE, &PIPELINE) };
    let tilings = [Tiling::WHOLE, Tiling { tile: 1, seed: 4 }, Tiling { tile: 3, seed: 17 }];
    let checked = reg.registry().check(&tiled, &merge_case(&s, &runs, 3), &tilings).unwrap();
    reg.register(tiled, checked).unwrap();
}

/// The trace of `runs` committed in turn: its heads, and each state's set.
fn committed(runs_of: &[Vec<(Vec<i64>, i32)>]) -> (crate::op::Runner, Directory, Trace, Vec<Option<BlockId>>) {
    let (reg, mut dir, mut t) = setup();
    let mut heads = vec![None];
    for (k, pairs) in runs_of.iter().enumerate() {
        let id = runs(&mut dir, &t, pairs);
        heads.push(Some(t.consolidate(&reg, &mut dir, id, Tiling { tile: 3, seed: k as u64 }).map(|h| h.expect("a head")).unwrap_or_else(|e| panic!("run {k}: {e}"))));
    }
    (reg, dir, t, heads)
}

/// P§1, P§11: a restriction reads only its partition's rows. Over a trace of a thousand rows in seven partitions and
/// a few in partition 50, the restricted state's scan and probe and the restricted change's rows gone and added touch
/// only partition 50's rows of each layer and its kills, counted where the reads are made (`View::counted`): rows,
/// kills, liveness words and search steps.
#[test]
fn a_restriction_reads_only_its_partitions_rows() {
    let mut r = rng(61);
    let mut set = Rows::new();
    let mut all = Vec::new();
    let mut sets = vec![Rows::new()];
    for step in 0..5i64 {
        let (mut pairs, mut next) = random_run(&mut r, &set);
        for k in 0..3 {
            let x = vec![50, step * 10 + k, k];
            pairs.push((x.clone(), 1));
            next.insert(x);
        }
        if step > 0 {
            let x = vec![50, (step - 1) * 10, 0];
            pairs.push((x.clone(), -1));
            next.remove(&x);
        }
        all.push(pairs);
        set = next;
        sets.push(set.clone());
    }
    let (_, dir, t, heads) = committed(&all);
    let l = t.read(&dir, &[heads[5]]).unwrap();
    let table = l.table();
    let reads = std::sync::atomic::AtomicU64::new(0);
    let whole = t.state(&table, heads[5]).unwrap();
    let rows_total: usize = whole.layers().map(|(_, l)| l.n()).sum();
    // The partition index (`parts`): each partition's range is its own rows exactly, its kills its kills of rows below.
    // The kills are kept once (`gone`): the layer's rows record no change, and its kills, as runs, are a partition's
    // each, ascending.
    for (_, l) in whole.layers() {
        assert!(l.rows.changed.as_slice().is_empty(), "a layer's kills are kept once, in gone");
        let runs: Vec<&[u32]> = l.kill_runs().collect();
        assert_eq!(runs.iter().map(|r| r.len()).sum::<usize>(), l.kills().len(), "its runs are its kills");
        assert!(runs.iter().all(|r| r.windows(2).all(|w| w[0] < w[1]) && r.iter().all(|&id| whole.get(id, 0) == whole.get(r[0], 0))), "a run a partition, ascending");
        for p in (0..7).chain([50, 99, 1_000]) {
            let r = l.part_rows(p);
            assert!(r.clone().all(|id| l.get(id, 0) == p), "partition {p}'s range holds its rows only");
            assert_eq!(r.len(), (l.start()..l.end()).filter(|&id| l.get(id, 0) == p).count(), "and all of them");
            let k = l.part_kills(p);
            assert_eq!(k.len(), l.kills().iter().filter(|&&id| whole.get(id, 0) == p).count(), "partition {p}'s kills");
            assert!(k.windows(2).all(|w| w[0] < w[1]) && k.iter().all(|id| l.kills().contains(id)));
        }
    }
    let s = whole.counted(&reads).restrict(50);
    let want: Rows = set.iter().filter(|x| x[0] == 50).cloned().collect();
    assert_eq!(rows_of(&s), want);
    let own: u64 = whole.layers().map(|(_, l)| l.part_rows(50).len() as u64).sum();
    let kills: u64 = whole.layers().map(|(_, l)| l.part_kills(50).len() as u64).sum();
    let scan = reads.swap(0, std::sync::atomic::Ordering::Relaxed);
    // And the searches that place the scan's cursors in the partition's kills of each layer above another (`Scan`):
    // each step a kill of partition 50's.
    let pk: Vec<u64> = whole.layers().map(|(_, l)| l.part_kills(50).len() as u64).collect();
    let log = |n: u64| u64::from(u64::BITS - n.leading_zeros());
    let searches: u64 = (0..pk.len()).map(|k| (0..k).map(|j| log(pk[j]) + 1).sum::<u64>()).sum();
    // And the reads of the rows' values (`get`), each column of each row found.
    let gets = 3 * want.len() as u64;
    assert!(scan <= own + kills + searches + gets, "a restricted scan read {scan} rows, kills and values, its partition's own rows being {own} (of {rows_total}), its kills {kills}, its searches {searches}, its values {gets}");
    let cols: Vec<ColumnIndex> = ColumnIndex::all(3).collect();
    let x = want.iter().next().unwrap();
    assert_eq!(s.matching(&cols, x).count(), 1);
    let probe = reads.swap(0, std::sync::atomic::Ordering::Relaxed);
    // A search a layer among its partition's rows (two bounds), then a search of the partition's kills above the match.
    let psearch: u64 = whole.layers().map(|(_, l)| 2 * (log(l.part_rows(50).len() as u64) + 1)).sum();
    let ksearch: u64 = pk.iter().map(|&n| log(n) + 1).sum();
    assert!(probe <= psearch + 1 + ksearch, "a restricted probe read {probe} rows and kills: its searches {psearch} and {ksearch}");
    let before = t.state(&table, heads[3]).unwrap().counted(&reads).restrict(50);
    let b = Bistate::new(before, s);
    let gone: Rows = b.gone().map(|id| row(b.before().unwrap(), id)).collect();
    let added: Rows = b.added().map(|id| row(b.after(), id)).collect();
    let of50 = |s: &Rows| s.iter().filter(|x| x[0] == 50).cloned().collect::<Rows>();
    assert_eq!(gone, of50(&sets[3]).difference(&of50(&sets[5])).cloned().collect(), "partition 50's rows gone, 3→5");
    assert_eq!(added, of50(&sets[5]).difference(&of50(&sets[3])).cloned().collect(), "and added");
    let change = reads.swap(0, std::sync::atomic::Ordering::Relaxed);
    assert!(change <= 4 * (own + kills), "a restricted change read {change} rows and words, its partition's being {}", own + kills);
    // Each read above is partition 50's: its rows, its kills, and searches within its ranges (each bound in its terms
    // alone), the partition index's own entries aside. Together they were 80 of the trace's 770 rows (2026-11-25).
}

/// P§1: whether a change is the identity is read from a layer's counts, touching no row: a layer of rows, a layer
/// whose run cancelled (an add and its undo: no rows), a layer that only kills, each whole and restricted.
#[test]
fn is_identity_reads_a_layers_counts_only() {
    let (one, set) = random_run(&mut rng(4), &Rows::new());
    let cancel = vec![(vec![2, 5, 5], 1), (vec![2, 5, 5], -1)];
    let gone: Vec<Vec<i64>> = set.iter().take(4).cloned().collect();
    let kill_only: Vec<(Vec<i64>, i32)> = gone.iter().map(|x| (x.clone(), -1)).collect();
    let (_, dir, t, heads) = committed(&[one, cancel, kill_only]);
    let l = t.read(&dir, &[heads[3]]).unwrap();
    let table = l.table();
    let reads = std::sync::atomic::AtomicU64::new(0);
    let st = |k: usize| t.state(&table, heads[k]).unwrap().counted(&reads);
    for (k, identity) in [(1, false), (2, true), (3, false)] {
        let b = Bistate::new(st(k - 1), st(k));
        assert_eq!(b.is_identity(), identity, "layer {k}");
        let p = gone[0][0];
        let restricted = b.restrict(p);
        assert_eq!(restricted.is_identity(), k == 2, "layer {k}, partition {p}");
        assert!(b.restrict(1_000).is_identity(), "layer {k}, a partition it does not hold");
        assert_eq!(reads.load(std::sync::atomic::Ordering::Relaxed), 0, "layer {k}: is_identity read no row");
    }
    let l3 = st(3);
    let (_, top) = l3.layers().next().unwrap();
    assert_eq!((top.n(), top.kills().len()), (0, 4), "a layer that only kills");
    let after: Rows = set.iter().filter(|x| !gone.contains(x)).cloned().collect();
    assert_eq!(rows_of(&l3), after);
    let b = t.change(&table, heads[2], heads[3]).unwrap();
    check(&b);
    assert_eq!(b.gone().map(|id| row(b.before().unwrap(), id)).collect::<Vec<_>>(), gone);
}

/// The kill search's cost (consolidate's `kills`: a probe of the state below on the trace's canonical order, its first
/// live match): over a trace of eight runs, each row of the state's probe reads, counted where they are made (each
/// row it compares in a layer's binary search, each candidate, each step of a search of a layer's kills above it),
/// at most two searches a layer and a kill search a candidate's layer above: O(layers · log rows), not the state's
/// rows.
#[test]
fn a_kill_search_reads_a_search_a_layer() {
    // A layer a run, eight layers: the search's bound by layer (`a_geometric_trace_keeps_log_layers`, rolled up).
    let mut r = rng(83);
    let mut set = Rows::new();
    let mut all = Vec::new();
    for _ in 0..8 {
        let (pairs, next) = random_run(&mut r, &set);
        all.push(pairs);
        set = next;
    }
    let (_, dir, t, heads) = committed(&all);
    let l = t.read(&dir, &[heads[8]]).unwrap();
    let table = l.table();
    let whole = t.state(&table, heads[8]).unwrap();
    let layers: Vec<(usize, usize)> = whole.layers().map(|(_, l)| (l.n(), l.kills().len())).collect();
    let log = |n: usize| (usize::BITS - n.leading_zeros()) as u64;
    let search: u64 = layers.iter().map(|&(n, _)| 2 * (log(n) + 1)).sum();
    let kill_search: u64 = layers.iter().map(|&(_, k)| log(k) + 1).sum();
    let bound = search + layers.len() as u64 * (1 + kill_search);
    let rows_total: usize = layers.iter().map(|&(n, _)| n).sum();
    let (_, top) = whole.layers().next().unwrap();
    let cols: Vec<ColumnIndex> = top.head.shape.order().iter().map(|&c| ColumnIndex::new(u16::from(c))).collect();
    let reads = std::sync::atomic::AtomicU64::new(0);
    let s = whole.counted(&reads);
    let (mut sum, mut max) = (0u64, 0u64);
    for x in &set {
        let key: Vec<i64> = cols.iter().map(|c| x[c.get()]).collect();
        let id = s.matching(&cols, &key).next().expect("a live row's live copy");
        assert_eq!(row(&whole, id), *x);
        let n = reads.swap(0, std::sync::atomic::Ordering::Relaxed);
        assert!(n <= bound, "a kill search read {n}, past {bound} (layers {layers:?})");
        sum += n;
        max = max.max(n);
    }
    let mean = sum / set.len() as u64;
    eprintln!("kill search: {} layers {layers:?}, {rows_total} rows; reads a key: mean {mean}, max {max}, bound {bound}", layers.len());
}

/// A first run: `n` new rows.
fn big_run(r: &mut impl FnMut() -> u64, n: usize) -> (Vec<(Vec<i64>, i32)>, Rows) {
    let mut set = Rows::new();
    while set.len() < n {
        set.insert(vec![(r() % 7) as i64, (r() % 100_000) as i64 - 50_000, (r() % 1000) as i64]);
    }
    (set.iter().map(|x| (x.clone(), 1)).collect(), set)
}

/// A small run against `set`: 1 to `most` changes, a third of them kills of live rows, the rest new rows.
fn small_run(r: &mut impl FnMut() -> u64, set: &Rows, most: u64) -> (Vec<(Vec<i64>, i32)>, Rows) {
    let mut next = set.clone();
    let mut pairs = Vec::new();
    for _ in 0..(r() % most + 1) {
        if r().is_multiple_of(3) && !next.is_empty() {
            let x = next.iter().nth((r() % next.len() as u64) as usize).unwrap().clone();
            if set.contains(&x) {
                next.remove(&x);
                pairs.push((x, -1));
            }
        } else {
            let x = vec![(r() % 7) as i64, (r() % 100_000) as i64 - 50_000, (r() % 1000) as i64];
            if !set.contains(&x) && next.insert(x.clone()) {
                pairs.push((x, 1));
            }
        }
    }
    (pairs, next)
}

/// O5, the geometric roll-up: a trace committed by the settled policy keeps each layer at most half the one below it,
/// by its rows and kills (its header's counts), so O(log n) layers; it reads as its set after every commit; and a
/// live row's probe (consolidate's kill search) reads within its bound of a search a layer, on a few layers.
#[test]
fn a_geometric_trace_keeps_log_layers() {
    let reg = crate::op::Runner::new().unwrap();
    let mut dir = Directory::default();
    let mut t = Trace::new(&shape()).unwrap();
    let mut r = rng(91);
    let mut set = Rows::new();
    let (mut most, mut merged, mut size, mut prev) = (0usize, 0usize, 0u64, 0usize);
    let rounds = 64;
    for step in 0..rounds {
        // An edit's shape: a first run of a few thousand rows, then small runs over it, of 1 to 60 changes.
        let (pairs, next) = if step == 0 { big_run(&mut r, 3000) } else { small_run(&mut r, &set, 60) };
        size += pairs.len() as u64;
        let id = runs(&mut dir, &t, &pairs);
        t.consolidate(&reg, &mut dir, id, Tiling { tile: 3, seed: step }).map(|h| h.expect("a head")).unwrap_or_else(|e| panic!("step {step}: {e}"));
        set = next;
        let l = t.read(&dir, &[t.head()]).unwrap();
        let table = l.table();
        let s = t.state(&table, t.head()).unwrap();
        assert_eq!(rows_of(&s), set, "step {step}: the state is its set");
        let sizes: Vec<u64> = s.layers().map(|(_, l)| u64::from(l.head.added) + u64::from(l.head.ngone)).collect();
        for w in sizes.windows(2) {
            assert!(2 * w[0] <= w[1], "step {step}: a layer is at most half the one below it: {sizes:?}");
        }
        let log = (u64::BITS - size.leading_zeros()) as usize;
        assert!(sizes.len() <= log, "step {step}: {} layers over {size} pushes, past log2 {log}", sizes.len());
        // A commit adds a layer; one that merged leaves as many or fewer.
        if sizes.len() <= prev {
            merged += 1;
        }
        prev = sizes.len();
        most = most.max(sizes.len());
    }
    assert!(merged > 0, "the policy merged");
    eprintln!("geometric: {merged} of {rounds} commits merged");
    let l = t.read(&dir, &[t.head()]).unwrap();
    let table = l.table();
    let whole = t.state(&table, t.head()).unwrap();
    let layers: Vec<(usize, usize)> = whole.layers().map(|(_, l)| (l.n(), l.kills().len())).collect();
    let log = |n: usize| (usize::BITS - n.leading_zeros()) as u64;
    let search: u64 = layers.iter().map(|&(n, _)| 2 * (log(n) + 1)).sum();
    let kill_search: u64 = layers.iter().map(|&(_, k)| log(k) + 1).sum();
    let bound = search + layers.len() as u64 * (1 + kill_search);
    let (_, top) = whole.layers().next().unwrap();
    let cols: Vec<ColumnIndex> = top.head.shape.order().iter().map(|&c| ColumnIndex::new(u16::from(c))).collect();
    let reads = std::sync::atomic::AtomicU64::new(0);
    let s = whole.counted(&reads);
    let (mut sum, mut max) = (0u64, 0u64);
    for x in &set {
        let key: Vec<i64> = cols.iter().map(|c| x[c.get()]).collect();
        let id = s.matching(&cols, &key).next().expect("a live row's live copy");
        assert_eq!(row(&whole, id), *x);
        let n = reads.swap(0, std::sync::atomic::Ordering::Relaxed);
        assert!(n <= bound, "a kill search read {n}, past {bound} (layers {layers:?})");
        sum += n;
        max = max.max(n);
    }
    eprintln!("geometric: {rounds} commits, {size} pushes, {} layers now ({most} at most) {layers:?}; a key's kill search: mean {}, max {max}, bound {bound}", layers.len(), sum / set.len().max(1) as u64);
}

/// 0364 in a trace: a recursive relation's level is its last column, kept with its rows. A rewrite (a row's level
/// changed) is a kill and an add; a run that leaves a key live at two levels is refused, whether the other level is
/// below or in the same run; a probe of the key (a prefix) finds its one live level.
#[test]
fn levels_are_a_column_one_live_a_key() {
    let mut s = shape();
    s.levels = true;
    let reg = crate::op::Runner::new().unwrap();
    let mut dir = Directory::default();
    let mut t = Trace::new(&s).unwrap();
    assert_eq!(t.shape().level_col(), Some(2));
    let commit = |t: &mut Trace, dir: &mut Directory, pairs: &[(Vec<i64>, i32)], tile: u32| {
        let id = runs(dir, t, pairs);
        t.consolidate(&reg, dir, id, Tiling { tile, seed: 3 }).map(|h| h.expect("a head"))
    };
    let first: Vec<(Vec<i64>, i32)> = (0..300).map(|k| (vec![k % 5, k, 0], 1)).collect();
    commit(&mut t, &mut dir, &first, 7).unwrap();
    // Rewrites: rows 0..100 to level 2, a kill and an add each.
    let rewrite: Vec<(Vec<i64>, i32)> = (0..100).flat_map(|k| [(vec![k % 5, k, 0], -1), (vec![k % 5, k, 2], 1)]).collect();
    commit(&mut t, &mut dir, &rewrite, 3).unwrap();
    // A second level of a live key, the old not killed: refused.
    let e = commit(&mut t, &mut dir, &[(vec![1, 101, 4], 1)], 1).err().unwrap();
    assert!(e.contains("two levels"), "{e}");
    // Two levels of a new key in one run: refused.
    let e = commit(&mut t, &mut dir, &[(vec![2, 900, 1], 1), (vec![2, 900, 3], 1)], 1).err().unwrap();
    assert!(e.contains("two levels"), "{e}");
    // A new key, one level: taken.
    commit(&mut t, &mut dir, &[(vec![2, 900, 1], 1)], 1).unwrap();
    let l = t.read(&dir, &[t.head()]).unwrap();
    let table = l.table();
    let st = t.state(&table, t.head()).unwrap();
    let keys: Vec<ColumnIndex> = t.shape().key_order().iter().map(|&c| ColumnIndex::new(u16::from(c))).collect();
    for k in 0..300i64 {
        let found: Vec<Vec<i64>> = st.matching(&keys, &[k % 5, k]).map(|id| row(&st, id)).collect();
        assert_eq!(found, vec![vec![k % 5, k, if k < 100 { 2 } else { 0 }]], "key {k}: its one live level");
    }
    assert_eq!(rows_of(&st).len(), 301);
}

/// P§12's placement, a kept file: each layer's block a file in the directory's kept folder, mapped where it lies.
/// The folder holds the blocks the trace reaches and no others (a rolled-up generation's file goes with it), and a
/// new directory opened from the folder reads the trace as its set: each block mapped as it lies, its references from
/// its own table, the head the layer no other refers to. The trace goes on committing there. Its runs lie in kept
/// files too (AD-004: a delta is kept as it lies).
#[test]
fn a_kept_trace_lies_in_its_files_and_opens_again() {
    use rerail_blocks::layer::Placement;
    let folder = std::env::temp_dir().join(format!("rerail-kept-trace-{}", std::process::id()));
    rerail_blocks::mapped::make_folder(&folder).unwrap();
    let mut s = shape();
    s.placement = Placement::KeptFile;
    let reg = crate::op::Runner::new().unwrap();
    let files = || -> Vec<u32> { rerail_blocks::kept::trace_folder::blocks(&folder).unwrap().into_iter().map(|(id, _)| id).collect() };
    let mut r = rng(17);
    let mut set = Rows::new();
    {
        let mut dir = Directory::default();
        let mut t = Trace::new(&s).unwrap();
        // A kept trace's runs lie where its members do (AD-004): a directory with no kept folder makes none.
        assert!(t.try_open(&mut dir, 1).err().unwrap().contains("kept folder"));
        let mut dir = Directory::default().with_kept(&folder);
        for step in 0..12u64 {
            let (pairs, next) = if step == 0 { big_run(&mut r, 2000) } else { small_run(&mut r, &set, 40) };
            let id = runs(&mut dir, &t, &pairs);
            t.consolidate(&reg, &mut dir, id, Tiling { tile: 3, seed: step }).map(|h| h.expect("a head")).unwrap();
            set = next;
        }
        let l = t.read(&dir, &[t.head()]).unwrap();
        let table = l.table();
        let st = t.state(&table, t.head()).unwrap();
        assert_eq!(rows_of(&st), set);
        let mut reached: Vec<u32> = st.layers().map(|(id, _)| id).collect();
        reached.sort();
        drop(l);
        dir.sweep();
        assert_eq!(files(), reached, "the folder holds the blocks the trace reaches, and no others");
    }
    let mut dir = Directory::open_kept(&folder, rerail_blocks::block::kind::FACTS).unwrap();
    let mut t = Trace::open_kept(&s, &dir).unwrap();
    {
        let l = t.read(&dir, &[t.head()]).unwrap();
        let table = l.table();
        assert_eq!(rows_of(&t.state(&table, t.head()).unwrap()), set, "opened again, the trace reads as its set");
    }
    let (pairs, next) = small_run(&mut r, &set, 40);
    let id = runs(&mut dir, &t, &pairs);
    t.consolidate(&reg, &mut dir, id, Tiling::WHOLE).map(|h| h.expect("a head")).unwrap();
    {
        let l = t.read(&dir, &[t.head()]).unwrap();
        let table = l.table();
        assert_eq!(rows_of(&t.state(&table, t.head()).unwrap()), next, "and goes on committing there");
    }
    drop(dir);
    rerail_blocks::kept::trace_folder::remove(&folder).unwrap();
}

/// Test slabs: page-aligned memory of the test's own, standing for the engine's pool of pinned slabs.
struct TestSlab {
    base: *mut u8,
    layout: std::alloc::Layout,
    live: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

// SAFETY: the slab's memory is its own, and a block writes it through its pins.
unsafe impl Send for TestSlab {}
// SAFETY: as above.
unsafe impl Sync for TestSlab {}

impl rerail_blocks::block::Backing for TestSlab {
    fn base(&self) -> *mut u8 {
        self.base
    }
    fn len(&self) -> usize {
        self.layout.size()
    }
}

impl Drop for TestSlab {
    fn drop(&mut self) {
        self.live.fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
        // SAFETY: allocated with this layout in `slab`.
        unsafe { std::alloc::dealloc(self.base, self.layout) };
    }
}

/// A source of pinned slabs for a test (the device's pool stands behind it in the engine): heap pages, and the count
/// of slabs live.
pub(crate) fn test_slabs() -> (crate::dir::Slabs, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
    let live = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let l2 = live.clone();
    let slabs: crate::dir::Slabs = Box::new(move |bytes| {
        let layout = std::alloc::Layout::from_size_align(bytes.next_multiple_of(rerail_blocks::block::PAGE), rerail_blocks::block::PAGE).ok()?;
        // SAFETY: a non-zero size.
        let base = unsafe { std::alloc::alloc_zeroed(layout) };
        l2.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Some(Box::new(TestSlab { base, layout, live: l2.clone() }) as Box<dyn rerail_blocks::block::Backing>)
    });
    (slabs, live)
}

/// P§12's placement, a pinned slab: each layer's block lies in a slab from the directory's source (the device's
/// memory, read in place), and reads as its set; a rolled-up generation's slab goes back to its source.
#[test]
fn a_slab_trace_lies_in_its_slabs() {
    use rerail_blocks::layer::Placement;
    let (slabs, live) = test_slabs();
    let mut s = shape();
    s.placement = Placement::PinnedSlab;
    let reg = crate::op::Runner::new().unwrap();
    let mut dir = Directory::default().with_slabs(slabs);
    let mut t = Trace::new(&s).unwrap();
    let mut r = rng(23);
    let mut set = Rows::new();
    for step in 0..10u64 {
        let (pairs, next) = if step == 0 { big_run(&mut r, 1500) } else { small_run(&mut r, &set, 40) };
        let id = runs(&mut dir, &t, &pairs);
        t.consolidate(&reg, &mut dir, id, Tiling { tile: 2, seed: step }).map(|h| h.expect("a head")).unwrap();
        set = next;
        let l = t.read(&dir, &[t.head()]).unwrap();
        let table = l.table();
        let st = t.state(&table, t.head()).unwrap();
        assert_eq!(rows_of(&st), set, "step {step}");
        let ids: Vec<u32> = st.layers().map(|(id, _)| id).collect();
        drop(l);
        for id in &ids {
            assert!(dir.block(BlockId(*id)).unwrap().in_slab(), "layer {id} lies in a slab");
        }
        dir.sweep();
        assert_eq!(live.load(std::sync::atomic::Ordering::Relaxed), ids.len(), "step {step}: a slab a layer reached, the others given back");
    }
}

/// P§12's encodings: a layer's own rows written once in the fewest bits, read in place: `packed::Packed`, the same
/// with `DICT` where smallest (Dict), and `ranged::Columns` (Ranged); and packed's permutation index (`Perm`) on a
/// column the order does not lead. Each reads as an Open trace does (B2's random chains: states, least changes,
/// restrictions, probes), its layers merged as committed ones are, and consolidate and merge write the same facts at
/// every tiling.
#[test]
fn every_encoding_reads_as_its_set() {
    use rerail_blocks::layer::{Encoding, IndexSpec, OwnRows};
    for enc in [Encoding::Packed, Encoding::Dict, Encoding::Ranged] {
        let mut s = shape();
        s.encoding = enc;
        s.indexes = vec![IndexSpec::Order { key: vec![1], fences: true, prints: true }, IndexSpec::Hash(vec![2, 1]), IndexSpec::Bloom(vec![1, 2])];
        if enc != Encoding::Ranged {
            s.indexes.push(IndexSpec::Perm(vec![2]));
        }
        for seed in [3, 8, 21] {
            random_trace(&s, seed, 10);
        }
        // Its layers lie encoded, their relations holding no rows; a probe on the permutation's column reads it.
        let (reg, mut dir, mut t) = setup_of(&s);
        let mut r = rng(4);
        let mut set = Rows::new();
        for step in 0..4u64 {
            let (pairs, next) = random_run(&mut r, &set);
            let id = runs(&mut dir, &t, &pairs);
            t.consolidate(&reg, &mut dir, id, Tiling { tile: 2, seed: step }).map(|h| h.expect("a head")).unwrap();
            set = next;
        }
        t.roll_up(&reg, &mut dir, 3, Tiling { tile: 3, seed: 1 }).unwrap();
        let l = t.read(&dir, &[t.head()]).unwrap();
        let table = l.table();
        let st = t.state(&table, t.head()).unwrap();
        assert_eq!(rows_of(&st), set, "{enc:?}: rolled up, its set");
        for (_, layer) in st.layers() {
            assert!(layer.rows.rows.is_empty(), "{enc:?}: an encoded layer's relation holds no rows");
            match (enc, layer.own) {
                (Encoding::Ranged, OwnRows::Ranged { .. }) => {}
                (Encoding::Packed | Encoding::Dict, OwnRows::Packed { p, .. }) => assert_eq!(p.nindex, 1, "its permutation index"),
                (_, _) => panic!("{enc:?}: a layer's rows lie in its encoding"),
            }
        }
        for x in set.iter().take(60) {
            for cols in [&[2u16][..], &[1], &[2, 1], &[0, 1, 2]] {
                let cs: Vec<ColumnIndex> = cols.iter().map(|&c| ColumnIndex::new(c)).collect();
                let key: Vec<i64> = cols.iter().map(|&c| x[c as usize]).collect();
                let got: Rows = st.matching(&cs, &key).map(|id| row(&st, id)).collect();
                let want: Rows = set.iter().filter(|y| cols.iter().zip(&key).all(|(&c, &k)| y[c as usize] == k)).cloned().collect();
                assert_eq!(got, want, "{enc:?}: probe {cols:?} = {key:?}");
            }
        }
        // A probe of the permutation's column reads its positions alone (counted where the reads are made), not the
        // layer's rows.
        if enc != Encoding::Ranged {
            let reads = std::sync::atomic::AtomicU64::new(0);
            let counted = st.counted(&reads);
            let x = set.iter().next().unwrap();
            let found = counted.matching(&[ColumnIndex::new(2)], &[x[2]]).count();
            let n = reads.load(std::sync::atomic::Ordering::Relaxed);
            assert!(found > 0 && n <= 4 * found as u64 + 8, "{enc:?}: a Perm probe read {n} rows for {found}, of {}", set.len());
        }
        drop(l);
        // The version check: consolidate and merge write the same facts at every tiling.
        let tilings = [Tiling::WHOLE, Tiling { tile: 1, seed: 2 }, Tiling { tile: 4, seed: 6 }];
        let (pairs, _) = random_run(&mut r, &Rows::new());
        let reg2 = crate::op::Runner::new().unwrap();
        let tiled = Version { status: Status::Default, ..Version::twin(reg2.op(&CONSOLIDATE).unwrap(), "consolidate, tiled", rerail_delta_twins::trace::CONSOLIDATE, &PIPELINE) };
        reg2.registry().check(&tiled, &consolidate_case(&s, &pairs), &tilings).unwrap_or_else(|e| panic!("{enc:?}: {e}"));
        let mut runs_of = Vec::new();
        let mut set = Rows::new();
        for _ in 0..4 {
            let (pairs, next) = random_run(&mut r, &set);
            runs_of.push(pairs);
            set = next;
        }
        let tiled = Version { status: Status::Default, ..Version::twin(reg2.op(&MERGE).unwrap(), "merge, tiled", rerail_delta_twins::trace::MERGE, &PIPELINE) };
        reg2.registry().check(&tiled, &merge_case(&s, &runs_of, 3), &tilings).unwrap_or_else(|e| panic!("{enc:?}: {e}"));
    }
}

/// A Dict column whose distinct values do not fit the encode phase's scratch (its capacity, a page): the phase asks
/// for the room its arena was asked for (`Ctx::reach`), the slot grows, and the phase runs again, the columns written
/// before left as they are. The layer is the one a slot large enough writes, its wide column `DICT`.
#[test]
fn a_dict_column_past_its_scratch_grows_the_slot_and_runs_again() {
    use rerail_blocks::layer::{Encoding, Layer, OwnRows};
    let mut s = shape();
    s.encoding = Encoding::Dict;
    s.indexes = vec![];
    let spread = [-(1i64 << 40), 7, 1 << 50, 3, i64::MAX - 5];
    let pairs: Vec<(Vec<i64>, i32)> = (0..3000i64).map(|i| (vec![i / 600, spread[(i * 7 % 5) as usize] + i % 3, i * 13 % 1000], 1)).collect();
    let reg = crate::op::Runner::new().unwrap();
    let run = |small: bool| {
        let mut dir = Directory::default();
        let mut case = consolidate_case(&s, &pairs)(&mut dir);
        if small {
            let big = dir.capacity(case.slots[3]);
            case.slots[3] = dir.make_capped(kind::SCRATCH, 0, 4096, big);
        }
        reg.run(&dir, &CONSOLIDATE, &case.slots, &case.params, Tiling { tile: 1, seed: 3 }).unwrap();
        let l = dir.read("t", &[case.slots[1]]).unwrap();
        let facts = facts_of(&l.table(), 1, l.block(0), None);
        let tags: Vec<u32> = match Layer::new(l.block(0)).unwrap().own {
            OwnRows::Packed { p, .. } => p.cols.as_slice().iter().map(|c| c.hi.tag).collect(),
            _ => panic!("a Dict layer's rows are packed"),
        };
        (facts, tags, dir.capacity(case.slots[3]))
    };
    let (want, tags, _) = run(false);
    assert_eq!(tags[1], rerail_blocks::col::DICT, "the wide column of 15 values is a dictionary");
    let (got, small_tags, grown) = run(true);
    assert!(grown > 4096, "the scratch slot grew: {grown}");
    assert_eq!(small_tags, tags);
    assert_eq!(got, want, "the same layer");
}

/// AD-004: a delta's key index. A probe of a delta on a key column (here its order's first) reads its key's bucket,
/// not its pairs: a probe of a chain of two deltas of 8000 and 2000 pairs reads the rows of its key and the few its
/// buckets share, and finds what the set holds; a probe on another column scans, and finds the same.
#[test]
fn a_probe_of_a_delta_reads_its_keys_bucket() {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    let s = Shape::run(vec![ColType::I64, ColType::I32], vec![0, 1], None);
    let (reg, mut dir, t) = setup_of(&s);
    let n = 4000i64;
    let first: Vec<(Vec<i64>, i32)> = (0..n).flat_map(|k| [(vec![k, k % 7], 1), (vec![k, 100 + k % 3], 1)]).collect();
    let base = delta(&reg, &mut dir, &t, None, &first);
    // Over it: each fourth key's first row gone, and a row come.
    let second: Vec<(Vec<i64>, i32)> = (0..n).step_by(4).flat_map(|k| [(vec![k, k % 7], -1), (vec![k, 200], 1)]).collect();
    let head = delta(&reg, &mut dir, &t, Some(base), &second);
    let mut set: Rows = first.iter().map(|(r, _)| r.clone()).collect();
    for (r, d) in &second {
        if *d < 0 { set.remove(r) } else { set.insert(r.clone()) };
    }
    let l = t.read(&dir, &[Some(head)]).unwrap();
    let table = l.table();
    let st = t.state(&table, Some(head)).unwrap();
    let reads = AtomicU64::new(0);
    let (c0, c1) = ([ColumnIndex::new(0)], [ColumnIndex::new(1)]);
    let (mut most, mut probes) = (0u64, 0u64);
    for k in (0..n).step_by(13).chain([n, n + 5, -1]) {
        let want: Rows = set.iter().filter(|r| r[0] == k).cloned().collect();
        reads.store(0, Relaxed);
        let got: Rows = st.state().counted(&reads).matching(&c0, &[k]).map(|id| row(&st, id)).collect();
        assert_eq!(got, want, "key {k}: its rows");
        most = most.max(reads.load(Relaxed));
        probes += 1;
    }
    assert!(most <= 24, "a probe of a key reads its bucket, not the deltas' 10000 pairs: {most} rows read at most of {probes}");
    for v in [3, 101, 200, 999] {
        let want: Rows = set.iter().filter(|r| r[1] == v).cloned().collect();
        let got: Rows = st.state().matching(&c1, &[v]).map(|id| row(&st, id)).collect();
        assert_eq!(got, want, "column 1 (no key index) = {v}: a scan finds the same");
    }
}

/// AD-004: a state a reader holds is never folded away. A geometric trace folds each push that is due, unless a
/// reader holds a state below it (`Trace::hold`): its fold is then the members above it, and the held state stays a
/// member, its change to the head read from the chain. Let go, the trace folds as due again.
#[test]
fn a_fold_never_reaches_below_a_held_state() {
    let (reg, mut dir, _) = setup();
    let mut t = Trace::new(&shape()).unwrap();
    let mut r = rng(23);
    let mut set = Rows::new();
    let mut step = |t: &mut Trace, dir: &mut Directory, set: &mut Rows| {
        let (pairs, next) = small_run(&mut r, set, 40);
        let id = runs(dir, t, &pairs);
        t.push(&reg, dir, id, Tiling::WHOLE).unwrap();
        *set = next;
    };
    for _ in 0..4 {
        step(&mut t, &mut dir, &mut set);
    }
    let held = t.head();
    let at_held = set.clone();
    t.hold(held);
    for k in 0..6 {
        step(&mut t, &mut dir, &mut set);
        assert!(t.chain.contains(&held.unwrap()), "push {k}: the held state is a member");
        let l = t.read(&dir, &[held, t.head()]).unwrap();
        let table = l.table();
        let b = t.change(&table, held, t.head()).unwrap();
        check(&b);
        let gone: Rows = b.gone().map(|id| row(b.before().unwrap(), id)).collect();
        let added: Rows = b.added().map(|id| row(b.after(), id)).collect();
        assert_eq!(gone, at_held.difference(&set).cloned().collect::<Rows>(), "push {k}: gone since the held state");
        assert_eq!(added, set.difference(&at_held).cloned().collect::<Rows>(), "push {k}: added since the held state");
    }
    let before = t.chain.len();
    t.let_go(held);
    for _ in 0..4 {
        step(&mut t, &mut dir, &mut set);
    }
    assert!(t.chain.len() < before + 4, "let go, its pushes fold as due: {} members from {before}", t.chain.len());
    let l = t.read(&dir, &[t.head()]).unwrap();
    let table = l.table();
    assert_eq!(rows_of(&t.state(&table, t.head()).unwrap()), set);
}

/// AD-004: a delta's bounds, kept by its writers (`RunsHead::bounds`): the planner's bounds of a chain of deltas are
/// read from their headers, never by a scan. A 32-bit column's are its added rows' exact bounds; a 64-bit column's
/// hold them, exact where the values share a high word. Rows a delta takes away move no bound.
#[test]
fn a_deltas_bounds_are_its_writers() {
    let s = Shape::run(vec![ColType::I32, ColType::I64], vec![0, 1], None);
    let (reg, mut dir, t) = setup_of(&s);
    let mut r = rng(31);
    let wide = [-(1i64 << 40) - 7, -3, 0, 5, (1 << 33) + 2, i64::MAX - 1, i64::MIN + 9];
    let first: Vec<(Vec<i64>, i32)> = (0..300).map(|i| (vec![(r() % 2001) as i64 - 1000, wide[i % wide.len()]], 1)).collect();
    let first: Vec<(Vec<i64>, i32)> = first.into_iter().collect::<std::collections::BTreeMap<_, _>>().into_iter().collect();
    let base = delta(&reg, &mut dir, &t, None, &first);
    // Over it: its smallest row gone (no bound moves), and a narrow row come.
    let second = vec![(first[0].0.clone(), -1), (vec![-1500, 7], 1)];
    let head = delta(&reg, &mut dir, &t, Some(base), &second);
    let added: Vec<&Vec<i64>> = first.iter().chain(&second).filter(|(_, d)| *d > 0).map(|(r, _)| r).collect();
    let l = t.read(&dir, &[Some(head)]).unwrap();
    let table = l.table();
    let st = t.state(&table, Some(head)).unwrap();
    for c in 0..2 {
        let (lo, hi) = (added.iter().map(|r| r[c]).min().unwrap(), added.iter().map(|r| r[c]).max().unwrap());
        let got = st.state().stats(ColumnIndex::new(c as u16)).expect("a state's bounds");
        assert!(got.min <= lo && got.max >= hi, "column {c}: bounds ({}, {}) hold ({lo}, {hi})", got.min, got.max);
        if c == 0 {
            assert_eq!((got.min, got.max), (lo, hi), "a 32-bit column's bounds are exact");
        }
    }
    // A 64-bit column whose values share a high word: exact.
    let s2 = Shape::run(vec![ColType::I64], vec![0], None);
    let (reg2, mut dir2, t2) = setup_of(&s2);
    let rows: Vec<(Vec<i64>, i32)> = [17i64, 3, 4_000_000_000, 99].iter().map(|&v| (vec![v], 1)).collect();
    let h = delta(&reg2, &mut dir2, &t2, None, &rows);
    let l = t2.read(&dir2, &[Some(h)]).unwrap();
    let table = l.table();
    let got = t2.state(&table, Some(h)).unwrap().state().stats(ColumnIndex::new(0)).unwrap();
    assert_eq!((got.min, got.max), (3, 4_000_000_000));
}

/// R14 S2, range probes (`State::matching_within`): every probe of a key with a column's inclusive range finds the
/// brute-force set's rows, before and after a roll-up, by each way a layer answers it: the canonical order led by the
/// key then the column, a sorted order so led, the whole of either of no key, and no order (each row tested). Where an
/// order leads, the narrowed runs (`matching_bound_within`) hold no row outside the range: a seek's work is its range's.
#[test]
fn a_range_probe_finds_its_range_and_reads_no_more() {
    use rerail_blocks::layer::{IndexSpec, Layer};
    let mut s = shape();
    s.indexes = vec![IndexSpec::Order { key: vec![2, 1], fences: true, prints: true }, IndexSpec::Order { key: vec![1], fences: false, prints: true }, IndexSpec::Hash(vec![1])];
    let reg = crate::op::Runner::new().unwrap();
    let mut dir = Directory::default();
    let mut t = Trace::new(&s).unwrap().with_roll_up(RollUp::Never);
    let mut r = rng(33);
    let mut set = Rows::new();
    for step in 0..5 {
        let (pairs, next) = random_run(&mut r, &set);
        let id = runs(&mut dir, &t, &pairs);
        t.consolidate(&reg, &mut dir, id, Tiling { tile: 1 + step, seed: step as u64 }).map(|h| h.expect("a head")).unwrap();
        set = next;
    }
    // (key columns, range column, whether an order leads with them)
    let probes: [(&[u16], u16, bool); 6] = [(&[0], 1, true), (&[0, 1], 2, true), (&[], 0, true), (&[2], 1, true), (&[], 1, true), (&[1], 0, false)];
    let check = |dir: &Directory, t: &Trace, set: &Rows, r: &mut dyn FnMut() -> u64| {
        let l = t.read(dir, &[t.head()]).unwrap();
        let table = l.table();
        let st = t.state(&table, t.head()).unwrap();
        let mut keys: Vec<Vec<i64>> = set.iter().take(30).cloned().collect();
        keys.push(vec![5, 123_456, 999]);
        for &(cols, lc, led) in &probes {
            let cs: Vec<ColumnIndex> = cols.iter().map(|&c| ColumnIndex::new(c)).collect();
            for x in &keys {
                let key: Vec<i64> = cols.iter().map(|&c| x[c as usize]).collect();
                let v = x[lc as usize];
                let w = (r() % 3000) as i64 * if lc == 1 { 40 } else { 1 };
                for (lo, hi) in [(v, v), (v - w, v + w), (i64::MIN, v), (v, i64::MAX), (i64::MAX, i64::MIN), (v + 1, v - 1)] {
                    let within = Some((ColumnIndex::new(lc), lo, hi));
                    let in_range = |y: &Vec<i64>| cols.iter().zip(&key).all(|(&c, &k)| y[c as usize] == k) && (lo..=hi).contains(&y[lc as usize]);
                    let got: Vec<Vec<i64>> = st.state().matching_within(&cs, &key, within).map(|id| row(&st, id)).collect();
                    let want: Rows = set.iter().filter(|y| in_range(y)).cloned().collect();
                    assert_eq!(got.iter().cloned().collect::<Rows>(), want, "probe {cols:?} = {key:?}, column {lc} in {lo}..={hi}");
                    assert_eq!(got.len(), want.len(), "no row twice: probe {cols:?} = {key:?}, column {lc} in {lo}..={hi}");
                    let bound = st.state().matching_bound_within(&cs, &key, within) as usize;
                    assert!(bound >= got.len(), "the bound covers what the probe finds: {bound} < {}", got.len());
                    if led {
                        // Every copy in range, live or dead, across the layers: what a seek may read.
                        let held: usize = st.layers().map(|(_, layer): (_, Layer<'_>)| layer.rows.ids().filter(|&i| in_range(&(0..3).map(|c| layer.get(i, c)).collect())).count()).sum();
                        assert!(bound <= held, "a seek reads its range alone: probe {cols:?} = {key:?}, column {lc} in {lo}..={hi}: {bound} > {held}");
                    }
                }
            }
        }
    };
    check(&dir, &t, &set, &mut r);
    t.roll_up(&reg, &mut dir, 3, Tiling { tile: 2, seed: 9 }).unwrap();
    check(&dir, &t, &set, &mut r);
}
