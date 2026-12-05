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

/// The design "The Order Planner", P4: a read of `p` by its columns 1 and 2, which its first order (0, 1, 2) does not
/// lead with. The run's first chunk has no record of it: its reader's open makes today's shape, a block hash index. Its
/// read recorded (`serving::note`: half as many probes as rows), the next chunk's producer of `p` writes an order led by
/// the key's columns with its rows, the read's cheapest form (`serving::written`); readers in two strata read it
/// (`Csr::chain`), every row of a key found. A read probing more than its rows (by columns 2 and 0) is the reader's,
/// an order made from the frozen rows (`Form::Order`); the producer writes nothing for it.
#[test]
fn a_reads_form_is_planned_from_the_earlier_chunks_and_written_by_its_producer() {
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    let n = 3000usize;
    let all: Vector<i64> = (0..n as i64).flat_map(|id| [id % 7, id, id % 5]).collect();
    let produced = || {
        let mut rels = vec![super::Rel::new("p", b"iii", &[0, 1, 2])];
        super::serving::written(&mut rels);
        let mut rel = rels.pop().expect("p");
        for r in all.as_chunks::<3>().0 {
            rel.push(r);
        }
        let rel = InRel::moved(rel);
        let _ = rel.name.set("p".to_owned());
        std::sync::Arc::new(rel)
    };
    // The first chunk: no record, no order of `p` on the key; its reader's open makes today's shape.
    let first = produced();
    let ix = first.index(&[1, 2]);
    assert!(ix.chain.is_none() && ix.block.is_some(), "the first chunk's reader: a block hash index, as before the planner");
    super::serving::note("p", 3, &[2, 1], n as u64 / 2, n as u64 / 2, n as u64);
    super::serving::note("p", 3, &[0, 2], 10 * n as u64, 10 * n as u64, n as u64);
    // The next chunk: its producer writes the order; two readers (two strata) each read it, making none.
    let next = produced();
    for _stratum in 0..2 {
        let ix = next.index(&[1, 2]);
        let i = ix.chain.expect("the producer's order, kept with its rows");
        let order = &next.chains[i];
        assert!(order.answers(&[1, 2]) && !order.is_hashed(), "an order led by the key's columns");
        assert_eq!(order.rows(), n, "every row in it");
        for (a, b) in [(0i64, 0i64), (7, 2), (23, 3), (24, 0)] {
            let mut got: Vec<u32> = order.find(&next.rows, 3, &[a, b], None).ids().collect();
            got.sort_unstable();
            let want: Vec<u32> = (0..n as u32).filter(|&id| all[id as usize * 3 + 1] == a && all[id as usize * 3 + 2] == b).collect();
            assert_eq!(got, want, "the rows of key ({a}, {b})");
        }
    }
    assert_eq!(next.chains.len(), 2, "its first order and the read by (1, 2)'s");
    assert!(!next.chains.iter().any(|c| c.answers(&[0, 2])), "no order written for the read by (0, 2)");
    let ix = next.index(&[2, 0]);
    assert!(ix.chain.is_none() && ix.block.is_none() && ix.ordered.is_some(), "the read by (0, 2): an order made ahead of its walk");
}

/// Pass 2 of the design "Planned Row Orders": a keyed read of a derived relation files the order its rows lie in, the
/// order its producer wrote (its first, 0, 1, 2), which the search reads as in place for a key it leads. A relation
/// none has read has no record.
#[test]
fn a_keyed_read_files_the_order_its_relations_rows_lie_in() {
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    let n = 3000i64;
    let mut rels = vec![super::Rel::new("p", b"iii", &[0, 1, 2])];
    let mut rel = rels.pop().expect("p");
    for id in 0..n {
        rel.push(&[id % 7, id, id % 5]);
    }
    let rel = InRel::moved(rel);
    assert_eq!(rel.lying_order().map(|o| o.to_vec()), Some(vec![0, 1, 2]), "its rows lie in its first order");
    assert_eq!(super::access::lying_of("p"), None, "no read yet");
    super::access::note_lying("p", &rel);
    assert_eq!(super::access::lying_of("p"), Some(vec![0, 1, 2]), "the read filed its order");
}

