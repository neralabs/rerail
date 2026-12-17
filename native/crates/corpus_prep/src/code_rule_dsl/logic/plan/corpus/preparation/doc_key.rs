//! Decision 0729 rule 2: a per-file rule is evaluated over one document. A relation not declared `cross_file` (nor
//! `staged`) is per file, and its rows are each one document's, by construction: the rewrite (`DocKey`) keys it by its
//! document, so nothing infers where a rule's rows lie and nothing moves a relation for it.
//!
//! - Each per-file relation whose rows come from documents (`keyed`: its rules read a document's facts, or another
//!   such relation) is derived as `R_rr_dk(rr_dk, cols)`, its rows led by their document (a name
//!   `front::document_column` knows, so the split places what reads it by that column).
//! - In each of its rules the document is one variable, `rr_dk`: every keyed atom (positive, negated or aggregated)
//!   is read at it, and each group of the rule's document facts joined by their places (a node, a document column) is
//!   tied to it, once: a document column by `rr_dk` itself, a place by `docof(n, rr_dk)`. A rule that binds it by
//!   none of those reads `doc(rr_dk, _, _)`: its rows are each document's. So `e(x, y) :- s(x), s(y)` is a pair in
//!   one file, and `last(l) :- m = max k : { xs(k) }, …` is each file's last.
//! - A rule of another relation (a `cross_file` one, a run constant) reads a keyed relation at any document (`_`).
//! - A keyed relation that is read by its name from outside the rules (an output, an export, a part's, a native's or
//!   a gate's) stays, `R(cols) :- R_rr_dk(_, cols)`.

use crate::code_rule_dsl::logic::plan::fields::{Fields, FieldsData};
use crate::code_rule_dsl::logic::program_image::manager::{Cx, ProgramPass, ProgramW};
use crate::code_rule_dsl::logic::program_image::{AtomRef, CmpOp, Lit as L, Rewrite, RuleRef, Slot, T, TermRef, Version};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// The document variable of a keyed rule, and the column a keyed relation leads with.
pub const DOC: &str = "rr_dk";
/// core's relations that link a host's node to another document (decision 0431): each, and its column of the other
/// document's node or document (`None`: a tape, which names no document).
const LINKS: [(&str, Option<usize>); 5] = [("parsed", Some(2)), ("guest_of", Some(0)), ("guest_place", Some(0)), ("tape_of", Some(0)), ("sub_tape", None)];
/// Their host's node column, where they have one.
const HOSTS: [(&str, usize); 4] = [("parsed", 0), ("guest_of", 1), ("guest_place", 1), ("sub_tape", 0)];
/// The names a keyed rule gives the places it reads through `docof` that no variable names.
const PLACES: [&str; 8] = ["rr_dk_p0", "rr_dk_p1", "rr_dk_p2", "rr_dk_p3", "rr_dk_p4", "rr_dk_p5", "rr_dk_p6", "rr_dk_p7"];
/// The suffix of a keyed relation's name (`front::document_column` reads its column 0 as its document).
pub const KEYED: &str = "_rr_dk";

/// Relation `rel` as the keyed program derives it.
pub fn keyed_name(rel: &str) -> String {
    format!("{rel}{KEYED}")
}

/// The column types that hold a place in a document: a row of one is that document's (`docof` answers each).
fn is_place(t: &str) -> bool {
    matches!(t, "node" | "line" | "match" | "token" | "place")
}

/// Whether `rel` is one of core.rerail's (the engine's names, decision 0141): a view the engine gives or rewrites
/// (`kind`, `precedes`, `earlier`), never keyed; one with a document or place column is a document's fact.
fn core(rel: &str) -> bool {
    crate::code_rule_dsl::facts::core::core_names().contains(rel)
}

