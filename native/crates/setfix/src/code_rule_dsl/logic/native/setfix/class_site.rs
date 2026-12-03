//! Setfix's side of join classes (the design "Join Class Crates"): a join rule whose chain of parts has a class runs
//! that class in place of its walk (`run_join_in_each_unframed`). Setfix only fills each part's form's plain data
//! (`join_site`: `Segs`, `OneRunRows`, `KeyLedRead`, ...) with views of what it holds, read in place, nothing copied;
//! no class code calls back into setfix (its traits are sealed to `join_site`'s types). A part whose data no form
//! reads yet is unfit: the rule walks, counted (`class::UNFIT`). The head's rows the class collected are offered to
//! the head's fresh rows after its run, as the walk's `emit_head` offers them, under the same width cap.
//!
//! The class is chosen once a rule (`JoinRule::class`), from its steps: a rule of another shape walks.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use rerail_join_classes::class::{Part, SLOTS};
use rerail_join_classes::parts::{AggKeyed, AggSetup, Collect, Collecting, HeadDedup, HeadHeld, HeadOut, HeadTerm, ToHead, Dead as SiteDead, EmitSetup, FilterSetup, KeyLedRanged, KeyLedRead, KeyLedSearch, Keyed, ListedRows, RunRows, ByValueRead, Scans, BindCol, BindingRows, MapSetup, OneRunRows, ProbeSetup, STEPS_MOST, ScanSetup, Segs, Val};
use rerail_join_classes::rowprog::{Bind, Read, RowProg, Src as Col};
use rerail_join_classes::view::{WKey, WitnessSetup};
use rerail_join_classes::text::{Book, MadeTextSetup, Make, Opnd, TextIsSetup, TextOpSetup, Texts};
use rerail_join_classes::CHUNK;
use rerail_join_forms::{ClassSig, Emit, Form, PartSig, Unfit};

use super::*;
use crate::code_rule_dsl::facts::rows::Rows as FactRows;

/// Candidates passed over as repeats on the columns their rules read (`Ordered::repeat`), every run's.
static REPEATS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

thread_local! {
    /// This thread's (a class runs on one): a checked run's (`Made::repeats`).
    static REPEATED: Cell<u64> = const { Cell::new(0) };
}

/// Whether a probe passes over repeats (`KeyLedRead::repeating`): `RERAIL_CLASS_REPEATS=0` takes every candidate.
fn repeats_on() -> bool {
    crate::code_rule_dsl::logic::profile::setting(|| std::env::var_os("RERAIL_CLASS_REPEATS").is_none_or(|v| v != "0"))
}

/// The candidates passed over as repeats since the last take: a run whose class passed some makes fewer bindings at
/// its later steps than the walk, whose counts are then not the class's (its rows are).
pub fn take_repeats() -> u64 {
    REPEATS.swap(0, std::sync::atomic::Ordering::Relaxed)
}

/// The head's rows, as the walk's `emit_head` makes them: the class's rows (`join_site::Collect`, its emit's slots)
/// read after its run, a chunk's worth at a time: its terms of each row, each offered to the head's fresh rows
/// (counted in `emitted`), up to the run's width cap (decision 0462); or collected, or set aside (the check's).
struct HeadState<'a> {
    terms: Vec<Out>,
    /// Each term's place among the emit's slots (a constant's none).
    at: Vec<Option<usize>>,
    /// Where a term is a made text (`Out::Made`): its rows' book places read as atoms, interned a chunk at a time.
    made: Option<MadeHead<'a>>,
    fresh: &'a mut [Fresh],
    head: usize,
    rel: Option<&'a Rel>,
    cap: usize,
    n: u64,
    error: Option<Error>,
    collect: Option<&'a mut Vector<i64>>,
    /// The check's (`Mode::Check`): the rows made, kept here, none offered.
    aside: Option<Vec<i64>>,
    /// A chunk's terms' columns, its live rows' places, their hashes and the rows kept (`Fresh::offer_columns`'s):
    /// kept between chunks.
    cols: Vec<Vec<i64>>,
    live: Vec<u16>,
    hashes: Vec<u64>,
    kept: Vec<u16>,
    /// The order its plan says its rows arrive in (`planned_arrives`, AD-010): its rows a planned run of the head's
    /// fresh rows where it covers the head's first order, and debug builds check each row offered by it.
    order: Option<HeadOrder>,
}

/// A class run's planned order: its columns, the last row offered, and whether its rows are a planned run.
struct HeadOrder {
    cols: Vec<usize>,
    last: Option<Vec<i64>>,
    /// Planned runs of the head's fresh rows (AD-010), led by the first order's first `led` columns alone (AD-013).
    led: Option<usize>,
    runs: bool,
    /// Each recorded run of its scan: its first place in the scan, the head's order from it, and its leading columns
    /// (`led`). The scan is read a window a run, each window's head rows a planned run of their own.
    parts: Vec<(u32, Vec<usize>, Option<usize>)>,
    /// Where its scan's rows are a binding's ids of a range read as it lies (`RangedFirst`): each part's first row id,
    /// its place among each binding's ids found when they are (`parts`).
    starts: Option<Vec<u32>>,
    /// The class's plan, as a violation of its order says it (`order_verify`); empty when no check is made.
    spec: String,
}

/// A head's made texts, as the walk's morsels defer theirs (`Deferred`, `settle_deferred`): each chunk's made terms
/// read as their indexes into `order` (the book's places in first-read order), the texts not yet interned interned in
/// one `intern_all`, then the indexes read as their atoms (`HeadState::made_columns`). Per text, under the arena's
/// lease and write lock, `syms.id` was the class's head's whole cost (91.7 ms of `reference_def`'s 0.26 s; the walk's
/// 0.6 ms).
struct MadeHead<'a> {
    book: Texts,
    /// Per book place, its index in `order` plus one (0: not read yet).
    index: Vec<u32>,
    order: Vec<usize>,
    /// The atoms of `order`'s first texts, interned so far.
    atoms: Vec<i64>,
    syms: &'a SharedSyms<'a>,
}

/// The walk's interner, shared by a class's parts that intern (`Kind::Split`) and its head's made texts (`MadeHead`).
type SharedSyms<'a> = RefCell<&'a mut Interner>;

impl MadeHead<'_> {
    /// The index of book place `at`, the first read of it taking the next.
    fn index(&mut self, at: usize) -> i64 {
        if self.index.len() <= at {
            self.index.resize(at + 1, 0);
        }
        if self.index[at] == 0 {
            self.order.push(at);
            self.index[at] = self.order.len() as u32;
        }
        i64::from(self.index[at] - 1)
    }
    /// The texts read since the last chunk interned, one batch (a morsel's deferred values where the walk defers).
    fn intern(&mut self) {
        let new = &self.order[self.atoms.len()..];
        if new.is_empty() {
            return;
        }
        let book = self.book.borrow();
        // SAFETY: the book's texts are its own (setfix's book holds every text it makes).
        let texts: Vec<&str> = new.iter().map(|&at| std::str::from_utf8(unsafe { book.get(at as i64) }.unwrap_or(&[])).expect("a made text of texts")).collect();
        let mut syms = self.syms.borrow_mut();
        if syms.deferred.is_some() {
            for t in texts {
                self.atoms.push(syms.id(t));
            }
            return;
        }
        match syms.atoms.intern_all(&texts) {
            Ok(a) => self.atoms.extend(a.iter().map(|&a| i64::from(a))),
            Err(e) => {
                syms.failed.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get_or_insert_with(|| e.to_string());
                self.atoms.resize(self.order.len(), -1);
            }
        }
    }
}

impl HeadState<'_> {
    /// The rows made so far, set aside or collected.
    fn aside_len(&self) -> usize {
        self.aside.as_ref().map(Vec::len).or_else(|| self.collect.as_ref().map(|c| c.len())).unwrap_or(0)
    }

    /// The class's rows `rows` (each its emit's `w` slots), a chunk's worth at a time: each term's column, a made
    /// text's book places read as their atoms (`MadeHead`, interned a chunk at once); then set aside, collected, or
    /// offered to the head's fresh rows where they lie (`Fresh::offer_columns`), up to the width cap.
    fn take(&mut self, rows: &[i64], w: usize) {
        if self.error.is_some() || rows.is_empty() {
            return;
        }
        self.cols.resize_with(self.terms.len(), || vec![0; CHUNK]);
        for block in rows.chunks(w * CHUNK) {
            let n = block.len() / w;
            self.n += n as u64;
            for (t, term) in self.terms.iter().enumerate() {
                let Some(at) = self.at[t] else { continue };
                let col = &mut self.cols[t];
                for (r, row) in block.chunks_exact(w).enumerate() {
                    col[r] = row[at];
                }
                if let (Out::Made(_), Some(m)) = (term, self.made.as_mut()) {
                    for v in &mut col[..n] {
                        *v = m.index(*v as usize);
                    }
                    m.intern();
                    for v in &mut col[..n] {
                        *v = m.atoms[*v as usize];
                    }
                }
            }
            let value = |cols: &[Vec<i64>], t: usize, r: usize| match self.terms[t] {
                Out::Const(v) => v,
                _ => cols[t][r],
            };
            if let Some(out) = self.aside.as_mut() {
                for r in 0..n {
                    out.extend((0..self.terms.len()).map(|t| value(&self.cols, t, r)));
                }
                continue;
            }
            if let Some(out) = self.collect.as_mut() {
                for r in 0..n {
                    out.extend((0..self.terms.len()).map(|t| value(&self.cols, t, r)));
                }
                continue;
            }
            let rel = self.rel.expect("a head relation: a class run in order offers to its head");
            if (cfg!(debug_assertions) || super::order_verify()) && self.order.is_some() {
                let mut row = Vec::with_capacity(self.terms.len());
                for r in 0..n {
                    row.clear();
                    row.extend((0..self.terms.len()).map(|t| value(&self.cols, t, r)));
                    check_order(&mut self.order, rel, &row);
                }
            }
            self.live.clear();
            self.live.extend(0..n as u16);
            let terms: Vec<super::EmitCol<'_>> = self.terms.iter().zip(&self.cols).map(|(t, c)| match *t {
                Out::Const(v) => super::EmitCol::Const(v),
                _ => super::EmitCol::Col(&c[..]),
            }).collect();
            let fresh = &mut self.fresh[self.head];
            fresh.emitted += n as u64;
            if !fresh.offer_columns(&terms, &self.live, &mut self.hashes, &mut self.kept, rel, self.cap) {
                self.error = Some(super::super::width::too_wide(&rel.table, self.cap));
                return;
            }
        }
    }
}

/// Row `row` of the head checked against its plan's order (AD-010), where checks are on: no row after one past it on
/// the order's columns (the first order's leading `led` within a planned run).
fn check_order(order: &mut Option<HeadOrder>, rel: &Rel, row: &[i64]) {
    if (cfg!(debug_assertions) || super::order_verify()) && let Some(o) = order {
        if let Some(last) = &o.last {
            let on: &[usize] = if o.runs { &rel.idx[0].cols[..o.led.unwrap_or(rel.k)] } else { &o.cols };
            if runs::cmp_vals(on, last, row).is_gt() {
                super::order_violated(&rel.table, on, last, row, &o.spec);
            }
        }
        let last = o.last.get_or_insert_with(Vec::new);
        last.clear();
        last.extend_from_slice(row);
        #[cfg(any(test, feature = "test-hooks"))]
        super::ORDER_CHECKED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}

/// A head term as the class reads it: a slot of its row, a constant (a preset slot's too), or a slot holding a made
/// text (its place in the run's book), its atom the head's.
#[derive(Clone, Copy)]
enum Out {
    Slot(usize),
    Const(i64),
    Made(usize),
}

/// How a step runs in its class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Scan,
    /// The bindings as rows (a batch's, else a run's one): a scan whose program is the rule's leading filters, its
    /// steps before its first atom that test the slots the bindings give (`look_rr_dk`'s `@doc(x) < key`). Named
    /// `Scan`, the source of its chain; its first atom a probe after it, keyed by the slots it bound.
    Bindings,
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
    /// An aggregate (`Scalar`: a count, a sum, a least or a most) of each binding's matches, bound or tested.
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
    /// A text a row makes (a cat, `str_concat`, a text function: `TextPart::Made`), as the device's `ROWTEXT` stage.
    MadeText,
    /// The text a `MadeText` just made, compared with a symbol (`TextPart::Is`), as the device's `TEXTOP` after it.
    TextIs,
    /// Two texts compared, a held cat's or a symbol's (`TextPart::Op`), as the device's `TEXTOP`.
    TextOp,
    /// A node's text whole (`rr_node_text_any`: `TextPart::Node`), read where its document's source lies through the
    /// walk's node source, as the device's node-text `ROWTEXT`.
    NodeText,
    /// Any other function of the row's values (`TextPart::Func`), computed as the walk computes it
    /// (`strings::functions::eval`): its number bound or compared, its text made or found.
    Func,
    /// A text split into the parts whose dotted cat it is (`Step::Split`): each split a row, split as the walk splits
    /// it (`split_each`).
    Split,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Scan | Kind::Bindings => "Scan",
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
            Kind::MadeText => "MadeText",
            Kind::TextIs => "TextIs",
            Kind::TextOp => "TextOp",
            Kind::NodeText => "NodeText",
            Kind::Func => "Func",
            Kind::Split => "Split",
        }
    }
}

/// A rule's class, chosen from its steps once (`plan`): each step's part, and the slots bound before it. A walk
/// that offers its rows takes one witness past the tail (`cut`: its last step a semi-join there); one that collects
/// takes every row (`all`). Either is `None` where its chain of parts is not built. A walk that offers, with no cut
/// (an atom past its tail that binds), takes every row too: its head's rows the same, those past the first a binding
/// made again and dropped by the head's dedup (`kinds`).
pub(super) struct Plan {
    /// Whether a part folds a sum (`sums`).
    sum: bool,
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
    /// Each part's text, where it is a text part (`Kind::MadeText`, `TextIs`, `TextOp`).
    texts: Vec<Option<TextPart>>,
    /// The head's slots that hold a made text (its place in the run's book), interned at the head (`Out::Made`).
    made_head: Vec<usize>,
    /// Each joined head term's (`Term::Cat`) column and the slot its text is made into (a `made_head` slot).
    cat_head: Vec<(usize, usize)>,
    /// Each made text a negated atom reads (its slot) and the slot of its own that holds the atom it is, else
    /// `NO_ATOM` (`TextPart::Node`'s `none`): the negated atoms' keys read the latter (`anti_step`).
    anti: Vec<(usize, usize)>,
    /// Its first step's keys constants: a view's scan first reads its rows a window at a time (`ViewSetup::scan_rows`),
    /// under a budget or for each value.
    first_consts: bool,
}

/// A text a text part reads, as the device's operand (`Opnd`): a symbol (a slot's or a constant), a held cat of two
/// (dotted or not, read from its parts where it is read), or a text a part made (its slot's place in the run's book).
#[derive(Clone, Copy, Debug)]
enum TOp {
    Sym(Key),
    Cat(Key, Key, bool),
    Made(usize),
}

/// How a made text is made of its X (`Make`'s): X whole, a cat of X and Y, X between Y and Z (`str_between`), Y's every
/// place in X replaced by Z (`sql_replace`), a number's digits (`rr_to_string`, `zero_pad`'s width).
#[derive(Clone, Copy, Debug)]
enum TMake {
    Copy,
    Cat { dot: bool, y: TOp },
    Between { y: TOp, z: TOp },
    LitReplace { y: Key, z: Key },
    Digits { n: Key, width: Option<Key> },
}

