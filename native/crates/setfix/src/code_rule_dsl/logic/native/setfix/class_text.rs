//! The text steps of a join's class at the walk's site (the "Drop-in Join Classes" design, step 4): which parts a
//! rule's text steps are, as the device's compile makes its text stages (`device::compile`: a cat or a node's text held
//! where it is only compared, a made text, a test of one, a comparison or a length of names), and the walk's texts its
//! text parts read and make (`WalkTexts`: its interner, its scratch, its nodes' texts) and its tests (`WalkTest`).
//!
//! The parts are named as the device's records name them (`class::form_names`): a record's mode and its texts' kinds,
//! so both sites name a rule by one choice. A step the device has no text stage of is none here too.

use super::class_site::SetfixSite;
use super::*;
use crate::code_rule_dsl::logic::device::caps::{self, DeviceFn, TextFn};
use rerail_join_classes::parts::Val;
use rerail_join_classes::text::{Make, Opnd, TextSite, TextTester};
use std::cell::RefCell;
use std::collections::HashMap;

/// A held text's form (`device::held_kind`): a cat's, dotted or not, or a node's text.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Held {
    Dot,
    Plain,
    Node,
}

/// What a text test's part tests by: a test step's matcher, or a text-test relation's (its atom's view's).
#[derive(Clone, Copy, Debug)]
pub(super) enum TestBy {
    Step(usize),
    Rel(usize),
}

/// A text step's part, as the device's record of it names it.
#[derive(Clone, Copy, Debug)]
pub(super) enum TextPart {
    /// A step another part covers (a held cat's or node's text, read where it is by the parts after).
    Pass,
    /// A node's text, made (`NodeText`).
    Node { from: usize, to: usize },
    /// A made text (`MadeText`).
    Made { x: Opnd, make: Make, to: usize },
    /// A substring of a symbol, read only by the test after it (`SubText`).
    Sub { f: u32, from: usize, n0: Val, n1: Val, to: usize },
    /// A test of the made text just before (`TextIs`): `range` holds it (a `MadeText`'s, `made`, or a `SubText`'s of
    /// the symbol in `src`), `y` its other text.
    Is { src: usize, range: usize, y: Val, op: u32, keep: bool, made: bool },
    /// A text test of others (`TextOp`).
    Op { x: Opnd, y: Opnd, op: u32, keep: bool, split: bool, host: bool },
    /// A text test by a matcher (`TextTest`).
    Test { x: Opnd, want: bool, verdict: bool, by: TestBy },
    /// `str_cmp` or `instr` (`TextCmp`).
    Cmp { f: u32, x: Opnd, y: Opnd, to: usize },
    /// `strlen` of a symbol (`TextLen`).
    Len { from: usize, to: usize },
}

// SAFETY: its one pointer, a replacement's automaton (`Make::Replace`), is never made at the walk's site (its
// replacements are its functions', `Make::Func`): it holds nothing another thread could see changed.
unsafe impl Send for TextPart {}
// SAFETY: as `Send`'s; a plan's part is never written once made.
unsafe impl Sync for TextPart {}

impl TextPart {
    pub(super) fn name(&self) -> &'static str {
        match self {
            TextPart::Pass => "Pass",
            TextPart::Node { .. } => "NodeText",
            TextPart::Made { .. } => "MadeText",
            TextPart::Sub { .. } => "SubText",
            TextPart::Is { .. } => "TextIs",
            TextPart::Op { .. } => "TextOp",
            TextPart::Test { .. } => "TextTest",
            TextPart::Cmp { .. } => "TextCmp",
            TextPart::Len { .. } => "TextLen",
        }
    }
}

const TEXT_EQ: u32 = 0;
const NAMES_LEN: u32 = 1;

/// The device's text state as its compile carries it from step to step: the held texts (`deferred`), the slots of
/// made texts (`arena`), the slots a `let` set to a constant (`known`), the slots an input relation's column bound
/// (`origin`), the slots bound, and the next slot past the rule's (`extra`, past the walk's pair slot).
pub(super) struct TextPlan {
    pub(super) deferred: HashMap<usize, (Key, Key, Held)>,
    pub(super) arena: Vec<usize>,
    known: HashMap<usize, i64>,
    origin: Vec<bool>,
    bound: Vec<bool>,
    pub(super) extra: usize,
    /// The binding of the long-text nodes its nodes' texts are read through (`Step::Func`'s `texts`).
    nodes: Option<*const NodeTexts>,
    /// The component's own columns of made texts and of symbols (`JoinRule::own`), and the slots an own atom bound
    /// from a column of symbols (`own_sym`, read as an input column's are).
    own_texts: Vec<(usize, usize)>,
    own_syms: Vec<(usize, usize)>,
    own_sym: Vec<bool>,
}

/// Whether two steps' bindings of the long-text nodes bind one source (`device::same_nodes`).
fn same_nodes(a: &NodeTexts, b: &NodeTexts) -> bool {
    std::ptr::eq(a, b)
        || match (a, b) {
            (NodeTexts::Held(x), NodeTexts::Held(y)) => Arc::ptr_eq(x, y),
            (NodeTexts::At(x), NodeTexts::At(y)) => x.ptr_eq(y),
            _ => false,
        }
}

/// Whether `s` reads slot `x`.
fn mentions(s: &Step, x: usize) -> bool {
    s.mentions(x)
}

/// The literal text tests (`device::literal_test`): `equals`, `prefix`, `suffix`.
fn literal_test(op: &str) -> Option<u32> {
    match op {
        "equals" => Some(0),
        "prefix" => Some(1),
        "suffix" => Some(2),
        _ => None,
    }
}

/// A text made of two names (`device::joined`): its slot, its parts, whether it binds, its form.
fn joined(step: &Step) -> Option<(usize, Key, Key, bool, Held)> {
    match step {
        Step::Cat { out, a, b, bind } => Some((*out, *a, *b, *bind, Held::Dot)),
        Step::Func { name, args, out, bind, .. } if *name == "str_concat" && args.len() == 2 => Some((*out, args[0], args[1], *bind, Held::Plain)),
        _ => None,
    }
}

