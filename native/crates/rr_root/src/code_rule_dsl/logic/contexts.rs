//! Contexts (decision 0597): code inside a file's code (a Python string annotation, a Vue directive's value) analysed
//! by rules of its own, as a pass over its roots, reading what it needs of its host's facts explicitly.
//!
//! A program declares a context and what passes read of each other with settings:
//!
//! ```text
//! .context annotation of python roots ann_root exports ann_type, ann_uses
//!                                                  the context, its host, the host's relation of its roots, and
//!                                                  what other passes may read of it
//! .from python binding, scope_node for annotation  what it reads of its host: `binding` in its rules is the host's
//! .from annotation ann_uses                         what the host (the program's language) reads of it
//! .from annotation ann_type as quoted_type          read under another name
//! ```
//!
//! A context's relations are those its exports reach through the rules, but for what it reads `.from` another pass
//! and the views (relations no rule derives): each is the context's own instance of the rules, `rr_pass_<context>_<r>`,
//! the library's rules included as they are. A reader's `.from` names read the source pass's relation. The host keeps
//! the relations it reaches itself; one only a context reaches is the context's alone. A cycle through two passes is
//! refused, naming its relations: the passes run in an order (0597 rule 4).
//!
//! The pass's roots bound its views: each node a view of its rules reads is one of its nodes (`NODES`), its roots and
//! what is within them. A region root (a format spec, parsed already as the file's) may hold the host's own code (a
//! nested field): `holes REL` on the `.context` line names it, and a hole and what is within it are no node of the
//! context (`HELD`).
//!
//! ```text
//! .context format_spec of python roots fspec_root holes fspec_hole exports fspec_part
//! ```
//!
//! A relation name cannot hold a `.` (a clause's `.` ends it), so a read of another pass is by a name `.from`
//! declares, not by a qualified name. `.export` is phase 0's already (a file's exports), so a context's are on its
//! `.context` line.

use super::program_image::{AtomRef, Builder, Lit as L, Rewrite, RuleRef, T, TermRef, Version, fields::ProgramFields, t_of};
use super::rr::Error;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

pub use super::passes_made::{Made, PREFIX, made, of_a_context};
use super::passes_made::words;

/// Context `context`'s instance of relation `rel`.
pub fn instance(context: &str, rel: &str) -> String {
    format!("{PREFIX}{context}_{rel}")
}

/// A context's nodes (`instance(context, NODES)`): its roots and every node within them. Its rules' views read only
/// these (`view_nodes`).
pub const NODES: &str = "rr_nodes";

/// A region root's holes and what is within them (`instance(context, HELD)`): the host's code inside its roots, left
/// out of its nodes.
pub const HELD: &str = "rr_held";

/// A context a program declares (`.context`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    pub name: String,
    /// The pass whose rules derive its roots: the program's language, or another context.
    pub host: String,
    /// The host's relation whose first column is each root's node.
    pub roots: String,
    /// The host's relation of a region root's holes (`holes`): nodes within a root whose subtrees are the host's code
    /// (a format spec's nested field), no node of the context. A text root has none.
    pub holes: Option<String>,
    /// What other passes may read of it (`exports`).
    pub exports: BTreeSet<String>,
    /// Made already (a `.pass`): its instance is in the program, and a read of it is resolved to that.
    pub made: bool,
    /// What a made pass reads of other passes, by the names the made program gives them (`reads` on its `.pass`):
    /// relations its instance reads as they are, never made its own.
    pub reads: BTreeSet<String>,
    /// A made pass's roots in the other members of a combined program, each member's instance whole in its part
    /// (`p1_ann_tree` beside `roots`' `p0_ann_tree`): one pass, each instance under its member's names.
    pub other_roots: BTreeSet<String>,
    /// A made pass's holes in the other members of a combined program (`other_roots`').
    pub other_holes: BTreeSet<String>,
}

/// A read of one pass by another (`.from`): `local` in `reader`'s rules is `rel` of `source`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Read {
    pub reader: String,
    pub source: String,
    pub rel: String,
    pub local: String,
}

/// What a program declares of its passes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Declared {
    /// The program's own pass: its language.
    pub language: String,
    pub contexts: BTreeMap<String, Context>,
    pub reads: Vec<Read>,
}

impl Declared {
    /// Whether the program declares a context to make or a read to resolve.
    pub fn any(&self) -> bool {
        self.contexts.values().any(|c| !c.made) || !self.reads.is_empty()
    }

    /// The relation `reader` reads under `local`, where it is another pass's (`.from`).
    fn read_of(&self, reader: &str, local: &str) -> Option<&Read> {
        self.reads.iter().find(|r| r.reader == reader && r.local == local)
    }

    /// `rel` of pass `pass` as the program names it: the language's by its own name, a context's by its instance.
    fn name_in(&self, pass: &str, rel: &str) -> String {
        if pass == self.language { rel.to_owned() } else { instance(pass, rel) }
    }

    /// The pass a relation of the rewritten program is of (an instance's under a pack's prefix too, `of_a_context`).
    pub fn pass_of<'a>(&'a self, rel: &str) -> &'a str {
        rel.find(PREFIX)
            .map(|i| &rel[i + PREFIX.len()..])
            .and_then(|rest| self.contexts.keys().filter(|c| rest.strip_prefix(c.as_str()).is_some_and(|t| t.starts_with('_'))).max_by_key(|c| c.len()))
            .map_or(self.language.as_str(), |c| c.as_str())
    }
}

fn bad<T>(message: String) -> Result<T, Error> {
    Err(Error::Syntax(message))
}

/// A list of names separated by commas, each possibly `name as local`, up to `stop` or the end: the names, and the
/// words left.
fn names(words: &[String], stop: &str) -> Result<(Vec<(String, String)>, Vec<String>), Error> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < words.len() && words[i] != stop {
        let name = words[i].clone();
        let mut local = name.clone();
        i += 1;
        if words.get(i).is_some_and(|w| w == "as") {
            local = words.get(i + 1).cloned().ok_or_else(|| Error::Syntax(format!("`{name} as` names no relation")))?;
            i += 2;
        }
        out.push((name, local));
        match words.get(i).map(String::as_str) {
            Some(",") => i += 1,
            Some(w) if w == stop => {}
            None => {}
            Some(w) => return bad(format!("`{w}` where a `,` or `{stop}` was expected")),
        }
    }
    Ok((out, words[i..].to_vec()))
}

