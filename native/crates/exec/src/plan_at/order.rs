//! The order plan over the run (the Class Executor plan S4d5b): `orders::plan` over facts read through `PlanAt`, the
//! component's heads and its writers as the caller states them. Each step's read is setfix's `writer_of` and
//! `layout_of` restated over the run: an input's from `read_at` (S4d5a), a component relation's from its head.

use rerail_blocks::order::{Laid, Order};
use rerail_logic_core::code_rule_dsl::facts::vtab::RangeListing;
use rerail_logic_core::code_rule_dsl::logic::access::Form as Planned;

use super::{Analysed, ColumnSketch, PlanAt, lies_in, read_at};
use crate::arrives::{Arrives, Runs};
use crate::orders::{self, JoinPlan, Listing, Lying, Scan, Step as Read, Writer};
use crate::rule::{Src, Step};
use crate::spec::Source;
use crate::{OrderPlan, ProducerWrite, ReadPlan, StepRead};

/// An order of a component relation as it opens (`HeadAt::orders`): its columns as the relation holds them (a
/// hash-led one's lead first, `hashed` columns hashed after it), its runs, and those of the relation's delta's wave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeadOrder {
    pub cols: Vec<usize>,
    pub hashed: usize,
    pub runs: usize,
    pub delta_runs: usize,
}

impl HeadOrder {
    /// Its columns as a key gives them: a hash-led order's past its lead.
    pub fn key_cols(&self) -> &[usize] {
        if self.hashed > 0 { &self.cols[1..] } else { &self.cols }
    }

    /// The columns its lead hashes.
    fn hash_key(&self) -> &[usize] {
        if self.hashed == 0 { &[] } else { &self.cols[1..=self.hashed] }
    }

    /// Whether this order answers key set `set` (every key in `set` leads `key_cols`, and every hashed column is in `set`).
    pub fn answers(&self, set: &[usize]) -> bool {
        let kc = self.key_cols();
        if set.is_empty() || set.len() > kc.len() {
            return false;
        }
        self.hash_key().iter().all(|c| set.contains(c)) && set.iter().all(|c| kc[..set.len()].contains(c))
    }
}

/// Orders `k` columns so every key set in `sets` (a chain under inclusion) is a prefix (setfix's `chained`).
fn chained(sets: &[Vec<usize>], k: usize) -> Vec<usize> {
    let mut ordered: Vec<&Vec<usize>> = sets.iter().collect();
    ordered.sort_by_key(|s| s.len());
    let mut cols: Vec<usize> = Vec::with_capacity(k);
    for s in ordered {
        for &c in s {
            if !cols.contains(&c) {
                cols.push(c);
            }
        }
    }
    for c in 0..k {
        if !cols.contains(&c) {
            cols.push(c);
        }
    }
    cols
}

/// A component relation as it opens, stated by its caller (setfix's store, the executor's own): its width; whether it
/// takes a planned first order (no row yet, no lattice's, not declared sorted); its orders, its first first; its rows,
/// its delta's rows (`lo..hi`), whether rows past its orders are read (pushed since they were made); and the record
/// of how its rows `0..n` lie.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeadAt {
    pub k: usize,
    pub planned: bool,
    pub orders: Vec<HeadOrder>,
    pub n: u32,
    pub delta: (u32, u32),
    pub past: bool,
    pub lying: Lying,
}

impl HeadAt {
    /// The order whose leading columns hold the most of `keys` (all of them leading), and how many: a hash-led one
    /// only where `keys` holds every column it hashes (setfix's `best_order`).
    pub fn best(&self, keys: &[usize]) -> Option<(&HeadOrder, usize)> {
        self.orders.iter().map(|o| (o, o.key_cols().iter().take_while(|c| keys.contains(c)).count())).filter(|&(o, m)| m > 0 && m >= o.hash_key().len()).max_by_key(|&(_, m)| m)
    }