/// A text part's text, as the device stages the step: a text made into slot `to` (its place in the run's book, or,
/// `found`, the atom it is, no row where none is: the walk's `PROBE_OUT`); a made text in slot `range` compared with
/// symbol `y`; two texts compared, or (`split`) a literal text test, X its patterns (a set, split at its separator,
/// as the walk's `strings::test` splits it), Y its subject. `op`: the two equal (0), X Y's prefix (1), its suffix (2).
/// `keep`: rows whose verdict holds kept (`eq`, a test wanted), else those whose does not (`ne`).
#[derive(Clone, Copy, Debug)]
enum TextPart {
    /// A made text into slot `to`: its place in the run's book, or (`found`) the atom it is, no row where none is, or
    /// (`none` too) `NO_ATOM` there, which no relation holds (an atom's key, `Plan::anti`).
    Made { x: TOp, make: TMake, to: usize, found: bool, none: bool },
    Is { range: usize, y: Key, keep: bool },
    Op { x: TOp, y: TOp, op: u32, keep: bool, split: bool },
    /// Node `from`'s text into slot `to`: its place in the run's book, or (`found`) the atom it is, no row where none
    /// is, or (`none` too) `NO_ATOM` there, which no relation holds (a negated atom's key, `Plan::anti`).
    Node { from: usize, to: usize, found: bool, none: bool, read: &'static str },
    /// Its step's function (`Kind::Func`) into slot `to`, or (`test`) compared with it: a text made (its place in the
    /// book) or (`found`) the atom it is. `made`: bit `k` where argument `k` is a made text (read from the book).
    Func { to: usize, found: bool, test: bool, made: u8 },
    /// Its step's text test (`Kind::Func`, `Step::Test` not a literal part's), the row kept where its verdict is the
    /// step's; `made` as `Func`'s, of its subject (bit 0) and pattern (bit 1).
    Test { made: u8 },
    /// Its step's string join (`Kind::Func`, `Step::StrJoin`): its matches' texts, sorted and distinct, joined, into
    /// slot `to` as a made text, or (`test`) found and compared with it.
    StrJoin { to: usize, test: bool },
}

/// The slots `step` binds.
fn binds_of(step: &Step) -> Vec<usize> {
    match step {
        Step::Atom { binds, .. } => binds.iter().map(|&(_, s)| s).collect(),
        Step::Let { a, .. } => vec![*a],
        Step::DocOf { out, bind: true, .. } | Step::Func { out, bind: true, .. } | Step::Scalar { out, bind: true, .. } | Step::Cat { out, bind: true, .. } => vec![*out],
        Step::Split { a, b, .. } => a.iter().chain(b.iter()).copied().collect(),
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
    let Chain { kinds, cut, before, steps: spans, fused, texts, made_head, cat_head, anti } = chain(j)?;
    // A document read of a node cell (decision 0724 §9: below `1 << 32`, its document its base's) is the chunk's
    // cells' (`Cells::document`), as the walk's: each row program and map is given them (`docs_of`,
    // `rowprog::doc_of`), so such a rule has its class (`parsed_strings_are_reached_through_parsed`).
    let steps = &j.steps;
    let built = |kinds: Vec<Kind>| {
        let names: Vec<&str> = kinds.iter().map(|k| k.name()).collect();
        let built = rerail_join_classes::class::built_kinds(&names);
        // Each chain the site looks up and finds no class of, as the site names it: what `join-lab gen-classes
        // --unfit` builds (`class::UNFIT`, `class::UNBUILT`), the cut's, the whole's, and each from a level's pairs.
        if !built && crate::code_rule_dsl::prof::on() {
            use rerail_join_classes::class::{UNBUILT, UNFIT};
            crate::code_rule_dsl::prof::count_named_args(format_args!("{UNFIT}{UNBUILT}{}", names.join(",")), 1);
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
    let first_consts = matches!(&steps[0], Step::Atom { keys, .. } if keys.iter().all(|&(_, k)| matches!(k, Key::Const(_))));
    let sum = steps.iter().any(|s| matches!(s, Step::Scalar { kind: ScalarKind::Sum, .. }));
    Ok(Plan { sum, cut, all, pcut, pall, before, steps: spans, fused, texts, made_head, cat_head, anti, first_consts })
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
    texts: Vec<Option<TextPart>>,
    made_head: Vec<usize>,
    cat_head: Vec<(usize, usize)>,
    anti: Vec<(usize, usize)>,
}

std::thread_local! {
    /// The step `chain` last refused at, where a step's part refused (`refused_at`).
    static REFUSED_AT: Cell<Option<usize>> = const { Cell::new(None) };
}

/// The step at which `j`'s chain of parts refuses (`chain`'s): `None` where its chain is made, or a refusal is of the
/// whole (its size) or of its head, not of a step (`walked`'s dump).
pub(super) fn refused_at(j: &JoinRule) -> Option<usize> {
    REFUSED_AT.set(None);
    let _ = chain(j);
    REFUSED_AT.take()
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
    let cut = tail(j);
    let (mut kinds, mut before, mut spans, mut fuseds, mut texts) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut bound: Vec<usize> = Vec::new();
    let mut ts = TextState { held: Vec::new(), made: Vec::new(), extra: j.nslots, last: None, anti: Vec::new() };
    // Where the steps past the tail are one witness, as the device stages them: its part's place, and its step.
    let mut witness: Option<(usize, usize)> = None;
    let mut whole = true;
    let mut i = 0;
    while i < steps.len() {
        if witness.is_none() && i > 0 && witness_at(j, i, cut, &bound) {
            witness = Some((kinds.len(), i));
        }
        // A text step's parts (`text_step`, the device's staging of it), a negated first step's (`neg_first`), else
        // the step's part.
        let made = match if i == 0 { neg_first(j) } else { None }.or_else(|| text_step(j, i, &bound, &mut ts)) {
            Some(r) => r.map(|ps| ps.into_iter().map(|(k, n, t)| (k, n, None, t)).collect::<Vec<_>>()),
            None => part_at(j, i, &bound, &ts).map(|(k, n, f)| vec![(k, n, f, None)]),
        };
        let made = match made {
            Ok(p) => p,
            // The walk that offers its rows runs the witness; one that collects walks.
            Err(_) if witness.is_some() => {
                before.push(bound.clone());
                whole = false;
                break;
            }
            Err(e) => {
                REFUSED_AT.set(Some(i));
                return Err(e);
            }
        };
        if made.iter().all(|p| p.3.is_none()) {
            ts.last = None;
        }
        let mut span = 0;
        for (kind, n, fused, text) in made {
            before.push(bound.clone());
            kinds.push(kind);
            spans.push((i + span, n));
            fuseds.push(fused);
            texts.push(text);
            span += n;
        }
        for s in &steps[i..i + span] {
            bound.extend(binds_of(s));
        }
        // A made text's atom for its negated atoms (`Plan::anti`): bound as its text is, carried to them.
        for &(_, to) in &ts.anti {
            if !bound.contains(&to) {
                bound.push(to);
            }
        }
        i += span;
    }
    // A joined head term (`Term::Cat`, a dotted cat, as the walk's `cat`): a text made after the steps into a slot of
    // the class's own, named at the head as a made text is (`made_head`).
    let mut cat_head = Vec::new();
    for (col, t) in j.out.iter().enumerate() {
        let Term::Cat(a, b) = *t else { continue };
        if witness.is_some() || !whole {
            return Err("a joined head past a witness");
        }
        let to = ts.extra;
        ts.extra += 1;
        let (x, y) = (ts.op(Key::Slot(a)), ts.op(Key::Slot(b)));
        before.push(bound.clone());
        kinds.push(Kind::MadeText);
        spans.push((steps.len() - 1, 0));
        fuseds.push(None);
        texts.push(Some(TextPart::Made { x, make: TMake::Cat { dot: true, y }, to, found: false, none: false }));
        ts.made.push(to);
        bound.push(to);
        cat_head.push((col, to));
    }
    if ts.extra > SLOTS {
        return Err("its size");
    }
    let mut made_head: Vec<usize> = ts.made.iter().copied().filter(|&x| j.out.iter().any(|t| matches!(*t, Term::Slot(s) if s == x))).collect();
    made_head.extend(cat_head.iter().map(|&(_, s)| s));
    let c = if let Some((p, w)) = witness {
        // Its part's slots bound before it, its first step (the rest its probes), no program. A part between the
        // tail and it that makes more than a row a binding (an atom that binds) makes the same head row again for
        // each: the walk's one witness starts at the tail. Such a class has no cut (`cut` none), as below: offering, it
        // runs its whole chain, and the head's dedup drops the rows made again (`Plan::kinds`). The data layer's
        // `demand_p50_rr_h_cover`, a probe of `p50_reset` past its tail, made 1,810 rows for the walk's 844.
        let more = spans[..p].iter().zip(&kinds[..p]).any(|(&(i, _), k)| i >= cut && matches!(k, Kind::Scan | Kind::Probe | Kind::ViewScan | Kind::ViewJoin));
        let cut = [&kinds[..p], &[Kind::Witness][..]].concat();
        if !whole {
            before.truncate(p + 1);
            spans.truncate(p);
            fuseds.truncate(p);
            texts.truncate(p);
            spans.push((w, 1));
            fuseds.push(None);
            texts.push(None);
        }
        Chain { kinds: whole.then_some(kinds), cut: (!more).then_some(cut), before, steps: spans, fused: fuseds, texts, made_head, cat_head, anti: ts.anti }
    } else {
        // Past the tail one witness: its parts each make at most one row a binding (a filter, a map, a semi- or
        // anti-join, an aggregate, a lookup), so the walk's first row made ends nothing they would make; a last step there that
        // binds its own part, a semi-join. A part past it that makes more (an atom that binds, not last), walks.
        let mut k = kinds.clone();
        let mut one = true;
        for (p, &(i, span)) in spans.iter().enumerate().filter(|&(_, &(i, _))| i >= cut) {
            match k[p] {
                // A last probe, with the filter after it fused: a semi-join whose match passes it (`RowProg::filters`),
                // counted as the walk's fused probe (`ProbeSetup::exists`): its every match, then a row out a binding.
                // One filter: what the walk counts of it is the part's rows out.
                Kind::Probe if i + span == steps.len() && i > 0 && span <= 2 => k[p] = Kind::Semi,
                Kind::ViewJoin if span == 1 && i + 1 == steps.len() && i > 0 => k[p] = Kind::ViewSemi,
                // A lookup (`JoinRule::lookups`: its key measured to name at most one row) makes at most a row a binding.
                Kind::Probe if span == 1 && j.lookups.get(i).copied().unwrap_or(false) => {}
                Kind::Scan | Kind::Probe | Kind::ViewScan | Kind::ViewJoin => one = false,
                Kind::Split if !matches!(steps[i], Step::Split { last: true, .. }) => one = false,
                _ => {}
            }
        }
        // A joined head's text is made of the binding's every slot: the offering walk (its last step a semi-join) walks
        // where a step lies past the tail; with none there, every row the walk makes it offers, as the class does.
        let past = spans.iter().any(|&(i, span)| i >= cut && span > 0);
        let cut = one.then_some(k).filter(|_| cat_head.is_empty() || !past);
        Chain { kinds: Some(kinds), cut, before, steps: spans, fused: fuseds, texts, made_head, cat_head, anti: ts.anti }
    };
    Ok(c)
}

/// Whether `j`'s steps from `i` are one witness as the device stages them (`device::witness_stage`, decision 0277),
/// `bound` the slots bound before `i`: past the tail (`tail`), an atom over an input that binds slots, then at most
/// `WITNESS_PROBES` atoms (or negated atoms), keyed by slots bound before `i`, constants or the first atom's columns;
/// none with a fused program, each within a stage's keys and tests, an input read where the device reads it
/// (`device_readable`). A probe may read a relation of the component (a delta, or its rows so far): the class reads it
/// by its key-led order as any probe does (`witness_read`'s `key_led`), and the device's class has no witness part.
/// The dead-code program's `flow0(m)` past its tail binds `$pn` by `dead_traits`, then tests `flow_dispatch`, a
/// relation of its own recursion. `cut`: the rule's tail (`tail`), asked once by the chain, not a step (its head's
/// slots listed again each time: a third of the chain's cost, made for each rule run).
fn witness_at(j: &JoinRule, i: usize, cut: usize, bound: &[usize]) -> bool {
    if i < cut {
        return false;
    }
    let Step::Atom { src: Src::In(rel, ix), neg: false, keys, binds, tests } = &j.steps[i] else { return false };
    let rest = &j.steps[i + 1..];
    if binds.is_empty() || j.device_fused_at(i).is_some() || rest.len() > super::WITNESS_PROBES || keys.len() > super::STAGE_KEYS || tests.len() > super::STAGE_TESTS {
        return false;
    }
    if super::device_readable(j.src_in(rel, ix).0, keys.len(), false).is_err() {
        return false;
    }
    rest.iter().enumerate().all(|(m, st)| {
        let Step::Atom { src: ps, keys: bk, tests: bt, .. } = st else { return false };
        j.device_fused_at(i + 1 + m).is_none()
            && bk.len() <= super::STAGE_KEYS
            && bt.len() <= super::STAGE_TESTS
            && match ps {
                Src::In(r, rx) => super::device_readable(j.src_in(r, rx).0, bk.len(), false).is_ok(),
                Src::Delta(_) | Src::Full(_) | Src::FullMulti(..) => true,
            }
            && bk.iter().all(|&(_, k)| match k {
                Key::Slot(x) => bound.contains(&x) || binds.iter().any(|&(_, b)| b == x),
                Key::Const(_) => true,
            })
    })
}

/// The texts a chain's steps so far hold (`text_step`): the held cats (a slot's two parts and whether dotted, read
/// where they are read, the device's `deferred`), the slots holding a made text (their places in the run's book, the
/// device's arena texts), the next slot of the class's own (past the rule's: a made text compared, not bound), and
/// the slot the part just before made a text into (a `TextIs` reads it there).
struct TextState {
    held: Vec<(usize, (Key, Key, bool))>,
    made: Vec<usize>,
    extra: usize,
    last: Option<usize>,
    /// Each made text a negated atom reads and the slot of the atom it is (`Plan::anti`).
    anti: Vec<(usize, usize)>,
}

impl TextState {
    fn held(&self, x: usize) -> Option<(Key, Key, bool)> {
        self.held.iter().find(|&&(s, _)| s == x).map(|&(_, h)| h)
    }
    fn is_made(&self, x: usize) -> bool {
        self.made.contains(&x)
    }
    /// Whether slot `x` holds a text no symbol is (a held cat's or a made text).
    fn texty(&self, x: usize) -> bool {
        self.is_made(x) || self.held(x).is_some()
    }
    /// Key `k` as a text part reads it.
    fn op(&self, k: Key) -> TOp {
        match k {
            Key::Slot(x) if self.is_made(x) => TOp::Made(x),
            Key::Slot(x) => match self.held(x) {
                Some((a, b, dot)) => TOp::Cat(a, b, dot),
                None => TOp::Sym(k),
            },
            Key::Const(_) => TOp::Sym(k),
        }
    }
    fn mentions_text(&self, step: &Step) -> bool {
        // An atom reads a made text's atom from a slot of its own (`Plan::anti`).
        let anti = |x: usize| matches!(step, Step::Atom { .. }) && self.anti.iter().any(|a| a.0 == x);
        self.made.iter().chain(self.held.iter().map(|(s, _)| s)).any(|&x| step.mentions(x) && !anti(x))
    }
}

/// A text made of two names (`cat`'s, dotted; `str_concat`'s, not), unless it is bound already: its slot, its two
/// parts, whether it binds, and whether dotted (the device's `joined`).
fn joined(step: &Step) -> Option<(usize, Key, Key, bool, bool)> {
    match step {
        Step::Cat { out, a, b, bind } => Some((*out, *a, *b, *bind, true)),
        Step::Func { name, args, out, bind, .. } if name.as_str() == "str_concat" && args.len() == 2 => Some((*out, args[0], args[1], *bind, false)),
        _ => None,
    }
}

/// The literal text tests (the device's `literal_test`).
fn literal_test(op: &str) -> bool {
    matches!(op, "equals" | "prefix" | "suffix")
}

/// Whether `s` reads a held cat in slot `out` where it is (the device's `held_reader`): what the device holds a cat
/// for rather than make it.
fn held_reader(s: &Step, out: usize) -> bool {
    use crate::code_rule_dsl::logic::device::caps::{self, DeviceFn};
    let me = |k: &Key| matches!(k, Key::Slot(x) if *x == out);
    matches!(s, Step::Eq { .. } | Step::Ne { .. })
        || matches!(s, Step::Func { name, bind: true, .. } if matches!(name.as_str(), "str_cmp" | "rr_strlen"))
        || matches!(s, Step::Test { op, .. } if literal_test(op))
        || matches!(s, Step::Test { p, matcher: rerail_section::ArchivedOption::Some(_), .. } if !me(p))
        || matches!(s, Step::Func { name, args, bind: true, .. } if caps::device_fn(name) == Some(DeviceFn::RegexReplace) && args.len() == 3 && me(&args[0]) && !args[1..].iter().any(me))
        || matches!(s, Step::Func { name, args, bind: true, .. } if name.as_str() == "str_between" && args.len() == 3 && args[1..].iter().any(me) && !me(&args[0]))
        || joined(s).is_some_and(|(o, ..)| o != out)
}

/// Whether the class reads a held cat in slot `out` as `s` does: compared (`TextOp`), a cat's part, or a
/// `str_between`'s prefix or suffix (its operands).
fn held_read_here(s: &Step, out: usize) -> bool {
    matches!(s, Step::Eq { .. } | Step::Ne { .. })
        || matches!(s, Step::Test { op, .. } if literal_test(op))
        || matches!(s, Step::Func { name, args, bind: true, .. } if name.as_str() == "str_between" && args.len() == 3 && !matches!(args[0], Key::Slot(x) if x == out))
        || joined(s).is_some_and(|(o, ..)| o != out)
}

/// A text function a text part makes (`TMake`): `str_between`, `sql_replace`, `rr_to_string`, `zero_pad`, as the
/// device's `ROWTEXT` makes them (`text_function`), its text and number arguments.
fn made_fn(name: &str) -> Option<(usize, usize)> {
    use crate::code_rule_dsl::logic::device::caps::{self, DeviceFn, TextFn};
    match caps::device_fn(name)? {
        DeviceFn::Text { f: TextFn::StrBetween | TextFn::Replace | TextFn::ToString | TextFn::ZeroPad, texts, nums } => Some((texts, nums)),
        _ => None,
    }
}

/// A node's reads whose value is its text, of the node alone (`Source::node_read_ref`'s `Text`, or a `Value::Text`):
/// the class's `Kind::NodeText` reads each as the walk's `func_value` does, `rr_node_text_any`'s by its atom too.
const NODE_TEXT_READS: [&str; 10] = ["rr_node_text_any", "rr_node_text", "rr_node_value", "rr_node_str", "rr_node_name", "rr_node_comment", "rr_node_strprefix", "rr_node_t_text", "tree_digest_hex", "path_spelling"];

/// `name` as a node's text read (`NODE_TEXT_READS`), its `'static` name.
fn node_text_read(name: &str) -> Option<&'static str> {
    NODE_TEXT_READS.iter().copied().find(|&r| r == name)
}

/// A node's reads whose value is a number (`Source::node_read`'s `Value::Integer`), none of them a node's text
/// (`node_atom`'s) nor a path read off its atom where no batch is bound (`PATH_ATOM_READS`): the walk's `func_value`
/// gives each its source's `node_read_ref` as it is.
const NODE_NUMBER_READS: [&str; 7] = ["node_path", "path_node", "rr_node_order", "text_len", "indent", "line_text_len", "line_indent"];

/// Whether `step` is a node's number read (`NODE_NUMBER_READS`) of a bound node source (`texts`), no text kept for
/// it (`kept`), at most 8 arguments: the class's `Kind::Func` of `node_number_call`.
fn node_number_read(step: &Step) -> bool {
    matches!(step, Step::Func { name, args, texts, kept, .. }
        if texts.is_some() && kept.is_none() && NODE_NUMBER_READS.contains(&name.as_str()) && !crate::code_rule_dsl::facts::vtab::syntax::PATH_ATOM_READS.contains(&name.as_str()) && !args.is_empty() && args.len() <= 8)
}

/// Whether `step` is a function the class computes as the walk does (`Kind::Func`): one of known signature
/// (`strings::functions::signature`), at most 8 arguments, not a node's read (its `texts`), not one a filter
/// computes (`arith_of`), a text part makes (`made_fn`), or a cat is (`joined`).
fn generic_fn(step: &Step) -> bool {
    use crate::code_rule_dsl::logic::strings::functions::signature;
    matches!(step, Step::Func { name, kinds, args, texts, .. }
        if texts.is_none() && args.len() <= 8 && kinds.len() == args.len() && signature(name).is_some() && made_fn(name).is_none())
        && arith_of(step).is_none()
        && joined(step).is_none()
}

/// Why the class cannot read slot `x`'s made text as each step after step `i` reads it (none: it can): a cat of
/// it, a text function of it, a comparison of it (`text_step` checks the form of each). The head reads it as its
/// atom (`Out::Made`).
fn made_readers(j: &JoinRule, i: usize, x: usize) -> Result<(), &'static str> {
    made_readers_but(j, i, x, false)
}

/// `made_readers`, an atom keyed by it (negated or not) read too where `atoms` (its key the atom it is, else
/// `NO_ATOM`, which no relation holds: `Plan::anti`).
fn made_readers_but(j: &JoinRule, i: usize, x: usize, atoms: bool) -> Result<(), &'static str> {
    for s in j.steps[i + 1..].iter().filter(|s| s.mentions(x)) {
        let ok = match s {
            Step::Atom { binds, .. } if atoms => binds.iter().all(|&(_, y)| y != x),
            Step::Eq { .. } | Step::Ne { .. } => true,
            Step::Test { op, p, .. } if literal_test(op) => !matches!(p, Key::Slot(y) if *y == x),
            // Any other test reads its texts from the book (`TextPart::Test`).
            Step::Test { .. } => true,
            _ if joined(s).is_some() => true,
            Step::Func { name, .. } if made_fn(name).is_some() => true,
            // Read as a text argument, from the book (`TextPart::Func`'s `made`).
            Step::Func { kinds, args, out, .. } if generic_fn(s) => {
                *out != x && args.iter().zip(kinds.iter()).all(|(a, k)| !matches!(a, Key::Slot(y) if *y == x) || *k == crate::code_rule_dsl::logic::strings::functions::Kind::Text)
            }
            _ => false,
        };
        if !ok {
            return Err("a made text read otherwise than as a text");
        }
    }
    Ok(())
}

/// A negated atom's key `k` (`Plan::anti`): a made text's slot read as the slot of the atom it is.
fn anti_key(anti: &[(usize, usize)], k: Key) -> Key {
    match k {
        Key::Slot(x) => Key::Slot(anti.iter().find(|a| a.0 == x).map_or(x, |a| a.1)),
        k => k,
    }
}

/// Step `i`'s parts where it makes or compares texts, as the device stages it (`device::compile`'s cats, text
/// functions and comparisons of texts), `bound` the slots bound before it and `ts` the texts the steps before hold:
/// `None` where it is no such step. A cat read only as text is held (`Pass`); one read otherwise, a text function,
/// and a cat of a made text are made (`MadeText`), compared with a bound slot where not bound (a slot of the class's
/// own, then `TextIs`); a comparison of a held cat is `TextOp`. Why none: a form the device has none of, or the class.
fn text_step(j: &JoinRule, i: usize, bound: &[usize], ts: &mut TextState) -> Option<Result<Vec<(Kind, usize, Option<TextPart>)>, &'static str>> {
    let step = &j.steps[i];
    let unbound = |k: &Key| matches!(k, Key::Slot(x) if !bound.contains(x));
    let in_head = |x: usize| j.out.iter().any(|t| matches!(*t, Term::Slot(s) if s == x));
    let finds = |bind: bool| bind && j.probes.get(i).is_some_and(|p| p & super::PROBE_OUT != 0);
    // A made text, compared with bound slot `out` (`bind` false): into a slot of the class's own, then compared.
    let made = |ts: &mut TextState, x: TOp, make: TMake, out: usize, bind: bool| -> Result<Vec<(Kind, usize, Option<TextPart>)>, &'static str> {
        if bind {
            let found = finds(true);
            let mut parts = Vec::with_capacity(2);
            if !found {
                if made_readers(j, i, out).is_err() {
                    // Read by an atom's key too (reach_edges' `probe1-exists` by a cat compared by `ne` first): its
                    // atom, else `NO_ATOM`, into a slot of the class's own first, which the atoms' keys read
                    // (`Plan::anti`), as a node's text's is.
                    made_readers_but(j, i, out, true)?;
                    let to = ts.extra;
                    ts.extra += 1;
                    ts.anti.push((out, to));
                    parts.push((Kind::MadeText, 0, Some(TextPart::Made { x, make, to, found: true, none: true })));
                }
                ts.made.push(out);
            }
            ts.last = Some(out);
            parts.push((Kind::MadeText, 1, Some(TextPart::Made { x, make, to: out, found, none: false })));
            return Ok(parts);
        }
        if ts.texty(out) {
            // Compared with a text no symbol is (a made text, a held cat): made into a slot of the class's own, then the
            // two texts compared (`TextOp`), as the walk compares the atoms of the two (equal where the texts are).
            let y = ts.op(Key::Slot(out));
            let to = ts.extra;
            ts.extra += 1;
            ts.made.push(to);
            ts.last = None;
            return Ok(vec![(Kind::MadeText, 0, Some(TextPart::Made { x, make, to, found: false, none: false })), (Kind::TextOp, 1, Some(TextPart::Op { x: TOp::Made(to), y, op: 0, keep: true, split: false }))]);
        }
        let to = ts.extra;
        ts.extra += 1;
        ts.made.push(to);
        ts.last = None;
        Ok(vec![(Kind::MadeText, 0, Some(TextPart::Made { x, make, to, found: false, none: false })), (Kind::TextIs, 1, Some(TextPart::Is { range: to, y: Key::Slot(out), keep: true }))])
    };
    if let Some((out, a, b, bind, dot)) = joined(step) {
        if i == 0 || unbound(&a) || unbound(&b) {
            return Some(Err("a cat of an unbound slot"));
        }
        let of_made = [a, b].iter().any(|k| matches!(*k, Key::Slot(x) if ts.texty(x)));
        let r = if of_made {
            let (x, y) = (ts.op(a), ts.op(b));
            made(ts, x, TMake::Cat { dot, y }, out, bind)
        } else if bind && !in_head(out) && j.steps[i + 1..].iter().filter(|s| s.mentions(out)).all(|s| held_reader(s, out) && held_read_here(s, out)) {
            // Held: read where it is read, from its parts (the device's `deferred`). One read otherwise (a function
            // of it) is made, below.
            ts.held.push((out, (a, b, dot)));
            ts.last = None;
            Ok(vec![(Kind::Pass, 1, None)])
        } else if bind {
            made(ts, TOp::Cat(a, b, dot), TMake::Copy, out, true)
        } else {
            if ts.texty(out) {
                return Some(Err("a cat compared with a text no symbol is"));
            }
            ts.last = None;
            Ok(vec![(Kind::TextOp, 1, Some(TextPart::Op { x: TOp::Cat(a, b, dot), y: TOp::Sym(Key::Slot(out)), op: 0, keep: true, split: false }))])
        };
        return Some(r);
    }
    match step {
        // A node's text whole, read through the walk's node source (`Step::Func`'s `texts`).
        Step::Func { name, args, out, bind: true, texts, kept, .. } if texts.is_some() && let Some(read) = node_text_read(name.as_str()).filter(|&r| r == "rr_node_text_any" || kept.is_none()) => {
            let [Key::Slot(from)] = args[..] else { return Some(Err("a node's text of a constant")) };
            if !bound.contains(&from) || ts.texty(from) {
                return Some(Err("a node's text of an unbound slot or a text"));
            }
            let found = finds(true);
            let mut parts = Vec::with_capacity(2);
            if !found {
                if made_readers(j, i, *out).is_err() {
                    // Read by a negated atom too: its atom, else `NO_ATOM`, into a slot of the class's own first, which
                    // the negated atoms' keys read (`anti_step`).
                    if let Err(e) = made_readers_but(j, i, *out, true) {
                        return Some(Err(e));
                    }
                    let to = ts.extra;
                    ts.extra += 1;
                    ts.anti.push((*out, to));
                    parts.push((Kind::NodeText, 0, Some(TextPart::Node { from, to, found: true, none: true, read })));
                }
                ts.made.push(*out);
            }
            ts.last = Some(*out);
            parts.push((Kind::NodeText, 1, Some(TextPart::Node { from, to: *out, found, none: false, read })));
            Some(Ok(parts))
        }
        // A node's text whole compared with bound slot `out` (the walk's test of its atom, no row where it has none):
        // read into a slot of the class's own, then compared with the symbol (`TextIs`) or the text (`TextOp`) there.
        Step::Func { name, args, out, bind: false, texts, kept, .. } if texts.is_some() && let Some(read) = node_text_read(name.as_str()).filter(|&r| r == "rr_node_text_any" || kept.is_none()) => {
            let [Key::Slot(from)] = args[..] else { return Some(Err("a node's text of a constant")) };
            if !bound.contains(&from) || ts.texty(from) {
                return Some(Err("a node's text of an unbound slot or a text"));
            }
            let cmp = if ts.texty(*out) {
                (Kind::TextOp, 1, Some(TextPart::Op { x: TOp::Made(ts.extra), y: ts.op(Key::Slot(*out)), op: 0, keep: true, split: false }))
            } else {
                (Kind::TextIs, 1, Some(TextPart::Is { range: ts.extra, y: Key::Slot(*out), keep: true }))
            };
            let to = ts.extra;
            ts.extra += 1;
            ts.made.push(to);
            ts.last = None;
            Some(Ok(vec![(Kind::NodeText, 0, Some(TextPart::Node { from, to, found: false, none: false, read })), cmp]))
        }
        Step::Func { name, kinds, args, out, bind, .. } if made_fn(name).is_some() => {
            use crate::code_rule_dsl::logic::strings::functions::Kind as Of;
            let (nt, nn) = made_fn(name).expect("a made text's function");
            if i == 0 || args.len() != nt + nn || args.iter().any(unbound) || kinds.len() != args.len() || kinds[..nt].iter().any(|k| *k != Of::Text) || kinds[nt..].iter().any(|k| *k != Of::Number) {
                return Some(Err("a text function of other arguments"));
            }
            if args[nt..].iter().any(|k| matches!(*k, Key::Slot(x) if ts.texty(x))) {
                return Some(Err("a text function of a text where a number is"));
            }
            let make = match name.as_str() {
                "str_between" => TMake::Between { y: ts.op(args[1]), z: ts.op(args[2]) },
                "sql_replace" if args[1..].iter().any(|k| matches!(*k, Key::Slot(x) if ts.texty(x))) => return Some(Err("a replacement of made texts")),
                "sql_replace" => TMake::LitReplace { y: args[1], z: args[2] },
                "rr_to_string" => TMake::Digits { n: args[0], width: None },
                _ => TMake::Digits { n: args[0], width: Some(args[1]) },
            };
            let x = if nt > 0 { ts.op(args[0]) } else { TOp::Sym(Key::Const(0)) };
            Some(made(ts, x, make, *out, *bind))
        }
        Step::Eq { a, b } | Step::Ne { a, b } if [a, b].iter().any(|k| matches!(**k, Key::Slot(x) if ts.texty(x))) => {
            let keep = matches!(step, Step::Eq { .. });
            let r = match (*a, *b) {
                // The text the part before made, compared with a symbol.
                (Key::Slot(x), y) if ts.is_made(x) => {
                    if ts.last != Some(x) || matches!(y, Key::Slot(s) if ts.texty(s)) {
                        Err("a made text compared apart from its making")
                    } else {
                        Ok(vec![(Kind::TextIs, 1, Some(TextPart::Is { range: x, y, keep }))])
                    }
                }
                (x, y) => Ok(vec![(Kind::TextOp, 1, Some(TextPart::Op { x: ts.op(x), y: ts.op(y), op: 0, keep, split: false }))]),
            };
            ts.last = None;
            Some(r)
        }
        // A literal text test of a bound pattern, or of a held or made text (the device's `TEXTOP`): its patterns X,
        // its subject Y. A pattern made by the rule is none the device reads.
        Step::Test { op, s: subj, p, want, .. } if literal_test(op) && (matches!(p, Key::Slot(_)) || [subj, p].iter().any(|k| matches!(**k, Key::Slot(x) if ts.texty(x)))) => {
            ts.last = None;
            if i == 0 || unbound(subj) || unbound(p) {
                return Some(Err("a text test of an unbound slot"));
            }
            if matches!(*p, Key::Slot(x) if ts.is_made(x)) {
                return Some(Err("a text test of a made pattern"));
            }
            let o = match &**op {
                "equals" => 0,
                "prefix" => 1,
                _ => 2,
            };
            Some(Ok(vec![(Kind::TextOp, 1, Some(TextPart::Op { x: ts.op(*p), y: ts.op(*subj), op: o, keep: *want, split: true }))]))
        }
        // Any other text test (a pattern, a regex: the walk's `strings::test`, its matcher where it has one), its
        // subject and pattern the row's values, a made text's read from the book.
        Step::Test { op, s: subj, p, .. } if i > 0 && !(literal_test(op) && (matches!(p, Key::Slot(_)) || [subj, p].iter().any(|k| matches!(**k, Key::Slot(x) if ts.texty(x))))) => {
            ts.last = None;
            if unbound(subj) || unbound(p) {
                return Some(Err("a text test of an unbound slot"));
            }
            let mut made = 0u8;
            for (k, a) in [subj, p].into_iter().enumerate() {
                let Key::Slot(x) = *a else { continue };
                if ts.held(x).is_some() {
                    return Some(Err("a text test of a held cat"));
                }
                if ts.is_made(x) {
                    made |= 1 << k;
                }
            }
            Some(Ok(vec![(Kind::Func, 1, Some(TextPart::Test { made }))]))
        }
        // A string join (the walk's `Step::StrJoin`): its probe's matches joined into a made text.
        Step::StrJoin { keys, out, bind, .. } if i > 0 => {
            ts.last = None;
            if keys.iter().any(|(_, k)| unbound(k) || matches!(*k, Key::Slot(x) if ts.texty(x))) {
                return Some(Err("a string join keyed by an unbound slot or a text"));
            }
            if !*bind {
                if ts.texty(*out) {
                    return Some(Err("a string join compared with a text no symbol is"));
                }
                return Some(Ok(vec![(Kind::Func, 1, Some(TextPart::StrJoin { to: *out, test: true }))]));
            }
            if let Err(e) = made_readers(j, i, *out) {
                return Some(Err(e));
            }
            ts.made.push(*out);
            ts.last = Some(*out);
            Some(Ok(vec![(Kind::Func, 1, Some(TextPart::StrJoin { to: *out, test: false }))]))
        }
        // A node's number (`node_number_read`: `@node_path`), read as the walk's `func_value` reads it: its source's
        // `node_read_ref`, an integer, none no row. Its value a number, compared or bound.
        Step::Func { args, out, bind, .. } if i > 0 && node_number_read(step) => {
            if args.iter().any(unbound) {
                return Some(Err("a function of an unbound slot"));
            }
            if args.iter().any(|a| matches!(*a, Key::Slot(x) if ts.held(x).is_some() || ts.is_made(x))) {
                return Some(Err("a node read of a text"));
            }
            ts.last = None;
            if !*bind && ts.texty(*out) {
                return Some(Err("a function compared with a text no symbol is"));
            }
            Some(Ok(vec![(Kind::Func, 1, Some(TextPart::Func { to: *out, found: false, test: !*bind, made: 0 }))]))
        }
        // Any other function (`generic_fn`): its arguments the row's values, a made text's read from the book.
        Step::Func { name, kinds, args, out, bind, .. } if i > 0 && generic_fn(step) => {
            use crate::code_rule_dsl::logic::strings::functions::{signature, Kind as Of};
            if args.iter().any(unbound) {
                return Some(Err("a function of an unbound slot"));
            }
            let mut made = 0u8;
            for (k, (a, kind)) in args.iter().zip(kinds.iter()).enumerate() {
                let Key::Slot(x) = *a else { continue };
                if ts.held(x).is_some() {
                    return Some(Err("a function of a held cat"));
                }
                if ts.is_made(x) {
                    if *kind != Of::Text {
                        return Some(Err("a text function of a text where a number is"));
                    }
                    made |= 1 << k;
                }
            }
            let text = signature(name).is_some_and(|(_, _, k)| k == Of::Text);
            ts.last = None;
            if !*bind {
                if ts.texty(*out) {
                    return Some(Err("a function compared with a text no symbol is"));
                }
                return Some(Ok(vec![(Kind::Func, 1, Some(TextPart::Func { to: *out, found: text, test: true, made }))]));
            }
            let found = text && finds(true);
            if text && !found {
                if let Err(e) = made_readers(j, i, *out) {
                    return Some(Err(e));
                }
                ts.made.push(*out);
                ts.last = Some(*out);
            }
            Some(Ok(vec![(Kind::Func, 1, Some(TextPart::Func { to: *out, found, test: false, made }))]))
        }
        _ => None,
    }
}

