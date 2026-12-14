//! A join step's filters as one row program (decision 0095 §2), over plain steps (the Class Executor plan, S4b2a).
//!
//! An atom that binds columns is often followed by steps that only test or compute from what is bound: `lt`, `eq`,
//! `ne`, `in`, `deq`/`dne`, `docof`, `let`. Those steps are fused with the atom (`fuse`): a plain program (`Fused`) of
//! the values the chunk's rows read (`Word`), the parameters (`Param`), the mask operations (`Op`: each test a
//! compare, joined by the mask operations), each fused step's running mask (`Fused::passed`) and the slots set for a
//! row that goes on (`Fused::binds`). Setfix runs it as the transducer's row program (`rowcode::Fused`, a
//! `BlockProgram` of these operations); a part's record holds it (`record_prog`).
//!
//! What each step reads becomes one of the row program's inputs:
//! - a slot the atom binds is a column of the chunk;
//! - a slot bound before the atom, or a constant, is a parameter, one value for the whole chunk;
//! - `@doc(x)` (`docof`, `deq`, `dne`) is computed: `x >> 32`. Computed values are the plan's own expression list
//!   (`Word`), evaluated over the chunk's columns before the program runs.
//! - a test (an atom of an input that binds nothing: `rr_ast_8(n)`, `!binder(n)`) whose keys read the chunk's columns
//!   is computed too: the run asks the input for each row still passing the tests before it, its verdicts a column
//!   (`Word::Held`), 1 where the row passes. A test of a node by a view keyed by it (`kind(n, #k)` after the atom that
//!   binds `n`, t57 E6) is asked of those rows at once and in place (`Test::view`). A view is read through the facts
//!   (`Views`): which inputs are views read so, and what their sources read in batches.
//! - a call's value (`$o = @rr_node_order($n)`: a `Step::Func` that binds, its arguments a row's values or parameters)
//!   is computed too, after the tests, for each row still passing them (`Word::Call`); a row with none fails, as the
//!   walk's call does (`Word::Has`).
//! - a split at its last "." (`$q = @cat($b, $f)` with `$q` bound, `Step::Split::last`): one split a row, so each part
//!   it binds is a call's value (`Call::part`); a row with no split fails, as the walk's does.
//!
//! The steps' observed fanouts stay exact: the program outputs each fused step's running mask, and its popcount is the
//! rows that step passed on.

use rerail_blocks::vector::Vector;
use rerail_jp_rowprog::{Bind as RecBind, Read, RowProg, Src as Col};

use super::{Key, RECORD_MOST, ScalarKind, Src, Step};

/// A value of the chunk's rows: an atom column, or a value computed from one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    /// The atom's column.
    Col(usize),
    /// The atom's column's document: `@doc(x)`, `x >> 32`.
    Doc(usize),
    /// Test `k`'s verdict on the row: 1 where it passes (a negated one, where its input holds no row), else 0.
    Held(usize),
    /// Lookup test `k`'s (`ViewTest::looks`) value of its input's column `c` for the row: the one row its key names,
    /// read with the chunk's others.
    Look(usize, usize),
    /// A slot bound before the atom, for a chunk that spans the rows of many bindings (`spanning`): each row's value
    /// is its binding's (its document's, `doc`), gathered beside the atom's columns.
    Bound { slot: usize, doc: bool },
    /// Call `k`'s value for the row, computed after the tests; 0 for a row it has none (`Has`).
    Call(usize),
    /// Whether call `k` has a value for the row: 1 where it has, else 0. Apart from its value, which may be any
    /// number: an arithmetic call's `i64::MIN` (`-9223372036854775807 + -1`) is a value, which an in-band "none" of
    /// `i64::MIN` read as none, its row dropped.
    Has(usize),
}

/// A fused call (`Word::Call`): its step (in the steps after the atom), and the slots its arguments read, with where
/// each row's value of them is.
#[derive(Clone, Debug)]
pub struct Call {
    pub at: usize,
    pub args: Vec<(usize, Bind)>,
    /// A split's part (`Step::Split` at its last "."): 0 its first, 1 its second. `None`: a function's value.
    pub part: Option<u8>,
}

/// A test fused as a computed column: the step (after the atom) whose atom it asks, and each slot its keys read with
/// where its value is: a program column (the row's), or a parameter (a slot bound before the atom, or a constant,
/// that a fused `let` put in another slot, which the walk sets only for a row that passes).
#[derive(Clone)]
pub struct Test<V> {
    pub at: usize,
    pub neg: bool,
    pub slots: Vec<(usize, Bind)>,
    /// Where the input is a view that reads the chunk's rows at once (t57 E6, decision 0706): asked so, for the rows
    /// still passing, not row by row.
    pub view: Option<ViewTest<V>>,
    /// A derived input's lookup (no view): the input's columns it binds, each a computed column (`Word::Look`) of the
    /// row its key names. Empty for a test that binds nothing, and for a view's (`ViewTest::looks`).
    pub reads: Vec<usize>,
}

