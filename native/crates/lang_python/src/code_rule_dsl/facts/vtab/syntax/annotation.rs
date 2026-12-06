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

/// Converts raw `(start, end, tree)` scope-table annotations into `Found` entries with nested ranges resolved
/// relative to their enclosing outer annotation tree.
fn found_from_annotations(raw: impl ExactSizeIterator<Item = (usize, usize, Arc<SubTree>)>) -> Vec<Found> {
    let mut out: Vec<Found> = Vec::with_capacity(raw.len());
    for (a_start, a_end, tree) in raw {
        // A nested string's range is in its outer tree's range space: that tree's offset plus its text's.
        let outer = out.iter().position(|o| {
            let offset = o.tree.offset();
            !o.tree.is_error() && offset <= a_start && a_end <= offset + o.tree.text().len()
        });
        let (start, end) = match outer {
            Some(o) => (a_start - out[o].tree.offset(), a_end - out[o].tree.offset()),
            None => (a_start, a_end),
        };
        out.push(Found { start, end, tree, outer });
    }
    out
}

/// The string type definitions of a Python file, sorted by the scope table's order (the source's first, then nested
/// ones), each nested one's range in its outer annotation's tree's text.
pub(crate) fn string_annotations(tape: &crate::code_rule_dsl::tape::TapeDoc) -> Result<Vec<Found>, String> {
    let grep = ast_grep_core::AstGrep::doc(tape.clone());
    let table = ScopeTable::build_in(grep.root(), GrammarDialect::Python, usize::MAX, &|| false, Reading::default(), None)
        .map_err(|e| format!("scope table: {e:?}"))?;
    Ok(found_from_annotations(table.annotations.iter().map(|a| (a.start, a.end, Arc::clone(&a.tree)))))
}

