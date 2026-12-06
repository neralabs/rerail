//! Python's string annotations as core.rerail's relation, made by a batch only for a program that reads it
//! (`Annotations::new`'s `reads`), off the document's tape (`Document::tape`):
//!
//! ```text
//! string_annotation(s)             s (a `string` or `concatenated_string`) is a string Ruff 0.16.9's semantic model
//!                                  reads as a type definition (`scope::python::typedefs`: the scope table's
//!                                  `annotations`), nested ones included
//! ```
//!
//! Its tree is a tape value (decision 0431): `parsed(s, "annotation", root)` asks for it, and `corpus::guests` parses
//! the string's value as the `annotation` fragment, from a `type` (decision 0466), its root that `type`. A string the
//! parser refuses has `string_annotation(s)` and no `parsed` row. A string nested in an annotation (`"List['A']"`'s
//! `'A'`) is a node of its outer annotation's value: its row is made once that value is a document of the batch,
//! found by its range in the value's text.

use rerail_blocks::vector::Vector;
use super::{Dialect, Document, Projected, Relation};
use crate::code_rule_dsl::language::GrammarDialect;
use crate::code_rule_dsl::literal::SubTree;
use crate::code_rule_dsl::scope::{Reading, ScopeTable};
use crate::content_store::{StoreError, StoreResult};
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

/// The relation's name.
pub(crate) const RELATION: &str = "string_annotation";

/// The grammar of a string annotation's guest (`corpus::guests`).
const GRAMMAR: &str = "annotation";

/// The kinds a string annotation is a node of.
const HOSTS: [&str; 2] = ["string", "concatenated_string"];

/// One string type definition of a file (`string_annotations`).
pub(crate) struct Found {
    /// The string's range: in the source, or in its outer annotation's tree's text (`outer`).
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) tree: Arc<SubTree>,
    /// The annotation (an index of the list) whose tree holds this string, for a nested one.
    pub(crate) outer: Option<usize>,
}

/// Sound, allocation-free AST prefilter: returns `false` when it is mathematically impossible for Ruff's
/// `ScopeTable::build_in` to record any string type annotation for this file (avoiding full semantic scope
/// construction on files with no string literals inside type annotations or typing call/subscript constructs).
fn may_have_string_annotations(p: &Projected, dialect: &Dialect) -> bool {
    let f = p.f();
    let n = f.len() as u32;
    let mut has_assignment_str = false;
    let mut has_call_str = false;
    let mut has_subscript_str = false;
    for id in 0..n {
        let kind = dialect.name(f, id);
        if kind == "string" || kind == "concatenated_string" {
            let mut cur = f.parent(id);
            while let Some(p) = cur {
                match dialect.name(f, p) {
                    "type" | "type_alias_statement" | "type_parameter" | "generic_type" => return true,
                    "assignment" => has_assignment_str = true,
                    "call" => has_call_str = true,
                    "subscript" => has_subscript_str = true,
                    _ => {}
                }
                cur = f.parent(p);
            }
        }
    }
    if !has_assignment_str && !has_call_str && !has_subscript_str {
        return false;
    }
    let src: &str = &f.source;
    let callables = crate::code_rule_dsl::scope::python::typedefs::TYPING_CALLABLES;
    let subscripts = crate::code_rule_dsl::scope::python::typedefs::SUBSCRIPT_MEMBERS;
    for id in 0..n {
        if dialect.name(f, id) != "identifier" {
            continue;
        }
        let (s, e) = (f.start(id) as usize, f.end(id) as usize);
        let Some(name) = src.get(s..e) else { continue };
        if has_assignment_str && name.ends_with("TypeAlias") {
            return true;
        }
        if has_call_str && callables.contains(&name) {
            return true;
        }
        if has_subscript_str && subscripts.contains(&name) {
            return true;
        }
    }
    false
}

