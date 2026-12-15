//! The content-keyed column types (decision 0103 §3): `tape`, `digest` and `blob`. Each holds a value named by its
//! content, so unlike a node it can be exported from a phase and kept. Each is stored as a symbol, so the engine sees
//! `sym`; the type is checked here, before lowering: a variable that stands in a column of one of them stands in no
//! column of another type (a symbol, number, node, or another content type).
//!
//! - `tape`: the content key of a parsed text (`@parse`, `parse_of`, `tape_of`), stored as tapes always were (a
//!   symbol: an atom over atoms).
//! - `digest`: a 32-byte content hash, stored as its 64 hex digits (what `@sha256` and `@tree_digest_hex` give;
//!   `@tree_digest` is a digest's 64-bit value, a number).
//! - `blob`: an opaque payload a native step makes (a compiled plan, a matcher, a device model), stored as the
//!   content key of its bytes in the store's objects, as a tape is.
//!
//! ```text
//! .decl ann_tree(s: symbol, v: symbol, t: tape)
//! ann_tree(s, v, t) :- ann_key(s, v), parse_of(s, "annotation", t).     t is a tape on both sides
//! ```

use rerail_blocks::vector::Vector;
use std::collections::{BTreeMap, BTreeSet};

use super::clause::{At, L, LitAt, Reads, T};
use super::from_tape::{RrFile, S, Statements, Stmt};
use super::tape::Field;
use crate::code_rule_dsl::logic::front::Error;

/// The content-keyed types: a variable in a column of one of them is refused in a column of any other type.
const CONTENT: [&str; 3] = ["tape", "digest", "blob"];

/// The types a content-keyed value is not, besides the other content types.
const OTHER: [&str; 11] = ["symbol", "sym", "number", "int", "unsigned", "float", "node", "line", "match", "token", "place"];

/// The relations of `core.rerail` with a tape column, and their columns' types.
const BUILT_IN: &[(&str, &[&str])] = &[
    ("sub_tape", &["node", "symbol", "tape"]),
    ("tape_of", &["number", "tape"]),
    ("parse_of", &["symbol", "symbol", "tape"]),
    ("unparse_of", &["tape", "symbol"]),
    ("splice_of", &["tape", "node", "tape", "tape"]),
];

/// A relation of `core.rerail`'s tape columns.
pub(super) fn tape_columns(rel: &str) -> Vector<usize> {
    BUILT_IN.iter().filter(|(r, _)| *r == rel).flat_map(|(_, cols)| cols.iter().enumerate().filter(|(_, t)| **t == "tape").map(|(i, _)| i)).collect()
}

/// The tape operations' functors: which arguments are tapes, and whether the result is.
fn functor(name: &str) -> Option<(&'static [usize], bool)> {
    match name {
        "parse" => Some((&[], true)),
        "unparse" => Some((&[0], false)),
        "splice" => Some((&[0, 2], true)),
        _ => None,
    }
}

/// Each variable's types in one clause, as its columns and functors give them; the clause read off file .0.
struct Seen<'f>(&'f RrFile, BTreeMap<String, BTreeSet<String>>);

impl Seen<'_> {
    fn add(&mut self, v: &str, t: &str) {
        self.1.entry(v.to_owned()).or_default().insert(t.to_owned());
    }
    fn args(&mut self, cols: Option<&[String]>, args: &[At]) {
        for (i, a) in args.iter().enumerate() {
            match self.0.tv(a) {
                T::Var(v) => {
                    if let Some(t) = cols.and_then(|c| c.get(i)) {
                        self.add(&v, t);
                    }
                }
                _ => self.term(a),
            }
        }
    }
    fn args_static(&mut self, cols: &[&str], args: &[At]) {
        for (i, a) in args.iter().enumerate() {
            match self.0.tv(a) {
                T::Var(v) => {
                    if let Some(&t) = cols.get(i) {
                        self.add(&v, t);
                    }
                }
                _ => self.term(a),
            }
        }
    }
    fn term(&mut self, t: &At) {
        match self.0.tv(t) {
            T::Call { name, args, functor: true } if let Some((tapes, _)) = functor(&name) => {
                for (i, a) in args.iter().enumerate() {
                    match self.0.tv(a) {
                        T::Var(v) if tapes.contains(&i) => self.add(&v, "tape"),
                        _ => self.term(a),
                    }
                }
            }
            T::Call { args, .. } => args.iter().for_each(|a| self.term(a)),
            T::Bin { l, r, .. } => {
                self.term(&l);
                self.term(&r);
            }
            T::Named(_, t) => self.term(&t),
            _ => {}
        }
    }
}

/// The relations' declared column types, then each clause's variables: an error at the first variable that is of a
/// content-keyed type and of another type.
pub(super) fn check(statements: &Statements) -> Result<(), Error> {
    check_in(statements, &BTreeMap::new())
}

/// `check`, with the column types `given` declares besides the statements' own (a module's includes').
pub(super) fn check_in(statements: &Statements, given: &BTreeMap<String, Vec<String>>) -> Result<(), Error> {
    let mut own_decls: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for s in statements.iter().filter(|s| matches!(s.what(), Some(S::Decl(_)))) {
        let (t, n) = s.tape();
        if let Ok((name, cols, _)) = t.decl(n) {
            own_decls.insert(name, cols.into_iter().map(|(_, t)| t).collect());
        }
    }
    let check_args = |seen: &mut Seen<'_>, rel: &str, args: &[At]| {
        if let Some(cols) = own_decls.get(rel).or_else(|| given.get(rel)) {
            seen.args(Some(cols.as_slice()), args);
        } else if let Some(&(_, cols)) = BUILT_IN.iter().find(|&&(r, _)| r == rel) {
            seen.args_static(cols, args);
        } else {
            seen.args(None, args);
        }
    };
    for s in statements.iter().filter(|s| s.what() == Some(S::Clause)) {
        let (f, n) = (s.file(), s.node());
        f.check_clause(n)?;
        let line = s.line();
        let mut seen = Seen(f, BTreeMap::new());
        for h in f.heads_at(n) {
            check_args(&mut seen, &h.rel, &h.args);
        }
        let mut stack: Vec<LitAt> = f.tape().get(n, Field::Body).map_or_else(Vec::new, |b| f.body_at(b, 0));
        while let Some(l) = stack.pop() {
            match f.lit(&l) {
                L::Atom { rel, args, .. } => check_args(&mut seen, &rel, &args),
                L::Group { alts, .. } => stack.extend(alts.into_iter().flatten()),
                L::Cmp { l, op, r } => {
                    // `t = @parse(…)`: t is a tape.
                    for (a, b) in [(&l, &r), (&r, &l)] {
                        if op == "="
                            && let (T::Var(v), T::Call { name, functor: true, .. }) = (f.tv(a), f.tv(b))
                            && functor(&name).is_some_and(|(_, tape)| tape)
                        {
                            seen.add(&v, "tape");
                        }
                    }
                    seen.term(&l);
                    seen.term(&r);
                }
                L::Pattern { subject, .. } => seen.term(&subject),
            }
        }
        for (v, types) in &seen.1 {
            for content in CONTENT.iter().filter(|c| types.contains(**c)) {
                if let Some(other) = types.iter().find(|t| t.as_str() != *content && (OTHER.contains(&t.as_str()) || CONTENT.contains(&t.as_str()))) {
                    return Err(Error::Syntax(format!("line {line}: {v} is a {content} in one column and a {other} in another: declare the column `{content}`")));
                }
            }
        }
    }
    Ok(())
}

// cratify: `tests` is rerail-logic's (it mounts it)