/// A view's step asked a chunk at a time (`Test::view`): a node's own row by its id (`kind(n, #k)`, or a lookup,
/// `kind(n, k)` binding `k`), or a pair (`within(n, f)` with both bound).
///
/// A node's row: the node (`node`, a row's column or a parameter) is the source's column `by`, the column it reads
/// its rows by their own id in; the chunk's rows still passing are read as one batch of columns `reads`, each `checks`
/// read equal to its key's value, each `equal` pair of reads equal, and each of `looks` (the atom's column, its read)
/// the value a lookup binds (`Word::Look`).
///
/// A pair: `pair`'s sides (a row's column or a parameter, at least one a row's) are the source's columns `by` and
/// `col`, the chunk's pairs asked at once (decision 0706 E5).
#[derive(Clone)]
pub struct ViewTest<V> {
    pub src: V,
    pub node: PairKey,
    pub by: usize,
    pub reads: Vec<usize>,
    pub checks: Vec<(usize, PairKey)>,
    pub equal: Vec<(usize, usize)>,
    pub looks: Vec<(usize, usize)>,
    pub col: usize,
    pub pair: Option<[PairKey; 2]>,
    /// A test of the node against a constant, binding and checking nothing else: the source's node column, the tested
    /// column and the constant, whose bits the source may build ahead (decision 0723).
    pub bits: Option<(usize, usize, i64)>,
}

/// A value a fused view step reads (`ViewTest`): a program column, or a parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PairKey {
    Col(usize),
    Param(usize),
}

/// An input's view, where a chunk may read it: its source, its columns' places there, and the constants its rows hold
/// (source column, value), checked on each row read.
pub struct View<V> {
    pub src: V,
    pub cols: Vector<usize>,
    pub eqs: Vec<(usize, i64)>,
}

/// The facts a fusion reads of the run's views: input `n`'s view where a chunk reads it at once, and what its source
/// reads in batches.
pub trait Views {
    type Src: Clone;
    fn view(&self, n: usize) -> Option<View<Self::Src>>;
    /// Whether `src` tests pairs of its columns `cols` in batches.
    fn pairs(&self, src: &Self::Src, cols: [usize; 2]) -> bool;
    /// Whether `src` reads its rows by their own id in column `col` in batches.
    fn own(&self, src: &Self::Src, col: usize) -> bool;
}

/// No input a view a chunk reads (a reader that has none: the device's, a class's).
pub struct NoViews<V>(std::marker::PhantomData<V>);

impl<V> Default for NoViews<V> {
    fn default() -> Self {
        NoViews(std::marker::PhantomData)
    }
}

impl<V: Clone> Views for NoViews<V> {
    type Src = V;
    fn view(&self, _: usize) -> Option<View<V>> {
        None
    }
    fn pairs(&self, _: &V, _: [usize; 2]) -> bool {
        false
    }
    fn own(&self, _: &V, _: usize) -> bool {
        false
    }
}

/// A value the same for every row of a chunk: a slot bound before the atom, or a constant, or its document.
#[derive(Clone, Copy, Debug)]
pub struct Param {
    pub key: Key,
    pub doc: bool,
}

/// A slot's value within the fused steps.
#[derive(Clone, Copy)]
enum Val {
    Row(Word),
    Param(Param),
}

/// Where a slot set for a row that goes on reads its value: a program column, or a parameter.
#[derive(Clone, Copy, Debug)]
pub enum Bind {
    Column(usize),
    Param(usize),
}

/// A comparison of a row's column (`Op::Cmp`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmp {
    Eq,
    Ne,
    Lt,
    Le,
}

/// A comparison's other side: a program column or a parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rhs {
    Col(u16),
    Param(u16),
}

/// A mask operation of a fused program, each the rows' bits: the rows whose column `col` compares by `op` with `rhs`
/// (its values read as signed `width`-bit integers), a constant's bits, and the masks' logic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Cmp { col: u16, op: Cmp, rhs: Rhs, width: u8 },
    Const(u64),
    Not(u16),
    And(u16, u16),
    Or(u16, u16),
    Xor(u16, u16),
    /// `a & !b`.
    AndNot(u16, u16),
}

/// An atom fused with the steps after it, as plain data: its program's inputs, operations and outputs.
#[derive(Clone)]
pub struct Fused<V> {
    /// The steps fused after the atom.
    pub steps: usize,
    /// The program's operations, in order, and its outputs (the operations whose masks it gives); the rows of output
    /// `last` go on.
    pub ops: Vec<Op>,
    pub outputs: Vec<u16>,
    /// The program's columns, each a `Word` of the atom's rows; the raw ones first are gathered, the computed ones are
    /// evaluated from them.
    pub columns: Vec<Word>,
    pub params: Vec<Param>,
    /// For each fused step, the program output whose rows it passed on (`None`: every row).
    pub passed: Vec<Option<usize>>,
    /// The output whose rows go on.
    pub last: usize,
    /// The slots set for each row that goes on, from the program's columns or parameters.
    pub binds: Vec<(usize, Bind)>,
    /// The gathered columns: (program column, atom column).
    pub gather: Vec<(usize, usize)>,
    /// The tests asked of an input, in step order (`Word::Held`).
    pub tests: Vec<Test<V>>,
    /// A spanning fusion's bound slots (`Word::Bound`): (program column, slot, its document). Empty otherwise.
    pub bound: Vec<(usize, usize, bool)>,
    /// The calls it computes (`Word::Call`), in step order.
    pub calls: Vec<Call>,
}

