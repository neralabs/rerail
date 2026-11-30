//! Setfix's site for join classes (the design "Drop-in Join Classes", step 2): a join rule whose shape has a class
//! runs that class over setfix's own data in place of its walk (`run_join_in_each_unframed`). Its rows are read
//! where the store holds them: a relation's segments, a delta's `lo..hi`, its dead rows skipped. Its probes go
//! through the relation's own orders (`Index::find_at`, each run searched from where the last key ended). Its head
//! rows are offered to the head's fresh rows as the walk's `emit_head` offers them, under the same width cap.
//!
//! The class is chosen once a rule (`JoinRule::class`), from its steps: a rule of another shape walks.

use std::cell::{Cell, RefCell};

use rerail_join_classes::class::{Part, SLOTS};
use rerail_join_classes::view::{ViewSetup, WKey, WitnessSetup};
use rerail_join_classes::parts::{AggSetup, At, EmitSetup, FilterSetup, MapSetup, ProbeSetup, Probed, RelRows, STEPS_MOST, ScanSetup, Sink, Site, Val};
use rerail_join_classes::rowprog::{Bind, Read, RowProg, Src as Col};
use rerail_join_classes::{CHUNK, Chunk};

use super::*;
use crate::code_rule_dsl::facts::rows::Rows as FactRows;

/// Setfix's walk's site: a relation's rows as the store holds them (`Scanned`), its orders (`Ordered`), and the
/// head's fresh rows (`Heads`).
pub(super) struct SetfixSite;

impl Site for SetfixSite {
    type Rows<'a> = Scanned<'a>;
    type Probed<'a> = Ordered<'a>;
    type Sink<'a> = Heads<'a>;
    type View<'a> = Viewed<'a>;
}

/// A view's rows as setfix reads them for a view's part (`ViewRead`): the walk's probe of them (`Ordered`), each
/// candidate checked against the keys (the probe's first columns) and the atom's tests, as the walk checks them.
pub(super) struct Viewed<'a> {
    probed: Ordered<'a>,
    nkeys: usize,
    /// A first step's range's ends (`Range`, after the keys), its constants.
    ends: Vec<i64>,
    /// The atom's tests, as places of the probe's columns.
    tests: Vec<(usize, usize)>,
    kv: RefCell<Vec<i64>>,
    spans: RefCell<Vec<(u16, u32, u32)>>,
    /// The candidates its probe gave (a profile's), each checked against the keys and tests.
    walked: Cell<u64>,
}

impl Viewed<'_> {
    fn rows(&self, kv: &[i64; 8], mut f: impl FnMut(u32) -> bool) {
        let mut buf = self.kv.borrow_mut();
        buf.resize((self.nkeys + self.ends.len()).max(1) * CHUNK, 0);
        for (q, &v) in kv[..self.nkeys].iter().chain(&self.ends).enumerate() {
            buf[q * CHUNK] = v;
        }
        let mut spans = self.spans.borrow_mut();
        spans.clear();
        if !self.probed.empty() {
            self.probed.spans(self.nkeys, &buf, 1, &mut spans);
        }
        for &(_, lo, hi) in spans.iter() {
            self.walked.set(self.walked.get() + u64::from(hi - lo));
            for id in lo..hi {
                let hit = (0..self.nkeys).all(|q| self.probed.at(id, q) == kv[q]) && self.tests.iter().all(|&(a, b)| self.probed.at(id, a) == self.probed.at(id, b));
                if hit && !f(id) {
                    return;
                }
            }
        }
    }
}

impl rerail_join_classes::view::ViewRead for Viewed<'_> {
    #[inline(always)]
    unsafe fn each(&self, kv: &[i64; 8], f: impl FnMut(u32) -> bool) {
        self.rows(kv, f);
    }
    #[inline(always)]
    unsafe fn scan(&self, kv: &[i64; 8], f: impl FnMut(u32) -> bool) {
        self.rows(kv, f);
    }
    #[inline(always)]
    unsafe fn get(&self, r: u32, col: u32) -> i64 {
        self.probed.data.get(r, col as usize)
    }
    #[inline(always)]
    unsafe fn exists(&self, kv: &[i64; 8]) -> bool {
        let mut found = false;
        self.rows(kv, |_| {
            found = true;
            false
        });
        found
    }
}

/// Where a relation's rows lie: its own rows (a component relation's, an input's), or a view's source, whose
/// places are the source's rows (a whole view's rows are its source's).
#[derive(Clone, Copy)]
enum Data<'a> {
    Rows(&'a FactRows),
    View(&'a View),
}

impl Data<'_> {
    /// Column `c` of the row at place `p`.
    #[inline(always)]
    fn get(self, p: u32, c: usize) -> i64 {
        match self {
            Data::Rows(r) => r.get(p, c),
            Data::View(v) => v.src.value(p as usize, v.cols[c]),
        }
    }
}

/// Which rows of a relation are dead, as its walk reads them (`cands::Rows::dead`).
#[derive(Clone, Copy)]
enum Dead<'a> {
    /// A component relation's: its dead bits, and its level cap (`Rel::dead`).
    Comp(&'a Rel),
    /// An input's dead bits.
    In(&'a [u64]),
    /// None dead (a view of no dead rows).
    None,
}

impl Dead<'_> {
    #[inline(always)]
    fn of(self, id: u32) -> bool {
        match self {
            Dead::Comp(r) => r.dead(id),
            Dead::In(d) => is_dead(d, id),
            Dead::None => false,
        }
    }
    /// Whether any row is dead (a relation of none reads no bit).
    fn any(self) -> bool {
        match self {
            Dead::Comp(r) => r.ndead > 0 || r.cap != u32::MAX,
            Dead::In(d) => d.iter().any(|&w| w != 0),
            Dead::None => false,
        }
    }
}

/// A source's rows where they lie (a relation's segments), as a scan reads them: its rows `lo..hi` (a delta's, or
/// all), or those of them a cut left (`ids`, in the order to read them). A run reads a window of them at a time
/// (`from..to`, places among them): all at once, or a chunk at a time under a budget.
pub(super) struct Scanned<'a> {
    data: Data<'a>,
    /// The relation's columns the scan reads, and a view's chunk of them read at once (its first place, then a
    /// column of `CHUNK` each): a view's source reads a row's columns together (`Source::for_rows_in`).
    cols: Vec<usize>,
    read: RefCell<(u32, Vec<i64>)>,
    lo: u32,
    hi: u32,
    ids: Option<Vec<u32>>,
    from: Cell<u32>,
    to: Cell<u32>,
    dead: Dead<'a>,
    some_dead: bool,
    /// A walk for each value's (`Drive::Each`): the binding's values, read as columns `BIND + k` (its slots bound
    /// by the scan, as the walk presets them).
    bind: Vec<i64>,
    /// A level's pairs (`level::Paired`): its places the pairs that pass, each a left row of `data` and a right row
    /// of `pairs.right` (columns `RIGHT + c`).
    pairs: Option<PairRows<'a>>,
}

/// A scan's columns past a relation's: a binding's values (`BIND + k`), and a pair's right row's (`RIGHT + c`).
const BIND: usize = 1 << 40;
const RIGHT: usize = 1 << 32;

/// A level's pairs as a scan reads them: each place's left and right rows.
struct PairRows<'a> {
    right: Data<'a>,
    lids: Vec<u32>,
    rids: Vec<u32>,
}

impl Scanned<'_> {
    /// Its rows to read.
    fn total(&self) -> u32 {
        if let Some(p) = &self.pairs {
            return p.lids.len() as u32;
        }
        self.ids.as_ref().map_or(self.hi - self.lo, |v| v.len() as u32)
    }
    /// The row at place `p`.
    #[inline(always)]
    fn id(&self, p: u32) -> u32 {
        match &self.ids {
            Some(v) => v[p as usize],
            None => self.lo + p,
        }
    }
    /// A view's rows from place `at` (up to a chunk, to the window's end), each of its columns, read where its source
    /// holds them: a whole view's range in one walk of its source (`for_rows_in`, as the walk's scan reads it); else
    /// a row at a time (`row_at`).
    fn read_view(&self, v: &View, at: u32, buf: &mut Vec<i64>) {
        let n = (self.to.get() - at).min(CHUNK as u32) as usize;
        let src: Vec<usize> = self.cols.iter().filter(|&&c| c < BIND).map(|&c| v.cols[c]).collect();
        buf.resize(self.cols.len() * CHUNK, 0);
        let row_of = |id: u32| v.ids().map_or(id, |ids| ids[id as usize]) as usize;
        if self.ids.is_none() && v.whole() {
            let first = (self.lo + at) as usize;
            v.src.for_rows_in(first..first + n, &src, &mut |row, got| {
                let k = row - first;
                for (i, &g) in got.iter().enumerate() {
                    buf[i * CHUNK + k] = g;
                }
                true
            });
        } else {
            let mut vals = vec![0i64; src.len()];
            for k in 0..n {
                v.src.row_at(row_of(self.id(at + k as u32)), &src, &mut vals);
                for (i, &g) in vals.iter().enumerate() {
                    buf[i * CHUNK + k] = g;
                }
            }
        }
    }
}

impl RelRows for Scanned<'_> {
    #[inline(always)]
    fn len(&self) -> usize {
        (self.to.get() - self.from.get()) as usize
    }
    #[inline(always)]
    fn read_range(&self, c: usize, from: u32, out: &mut [i64]) {
        let at = self.from.get() + from;
        if c >= BIND {
            out.fill(self.bind[c - BIND]);
            return;
        }
        if let Some(p) = &self.pairs {
            let (data, ids, c) = if c >= RIGHT { (p.right, &p.rids, c - RIGHT) } else { (self.data, &p.lids, c) };
            for (o, &id) in out.iter_mut().zip(&ids[at as usize..]) {
                *o = data.get(id, c);
            }
            return;
        }
        match (self.data, &self.ids) {
            (Data::Rows(r), None) => r.read_range(c, self.lo + at, out),
            (Data::Rows(r), Some(ids)) => {
                for (o, &id) in out.iter_mut().zip(&ids[at as usize..]) {
                    *o = r.get(id, c);
                }
            }
            (Data::View(v), _) => {
                let mut read = self.read.borrow_mut();
                let (first, buf) = &mut *read;
                if *first != at || buf.is_empty() {
                    self.read_view(v, at, buf);
                    *first = at;
                }
                let i = self.cols.iter().filter(|&&x| x < BIND).position(|&x| x == c).expect("a column the scan reads");
                out.copy_from_slice(&buf[i * CHUNK..i * CHUNK + out.len()]);
            }
        }
    }
    fn dead_word(&self, w: usize) -> u64 {
        if !self.some_dead {
            return 0;
        }
        let first = self.from.get() + 64 * w as u32;
        let end = self.to.get();
        let mut word = 0u64;
        for b in 0..64u32 {
            let p = first + b;
            if p >= end {
                break;
            }
            word |= u64::from(self.dead.of(self.id(p))) << b;
        }
        word
    }
}