/// The keyed relations of `v` (decision 0729 rule 2): derived, per file (no `cross_file` or `staged`), stated by no
/// fact, no lattice, request or answer, and reading a document's facts (an input's document column or place) or
/// another keyed relation. The least such set.
pub fn keyed(v: &Version, f: &Fields<'_>) -> BTreeSet<String> {
    let per_file = |r: &str| {
        f.derives(r)
            && !f.is_input(r)
            && !f.qualified(r, crate::code_rule_dsl::typing::file_local::CROSS_FILE)
            && !f.qualified(r, crate::code_rule_dsl::typing::file_local::STAGED)
            && !f.qualified(r, crate::code_rule_dsl::typing::file_local::READ_LOCATED)
            && !f.has_facts(r)
            && !f.lattice(r)
            && !f.request(r)
            && !f.answer(r)
            && f.native(r).is_none()
            && f.columns(r).is_some()
            && !r.ends_with(KEYED)
            // One that leads with its document already (a pass's tape-local relation, decision 0597 rule 8), or is
            // read by its name at a chunk's end.
            && crate::code_rule_dsl::typing::file_local::document_column(r).is_none()
            && !f.qualified(r, crate::code_rule_dsl::logic::plan::fields::BY_NAME)
            && !core(r)
    };
    // Not keyed: the cone of requests (a request and what it reads, asked in the cross-file part's fixpoint, decision
    // 0065 §2a: it reads no base relation), a callable (a route, answered where its ask is), and a reach and what it
    // reads (a native closure, `demand::ReachForm`, of one shape).
    // The rules by their heads, once: asked per relation (`view` per rule, in every round), every rule was scanned for
    // each, and the pass was a quarter of a prepared program's passes.
    let mut by_head: std::collections::HashMap<&str, Vec<crate::code_rule_dsl::logic::program_image::RuleRef<'_>>> = std::collections::HashMap::new();
    for r in v.rules() {
        by_head.entry(v.rel_name(r.head().rel())).or_default().push(r);
    }
    let rules_of = |rel: &str| by_head.get(rel).map_or(&[][..], Vec::as_slice);
    let mut held: BTreeSet<String> = crate::code_rule_dsl::logic::rr::WORLD.iter().map(|&(_, q)| q.to_owned()).collect();
    held.extend(f.answers().iter().map(|&(q, _)| v.rel_name(q).to_owned()));
    // The engine's requests (`rr_value_req`, `rr_dir_req`, under a program's prefix too): read by their names.
    let engine_request = |h: &str| h.ends_with("_req") && (h.starts_with("rr_") || h.split_once("_rr_").is_some_and(|(p, _)| p.len() > 1 && p[1..].bytes().all(|b| b.is_ascii_digit())));
    // The findings' places no file holds (`rr_unplaced*`, `rr_placed*`, decision 0431 R9): a node of no document's.
    // They read every finding, so their cone (`findings`, below) is a policy's every relation: it is not held whole.
    let unplaced = |h: &str| h.contains("rr_unplaced") || h.contains("rr_placed");
    held.extend(v.rules().map(|r| v.rel_name(r.head().rel())).filter(|h| f.request(h) || engine_request(h)).map(str::to_owned));
    held.extend(crate::code_rule_dsl::logic::program_image::fields::ProgramFields::settings(v).into_iter().filter(|(k, _)| k == super::callable::SETTING).filter_map(|(_, t)| t.split_whitespace().next().map(str::to_owned)));
    let reaches: Vec<String> = f.decls_by_name().into_iter().filter(|(r, _)| f.qualified(r, "reach")).map(|(r, _)| r.to_owned()).collect();
    held.extend(reaches.iter().cloned());
    // The cone of `seeds` past `held`: each derived relation their rules read, transitively.
    let cone = |seeds: Vec<String>, held: &BTreeSet<String>| {
        let mut out: BTreeSet<String> = BTreeSet::new();
        let mut todo = seeds;
        while let Some(x) = todo.pop() {
            for r in rules_of(&x) {
                for a in r.reads() {
                    let y = v.rel_name(a.rel());
                    if f.derives(y) && !held.contains(y) && out.insert(y.to_owned()) {
                        todo.push(y.to_owned());
                    }
                }
            }
        }
        out
    };
    let reached = cone(held.iter().cloned().collect(), &held);
    held.extend(reached);
    // The findings' cone (decision 0431 R9's checks read every finding): its relations keep where their rules read, as
    // written, but one whose rows name no place or document (placeless) and whose rule binds a document beside a
    // placeless relation it shares no variable with (`seen(d, x) :- doc(d, _, _), local_def(x)`) is keyed, and so is
    // that relation, with the placeless relations it reads (`within_doc`). Unkeyed, `local_def` held the rows of every
    // file its chunk held, and `seen` matched by the chunk's other files: its results moved with the chunk size. A
    // join of placeless relations by a value (`pmi_copy(q, x, qi, l) :- pmi_target(q, x), pmi_imp_at(qi, q, x, l)`)
    // is a question of other files by symbol (decision 0677), and stays unkeyed.
    let checks: Vec<String> = by_head.keys().copied().filter(|h| unplaced(h)).map(str::to_owned).collect();
    let findings = cone(checks.clone(), &held);
    held.extend(checks);
    let placeless = |h: &str| {
        f.declared(h) && crate::code_rule_dsl::typing::file_local::document_column(h).is_none() && !f.types(h).iter().any(|t| is_place(t) || *t == "doc")
    };
    let within_doc: BTreeSet<&str> = {
        let local = |x: &str| findings.contains(x) && placeless(x) && per_file(x);
        // A positive read's variables, and whether it binds a document: a document's fact, or a derived relation with
        // a place or a `doc` column.
        let binds_doc = |x: &str| document_facts(f, x) || (f.derives(x) && f.declared(x) && !placeless(x));
        let mut seeds: Vec<&str> = Vec::new();
        for (&h, rules) in &by_head {
            if !local(h) {
                continue;
            }
            for r in rules {
                let atoms: Vec<AtomRef<'_>> = r.body().filter_map(|l| match l.view() {
                    L::Atom(a) if !a.neg() => Some(a),
                    _ => None,
                }).collect();
                let doc_vars: BTreeSet<Slot> = atoms.iter().filter(|a| binds_doc(v.rel_name(a.rel()))).flat_map(|a| a.args().filter_map(|x| x.var())).collect();
                if doc_vars.is_empty() {
                    continue;
                }
                for a in &atoms {
                    let y = v.rel_name(a.rel());
                    if local(y) && a.args().filter_map(|x| x.var()).all(|x| !doc_vars.contains(&x)) {
                        seeds.extend([h, y]);
                    }
                }
            }
        }
        // Each seed read relation's placeless sources: its rows are its document's only once theirs are.
        let mut out: BTreeSet<&str> = BTreeSet::new();
        while let Some(x) = seeds.pop() {
            if out.insert(x) {
                for r in rules_of(x) {
                    seeds.extend(r.reads().map(|a| v.rel_name(a.rel())).filter(|y| local(y)));
                }
            }
        }
        out
    };
    // A view of one document's fact (`under(x, y) :- within(x, y)`), holding a place: each row is its node's
    // document's already, and it is held in place (decisions 0329, 0353), not made a relation of each document.
    let view = |h: &str| {
        let holds_place = f.declared(h) && f.types(h).iter().any(|t| is_place(t));
        let rules = rules_of(h);
        holds_place
            && !rules.is_empty()
            && rules.iter().all(|r| {
                let body: Vec<_> = r.body().collect();
                matches!(body.as_slice(), [l] if matches!(l.view(), L::Atom(a) if !a.neg() && document_facts(f, v.rel_name(a.rel())) && a.args().all(|t| matches!(t, TermRef::Var(_) | TermRef::Wild))))
            })
    };
    // A relation with a rule that reads a `staged` relation (a route into each file, decision 0729 rule 4) and binds no
    // document by a document's facts: until a stage has made the route, its rows are every file's (`assoc(e, y,
    // "variant", v) :- variant(e, y, v)`), and a key over every document would put `doc` in the cross part. One whose
    // rule binds its document (`limit(d, x) :- doc(d, "b.py", _), web_lim(x)`) is keyed as any other: the staged rows
    // are each file's, and its other rules' reads of per-file relations stay its own document's.
    let staged = |x: &str| f.qualified(x, crate::code_rule_dsl::typing::file_local::STAGED);
    let routed: BTreeSet<&str> = v
        .rules()
        .filter(|r| r.reads().any(|a| staged(v.rel_name(a.rel()))) && !r.body().any(|l| matches!(l.view(), L::Atom(a) if !a.neg() && document_facts(f, v.rel_name(a.rel())))))
        .map(|r| v.rel_name(r.head().rel()))
        .collect();
    // Each head that may be keyed, decided once; then the least set, by a worklist over the readers: a head is keyed
    // once one of its rules reads a document's facts or a keyed relation. In the findings' cone, only one of
    // `within_doc` whose rules each read one document (`spans`): a rule written across documents (`a_names(x) :-
    // kind(n, "module"), doc(d, "a.py", _), …`) reads them as written.
    let eligible: BTreeSet<&str> = by_head
        .keys()
        .copied()
        .filter(|h| per_file(h) && !held.contains(*h) && !view(h) && !routed.contains(h))
        .filter(|h| !findings.contains(*h) || (within_doc.contains(h) && !rules_of(h).iter().any(|&r| spans(v, f, r))))
        .collect();
    let mut readers: std::collections::HashMap<&str, Vec<&str>> = std::collections::HashMap::new();
    let mut out: BTreeSet<String> = BTreeSet::new();
    let mut todo: Vec<&str> = Vec::new();
    let form_of_doc = |x: &str| {
        f.native(x).is_some_and(|n| n.kind == crate::code_rule_dsl::logic::program_image::NativeKind::Form)
            && !f.qualified(x, crate::code_rule_dsl::typing::file_local::CROSS_FILE)
            && f.declared(x)
            && f.types(x).iter().any(|t| is_place(t) || *t == "doc")
    };
    for &h in &eligible {
        for r in rules_of(h) {
            for a in r.reads() {
                let x = v.rel_name(a.rel());
                if document_facts(f, x) || form_of_doc(x) {
                    if out.insert(h.to_owned()) {
                        todo.push(h);
                    }
                } else {
                    readers.entry(x).or_default().push(h);
                }
            }
        }
    }
    while let Some(y) = todo.pop() {
        for &h in readers.get(y).map_or(&[][..], Vec::as_slice) {
            if out.insert(h.to_owned()) {
                todo.push(h);
            }
        }
    }
    out
}