/// Program assembly: the inputs interned, the operations in order.
struct Build {
    columns: Vec<Word>,
    params: Vec<Param>,
    ops: Vec<Op>,
}

impl Build {
    fn column(&mut self, w: Word) -> u16 {
        let at = self.columns.iter().position(|&c| c == w).unwrap_or_else(|| {
            self.columns.push(w);
            self.columns.len() - 1
        });
        at as u16
    }

    fn param(&mut self, p: Param) -> u16 {
        let same = |q: &Param| q.doc == p.doc && match (q.key, p.key) {
            (Key::Slot(a), Key::Slot(b)) => a == b,
            (Key::Const(a), Key::Const(b)) => a == b,
            _ => false,
        };
        let at = self.params.iter().position(same).unwrap_or_else(|| {
            self.params.push(p);
            self.params.len() - 1
        });
        at as u16
    }

    fn op(&mut self, op: Op) -> u16 {
        self.ops.push(op);
        (self.ops.len() - 1) as u16
    }

    /// `a op b` as a mask, `None` when neither side is a row's (a test of parameters alone, which the fusion leaves to
    /// the step).
    fn compare(&mut self, a: Val, op: Cmp, b: Val) -> Option<u16> {
        // `b < a` is `!(a <= b)`, and `b <= a` is `!(a < b)`.
        let (col, op, rhs, not) = match (a, b) {
            (Val::Row(x), Val::Row(y)) => (self.column(x), op, Rhs::Col(self.column(y)), false),
            (Val::Row(x), Val::Param(p)) => (self.column(x), op, Rhs::Param(self.param(p)), false),
            (Val::Param(p), Val::Row(y)) => {
                let rhs = Rhs::Param(self.param(p));
                match op {
                    Cmp::Eq | Cmp::Ne => (self.column(y), op, rhs, false),
                    Cmp::Lt => (self.column(y), Cmp::Le, rhs, true),
                    Cmp::Le => (self.column(y), Cmp::Lt, rhs, true),
                }
            }
            (Val::Param(_), Val::Param(_)) => return None,
        };
        let m = self.op(Op::Cmp { col, op, rhs, width: 64 });
        Some(if not { self.op(Op::Not(m)) } else { m })
    }
}

/// The fusions of a rule's steps, by the step of the atom: each atom that binds a slot, with the row-code steps after
/// it, when at least one of them tests. None after a step that can leave a sum pending (the run checks each step for
/// it, which fused steps would skip). A lookup (`lookups`) is no atom's scan: its one row is read, by the walk or,
/// after a fused atom, with the chunk's others as its computed columns.
pub fn fuse<W: Views>(steps: &[Step], lookups: &[bool], views: &W) -> Vec<Option<Fused<W::Src>>> {
    let mut out: Vec<Option<Fused<W::Src>>> = (0..steps.len()).map(|_| None).collect();
    for (i, step) in steps.iter().enumerate() {
        if steps[..i].iter().any(|s| matches!(s, Step::Scalar { kind: ScalarKind::Sum, bind: true, .. })) {
            break;
        }
        if let Step::Atom { neg: false, binds, .. } = step
            && !binds.is_empty()
            && !lookups.get(i).copied().unwrap_or(false)
        {
            out[i] = fused_in(binds, &steps[i + 1..], tests_on(), lookups.get(i + 1..).unwrap_or(&[]), views, &|_| true, false, i > 0, 0);
        }
    }
    out
}

/// Whether a test of an input is fused into its scan's chunk (`Test`): `RERAIL_FUSED_TESTS=off` (a measurement aid,
/// the run's setting) leaves it to the walk, as before.
fn tests_on() -> bool {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_FUSED_TESTS").map_or(true, |v| v != "off"))
}

/// `fused_viewing` with no view's tests (a reader that has none, the device's): its lookups (`lookups`, per step of
/// `after`) end the fusion.
pub fn fused<V: Clone>(binds: &[(usize, usize)], after: &[Step], ask: bool, lookups: &[bool]) -> Option<Fused<V>> {
    fused_in(binds, after, ask, lookups, &NoViews::<V>::default(), &|_| false, false, true, 0)
}

/// The steps after an atom that binds `binds` fused with it, as far as each is row code: a comparison, a document's
/// test or read, a `let`, a set's test, a test of an input (`Test`), or a lookup (`lookups`, per step of `after`) a
/// view reads with the chunk's others, its values computed columns. `ask`: whether a test of an input is asked row by
/// row (which only the CPU's walk does); a view's step read a chunk at a time (`views`) is fused either way.
pub fn fused_viewing<W: Views>(binds: &[(usize, usize)], after: &[Step], ask: bool, lookups: &[bool], views: &W, factors: bool) -> Option<Fused<W::Src>> {
    fused_in(binds, after, ask, lookups, views, &|_| false, false, factors, 0)
}