    /// As the order planner reads it (`orders::Rel`).
    pub fn rel(&self) -> orders::Rel {
        orders::Rel { k: self.k, planned: self.planned, orders: self.orders.iter().map(|o| o.cols.clone()).collect() }
    }

    /// How its rows `lo..hi` lie, from row 0 of them.
    fn lying_over(&self, lo: u32, hi: u32) -> Lying {
        let runs = self.lying.runs.iter().map(|(a, b, c)| ((*a).max(lo), (*b).min(hi), c)).filter(|(a, b, _)| a < b).map(|(a, b, c)| (a - lo, b - lo, c.clone())).collect();
        Lying { runs, len: hi - lo }
    }

    /// Registers a reader's key set `keys` during component planning (setfix's `Rel::want_planning`): if empty and the
    /// key sets on the first order form a chain, reorders the first order to serve them; otherwise adds a hashed order.
    pub fn want_planning(&mut self, keys: &[usize], serves: &mut Vec<Vec<Vec<usize>>>) {
        let first = usize::from(self.n > 0);
        self.want_shaped(keys, first, true, serves);
    }

    /// Adds an extra order written with the relation's rows for later readers (setfix's `Rel::want_order`), never
    /// reordering the first order.
    pub fn want_order(&mut self, keys: &[usize], hashed: bool, serves: &mut Vec<Vec<Vec<usize>>>) {
        self.want_shaped(keys, 1, hashed, serves);
    }

    fn want_shaped(&mut self, keys: &[usize], first: usize, hashed: bool, serves: &mut Vec<Vec<Vec<usize>>>) {
        let mut set: Vec<usize> = keys.to_vec();
        set.sort_unstable();
        set.dedup();
        if set.is_empty() || set.len() > self.k || self.orders.is_empty() {
            return;
        }
        if serves.len() < self.orders.len() {
            serves.resize_with(self.orders.len(), Vec::new);
        }
        if let Some(i) = self.orders.iter().position(|o| o.answers(&set)) {
            if !serves[i].contains(&set) {
                serves[i].push(set);
            }
            return;
        }
        let is_chain = serves[0].iter().all(|t| t.iter().all(|c| set.contains(c)) || set.iter().all(|c| t.contains(c)));
        if first == 0 && self.n == 0 && is_chain {
            serves[0].push(set);
            self.orders[0].cols = chained(&serves[0], self.k);
            self.orders[0].hashed = 0;
        } else {
            let rest: Vec<usize> = self.orders[0].cols.iter().copied().filter(|c| !set.contains(c)).collect();
            let (cols, hash_len) = if hashed {
                let mut v = Vec::with_capacity(1 + set.len() + rest.len());
                v.push(self.k);
                v.extend_from_slice(&set);
                v.extend_from_slice(&rest);
                (v, set.len())
            } else {
                let mut v = Vec::with_capacity(set.len() + rest.len());
                v.extend_from_slice(&set);
                v.extend_from_slice(&rest);
                (v, 0)
            };
            let runs = usize::from(self.n > 0);
            let delta_runs = usize::from(self.delta.1 > self.delta.0);
            self.orders.push(HeadOrder { cols, hashed: hash_len, runs, delta_runs });
            serves.push(vec![set]);
        }
    }
}

/// Plans each head relation's producer-written orders for later readers (`orders::writes`, moved from setfix's
/// `serving::written`) and applies them to `heads`.
pub fn plan_writes(heads: &mut [HeadAt], serves: &mut [Vec<Vec<Vec<usize>>>], names: &[&str], sketches: &[&[ColumnSketch]]) -> Vec<ProducerWrite> {
    let writes = {
        let facts: Vec<orders::Produced<'_>> = heads.iter().enumerate().map(|(i, h)| {
            let sk = sketches.get(i).copied().unwrap_or(&[]);
            orders::Produced {
                name: names.get(i).copied().unwrap_or(""),
                k: h.k,
                distinct: (0..h.k).map(|c| sk.get(c).map(|s| s.ndv as u64)).collect(),
                first: h.orders.first().map_or(&[][..], |o| o.key_cols()),
                hash: h.orders.first().map_or(&[][..], |o| o.hash_key()),
            }
        }).collect();
        orders::writes(&facts)
    };
    for w in &writes {
        if let Some(h) = heads.get_mut(w.rel) {
            h.want_order(&w.cols, w.form == Planned::WaveHashOrder, &mut serves[w.rel]);
        }
    }
    writes
}

