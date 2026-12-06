//! The order planner (the Class Executor plan, §4; step S3): the run's orders planned below setfix, by functions over
//! data. An executor hands it facts (each writer's join as planned, each read's listing, each relation's orders and
//! rows, the inputs' runs, the record of the run's reads) and reads the plan it returns (`OrderPlan`); it never
//! plans an order itself.
//!
//! - **A read's order** (`read_order`): what its form lists a key's rows in (`Listing`), over its source's runs. A
//!   key's rows over several runs are in order run by run (`Runs::Many`): known, though a head's order carries
//!   nothing past such a step.
//! - **A writer's head order** (`Writer::arrives`, `of_join`): its first read's order, each later step's for a key.
//! - **Each relation's first order** (`heads`): the order its writers' rows cost least to write in (the design
//!   "Planned Row Orders", step 4, pass 1).
//! - **Each writer's write** (`emit`): planned, led, or sorted by its writer.
//! - **Each read's form** (`read_form`) and **the orders a producer writes for its later readers** (`writes`), from
//!   the run's record of its reads (the design "The Order Planner", AD-018).

use std::collections::BTreeMap;

use crate::arrives::{Arrives, Runs, merges, of_join, of_join_documents, together};
use crate::spec::{self, JoinSpec};
use crate::{OrderPlan, ProducerWrite};
use rerail_join_forms::Emit;
use rerail_logic_core::code_rule_dsl::logic::access::{self, Form, Read};
use rerail_prof::code_rule_dsl::logic::profile;

// ------------------------------------------------------------------------------------------------------------------
// A read's order.

/// How a read lists a key's rows: what its form gives, a fact of the form as it is built.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Listing {
    /// At most one row a key (a keyed column, a lattice's key): in every order.
    One,
    /// A key-led order's rows of the key: on `cols` (its columns past the key's) in each of its `runs` runs; `past`,
    /// rows past the order too (pushed since it was made), in row order after them.
    Led { cols: Vec<usize>, runs: usize, past: bool },
    /// Ids in row order (a value-keyed index, value bitmaps, a block hash bucket, a range of rows, a view's source's
    /// lookup of a key, which the `Source` interface states lists them so): the source's own order as its rows lie.
    Rows,
}

/// How a source's rows lie for a read in row order (`Listing::Rows`): each run's order, in row order (a relation's
/// `runs`, its writers' records).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Lying {
    /// Each run's rows `lo..hi` and order.
    pub runs: Vec<(u32, u32, Vec<usize>)>,
    /// Its rows.
    pub len: u32,
}

impl Lying {
    /// The order every row lies in, in one recorded run: `None` where its rows lie in several, or none covers them.
    pub fn whole(&self) -> Option<&[usize]> {
        match self.runs.as_slice() {
            [(0, n, c)] if *n == self.len => Some(c),
            _ => None,
        }
    }
}

/// The order a read of width `k` gives a key's rows in, from its listing over its source's rows (`lying`): `None`
/// where they lie in no one order of columns (rows in row order over runs of several orders).
/// A key-led order's rows are on its columns past the key, then, where its rows lie in one order whole, that order's
/// other columns (its ties are listed by id).
pub fn read_order(listing: &Listing, k: usize, lying: &Lying) -> Option<Arrives> {
    match listing {
        Listing::One => Arrives::on(&(0..k).collect::<Vec<usize>>()),
        Listing::Led { cols, runs, past } => {
            let mut cols = cols.clone();
            if let Some(whole) = lying.whole() {
                cols.extend(whole.iter().copied().filter(|c| !cols.contains(c)).collect::<Vec<usize>>());
            }
            let a = Arrives::on(&cols)?;
            Some(if *runs == 1 && !*past { a } else { Arrives { runs: Runs::Many, ..a } })
        }
        Listing::Rows => match lying.whole() {
            Some(c) => Arrives::on(c),
            None => {
                let first = &lying.runs.first()?.2;
                lying.runs.iter().all(|r| &r.2 == first).then(|| Arrives::on(first)).flatten().map(|a| Arrives { runs: Runs::Many, ..a })
            }
        },
    }
}

/// A later step's order as a head's order carries it: one run's (`read_order`). A key's rows over several runs order
/// nothing past its key.
pub fn carried(order: Option<&Arrives>) -> Option<Arrives> {
    order.filter(|a| a.runs == Runs::One).cloned()
}

/// Whether `arrives` holds a relation's first order `first`: `Some(None)` whole, `Some(Some(m))` its first `m`
/// columns only (a led run, whose ties the settle orders), `None` none of it.
pub fn led_by(arrives: &Arrives, first: &[usize]) -> Option<Option<usize>> {
    if arrives.holds(first) {
        return Some(None);
    }
    (1..first.len()).rev().find(|&m| arrives.holds(&first[..m])).map(Some)
}

// ------------------------------------------------------------------------------------------------------------------
// A writer's head order.

