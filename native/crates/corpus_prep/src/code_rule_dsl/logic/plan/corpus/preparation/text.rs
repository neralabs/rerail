//! The text passes on the version (decision 0281's path, step 6c), each written on the version's rules:
//!
//! - `Absorb`: a Python program's tree-shaped parts as `ast` literals (decision 0106 §4);
//! - `MatcherRelations`: each `ast` literal an atom of its matcher's relation (decision 0106);
//! - `NodeSubjects`: a text test on a node tests the node's text;
//! - `Twins`: twin rules reading text past the inline bound (decision 0109);
//! - `ImpliedSets`: a test over a constant table's values gains the whole table's;
//! - `TextRelations`: text tests over text relations as the vocabulary's relations
//!   (decision 0037), `match_all` and `match_group` as their regexes' relations, and the `fstring_template` markers.
//!
//! The names they make follow content (the tests', the regexes', the matchers'), and their fresh variables are
//! counted per rule: a program's names do not depend on the order of its rules.

use rerail_blocks::vector::Vector;
use crate::code_rule_dsl::logic::plan::corpus::matchers::{MOST_CAPTURES, PREFIX, columns, single_field};
use crate::code_rule_dsl::logic::plan::text_demand;
use crate::code_rule_dsl::logic::program_image::manager::{Cx, Pipeline, RuleOut, RulePass, Select, Step};
use crate::code_rule_dsl::logic::program_image::{AtomRef, Builder, Cell, CmpOp, Lit, LitRef, Rewrite, Rows, RuleRef, Slot, T, TermRef, Version, t_of};
use crate::code_rule_dsl::logic::strings::{DURING, GROUPS, MATCHES, Matcher, RELATION, SET, TEXT_COLUMNS, Vocabulary, is_test};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

type Result<T> = std::result::Result<T, String>;

/// A program's matchers, by relation: its matcher text and its captures' names.
pub type Matchers = Vec<(String, String, Vec<String>)>;

/// What the text passes found: the matchers and the vocabulary's tests.
pub struct Found {
    pub matchers: Matchers,
    pub vocabulary: Vocabulary,
}

/// The text passes on `p`, for a program of `dialect`, as `plan::corpus`'s preparation runs them.
pub fn passes(p: &mut Pipeline<'_>, dialect: crate::code_rule_dsl::language::GrammarDialect) -> Result<Found> {
    if dialect == crate::code_rule_dsl::language::GrammarDialect::Python && !crate::code_rule_dsl::logic::profile::var("RERAIL_AST_PARTS").is_ok_and(|v| v == "off") {
        p.rules(&mut Absorb { capture: !std::env::var("RERAIL_AST_PART_CAPTURES").is_ok_and(|v| v == "off"), parents: !std::env::var("RERAIL_AST_PART_PARENTS").is_ok_and(|v| v == "off"), rewritten: 0 });
    }
    let mut lowering = MatcherRelations::default();
    p.rules(&mut lowering);
    let matchers = lowering.out;
    let text = p.current()?.decl_of("text").is_some();
    if text {
        p.rules(&mut NodeSubjects);
        p.rules(&mut NodeReads { matchers: matchers.iter().map(|(rel, _, _)| rel.clone()).collect(), nodes: HashMap::new(), spans: HashMap::new(), made: 0, kept: BTreeMap::new(), local: BTreeSet::new(), causes: BTreeMap::new(), reported: BTreeMap::new(), tests: HashMap::new(), of: Vec::new() });
        p.rules(&mut Twins { matchers: matchers.clone(), by_rule: HashMap::new(), made: 0 });
        // Again, on the twins.
        p.rules(&mut NodeSubjects);
    }
    p.rules(&mut HeadReads);
    p.rules(&mut ImpliedSets { added: 0 });
    let mut relations = TextRelations::default();
    p.rules(&mut relations);
    let vocabulary = Vocabulary::from_parts(relations.tests, relations.specs, relations.matches, relations.markers);
    Ok(Found { matchers, vocabulary })
}

/// Version `v` with its tree-shaped parts as `ast` literals (`Absorb`, decision 0106 §4), with `capture` a field the
/// rule reads further captured: that version and the number of rules rewritten.
pub fn tree_parts_as_matchers(v: Arc<Version>, capture: bool) -> Result<(Arc<Version>, usize)> {
    let mut p = Pipeline::new("tree-shaped parts as matchers", v);
    let mut absorb = Absorb { capture, parents: true, rewritten: 0 };
    p.rules(&mut absorb);
    Ok((p.finish()?.0, absorb.rewritten))
}

/// Version `v` with each `ast` literal an atom of its matcher's relation (`MatcherRelations`, decision 0106): that
/// version and its matchers, by relation.
pub fn matcher_relations(v: Arc<Version>) -> Result<(Arc<Version>, Matchers)> {
    let mut p = Pipeline::new("the matchers' relations", v);
    let mut lowering = MatcherRelations::default();
    p.rules(&mut lowering);
    Ok((p.finish()?.0, lowering.out))
}

/// Version `v` with the twins of its rules reading text past the inline bound (`Twins`, decision 0109), `matchers`
/// its matchers: that version and the number of twins made.
pub fn long_text_twins(v: Arc<Version>, matchers: &Matchers) -> Result<(Arc<Version>, usize)> {
    let mut p = Pipeline::new("long text twins", v);
    let mut twins = Twins { matchers: matchers.clone(), by_rule: HashMap::new(), made: 0 };
    p.rules(&mut twins);
    Ok((p.finish()?.0, twins.made))
}

/// Version `v` with the `text` atoms of the nodes its rules bind read as the node's text (`NodeReads`, decision 0353
/// step 3), `matchers` its matchers' relations: that version and the number of atoms read so.
pub fn text_by_node(v: Arc<Version>, matchers: BTreeSet<String>) -> Result<(Arc<Version>, usize)> {
    let mut p = Pipeline::new("text by node", v);
    let mut pass = NodeReads { matchers, nodes: HashMap::new(), spans: HashMap::new(), made: 0, kept: BTreeMap::new(), local: BTreeSet::new(), causes: BTreeMap::new(), reported: BTreeMap::new(), tests: HashMap::new(), of: Vec::new() };
    p.rules(&mut pass);
    Ok((p.finish()?.0, pass.made))
}

fn name<'v>(v: &'v Version, r: RuleRef<'v>, s: Slot) -> &'v str {
    v.text(r.var(s))
}

fn term_vars(t: TermRef<'_>, out: &mut BTreeSet<Slot>) {
    match t {
        TermRef::Var(s) => {
            out.insert(s);
        }
        TermRef::Call(_, args) => args.for_each(|a| term_vars(a, out)),
        _ => {}
    }
}

/// The variables literal `l` names.
fn lit_vars(l: LitRef<'_>) -> BTreeSet<Slot> {
    let mut out = BTreeSet::new();
    match l.view() {
        Lit::Atom(a) => a.args().for_each(|t| term_vars(t, &mut out)),
        Lit::Cmp { l, r, .. } => {
            term_vars(l, &mut out);
            term_vars(r, &mut out);
        }
        Lit::Agg { var, op, over, atom } => {
            atom.args().for_each(|t| term_vars(t, &mut out));
            out.insert(var);
            out.extend(over);
            out.extend(op.bound());
        }
        Lit::Nearest { n, a, .. } => out.extend([n, a]),
        Lit::Ast { document, node, captures, .. } => {
            out.extend([document, node]);
            out.extend(captures.map(|(_, s)| s));
        }
    }
    out
}

/// The head's variables, each a whole argument.
fn head_vars(r: RuleRef<'_>) -> BTreeSet<Slot> {
    r.head().args().filter_map(TermRef::var).collect()
}

fn positive<'v>(v: &Version, l: LitRef<'v>, rel: &str) -> Option<AtomRef<'v>> {
    match l.view() {
        Lit::Atom(a) if !a.neg() && v.rel_name(a.rel()) == rel => Some(a),
        _ => None,
    }
}

fn args<'v>(a: AtomRef<'v>) -> Vec<TermRef<'v>> {
    a.args().collect()
}

/// The next name `{stem}{n}` (`n` counting on from `count`) the rule does not hold (`held`, its names).
fn fresh(held: &mut HashSet<String>, count: &mut usize, stem: &str) -> String {
    loop {
        *count += 1;
        let t = format!("{stem}{count}");
        if held.insert(t.clone()) {
            return t;
        }
    }
}

// ---- tree-shaped parts as matchers ----

/// The tree-shaped parts of a Python program's rules as `ast` literals (decision 0106 §4): a root `r` with
/// `kind(r, "K")` and fields `field(r, "F", x), kind(x, "K2")` whose `x` no other literal or the head reads becomes one
/// matcher, `{"all": [{"kind": "K"}, {"has": {"field": "F", "kind": "K2", "stopBy": "neighbor"}}, …]}`. With
/// `capture`, a field the rule reads further is part of it too, its node the matcher's capture (`"pattern": "$C1"`,
/// `C1: x`: decision 0107). Only a field a node of kind `K` holds at most one of ([`single_field`]): a matcher's
/// `field` is the field's first node, where `field(r, "F", x)` is each of them (`import os, sys`'s two names). A field
/// tested without a kind stays a join. With `parents`, a negated parent edge of the root, `!field(_, "F", r)` (the
/// root is no parent's field `F`, whatever the parent's kind), is the matcher's `{"not": {"inside": {"pattern":
/// "$_P", "field": "F", "stopBy": "neighbor"}}}`, tested in its pass rather than probed per row as an anti-join (t50
/// step 6), where the rule is a matcher for its fields anyway. `rewritten` counts the rules rewritten.
struct Absorb {
    capture: bool,
    parents: bool,
    rewritten: usize,
}

