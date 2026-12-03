//! Decision 0478 step 5 (R2, R5): a relation's index is in its block, the one the device finds and builds, and the
//! CPU probes it there. Its dead rows are its block's.

use rerail_blocks::vector::Vector;
use super::InRel;

/// `n` rows of two columns: `(id % 7, id)`, which lie in order on column 1 (`from_flat_in_order(.., &[1])`): a probe
/// of column 0 is one their recorded order does not serve.
fn rows(n: usize) -> Vector<i64> {
    (0..n as i64).flat_map(|id| [id % 7, id]).collect()
}

/// The rows a probe of column 0 by `v` finds, by their column 1.
fn probed(rel: &InRel, v: i64) -> Vector<i64> {
    let mut got = rerail_blocks::vector::Vector::new();
    rel.probe_each(&[0], &[v], &mut |row| got.push(row(1)));
    got.sort_unstable();
    got
}

/// Indexes built in the relation's block, and its rows' relation there.
fn built(rel: &InRel) -> usize {
    let ib = rel.in_block().expect("its rows lie in a block");
    ib.relation().nindex.load(std::sync::atomic::Ordering::Acquire) as usize
}

/// R2, the CPU's side: the CPU's first probe builds the index into the relation's block, where the device's
/// `find_index` finds it, and keeps no table of its own.
#[test]
fn a_cpu_probe_builds_its_index_in_the_relations_block() {
    // A run of its own (decision 0442): its open blocks and counts are the run's.
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    let n = 1000;
    let rel = InRel::from_flat_in_order(rows(n), n, vec![b'i'; 2], &[1]);
    assert_eq!(built(&rel), 0);
    assert_eq!(probed(&rel, 3), (0..n as i64).filter(|id| id % 7 == 3).collect::<Vec<_>>());
    let ib = rel.in_block().unwrap();
    assert!(ib.relation().find_index(&[0], n as u32).is_some(), "the index is in the block, for the device");
    assert!(rel.index(&[0]).block.is_some(), "the CPU probes the block's index");
    assert_eq!(built(&rel), 1);
}

/// R2, the device's side: an index already in the block (as the device builds it: `find_index` over the same rows)
/// is the one the CPU probes; it builds none.
#[test]
fn a_cpu_probe_reads_the_index_the_device_built() {
    // A run of its own (decision 0442): its open blocks and counts are the run's.
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    let n = 1000;
    let rel = InRel::from_flat_in_order(rows(n), n, vec![b'i'; 2], &[1]);
    let ib = rel.in_block().unwrap();
    let i = ib.own_index(&[0]).expect("room for an index");
    assert_eq!(built(&rel), 1);
    assert_eq!(rel.index(&[0]).block.as_ref().map(|b| b.1), Some(i), "the block's index");
    assert_eq!(probed(&rel, 5).len(), (0..n).filter(|id| id % 7 == 5).count());
    assert_eq!(built(&rel), 1, "no second index");
}

/// Dead rows: a held relation's rows lie in the order they were recorded in (the design "Planned Row Orders", step 4),
/// dead ones too, as the device's (`DevRel::dead`); its index on its first column is that order, and a probe skips the
/// dead rows by the dead bits.
#[test]
fn a_probe_skips_the_dead_rows_of_the_blocks_index() {
    // A run of its own (decision 0442): its open blocks and counts are the run's.
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    let n: usize = 700;
    let mut dead = rerail_blocks::vector![0u64; n.div_ceil(64)];
    for id in (0..n).filter(|id| id % 3 == 0) {
        dead[id / 64] |= 1 << (id % 64);
    }
    let built_rows = crate::code_rule_dsl::facts::rows::Rows::frozen(2, rows(n), n);
    let rel = InRel::held(built_rows, n, vec![b'i'; 2], dead);
    assert_eq!(probed(&rel, 2), (0..n as i64).filter(|id| id % 7 == 2 && id % 3 != 0).collect::<Vec<_>>());
    let ib = rel.in_block().expect("in its block, its dead rows a delta");
    assert_ne!(ib.dead, 0);
    assert!(rel.index(&[0]).ordered.is_some(), "the rows' recorded order, dead ones too");
}

/// R5: a relation's index keeps nothing on the heap: no table, no order of its own.
#[test]
fn a_relations_index_holds_no_table_of_its_own() {
    // A run of its own (decision 0442): its open blocks and counts are the run's.
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    let n = 4096;
    let rel = InRel::from_flat_in_order(rows(n), n, vec![b'i'; 2], &[1]);
    let _ = probed(&rel, 1);
    let ix = rel.index(&[0]);
    assert!(ix.block.is_some() && ix.order.get().is_none(), "its block's index; no order");
}