/// A join as its executor plans it: its spec, the slots bound before its walk, the item left out, and each step's item.
#[derive(Clone, Copy, Debug)]
pub struct JoinPlan<'a> {
    pub spec: &'a JoinSpec,
    pub pre: &'a [usize],
    pub skip: Option<usize>,
    pub items: &'a [usize],
}

/// A step of a writer's join, as the order planner reads it.
#[derive(Clone, Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum Step {
    /// It reads no rows (a filter, a function, a copy).
    Other,
    /// It reads rows and binds or folds them, not as a positive atom (a negation, an aggregate, a string join).
    Reads,
    /// A positive atom: by a key (`keyed`) or a scan; its read's listing and the order a key's rows come in
    /// (`read_order`); a scan's first read where it is one.
    Atom { keyed: bool, listing: Listing, order: Option<Arrives>, scan: Scan },
}

/// What a writer's first atom scans (no key).
#[derive(Clone, Debug, PartialEq)]
pub enum Scan {
    /// An input: its rows' runs as recorded, every row in one order (`Ok`), or why not.
    Input(Result<Arrives, String>),
    /// Component relation `r`: its delta (`delta`, a run a wave) or all of it, read through its order leading with
    /// `range`'s column where a later comparison narrows it, else its first order.
    Rel { r: usize, delta: bool, range: Option<usize> },
    /// Component relation `r` read whole by several key sets (`FullMulti`): its first order.
    Multi { r: usize },
}

/// A writer of a component's relation: its join as planned, its head, its rows as estimated, and its steps.
#[derive(Clone, Debug)]
pub struct Writer<'a> {
    /// `None`: its plan was not kept.
    pub plan: Option<JoinPlan<'a>>,
    pub head: usize,
    /// Its rows as its plan estimates them (at least one).
    pub rows: f64,
    pub steps: Vec<Step>,
    /// Each step that reads rows, its read as a class's part reads it (`StepRead`).
    pub layouts: Vec<(usize, crate::StepRead)>,
}

/// A relation of the component, as the order planner reads it.
#[derive(Clone, Debug)]
pub struct Rel {
    pub k: usize,
    /// It takes a planned first order: it holds no row yet, is no lattice's, and was not declared sorted.
    pub planned: bool,
    /// Its orders' columns, its first order first.
    pub orders: Vec<Vec<usize>>,
}

impl Writer<'_> {
    /// The order its head rows arrive in by its plan, ahead of any wave (the design "Planned Row Orders", step 4, pass
    /// 1), the component's relations in the first orders `firsts`: its first atom's rows as they are stored, each
    /// later atom's for a key in its read's order. `Err`, why it derives none.
    pub fn arrives(&self, rels: &[Rel], firsts: &[Vec<usize>]) -> Result<Arrives, String> {
        let JoinPlan { spec, pre, skip, items } = self.plan.ok_or("no plan kept")?;
        let (i, first) = self.first_read(rels, firsts)?;
        let Step::Atom { keyed, .. } = &self.steps[i] else { unreachable!("the first atom") };
        let at = items[i];
        let why = format!("its scan (item {at}, on {:?}) carries no column its head leads with", first.cols);
        // A scan's runs cut by its leading node's document where that fixes a column of the head (`of_join_documents`).
        if !*keyed && let Some(d) = of_join_documents(spec, pre, skip, &mut self.input(items, at, first.clone()), &mut |_| None) {
            return Ok(d);
        }
        of_join(spec, pre, skip, &mut self.input(items, at, first), &mut |_| None).ok_or(why)
    }

    /// Whether step `step`, a keyed read of an order whose key columns are `key` in turn, reads its keys as its
    /// bindings arrive (`arrives::merges`, the walk as `arrives` walks it): `Merge<KeyLed>`.
    pub fn merges(&self, rels: &[Rel], firsts: &[Vec<usize>], step: usize, key: &[usize]) -> bool {
        let Some(JoinPlan { spec, pre, skip, items }) = self.plan else { return false };
        let Ok((i, first)) = self.first_read(rels, firsts) else { return false };
        step > i && items.get(step).is_some_and(|&x| merges(spec, pre, skip, &mut self.input(items, items[i], first), &mut |_| None, x, key))
    }

    /// The order a later atom's rows come in for a key (its read's, `carried`), its first atom's (item `at`) `first`.
    fn input<'s>(&'s self, items: &'s [usize], at: usize, first: Arrives) -> impl FnMut(usize, &spec::Source, &[usize]) -> Option<Arrives> + 's {
        move |x: usize, _: &spec::Source, _: &[usize]| {
            if x == at {
                return Some(first.clone());
            }
            let step = items.iter().position(|&y| y == x)?;
            match &self.steps[step] {
                Step::Atom { order, .. } => carried(order.as_ref()),
                _ => None,
            }
        }
    }

    /// Its first atom's step and the order its rows come in: a scan's as stored (a component relation's in its first
    /// order `firsts`, or its order leading with a range's column), a probe's one run. `Err`, why none.
    fn first_read(&self, rels: &[Rel], firsts: &[Vec<usize>]) -> Result<(usize, Arrives), String> {
        let JoinPlan { items, .. } = self.plan.ok_or("no plan kept")?;
        let i = self.steps.iter().position(|s| matches!(s, Step::Atom { .. })).ok_or("no atom it reads")?;
        if self.steps[..i].iter().any(|s| matches!(s, Step::Reads)) {
            return Err(format!("a step before its scan (item {}) reads rows", items[i]));
        }
        let Step::Atom { keyed, order, scan, .. } = &self.steps[i] else { unreachable!("the first atom") };
        let at = items[i];
        // A component's scan narrowed by a range reads its rows through its order that leads with the range's column.
        let ranged = |r: usize, range: Option<usize>| -> Vec<usize> {
            let first = &firsts[r];
            range.and_then(|c| std::iter::once(first).chain(rels[r].orders.iter().skip(1)).find(|o| o.first() == Some(&c))).unwrap_or(first).clone()
        };
        // A first probe's rows are one probe's: planned as one run (`carried`), as its wave plans them (`arrives_from`).
        let first: Arrives = if *keyed {
            carried(order.as_ref()).ok_or(format!("its first read (item {at}) a probe whose rows come in no one run"))?
        } else {
            match scan {
                Scan::Rel { r, delta, range } => Arrives { runs: if *delta { Runs::PerWave } else { Runs::Many }, ..Arrives::on(&ranged(*r, *range)).ok_or("no columns")? },
                Scan::Multi { r } => Arrives { runs: Runs::Many, ..Arrives::on(&firsts[*r]).ok_or("no columns")? },
                Scan::Input(a) => a.clone().map_err(|why| format!("its scan (item {at}) of an input {why}"))?,
            }
        };
        Ok((i, first))
    }
}

