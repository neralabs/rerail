//! A relation's close and its readers' open put no row in an order: the classes order and dedup a head's rows as they
//! make them, and record the order they lie in (`Fresh::known`, `Rel::sorted`, the block's known ranges). Close moves
//! the rows and that record into the block; a reader probing the columns the rows lie in reads them in place. Before,
//! a wave's rows were kept as they came and the first order deferred, and close built it (`index_rest`: 1.75 s of the
//! `all` corpus's 3.5 s of closes), and a reader's open built a hash index in the block where the rows lay sorted.
use super::spec::hex;
use super::*;

fn connection() -> Connection {
    let path = crate::code_rule_dsl::fixtures::temp();
    drop(crate::content_store::ContentStore::open(&path).unwrap());
    let db = Connection::open(path).unwrap();
    crate::code_rule_dsl::logic::native::register(&db).unwrap();
    db
}

fn rel_of(rows: &[[i64; 2]]) -> InRel {
    let mut r = Rel::new("x", b"ii", &[0, 1]);
    for row in rows {
        r.push(row);
    }
    InRel::moved(r)
}

/// `rows` turned through a run into `name` (`head v1 v0 :- in(v0, v1)`, its class's): its rows come in the input's
/// order, which is no order on the head's first column. The relation, and the rows put in an order by its close.
fn derived(db: &Connection, name: &str, rows: &[[i64; 2]]) -> (Arc<InRel>, u64) {
    let input = format!("{name}_in");
    adopt(db, &input, Arc::new(rel_of(rows)));
    let body = format!("pos r:{} v0 v1\nhead v1 v0", hex(&input));
    open(db, &format!("name {name}\nrel {name} ii empty\nnowrite\nseed 0 {}", hex(&body))).unwrap();
    run(db, name, 0).unwrap();
    let before = runs::ordered_here();
    close(db, name).unwrap();
    (held(db, name).expect("the derived relation"), runs::ordered_here() - before)
}

/// 3,000 rows in no order on either column, with repeats.
fn shuffled() -> Vec<[i64; 2]> {
    (0..3000i64).map(|i| [(i * 7919) % 2500, (i * 104_729) % 17]).collect()
}

/// The live rows of `rel`, in row order.
fn live(rel: &InRel) -> Vec<[i64; 2]> {
    (0..rel.len()).filter(|&i| !is_dead(&rel.dead, i as u32)).map(|i| { let r = rel.at(i); [r.at(0), r.at(1)] }).collect()
}

/// A head made of rows in no order is frozen with none put in order at its close: the class put them in its first
/// order, distinct, as it made them, and close moved them and that record. Its rows are the input's set, they lie in
/// its first order, the order its writer's rows arrive in (the design "Planned Row Orders", step 4: here the input's
/// order turned, `(b, a)`), on both columns, and that order is recorded over every row.
#[test]
fn a_head_made_of_rows_in_no_order_is_frozen_with_none_ordered_at_its_close() {
    let db = connection();
    let rows = shuffled();
    let (rel, ordered) = derived(&db, "close_shuffled", &rows);
    assert_eq!(ordered, 0, "close put {ordered} rows in an order");
    let mut want: Vec<[i64; 2]> = rows.iter().map(|&[a, b]| [b, a]).collect();
    want.sort_unstable();
    want.dedup();
    let got = live(&rel);
    let mut set = got.clone();
    set.sort_unstable();
    set.dedup();
    assert_eq!(set, want, "the head holds the input's rows, turned");
    assert_eq!(got.len(), want.len(), "each row once");
    let n = rel.len() as u32;
    let on = rel.sorted.lying(0, n).expect("one order over every row");
    assert_eq!(on.len(), 2, "on both columns: {on:?}");
    assert!(got.windows(2).all(|w| runs::cmp_vals(&on, &w[0], &w[1]).is_lt()), "they lie in order on {on:?}, distinct");
    let known: u32 = rel.sorted.within(&on, 0, n).iter().map(|(a, b)| b - a).sum();
    assert_eq!(known, n, "that order recorded over every row");
}

/// A reader's probe of a relation by the columns its rows are recorded to lie in reads them in place: none put in
/// an order, no index built in its block. A derived relation lies in its first order (kept as its first order's
/// runs); a relation declared sorted whose rows came in order on another column (a join's output, in its probe side's
/// order: decision 0456 K7, `sorted_on_one`) keeps no order, only the record, and was given a hash index in its block
/// at its reader's open. Each key's rows are the relation's.
#[test]
fn a_reader_probing_the_columns_a_relation_lies_in_builds_nothing() {
    let db = connection();
    let (derived, _) = derived(&db, "open_lying", &shuffled());
    let mut sorted = Rel::new("on_one", b"ii", &[0, 1]);
    sorted.ordered = true;
    for i in 0..2000i64 {
        assert!(sorted.push(&[(i * 7919) % 1500, i / 3]));
    }
    let sorted = InRel::moved(sorted);
    assert_eq!(sorted.sorted.within(&[1], 0, sorted.n as u32), vec![(0, 2000)], "left in column 1's order, recorded");
    assert!(sorted.chains.is_empty(), "no order kept");
    // The derived relation's order: its writer's (`plan_orders`), each probe by its leading columns.
    let on = derived.sorted.lying(0, derived.n as u32).expect("one order over every row");
    for (name, rel, probes) in [("derived", &*derived, vec![vec![on[0]], on.to_vec()]), ("sorted on one", &sorted, vec![vec![1]])] {
        let rows = live(rel);
        for cols in probes {
            let before = runs::ordered_here();
            let mut checked = 0;
            for row in rows.iter().step_by(97) {
                let key: Vec<i64> = cols.iter().map(|&c| row[c]).collect();
                let mut got: Vec<[i64; 2]> = Vec::new();
                rel.probe_each(&cols, &key, &mut |v| got.push([v(0), v(1)]));
                let mut want: Vec<[i64; 2]> = rows.iter().filter(|r| cols.iter().zip(&key).all(|(&c, &k)| r[c] == k)).copied().collect();
                got.sort_unstable();
                want.sort_unstable();
                assert_eq!(got, want, "{name} by {cols:?} = {key:?}");
                checked += 1;
            }
            assert!(checked > 10);
            assert!(rel.index(&cols).block.is_none(), "{name} by {cols:?}: no index built in its block");
            assert_eq!(runs::ordered_here() - before, 0, "{name} by {cols:?}: its rows read where they lie, none put in an order");
        }
    }
}

