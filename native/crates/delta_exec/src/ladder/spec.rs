//! The ladder's oracle (the *Delta Join Ladder*, §2): a naive evaluator of a program by value, written for the tests
//! alone. It shares no code with the engine (no chains, twins, traces or blocks): rules are tried by nested loops over
//! sets of rows, each stratum evaluated again over everything derived so far until a pass adds nothing.
//!
//! It answers what the checkers need: each relation's rows; a counted head's derivations (its body's tuples of rows
//! that project to the row: a positive atom a row each, a negation or comparison a test); a recursive row's cold
//! level (the pass that first made it); and a witness, a derivation of a row from rows of lower levels.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// A term of an atom, a comparison or a head.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Term {
    Var(String),
    Wild,
    Num(i64),
    /// A text constant (R13): its atom's id where an atom reads it, itself where a call does.
    Str(String),
}

/// A function a call applies (R13), as the engine's table means it: checked arithmetic (no value past `i64`), a text's
/// length in characters, its ASCII letters upper-cased, two texts joined. `+`, `-` and `@str_concat` read backwards too:
/// with the result and one operand bound, the other (as the engine's inverses). The regex functions (T10) as the main
/// engine's `strings::functions` means them, by regex 1.13.1: no value where the pattern does not compile (but `rx`'s
/// and `irx`'s, 0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fun {
    Add,
    Sub,
    Mul,
    Concat,
    Strlen,
    Upper,
    Rx,
    Irx,
    RxGroup,
    RxExtract,
    RxReplace,
    ReplaceAll,
    CountMatches,
}

impl Fun {
    /// The functions R13's grid draws.
    pub const ALL: [Fun; 6] = [Fun::Add, Fun::Sub, Fun::Mul, Fun::Concat, Fun::Strlen, Fun::Upper];
    /// The regex functions (T10): named cases' alone.
    pub const REGEX: [Fun; 7] = [Fun::Rx, Fun::Irx, Fun::RxGroup, Fun::RxExtract, Fun::RxReplace, Fun::ReplaceAll, Fun::CountMatches];

    /// Its arguments' count and kinds (a text: true), and whether its result is a text.
    pub fn sig(self) -> (&'static [bool], bool) {
        match self {
            Fun::Add | Fun::Sub | Fun::Mul => (&[false, false], false),
            Fun::Concat => (&[true, true], true),
            Fun::Strlen => (&[true], false),
            Fun::Upper => (&[true], true),
            Fun::Rx | Fun::Irx => (&[true, true], false),
            Fun::RxGroup | Fun::RxReplace | Fun::ReplaceAll => (&[true, true, true], true),
            Fun::RxExtract => (&[true, true, false], true),
            Fun::CountMatches => (&[true, true], false),
        }
    }

    /// Whether it reads backwards: its result and one operand bound give the other.
    pub fn inverse(self) -> bool {
        matches!(self, Fun::Add | Fun::Sub | Fun::Concat)
    }

    pub fn name(self) -> &'static str {
        match self {
            Fun::Add => "+",
            Fun::Sub => "-",
            Fun::Mul => "*",
            Fun::Concat => "str_concat",
            Fun::Strlen => "strlen",
            Fun::Upper => "sql_upper",
            Fun::Rx => "rx",
            Fun::Irx => "irx",
            Fun::RxGroup => "rx_group",
            Fun::RxExtract => "rx_extract",
            Fun::RxReplace => "rx_replace",
            Fun::ReplaceAll => "replace_all",
            Fun::CountMatches => "count_matches",
        }
    }
}

/// A value a call reads or makes: a number, or a text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Val {
    Num(i64),
    Text(String),
}

/// The texts of values (R13): a value's text, where it is an atom's id, and a text's id (the atom's, or one no atom
/// has, the same for the same text).
pub trait Texts {
    fn text(&self, v: i64) -> Option<String>;
    fn id(&self, t: &str) -> i64;
}

/// Texts no atom holds, each given an id below every atom's (-1, -2, ...) the first time it is asked for, so that a
/// call can read a text another call made.
#[derive(Default)]
pub struct Unheld(std::cell::RefCell<Vec<String>>);

impl Unheld {
    pub fn id(&self, t: &str) -> i64 {
        let mut v = self.0.borrow_mut();
        let at = v.iter().position(|x| x == t).unwrap_or_else(|| {
            v.push(t.to_string());
            v.len() - 1
        });
        -1 - at as i64
    }

    pub fn text(&self, v: i64) -> Option<String> {
        usize::try_from(-1 - v).ok().and_then(|at| self.0.borrow().get(at).cloned())
    }
}

/// No atoms: no value is a text but one a call made (`Unheld`).
#[derive(Default)]
pub struct NoTexts(Unheld);

impl Texts for NoTexts {
    fn text(&self, v: i64) -> Option<String> {
        self.0.text(v)
    }

    fn id(&self, t: &str) -> i64 {
        self.0.id(t)
    }
}