/// The passes program `v` declares (`.context`, `.from`), checked: every pass named is declared, a context's host and
/// roots exist, a read of a context is of what it exports, a reader names each relation once.
pub fn declared(v: &Version) -> Result<Declared, Error> {
    let settings = ProgramFields::settings(v);
    let language = settings.iter().find(|(k, _)| k == "language").map(|(_, t)| t.trim().trim_matches('"').to_owned()).unwrap_or_default();
    let mut d = Declared { language, ..Declared::default() };
    let shape = |text: &str| Error::Syntax(format!(".context {}: expected `NAME of HOST roots RELATION [holes RELATION] exports RELATION, …`", text.trim()));
    for (key, text) in settings.iter().filter(|(k, _)| k == "context" || k == "pass") {
        let w = words(text);
        let [name, of, host, roots, rel, tail @ ..] = w.as_slice() else { return Err(shape(text)) };
        // A region's holes: read as they are, by the context's nodes (`write_nodes`) and, once made, by its completion.
        let (holes, tail) = match tail {
            [h, hrel, tail @ ..] if h == "holes" => (Some(hrel.clone()), tail),
            _ => (None, tail),
        };
        let [exports, rest @ ..] = tail else { return Err(shape(text)) };
        if of != "of" || roots != "roots" || exports != "exports" {
            return Err(shape(text));
        }
        let (rels, left) = names(rest, "reads")?;
        if rels.is_empty() || rels.iter().any(|(r, l)| r != l) {
            return Err(shape(text));
        }
        let reads: BTreeSet<String> = match left.split_first() {
            None => BTreeSet::new(),
            Some((r, list)) if r == "reads" && key == "pass" => names(list, "")?.0.into_iter().map(|(r, _)| r).collect(),
            _ => return Err(shape(text)),
        };
        let c = Context { name: name.clone(), host: host.clone(), roots: rel.clone(), holes, exports: rels.into_iter().map(|(r, _)| r).collect(), made: key == "pass", reads, other_roots: BTreeSet::new(), other_holes: BTreeSet::new() };
        // A context is declared where its exports are written (each library file adds its own, 3.1): a declaration
        // of a context declared already, of the same host and roots, adds its exports and reads.
        match d.contexts.get_mut(name) {
            None => {
                d.contexts.insert(name.clone(), c);
            }
            Some(was) if (&was.host, &was.roots, &was.holes, was.made) == (&c.host, &c.roots, &c.holes, c.made) => {
                was.exports.extend(c.exports);
                was.reads.extend(c.reads);
            }
            // Only the engine writes a `.pass`: two of one context and host are two members' instances, combined.
            Some(was) if was.made && c.made && was.host == c.host => {
                was.exports.extend(c.exports);
                was.reads.extend(c.reads);
                was.other_roots.insert(c.roots);
                was.other_holes.extend(c.holes.filter(|h| was.holes.as_ref() != Some(h)));
            }
            Some(was) => {
                let shown = |c: &Context| format!("of {} roots {}{}{}", c.host, c.roots, c.holes.as_ref().map_or(String::new(), |h| format!(" holes {h}")), if c.made { " (made)" } else { "" });
                return bad(format!(".{key} {name}: declared twice, of other roots, another host or made: {}, and {}", shown(was), shown(&c)));
            }
        }
    }
    for (_, text) in settings.iter().filter(|(k, _)| k == "from") {
        let w = words(text);
        let Some((source, rest)) = w.split_first() else { return bad(".from names no pass".to_owned()) };
        let (rels, left) = names(rest, "for")?;
        let reader = match left.as_slice() {
            [] => d.language.clone(),
            [f, reader] if f == "for" => reader.clone(),
            _ => return bad(format!(".from {}: expected `PASS RELATION [as NAME], … [for PASS]`", text.trim())),
        };
        for (rel, local) in rels {
            d.reads.push(Read { reader: reader.clone(), source: source.clone(), rel, local });
        }
    }
    // A program of no `.language` (a test's, a phase's) is of the language its library is written for: its pass is
    // the host its library's contexts name.
    if d.language.is_empty()
        && let Some(c) = d.contexts.values().find(|c| !d.contexts.contains_key(&c.host))
    {
        d.language = c.host.clone();
        for r in d.reads.iter_mut().filter(|r| r.reader.is_empty()) {
            r.reader = d.language.clone();
        }
    }
    // A library declares its context's exports beside the rules that derive them, and a program's library is only
    // what its outputs reach: an export declared that no rule derives or reads (its rules unreached) is no export, and
    // a context left with none is no pass. One a rule reads that nothing derives, or one never declared, is refused
    // below.
    let read_rels: BTreeSet<&str> = v.rules().flat_map(|r| r.body().filter_map(|l| l.atom()).map(|a| v.rel_name(a.rel())).collect::<Vec<_>>()).collect();
    // A made pass's instance is derived under a pack's prefix too (`p1_rr_pass_annotation_ann_list`, `of_a_context`).
    let heads: BTreeSet<&str> = v.rules().map(|r| v.rel_name(r.head().rel())).collect();
    let held = |name: &str| heads.iter().any(|h| *h == name || h.strip_suffix(name).is_some_and(|p| p.ends_with('_')));
    let mut dropped: BTreeSet<(String, String)> = BTreeSet::new();
    for c in d.contexts.values_mut() {
        let reads = &d.reads;
        c.exports.retain(|e| {
            let made = instance(&c.name, e);
            let derived = heads.contains(e.as_str()) || held(&made);
            let local_read = |l: &str| read_rels.contains(l);
            let read = local_read(e) || local_read(&made) || reads.iter().any(|r| r.source == c.name && &r.rel == e && local_read(&r.local));
            let unreached = !derived && !read && (v.rel(e).is_some() || v.declares(e));
            if unreached {
                dropped.insert((c.name.clone(), e.clone()));
            }
            !unreached
        });
    }
    let gone: BTreeSet<String> = d.contexts.values().filter(|c| c.exports.is_empty()).map(|c| c.name.clone()).collect();
    d.contexts.retain(|name, _| !gone.contains(name));
    d.reads.retain(|r| !gone.contains(&r.source) && !gone.contains(&r.reader) && !dropped.contains(&(r.source.clone(), r.rel.clone())));
    let pass = |p: &str| p == d.language || d.contexts.contains_key(p);
    for c in d.contexts.values() {
        if !pass(&c.host) {
            return bad(format!(".context {}: its host {} is no pass of the program", c.name, c.host));
        }
        if c.name == d.language {
            return bad(format!(".context {}: the program's language is its own pass", c.name));
        }
        let what = |r: &String| if c.holes.as_ref() == Some(r) || c.other_holes.contains(r) { "holes" } else { "roots" };
        for roots in std::iter::once(&c.roots).chain(&c.other_roots).chain(&c.holes).chain(&c.other_holes) {
            let what = what(roots);
            match v.columns_of(roots).or_else(|| c.made.then(|| v.columns_of(&instance(&c.host, roots))).flatten()) {
                Some(cols) if cols.first().is_some_and(|(_, t)| t == "node") => {}
                Some(_) => return bad(format!(".context {}: its {what} {roots} have no node as their first column", c.name)),
                None => return bad(format!(".context {}: its {what} {roots} are not declared", c.name)),
            }
        }
        for e in &c.exports {
            // A written export no rule derives is refused where it is declared nowhere (a misspelt name): a program
            // lowered without its rules (`lower_version(false)`, the runner's) keeps a library's declarations.
            if !(if c.made { held(&instance(&c.name, e)) || v.declares(&instance(&c.name, e)) } else { heads.contains(e.as_str()) || v.rel(e).is_some() || v.declares(e) }) {
                return bad(format!(".context {} exports {e}: no rule derives it", c.name));
            }
        }
    }
    let mut seen: BTreeMap<(String, String), (String, String)> = BTreeMap::new();
    // The same read twice (two policies of a pack) is one.
    let mut kept = Vec::new();
    for r in std::mem::take(&mut d.reads) {
        if !kept.contains(&r) {
            kept.push(r);
        }
    }
    d.reads = kept;
    for r in &d.reads {
        for p in [&r.reader, &r.source] {
            if !pass(p) {
                return bad(format!(".from {} {}: {p} is no pass of the program", r.source, r.rel));
            }
        }
        if r.reader == r.source {
            return bad(format!(".from {} {}: a pass reads its own relations as they are", r.source, r.rel));
        }
        if let Some(c) = d.contexts.get(&r.source) {
            if !c.exports.contains(&r.rel) {
                return bad(format!(".from {} {}: {} does not export {}", r.source, r.rel, r.source, r.rel));
            }
        } else if v.rel(&r.rel).is_none() && !v.declares(&r.rel) {
            return bad(format!(".from {} {}: no such relation", r.source, r.rel));
        }
        if d.contexts.get(&r.reader).is_some_and(|c| c.made) {
            return bad(format!(".from {} {} for {}: {} is made already, its reads with it", r.source, r.rel, r.reader, r.reader));
        }
        if seen.insert((r.reader.clone(), r.local.clone()), (r.source.clone(), r.rel.clone())).is_some() {
            return bad(format!(".from {}: {} names two relations {}", r.source, r.reader, r.local));
        }
    }
    Ok(d)
}