/// A negated first step's parts, where step 0 is one (the walk's: the rest runs once a binding where no row of its
/// relation holds its key): a source of one row a binding (`Kind::Scan` of no step, its slots the binding's: no row
/// of a relation read), then the atom's anti-join (`Kind::Anti`, `Kind::ViewAnti`), keyed by the binding's slots and
/// constants. None where step 0 is no negated atom.
fn neg_first(j: &JoinRule) -> Option<Result<Vec<(Kind, usize, Option<TextPart>)>, &'static str>> {
    let Step::Atom { src, neg: true, keys, .. } = &j.steps[0] else { return None };
    if let Err(e) = probed_by(j, src, keys) {
        return Some(Err(e));
    }
    let kcols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
    let viewed = match src {
        Src::In(rel, ix) => super::device_viewed(j.src_in(rel, ix).0, &kcols, true, super::STAGE_KEYS),
        _ => false,
    };
    Some(Ok(vec![(Kind::Scan, 0, None), (if viewed { Kind::ViewAnti } else { Kind::Anti }, 1, None)]))
}

/// Step `i`'s part, `bound` the slots bound before it: its kind, how many steps it spans, and its fused program;
/// none of them reads a text `ts` holds (a filter's run stops before one). Why none: a step no part is of.
fn part_at(j: &JoinRule, i: usize, bound: &[usize], ts: &TextState) -> Result<(Kind, usize, Option<rowcode::Fused>), &'static str> {
    let steps = &j.steps;
    let step = &steps[i];
    if ts.mentions_text(step) {
        return Err("a made text read otherwise than as a text");
    }
    // The steps a filter's run or an atom's fused filters may take: up to the first that reads a held text.
    let stop = (i..steps.len()).find(|&k| ts.mentions_text(&steps[k])).unwrap_or(steps.len());
    // A fused program's fit to a record, its reads aside.
    let fits = |f: &rowcode::Fused, filter: bool| record_prog(f, &mut |x| Col::Col(x), &mut |_| Ok(Col::Const(0)), filter, &mut RowProg::default());
    Ok(match step {
            // Leading filters: a scan of the bindings (`Kind::Bindings`), its program theirs, each slot a column of the
            // binding's row (`run_into`: its value, or the preset constant).
            Step::Lt { .. } | Step::Eq { .. } | Step::Ne { .. } | Step::Doc { .. } | Step::DocOf { .. } | Step::In { .. } if i == 0 => {
                // The slots the filters read, the bindings' (a document's they bind aside).
                let lead = steps[..stop].iter().take_while(|s| matches!(s, Step::Lt { .. } | Step::Eq { .. } | Step::Ne { .. } | Step::Doc { .. } | Step::DocOf { .. } | Step::In { .. })).collect::<Vec<_>>();
                let made: Vec<usize> = lead.iter().filter_map(|s| match s { Step::DocOf { out, bind: true, .. } => Some(*out), _ => None }).collect();
                let slots: Vec<(usize, usize)> = (0..j.nslots).filter(|&x| !made.contains(&x) && lead.iter().any(|s| s.mentions(x))).map(|s| (s, s)).collect();
                let f = rowcode::fused(&slots, &steps[..stop], false, &[]).filter(|f| f.steps > 0).ok_or("a first filter with no row program")?;
                fits(&f, true)?;
                (Kind::Bindings, f.steps, Some(f))
            }
            Step::Scalar { src, keys, col, kind, out, bind, bound: limit, .. } if i > 0 => {
                // A sum past 64 bits is the walk's (its pending sum: the class leaves its run to the walk,
                // `Plan::sums`); a least or most joined back at its extreme reads its rows there
                // (`back_at_extreme`): it walks.
                if !matches!(kind, ScalarKind::Count | ScalarKind::Sum | ScalarKind::Min | ScalarKind::Max) || (*kind != ScalarKind::Count && col.is_none()) {
                    return Err("an aggregate other than a count, a sum, a least or a most");
                }
                // A bounded one (decision 0511) is a least or a most, folded on its bound's side (`AggSetup::bound`).
                if limit.is_some() && !matches!(kind, ScalarKind::Min | ScalarKind::Max) {
                    return Err("a bounded aggregate other than a least or a most");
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
            Step::Atom { src, neg, keys, binds, tests } => {
                probed_by(j, src, keys)?;
                // A first step that binds nothing is the walk's test: the rest runs once a binding if a row holds its
                // key. Its rows found by its keys alone, the first stands for them (`run_into`); one its tests or
                // filters choose among, or with no key, walks.
                if i == 0 && !*neg && binds.is_empty() && (keys.is_empty() || !tests.is_empty() || j.fused_at(0).is_some()) {
                    return Err("a first step's test of rows other than by its keys");
                }
                // As the device reads it: a view in place (`device_viewed`: `device_read`'s answer, asked without making a
                // row, so naming a part solves no axis), and a first join keyed by constants alone,
                // are its view parts' (`DeviceRead::viewed`, `first_by_consts`).
                let kcols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
                let viewed = match src {
                    Src::In(rel, ix) => super::device_viewed(j.src_in(rel, ix).0, &kcols, true, super::STAGE_KEYS),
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
                // A scan or a probe with no key of a view a range narrows reads the view's source's rows
                // (`scan_within`): the class's rows of the view are its source's (`Data::View`), the same where the
                // view reads every source row unfiltered (`whole`, no equalities); else it walks.
                if matches!(kind, Kind::Scan | Kind::Probe | Kind::Semi | Kind::Anti) && keys.is_empty() && j.ranges.get(i).copied().flatten().is_some() && matches!(src, Src::In(rel, _) if j.bound(rel).view.as_ref().is_some_and(|v| !v.whole() || !v.eqs.is_empty())) {
                    return Err("a view with no key a range narrows");
                }
                let fused = match kind {
                    Kind::Scan | Kind::Probe | Kind::ViewScan | Kind::ViewJoin => j.device_fused_at(i).map(std::borrow::Cow::into_owned),
                    _ => None,
                };
                if fused.as_ref().is_some_and(|f| i + 1 + f.steps > stop) {
                    return Err("a made text read otherwise than as a text");
                }
                if let Some(f) = &fused {
                    fits(f, false)?;
                }
                (kind, 1 + fused.as_ref().map_or(0, |f| f.steps), fused)
            }
            Step::Lt { .. } | Step::Eq { .. } | Step::Ne { .. } | Step::Doc { .. } | Step::DocOf { bind: false, .. } | Step::In { .. } if i > 0 => {
                // The filters over the bindings, every slot bound so far a column of its own (the device's).
                let mut slots: Vec<usize> = bound.iter().copied().filter(|&s| !ts.texty(s)).collect();
                slots.sort_unstable();
                slots.dedup();
                let slots: Vec<(usize, usize)> = slots.into_iter().map(|s| (s, s)).collect();
                let f = rowcode::fused(&slots, &steps[i..stop], false, &[]).filter(|f| f.steps > 0).ok_or("a filter with no row program")?;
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
            // A split (`split_each`): its whole bound, and the parts it does not bind (tested) bound or constants.
            Step::Split { whole, a, b, ka, kb, .. } if i > 0 => {
                let unbound = |k: &Key| matches!(k, Key::Slot(x) if !bound.contains(x));
                if unbound(whole) || (a.is_none() && unbound(ka)) || (b.is_none() && unbound(kb)) {
                    return Err("a split of an unbound slot");
                }
                (Kind::Split, 1, None)
            }
            Step::Let { .. } | Step::DocOf { bind: true, .. } if i > 0 => {
                // Consecutive binds of slots: one map, as many as a record binds.
                let n = steps[i..stop].iter().take(RECORD_MOST).take_while(|s| matches!(s, Step::Let { .. } | Step::DocOf { bind: true, .. })).count();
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
            if rel.view.is_none() && !keys.is_empty() && ix.ordered.is_none() && ix.chain.is_none() && !ix.keyed && !ix.blocked() && !(keys.len() == 1 && ix.by_value_kind()) && rel.len() > 0 {
                return Err("an input's probe by another index");
            }
            Ok(())
        }
        // The component's relation probed across its orders (`Rel::probe_at`), its key columns the keys': the class's
        // probe of it by its best order, every key checked (`ordered`), finds the same rows.
        Src::FullMulti(_, cols) if cols.len() == keys.len() && cols.iter().zip(keys).all(|(&c, &(k, _))| c == k) => Ok(()),
        Src::FullMulti(..) => Err("a probe by several orders of other columns than its keys'"),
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

/// The parts a class of `j` would be of (`shape_parts`), else those of its collecting walk (`chain`'s `all`, a walk
/// whose atom past its tail binds): the chain `join-lab gen-classes --unfit` builds where none is.
pub fn wanted_parts(j: &JoinRule) -> Result<Vec<&'static str>, &'static str> {
    let Chain { cut, kinds, .. } = chain(j)?;
    Ok(cut.or(kinds).ok_or("no chain of its parts")?.iter().map(|k| k.name()).collect())
}

impl Plan {
    /// Its parts as a profile names them: each kind of its collecting form with the steps it spans, then whether it
    /// has the form that offers (`cut`).
    pub(super) fn parts(&self) -> String {
        let all = self.all.as_deref().unwrap_or(&[]);
        let named: Vec<String> = all.iter().zip(&self.steps).map(|(k, &(i, n))| format!("{}@{i}+{n}", k.name())).collect();
        format!("{}; cut {}", named.join(","), self.cut.as_deref().map_or("none".to_owned(), |c| c.iter().map(|k| k.name()).collect::<Vec<_>>().join(",")))
    }
    /// Whether a part folds a sum: a sum past 64 bits is the walk's (its pending sum), so the class runs offering,
    /// not from a level's pairs, and leaves its run to the walk where one passes them (`run`'s `None`).
    pub(super) fn sums(&self) -> bool {
        self.sum
    }
    /// Its parts for a walk that collects (`collect`) or offers: one that offers with no cut takes every row (a
    /// joined head, made of every row's slots, aside).
    fn kinds(&self, collect: bool) -> Option<&[Kind]> {
        if collect { self.all.as_deref() } else { self.cut.as_deref().or(self.all.as_deref().filter(|_| self.cat_head.is_empty())) }
    }
    /// Its parts from a level's pairs, for a walk that collects (`collect`) or offers.
    fn paired_kinds(&self, collect: bool) -> Option<&[Kind]> {
        if collect { self.pall.as_deref() } else { self.pcut.as_deref().or(self.pall.as_deref().filter(|_| self.cat_head.is_empty())) }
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
    /// The walk's interner: its atoms' texts read where they lie (a run's directory of them), a made text the head
    /// reads interned by it.
    pub syms: &'a mut Interner,
    /// The walk's screen (decision 0488, `join_filter`), as the walk chose it (`screen_of`): its first step's rows
    /// selected by it, as the walk's are (`Screening::select`).
    pub screen: Option<&'a super::join_filter::JoinFilter>,
}

/// How a class runs over its bindings, the walk's entry forms: once; or for each binding (`each`, the check's too:
/// their slots, the values a binding at a time, how many), every binding in one run where its first step's rows are a
/// probe's (`First::ids_all`).
pub(super) enum Drive<'d> {
    Once,
    Each(&'d [usize], &'d mut dyn FnMut(&mut Vector<i64>, &mut [i64]) -> bool),
    Bindings(&'d [usize], &'d [i64], u64),
    /// `n` bindings of `ys` (their values `n` rows of `ys.len()`) run at once, where the class's first part is a scan
    /// of a probe by them (`First`): every binding's rows in one scan, each row with its binding's values (`BIND + k`
    /// place by place), so each later part takes a chunk of many bindings' rows, not one binding's row or two. Each
    /// head row made carries its binding's values after the head's terms (`run_join_batch` splits them by binding).
    /// Without such a first part, each binding is run in turn, as `Bindings`, its rows carrying its values the same.
    /// A closure's adjacency run a node at a time read `child` one key a call, 1,048,009 calls (`rf_in_annot`).
    Batch(&'d [usize], &'d [i64], u64),
}

/// Whether the class of `plan` runs where the walk would: its form for the walk's (a collecting walk's or not),
/// from a level's pairs (`paired`) or not, run once with no budget (`once`) or not. A view's scan first takes its rows
/// whole: it runs once (no binding's slots, no chunk a budget cuts at). A class with a sum runs offering, not from
/// a level's pairs (`Plan::sums`): where a sum passes 64 bits the walk runs after it, over the same rows.
pub(super) fn fits(plan: &Plan, collect: bool, paired: bool, once: bool) -> bool {
    let kinds = if paired { plan.paired_kinds(collect) } else { plan.kinds(collect) };
    kinds.is_some_and(|k| once || k[0] != Kind::ViewScan || plan.first_consts) && (!plan.sum || (!collect && !paired))
}

/// The profile's line of a class run's chain (`signature`): its runs and CPU under it, then its rows in and out and
/// its keys (`CHAIN_ROWS_IN`, `CHAIN_ROWS_OUT`, `CHAIN_KEYS`), each summed over the runs of the same signature.
pub const CHAIN: &str = "setfix.class chain: ";
pub const CHAIN_ROWS_IN: &str = "setfix.class chain rows in: ";
pub const CHAIN_ROWS_OUT: &str = "setfix.class chain rows out: ";
pub const CHAIN_KEYS: &str = "setfix.class chain keys: ";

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
    /// Candidates it passed over as repeats (`Ordered::repeat`): its bindings past them fewer than the walk's.
    pub repeats: u64,
    /// Whether a sum passed 64 bits (`AggSetup::over`): its binding's rows not made, the walk's to make.
    pub over: bool,
    /// Where it ran every row for a walk that offers with no cut (`Plan::kinds`), the rule's tail (`tail`): the walk's
    /// steps from it end at the first head row a binding makes, the class's take every row, so their counts there differ.
    pub uncut: Option<usize>,
    /// Whether its chain had no signature (`Unfit`): it ran nothing, the walk's to run.
    pub unfit: bool,
    /// A check's (`Mode::Check`): its signature and the layouts its atoms read, as a difference from the walk names them.
    pub diag: String,
}

/// The rule's class run over the walk's arguments, as the walk runs (`run_join_in_each_unframed`): its head rows
/// offered (or collected), the join's counts added as the walk's are, and its rows made (`n`) or the walk's error.
/// `None` where a sum passed 64 bits (`Plan::sums`): the walk is to run after it, under the same budget (what the
/// class spent not handed back); or where its chain has no signature (`Unfit`): it ran nothing, the walk runs.
pub(super) fn run(plan: &Plan, a: Args<'_, '_>, limit: Option<&Limit>, limited: Option<&mut Limited>, drive: Drive<'_>) -> Result<Option<u64>> {
    let (j, collecting) = (a.j, a.collect.is_some());
    let made = run_into(plan, a, collecting, false, limit, drive)?;
    if made.unfit {
        return Ok(None);
    }
    j.class_runs.add(1);
    j.classed.add(1);
    j.class_work.add(made.work);
    j.class_repeats.add(made.repeats);
    for (c, m) in j.counts.iter().zip(&made.counts) {
        c[0].add(m[0]);
        c[1].add(m[1]);
    }
    if made.over {
        return Ok(None);
    }
    if let (Some(l), Some(spent)) = (limited, made.spent) {
        l.spent = Some(spent);
    }
    Ok(Some(made.n))
}

/// The rule's class run aside (the check's), in the form of a walk that collects (`collecting`) or not: its rows
/// kept, none offered or collected, the join's counts untouched.
pub(super) fn run_aside(plan: &Plan, a: Args<'_, '_>, collecting: bool, only: Option<&Rows0>, drive: Drive<'_>) -> Result<Made> {
    let limit = only.map(|o| Limit { budget: u64::MAX, only: Some((0, o.clone())) });
    run_into(plan, a, collecting, true, limit.as_ref(), drive)
}

/// The walk's screen for `j` (decision 0488, `JoinFilter::choose`), chosen as the walk chooses it, and whether the
/// class takes it: one that selects the first step's rows (`Screening::select`, a scan with no key) is the class's
/// too; one asked a binding at a time (a negated probe's, or past a first step with a key) is the walk's alone.
pub(super) fn screen_of(j: &JoinRule, store: &Store, unscreened: bool) -> (Option<super::join_filter::JoinFilter>, bool) {
    if unscreened {
        return (None, true);
    }
    let screen = super::join_filter::JoinFilter::choose(j, store);
    let fits = screen.as_ref().is_none_or(|f| f.scan_col().is_some() && matches!(&j.steps[0], Step::Atom { keys, .. } if keys.is_empty()));
    (screen, fits)
}

/// Whether the class runs under `limit`: its rows restricted, if at all, at its first step (a later step's rows
/// restricted walk).
pub(super) fn takes(limit: Option<&Limit>) -> bool {
    limit.is_none_or(|l| l.only.as_ref().is_none_or(|o| o.0 == 0))
}

/// A directory of the arena's runs (`AtomsDir`) and their blocks, held while a run reads its atoms' texts.
type MadeTextsDir = Rc<(rerail_blocks::atoms::AtomsDir, Vec<(rerail_blocks::atoms::Run, Arc<rerail_blocks::block::Block>)>)>;

thread_local! {
    /// The thread's last directory of an arena's runs, by the arena (weakly: its address no other's while kept, the
    /// arena not kept alive) and its count of atoms then: read again while no atom has been added since.
    static MADE_TEXTS_DIR: RefCell<Option<(std::sync::Weak<crate::content_store::atoms::Atoms>, usize, MadeTextsDir)>> = const { RefCell::new(None) };
}

/// The directory of `atoms`' runs as they are now, for a run's made texts: the thread's last where no atom has been
/// added since it was made. Made a run, a block of four pages and more mapped and each run's block and descriptor
/// found: `imported_module`'s 12 runs spent 33 ms outside every step, its walk 34 ms in all.
fn made_texts_dir(atoms: &Arc<crate::content_store::atoms::Atoms>) -> MadeTextsDir {
    let n = atoms.len();
    if let Some(d) = MADE_TEXTS_DIR.with(|c| c.borrow().as_ref().filter(|(a, m, _)| std::ptr::eq(a.as_ptr(), Arc::as_ptr(atoms)) && *m == n).map(|(_, _, d)| Rc::clone(d))) {
        return d;
    }
    let _dir = crate::code_rule_dsl::logic::profile::span(|| "class: made texts' directory".to_owned());
    let runs = atoms.runs();
    if crate::code_rule_dsl::prof::on() {
        crate::code_rule_dsl::prof::count_named_args(format_args!("class: made texts' directory runs"), runs.len());
    }
    let dir = rerail_blocks::atoms::AtomsDir::new(&runs.iter().map(|(r, _)| *r).collect::<Vec<_>>());
    let d = Rc::new((dir, runs));
    MADE_TEXTS_DIR.with(|c| *c.borrow_mut() = Some((Arc::downgrade(atoms), n, Rc::clone(&d))));
    d
}

/// The class's refusal of a run (`Made::unfit`): a part whose data no form of its reads, counted under
/// `class::UNFIT` with why, before any row is made; the walk's to run.
fn unfit(j: &JoinRule, store: &Store, why: &str) -> Result<Made> {
    if crate::code_rule_dsl::prof::on() {
        crate::code_rule_dsl::prof::count_named_args(format_args!("{}{why} :: {}", rerail_join_classes::class::UNFIT, super::spec_line(j, store)), 1);
    }
    Ok(Made { n: 0, counts: Vec::new(), work: 0, aside: None, ends: Vec::new(), spent: None, repeats: 0, over: false, uncut: None, unfit: true, diag: String::new() })
}

/// Whether a row program reads a document (`Read::doc`): a based cell's document is its chunk's cells', which no
/// form reads yet.
fn reads_docs(p: &RowProg) -> bool {
    p.cols.iter().chain(&p.pars).any(|r| r.doc) || p.binds.iter().any(|(b, _)| matches!(b, Bind::Read(r) if r.doc))
}

/// Source `src`'s rows where they lie, as a class reads them (`join_site`'s plain data, filled here with views of
/// what the store holds, nothing copied): its relation's parts (`Segs`, each part's own column readers), its rows
/// `lo..hi` (a delta's, or all), its dead rows, the wave a delta's order runs are of, and its component relation.
/// `Err`, why not: a view's rows, which no form reads yet.
#[allow(clippy::type_complexity)]
fn rel_rows<'a>(j: &'a JoinRule, store: &'a Store, src: &'a Src) -> std::result::Result<(Segs<'a>, u32, u32, SiteDead<'a>, Option<u32>, Option<&'a Rel>), &'static str> {
    let segs = |rows: &'a FactRows| rows.segs().fold(Segs::new(), |s, (first, row, cols)| s.part_read(first, row, cols));
    let comp = |rel: &'a Rel| SiteDead::leveled(&rel.dead[..], &rel.level[..], rel.cap);
    Ok(match src {
        Src::Delta(r) => {
            let rel = &store.rels[*r];
            (segs(&rel.data), rel.lo as u32, rel.hi as u32, comp(rel), Some(rel.wave), Some(rel))
        }
        Src::Full(r) | Src::FullMulti(r, _) => {
            let rel = &store.rels[*r];
            (segs(&rel.data), 0, rel.n as u32, comp(rel), None, Some(rel))
        }
        Src::In(r, _) => {
            let rel = j.bound(r);
            if rel.view.is_some() {
                return Err("a view's rows: no form reads a view yet");
            }
            (segs(&rel.rows), 0, rel.len() as u32, SiteDead::bits(&rel.dead[..]), None, None)
        }
    })
}

/// The probe of step `src` by keys of the columns `kcols`, reading its columns `cols`, as a key-led order's one run
/// lies (`KeyLed`): the order the walk's probe takes (a component relation's best, `best_order`; an input's runs), its
/// one run of the probe's wave, led by every key; and the order's column after the keys (a range's, `Ranged`). `Err`,
/// why not: the form that would read it is not built yet.
fn key_led<'a>(j: &'a JoinRule, store: &'a Store, src: &'a Src, kcols: &[usize], cols: Vec<usize>) -> std::result::Result<(KeyLedRead<'a>, Option<usize>), &'static str> {
    if kcols.is_empty() {
        return Err("a probe of no key: no form reads every row a binding");
    }
    let (segs, _, _, dead, wave, comp) = rel_rows(j, store, src)?;
    let (ix, run) = match (src, comp) {
        (_, Some(rel)) => {
            let (ix, _) = best_order(&rel.idx, kcols).ok_or("a probe by no order: no form")?;
            if wave.is_none() && rel.indexed < rel.n {
                return Err("rows no order holds yet: no Runs form");
            }
            (ix, ix.key_led_run(wave).ok_or("an order of several runs, or hash-led: no Runs or HashLed form")?)
        }
        (Src::In(r, x), None) => {
            let (rel, ix) = j.src_in(r, x);
            let index = ix.runs(rel).ok_or("an input's probe by no order: no form")?;
            let run = index.key_led_run(None).ok_or("an order of several runs, or hash-led: no Runs or HashLed form")?;
            // The order's run holds every row of the input, as `cands::candidates`' read of it does.
            if run.ids.len() != rel.len() {
                return Err("an input's order holding other rows than the input's: no form");
            }
            (index, run)
        }
        _ => unreachable!("a component's source has its relation"),
    };
    let lead: Vec<usize> = ix.key_cols().iter().copied().take_while(|c| kcols.contains(c)).collect();
    if lead.len() != kcols.len() {
        return Err("keys its order leads with only some of: no form checks the rest");
    }
    let next = ix.key_cols().get(lead.len()).copied();
    let perm = lead.iter().map(|c| kcols.iter().position(|x| x == c).expect("a key column")).collect();
    Ok((KeyLedRead::new(run, lead, perm, cols, segs, dead), next))
}

/// The slots a probe's match carries: those bound before its step and the bindings', none a preset's.
fn carry_of(before: &[usize], bind_slots: &[usize], preset_of: &dyn Fn(usize) -> Option<i64>) -> Vec<usize> {
    before.iter().chain(bind_slots).copied().filter(|&s| preset_of(s).is_none()).fold(Vec::new(), |mut c, s| {
        if !c.contains(&s) {
            c.push(s);
        }
        c
    })
}

/// An aggregate's fold as its part numbers it.
fn fold_of(kind: ScalarKind) -> u32 {
    match kind {
        ScalarKind::Count => 0,
        ScalarKind::Sum => 1,
        ScalarKind::Min => 2,
        ScalarKind::Max => 3,
        _ => unreachable!("a planned aggregate's fold (`chain`)"),
    }
}

/// The probe of step `src` by the one key column `kcols` as the walk reads an input by value (`cands::candidates`:
/// a one-column key's value-keyed index in its block, `Csr::by_value`), read in place (`ByValue`), its columns `cols`;
/// `None` where the walk reads no such index.
fn by_value<'a>(j: &'a JoinRule, store: &'a Store, src: &'a Src, kcols: &[usize], cols: Vec<usize>) -> Option<ByValueRead<'a>> {
    let Src::In(r, x) = src else { return None };
    if kcols.len() != 1 {
        return None;
    }
    let (rel, ix) = j.src_in(r, x);
    if !ix.by_value_kind() || ix.cols.first() != kcols.first() {
        return None;
    }
    let index = ix.by_value_index(rel)?;
    let (segs, ..) = rel_rows(j, store, src).ok()?;
    Some(ByValueRead::new(index, cols, segs))
}

/// A witness's atom `src` read by its keys `keys` through its key-led run (`Search<KeyLed>` as a view's reader), its
/// rows those holding its tests; its columns its keys', then `reads`. `Err`, why not: as `key_led`'s.
fn witness_read<'a>(j: &'a JoinRule, store: &'a Store, src: &'a Src, keys: &[(usize, Key)], tests: &[(usize, usize)], reads: &[usize]) -> std::result::Result<KeyLedSearch<'a>, &'static str> {
    let (mut cols, prog) = prog_of(keys, &[], tests);
    for &c in reads {
        if !cols.contains(&c) {
            cols.push(c);
        }
    }
    let kcols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
    let (read, _) = key_led(j, store, src, &kcols, cols)?;
    Ok(KeyLedSearch(read.testing(prog.tests)))
}

/// The rows a run reads a window at a time at most, unbudgeted: its rows are offered after each (`HeadState::take`),
/// so a window's made rows are all it holds.
const WINDOW_MOST: u32 = 1 << 16;

/// A class run's signature (the design "Join Class Crates" §2, step c): its parts in its chain's order, each in the
/// form of the layout it reads as it lies, and its head's write; or the step a layout meets that no form of its part
/// reads (`Unfit`). A pure function of the rule's plan (`Plan`: its parts, their steps and programs), the layouts its
/// atoms read (each relation's orders and runs, as `key_led` and `scan_lay` find them, no row read) and the head's
/// planned order (`head_order`). The run then fills each part's data in the form named here.
struct Sig {
    sig: ClassSig,
    /// Each part's kind and steps (the first, how many): the plan's, a first atom read for each binding a scan of the
    /// bindings (`Kind::Bindings`, no step) then the atom's probe.
    kinds: Vec<Kind>,
    spans: Vec<(usize, usize)>,
    /// Whether its first part scans its bindings.
    bindings_first: bool,
}

/// What a signature reads of a run beyond its plan: how it is driven (`Drive`, once or for bindings `ys`), the slots
/// preset, whether it collects or sets its rows aside, a cut's rows left, the walk's screen, a level's pairs.
struct SigArgs<'a> {
    once: bool,
    ys: &'a [usize],
    preset: &'a [(usize, i64)],
    collecting: bool,
    collects: bool,
    limit: Option<&'a Limit>,
    screen: Option<&'a super::join_filter::JoinFilter>,
    paired: bool,
}

/// A first scan's layout for a later comparison's range of its column (`Ranged`), as the walk reads it under the range
/// (`cands::candidates`): an order of the relation that leads with the column, its one run (`Scan<Ranged>`: a
/// component's, `Rel::scan_within`; an input's index on the column, `index_then`); an input's rows laid in the
/// column's order (`Laid`: its ids narrowed, `cands::scan_within`); else every row (`Whole`).
enum ScanLay<'a> {
    Whole,
    Run(rerail_join_classes::parts::Run<'a>),
    Laid,
}

fn scan_lay<'a>(j: &'a JoinRule, store: &'a Store, src: &'a Src, c: usize) -> std::result::Result<ScanLay<'a>, &'static str> {
    match src {
        Src::Delta(r) | Src::Full(r) => {
            let rel = &store.rels[*r];
            let Some(ix) = rel.idx.iter().find(|ix| ix.cols.first() == Some(&c)) else { return Ok(ScanLay::Whole) };
            let wave = matches!(src, Src::Delta(_)).then_some(rel.wave);
            if wave.is_none() && rel.indexed < rel.n {
                return Err("a ranged scan's rows no order holds yet: no Runs form");
            }
            ix.key_led_run(wave).map(ScanLay::Run).ok_or("a ranged scan's order of several runs, or hash-led: no Runs or HashLed form")
        }
        Src::In(r, x) => {
            let (rel, ix) = j.src_in(r, x);
            if ix.then == Some(c) && let Some(index) = ix.runs(rel) {
                return index.key_led_run(None).map(ScanLay::Run).ok_or("a ranged scan's order of several runs, or hash-led: no Runs or HashLed form");
            }
            let n = rel.len() as u32;
            Ok(if rel.orders().within(&[c], 0, n) == [(0, n)] { ScanLay::Laid } else { ScanLay::Whole })
        }
        Src::FullMulti(..) => Ok(ScanLay::Whole),
    }
}