/// A writer of a component relation, stated by its caller: its join as its executor planned it, its head, its rows as
/// its line estimates them, and its spec compiled and analysed over the run (`Compiling`, `analysed`) with each input's
/// source by its number.
pub struct WriterAt<'a> {
    pub plan: Option<JoinPlan<'a>>,
    pub head: usize,
    pub rows: f64,
    pub analysed: &'a Analysed,
    pub srcs: &'a [Option<Source>],
}

impl WriterAt<'_> {
    /// Input `n`'s source (`Compiling::srcs`).
    pub fn src(&self, n: usize) -> Option<&Source> {
        self.srcs.get(n)?.as_ref()
    }

    /// Step `k`'s range column (`Ranged`).
    fn range(&self, k: usize) -> Option<usize> {
        self.analysed.ranges.get(k).copied().flatten().map(|g| g.col)
    }

    /// Step `k`'s column read after its key in an order (`analyse::ordered`).
    pub fn then(&self, k: usize) -> Option<usize> {
        self.analysed.ordered.iter().find(|&&(s, _)| s == k).map(|&(_, c)| c)
    }
}

/// Step `k` of writer `w`: its source and key columns, where it reads rows by an atom or an aggregate.
fn read_of<'s>(w: &'s WriterAt<'_>, k: usize) -> Option<(&'s Src, Vec<usize>)> {
    match w.analysed.steps.get(k)? {
        Step::Atom { src, keys, .. } | Step::Scalar { src, keys, .. } => Some((src, keys.iter().map(|&(c, _)| c).collect())),
        _ => None,
    }
}

/// How step `k`'s read of writer `w` lists a key's rows, its source's width, and how its rows lie (setfix's
/// `listing_of`): an input's keyed read as its open makes it (`read_at`); an input's scan in row order, or by its
/// view's source's range lookup where a range narrows it and its rows lie in no one run of that column's order; a
/// component relation's through its order answering most of the key (a scan's: its order led by the range's column),
/// led by its columns past the key over the runs the read reads, rows past its orders after them. `None`: no
/// positive atom, or no input.
pub fn listing_at<P: PlanAt + ?Sized>(at: &P, heads: &[HeadAt], w: &WriterAt<'_>, k: usize) -> Option<(Listing, usize, Lying)> {
    let Step::Atom { src, keys, neg: false, .. } = w.analysed.steps.get(k)? else { return None };
    let cols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
    let range = w.range(k);
    match src {
        Src::In(n) => {
            let s = w.src(*n)?;
            let input = at.input(s)?;
            if !cols.is_empty() {
                let r = read_at(at, s, &cols, w.then(k))?;
                return Some((r.listing, input.k, r.lying));
            }
            let lying = at.lying(s).unwrap_or_default();
            // A scan under a range read through an order on the range's column (`analyse::ordered` of no key, setfix's
            // `index_then`): led by it, over its recorded runs where they cover every row, else one.
            if let Some(c) = w.then(k).filter(|&c| range == Some(c) && at.view(s).is_none()) {
                let runs = match lies_in(&lying, &[c]) {
                    Some(l) if l.runs > 1 => l.runs,
                    _ => usize::from(lying.len > 0),
                };
                return Some((Listing::Led { cols: vec![c], runs, past: false }, input.k, lying));
            }
            // A view's source's range lookup, where the rows lie in no one run of the range column's order: as the
            // source states it lists them.
            let looked = range.filter(|&c| {
                let within: Vec<(u32, u32)> = lying.runs.iter().filter(|r| r.2.first() == Some(&c)).map(|r| (r.0, r.1)).collect();
                within != [(0, lying.len)]
            }).and_then(|c| {
                let v = at.view(s).filter(|v| v.whole())?;
                Some((c, v.src.range_indexed(*v.cols.get(c)?)?))
            });
            let listing = match looked {
                Some((c, RangeListing::Value)) => Listing::Led { cols: vec![c], runs: 1, past: false },
                _ => Listing::Rows,
            };
            Some((listing, input.k, lying))
        }
        Src::Delta(r) | Src::Full(r) | Src::FullMulti(r, _) => {
            let h = heads.get(*r)?;
            let delta = matches!(src, Src::Delta(_));
            let (lo, hi) = if delta { h.delta } else { (0, h.n) };
            let past = !delta && h.past;
            let runs = |o: &HeadOrder| if delta { o.delta_runs } else { o.runs };
            let cols = match src {
                Src::FullMulti(_, c) => c.to_vec(),
                _ => cols,
            };
            let listing = if cols.is_empty() {
                match range.and_then(|c| h.orders.iter().find(|o| o.cols.first() == Some(&c))) {
                    Some(o) => Listing::Led { cols: o.cols.clone(), runs: runs(o), past },
                    None => Listing::Rows,
                }
            } else {
                match h.best(&cols) {
                    Some((o, m)) => Listing::Led { cols: o.key_cols()[m..].to_vec(), runs: runs(o), past },
                    None => Listing::Rows,
                }
            };
            Some((listing, h.k, h.lying_over(lo, hi)))
        }
    }
}