/// What making or completing the passes of `v` writes (`plan`).
struct Plan {
    /// For each pass, the relations it makes its own now, by their names as written: a pass to make, every relation
    /// its exports reach; a made one, what its instance reaches that it does not hold yet (the library's rules a part
    /// lowered in the library's scope did not hold, completed once the pack is combined).
    new: BTreeMap<String, BTreeSet<String>>,
    /// The host's relations (`passes`'s doc).
    host: BTreeSet<String>,
    /// Whether a made pass's rule reads a relation by its own name that the pass holds as its instance alone
    /// (`Renaming::rename`'s last case): a member's rule of a library's context reading the library's `vname`, which
    /// the combined library holds as `rr_pass_script_vname`.
    rebind: bool,
}

impl Plan {
    fn work(&self, d: &Declared) -> bool {
        d.any() || self.rebind || self.new.values().any(|s| !s.is_empty())
    }
}

/// What `v`'s passes make their own now, and what stays the host's.
fn plan(v: &Version, d: &Declared) -> Plan {
    let derived = |x: &str| v.rel(x).is_some_and(|r| v.heads(r).next().is_some());
    let mut new = BTreeMap::new();
    for c in d.contexts.values() {
        // Read as it is: another pass's (an instance, what it reads `.from`, its roots), or a view.
        let roots = d.name_in(&c.host, &c.roots);
        // A view is read as it is, though a combined program derives `kind` and `docof` from `node`.
        let view = |x: &str| super::plan::corpus::hiding::VIEWS.contains(&x);
        let holes: BTreeSet<String> = c.holes.iter().chain(&c.other_holes).map(|h| d.name_in(&c.host, h)).collect();
        // A host relation a pass reads `.from` the host is the host's for every pass (rule 5: one meaning): another
        // context that reaches it (no-mutating-props' script reaching vue/code's `vcode_el` through the library's
        // `vmut_ask`) reads it there, and does not take it from the host.
        let from_host = |x: &str| d.reads.iter().any(|r| r.source == d.language && r.rel == x) || d.contexts.values().any(|o| o.made && o.reads.contains(x));
        // A node's attribute answered on request (`value`, `node_text`), its requests and eager rows: the engine's,
        // one function of the node in every pass. A pack's completion (`plan::corpus`'s tail) runs after its library's
        // rewrite made them derived; an instance of `rr_value_req` was never answered (vue/component's `vname` of an
        // array's string had no value in the context `script`).
        let engine = |x: &str| super::rr::lower::on_request_rule(x) || super::rr::lower::made_on_request(x);
        let stop = |x: &str| of_a_context(x) || engine(x) || x == roots || holes.contains(x) || view(x) || from_host(x) || if c.made { c.reads.contains(x) } else { d.read_of(&c.name, x).is_some() } || !derived(x);
        let mut set: BTreeSet<String> = BTreeSet::new();
        let mut todo: Vec<String> = Vec::new();
        if c.made {
            // Its instance as made: what its rules read. A pack's member's own context (all its instance under the
            // member's prefix, `p0_rr_pass_quoted_…`) was made whole in its part; a library's context a member's rule
            // joins (`p1_rr_pass_annotation_ann_list` beside `rr_pass_annotation_…`) is completed here.
            let heads: BTreeSet<&str> = v.rules().map(|r| v.rel_name(r.head().rel())).filter(|h| of_a_context(h) && d.pass_of(h) == c.name).collect();
            if !heads.iter().any(|h| h.starts_with(PREFIX)) {
                new.insert(c.name.clone(), set);
                continue;
            }
            todo.extend(heads.into_iter().map(str::to_owned));
        } else {
            set.extend(c.exports.iter().cloned());
            todo.extend(c.exports.iter().cloned());
        }
        let mut seen: BTreeSet<String> = todo.iter().cloned().collect();
        while let Some(rel) = todo.pop() {
            let Some(id) = v.rel(&rel) else { continue };
            for r in v.heads(id).filter(|&r| !reads_own_export(v, d, &c.name, r)) {
                for a in r.reads() {
                    let x = v.rel_name(a.rel());
                    if !stop(x) && set.insert(x.to_owned()) && seen.insert(x.to_owned()) {
                        todo.push(x.to_owned());
                    }
                }
            }
        }
        new.insert(c.name.clone(), set);
    }
    // The host's relations: those it derives that no pass makes its own now and that are no pass's instance, and
    // each a rule of its own reads (the library's `unparen`, read by a context and the host alike), but for what it
    // reads `.from` a context under that name.
    let in_context: BTreeSet<&String> = new.values().flatten().collect();
    let aliased = |x: &str| d.read_of(&d.language, x).is_some();
    let mut host: BTreeSet<String> = v
        .rules()
        .map(|r| v.rel_name(r.head().rel()))
        .filter(|h| !in_context.contains(&h.to_string()) && !aliased(h) && !of_a_context(h))
        .map(str::to_owned)
        .collect();
    let mut todo: Vec<String> = host.iter().cloned().collect();
    while let Some(rel) = todo.pop() {
        let Some(id) = v.rel(&rel) else { continue };
        for r in v.heads(id) {
            for a in r.reads() {
                let x = v.rel_name(a.rel());
                if in_context.contains(&x.to_string()) && !aliased(x) && host.insert(x.to_owned()) {
                    todo.push(x.to_owned());
                }
            }
        }
    }
    let rebind = v.rules().any(|r| {
        let head = v.rel_name(r.head().rel());
        (of_a_context(head) || host.contains(head)) && {
            let pass = d.pass_of(head);
            r.reads().any(|a| {
                let x = v.rel_name(a.rel());
                held_instance(v, d, pass, x).is_some() || unseen(v, d, pass, x)
            })
        }
    });
    Plan { new, host, rebind }
}