/// AD-005, AD-006: a closure writes its rows in its seeds' order and notes it as it writes them. `r(a, c) :- s(a, c)`,
/// `r(a, c) :- r(a, b), e(b, c)`: the seeds lie in order on `(a, c)`, the walk makes `c` anew. Run by reach (bit rows
/// and chains), a seed's rows come in its reach's order, which is no order of `c`'s values: every row is recorded in
/// order on `a`, with none sorted or scanned to find it (a reader of `(a, c)` reads `a`'s rows and tests `c`). Run as
/// a keyed walk, they lie in `(a, c)` (`a_closures_readers_rows_are_recorded_in_the_walks_order_as_written`).
#[test]
fn a_closures_rows_are_recorded_in_their_seeds_order_as_written() {
    let db = connection();
    let seeds: Vec<String> = (0..400).map(|i| format!("({}, {})", (i * 7919) % 97, i % 40)).collect();
    // The edges given in their order, as a derived relation's lie (its first order).
    let mut edges: Vec<(i64, i64)> = (0..60i64).flat_map(|i| [(i, (i * 13 + 1) % 60), (i, (i * 7 + 3) % 60)]).collect();
    edges.sort_unstable();
    edges.dedup();
    let edges: Vec<String> = edges.iter().map(|(a, b)| format!("({a}, {b})")).collect();
    db.execute_batch(&format!("CREATE TABLE s(c0, c1); INSERT INTO s VALUES {};\nCREATE TABLE e(c0, c1); INSERT INTO e VALUES {};", seeds.join(", "), edges.join(", "))).unwrap();
    let src = |t: &str| format!("t:b:{}:{}:ii", hex(t), hex("c0, c1"));
    let seed = format!("pos {} v0 v1\nhead v0 v1", src("s"));
    let walk = format!("pos d0 v0 v1\npos {} v1 v2\nhead v0 v2", src("e"));
    open(&db, &format!("name clo\nrel clo ii empty\nnowrite\nseed 0 {}\njoin 0 0 {}", hex(&seed), hex(&walk))).unwrap();
    let form = component(&db, "clo").unwrap().lock().unwrap().form.as_ref().map(|f| f.name().to_string());
    assert!(form.is_some(), "the component runs as its closure");
    assert_eq!(run(&db, "clo", 0).unwrap().split_whitespace().last(), Some("1"));
    let comp = component(&db, "clo").unwrap();
    let comp = comp.lock().unwrap();
    let store = comp.store.read().unwrap();
    let rel = &store.rels[0];
    let n = rel.n as u32;
    let mut got: Vec<(i64, i64)> = (0..rel.n).filter(|&i| !rel.dead(i as u32)).map(|i| { let r = rel.row(i); (r[0], r[1]) }).collect();
    got.sort_unstable();
    got.dedup();
    assert!(got.len() > 400, "the walk made rows past its seeds: {}", got.len());
    let known: u32 = rel.sorted.within(&[0], 0, n).iter().map(|(a, b)| b - a).sum();
    assert_eq!(known, n, "{form:?}: every row recorded in order on `a` ({known} of {n})");
}

/// AD-005, AD-006: a keyed closure's reader (the climb's ends, decision 0561) writes its head's rows in the walk rows'
/// order, and notes it through its head's columns: `h(b, a) :- r(a, b)` over a walk whose depths each lie in order on
/// `(a, b)` is recorded in order on its columns 1 and 0 over every row.
#[test]
fn a_closures_readers_rows_are_recorded_in_the_walks_order_as_written() {
    let db = connection();
    let seeds: Vec<String> = (0..400).map(|i| format!("({}, {})", (i * 7919) % 97, i % 40)).collect();
    // The edges given in their order, as a derived relation's lie (its first order).
    let mut edges: Vec<(i64, i64)> = (0..60i64).flat_map(|i| [(i, (i * 13 + 1) % 60), (i, (i * 7 + 3) % 60)]).collect();
    edges.sort_unstable();
    edges.dedup();
    let edges: Vec<String> = edges.iter().map(|(a, b)| format!("({a}, {b})")).collect();
    db.execute_batch(&format!("CREATE TABLE s(c0, c1); INSERT INTO s VALUES {};\nCREATE TABLE e(c0, c1); INSERT INTO e VALUES {};", seeds.join(", "), edges.join(", "))).unwrap();
    let src = |t: &str| format!("t:b:{}:{}:ii", hex(t), hex("c0, c1"));
    let seed = format!("pos {} v0 v1\nhead v0 v1", src("s"));
    let walk = format!("pos d0 v0 v1\npos {} v1 v2\nhead v0 v2", src("e"));
    let reader = "pos d0 v0 v1\nhead v1 v0";
    open(&db, &format!("name clr\nrel clr ii empty\nrel clr_h ii empty\nnowrite\nseed 0 {}\njoin 0 0 {}\njoin 1 0 {}", hex(&seed), hex(&walk), hex(reader))).unwrap();
    let form = component(&db, "clr").unwrap().lock().unwrap().form.as_ref().map(|f| f.name().to_string());
    assert_eq!(form.as_deref(), Some("keyed walk"), "the component runs as its keyed closure, the reader at its ends");
    assert_eq!(run(&db, "clr", 0).unwrap().split_whitespace().last(), Some("1"));
    let comp = component(&db, "clr").unwrap();
    let comp = comp.lock().unwrap();
    let store = comp.store.read().unwrap();
    let (walk, h) = (&store.rels[0], &store.rels[1]);
    assert_eq!(h.n, walk.n, "a head row for each walk row");
    let n = h.n as u32;
    let known: u32 = h.sorted.within(&[1, 0], 0, n).iter().map(|(a, b)| b - a).sum();
    assert_eq!(known, n, "every reader row recorded in the walk's order `(a, c)`, its columns 1 and 0 ({known} of {n})");
    // The walk's depths each one run in its seeds' order.
    let w = walk.n as u32;
    let known: u32 = walk.sorted.within(&[0, 1], 0, w).iter().map(|(a, b)| b - a).sum();
    assert_eq!(known, w, "every walk row recorded in order on `(a, c)` ({known} of {w})");
}