/// A probe of a relation as the walk's probe reads it (`cands::candidates`): each key's candidate rows by the
/// relation's own index (`Form`), each candidate's keys checked by the probe (not `EXACT`), as the walk checks them;
/// dead rows are none. A place is a row id.
pub(super) struct Ordered<'a> {
    data: Data<'a>,
    k: usize,
    /// The relation's columns the probe reads (its keys', then its binds' and tests').
    cols: Vec<usize>,
    form: Form<'a>,
    dead: Dead<'a>,
    some_dead: bool,
    hints: RefCell<[u32; runs::HINTS]>,
    /// The range a later comparison sets on a column its order holds after the key's (`Ranged`, `Rel::probe_at`):
    /// each key's candidates narrowed to it (`Found::within`), as the walk's probe narrows them. A `Runs` form's alone.
    range: Option<Range>,
}

/// A probe's range (`Ranged`) as the class reads it: the column, and each end's place among the probe's `ends`
/// (`ProbeSetup::bounded`) with whether it is inclusive; a document's (`doc`) both ends from its one value.
#[derive(Clone, Copy)]
pub(super) struct Range {
    col: usize,
    lo: Option<(usize, bool)>,
    hi: Option<(usize, bool)>,
    doc: bool,
}

impl Range {
    /// The ends of row `j` of a chunk, its `nkeys` keys' values then the ends' in `kv`, as `Ranged::within` reads them.
    #[inline(always)]
    fn ends(&self, nkeys: usize, kv: &[i64], j: usize) -> (runs::End, runs::End) {
        let v = |e: usize| kv[(nkeys + e) * CHUNK + j];
        if self.doc {
            let d = v(0);
            return (Some((rerail_blocks::located::Located::of(d, 0).0, true)), Some((rerail_blocks::located::Located::of(d + 1, 0).0, false)));
        }
        (self.lo.map(|(e, eq)| (v(e), eq)), self.hi.map(|(e, eq)| (v(e), eq)))
    }
}

/// Where a probe finds a key's candidates.
enum Form<'a> {
    /// A sorted order (`Index`): each run's rows of the key's values in the order's leading columns (`perm`, each
    /// the key's place in the probe's keys), a delta's runs alone (`wave`); and rows no order holds yet (`pending`).
    Runs { order: &'a Index, perm: Vec<usize>, wave: Option<u32>, pending: Option<(u32, u32)> },
    /// Every row of a range: a probe by no index (a delta's, or all).
    All(u32, u32),
    /// An input's rows of its keyed column's value (`InRel::keyed_rows`), the key's `lead`th.
    Keyed(&'a InRel, usize),
    /// A hashed index in the rows' block relation (`Csr::block`): the key's bucket.
    Group(&'a rerail_blocks::relation::Relation, usize),
    /// A view's source's rows of the key by its index of the key's `lead`th column, those that pass the view's
    /// filters (`View::find_keyed_into`); the step checks every key.
    Source(&'a View, &'a [usize], usize, RefCell<Vector<u32>>),
    /// An input's rows of its one key column's value by its value-keyed index in the rows' block (`Csr::by_value`, the
    /// walk's read of a key no order, keyed column or block index finds): none where it has none.
    ByValue(&'a InRel, &'a Csr),
    /// No index and no rows.
    None,
}

impl Ordered<'_> {
    #[inline(always)]
    fn push_range(&self, j: u16, lo: u32, hi: u32, spans: &mut Vec<(u16, u32, u32)>) {
        if !self.some_dead {
            if lo < hi {
                spans.push((j, lo, hi));
            }
            return;
        }
        for id in lo..hi {
            if !self.dead.of(id) {
                spans.push((j, id, id + 1));
            }
        }
    }
    #[inline(always)]
    fn push_ids(&self, j: u16, ids: &[u32], spans: &mut Vec<(u16, u32, u32)>) {
        for &id in ids {
            if !(self.some_dead && self.dead.of(id)) {
                spans.push((j, id, id + 1));
            }
        }
    }
}

impl At for Ordered<'_> {
    #[inline(always)]
    fn at(&self, p: u32, c: usize) -> i64 {
        self.data.get(p, self.cols[c])
    }
}

impl Probed for Ordered<'_> {
    const EXACT: bool = false;
    fn empty(&self) -> bool {
        matches!(self.form, Form::None)
    }
    fn spans(&self, nkeys: usize, kv: &[i64], n: usize, spans: &mut Vec<(u16, u32, u32)>) {
        match &self.form {
            Form::Runs { order, perm, wave, pending } => {
                let mut hints = self.hints.borrow_mut();
                let mut key = [0i64; MAX_KEY];
                for j in 0..n {
                    for (t, &q) in perm.iter().enumerate() {
                        key[t] = kv[q * CHUNK + j];
                    }
                    let Data::Rows(data) = self.data else { unreachable!("an order of a relation's own rows") };
                    let mut found = order.find_at(data, self.k, &key[..perm.len()], *wave, &mut hints);
                    if let Some(r) = &self.range {
                        let (lo, hi) = r.ends(nkeys, kv, j);
                        found = found.within(data, self.k, r.col, lo, hi);
                    }
                    for part in found.parts() {
                        match part {
                            runs::Part::Rows(lo, hi) => self.push_range(j as u16, lo, hi, spans),
                            runs::Part::Ids(ids) => self.push_ids(j as u16, ids, spans),
                        }
                    }
                    if let Some((lo, hi)) = *pending {
                        self.push_range(j as u16, lo, hi, spans);
                    }
                }
            }
            &Form::All(lo, hi) => {
                for j in 0..n {
                    self.push_range(j as u16, lo, hi, spans);
                }
            }
            &Form::Keyed(rel, lead) => {
                for j in 0..n {
                    let r = rel.keyed_rows(kv[lead * CHUNK + j]);
                    self.push_range(j as u16, r.start, r.end, spans);
                }
            }
            &Form::Group(rel, i) => {
                for j in 0..n {
                    let h = (0..nkeys).fold(rerail_blocks::SEED, |h, q| rerail_blocks::mix(h, kv[q * CHUNK + j]));
                    self.push_ids(j as u16, rel.group(i, h), spans);
                }
            }
            Form::Source(v, cols, lead, buf) => {
                let mut buf = buf.borrow_mut();
                let mut key = [0i64; MAX_KEY];
                for j in 0..n {
                    for (q, k) in key[..nkeys].iter_mut().enumerate() {
                        *k = kv[q * CHUNK + j];
                    }
                    buf.clear();
                    v.find_keyed_into(cols, &key[..nkeys], *lead, &mut buf);
                    self.push_ids(j as u16, &buf, spans);
                }
            }
            &Form::ByValue(rel, ix) => {
                let mut hints = self.hints.borrow_mut();
                for j in 0..n {
                    if let Some(ids) = ix.by_value(rel, kv[j], &mut hints[0]) {
                        self.push_ids(j as u16, ids, spans);
                    }
                }
            }
            Form::None => {}
        }
    }
}

/// The head's rows, as the walk's `emit_head` makes them: its terms of each row's slots, each offered to the head's
/// fresh rows (counted in `emitted`), up to the run's width cap (decision 0462); or collected.
pub(super) struct Heads<'a> {
    st: RefCell<HeadState<'a>>,
}

struct HeadState<'a> {
    terms: Vec<Out>,
    fresh: &'a mut [Fresh],
    head: usize,
    rel: Option<&'a Rel>,
    cap: usize,
    n: u64,
    error: Option<Error>,
    row: Vec<i64>,
    collect: Option<&'a mut Vector<i64>>,
    /// The check's (`Mode::Check`): the rows made, kept here, none offered.
    aside: Option<Vec<i64>>,
}

/// A head term as the class reads it: a slot of its row, or a constant (a preset slot's too).
#[derive(Clone, Copy)]
enum Out {
    Slot(usize),
    Const(i64),
}

impl Sink for Heads<'_> {
    fn take<const S: usize>(&self, _slots: &[usize], c: &Chunk<S>) {
        let mut at = [0u16; CHUNK];
        let n = c.live_rows(&mut at);
        let st = &mut *self.st.borrow_mut();
        for &r in &at[..n] {
            if st.error.is_some() {
                return;
            }
            let r = r as usize & (CHUNK - 1);
            st.row.clear();
            for t in &st.terms {
                st.row.push(match *t {
                    Out::Slot(s) => c.cols[s][r],
                    Out::Const(v) => v,
                });
            }
            st.n += 1;
            if let Some(out) = &mut st.aside {
                out.extend_from_slice(&st.row);
                continue;
            }
            if let Some(out) = &mut st.collect {
                out.extend_from_slice(&st.row);
                continue;
            }
            let rel = st.rel.expect("a head relation where nothing collects");
            if st.fresh[st.head].n + rel.n >= st.cap {
                st.error = Some(super::super::width::too_wide(&rel.table, st.cap));
                return;
            }
            st.fresh[st.head].emitted += 1;
            st.fresh[st.head].offer(&st.row, rel);
        }
    }
}

/// How a step runs in its class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Scan,
    Probe,
    Anti,
    Semi,
    /// A run of filters over the bindings (`Lt`, `Eq`, `Ne`, `Doc`, `DocOf` that tests, `In`): one row program, as
    /// the device's `FILTER` stage runs them.
    Filter,
    /// A run of slots set (`Let`, `DocOf` that binds): one map, as the device's.
    Map,
    /// A step that does nothing (`Unused`): every row passed on, as the device's.
    Pass,
    /// An aggregate (`Scalar`: a count, a least or a most) of each binding's matches, bound or tested.
    Agg,
    /// An atom over a view the device reads in place (`setfix::device_read`), or a first one keyed by constants alone
    /// (`class::first_by_consts`): the device's view parts, read by setfix's probe (`Viewed`).
    ViewScan,
    ViewJoin,
    ViewSemi,
    ViewAnti,
    /// The rest of the steps past the tail as one witness per binding (`device::witness_stage`, decision 0277): an
    /// atom over an input that binds, then its probes (`witness_at`).
    Witness,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Scan => "Scan",
            Kind::Probe => "Probe",
            Kind::Anti => "Anti",
            Kind::Semi => "Semi",
            Kind::Filter => "Filter",
            Kind::Map => "Map",
            Kind::Pass => "Pass",
            Kind::Agg => "Agg",
            Kind::ViewScan => "ViewScan",
            Kind::ViewJoin => "ViewJoin",
            Kind::ViewSemi => "ViewSemi",
            Kind::ViewAnti => "ViewAnti",
            Kind::Witness => "Witness",
        }
    }
}

