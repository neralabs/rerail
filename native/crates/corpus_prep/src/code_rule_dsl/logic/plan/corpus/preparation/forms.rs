//! Rust forms (`.form r FORM [reads s…] [args w…] [within n]`, `front::ast::Native::Form`), on the version (decision
//! 0281's path), in two passes:
//!
//! - `Forms`, before the program's demand: each declared relation's rules give way to one rule that only orders it
//!   (each node column over `node`, each other column a constant, each relation it reads read), and it is made a
//!   form. Its rules stay its definition in the rule file, and its form's tests' oracle.
//! - `FormDemand`, after the program's demand: a form whose every rule the transformation guarded by one demand
//!   relation on a column the form is keyed by (`magic_r_bf(n)`, `magic_r_fb(m)`: one for each binding its readers
//!   use) is made for the values those ask of their columns alone, where no such demand depends on the form; any
//!   other is made whole. Whole, a form reads the tape and what it names alone, so
//!   it is never in a recursive stratum (the planner refuses one there). The form's readers read its rows as any
//!   relation's, by index, whatever they bind.

use super::demand::{about_p, edit_native_rows};
use crate::code_rule_dsl::facts::vtab::syntax::forms;
use crate::code_rule_dsl::logic::program_image::fields::ProgramFields;
use crate::code_rule_dsl::logic::program_image::manager::{Cx, ProgramPass, ProgramW};
use crate::code_rule_dsl::logic::program_image::{About, ArchivedNativeSpec, CmpOp, Cell, Lit, NativeKind, Rows, T, TermRef, Version};
use std::collections::{BTreeMap, BTreeSet, HashSet};

type Result<T> = std::result::Result<T, String>;

/// The setting that declares a form.
pub const SETTING: &str = "form";

/// A `.form` declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declared {
    pub rel: String,
    pub form: String,
    pub reads: Vec<String>,
    pub args: Vec<String>,
    /// The relation of nodes its rows lie within (a pass's instance's nodes, `contexts::NODES`).
    pub within: Option<String>,
}

/// `text`, a `.form` setting's: `r FORM [reads s…] [args w…] [within n]`, quotes around a word dropped.
pub fn parse(text: &str) -> Result<Declared> {
    let words: Vec<&str> = text.split_whitespace().map(|w| w.trim_matches('"')).collect();
    let [rel, form, rest @ ..] = words.as_slice() else { return Err(format!("`.form {text}`: expected `.form r FORM [reads s…] [args w…] [within n]`")) };
    let (mut reads, mut args) = (Vec::new(), Vec::new());
    let (rest, within) = match rest {
        [rest @ .., "within", n] => (rest, Some((*n).to_owned())),
        _ => (rest, None),
    };
    let mut into: Option<&mut Vec<String>> = None;
    for w in rest {
        match *w {
            "reads" => into = Some(&mut reads),
            "args" => into = Some(&mut args),
            "within" => return Err(format!("`.form {text}`: `within` names one relation, last")),
            w => match into.as_deref_mut() {
                Some(list) => list.push(w.to_owned()),
                None => return Err(format!("`.form {text}`: {w} follows neither `reads` nor `args`")),
            },
        }
    }
    Ok(Declared { rel: (*rel).to_owned(), form: (*form).to_owned(), reads, args, within })
}

/// The relations `v` makes by Rust forms (its `.form` settings' first words).
pub fn relations(v: &Version) -> std::collections::BTreeSet<String> {
    ProgramFields::setting_values(v, SETTING).iter().filter_map(|t| t.split_whitespace().next().map(|w| w.trim_matches('"').to_owned())).collect()
}

/// `settings`' forms' reads renamed (`rename`: a relation's new name, as a pass renames the rules' reads of it): a
/// form reads what its relation's rules read, and lies within what they are bounded by. Whether one was.
pub fn rename_reads(settings: &mut [(String, String)], rename: impl Fn(&str) -> Option<String>) -> bool {
    let mut renamed = false;
    for (_, value) in settings.iter_mut().filter(|(k, _)| k == SETTING) {
        let mut reads = false;
        let words: Vec<String> = value
            .split_whitespace()
            .map(|w| {
                match w {
                    "reads" | "within" => reads = true,
                    "args" => reads = false,
                    _ if reads => {
                        if let Some(r) = rename(w) {
                            renamed = true;
                            return r;
                        }
                    }
                    _ => {}
                }
                w.to_owned()
            })
            .collect();
        *value = words.join(" ");
    }
    renamed
}

