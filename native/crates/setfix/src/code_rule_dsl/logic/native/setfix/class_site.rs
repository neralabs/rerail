//! The walk's site of a join's class (the "Drop-in Join Classes" design, step 2): a class read where setfix's walk
//! reads, and written where it writes, in its place at the top of `run_join_in_each_unframed`.
//!
//! - Its relations are the walk's: a component relation's rows (its delta's `lo..hi`, or all), an input's, read where
//!   they lie (`Rows`), their dead rows (a component's level cap with them) skipped.
//! - Its orders are the walk's probes (`cands::candidates`: the relation's orders, an input's index, each probe from
//!   where the step's last ended), each candidate's keys checked as the walk checks them.
//! - Its rows go where `emit_head` puts them: its terms (a `@cat` interned through the walk's `Interner`), into
//!   `collect`, or offered to the head's fresh rows under the width cap (decision 0462), `emitted` counted.
//! - It adds to `JoinRule::counts` as the walk does (each step's bindings in and out), returns the head rows it made,
//!   and under a budget (decision 0206) spends it a chunk of first-step rows at a time, handing back the rows a cut
//!   left in the walk's form (`Rows0`).
//!
//! A rule's class is chosen once (`JoinRule::class`): its steps as parts (`plan`), where a class of them is built. A
//! rule with none, and an entry the class does not take (a level's pairs), is walked.

use super::cands::{self, Rows};
use super::*;
use rerail_join_classes::chunk::{CHUNK, Chunk};
use rerail_join_classes::class::{Part, SLOTS};
use rerail_join_classes::parts::{EmitSetup, FilterSetup, MapSetup, ProbeSetup, STEPS_MOST, ScanSetup, Val};
use rerail_join_classes::rowprog::{Bind, Read, RowProg, Src as From};
use rerail_join_classes::site::Site;
use std::cell::{Cell, RefCell};

/// The walk's site.
pub(super) struct SetfixSite;

/// A relation a part reads: its rows `lo..lo + n` where they lie (a scan's), or the rows `ids` (a first step's
/// candidates of its key, or a cut's rows left); a probe's reads rows by id (`lo` 0).
#[derive(Clone, Copy)]
pub(super) struct Held<'a> {
    rows: Rows<'a>,
    lo: u32,
    n: u32,
    /// The rows' ids, where a list: its first and its length (the caller's list, which lives while the class runs:
    /// a window of it is set as each window runs, the parts set up once).
    ids: Option<(*const u32, u32)>,
    _rows: core::marker::PhantomData<&'a [u32]>,
}

impl<'a> Held<'a> {
    fn of(rows: Rows<'a>) -> Held<'a> {
        Held { rows, lo: 0, n: 0, ids: None, _rows: core::marker::PhantomData }
    }

    #[inline(always)]
    fn id(&self, p: u32) -> u32 {
        match self.ids {
            // SAFETY: `p` is below the list's length (`Site::len`), and the list lives while the class runs.
            Some((ids, _)) => unsafe { *ids.add(p as usize) },
            None => self.lo + p,
        }
    }
}

/// Row `id`'s column `c`, where it lies.
#[inline(always)]
fn value(rows: Rows<'_>, id: u32, c: usize) -> i64 {
    match rows {
        Rows::Comp(r) => r.value(id as usize, c),
        Rows::In(r) if r.view.is_none() => r.rows.get(id, c),
        _ => rows.row(id).at(c),
    }
}

/// A probe's order: the walk's probe of its step (`cands::candidates`), with the step's probe state.
pub(super) struct Order<'a> {
    j: &'a JoinRule,
    src: &'a Src,
    store: &'a Store,
    keys: &'a [(usize, Key)],
    /// The step's range (`JoinRule::ranges`), read as the walk's probe reads it (`Ranged::within`): its ends bound by
    /// slots are the probe's keys after the step's own (`range_keys`).
    range: Option<Ranged>,
    state: RefCell<(Box<LastProbe>, [u32; runs::HINTS])>,
}

/// A probe's keys: the step's, then its range's ends bound by slots (`Order::range`), each its slot's value, at no
/// column of the relation (`END`).
const END: usize = usize::MAX;

fn probe_keys(keys: &[(usize, Key)], range: Option<Ranged>, bound: &[(usize, i64)]) -> Vec<(Val, usize)> {
    let mut out: Vec<(Val, usize)> = keys.iter().map(|&(c, key)| (val(key, bound), c)).collect();
    for end in range.iter().flat_map(|r| [r.lo, r.hi]).flatten() {
        if let (Key::Slot(_), _) = end {
            out.push((val(end.0, bound), END));
        }
    }
    out
}