/// An order's readers over the record's layers (`access::readers_of`): the plans that probed it in any layer, each
/// once, its rows the last layer's.
#[test]
fn an_orders_readers_are_counted_once_across_the_records_layers() {
    use rerail_prof::code_rule_dsl::logic::profile::filed;
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    super::access::seed_readers("p", &[1, 2], &[10, 20, 30], 100);
    let chunk = filed::ChunkFiled::new(filed::snapshot());
    {
        let _bound = filed::bind(&chunk);
        super::access::seed_readers("p", &[1, 2], &[20, 40], 200);
        super::access::seed_readers("p", &[0], &[50], 200);
    }
    let layered = filed::ChunkFiled::new(filed::snapshot().with(&[&*chunk]));
    let _bound = filed::bind(&layered);
    let mut got = super::access::readers_of("p");
    got.sort_unstable();
    assert_eq!(got, vec![(0b001, 1, 200), (0b110, 4, 200)], "(1, 2)'s readers 10, 20, 30, 40; (0)'s 50");
    assert!(super::access::readers_of("q").is_empty(), "another relation's none");
}

/// `serving::written` over a record in layers (decision 0742 §2: the run's as filed, then a stratum's layer of the
/// writes it reads from), each relation's reads read where they lie: a key read only in the later layer is written,
/// and a key whose layers each hold part (no probes in the first, the probes in the second) is folded across them as
/// `Filed::absorb` folds it, its probes found. A key read only by another relation writes nothing here.
#[test]
fn written_reads_a_record_in_layers_as_one() {
    use rerail_prof::code_rule_dsl::logic::profile::filed;
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    let n = 3000u64;
    // The run's record: `p` by (1, 2) with no probes yet, and `q` (another relation) by (1, 2).
    super::serving::note("p", 3, &[2, 1], 0, 0, n);
    super::serving::note("q", 3, &[1, 2], n / 2, n / 2, n);
    // A chunk's writes, filed over it as a stratum's layer: `p` by (1, 2) probed, and by (0, 1), its first order's lead.
    let chunk = filed::ChunkFiled::new(filed::snapshot());
    {
        let _bound = filed::bind(&chunk);
        super::serving::note("p", 3, &[1, 2], n / 2, n / 2, n);
        super::serving::note("p", 3, &[2, 0], n / 4, n / 4, n);
    }
    let layered = filed::ChunkFiled::new(filed::snapshot().with(&[&*chunk]));
    let _bound = filed::bind(&layered);
    let layers = filed::read_filed(|layers: &[&super::serving::Reads]| layers.len());
    assert_eq!(layers, 2, "the run's record and the chunk's layer");
    let mut rels = vec![super::Rel::new("p", b"iii", &[0, 1, 2])];
    super::serving::written(&mut rels);
    let mut rel = rels.pop().expect("p");
    for id in 0..n as i64 {
        rel.push(&[id % 7, id, id % 5]);
    }
    let rel = InRel::moved(rel);
    assert!(rel.chains.iter().any(|c| c.answers(&[1, 2])), "the read by (1, 2), its probes in the later layer: an order written for it");
    assert_eq!(rel.chains.iter().filter(|c| c.answers(&[1, 2])).count(), 1, "one order for the key, its layers folded");
}

