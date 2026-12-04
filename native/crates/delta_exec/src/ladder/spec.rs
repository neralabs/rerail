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

/// A body's literal: an atom (negated or not) or a comparison.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lit {
    Atom { rel: String, args: Vec<Term>, neg: bool },
    Cmp { a: Term, op: Op, b: Term },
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
                    Lit::Atom { rel, args, neg } => format!("{}{rel}({})", if *neg { "!" } else { "" }, args_text(args)),
                    Lit::Cmp { a, op, b } => format!("{a} {} {b}", op.text()),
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
            // A comparison has no parentheses; its operators tried longest first (`<=` before `<`, `!=` before `=`).
            if let Some(op) = [Op::Le, Op::Ge, Op::Ne, Op::Lt, Op::Gt, Op::Eq].into_iter().find(|o| !part.contains('(') && part.contains(o.text())) {
                let (a, b) = part.split_once(op.text()).expect("found");
                lits.push(Lit::Cmp { a: term(a.trim())?, op, b: term(b.trim())? });
            } else {
                let (neg, p) = match part.strip_prefix('!') {
                    Some(p) => (true, p.trim()),
                    None => (false, part),
                };
                let (rel, args) = atom(p)?;
                lits.push(Lit::Atom { rel, args, neg });
            }
        }
        rules.push(Rule { head: h, args, body: lits, shapes: Vec::new() });
    }
    Ok(Program { rules })
}

/// `text`'s parts split at the commas outside parentheses.
fn split_top(text: &str) -> Vec<&str> {
    let (mut depth, mut start, mut out) = (0, 0, Vec::new());
    for (i, c) in text.char_indices() {
        match c {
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
    let args = if inner.trim().is_empty() { Vec::new() } else { inner.split(',').map(|a| term(a.trim())).collect::<Result<_, _>>()? };
    Ok((rel.trim().to_string(), args))
}

fn term(text: &str) -> Result<Term, String> {
    if text == "_" {
        Ok(Term::Wild)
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
            r.body.iter().any(|l| matches!(l, Lit::Atom { args, neg: false, .. } if args.iter().any(|t| matches!(t, Term::Wild) || matches!(t, Term::Var(v) if !read.contains(v.as_str())))))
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
            let walk = |seed: Option<usize>| {
                let mut bound: BTreeSet<String> = vars(seed.map_or(&r.args, |s| atoms[s].0)).into_iter().collect();
                let mut left: Vec<&Vec<Term>> = atoms.iter().enumerate().filter(|&(i, (_, neg))| Some(i) != seed && !neg).map(|(_, (args, _))| *args).collect();
                while let Some(at) = left.iter().position(|args| args.iter().any(|t| matches!(t, Term::Num(_)) || matches!(t, Term::Var(v) if bound.contains(v)))) {
                    bound.extend(vars(left.swap_remove(at)));
                }
                left.is_empty()
            };
            let shared = read.contains(r.head.as_str()) && r.args.iter().any(|t| matches!(t, Term::Num(_)));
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

    /// The program over `inputs`: every stratum to its fixpoint, in order. Refuses a negation inside a cycle.
    pub fn eval(&self, inputs: &Db) -> Result<Eval, String> {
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
                    for (row, _) in derivations(r, &e.rows) {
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
                    for (row, _) in derivations(r, &e.rows) {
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
    pub fn witness(&self, rel: &str, row: &[i64], level: u32, db: &Db, levels: &BTreeMap<String, BTreeMap<Vec<i64>, u32>>) -> Option<Derivation> {
        let part = self.strata().into_iter().find(|s| s.contains(rel))?;
        self.rules.iter().filter(|r| r.head == rel).flat_map(|r| derivations(r, db)).find(|(h, reads)| {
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
/// negations and comparisons holding.
pub fn derivations(r: &Rule, db: &Db) -> Vec<Derivation> {
    let empty = BTreeSet::new();
    let atoms: Vec<(&String, &Vec<Term>)> = r.body.iter().filter_map(|l| if let Lit::Atom { rel, args, neg: false } = l { Some((rel, args)) } else { None }).collect();
    let mut out = Vec::new();
    let mut env: BTreeMap<String, i64> = BTreeMap::new();
    let mut reads: Vec<(String, Vec<i64>)> = Vec::new();
    walk(r, db, &atoms, 0, &mut env, &mut reads, &mut out, &empty);
    out
}

#[allow(clippy::too_many_arguments)]
fn walk(r: &Rule, db: &Db, atoms: &[(&String, &Vec<Term>)], i: usize, env: &mut BTreeMap<String, i64>, reads: &mut Vec<(String, Vec<i64>)>, out: &mut Vec<Derivation>, empty: &BTreeSet<Vec<i64>>) {
    if i == atoms.len() {
        let value = |t: &Term, env: &BTreeMap<String, i64>| match t {
            Term::Var(v) => env.get(v).copied(),
            Term::Num(n) => Some(*n),
            Term::Wild => None,
        };
        let holds = r.body.iter().all(|l| match l {
            Lit::Atom { neg: false, .. } => true,
            Lit::Atom { rel, args, neg: true } => !db.get(rel).unwrap_or(empty).iter().any(|row| matches(args, row, env)),
            Lit::Cmp { a, op, b } => match (value(a, env), value(b, env)) {
                (Some(a), Some(b)) => op.holds(a, b),
                _ => false,
            },
        });
        if holds {
            let row: Option<Vec<i64>> = r.args.iter().map(|t| value(t, env)).collect();
            out.push((row.expect("a head of bound variables and numbers"), reads.clone()));
        }
        return;
    }
    let (rel, args) = atoms[i];
    for row in db.get(rel.as_str()).unwrap_or(empty) {
        if row.len() != args.len() || !matches(args, row, env) {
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
        if matches(args, row, env) {
            reads.push((rel.clone(), row.clone()));
            walk(r, db, atoms, i + 1, env, reads, out, empty);
            reads.pop();
        }
        for x in bound {
            env.remove(&x);
        }
    }
}

/// Whether `row` agrees with `args` under `env`: each bound variable and number equal, the rest anything.
fn matches(args: &[Term], row: &[i64], env: &BTreeMap<String, i64>) -> bool {
    args.len() == row.len()
        && args.iter().zip(row).all(|(t, &v)| match t {
            Term::Var(x) => env.get(x).is_none_or(|&b| b == v),
            Term::Num(n) => *n == v,
            Term::Wild => true,
        })
}