/// A range's ends (`Ranged`), its slots' values the preset's: `Err` where an end is a slot none presets.
type Ends = (usize, Option<(i64, bool)>, Option<(i64, bool)>);
fn range_ends(r: &Ranged, preset_of: &dyn Fn(usize) -> Option<i64>) -> std::result::Result<Ends, &'static str> {
    let end = |e: Option<(Key, bool)>| match e {
        None => Ok(None),
        Some((Key::Const(v), eq)) => Ok(Some((v, eq))),
        Some((Key::Slot(x), eq)) => preset_of(x).map(|v| Some((v, eq))).ok_or("a first scan's range of a slot no preset holds: no form"),
    };
    Ok((r.col, end(r.lo)?, end(r.hi)?))
}

/// Leading filters' program (`Kind::Bindings`) over the bindings' slots as columns, then the slots a binding binds
/// read from its row: its columns (each a slot) and program.
fn bindings_prog(f: &rowcode::Fused, val: &dyn Fn(Key) -> Val, bind_slots: &[usize]) -> (Vec<usize>, RowProg) {
    let mut cols: Vec<usize> = Vec::new();
    let mut prog = RowProg::default();
    {
        let cols = RefCell::new(&mut cols);
        let place = |c: usize| {
            let cols = &mut **cols.borrow_mut();
            Col::Col(cols.iter().position(|&x| x == c).unwrap_or_else(|| {
                cols.push(c);
                cols.len() - 1
            }))
        };
        let made = record_prog(f, &mut |c| place(c), &mut |k| Ok(match val(k) {
            Val::Const(v) => Col::Const(v),
            Val::Slot(s) => place(s),
        }), true, &mut prog);
        made.expect("a planned filter's program fits its record (`chain`)");
    }
    for &y in bind_slots {
        let p = cols.iter().position(|&x| x == y).unwrap_or_else(|| {
            cols.push(y);
            cols.len() - 1
        });
        prog.binds.push((Bind::Read(Read { src: Col::Col(p), doc: false }), y));
    }
    (cols, prog)
}

/// A filter's fused program over slots.
fn filter_prog(f: &rowcode::Fused, val: &dyn Fn(Key) -> Val) -> RowProg {
    let mut prog = RowProg::default();
    let made = record_prog(f, &mut Col::Slot, &mut |k| Ok(match val(k) {
        Val::Const(v) => Col::Const(v),
        Val::Slot(s) => Col::Slot(s),
    }), true, &mut prog);
    made.expect("a planned filter's program fits its record (`chain`)");
    prog
}

/// An atom's part's columns and program: its keys', binds' (a fused atom's its program's) and tests', its fused
/// program into them (a scan's parameters its own row's).
fn atom_prog(step: &Step, fused: Option<&rowcode::Fused>, val: &dyn Fn(Key) -> Val, scan: bool) -> (Vec<usize>, RowProg) {
    let Step::Atom { keys, binds, tests, .. } = step else { unreachable!("an atom's part is of an atom") };
    let (mut cols, mut prog) = prog_of(keys, if fused.is_some() { &[] } else { binds }, tests);
    if let Some(f) = fused {
        fuse_into(&mut cols, &mut prog, f, &|c| c, val, scan.then_some(&|_| None));
    }
    (cols, prog)
}

/// The run's signature (`Sig`), or why it has none (`Unfit`).
fn signature(plan: &Plan, j: &JoinRule, store: &Store, head: usize, a: &SigArgs<'_>) -> std::result::Result<Sig, Unfit> {
    let no = |step: usize, part: &'static str, why: &'static str| Err(Unfit { step, part, why });
    if !a.once && a.limit.is_some_and(|l| l.only.is_some()) {
        return no(0, "Scan", "the rows a cut left, for each value: no form");
    }
    if a.paired {
        return no(0, "Scan", "a level's pairs: no Pairs form");
    }
    let kinds = plan.kinds(a.collecting).expect("a class of the walk's form");
    let preset_of = |s: usize| a.preset.iter().find(|&&(p, _)| p == s).map(|&(_, v)| v);
    let val = |k: Key| match k {
        Key::Const(v) => Val::Const(v),
        Key::Slot(s) => preset_of(s).map_or(Val::Slot(s), Val::Const),
    };
    let spans = &plan.steps[..kinds.len()];
    let bindings_first = kinds[0] == Kind::Bindings
        || (kinds[0] == Kind::Scan && (!a.once || matches!(&j.steps[spans[0].0], Step::Atom { neg, keys, .. } if *neg || !keys.is_empty())));
    let bind_slots: Vec<usize> = a.ys.iter().copied().filter(|&y| preset_of(y).is_none()).collect();
    let (mut parts, mut ks, mut ss) = (Vec::with_capacity(kinds.len() + 1), Vec::with_capacity(kinds.len() + 1), Vec::with_capacity(kinds.len() + 1));
    let mut scan: Option<(u32, u32, &Src)> = None;
    for (q, &(i, span)) in spans.iter().enumerate() {
        let (mut kind, fused) = (kinds[q], plan.fused[q].as_ref());
        let step = &j.steps[i];
        if q == 0 && kind == Kind::Scan && bindings_first {
            parts.push(PartSig { part: "Scan", forms: vec![Form::Bindings] });
            ks.push(Kind::Bindings);
            ss.push((i, 0));
            kind = if matches!(step, Step::Atom { neg: true, .. }) { Kind::Anti } else { Kind::Probe };
        }
        ks.push(kind);
        ss.push((i, span));
        let forms = match kind {
            Kind::Bindings => {
                let (cols, prog) = bindings_prog(fused.expect("leading filters' program"), &val, &bind_slots);
                if reads_docs(&prog) {
                    return no(i, "Scan", "a leading filter's document read: no form reads a chunk's cells");
                }
                if cols.iter().any(|&c| preset_of(c).is_none() && !a.ys.contains(&c)) {
                    return no(i, "Scan", "a leading filter of a slot no binding binds: no form");
                }
                vec![Form::Bindings]
            }
            Kind::Filter if fused.is_none() => Vec::new(),
            Kind::Filter => {
                if reads_docs(&filter_prog(fused.expect("a filter's program"), &val)) {
                    return no(i, "Filter", "a filter's document read: no form reads a chunk's cells");
                }
                Vec::new()
            }
            Kind::Map => {
                if j.steps[i..i + span].iter().any(|s| matches!(s, Step::DocOf { bind: true, .. })) {
                    return no(i, "Map", "a map's document read: no form reads a chunk's cells");
                }
                Vec::new()
            }
            Kind::Pass | Kind::MadeText | Kind::TextIs | Kind::TextOp => Vec::new(),
            Kind::Agg => {
                let &Step::Scalar { ref src, ref keys, col, kind: fold, bound, .. } = step else { unreachable!("an aggregate's part") };
                let kcols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
                if by_value(j, store, src, &kcols, kcols.clone()).is_some() {
                    parts.push(PartSig { part: kind.name(), forms: vec![Form::ByValue] });
                    continue;
                }
                let next = match key_led(j, store, src, &kcols, kcols.clone()) {
                    Ok((_, next)) => next,
                    Err(why) => return no(i, "Agg", why),
                };
                let ranged = bound.is_some() && col.is_some_and(|c| next == Some(c)) && matches!(fold, ScalarKind::Min | ScalarKind::Max);
                vec![if ranged { Form::Ranged } else { Form::SearchKeyLed }]
            }
            Kind::Witness => {
                let Step::Atom { src, keys, tests, .. } = step else { unreachable!("a witness's first step an atom (`witness_at`)") };
                for st in &j.steps[i + 1..] {
                    let Step::Atom { src: ps, keys: pk, tests: pt, .. } = st else { unreachable!("a witness's probes atoms (`witness_at`)") };
                    if let Err(why) = witness_read(j, store, ps, pk, pt, &[]) {
                        return no(i, "Witness", why);
                    }
                }
                if let Err(why) = witness_read(j, store, src, keys, tests, &[]) {
                    return no(i, "Witness", why);
                }
                vec![Form::SearchKeyLed]
            }
            Kind::Scan | Kind::Probe | Kind::Anti | Kind::Semi => {
                let Step::Atom { src, keys, .. } = step else { unreachable!("an atom's part is of an atom") };
                let range = j.ranges.get(i).copied().flatten();
                if range.is_some_and(|r| r.doc) {
                    return no(i, kind.name(), "an atom a document's nodes range: no DocNodes form");
                }
                let (_, prog) = atom_prog(step, fused, &val, kind == Kind::Scan);
                if reads_docs(&prog) {
                    return no(i, kind.name(), "an atom's document read: no form reads a chunk's cells");
                }
                if kind == Kind::Scan {
                    let (_, lo, hi, _, _, _) = match rel_rows(j, store, src) {
                        Ok(r) => r,
                        Err(why) => return no(i, "Scan", why),
                    };
                    scan = Some((lo, hi, src));
                    let lay = match range {
                        Some(r) => {
                            if let Err(why) = range_ends(&r, &preset_of) {
                                return no(i, "Scan", why);
                            }
                            match scan_lay(j, store, src, r.col) {
                                Ok(l) => l,
                                Err(why) => return no(i, "Scan", why),
                            }
                        }
                        None => ScanLay::Whole,
                    };
                    let cut = a.limit.and_then(|l| l.only.as_ref()).is_some_and(|o| o.0 == 0 && o.1.of == RowsOf::of(j, src));
                    let screened = a.screen.and_then(super::join_filter::JoinFilter::scan_col).is_some();
                    vec![match lay {
                        _ if cut || screened => Form::Ids,
                        ScanLay::Run(_) => Form::RangedScan,
                        ScanLay::Whole | ScanLay::Laid => Form::OneRun,
                    }]
                } else {
                    let kcols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
                    if by_value(j, store, src, &kcols, kcols.clone()).is_some() {
                        parts.push(PartSig { part: kind.name(), forms: vec![Form::ByValue] });
                        continue;
                    }
                    let next = match key_led(j, store, src, &kcols, kcols.clone()) {
                        Ok((_, next)) => next,
                        Err(why) => return no(i, kind.name(), why),
                    };
                    vec![if range.is_some_and(|r| next == Some(r.col)) { Form::Ranged } else { Form::SearchKeyLed }]
                }
            }
            other => return no(i, other.name(), "no form of its part"),
        };
        parts.push(PartSig { part: kind.name(), forms });
    }
    let first_form = parts[0].forms.first().copied();
    if scan.is_none() && !bindings_first {
        return no(0, "Scan", "no scan first: no form");
    }
    let written = !a.collects && store.rels.get(head).is_some();
    let order = head_order(j, store, head, written, first_form, scan.filter(|_| !bindings_first), ss[0].0, false);
    // A head of made texts (interned at the head, `Out::Made`) collects its rows: `Emit<Collect>`.
    let emit = emit_of(order.as_ref(), a.collects || !plan.made_head.is_empty(), store.rels.get(head).is_some_and(|r| r.lat.is_some()));
    Ok(Sig { sig: ClassSig { parts, emit }, kinds: ks, spans: ss, bindings_first })
}