/// The device's text function of `name` (`device::text_function`): its number (`TEXTFN_*`), texts, numbers.
fn text_function(name: &str) -> Option<(u32, usize, usize)> {
    use TextFn::*;
    let Some(DeviceFn::Text { f, texts, nums }) = caps::device_fn(name) else { return None };
    let f = match f {
        Lower => 0,
        Head => 1,
        Dir => 2,
        Substr => 3,
        Slice => 4,
        ToString => 5,
        Replace => 6,
        SqlSubstr => 7,
        AsciiLower => 8,
        AsciiUpper => 9,
        ZeroPad => 11,
        StrBetween => 12,
        PkgUp => 13,
        RxGroup | RxExtract => 14,
        NodeTextAny => 15,
        NodeText => 16,
        Trim => 17,
        LTrim => 18,
        TrimSet => 19,
        LTrimSet => 20,
        RTrimSet => 21,
        JoinNonempty => 22,
        Nfkc => 23,
        NodeName => 24,
        NodeOpAt => 25,
        NodeValue => 26,
    };
    Some((f, texts, nums))
}

/// Whether `step` reads slot `x`'s made text as the device can (`device::arena_reader`).
fn arena_reader(step: &Step, x: usize) -> bool {
    let me = |k: &Key| matches!(k, Key::Slot(s) if *s == x);
    match step {
        Step::Eq { .. } | Step::Ne { .. } | Step::Let { .. } => true,
        Step::Func { name, bind: true, .. } if matches!(caps::device_fn(name), Some(DeviceFn::Names { .. })) => true,
        Step::Test { op, p, matcher, .. } => (literal_test(op).is_some() || matcher.is_some()) && !me(p),
        Step::Cat { .. } => true,
        Step::Func { name, .. } if *name == "str_concat" => true,
        Step::Func { name, args, bind: true, .. } if caps::device_fn(name) == Some(DeviceFn::RegexReplace) => args.len() == 3 && me(&args[0]) && !args[1..].iter().any(me),
        Step::Atom { neg: false, keys, binds, .. } => keys.iter().any(|(_, k)| me(k)) && keys.len() > 1 && !binds.iter().any(|&(_, s)| s == x),
        Step::Func { name, args, out, .. } if *name == "str_between" && args.len() == 3 && *out != x && args[1..].iter().any(me) => true,
        Step::Func { name, args, out, bind, .. } => text_function(name).is_some_and(|(_, nt, _)| nt > 0) && (me(&args[0]) && !args[1..].iter().any(me) || !*bind && *out == x && !args.iter().any(me)),
        _ => false,
    }
}

/// Whether `s` reads a held text in slot `out` where it is (`device::held_reader`).
fn held_reader(s: &Step, out: usize) -> bool {
    matches!(s, Step::Eq { .. } | Step::Ne { .. })
        || matches!(s, Step::Func { name, bind: true, .. } if matches!(&**name, "str_cmp" | "rr_strlen"))
        || matches!(s, Step::Test { op, .. } if literal_test(op).is_some())
        || matches!(s, Step::Test { p, matcher, .. } if matcher.is_some() && !matches!(p, Key::Slot(x) if *x == out))
        || matches!(s, Step::Func { name, bind: true, .. } if matches!(&**name, "replace_all" | "rx_replace") && arena_reader(s, out))
        || matches!(s, Step::Func { name, args, bind: true, .. } if *name == "str_between" && args.len() == 3 && arena_reader(s, out) && !matches!(args[0], Key::Slot(x) if x == out))
        || joined(s).is_some_and(|(o, ..)| o != out)
}

impl TextPlan {
    pub(super) fn new(j: &JoinRule) -> TextPlan {
        TextPlan {
            deferred: HashMap::new(),
            arena: Vec::new(),
            known: HashMap::new(),
            origin: vec![false; j.nslots],
            bound: vec![false; j.nslots],
            extra: j.nslots,
            nodes: None,
            own_texts: j.own.texts.clone(),
            own_syms: j.own.syms.clone(),
            own_sym: vec![false; j.nslots],
        }
    }

    fn is_arena(&self, x: usize) -> bool {
        self.arena.contains(&x)
    }

    /// Whether slot `x` holds a made or held text.
    pub(super) fn is_text(&self, x: usize) -> bool {
        self.is_arena(x) || self.deferred.contains_key(&x)
    }

    /// Whether slot `x` was bound by an input relation's column.
    pub(super) fn is_origin(&self, x: usize) -> bool {
        self.origin.get(x).copied().unwrap_or(false)
    }

    /// A head `cat` of slots `a` and `b`, made into slot `to` (the device's: `row_stage` of a made text, else
    /// `copy_stage` of the two).
    pub(super) fn head_cat(&self, a: usize, b: usize, to: usize) -> std::result::Result<TextPart, String> {
        let (x, y) = (self.opnd(Key::Slot(a), "a head's cat")?, self.opnd(Key::Slot(b), "a head's cat")?);
        if matches!(x, Opnd::Node(_)) || matches!(y, Opnd::Node(_)) {
            return Err("a head's cat of a held node's text".to_owned());
        }
        Ok(TextPart::Made { x, make: Make::Cat { dot: true, y }, to })
    }

    fn bind(&mut self, x: usize) {
        if x >= self.bound.len() {
            self.bound.resize(x + 1, false);
            self.origin.resize(x + 1, false);
            self.own_sym.resize(x + 1, false);
        }
        self.bound[x] = true;
    }

