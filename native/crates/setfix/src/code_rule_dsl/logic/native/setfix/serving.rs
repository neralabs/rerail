//! The order planner's choice (the design "The Order Planner"): each keyed read of a derived input is served by the
//! form its price over the run's earlier chunks makes cheapest (`access::cheapest`), today's shape among the options.
//!
//! The run's reads are a filed record (`Reads`, decision 0742): a chunk plans by the chunks filed when it began. Two
//! places act on the choice, both reading the same record:
//!
//! - the relation's producer, at its component's open (`written`): the orders its readers' reads chose it to write
//!   with its rows (`Form::WaveOrder`, `Form::WaveHashOrder`), never its first order;
//! - the reader's open (`InRel::made_index`): the form made from the frozen rows (`planned`), built ahead of its walk.
//!
//! A read the record does not hold yet (the run's first chunks) takes today's shape, counted as unplanned.
//!
//! ```text
//! chunk 1:  p's producer writes p          reader opens p by (1): no record, today's shape    observe: (p, [1]) read
//! chunk 2:  producer: (p, [1]) cheapest a wave's order? writes it      reader: the order answers (1), read as written
//!           else the reader's open makes the cheapest of the rest
//! ```
use super::{InRel, Rel};
use crate::code_rule_dsl::logic::access::{self, Form, Read};
use std::collections::BTreeMap;

/// A relation's reads by one key set over the run's chunks: their probes and the rows they found, the rows it held
/// when read, and the chunks they were in.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub(super) struct Seen {
    pub(super) probes: u64,
    pub(super) found: u64,
    /// Of `probes`, the whole key's tests (the step binds nothing).
    pub(super) tests: u64,
    /// Of `probes`, a join class's (`JoinRule::classed`), the rest the walk's.
    pub(super) class: u64,
    pub(super) rows: u64,
    pub(super) chunks: u32,
}

/// The run's keyed reads of derived inputs, by relation (name, width) and key set (sorted): filed in the chunks'
/// order, a chunk's own read as one chunk.
#[derive(Clone, Default)]
pub(super) struct Reads(BTreeMap<(String, usize, Vec<usize>), Seen>);

/// The chunks that froze each relation (`build_at_freeze`), read or not, by name and width. Never layered (read as the
/// run filed it): every stratum's close writes it.
#[derive(Clone, Default)]
pub(super) struct Frozen(rustc_hash::FxHashMap<(String, usize), u32>);

impl rerail_prof::code_rule_dsl::logic::profile::filed::Filed for Frozen {
    /// Read as the run filed it (`read_run`) or as its own stratum wrote it: never as layers.
    const LAYERED: bool = false;
    fn absorb(&mut self, later: &Self) {
        for (k, n) in &later.0 {
            *self.0.entry(k.clone()).or_default() += n;
        }
    }
}

/// What the join search prices a relation's reads by (`read_price`, the design "The Order Planner", P5), by name
/// and width, as its last freeze left it: its rows, the columns its rows lie in order on (`InRel::lying_lead`), and
/// whether a producer of the run writes it. Never layered: read as the run filed it.
#[derive(Clone, Default)]
/// Keyed by name alone, its width in the entry: the search asks about every keyed step (1.1 M asks on the all
/// corpus, 5% of them a relation here), and a miss is a lookup by the name as it is.
pub(super) struct Shapes(rustc_hash::FxHashMap<String, (usize, u64, Vec<usize>, bool)>);

impl rerail_prof::code_rule_dsl::logic::profile::filed::Filed for Shapes {
    fn absorb(&mut self, later: &Self) {
        self.0.extend(later.0.iter().map(|(k, v)| (k.clone(), v.clone())));
    }
    /// Read as the run filed it (`read_run`): never as layers.
    const LAYERED: bool = false;
}

