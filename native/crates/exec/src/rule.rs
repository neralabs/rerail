//! A rule's steps below setfix (the Class Executor plan, S4b): its steps as plain data, and the chain of parts a join
//! class runs them as (`chain`), a function of the steps and of the facts a chain reads of the run (`RuleFacts`):
//! each input's (a view or rows, read in place by the device), each step's (its fused row program, a measured
//! lookup, its range), and the functions' (the device's forms of them, their kinds). Setfix reads its steps as these
//! (`class_site::plan`); the class executor reads them without setfix.
//!
//! S4b1 moved the chain here, S4b2a the fusion of a step's filters into a row program (`fuse`) and its fit to a
//! record, S4b2b the analyses a plan is edited and read by (`analyse`), S4b3 the spec's compile into steps (`compile`), S4c a class's signature from the plan (`sig`).
//! A chain asks the facts for a step's fused program (`RuleFacts::Fused`: exec's plain one, as the run holds it) and
//! carries it.

pub mod analyse;
pub mod compile;
pub mod fuse;
pub mod sig;

use rerail_logic_core::code_rule_dsl::logic::analysis::Decision;
use rerail_logic_core::code_rule_dsl::logic::analysis::scalars::Kind as ScalarKind;

/// A step's value: a slot's or a constant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Slot(usize),
    Const(i64),
}

/// A head term: a slot's value, a constant, or the dotted cat of two slots' texts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Term {
    Slot(usize),
    Const(i64),
    Cat(usize, usize),
}

rerail_section::plain_archive!(Key, Term);

/// A function's argument or result: a text (a symbol) or a number (`strings::functions::Kind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of {
    Text,
    Number,
}

/// Where an atom's rows come from: the component relation `r`'s delta or whole (by several of its orders where
/// `FullMulti`), or the rule's input `n` (`RuleFacts::input`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Src {
    Delta(usize),
    Full(usize),
    FullMulti(usize, Vec<usize>),
    In(usize),
}

/// One step, as setfix's (`steps::Step`, whose meanings these are), its handles as what is read of them: an input by
/// its number in the rule (`Src::In`), whether an aggregate has its bag (`bag`), whether a function reads through a
/// node source (`texts`), whether a text test has a compiled matcher (`matcher`).
#[derive(Clone, Debug)]
pub enum Step {
    Unused { proof: Decision },
    Atom { src: Src, neg: bool, keys: Vec<(usize, Key)>, binds: Vec<(usize, usize)>, tests: Vec<(usize, usize)> },
    Cat { out: usize, a: Key, b: Key, bind: bool },
    Split { whole: Key, a: Option<usize>, b: Option<usize>, ka: Key, kb: Key, last: bool },
    Eq { a: Key, b: Key },
    Lt { a: Key, b: Key, or_eq: bool },
    Scalar { src: Src, keys: Vec<(usize, Key)>, tests: Vec<(usize, usize)>, col: Option<usize>, kind: ScalarKind, out: usize, bind: bool, bag: bool, bound: Option<(Key, bool)> },
    Let { a: usize, b: Key },
    Ne { a: Key, b: Key },
    Func { name: String, kinds: Vec<Of>, args: Vec<Key>, out: usize, bind: bool, texts: bool, kept: Option<u32> },
    Doc { a: Key, b: Key, eq: bool },
    DocOf { out: usize, n: Key, bind: bool },
    Test { op: String, s: Key, p: Key, matcher: bool, test: Option<u32>, want: bool },
    In { a: Key, set: Vec<i64>, want: bool },
    StrJoin { src: Src, keys: Vec<(usize, Key)>, tests: Vec<(usize, usize)>, x: (usize, bool), by: Vec<(usize, bool)>, sep: i64, out: usize, bind: bool },
}

impl Step {
    /// Whether the step observes slot `x`: a slot copy carries a deferred value; other operations observe their
    /// inputs, and a step that tests its result against a bound slot reads that slot.
    pub fn observes(&self, slot: usize) -> bool {
        let key = |k: &Key| matches!(k, Key::Slot(s) if *s == slot);
        match self {
            Step::Atom { keys, .. } => keys.iter().any(|(_, k)| key(k)),
            // A bounded min or max reads its bound too (decision 0511).
            Step::Scalar { bound: Some((b, _)), .. } if key(b) => true,
            Step::Scalar { keys, out, bind, .. } | Step::StrJoin { keys, out, bind, .. } => keys.iter().any(|(_, k)| key(k)) || !*bind && *out == slot,
            Step::Cat { a, b, out, bind } => key(a) || key(b) || !*bind && *out == slot,
            Step::Split { whole, a, b, ka, kb, .. } => key(whole) || a.is_none() && key(ka) || b.is_none() && key(kb),
            Step::Eq { a, b } | Step::Ne { a, b } | Step::Lt { a, b, .. } | Step::Doc { a, b, .. } => key(a) || key(b),
            Step::Func { args, out, bind, .. } => args.iter().any(key) || !*bind && *out == slot,
            Step::DocOf { n, out, bind } => key(n) || !*bind && *out == slot,
            Step::Test { s, p, .. } => key(s) || key(p),
            Step::In { a, .. } => key(a),
            Step::Let { .. } | Step::Unused { .. } => false,
        }
    }