/// A relation `Rel` derived of `n` rows `(id % 7, id)`, asked for an order on column 1 too, frozen into an input.
fn frozen(n: usize) -> std::sync::Arc<InRel> {
    let mut rel = super::Rel::new("edge", b"ii", &[0, 1]);
    // Its reader's key planned before its rows (pass 1): the first order leads with it.
    rel.want_planning(&[1]);
    for r in rows(n).as_chunks::<2>().0 {
        rel.push(r);
    }
    std::sync::Arc::new(InRel::moved(rel))
}

/// The block relation that holds a frozen relation's last rows: its orders' directory.
fn directory(rel: &InRel) -> crate::code_rule_dsl::facts::rows::InBlock {
    rel.rows.last_in_block().expect("its rows in a block")
}

/// Decision 0478 step 5b (the user, 2026-11-19: one sorted order): a frozen relation's kept orders are one sorted
/// order each in its block's index directory, found there by key, as the device can find them; the relation's own
/// handles to them hold nothing of their own.
#[test]
fn a_frozen_relations_orders_are_in_its_blocks_directory() {
    // A run of its own (decision 0442): its open blocks and counts are the run's.
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    let n = 5000;
    let rel = frozen(n);
    let ib = directory(&rel);
    let r = ib.relation();
    // Column 1 asked for, the dedup order became `[1, 0]` (`Rel::want`): one order, found by its key.
    let i = r.find_order(&[1, 0], n as u32).expect("the order on [1, 0] in the directory");
    assert_eq!(rerail_blocks::relation::Relation::order_rows(r.index_at(i)), n, "every row, in one run");
    assert_eq!(r.orders().count(), rel.chains.len(), "every order kept is in the directory");
    assert!(!rel.chains.is_empty() && rel.chains.iter().all(|o| o.runs() == 1 && o.borrowed()), "handles to the block's orders, one run each");
    // A probe through the order on column 1 finds its row.
    let mut got = Vec::new();
    rel.probe_each(&[1], &[1234], &mut |row| got.push((row(0), row(1))));
    assert_eq!(got, vec![(1234 % 7, 1234)]);
}

/// The orders a maintained relation restarts from (`Rel::based`) are the block's, read where they lie: nothing of
/// them is copied, and the old relation's block holds them while the new one reads them.
#[test]
fn a_based_relation_reads_its_old_orders_in_the_block() {
    // A run of its own (decision 0442): its open blocks and counts are the run's.
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    let n = 3000;
    let old = frozen(n);
    let at: Vec<*const u32> = old.chains.iter().map(|o| o.first_ids()).collect();
    let based = super::Rel::based("edge", b"ii", &old, None).expect("based on the old relation");
    assert_eq!(based.idx.iter().map(|o| o.first_ids()).collect::<Vec<_>>(), at, "the same ids, where they lie");
}

/// Decision 0478 step 5c: a frozen relation's row ranges known to be in an order are in its block's descriptor,
/// read there (`Relation::known`); it keeps no list of them.
#[test]
fn a_frozen_relations_known_sorted_ranges_are_in_its_block() {
    // A run of its own (decision 0442): its open blocks and counts are the run's.
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    let n = 4000;
    let mut rel = super::Rel::new("edge", b"ii", &[0, 1]);
    let cols = rel.idx[0].cols.clone();
    for id in 0..n as i64 {
        rel.push(&[0, id]);
    }
    // Its rows (one value of column 0, then ascending) were written in the order on its first order's columns (a wave's, `Fresh::settle`).
    let data = rel.data.shared(n);
    rel.sorted.note(&data, 2, &cols, 0, (n / 2) as u32);
    rel.sorted.note(&data, 2, &[1], (n / 2) as u32, n as u32);
    let rel = InRel::moved(rel);
    assert!(rel.sorted.in_block(), "no ranges of its own");
    let ib = directory(&rel);
    let known = ib.relation().known();
    assert_eq!(known.iter().map(|kn| (kn.lo, kn.hi)).collect::<Vec<_>>(), vec![(0, (n / 2) as u32), ((n / 2) as u32, n as u32)]);
    assert_eq!(rel.sorted.within(&cols, 100, 200), vec![(100, 200)], "read from the block");
}

