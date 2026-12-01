//! Guest documents (decision 0055): the code a file holds in another grammar, or in its own grammar as a string,
//! made into documents of the chunk before the policy runs.
//!
//! A chunk's guests come from requests its rules make:
//! - `embed(d, at, grammar, role)` and `embed_value(d, at, grammar, role, text)`: a library's declared embeds
//!   (`.guests off` leaves them out);
//! - `rr_embed_req(at, grammar)`: what a rule's `parsed(at, grammar, r)` or `sub_tape(at, grammar, t)` asks for, from
//!   the literals that bind `at` (`rr::lower`). Its role is "fragment".
//!
//! The rules that make requests (the embed slice) run over the chunk, the guests are parsed and the batch is rebound
//! with them, and the slice runs again over the new documents: a string inside a parsed annotation is asked for in
//! the next round. At most [`DEPTH`] rounds; each round's guests are parts of the last round's.
//!
//! A guest's text:
//! - a string node, for any grammar: its contents. A plain one (no escapes, no `r` prefix) is a copied stretch of the
//!   host, so its nodes have the file's lines and columns; an escaped one, or a concatenation of strings, is its
//!   decoded value, its stretches mapped to the host (an escape's output standing at the escape). In an `annotation`,
//!   every node of such a one stands at the whole string, as Ruff places a type string that is no plain copy of its
//!   text (decision 0726). A bytes literal or an f-string gives no guest, as Ruff parses neither as a type;
//! - a Markdown `inline` or `pipe_table_cell` node: its text without its `block_continuation`s, as tree-sitter-md
//!   gives its inline grammar (decision 0238); each piece is a copied stretch, so its nodes have the file's places;
//! - any other node: its text, copied;
//! - `embed_value`'s text, standing at `at`.
//!
//! A grammar name is a dialect label (`python`, `sql`, `typescript`, …) or `annotation`: Python's expression, parsed
//! as `( … )` with the expression inside the parentheses as its root, as rrlab does. The `)` stands on a line of its
//! own, so a comment ending the text does not hide it: Ruff parses a type string as a parenthesized expression,
//! where a comment and line breaks are allowed (`Foo['''…]  # Comment''']`). Its tape is the tape cache's,
//! keyed by its text, so equal texts in any file are parsed once.

use crate::code_rule_dsl::facts::core::{self, Built};
use crate::code_rule_dsl::facts::vtab::syntax::{self, Document, Guest, Made, Placement};
use crate::content_store::ContentStore;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

/// Rounds of the embed slice per chunk: embeds of embeds, to this depth. A guard, not a limit anyone should reach.
pub(super) const DEPTH: usize = 4;

/// The relations requests are read from.
pub(super) const LIBRARY: [&str; 2] = ["embed", "embed_value"];
pub(super) const DEMAND: &str = "rr_embed_req";
/// `@parse(g, x)`'s and `@splice(t, n, t2)`'s demands (decision 0058 §4, `rr::lower`).
pub(super) const PARSE: &str = "rr_parse_req";
pub(super) const SPLICE: &str = "rr_splice_req";
/// The demands rules make.
pub(super) const DEMANDS: [&str; 3] = [DEMAND, PARSE, SPLICE];
/// The relations a rule reads guests and values through (`rr::lower`'s guest relations): a program none of whose
/// needed rules reads one makes no guest.
pub(in crate::code_rule_dsl) const READS: [&str; 10] = ["parsed", "sub_tape", "guest", "doc_root", "doc_role", "tape_of", "host_node", "parse_of", "unparse_of", "splice_of"];
/// Every relation a request is read from: a run with a rule deriving one makes guests.
pub(in crate::code_rule_dsl) const REQUESTS: [&str; 5] = ["embed", "embed_value", DEMAND, PARSE, SPLICE];
/// The engine's relations a combined run shares across its programs (`corpus::combine` prefixes no program's): the
/// requests, which the runner reads by name, and the guest policy.
pub(super) const SHARED: [&str; 6] = ["embed", "embed_value", DEMAND, PARSE, SPLICE, crate::code_rule_dsl::facts::vtab::syntax::GUEST_POLICY];

/// One document asked for.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) enum Request {
    /// The code at host node `at`, in `grammar`, with its text when it is a value (`embed_value`).
    Guest { at: i64, grammar: String, role: String, text: Option<String> },
    /// `@parse(grammar, text)`, asked at location `at` (the asking document's).
    Parse { at: i64, grammar: String, text: String },
    /// `@splice(_, node, with)`: node's tape, with node's text replaced by tape `with`'s.
    Splice { node: i64, with: String },
}

/// The location a slice's output line asks at (`requests`): `embed`'s and `embed_value`'s second column, a demand's
/// first. Whose request it is: that location's file's (decision 0225 §2).
pub(super) fn asked_at(rel: &str, rows: &crate::code_rule_dsl::logic::plan::output::Rows, i: usize) -> Option<i64> {
    let col = match rel {
        "embed" | "embed_value" => 1,
        DEMAND | PARSE | SPLICE => 0,
        _ => return None,
    };
    match rows.cell(i, col) {
        crate::code_rule_dsl::logic::plan::output::Cell::Int(at) if col < rows.width() => Some(at),
        _ => None,
    }
}