/// AD-005: a gate passes its source's rows to its `done` relation in their order, and notes it: the source's
/// record carried as it is. A source the class made lies in its first order; its gate's rows are recorded so over
/// every row.
#[test]
fn a_gates_rows_are_recorded_in_their_sources_order_as_passed() {
    let db = connection();
    let seeds: Vec<String> = (0..3000).map(|i| format!("({}, {})", (i * 7919) % 2500, (i * 104_729) % 17)).collect();
    db.execute_batch(&format!("CREATE TABLE s(c0, c1); INSERT INTO s VALUES {};", seeds.join(", "))).unwrap();
    let seed = format!("pos t:b:{}:{}:ii v0 v1\nhead v0 v1", hex("s"), hex("c0, c1"));
    open(&db, &format!("name gat\nrel gat ii empty\nrel gat_done ii empty\nnowrite\nseed 0 {}\ngate 1 0 - -", hex(&seed))).unwrap();
    assert_eq!(run(&db, "gat", 0).unwrap().split_whitespace().last(), Some("1"));
    let comp = component(&db, "gat").unwrap();
    let comp = comp.lock().unwrap();
    let store = comp.store.read().unwrap();
    let (src, done) = (&store.rels[0], &store.rels[1]);
    let (ns, n) = (src.n as u32, done.n as u32);
    assert!(n > 2000 && n == ns, "the gate passed every row: {n} of {ns}");
    assert_eq!(src.sorted.within(&[0, 1], 0, ns).iter().map(|(a, b)| b - a).sum::<u32>(), ns, "the source lies in its first order");
    let known: u32 = done.sorted.within(&[0, 1], 0, n).iter().map(|(a, b)| b - a).sum();
    assert_eq!(known, n, "every gate row recorded in the source's order ({known} of {n})");
}

/// AD-006: a keyed closure of two walks (`r(a, c) :- r(a, b), e(b, c)` and `r(a, c) :- r(a, b), f(b, c)`) writes each
/// depth's rows in the read rows' order: the walks' rows merged on their read row, then the walked column, so every
/// row lies, and is recorded, in the seeds' order `(a, c)`.
#[test]
fn a_closure_of_two_walks_writes_its_rows_in_the_read_rows_order() {
    let db = connection();
    let seeds: Vec<String> = (0..400).map(|i| format!("({}, {})", (i * 7919) % 97, i % 40)).collect();
    let sorted = |f: &dyn Fn(i64) -> i64| { let mut e: Vec<(i64, i64)> = (0..60i64).map(|i| (i, f(i))).collect(); e.sort_unstable(); e.iter().map(|(a, b)| format!("({a}, {b})")).collect::<Vec<_>>().join(", ") };
    db.execute_batch(&format!("CREATE TABLE s(c0, c1); INSERT INTO s VALUES {};\nCREATE TABLE e(c0, c1); INSERT INTO e VALUES {};\nCREATE TABLE f(c0, c1); INSERT INTO f VALUES {};", seeds.join(", "), sorted(&|i| (i * 13 + 1) % 60), sorted(&|i| (i * 7 + 3) % 60))).unwrap();
    let src = |t: &str| format!("t:b:{}:{}:ii", hex(t), hex("c0, c1"));
    let seed = format!("pos {} v0 v1\nhead v0 v1", src("s"));
    let walk_e = format!("pos d0 v0 v1\npos {} v1 v2\nhead v0 v2", src("e"));
    let walk_f = format!("pos d0 v0 v1\npos {} v1 v2\nhead v0 v2", src("f"));
    let reader = "pos d0 v0 v1\nhead v1 v0";
    open(&db, &format!("name clw\nrel clw ii empty\nrel clw_h ii empty\nnowrite\nseed 0 {}\njoin 0 0 {}\njoin 0 0 {}\njoin 1 0 {}", hex(&seed), hex(&walk_e), hex(&walk_f), hex(reader))).unwrap();
    let form = component(&db, "clw").unwrap().lock().unwrap().form.as_ref().map(|f| f.name().to_string());
    assert_eq!(form.as_deref(), Some("keyed walk"), "the component runs as its keyed closure");
    assert_eq!(run(&db, "clw", 0).unwrap().split_whitespace().last(), Some("1"));
    let comp = component(&db, "clw").unwrap();
    let comp = comp.lock().unwrap();
    let store = comp.store.read().unwrap();
    let walk = &store.rels[0];
    let w = walk.n as u32;
    assert!(w > 400, "the walks made rows past their seeds: {w}");
    let known: u32 = walk.sorted.within(&[0, 1], 0, w).iter().map(|(a, b)| b - a).sum();
    assert_eq!(known, w, "every walk row recorded in order on `(a, c)` ({known} of {w})");
}