    /// An atom's binds: from an input relation's columns, its slots' origin (`device::compile`'s).
    pub(super) fn atom(&mut self, j: &JoinRule, st: &Step) -> std::result::Result<(), String> {
        let Step::Atom { src, neg, keys, binds, tests } = st else { return Ok(()) };
        // A made text as a key: found among the atoms (`ROW_FIND`), which no part makes, or compared as texts (a made
        // text with a made one: no part's test either).
        if keys.iter().any(|&(_, k)| matches!(k, Key::Slot(x) if self.is_text(x))) {
            return Err("an atom keyed by a made text".to_owned());
        }
        let _ = j;
        let own = match src {
            Src::Delta(r) | Src::Full(r) | Src::FullMulti(r, _) => Some(*r),
            Src::In(..) => None,
        };
        // An own column of made texts (decision 0307) is read as a text, never matched by value: as a key, compared
        // as a made text with a value (no part's test), tested, never; bound, a made text.
        if let Some(r) = own {
            let text = |c: usize| self.own_texts.contains(&(r, c));
            if keys.iter().any(|&(c, _)| text(c)) || tests.iter().any(|&(a, b)| text(a) || text(b)) {
                return Err("a made text across rounds as a key or tested (decision 0307: read only as a text)".to_owned());
            }
            for &(c, s) in binds.iter() {
                if text(c) {
                    self.arena.push(s);
                }
            }
        }
        for &(c, s) in binds.iter() {
            self.bind(s);
            if !*neg {
                self.origin[s] = own.is_none();
                self.own_sym[s] = own.is_some_and(|r| self.own_syms.contains(&(r, c))) && !self.is_arena(s);
            }
        }
        Ok(())
    }

    /// Whether atom `st` binds a column of made texts: then fused with no filter after it (the device's `unfused`).
    pub(super) fn unfused(&self, st: &Step) -> bool {
        match st {
            Step::Atom { src: Src::Delta(r) | Src::Full(r) | Src::FullMulti(r, _), binds, .. } => binds.iter().any(|&(c, _)| self.own_texts.contains(&(*r, c))),
            _ => false,
        }
    }

    /// A head column of made texts (`own_texts` of the head's relation): a name in it made a text, into slot `to`
    /// (`TEXTFN_COPY`); none where its value is a made text already.
    pub(super) fn head_text(&self, j: &JoinRule, c: usize, to: usize) -> Option<std::result::Result<TextPart, String>> {
        if !self.own_texts.contains(&(j.own.head, c)) {
            return None;
        }
        let k = match j.out[c] {
            Term::Slot(s) if !self.is_arena(s) => Key::Slot(s),
            Term::Const(v) => Key::Const(v),
            _ => return None,
        };
        Some(self.val(k, "a name into a column of made texts").map(|v| TextPart::Made { x: Opnd::Sym(v), make: Make::Copy, to }))
    }

    /// A map's binds (`device::compile`'s `let` and document binds): a made text's slot a made text, a constant
    /// known, an input column's slot's origin carried.
    pub(super) fn map(&mut self, st: &Step) -> std::result::Result<(), String> {
        let (out, src, doc) = match *st {
            Step::Let { a, b } => (a, b, false),
            Step::DocOf { out, n, bind: true } => (out, n, true),
            _ => return Ok(()),
        };
        self.bind(out);
        self.origin[out] = match (doc, src) {
            (false, Key::Slot(x)) => self.origin.get(x).copied().unwrap_or(false),
            _ => false,
        };
        if matches!(src, Key::Slot(x) if self.is_arena(x)) {
            if doc {
                return Err("a document of a made text".to_owned());
            }
            self.arena.push(out);
        }
        match (doc, src) {
            (false, Key::Const(c)) => {
                self.known.insert(out, c);
            }
            (false, Key::Slot(x)) => {
                if let Some(&c) = self.known.get(&x) {
                    self.known.insert(out, c);
                } else {
                    self.known.remove(&out);
                }
            }
            _ => {
                self.known.remove(&out);
            }
        }
        Ok(())
    }

    /// Any other part's binds (an aggregate's, a filter's).
    pub(super) fn bound_by(&mut self, j: &JoinRule, from: usize, to: usize) {
        for x in 0..j.nslots {
            if j.steps[from..=to].iter().any(|s| super::residence::binds_slot(s, x)) {
                self.bind(x);
                self.origin[x] = false;
            }
        }
    }

    /// Key `k` as a part reads it (`device::text_keys`): a constant (a slot a `let` set to one too), a made text's
    /// slot, or an input column's; an error for another slot.
    fn val(&self, k: Key, what: &str) -> std::result::Result<Val, String> {
        match k {
            Key::Const(c) => Ok(Val::Const(c)),
            Key::Slot(x) => match self.known.get(&x) {
                Some(&c) => Ok(Val::Const(c)),
                None if self.is_arena(x) || self.own_sym.get(x).copied().unwrap_or(false) || self.origin.get(x).copied().unwrap_or(false) => Ok(Val::Slot(x)),
                None => Err(format!("{what} of a slot no input relation's column bound")),
            },
        }
    }

    /// Operand `k` (`device::text_stage`'s `operand`): a held text's parts, a made text, or a symbol.
    fn opnd(&self, k: Key, what: &str) -> std::result::Result<Opnd, String> {
        Ok(match k {
            Key::Slot(s) if let Some(&(a, b, form)) = self.deferred.get(&s) => match form {
                Held::Node => Opnd::Node(self.node_val(a)?),
                Held::Dot | Held::Plain => Opnd::Cat(self.val(a, what)?, self.val(b, what)?, form == Held::Dot),
            },
            Key::Slot(s) if self.is_arena(s) => Opnd::Made(Val::Slot(s)),
            k => Opnd::Sym(self.val(k, what)?),
        })
    }

    /// A node's key (a node read is of any bound slot).
    fn node_val(&self, k: Key) -> std::result::Result<Val, String> {
        Ok(match k {
            Key::Slot(x) => self.known.get(&x).map_or(Val::Slot(x), |&c| Val::Const(c)),
            Key::Const(c) => Val::Const(c),
        })
    }

    /// A `TEXTOP` part of test `op` (with its set's `split` and bound pattern's `host`), pattern `x` and subject `y`
    /// (`device::textop`, named as `spec` names it): a made `x` a `TextIs` of the made text just before (`last`).
    fn textop(&self, op: u32, want: bool, split: bool, host: bool, x: Key, y: Key, last: Option<&TextPart>) -> std::result::Result<TextPart, String> {
        let (xo, yo) = (self.opnd(x, "a text test")?, self.opnd(y, "a text test")?);
        match (xo, yo) {
            (Opnd::Made(Val::Slot(m)), Opnd::Sym(yv)) if !split => match last {
                Some(TextPart::Made { to, .. }) if *to == m => Ok(TextPart::Is { src: m, range: m, y: yv, op, keep: want, made: true }),
                Some(TextPart::Sub { from, to, .. }) if *to == m => Ok(TextPart::Is { src: *from, range: m, y: yv, op, keep: want, made: false }),
                _ => Err("a text test of no made text before it".to_owned()),
            },
            (Opnd::Made(_), _) => Err("a text test of a made pattern".to_owned()),
            _ => Ok(TextPart::Op { x: xo, y: yo, op, keep: want, split, host }),
        }
    }

