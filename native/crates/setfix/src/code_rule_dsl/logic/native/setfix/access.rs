//! The walker's side of the index catalogue (decision 0706 step 1): the indexes its membership steps need
//! (`needs`), what they did with them over a run (`observe`, the run's `Observed`), and a level's build ahead
//! (`prefetch`): each index that its readers' use pays for, built in parallel into its relation's block before the
//! level runs. A reader only finds one (`Csr::filter`, `Csr::bits`); none builds one.
//!
//! E4 (seed scans with a constant): a view's walks of a column it keeps no index of, by chunk (`observe_walk`), priced
//! against its value index built ahead (`Source::build_value_index`).
//!
//! E3 (grouped aggregates): a scalar step's probes of its bag, and its input's rows, priced against a whole summary
//! built in one pass (`scalars::build_ahead`).
//!
//! E2 (membership): node bits for a test by one column (decision 0694), a filter for one by several, read before the
//! exact probe. A test the filter rejects reads no row.

use rerail_context::CarriedExt;
use super::{InRel, JoinRule, Key, Src, Step};
use crate::code_rule_dsl::logic::device::Ahead;
use crate::code_rule_dsl::logic::access::{self, Access, Kind, Use};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

pub(super) use crate::code_rule_dsl::logic::access::Observed;

/// What the build batches made in the run: indexes built, by kind (node bits, filters), the rows they read,
/// views' value indexes, and orders (E5).
#[derive(Default)]
pub(super) struct Built(Mutex<[u64; 5]>);

/// Whether compiled step `i` of `j` is a membership test the walker reads an index for (`run_join_in_each`'s: not the
/// first, not a delta's, not fused or ranged, binding nothing or negated, keyed, no tests of its own columns): its
/// `Access`, and whether it is negated.
pub(super) fn needs(j: &JoinRule, i: usize) -> Option<(Access, bool)> {
    let Step::Atom { src: src @ Src::In(rel, ix), neg, keys, binds, tests } = &j.steps[i] else { return None };
    if i == 0 || !(*neg || binds.is_empty()) || keys.is_empty() || !tests.is_empty() || j.fused[i].is_some() || j.ranges[i].is_some() {
        return None;
    }
    let (rel, ix) = j.src_in(rel, ix);
    // A view's test of a bound node against a constant: its source's bits for the constant, on the view's bound name.
    if let Some(v) = &rel.view {
        let (node, col, k) = super::cands::value_bits_need(j, src, keys, tests)?;
        let of = v.of.as_deref().or(rel.name.get().map(String::as_str))?;
        return Some((Access { rel: of.to_owned(), kind: Kind::ValueBits(node as u16, col as u16, k) }, *neg));
    }
    let name = rel.name.get()?;
    if ix.cols.len() != keys.len() {
        return None;
    }
    Some((Access::membership(name, keys.iter().map(|&(c, _)| c as u16)), *neg))
}