/// Each relation's first order (the design "Planned Row Orders", step 4, pass 1): each relation of a component taking
/// one (`Rel::planned`) stores its rows in the order that costs its writers least to write in. Each writer's rows
/// arrive in an order (`Writer::arrives`), and a writer whose order leads with none of the relation's first order
/// sorts its rows into it (priced at its rows by their logarithm; a led run's ties as a sort too: the settle's ties
/// pass costs as much a row of a led run as a whole sort does a row, about 620 instructions each). The candidates are
/// the relation's order as its readers asked it, each writer's order and the one every writer holds (`together`),
/// each completed by the relation's other columns in turn; of equal ones, the first. A writer reading its relation's
/// delta carries the relation's order, so the plan is found again until it holds (three times at most). Each
/// relation's first order, and for each one changed its writers' sorts as priced.
pub fn heads(rels: &[Rel], writers: &[Writer<'_>]) -> Vec<(Vec<usize>, Option<f64>)> {
    let mut firsts: Vec<Vec<usize>> = rels.iter().map(|r| r.orders.first().cloned().unwrap_or_default()).collect();
    let mut priced: Vec<Option<f64>> = vec![None; rels.len()];
    let price = |arrives: Option<&Arrives>, rows: f64, cols: &[usize]| match arrives.and_then(|a| led_by(a, cols)) {
        Some(None) => 0.0,
        Some(Some(_)) | None => rows * rows.log2().max(1.0),
    };
    let complete = |order: &[usize], k: usize| -> Vec<usize> {
        let mut cols: Vec<usize> = order.iter().copied().filter(|&c| c < k).collect();
        for c in 0..k {
            if !cols.contains(&c) {
                cols.push(c);
            }
        }
        cols
    };
    for _ in 0..3 {
        let mut planned: Vec<(usize, Vec<usize>, f64)> = Vec::new();
        for (r, rel) in rels.iter().enumerate() {
            if !rel.planned || rel.k == 0 {
                continue;
            }
            let of: Vec<(Option<Arrives>, f64)> = writers.iter().filter(|w| w.head == r).map(|w| (w.arrives(rels, &firsts).ok(), w.rows)).collect();
            if of.iter().all(|w| w.0.is_none()) {
                continue;
            }
            let mut candidates: Vec<Vec<usize>> = vec![firsts[r].clone()];
            let known: Vec<Arrives> = of.iter().filter_map(|w| w.0.clone()).collect();
            let all = known.split_first().and_then(|(first, rest)| together(first, rest));
            for a in all.iter().chain(known.iter()) {
                candidates.push(complete(&a.cols, rel.k));
                // Its columns one value in a run first (a document's, `of_join_documents`), its order after them.
                if !a.fixed.is_empty() {
                    candidates.push(complete(&a.fixed.iter().chain(&a.cols).copied().collect::<Vec<usize>>(), rel.k));
                }
            }
            let cost = |cols: &[usize]| of.iter().map(|(a, n)| price(a.as_ref(), *n, cols)).sum::<f64>();
            let mut best = (cost(&candidates[0]), 0);
            for (i, c) in candidates.iter().enumerate().skip(1) {
                let x = cost(c);
                if x < best.0 {
                    best = (x, i);
                }
            }
            if best.1 != 0 {
                planned.push((r, candidates[best.1].clone(), best.0));
            }
        }
        if planned.is_empty() {
            break;
        }
        for (r, cols, cost) in planned {
            firsts[r] = cols;
            priced[r] = Some(cost);
        }
    }
    firsts.into_iter().zip(priced).collect()
}

/// Writer `w`'s write into its relation of first order `first` (the design "Planned Row Orders", step 4): its rows as
/// they arrive (`arrives`) hold the order (`Planned`), lead with some of it (`Led`, its ties put in order by the
/// settle), or lead with none of it, or carry no order, and its writer writes them sorted (`WriterSorted`).
pub fn emit(arrives: Option<&Arrives>, first: &[usize]) -> Emit {
    match arrives.and_then(|a| led_by(a, first)) {
        Some(None) => Emit::Planned,
        Some(Some(m)) => Emit::Led(m as u8),
        None => Emit::WriterSorted,
    }
}

/// The component's order plan: each relation's first order (`heads`), each writer's steps' orders, head order and
/// write (`emit`), the reads' forms planned for its joins (`reads`), the producers' orders (`writes`), and its
/// inputs' runs (`laid`).
pub fn plan(rels: &[Rel], writers: &[Writer<'_>], reads: Vec<crate::ReadPlan>, writes: Vec<ProducerWrite>, laid: Vec<(String, rerail_blocks::order::Laid)>) -> (OrderPlan, Vec<Option<f64>>) {
    let (heads, priced): (Vec<Vec<usize>>, Vec<Option<f64>>) = heads(rels, writers).into_iter().unzip();
    let writers = writers.iter().map(|w| writer_plan(w, rels, &heads)).collect();
    (OrderPlan { laid, heads, writers, reads, writes }, priced)
}

/// Writer `w`'s plan in the first orders `heads`: its steps' orders, its head's, its write.
pub fn writer_plan(w: &Writer<'_>, rels: &[Rel], heads: &[Vec<usize>]) -> crate::WriterPlan {
    let arrives = w.arrives(rels, heads);
    let first = heads.get(w.head).map_or(&[][..], Vec::as_slice);
    let emit = if rels.get(w.head).is_some_and(|r| r.k > 0) { emit(arrives.as_ref().ok(), first) } else { Emit::Planned };
    crate::WriterPlan {
        head: w.head,
        steps: w.steps.iter().enumerate().filter_map(|(i, s)| match s {
            Step::Atom { listing, .. } => Some((i, listing.clone())),
            _ => None,
        }).collect(),
        arrives: arrives.as_ref().ok().cloned(),
        why: arrives.err(),
        emit,
        // A key-led read whose bindings arrive led by its key reads it merged (S4c-r2).
        layouts: w.layouts.iter().map(|(i, r)| {
            let merge = r.form == Ok(rerail_join_forms::Form::SearchKeyLed) && w.merges(rels, heads, *i, &r.key);
            (*i, crate::StepRead { merge, ..r.clone() })
        }).collect(),
    }
}

// ------------------------------------------------------------------------------------------------------------------
// A wave's head order: the same derivation over the rows a wave reads, as its executor states them.

/// The order a join's head rows arrive in by its plan (`of_join`), its first atom's (step `i`) rows read in order on
/// `first` (one run), each later step's for a key in its read's order (`orders`, one per step). `Err`, why not.
pub fn arrives_from(plan: JoinPlan<'_>, reads: &[bool], i: usize, first: &[usize], orders: &[Option<Arrives>], regroups: &[Option<usize>]) -> Result<Arrives, &'static str> {
    let JoinPlan { spec, pre, skip, items } = plan;
    if reads[..i].iter().any(|&r| r) {
        return Err("a step before its scan reads rows");
    }
    let at_first = items[i];
    let regroup = |at: usize| items.iter().position(|&x| x == at).and_then(|step| regroups.get(step).copied().flatten());
    of_join(spec, pre, skip, &mut |at, _, _| {
        if at == at_first {
            return Arrives::on(first);
        }
        let step = items.iter().position(|&x| x == at)?;
        carried(orders.get(step)?.as_ref())
    }, &mut |at| regroup(at))
    .ok_or("its plan derives no order of its head")
}

/// The order a join's head rows arrive in by its plan, its first atom (step `i`) scanning the range `lo..hi` of rows
/// recorded in runs of orders back to back (`ranges`): for each run, its first row and the head's order from it,
/// each later step's rows for a key in its read's order (`orders`), each step's bindings put in order by `regroups`'
/// slot. Each run's head rows are a run of their own; where several runs feed one keyed batch, its bindings come from
/// several, so the order after its key is not carried. A run is cut where its leading column's node passes to a
/// document of a lower key (`of_join_documents`, `starts`: the rows where a run so cut starts), where its rows then
/// hold the head's first order whole (`first`) and do not as it lies. `unknown`: a step whose rows for a key come in
/// row order over the rows a level paired (its pairs' right rows). `scans`: the scan reads values (its rows have a
/// node to cut by). `Err`, why not.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn planned_arrives(plan: JoinPlan<'_>, reads: &[bool], orders: &[Option<Arrives>], i: usize, ranges: &[(u32, u32, Vec<usize>)], lo: u32, hi: u32, regroups: &[Option<usize>], unknown: Option<usize>, first: &[usize],
                       scans: bool, starts: &mut dyn FnMut(u32, u32, &[usize]) -> Vec<u32>) -> Result<Vec<(u32, Arrives)>, &'static str> {
    let JoinPlan { spec, pre, skip, items } = plan;
    if reads[..i].iter().any(|&r| r) {
        return Err("a step before its scan reads rows");
    }
    if ranges.is_empty() {
        return Err("its scan's range in no recorded order");
    }
    // The runs tile the range, each in an order.
    let mut at = lo;
    for (a, b, cols) in ranges {
        if *a != at || cols.is_empty() {
            return Err("its scan's range partly in a recorded order");
        }
        at = *b;
    }
    if at != hi {
        return Err("its scan's range partly in a recorded order");
    }
    let first_atom = spec.items.iter().enumerate().position(|(at, item)| Some(at) != skip && matches!(item, spec::JoinItem::Atom { neg: false, .. })).ok_or("no first atom")?;
    let regroup = |at: usize| items.iter().position(|&x| x == at).and_then(|step| regroups.get(step).copied().flatten());
    let runs = if ranges.len() == 1 { Runs::One } else { Runs::Many };
    // Each order's head orders, found once: as its runs lie, and cut by its leading node's document where that leads more.
    let mut found: Vec<(&[usize], Arrives, Option<Arrives>)> = Vec::new();
    let mut out: Vec<(u32, Arrives)> = Vec::with_capacity(ranges.len());
    for (a, b, cols) in ranges {
        let k = match found.iter().position(|f| f.0 == cols.as_slice()) {
            Some(k) => k,
            None => {
                let mut input = |at: usize, _: &spec::Source, _: &[usize]| -> Option<Arrives> {
                    if at == first_atom {
                        return Arrives::on(cols).map(|a| Arrives { runs, ..a });
                    }
                    let step = items.iter().position(|&x| x == at)?;
                    if Some(step) == unknown {
                        return None;
                    }
                    carried(orders.get(step)?.as_ref())
                };
                let arrives = of_join(spec, pre, skip, &mut input, &mut |at| regroup(at)).ok_or("its plan derives no order of its head")?;
                let documents = scans.then(|| of_join_documents(spec, pre, skip, &mut input, &mut |at| regroup(at))).flatten()
                    .filter(|d| led_by(d, first) == Some(None) && led_by(&arrives, first) != Some(None));
                found.push((cols, arrives, documents));
                found.len() - 1
            }
        };
        match &found[k].2 {
            Some(d) => {
                let d = d.clone();
                out.extend(starts(*a, *b, cols).into_iter().map(|s| (s, d.clone())));
            }
            None => out.push((*a, found[k].1.clone())),
        }
    }
    Ok(out)
}

// ------------------------------------------------------------------------------------------------------------------
// The record of the run's reads, and the forms and orders planned from it (the design "The Order Planner").
//
// The run's reads are a filed record (`Reads`, decision 0742): a chunk plans by the chunks filed when it began. Two
// places act on the choice, both reading the same record:
//
// - the relation's producer, at its component's open (`writes`): the orders its readers' reads chose it to write
//   with its rows (`Form::WaveOrder`, `Form::WaveHashOrder`), never its first order;
// - the reader's open: the form made from the frozen rows (`read_form`), built ahead of its walk.
//
// A read the record does not hold yet (the run's first chunks) takes today's shape, counted as unplanned.

/// A relation's reads by one key set over the run's chunks: their probes and the rows they found, the rows it held
/// when read, and the chunks they were in.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Seen {
    pub probes: u64,
    pub found: u64,
    /// Of `probes`, the whole key's tests (the step binds nothing).
    pub tests: u64,
    /// Of `probes`, a join class's, the rest the walk's.
    pub class: u64,
    pub rows: u64,
    pub chunks: u32,
}