/// Where a class's rows go: as `emit_head` puts them.
pub(super) struct Sink<'a> {
    j: &'a JoinRule,
    head: usize,
    store: &'a Store,
    cap: usize,
    out: RefCell<Out>,
}

/// Its writers, the walk's, borrowed for the class's call (`run_class`), which outlives every use: held as pointers so
/// that a part's sink (`&Sink`) is as long-lived as any borrow of it.
struct Out {
    syms: *mut Interner,
    fresh: *mut [Fresh],
    collect: Option<*mut Vector<i64>>,
    /// The head rows made (`emit_head`'s `n`), and the error that stopped it (the width cap's).
    n: u64,
    error: Option<Error>,
    row: Vector<i64>,
    /// Slots preset by the caller (or a value of `each`): the head reads them as they are.
    preset: Vec<(usize, i64)>,
}

impl Site for SetfixSite {
    type Rel<'a> = Held<'a>;
    type Order<'a> = &'a Order<'a>;
    type Sink<'a> = &'a Sink<'a>;

    #[inline(always)]
    fn len(r: Held<'_>) -> usize {
        match r.ids {
            Some((_, n)) => n as usize,
            None => r.n as usize,
        }
    }

    /// Its dead rows' bits, places `64 k..`: a component relation's (with its level cap) or an input's.
    fn dead(r: Held<'_>, k: usize) -> u64 {
        let first = 64 * k as u32;
        let n = (Self::len(r) as u32).saturating_sub(first).min(64);
        let bits = match (r.rows, r.ids) {
            (Rows::In(rel), None) => Some(&rel.dead[..]),
            (Rows::Comp(rel), None) if rel.cap == u32::MAX => Some(&rel.dead[..]),
            _ => None,
        };
        if let Some(bits) = bits {
            // The word of rows `lo + first..`, from the two words it straddles.
            let at = (r.lo + first) as usize;
            let (w, s) = (at / 64, at % 64);
            let lo = bits.get(w).copied().unwrap_or(0) >> s;
            let hi = if s == 0 { 0 } else { bits.get(w + 1).copied().unwrap_or(0) << (64 - s) };
            return lo | hi;
        }
        (0..n).fold(0u64, |m, i| m | u64::from(r.rows.dead(r.id(first + i))) << i)
    }

    fn read_range(r: Held<'_>, col: usize, from: u32, out: &mut [i64]) {
        match (r.rows, r.ids) {
            (Rows::Comp(rel), None) => rel.data.read_range(col, r.lo + from, out),
            (Rows::In(rel), None) if rel.view.is_none() => rel.rows.read_range(col, r.lo + from, out),
            _ => {
                for (i, x) in out.iter_mut().enumerate() {
                    *x = value(r.rows, r.id(from + i as u32), col);
                }
            }
        }
    }

    #[inline(always)]
    fn get(r: Held<'_>, row: u32, col: usize) -> i64 {
        value(r.rows, r.id(row), col)
    }

    /// Each key's candidates as the walk's probe gives them, the dead ones skipped and each key column checked (a
    /// probe's candidates may lead with some of its key, or hold rows in no order yet).
    fn find(_r: Held<'_>, o: &Order<'_>, cols: &[usize], kv: &[i64], at: &[u16], first: bool, pairs: &mut Vec<(u16, u32)>) {
        let cols = &cols[..o.keys.len()];
        let mut st = o.state.borrow_mut();
        let (last, hints) = &mut *st;
        let nk = o.keys.len();
        let mut key = [0i64; MAX_KEY];
        let mut ends = [0i64; SLOTS];
        for (j, &p) in at.iter().enumerate() {
            for (i, k) in key[..nk].iter_mut().enumerate() {
                *k = kv[i * CHUNK + j];
            }
            let within: Within = o.range.and_then(|r| {
                let mut e = nk;
                for end in [r.lo, r.hi].into_iter().flatten() {
                    if let (Key::Slot(s), _) = end {
                        ends[s] = kv[e * CHUNK + j];
                        e += 1;
                    }
                }
                r.within(&ends, o.j.cells.as_deref())
            });
            let (rows, found) = cands::candidates(o.j, o.src, o.store, &key[..nk], o.keys, hints, last, u64::MAX, within, false);
            found.any(|id| {
                if rows.dead(id) || !(0..nk).all(|i| value(rows, id, cols[i]) == key[i]) {
                    return false;
                }
                pairs.push((p, id));
                first
            });
        }
    }