    /// Whether the step reads slot `x`: what it observes, or a `Let`'s source.
    pub fn mentions(&self, x: usize) -> bool {
        self.observes(x) || matches!(self, Step::Let { b: Key::Slot(s), .. } if *s == x)
    }
}

/// The slots `step` binds.
pub fn binds_of(step: &Step) -> Vec<usize> {
    match step {
        Step::Atom { binds, .. } => binds.iter().map(|&(_, s)| s).collect(),
        Step::Let { a, .. } => vec![*a],
        Step::DocOf { out, bind: true, .. } | Step::Func { out, bind: true, .. } | Step::Scalar { out, bind: true, .. } | Step::Cat { out, bind: true, .. } => vec![*out],
        Step::Split { a, b, .. } => a.iter().chain(b.iter()).copied().collect(),
        _ => Vec::new(),
    }
}

/// The slots a step binds that the head can read (`tail`'s): a positive atom's binds, an output bound, a split's parts,
/// a `Let`'s slot.
fn bound_by(st: &Step) -> Vec<usize> {
    match st {
        Step::Atom { neg: false, binds, .. } => binds.iter().map(|&(_, s)| s).collect(),
        Step::Cat { out, bind: true, .. } | Step::Scalar { out, bind: true, .. } | Step::Func { out, bind: true, .. } | Step::DocOf { out, bind: true, .. } | Step::StrJoin { out, bind: true, .. } => vec![*out],
        Step::Split { a, b, .. } => a.iter().chain(b).copied().collect(),
        Step::Let { a, .. } => vec![*a],
        _ => Vec::new(),
    }
}

/// The first step from which the body binds no slot the head reads: past it, every row a step reads leads to the
/// same head row, so the walk needs one witness, not all of them (a semi-join on the rest of the body). A factorized
/// part's key, `fzk($d) :- demand($d), node($d, $v, …), line($v, $l)`, read every node of each document for one row
/// a document (PostHog: 10.6 M rows for 7,086 keys at one step).
pub fn tail(steps: &[Step], out: &[Term]) -> usize {
    let head: Vec<usize> = out.iter().flat_map(|t| match *t { Term::Slot(s) => vec![s], Term::Cat(a, b) => vec![a, b], Term::Const(_) => Vec::new() }).collect();
    steps.iter().enumerate().filter(|(_, st)| bound_by(st).iter().any(|s| head.contains(s))).map(|(i, _)| i + 1).max().unwrap_or(0)
}

/// How a step runs in its class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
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
    pub fn name(self) -> &'static str {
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

/// A text a text part reads, as the device's operand (`Opnd`): a symbol (a slot's or a constant), a held cat of two
/// (dotted or not, read from its parts where it is read), or a text a part made (its slot's place in the run's book).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TOp {
    Sym(Key),
    Cat(Key, Key, bool),
    Made(usize),
}

/// How a made text is made of its X (`Make`'s): X whole, a cat of X and Y, X between Y and Z (`str_between`), Y's every
/// place in X replaced by Z (`sql_replace`), a number's digits (`rr_to_string`, `zero_pad`'s width).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TMake {
    Copy,
    Cat { dot: bool, y: TOp },
    Between { y: TOp, z: TOp },
    LitReplace { y: Key, z: Key },
    Digits { n: Key, width: Option<Key> },
    /// A split's part at the last "." (`Make::LastDot`).
    LastDot { after: bool },
}

/// A text part's text, as the device stages the step: a text made into slot `to` (its place in the run's book, or,
/// `found`, the atom it is, no row where none is: the walk's `PROBE_OUT`); a made text in slot `range` compared with
/// symbol `y`; two texts compared, or (`split`) a literal text test, X its patterns (a set, split at its separator,
/// as the walk's `strings::test` splits it), Y its subject. `op`: the two equal (0), X Y's prefix (1), its suffix (2).
/// `keep`: rows whose verdict holds kept (`eq`, a test wanted), else those whose does not (`ne`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextPart {
    /// A made text into slot `to`: its place in the run's book, or (`found`) the atom it is, no row where none is, or
    /// (`none` too) `NO_ATOM` there, which no relation holds (an atom's key, `Chain::anti`).
    Made { x: TOp, make: TMake, to: usize, found: bool, none: bool },
    Is { range: usize, y: Key, keep: bool },
    Op { x: TOp, y: TOp, op: u32, keep: bool, split: bool },
    /// Node `from`'s text into slot `to`: its place in the run's book, or (`found`) the atom it is, no row where none
    /// is, or (`none` too) `NO_ATOM` there, which no relation holds (a negated atom's key, `Chain::anti`).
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

/// The device's form of a function (`caps::device_fn`), as a chain reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceFn {
    /// Integer arithmetic, its operation as a filter's row program numbers it (add 0, sub 1, mul 2, div 3, mod 4,
    /// max 5, min 6).
    Arith(u32),
    /// A text made of `texts` texts then `nums` numbers (`str_between`, `sql_replace`, `rr_to_string`, `zero_pad`).
    Made { texts: usize, nums: usize },
    /// A regex's replacement in a text: the text, then a constant regex and a constant replacement.
    RegexReplace,
    /// Any other the device has.
    Other,
}

/// What a chain reads of an input (`Src::In`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InputFacts {
    /// A view (of a source's rows), and whether it reads every row of its source unfiltered with no equalities.
    pub view: Option<bool>,
}