/// The order a class run's head rows arrive in by its plan (AD-010), from its first part's form (`first`) and its first
/// scan's rows `lo..hi` of `src` where it scans a relation's: none where they are put aside (`written` false), listed
/// (a cut's, a screen's: the writer writes them sorted), or a run's bindings. Why none noted where `note`.
#[allow(clippy::too_many_arguments)]
fn head_order(j: &JoinRule, store: &Store, head: usize, written: bool, first: Option<Form>, scan: Option<(u32, u32, &Src)>, first_step: usize, note: bool) -> Option<HeadOrder> {
    let unplanned = |why: &'static str| {
        if note {
            super::why_unplanned(why);
        }
    };
    if !written {
        unplanned("class: its rows put aside");
        None
    } else if first == Some(Form::Ids) {
        // A list's rows (a screen's, a cut's) are no run of the first scan's order: the writer writes them sorted.
        unplanned("class: its first scan listed");
        None
    } else if first == Some(Form::RangedScan) {
        // An order's run narrowed to a range: its rows in that order, one run (`ranged_arrives`).
        match super::ranged_arrives(j, store, true, first_step, &[]) {
            Ok(a) => {
                let led = super::led_by(&a, &store.rels[head].idx[0].cols).unwrap_or(Some(0));
                Some(HeadOrder { runs: true, led, cols: a.cols.clone(), last: None, parts: vec![(0, a.cols, led)], starts: None, spec: String::new() })
            }
            Err(why) => {
                unplanned(why);
                None
            }
        }
    } else if let Some((lo, hi, src)) = scan {
        // The plan's order of the rows (AD-010): its first scan's range as it lies, in its recorded runs.
        let ranges = match src {
            Src::Delta(r) | Src::Full(r) | Src::FullMulti(r, _) => store.rels[*r].sorted.ranges(lo, hi),
            Src::In(r, _) => j.bound(r).orders().ranges(lo, hi),
        };
        match super::planned_arrives(j, store, true, first_step, &ranges, lo, hi, &[], None, &store.rels[head].idx[0].cols) {
            Ok(runs) => {
                let runs: Vec<(u32, Vec<usize>, Option<usize>)> = runs.into_iter().map(|(at, a)| {
                    // Leading with none of the head's first order: the writer writes that run sorted.
                    let led = super::led_by(&a, &store.rels[head].idx[0].cols).unwrap_or(Some(0));
                    (at - lo, a.cols, led)
                }).collect();
                let (_, cols, led) = runs[0].clone();
                Some(HeadOrder { runs: true, led, cols, last: None, parts: runs, starts: None, spec: String::new() })
            }
            Err(why) => {
                unplanned(why);
                // Its plan derives no order of the head: the writer writes the run sorted.
                (why == "its plan derives no order of its head").then(|| HeadOrder { runs: true, led: Some(0), cols: Vec::new(), last: None, parts: vec![(0, Vec::new(), Some(0))], starts: None, spec: String::new() })
            }
        }
    } else {
        // Its bindings' rows: their order no plan's; the writer writes them sorted.
        unplanned("class: its first scan its bindings");
        None
    }
}

/// A class run's head write's form (`Emit`): from the order its rows arrive in (`head_order`).
fn emit_of(order: Option<&HeadOrder>, collects: bool, lattice: bool) -> Emit {
    match order {
        _ if collects => Emit::Collect,
        _ if lattice => Emit::Lattice,
        Some(o) if o.runs => match o.led {
            None => Emit::Planned,
            Some(0) => Emit::WriterSorted,
            Some(m) => Emit::Led(m.min(u8::MAX as usize) as u8),
        },
        _ => Emit::WriterSorted,
    }
}

fn run_into(plan: &Plan, a: Args<'_, '_>, collecting: bool, aside: bool, limit: Option<&Limit>, mut drive: Drive<'_>) -> Result<Made> {
    let Args { j, head, store, fresh, preset, collect, paired, syms, screen } = a;
    let uncut = (!collecting && plan.cut.is_none()).then(|| super::tail(j));
    // A walk for each value's slots (`ys`), and a batch's values, `n` bindings of them (`Drive`).
    let (ys, all): (&[usize], Option<(&[i64], u64)>) = match &drive {
        Drive::Once => (&[], None),
        Drive::Each(ys, _) => (ys, None),
        Drive::Bindings(ys, all, n) | Drive::Batch(ys, all, n) => (ys, Some((all, *n))),
    };
    let batched = matches!(drive, Drive::Batch(..));
    // Its signature: each part's form, from its plan and the layouts it reads; none, the walk's (`unfit`).
    let sargs = SigArgs { once: matches!(drive, Drive::Once), ys, preset, collecting, collects: collect.is_some() || aside || matches!(drive, Drive::Batch(..) | Drive::Each(..)), limit, screen, paired: paired.is_some() };
    let Sig { sig, kinds: sig_kinds, spans: sig_spans, bindings_first } = match signature(plan, j, store, head, &sargs) {
        Ok(s) => s,
        Err(u) => return unfit(j, store, &u.to_string()),
    };
    let setup = (!aside).then(|| crate::code_rule_dsl::logic::profile::span(|| "class: a run's parts made".to_owned()));
    // Whether a repeat of a binding makes nothing new (`KeyLedRead::repeating`): the head a set, nothing collected, no
    // step that folds or counts the rows it reads (an aggregate's, a string join's). A head that is no relation of the
    // store (a run that collects its rows) is none.
    let sets_only = !collecting && collect.is_none() && store.rels.get(head).is_some_and(|r| r.lat.is_none())
        && !j.steps.iter().any(|st| matches!(st, Step::Scalar { .. } | Step::StrJoin { .. }));
    let book: Option<Texts> = plan.texts.iter().any(Option::is_some).then(Book::of_ids);
    let dir = book.as_ref().map(|_| made_texts_dir(&syms.atoms));
    let atoms = dir.as_ref().map_or(std::ptr::null(), |d| d.0.root());
    let kinds = plan.kinds(collecting).expect("a class of the walk's form");
    let preset_of = |s: usize| preset.iter().find(|&&(p, _)| p == s).map(|&(_, v)| v);
    let val = |k: Key| match k {
        Key::Const(v) => Val::Const(v),
        Key::Slot(s) => preset_of(s).map_or(Val::Slot(s), Val::Const),
    };
    let side = |k: Key| match val(k) {
        Val::Slot(s) => Ok(s),
        Val::Const(v) => Err(v),
    };
    let syms: &SharedSyms<'_> = &RefCell::new(syms);
    let spans = plan.steps[..kinds.len()].to_vec();
    // A binding's row's columns, slot by slot: its value, or the preset constant; and the slots a binding binds.
    let slot_cols: Vec<BindCol> = (0..j.nslots).map(|s| match (preset_of(s), ys.iter().position(|&y| y == s)) {
        (Some(v), _) => BindCol::Const(v),
        (None, Some(k)) => BindCol::Value(k),
        (None, None) => BindCol::None,
    }).collect();
    let bind_slots: Vec<usize> = ys.iter().copied().filter(|&y| preset_of(y).is_none()).collect();
    let mut parts: Vec<Part<'_>> = Vec::with_capacity(kinds.len() + 1);
    // Each part's form, the signature's (its parts in the order they are made).
    let form = |p: usize| sig.parts[p].forms.first().copied();
    // The first scan's rows (`lo..hi`), and its source.
    let mut scan: Option<(u32, u32, &Src)> = None;
    // A cut's order of the rows it left, read on (`Rows0::by`): the order of the rows a cut of this run leaves.
    let mut left_by: Option<rerail_blocks::vector::Vector<usize>> = None;
    for (q, &(i, span)) in spans.iter().enumerate() {
        let (kind, before, fused) = (kinds[q], &plan.before[q], plan.fused[q].as_ref());
        let step = &j.steps[i];
        // A first atom read for each binding: the bindings' scan, then the atom probed by them (or its anti-join).
        let kind = if q == 0 && kind == Kind::Scan && bindings_first {
            let binds: Vec<(usize, usize)> = bind_slots.iter().map(|&y| (y, y)).collect();
            parts.push(Part::Scan(Scans::Bindings(ScanSetup::binding_over(BindingRows::new(ys.len(), slot_cols.clone()), &binds))));
            if matches!(step, Step::Atom { neg: true, .. }) { Kind::Anti } else { Kind::Probe }
        } else {
            kind
        };
        debug_assert_eq!((kind, (i, span)), (sig_kinds[parts.len()], sig_spans[parts.len()]), "a part its signature's");
        match kind {
            Kind::Bindings => {
                // Leading filters: the bindings' scan, its program theirs, a slot's column its value or the preset
                // constant; the slots a binding binds bound from its row.
                let (cols, prog) = bindings_prog(fused.expect("leading filters' program"), &val, &bind_slots);
                parts.push(Part::Scan(Scans::Bindings(ScanSetup::over(BindingRows::new(ys.len(), slot_cols.clone()), cols, prog))));
                continue;
            }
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
                let prog = filter_prog(fused.expect("a filter's program"), &val);
                parts.push(Part::Filter(FilterSetup::new(prog)));
                continue;
            }
            Kind::Map => {
                let mut binds = Vec::with_capacity(span);
                for s in &j.steps[i..i + span] {
                    let (a, b, doc) = match *s {
                        Step::Let { a, b } => (a, b, false),
                        Step::DocOf { out, n, bind: true } => (out, n, true),
                        _ => unreachable!("a map's steps bind slots"),
                    };
                    debug_assert!(!doc, "a map's document read has no form (`signature`)");
                    let src = match side(b) {
                        Ok(s) => Col::Slot(s),
                        Err(v) => Col::Const(v),
                    };
                    binds.push((Read { src, doc }, a));
                }
                parts.push(Part::Map(MapSetup { binds }));
                continue;
            }
            Kind::Pass => {
                parts.push(Part::Pass);
                continue;
            }
            Kind::MadeText | Kind::TextIs | Kind::TextOp => {
                let text = plan.texts[q].expect("a text part's text (`text_step`)");
                let book = book.clone().expect("a text part's book");
                let op = |o: TOp| match o {
                    TOp::Sym(k) => Opnd::Sym(val(k)),
                    TOp::Cat(a, b, dot) => Opnd::Cat(val(a), val(b), dot),
                    TOp::Made(x) => Opnd::Made(Val::Slot(x)),
                };
                parts.push(match text {
                    TextPart::Made { x, make, to, found, none } => {
                        let make = match make {
                            TMake::Copy => Make::Copy,
                            TMake::Cat { dot, y } => Make::Cat { dot, y: op(y) },
                            TMake::Between { y, z } => Make::Between { y: op(y), z: op(z) },
                            TMake::LitReplace { y, z } => Make::LitReplace { y: Opnd::Sym(val(y)), z: Opnd::Sym(val(z)) },
                            TMake::Digits { n, width } => Make::Digits { n: val(n), width: width.map(val) },
                        };
                        let m = MadeTextSetup::new(atoms, book, op(x), make, to);
                        Part::MadeText(match (found, none) {
                            (true, true) => m.found().or_none(),
                            (true, false) => m.found(),
                            _ => m,
                        })
                    }
                    TextPart::Is { range, y, keep } => Part::TextIs(TextIsSetup::new(atoms, range, range, val(y), 0, keep).of_book(book)),
                    TextPart::Op { x, y, op: o, keep, split } => Part::TextOp(TextOpSetup { atoms, book, x: op(x), y: op(y), op: o, keep, split, host: false, unheld: Default::default() }),
                    TextPart::Node { .. } | TextPart::Func { .. } | TextPart::Test { .. } | TextPart::StrJoin { .. } => unreachable!("a node text's or a function's part is its own kind"),
                });
                continue;
            }
            Kind::Agg => {
                let &Step::Scalar { ref src, ref keys, ref tests, col, kind, out, bind, bound: limit, .. } = step else { unreachable!("an aggregate's part") };
                // Its probe's columns: its keys', its tests', then the value's.
                let (mut cols, prog) = prog_of(keys, &[], tests);
                let vcol = col;
                let col = col.map(|c| cols.iter().position(|&x| x == c).unwrap_or_else(|| {
                    cols.push(c);
                    cols.len() - 1
                }));
                let kcols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
                let kv: Vec<(Val, usize)> = keys.iter().enumerate().map(|(q, &(_, k))| (val(anti_key(&plan.anti, k)), q)).collect();
                if form(parts.len()) == Some(Form::ByValue) {
                    let probe = ProbeSetup::over(by_value(j, store, src, &kcols, cols).expect("an aggregate's layout its signature's"), kv, prog);
                    parts.push(Part::Agg(AggKeyed::ByValue(AggSetup { probe, kind: fold_of(kind), col, bind, slot: out, over: Default::default(), bound: limit.map(|(k, strict)| (val(anti_key(&plan.anti, k)), strict)), folds: Default::default() })));
                    continue;
                }
                let (read, next) = key_led(j, store, src, &kcols, cols).expect("an aggregate's layout its signature's");
                // A bounded least or most (the walk's bounded scalar, decision 0511) whose order holds the value after
                // the key: its key's rows narrowed to the bound's side (`Ranged`). Otherwise every row of the key is
                // read and the fold tests each against the bound (`AggSetup::bound`).
                let bound = limit.map(|(k, strict)| (val(anti_key(&plan.anti, k)), strict));
                let ranged = limit.zip(vcol).filter(|_| form(parts.len()) == Some(Form::Ranged));
                debug_assert_eq!(ranged.is_some(), limit.zip(vcol).is_some_and(|(_, c)| next == Some(c) && matches!(kind, ScalarKind::Min | ScalarKind::Max)));
                let kind = match kind {
                    ScalarKind::Count => 0,
                    ScalarKind::Sum => 1,
                    ScalarKind::Min => 2,
                    ScalarKind::Max => 3,
                    _ => unreachable!("a planned aggregate's fold (`chain`)"),
                };
                parts.push(Part::Agg(match ranged {
                    Some(((k, strict), c)) => {
                        let end = Some((0, !strict));
                        let (lo, hi) = if kind == 2 { (end, None) } else { (None, end) };
                        let probe = ProbeSetup::over(KeyLedRanged::new(read, c, lo, hi), kv, prog).bounded(vec![val(anti_key(&plan.anti, k))]);
                        AggKeyed::Ranged(AggSetup { probe, kind, col, bind, slot: out, over: Default::default(), bound, folds: Default::default() })
                    }
                    None => {
                        let probe = ProbeSetup::over(KeyLedSearch(read), kv, prog);
                        AggKeyed::Search(AggSetup { probe, kind, col, bind, slot: out, over: Default::default(), bound, folds: Default::default() })
                    }
                }));
                continue;
            }
            Kind::Witness => {
                // Its first atom read by its keys, then each probe by its own, each through its key-led run; a probe's
                // key a slot bound before, a constant, or a column of the first atom's match (`witness_at`).
                let Step::Atom { src, keys, binds, tests, .. } = step else { unreachable!("a witness's first step an atom (`witness_at`)") };
                let mut probes = Vec::new();
                for st in &j.steps[i + 1..] {
                    let Step::Atom { src: ps, neg, keys: pk, tests: pt, .. } = st else { unreachable!("a witness's probes atoms (`witness_at`)") };
                    let wk: Vec<WKey> = pk
                        .iter()
                        .map(|&(_, k)| match k {
                            Key::Slot(x) if !before.contains(&x) && !bind_slots.contains(&x) => WKey::Col(binds.iter().find(|&&(_, b)| b == x).expect("a probe's key the first atom's column (`witness_at`)").0 as u32),
                            k => match val(anti_key(&plan.anti, k)) {
                                Val::Slot(x) => WKey::Slot(x),
                                Val::Const(v) => WKey::Const(v),
                            },
                        })
                        .collect();
                    probes.push((witness_read(j, store, ps, pk, pt, &[]).expect("a witness's layout its signature's"), wk, *neg));
                }
                // The first atom's columns its probes are keyed by, read with its match.
                let reads: Vec<usize> = probes.iter().flat_map(|(_, wk, _)| wk.iter().filter_map(|k| match *k {
                    WKey::Col(c) => Some(c as usize),
                    _ => None,
                })).collect();
                let main = witness_read(j, store, src, keys, tests, &reads).expect("a witness's layout its signature's");
                parts.push(Part::Witness(WitnessSetup::over(main, keys.iter().map(|&(_, k)| val(anti_key(&plan.anti, k))).collect(), probes)));
                continue;
            }
            Kind::Scan | Kind::Probe | Kind::Anti | Kind::Semi => {}
            other => unreachable!("{}: a part of no form has no signature", other.name()),
        }
        let Step::Atom { src, keys, .. } = step else { unreachable!("an atom's part is of an atom") };
        let (cols, prog) = atom_prog(step, fused, &val, kind == Kind::Scan);
        let kcols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
        // A later comparison's range of a column the atom binds (`Ranged`): it narrows the atom's rows, which the
        // comparison still tests.
        let range = j.ranges.get(i).copied().flatten();
        if kind == Kind::Scan {
            let (segs, mut lo, mut hi, dead, _, _) = rel_rows(j, store, src).expect("a scan's layout its signature's");
            // A later comparison's range of the scan's column, its ends constants (or preset slots), read as the walk
            // reads it (`scan_lay`): an order's run that leads with the column narrowed to the ends by two searches
            // (`Scan<Ranged>`); an input's rows laid in the column's order, their ids narrowed; else every row.
            let ends = range.map(|r| range_ends(&r, &preset_of).expect("a range's ends its signature's"));
            let mut run: Option<rerail_join_classes::parts::Ids<'_>> = None;
            if let Some((c, a, b)) = ends {
                match scan_lay(j, store, src, c).expect("a scan's layout its signature's") {
                    ScanLay::Run(r) => run = Some(r.ids.ranged(&segs, c, a, b)),
                    ScanLay::Laid => {
                        let v = |p: usize| segs.get(p as u32, c);
                        let s = a.map_or(lo as usize, |(x, eq)| rerail_blocks::order::split_at_pos(lo as usize, hi as usize, |p| if eq { v(p) < x } else { v(p) <= x }));
                        let e = b.map_or(hi as usize, |(x, eq)| rerail_blocks::order::split_at_pos(s, hi as usize, |p| if eq { v(p) <= x } else { v(p) < x }));
                        (lo, hi) = (s as u32, e.max(s) as u32);
                    }
                    ScanLay::Whole => {}
                }
            }
            // A run going on from a cut reads the rows it left (decision 0206), less those a planner's trial ran since
            // (their rows were made): of the range's run, in its order; else in the order the cut recorded where it
            // has one, of the rows `lo..hi`.
            let only = limit.and_then(|l| l.only.as_ref()).filter(|o| o.0 == 0 && o.1.of == RowsOf::of(j, src)).map(|o| &o.1);
            let listed: Option<Vec<u32>> = only.map(|o| match (&run, &o.order) {
                (Some(r), _) => r.iter().filter(|&id| o.has(id)).collect(),
                (None, Some(order)) => {
                    left_by.clone_from(&o.by);
                    order.iter().copied().filter(|&id| (lo..hi).contains(&id) && o.has(id)).collect()
                }
                (None, None) => (lo..hi).filter(|&id| o.has(id)).collect(),
            });
            // Screened as the walk's first step is (decision 0488, `Screening::select`): only the rows whose key the
            // screen may hold go on, a block of keys at a time, none tested again at that step.
            let listed = match screen.and_then(super::join_filter::JoinFilter::scan_col) {
                Some(c) => {
                    let f = screen.expect("a screen");
                    let key = |id: u32| segs.get(id, c);
                    let mut screening = super::join_filter::Screening::default();
                    let kept = match (&listed, &run) {
                        (Some(ids), _) => screening.select(f, ids.iter().copied(), key),
                        (None, Some(r)) => screening.select(f, r.iter(), key),
                        (None, None) => screening.select(f, lo..hi, key),
                    };
                    f.record(&screening);
                    Some(kept.iter().copied().collect())
                }
                None => listed,
            };
            debug_assert_eq!(form(parts.len()), Some(match (&listed, &run) {
                (Some(_), _) => Form::Ids,
                (None, Some(_)) => Form::RangedScan,
                (None, None) => Form::OneRun,
            }), "a scan's form its signature's");
            scan = Some(match (&listed, &run) {
                (None, Some(r)) => (0, r.len() as u32, src),
                _ => (lo, hi, src),
            });
            parts.push(Part::Scan(match (listed, run) {
                (Some(ids), _) => Scans::Listed(ScanSetup::over(ListedRows::new(segs, ids, dead), cols, prog)),
                (None, Some(r)) => Scans::Ranged(ScanSetup::over(RunRows::new(segs, r, dead), cols, prog)),
                (None, None) => Scans::OneRun(ScanSetup::over(OneRunRows::new(segs, lo, hi, dead), cols, prog)),
            }));
            continue;
        }
        let kv: Vec<(Val, usize)> = keys.iter().enumerate().map(|(i, &(_, k))| (val(anti_key(&plan.anti, k)), i)).collect();
        // A probe's candidates that repeat, on the columns the rule reads, their key's candidate before them make the
        // same bindings: passed over (`KeyLedRead::repeating`), where those columns are fewer than the relation's
        // (else two rows equal on them are one row). `RERAIL_CLASS_REPEATS=0`: every candidate taken (the pass's A/B).
        let repeat = match step {
            Step::Atom { binds, tests, neg: false, .. } if kind == Kind::Probe && sets_only && range.is_none() && !binds.is_empty() && repeats_on() => {
                let used = |x: usize| j.steps[i + 1..].iter().any(|t| t.mentions(x)) || j.out.iter().any(|t| matches!(*t, Term::Slot(s) if s == x) || matches!(*t, Term::Cat(a, b) if a == x || b == x));
                let mut rc: Vec<usize> = kcols.clone();
                for c in binds.iter().filter(|b| used(b.1)).map(|b| b.0).chain(tests.iter().flat_map(|t| [t.0, t.1])) {
                    if !rc.contains(&c) {
                        rc.push(c);
                    }
                }
                let arity = match src {
                    Src::Delta(r) | Src::Full(r) | Src::FullMulti(r, _) => store.rels[*r].k,
                    Src::In(r, _) => j.bound(r).k,
                };
                if rc.len() < arity && rc.len() <= 16 { rc } else { Vec::new() }
            }
            _ => Vec::new(),
        };
        if form(parts.len()) == Some(Form::ByValue) {
            let read = by_value(j, store, src, &kcols, cols).expect("a probe's layout its signature's");
            let probe = ProbeSetup::over(read, kv, prog);
            let keyed = Keyed::ByValue(if kind == Kind::Probe { probe.carrying(carry_of(before, &bind_slots, &preset_of)) } else { probe });
            parts.push(match kind {
                Kind::Probe => Part::Probe(keyed),
                Kind::Anti => Part::Anti(keyed),
                Kind::Semi => Part::Semi(keyed),
                _ => unreachable!("an atom's part"),
            });
            continue;
        }
        let (read, next) = key_led(j, store, src, &kcols, cols).map(|(r, next)| (r.repeating(repeat), next)).expect("a probe's layout its signature's");
        // A match carries the slots bound before its step.
        let carry = carry_of(before, &bind_slots, &preset_of);
        debug_assert_eq!(form(parts.len()) == Some(Form::Ranged), range.is_some_and(|r| next == Some(r.col)));
        let keyed = match range.filter(|_| form(parts.len()) == Some(Form::Ranged)) {
            // Ranged where its order holds the ranged column after the keys; its ends handed after the keys.
            Some(r) => {
                let mut ends = Vec::new();
                let mut end = |(k, eq): (Key, bool)| {
                    ends.push(val(k));
                    (ends.len() - 1, eq)
                };
                let (lo, hi) = (r.lo.map(&mut end), r.hi.map(&mut end));
                let probe = ProbeSetup::over(KeyLedRanged::new(read, r.col, lo, hi), kv, prog).bounded(ends);
                Keyed::Ranged(if kind == Kind::Probe { probe.carrying(carry) } else { probe })
            }
            None => {
                let probe = ProbeSetup::over(KeyLedSearch(read), kv, prog);
                Keyed::Search(if kind == Kind::Probe { probe.carrying(carry) } else { probe })
            }
        };
        parts.push(match kind {
            Kind::Probe => Part::Probe(keyed),
            Kind::Anti => Part::Anti(keyed),
            Kind::Semi => Part::Semi(keyed),
            _ => unreachable!("an atom's part"),
        });
    }
    let (kinds, spans) = (sig_kinds, sig_spans);
    // The chain in its forms: run where its class is built, else counted as the generator reads it (`join-gen
    // --unfit`: `class::UNBUILT` and the chain).
    let names = rerail_join_classes::class::names(&parts);
    debug_assert_eq!(names.iter().map(|n| n.to_string()).collect::<Vec<_>>(), sig.parts.iter().map(|p| p.to_string()).collect::<Vec<_>>(), "the parts made its signature's");
    if !rerail_join_classes::class::built(&names) {
        return unfit(j, store, &format!("{}{}", rerail_join_classes::class::UNBUILT, names.join(",")));
    }
    // The head's terms; the emit's slots, each a slot term's or a made text's (a constant's none). A head of no slot
    // emits slot 0, unread, so each row is still one.
    let mut terms = j.out.iter().enumerate().map(|(col, t)| match *t {
        Term::Slot(s) if plan.made_head.contains(&s) => Out::Made(s),
        Term::Slot(s) => preset_of(s).map_or(Out::Slot(s), Out::Const),
        Term::Const(v) => Out::Const(v),
        Term::Cat(..) => Out::Made(plan.cat_head.iter().find(|c| c.0 == col).expect("a joined head's slot (`chain`)").1),
    }).collect::<Vec<_>>();
    // A batch's head rows each with its binding's values after them (`run_join_batch` splits them by binding).
    if batched {
        terms.extend(ys.iter().map(|&y| preset_of(y).map_or(Out::Slot(y), Out::Const)));
    }
    let mut slots: Vec<usize> = Vec::new();
    let at: Vec<Option<usize>> = terms.iter().map(|t| match *t {
        Out::Slot(s) | Out::Made(s) => Some(slots.iter().position(|&x| x == s).unwrap_or_else(|| {
            slots.push(s);
            slots.len() - 1
        })),
        Out::Const(_) => None,
    }).collect();
    if slots.is_empty() {
        slots.push(0);
    }
    let w = slots.len();
    let rel = (collect.is_none() && !aside).then(|| &store.rels[head]);
    let made = (!plan.made_head.is_empty()).then(|| MadeHead { book: book.clone().expect("a made text's book"), index: Vec::new(), order: Vec::new(), atoms: Vec::new(), syms });
    let listed = match &parts[0] {
        Part::Scan(Scans::Listed(l)) => Some(l.rel.ids()),
        _ => None,
    };
    let order = head_order(j, store, head, rel.is_some(), sig.parts[0].forms.first().copied(), scan.filter(|_| !bindings_first), spans[0].0, true);
    let order = order.map(|mut o| {
        if cfg!(debug_assertions) || super::order_verify() {
            o.spec = format!("class: {} | {} | parts {:?}", super::spec_line(j, store), super::plan_detail(j, store, true, spans[0].0), o.parts);
        }
        o
    });
    let emit_form = emit_of(order.as_ref(), collect.is_some() || aside || !plan.made_head.is_empty() || batched || matches!(drive, Drive::Each(..)), store.rels.get(head).is_some_and(|r| r.lat.is_some()));
    debug_assert_eq!(emit_form, sig.emit, "the run's head write its signature's: {sig}");
    // The head written by the class (`Emit<InOrder>`: `Planned`, `Led<M>`, `WriterSorted`): its rows into its writer's
    // lot a chunk at a time (`HeadOut`), each run recorded where it starts there. A head of made texts (interned at
    // the head), a batch's and a run for each value (their rows split by binding) collect them (`Emit<Collect>`).
    let to_head = matches!(sig.emit, Emit::Planned | Emit::Led(_) | Emit::WriterSorted);
    debug_assert!(!to_head || (rel.is_some() && plan.made_head.is_empty() && !batched && !matches!(drive, Drive::Each(..))), "a head written in order by a run that offers its rows: {sig}");
    let led_of = |led: Option<usize>| led.unwrap_or(usize::MAX);
    let mut lot = to_head.then(|| fresh[head].take_lot(terms.len()));
    let cap = super::super::width::Limits::here().cap;
    let (head_room, dedup, one_taken) = match fresh.get(head).filter(|_| to_head) {
        Some(f) => {
            use rerail_join_classes::dedup::DedupMethod;
            let dedup = match f.dedup { DedupMethod::One => HeadDedup::One, DedupMethod::Proven => HeadDedup::Proven, DedupMethod::Whole | DedupMethod::BitmapSort => HeadDedup::Tabled };
            (cap.saturating_sub(store.rels[head].n + f.n + f.lot_rows()), dedup, f.one_taken)
        }
        None => (0, HeadDedup::Tabled, false),
    };
    if let Some(o) = order.as_ref().filter(|o| o.runs && !to_head) {
        fresh[head].plan_run_led(o.led);
    }
    // Profiled (and in setfix's own tests), its chain line: its parts in their forms and its head's write.
    let chain = (crate::code_rule_dsl::prof::on() || cfg!(test)).then(|| sig.to_string());
    if let Some(c) = &chain {
        *j.class_chain.lock().unwrap() = Some(format!("{CHAIN}{c}"));
    }
    let head_terms: Vec<HeadTerm> = terms.iter().map(|t| match *t {
        Out::Slot(s) => HeadTerm::Slot(s),
        Out::Const(v) => HeadTerm::Const(v),
        Out::Made(_) => HeadTerm::Slot(usize::MAX),
    }).collect();
    let mut st = HeadState { terms, at, made, fresh, head, rel, cap, n: 0, error: None, collect, aside: aside.then(Vec::new), cols: Vec::new(), live: Vec::new(), hashes: Vec::new(), kept: Vec::new(), order };
    let counts: [Cell<u64>; STEPS_MOST] = Default::default();
    let steps = j.steps.len();
    let budget = limit.map_or(u64::MAX, |l| l.budget);
    // The bindings run (the first step entered once each), so far.
    let runs = Cell::new(0u64);
    let work = |counts: &[Cell<u64>; STEPS_MOST], parts: &[Part<'_>]| class_work(&step_outs(parts, &kinds, &spans, counts, steps, runs.get().max(1)), parts, &spans);
    // Profiled, each part's own ticks (`Ticks`, a place a part and the emit after them), charged to its step's place on
    // the walk's clock (`StepClock`) after the run.
    let mut step_clock = (!aside).then(|| StepClock::start(j, store.rels.get(head).map_or("", |r| &*r.table))).flatten();
    let ticks = if step_clock.is_some() { rerail_join_classes::parts::Ticks::start(0) } else { rerail_join_classes::parts::Ticks::off() };
    let profiled = !aside && crate::code_rule_dsl::logic::profile::on();
    if profiled && rerail_prof::code_rule_dsl::logic::profile::bound::<Keys>().0 {
        for l in parts.iter().flat_map(Part::lookups) {
            l.counting();
        }
    }
    // Measured (`RERAIL_REPEATS`): each part's lookups noted (`Lookups::noting`, plain data its parts write), taken
    // into its step's repeats after the run as the walk's asks (`KeysSeen`).
    let measured = !aside && super::repeats_on();
    if measured {
        for l in parts.iter().flat_map(Part::lookups) {
            l.noting();
        }
    }
    drop(setup);
    let out = Collect::default();
    // The head's lot's parts: its rows (where the class writes them) and its runs (where this run records them).
    let (lot_part, lot_seen, mut lot_runs) = match lot.as_mut() {
        Some(l) => {
            l.runs.push((l.n, st.order.as_ref().filter(|o| o.runs).map_or(0, |o| led_of(o.led))));
            let held = st.rel.filter(|r| r.lat.is_none() && r.members_n == r.n).map(|r| HeadHeld {
                members: r.members.members(),
                segs: r.data.segs().fold(Segs::new(), |s, (first, row, cols)| s.part_read(first, row, cols)),
                dead: SiteDead::leveled(&r.dead[..], &r.level[..], r.cap),
            });
            l.checked &= held.is_some();
            let from = l.n;
            (Some((&l.part, from, held)), Some(&mut l.seen), Some(&mut l.runs))
        }
        None => (None, None, None),
    };
    let head_out = lot_part.zip(lot_seen).map(|((part, from, held), seen)| HeadOut::new(head_terms, &part.facts().block, &part.rel().rows, from, seen, held, dedup, one_taken, head_room));
    let emit = match &head_out {
        Some(h) => Emits::Head(EmitSetup::<ToHead> { slots: slots.clone(), out: h }),
        None => Emits::Collect(EmitSetup::<Collecting> { slots, out: &out }),
    };
    // Its first scan's rows: a run's `lo..hi`, a list's places, its bindings'.
    let (base, total) = match (listed, scan.filter(|_| !bindings_first)) {
        (Some(ids), _) => (0, ids.len() as u32),
        (None, Some((lo, hi, _))) => (lo, hi - lo),
        (None, None) => (0, all.map_or(1, |(_, n)| n as u32)),
    };
    let bindings = match &parts[0] {
        Part::Scan(Scans::Bindings(b)) => Some(&b.rel),
        _ => None,
    };
    // A run of its bindings: a batch's all at once; the check's one at a time (each one's rows end at its place in
    // `ends`); a run's one binding, of its presets.
    let one_each = matches!(drive, Drive::Bindings(..));
    match (bindings, all) {
        (Some(b), Some((vals, n))) => b.set(vals, n as u32),
        (Some(b), None) => b.set(&[], 1),
        (None, _) => {}
    }
    let mut ends: Vec<usize> = Vec::new();
    let (mut at, mut cut) = (0u32, false);
    if let Drive::Each(_, next) = &mut drive {
        // For each value `next` gives: its binding's rows made, then handed back with the next one asked for.
        let b = bindings.expect("a walk for each value scans its bindings");
        let mut vals = vec![0i64; ys.len()];
        loop {
            let given = st.collect.as_deref_mut().expect("a join run for each value collects");
            if !next(given, &mut vals) {
                break;
            }
            given.clear();
            b.set(&vals, 1);
            runs.set(runs.get() + 1);
            if !emit.run(&parts, &counts, &ticks) {
                unreachable!("a built class runs");
            }
            st.take(&out.rows.borrow(), w);
            out.rows.borrow_mut().clear();
            if st.error.is_some() {
                break;
            }
            if work(&counts, &parts) > budget {
                cut = true;
                break;
            }
        }
    }
    while !matches!(drive, Drive::Each(..)) {
        // Under a budget, each window sized to the budget left at the work a row took so far (the first a few rows), so
        // a cut overshoots it by a window's rows at most, as the walk's by a row (0206).
        let window = if one_each {
            1
        } else if budget != u64::MAX {
            let spent = work(&counts, &parts);
            if at == 0 { FIRST_WINDOW } else { (u128::from(budget.saturating_sub(spent)) * u128::from(at)).div_ceil(u128::from(spent.max(1))).clamp(1, u128::from(CHUNK as u32)) as u32 }
        } else {
            WINDOW_MOST
        };
        let mut end = (at + window).min(total);
        // A planned run a recorded run of the scan: its window ends where the next run starts.
        if let Some(o) = st.order.as_mut().filter(|o| o.parts.len() > 1) {
            let k = o.parts.partition_point(|p| p.0 <= at);
            if let Some(next) = o.parts.get(k) {
                end = end.min(next.0);
            }
            let (start, cols, led) = &o.parts[k - 1];
            if *start == at && at > 0 {
                o.cols.clone_from(cols);
                o.led = *led;
                o.last = None;
                match (lot_runs.as_deref_mut(), &head_out) {
                    (Some(runs), Some(h)) => runs.push((h.len(), led_of(*led))),
                    _ if o.runs => st.fresh[st.head].plan_run_led(*led),
                    _ => {}
                }
            }
        }
        let Part::Scan(s) = &parts[0] else { unreachable!("a scan first") };
        s.window(base + at, base + end);
        if bindings.is_some() {
            runs.set(runs.get() + u64::from(end - at));
        }
        if !emit.run(&parts, &counts, &ticks) {
            unreachable!("a built class runs");
        }
        st.take(&out.rows.borrow(), w);
        out.rows.borrow_mut().clear();
        if one_each {
            ends.push(st.aside_len());
        }
        at = end;
        if at >= total || st.error.is_some() {
            break;
        }
        if work(&counts, &parts) > budget {
            cut = true;
            break;
        }
    }
    ticks.stop();
    if let Some(c) = step_clock.as_mut() {
        let places: Vec<usize> = spans.iter().map(|&(i, _)| i).chain([steps]).collect();
        c.charge(&places, |k| (ticks.ticks(k), ticks.switches(k)));
        c.end(j, "class");
    }
    // Profiled, its chain line's counts (`CHAIN`): a run, and its rows in (the first step's after its source), out
    // (the head's rows made) and its keys (its parts' distinct keys looked up).
    if let Some(c) = &chain {
        use crate::code_rule_dsl::prof::count_named_args;
        count_named_args(format_args!("{CHAIN}{c}"), 1);
        count_named_args(format_args!("{CHAIN_ROWS_IN}{c}"), counts[0].get() as usize);
        count_named_args(format_args!("{CHAIN_ROWS_OUT}{c}"), st.n as usize);
        let keys: u64 = parts.iter().flat_map(|p| p.lookups()).map(|l| l.distinct().unwrap_or(0)).sum();
        count_named_args(format_args!("{CHAIN_KEYS}{c}"), keys as usize);
    }
    // Profiled, its parts' lookups into the join's, each at the step it looks up for (`JoinRule::step_lookups`), as the
    // walk counts its own; and the parts that ran.
    if profiled {
        for (p, &(i, _)) in spans.iter().enumerate() {
            for (q, l) in parts[p].lookups().into_iter().enumerate() {
                let Some(x) = j.step_lookups.get(i + q) else { continue };
                x[0].add(l.asks.get());
                x[1].add(l.walked.get());
                x[2].add(l.found.get());
                x[4].add(l.distinct().unwrap_or(0));
            }
        }
        *j.class_parts.lock().unwrap() = kinds.iter().zip(&spans).map(|(k, &(i, n))| (k.name(), i, n)).collect();
    }
    // Measured: each part's noted lookups into its step's repeats, in the order made (`KeysSeen`): each distinct key of
    // a chunk an ask, with the candidates it read; the rows that shared a key their chunk asked for another row apart
    // (`KeysSeen::shared`). A first scan of a source's rows (not its bindings') each row by its id, as the walk's
    // (`KeysSeen::row`).
    if measured {
        for (p, &(i, _)) in spans.iter().enumerate() {
            for (q, l) in parts[p].lookups().into_iter().enumerate() {
                let notes = l.take_notes();
                let Some(mut ks) = super::KeysSeen::of(j, i + q) else { continue };
                for (k, &read) in notes.read.iter().enumerate() {
                    ks.key(&notes.vals[k * notes.width..(k + 1) * notes.width]);
                    ks.cands(read);
                }
                ks.shared(notes.shared);
            }
        }
        if (listed.is_some() || scan.filter(|_| !bindings_first).is_some())
            && let Some(&(i, _)) = spans.first()
            && let Some(mut ks) = super::KeysSeen::of(j, i)
        {
            ks.key(&[]);
            for p in 0..if cut { at } else { total } {
                ks.row(listed.map_or(base + p, |ids| ids[p as usize]));
            }
        }
    }
    let spent = (budget != u64::MAX).then(|| {
        let Some((lo, hi, src)) = scan.filter(|_| !bindings_first) else {
            // Its bindings' scan reads no source's rows first: cut, it leaves every row the walk was to read, as the
            // walk's whose first step reads none (no rows known, `led` not).
            return Spent { work: work(&counts, &parts), left: cut.then_some(None), done: 0, led: false };
        };
        // The rows it left, in the order it read them: a list's (its cut's order on `left_by`), or ascending.
        let left_ids: Vec<u32> = match listed {
            Some(ids) => ids[at as usize..].to_vec(),
            None => (lo + at..hi).collect(),
        };
        let left = cut.then(|| Some(Rows0::left(RowsOf::of(j, src), &left_ids, left_by.clone())));
        Spent { work: work(&counts, &parts), left, done: if cut { u64::from(at) } else { u64::from(total) }, led: true }
    });
    let outs = step_outs(&parts, &kinds, &spans, &counts, steps, runs.get().max(1));
    let work = class_work(&outs, &parts, &spans);
    // Its planned run ends with it; or its lot given back to its writer, its rows made those offered.
    let wrote = head_out.as_ref().map(|h| (h.made(), h.full(), h.one_taken(), h.len()));
    if let Some((made, full, one_taken, written)) = wrote {
        st.n = made;
        if full {
            st.error = Some(super::super::width::too_wide(&store.rels[head].table, st.cap));
        }
        st.fresh[head].one_taken = one_taken;
        let mut lot = lot.take().expect("the lot written");
        lot.n = written;
        st.fresh[head].give_lot(lot, st.n);
        st.order = None;
    } else if st.order.take().is_some_and(|o| o.runs) {
        st.fresh[st.head].plan_end();
    }
    let over = parts.iter().any(|p| match p {
        Part::Agg(AggKeyed::Search(a)) => a.over.get(),
        Part::Agg(AggKeyed::Merge(a)) => a.over.get(),
        Part::Agg(AggKeyed::Ranged(a)) => a.over.get(),
        Part::Agg(AggKeyed::Group(a)) => a.over.get(),
        Part::Agg(AggKeyed::ByValue(a)) => a.over.get(),
        _ => false,
    });
    let repeats: u64 = parts.iter().map(|p| match p {
        Part::Probe(Keyed::Search(s)) => s.probed.0.repeats(),
        Part::Probe(Keyed::Merge(s)) => s.probed.read.repeats(),
        _ => 0,
    }).sum();
    if repeats > 0 {
        REPEATS.fetch_add(repeats, std::sync::atomic::Ordering::Relaxed);
        REPEATED.with(|r| r.set(r.get() + repeats));
    }
    let diag = if aside { layouts(j, store, &sig.to_string()) } else { String::new() };
    match st.error.take() {
        Some(e) => Err(e),
        None => Ok(Made { n: st.n, counts: outs, work, aside: st.aside.take(), ends: if one_each { ends } else { vec![st.aside_len()] }, spent, repeats, over, uncut, unfit: false, diag }),
    }
}