/// Adds what `j`'s membership steps did since their counts were last taken (`counts`, per compiled step, in and out)
/// to the run's `Observed`.
pub(super) fn observe(j: &JoinRule, counts: &[(u64, u64)]) {
    let mut seen: Vec<(Access, Use)> = Vec::new();
    for (i, &(tests, out)) in counts.iter().enumerate() {
        if tests == 0 {
            continue;
        }
        if super::kinds::trace() && let Step::Atom { src, neg, keys, binds, tests: t, .. } = &j.steps[i] {
            let name = match src { Src::In(r, x) => j.src_in(r, x).0.name.get().cloned().unwrap_or_default(), Src::Delta(_) => "delta".into(), Src::Full(_) => "full".into(), Src::FullMulti(..) => "multi".into() };
            if std::env::var_os("RERAIL_STEP_FORMS").is_some() {
                let form = match super::kinds::batches(j, true, None, None).get(i) { Some(Some((super::kinds::Batched::Own(_), _))) => "own", Some(Some((super::kinds::Batched::Keyed(_), _))) => "keyed", Some(Some((super::kinds::Batched::Held(_), _))) => "pairs", _ => "walk" };
                eprintln!("RERAIL_STEP_FORM\t{name}\tkeys {:?} binds {:?} neg {neg} first {}\t{form}\t{tests}\t{out}", keys.iter().map(|&(c, k)| (c, matches!(k, Key::Slot(_)))).collect::<Vec<_>>(), binds.iter().map(|b| b.0).collect::<Vec<_>>(), i == 0);
            }
            if name == "kind" {
                eprintln!("RERAIL_KIND_TRACE steps kind first {} neg {neg} keys {} binds {} tests {} fused {} ranged {} batchable {} in {tests} out {out}", i == 0, keys.len(), binds.len(), t.len(), j.fused[i].is_some(), j.ranges[i].is_some(), super::kinds::own_read(j, i).is_some());
            }
        }
        // A scalar step over a complete input (E3): its probes, and the rows its input held, for its summary's price.
        if let Step::Scalar { src: Src::In(rel, _), bag, bound: None, .. } = &j.steps[i] {
            let rel = j.bound(rel);
            if let (Some(name), None, Some(bag)) = (rel.name.get(), rel.view.as_ref(), bag.as_ref()) {
                seen.push((Access { rel: name.clone(), kind: j.bound(bag).access() }, Use { tests, found: rel.len() as u64 }));
            }
            continue;
        }
        // A keyed read of a derived input (the order planner's record, `serving::note`): its probes and the rows they
        // found, by the key's columns, whatever form served it. A membership step's too (`needs`): its open opens the
        // read's index as any step's does, so its form is planned and built at freeze (P4).
        if let Step::Atom { src: Src::In(rel, ix), keys, .. } | Step::Scalar { src: Src::In(rel, ix), keys, .. } = &j.steps[i]
            && !keys.is_empty()
        {
            let (rel, _) = j.src_in(rel, ix);
            if rel.view.is_none() && !rel.base && let Some(name) = rel.name.get() {
                let cols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
                let test = matches!(&j.steps[i], Step::Atom { binds, .. } if binds.is_empty());
                super::serving::note(name, rel.k, &cols, tests, out, test, j.classed.get() > 0, rel.len() as u64);
            }
        }
        // A keyed probe of a held input (E5): the index it reads on its key's columns, whatever its form (the order a
        // probe makes, an index in the input's block, a kept chain): its probes, the rows its input held, and this
        // plan as a reader. The search prices the probe by it (`orders_of`); a membership test's is E2's.
        if let Step::Atom { src: Src::In(rel, ix), keys, .. } | Step::Scalar { src: Src::In(rel, ix), keys, .. } = &j.steps[i]
            && !keys.is_empty()
            && needs(j, i).is_none()
            && order_prices()
        {
            let (rel, ix) = j.src_in(rel, ix);
            if rel.view.is_none() && !ix.keyed && let Some(name) = rel.name.get() {
                let mut cols: Vec<u16> = ix.cols.iter().map(|&c| c as u16).collect();
                cols.sort_unstable();
                rerail_prof::code_rule_dsl::logic::profile::filed::write(|r: &mut Readers| {
                    if !r.0.contains_key(name.as_str()) {
                        r.0.insert(name.clone(), BTreeMap::new());
                    }
                    let e = r.0.get_mut(name.as_str()).expect("inserted").entry(cols.clone()).or_default();
                    e.0.insert(j.spec);
                    e.1 = rel.len() as u64;
                });
                let a = Access { rel: name.clone(), kind: Kind::Order(cols) };
                seen.push((a, Use { tests, found: 0 }));
                continue;
            }
        }
        let Some((a, neg)) = needs(j, i) else {
            if trace() && let Step::Atom { src: Src::In(rel, ix), neg, binds, keys, tests } = &j.steps[i] {
                let (rel, _) = j.src_in(rel, ix);
                eprintln!("RERAIL_INDEX_TRACE not a need: step {i} rel {:?} view {} neg {neg} binds {} keys {} tests {}", rel.name.get(), rel.view.is_some(), binds.len(), keys.len(), tests.len());
            }
            continue;
        };
        let found = if neg { tests.saturating_sub(out) } else { out };
        seen.push((a, Use { tests, found: found.min(tests) }));
    }
    if seen.is_empty() {
        return;
    }
    let phase = access::current_phase();
    let o = crate::code_rule_dsl::logic::run::local::<Observed>();
    let mut guard = o.0.lock().unwrap();
    let map = guard.entry(phase).or_default();
    for (a, u) in seen {
        map.entry(a).or_default().add(u);
    }
}