/// The string type definitions of a Python file, sorted by the scope table's order (the source's first, then nested
/// ones), each nested one's range in its outer annotation's tree's text.
pub(crate) fn string_annotations(tape: &crate::code_rule_dsl::tape::TapeDoc) -> Result<Vec<Found>, String> {
    let grep = ast_grep_core::AstGrep::doc(tape.clone());
    let table = ScopeTable::build_in(grep.root(), GrammarDialect::Python, usize::MAX, &|| false, Reading::default(), None)
        .map_err(|e| format!("scope table: {e:?}"))?;
    let mut out: Vec<Found> = Vec::with_capacity(table.annotations.len());
    for a in &table.annotations {
        // A nested string's range is in its outer tree's range space: that tree's offset plus its text's.
        let outer = out.iter().position(|o| {
            let offset = o.tree.offset();
            !o.tree.is_error() && offset <= a.start && a.end <= offset + o.tree.text().len()
        });
        let (start, end) = match outer {
            Some(o) => (a.start - out[o].tree.offset(), a.end - out[o].tree.offset()),
            None => (a.start, a.end),
        };
        out.push(Found { start, end, tree: Arc::clone(&a.tree), outer });
    }
    Ok(out)
}

/// A string annotation nested in another: its range in the outer one's text, and its own nested ones.
#[derive(Clone)]
struct Nested {
    start: usize,
    end: usize,
    inner: Vec<Nested>,
}

#[derive(Default)]
pub(super) struct Annotations {
    string_annotation: bool,
    hosts: Vector<i64>,
    /// The nested string annotations of each string annotation, for its guest: by the annotation's located value
    /// (`Projected::located`), the place its guest is asked at (`TapePlace::at`), not its node's id in the batch.
    nested: HashMap<i64, Vec<Nested>>,
    /// Each annotation guest of the batch: the node it stands at, and its string nodes by range in its text.
    guests: Vec<(i64, ByRange)>,
}

/// String nodes by their range in a text: each its id in the batch (a cell, decision 0724 §9), and its located value
/// (`Projected::located_of`), as a guest's place names it.
type ByRange = rustc_hash::FxHashMap<(u32, u32), (i64, i64)>;

impl Annotations {
    pub(super) fn new(reads: &BTreeSet<String>) -> Self {
        Self { string_annotation: reads.contains(RELATION), ..Self::default() }
    }

    /// Document `p`'s rows (`d` its document; `python`: it is Python's). A file's are read off its tape; an annotation
    /// guest's strings wait for `relations`, as its host may be a guest the batch holds after it.
    pub(super) fn document(&mut self, p: &Projected, d: &Document, dialect: Option<&Dialect>, python: bool) -> StoreResult<()> {
        let (true, true, Some(dialect)) = (self.string_annotation, python, dialect) else { return Ok(()) };
        let f = p.f();
        if let Some(g) = d.guest.as_deref() {
            if g.grammar == GRAMMAR {
                let by_range: ByRange = p
                    .node_ids()
                    .filter(|&(_, id, _)| HOSTS.contains(&dialect.name(f, id)))
                    .map(|(local, id, n)| ((f.start(id), f.end(id)), (n, p.located_of(p.global(local)))))
                    .collect();
                // A tape value (decision 0431) is at each string holding its text.
                match &g.made {
                    super::Made::Tape { places } => self.guests.extend(places.iter().map(|at| (at.at, by_range.clone()))),
                    _ => self.guests.push((g.at, by_range)),
                }
            }
            return Ok(());
        }
        let Some((tape, _)) = &d.tape else {
            return Err(StoreError::Invalid(format!("{}: string_annotation needs the document's tape", d.path)));
        };
        if tape.transducer_len() != f.len() {
            return Err(StoreError::Invalid(format!("{}: the tape is not the one the facts were read off", d.path)));
        }
        // Cache outermost string-annotation byte ranges (and nested ranges) per file digest across phases (`py_names`
        // -> `main`) so Ruff's `ScopeTable::build_in` runs once per file per corpus run instead of once per phase.
        type CachedAnn = Vec<(u32, u32, Vec<Nested>)>;
        let cached: Arc<CachedAnn> = if let Some(hit) =
            crate::code_rule_dsl::facts::layer_source::RunDocCache::get::<CachedAnn>("py.string_ann", d.digest, 0)
        {
            hit
        } else if !may_have_string_annotations(p, dialect) {
            let arc: Arc<CachedAnn> = Arc::new(Vec::new());
            crate::code_rule_dsl::facts::layer_source::RunDocCache::put("py.string_ann", d.digest, 0, Arc::clone(&arc), 64);
            arc
        } else {
            // A file whose scope table cannot be built (nesting past the build's depth or stack) gives no rows, and the
            // run goes on: one file ended a 30k-file run before. Its strings' names are then read as plain strings.
            let found = match string_annotations(tape) {
                Ok(found) => found,
                Err(e) => {
                    eprintln!("rerail: {}: its string annotations are not read ({e})", d.path);
                    return Ok(());
                }
            };
            // Each annotation's nested ones: an outer one comes before its nested ones, so the innermost are placed first.
            let mut nested: Vec<Vec<Nested>> = vec![Vec::new(); found.len()];
            for k in (0..found.len()).rev() {
                if let Some(o) = found[k].outer {
                    let inner = std::mem::take(&mut nested[k]);
                    nested[o].push(Nested { start: found[k].start, end: found[k].end, inner });
                }
            }
            let out: CachedAnn = found
                .iter()
                .enumerate()
                .filter(|(_, a)| a.outer.is_none())
                .map(|(k, a)| (a.start as u32, a.end as u32, std::mem::take(&mut nested[k])))
                .collect();
            let est_bytes = 64 + out.len() * 48;
            let arc = Arc::new(out);
            crate::code_rule_dsl::facts::layer_source::RunDocCache::put("py.string_ann", d.digest, 0, Arc::clone(&arc), est_bytes);
            arc
        };
        // Fast path: 95%+ of Python files have zero string annotations; skip scanning every node for `by_range`.
        if cached.is_empty() {
            return Ok(());
        }
        let by_range: ByRange = p
            .node_ids()
            .filter(|&(_, id, _)| HOSTS.contains(&dialect.name(f, id)))
            .map(|(local, id, n)| ((f.start(id), f.end(id)), (n, p.located_of(p.global(local)))))
            .collect();
        for (start, end, inner) in cached.iter() {
            if let Some(&(s, at)) = by_range.get(&(*start, *end)) {
                self.hosts.push(s);
                if !inner.is_empty() {
                    self.nested.insert(at, inner.clone());
                }
            }
        }
        Ok(())
    }