impl RulePass for Absorb {
    const NAME: &'static str = "tree patterns as matchers";
    fn settings(&self) -> Vec<u8> {
        vec![self.capture as u8, self.parents as u8]
    }
    fn rule(&mut self, cx: &Cx<'_>, r: RuleRef<'_>, out: &mut RuleOut<'_, '_>) -> Result<Step> {
        let v = cx.v();
        // A kind or field name as the program holds it (`python:call`), as the matcher names it (`call`). Fresh names
        // are counted per rule: a rule's do not depend on the others'.
        // A guest language's kind or field (`braceFormat:identifier`, decision 0431) is none of the matcher's
        // language: its literal stays a join.
        let str_of = |t: Option<&TermRef<'_>>| match t {
            Some(TermRef::Str(s)) => Some(v.text(*s).strip_prefix("python:").unwrap_or(v.text(*s)).to_owned()).filter(|k| !k.contains(':')),
            _ => None,
        };
        let var_of = |t: Option<&TermRef<'_>>| t.and_then(|t| t.var());
        let body: Vec<LitRef<'_>> = r.body().collect();
        // How many literals (and the head) read each variable.
        let mut uses: HashMap<Slot, usize> = HashMap::new();
        for s in r.head().args().filter_map(TermRef::var) {
            *uses.entry(s).or_default() += 1;
        }
        for l in &body {
            for s in lit_vars(*l) {
                *uses.entry(s).or_default() += 1;
            }
        }
        let mut drop: BTreeSet<usize> = BTreeSet::new();
        let mut added: Vec<(Slot, String, Vec<(String, Slot)>)> = Vec::new();
        // A program that binds a guest's nodes (`guest_of`, decision 0431) can take a root of only a kind and its parent
        // edges: the matcher answers the tape's nodes, and the rule as written, led by `guest_of(r, _)`, a guest's.
        let guests = v.rel("guest_of").is_some();
        let mut guest_roots: Vec<Slot> = Vec::new();
        for (ri, l) in body.iter().enumerate() {
            let Some(root) = positive(v, *l, "kind") else { continue };
            let root = args(root);
            let (Some(rv), Some(k)) = (var_of(root.first()), str_of(root.get(1))) else { continue };
            if drop.contains(&ri) {
                continue;
            }
            let mut parts = vec![serde_json::json!({"kind": k})];
            let mut captures: Vec<(String, Slot)> = Vec::new();
            let mut taken = vec![ri];
            for (fi, f) in body.iter().enumerate() {
                let Some(field) = positive(v, *f, "field") else { continue };
                let field = args(field);
                if drop.contains(&fi) || field.len() != 3 || var_of(field.first()) != Some(rv) {
                    continue;
                }
                let (Some(fname), Some(x)) = (str_of(field.get(1)), var_of(field.get(2))) else { continue };
                let read_again = uses.get(&x).is_some_and(|&n| n > 2);
                if uses.get(&x).is_none_or(|&n| n < 2) || (read_again && !self.capture) || x == rv {
                    continue;
                }
                let kind = body.iter().enumerate().find_map(|(ki, kl)| {
                    let a = args(positive(v, *kl, "kind")?);
                    (var_of(a.first()) == Some(x)).then(|| str_of(a.get(1)).map(|k2| (ki, k2)))?
                });
                let Some((ki, k2)) = kind else { continue };
                if !single_field(&k, &fname) {
                    continue;
                }
                if read_again {
                    let name_of = format!("C{}", captures.len() + 1);
                    parts.push(serde_json::json!({"has": {"field": fname, "kind": k2, "pattern": format!("${name_of}"), "stopBy": "neighbor"}}));
                    captures.push((name_of, x));
                } else {
                    parts.push(serde_json::json!({"has": {"field": fname, "kind": k2, "stopBy": "neighbor"}}));
                }
                taken.extend([fi, ki]);
            }
            // The root's negated parent edges: `!field(_, "F", r)`, its first argument a wildcard. A matcher runs over
            // a file's tape, not a guest's (a quoted annotation's nodes have no tape in the wave): a rule of only a kind
            // and its parent edges (`nameref`'s) made a matcher alone lost every read inside a guest
            // (`quoted_annotations_are_read_as_their_code`). So such a root is taken only where the program binds a
            // guest's nodes, and its rule is kept too, led by `guest_of(r, _)` (t50 step 6).
            let fielded = parts.len() >= 2;
            if self.parents && (fielded || guests) {
                for (ni, nl) in body.iter().enumerate() {
                    let Lit::Atom(a) = nl.view() else { continue };
                    if !a.neg() || v.rel_name(a.rel()) != "field" || drop.contains(&ni) || taken.contains(&ni) {
                        continue;
                    }
                    let a = args(a);
                    if let ([TermRef::Wild, f, n], Some(fname)) = (a.as_slice(), str_of(a.get(1))) && matches!(f, TermRef::Str(_)) && var_of(Some(n)) == Some(rv) {
                        parts.push(serde_json::json!({"not": {"inside": {"pattern": "$_P", "field": fname, "stopBy": "neighbor"}}}));
                        taken.push(ni);
                    }
                }
            }
            if parts.len() < 2 || captures.len() > MOST_CAPTURES {
                continue;
            }
            if !fielded {
                guest_roots.push(rv);
            }
            drop.extend(taken);
            let matcher = serde_json::json!({"language": "python", "rule": {"all": parts}}).to_string();
            added.push((rv, matcher, captures));
        }
        if added.is_empty() {
            return Ok(Step::Keep);
        }
        self.rewritten += 1;
        let documents: Vec<String> = (1..=added.len()).map(|n| format!("rr_ast_d{n}")).collect();
        let mut w = out.rule().head_from(v, r, r.head());
        for ((node, matcher, captures), document) in added.iter().zip(&documents) {
            let caps: Vec<(&str, T<'_>)> = captures.iter().map(|(n, s)| (n.as_str(), T::Var(name(v, r, *s)))).collect();
            w = w.ast(T::Var(document), T::Var(name(v, r, *node)), matcher, &caps);
        }
        for (i, l) in body.iter().enumerate() {
            if !drop.contains(&i) {
                w = w.lit(v, r, *l);
            }
        }
        w.finish()?;
        // A guest's nodes, which the matcher does not see: the rule as written, from the guest relation that binds them.
        for &rv in &guest_roots {
            let mut g = out.rule().head_from(v, r, r.head()).atom("guest_of", &[T::Var(name(v, r, rv)), T::Wild]);
            for l in &body {
                g = g.lit(v, r, *l);
            }
            g.finish()?;
        }
        Ok(Step::Written)
    }
    fn finish(&mut self, cx: &Cx<'_>, _b: &mut Builder<'_>) -> Result<()> {
        let n = self.rewritten;
        if n > 0 {
            cx.decide("tree patterns as matchers (decision 0106)", || format!("{n} rules' kind and field parts run as the transducer's matchers"));
        }
        Ok(())
    }
}

// ---- ast literals as matcher relations ----

/// The `ast` literals over the matchers' relations: each relation, its matcher's text and the names it captures
/// (`out`; a literal naming more than [`MOST_CAPTURES`] is left as written).
#[derive(Default)]
struct MatcherRelations {
    /// Each distinct matcher (text, captured names), numbered in its content's order, not the rules': a program's
    /// names do not depend on the order its rules come in.
    texts: Vec<(String, Vec<String>)>,
    /// Whether a written rule reads `docof`.
    docof: bool,
    out: Matchers,
}

/// The relation of the `k`th distinct matcher, capturing `m` names.
fn relation(k: usize, m: usize) -> String {
    if m == 0 { format!("{PREFIX}{k}") } else { format!("{PREFIX}{k}_{m}") }
}

/// The names an `ast` literal's matcher text binds to text, not nodes: the names its `transform` makes, and the named
/// groups of its regexes that no pattern binds as a metavariable (a group binds its text, as the data layer's
/// `capture.NAME` reads it; a metavariable of the same name wins). The matcher wave binds them so (`ast_wave`).
pub fn transformed(text: &str) -> BTreeSet<String> {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(text) else { return BTreeSet::new() };
    let mut made: BTreeSet<String> = v.get("transform").and_then(|t| t.as_object()).map(|t| t.keys().cloned().collect()).unwrap_or_default();
    fn strings<'v>(v: &'v serde_json::Value, key: Option<&'v str>, out: &mut Vec<(Option<&'v str>, &'v str)>) {
        match v {
            serde_json::Value::Object(o) => o.iter().for_each(|(k, x)| strings(x, Some(k), out)),
            serde_json::Value::Array(a) => a.iter().for_each(|x| strings(x, key, out)),
            serde_json::Value::String(s) => out.push((key, s)),
            _ => {}
        }
    }
    let mut all = Vec::new();
    strings(&v, None, &mut all);
    let metavariable = |name: &str| all.iter().any(|(key, s)| *key != Some("regex") && regex::Regex::new(&format!(r"\$(?:\$\$)?{name}\b")).is_ok_and(|r| r.is_match(s)));
    for (_, s) in all.iter().filter(|(key, _)| *key == Some("regex")) {
        if let Ok(regex) = regex::Regex::new(s) {
            made.extend(regex.capture_names().flatten().filter(|name| !metavariable(name)).map(str::to_owned));
        }
    }
    made
}

impl RulePass for MatcherRelations {
    const NAME: &'static str = "ast literals as matcher relations";
    fn begin(&mut self, cx: &Cx<'_>) -> Result<Select> {
        let v = cx.v();
        let mut texts: BTreeSet<(String, Vec<String>)> = BTreeSet::new();
        let mut set = crate::code_rule_dsl::logic::program_image::manager::RuleSet::new();
        for r in v.rules() {
            for l in r.body() {
                if let Lit::Ast { matcher, captures, .. } = l.view()
                    && captures.count() <= MOST_CAPTURES
                {
                    texts.insert((v.text(matcher).to_owned(), captures.map(|(n, _)| v.text(n).to_owned()).collect()));
                    set.insert(r.id());
                }
            }
        }
        self.texts = texts.into_iter().collect();
        Ok(Select::Rules(set))
    }
    fn rule(&mut self, cx: &Cx<'_>, r: RuleRef<'_>, out: &mut RuleOut<'_, '_>) -> Result<Step> {
        let v = cx.v();
        // The variables each literal reads, and the head's.
        let head = head_vars(r);
        let body: Vec<LitRef<'_>> = r.body().collect();
        let reads: Vec<BTreeSet<Slot>> = body.iter().map(|l| lit_vars(*l)).collect();
        // Each literal's relation, named before the rule is written.
        let mut rels = Vec::new();
        for l in &body {
            if let Lit::Ast { matcher, captures, .. } = l.view()
                && captures.count() <= MOST_CAPTURES
            {
                let names: Vec<String> = captures.map(|(n, _)| v.text(n).to_owned()).collect();
                let k = self.texts.iter().position(|(t, n)| t == v.text(matcher) && *n == names).expect("numbered in begin");
                rels.push(out.builder().rel(&relation(k, names.len())));
            }
        }
        let mut rels = rels.into_iter();
        let mut w = out.rule().head_from(v, r, r.head());
        for (i, l) in body.iter().enumerate() {
            match l.view() {
                Lit::Ast { document, node, captures, .. } if captures.count() <= MOST_CAPTURES => {
                    let mut a = vec![T::Var(name(v, r, node))];
                    a.extend(captures.map(|(_, s)| T::Var(name(v, r, s))));
                    w = w.atom(rels.next().expect("named above"), &a);
                    let elsewhere = head.contains(&document) || reads.iter().enumerate().any(|(j, x)| j != i && x.contains(&document));
                    if elsewhere {
                        self.docof = true;
                        w = w.atom("docof", &[T::Var(name(v, r, node)), T::Var(name(v, r, document))]);
                    }
                }
                _ => w = w.lit(v, r, *l),
            }
        }
        w.finish()?;
        Ok(Step::Written)
    }
    fn finish(&mut self, cx: &Cx<'_>, b: &mut Builder<'_>) -> Result<()> {
        let v = cx.v();
        let mut inputs: Vec<String> = v.inputs().map(|a| v.text(a).to_owned()).collect();
        let before = inputs.len();
        for (k, (text, names)) in self.texts.iter().enumerate() {
            let rel = relation(k, names.len());
            // A name of the rule's `transform` or only a regex's named group binds text (a symbol); every other name (a
            // metavariable), and the root, a node.
            let made = transformed(text);
            let text_of = |n: &String| made.contains(n) || crate::code_rule_dsl::typing::file_local::regex_group_only(text, n);
            let types = std::iter::once("node").chain(names.iter().map(|n| if text_of(n) { "sym" } else { "node" }));
            let cols: Vec<(&str, &str)> = columns(&rel).iter().copied().zip(types).collect();
            b.fields().declare(&rel, &cols);
            if !inputs.contains(&rel) {
                inputs.push(rel.clone());
            }
            self.out.push((rel, text.clone(), names.clone()));
        }
        // `docof` is an input unless the program derives it already (`hiding` writes it as a view where documents
        // are hidden): then the rules read the view, and an input of the same name would have no statistics.
        let derived = v.rel("docof").is_some_and(|d| v.heads(d).next().is_some());
        let read = self.docof || v.rules().any(|r| r.body().filter_map(|l| l.atom()).any(|a| v.rel_name(a.rel()) == "docof"));
        if !self.out.is_empty() && !derived && !inputs.iter().any(|r| r == "docof") && read {
            if v.decl_of("docof").is_none() {
                b.fields().declare("docof", &[("n", "place"), ("d", "number")]);
            }
            inputs.push("docof".to_owned());
        }
        if inputs.len() != before {
            b.fields().set_inputs(&inputs);
        }
        Ok(())
    }
}

// ---- text tests on nodes ----

/// A text test on a node (`@rx(w, re) = 1` with `w` a node) tests the node's text: `text(w, t), @rx(t, re) = 1`, `t`
/// fresh. Unrewritten, the test read the node's id as a string and held for no node. A node is a variable a positive
/// atom binds in a `node` or `loc` column.
struct NodeSubjects;