/// AD-008: an answer's rows (decision 0065 §2a) come with the order its answerer read them in (`Given`'s runs), kept
/// through the answers' merging (`append`) and a request's share of them (`filtered`); `add` notes each run as its
/// rows land, a row held already left out. Two answers, each in order on `(a, b)`, the second's new rows past the
/// first's: the produced relation's rows are recorded in order on `(a, b)`, one range.
#[test]
fn an_answers_rows_are_recorded_in_the_order_its_answerer_gave_them() {
    let db = connection();
    db.execute_batch("CREATE TEMP TABLE want(c0); INSERT INTO want VALUES (1); CREATE TEMP TABLE req(c0); CREATE TEMP TABLE got(c0, c1);").unwrap();
    let spec = "name ans\nrel want i\nrel req i empty\nrel got ii empty\nnowrite\nrequest 1\nproduced 2\n\
                rule 1 0 - - key ; ecols ; pat v0 ; head v0";
    open(&db, spec).unwrap();
    assert_eq!(run(&db, "ans", 0).unwrap().rsplit(' ').next(), Some("2"), "paused for its request");
    let pending_rows = pending(&db, "ans").unwrap();
    assert_eq!(pending_rows.len(), 1);
    let run_of = |lo: i64| -> Vec<Vector<i64>> { (0..500i64).map(|i| rerail_blocks::vector![lo + i / 7, i % 7]).collect() };
    let mut given = Given::in_order(run_of(0), vec![0, 1]);
    given.append(Given::in_order(run_of(10), vec![0, 1]));
    // A request's share: every third row, its runs' orders kept.
    let share = given.filtered(|r| r[1] % 3 != 2);
    let kept = run_of(0).iter().filter(|r| r[1] % 3 != 2).count();
    assert_eq!(share.runs().map(|(a, b, c)| (b - a, c.to_vec())).collect::<Vec<_>>(), vec![(kept, vec![0, 1]), (kept, vec![0, 1])]);
    let distinct = share.iter().collect::<std::collections::BTreeSet<_>>().len();
    assert!(distinct < share.len(), "the runs overlap");
    assert_eq!(add(&db, "ans", "got", &share).unwrap(), distinct, "the rows new to it");
    let comp = component(&db, "ans").unwrap();
    let comp = comp.lock().unwrap();
    let store = comp.store.read().unwrap();
    let got = &store.rels[2];
    let n = got.n as u32;
    let runs: Vec<(u32, u32)> = got.sorted.within(&[0, 1], 0, n);
    assert_eq!(runs.iter().map(|(a, b)| b - a).sum::<u32>(), n, "every row recorded in order on `(a, b)`: {runs:?}");
    // The second run's rows new to it all follow the first's in order: the two land as one range.
    assert_eq!(runs, vec![(0, n)], "one range: {runs:?}");
}

/// A walk's head rows arrive in the order its plan derives (`arrives::of_join`) from the order its scan's rows lie in,
/// and the walk checks each row it makes against it (debug builds, `OrderCheck`): rows read in order on `[0, 1]` and
/// turned (`head v1 v0`) come in order on the head's `[1, 0]`. A probe after the scan, its bindings put in order by
/// its key a batch at a time (the keyed batch, E5), makes rows in order on the key, then the scan's order. The check
/// on in any build (`OrderVerified`): a release build checks only under `RERAIL_ORDER_VERIFY`.
#[test]
fn a_walks_rows_arrive_in_the_order_its_plan_derives() {
    use crate::code_rule_dsl::logic::plan::arrives::{Arrives, of_join};
    let _verified = super::OrderVerified::on();
    with_join_classes(false, || {
        let db = connection();
        let n = 3000usize;
        let flat: Vector<i64> = (0..n as i64).flat_map(|i| [i / 17, i % 17]).collect();
        adopt(&db, "derive_in", InRel::from_flat_in_order(flat, n, b"ii".to_vec(), &[0, 1]));
        let edges: Vector<i64> = (0..17i64).flat_map(|b| [b, b * 3 % 5, b, b + 100]).collect();
        adopt(&db, "derive_edge", InRel::from_flat(edges, 34, b"ii".to_vec()));
        let probed = format!("pos r:{} v0 v1\npos r:{} v1 v2\nhead v1 v0 v2", hex("derive_in"), hex("derive_edge"));
        let spec = super::spec::JoinSpec::parse(&probed).unwrap();
        let scan = |at: usize, _: &super::spec::Source, _: &[usize]| if at == 0 { Arrives::on(&[0, 1]) } else { None };
        assert_eq!(of_join(&spec, &[], None, &mut scan.clone(), &mut |_| None).unwrap().cols, vec![1, 0], "the scan's order, turned");
        assert_eq!(of_join(&spec, &[], None, &mut scan.clone(), &mut |at| (at == 1).then_some(1)).unwrap().cols, vec![0, 1], "batched by v1: on it, then the scan's");
        for (name, types, body, rows) in [("derive_turned", "ii", format!("pos r:{} v0 v1\nhead v1 v0", hex("derive_in")), n), ("derive_probed", "iii", probed, 2 * n)] {
            let before = ORDER_CHECKED.load(std::sync::atomic::Ordering::Relaxed);
            open(&db, &format!("name {name}\nrel {name} {types} empty\nnowrite\nseed 0 {}", hex(&body))).unwrap();
            run(&db, name, 0).unwrap();
            let checked = ORDER_CHECKED.load(std::sync::atomic::Ordering::Relaxed) - before;
            assert!(checked >= rows as u64, "{name}: {checked} of its {rows} rows checked in its plan's order");
            close(&db, name).unwrap();
        }
    });
}