/// The run's keyed reads of derived inputs, by relation (name, width) and key set (sorted): filed in the chunks'
/// order, a chunk's own read as one chunk.
#[derive(Clone, Default)]
pub struct Reads(BTreeMap<(String, usize, Vec<usize>), Seen>);

/// The chunks that froze each relation (`freeze_builds`), read or not, by name and width. Never layered (read as the
/// run filed it): every stratum's close writes it.
#[derive(Clone, Default)]
pub struct Frozen(rustc_hash::FxHashMap<(String, usize), u32>);

impl profile::filed::Filed for Frozen {
    /// Read as the run filed it (`read_run`) or as its own stratum wrote it: never as layers.
    const LAYERED: bool = false;
    fn absorb(&mut self, later: &Self) {
        for (k, n) in &later.0 {
            *self.0.entry(k.clone()).or_default() += n;
        }
    }
}

/// What the join search prices a relation's reads by (`read_price`, the design "The Order Planner", P5), as its last
/// freeze left it: its width, its rows, the columns its rows lie in order on, and whether a producer of the run writes
/// it. Keyed by name alone, its width in the entry: the search asks about every keyed step (1.1 M asks on the all
/// corpus, 5% of them a relation here), and a miss is a lookup by the name as it is. Never layered: read as the run
/// filed it.
#[derive(Clone, Default)]
pub struct Shapes(rustc_hash::FxHashMap<String, (usize, u64, Vec<usize>, bool)>);

