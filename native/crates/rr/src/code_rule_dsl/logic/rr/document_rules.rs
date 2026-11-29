//! Decision 0729's rules 3 and 4, refused at load: what `packs/rr/rr-document-columns.rerail` (RR320–RR322) and
//! `rr-cross-part-reads-a-base-relation.rerail` (RR301) find in a rule file, the engine refuses in a program, naming
//! each break, the rule and the rewrite. Rule 1 (what binds a `doc` variable) is `place_type`'s.
//!
//! ```text
//! .decl imp(d: doc, m: symbol)                         per file, names its document
//! .decl dep(a: doc, b: doc) cross_file
//! dep(a, b) :- imp(a, m), mod_doc(b, m).               fine: both name their document
//! .decl named(m: symbol) cross_file staged             a relation of names a stage makes
//! named(m) :- imp(_, m).
//! UNUSED(i) :- kind(i, "import"), text(i, m), !named(m).   fine: a staged relation is a route into a file
//! ```
//!
//! - A rule is the cross part's when its head is declared `cross_file` and not `staged`, or its head is `staged` and
//!   it reads a `cross_file` relation that is not (the stage's cross part, decision 0709). Its reads of a per-file
//!   relation derived from a document's facts need a `doc` column (RR320), and of a base relation none (RR301).
//!   A `.callable` relation is read by an ask answered in the one file its bound columns or its router name: a route,
//!   as a staged relation is.
//! - A `cross_file` or `staged` relation holds no place (RR321).
//! - A per-file rule (its head neither) reads no `cross_file` relation that is not `staged` (RR322).
//!
//! A relation no rule derives is an input (a setting, an earlier phase's export), and one derived from inputs and
//! facts alone a run constant: each is read anywhere.

use std::collections::{BTreeMap, BTreeSet};

use super::clause::{L, LitAt, Reads, T};
use super::from_tape::{S, Statements};
use super::tape::Field;
use crate::code_rule_dsl::logic::front::Error;

const CORE: &str = include_str!("../../../../../../../docs/rule-syntax/lib/core.rerail");

/// core.rerail's relations that are the run's, not a document's: the repository's facts, the run's options, the
/// functions of strings (as the lints' `dc_setting` and `dc_function`).
const THE_RUNS: &[&str] = &[
    "git_root_repo",
    "git_root_view",
    "git_repository",
    "git_source_tree",
    "git_source_commit",
    "git_rev",
    "source_grammar_suffix",
    "source_grammar_registry",
    "source_tape_version",
    "file",
    "package",
    "package_export",
    "package_for",
    "package_field",
    "tsconfig",
    "tsconfig_for",
    "tsconfig_path",
    "option",
    "option_item",
    "signed_list",
    "input_error",
    "env",
    "parse_of",
    "unparse_of",
    "splice_of",
    "split_dot",
];

/// A document's own facts (the lints' `dc_base`): core.rerail's relations with a `doc` column or a place's, but the
/// run's (`THE_RUNS`). One a rule of the program derives is not (checked where it is read).
fn base() -> &'static BTreeSet<String> {
    static BASE: std::sync::LazyLock<BTreeSet<String>> = std::sync::LazyLock::new(|| {
        let mut out = BTreeSet::new();
        for line in CORE.lines() {
            let Some(rest) = line.strip_prefix(".decl ") else { continue };
            let Some((name, cols)) = rest.split_once('(') else { continue };
            let cols = cols.split(')').next().unwrap_or("");
            let typed = cols.split(',').filter_map(|c| c.split_once(':')).map(|(_, t)| t.split_whitespace().next().unwrap_or(""));
            let name = name.trim();
            if typed.into_iter().any(|t| t == "doc" || super::place_type::is_place(t)) && !THE_RUNS.contains(&name) {
                out.insert(name.to_owned());
            }
        }
        out
    });
    &BASE
}

/// A clause as the rules read it: its heads, the relations its body reads at a variable (`read`, positive, negated or
/// in an aggregate) and every relation it names (`named`).
struct Clause {
    line: usize,
    heads: Vec<String>,
    read: Vec<String>,
    named: BTreeSet<String>,
}