    /// The parts of text step `i` (`None`: not a text step, its part another's), each pushed to `out`.
    #[allow(clippy::too_many_lines, reason = "the device's text stages, step by step, as its compile makes them")]
    pub(super) fn step(&mut self, j: &JoinRule, i: usize, prev: Option<TextPart>, out: &mut Vec<TextPart>) -> Option<std::result::Result<(), String>> {
        let st = &j.steps[i];
        let later = |x: usize| j.steps[i + 1..].iter().filter(move |s| mentions(s, x));
        let in_head = |x: usize| j.out.iter().any(|t| matches!(*t, Term::Slot(s) if s == x));
        let in_head_cat = |x: usize| j.out.iter().any(|t| matches!(*t, Term::Cat(a, b) if a == x || b == x));
        let probe = j.probes.get(i).copied().unwrap_or(0);
        let r = (|| -> std::result::Result<(), String> {
            match st {
                Step::Unused { .. } => out.push(TextPart::Pass),
                Step::Test { op, s, p, want, .. } if literal_test(op).is_some() && (matches!(p, Key::Slot(_)) || [s, p].iter().any(|k| matches!(k, Key::Slot(x) if self.is_text(*x)))) => {
                    let lit = literal_test(op).expect("a literal test");
                    out.push(self.textop(lit, *want, true, matches!(p, Key::Slot(_)), *p, *s, out.last().or(prev.as_ref()))?);
                }
                Step::Test { s: Key::Slot(x), matcher, want, .. } if self.is_text(*x) => {
                    if matcher.is_none() {
                        return Err("a text test of a pattern not a constant".to_owned());
                    }
                    let xo = self.opnd(Key::Slot(*x), "a text test")?;
                    if matches!(xo, Opnd::Node(_)) {
                        return Err("a text test of a held node's text".to_owned());
                    }
                    out.push(TextPart::Test { x: xo, want: *want, verdict: false, by: TestBy::Step(i) });
                }
                Step::Test { s, matcher, want, .. } => {
                    if matcher.is_none() {
                        return Err("a text test of a pattern not a constant".to_owned());
                    }
                    let Key::Slot(x) = *s else { return Err("a text test of a constant".to_owned()) };
                    if !self.origin.get(x).copied().unwrap_or(false) {
                        return Err("a text test of a slot no input relation's column bound".to_owned());
                    }
                    out.push(TextPart::Test { x: Opnd::Sym(Val::Slot(x)), want: *want, verdict: true, by: TestBy::Step(i) });
                }
                _ if joined(st).is_some() => {
                    let (o, a, b, bind, form) = joined(st).expect("a joined text");
                    let made = [a, b].iter().any(|k| matches!(k, Key::Slot(s) if self.is_text(*s)));
                    let finds = bind && probe & PROBE_OUT != 0;
                    // A later atom keyed by it: its slot holds its atom as the walk's (`value_of`: made, or found where
                    // only probed, the row none without one), a symbol every later reader reads; not the arena's text.
                    let keyed = later(o).any(|s| matches!(s, Step::Atom { neg: false, keys, .. } if keys.iter().any(|(_, k)| matches!(k, Key::Slot(x) if *x == o))));
                    let dot = form == Held::Dot;
                    let cat = |me: &Self, to: usize| -> std::result::Result<TextPart, String> {
                        // `row_stage` of the two: X's kind, Y's (each a symbol, a held cat's or a made text).
                        let (x, y) = (me.opnd(a, "cat")?, me.opnd(b, "cat")?);
                        if matches!(x, Opnd::Node(_)) || matches!(y, Opnd::Node(_)) {
                            return Err("a cat of a held node's text".to_owned());
                        }
                        Ok(TextPart::Made { x, make: Make::Cat { dot, y }, to })
                    };
                    if made && !bind {
                        let tmp = self.extra;
                        self.extra += 1;
                        let m = cat(self, tmp)?;
                        out.push(m);
                        self.bind(tmp);
                        self.arena.push(tmp);
                        out.push(self.textop(TEXT_EQ, true, false, false, Key::Slot(tmp), Key::Slot(o), out.last().or(prev.as_ref()))?);
                    } else if made {
                        if let Some(s) = later(o).find(|s| !arena_reader(s, o) && !matches!(s, Step::Atom { neg: false, .. })) {
                            return Err(format!("a cat's text read by {}", shape_token(s)));
                        }
                        if finds && !keyed {
                            return Err("a cat's atom found".to_owned());
                        }
                        out.push(cat(self, o)?);
                        self.bind(o);
                        if !keyed {
                            self.arena.push(o);
                        }
                    } else if bind && !in_head(o) && !in_head_cat(o) && later(o).all(|s| held_reader(s, o)) {
                        self.deferred.insert(o, (a, b, form));
                        out.push(TextPart::Pass);
                    } else if bind {
                        if let Some(s) = later(o).find(|s| !arena_reader(s, o) && !matches!(s, Step::Atom { neg: false, .. })) {
                            return Err(format!("a cat's text read by {}", shape_token(s)));
                        }
                        if finds && !keyed {
                            return Err("a cat's atom found".to_owned());
                        }
                        out.push(TextPart::Made { x: Opnd::Cat(self.val(a, "cat")?, self.val(b, "cat")?, dot), make: Make::Copy, to: o });
                        self.bind(o);
                        if !keyed {
                            self.arena.push(o);
                        }
                    } else {
                        let x = Opnd::Cat(self.val(a, "a text test")?, self.val(b, "a text test")?, dot);
                        let y = self.opnd(Key::Slot(o), "a text test")?;
                        if matches!(y, Opnd::Made(_)) {
                            return Err("a cat compared with a made text".to_owned());
                        }
                        out.push(TextPart::Op { x, y, op: TEXT_EQ, keep: true, split: false, host: false });
                    }
                }
                Step::Eq { a, b } | Step::Ne { a, b } if [a, b].iter().any(|k| matches!(k, Key::Slot(s) if self.is_text(*s))) => {
                    out.push(self.textop(TEXT_EQ, matches!(st, Step::Eq { .. }), false, false, *a, *b, out.last().or(prev.as_ref()))?);
                }
                Step::Func { name, args, out: o, bind: true, .. } if matches!(caps::device_fn(name), Some(DeviceFn::Names { .. })) => {
                    let Some(DeviceFn::Names { f, .. }) = caps::device_fn(name) else { unreachable!("a function of names") };
                    let f = match f {
                        caps::Names::Cmp => 0,
                        caps::Names::Len => NAMES_LEN,
                        caps::Names::Instr => 2,
                    };
                    let y = args.get(1).copied().unwrap_or(args[0]);
                    let (xo, yo) = (self.opnd(args[0], "a function of names")?, self.opnd(y, "a function of names")?);
                    out.push(match (f, xo) {
                        (NAMES_LEN, Opnd::Sym(Val::Slot(from))) => TextPart::Len { from, to: *o },
                        (NAMES_LEN, _) => return Err("the length of a made text".to_owned()),
                        _ => TextPart::Cmp { f, x: xo, y: yo, to: *o },
                    });
                    self.bind(*o);
                }
                Step::Func { name, args, out: o, bind: true, .. } if matches!(&**name, "replace_all" | "rx_replace") && args.len() == 3 && matches!(args[0], Key::Slot(_)) => {
                    let konst = |k: Key| match k {
                        Key::Const(c) => Some(c),
                        Key::Slot(x) => self.known.get(&x).copied(),
                    };
                    if konst(args[1]).is_none() || konst(args[2]).is_none() {
                        return Err(format!("the function {name} of a regex or replacement not a constant"));
                    }
                    if let Some(s) = later(*o).find(|s| !arena_reader(s, *o)) {
                        return Err(format!("the function {name}'s text read by {}", shape_token(s)));
                    }
                    let x = self.opnd(args[0], "a replacement")?;
                    if matches!(x, Opnd::Node(_)) {
                        return Err("a replacement in a held node's text".to_owned());
                    }
                    let k = |k: Key| Opnd::Sym(Val::Const(konst(k).expect("a constant")));
                    out.push(TextPart::Made { x, make: func(i, &[k(args[1]), k(args[2])], &[]), to: *o });
                    self.bind(*o);
                    self.arena.push(*o);
                }
                Step::Func { name, .. } if matches!(&**name, "replace_all" | "rx_replace") => return Err(format!("the function {name} of a constant text")),
                Step::Func { name, args, out: o, bind, texts, .. } if *name == "rr_node_text_any" => {
                    let (Some(h), [Key::Slot(n)]) = (texts.as_ref(), &args[..]) else { return Err(format!("the function {name} of no node slot, or no node reads bound")) };
                    let n = *n;
                    if !self.bound.get(n).copied().unwrap_or(false) || self.is_text(n) {
                        return Err(format!("the function {name} of a slot no node is bound in"));
                    }
                    let h: &NodeTexts = j.bound(h);
                    // SAFETY: a binding of `j`'s, which outlives its plan's making.
                    if self.nodes.is_some_and(|b| !same_nodes(unsafe { &*b }, h)) {
                        return Err(format!("the function {name} through two bindings of the long-text nodes"));
                    }
                    self.nodes = Some(h);
                    let finds = *bind && probe & PROBE_OUT != 0;
                    let reads_held = |s: &Step| {
                        held_reader(s, *o)
                            || matches!(s, Step::Func { name, args, bind: true, .. } if text_function(name).is_some_and(|(_, nt, _)| nt > 0) && matches!(args.first(), Some(Key::Slot(x)) if x == o) && !args[1..].iter().any(|a| matches!(a, Key::Slot(x) if x == o)))
                    };
                    if !*bind {
                        let y = self.opnd(Key::Slot(*o), "a text test")?;
                        if matches!(y, Opnd::Made(_)) {
                            return Err("a node's text compared with a made text".to_owned());
                        }
                        out.push(TextPart::Op { x: Opnd::Node(self.node_val(Key::Slot(n))?), y, op: TEXT_EQ, keep: true, split: false, host: false });
                    } else if !in_head(*o) && !in_head_cat(*o) && !finds && later(*o).all(reads_held) {
                        self.deferred.insert(*o, (Key::Slot(n), Key::Slot(n), Held::Node));
                        out.push(TextPart::Pass);
                    } else {
                        if let Some(s) = later(*o).find(|s| !arena_reader(s, *o) && !matches!(s, Step::Atom { .. })) {
                            return Err(format!("the function {name}'s text read by {}", shape_token(s)));
                        }
                        if finds {
                            return Err("a node's text's atom found".to_owned());
                        }
                        out.push(TextPart::Node { from: n, to: *o });
                        self.bind(*o);
                        self.arena.push(*o);
                    }
                }
                Step::Func { name, args, out: o, bind, kinds, .. } if text_function(name).is_some() => {
                    let (f, nt, nn) = text_function(name).expect("a text function");
                    if args.len() != nt + nn {
                        return Err(format!("the function {name} of {} arguments", args.len()));
                    }
                    let finds = *bind && probe & PROBE_OUT != 0;
                    if finds {
                        return Err(format!("the function {name}'s atom found"));
                    }
                    let target = if *bind {
                        if let Some(s) = later(*o).find(|s| !arena_reader(s, *o) && !matches!(s, Step::Atom { .. })) {
                            return Err(format!("the function {name}'s text read by {}", shape_token(s)));
                        }
                        *o
                    } else {
                        self.extra += 1;
                        self.extra - 1
                    };
                    let mut ops = Vec::with_capacity(nt);
                    for (t, &a) in args[..nt].iter().enumerate() {
                        let op = self.opnd(a, &format!("the function {name}"))?;
                        if matches!(op, Opnd::Node(_)) {
                            return Err(format!("the function {name} of a held node's text"));
                        }
                        if t > 0 && f != 12 && !matches!(op, Opnd::Sym(_)) {
                            return Err(format!("the function {name}'s pattern or replacement made by the rule"));
                        }
                        ops.push(op);
                    }
                    let mut nums = Vec::with_capacity(nn);
                    for &a in &args[nt..] {
                        match a {
                            Key::Slot(x) if self.is_text(x) => return Err(format!("the function {name} of a text where a number is")),
                            Key::Slot(x) => nums.push(self.known.get(&x).map_or(Val::Slot(x), |&c| Val::Const(c))),
                            Key::Const(c) => nums.push(Val::Const(c)),
                        }
                    }
                    // Named as `spec` names its record: a substring of a symbol (`SubText`, read by the test after
                    // it alone), a made text of `to_string`, `sql_replace`, `zero_pad` or `str_between` (`made_text`);
                    // any other function's record no part of a class.
                    let _ = kinds;
                    let x = ops.first().copied().unwrap_or(Opnd::Sym(Val::Const(0)));
                    match (f, x) {
                        (3 | 4 | 7, Opnd::Sym(Val::Slot(from))) => {
                            let n = |k: usize| nums.get(k).copied().unwrap_or(Val::Const(0));
                            if *bind && (in_head(*o) || in_head_cat(*o)) {
                                return Err(format!("the function {name}'s substring in the head"));
                            }
                            out.push(TextPart::Sub { f, from, n0: n(0), n1: n(1), to: target });
                        }
                        (5 | 6 | 11 | 12, _) => out.push(TextPart::Made { x, make: func(i, &ops[ops.len().min(1)..], &nums), to: target }),
                        _ => return Err(format!("the function {name}: no part")),
                    }
                    self.bind(target);
                    self.arena.push(target);
                    if !*bind {
                        out.push(self.textop(TEXT_EQ, true, false, false, Key::Slot(target), Key::Slot(*o), out.last().or(prev.as_ref()))?);
                    }
                }
                _ => return Ok(()),
            }
            Ok(())
        })();
        let text = matches!(st, Step::Unused { .. } | Step::Test { .. } | Step::Func { .. } | Step::Cat { .. })
            || matches!(st, Step::Eq { a, b } | Step::Ne { a, b } if [a, b].iter().any(|k| matches!(k, Key::Slot(s) if self.is_text(*s))))
            || r.is_err();
        // A function not of texts (arithmetic) is the caller's to refuse.
        if let Step::Func { name, .. } = st
            && caps::device_fn(name).is_none_or(|f| matches!(f, DeviceFn::Arith(_)))
            && !matches!(&**name, "str_concat" | "replace_all" | "rx_replace")
        {
            return None;
        }
        text.then_some(r)
    }
}