/// The design "The Order Planner", P5: a keyed read's price for the join search, in CPU ns past what the search takes
/// a probe to cost (a block hash index's, `BLOCK_PROBE_NS`), or `None` where it has none (the planner off; a relation
/// no earlier chunk froze; no key). `name` (`k` columns) probed by `cols`, `probes` times, finding `out` rows: its
/// probes and whole-key tests (the search counts its rows out already) in the form its open would make (`Csr`'s
/// open): the one planned for the earlier chunks' read of the key where they read it; else in place where its rows lie
/// on the key, else a block hash index made at its first probe (P4: a read with no record takes today's shape). Its
/// make with it, whether earlier chunks read the key or not: a form is made at a freeze because chunks read its key
/// (P4), so an order that stops reading it stops its make. Made free where read before, the order that ran first kept
/// its key's form free and every other order paid its own: `public_route` (`all`) took the scan of 300 k
/// `public_candidate` rows and a probe of `public_best_len` by a key read before (its block, 32 ms at the freeze,
/// unpriced) over its probe of `public_candidate` by a key never read (its block, the same 32 ms, priced).
///
/// Priced as the open makes it, not as the cheapest form for this read: an unread key on three columns of
/// `dead_traits` (80 k rows) priced as an order (42 ns a row) against the block its open makes (109) gave its reader a
/// 5 ms saving that no run makes, and an order the run ran slower.
pub fn read_price(name: &str, k: usize, cols: &[usize], probes: f64, out: f64) -> Option<f64> {
    if !planner_on() || cols.is_empty() {
        return None;
    }
    let set = set_of(cols);
    let (rows, lies, produced) = rerail_prof::code_rule_dsl::logic::profile::filed::read_run(|run: Option<&Shapes>| {
        let (_, rows, lead, produced) = run?.0.get(name).filter(|e| e.0 == k)?;
        let lies = lead.len() >= set.len() && set.iter().all(|c| lead[..set.len()].contains(c));
        Some((*rows as f64, lies, *produced))
    })?;
    let seen = recorded(name, k, &set);
    let read = Read { rows, cols: set.len() as u32, probes, found: out, tests: if set.len() == k { probes } else { 0.0 }, class: seen.map_or(0.0, |s| s.class as f64 / s.probes.max(1) as f64), distinct: rows * set.len() as f64, lies, produced: produced && waves_on() };
    let form = match seen {
        Some(s) => access::cheapest(&read_of(s, set.len(), rows * set.len() as f64, lies, produced)).0,
        None if lies => Form::InPlace,
        None => Form::Block,
    };
    let p = access::form_parts(form, &read)?;
    Some(p.make + p.probes + p.tested - probes * access::BLOCK_PROBE_NS)
}

/// Whether the run has `name`'s shape (`k` columns) as this chunk began: a relation an earlier chunk froze, its reads
/// priced by `read_price`. The join search prices a body's probes only where every derived relation it reads has one.
pub fn has_shape(name: &str, k: usize) -> bool {
    planner_on() && rerail_prof::code_rule_dsl::logic::profile::filed::read_run(|run: Option<&Shapes>| run.and_then(|r| r.0.get(name)).is_some_and(|e| e.0 == k))
}

/// Records `name`'s shape (`Shapes`) as a freeze would: `rows` rows lying in order on `lead`, a producer's or not.
#[cfg(any(test, feature = "test-hooks"))]
pub fn shape_for_tests(name: &str, k: usize, rows: u64, lead: &[usize], produced: bool) {
    rerail_prof::code_rule_dsl::logic::profile::filed::write(|r: &mut Shapes| {
        r.0.insert(name.to_owned(), (k, rows, lead.to_vec(), produced));
    });
}

impl Seen {
    /// `later`'s reads added (a later chunk's, or a later layer's).
    fn add(&mut self, later: &Seen) {
        self.probes += later.probes;
        self.found += later.found;
        self.tests += later.tests;
        self.class += later.class;
        self.rows += later.rows;
        self.chunks += later.chunks;
    }
}

impl rerail_prof::code_rule_dsl::logic::profile::filed::Filed for Reads {
    /// Read as the run filed it (`read_run`) or as its own stratum wrote it: never as layers.
    const LAYERED: bool = false;
    fn absorb(&mut self, later: &Self) {
        for (key, s) in &later.0 {
            self.0.entry(key.clone()).or_default().add(s);
        }
    }
}