/// A class run's emit (`EmitSetup`): its rows collected (`Emit<Collect>`, read after each window by `HeadState`), or
/// written into its head's lot (`Emit<InOrder>`, `HeadOut`).
enum Emits<'o> {
    Collect(EmitSetup<'o, Collecting>),
    Head(EmitSetup<'o, ToHead>),
}

impl Emits<'_> {
    fn run<K: rerail_join_classes::parts::Clock>(&self, parts: &[Part<'_>], counts: &[Cell<u64>; STEPS_MOST], clock: &K) -> bool {
        match self {
            Emits::Collect(e) => rerail_join_classes::class::run_site(parts, counts, clock, e),
            Emits::Head(e) => rerail_join_classes::class::run_site(parts, counts, clock, e),
        }
    }
}

/// A check's account of a class run (`Made::diag`): its signature `sig`, and each atom's layout as it read it: a
/// delta's rows and its relation's parts, an input's parts and the orders and value index its probe could read.
fn layouts(j: &JoinRule, store: &Store, sig: &str) -> String {
    let mut out = format!("signature {sig}");
    for (i, s) in j.steps.iter().enumerate() {
        let Step::Atom { src, .. } = s else { continue };
        match src {
            Src::Delta(r) | Src::Full(r) | Src::FullMulti(r, _) => {
                let rel = &store.rels[*r];
                let parts: Vec<u32> = rel.data.segs().map(|(first, _, _)| first).collect();
                out += &format!("; step {i}: {} lo {} hi {} n {} wave {} indexed {} parts {parts:?}", rel.table, rel.lo, rel.hi, rel.n, rel.wave, rel.indexed);
            }
            Src::In(r, x) => {
                let (rel, ix) = j.src_in(r, x);
                let parts: Vec<u32> = rel.rows.segs().map(|(first, _, _)| first).collect();
                let runs = ix.runs(rel).map(|o| o.key_led_run(None).map(|r| r.ids.len()));
                out += &format!("; step {i}: input of {} rows, parts {parts:?}, key {:?}, by value kind {} index {}, runs {runs:?}", rel.len(), ix.cols, ix.by_value_kind(), ix.by_value_index(rel).is_some());
            }
        }
    }
    out
}

/// The walk's counts (`arrive_at`) of a class's run so far, a step's rows in and out: its first step entered once
/// (`runs`), each step's rows out the next one's in, and the last step's the head's. A part over several steps counts
/// each one's rows out by its program's passed counts (`RowProg::filter`: an atom's its matches, then each fused
/// step's; a filter's its rows in, then each step's), a map's each its rows.
fn step_outs(parts: &[Part<'_>], kinds: &[Kind], spans: &[(usize, usize)], counts: &[Cell<u64>; STEPS_MOST], steps: usize, runs: u64) -> Vec<[u64; 2]> {
    let mut out = vec![[0u64; 2]; steps];
    out[0][0] = runs;
    for (p, &(i, span)) in spans.iter().enumerate() {
        let passed = match &parts[p] {
            Part::Scan(s) => s.passed(),
            Part::Probe(k) | Part::Semi(k) => match k {
                Keyed::Search(s) => s.passed.borrow().clone(),
                Keyed::Merge(s) => s.passed.borrow().clone(),
                Keyed::Ranged(s) => s.passed.borrow().clone(),
                Keyed::Group(s) => s.passed.borrow().clone(),
                Keyed::ByValue(s) => s.passed.borrow().clone(),
            },
            Part::Filter(s) => s.passed.borrow().clone(),
            _ => Vec::new(),
        };
        for q in 0..span {
            out[i + q][1] = match kinds[p] {
                // Its rows in its first count, then each step's out (a filter's).
                Kind::Filter | Kind::Bindings => passed[1 + q],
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
fn class_work(out: &[[u64; 2]], parts: &[Part<'_>], spans: &[(usize, usize)]) -> u64 {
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

/// The rows of a budgeted run's first window, before the work a row takes is known.
const FIRST_WINDOW: u32 = 16;

/// How rules whose shape has a class run (`RERAIL_SETFIX_CLASS`), the run's setting: by their class (`on`, the
/// default: decision 0724, the classes are the CPU's joins), by the walk (`off`, the join lab's reference), or both (`check`: the class's rows kept aside, the walk's offered, and the two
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
        Ok("off") => Mode::Off,
        Ok("check") => Mode::Check,
        _ => Mode::On,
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
    /// The class's run aside, its thread CPU (ns), and the thread's CPU as the walk began (s): a capture's
    /// (`capture`).
    pub class_ns: u64,
    pub walk_t0: f64,
}

/// `RERAIL_CLASS_CAPTURE=<dir>`, under `RERAIL_SETFIX_CLASS=check`: each checked join run that took at least
/// `RERAIL_CLASS_CAPTURE_MIN_US` of the walk's CPU (default 200), at most `RERAIL_CLASS_CAPTURE_EACH` of a rule's
/// (default 2), written as a class capture (`join_classes::capture`): its device form (`device_class`), its blocks,
/// the atoms, the walk's rows and the two's CPU. The class lab (`class-lab`) runs it again. Why one is not written
/// (no device form, a far block) is counted on stderr once a reason.
pub(super) fn capture(plan: &Plan, j: &JoinRule, preset: &[(usize, i64)], atoms: &crate::content_store::atoms::Atoms, walked: &[i64], walk_ns: u64, class_ns: u64) {
    use rerail_join_classes::capture::{HeadCol, Record, write};
    use std::sync::Mutex;
    static TAKEN: Mutex<Option<(std::path::PathBuf, u64, usize, std::collections::HashMap<String, usize>, std::collections::HashSet<&'static str>)>> = Mutex::new(None);
    let mut g = TAKEN.lock().unwrap_or_else(|e| e.into_inner());
    if g.is_none() {
        let Some(dir) = std::env::var_os("RERAIL_CLASS_CAPTURE") else { return };
        let num = |k: &str, d: u64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
        *g = Some((dir.into(), num("RERAIL_CLASS_CAPTURE_MIN_US", 200) * 1000, num("RERAIL_CLASS_CAPTURE_EACH", 2) as usize, Default::default(), Default::default()));
    }
    let Some((dir, min_ns, each, taken, why)) = g.as_mut() else { return };
    if walk_ns < *min_ns {
        return;
    }
    let rule = shape_key(j);
    let k = taken.entry(rule.clone()).or_insert(0);
    if *k >= *each {
        return;
    }
    let mut refuse = |w: &'static str| {
        if why.insert(w) {
            eprintln!("class capture: not written: {w} ({rule})");
        }
    };
    let c = match device_class(plan, j, preset, &Inputs, atoms) {
        Ok(c) => c,
        Err(w) => return refuse(w),
    };
    if c.blocks.iter().any(|b| b.far().is_some()) {
        return refuse("a relation whose rows reach a far block");
    }
    // A probe of an index not built: the device's launch builds it (`DeviceClass::wants`), a replay of the capture none.
    if !c.wants.is_empty() {
        return refuse("a probe of no index built");
    }
    let mut ins = c.blocks.iter();
    // Each part's block, the chain's in order (its emit, past the chain, none: the replay collects its rows).
    let mut part_block: Vec<Option<&rerail_blocks::block::Block>> = c.chain.iter().map(|name| rerail_join_classes::device::reads_block(name).then(|| ins.next().map(|b| &*b.facts.block)).flatten()).collect();
    part_block.resize(c.parts.len(), None);
    let head: Vec<HeadCol> = j.out.iter().enumerate().map(|(col, t)| match *t {
        Term::Slot(s) => HeadCol::Slot(s),
        Term::Const(v) => HeadCol::Const(v),
        Term::Cat(..) => HeadCol::Slot(plan.cat_head.iter().find(|&&(c, _)| c == col).map_or(usize::MAX, |&(_, s)| s)),
    }).collect();
    let runs = atoms.runs();
    let runs: Vec<(rerail_blocks::atoms::Run, &rerail_blocks::block::Block)> = runs.iter().map(|(r, b)| (*r, &**b)).collect();
    let chain: Vec<&str> = c.chain.clone();
    let rec = Record { rule: &rule, chain: &chain, head: &head, made: &plan.made_head, walk_ns, class_ns, parts: &c.parts, part_block: &part_block, runs: &runs, walked };
    let name = format!("{:016x}-{}", {
        use std::hash::{BuildHasher, BuildHasherDefault};
        BuildHasherDefault::<rustc_hash::FxHasher>::default().hash_one(&rule)
    }, *k);
    match write(dir, &name, &rec) {
        Ok(_) => *k += 1,
        Err(e) => eprintln!("class capture: {name}: {e}"),
    }
}

/// Each step's input as a check's message names it: its rows and its dead ones.
fn first_rows(j: &JoinRule) -> String {
    let each: Vec<String> = j.steps.iter().enumerate().filter_map(|(i, s)| match s {
        Step::Atom { src: Src::In(r, ix), .. } => {
            let rel = j.src_in(r, ix).0;
            let dead: u32 = rel.dead.iter().map(|w| w.count_ones()).sum();
            Some(format!("step {i}: {} rows, {dead} dead{}", rel.len(), if rel.view.is_some() { ", a view" } else { "" }))
        }
        Step::Atom { src: Src::Delta(_), .. } => Some(format!("step {i}: a delta")),
        _ => None,
    }).collect();
    let fused: Vec<String> = (0..j.steps.len()).filter_map(|i| j.fused_at(i).map(|f| format!("step {i} fuses {} steps, tests at {:?}", f.steps, f.tests.iter().map(|t| i + 1 + t.at).collect::<Vec<_>>()))).collect();
    let ranges: Vec<String> = j.ranges.iter().enumerate().filter_map(|(i, r)| r.map(|r| format!("step {i} ranged col {} lo {:?} hi {:?} doc {}", r.col, r.lo.map(|(k, e)| (format!("{k:?}"), e)), r.hi.map(|(k, e)| (format!("{k:?}"), e)), r.doc))).collect();
    let plan = j.class.get().and_then(|p| p.as_ref().ok()).map(|p| p.parts());
    format!("its inputs {}; {}; ranges {:?}; cells {}; class parts {plan:?}", each.join("; "), fused.join("; "), ranges, j.cells.is_some())
}

/// Where a class's rows (`class`) and the walk's (`walked`), each `w` wide, differ as a check's message names it: the
/// rows only one side made (a few of each), and its repeats.
fn row_diff(class: &[i64], walked: &[i64], w: usize, doc: &dyn Fn(i64) -> i64) -> String {
    let count = |v: &[i64]| {
        let mut m: std::collections::BTreeMap<Vec<i64>, u64> = std::collections::BTreeMap::new();
        for r in v.chunks(w) {
            *m.entry(r.to_vec()).or_default() += 1;
        }
        m
    };
    let (c, k) = (count(class), count(walked));
    let only = |a: &std::collections::BTreeMap<Vec<i64>, u64>, b: &std::collections::BTreeMap<Vec<i64>, u64>| {
        a.iter().filter(|(r, n)| b.get(*r) != Some(*n)).take(4).map(|(r, n)| format!("{r:?} (documents {:?})x{n}/{}", r.iter().map(|&v| doc(v)).collect::<Vec<_>>(), b.get(r).copied().unwrap_or(0))).collect::<Vec<_>>()
    };
    format!("rows the class made otherwise {:?}, the walk {:?}", only(&c, &k), only(&k, &c))
}

impl Check {
    /// The walk's rows made (`n`), rows (a binding's at a time) and counts (`arrive_at`'s), against the class's: a
    /// difference is a defect of the class, named with the rule's steps.
    pub(super) fn compare(self, j: &JoinRule, n: u64, counts: &[[u64; 2]], work: u64) {
        let class = self.class.expect("a checked walk's class run");
        // A chain with no signature (`Unfit`) ran nothing: the walk's rows alone, nothing to compare.
        if class.unfit {
            return;
        }
        let w = j.out.len().max(1);
        // A class that passed over repeats (`Ordered::repeat`) made a binding's rows fewer times: its distinct rows the
        // walk's, its counts past them fewer.
        let repeats = class.repeats > 0;
        // An offering class with no cut (`Made::uncut`) made a binding's rows past the tail again (the head's dedup
        // drops them): its distinct rows the walk's, its counts the walk's before the tail.
        let uncut = class.uncut;
        let sorted = |v: &[i64]| {
            let mut rows: Vec<&[i64]> = v.chunks(w).collect();
            rows.sort_unstable();
            if repeats || uncut.is_some() {
                rows.dedup();
            }
            rows.into_iter().flatten().copied().collect::<Vec<i64>>()
        };
        let shape = shape_key(j);
        let rows = class.aside.as_deref().unwrap_or(&[]);
        // An uncut class makes a binding's head row again for each row past the tail: at least the walk's.
        assert!(
            repeats || if uncut.is_some() { class.n >= n } else { class.n == n },
            "a class made other rows than the walk ({shape}): {} against {n}; its steps' counts {:?} against {counts:?}, {}; {}; {}\n{}",
            class.n,
            class.counts,
            if self.each.is_some() { "for each value" } else { "once" },
            first_rows(j),
            row_diff(rows, &self.walked, w, &|v| j.document(v)),
            format!("{}\n{}", class.diag, super::rule_detail(j))
        );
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
        let upto = uncut.map_or(counts.len(), |t| t.min(counts.len()));
        assert!(repeats || class.counts.get(..upto) == counts.get(..upto), "a class counts otherwise than the walk ({shape}): {:?} against {counts:?}\n{}\nparts: {}\ncells: {}", class.counts, super::rule_detail(j), j.class.get().and_then(|p| p.as_ref().ok()).map_or(String::new(), |p| p.parts().to_string()), j.cells.is_some());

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

/// The rows a class on the device reads that are not an input's (decision 0724, step 4): a recursive component's
/// heads, which its rounds read on the device (`join_classes::device::run_rounds`). `head(r)`: relation `r`'s head,
/// its relation in its block and its place among the component's heads. `map(h, cols, delta)`: the place of head
/// `h`'s map by columns `cols` (in order), of its delta or its rows so far, among the component's maps, made the
/// first time one asks for it; a probe of the head keyed by them reads it.
pub trait CompRows {
    fn head(&self, r: usize) -> Option<(crate::code_rule_dsl::facts::rows::InBlock, usize)>;
    fn map(&self, h: usize, cols: &[u32], delta: bool) -> usize;
}

/// A stratum's inputs alone: no component's rows.
pub struct Inputs;
impl CompRows for Inputs {
    fn head(&self, _: usize) -> Option<(crate::code_rule_dsl::facts::rows::InBlock, usize)> {
        None
    }
    fn map(&self, _: usize, _: &[u32], _: bool) -> usize {
        unreachable!("no head, no map")
    }
}

/// The rows an atom over `src` reads on the device: the block holding them, each of `cols` where it lies there (a
/// whole view's source's column), and where a component's head, the head's place and whether its delta.
fn source(j: &JoinRule, src: &Src, cols: &[usize], comp: &dyn CompRows) -> std::result::Result<(crate::code_rule_dsl::facts::rows::InBlock, Vec<usize>, Option<(usize, bool)>), &'static str> {
    match src {
        Src::In(rel, _) => {
            // Its dead rows marked in its block (`InRel::in_block`'s kills), which every part skips.
            let rel = j.bound(rel);
            let (b, _) = super::device_placed(rel).ok_or("an input in no block")?;
            Ok((b, cols.iter().map(|&x| super::owner_col(rel, x)).collect(), None))
        }
        &Src::Delta(r) | &Src::Full(r) => {
            let (b, h) = comp.head(r).ok_or("an atom over a component's rows")?;
            Ok((b, cols.to_vec(), Some((h, matches!(src, Src::Delta(_))))))
        }
        Src::FullMulti(..) => Err("an atom over a component's rows of several waves"),
    }
}

/// A rule's class as the device runs it (decision 0724, step 4): its chain's parts' names, each part's record (the
/// emit's last, its head's relation set when the head is made), and the blocks its relation-reading parts read, in
/// the chain's order, each held while the run reads it (`InBlock`).
pub struct DeviceClass {
    pub chain: Vec<&'static str>,
    pub parts: Vec<rerail_join_classes::device::ClassPart>,
    pub blocks: Vec<crate::code_rule_dsl::facts::rows::InBlock>,
    /// The far base of each of `blocks`' relations' chains (`InBlock::far`, decision 0353 step 6: an export's parts,
    /// each batch's rows in its own block), at its place: the block it lies in, bound beside it, and the chain's far
    /// link's offset in the relation's block (`InBlock::far_link_at`), which the kernel reads it through
    /// (`RuleRun::fars`).
    pub fars: Vec<Option<(std::sync::Arc<crate::code_rule_dsl::facts::rows::Facts>, usize)>>,
    /// The head's slots (its columns not constants).
    pub slots: Vec<usize>,
    /// Whether a part of it reads or makes texts (`MadeText`, `TextIs`, `TextOp`, `Func`): its run binds the atoms'
    /// directory they read symbols through.
    pub texts: bool,
    /// Whether a part of it walks a text test's table (`Func`): its run binds the automata block that holds it
    /// (`text::automata`), and the store's one rolling cache its verdicts are kept in.
    pub automata: bool,
    /// Whether a part of it keeps its texts in the store's one rolling cache (a text function's, decision 0478 step
    /// 2e): its run binds the cache, as a text test's does.
    pub kept: bool,
    /// Its probes' screens' filters (decision 0488, `screened`), held while the run reads them: their blocks bound among
    /// its slots (`RuleRun::screens`).
    pub screens: Vec<std::sync::Arc<crate::code_rule_dsl::logic::bloom::Kept>>,
    /// The head's columns of made texts (`Plan::made_head`'s): each the atom it is, else a value in the launch's
    /// arena the host names once the run is done (`StratumRan::arena`).
    pub made: Vec<usize>,
    /// Each part's steps (`Plan::steps`: its first and how many), and the rule's steps.
    pub steps: Vec<(usize, usize)>,
    pub nsteps: usize,
    /// The indexes its probes want that their relations have not built (the fixes' "index builds in the classes"):
    /// each its part, its relation's place in `blocks`, and its key's columns. Its part's index is the caller's to
    /// set: found built, taken from another's build, or built in the classes' own launch (`ClassPart::index`).
    pub wants: Vec<(usize, usize, Vec<u16>)>,
    /// The views its parts read in place (`ClassPart::viewed`, decision 0353 step 4d): each its part's place in the chain,
    /// what its reads reach (bound among the run's slots, `rerail_join_classes::device::ViewBinds`), and a `has` axis's
    /// set's kind atoms.
    pub views: Vec<(usize, crate::code_rule_dsl::facts::vtab::ViewInPlace, Option<std::sync::Arc<[i64]>>)>,
}

/// Whether `step` is an atom over a view the device reads in place (`device_read`'s `viewed`: a walked axis, a view
/// filtered by constants, a whole view), which a part of its class reads as the program's stage does.
fn in_place(j: &JoinRule, step: &Step) -> bool {
    let Step::Atom { src: Src::In(rel, ix), keys, .. } = step else { return false };
    let kcols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
    super::device_viewed(j.src_in(rel, ix).0, &kcols, true, super::STAGE_KEYS)
}

/// A probe's part `part` of `src` keyed by its first `nk` columns of `cols` (the relation's own), screened as the
/// program's stage is (`screen_of`, decision 0488): the kept filter of the first key's column whose sketch keeps one
/// (its sketches counting every row: `InRel::kept_keys`), by reference, held by the class. An input's only: a head's
/// rows have no sketch.
fn screened(j: &JoinRule, src: &Src, cols: &[usize], nk: usize, c: &mut DeviceClass, part: rerail_join_classes::device::ClassPart) -> rerail_join_classes::device::ClassPart {
    let Src::In(rel, _) = src else { return part };
    if !crate::code_rule_dsl::logic::bloom::kept_keys_read() {
        return part;
    }
    let rel = j.bound(rel);
    for (q, &col) in cols.iter().take(nk.min(8)).enumerate() {
        let Some(kept) = rel.kept_keys(col) else { continue };
        let b = kept.in_block();
        let Some(r) = rerail_blocks::descriptor::of_address(b.facts().block.ptr::<u8>(b.at()) as usize) else { continue };
        c.screens.push(kept.clone());
        return part.screened(q, r);
    }
    part
}

/// The index of `b`'s relation on `key` its probe (part `part`, `b` its `at`th block) reads: built, else wanted of
/// the caller (`DeviceClass::wants`), 0 meanwhile. Not a relation whose base lies in another block, which the classes'
/// builder reads no rows of.
fn index_or_wanted(b: &crate::code_rule_dsl::facts::rows::InBlock, key: &[u16], part: usize, at: usize, wants: &mut Vec<(usize, usize, Vec<u16>)>) -> std::result::Result<usize, &'static str> {
    if let Some(i) = b.relation().find_index_from(key, 0, b.rows) {
        return Ok(i);
    }
    let r = b.relation();
    if r.far_base() {
        return Err("a probe of no index built, of a relation whose base is in another block");
    }
    // A view's home of no columns: its keys are read elsewhere (`build_index_hashed`), not by the classes' builder.
    if r.arity == 0 {
        return Err("a probe of no index built, of a view's relation of no columns");
    }
    // A delta's rows (`base_rows..`) are no index of rows `0..` (the program's builds refuse it too).
    if r.base_rows != 0 && !r.continues() {
        return Err("a probe of no index built, of a delta's rows");
    }
    wants.push((part, at, key.to_vec()));
    Ok(0)
}

impl DeviceClass {
    /// Each step's rows in and out of `runs` runs of it on the device, as the CPU's class counts them (`step_outs`):
    /// from its parts' rows out (`counts`, `Ran::counts`) and passed counts (`passed`, `Ran::passed`). A filter's
    /// steps its passed bits', an atom's fused steps before its last its matches' then its bits', and any other
    /// step the part's rows out.
    pub fn step_counts(&self, runs: u64, counts: &[u32], passed: &[Vec<u32>]) -> Vec<[u64; 2]> {
        let mut out = vec![[0u64; 2]; self.nsteps];
        if let Some(o) = out.first_mut() {
            o[0] = runs;
        }
        for (p, &(i, span)) in self.steps.iter().enumerate() {
            let rows = u64::from(counts.get(p).copied().unwrap_or(0));
            let passed = passed.get(p).map_or(&[][..], Vec::as_slice);
            let bit = |x: usize| passed.get(x).map_or(rows, |&n| u64::from(n));
            for q in 0..span {
                out[i + q][1] = match self.chain[p] {
                    "Filter" => bit(1 + q),
                    "Map" | "Pass" => rows,
                    _ if q + 1 < span => bit(q),
                    _ => rows,
                };
            }
        }
        for s in 1..out.len() {
            out[s][0] = out[s - 1][1];
        }
        out
    }
}

/// `j`'s class as the device runs it (`DeviceClass`), its form the one that collects every row (`Plan::all`), with
/// the slots `preset` holds constants: or why it has none on the device. Its parts are the device's
/// (`join_classes/src/parts.uglykl`) and read their inputs where their blocks hold them (`device_placed`), each probe
/// by the relation's own index of its keys, built before (decision 0707); its head's terms are slots.
pub(super) fn device_class(plan: &Plan, j: &JoinRule, preset: &[(usize, i64)], comp: &dyn CompRows, atoms: &crate::content_store::atoms::Atoms) -> std::result::Result<DeviceClass, &'static str> {
    use rerail_join_classes::device::ClassPart;
    // The device's classes read a node's document as its top half: a based cell's (a chunk's node, decision 0724 §9)
    // is its page's, which the join program reads through the cells' node view (`Cells::node_view`).
    if j.cells.is_some() && (j.steps.iter().any(|s| matches!(s, Step::Doc { .. } | Step::DocOf { .. })) || plan.fused.iter().flatten().any(|f| f.columns.iter().any(|w| matches!(w, rowcode::Word::Doc(_))) || f.params.iter().any(|p| p.doc))) {
        return Err("a node's document where its chunk has cells (the classes read no node view of cells)");
    }
    let kinds = plan.kinds(true).ok_or("no class of the form that collects")?;
    let preset_of = |s: usize| preset.iter().find(|&&(p, _)| p == s).map(|&(_, v)| v);
    let val = |k: Key| match k {
        Key::Const(v) => Val::Const(v),
        Key::Slot(s) => preset_of(s).map_or(Val::Slot(s), Val::Const),
    };
    let mut c = DeviceClass { chain: Vec::new(), parts: Vec::new(), blocks: Vec::new(), fars: Vec::new(), slots: Vec::new(), texts: false, automata: false, kept: false, screens: Vec::new(), made: Vec::new(), steps: plan.steps.clone(), nsteps: j.steps.len(), wants: Vec::new(), views: Vec::new() };
    // The made texts kept in the store's one rolling cache (decision 0478 step 2e): each slot's source symbol's slot
    // and its chain of functions (`setfix::kept_text`'s naming, the join program's `keep_text`).
    let mut chains: std::collections::HashMap<usize, (usize, String)> = std::collections::HashMap::new();
    for (q, &kind) in kinds.iter().enumerate() {
        let (i, span) = plan.steps[q];
        let fused = plan.fused[q].as_ref();
        let step = &j.steps[i];
        // A first atom keyed by constants alone over a relation in its block is the device's scan of their bucket.
        c.chain.push(match kind {
            Kind::ViewScan => "Scan",
            Kind::ViewJoin => "Probe",
            Kind::ViewSemi => "Semi",
            Kind::ViewAnti => "Anti",
            Kind::NodeText => "MadeText",
            _ => kind.name(),
        });
        let part = match kind {
            // A view read in place (decision 0353 step 4d), as the program's stage reads it (`resident`): each column at
            // the view's place, its constants keys of the part, a binding's candidates found by the walk the program's
            // batch would choose (`Batch::by_has`, `by_parent`, `by_own`, `by_unit`, `by_kind`), each row read where the
            // view lies. A view probed by no walk is indexed by the program, which the classes have no form of.
            Kind::Scan | Kind::Probe | Kind::Semi | Kind::Anti | Kind::ViewScan | Kind::ViewJoin | Kind::ViewSemi | Kind::ViewAnti if in_place(j, step) => {
                use crate::code_rule_dsl::facts::vtab::syntax::device_chunk::{VIEW_CHILD, VIEW_FIELD, VIEW_LOC_DOCOF, VIEW_LOC_LINE, VIEW_NODE, VIEW_UNIT, read_kind};
                use rerail_join_classes::device::{CPW_HAS_DOWN, CPW_HAS_UP, CPW_KIND, CPW_OWN, CPW_PARENT, CPW_ROWS, CPW_UNIT, HAS_AXIS};
                let Step::Atom { src: Src::In(name, ix), keys, binds, tests, .. } = step else { unreachable!("`in_place`'s atom") };
                let rel = j.src_in(name, ix).0;
                let kcols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
                let read = super::device_read(rel, &kcols, true, super::STAGE_KEYS);
                let view = rel.view.as_ref().ok_or("a view read in place of no view")?;
                // Each of its columns' place in the view (the program's `place`), its constants (a filtered view's), its
                // reads, its rows, and a walked axis's set and axis.
                let whole = |c: usize| Some(super::owner_col(rel, c)).filter(|&o| o != u32::MAX as usize);
                let (place, consts, at, rows, has): (Vec<Option<usize>>, Vec<(usize, i64)>, _, usize, Option<(std::sync::Arc<[i64]>, u32)>) = match read {
                    super::DeviceRead::Axis => {
                        let w = view.src.has_walk().ok_or("a walked axis of no walk")?;
                        let place = (0..rel.k).map(|c| whole(c).filter(|&o| o < 2)).collect();
                        (place, Vec::new(), w.view, w.nodes, Some((w.kinds, w.axis)))
                    }
                    super::DeviceRead::FilteredView => {
                        let d = view.src.device_view().ok_or("a filtered view the device reads in no place")?;
                        ((0..rel.k).map(|c| view.column_read(c)).collect(), view.eqs().to_vec(), d.in_place, d.rows, None)
                    }
                    _ => {
                        let d = view.src.device_view().ok_or("a whole view the device reads in no place")?;
                        ((0..rel.k).map(whole).collect(), Vec::new(), d.in_place, rel.len() - rel.ndead, None)
                    }
                };
                // Its keys, binds and tests over the view's columns; its constants keys after its own.
                let col = |c: usize| place.get(c).copied().flatten().unwrap_or(usize::MAX);
                let mut vkeys: Vec<(usize, Key)> = keys.iter().map(|&(c, k)| (col(c), k)).collect();
                vkeys.extend(consts.iter().map(|&(c, v)| (c, Key::Const(v))));
                let vbinds: Vec<(usize, usize)> = binds.iter().map(|&(c, s)| (col(c), s)).collect();
                let vtests: Vec<(usize, usize)> = tests.iter().map(|&(a, b)| (col(a), col(b))).collect();
                let (mut cols, mut prog) = prog_of(&vkeys, if fused.is_some() { &[] } else { &vbinds }, &vtests);
                if let Some(f) = fused {
                    let none = |_: usize| None;
                    fuse_into(&mut cols, &mut prog, f, &col, &val, matches!(kind, Kind::Scan | Kind::ViewScan).then_some(&none as &dyn Fn(usize) -> Option<usize>));
                }
                if cols.contains(&usize::MAX) {
                    return Err("a view's column it reads none of");
                }
                let (nk, by) = (vkeys.len(), &cols[..keys.len()]);
                let keyed = &cols[..nk];
                let dir = at.dir_ref().ok_or("a view's directory in no block")?;
                let k = at.kind;
                let own = if (1 + VIEW_LOC_LINE..=1 + VIEW_LOC_DOCOF).contains(&k) || k == read_kind(VIEW_UNIT) { 0 } else if k == 1 + VIEW_FIELD { 2 } else { 1 };
                let owns = k == 1 + VIEW_NODE || k == 1 + VIEW_CHILD || k == 1 + VIEW_FIELD || own == 0;
                let table = view.src.kind_table().filter(|t| at.dir != 0 && t.dir == at.dir);
                let (walk, vset, nset) = match &has {
                    Some((kinds, axis)) => {
                        if !tests.is_empty() || kinds.len() >= 1 << HAS_AXIS || *axis > 3 {
                            return Err("a walked axis tested on its columns, or its set past a part's bits");
                        }
                        let walk = match by {
                            [0] | [0, 1] | [1, 0] => CPW_HAS_UP,
                            [1] => CPW_HAS_DOWN,
                            _ => return Err("a has axis probed by none of its columns"),
                        };
                        (walk, 0, kinds.len() as u32 | axis << HAS_AXIS)
                    }
                    None if (k == 1 + VIEW_CHILD || k == 1 + VIEW_FIELD) && by.first() == Some(&0) && !by.contains(&own) => (CPW_PARENT, 0, 0),
                    None if owns && by.contains(&own) => (CPW_OWN, 0, 0),
                    None if k == read_kind(VIEW_UNIT) && by == [1] => (CPW_UNIT, 0, 0),
                    None if k == 1 + VIEW_NODE && keyed.contains(&2) && !keyed.contains(&1) && let Some(t) = table => (CPW_KIND, dir - t.dir_at + t.at, 0),
                    None if keys.is_empty() => (CPW_ROWS, 0, 0),
                    None => return Err("a view probed by no walk of it (its index is the program's)"),
                };
                let kv: Vec<(Val, usize)> = vkeys.iter().zip(keyed).map(|(&(_, k), &c)| (val(anti_key(&plan.anti, k)), c)).collect();
                if matches!(kind, Kind::Scan | Kind::ViewScan) && kv.iter().any(|(v, _)| matches!(v, Val::Slot(_))) {
                    return Err("a first atom keyed by a slot");
                }
                let part = ClassPart::probe(0, 0, &kv, &cols[nk..], &prog)?.viewed(dir, k, rows as u32, walk, vset, nset);
                c.views.push((c.parts.len(), at, has.map(|h| h.0)));
                part
            }
            Kind::Filter if fused.is_none() => {
                let (Some(op), Step::Func { args, out, .. }) = (arith_of(step), step) else { return Err("a filter of no program the device has") };
                let mut prog = RowProg::default();
                let (mut sources, mut at) = (0u32, [0u32; 2]);
                for (k, &a) in args.iter().enumerate().take(2) {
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
                ClassPart::filter(&prog)?
            }
            Kind::Filter => {
                let mut prog = RowProg::default();
                record_prog(fused.expect("a filter's program"), &mut Col::Slot, &mut |k| Ok(match val(k) {
                    Val::Const(v) => Col::Const(v),
                    Val::Slot(s) => Col::Slot(s),
                }), true, &mut prog)?;
                ClassPart::filter(&prog)?
            }
            Kind::Map => {
                let mut binds = Vec::new();
                for s in &j.steps[i..i + span] {
                    let (a, b, doc) = match *s {
                        Step::Let { a, b } => (a, b, false),
                        Step::DocOf { out, n, bind: true } => (out, n, true),
                        _ => return Err("a map of steps that bind no slot"),
                    };
                    let src = match val(b) {
                        Val::Slot(s) => Col::Slot(s),
                        Val::Const(v) => Col::Const(v),
                    };
                    binds.push((Read { src, doc }, a));
                }
                ClassPart::map(&binds)?
            }
            Kind::Pass => ClassPart::pass(),
            Kind::ViewScan if q > 0 || !plan.first_consts => return Err("a view part (the device reads views in their blocks only)"),
            Kind::Scan | Kind::Probe | Kind::Semi | Kind::Anti | Kind::ViewScan => {
                let Step::Atom { src, keys, binds, tests, .. } = step else { return Err("an atom's part of no atom") };
                // A range a later comparison makes of its rows (`Ranged`) only narrows what the CPU reads: the comparison
                // is a step of its own, which the class's filter applies to every row the part reads.
                let (mut cols, mut prog) = prog_of(keys, if fused.is_some() { &[] } else { binds }, tests);
                if let Some(f) = fused {
                    let none = |_: usize| None;
                    fuse_into(&mut cols, &mut prog, f, &|c| c, &val, matches!(kind, Kind::Scan | Kind::ViewScan).then_some(&none as &dyn Fn(usize) -> Option<usize>));
                }
                let (b, owned, over) = source(j, src, &cols, comp)?;
                let nk = keys.len();
                let key: Vec<u16> = owned[..nk].iter().map(|&x| x as u16).collect();
                let at = b.at as u64;
                // A part over a component's head: its delta or rows so far, a keyed one through the head's map of its
                // keys (`run_rounds`).
                let headed = |p: ClassPart| match over {
                    Some((h, d)) => p.over_head(h, d, (!key.is_empty()).then(|| comp.map(h, &key.iter().map(|&x| u32::from(x)).collect::<Vec<_>>(), d))),
                    None => p,
                };
                let part = if kind == Kind::Scan {
                    if !keys.is_empty() {
                        return Err("a first atom keyed");
                    }
                    headed(ClassPart::scan(at, &owned, &prog)?)
                } else if kind == Kind::ViewScan {
                    if over.is_some() {
                        return Err("a first atom keyed by constants over a component's rows");
                    }
                    let index = index_or_wanted(&b, &key, c.parts.len(), c.blocks.len(), &mut c.wants)?;
                    let kv = keys.iter().enumerate().map(|(q, &(_, k))| match val(anti_key(&plan.anti, k)) {
                        Val::Const(v) => Ok((v, owned[q])),
                        Val::Slot(_) => Err("a first atom keyed by a slot"),
                    }).collect::<std::result::Result<Vec<(i64, usize)>, _>>()?;
                    ClassPart::scan_by(at, index, &kv, &owned[nk..], &prog)?
                } else {
                    // No keys: every row, by id (`cp_bucket`), no index; a head's through its map.
                    let index = if key.is_empty() || over.is_some() { 0 } else { index_or_wanted(&b, &key, c.parts.len(), c.blocks.len(), &mut c.wants)? };
                    let kv: Vec<(Val, usize)> = keys.iter().enumerate().map(|(q, &(_, k))| (val(anti_key(&plan.anti, k)), owned[q])).collect();
                    let p = headed(ClassPart::probe(at, index, &kv, &owned[nk..], &prog)?);
                    screened(j, src, &cols, nk, &mut c, p)
                };
                // Its input's dead rows marked by its kills' bits (`InRel::in_block`).
                let part = part.killed(b.dead as u64);
                c.blocks.push(b);
                part
            }
            Kind::Agg => {
                let &Step::Scalar { ref src, ref keys, ref tests, col, kind, out, bind, bound: limit, .. } = step else { return Err("an aggregate's part of no aggregate") };
                // Decision 0511 §4: the device refuses a bounded least or most.
                if limit.is_some() {
                    return Err("a bounded aggregate (the device has no form of it)");
                }
                // Its probe's columns: its keys', its tests', then the value's (the CPU's `AggSetup`'s).
                let (mut cols, prog) = prog_of(keys, &[], tests);
                let col = col.map(|c| cols.iter().position(|&x| x == c).unwrap_or_else(|| {
                    cols.push(c);
                    cols.len() - 1
                }));
                let (b, owned, over) = source(j, src, &cols, comp)?;
                let nk = keys.len();
                let key: Vec<u16> = owned[..nk].iter().map(|&x| x as u16).collect();
                let index = if key.is_empty() || over.is_some() { 0 } else { index_or_wanted(&b, &key, c.parts.len(), c.blocks.len(), &mut c.wants)? };
                let kv: Vec<(Val, usize)> = keys.iter().enumerate().map(|(q, &(_, k))| (val(anti_key(&plan.anti, k)), owned[q])).collect();
                let kind = match kind {
                    ScalarKind::Count => 0,
                    ScalarKind::Min => 2,
                    ScalarKind::Max => 3,
                    _ => return Err("an aggregate of no fold the device has"),
                };
                let mut part = ClassPart::agg(b.at as u64, index, &kv, &owned[nk..], &prog, kind, col, bind, out)?;
                part = screened(j, src, &cols, nk, &mut c, part);
                if let Some((h, d)) = over {
                    part = part.over_head(h, d, (!key.is_empty()).then(|| comp.map(h, &key.iter().map(|&x| u32::from(x)).collect::<Vec<_>>(), d)));
                }
                let part = part.killed(b.dead as u64);
                c.blocks.push(b);
                part
            }
            // A text part (`text_step`'s), a site of atoms' ids as the CPU's (`Book::of_ids`): a made text's value its
            // place in the launch's arena, read in its class alone (`made_readers`), or the atom it is.
            Kind::MadeText | Kind::TextIs | Kind::TextOp | Kind::NodeText => {
                use rerail_join_classes::text::{Make, Opnd};
                let op = |o: TOp| match o {
                    TOp::Sym(k) => Opnd::Sym(val(k)),
                    TOp::Cat(a, b, dot) => Opnd::Cat(val(a), val(b), dot),
                    TOp::Made(x) => Opnd::Made(Val::Slot(x)),
                };
                c.texts = true;
                match plan.texts[q].ok_or("a text part of no text")? {
                    TextPart::Made { x, make, to, found, none } => {
                        let make = match make {
                            TMake::Copy => Make::Copy,
                            TMake::Cat { dot, y } => Make::Cat { dot, y: op(y) },
                            TMake::Between { y, z } => Make::Between { y: op(y), z: op(z) },
                            TMake::LitReplace { y, z } => Make::LitReplace { y: Opnd::Sym(val(y)), z: Opnd::Sym(val(z)) },
                            TMake::Digits { n, width } => Make::Digits { n: val(n), width: width.map(val) },
                        };
                        let p = ClassPart::made_text(op(x), make, to, found)?;
                        if none { p.or_none() } else { p }
                    }
                    TextPart::Is { range, y, keep } => ClassPart::text_op(Opnd::Made(Val::Slot(range)), Opnd::Sym(val(y)), 0, keep, false)?,
                    TextPart::Op { x, y, op: o, keep, split } => ClassPart::text_op(op(x), op(y), o, keep, split)?,
                    // A node's text whole, read where its document's source lies through the long-text nodes' view in
                    // place (`Source::node_texts_in_place`), as the program's node-text `ROWTEXT` reads it.
                    TextPart::Node { from, to, found, none, read } => {
                        // The device's node text is a node's text whole (`node_texts_in_place`): no other read.
                        if read != "rr_node_text_any" {
                            return Err("a node's text read the device has no form of");
                        }
                        let Step::Func { texts, .. } = step else { return Err("a node's text of no function") };
                        let h = texts.as_ref().ok_or("a node's text of no long-text nodes bound")?;
                        let src = match &**j.bound(h) {
                            NodeTexts::Held(n) => Some(std::sync::Arc::clone(n)),
                            NodeTexts::At(at) => at.upgrade().and_then(|d| crate::code_rule_dsl::facts::vtab::bound_source_in(&d, crate::code_rule_dsl::facts::vtab::syntax::LONG_TEXT_NODES)),
                        };
                        let view = src.and_then(|s| s.node_texts_in_place()).ok_or("a node's text with no node view in place")?;
                        let dir = view.dir_ref().ok_or("a node view's directory in no block")?;
                        c.views.push((c.parts.len(), view, None));
                        let p = ClassPart::made_text(Opnd::Node(Val::Slot(from)), Make::Copy, to, found)?.node_view(dir);
                        if none { p.or_none() } else { p }
                    }
                    TextPart::Func { .. } | TextPart::Test { .. } | TextPart::StrJoin { .. } => return Err("a text part the device has no form of"),
                }
            }
            // A string join (`TextPart::StrJoin`, the walk's `Step::StrJoin`): its relation probed by the binding's keys
            // as an aggregate's is, its matches' (by..., x) distinct and in order, x's texts joined (`cp_strjoin`).
            Kind::Func if let Some(TextPart::StrJoin { to, test }) = plan.texts[q] => {
                use rerail_join_classes::text::Opnd;
                let Step::StrJoin { src, keys, tests, x, by, sep, .. } = step else { return Err("a string join's part of no string join") };
                let (mut cols, prog) = prog_of(keys, &[], tests);
                let mut place = |c: usize| cols.iter().position(|&y| y == c).unwrap_or_else(|| {
                    cols.push(c);
                    cols.len() - 1
                });
                let xp = (place(x.0), x.1);
                let byp: Vec<(usize, bool)> = by.iter().map(|&(col, sym)| (place(col), sym)).collect();
                let (b, owned, over) = source(j, src, &cols, comp)?;
                let nk = keys.len();
                let key: Vec<u16> = owned[..nk].iter().map(|&x| x as u16).collect();
                let index = if key.is_empty() || over.is_some() { 0 } else { index_or_wanted(&b, &key, c.parts.len(), c.blocks.len(), &mut c.wants)? };
                let kv: Vec<(Val, usize)> = keys.iter().enumerate().map(|(q, &(_, k))| (val(anti_key(&plan.anti, k)), owned[q])).collect();
                c.texts = true;
                let mut part = ClassPart::strjoin(b.at as u64, index, &kv, &owned[nk..], &prog, xp, &byp, Opnd::Sym(Val::Const(*sep)), to, test)?;
                if let Some((h, d)) = over {
                    part = part.over_head(h, d, (!key.is_empty()).then(|| comp.map(h, &key.iter().map(|&x| u32::from(x)).collect::<Vec<_>>(), d)));
                }
                let part = part.killed(b.dead as u64);
                c.blocks.push(b);
                part
            }
            // A text test of constant patterns (`TextPart::Test`): their table (`text::table`, made once into the
            // automata block, where the device reads it), walked over its subject, a symbol or a made text.
            Kind::Func if let Some(TextPart::Test { made }) = plan.texts[q] => {
                use rerail_join_classes::text::Opnd;
                let Step::Test { s: subj, matcher, want, .. } = step else { return Err("a test's part of no test") };
                let m = matcher.as_ref().map(|h| j.bound(h)).ok_or("a text test of a pattern no constant")?;
                let table = crate::code_rule_dsl::text::table::table(m.plans()).map_err(|_| "a text test of no table (a backtracking pattern)")?;
                // A symbol's verdict kept in the store's one rolling cache by the test's id (decision 0478 step 2d),
                // the CPU's too; a made text's is made each time.
                let (x, test) = match (*subj, made & 1 != 0) {
                    (Key::Slot(x), true) => (Opnd::Made(Val::Slot(x)), None),
                    (k, _) => (Opnd::Sym(val(k)), crate::code_rule_dsl::text::table::test_id(m.plans())),
                };
                (c.texts, c.automata) = (true, true);
                // Its parts (`text::table::Table`, one where its plans fit one automaton's states), each walked from its
                // header in the automata block, the test any part's.
                ClassPart::text_test(x, table.automaton.at as u64, table.parts, *want, test)?
            }
            // Any other function (`TextPart::Func`): its device form (`caps::device_fn`), of the row's values, a made
            // text's its place in the arena.
            Kind::Func if let Some(TextPart::Func { to, found, test, made }) = plan.texts[q] => {
                use crate::code_rule_dsl::logic::device::caps::{self, DeviceFn, Names, TextFn as F};
                use rerail_join_classes::device::{NumFn, TextFn};
                use rerail_join_classes::text::Opnd;
                let Step::Func { name, args, texts, .. } = step else { return Err("a function's part of no function") };
                if texts.is_some() {
                    return Err("a node's read (the device's classes read no node source)");
                }
                let text = |k: usize| -> Result<Opnd, &'static str> {
                    let a = *args.get(k).ok_or("a function of fewer arguments than its form")?;
                    Ok(match a {
                        Key::Slot(x) if made >> k & 1 != 0 => Opnd::Made(Val::Slot(x)),
                        a => Opnd::Sym(val(a)),
                    })
                };
                let num = |k: usize| args.get(k).map(|&a| val(a)).ok_or("a function of fewer arguments than its form");
                c.texts = true;
                match caps::device_fn(name.as_str()).ok_or("a function the device has no form of")? {
                    DeviceFn::Names { f, texts } => {
                        let f = match f {
                            Names::Cmp => NumFn::Cmp,
                            Names::Len => NumFn::Len,
                            Names::Instr => NumFn::Instr,
                        };
                        ClassPart::func_num(f, text(0)?, if texts > 1 { Some(text(1)?) } else { None }, to, test)?
                    }
                    dfn @ (DeviceFn::Text { .. } | DeviceFn::RegexReplace) => {
                        // A regex's replacement or capture group: its regex and its replacement or group constants,
                        // its automata or program made once (`text::table::replacer`, `group_program`) into the
                        // automata block, walked where it holds them.
                        let name_of = |k: usize| -> Result<String, &'static str> {
                            let Some(Val::Const(v)) = args.get(k).map(|&a| val(a)) else { return Err("a regex's function of a regex or argument not a constant") };
                            let a = crate::content_store::atoms::Sym::try_from(v).map_err(|_| "a regex's function of a regex or argument no symbol")?;
                            let mut b = String::new();
                            if atoms.with_str(a, |t| b.push_str(t)).is_none() {
                                b.push_str(&atoms.value(a).ok().flatten().ok_or("a regex's function of a regex or argument no atom")?);
                            }
                            Ok(b)
                        };
                        let rx: Option<(TextFn, u64)> = match dfn {
                            DeviceFn::RegexReplace => {
                                let (pattern, with) = (name_of(1)?, name_of(2)?);
                                if with.contains('$') {
                                    return Err("a regex's replacement naming a group ($)");
                                }
                                let r = crate::code_rule_dsl::text::table::replacer(&pattern).map_err(|_| "a regex the device's replacement has no automata of")?;
                                Some((TextFn::RxReplace, r.automaton.at as u64))
                            }
                            DeviceFn::Text { f: F::RxGroup | F::RxExtract, .. } => {
                                use crate::code_rule_dsl::text::table::{Group, group_program};
                                let group = if name.as_str() == "rx_extract" {
                                    let Some(Val::Const(i)) = args.get(2).map(|&a| val(a)) else { return Err("rx_extract of a group not a constant") };
                                    Group::Index(usize::try_from(i).map_err(|_| "rx_extract of a negative group")?)
                                } else {
                                    Group::Name(name_of(2)?)
                                };
                                let g = group_program(&name_of(1)?, &group).map_err(|_| "a capture group the device has no program of")?;
                                // Its scratch (64 bytes a unit) within a SIMD group's (`CP_RX_WORDS`).
                                if g.scratch * 16 > rerail_join_classes::device::RX_WORDS {
                                    return Err("a capture group's program past a SIMD group's scratch");
                                }
                                Some((TextFn::RxGroup, g.automaton.at as u64))
                            }
                            // Unicode's lowercase: its table (`text::table::lower`), made once into the automata block.
                            DeviceFn::Text { f: F::Lower, .. } => {
                                let l = crate::code_rule_dsl::text::table::lower().map_err(|_| "the device's lowercase table not made")?;
                                Some((TextFn::Lower, l.automaton.at as u64))
                            }
                            _ => None,
                        };
                        c.automata |= rx.is_some();
                        let f = match dfn {
                            DeviceFn::Text { f, .. } => f,
                            _ => F::Lower,
                        };
                        let (f, nums, set) = match f {
                            _ if let Some((form, _)) = rx => (form, 0, false),
                            F::Head => (TextFn::Head, 0, false),
                            F::Dir => (TextFn::Dir, 0, false),
                            F::Substr => (TextFn::Substr, 2, false),
                            F::Slice => (TextFn::Slice, 2, false),
                            F::SqlSubstr => (TextFn::SqlSubstr, 2, false),
                            F::AsciiLower => (TextFn::AsciiLower, 0, false),
                            F::AsciiUpper => (TextFn::AsciiUpper, 0, false),
                            F::PkgUp => (TextFn::PkgUp, 1, false),
                            F::Trim => (TextFn::Trim, 0, false),
                            F::LTrim => (TextFn::LTrim, 0, false),
                            F::TrimSet => (TextFn::TrimSet, 0, true),
                            F::LTrimSet => (TextFn::LTrimSet, 0, true),
                            F::RTrimSet => (TextFn::RTrimSet, 0, true),
                            _ => return Err("a text function the device's class has no form of"),
                        };
                        // Kept by its chain from a source symbol, an input's column's (or a kept text of one), where
                        // its other arguments are constants.
                        let consts: Option<Vec<i64>> = args[1..].iter().map(|a| match *a { Key::Const(c) => Some(c), Key::Slot(_) => None }).collect();
                        let kept = match (args.first(), consts) {
                            (Some(&Key::Slot(x)), Some(consts)) if !test => {
                                let from = if made & 1 == 0 && j.steps.iter().any(|s| matches!(s, Step::Atom { binds, .. } if binds.iter().any(|&(_, b)| b == x))) {
                                    Some((x, String::new()))
                                } else {
                                    chains.get(&x).cloned()
                                };
                                from.and_then(|(src, chain)| {
                                    let chain = format!("{chain}/{name}{consts:?}");
                                    let id = crate::code_rule_dsl::text::automata::text_functions(&chain)?;
                                    if !found {
                                        chains.insert(to, (src, chain));
                                    }
                                    Some((id, val(Key::Slot(src))))
                                })
                            }
                            _ => None,
                        };
                        c.kept |= kept.is_some();
                        let (n0, n1) = (if nums > 0 { Some(num(1)?) } else { None }, if nums > 1 { Some(num(2)?) } else { None });
                        let y = if f == TextFn::RxReplace { Some(text(2)?) } else if set { Some(text(1)?) } else { None };
                        let part = ClassPart::func_text(f, text(0)?, y, n0, n1, to, found, test, kept)?;
                        match rx {
                            Some((_, at)) => part.automata_at(at),
                            None => part,
                        }
                    }
                    _ => return Err("a function the device's class has no form of"),
                }
            }
            _ => return Err("a part the device has no form of"),
        };
        // A function binds a block (its string join's relation's, `cp_strjoin`): one of no relation its chain's first,
        // unread.
        if kind == Kind::Func && !matches!(plan.texts[q], Some(TextPart::StrJoin { .. })) {
            c.blocks.push(c.blocks.first().ok_or("a function before its chain's first block")?.clone());
        }
        c.parts.push(part);
    }
    let mut head = Vec::with_capacity(j.out.len());
    let mut made = Vec::new();
    for (col, t) in j.out.iter().enumerate() {
        head.push(match *t {
            Term::Slot(s) if plan.made_head.contains(&s) => {
                c.made.push(col);
                if !made.contains(&s) {
                    made.push(s);
                }
                Val::Slot(s)
            }
            Term::Slot(s) => val(Key::Slot(s)),
            Term::Const(v) => Val::Const(v),
            Term::Cat(..) => {
                let s = plan.cat_head.iter().find(|c| c.0 == col).ok_or("a joined head of no slot")?.1;
                c.made.push(col);
                made.push(s);
                Val::Slot(s)
            }
        });
    }
    c.slots = head.iter().filter_map(|v| match *v {
        Val::Slot(s) => Some(s),
        Val::Const(_) => None,
    }).collect();
    c.parts.push(ClassPart::emit_of(0, &head)?.head_texts(&made)?);
    c.texts |= !made.is_empty();
    c.fars = c.blocks.iter().map(|b| b.far().zip(b.far_link_at())).collect();
    Ok(c)
}