/// A text test in a rule body: `@op($s, patterns) = 1` (holds) or `= 0` (fails).
fn test_of<'v>(v: &Version, l: LitRef<'v>) -> Option<(crate::code_rule_dsl::logic::program_image::AtomId, Vec<TermRef<'v>>, i64)> {
    let Lit::Cmp { l: TermRef::Call(op, a), op: CmpOp::Eq, r: TermRef::Int(x @ (0 | 1)) } = l.view() else { return None };
    is_test(v.text(op)).then(|| (op, a.collect(), x))
}

impl RulePass for NodeSubjects {
    const NAME: &'static str = "text tests on nodes test their text";
    fn rule(&mut self, cx: &Cx<'_>, r: RuleRef<'_>, out: &mut RuleOut<'_, '_>) -> Result<Step> {
        let v = cx.v();
        let mut nodes: HashSet<Slot> = HashSet::new();
        for l in r.body() {
            let Lit::Atom(a) = l.view() else { continue };
            if a.neg() {
                continue;
            }
            let types: Option<Vec<&str>> = v.decl_of(v.rel_name(a.rel())).map(|d| d.cols().map(|(_, t)| v.text(t)).collect());
            for (c, t) in a.args().enumerate() {
                if let (TermRef::Var(s), Some(ty)) = (t, types.as_ref().and_then(|ts| ts.get(c)))
                    && (*ty == "node" || *ty == "place") {
                        nodes.insert(s);
                    }
            }
        }
        let body: Vec<LitRef<'_>> = r.body().collect();
        let rewritten: Vector<usize> = body.iter().enumerate().filter(|(_, l)| test_of(v, **l).is_some_and(|(_, a, _)| matches!(a.first(), Some(TermRef::Var(s)) if nodes.contains(s)))).map(|(i, _)| i).collect();
        if rewritten.is_empty() {
            return Ok(Step::Keep);
        }
        // Fresh names counted per rule, the first a rule does not hold: a rule's names do not depend on the others'.
        let mut held: HashSet<String> = r.vars().map(|a| v.text(a).to_owned()).collect();
        let mut count = 0;
        let fresh_names: Vec<String> = rewritten.iter().map(|_| fresh(&mut held, &mut count, "rr_node_text")).collect();
        let mut w = out.rule().head_from(v, r, r.head());
        let mut added: Vec<(Slot, &str)> = Vec::new();
        for (i, l) in body.iter().enumerate() {
            match rewritten.iter().position(|&x| x == i) {
                Some(k) => {
                    let (op, a, x) = test_of(v, *l).expect("a test");
                    let TermRef::Var(s) = a[0] else { unreachable!("a node") };
                    let t = fresh_names[k].as_str();
                    let call: Vec<T<'_>> = std::iter::once(T::Var(t)).chain(a[1..].iter().map(|x| t_of(r, *x))).collect();
                    w = w.cmp(T::CallAtom(op, call), CmpOp::Eq, T::Int(x));
                    added.push((s, t));
                }
                None => w = w.lit(v, r, *l),
            }
        }
        for (s, t) in added {
            w = w.atom("text", &[T::Var(name(v, r, s)), T::Var(t)]);
        }
        w.finish()?;
        Ok(Step::Written)
    }
}

// ---- a node read in a head is read in the body ----

/// A node read (`syntax::NODE_READS`) in a rule's head, `len(n, @text_len(n)) :- …`, is read in its body: the head's
/// argument that calls it becomes a fresh variable, bound by `v = <the argument>` in the body, where every other node
/// read stands (`NodeReads` writes them so). In the head, the run read it in no batch where the rule was located
/// (decision 0665: its located form's cross part reads it again, its binding of the long-text nodes holding no batch),
/// and it made no row.
struct HeadReads;

/// Whether term `t` calls a node read.
fn reads_a_node(v: &Version, t: TermRef<'_>) -> bool {
    match t {
        TermRef::Call(f, mut args) => crate::code_rule_dsl::facts::vtab::syntax::NODE_READS.contains(&v.text(f)) || args.any(|a| reads_a_node(v, a)),
        _ => false,
    }
}

/// The head's arguments that call a node read, each the variable named next in `names`.
struct Hoisted<'a> {
    v: &'a Version,
    names: &'a [crate::code_rule_dsl::logic::program_image::AtomId],
    next: usize,
}

impl Rewrite for Hoisted<'_> {
    fn term(&mut self, site: crate::code_rule_dsl::logic::program_image::build::Site<'_>, t: TermRef<'_>) -> Option<T<'static>> {
        use crate::code_rule_dsl::logic::program_image::build::Site;
        // Asked of each argument before its own arguments: the whole argument is the one hoisted.
        (matches!(site, Site::Head(_)) && reads_a_node(self.v, t)).then(|| {
            self.next += 1;
            T::VarAtom(self.names[self.next - 1])
        })
    }
}

impl RulePass for HeadReads {
    const NAME: &'static str = "a node read in a head is read in the body";
    fn rule(&mut self, cx: &Cx<'_>, r: RuleRef<'_>, out: &mut RuleOut<'_, '_>) -> Result<Step> {
        let v = cx.v();
        let read: Vec<TermRef<'_>> = r.head().args().filter(|&t| reads_a_node(v, t)).collect();
        if read.is_empty() {
            return Ok(Step::Keep);
        }
        let mut held: HashSet<String> = r.vars().map(|a| v.text(a).to_owned()).collect();
        let mut count = 0;
        let names: Vec<_> = read.iter().map(|_| fresh(&mut held, &mut count, "rr_head_read")).map(|n| out.builder().atom(&n)).collect();
        let mut w = out.rewriting(&mut Hoisted { v, names: &names, next: 0 });
        for (&t, &n) in read.iter().zip(&names) {
            w = w.cmp(T::VarAtom(n), CmpOp::Eq, t_of(r, t));
        }
        w.finish()?;
        Ok(Step::Written)
    }
}

// ---- a bound node's per-node values are read ----

/// `core.rerail`'s per-node relations a node read answers (decision 0353 step 3), each with its read: `text`'s at any
/// length, and the values `CoreRows::node` makes (`syntax::LongTexts`). (`structural_*` is a view of the tape,
/// `tape_rows`: its lookup by node reads it in place.)
const NODE_READ_OF: [(&str, &str); 4] = [
    ("text", "rr_node_text_any"),
    ("name", "rr_node_name"),
    ("comment", "rr_node_comment"),
    ("strprefix", "rr_node_strprefix"),
];

/// The per-node relations a program's shape states and their reads: `core.rerail`'s (`NODE_READ_OF`, and T's
/// `intval` and `op_t`, which the batch makes in either shape), or T's (`syntax::TRel`: `text`, `name`, `str`,
/// `strprefix`, `intval`, `op`), those of them the program takes as inputs. None for a program of neither.
fn node_reads_of(v: &Version) -> Vec<(&'static str, &'static str)> {
    use crate::code_rule_dsl::facts::vtab::syntax::TRel;
    let core = crate::code_rule_dsl::facts::core::core_names();
    let inputs: HashSet<&str> = v.inputs().map(|a| v.text(a)).collect();
    let of: Vec<(&'static str, &'static str)> = if !core.is_empty() && core.iter().all(|r| v.declares(r)) {
        NODE_READ_OF.into_iter().chain([TRel::Intval, TRel::Op].map(|r| (r.relation(true), r.read()))).collect()
    } else {
        TRel::ALL.into_iter().map(|r| (r.relation(false), r.read())).collect()
    };
    // `text` is read where a typed reader of it is an input (`TEXT_ALIASES`): a program that reads a token's text alone
    // has no `text` input of its own.
    of.into_iter().filter(|(rel, _)| inputs.contains(rel) || *rel == "text" && TEXT_ALIASES.iter().any(|a| inputs.contains(a))).collect()
}

