//! A join step's filters as one row program (decision 0095 §2), run as the transducer's.
//!
//! An atom that binds columns is often followed by steps that only test or compute from what is
//! bound: `lt`, `eq`, `ne`, `in`, `deq`/`dne`, `docof`, `let`. Those steps are fused with the atom: exec's
//! fusion over the rule's plain steps (`rerail_exec::rule::fuse`, its program plain data), here the
//! transducer's `Program` it is run as (`Fused`: `block::BlockProgram` with `rows`). The atom's
//! candidates are gathered a chunk at a time into columns, and the steps run over the chunk as that
//! block program: each test a `Cmp` mask, joined by the mask operations. Its extract pass gives the
//! rows that pass all of them, and only those go on to the next step.
//!
//! What each step reads is one of the row program's inputs (`fuse::Word`): an atom's column, a
//! parameter, a computed value (`@doc(x)`), a test's verdict asked of an input for each row still
//! passing the tests before it (`Fused::tests`; a view's a chunk at once, `Test::view`,
//! `Source::read_own_batch`), a call's value (`Fused::calls`), or a split's part.
//!
//! The steps' observed fanouts (`JoinRule::counts`) stay exact: the program outputs each fused
//! step's running mask, and its popcount is the rows that step passed on.

use rerail_blocks::frame::InlineVec;
use rerail_blocks::vector::Vector;
use rerail_section::Section;
use super::{InRel, Src, Step, steps};
use crate::code_rule_dsl::facts::vtab::{ProbeCursor, Source};
use std::sync::Arc;
use rerail_compiler::block::{BlockOp, BlockProgram, CmpOp, Rhs, RowBatch, RowShape};
use rerail_exec::rule::{self, fuse};

/// The rows gathered before the program runs over them.
pub(super) const CHUNK: usize = 1024;

pub use fuse::{Bind, Call, PairKey, Param, Word};
/// A test fused as a computed column (`fuse::Test`), its view a source of the run's.
pub type Test = fuse::Test<Arc<dyn Source>>;
/// A view's step asked a chunk at a time (`fuse::ViewTest`).
pub type ViewTest = fuse::ViewTest<Arc<dyn Source>>;
/// Exec's plain fused program, its views the run's sources.
pub type Plain = fuse::Fused<Arc<dyn Source>>;

/// An atom fused with the steps after it: exec's plain program (`fuse::Fused`, read through this) and the
/// transducer's row program of its operations.
#[derive(Clone)]
pub struct Fused {
    plain: Plain,
    pub program: BlockProgram,
}

impl std::ops::Deref for Fused {
    type Target = Plain;
    fn deref(&self) -> &Plain {
        &self.plain
    }
}

impl Fused {
    /// `plain` as the transducer runs it: its operations a row program over its columns and parameters, the last
    /// output's rows extracted. `None` where the program does not verify.
    pub fn of(plain: Plain) -> Option<Fused> {
        let ops = plain.ops.iter().map(|op| match *op {
            fuse::Op::Cmp { col, op, rhs, width } => BlockOp::Cmp {
                col,
                op: match op {
                    fuse::Cmp::Eq => CmpOp::Eq,
                    fuse::Cmp::Ne => CmpOp::Ne,
                    fuse::Cmp::Lt => CmpOp::Lt,
                    fuse::Cmp::Le => CmpOp::Le,
                },
                rhs: match rhs {
                    fuse::Rhs::Col(c) => Rhs::Col(c),
                    fuse::Rhs::Param(p) => Rhs::Param(p),
                },
                width,
            },
            fuse::Op::Const(v) => BlockOp::Const(v),
            fuse::Op::Not(a) => BlockOp::Not(a),
            fuse::Op::And(a, b) => BlockOp::And(a, b),
            fuse::Op::Or(a, b) => BlockOp::Or(a, b),
            fuse::Op::Xor(a, b) => BlockOp::Xor(a, b),
            fuse::Op::AndNot(a, b) => BlockOp::AndNot(a, b),
        }).collect();
        let mut outputs: Vector<u16> = Vector::new();
        for &o in &plain.outputs {
            outputs.push(o);
        }
        let extracts = rerail_blocks::vector![plain.outputs[plain.last]];
        let shape = RowShape { columns: plain.columns.len() as u16, params: plain.params.len() as u16, sets: 0 };
        let program = BlockProgram::row_program(shape, ops, outputs, extracts).ok()?;
        Some(Fused { plain, program })
    }
}