    /// Its live rows' head rows, as `emit_head` makes them; none past an error (the walk stops at one).
    fn emit<const S: usize>(s: &&Sink<'_>, _slots: &[usize], c: &Chunk<S>, at: &mut [u16; CHUNK], n: usize) {
        let s: &Sink<'_> = s;
        let mut o = s.out.borrow_mut();
        let o = &mut *o;
        // SAFETY: the writers `run_class` borrowed for the call (`Out`); only the sink reads them meanwhile.
        let (syms, fresh) = unsafe { (&mut *o.syms, &mut *o.fresh) };
        for &r in &at[..n] {
            if o.error.is_some() {
                return;
            }
            let slot = |k: usize| o.preset.iter().find(|p| p.0 == k).map_or(c.cols[k][r as usize], |p| p.1);
            let mut row = std::mem::take(&mut o.row);
            row.clear();
            for t in &s.j.out {
                let v = match t {
                    Term::Slot(k) => slot(*k),
                    Term::Const(v) => *v,
                    Term::Cat(a, b) => {
                        let (a, b) = (slot(*a), slot(*b));
                        cat(syms, a, b)
                    }
                };
                row.push(v);
            }
            o.n += 1;
            if let Some(out) = o.collect {
                // SAFETY: as the writers'.
                unsafe { &mut *out }.extend_from_slice(&row);
            } else {
                let rel = &s.store.rels[s.head];
                if fresh[s.head].n + rel.n >= s.cap {
                    o.error = Some(super::super::width::too_wide(&rel.table, s.cap));
                } else {
                    fresh[s.head].emitted += 1;
                    fresh[s.head].offer(&row, rel);
                }
            }
            o.row = row;
        }
    }
}

/// How the walk's joins run (`RERAIL_SETFIX_CLASSES`): walked (`off`, the default while the design's step 4 has not
/// priced the classes), by their class where one fits (`on`), or both, each class held to the walk (`check`: a
/// difference panics, naming the rule).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Mode {
    Off,
    On,
    Check,
}

/// A test's mode, over the run's (0: the run's; 1 + `Mode` as a number). A test runs in a process of its own.
#[cfg(test)]
pub(super) static TEST_MODE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

thread_local! {
    /// A check's walk running (`check`): it, and every join it runs, walked.
    static WALK_ONLY: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn mode() -> Mode {
    if WALK_ONLY.with(Cell::get) {
        return Mode::Off;
    }
    #[cfg(test)]
    match TEST_MODE.load(std::sync::atomic::Ordering::Relaxed) {
        1 => return Mode::Off,
        2 => return Mode::On,
        3 => return Mode::Check,
        _ => {}
    }
    rerail_prof::code_rule_dsl::logic::profile::setting(|| match std::env::var("RERAIL_SETFIX_CLASSES").as_deref() {
        Ok("on") => Mode::On,
        Ok("check") => Mode::Check,
        _ => Mode::Off,
    })
}

/// A step's part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Scan,
    Probe,
    Semi,
    Anti,
    Filter,
    Map,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Scan => "Scan",
            Kind::Probe => "Probe",
            Kind::Semi => "Semi",
            Kind::Anti => "Anti",
            Kind::Filter => "Filter",
            Kind::Map => "Map",
        }
    }
}

/// A rule's class: each step's part, in order (the first a scan), or why it has none.
#[derive(Clone, Debug)]
pub struct Plan {
    kinds: Vec<Kind>,
}

impl Plan {
    /// Its chain's parts' names, as the class catalogue names them.
    pub fn names(&self) -> Vec<&'static str> {
        self.kinds.iter().map(|k| k.name()).collect()
    }
}

/// The class of `j`'s steps, walked with a cut at the tail (`cut`: a walk that does not collect, `tail`) or not:
/// each step a part, its chain one a class is built of. `Err`: why it has none.
pub(super) fn plan(j: &JoinRule, cut: bool) -> std::result::Result<Plan, String> {
    let p = plan_of(j, cut);
    #[cfg(test)]
    if let Err(why) = &p && !why.starts_with(rerail_join_classes::class::UNBUILT) {
        PLANNED.lock().unwrap().insert(format!("unfit {why}"));
    }
    p
}