/// A rule's class, chosen from its steps once (`plan`): each step's part, and the slots bound before it. A walk
/// that offers its rows takes one witness past the tail (`cut`: its last step a semi-join there); one that collects
/// takes every row (`all`). Either is `None` where its chain of parts is not built.
pub(super) struct Plan {
    cut: Option<Vec<Kind>>,
    all: Option<Vec<Kind>>,
    /// The forms of a walk from a level's pairs (`level::Paired`): the pairs a scan in place of the first two steps.
    pcut: Option<Vec<Kind>>,
    pall: Option<Vec<Kind>>,
    /// Each part's: the slots bound before it, its steps (the first, how many), and its fused row program (an
    /// atom's, `JoinRule::device_fused_at`; a filter's).
    before: Vec<Vec<usize>>,
    steps: Vec<(usize, usize)>,
    fused: Vec<Option<rowcode::Fused>>,
}

/// The slots `step` binds.
fn binds_of(step: &Step) -> Vec<usize> {
    match step {
        Step::Atom { binds, .. } => binds.iter().map(|&(_, s)| s).collect(),
        Step::Let { a, .. } => vec![*a],
        Step::DocOf { out, bind: true, .. } | Step::Func { out, bind: true, .. } | Step::Scalar { out, bind: true, .. } => vec![*out],
        _ => Vec::new(),
    }
}

/// A record's most columns, parameters, binds and outputs, and operations (`metal_join::Stage`'s, which a part's
/// row program is read from: `rerail_join_classes::class::row_prog`).
const RECORD_MOST: usize = 16;
const RECORD_OPS: usize = 64;

/// Fused program `f` as a part's row program, into `prog`, as the device's record holds it (its `program` and
/// `binds`) and the class reads it back (`row_prog`): its columns read by `col` (an atom's row's column, or a
/// binding's slot), its parameters by `par`. `filter`: a filter's, whose binds of a slot to itself are left out. Why
/// none: a program larger than a record holds, an operation none holds, or a parameter `par` cannot read.
fn record_prog(f: &rowcode::Fused, col: &mut dyn FnMut(usize) -> Col, par: &mut dyn FnMut(Key) -> Result<Col, &'static str>, filter: bool, prog: &mut RowProg) -> Result<(), &'static str> {
    use rerail_compiler::block::{BlockOp, CmpOp, Rhs};
    let (ops, outputs) = (f.program.ops(), f.program.outputs());
    if f.columns.len() > RECORD_MOST || f.params.len() > RECORD_MOST || ops.len() > RECORD_OPS || outputs.len() > RECORD_MOST || f.steps > RECORD_MOST || f.binds.len() > RECORD_MOST {
        return Err("a row program larger than a record holds");
    }
    let cols = f.columns.iter().map(|w| match *w {
        rowcode::Word::Col(c) => Ok(Read { src: col(c), doc: false }),
        rowcode::Word::Doc(c) => Ok(Read { src: col(c), doc: true }),
        _ => Err("a fused test of an input"),
    }).collect::<Result<Vec<Read>, &'static str>>()?;
    let pars = f.params.iter().map(|p| Ok(Read { src: par(p.key)?, doc: p.doc })).collect::<Result<Vec<Read>, &'static str>>()?;
    prog.ops = ops.iter().map(|op| Ok(match *op {
        BlockOp::Cmp { col, op, rhs, width } => {
            let b = match rhs { Rhs::Col(c) => u32::from(c), Rhs::Param(p) => 0x8000_0000 | u32::from(p) };
            let o = match op { CmpOp::Eq => 0, CmpOp::Ne => 1, CmpOp::Lt => 2, CmpOp::Le => 3 };
            [0, u32::from(col), b, o | (u32::from(width) << 8)]
        }
        BlockOp::Const(0) => [1, 0, 0, 0],
        BlockOp::Const(u64::MAX) => [1, 1, 0, 0],
        BlockOp::Not(a) => [2, u32::from(a), 0, 0],
        BlockOp::And(a, b) => [3, u32::from(a), u32::from(b), 0],
        BlockOp::Or(a, b) => [4, u32::from(a), u32::from(b), 0],
        BlockOp::Xor(a, b) => [5, u32::from(a), u32::from(b), 0],
        BlockOp::AndNot(a, b) => [6, u32::from(a), u32::from(b), 0],
        _ => return Err("a row program's operation no record holds"),
    })).collect::<Result<Vec<[u32; 4]>, &'static str>>()?;
    prog.last = Some(u32::from(outputs[f.last]));
    prog.passed = f.passed.iter().map(|q| q.map(|k| u32::from(outputs[k]))).collect();
    for &(slot, b) in &f.binds {
        let read = match b {
            rowcode::Bind::Column(k) if filter && f.columns[k] == rowcode::Word::Col(slot) => continue,
            rowcode::Bind::Column(k) => cols[k],
            rowcode::Bind::Param(k) => pars[k],
        };
        prog.binds.push((Bind::Read(read), slot));
    }
    prog.cols = cols;
    prog.pars = pars;
    Ok(())
}

/// The class of `j`, where its shape has one: every step an atom of a component relation or of an input held as
/// rows (no view) probed by its order; its first a positive scan with no key; past the tail (`tail`) one witness, as
/// the walk's `cut_from` takes (`chain`: the device's `Witness`, or parts that make at most a row a binding, a last
/// step that binds a semi-join); its head slots and constants; and the chain of
/// parts built (`classes::BUILT`). `None`: it walks.
pub(super) fn plan(j: &JoinRule) -> Result<Plan, &'static str> {
    let Chain { kinds, cut, before, steps: spans, fused } = chain(j)?;
    let steps = &j.steps;
    let built = |kinds: Vec<Kind>| {
        let names: Vec<&str> = kinds.iter().map(|k| k.name()).collect();
        let built = rerail_join_classes::class::built(&names);
        if !built && crate::code_rule_dsl::prof::on() {
            crate::code_rule_dsl::prof::count_named_args(format_args!("setfix class: chain not built: {}", names.join(",")), 1);
        }
        built.then_some(kinds)
    };
    // From a level's pairs, the walk's first two steps' (each an input's rows, no view, each its own part): a scan of
    // the pairs (the second's fused steps its program's), and the parts after them.
    let pairs = steps.len() >= 2 && spans.len() >= 2 && spans[0] == (0, 1) && spans[1].0 == 1 && match (&steps[0], &steps[1]) {
        (Step::Atom { src: Src::In(r0, _), neg: false, .. }, Step::Atom { src: Src::In(r1, _), neg: false, .. }) => j.bound(r0).view.is_none() && j.bound(r1).view.is_none(),
        _ => false,
    };
    let paired = |k: &[Kind]| pairs.then(|| [&[Kind::Scan][..], &k[2..]].concat()).and_then(built);
    let (pcut, pall) = (cut.as_deref().and_then(paired), kinds.as_deref().and_then(paired));
    let (cut, all) = (cut.and_then(built), kinds.and_then(built));
    if cut.is_none() && all.is_none() && pcut.is_none() && pall.is_none() {
        return Err("no class of its parts built");
    }
    Ok(Plan { cut, all, pcut, pall, before, steps: spans, fused })
}

/// A rule's chain of parts (`chain`): each part's kind (every step's, `kinds`; an offering walk's, `cut`), the slots
/// bound before it, its steps (the first, how many), and its fused row program.
struct Chain {
    /// None where a step past a witness has no part (the offering walk's witness takes them).
    kinds: Option<Vec<Kind>>,
    cut: Option<Vec<Kind>>,
    before: Vec<Vec<usize>>,
    steps: Vec<(usize, usize)>,
    fused: Vec<Option<rowcode::Fused>>,
}

/// The parts of `j`'s steps, built or not, as the device's plan of them stages them (the shape's one form): an atom
/// with the filters after it fused (`JoinRule::device_fused_at`), a run of filters one, a run of slots set one. Every
/// step's (`kinds`; none where a step past a witness has no part), and an offering walk's past its tail (`cut`: one
/// witness, the device's where it stages one, else parts that make at most a row a binding, a last step that binds a
/// semi-join; none where an atom that binds lies past it, not last). Why it has none: a step no part is of.
fn chain(j: &JoinRule) -> Result<Chain, &'static str> {
    let steps = &j.steps;
    if steps.is_empty() || j.nslots > SLOTS || steps.len() + 1 > STEPS_MOST {
        return Err("its size");
    }
    if j.out.iter().any(|t| matches!(t, Term::Cat(..))) {
        return Err("a joined head");
    }
    let cut = tail(j);
    let (mut kinds, mut before, mut spans, mut fuseds) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut bound: Vec<usize> = Vec::new();
    // Where the steps past the tail are one witness, as the device stages them: its part's place, and its step.
    let mut witness: Option<(usize, usize)> = None;
    let mut whole = true;
    let mut i = 0;
    while i < steps.len() {
        if witness.is_none() && i > 0 && witness_at(j, i, &bound) {
            witness = Some((kinds.len(), i));
        }
        before.push(bound.clone());
        let (kind, span, fused) = match part_at(j, i, &bound) {
            Ok(p) => p,
            // The walk that offers its rows runs the witness; one that collects walks.
            Err(_) if witness.is_some() => {
                whole = false;
                break;
            }
            Err(e) => return Err(e),
        };
        for s in &steps[i..i + span] {
            bound.extend(binds_of(s));
        }
        kinds.push(kind);
        spans.push((i, span));
        fuseds.push(fused);
        i += span;
    }
    let c = if let Some((p, w)) = witness {
        // Its part's slots bound before it, its first step (the rest its probes), no program.
        let cut = [&kinds[..p], &[Kind::Witness][..]].concat();
        if !whole {
            before.truncate(p + 1);
            spans.truncate(p);
            fuseds.truncate(p);
            spans.push((w, 1));
            fuseds.push(None);
        }
        Chain { kinds: whole.then_some(kinds), cut: Some(cut), before, steps: spans, fused: fuseds }
    } else {
        // Past the tail one witness: its parts each make at most one row a binding (a filter, a map, a semi- or
        // anti-join, an aggregate), so the walk's first row made ends nothing they would make; a last step there that
        // binds its own part, a semi-join. A part past it that makes more (an atom that binds, not last), walks.
        let mut k = kinds.clone();
        let mut one = true;
        for (p, &(i, span)) in spans.iter().enumerate().filter(|&(_, &(i, _))| i >= cut) {
            match k[p] {
                Kind::Probe | Kind::ViewJoin if span == 1 && i + 1 == steps.len() && i > 0 => {
                    k[p] = if k[p] == Kind::Probe { Kind::Semi } else { Kind::ViewSemi };
                }
                Kind::Scan | Kind::Probe | Kind::ViewScan | Kind::ViewJoin => one = false,
                _ => {}
            }
        }
        let cut = one.then_some(k);
        Chain { kinds: Some(kinds), cut, before, steps: spans, fused: fuseds }
    };
    Ok(c)
}