/// An input's rows as a first scan reads them (`Scan::Input`): every row in a recorded run of one order, one run or
/// several; `Err`, why not.
fn input_scan(lying: &Lying) -> Result<Arrives, String> {
    let cols = lying.runs.first().map(|r| r.2.clone()).ok_or_else(|| "with no recorded run".to_owned())?;
    if cols.is_empty() || lying.runs.iter().any(|r| r.2 != cols) || lying.runs.iter().map(|r| r.1 - r.0).sum::<u32>() != lying.len {
        return Err("in no one order".into());
    }
    Ok(Arrives { runs: if lying.runs.len() == 1 { Runs::One } else { Runs::Many }, ..Arrives::on(&cols).ok_or_else(|| "of no columns".to_owned())? })
}

/// How rows lie (`Laid`) from their record (`Sorted::laid`'s): its ranges back to back from row 0, a range read where
/// it begins past the last one's end. `None` where some row is in none, or a range is of no columns.
pub fn laid_of(lying: &Lying) -> Option<Laid> {
    let mut laid = Laid::no_rows();
    let mut at = 0;
    for (a, b, c) in &lying.runs {
        if *b <= at {
            continue;
        }
        if *a > at {
            return None;
        }
        laid.push(b - at, Order::of_cols(c)?);
        at = *b;
    }
    (at == lying.len).then_some(laid)
}

const VIEW: &str = "a view's rows: no form reads a view until the node forms";