    /// The relation read: the files' string annotations, and those nested in the annotation guests of the batch, made
    /// since the last call. A guest whose host's annotations are not known yet waits for a later call (a batch that
    /// grows asks after each round, decision 0431 §6), and each annotation's nested ones are kept for their guests.
    pub(super) fn relations(&mut self) -> Vec<(&'static str, Relation)> {
        if !self.string_annotation {
            return Vec::new();
        }
        // A guest's strings are placed once its own host's are: a guest of a guest may come before it.
        let mut pending = std::mem::take(&mut self.guests);
        loop {
            let before = pending.len();
            pending.retain(|(at, by_range)| {
                let Some(nested) = self.nested.get(at).cloned() else { return true };
                for n in nested {
                    // The guest's text is the string's value, its positions the value's (decision 0466).
                    if let Some(&(s, at)) = by_range.get(&(n.start as u32, n.end as u32)) {
                        self.hosts.push(s);
                        if !n.inner.is_empty() {
                            self.nested.insert(at, n.inner);
                        }
                    }
                }
                false
            });
            if pending.len() == before {
                break;
            }
        }
        self.guests = pending;
        let mut r = Relation::new(&["s"], rerail_blocks::order::Order::on(0, &[]));
        let hosts: BTreeSet<i64> = std::mem::take(&mut self.hosts).into_iter().collect();
        hosts.iter().for_each(|&s| r.push(&[s]));
        vec![(RELATION, r)]
    }
}

/// Python's string annotations as a batch's producer (`syntax::Producer`).
pub struct Producer;

impl super::Producer for Producer {
    fn dialect(&self) -> crate::code_rule_dsl::language::GrammarDialect {
        crate::code_rule_dsl::language::GrammarDialect::Python
    }
    fn taped(&self) -> &'static [&'static str] {
        &[RELATION]
    }
    fn start(&self, reads: &BTreeSet<String>, _: &[String]) -> Box<dyn super::ProducerRun> {
        Box::new(Annotations::new(reads))
    }
}

impl super::ProducerRun for Annotations {
    fn name(&self) -> &'static str {
        "string annotations"
    }
    fn document(&mut self, p: &Projected, d: &Document, dialect: Option<&Dialect>, own: bool, _: &mut dyn FnMut(&str) -> usize) -> StoreResult<()> {
        Annotations::document(self, p, d, dialect, own)
    }
    fn relations(&mut self, _: &dyn Fn(i64) -> i64) -> Vec<(&'static str, Relation)> {
        Annotations::relations(self)
    }
    fn reads_guests(&self) -> bool {
        true
    }
}