/// Like [`string_annotations`], reusing a `ScopeTable` already kept in `BuiltTables` (when W or another pass built it)
/// and handing any newly built `ScopeTable` to `BuiltTables::keep` so downstream `fact_rows.tape` matchers take it
/// without building a second `ScopeTable` for the same file.
fn string_annotations_and_keep(tape: &crate::code_rule_dsl::tape::TapeDoc) -> Result<Vec<Found>, String> {
    use crate::code_rule_dsl::matcher::resolve::BuiltTables;
    if let Some(raw) = BuiltTables::peek_annotations(tape.document_source()) {
        return Ok(found_from_annotations(raw.into_iter()));
    }
    let grep = ast_grep_core::AstGrep::doc(tape.clone());
    let table = ScopeTable::build_in(grep.root(), GrammarDialect::Python, usize::MAX, &|| false, Reading::default(), None)
        .map_err(|e| format!("scope table: {e:?}"))?;
    let found = found_from_annotations(table.annotations.iter().map(|a| (a.start, a.end, Arc::clone(&a.tree))));
    BuiltTables::keep(tape.document_source(), None, table);
    Ok(found)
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

/// Cached range/nesting entries of `string_annotations` for one file digest, shared across all stages of a run
/// (decision 0442: run-local via `profile::shared`, avoiding repeated `ScopeTable::build_in` on the same file).
type CachedFound = Arc<[(usize, usize, Option<usize>)]>;

#[derive(Default)]
struct SharedAnnotations(std::sync::RwLock<rustc_hash::FxHashMap<[u8; 32], Result<CachedFound, String>>>);

/// Trailing ASCII/UTF-8 identifier segment of a call callee or subscript value expression (e.g. `typing.cast`,
/// `(t.List)` -> `"cast"`, `"List"`), matching `sweep.rs`'s `last_segment`.
fn last_ident(text: &str) -> &str {
    let trimmed = text.trim_end_matches(|c: char| c.is_ascii_whitespace() || c == ')');
    let start = trimmed
        .rfind(|c: char| !(c.is_alphanumeric() || c == '_'))
        .map_or(0, |i| i + 1);
    &trimmed[start..]
}

/// Sound fast pre-check on `FactsIn` before building a full `ScopeTable` for `string_annotations`: returns `false`
/// only when no `string` or `concatenated_string` node in `f` can possibly sit inside any `TypeRoot` that
/// `scope::python::sweep` records (`type`, `type_alias_statement`, `type_parameter`, `generic_type`, `TypeAlias`
/// annotated assignment, or a `call`/`subscript` whose head or aliased import matches `TYPING_CALLABLES` /
/// `SUBSCRIPT_MEMBERS`).
fn may_have_string_annotations(f: crate::code_rule_dsl::facts::core::FactsIn<'_>, dialect: &Dialect) -> bool {
    use crate::code_rule_dsl::facts::core::kind_atom;
    use crate::code_rule_dsl::scope::python::typedefs::{SUBSCRIPT_MEMBERS, TYPING_CALLABLES};

    let source = f.source.as_str();
    let tag = f.tag;
    let kind_count = dialect.catalog.kind_count() as u16;
    let mut string_codes = [0u16; 4];
    let mut n_str = 0usize;
    let mut alias_code: Option<u16> = None;
    for c in 0..kind_count {
        match dialect.catalog.kind_name(c) {
            Some("string" | "concatenated_string") if n_str < string_codes.len() => {
                string_codes[n_str] = c;
                n_str += 1;
            }
            Some("aliased_import") => alias_code = Some(c),
            _ => {}
        }
    }
    let has_type_alias = source.contains("TypeAlias");
    // Conservative check: `Literal` / `Annotated` only act as typing constructs when imported from typing/typing_extensions
    // (and not locally shadowed by `class Literal`/`def Literal` etc.).
    let has_typing_import = source.contains("typing");
    let literal_unshadowed = has_typing_import && !source.contains("class Literal") && !source.contains("def Literal");
    let annotated_unshadowed = has_typing_import && !source.contains("class Annotated") && !source.contains("def Annotated");
    let mut aliased_checked = false;
    let mut callable_aliases: Vec<&str> = Vec::new();
    let mut subscript_aliases: Vec<&str> = Vec::new();
    let mut is_aliased_name = |f: crate::code_rule_dsl::facts::core::FactsIn<'_>, ident: &str, for_call: bool| -> bool {
        if !aliased_checked {
            aliased_checked = true;
            if let Some(ac) = alias_code {
                f.each_of_kind(kind_atom(tag, ac), &mut |aid| {
                    let (a, b) = (f.start(aid) as usize, f.end(aid) as usize);
                    if let Some(seg) = source.get(a..b)
                        && let Some((left, right)) = seg.split_once(" as ")
                    {
                        let orig = left.trim();
                        let alias = right.trim();
                        if alias.is_empty() {
                            return;
                        }
                        let last = orig.rsplit('.').next().unwrap_or(orig);
                        if TYPING_CALLABLES.contains(&last) {
                            callable_aliases.push(alias);
                        }
                        if last != "Literal" && SUBSCRIPT_MEMBERS.contains(&last) {
                            subscript_aliases.push(alias);
                        }
                    }
                });
            }
        }
        if for_call { callable_aliases.contains(&ident) } else { subscript_aliases.contains(&ident) }
    };

    let mut may = false;
    for &sc in &string_codes[..n_str] {
        if may {
            break;
        }
        f.each_of_kind(kind_atom(tag, sc), &mut |sid| {
            if may {
                return;
            }
            // Fast skip f/b/t-prefixed strings (`typedefs::plain_string` rejects them).
            if let Some(s) = source.get(f.start(sid) as usize..f.end(sid) as usize) {
                let prefix = &s[..s.find(['\'', '"']).unwrap_or(0)];
                if prefix.bytes().any(|b| matches!(b, b'f' | b'F' | b'b' | b'B' | b't' | b'T')) {
                    return;
                }
            }
            // Walk ALL the way up so an enclosing `Literal[...]` (monotonic `TYPING_LITERAL = true`) or `Annotated`
            // metadata argument or non-typing `call` cancels `type`/`type_parameter` nodes below it.
            // `state`: None = not yet decided by inner construct; Some(true) = an inner construct enabled
            // `TYPE_DEFINITION = true`. Any `flags.with(false)` when `state == None` cancels immediately.
            let mut state: Option<bool> = None;
            let mut prev = sid;
            let mut cur = f.parent(sid);
            while let Some(p) = cur {
                match dialect.name(f, p) {
                    "type" | "type_alias_statement" | "type_parameter" => {
                        state.get_or_insert(true);
                    }
                    "generic_type" => {
                        let children = f.children(p);
                        if let Some(&head) = children.first()
                            && prev != head
                            && let Some(s) = source.get(f.start(head) as usize..f.end(head) as usize)
                        {
                            let ident = last_ident(s);
                            if ident == "Literal" && literal_unshadowed {
                                // `TYPING_LITERAL = true` is monotonic for the whole subtree.
                                return;
                            }
                            if ident == "Annotated" && annotated_unshadowed
                                && let Some(&tp) = children.iter().find(|&&c| dialect.name(f, c) == "type_parameter")
                            {
                                let mut args = f.children(tp).into_iter().filter(|&c| f.named(c) && dialect.name(f, c) != "comment");
                                let first_arg = args.next();
                                let has_second = args.next().is_some();
                                if has_second && first_arg.is_some_and(|a| sid >= f.subtree_end(a) || sid < a) {
                                    // Metadata argument of `Annotated[T, ...]` sets `definition = false`.
                                    if state.is_none() {
                                        return;
                                    }
                                } else {
                                    state.get_or_insert(true);
                                }
                            } else {
                                state.get_or_insert(true);
                            }
                        }
                    }
                    "assignment" if has_type_alias => {
                        // Only `TypeAlias`-annotated assignments read their RHS as a type definition.
                        let children = f.children(p);
                        let has_type_child = children.iter().any(|&c| dialect.name(f, c) == "type");
                        if has_type_child && children.first().is_none_or(|&lhs| prev != lhs) {
                            state.get_or_insert(true);
                        }
                    }
                    "call" => {
                        let children = f.children(p);
                        if let Some(&func) = children.first()
                            && prev != func
                            && let Some(s) = source.get(f.start(func) as usize..f.end(func) as usize)
                        {
                            let ident = last_ident(s);
                            let is_alias = is_aliased_name(f, ident, true);
                            if is_alias {
                                state.get_or_insert(true);
                            } else if TYPING_CALLABLES.contains(&ident) {
                                // Check argument position for callables whose arg 0 is a name or arg >= 1 is a value.
                                let arg_list = children.iter().copied().find(|&c| dialect.name(f, c) == "argument_list");
                                let mut non_type_arg = false;
                                if let Some(al) = arg_list {
                                    let mut pos_idx = 0usize;
                                    for arg in f.children(al) {
                                        if !f.named(arg) || dialect.name(f, arg) == "comment" {
                                            continue;
                                        }
                                        let ak = dialect.name(f, arg);
                                        if sid >= arg && sid < f.subtree_end(arg) {
                                            if ak != "keyword_argument" && ak != "dictionary_splat" {
                                                match ident {
                                                    "TypeVar" | "NewType" | "NamedTuple" | "TypedDict" | "TypeAliasType" if pos_idx == 0 => {
                                                        non_type_arg = true;
                                                    }
                                                    "cast" | "TypeForm" if pos_idx > 0 => {
                                                        non_type_arg = true;
                                                    }
                                                    _ => {}
                                                }
                                            }
                                            break;
                                        }
                                        if ak != "keyword_argument" && ak != "dictionary_splat" {
                                            pos_idx += 1;
                                        }
                                    }
                                }
                                if non_type_arg {
                                    if state.is_none() {
                                        return;
                                    }
                                } else {
                                    state.get_or_insert(true);
                                }
                            } else if state.is_none() {
                                // Any non-typing call passes `flags.with(false)` to all its arguments (`typedefs.rs:735`).
                                return;
                            }
                        }
                    }
                    "subscript" => {
                        let children = f.children(p);
                        if let Some(&val) = children.first()
                            && prev != val
                            && let Some(s) = source.get(f.start(val) as usize..f.end(val) as usize)
                        {
                            let ident = last_ident(s);
                            if ident == "Literal" && literal_unshadowed {
                                return;
                            }
                            if ident == "Annotated" && annotated_unshadowed {
                                let slices: Vec<u32> = children
                                    .iter()
                                    .copied()
                                    .skip(1)
                                    .filter(|&c| f.named(c) && dialect.name(f, c) != "comment")
                                    .collect();
                                let first_elem = match slices.as_slice() {
                                    [single] if dialect.name(f, *single) == "tuple" => f
                                        .children(*single)
                                        .into_iter()
                                        .find(|&c| f.named(c) && dialect.name(f, c) != "comment"),
                                    [first, _, ..] => Some(*first),
                                    _ => None,
                                };
                                if let Some(first) = first_elem {
                                    if sid >= f.subtree_end(first) || sid < first {
                                        if state.is_none() {
                                            return;
                                        }
                                    } else {
                                        state.get_or_insert(true);
                                    }
                                }
                            } else if SUBSCRIPT_MEMBERS.contains(&ident) || is_aliased_name(f, ident, false) {
                                state.get_or_insert(true);
                            }
                        }
                    }
                    _ => {}
                }
                prev = p;
                cur = f.parent(p);
            }
            if state == Some(true) {
                may = true;
            }
        });
    }
    may
}

