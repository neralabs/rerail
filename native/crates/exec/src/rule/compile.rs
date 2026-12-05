//! A join's spec compiled into its plain steps (the Class Executor plan, S4b3): each item of the planner's spec, in
//! order, a step (or none: an item dropped), its slots bound as the items bind them; its head; the component
//! relations' key sets; each step's plan step. What it reads of the run goes through `SpecFacts`: the symbols
//! (interned in item order), the held relations, the functions and text tests, and each input step's input, which
//! the facts bind where its item is (reading an input interns its texts) and whose index's column order its keys take.
//! Setfix builds its steps from these, each input, index, matcher and node read bound by step (setfix's `join_rule_whole`).

use std::collections::HashMap;

use crate::spec::{ArchivedArg as Arg, ArchivedExtreme, ArchivedHeadTok, ArchivedJoinItem as JoinItem, ArchivedJoinSpec, ArchivedSource as Source, ArchivedTok as Tok};

use super::{Key, Of, ScalarKind, Src, Step, Term};

/// What a spec's compile reads of the run.
pub trait SpecFacts {
    /// Why an input could not be read (`input`).
    type Error;
    /// The symbol of text `x`, interned.
    fn id(&mut self, x: &str) -> i64;
    /// The text of symbol `c`.
    fn name(&self, c: i64) -> String;
    /// The symbol of a set test's patterns (`patterns`, their texts), as one text, interned.
    fn set_id(&mut self, patterns: &[String]) -> i64;
    /// Whether lower stratum's native relation `table` is held, with no rows.
    fn held_empty(&self, table: &str) -> bool;
    /// Function `name`'s argument kinds, where it is one.
    fn signature(&self, name: &str) -> Option<Vec<Of>>;
    /// Whether `op` is a text test.
    fn test_op(&self, op: &str) -> bool;
    /// Whether function `name` reads a node through the run's long-text nodes.
    fn node_read(&self, name: &str) -> bool;
    /// Function `name`'s text kept by its constants (a device's text function), where it has one: the id it is
    /// kept by, given at its first ask.
    fn kept(&self, name: &str, args: &[Key]) -> Option<u32>;
    /// Step `at`'s input, its item's `src` read by the key columns `cols`, bound with its index: the index's columns,
    /// in the order its probe reads a key.
    fn input(&mut self, at: usize, src: &Source, cols: &[usize]) -> Result<Vec<usize>, Self::Error>;
}

/// Why a spec has no steps: its own (a message, as the walk's refusal), or an input that could not be read.
pub enum Refused<E> {
    Spec(String),
    Input(E),
}

/// A spec's plain steps (`compile`).
#[derive(Clone)]
pub struct Compiled {
    pub steps: Vec<Step>,
    pub out: Vec<Term>,
    pub nslots: usize,
    /// Each key set a component relation is probed by (`Rel::want`): its relation and columns.
    pub multi: Vec<(usize, Vec<usize>)>,
    /// Each step's plan step, and how many the plan has.
    pub from: Vec<usize>,
    pub plan_steps: usize,
    /// The items left out: an anti-join of a relation held empty, and `skip`.
    pub dropped: Vec<usize>,
    /// Each set test's patterns, by step (a test of a constant's reads them from its text).
    pub sets: Vec<(usize, Vec<String>)>,
}

fn tok(t: &Tok, f: &mut impl SpecFacts) -> Option<Key> {
    match t {
        Tok::Wild => None,
        Tok::Int(i) => Some(Key::Const(*i)),
        Tok::Sym(x) => Some(Key::Const(f.id(x.as_str()))),
        Tok::Slot(s) => Some(Key::Slot(*s as usize)),
    }
}

fn grow(b: &mut Vec<bool>, s: usize) {
    if b.len() <= s {
        b.resize(s + 1, false)
    }
}

fn is_bound(b: &[bool], k: Key) -> bool {
    match k {
        Key::Slot(s) => b.get(s).copied().unwrap_or(false),
        Key::Const(_) => true,
    }
}