/// A rule of pass `pass` written with each relation as that pass names it.
struct Renaming<'a> {
    v: &'a Version,
    d: &'a Declared,
    pass: &'a str,
    /// The relations the pass makes its own now, where it is a context (`Plan::new`).
    own: Option<&'a BTreeSet<String>>,
}

/// The instance a rule of pass `pass` reads for `rel`, a relation the program holds only as instances, where nothing
/// else names it (`Renaming::rename`'s last cases): the pass's own (a member's rule of a library's context reading the
/// library's `vname`); else, for an export, its exporter's, as the library's `.from` said (a member's host rule
/// reading vue/code's `tvar`, which its part, lowered without the library's `.from`, left by its own name). One
/// exporter only: two are no one meaning.
fn held_instance(v: &Version, d: &Declared, pass: &str, rel: &str) -> Option<String> {
    let derived = |x: &str| v.rel(x).is_some_and(|id| v.heads(id).next().is_some());
    if of_a_context(rel) || derived(rel) {
        return None;
    }
    if pass != d.language {
        let held = instance(pass, rel);
        if derived(&held) || v.declares(&held) {
            return Some(held);
        }
    }
    let mut exporters = d.contexts.values().filter(|c| c.made && c.name != pass && c.exports.contains(rel)).map(|c| instance(&c.name, rel)).filter(|i| derived(i));
    let one = exporters.next()?;
    exporters.next().is_none().then_some(one)
}

/// Whether `rel`, read by a rule of pass `pass`, is no relation of that pass: the program holds it only as another
/// pass's instance, not an export (vue/component's `vprops_call`, which only `script` holds). Its rows are another
/// pass's nodes', none of this pass's (rule 2), so it holds none here: a rule that reads it gives nothing, and its
/// negation holds. A library relation a policy extends from two contexts (vue/mutation's `vmut_ask`, filled by
/// no-mutating-props from the script and from the template) reaches it from the pass that cannot read it.
fn unseen(v: &Version, d: &Declared, pass: &str, rel: &str) -> bool {
    let derived = |x: &str| v.rel(x).is_some_and(|id| v.heads(id).next().is_some());
    !of_a_context(rel)
        && !derived(rel)
        && !v.declares(rel)
        && d.read_of(pass, rel).is_none()
        && held_instance(v, d, pass, rel).is_none()
        && d.contexts.values().any(|c| c.made && c.name != pass && derived(&instance(&c.name, rel)))
}

/// Whether rule `r` of pass `pass` reads, not negated, a relation the pass does not hold (`unseen`): it gives nothing.
fn reads_unseen(v: &Version, d: &Declared, pass: &str, r: RuleRef<'_>) -> bool {
    r.body().filter_map(|l| l.atom()).any(|a| !a.neg() && unseen(v, d, pass, v.rel_name(a.rel())))
}

impl Renaming<'_> {
    fn rename(&self, rel: &str) -> Option<String> {
        if let Some(r) = self.d.read_of(self.pass, rel) {
            return Some(self.d.name_in(&r.source, &r.rel));
        }
        if let Some(own) = self.own
            && own.contains(rel)
        {
            return Some(instance(self.pass, rel));
        }
        // What the pass holds already that the host no longer does: a library's export a program's rule of the
        // context reads by its own name (`ann_in`), which the made library holds as the instance alone.
        held_instance(self.v, self.d, self.pass, rel)
    }

    /// Whether the renaming writes rule `r` other than it is: a relation it names renamed, or a literal left out.
    fn changes(&mut self, r: RuleRef<'_>) -> bool {
        let renamed = |s: &Self, a: AtomRef<'_>| s.rename(s.v.rel_name(a.rel())).is_some_and(|n| n != s.v.rel_name(a.rel()));
        renamed(self, r.head()) || r.body().any(|l| l.atom().is_some_and(|a| renamed(self, a)) || !self.keep(l))
    }
}

impl Rewrite for Renaming<'_> {
    fn head_as(&mut self, a: AtomRef<'_>) -> Option<String> {
        self.rename(self.v.rel_name(a.rel()))
    }
    fn atom_as(&mut self, a: AtomRef<'_>) -> Option<(String, bool, bool)> {
        self.rename(self.v.rel_name(a.rel())).map(|r| (r, a.neg(), a.gated()))
    }
    // A negation of a relation the pass does not hold (`unseen`) holds.
    fn keep(&mut self, l: super::program_image::LitRef<'_>) -> bool {
        l.atom().is_none_or(|a| !(a.neg() && unseen(self.v, self.d, self.pass, self.v.rel_name(a.rel()))))
    }
}