/// Whether the search prices orders (decision 0706 §3; `RERAIL_ORDER_PRICES=off`, a measurement aid, prices none),
/// and so whether their readers are observed.
pub fn order_prices() -> bool {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_ORDER_PRICES").map_or(true, |v| v != "off"))
}

/// The plans (by their spec's digest) that probed each order over the run, and the rows its input held when last
/// probed (E5): an order's readers and its size. A record filed in the chunks' order (decision 0742): a chunk's search
/// prices by the orders probed in the chunks filed when it began, and in its own, never by a chunk's beside it. By
/// relation, then by the order's columns (sorted): a search reads a relation's orders for each input it prices, a
/// lookup of its name (by `Access`, a range of a map whose keys compared names at each step: `all`'s searches spent
/// 0.3% of the run's cycles there).
#[derive(Clone, Default)]
struct Readers(std::collections::HashMap<String, BTreeMap<Vec<u16>, (BTreeSet<u64>, u64)>>);

impl rerail_prof::code_rule_dsl::logic::profile::filed::Filed for Readers {
    /// A later chunk's readers join an order's; its size is the later's.
    fn absorb(&mut self, later: &Self) {
        for (rel, orders) in &later.0 {
            let mine = self.0.entry(rel.clone()).or_default();
            for (cols, (plans, rows)) in orders {
                let e = mine.entry(cols.clone()).or_default();
                e.0.extend(plans.iter().copied());
                e.1 = *rows;
            }
        }
    }
}

/// Decision 0706 §3: the orders the search prices with, of one relation, `rel`. Each order the run's readers have
/// probed is scheduled: built ahead of its level (`orders_ahead`) at its build over the rows its input held, shared by
/// the plans that read it. One not listed is absent, its whole build the price of the plan that would read it first.
/// Each is given by its columns as a mask, with the share of its build a reader pays. The search asks them a join at a time; every order the run had probed, copied for each search, grew
/// with the run (2,337 of the plan search's 4,762 busy samples over the data layer's 50 files). An order sorts first
/// among an access's kinds, and the empty one first among orders, so a relation's orders are one range. Its readers are
/// a filed record (decision 0742): those of the chunks filed when this one began, of the strata this one reads from,
/// and its own, each a layer (`filed::read`): an order's readers are their union, its size the last layer's.
pub fn orders_of(rel: &str) -> Vec<(u64, f64)> {
    readers_of(rel).into_iter().map(|(mask, readers, rows)| (mask, access::build_ns(&Kind::Order(Vec::new()), rows) / f64::from((readers as u32).max(1)))).collect()
}

/// `rel`'s orders the run's readers have probed (`orders_of`), each by its columns as a mask, with its readers (the
/// plans that probed it) and the rows its relation held when last probed.
pub fn readers_of(rel: &str) -> Vec<(u64, usize, u64)> {
    let mut out = Vec::new();
    rerail_prof::code_rule_dsl::logic::profile::filed::read(|layers: &[&Readers]| {
        // Each order in the order a layer first lists it: its readers in each layer, its size the last's.
        let mut found: Vec<(&Vec<u16>, &Vec<u16>, Vec<&BTreeSet<u64>>, u64)> = Vec::new();
        for (l, layer) in layers.iter().enumerate() {
            for (k, (plans, rows)) in layer.0.get(rel).into_iter().flatten() {
                let cols = k;
                match (l > 0).then(|| found.iter_mut().find(|f| f.0 == k)).flatten() {
                    Some(f) => {
                        f.2.push(plans);
                        f.3 = *rows;
                    }
                    None => found.push((k, cols, vec![plans], *rows)),
                }
            }
        }
        for (_, cols, plans, rows) in found {
            let readers = match plans.as_slice() {
                [one] => one.len(),
                many => union_len(many),
            };
            out.push((cols.iter().fold(0u64, |m, &c| m | 1 << c.min(63)), readers, rows));
        }
    });
    out
}