/// A probe's fusion for a chunk of many bindings' rows (the walk's keyed batch, decision 0706 E5): as `fused` (its
/// tests asked), but each slot bound before the atom a column of the row's own binding (`Word::Bound`), not a
/// parameter of the chunk. Its rows are many bindings' candidates gathered together, its program run once over them.
pub fn spanning<V: Clone>(binds: &[(usize, usize)], after: &[Step], lookups: &[bool]) -> Option<Fused<V>> {
    fused_in(binds, after, true, lookups, &NoViews::<V>::default(), &|_| false, true, true, 0)
}

/// `fused` with the calls `calls` admits (`Word::Call`, `Fused::calls`; by the step's place in `after`): a reader that
/// computes those functions itself (the device's, its per-row arithmetic and node reads), asking no input.
pub fn fused_calling<V: Clone>(binds: &[(usize, usize)], after: &[Step], calls: &dyn Fn(usize) -> bool) -> Option<Fused<V>> {
    fused_in(binds, after, false, &[], &NoViews::<V>::default(), calls, false, true, 0)
}

/// `fused_calling` that also takes, as tests (`Test`), up to `looks` of the steps after the atom that read one row
/// each: a lookup (`lookups`, per step of `after`), or a test of an input that binds nothing, its keys the row's
/// values. A reader that probes them itself per row (the device's stage) finds each test's row, its verdict
/// (`Word::Held`) and the values it binds (`Word::Look`), asking no input.
pub fn fused_looking<V: Clone>(binds: &[(usize, usize)], after: &[Step], lookups: &[bool], calls: &dyn Fn(usize) -> bool, looks: usize) -> Option<Fused<V>> {
    fused_in(binds, after, false, lookups, &NoViews::<V>::default(), calls, false, true, looks)
}