/// The node variables of rule `r` of pass `pass` that only a view reads (a positive atom of a relation no rule
/// derives, not another pass's, in a column of type `node`): each joined with the pass's nodes, so a context's views
/// give its roots' nodes alone (0597 rule 2). A guest's host (0431): `host_node(n, h)` and `guest_of(n, s)` give a guest node's
/// host's node, which is no node of the guest's context; another view of it is bounded (rule 1).
const HOSTS_NODE: &[(&str, usize)] = &[("host_node", 1), ("guest_of", 1)];

/// The token a token relation gives (core's `span` columns, nodes once lowered): a leaf of its node's document, which
/// `within` does not give, so no view of it is bounded. The node it is read from is (`comparison`'s
/// `token_after(l, t), text(t, o)`: `l`), so the token is in a document of the context. A token read from a token
/// (`token_after(t, u)`, `t` a `loc`) is bounded as a node, and gives none.
const TOKENS: &[(&str, usize)] = &[("first_token", 1), ("last_token", 1), ("token_before", 1), ("token_after", 1), ("end_point", 1)];

fn view_nodes<'v>(v: &'v Version, d: &Declared, pass: &str, r: RuleRef<'v>) -> Vec<T<'v>> {
    // A base relation is an input: a relation a program lowered against its library reads of the library has no rule
    // in it, and is no view (`ann_in(e, s)` read by a policy's rule of the library's context).
    let base: BTreeSet<&str> = v.inputs().map(|a| v.text(a)).collect();
    let derived = |x: &str| v.rel(x).is_some_and(|id| v.heads(id).next().is_some());
    let views: Vec<_> = r
        .body()
        .filter_map(|l| {
            let L::Atom(a) = l.view() else { return None };
            let rel = v.rel_name(a.rel());
            // A view is a base read though a combined program derives it (`kind` from `node`, `whole::Projected`).
            let read_in_place = super::plan::corpus::hiding::VIEWS.contains(&rel) || (base.contains(rel) && !derived(rel));
            (!a.neg() && read_in_place && !of_a_context(rel) && d.read_of(pass, rel).is_none()).then_some((a, rel))
        })
        .collect();
    // The rule's tokens: never bounded. Nor a node a relation of the program binds (a pass's own, a host's read, a
    // library's export): its rows are already the pass's nodes, or a host's node it carries on purpose (vue/code's
    // `tfree(r, x, a)`: `a` is the template's attribute, so a template rule's `docof(a, d)` found no file to join the
    // script's props on, decision 0597).
    let mut seen = BTreeSet::new();
    for l in r.body() {
        let L::Atom(a) = l.view() else { continue };
        let rel = v.rel_name(a.rel());
        let in_place = super::plan::corpus::hiding::VIEWS.contains(&rel) || (base.contains(rel) && !derived(rel));
        if a.neg() || (in_place && !of_a_context(rel) && d.read_of(pass, rel).is_none()) {
            continue;
        }
        for t in a.args() {
            if let TermRef::Var(slot) = t {
                seen.insert(r.var(slot).0);
            }
        }
    }
    for (a, rel) in &views {
        for (i, t) in a.args().enumerate() {
            if let TermRef::Var(slot) = t
                && TOKENS.contains(&(*rel, i))
            {
                seen.insert(r.var(slot).0);
            }
        }
    }
    let mut out = Vec::new();
    for (a, rel) in views {
        let Some(cols) = v.columns_of(rel) else { continue };
        for (i, (t, (_, ty))) in a.args().zip(cols.iter()).enumerate() {
            if let TermRef::Var(slot) = t
                && ty == "node"
                && !HOSTS_NODE.contains(&(rel, i))
                && seen.insert(r.var(slot).0)
            {
                out.push(t_of(r, t));
            }
        }
    }
    out
}

/// Whether rule `r` reads what context `c` exports, by another pass's name for it: a host's rule counting the
/// context's rows in a relation of its own (rule 5, `name_node(n) :- guest_names(n)`), so no rule of the context's
/// instance of that relation. A read by the export's own name (`.from annotation ann_in`) names the context's relation
/// in both passes: a rule reading it is the context's (`ann_dotted(s, x) :- ann_in(e, s), …`).
fn reads_own_export(v: &Version, d: &Declared, c: &str, r: RuleRef<'_>) -> bool {
    r.reads().any(|a| {
        let x = v.rel_name(a.rel());
        d.reads.iter().any(|read| read.source == c && read.reader != c && read.local == x && read.local != read.rel)
    })
}

/// Context `c`'s nodes (`NODES`): its roots, and what is within them where the program reads trees (`within`).
/// Returns the names of the node relations it declared (`NODES`, and `HELD` when `c` has holes).
fn write_nodes(v: &Version, d: &Declared, c: &Context, b: &mut Builder<'_>) -> Result<Vec<String>, Error> {
    let nodes = instance(&c.name, NODES);
    let roots = d.name_in(&c.host, &c.roots);
    let arity = v.columns_of(&roots).or_else(|| v.columns_of(&c.roots)).map_or(1, |cols| cols.len());
    let root = |at: &'static str| -> Vec<T<'static>> { std::iter::once(T::Var(at)).chain((1..arity).map(|_| T::Wild)).collect() };
    b.fields().declare(&nodes, &[("n", "node")]);
    let mut declared = vec![nodes.clone()];
    b.rule().head(nodes.as_str(), &[T::Var("n")]).atom(roots.as_str(), &root("n")).finish().map_err(Error::Syntax)?;
    if v.columns_of("within").is_none() {
        return Ok(declared);
    }
    let Some(holes) = c.holes.as_ref().map(|h| d.name_in(&c.host, h)) else {
        b.rule().head(nodes.as_str(), &[T::Var("n")]).atom(roots.as_str(), &root("r")).atom("within", &[T::Var("n"), T::Var("r")]).finish().map_err(Error::Syntax)?;
        return Ok(declared);
    };
    // A region's holes are the host's code: a hole and what is within it are no node of the context.
    let held = instance(&c.name, HELD);
    let harity = v.columns_of(&holes).or_else(|| c.holes.as_ref().and_then(|h| v.columns_of(h))).map_or(1, |cols| cols.len());
    let hole = |at: &'static str| -> Vec<T<'static>> { std::iter::once(T::Var(at)).chain((1..harity).map(|_| T::Wild)).collect() };
    b.fields().declare(&held, &[("n", "node")]);
    declared.push(held.clone());
    b.rule().head(held.as_str(), &[T::Var("n")]).atom(holes.as_str(), &hole("n")).finish().map_err(Error::Syntax)?;
    b.rule().head(held.as_str(), &[T::Var("n")]).atom(holes.as_str(), &hole("h")).atom("within", &[T::Var("n"), T::Var("h")]).finish().map_err(Error::Syntax)?;
    b.rule().head(nodes.as_str(), &[T::Var("n")]).atom(roots.as_str(), &root("r")).atom("within", &[T::Var("n"), T::Var("r")]).not(held.as_str(), &[T::Var("n")]).finish().map_err(Error::Syntax)?;
    Ok(declared)
}