/// The number of values in the union of `sets`, each sorted: merged in step, none collected (a set made of their
/// union at every lookup was most of `readers_of`'s 0.3% of `all`'s cycles).
fn union_len(sets: &[&BTreeSet<u64>]) -> usize {
    let mut its: Vec<_> = sets.iter().map(|s| s.iter().peekable()).collect();
    let mut n = 0;
    while let Some(least) = its.iter_mut().filter_map(|i| i.peek().map(|&&v| v)).min() {
        n += 1;
        for i in &mut its {
            i.next_if_eq(&&least);
        }
    }
    n
}
/// The level's build ahead (decision 0706 §4, §5), as items (decision 0730): of the indexes its strata's membership
/// steps have needed so far in the run, those on a relation it reads (`reads`) that the run holds complete, whose
/// use pays for their build, each built into its relation's block by whoever takes it, beside the others. A build
/// that finds its index made makes none (0).
pub(super) fn items(reads: &BTreeSet<String>, held: impl Fn(&str) -> Option<Arc<InRel>>, bound: impl Fn(&str) -> Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Source>>) -> Vec<Ahead> {
    if !on() {
        return Vec::new();
    }
    let phase = access::current_phase();
    let Some(o) = crate::code_rule_dsl::logic::run::local_if_any::<Observed>() else { return Vec::new() };
    if trace() {
        let guard = o.0.lock().unwrap();
        if let Some(all) = guard.get(&phase) {
            for (a, u) in all.iter().filter(|(a, _)| reads.contains(&a.rel)) {
                let held = held(&a.rel).map(|r| (r.n, r.view.is_some(), r.in_block().is_some()));
                eprintln!("RERAIL_INDEX_TRACE level wants {a:?} {u:?} held {held:?} pays {:?}", held.map(|(n, _, _)| access::pays(&a.kind, n as u64, *u)));
            }
        }
    }
    // Each read relation's range of this phase's accesses (ordered by relation, its least kind the empty order), in
    // the map's order: every access of the phase walked under the lock, the level's strata's scans (`observe`)
    // waited on it (the 50-file data layer, 316 samples blocked).
    let wanted: Vec<(Access, Use)> = {
        let guard = o.0.lock().unwrap();
        let Some(all) = guard.get(&phase) else { return Vec::new() };
        reads
            .iter()
            .flat_map(|rel| all.range(Access { rel: rel.clone(), kind: Kind::Order(Vec::new()) }..).take_while(move |(a, _)| a.rel == *rel))
            .map(|(a, u)| (a.clone(), *u))
            .collect()
    };
    let mut out = Vec::new();
    for (a, u) in wanted {
        // A view's value index (E4), on the source the view is bound to.
        let value = match &a.kind {
            Kind::Value(c) if access::pays(&a.kind, 0, u) => bound(&a.rel).map(|s| (s, usize::from(*c), None)),
            // A view's bits by a constant (the prepare of its tests), priced over the nodes its tests found.
            // The view's source: a view held in place under its name (`hold_view_in_place`, `kind` over `node`'s),
            // else the source bound to it.
            Kind::ValueBits(n, c, k) if access::pays(&a.kind, u.found, u) => held(&a.rel)
                .and_then(|r| r.view.as_ref().map(|v| Arc::clone(&v.src)))
                .or_else(|| bound(&a.rel))
                .map(|s| (s, usize::from(*c), Some((usize::from(*n), *k)))),
            _ => None,
        };
        if let Some((src, c, k)) = value {
            let key = format!("value {:p} {c} {k:?}", Arc::as_ptr(&src) as *const u8);
            let seconds = access::build_ns(&a.kind, u.found) * 1e-9;
            out.push(Ahead { key, seconds, build: Box::new(move || {
                let _span = crate::code_rule_dsl::logic::profile::span(|| "index builds ahead (decision 0706)".into());
                let m = match k { None => src.build_value_index(c), Some((n, k)) => src.build_value_bits(n, c, k) };
                if k.is_some() && crate::code_rule_dsl::prof::on() {
                    crate::code_rule_dsl::prof::count_named_args(format_args!("view bits: built {}", if m.is_some() { "ahead" } else { "none" }), m.unwrap_or(0).max(1));
                }
                if trace() {
                    eprintln!("RERAIL_INDEX_TRACE built value {c} {k:?} at {:p} gen {}: {m:?}", Arc::as_ptr(&src), src.value_bits_gen());
                }
                let Some(rows) = m else { return Ok(0) };
                #[cfg(any(test, feature = "test-hooks"))]
                VALUES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let b = crate::code_rule_dsl::logic::run::local::<Built>();
                let mut b = b.0.lock().unwrap();
                b[3] += 1;
                b[2] += rows as u64;
                Ok(1)
            }) });
            continue;
        }
        let Some(rel) = held(&a.rel) else { continue };
        if rel.view.is_some() || !access::pays(&a.kind, rel.n as u64, u) || !matches!(a.kind, Kind::NodeBits(_) | Kind::Filter(_)) {
            continue;
        }
        let key = format!("rows {:p} {:?}", Arc::as_ptr(&rel), a.kind);
        let seconds = access::build_ns(&a.kind, rel.n as u64) * 1e-9;
        let kind = a.kind;
        out.push(Ahead { key, seconds, build: Box::new(move || {
            let _span = crate::code_rule_dsl::logic::profile::span(|| "index builds ahead (decision 0706)".into());
            let Some(ib) = rel.in_block() else { return Ok(0) };
            let made = match &kind {
                Kind::NodeBits(c) => {
                    use rerail_blocks::relation::{NODE_BITS, NODE_ROWS};
                    let r = ib.relation();
                    let had = r.find_node_index(NODE_ROWS, *c, ib.rows).or_else(|| r.find_node_index(NODE_BITS, *c, ib.rows)).is_some();
                    ib.own_node_bits(*c).filter(|_| !had).map(|_| 0)
                }
                Kind::Filter(cols) => {
                    let had = ib.own_filter(cols, false).is_some();
                    ib.own_filter(cols, true).filter(|_| !had).map(|_| 1)
                }
                _ => None,
            };
            let Some(k) = made else { return Ok(0) };
            rel.ahead.fetch_add(1, std::sync::atomic::Ordering::Release);
            let b = crate::code_rule_dsl::logic::run::local::<Built>();
            let mut b = b.0.lock().unwrap();
            b[k] += 1;
            b[2] += rel.n as u64;
            Ok(1)
        }) });
    }
    out
}

