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
//! - A `cross_file` or `staged` relation holds no place (RR321), but a finding its own (`at`), which is the finding's.
//! - A per-file rule (its head neither) reads no `cross_file` relation that is not `staged` (RR322).
//! - A per-file rule joins none of the run's relations of no document (the repository's facts, a load's answer) with a
//!   document's rows: theirs lie in the cross part alone (RR323). One read with the run's values alone is a run
//!   constant, folded before the program. A rule that reads one is declared `cross_file`, and its other reads are
//!   then the cross part's, checked as RR320 checks them: the request the lowering derives from what binds an
//!   answer's path is asked there. A staged relation's rule that reads one is its stage's cross part.
//! - A per-file rule is over one document (rule 2): one whose reads name two documents, by `doc` columns no place
//!   ties (`key(q) :- imp(_, q), defined(_, q)`), is read at one, and a pair across files is a `cross_file`
//!   relation's (RR303). A pair of one file's nodes (`e(x, y) :- s(x), s(y)`) names no document and is one file's.
//! - A staged relation's rule its stage runs per document (it reads a document's rows, and neither a cross-file
//!   relation that is not staged nor the run's) names that document by a declared `doc` column (RR326).
//! - A per-file rule that binds no document (no positive read of a document's rows) is evaluated at each document:
//!   a negation or an aggregate of a document's relation there asks of one document's rows (`VMI001(s) :-
//!   vmi_expected(s), !vmi_seen(s)`). The relation of every file's rows is declared `cross_file staged` (RR324).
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

/// core's functions of strings and the run's options and keyed settings (`.keyed`): read beside every file.
const FUNCTIONS: &[&str] = &["parse_of", "unparse_of", "splice_of", "split_dot"];

/// The relations core declares `.keyed` (the settings read beside every file, decision 0665).
fn keyed() -> &'static BTreeSet<String> {
    static KEYED: std::sync::LazyLock<BTreeSet<String>> = std::sync::LazyLock::new(|| {
        let mut out = BTreeSet::new();
        let mut on = false;
        for line in CORE.lines() {
            if line.starts_with(".keyed ") {
                on = true;
            } else if !line.starts_with(char::is_whitespace) {
                on = false;
            }
            if on {
                let items = line.trim_start_matches(".keyed").split(',');
                out.extend(items.filter_map(|i| i.split_whitespace().next()).map(str::to_owned));
            }
        }
        out
    });
    &KEYED
}

/// The run's relations of no document (the lints' `dc_run`): the repository's facts and a load's answers (the file
/// system's, the engine's, each language's, `loaded`), but the options, the keyed settings and the functions of
/// strings, which are read beside every file.
pub fn the_runs(r: &str) -> bool {
    let answer = r == "loaded" || super::lower::WORLD.iter().any(|&(a, _)| a == r);
    answer || (THE_RUNS.contains(&r) && !matches!(r, "option" | "option_item") && !keyed().contains(r) && !FUNCTIONS.contains(&r))
}

/// core.rerail's searches of the graphs they are given, no document's rows (`packs/rr`'s `dc_function`).
const GRAPH_SEARCHES: [&str; 2] = ["dfs_first", "dfs_first_memo"];