#[allow(clippy::too_many_arguments)]
fn fused_in<W: Views>(binds: &[(usize, usize)], after: &[Step], ask: bool, lookups: &[bool], views: &W, calls: &dyn Fn(usize) -> bool, span: bool, factors: bool, looks: usize) -> Option<Fused<W::Src>> {
    let mut env: Vec<(usize, Val)> = binds.iter().map(|&(c, s)| (s, Val::Row(Word::Col(c)))).collect();
    let mut b = Build { columns: Vec::new(), params: Vec::new(), ops: Vec::new() };
    let mut acc: Option<u16> = None;
    let mut passed: Vec<Option<u16>> = Vec::new();
    let mut steps = 0;
    let mut tests: Vec<Test<W::Src>> = Vec::new();
    let mut made: Vec<Call> = Vec::new();
    let one = Val::Param(Param { key: Key::Const(1), doc: false });
    for (at, step) in after.iter().enumerate() {
        let val = |env: &[(usize, Val)], k: Key| -> Val {
            match k {
                Key::Slot(s) if span => env.iter().rev().find(|e| e.0 == s).map_or(Val::Row(Word::Bound { slot: s, doc: false }), |e| e.1),
                Key::Slot(s) => env.iter().rev().find(|e| e.0 == s).map_or(Val::Param(Param { key: k, doc: false }), |e| e.1),
                Key::Const(_) => Val::Param(Param { key: k, doc: false }),
            }
        };
        let doc = |v: Val| -> Option<Val> {
            match v {
                Val::Row(Word::Col(c)) => Some(Val::Row(Word::Doc(c))),
                Val::Row(Word::Bound { slot, doc: false }) => Some(Val::Row(Word::Bound { slot, doc: true })),
                Val::Param(Param { key, doc: false }) => Some(Val::Param(Param { key, doc: true })),
                // A document's document: left to the step.
                _ => None,
            }
        };
        // A view's step a chunk reads at once (t57 E6, decision 0706): a test that binds nothing, or a lookup's
        // (`lookups`, not negated), its node a row's column.
        let lookup = lookups.get(at).copied().unwrap_or(false);
        let mut viewed = match step {
            Step::Atom { binds, neg, .. } if binds.is_empty() || (lookup && !*neg) => view_test(&mut b, &env, val, step, views),
            _ => None,
        };
        let mask: Option<Option<u16>> = match *step {
            Step::Unused { .. } => Some(None),
            Step::Lt { a, b: y, or_eq } => b.compare(val(&env, a), if or_eq { Cmp::Le } else { Cmp::Lt }, val(&env, y)).map(Some),
            Step::Eq { a, b: y } => b.compare(val(&env, a), Cmp::Eq, val(&env, y)).map(Some),
            Step::Ne { a, b: y } => b.compare(val(&env, a), Cmp::Ne, val(&env, y)).map(Some),
            Step::Doc { a, b: y, eq } => match (doc(val(&env, a)), doc(val(&env, y))) {
                (Some(x), Some(y)) => b.compare(x, if eq { Cmp::Eq } else { Cmp::Ne }, y).map(Some),
                _ => None,
            },
            Step::DocOf { out, n, bind } => match doc(val(&env, n)) {
                Some(d) if bind => {
                    env.push((out, d));
                    Some(None)
                }
                Some(d) => b.compare(val(&env, Key::Slot(out)), Cmp::Eq, d).map(Some),
                None => None,
            },
            Step::Let { a, b: y } => {
                env.push((a, val(&env, y)));
                Some(None)
            }
            Step::In { a, ref set, want } if set.len() <= 64 => match val(&env, a) {
                Val::Row(w) => {
                    let col = b.column(w);
                    let mut any = b.op(Op::Const(0));
                    for &c in set {
                        let rhs = Rhs::Param(b.param(Param { key: Key::Const(c), doc: false }));
                        let eq = b.op(Op::Cmp { col, op: Cmp::Eq, rhs, width: 64 });
                        any = b.op(Op::Or(any, eq));
                    }
                    Some(Some(if want { any } else { b.op(Op::Not(any)) }))
                }
                Val::Param(_) => None,
            },
            // A view's test (`viewed`): its verdicts a computed column, asked of the view a chunk at a time.
            Step::Atom { neg, ref keys, ref binds, .. } if viewed.is_some() => {
                // A node the view cannot read in a batch (a values part's) is asked as one row: its keys' slots.
                let mut slots = Vec::new();
                for &(_, k) in keys {
                    if let Key::Slot(s) = k {
                        match val(&env, k) {
                            // A spanning chunk's bound slot: the walk sets each row's binding's slots before its test.
                            Val::Row(w @ Word::Bound { slot, doc: false }) => {
                                if slot != s {
                                    slots.push((s, Bind::Column(usize::from(b.column(w)))));
                                }
                            }
                            Val::Row(w) => slots.push((s, Bind::Column(usize::from(b.column(w))))),
                            Val::Param(p) if p.key != Key::Slot(s) => slots.push((s, Bind::Param(usize::from(b.param(p))))),
                            Val::Param(_) => {}
                        }
                    }
                }
                tests.push(Test { at, neg, slots, view: viewed.take(), reads: Vec::new() });
                let t = tests.len() - 1;
                // A lookup's values: computed columns of the rows that pass.
                for &(c, s) in binds {
                    env.push((s, Val::Row(Word::Look(t, c))));
                    b.column(Word::Look(t, c));
                }
                b.compare(Val::Row(Word::Held(t)), Cmp::Eq, one).map(Some)
            }
            // A derived input's lookup whose key reads the row (a view's is `viewed`'s): the one row it names asked for
            // each row of the chunk, its verdict and the values it binds computed columns (`Word::Held`, `Word::Look`),
            // no probe's loop.
            Step::Atom { src: Src::In(_), neg, ref keys, ref binds, .. } if (ask || tests.len() < looks) && lookup && (binds.is_empty() || !neg) => {
                match test_slots(&mut b, &env, val, keys) {
                    Some(slots) => {
                        tests.push(Test { at, neg, slots, view: None, reads: binds.iter().map(|&(c, _)| c).collect() });
                        let t = tests.len() - 1;
                        for &(c, s) in binds {
                            env.push((s, Val::Row(Word::Look(t, c))));
                        }
                        b.compare(Val::Row(Word::Held(t)), Cmp::Eq, one).map(Some)
                    }
                    None => None,
                }
            }
            // A test of an input whose keys read the row (`Src::In`: an input, fixed while the rule runs; the
            // relations the stratum derives change under it): its verdicts a computed column. A key may be a value an
            // earlier lookup of the chunk read (`Word::Look`, made before this test is asked, as a lookup's keys may
            // be): `kind($v, $k), scope($k)` walked `pn_wstart`'s 1,572 rows through `scope` a step of its own.
            Step::Atom { src: Src::In(_), neg, ref keys, ref binds, .. } if (ask || tests.len() < looks) && binds.is_empty() => match test_slots(&mut b, &env, val, keys) {
                Some(slots) => {
                    tests.push(Test { at, neg, slots, view: None, reads: Vec::new() });
                    b.compare(Val::Row(Word::Held(tests.len() - 1)), Cmp::Eq, one).map(Some)
                }
                None => None,
            },
            // A call that binds (`Word::Call`), its arguments a row's values (made before the calls: the atom's
            // columns, a lookup's, an earlier call's) or parameters: a computed column, and a test that the row has
            // a value: the calls `calls` admits. None in a spanning chunk, whose rows are many bindings' (`spanning`);
            // a device's, those it computes (`fused_calling`).
            Step::Func { ref args, out, bind: true, .. } if calls(at) => match call_slots(&mut b, &env, val, args.iter().copied()) {
                Some(slots) => {
                    made.push(Call { at, args: slots, part: None });
                    let k = made.len() - 1;
                    b.column(Word::Call(k));
                    env.push((out, Val::Row(Word::Call(k))));
                    b.compare(Val::Row(Word::Has(k)), Cmp::Eq, one).map(Some)
                }
                None => None,
            },
            // A split at its last "." (`Step::Split::last`): one split a row, each part it binds a call (`Call::part`)
            // and a test that the row has it; the whole and a tested part's key its arguments. The calls `calls`
            // admits.
            Step::Split { whole, a: sa, b: sb, ka, kb, last: true } if calls(at) && (sa.is_some() || sb.is_some()) => {
                let keys = [Some(whole), sa.is_none().then_some(ka), sb.is_none().then_some(kb)];
                match call_slots(&mut b, &env, val, keys.into_iter().flatten()) {
                    Some(slots) => {
                        let mut mask = None;
                        for (part, out) in [(0u8, sa), (1, sb)] {
                            let Some(out) = out else { continue };
                            made.push(Call { at, args: slots.clone(), part: Some(part) });
                            let k = made.len() - 1;
                            b.column(Word::Call(k));
                            env.push((out, Val::Row(Word::Call(k))));
                            let has = b.compare(Val::Row(Word::Has(k)), Cmp::Eq, one).expect("a row's column");
                            mask = Some(match mask {
                                Some(m) => b.op(Op::And(m, has)),
                                None => has,
                            });
                        }
                        mask.map(Some)
                    }
                    None => None,
                }
            }
            _ => None,
        };
        let Some(mask) = mask else { break };
        if let Some(m) = mask {
            steps = at + 1;
            acc = Some(match acc {
                Some(a) => b.op(Op::And(a, m)),
                None => m,
            });
        }
        passed.push(acc);
    }
    if steps == 0 {
        return None;
    }
    // The steps after the last test are left to themselves.
    passed.truncate(steps);
    tests.retain(|t| t.at < steps);
    made.retain(|c| c.at < steps);
    // The kernel's shape is a scan and the tests on what it binds: every slot the atom binds is read by a fused test.
    // An atom whose tests leave one of its slots unread (`p(c, o, m), f(k, m)`, `$c` the head's alone) is factored by
    // the walk instead (`setfix::factored`): its tests asked once per group of what they read, not once per row. Not
    // one with a derived input's lookup (`Test::reads`): a lookup binds, which no factoring skips, and the chunk
    // carries its rows through it (`main.node(n, ..), n < e, rf_mbind(n, m)`: 0.39 M rows a lookup the walk read a row
    // at a time).
    // The walk factors no rule's first atom (`factored`): its tests are fused whatever slots they leave unread
    // (`rf_want(q, h), !rf_any_named(q)`: 102 rows walked through the negation a step of its own).
    if ask && factors && !tests.is_empty() && tests.iter().all(|t| t.reads.is_empty()) {
        let read = |s: usize| tests.iter().any(|t| {
            let Step::Atom { keys, .. } = &after[t.at] else { return false };
            keys.iter().any(|&(_, k)| k == Key::Slot(s))
        });
        if !binds.iter().all(|&(_, s)| read(s)) {
            return fused_in(binds, after, false, lookups, views, calls, span, factors, looks);
        }
    }
    // Only the binds the kept steps made, and the atom's.
    let kept_binds = binds.len() + count_binds(&after[..steps]) + tests.iter().map(|t| t.reads.len() + t.view.as_ref().map_or(0, |v| v.looks.len())).sum::<usize>();
    env.truncate(kept_binds);
    // The outputs: each distinct running mask, the last one's rows extracted.
    let mut outputs: Vec<u16> = Vec::new();
    let index = |v: u16, outputs: &mut Vec<u16>| outputs.iter().position(|&o| o == v).unwrap_or_else(|| {
        outputs.push(v);
        outputs.len() - 1
    });
    let passed: Vec<Option<usize>> = passed.iter().map(|p| p.map(|v| index(v, &mut outputs))).collect();
    let last = passed.last().copied().flatten().expect("a test among the kept steps");
    let mut bind_list = Vec::new();
    for &(slot, v) in &env {
        bind_list.push((slot, match v {
            Val::Row(w) => Bind::Column(usize::from(b.column(w))),
            Val::Param(p) => Bind::Param(usize::from(b.param(p))),
        }));
    }
    // A column a computed one reads is gathered too.
    for k in 0..b.columns.len() {
        if let Word::Doc(c) = b.columns[k] {
            b.column(Word::Col(c));
        }
    }
    let gather = b.columns.iter().enumerate().filter_map(|(k, w)| match *w {
        Word::Col(c) => Some((k, c)),
        Word::Doc(_) | Word::Held(_) | Word::Look(..) | Word::Bound { .. } | Word::Call(_) | Word::Has(_) => None,
    }).collect();
    let bound = b.columns.iter().enumerate().filter_map(|(k, w)| match *w {
        Word::Bound { slot, doc } => Some((k, slot, doc)),
        _ => None,
    }).collect();
    Some(Fused { steps, ops: b.ops, outputs, columns: b.columns, params: b.params, passed, last, binds: bind_list, gather, tests, bound, calls: made })
}