/// Whether rule `r` reads more than one document as written: its positive document facts fall in two groups no place
/// or document variable joins (a per-file relation's place joins them too), or it reads a link to another document
/// (`LINKS`). Keyed, each group would be read at the rule's one document.
fn spans(v: &Version, f: &Fields<'_>, r: RuleRef<'_>) -> bool {
    let place_vars = |a: AtomRef<'_>| -> Vec<Slot> {
        let rel = v.rel_name(a.rel());
        let types = if f.declared(rel) { f.types(rel) } else { Vec::new() };
        a.args()
            .enumerate()
            .filter(|(c, _)| types.get(*c).is_some_and(|t| is_place(t) || *t == "doc") || crate::code_rule_dsl::typing::file_local::document_column(rel) == Some(*c))
            .filter_map(|(_, x)| x.var())
            .collect()
    };
    // Each read holding a place: (its variables, whether it is a document's fact). A derived per-file relation's row
    // is one document's, so it joins the groups it shares variables with.
    let mut reads: Vec<(BTreeSet<Slot>, bool)> = Vec::new();
    for l in r.body() {
        match l.view() {
            L::Atom(a) if !a.neg() => {
                let rel = v.rel_name(a.rel());
                if LINKS.iter().any(|(n, _)| *n == rel) {
                    return true;
                }
                let fact = document_facts(f, rel);
                let joins = fact
                    || (f.derives(rel)
                        && !f.qualified(rel, crate::code_rule_dsl::typing::file_local::CROSS_FILE)
                        && !f.qualified(rel, crate::code_rule_dsl::typing::file_local::STAGED));
                let vs: BTreeSet<Slot> = place_vars(a).into_iter().collect();
                if joins && !vs.is_empty() {
                    reads.push((vs, fact));
                }
            }
            L::Ast { document, node, .. } => reads.push(([document, node].into(), true)),
            L::Nearest { n, a, .. } => reads.push(([n, a].into(), true)),
            _ => {}
        }
    }
    // Merge the reads sharing a variable, to a fixed point; then count the groups holding a document's fact.
    let mut groups: Vec<(BTreeSet<Slot>, bool)> = Vec::new();
    for (mut vs, mut fact) in reads {
        let mut i = 0;
        while i < groups.len() {
            if groups[i].0.is_disjoint(&vs) {
                i += 1;
            } else {
                let (g, gf) = groups.swap_remove(i);
                vs.extend(g);
                fact |= gf;
                i = 0;
            }
        }
        groups.push((vs, fact));
    }
    groups.iter().filter(|(_, fact)| *fact).count() > 1
}

/// Whether `rel` holds a document's facts: an input with a document column or a place column, not one of the run's
/// (its settings and options, `file_local::placeless_input`).
fn document_facts(f: &Fields<'_>, rel: &str) -> bool {
    if (f.derives(rel) && !core(rel)) || crate::code_rule_dsl::typing::file_local::placeless_input(rel) {
        return false;
    }
    crate::code_rule_dsl::typing::file_local::document_column(rel).is_some() || (f.declared(rel) && f.types(rel).iter().any(|t| is_place(t)))
}

/// Relations referenced by name from a native (precomputed once per `DocKey::run` to avoid O(R * N) rescans).
fn native_named_outside<'a>(v: &'a Version, f: &Fields<'_>) -> HashSet<&'a str> {
    use crate::code_rule_dsl::logic::program_image::ArchivedNativeSpec;
    let mut out = HashSet::new();
    for n in f.natives().iter() {
        match &n.spec {
            ArchivedNativeSpec::Form { reads, demand, within, .. } => {
                for &r in &n.reads {
                    let name = v.rel_name(r);
                    if !reads.iter().chain(within.iter()).any(|&x| v.rel_name(x) == name) || demand.iter().any(|&x| v.rel_name(x) == name) {
                        out.insert(name);
                    }
                }
            }
            _ => {
                for &r in &n.reads {
                    out.insert(v.rel_name(r));
                }
            }
        }
    }
    out
}

/// The keyed relations read by name from outside the rules: each keeps its name, read from its keyed form. A Rust
/// form's read or `within` is not one: the form reads the keyed form in place, past its document
/// (`NativeSpec::Form::skip`, `within_skip`).
fn named_outside(f: &Fields<'_>, native_named: &HashSet<&str>, rel: &str) -> bool {
    f.is_output(rel)
        || f.qualifiers_of(rel).iter().any(|q| q.starts_with("part:") || *q == crate::code_rule_dsl::logic::plan::fields::BY_NAME || *q == "extensible")
        || native_named.contains(rel)
        || f.demanded_or_gate(rel)
        || !f.tapes_of(rel).is_empty()
}

/// The rewrite of one rule: the keyed atoms renamed and read at the document (`inside`, a keyed rule) or at any
/// (`_`); in a keyed rule, the document columns `ties` names (body literal, column) written as the document.
struct Each<'k> {
    v: &'k Version,
    keyed: &'k HashSet<&'k str>,
    /// The keyed relations that name their document already (a `doc` column, decision 0729 rule 1): that column is
    /// the key; each keeps its name and its columns.
    own: &'k HashMap<&'k str, usize>,
    inside: bool,
    head: Option<String>,
    ties: BTreeSet<(u32, usize)>,
    /// The keyed atoms over another document's places (`Ties::apart`): read at any document, not the rule's.
    apart: BTreeSet<u32>,
    /// The place columns left `_` that a tie names (body literal, column, the variable's name).
    named: BTreeMap<(u32, usize), &'static str>,
    /// A run-level rule's head (`run_level`): a keyed relation's, written by its name, with no document column.
    kept_head: Option<u32>,
    /// The `docof` reads the key answers (`Ties::known`), left out.
    known: BTreeSet<u32>,
}