/// An aggregate's value goes into its out slot: bound there (true), or tested where an earlier step bound it.
fn out_slot<F: SpecFacts>(o: &Tok, what: &str, bound: &mut Vec<bool>, f: &mut F) -> Result<(usize, bool), Refused<F::Error>> {
    let Some(Key::Slot(o)) = tok(o, f) else { return Err(Refused::Spec(format!("bad {what}"))) };
    let bind = !bound.get(o).copied().unwrap_or(false);
    grow(bound, o);
    bound[o] = true;
    Ok((o, bind))
}

/// A step's keys in its index's column order (`ix`): a probe reads its key in that order. An input's index is kept by
/// its set of key columns, in the column order of the join that asked for it first: in the step's own order, a second
/// join on the same columns looked a node up in a constant's chain and found nothing (t50 step 1: `rf_ref` by
/// `[0, 1, 2, 3]` through an index made for `[1, 0, 2, 3]`, a handoff's replacement that derived none of its 295 rows).
pub fn in_index_order(ix: &[usize], keys: &mut [(usize, Key)]) {
    if ix.len() == keys.len() && ix.iter().zip(keys.iter()).any(|(&c, &(k, _))| c != k) {
        keys.sort_by_key(|&(c, _)| ix.iter().position(|&x| x == c).unwrap_or(usize::MAX));
    }
}

fn refused<E>(m: impl Into<String>) -> Refused<E> {
    Refused::Spec(m.into())
}