/// Renames the relations of the forms in `settings` (`.form`, read as settings until `Forms` makes them), each form's
/// relation and each relation it reads: a merge of identical relations (`merge::MergeIdentical`) reads a relation
/// merged by its class's name, in a form as in its rules (python/points-to-file's `pt_vroot` read `pt_attr_of`,
/// merged into scopes' `attr_of`). Whether one was.
pub fn rename_all(settings: &mut [(String, String)], rename: impl Fn(&str) -> Option<String>) -> bool {
    let mut renamed = false;
    for (_, value) in settings.iter_mut().filter(|(k, _)| k == SETTING) {
        let mut words: Vec<String> = value.split_whitespace().map(str::to_owned).collect();
        if let Some(r) = words.first().and_then(|w| rename(w)) {
            words[0] = r;
            renamed = true;
        }
        *value = words.join(" ");
    }
    rename_reads(settings, rename) || renamed
}

/// The version's declared forms, checked: each form registered with its relation's column types, each relation read
/// declared, no relation twice. A form of a relation the version does not declare, or declares with no rule of it (an
/// input here: a phase reading another's export), is another program's (a pack's settings go to each of the
/// programs it is split into: its phases, a pass's instances) and is passed over.
pub fn declared(v: &Version) -> Result<Vec<Declared>> {
    let mut out: Vec<Declared> = Vec::new();
    for text in ProgramFields::setting_values(v, SETTING) {
        let d = parse(&text)?;
        let bad = |why: String| format!("`.form {text}`: {why}");
        let Some(decl) = v.decl_of(&d.rel).filter(|_| v.rules().any(|r| v.rel_name(r.head().rel()) == d.rel)) else {
            crate::code_rule_dsl::logic::profile::decision("Rust forms of another program", || d.rel.clone());
            continue;
        };
        let types: Vec<&str> = decl.cols().map(|(_, t)| v.text(t)).collect();
        let form = forms::form(&d.form).ok_or_else(|| bad(format!("no Rust form {} is registered", d.form)))?;
        if form.columns() != types.as_slice() {
            return Err(bad(format!("{} makes columns {:?}, {} has {:?}", d.form, form.columns(), d.rel, types)));
        }
        if let Some(r) = d.reads.iter().chain(&d.within).find(|r| v.decl_of(r).is_none()) {
            // The relations declared under a name holding it (a rewrite's renaming of it), for the reader.
            let like: Vec<String> = v.decls().into_iter().map(|d| v.text(d.name()).to_owned()).filter(|n| n.contains(r.as_str())).collect();
            let ruled: BTreeSet<String> = v
                .rules()
                .filter(|x| v.rel_name(x.head().rel()) == d.rel)
                .flat_map(|x| x.body().filter_map(|l| match l.view() { Lit::Atom(a) => Some(v.rel_name(a.rel()).to_owned()), _ => None }).collect::<Vec<_>>())
                .collect();
            return Err(bad(format!("it reads {r}, which is not declared (declared: {like:?}; its rules read {ruled:?})")));
        }
        if out.iter().any(|o| o.rel == d.rel) {
            return Err(bad(format!("{} has two forms", d.rel)));
        }
        out.push(d);
    }
    Ok(out)
}

/// Makes each declared relation a form (module docs).
#[derive(Default)]
pub struct Forms {
    /// The relations made forms.
    pub made: Vec<String>,
}