/// Decision 0478 step 5d: a frozen relation's dead rows are its block relation's (`own_dead`), read there by the CPU,
/// and its kills delta, the device's dead rows, reads the same words: none copied.
#[test]
fn a_frozen_relations_dead_rows_are_its_blocks_and_the_devices() {
    // A run of its own (decision 0442): its open blocks and counts are the run's.
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    let n = 1000;
    let mut rel = super::Rel::new("edge", b"ii", &[0, 1]);
    for r in rows(n).as_chunks::<2>().0 {
        rel.push(r);
    }
    for id in (0..n as u32).step_by(5) {
        if rel.kill_row(id) {
            rel.ndead += 1;
        }
    }
    let rel = InRel::moved(rel);
    let ib = directory(&rel);
    let own = ib.relation().own_dead();
    assert!(!own.is_empty() && std::ptr::eq(own, &rel.dead[..]), "the relation's dead rows are its block relation's");
    let dev = rel.in_block().expect("in its block, its dead rows a delta");
    assert_ne!(dev.dead, 0);
    // SAFETY: `dev.dead` is a delta's descriptor in `dev`'s block, which `dev` keeps.
    let delta = unsafe { &*dev.facts.block.ptr::<rerail_blocks::relation::Relation>(dev.dead) };
    assert!(std::ptr::eq(delta.dead.as_slice(), own), "the delta reads the same words");
    assert_eq!(probed(&rel, 0), (0..n as i64).filter(|id| id % 7 == 0 && id % 5 != 0).collect::<Vec<_>>());
}

/// Decision 0478 step 5e: a derived input's order made at its first probe (one with no block index: its rows in
/// several parts) is in its last part's block directory, as a frozen relation's are; the probe reads it there.
#[test]
fn an_order_made_at_a_probe_is_in_the_blocks_directory() {
    // A run of its own (decision 0442): its open blocks and counts are the run's.
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    let n = 3000;
    let k = 2;
    // Half the rows frozen, the rest another relation's appended after them (`append_part`): two parts. A tail
    // written after a frozen segment continues it and reads as one relation (decision 0384 steps 7 and 8).
    let mut rows_ = crate::code_rule_dsl::facts::rows::Rows::frozen(k, rows(n / 2), n / 2);
    let mut rest = crate::code_rule_dsl::facts::rows::Rows::new(k);
    rest.extend_from_slice(&rows(n)[n..]);
    rows_.append_part(rest.parts().last().expect("its rows' part").clone());
    let rows_ = rows_.freeze(n);
    let rel = InRel::held(rows_, n, vec![b'i'; 2], rerail_blocks::vector::Vector::new());
    assert!(rel.rows.in_one_block().is_none(), "two parts");
    let before = rel.rows.last_in_block().unwrap().relation().orders().count();
    let mut got = Vec::new();
    rel.probe_each(&[1], &[2000], &mut |row| got.push((row(0), row(1))));
    assert_eq!(got, vec![(2000 % 7, 2000)]);
    assert_eq!(rel.rows.last_in_block().unwrap().relation().orders().count(), before + 1, "the order is in the directory");
}

/// Decision 0706 E5: a derived input's order built ahead of its readers (`access::build_orders`, as a component's
/// plans' are) is in its block's directory, and the probe after it reads it there and makes none of its own.
#[test]
fn an_order_built_ahead_is_the_one_its_probe_reads() {
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    let n = 3000;
    let k = 2;
    let mut rows_ = crate::code_rule_dsl::facts::rows::Rows::frozen(k, rows(n / 2), n / 2);
    let mut rest = crate::code_rule_dsl::facts::rows::Rows::new(k);
    rest.extend_from_slice(&rows(n)[n..]);
    rows_.append_part(rest.parts().last().expect("its rows' part").clone());
    let rows_ = rows_.freeze(n);
    let rel = InRel::held(rows_, n, vec![b'i'; 2], rerail_blocks::vector::Vector::new());
    let before = rel.rows.last_in_block().unwrap().relation().orders().count();
    let ix = rel.index(&[1]);
    assert!(ix.ordered.is_some() && ix.order.get().is_none(), "a derived input's order, not yet made");
    // The relation's own directory says what was built: the process's counters (`orders_built_ahead_for_tests`) are
    // moved by the tests beside it too, and compared exactly they failed one full run in three.
    assert_eq!(super::access::build_orders(&[(&*rel, &*ix)]), 1);
    assert_eq!(rel.rows.last_in_block().unwrap().relation().orders().count(), before + 1, "the order is in the directory");
    let mut got = Vec::new();
    rel.probe_each(&[1], &[2000], &mut |row| got.push((row(0), row(1))));
    assert_eq!(got, vec![(2000 % 7, 2000)]);
    assert_eq!(rel.rows.last_in_block().unwrap().relation().orders().count(), before + 1, "the probe made no order: it read the one built ahead");
}