/// Measurement aid (the design "The Order Planner", P1): every form of a read, made and probed through the reader's
/// path (`InRel::probe_each_in`), over rows shaped as `rf_bind_rr_dk`'s (a node, a kind of 40, a node near the first,
/// an id; written in 64 waves, each sorted in the first order), in CPU ns: its make a row, and a probe of keys in its key order and at random (as many keys as find about
/// 3 M rows). Forms made from the frozen rows (ahead of a reader), and orders its producer writes each wave as
/// `Rel::set_delta` does (64 waves: each wave's run settled and added, merged at close), then read as its chain.
/// Run in the profiling profile.
#[test]
#[ignore]
fn every_forms_make_and_probe_costs() {
    use super::runs::Index;
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    let (k, n, waves) = (4usize, 1_100_000usize, 64usize);
    let mut x = 0x2545_F491_4F6C_DD1Du64;
    let mut rand = move || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x };
    let mut rows: Vec<[i64; 4]> = (0..n as i64).map(|i| {
        let node = ((i / 2000) << 32) | (rand() % 6000) as i64;
        [node, (rand() % 40) as i64, node + (rand() % 50) as i64, (rand() % 100_000) as i64]
    }).collect();
    // As a derived relation lies: each wave's rows sorted in its first order (every column), so its record of what is
    // sorted is its waves' runs (`stated_sorted`).
    for w in 0..waves {
        rows[n * w / waves..n * (w + 1) / waves].sort_unstable();
    }
    let flat: Vector<i64> = rows.iter().flatten().copied().collect();
    let cpu = || { let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 }; unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) }; t.tv_sec as f64 * 1e9 + t.tv_nsec as f64 };
    let fresh = || InRel::from_flat(flat.clone(), n, vec![b'i'; k]);
    for cols in [vec![0usize, 2, 3], vec![0, 1], vec![1]] {
        // Rows a key: its distinct keys over the rows.
        let mut all: Vec<Vector<i64>> = (0..n).map(|r| cols.iter().map(|&c| flat[r * k + c]).collect()).collect();
        all.sort_unstable();
        all.dedup();
        let per_key = n as f64 / all.len() as f64;
        let probes = ((3e6 / per_key) as usize).clamp(256, n / 7);
        // Rows' keys spread over the rows, at random, and the same in the key's order.
        let random: Vec<Vector<i64>> = (0..probes).map(|p| { let r = p * (n / probes); cols.iter().map(|&c| flat[r * k + c]).collect() }).collect();
        let mut sorted = random.clone();
        sorted.sort_unstable();
        let probe = |rel: &InRel, ix: &super::Csr, keys: &[Vector<i64>]| {
            let (t0, mut found) = (cpu(), 0u64);
            for key in keys {
                rel.probe_each_in(ix, &cols, key, &mut |_| found += 1);
            }
            ((cpu() - t0) / keys.len() as f64, found)
        };
        println!("{cols:?}: {:.1} rows a key, {probes} probes", per_key);
        // A form whose candidates hold many rows past the key's (the kind column alone): 256 keys, the first's found
        // rows compared with the others' over the same keys.
        let few = |keys: &[Vector<i64>]| keys.iter().step_by(keys.len().div_ceil(256)).cloned().collect::<Vec<_>>();
        let (random_few, sorted_few) = (few(&random), { let mut f = few(&random); f.sort_unstable(); f });
        let report_on = |name: &str, make_ns: f64, rel: &InRel, ix: &super::Csr, random: &[Vector<i64>], sorted: &[Vector<i64>]| {
            let (r, fr) = probe(rel, ix, random);
            let (s, fs) = probe(rel, ix, sorted);
            assert_eq!(fr, fs, "{name}: one key set found the same rows in either order");
            println!("{cols:?} {name:<46} make {:>6.1} ns a row   probe in key order {s:>8.0} ns   at random {r:>8.0} ns   ({fr} rows)", make_ns / n as f64);
            fr
        };
        let report = |name: &str, make_ns: f64, rel: &InRel, ix: &super::Csr| report_on(name, make_ns, rel, ix, &random, &sorted);
        // Made from the frozen rows, each into one relation (each its own form: the bitmaps made before any other).
        let rel = fresh();
        let partial = (cols.len() > 1 && cols.contains(&1)).then(|| {
            let t0 = cpu();
            let bits = rel.index_by_bitmaps(&cols, &[1]);
            (cpu() - t0, bits)
        });
        let t0 = cpu();
        let block = rel.block_index(&cols, true).expect("its block's index");
        let made = cpu() - t0;
        let want = report("block hash index", made, &rel, &super::Csr { block: Some(block), ..super::Csr::bare(&cols) });
        let want_few = probe(&rel, &super::Csr { block: Some(rel.block_index(&cols, false).expect("built")), ..super::Csr::bare(&cols) }, &random_few).1;
        let ordered = super::Csr { ordered: Some(true), ..super::Csr::bare(&cols) };
        let t0 = cpu();
        assert!(ordered.runs(&rel).is_some());
        let made = cpu() - t0;
        assert_eq!(report("order led by the key's columns", made, &rel, &ordered), want);
        if let Some((made, bits)) = partial {
            assert_eq!(report_on("value bitmaps, the kind column alone (256 keys)", made, &rel, &bits, &random_few, &sorted_few), want_few);
        }
        let t0 = cpu();
        let bits = rel.index_by_bitmaps(&cols, &cols);
        let made = cpu() - t0;
        assert_eq!(report("value bitmaps, every key column", made, &rel, &bits), want);
        // Written by the producer, a wave at a time, then read as the frozen relation's chain.
        let rest: Vec<usize> = (0..k).filter(|c| !cols.contains(c)).collect();
        for (name, mut ix) in [("order led by the key's columns, each wave", Index::led(cols.iter().copied().chain(rest.iter().copied()).collect())), ("order led by the key's hash, each wave", Index::hashed(&cols, rest.clone()))] {
            let t0 = cpu();
            for w in 0..waves {
                ix.settle(&flat, k, w as u32 + 1);
                ix.add_run(&flat, k, n * w / waves, n * (w + 1) / waves, w as u32 + 1);
            }
            ix.tier(&flat, k, 1);
            let made = cpu() - t0;
            let mut rel = std::sync::Arc::try_unwrap(fresh()).ok().expect("a new relation");
            rel.chains.push(ix);
            assert_eq!(report(name, made, &rel, &super::Csr { chain: Some(0), ..super::Csr::bare(&cols) }), want);
        }
    }
}