/// `RERAIL_INDEX_TRACE`: the needs, wants and builds, on stderr.
fn trace() -> bool {
    static ON: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("RERAIL_INDEX_TRACE").is_some());
    *ON
}

/// What the run's build batches made: node bits, filters, the rows they read, views' value indexes, and orders.
pub fn built() -> [u64; 5] {
    crate::code_rule_dsl::logic::run::local_if_any::<Built>().map(|b| *b.0.lock().unwrap()).unwrap_or_default()
}

/// The run's observed use so far, by index (for tests and the profile).
pub fn observed() -> BTreeMap<Access, Use> {
    crate::code_rule_dsl::logic::run::local_if_any::<Observed>().map(|o| o.merged()).unwrap_or_default()
}

/// Whether the level's builds ahead run: `RERAIL_INDEX_AHEAD=off` builds none (a measurement aid: membership tests
/// then probe as without an index).
pub(super) fn on() -> bool {
    static ON: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var("RERAIL_INDEX_AHEAD").map_or(true, |v| v != "off"));
    *ON
}

/// Tests: adds `u` to the run's observed use of `a`.
#[cfg(test)]
pub(super) fn seed_observed(a: Access, u: Use) {
    crate::code_rule_dsl::logic::run::local::<Observed>().record(a, u);
}