/// A rule's steps as exec reads them (`rule::Step`), its inputs numbered as its steps first read them (`ins`).
pub struct Plained {
    pub steps: Vec<rule::Step>,
    pub ins: Vec<Arc<InRel>>,
}

/// `plan`'s steps as plain ones (`Plained`).
pub fn plain(plan: &Section<steps::Plan>) -> Plained {
    use crate::code_rule_dsl::logic::strings::functions::Kind as FnKind;
    let names = plan.names();
    let mut ins: Vec<Arc<InRel>> = Vec::new();
    let mut src = |s: &Src| match s {
        Src::Delta(r) => rule::Src::Delta(*r),
        Src::Full(r) => rule::Src::Full(*r),
        Src::FullMulti(r, cols) => rule::Src::FullMulti(*r, cols.as_slice().to_vec()),
        Src::In(rel, _) => {
            let rel = plan.bound(rel);
            let n = ins.iter().position(|r| Arc::ptr_eq(r, rel)).unwrap_or_else(|| {
                ins.push(Arc::clone(rel));
                ins.len() - 1
            });
            rule::Src::In(n)
        }
    };
    let of = |k: &FnKind| match k {
        FnKind::Text => rule::Of::Text,
        FnKind::Number => rule::Of::Number,
    };
    let steps = plan.steps.iter().map(|s| match s {
        Step::Unused { proof } => rule::Step::Unused { proof: rerail_section::Decode::decode(proof, &names) },
        Step::Atom { src: s, neg, keys, binds, tests } => rule::Step::Atom { src: src(s), neg: *neg, keys: keys.to_vec(), binds: binds.to_vec(), tests: tests.to_vec() },
        Step::Cat { out, a, b, bind } => rule::Step::Cat { out: *out, a: *a, b: *b, bind: *bind },
        Step::Split { whole, a, b, ka, kb, last } => rule::Step::Split { whole: *whole, a: *a, b: *b, ka: *ka, kb: *kb, last: *last },
        Step::Eq { a, b } => rule::Step::Eq { a: *a, b: *b },
        Step::Lt { a, b, or_eq } => rule::Step::Lt { a: *a, b: *b, or_eq: *or_eq },
        Step::Scalar { src: s, keys, tests, col, kind, out, bind, bag, bound } => {
            rule::Step::Scalar { src: src(s), keys: keys.to_vec(), tests: tests.to_vec(), col: *col, kind: *kind, out: *out, bind: *bind, bag: bag.is_some(), bound: *bound }
        }
        Step::Let { a, b } => rule::Step::Let { a: *a, b: *b },
        Step::Ne { a, b } => rule::Step::Ne { a: *a, b: *b },
        Step::Func { name, kinds, args, out, bind, texts, kept } => rule::Step::Func {
            name: name.as_str().to_owned(),
            kinds: kinds.iter().map(of).collect(),
            args: args.to_vec(),
            out: *out,
            bind: *bind,
            texts: texts.is_some(),
            kept: *kept,
        },
        Step::Doc { a, b, eq } => rule::Step::Doc { a: *a, b: *b, eq: *eq },
        Step::DocOf { out, n, bind } => rule::Step::DocOf { out: *out, n: *n, bind: *bind },
        Step::Test { op, s, p, matcher, test, want } => rule::Step::Test { op: String::from(&**op), s: *s, p: *p, matcher: matcher.is_some(), test: *test, want: *want },
        Step::In { a, set, want } => rule::Step::In { a: *a, set: set.as_slice().to_vec(), want: *want },
        Step::StrJoin { src: s, keys, tests, x, by, sep, out, bind } => {
            rule::Step::StrJoin { src: src(s), keys: keys.to_vec(), tests: tests.to_vec(), x: *x, by: by.to_vec(), sep: *sep, out: *out, bind: *bind }
        }
    }).collect();
    Plained { steps, ins }
}