/// A test's slots (a lookup's or a test's of an input, its keys the row's values): each key's slot with where its
/// value is, `None` where a key is neither a row's value made before the tests (the atom's column, a lookup's: not a
/// document, made after them) nor a parameter, or no key reads the row.
fn test_slots(b: &mut Build, env: &[(usize, Val)], val: impl Fn(&[(usize, Val)], Key) -> Val, keys: &[(usize, Key)]) -> Option<Vec<(usize, Bind)>> {
    let mut slots = Vec::new();
    let mut row = false;
    let mut ok = true;
    for &(_, k) in keys {
        if let Key::Slot(s) = k {
            match val(env, k) {
                Val::Row(w @ (Word::Col(_) | Word::Look(..))) => {
                    row = true;
                    slots.push((s, Bind::Column(usize::from(b.column(w)))));
                }
                // A spanning chunk's bound slot: the walk sets each row's binding's slots before its test.
                Val::Row(w @ Word::Bound { slot, doc: false }) => {
                    if slot != s {
                        slots.push((s, Bind::Column(usize::from(b.column(w)))));
                    }
                }
                Val::Param(p @ Param { doc: false, .. }) => {
                    // The slot itself, bound before the atom, needs nothing; another (a `let`'s) is set.
                    if p.key != Key::Slot(s) {
                        slots.push((s, Bind::Param(usize::from(b.param(p)))));
                    }
                }
                // Every key's interned, as the walk's fusion made them, before the step is refused.
                _ => ok = false,
            }
        }
    }
    (ok && row).then_some(slots)
}