/// The facts a chain reads beyond the steps: the run's, setfix's until S4b2 and S4b3 move them here.
pub trait RuleFacts {
    /// A view's source, as a fused test reads it (`fuse::Views::Src`).
    type View: Clone;
    /// A fused row program: exec's plain one (`fuse::Fused`), as the run holds it (setfix's `rowcode::Fused`, its
    /// `BlockProgram` beside it).
    type Fused: std::ops::Deref<Target = fuse::Fused<Self::View>>;
    fn steps(&self) -> &[Step];
    fn out(&self) -> &[Term];
    fn nslots(&self) -> usize;
    /// The most slots and steps a class holds (`class::SLOTS`, `parts::STEPS_MOST`).
    fn limits(&self) -> (usize, usize);
    /// The most probes a witness stages, and a stage's keys and tests (`setfix::WITNESS_PROBES`, `STAGE_KEYS`,
    /// `STAGE_TESTS`).
    fn stage_limits(&self) -> (usize, usize, usize);
    fn input(&self, n: usize) -> InputFacts;
    /// Whether the device reads input `n` in place for a probe by `keys` key columns (`device_readable`).
    fn device_readable(&self, n: usize, keys: usize) -> bool;
    /// Whether the device reads input `n` as a view in place for the key columns `cols` (`device_viewed`).
    fn device_viewed(&self, n: usize, cols: &[usize]) -> bool;
    /// Why a part cannot probe step `i`'s source by its keys as the walk does (`probed_by`).
    fn probed_by(&self, i: usize) -> Result<(), &'static str>;
    /// Whether step `i` is an aggregate joined back at its extreme by the step after it (`back_at_extreme`).
    fn back_at_extreme(&self, i: usize) -> bool;
    /// Whether step `i`'s key is measured to name at most one row (`JoinRule::lookups`).
    fn lookup(&self, i: usize) -> bool;
    /// Whether step `i` has a range, its column between a later comparison's ends (`JoinRule::ranges`).
    fn ranged(&self, i: usize) -> bool;
    /// The texts step `i` makes that are only looked up (`JoinRule::probes`' `PROBE_OUT`).
    fn finds(&self, i: usize) -> bool;
    /// Step `i`'s probe word (`JoinRule::probes`: `analyse::PROBE_*`, `UNREAD_*`), 0 where it has none.
    fn probe(&self, i: usize) -> u8;
    /// Whether step `i` has a fused program (`JoinRule::fused_at`).
    fn fused_at(&self, i: usize) -> bool;
    /// Whether step `i` has a program as the device fuses it (`JoinRule::device_fused_at`), asked without making it.
    fn device_fused(&self, i: usize) -> bool;
    /// Step `i`'s program as the device fuses it (`JoinRule::device_fused_at`).
    fn device_fused_at(&self, i: usize) -> Option<Self::Fused>;
    /// The filters of steps `from..stop` fused over the slots `slots` (`fuse::fused`), where they fuse to steps.
    fn filters_fused(&self, slots: &[(usize, usize)], from: usize, stop: usize) -> Option<Self::Fused>;
    /// The device's form of function `name`.
    fn device_fn(&self, name: &str) -> Option<DeviceFn>;
    /// Function `name`'s result, where it is one of known signature (`strings::functions::signature`).
    fn result_of(&self, name: &str) -> Option<Of>;
    /// Whether `name` is a path read off its atom where no batch is bound (`vtab::syntax::PATH_ATOM_READS`).
    fn path_atom_read(&self, name: &str) -> bool;
}

/// A rule's chain of parts (`chain`): each part's kind (every step's, `kinds`; an offering walk's, `cut`), the slots
/// bound before it, its steps (the first, how many), its fused row program and its text.
pub struct Chain<F> {
    /// None where a step past a witness has no part (the offering walk's witness takes them).
    pub kinds: Option<Vec<Kind>>,
    pub cut: Option<Vec<Kind>>,
    pub before: Vec<Vec<usize>>,
    pub steps: Vec<(usize, usize)>,
    pub fused: Vec<Option<F>>,
    pub texts: Vec<Option<TextPart>>,
    /// The head's slots that hold a made text (its place in the run's book), interned at the head (`Out::Made`).
    pub made_head: Vec<usize>,
    /// Each joined head term's (`Term::Cat`) column and the slot its text is made into (a `made_head` slot).
    pub cat_head: Vec<(usize, usize)>,
    /// Each made text a negated atom reads (its slot) and the slot of its own that holds the atom it is.
    pub anti: Vec<(usize, usize)>,
}

/// Why `chain` refused, and at which step where a step's part refused.
pub struct Refused {
    pub why: &'static str,
    pub at: Option<usize>,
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
    /// Each made text a negated atom reads and the slot of the atom it is (`Chain::anti`).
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
        // An atom reads a made text's atom from a slot of its own (`Chain::anti`).
        let anti = |x: usize| matches!(step, Step::Atom { .. }) && self.anti.iter().any(|a| a.0 == x);
        self.made.iter().chain(self.held.iter().map(|(s, _)| s)).any(|&x| step.mentions(x) && !anti(x))
    }
}