/// The fusions of a rule's steps (`fuse::fuse`), as the transducer runs them.
pub(super) fn fuse(steps: &[rule::Step], lookups: &[bool], views: &impl fuse::Views<Src = Arc<dyn Source>>) -> Vec<Option<Box<Fused>>> {
    fuse::fuse(steps, lookups, views).into_iter().map(|f| f.and_then(Fused::of).map(Box::new)).collect()
}

/// `fuse::fused`, as the transducer runs it.
pub fn fused(binds: &[(usize, usize)], after: &[rule::Step], ask: bool, lookups: &[bool]) -> Option<Fused> {
    fuse::fused(binds, after, ask, lookups).and_then(Fused::of)
}

/// `fuse::spanning`, as the transducer runs it.
pub fn spanning(binds: &[(usize, usize)], after: &[rule::Step], lookups: &[bool]) -> Option<Fused> {
    fuse::spanning(binds, after, lookups).and_then(Fused::of)
}

/// `fuse::fused_calling`, as the transducer runs it.
pub fn fused_calling(binds: &[(usize, usize)], after: &[rule::Step], calls: &dyn Fn(usize) -> bool) -> Option<Fused> {
    fuse::fused_calling(binds, after, calls).and_then(Fused::of)
}

/// `fuse::fused_looking`, as the transducer runs it.
pub fn fused_looking(binds: &[(usize, usize)], after: &[rule::Step], lookups: &[bool], calls: &dyn Fn(usize) -> bool, looks: usize) -> Option<Fused> {
    fuse::fused_looking(binds, after, lookups, calls, looks).and_then(Fused::of)
}

/// A chunk's columns and the program's values, kept from chunk to chunk.
#[derive(Default)]
pub(super) struct Scratch {
    /// The chunk's node cells (`JoinRule::cells`): a `Word::Doc` column's documents read by them.
    pub(super) cells: Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Cells>>,
    pub(super) columns: Vec<Vector<i64>>,
    pub(super) params: Vector<i64>,
    pub(super) values: Vector<u64>,
    pub(super) rows: usize,
    /// The chunk's rows' ids in their relation, when the fused atom is the join's first step (`table`'s counts per row).
    pub(super) ids: Vector<u32>,
    /// The rows still passing the fused tests (`Fused::run`), a bit each.
    pub(super) alive: Vector<u64>,
    /// Each fused test's probe state, kept from chunk to chunk.
    pub(super) asked: Vec<super::cands::Asked>,
    /// Each fused test's view cursor (`Test::view`), kept from chunk to chunk: a chunk's nodes after the last's.
    pub(super) cursors: Vec<ProbeCursor>,
    /// A view's test's rows still passing, their nodes, the tested column's values and whether each has a row
    /// (`Source::read_own_batch`).
    pub(super) view_rows: Vector<u32>,
    pub(super) view_ids: Vector<i64>,
    pub(super) view_out: Vector<i64>,
    pub(super) view_found: Vector<u8>,
    /// Each fused view test's bits by its constant (`ViewTest::bits`), found at its first chunk (`Some(None)`: none,
    /// its rows read as before), and its read's hint.
    pub(super) bits: Vec<(Option<Option<crate::code_rule_dsl::facts::vtab::ValueBits>>, u32)>,
    /// A spanning chunk's rows' bindings: each row's place in the batch it was gathered from.
    pub(super) from: Vector<u32>,
}