/// The passes of `v` made or completed into `b`, a derivation of `v` (`plan`), or an edit of it (`edit`, a rule the
/// renaming leaves as it is left in place): the host's rules with its `.from` names read from their passes; each
/// pass's instance, made, or completed with what it reaches; the relations only a pass holds taken from the host; and
/// each pass a `.pass` setting, none to make again.
fn write(v: &Version, d: &Declared, plan: &Plan, b: &mut Builder<'_>, edit: bool) -> Result<(), Error> {
    let finish = |r: Result<super::program_image::RuleId, String>| r.map(|_| ()).map_err(Error::Syntax);
    for r in v.rules() {
        let head = v.rel_name(r.head().rel());
        let mut renaming = if plan.host.contains(head) {
            Renaming { v, d, pass: &d.language, own: None }
        } else if of_a_context(head) {
            // A made pass's instance, completed: its reads of what it makes its own now read that.
            let pass = d.pass_of(head);
            Renaming { v, d, pass, own: plan.new.get(pass) }
        } else {
            if edit {
                b.remove(r.id());
            }
            continue;
        };
        if reads_unseen(v, d, renaming.pass, r) {
            if edit {
                b.remove(r.id());
            }
        } else if !edit {
            finish(b.rewrite(v, r, &mut renaming).finish())?;
        } else if renaming.changes(r) {
            b.remove(r.id());
            finish(b.rewrite(v, r, &mut renaming).finish())?;
        }
    }
    let mut column_types = ProgramFields::column_types(v);
    let mut column_types_changed = false;
    for c in d.contexts.values().filter(|c| !c.made) {
        for name in write_nodes(v, d, c, b)? {
            column_types.entry(name).or_default().insert(0, "node".to_owned());
            column_types_changed = true;
        }
    }
    for (c, own) in &plan.new {
        let nodes = instance(c, NODES);
        for rel in own {
            let Some(id) = v.rel(rel) else { continue };
            for r in v.heads(id).filter(|&r| !reads_own_export(v, d, c, r) && !reads_unseen(v, d, c, r)) {
                let guards = view_nodes(v, d, c, r);
                let mut rb = b.rewrite(v, r, &mut Renaming { v, d, pass: c, own: Some(own) });
                for t in &guards {
                    rb = rb.atom(nodes.as_str(), std::slice::from_ref(t));
                }
                finish(rb.finish())?;
            }
            if let Some(cols) = v.columns_of(rel) {
                let inst = instance(c, rel);
                let pairs: Vec<(&str, &str)> = cols.iter().map(|(n, t)| (n.as_str(), t.as_str())).collect();
                b.fields().declare(&inst, &pairs);
                if let Some(ct) = column_types.get(rel).cloned() {
                    column_types.insert(inst, ct);
                    column_types_changed = true;
                }
            }
        }
    }
    for rel in plan.new.values().flatten().filter(|r| !plan.host.contains(*r)) {
        if v.declares(rel) {
            b.fields().undeclare(rel);
        }
        if column_types.remove(rel).is_some() {
            column_types_changed = true;
        }
    }
    if column_types_changed {
        b.fields().set_field(super::program_facts::Field::ColumnTypes(&column_types));
    }
    let mut settings: Vec<(String, String)> = ProgramFields::settings(v).into_iter().filter(|(k, _)| k != "context" && k != "from").collect();
    // A Rust form's reads (`.form r FORM reads x… args …`) name what the language's rules read: a `.from` name reads
    // the source pass's instance there too, as the rules' reads of it are renamed.
    for (_, value) in settings.iter_mut().filter(|(k, _)| k == "form") {
        let mut reads = false;
        let words: Vec<String> = value
            .split_whitespace()
            .map(|w| {
                match w {
                    "reads" => reads = true,
                    "args" => reads = false,
                    _ if reads => {
                        if let Some(r) = d.read_of(&d.language, w) {
                            return d.name_in(&r.source, &r.rel);
                        }
                    }
                    _ => {}
                }
                w.to_owned()
            })
            .collect();
        *value = words.join(" ");
    }
    // A pass's instance of a relation with a form has the form too, its reads its rules' (`Renaming`), within the pass's
    // nodes as its rules' views are (`view_nodes`): its rows' first node is one of them, and it is made after them, not
    // over the host's documents before any of the pass's nodes are. The host's setting stays where the host holds the
    // relation.
    let mut instances: Vec<(String, String)> = Vec::new();
    for (_, value) in ProgramFields::settings(v).into_iter().filter(|(k, _)| k == "form") {
        let Some(rel) = value.split_whitespace().next().map(|w| w.trim_matches('"').to_owned()) else { continue };
        for (c, own) in plan.new.iter().filter(|(_, own)| own.contains(&rel)) {
            let renaming = Renaming { v, d, pass: c, own: Some(own) };
            let mut reads = false;
            let words: Vec<String> = value
                .split_whitespace()
                .enumerate()
                .map(|(i, w)| match w {
                    _ if i == 0 => instance(c, &rel),
                    "reads" => {
                        reads = true;
                        w.to_owned()
                    }
                    "args" => {
                        reads = false;
                        w.to_owned()
                    }
                    _ if reads => renaming.rename(w).unwrap_or_else(|| w.to_owned()),
                    _ => w.to_owned(),
                })
                .chain(["within".to_owned(), instance(c, NODES)])
                .collect();
            instances.push(("form".to_owned(), words.join(" ")));
        }
    }
    settings.retain(|(k, value)| {
        k != "form" || value.split_whitespace().next().is_none_or(|rel| {
            let rel = rel.trim_matches('"');
            plan.host.contains(rel) || !plan.new.values().any(|own| own.contains(rel))
        })
    });
    for entry in instances {
        if !settings.contains(&entry) {
            settings.push(entry);
        }
    }
    for c in d.contexts.values().filter(|c| !c.made) {
        let exports: Vec<&str> = c.exports.iter().map(String::as_str).collect();
        // A set, as its exports are: the `.from` statements of two modules neither includes have no order, and the
        // library's link (decision 0639) puts such modules in another order than their files' includes. In the order
        // read, a program linked from its modules printed another `.pass` than its whole lowering (python/scopes and
        // python/points-to's reads of `annotation`, decision 0677 fix 2).
        let reads: std::collections::BTreeSet<String> = d.reads.iter().filter(|r| r.reader == c.name).map(|r| d.name_in(&r.source, &r.rel)).collect();
        let reads: Vec<String> = reads.into_iter().collect();
        let reads = if reads.is_empty() { String::new() } else { format!(" reads {}", reads.join(", ")) };
        let holes = c.holes.as_ref().map_or(String::new(), |h| format!(" holes {}", d.name_in(&c.host, h)));
        settings.push(("pass".to_owned(), format!("{} of {} roots {}{holes} exports {}{reads}", c.name, c.host, d.name_in(&c.host, &c.roots), exports.join(", "))));
    }
    b.fields().set_field(super::program_facts::Field::Settings(&settings));
    Ok(())
}