fn plan_of(j: &JoinRule, cut: bool) -> std::result::Result<Plan, String> {
    let n = j.steps.len();
    if n == 0 || n + 1 > STEPS_MOST {
        return Err(format!("{n} steps"));
    }
    if j.nslots > SLOTS {
        return Err(format!("{} slots past a class's {SLOTS}", j.nslots));
    }
    let cut_from = if cut { tail(j) } else { usize::MAX };
    let mut kinds = Vec::with_capacity(n);
    for (i, st) in j.steps.iter().enumerate() {
        let kind = match st {
            Step::Atom { src, neg, binds, .. } => {
                match src {
                    Src::Delta(_) | Src::Full(_) => {}
                    Src::In(r, _) if j.bound(r).view.is_none() => {}
                    Src::In(..) => return Err("a view's atom".to_owned()),
                    Src::FullMulti(..) => return Err("a probe of a relation's orders by several key sets".to_owned()),
                }
                if i == 0 {
                    // A first step that binds nothing is a test (one row on, the walk's `exists`); one past the tail's
                    // first ends at its first row made.
                    if *neg || binds.is_empty() {
                        return Err("a first step that binds nothing".to_owned());
                    }
                    if cut_from == 0 {
                        return Err("a first step past the tail's first".to_owned());
                    }
                    Kind::Scan
                } else if *neg {
                    Kind::Anti
                } else if binds.is_empty() {
                    Kind::Semi
                } else if i >= cut_from {
                    // Past the tail's first step, the walk ends a step's loop at the first row made: the last step's
                    // is a semi-join. One before it, looping on until the rest holds, counts as no part does.
                    if i + 1 != n {
                        return Err("a joined step past the tail's first, not the last".to_owned());
                    }
                    Kind::Semi
                } else {
                    Kind::Probe
                }
            }
            Step::Eq { .. } | Step::Ne { .. } | Step::Lt { .. } | Step::Let { .. } => {
                if i == 0 {
                    return Err("a first step not an atom".to_owned());
                }
                if matches!(st, Step::Let { .. }) { Kind::Map } else { Kind::Filter }
            }
            _ => return Err(format!("a step {}", shape_token(st))),
        };
        kinds.push(kind);
    }
    // A slot past the chunk's columns.
    let past = |s: usize| s >= SLOTS;
    if j.out.iter().any(|t| match *t { Term::Slot(s) => past(s), Term::Cat(a, b) => past(a) || past(b), Term::Const(_) => false }) {
        return Err("a head slot past a class's".to_owned());
    }
    let plan = Plan { kinds };
    let names = plan.names();
    #[cfg(test)]
    PLANNED.lock().unwrap().insert(if rerail_join_classes::class::built(&names) { names.join(",") } else { format!("unbuilt {}", names.join(",")) });
    if !rerail_join_classes::class::built(&names) {
        return Err(format!("{}{}", rerail_join_classes::class::UNBUILT, names.join(",")));
    }
    Ok(plan)
}

/// A test's rules' chains, as planned (those of no class built named so).
#[cfg(test)]
pub(super) static PLANNED: Mutex<std::collections::BTreeSet<String>> = Mutex::new(std::collections::BTreeSet::new());

/// A key's value as a part reads it: a slot's (a preset one's value), or a constant.
fn val(k: Key, preset: &[(usize, i64)]) -> Val {
    match k {
        Key::Const(c) => Val::Const(c),
        Key::Slot(s) => match preset.iter().find(|p| p.0 == s) {
            Some(&(_, v)) => Val::Const(v),
            None => Val::Slot(s),
        },
    }
}

/// A part's row program over a relation's columns `cols` (each a column of the program, after `skip` of its keys'):
/// its binds and its tests of column pairs.
fn prog(binds: &[(usize, usize)], tests: &[(usize, usize)], skip: usize) -> (Vec<usize>, RowProg) {
    let mut cols: Vec<usize> = Vec::new();
    let mut at = |c: usize| match cols.iter().position(|&x| x == c) {
        Some(p) => skip + p,
        None => {
            cols.push(c);
            skip + cols.len() - 1
        }
    };
    let binds = binds.iter().map(|&(c, s)| (Bind::Read(Read { src: From::Col(at(c)), doc: false }), s)).collect();
    let tests = tests.iter().map(|&(a, b)| (at(a), at(b))).collect();
    (cols, RowProg { binds, tests, ..RowProg::default() })
}

/// A comparison's filter: `a op b`, each a slot's value or a constant (`Filter`'s row program: one operation, its bit
/// the row's verdict).
fn compare(a: Key, b: Key, op: u32, preset: &[(usize, i64)]) -> FilterSetup {
    let read = |k: Key| Read { src: match val(k, preset) { Val::Slot(s) => From::Slot(s), Val::Const(c) => From::Const(c) }, doc: false };
    FilterSetup::new(RowProg { cols: vec![read(a), read(b)], ops: vec![[0, 0, 1, op | 64 << 8]], last: Some(0), ..RowProg::default() })
}