/// `f` of `args` (each read as its kind: a number, or a text), as the engine's table means it: none where it has no
/// value (an overflow).
pub fn apply(f: Fun, args: &[Val]) -> Option<Val> {
    let n = |i: usize| {
        if let Some(Val::Num(x)) = args.get(i) { Some(*x) } else { None }
    };
    let t = |i: usize| {
        if let Some(Val::Text(x)) = args.get(i) { Some(x.as_str()) } else { None }
    };
    Some(match f {
        Fun::Add => Val::Num(n(0)?.checked_add(n(1)?)?),
        Fun::Sub => Val::Num(n(0)?.checked_sub(n(1)?)?),
        Fun::Mul => Val::Num(n(0)?.checked_mul(n(1)?)?),
        Fun::Concat => Val::Text(format!("{}{}", t(0)?, t(1)?)),
        Fun::Strlen => Val::Num(t(0)?.chars().count() as i64),
        Fun::Upper => Val::Text(t(0)?.to_ascii_uppercase()),
        Fun::Rx | Fun::Irx => {
            let x = t(0)?;
            Val::Num(regex::RegexBuilder::new(t(1)?).case_insensitive(f == Fun::Irx).build().map_or(0, |re| i64::from(re.is_match(x))))
        }
        Fun::RxGroup => Val::Text(regex::Regex::new(t(1)?).ok()?.captures(t(0)?)?.name(t(2)?)?.as_str().to_string()),
        Fun::RxExtract => Val::Text(regex::Regex::new(t(1)?).ok()?.captures(t(0)?)?.get(usize::try_from(n(2)?).ok()?)?.as_str().to_string()),
        Fun::RxReplace | Fun::ReplaceAll => Val::Text(regex::Regex::new(t(1)?).ok()?.replace_all(t(0)?, t(2)?).into_owned()),
        Fun::CountMatches => Val::Num(regex::Regex::new(t(0)?).ok()?.find_iter(t(1)?).count() as i64),
    })
}

/// A match's row (`match_rows`): its ordinal, start and end (in scalars), and each named group's text (`None`: it took
/// no part).
pub type MatchRow = ([i64; 3], BTreeMap<String, Option<String>>);

/// A match's rows (T10, the R13 page §7): `match`'s whole match of `text` (`^(?:re)$`), or each of `match_all`'s, in
/// order, each its ordinal, start and end (in Unicode scalars) and each named group's text (`None`: it took no part).
/// None where the pattern does not compile.
pub fn match_rows(all: bool, pat: &str, text: &str) -> Vec<MatchRow> {
    let Ok(re) = regex::Regex::new(&if all { pat.to_string() } else { format!("^(?:{pat})$") }) else { return Vec::new() };
    let names: Vec<&str> = re.capture_names().flatten().collect();
    let chars = |b: usize| text[..b].chars().count() as i64;
    let row = |k: usize, c: regex::Captures<'_>| {
        let m = c.get(0).expect("a match");
        ([k as i64, chars(m.start()), chars(m.end())], names.iter().map(|g| (g.to_string(), c.name(g).map(|x| x.as_str().to_string()))).collect())
    };
    if all { re.captures_iter(text).enumerate().map(|(k, c)| row(k, c)).collect() } else { re.captures(text).map(|c| row(0, c)).into_iter().collect() }
}

/// A match's pattern's named groups (a pattern regex refuses: none).
pub fn group_names(pat: &str) -> Vec<String> {
    regex::Regex::new(pat).map(|re| re.capture_names().flatten().map(String::from).collect()).unwrap_or_default()
}

/// The operand `i` of `f` whose result is `out` and whose other operand is `other` (`inverse`'s reading).
fn solve(f: Fun, i: usize, out: &Val, other: &Val) -> Option<Val> {
    match (f, out, other) {
        (Fun::Add, Val::Num(r), Val::Num(o)) => Some(Val::Num(r.checked_sub(*o)?)),
        (Fun::Sub, Val::Num(r), Val::Num(o)) if i == 0 => Some(Val::Num(r.checked_add(*o)?)),
        (Fun::Sub, Val::Num(r), Val::Num(o)) => Some(Val::Num(o.checked_sub(*r)?)),
        (Fun::Concat, Val::Text(r), Val::Text(o)) if i == 0 => Some(Val::Text(r.strip_suffix(o.as_str())?.to_string())),
        (Fun::Concat, Val::Text(r), Val::Text(o)) => Some(Val::Text(r.strip_prefix(o.as_str())?.to_string())),
        _ => None,
    }
}

/// A comparison's operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

impl Op {
    pub const ALL: [Op; 6] = [Op::Eq, Op::Ne, Op::Lt, Op::Le, Op::Gt, Op::Ge];

    fn text(self) -> &'static str {
        match self {
            Op::Eq => "=",
            Op::Ne => "!=",
            Op::Lt => "<",
            Op::Le => "<=",
            Op::Gt => ">",
            Op::Ge => ">=",
        }
    }

    fn holds(self, a: i64, b: i64) -> bool {
        match self {
            Op::Eq => a == b,
            Op::Ne => a != b,
            Op::Lt => a < b,
            Op::Le => a <= b,
            Op::Gt => a > b,
            Op::Ge => a >= b,
        }
    }
}