/// Whether `j`'s steps from `i` are one witness as the device stages them (`device::witness_stage`, decision 0277),
/// `bound` the slots bound before `i`: past the tail (`tail`), an atom over an input that binds slots, then at most
/// `WITNESS_PROBES` atoms (or negated atoms) over inputs, keyed by slots bound before `i`, constants or the first
/// atom's columns; none with a fused program, each within a stage's keys and tests, each read where the device reads
/// it (`device_readable`).
fn witness_at(j: &JoinRule, i: usize, bound: &[usize]) -> bool {
    if i < tail(j) {
        return false;
    }
    let Step::Atom { src: Src::In(rel, ix), neg: false, keys, binds, tests } = &j.steps[i] else { return false };
    let rest = &j.steps[i + 1..];
    if binds.is_empty() || j.device_fused_at(i).is_some() || rest.len() > super::WITNESS_PROBES || keys.len() > super::STAGE_KEYS || tests.len() > super::STAGE_TESTS {
        return false;
    }
    if super::device_readable(j.src_in(rel, ix).0, keys.len()).is_err() {
        return false;
    }
    rest.iter().enumerate().all(|(m, st)| {
        let Step::Atom { src: Src::In(r, rx), keys: bk, tests: bt, .. } = st else { return false };
        j.device_fused_at(i + 1 + m).is_none()
            && bk.len() <= super::STAGE_KEYS
            && bt.len() <= super::STAGE_TESTS
            && super::device_readable(j.src_in(r, rx).0, bk.len()).is_ok()
            && bk.iter().all(|&(_, k)| match k {
                Key::Slot(x) => bound.contains(&x) || binds.iter().any(|&(_, b)| b == x),
                Key::Const(_) => true,
            })
    })
}

/// A witness's reader of an atom's rows (`Kind::Witness`): setfix's probe of `src` by `keys`, checked against them
/// and the atom's `tests` (`Viewed`); a row's columns read by the relation's.
fn witness_reader<'a>(j: &'a JoinRule, store: &'a Store, src: &'a Src, keys: &[(usize, Key)], tests: &[(usize, usize)]) -> Viewed<'a> {
    let (cols, mut prog) = prog_of(keys, &[], tests);
    let kcols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
    let tests = std::mem::take(&mut prog.tests);
    Viewed { probed: ordered(j, store, src, &kcols, cols, None), nkeys: keys.len(), ends: Vec::new(), tests, kv: RefCell::new(Vec::new()), spans: RefCell::new(Vec::new()), walked: Cell::new(0) }
}

/// Step `i`'s part, `bound` the slots bound before it: its kind, how many steps it spans, and its fused program.
/// Why none: a step no part is of.
fn part_at(j: &JoinRule, i: usize, bound: &[usize]) -> Result<(Kind, usize, Option<rowcode::Fused>), &'static str> {
    let steps = &j.steps;
    let step = &steps[i];
    // A fused program's fit to a record, its reads aside.
    let fits = |f: &rowcode::Fused, filter: bool| record_prog(f, &mut |x| Col::Col(x), &mut |_| Ok(Col::Const(0)), filter, &mut RowProg::default());
    Ok(match step {
            Step::Scalar { src, keys, col, kind, out, bind, bound: None, .. } if i > 0 => {
                // A sum may pass 64 bits (the walk's pending sum), and a least or most joined back at its extreme
                // reads its rows there (`back_at_extreme`): both walk.
                if !matches!(kind, ScalarKind::Count | ScalarKind::Min | ScalarKind::Max) || (*kind != ScalarKind::Count && col.is_none()) {
                    return Err("an aggregate other than a count, a least or a most");
                }
                if back_at_extreme(j, i) {
                    return Err("an aggregate joined back at its extreme");
                }
                if !*bind && !bound.contains(out) {
                    return Err("an aggregate's test of a slot no step binds");
                }
                probed_by(j, src, keys)?;
                (Kind::Agg, 1, None)
            }
            Step::Atom { src, neg, keys, binds, .. } => {
                probed_by(j, src, keys)?;
                // As the device reads it: a view in place (`device_read`), and a first join keyed by constants alone,
                // are its view parts' (`DeviceRead::viewed`, `first_by_consts`).
                let kcols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
                let viewed = match src {
                    Src::In(rel, ix) => super::device_read(j.src_in(rel, ix).0, &kcols, true, super::STAGE_KEYS).viewed(),
                    _ => false,
                };
                let consts = keys.iter().all(|&(_, k)| matches!(k, Key::Const(_)));
                let kind = match (i, *neg) {
                    (0, false) if !binds.is_empty() && consts && (viewed || !keys.is_empty()) => Kind::ViewScan,
                    // A first step's key is the walk's preset slots' or constants: its rows found by the probe
                    // (`run_into`).
                    (0, false) => Kind::Scan,
                    (0, true) => return Err("a negated first step"),
                    (_, true) if viewed => Kind::ViewAnti,
                    (_, true) => Kind::Anti,
                    // An atom that binds nothing is a test: the rest runs once if a row matches (the walk's `exists`).
                    _ if binds.is_empty() && viewed => Kind::ViewSemi,
                    _ if binds.is_empty() => Kind::Semi,
                    _ if viewed => Kind::ViewJoin,
                    _ => Kind::Probe,
                };
                let fused = match kind {
                    Kind::Scan | Kind::Probe | Kind::ViewScan | Kind::ViewJoin => j.device_fused_at(i).map(std::borrow::Cow::into_owned),
                    _ => None,
                };
                if let Some(f) = &fused {
                    fits(f, false)?;
                }
                (kind, 1 + fused.as_ref().map_or(0, |f| f.steps), fused)
            }
            Step::Lt { .. } | Step::Eq { .. } | Step::Ne { .. } | Step::Doc { .. } | Step::DocOf { bind: false, .. } | Step::In { .. } if i > 0 => {
                // The filters over the bindings, every slot bound so far a column of its own (the device's).
                let mut slots = bound.to_vec();
                slots.sort_unstable();
                slots.dedup();
                let slots: Vec<(usize, usize)> = slots.into_iter().map(|s| (s, s)).collect();
                let f = rowcode::fused(&slots, &steps[i..], false, &[]).filter(|f| f.steps > 0).ok_or("a filter with no row program")?;
                fits(&f, true)?;
                (Kind::Filter, f.steps, Some(f))
            }
            Step::Func { args, bind: true, .. } if i > 0 && arith_of(step).is_some() => {
                if args.iter().any(|a| matches!(a, Key::Slot(x) if !bound.contains(x))) {
                    return Err("a function of an unbound slot");
                }
                (Kind::Filter, 1, None)
            }
            Step::Unused { .. } if i > 0 => (Kind::Pass, 1, None),
            Step::Let { .. } | Step::DocOf { bind: true, .. } if i > 0 => {
                // Consecutive binds of slots: one map, as many as a record binds.
                let n = steps[i..].iter().take(RECORD_MOST).take_while(|s| matches!(s, Step::Let { .. } | Step::DocOf { bind: true, .. })).count();
                (Kind::Map, n, None)
            }
            _ => return Err(unparted(step)),
        })
}

/// Step `step`'s integer arithmetic, where it is one the device's filter computes (`caps::device_fn`'s): its
/// operation (`RowProg::arith`'s), as the walk's `strings::functions` computes it (none: its row dropped).
fn arith_of(step: &Step) -> Option<u32> {
    use crate::code_rule_dsl::logic::device::caps::{self, Arith, DeviceFn};
    use crate::code_rule_dsl::logic::strings::functions::Kind as Of;
    let Step::Func { name, kinds, args, bind: true, .. } = step else { return None };
    let Some(DeviceFn::Arith(op)) = caps::device_fn(name) else { return None };
    if args.len() != 2 || !kinds.iter().all(|k| *k == Of::Number) {
        return None;
    }
    Some(match op {
        Arith::Add => 0,
        Arith::Sub => 1,
        Arith::Mul => 2,
        Arith::Div => 3,
        Arith::Mod => 4,
        Arith::Max => 5,
        Arith::Min => 6,
    })
}

/// Why a part cannot probe `src` by `keys` as the walk does (`ordered`).
fn probed_by(j: &JoinRule, src: &Src, keys: &[(usize, Key)]) -> Result<(), &'static str> {
    match src {
        Src::Delta(_) | Src::Full(_) => Ok(()),
        Src::In(rel, ix) => {
            let (rel, ix) = j.src_in(rel, ix);
            if rel.view.is_some() && rel.ndead > 0 {
                return Err("a view with dead rows");
            }
            if rel.view.is_none() && !keys.is_empty() && ix.ordered.is_none() && ix.chain.is_none() && !ix.keyed && ix.block.is_none() && !(keys.len() == 1 && ix.by_value_kind()) && rel.len() > 0 {
                return Err("an input's probe by another index");
            }
            Ok(())
        }
        Src::FullMulti(..) => Err("a probe by several orders"),
    }
}

/// Why no part is of `step`.
fn unparted(step: &Step) -> &'static str {
    match step {
        Step::Unused { .. } => "an unused step",
        Step::Atom { .. } => "an atom",
        Step::Cat { .. } => "a cat",
        Step::Split { .. } => "a split",
        Step::Scalar { .. } => "an aggregate",
        Step::Func { .. } => "a function",
        Step::Test { .. } => "a text test",
        Step::StrJoin { .. } => "a string join",
        Step::In { set, .. } if set.len() > 64 => "a set test of more than 64",
        Step::Eq { .. } | Step::Ne { .. } | Step::Lt { .. } | Step::Doc { .. } | Step::DocOf { .. } | Step::In { .. } | Step::Let { .. } => "a first step not an atom",
    }
}