/// What a class run of a join returned: its head rows, and whether it ran (`None`: the walk goes on).
pub(super) type Ran = Option<Result<u64>>;

/// The join `j` by its class, where it has one and the entry is one a class takes: the walk's arguments, its head
/// rows made (`None`: the walk runs it).
#[allow(clippy::too_many_arguments)]
pub(super) fn run(j: &JoinRule, head: usize, store: &Store, syms: &mut Interner, fresh: &mut [Fresh], preset: &[(usize, i64)], collect: &mut Option<&mut Vector<i64>>,
                  paired: Option<&level::Paired>, each: &mut Option<(&[usize], &mut dyn FnMut(&mut Vector<i64>, &mut [i64]) -> bool)>, limit: &mut Option<Limit>, limited: &mut Option<&mut Limited>) -> Ran {
    let m = mode();
    if m == Mode::Off || paired.is_some() {
        return None;
    }
    let cut = collect.is_none();
    let plan = match j.class[usize::from(cut)].get_or_init(|| plan(j, cut)) {
        Ok(p) => p,
        Err(why) => {
            if crate::code_rule_dsl::prof::on() {
                crate::code_rule_dsl::prof::count_named_args(format_args!("setfix.class unfit: {why}"), 1);
            }
            return None;
        }
    };
    // Rows restricted at a step past the first (a cut's, read where another order reads them) are the walk's.
    if limit.as_ref().and_then(|l| l.only.as_ref()).is_some_and(|o| o.0 != 0) {
        return None;
    }
    if m == Mode::Check {
        // Held to the walk where the walk can run again on the same entry: one call, unlimited.
        if each.is_some() || limit.is_some() {
            return None;
        }
        return check(j, plan, head, store, syms, fresh, preset, collect);
    }
    let limit = limit.take();
    Some(run_class(j, plan, head, store, syms, fresh, preset, collect.as_deref_mut(), each, limit, limited, None))
}