impl ProgramPass for Forms {
    const NAME: &'static str = "Rust forms";
    fn run(&mut self, _cx: &Cx<'_>, w: &mut ProgramW<'_>) -> Result<()> {
        let input = w.input().clone();
        let v: &Version = &input;
        let declared = declared(v)?;
        if declared.is_empty() {
            return Ok(());
        }
        let b = w.on()?;
        let rels: HashSet<&str> = declared.iter().map(|d| d.rel.as_str()).collect();
        b.retain(|r| !rels.contains(v.rel_name(r.head().rel())));
        let p = about_p(b);
        let doc_cols = ProgramFields::docs(v);
        let doms = crate::code_rule_dsl::logic::plan::lower::domains_of(v).ok();
        let (mut forms_rows, mut reads_rows, mut args_rows, mut within_rows) = (Rows::new(), Rows::new(), Rows::new(), Rows::new());
        for d in &declared {
            ordering_rule(v, b, &d.rel, &d.reads, d.within.as_deref(), &doc_cols, doms.as_ref())?;
            let rel = Cell::Str(b.atom(&d.rel));
            forms_rows.push([p, rel, Cell::Str(b.atom(&d.form))]);
            for (i, r) in d.reads.iter().enumerate() {
                reads_rows.push([p, rel, Cell::Int(i as i64), Cell::Str(b.atom(r))]);
            }
            for (i, a) in d.args.iter().enumerate() {
                args_rows.push([p, rel, Cell::Int(i as i64), Cell::Str(b.atom(a))]);
            }
            if let Some(w) = &d.within {
                within_rows.push([p, rel, Cell::Str(b.atom(w))]);
            }
            self.made.push(d.rel.clone());
        }
        let drop: HashSet<String> = declared.iter().map(|d| d.rel.clone()).collect();
        edit_native_rows(b, "native_form", &drop, forms_rows);
        edit_native_rows(b, "native_form_read", &drop, reads_rows);
        edit_native_rows(b, "native_form_arg", &drop, args_rows);
        edit_native_rows(b, "native_form_within", &drop, within_rows);
        Ok(())
    }
}

/// `rel`'s rule that only orders it after what it reads: its first node column over `node` (over `within`, the nodes
/// its rows lie within, where it has one) and any other equal to it, each other column a constant, each relation in
/// `reads` read negated on its first node column (the form's first node).
fn ordering_rule(
    v: &Version,
    b: &mut crate::code_rule_dsl::logic::program_image::Builder<'_>,
    rel: &str,
    reads: &[String],
    within: Option<&str>,
    doc_cols: &BTreeMap<String, BTreeSet<usize>>,
    doms: Option<&crate::code_rule_dsl::logic::plan::lower::Domains>,
) -> Result<()> {
    let types: Vec<String> = v.decl_of(rel).ok_or_else(|| format!("{rel} is not declared"))?.cols().map(|(_, t)| v.text(t).to_owned()).collect();
    let vars: Vec<String> = (0..types.len()).map(|i| format!("rr_f{i}")).collect();
    let rel_docs = doc_cols.get(rel);
    let has_doc_rel = v.decl_of("doc").is_some();
    let rel_doms = doms.and_then(|m| m.get(rel));
    let mut o = b.open_rule();
    b.put_head(&mut o, rel, &vars.iter().map(|x| T::Var(x)).collect::<Vec<_>>());
    // The first node column over `node`, any other equal to it: no product of nodes.
    // Likewise for `doc` columns (decision 0729; lowered to `int` in `Version`, recorded in `ProgramFields::docs`):
    // bind through `node`'s doc column when a node is bound, or `doc(d, _, _)` when the relation carries `doc` without
    // `node`, so per-file location analysis sees it even after cone swapping drops its original rules.
    let mut first: Option<&str> = None;
    let mut first_doc: Option<&str> = None;
    for (i, (x, t)) in vars.iter().zip(&types).enumerate() {
        let is_doc = t == "doc" || (t == "int" && rel_docs.is_some_and(|d| d.contains(&i)));
        match t.as_str() {
            "node" => match first {
                Some(f) => b.put_cmp(&mut o, T::Var(x), CmpOp::Eq, T::Var(f)),
                None => {
                    first = Some(x);
                }
            },
            _ if is_doc => match first_doc {
                Some(d) => b.put_cmp(&mut o, T::Var(x), CmpOp::Eq, T::Var(d)),
                None => {
                    first_doc = Some(x);
                }
            },
            "sym"
                if !matches!(
                    rel_doms.and_then(|ds| ds.get(i)),
                    Some(
                        crate::code_rule_dsl::logic::plan::lower::Domain::Int
                            | crate::code_rule_dsl::logic::plan::lower::Domain::Node
                            | crate::code_rule_dsl::logic::plan::lower::Domain::Path
                    )
                ) =>
            {
                b.put_cmp(&mut o, T::Var(x), CmpOp::Eq, T::Str(""))
            }
            _ => b.put_cmp(&mut o, T::Var(x), CmpOp::Eq, T::Int(0)),
        }
    }
    if let Some(f) = first {
        match within {
            Some(w) => {
                b.put_atom(&mut o, w, &[T::Var(f)], false, false);
                if let Some(d) = first_doc {
                    b.put_atom(&mut o, "node", &[T::Var(d), T::Var(f), T::Wild, T::Wild, T::Wild], false, false);
                }
            }
            None => {
                let d_arg = first_doc.map_or(T::Wild, T::Var);
                b.put_atom(&mut o, "node", &[d_arg, T::Var(f), T::Wild, T::Wild, T::Wild], false, false);
            }
        }
    } else if let Some(d) = first_doc {
        if has_doc_rel {
            b.put_atom(&mut o, "doc", &[T::Var(d), T::Wild, T::Wild], false, false);
        } else {
            b.put_cmp(&mut o, T::Var(d), CmpOp::Eq, T::Int(0));
        }
    }
    // Each relation read on its first node column, the form's first node (or doc column when node-less): in the
    // form's file, as the form reads it. Read negated: it orders the form after the relation as a positive read does,
    // and an empty one (no guest's nodes) leaves the rule its rows, so preparation never takes the form for empty.
    for r in reads {
        if first_doc.is_some() && r == "doc" {
            continue;
        }
        let cols: Vec<String> = v.decl_of(r).ok_or_else(|| format!("{rel} reads {r}, which is not declared"))?.cols().map(|(_, t)| v.text(t).to_owned()).collect();
        let r_docs = doc_cols.get(r.as_str());
        let bound = first
            .and_then(|f| cols.iter().position(|t| t == "node").map(|i| (i, f)))
            .or_else(|| first_doc.and_then(|d| cols.iter().enumerate().position(|(i, t)| t == "doc" || (t == "int" && r_docs.is_some_and(|ds| ds.contains(&i)))).map(|i| (i, d))));
        let args: Vec<T<'_>> = (0..cols.len()).map(|i| match bound { Some((at, var)) if i == at => T::Var(var), _ => T::Wild }).collect();
        b.put_atom(&mut o, r.as_str(), &args, true, false);
    }
    b.close_rule(o)?;
    Ok(())
}