/// `r(v, x)` of a per-node relation `r` of `core.rerail` (`NODE_READ_OF`), of a node `v` the rest of the body binds,
/// reads `v`'s value where the join reaches it: `x = @rr_node_<r>(v)` (decision 0353 step 3: a derived value computed
/// on demand; `text`'s at any length). No row of `r` is made for it, and no walk of every node of every document
/// makes them: on cold hogql that walk was 0.34 s of CPU for `text` alone, for the texts of the few nodes the rules
/// bind; on the bench's 300 files `structural_before` and `structural_after` were 27 MB of rows, for the few nodes
/// two rules read them of.
///
/// Only in `core.rerail`'s shape, where these are the values of a node's own source (T's holds some nodes' alone),
/// and only for a `v` that is a node a base or file-local relation binds, in a column that holds nodes alone
/// (`node_columns`): its read goes into the file's chunk (`file_local::passes::push`, decision 0292 §3), where the
/// batch holds the document the node is of. A `v` only a cross-file relation binds is bound in the cross part, where a
/// warm run's retraction would read the node's id in the edited file's document: its relation stays, with versions
/// (decision 0458). A span's `text` (`src_line`'s, a match's) is no node read's, and an atom that binds `v` itself
/// (`text(v, "x")`, or `v` read only by other such atoms) is a lookup by its value: both stay, and their rows are the
/// relation's.
struct NodeReads {
    /// The matchers' relations (`MatcherRelations`): their root and captures are tree nodes, declared `node`.
    matchers: BTreeSet<String>,
    /// Each relation's columns that hold nodes alone; empty outside `core.rerail`'s shape. Without the per-node
    /// relations themselves: their atoms are what is read, and bind no node (`r(v, "x")` alone is a lookup by value).
    nodes: HashMap<String, BTreeSet<usize>>,
    /// `nodes`, and the columns that hold a document's `source` span or its `src_line` spans (or nodes): `text`'s read
    /// answers those spans too (`LongTexts::text_any`, decision 0353 row 7), the other per-node reads do not.
    spans: HashMap<String, BTreeSet<usize>>,
    made: usize,
    /// By relation, the heads of the rules whose atoms of it stay (their node not known to be bound), each with why
    /// (`why_unbound`), for the decision.
    kept: BTreeMap<&'static str, BTreeMap<String, String>>,
    /// The split's file-local relations and its causes (`FileLocal`), for why a node is not known to be one.
    local: BTreeSet<String>,
    causes: BTreeMap<String, String>,
    /// `kept` as the decision reported it, at the pass's end (`text_rows_kept`).
    reported: BTreeMap<&'static str, BTreeMap<String, String>>,
    /// The per-node relations and their reads, as the program's shape states them (`node_reads_of`).
    of: Vec<(&'static str, &'static str)>,
    /// The node tests (`node_tests`): each relation `h` whose one rule is `h(v) :- r(v, _)` of a per-node relation `r`,
    /// and `r`. Its readers read `r(v, _)` in its place, and its rule goes.
    tests: HashMap<String, (&'static str, Vec<(CmpOp, i64)>)>,
}

/// The relations of `v` that only test a per-node relation of their one variable: `h(v) :- r(v, _)`, `r` one of
/// `NODE_READ_OF`, made by no other rule, no input or output, and read by positive atoms alone. An aggregate's cover
/// is one (`rr_cover(e) :- text(e, _)`, `rr::lower`'s cover of a group that only reads `e`'s text): stored so that a
/// join of several literals runs once, it read every node's `text` instead, 16 MB of rows on the bench for a test
/// every node passes. Read in place of the cover, the atom is its readers' node read where they bind the node.
fn node_tests(v: &Version, of: &[(&'static str, &'static str)]) -> HashMap<String, (&'static str, Vec<(CmpOp, i64)>)> {
    let mut rules_of: HashMap<&str, Vec<RuleRef<'_>>> = HashMap::new();
    for r in v.rules() {
        rules_of.entry(v.rel_name(r.head().rel())).or_default().push(r);
    }
    let ends: HashSet<&str> = v.inputs().chain(v.outputs()).map(|a| v.text(a)).collect();
    let mut tests: HashMap<String, (&'static str, Vec<(CmpOp, i64)>)> = HashMap::new();
    for (h, rules) in &rules_of {
        let [r] = rules[..] else { continue };
        if ends.contains(h) {
            continue;
        }
        let head: Vec<TermRef<'_>> = r.head().args().collect();
        let [TermRef::Var(x)] = head[..] else { continue };
        // Besides the atom, only guards of the node against a constant (`$e < 5764607523034234880`, the run's nodes
        // below its values'): its readers read them with the atom.
        let guard = |l: &LitRef<'_>| match l.view() {
            Lit::Cmp { l: TermRef::Var(y), op, r: TermRef::Int(c) } if y == x => Some((op, c)),
            _ => None,
        };
        let guards: Vec<(CmpOp, i64)> = r.body().filter_map(|l| guard(&l)).collect();
        let body: Vec<LitRef<'_>> = r.body().filter(|l| guard(l).is_none()).collect();
        let [l] = body[..] else { continue };
        let Lit::Atom(a) = l.view() else { continue };
        let Some(&(rel, _)) = of.iter().find(|(rel, _)| v.rel_name(a.rel()) == *rel).filter(|_| !a.neg()) else { continue };
        let a = args(a);
        if a.len() == 2 && matches!(a[0], TermRef::Var(n) if n == x) && matches!(a[1], TermRef::Wild | TermRef::Var(_)) && !matches!(a[1], TermRef::Var(y) if y == x) {
            tests.insert((*h).to_owned(), (rel, guards));
        }
    }
    // Read only by positive atoms: a negation or an aggregate of one keeps it.
    for r in v.rules() {
        for l in r.body() {
            match l.view() {
                Lit::Atom(a) if a.neg() => {
                    tests.remove(v.rel_name(a.rel()));
                }
                Lit::Agg { atom, .. } => {
                    tests.remove(v.rel_name(atom.rel()));
                }
                _ => {}
            }
        }
    }
    tests
}

/// core.rerail's base columns of the spans `text_any` reads off the source: a document's `source`, its lines and the
/// token relations' tokens (`token_text`'s, decision 0724 §3: a token is a position the tape stores), by the engine's
/// names and by the typed ones a rule writes (decision 0724 §4: `document_source`, `document_line`,
/// `document_line_by_number`, `node_to_first_token`, …), which the lowering reads as the engine's after this pass
/// (`lower::core`).
const LINE_SPANS: [(&str, usize); 19] = [
    ("source", 1),
    ("src_line", 2),
    ("document_source", 1),
    ("document_line", 1),
    ("document_line_by_number", 2),
    ("first_token", 1),
    ("last_token", 1),
    ("token_before", 1),
    ("token_after", 1),
    ("node_to_first_token", 1),
    ("node_to_last_token", 1),
    ("node_to_token_before", 1),
    ("node_to_token_after", 1),
    ("token_previous", 1),
    ("token_next", 1),
    ("place_to_first_token", 1),
    ("place_to_last_token", 1),
    ("place_to_token_before", 1),
    ("place_to_token_after", 1),
];

/// The typed readers of a place's text that are the engine's `text` to the lowering (decision 0724 §4, `lower::core::
/// ALIASES`): `token_text` and `place_text`. This pass reads them as `text`, so a token's text a rule binds is read in
/// place as a node's is (a token is a position the tape stores). Not `match_text` nor `line_text`: a match's and a
/// line's id is its number in its document and its text its own relation's (`Extra::match_reads`, 932e507f14;
/// `Extra::line_reads`, 7622dea3e2), no node read's.
const TEXT_ALIASES: [&str; 2] = ["token_text", "place_text"];

/// Relation `name`, as the engine's per-node read where it is a typed reader of one (`TEXT_ALIASES`).
fn read_name(name: &str) -> &str {
    if TEXT_ALIASES.contains(&name) { "text" } else { name }
}

/// The columns of `v`'s relations that hold nodes alone (and, with `more`, those base columns too): a base relation's, `core.rerail`'s declared `node`
/// (`facts::core::core_node_columns`) and a matcher's (`matchers`: its root and captures); and a file-local derived
/// relation's (`local`, the split's), each column every rule of it fills with a variable its body binds in such a
/// column, or with the empty value: the greatest such set, so a recursive relation keeps a column its base cases fill with nodes. Not a
/// cross-file relation's: a node it binds is read in the cross part, where an edit's old document is not the batch's,
/// so the read of a node a maintained rule retracts would read the edited file's (`NodeReads`).
fn node_columns(v: &Version, matchers: &BTreeSet<String>, local: &BTreeSet<String>, more: &[(&str, usize)]) -> HashMap<String, BTreeSet<usize>> {
    let mut core = crate::code_rule_dsl::facts::core::core_node_columns().clone();
    for &(rel, c) in more {
        core.entry(rel.to_owned()).or_default().push(c);
    }
    let derived: BTreeSet<&str> = v.rules().map(|r| v.rel_name(r.head().rel())).collect();
    let mut cols: HashMap<String, BTreeSet<usize>> = HashMap::new();
    for (rel, c) in &core {
        if !derived.contains(rel.as_str()) && v.declares(rel) {
            cols.insert(rel.clone(), c.iter().copied().collect());
        }
    }
    // A line's span (`src_line`'s): no node, but the reads answer it in place (`LongTexts::text_any` its text, the
    // others none), so `text(sp, t)` of a line a rule binds reads that line, and no line's text is made for it
    // (`text_demand`: a `text` row of a line made every line's text, D411's docstring lines all of a file's).
    for (rel, c) in line_columns(v) {
        if !derived.contains(rel.as_str()) {
            cols.insert(rel, c);
        }
    }
    for rel in matchers.iter().filter(|r| !derived.contains(r.as_str())) {
        if let Some(d) = v.decl_of(rel) {
            cols.insert(rel.clone(), d.cols().enumerate().filter(|(_, (_, t))| v.text(*t) == "node").map(|(i, _)| i).collect());
        }
    }
    for rel in derived.iter().filter(|r| local.contains(**r)) {
        let width = v.decl_of(rel).map_or(0, |d| d.cols().count());
        cols.insert((*rel).to_owned(), (0..width).collect());
    }
    loop {
        let mut changed = false;
        for r in v.rules() {
            let head = v.rel_name(r.head().rel());
            let Some(now) = cols.get(head) else { continue };
            let bound = node_bound(v, r, &cols);
            // The empty value (`unset`, -1, decision 0649) is no node, and neither its rows nor its read have its text:
            // `text` is a node's row, and the read finds no document for it. A column a rule fills with it still
            // holds nodes alone where it holds one (FAST002's `fast_param(f, p, x, -1, d)` for an unannotated parameter).
            let keep: BTreeSet<usize> = now.iter().copied().filter(|&c| matches!(r.head().args().nth(c), Some(TermRef::Var(x)) if bound.contains(&x)) || matches!(r.head().args().nth(c), Some(TermRef::Int(-1)))).collect();
            if keep.len() != now.len() {
                cols.insert(head.to_owned(), keep);
                changed = true;
            }
        }
        if !changed {
            return cols;
        }
    }
}

/// The line binders `v` reads (`src_line`'s span, 0724 §4's typed `document_line` and `document_line_by_number`) and
/// their line columns.
fn line_columns(v: &Version) -> HashMap<String, BTreeSet<usize>> {
    [("src_line", 2), ("document_line", 1), ("document_line_by_number", 2)].into_iter().filter(|(rel, _)| v.declares(rel)).map(|(rel, c)| (rel.to_owned(), BTreeSet::from([c]))).collect()
}

/// The variables of `r` a positive atom binds in a column of `cols`: nodes.
fn node_bound(v: &Version, r: RuleRef<'_>, cols: &HashMap<String, BTreeSet<usize>>) -> HashSet<Slot> {
    let mut bound = HashSet::new();
    for l in r.body() {
        let Lit::Atom(a) = l.view() else { continue };
        let Some(nodes) = cols.get(v.rel_name(a.rel())).filter(|_| !a.neg()) else { continue };
        for (c, t) in a.args().enumerate() {
            if let TermRef::Var(x) = t
                && nodes.contains(&c)
            {
                bound.insert(x);
            }
        }
    }
    // `x = y` with one of them a node: the other is that node (`$n = $a`, a lowering's alias).
    let eqs: Vec<(Slot, Slot)> = r
        .body()
        .filter_map(|l| match l.view() {
            Lit::Cmp { l: TermRef::Var(x), op: CmpOp::Eq, r: TermRef::Var(y) } => Some((x, y)),
            _ => None,
        })
        .collect();
    loop {
        let before = bound.len();
        for &(x, y) in &eqs {
            if bound.contains(&x) || bound.contains(&y) {
                bound.insert(x);
                bound.insert(y);
            }
        }
        if bound.len() == before {
            return bound;
        }
    }
}

/// What `why_unbound` reads of a `NodeReads`: its fields, borrowed apart from the ones its rules write.
struct Known<'a> {
    of: &'a [(&'static str, &'static str)],
    tests: &'a HashMap<String, (&'static str, Vec<(CmpOp, i64)>)>,
    nodes: &'a HashMap<String, BTreeSet<usize>>,
    local: &'a BTreeSet<String>,
    causes: &'a BTreeMap<String, String>,
}

impl Known<'_> {
    /// Why term `t`, the node of a per-node atom of rule `r` of relation `read`, is not known to be a node (`node_bound`): each positive
    /// atom that binds it, and why its column holds no node alone (`node_columns`). The decision names it, so a read
    /// left as rows says what would let it be read in place.
    fn why_unbound(&self, v: &Version, r: RuleRef<'_>, t: TermRef<'_>, read: &str) -> String {
        let TermRef::Var(x) = t else { return "its node is not a variable".to_owned() };
        let derived = |rel: &str| v.rules().any(|q| v.rel_name(q.head().rel()) == rel);
        let mut binders: Vec<String> = Vec::new();
        for l in r.body() {
            let Lit::Atom(a) = l.view() else { continue };
            if a.neg() {
                continue;
            }
            let rel = v.rel_name(a.rel());
            if rel == read {
                continue;
            }
            for (c, term) in a.args().enumerate() {
                if term.var() != Some(x) {
                    continue;
                }
                let why = if self.of.iter().any(|(p, _)| *p == rel) || self.tests.contains_key(rel) {
                    "a per-node value: a lookup by value".to_owned()
                } else if derived(rel) && self.nodes.get(rel).is_some_and(|cols| !cols.contains(&c)) {
                    format!("not every rule of it fills column {c} with a node")
                } else if derived(rel) && !self.local.contains(rel) {
                    format!("cross-file: {}", self.cross_root(rel))
                } else if derived(rel) {
                    "file-local, but not every rule of it fills it with a node".to_owned()
                } else {
                    format!("column {c} is not a node column")
                };
                binders.push(format!("{rel}[{c}]: {why}"));
            }
        }
        if binders.is_empty() {
            return format!("no positive atom binds ${}", name(v, r, x));
        }
        format!("${} bound by {}", name(v, r, x), binders.join(", "))
    }
    /// Relation `rel`'s cross-file cause, followed through the relations it reads to the one cross-file of its own:
    /// `a <- b <- c: c's cause`.
    fn cross_root(&self, rel: &str) -> String {
        let (mut at, mut chain) = (rel.to_owned(), vec![rel.to_owned()]);
        for _ in 0..32 {
            let Some(why) = self.causes.get(&at) else { return format!("{} (no cause recorded)", chain.join(" <- ")) };
            match why.strip_prefix("reads cross-file ").map(|r| r.split_whitespace().next().unwrap_or(r).to_owned()) {
                Some(next) if !chain.contains(&next) => {
                    chain.push(next.clone());
                    at = next;
                }
                _ => return format!("{}: {}", chain.join(" <- "), why.lines().next().unwrap_or(why)),
            }
        }
        chain.join(" <- ")
    }
}