/// Each probe's keys and each comparison's sides as `bound` holds the slots it presets (a value of `each`).
fn patch(parts: &mut [Part<'_, SetfixSite>], j: &JoinRule, bound: &[(usize, i64)]) {
    let read = |k: Key| Read { src: match val(k, bound) { Val::Slot(s) => From::Slot(s), Val::Const(c) => From::Const(c) }, doc: false };
    for (part, st) in parts.iter_mut().zip(j.steps.iter()) {
        match (part, st) {
            (Part::Probe(s) | Part::Semi(s) | Part::Anti(s), Step::Atom { keys, .. }) => {
                for (x, y) in s.keys.iter_mut().zip(probe_keys(keys, s.order.range, bound)) {
                    x.0 = y.0;
                }
            }
            (Part::Filter(f), Step::Eq { a, b } | Step::Ne { a, b } | Step::Lt { a, b, .. }) => f.prog.cols = vec![read(*a), read(*b)],
            (Part::Map(m), Step::Let { a, b }) => m.binds = vec![(read(*b), *a)],
            _ => {}
        }
    }
}

/// `run`, its counts (in and out per step) into `counts_into` where given (a check's), else into the join's.
#[allow(clippy::too_many_arguments)]
fn run_class(j: &JoinRule, plan: &Plan, head: usize, store: &Store, syms: &mut Interner, fresh: &mut [Fresh], preset: &[(usize, i64)], collect: Option<&mut Vector<i64>>,
             each: &mut Option<(&[usize], &mut dyn FnMut(&mut Vector<i64>, &mut [i64]) -> bool)>, limit: Option<Limit>, limited: &mut Option<&mut Limited>,
             counts_into: Option<&mut Vec<[u64; 2]>>) -> Result<u64> {
    let t0 = crate::code_rule_dsl::prof::on().then(Instant::now);
    let nsteps = j.steps.len();
    let Step::Atom { src: src0, keys: keys0, .. } = &j.steps[0] else { unreachable!("a class's first step is an atom") };
    let (budget, only) = match limit {
        Some(l) => (l.budget, l.only.map(|o| o.1)),
        None => (u64::MAX, None),
    };

    let sink = Sink {
        j,
        head,
        store,
        cap: super::super::width::Limits::here().cap,
        out: RefCell::new(Out { syms, fresh, collect: collect.map(|c| c as *mut Vector<i64>), n: 0, error: None, row: Vector::new(), preset: preset.to_vec() }),
    };
    // The bindings' slots: the caller's preset, then each value of `each` in turn (into the same collect vector).
    let mut each = each.take();
    let ys: Vec<usize> = each.as_ref().map_or_else(Vec::new, |e| e.0.to_vec());
    let mut vals = vec![0i64; ys.len()];
    let mut bound: Vec<(usize, i64)> = preset.to_vec();
    bound.extend(ys.iter().map(|&y| (y, 0)));
    let (rows0, cands0) = candidates_of_src(j, src0, store);
    // The parts, set up once: a binding's values put into their keys and comparisons as each binding comes
    // (`patch`), the first step's rows each window's.
    let orders: Vec<Option<Order<'_>>> = j
        .steps
        .iter()
        .enumerate()
        .map(|(i, st)| match st {
            Step::Atom { src, keys, .. } if i > 0 => Some(Order { j, src, store, keys, range: j.ranges.get(i).copied().flatten(), state: RefCell::new((LastProbe::for_steps(1).pop().flatten().expect("a probe state"), [0; runs::HINTS])) }),
            _ => None,
        })
        .collect();
    let mut parts: Vec<Part<'_, SetfixSite>> = j
        .steps
        .iter()
        .zip(&plan.kinds)
        .enumerate()
        .map(|(i, (st, k))| match (st, k) {
            (Step::Atom { binds, tests, .. }, Kind::Scan) => {
                let (cols, p) = prog(binds, tests, 0);
                Part::Scan(ScanSetup::new(Held::of(rows0), cols, p))
            }
            (Step::Atom { src, keys, binds, tests, .. }, _) => {
                let o = orders[i].as_ref().expect("an atom's order");
                let (rows, _) = candidates_of_src(j, src, store);
                let keys = probe_keys(keys, o.range, &bound);
                let exists = matches!(k, Kind::Semi | Kind::Anti);
                let (cols, p) = prog(if exists { &[] } else { binds }, tests, keys.len());
                let s = ProbeSetup::new(Held::of(rows), o, keys, cols, p);
                match k {
                    Kind::Probe => Part::Probe(s),
                    Kind::Semi => Part::Semi(s),
                    _ => Part::Anti(s),
                }
            }
            (Step::Eq { a, b }, _) => Part::Filter(compare(*a, *b, 0, &bound)),
            (Step::Ne { a, b }, _) => Part::Filter(compare(*a, *b, 1, &bound)),
            (Step::Lt { a, b, or_eq }, _) => Part::Filter(compare(*a, *b, if *or_eq { 3 } else { 2 }, &bound)),
            // `a = b`: the slot set to the value, every row (the walk's `Let`).
            (Step::Let { a, b }, _) => Part::Map(MapSetup { binds: vec![(Read { src: match val(*b, &bound) { Val::Slot(s) => From::Slot(s), Val::Const(c) => From::Const(c) }, doc: false }, *a)] }),
            _ => unreachable!("a planned step"),
        })
        .collect();
    let emit = EmitSetup::<'_, SetfixSite> { slots: Vec::new(), out: &sink };
    let of = RowsOf::of(j, src0);
    let mut work = 0u64;
    let mut walk_counts = vec![[0u64; 2]; nsteps];
    let mut stop = false;
    let mut total = 0u64;
    let mut left: Option<Vec<u32>> = None;
    // The first step's rows where they are a list (its key's candidates, a cut's rows left): this call's scratch.
    let mut ids: Vector<u32> = Vector::new();
    let mut hints = [0u32; runs::HINTS];
    let mut last = LastProbe::for_steps(1).pop().flatten().expect("a probe state");
    loop {
        if let Some((_, next)) = &mut each {
            // SAFETY: the collect vector `collect` holds, borrowed for this call; nothing else reads it meanwhile.
            let out = unsafe { &mut *sink.out.borrow().collect.expect("a join run for each value collects") };
            if !next(out, &mut vals) {
                break;
            }
            out.clear();
            for (b, &v) in bound[preset.len()..].iter_mut().zip(&vals) {
                b.1 = v;
            }
            sink.out.borrow_mut().preset.clone_from(&bound);
            patch(&mut parts, j, &bound);
        }
        walk_counts[0][0] += 1;
        work += 1;
        // The first step's rows: its range where its key is none, else its key's candidates (a constant's, or the
        // binding's); a cut's rows left, those alone, in the order the cut left them.
        // Its rows as the walk's first step reads them (`cands::candidates`): its range read where an order (or the
        // input's own order) reads it, its key's candidates.
        let key: Vec<i64> = keys0.iter().map(|&(_, k)| match val(k, &bound) { Val::Const(c) => c, Val::Slot(s) => unreachable!("slot {s} of a first step's key unbound") }).collect();
        let within: Within = j.ranges.first().copied().flatten().and_then(|r| {
            let mut slots = [0i64; SLOTS];
            for &(s, v) in &bound {
                if s < SLOTS {
                    slots[s] = v;
                }
            }
            r.within(&slots, j.cells.as_deref())
        });
        let (rows, found) = if keys0.is_empty() && within.is_none() { (rows0, cands0.clone()) } else { cands::candidates(j, src0, store, &key, keys0, &mut hints, &mut last, u64::MAX, within, false) };
        let listed = !keys0.is_empty() || only.is_some() || !matches!(found, Cands::Range(..));
        let (lo, n) = match &found {
            _ if listed => (0, 0),
            &Cands::Range(lo, hi) => (lo, hi - lo),
            _ => unreachable!("a range"),
        };
        if listed {
            ids.clear();
            let keep = |id: u32| !rows.dead(id) && keys0.iter().zip(&key).all(|(&(c, _), &v)| value(rows, id, c) == v);
            match only.as_ref().and_then(|o| o.order.as_deref()) {
                Some(order) => {
                    let mut inside: Vec<u32> = Vec::new();
                    found.any(|id| {
                        inside.push(id);
                        false
                    });
                    inside.sort_unstable();
                    ids.extend(order.iter().copied().filter(|id| inside.binary_search(id).is_ok() && keep(*id)));
                }
                None => {
                    found.any(|id| {
                        if only.as_ref().is_none_or(|o| o.has(id)) && keep(id) {
                            ids.push(id);
                        }
                        false
                    });
                }
            }
        }
        let (lo, n) = if listed { (0, ids.len() as u32) } else { (lo, n) };
        total += u64::from(n);
        // A window of first-step rows at a time under a budget (each a chunk), else all at once.
        let window = if budget == u64::MAX { n.max(1) } else { CHUNK as u32 };
        let mut at = 0u32;
        while at < n {
            let w = (n - at).min(window);
            if let Part::Scan(s) = &mut parts[0] {
                s.rel = if listed { Held { rows: rows0, lo: 0, n: w, ids: Some((ids[at as usize..].as_ptr(), w)), _rows: core::marker::PhantomData } } else { Held { rows: rows0, lo: lo + at, n: w, ids: None, _rows: core::marker::PhantomData } };
            }
            let counts: [Cell<u64>; STEPS_MOST] = Default::default();
            if !rerail_join_classes::classes::run(&parts, &counts, &emit) {
                unreachable!("a planned chain's class is built");
            }
            for i in 0..nsteps {
                let c = counts[i].get();
                walk_counts[i][1] += c;
                if i + 1 < nsteps {
                    walk_counts[i + 1][0] += c;
                }
                work += c;
            }
            at += w;
            if sink.out.borrow().error.is_some() {
                stop = true;
                break;
            }
            if work > budget && at < n {
                stop = true;
                left = Some(if listed { ids[at as usize..].to_vec() } else { (lo + at..lo + n).collect() });
                break;
            }
        }
        if each.is_none() || stop {
            break;
        }
    }
    drop(parts);
    match counts_into {
        Some(c) => *c = walk_counts,
        None => {
            for (c, w) in j.counts.iter().zip(&walk_counts) {
                c[0].add(w[0]);
                c[1].add(w[1]);
            }
        }
    }
    if budget != u64::MAX {
        let left = left.map(|l| Some(Rows0::left(of, &l)));
        let done = match &left {
            Some(Some(l)) => total - l.n.min(total),
            _ => total,
        };
        if let Some(l) = limited {
            l.spent = Some(Spent { work, left, done, led: true });
        }
    }
    let out = sink.out.into_inner();
    if let Some(t) = t0 {
        use crate::code_rule_dsl::prof::count_named_args as c;
        c(format_args!("setfix.class: calls"), 1);
        c(format_args!("setfix.class: us"), t.elapsed().as_micros() as usize);
        c(format_args!("setfix.class: steps entered"), work as usize);
        c(format_args!("setfix.class: head rows"), out.n as usize);
    }
    match out.error {
        Some(e) => Err(e),
        None => Ok(out.n),
    }
}

/// A step's relation as the walk reads it, with its rows (`candidates_of`'s, the first step's range).
fn candidates_of_src<'a>(j: &'a JoinRule, src: &'a Src, store: &'a Store) -> (Rows<'a>, Cands<'a>) {
    match src {
        Src::In(rel, _) => {
            let rel = j.bound(rel);
            (Rows::In(rel), Cands::Range(0, rel.len() as u32))
        }
        Src::Delta(r) => {
            let rel = &store.rels[*r];
            (Rows::Comp(rel), Cands::Range(rel.lo as u32, rel.hi as u32))
        }
        Src::Full(r) | Src::FullMulti(r, _) => {
            let rel = &store.rels[*r];
            (Rows::Comp(rel), Cands::Range(0, rel.n as u32))
        }
    }
}