impl profile::filed::Filed for Shapes {
    /// Read as the run filed it (`read_run`): never as layers.
    const LAYERED: bool = false;
    fn absorb(&mut self, later: &Self) {
        self.0.extend(later.0.iter().map(|(k, v)| (k.clone(), v.clone())));
    }
}

/// Records `name`'s shape (`Shapes`) at its freeze: `k` columns, `rows` rows lying in order on `lead`, a producer's or
/// not; what the next chunks' join search prices its reads by (`read_price`).
pub fn shape(name: &str, k: usize, rows: u64, lead: &[usize], produced: bool) {
    profile::filed::write(|r: &mut Shapes| {
        r.0.insert(name.to_owned(), (k, rows, lead.to_vec(), produced));
    });
}

/// The design "The Order Planner", P5: a keyed read's price for the join search, in CPU ns past what the search takes
/// a probe to cost (a block hash index's, `BLOCK_PROBE_NS`), or `None` where it has none (the planner off; a relation
/// no earlier chunk froze; no key). `name` (`k` columns) probed by `cols`, `probes` times, finding `out` rows: its
/// probes and whole-key tests (the search counts its rows out already) in the form its open would make: the one
/// planned for the earlier chunks' read of the key where they read it; else in place where its rows lie on the key,
/// else a block hash index made at its first probe (P4: a read with no record takes today's shape). Its make with it,
/// whether earlier chunks read the key or not: a form is made at a freeze because chunks read its key (P4), so an order
/// that stops reading it stops its make. Made free where read before, the order that ran first kept its key's form
/// free and every other order paid its own: `public_route` (`all`) took the scan of 300 k `public_candidate` rows and a
/// probe of `public_best_len` by a key read before (its block, 32 ms at the freeze, unpriced) over its probe of
/// `public_candidate` by a key never read (its block, the same 32 ms, priced).
///
/// Priced as the open makes it, not as the cheapest form for this read: an unread key on three columns of
/// `dead_traits` (80 k rows) priced as an order (42 ns a row) against the block its open makes (109) gave its reader a
/// 5 ms saving that no run makes, and an order the run ran slower.
pub fn read_price(name: &str, k: usize, cols: &[usize], probes: f64, out: f64) -> Option<f64> {
    if !planner_on() || cols.is_empty() {
        return None;
    }
    let set = set_of(cols);
    let (rows, lies, produced) = profile::filed::read_run(|run: Option<&Shapes>| {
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
    planner_on() && profile::filed::read_run(|run: Option<&Shapes>| run.and_then(|r| r.0.get(name)).is_some_and(|e| e.0 == k))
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

impl profile::filed::Filed for Reads {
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
    profile::filed::read_run(|run: Option<&Reads>| run.and_then(|r| r.0.get(key).copied()))
}

/// Each of `rels`' reads (its index in them, name and width) as the run had filed them when this chunk began, by key
/// set.
fn filed_reads_of<'a>(rels: impl Iterator<Item = (usize, &'a str, usize)>) -> Vec<(usize, Vec<usize>, Seen)> {
    profile::filed::read_run(|run: Option<&Reads>| {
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
pub fn set_of(cols: &[usize]) -> Vec<usize> {
    let mut set = cols.to_vec();
    set.sort_unstable();
    set.dedup();
    set
}

/// A read of `name` (`k` columns) by `cols` ran: `probes` probes, `found` rows found, of `rows` it held; `test`, its
/// step binds nothing (each probe a test of the whole key); `class`, a join class read it (not the walk). Several
/// readers of one key in a chunk are one read; the rows it held are the chunk's.
#[allow(clippy::too_many_arguments)]
pub fn note(name: &str, k: usize, cols: &[usize], probes: u64, found: u64, test: bool, class: bool, rows: u64) {
    profile::filed::write(|r: &mut Reads| {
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

/// The read of `name` (`k` columns) by `cols` over the chunks filed when this one began: `None` where none read it so.
fn recorded(name: &str, k: usize, cols: &[usize]) -> Option<Seen> {
    filed_read(&(name.to_owned(), k, set_of(cols))).filter(|s| s.chunks > 0 && s.probes > 0)
}

/// Why a read's form was not built at its relation's freeze, as its reader makes it (P4): the earlier chunks' record
/// of the read: none (the chunk began before any chunk that read it was filed), or made in some of the chunks that
/// froze its relation (the plan makes it where a chunk reads it, at its first probe).
pub fn why_unbuilt(name: &str, k: usize, cols: &[usize]) -> &'static str {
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
pub fn planner_on() -> bool {
    profile::setting(|| !matches!(std::env::var("RERAIL_FORMS").as_deref(), Ok("today")))
}

/// The orders producers wrote for later readers in this chunk (`writes`), by relation and key set: read by the
/// measurement aid `RERAIL_FORMS=waves-unread`.
#[derive(Clone, Default)]
struct Written(std::collections::BTreeSet<(String, usize, Vec<usize>)>);

impl profile::filed::Filed for Written {
    /// Read as the run filed it (`read_run`) or as its own stratum wrote it: never as layers.
    const LAYERED: bool = false;
    fn absorb(&mut self, later: &Self) {
        self.0.extend(later.0.iter().cloned());
    }
}

/// `RERAIL_FORMS=waves-unread` (a measurement aid): producers write the orders planned for their later readers, and
/// the readers do not read them (each served as with no planner): what the orders cost their producers alone.
fn waves_unread() -> bool {
    profile::setting(|| matches!(std::env::var("RERAIL_FORMS").as_deref(), Ok("waves-unread")))
}

/// Whether a reader of `name` (`k` columns) passes over the order its producer wrote it by `cols` for this chunk
/// (`waves_unread`).
pub fn unread(name: &str, k: usize, cols: &[usize]) -> bool {
    waves_unread() && {
        let key = (name.to_owned(), k, set_of(cols));
        profile::filed::read_parts(|_base: &[&Written], own: Option<&Written>| own.is_some_and(|w| w.0.contains(&key)))
    }
}

/// `RERAIL_FORMS=waves-unshared` (a measurement aid): producers write the orders planned for their later readers, who
/// read them, and the producer's own probes do not.
pub fn waves_unshared() -> bool {
    profile::setting(|| matches!(std::env::var("RERAIL_FORMS").as_deref(), Ok("waves-unshared")))
}

/// Measurement aids on the reads planned as an order made ahead (`Form::Order`): 0 none; 1 `RERAIL_FORMS=no-orders`,
/// each read by a block hash index instead; 2 `RERAIL_FORMS=orders-unread`, its order built and dropped, the read by a
/// block hash index (the order's build alone, against its reads); 3 `RERAIL_FORMS=class-orders`, an order only for a
/// read mostly a join class's, 4 `walk-orders`, only for one mostly the walk's, each other read a block hash index's.
pub fn orders_arm() -> u8 {
    profile::setting(|| match std::env::var("RERAIL_FORMS").as_deref() {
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
    profile::setting(|| !matches!(std::env::var("RERAIL_FORMS").as_deref(), Ok("no-waves")))
}

/// Counts a read's form as served or planned, by name (the run's profile).
pub fn count(what: &str) {
    rerail_prof::count_named_args(format_args!("a derived input's read served: {what}"), 1);
}

/// The form planned for the read of frozen relation `name` (`k` columns, a producer's where `produced`) by `cols`,
/// and its price: `None` where the run's earlier chunks did not read it so, or the planner is off. `distinct`: the
/// key's columns' distinct values; `lies`: its rows lie in an order the key leads.
pub fn read_form(name: &str, k: usize, cols: &[usize], distinct: f64, lies: bool, produced: bool) -> Option<(Form, f64)> {
    let (form, ns, read) = match planned(name, k, cols, distinct, lies, produced) {
        Ok(Some(p)) => p,
        Ok(None) => return None,
        Err(()) => {
            count("no read recorded (today's shape)");
            return None;
        }
    };
    if profile::on() {
        profile::decision("a derived input's read: its form (relation: k, key, form, its price and today's, a chunk)", || {
            let today = access::form_ns(if read.lies { Form::InPlace } else { Form::Block }, &read).unwrap_or(f64::NAN);
            format!("{name}: k {k}, key {cols:?}, {form:?}, {:.2} ms against {:.2} ms ({:.0} probes, {:.0} tests, {:.0} found, {:.0} rows, {:.0}% a class's)", ns / 1e6, today / 1e6, read.probes, read.tests, read.found, read.rows, read.class * 100.0)
        });
    }
    Some((form, ns))
}

/// The form `read_form` plans for the read, its price and the read it priced, nothing counted or said: `Ok(None)`
/// where the planner is off or the read is one no producer's write is read by, `Err` where the run's earlier chunks
/// did not read it so.
fn planned(name: &str, k: usize, cols: &[usize], distinct: f64, lies: bool, produced: bool) -> Result<Option<(Form, f64, access::Read)>, ()> {
    if !planner_on() || (waves_unread() && unread(name, k, cols)) {
        return Ok(None);
    }
    let seen = recorded(name, k, cols).ok_or(())?;
    let read = read_of(seen, cols.len(), distinct, lies, produced);
    let (mut form, ns) = access::cheapest(&read);
    if form == Form::Order && matches!((orders_arm(), read.class >= 0.5), (3, false) | (4, true)) {
        form = Form::Block;
    }
    Ok(Some((form, ns, read)))
}

/// The run's record of its earlier chunks' reads of relation `name` (`k` columns) by key set `cols`, as the planner
/// prices a read from it (`planned_read`): a fact the plan is made from, said beside it (`order-record`).
pub fn seen(name: &str, k: usize, cols: &[usize]) -> Option<Seen> {
    recorded(name, k, cols)
}

/// The form planned for the read (`read_form`'s), as a plan states it: nothing counted or said, so a planner may ask
/// it of each step that reads it.
pub fn planned_read(name: &str, k: usize, cols: &[usize], distinct: f64, lies: bool, produced: bool) -> Option<Form> {
    planned(name, k, cols, distinct, lies, produced).ok().flatten().map(|(f, _, _)| f)
}

/// A relation whose producer may write orders for its later readers (`writes`): its name and width, each column's
/// distinct values where its statistics know them, and its first order: its columns as a key gives them, and the
/// columns its lead hashes (none for an order on its columns alone).
pub struct Produced<'a> {
    pub name: &'a str,
    pub k: usize,
    pub distinct: Vec<Option<u64>>,
    pub first: &'a [usize],
    pub hash: &'a [usize],
}

impl Produced<'_> {
    /// Whether its first order answers the key set `keys`: its leading columns are the key's (a hash-led order's, past
    /// the hash of columns all of the key's).
    pub fn answers(&self, keys: &[usize]) -> bool {
        let (first, n) = (self.first, keys.len());
        let led = n <= first.len() && keys.iter().all(|c| first[..n].contains(c));
        if self.hash.is_empty() { n > 0 && led } else { led && self.hash.iter().all(|c| keys.contains(c)) }
    }
}

/// The orders each of `rels` writes with its rows for its later readers: those reads of it the run's earlier chunks
/// made whose cheapest form is one its producer writes (`Form::written_by_producer`), each an order past its first
/// (its first order is its writers' and same-stratum readers', `heads`), led by its key's hash or its columns.
pub fn writes(rels: &[Produced<'_>]) -> Vec<ProducerWrite> {
    if !planner_on() {
        return Vec::new();
    }
    let mut out: Vec<ProducerWrite> = Vec::new();
    for (i, cols, seen) in filed_reads_of(rels.iter().enumerate().filter(|(_, r)| r.k > 0).map(|(i, r)| (i, r.name, r.k))) {
        if seen.probes == 0 {
            continue;
        }
        let rel = &rels[i];
        // Its rows not written yet, a column's distinct values unknown: as many as the rows it held.
        let distinct = cols.iter().map(|&c| rel.distinct.get(c).copied().flatten().filter(|&d| d > 0).map_or(seen.rows as f64, |d| d as f64)).sum();
        let lies = rel.answers(&cols);
        let (form, _) = access::cheapest(&read_of(seen, cols.len(), distinct, lies, true));
        if form.written_by_producer() {
            out.push(ProducerWrite { rel: i, cols, form });
        }
    }
    for w in &out {
        let hashed = w.form == Form::WaveHashOrder;
        count(if hashed { "an order led by its hash, its producer's" } else { "an order led by its columns, its producer's" });
        if waves_unread() {
            let key = (rels[w.rel].name.to_owned(), rels[w.rel].k, w.cols.clone());
            profile::filed::write(|x: &mut Written| x.0.insert(key));
        }
    }
    out
}

/// The design "The Order Planner", P4: the reads to build at the freeze of `frozen` (each relation's name and width,
/// frozen at its producer's close before any reader opens it): each read every earlier chunk that froze its relation
/// recorded of it, by its index in `frozen` and key set. A read some chunks made and others not keeps its planned form,
/// made at its first probe: built at freeze it was made in every chunk and read in some (844 forms of 3.5 M rows on
/// the all corpus); made at its probe it costs the same where it is read and nothing where it is not.
pub fn freeze_builds(frozen: &[(&str, usize)]) -> Vec<(usize, Vec<usize>)> {
    if !planner_on() || frozen.is_empty() {
        return Vec::new();
    }
    // This chunk froze each: a chunk of each relation (its reads' share of them, the next chunks').
    profile::filed::write(|r: &mut Frozen| {
        for &(name, k) in frozen {
            r.0.insert((name.to_owned(), k), 1);
        }
    });
    let counts: Vec<u32> = profile::filed::read_run(|run: Option<&Frozen>| frozen.iter().map(|&(name, k)| run.and_then(|r| r.0.get(&(name.to_owned(), k)).copied()).unwrap_or(0)).collect());
    // Each read made in every chunk that froze its relation: else made at its first probe, where a chunk reads it.
    filed_reads_of(frozen.iter().enumerate().map(|(i, &(name, k))| (i, name, k)))
        .into_iter()
        .filter(|(i, cols, s)| s.probes > 0 && !cols.is_empty() && s.chunks >= counts[*i])
        .map(|(i, cols, _)| (i, cols))
        .collect()
}

#[cfg(test)]
mod tests;