/// `spec`'s steps, its slots `pre` bound before its first step (a recheck's head, decision 0364 stage 3), `skip` an
/// item read as if it were not in the spec (a maintain-mode driver's delta atom, its slots bound before the first
/// step).
pub fn compile<F: SpecFacts>(spec: &ArchivedJoinSpec, f: &mut F, pre: &[usize], skip: Option<usize>) -> Result<Compiled, Refused<F::Error>> {
    let mut bound: Vec<bool> = Vec::new();
    for &s in pre {
        grow(&mut bound, s);
        bound[s] = true;
    }
    let mut steps = Vec::new();
    let mut out = Vec::new();
    let mut multi = Vec::new();
    let mut sets = Vec::new();
    // The items whose steps are left out: an anti-join with a relation held empty passes every row (a narrow copy
    // read in place reads `!rr_gone_<x>`, empty for most copies: 286 such steps read 2 M rows, 145 ms, on leg-083).
    let mut dropped: Vec<usize> = Vec::new();
    for (at, item) in spec.items.iter().enumerate() {
        if Some(at) == skip {
            dropped.push(at);
            continue;
        }
        if let JoinItem::Atom { neg: true, src: Source::Native(table), .. } = item
            && f.held_empty(table.as_str())
        {
            dropped.push(at);
            continue;
        }
        match item {
            JoinItem::Atom { src, args: atoks, .. } | JoinItem::Count { src, args: atoks, .. } | JoinItem::Extreme { src, args: atoks, .. } | JoinItem::StrJoin { src, args: atoks, .. } => {
                let neg = matches!(item, JoinItem::Atom { neg: true, .. });
                let extreme = matches!(item, JoinItem::Extreme { .. });
                // A strjoin counts its rows as a count does, then joins its value column's.
                let count = matches!(item, JoinItem::Count { .. } | JoinItem::StrJoin { .. });
                let (mut keys, mut binds, mut tests) = (Vec::new(), Vec::new(), Vec::new());
                let mut locals: HashMap<&str, usize> = HashMap::default();
                for (col, t) in atoks.iter().enumerate() {
                    let t = match t {
                        Arg::Local(local) if count || extreme => {
                            if let Some(previous) = locals.insert(local.as_str(), col) {
                                tests.push((col, previous));
                            }
                            continue;
                        }
                        Arg::Local(local) => return Err(refused(format!("bad slot a{local}"))),
                        Arg::Tok(t) => t,
                    };
                    match tok(t, f) {
                        None => {}
                        Some(k) if is_bound(&bound, k) => keys.push((col, k)),
                        Some(Key::Slot(s)) => {
                            if neg || count || extreme {
                                return Err(refused(format!("unbound v{s} in a negated or aggregated atom")));
                            }
                            match binds.iter().find(|&&(_, b)| b == s) {
                                Some(&(c0, _)) => tests.push((col, c0)),
                                None => binds.push((col, s)),
                            }
                        }
                        Some(Key::Const(_)) => unreachable!(),
                    }
                }
                for &(_, s) in &binds {
                    grow(&mut bound, s);
                    bound[s] = true;
                }
                // Every key set a component relation is probed by has its order (`Rel::want`).
                if let Source::Delta(r) | Source::Full(r) = src
                    && !keys.is_empty()
                {
                    multi.push((*r as usize, keys.iter().map(|&(c, _)| c).collect()));
                }
                let src = match src {
                    Source::Delta(r) => Src::Delta(*r as usize),
                    Source::Full(r) if keys.len() >= 2 => Src::FullMulti(*r as usize, keys.iter().map(|&(c, _)| c).collect()),
                    Source::Full(r) => Src::Full(*r as usize),
                    // A lower stratum's relation, a held relation's version (decision 0364) or an input: bound by
                    // the facts here, its keys in its index's order.
                    Source::Native(_) | Source::Version(..) | Source::Input(_) => {
                        let cols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
                        let ix = f.input(steps.len(), src, &cols).map_err(Refused::Input)?;
                        in_index_order(&ix, &mut keys);
                        Src::In(steps.len())
                    }
                };
                match item {
                    JoinItem::StrJoin { x, by, sep, out: o, .. } => {
                        let Some(Key::Const(sep)) = tok(sep, f) else { return Err(refused("a strjoin's separator is a constant")) };
                        let (o, bind) = out_slot(o, "strjoin", &mut bound, f)?;
                        steps.push(Step::StrJoin { src, keys, tests, x: (x.0 as usize, x.1), by: by.iter().map(|b| (b.0 as usize, b.1)).collect(), sep, out: o, bind });
                    }
                    JoinItem::Extreme { op, col, out: o, bound: limit, .. } => {
                        let col = *col as usize;
                        if col >= atoks.len() {
                            return Err(refused("native scalar value column is out of range"));
                        }
                        let limit = match limit.as_ref() {
                            Some(rerail_section::Tuple2(b, strict)) => match tok(b, f) {
                                Some(Key::Slot(s)) if bound.get(s).copied().unwrap_or(false) => Some((Key::Slot(s), *strict)),
                                Some(Key::Const(c)) => Some((Key::Const(c), *strict)),
                                _ => return Err(refused("a bounded min or max reads its bound before it binds")),
                            },
                            None => None,
                        };
                        let (o, bind) = out_slot(o, "min or max", &mut bound, f)?;
                        let kind = match op {
                            ArchivedExtreme::Sum => ScalarKind::Sum,
                            ArchivedExtreme::Min => ScalarKind::Min,
                            ArchivedExtreme::Max => ScalarKind::Max,
                        };
                        steps.push(Step::Scalar { src, keys, tests, col: Some(col), out: o, bind, kind, bag: false, bound: limit });
                    }
                    JoinItem::Count { out: o, .. } => {
                        let (o, bind) = out_slot(o, "count", &mut bound, f)?;
                        steps.push(Step::Scalar { src, keys, tests, col: None, out: o, bind, kind: ScalarKind::Count, bag: false, bound: None });
                    }
                    _ => steps.push(Step::Atom { src, neg, keys, binds, tests }),
                }
            }
            JoinItem::Cat { out: o, a, b } => {
                let (o, a, b) = (tok(o, f), tok(a, f), tok(b, f));
                let (Some(Key::Slot(o)), Some(a), Some(b)) = (o, a, b) else { return Err(refused(format!("bad cat: {item}"))) };
                if !is_bound(&bound, a) || !is_bound(&bound, b) {
                    if !is_bound(&bound, Key::Slot(o)) {
                        return Err(refused("cat of an unbound slot"));
                    }
                    let part = |b: &mut Vec<bool>, k: Key| match k {
                        Key::Slot(s) if !is_bound(b, k) => {
                            grow(b, s);
                            b[s] = true;
                            Some(s)
                        }
                        _ => None,
                    };
                    let (sa, sb) = (part(&mut bound, a), part(&mut bound, b));
                    steps.push(Step::Split { whole: Key::Slot(o), a: sa, b: sb, ka: a, kb: b, last: false });
                    continue;
                }
                let bind = !is_bound(&bound, Key::Slot(o));
                grow(&mut bound, o);
                bound[o] = true;
                steps.push(Step::Cat { out: o, a, b, bind });
            }
            JoinItem::Lt { a, b, or_eq } => {
                let (Some(a), Some(b)) = (tok(a, f), tok(b, f)) else { return Err(refused("bad comparison")) };
                if !is_bound(&bound, a) || !is_bound(&bound, b) {
                    return Err(refused("order of an unbound slot"));
                }
                steps.push(Step::Lt { a, b, or_eq: *or_eq });
            }
            JoinItem::Func { name, out: o, args } => {
                let Some(kinds) = f.signature(name.as_str()) else { return Err(refused(format!("no function {name}"))) };
                let args: Vec<Key> = args.iter().map(|t| tok(t, f)).collect::<Option<Vec<_>>>().ok_or_else(|| refused("a function of `_`"))?;
                if args.len() != kinds.len() || args.iter().any(|&a| !is_bound(&bound, a)) {
                    return Err(refused(format!("{name} of unbound or missing arguments")));
                }
                let Some(Key::Slot(o)) = tok(o, f) else { return Err(refused("a function's value into a constant")) };
                let bind = !is_bound(&bound, Key::Slot(o));
                grow(&mut bound, o);
                bound[o] = true;
                // A node's text or value is read through the run's binding of the long-text nodes, which holds its
                // batch.
                let texts = f.node_read(name.as_str());
                // Asked for every function, as the text functions' ids are given in the order they are asked.
                let kept = f.kept(name.as_str(), &args).filter(|_| !texts);
                steps.push(Step::Func { name: name.as_str().to_owned(), kinds, args, out: o, bind, texts, kept });
            }
            JoinItem::Test { op, s, p, want } => {
                if !f.test_op(op.as_str()) {
                    return Err(refused(format!("no text test {op}")));
                }
                let (Some(s), Some(p)) = (tok(s, f), tok(p, f)) else { return Err(refused("a text test of `_`")) };
                if !is_bound(&bound, s) || !is_bound(&bound, p) {
                    return Err(refused(format!("{op} of an unbound slot")));
                }
                steps.push(Step::Test { op: op.as_str().to_owned(), s, p, matcher: false, test: None, want: *want });
            }
            JoinItem::DocOf { out: o, n } => {
                let (Some(Key::Slot(o)), Some(n)) = (tok(o, f), tok(n, f)) else { return Err(refused("bad docof")) };
                if !is_bound(&bound, n) {
                    return Err(refused("the document of an unbound slot"));
                }
                let bind = !is_bound(&bound, Key::Slot(o));
                grow(&mut bound, o);
                bound[o] = true;
                steps.push(Step::DocOf { out: o, n, bind });
            }
            JoinItem::TestSet { op, s, want, members } => {
                // A text test against a set of symbols' names: its constant the set's text (`set_id`).
                if !f.test_op(op.as_str()) {
                    return Err(refused(format!("no text test {op}")));
                }
                let Some(s) = tok(s, f) else { return Err(refused("a text test of `_`")) };
                if !is_bound(&bound, s) {
                    return Err(refused(format!("{op} of an unbound slot")));
                }
                let mut patterns = Vec::new();
                for t in members.iter() {
                    match tok(t, f) {
                        Some(Key::Const(c)) => patterns.push(f.name(c)),
                        _ => return Err(refused("a pattern that is not a constant")),
                    }
                }
                let p = Key::Const(f.set_id(&patterns));
                sets.push((steps.len(), patterns));
                steps.push(Step::Test { op: op.as_str().to_owned(), s, p, matcher: false, test: None, want: *want });
            }
            JoinItem::In { a, want, set } => {
                let Some(a) = tok(a, f) else { return Err(refused("a membership test of `_`")) };
                if !is_bound(&bound, a) {
                    return Err(refused("a membership test of an unbound slot"));
                }
                let mut members = Vec::new();
                for t in set.iter() {
                    match tok(t, f) {
                        Some(Key::Const(c)) => members.push(c),
                        _ => return Err(refused("a set member that is not a constant")),
                    }
                }
                steps.push(Step::In { a, set: members, want: *want });
            }
            JoinItem::Doc { a, b, eq } => {
                let (Some(a), Some(b)) = (tok(a, f), tok(b, f)) else { return Err(refused("bad comparison")) };
                if !is_bound(&bound, a) || !is_bound(&bound, b) {
                    return Err(refused("a document comparison of an unbound slot"));
                }
                steps.push(Step::Doc { a, b, eq: *eq });
            }
            JoinItem::Eq { a, b, ne } => {
                let (Some(a), Some(b)) = (tok(a, f), tok(b, f)) else { return Err(refused("bad comparison")) };
                if !is_bound(&bound, b) {
                    return Err(refused("comparison with an unbound right side"));
                }
                match (*ne, a) {
                    (false, Key::Slot(s)) if !is_bound(&bound, a) => {
                        grow(&mut bound, s);
                        bound[s] = true;
                        steps.push(Step::Let { a: s, b })
                    }
                    _ if !is_bound(&bound, a) => return Err(refused("comparison with an unbound left side")),
                    (false, _) => steps.push(Step::Eq { a, b }),
                    _ => steps.push(Step::Ne { a, b }),
                }
            }
            JoinItem::Near { down, .. } => return Err(refused(format!("unknown join item {}", if *down { "down" } else { "near" }))),
            JoinItem::Head(terms) => {
                for t in terms.iter() {
                    out.push(match t {
                        ArchivedHeadTok::Cat(a, b) => Term::Cat(*a as usize, *b as usize),
                        ArchivedHeadTok::Tok(t) => match tok(t, f) {
                            Some(Key::Const(c)) => Term::Const(c),
                            Some(Key::Slot(s)) => Term::Slot(s),
                            None => return Err(refused("_ in a head")),
                        },
                    });
                }
            }
        }
    }
    // Every head term reads a slot the body binds: an unbound one is refused here, not read out of range later.
    let unbound = |s: usize| !bound.get(s).copied().unwrap_or(false);
    if out.iter().any(|t| match t {
        Term::Slot(s) => unbound(*s),
        Term::Cat(a, b) => unbound(*a) || unbound(*b),
        Term::Const(_) => false,
    }) {
        return Err(refused(format!("a head reads a slot its body does not bind: {}", spec.to_text())));
    }
    // Each step's plan step, where the planner said (a spec read from text did not: each step is its own).
    let (from, plan_steps) = if spec.from.len() == steps.len() + dropped.len() {
        (spec.from.iter().enumerate().filter(|(k, _)| !dropped.contains(k)).map(|(_, &p)| p as usize).collect(), spec.plan_steps as usize)
    } else {
        ((0..steps.len()).collect(), steps.len())
    };
    Ok(Compiled { steps, out, nslots: bound.len(), multi, from, plan_steps, dropped, sets })
}