impl Rewrite for Each<'_> {
    fn keep(&mut self, l: crate::code_rule_dsl::logic::program_image::LitRef<'_>) -> bool {
        !self.known.contains(&l.node())
    }
    fn head_as(&mut self, a: AtomRef<'_>) -> Option<String> {
        let rel = self.v.rel_name(a.rel());
        (self.inside && self.keyed.contains(rel) && !self.own.contains_key(rel)).then(|| self.head.clone().unwrap_or_else(|| keyed_name(rel)))
    }
    fn atom_as(&mut self, a: AtomRef<'_>) -> Option<(String, bool, bool)> {
        let rel = self.v.rel_name(a.rel());
        (self.keyed.contains(rel) && !self.own.contains_key(rel)).then(|| (keyed_name(rel), a.neg(), a.gated()))
    }
    fn prefix(&mut self, a: AtomRef<'_>, out: &mut Vec<T<'static>>) {
        let rel = self.v.rel_name(a.rel());
        if self.keyed.contains(rel) && !self.own.contains_key(rel) && self.kept_head != Some(a.node()) {
            out.push(if self.inside && !self.apart.contains(&a.node()) { T::Var(DOC) } else { T::Wild });
        }
    }
    fn arg(&mut self, a: AtomRef<'_>, c: usize, t: TermRef<'_>) -> Option<T<'static>> {
        if !self.inside || !matches!(t, TermRef::Wild) || self.apart.contains(&a.node()) {
            return None;
        }
        if self.ties.contains(&(a.node(), c)) || self.own.get(self.v.rel_name(a.rel())) == Some(&c) {
            return Some(T::Var(DOC));
        }
        self.named.get(&(a.node(), c)).map(|n| T::Var(n))
    }
}

/// How a keyed rule ties its document: the document columns left `_` written as it (`wild`), the variables equal to
/// it (`equal`), the places read through `docof` (`through`), and whether it reads `doc(rr_dk, …)` to bind it.
#[derive(Default)]
struct Ties {
    wild: BTreeSet<(u32, usize)>,
    /// A place left `_` named to be read through `docof` (body literal, column, its name).
    named: BTreeMap<(u32, usize), &'static str>,
    equal: Vec<String>,
    through: Vec<String>,
    every: bool,
    /// The keyed atoms every place of which is another document's (a guest's nodes, reached through a link): their
    /// rows are keyed by that document, which the host's part holds, so they are read at any (`_`), and tie nothing.
    apart: BTreeSet<u32>,
    /// The head's columns that hold another document's place (`far`): a variable `foreign` here.
    far_head: BTreeSet<usize>,
    /// The rule's `docof(n, d)` whose node a keyed atom of the rule's own document binds (`known`): that row's places
    /// are its document's, so `d` is the rule's document, written `rr_dk = d` (`equal`) and the read left out.
    known: BTreeSet<u32>,
}

/// Each keyed relation's columns that hold another document's place in every rule of it (a guest's node, reached
/// through a link in its rules): a reader's variable there is that document's too, as if the reader read the link
/// itself. `ann_at(x, a) :- ann_node(m, x), docof(m, a)` over `ann_node(m, x) :- …, guest_of(m, n), …` reads the
/// guest's document, which no row of the host's part is keyed by: tied to it, the rule made none. A fixpoint: a
/// reader of such a column passes it on to its own head.
fn far_columns(v: &Version, f: &Fields<'_>, keyed: &BTreeSet<String>, own: &BTreeMap<String, usize>) -> BTreeMap<String, BTreeSet<usize>> {
    // Only rules that positively read a link relation (`LINKS`) or a relation already in `far` can ever produce a
    // non-empty `far_head`. Index keyed rules by head and track readers so the fixpoint only touches reachable heads
    // instead of running `ties()` over all thousands of rules on every round.
    let mut by_head: HashMap<&str, Vec<RuleRef<'_>>> = HashMap::new();
    let mut readers: HashMap<&str, Vec<&str>> = HashMap::new();
    let mut link_heads: HashSet<&str> = HashSet::new();
    for r in v.rules() {
        let head = v.rel_name(r.head().rel());
        if !keyed.contains(head) {
            continue;
        }
        by_head.entry(head).or_default().push(r);
        for l in r.body() {
            if let L::Atom(a) = l.view() && !a.neg() {
                let rel = v.rel_name(a.rel());
                if LINKS.iter().any(|(n, _)| *n == rel) {
                    link_heads.insert(head);
                } else if keyed.contains(rel) {
                    readers.entry(rel).or_default().push(head);
                }
            }
        }
    }
    if link_heads.is_empty() {
        return BTreeMap::new();
    }
    let mut far: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
    let mut candidates: HashSet<&str> = link_heads;
    loop {
        let mut next: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
        for &head in &candidates {
            let Some(rules) = by_head.get(head) else { continue };
            let mut cols: Option<BTreeSet<usize>> = None;
            for &r in rules {
                let t = ties(v, f, keyed, own, &far, r);
                match &mut cols {
                    None => cols = Some(t.far_head),
                    Some(c) => c.retain(|x| t.far_head.contains(x)),
                }
                if cols.as_ref().is_some_and(BTreeSet::is_empty) {
                    break;
                }
            }
            if let Some(c) = cols && !c.is_empty() {
                next.insert(head.to_owned(), c);
            }
        }
        if next == far {
            return far;
        }
        for k in next.keys() {
            if let Some(rs) = readers.get(k.as_str()) {
                candidates.extend(rs.iter().copied());
            }
        }
        far = next;
    }
}