/// A seed run from its level's pairs (`level::prefetch`) enters its walk at the third step: the pairs bind the first
/// two. The second step's keyed batch never runs there, and its row program takes in none of the third's, so the
/// third's keyed batch puts the bindings in order by its own key, and the plan of the head's order counts it
/// (`regroups_from`). Counted from the first step, the second's program said the third's batch absorbed, the plan
/// modelled no regroup, and the head's rows broke the order recorded for them (`reach_edges` over `all`, where
/// `flow0`'s walk searching it by fences missed rows). Each head row is checked against its plan's order
/// (`OrderVerified`: a debug build stops at one out of it), and the head holds the rows of the walk without pairs.
#[test]
fn a_seed_from_its_levels_pairs_plans_its_head_from_the_step_it_enters_at() {
    let _run = crate::code_rule_dsl::logic::run::scope(crate::code_rule_dsl::logic::native::width::Settings::from_env);
    let _verified = super::OrderVerified::on();
    let n = 6000i64;
    // The scan in order on its first column, its second scrambled; two rows on the right a lead value (a probe, not
    // a lookup of one row), and one row of the last atom a pair of the two (its key's value in no order of the lead).
    let lead: Vector<i64> = (0..n).flat_map(|i| [i, (i * 7919) % n]).collect();
    let right: Vector<i64> = (0..n).flat_map(|i| [i, 0, i, 1]).collect();
    let last: Vector<i64> = (0..n).flat_map(|v| [v, 0, 2 * v + 100_000, v, 1, 2 * v + 100_001]).collect();
    let body = format!("pos r:{} v0 v1\npos r:{} v0 v2\npos r:{} v1 v2 v3\nhead v0 v3", hex("pp_lead"), hex("pp_right"), hex("pp_last"));
    let rows = |paired: bool| -> Vec<[i64; 2]> {
        with_join_classes(false, || {
            let db = connection();
            adopt(&db, "pp_lead", InRel::from_flat_in_order(lead.clone(), n as usize, b"ii".to_vec(), &[0, 1]));
            adopt(&db, "pp_right", InRel::from_flat_in_order(right.clone(), 2 * n as usize, b"ii".to_vec(), &[0, 1]));
            adopt(&db, "pp_last", InRel::from_flat(last.clone(), 2 * n as usize, b"iii".to_vec()));
            open(&db, &format!("name pp\nrel pp ii empty\nnowrite\nseed 0 {}", hex(&body))).unwrap();
            set_budgets(&db, "pp", &[(0, Some(1 << 40))]).unwrap();
            if paired {
                assert_eq!(prefetch_joins(&db, &[super::spec::JoinSpec::parse(&body).unwrap().encode()]).unwrap(), 1, "the batch sent");
            }
            let used = level_counts().1;
            run(&db, "pp", 0).unwrap();
            assert_eq!(level_counts().1 - used, u64::from(paired), "run from its pairs where they were sent");
            close(&db, "pp").unwrap();
            live(&held(&db, "pp").expect("the head"))
        })
    };
    let want: Vec<[i64; 2]> = (0..n).flat_map(|i| { let v = (i * 7919) % n; [[i, 2 * v + 100_000], [i, 2 * v + 100_001]] }).collect();
    assert_eq!(rows(false), want, "walked: the head's rows, in order");
    assert_eq!(rows(true), want, "from its pairs: the same rows, in order");
}

/// A head whose plan's order covers its first order (AD-010) is settled with no row put in order: each walk's rows a
/// planned run of its fresh rows, none compared with the last, the runs merged and their repeats dropped as
/// neighbours. Two rules write it here, from two inputs in order, with rows in common. The same rules over the same
/// rows shuffled: an input given flat is recorded as its rows lie (`stated_sorted`, AD-015: no row in no order), in
/// short runs, and each writer writes in its input's runs: none is compared with the last, none put in order. The
/// head's rows are the inputs' set, in order, and recorded so. Both by the walk and by the rule's join class.
#[test]
fn a_planned_heads_waves_are_settled_with_no_row_put_in_order() {
    for class in [false, true] { with_join_classes(class, || {
        let db = connection();
        let n = 3000usize;
        let rows = |off: i64| -> Vector<i64> { (0..n as i64).flat_map(|i| [(i + off) / 17, (i + off) % 17]).collect() };
        adopt(&db, "plan_a", InRel::from_flat_in_order(rows(0), n, b"ii".to_vec(), &[0, 1]));
        adopt(&db, "plan_b", InRel::from_flat_in_order(rows(1000), n, b"ii".to_vec(), &[0, 1]));
        let shuffled = |off: i64| -> Vector<i64> { (0..n as i64).map(|i| (i * 7919) % n as i64).flat_map(|i| [(i + off) / 17, (i + off) % 17]).collect() };
        adopt(&db, "loose_a", InRel::from_flat(shuffled(0), n, b"ii".to_vec()));
        adopt(&db, "loose_b", InRel::from_flat(shuffled(1000), n, b"ii".to_vec()));
        for (name, a, b, planned) in [("planned_head", "plan_a", "plan_b", true), ("loose_head", "loose_a", "loose_b", false)] {
            let rule = |input: &str| hex(&format!("pos r:{} v0 v1\nhead v0 v1", hex(input)));
            open(&db, &format!("name {name}\nrel {name} ii empty\nnowrite\nseed 0 {}\nseed 0 {}", rule(a), rule(b))).unwrap();
            let (before, compared) = (runs::ordered_here(), ROWS_COMPARED.with(std::cell::Cell::get));
            run(&db, name, 0).unwrap();
            close(&db, name).unwrap();
            let ordered = runs::ordered_here() - before;
            let compared = ROWS_COMPARED.with(std::cell::Cell::get) - compared;
            let _ = planned;
            assert_eq!((ordered, compared), (0, 0), "{name} (class {class}): rows put in order, and compared with the last");
            let rel = held(&db, name).expect("the head");
            let got = live(&rel);
            let want: Vec<[i64; 2]> = (0..n as i64 + 1000).map(|i| [i / 17, i % 17]).collect();
            assert_eq!(got, want, "{name}: the inputs' rows, each once, in order");
            let m = rel.len() as u32;
            let known: u32 = rel.sorted.within(&[0, 1], 0, m).iter().map(|(a, b)| b - a).sum();
            assert_eq!(known, m, "{name}: the order recorded over every row");
        }
    }) }
}