/// Decision 0478 step 6: a derived input's value counts and measured statistics are written once in a block, and
/// its rows' values are not copied to count them.
#[test]
fn an_inputs_value_counts_and_statistics_are_in_a_block() {
    // A run of its own (decision 0442): its open blocks and counts are the run's.
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    use crate::code_rule_dsl::facts::rows::InRelations;
    use crate::code_rule_dsl::facts::vtab::Source;
    let n = 700;
    let rel = std::sync::Arc::new(InRel::from_flat_in_order(rows(n), n, vec![b'i'; 2], &[1]));
    let src = super::Derived::source(std::sync::Arc::clone(&rel), None);
    let want = |v: i64| (0..n as i64).filter(|id| id % 7 == v).count() as i64;
    assert_eq!(src.value_counts(&[(0, 3), (0, 6), (0, 9)]), Some(rerail_blocks::vector![want(3), want(6), 0]));
    {
        let counted = rel.counted.lock().unwrap();
        assert_eq!(counted.len(), 1, "one column counted");
        assert!(counted[0].1.facts().is_some() && counted[0].1.len() == 7, "its seven values' counts, in a block");
    }
    assert!(src.statistics().is_some());
    assert!(rel.measured.get().is_some_and(|m| m.facts().is_some() && m.len() == 2), "a column's statistics each, in a block");
}

/// Decision 0694 step 1: a test of a derived input by one node column reads a bit in the relation's node-keyed index,
/// in its block, and answers as its probe; one with dead rows has none, and is probed as before.
#[test]
fn a_test_by_one_node_column_reads_the_blocks_node_bits() {
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    let node = |doc: i64, l: i64| doc << 32 | l;
    let n = 900usize;
    let flat: Vector<i64> = (0..n as i64).flat_map(|id| [node(id % 3, 10 + id / 3 * 2), id]).collect();
    let rel = InRel::from_flat(flat.clone(), n, vec![b'i'; 2]);
    let ix = rel.index(&[0]);
    let mut hint = 0;
    // Decision 0706 §5: a reader never builds it; with none built ahead it probes as before.
    assert_eq!(rel.index(&[0, 1]).node_bits_has(&rel, node(0, 10), &mut hint), None, "none built ahead: none read");
    assert!(rel.in_block().unwrap().relation().find_node_index(rerail_blocks::relation::NODE_BITS, 0, n as u32).is_none(), "and the reader built none");
    // Built ahead, as the level's batch builds it.
    rel.in_block().unwrap().own_node_bits(0).expect("room");
    for doc in 0..4 {
        for l in 0..700 {
            let v = node(doc, l);
            assert_eq!(ix.node_bits_has(&rel, v, &mut hint), Some(!probed(&rel, v).is_empty()), "document {doc} node {l}");
        }
    }
    let ib = rel.in_block().unwrap();
    assert!(ib.relation().find_node_index(rerail_blocks::relation::NODE_BITS, 0, n as u32).is_some(), "in the relation's block");
    assert_eq!(super::run_counts().node_bits[0].load(std::sync::atomic::Ordering::Relaxed), 1);
    assert_eq!(super::run_counts().node_bits[1].load(std::sync::atomic::Ordering::Relaxed), 1, "the index on both columns had none");
    let mut dead = rerail_blocks::vector![0u64; n.div_ceil(64)];
    dead[0] = 1;
    let rel = InRel::held(crate::code_rule_dsl::facts::rows::Rows::frozen(2, flat, n), n, vec![b'i'; 2], dead);
    assert_eq!(rel.index(&[0]).node_bits_has(&rel, node(0, 10), &mut hint), None, "dead rows: probed as before");
}