/// The parts of `j`'s class as its walk offers its rows (`chain`'s `cut`), built or not: the name it maps its shape
/// to, the one the device's plan of `j` maps to (the shape-mapping test). Why none: a step no part is of, or steps
/// past its tail.
pub fn shape_parts(j: &JoinRule) -> Result<Vec<&'static str>, &'static str> {
    let Chain { cut, .. } = chain(j)?;
    Ok(cut.ok_or("an atom past its tail that binds, not its last step")?.iter().map(|k| k.name()).collect())
}

impl Plan {
    /// Its parts for a walk that collects (`collect`) or offers.
    fn kinds(&self, collect: bool) -> Option<&[Kind]> {
        if collect { self.all.as_deref() } else { self.cut.as_deref() }
    }
    /// Its parts from a level's pairs, for a walk that collects (`collect`) or offers.
    fn paired_kinds(&self, collect: bool) -> Option<&[Kind]> {
        if collect { self.pall.as_deref() } else { self.pcut.as_deref() }
    }
}

/// The columns an atom's part reads (its keys', then its binds', then its tests'), and its row program over them:
/// its tests, and its binds into their slots.
fn prog_of(keys: &[(usize, Key)], binds: &[(usize, usize)], tests: &[(usize, usize)]) -> (Vec<usize>, RowProg) {
    let mut cols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
    let place = |c: usize, cols: &mut Vec<usize>| match cols.iter().position(|&x| x == c) {
        Some(p) => p,
        None => {
            cols.push(c);
            cols.len() - 1
        }
    };
    let mut prog = RowProg::default();
    for &(c, s) in binds {
        let p = place(c, &mut cols);
        prog.binds.push((Bind::Read(Read { src: Col::Col(p), doc: false }), s));
    }
    for &(a, b) in tests {
        let (pa, pb) = (place(a, &mut cols), place(b, &mut cols));
        prog.tests.push((pa, pb));
    }
    (cols, prog)
}

/// An atom's part's fused program (`record_prog`) into its columns `cols` and program `prog` (`prog_of`'s, with no
/// binds: the program's are the atom's too): a column of its row `c` the part's column `at(c)`; a parameter the
/// walk's preset value (`val`), a slot its own row binds where the part is a scan (`scanned`: the row's column; a
/// scan's program reads no slot), or else its binding's slot.
fn fuse_into(cols: &mut Vec<usize>, prog: &mut RowProg, f: &rowcode::Fused, at: &dyn Fn(usize) -> usize, val: &dyn Fn(Key) -> Val, scanned: Option<&dyn Fn(usize) -> Option<usize>>) {
    let cols = RefCell::new(cols);
    let place = |c: usize| {
        let cols = &mut **cols.borrow_mut();
        Col::Col(cols.iter().position(|&x| x == c).unwrap_or_else(|| {
            cols.push(c);
            cols.len() - 1
        }))
    };
    let made = record_prog(f, &mut |c| place(at(c)), &mut |k| Ok(match (val(k), scanned) {
        (Val::Const(v), _) => Col::Const(v),
        (Val::Slot(s), Some(row)) => place(row(s).expect("a scan's parameter preset or its row's")),
        (Val::Slot(s), None) => Col::Slot(s),
    }), false, prog);
    made.expect("a planned part's program fits its record (`chain`)");
}

/// What a run of a rule's class reads of the walk's arguments.
pub(super) struct Args<'a, 'c> {
    pub j: &'a JoinRule,
    pub head: usize,
    pub store: &'a Store,
    pub fresh: &'a mut [Fresh],
    pub preset: &'a [(usize, i64)],
    pub collect: Option<&'c mut Vector<i64>>,
    /// A level's pairs of the first two steps (`level::Paired`): the class's source in their place.
    pub paired: Option<&'a level::Paired>,
}

/// How a class runs over its bindings, the walk's entry forms: once; for each value `next` gives (`each`: their
/// slots, `next` handed the rows of the value before, as the walk hands them); or over the values a walk took
/// (the check's: their slots, the values a binding at a time, how many).
pub(super) enum Drive<'d> {
    Once,
    Each(&'d [usize], &'d mut dyn FnMut(&mut Vector<i64>, &mut [i64]) -> bool),
    Bindings(&'d [usize], &'d [i64], u64),
}

/// Whether the class of `plan` runs where the walk would: its form for the walk's (a collecting walk's or not),
/// from a level's pairs (`paired`) or not, run once with no budget (`once`) or not. A view's scan first takes its rows
/// whole: it runs once (no binding's slots, no chunk a budget cuts at).
pub(super) fn fits(plan: &Plan, collect: bool, paired: bool, once: bool) -> bool {
    let kinds = if paired { plan.paired_kinds(collect) } else { plan.kinds(collect) };
    kinds.is_some_and(|k| once || k[0] != Kind::ViewScan)
}

/// The rows source `src` reads, a delta's or all, with their dead rows.
fn rows_of<'a>(j: &'a JoinRule, store: &'a Store, src: &'a Src) -> (Data<'a>, usize, u32, u32, Dead<'a>, Option<u32>, Option<&'a Rel>) {
    match src {
        Src::Delta(r) => {
            let rel = &store.rels[*r];
            (Data::Rows(&rel.data), rel.k, rel.lo as u32, rel.hi as u32, Dead::Comp(rel), Some(rel.wave), Some(rel))
        }
        Src::Full(r) => {
            let rel = &store.rels[*r];
            (Data::Rows(&rel.data), rel.k, 0, rel.n as u32, Dead::Comp(rel), None, Some(rel))
        }
        Src::In(rel, _) => {
            let rel = j.bound(rel);
            match &rel.view {
                Some(v) => (Data::View(v), rel.k, 0, rel.len() as u32, Dead::None, None, None),
                None => (Data::Rows(&rel.rows), rel.k, 0, rel.len() as u32, Dead::In(&rel.dead), None, None),
            }
        }
        Src::FullMulti(..) => unreachable!("no class reads a relation by several orders"),
    }
}

/// The probe of step `src` by keys of the columns `kcols`, as the walk's probe takes them (`cands::candidates`):
/// a component relation's best order and the rows no order holds (`Rel::probe_at`); an input's order or chain
/// (`Csr::runs`), keyed column, or block index (`Csr::get`).
fn ordered<'a>(j: &'a JoinRule, store: &'a Store, src: &'a Src, kcols: &[usize], cols: Vec<usize>, range: Option<Range>) -> Ordered<'a> {
    let (data, k, lo, hi, dead, wave, comp) = rows_of(j, store, src);
    let some_dead = dead.any();
    let perm = |ix: &Index, m: usize| -> Vec<usize> { ix.cols[..m].iter().map(|c| kcols.iter().position(|x| x == c).expect("a key column")).collect() };
    let form = match (src, comp) {
        _ if kcols.is_empty() => Form::All(lo, hi),
        (Src::In(r, x), _) if let (rel, ix) = j.src_in(r, x) && let Some(v) = &rel.view => {
            match &ix.block {
                // A whole view's rows are its source's: an index of them in a block holds the source's rows.
                Some((ib, i)) if v.whole() => Form::Group(ib.relation(), *i),
                _ => Form::Source(v, &ix.cols, ix.lead, RefCell::new(Vector::new())),
            }
        }
        (Src::In(rel, ix), _) => {
            let (rel, ix) = j.src_in(rel, ix);
            if let Some(index) = ix.runs(rel) {
                let m = index.cols.iter().take_while(|c| ix.cols.contains(c)).count();
                Form::Runs { order: index, perm: perm(index, m), wave: None, pending: None }
            } else if ix.keyed {
                Form::Keyed(rel, ix.lead)
            } else if let Some((ib, i)) = &ix.block {
                Form::Group(ib.relation(), *i)
            } else if kcols.len() == 1 && ix.by_value_kind() {
                Form::ByValue(rel, ix)
            } else {
                Form::None
            }
        }
        (_, Some(rel)) => match best_order(&rel.idx, kcols) {
            Some((ix, m)) => {
                let pending = (wave.is_none() && rel.indexed < rel.n).then_some((rel.indexed as u32, rel.n as u32));
                Form::Runs { order: ix, perm: perm(ix, m), wave, pending }
            }
            None => Form::All(lo, hi),
        },
        _ => unreachable!("a component's source has its relation"),
    };
    // The range narrows a key's rows where the order holds its column after the key's: the walk's (`probe_at`).
    let range = range.filter(|r| match &form {
        Form::Runs { order, perm, .. } => perm.len() == kcols.len() && order.cols.get(perm.len()) == Some(&r.col),
        _ => false,
    });
    Ordered { data, k, cols, form, dead, some_dead, hints: RefCell::new([0; runs::HINTS]), range }
}

/// A profiled walk's step clock as a class's (`Clock`): a part's place is its first step's (`.1`, a place a part and
/// the sink's last: the head's).
struct Ticking(RefCell<Box<StepClock>>, Vec<usize>);

impl rerail_join_classes::parts::Clock for Ticking {
    #[inline(always)]
    fn to(&self, at: usize) -> usize {
        let was = self.0.borrow_mut().to(self.1[at.min(self.1.len() - 1)]);
        self.1.iter().position(|&s| s >= was).unwrap_or(self.1.len() - 1)
    }
}

/// What a class's run made: its rows (`n`), each step's bindings in and out as the walk counts them (`arrive_at`),
/// and the rows themselves where it kept them aside (the check's), each binding's ending at its place in `ends`.
pub(super) struct Made {
    pub n: u64,
    pub counts: Vec<[u64; 2]>,
    /// What it did (`class_work`): its lookups and rows, as the walk's work is the steps it entered.
    pub work: u64,
    pub aside: Option<Vec<i64>>,
    pub ends: Vec<usize>,
    /// Under a budget, what it spent and where it cut (`Spent`, as the walk hands it back).
    pub spent: Option<Spent>,
}

/// The rule's class run over the walk's arguments, as the walk runs (`run_join_in_each_unframed`): its head rows
/// offered (or collected), the join's counts added as the walk's are, and its rows made (`n`) or the walk's error.
pub(super) fn run(plan: &Plan, a: Args<'_, '_>, limit: Option<&Limit>, limited: Option<&mut Limited>, drive: Drive<'_>) -> Result<u64> {
    let (j, collecting) = (a.j, a.collect.is_some());
    let made = run_into(plan, a, collecting, false, limit, drive)?;
    j.class_runs.add(1);
    j.class_work.add(made.work);
    for (c, m) in j.counts.iter().zip(&made.counts) {
        c[0].add(m[0]);
        c[1].add(m[1]);
    }
    if let (Some(l), Some(spent)) = (limited, made.spent) {
        l.spent = Some(spent);
    }
    Ok(made.n)
}