/// The read `key` as the run had filed it when this chunk began: the chunks' before it (`filed::read_run`, one record,
/// no layer walked: `recorded` asks at every read's open). Summing it over a stratum's layers cost the all corpus 20 G
/// cycles in searches of each layer, and the layers past the first are this chunk's own strata's writes, which the
/// plan does not read (a chunk's plan is the chunks' before it).
fn filed_read(key: &(String, usize, Vec<usize>)) -> Option<Seen> {
    rerail_prof::code_rule_dsl::logic::profile::filed::read_run(|run: Option<&Reads>| run.and_then(|r| r.0.get(key).copied()))
}

/// Each of `rels`' reads (its index in them, name and width) as the run had filed them when this chunk began, by key
/// set.
fn filed_reads_of<'a>(rels: impl Iterator<Item = (usize, &'a str, usize)>) -> Vec<(usize, Vec<usize>, Seen)> {
    rerail_prof::code_rule_dsl::logic::profile::filed::read_run(|run: Option<&Reads>| {
        let Some(run) = run else { return Vec::new() };
        let mut out = Vec::new();
        for (i, name, k) in rels {
            let from = (name.to_owned(), k, Vec::new());
            out.extend(run.0.range(from..).take_while(|((n, kk, _), _)| n == name && *kk == k).map(|((_, _, cols), seen)| (i, cols.clone(), *seen)));
        }
        out
    })
}

/// A key set as the record keys it: its columns sorted.
fn set_of(cols: &[usize]) -> Vec<usize> {
    let mut set = cols.to_vec();
    set.sort_unstable();
    set.dedup();
    set
}

/// A read of `name` (`k` columns) by `cols` ran: `probes` probes, `found` rows found, of `rows` it held; `test`, its
/// step binds nothing (each probe a test of the whole key); `class`, a join class read it (not the walk). Several
/// readers of one key in a chunk are one read; the rows it held are the chunk's.
pub(super) fn note(name: &str, k: usize, cols: &[usize], probes: u64, found: u64, test: bool, class: bool, rows: u64) {
    rerail_prof::code_rule_dsl::logic::profile::filed::write(|r: &mut Reads| {
        let e = r.0.entry((name.to_owned(), k, set_of(cols))).or_default();
        e.probes += probes;
        e.found += found;
        if test {
            e.tests += probes;
        }
        if class {
            e.class += probes;
        }
        e.rows = rows;
        e.chunks = 1;
    });
}

/// The read of `name` (`k` columns) by `cols` over the chunks filed when this one began, a chunk's average: `None` where
/// none read it so.
fn recorded(name: &str, k: usize, cols: &[usize]) -> Option<Seen> {
    filed_read(&(name.to_owned(), k, set_of(cols))).filter(|s| s.chunks > 0 && s.probes > 0)
}

/// Why a read's form was not built at its relation's freeze, as its reader makes it (P4): the earlier chunks' record
/// of the read: none (the chunk began before any chunk that read it was filed), or made in some of the chunks that
/// froze its relation (the plan makes it where a chunk reads it, at its first probe).
pub(super) fn why_unbuilt(name: &str, k: usize, cols: &[usize]) -> &'static str {
    if !planner_on() {
        return "today's";
    }
    if recorded(name, k, cols).is_some() { "read in some chunks" } else { "no record" }
}

/// `seen` as the planner prices it: a chunk's probes and finds, over the rows the relation held a chunk, with the
/// key's columns' distinct values (`distinct`), whether its rows lie in an order the key leads, and whether a
/// producer of the run writes it.
fn read_of(seen: Seen, cols: usize, distinct: f64, lies: bool, produced: bool) -> Read {
    let chunks = f64::from(seen.chunks.max(1));
    Read {
        rows: seen.rows as f64 / chunks,
        cols: cols as u32,
        probes: seen.probes as f64 / chunks,
        found: seen.found as f64 / chunks,
        tests: seen.tests as f64 / chunks,
        class: seen.class as f64 / seen.probes.max(1) as f64,
        distinct,
        lies,
        produced: produced && waves_on(),
    }
}