/// A made text of the walk's function at step `i` (`Make::Func`), its X then `ops`, its numbers `nums`.
fn func(i: usize, ops: &[Opnd], nums: &[Val]) -> Make {
    let mut texts = [Opnd::Sym(Val::Const(0)); 2];
    for (t, o) in texts.iter_mut().zip(ops) {
        *t = *o;
    }
    let mut n = [Val::Const(0); 2];
    for (t, v) in n.iter_mut().zip(nums) {
        *t = *v;
    }
    Make::Func { f: i as u16, texts, nt: ops.len() as u8, nums: n, nn: nums.len() as u8 }
}

/// The walk's texts, as a class's text parts read and make them (`TextSite`): its symbols through its interner, the
/// texts made only to be read as texts in its scratch (`TEXT_OUT`'s, one value a content), its nodes' texts through
/// the rule's binding of the long-text nodes; a made text given the value the walk gives it (`text_value`, by its
/// slot's step's probe flags).
pub(super) struct WalkTexts<'a> {
    j: &'a JoinRule,
    /// The walk's interner, borrowed for the class's call (the sink's too): read and written only within a part's
    /// row, never across a call of the parts after it.
    pub(super) syms: *mut Interner,
    scratch: RefCell<Scratch>,
    /// The node source the rule's nodes' texts are read through.
    nodes: Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Source>>,
    /// Each slot's maker's probe flags (`JoinRule::probes`): a slot past the rule's is read only as text.
    flags: [u8; rerail_join_classes::class::SLOTS],
    /// Buffers a symbol's text is read into (out of the arena's lock), reused.
    bufs: RefCell<Vec<Vec<u8>>>,
}