/// The requests of a slice run's outputs, in order. A library's embeds are made whatever a program shows: `.guests
/// off` hides them from its rules (decision 0058 §1), and `guest` still reaches them.
pub(super) fn requests(outputs: &BTreeMap<String, std::sync::Arc<crate::code_rule_dsl::logic::plan::output::Rows>>) -> Vec<Request> {
    use crate::code_rule_dsl::logic::plan::output::Cell;
    let mut out = Vec::new();
    // Each request relation's rows of `n` values, as the run handed them (typed: nothing read from text).
    let rows = |rel: &str, n: usize| {
        outputs.get(rel).filter(|r| r.width() == n).into_iter().flat_map(move |r| (0..r.len()).map(move |i| (0..n).map(|c| r.cell(i, c)).collect::<Vec<Cell<'_>>>()))
    };
    for c in rows("embed", 4) {
        if let [_, Cell::Int(at), Cell::Text(g), Cell::Text(r)] = c[..] {
            out.push(Request::Guest { at, grammar: g.to_owned(), role: r.to_owned(), text: None });
        }
    }
    for c in rows("embed_value", 5) {
        if let [_, Cell::Int(at), Cell::Text(g), Cell::Text(r), Cell::Text(t)] = c[..] {
            out.push(Request::Guest { at, grammar: g.to_owned(), role: r.to_owned(), text: Some(t.to_owned()) });
        }
    }
    for c in rows(DEMAND, 2) {
        if let [Cell::Int(at), Cell::Text(g)] = c[..] {
            out.push(Request::Guest { at, grammar: g.to_owned(), role: "fragment".to_owned(), text: None });
        }
    }
    // `at`, the location that asked, says whose the value is; equal texts are one value (`Guests::value`).
    for c in rows(PARSE, 3) {
        if let [Cell::Int(at), Cell::Text(g), Cell::Text(x)] = c[..] {
            out.push(Request::Parse { at, grammar: g.to_owned(), text: x.to_owned() });
        }
    }
    for c in rows(SPLICE, 2) {
        if let [Cell::Int(node), Cell::Text(t2)] = c[..] {
            out.push(Request::Splice { node, with: t2.to_owned() });
        }
    }
    out.sort();
    out.dedup();
    out
}

/// The embedding a grammar name names for `host` (decision 0222): one its dialect embeds programs through
/// (`GrammarDialect::embeds`), by its registry id (`script-block` for a `.vue` file).
fn embedding(host: &Document, name: &str) -> Option<crate::code_rule_dsl::language::Via> {
    let dialect = crate::code_rule_dsl::language::from_tape_tag(core::facts_tag(&host.facts))?;
    dialect.embeds().iter().map(|&(via, _)| via).find(|via| via.id() == name)
}

/// A grammar name's dialect label, and whether its text is parsed in a wrapper (an expression's `( … )`): a
/// fragment the registry declares (decision 0082), or a dialect's label.
fn grammar(name: &str) -> Option<(&'static str, bool)> {
    if let Some((dialect, start)) = crate::code_rule_dsl::language::fragment(name) {
        return crate::code_rule_dsl::language::label(dialect).map(|label| (label, start == "expression"));
    }
    let dialect = crate::code_rule_dsl::language::dialect_by_label(name)?;
    crate::code_rule_dsl::language::label(dialect).map(|label| (label, false))
}

/// A document's key past every file's (`memo::doc_keys` gives files keys below `GUEST_KEYS`), with `key << 32`
/// positive: a function of what it is (a guest's host path, place and grammar), so a memoised row's guest nodes keep
/// their ids. A code guest in the run's language takes `GUEST_KEYS..ANNOTATION_KEYS`, which a policy shows; an
/// annotation `ANNOTATION_KEYS..HIDDEN_KEYS`; every other document `HIDDEN_KEYS..2^31` (decision 0058 §1).
fn key(parts: &[&[u8]], range: Range, taken: &mut HashSet<u32>) -> u32 {
    use crate::code_rule_dsl::facts::vtab::syntax::{ANNOTATION_KEYS, GUEST_KEYS, HIDDEN_KEYS};
    let (base, end) = match range {
        Range::Code => (GUEST_KEYS, ANNOTATION_KEYS),
        Range::Annotation => (ANNOTATION_KEYS, HIDDEN_KEYS),
        Range::Hidden => (HIDDEN_KEYS, 1u32 << 31),
    };
    let span = end - base;
    let mut h = Sha256::new();
    for p in parts {
        h.update((p.len() as u64).to_le_bytes());
        h.update(p);
    }
    let hash: [u8; 32] = h.finalize().into();
    let mut k = u32::from_le_bytes(hash[..4].try_into().expect("4 bytes")) % span;
    while !taken.insert(base + k) {
        k = (k + 1) % span;
    }
    base + k
}

/// Which keys a document takes (`key`).
#[derive(Clone, Copy)]
enum Range {
    Code,
    Annotation,
    Hidden,
}

/// A string's text as a placement: copied when its normalized text is a stretch of the host, mapped when it has
/// escapes; `None` for what is not a constant string.
fn string_text(label: &str, kind: &str, text: &str, start: u32, node: [u32; 2]) -> Option<(String, Placement)> {
    let n = syntax::normalized::normalized(label, kind, text)?;
    let place = match n.copied() {
        Some(delta) => Placement::Copied { delta: i64::from(start) + delta, within: node },
        None => {
            let pieces = n.pieces.iter().map(|p| syntax::normalized::Piece { s: p.s + i64::from(start), ..*p }).collect();
            Placement::Mapped { pieces, within: node }
        }
    };
    Some((n.text, place))
}

/// The text of host node `local` to parse, and where it stands: a string's normalized text (decision 0058 §3; a
/// concatenation's parts joined), any other node's text, copied.
fn host_text(host: &Document, ids: &[(u32, &'static str)], local: u32) -> Option<(String, Placement)> {
    let f = &*host.facts;
    let &(id, kind) = ids.get(local as usize)?;
    let (start, end) = (f.start(id), f.end(id));
    let node = [start, end];
    let tag = core::facts_tag(f);
    let label = crate::code_rule_dsl::language::from_tape_tag(tag).and_then(crate::code_rule_dsl::language::label).unwrap_or("");
    let is_string = |kind: &str| matches!(kind, "string" | "string_literal" | "raw_string_literal" | "interpreted_string_literal");
    if is_string(kind) {
        return string_text(label, kind, f.text(id), start, node);
    }
    if label == "markdown" && matches!(kind, "inline" | "pipe_table_cell") {
        return Some(markdown_inline_text(f, id));
    }
    if kind == "concatenated_string" {
        let mut value = String::new();
        let mut pieces = Vec::new();
        let mut tail = i64::from(end);
        for c in f.children(id) {
            let Some(&(_, k)) = ids.iter().find(|&&(i, _)| i == c) else { continue };
            if !is_string(k) {
                continue;
            }
            let (text, place) = string_text(label, k, f.text(c), f.start(c), node)?;
            let at = value.len() as u32;
            match place {
                Placement::Copied { delta, .. } => {
                    pieces.push(syntax::normalized::Piece { d: at, s: delta, escape: false });
                    tail = delta + text.len() as i64;
                }
                Placement::Mapped { pieces: p, .. } => {
                    pieces.extend(p[..p.len() - 1].iter().map(|p| syntax::normalized::Piece { d: p.d + at, ..*p }));
                    tail = p.last().map_or(tail, |p| p.s);
                }
                Placement::At(_) | Placement::Segments(_) => return None,
            }
            value.push_str(&text);
        }
        pieces.push(syntax::normalized::Piece { d: value.len() as u32, s: tail, escape: false });
        return Some((value, Placement::Mapped { pieces: pieces.into(), within: node }));
    }
    Some((f.text(id).to_owned(), Placement::Copied { delta: i64::from(start), within: node }))
}

/// The text of a Markdown `inline` or `pipe_table_cell` node, as tree-sitter-md's `MarkdownParser` gives its inline
/// parser: the node's bytes without its named children after the first (its `block_continuation`s, a container's
/// `> ` or indent on a continued line). The pieces are copied stretches of the host, so its nodes have the file's
/// lines and columns.
pub fn markdown_inline_text(f: &core::Facts, id: u32) -> (String, Placement) {
    let (start, end) = (f.start(id), f.end(id));
    let src = f.source.as_bytes();
    let mut text = Vec::new();
    let mut pieces = Vec::new();
    let mut from = start;
    // tree-sitter-md leaves the first child in (its loop starts at the second), as here.
    for &c in f.children(id).iter().skip(1) {
        if syntax::kind_name(f, c) != "block_continuation" {
            continue;
        }
        let (a, b) = (f.start(c), f.end(c));
        pieces.push(syntax::normalized::Piece { d: text.len() as u32, s: i64::from(from), escape: false });
        text.extend_from_slice(&src[from as usize..a as usize]);
        from = b;
    }
    pieces.push(syntax::normalized::Piece { d: text.len() as u32, s: i64::from(from), escape: false });
    text.extend_from_slice(&src[from as usize..end as usize]);
    pieces.push(syntax::normalized::Piece { d: text.len() as u32, s: i64::from(end), escape: false });
    let text = String::from_utf8(text).expect("cut at node bounds, which are characters'");
    if pieces.len() == 2 {
        return (text, Placement::Copied { delta: i64::from(start), within: [start, end] });
    }
    (text, Placement::Mapped { pieces: pieces.into(), within: [start, end] })
}

/// The guests' makers' state for one chunk: the run's language and shape, the hosts' numberings, the guests made, and
/// the keys taken.
#[derive(Default)]
pub(super) struct Guests {
    run: &'static str,
    /// The run's projection: its node ids are what requests name (`syntax::numbering`).
    shape: syntax::Shape,
    numbering: HashMap<u32, syntax::Numbering>,
    made: HashSet<(i64, String)>,
    asked: HashSet<Request>,
    taken: HashSet<u32>,
    /// Each guest's host file (`memo` attributes a guest's rows to it).
    pub(super) host_of: HashMap<i64, i64>,
    /// Each value made, by grammar and what made it: its key. A value is one per text in a chunk.
    values: HashMap<(String, String), i64>,
    /// Each value's files: those whose rules asked for it (O96). `memo` attributes its rows to each.
    files: HashMap<i64, BTreeSet<i64>>,
    /// Made, and given no guest (no text to parse, or no grammar), this chunk.
    pub(super) refused: usize,
    /// Whether the guests it makes are recorded (`record`): not those made again for a reader (`remake`).
    records: bool,
}

impl Guests {
    /// For a run over `run`'s files (a dialect label) in `shape`.
    pub(super) fn new(run: &'static str, shape: syntax::Shape) -> Self {
        Self { run, shape, records: true, ..Self::default() }
    }

    /// Each value document's files.
    pub(super) fn askers(&self) -> HashMap<i64, Vec<i64>> {
        self.files.iter().map(|(k, f)| (*k, f.iter().copied().collect())).collect()
    }

    /// The files of document `doc`: a file's own key, a guest's host file, or the files that asked for a value.
    fn files_of(&self, doc: i64) -> BTreeSet<i64> {
        match self.files.get(&doc) {
            Some(files) => files.clone(),
            None => BTreeSet::from([self.host_of.get(&doc).copied().unwrap_or(doc)]),
        }
    }

    /// Value `(grammar, identity)` asked for by document `asker`: true when it is made already (its files grow).
    fn known(&mut self, grammar: &str, identity: &str, asker: i64) -> bool {
        let files = self.files_of(asker);
        match self.values.get(&(grammar.to_owned(), identity.to_owned())) {
            Some(key) => {
                self.files.entry(*key).or_default().extend(files);
                true
            }
            None => false,
        }
    }

    /// The documents `requests` ask for that are not made yet; `docs` holds their hosts.
    pub(super) fn make(&mut self, requests: Vec<Request>, docs: &[Document], cache: Option<&ContentStore>) -> Result<Vec<Document>, String> {
        let by_key: HashMap<u32, &Document> = docs.iter().map(|d| (d.key, d)).collect();
        let mut out = Vec::new();
        for r in requests {
            // A guest is one per place and grammar, whatever its role.
            let first = match &r {
                Request::Guest { at, grammar, .. } => self.made.insert((*at, grammar.clone())),
                _ => self.asked.insert(r.clone()),
            };
            if !first {
                continue;
            }
            let made = match r {
                Request::Guest { at, grammar, role, text } => self.guest(&by_key, at, &grammar, &role, text, cache)?,
                Request::Parse { at, grammar, text } => {
                    let asker = super::memo::document_of(at);
                    if self.known(&grammar, &format!("parse:{text}"), asker) {
                        continue;
                    }
                    self.value(&by_key, asker, &grammar, text.clone(), Made::Parse { text }, cache)?
                }
                Request::Splice { node, with } => {
                    let asker = super::memo::document_of(node);
                    if self.known("", &format!("splice:{node}:{with}"), asker) {
                        continue;
                    }
                    match self.splice(&by_key, docs, node, &with)? {
                        Some((grammar, text, tape, _)) => self.value(&by_key, asker, &grammar, text, Made::Splice { tape, node, with }, cache)?,
                        None => None,
                    }
                }
            };
            match made {
                Some(d) => out.push(d),
                None => self.refused += 1,
            }
        }
        Ok(out)
    }

    /// The guest at host node `at`, and what made it recorded where a `Recording` asks (decision 0725).
    fn guest(&mut self, by_key: &HashMap<u32, &Document>, at: i64, grammar_name: &str, role: &str, text: Option<String>, cache: Option<&ContentStore>) -> Result<Option<Document>, String> {
        let asked = GuestDoc { at, grammar: grammar_name.to_owned(), role: role.to_owned(), text: text.clone() };
        let made = self.host_guest(by_key, at, grammar_name, role, text, cache)?;
        if let Some(doc) = made.as_ref().filter(|_| self.records) {
            record(i64::from(doc.key), &doc.path, asked);
        }
        Ok(made)
    }

    /// The guest at host node `at`.
    fn host_guest(&mut self, by_key: &HashMap<u32, &Document>, at: i64, grammar_name: &str, role: &str, text: Option<String>, cache: Option<&ContentStore>) -> Result<Option<Document>, String> {
        let host_key = (at >> 32) as u32;
        let Some(host) = by_key.get(&host_key).copied() else { return Ok(None) };
        if let Some(via) = embedding(host, grammar_name) {
            return self.program(host, at, via, role, cache);
        }
        let Some((label, wrap)) = grammar(grammar_name) else { return Ok(None) };
        let Some((text, place)) = self.guest_text(host, at, text)? else { return Ok(None) };
        let place = annotation_place(grammar_name, place);
        let (text, place) = if wrap { wrapped(text, place) } else { (text, place) };
        let Some(((facts, root, digest), tape)) = parse(&host.path, label, wrap, text, cache)? else { return Ok(None) };
        // Shown to rules that do not name it: code in the run's language. An annotation (a type expression, Python's
        // in a Python run) is not code: the rules that read one reach it through `parsed`. Shown, a string the
        // demand asked for only because its rule's inputs hold it (every string, for `type_ctx`) was code to every
        // rule: `"--host"` was `--host`, a doubled minus (B002 on 157 argparse lines).
        let range = match (label == self.run, grammar_name == "annotation") {
            (true, false) => Range::Code,
            (true, true) => Range::Annotation,
            (false, _) => Range::Hidden,
        };
        let key = key(&[host.path.as_bytes(), &at.to_le_bytes(), grammar_name.as_bytes()], range, &mut self.taken);
        self.host_of.insert(i64::from(key), self.host_of.get(&i64::from(host_key)).copied().unwrap_or(i64::from(host_key)));
        let in_file = host.guest.as_ref().map_or_else(|| place.clone(), |h| h.in_file.then(place.clone()));
        Ok(Some(Document {
            key,
            path: host.path.clone(),
            core: format!("{}#guest:{grammar_name}:{at}", host.core),
            digest,
            facts,
            guest: Some(Arc::new(Guest { host: host_key, at, grammar: grammar_name.to_owned(), embedding: None, role: role.to_owned(), root, place, in_file, made: Made::Host })),
            module: host.module.clone(),
            tape,
        }))
    }

    /// A requested node's source or decoded string, at the host's location.
    fn guest_text(&mut self, host: &Document, at: i64, text: Option<String>) -> Result<Option<(String, Placement)>, String> {
        let ids = self.numbering(host)?;
        let Some(local) = ids.local((at & 0xffff_ffff) as u32) else { return Ok(None) };
        Ok(match text {
            Some(text) => ids.nodes.get(local as usize).map(|&(id, _)| (text, Placement::At([host.facts.start(id), host.facts.end(id)]))),
            None => host_text(host, &ids.nodes, local),
        })
    }

    /// The program host file `host` embeds through `via` (decision 0222): the embedder main registered for it
    /// (`embed::Embedder`; a Vue component's view, `vue::view`) writes its text and its segments from the host's
    /// tape, read in place, and the text is parsed in the dialect the embedder chose (a `<script lang="ts">`'s
    /// TypeScript). A program no embedder builds from the tape (Blade's compiled view, which the template's parse
    /// compiles from Forte's tree) is the one the host's parse derived, read off its own tape: PHP's statements, which
    /// parsed again as a file are inline HTML. The guest's grammar is that dialect's label, as `guest` names what a
    /// document is parsed as, and its `parsed` and `sub_tape` rows name the embedding too, as a rule asks for it
    /// (`parsed(r, "compiled-view", p)`); its nodes are placed through the segments (`Placement::Segments`). `None`
    /// where the host embeds no program (no script, `lang="coffee"`).
    fn program(&mut self, host: &Document, at: i64, via: crate::code_rule_dsl::language::Via, role: &str, cache: Option<&ContentStore>) -> Result<Option<Document>, String> {
        let host_key = (at >> 32) as u32;
        let Some(dialect) = crate::code_rule_dsl::language::from_tape_tag(core::facts_tag(&host.facts)) else { return Ok(None) };
        let Some((label, place, Some(((facts, root, digest), tape)))) = embedded(host, dialect, via, cache)? else { return Ok(None) };
        let range = if label == self.run { Range::Code } else { Range::Hidden };
        let key = key(&[host.path.as_bytes(), &at.to_le_bytes(), via.id().as_bytes()], range, &mut self.taken);
        self.host_of.insert(i64::from(key), self.host_of.get(&i64::from(host_key)).copied().unwrap_or(i64::from(host_key)));
        let in_file = host.guest.as_ref().map_or_else(|| place.clone(), |h| h.in_file.then(place.clone()));
        Ok(Some(Document {
            key,
            path: host.path.clone(),
            core: format!("{}#guest:{}:{at}", host.core, via.id()),
            digest,
            facts,
            guest: Some(Arc::new(Guest { host: host_key, at, grammar: label.to_owned(), embedding: Some(via.id()), role: role.to_owned(), root, place, in_file, made: Made::Host })),
            module: host.module.clone(),
            tape,
        }))
    }

    /// A value document (decision 0058 §4): `text` parsed as `grammar_name`, with no host, in the hidden documents,
    /// asked for by document `asker`. Its places are its own text's. It is its askers' files' (O96): `memo` keeps its
    /// rows with each, and its path is the first's.
    fn value(&mut self, by_key: &HashMap<u32, &Document>, asker: i64, grammar_name: &str, text: String, made: Made, cache: Option<&ContentStore>) -> Result<Option<Document>, String> {
        let Some((label, wrap)) = grammar(grammar_name) else { return Ok(None) };
        let (identity, known_as) = match &made {
            Made::Splice { node, with, .. } => (format!("splice:{node}:{with}"), String::new()),
            _ => (format!("parse:{text}"), grammar_name.to_owned()),
        };
        let files = self.files_of(asker);
        let path = files.first().and_then(|f| u32::try_from(*f).ok()).and_then(|f| by_key.get(&f)).map_or_else(String::new, |d| d.path.clone());
        let path = path.as_str();
        let (text, _) = if wrap { wrapped(text, Placement::At([0, 0])) } else { (text, Placement::At([0, 0])) };
        let Some(((facts, root, digest), tape)) = parse(path, label, wrap, text, cache)? else { return Ok(None) };
        let key = key(&[b"value", grammar_name.as_bytes(), identity.as_bytes()], Range::Hidden, &mut self.taken);
        self.values.insert((known_as, identity), i64::from(key));
        self.files.insert(i64::from(key), files);
        Ok(Some(Document {
            key,
            path: path.to_owned(),
            core: format!("#value:{grammar_name}:{key}"),
            digest,
            facts,
            guest: Some(Arc::new(Guest { host: 0, at: 0, grammar: grammar_name.to_owned(), embedding: None, role: "value".to_owned(), root, place: Placement::At([0, 0]), in_file: Placement::At([0, 0]), made })),
            // A value is no module's: its text is a rule's, not a file's.
            module: None,
            tape,
        }))
    }

    /// `@splice(_, node, with)`: the grammar, text, tape and path of node's document with node's text replaced by
    /// the text of a document whose tape is `with`; `None` when either is not in the chunk.
    fn splice(&mut self, by_key: &HashMap<u32, &Document>, docs: &[Document], node: i64, with: &str) -> Result<Option<(String, String, String, String)>, String> {
        let Some(d) = by_key.get(&((node >> 32) as u32)).copied() else { return Ok(None) };
        let Some(w) = docs.iter().find(|x| syntax::tape_hex(&x.digest) == with) else { return Ok(None) };
        let ids = self.numbering(d)?;
        let Some((_, id, _)) = ids.at((node & 0xffff_ffff) as u32) else { return Ok(None) };
        let base = syntax::unparsed(d);
        // The unparsed text's offset in the document's text (a wrapped fragment's root starts past the `(`).
        let off = match d.guest.as_deref() {
            Some(g) if g.root != 0 => d.facts.start(g.root) as usize,
            _ => 0,
        };
        let (a, b) = (d.facts.start(id) as usize, d.facts.end(id) as usize);
        let (Some(a), Some(b)) = (a.checked_sub(off), b.checked_sub(off)) else { return Ok(None) };
        if b > base.len() || !base.is_char_boundary(a) || !base.is_char_boundary(b) {
            return Ok(None);
        }
        let text = format!("{}{}{}", &base[..a], syntax::unparsed(w), &base[b..]);
        let grammar = match d.guest.as_deref() {
            Some(g) => g.grammar.clone(),
            None => {
                let tag = core::facts_tag(&d.facts);
                let Some(label) = crate::code_rule_dsl::language::from_tape_tag(tag).and_then(crate::code_rule_dsl::language::label) else { return Ok(None) };
                label.to_owned()
            }
        };
        Ok(Some((grammar, text, syntax::tape_hex(&d.digest), d.path.clone())))
    }

    fn numbering(&mut self, host: &Document) -> Result<&syntax::Numbering, String> {
        if !self.numbering.contains_key(&host.key) {
            let ids = syntax::numbering(host, self.shape).map_err(|e| e.to_string())?;
            self.numbering.insert(host.key, ids);
        }
        Ok(&self.numbering[&host.key])
    }
}

/// The last guest of `chain` (decision 0725) made again as the run made it: each guest of the chain in turn, over its
/// file's document `host` (its tree as the run read it, under the key the run gave it) or the guest before, under the
/// key the run gave it. A reader of the run's outputs places the guest's nodes in its file by it: its tree, numbered
/// as the run numbered it in `shape`, and where its bytes stand (`Guest::in_file`). `None` where one is not made.
pub fn remake(host: Document, chain: &[(i64, GuestDoc)], shape: syntax::Shape) -> Result<Option<Document>, String> {
    let mut made = Guests { records: false, ..Guests::new("", shape) };
    let mut docs = vec![host];
    for (key, guest) in chain {
        let request = Request::Guest { at: guest.at, grammar: guest.grammar.clone(), role: guest.role.clone(), text: guest.text.clone() };
        let Some(mut doc) = made.make(vec![request], &docs, None)?.pop() else { return Ok(None) };
        doc.key = u32::try_from(*key).map_err(|e| e.to_string())?;
        docs.push(doc);
    }
    Ok(docs.pop().filter(|_| !chain.is_empty()))
}

/// What a guest document was made from (decision 0055), as a rule asked for it: the host node `at` (`host << 32 |
/// local`; the host a file of the run or another guest), the grammar asked for (a dialect's label, a fragment's or an
/// embedding's name), the role, and the text given where it is a value's (`embed_value`). Made again from these over
/// its host's tree (`remake`), it is the document the run made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuestDoc {
    pub at: i64,
    pub grammar: String,
    pub role: String,
    pub text: Option<String>,
}

/// The guests made, each by its key, with its file's path and what it was made from; `None` for a key two guests
/// took (`key` gives a chunk's guests distinct keys, not two chunks').
type Recorded = std::sync::Arc<std::sync::Mutex<HashMap<i64, Option<(String, GuestDoc)>>>>;

thread_local! {
    /// The guests the runs on this thread and their jobs make, where a `Recording` lives (carried to the jobs).
    static RECORDED: std::cell::RefCell<Option<Recorded>> = const { std::cell::RefCell::new(None) };
}

/// The run context's recording, for a job on another thread (`run_state`).
pub(in crate::code_rule_dsl) fn carried(c: &mut crate::code_rule_dsl::logic::run_state::Capture) {
    c.cloned(&["RECORDED"], &RECORDED);
}

/// Guest `key`, of the file at `path`, made from `asked`: recorded where a `Recording` lives.
fn record(key: i64, path: &str, asked: GuestDoc) {
    RECORDED.with(|recorded| {
        let Some(made) = recorded.borrow().clone() else { return };
        let mut made = made.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let entry = Some((path.to_owned(), asked));
        made.entry(key).and_modify(|kept| if *kept != entry { *kept = None }).or_insert(entry);
    });
}

/// While it lives, the guests the runs on this thread make (and their jobs, which carry it) are recorded (decision
/// 0725): a reader of their outputs, where a node names a guest document, finds its file and what made it
/// (`chain`), and places the node in the file (`remake`). Entered within another, the inner one records alone until
/// it ends.
#[must_use = "the guests are recorded only while it lives"]
pub struct Recording {
    made: Recorded,
    outer: Option<Recorded>,
}

impl Recording {
    pub fn start() -> Recording {
        let made = Recorded::default();
        let outer = RECORDED.with(|recorded| recorded.borrow_mut().replace(std::sync::Arc::clone(&made)));
        Recording { made, outer }
    }

    /// Guest document `key`'s file and the guests from it to `key`, outermost first, each with its key and what made
    /// it; `None` where a guest of the chain was not recorded, or two guests took its key.
    pub fn chain(&self, key: i64) -> Option<(String, Vec<(i64, GuestDoc)>)> {
        let made = self.made.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let (path, guest) = made.get(&key)?.clone()?;
        let mut chain = vec![(key, guest)];
        // A guest inside a guest (a string in a parsed annotation): its host is a guest made before it.
        while let Some(host) = made.get(&(chain[0].1.at >> 32)) {
            let (_, guest) = host.clone()?;
            chain.insert(0, (chain[0].1.at >> 32, guest));
        }
        Some((path, chain))
    }
}

impl Drop for Recording {
    fn drop(&mut self) {
        RECORDED.with(|recorded| *recorded.borrow_mut() = self.outer.take());
    }
}

/// Where a guest in `grammar` stands: an `annotation` whose text is no plain copy of its string (escaped, or a
/// concatenation) stands at the whole string, every node of it, as Ruff places such a type string's nodes; any other
/// as its text was placed.
fn annotation_place(grammar: &str, place: Placement) -> Placement {
    match place {
        Placement::Mapped { within, .. } if grammar == "annotation" => Placement::At(within),
        place => place,
    }
}

/// A text in its wrapper `( … )`, and its placement one byte on. The `)` follows a line break, so a comment ending
/// the text is closed by it and does not swallow the `)`.
fn wrapped(text: String, place: Placement) -> (String, Placement) {
    let place = match place {
        Placement::Copied { delta, within } => Placement::Copied { delta: delta - 1, within },
        Placement::Mapped { pieces, within } => Placement::Mapped { pieces: pieces.iter().map(|p| syntax::normalized::Piece { d: p.d + 1, ..*p }).collect(), within },
        at => at,
    };
    (format!("({text}\n)"), place)
}

/// A guest's or value's tree: its facts, its root (a wrapped expression's), and the facts' digest.
type Parsed = (Arc<core::Facts>, u32, [u8; 32]);

/// `text` parsed as `label` through the tape cache, its root (a wrapped expression's) and its facts' digest; `None`
/// when the parser gives no facts. Kept for the process by grammar and text: a pack's guests repeat their texts (one
/// annotation string in many files, the same guests in every chunk and round), and the facts are a function of the
/// two alone, so each distinct text is looked up in the store, restored and digested once.
fn parse(path: &str, label: &str, wrap: bool, text: String, cache: Option<&ContentStore>) -> Result<Option<(Parsed, Tape)>, String> {
    use std::sync::{LazyLock, Mutex};
    /// The estimated bytes the kept parses held as each was kept (`held`) before the memo starts again.
    const KEPT_BYTES: usize = 8 << 20;
    static KEPT: LazyLock<Mutex<Kept>> = LazyLock::new(Default::default);
    let key = (label.to_owned(), wrap, text);
    if let Some(hit) = KEPT.lock().expect("the parsed guests").parsed.get(&key) {
        crate::code_rule_dsl::prof::count("guests.parse_kept", 1);
        return Ok(hit.clone());
    }
    // Keep the tape with every parsed document, as with an embedded program. Structural facts alone cannot answer
    // W's value requests for literals inside a string annotation or an explicit @parse result.
    let parsed = taped(path, label, key.2.clone(), cache)?.map(|((facts, _, digest), tape)| {
        let root = if wrap { wrapped_root(&facts, label) } else { 0 };
        ((facts, root, digest), tape)
    });
    KEPT.lock().expect("the parsed guests").keep(key, &parsed, KEPT_BYTES);
    Ok(parsed)
}

/// What `parse` keeps by grammar, wrapper and text.
type KeptKey = (String, bool, String);

/// The parses `parse` keeps, and the sum of their estimates (`held`) as each was kept.
#[derive(Default)]
struct Kept {
    bytes: usize,
    parsed: HashMap<KeptKey, Option<(Parsed, Tape)>>,
}

impl Kept {
    /// Keeps `parsed` under `key` while the estimates kept stay within `budget`: one that would take them past it
    /// starts the memo again, and one whose estimate alone passes it is not kept. A key kept already (by a parse of
    /// the same text on another thread) is not counted twice. The budget bounds the estimates, not what the process
    /// holds: `held` leaves out the map's and the `Arc`s' own overhead and what a tape allocates once kept.
    fn keep(&mut self, key: KeptKey, parsed: &Option<(Parsed, Tape)>, budget: usize) {
        if self.parsed.contains_key(&key) {
            return;
        }
        let bytes = held(&key, parsed);
        if bytes > budget {
            return;
        }
        if self.bytes + bytes > budget {
            *self = Self::default();
        }
        self.bytes += bytes;
        self.parsed.insert(key, parsed.clone());
    }
}

/// An estimate of the bytes a parse holds as it is kept: its key, its source, its line table and its tape (the image
/// and what its reads have kept so far). The facts and the matchers' document share their source and tape where
/// they were built together (`taped`); one they do not share is counted for each. Not counted: the map's entry and
/// the `Arc`s' headers, and what a tape allocates later (a parent column, a laid-out 16z tape, a point table).
fn held(key: &KeptKey, parsed: &Option<(Parsed, Tape)>) -> usize {
    let keyed = std::mem::size_of::<KeptKey>() + key.0.capacity() + key.2.capacity();
    let Some(((facts, _, _), tape)) = parsed else { return keyed };
    let doc = tape.as_ref().map(|(doc, _)| doc);
    let source = facts.source.capacity() + doc.filter(|d| !Arc::ptr_eq(&d.source, &facts.source)).map_or(0, |d| d.source.capacity());
    let lines = 2 * facts.lines.starts().len() * std::mem::size_of::<usize>();
    let own = facts.tape.as_deref().map_or(0, |t| t.bytes());
    let docs = doc.filter(|d| facts.tape.as_ref().is_none_or(|t| !Arc::ptr_eq(t, d.doc_tape()))).map_or(0, |d| d.doc_tape().bytes());
    keyed + source + lines + own + docs
}

/// The program `host` (of `dialect`) embeds through `via` (`Guests::program`): its dialect's label, its placement,
/// and its parse. The embedder writes it from the host's tape, read in place (whichever parser wrote it, the same
/// tape); a program no embedder builds (Blade's compiled view) is the one the host's parse derived. `None` where the
/// host embeds none.
fn embedded(host: &Document, dialect: crate::code_rule_dsl::language::GrammarDialect, via: crate::code_rule_dsl::language::Via, cache: Option<&ContentStore>) -> Result<Option<(&'static str, Placement, Option<(Parsed, Tape)>)>, String> {
    use crate::code_rule_dsl::{embed, language, tape};
    let source = host.facts.source.as_str();
    let Ok(grammar) = tape::Grammar::new(dialect) else { return Ok(None) };
    let Some(Ok(image)) = tape::TapeImage::parse(&grammar, source, &|| false) else { return Ok(None) };
    let built = embed::host::Host::new(&image.primary, &grammar).root().and_then(|root| embed::embedder(via).build(root, source, &|| false));
    match built {
        Some(program) => {
            let Some(label) = language::label(program.dialect) else { return Ok(None) };
            Ok(Some((label, Placement::Segments(Arc::new(program.segments)), taped(&host.path, label, program.text, cache)?)))
        }
        None => {
            let Some(derived) = image.derived.into_iter().find(|d| d.via == via && d.parent == 0) else { return Ok(None) };
            let Some(label) = language::label(derived.dialect()) else { return Ok(None) };
            Ok(Some((label, Placement::Segments(Arc::clone(derived.segments())), Some(derived_taped(&host.path, label, derived)?))))
        }
    }
}

/// An embedded program's text parsed as `label`, with its tape kept beside the facts (decision 0222): the rules over
/// a view read W's values (`value`, a key's text) as over a file, and a value is read off the document's tape. Not
/// memoised: a host embeds one program, and a file's tape is the store's.
fn taped(path: &str, label: &str, text: String, cache: Option<&ContentStore>) -> Result<Option<(Parsed, Tape)>, String> {
    let file = crate::code_rule_dsl::facts::core::Source { language: label.to_owned(), source: Arc::new(text) };
    let built = match cache.map(|cache| core::build_in_wave_with_tape(&file, cache, None, None, false, true)) {
        Some(Ok(built)) => Ok(built),
        Some(Err(_)) => {
            crate::code_rule_dsl::prof::count("guests.cache_failed", 1);
            core::build_with_tape(&file, true)
        }
        None => core::build_with_tape(&file, true),
    }
    .map_err(|e| format!("{path}: {e}"))?;
    let (Built::Facts(facts), tape) = built else { return Ok(None) };
    let digest = core::digest(&facts);
    let tape = tape.map(|doc| (doc, Arc::new(file) as Arc<dyn crate::code_rule_dsl::facts::core::SourceFile>));
    Ok(Some(((Arc::new(facts), 0, digest), tape)))
}

/// A program the host's parse derived (`tape::DerivedImage`), read off its own tape as `taped` reads a parsed one: its
/// text is not parsed again, which in its dialect's file grammar may read as something else (a Blade view's PHP
/// statements, with no `<?php`, as inline HTML).
fn derived_taped(path: &str, label: &str, derived: crate::code_rule_dsl::tape::DerivedImage) -> Result<(Parsed, Tape), String> {
    use crate::code_rule_dsl::{lines::{LineTable, Terminators}, tape::{FileImage, Grammar, TapeDoc}};
    let dialect = derived.dialect();
    let grammar = Grammar::embedded(dialect).map_err(|e| format!("{path}: {e}"))?;
    let lines = Arc::new(LineTable::new(&derived.text, Terminators::of(dialect)));
    let image = FileImage { primary: derived.tape, derived: Vec::new() };
    let doc = TapeDoc::restore_with_lines(Arc::clone(&derived.text), grammar, &image, Arc::clone(&lines), &|| false).map_err(|e| format!("{path}: {e}"))?;
    let facts = core::from_tape(&doc, lines).map_err(|e| format!("{path}: {e}"))?;
    let digest = core::digest(&facts);
    let file = core::Source { language: label.to_owned(), source: derived.text };
    Ok(((Arc::new(facts), 0, digest), Some((doc, Arc::new(file) as Arc<dyn core::SourceFile>))))
}

/// A document's tape in its file's context (`Document::tape`).
type Tape = Option<(crate::code_rule_dsl::tape::TapeDoc, Arc<dyn crate::code_rule_dsl::facts::core::SourceFile>)>;

/// The root of a wrapped expression `( e )`: `e`, the one named child of the parenthesized expression the module's
/// one statement is, when the text parses so; else the module's first named child (a partial tree's).
fn wrapped_root(f: &core::Facts, label: &str) -> u32 {
    let Some(dialect) = crate::code_rule_dsl::language::dialect_by_label(label) else { return 0 };
    let kinds = dialect.kinds();
    let name = |id: u32| kinds.kind_name(core::kind_code(f.kind(id))).unwrap_or("");
    let named = |id: u32| -> Vec<u32> { f.children(id).iter().copied().filter(|&c| f.named(c) && !name(c).contains("comment")).collect() };
    let first = named(0).first().copied().unwrap_or(0);
    let path = (|| {
        let [statement] = named(0)[..] else { return None };
        let [paren] = named(statement)[..] else { return None };
        if name(paren) != "parenthesized_expression" {
            return None;
        }
        let [e] = named(paren)[..] else { return None };
        Some(e)
    })();
    path.unwrap_or(first)
}

/// The parse memo's contract on a real parse, for the engine's test (where the languages are registered): `Kept`
/// counts what a parse holds, its tree and tape too, not its text alone. Under a budget its key and its source fit
/// but its tree and tape do not, the parse is not kept, and the parse given back still reads its literal and its
/// tape; under one it fits, it is kept, and the kept parse reads the same.
#[cfg(any(test, feature = "test-hooks"))]
pub fn test_kept_parse_budget() {
    /// What a reader of a parse sees: its string literals, its root, its tape's source, and whether its tape reads
    /// clean.
    fn reads(parsed: Option<&(Parsed, Tape)>) -> (Vec<String>, u32, String, bool) {
        let Some(((facts, root, _), Some((doc, _)))) = parsed else { panic!("a parse with its tape") };
        let strings = (0..facts.len() as u32).filter(|&id| syntax::kind_name(facts, id) == "string").map(|id| facts.text(id).to_owned()).collect();
        (strings, *root, doc.source.to_string(), doc.syntax_error_ranges().is_empty())
    }
    let text = "x = 'kept'\n";
    let key = || ("python".to_owned(), false, text.to_owned());
    let want = (vec!["'kept'".to_owned()], 0, text.to_owned(), true);
    let parsed = taped("a.py", "python", text.to_owned(), None).expect("a parse");
    // Room for the key and the source the parse holds, none for its tree and tape.
    let text_only = std::mem::size_of::<KeptKey>() + "python".len() + 2 * text.len();
    let mut kept = Kept::default();
    kept.keep(key(), &parsed, text_only);
    assert!(!kept.parsed.contains_key(&key()), "a parse larger than its budget is not kept");
    assert_eq!(reads(parsed.as_ref()), want);
    kept.keep(key(), &parsed, 1 << 20);
    assert_eq!(reads(kept.parsed.get(&key()).and_then(Option::as_ref)), want);
}