/// Version `v` with the `text` atoms of the nodes its rules bind read as the node's text (`NodeReads`), and, by
/// per-node relation, the heads whose atoms of it stay rows, each with why its node is not known to be one.
pub fn text_rows_kept(v: Arc<Version>, matchers: BTreeSet<String>) -> Result<BTreeMap<String, BTreeMap<String, String>>> {
    let mut p = Pipeline::new("text by node", v);
    let mut pass = NodeReads { matchers, nodes: HashMap::new(), spans: HashMap::new(), made: 0, kept: BTreeMap::new(), local: BTreeSet::new(), causes: BTreeMap::new(), reported: BTreeMap::new(), tests: HashMap::new(), of: Vec::new() };
    p.rules(&mut pass);
    p.finish()?;
    Ok(pass.reported.into_iter().map(|(rel, heads)| (rel.to_owned(), heads)).collect())
}

impl RulePass for NodeReads {
    const NAME: &'static str = "a bound node's per-node values are read";
    fn begin(&mut self, cx: &Cx<'_>) -> Result<Select> {
        let v = cx.v();
        // The shape's per-node relations, as the projection takes the shape (`text_demand::projection_of`).
        self.of = node_reads_of(v);
        if self.of.is_empty() {
            return Ok(Select::Rules(crate::code_rule_dsl::logic::program_image::manager::RuleSet::new()));
        }
        let split = cx.get::<crate::code_rule_dsl::typing::file_local::FileLocal>()?;
        self.nodes = node_columns(v, &self.matchers, &split.local, &[]);
        // core.rerail's read of a text answers a line's span (`LongTexts::text_any`), and so does T's (`node_read`: a
        // line's id is read by `text_any`); `node_columns` binds a line in either shape. The other spans (a document's
        // source, the token relations') are core.rerail's read's alone.
        let spans_read = self.of.iter().any(|&(rel, read)| rel == "text" && read == "rr_node_text_any");
        self.spans = if spans_read { node_columns(v, &self.matchers, &split.local, &LINE_SPANS) } else { self.nodes.clone() };
        (self.local, self.causes) = (split.local.clone(), split.causes.iter().map(|(r, c)| (r.clone(), c.clone())).collect());
        let of = &self.of;
        self.nodes.retain(|rel, _| !of.iter().any(|(r, _)| r == rel));
        self.spans.retain(|rel, _| !of.iter().any(|(r, _)| r == rel));
        self.tests = node_tests(v, &self.of);
        Ok(Select::All)
    }
    fn rule(&mut self, cx: &Cx<'_>, r: RuleRef<'_>, out: &mut RuleOut<'_, '_>) -> Result<Step> {
        let v = cx.v();
        // A node test's rule: its readers read its atom instead (`node_tests`).
        if self.tests.contains_key(v.rel_name(r.head().rel())) {
            return Ok(Step::Drop);
        }
        let body: Vec<LitRef<'_>> = r.body().collect();
        let bound = node_bound(v, r, &self.nodes);
        let spans_bound = node_bound(v, r, &self.spans);
        // Each body atom of a per-node relation, or of a node test (`h(v)`, read as `r(v, _)`): its relation, its read,
        // and whether its node is bound.
        // A typed read (`line_text`, `match_text`, decision 0724 step 3) is read as its node read's counterpart
        // (`text`): a line's text off the source, as `text` of a line was (0353 row 7). Matched by its own name, a
        // program's `line_text` was no per-node read, and its lines' text was made as rows.
        let of = |l: &LitRef<'_>| match l.view() {
            Lit::Atom(a) if !a.neg() => {
                let written = v.rel_name(a.rel());
                let name = read_name(crate::code_rule_dsl::facts::core::counterpart(written));
                let rel = self.tests.get(written).map(|t| t.0).or_else(|| self.of.iter().find(|(rel, _)| name == *rel).map(|&(rel, _)| rel))?;
                let read = self.of.iter().find(|(x, _)| *x == rel).expect("a per-node relation").1;
                let a = args(a);
                let arity = if self.tests.contains_key(written) { 1 } else { 2 };
                let bound = if rel == "text" { &spans_bound } else { &bound };
                Some((rel, read, a.len() == arity && matches!(a[0], TermRef::Var(x) if bound.contains(&x))))
            }
            _ => None,
        };
        let tested = |l: &LitRef<'_>| matches!(l.view(), Lit::Atom(a) if self.tests.contains_key(v.rel_name(a.rel())));
        // `op_at(n, i, o)` of a bound node at a known place, a constant or a variable another positive atom binds:
        // `o = @rr_node_op_at(n, i), o != ""`; negated, with `o` a wildcard or a constant, `@rr_node_op_at(n, i) = ""`
        // or `!= o` (`""`: no operator there, `core_rr::node_ops`).
        let binds = |x: Slot, me: usize| body.iter().enumerate().any(|(j, l)| j != me && matches!(l.view(), Lit::Atom(a) if !a.neg() && v.rel_name(a.rel()) != "op_at" && a.args().any(|t| t.var() == Some(x))));
        let op_at: Vec<usize> = body
            .iter()
            .enumerate()
            .filter(|(i, l)| match l.view() {
                Lit::Atom(a) if v.rel_name(a.rel()) == "op_at" => {
                    let neg = a.neg();
                    let a = args(a);
                    let ok = a.len() == 3
                        && matches!(a[0], TermRef::Var(x) if bound.contains(&x))
                        && match a[1] {
                            TermRef::Int(_) => true,
                            TermRef::Var(x) => binds(x, *i),
                            _ => false,
                        }
                        && (!neg || matches!(a[2], TermRef::Wild | TermRef::Str(_)));
                    if !ok {
                        let known = Known { of: &self.of, tests: &self.tests, nodes: &self.nodes, local: &self.local, causes: &self.causes };
                        let why = if matches!(a[0], TermRef::Var(x) if bound.contains(&x)) { "its place is not known".to_owned() } else { known.why_unbound(v, r, a[0], "op_at") };
                        self.kept.entry("op_at").or_default().entry(v.rel_name(r.head().rel()).to_owned()).or_insert(why);
                    }
                    ok
                }
                _ => false,
            })
            .map(|(i, _)| i)
            .collect();
        // A line's text the rule tests (`contains("x", t)`, `!prefix("#", t)`) stays an atom: the vocabulary answers the
        // test once per string (`TextRelations`, `TEXT_COLUMNS`' `line_text`, cac49a0c71), where a read in place tests
        // each row's. One no test reads (a measure, a copy out) is read in place, never made (9d0fe40fe7).
        let lines = node_bound(v, r, &line_columns(v));
        let tested_line = |l: &LitRef<'_>| match l.view() {
            Lit::Atom(a) if !a.neg() => match args(a).as_slice() {
                [TermRef::Var(sp), TermRef::Var(t)] if lines.contains(sp) => body.iter().any(|m| test_of(v, *m).is_some_and(|(_, xs, _)| matches!(xs.first(), Some(TermRef::Var(s)) if s == t))),
                _ => false,
            },
            _ => false,
        };
        let mut read: Vec<(usize, &'static str)> = Vec::new();
        for (i, l) in body.iter().enumerate() {
            match of(l) {
                Some(("text", _, true)) if tested_line(l) => {
                    self.kept.entry("text").or_default().entry(v.rel_name(r.head().rel()).to_owned()).or_insert_with(|| "a line's text it tests: the vocabulary answers the test".to_owned());
                }
                Some((_, f, true)) => read.push((i, f)),
                Some((rel, _, false)) => {
                    let why = match l.view() {
                        Lit::Atom(a) => match args(a).first() {
                            Some(&t) => Known { of: &self.of, tests: &self.tests, nodes: &self.nodes, local: &self.local, causes: &self.causes }.why_unbound(v, r, t, rel),
                            None => "it has no node column".to_owned(),
                        },
                        _ => unreachable!("a per-node atom"),
                    };
                    self.kept.entry(rel).or_default().entry(v.rel_name(r.head().rel()).to_owned()).or_insert(why);
                }
                None => {}
            }
        }
        if read.is_empty() && op_at.is_empty() && !body.iter().any(tested) {
            return Ok(Step::Keep);
        }
        // A fresh name for each `r(v, _)`'s value, the first a rule does not hold.
        let mut held: HashSet<String> = r.vars().map(|a| v.text(a).to_owned()).collect();
        let mut count = 0;
        let fresh_names: Vec<String> = read.iter().map(|_| fresh(&mut held, &mut count, "rr_text_of")).collect();
        let mut w = out.rule().head_from(v, r, r.head());
        for (i, l) in body.iter().enumerate() {
            if op_at.contains(&i)
                && let Lit::Atom(atom) = l.view()
            {
                let a = args(atom);
                let call = || T::Call("rr_node_op_at", vec![t_of(r, a[0]), t_of(r, a[1])]);
                w = match (atom.neg(), a[2]) {
                    (true, TermRef::Wild) => w.cmp(call(), CmpOp::Eq, T::Str("")),
                    (true, o) => w.cmp(call(), CmpOp::Ne, t_of(r, o)),
                    (false, TermRef::Wild) => w.cmp(call(), CmpOp::Ne, T::Str("")),
                    (false, o @ TermRef::Str(_)) => w.cmp(t_of(r, o), CmpOp::Eq, call()),
                    (false, o) => w.cmp(t_of(r, o), CmpOp::Eq, call()).cmp(t_of(r, o), CmpOp::Ne, T::Str("")),
                };
                self.made += 1;
                continue;
            }
            let Some(k) = read.iter().position(|&(x, _)| x == i) else {
                // A node test whose node is not bound reads its per-node atom as rows: `r(t, _)`.
                if tested(l)
                    && let Lit::Atom(atom) = l.view()
                {
                    let (rel, guards) = &self.tests[v.rel_name(atom.rel())];
                    let a = args(atom);
                    w = w.atom(*rel, &[t_of(r, a[0]), T::Wild]);
                    for &(op, c) in guards {
                        w = w.cmp(t_of(r, a[0]), op, T::Int(c));
                    }
                } else {
                    w = w.lit(v, r, *l);
                }
                continue;
            };
            let Lit::Atom(atom) = l.view() else { unreachable!("a per-node atom") };
            let a = args(atom);
            let TermRef::Var(node) = a[0] else { unreachable!("a bound node") };
            let call = T::Call(read[k].1, vec![T::Var(name(v, r, node))]);
            // A node test (`h(v)`) has no value: `v` has one, as `r(v, _)`, and its guards.
            w = match a.get(1).copied().unwrap_or(TermRef::Wild) {
                // `r(v, _)`: `v` has a value.
                TermRef::Wild => w.cmp(T::Var(&fresh_names[k]), CmpOp::Eq, call),
                t => w.cmp(t_of(r, t), CmpOp::Eq, call),
            };
            if let Lit::Atom(atom) = l.view()
                && let Some((_, guards)) = self.tests.get(v.rel_name(atom.rel()))
            {
                for &(op, c) in guards {
                    w = w.cmp(T::Var(name(v, r, node)), op, T::Int(c));
                }
            }
            self.made += 1;
        }
        w.finish()?;
        Ok(Step::Written)
    }
    fn finish(&mut self, cx: &Cx<'_>, b: &mut Builder<'_>) -> Result<()> {
        let (made, kept) = (self.made, std::mem::take(&mut self.kept));
        for (rel, heads) in &kept {
            cx.decide("a bound node's per-node values are read (decision 0353 step 3)", || {
                let heads: Vec<String> = heads.iter().map(|(h, why)| format!("{h} ({why})")).collect();
                format!("{rel} read as rows (a location not known to be a node) by {}", heads.join("; "))
            });
        }
        self.reported = kept;
        if made == 0 {
            return Ok(());
        }
        // A node read goes through the run's binding of `rr_long_text_node`, which holds the batch (`LongTexts`).
        let v = cx.v();
        b.fields().declare("rr_long_text_node", &[("n", "node")]);
        let mut inputs: Vec<String> = v.inputs().map(|a| v.text(a).to_owned()).collect();
        if !inputs.iter().any(|r| r == "rr_long_text_node") {
            inputs.push("rr_long_text_node".into());
            b.fields().set_inputs(&inputs);
        }
        cx.decide("a bound node's per-node values are read (decision 0353 step 3)", || format!("{made} atoms of per-node relations of nodes their rules bind read the node's value"));
        Ok(())
    }
}