/// A keyed batch of a step that an earlier step's row program takes in (`Fused::steps`: a lookup and a test after a
/// probe, its spanning form's) never runs: the bindings reach the head in the earlier batch's order, not that step's
/// key's. The walk's plan models no regroup there. Found on the corpus (`reach_edges`, RERAIL_ORDER_VERIFY): the plan
/// said the head came in order on the lookup's key, and the rows of one batch did not.
#[test]
fn a_keyed_batch_a_row_program_takes_in_puts_no_binding_in_order() {
    with_join_classes(false, || {
        let db = connection();
        let a: Vector<i64> = (0..600i64).collect();
        adopt(&db, "absorbed_a", InRel::from_flat_in_order(a, 600, b"i".to_vec(), &[0]));
        let b: Vector<i64> = (0..4000i64).flat_map(|i| [(i * 7919) % 4000 + 10_000, (i * 31) % 600]).collect();
        adopt(&db, "absorbed_b", InRel::from_flat(b, 4000, b"ii".to_vec()));
        let c: Vector<i64> = (0..4000i64).flat_map(|i| [(i * 7919) % 4000 + 10_000, 0, 0, (i * 13) % 97, if i % 3 == 0 { 936 } else { 1 }, 0, 0]).collect();
        adopt(&db, "absorbed_c", InRel::from_flat(c, 4000, b"iiiiiii".to_vec()));
        let body = format!("pos r:{a} v0\npos r:{b} v1 v0\npos r:{c} v1 _ _ v2 _ _ _\npos r:{c} v3 _ _ v2 i:936 _ _\npos r:{b} v3 v4\nne v4 v0\nhead v1 v3",
            a = hex("absorbed_a"), b = hex("absorbed_b"), c = hex("absorbed_c"));
        // Debug builds check each head row against the order the plan derives: a regroup the walk never makes fails.
        open(&db, &format!("name absorbed_head\nrel absorbed_head ii empty\nnowrite\nseed 0 {}", hex(&body))).unwrap();
        run(&db, "absorbed_head", 0).unwrap();
        close(&db, "absorbed_head").unwrap();
        let rel = held(&db, "absorbed_head").expect("the head");
        assert!(rel.len() > 256, "more rows than a batch: {}", rel.len());
    });
}

/// A writer whose plan orders its head on the first order's leading columns alone (a wildcard ends its scan's order:
/// `pos in v0 _ v1`, the head `(v0, v1)`) writes runs led by them (AD-013): none of its rows is compared with the
/// last, and the settle puts in order only the rows tied on the leading column, not the run. Rows alone on their
/// value stay where they came. The head holds its rows in order, recorded so. By the walk and by the class.
#[test]
fn a_led_runs_ties_alone_are_put_in_order() {
    for class in [false, true] { with_join_classes(class, || {
        let db = connection();
        // 1,000 values alone on column 0, then 200 values with 10 rows each whose column 2 falls as column 1 rises.
        let mut flat: Vec<i64> = (0..1000i64).flat_map(|a| [a, 0, a]).collect();
        flat.extend((0..2000i64).flat_map(|i| [1000 + i / 10, i % 10, 9 - i % 10]));
        let n = flat.len() / 3;
        adopt(&db, "led_in", InRel::from_flat_in_order(flat.into_iter().collect(), n, b"iii".to_vec(), &[0, 1, 2]));
        let name = if class { "led_head_c" } else { "led_head_w" };
        let rule = hex(&format!("pos r:{} v0 _ v1\nhead v0 v1", hex("led_in")));
        open(&db, &format!("name {name}\nrel {name} ii empty\nnowrite\nseed 0 {rule}")).unwrap();
        let (before, compared) = (runs::ordered_here(), ROWS_COMPARED.with(std::cell::Cell::get));
        run(&db, name, 0).unwrap();
        close(&db, name).unwrap();
        let ordered = runs::ordered_here() - before;
        let compared = ROWS_COMPARED.with(std::cell::Cell::get) - compared;
        assert_eq!((ordered, compared), (2000, 0), "{name}: the tied rows alone put in order, none compared with the last");
        let rel = held(&db, name).expect("the head");
        let got = live(&rel);
        let mut want: Vec<[i64; 2]> = (0..1000i64).map(|a| [a, a]).chain((0..2000i64).map(|i| [1000 + i / 10, 9 - i % 10])).collect();
        want.sort_unstable();
        assert_eq!(got, want, "{name}: its rows in order");
        let m = rel.len() as u32;
        let known: u32 = rel.sorted.within(&[0, 1], 0, m).iter().map(|(a, b)| b - a).sum();
        assert_eq!(known, m, "{name}: the order recorded over every row");
    }) }
}