/// Tests: plans `plans` probed `rel`'s order on `cols` (sorted), its relation holding `rows` rows, in the bound layer.
#[cfg(test)]
pub(super) fn seed_readers(rel: &str, cols: &[u16], plans: &[u64], rows: u64) {
    rerail_prof::code_rule_dsl::logic::profile::filed::write(|r: &mut Readers| {
        let e = r.0.entry(rel.to_owned()).or_default().entry(cols.to_vec()).or_default();
        e.0.extend(plans.iter().copied());
        e.1 = rows;
    });
}

/// Tests: the views' value indexes the process built ahead.
#[cfg(any(test, feature = "test-hooks"))]
static VALUES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
#[cfg(any(test, feature = "test-hooks"))]
pub fn value_indexes_built_for_tests() -> u64 {
    VALUES.load(std::sync::atomic::Ordering::Relaxed)
}

/// Decision 0706 E5: the orders a component's plans probe derived inputs by (`Csr::runs`: a keyed probe's held
/// order, an atom's or a scalar step's), built before its walks, in parallel, each into its relation's block as its first reader made it. No reader
/// makes one after (`count_order_made` counts those that still do). An order is wanted by its plan, not by an earlier
/// chunk's use: a reader that finds none makes it, at the same cost, inside its walk.
pub(super) fn orders_ahead<'a>(plans: impl Iterator<Item = &'a JoinRule>) -> usize {
    if !on() {
        return 0;
    }
    let mut jobs: Vec<(&InRel, &super::Csr)> = Vec::new();
    for p in plans {
        for step in p.steps.iter() {
            // An atom's probe, or a scalar step's (an aggregate's candidates by its key).
            let (Step::Atom { src: Src::In(rel, ix), keys, .. } | Step::Scalar { src: Src::In(rel, ix), keys, .. }) = step else { continue };
            if keys.is_empty() {
                continue;
            }
            let (rel, ix) = p.src_in(rel, ix);
            let ix: &super::Csr = ix;
            if ix.ordered.is_none() || ix.order.get().is_some() || jobs.iter().any(|(_, c)| std::ptr::eq(*c, ix)) {
                continue;
            }
            jobs.push((rel, ix));
        }
    }
    build_orders(&jobs)
}

/// A component's by-value reads, at its open, before its order plan states them: the index of each probe that holds
/// an order by a one-column key (`Csr::ordered`) built, in parallel, as the run's build ahead builds it (`build_orders`:
/// its input's rows one block's own), and each one-column probe's read decided (`Csr::decide_by_value`): by value where
/// its index is there, otherwise not, whatever another component builds after. The run's build ahead finds them built
/// and counts them, as before.
pub(super) fn by_value_ahead<'a>(plans: impl Iterator<Item = &'a JoinRule>) {
    let mut probes: Vec<(&InRel, &super::Csr)> = Vec::new();
    for p in plans {
        for step in p.steps.iter() {
            let (Step::Atom { src: Src::In(rel, ix), keys, .. } | Step::Scalar { src: Src::In(rel, ix), keys, .. }) = step else { continue };
            if keys.is_empty() {
                continue;
            }
            let (rel, ix) = p.src_in(rel, ix);
            let ix: &super::Csr = ix;
            if !ix.by_value_kind() || probes.iter().any(|(_, c)| std::ptr::eq(*c, ix)) {
                continue;
            }
            probes.push((rel, ix));
        }
    }
    let build: Vec<(&InRel, u16)> = probes.iter().filter(|(_, ix)| on() && super::cands::by_value_on() && ix.ordered.is_some()).map(|&(rel, ix)| (rel, ix.cols[0] as u16)).collect();
    if !build.is_empty() {
        use rayon::prelude::*;
        use rerail_context::CarriedExt;
        rerail_context::on_cores(|| build.par_iter().carried().for_each(|&(rel, c)| {
            if let Some(ib) = rel.in_block() {
                let _ = ib.own_node_rows(c);
            }
        }));
    }
    for (rel, ix) in probes {
        ix.decide_by_value(rel);
    }
}