/// Step `k`'s read of writer `w` as a class's part reads it (setfix's `layout_of`): a view's none; a base input's by
/// value where its open reads it so, else in place where its record lies on the key (in several runs: `Runs<KeyLed>`);
/// a derived input's by its planned form; a component relation's through its best order leading with every key
/// column. A first scan under a range: ranged where an order (or the input's record) leads with the range's column.
/// Its keys in the run's compile's order (item order). `None`: no atom or aggregate.
pub fn layout_at<P: PlanAt + ?Sized>(at: &P, heads: &[HeadAt], w: &WriterAt<'_>, k: usize) -> Option<StepRead> {
    use rerail_join_forms::Form;
    let (src, kcols) = read_of(w, k)?;
    let s = match src {
        Src::In(n) => Some(w.src(*n)?),
        _ => None,
    };
    let view = s.is_some_and(|s| at.view(s).is_some());
    let rows = if view { Err(VIEW) } else { Ok(()) };
    // A key-led order's: its key's columns as it leads with them, and its column after them.
    let led = |order: &[usize]| {
        let lead = order.iter().take_while(|c| kcols.contains(c)).count();
        if lead == kcols.len() { Ok((Form::SearchKeyLed, order.get(lead).copied(), order[..lead].to_vec())) } else { Err("keys its planned order leads with only some of: no form checks the rest") }
    };
    let in_place = |lying: &Lying, why: &'static str| match lies_in(lying, &kcols) {
        Some(l) => led(&l.key).map(|(f, _, key)| (if l.runs > 1 { Form::RunsKeyLed } else { f }, l.next, key)),
        None => Err(why),
    };
    let mut sorted = kcols.clone();
    sorted.sort_unstable();
    let planned: Result<(Form, Option<usize>, Vec<usize>), &'static str> = if view {
        Err(VIEW)
    } else if kcols.is_empty() {
        Err("a read of no key: no form reads every row a binding")
    } else {
        match (src, s) {
            (Src::In(_), Some(s)) => {
                let input = at.input(s)?;
                let lying = at.lying(s).unwrap_or_default();
                if input.base {
                    if kcols.len() == 1 && read_at(at, s, &kcols, w.then(k)).is_some_and(|r| r.by_value) {
                        Ok((Form::ByValue, None, kcols.clone()))
                    } else {
                        in_place(&lying, "a base input's read by no recorded order leading with its key: no form")
                    }
                } else {
                    let lies = lies_in(&lying, &kcols).is_some();
                    let form = match (&input.name, at.read_facts(s, &kcols)) {
                        (Some(name), Some(r)) => orders::planned_read(name, input.k, &kcols, r.distinct, lies, r.produced),
                        _ => None,
                    };
                    match form {
                        Some(Planned::InPlace) => in_place(&lying, "a read planned in place over rows laid in no order leading with its key: no form"),
                        // Made ahead on the key's columns, then a range's.
                        Some(Planned::Order) => Ok((Form::SearchKeyLed, w.range(k).filter(|c| !kcols.contains(c)), kcols.clone())),
                        // Its producer's, on the key's set, its columns ascending (`orders::writes`).
                        Some(Planned::WaveOrder) => Ok((Form::SearchKeyLed, None, sorted)),
                        Some(Planned::WaveHashOrder) => Ok((Form::SearchHashLed, None, sorted)),
                        Some(Planned::Block) => Ok((Form::Group, None, kcols.clone())),
                        Some(Planned::Bitmaps) => Err("a read planned by value bitmaps, which no part reads: no form"),
                        None => Err("a read with no planned form (no record of it): no form"),
                    }
                }
            }
            (Src::Delta(r) | Src::Full(r) | Src::FullMulti(r, _), _) => match heads.get(*r).and_then(|h| h.best(&kcols)) {
                Some((o, _)) => led(o.key_cols()),
                None => Err("a component relation's read by no planned order: no form"),
            },
            _ => return None,
        }
    };
    let (form, next, key) = match planned {
        Ok((f, n, key)) => (Ok(f), n, key),
        Err(why) => (Err(why), None, Vec::new()),
    };
    // A first scan under a later comparison's range of its column.
    let ranged = kcols.is_empty() && !view && w.range(k).is_some_and(|c| match (src, s) {
        (Src::Delta(r) | Src::Full(r), _) => heads.get(*r).is_some_and(|h| h.orders.iter().any(|o| o.cols.first() == Some(&c))),
        (Src::In(_), Some(s)) => lies_in(&at.lying(s).unwrap_or_default(), &[c]).is_some(),
        _ => false,
    });
    // Whether it merges is the order planner's (`orders::writer_plan`).
    Some(StepRead { rows, form, next, key, ranged, merge: false })
}