/// A writer whose head leads with its scan's node's document (`head d n x :- in(n, x), docof(n, d)`, the corpus's
/// `_rr_dk` heads), its reader probing it by `(d, n)`, takes its scan's run as cut where the node passes to a document
/// of a lower key (`document_starts`): each document's nodes are one range of cells, here located ones, a document's
/// key above each node's place, so the keys rise with the nodes and the run is not cut. The document does not fall in
/// the run, so it is a planned run in its reader's order `(d, n, x)`: the relation keeps that order, and no row is put
/// in order or compared with the last. Before, its plan derived `(n, x)` alone, and pass 1 stored it so, off its
/// reader's order. By the walk and by the class.
#[test]
fn a_heads_document_of_its_scans_node_cuts_its_runs_by_document() {
    use rerail_blocks::located::Located;
    for class in [false, true] { with_join_classes(class, || {
        let db = connection();
        // Three documents' nodes, 500 each, in one run in order on the node; a node's value falls as its place rises.
        let flat: Vec<i64> = [3i64, 5, 9].iter().flat_map(|&d| (0..500u32).flat_map(move |p| [Located::of(d, p * 2).0, 1000 - i64::from(p)])).collect();
        let n = flat.len() / 2;
        let input = InRel::from_flat_in_order(flat.into_iter().collect(), n, b"ii".to_vec(), &[0, 1]);
        assert_eq!(input.runs().len(), 1, "one recorded run over the three documents");
        adopt(&db, "by_doc_in", input);
        let name = if class { "by_doc_c" } else { "by_doc_w" };
        let rule = hex(&format!("pos r:{} v0 v1\ndocof v2 v0\nhead v2 v0 v1", hex("by_doc_in")));
        let reader = hex("pos d0 v0 v1 v2\npos c0 v0 v1 v3\nhead v0 v1");
        open(&db, &format!("name {name}\nrel {name} iii empty\nrel {name}_r ii empty\nnowrite\nseed 0 {rule}\njoin 1 0 {reader}")).unwrap();
        let (before, compared) = (runs::ordered_here(), ROWS_COMPARED.with(std::cell::Cell::get));
        run(&db, name, 0).unwrap();
        let first = component(&db, name).unwrap().lock().unwrap().store.read().unwrap().rels[0].first_order().to_vec();
        assert_eq!(first, [0, 1, 2], "{name}: its reader's order kept");
        close(&db, name).unwrap();
        let ordered = runs::ordered_here() - before;
        let compared = ROWS_COMPARED.with(std::cell::Cell::get) - compared;
        assert_eq!((ordered, compared), (0, 0), "{name}: rows put in order, and compared with the last");
        let rel = held(&db, name).expect("the head");
        let got: Vec<[i64; 3]> = (0..rel.len()).map(|i| { let r = rel.at(i); [r.at(0), r.at(1), r.at(2)] }).collect();
        let want: Vec<[i64; 3]> = [3i64, 5, 9].iter().flat_map(|&d| (0..500u32).map(move |p| [d, Located::of(d, p * 2).0, 1000 - i64::from(p)])).collect();
        assert_eq!(got, want, "{name}: each node's row, its document first, in order");
        let m = rel.len() as u32;
        let known: u32 = rel.sorted.within(&[0, 1, 2], 0, m).iter().map(|(a, b)| b - a).sum();
        assert_eq!(known, m, "{name}: the order recorded over every row");
    }) }
}

/// A run in order on a node column is cut where its node passes to a document whose key is below the last's
/// (`document_starts`): a document's nodes are one range of cells (`Cells::range`); located nodes' documents are their
/// keys, which rise with them, so a run of them is not cut. A value of no document is a run's alone.
#[test]
fn a_runs_rows_are_cut_where_their_documents_key_falls() {
    use rerail_blocks::located::Located;
    let located: Vec<i64> = vec![-5, -1, Located::of(2, 0).0, Located::of(2, 7).0, Located::of(4, 1).0, Located::of(7, 3).0];
    assert_eq!(document_starts(None, 0, located.len() as u32, &|id| located[id as usize]), vec![0], "keys rising with the nodes");
    // Based cells: documents keyed 7, 3 and 9 over cells 0..10, 10..20 and 20..30.
    struct Docs;
    impl crate::code_rule_dsl::facts::vtab::Cells for Docs {
        fn document(&self, cell: i64) -> Option<i64> {
            [(0, 7), (10, 3), (20, 9)].iter().find(|&&(lo, _)| (lo..lo + 10).contains(&cell)).map(|&(_, d)| d)
        }
        fn range(&self, doc: i64) -> Option<[i64; 2]> {
            [(0, 7), (10, 3), (20, 9)].iter().find(|&&(_, d)| d == doc).map(|&(lo, _)| [lo, lo + 10])
        }
        fn located(&self, cell: i64) -> i64 {
            cell
        }
        fn cell_of(&self, v: i64) -> i64 {
            v
        }
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        fn node_view(&self, _: Arc<dyn std::any::Any + Send + Sync>) -> Option<crate::code_rule_dsl::facts::vtab::ViewInPlace> {
            None
        }
    }
    let based: Vec<i64> = vec![1, 5, 9, 12, 13, 25, 40, 41];
    assert_eq!(document_starts(Some(&Docs), 0, based.len() as u32, &|id| based[id as usize]), vec![0, 3, 6, 7],
               "cut at 3's first row (below 7), not at 9's; 40 and 41 in no document, each a run");
    assert_eq!(document_starts(Some(&Docs), 4, 6, &|id| based[id as usize]), vec![4], "a range of the run: 3 then 9");
}