// ---- long text twins ----

/// Rules reading `text(v, t)` of a node `v` whose kind no body fixes see `text` within its bound only
/// (`core_rr::TEXT_INLINE`): making every node's text at any length costs a run 40% more work (decision 0109). Each
/// such rule gets twins, one per non-empty set of those atoms, reading `t = @rr_node_text(v)` in their place: the
/// text of the nodes the rule binds, when past the bound (`LongTexts::long_text`). The rule and its twins together
/// read every text, each once. More than `MAX` such atoms in one rule keep the any-kind projection instead.
struct Twins {
    matchers: Matchers,
    /// The rules twinned, by id: their `text` atoms' places.
    by_rule: HashMap<crate::code_rule_dsl::logic::program_image::RuleId, Vector<usize>>,
    made: usize,
}

impl RulePass for Twins {
    const NAME: &'static str = "long text twins";
    fn begin(&mut self, cx: &Cx<'_>) -> Result<Select> {
        const MAX: usize = 3;
        let v = cx.v();
        let demand = text_demand::text_kind_demand(v, &self.matchers);
        let rules: Vec<RuleRef<'_>> = v.rules().collect();
        // A twin binds `v` by the rest of its body: an atom whose `text` alone binds `v` (`list_constant(v) :- text(v,
        // s), glob(…, s)`) is not twinned, and its rule keeps the any-kind projection.
        let bound = |r: RuleRef<'_>, i: usize| {
            let body: Vec<LitRef<'_>> = r.body().collect();
            let Some(Lit::Atom(text)) = body.get(i).map(|l| l.view()) else { return false };
            let Some(TermRef::Var(x)) = text.args().next() else { return false };
            body.iter().enumerate().filter(|(j, _)| *j != i).filter_map(|(_, l)| l.atom()).filter(|a| !a.neg() && v.rel_name(a.rel()) != "text").any(|a| a.args().any(|t| t.var() == Some(x)))
        };
        let mut by_rule: BTreeMap<usize, Vector<usize>> = BTreeMap::new();
        for (ri, i) in demand.any.into_iter().filter(|&(ri, i)| bound(rules[ri], i)) {
            by_rule.entry(ri).or_default().push(i);
        }
        let mut set = crate::code_rule_dsl::logic::program_image::manager::RuleSet::new();
        for (ri, atoms) in by_rule.into_iter().filter(|(_, a)| a.len() <= MAX) {
            set.insert(rules[ri].id());
            self.by_rule.insert(rules[ri].id(), atoms);
        }
        Ok(Select::Rules(set))
    }
    fn rule(&mut self, cx: &Cx<'_>, r: RuleRef<'_>, out: &mut RuleOut<'_, '_>) -> Result<Step> {
        let v = cx.v();
        let atoms = self.by_rule.remove(&r.id()).expect("selected in begin");
        let body: Vec<LitRef<'_>> = r.body().collect();
        // The rule as it was, then its twins: each rule's twins follow it, so a rule's place does not depend on what
        // other rules the program holds, and a twin serves its rule's readers. Fresh names are counted per rule: a
        // rule's twins do not depend on the others'.
        let mut w = out.rule().head_from(v, r, r.head());
        for l in &body {
            w = w.lit(v, r, *l);
        }
        w.finish()?;
        let mut count = 0usize;
        for set in 1..(1u32 << atoms.len()) {
            // Each twinned `text(v, t)`: `t = @rr_node_text(v)`, and `rr_long_text_node(v)` after the body.
            let mut swapped: Vec<(usize, Slot, String)> = Vec::new();
            for (bit, &i) in atoms.iter().enumerate().filter(|(b, _)| set >> b & 1 == 1) {
                let Lit::Atom(text) = body[i].view() else { continue };
                let a = args(text);
                let Some(TermRef::Var(node)) = a.first().copied() else { continue };
                let t = match a.get(1) {
                    Some(TermRef::Var(t)) => name(v, r, *t).to_owned(),
                    _ => {
                        count += 1;
                        format!("rr_long_text{count}_{bit}")
                    }
                };
                swapped.push((i, node, t));
            }
            let mut w = out.rule().head_from(v, r, r.head());
            for (i, l) in body.iter().enumerate() {
                match swapped.iter().find(|(j, _, _)| *j == i) {
                    Some((_, node, t)) => w = w.cmp(T::Var(t), CmpOp::Eq, T::Call("rr_node_text", vec![T::Var(name(v, r, *node))])),
                    None => w = w.lit(v, r, *l),
                }
            }
            // Expose the sparse domain to the join planner before evaluating the text functor.
            for (_, node, _) in &swapped {
                w = w.atom("rr_long_text_node", &[T::Var(name(v, r, *node))]);
            }
            w.finish()?;
            self.made += 1;
        }
        Ok(Step::Written)
    }
    fn finish(&mut self, cx: &Cx<'_>, b: &mut Builder<'_>) -> Result<()> {
        let made = self.made;
        if made == 0 {
            return Ok(());
        }
        let v = cx.v();
        b.fields().declare("rr_long_text_node", &[("n", "node")]);
        let mut inputs: Vec<String> = v.inputs().map(|a| v.text(a).to_owned()).collect();
        if !inputs.iter().any(|r| r == "rr_long_text_node") {
            inputs.push("rr_long_text_node".into());
            b.fields().set_inputs(&inputs);
        }
        cx.decide("long text twins (decision 0109)", || format!("{made} rules read text past the inline bound for the nodes they bind"));
        Ok(())
    }
}

// ---- implied set tests ----

/// Most patterns an implied set test takes (`ImpliedSets`): a bigger table is tested as written.
const IMPLIED_SET_MAX: usize = 4096;

/// A text test whose pattern is a variable taking a constant table's values (`contains(x, t)` for each deleted
/// name x of a table) implies the test of the whole table as one set (`contains(t, {…})`): it is added before it.
/// Over a text relation it becomes a vocabulary test (each string matched once, all patterns at a time), and the
/// pattern-at-a-time test runs only on the strings that pass, not on every string for every pattern.
struct ImpliedSets {
    added: usize,
}

/// Whether `rel` is an input of `v`.
fn is_input(v: &Version, rel: &str) -> bool {
    v.inputs().any(|a| v.text(a) == rel)
}

/// `rel`'s facts (not its about rows), each row's cells.
fn fact_rows(v: &Version, rel: &str) -> Option<Rows> {
    let f = v.facts(v.find(rel)?)?;
    Some(Rows::of_cells(f.rows()))
}

/// The values column `col` of `rel` can hold when they come from the program's constants alone: a fact relation's
/// (rows matching the atom's constants), a constant relation's (`typing::file_local::FileLocal::constants`), or a
/// derived column every rule fills from such a column or a literal (with its facts' values, where it has facts). A
/// superset is enough for its one reader, `ImpliedSets`. `None` where a value may come from anything else.
fn constant_domain(v: &Version, rel: &str, col: usize, visiting: &mut Vec<(String, usize)>) -> Option<BTreeSet<String>> {
    if visiting.iter().any(|(r, c)| r == rel && *c == col) || visiting.len() > 16 {
        return None;
    }
    let str_cell = |c: Option<&Cell>| match c {
        Some(Cell::Str(a)) => Some(v.text(*a).to_owned()),
        _ => None,
    };
    let rules: Vec<RuleRef<'_>> = v.rel(rel).map(|id| v.heads(id).collect()).unwrap_or_default();
    if rules.is_empty() {
        if is_input(v, rel) {
            return None;
        }
        let rows = fact_rows(v, rel)?;
        return rows.iter().map(|row| str_cell(row.get(col))).collect();
    }
    visiting.push((rel.to_owned(), col));
    // Its facts' values too: a relation of facts and rules holds both.
    let mut out = BTreeSet::new();
    let facts = fact_rows(v, rel).unwrap_or_default();
    for row in facts.iter() {
        let Some(s) = str_cell(row.get(col)) else {
            visiting.pop();
            return None;
        };
        out.insert(s);
    }
    for rule in rules {
        let got = match rule.head().args().nth(col) {
            Some(TermRef::Str(s)) => Some(BTreeSet::from([v.text(s).to_owned()])),
            Some(TermRef::Var(x)) => rule.body().find_map(|l| {
                let Lit::Atom(a) = l.view() else { return None };
                if a.neg() {
                    return None;
                }
                let c = a.args().position(|t| t.var() == Some(x))?;
                let arel = v.rel_name(a.rel());
                // A fact relation read with constants: only the rows that hold them.
                if v.heads(a.rel()).next().is_none()
                    && let Some(rows) = fact_rows(v, arel)
                {
                    if is_input(v, arel) {
                        return None;
                    }
                    let terms = args(a);
                    let matches = |row: &[Cell]| {
                        terms.iter().zip(row).all(|(t, c)| match (t, c) {
                            (TermRef::Str(x), Cell::Str(y)) => v.text(*x) == v.text(*y),
                            (TermRef::Int(x), Cell::Int(y)) => x == y,
                            (TermRef::Str(_) | TermRef::Int(_), _) => false,
                            _ => true,
                        })
                    };
                    return rows.iter().filter(|r| matches(r)).map(|row| str_cell(row.get(c))).collect();
                }
                constant_domain(v, arel, c, visiting)
            }),
            _ => None,
        };
        match got {
            Some(values) => out.extend(values),
            None => {
                visiting.pop();
                return None;
            }
        }
    }
    visiting.pop();
    Some(out)
}

impl RulePass for ImpliedSets {
    const NAME: &'static str = "implied set tests";
    fn rule(&mut self, cx: &Cx<'_>, r: RuleRef<'_>, out: &mut RuleOut<'_, '_>) -> Result<Step> {
        let v = cx.v();
        let mut extra: Vec<(crate::code_rule_dsl::logic::program_image::AtomId, Slot, BTreeSet<String>)> = Vec::new();
        for l in r.body() {
            let Some((op, a, 1)) = test_of(v, l) else { continue };
            let [TermRef::Var(s), TermRef::Var(p)] = a.as_slice() else { continue };
            let domain = r.body().find_map(|b| match b.view() {
                Lit::Atom(at) if !at.neg() => {
                    let c = at.args().position(|t| t.var() == Some(*p))?;
                    constant_domain(v, v.rel_name(at.rel()), c, &mut Vec::new())
                }
                _ => None,
            });
            if let Some(values) = domain.filter(|d| !d.is_empty() && d.len() <= IMPLIED_SET_MAX) {
                extra.push((op, *s, values));
            }
        }
        if extra.is_empty() {
            return Ok(Step::Keep);
        }
        self.added += extra.len();
        let mut w = out.rule().head_from(v, r, r.head());
        for (op, s, values) in &extra {
            let set = T::Call(SET, values.iter().map(|x| T::Str(x)).collect());
            w = w.cmp(T::CallAtom(*op, vec![T::Var(name(v, r, *s)), set]), CmpOp::Eq, T::Int(1));
        }
        for l in r.body() {
            w = w.lit(v, r, l);
        }
        w.finish()?;
        Ok(Step::Written)
    }
    fn finish(&mut self, cx: &Cx<'_>, _b: &mut Builder<'_>) -> Result<()> {
        let added = self.added;
        if added > 0 {
            cx.decide("implied set tests", || format!("{added} text tests of a constant table's values each gained the test of the whole table as one set"));
        }
        Ok(())
    }
}

// ---- text tests as relations ----