/// Measurement aid: a 27.5 k-row key's probe of `every_forms_make_and_probe_costs` taken apart, by the order (made
/// ahead) and the bitmaps: the ids walked alone, then each id's row read and its key checked, in ns a row.
#[test]
#[ignore]
fn a_wide_keys_probe_taken_apart() {
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    let (k, n) = (4usize, 1_100_000usize);
    let mut x = 0x2545_F491_4F6C_DD1Du64;
    let mut rand = move || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x };
    let mut rows: Vec<[i64; 4]> = (0..n as i64).map(|i| {
        let node = ((i / 2000) << 32) | (rand() % 6000) as i64;
        [node, (rand() % 40) as i64, node + (rand() % 50) as i64, (rand() % 100_000) as i64]
    }).collect();
    for w in 0..64 {
        rows[n * w / 64..n * (w + 1) / 64].sort_unstable();
    }
    let flat: Vector<i64> = rows.iter().flatten().copied().collect();
    let cpu = || { let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 }; unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) }; t.tv_sec as f64 * 1e9 + t.tv_nsec as f64 };
    let rel = InRel::from_flat(flat, n, vec![b'i'; k]);
    let ordered = super::Csr { ordered: Some(true), ..super::Csr::bare(&[1]) };
    let order = ordered.runs(&rel).expect("its order");
    let bits = rel.bitmaps_of(1);
    let mut hints = [0u32; super::runs::HINTS];
    let order_ids = |v: i64, hints: &mut [u32; super::runs::HINTS]| -> Vec<u32> { order.find_at(&rel.rows, k, &[v], None, hints).ids().collect() };
    let bit_ids = |v: i64| -> Vec<u32> { bits.rows(v).map(|b| b.iter().collect()).unwrap_or_default() };
    let mut same = 0;
    for v in 0..40 {
        let (o, b) = (order_ids(v, &mut hints), bit_ids(v));
        let mut os = o.clone();
        os.sort_unstable();
        assert_eq!(os, b, "{v}: one set of rows");
        same += usize::from(o == b);
    }
    println!("the order's ids ascend for {same} of 40 keys");
    let read = |ids: &mut dyn Iterator<Item = u32>, v: i64| ids.fold(0u64, |s, id| { let r = rel.at(id as usize); s + u64::from(r.at(1) == v) + r.at(3) as u64 });
    for pass in 0..2 {
        let (t0, mut s) = (cpu(), 0u64);
        for v in 0..40 { s += order.find_at(&rel.rows, k, &[v], None, &mut hints).ids().map(u64::from).sum::<u64>(); }
        let t1 = cpu();
        for v in 0..40 { let mut b = 0; super::bitmaps::holding(&[(&*bits, v)]).any(|id| { b += u64::from(id); false }); s += b; }
        let t2 = cpu();
        for v in 0..40 { s += read(&mut order.find_at(&rel.rows, k, &[v], None, &mut hints).ids(), v); }
        let t3 = cpu();
        for v in 0..40 { s += read(&mut bits.rows(v).expect("a value").iter(), v); }
        let t4 = cpu();
        let ids: Vec<Vec<u32>> = (0..40).map(bit_ids).collect();
        let t5 = cpu();
        for v in 0..40 { s += read(&mut ids[v as usize].iter().copied(), v); }
        let t6 = cpu();
        let bitmapped = rel.index_by_bitmaps(&[1], &[1]);
        let t7 = cpu();
        for v in 0..40 { rel.probe_each_in(&bitmapped, &[1], &[v], &mut |row| s += row(3) as u64); }
        let t8 = cpu();
        for v in 0..40 { rel.probe_each_in(&ordered, &[1], &[v], &mut |row| s += row(3) as u64); }
        let t9 = cpu();
        println!("pass {pass}: the reader's path (`probe_each_in`): bitmaps {:.1}, order {:.1} (by value: {}) ns a row", (t8 - t7) / n as f64, (t9 - t8) / n as f64, ordered.by_value(&rel, 0, &mut 0).is_some());
        let r = n as f64;
        println!("pass {pass}: walk alone: order {:.1}, bitmap {:.1}; walk and read: order {:.1}, bitmap {:.1}, bitmap's ids as a list {:.1} ns a row ({s})", (t1 - t0) / r, (t2 - t1) / r, (t3 - t2) / r, (t4 - t3) / r, (t6 - t5) / r);
    }
}