/// `RERAIL_FORMS=today` (a measurement aid): no read is planned, every one served as before the planner.
pub(super) fn planner_on() -> bool {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| !matches!(std::env::var("RERAIL_FORMS").as_deref(), Ok("today")))
}

/// The orders producers wrote for later readers in this chunk (`written`), by relation and key set: read by the
/// measurement aid `RERAIL_FORMS=waves-unread`.
#[derive(Clone, Default)]
struct Written(std::collections::BTreeSet<(String, usize, Vec<usize>)>);

impl rerail_prof::code_rule_dsl::logic::profile::filed::Filed for Written {
    /// Read as the run filed it (`read_run`) or as its own stratum wrote it: never as layers.
    const LAYERED: bool = false;
    fn absorb(&mut self, later: &Self) {
        self.0.extend(later.0.iter().cloned());
    }
}

/// `RERAIL_FORMS=waves-unread` (a measurement aid): producers write the orders planned for their later readers, and
/// the readers do not read them (each served as with no planner): what the orders cost their producers alone.
fn waves_unread() -> bool {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| matches!(std::env::var("RERAIL_FORMS").as_deref(), Ok("waves-unread")))
}

/// Whether a reader's open passes over the order its relation's producer wrote it for this chunk (`waves_unread`).
pub(super) fn unread(rel: &InRel, cols: &[usize]) -> bool {
    waves_unread() && rel.name.get().is_some_and(|name| {
        let key = (name.clone(), rel.k, set_of(cols));
        rerail_prof::code_rule_dsl::logic::profile::filed::read_parts(|_base: &[&Written], own: Option<&Written>| own.is_some_and(|w| w.0.contains(&key)))
    })
}

/// `RERAIL_FORMS=waves-unshared` (a measurement aid): producers write the orders planned for their later readers, who
/// read them, and the producer's own probes do not (`Rel::best`).
pub(super) fn waves_unshared() -> bool {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| matches!(std::env::var("RERAIL_FORMS").as_deref(), Ok("waves-unshared")))
}

/// Measurement aids on the reads planned as an order made ahead (`Form::Order`): 0 none; 1 `RERAIL_FORMS=no-orders`,
/// each read by a block hash index instead; 2 `RERAIL_FORMS=orders-unread`, its order built and dropped, the read by a
/// block hash index (the order's build alone, against its reads); 3 `RERAIL_FORMS=class-orders`, an order only for a
/// read mostly a join class's, 4 `walk-orders`, only for one mostly the walk's, each other read a block hash index's
/// (which reader's reads the planner prices wrong).
pub(super) fn orders_arm() -> u8 {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| match std::env::var("RERAIL_FORMS").as_deref() {
        Ok("no-orders") => 1,
        Ok("orders-unread") => 2,
        Ok("class-orders") => 3,
        Ok("walk-orders") => 4,
        _ => 0,
    })
}

/// `RERAIL_FORMS=no-waves` (a measurement aid): no producer writes an order for a later reader; each read is planned
/// among the forms made from the frozen rows.
fn waves_on() -> bool {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| !matches!(std::env::var("RERAIL_FORMS").as_deref(), Ok("no-waves")))
}

/// Counts a read's form as served, by name (the run's profile).
fn count(what: &str) {
    crate::code_rule_dsl::prof::count_named_args(format_args!("a derived input's read served: {what}"), 1);
}

/// The form planned for the read of frozen relation `rel` by `cols` at its reader's open, and its price: `None` where
/// the run's earlier chunks did not read it so, or the planner is off.
pub(super) fn planned(rel: &InRel, cols: &[usize]) -> Option<(Form, f64)> {
    if !planner_on() {
        return None;
    }
    let name = rel.name.get()?;
    if waves_unread() && unread(rel, cols) {
        return None;
    }
    let Some(seen) = recorded(name, rel.k, cols) else {
        count("no read recorded (today's shape)");
        return None;
    };
    let distinct = cols.iter().map(|&c| rel.sketches.get(c).map_or(rel.len() as f64, |s| s.ndv() as f64)).sum();
    let read = read_of(seen, cols.len(), distinct, rel.lies_on(cols).is_some(), !rel.base);
    let (mut form, ns) = access::cheapest(&read);
    if form == Form::Order && matches!((orders_arm(), read.class >= 0.5), (3, false) | (4, true)) {
        form = Form::Block;
    }
    if crate::code_rule_dsl::logic::profile::on() {
        crate::code_rule_dsl::logic::profile::decision("a derived input's read: its form (relation: k, key, form, its price and today's, a chunk)", || {
            let today = access::form_ns(if read.lies { Form::InPlace } else { Form::Block }, &read).unwrap_or(f64::NAN);
            format!("{name}: k {}, key {cols:?}, {form:?}, {:.2} ms against {:.2} ms ({:.0} probes, {:.0} tests, {:.0} found, {:.0} rows, {:.0}% a class's)", rel.k, ns / 1e6, today / 1e6, read.probes, read.tests, read.found, read.rows, read.class * 100.0)
        });
    }
    Some((form, ns))
}