/// The parts of a rule's steps, built or not, as the device's plan of them stages them (the shape's one form): an
/// atom with the filters after it fused (`device_fused_at`), a run of filters one, a run of slots set one. Every
/// step's (`kinds`; none where a step past a witness has no part), and an offering walk's past its tail (`cut`: one
/// witness, the device's where it stages one, else parts that make at most a row a binding, a last step that binds a
/// semi-join; none where an atom that binds lies past it, not last). Why it has none: a step no part is of.
pub fn chain<R: RuleFacts>(j: &R) -> Result<Chain<R::Fused>, Refused> {
    let steps = j.steps();
    let (slots_most, steps_most) = j.limits();
    let whole_refused = |why| Refused { why, at: None };
    if steps.is_empty() || j.nslots() > slots_most || steps.len() + 1 > steps_most {
        return Err(whole_refused("its size"));
    }
    let cut = tail(steps, j.out());
    let (mut kinds, mut before, mut spans, mut fuseds, mut texts) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut bound: Vec<usize> = Vec::new();
    let mut ts = TextState { held: Vec::new(), made: Vec::new(), extra: j.nslots(), last: None, anti: Vec::new() };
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
            Err(why) => return Err(Refused { why, at: Some(i) }),
        };
        if made.iter().all(|p| p.3.is_none()) {
            ts.last = None;
        }
        let mut span = 0;
        for (kind, n, fused, text) in made {
            // Coalesce consecutive `Kind::Pass` parts (e.g. multiple held `Cat`s or `Step::Unused`s in a row)
            // without crossing a witness or tail `cut` boundary.
            if kind == Kind::Pass
                && kinds.last() == Some(&Kind::Pass)
                && witness.is_none_or(|(wp, _)| wp != kinds.len())
                && i + span != cut
                && spans.last().is_some_and(|&(si, sn)| si + sn == i + span)
            {
                spans.last_mut().expect("non-empty").1 += n;
                span += n;
                continue;
            }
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
        // A made text's atom for its negated atoms (`Chain::anti`): bound as its text is, carried to them.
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
    for (col, t) in j.out().iter().enumerate() {
        let Term::Cat(a, b) = *t else { continue };
        if witness.is_some() || !whole {
            return Err(whole_refused("a joined head past a witness"));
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
    if ts.extra > slots_most {
        return Err(whole_refused("its size"));
    }
    let mut made_head: Vec<usize> = ts.made.iter().copied().filter(|&x| j.out().iter().any(|t| matches!(*t, Term::Slot(s) if s == x))).collect();
    made_head.extend(cat_head.iter().map(|&(_, s)| s));
    let c = if let Some((p, w)) = witness {
        // Its part's slots bound before it, its first step (the rest its probes), no program. A part between the
        // tail and it that makes more than a row a binding (an atom that binds) makes the same head row again for
        // each: the walk's one witness starts at the tail. Such a class has no cut (`cut` none), as below: offering, it
        // runs its whole chain, and the head's dedup drops the rows made again. The data layer's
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
        // anti-join, an aggregate, a lookup), so the walk's first row made ends nothing they would make; a last step
        // there that binds its own part, a semi-join. A part past it that makes more (an atom that binds, not last),
        // walks.
        let mut k = kinds.clone();
        let mut one = true;
        for (p, &(i, span)) in spans.iter().enumerate().filter(|&(_, &(i, _))| i >= cut) {
            match k[p] {
                // A last probe, with the filter after it fused: a semi-join whose match passes it (`RowProg::filters`),
                // counted as the walk's fused probe (`ProbeSetup::exists`): its every match, then a row out a binding.
                // One filter: what the walk counts of it is the part's rows out.
                Kind::Probe if i + span == steps.len() && i > 0 && span <= 2 => k[p] = Kind::Semi,
                Kind::ViewJoin if span == 1 && i + 1 == steps.len() && i > 0 => k[p] = Kind::ViewSemi,
                // A lookup (its key measured to name at most one row) makes at most a row a binding.
                Kind::Probe if span == 1 && j.lookup(i) => {}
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

/// Whether the steps from `i` are one witness as the device stages them (`device::witness_stage`, decision 0277),
/// `bound` the slots bound before `i`: past the tail (`tail`), an atom over an input that binds slots, then at most
/// `WITNESS_PROBES` atoms (or negated atoms), keyed by slots bound before `i`, constants or the first atom's columns;
/// none with a fused program, each within a stage's keys and tests, an input read where the device reads it
/// (`device_readable`). A probe may read a relation of the component (a delta, or its rows so far): the class reads it
/// by its key-led order as any probe does, and the device's class has no witness part. `cut`: the rule's tail (`tail`),
/// asked once by the chain, not a step.
fn witness_at<R: RuleFacts>(j: &R, i: usize, cut: usize, bound: &[usize]) -> bool {
    if i < cut {
        return false;
    }
    let steps = j.steps();
    let Step::Atom { src: Src::In(n), neg: false, keys, binds, tests } = &steps[i] else { return false };
    let rest = &steps[i + 1..];
    let (probes_most, keys_most, tests_most) = j.stage_limits();
    if binds.is_empty() || j.device_fused(i) || rest.len() > probes_most || keys.len() > keys_most || tests.len() > tests_most {
        return false;
    }
    if !j.device_readable(*n, keys.len()) {
        return false;
    }
    rest.iter().enumerate().all(|(m, st)| {
        let Step::Atom { src: ps, keys: bk, tests: bt, .. } = st else { return false };
        !j.device_fused(i + 1 + m)
            && bk.len() <= keys_most
            && bt.len() <= tests_most
            && match ps {
                Src::In(r) => j.device_readable(*r, bk.len()),
                Src::Delta(_) | Src::Full(_) | Src::FullMulti(..) => true,
            }
            && bk.iter().all(|&(_, k)| match k {
                Key::Slot(x) => bound.contains(&x) || binds.iter().any(|&(_, b)| b == x),
                Key::Const(_) => true,
            })
    })
}

/// A text made of two names (`cat`'s, dotted; `str_concat`'s, not), unless it is bound already: its slot, its two
/// parts, whether it binds, and whether dotted (the device's `joined`).
fn joined(step: &Step) -> Option<(usize, Key, Key, bool, bool)> {
    match step {
        Step::Cat { out, a, b, bind } => Some((*out, *a, *b, *bind, true)),
        Step::Func { name, args, out, bind, .. } if name == "str_concat" && args.len() == 2 => Some((*out, args[0], args[1], *bind, false)),
        _ => None,
    }
}

/// The literal text tests (the device's `literal_test`).
fn literal_test(op: &str) -> bool {
    matches!(op, "equals" | "prefix" | "suffix")
}

/// Whether `s` reads a held cat in slot `out` where it is (the device's `held_reader`): what the device holds a cat
/// for rather than make it.
fn held_reader<R: RuleFacts>(j: &R, s: &Step, out: usize) -> bool {
    let me = |k: &Key| matches!(k, Key::Slot(x) if *x == out);
    matches!(s, Step::Eq { .. } | Step::Ne { .. })
        || matches!(s, Step::Func { name, bind: true, .. } if matches!(name.as_str(), "str_cmp" | "rr_strlen"))
        || matches!(s, Step::Test { op, .. } if literal_test(op))
        || matches!(s, Step::Test { p, matcher: true, .. } if !me(p))
        || matches!(s, Step::Func { name, args, bind: true, .. } if j.device_fn(name) == Some(DeviceFn::RegexReplace) && args.len() == 3 && me(&args[0]) && !args[1..].iter().any(me))
        || matches!(s, Step::Func { name, args, bind: true, .. } if name == "str_between" && args.len() == 3 && args[1..].iter().any(me) && !me(&args[0]))
        || joined(s).is_some_and(|(o, ..)| o != out)
}

/// Whether the class reads a held cat in slot `out` as `s` does: compared (`TextOp`), a cat's part, or a
/// `str_between`'s prefix or suffix (its operands).
fn held_read_here(s: &Step, out: usize) -> bool {
    matches!(s, Step::Eq { .. } | Step::Ne { .. })
        || matches!(s, Step::Test { op, .. } if literal_test(op))
        || matches!(s, Step::Func { name, args, bind: true, .. } if name == "str_between" && args.len() == 3 && !matches!(args[0], Key::Slot(x) if x == out))
        || joined(s).is_some_and(|(o, ..)| o != out)
}

/// A text function a text part makes (`TMake`): `str_between`, `sql_replace`, `rr_to_string`, `zero_pad`, as the
/// device's `ROWTEXT` makes them, its text and number arguments.
fn made_fn<R: RuleFacts>(j: &R, name: &str) -> Option<(usize, usize)> {
    match j.device_fn(name)? {
        DeviceFn::Made { texts, nums } => Some((texts, nums)),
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
/// (`node_atom`'s) nor a path read off its atom where no batch is bound: the walk's `func_value` gives each its
/// source's `node_read_ref` as it is.
const NODE_NUMBER_READS: [&str; 7] = ["node_path", "path_node", "rr_node_order", "text_len", "indent", "line_text_len", "line_indent"];

/// Whether `step` is a node's number read (`NODE_NUMBER_READS`) of a bound node source (`texts`), no text kept for
/// it (`kept`), at most 8 arguments: the class's `Kind::Func` of `node_number_call`.
fn node_number_read<R: RuleFacts>(j: &R, step: &Step) -> bool {
    matches!(step, Step::Func { name, args, texts: true, kept: None, .. }
        if NODE_NUMBER_READS.contains(&name.as_str()) && !j.path_atom_read(name) && !args.is_empty() && args.len() <= 8)
}

/// Step `step`'s integer arithmetic, where it is one the device's filter computes: its operation (`RowProg::arith`'s),
/// as the walk's `strings::functions` computes it (none: its row dropped).
pub fn arith_of<R: RuleFacts>(j: &R, step: &Step) -> Option<u32> {
    let Step::Func { name, kinds, args, bind: true, .. } = step else { return None };
    arith(j.device_fn(name), args.len(), kinds.iter().all(|k| *k == Of::Number))
}

/// A function's integer arithmetic as a filter computes it (`arith_of`): its device form `f`'s operation, where it
/// has `nargs` arguments, all numbers (`numbers`).
pub fn arith(f: Option<DeviceFn>, nargs: usize, numbers: bool) -> Option<u32> {
    let Some(DeviceFn::Arith(op)) = f else { return None };
    (nargs == 2 && numbers).then_some(op)
}

/// Whether `step` is a function the class computes as the walk does (`Kind::Func`): one of known signature, at most 8
/// arguments, not a node's read (its `texts`), not one a filter computes (`arith_of`), a text part makes (`made_fn`),
/// or a cat is (`joined`).
fn generic_fn<R: RuleFacts>(j: &R, step: &Step) -> bool {
    matches!(step, Step::Func { name, kinds, args, texts: false, .. }
        if args.len() <= 8 && kinds.len() == args.len() && j.result_of(name).is_some() && made_fn(j, name).is_none())
        && arith_of(j, step).is_none()
        && joined(step).is_none()
}

/// Why the class cannot read slot `x`'s made text as each step after step `i` reads it (none: it can): a cat of
/// it, a text function of it, a comparison of it (`text_step` checks the form of each). The head reads it as its
/// atom (`Out::Made`).
fn made_readers<R: RuleFacts>(j: &R, i: usize, x: usize) -> Result<(), &'static str> {
    made_readers_but(j, i, x, false)
}

/// `made_readers`, an atom keyed by it (negated or not) read too where `atoms` (its key the atom it is, else
/// `NO_ATOM`, which no relation holds: `Chain::anti`).
fn made_readers_but<R: RuleFacts>(j: &R, i: usize, x: usize, atoms: bool) -> Result<(), &'static str> {
    for s in j.steps()[i + 1..].iter().filter(|s| s.mentions(x)) {
        let ok = match s {
            Step::Atom { binds, .. } if atoms => binds.iter().all(|&(_, y)| y != x),
            Step::Eq { .. } | Step::Ne { .. } => true,
            Step::Test { op, p, .. } if literal_test(op) => !matches!(p, Key::Slot(y) if *y == x),
            // Any other test reads its texts from the book (`TextPart::Test`).
            Step::Test { .. } => true,
            _ if joined(s).is_some() => true,
            Step::Func { name, .. } if made_fn(j, name).is_some() => true,
            // Read as a text argument, from the book (`TextPart::Func`'s `made`).
            Step::Func { kinds, args, out, .. } if generic_fn(j, s) => *out != x && args.iter().zip(kinds.iter()).all(|(a, k)| !matches!(a, Key::Slot(y) if *y == x) || *k == Of::Text),
            _ => false,
        };
        if !ok {
            return Err("a made text read otherwise than as a text");
        }
    }
    Ok(())
}

/// A negated atom's key `k` (`Chain::anti`): a made text's slot read as the slot of the atom it is.
pub fn anti_key(anti: &[(usize, usize)], k: Key) -> Key {
    match k {
        Key::Slot(x) => Key::Slot(anti.iter().find(|a| a.0 == x).map_or(x, |a| a.1)),
        k => k,
    }
}

type Parts = Vec<(Kind, usize, Option<TextPart>)>;

/// Step `i`'s parts where it makes or compares texts, as the device stages it (`device::compile`'s cats, text
/// functions and comparisons of texts), `bound` the slots bound before it and `ts` the texts the steps before hold:
/// `None` where it is no such step. A cat read only as text is held (`Pass`); one read otherwise, a text function,
/// and a cat of a made text are made (`MadeText`), compared with a bound slot where not bound (a slot of the class's
/// own, then `TextIs`); a comparison of a held cat is `TextOp`. Why none: a form the device has none of, or the class.
fn text_step<R: RuleFacts>(j: &R, i: usize, bound: &[usize], ts: &mut TextState) -> Option<Result<Parts, &'static str>> {
    let steps = j.steps();
    let step = &steps[i];
    let unbound = |k: &Key| matches!(k, Key::Slot(x) if !bound.contains(x));
    let in_head = |x: usize| j.out().iter().any(|t| matches!(*t, Term::Slot(s) if s == x));
    let finds = |bind: bool| bind && j.finds(i);
    // A made text, compared with bound slot `out` (`bind` false): into a slot of the class's own, then compared. Bound,
    // its atom where the walk only looks it up (`found`), no row where none is.
    let made = |ts: &mut TextState, x: TOp, make: TMake, out: usize, bind: bool, found: bool| -> Result<Parts, &'static str> {
        if bind {
            let mut parts = Vec::with_capacity(2);
            if !found {
                if made_readers(j, i, out).is_err() {
                    // Read by an atom's key too (reach_edges' `probe1-exists` by a cat compared by `ne` first): its
                    // atom, else `NO_ATOM`, into a slot of the class's own first, which the atoms' keys read
                    // (`Chain::anti`), as a node's text's is.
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
            made(ts, x, TMake::Cat { dot, y }, out, bind, finds(bind))
        } else if bind && !in_head(out) && steps[i + 1..].iter().filter(|s| s.mentions(out)).all(|s| held_reader(j, s, out) && held_read_here(s, out)) {
            // Held: read where it is read, from its parts (the device's `deferred`). One read otherwise (a function
            // of it) is made, below.
            ts.held.push((out, (a, b, dot)));
            ts.last = None;
            Ok(vec![(Kind::Pass, 1, None)])
        } else if bind {
            made(ts, TOp::Cat(a, b, dot), TMake::Copy, out, true, finds(true))
        } else {
            // Compared with bound slot `out`: its symbol, or a text no symbol is (a made text, a held cat), read as
            // the walk compares the two (`TextOp`).
            let y = ts.op(Key::Slot(out));
            ts.last = None;
            Ok(vec![(Kind::TextOp, 1, Some(TextPart::Op { x: TOp::Cat(a, b, dot), y, op: 0, keep: true, split: false }))])
        };
        return Some(r);
    }
    // A split at its last "." (`split_dot`'s, `Step::Split::last`: at most one a row): each part it binds a text made
    // of the whole (`TMake::LastDot`), its atom where the walk only looks it up (`PROBE_A`, `PROBE_B`), none where no
    // step reads it (the walk's 0); a part it compares (`ka`, `kb`) made into a slot of the class's own and compared.
    // One part at least, so a whole whose first byte is its last "." makes no row, as the walk's split makes none. A
    // split at every "." is a part of its own (`Kind::Split`, `split_each`).
    if let Step::Split { whole, a, b, ka, kb, last: true } = step {
        if i == 0 || unbound(whole) {
            return Some(Err("a split of an unbound slot"));
        }
        let probe = j.probe(i);
        let x = ts.op(*whole);
        let own = |ts: &mut TextState, after: bool, y: Option<Key>| {
            let to = ts.extra;
            ts.extra += 1;
            ts.made.push(to);
            ts.last = None;
            let made = (Kind::MadeText, 0, Some(TextPart::Made { x, make: TMake::LastDot { after }, to, found: false, none: false }));
            match y {
                Some(y) => vec![made, (Kind::TextIs, 0, Some(TextPart::Is { range: to, y, keep: true }))],
                None => vec![made],
            }
        };
        let mut parts = Vec::new();
        for (after, part, k, look, unread) in [(false, *a, *ka, analyse::PROBE_A, analyse::UNREAD_A), (true, *b, *kb, analyse::PROBE_B, analyse::UNREAD_B)] {
            match part {
                Some(_) if probe & unread != 0 => {}
                Some(out) => match made(ts, x, TMake::LastDot { after }, out, true, probe & look != 0) {
                    Ok(p) => parts.extend(p),
                    Err(e) => return Some(Err(e)),
                },
                None if matches!(k, Key::Slot(y) if ts.texty(y)) => return Some(Err("a made text compared with a text no symbol is")),
                None => parts.extend(own(ts, after, Some(k))),
            }
        }
        if parts.is_empty() {
            parts.extend(own(ts, false, None));
        }
        // The step's one span, its last part's.
        for p in &mut parts {
            p.1 = 0;
        }
        parts.last_mut().expect("a split's part").1 = 1;
        return Some(Ok(parts));
    }
    match step {
        // A node's text whole, read through the walk's node source (`Step::Func`'s `texts`).
        Step::Func { name, args, out, bind: true, texts: true, kept, .. } if let Some(read) = node_text_read(name).filter(|&r| r == "rr_node_text_any" || kept.is_none()) => {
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
        Step::Func { name, args, out, bind: false, texts: true, kept, .. } if let Some(read) = node_text_read(name).filter(|&r| r == "rr_node_text_any" || kept.is_none()) => {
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
        Step::Func { name, kinds, args, out, bind, .. } if made_fn(j, name).is_some() => {
            let (nt, nn) = made_fn(j, name).expect("a made text's function");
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
            Some(made(ts, x, make, *out, *bind, finds(*bind)))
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
            let o = match op.as_str() {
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
        Step::Func { args, out, bind, .. } if i > 0 && node_number_read(j, step) => {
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
        Step::Func { name, kinds, args, out, bind, .. } if i > 0 && generic_fn(j, step) => {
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
            let text = j.result_of(name) == Some(Of::Text);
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
fn neg_first<R: RuleFacts>(j: &R) -> Option<Result<Parts, &'static str>> {
    let Step::Atom { src, neg: true, keys, .. } = &j.steps()[0] else { return None };
    if let Err(e) = j.probed_by(0) {
        return Some(Err(e));
    }
    let kcols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
    let viewed = match src {
        Src::In(n) => j.device_viewed(*n, &kcols),
        _ => false,
    };
    Some(Ok(vec![(Kind::Scan, 0, None), (if viewed { Kind::ViewAnti } else { Kind::Anti }, 1, None)]))
}

/// Step `i`'s part, `bound` the slots bound before it: its kind, how many steps it spans, and its fused program;
/// none of them reads a text `ts` holds (a filter's run stops before one). Why none: a step no part is of.
fn part_at<R: RuleFacts>(j: &R, i: usize, bound: &[usize], ts: &TextState) -> Result<(Kind, usize, Option<R::Fused>), &'static str> {
    let steps = j.steps();
    let step = &steps[i];
    if ts.mentions_text(step) {
        return Err("a made text read otherwise than as a text");
    }
    // The steps a filter's run or an atom's fused filters may take: up to the first that reads a held text.
    let stop = (i..steps.len()).find(|&k| ts.mentions_text(&steps[k])).unwrap_or(steps.len());
    Ok(match step {
        // Leading filters: a scan of the bindings (`Kind::Bindings`), its program theirs, each slot a column of the
        // binding's row (its value, or the preset constant).
        Step::Lt { .. } | Step::Eq { .. } | Step::Ne { .. } | Step::Doc { .. } | Step::DocOf { .. } | Step::In { .. } if i == 0 => {
            // The slots the filters read, the bindings' (a document's they bind aside).
            let lead = steps[..stop].iter().take_while(|s| matches!(s, Step::Lt { .. } | Step::Eq { .. } | Step::Ne { .. } | Step::Doc { .. } | Step::DocOf { .. } | Step::In { .. })).collect::<Vec<_>>();
            let made: Vec<usize> = lead.iter().filter_map(|s| match s { Step::DocOf { out, bind: true, .. } => Some(*out), _ => None }).collect();
            let slots: Vec<(usize, usize)> = (0..j.nslots()).filter(|&x| !made.contains(&x) && lead.iter().any(|s| s.mentions(x))).map(|s| (s, s)).collect();
            let f = j.filters_fused(&slots, 0, stop).ok_or("a first filter with no row program")?;
            fuse::fits(&f, true)?;
            (Kind::Bindings, f.steps, Some(f))
        }
        Step::Scalar { keys: _, col, kind, out, bind, bound: limit, .. } if i > 0 => {
            // A sum past 64 bits is the walk's (its pending sum: the class leaves its run to the walk); a least or most
            // joined back at its extreme reads its rows there (`back_at_extreme`): it walks.
            if !matches!(kind, ScalarKind::Count | ScalarKind::Sum | ScalarKind::Min | ScalarKind::Max) || (*kind != ScalarKind::Count && col.is_none()) {
                return Err("an aggregate other than a count, a sum, a least or a most");
            }
            // A bounded one (decision 0511) is a least or a most, folded on its bound's side.
            if limit.is_some() && !matches!(kind, ScalarKind::Min | ScalarKind::Max) {
                return Err("a bounded aggregate other than a least or a most");
            }
            if j.back_at_extreme(i) {
                return Err("an aggregate joined back at its extreme");
            }
            if !*bind && !bound.contains(out) {
                return Err("an aggregate's test of a slot no step binds");
            }
            j.probed_by(i)?;
            (Kind::Agg, 1, None)
        }
        Step::Atom { src, neg, keys, binds, tests } => {
            j.probed_by(i)?;
            // A first step that binds nothing is the walk's test: the rest runs once a binding if a row holds its
            // key. Its rows found by its keys alone, the first stands for them; one its tests or filters choose among,
            // or with no key, walks.
            if i == 0 && !*neg && binds.is_empty() && (keys.is_empty() || !tests.is_empty() || j.fused_at(0)) {
                return Err("a first step's test of rows other than by its keys");
            }
            // As the device reads it: a view in place (`device_viewed`: `device_read`'s answer, asked without making a
            // row, so naming a part solves no axis), and a first join keyed by constants alone, are its view parts'.
            let kcols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
            let viewed = match src {
                Src::In(n) => j.device_viewed(*n, &kcols),
                _ => false,
            };
            let consts = keys.iter().all(|&(_, k)| matches!(k, Key::Const(_)));
            let kind = match (i, *neg) {
                (0, false) if !binds.is_empty() && consts && (viewed || !keys.is_empty()) => Kind::ViewScan,
                // A first step's key is the walk's preset slots' or constants: its rows found by the probe.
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
            // A scan or a probe with no key of a view a range narrows reads the view's source's rows (`scan_within`):
            // the class's rows of the view are its source's, the same where the view reads every source row unfiltered
            // (`whole`, no equalities); else it walks.
            if matches!(kind, Kind::Scan | Kind::Probe | Kind::Semi | Kind::Anti) && keys.is_empty() && j.ranged(i) && matches!(src, Src::In(n) if j.input(*n).view == Some(false)) {
                return Err("a view with no key a range narrows");
            }
            let fused = match kind {
                Kind::Scan | Kind::Probe | Kind::ViewScan | Kind::ViewJoin => j.device_fused_at(i),
                _ => None,
            };
            if fused.as_ref().is_some_and(|f| i + 1 + f.steps > stop) {
                return Err("a made text read otherwise than as a text");
            }
            if let Some(f) = &fused {
                fuse::fits(f, false)?;
            }
            (kind, 1 + fused.as_ref().map_or(0, |f| f.steps), fused)
        }
        Step::Lt { .. } | Step::Eq { .. } | Step::Ne { .. } | Step::Doc { .. } | Step::DocOf { bind: false, .. } | Step::In { .. } if i > 0 => {
            // The filters over the bindings, every slot bound so far a column of its own (the device's).
            let mut slots: Vec<usize> = bound.iter().copied().filter(|&s| !ts.texty(s)).collect();
            slots.sort_unstable();
            slots.dedup();
            let slots: Vec<(usize, usize)> = slots.into_iter().map(|s| (s, s)).collect();
            let f = j.filters_fused(&slots, i, stop).ok_or("a filter with no row program")?;
            fuse::fits(&f, true)?;
            (Kind::Filter, f.steps, Some(f))
        }
        Step::Func { args, bind: true, .. } if i > 0 && arith_of(j, step).is_some() => {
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
            // Consecutive binds of slots: one map, as many as a record binds (`RECORD_MOST`).
            let n = steps[i..stop].iter().take(RECORD_MOST).take_while(|s| matches!(s, Step::Let { .. } | Step::DocOf { bind: true, .. })).count();
            (Kind::Map, n, None)
        }
        _ => return Err(unparted(step)),
    })
}

/// A record's most columns, parameters, binds and outputs (`metal_join::Stage`'s, which a part's row program is read
/// from: `rerail_join_classes::class::row_prog`).
pub const RECORD_MOST: usize = 16;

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