/// A call's arguments (`keys`): each slot's with where its value is, `None` where one is neither a row's value made
/// before the calls (the atom's columns, a lookup's, an earlier call's) nor a parameter.
fn call_slots(b: &mut Build, env: &[(usize, Val)], val: impl Fn(&[(usize, Val)], Key) -> Val, keys: impl Iterator<Item = Key>) -> Option<Vec<(usize, Bind)>> {
    let mut slots = Vec::new();
    let mut ok = true;
    for k in keys {
        let Key::Slot(slot) = k else { continue };
        match val(env, k) {
            Val::Row(w @ (Word::Col(_) | Word::Look(..) | Word::Call(_))) => slots.push((slot, Bind::Column(usize::from(b.column(w))))),
            Val::Param(p @ Param { doc: false, .. }) => slots.push((slot, Bind::Param(usize::from(b.param(p))))),
            _ => ok = false,
        }
    }
    ok.then_some(slots)
}

/// A view's step a chunk reads at once (`Test::view`), as `ViewTest` says: a pair test, or a node's own row by its id
/// (a test of it, or a lookup's, its values `binds` read with it). `None` where the step is not one: its input no view
/// (`Views::view`); no key a row's value the view reads its rows by their own id in (`Views::own`); a key neither a
/// row's value nor a parameter. A row's value is one of the atom's columns or a lookup's before it (a computed column
/// made before the tests), not a document (made after them). A node the view cannot read in a batch (a values part's)
/// is asked as one row.
fn view_test<W: Views>(b: &mut Build, env: &[(usize, Val)], val: impl Fn(&[(usize, Val)], Key) -> Val, step: &Step, views: &W) -> Option<ViewTest<W::Src>> {
    let Step::Atom { src: Src::In(n), keys, tests, binds, .. } = step else { return None };
    let View { src: source, cols, eqs } = views.view(*n)?;
    if keys.is_empty() {
        return None;
    }
    let at = |k: usize| cols.get(keys[k].0).copied();
    let row = |v: Val| matches!(v, Val::Row(Word::Col(_) | Word::Look(..)));
    let known = |v: Val| row(v) || matches!(v, Val::Param(Param { doc: false, .. }));
    let side = |b: &mut Build, v: Val| match v {
        Val::Row(w) => PairKey::Col(usize::from(b.column(w))),
        Val::Param(p) => PairKey::Param(usize::from(b.param(p))),
    };
    // A pair of the row's values, where the source tests pairs of those columns in batches.
    if let [(_, ka), (_, kb)] = keys.as_slice()
        && eqs.is_empty()
        && binds.is_empty()
        && tests.is_empty()
        && let (va, vb) = (val(env, *ka), val(env, *kb))
        && (row(va) || row(vb))
        && known(va)
        && known(vb)
        && let (Some(ca), Some(cb)) = (at(0), at(1))
        && views.pairs(&source, [ca, cb])
    {
        let pair = [side(b, va), side(b, vb)];
        return Some(ViewTest { src: source, node: pair[0], by: ca, reads: Vec::new(), checks: Vec::new(), equal: Vec::new(), looks: Vec::new(), col: cb, pair: Some(pair), bits: None });
    }
    // A node's own row: the node's key, then every other column the step reads, once.
    let node = (0..keys.len()).find(|&k| row(val(env, keys[k].1)) && at(k).is_some_and(|c| views.own(&source, c)))?;
    if !keys.iter().all(|&(_, k)| known(val(env, k))) {
        return None;
    }
    let by = at(node)?;
    let mut reads: Vec<usize> = Vec::new();
    let mut place = |c: usize| -> Option<usize> {
        let c = *cols.get(c)?;
        Some(reads.iter().position(|&r| r == c).unwrap_or_else(|| {
            reads.push(c);
            reads.len() - 1
        }))
    };
    let mut checks = Vec::new();
    for (k, &(c, key)) in keys.iter().enumerate() {
        if k != node {
            checks.push((place(c)?, key));
        }
    }
    let equal = tests.iter().map(|&(x, y)| Some((place(x)?, place(y)?))).collect::<Option<Vec<_>>>()?;
    let looks = binds.iter().map(|&(c, _)| Some((c, place(c)?))).collect::<Option<Vec<_>>>()?;
    // A filtered view's constants, checked on the row read as a key is: each a source column read.
    for &(c, x) in &eqs {
        let at = reads.iter().position(|&r| r == c).unwrap_or_else(|| {
            reads.push(c);
            reads.len() - 1
        });
        checks.push((at, Key::Const(x)));
    }
    // A test of the node against a constant and nothing else: its bits, where the source has built them for the
    // constant, answer it.
    let bits = match keys.as_slice() {
        [_, _] if binds.is_empty() && tests.is_empty() && eqs.is_empty() => keys.iter().enumerate().find_map(|(k, &(c, key))| match key {
            Key::Const(v) if k != node => Some((by, *cols.get(c)?, v)),
            _ => None,
        }),
        _ => None,
    };
    let node = side(b, val(env, keys[node].1));
    let checks = checks.into_iter().map(|(r, key)| (r, side(b, val(env, key)))).collect();
    Some(ViewTest { src: source, node, by, reads, checks, equal, looks, col: by, pair: None, bits })
}