/// A body's literal: an atom (negated or not), a comparison, a call (R13): `out = f(args)`, binding `out` (or a
/// backwards one's operand) or testing it; or a match (T10): `match("re", s)` or `match_all("re", s, ordinal, start,
/// end)` (its three places, or none), negated or not. A positive match binds or tests its places and each
/// named group of its pattern that names a variable of the rule; a negated one, nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lit {
    Atom { rel: String, args: Vec<Term>, neg: bool },
    Cmp { a: Term, op: Op, b: Term },
    Call { f: Fun, args: Vec<Term>, out: Term },
    Match { all: bool, pat: Term, text: Term, places: Vec<Term>, neg: bool },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    pub head: String,
    pub args: Vec<Term>,
    pub body: Vec<Lit>,
    /// Its join shape hints (decision 0137), each a `.shape` line's text after the word: `c bound y`, `c after b`.
    /// They narrow the engine's search for an order and change no answer: the oracle reads none.
    pub shapes: Vec<String>,
}

impl Rule {
    /// Its variables: its head's and its body's.
    pub fn vars(&self) -> BTreeSet<String> {
        let mut terms: Vec<&Term> = self.args.iter().collect();
        for l in &self.body {
            match l {
                Lit::Atom { args, .. } => terms.extend(args),
                Lit::Cmp { a, b, .. } => terms.extend([a, b]),
                Lit::Call { args, out, .. } => terms.extend(args.iter().chain([out])),
                Lit::Match { pat, text, places, .. } => terms.extend([pat, text].into_iter().chain(places)),
            }
        }
        terms.into_iter().filter_map(|t| if let Term::Var(v) = t { Some(v.clone()) } else { None }).collect()
    }
}

/// The variables positive match `l` binds or tests (none for any other literal): its places', and each named group of
/// its pattern (a text) that names one of the rule's variables `vars`, as K0 reads it.
pub fn match_vars(l: &Lit, vars: &BTreeSet<String>) -> Vec<String> {
    let Lit::Match { pat, places, neg: false, .. } = l else { return Vec::new() };
    let mut out: Vec<String> = places.iter().filter_map(|t| if let Term::Var(v) = t { Some(v.clone()) } else { None }).collect();
    if let Term::Str(p) = pat {
        out.extend(group_names(p).into_iter().filter(|g| vars.contains(g)));
    }
    out
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Program {
    pub rules: Vec<Rule>,
}

impl fmt::Display for Term {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Term::Var(v) => write!(f, "{v}"),
            Term::Wild => write!(f, "_"),
            Term::Num(n) => write!(f, "{n}"),
            Term::Str(s) => write!(f, "\"{s}\""),
        }
    }
}

fn args_text(args: &[Term]) -> String {
    args.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")
}

impl fmt::Display for Program {
    /// The rules as the engine reads them: a rule a line.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for r in &self.rules {
            let body: Vec<String> = r
                .body
                .iter()
                .map(|l| match l {
                    Lit::Atom { rel, args, neg } => {
                        format!("{}{rel}({})", if *neg { "!" } else { "" }, args_text(args))
                    }
                    Lit::Cmp { a, op, b } => format!("{a} {} {b}", op.text()),
                    Lit::Call { f: g @ (Fun::Add | Fun::Sub | Fun::Mul), args, out } => format!("{out} = {} {} {}", args[0], g.name(), args[1]),
                    Lit::Call { f: g, args, out } => {
                        format!("{out} = @{}({})", g.name(), args_text(args))
                    }
                    Lit::Match { all, pat, text, places, neg } => {
                        let args: Vec<Term> = [pat.clone(), text.clone()].into_iter().chain(places.iter().cloned()).collect();
                        format!("{}{}({})", if *neg { "!" } else { "" }, if *all { "match_all" } else { "match" }, args_text(&args))
                    }
                })
                .collect();
            writeln!(f, "{}({}) :- {}.", r.head, args_text(&r.args), body.join(", "))?;
            for s in &r.shapes {
                writeln!(f, ".shape {s}")?;
            }
        }
        Ok(())
    }
}

/// The rules of `text`, one a line: `h(a, b) :- r(x, y), !s(y, _), x != 3.` Numbers, variables and `_` as terms. A
/// `.shape` line is a hint of the rule above it.
pub fn parse(text: &str) -> Result<Program, String> {
    let mut rules: Vec<Rule> = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some(s) = line.strip_prefix(".shape ") {
            rules.last_mut().ok_or_else(|| format!("{line:?}: a hint above every rule"))?.shapes.push(s.trim().to_string());
            continue;
        }
        let line = line.strip_suffix('.').ok_or_else(|| format!("{line:?}: a rule ends with a full stop"))?;
        let (head, body) = line.split_once(":-").ok_or_else(|| format!("{line:?}: no `:-`"))?;
        let (h, args) = atom(head.trim())?;
        let mut lits = Vec::new();
        for part in split_top(body) {
            let part = part.trim();
            if let Some(call) = call(part)? {
                lits.push(call);
                continue;
            }
            // A comparison has no parentheses; its operators tried longest first (`<=` before `<`, `!=` before `=`).
            if let Some(op) = [Op::Le, Op::Ge, Op::Ne, Op::Lt, Op::Gt, Op::Eq].into_iter().find(|o| !part.contains('(') && part.contains(o.text())) {
                let (a, b) = part.split_once(op.text()).expect("found");
                lits.push(Lit::Cmp { a: term(a.trim())?, op, b: term(b.trim())? });
            } else {
                let (neg, p) = match part.strip_prefix('!') {
                    Some(p) => (true, p.trim()),
                    None => (false, part),
                };
                let (rel, mut args) = atom(p)?;
                if rel == "match" || rel == "match_all" {
                    let all = rel == "match_all";
                    // Over a text (R13 T10): `match_all`'s places all three or none (three arguments is a span's
                    // form, R15's).
                    if !(args.len() == 2 || all && args.len() == 5) {
                        return Err(format!("{part:?}: a match's pattern and text, and match_all's three places or none"));
                    }
                    let places = args.split_off(2);
                    let text = args.pop().expect("two");
                    let pat = args.pop().expect("two");
                    lits.push(Lit::Match { all, pat, text, places, neg });
                    continue;
                }
                lits.push(Lit::Atom { rel, args, neg });
            }
        }
        rules.push(Rule { head: h, args, body: lits, shapes: Vec::new() });
    }
    Ok(Program { rules })
}