/// `check`: the class into rows of its own, then the walk as it is: their head rows (as sets, past the relation's
/// own), their counts and their rows made must agree.
#[allow(clippy::too_many_arguments)]
fn check(j: &JoinRule, plan: &Plan, head: usize, store: &Store, syms: &mut Interner, fresh: &mut [Fresh], preset: &[(usize, i64)], collect: &mut Option<&mut Vector<i64>>) -> Ran {
    let mut mine: Vec<Fresh> = fresh.iter().map(|f| if f.spans.is_empty() && f.placed.is_empty() && f.map.is_none() { f.clone() } else { Fresh::default() }).collect();
    let emitted0 = fresh.get(head).map_or(0, |f| f.emitted);
    for f in &mut mine {
        f.emitted = 0;
    }
    let mut rows: Vector<i64> = Vector::new();
    let mut counts = Vec::new();
    let ran = run_class(j, plan, head, store, syms, &mut mine, preset, collect.is_some().then_some(&mut rows), &mut None, None, &mut None, Some(&mut counts));
    let Ok(n) = ran else { return None };
    // The walk, with counts of its own: the join's before it, taken back after.
    let before: Vec<[u64; 2]> = j.counts.iter().map(|c| [c[0].get(), c[1].get()]).collect();
    let had = fresh.get(head).map(rows_of).unwrap_or_default();
    let from = collect.as_ref().map_or(0, |c| c.len());
    WALK_ONLY.with(|w| w.set(true));
    let walked = run_join_in_each_unframed(j, head, store, syms, fresh, preset, collect.as_deref_mut(), None, None, None);
    WALK_ONLY.with(|w| w.set(false));
    let after: Vec<[u64; 2]> = j.counts.iter().map(|c| [c[0].get(), c[1].get()]).collect();
    let wc: Vec<[u64; 2]> = after.iter().zip(&before).map(|(a, b)| [a[0] - b[0], a[1] - b[1]]).collect();
    let Ok(wn) = walked else { return Some(walked) };
    let name = store.rels.get(head).map_or("-", |r| r.table.as_str());
    let shape = shape_key(j);
    assert_eq!(n, wn, "setfix class {} of {name} ({shape}): head rows made", plan.names().join(","));
    assert_eq!(counts, wc, "setfix class {} of {name} ({shape}): counts", plan.names().join(","));
    let k = j.out.len().max(1);
    let set = |v: &[i64]| -> std::collections::BTreeSet<Vec<i64>> { v.chunks(k).map(<[i64]>::to_vec).collect() };
    match collect {
        Some(c) => {
            let walk: Vec<Vec<i64>> = c[from..].chunks(k).map(<[i64]>::to_vec).collect();
            let class: Vec<Vec<i64>> = rows.chunks(k).map(<[i64]>::to_vec).collect();
            assert_eq!(class, walk, "setfix class {} of {name} ({shape}): rows collected", plan.names().join(","));
        }
        None => {
            let rel = &store.rels[head];
            let held = |r: &Vec<i64>| rel.contains(r);
            let mut class = set(&rows_of(&mine[head]));
            class.extend(set(&had));
            class.retain(|r| !held(r));
            let mut walk = set(&rows_of(&fresh[head]));
            walk.retain(|r| !held(r));
            assert_eq!(class, walk, "setfix class {} of {name} ({shape}): head rows", plan.names().join(","));
            assert_eq!(mine[head].emitted, fresh[head].emitted - emitted0, "setfix class {} of {name} ({shape}): rows emitted", plan.names().join(","));
        }
    }
    crate::code_rule_dsl::prof::count_named_args(format_args!("setfix.class checked: {}", plan.names().join(",")), 1);
    Some(Ok(wn))
}

/// A fresh set's rows, flat (a check's comparison).
fn rows_of(f: &Fresh) -> Vec<i64> {
    let Some(slots) = f.slots() else { return Vec::new() };
    let k = slots.room.k();
    f.live_from(0).into_iter().flat_map(|q| slots.row(q, k).to_vec()).collect()
}