/// Each of `jobs`' orders (a derived input and the index a probe of it reads) made, in parallel, as its first reader
/// would make it (`Csr::runs`), counted as built ahead. The number made.
pub(super) fn build_orders(jobs: &[(&InRel, &super::Csr)]) -> usize {
    if jobs.is_empty() {
        return 0;
    }
    let _span = crate::code_rule_dsl::logic::profile::span(|| "orders built ahead (decision 0706 E5)".into());
    use rayon::prelude::*;
    rerail_context::on_cores(|| jobs.par_iter().carried().for_each(|(rel, ix)| {
        // A one-column key's probe reads its rows by value where they are (`Csr::by_value`): that index is its order,
        // and the runs are not made for it.
        if ix.by_value_kind() && super::cands::by_value_on()
            && let Some(ib) = rel.in_block()
            && ib.own_node_rows(ix.cols[0] as u16).is_some()
        {
            rel.ahead.fetch_add(1, std::sync::atomic::Ordering::Release);
            return;
        }
        AHEAD.with(|a| a.set(true));
        let _ = ix.runs(rel);
        AHEAD.with(|a| a.set(false));
    }));
    #[cfg(any(test, feature = "test-hooks"))]
    AHEAD_MADE.with(|a| a.set(a.get() + jobs.len()));
    let b = crate::code_rule_dsl::logic::run::local::<Built>();
    b.0.lock().unwrap()[4] += jobs.len() as u64;
    jobs.len()
}

thread_local! {
    /// Whether this thread is building orders ahead (`orders_ahead`).
    static AHEAD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// An order made: by the build ahead, or by a reader (counted, for tests).
/// Whether a reader made it.
pub(super) fn count_order_made() -> bool {
    let reader = !AHEAD.with(std::cell::Cell::get);
    if reader {
        #[cfg(any(test, feature = "test-hooks"))]
        READERS.with(|r| r.set(r.get() + 1));
    }
    reader
}

/// A reader made `name`'s order by `cols` in its walk (`count_order_made`): its form built at its open (P4).
pub(super) fn order_made_by_reader(name: &str, cols: &[usize], why: &str) {
    built_at_open(name, cols, &format!("an order, {why}"))
}
/// Runs `f` as a build ahead of its readers (the level's, `serving::ahead_items`): what it makes is not a reader's.
pub(super) fn as_ahead<R>(f: impl FnOnce() -> R) -> R {
    let was = AHEAD.with(|a| a.replace(true));
    let r = f();
    AHEAD.with(|a| a.set(was));
    r
}

/// Whether this thread builds ahead of its readers (`as_ahead`).
pub(super) fn is_ahead() -> bool {
    AHEAD.with(std::cell::Cell::get)
}

/// The design "The Order Planner", P4: the forms built ahead of their readers that no reader has opened yet (by
/// address), and the run's counts: forms built ahead, those a reader opened, and reads whose open built their form.
#[derive(Default)]
struct Forms(Mutex<(std::collections::HashSet<usize>, [u64; 3])>);

/// `ix`, built ahead of its readers (`serving::ahead_items`): its first open is counted as its read.
pub(super) fn form_built_ahead(ix: &Arc<super::Csr>) {
    let f = crate::code_rule_dsl::logic::run::local::<Forms>();
    let mut f = f.0.lock().unwrap();
    if f.0.insert(Arc::as_ptr(ix) as usize) {
        f.1[0] += 1;
    }
    #[cfg(any(test, feature = "test-hooks"))]
    FORMS_AHEAD.with(|c| c.set(c.get() + 1));
}

/// A reader opened `ix` where its relation kept it (`InRel::index`): the read of a form built ahead, the first time.
pub(super) fn form_opened(ix: &Arc<super::Csr>) {
    let Some(f) = crate::code_rule_dsl::logic::run::local_if_any::<Forms>() else { return };
    let mut f = f.0.lock().unwrap();
    if f.0.remove(&(Arc::as_ptr(ix) as usize)) {
        f.1[1] += 1;
        static SPIKE: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("RERAIL_SPIKE_INDEX").is_some());
        if *SPIKE {
            eprintln!("O125 form read at {:p}", Arc::as_ptr(ix));
        }
        #[cfg(any(test, feature = "test-hooks"))]
        FORMS_READ.with(|c| c.set(c.get() + 1));
    }
}

