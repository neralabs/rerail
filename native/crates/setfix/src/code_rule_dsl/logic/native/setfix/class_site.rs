//! Setfix's site for join classes (the design "Drop-in Join Classes", step 2): a join rule whose shape has a class
//! runs that class over setfix's own data in place of its walk (`run_join_in_each_unframed`). Its rows are read
//! where the store holds them: a relation's segments, a delta's `lo..hi`, its dead rows skipped. Its probes go
//! through the relation's own orders (`Index::find_at`, each run searched from where the last key ended). Its head
//! rows are offered to the head's fresh rows as the walk's `emit_head` offers them, under the same width cap.
//!
//! The class is chosen once a rule (`JoinRule::class`), from its steps: a rule of another shape walks.

use std::cell::{Cell, RefCell};

use rerail_join_classes::class::{Part, SLOTS};
use rerail_join_classes::parts::{At, CmpSetup, EmitSetup, MapSetup, Op, ProbeSetup, Probed, RelRows, STEPS_MOST, ScanSetup, Sink, Site, Val};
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
}

impl Scanned<'_> {
    /// Its rows to read.
    fn total(&self) -> u32 {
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
        let src: Vec<usize> = self.cols.iter().map(|&c| v.cols[c]).collect();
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
                let i = self.cols.iter().position(|&x| x == c).expect("a column the scan reads");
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
    /// A comparison of two keys (`Eq`, `Ne`, `Lt`).
    Cmp,
    /// A slot set to a key (`Let`).
    Map,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Scan => "Scan",
            Kind::Probe => "Probe",
            Kind::Anti => "Anti",
            Kind::Semi => "Semi",
            Kind::Cmp => "Cmp",
            Kind::Map => "Map",
        }
    }
}

/// A rule's class, chosen from its steps once (`plan`): each step's part, and the slots bound before it. A walk
/// that offers its rows takes one witness past the tail (`cut`: its last step a semi-join there); one that collects
/// takes every row (`all`). Either is `None` where its chain of parts is not built.
pub(super) struct Plan {
    cut: Option<Vec<Kind>>,
    all: Option<Vec<Kind>>,
    before: Vec<Vec<usize>>,
}

/// The slots `step` binds.
fn binds_of(step: &Step) -> Vec<usize> {
    match step {
        Step::Atom { binds, .. } => binds.iter().map(|&(_, s)| s).collect(),
        Step::Let { a, .. } => vec![*a],
        _ => Vec::new(),
    }
}

/// The class of `j`, where its shape has one: every step an atom of a component relation or of an input held as
/// rows (no view) probed by its order; its first a positive scan with no key; past the tail (`tail`) at most its last
/// step, a semi-join (one witness, as the walk's `cut_from` takes); its head slots and constants; and the chain of
/// parts built (`classes::BUILT`). `None`: it walks.
pub(super) fn plan(j: &JoinRule) -> Result<Plan, &'static str> {
    let steps = &j.steps;
    if steps.is_empty() || j.nslots > SLOTS || steps.len() + 1 > STEPS_MOST {
        return Err("its size");
    }
    if j.out.iter().any(|t| matches!(t, Term::Cat(..))) {
        return Err("a joined head");
    }
    let cut = tail(j);
    let mut kinds = Vec::with_capacity(steps.len());
    let mut before = Vec::with_capacity(steps.len());
    let mut bound: Vec<usize> = Vec::new();
    for (i, step) in steps.iter().enumerate() {
        let (src, neg, keys) = match step {
            Step::Atom { src, neg, keys, .. } => (src, neg, keys),
            Step::Eq { .. } | Step::Ne { .. } | Step::Lt { .. } if i > 0 => {
                kinds.push(Kind::Cmp);
                before.push(bound.clone());
                continue;
            }
            Step::Let { .. } if i > 0 => {
                kinds.push(Kind::Map);
                before.push(bound.clone());
                bound.extend(binds_of(step));
                continue;
            }
            _ => return Err("a step other than an atom"),
        };
        match src {
            Src::Delta(_) | Src::Full(_) => {}
            Src::In(rel, ix) => {
                let (rel, ix) = j.src_in(rel, ix);
                if rel.view.is_some() && rel.ndead > 0 {
                    return Err("a view with dead rows");
                }
                if rel.view.is_none() && !keys.is_empty() && ix.ordered.is_none() && ix.chain.is_none() && !ix.keyed && ix.block.is_none() && rel.len() > 0 {
                    return Err("an input's probe by another index");
                }
            }
            Src::FullMulti(..) => return Err("a probe by several orders"),
        }
        kinds.push(match (i, *neg) {
            (0, false) if keys.is_empty() => Kind::Scan,
            (0, _) => return Err("a first step with a key"),
            (_, true) => Kind::Anti,
            _ => Kind::Probe,
        });
        before.push(bound.clone());
        bound.extend(binds_of(step));
    }
    let built = |kinds: Vec<Kind>| {
        let names: Vec<&str> = kinds.iter().map(|k| k.name()).collect();
        let built = rerail_join_classes::class::built(&names);
        if !built && crate::code_rule_dsl::prof::on() {
            crate::code_rule_dsl::prof::count_named_args(format_args!("setfix class: chain not built: {}", names.join(",")), 1);
        }
        built.then_some(kinds)
    };
    // Past the tail one witness: a last step there a semi-join; more steps past it, or a first, walk.
    let cut = match cut {
        c if c >= steps.len() => built(kinds.clone()),
        c if c + 1 == steps.len() && c > 0 => {
            let mut k = kinds.clone();
            if k[c] == Kind::Probe {
                k[c] = Kind::Semi;
            }
            built(k)
        }
        _ => None,
    };
    let all = built(kinds);
    if cut.is_none() && all.is_none() {
        return Err("no class of its parts built");
    }
    Ok(Plan { cut, all, before })
}