/// A walk's scratch texts: each held once, by its text.
#[derive(Default)]
struct Scratch {
    texts: Vec<Box<str>>,
    by: HashMap<Box<str>, u32>,
}

impl<'a> WalkTexts<'a> {
    /// `j`'s texts through interner `syms`, its nodes' texts through `nodes`; `interned`, slots made for the head (its
    /// `cat`s), interned as the head's are.
    pub(super) fn new(j: &'a JoinRule, syms: *mut Interner, nodes: Option<&NodeTexts>, interned: &[usize]) -> WalkTexts<'a> {
        let mut flags = [TEXT_OUT; rerail_join_classes::class::SLOTS];
        for &x in interned {
            if x < flags.len() {
                flags[x] = 0;
            }
        }
        for (i, st) in j.steps.iter().enumerate() {
            let out = match st {
                Step::Func { out, .. } | Step::Cat { out, .. } => *out,
                _ => continue,
            };
            if out < flags.len() {
                flags[out] = j.probes.get(i).copied().unwrap_or(0);
            }
        }
        let nodes = nodes.and_then(|n| match n {
            NodeTexts::Held(s) => Some(Arc::clone(s)),
            NodeTexts::At(at) => at.upgrade().and_then(|d| crate::code_rule_dsl::facts::vtab::bound_source_in(&d, crate::code_rule_dsl::facts::vtab::syntax::LONG_TEXT_NODES)),
        });
        WalkTexts { j, syms, scratch: RefCell::default(), nodes, flags, bufs: RefCell::default() }
    }

    fn syms(&self) -> &Interner {
        // SAFETY: the interner `run_class` borrowed for the call; no part holds a borrow of it across another's.
        unsafe { &*self.syms }
    }

    /// `f` of value `v`'s text: a scratch text's, else a symbol's (read into a buffer, out of the arena's lock).
    fn text<R>(&self, v: i64, f: impl FnOnce(Option<&[u8]>) -> R) -> R {
        let mut buf = self.bufs.borrow_mut().pop().unwrap_or_default();
        buf.clear();
        match v.checked_sub(SCRATCH).filter(|&at| at >= 0 && v < 0) {
            Some(at) => {
                let s = self.scratch.borrow();
                buf.extend_from_slice(s.texts.get(at as usize).map_or(&b""[..], |t| t.as_bytes()));
            }
            None => self.syms().with_name(v, |t| buf.extend_from_slice(t.as_bytes())),
        }
        let r = f(Some(&buf));
        self.bufs.borrow_mut().push(buf);
        r
    }

    /// The value text `t`, made into slot `to`, takes (`text_value`, by its maker's probe flags): held as text (the
    /// scratch), none, looked up (none: no row), or interned.
    fn value_of(&self, to: usize, t: &str) -> Option<i64> {
        let probe = self.flags.get(to).copied().unwrap_or(TEXT_OUT);
        let bind = self.j.steps.iter().any(|s| matches!(*s, Step::Func { out, bind: true, .. } | Step::Cat { out, bind: true, .. } if out == to)) || to >= self.j.nslots;
        if probe & TEXT_OUT != 0 {
            let mut s = self.scratch.borrow_mut();
            if let Some(&at) = s.by.get(t) {
                return Some(SCRATCH + i64::from(at));
            }
            let at = s.texts.len() as u32;
            s.texts.push(t.into());
            s.by.insert(t.into(), at);
            return Some(SCRATCH + i64::from(at));
        }
        // SAFETY: as `syms`'s; no other borrow of the interner is live.
        let syms = unsafe { &mut *self.syms };
        let v = if probe & UNREAD_OUT != 0 {
            0
        } else if probe & PROBE_OUT != 0 && !bind {
            syms.held(t).unwrap_or(-1)
        } else if probe & PROBE_OUT != 0 {
            syms.before_walk(syms.held(t)).unwrap_or(-1)
        } else {
            syms.id(t)
        };
        (v != -1 || probe & PROBE_OUT == 0).then_some(v)
    }

    fn node_read<R>(&self, n: i64, f: impl FnOnce(Option<&str>) -> R) -> R {
        use crate::code_rule_dsl::facts::vtab::NodeRead;
        use rusqlite::types::Value;
        match self.nodes.as_deref().and_then(|s| s.node_read_ref("rr_node_text_any", n, &[])) {
            Some(NodeRead::Text(t)) => f(Some(t)),
            Some(NodeRead::Value(Value::Text(t))) => f(Some(&t)),
            _ => f(None),
        }
    }
}

impl TextSite for &WalkTexts<'_> {
    fn sym<R>(&self, v: i64, f: impl FnOnce(Option<&[u8]>) -> R) -> R {
        self.text(v, f)
    }