/// The ties of keyed rule `r` (decision 0729 rule 2): its positive document facts grouped by the variables their
/// place and document columns share; a group joined to a keyed atom is tied already, each other is tied once.
fn ties(v: &Version, f: &Fields<'_>, keyed: &BTreeSet<String>, own: &BTreeMap<String, usize>, far: &BTreeMap<String, BTreeSet<usize>>, r: RuleRef<'_>) -> Ties {
    let name = |s: Slot| v.text(r.var(s)).to_owned();
    let mut t = Ties::default();
    // A head that names its document: that document is the rule's.
    let mut head_tied = false;
    if let Some(&c) = own.get(v.rel_name(r.head().rel()))
        && let Some(x) = r.head().args().nth(c).and_then(|x| x.var())
    {
        t.equal.push(name(x));
        head_tied = true;
    }
    // Each group: its document columns (literal, column, variable or `_`) and its places' variables.
    struct Fact {
        doc: Option<(u32, usize, Option<Slot>)>,
        places: Vec<Slot>,
        /// Its first place column left `_`.
        wild: Option<(u32, usize)>,
    }
    let mut facts: Vec<Fact> = Vec::new();
    let mut tied: BTreeSet<Slot> = BTreeSet::new();
    let mut bound = false;
    // Another document's: a guest's nodes and a value document's (decision 0431), reached from the host through a
    // link. They tie nothing; the link ties through its host's node.
    let var_at = |a: AtomRef<'_>, c: usize| a.args().nth(c).and_then(|x| x.var());
    let mut foreign: BTreeSet<Slot> = BTreeSet::new();
    for l in r.body() {
        if let L::Atom(a) = l.view()
            && !a.neg()
            && let Some(&(_, other)) = LINKS.iter().find(|(n, _)| *n == v.rel_name(a.rel()))
        {
            foreign.extend(other.and_then(|c| var_at(a, c)));
        }
    }
    let place_vars = |a: AtomRef<'_>| -> Vec<Slot> {
        let rel = v.rel_name(a.rel());
        let types = if f.declared(rel) { f.types(rel) } else { Vec::new() };
        a.args().enumerate().filter(|(c, _)| types.get(*c).is_some_and(|t| is_place(t) || *t == "doc") || crate::code_rule_dsl::typing::file_local::document_column(rel) == Some(*c)).filter_map(|(_, x)| x.var()).collect()
    };
    // A keyed relation's column of another document's place (`far_columns`), where the rule asks its document
    // (`docof(m, a)`), or reads another keyed relation at it (`ann_parse(s, r), pt_q_aleaf(r, m)`: the guest's rows,
    // keyed by the guest's document, not the host's): as its link. A rule that only passes the node on (a context's
    // roots, read by the pass's kept and fresh roots, decision 0597 rule 8) reads it at its own document, as before.
    let asked: BTreeSet<Slot> = r.body().filter_map(|l| match l.view() {
        L::Atom(a) if !a.neg() && v.rel_name(a.rel()) == "docof" => var_at(a, 0),
        L::Atom(a) if !a.neg() && !keyed.contains(v.rel_name(a.rel())) => {
            crate::code_rule_dsl::typing::file_local::document_column(v.rel_name(a.rel())).and_then(|c| var_at(a, c))
        }
        L::Ast { document, .. } => Some(document),
        _ => None,
    }).collect();
    for l in r.body() {
        if let L::Atom(a) = l.view()
            && !a.neg()
            && let Some(cols) = far.get(v.rel_name(a.rel()))
        {
            let read_keyed_at = |x: &Slot| {
                r.body().any(|m| matches!(m.view(), L::Atom(b) if b.node() != a.node() && keyed.contains(v.rel_name(b.rel())) && place_vars(b).contains(x)))
            };
            foreign.extend(cols.iter().filter_map(|&c| var_at(a, c)).filter(|x| asked.contains(x) || read_keyed_at(x)));
        }
    }
    // How many body atoms read each variable: a place only one keyed atom reads is that atom's document's.
    let mut reads_of: BTreeMap<Slot, usize> = BTreeMap::new();
    for l in r.body() {
        if let L::Atom(a) = l.view() {
            for x in a.args().filter_map(|x| x.var()) {
                *reads_of.entry(x).or_default() += 1;
            }
        }
    }
    let own_only = |x: &Slot| reads_of.get(x).copied().unwrap_or(0) <= 1;
    loop {
        let before = foreign.len();
        for l in r.body() {
            if let L::Atom(a) = l.view()
                && !a.neg()
                && !LINKS.iter().any(|(n, _)| *n == v.rel_name(a.rel()))
                && !keyed.contains(v.rel_name(a.rel()))
            {
                let vs = place_vars(a);
                if vs.iter().any(|x| foreign.contains(x)) {
                    foreign.extend(vs);
                }
            }
            // A keyed atom read at another document's place, its other places its own alone (`pt_q_aleaf(r, m)`, `m`
            // bound by it): every place of it is that document's.
            if let L::Atom(a) = l.view()
                && !a.neg()
                && keyed.contains(v.rel_name(a.rel()))
            {
                let vs = place_vars(a);
                if vs.iter().any(|x| foreign.contains(x)) && vs.iter().all(|x| foreign.contains(x) || own_only(x)) {
                    foreign.extend(vs);
                }
            }
            // `nearest(n, a, set)`: a node and its ancestor, one document's (a guest's, from a node within its root).
            if let L::Nearest { n, a, .. } = l.view()
                && (foreign.contains(&n) || foreign.contains(&a))
            {
                foreign.extend([n, a]);
            }
        }
        if foreign.len() == before {
            break;
        }
    }
    for l in r.body() {
        if let L::Atom(a) = l.view()
            && keyed.contains(v.rel_name(a.rel()))
        {
            let vs = place_vars(a);
            if !vs.is_empty() && vs.iter().all(|x| foreign.contains(x)) {
                t.apart.insert(a.node());
            }
        }
    }
    // The places the rule tests for ones `@place` made (`x < -1`: a path and a line, below `unset` and every id, as
    // `findings`' lowering writes a finding's place read through a relation): of no document.
    let made: BTreeSet<Slot> = r
        .body()
        .filter_map(|l| match l.view() {
            L::Cmp { l: TermRef::Var(x), op: CmpOp::Lt, r: TermRef::Int(k) } if k <= -1 => Some(x),
            _ => None,
        })
        .collect();
    for l in r.body() {
        match l.view() {
            L::Atom(a) if t.apart.contains(&a.node()) => {}
            L::Atom(a) if !a.neg() && LINKS.iter().any(|(n, _)| *n == v.rel_name(a.rel())) => {
                let host = HOSTS.iter().find(|(n, _)| *n == v.rel_name(a.rel())).and_then(|&(_, c)| var_at(a, c));
                if let Some(h) = host.filter(|h| !foreign.contains(h)) {
                    facts.push(Fact { doc: None, places: vec![h], wild: None });
                }
            }
            L::Atom(a) if !a.neg() && !keyed.contains(v.rel_name(a.rel())) && place_vars(a).iter().any(|x| foreign.contains(x)) => {}
            L::Atom(a) if !a.neg() => {
                let rel = v.rel_name(a.rel());
                let types = if f.declared(rel) { f.types(rel) } else { Vec::new() };
                let places: Vec<Slot> = a.args().enumerate().filter(|(c, _)| types.get(*c).is_some_and(|t| is_place(t))).filter_map(|(_, x)| x.var()).collect();
                if keyed.contains(rel) {
                    bound = true;
                    tied.extend(places);
                    // Its own `doc` column is the key: a variable there is the rule's document.
                    if let Some(&c) = own.get(rel)
                        && let Some(x) = a.args().nth(c).and_then(|x| x.var())
                    {
                        t.equal.push(name(x));
                        tied.insert(x);
                    }
                } else if document_facts(f, rel)
                    || (f.derives(rel) && places.iter().any(|x| !made.contains(x)))
                    || (f.native(rel).is_some_and(|n| n.kind == crate::code_rule_dsl::logic::program_image::NativeKind::Form)
                        && !f.qualified(rel, crate::code_rule_dsl::typing::file_local::CROSS_FILE)
                        && types.contains(&"doc"))
                {
                    // A document's fact, or a per-file relation left unkeyed (one the requests read or a Rust form)
                    // holding a place or document column: its place/doc is the rule's one document's too. Not a place
                    // the rule tests for one `@place` made (`made`): no document's, `docof` has no row of it.
                    let places = if document_facts(f, rel) { places } else { places.into_iter().filter(|x| !made.contains(x)).collect() };
                    let doc_col = crate::code_rule_dsl::typing::file_local::document_column(rel).or_else(|| {
                        (f.native(rel).is_some_and(|n| n.kind == crate::code_rule_dsl::logic::program_image::NativeKind::Form)
                            && !f.qualified(rel, crate::code_rule_dsl::typing::file_local::CROSS_FILE))
                            .then(|| types.iter().position(|t| *t == "doc"))
                            .flatten()
                    });
                    let doc = doc_col.and_then(|c| a.args().nth(c).map(|x| (a.node(), c, x.var())));
                    let wild = a.args().enumerate().find(|(c, x)| matches!(x, TermRef::Wild) && types.get(*c).is_some_and(|t| is_place(t))).map(|(c, _)| (a.node(), c));
                    facts.push(Fact { doc, places, wild });
                }
            }
            L::Ast { document, node, .. } if foreign.contains(&document) || foreign.contains(&node) => {}
            L::Ast { document, node, .. } => facts.push(Fact { doc: Some((l.node(), usize::MAX, Some(document))), places: vec![node], wild: None }),
            L::Nearest { n, a, .. } if foreign.contains(&n) || foreign.contains(&a) => {}
            L::Nearest { n, a, .. } => facts.push(Fact { doc: None, places: vec![n, a], wild: None }),
            _ => {}
        }
    }
    // The groups, by the variables their facts share, to a fixed point.
    let vars = |x: &Fact| -> BTreeSet<Slot> { x.places.iter().copied().chain(x.doc.and_then(|d| d.2)).collect() };
    let mut group: Vec<usize> = (0..facts.len()).collect();
    loop {
        let mut changed = false;
        for i in 0..facts.len() {
            for j in i + 1..facts.len() {
                if group[i] != group[j] && !vars(&facts[i]).is_disjoint(&vars(&facts[j])) {
                    let (from, to) = (group[j].max(group[i]), group[j].min(group[i]));
                    group.iter_mut().filter(|g| **g == from).for_each(|g| *g = to);
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    let groups: BTreeSet<usize> = group.iter().copied().collect();
    for g in groups {
        let members: Vec<&Fact> = facts.iter().zip(&group).filter(|(_, k)| **k == g).map(|(x, _)| x).collect();
        if members.iter().any(|x| vars(x).iter().any(|s| tied.contains(s))) {
            continue;
        }
        // A document column first: its variable is the document, or the column, left `_`, is written as it.
        if let Some(&(lit, c, s)) = members.iter().find_map(|x| x.doc.as_ref()) {
            match s {
                Some(s) => t.equal.push(name(s)),
                None if c != usize::MAX => drop(t.wild.insert((lit, c))),
                None => {}
            }
            bound = true;
            continue;
        }
        if let Some(&n) = members.iter().find_map(|x| x.places.first()) {
            t.through.push(name(n));
            bound = true;
        } else if let Some(&w) = members.iter().find_map(|x| x.wild.as_ref())
            && let Some(&n) = PLACES.get(t.named.len())
        {
            // A place no variable names (`kind(_, "class")`): named, and read through `docof`.
            t.named.insert(w, n);
            t.through.push(n.to_owned());
            bound = true;
        }
    }
    // A `docof` of a place a keyed atom binds asks what the key says: a keyed row's places are its document's (node
    // ids never cross files). Read beside the key, it was a lookup a row: `decorator_at(p, d, n) :-
    // raw_decorator_rr_dk(rr_dk, o, n), rr_dk = d, docof(o, d)`, and in `parameter_annotation_at`, inlined, two.
    for l in r.body() {
        if let L::Atom(a) = l.view()
            && !a.neg()
            && v.rel_name(a.rel()) == "docof"
            && let Some(x) = var_at(a, 0)
            && tied.contains(&x)
            && !foreign.contains(&x)
        {
            match a.args().nth(1) {
                Some(TermRef::Var(d)) if !foreign.contains(&d) => {
                    if !t.equal.contains(&name(d)) {
                        t.equal.push(name(d));
                    }
                    t.known.insert(l.node());
                }
                Some(TermRef::Wild) => drop(t.known.insert(l.node())),
                _ => {}
            }
        }
    }
    t.every = !bound && !head_tied;
    t.far_head = r.head().args().enumerate().filter(|(_, x)| x.var().is_some_and(|x| foreign.contains(&x))).map(|(c, _)| c).collect();
    t
}

/// The rewrite, a pass of the preparation (`front_of`).
pub struct DocKey;

impl ProgramPass for DocKey {
    const NAME: &'static str = "0729 rule 2: a per-file rule is evaluated over one document";
    fn run(&mut self, cx: &Cx<'_>, w: &mut ProgramW<'_>) -> Result<(), String> {
        let v = cx.v();
        let d = cx.get::<FieldsData>()?;
        let f = Fields::over(v, &d);
        let keyed = keyed(v, &f);
        crate::code_rule_dsl::logic::profile::decision("the relations keyed by their document (decision 0729 rule 2)", || {
            format!("{}: {}", keyed.len(), keyed.iter().take(24).cloned().collect::<Vec<_>>().join(", "))
        });
        if keyed.is_empty() {
            return Ok(());
        }
        let keyed_set: HashSet<&str> = keyed.iter().map(String::as_str).collect();
        let native_named = native_named_outside(v, &f);
        let docs = crate::code_rule_dsl::logic::program_image::fields::ProgramFields::docs(&**v);
        let mut own: BTreeMap<String, usize> = keyed.iter().filter_map(|r| docs.get(r).and_then(|c| c.first()).map(|&c| (r.clone(), c))).collect();
        // The program's own type of a document (core's `doc`; a program in T's shape declares its own, `number`).
        let doc_type = f.column_type("doc", 0).or_else(|| f.column_type("node", 0)).or_else(|| f.column_type("docof", 1)).unwrap_or("int").to_owned();
        let node_type = f.column_type("node", 1).unwrap_or("node").to_owned();
        let sym_type = f.column_type("doc", 1).or_else(|| f.column_type("node", 2)).unwrap_or("sym").to_owned();
        let mut needs: BTreeSet<&str> = BTreeSet::new();
        // A relation whose `doc` column holds a guest/value document (`far_columns`, e.g. `sql_guest(d)` from
        // `tape_of(d, t)`) does not key its own host document: drop it from `own` so it is keyed by `rr_dk`.
        let mut far = far_columns(v, &f, &keyed, &own);
        loop {
            let before = own.len();
            own.retain(|r, c| !far.get(r).is_some_and(|cols| cols.contains(c)));
            if own.len() == before {
                break;
            }
            far = far_columns(v, &f, &keyed, &own);
        }
        let own_ref: HashMap<&str, usize> = own.iter().map(|(k, &c)| (k.as_str(), c)).collect();
        let mut made: Vec<(RuleRef<'_>, Ties)> = Vec::new();
        for r in v.rules() {
            let head = v.rel_name(r.head().rel());
            if keyed_set.contains(head) {
                let t = ties(v, &f, &keyed, &own, &far, r);
                if !t.through.is_empty() {
                    needs.insert("docof");
                }
                if t.every {
                    needs.insert("doc");
                }
                made.push((r, t));
            }
        }
        let b = w.derive()?;
        for x in &needs {
            if !f.declared(x) {
                let cols: Vec<(&str, &str)> = if *x == "docof" { vec![("n", node_type.as_str()), ("d", doc_type.as_str())] } else { vec![("d", doc_type.as_str()), ("path", sym_type.as_str()), ("module", sym_type.as_str())] };
                let cols = cols.as_slice();
                b.fields().declare(x, cols);
            }
            if !f.is_input(x) {
                b.fields().add_input(x);
            }
        }
        let mut ties_of: HashMap<u32, &Ties> = made.iter().map(|(r, t)| (r.id().0, t)).collect();
        // A rule of an output no rule reads that binds no document and reads no keyed relation but negated (a finding of
        // the run's facts alone, `violation :- rr_place_FILE_LENGTH(p, …), !rr_scope_drop(p)`): it writes the output
        // itself, not each document's copy of its rows, and reads a negated keyed relation at any document, as it is
        // written. Each document's copy read the drop of `p` at that document, which only `p`'s holds: every other kept
        // the finding, and the rule was the cross part's in each (a `cross_file` finding's places).
        let mut read_by_rules: HashSet<&str> = HashSet::new();
        for r in v.rules() {
            for a in r.reads() {
                read_by_rules.insert(v.rel_name(a.rel()));
            }
        }
        let run_level = |r: RuleRef<'_>, t: &Ties| {
            let h = v.rel_name(r.head().rel());
            t.every && named_outside(&f, &native_named, h) && !read_by_rules.contains(h) && !r.reads().any(|a| keyed_set.contains(v.rel_name(a.rel())) && !a.neg())
        };
        let by_id: HashMap<u32, RuleRef<'_>> = made.iter().map(|(r, _)| (r.id().0, *r)).collect();
        ties_of.retain(|id, t| !run_level(by_id[id], t));
        let doc_width = f.columns("doc").map_or(3, |c| c.len());
        for r in v.rules() {
            let head = v.rel_name(r.head().rel());
            if let Some(t) = ties_of.remove(&r.id().0) {
                let mut each = Each { v, keyed: &keyed_set, own: &own_ref, inside: true, head: None, ties: t.wild.clone(), apart: t.apart.clone(), named: t.named.clone(), kept_head: None, known: t.known.clone() };
                let mut rb = b.rewrite(v, r, &mut each);
                for x in &t.equal {
                    rb = rb.cmp(T::Var(DOC), CmpOp::Eq, T::Var(x.as_str()));
                }
                for n in &t.through {
                    rb = rb.atom("docof", &[T::Var(n.as_str()), T::Var(DOC)]);
                }
                if t.every {
                    let args: Vec<T<'_>> = std::iter::once(T::Var(DOC)).chain((1..doc_width).map(|_| T::Wild)).collect();
                    rb = rb.atom("doc", &args);
                }
                rb.finish()?;
                continue;
            }
            // A native's rule (`dfs_first_memo`'s) is its reads as it reads them: by name (`named_outside`), each its
            // projection of the keyed form. Read keyed, at any document, no rule read the projection, and the native met
            // input relations nothing made.
            // A Rust form's rule (its order, `forms::ordering_rule`) reads the keyed forms at any document, as the form
            // reads them (below).
            let form = f.native(head).is_some_and(|n| n.kind == crate::code_rule_dsl::logic::program_image::NativeKind::Form);
            if !r.reads().any(|a| keyed_set.contains(v.rel_name(a.rel()))) || (f.native(head).is_some() && !form) {
                b.keep(v, r);
                continue;
            }
            // A run-level rule's head is its keyed relation's own name (`run_level`).
            let kept_head = keyed_set.contains(head).then(|| r.head().node());
            let mut each = Each { v, keyed: &keyed_set, own: &own_ref, inside: false, head: None, ties: BTreeSet::new(), apart: BTreeSet::new(), named: BTreeMap::new(), kept_head, known: BTreeSet::new() };
            b.rewrite(v, r, &mut each).finish()?;
        }
        // Each keyed relation's layout (decision 0361) is its keyed form's, its columns one place on: `.layout start
        // key(n)` keys `start_rr_dk` on its `n`. Left on the name, the keyed form had none, and no chain was found.
        let mut layouts = crate::code_rule_dsl::logic::program_image::fields::ProgramFields::layouts(&**v);
        let mut relaid = false;
        for rel in keyed.iter().filter(|r| !own.contains_key(*r)) {
            if let Some(facts) = layouts.get(rel.as_str()).cloned() {
                let facts = facts.iter().map(|x| x.shifted(1)).collect::<Result<Vec<_>, _>>()?;
                layouts.insert(keyed_name(rel), facts);
                if !named_outside(&f, &native_named, rel) {
                    layouts.remove(rel.as_str());
                }
                relaid = true;
            }
        }
        if relaid {
            b.fields().set_field(crate::code_rule_dsl::logic::program_facts::Field::Layouts(&layouts));
        }
        // Each join shape directive (`.shape`, O-join-shape-directives) on keyed relations is on their keyed forms: its
        // head, the literal it holds back and the literal it waits after. Its variables are the rules' own (the
        // document's is added beside them). Left on the names, a directive named rules the keyed program no longer
        // had, and held nothing (scopes' `.shape swalk bound s0, x` in `look`).
        let to = |r: &str| if keyed.contains(r) && !own.contains_key(r) { keyed_name(r) } else { r.to_owned() };
        let mut shapes = crate::code_rule_dsl::logic::program_image::fields::ProgramFields::shapes(&**v);
        let mut reshaped = false;
        for s in &mut shapes {
            let (head, lit) = (to(&s.head), to(&s.lit));
            reshaped |= head != s.head || lit != s.lit;
            (s.head, s.lit) = (head, lit);
            if let crate::code_rule_dsl::logic::front::ShapeWait::After(a) = &mut s.wait {
                let k = to(a);
                reshaped |= k != *a;
                *a = k;
            }
        }
        if reshaped {
            b.fields().set_field(crate::code_rule_dsl::logic::program_facts::Field::Shapes(&shapes));
        }
        // Each demanded relation (`.pragma "magic-transform"`, `Field::Demand`) is demanded on its keyed form too:
        // left on the unkeyed name alone, `ProgramDemand` ran the keyed form in full (before `rr_embed_req` for a
        // guest-specialized copy like `rr_in_annotation_0_unparen_rr_dk`).
        let old_demand = crate::code_rule_dsl::logic::program_image::fields::ProgramFields::demand(&**v);
        if !old_demand.is_empty() {
            let mut demand = Vec::with_capacity(old_demand.len());
            let mut seen = BTreeSet::new();
            let mut redemanded = false;
            for r in &old_demand {
                if keyed.contains(r.as_str()) && !own.contains_key(r.as_str()) {
                    let k = keyed_name(r);
                    if seen.insert(k.clone()) {
                        demand.push(k);
                    }
                    redemanded = true;
                    if named_outside(&f, &native_named, r) && seen.insert(r.clone()) {
                        demand.push(r.clone());
                    }
                } else if seen.insert(r.clone()) {
                    demand.push(r.clone());
                }
            }
            if redemanded {
                b.fields().set_field(crate::code_rule_dsl::logic::program_facts::Field::Demand(&demand));
            }
        }
        // Each keyed relation's qualifiers, added at once: an addition reads and writes every qualifier row, so one a
        // relation was quadratic in the program (1,128 of the pass's 1,503 busy samples on the data layer).
        let mut qualifiers: Vec<(String, String)> = Vec::new();
        for rel in keyed.iter().filter(|r| !own.contains_key(*r)) {
            let cols = f.columns(rel).unwrap_or_default();
            let k = keyed_name(rel);
            let pairs: Vec<(&str, &str)> = std::iter::once((DOC, doc_type.as_str())).chain(cols.iter().copied()).collect();
            b.fields().declare(&k, &pairs);
            qualifiers.extend(f.qualifiers_of(rel).into_iter().filter(|q| !q.starts_with("part:")).map(|q| (k.clone(), q.to_owned())));
            if named_outside(&f, &native_named, rel) {
                let row: Vec<String> = (0..cols.len()).map(|i| format!("rr_c{i}")).collect();
                let head: Vec<T<'_>> = row.iter().map(|s| T::Var(s.as_str())).collect();
                // Read at its document, named: the projection is its document's rows, per file (the split places a
                // rule by its reads' locations, and `_` names none).
                let body: Vec<T<'_>> = std::iter::once(T::Var(DOC)).chain(row.iter().map(|s| T::Var(s.as_str()))).collect();
                b.rule().head(rel.as_str(), &head).atom(k.as_str(), &body).finish()?;
            } else {
                b.fields().undeclare(rel);
            }
        }
        if !qualifiers.is_empty() {
            b.fields().add_qualifiers(&qualifiers);
        }
        // Each Rust form's read of a keyed relation, of its keyed form, past its document (`NativeSpec::Form::skip`):
        // read in place where it lies, with no projection made for it (`named_outside`).
        {
            use crate::code_rule_dsl::logic::program_image::Cell;
            let rows = b.about_rows("native_form_read");
            let to: BTreeMap<String, String> = keyed.iter().filter(|r| !own.contains_key(*r)).map(|r| (r.clone(), keyed_name(r))).collect();
            let text = |b: &crate::code_rule_dsl::logic::program_image::Builder<'_>, c: Option<&Cell>| match c {
                Some(Cell::Str(a)) => Some(b.text(*a).to_owned()),
                _ => None,
            };
            if rows.iter().any(|r| text(b, r.get(3)).is_some_and(|t| to.contains_key(&t))) {
                let mut out = crate::code_rule_dsl::logic::program_image::Rows::new();
                for r in rows.iter() {
                    match text(b, r.get(3)).and_then(|t| to.get(&t).cloned()) {
                        Some(k) => out.push([r[0], r[1], r[2], Cell::Str(b.atom(&k)), Cell::Int(1)]),
                        None => out.push(r),
                    }
                }
                b.fields().set_about_rows("native_form_read", out);
            }
        }
        // Each Rust form's `within` of a keyed relation, of its keyed form, past its document (`within_skip`): left on
        // the name, a part holding the keyed form alone had no table of it (`quoted_annotations_are_read_as_their_code`:
        // no such table `rr_pass_annotation_rr_nodes`).
        {
            use crate::code_rule_dsl::logic::program_image::Cell;
            let rows = b.about_rows("native_form_within");
            let to: BTreeMap<String, String> = keyed.iter().filter(|r| !own.contains_key(*r)).map(|r| (r.clone(), keyed_name(r))).collect();
            let text = |b: &crate::code_rule_dsl::logic::program_image::Builder<'_>, c: Option<&Cell>| match c {
                Some(Cell::Str(a)) => Some(b.text(*a).to_owned()),
                _ => None,
            };
            if rows.iter().any(|r| text(b, r.get(2)).is_some_and(|t| to.contains_key(&t))) {
                let mut out = crate::code_rule_dsl::logic::program_image::Rows::new();
                for r in rows.iter() {
                    match text(b, r.get(2)).and_then(|t| to.get(&t).cloned()) {
                        Some(k) => out.push([r[0], r[1], Cell::Str(b.atom(&k)), Cell::Int(1)]),
                        None => out.push(r),
                    }
                }
                b.fields().set_about_rows("native_form_within", out);
            }
        }
        Ok(())
    }
}