/// The rule's class run aside (the check's), in the form of a walk that collects (`collecting`) or not: its rows
/// kept, none offered or collected, the join's counts untouched.
pub(super) fn run_aside(plan: &Plan, a: Args<'_, '_>, collecting: bool, only: Option<&Rows0>, drive: Drive<'_>) -> Result<Made> {
    let limit = only.map(|o| Limit { budget: u64::MAX, only: Some((0, o.clone())) });
    run_into(plan, a, collecting, true, limit.as_ref(), drive)
}

/// Whether the class runs under `limit`: its rows restricted, if at all, at its first step (a later step's rows
/// restricted walk).
pub(super) fn takes(limit: Option<&Limit>) -> bool {
    limit.is_none_or(|l| l.only.as_ref().is_none_or(|o| o.0 == 0))
}

/// A first step's key (`Drive`'s values, or constants: the walk's preset slots'), its rows found for each binding as
/// the walk's probe finds them (`ordered`), in its order: those holding the key, and of the rows a cut left (`only`).
struct First<'a, 'l> {
    probed: Ordered<'a>,
    key: Vec<Val>,
    ends: Vec<Val>,
    only: Option<&'l Rows0>,
    kv: RefCell<Vec<i64>>,
}

impl First<'_, '_> {
    fn ids(&self, ys: &[usize], vals: &[i64]) -> Vec<u32> {
        let v = |x: Val| match x {
            Val::Const(c) => c,
            Val::Slot(s) => vals[ys.iter().position(|&y| y == s).expect("a first step's key preset or a binding's")],
        };
        let key: Vec<i64> = self.key.iter().map(|&k| v(k)).collect();
        let kv = &mut *self.kv.borrow_mut();
        kv.resize((key.len() + self.ends.len()) * CHUNK, 0);
        for (q, x) in key.iter().copied().chain(self.ends.iter().map(|&e| v(e))).enumerate() {
            kv[q * CHUNK] = x;
        }
        let mut spans = Vec::new();
        if !self.probed.empty() {
            self.probed.spans(key.len(), kv, 1, &mut spans);
        }
        spans.iter().flat_map(|&(_, a, b)| a..b)
            .filter(|&id| key.iter().enumerate().all(|(q, &x)| self.probed.at(id, q) == x))
            .filter(|&id| self.only.is_none_or(|o| o.has(id)))
            .collect()
    }
}

/// A level's pairs as a scan (`PairRows`), in place of the first two steps, as the walk takes them
/// (`run_join_in_each_unframed`): each pair's right row checked by its step's keys and tests, its left row's
/// slots and the preset ones read, and not dead; each pair that passes a place, its left row's columns and its
/// right row's binding their steps' slots. Also the left rows the walk enters (`lefts`: a run of pairs a row).
fn pairs_scan<'a>(j: &'a JoinRule, p: &level::Paired, val: &dyn Fn(Key) -> Val, fused: Option<&rowcode::Fused>) -> (ScanSetup<'a, SetfixSite>, u64) {
    let (Step::Atom { src: Src::In(r0, _), binds: b0, .. }, Step::Atom { src: Src::In(r1, _), keys: k1, binds: b1, tests: t1, .. }) = (&j.steps[0], &j.steps[1]) else {
        unreachable!("a level's pairs are of two inputs' atoms")
    };
    let (l, r) = (j.bound(r0), j.bound(r1));
    let (left, right) = (&l.rows, &r.rows);
    let (mut lids, mut rids) = (Vec::new(), Vec::new());
    let (mut last, mut lefts, mut id0) = (u32::MAX, 0u64, 0u32);
    let mut bound: Vec<(usize, i64)> = Vec::with_capacity(b0.len());
    for (li, rid) in p.pairs.iter() {
        if li != last {
            last = li;
            lefts += 1;
            id0 = p.lids[li as usize];
            bound.clear();
            bound.extend(b0.iter().map(|&(c, s)| (s, left.get(id0, c))));
        }
        if is_dead(&r.dead, rid) {
            continue;
        }
        let of = |k: Key| match val(k) {
            Val::Const(v) => v,
            Val::Slot(s) => bound.iter().find(|&&(b, _)| b == s).expect("a pair's key of its left row or preset").1,
        };
        if !k1.iter().all(|&(c, k)| right.get(rid, c) == of(k)) || !t1.iter().all(|&(c, c0)| right.get(rid, c) == right.get(rid, c0)) {
            continue;
        }
        lids.push(id0);
        rids.push(rid);
    }
    // The second step's fused steps (`fuse_into`): its columns the right row's, a slot the left row binds its column.
    let binds: Vec<(usize, usize)> = b0.iter().copied().chain(b1.iter().filter(|_| fused.is_none()).map(|&(c, s)| (RIGHT + c, s))).collect();
    let (mut cols, mut prog) = prog_of(&[], &binds, &[]);
    if let Some(f) = fused {
        let left = |s: usize| b0.iter().find(|&&(_, x)| x == s).map(|&(c, _)| c);
        fuse_into(&mut cols, &mut prog, f, &|c| RIGHT + c, val, Some(&left));
    }
    let n = lids.len() as u32;
    let rows = Scanned {
        data: Data::Rows(left), cols: cols.clone(), read: RefCell::new((0, Vec::new())), lo: 0, hi: n, ids: None, from: Cell::new(0), to: Cell::new(0),
        dead: Dead::None, some_dead: false, bind: Vec::new(), pairs: Some(PairRows { right: Data::Rows(right), lids, rids }),
    };
    (ScanSetup::over(rows, cols, prog), lefts)
}