/// A fused test asked of a chunk at once (`Fused::run`'s `ask`): test `test` of the chunk's `rows` rows, its
/// `columns` and `params`, of those still `alive` (a bit a row); its verdicts to column `verdict` and a lookup's
/// values to `looks`' columns (program column, input column).
pub(super) struct Ask<'a> {
    pub(super) test: usize,
    pub(super) columns: &'a mut [Vector<i64>],
    pub(super) params: &'a [i64],
    pub(super) alive: &'a mut [u64],
    pub(super) rows: usize,
    pub(super) verdict: usize,
    pub(super) looks: &'a [(usize, usize)],
}

impl Fused {
    /// The chunk's computed columns from its gathered ones, then the program over the chunk:
    /// calls `each` with each fused step's passed count (`counts`), then returns the output
    /// words of the rows that go on. A test of a view (`Test::view`) is read a chunk at a time here. Another is first
    /// asked of the chunk at once: `ask` (an `Ask`) asks test `test`'s input
    /// (`Fused::tests`) of the rows still `alive` (a bit a row) alone, writing 1 to column `verdict` for each that
    /// passes and a lookup's (`Test::reads`) values of its input's columns to `looks`' program columns (program column,
    /// input column), its `Word::Look` columns, and clearing in `alive` each that fails; `false` where it has no such
    /// read (nothing written). Then `held(test, row, columns, params, out)` is whether test `test`'s input holds row
    /// `row`'s keys, asked only of rows that passed the tests before it; a lookup's (`Test::reads`, or a node its view
    /// cannot read in a batch, `ViewTest::looks`) writes the values of its input's columns to `out` (by column), which
    /// become its `Word::Look` columns.
    pub(super) fn run<'s>(&'s self, s: &'s mut Scratch, each: impl FnMut(usize, u64), ask: impl FnMut(Ask<'_>) -> bool, held: impl FnMut(usize, usize, &[Vector<i64>], &[i64], &mut [i64]) -> bool) -> &'s [u64] {
        assert!(self.calls.is_empty(), "a fusion that calls runs its calls between its tests and its program (`calls`)");
        self.tests(s, ask, held);
        self.program(s, each)
    }

    /// The chunk's tests (`Fused::tests`): each a column of verdicts, the rows passing them all in `Scratch::alive`.
    pub(super) fn tests(&self, s: &mut Scratch, mut ask: impl FnMut(Ask<'_>) -> bool, mut held: impl FnMut(usize, usize, &[Vector<i64>], &[i64], &mut [i64]) -> bool) {
        let n = s.rows;
        if !self.tests.is_empty() {
            // The rows still passing, a bit each: a test is asked only of rows every test before it passed.
            let mut alive = std::mem::take(&mut s.alive);
            alive.clear();
            alive.resize(n.div_ceil(64), u64::MAX);
            s.cursors.resize_with(self.tests.len(), ProbeCursor::default);
            s.bits.resize_with(self.tests.len(), || (None, 0));
            for (t, test) in self.tests.iter().enumerate() {
                let k = self.columns.iter().position(|&w| w == Word::Held(t)).expect("a test's column");
                let mut out = std::mem::take(&mut s.columns[k]);
                out.clear();
                out.resize(n, 0);
                if let Some(v) = &test.view
                    && let Some(pair) = v.pair
                {
                    let side = |k: PairKey, r: usize| match k {
                        PairKey::Col(c) => s.columns[c][r],
                        PairKey::Param(p) => s.params[p],
                    };
                    // The rows still passing, their pairs asked of the source as one batch (decision 0706 E5).
                    let (mut rows, mut ids, mut found) = (std::mem::take(&mut s.view_rows), std::mem::take(&mut s.view_ids), std::mem::take(&mut s.view_found));
                    rows.clear();
                    ids.clear();
                    for r in 0..n {
                        if alive[r / 64] >> (r % 64) & 1 != 0 {
                            rows.push(r as u32);
                            ids.extend([side(pair[0], r), side(pair[1], r)]);
                        }
                    }
                    found.clear();
                    found.resize(rows.len(), 0);
                    super::kinds::count_pairs_for_tests(rows.len());
                    let answered = v.src.holds_batch([v.by, v.col], &ids, &mut found);
                    assert!(answered, "a view testing pairs of these columns tests them in a batch");
                    for (j, &r) in rows.iter().enumerate() {
                        let r = r as usize;
                        let h = match found[j] {
                            0 => false,
                            1 => true,
                            // A pair the source cannot say in a batch: asked as one row.
                            _ => held(t, r, &s.columns, &s.params, &mut [0; super::READ]),
                        };
                        if h != test.neg { out[r] = 1; } else { alive[r / 64] &= !(1u64 << (r % 64)); }
                    }
                    (s.view_rows, s.view_ids, s.view_found) = (rows, ids, found);
                } else if let Some(v) = &test.view
                    && let Some((node, col, k)) = v.bits
                    && let (seen, hint) = &mut s.bits[t]
                    && let Some(bits) = seen.get_or_insert_with(|| super::cands::view_bits(&*v.src, node, col, k)).as_ref()
                {
                    // A test of the node against a constant whose bits the source built ahead (decision 0723): each
                    // row still passing answered by its node's bit, no row of the view read; a node the bits do not
                    // answer for (a part's document's) asked as one row.
                    for r in 0..n {
                        if alive[r / 64] >> (r % 64) & 1 != 0 {
                            let node = match v.node {
                                PairKey::Col(c) => s.columns[c][r],
                                PairKey::Param(p) => s.params[p],
                            };
                            let h = match super::cands::bit_of(bits, node, hint) {
                                Some(h) => h,
                                None => held(t, r, &s.columns, &s.params, &mut [0; super::READ]),
                            };
                            if h != test.neg { out[r] = 1; } else { alive[r / 64] &= !(1u64 << (r % 64)); }
                        }
                    }
                } else if let Some(v) = &test.view {
                    // The rows still passing, their nodes' rows read by the view as one batch (t57 E6, decision 0706
                    // E1): each checked as the step's keys and tests say, and a lookup's values its columns.
                    let side = |k: PairKey, r: usize, columns: &[Vector<i64>]| match k {
                        PairKey::Col(c) => columns[c][r],
                        PairKey::Param(p) => s.params[p],
                    };
                    let (mut rows, mut ids, mut got, mut found) = (std::mem::take(&mut s.view_rows), std::mem::take(&mut s.view_ids), std::mem::take(&mut s.view_out), std::mem::take(&mut s.view_found));
                    rows.clear();
                    ids.clear();
                    for r in 0..n {
                        if alive[r / 64] >> (r % 64) & 1 != 0 {
                            rows.push(r as u32);
                            ids.push(side(v.node, r, &s.columns));
                        }
                    }
                    let w = v.reads.len();
                    got.clear();
                    got.resize(ids.len() * w, 0);
                    found.clear();
                    found.resize(ids.len(), 0);
                    // Fused only where the source reads rows by their own id (`view_test`).
                    let answered = v.src.read_own_batch(v.by, &ids, &v.reads, &mut got, &mut found, &mut s.cursors[t]);
                    assert!(answered, "a view keyed by its node's column reads its rows in a batch");
                    // A node read a batch at a time, as a walk's batch of a node read is (decision 0706 E1): its rows
                    // counted with those (`kinds::count_for_tests`, decision 0742): a fused step's view reads come here.
                    super::kinds::count_for_tests(ids.len());
                    // A lookup's columns, out while they are written: (program column, its read, the atom's column).
                    let mut looks: Vec<(usize, usize, usize, Vector<i64>)> = v.looks.iter().map(|&(c, at)| {
                        let k = self.columns.iter().position(|&x| x == Word::Look(t, c)).expect("a lookup's column");
                        let mut col = std::mem::take(&mut s.columns[k]);
                        col.clear();
                        col.resize(n, 0);
                        (k, at, c, col)
                    }).collect();
                    let mut one = [0i64; super::READ];
                    for (j, &r) in rows.iter().enumerate() {
                        let r = r as usize;
                        let row = &got[j * w..(j + 1) * w];
                        let h = match found[j] {
                            0 => false,
                            1 => v.checks.iter().all(|&(at, key)| row[at] == side(key, r, &s.columns)) && v.equal.iter().all(|&(a, c)| row[a] == row[c]),
                            // A node the view cannot read in a batch: asked as one row, its values by the atom's column.
                            _ => {
                                let h = held(t, r, &s.columns, &s.params, &mut one);
                                if h {
                                    for (_, _, c, col) in &mut looks { col[r] = one[*c]; }
                                }
                                if h != test.neg { out[r] = 1; } else { alive[r / 64] &= !(1u64 << (r % 64)); }
                                continue;
                            }
                        };
                        if h {
                            for (_, at, _, col) in &mut looks { col[r] = row[*at]; }
                        }
                        if h != test.neg { out[r] = 1; } else { alive[r / 64] &= !(1u64 << (r % 64)); }
                    }
                    for (k, _, _, col) in looks {
                        s.columns[k] = col;
                    }
                    (s.view_rows, s.view_ids, s.view_out, s.view_found) = (rows, ids, got, found);
                } else {
                    // A test or a lookup of a derived input: asked of the chunk at once where its input reads so
                    // (`cands::ask_chunk`), else row by row; a lookup's values its `Word::Look` columns.
                    s.columns[k] = out;
                    let looks: InlineVec<(usize, usize), 8> = self.columns.iter().enumerate().filter_map(|(x, &w)| match w { Word::Look(u, c) if u == t => Some((x, c)), _ => None }).collect();
                    for &(x, _) in looks.iter() {
                        s.columns[x].clear();
                        s.columns[x].resize(n, 0);
                    }
                    if !ask(Ask { test: t, columns: &mut s.columns, params: &s.params, alive: &mut alive, rows: n, verdict: k, looks: &looks }) {
                        let mut vals = [0i64; super::READ];
                        for r in 0..n {
                            if alive[r / 64] >> (r % 64) & 1 == 0 { continue; }
                            if held(t, r, &s.columns, &s.params, &mut vals) != test.neg {
                                s.columns[k][r] = 1;
                                for &(x, c) in looks.iter() { s.columns[x][r] = vals[c]; }
                            } else { alive[r / 64] &= !(1u64 << (r % 64)); }
                        }
                    }
                    continue;
                }
                s.columns[k] = out;
            }
            s.alive = alive;
        }
    }

    /// The chunk's calls (`Word::Call`), after its tests: each row still passing them given call `k`'s value by
    /// `call(k, row, columns, params)` (the walk's, as its step evaluates it), and whether it has one (`Word::Has`).
    /// A row that failed a test of a step before the call's has none, and so has one where an earlier call it reads
    /// has none. A test of a step after it is no part of it: the tests run first (`tests`), but each step's passes
    /// are counted in step order (`program`), as the walk and the device count them. Asked only of the rows that
    /// passed every test, a call had no value for a row a later test dropped, and its step counted that test's
    /// drops (a call then a negation: 506 in, 173 out where the walk counts 506 out).
    pub(super) fn calls(&self, s: &mut Scratch, mut call: impl FnMut(usize, usize, &[Vector<i64>], &[i64]) -> Option<i64>) {
        if self.calls.is_empty() {
            return;
        }
        let n = s.rows;
        super::run_counts().chunk_calls.fetch_add(n as u64, std::sync::atomic::Ordering::Relaxed);
        for c in 0..self.calls.len() {
            let k = self.columns.iter().position(|&w| w == Word::Call(c)).expect("a call's column");
            let h = self.columns.iter().position(|&w| w == Word::Has(c)).expect("a call's test of its value");
            // The earlier calls' tests of their values its arguments read.
            let reads: InlineVec<usize, 8> = self.calls[c].args.iter().filter_map(|&(_, b)| match b {
                Bind::Column(a) => match self.columns[a] {
                    Word::Call(d) => self.columns.iter().position(|&w| w == Word::Has(d)),
                    _ => None,
                },
                Bind::Param(_) => None,
            }).collect();
            // The verdicts of the tests of the steps before it (`Word::Held`): 1 where the row passed.
            let before: InlineVec<usize, 8> = self.tests.iter().enumerate()
                .filter(|(_, t)| t.at < self.calls[c].at)
                .map(|(t, _)| self.columns.iter().position(|&w| w == Word::Held(t)).expect("a test's column"))
                .collect();
            let (mut out, mut has) = (std::mem::take(&mut s.columns[k]), std::mem::take(&mut s.columns[h]));
            out.clear();
            out.resize(n, 0);
            has.clear();
            has.resize(n, 0);
            for r in 0..n {
                if before.iter().chain(&reads).all(|&a| s.columns[a][r] == 1)
                    && let Some(v) = call(c, r, &s.columns, &s.params)
                {
                    (out[r], has[r]) = (v, 1);
                }
            }
            (s.columns[k], s.columns[h]) = (out, has);
        }
    }

    /// The chunk's rows that reach call `c`: those passing the tests before its step, as `calls` evaluates it.
    pub(super) fn reaching(&self, s: &Scratch, c: usize) -> Vec<usize> {
        let at = self.calls[c].at;
        let before: InlineVec<usize, 8> = (0..self.tests.len())
            .filter(|&t| self.tests[t].at < at)
            .map(|t| self.columns.iter().position(|&w| w == Word::Held(t)).expect("a test's column"))
            .collect();
        (0..s.rows).filter(|&r| before.iter().all(|&t| s.columns[t][r] == 1)).collect()
    }

    /// The chunk's row program, after its tests and calls: the documents computed, then the program over the
    /// chunk's columns, `each(m, passed)` for each fused step's passes; the last step's rows passing, a bit each.
    pub(super) fn program<'s>(&'s self, s: &'s mut Scratch, mut each: impl FnMut(usize, u64)) -> &'s [u64] {
        let n = s.rows;
        for (k, w) in self.columns.iter().enumerate() {
            if let Word::Doc(c) = *w {
                let from = self.columns.iter().position(|&x| x == Word::Col(c)).expect("gathered");
                let (src, dst) = if from < k {
                    let (a, b) = s.columns.split_at_mut(k);
                    (&a[from], &mut b[0])
                } else {
                    let (a, b) = s.columns.split_at_mut(from);
                    (&b[0], &mut a[k])
                };
                dst.clear();
                let cells = s.cells.as_deref();
                dst.extend(src.iter().map(|&x| match cells {
                    Some(c) if rerail_blocks::located::is_based_cell(x) => c.document(x).unwrap_or(-1),
                    _ => rerail_blocks::located::Located::key_wide(x),
                }));
            }
        }
        // On the stack (decision 0687): a fused chunk's columns and outputs are few.
        let cols: InlineVec<&[i64], 8> = s.columns.iter().map(|v| v.as_slice()).collect();
        let batch = RowBatch { columns: &cols, params: &s.params, sets: &[], len: n };
        s.values.resize(self.program.row_words(n), 0);
        let outputs: InlineVec<&'s [u64], 8> = self.program.interpret_rows(&batch, &mut s.values[..]).collect();
        for (m, p) in self.passed.iter().enumerate() {
            each(m, p.map_or(n as u64, |k| outputs[k].iter().map(|w| u64::from(w.count_ones())).sum()));
        }
        outputs[self.last]
    }
}