/// Program `statements`' breaks of rules 3 and 4, refused: each, with its line, its code and the rewrite. A module's
/// includes held once give it their relations' columns as written (`given`) and their qualifiers (`seeded`).
pub(super) fn check_in(statements: &Statements, given: &BTreeMap<String, Vec<String>>, seeded: &BTreeMap<String, BTreeSet<String>>) -> Result<(), Error> {
    // core.rerail's qualifiers (`load`'s `cross_file`) are a program's through its statements (an `#include` read
    // inline) or its seeds (core held once): a program that declares a relation of core's name alone has its own.
    let mut quals: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (r, q) in seeded {
        quals.entry(r.clone()).or_default().extend(q.iter().cloned());
    }
    let mut cols: BTreeMap<String, Vec<String>> = given.clone();
    let mut callable: BTreeSet<String> = BTreeSet::new();
    for s in statements.iter() {
        let (t, n) = s.tape();
        match s.what() {
            Some(S::Setting { key: "callable", text }) => callable.extend(text.split_whitespace().next().map(str::to_owned)),
            Some(S::Decl(_)) => {
                if let Ok((name, c, words)) = t.decl(n) {
                    quals.entry(name.clone()).or_default().extend(words);
                    cols.insert(name, c.into_iter().map(|(_, t)| t).collect());
                }
            }
            Some(S::Violation(_)) => {
                if let Ok((name, c, _)) = t.violation(n) {
                    quals.entry(name.clone()).or_default();
                    cols.insert(name, c.into_iter().map(|(_, t)| t).collect());
                }
            }
            _ => {}
        }
    }
    let mut clauses = Vec::new();
    for s in statements.iter().filter(|s| s.what() == Some(S::Clause)) {
        let (f, n) = (s.file().as_ref(), s.node());
        let body: Vec<LitAt> = f.tape().get(n, Field::Body).map_or_else(Vec::new, |b| f.body_at(b, 0));
        let (mut read, mut named) = (Vec::new(), BTreeSet::new());
        atoms(f, body, &mut read, &mut named);
        clauses.push(Clause { line: s.line(), heads: f.heads_at(n).into_iter().map(|h| h.rel).collect(), read, named });
    }
    let has = |r: &str, q: &str| quals.get(r).is_some_and(|w| w.contains(q));
    let cross = |r: &str| has(r, "cross_file") && !has(r, "staged");
    let routed = |r: &str| has(r, "cross_file") || has(r, "staged");
    let derived: BTreeSet<&str> = clauses.iter().flat_map(|c| c.heads.iter().map(String::as_str)).collect();
    // A per-file relation's rows are a document's when a rule of it reads a base relation, or another such relation
    // read in a file: to a fixed point. An input's and a run constant's are not.
    let mut rows: BTreeSet<&str> = BTreeSet::new();
    loop {
        let before = rows.len();
        for c in &clauses {
            if c.read.iter().any(|r| (base().contains(r) && !derived.contains(r.as_str())) || (rows.contains(r.as_str()) && !routed(r))) {
                rows.extend(c.heads.iter().map(String::as_str));
            }
        }
        if rows.len() == before {
            break;
        }
    }
    let mut found: Vec<String> = Vec::new();
    for (r, c) in &cols {
        if routed(r)
            && let Some(t) = c.iter().find(|t| super::place_type::is_place(t))
        {
            found.push(format!("RR321: `{r}` is declared cross-file or staged and holds a `{t}` column: no node, line, match or token crosses (decisions 0677, 0727). Hand on a symbol, a document key or a node path"));
        }
    }
    for c in &clauses {
        for h in &c.heads {
            // The stage's cross part: a staged head's rule that reads a cross-file relation.
            let of_cross = cross(h) || (has(h, "staged") && c.named.iter().any(|r| cross(r)));
            for r in &c.read {
                if of_cross && base().contains(r) && !derived.contains(r.as_str()) {
                    found.push(format!("line {}: RR301: `{h}`, a cross-file relation, reads the base relation `{r}`: the cross part reads none (decision 0727). Read the document's facts in its file's own rules and join what they derive", c.line));
                } else if of_cross && !routed(r) && !callable.contains(r) && rows.contains(r.as_str()) && !cols.get(r).is_some_and(|c| c.iter().any(|t| t == "doc")) {
                    found.push(format!("line {}: RR320: `{h}`, a cross-file relation, reads `{r}`, a per-file relation whose rows name no document: declare a `doc` column on it and fill it from `docof` or `doc` (decision 0729)", c.line));
                } else if !routed(h) && cross(r) {
                    found.push(format!("line {}: RR322: `{h}`, a per-file relation, reads `{r}`, a cross-file relation that is not staged: declare `{r}` `staged` (a relation of names a stage makes before the program) or `{h}` `cross_file` (decision 0729)", c.line));
                }
            }
        }
    }
    found.sort();
    found.dedup();
    match found.is_empty() {
        true => Ok(()),
        false => Err(Error::Syntax(format!("{} break(s) of decision 0729's rules (a relation names its document, and placement is declared):\n{}", found.len(), found.join("\n")))),
    }
}

/// The relations `lits` read at a variable (`read`) and every one they name (`named`), through groups, negations and
/// aggregates.
fn atoms<F: Reads>(f: &F, lits: Vec<LitAt>, read: &mut Vec<String>, named: &mut BTreeSet<String>) {
    let mut stack = lits;
    while let Some(l) = stack.pop() {
        let written = f.written_rel(&l);
        match f.lit(&l) {
            L::Atom { rel, args, .. } => {
                let rel = written.unwrap_or(rel);
                if args.iter().any(|a| matches!(f.tv(a), T::Var(_))) {
                    read.push(rel.clone());
                }
                for a in &args {
                    if let T::Agg { body, .. } = f.tv(a) {
                        stack.extend(body);
                    }
                }
                named.insert(rel);
            }
            L::Group { alts, .. } => stack.extend(alts.into_iter().flatten()),
            L::Cmp { l: a, r: b, .. } => {
                for t in [&a, &b] {
                    if let T::Agg { body, .. } = f.tv(t) {
                        stack.extend(body);
                    }
                }
            }
            L::Pattern { .. } => {}
        }
    }
}