/// A reader's open of `name` by `cols` built its form (`what`): a read the level did not build ahead, a planning
/// failure (P4). Counted; named in the profile and on stderr under `RERAIL_SPIKE_INDEX`. A build ahead is not one.
pub(super) fn built_at_open(name: &str, cols: &[usize], what: &str) {
    if AHEAD.with(std::cell::Cell::get) {
        return;
    }
    let n = {
        let f = crate::code_rule_dsl::logic::run::local::<Forms>();
        let mut f = f.0.lock().unwrap();
        f.1[2] += 1;
        f.1
    };
    #[cfg(any(test, feature = "test-hooks"))]
    BUILT_AT_OPEN.with(|c| c.set(c.get() + 1));
    if crate::code_rule_dsl::prof::on() {
        crate::code_rule_dsl::prof::count_named_args(format_args!("a read's form built at its open (P4): {name} by {cols:?}, {what}"), 1);
    }
    static SPIKE: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("RERAIL_SPIKE_INDEX").is_some());
    if *SPIKE {
        eprintln!("O125 built at open: {name} by {cols:?}, {what} (forms built ahead {}, read {}, built at open {})", n[0], n[1], n[2]);
        // `RERAIL_SPIKE_OPEN_BT=name`: where an open of `name` builds (the first 6). Read at each such open (under
        // the spike alone), not kept.
        static SHOWN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        if std::env::var("RERAIL_SPIKE_OPEN_BT").is_ok_and(|bt| bt == name) && SHOWN.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 6 {
            eprintln!("O125 open bt {name} {cols:?}\n{}", std::backtrace::Backtrace::force_capture());
        }
    }
}

/// The run's forms built ahead of their readers, those read, and the reads whose open built their form (P4).
pub fn forms_ahead() -> [u64; 3] {
    crate::code_rule_dsl::logic::run::local_if_any::<Forms>().map(|f| f.0.lock().unwrap().1).unwrap_or_default()
}

// Counted on the thread that made the order (a reader's) or asked for the build (`build_orders`): a test's own,
// not those of tests running beside it.
#[cfg(any(test, feature = "test-hooks"))]
thread_local! {
    static READERS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static AHEAD_MADE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static FORMS_AHEAD: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static FORMS_READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static BUILT_AT_OPEN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
/// Tests: this thread's forms built ahead of their readers, those its readers opened, and its reads whose open built
/// their form (P4).
#[cfg(any(test, feature = "test-hooks"))]
pub fn forms_for_tests() -> [usize; 3] {
    [FORMS_AHEAD.with(std::cell::Cell::get), FORMS_READ.with(std::cell::Cell::get), BUILT_AT_OPEN.with(std::cell::Cell::get)]
}
/// Tests: the orders this thread built ahead of their readers.
#[cfg(any(test, feature = "test-hooks"))]
pub fn orders_built_ahead_for_tests() -> usize {
    AHEAD_MADE.with(std::cell::Cell::get)
}
/// Tests: the orders this thread's readers made in their walks.
#[cfg(any(test, feature = "test-hooks"))]
pub fn orders_made_by_readers_for_tests() -> usize {
    READERS.with(std::cell::Cell::get)
}