/// Writer `w` as the order planner reads it (`orders::Writer`, setfix's `writer_of`): each positive atom's read's
/// listing and the order a key's rows come in (`read_order`), and what a first scan reads; another step that reads
/// rows; one that reads none. Each step that reads rows, its layout (`layout_at`).
pub fn writer_at<'a, P: PlanAt + ?Sized>(at: &P, heads: &[HeadAt], w: &WriterAt<'a>) -> Writer<'a> {
    let steps = w.analysed.steps.iter().enumerate().map(|(k, s)| match s {
        Step::Atom { src, keys, neg: false, .. } => {
            let (listing, width, lying) = listing_at(at, heads, w, k).unwrap_or((Listing::Rows, 0, Lying::default()));
            let order = orders::read_order(&listing, width, &lying);
            let range = w.range(k);
            let scan = match src {
                Src::Delta(r) => Scan::Rel { r: *r, delta: true, range },
                Src::Full(r) => Scan::Rel { r: *r, delta: false, range },
                Src::FullMulti(r, _) => Scan::Multi { r: *r },
                Src::In(n) if keys.is_empty() => Scan::Input(w.src(*n).and_then(|s| at.lying(s)).ok_or_else(|| "with no recorded run".to_owned()).and_then(|l| input_scan(&l))),
                Src::In(_) => Scan::Input(Err("probed by a key".into())),
            };
            Read::Atom { keyed: !keys.is_empty(), listing, order, scan }
        }
        Step::Atom { .. } | Step::Scalar { .. } | Step::StrJoin { .. } | Step::Unused { .. } => Read::Reads,
        _ => Read::Other,
    }).collect();
    let layouts = (0..w.analysed.steps.len()).filter_map(|k| Some((k, layout_at(at, heads, w, k)?))).collect();
    Writer { plan: w.plan, head: w.head, rows: w.rows, steps, layouts }
}

/// The component's order plan over the run (`orders::plan`, setfix's `plan_orders`' facts): its heads as they open,
/// its writers, each keyed read of a derived named input with the form its open asks for (once each), each input read
/// in row order or by its runs and how its rows lie (`laid_of`), and the producers' writes as given. With each
/// relation's writers' sorts priced, where it takes a planned first order.
pub fn order_plan<P: PlanAt + ?Sized>(at: &P, heads: &[HeadAt], writers: &[WriterAt<'_>], writes: Vec<ProducerWrite>) -> (OrderPlan, Vec<Option<f64>>) {
    let rels: Vec<orders::Rel> = heads.iter().map(HeadAt::rel).collect();
    let planned: Vec<Writer<'_>> = writers.iter().map(|w| writer_at(at, heads, w)).collect();
    let mut reads: Vec<ReadPlan> = Vec::new();
    let mut laid: Vec<(String, Laid)> = Vec::new();
    for (w, pw) in writers.iter().zip(&planned) {
        for (k, (s, read)) in w.analysed.steps.iter().zip(&pw.steps).enumerate() {
            let Step::Atom { src: Src::In(n), keys, .. } = s else { continue };
            let Some(src) = w.src(*n) else { continue };
            let Some(input) = at.input(src) else { continue };
            let Some(name) = input.name.clone() else { continue };
            let cols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
            if !cols.is_empty() && !input.base && at.view(src).is_none() {
                let form = read_at(at, src, &cols, w.then(k)).and_then(|r| r.planned);
                let read = ReadPlan { input: name.clone(), k: input.k, cols: orders::set_of(&cols), form, planned: form.is_some() };
                if !reads.contains(&read) {
                    reads.push(read);
                }
            }
            if matches!(read, Read::Atom { listing: Listing::Rows | Listing::Led { .. }, .. })
                && !laid.iter().any(|(x, _)| *x == name)
                && !(!cols.is_empty() && at.view(src).is_some_and(|v| v.ids || v.src.made_on_lookup() || v.src.text_matcher().is_some()))
                && let Some(l) = at.lying(src).as_ref().and_then(laid_of)
            {
                laid.push((name, l));
            }
        }
    }
    orders::plan(&rels, &planned, reads, writes, laid)
}

/// Thin `PlanAt` adapter used by `order_plan_exec` so `orders::plan` computes optimal `OrderPlan::heads`
/// (`ConePlan::first_orders`) via cached `HeldView::lying_fast` without triggering `HeldView::laid_made` row scans.
struct FastViewLying<'a, P: PlanAt + ?Sized>(&'a P);