impl Annotations {
    pub(super) fn new(reads: &BTreeSet<String>) -> Self {
        Self { string_annotation: reads.contains(RELATION), ..Self::default() }
    }

    /// Document `p`'s rows (`d` its document; `python`: it is Python's). A file's are read off its tape; an annotation
    /// guest's strings wait for `relations`, as its host may be a guest the batch holds after it.
    pub(super) fn document(&mut self, p: &Projected, d: &Document, dialect: Option<&Dialect>, python: bool) -> StoreResult<()> {
        let (true, true, Some(dialect)) = (self.string_annotation, python, dialect) else { return Ok(()) };
        let f = p.f();
        let build_by_range = || -> ByRange {
            use crate::code_rule_dsl::facts::core::{NONE, kind_atom};
            let mut by_range = ByRange::default();
            let tag = f.tag;
            let kind_count = dialect.catalog.kind_count() as u16;
            for c in 0..kind_count {
                if dialect.catalog.kind_name(c).is_some_and(|k| HOSTS.contains(&k)) {
                    f.each_of_kind(kind_atom(tag, c), &mut |id| {
                        let local = p.local_of_node(id);
                        if local != NONE {
                            let n = p.global_node(local, id);
                            by_range.insert((f.start(id), f.end(id)), (n, p.located_of(p.global(local))));
                        }
                    });
                }
            }
            by_range
        };
        if let Some(g) = d.guest.as_deref() {
            if g.grammar == GRAMMAR {
                let by_range = build_by_range();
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
        // A file whose scope table cannot be built (nesting past the build's depth or stack) gives no rows, and the
        // run goes on: one file ended a 30k-file run before. Its strings' names are then read as plain strings.
        let shared = crate::code_rule_dsl::logic::profile::shared::<SharedAnnotations>();
        let cached = shared.0.read().unwrap_or_else(|e| e.into_inner()).get(&d.digest).cloned();
        let found = match cached {
            Some(Ok(found)) => found,
            Some(Err(_)) => return Ok(()),
            None => {
                if !may_have_string_annotations(f, dialect) {
                    let empty: CachedFound = Arc::from([]);
                    shared.0.write().unwrap_or_else(|e| e.into_inner()).entry(d.digest).or_insert(Ok(empty));
                    return Ok(());
                }
                let res = string_annotations_and_keep(tape).map(|v| {
                    v.into_iter().map(|a| (a.start, a.end, a.outer)).collect::<Vec<_>>().into()
                });
                let mut guard = shared.0.write().unwrap_or_else(|e| e.into_inner());
                let entry = guard.entry(d.digest).or_insert_with(|| res.clone()).clone();
                drop(guard);
                match entry {
                    Ok(found) => found,
                    Err(e) => {
                        eprintln!("rerail: {}: its string annotations are not read ({e})", d.path);
                        return Ok(());
                    }
                }
            }
        };
        if found.is_empty() {
            return Ok(());
        }
        let by_range = build_by_range();
        // Each annotation's nested ones: an outer one comes before its nested ones, so the innermost are placed first.
        let mut nested: Vec<Vec<Nested>> = vec![Vec::new(); found.len()];
        for k in (0..found.len()).rev() {
            let (start, end, outer) = found[k];
            if let Some(o) = outer {
                let inner = std::mem::take(&mut nested[k]);
                nested[o].push(Nested { start, end, inner });
            }
        }
        for (k, &(start, end, outer)) in found.iter().enumerate() {
            if outer.is_none()
                && let Some(&(s, at)) = by_range.get(&(start as u32, end as u32))
            {
                self.hosts.push(s);
                let inner = std::mem::take(&mut nested[k]);
                if !inner.is_empty() {
                    self.nested.insert(at, inner);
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