/// A test's patterns: one string, or a set `{a, b}`.
fn patterns(v: &Version, t: TermRef<'_>) -> Option<Vec<String>> {
    match t {
        TermRef::Str(s) => Some(vec![v.text(s).to_owned()]),
        TermRef::Call(f, a) if v.text(f) == SET => a.map(|x| if let TermRef::Str(s) = x { Some(v.text(s).to_owned()) } else { None }).collect(),
        _ => None,
    }
}

/// A text test: its operator, its string's variable, its patterns, and whether it holds.
fn as_test(v: &Version, l: LitRef<'_>) -> Option<(String, Slot, Vec<String>, bool)> {
    let (op, a, x) = test_of(v, l)?;
    let [TermRef::Var(s), p] = a.as_slice() else { return None };
    Some((v.text(op).to_owned(), *s, patterns(v, *p)?, x == 1))
}

fn same_term(a: TermRef<'_>, b: TermRef<'_>) -> bool {
    match (a, b) {
        (TermRef::Var(x), TermRef::Var(y)) => x == y,
        (TermRef::Wild, TermRef::Wild) | (TermRef::Top, TermRef::Top) => true,
        (TermRef::Int(x), TermRef::Int(y)) => x == y,
        (TermRef::Str(x), TermRef::Str(y)) => x == y,
        (TermRef::Call(f, xs), TermRef::Call(g, ys)) => f == g && xs.count() == ys.count() && xs.zip(ys).all(|(x, y)| same_term(x, y)),
        _ => false,
    }
}

/// Whether a rule of `head` with `width` literals, one of them `atom` and a holding test of `atom`'s string, is a
/// native test's definition: its head the atom's own distinct variables, in order, and nothing else in its body.
fn definition(head: AtomRef<'_>, atom: AtomRef<'_>, width: usize, holds: bool) -> bool {
    let h = args(head);
    let vars: HashSet<Slot> = h.iter().filter_map(|t| t.var()).collect();
    holds && width == 2 && !head.neg() && h.len() == atom.args().count() && h.iter().zip(atom.args()).all(|(x, y)| same_term(*x, y)) && vars.len() == h.len()
}

enum How {
    /// Over a batch's strings `s`: an atom of its input relation `strtest_<k>(s)`.
    Input { s: Slot },
    /// Over strings answered during the run, given by column `column` of atom `at` (of `input`): its native test.
    During { input: String, column: usize, at: usize },
    /// The rule is the native test's own definition.
    Defined { input: String, column: usize },
}

/// A text test `TextRelations` rewrites: its place in its rule, its operator and patterns (sorted, distinct), whether
/// it holds, and what it reads.
struct Plan {
    place: usize,
    key: (String, Vec<String>),
    holds: bool,
    how: How,
}

/// Turns each text test whose string a text relation of the same rule gives (`TEXT_COLUMNS`) into an atom over
/// the input relation `strtest_<k>(s)`, negated where the test is: rules then join on symbols, and the run fills
/// each relation from the vocabulary (decision 0037). Equal tests share one relation. The others stay per row.
///
/// And each `match_all("re", sp, m)` (core.rerail's built-in: `m` is each match of `re` in span `sp`'s text, as Rust's
/// `find_iter` finds them) into an atom over the input relation `matchall_<k>(sp, m)`, and each
/// `match_group("re", sp, m, g, gsp)` (`gsp` the span of named group `g` in match `m`) into one over
/// `matchgroup_<k>(sp, m, g, gsp)`, `k` the regex's (one per distinct regex, so the two agree on `m`), which the
/// batches fill (`facts::vtab::syntax`). The regex is a constant, in Rust `regex` syntax (W's).
///
/// And collects the markers of `fstring_template(n, "marker", v)` (W's `interpolation`): a constant, since the
/// batches parse each host once per marker (`facts::vtab::syntax::fstring`).
#[derive(Default)]
struct TextRelations {
    plans: HashMap<crate::code_rule_dsl::logic::program_image::RuleId, Vec<Plan>>,
    ids: BTreeMap<(String, Vec<String>), usize>,
    during: BTreeMap<(usize, String, usize), String>,
    defined: Vec<(String, String, usize, String, Vec<String>)>,
    regexes: BTreeMap<String, usize>,
    made: BTreeMap<String, bool>,
    tests: Vec<(String, Arc<Matcher>)>,
    specs: Vec<(String, Vec<String>)>,
    matches: Vec<Arc<regex::Regex>>,
    markers: Vec<String>,
}

/// The text columns of the program's relations: `TEXT_COLUMNS`, and each symbol column every writer of a derived
/// relation copies from one of them (a fixpoint), so a test on a copy is answered from the vocabulary too. And of
/// those, the columns answered during the run: a `TEXT_COLUMNS` relation the program derives (a node attribute
/// answered on request, decision 0174: `node_text`'s `@rr_node_text_any`) computes its strings after the batch's
/// vocabulary is made, and so does a copy with a writer that copies only such a column. Each relation's rules are
/// read by its head (`heads`): scanning every rule for every declaration in every round was quadratic in a combined
/// pack (O111).
fn vocabulary_columns(v: &Version) -> (HashMap<String, HashSet<usize>>, HashSet<(String, usize)>) {
    let derives = |rel: &str| v.rel(rel).is_some_and(|id| v.heads(id).next().is_some());
    let mut columns: HashMap<String, HashSet<usize>> = TEXT_COLUMNS.iter().map(|(n, c)| ((*n).to_owned(), c.iter().copied().collect())).collect();
    let mut answered: HashSet<(String, usize)> = TEXT_COLUMNS.iter().filter(|(n, _)| derives(n)).flat_map(|(n, c)| c.iter().map(|&c| ((*n).to_owned(), c))).collect();
    let inputs: HashSet<&str> = v.inputs().map(|a| v.text(a)).collect();
    let decls = v.decls();
    loop {
        let mut found = Vec::new();
        for d in &decls {
            let relation = v.text(d.name());
            // Facts and unknown external inputs can introduce symbols not in this batch's vocabulary.
            if fact_rows(v, relation).is_some_and(|rows| !rows.is_empty()) || (inputs.contains(relation) && !columns.contains_key(relation)) {
                continue;
            }
            let writers: Vec<RuleRef<'_>> = v.rel(relation).map(|id| v.heads(id).collect()).unwrap_or_default();
            if writers.is_empty() {
                continue;
            }
            for (column, (_, ty)) in d.cols().enumerate() {
                if !matches!(v.text(ty), "sym" | "symbol") || columns.get(relation).is_some_and(|cols| cols.contains(&column)) {
                    continue;
                }
                // Every producer must copy a text column's symbol. One computed or constant arm is enough
                // to make the rewrite unsafe: that arm's new values do not have strtest rows yet. A producer that
                // copies a batch's column gives a string the batch tested; one that copies only answered columns
                // gives strings tested during the run.
                let source = |rule: &RuleRef<'_>| -> Option<bool> {
                    let Some(TermRef::Var(value)) = rule.head().args().nth(column) else { return None };
                    let mut from = rule
                        .body()
                        .filter_map(|l| l.atom())
                        .filter(|a| !a.neg())
                        .flat_map(|atom| {
                            let rel = read_name(v.rel_name(atom.rel()));
                            let a = args(atom);
                            columns.get(rel).into_iter().flatten().filter(move |&&col| a.get(col).is_some_and(|t| t.var() == Some(value))).map(|&col| answered.contains(&(rel.to_owned(), col))).collect::<Vec<_>>()
                        })
                        .peekable();
                    from.peek()?;
                    Some(from.all(|a| a))
                };
                let sources: Option<Vec<bool>> = writers.iter().map(source).collect();
                if let Some(sources) = sources {
                    found.push((relation.to_owned(), column, sources.iter().any(|&a| a)));
                }
            }
        }
        if found.is_empty() {
            return (columns, answered);
        }
        for (relation, column, during) in found {
            if during {
                answered.insert((relation.clone(), column));
            }
            columns.entry(relation).or_default().insert(column);
        }
    }
}

/// `match_all` and `match_group` atoms as their regex's relation, the regex left out.
struct Regexes<'a> {
    v: &'a Version,
    numbers: &'a BTreeMap<String, usize>,
}

impl Regexes<'_> {
    /// The relation a `match_all` or `match_group` atom reads: its regex's, and whether it is a group's.
    fn of(&self, a: AtomRef<'_>) -> Option<(String, bool)> {
        let group = match self.v.rel_name(a.rel()) {
            "match_all" => false,
            "match_group" => true,
            _ => return None,
        };
        let Some(TermRef::Str(re)) = a.args().next() else { return None };
        let k = self.numbers[self.v.text(re)];
        Some((if group { format!("{GROUPS}{k}") } else { format!("{MATCHES}{k}") }, group))
    }
}

impl Rewrite for Regexes<'_> {
    fn atom_as(&mut self, a: AtomRef<'_>) -> Option<(String, bool, bool)> {
        self.of(a).map(|(rel, _)| (rel, a.neg(), a.gated()))
    }
    fn drop_arg(&mut self, a: AtomRef<'_>, c: usize) -> bool {
        c == 0 && self.of(a).is_some()
    }
}