/// Program `v` with its passes made (`declared`), or completed: each context's instance of the rules it holds, each
/// reader's `.from` names reading the source pass, and the relations only a context reaches taken from the host. A
/// program with nothing to make or complete is itself. A cycle through two passes is refused, naming its relations.
pub fn passes(v: &Arc<Version>) -> Result<Arc<Version>, Error> {
    let d = declared(v)?;
    let plan = plan(v, &d);
    if !plan.work(&d) {
        return Ok(Arc::clone(v));
    }
    let mut b = Builder::derive(v);
    write(v, &d, &plan, &mut b, false)?;
    let out = b.finish().map_err(Error::Syntax)?.0;
    refuse_crossing_cycles(&out, &declared(&out)?)?;
    Ok(out)
}

/// A made pass stated once (decision 0639 §6a): the `.pass` rows of one context, host, roots and holes, which
/// `declared` reads as one pass, written as one row, where the first stood: its exports and its reads all the rows',
/// each in name order. `declared` reads both as sets, so a program linked module by module states the pass as its
/// whole lowering does, whatever order its modules came in. Each module's tail states the pass as its scope made it,
/// and its readers' tails add what they make of it; the whole program's tail states it once.
pub struct PassesOnce;

impl super::program_image::manager::ProgramPass for PassesOnce {
    const NAME: &'static str = "a pass stated once";
    fn run(&mut self, cx: &super::program_image::manager::Cx<'_>, w: &mut super::program_image::manager::ProgramW<'_>) -> Result<(), String> {
        type Key = (String, String, String, Option<String>);
        let settings = ProgramFields::settings(&**cx.v());
        // Each row's pass and lists, as `declared` reads them; a row it would refuse is left as it is, for it to.
        let row = |text: &str| -> Option<(Key, Vec<String>, Vec<String>)> {
            let w = words(text);
            let [name, of, host, roots, rel, tail @ ..] = w.as_slice() else { return None };
            let (holes, tail) = match tail {
                [h, hrel, tail @ ..] if h == "holes" => (Some(hrel.clone()), tail),
                _ => (None, tail),
            };
            let [exports, rest @ ..] = tail else { return None };
            if of != "of" || roots != "roots" || exports != "exports" {
                return None;
            }
            let (rels, left) = names(rest, "reads").ok()?;
            let reads = match left.split_first() {
                None => Vec::new(),
                Some((r, list)) if r == "reads" => names(list, "").ok()?.0.into_iter().map(|(r, _)| r).collect(),
                _ => return None,
            };
            Some(((name.clone(), host.clone(), rel.clone(), holes), rels.into_iter().map(|(r, _)| r).collect(), reads))
        };
        let mut rows: BTreeMap<Key, (usize, BTreeSet<String>, BTreeSet<String>, usize)> = BTreeMap::new();
        let mut gone: BTreeSet<usize> = BTreeSet::new();
        let mut seen_forms: BTreeSet<&str> = BTreeSet::new();
        for (i, (key, text)) in settings.iter().enumerate() {
            if key == "form" {
                if !seen_forms.insert(text.as_str()) {
                    gone.insert(i);
                }
                continue;
            }
            let Some((k, exports, reads)) = (key == "pass").then(|| row(text)).flatten() else { continue };
            match rows.get_mut(&k) {
                None => {
                    rows.insert(k, (i, exports.into_iter().collect(), reads.into_iter().collect(), 1));
                }
                Some((_, e, r, n)) => {
                    gone.insert(i);
                    *n += 1;
                    e.extend(exports);
                    r.extend(reads);
                }
            }
        }
        if gone.is_empty() {
            return Ok(());
        }
        let combined: BTreeMap<usize, String> = rows
            .into_iter()
            .filter(|(_, (_, _, _, n))| *n > 1)
            .map(|((name, host, roots, holes), (at, exports, reads, _))| {
                let holes = holes.map_or(String::new(), |h| format!(" holes {h}"));
                let reads = if reads.is_empty() { String::new() } else { format!(" reads {}", reads.into_iter().collect::<Vec<_>>().join(", ")) };
                (at, format!("{name} of {host} roots {roots}{holes} exports {}{reads}", exports.into_iter().collect::<Vec<_>>().join(", ")))
            })
            .collect();
        let out: Vec<(String, String)> = settings
            .into_iter()
            .enumerate()
            .filter(|(i, _)| !gone.contains(i))
            .map(|(i, (key, text))| match combined.get(&i) {
                Some(row) => (key, row.clone()),
                None => (key, text),
            })
            .collect();
        w.on()?.fields().set_field(super::program_facts::Field::Settings(&out));
        Ok(())
    }
}

/// A host's copies taken out once a pass holds them (decision 0639 §6a), as `write` takes out the relations only a
/// pass holds: a relation the host derives, of which a made pass's instance is derived, that no other rule reads and
/// that is no input or output, its rules and declaration gone, to a fixed point (a copy read only by another such
/// copy goes with it). A module's tail keeps the copy its scope derives where the context's instance of it is made by
/// a reader's tail, in another module; the whole program's tail never makes it.
pub struct HostCopiesOut;