/// A document's own facts (the lints' `dc_base`): core.rerail's relations with a `doc` column or a place's, but the
/// run's (`THE_RUNS`) and the graph searches (`GRAPH_SEARCHES`). One a rule of the program derives is not (checked
/// where it is read).
fn base() -> &'static BTreeSet<String> {
    static BASE: std::sync::LazyLock<BTreeSet<String>> = std::sync::LazyLock::new(|| {
        let mut out = BTreeSet::new();
        for line in CORE.lines() {
            let Some(rest) = line.strip_prefix(".decl ") else { continue };
            let Some((name, cols)) = rest.split_once('(') else { continue };
            let cols = cols.split(')').next().unwrap_or("");
            let typed = cols.split(',').filter_map(|c| c.split_once(':')).map(|(_, t)| t.split_whitespace().next().unwrap_or(""));
            let name = name.trim();
            // A search of the graphs it is given (`dfs_first(r, hit, first, edge, target)` over `edge` and `target`): its
            // rows are those relations', no document's.
            let typed: Vec<&str> = typed.collect();
            if typed.iter().any(|t| *t == "doc" || super::place_type::is_place(t)) && !GRAPH_SEARCHES.contains(&name) && !THE_RUNS.contains(&name) {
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
    atoms: Vec<Atom>,
    /// The variables an equality of a binding place joins (`k = x`).
    eqs: Vec<(String, String)>,
}

/// An atom of a clause's body: its relation, the variable in each column (`None` for any other term), whether it binds
/// (positive, under no negation or aggregate) and whether it is the body's own (in no group).
/// core's relations that link a host's node to another document a guest's or a tape value's (decision 0431), each
/// with its column of the other document's node or document, as `preparation::doc_key` reads them.
const LINKS: [(&str, usize); 4] = [("parsed", 2), ("guest_of", 0), ("guest_place", 0), ("tape_of", 0)];

struct Atom {
    rel: String,
    vars: Vec<Option<String>>,
    binds: bool,
    top: bool,
}

/// Program `statements`' breaks of rules 3 and 4, refused: each, with its line, its code and the rewrite. A module's
/// includes held once give it their relations' columns as written (`given`) and their qualifiers (`seeded`).
pub(super) fn check_in(statements: &Statements, given: &BTreeMap<String, Vec<String>>, seeded: &BTreeMap<String, BTreeSet<String>>) -> Result<(), Error> {
    // core.rerail's qualifiers (`load`'s `cross_file`) are a program's through its statements (an `#include` read
    // inline) or its seeds (core held once): a program that declares a relation of core's name alone has its own.
    // Layer the module's own qualifiers and declarations over `seeded`/`given` without cloning the scope maps.
    let mut own_quals: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut own_cols: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut callable: BTreeSet<String> = BTreeSet::new();
    // The requests an `.answer` answers (`c_pp_file_req`, `rr_file_req`): asked where what binds them lies.
    let mut requests: BTreeSet<String> = BTreeSet::new();
    // The findings (`.violation`s): each one's own place, its `at`, is the finding's, which crosses with it (0677).
    let mut findings: BTreeSet<String> = BTreeSet::new();
    for s in statements.iter() {
        let (t, n) = s.tape();
        match s.what() {
            Some(S::Setting { key: "callable", text }) => callable.extend(text.split_whitespace().next().map(str::to_owned)),
            Some(S::Setting { key: "answer", text }) => requests.extend(text.split_whitespace().next().map(str::to_owned)),
            Some(S::Decl(_)) => {
                if let Ok((name, c, words)) = t.decl(n) {
                    if !words.is_empty() {
                        own_quals.entry(name.clone()).or_default().extend(words);
                    }
                    own_cols.insert(name, c.into_iter().map(|(_, t)| t).collect());
                }
            }
            Some(S::Violation(_)) => {
                if let Ok((name, c, _)) = t.violation(n) {
                    // `cross_file` (decision 0729 rule 3): its findings are the run's, as a `.decl`'s qualifier says.
                    let mods: Vec<String> = t.all(n, Field::Modifier).map(|m| t.text(m).to_owned()).collect();
                    if !mods.is_empty() {
                        own_quals.entry(name.clone()).or_default().extend(mods);
                    }
                    findings.insert(name.clone());
                    own_cols.insert(name, c.into_iter().map(|(_, t)| t).collect());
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
        atoms(f, body.clone(), &mut read, &mut named);
        let (mut each, mut eqs) = (Vec::new(), Vec::new());
        atoms_of(f, body, &mut each, &mut eqs);
        clauses.push(Clause { line: s.line(), heads: f.heads_at(n).into_iter().map(|h| h.rel).collect(), read, named, atoms: each, eqs });
    }
    let col_of = |r: &str| own_cols.get(r).or_else(|| given.get(r));
    let has = |r: &str, q: &str| {
        own_quals.get(r).is_some_and(|w| w.contains(q))
            || seeded.get(r).is_some_and(|w| w.contains(q))
    };
    let cross = |r: &str| has(r, "cross_file") && !has(r, "staged");
    let routed = |r: &str| has(r, "cross_file") || has(r, "staged");
    let derived: BTreeSet<&str> = clauses.iter().flat_map(|c| c.heads.iter().map(String::as_str)).collect();
    // A helper the lowering lifts out of a cross-file rule (an aggregate's body, `rr_h_agg_…`, and the demand that
    // bounds it, `rr_demand_agg_…`) is part of that rule: made in the cross part, its reads checked as its reader's,
    // and itself no per-file relation it reads. A request's rules are asked in the cross part's fixpoint (`is_request`,
    // as the split places them): the context a request's rule reads (`rr_h_ctx_…`, of a `cross_file` reader's
    // `c_include`) is lifted with it.
    let mut lifted: BTreeSet<&str> = BTreeSet::new();
    loop {
        let before = lifted.len();
        let more: Vec<&str> = clauses
            .iter()
            .filter(|c| c.heads.iter().any(|h| cross(h) || super::lower::is_request(h) || lifted.contains(h.as_str())))
            .flat_map(|c| c.read.iter().chain(c.named.iter()).map(String::as_str))
            .filter(|r| (r.starts_with("rr_h_") || r.starts_with("rr_demand_")) && derived.contains(r))
            .collect();
        lifted.extend(more);
        // And the other way: a helper or a request the lowering makes of a cross-file rule's ask, which reads that
        // rule's relation or another lifted one, is asked in its cross part. `seen(h) :- seen(p), c_include(p, …)`
        // asks `c_pp_file_req(p)` through a context helper that reads `seen`: neither is a per-file relation.
        let asked: Vec<&str> = clauses
            .iter()
            .filter(|c| c.read.iter().chain(c.named.iter()).any(|r| cross(r) || lifted.contains(r.as_str())))
            .flat_map(|c| c.heads.iter().map(String::as_str))
            .filter(|h| h.starts_with("rr_h_") || h.starts_with("rr_demand_") || requests.contains(*h))
            .collect();
        lifted.extend(asked);
        if lifted.len() == before {
            break;
        }
    }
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
    // A lowered program printed and read again (a handed or combined one) holds no `.violation`: a finding is its
    // relation, its places (`rr_place_<finding>`, under a combined run's prefix too) and the lowering's `violation`
    // rules over them. A relation with places is a finding, its `at` its own; and the `violation` rule of a `cross_file`
    // finding, reading its places, is that finding's, the cross part's, as when it was written (decision 0729 rule 3).
    fn unprefixed(r: &str) -> (&str, &str) {
        match r.split_once('_') {
            Some((p, rest)) if p.len() > 1 && p.starts_with('p') && p[1..].bytes().all(|b| b.is_ascii_digit()) => (&r[..p.len() + 1], rest),
            _ => ("", r),
        }
    }
    let places_of = |r: &str| -> Option<String> {
        let (prefix, rest) = unprefixed(r);
        rest.strip_prefix("rr_place_").map(|f| format!("{prefix}{f}"))
    };
    let lowered: Vec<String> = own_cols
        .keys()
        .chain(given.keys())
        .map(String::as_str)
        .chain(derived.iter().copied())
        .filter(|r| r.contains("rr_place_"))
        .filter_map(places_of)
        .filter(|f| col_of(f).is_some())
        .collect();
    findings.extend(lowered);
    let finding_rule = |h: &str, r: &str| unprefixed(h).1 == "violation" && places_of(r).is_some_and(|f| findings.contains(&f));
    let mut found: Vec<String> = Vec::new();
    for (r, c) in own_cols.iter().chain(given.iter().filter(|(r, _)| !own_cols.contains_key(*r))) {
        if routed(r)
            && let Some(t) = c.iter().skip(usize::from(findings.contains(r))).find(|t| super::place_type::is_place(t))
        {
            found.push(format!("RR321: `{r}` is declared cross-file or staged and holds a `{t}` column: no node, line, match or token crosses (decisions 0677, 0727). Hand on a symbol, a document key or a node path"));
        }
    }
    // A relation declared a setting (`setting`, `keyed`, `by_path`, decision 0710) is read beside every file, as a
    // `.keyed` relation is, not the cross part's alone.
    let setting = |r: &str| {
        let is_setting = |w: &BTreeSet<String>| crate::code_rule_dsl::logic::front::Setting::of(w.iter().map(String::as_str)).is_some();
        own_quals.get(r).is_some_and(is_setting) || seeded.get(r).is_some_and(is_setting)
    };
    let run = |r: &str| the_runs(r) && !derived.contains(r) && !setting(r);
    // A read of a document's rows in a file: a base relation's, or a per-file relation's that holds them.
    let doc_rows = |r: &str| (base().contains(r) && !derived.contains(r)) || (rows.contains(r) && !routed(r));
    // A read the program does not declare is core.rerail's as written: a print writes an engine read by its typed name
    // (`place_document` for `docof`, `place_type::printed_name`), and declares the engine's.
    let typed = |r: &str, i: usize| match col_of(r) {
        Some(c) => c.get(i).map(String::as_str),
        None => super::place_type::core_column_type(r, i),
    };
    // The documents the body's reads name: each binding read's place and `doc` variables are one document's,
    // and so are two variables an equality joins (`k = x`), in a group too. A read of a document's rows that
    // names one by a `doc` column is in the document of its variables, or of its own where it has none
    // (`imp(_, q)`).
    let places = |a: &Atom| -> Vec<String> {
        a.vars.iter().enumerate().filter(|(i, _)| typed(&a.rel, *i).is_some_and(|t| t == "doc" || super::place_type::is_place(t))).filter_map(|(_, v)| v.clone()).collect()
    };
    // Each document a clause's reads name, by the relation that names it (RR303; RR326: a clause naming two is the
    // stage's cross part as written, as `phases::stage`'s `one_document` places it). Also tracks any binding top-level
    // place-column read (`node`/`line`/`match`/`token`/`place`) whose document group is untied to the clause's `doc`
    // column(s) (`untied_place`): e.g. `doc(d, p, _), project(o, ...)` without `docof(o, d)`, which silently joins
    // rows from different files within whichever chunk they share.
    let named_documents_and_untied = |c: &Clause| -> (BTreeMap<String, String>, Option<String>) {
        let mut root: BTreeMap<String, String> = BTreeMap::new();
        fn find(root: &mut BTreeMap<String, String>, x: &str) -> String {
            let mut x = x.to_owned();
            while let Some(p) = root.get(&x).filter(|p| **p != x).cloned() {
                x = p;
            }
            x
        }
        let tie = |root: &mut BTreeMap<String, String>, x: &str, y: &str| {
            let (a, b) = (find(root, x), find(root, y));
            if a != b {
                root.insert(a, b);
            }
        };
        for a in c.atoms.iter().filter(|a| a.binds) {
            let vs = places(a);
            for w in vs.windows(2) {
                tie(&mut root, &w[0], &w[1]);
            }
        }
        for (x, y) in &c.eqs {
            tie(&mut root, x, y);
        }
        // A guest's or a tape value's document, reached from the host's node through a link: one the host's part
        // holds, which ties nothing and is no second document of the rule (`doc_key`'s links, decision 0431).
        let mut foreign: BTreeSet<String> =
            c.atoms.iter().filter(|a| a.binds).filter_map(|a| LINKS.iter().find(|(n, _)| *n == a.rel).and_then(|&(_, i)| a.vars.get(i).cloned().flatten())).collect();
        loop {
            let before = foreign.len();
            for a in c.atoms.iter().filter(|a| a.binds && !LINKS.iter().any(|(n, _)| *n == a.rel)) {
                let vs = places(a);
                if vs.iter().any(|x| foreign.contains(x)) {
                    foreign.extend(vs);
                }
            }
            if foreign.len() == before {
                break;
            }
        }
        let named_doc = |a: &Atom| col_of(&a.rel).is_some_and(|t| t.iter().any(|t| t == "doc"));
        let has_place_col = |a: &Atom| (0..a.vars.len()).any(|i| typed(&a.rel, i).is_some_and(super::place_type::is_place));
        let mut docs: BTreeMap<String, String> = BTreeMap::new();
        for (i, a) in c.atoms.iter().enumerate().filter(|(_, a)| a.binds && a.top && doc_rows(&a.rel) && named_doc(a) && !places(a).iter().any(|x| foreign.contains(x))) {
            let k = places(a).first().map_or_else(|| format!("#{i}"), |x| find(&mut root, x));
            docs.entry(k).or_insert_with(|| a.rel.clone());
        }
        let untied_place = if docs.is_empty() {
            None
        } else {
            c.atoms
                .iter()
                .filter(|a| a.binds && a.top && doc_rows(&a.rel) && !named_doc(a) && has_place_col(a))
                .find_map(|a| {
                    let vs = places(a);
                    if vs.iter().any(|x| foreign.contains(x)) {
                        return None;
                    }
                    let tied = vs.iter().any(|x| docs.contains_key(&find(&mut root, x)));
                    (!tied).then(|| a.rel.clone())
                })
        };
        (docs, untied_place)
    };
    let named_documents = |c: &Clause| named_documents_and_untied(c).0;
    for c in &clauses {
        for h in c.heads.iter().filter(|h| !routed(h) && !lifted.contains(h.as_str())) {
            // Read with a document's rows: one read with the run's values alone is a run constant, folded before the
            // program (decision 0094 §6), and read anywhere.
            let with_rows = c.atoms.iter().any(|a| doc_rows(&a.rel));
            for r in c.read.iter().filter(|r| run(r) && with_rows) {
                found.push(format!("line {}: RR323: `{h}`, a per-file relation, reads `{r}`, the run's relation of no document, whose rows lie in the cross part alone: declare `{h}` `cross_file` (decision 0729 rule 3)", c.line));
            }
            let (docs, untied_place) = named_documents_and_untied(c);
            if docs.len() > 1 {
                let names: Vec<&str> = docs.values().map(String::as_str).collect();
                found.push(format!("line {}: RR303: `{h}`, a per-file relation, names two documents (`{}` and `{}`, by `doc` columns no place ties): a per-file rule is read at one document (rule 2). Tie them, or declare `{h}` `cross_file` for a pair across files (decision 0729)", c.line, names[0], names[1]));
            } else if let (Some(doc_rel), Some(place_rel)) = (docs.values().next(), untied_place) {
                found.push(format!("line {}: RR303: `{h}`, a per-file relation, joins `{doc_rel}` (by a `doc` column) with `{place_rel}` (by a place column) with no `docof` tying them to one document: a per-file rule is read at one document (rule 2). Tie them with `docof`, or pass the other file's facts through a `cross_file staged` relation (decision 0729)", c.line));
            }
            // A negation or an aggregate of a document's rows that holds no place or document variable asks of the
            // document the rule is evaluated at: where no positive read binds one, at each (rule 2).
            let binds = c.atoms.iter().any(|a| a.binds && (doc_rows(&a.rel) || !places(a).is_empty())) || c.eqs.iter().any(|(x, _)| x == PATTERN);
            // The lowering's own scope drop (`!rr_scope_drop(p)`, under a combined run's prefix too) is read at the
            // finding's path, a document's: a finding of the run is written once, reading it at that document
            // (`doc_key`'s run-level rule). A lowered program printed and read again holds it as a rule of its own.
            let scope_drop = |r: &str| r == "rr_scope_drop" || r.split_once('_').is_some_and(|(p, rest)| p.len() > 1 && p.starts_with('p') && p[1..].bytes().all(|b| b.is_ascii_digit()) && rest == "rr_scope_drop");
            if !binds {
                for a in c.atoms.iter().filter(|a| !a.binds && doc_rows(&a.rel) && places(a).is_empty() && !scope_drop(&a.rel)) {
                    found.push(format!("line {}: RR324: `{h}`, a per-file relation, binds no document and negates or aggregates `{}`, a document's relation: evaluated at each document (rule 2), it asks of one document's rows. Declare `{}` `cross_file staged` for every file's rows (with a `doc` column where each row is one document's, read at `_`: RR326), or bind the rule's document (decision 0729)", c.line, a.rel, a.rel));
                }
            }
        }
    }
    // A staged relation's rule its stage runs per document (it reads a document's rows, and no cross-file relation that
    // is not staged nor the run's) names that document by a declared `doc` column (RR326): its rows are each file's,
    // kept with the file, and nothing infers where they lie.
    let has_doc = |r: &str| col_of(r).is_some_and(|c| c.iter().any(|t| t == "doc"));
    // Every file's rows, named by no document: a cross-file relation, staged or not (`pc_mans` through a class's bases,
    // read by its own recursive rule), unless a `doc` column names each row's (one document's, as RR326 asks).
    let every_file = |r: &str| cross(r) || (has(r, "cross_file") && !has_doc(r));
    for c in &clauses {
        // A clause naming two documents' rows (`used(q) :- imp_at(_, q), def_at(_, q)`) is cross-file as written; so is
        // one whose group reads a document's relation at `_` beside its own read (`known(x) :- named(_, x), n = count :
        // { named(_, x) }, n = 1`: every file's rows), as `phases::stage`'s `one_document` places them.
        let every_doc = c.atoms.iter().filter(|a| !a.top && doc_rows(&a.rel) && has_doc(&a.rel) && places(a).is_empty()).count();
        // The run's relation read at `_` alone (`dir_entry(_, _, _)`: is there any entry) is the run's rows too,
        // which lie in the cross part alone.
        let stage_cross = c.named.iter().any(|r| every_file(r) || run(r)) || named_documents(c).len() + every_doc > 1;
        let per_document = c.atoms.iter().any(|a| a.binds && doc_rows(&a.rel)) || c.eqs.iter().any(|(x, _)| x == PATTERN);
        // A `.callable` relation is answered per call from its file's own relations: it reads no `docof`.
        for h in c.heads.iter().filter(|h| has(h, "staged") && !lifted.contains(h.as_str()) && !callable.contains(h.as_str()) && !has_doc(h)) {
            if !stage_cross && per_document {
                found.push(format!("line {}: RR326: `{h}`, a staged relation, is made per document (its rule reads a document's rows, and no cross-file relation): declare a `doc` column on it and fill it from `docof` or `doc`, and read it at `_` where every file's rows are asked — or gather the per-file rows in a non-staged `cross_file` relation first and have `{h}` read that (decision 0729)", c.line));
            }
        }
    }
    for c in &clauses {
        for h in &c.heads {
            // The stage's cross part: a staged head's rule that reads a cross-file relation, or the run's.
            let of_cross = cross(h) || lifted.contains(h.as_str()) || (has(h, "staged") && (c.named.iter().any(|r| cross(r)) || c.read.iter().any(|r| run(r))));
            for r in &c.read {
                if of_cross && base().contains(r) && !derived.contains(r.as_str()) {
                    found.push(format!("line {}: RR301: `{h}`, a cross-file relation, reads the base relation `{r}`: the cross part reads none (decision 0727). Read the document's facts in its file's own rules and join what they derive", c.line));
                } else if of_cross && !routed(r) && !lifted.contains(r.as_str()) && !callable.contains(r) && rows.contains(r.as_str()) && !col_of(r).is_some_and(|c| c.iter().any(|t| t == "doc")) {
                    found.push(format!("line {}: RR320: `{h}`, a cross-file relation, reads `{r}`, a per-file relation whose rows name no document: declare a `doc` column on it and fill it from `docof` or `doc` (decision 0729)", c.line));
                } else if !routed(h) && !lifted.contains(h.as_str()) && cross(r) && !finding_rule(h, r) {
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

/// The atoms of `lits` (`Atom`), through groups, negations and aggregates, and the variables each binding equality
/// joins (`eqs`).
fn atoms_of<F: Reads>(f: &F, lits: Vec<LitAt>, out: &mut Vec<Atom>, eqs: &mut Vec<(String, String)>) {
    let mut stack: Vec<(LitAt, bool, bool)> = lits.into_iter().map(|l| (l, true, true)).collect();
    while let Some((l, binds, top)) = stack.pop() {
        let written = f.written_rel(&l);
        match f.lit(&l) {
            L::Atom { rel, args, neg } => {
                let vars = args.iter().map(|a| match f.tv(a) {
                    T::Var(x) if x != "_" => Some(x),
                    _ => None,
                });
                let vars = vars.collect();
                for a in &args {
                    if let T::Agg { body, .. } = f.tv(a) {
                        stack.extend(body.into_iter().map(|l| (l, false, false)));
                    }
                }
                out.push(Atom { rel: written.unwrap_or(rel), vars, binds: binds && !neg, top });
            }
            L::Group { alts, neg } => stack.extend(alts.into_iter().flatten().map(|l| (l, binds && !neg, false))),
            L::Cmp { l: a, op, r: b } => {
                // `x = y`, and `@doc(x) = @doc(y)` or `d = @doc(y)`: one document (as the engine ties them,
                // `upstream::same_document_ties`).
                let doc_of = |t: T| match t {
                    T::Call { name, functor: true, args } if name == "doc" && args.len() == 1 => match f.tv(&args[0]) {
                        T::Var(x) if x != "_" => Some(x),
                        _ => None,
                    },
                    T::Var(x) if x != "_" => Some(x),
                    _ => None,
                };
                if let (true, "=", T::Var(x), T::Var(y)) = (binds, op, f.tv(&a), f.tv(&b)) {
                    eqs.push((x, y));
                } else if let (true, "=", Some(x), Some(y)) = (binds, op, doc_of(f.tv(&a)), doc_of(f.tv(&b))) {
                    eqs.push((x, y));
                }
                for t in [&a, &b] {
                    if let T::Agg { body, .. } = f.tv(t) {
                        stack.extend(body.into_iter().map(|l| (l, false, false)));
                    }
                }
            }
            // A pattern of the tree binds its node, a node of the document the rule is read at.
            L::Pattern { .. } => {
                if binds {
                    eqs.push((PATTERN.to_owned(), PATTERN.to_owned()));
                }
            }
        }
    }
}

/// A clause's binding AST pattern, among its equalities (`atoms_of`): it binds a node of the rule's document.
const PATTERN: &str = "#pattern";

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