/// D3c (the sizing page, step 2): a relation's kept statistics are counted where a reader first asks for them, from
/// its live rows, once: pushed over two waves with rows killed after each, none is counted as its rows come, and the
/// statistics read are its live rows' (as counting them anew gives). A copy of them made before the read carries none
/// (its relation's own rows are counted where read); one made after carries the counts, to count on by delta
/// (decision 0096 step 4).
#[test]
fn kept_statistics_are_counted_where_read_from_the_live_rows() {
    use super::KeptStats;
    use crate::code_rule_dsl::logic::plan::statkeep::RelStats;
    let _run = crate::code_rule_dsl::logic::profile::test_run();
    let names = || vec!["a".to_owned(), "b".to_owned()];
    let mut rel = super::Rel::new("p", b"ii", &[0, 1]);
    rel.stats = Some(KeptStats::of(2));
    for id in 0..400i64 {
        assert!(rel.push(&[id, id % 13]), "a new row");
    }
    rel.set_delta(0, 400);
    for id in (0..400u32).step_by(7) {
        assert!(rel.kill_row(id));
    }
    for id in 400..700i64 {
        assert!(rel.push(&[id, id % 13]), "a new row");
    }
    rel.set_delta(400, 700);
    for id in (401..700u32).step_by(11) {
        assert!(rel.kill_row(id));
    }
    assert!(matches!(&rel.stats, Some(KeptStats::Unread { counted, .. }) if counted.get().is_none()), "none counted as its rows came");
    let before = rel.stats.clone();
    let rel = InRel::moved(rel);
    let live: Vec<i64> = (0..700i64).filter(|&id| !(id < 400 && id % 7 == 0) && !(id > 400 && (id - 401) % 11 == 0)).flat_map(|id| [id, id % 13]).collect();
    let mut want = RelStats::paired(vec!["c0".to_owned(), "c1".to_owned()]);
    want.delta(&live, &[], 2);
    let got = rel.kept_stats(names()).expect("its statistics, its live rows all counted");
    assert_eq!(got.rows(), live.len() as i64 / 2);
    assert_eq!(got, want.renamed(names()), "the live rows' statistics");
    assert_eq!(rel.kept_stats(names()), Some(got.clone()), "read again: the same, counted once");
    assert!(matches!(before, Some(KeptStats::Unread { .. })), "a copy made before the read carries no counts");
    match rel.stats.clone() {
        Some(KeptStats::Counted(c)) => assert_eq!(c.renamed(names()), got, "a copy made after carries the counts"),
        _ => panic!("a copy made after the read carries the counts"),
    }
}