/// The slots the steps bind (`docof` into an unbound slot, `let`), in order.
fn count_binds(steps: &[Step]) -> usize {
    steps
        .iter()
        .map(|s| match s {
            Step::DocOf { bind: true, .. } | Step::Let { .. } | Step::Func { bind: true, .. } => 1,
            // A fused split's parts (`Call::part`).
            Step::Split { a, b, .. } => usize::from(a.is_some()) + usize::from(b.is_some()),
            _ => 0,
        })
        .sum()
}

/// A record's most operations (`metal_join::Stage`'s, which a part's row program is read from:
/// `rerail_join_classes::class::row_prog`); its most columns, parameters, binds and outputs `RECORD_MOST`.
pub const RECORD_OPS: usize = 64;

/// Fused program `f` as a part's row program, into `prog`, as the device's record holds it (its `program` and `binds`)
/// and the class reads it back (`row_prog`): its columns read by `col` (an atom's row's column, or a binding's slot),
/// its parameters by `par`. `filter`: a filter's, whose binds of a slot to itself are left out. Why none: a program
/// larger than a record holds, an operation none holds, or a parameter `par` cannot read.
pub fn record_prog<V>(f: &Fused<V>, col: &mut dyn FnMut(usize) -> Col, par: &mut dyn FnMut(Key) -> Result<Col, &'static str>, filter: bool, prog: &mut RowProg) -> Result<(), &'static str> {
    let (ops, outputs) = (&f.ops, &f.outputs);
    if f.columns.len() > RECORD_MOST || f.params.len() > RECORD_MOST || ops.len() > RECORD_OPS || outputs.len() > RECORD_MOST || f.steps > RECORD_MOST || f.binds.len() > RECORD_MOST {
        return Err("a row program larger than a record holds");
    }
    let cols = f.columns.iter().map(|w| match *w {
        Word::Col(c) => Ok(Read { src: col(c), doc: false }),
        Word::Doc(c) => Ok(Read { src: col(c), doc: true }),
        _ => Err("a fused test of an input"),
    }).collect::<Result<Vec<Read>, &'static str>>()?;
    let pars = f.params.iter().map(|p| Ok(Read { src: par(p.key)?, doc: p.doc })).collect::<Result<Vec<Read>, &'static str>>()?;
    prog.ops = ops.iter().map(|op| Ok(match *op {
        Op::Cmp { col, op, rhs, width } => {
            let b = match rhs { Rhs::Col(c) => u32::from(c), Rhs::Param(p) => 0x8000_0000 | u32::from(p) };
            let o = match op { Cmp::Eq => 0, Cmp::Ne => 1, Cmp::Lt => 2, Cmp::Le => 3 };
            [0, u32::from(col), b, o | (u32::from(width) << 8)]
        }
        Op::Const(0) => [1, 0, 0, 0],
        Op::Const(u64::MAX) => [1, 1, 0, 0],
        Op::Not(a) => [2, u32::from(a), 0, 0],
        Op::And(a, b) => [3, u32::from(a), u32::from(b), 0],
        Op::Or(a, b) => [4, u32::from(a), u32::from(b), 0],
        Op::Xor(a, b) => [5, u32::from(a), u32::from(b), 0],
        Op::AndNot(a, b) => [6, u32::from(a), u32::from(b), 0],
        Op::Const(_) => return Err("a row program's operation no record holds"),
    })).collect::<Result<Vec<[u32; 4]>, &'static str>>()?;
    prog.last = Some(u32::from(outputs[f.last]));
    prog.passed = f.passed.iter().map(|q| q.map(|k| u32::from(outputs[k]))).collect();
    for &(slot, b) in &f.binds {
        let read = match b {
            Bind::Column(k) if filter && f.columns[k] == Word::Col(slot) => continue,
            Bind::Column(k) => cols[k],
            Bind::Param(k) => pars[k],
        };
        prog.binds.push((RecBind::Read(read), slot));
    }
    prog.cols = cols;
    prog.pars = pars;
    Ok(())
}

/// Why fused program `f` fits no record (`record_prog`), its reads aside: a filter's (`filter`) or an atom's.
pub fn fits<V>(f: &Fused<V>, filter: bool) -> Result<(), &'static str> {
    record_prog(f, &mut |x| Col::Col(x), &mut |_| Ok(Col::Const(0)), filter, &mut RowProg::default())
}