impl Plan {
    /// Its parts for a walk that collects (`collect`) or offers.
    fn kinds(&self, collect: bool) -> Option<&[Kind]> {
        if collect { self.all.as_deref() } else { self.cut.as_deref() }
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

/// What a run of a rule's class reads of the walk's arguments.
pub(super) struct Args<'a, 'c> {
    pub j: &'a JoinRule,
    pub head: usize,
    pub store: &'a Store,
    pub fresh: &'a mut [Fresh],
    pub preset: &'a [(usize, i64)],
    pub collect: Option<&'c mut Vector<i64>>,
}

/// Whether the class of `plan` runs where the walk would: its form for the walk's (a collecting walk's or not).
pub(super) fn fits(plan: &Plan, collect: bool) -> bool {
    plan.kinds(collect).is_some()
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

/// What a class's run made: its rows (`n`), each step's bindings in and out as the walk counts them (`arrive_at`),
/// and the rows themselves where it kept them aside (the check's).
pub(super) struct Made {
    pub n: u64,
    pub counts: Vec<[u64; 2]>,
    pub aside: Option<Vec<i64>>,
    /// Under a budget, what it spent and where it cut (`Spent`, as the walk hands it back).
    pub spent: Option<Spent>,
}

/// The rule's class run over the walk's arguments, as the walk runs (`run_join_in_each_unframed`): its head rows
/// offered (or collected), the join's counts added as the walk's are, and its rows made (`n`) or the walk's error.
pub(super) fn run(plan: &Plan, a: Args<'_, '_>, limit: Option<&Limit>, limited: Option<&mut Limited>) -> Result<u64> {
    let (j, collecting) = (a.j, a.collect.is_some());
    let made = run_into(plan, a, collecting, false, limit)?;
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
pub(super) fn run_aside(plan: &Plan, a: Args<'_, '_>, collecting: bool, only: Option<&Rows0>) -> Result<Made> {
    let limit = only.map(|o| Limit { budget: u64::MAX, only: Some((0, o.clone())) });
    run_into(plan, a, collecting, true, limit.as_ref())
}

/// Whether the class runs under `limit`: its rows restricted, if at all, at its first step (a later step's rows
/// restricted walk).
pub(super) fn takes(limit: Option<&Limit>) -> bool {
    limit.is_none_or(|l| l.only.as_ref().is_none_or(|o| o.0 == 0))
}

fn run_into(plan: &Plan, a: Args<'_, '_>, collecting: bool, aside: bool, limit: Option<&Limit>) -> Result<Made> {
    let Args { j, head, store, fresh, preset, collect } = a;
    let kinds = plan.kinds(collecting).expect("a class of the walk's form");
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
    for (i, ((step, &kind), before)) in j.steps.iter().zip(kinds).zip(&plan.before).enumerate() {
        let (src, keys, binds, tests) = match step {
            Step::Atom { src, keys, binds, tests, .. } => (src, keys, binds, tests),
            &Step::Eq { a, b } => {
                parts.push(Part::Cmp(CmpSetup { op: Op::Eq, a: side(a), b: side(b) }));
                continue;
            }
            &Step::Ne { a, b } => {
                parts.push(Part::Cmp(CmpSetup { op: Op::Ne, a: side(a), b: side(b) }));
                continue;
            }
            &Step::Lt { a, b, or_eq } => {
                parts.push(Part::Cmp(CmpSetup { op: if or_eq { Op::Le } else { Op::Lt }, a: side(a), b: side(b) }));
                continue;
            }
            &Step::Let { a, b } => {
                let src = match side(b) {
                    Ok(s) => Col::Slot(s),
                    Err(v) => Col::Const(v),
                };
                parts.push(Part::Map(MapSetup { binds: vec![(Read { src, doc: false }, a)] }));
                continue;
            }
            _ => unreachable!("a class's steps are atoms, comparisons and lets"),
        };
        let (cols, prog) = prog_of(keys, binds, tests);
        if kind == Kind::Scan {
            let (data, _, lo, hi, dead, _, _) = rows_of(j, store, src);
            // A run going on from a cut reads the rows it left (decision 0206), in their order where it has one.
            let only = limit.and_then(|l| l.only.as_ref()).filter(|o| o.0 == 0 && o.1.of == RowsOf::of(j, src)).map(|o| &o.1);
            let ids = only.map(|o| match &o.order {
                Some(order) => order.iter().copied().filter(|id| (lo..hi).contains(id)).collect(),
                None => (lo..hi).filter(|&id| o.has(id)).collect::<Vec<u32>>(),
            });
            let rows = Scanned { data, cols: cols.clone(), read: RefCell::new((0, Vec::new())), lo, hi, ids, from: Cell::new(0), to: Cell::new(0), dead, some_dead: dead.any() };
            parts.push(Part::Scan(ScanSetup::over(rows, cols, prog)));
            continue;
        }
        let kcols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
        let kv: Vec<(Val, usize)> = keys.iter().enumerate().map(|(i, &(_, k))| (val(k), i)).collect();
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
        let probe = ProbeSetup::over(ordered(j, store, src, &kcols, cols, range), kv, prog).bounded(ends);
        parts.push(match kind {
            Kind::Probe => Part::Probe(probe.carrying(before.iter().copied().filter(|&s| preset_of(s).is_none()).collect())),
            Kind::Anti => Part::Anti(probe),
            Kind::Semi => Part::Semi(probe),
            Kind::Scan | Kind::Cmp | Kind::Map => unreachable!("an atom's part"),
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
    // Decision 0206: the work is the steps entered, as the walk counts it (`arrive_at`): its first step once, and
    // each binding a step passes on (to the head too). Under a budget the scan's rows go a chunk at a time, and the
    // run stops at the first chunk that took it past the budget; the rows after are left.
    let budget = limit.map_or(u64::MAX, |l| l.budget);
    let work = |counts: &[Cell<u64>; STEPS_MOST]| 1 + counts[..steps].iter().map(Cell::get).sum::<u64>();
    let Part::Scan(scan) = &parts[0] else { unreachable!("a class's first part is its scan") };
    let total = scan.rel.total();
    let window = if budget == u64::MAX { total.max(1) } else { CHUNK as u32 };
    let mut at = 0u32;
    let mut cut = false;
    {
        let emit = EmitSetup::<SetfixSite> { slots: Vec::new(), out: &heads };
        loop {
            let end = (at + window).min(total);
            scan.rel.from.set(at);
            scan.rel.to.set(end);
            if !rerail_join_classes::class::run_site(&parts, &counts, &emit) {
                unreachable!("a planned class is built");
            }
            at = end;
            if at >= total || heads.st.borrow().error.is_some() {
                break;
            }
            if work(&counts) > budget {
                cut = true;
                break;
            }
        }
    }
    let spent = (budget != u64::MAX).then(|| {
        let Step::Atom { src, .. } = &j.steps[0] else { unreachable!() };
        let left = cut.then(|| Some(Rows0::left(RowsOf::of(j, src), &(at..total).map(|p| scan.rel.id(p)).collect::<Vec<u32>>())));
        Spent { work: work(&counts), left, done: if cut { u64::from(at) } else { u64::from(total) }, led: true }
    });
    // The walk's counts (`arrive_at`): its first step entered once, each step's rows out the next one's in, and the
    // last step's the head's.
    let mut out = vec![[0u64; 2]; steps];
    out[0][0] = 1;
    for i in 0..steps {
        out[i][1] = counts[i].get();
        if i + 1 < steps {
            out[i + 1][0] = counts[i].get();
        }
    }
    let st = &mut *heads.st.borrow_mut();
    match st.error.take() {
        Some(e) => Err(e),
        None => Ok(Made { n: st.n, counts: out, aside: st.aside.take(), spent }),
    }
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

/// A walk checked against its class (`Mode::Check`): the class's run, and the walk's rows as `emit_head` makes them.
pub(super) struct Check {
    pub class: Made,
    pub walked: Vec<i64>,
}

impl Check {
    /// The walk's rows made (`n`) and counts (`arrive_at`'s), against the class's: a difference is a defect of the
    /// class, named with the rule's steps.
    pub(super) fn compare(self, j: &JoinRule, n: u64, counts: &[[u64; 2]]) {
        let w = j.out.len().max(1);
        let sorted = |v: &[i64]| {
            let mut rows: Vec<&[i64]> = v.chunks(w).collect();
            rows.sort_unstable();
            rows.into_iter().flatten().copied().collect::<Vec<i64>>()
        };
        let class = sorted(self.class.aside.as_deref().unwrap_or(&[]));
        let walked = sorted(&self.walked);
        let shape = shape_key(j);
        assert_eq!(self.class.n, n, "a class made other rows than the walk ({shape})");
        assert!(class == walked, "a class's rows differ from the walk's ({shape}): {} against {} values", class.len(), walked.len());
        assert_eq!(self.class.counts.as_slice(), counts, "a class counts otherwise than the walk ({shape})");
        if crate::code_rule_dsl::prof::on() {
            crate::code_rule_dsl::prof::count_named_args(format_args!("setfix class: walks checked: {shape}"), 1);
            crate::code_rule_dsl::prof::count_named_args(format_args!("setfix class: rows checked"), n as usize);
        }
    }
}