/// The design "The Order Planner", P4: freeze builds the planned forms. Each of `rels`, frozen at its producer's close
/// (`close`) before any reader opens it, has each read every earlier chunk recorded of it opened as its reader's open
/// would (`InRel::index`, the planner's form chosen there: `planned`) and kept, and what that open left to the walk
/// made (an order's runs); every reader's open then finds it made. In parallel, a read a job. A read some chunks made
/// and others not keeps its planned form, made at its first probe: built at freeze it was made in every chunk and read
/// in some (844 forms of 3.5 M rows on the all corpus); made at its probe it costs the same where it is read and
/// nothing where it is not. A read whose form is free (its rows in place, a kept order) costs its job nothing. The
/// number of forms made.
pub(super) fn build_at_freeze(rels: &[std::sync::Arc<InRel>]) -> usize {
    if !planner_on() || !super::access::on() {
        return 0;
    }
    let frozen: Vec<(&std::sync::Arc<InRel>, &String)> = rels.iter().filter(|r| r.view.is_none() && !r.base && r.k > 0).filter_map(|r| Some((r, r.name.get()?))).collect();
    if frozen.is_empty() {
        return 0;
    }
    // What the next chunks' join search prices each one's reads by (`read_price`).
    rerail_prof::code_rule_dsl::logic::profile::filed::write(|r: &mut Shapes| {
        for &(rel, name) in &frozen {
            r.0.insert(name.clone(), (rel.k, rel.len() as u64, rel.lying_lead(), !rel.base));
        }
    });
    // This chunk froze each: a chunk of each relation (its reads' share of them, the next chunks').
    rerail_prof::code_rule_dsl::logic::profile::filed::write(|r: &mut Frozen| {
        for &(rel, name) in &frozen {
            r.0.insert((name.clone(), rel.k), 1);
        }
    });
    let counts: Vec<u32> = rerail_prof::code_rule_dsl::logic::profile::filed::read_run(|run: Option<&Frozen>| {
        frozen.iter().map(|&(rel, name)| run.and_then(|r| r.0.get(&(name.clone(), rel.k)).copied()).unwrap_or(0)).collect()
    });
    // Each read made in every chunk that froze its relation: else made at its first probe, where a chunk reads it.
    let jobs: Vec<(&std::sync::Arc<InRel>, Vec<usize>)> = filed_reads_of(frozen.iter().enumerate().map(|(i, &(rel, name))| (i, name.as_str(), rel.k)))
        .into_iter()
        .filter(|(i, cols, s)| s.probes > 0 && !cols.is_empty() && s.chunks >= counts[*i])
        .map(|(i, cols, _)| (frozen[i].0, cols))
        .collect();
    static SPIKE: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("RERAIL_SPIKE_INDEX").is_some());
    if *SPIKE {
        for rel in rels {
            let cols: Vec<&Vec<usize>> = jobs.iter().filter(|(r, _)| std::sync::Arc::ptr_eq(r, rel)).map(|(_, c)| c).collect();
            eprintln!("O125 freeze {} k {} at {:p}: builds {cols:?}", rel.name.get().map_or("?", String::as_str), rel.k, std::sync::Arc::as_ptr(rel));
        }
    }
    if jobs.is_empty() {
        return 0;
    }
    let _span = crate::code_rule_dsl::logic::profile::span(|| "freeze: the reads' planned forms built (P4)".into());
    use rayon::prelude::*;
    use rerail_context::CarriedExt;
    let made: Vec<std::sync::Arc<super::Csr>> = rerail_context::on_cores(|| jobs.par_iter().carried().filter_map(|(rel, cols)| super::access::as_ahead(|| {
        let ix = rel.index(cols);
        if ix.ordered.is_some() {
            let _ = ix.runs(rel);
        }
        (ix.block.is_some() || ix.ordered.is_some() || !ix.value_bits.is_empty()).then_some(ix)
    })).collect());
    for ix in &made {
        super::access::form_built_ahead(ix);
    }
    if *SPIKE {
        for ix in &made {
            let rel = jobs.iter().find(|(r, c)| r.idx.lock().unwrap().get(&c.iter().fold(0u64, |m, &x| m | 1 << x)).is_some_and(|c| c.get().is_some_and(|k| std::sync::Arc::ptr_eq(k, ix)))).map(|(r, _)| r);
            eprintln!("O125 form built {} rows {} by {:?} block {} order {} at {:p}", rel.and_then(|r| r.name.get()).map_or("?", String::as_str), rel.map_or(0, |r| r.len()), ix.cols, ix.block.is_some(), ix.ordered.is_some(), std::sync::Arc::as_ptr(ix));
        }
    }
    made.len()
}