/// Pass 1 (`plan_orders`) prices a led run's ties as a sort of its rows: the settle's ties pass costs as much a row as
/// a whole sort. A relation whose writer's rows arrive led by column 0 alone (`pos in v0 _ v1`, the head `(v0, v1)`)
/// and whose reader probes it by column 1 keeps the readers' order `[1, 0]`: leading with column 0 would save its
/// writer no sort, only turn it into its ties' (before, priced at a row each, it took `[0, 1]`, and every reader
/// of the corpus's 309 relations so moved read them off the order it asked for). Its rows are the input's, recorded
/// in that order over every row.
#[test]
fn a_lead_that_leaves_ties_does_not_move_a_relation_off_its_readers_order() {
    let db = connection();
    let flat: Vec<i64> = (0..2000i64).flat_map(|i| [i / 10, i % 10, (i * 7919) % 500]).collect();
    adopt(&db, "readers_in", InRel::from_flat_in_order(flat.into_iter().collect(), 2000, b"iii".to_vec(), &[0, 1, 2]));
    let writer = format!("pos r:{} v0 _ v1\nhead v0 v1", hex("readers_in"));
    let reader = "pos d0 v0 v1\npos c0 v2 v1\nhead v0 v2";
    let mut spec = super::spec::ComponentSpec::parse(&format!("name readers_kept\nrel readers_kept ii empty\nrel readers_kept_r ii empty\nnowrite\nseed 0 {}\njoin 1 0 {}", hex(&writer), hex(reader))).unwrap();
    // The writer's rows as its plan estimates them (the run's planner gives each rule its steps' rows).
    for line in &mut spec.lines {
        if let super::spec::Line::Seed { est, .. } = line {
            *est = super::spec::Est(Vector::from(&[2000.0, 2000.0][..]));
        }
    }
    open_spec(&db, &spec.encode()).unwrap();
    run(&db, "readers_kept", 0).unwrap();
    let first = component(&db, "readers_kept").unwrap().lock().unwrap().store.read().unwrap().rels[0].first_order().to_vec();
    assert_eq!(first, [1, 0], "the readers' order kept");
    close(&db, "readers_kept").unwrap();
    let rel = held(&db, "readers_kept").expect("the relation");
    let mut want: Vec<[i64; 2]> = (0..2000i64).map(|i| [i / 10, (i * 7919) % 500]).collect();
    want.sort_unstable_by_key(|&[a, b]| (b, a));
    want.dedup();
    assert_eq!(live(&rel), want, "its rows, in the readers' order");
    let n = rel.len() as u32;
    let known: u32 = rel.sorted.within(&[1, 0], 0, n).iter().map(|(a, b)| b - a).sum();
    assert_eq!(known, n, "that order recorded over every row");
}

/// A class whose head makes a text (`str_concat`: its rows held until their texts are interned, `MadeHead`) over an
/// input recorded in five runs: each run's rows a planned run of the head's, started where its rows start as the held
/// rows are offered. Before, each run was started before any row was offered (all at the head's first row), and the
/// five runs' rows were taken as one run in order: rows said sorted that were not (`Sorted::note`, the document
/// rules' `rr_dk` probes, a scan of `dc_key` making node texts). The head's rows lie in order, recorded so.
#[test]
fn a_made_heads_held_rows_start_their_planned_runs_in_place() {
    with_join_classes(true, || {
        let db = connection();
        crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
        let syms = symbols(&db).unwrap();
        // Five runs, each in order, each starting below the last one's end (`Rel::push` records a run so).
        let mut r = Rel::new("x", b"is", &[0, 1]);
        for run in 0..5i64 {
            for i in 0..40i64 {
                let a = (4 - run) * 100 + i;
                let s = syms.write().unwrap().id(&format!("n{}", a % 7));
                r.push(&[a, s]);
            }
        }
        let input = InRel::moved(r);
        assert_eq!(input.runs().len(), 5, "the input recorded in five runs");
        adopt(&db, "made_in", Arc::new(input));
        let rule = hex(&format!("pos r:{} v0 v1\nfunc str_concat v2 v1 x:{}\nhead v0 v2", hex("made_in"), hex("_x")));
        open(&db, &format!("name made_head\nrel made_head is empty\nnowrite\nseed 0 {rule}")).unwrap();
        run(&db, "made_head", 0).unwrap();
        let ran: Vec<u64> = class_runs(&db, "made_head").unwrap().iter().copied().collect();
        assert!(ran.iter().any(|&n| n > 0), "the rule ran by its class: {ran:?}");
        close(&db, "made_head").unwrap();
        let rel = held(&db, "made_head").expect("the head");
        let m = rel.len() as u32;
        assert_eq!(m, 200, "a row a input row");
        let firsts: Vec<i64> = (0..rel.len()).map(|i| rel.at(i).at(0)).collect();
        assert!(firsts.is_sorted(), "its rows in order: {firsts:?}");
        let known: u32 = rel.sorted.within(&[0, 1], 0, m).iter().map(|(a, b)| b - a).sum();
        assert_eq!(known, m, "the order recorded over every row");
    });
}

/// A native result (a Rust form's rows, `retain_flat`, `retain_cells`, `retain`) is sorted whole and its repeats
/// dropped as it is held: its order is recorded over every row, and it is held by its name (AD-014). Before, it was
/// recorded in none, and each reader's plan took its rows as in no order.
#[test]
fn a_native_results_rows_are_recorded_in_the_order_they_are_sorted_in() {
    let db = connection();
    let flat: Vec<i64> = (0..500i64).rev().flat_map(|i| [i % 7, i, i % 7]).collect();
    super::retain_flat(&db, "native_flat", &flat, b"iii".to_vec()).unwrap();
    let cells: Vector<i64> = (0..500i64).rev().flat_map(|i| [i % 5, i]).collect();
    super::retain_cells(&db, "native_cells", cells, b"ii".to_vec()).unwrap();
    for (name, k) in [("native_flat", 3usize), ("native_cells", 2)] {
        let rel = held(&db, name).expect("the result");
        let m = rel.len() as u32;
        let cols: Vec<usize> = (0..k).collect();
        let known: u32 = rel.sorted.within(&cols, 0, m).iter().map(|(a, b)| b - a).sum();
        assert_eq!((m, known), (500, 500), "{name}: its rows, each once, recorded in order");
        assert_eq!(rel.table_name(), Some(name), "{name}: held by its name");
    }
}