/// Keys each form by the demand that guards its rules (module docs).
#[derive(Default)]
pub struct FormDemand {
    /// Each form, and its demand relations with the column each asks (`None`: made whole).
    pub keyed: BTreeMap<String, Option<Vec<(usize, String)>>>,
    /// Whether a form's rules were written again unguarded: its demand's rules are then unread.
    pub unguarded: bool,
}

/// The demand relations `rel`'s rules are each guarded by (`magic_<rel>_…(x)`, `x` the head's column `c`, one of
/// `keyed`), with their columns; `None` when a rule has no such guard.
fn guarded(v: &Version, rel: &str, keyed: &[usize]) -> Option<Vec<(usize, String)>> {
    let prefix = format!("magic_{rel}_");
    let mut demand: Vec<(usize, String)> = Vec::new();
    let mut any = false;
    for r in v.rules().filter(|r| v.rel_name(r.head().rel()) == rel) {
        any = true;
        let head: Vec<TermRef<'_>> = r.head().args().collect();
        let guard = r.body().find_map(|l| {
            let Lit::Atom(a) = l.view() else { return None };
            let name = v.rel_name(a.rel());
            if a.neg() || !name.starts_with(&prefix) {
                return None;
            }
            let args: Vec<TermRef<'_>> = a.args().collect();
            let [TermRef::Var(x)] = args.as_slice() else { return None };
            let x = *x;
            let c = head.iter().position(|t| t.var() == Some(x))?;
            Some((c, name.to_owned()))
        });
        let (c, name) = guard?;
        if !keyed.contains(&c) {
            return None;
        }
        if !demand.contains(&(c, name.clone())) {
            demand.push((c, name));
        }
    }
    any.then_some(())?;
    // A demand made from what the form's rows make (its readers' recursion asks it again) would put the form in
    // their stratum: it is made whole instead.
    if demand.iter().any(|(_, d)| depends_on(v, d, rel)) {
        return None;
    }
    Some(demand)
}