    fn sym_lying(&self, _v: i64) -> Option<(*const u8, usize)> {
        None
    }

    fn made<R>(&self, v: i64, f: impl FnOnce(Option<&[u8]>) -> R) -> R {
        self.text(v, f)
    }

    fn node<R>(&self, n: i64, f: impl FnOnce(Option<&[u8]>) -> R) -> R {
        self.node_read(n, |t| f(t.map(str::as_bytes)))
    }

    fn make(&self, to: usize, b: &[u8]) -> Option<i64> {
        match std::str::from_utf8(b) {
            Ok(t) => self.value_of(to, t),
            Err(_) => self.value_of(to, &String::from_utf8_lossy(b)),
        }
    }

    /// As the walk's `rr_node_text_any` gives it: its atom where the node source holds one (made where interning would
    /// make it), else its text's value (`text_value`).
    fn node_value(&self, to: usize, n: i64) -> Option<i64> {
        let probe = self.flags.get(to).copied().unwrap_or(0);
        if probe & (TEXT_OUT | UNREAD_OUT) == 0 {
            let make = probe & PROBE_OUT == 0;
            let syms = self.syms();
            let existing = |s: &str| syms.held(s).filter(|&v| make || u32::try_from(v).is_ok());
            let table = (Arc::as_ptr(&syms.atoms).cast::<()>(), syms.atoms.database());
            if let Some(a) = self.nodes.as_deref().and_then(|s| s.node_atom("rr_node_text_any", n, make, &existing, table)) {
                kinds::count_term_atom_for_tests();
                return Some(a);
            }
        }
        use crate::code_rule_dsl::facts::vtab::NodeRead;
        use rusqlite::types::Value;
        match self.nodes.as_deref().and_then(|s| s.node_read_ref("rr_node_text_any", n, &[])) {
            Some(NodeRead::Text(t)) => self.value_of(to, t),
            Some(NodeRead::Value(Value::Text(t))) => self.value_of(to, &t),
            Some(NodeRead::Value(Value::Integer(v))) => Some(v),
            _ => None,
        }
    }

    /// The walk's function of step `f` (`strings::functions::eval`), of the texts and numbers given.
    fn apply(&self, f: u16, texts: &[&[u8]], nums: &[i64], out: &mut Vec<u8>) -> bool {
        use crate::code_rule_dsl::logic::strings::functions::eval;
        use rusqlite::types::Value;
        use crate::code_rule_dsl::logic::strings::functions::Kind;
        let Some(Step::Func { name, kinds, .. }) = self.j.steps.get(usize::from(f)) else { return false };
        // Its texts as the walk passes them, its arguments of texts in order: a function of none (`to_string`,
        // `zero_pad`) is passed no X.
        let nt = kinds.iter().filter(|k| matches!(k, Kind::Text)).count().min(texts.len());
        let texts = &texts[texts.len() - nt..];
        let mut strs = [""; 3];
        for (s, t) in strs.iter_mut().zip(texts) {
            *s = std::str::from_utf8(t).unwrap_or("");
        }
        match eval(name, &strs[..texts.len()], nums) {
            Value::Text(t) => {
                out.extend_from_slice(t.as_bytes());
                true
            }
            _ => false,
        }
    }
}

/// A matcher a text test's part tests by: its step's (the rule's), or a text-test relation's view's.
pub(super) enum Of<'a> {
    Ref(&'a crate::code_rule_dsl::logic::strings::Matcher),
    Own(Arc<crate::code_rule_dsl::logic::strings::Matcher>),
}