fn run_into(plan: &Plan, a: Args<'_, '_>, collecting: bool, aside: bool, limit: Option<&Limit>, mut drive: Drive<'_>) -> Result<Made> {
    let Args { j, head, store, fresh, preset, collect, paired } = a;
    // From a level's pairs, the class's source stands for the first two steps.
    let shift = usize::from(paired.is_some());
    let kinds = if paired.is_some() { plan.paired_kinds(collecting) } else { plan.kinds(collecting) }.expect("a class of the walk's form");
    let ys: &[usize] = match &drive {
        Drive::Once => &[],
        Drive::Each(ys, _) | Drive::Bindings(ys, _, _) => ys,
    };
    let preset_of = |s: usize| preset.iter().find(|&&(p, _)| p == s).map(|&(_, v)| v);
    let val = |k: Key| match k {
        Key::Const(v) => Val::Const(v),
        Key::Slot(s) => preset_of(s).map_or(Val::Slot(s), Val::Const),
    };
    let mut parts: Vec<Part<'_, SetfixSite>> = Vec::with_capacity(kinds.len());
    let side = |k: Key| match val(k) {
        Val::Slot(s) => Ok(s),
        Val::Const(v) => Err(v),
    };
    let mut first: Option<First<'_, '_>> = None;
    let mut lefts = 0u64;
    // Each part's steps (the first, how many): from a level's pairs, the pairs' scan the second step's part's.
    // A witness's part its first step and the rest (its probes).
    let mut spans = plan.steps[shift..][..kinds.len()].to_vec();
    if kinds.last() == Some(&Kind::Witness) {
        let w = spans.last_mut().expect("a witness's part");
        *w = (w.0, j.steps.len() - w.0);
    }
    if let Some(p) = paired {
        let (scan, l) = pairs_scan(j, p, &val, plan.fused[1].as_ref());
        parts.push(Part::Scan(scan));
        lefts = l;
    }
    for (q, &(i, span)) in spans.iter().enumerate().skip(shift) {
        let (kind, before, fused) = (kinds[q], &plan.before[q + shift], plan.fused[q + shift].as_ref());
        let step = &j.steps[i];
        match kind {
            Kind::Filter if fused.is_none() => {
                // An arithmetic filter (the device's): its value bound into its slot, a row where it has none dropped.
                let (Some(op), Step::Func { args, out, .. }) = (arith_of(step), step) else { unreachable!("a filter's program or arithmetic") };
                let mut prog = RowProg::default();
                let mut sources = 0u32;
                let mut at = [0u32; 2];
                for (k, &a) in args.iter().enumerate() {
                    match val(a) {
                        Val::Slot(x) => {
                            prog.cols.push(Read { src: Col::Slot(x), doc: false });
                            at[k] = (prog.cols.len() - 1) as u32;
                        }
                        Val::Const(v) => {
                            prog.pars.push(Read { src: Col::Const(v), doc: false });
                            at[k] = (prog.pars.len() - 1) as u32;
                            sources |= 1 << k;
                        }
                    }
                }
                prog.arith.push([op, at[0], at[1], sources]);
                prog.binds.push((Bind::Arith(0), *out));
                prog.passed.push(None);
                parts.push(Part::Filter(FilterSetup::new(prog)));
                continue;
            }
            Kind::Filter => {
                // Its columns the bindings' slots (the device's `LEFT`), its parameters the preset values or slots.
                let mut prog = RowProg::default();
                let f = fused.expect("a filter's program");
                let made = record_prog(f, &mut Col::Slot, &mut |k| Ok(match val(k) {
                    Val::Const(v) => Col::Const(v),
                    Val::Slot(s) => Col::Slot(s),
                }), true, &mut prog);
                made.expect("a planned filter's program fits its record (`chain`)");
                parts.push(Part::Filter(FilterSetup::new(prog)));
                continue;
            }
            Kind::Map => {
                let binds = j.steps[i..i + span].iter().map(|s| {
                    let (a, b, doc) = match *s {
                        Step::Let { a, b } => (a, b, false),
                        Step::DocOf { out, n, bind: true } => (out, n, true),
                        _ => unreachable!("a map's steps bind slots"),
                    };
                    let src = match side(b) {
                        Ok(s) => Col::Slot(s),
                        Err(v) => Col::Const(v),
                    };
                    (Read { src, doc }, a)
                });
                parts.push(Part::Map(MapSetup { binds: binds.collect() }));
                continue;
            }
            Kind::Pass => {
                parts.push(Part::Pass);
                continue;
            }
            Kind::Witness => {
                // Its first atom read by its keys, then each probe by its own (setfix's probes, `Viewed`); a probe's
                // key a slot bound before, a constant, or a column of the first atom's match (`witness_at`).
                let Step::Atom { src, keys, binds, tests, .. } = step else { unreachable!("a witness's first step an atom (`witness_at`)") };
                let probes = j.steps[i + 1..]
                    .iter()
                    .map(|st| {
                        let Step::Atom { src: ps, neg, keys: pk, tests: pt, .. } = st else { unreachable!("a witness's probes atoms (`witness_at`)") };
                        let wk = pk
                            .iter()
                            .map(|&(_, k)| match k {
                                Key::Slot(x) if !before.contains(&x) => WKey::Col(binds.iter().find(|&&(_, b)| b == x).expect("a probe's key the first atom's column (`witness_at`)").0 as u32),
                                k => match val(k) {
                                    Val::Slot(x) => WKey::Slot(x),
                                    Val::Const(v) => WKey::Const(v),
                                },
                            })
                            .collect();
                        (witness_reader(j, store, ps, pk, pt), wk, *neg)
                    })
                    .collect();
                parts.push(Part::Witness(WitnessSetup::over(witness_reader(j, store, src, keys, tests), keys.iter().map(|&(_, k)| val(k)).collect(), probes)));
                continue;
            }
            Kind::Agg => {
                let &Step::Scalar { ref src, ref keys, ref tests, col, kind, out, bind, .. } = step else { unreachable!("an aggregate's part") };
                // Its probe's columns: its keys', its tests', then the value's.
                let (mut cols, prog) = prog_of(keys, &[], tests);
                let col = col.map(|c| cols.iter().position(|&x| x == c).unwrap_or_else(|| {
                    cols.push(c);
                    cols.len() - 1
                }));
                let kcols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
                let kv: Vec<(Val, usize)> = keys.iter().enumerate().map(|(q, &(_, k))| (val(k), q)).collect();
                let probe = ProbeSetup::over(ordered(j, store, src, &kcols, cols, None), kv, prog);
                let kind = match kind {
                    ScalarKind::Count => 0,
                    ScalarKind::Min => 2,
                    ScalarKind::Max => 3,
                    _ => unreachable!("a planned aggregate's fold (`chain`)"),
                };
                parts.push(Part::Agg(AggSetup { probe, kind, col, bind, slot: out, over: Default::default() }));
                continue;
            }
            Kind::Scan | Kind::Probe | Kind::Anti | Kind::Semi | Kind::ViewScan | Kind::ViewJoin | Kind::ViewSemi | Kind::ViewAnti => {}
        }
        let Step::Atom { src, keys, binds, tests, .. } = step else { unreachable!("an atom's part is of an atom") };
        // A fused atom's binds are its program's (`fuse_into`).
        let (mut cols, mut prog) = prog_of(keys, if fused.is_some() { &[] } else { binds }, tests);
        let kcols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
        // A later comparison's range of a column it binds (`Ranged`), its ends handed after the keys.
        let mut ends = Vec::new();
        let mut end = |k: Key| {
            ends.push(val(k));
            ends.len() - 1
        };
        let range = j.ranges.get(i).copied().flatten().map(|r| Range {
            col: r.col,
            lo: r.lo.map(|(k, eq)| (end(k), eq)),
            hi: if r.doc { None } else { r.hi.map(|(k, eq)| (end(k), eq)) },
            doc: r.doc,
        });
        if matches!(kind, Kind::ViewScan | Kind::ViewJoin | Kind::ViewSemi | Kind::ViewAnti) {
            // A view's part (`ViewSetup`), its reader setfix's probe (`Viewed`): the atom's tests the reader's, its
            // program's the rest. A scan's runs once, its keys and its range's ends constants (`fits`).
            let first = kind == Kind::ViewScan;
            if let Some(f) = fused {
                let none = |_: usize| None;
                fuse_into(&mut cols, &mut prog, f, &|c| c, &val, first.then_some(&none as &dyn Fn(usize) -> Option<usize>));
            }
            let tests = std::mem::take(&mut prog.tests);
            let konst = |v: Val| match v {
                Val::Const(c) => c,
                Val::Slot(_) => unreachable!("a view's scan's keys and ends constants (`chain`, `fits`)"),
            };
            let ends = if first { ends.iter().map(|&e| konst(e)).collect() } else { Vec::new() };
            let probed = ordered(j, store, src, &kcols, cols.clone(), if first { range } else { None });
            let reader = Viewed { probed, nkeys: keys.len(), ends, tests, kv: RefCell::new(Vec::new()), spans: RefCell::new(Vec::new()), walked: Cell::new(0) };
            let carry = if first { Vec::new() } else { before.iter().chain(ys).copied().filter(|&s| preset_of(s).is_none()).collect() };
            let v = ViewSetup::over(reader, keys.iter().map(|&(_, k)| val(k)).collect(), cols, prog, carry);
            parts.push(match kind {
                Kind::ViewScan => Part::ViewScan(v),
                Kind::ViewJoin => Part::ViewJoin(v),
                Kind::ViewSemi => Part::ViewSemi(v),
                _ => Part::ViewAnti(v),
            });
            continue;
        }
        if kind == Kind::Scan {
            if let Some(f) = fused {
                // A slot a scan's program reads is a binding's (`BIND + k`).
                let bound = |s: usize| ys.iter().position(|&y| y == s).map(|k| BIND + k);
                fuse_into(&mut cols, &mut prog, f, &|c| c, &val, Some(&bound));
            }
            let (data, _, lo, hi, dead, _, _) = rows_of(j, store, src);
            // A run going on from a cut reads the rows it left (decision 0206), in their order where it has one.
            let only = limit.and_then(|l| l.only.as_ref()).filter(|o| o.0 == 0 && o.1.of == RowsOf::of(j, src)).map(|o| &o.1);
            let ids = if keys.is_empty() {
                only.map(|o| match &o.order {
                    Some(order) => order.iter().copied().filter(|id| (lo..hi).contains(id)).collect(),
                    None => (lo..hi).filter(|&id| o.has(id)).collect::<Vec<u32>>(),
                })
            } else {
                // Its rows found for each binding (`First::ids`).
                let key = keys.iter().map(|&(_, k)| val(k)).collect();
                first = Some(First { probed: ordered(j, store, src, &kcols, kcols.clone(), range), key, ends, only, kv: RefCell::new(Vec::new()) });
                None
            };
            // A binding's slots, bound by the scan from its values (`BIND + k`).
            for (k, &y) in ys.iter().enumerate() {
                let p = cols.iter().position(|&x| x == BIND + k).unwrap_or_else(|| {
                    cols.push(BIND + k);
                    cols.len() - 1
                });
                prog.binds.push((Bind::Read(Read { src: Col::Col(p), doc: false }), y));
            }
            let rows = Scanned {
                data, cols: cols.clone(), read: RefCell::new((0, Vec::new())), lo, hi, ids, from: Cell::new(0), to: Cell::new(0), dead, some_dead: dead.any(),
                bind: vec![0; ys.len()], pairs: None,
            };
            parts.push(Part::Scan(ScanSetup::over(rows, cols, prog)));
            continue;
        }
        if let Some(f) = fused {
            fuse_into(&mut cols, &mut prog, f, &|c| c, &val, None);
        }
        let kv: Vec<(Val, usize)> = keys.iter().enumerate().map(|(i, &(_, k))| (val(k), i)).collect();
        let probe = ProbeSetup::over(ordered(j, store, src, &kcols, cols, range), kv, prog).bounded(ends);
        // A match carries the slots bound before its step: its steps' before it, and a binding's.
        let carry = before.iter().chain(ys).copied().filter(|&s| preset_of(s).is_none()).collect();
        parts.push(match kind {
            Kind::Probe => Part::Probe(probe.carrying(carry)),
            Kind::Anti => Part::Anti(probe),
            Kind::Semi => Part::Semi(probe),
            _ => unreachable!("an atom's part"),
        });
    }
    let terms = j.out.iter().map(|t| match *t {
        Term::Slot(s) => preset_of(s).map_or(Out::Slot(s), Out::Const),
        Term::Const(v) => Out::Const(v),
        Term::Cat(..) => unreachable!("no class makes a joined head"),
    }).collect();
    let rel = (collect.is_none() && !aside).then(|| &store.rels[head]);
    let st = HeadState { terms, fresh, head, rel, cap: super::super::width::Limits::here().cap, n: 0, error: None, row: Vec::new(), collect, aside: aside.then(Vec::new) };
    let heads = Heads { st: RefCell::new(st) };
    let counts: [Cell<u64>; STEPS_MOST] = Default::default();
    let steps = j.steps.len();
    // Decision 0206: the work is what the class did (`class_work`): its lookups and rows, as the walk's is the steps
    // it entered (`arrive_at`). Under a budget the scan's rows go a chunk at a time, and the
    // run stops at the first chunk that took it past the budget; the rows after are left.
    let budget = limit.map_or(u64::MAX, |l| l.budget);
    let work = |counts: &[Cell<u64>; STEPS_MOST], parts: &[Part<'_, SetfixSite>], runs: u64| class_work(&step_outs(parts, &kinds, &spans, counts, steps, runs, shift, lefts), parts, &spans);
    // Profiled, each part's own time to its step's place (`StepClock`, as the walk's: the source and each part a
    // step, the sink the head's rows made), added to the join's `step_ns`; not for a run aside (the check's walk
    // adds its own).
    let clock = (!aside).then(|| StepClock::start(j, store.rels.get(head).map_or("", |r| &*r.table))).flatten().map(|c| Ticking(RefCell::new(c), spans.iter().map(|&(i, _)| i).chain([steps]).collect()));
    let profiled = !aside && crate::code_rule_dsl::logic::profile::on();
    if profiled && rerail_prof::code_rule_dsl::logic::profile::bound::<Keys>().0 {
        for l in parts.iter().flat_map(Part::lookups) {
            l.counting();
        }
    }
    let (mut at, mut total, mut cut, mut runs) = (0u32, 0u32, false, 0u64);
    let mut vals = vec![0i64; ys.len()];
    let mut ends = Vec::new();
    {
        let emit = EmitSetup::<SetfixSite> { slots: Vec::new(), out: &heads };
        // A run a binding: the walk's once, for each value `next` gives, or for each a walk took.
        loop {
            match &mut drive {
                Drive::Once if runs > 0 => break,
                Drive::Once => {}
                Drive::Each(_, next) => {
                    let st = &mut *heads.st.borrow_mut();
                    let out = st.collect.as_deref_mut().expect("a join run for each value collects");
                    if !next(out, &mut vals) {
                        break;
                    }
                    out.clear();
                }
                Drive::Bindings(_, all, n) => {
                    if runs == *n {
                        break;
                    }
                    let k = runs as usize * ys.len();
                    vals.copy_from_slice(&all[k..k + ys.len()]);
                }
            }
            runs += 1;
            // A scan's rows a window at a time; a view's scan's whole, once (`fits`).
            match &mut parts[0] {
                Part::Scan(scan) => {
                    scan.rel.bind.copy_from_slice(&vals);
                    if let Some(f) = &first {
                        scan.rel.ids = Some(f.ids(ys, &vals));
                    }
                    total = scan.rel.total();
                }
                _ => total = 1,
            }
            let window = if budget == u64::MAX || !matches!(parts[0], Part::Scan(_)) { total.max(1) } else { CHUNK as u32 };
            at = 0;
            loop {
                let end = (at + window).min(total);
                if let Part::Scan(scan) = &parts[0] {
                    scan.rel.from.set(at);
                    scan.rel.to.set(end);
                }
                let ran = match &clock {
                    Some(k) => rerail_join_classes::class::run_site(&parts, &counts, k, &emit),
                    None => rerail_join_classes::class::run_site(&parts, &counts, &(), &emit),
                };
                if !ran {
                    unreachable!("a planned class is built");
                }
                at = end;
                if at >= total || heads.st.borrow().error.is_some() {
                    break;
                }
                if work(&counts, &parts, runs) > budget {
                    cut = true;
                    break;
                }
            }
            let st = heads.st.borrow();
            ends.push(st.aside.as_ref().map_or(0, Vec::len));
            if st.error.is_some() || cut {
                break;
            }
        }
    }
    if let Some(k) = clock {
        k.0.borrow_mut().end(j);
    }
    // Profiled, its parts' lookups into the join's, each at the step it looks up for (`JoinRule::step_lookups`), as the
    // walk counts its own; and the parts that ran.
    if profiled {
        for (p, &(i, _)) in spans.iter().enumerate() {
            let walked = match &parts[p] {
                Part::ViewScan(v) | Part::ViewJoin(v) | Part::ViewSemi(v) | Part::ViewAnti(v) => Some(v.reader().walked.get()),
                _ => None,
            };
            for (q, l) in parts[p].lookups().into_iter().enumerate() {
                let Some(x) = j.step_lookups.get(i + q) else { continue };
                x[0].add(l.asks.get());
                x[1].add(walked.unwrap_or(l.walked.get()));
                x[2].add(l.found.get());
                x[4].add(l.distinct().unwrap_or(0));
            }
        }
        *j.class_parts.lock().unwrap() = kinds.iter().zip(&spans).map(|(k, &(i, n))| (k.name(), i, n)).collect();
    }
    let spent = (budget != u64::MAX).then(|| {
        let Part::Scan(scan) = &parts[0] else { unreachable!("a class's first part is its scan") };
        let Step::Atom { src, .. } = &j.steps[0] else { unreachable!() };
        let left = cut.then(|| Some(Rows0::left(RowsOf::of(j, src), &(at..total).map(|p| scan.rel.id(p)).collect::<Vec<u32>>())));
        Spent { work: work(&counts, &parts, runs), left, done: if cut { u64::from(at) } else { u64::from(total) }, led: true }
    });
    let out = step_outs(&parts, &kinds, &spans, &counts, steps, runs, shift, lefts);
    let work = class_work(&out, &parts, &spans);
    let st = &mut *heads.st.borrow_mut();
    match st.error.take() {
        Some(e) => Err(e),
        None => Ok(Made { n: st.n, counts: out, work, aside: st.aside.take(), ends, spent }),
    }
}

/// The walk's counts (`arrive_at`) of a class's run so far, a step's rows in and out: its first step entered once a
/// binding (`runs`), each step's rows out the next one's in, and the last step's the head's. From a level's pairs
/// (`shift`), the first step's rows out are the left rows it entered (`lefts`), and the class's source's are the
/// second step's. A part over several steps counts each one's rows out by its program's passed counts
/// (`RowProg::filter`: an atom's its matches, then each fused step's; a filter's its rows in, then each step's; a
/// witness's its first atom's matches tried, then each probe's held), a map's each its rows.
#[allow(clippy::too_many_arguments)]
fn step_outs(parts: &[Part<'_, SetfixSite>], kinds: &[Kind], spans: &[(usize, usize)], counts: &[Cell<u64>; STEPS_MOST], steps: usize, runs: u64, shift: usize, lefts: u64) -> Vec<[u64; 2]> {
    let mut out = vec![[0u64; 2]; steps];
    out[0][0] = runs;
    if shift == 1 {
        out[0][1] = lefts;
    }
    for (p, &(i, span)) in spans.iter().enumerate() {
        let passed = match &parts[p] {
            Part::Scan(s) => s.passed.borrow().clone(),
            Part::Probe(s) => s.passed.borrow().clone(),
            Part::Filter(s) => s.passed.borrow().clone(),
            Part::ViewScan(s) | Part::ViewJoin(s) => s.passed.borrow().clone(),
            Part::Witness(s) => s.passed.borrow().clone(),
            _ => Vec::new(),
        };
        for q in 0..span {
            out[i + q][1] = match kinds[p] {
                Kind::Filter => passed[1 + q],
                Kind::Map | Kind::Pass => counts[p].get(),
                _ if q + 1 < span => passed[q],
                _ => counts[p].get(),
            };
        }
    }
    for s in 1..steps {
        out[s][0] = out[s - 1][1];
    }
    out
}

/// A class's work (decision 0206's budget, spent): what it did, as the walk's is the steps it entered (`arrive_at`,
/// factored). Its first step once a binding; a step it looks up for, its lookups (`Lookups::asks`: a chunk's distinct
/// keys, once each, and the witness's probes once a candidate); any other, the rows into it (`out`, the step before's
/// rows out); and the head its rows. Unlooked-up, it is the walk's counts' work unfactored.
fn class_work(out: &[[u64; 2]], parts: &[Part<'_, SetfixSite>], spans: &[(usize, usize)]) -> u64 {
    let mut entered: Vec<u64> = (0..out.len()).map(|s| if s == 0 { out[0][0] } else { out[s - 1][1] }).collect();
    for (p, &(i, _)) in spans.iter().enumerate() {
        for (q, l) in parts[p].lookups().into_iter().enumerate() {
            if let Some(e) = entered.get_mut(i + q).filter(|_| i + q > 0) {
                *e = l.asks.get();
            }
        }
    }
    entered.iter().sum::<u64>() + out.last().map_or(0, |o| o[1])
}

/// How rules whose shape has a class run (`RERAIL_SETFIX_CLASS`), the run's setting: by the walk (`off`, the
/// default), by their class (`on`), or both (`check`: the class's rows kept aside, the walk's offered, and the two
/// compared: rows, rows made and counts).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Mode {
    Off,
    On,
    Check,
}

pub(super) fn mode() -> Mode {
    if let Some(m) = rerail_prof::code_rule_dsl::logic::profile::bound::<Forced>().0 {
        return m;
    }
    rerail_prof::code_rule_dsl::logic::profile::setting(|| match std::env::var("RERAIL_SETFIX_CLASS").as_deref() {
        Ok("on") => Mode::On,
        Ok("check") => Mode::Check,
        _ => Mode::Off,
    })
}

/// The mode bound for a run's scope (`with_mode`), over the run's setting: the relational lab's walk-or-class switch.
#[derive(Clone, Copy, Default)]
struct Forced(Option<Mode>);

/// Runs `f` with rules whose shape has a class run in mode `m`, in its jobs too (the run's context).
pub(super) fn with_mode<R>(m: Mode, f: impl FnOnce() -> R) -> R {
    let _bound = rerail_prof::code_rule_dsl::logic::profile::bind(Forced(Some(m)));
    f()
}

/// Whether a class's parts count the distinct keys they look up (`with_keys`): a profile's counting run.
#[derive(Clone, Copy, Default)]
struct Keys(bool);

/// Runs `f` with each class's parts counting the distinct keys they look up (`Lookups::counting`, into
/// `JoinRule::step_lookups`): a counting run of the relational lab's, apart from its timed ones.
pub(super) fn with_keys<R>(f: impl FnOnce() -> R) -> R {
    let _bound = rerail_prof::code_rule_dsl::logic::profile::bind(Keys(true));
    f()
}

/// A walk checked against its class (`Mode::Check`): the class's run, and the walk's rows as `emit_head` makes them.
/// A walk for each value (`each`) runs its class after it, over the values it took: their values a binding at a
/// time, how many, and where each binding's rows end in `walked`.
pub(super) struct Check {
    pub class: Option<Made>,
    pub walked: Vec<i64>,
    pub each: Option<(Vec<i64>, u64, Vec<usize>)>,
}

impl Check {
    /// The walk's rows made (`n`), rows (a binding's at a time) and counts (`arrive_at`'s), against the class's: a
    /// difference is a defect of the class, named with the rule's steps.
    pub(super) fn compare(self, j: &JoinRule, n: u64, counts: &[[u64; 2]], work: u64) {
        let class = self.class.expect("a checked walk's class run");
        let w = j.out.len().max(1);
        let sorted = |v: &[i64]| {
            let mut rows: Vec<&[i64]> = v.chunks(w).collect();
            rows.sort_unstable();
            rows.into_iter().flatten().copied().collect::<Vec<i64>>()
        };
        let shape = shape_key(j);
        assert_eq!(class.n, n, "a class made other rows than the walk ({shape})");
        let rows = class.aside.as_deref().unwrap_or(&[]);
        let (cends, wends) = match &self.each {
            Some((_, _, ends)) => (class.ends.clone(), ends.clone()),
            None => (vec![rows.len()], vec![self.walked.len()]),
        };
        assert_eq!(cends.len(), wends.len(), "a class ran other bindings than the walk ({shape})");
        let (mut c0, mut w0) = (0, 0);
        for (&c1, &w1) in cends.iter().zip(&wends) {
            let (c, wk) = (sorted(&rows[c0..c1]), sorted(&self.walked[w0..w1]));
            assert!(c == wk, "a class's rows differ from the walk's ({shape}): {} against {} values", c.len(), wk.len());
            (c0, w0) = (c1, w1);
        }
        assert_eq!(class.counts.as_slice(), counts, "a class counts otherwise than the walk ({shape})");

        j.class_runs.add(1);
        if crate::code_rule_dsl::prof::on() {
            crate::code_rule_dsl::prof::count_named_args(format_args!("setfix class: walks checked: {shape}"), 1);
            crate::code_rule_dsl::prof::count_named_args(format_args!("setfix class: rows checked"), n as usize);
            // Each one's work as its budget spends it (decision 0206, where the two cut): the class's lookups and rows
            // (`class_work`), the walk's steps entered, factored (a probe repeated is reused).
            crate::code_rule_dsl::prof::count_named_args(format_args!("setfix class: work, checked: the class's"), class.work as usize);
            crate::code_rule_dsl::prof::count_named_args(format_args!("setfix class: work, checked: the walk's"), work as usize);
        }
    }
}