/// The orders each of `rels` writes with its rows for its later readers: those reads of it the run's earlier chunks
/// made whose cheapest form is one its producer writes (`Form::written_by_producer`). Each an order past its first
/// (`Rel::want_order`): its first order is its writers' and same-stratum readers' (`plan_orders`).
pub(super) fn written(rels: &mut [Rel]) {
    if !planner_on() {
        return;
    }
    let mut wanted: Vec<(usize, Vec<usize>, bool)> = Vec::new();
    for (i, cols, seen) in filed_reads_of(rels.iter().enumerate().filter(|(_, r)| r.k > 0).map(|(i, r)| (i, r.table.as_str(), r.k))) {
        if seen.probes == 0 {
            continue;
        }
        let rel = &rels[i];
        // Its rows not written yet, a column's distinct values unknown: as many as the rows it held.
        let distinct = cols.iter().map(|&c| rel.sketches.get(c).map(|s| s.ndv()).filter(|&d| d > 0).map_or(seen.rows as f64, |d| d as f64)).sum();
        let lies = rel.idx.first().is_some_and(|ix| ix.answers(&cols));
        let (form, _) = access::cheapest(&read_of(seen, cols.len(), distinct, lies, true));
        if form.written_by_producer() {
            wanted.push((i, cols, form == Form::WaveHashOrder));
        }
    }
    for (i, cols, hashed) in wanted {
        count(if hashed { "an order led by its hash, its producer's" } else { "an order led by its columns, its producer's" });
        if waves_unread() {
            let key = (rels[i].table.clone(), rels[i].k, cols.clone());
            rerail_prof::code_rule_dsl::logic::profile::filed::write(|w: &mut Written| w.0.insert(key));
        }
        rels[i].want_order(&cols, hashed);
    }
}

/// Counts the form a reader's open served a read by (`made_index`), against the form planned for it (`planned`: none
/// where it was not asked, or had no record). A producer's order read where it was written was planned at its open.
pub(super) fn served(form: Option<Form>, planned: Option<Form>) {
    match (form, planned) {
        (Some(f), _) if f.written_by_producer() => count(&format!("{f:?}, its producer's, as planned")),
        (Some(Form::InPlace), _) => count("InPlace, its rows lying in the key's order"),
        (Some(f), Some(p)) if f == p => count(&format!("{f:?}, as planned")),
        (Some(f), Some(p)) if p.written_by_producer() => count(&format!("{f:?}, today's shape: {p:?} planned, its producer wrote none")),
        (Some(f), Some(p)) => count(&format!("{f:?}, today's shape: {p:?} planned")),
        (Some(f), None) => count(&format!("{f:?}, today's shape (unplanned)")),
        (None, _) => count("none of the planner's forms"),
    }
}