impl<P: PlanAt + ?Sized> PlanAt for FastViewLying<'_, P> {
    fn relation(&self, s: &Source) -> Option<Vec<super::Part<'_>>> { self.0.relation(s) }
    fn view(&self, s: &Source) -> Option<super::ViewAt> { self.0.view(s) }
    fn lying(&self, s: &Source) -> Option<Lying> { self.0.lying_fast(s) }
    fn lying_fast(&self, s: &Source) -> Option<Lying> { self.0.lying_fast(s) }
    fn dead(&self, s: &Source) -> bool { self.0.dead(s) }
    fn sketch(&self, s: &Source, c: usize) -> Option<super::ColumnSketch> { self.0.sketch(s, c) }
    fn atom(&mut self, _x: &str) -> i64 { unreachable!("FastViewLying is read-only") }
    fn text(&self, c: i64) -> String { self.0.text(c) }
    fn is_text(&self, c: i64, x: &str) -> bool { self.0.is_text(c, x) }
    fn one_row(&self, s: &Source, cols: &[usize]) -> bool { self.0.one_row(s, cols) }
    fn input(&self, s: &Source) -> Option<super::InputAt> { self.0.input(s) }
    fn read_facts(&self, s: &Source, cols: &[usize]) -> Option<super::ReadFacts> { self.0.read_facts(s, cols) }
    fn kept(&self, s: &Source) -> Vec<super::KeptOrder> { self.0.kept(s) }
    fn recorded(&self, name: &str, k: usize, cols: &[usize]) -> Option<crate::orders::Seen> { self.0.recorded(name, k, cols) }
    fn device_fn(&self, name: &str) -> Option<crate::rule::DeviceFn> { self.0.device_fn(name) }
    fn device_text(&self, name: &str) -> bool { self.0.device_text(name) }
    fn switches(&self) -> super::Switches { self.0.switches() }
}

/// Lean order plan for generic `ClassExecutor` execution (`ConePlan::from_comp_plan`): skips `OrderPlan::reads`
/// and `OrderPlan::laid` (which `ConePlan` never reads), computes `WriterPlan::layouts` directly when
/// `!any_head_read`, and runs `orders::plan` through `FastViewLying` when `any_head_read` so intra-cone heads
/// keep optimal `first_orders` without `HeldView::laid_made` row scans.
pub fn order_plan_exec<P: PlanAt + ?Sized>(
    at: &P,
    heads: &[HeadAt],
    writers: &[WriterAt<'_>],
    writes: Vec<ProducerWrite>,
    any_head_read: bool,
) -> (OrderPlan, Vec<Option<f64>>) {
    if !any_head_read {
        let head_orders: Vec<Vec<usize>> = heads
            .iter()
            .map(|ha| ha.orders.first().map_or_else(|| (0..ha.k).collect(), |o| o.cols.clone()))
            .collect();
        let writer_plans: Vec<crate::WriterPlan> = writers
            .iter()
            .map(|w| {
                let layouts = (0..w.analysed.steps.len()).filter_map(|k| Some((k, layout_at(at, heads, w, k)?))).collect();
                crate::WriterPlan {
                    head: w.head,
                    steps: Vec::new(),
                    arrives: None,
                    why: None,
                    emit: crate::Emit::Planned,
                    layouts,
                }
            })
            .collect();
        let priced = vec![None; heads.len()];
        return (
            OrderPlan { laid: Vec::new(), heads: head_orders, writers: writer_plans, reads: Vec::new(), writes },
            priced,
        );
    }
    let fast = FastViewLying(at);
    let rels: Vec<orders::Rel> = heads.iter().map(HeadAt::rel).collect();
    let planned: Vec<Writer<'_>> = writers.iter().map(|w| writer_at(&fast, heads, w)).collect();
    orders::plan(&rels, &planned, Vec::new(), writes, Vec::new())
}