/// The walk's text test (`TextTester`): a matcher, its verdicts of symbols kept in the store's rolling cache where
/// its step keeps them (decision 0478 step 2d), as the walk's `Step::Test`.
pub(super) struct WalkTest<'a> {
    pub(super) m: Of<'a>,
    pub(super) kept: Option<(&'a crate::content_store::atoms::Kept, u32)>,
}

impl TextTester for WalkTest<'_> {
    fn accepts(&self, x: &[u8]) -> bool {
        let m = match &self.m {
            Of::Ref(m) => *m,
            Of::Own(m) => &**m,
        };
        m.is_match(std::str::from_utf8(x).unwrap_or(""))
    }

    fn kept(&self, sym: i64) -> Option<bool> {
        let (k, t) = self.kept?;
        match k.get(t, u32::try_from(sym).ok()?) {
            crate::content_store::atoms::PASSES => Some(true),
            crate::content_store::atoms::FAILS => Some(false),
            _ => None,
        }
    }

    fn keep(&self, sym: i64, passes: bool) {
        if let (Some((k, t)), Ok(sym)) = (self.kept, u32::try_from(sym)) {
            k.put(t, sym, passes);
        }
    }
}

/// A value as a part reads it: a slot `bound` presets as its value.
fn at(v: Val, bound: &[(usize, i64)]) -> Val {
    match v {
        Val::Slot(x) => bound.iter().find(|b| b.0 == x).map_or(v, |b| Val::Const(b.1)),
        v => v,
    }
}

fn opnd_at(o: Opnd, bound: &[(usize, i64)]) -> Opnd {
    match o {
        Opnd::Sym(v) => Opnd::Sym(at(v, bound)),
        Opnd::Cat(a, b, d) => Opnd::Cat(at(a, bound), at(b, bound), d),
        Opnd::Made(v) => Opnd::Made(at(v, bound)),
        Opnd::Node(v) => Opnd::Node(at(v, bound)),
    }
}

impl TextPart {
    /// The slots it reads by place (not as a part's value, `Val`): a preset one of them is read where the walk runs
    /// it.
    pub(super) fn placed(&self) -> [Option<usize>; 2] {
        match *self {
            TextPart::Node { from, .. } | TextPart::Len { from, .. } | TextPart::Sub { from, .. } => [Some(from), None],
            TextPart::Is { src, range, .. } => [Some(src), Some(range)],
            _ => [None, None],
        }
    }

    /// Its part at the walk's site, reading `texts`, a slot `bound` presets as its value.
    pub(super) fn part<'r>(&self, j: &'r JoinRule, texts: &'r WalkTexts<'r>, bound: &[(usize, i64)]) -> rerail_join_classes::class::Part<'r, SetfixSite> {
        use rerail_join_classes::class::Part;
        use rerail_join_classes::parts::TextLenSetup;
        use rerail_join_classes::text::{MadeTextSetup, SubTextSetup, TextCmpSetup, TextIsSetup, TextOpSetup, TextTestSetup};
        use rerail_join_classes::view::NodeTextSetup;
        let o = |x: Opnd| opnd_at(x, bound);
        match *self {
            TextPart::Pass => Part::Pass,
            TextPart::Node { from, to } => Part::NodeText(NodeTextSetup::new(texts, from, to)),
            TextPart::Made { x, make, to } => {
                let make = match make {
                    Make::Cat { dot, y } => Make::Cat { dot, y: o(y) },
                    Make::Between { y, z } => Make::Between { y: o(y), z: o(z) },
                    Make::LitReplace { y, z } => Make::LitReplace { y: o(y), z: o(z) },
                    Make::Replace { g, y } => Make::Replace { g, y: o(y) },
                    Make::Digits { n, width } => Make::Digits { n: at(n, bound), width: width.map(|w| at(w, bound)) },
                    Make::Func { f, texts, nt, nums, nn } => Make::Func { f, texts: texts.map(o), nt, nums: nums.map(|v| at(v, bound)), nn },
                    Make::Copy => Make::Copy,
                };
                Part::MadeText(MadeTextSetup::new(texts, o(x), make, to))
            }
            TextPart::Sub { f, from, n0, n1, to } => Part::SubText(SubTextSetup { texts, f, from, n0: at(n0, bound), n1: at(n1, bound), to, unheld: Default::default() }),
            TextPart::Is { src, range, y, op, keep, made } => {
                let t = TextIsSetup::new(texts, src, range, at(y, bound), op, keep);
                Part::TextIs(if made { t.of_made() } else { t })
            }
            TextPart::Op { x, y, op, keep, split, host } => Part::TextOp(TextOpSetup { texts, x: o(x), y: o(y), op, keep, split, host, unheld: Default::default() }),
            TextPart::Test { x, want, verdict, by } => {
                // SAFETY: the interner `run_class` borrowed for the call (`WalkTexts::syms`).
                let kept = unsafe { (*texts.syms).atoms.kept() };
                let (m, test) = match by {
                    TestBy::Step(i) => {
                        let Step::Test { matcher, test, .. } = &j.steps[i] else { unreachable!("a text test (`TextPlan::step`)") };
                        let m: &crate::code_rule_dsl::logic::strings::Matcher = j.bound(matcher.as_ref().expect("a text test's matcher (`TextPlan::step`)"));
                        (Of::Ref(m), *test)
                    }
                    TestBy::Rel(i) => {
                        let Step::Atom { src: Src::In(rel, _), .. } = &j.steps[i] else { unreachable!("a text test's relation") };
                        let m = j.bound(rel).view.as_ref().and_then(|v| v.src.text_matcher()).expect("a text test's matcher");
                        let test = crate::code_rule_dsl::text::table::test_id(m.plans());
                        (Of::Own(m), test)
                    }
                };
                let test = WalkTest { m, kept: test.map(|t| (kept, t)) };
                Part::TextTest(TextTestSetup { texts, test, x: o(x), want, verdict, kept: None, unheld: Default::default() })
            }
            TextPart::Cmp { f, x, y, to } => Part::TextCmp(TextCmpSetup { texts, f, x: o(x), y: o(y), to, unheld: Default::default() }),
            TextPart::Len { from, to } => Part::TextLen(TextLenSetup { texts, from, to, unheld: Default::default() }),
        }
    }
}