impl super::program_image::manager::ProgramPass for HostCopiesOut {
    const NAME: &'static str = "a host's copies out";
    fn run(&mut self, cx: &super::program_image::manager::Cx<'_>, w: &mut super::program_image::manager::ProgramW<'_>) -> Result<(), String> {
        let v = cx.v();
        let made: Vec<String> = ProgramFields::settings(&**v).into_iter().filter(|(k, _)| k == "pass").filter_map(|(_, text)| words(&text).into_iter().next()).collect();
        if made.is_empty() {
            return Ok(());
        }
        let derived = |x: &str| v.rel(x).is_some_and(|r| v.heads(r).next().is_some());
        let (inputs, outputs) = (ProgramFields::input_names(&**v), ProgramFields::output_names(&**v));
        // Each relation's readers, by head, its own rules aside.
        let mut readers: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for r in v.rules() {
            let head = v.rel_name(r.head().rel());
            for a in r.reads() {
                let x = v.rel_name(a.rel());
                if x != head {
                    readers.entry(x).or_default().insert(head);
                }
            }
        }
        let copy = |x: &str| !of_a_context(x) && derived(x) && !inputs.iter().any(|i| i == x) && !outputs.iter().any(|o| o == x) && made.iter().any(|c| derived(&instance(c, x)));
        let mut gone: BTreeSet<&str> = BTreeSet::new();
        loop {
            let more: Vec<&str> = v.rules().map(|r| v.rel_name(r.head().rel())).filter(|h| !gone.contains(h) && copy(h) && readers.get(h).is_none_or(|by| by.iter().all(|b| gone.contains(b)))).collect();
            if more.is_empty() {
                break;
            }
            gone.extend(more);
        }
        if gone.is_empty() {
            return Ok(());
        }
        // An edit of the input: the copies' rules removed (a derivation copied the program to leave them out).
        let b = w.on()?;
        for r in v.rules().filter(|r| gone.contains(v.rel_name(r.head().rel()))) {
            b.remove(r.id());
        }
        let mut column_types = ProgramFields::column_types(&**v);
        let mut column_types_changed = false;
        for rel in &gone {
            if ProgramFields::declares(&**v, rel) {
                b.fields().undeclare(rel);
            }
            if column_types.remove(*rel).is_some() {
                column_types_changed = true;
            }
        }
        if column_types_changed {
            b.fields().set_field(super::program_facts::Field::ColumnTypes(&column_types));
        }
        Ok(())
    }
}

/// The passes made in a program's lowering (`rr::lowering_tail_on`), before its declarations are checked: a `.from`
/// name is read from its pass, and a part lowered in a library's scope has its passes made of what it holds.
pub struct Passes;

impl super::program_image::manager::ProgramPass for Passes {
    const NAME: &'static str = "0597's passes";
    fn run(&mut self, cx: &super::program_image::manager::Cx<'_>, w: &mut super::program_image::manager::ProgramW<'_>) -> Result<(), String> {
        let v = cx.v();
        let d = {
            let _s = crate::code_rule_dsl::logic::profile::span(|| "0597's passes: the settings read (declared)".to_owned());
            declared(v).map_err(|e| e.to_string())?
        };
        let plan = {
            let _s = crate::code_rule_dsl::logic::profile::span(|| "0597's passes: what each pass makes its own (plan)".to_owned());
            plan(v, &d)
        };
        if !plan.work(&d) {
            return Ok(());
        }
        let _s = crate::code_rule_dsl::logic::profile::span(|| "0597's passes: the instances written (write)".to_owned());
        write(v, &d, &plan, w.on()?, true).map_err(|e| e.to_string())
    }
}

/// A cycle through two passes refused in a program's lowering, once its passes are made (`Passes`).
pub struct CrossingCycles;

impl super::program_image::manager::ProgramPass for CrossingCycles {
    const NAME: &'static str = "0597's passes: no cycle through two";
    fn run(&mut self, cx: &super::program_image::manager::Cx<'_>, _w: &mut super::program_image::manager::ProgramW<'_>) -> Result<(), String> {
        let v = cx.v();
        let d = declared(v).map_err(|e| e.to_string())?;
        if d.contexts.is_empty() {
            return Ok(());
        }
        {
            let _s = crate::code_rule_dsl::logic::profile::span(|| "0597's passes: the program's SCCs, none through two passes".to_owned());
            refuse_crossing_cycles(v, &d).map_err(|e| e.to_string())?;
        }
        // Computed only in a profiled run (`profile::decision`), and spanned so, apart from the check.
        let _s = crate::code_rule_dsl::logic::profile::span(|| "0597's passes: rule 8's report (a profiled run's alone)".to_owned());
        crate::code_rule_dsl::logic::profile::decision("each made pass's relations by what they read (decision 0597 rule 8)", || {
            tape_local(v).iter().map(|(pass, (own, hosted))| format!("{pass}: {} read their tape alone ({}), {} a host's ({})", own.len(), own.iter().take(12).cloned().collect::<Vec<_>>().join(", "), hosted.len(), hosted.iter().take(12).cloned().collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join("; ")
        });
        Ok(())
    }
}

/// Each made pass's instance relations of program `v`, by what they read (decision 0597 rule 8), by pass name: those
/// whose rows are a function of the pass's own tape, and those that read a host's (`preparation::kept::tape_local`).
pub fn tape_local(v: &Version) -> BTreeMap<String, (BTreeSet<String>, BTreeSet<String>)> {
    let mut out: BTreeMap<String, (BTreeSet<String>, BTreeSet<String>)> = BTreeMap::new();
    for (pass, (own, hosted)) in super::plan::corpus::preparation::kept::tape_local(v) {
        let e = out.entry(pass.name).or_default();
        e.0.extend(own);
        e.1.extend(hosted);
    }
    out
}

/// A cycle through relations of two passes is refused, naming the passes and its relations.
fn refuse_crossing_cycles(v: &Version, d: &Declared) -> Result<(), Error> {
    let mut edges: super::front::Edges = BTreeMap::new();
    let mut nodes = BTreeSet::new();
    for r in v.rules() {
        let h = v.rel_name(r.head().rel()).to_owned();
        nodes.insert(h.clone());
        for a in r.reads() {
            let x = v.rel_name(a.rel()).to_owned();
            nodes.insert(x.clone());
            edges.entry(h.clone()).or_default().insert((x, a.neg()));
        }
    }
    for c in super::front::tarjan(&nodes, &edges) {
        let passes: BTreeSet<&str> = c.iter().map(|r| d.pass_of(r)).collect();
        if passes.len() > 1 {
            let rels: Vec<&str> = c.iter().map(String::as_str).take(12).collect();
            return bad(format!(
                "a cycle through the passes {}: {}{} (0597: a pass reads another's finished facts)",
                passes.into_iter().collect::<Vec<_>>().join(" and "),
                rels.join(", "),
                if c.len() > 12 { ", …" } else { "" }
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "contexts_tests.rs"]
mod tests;