/// Decision 0706 step 1 (E2): a membership test by two columns reads the filter its level built ahead, and answers as
/// its probe; a reader builds none; the run's observed use is keyed by the one `Access` of its columns; and the build
/// ahead makes a filter only where that use pays for it.
#[test]
fn a_test_by_two_columns_reads_the_filter_built_ahead() {
    use crate::code_rule_dsl::logic::access::{self, Access, Kind, Use};
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    let n = 2_000usize;
    let flat: Vector<i64> = (0..n as i64).flat_map(|id| [id * 7 % 1_000, id % 13]).collect();
    let rel = InRel::from_flat(flat, n, vec![b'i'; 2]);
    let _ = rel.name.set("held".into());
    let ix = rel.index(&[1, 0]);
    let held: std::collections::BTreeSet<(i64, i64)> = (0..n).map(|r| (rel.at(r).at(0), rel.at(r).at(1))).collect();
    assert!(!ix.filter_rejects(&rel, &[3, 5]), "none built ahead: nothing rejected");
    assert!(rel.in_block().unwrap().own_filter(&[0, 1], false).is_none(), "and the reader built none");
    // A run whose tests mostly missed: the build ahead makes it, for a level reading the relation.
    let a = Access::membership("held", [1, 0]);
    assert_eq!(a.kind, Kind::Filter(vec![0, 1]));
    super::access::seed_observed(a.clone(), Use { tests: 1_000_000, found: 1_000 });
    assert!(access::pays(&a.kind, n as u64, Use { tests: 1_000_000, found: 1_000 }));
    let reads = std::iter::once("held".to_owned()).collect();
    let ahead = || -> usize { super::access::items(&reads, |name| (name == "held").then(|| rel.clone()), |_| None).into_iter().map(|i| (i.build)().unwrap()).sum() };
    assert_eq!(ahead(), 1);
    assert_eq!(ahead(), 0, "built once");
    // A fresh index (another plan) finds it; each key it rejects is in no row, and it rejects most absent keys.
    let ix = rel.index(&[1, 0]);
    let (mut absent, mut rejected) = (0, 0);
    for a in 0..1_200i64 {
        for b in 0..15i64 {
            // The key in the index's column order (its relation's recorded order, `lies_on`).
            let key: Vec<i64> = ix.cols.iter().map(|&c| if c == 0 { a } else { b }).collect();
            let r = ix.filter_rejects(&rel, &key);
            if held.contains(&(a, b)) {
                assert!(!r, "held ({a}, {b}) rejected");
            } else {
                absent += 1;
                rejected += i32::from(r);
            }
        }
    }
    assert!(rejected * 100 > absent * 95, "{rejected} of {absent} absent keys rejected");
    // Use that does not pay builds nothing.
    let other = InRel::from_flat((0..n as i64).flat_map(|id| [id, id]).collect(), n, vec![b'i'; 2]);
    let _ = other.name.set("hit".into());
    super::access::seed_observed(Access::membership("hit", [0, 1]), Use { tests: 100, found: 100 });
    let reads = std::iter::once("hit".to_owned()).collect();
    assert!(super::access::items(&reads, |name| (name == "hit").then(|| other.clone()), |_| None).is_empty(), "nothing offered");
}

/// The design "Planned Row Orders", step 4: readers of `p` by its column 1, in two strata, build nothing at their open.
/// The first chunk's reader finds no order serving the key and builds one (`made_index`, noted as its plan's key in
/// `ReadKeys`); the next chunk's producer of `p` takes the key before its rows (`written_for_readers`) and writes its
/// rows in an order serving it; both readers then read that order (`Csr::chain`), every row of the key found.
#[test]
fn a_readers_key_is_written_by_the_next_chunks_producer_and_read_by_both_strata() {
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    let n = 3000;
    let produced = |readers_known: bool| {
        let mut rels = vec![super::Rel::new("p", b"ii", &[0, 1])];
        if readers_known {
            super::written_for_readers(&mut rels);
        }
        let mut rel = rels.pop().expect("p");
        for r in rows(n).as_chunks::<2>().0 {
            rel.push(r);
        }
        let rel = InRel::moved(rel);
        let _ = rel.name.set("p".to_owned());
        std::sync::Arc::new(rel)
    };
    // The first chunk: no order of `p` leads with column 1, so its reader's open builds one.
    let first = produced(false);
    let ix = first.index(&[1]);
    assert!(ix.chain.is_none(), "the first chunk's reader finds no kept order on its key");
    assert_eq!(crate::code_rule_dsl::logic::run::local::<super::ReadKeys>().of("p", 2), [vec![1]], "its plan's key noted");
    // The next chunk: its producer writes the order; two readers (two strata) each read it, building none.
    let next = produced(true);
    let all = rows(n);
    for _stratum in 0..2 {
        let ix = next.index(&[1]);
        let i = ix.chain.expect("the producer's order, kept with its rows");
        let order = &next.chains[i];
        // The relation's first order, holding no row when the key came, leads with it (pass 1); else an order led by
        // its hash.
        assert!(order.answers(&[1]), "an order serving the key");
        assert_eq!(order.rows(), n, "every row in it");
        for v in [0i64, 7, 23] {
            let mut got: Vec<u32> = order.find(&next.rows, 2, &[v], None).ids().collect();
            got.sort_unstable();
            let want: Vec<u32> = (0..n as u32).filter(|&id| all[id as usize * 2 + 1] == v).collect();
            assert_eq!(got, want, "the rows of key {v}");
        }
    }
}