/// Whether relation `from` reads `to`, through rules, natives' reads, gates, and request/answer boundaries
/// (`about.answers`, `guests::answering`), matching the planner's stratification graph.
fn depends_on(v: &Version, from: &str, to: &str) -> bool {
    let mut reads: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for r in v.rules() {
        let head = v.rel_name(r.head().rel()).to_owned();
        for l in r.body() {
            let rel = match l.view() {
                Lit::Atom(a) => a.rel(),
                Lit::Agg { atom, .. } => atom.rel(),
                _ => continue,
            };
            reads.entry(head.clone()).or_default().push(v.rel_name(rel).to_owned());
        }
    }
    let about = About::of(v);
    for n in &about.natives {
        reads.entry(v.rel_name(n.rel).to_owned()).or_default().extend(n.reads.iter().map(|&r| v.rel_name(r).to_owned()));
    }
    for (done, gate) in crate::code_rule_dsl::logic::program_image::fields::ProgramFields::gates(v) {
        let e = reads.entry(done).or_default();
        if let Some(src) = gate.src {
            e.push(src);
        }
        e.push(gate.rel);
    }
    for (q, p) in &about.answers {
        reads.entry(v.rel_name(*p).to_owned()).or_default().push(v.rel_name(*q).to_owned());
    }
    for (req, (produced, _)) in crate::code_rule_dsl::logic::plan::corpus::guests::answering(v) {
        for p in produced {
            reads.entry(p).or_default().push(req.clone());
        }
    }
    let mut seen: HashSet<&str> = HashSet::new();
    let mut todo = vec![from];
    while let Some(r) = todo.pop() {
        if r == to {
            return true;
        }
        if seen.insert(r) {
            todo.extend(reads.get(r).into_iter().flatten().map(String::as_str));
        }
    }
    false
}

impl ProgramPass for FormDemand {
    const NAME: &'static str = "Rust forms' demand";
    fn run(&mut self, _cx: &Cx<'_>, w: &mut ProgramW<'_>) -> Result<()> {
        let input = w.input().clone();
        let v: &Version = &input;
        let about = About::of(v);
        let mut found: Vec<(String, String, Option<Vec<(usize, String)>>)> = Vec::new();
        let mut reads_of: BTreeMap<String, (Vec<String>, Option<String>)> = BTreeMap::new();
        for n in about.natives.iter().filter(|n| n.kind == NativeKind::Form) {
            let ArchivedNativeSpec::Form { form, reads, within, .. } = &n.spec else { continue };
            let (rel, form) = (v.rel_name(n.rel).to_owned(), v.text(*form).to_owned());
            let within = within.map(|w| v.rel_name(w).to_owned());
            reads_of.insert(rel.clone(), (reads.iter().map(|&r| v.rel_name(r).to_owned()).collect(), within.clone()));
            let keyed = forms::form(&form).map_or(&[][..], |f| f.keyed());
            // A form within a relation of nodes, keyed by its first column, is made for those nodes where no demand
            // asks it less.
            let g = guarded(v, &rel, keyed).or_else(|| within.filter(|_| keyed.contains(&0)).map(|w| vec![(0, w)]));
            self.keyed.insert(rel.clone(), g.clone());
            found.push((rel, form, g));
        }
        // A form made whole whose rules demand guarded: written again unguarded, out of its demand's stratum.
        let guarded_whole: HashSet<&str> = found
            .iter()
            .filter(|(rel, _, g)| g.is_none() && v.rules().any(|r| v.rel_name(r.head().rel()) == rel.as_str() && r.body().any(|l| matches!(l.view(), Lit::Atom(a) if v.rel_name(a.rel()).starts_with(&format!("magic_{rel}_"))))))
            .map(|(rel, _, _)| rel.as_str())
            .collect();
        if found.iter().all(|(_, _, g)| g.is_none()) && guarded_whole.is_empty() {
            return Ok(());
        }
        let b = w.on()?;
        if !guarded_whole.is_empty() {
            let doc_cols = ProgramFields::docs(v);
            let doms = crate::code_rule_dsl::logic::plan::lower::domains_of(v).ok();
            b.retain(|r| !guarded_whole.contains(v.rel_name(r.head().rel())));
            for rel in &guarded_whole {
                let (reads, within) = &reads_of[*rel];
                ordering_rule(v, b, rel, reads, within.as_deref(), &doc_cols, doms.as_ref())?;
            }
            self.unguarded = true;
        }
        let p = about_p(b);
        let (mut forms_rows, mut demand_rows) = (Rows::new(), Rows::new());
        for (rel, form, g) in &found {
            let r = Cell::Str(b.atom(rel));
            forms_rows.push([p, r, Cell::Str(b.atom(form))]);
            for (i, (c, d)) in g.iter().flatten().enumerate() {
                demand_rows.push([p, r, Cell::Int(i as i64), Cell::Str(b.atom(d)), Cell::Int(*c as i64)]);
            }
        }
        let drop: HashSet<String> = found.iter().map(|f| f.0.clone()).collect();
        edit_native_rows(b, "native_form", &drop, forms_rows);
        edit_native_rows(b, "native_form_demand", &drop, demand_rows);
        Ok(())
    }
}