impl RulePass for TextRelations {
    const NAME: &'static str = "text tests as relations";
    fn begin(&mut self, cx: &Cx<'_>) -> Result<Select> {
        let v = cx.v();
        let (vocabulary_columns, answered) = vocabulary_columns(v);
        let about = crate::code_rule_dsl::logic::program_image::About::of(v);
        let other_native: HashSet<&str> = about.natives.iter().filter(|n| n.kind != crate::code_rule_dsl::logic::program_image::NativeKind::TextTest).map(|n| v.rel_name(n.rel)).collect();
        let outputs: HashSet<&str> = v.outputs().map(|a| v.text(a)).collect();
        // Only a relation of that one rule, no output or input, with no facts and no other native, is made so.
        let mut heads: HashMap<&str, usize> = HashMap::new();
        for r in v.rules() {
            *heads.entry(v.rel_name(r.head().rel())).or_default() += 1;
        }
        let alone: HashSet<&str> = heads.into_iter().filter(|(h, n)| *n == 1 && !outputs.contains(h) && !is_input(v, h) && fact_rows(v, h).is_none() && !other_native.contains(h)).map(|(h, _)| h).collect();
        let row_mode = std::env::var("RERAIL_TEXT_TESTS").is_ok_and(|x| x == "row");
        let mut set = crate::code_rule_dsl::logic::program_image::manager::RuleSet::new();
        let mut markers: BTreeSet<String> = BTreeSet::new();
        // Planned first, rule by rule, then numbered: each test's relation, each native test's and each regex's number
        // follow their content's order (the test's operator and patterns, the regex's text), not the rules', so a
        // program's names do not depend on the order its rules come in (a pass on the version writes the rules it
        // rewrites after those it keeps), and an edit of one rule does not rename another's.
        for r in v.rules() {
            let body: Vec<LitRef<'_>> = r.body().collect();
            // Each string the rule's text relations give: from a batch's column (`None`), or else from the first atom
            // that gives it over an answered `TEXT_COLUMNS` relation itself (the atom, and its column). A string only
            // a copy of an answered column gives stays tested per row: a native reading the copy would keep the copy
            // whole (a relation a native reads is not factorized, `typing::file_local::FactorizeExports`), and with
            // it its reads of `node_text` in the cross-file part.
            let mut texts: HashMap<Slot, Option<(usize, usize)>> = HashMap::new();
            for (at, l) in body.iter().enumerate() {
                let Lit::Atom(a) = l.view() else { continue };
                if a.neg() {
                    continue;
                }
                // A typed reader of a place's text (`place_text`, `token_text`) is `text` here, as the lowering reads it.
                let rel = read_name(v.rel_name(a.rel()));
                let a = args(a);
                for &c in vocabulary_columns.get(rel).into_iter().flatten() {
                    let Some(TermRef::Var(x)) = a.get(c) else { continue };
                    if !answered.contains(&(rel.to_owned(), c)) {
                        texts.insert(*x, None);
                    } else if TEXT_COLUMNS.iter().any(|(t, _)| *t == rel) {
                        texts.entry(*x).or_insert(Some((c, at)));
                    }
                }
            }
            let mut plan = Vec::new();
            for (place, l) in body.iter().enumerate() {
                let Some((op, s, mut pats, holds)) = as_test(v, *l) else { continue };
                let Some(from) = texts.get(&s) else { continue };
                // `RERAIL_TEXT_TESTS=row`: a test over strings answered during the run stays per row, as before the
                // native test (to compare).
                if from.is_some() && row_mode {
                    continue;
                }
                pats.sort();
                pats.dedup();
                let key = (op, pats);
                // A string answered during the run: the test is a relation made natively, the rows of the atom that
                // gives the string whose string passes (keyed as the atom is, so a file-local atom's stays
                // file-local), its strings tested by the run's vocabulary. A holding test reads it in the atom's place
                // (its rows are the atom's that pass); a failing one reads its negation beside the atom.
                let how = match *from {
                    Some((column, at)) => {
                        let Lit::Atom(atom) = body[at].view() else { unreachable!("a text atom") };
                        let input = v.rel_name(atom.rel()).to_owned();
                        if alone.contains(v.rel_name(r.head().rel())) && definition(r.head(), atom, body.len(), holds) {
                            How::Defined { input, column }
                        } else {
                            How::During { input, column, at }
                        }
                    }
                    None => How::Input { s },
                };
                plan.push(Plan { place, key, holds, how });
            }
            let mut matching = false;
            for a in body.iter().filter_map(|l| l.atom()) {
                let rel = v.rel_name(a.rel());
                let t = args(a);
                match (rel, t.as_slice()) {
                    ("fstring_template", [_, TermRef::Str(m), _]) => {
                        markers.insert(v.text(*m).to_owned());
                    }
                    ("fstring_template", _) => return Err(format!("fstring_template takes a constant marker: fstring_template(n, \"{{...}}\", v), not {}", v.show_atom(r, a))),
                    ("match_all", [TermRef::Str(re), _, _]) | ("match_group", [TermRef::Str(re), _, _, _, _]) => {
                        self.regexes.insert(v.text(*re).to_owned(), 0);
                        matching = true;
                    }
                    ("match_all", _) => return Err(format!("match_all takes a constant regex, a span and its match: match_all(\"re\", sp, m), not {}", v.show_atom(r, a))),
                    ("match_group", _) => {
                        return Err(format!("match_group takes a constant regex, a span, its match, a group name and its span: match_group(\"re\", sp, m, g, gsp), not {}", v.show_atom(r, a)));
                    }
                    _ => {}
                }
            }
            if !plan.is_empty() || matching {
                set.insert(r.id());
            }
            if !plan.is_empty() {
                self.plans.insert(r.id(), plan);
            }
        }
        // The markers and regexes, each in its text's order.
        self.markers = markers.into_iter().collect();
        let keys: BTreeSet<(String, Vec<String>)> = self.plans.values().flatten().map(|p| p.key.clone()).collect();
        self.ids = keys.into_iter().enumerate().map(|(k, key)| (key, k)).collect();
        for (key, &k) in &self.ids {
            let rel = format!("{RELATION}{k}");
            let matcher = Matcher::new(&key.0, &key.1)?;
            cx.decide("text tests (decision 0037: a relation per distinct test, each string tested once)", || {
                let shown: Vec<String> = key.1.iter().take(6).map(|p| format!("{p:?}")).collect();
                let more = if key.1.len() > 6 { format!(", … {} in all", key.1.len()) } else { String::new() };
                format!("{rel} = @{}({{{}{more}}}): {}", key.0, shown.join(", "), matcher.describe())
            });
            self.tests.push((rel, Arc::new(matcher)));
            self.specs.push(key.clone());
        }
        // Each test over strings answered during the run, by the relation and column that give them: its native
        // relation.
        let during: BTreeSet<(usize, String, usize)> = self
            .plans
            .values()
            .flatten()
            .filter_map(|p| match &p.how {
                How::During { input, column, .. } => Some((self.ids[&p.key], input.clone(), *column)),
                _ => None,
            })
            .collect();
        self.during = during.into_iter().enumerate().map(|(n, key)| {
            let native = format!("{DURING}{}_{n}", key.0);
            (key, native)
        }).collect();
        for (k, (re, at)) in self.regexes.iter_mut().enumerate() {
            let rel = v.rules().flat_map(|r| r.body().filter_map(|l| l.atom()).collect::<Vec<_>>()).find(|a| matches!(a.args().next(), Some(TermRef::Str(x)) if v.text(x) == re.as_str()) && matches!(v.rel_name(a.rel()), "match_all" | "match_group")).map_or("match_all", |a| v.rel_name(a.rel()));
            self.matches.push(Arc::new(regex::Regex::new(re).map_err(|e| format!("{rel}({re:?}, …): {e}"))?));
            *at = k;
        }
        Ok(Select::Rules(set))
    }
    fn rule(&mut self, cx: &Cx<'_>, r: RuleRef<'_>, out: &mut RuleOut<'_, '_>) -> Result<Step> {
        let v = cx.v();
        let plan = self.plans.remove(&r.id()).unwrap_or_default();
        let body: Vec<LitRef<'_>> = r.body().collect();
        // Each literal's replacement: an atom (relation, the terms of literal `from`'s atom or the test's string,
        // negated or not), or none (dropped).
        let mut put: BTreeMap<usize, Option<(String, From, bool)>> = BTreeMap::new();
        // The atoms a holding native test stands for (its rows are theirs that pass).
        let mut replaced: Vector<usize> = rerail_blocks::vector::Vector::new();
        for Plan { place, key, holds, how } in plan {
            let k = self.ids[&key];
            match how {
                // The rule that is a native test's own definition, `h(x…) :- input(x…), test(x_c)` (as `rr::print`
                // writes one, and as this makes it): `h` is the native, read back as it was made, not a second native
                // under it.
                How::Defined { input, column } => self.defined.push((v.rel_name(r.head().rel()).to_owned(), input, column, key.0, key.1)),
                How::Input { s } => {
                    put.insert(place, Some((format!("{RELATION}{k}"), From::Var(s), !holds)));
                }
                How::During { input, column, at } => {
                    let native = self.during[&(k, input, column)].clone();
                    if holds && !replaced.contains(&at) {
                        replaced.push(at);
                        put.insert(at, Some((native, From::Atom(at), false)));
                        put.insert(place, None);
                    } else {
                        put.insert(place, Some((native, From::Atom(at), !holds)));
                    }
                }
            }
        }
        // Relations named before the rule is written.
        let rels: BTreeMap<usize, crate::code_rule_dsl::logic::program_image::RelId> = put.iter().filter_map(|(i, p)| p.as_ref().map(|(rel, _, _)| (*i, out.builder().rel(rel)))).collect();
        let mut rename = Regexes { v, numbers: &self.regexes };
        let mut w = out.rule().head_from(v, r, r.head());
        for (i, l) in body.iter().enumerate() {
            match put.get(&i) {
                Some(None) => {}
                Some(Some((_, from, neg))) => {
                    let terms: Vec<T<'_>> = match from {
                        From::Var(s) => vec![T::Var(name(v, r, *s))],
                        From::Atom(at) => body[*at].atom().map(|a| a.args().map(|t| t_of(r, t)).collect()).unwrap_or_default(),
                    };
                    w = w.atom_with(rels[&i], &terms, *neg, false);
                }
                None => w = w.lit_with(v, r, *l, &mut rename),
            }
        }
        w.finish()?;
        let made: Vec<(String, bool)> = body.iter().filter_map(|l| l.atom()).filter_map(|a| rename.of(a)).collect();
        self.made.extend(made);
        Ok(Step::Written)
    }
    fn finish(&mut self, cx: &Cx<'_>, b: &mut Builder<'_>) -> Result<()> {
        let v = cx.v();
        let mut inputs: Vec<String> = v.inputs().map(|a| v.text(a).to_owned()).collect();
        let before = inputs.len();
        let mut natives: Vec<(String, String, usize, String, Vec<String>)> = Vec::new();
        // Each native test's one rule orders it after its input, and is the test row by row: what an evaluator that
        // does not make it natively (a maintained form's pieces) derives instead.
        for ((k, input, column), native) in std::mem::take(&mut self.during) {
            let (op, pats) = self.specs[k].clone();
            let decl: Vec<(String, String)> = v.decl_of(&input).ok_or_else(|| format!("{input} is not declared"))?.cols().map(|(n, t)| (v.text(n).to_owned(), v.text(t).to_owned())).collect();
            let xs: Vec<String> = (0..decl.len()).map(|i| format!("x{i}")).collect();
            let a: Vec<T<'_>> = xs.iter().map(|x| T::Var(x)).collect();
            let set = T::Call(SET, pats.iter().map(|p| T::Str(p)).collect());
            b.rule().head(native.as_str(), &a).atom(input.as_str(), &a).cmp(T::Call(&op, vec![T::Var(&xs[column]), set]), CmpOp::Eq, T::Int(1)).finish()?;
            let cols: Vec<(&str, &str)> = decl.iter().map(|(n, t)| (n.as_str(), t.as_str())).collect();
            b.fields().declare(&native, &cols);
            natives.push((native, input, column, op, pats));
        }
        natives.extend(std::mem::take(&mut self.defined));
        if !natives.is_empty() {
            // As `program_facts::write_field` writes them: by the native's name, each one's patterns in order.
            let mut tests = b.about_rows("native_text_test");
            let mut pats = b.about_rows("native_text_pattern");
            let p = tests.first().or(pats.first()).map(|r| r[0]).unwrap_or_else(|| Cell::Str(b.atom(crate::code_rule_dsl::logic::program_image::ABOUT)));
            for (native, input, column, op, patterns) in natives {
                let rel = b.atom(&native);
                tests.retain(|r| r.get(1) != Some(&Cell::Str(rel)));
                pats.retain(|r| r.get(1) != Some(&Cell::Str(rel)));
                let (i, o) = (b.atom(&input), b.atom(&op));
                tests.push([p, Cell::Str(rel), Cell::Str(i), Cell::Int(column as i64), Cell::Str(o)]);
                for (n, pattern) in patterns.iter().enumerate() {
                    let pa = b.atom(pattern);
                    pats.push([p, Cell::Str(rel), Cell::Int(n as i64), Cell::Str(pa)]);
                }
            }
            let key = |b: &Builder<'_>, r: &[Cell]| match (r.get(1), r.get(2)) {
                (Some(Cell::Str(a)), Some(Cell::Int(n))) => (b.text(*a).to_owned(), *n),
                (Some(Cell::Str(a)), _) => (b.text(*a).to_owned(), 0),
                _ => (String::new(), 0),
            };
            tests.sort_by_cached_key(|r| key(b, r).0);
            pats.sort_by_cached_key(|r| key(b, r));
            b.fields().set_about_rows("native_text_test", tests);
            b.fields().set_about_rows("native_text_pattern", pats);
        }
        for (rel, _) in &self.tests {
            b.fields().declare(rel, &[("s", "sym")]);
            if !inputs.contains(rel) {
                inputs.push(rel.clone());
            }
        }
        for (rel, group) in std::mem::take(&mut self.made) {
            if group {
                b.fields().declare(&rel, &[("sp", "node"), ("m", "node"), ("g", "sym"), ("gsp", "node")]);
            } else {
                b.fields().declare(&rel, &[("sp", "node"), ("m", "node")]);
            }
            if !inputs.contains(&rel) {
                inputs.push(rel);
            }
        }
        if inputs.len() != before {
            b.fields().set_inputs(&inputs);
        }
        Ok(())
    }
}

/// What a test's replacement atom reads: the test's string, or the terms of the rule's atom at a place.
enum From {
    Var(Slot),
    Atom(usize),
}