/// A call's literal, where `part` is one: `out = a + b` (or `-`, `*`), or `out = @f(args)`.
fn call(part: &str) -> Result<Option<Lit>, String> {
    let Some((out, rhs)) = part.split_once(" = ") else {
        return Ok(None);
    };
    let rhs = rhs.trim();
    if let Some(at) = rhs.strip_prefix('@') {
        let (name, args) = atom(at)?;
        let f = Fun::ALL.into_iter().chain(Fun::REGEX).find(|f| f.name() == name).ok_or_else(|| format!("{part:?}: no function {name}"))?;
        return Ok(Some(Lit::Call { f, args, out: term(out.trim())? }));
    }
    for f in [Fun::Add, Fun::Sub, Fun::Mul] {
        if let Some((a, b)) = rhs.split_once(&format!(" {} ", f.name())) {
            return Ok(Some(Lit::Call { f, args: vec![term(a.trim())?, term(b.trim())?], out: term(out.trim())? }));
        }
    }
    Ok(None)
}

/// `text`'s parts split at the commas outside parentheses.
fn split_top(text: &str) -> Vec<&str> {
    let (mut depth, mut start, mut out, mut quoted) = (0, 0, Vec::new(), false);
    for (i, c) in text.char_indices() {
        match c {
            '"' => quoted = !quoted,
            _ if quoted => {}
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth == 0 => {
                out.push(&text[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(&text[start..]);
    out
}

fn atom(text: &str) -> Result<(String, Vec<Term>), String> {
    let (rel, rest) = text.split_once('(').ok_or_else(|| format!("{text:?}: not an atom"))?;
    let inner = rest.strip_suffix(')').ok_or_else(|| format!("{text:?}: no `)`"))?;
    let args = if inner.trim().is_empty() { Vec::new() } else { split_top(inner).into_iter().map(|a| term(a.trim())).collect::<Result<_, _>>()? };
    Ok((rel.trim().to_string(), args))
}

fn term(text: &str) -> Result<Term, String> {
    if text == "_" {
        Ok(Term::Wild)
    } else if let Some(s) = text.strip_prefix('"').and_then(|t| t.strip_suffix('"')) {
        Ok(Term::Str(s.to_string()))
    } else if let Ok(n) = text.parse() {
        Ok(Term::Num(n))
    } else if text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && text.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
        Ok(Term::Var(text.to_string()))
    } else {
        Err(format!("{text:?}: not a term"))
    }
}

/// Rows by relation.
pub type Db = BTreeMap<String, BTreeSet<Vec<i64>>>;

/// A derivation: the head row, and the rows its positive atoms read (relation and row).
pub type Derivation = (Vec<i64>, Vec<(String, Vec<i64>)>);

/// What the oracle answers of a program over its inputs.
#[derive(Debug, Default)]
pub struct Eval {
    /// Every relation's rows, the inputs' included.
    pub rows: Db,
    /// Each counted head's rows with their derivations' count.
    pub counts: BTreeMap<String, BTreeMap<Vec<i64>, i64>>,
    /// Each recursive relation's rows with their cold level: the pass of its stratum that first made it, from 1.
    pub levels: BTreeMap<String, BTreeMap<Vec<i64>, u32>>,
}

impl Program {
    /// The relations some rule derives.
    pub fn heads(&self) -> BTreeSet<String> {
        self.rules.iter().map(|r| r.head.clone()).collect()
    }

    /// The program's atoms, positive and negated: each one a term of every edit's wave.
    pub fn atoms(&self) -> usize {
        self.rules.iter().flat_map(|r| &r.body).filter(|l| matches!(l, Lit::Atom { .. })).count()
    }

    /// The most atoms one body holds, positive and negated: the program's body length (the ladder's R4 records C8's k for
    /// each).
    pub fn longest(&self) -> usize {
        self.rules.iter().map(|r| r.body.iter().filter(|l| matches!(l, Lit::Atom { .. })).count()).max().unwrap_or(0)
    }

    /// Whether `rel` is counted: one of its rules projects a body column away, a variable its head does not read or a
    /// `_` of a positive atom ("Changes in their size" §A; the ladder's R1: `h(x) :- e(x, _)` counted), and it is not
    /// recursive (a recursive head is levelled, never counted).
    pub fn counted(&self, rel: &str) -> bool {
        !self.recursive(rel) && self.rules.iter().filter(|r| r.head == rel).any(|r| {
            let read: BTreeSet<&str> = r.args.iter().filter_map(|t| if let Term::Var(v) = t { Some(v.as_str()) } else { None }).collect();
            // A match (T10) as the chains read one: a value it binds that the head does not read, or a `match_all`
            // that binds, its ordinal asked for nothing (two matches may give one row).
            let vars = r.vars();
            let projects = |l: &Lit| {
                let bound = match_vars(l, &vars);
                let unasked = matches!(l, Lit::Match { all: true, places, .. } if places.first().is_none_or(|t| matches!(t, Term::Wild)));
                bound.iter().any(|v| !read.contains(v.as_str())) || (unasked && !bound.is_empty())
            };
            r.body.iter().any(|l| matches!(l, Lit::Atom { args, neg: false, .. } if args.iter().any(|t| matches!(t, Term::Wild) || matches!(t, Term::Var(v) if !read.contains(v.as_str())))) || projects(l))
        })
    }

    /// Whether every term of every rule reaches each of its positive atoms by a key in some order (a term is its source
    /// atom's change, positive or negated, then the other positive atoms in an order the planner chooses, the *Priced
    /// Chain Orders* page): each next one has a constant or a variable bound before it. Binding only grows, so the
    /// atoms reachable so are those of a closure, whatever order it takes them in. A program that is not reads some
    /// atom whole (a cross product, or
    /// every derivation a negation's flip changes), so what an edit touches grows with that relation, and C8 compares
    /// work over a doubled state only where it is keyed. A recursive head's rules are walked from the head too (its
    /// candidates' rechecks: the head given, then the positive atoms in body order). And a head with a constant that a
    /// body reads is a value the doubled state's copy shares (each copy's rows reach the other's by it), so its program
    /// is not keyed; nor is one that negates an atom of `_` alone (whether the relation is empty: both copies' rows).
    pub fn keyed(&self) -> bool {
        let vars = |a: &[Term]| a.iter().filter_map(|t| if let Term::Var(v) = t { Some(v.clone()) } else { None }).collect::<Vec<_>>();
        let read: BTreeSet<&str> = self.rules.iter().flat_map(|r| r.body.iter()).filter_map(|l| if let Lit::Atom { rel, .. } = l { Some(rel.as_str()) } else { None }).collect();
        self.rules.iter().all(|r| {
            let atoms: Vec<(&Vec<Term>, bool)> = r.body.iter().filter_map(|l| if let Lit::Atom { args, neg, .. } = l { Some((args, *neg)) } else { None }).collect();
            // A call binds its result where its operands are bound, and a backwards one its operand where the result and
            // the other are (R13).
            let calls: Vec<(Fun, &Vec<Term>, &Term)> = r.body.iter().filter_map(|l| if let Lit::Call { f, args, out } = l { Some((*f, args, out)) } else { None }).collect();
            let walk = |seed: Option<usize>| {
                let mut bound: BTreeSet<String> = vars(seed.map_or(&r.args, |s| atoms[s].0)).into_iter().collect();
                let mut left: Vec<&Vec<Term>> = atoms.iter().enumerate().filter(|&(i, (_, neg))| Some(i) != seed && !neg).map(|(_, (args, _))| *args).collect();
                loop {
                    let is = |t: &Term, bound: &BTreeSet<String>| !matches!(t, Term::Var(v) if !bound.contains(v)) && !matches!(t, Term::Wild);
                    for &(f, args, out) in &calls {
                        let free: Vec<&Term> = args.iter().filter(|t| !is(t, &bound)).collect();
                        if free.is_empty() {
                            bound.extend(vars(std::slice::from_ref(out)));
                        } else if let ([t], true) = (free.as_slice(), f.inverse() && is(out, &bound)) {
                            bound.extend(vars(std::slice::from_ref(*t)));
                        }
                    }
                    // A match (T10) binds its values once its pattern and text are bound.
                    for l in &r.body {
                        if let Lit::Match { pat, text, .. } = l
                            && is(pat, &bound)
                            && is(text, &bound)
                        {
                            bound.extend(match_vars(l, &r.vars()));
                        }
                    }
                    let Some(at) = left.iter().position(|args| args.iter().any(|t| matches!(t, Term::Num(_) | Term::Str(_)) || matches!(t, Term::Var(v) if bound.contains(v)))) else {
                        break;
                    };
                    bound.extend(vars(left.swap_remove(at)));
                }
                left.is_empty()
            };
            let shared = read.contains(r.head.as_str()) && r.args.iter().any(|t| matches!(t, Term::Num(_) | Term::Str(_)));
            // A negation of `_` alone asks whether its relation is empty: a question of the whole relation, which the
            // doubled state's copy answers too.
            let whole = atoms.iter().any(|(args, neg)| *neg && args.iter().all(|t| matches!(t, Term::Wild)));
            !shared && !whole && (0..atoms.len()).all(|s| walk(Some(s))) && (!self.recursive(&r.head) || walk(None))
        })
    }

    /// Whether `rel` is in a cycle of the rules' reads (positive or negative).
    pub fn recursive(&self, rel: &str) -> bool {
        self.strata().iter().any(|s| s.contains(rel) && self.cyclic(s))
    }

    fn reads(&self, rel: &str) -> BTreeSet<(String, bool)> {
        self.rules
            .iter()
            .filter(|r| r.head == rel)
            .flat_map(|r| r.body.iter())
            .filter_map(|l| if let Lit::Atom { rel, neg, .. } = l { Some((rel.clone(), *neg)) } else { None })
            .collect()
    }

    fn cyclic(&self, s: &BTreeSet<String>) -> bool {
        s.iter().any(|h| self.reads(h).iter().any(|(r, _)| s.contains(r)))
    }

    /// The derived relations' strongly connected parts in an order where each reads only earlier ones and itself.
    pub fn strata(&self) -> Vec<BTreeSet<String>> {
        let heads: Vec<String> = self.heads().into_iter().collect();
        let reach = |from: &str| -> BTreeSet<String> {
            let mut seen = BTreeSet::new();
            let mut todo = vec![from.to_string()];
            while let Some(x) = todo.pop() {
                for (r, _) in self.reads(&x) {
                    if heads.contains(&r) && seen.insert(r.clone()) {
                        todo.push(r);
                    }
                }
            }
            seen
        };
        let reaches: BTreeMap<&str, BTreeSet<String>> = heads.iter().map(|h| (h.as_str(), reach(h))).collect();
        let mut parts: Vec<BTreeSet<String>> = Vec::new();
        for h in &heads {
            if parts.iter().any(|p| p.contains(h)) {
                continue;
            }
            let part: BTreeSet<String> = heads.iter().filter(|o| *o == h || (reaches[h.as_str()].contains(*o) && reaches[o.as_str()].contains(h))).cloned().collect();
            parts.push(part);
        }
        // Order: a part after every part it reads.
        let mut ordered: Vec<BTreeSet<String>> = Vec::new();
        while !parts.is_empty() {
            let i = parts
                .iter()
                .position(|p| p.iter().all(|h| reaches[h.as_str()].iter().all(|r| p.contains(r) || ordered.iter().any(|o| o.contains(r)))))
                .expect("the parts are a DAG");
            ordered.push(parts.remove(i));
        }
        ordered
    }

    /// The program over `inputs`, its values' texts `texts`: every stratum to its fixpoint, in order. Refuses a negation
    /// inside a cycle.
    pub fn eval(&self, inputs: &Db, texts: &dyn Texts) -> Result<Eval, String> {
        let mut e = Eval { rows: inputs.clone(), ..Eval::default() };
        for s in self.strata() {
            for h in &s {
                if self.reads(h).iter().any(|(r, neg)| *neg && s.contains(r)) {
                    return Err(format!("{h}: a negation inside its own cycle"));
                }
                e.rows.entry(h.clone()).or_default();
            }
            let cyclic = self.cyclic(&s);
            let rules: Vec<&Rule> = self.rules.iter().filter(|r| s.contains(&r.head)).collect();
            let mut pass = 0u32;
            loop {
                pass += 1;
                let mut new: Vec<(String, Vec<i64>)> = Vec::new();
                for r in &rules {
                    for (row, _) in derivations(r, &e.rows, texts) {
                        if !e.rows[&r.head].contains(&row) {
                            new.push((r.head.clone(), row));
                        }
                    }
                }
                if new.is_empty() {
                    break;
                }
                for (h, row) in new {
                    if cyclic {
                        e.levels.entry(h.clone()).or_default().entry(row.clone()).or_insert(pass);
                    }
                    e.rows.get_mut(&h).expect("made").insert(row);
                }
            }
            for h in s.iter().filter(|h| self.counted(h)) {
                let mut n: BTreeMap<Vec<i64>, i64> = BTreeMap::new();
                for r in rules.iter().filter(|r| r.head == *h) {
                    for (row, _) in derivations(r, &e.rows, texts) {
                        *n.entry(row).or_default() += 1;
                    }
                }
                e.counts.insert(h.clone(), n);
            }
        }
        Ok(e)
    }

    /// A derivation of `row` of `rel` over `db` whose rows of `rel`'s stratum each have a level in `levels` below
    /// `level` (0364's witness): none when no rule derives it so.
    pub fn witness(&self, rel: &str, row: &[i64], level: u32, db: &Db, levels: &BTreeMap<String, BTreeMap<Vec<i64>, u32>>, texts: &dyn Texts) -> Option<Derivation> {
        let part = self.strata().into_iter().find(|s| s.contains(rel))?;
        self.rules.iter().filter(|r| r.head == rel).flat_map(|r| derivations(r, db, texts)).find(|(h, reads)| {
            h == row && reads.iter().all(|(r, x)| !part.contains(r) || levels.get(r).and_then(|l| l.get(x)).is_some_and(|&l| l < level))
        })
    }
}

/// Whether some rule of `prog` reads a relation a rule derives (strata, or recursion).
pub fn reads_heads(prog: &Program) -> bool {
    let heads = prog.heads();
    prog.rules.iter().flat_map(|r| &r.body).any(|l| matches!(l, Lit::Atom { rel, .. } if heads.contains(rel)))
}

/// Every derivation of rule `r` over `db`: a row a positive atom, in the body's order, its variables agreeing, its
/// calls made (each where its operands are bound), its negations and comparisons holding.
pub fn derivations(r: &Rule, db: &Db, texts: &dyn Texts) -> Vec<Derivation> {
    let empty = BTreeSet::new();
    let atoms: Vec<(&String, &Vec<Term>)> = r.body.iter().filter_map(|l| if let Lit::Atom { rel, args, neg: false } = l { Some((rel, args)) } else { None }).collect();
    let mut out = Vec::new();
    let mut env: BTreeMap<String, i64> = BTreeMap::new();
    let mut reads: Vec<(String, Vec<i64>)> = Vec::new();
    let w = Walk { r, db, atoms: &atoms, empty: &empty, texts };
    w.walk(0, &mut env, &mut reads, &mut out);
    out
}

/// What a call or a match does over `env`: not yet (an operand unbound), nothing holds, or it holds once a way, each
/// way the variables it binds.
enum Settle {
    NotYet,
    Ways(Vec<Vec<(String, i64)>>),
}

/// Call `out = f(args)` over `env`: it binds its result (or a backwards one's operand), or tests it; no way where it has
/// no value or fails its test.
fn call_one(f: Fun, args: &[Term], out: &Term, env: &BTreeMap<String, i64>, texts: &dyn Texts) -> Settle {
    let (kinds, text) = f.sig();
    let read = |t: &Term, as_text: bool| -> Option<Option<Val>> {
        let v = match t {
            Term::Var(v) => *env.get(v)?,
            Term::Num(n) => *n,
            Term::Str(s) if as_text => return Some(Some(Val::Text(s.clone()))),
            Term::Str(_) => return Some(None),
            Term::Wild => return None,
        };
        Some(if as_text { texts.text(v).map(Val::Text) } else { Some(Val::Num(v)) })
    };
    let vals: Vec<Option<Option<Val>>> = args.iter().zip(kinds).map(|(t, &k)| read(t, k)).collect();
    let got = read(out, text);
    let bind = |t: &Term, v: Val| match (t, v) {
        (Term::Var(x), Val::Num(n)) => vec![(x.clone(), n)],
        (Term::Var(x), Val::Text(s)) => vec![(x.clone(), texts.id(&s))],
        _ => Vec::new(),
    };
    let none = Settle::Ways(Vec::new());
    if vals.iter().all(Option::is_some) {
        // Forwards: its operands' values (a value of the other kind, or no atom's, has none).
        let ops: Option<Vec<Val>> = vals.into_iter().map(|v| v.expect("bound")).collect();
        return match (ops.and_then(|o| apply(f, &o)), got) {
            (None, _) | (_, Some(None)) => none,
            (Some(v), Some(Some(w))) if v != w => none,
            (Some(_), Some(Some(_))) => Settle::Ways(vec![Vec::new()]),
            (Some(v), None) => Settle::Ways(vec![bind(out, v)]),
        };
    }
    let unbound: Vec<usize> = (0..args.len()).filter(|&i| vals[i].is_none()).collect();
    if let (true, [i], Some(got)) = (f.inverse(), unbound.as_slice(), got) {
        // Backwards: the result and the other operand bound.
        return match (got, vals[1 - i].clone().expect("bound")) {
            (Some(g), Some(o)) => solve(f, *i, &g, &o).map_or(none, |v| Settle::Ways(vec![bind(&args[*i], v)])),
            _ => none,
        };
    }
    Settle::NotYet
}

/// Match `l` (positive or negated) over `env`, the rule's variables `vars`: not yet until its pattern and text are
/// bound; else each row that holds (its places and groups agreeing with what is bound, a group it binds or tests
/// taking part), the variables it binds. One that binds nothing is a test: one way, where a row holds. A text or
/// pattern that names no text matches nothing.
fn match_one(l: &Lit, env: &BTreeMap<String, i64>, vars: &BTreeSet<String>, texts: &dyn Texts) -> Settle {
    let Lit::Match { all, pat, text, places, .. } = l else { unreachable!("a match") };
    let read = |t: &Term| -> Option<Option<String>> {
        match t {
            Term::Var(v) => Some(texts.text(*env.get(v)?)),
            Term::Str(s) => Some(Some(s.clone())),
            Term::Num(n) => Some(texts.text(*n)),
            Term::Wild => None,
        }
    };
    let (Some(p), Some(x)) = (read(pat), read(text)) else { return Settle::NotYet };
    let (Some(p), Some(x)) = (p, x) else { return Settle::Ways(Vec::new()) };
    let groups = match_vars(l, vars).split_off(places.iter().filter(|t| matches!(t, Term::Var(_))).count());
    let mut ways: Vec<Vec<(String, i64)>> = Vec::new();
    'rows: for (pos, caps) in match_rows(*all, &p, &x) {
        let mut binds: Vec<(String, i64)> = Vec::new();
        let agree = |t: &Term, v: i64, binds: &mut Vec<(String, i64)>| match t {
            Term::Var(x) => match env.get(x).copied().or_else(|| binds.iter().find(|(y, _)| y == x).map(|b| b.1)) {
                Some(w) => w == v,
                None => {
                    binds.push((x.clone(), v));
                    true
                }
            },
            Term::Num(n) => *n == v,
            Term::Str(_) => false,
            Term::Wild => true,
        };
        for (t, &v) in places.iter().zip(&pos) {
            if !agree(t, v, &mut binds) {
                continue 'rows;
            }
        }
        for g in &groups {
            let Some(Some(m)) = caps.get(g) else { continue 'rows };
            if !agree(&Term::Var(g.clone()), texts.id(m), &mut binds) {
                continue 'rows;
            }
        }
        ways.push(binds);
    }
    if ways.iter().all(Vec::is_empty) {
        ways.truncate(1);
    }
    Settle::Ways(ways)
}

/// A rule's walk over its positive atoms' rows (`derivations`).
struct Walk<'a> {
    r: &'a Rule,
    db: &'a Db,
    atoms: &'a [(&'a String, &'a Vec<Term>)],
    empty: &'a BTreeSet<Vec<i64>>,
    texts: &'a dyn Texts,
}

impl Walk<'_> {
    /// The calls and positive matches `left` over `env`, the first that can run in turn (each way it holds a branch),
    /// then the negations, comparisons and negated matches tested: each way the head's row, a derivation. None where
    /// one never has its operands bound.
    fn settle(&self, left: &[&Lit], env: &mut BTreeMap<String, i64>, reads: &[(String, Vec<i64>)], out: &mut Vec<Derivation>) {
        let (r, db, empty, texts) = (self.r, self.db, self.empty, self.texts);
        let vars = r.vars();
        for (k, l) in left.iter().enumerate() {
            let ways = match l {
                Lit::Call { f, args, out: o } => call_one(*f, args, o, env, texts),
                _ => match_one(l, env, &vars, texts),
            };
            let Settle::Ways(ways) = ways else { continue };
            let rest: Vec<&Lit> = left[..k].iter().chain(&left[k + 1..]).copied().collect();
            for binds in ways {
                let mut env = env.clone();
                env.extend(binds);
                self.settle(&rest, &mut env, reads, out);
            }
            return;
        }
        if !left.is_empty() {
            return;
        }
        let env = &*env;
        let value = |t: &Term, env: &BTreeMap<String, i64>| match t {
            Term::Var(v) => env.get(v).copied(),
            Term::Num(n) => Some(*n),
            Term::Str(s) => Some(texts.id(s)),
            Term::Wild => None,
        };
        let holds = r.body.iter().all(|l| match l {
            Lit::Atom { neg: false, .. } | Lit::Call { .. } | Lit::Match { neg: false, .. } => true,
            Lit::Atom { rel, args, neg: true } => !db.get(rel).unwrap_or(empty).iter().any(|row| matches(args, row, env, texts)),
            Lit::Cmp { a, op, b } => match (value(a, env), value(b, env)) {
                (Some(a), Some(b)) => op.holds(a, b),
                _ => false,
            },
            Lit::Match { neg: true, .. } => matches!(match_one(l, env, &vars, texts), Settle::Ways(w) if w.is_empty()),
        });
        if holds {
            let row: Option<Vec<i64>> = r.args.iter().map(|t| value(t, env)).collect();
            out.push((row.expect("a head of bound variables and numbers"), reads.to_vec()));
        }
    }

    fn walk(&self, i: usize, env: &mut BTreeMap<String, i64>, reads: &mut Vec<(String, Vec<i64>)>, out: &mut Vec<Derivation>) {
        let (r, db, atoms, empty, texts) = (self.r, self.db, self.atoms, self.empty, self.texts);
        if i == atoms.len() {
            let left: Vec<&Lit> = r.body.iter().filter(|l| matches!(l, Lit::Call { .. } | Lit::Match { neg: false, .. })).collect();
            self.settle(&left, &mut env.clone(), reads, out);
            return;
        }
        let (rel, args) = atoms[i];
        for row in db.get(rel.as_str()).unwrap_or(empty) {
            if row.len() != args.len() || !matches(args, row, env, texts) {
                continue;
            }
            let bound: Vec<String> = args
                .iter()
                .zip(row)
                .filter_map(|(t, &v)| match t {
                    Term::Var(x) if !env.contains_key(x) => {
                        env.insert(x.clone(), v);
                        Some(x.clone())
                    }
                    _ => None,
                })
                .collect();
            // A variable repeated in the atom: bound by its first place, tested at the others.
            if matches(args, row, env, texts) {
                reads.push((rel.clone(), row.clone()));
                self.walk(i + 1, env, reads, out);
                reads.pop();
            }
            for x in bound {
                env.remove(&x);
            }
        }
    }
}

/// Whether `row` agrees with `args` under `env`: each bound variable, number and text (its id) equal, the rest anything.
fn matches(args: &[Term], row: &[i64], env: &BTreeMap<String, i64>, texts: &dyn Texts) -> bool {
    args.len() == row.len()
        && args.iter().zip(row).all(|(t, &v)| match t {
            Term::Var(x) => env.get(x).is_none_or(|&b| b == v),
            Term::Num(n) => *n == v,
            Term::Str(s) => texts.id(s) == v,
            Term::Wild => true,
        })
}
