//! T's base relations served from a batch of core facts (decision 0008; 05 Phase 7 row 3): the
//! relations Typing-support's exporter (`spikes/datalog-engines/exporter/src/main.rs`) wrote as
//! rows, here read off `facts::core` columns when a statement filters them.
//!
//! The rows are T's: over each document's named nodes other than comments, in preorder,
//!
//! ```text
//! doc(d, path, module)   pkg(d, p)   unpackaged(d)   tape_error(d)   node(d, n, kind, start, end_)
//! child(p, c, idx)       field(p, f, c)        tape(n, par, size, depth)
//! text(n, s)             intval(n, v)          op(n, s)
//! ```
//!
//! with `idx` a child's index among those nodes, `par` -1 at the root and `size` the descendants
//! among them. Every value is an integer: a node is `d << 32 | its granule's slot and its index there`
//! (`granules`; under `RERAIL_NODE_IDS=preorder`, `d << 32 | its preorder index`, where a subtree is the ids
//! `n + 1 ..= n + size`), so a document is an interval of ids; `d` is the caller's key for the
//! document (its path atom in the push path); `kind` is the kind atom (`core::kind_atom`), `f` the
//! field atom (`tag << 16 | field code`), and paths, modules, packages, identifier text and
//! operators are name atoms (C12), interned when the batch is built.
//!
//! `node`, `child`, `field` and `tape` are views over the core columns (no node rows, design topic
//! 2); `doc`, `pkg`, `text`, `intval` and `op` are small and kept as [`Relation`]s.
//!
//! That is T's projection ([`Shape::T`]), which T's programs and the programs that declare the base relations
//! themselves read. A program that includes `core.rerail` reads `core.rerail`'s ([`Shape::Core`], decision 0046, `core_rr`):
//! comments are nodes, `text` is every node's, `op` every anonymous token's, and the source-text, token and literal
//! relations are made. T's `op` is `op_t` in both.

use crate::code_rule_dsl::logic::profile::CarriedExt;
use rerail_tape_format::f16::ZCache;
use crate::code_rule_dsl::facts::core::FactsIn;
use rerail_blocks::vector::Vector;
use super::{Modules, Relation, Source};
use crate::code_rule_dsl::facts::Graph;
use crate::code_rule_dsl::facts::core::{Facts, NONE, TEXT, kind_atom, kind_code};
use crate::code_rule_dsl::language::{KindCatalog, from_tape_tag};
use crate::content_store::{FactStore, StoreError, StoreResult};
use rusqlite::Connection;
use crate::code_rule_dsl::logic::front::ast::Value;
use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, OnceLock};
use cells::{Block, Cells};

pub mod within;
pub mod places;
pub mod tape_rows;
pub mod values;

/// The language's `within(n, a)`, `n` strictly below `a` (`within::Within`, tree mode).
pub const WITHIN: &str = "within";
/// `span_within(inner, outer)`, `outer`'s span holding `inner`'s (`within::Within`, span mode).
pub const SPAN_WITHIN: &str = "span_within";
pub mod core_rr;
pub mod stored_spike;
pub mod normalized;
// cratify: `python_syntax` is rerail-lang-python's (it mounts it)
// cratify: `python_demand` is rerail-lang-python's (it mounts it)
// cratify: `candidates` is rerail-lang-python's (it mounts it)
// cratify: `python_parts` is rerail-lang-python's (it mounts it)
use core_rr::Family;
pub mod guests;
pub mod matcher_roots;
pub mod granules;
pub mod paths;
mod units;
pub mod ranks;
pub mod tokens;
/// A batch's documents and rows, each made when first read (decision 0494).
pub mod made;
mod cells;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub mod device_chunk;
pub mod view_docs;
pub mod forms;
/// Cone executors (decision 0766): a cone's exits made by Rust, read as forms.
pub mod cones;
use guests::GuestRows;

/// Which projection of the tree a batch serves.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Shape {
    /// T's: named nodes without comments, `text` of identifiers, `op` of operator fields.
    #[default]
    T,
    /// `core.rerail`'s (decision 0046).
    Core,
}

/// The projection a run binds: its shape, and the relations its program reads (`None`: all). A relation no rule
/// reads is not made where making it costs (`text` of every node, the tokens); one the program derives is not bound
/// (`derived`).
#[derive(Clone, Debug, Default)]
pub struct Projection {
    pub shape: Shape,
    pub reads: Option<BTreeSet<String>>,
    /// The regexes the program runs over `source` or `src_line` spans (`Field::RxSpans`): their matches'
    /// groups are spans, rows of `rx_span`.
    pub rx_spans: Vec<(crate::code_rule_dsl::logic::front::ast::SpanIn, String)>,
    /// The AST patterns the program matches (`Field::AstPatterns`): rows of `ast_match`.
    pub ast_patterns: Vec<String>,
    /// Source/line spans whose complete text a rule reads, traced through copied relation columns.
    /// None is the unprojected test/export interface; AST subtree text keeps its independent bound.
    pub text_spans: Option<BTreeSet<crate::code_rule_dsl::logic::front::ast::SpanIn>>,
    /// Whether a rule reads a token's text (`first_token(n, t), text(t, "(")`: a span of `first_token`, `last_token`,
    /// `token_before` or `token_after`; `span_text_demand`). A token that is no node has text only where one does.
    pub token_text: bool,
    /// The kinds whose subtrees hold every node the program reads (`node_anchors`): a file's projection is its root
    /// and those subtrees (`Projected::narrowed`). `None` is every node.
    pub node_anchors: Option<BTreeSet<String>>,
    /// The node kinds whose text a rule reads (`logic::plan::text_demand::text_kind_demand`): their nodes' `text` is made at any length. Any
    /// other node's is made up to `core_rr::TEXT_INLINE` bytes, unless it is token-like, or `long_text_any`: some rule
    /// reads the text of a node of any kind.
    pub long_text: BTreeSet<String>,
    pub long_text_any: bool,
    /// The nodes whose `text` a rule reads (`TextDemand::read`): those of these kinds, or in these fields of their
    /// parent. `None` is every node.
    pub text_nodes: Option<TextNodes>,
    /// The grammars whose guests keep their partial tree when they do not parse (`.on guest_error partial`,
    /// decision 0055 §6); `"*"` is every grammar. Any other broken guest is withheld.
    pub partial: BTreeSet<String>,
    /// In T's shape, `syntax_error` is core.rerail's `syntax_error(d, l, msg)`, CPython's verdict, not T's
    /// `syntax_error(d)`: the program declares that one (a program of core.rerail's base relations, not T's).
    pub verdict: bool,
    /// The relations the program's rules derive: the batch binds none of them, made or viewed (T's programs derive
    /// `docof` from `node`, `rr::lower::projections`; a program may name an output as a base relation is named). A
    /// bound table of that name would be the planner's to drop.
    pub derived: BTreeSet<String>,
    /// `rx_spans` compiled, once for the run's projection, not again for every batch it binds.
    pub compiled_rx: CompiledSpans,
}

/// A projection's `rx_span` patterns compiled: each one's regex and, over a document's source or lines, its block
/// program (`span_prefilter`). Made on the first batch and shared by the projection's clones; kept with the patterns it
/// was made from, so a clone whose patterns differ compiles its own. A run's library loads bind a batch a window of
/// files, and each compiled every pattern again: 3% of a cold batch's main thread.
#[derive(Clone, Default)]
pub struct CompiledSpans(Arc<std::sync::OnceLock<(Vec<(crate::code_rule_dsl::logic::front::ast::SpanIn, String)>, Vec<CompiledSpan>)>>);

/// One `rx_span` pattern, compiled: its regex and its block program, if it has one.
type CompiledSpan = (regex::Regex, Option<Arc<dyn crate::code_rule_dsl::facts::span_prefilter::SpanEnds>>);

impl std::fmt::Debug for CompiledSpans {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "CompiledSpans({})", self.0.get().map_or(0, |(_, c)| c.len()))
    }
}

impl CompiledSpans {
    /// `patterns` compiled: the kept ones when they were made from these, else compiled now (and kept if none were).
    fn of(&self, patterns: &[(crate::code_rule_dsl::logic::front::ast::SpanIn, String)]) -> StoreResult<Vec<CompiledSpan>> {
        if let Some((from, compiled)) = self.0.get()
            && from.as_slice() == patterns
        {
            return Ok(compiled.clone());
        }
        let compiled = compile_spans(patterns)?;
        let _ = self.0.set((patterns.to_vec(), compiled.clone()));
        Ok(compiled)
    }
}

/// Compiles `rx_span`'s patterns, each on the pool's threads, a class of every character first written as any
/// character (`unfolded`). Over a document's source or its lines, each with its block program (decision 0081 §3): the
/// bytes a match can end after, chunk at a time, so the regex runs only where one can.
fn compile_spans(patterns: &[(crate::code_rule_dsl::logic::front::ast::SpanIn, String)]) -> StoreResult<Vec<CompiledSpan>> {
    use crate::code_rule_dsl::logic::front::ast::SpanIn;
    use rayon::prelude::*;
    let on = std::env::var("RERAIL_SPAN_PREFILTER").map_or(true, |v| v != "off");
    crate::code_rule_dsl::logic::profile::on_cores(|| {
        patterns
            .par_iter().carried()
            .map(|(within, re)| {
                let compiled = crate::code_rule_dsl::facts::span_prefilter::unfolded(re);
                let prefilter = match within {
                    SpanIn::Source | SpanIn::Line if on => crate::code_rule_dsl::facts::span_prefilter::compile(&compiled, *within == SpanIn::Line),
                    _ => None,
                };
                regex::Regex::new(&compiled).map(|r| (r, prefilter)).map_err(|e| StoreError::Invalid(format!("rx_span: bad regex {re:?}: {e}")))
            })
            .collect()
    })
}

impl Projection {
    pub fn core() -> Self {
        Projection { shape: Shape::Core, reads: None, rx_spans: Vec::new(), ast_patterns: Vec::new(), text_spans: None, token_text: true, node_anchors: None, long_text: BTreeSet::new(), long_text_any: false, text_nodes: None, partial: BTreeSet::new(), verdict: false, derived: BTreeSet::new(), compiled_rx: CompiledSpans::default() }
    }
    fn wants(&self, rel: &str) -> bool {
        self.reads.as_ref().is_none_or(|r| r.contains(rel))
    }
    /// A digest of what the projection makes a base relation's rows of, beside the document: its shape, patterns,
    /// text bounds, narrowed nodes and guest policy. Not which relations it makes (`reads`, `derived`): a relation
    /// made has the same rows whichever others are. A memo entry's rows are a relation's under its identity only
    /// with this in it (decision 0225 §2): two programs with the same rules over different projections, a broken
    /// guest kept (`.on guest_error partial`) or withheld, read different rows of `parsed`.
    pub fn rows_digest(&self) -> [u8; 32] {
        use sha2::{Digest as _, Sha256};
        let mut h = Sha256::new();
        h.update(b"rerail.projection-rows/v1\0");
        h.update(format!("{:?}\0{:?}\0{:?}\0{:?}\0{}\0{:?}\0{:?}\0{}\0{:?}\0{:?}\0{}", self.shape, self.rx_spans, self.ast_patterns, self.text_spans, self.token_text, self.node_anchors, self.long_text, self.long_text_any, self.text_nodes, self.partial, self.verdict).as_bytes());
        h.finalize().into()
    }
    /// Whether a guest of `grammar` that does not parse keeps its partial tree.
    fn keeps_partial(&self, grammar: &str) -> bool {
        self.partial.contains("*") || self.partial.contains(grammar)
    }

    /// The projection of a program from what it reads of the program, found by its caller over its version
    /// (`logic::plan::text_demand::projection_of`).
    pub fn of_parts(parts: ProjectionParts, reads: BTreeSet<String>) -> Self {
        let ProjectionParts { spans, token_text, core_shape, partial, error_triple, derived, rx_spans, ast_patterns } = parts;
        crate::code_rule_dsl::logic::profile::decision("text of tokens", || if token_text { "made (a rule reads a token's text)".into() } else { "none (no rule reads a token's text)".into() });
        let shape = if core_shape { Shape::Core } else { Shape::T };
        let verdict = shape == Shape::T && error_triple;
        let mut reads: BTreeSet<String> = reads.into_iter().filter(|r| !derived.contains(r)).collect();
        // A typed read of a token is its node counterpart's relation (`places::typed`): made where either is read. A
        // match's and a line's are their own in core.rerail's shape (`Extra::match_reads`, `line_reads`, decision 0724
        // §3).
        let counterparts: Vec<String> = reads
            .iter()
            .filter_map(|r| crate::code_rule_dsl::facts::core::typed(r))
            .filter(|(ty, _)| !(shape == Shape::Core && matches!(ty, crate::code_rule_dsl::facts::core::PlaceType::Match | crate::code_rule_dsl::facts::core::PlaceType::Line)))
            .map(|(_, n)| n.to_owned())
            .collect();
        reads.extend(counterparts);
        // The program's spans and patterns, where it reads their rows: a match's id and a pattern's node are found
        // only in `rx_span`'s and `ast_match`'s. A stage cut from the program reads neither unless its rules do; given
        // the program's, every stage scanned the files for each span (the prefilter's 1.1 G each, the data layer's)
        // and matched each pattern over each document, the plp stage parsing every file again for it (no tape kept).
        let rx_spans = if reads.contains("rx_span") { rx_spans } else { Vec::new() };
        let ast_patterns = if reads.contains("ast_match") { ast_patterns } else { Vec::new() };
        Projection { shape, reads: Some(reads), rx_spans, ast_patterns, text_spans: Some(spans), token_text, node_anchors: None, long_text: BTreeSet::new(), long_text_any: false, text_nodes: None, partial, verdict, derived, compiled_rx: CompiledSpans::default() }
    }

    /// This projection, with `text` made at any length for the node kinds whose text the program's rules read
    /// (`demand`), and its phase's node anchors (`anchors`): found by its caller over its version
    /// (`logic::plan::text_demand::projection`).
    pub fn with_long_text_parts(mut self, demand: TextDemand, anchors: Result<BTreeSet<String>, String>) -> Self {
        let TextDemand { long, any, negated_any, read, wide } = demand;
        self.long_text = long;
        self.long_text_any = any.len() + negated_any > 0;
        crate::code_rule_dsl::logic::profile::decision("text past the inline bound", || {
            if self.long_text_any { format!("every node ({} rules read the text of a node of any kind)", any.len() + negated_any) } else { format!("{} kinds: {}", self.long_text.len(), self.long_text.iter().take(12).cloned().collect::<Vec<_>>().join(", ")) }
        });
        crate::code_rule_dsl::logic::profile::decision("nodes with text", || match &read {
            None => format!("every node ({} reads the text of a node it does not narrow)", wide.as_deref().unwrap_or("a rule")),
            Some(TextNodes { kinds, fields, parents, parent_fields, values, relations }) => {
                let some = |s: &BTreeSet<String>| s.iter().take(8).cloned().collect::<Vec<_>>().join(", ");
                let held = if relations.is_empty() { String::new() } else { format!(", and the nodes {} hold ({})", relations.len(), some(relations)) };
                format!("{} kinds ({}), the nodes in {} fields ({}), the children of {} kinds ({}) and of the nodes in {} fields ({}), and those whose text is one of {} constants ({}){held}", kinds.len(), some(kinds), fields.len(), some(fields), parents.len(), some(parents), parent_fields.len(), some(parent_fields), values.len(), some(values))
            }
        });
        if !std::env::var("RERAIL_TEXT_NODES").is_ok_and(|v| v == "all") {
            self.text_nodes = read;
        }
        crate::code_rule_dsl::logic::profile::decision("nodes projected", || match &anchors {
            Ok(kinds) => format!("the root and the subtrees of {} kinds: {}", kinds.len(), kinds.iter().cloned().collect::<Vec<_>>().join(", ")),
            Err(why) => format!("every node ({why})"),
        });
        self.node_anchors = anchors.ok();
        self
    }

    /// The columns the batch binds base relation `rel` with (`select::input_columns`'), but T's `syntax_error(d)`
    /// where the program declares that one and not core.rerail's verdict (`verdict`): the cross-file part binds a base
    /// relation with the chunks' columns, on the same connection.
    pub fn columns(&self, rel: &str) -> Option<&'static [&'static str]> {
        if rel == "syntax_error" && self.shape == Shape::T && !self.verdict {
            return Some(&["d"]);
        }
        crate::code_rule_dsl::facts::core::input_columns(rel)
    }

    fn wants_span_text(&self, within: crate::code_rule_dsl::logic::front::ast::SpanIn) -> bool {
        use crate::code_rule_dsl::logic::front::ast::SpanIn;
        (self.wants("text") || self.wants("line_text")) && self.text_spans.as_ref().map_or_else(
            || self.wants(match within { SpanIn::Source => "source", SpanIn::Line => "src_line", _ => "text" }),
            |spans| spans.contains(&within),
        )
    }
}

/// The nodes whose text a rule reads: those of `kinds`, those in a field of `fields` of their parent, the children of a
/// node of `parents`' kinds or in one of `parent_fields`, and those whose text is one of `values`: a rule that only compares the text of a node it
/// does not narrow with a constant (`text(v, "Literal")`) needs no other node's text, nor one that reads a child of a
/// node it narrows (`kind(n, "dotted_name"), child(n, c, 0), text(c, t)`) any but those children's. Other texts are
/// then not made, nor interned: every statement's, comment's and docstring's was half a file's atoms.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextNodes {
    pub kinds: BTreeSet<String>,
    pub fields: BTreeSet<String>,
    pub parents: BTreeSet<String>,
    pub parent_fields: BTreeSet<String>,
    pub values: BTreeSet<String>,
    /// The per-node relations whose nodes' text a rule reads (`comment(c, _), text(c, s)`: ERA001's and FIX00x's): of
    /// them only `comment`, whose nodes are those of a comment kind (`core_rr::is_comment`, which makes its rows).
    pub relations: BTreeSet<String>,
}

/// The per-node relations `TextNodes::relations` may name: each one's nodes are known by kind, as its rows are made.
pub const TEXT_NODE_RELATIONS: [&str; 1] = ["comment"];

impl TextNodes {
    /// Whether node `id` of `f` is one of these: of a kind read, in a field read, a child of a kind read or of a node in
    /// a field read, or with a text a rule compares it with.
    /// `id` is the node's tape node (`Projected::node`), which the caller's walk holds; `f` its facts.
    pub fn reads(&self, f: FactsIn<'_>, id: u32, dialect: &Dialect) -> bool {
        self.kinds.contains(dialect.name(f, id))
            || dialect.catalog.field_name(f.field(id)).is_some_and(|name| self.fields.contains(name))
            || !(self.parents.is_empty() && self.parent_fields.is_empty())
                && f.parent(id).is_some_and(|q| {
                    self.parents.contains(dialect.name(f, q))
                        || dialect.catalog.field_name(f.field(q)).is_some_and(|name| self.parent_fields.contains(name))
                })
            || !self.values.is_empty() && self.values.contains(f.text(id))
            || self.relations.contains("comment") && core_rr::is_comment(dialect.name(f, id))
    }
}

/// `TextNodes` resolved to one dialect's codes (`TextNodes::of_dialect`): whether each kind code and field code is
/// one read, so a walk's test of a node is table reads, not a search of the sets' names per node (its kind's, its
/// field's and its parent's, for every node of every document a phase reads the ops or text of).
pub struct NodesOf {
    tag: u8,
    kinds: Vec<bool>,
    fields: Vec<bool>,
    parents: Vec<bool>,
    parent_fields: Vec<bool>,
}

impl TextNodes {
    /// These nodes as `dialect`'s codes.
    pub fn of_dialect(&self, dialect: &Dialect) -> NodesOf {
        let kinds = |names: &BTreeSet<String>| (0..dialect.catalog.kind_count()).map(|k| names.contains(dialect.code_name(k as u16))).collect::<Vec<bool>>();
        let fields = |names: &BTreeSet<String>| (0..=dialect.catalog.field_count()).map(|k| dialect.catalog.field_name(k as u16).is_some_and(|n| names.contains(n))).collect::<Vec<bool>>();
        // A relation's nodes are of the kinds that make its rows: they join the kinds read.
        let comments = self.relations.contains("comment");
        let mut read = kinds(&self.kinds);
        for (k, r) in read.iter_mut().enumerate() {
            *r |= comments && core_rr::is_comment(dialect.code_name(k as u16));
        }
        NodesOf { tag: dialect.tag, kinds: read, fields: fields(&self.fields), parents: kinds(&self.parents), parent_fields: fields(&self.parent_fields) }
    }
}

impl NodesOf {
    /// Whether these are dialect `tag`'s.
    pub fn is_of(&self, tag: u8) -> bool {
        self.tag == tag
    }

    /// `nodes.reads(f, id, dialect)`, by the codes (a code past the tables, ERROR's, by its name).
    pub fn reads(&self, nodes: &TextNodes, f: FactsIn<'_>, id: u32, dialect: &Dialect) -> bool {
        self.reads_coded(nodes, f, id, dialect.code(f, id), dialect)
    }

    /// `reads`, of a node whose kind code (`Dialect::code`) the caller has read: a walk reads it once a node.
    pub(super) fn reads_coded(&self, nodes: &TextNodes, f: FactsIn<'_>, id: u32, code: u16, dialect: &Dialect) -> bool {
        let parent = || f.parent(id).map(|q| (dialect.code(f, q), f.field(q)));
        self.reads_known(nodes, dialect, code, f.field(id), parent, || f.text(id))
    }
    /// `reads_coded` of a node whose kind's code, field, parent's (`(code, field)`, `None` for the root) and text
    /// its reader has (the projection's walk, `core_rr::TextRows::has`), read only where an answer needs them.
    pub(super) fn reads_known<'t>(&self, nodes: &TextNodes, dialect: &Dialect, code: u16, field: u16, parent: impl FnOnce() -> Option<(u16, u16)>, text: impl FnOnce() -> &'t str) -> bool {
        let code_in = |set: &[bool], names: &BTreeSet<String>, code: u16| set.get(usize::from(code)).copied().unwrap_or_else(|| names.contains(dialect.code_name(code)));
        let field_in = |set: &[bool], names: &BTreeSet<String>, code: u16| set.get(usize::from(code)).copied().unwrap_or_else(|| dialect.catalog.field_name(code).is_some_and(|name| names.contains(name)));
        code_in(&self.kinds, &nodes.kinds, code)
            || field_in(&self.fields, &nodes.fields, field)
            || !(nodes.parents.is_empty() && nodes.parent_fields.is_empty())
                && parent().is_some_and(|(c, fd)| code_in(&self.parents, &nodes.parents, c) || field_in(&self.parent_fields, &nodes.parent_fields, fd))
            || !nodes.values.is_empty() && nodes.values.contains(text())
    }
}

/// What the rules read of `text` (`logic::plan::text_demand::text_kind_demand`).
#[derive(Debug, PartialEq)]
pub struct TextDemand {
    /// The kinds whose text is read at any length.
    pub long: BTreeSet<String>,
    /// The positive text atoms (rule, body position) of a node of any kind, no twin reading its long text.
    pub any: Vec<(usize, usize)>,
    /// The negated text atoms of a node of any kind that is not compared with a constant within the bound: no twin
    /// stands in for a negation, so every node's text is made at any length.
    pub negated_any: usize,
    /// The nodes whose text (within the bound) is read; `None` every node.
    pub read: Option<TextNodes>,
    /// Where `read` is every node: the first rule that reads the text of a node it does not narrow.
    pub wide: Option<String>,
}

/// What `Projection::of_parts` reads of a program: the spans whose text a rule reads and whether a token's, whether the
/// program declares every relation `core.rerail` does (core.rerail's shape), the grammars whose errors keep a partial tree,
/// whether `syntax_error` has three columns, the derived relations, and the regex spans and AST patterns.
pub struct ProjectionParts {
    pub spans: BTreeSet<crate::code_rule_dsl::logic::front::ast::SpanIn>,
    pub token_text: bool,
    pub core_shape: bool,
    pub partial: BTreeSet<String>,
    pub error_triple: bool,
    pub derived: BTreeSet<String>,
    pub rx_spans: Vec<(crate::code_rule_dsl::logic::front::ast::SpanIn, String)>,
    pub ast_patterns: Vec<String>,
}

/// `rr_long_text_node(n)`: the batch's nodes whose text is past `text`'s inline bound, with the batch that holds
/// their documents. A node's text or value (`@rr_node_text`, and decision 0174's answers `@rr_node_text_any` and
/// `@rr_node_value`) is read through the run's own binding of this relation (`functions::node_read`): the native
/// engine's `func` step and SQL's functions find it on the run's connection, so a text is read from the batch the run
/// reads, never from a process-wide or per-thread table of batches by document key.
pub struct LongTexts {
    nodes: Arc<dyn Source>,
    batch: Arc<Batch>,
    /// Its rows, counted on the tape (`statistics`).
    counted: std::sync::OnceLock<usize>,
}

/// `bytes`' characters: the bytes that begin one (`@text_len`).
fn chars(bytes: &[u8]) -> i64 {
    bytes.iter().filter(|&&c| (c as i8) >= -0x40).count() as i64
}

/// The spaces, tabs and form feeds `bytes` start with (`@indent`).
fn indent_of(bytes: &[u8]) -> i64 {
    bytes.iter().take_while(|&&c| matches!(c, b' ' | b'\t' | 0x0c)).count() as i64
}

impl LongTexts {
    fn new(nodes: Arc<dyn Source>, batch: &Arc<Batch>) -> Self {
        Self { nodes, batch: Arc::clone(batch), counted: std::sync::OnceLock::new() }
    }

    /// Whether its nodes' rows are made (a source not made by `MadeRows` always is).
    fn made(&self) -> bool {
        self.nodes.as_any().and_then(|a| a.downcast_ref::<made::MadeRows>()).is_none_or(made::MadeRows::is_done)
    }

    /// Its one column's statistics: the made rows' own (`estimate`: or their estimate), once made; before, counted on
    /// the tape (the nodes' sampled statistics make documents).
    fn tape_statistics(&self, estimate: bool) -> Option<Vec<(String, i64, i64, i64, i64)>> {
        let known = if estimate { self.nodes.estimated_statistics() } else { self.nodes.statistics() };
        if self.made() && let Some(known) = known {
            return Some(known);
        }
        let n = self.estimated_len() as i64;
        Some(self.nodes.columns().into_iter().map(|c| (c, n, n, n, n)).collect())
    }

    /// How many rows it has, counted on the tape as the batch's rows are made (each node of a document of a grammar
    /// whose text is past the inline bound), with no row made: its group's rows are made only where they are read.
    fn tape_len(&self) -> usize {
        *self.counted.get_or_init(|| {
            (0..self.batch.docs.len())
                .map(|i| {
                    let p = &self.batch.docs[i];
                    if p.tag() == TEXT || self.batch.dialects.get(p.tag()).is_none() {
                        return 0;
                    }
                    p.node_ids().filter(|&(_, id, _)| (p.f().end(id) - p.f().start(id)) as usize > core_rr::TEXT_INLINE).count()
                })
                .sum()
        })
    }

    /// Node `n`'s text when it is past `text`'s inline bound (`core_rr::TEXT_INLINE`); none for a shorter node
    /// (whose text `text` holds), a span, or a node of a document not in the batch. Only the nodes a rule binds are
    /// read and interned (decision 0108 §1).
    pub fn long_text(&self, n: i64) -> Option<String> {
        self.long_text_ref(n).map(str::to_owned)
    }

    /// `long_text`, lent from the tape.
    fn long_text_ref(&self, n: i64) -> Option<&str> {
        let (doc, low) = self.batch.cell_at(n, &mut 0)?;
        let p = &self.batch.docs[doc];
        let local = p.local_of(low)?;
        let core = p.ranks().select(Item::Node, local)?;
        let text = p.f().text(core);
        (text.len() > core_rr::TEXT_INLINE).then_some(text)
    }

    /// `f` of node, token or span `n`'s text's bytes where its source holds them, so no text is made or interned. A
    /// line (`src_line`'s span, `granules::line_of`) is its bytes in the document's lines (`LineTable::text_of`), the
    /// whole source (`source`'s) all of them; a comment no node is, its text (`text_any`). None for another span (a
    /// match's) or an id of no document of the batch.
    fn in_source<R>(&self, n: i64, f: impl FnOnce(&[u8]) -> R) -> Option<R> {
        let (doc, low) = self.batch.cell_at(n, &mut 0)?;
        if granules::comment_of(low).is_some() {
            return self.text_any(n).map(|t| f(t.as_bytes()));
        }
        let p = &self.batch.docs[doc];
        let source = p.facts.source.as_bytes();
        let [a, b] = match granules::line_of(low) {
            Some(0) => [0, source.len() as u32],
            Some(l) if (l as usize) <= p.f().lines.count() => p.f().lines.text_of(l as usize, source),
            Some(_) => return None,
            None => p.span(p.local_of(low)?),
        };
        source.get(a as usize..b as usize).map(f)
    }

    /// The length in characters of node, token or span `n`'s text (`@text_len`): strlen of its text, counted in its
    /// bytes where they lie (`in_source`: the bytes that begin a character).
    pub fn text_len(&self, n: i64) -> Option<i64> {
        self.in_source(n, chars)
    }

    /// How many spaces, tabs and form feeds node, token or span `n`'s text starts with (`@indent`), counted in its
    /// bytes where they lie (`in_source`): a line's whitespace before column k is `@indent(line) >= k`.
    pub fn indent(&self, n: i64) -> Option<i64> {
        self.in_source(n, indent_of)
    }

    /// `f` of line `n`'s bytes where its document's source holds them (`line_text_len`, `line_indent`): a line's id is
    /// its document's with its number as `Extra` makes it (`extra_span`, `granules::line_of`, as `in_source` and
    /// `text_any` read it), 0 the whole source (`source`'s), else its line in the document's lines
    /// (`LineTable::text_of`). None for no line's id, past its last line, or for a document not in the batch. Read as
    /// the located id's low word, a line's number was its granule's, past every line: no line had a length.
    fn in_line<R>(&self, n: i64, f: impl FnOnce(&[u8]) -> R) -> Option<R> {
        let (doc, low) = self.batch.cell_at(n, &mut 0)?;
        let l = granules::line_of(low)?;
        let p = &self.batch.docs[doc];
        let source = p.facts.source.as_bytes();
        let [a, b] = match l {
            0 => [0, source.len() as u32],
            l if (l as usize) <= p.f().lines.count() => p.f().lines.text_of(l as usize, source),
            _ => return None,
        };
        source.get(a as usize..b as usize).map(f)
    }

    /// Node `n`'s structural digest's 64 hex digits (`@tree_digest_hex`), read in its projection's hashes
    /// (`tape_rows::TreeDigest`), the text made only for the node asked; none for a node of a document not in the
    /// batch. The digest's 64-bit value, `@tree_digest`'s, is its first 16 digits (`core_rr::digest_value`).
    pub fn digest_hex(&self, n: i64) -> Option<String> {
        let (doc, low) = self.batch.cell_at(n, &mut 0)?;
                let p = &self.batch.docs[doc];
        let local = p.local_of(low).filter(|&l| l < p.len())?;
        let at = tape_rows::At { batch: &self.batch, doc };
        Some(core_rr::hex(&tape_rows::TreeDigest::hashes(&at)[local as usize]))
    }

    /// Node `n`'s exact source text at any length, a token's (its tape node's), a comment span's (a comment no node is: `Extra`'s `node_text`
    /// rows), or a `source` or `src_line` span's (its document's source, or line `l`'s text, as `Extra::document`
    /// makes their `text` rows: read off the source where it lies, decision 0353 row 7); none for a match's span or a
    /// node of a document not in the batch. It answers `node_text`'s requests (decision 0174): only the nodes a rule
    /// asks for are read and interned.
    pub fn text_any(&self, n: i64) -> Option<String> {
        self.text_any_ref(n).map(str::to_owned)
    }

    /// `text_any`, lent from the tape.
    fn text_any_ref(&self, n: i64) -> Option<&str> {
        let (doc, low) = self.batch.cell_at(n, &mut 0)?;
        let p = &self.batch.docs[doc];
        let f = p.f();
        if let Some(l) = granules::line_of(low) {
            let facts: &Facts = f.facts;
            let source = facts.source.as_str();
            let l = l as usize;
            if l == 0 {
                return Some(source);
            }
            let [a, b] = (l <= facts.lines.count()).then(|| facts.lines.text_of(l, source.as_bytes()))?;
            return source.get(a as usize..b as usize);
        }
        if let Some(k) = granules::comment_of(low) {
            // The k-th comment kind's node not inside another that no node is, as `Extra::nodes` numbers them.
            use crate::code_rule_dsl::language::is_comment_kind;
            let dialect = self.batch.dialects.get(p.tag())?;
            let mut j = 0;
            for (id, up) in f.with_parents(0, f.len() as u32) {
                if !f.named(id) || !is_comment_kind(dialect.name(f, id)) || up.is_some_and(|q| is_comment_kind(dialect.name(f, q))) {
                    continue;
                }
                if p.local_of_node(id) == NONE {
                    j += 1;
                    if j == k {
                        return Some(f.text(id));
                    }
                }
            }
            return None;
        }
        // A node's text, or a token's (a token is a position the tape stores, decision 0724 §3: `token_text` of a
        // token a rule binds is this read, `preparation::text`): its tape node's, read where it lies.
        let local = p.local_of(low)?;
        let x = match local.checked_sub(p.len()) {
            None => p.ranks().select(Item::Node, local)?,
            Some(k) => p.ranks().select(Item::Token, k)?,
        };
        Some(f.text(x))
    }

    /// `text_any`'s text as its value, read where it lies (no text made): the atom the document's memo of its tape
    /// terms holds for it, else the value `held` gives the text (the atom it has, or a value the reader gave it), else,
    /// with `make`, the atom made (as the `text` view's reads make it, `Projected::text_atom`). An atom found or made is
    /// kept in the memo. `None` for a comment's id, a node not in the batch, or a text with no value and none made.
    /// 7.6 M reads of an idc run took 282 ns each, a text made and then looked up among the atoms.
    pub fn text_atom_any(&self, n: i64, make: bool, held: &dyn Fn(&str) -> Option<i64>) -> Option<i64> {
        use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
        let (doc, low) = self.batch.cell_at(n, &mut 0)?;
        if granules::comment_of(low).is_some() {
            return None;
        }
        let p = &self.batch.docs[doc];
        // A node's tape position, or a token's (decision 0724 §3), as `text_any` reads its text.
        let local = p.local_of(low)?;
        let x = match local.checked_sub(p.len()) {
            None => p.ranks().select(Item::Node, local)?,
            Some(k) => p.ranks().select(Item::Token, k)?,
        };
        let f = p.f();
        let index = f.index();
        let memo = index.term(x).map(|term| &p.term_atoms.get_or_init(|| (0..index.terms()).map(|_| AtomicU32::new(u32::MAX)).collect())[term as usize]);
        if let Some(a) = memo.map(|m| m.load(Relaxed)).filter(|&a| a != u32::MAX) {
            return Some(i64::from(a));
        }
        let text = f.text(x);
        let v = match held(text) {
            Some(v) => v,
            None if make => self.batch.atoms.intern(text).ok().map(i64::from)?,
            None => return None,
        };
        // Only an atom is kept: a value the reader gave is its own.
        if let (Some(m), Ok(a)) = (memo, u32::try_from(v)) {
            m.store(a, Relaxed);
        }
        Some(v)
    }

    /// Node `n`'s value as W reads it (`value(n, v)`, the plain reading), read off its document's tape: the
    /// document's values are read once, interned, into its projection's block (`tape_rows::values`), the run the
    /// device reads too (`view_value`). None for a node with no
    /// value, a document of a language W reads no values of (its literals are `rr_value_lit`'s), or one not in the
    /// batch. It answers `value`'s requests (decision 0174).
    pub fn value_any(&self, n: i64) -> Option<String> {
        // The node's document by its cell (decision 0724 §9), its value the tape's (`tape_rows::values`).
        let (i, low) = self.batch.cell_at(n, &mut 0)?;
        let local = self.batch.docs[i].local_of(low)?;
        let atom = *tape_rows::values(&self.batch, i)?.get(local as usize)?;
        if atom == NONE {
            return None;
        }
        self.batch.atoms.value(atom).ok().flatten()
    }

    /// Node `n`'s preorder key, `node_order(n, k)`'s `k` (`view_reads::Doc::order_row`): its document's key and its
    /// order key in the document. None for a span or a document not in the batch.
    pub fn order_any(&self, n: i64) -> Option<i64> {
        let (doc, low) = self.batch.cell_at(n, &mut 0)?;
        let p = &self.batch.docs[doc];
        let local = p.local_of(low).filter(|&l| l < p.len())?;
        Some(rerail_blocks::located::Located::new(self.batch.docs.key(doc), p.order(local)).0)
    }

    /// Node `n`'s string literal's content, as the batch's shape states `str(n, s)`: `core.rerail`'s literal reading
    /// (`core_rr::node_str`), or T's (a string node's content between its quotes, `NodeRows`). It answers `str`'s
    /// requests (decisions 0174, 0353 step 3): only the nodes a rule asks for are read and interned.
    pub fn str_any(&self, n: i64) -> Option<String> {
        let (doc, low) = self.batch.cell_at(n, &mut 0)?;
        let p = &self.batch.docs[doc];
        let local = p.local_of(low)?;
        let x = p.ranks().select(Item::Node, local)?;
        let dialect = self.batch.dialects.get(p.tag())?;
        let f = p.f();
        match self.batch.shape {
            Shape::Core => core_rr::node_str(f, dialect, x),
            Shape::T => t_value(TRel::Str, dialect.class(f, x), f, dialect, x),
        }
    }
}

impl LongTexts {
    /// Node `n`'s document in the batch, its tape node, and its grammar: in `core.rerail`'s shape, whose per-node
    /// relations these reads answer. None for a span, a node of a document not in the batch, or T's shape.
    fn core_node(&self, n: i64) -> Option<(&Projected, u32, &Dialect)> {
        if self.batch.shape != Shape::Core {
            return None;
        }
        self.node_at(n)
    }
    /// Node `n`'s projection, tape node and grammar, in either shape.
    fn node_at(&self, n: i64) -> Option<(&Projected, u32, &Dialect)> {
        let (doc, low) = self.batch.cell_at(n, &mut 0)?;
        let p = &self.batch.docs[doc];
        let x = p.ranks().select(Item::Node, p.local_of(low)?)?;
        Some((p, x, self.batch.dialects.get(p.tag())?))
    }

    /// A node read of `core.rerail`'s per-node relations (decision 0353 step 3), each the value `CoreRows::node` makes:
    /// `name`, `comment` and `strprefix` (`structural_*` is a view, `tape_rows`: no rows to read past).
    fn core_read(&self, name: &str, n: i64) -> Option<String> {
        let (p, x, dialect) = self.core_node(n)?;
        let f = p.f();
        match name {
            "rr_node_name" => core_rr::node_name(f, dialect, x),
            "rr_node_comment" => core_rr::node_comment(f, dialect, x).map(str::to_owned),
            "rr_node_strprefix" => core_rr::node_strprefix(f, dialect, x),
            _ => None,
        }
    }
}

impl Source for LongTexts {
    fn syntax_batch(&self) -> Option<Arc<dyn std::any::Any + Send + Sync>> {
        Some(Arc::clone(&self.batch) as _)
    }
    fn cells(&self) -> Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Cells>> {
        Some(Arc::clone(&self.batch) as _)
    }
    /// Its batch's `node` view in place, where the device reads every document's source (decision 0287 §2): a node's
    /// text read where it lies, as `node_read` reads it on the host.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    fn node_view(&self) -> Option<(usize, crate::code_rule_dsl::facts::vtab::ViewInPlace)> {
        use device_chunk::{VIEW_NODE, read_kind, views_in_place};
        let v = views_in_place(&self.batch).filter(|v| v.sources)?;
        let mut view = crate::code_rule_dsl::facts::vtab::ViewInPlace { dir: v.dir?, kind: read_kind(VIEW_NODE), buffers: v.buffers.clone(), fixed: v.fixed.clone(), caches: v.caches.clone(), failed: 0, format: v.format, keep: Arc::clone(&self.batch) as Arc<dyn std::any::Any + Send + Sync> };
        view.failed = view.cache_failed();
        Some((self.batch.nodes().total(), view))
    }
    /// Its batch's `node` view in place: a node's text is its numbered node's span of the source, where both lie
    /// (`text_any_ref`'s, for a node; a comment no node is reads none there).
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    fn node_texts_in_place(&self) -> Option<crate::code_rule_dsl::facts::vtab::ViewInPlace> {
        let why = |w: &'static str| crate::code_rule_dsl::logic::profile::decision("node texts read in place (rr_node_text_any)", || w.to_owned());
        let Some(v) = device_chunk::views_in_place(&self.batch) else {
            why("refused: the batch has no views' directory in place");
            return None;
        };
        // The device reads the sources in slabs.
        if !v.sources {
            crate::code_rule_dsl::prof::count("views.refused.not_on_device.node_texts", 1);
            why("refused: a document's source the device does not reach");
            return None;
        }
        let read = v.read_of(device_chunk::VIEW_NODE, Arc::clone(&self.batch) as Arc<dyn std::any::Any + Send + Sync>);
        why(if read.is_some() { "read in place" } else { "refused: the directory on no device" });
        read
    }
    fn node_read(&self, name: &str, n: i64, more: &[i64]) -> Option<rusqlite::types::Value> {
        use rusqlite::types::Value;
        // A per-node value read as its text (core.rerail's, T's), given the value its signature returns.
        let typed = |t: Option<String>| t.and_then(|t| crate::code_rule_dsl::logic::strings::functions::node_text_value(name, t));
        // T's per-node relations (`TRel`): in T's shape each, in core.rerail's `intval` and `op_t`, which `NodeRows`
        // makes there too. `str`'s is `str_any`'s, which answers `str` on request in either shape.
        if let Some(rel) = TRel::ALL.into_iter().find(|r| r.read() == name && *r != TRel::Str).filter(|r| self.batch.shape == Shape::T || matches!(r, TRel::Intval | TRel::Op)) {
            // A comment, declared a node though T's nodes leave it out, is a span whose `text` is its text
            // (`Extra::document`), and so is a line (`src_line`'s span, read in place: `text`'s rows of it, made
            // when a rule reads one, are its text whatever its characters).
            if rel == TRel::Text && (granules::comment_of(n as u32).is_some() || granules::line_of(n as u32).is_some()) {
                return self.text_any(n).map(Value::Text);
            }
            let (p, x, dialect) = self.node_at(n)?;
            return typed(t_value(rel, dialect.class(p.f(), x), p.f(), dialect, x));
        }
        match name {
            "rr_node_text" => self.long_text(n).map(Value::Text),
            "rr_node_text_any" => self.text_any(n).map(Value::Text),
            "rr_node_value" => self.value_any(n).map(Value::Text),
            "rr_node_str" => self.str_any(n).map(Value::Text),
            "rr_node_order" => self.order_any(n).map(Value::Integer),
            "tree_digest_hex" => self.digest_hex(n).map(Value::Text),
            "text_len" => self.text_len(n).map(Value::Integer),
            "indent" => self.indent(n).map(Value::Integer),
            "line_text_len" => self.in_line(n, chars).map(Value::Integer),
            "line_indent" => self.in_line(n, indent_of).map(Value::Integer),
            "node_path" => self.batch.node_path(n).map(Value::Integer),
            "path_node" => self.batch.path_node(n).map(Value::Integer),
            "path_unit" => self.batch.path_unit(n).map(Value::Integer),
            "path_spelling" => self.batch.path_spelling(n).map(Value::Text),
            "path_file" => self.batch.path_file(n).map(Value::Text),
            // `op_at`'s operator at place `more[0]`, in either shape (`Tree` makes its rows so in both; `""` past the
            // last: an operator is never empty).
            "rr_node_op_at" => {
                let (p, x, dialect) = self.node_at(n)?;
                let i = usize::try_from(*more.first()?).ok();
                Some(Value::Text(i.and_then(|i| tree::node_operators(p.f(), dialect, x).nth(i)).unwrap_or_default().to_owned()))
            }
            _ => typed(self.core_read(name, n)),
        }
    }
    fn node_reads_ahead(&self, name: &str, ns: &[i64]) {
        if name == "node_path" {
            self.batch.node_paths_ahead(ns);
        }
    }
    fn node_read_ref(&self, name: &str, n: i64, more: &[i64]) -> Option<super::NodeRead<'_>> {
        match name {
            "rr_node_text" => self.long_text_ref(n).map(super::NodeRead::Text),
            "rr_node_text_any" => self.text_any_ref(n).map(super::NodeRead::Text),
            _ => self.node_read(name, n, more).map(super::NodeRead::Value),
        }
    }
    fn node_atom(&self, name: &str, n: i64, make: bool, held: &dyn Fn(&str) -> Option<i64>, table: rerail_facts_base::code_rule_dsl::facts::vtab::AtomTableOf<'_>) -> Option<i64> {
        // Its atoms the run's table, or of its database (one database's tables number their atoms alike); else its
        // atoms are another store's symbols (0706 E1).
        let ours = std::ptr::addr_eq(Arc::as_ptr(&self.batch.atoms), table.0) || table.1.is_some() && self.batch.atoms.database() == table.1;
        (name == "rr_node_text_any" && ours).then(|| self.text_atom_any(n, make, held)).flatten()
    }
    fn rows_of_documents(&self, docs: &BTreeSet<u32>) -> Option<rerail_blocks::vector::Vector<usize>> {
        self.nodes.rows_of_documents(docs)
    }
    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }
    fn revision(&self) -> Option<u64> {
        self.nodes.revision()
    }
    fn columns(&self) -> Vec<String> {
        self.nodes.columns()
    }
    fn len(&self) -> usize {
        self.nodes.len()
    }
    /// Its rows, made of none (`Source::estimated_len`'s default is `len`, which makes them): counted on the tape, or
    /// for a batch whose documents' counts were given (`Batch::lazy`), the counts' estimate, which projects none. The
    /// relation's own estimate makes every document's rows where no count was given (`MadeRows::estimated_len`): the
    /// planner's measure made the whole group that way (36 MB of node rows at the M3's 300-file peak, ab160).
    fn estimated_len(&self) -> usize {
        if self.batch.lazy() { self.nodes.estimated_len() } else { self.tape_len() }
    }
    fn known_len(&self) -> Option<usize> {
        if self.batch.lazy() { self.nodes.known_len() } else { Some(self.tape_len()) }
    }
    /// Its one column's statistics, of its rows counted on the tape (decision 0353): one row a node, so each of its
    /// counts is its rows. Measured as rows (`sampled_statistics_unanswered`), the measure made its whole group's
    /// rows, every relation's of every document's (the M3's 300-file peak held 77 MB of them, and a 158 MB block).
    fn statistics(&self) -> Option<Vec<(String, i64, i64, i64, i64)>> {
        // A lazy batch's count is its given counts' estimate (`estimated_len`): an estimate's.
        if self.batch.lazy() && !self.made() {
            return None;
        }
        self.tape_statistics(false)
    }
    fn estimated_statistics(&self) -> Option<Vec<(String, i64, i64, i64, i64)>> {
        self.tape_statistics(true)
    }
    fn estimated_matches(&self, column: usize, batch: bool) -> usize {
        self.nodes.estimated_matches(column, batch)
    }
    fn indexed(&self, column: usize) -> bool {
        self.nodes.indexed(column)
    }
    fn range_indexed(&self, column: usize) -> Option<super::RangeListing> {
        self.nodes.range_indexed(column)
    }
    fn column_counts(&self, c: usize) -> Option<Vec<(i64, u64)>> {
        self.nodes.column_counts(c)
    }
    fn range_lookup(&self, column: usize, lower: Option<(i64, bool)>, upper: Option<(i64, bool)>) -> Option<rerail_blocks::vector::Vector<usize>> {
        self.nodes.range_lookup(column, lower, upper)
    }
    fn lookup(&self, column: usize, values: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> {
        self.nodes.lookup(column, values)
    }
    fn value(&self, row: usize, column: usize) -> i64 {
        self.nodes.value(row, column)
    }
    /// Its nodes' rows, as they lie.
    fn laid(&self) -> rerail_blocks::order::Laid {
        self.nodes.laid()
    }
}

/// The batch's relation `name` as a source: `rr_long_text_node` with the batch (`LongTexts`), any other as rows.
/// How a batch's relations are made of their rows: written into a block (`Relation::from_rows`), or staged
/// (`Relation::staged`).
pub(super) type Make = fn(&[&str], &mut dyn Iterator<Item = crate::code_rule_dsl::facts::vtab::Row>) -> Relation;

/// A group's relation as its producers write it: a document at a time, each document's rows by its first column (a
/// node or the document of the document, rising with its walk), a run a document (`Relation::new`'s runs).
fn written(columns: &[&str], rows: &mut dyn Iterator<Item = crate::code_rule_dsl::facts::vtab::Row>) -> Relation {
    Relation::from_rows(columns, rerail_blocks::order::Order::on(0, &[]), rows)
}

/// `written`, staged (`Relation::staged`): a value alone's rows, written once past the chunk's.
fn written_staged(columns: &[&str], rows: &mut dyn Iterator<Item = crate::code_rule_dsl::facts::vtab::Row>) -> Relation {
    Relation::staged(columns, rerail_blocks::order::Order::on(0, &[]), rows)
}

fn as_source(name: &str, rows: Arc<dyn Source>, batch: &Arc<Batch>) -> Arc<dyn Source> {
    if name == LONG_TEXT_NODES {
        Arc::new(LongTexts::new(rows, batch))
    } else {
        rows
    }
}

/// The batch's relations, each over its groups (`made::MadeRows`, decision 0494), but those of the batch's own the
/// program derives (`Projection::derived`): each name, whether it is one of the batch's own, and its source.
/// Relation `name`'s columns that hold a node of the row's document (`MadeRows::col_kind`, a view's `Viewed::col_kind`,
/// a tape rows view's): a node's cell follows its batch's making order (decision 0724 §9), so rows of two batches
/// compare located (`Cells::located`), as they leave the chunk. None for a relation the batch neither makes nor views.
pub fn node_columns(batch: &Arc<Batch>, name: &str) -> Vec<usize> {
    let Some(rel) = batch.rows.names.iter().position(|n| n == name) else {
        // A view's (`Viewed::col_kind`): a node, or a node or none (-1), as its cell, and those of no kind said that
        // are nodes or -1: its parent (`tape`'s, -1 at its root) and `def_unit`'s unit. Not `node_order`'s order key,
        // which is its document's key above its tape position already (`Projected::local_of_order`).
        let Some((_, view)) = named_views(batch.projection.shape).into_iter().find(|(n, _)| *n == name) else {
            return tape_rows::node_columns(name).unwrap_or_default();
        };
        return (0..Viewed::columns(view).len())
            .filter(|&c| {
                !(matches!(view, View::Order) && c == 1)
                    && (Viewed::parent_of(view) == Some(c)
                        || matches!(view, View::Unit) && c == 1
                        || matches!(Viewed::kind_of(view, c), Some(made::ColKind::Node | made::ColKind::NodeOrNone)))
            })
            .collect();
    };
    let made = made::MadeRows { batch: Arc::clone(batch), rel, sampled: OnceLock::new() };
    (0..batch.rows.template[rel].columns().len()).filter(|&c| matches!(made.col_kind(c), Some(made::ColKind::Node))).collect()
}

/// Source `source`'s columns of relation `name` that hold a node's or a token's cell, of the row's document: a token
/// read's tokens (`core::TYPED_READS`: a token's id is a cell as a node's is, a line's and a match's are numbers in
/// their document), its batch's (`node_columns`), else the column a batch routes such a relation's rows by
/// (`made::ByDocument::of`: a first column `n`).
pub fn source_node_columns(name: &str, source: &dyn Source) -> Vec<usize> {
    if let Some((crate::code_rule_dsl::facts::core::PlaceType::Token, counterpart)) = crate::code_rule_dsl::facts::core::typed(name) {
        // `token_previous(t, p)`, `token_next(t, n)`: two tokens, as their counterparts' node and token.
        return if matches!(counterpart, "token_before" | "token_after") { vec![0, 1] } else { vec![0] };
    }
    let made = source.python_batch().map(|b| node_columns(&b, name)).unwrap_or_default();
    if !made.is_empty() {
        return made;
    }
    match made::ByDocument::of(name, &source.columns()) {
        made::ByDocument::Id(c) => vec![c],
        _ => Vec::new(),
    }
}

pub fn made_sources(batch: &Arc<Batch>) -> Vec<(&str, Option<&'static str>, Arc<dyn Source>)> {
    let rows = &batch.rows;
    rows.names
        .iter()
        .enumerate()
        .filter(|(rel, name)| *rel >= rows.relations || !batch.projection.derived.contains(name.as_str()))
        .map(|(rel, name)| (name.as_str(), rows.statics.get(rel).copied(), as_source(name, Arc::new(made::MadeRows { batch: Arc::clone(batch), rel, sampled: OnceLock::new() }), batch)))
        .collect()
}

// The node reads' relation and functions are the virtual tables' (`vtab.rs`), which the string functions read.
pub use super::{LONG_TEXT_NODES, NODE_READS, PATH_ATOM_READS};

/// `core.rerail`'s per-node rows as `projection` asks for them: what each node's walk skips, and whose text it keeps.
/// A group's rows are made with it (`make_rows`).
fn core_rows_for(projection: &Projection) -> core_rr::CoreRows {
    let wants_any = |rels: &[&str]| rels.iter().any(|r| projection.wants(r));
    let mut c = core_rr::CoreRows::default();
    c.skip = core_rr::Skip {
        comment: !projection.wants("comment"),
        name: !projection.wants("name"),
        literal: !wants_any(&["str", "strprefix", "value", "static_value", "static_value_type_of", "value_type_of", "value_type", "rr_value_lit"]),
        str: !projection.wants("str"),
        literal_value: !wants_any(&["value", "static_value", "static_value_type_of", "value_type_of", "value_type", "rr_value_lit"]),
        literal_rows: !wants_any(&["str", "strprefix", "value", "static_value", "static_value_type_of", "value_type_of", "value_type", "rr_value_lit"]),
    };

    c
}

/// A source's syntax batch (`Source::syntax_batch`) as the syntax table's `Batch`.
pub trait PythonBatch {
    fn python_batch(&self) -> Option<Arc<Batch>>;
}

impl<S: Source + ?Sized> PythonBatch for S {
    fn python_batch(&self) -> Option<Arc<Batch>> {
        self.syntax_batch()?.downcast::<Batch>().ok()
    }
}

/// The request relation of `value` (decision 0174): a batch reads W's values off its documents' tapes where a program
/// derives it.
pub const VALUE_REQ: &str = "rr_value_req";

/// A document whose values W reads off its tape (`ValueReader`): its values are its projection's derived column
/// (`tape_rows::values`), read at the first request or before a device reads its entry (`tape_rows::derive`); the
/// document is made by then (its node's projection is read), and a pending one is not made for it before (Q332).
pub(crate) struct Valued;

/// The relation a program's guest settings are facts of (`.on guest_error`; decision 0055; `.guests` is retired, 0523):
/// `guest_policy("errors" | "errors:GRAMMAR", "skip" | "partial")`.
pub const GUEST_POLICY: &str = "guest_policy";

/// The first guest document's key. A key's range is what the document is to the run, by role and grammar, never by
/// language (decisions 0058 §1, 0512): files take `1..GUEST_KEYS` (`corpus::memo::doc_keys`), a file read for its
/// programs among them (its text); code guests in the run's language (programs) `GUEST_KEYS..HIDDEN_KEYS`; and every
/// other document (a guest in another grammar, a file's own tree in another grammar, a value: a string a rule parses,
/// Python's string annotations among them) `HIDDEN_KEYS..2^31`. What a rule sees is a bound on these keys: a rule that
/// does not name a guest sees files and code guests. A value's rules are a context's (decision 0597), over its roots.
pub const GUEST_KEYS: u32 = 1 << 30;
pub const HIDDEN_KEYS: u32 = (1 << 30) + (1 << 29);

/// A guest document's place (decision 0055): the host document and the node or span it stands at, its grammar and
/// role, its root, and how its bytes map to the host's.
#[derive(Clone, Debug)]
pub struct Guest {
    pub host: u32,
    /// Its file's key (decision 0431 §4): a program's file (its host's, through a host that is a program too), whose
    /// `docof`, lines and findings are its own; 0 for a tape value or a value, which are no file's.
    pub file: u32,
    /// `at`: the host's node or span (`host << 32 | local`).
    pub at: i64,
    pub grammar: String,
    /// The embedding a program was built through (Blade's `compiled-view`, Vue's `script-block`), when it was: a rule
    /// asks for the program by it (`parsed(r, "compiled-view", p)`), so its `parsed` and `sub_tape` rows name it as
    /// well as `grammar` (once, where the two are the same name).
    pub embedding: Option<&'static str>,
    /// "program" (a file's) or "fragment" (a string's).
    pub role: String,
    /// The core id of the guest's root: a fragment's expression inside its wrapper, else the tree's root. The
    /// document is that node's subtree.
    pub root: u32,
    /// Where its bytes stand in its host's text (`host_node`).
    pub place: Placement,
    /// Where they stand in its file's text: `place` composed with its host's `in_file` when the host is a guest
    /// too (a string inside a parsed annotation). Its positions are these.
    pub in_file: Placement,
    /// What made it: a host's code, or a value a rule computed (decision 0058 §4).
    pub made: Made,
}

impl Guest {
    /// The key `node`'s and `docof`'s document column gives a node of document `key` that is this guest (decision
    /// 0431 §4): a program's file, in either shape; any other guest's own key, for it is no file's.
    pub fn file_key(guest: Option<GuestOf<'_>>, key: u32) -> u32 {
        guest.filter(|g| matches!(g.made, Made::Host | Made::File) && g.file != 0).map_or(key, |g| g.file)
    }

    /// What its batch reads of it before its document is made (`GuestOf`).
    pub fn of(&self) -> GuestOf<'_> {
        GuestOf { host: self.host, file: self.file, made: &self.made }
    }
}

/// A guest as its batch reads it before its document is made (`Input::guest`): its host, its file (`Guest::file`) and
/// what made it. Its place is its document's, read once it is made.
#[derive(Clone, Copy, Debug)]
pub struct GuestOf<'a> {
    pub host: u32,
    pub file: u32,
    pub made: &'a Made,
}

/// A pending guest's `GuestOf`, given ahead (`Pending::with_guest`): a host file's tree (`Made::File`) or one of its
/// programs (`Made::Host`), as the documents' table keeps them (`retain::BaseCount::guest`, decision 0512).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hosted {
    pub host: u32,
    pub file: u32,
    pub made: Made,
}

impl Hosted {
    pub fn of(&self) -> GuestOf<'_> {
        GuestOf { host: self.host, file: self.file, made: &self.made }
    }
}

/// What made a guest document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Made {
    /// The code at `at` in its host (`embed`, `parsed`, `sub_tape`).
    Host,
    /// A file's own tree, where the run reads the file for its programs (decision 0512): the file is a text document
    /// under its own key, shown, and this, its tree in its grammar, a guest of it under a hidden key, standing at its
    /// whole text. It is no program: no `rr_program`, `sub_tape` or `parsed` row. Its programs are guests of it.
    File,
    /// `@parse(grammar, text)`: a value document, with no host; its places are its own text's.
    Parse { text: String },
    /// `@splice(tape, node, with)`: tape `tape` with node `node`'s text replaced by tape `with`'s, parsed in its
    /// grammar; a value document.
    Splice { tape: String, node: i64, with: String },
    /// A string a rule parses (`parsed`, `sub_tape`, `embed_value`): a tape value (decision 0431). One per grammar
    /// and text, whatever holds it; `places` are the strings it was parsed at. Its nodes are its tape's: their
    /// positions are in its own text, and it is no file's (`doc` has no row for it), so a file's place of one of
    /// its nodes is reached through the string.
    Tape { places: Vec<TapePlace> },
}

/// A string a tape value was parsed at (decision 0431): its host document, its node, and where the value's bytes
/// stand in the host (for `host_node`). Two places are one when they are the same node.
#[derive(Clone, Debug)]
pub struct TapePlace {
    pub host: u32,
    pub at: i64,
    pub place: Placement,
}

impl PartialEq for TapePlace {
    fn eq(&self, o: &Self) -> bool {
        (self.host, self.at) == (o.host, o.at)
    }
}
impl Eq for TapePlace {}

/// A document's text as a rule gets it back (`@unparse`): its root's text where its root is not its first node, else
/// the whole text (a fragment's tape is rooted at its start node, decision 0466).
/// `f` is its facts, read in its batch (`FactsIn`).
pub fn unparsed<'a>(f: FactsIn<'a>, d: &Document) -> &'a str {
    match d.guest.as_deref() {
        Some(g) if g.root != 0 => f.text(g.root),
        _ => f.facts.source.as_str(),
    }
}

/// A document's tape: its content key, hex (`tape_of`).
pub fn tape_hex(digest: &[u8; 32]) -> TapeHex {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = [0u8; 64];
    for (i, b) in digest.iter().enumerate() {
        out[2 * i] = HEX[(b >> 4) as usize];
        out[2 * i + 1] = HEX[(b & 15) as usize];
    }
    TapeHex(out)
}

/// A tape's digest as text (`tape_hex`): its 64 hex digits, held inline.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TapeHex([u8; 64]);

impl std::ops::Deref for TapeHex {
    type Target = str;
    fn deref(&self) -> &str {
        // SAFETY: hex digits only (`tape_hex`), ASCII.
        unsafe { std::str::from_utf8_unchecked(&self.0) }
    }
}

impl std::fmt::Display for TapeHex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self)
    }
}

impl std::fmt::Debug for TapeHex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(&**self, f)
    }
}

/// Where a guest's bytes stand in its host's source.
#[derive(Clone, Debug)]
pub enum Placement {
    /// A copied stretch: guest byte `b` is host byte `b + delta`, kept within the host bytes `within` (a wrapper's
    /// written `(` and `)` stand at the stretch's ends).
    Copied { delta: i64, within: [u32; 2] },
    /// A normalized string (decision 0058 §3): its stretches (`normalized::Piece`, host bytes absolute, sorted, the
    /// last ending the text) copied byte for byte, an escape's output standing at the escape; kept within `within`.
    Mapped { pieces: Arc<[normalized::Piece]>, within: [u32; 2] },
    /// A decoded value with no map: every node stands at the host bytes `at`.
    At([u32; 2]),
    /// A program an embedder wrote (`embed::Embedder`: a Vue component's view, a Blade view's PHP): copied stretches
    /// and written tokens, each standing for the host bytes its segment names, in any order (`SegmentMap`, decision
    /// 0222). A node is placed where its first segment stands (`FileRanges::primary`, as main reports one) and lies
    /// in the host inside the least range holding all it stands for (`SegmentMap::bounds`, which `host_node` reads).
    Segments(Arc<crate::code_rule_dsl::embed::segments::SegmentMap>),
}

impl Placement {
    pub fn host(&self, [a, b]: [u32; 2]) -> [u32; 2] {
        let clamp = |x: i64, [lo, hi]: [u32; 2]| x.clamp(i64::from(lo), i64::from(hi)) as u32;
        match self {
            Placement::Copied { delta, within } => [clamp(i64::from(a) + delta, *within), clamp(i64::from(b) + delta, *within)],
            Placement::Mapped { pieces, within } => {
                let start = clamp(mapped_start(pieces, a), *within);
                if b <= a { [start, start] } else { [start, clamp(mapped_end(pieces, b), *within).max(start)] }
            }
            Placement::At(at) => *at,
            Placement::Segments(map) => {
                let r = map.file_ranges(a as usize..b.max(a) as usize).primary();
                [r.start as u32, r.end as u32]
            }
        }
    }

    /// The least host range holding every byte the guest bytes `[a, b]` stand for: where a node lies in its host
    /// (`host_node`). The bytes `host` gives, but for an embedder's program, whose node may stand for host ranges
    /// apart (a `v-for` arrow: its element and its alias).
    pub(crate) fn bounds(&self, [a, b]: [u32; 2]) -> [u32; 2] {
        match self {
            Placement::Segments(map) => {
                let r = map.bounds(a as usize..b.max(a) as usize);
                [r.start as u32, r.end as u32]
            }
            _ => self.host([a, b]),
        }
    }

    /// This placement's stretches: a copied stretch is one, unbounded.
    fn pieces(&self) -> Option<Vec<normalized::Piece>> {
        match self {
            Placement::Copied { delta, .. } => Some(vec![normalized::Piece { d: 0, s: *delta, escape: false }]),
            Placement::Mapped { pieces, .. } => Some(pieces.to_vec()),
            Placement::At(_) | Placement::Segments(_) => None,
        }
    }

    /// `inner`, a placement in this one's text, as a placement in this one's host's.
    pub fn then(&self, inner: Placement) -> Placement {
        match (self, &inner) {
            (Placement::At(at), _) => Placement::At(*at),
            (_, Placement::At(at)) => Placement::At(self.host(*at)),
            // A document inside an embedder's program, or a program inside a guest, stands at the bytes it lies in
            // as a whole: segments do not compose with a string's map (open in decision 0222).
            (Placement::Segments(_), Placement::Copied { within, .. } | Placement::Mapped { within, .. }) => Placement::At(self.host(*within)),
            (_, Placement::Segments(map)) => {
                let r = map.bounds(0..u32::MAX as usize);
                Placement::At(self.host([r.start as u32, r.end as u32]))
            }
            (Placement::Copied { delta, .. }, Placement::Copied { delta: d, within }) => Placement::Copied { delta: delta + d, within: self.host(*within) },
            _ => {
                let (Some(outer), Some(pieces), Placement::Copied { within, .. } | Placement::Mapped { within, .. }) = (self.pieces(), inner.pieces(), &inner) else {
                    unreachable!("At is matched above")
                };
                // Cut where either map cuts: the inner's stretches, and the outer's, pulled back through a copied
                // inner stretch.
                let mut cuts: Vector<u32> = std::iter::once(0).chain(pieces.iter().map(|p| p.d)).collect();
                for (i, p) in pieces.iter().enumerate().filter(|(_, p)| !p.escape) {
                    let hi = pieces.get(i + 1).map_or(i64::MAX, |n| i64::from(n.d));
                    for o in &outer {
                        let x = i64::from(o.d) - p.s + i64::from(p.d);
                        if x >= i64::from(p.d) && x < hi {
                            cuts.push(x as u32);
                        }
                    }
                }
                cuts.sort_unstable();
                cuts.dedup();
                let escape_at = |ps: &[normalized::Piece], x: i64| ps.iter().rev().find(|p| i64::from(p.d) <= x).is_some_and(|p| p.escape);
                let composed: Vec<normalized::Piece> = cuts
                    .into_iter()
                    .map(|x| {
                        let mid = mapped_start(&pieces, x);
                        normalized::Piece { d: x, s: mapped_start(&outer, mid.max(0) as u32), escape: escape_at(&pieces, i64::from(x)) || escape_at(&outer, mid) }
                    })
                    .collect();
                Placement::Mapped { pieces: composed.into(), within: self.host(*within) }
            }
        }
    }
}

/// Where decoded byte `x` starts in the host: its stretch's source, plus its offset when the stretch is copied.
fn mapped_start(pieces: &[normalized::Piece], x: u32) -> i64 {
    let i = pieces.partition_point(|p| p.d <= x).saturating_sub(1);
    match pieces.get(i) {
        Some(p) if p.escape && pieces.get(i + 1).is_some_and(|n| n.d > x) => p.s,
        Some(p) => p.s + i64::from(x) - i64::from(p.d),
        None => i64::from(x),
    }
}

/// Where the decoded text ending before byte `x` ends in the host: an escape's whole source.
fn mapped_end(pieces: &[normalized::Piece], x: u32) -> i64 {
    let i = pieces.partition_point(|p| p.d < x).saturating_sub(1);
    match (pieces.get(i), pieces.get(i + 1)) {
        (Some(p), Some(n)) if p.escape => n.s,
        (Some(p), _) => p.s + i64::from(x) - i64::from(p.d),
        (None, _) => i64::from(x),
    }
}

/// Node paths asked ahead of their reads, a chunk's together (`Batch::node_paths_ahead`), over the process.
#[cfg(any(test, feature = "test-hooks"))]
pub static NODE_PATHS_AHEAD: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The run's atoms as node paths' bases are interned in.
struct RunAtoms<'a>(&'a dyn crate::content_store::AtomTable);

impl paths::Atoms for RunAtoms<'_> {
    fn atom(&self, text: &str) -> u32 {
        self.0.intern(text).expect("the run's atoms take a node path's base")
    }
    fn table(&self) -> usize {
        self.0 as *const dyn crate::content_store::AtomTable as *const () as usize
    }
    fn atoms(&self, texts: &[&str]) -> Vec<u32> {
        self.0.intern_all(texts).expect("the run's atoms take node paths' bases").iter().copied().collect()
    }
    fn text(&self, atom: u32) -> Option<String> {
        self.0.value(atom).ok().flatten()
    }
}

/// One document of a batch.
#[derive(Clone)]
pub struct Document {
    /// `d`: the document's key, its path atom in the push path.
    pub key: u32,
    /// The path relative to its root, from which `module` and `pkg` follow (T's `module`).
    pub path: String,
    /// The `#core:` name the facts were built for, and their digest (`core::digest`).
    pub core: String,
    pub digest: [u8; 32],
    pub facts: Arc<Facts>,
    /// The tape the facts were read off and the file it parsed, which W's values, f-string trees and string annotations
    /// read (`taped`), and the program's matchers run over (decision 0106); kept only for a file of a program that
    /// reads one of them or runs matchers, else `None` (a guest's is `None`).
    pub tape: Option<(crate::code_rule_dsl::tape::TapeDoc, Arc<dyn crate::code_rule_dsl::facts::core::SourceFile>)>,
    /// A guest's place in its host (decision 0055); `None` for a file's own tree. A guest's `path` is its host's.
    pub guest: Option<Arc<Guest>>,
    /// The module a loaded document is (t21 E2: `load(path, module, …)`, the module its resolution gave); `None` for
    /// a file of the corpus, whose module follows from its path.
    pub module: Option<Arc<str>>,
    /// A Python file no regular package holds: one of the root, or whose folder has no `__init__.py` (core.rerail's
    /// `unpackaged`, `corpus::package_root_modules`).
    pub unpackaged: bool,
}

/// A document's facts' size: its nodes and its kinds' codes (`Facts::len`, `Facts::code_count`), what its projection
/// takes of its batch's block (`Projected::bytes_of`). The documents' table keeps it (`retain::BaseCounts`), so a
/// document made when first read (`Pending`) has its place in the block before it is made.
pub type FactsSize = [u32; 2];

/// `facts`' size.
pub fn facts_size(facts: &Facts) -> FactsSize {
    // A code count is the tape's table's, read without its nodes.
    [u32::try_from(facts.len()).unwrap_or(u32::MAX), u32::try_from(facts.read_in(None).code_count()).unwrap_or(u32::MAX)]
}

/// What a batch takes of its block for a document of facts of size `size`: its projection's arrays (`Projected::bytes_of`)
/// and the chunk's copies of the facts' arrays, 22 bytes a node (`Batch::add`).
fn block_bytes(size: FactsSize) -> usize {
    Projected::bytes_of(size) + 22 * size[0] as usize + 4096
}

/// A document made when it is first read (Q332), as decision 0494 makes a document's rows when first read: a memo
/// hit's, whose key, path, tag, digest and facts' size the documents' table keeps (`retain::BaseCounts`, of the
/// content the file has now). Its facts and tape are built by `make` (from its kept tape, or parsed) on its first read,
/// once, whichever batch reads it first; it is shared with the batches it grows into and the session's next run.
/// A document made whose key or digest is not the table's fails its batch, named (`Docs::input`). A host file's tree
/// (decision 0512) and its programs are pending too, each one's host and file given ahead (`with_guest`), so the batch
/// knows each host's guests before any is made (`Batch::guests_of`).
pub struct Pending {
    key: u32,
    path: String,
    tag: u8,
    digest: [u8; 32],
    size: FactsSize,
    /// Its module as the corpus names it (`Document::module`), which a read of `doc` by module routes by.
    module: Option<Arc<str>>,
    /// Its host and file, a guest's: a host file's tree (`Made::File`) or one of its programs (`Made::Host`).
    guest: Option<Hosted>,
    make: Box<dyn Fn() -> Result<Document, String> + Send + Sync>,
    made: OnceLock<Document>,
    failed: OnceLock<String>,
}

impl Pending {
    pub fn new(key: u32, path: String, tag: u8, digest: [u8; 32], size: FactsSize, module: Option<Arc<str>>, make: Box<dyn Fn() -> Result<Document, String> + Send + Sync>) -> Self {
        Self { key, path, tag, digest, size, module, guest: None, make, made: OnceLock::new(), failed: OnceLock::new() }
    }

    /// The same, a guest of `guest`'s host and file: what it is made as must be.
    pub fn with_guest(mut self, guest: Hosted) -> Self {
        self.guest = Some(guest);
        self
    }

    /// Whether `made`, a guest as made, is of the host and file given ahead (`with_guest`).
    fn stands_as_given(&self, made: Option<&Guest>) -> bool {
        match (made, self.guest.as_ref()) {
            (None, None) => true,
            (Some(m), Some(g)) => m.host == g.host && m.file == g.file && m.made == g.made,
            _ => false,
        }
    }

    /// The document, made if it is not. One that fails to be made is a text with no node, its failure kept
    /// (`failure`): the batch reading it fails.
    fn document(&self) -> &Document {
        self.made.get_or_init(|| {
            if std::env::var_os("RERAIL_PARSE_TRACE").is_some() {
                eprintln!("RERAIL_PARSE_TRACE pending {}:\n{}", self.path, std::backtrace::Backtrace::force_capture());
            }
            let made = (self.make)().and_then(|d| {
                if d.key == self.key && d.digest == self.digest && self.stands_as_given(d.guest.as_deref()) && d.module == self.module {
                    Ok(d)
                } else {
                    Err(format!("{}: made when first read, it is not the document the documents' table keeps (key {} for {}, its digest another, Q332)", self.path, d.key, self.key))
                }
            });
            made.unwrap_or_else(|why| {
                let _ = self.failed.set(why);
                let facts = Arc::new(crate::code_rule_dsl::facts::core::text(Arc::new(String::new().into())));
                Document { key: self.key, path: self.path.clone(), core: format!("/c#core:{}", self.path), digest: self.digest, facts, tape: None, guest: None, module: None, unpackaged: false }
            })
        })
    }
}

/// One of a batch's documents as it is given: made, or made when first read (`Pending`).
#[derive(Clone)]
pub enum Input {
    // Boxed: a document is large beside a pending one, and most of a batch is one kind or the other.
    Made(Box<Document>),
    Pending(Arc<Pending>),
}

impl From<Document> for Input {
    fn from(d: Document) -> Self {
        Input::Made(Box::new(d))
    }
}

impl Input {
    pub fn key(&self) -> u32 {
        match self {
            Input::Made(d) => d.key,
            Input::Pending(p) => p.key,
        }
    }
    pub fn path(&self) -> &str {
        match self {
            Input::Made(d) => &d.path,
            Input::Pending(p) => &p.path,
        }
    }
    /// Its digest (`Document::digest`): a pending one's the table's, which its facts are checked against when made.
    pub fn digest(&self) -> [u8; 32] {
        match self {
            Input::Made(d) => d.digest,
            Input::Pending(p) => p.digest,
        }
    }
    /// Its tape tag (`Facts::tag`).
    pub fn tag(&self) -> u8 {
        match self {
            Input::Made(d) => crate::code_rule_dsl::facts::core::facts_tag(&d.facts),
            Input::Pending(p) => p.tag,
        }
    }
    /// Its module as the corpus names it (`Document::module`); none is made for it.
    pub fn module(&self) -> Option<&str> {
        match self {
            Input::Made(d) => d.module.as_deref(),
            Input::Pending(p) => p.module.as_deref(),
        }
    }
    /// Its host and file, a guest's: a pending one's as given ahead (`Pending::with_guest`).
    pub fn guest(&self) -> Option<GuestOf<'_>> {
        match self {
            Input::Made(d) => d.guest.as_deref().map(Guest::of),
            Input::Pending(p) => p.guest.as_ref().map(Hosted::of),
        }
    }
    pub fn size(&self) -> FactsSize {
        match self {
            Input::Made(d) => facts_size(&d.facts),
            Input::Pending(p) => p.size,
        }
    }
    /// The document, made if it is not (`Pending`).
    pub fn document(&self) -> &Document {
        match self {
            Input::Made(d) => d,
            Input::Pending(p) => p.document(),
        }
    }
    /// Whether its document is made: a pending one once first read.
    pub fn is_made(&self) -> bool {
        match self {
            Input::Made(_) => true,
            Input::Pending(p) => p.made.get().is_some(),
        }
    }
    /// Why its document could not be made, once it was read.
    pub fn failure(&self) -> Option<&str> {
        match self {
            Input::Made(_) => None,
            Input::Pending(p) => p.failed.get().map(String::as_str),
        }
    }
}

/// W's values (`Extra`) and the AST patterns' matches (`ast_match`, matched over the tape), which a batch reads off
/// its documents' tapes.
const VALUES_TAPED: [&str; 7] = ["value", "static_value", "static_value_type_of", "value_type_of", "value_type", "ast_match", VALUE_REQ];

/// Whether `rel` is read off a document's tape, for which a batch's documents keep their tapes (`Document::tape`):
/// W's values (`Extra`), the AST patterns' matches, and a registered producer's (`Producer::taped`: Python's f-string trees and string
/// annotations).
pub fn taped(rel: &str) -> bool {
    VALUES_TAPED.contains(&rel) || producers().iter().any(|producer| producer.taped().contains(&rel))
}

/// A family's producer of relations over a batch's documents (Python's f-string trees, CPython's syntax, string
/// annotations), registered at load by the crate that knows the family: the batch runs every registered producer
/// over every document, telling it whether the document is of its dialect.
pub trait Producer: Send + Sync {
    /// The dialect whose documents it reads.
    fn dialect(&self) -> crate::code_rule_dsl::language::GrammarDialect;
    /// The relations it reads off a document's tape.
    fn taped(&self) -> &'static [&'static str] {
        &[]
    }
    /// A run over one batch whose program reads `reads` (with `markers`, the program's interpolation markers).
    fn start(&self, reads: &BTreeSet<String>, markers: &[String]) -> Box<dyn ProducerRun>;
    /// The template of string node `id` of `doc`, a document of its dialect: its text, each interpolation `marker`,
    /// and each character's place, `[its byte in the text, its source start, its source end]`. `None` where the node
    /// has no template (a plain string, bytes, a value not known). Python's f-strings (`template`).
    fn template(&self, _doc: &crate::code_rule_dsl::tape::TapeDoc, _id: u32, _marker: &str) -> Option<(String, Vec<[u32; 3]>)> {
        None
    }
}

/// The text of a template's holes (decision 0597): an f-string's template parsed as a guest has this identifier for
/// each interpolation, standing at its field (`template`). An identifier, so it parses where a name or a value goes.
pub const HOLE: &str = "rr_hole";

/// The template of string node `id` of `doc` (of `dialect`), as its family's producer reads it (`Producer::template`),
/// its holes [`HOLE`], placed: a copied stretch at its bytes, an escape's output at the escape, a hole whole at its
/// field; kept within `within`, the node's bytes. An f-string's template is a text root (decision 0597).
pub fn template(dialect: crate::code_rule_dsl::language::GrammarDialect, doc: &crate::code_rule_dsl::tape::TapeDoc, id: u32, within: [u32; 2]) -> Option<(String, Placement)> {
    let (text, spans) = producers().iter().filter(|p| p.dialect() == dialect).find_map(|p| p.template(doc, id, HOLE))?;
    let mut pieces: Vec<normalized::Piece> = Vec::new();
    // The previous character: whether it is copied, and its source bytes.
    let mut prev: Option<(bool, [u32; 2])> = None;
    for (i, &[at, start, end]) in spans.iter().enumerate() {
        let len = spans.get(i + 1).map_or(text.len() as u32, |n| n[0]) - at;
        let copied = end - start == len;
        // A copied character goes on its stretch at the same offset; a hole's characters (or an escape's) stand
        // together at their one source.
        let continues = match (prev, pieces.last()) {
            (Some((true, _)), Some(p)) if copied => !p.escape && p.s - i64::from(p.d) == i64::from(start) - i64::from(at),
            (Some((false, span)), _) if !copied => span == [start, end],
            _ => false,
        };
        if !continues {
            pieces.push(normalized::Piece { d: at, s: i64::from(start), escape: !copied });
        }
        prev = Some((copied, [start, end]));
    }
    let end = spans.last().map_or(within[1], |s| s[2]);
    pieces.push(normalized::Piece { d: text.len() as u32, s: i64::from(end), escape: false });
    Some((text, Placement::Mapped { pieces: pieces.into(), within }))
}

/// A [`Producer`]'s run over one batch.
pub trait ProducerRun: Send {
    /// Document `p`'s rows (`d` its document, `dialect` its grammar's kinds, `own`: it is of the producer's dialect).
    fn document(&mut self, p: &Projected, d: &Document, dialect: Option<&Dialect>, own: bool, string: &mut dyn FnMut(&str) -> usize) -> StoreResult<()>;
    /// The relations of the rows it made since it was last asked, with `atom` mapping a string's index to its atom. A
    /// batch that grows (decision 0431 §6) asks after each round, and keeps the producer: what it knows of a file
    /// (its annotations, for the guests a later round adds) stays.
    fn relations(&mut self, atom: &dyn Fn(i64) -> i64) -> Vec<(&'static str, Relation)>;
    /// Whether it reads guests' documents too (else only files').
    fn reads_guests(&self) -> bool {
        false
    }
    /// Its name, for the profile's spans.
    fn name(&self) -> &'static str;
}

static PRODUCERS: std::sync::OnceLock<Vec<&'static dyn Producer>> = std::sync::OnceLock::new();

/// Registers the families' producers (once, at load), in the order their relations are listed.
pub fn install_producers(producers: Vec<&'static dyn Producer>) {
    let _ = PRODUCERS.set(producers);
}

fn producers() -> &'static [&'static dyn Producer] {
    PRODUCERS.get().map_or(&[], |v| v.as_slice())
}

/// A comment's text without its marker (core.rerail's `comment`): `#`, `--`, `//` (and a doc comment's `/` or `!`),
/// `/*` to `*/` (and a doc comment's `*` or `!`) or `<!--` to `-->` taken off, then the whitespace around the rest.
pub fn comment_body(text: &str) -> &str {
    let body = if let Some(rest) = text.strip_prefix("/*") {
        let rest = rest.strip_suffix("*/").unwrap_or(rest);
        rest.strip_prefix(['*', '!']).unwrap_or(rest)
    } else if let Some(rest) = text.strip_prefix("//") {
        rest.strip_prefix(['/', '!']).unwrap_or(rest)
    } else if let Some(rest) = text.strip_prefix("<!--") {
        rest.strip_suffix("-->").unwrap_or(rest)
    } else {
        text.strip_prefix('#').or_else(|| text.strip_prefix("--")).unwrap_or(text)
    };
    body.trim()
}

/// A file's nodes as `shape` numbers them: each local id's core id and kind name, and the way from a node id's low
/// 32 bits to its local id (they differ when nodes are numbered per definition, `DefIds`). For making guests from
/// requests that name host nodes (decision 0055, `corpus::guests`).
/// It reads the projection in place: no list of the nodes, no way back by id.
pub struct Numbering {
    p: Option<(Projected, std::rc::Rc<Dialect>)>,
}

impl Numbering {
    /// Its document's facts, read through its projection's cache (`Projected::f`).
    pub fn f(&self) -> Option<FactsIn<'_>> {
        self.p.as_ref().map(|(p, _)| p.f())
    }
    /// The local id of the node whose id's low 32 bits are `low`.
    pub fn local(&self, low: u32) -> Option<u32> {
        let (p, _) = self.p.as_ref()?;
        p.local_of(low).filter(|&l| l < p.len())
    }
    /// The path (decision 0722) of the node whose id's low 32 bits are `low`, in the document at `path`, as its parts
    /// (`DocPaths::spelled`): what names it whatever an edit above it renumbered. `None` where ids are not by
    /// definition, or no path reaches the node.
    pub fn node_path(&self, path: &str, low: u32) -> Option<(String, u64)> {
        let (p, dialect) = self.p.as_ref()?;
        let x = p.node(self.local(low)?);
        paths::DocPaths::new(p, dialect, path)?.spelled(p, dialect, x)
    }
    /// The node whose id's low 32 bits are `low`: its local id, core id and kind.
    pub fn at(&self, low: u32) -> Option<(u32, u32, &'static str)> {
        let (p, dialect) = self.p.as_ref()?;
        let l = self.local(low)?;
        let id = p.node(l);
        Some((l, id, dialect.name(p.f(), id)))
    }
    /// Local id `local`'s core id and kind name.
    pub fn node(&self, local: u32) -> Option<(u32, &'static str)> {
        let (p, dialect) = self.p.as_ref()?;
        (local < p.len()).then(|| p.node(local)).map(|id| (id, dialect.name(p.f(), id)))
    }
    /// The root's place, located (its document's key and the node's low bits, as a guest's `at` is: decision 0724, no
    /// batch numbers it here); `None` for a document with no nodes.
    pub fn root(&self) -> Option<i64> {
        let (p, _) = self.p.as_ref()?;
        (p.len() > 0).then(|| p.global(0))
    }
    /// The place, located as `root`'s, of the innermost numbered node over host bytes `[a, b]`: from the root, down
    /// through the child whose span holds them (`GuestRows::host_nodes`' walk); `None` without a root.
    pub fn over(&self, [a, b]: [u32; 2]) -> Option<i64> {
        let (p, _) = self.p.as_ref()?;
        if p.len() == 0 {
            return None;
        }
        let mut over = 0;
        while let Some(c) = p.children(over).find(|&c| {
            let [x, y] = p.span(c);
            x <= a && b <= y
        }) {
            over = c;
        }
        Some(p.global(over))
    }
    /// The kind name of core id `id`, if the projection numbers it.
    pub fn kind_of(&self, id: u32) -> Option<&'static str> {
        let (p, dialect) = self.p.as_ref()?;
        p.ranks().is(Item::Node, id).then(|| dialect.name(p.f(), id))
    }
}

pub fn numbering(doc: &Document, shape: Shape) -> StoreResult<Numbering> {
    // A document read as text only has no nodes.
    if doc.facts.is_empty() {
        return Ok(Numbering { p: None });
    }
    let tag = crate::code_rule_dsl::facts::core::facts_tag(&doc.facts);
    let dialect = Dialect::kept(tag)?;
    // In `core.rerail`'s shape a guest's nodes are its root's subtree; in T's, its whole tree (`Batch::build`).
    let guest = doc.guest.as_deref().filter(|_| shape == Shape::Core).map(|g| (g, Arc::clone(&doc.facts.lines)));
    let p = Projected::new(doc.key, Arc::clone(&doc.facts), Some(&*dialect), shape, false, guest);
    Ok(Numbering { p: Some((p, dialect)) })
}

/// Node `id`'s kind name in its facts' grammar (`""` where the facts' tag names no dialect).
pub fn kind_name(f: FactsIn<'_>, id: u32) -> &'static str {
    let tag = crate::code_rule_dsl::facts::core::facts_tag(f.facts);
    Dialect::kept(tag).map_or("", |d| d.name(f, id))
}

/// A path's module: `a/b.py` is `a.b`, `a/__init__.py` is `a`; a Rust file's is its path from
/// the crate root under `crate` (`src/lib.rs` and `src/main.rs` are `crate`, `src/a/mod.rs` and
/// `src/a.rs` are `crate.a`).
/// A file's `doc` row's module (core.rerail): the one the corpus names, else its path's dotted name for a Python or
/// Rust file, and "" for any other in the core shape.
pub fn doc_module(path: &str, named: Option<&str>, core: bool) -> String {
    let dotted = path.ends_with(".py") || path.ends_with(".pyi") || path.ends_with(".rs");
    match named {
        Some(m) => m.to_owned(),
        None if core && !dotted => String::new(),
        None => module(path),
    }
}

pub fn module(rel: &str) -> String {
    if let Some(rs) = rel.strip_suffix(".rs") {
        let rs = rs.rsplit_once("src/").map_or(rs, |(_, r)| r);
        let mut parts: Vec<&str> = rs.split('/').collect();
        if matches!(parts.last(), Some(&"mod")) || (parts.len() == 1 && matches!(parts[0], "lib" | "main")) {
            parts.pop();
        }
        return std::iter::once("crate").chain(parts).collect::<Vec<_>>().join(".");
    }
    // A stub (`.pyi`) is named as its module is.
    let m = rel.strip_suffix(".pyi").or_else(|| rel.strip_suffix(".py")).unwrap_or(rel).replace('/', ".");
    m.strip_suffix(".__init__").map(str::to_owned).unwrap_or(m)
}

/// The last segment of `path`: a library document is named as the engine has the file, with `\` on Windows.
pub(crate) fn file_name(path: &str) -> &str {
    path.rsplit(|c| c == '/' || (cfg!(windows) && c == '\\')).next().unwrap_or(path)
}

/// The package relative imports resolve against (`__package__`): a package's own name, else its
/// module's parent.
/// The package of module `m`, the file at `path`: `m` itself for a package's `__init__`, else `m`'s parent.
pub(crate) fn package_of(path: &str, m: &str) -> String {
    let name = file_name(path);
    if name.starts_with("__init__.") { m.to_owned() } else { m.rsplit_once('.').map(|(p, _)| p.to_owned()).unwrap_or_default() }
}

pub fn package(rel: &str) -> String {
    let m = module(rel);
    if rel.ends_with("__init__.py") || rel.ends_with("__init__.pyi") { m } else { m.rsplit_once('.').map(|(p, _)| p.to_owned()).unwrap_or_default() }
}

/// Which of T's rules a kind falls under, by name.
#[derive(Clone, Copy, PartialEq)]
enum Class {
    Other,
    Comment,
    Text,
    Integer,
    Operator,
    FunctionDefinition,
    /// `for` and `with` statements, which an `async` keyword marks too.
    AsyncStatement,
    FunctionItem,
    Attribute,
    String,
}
impl Class {
    fn of(name: &str) -> Self {
        match name {
            "comment" => Self::Comment,
            "identifier" | "dotted_name" | "import_prefix" | "type_identifier" | "field_identifier" | "crate" | "self" | "super" => {
                Self::Text
            }
            "integer" => Self::Integer,
            "binary_operator" | "augmented_assignment" | "comparison_operator" | "boolean_operator" | "unary_operator" => {
                Self::Operator
            }
            "function_definition" => Self::FunctionDefinition,
            "for_statement" | "with_statement" => Self::AsyncStatement,
            "function_item" => Self::FunctionItem,
            "attribute" => Self::Attribute,
            "string" => Self::String,
            _ => Self::Other,
        }
    }
}

/// A batch's dialects by tape tag: a table the tag indexes, since a row's `kind` reads its document's dialect per
/// row (a hash map's probe was a third of that read).
/// Shared by the batches a chunk's batch grows into (`Growth`).
#[derive(Default, Clone)]
pub struct Dialects(Vec<Option<Arc<Dialect>>>);

impl Dialects {
    pub fn get(&self, tag: u8) -> Option<&Dialect> {
        self.0.get(usize::from(tag)).and_then(|d| d.as_deref())
    }
    /// Tag `tag`'s dialect, made on first use.
    fn get_or_new(&mut self, tag: u8) -> StoreResult<&Dialect> {
        let at = usize::from(tag);
        if self.0.len() <= at {
            self.0.resize_with(at + 1, || None);
        }
        if self.0[at].is_none() {
            self.0[at] = Some(Arc::new(Dialect::new(tag)?));
        }
        Ok(self.0[at].as_deref().expect("just made"))
    }
    /// Each dialect with its tag, in tag order.
    pub fn iter(&self) -> impl Iterator<Item = (u8, &Dialect)> {
        self.0.iter().filter_map(|d| d.as_deref()).map(|d| (d.tag, d))
    }
}

impl std::ops::Index<u8> for Dialects {
    type Output = Dialect;
    fn index(&self, tag: u8) -> &Dialect {
        self.get(tag).expect("a document's dialect")
    }
}

/// A dialect's kinds as T's exporter reads them. T's kinds were names, and a grammar gives some names several codes
/// (aliases): the `kind` column holds each name's canonical code (`KindCatalog::kind_id`, what a program's constant
/// lowers to), and a lookup reads the postings of every code of that name.
pub struct Dialect {
    tag: u8,
    family: Family,
    pub catalog: KindCatalog,
    /// Each kind code's name: the grammar's C string, read once (`name` was a `strlen` and a UTF-8 check per node,
    /// 0.9 s of a cold PostHog run in string annotations' host scan alone).
    names: Vec<&'static str>,
    classes: Vec<Class>,
    /// Each kind code's `granules::kind_flags`.
    granule_kinds: Vec<u8>,
    /// Each kind code's `granules::name_flags`: what a granule's name reads, by code, no kind name compared.
    name_kinds: Vec<u32>,
    /// The fields a granule's name reads (`granules::NameField`), their ids found once.
    name_fields: [Option<u16>; granules::NAME_FIELDS.len()],
    operator: Option<u16>,
    /// The `operators` field: a comparison's operator tokens (`a < b <= c`).
    operators: Option<u16>,
    pub canonical: Vector<u16>,
    /// Whether W reads values of the dialect's nodes (its family's `ValueRules::SUPPORTED`): `Extra`'s `value` and
    /// `value_type` are W's for its documents, `core_rr`'s literal values for the others (an `.rerail` file's).
    values: bool,
    /// Its node path tables as its codes (`paths::Codes`, decision 0722).
    pub paths: paths::Codes,
    /// The tables themselves: their labels spell a path (`paths::DocPaths::spell`).
    path_tables: &'static rerail_lang::code_rule_dsl::path_tables::PathTables,
    /// The grammar's token automata: the tokens a named-only tape leaves out, in the gaps between a
    /// parent's stored children (`tree::Tree`'s `token`, `prev_token`; t31).
    grammar: Option<Arc<crate::code_rule_dsl::tape::tokens::TokenGrammar>>,
}
impl Dialect {
    /// The dialect of `tag`, made once per thread: making one walks the grammar's kinds (a millisecond in a debug
    /// build), and a chunk's guests number every host they are made in (`numbering`).
    fn kept(tag: u8) -> StoreResult<std::rc::Rc<Self>> {
        thread_local! {
            static KEPT: std::cell::RefCell<HashMap<u8, std::rc::Rc<Dialect>>> = std::cell::RefCell::new(HashMap::new());
        }
        if let Some(d) = KEPT.with(|k| k.borrow().get(&tag).cloned()) {
            return Ok(d);
        }
        let d = std::rc::Rc::new(Self::new(tag)?);
        KEPT.with(|k| k.borrow_mut().insert(tag, std::rc::Rc::clone(&d)));
        Ok(d)
    }

    pub fn new(tag: u8) -> StoreResult<Self> {
        let dialect = from_tape_tag(tag).ok_or_else(|| StoreError::Invalid(format!("no dialect has tape tag {tag}")))?;
        let catalog = dialect.kinds();
        let values = crate::code_rule_dsl::language::base(crate::code_rule_dsl::language::Family::of(dialect)).reads_values();
        let names: Vec<&'static str> = (0..catalog.kind_count()).map(|k| catalog.kind_name(k as u16).unwrap_or("")).collect();
        let classes = (0..catalog.kind_count()).map(|k| catalog.kind_name(k as u16).map_or(Class::Other, Class::of)).collect();
        let family = Family::of(from_tape_tag(tag).and_then(crate::code_rule_dsl::language::label));
        let granule_kinds = (0..catalog.kind_count()).map(|k| catalog.kind_name(k as u16).map_or(0, |kind| granules::kind_flags(kind) | core_rr::name_flags(family, kind))).collect();
        let name_kinds = (0..catalog.kind_count()).map(|k| catalog.kind_name(k as u16).map_or(0, granules::name_flags)).collect();
        let name_fields = granules::NAME_FIELDS.map(|f| catalog.field_id(f));
        let canonical: Vector<u16> = (0..catalog.kind_count() as u16)
            .map(|k| match catalog.kind_name(k) {
                Some(name) if catalog.kind_is_named(k) => Some(catalog.kind_id(name)).filter(|&c| c != 0).unwrap_or(k),
                _ => k,
            })
            .collect();
        let grammar = crate::code_rule_dsl::tape::tokens::TokenGrammar::of_dialect(dialect);
        let path_tables = crate::code_rule_dsl::language::base(crate::code_rule_dsl::language::Family::of(dialect)).path_tables();
        let paths = paths::Codes::new(path_tables, &names, &|f| catalog.field_id(f), catalog.field_count());
        Ok(Self { tag, family, catalog, names, classes, granule_kinds, name_kinds, name_fields, operator: catalog.field_id("operator"), operators: catalog.field_id("operators"), canonical, values, paths, path_tables, grammar })
    }
    /// What kind code `code` is to the granules (`granules::kind_flags`); ERROR and an unknown code are nothing.
    /// Its language's family (`core_rr::name_flags`' and `literal`'s).
    pub fn family(&self) -> Family {
        self.family
    }
    pub fn granule_kind(&self, code: u16) -> u8 {
        self.granule_kinds.get(usize::from(code)).copied().unwrap_or(0)
    }
    /// Node `id`'s `granules::name_flags`; an unknown code's are none.
    pub(super) fn name_kind(&self, f: FactsIn<'_>, id: u32) -> u32 {
        self.name_kinds.get(usize::from(self.code(f, id))).copied().unwrap_or(0)
    }
    /// The child of `id` in the name field `field` (its id found once, `Dialect::new`).
    pub(super) fn name_field_child(&self, f: FactsIn<'_>, id: u32, field: granules::NameField) -> Option<u32> {
        let field = self.name_fields[field as usize]?;
        f.children(id).iter().copied().find(|&c| f.field(c) == field)
    }
    /// Its family's node path tables (decision 0722): their labels spell a path's steps (`paths::DocPaths::spell`).
    pub fn path_tables(&self) -> &'static rerail_lang::code_rule_dsl::path_tables::PathTables {
        self.path_tables
    }
    /// Field `id`'s name in the grammar (`None` for 0, no field).
    pub fn field_name(&self, id: u16) -> Option<&'static str> {
        self.catalog.field_name(id)
    }
    /// Node `id`'s kind code (ERROR's is `u16::MAX`).
    pub(super) fn code(&self, f: FactsIn<'_>, id: u32) -> u16 {
        kind_code(f.kind(id))
    }
    fn class(&self, f: FactsIn<'_>, id: u32) -> Class {
        self.code_class(self.code(f, id))
    }
    /// Kind code `code`'s class.
    fn code_class(&self, code: u16) -> Class {
        self.classes.get(usize::from(code)).copied().unwrap_or(Class::Other)
    }
    pub fn name(&self, f: FactsIn<'_>, id: u32) -> &'static str {
        self.code_name(self.code(f, id))
    }
    /// Node `q`'s node path table as a parent (`paths::Codes::parent`): `None` where the tables list none (tests'
    /// measures of a step's reads).
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn path_parent(&self, f: FactsIn<'_>, q: u32) -> Option<&paths::ParentCode> {
        self.paths.parent(self.code(f, q))
    }
    /// Kind code `code`'s name; one past the grammar's kinds (ERROR's) is the catalog's.
    fn code_name(&self, code: u16) -> &'static str {
        self.names.get(usize::from(code)).copied().unwrap_or_else(|| self.catalog.kind_name(code).unwrap_or(""))
    }
    /// Node `id`'s kind atom as the `kind` column holds it: its name's canonical code's.
    fn kind(&self, f: FactsIn<'_>, id: u32) -> i64 {
        i64::from(self.kind_of_atom(f.kind(id)))
    }
    /// A node's kind atom (`Facts::kind`) as the `kind` column holds it: its name's canonical code's.
    pub fn kind_of_atom(&self, atom: u32) -> u32 {
        let code = kind_code(atom);
        kind_atom(self.tag, self.canonical.get(usize::from(code)).copied().unwrap_or(code))
    }
    /// A kind atom's name (a token's, `Facts::tokens`).
    pub fn atom_name(&self, atom: u32) -> &'static str {
        self.code_name(crate::code_rule_dsl::facts::core::kind_code(atom))
    }
    /// The child of `id` in field `field`.
    fn field_child(&self, f: FactsIn<'_>, id: u32, field: &str) -> Option<u32> {
        let field = self.catalog.field_id(field)?;
        f.children(id).iter().copied().find(|&c| f.field(c) == field)
    }
    /// A name's dotted text: an identifier's, or an attribute's object's and attribute's joined by a dot (`a.b.c`),
    /// whatever spaces the source has between them. `None` where the object has no name (a call, a subscript).
    fn dotted(&self, f: FactsIn<'_>, id: u32) -> Option<String> {
        match self.class(f, id) {
            Class::Text => Some(f.text(id).to_owned()).filter(|t| !t.contains(['\t', '\n', '\r', '\\'])),
            Class::Attribute => {
                let object = self.dotted(f, self.field_child(f, id, "object")?)?;
                let attribute = self.field_child(f, id, "attribute")?;
                Some(format!("{object}.{}", f.text(attribute)))
            }
            _ => None,
        }
    }
    /// A string literal's prefix (lowercased, `""` for none) and, where it has no interpolation, its content
    /// between the quotes, as written (escapes kept).
    fn string<'f>(&self, f: FactsIn<'f>, id: u32) -> Option<(String, Option<&'f str>)> {
        let children = f.children(id);
        let start = *children.iter().find(|&&c| self.name(f, c) == "string_start")?;
        let end = *children.iter().rev().find(|&&c| self.name(f, c) == "string_end")?;
        let opening = f.text(start);
        let prefix = opening.trim_end_matches(['"', '\'']).to_lowercase();
        let interpolated = children.iter().any(|&c| self.name(f, c) == "interpolation");
        let whole = f.text(id);
        let content = (!interpolated && whole.len() >= opening.len() + f.text(end).len()).then(|| &whole[opening.len()..whole.len() - f.text(end).len()]);
        Some((prefix, content))
    }
}

/// A document's nodes, numbered in preorder: its named nodes other than comments (T's), or every named node
/// (`core.rerail`'s).
/// Which place a projection's node's is, as its tape's index reads it (`Projected::idx`; `ViewDoc::place`'s numbers).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum PlaceAmong {
    /// Among its parent's named children (core.rerail's shape).
    Named = rerail_clif::view_reads::PLACE_NAMED,
    /// Among its parent's named children that are no comment (T's shape, which numbers no comment).
    PastComments = rerail_clif::view_reads::PLACE_PAST_COMMENTS,
}

/// The positions with `text` (the `text` view's rows after its nodes'): every token's where a rule reads a token's
/// text (`Projection::token_text`), the source's and each line's where one reads theirs (`Projection::wants_span_text`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextSpans {
    pub tokens: bool,
    pub source: bool,
    pub lines: bool,
}

pub struct Projected {
    pub module: Option<crate::code_rule_dsl::module_path::ModulePath>,
    /// Its entry for the views' reads (`ViewDoc`, decision 0353 step 4), in its block from the start: its key, the
    /// key of the file it is part of and its tag are read there (`key`, `file`), the one place the kernels read
    /// them too; the rest is written on the first read through the views (`view_docs::ViewEntry::new`).
    entry: cells::Desc<rerail_clif::view_reads::ViewDoc>,
    /// What the entry's runs point at that it made itself (a guest's placed spans), made with the rest of it.
    filled: OnceLock<view_docs::Filled>,
    pub facts: Arc<Facts>,
    /// The cache its 16z tape's blocks are decoded into: its batch's (`Growth::cache`), the block the device's reads
    /// share; its own where it is projected alone (`new`). Every read of its nodes names it (`f`).
    cache: Option<Arc<ZCache>>,
    /// The tape nodes it numbers, its nodes and tokens, as a rank index (`ranks::Ranks`, decision 0353 step 2): a
    /// node's local id is its rank among the nodes. In its batch's block (decision 0289 §3), which the device reads.
    ranks: ranks::Ranks,
    /// The tape's rows' derived columns (`tape_rows::Derived`), each made on its first read.
    pub(super) derived: tape_rows::Derived,
    /// Which place a node's is (`idx`): among its named siblings, or among those that are no comment (T's shape
    /// numbers no comment).
    place: PlaceAmong,
    /// Walked by anchors: an outermost anchor hangs from the root, which is not its tape parent, so a walk's parent
    /// is not always the tape's (a sibling is then read off the tape, `prev_sibling`).
    anchored: bool,
    /// `core.rerail`'s lines and spans; `None` in T's shape.
    pub extra: Option<Box<Locs>>,
    /// Node and token ids are their tape positions (`NodeIds::Tape`): no granule table, and spans in their top slots.
    tape: bool,
    /// Under tape ids, the granules node paths are read by (`path_table`, decision 0722): numbered when a path is first
    /// asked for, never the ids'.
    path_granules: OnceLock<(granules::PathCut, granules::Texts)>,
    /// Its node paths over those granules (`paths::DocPaths`, TS-001): made the first time a path is asked.
    doc_paths: OnceLock<Option<paths::DocPaths>>,
    /// Its nodes' cells' base in its growth plus one (decision 0724 §9: a node's or a token's cell is its document's
    /// base and its tape position, `global`), set where its batch's cells are based (`set_cells`); 0: its ids keyed.
    cells: std::sync::atomic::AtomicU32,
    /// Its positions with `text` (`View::Text`); its nodes with text are `Item::Text`'s.
    text_spans: TextSpans,
    /// Each term of its tape's index (`DocIndex::term`): its text's atom, interned at the first read of a leaf of it
    /// (`u32::MAX` before), so every other leaf of the term reads it with no hash of its text (decision 0656 step 4).
    term_atoms: OnceLock<Box<[std::sync::atomic::AtomicU32]>>,
}


use granules::INDEX_BITS;
pub use ranks::Item;

/// A walked node's or token's id (`node_ids`, `token_ids`): under tape ids its cell where the cells are based
/// (`cells`: the base and tape position `x`), else `key` (the document's key above 0) and its low bits.
#[inline]
fn cell_or_keyed(tape: bool, cells: Option<u32>, key: i64, x: u32, low: u32) -> i64 {
    match cells {
        Some(b) if tape => i64::from(b + x),
        _ => key | i64::from(if tape { x } else { low }),
    }
}

/// How a node id's low 32 bits are numbered (`RERAIL_NODE_IDS`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NodeIds {
    /// The node's preorder index among the projection's nodes (`preorder`), to compare.
    Preorder,
    /// The node's position on its document's tape (`tape`): a view reads the node there with no select of a rank, and
    /// an id is a rank's test away from its row. Tokens are their tape positions too; spans keep their top slots
    /// (`granules::span_low`). The default (decision 0724 §1: a node id is its tape position).
    Tape,
}

/// This process's `NodeIds`.
pub fn node_ids() -> NodeIds {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| match crate::code_rule_dsl::logic::profile::var("RERAIL_NODE_IDS").as_deref() {
        Ok("preorder") => NodeIds::Preorder,
        _ => NodeIds::Tape,
    })
}

/// How an output shows a node id's low 32 bits: its tape position (or preorder index).
pub fn shown_local(low: i64) -> String {
    low.to_string()
}

/// A document's lines, and its spans past its nodes (`Shape::Core`'s): from local id `len()`, its anonymous tokens
/// (`tokens` of them, in preorder), then its whole text, then each line. Not `Extra`'s spans (`SPAN`), which the
/// relations core.rerail's programs read beyond T's are made over.
pub struct Locs {
    /// The facts' lines (`Facts::lines`): the one definition of a place, the language's (decision 0612).
    lines: Arc<crate::code_rule_dsl::lines::LineTable>,
    pub tokens: u32,
    /// Each node's end point (`end_point`, where a program reads it): a zero-width span at its end offset, after the
    /// lines, one per node in local order. 0 where no program reads them.
    pub ends: u32,
    /// The whole source and its lines follow the tokens, implicit (`Projected::span`): a guest has none of its own.
    own_text: bool,
    /// A guest's host lines and placement: its places are the host's (decision 0055). A guest has no source-text
    /// spans of its own (`source`, `src_line`): those are its file's.
    host: Option<(Arc<crate::code_rule_dsl::lines::LineTable>, Placement)>,
}

impl Locs {
    /// The document's spans past its nodes: its tokens, then (its own text) the whole source and each line.
    fn positions(&self) -> u32 { self.ends_from() + self.ends }
    /// The first end point's position: past the tokens, the whole source and the lines.
    fn ends_from(&self) -> u32 { self.tokens + if self.own_text { 1 + self.lines.count() as u32 } else { 0 } }
    /// The lines its places are read in: its host's for a guest, else its own (`ViewRow::lines`).
    pub(super) fn place_lines(&self) -> &Arc<crate::code_rule_dsl::lines::LineTable> {
        self.host.as_ref().map_or(&self.lines, |(lines, _)| lines)
    }
    /// A span's first line, last line and start column, in its file.
    fn place(&self, span: [u32; 2]) -> (u32, u32, u32) {
        match &self.host {
            Some((lines, place)) => lines.place(place.host(span)),
            None => self.lines.place(span),
        }
    }
    /// The file line of this document's line `l`.
    fn file_line(&self, l: u32) -> u32 {
        match &self.host {
            Some((lines, place)) => {
                let at = self.lines.start((l as usize).clamp(1, self.lines.count()) - 1) as u32;
                lines.line(place.host([at, at])[0] as usize) as u32 + 1
            }
            None => l,
        }
    }
}


/// `tape` read in its batch, whose cache is `cache` (`TapeDoc::in_batch`): as it is where none is needed.
fn in_batch(tape: &crate::code_rule_dsl::tape::TapeDoc, cache: Option<&Arc<ZCache>>) -> crate::code_rule_dsl::tape::TapeDoc {
    match cache {
        Some(c) => tape.in_batch(c),
        None => tape.clone(),
    }
}

/// A cache for one document's 16z blocks, where it is projected alone (`Projected::new`: a batch of its own).
fn alone_cache(facts: &Facts) -> Option<Arc<ZCache>> {
    facts.z_tape().map(|t| Arc::new(ZCache::of([t])))
}

/// The cache a batch's documents' 16z blocks are decoded into: `prior`, a batch it grows from's, where its entries
/// hold every new document's blocks, else one made for them all (in the device's memory where there is a device,
/// so the device's reads share it, `device_chunk`).
fn batch_cache<'a>(prior: Option<&Arc<ZCache>>, tapes: impl IntoIterator<Item = &'a rerail_tape_format::f16::Tape16Z> + Clone) -> Option<Arc<ZCache>> {
    let (blocks, entry) = tapes.clone().into_iter().fold((0, 0), |(b, e), t| (b + t.block_count(), e.max(t.entry_size())));
    if blocks == 0 {
        return prior.cloned();
    }
    if let Some(prior) = prior.filter(|c| c.entry_size() >= entry) {
        return Some(Arc::clone(prior));
    }
    // Its entries hold the prior batch's documents' blocks too: the device reads them all through this one.
    let entry = entry.max(prior.map_or(0, |c| c.entry_size()));
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    {
        Some(Arc::new(device_chunk::batch_cache(blocks, entry)))
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
    {
        Some(Arc::new(ZCache::host(blocks, entry)))
    }
}

impl Projected {
    /// Its dialect's tape tag: its tape's own (`Facts::tag`).
    pub fn tag(&self) -> u8 {
        self.facts.tag
    }
    /// Its document's key: an id's high 32 bits, its entry's (`ViewDoc::key`).
    pub fn key(&self) -> u32 {
        self.entry.key
    }
    /// The key of the file it is part of (decision 0431 §4): its own, or a program's file's (`Guest::file`). Its
    /// `docof`; its nodes keep its own key, which hiding reads. Its entry's (`ViewDoc::file`).
    pub fn file(&self) -> u32 {
        self.entry.file
    }
    /// Sets the file it is part of (`file`), before it is read.
    pub fn set_file(&mut self, file: u32) {
        // SAFETY: the entry is this projection's, and `&mut self` has no reader.
        unsafe { (*self.entry.as_ptr()).file = file };
    }
    /// Its entry, made whole on the first ask (`view_docs::ViewEntry::new`), and what it made itself.
    pub(super) fn entry(&self) -> (&cells::Desc<rerail_clif::view_reads::ViewDoc>, &OnceLock<view_docs::Filled>) {
        (&self.entry, &self.filled)
    }
    /// Document `key`'s projection in `shape`; `dialect` is its facts' (`None` for a text-only document, which has no
    /// node). A `withheld` document (`core.rerail`: one that does not parse) has no nodes and no spans: no facts. A guest's
    /// nodes are its root's subtree, placed in its host's lines (`host`).
    /// Its arrays are in a block of its own; a batch's documents' are in the batch's (`narrowed`).
    pub fn new(key: u32, facts: Arc<Facts>, dialect: Option<&Dialect>, shape: Shape, withheld: bool, guest: Option<(&Guest, Arc<crate::code_rule_dsl::lines::LineTable>)>) -> Self {
        let block = cells::block(Self::bytes(&facts));
        let cache = alone_cache(&facts);
        Self::narrowed(key, facts, dialect, shape, withheld, guest, None, shape == Shape::Core, None, &block, cache)
    }
    /// `new`, narrowed to `anchors` (`narrowed`): the root and each outermost anchor's subtree.
    pub fn anchored(key: u32, facts: Arc<Facts>, dialect: Option<&Dialect>, shape: Shape, anchors: &BTreeSet<String>) -> Self {
        let block = cells::block(Self::bytes(&facts));
        let cache = alone_cache(&facts);
        Self::narrowed(key, facts, dialect, shape, false, None, Some(anchors), shape == Shape::Core, None, &block, cache)
    }

    /// Its facts, read through its batch's cache (`FactsIn`).
    #[inline]
    pub fn f(&self) -> FactsIn<'_> {
        self.facts.read_in(self.cache.as_deref())
    }
    /// The cache its 16z tape's blocks are decoded into, where it has one.
    pub fn cache(&self) -> Option<&Arc<ZCache>> {
        self.cache.as_ref()
    }

    /// What a projection's arrays can take in a block: `core`, `local`, `up`, `low`, the ordinals and the fielded
    /// nodes, none longer than the tape, with room for alignment.
    pub fn bytes(facts: &Facts) -> usize {
        Self::bytes_of(facts_size(facts))
    }

    /// `bytes` of facts of size `size` (`FactsSize`), before they are built.
    pub fn bytes_of(size: FactsSize) -> usize {
        // The views' entry and its codes' tables too (`view_docs::ViewEntry`): kind, field and name atoms, a u32 each.
        6 * 4 * size[0] as usize + 6 * 16 + 12 * size[1] as usize + 256
    }

    /// As `new`, but with `anchors` (`Projection::node_anchors`) a file's nodes are its root and the subtrees of the
    /// nodes of those kinds, found by the kind postings: no other node is walked. An anchor below no other is its
    /// root's child here; the program reads no node outside the subtrees, nor an anchor's parent or place among its
    /// siblings, and its node ids stay inside its phase.
    #[allow(clippy::too_many_arguments)]
    /// `token_order`: its token order's items (`ranks::Marks::token_order`) are marked, where a program reads
    /// `first_token`, `last_token`, `token_before` or `token_after` (`tokens::VIEWS`). `text`: where a program reads
    /// `text`, which nodes have it (`Item::Text`, `core_rr::TextRows`) and which positions.
    #[allow(clippy::too_many_arguments)]
    pub fn narrowed(key: u32, facts: Arc<Facts>, dialect: Option<&Dialect>, shape: Shape, withheld: bool, guest: Option<(&Guest, Arc<crate::code_rule_dsl::lines::LineTable>)>, anchors: Option<&BTreeSet<String>>, token_order: bool, text: Option<(Option<&core_rr::TextRows>, TextSpans)>, block: &Arc<Block>, cache: Option<Arc<ZCache>>) -> Self {
        let identity_span = crate::code_rule_dsl::logic::profile::span(|| "identity maps".into());
        // A document made when first read (`Pending`), after its batch's cache was sized, whose blocks its entries do
        // not hold: read in a batch of its own.
        let cache = cache.filter(|c| facts.z_tape().is_none_or(|t| c.entry_size() >= t.entry_size())).or_else(|| alone_cache(&facts));
        let f = facts.read_in(cache.as_deref());
        let (first, last) = match guest {
            Some((g, _)) => (g.root, if (g.root as usize) < f.len() { f.subtree_end(g.root) } else { g.root + 1 }.max(g.root + 1)),
            None => (0, f.len() as u32),
        };
        let end = if withheld { first } else { last.min(f.len() as u32) };
        // The id ranges walked: the document's, or (`anchors`) its root's and each outermost anchor's subtree.
        let ranges: Vec<(u32, u32)> = match (anchors, dialect) {
            (Some(kinds), Some(dialect)) if guest.is_none() && first < end => {
                let mut starts: Vector<u32> = f.kinds().into_iter().filter(|&k| kinds.contains(dialect.atom_name(k))).flat_map(|k| f.of_kind(k)).collect();
                starts.sort_unstable();
                let mut out = vec![(first, first + 1)];
                for a in starts {
                    let b = if (a as usize) < f.len() { f.subtree_end(a) } else { a + 1 }.max(a + 1).min(end);
                    match out.last_mut() {
                        Some(last) if a < last.1 => last.1 = last.1.max(b),
                        _ => out.push((a, b)),
                    }
                }
                out
            }
            _ => vec![(first, end)],
        };
        // The walk: which tape nodes the projection numbers, marked in its rank index (`ranks`) in the block. A node's
        // local id is its rank among them, in preorder.
        let core_tokens = shape == Shape::Core && dialect.is_some() && !withheld;
        // Walked by anchors, the root's tokens (below) lie anywhere in the document, past the last anchored subtree
        // too: the index then reaches the document's end.
        let root_tokens = ranges.len() > 1 && core_tokens && f.named(first);
        let (lo, hi) = (ranges.first().map_or(first, |r| r.0), if root_tokens { end } else { ranges.last().map_or(first, |r| r.1) }.max(first + 1));
        let ranks = ranks::Ranks::build(block, lo, hi, |marks| {
            if withheld {
                return;
            }
            // Walked by anchors, the root's own range is the root alone: its tokens between the anchored subtrees (a
            // `;` between two statements) are in no range, yet are tokens of an included node, as `Projected::span`
            // reads them.
            if root_tokens {
                let outside = |c: u32| !ranges.iter().any(|&(a, b)| a <= c && c < b);
                for c in f.children(first) {
                    if !f.named(c) && outside(c) {
                        marks.mark(Item::Op, c);
                        if f.end(c) > f.start(c) {
                            marks.mark(Item::Token, c);
                        }
                    }
                }
            }

            let mut n = 0usize;
            // Cache per-code flags/kind/field once per (CodeTable, tag, dialect, shape) per run (decision 0442:
            // run-local via `profile::shared`) instead of rebuilding ~2,000 entries on every document projection.
            // bit 0 = named, bit 1 = skip (comment in Shape::T), bit 2 = spread.
            #[derive(Default)]
            struct SharedCodeInfo(std::sync::RwLock<rustc_hash::FxHashMap<(usize, u8, usize, u8), Arc<[(u8, u16, u16)]>>>);
            let code_info: Arc<[(u8, u16, u16)]> = {
                let key = (
                    f.code_table_key(),
                    f.tag,
                    dialect.map_or(0usize, |d| d as *const Dialect as usize),
                    u8::from(shape == Shape::T),
                );
                let shared = crate::code_rule_dsl::logic::profile::shared::<SharedCodeInfo>();
                let hit = shared.0.read().unwrap_or_else(|e| e.into_inner()).get(&key).cloned();
                if let Some(table) = hit {
                    table
                } else {
                    let nc = f.code_count();
                    let mut table: Vec<(u8, u16, u16)> = Vec::with_capacity(nc);
                    for tc in 0..nc as u32 {
                        let named = f.code_flags(tc) & 1 != 0;
                        if !named {
                            table.push((0, 0, 0));
                        } else {
                            let (atom, field) = f.code_entry(tc);
                            let kind = kind_code(atom);
                            let mut flags = 1u8;
                            if dialect.is_none_or(|d| shape == Shape::T && d.code_class(kind) == Class::Comment) {
                                flags |= 2;
                            }
                            if dialect.is_some_and(|d| d.granule_kind(kind) & granules::SPREAD != 0) {
                                flags |= 4;
                            }
                            table.push((flags, kind, field));
                        }
                    }
                    let arc: Arc<[(u8, u16, u16)]> = Arc::from(table);
                    shared.0.write().unwrap_or_else(|e| e.into_inner()).entry(key).or_insert_with(|| Arc::clone(&arc));
                    arc
                }
            };
            // The numbered nodes on the walk's path, each with whether a numbered direct child of it was marked yet (a
            // later one is after a sibling: `next_sibling`'s rows), its kind's code and its field (`text`'s gate reads
            // a node's parent's). A node's tape parent comes with the walk, so the path is popped down to it, with no
            // subtree's end read: a node above it on the path is closed.
            let mut open: Vec<(u32, bool, u16, u16)> = Vec::with_capacity(64);
            let full_doc = ranges.len() == 1 && ranges[0] == (0, f.len() as u32);
            if full_doc {
                f.preorder_all_visit(|id, tape_code, tstart, tstop, tpar| {
                    let above = (tpar != crate::code_rule_dsl::facts::core::NONE).then_some(tpar);
                    let (flags, kind, field) = code_info[tape_code as usize];
                    if flags & 1 == 0 {
                        if core_tokens && above.is_some_and(|q| marks.has(Item::Node, q)) {
                            marks.mark(Item::Op, id);
                            if tstop > tstart {
                                marks.mark(Item::Token, id);
                            }
                        }
                        return;
                    }
                    if flags & 2 != 0 {
                        return;
                    }
                    let rooted = match above {
                        _ if id == first => false,
                        None => false,
                        Some(q) if marks.has(Item::Node, q) => true,
                        Some(_) => return,
                    };
                    if !rooted && n != 0 {
                        return;
                    }
                    marks.mark(Item::Node, id);
                    if n != 0 && field != 0 {
                        marks.mark(Item::Field, id);
                    }
                    if id == 0 {
                        marks.mark(Item::Child, id);
                    }
                    let mut parent = None;
                    if let Some(q) = above.filter(|&q| marks.has(Item::Node, q)) {
                        marks.mark(Item::Child, id);
                        while open.last().is_some_and(|&(x, ..)| x != q) {
                            open.pop();
                        }
                        if let Some(top) = open.last_mut() {
                            if top.1 {
                                marks.mark(Item::Sibling, id);
                            }
                            top.1 = true;
                            parent = Some((top.2, top.3));
                        }
                    }
                    let mut code = 0;
                    if let Some(d) = dialect {
                        code = kind;
                        if flags & 4 != 0 {
                            marks.mark(Item::Spread, id);
                        }
                        if let Some((Some(rows), _)) = text {
                            let parent = || parent.or_else(|| above.map(|q| (d.code(f, q), f.field(q))));
                            if rows.has(f, d, id, code, field, parent) {
                                marks.mark(Item::Text, id);
                            }
                        }
                    }
                    open.push((id, false, code, field));
                    n += 1;
                });
            } else {
                for (id, above) in ranges.iter().flat_map(|&(a, b)| f.with_parents(a, b)) {
                    let tape_code = f.code(id);
                    let (flags, kind, field) = code_info[tape_code as usize];
                    if flags & 1 == 0 {
                        // A token (`Facts::tokens`) of an included node: its span is made on first read (`Projected::span`).
                        // Any anonymous child of one, zero-width too, is one of `op`'s rows.
                        if core_tokens && above.is_some_and(|q| marks.has(Item::Node, q)) {
                            marks.mark(Item::Op, id);
                            if f.end(id) > f.start(id) {
                                marks.mark(Item::Token, id);
                            }
                        }
                        continue;
                    }
                    if flags & 2 != 0 {
                        continue;
                    }
                    // T walks named children from the root: a node under one left out is not reached.
                    let rooted = match above {
                        _ if id == first => false,
                        None => false,
                        Some(q) if marks.has(Item::Node, q) => true,
                        // An outermost anchor's parent is left out: it hangs from the root.
                        Some(_) if ranges.len() > 1 && ranges.iter().any(|&(a, _)| a == id) => true,
                        Some(_) => continue,
                    };
                    if !rooted && n != 0 {
                        continue;
                    }
                    marks.mark(Item::Node, id);
                    // An outermost anchor: the root's child in the projection (its tape parent the root, or left out).
                    if ranges.len() > 1 && id != first && ranges.binary_search_by_key(&id, |r| r.0).is_ok() {
                        marks.mark(Item::Anchor, id);
                    }
                    if n != 0 && field != 0 {
                        marks.mark(Item::Field, id);
                    }
                    // A direct child of a numbered node: its parent is on the path. An anchor that hangs from the root is no
                    // child of it, and leaves the path as it is (what it closes, the next child of an open node pops).
                    if id == 0 {
                        marks.mark(Item::Child, id);
                    }
                    let mut parent = None;
                    if let Some(q) = above.filter(|&q| marks.has(Item::Node, q)) {
                        marks.mark(Item::Child, id);
                        while open.last().is_some_and(|&(x, ..)| x != q) {
                            open.pop();
                        }
                        if let Some(top) = open.last_mut() {
                            if top.1 {
                                marks.mark(Item::Sibling, id);
                            }
                            top.1 = true;
                            parent = Some((top.2, top.3));
                        }
                    }
                    // Its kind's code, read once for the marks below.
                    let mut code = 0;
                    if let Some(d) = dialect {
                        code = kind;
                        if flags & 4 != 0 {
                            marks.mark(Item::Spread, id);
                        }
                        if let Some((Some(rows), _)) = text {
                            // Its parent's code and field off the path; a parent the projection leaves out (an anchor's), read.
                            let parent = || parent.or_else(|| above.map(|q| (d.code(f, q), f.field(q))));
                            if rows.has(f, d, id, code, field, parent) {
                                marks.mark(Item::Text, id);
                            }
                        }
                    }
                    open.push((id, false, code, field));
                    n += 1;
                }
            }
            // The token order: the lexemes are the tokens and the named leaves with text that are no comment.
            if let Some(dialect) = dialect.filter(|_| token_order && core_tokens) {
                marks.token_order(
                    |x| f.subtree_end(x) == x + 1 && f.end(x) > f.start(x) && dialect.granule_kind(dialect.code(f, x)) & granules::COMMENT == 0,
                    |x| f.subtree_end(x),
                );
            }
        });
        let tokens = ranks.count(Item::Token);
        let file = Guest::file_key(guest.as_ref().map(|(g, _)| g.of()), key);
        let entry = cells::Desc::<rerail_clif::view_reads::ViewDoc>::new(block);
        // SAFETY: the entry just made, this projection's alone.
        unsafe {
            let d = entry.as_ptr();
            ((*d).key, (*d).file, (*d).tag) = (key, file, u32::from(f.tag));
        }
        let mut p = Projected {
            module: None,
            entry,
            filled: OnceLock::new(),
            ranks,
            derived: tape_rows::Derived::default(),
            place: if shape == Shape::T { PlaceAmong::PastComments } else { PlaceAmong::Named },
            anchored: ranges.len() > 1,
            extra: None,
            tape: node_ids() == NodeIds::Tape,
            path_granules: OnceLock::new(),
            doc_paths: OnceLock::new(),
            cells: std::sync::atomic::AtomicU32::new(0),
            facts: Arc::clone(&facts),
            cache: cache.clone(),
            text_spans: if shape == Shape::Core { text.map(|(_, spans)| spans).unwrap_or_default() } else { TextSpans::default() },
            term_atoms: OnceLock::new(),
        };
        drop(identity_span);
        if shape == Shape::Core {
            let lines = Arc::clone(&f.lines);
            // Raw file text remains valid when its tree is withheld. Guests have no own text spans.
            let own_text = guest.is_none();
            let host = guest.filter(|(g, _)| matches!(g.made, Made::Host | Made::File)).map(|(g, lines)| (lines, g.in_file.clone()));
            p.extra = Some(Box::new(Locs { lines, tokens, ends: 0, own_text, host }));
        }
        p
    }
    /// The tape node of local id `local` (a select of the rank index).
    #[inline]
    #[cfg_attr(feature = "tape-reads", track_caller)]
    /// `node`, its group found from `hint` (`Ranks::select_near`): probes in key order.
    pub fn node_near(&self, local: u32, hint: &mut u32) -> u32 {
        let _kind = rerail_prof::work::doing(rerail_prof::work::NODE);
        self.ranks.select_near(Item::Node, local, hint).expect("a local id of the projection")
    }
    pub fn node(&self, local: u32) -> u32 {
        self.ranks.select(Item::Node, local).expect("a local id of the projection")
    }
    /// The local id of tape node `id`, `NONE` for one the projection leaves out.
    #[inline]
    pub fn local_of_node(&self, id: u32) -> u32 {
        self.ranks.local(Item::Node, id).unwrap_or(NONE)
    }
    /// Every node, in preorder: `(local id, tape node)`.
    pub fn nodes(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        self.ranks.iter(Item::Node)
    }
    /// Every node, in preorder, with its parent (`parent`): `(local id, tape node, parent's local id)`, the root's
    /// `NONE`. One pass that keeps the open subtrees, so no parent is read off the tape: a node's parent is the
    /// nearest included node whose subtree holds it (an anchor's, the root).
    pub fn walk(&self) -> impl Iterator<Item = (u32, u32, u32)> + '_ {
        self.walk_up().map(|(l, x, up)| (l, x, up.map_or(NONE, |(q, _)| q)))
    }
    /// `walk`, with the parent's tape node: `(local id, tape node, (parent's local id, its tape node))`.
    pub fn walk_up(&self) -> impl Iterator<Item = (u32, u32, Option<(u32, u32)>)> + '_ {
        let mut open: Vec<(u32, u32, u32)> = Vec::new();
        self.ranks.iter(Item::Node).map(move |(l, x)| {
            while open.last().is_some_and(|&(_, _, end)| end <= x) {
                open.pop();
            }
            let parent = open.last().map(|&(q, qx, _)| (q, qx));
            open.push((l, x, self.f().subtree_end(x)));
            (l, x, parent)
        })
    }
    /// Every node's and span's byte span, in local order (`span`): the nodes in one pass of the index, then the spans
    /// past them (tokens, the text, lines, end points). No select a node.
    pub fn spans(&self) -> impl Iterator<Item = (u32, [u32; 2])> + '_ {
        let f = self.f();
        self.nodes().map(move |(l, x)| (l, [f.start(x), f.end(x)])).chain((self.len()..self.locs()).map(|l| (l, self.span(l))))
    }
    /// The block the projection's cells are in.
    pub fn block(&self) -> &Arc<Block> {
        self.ranks.block()
    }
    /// The rank index of the tape nodes it numbers.
    pub fn ranks(&self) -> &ranks::Ranks {
        &self.ranks
    }
    /// Local id `local`'s parent, as a local id: its tape parent's, or the root's for an anchor of a narrowed
    /// projection (`narrowed`), whose parent is left out; `NONE` for the root.
    #[inline]
    #[cfg_attr(feature = "tape-reads", track_caller)]
    pub fn parent(&self, local: usize) -> u32 {
        if local == 0 {
            return NONE;
        }
        self.parent_of_node(self.node(local as u32))
    }
    /// The parent's local id of the node at tape node `x` (a node of the projection, not its root): its tape parent,
    /// else its document's root.
    pub fn parent_of_node(&self, x: u32) -> u32 {
        match self.f().parent(x).map_or(NONE, |q| self.local_of_node(q)) {
            NONE => 0,
            p => p,
        }
    }
    /// Local id `local`'s place among its parent's children (`child`'s `i`). The tape holds no sibling's place, and
    /// hops along the siblings are as many as they are (a module's statements: a probe for each of them would be
    /// quadratic), so a read reads its tape's auxiliary index (decision 0656 step 4: the last every-8th named sibling,
    /// then at most 7 named steps; past comments for T's shape), as the device's reads do (`tape_place`,
    /// `tape_place_past_comments`). An outermost anchor's parent is the root, whose children are the anchors: its place
    /// is its rank among them (`Item::Anchor`). A scan carries the place in its walk (`places`).
    #[inline]
    pub fn idx(&self, local: usize) -> u32 {
        if local == 0 {
            return 0;
        }
        let x = self.node(local as u32);
        if self.anchored && self.ranks.is(Item::Anchor, x) {
            return self.ranks.rank(Item::Anchor, x);
        }
        match self.place {
            PlaceAmong::Named => self.f().place(x),
            PlaceAmong::PastComments => self.f().place_past_comments(x),
        }
    }
    /// Which place a node's is (`ViewDoc::place`).
    pub fn place_kind(&self) -> PlaceAmong {
        self.place
    }
    /// Whether this projection narrowed its nodes to anchored subtrees (`node_anchors: Some(...)`).
    #[inline]
    pub fn is_anchored(&self) -> bool {
        self.anchored
    }
    /// Every node in preorder with its place among its parent's children and its depth (`idx`, `depth`), carried in
    /// one walk of the open subtrees: `(local id, place, depth)`.
    pub fn places(&self) -> impl Iterator<Item = (u32, u32, u32)> + '_ {
        let mut open: Vec<(u32, u32)> = Vec::new();
        self.ranks.iter(Item::Node).map(move |(l, x)| {
            while open.last().is_some_and(|&(end, _)| end <= x) {
                open.pop();
            }
            let depth = open.len() as u32;
            let idx = open.last_mut().map_or(0, |o| {
                o.1 += 1;
                o.1 - 1
            });
            open.push((self.f().subtree_end(x), 0));
            (l, idx, depth)
        })
    }
    /// The nodes under local id `local`: those of its tape subtree, by rank.
    #[inline]
    pub fn size(&self, local: usize) -> u32 {
        let id = self.node(local as u32);
        self.ranks.rank(Item::Node, self.f().subtree_end(id)) - local as u32 - 1
    }
    /// Local id `local`'s numbered sibling before it (`next_sibling(a, local)`'s `a`): the tape node before it is in
    /// its previous tape sibling's subtree, climbed to that sibling, and past siblings left out. Only for a node after
    /// a sibling (`Item::Sibling`), which has one.
    pub fn prev_sibling(&self, local: u32) -> Option<u32> {
        let x = self.node(local);
        if !self.ranks.is(Item::Sibling, x) {
            return None;
        }
        let q = self.f().parent(x)?;
        let mut c = x - 1;
        loop {
            while let Some(up) = self.f().parent(c)
                && up != q
            {
                c = up;
            }
            if self.ranks.is(Item::Node, c) {
                return Some(self.ranks.rank(Item::Node, c));
            }
            c -= 1;
        }
    }
    /// Local id `local`'s numbered sibling after it (`next_sibling(local, b)`'s `b`): the tape's siblings after its
    /// subtree, those left out hopped. A node whose tape parent is not numbered has none.
    pub fn next_sibling(&self, local: u32) -> Option<u32> {
        let x = self.node(local);
        let q = self.f().parent(x).filter(|&q| self.ranks.is(Item::Node, q))?;
        let end = self.f().subtree_end(q);
        let mut s = self.f().subtree_end(x);
        while s < end {
            if self.ranks.is(Item::Node, s) {
                return Some(self.ranks.rank(Item::Node, s));
            }
            s = self.f().subtree_end(s);
        }
        None
    }
    /// The tokens (`op`'s rows): the anonymous children with text of the included nodes.
    pub fn tokens(&self) -> u32 {
        self.ranks.count(Item::Token)
    }
    /// The nodes after a sibling (`next_sibling`'s rows).
    pub fn after_siblings(&self) -> u32 {
        self.ranks.count(Item::Sibling)
    }
    /// The spread nodes (`spread`'s rows).
    pub fn spreads(&self) -> u32 {
        self.ranks.count(Item::Spread)
    }
    /// `op`'s rows: the numbered nodes' anonymous children (`Item::Op`).
    pub fn ops(&self) -> u32 {
        self.ranks.count(Item::Op)
    }
    /// The nodes with a numbered tape parent, and the root (`Item::Child`: `structural_before`'s rows).
    pub fn parented(&self) -> u32 {
        self.ranks.count(Item::Child)
    }
    /// `text`'s rows (`View::Text`): its nodes with text (`Item::Text`), then its positions with text (`TextSpans`):
    /// its tokens, its source, its lines, in their order among the positions.
    pub fn text_rows(&self) -> u32 {
        let Some(x) = self.extra.as_ref() else { return self.ranks.count(Item::Text) };
        let (t, own) = (self.text_spans, x.own_text);
        self.ranks.count(Item::Text) + if t.tokens { x.tokens } else { 0 } + u32::from(t.source && own) + if t.lines && own { x.lines.count() as u32 } else { 0 }
    }
    /// `text`'s rows' counts as the views' reads take them (`ViewDoc::text_nodes`): its nodes with text, its tokens
    /// with text (every token or none), and 1 where its source has a row; its lines after (`text_local`).
    pub fn text_counts(&self) -> [u32; 3] {
        let nodes = self.ranks.count(Item::Text);
        let Some(x) = self.extra.as_ref() else { return [nodes, 0, 0] };
        let t = self.text_spans;
        [nodes, if t.tokens { x.tokens } else { 0 }, u32::from(t.source)]
    }
    /// `text`'s row `i`: its local id, and a node's tape node (`NONE` for a position).
    pub fn text_local(&self, i: u32) -> (u32, u32) {
        let nodes = self.ranks.count(Item::Text);
        if i < nodes {
            let x = self.ranks.select(Item::Text, i).expect("a node with text");
            return (self.ranks.rank(Item::Node, x), x);
        }
        let x = self.extra.as_ref().expect("a position with text");
        let (t, mut k) = (self.text_spans, i - nodes);
        if t.tokens {
            if k < x.tokens {
                return (self.len() + k, NONE);
            }
            k -= x.tokens;
        }
        // The source, then a line (1-based: the source's position and one).
        let line = if t.source { k } else { k + 1 };
        (self.len() + x.tokens + line, NONE)
    }
    /// `each` local id and tape node (`NONE` for a position) of `text`'s rows whose text is `t`, in row order: the
    /// rows `text` read by its string answers. A node's text is its span, so a node with text `t` starts where `t`
    /// occurs in the source and is `t`'s length long; tape nodes start in preorder at nondecreasing offsets, so those
    /// starting at an occurrence are one run, found by a binary search on their starts (`reads::start`). The
    /// document's other text rows are not read. Its positions (tokens, its source, its lines) are compared one by one.
    pub fn text_rows_of(&self, t: &[u8], each: impl FnMut(u32, u32)) {
        let mut needle = rerail_tape_format::doc_index::TextNeedle::new(t);
        self.text_rows_of_with(&mut needle, None, each);
    }
    /// Like `text_rows_of`, reusing a caller-owned `TextNeedle` and optional `first_hit` offset from
    /// `DocIndex::find_text_with` so neither the finder setup nor `source[..first_hit]` is repeated.
    pub fn text_rows_of_with(
        &self,
        needle: &mut rerail_tape_format::doc_index::TextNeedle<'_>,
        first_hit: Option<usize>,
        mut each: impl FnMut(u32, u32),
    ) {
        let t = needle.as_bytes();
        let nodes = self.ranks.count(Item::Text);
        let f = self.f();
        let n = self.facts.len() as u32;
        if t.is_empty() || self.facts.tape.is_none() {
            // A zero-width span lies at every offset: every row compared.
            for i in 0..nodes {
                let (local, x) = self.text_local(i);
                if self.with_text(local, x, |s| s.as_bytes() == t) {
                    each(local, x);
                }
            }
        } else {
            let source = self.facts.source.as_bytes();
            let mut from = 0usize;
            let mut next_hit = first_hit;
            // Occurrences may overlap (`aa` in `aaa`): each search starts one byte past the last occurrence.
            while let Some(a_usize) = match next_hit.take() {
                Some(hit) => Some(hit),
                None => needle.find_in(&source[from..]).map(|k| from + k),
            } {
                let a = a_usize as u32;
                from = a_usize + 1;
                let (mut lo, mut hi) = (0u32, n);
                while lo < hi {
                    let mid = lo + (hi - lo) / 2;
                    if f.start(mid) < a { lo = mid + 1 } else { hi = mid }
                }
                let mut x = lo;
                while x < n && f.start(x) == a {
                    if f.end(x) - a == t.len() as u32
                        && self.ranks.local(Item::Text, x).is_some()
                    {
                        each(self.ranks.rank(Item::Node, x), x);
                    }
                    x += 1;
                }
            }
        }
        for i in nodes..self.text_rows() {
            let (local, x) = self.text_local(i);
            if self.with_text(local, x, |s| s.as_bytes() == t) {
                each(local, x);
            }
        }
    }
    /// `text`'s row of local id `local` (its tape node `x` where known, else `NONE`), where it has text.
    pub fn text_row_of(&self, local: u32, x: u32) -> Option<u32> {
        if local < self.len() {
            return self.ranks.local(Item::Text, if x == NONE { self.node(local) } else { x });
        }
        let e = self.extra.as_ref()?;
        let (t, nodes, i) = (self.text_spans, self.ranks.count(Item::Text), local - self.len());
        let tokens = if t.tokens { e.tokens } else { 0 };
        if i < e.tokens {
            return t.tokens.then_some(nodes + i);
        }
        if !e.own_text {
            return None;
        }
        if i == e.tokens {
            return t.source.then_some(nodes + tokens);
        }
        let line = i - e.tokens - 1;
        (t.lines && (line as usize) < e.lines.count()).then_some(nodes + tokens + u32::from(t.source) + line)
    }
    /// `f` of the text of local id `local` (a node's tape node `x`, else `NONE`): a node's span's, a position's.
    pub fn with_text<R>(&self, local: u32, x: u32, f: impl FnOnce(&str) -> R) -> R {
        f(self.text_str(local, x))
    }
    /// The text of local id `local` (a node's tape node `x`, else `NONE`) where it lies in the document's source.
    pub fn text_str(&self, local: u32, x: u32) -> &str {
        let facts = self.f();
        if local < self.len() {
            return facts.text(if x == NONE { self.node(local) } else { x });
        }
        let [a, b] = self.span(local);
        &facts.facts.source[a as usize..b as usize]
    }
    /// The atom of the text of local id `local` (`text`'s `s`): a leaf's by its term in its tape's index
    /// (`DocIndex::term`), interned at the term's first read and read after with no hash of its text; any other's
    /// interned where it is read, as `op`'s are (`Batch::op_atom`). `-1` where it could not be interned.
    pub fn text_atom(&self, atoms: &dyn crate::content_store::AtomTable, local: u32, x: u32) -> i64 {
        use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
        let intern = |text: &str| atoms.intern(text).map_or(-1, i64::from);
        let f = self.f();
        if local < self.len() && self.facts.tape.is_some() {
            let x = if x == NONE { self.node(local) } else { x };
            let index = f.index();
            if let Some(term) = index.term(x) {
                let table = self.term_atoms.get_or_init(|| (0..index.terms()).map(|_| AtomicU32::new(u32::MAX)).collect());
                let at = &table[term as usize];
                let a = at.load(Relaxed);
                if a != u32::MAX {
                    return i64::from(a);
                }
                let a = intern(f.text(x));
                if let Ok(a32) = u32::try_from(a) {
                    at.store(a32, Relaxed);
                }
                return a;
            }
            return intern(f.text(x));
        }
        self.with_text(local, x, intern)
    }
    /// `text_atom` of each of `rows` (local ids with their tape nodes, as `text_local` gives them): a leaf's whose
    /// term has its atom read so, and the rest interned together (`Atoms::intern_all`, a read lock a run of texts,
    /// not one a text), each leaf's atom then its term's.
    pub fn text_atoms(&self, atoms: &dyn crate::content_store::AtomTable, rows: &[(u32, u32)]) -> Vec<i64> {
        use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
        let f = self.f();
        let index = self.facts.tape.is_some().then(|| f.index());
        let table = index.as_ref().map(|index| self.term_atoms.get_or_init(|| (0..index.terms()).map(|_| AtomicU32::new(u32::MAX)).collect()));
        let mut out = vec![-1i64; rows.len()];
        // The rows no term's atom answers yet, each with its term.
        let mut missing: Vec<(usize, Option<u32>)> = Vec::new();
        for (i, &(local, x)) in rows.iter().enumerate() {
            let term = match &index {
                Some(index) if local < self.len() => index.term(if x == NONE { self.node(local) } else { x }),
                _ => None,
            };
            if let (Some(t), Some(table)) = (term, table) {
                let a = table[t as usize].load(Relaxed);
                if a != u32::MAX {
                    out[i] = i64::from(a);
                    continue;
                }
            }
            missing.push((i, term));
        }
        let texts: Vec<&str> = missing.iter().map(|&(i, _)| self.text_str(rows[i].0, rows[i].1)).collect();
        if let Ok(ids) = atoms.intern_all(&texts) {
            for (&(i, term), &a) in missing.iter().zip(ids.iter()) {
                out[i] = i64::from(a);
                if let (Some(t), Some(table)) = (term, table) {
                    table[t as usize].store(a, Relaxed);
                }
            }
        }
        out
    }
    /// Local id `local`'s depth, the root's 0: its numbered tape ancestors, by a climb (decision 0353 step 3). A scan
    /// carries it in its walk.
    pub fn depth(&self, local: usize) -> u32 {
        let mut x = self.node(local as u32);
        let mut d = 0;
        while let Some(q) = self.f().parent(x) {
            d += u32::from(self.ranks.is(Item::Node, q));
            x = q;
        }
        d
    }
    /// The `field` view's rows: the nodes below the root that hang from their parent under a field, in order.
    pub fn fielded(&self) -> u32 {
        self.ranks.count(Item::Field)
    }
    /// The local id of the `field` view's row `i`.
    pub fn fielded_local(&self, i: u32) -> u32 {
        let x = self.ranks.select(Item::Field, i).expect("a field row");
        self.ranks.rank(Item::Node, x)
    }
    /// The tokens (`Locs::tokens`: the anonymous children with text of the included nodes) in preorder, each with its
    /// node's local id: the order their ids and spans follow.
    pub fn token_order(&self) -> Vec<(u32, u32)> {
        let f = self.f();
        self.ranks.iter(Item::Token).map(|(_, x)| (x, f.parent(x).map_or(0, |q| self.local_of_node(q)))).collect()
    }
    /// The granules node paths are read by (decision 0722): numbered the first time a path is asked for (a derived
    /// fact, written once in the projection). `None` under preorder ids.
    pub fn path_table(&self, dialect: &Dialect) -> Option<&granules::PathCut> {
        self.path_keyed(dialect).map(|t| &t.0)
    }
    /// `path_table`, with its granules' keys (`Table::keys`), made of the one cut.
    pub fn path_keyed(&self, dialect: &Dialect) -> Option<&(granules::PathCut, granules::Texts)> {
        self.tape.then(|| self.path_granules.get_or_init(|| granules::path_keyed(self, dialect)))
    }
    /// Its node paths (`paths::DocPaths`), the document's root text `root` (`Batch::path_root`): made the first time
    /// a path is asked. `None` under preorder ids.
    pub fn doc_paths(&self, dialect: &Dialect, root: impl FnOnce() -> String) -> Option<&paths::DocPaths> {
        self.doc_paths.get_or_init(|| paths::DocPaths::new(self, dialect, &root())).as_ref()
    }
    /// The ids' low bits (nodes, then tokens) and the order keys as arrays, numbered again: the reference the table is
    /// checked and measured against, not a reader's path.
    pub fn reference(&self, dialect: &Dialect) -> granules::Reference {
        let owners: Vector<u32> = if self.extra.is_some() { self.token_order().into_iter().map(|(_, l)| l).collect() } else { rerail_blocks::vector::Vector::new() };
        let mut r = granules::Reference::default();
        granules::number(self, dialect, &owners, Some(&mut r));
        r
    }
    /// Nodes and spans: the ids `text`, `line` and `docof` take.
    pub fn locs(&self) -> u32 {
        self.len() + self.extra.as_ref().map_or(0, |x| x.positions())
    }
    /// A `Loc` view's row `r`'s position: its row (decision 0724 §3, `view_reads::Doc::token_loc`).
    #[inline]
    pub fn loc_position(&self, _token: bool, r: u32) -> u32 {
        r
    }
    /// Position `l`'s row in a `Loc` view: a token's view (`token`) has the positions the tape stores alone, its
    /// nodes then its tokens (a named leaf's token is its node); the others every position (a `place`'s reads take
    /// any).
    #[inline]
    pub fn loc_row(&self, token: bool, l: u32) -> Option<u32> {
        (!token || l < self.len() + self.tokens()).then_some(l)
    }
    /// The byte span of node or span `local`.
    pub fn span(&self, local: u32) -> [u32; 2] {
        match local.checked_sub(self.len()) {
            None => {
                let id = self.node(local);
                [self.f().start(id), self.f().end(id)]
            }
            Some(i) => self.extra.as_ref().map_or([0, 0], |x| {
                if i < x.tokens {
                    // The token's tape node, a select on the rank index: its span is the tape's.
                    let c = self.ranks.select(Item::Token, i).expect("a numbered token");
                    [self.f().start(c), self.f().end(c)]
                } else if i >= x.ends_from() {
                    let id = self.node(i - x.ends_from());
                    [self.f().end(id), self.f().end(id)]
                } else if i == x.tokens {
                    [0, self.facts.source.len() as u32]
                } else {
                    x.lines.text_of((i - x.tokens) as usize, self.facts.source.as_bytes())
                }
            }),
        }
    }
    pub fn len(&self) -> u32 {
        self.ranks.count(Item::Node)
    }
    /// Its nodes' cells' base in its growth (decision 0724 §9), where its batch's cells are based.
    pub fn set_cells(&self, base: u32) {
        self.cells.store(base + 1, std::sync::atomic::Ordering::Relaxed);
    }
    /// Its nodes' cells' base, where they are based: a node's or a token's cell is it and its tape position.
    #[inline]
    pub fn cells(&self) -> Option<u32> {
        self.cells.load(std::sync::atomic::Ordering::Relaxed).checked_sub(1)
    }
    /// The low bits of id `id` of one of its nodes, tokens or spans (`local_of`'s argument): a based cell's its tape
    /// position, its base taken off (decision 0724 §9); a keyed id's its low 32 bits.
    #[inline]
    pub fn position_of(&self, id: i64) -> u32 {
        match self.cells() {
            Some(b) if rerail_blocks::located::is_based_cell(id) => (id as u32).wrapping_sub(b),
            _ => rerail_blocks::located::Located(id).low(),
        }
    }
    /// A located node of this document (its key above its tape position: a guest's host node, as its document names
    /// it) as the batch's rows name it: its cell where the cells are based (decision 0724 §9), else itself. A span's
    /// and any other value as they are.
    pub fn cell_of(&self, id: i64) -> i64 {
        let low = rerail_blocks::located::Located(id).low();
        match self.cells() {
            Some(b) if rerail_blocks::located::is_located(id) && granules::span_of(low).is_none() => i64::from(b + low),
            _ => id,
        }
    }
    /// `cell_of`'s inverse: a node's or a token's id in the batch (`global`) as it is located outside it, its key above
    /// its tape position (a guest is asked at its host node so, `TapePlace::at`). Any other value as it is.
    pub fn located_of(&self, id: i64) -> i64 {
        match self.cells() {
            Some(b) if rerail_blocks::located::is_based_cell(id) && id >= i64::from(b) => rerail_blocks::node_id::NodeId::new((id - i64::from(b)) as u32).located(rerail_blocks::located::DocKey(self.key())).0,
            _ => id,
        }
    }
    /// Tape position `x`'s id: its cell where the cells are based (`cells`), else its key above it.
    #[inline]
    fn id_of_position(&self, x: u32) -> i64 {
        match self.cells() {
            Some(b) => i64::from(b + x),
            None => rerail_blocks::node_id::NodeId::new(x).located(rerail_blocks::located::DocKey(self.key())).0,
        }
    }
    /// `global` for a node whose tape position `x` is already known: no rank select.
    #[inline]
    pub fn global_node(&self, local: u32, x: u32) -> i64 {
        if self.tape {
            self.id_of_position(x)
        } else {
            rerail_blocks::located::Located::new(self.key(), local).0
        }
    }
    /// Node or span `local`'s id: `key << 32 |` its low bits, its tape position (a span's top slot), else its local
    /// id. Under tape ids a node's or a token's is its cell (`id_of_position`).
    pub fn global(&self, local: u32) -> i64 {
        let low = match () {
            () if self.tape => {
                let (nodes, tokens) = (self.len(), self.ranks.count(Item::Token));
                if local < nodes {
                    return self.id_of_position(self.node(local));
                } else if local < nodes + tokens {
                    return self.id_of_position(self.ranks.select(Item::Token, local - nodes).expect("a numbered token"));
                } else {
                    granules::span_low(local - nodes - tokens)
                }
            }
            () => local,
        };
        rerail_blocks::located::Located::new(self.key(), low).0
    }
    /// `global` of a node, its tape node searched from `hint` (`node_near`): a probe's matches, and probes in key
    /// order, read ids near each other.
    pub fn global_near(&self, local: u32, hint: &mut u32) -> i64 {
        match () {
            () if self.tape && local < self.len() => self.id_of_position(self.node_id_near(local, hint).position()),
            _ => self.global(local),
        }
    }
    /// Node `local`'s id in its batch under tape ids (`NodeIds::Tape`): its tape position, 32 bits (decision 0724 §1).
    /// It leaves the batch only as `NodeId::located`.
    pub fn node_id(&self, local: u32) -> rerail_blocks::node_id::NodeId {
        debug_assert!(self.tape, "a node id is its tape position under tape ids alone");
        rerail_blocks::node_id::NodeId::new(self.node(local))
    }
    /// `node_id`, its tape node searched from `hint` (`node_near`).
    fn node_id_near(&self, local: u32, hint: &mut u32) -> rerail_blocks::node_id::NodeId {
        rerail_blocks::node_id::NodeId::new(self.node_near(local, hint))
    }
    /// Every node in order with its id: `(local id, tape node, id)`. One walk (`granules::ids`), no point read.
    pub fn node_ids(&self) -> impl Iterator<Item = (u32, u32, i64)> + '_ {
        let (key, tape, cells) = (rerail_blocks::located::Located::new(self.key(), 0).0, self.tape, self.cells());
        granules::ids(&self.ranks, Item::Node, self.len()).map(move |(l, x, low)| (l, x, cell_or_keyed(tape, cells, key, x, low)))
    }
    /// Every token in order with its id: `(local id, tape node, id)`, the local ids from `len()`.
    pub fn token_ids(&self) -> impl Iterator<Item = (u32, u32, i64)> + '_ {
        let (key, n, tape, cells) = (rerail_blocks::located::Located::new(self.key(), 0).0, self.len(), self.tape, self.cells());
        granules::ids(&self.ranks, Item::Token, n).map(move |(k, x, low)| (n + k, x, cell_or_keyed(tape, cells, key, x, low)))
    }
    /// Every node, token and span in local order with its id: `(local id, id)` (`node_ids`, `token_ids`, then the
    /// spans', which are their positions).
    pub fn loc_ids(&self) -> impl Iterator<Item = (u32, i64)> + '_ {
        let past = self.len() + self.ranks.count(Item::Token);
        self.node_ids().chain(self.token_ids()).map(|(l, _, n)| (l, n)).chain((past..self.locs()).map(|l| (l, self.global(l))))
    }
    /// Node `local`'s order key: `node_order`'s low 32 bits, its tape node (its preorder index under preorder ids).
    pub fn order(&self, local: u32) -> u32 {
        if self.tape { self.node(local) } else { local }
    }
    /// The node whose order key (`node_order`'s low 32 bits) is `key`.
    pub fn local_of_order(&self, key: u32) -> Option<u32> {
        if self.tape { self.ranks.local(Item::Node, key) } else { (key < self.len()).then_some(key) }
    }
    /// The node or span whose id's low 32 bits are `low` (`global`'s inverse): from the table's numbers, no select.
    pub fn local_of(&self, low: u32) -> Option<u32> {
        self.local_of_near(low, &mut { rerail_clif::ids::NONE })
    }
    /// `local_of` (`hint` unused: a rank finds it).
    pub fn local_of_near(&self, low: u32, _hint: &mut u32) -> Option<u32> {
        let _kind = rerail_prof::work::doing(rerail_prof::work::NODE);
        if self.tape { self.tape_local(low) } else { Some(low) }
    }
    /// The node, token or span whose id's low bits are `low`, where ids are tape positions: a rank, no select.
    #[inline]
    fn tape_local(&self, low: u32) -> Option<u32> {
        if let Some(i) = granules::span_of(low) {
            return Some(self.len() + self.ranks.count(Item::Token) + i);
        }
        if let Some(k) = self.ranks.local(Item::Node, low) {
            return Some(k);
        }
        self.ranks.local(Item::Token, low).map(|k| self.len() + k)
    }
    /// Whether ids are tape positions (`NodeIds::Tape`): an id's low bits are then its node's tape node.
    #[inline]
    pub fn tape_ids(&self) -> bool {
        self.tape
    }
    /// The included children of `local`, in order.
    pub fn children(&self, local: u32) -> impl Iterator<Item = u32> + '_ {
        self.children_of_node(self.node(local))
    }
    /// `children` of the node whose tape node is `x`.
    pub fn children_of_node(&self, x: u32) -> impl Iterator<Item = u32> + '_ {
        self.f().children(x).into_iter().map(move |c| self.local_of_node(c)).filter(|&c| c != NONE)
    }
    /// `children`, each handed to `f`: a parent's probe makes no list of them.
    pub fn each_child(&self, local: u32, mut f: impl FnMut(u32)) {
        self.each_child_node(local, |c, _| f(c));
    }
    /// `each_child`, with each child's tape node: `f(local id, tape node)`.
    pub fn each_child_node(&self, local: u32, f: impl FnMut(u32, u32)) {
        self.each_child_of_node(self.node(local), f);
    }
    /// `each_child_node` of the node whose tape node is `x`.
    pub fn each_child_of_node(&self, x: u32, mut f: impl FnMut(u32, u32)) {
        self.f().each_child(x, |x| {
            let c = self.local_of_node(x);
            if c != NONE {
                f(c, x);
            }
        });
    }
}

/// One wave's documents, sorted by key, and the row offsets of the views.
pub struct Batch {
    /// Its documents, each one's projection made on its first read (decision 0494), shared with the batches it grows
    /// into (`Growth`, decision 0431 §6). Their keys (`Docs::keys`, ascending) are the index a node's document is
    /// searched in (Q220).
    pub docs: made::Docs,
    /// The programs among the documents (decision 0431 §4), by file: `(file, document)`, ascending; a lookup of `node`
    /// by its document reads a file's programs' rows with its own. Found from the documents' inputs (`Guest::file_key`): none is made for it.
    /// In the batch's block (decision 0353 step 4: an index in its block, not a host structure).
    programs: Cells<[u32; 2]>,
    /// Each document's tape, for W's values answered on request (`LongTexts::value_any`, decision 0174), and its values,
    /// read off it at the first request; empty where no program asks for values.
    valued: Vec<Option<Arc<Valued>>>,
    pub dialects: Arc<Dialects>,
    /// The views' row offsets by document: nodes, children, fielded nodes, siblings, and nodes and spans
    /// (`Projected::locs`), counted (decision 0494).
    offsets: made::Offsets,
    /// The documents of each tape tag, ascending: a probe by kind reads its language's documents alone (a batch's
    /// programs, decision 0431 §4, are documents of other languages). In the batch's block: the documents by tag, then
    /// by index (`by_tag`), and where each tag's start, and one past the last (`tag_at`, 257 of them).
    by_tag: Cells<u32>,
    tag_at: Cells<u32>,
    /// The `node` view's rows by kind (`KindRows`), for each tape tag the batch has documents of (`of_tag`): a place
    /// for each of its dialect's kinds, made at the first lookup of one of them, and each kind's rows made at its own
    /// first lookup, over that tag's documents alone (Q183; decision 0494: a program's language stays unmade).
    kinds: Vec<(u8, OnceLock<Box<[OnceLock<KindRows>]>>)>,
    /// The `node` view's rows by kind over the batch's own directory (`Batch::kind_table_over`), its offset in the
    /// block (`None`: refused, past 32 bits there): made the first time a stage probes the view by its kind on the device.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    kind_table: OnceLock<Option<u64>>,
    /// For each tape tag of `kinds`, its codes' granule flags by tape code, a byte each, in the batch's block, made where
    /// its program reads `def_unit`, `name` or `op_at` (`tape_rows::unit_flags`): every document's entry of the tag
    /// points at them. Two bytes a code: its kind's granule and `name` flags, and `KIND_OPERATOR` for a code of its
    /// language's `operator` or `operators` field.
    unit_flags: Vec<(u8, OnceLock<Option<Cells<u16>>>)>,
    /// The `field` view's rows by field (decision 0706 E4), built ahead of the seed scans of a field (`field(_, #f, _)`)
    /// in one walk of every document's fielded nodes, when the run has seen a chunk's scans walk them for several
    /// fields (`Source::build_value_index`). None until then: a scan walks the field column (`filter_eq`).
    fields: OnceLock<FieldRows>,
    /// The `node` view's nodes of a kind as node bits (`Source::build_value_bits`), by kind: each its bits' chunk in
    /// the batch's block, built ahead of the tests of a bound node against the kind (`kind(n, K)`, `!kind(n, K)`) where
    /// the run has seen them pay. An index of the view in its relation's block (decision 0353), not a copy of it.
    kind_bits: std::sync::Mutex<Vec<(i64, usize)>>,
    /// `kind_bits`' generation: one more each time bits are built (`Source::value_bits_gen`).
    bits_gen: std::sync::atomic::AtomicU32,
    shape: Shape,
    /// The registered lazy families (`Families`, Python's `py.*`: list step 25), by registration; `None` for one
    /// whose dialect has no document in the batch.
    families: Vec<Option<Box<dyn BoundFamilies>>>,
    /// The relations made as rows for what the program reads (`Extra` and those beside it), bound in place of a view
    /// of the same name (`line`, `end_line`, `col`, `docof`: their spans have places too).
    made: BTreeSet<&'static str>,
    /// The batch's block (decision 0289 §3): its documents' projections are made in it, and its chunk
    /// (`device_chunk`) is nested in it, so the device reads the projections where the host does.
    block: Arc<Block>,
    /// The batch's views' directory as the device reads it (`device_chunk::views_in_place`), once asked; `None`
    /// when a document's tape is not where the device reads it.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    views: OnceLock<Option<device_chunk::ViewsInPlace>>,
    /// What a group's rows are made with (`make_rows`): the projection, the `match_all` regexes, the markers of the
    /// `fstring_template` atoms, the span prefilter's binding, the store's atoms, and the `ast` matchers' wave.
    projection: Arc<Projection>,
    matches: Vec<Arc<regex::Regex>>,
    markers: Vec<String>,
    metal: bool,
    atoms: Arc<dyn crate::content_store::AtomTable>,
    wave: Option<(Matchers, crate::code_rule_dsl::facts::nearest::Binding)>,
    /// The rows made, by group (decision 0494).
    rows: made::Rows,
    /// Each registered family's relation's rows as its kept statistics count them (`give_totals`, decision 0494), in
    /// the batch's block: one `[hash, rows]` a relation, by its name's hash (`name_hash`), ascending (`given_rows`).
    given_rows: OnceLock<Cells<[u64; 2]>>,
    /// Each text test's passing strings, by its test (`give_passed`): the run's chunks', which answer a whole read of
    /// the test without the batch's vocabulary (every document made).
    given_passed: parking_lot::Mutex<HashMap<usize, Vec<i64>>>,
    /// Its documents' keys by their paths' atoms (`keys_of_paths`), once a read by a path asked.
    by_path: OnceLock<Option<HashMap<i64, Vec<u32>>>>,
    /// The documents by their paths' root text (`path_root`), for a path read back.
    path_roots: OnceLock<HashMap<String, usize>>,
    /// Its documents' keys by their `doc` rows' modules' atoms (`keys_of_modules`), once a read by a module asked.
    by_module: OnceLock<Option<HashMap<i64, Vec<u32>>>>,
    /// Each host's guests' keys (`Batch::guests_of`), once a read by a host's node asked.
    guests_of: OnceLock<Option<HashMap<u32, Vec<u32>>>>,
    /// Its documents' keys by the document key their `docof` rows give (`keys_of_documents`), once a read by it asked.
    by_file_key: OnceLock<HashMap<u32, Vec<u32>>>,
    /// What every group of the batch, and of the batches it grows into, makes its rows with (`Shared`).
    shared: Arc<parking_lot::Mutex<Shared>>,
    /// A tape value's batch alone (decision 0431 §8): the chunk's batch it is admitted to, whose documents hold its
    /// hosts.
    outer: Option<Arc<Batch>>,
    /// Whether its groups keep the strings their rows use (`made::Made::used`): a session's corpus batch, which the
    /// next run's renews from (decision 0616).
    keeps_strings: bool,
    /// Whether it was renewed from a held batch, whose strings it shares (decision 0616): its vocabulary is its groups'.
    renewed: bool,
    /// SPIKE (`spike_strata`, the planner's): the batch's tree by node row and its strata's lookups, made at the first
    /// spiked stratum and dropped with the batch.
    pub spike: OnceLock<Arc<dyn std::any::Any + Send + Sync>>,
    /// Each cone executor's value over the batch (`cones::Executor::run`), by its name: made once, at the first read
    /// of one of its exits or by a cone that calls it.
    cone_values: std::sync::Mutex<Vec<(String, Arc<std::sync::OnceLock<Result<Arc<dyn std::any::Any + Send + Sync>, String>>>)>>,
}

/// What a batch's groups share, and the batches it grows into (decision 0431 §6): its vocabulary, and the producers of
/// its relations, kept so a later group's or round's rows are read with what they know of the files.
///
/// A string is named by its atom, the atoms directory's (decision 0353 step 4): the rows a group makes, and what a
/// producer keeps of a file, name strings by atom, the same in every group and batch. The batch holds no strings.
#[derive(Default)]
pub(super) struct Shared {
    /// The batch's strings' atoms, each once, in the order first met: the text tests read their texts from the atoms
    /// directory.
    vocabulary: Vec<u32>,
    /// Which atoms are in the vocabulary: a bit an atom.
    met: Vec<u64>,
    produced: Option<Vec<(Option<u8>, Box<dyn ProducerRun>)>>,
}

/// Atom `a` into a vocabulary (`Shared`), where it is not.
fn meet(vocabulary: &mut Vec<u32>, met: &mut Vec<u64>, a: u32) {
    let (w, b) = (a as usize / 64, a % 64);
    if met.len() <= w {
        met.resize(w + 1, 0);
    }
    if met[w] & (1 << b) == 0 {
        met[w] |= 1 << b;
        vocabulary.push(a);
    }
}

/// The texts of `atoms`, read from the atoms directory, with the atoms: the text tests' input.
fn texts_of(atoms_dir: &dyn crate::content_store::AtomTable, atoms: &[u32]) -> StoreResult<(Vec<String>, Vec<u32>)> {
    let mut texts = Vec::with_capacity(atoms.len());
    for &a in atoms {
        texts.push(atoms_dir.value(a)?.unwrap_or_default());
    }
    Ok((texts, atoms.to_vec()))
}

/// What a chunk's batch keeps to grow by a round's documents (decision 0431 §6): the batch it grew last, whose
/// documents the next one's first are (shared, made), its block, which the later documents are projected into, and
/// what its groups share (`Shared`: strings, atoms, producers). A batch grows once complete (decision 0494: each
/// relation is one block relation that each group goes on in, so the chunk's rows are a prefix the next round's and
/// the values' follow, as the device binds them whole).
#[derive(Default)]
pub struct Growth {
    last: Option<Arc<Batch>>,
    dialects: Dialects,
    host: HashMap<u32, u32>,
    made: BTreeSet<&'static str>,
    block: Option<Arc<Block>>,
    /// Its ids (plan "Chunk node numbers": its documents' numbers and its page table, in the block), shared as the
    /// block is: every batch of the growth numbers its documents' ids in it.
    ids: Option<Arc<made::Ids>>,
    /// Its documents' 16z blocks' cache (`batch_cache`): the block's, shared as the block is.
    cache: Option<Arc<ZCache>>,
    shared: Arc<parking_lot::Mutex<Shared>>,
    /// The files' lines, by key, that their guests are placed by.
    lines_of: Arc<parking_lot::RwLock<HashMap<u32, Arc<crate::code_rule_dsl::lines::LineTable>>>>,
    /// The batch a session's last run made, which the batch made next is renewed from (decision 0616).
    renew: Option<Arc<Batch>>,
    /// Whether the batch made keeps its groups' strings, for a later run to renew from it (decision 0616).
    keeps_strings: bool,
    /// The run's chunks' made documents, which the batch made next shares where its projection makes them alike
    /// (decision 0683).
    share: Vec<made::Projections>,
    /// Each tape value admitted (decision 0431 §8): its batch, the places it has rows of, and whether it is withheld
    /// (no root). One given more places adds their rows alone (`GuestRows::places_added`).
    values: std::collections::BTreeMap<u32, (Arc<Batch>, Vec<TapePlace>, bool)>,
    /// The program's `ast` matchers, which run over each group's files' tapes (a round adds guests, whose have none).
    wave: Option<(Matchers, crate::code_rule_dsl::facts::nearest::Binding)>,
}

/// The `node` view's rows of one kind: an index of the view (decision 0353: an index in its relation's place, not a copy
/// of its rows), made at the batch's first lookup of that kind. Each match is its row (`Batch::nodes`' first row of its
/// document plus its local id), ascending: a row is all three readers need. A lookup's rows are these; one that reads
/// columns finds each row's document by advancing through the documents' first rows (`Batch::kind_matches`), and a
/// column that reads the tape node selects it then (`read_matches`' `NEED_X`).
///
/// Only the kinds the rules look up are made, from the documents that hold them: each document's index of the codes it
/// holds (decision 0656) skips one with none of the kind's codes, a rare code's nodes are the index's list, and the
/// rest are the tape's code match (`FactsIn::each_of_kind`, none collected). PostHog's run looks up 43 kinds, whose matches are 14% of the
/// nodes: an index of every node by kind (`[document, local id, tape node]`, sorted on the host) held 490 MB.
/// Q220: a probe `kind($m, $k)` scanned every document's tape for the kind's codes, 55 k probes of a cold run at 39 µs
/// each; a kind's rows are made once a batch.
///
/// In the batch's block (decision 0353 step 4: an index in its relation's block, not a host structure).
struct KindRows {
    rows: Cells<u32>,
}

impl KindRows {
    /// Kind atom `kind`'s rows, over the documents of tape tag `tag` alone (`Batch::of_tag`), in row order: the
    /// documents ascending, each one's nodes in preorder.
    fn new(b: &Batch, tag: u8, kind: u32) -> Self {
        let nodes = b.nodes();
        // The scratch the rows are found in: the index itself is the block's.
        let mut rows: Vec<u32> = Vec::new();
        for &doc in b.of_tag(tag) {
            let p = &b.docs[doc as usize];
            let first = nodes.at(doc as usize);
            // A match a token is (no `node` row) has no number.
            p.f().each_of_kind(kind, &mut |x| {
                if let Some(local) = p.ranks().local(Item::Node, x) {
                    rows.push((first + local as usize) as u32);
                }
            });
        }
        KindRows { rows: in_block(&b.block, &rows) }
    }
}

/// The `field` view's rows by their field (`field($p, #f, $c)`, neither node bound): each field's rows in row order,
/// `[document, its row among the document's fielded nodes, the child's local id, its parent's]` (the parent as a
/// read of the view's row reads it, `Projected::parent_of_node`; `NONE` for the root's). A probe by a field alone
/// walked every node of the batch for the few in the field, 884 probes of an idc run at 572 ns a row out (1.84 s).
///
/// Each field's rows are kept in a second order too, by parent (`by_up`: `(document, parent)`, then row order), for a
/// probe by parent and field (`field(p, #f, $c)`, `p` bound): its matches are the run of the parent's entries, found by
/// stepping on from the last probe's run. That probe walked the parent's children on the tape and, for each one in the
/// field, ranked it for its local id and its row and read its row through the document's directory: 312 ns a probe
/// of an idc run (4.26 M probes, 1.33 s), 123 ns a probe alone.
///
/// In the batch's block (decision 0353 step 4: an index in its relation's block, not a host structure).
struct FieldRows {
    /// The field atoms, ascending.
    keys: Cells<i64>,
    /// The field atoms some parent holds twice or more (a call's `argument`s), ascending: every other names one child
    /// of a parent (`Source::names_one_row`).
    repeated: Cells<i64>,
    /// Where each field's rows start in `at`, and one past the last.
    starts: Cells<u32>,
    at: Cells<[u32; 4]>,
    /// Each field's rows by parent: indices into `at`, laid out as `at` is (`starts`), each field's ordered by its
    /// entries' `(document, parent)`, then row.
    by_up: Cells<u32>,
}

impl FieldRows {
    fn new(b: &Batch) -> Self {
        // Count-scatter by field atom in O(N) using a direct per-tag table (zero HashMap lookups per row),
        // then build `by_up` and `repeated` per `(field, doc)` run without allocating an N-element `keyed` vector.
        let est: usize = (0..b.docs.len()).map(|doc| b.docs[doc].ranks().count(Item::Field) as usize).sum();
        let mut raw_bucket: Vec<u16> = Vec::with_capacity(est);
        let mut raw_at: Vec<[u32; 4]> = Vec::with_capacity(est);
        let mut atoms: Vec<(i64, u32)> = Vec::new();
        // Fast direct cache for the active dialect tag's field codes (< 256 in all grammars; fallback HashMap otherwise).
        let mut cur_tag: Option<u8> = None;
        let mut tag_map: Vec<(u8, [u16; 256])> = Vec::new();
        let mut active_tbl_idx: usize = 0;
        let mut fallback_map: rustc_hash::FxHashMap<i64, u16> = rustc_hash::FxHashMap::default();
        for doc in 0..b.docs.len() {
            let p = &b.docs[doc];
            let f = p.f();
            let tag = p.tag();
            if cur_tag != Some(tag) {
                cur_tag = Some(tag);
                active_tbl_idx = match tag_map.iter().position(|&(t, _)| t == tag) {
                    Some(idx) => idx,
                    None => {
                        tag_map.push((tag, [u16::MAX; 256]));
                        tag_map.len() - 1
                    }
                };
            }
            let tbl = &mut tag_map[active_tbl_idx].1;
            let doc_u32 = doc as u32;
            for (r, x) in p.ranks().iter(Item::Field) {
                let l = p.local_of_node(x);
                if l == NONE {
                    continue;
                }
                let up = if l == 0 { NONE } else { p.parent_of_node(x) };
                let fc = f.field(x);
                let bi = if (fc as usize) < 256 {
                    let slot = &mut tbl[fc as usize];
                    if *slot != u16::MAX {
                        let bi = *slot;
                        atoms[bi as usize].1 += 1;
                        bi
                    } else {
                        let bi = atoms.len() as u16;
                        *slot = bi;
                        atoms.push((i64::from(field_atom(tag, fc)), 1));
                        bi
                    }
                } else {
                    let atom = i64::from(field_atom(tag, fc));
                    match fallback_map.get(&atom) {
                        Some(&bi) => {
                            atoms[bi as usize].1 += 1;
                            bi
                        }
                        None => {
                            let bi = atoms.len() as u16;
                            fallback_map.insert(atom, bi);
                            atoms.push((atom, 1));
                            bi
                        }
                    }
                };
                raw_bucket.push(bi);
                raw_at.push([doc_u32, r, l, up]);
            }
        }
        let n = raw_at.len();
        // Order the ~40-60 distinct field atoms ascending, then scatter into `at` preserving exact document/row order.
        let mut order: Vec<usize> = (0..atoms.len()).collect();
        order.sort_unstable_by_key(|&i| atoms[i].0);
        let mut keys: Vec<i64> = Vec::with_capacity(order.len());
        let mut starts: Vec<u32> = Vec::with_capacity(order.len() + 1);
        let mut remap: Vec<u32> = vec![0; atoms.len()];
        let mut pos = 0u32;
        for &oi in &order {
            keys.push(atoms[oi].0);
            starts.push(pos);
            remap[oi] = pos;
            pos += atoms[oi].1;
        }
        starts.push(pos);
        let mut at: Vec<[u32; 4]> = vec![[0; 4]; n];
        for (bi, entry) in raw_bucket.into_iter().zip(raw_at) {
            let dst = &mut remap[bi as usize];
            at[*dst as usize] = entry;
            *dst += 1;
        }
        // Within each field slice `at[lo..hi]`, `e[0]` (doc) is ALREADY non-decreasing!
        // Process each `(field, doc)` run independently with a tiny reused scratch buffer, skipping sort when already ordered.
        let mut by_up: Vec<u32> = (0..n as u32).collect();
        let mut repeated = Vec::new();
        let mut scratch: Vec<(u32, u32)> = Vec::new();
        for (k, w) in starts.windows(2).enumerate() {
            let lo = w[0] as usize;
            let hi = w[1] as usize;
            let mut is_rep = false;
            let mut i = lo;
            while i < hi {
                let d = at[i][0];
                let mut j = i + 1;
                let mut prev_up = at[i][3];
                let mut sorted = true;
                while j < hi && at[j][0] == d {
                    let u = at[j][3];
                    if u < prev_up {
                        sorted = false;
                    } else if u == prev_up && u != NONE {
                        is_rep = true;
                    }
                    prev_up = u;
                    j += 1;
                }
                if !sorted {
                    scratch.clear();
                    scratch.extend((i..j).map(|idx| (at[idx][3], idx as u32)));
                    scratch.sort_unstable();
                    for (dst, &(_, idx)) in by_up[i..j].iter_mut().zip(&scratch) {
                        *dst = idx;
                    }
                    if !is_rep && scratch.windows(2).any(|p| p[0].0 == p[1].0 && p[0].0 != NONE) {
                        is_rep = true;
                    }
                }
                i = j;
            }
            if is_rep {
                repeated.push(keys[k]);
            }
        }
        FieldRows {
            keys: in_block(&b.block, &keys),
            repeated: in_block(&b.block, &repeated),
            starts: in_block(&b.block, &starts),
            at: in_block(&b.block, &at),
            by_up: in_block(&b.block, &by_up),
        }
    }
    /// Whether no parent holds `field` twice: a parent's child in it is one row.
    fn single(&self, field: i64) -> bool {
        self.repeated.binary_search(&field).is_err()
    }
    /// The rows of `field`, in row order.
    fn of(&self, field: i64) -> &[[u32; 4]] {
        self.keys.binary_search(&field).map_or(&[][..], |i| &self.at[self.starts[i] as usize..self.starts[i + 1] as usize])
    }
    /// How many rows it holds.
    fn len(&self) -> usize {
        self.at.len()
    }
}

/// Whether no node of its dialect's grammar holds field atom `f` (`field_atom(tag, code)`) twice
/// (`language::field_repeats`): its tag's dialect, its code's name in the tag's table.
fn single_by_grammar(f: i64) -> bool {
    let (Ok(tag), Ok(code)) = (u8::try_from(f >> 16), u16::try_from(f & 0xffff)) else { return false };
    let Some(name) = rerail_tape_format::f16::lang(tag).and_then(|l| l.names().field_name(code)) else { return false };
    from_tape_tag(tag).and_then(|lang| crate::code_rule_dsl::language::field_repeats(lang, name)) == Some(false)
}

/// `items`, written once into `block`: an index made where it is computed (decision 0353: an index in its block).
fn in_block<T: cells::Cell>(block: &Arc<Block>, items: &[T]) -> Cells<T> {
    Cells::build(block, items.len(), |cells| {
        cells[..items.len()].copy_from_slice(items);
        items.len()
    })
    .expect("a batch's block holds its indexes")
}

impl Batch {
    /// A cone executor's value over the batch, by `key` (its name and the reads it is given), made by `make` once
    /// (`cones`): the first caller makes it, any other waits for it.
    pub fn cone_value(&self, key: &str, make: impl FnOnce() -> Result<Arc<dyn std::any::Any + Send + Sync>, String>) -> Result<Arc<dyn std::any::Any + Send + Sync>, String> {
        let cell = {
            let mut all = self.cone_values.lock().unwrap_or_else(|p| p.into_inner());
            match all.iter().find(|(n, _)| n == key) {
                Some((_, c)) => c.clone(),
                None => {
                    let c = Arc::new(std::sync::OnceLock::new());
                    all.push((key.to_owned(), c.clone()));
                    c
                }
            }
        };
        cell.get_or_init(make).clone()
    }

    /// Direct per-node semantic read (`rr_node_name`, `rr_node_str`, `rr_node_value`, `rr_node_op_at`)
    /// given `(doc_idx, local_id, tape_id)` — identical semantics to `LongTexts::node_read` without cell lookup.
    pub fn node_read_local(&self, doc_idx: usize, local: u32, x: u32, name: &str, arg: Option<i64>) -> Option<String> {
        let p = self.docs.get(doc_idx)?;
        let dialect = self.dialects.get(p.tag())?;
        let f = p.f();
        match name {
            "rr_node_name" => match self.shape {
                Shape::Core => core_rr::node_name(f, dialect, x),
                Shape::T => t_value(TRel::Name, dialect.class(f, x), f, dialect, x),
            },
            "rr_node_str" => match self.shape {
                Shape::Core => core_rr::node_str(f, dialect, x),
                Shape::T => t_value(TRel::Str, dialect.class(f, x), f, dialect, x),
            },
            "rr_node_value" => {
                if dialect.values {
                    let atom = *tape_rows::values_for_doc(self, doc_idx)?.get(local as usize)?;
                    if atom == NONE { None } else { self.atoms.value(atom).ok().flatten() }
                } else {
                    core_rr::node_literal_value(f, dialect, x)
                }
            }
            "rr_node_op_at" => {
                let i = usize::try_from(arg?).ok();
                Some(i.and_then(|i| tree::node_operators(f, dialect, x).nth(i)).unwrap_or_default().to_owned())
            }
            _ => None,
        }
    }
}

impl Batch {
    /// Document `i`'s paths' root text: its path, and a guest's document key after it (a guest shares its host's
    /// path; its key is a hash of its host node's id, `granules`).
    ///
    /// A tape value (a string a rule parsed, decision 0431) or another value document is rooted at its identity instead, its grammar and text
    /// (`paths::tape_root`): it is one per grammar and text, whichever string holds it, and no file's.
    fn path_root(&self, i: usize) -> String {
        match self.docs.guest(i) {
            // `@parse` and `@splice` make value documents of a grammar and a text too, parsed as a tape value is.
            Some(g) if matches!(g.made, Made::Tape { .. } | Made::Parse { .. } | Made::Splice { .. }) => {
                let d = self.docs.input(i);
                let grammar = d.guest.as_deref().map_or("", |g| g.grammar.as_str());
                paths::tape_root(grammar, d.facts.source.as_str())
            }
            Some(_) => format!("{}\t#{:08x}", self.docs.path(i), self.docs.key(i)),
            None => self.docs.path(i).to_owned(),
        }
    }

    /// Document `i`'s node paths (TS-001) and the projection they are over: its own where that is core.rerail's whole
    /// tree numbered by definition, else the document projected so (`made::Docs::whole`), so a path is the same
    /// whatever a batch narrowed. Each made the first time a path of the document is asked, held with the projection.
    /// `None` where ids are not by definition.
    fn node_paths(&self, i: usize) -> Option<(&Projected, &paths::DocPaths, &Dialect)> {
        let p = &self.docs[i];
        let own = !p.anchored && p.extra.is_some() && p.len() > 0 && p.tape;
        let q = if own {
            p
        } else {
            let _s = crate::code_rule_dsl::logic::profile::span(|| "node paths: a document projected whole".into());
            self.docs.whole(i)?
        };
        let d = self.dialects.get(q.tag())?;
        Some((q, q.doc_paths(d, || self.path_root(i))?, d))
    }

    /// Node `n`'s path (`@node_path`, decision 0722): its granule's key atom, then its steps, made from its chain on
    /// each ask, each step a few reads of its tape (TS-001). None for a span, an extra or a node of a document not in
    /// the batch.
    pub fn node_path(&self, n: i64) -> Option<i64> {
        let (i, low) = self.cell_at(n, &mut 0)?;
        let p = &self.docs[i];
        let x = p.ranks().select(Item::Node, p.local_of(low)?)?;
        let (q, paths, d) = self.node_paths(i)?;
        let word = paths.encode(q, d, &RunAtoms(&*self.atoms), x)?;
        Some(word as i64)
    }

    /// `@node_path` of the nodes `ns` asked together (`Source::node_reads_ahead`, a join's chunk of rows): the base
    /// atoms of their documents' granules not yet made, interned in one batch (one take of the atoms' lease, not one
    /// a document: the dead-code program's threads queued 10.7 K samples on it). Nothing of a node is kept.
    pub fn node_paths_ahead(&self, ns: &[i64]) {
        let mut docs: Vec<usize> = ns.iter().filter_map(|&n| self.cell_at(n, &mut 0).map(|(i, _)| i)).collect();
        docs.sort_unstable();
        docs.dedup();
        let mut todo: Vec<(&paths::DocPaths, granules::Texts)> = Vec::new();
        for i in docs {
            let Some((q, paths, d)) = self.node_paths(i) else { continue };
            if let Some(texts) = paths.granule_texts(q, d) {
                todo.push((paths, texts));
            }
        }
        #[cfg(any(test, feature = "test-hooks"))]
        NODE_PATHS_AHEAD.fetch_add(ns.len() as u64, std::sync::atomic::Ordering::Relaxed);
        if todo.len() < 2 {
            return;
        }
        let _s = crate::code_rule_dsl::logic::profile::span(|| "node paths: a chunk's granule atoms made ahead".into());
        let atoms = RunAtoms(&*self.atoms);
        let texts: Vec<&str> = todo.iter().flat_map(|(_, t)| t.iter()).collect();
        let made = paths::Atoms::atoms(&atoms, &texts);
        let mut at = 0;
        for (paths, t) in todo {
            paths.set_granule_atoms(paths::Atoms::table(&atoms), made[at..at + t.len()].to_vec());
            at += t.len();
        }
    }

    /// The node path `w` names (`@path_node`): its document is the one of the batch whose root text its base starts
    /// with; none for another's, or one whose granule or steps the tape no longer has.
    pub fn path_node(&self, w: i64) -> Option<i64> {
        let (i, x) = self.path_at(w)?;
        let p = &self.docs[i];
        let local = p.local_of_node(x);
        (local != NONE).then(|| p.global(local))
    }

    /// The node path `w` decoded: its document's index and its node there (in its paths' projection's ids).
    fn path_at(&self, w: i64) -> Option<(usize, u32)> {
        let atoms = RunAtoms(&*self.atoms);
        let text = paths::Atoms::text(&atoms, rerail_blocks::located::path_atom(w))?;
        let root = paths::root_of(&text)?;
        let roots = self.path_roots.get_or_init(|| (0..self.docs.len()).map(|i| (self.path_root(i), i)).collect());
        let i = *roots.get(root)?;
        let (q, paths, d) = self.node_paths(i)?;
        let x = paths.decode(q, d, &atoms, w as u64)?;
        Some((i, x))
    }

    /// Node path `w` spelled (`@path_spelling`, a message's `{p}`; decision 0722 §4): `pkg/mod.py::C.m/body.return`.
    pub fn path_spelling(&self, w: i64) -> Option<String> {
        let (i, x) = self.path_at(w)?;
        let (q, paths, d) = self.node_paths(i)?;
        paths.spell(q, d, x)
    }

    /// The file a node path names (`@path_file`, a message's `{p.file}`): its root's path, a guest's key left out.
    /// Read from its base's text alone.
    pub fn path_file(&self, w: i64) -> Option<String> {
        let text = paths::Atoms::text(&RunAtoms(&*self.atoms), rerail_blocks::located::path_atom(w))?;
        paths::file_of_text(&format!("{text}\t/1")).map(str::to_owned)
    }

    /// The path of the granule a node path's base is in (`@path_unit`): its key's atom, no steps.
    pub fn path_unit(&self, w: i64) -> Option<i64> {
        let atoms = RunAtoms(&*self.atoms);
        let text = paths::Atoms::text(&atoms, rerail_blocks::located::path_atom(w))?;
        let unit = paths::unit_of(&text)?;
        Some(rerail_blocks::located::path(i64::from(paths::Atoms::atom(&atoms, unit)), 1))
    }

    /// The batch's block: its projections, its views' directory and what the device writes of it (an axis's starts).
    pub fn block(&self) -> &Arc<Block> {
        &self.block
    }
    /// The documents of tape tag `tag`, by index (`by_tag`).
    fn of_tag(&self, tag: u8) -> &[u32] {
        let t = usize::from(tag);
        &self.by_tag[self.tag_at[t] as usize..self.tag_at[t + 1] as usize]
    }
}

/// A span's id (core.rerail's `span`: a piece of a document's text): `d << 32 | granules::extra_low(kind, i)`, in slots of
/// its kind's past every node of its document, so no node view has a row of it (`Batch::node`). `ExtraSpan::Line` `0`
/// is the whole source (`source`), `Line` `l` line `l` (`src_line`), `Comment` `k` the document's `k`-th comment from 1,
/// in source order, of those no node is (`comment`: T's nodes leave out a grammar's `comment` kind, as Python's, but
/// keep Rust's `line_comment`, which is then the comment's id) and `Match` `i` the document's `i`th match or group of
/// a `match_all`, `match_group` or `rx_span` regex. A document with more of a kind than its capacity fails, named.
fn extra_span(key: i64, kind: granules::ExtraSpan, i: u32) -> StoreResult<i64> {
    granules::extra_low(kind, i).map(|low| rerail_blocks::located::Located::of(key, low).0).ok_or_else(|| {
        StoreError::Invalid(format!("document {key} has more than {} {kind:?} spans (core.rerail's span ids)", kind.capacity()))
    })
}

/// A family's relations over a batch's documents of its dialect, made on their first read (Python's `py.*`),
/// registered at load by the crate that knows the family.
pub trait Families: Send + Sync {
    /// The dialect whose documents they are over.
    fn dialect(&self) -> crate::code_rule_dsl::language::GrammarDialect;
    /// The relations' names, and each one's columns.
    fn names(&self) -> &'static [&'static str];
    fn columns(&self) -> &'static [&'static [&'static str]];
    /// The strings its rows hold as atoms, interned with the batch's.
    fn strings(&self) -> &'static [&'static str];
    /// The families of a batch of `documents` documents, some of the dialect (`tag`, its kinds `catalog`), `atoms`
    /// its strings'.
    fn bind(&self, tag: u8, catalog: &KindCatalog, atoms: &[i64], documents: usize) -> Box<dyn BoundFamilies>;
    /// The infix of a document's derivation name for the families (`{scope}#py:{path}`, decision 0029).
    fn derived(&self) -> &'static str;
    /// The producer of their derivations: the rows' version, over core facts.
    fn producer(&self) -> [u8; 32];
    /// The digest of their rows over a document's core facts.
    fn rows_digest(&self, facts: &Facts) -> [u8; 32];
}

/// A batch's [`Families`].
pub trait BoundFamilies: Send + Sync {
    /// The rows of the `family`th relation over `batch`'s documents.
    fn rows<'b>(&'b self, batch: &'b Batch, family: usize) -> &'b Relation;
    /// Whether the `family`th relation's rows are made (a `len` before then is the count given, decision 0494).
    fn is_made(&self, family: usize) -> bool;
    /// The families as their own type, for the family's other readers (Python's candidates and demand).
    fn as_any(&self) -> &dyn std::any::Any;
}

impl Batch {
    /// The batch's bound families of type `T`; `None` without documents of their dialect.
    pub fn bound<T: 'static>(&self) -> Option<&T> {
        self.families.iter().flatten().find_map(|bound| bound.as_any().downcast_ref::<T>())
    }
}

/// A family's semantic facts over a batch's explicit demands (Python's qualified names, origins, assignments and
/// arguments, and its call candidates), which a program's native steps read; registered at load.
pub trait SemanticProducer: Send + Sync {
    /// The `kind` facts of the nodes `requests`, for `targets`.
    fn project(&self, batch: &Batch, kind: &str, requests: &[i64], targets: &BTreeSet<String>) -> Result<Vec<Vec<rusqlite::types::Value>>, String>;
    /// The call candidates in the documents `scope` for `targets`, in calls of `context` reading `member`.
    fn candidates(&self, batch: &Batch, scope: &[i64], targets: &BTreeSet<String>, context: &str, member: &str) -> Result<Vec<Vec<rusqlite::types::Value>>, String>;
}

static SEMANTIC: std::sync::OnceLock<&'static dyn SemanticProducer> = std::sync::OnceLock::new();

/// Registers the producer of semantic facts (once, at load).
pub fn install_semantic_producer(producer: &'static dyn SemanticProducer) {
    let _ = SEMANTIC.set(producer);
}

/// The registered producer of semantic facts.
pub fn semantic_producer() -> Result<&'static dyn SemanticProducer, String> {
    SEMANTIC.get().copied().ok_or_else(|| "no producer of semantic facts is registered".to_owned())
}

/// Whether `rel` is a registered family's lazy relation.
pub fn is_family(rel: &str) -> bool {
    family_columns(rel).is_some()
}

static FAMILIES: std::sync::OnceLock<Vec<&'static dyn Families>> = std::sync::OnceLock::new();

/// Registers the families' lazy relations (once, at load).
pub fn install_families(families: Vec<&'static dyn Families>) {
    let _ = FAMILIES.set(families);
}

pub fn families() -> &'static [&'static dyn Families] {
    FAMILIES.get().map_or(&[], |v| v.as_slice())
}

/// No count given (`Batch::given_rows`): two names of one hash are both not given.
const NOT_GIVEN: u64 = u64::MAX;

/// A relation's name's hash, the given counts' key (`Batch::given_rows`).
fn name_hash(name: &str) -> u64 {
    use std::hash::Hasher;
    let mut h = rustc_hash::FxHasher::default();
    h.write(name.as_bytes());
    h.finish()
}

/// The columns of a registered family's relation `rel`.
pub fn family_columns(rel: &str) -> Option<&'static [&'static str]> {
    families().iter().find_map(|f| f.names().iter().position(|&name| name == rel).map(|i| f.columns()[i]))
}

/// One of a batch's lazy families' relations, served from the rows its first read makes (none without documents of
/// its dialect).
struct FamilySource {
    batch: Arc<Batch>,
    at: usize,
    family: usize,
    empty: Relation,
}

impl FamilySource {
    fn rows(&self) -> &Relation {
        match &self.batch.families[self.at] {
            Some(bound) => bound.rows(&self.batch, self.family),
            None => &self.empty,
        }
    }
}

impl Source for FamilySource {
    /// Its family's rows, as they lie.
    fn laid(&self) -> rerail_blocks::order::Laid {
        Source::laid(self.rows())
    }
    fn columns(&self) -> Vec<String> {
        families()[self.at].columns()[self.family].iter().map(|c| (*c).to_owned()).collect()
    }
    fn len(&self) -> usize {
        // The rows as their kept statistics count them, until they are made (decision 0494); then checked by them.
        let given = self.batch.given_rows(families()[self.at].names()[self.family]);
        let made = self.batch.families[self.at].as_ref().is_none_or(|b| b.is_made(self.family));
        match given {
            Some(n) if !made => n,
            _ => {
                let len = self.rows().len();
                if let Some(n) = given.filter(|&n| n != len) {
                    self.batch.docs.fail(format!("{}: {len} rows made, its kept statistics counted {n} (decision 0494)", families()[self.at].names()[self.family]));
                }
                len
            }
        }
    }
    fn failure(&self) -> Option<String> {
        self.batch.docs.failure()
    }
    fn estimated_matches(&self, column: usize, batch: bool) -> usize {
        self.rows().estimated_matches(column, batch)
    }
    fn indexed(&self, column: usize) -> bool {
        self.rows().indexed(column)
    }
    fn range_indexed(&self, column: usize) -> Option<super::RangeListing> {
        self.rows().range_indexed(column)
    }
    fn column_counts(&self, c: usize) -> Option<Vec<(i64, u64)>> {
        self.rows().column_counts(c)
    }
    fn range_lookup(&self, column: usize, lower: Option<(i64, bool)>, upper: Option<(i64, bool)>) -> Option<rerail_blocks::vector::Vector<usize>> {
        self.rows().range_lookup(column, lower, upper)
    }
    fn lookup(&self, column: usize, values: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> {
        self.rows().lookup(column, values)
    }
    fn value(&self, row: usize, column: usize) -> i64 {
        self.rows().value(row, column)
    }
}

/// Which view a source serves.
#[derive(Clone, Copy)]
pub enum View {
    Node,
    /// `line(n, l)`: a node's first line, 1-based (rows laid out as `node`'s).
    Line,
    Child,
    Field,
    Tape,
    /// `core_node(d, t, n)`: document `d`'s tape node `t` (the matcher's preorder id over every
    /// node) is node `n`. The wave's matches are tape nodes; this joins them to the rows above.
    Core,

    /// `ast_depth(n, k)`: the node's depth, the root's 0.
    Depth,
    /// `node_order(n, k)`: the node's place in preorder, `document << 32 | its order key`: by definition, its granule
    /// run's rank and its index in the granule (`granules::order`, which an edit elsewhere leaves alone); under
    /// `RERAIL_NODE_IDS=preorder`, its preorder index. Rules that order nodes read it (`lowering_tail::OrderNodes`).
    Order,
    /// `next_sibling(a, b)`: `b` is the numbered direct child of `a`'s parent after `a`, those left out skipped. A
    /// row a node after a sibling (`Item::Sibling`), as `field`'s are its fielded nodes.
    Sibling,
    /// `def_unit(n, u)`: `u` is the definition unit holding `n` (`units`: the innermost function or class, a
    /// decorator's nodes its definition's), the document's root where none does; the root has none (`-1`). Rows laid
    /// out as `node`'s, read off the granule table.
    Unit,
    /// `op(n, s)`: `s` is the text of a token of node `n` (an anonymous child the tape stores with text): a row a token
    /// (`Item::Token`), its kind's name's atom (`Batch::op_atom`), no text read. The rows the tape does not number (a
    /// zero-width child, Python's two-word operators) are made beside it (`ops::join`).
    Op,
    /// `end_point(n, p)`: `p` is node `n`'s end point, the zero-width span at its end (`Locs::ends`, one a node, in
    /// local order): a row a node, laid out as `node`'s, where a program reads it. Its id is `n`'s place among the
    /// positions, so nothing is read but the ids.
    End,
    /// `spread(n)`: the spread nodes (`*args`, `...xs`; `Item::Spread`), in preorder, where a program reads it.
    Spread,
    /// `text(n, s)`: `s` is the text of node or position `n` (decision 0656 step 4): a row a node with text
    /// (`Item::Text`, `core_rr::TextRows`), then one a position with text (`TextSpans`: its tokens, source, lines).
    /// `s` is its text's atom (`Projected::text_atom`), a leaf's by its term; a read by `s` is routed to the documents
    /// whose index can hold it (`Batch::text_matches`). No row is made; where `Extra` makes spans with text, theirs
    /// follow the view's (`places::join`).
    Text,
    /// `core.rerail`'s place of a node or span (`loc`): `line(n, l)`, `end_line(n, l)`, `col(n, c)`, `docof(n, d)`,
    /// read from the document's lines (`LineTable::place`), rows laid out over `Projected::locs`. A batch that makes
    /// one of them as rows (`Extra`, whose spans have places too) binds those rows instead (`Batch::made`).
    Loc(Place),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Line,
    EndLine,
    Col,
    Docof,
    Report,
    /// A token's (decision 0724 §3): `token_line_number`, `token_end_line_number`, `token_start_column` and
    /// `token_document`, over its document's tokens alone, which a node's `Loc` views leave out.
    TokenLine,
    TokenEndLine,
    TokenCol,
    TokenDocof,
}

impl Place {
    /// Whether it is a token's place.
    pub fn token(self) -> bool {
        matches!(self, Place::TokenLine | Place::TokenEndLine | Place::TokenCol | Place::TokenDocof)
    }
    /// The place it reads: a token's, its node's counterpart.
    pub fn base(self) -> Place {
        match self {
            Place::TokenLine => Place::Line,
            Place::TokenEndLine => Place::EndLine,
            Place::TokenCol => Place::Col,
            Place::TokenDocof => Place::Docof,
            p => p,
        }
    }
}

/// The relations of core.rerail a batch makes only for a program that reads them (its `reads`), T's exporter having
/// had none of them, so a program that reads none does no work and interns no text:
///
/// ```text
/// source(d, sp)          src_line(d, l, sp)     line_count(d, k)       node_text(n, s)
/// end_line(n, l)         col(n, c)              docof(n, d)
/// ```
///
/// with `sp` a span (`SPAN`). A file's lines are its facts' (`LineTable`, its language's line ends, decision 0612):
/// `src_line` each of them, the empty line after a final terminator included, and `line_count` the lines a linter
/// counts (that empty line left out). Every node, token and span is placed by its bytes on those lines
/// (`LineTable::place`): `line` the line of its start, `end_line` the line holding its end offset (a node ending with a
/// line terminator, as a module may, ends on the line after it), `col` its start's byte column. Spans have rows in
/// `text` (their text, terminators left out), `line`, `end_line` and `col`; `node_text` is a node's source text,
/// exactly.
/// `value(n, v)` is W's value of expression node `n` as a string (`matcher::file_values`: a clause's `value` in its
/// per-file context; Python's `str(v)` of a str, int, float, bool, None or Ellipsis), read off the document's tape
/// (`Document::tape`), no row where W does not know it or it is no scalar; `static_value(n, v)` the same with names
/// followed through their file-local bindings (W's `value.follow`). `value_type_of(n, t)` names the type of W's value
/// of `n` as W's `value.type` does (containers and bytes included, a JavaScript RegExp also `object`),
/// `static_value_type_of(n, t)` the type of the followed value (`static_value`'s), and
/// `value_type(v, t)` pairs `value`'s strings with those types: one row per string and type some node of the batch has
/// (the str `"12"` and the int `12` both give `12`). `comment(c, s)` is each comment's text without its marker
/// (`comment_body`); a comment no node is (`COMMENT`) has rows in `text` and `node_text` (its text, marker included),
/// `line`, `end_line` and `col` as a node's. `docof` has every node and every span (comments and matches included),
/// each with its document (a span's `sp >> 32`, as a node's). Rows hold string indexes, as `Batch::build`'s do.
///
/// In `core.rerail`'s shape (`Shape::Core`) a relation made here is the batch's, in place of `core_rr`'s rows or the `Loc`
/// view of that name (`Batch::build`), and its node rows cover that shape's anonymous tokens too (`Locs`); `comment`
/// is `core_rr`'s there (comments are nodes), so it is not made here.
///
///
/// And each `matchall_<k>(sp, m)` read (`preparation::text::TextRelations`, core.rerail's `match_all`): `m` each match of
/// regex `k` in span `sp`'s text, leftmost-first and non-overlapping (Rust's `find_iter`, as W's `regex` reads a
/// file), over every span above. A match is a span (`MATCH`) with rows in `text` (what it matched), `line`,
/// `end_line` and `col`, placed by its bytes as every span is (in a line, that line and the byte column in it).
///
/// And in `core.rerail`'s shape, `rx_span(p, c, j, g, m)` where read (`rr::lower`'s `match_all` and `match` over a span):
/// group `g` of match `j` (from 0) of regex `p` in span `c` is span `m` (`MATCH`, numbered with `match_all`'s), placed
/// as `match_all`'s. A span `c` is a document's `source` span, one of its `src_line` spans, a comment node, a node of a
/// kind, or a span an earlier pattern's group captured (`SpanIn`, decision 0081). Group "" is the whole match; a group
/// that takes no part in a match has no row. The spans are those `source` and `src_line` give here, so the two join.
#[derive(Default)]
struct Extra {
    source: bool,
    src_line: bool,
    line_count: bool,
    text: bool,
    /// `text` of the `source` and `src_line` spans: core.rerail's programs make it where a rule reads a copy of such a
    /// span's text (`Projection::wants_span_text`), T's wherever `text` is read.
    source_text: bool,
    line_text: bool,
    line: bool,
    end_line: bool,
    col: bool,
    node_text: bool,
    docof: bool,
    /// Whether the nodes' and tokens' places (`line`, `end_line`, `col`, `docof`) are made as rows: in core.rerail's
    /// shape they are the `Loc` view's, and only the spans' are rows (`places`, decision 0353).
    node_places: bool,
    value: bool,
    /// `rr_value_lit`: the literal values of documents W reads no values of, where `value` is answered on request
    /// (decision 0174): kept eager, as they are few.
    value_lit: bool,
    static_value: bool,
    static_value_type_of: bool,
    value_type_of: bool,
    value_type: bool,
    comment: bool,
    /// A match's own reads (decision 0724 §3, step 3), in core.rerail's shape: `match_text`, `match_document`,
    /// `match_line_number`, `match_end_line_number`, `match_start_column`. A match's id is its number in its document,
    /// in no node's space, so its rows are these, never a node read's.
    match_reads: MatchReads,
    /// A line's own reads (decision 0724 §3, step 3), in core.rerail's shape: `line_number`, `line_document`,
    /// `line_text`. A line's id is its number in its document (0 its whole source, `source`) with its kind, the line
    /// slot (decision 0724 §3: slot, line number, kind), in no node's space; so its text is read off the source by its
    /// id where a rule binds it (`text_any`, decision 0353 row 7), on the host and the device alike, and these rows are
    /// made only where a rule still reads it as rows.
    line_reads: LineReads,
    sources: Vector<[i64; 2]>,
    src_lines: Vector<[i64; 3]>,
    line_counts: Vector<[i64; 2]>,
    lines: Vector<[i64; 2]>,
    end_lines: Vector<[i64; 2]>,
    cols: Vector<[i64; 2]>,
    node_texts: Vector<[i64; 2]>,
    docofs: Vector<[i64; 2]>,
    /// The document's file's key (`Projected::file`), the `docof` of its spans: set per document.
    file: i64,
    values: Vector<[i64; 2]>,
    value_lits: Vector<[i64; 2]>,
    static_values: Vector<[i64; 2]>,
    static_value_types_of: Vector<[i64; 2]>,
    value_types_of: Vector<[i64; 2]>,
    value_types: BTreeSet<[i64; 2]>,
    comments: Vector<[i64; 2]>,
    /// The regexes of the `match_all` and `match_group` relations read (`Found`).
    matches: Vec<Found>,
    rx_span: bool,
    rx_spans: Vector<[i64; 5]>,
    /// A pattern's matches in a line's, node's or capture's text, by pattern and text, for the batch (decision 0081):
    /// each distinct text is scanned once. Each match's groups as (match, group, start, end), offsets in the text.
    rx_memo: HashMap<(usize, Box<str>), GroupSpans>,
    /// The last document's later spans (its comments no node is, then its matches and groups): how many, which take
    /// one run of the growth's ids (`Docs::later_ids`, plan "Chunk node numbers").
    later: u32,
}

/// Which of a match's own reads are made, and their rows (`Extra::match_reads`): each `[match, value]`.
#[derive(Default)]
struct MatchReads {
    own: bool,
    text: bool,
    document: bool,
    line: bool,
    end_line: bool,
    col: bool,
    texts: Vector<[i64; 2]>,
    documents: Vector<[i64; 2]>,
    lines: Vector<[i64; 2]>,
    end_lines: Vector<[i64; 2]>,
    cols: Vector<[i64; 2]>,
}

/// Which of a line's own reads are made, and their rows (`Extra::line_reads`): each `[line, value]`.
#[derive(Default)]
struct LineReads {
    own: bool,
    number: bool,
    document: bool,
    text: bool,
    end_line: bool,
    col: bool,
    numbers: Vector<[i64; 2]>,
    documents: Vector<[i64; 2]>,
    texts: Vector<[i64; 2]>,
    end_lines: Vector<[i64; 2]>,
    cols: Vector<[i64; 2]>,
}

/// A text's matches of one pattern: each match's groups as (match, group, start, end), offsets in the text.
type GroupSpans = Arc<[(u32, u32, u32, u32)]>;

/// Regex `k`'s rows: its matches (`matchall_<k>(sp, m)`, when read) and their named groups' spans
/// (`matchgroup_<k>(sp, m, g, gsp)`, when read; `g` a string index), with one numbering of `m` for both.
struct Found {
    k: usize,
    regex: Arc<regex::Regex>,
    all: bool,
    groups: bool,
    rows: Vector<[i64; 2]>,
    group_rows: Vector<[i64; 4]>,
}

/// A span made for a document: its id and its bytes.
type MadeSpan = (i64, std::ops::Range<usize>);

impl Extra {
    fn new(reads: &BTreeSet<String>, matches: &[Arc<regex::Regex>], shape: Shape, [source_text, line_text]: [bool; 2]) -> Self {
        let mut extra = Self::made(reads, matches, shape, [source_text, line_text]);
        // In core.rerail's shape a node's and a position's places are views of the tape (`View::Loc`): made as rows only
        // where spans are, which have places too (decision 0353 step 3). Made for every node and token beside the
        // views, they were hogql's 0.1 s and 255 MB a run, for a program that read no span.
        if shape == Shape::Core && !extra.spans() {
            (extra.end_line, extra.col, extra.docof) = (false, false, false);
        }
        extra
    }

    /// What the program's reads ask `Extra` to make.
    fn made(reads: &BTreeSet<String>, matches: &[Arc<regex::Regex>], shape: Shape, [source_text, line_text]: [bool; 2]) -> Self {
        let read = |rel: &str| reads.contains(rel);
        Self {
            source: read("source"),
            src_line: read("src_line"),
            line_count: read("line_count"),
            text: read("text"),
            source_text: (read("text") || read("line_text")) && source_text,
            line_text: (read("text") || read("line_text")) && line_text,
            line: read("line"),
            end_line: read("end_line"),
            col: read("col"),
            node_text: read("node_text"),
            docof: read("docof"),
            value: read("value"),
            value_lit: read("rr_value_lit"),
            static_value: read("static_value"),
            static_value_type_of: read("static_value_type_of"),
            value_type_of: read("value_type_of"),
            value_type: read("value_type"),
            comment: shape == Shape::T && read("comment"),
            rx_span: shape == Shape::Core && read("rx_span"),
            node_places: shape != Shape::Core,
            line_reads: LineReads {
                own: shape == Shape::Core,
                number: read("line_number"),
                document: read("line_document"),
                text: read("line_text"),
                end_line: read("line_end_line_number"),
                col: read("line_start_column"),
                ..LineReads::default()
            },
            match_reads: MatchReads {
                own: shape == Shape::Core,
                text: read("match_text"),
                document: read("match_document"),
                line: read("match_line_number"),
                end_line: read("match_end_line_number"),
                col: read("match_start_column"),
                ..MatchReads::default()
            },
            matches: matches
                .iter()
                .enumerate()
                .map(|(k, regex)| Found {
                    k,
                    regex: Arc::clone(regex),
                    all: read(&format!("{}{k}", crate::code_rule_dsl::logic::strings::MATCHES)),
                    groups: read(&format!("{}{k}", crate::code_rule_dsl::logic::strings::GROUPS)),
                    rows: rerail_blocks::vector::Vector::new(),
                    group_rows: rerail_blocks::vector::Vector::new(),
                })
                .filter(|found| found.all || found.groups)
                .collect(),
            ..Self::default()
        }
    }

    /// Whether spans are made (their matches' too), with places in `line`, `end_line` and `col`.
    fn spans(&self) -> bool {
        self.source || self.src_line || self.comment || self.rx_span
    }

    /// Whether `line` is made as rows rather than read off the node view: spans have lines too (in core.rerail's shape
    /// the spans' alone, after the `Loc` view's rows: `places::Places`).
    fn line_rows(&self) -> bool {
        self.line && self.spans()
    }

    /// A span's rows in `text` (into `text`, with `text_too`), `line`, `end_line` and `col` (its start's byte column).
    #[allow(clippy::too_many_arguments)]
    fn span(&mut self, sp: i64, first: usize, last: usize, col: usize, body: &str, text_too: bool, text: &mut Vector<[i64; 2]>, string: &mut dyn FnMut(&str) -> usize) {
        if self.docof {
            self.docofs.push([sp, self.file]);
        }
        if self.text && text_too {
            text.push([sp, string(body) as i64]);
        }
        if self.line_rows() {
            self.lines.push([sp, first as i64]);
        }
        if self.end_line {
            self.end_lines.push([sp, last as i64]);
        }
        if self.col {
            self.cols.push([sp, col as i64]);
        }
    }

    /// Line `sp`'s rows, starting on line `first` (the whole source on its first), its text `body` made where
    /// `text_too` (`span`'s, a line's own reads where its ids are its own: `LineReads`).
    #[allow(clippy::too_many_arguments)]
    fn line_span(&mut self, sp: i64, first: usize, last: usize, body: &str, text_too: bool, text: &mut Vector<[i64; 2]>, string: &mut dyn FnMut(&str) -> usize) {
        if !self.line_reads.own {
            return self.span(sp, first, last, 0, body, text_too, text, string);
        }
        let r = &mut self.line_reads;
        // Its number is the line it starts on: its own, and the whole source's first (`LineTable::place`).
        if r.number {
            r.numbers.push([sp, first as i64]);
        }
        if r.document {
            r.documents.push([sp, self.file]);
        }
        if r.text && text_too {
            r.texts.push([sp, string(body) as i64]);
        }
        // Its end is the line holding its last byte (the whole source's last line), and it starts at column 0.
        if r.end_line {
            r.end_lines.push([sp, last as i64]);
        }
        if r.col {
            r.cols.push([sp, 0]);
        }
    }

    /// Match `m`'s rows (`span`'s, a match's own reads where its ids are its own: `MatchReads`).
    fn match_span(&mut self, m: i64, first: usize, last: usize, col: usize, body: &str, text: &mut Vector<[i64; 2]>, string: &mut dyn FnMut(&str) -> usize) {
        if !self.match_reads.own {
            return self.span(m, first, last, col, body, true, text, string);
        }
        let r = &mut self.match_reads;
        if r.document {
            r.documents.push([m, self.file]);
        }
        if r.text {
            r.texts.push([m, string(body) as i64]);
        }
        if r.line {
            r.lines.push([m, first as i64]);
        }
        if r.end_line {
            r.end_lines.push([m, last as i64]);
        }
        if r.col {
            r.cols.push([m, col as i64]);
        }
    }

    /// Document `p`'s node rows: `line`, `end_line`, `col`, `node_text` and `docof`; and `line`, `end_line`, `col` and
    /// `docof` of `core.rerail`'s anonymous tokens (`Locs`), which follow the nodes. A guest's nodes are placed in its file
    /// (`Locs::place`, decision 0055).
    fn nodes(&mut self, p: &Projected, string: &mut dyn FnMut(&str) -> usize) {
        let f = p.f();
        let ends = p.extra.as_ref().map_or(0..0, |x| p.len() + x.ends_from()..p.len() + x.ends_from() + x.ends);
        let guest = p.extra.as_deref().filter(|x| x.host.is_some());
        // Every place by its bytes (`LineTable::place`): a guest's in its host's lines.
        let place = |span: [u32; 2]| match guest {
            Some(x) => x.place(span),
            None => f.lines.place(span),
        };
        // In core.rerail's shape a node's place is the `Loc` view's (`places`): only its text is a row here.
        let (line, end_line, col) = (self.line_rows() && self.node_places, self.end_line && self.node_places, self.col && self.node_places);
        let mut placed = |n: i64, span: [u32; 2]| {
            let (first, last, c) = place(span);
            if line {
                self.lines.push([n, i64::from(first)]);
            }
            if end_line {
                self.end_lines.push([n, i64::from(last)]);
            }
            if col {
                self.cols.push([n, i64::from(c)]);
            }
        };
        if line || end_line || col {
            for (_, id, n) in p.node_ids() {
                placed(n, [f.start(id), f.end(id)]);
            }
            for (local, _, n) in p.token_ids() {
                placed(n, p.span(local));
            }
            // Each node's end point (`end_point`, where a program reads it): placed where the node ends.
            for local in ends.clone() {
                placed(p.global(local), p.span(local));
            }
        }
        if self.node_text {
            for (_, id, n) in p.node_ids() {
                self.node_texts.push([n, string(f.text(id)) as i64]);
            }
        }
        if self.docof && self.node_places {
            let key = i64::from(p.file());
            self.docofs.extend(p.node_ids().chain(p.token_ids()).map(|(_, _, n)| n).chain(ends.map(|local| p.global(local))).map(|n| [n, key]));
        }
    }

    /// `core_rr`'s literal values (n, v, v's type), of documents W reads no values of (`Dialect::values`), in the
    /// value relations made here: `value` and `static_value` (no names to follow), `static_value_type_of` and
    /// `value_type`.
    fn literal_values(&mut self, rows: impl Iterator<Item = [i64; 3]>) {
        for [n, v, t] in rows {
            if self.value {
                self.values.push([n, v]);
            }
            if self.value_lit {
                self.value_lits.push([n, v]);
            }
            if self.static_value {
                self.static_values.push([n, v]);
            }
            if self.static_value_type_of {
                self.static_value_types_of.push([n, t]);
            }
            if self.value_type_of {
                self.value_types_of.push([n, t]);
            }
            if self.value_type {
                self.value_types.insert([v, t]);
            }
        }
    }

    /// Document `p`'s W values, read off its tape (`Document::tape`): a file's, or an embedded program's that keeps
    /// one (a Vue view, decision 0222).
    fn values(&mut self, p: &Projected, d: &Document, dialect: Option<&Dialect>, string: &mut dyn FnMut(&str) -> usize) -> StoreResult<()> {
        let f = p.f();
        let plain = self.value || self.value_type_of || self.value_type;
        // A text-only document has no node, so no value; a document of a family W reads no values of has none of W's
        // (`literal_values`).
        let follow = self.static_value || self.static_value_type_of;
        if (plain || follow) && dialect.is_some_and(|d| d.values) {
            let owned;
            let (tape, file): (&crate::code_rule_dsl::tape::TapeDoc, &dyn crate::code_rule_dsl::facts::core::SourceFile) = match &d.tape {
                Some((tape, file)) => (tape, file.as_ref()),
                None => match (
                    d.facts.tape.as_ref(),
                    d.facts.grammar(),
                    crate::code_rule_dsl::language::from_tape_tag(d.facts.tag).and_then(crate::code_rule_dsl::language::label),
                ) {
                    (Some(tape), Some(grammar), Some(lang)) => {
                        owned = (
                            crate::code_rule_dsl::tape::TapeDoc::over(Arc::clone(tape), Arc::clone(grammar), Arc::clone(&d.facts.lines)),
                            crate::code_rule_dsl::facts::core::Source { language: lang.to_owned(), source: Arc::clone(&d.facts.source) },
                        );
                        (&owned.0, &owned.1)
                    }
                    _ => return Err(StoreError::Invalid(format!("{}: W's values need the document's tape", d.path))),
                },
            };
            if tape.transducer_len() != f.len() {
                return Err(StoreError::Invalid(format!("{}: the tape is not the one the facts were read off", d.path)));
            }
            let (value, value_type_of, value_type) = (self.value, self.value_type_of, self.value_type);
            let (static_value, static_value_type_of) = (self.static_value, self.static_value_type_of);
            let (values, static_values, types_of, types) = (&mut self.values, &mut self.static_values, &mut self.value_types_of, &mut self.value_types);
            let static_types_of = &mut self.static_value_types_of;
            let Some(reader) = crate::code_rule_dsl::facts::core::value_reader() else {
                return Err(StoreError::Invalid(format!("{}: no reader of W's values is registered", d.path)));
            };
            reader.values(tape, file, plain, follow, &mut |followed, ordinal, v, names| {
                let local = p.local_of_node(ordinal);
                if local == NONE {
                    return;
                }
                // A value's text is interned only for a relation that holds it.
                let v = v.filter(|_| (followed && static_value) || (!followed && (value || value_type))).map(|v| string(&v) as i64);
                let n = p.global(local);
                if followed {
                    static_values.extend(v.map(|v| [n, v]));
                    if static_value_type_of {
                        static_types_of.extend(names.iter().map(|name| [n, string(name) as i64]));
                    }
                    return;
                }
                if value && let Some(v) = v {
                    values.push([n, v]);
                }
                for name in names {
                    let t = string(name) as i64;
                    if value_type_of {
                        types_of.push([n, t]);
                    }
                    if value_type && let Some(v) = v {
                        types.insert([v, t]);
                    }
                }
            });
        }
        Ok(())
    }

    /// Document `p`'s rows (its `Document` `d`, its grammar's kinds `dialect`, none for a text-only document);
    /// `rx`: `rx_span`'s patterns, the spans each
    /// runs over and its block program, and `ends` (by pattern) the bytes of the document's source a match can end
    /// after, where the batch ran the pattern's block program (decision 0081 §3).
    #[allow(clippy::too_many_arguments)]
    fn document(&mut self, p: &Projected, d: &Document, dialect: Option<&Dialect>, rx: &[core_rr::SpanPattern<'_>], ends: &[Option<Vector<u64>>], text: &mut Vector<[i64; 2]>, string: &mut dyn FnMut(&str) -> usize) -> StoreResult<()> {
        let f = p.f();
        self.values(p, d, dialect, string)?;
        self.nodes(p, string);
        self.file = i64::from(p.file());
        let key = i64::from(p.key());
        use granules::ExtraSpan;
        // A line's id is its number with its kind, the line slot (decision 0724 §3), whether its reads are its own or
        // its node counterparts': its text is then read in place by its id (`text_any`, decision 0353 row 7). As its bare
        // number (`Located::of(key, l)`, 7622dea3e2), no reader could tell it from node l, and its text was made as rows.
        let span = |kind: ExtraSpan, i: usize| extra_span(key, kind, u32::try_from(i).unwrap_or(u32::MAX));
        let source = f.source.as_str();
        self.later = 0;
        if self.comment && let Some(dialect) = dialect {
            use crate::code_rule_dsl::language::is_comment_kind;
            let mut k = 0;
            for (id, up) in f.with_parents(0, f.len() as u32) {
                // A comment kind's node, not inside another (Rust's doc comment parts are not comments).
                if !f.named(id) || !is_comment_kind(dialect.name(f, id)) || up.is_some_and(|q| is_comment_kind(dialect.name(f, q))) {
                    continue;
                }
                let whole = f.text(id);
                let c = match p.local_of_node(id) {
                    NONE => {
                        k += 1;
                        let c = span(ExtraSpan::Comment, k)?;
                        let (first, last, col) = f.lines.place([f.start(id), f.end(id)]);
                        self.span(c, first as usize, last as usize, col as usize, whole, true, text, string);
                        if self.node_text {
                            self.node_texts.push([c, string(whole) as i64]);
                        }
                        c
                    }
                    local => p.global(local),
                };
                self.comments.push([c, string(comment_body(whole)) as i64]);
            }
            self.later = k as u32;
        }
        if !(self.spans() || self.line_count) {
            return Ok(());
        }
        // Its lines are the facts' (`LineTable`, the language's): the one definition of a line and of a place.
        let lines = &f.lines;
        if self.line_count {
            self.line_counts.push([key, lines.counted() as i64]);
        }
        let mut made: Vec<MadeSpan> = Vec::new();
        // `rx_span`'s containers among them: the source's and the lines' (indexes in `made`).
        let (mut source_at, mut lines_at) = (None, 0..0);
        if self.source {
            let sp = span(ExtraSpan::Line, 0)?;
            self.sources.push([key, sp]);
            let (first, last, _) = lines.place([0, source.len() as u32]);
            self.line_span(sp, first as usize, last as usize, source, self.source_text, text, string);
            source_at = Some(made.len());
            made.push((sp, 0..source.len()));
        }
        if self.src_line {
            lines_at.start = made.len();
            for l in 1..=lines.count() {
                let sp = span(ExtraSpan::Line, l)?;
                let [a, b] = lines.text_of(l, source.as_bytes()).map(|at| at as usize);
                self.src_lines.push([key, l as i64, sp]);
                self.line_span(sp, l, l, &source[a..b], self.line_text, text, string);
                made.push((sp, a..b));
            }
            lines_at.end = made.len();
        }
        // Each regex's matches in each span, and their named groups, numbered through the document.
        // A match keeps its own `ExtraSpan::Match` slot (as a line keeps `ExtraSpan::Line`, decision 0724 §3), so
        // its id never collides with an AST node's id when a reader (`rr_host::spans`) inspects a finding's `at`.
        let mut next: usize = 0;
        let mut id = |_: &Projected| -> StoreResult<i64> {
            next += 1;
            span(ExtraSpan::Match, next - 1)
        };
        // A piece of span `r` (`at` within it): placed by its bytes, as every span is.
        let place = |r: &std::ops::Range<usize>, at: std::ops::Range<usize>| {
            let (first, last, col) = lines.place([(r.start + at.start) as u32, (r.start + at.end) as u32]);
            (first as usize, last as usize, col as usize)
        };
        for k in 0..self.matches.len() {
            let (regex, groups) = (Arc::clone(&self.matches[k].regex), self.matches[k].groups);
            let names: Vec<&str> = regex.capture_names().flatten().collect();
            for (sp, r) in &made {
                let body = &source[r.clone()];
                for captures in regex.captures_iter(body) {
                    let found = captures.get(0).expect("group 0 always matches");
                    let m = id(p)?;
                    self.matches[k].rows.push([*sp, m]);
                    let (first, last, col) = place(r, found.range());
                    self.match_span(m, first, last, col, found.as_str(), text, string);
                    if !groups {
                        continue;
                    }
                    // A group that takes no part in the match has no row.
                    for name in &names {
                        let Some(group) = captures.name(name) else { continue };
                        let g = id(p)?;
                        self.matches[k].group_rows.push([*sp, m, string(name) as i64, g]);
                        let (first, last, col) = place(r, group.range());
                        self.match_span(g, first, last, col, group.as_str(), text, string);
                    }
                }
            }
        }
        // `rx_span`: each pattern over its spans, `j` each match in one (decision 0081). A container is a span made
        // here, a node (a comment, a node of a kind) or a span an earlier pattern's group captured: its id and its bytes.
        type Container = (i64, std::ops::Range<usize>);
        let rx = if self.rx_span { rx } else { &[] };
        let nodes_of = |test: &dyn Fn(&str) -> bool| -> Vec<Container> {
            match dialect {
                Some(dialect) => p
                    .node_ids()
                    .filter(|&(_, x, _)| test(dialect.name(f, x)))
                    .map(|(_, x, n)| (n, f.start(x) as usize..f.end(x) as usize))
                    .collect(),
                None => Vec::new(),
            }
        };
        // The children of the nodes of one kind (`SpanIn::ChildOf`).
        let children_of = |kind: &str| -> Vec<Container> {
            match dialect {
                Some(dialect) => p
                    .walk_up()
                    .zip(p.node_ids())
                    .filter(|&((_, _, up), _)| up.is_some_and(|(_, q)| dialect.name(f, q) == kind))
                    .map(|((_, x, _), (_, _, n))| (n, f.start(x) as usize..f.end(x) as usize))
                    .collect(),
                None => Vec::new(),
            }
        };
        // Spans each (pattern, group) captured in this document: the containers of a `SpanIn::Capture`. A capture's
        // container is made by an earlier pattern: patterns run once theirs has; patterns whose containers wait on each
        // other (a cycle of captures) run in order, with what is made by then.
        let mut captured: HashMap<(&str, &str), Vec<Container>> = HashMap::new();
        let mut done = vec![false; rx.len()];
        let mut force = false;
        // Bytes scanned, reported as profile work.
        let mut scanned = 0u64;
        // The (pattern, container) pairs scanned so far: a pattern listed under overlapping `SpanIn`s scans each
        // container once.
        let mut scanned_once: std::collections::HashSet<(i64, i64)> = std::collections::HashSet::new();
        while !done.iter().all(|d| *d) {
            let mut progressed = false;
            for (i, (within, pattern, re, prefilter)) in rx.iter().enumerate() {
                use crate::code_rule_dsl::logic::front::ast::SpanIn;
                if done[i] {
                    continue;
                }
                if !force
                    && let SpanIn::Capture(from, _) = within
                    && rx.iter().enumerate().any(|(k, (_, q, _, _))| !done[k] && k != i && *q == from.as_str())
                {
                    continue;
                }
                done[i] = true;
                progressed = true;
                // The source is scanned once per pattern (decision 0042 §3); a line's, node's or capture's text once
                // per distinct text in the batch (0042 §2, `rx_memo`), its matches placed at each span holding it.
                let (mut containers, memo): (Vec<Container>, bool) = match within {
                    SpanIn::Source => (source_at.map(|i| made[i].clone()).into_iter().collect(), false),
                    SpanIn::Line => (made[lines_at.clone()].to_vec(), true),
                    SpanIn::Comment => (nodes_of(&core_rr::is_comment), true),
                    SpanIn::Kind(k) => (nodes_of(&|name| name == k.as_str()), true),
                    SpanIn::ChildOf(k) => (children_of(k.as_str()), true),
                    SpanIn::Capture(from, g) => (captured.get(&(from.as_str(), g.as_str())).cloned().unwrap_or_default(), true),
                };
                let pat = string(pattern) as i64;
                containers.retain(|(c, _)| scanned_once.insert((pat, *c)));
                let names: Vec<Option<&str>> = re.capture_names().enumerate().map(|(g, n)| if g == 0 { Some("") } else { n }).collect();
                // The bytes a match can end after (decision 0081 §3), from the batch's run of the block programs: a
                // source or line where none can is not scanned.
                let made_ends;
                let ends = match (ends.get(i).and_then(Option::as_ref), prefilter) {
                    (Some(e), _) => Some(e.as_slice()),
                    (None, Some(f)) => {
                        made_ends = f.ends(source.as_bytes());
                        Some(&made_ends[..])
                    }
                    (None, None) => None,
                };
                for (c, r) in &containers {
                    if let Some(ends) = &ends
                        && !crate::code_rule_dsl::facts::span_prefilter::any_in(ends, r.start, r.end)
                    {
                        continue;
                    }
                    let body = &source[r.clone()];
                    let found: GroupSpans = if memo && body.len() <= core_rr::RX_MEMO_TEXT {
                        match self.rx_memo.get(&(pat as usize, Box::from(body))) {
                            Some(found) => Arc::clone(found),
                            None => {
                                scanned += body.len() as u64;
                                let found = core_rr::scan(re, &names, body);
                                self.rx_memo.insert((pat as usize, Box::from(body)), Arc::clone(&found));
                                found
                            }
                        }
                    } else {
                        scanned += body.len() as u64;
                        core_rr::scan(re, &names, body)
                    };
                    for &(j, g, s0, e0) in found.iter() {
                        let name = names[g as usize].expect("a named group");
                        let at = s0 as usize..e0 as usize;
                        let m = id(p)?;
                        self.rx_spans.push([pat, *c, i64::from(j), string(name) as i64, m]);
                        let (first, last, col) = place(r, at.clone());
                        self.match_span(m, first, last, col, &body[at.clone()], text, string);
                        captured.entry((*pattern, name)).or_default().push((m, r.start + at.start..r.start + at.end));
                    }
                }
            }
            force = !progressed;
        }
        if !rx.is_empty() {
            crate::code_rule_dsl::logic::profile::work(crate::code_rule_dsl::logic::profile::Unit::Byte, scanned);
        }
        if !self.match_reads.own {
            self.later += next as u32;
        }
        Ok(())
    }

    /// The relations read, their strings as atoms (`atom` of a string index), and the `match_all` relations read.
    #[allow(clippy::type_complexity)]
    fn relations(self, atom: &dyn Fn(i64) -> i64, relation: Make) -> (Vec<(&'static str, Relation)>, Vec<(String, Relation)>) {
        let mut out = Vec::new();
        if self.source {
            out.push(("source", relation(&["d", "sp"], &mut self.sources.iter().map(|r| r.iter().copied().collect::<rerail_facts_base::code_rule_dsl::facts::vtab::Row>()))));
        }
        if self.src_line {
            out.push(("src_line", relation(&["d", "l", "sp"], &mut self.src_lines.iter().map(|r| r.iter().copied().collect::<rerail_facts_base::code_rule_dsl::facts::vtab::Row>()))));
        }
        if self.line_count {
            out.push(("line_count", relation(&["d", "k"], &mut self.line_counts.iter().map(|r| r.iter().copied().collect::<rerail_facts_base::code_rule_dsl::facts::vtab::Row>()))));
        }
        if self.line_rows() {
            out.push(("line", relation(&["n", "l"], &mut self.lines.iter().map(|r| r.iter().copied().collect::<rerail_facts_base::code_rule_dsl::facts::vtab::Row>()))));
        }
        if self.end_line {
            out.push(("end_line", relation(&["n", "l"], &mut self.end_lines.iter().map(|r| r.iter().copied().collect::<rerail_facts_base::code_rule_dsl::facts::vtab::Row>()))));
        }
        if self.col {
            out.push(("col", relation(&["n", "c"], &mut self.cols.iter().map(|r| r.iter().copied().collect::<rerail_facts_base::code_rule_dsl::facts::vtab::Row>()))));
        }
        if self.node_text {
            out.push(("node_text", relation(&["n", "s"], &mut self.node_texts.iter().map(|&[n, s]| rerail_facts_base::row![n, atom(s)])).with_atoms(&[false, true])));
        }
        if self.docof {
            out.push(("docof", relation(&["n", "d"], &mut self.docofs.iter().map(|r| r.iter().copied().collect::<rerail_facts_base::code_rule_dsl::facts::vtab::Row>()))));
        }
        if self.value {
            out.push(("value", relation(&["n", "v"], &mut self.values.iter().map(|&[n, v]| rerail_facts_base::row![n, atom(v)])).with_atoms(&[false, true])));
        }
        if self.value_lit {
            out.push(("rr_value_lit", relation(&["n", "v"], &mut self.value_lits.iter().map(|&[n, v]| rerail_facts_base::row![n, atom(v)])).with_atoms(&[false, true])));
        }
        if self.static_value {
            out.push(("static_value", relation(&["n", "v"], &mut self.static_values.iter().map(|&[n, v]| rerail_facts_base::row![n, atom(v)])).with_atoms(&[false, true])));
        }
        if self.static_value_type_of {
            out.push(("static_value_type_of", relation(&["n", "t"], &mut self.static_value_types_of.iter().map(|&[n, t]| rerail_facts_base::row![n, atom(t)])).with_atoms(&[false, true])));
        }
        if self.value_type_of {
            out.push(("value_type_of", relation(&["n", "t"], &mut self.value_types_of.iter().map(|&[n, t]| rerail_facts_base::row![n, atom(t)])).with_atoms(&[false, true])));
        }
        if self.value_type {
            out.push(("value_type", relation(&["v", "t"], &mut self.value_types.iter().map(|&[v, t]| rerail_facts_base::row![atom(v), atom(t)])).with_atoms(&[true, true])));
        }
        if self.comment {
            out.push(("comment", relation(&["n", "s"], &mut self.comments.iter().map(|&[n, s]| rerail_facts_base::row![n, atom(s)])).with_atoms(&[false, true])));
        }
        if self.rx_span {
            out.push(("rx_span", relation(&["p", "c", "j", "g", "m"], &mut self.rx_spans.iter().map(|&[p, c, j, g, m]| rerail_facts_base::row![atom(p), c, j, atom(g), m])).with_atoms(&[true, false, false, true, false])));
        }
        let l = &self.line_reads;
        for (on, name, rows) in [
            (l.number, "line_number", &l.numbers),
            (l.document, "line_document", &l.documents),
            (l.text, "line_text", &l.texts),
            (l.end_line, "line_end_line_number", &l.end_lines),
            (l.col, "line_start_column", &l.cols),
        ] {
            if on && l.own {
                let columns = crate::code_rule_dsl::facts::core::input_columns(name).expect("a typed read's columns");
                let made = relation(columns, &mut rows.iter().map(|&[x, v]| if name == "line_text" { rerail_facts_base::row![x, atom(v)] } else { rerail_facts_base::row![x, v] }));
                out.push((name, if name == "line_text" { made.with_atoms(&[false, true]) } else { made }));
            }
        }
        let r = &self.match_reads;
        for (on, name, rows) in [(r.text, "match_text", &r.texts), (r.document, "match_document", &r.documents), (r.line, "match_line_number", &r.lines), (r.end_line, "match_end_line_number", &r.end_lines), (r.col, "match_start_column", &r.cols)] {
            if on && r.own {
                // Its columns are its node counterpart's (`facts::core::input_columns`).
                let columns = crate::code_rule_dsl::facts::core::input_columns(name).expect("a typed read's columns");
                let made = relation(columns, &mut rows.iter().map(|&[m, v]| if name == "match_text" { rerail_facts_base::row![m, atom(v)] } else { rerail_facts_base::row![m, v] }));
                out.push((name, if name == "match_text" { made.with_atoms(&[false, true]) } else { made }));
            }
        }
        let mut matched = Vec::new();
        for found in self.matches {
            if found.all {
                matched.push((format!("{}{}", crate::code_rule_dsl::logic::strings::MATCHES, found.k), relation(&["sp", "m"], &mut found.rows.iter().map(|r| r.iter().copied().collect::<rerail_facts_base::code_rule_dsl::facts::vtab::Row>()))));
            }
            if found.groups {
                let rows = &mut found.group_rows.iter().map(|&[sp, m, g, gsp]| rerail_facts_base::row![sp, m, atom(g), gsp]);
                matched.push((format!("{}{}", crate::code_rule_dsl::logic::strings::GROUPS, found.k), relation(&["sp", "m", "g", "gsp"], rows).with_atoms(&[false, false, true, false])));
            }
        }
        (out, matched)
    }
}

/// The small relations of a document's nodes, with string indexes: `text(n, s)`, `intval(n, v)`, `op(n, s)` (T's,
/// also bound as `op_t`), and the text relations (decision 0037) `name(n, s)` (an identifier's text, an attribute's
/// dotted text), `str(n, s)` (a string literal's content, between its quotes) and `strprefix(n, p)` (its prefix,
/// lowercased). In `core.rerail`'s shape only `intval` and T's `op`: `core_rr` makes the others as `core.rerail` states them.
#[derive(Default)]
struct NodeRows {
    text: Vector<[i64; 2]>,
    intval: Vector<[i64; 2]>,
    op: Vector<[i64; 2]>,
    name: Vector<[i64; 2]>,
    strs: Vector<[i64; 2]>,
    strprefix: Vector<[i64; 2]>,
}

impl NodeRows {
    /// The bytes of its rows so far (a copy's size, decision 0353's row 7).
    fn bytes(&self) -> usize {
        std::mem::size_of_val(self.text.as_slice()) + std::mem::size_of_val(self.intval.as_slice()) + std::mem::size_of_val(self.op.as_slice()) + std::mem::size_of_val(self.name.as_slice()) + std::mem::size_of_val(self.strs.as_slice()) + std::mem::size_of_val(self.strprefix.as_slice())
    }
}

/// T's per-node relations (`NodeRows`), each at most one value a node: `text`, `name`, `str`, `strprefix`, `intval` and
/// `op` (`op_t` in `core.rerail`'s shape). A rule that binds the node reads its value (`t_value`) where the join reaches
/// it, `@rr_node_*` in T's shape (decision 0353 step 3, row 7); one that does not reads the rows `NodeRows` makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TRel {
    Text,
    Name,
    Str,
    Strprefix,
    Intval,
    Op,
}

impl TRel {
    pub const ALL: [TRel; 6] = [TRel::Text, TRel::Name, TRel::Str, TRel::Strprefix, TRel::Intval, TRel::Op];
    /// The relation's name in T's shape (`op`'s is `op_t` in `core.rerail`'s).
    pub fn relation(self, core: bool) -> &'static str {
        match self {
            TRel::Text => "text",
            TRel::Name => "name",
            TRel::Str => "str",
            TRel::Strprefix => "strprefix",
            TRel::Intval => "intval",
            TRel::Op if core => "op_t",
            TRel::Op => "op",
        }
    }
    /// The node read that answers it in T's shape (`LongTexts::node_read`).
    pub fn read(self) -> &'static str {
        match self {
            // Not `rr_node_text_any`, any node's text (`node_text` on request): T's `text` holds a token's alone.
            TRel::Text => "rr_node_t_text",
            TRel::Name => "rr_node_name",
            TRel::Str => "rr_node_str",
            TRel::Strprefix => "rr_node_strprefix",
            TRel::Intval => "rr_node_intval",
            TRel::Op => "rr_node_op_t",
        }
    }
}

/// Node `id`'s value in T's relation `rel`, its class `class`: what `NodeRows` makes and a node read reads, the one
/// definition (`intval`'s in decimal).
pub(super) fn t_value(rel: TRel, class: Class, f: FactsIn<'_>, dialect: &Dialect, id: u32) -> Option<String> {
    match (rel, class) {
        (TRel::Text | TRel::Name, Class::Text) => {
            let t = f.text(id);
            (!t.contains(['\t', '\n', '\r', '\\'])).then(|| t.to_owned())
        }
        (TRel::Name, Class::Attribute) => dialect.dotted(f, id),
        (TRel::Str, Class::String) => dialect.string(f, id).and_then(|(_, content)| content.map(str::to_owned)),
        (TRel::Strprefix, Class::String) => dialect.string(f, id).map(|(prefix, _)| prefix),
        (TRel::Intval, Class::Integer) => f.text(id).replace('_', "").parse::<i64>().ok().map(|v| v.to_string()),
        (TRel::Op, Class::Operator) => {
            let operator = dialect.operator.filter(|&o| o != 0);
            f.children(id).iter().find(|&&c| operator == Some(f.field(c))).map(|&o| dialect.name(f, o).to_owned())
        }
        // `async def`: the keyword is an anonymous child, recorded as the definition's modifier.
        // `async for`, `async with` likewise.
        (TRel::Op, Class::FunctionDefinition | Class::AsyncStatement) if f.children(id).first().is_some_and(|&k| dialect.name(f, k) == "async") => Some("async".to_owned()),
        (TRel::Op, Class::FunctionItem)
            if f.children(id).iter().any(|&m| dialect.name(f, m) == "function_modifiers" && f.tokens(m).iter().any(|k| dialect.atom_name(k.kind) == "async")) =>
        {
            Some("async".to_owned())
        }
        _ => None,
    }
}

impl NodeRows {
    /// Document `p`'s rows of the relations `wants` names (by `TRel::ALL`'s order), each node's `t_value`.
    fn document(&mut self, p: &Projected, dialect: &Dialect, wants: [bool; 6], string: &mut dyn FnMut(&str) -> usize) {
        let f = p.f();
        let wanted: Vec<TRel> = TRel::ALL.into_iter().zip(wants).filter(|&(_, w)| w).map(|(r, _)| r).collect();
        for (_, id, n) in p.node_ids() {
            let class = dialect.class(f, id);
            for &rel in &wanted {
                let Some(v) = t_value(rel, class, f, dialect, id) else { continue };
                let row = match rel {
                    TRel::Intval => [n, v.parse::<i64>().expect("intval's decimal")],
                    _ => [n, string(&v) as i64],
                };
                match rel {
                    TRel::Text => &mut self.text,
                    TRel::Name => &mut self.name,
                    TRel::Str => &mut self.strs,
                    TRel::Strprefix => &mut self.strprefix,
                    TRel::Intval => &mut self.intval,
                    TRel::Op => &mut self.op,
                }
                .push(row);
            }
        }
    }
}

/// Every batch built in a test, by its documents' keys, held weakly: a run releases its batches when it returns
/// (`logic::rr::tests`), so a chunk's facts are not kept by a binding past it.
#[cfg(any(test, feature = "test-hooks"))]
pub static BATCHES: parking_lot::Mutex<Vec<(Vec<u32>, std::sync::Weak<Batch>)>> = parking_lot::Mutex::new(Vec::new());

impl Batch {
    /// The batch of `documents` (their keys distinct), none of them made (decision 0494): a document's projection is
    /// made on its first read, its rows in a group with those the read needs (`ensure`). What a group makes is named
    /// here, by an empty group's relations. `wave` runs the program's `ast` matchers over a group's tapes. `given`:
    /// documents' views' counts, by key, as the documents' table keeps them (decision 0494), which the views' row
    /// space is counted from where given; a document made whose counts differ fails, named.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        store: &dyn FactStore,
        documents: Vec<impl Into<Input>>,
        projection: &Projection,
        matches: &[Arc<regex::Regex>],
        markers: &[String],
        metal: bool,
        wave: Option<(Matchers, crate::code_rule_dsl::facts::nearest::Binding)>,
        given: &HashMap<u32, made::ViewCounts>,
    ) -> StoreResult<Arc<Self>> {
        Self::add(&mut Growth::default(), store, inputs(documents), projection, matches, markers, metal, wave, given, false).map(|(batch, _)| batch)
    }

    /// A batch with every document made, as one group, and that group's rows: the small relations, the `match_all`
    /// relations apart, and the batch's distinct strings and their symbols (`make_rows`).
    #[allow(clippy::type_complexity)]
    pub fn build(
        store: &dyn FactStore,
        documents: Vec<impl Into<Input>>,
        projection: &Projection,
        matches: &[Arc<regex::Regex>],
        markers: &[String],
        metal: bool,
    ) -> StoreResult<(Arc<Self>, Vec<(&'static str, Relation)>, Vec<(String, Relation)>, (Vec<String>, Vec<u32>))> {
        let batch = Self::new(store, documents, projection, matches, markers, metal, None, &HashMap::new())?;
        let made = batch.make_rows(&(0..batch.docs.len()).collect::<Vec<_>>(), true, &[], None)?;
        let vocabulary = {
            let shared = batch.shared.lock();
            texts_of(&*batch.atoms, &shared.vocabulary)?
        };
        Ok((batch, made.relations, made.matched, vocabulary))
    }

    /// Document `doc`'s file (decision 0431 §4): a program's is its file's, any other document's its own key. Read
    /// from its input, so no document is made for it.
    pub fn file(&self, doc: usize) -> u32 {
        Guest::file_key(self.docs.guest(doc).filter(|_| self.shape == Shape::Core), self.docs.key(doc))
    }

    /// Whether the batch's documents are made by its probes: one given its documents' counts (decision 0494), whose
    /// row space is known without making them. Its text tests are then probed, not scanned.
    pub fn lazy(&self) -> bool {
        self.docs.given_all()
    }

    /// Whether every document's views' counts were given (decision 0494): none is counted anew, so none is kept.
    pub fn counts_given(&self) -> bool {
        self.docs.given_every()
    }

    /// Lets go of the bytes of its 16z caches, its run over (`Docs::let_go_of_caches`): a batch a session holds for its
    /// next run (decision 0616) keeps no cache's memory between runs. A later read has them again, empty.
    pub fn let_go_of_caches(&self) {
        self.docs.let_go_of_caches();
    }

    /// The cache its documents' 16z blocks are decoded into, where it has one.
    pub fn zcache(&self) -> Option<&Arc<ZCache>> {
        self.docs.cache()
    }

    /// How many of the batch's documents are made, of how many it holds (decision 0494): a run makes those it reads.
    pub fn documents_made(&self) -> (usize, usize) {
        (self.docs.made_count(), self.docs.len())
    }

    /// Each document's views' counts, by key: the documents' table keeps them (decision 0494). A document neither made
    /// nor given counts is made for them.
    pub fn view_counts(&self) -> Vec<(u32, made::ViewCounts)> {
        (0..self.docs.len()).map(|i| (self.docs.key(i), self.docs.counts(i))).collect()
    }

    /// `view_counts`, each with its document's path, digest (`Document::digest`) and facts' size: what the
    /// documents' table keeps (`retain::put_base_counts`). No document is made for them but one neither made nor
    /// given counts.
    pub fn kept_counts(&self) -> Vec<made::Kept> {
        (0..self.docs.len())
            .map(|i| made::Kept { key: self.docs.key(i), path: self.docs.path(i).to_owned(), digest: self.docs.digest(i), counts: self.docs.counts(i), size: self.docs.size(i), file: self.docs.guest(i).is_none(), guest: self.docs.guest(i).filter(|g| matches!(g.made, Made::Host | Made::File)).map(|g| (Hosted { host: g.host, file: g.file, made: g.made.clone() }, self.docs.tag(i))) })
            .collect()
    }

    /// Each relation's rows, by name, as its kept statistics count them (decision 0494): a relation's `len` before
    /// every document is made. Once every one is, a relation whose rows are not its count fails, named.
    ///
    /// A place relation (`places::Places`) is the `Loc` view's rows, then `Extra`'s spans': its count is of both, so
    /// its span rows are the count less the view's, which its documents' counts give with none made. Given whole, the
    /// span rows were counted the relation's every row, its `len` the view's rows more than its walk read.
    pub fn give_totals(&self, totals: &HashMap<String, usize>) {
        let mut rows = totals.clone();
        if self.shape == Shape::Core {
            for (name, place) in named_views(self.shape) {
                if places::NAMES.contains(&name)
                    && self.made.contains(name)
                    && let Some(n) = rows.get_mut(name)
                {
                    *n = n.saturating_sub(self.firsts(place).total());
                }
            }
        }
        self.rows.give_totals(&rows);
        let mut named: Vec<[u64; 2]> = rows.iter().map(|(n, &t)| [name_hash(n), t as u64]).collect();
        named.sort_unstable();
        // Two names of one hash: neither is given, so a lookup never takes another's count.
        for i in 1..named.len() {
            if named[i][0] == named[i - 1][0] {
                (named[i][1], named[i - 1][1]) = (NOT_GIVEN, NOT_GIVEN);
            }
        }
        let _ = self.given_rows.set(in_block(&self.block, &named));
    }

    /// Each column's distinct values of relation `rel` (`None` for one its rules do not read), as its kept statistics
    /// count them, of the rows `give_totals` gave: a probe's estimate before its rows are made.
    pub fn give_distinct(&self, rel: &str, distinct: Vec<Option<usize>>) {
        self.rows.give_distinct(rel, distinct);
    }

    /// Text test `k`'s passing strings, as the run's chunks found them over the same documents' strings (each chunk's
    /// distinct passing strings, unioned): a whole read of the test (`made::TextTest`) takes them, and makes no
    /// document for the batch's vocabulary. A chunk reads at least the batch's strings of its documents, so a string
    /// past those passes the test and joins nothing the cross part reads.
    pub fn give_passed(&self, k: usize, mut passed: Vec<i64>) {
        passed.sort_unstable();
        passed.dedup();
        self.given_passed.lock().insert(k, passed);
    }

    /// Text test `k`'s passing strings, given (`give_passed`).
    pub(super) fn passed_given(&self, k: usize) -> Option<Vec<i64>> {
        self.given_passed.lock().get(&k).cloned()
    }

    /// Relation `rel`'s rows as `give_totals` gave them.
    fn given_rows(&self, rel: &str) -> Option<usize> {
        let t = self.given_rows.get()?;
        let h = name_hash(rel);
        let (mut lo, mut hi) = (0, t.len());
        while lo < hi {
            let m = (lo + hi) / 2;
            if t[m][0] < h { lo = m + 1 } else { hi = m }
        }
        (lo < t.len() && t[lo][0] == h && t[lo][1] != NOT_GIVEN).then(|| t[lo][1] as usize)
    }

    /// The batch `grown` holds with `documents` added (decision 0431 §6), none of them made (decision 0494). The batch
    /// it grew last is made complete first: each of its relations is one block relation, which this one's groups go on
    /// in, so its rows are a prefix the device binds with the rest. The batch made holds every document, the earlier
    /// ones' shared, as made there. `alone`: a tape value admitted inside a chunk's fixpoint (decision 0431 §8), a
    /// batch of its own, made at once, its hosts the chunk's: the rows returned, staged to follow the chunk's. A value
    /// the growth holds, given again, has the rows of its new places alone.
    #[allow(clippy::too_many_arguments)]
    fn add(
        grown: &mut Growth,
        store: &dyn FactStore,
        documents: Vec<Input>,
        projection: &Projection,
        matches: &[Arc<regex::Regex>],
        markers: &[String],
        metal: bool,
        wave: Option<(Matchers, crate::code_rule_dsl::facts::nearest::Binding)>,
        given: &HashMap<u32, made::ViewCounts>,
        alone: bool,
    ) -> StoreResult<(Arc<Self>, Option<made::Made>)> {
        let shape = projection.shape;
        // A session's last batch (decision 0616), where its projection, regexes and markers are this one's: its
        // strings, atoms and producers are this batch's, and its files' lines.
        let renew = grown.renew.take().filter(|h| !alone && grown.last.is_none() && same_projection(&h.projection, projection) && h.markers == markers && h.matches.iter().map(|r| r.as_str()).eq(matches.iter().map(|r| r.as_str())));
        if let Some(h) = &renew {
            grown.shared = Arc::clone(&h.shared);
            grown.lines_of = Arc::clone(h.docs.lines_of());
            // The held batch's cache, which its documents taken here read through: one cache for the run, its bytes
            // had again (empty) at its first read, as its run let them go (`Batch::let_go_of_caches`).
            grown.cache = h.docs.cache().cloned();
        }
        let last = grown.last.clone();
        if let Some(last) = &last {
            if !last.is_complete() {
                crate::code_rule_dsl::logic::profile::decision("a batch's every document made by a read of a relation no document routes (decision 0494)", || "the batch grows (decision 0431 §6)".to_owned());
            }
            last.complete();
            if let Some(why) = last.docs.failure() {
                return Err(StoreError::Invalid(why));
            }
        }
        // A document the growth holds is a tape value given more places (decision 0431 §6): the rows of those alone.
        let holds = |k: u32| grown.values.contains_key(&k) || last.as_ref().is_some_and(|b| b.docs.position(k).is_some());
        let (held, mut documents): (Vec<Input>, Vec<Input>) = documents.into_iter().partition(|d| holds(d.key()));
        documents.sort_by_key(Input::key);
        if documents.windows(2).any(|w| w[0].key() == w[1].key()) {
            return Err(StoreError::Invalid("a batch holds a document key twice".into()));
        }
        if let Some(d) = held.iter().find(|d| !grown.values.contains_key(&d.key())) {
            return Err(StoreError::Invalid(format!("{}: a document the batch holds, given again, is not a tape value", d.path())));
        }
        if !alone && !documents.is_empty() && !grown.values.is_empty() {
            return Err(StoreError::Invalid("a chunk's batch grows by a round after a tape value was admitted: the values' rows follow the chunk's (decision 0431 §8)".into()));
        }
        // A document's tag, size and place are known before it is made (`Pending`).
        for d in &documents {
            if d.tag() != TEXT {
                grown.dialects.get_or_new(d.tag())?;
            }
        }
        let dialects = Arc::new(grown.dialects.clone());
        // The batch's block: what the projections can take, the chunk's copies of the facts' arrays (4 bytes a node for
        // each of `parent`, `start`, `end`, `kind`, `core.rerail`'s places; `field`'s 2), its tables, and the starts of the
        // axes the device solves (4 bytes a node; their rows are relations of their own, decision 0353 step 5). The
        // block reserves address space, not memory.
        // A batch that grows (decision 0431 §6) projects its later documents into the same block: the gigabyte past
        // its first documents' needs is address space for them.
        #[cfg(all(any(unix, windows), target_pointer_width = "64"))]
        const GROWTH_HEADROOM: usize = 1 << 30;
        #[cfg(not(all(any(unix, windows), target_pointer_width = "64")))]
        const GROWTH_HEADROOM: usize = 16 << 20;
        let block = Arc::clone(grown.block.get_or_insert_with(|| cells::block((documents.iter().map(|d| block_bytes(d.size())).sum::<usize>() + (1 << 20) + GROWTH_HEADROOM).next_power_of_two())));
        // Decision 0055: each guest's host. A guest's key is past every file's (`corpus::guests`).
        grown.host.extend(documents.iter().filter_map(|d| d.guest().map(|g| (d.key(), g.host))));
        // The documents' 16z blocks' cache: the batch's, shared as its block is (`batch_cache`).
        // Of the documents made: one made when first read is read through it where its blocks fit (`Projected::narrowed`).
        grown.cache = batch_cache(grown.cache.as_ref(), documents.iter().filter(|d| d.is_made()).filter_map(|d| d.document().facts.z_tape()));
        // W's values on request (decision 0174): the documents W reads values of, a dialect's with values, each read off
        // its tape when first asked (`Valued`): none made for it here (a `Pending` stays so, Q332).
        let added_valued: Vec<Option<Arc<Valued>>> = if projection.derived.contains(VALUE_REQ) {
            documents.iter().map(|d| dialects.get(d.tag()).is_some_and(|x| x.values).then(|| Arc::new(Valued))).collect()
        } else {
            Vec::new()
        };
        let projection = Arc::new(projection.clone());
        let context = made::Context {
            cache: grown.cache.clone(),
            dialects: Arc::clone(&dialects),
            text_rows: if projection.shape == Shape::Core && projection.wants("text") {
                let mut rows: Vec<Option<core_rr::TextRows>> = Vec::new();
                for (tag, dialect) in dialects.iter() {
                    let at = usize::from(tag);
                    rows.resize_with(rows.len().max(at + 1), || None);
                    rows[at] = Some(core_rr::TextRows::new(&projection, dialect));
                }
                rows
            } else {
                Vec::new()
            },
            projection: Arc::clone(&projection),
            block: Arc::clone(&block),
            host: grown.host.clone(),
            lines_of: Arc::clone(&grown.lines_of),
            failure: Default::default(),
            names: (projection.wants("op") || projection.wants("op_at")).then(|| store.atoms_handle()),
            ids: Arc::clone(grown.ids.get_or_insert_with(|| Arc::new(made::Ids::new(&block)))),
        };
        let mut renewed_at: Option<Vec<Option<usize>>> = None;
        let (docs, valued, prior_at) = match (&last, alone) {
            (Some(last), false) => {
                let (docs, at) = made::Docs::grown(&last.docs, documents, context, given);
                // Each document's tape for W's values, in the batch's order: the earlier ones' as held.
                let valued = if last.valued.is_empty() && added_valued.is_empty() {
                    Vec::new()
                } else {
                    let mut valued: Vec<Option<Arc<Valued>>> = vec![None; docs.len()];
                    for (k, &i) in at.iter().enumerate() {
                        valued[i] = last.valued.get(k).cloned().flatten();
                    }
                    let mut added = added_valued.into_iter();
                    for (i, v) in valued.iter_mut().enumerate() {
                        if at.binary_search(&i).is_err() {
                            *v = added.next().flatten();
                        }
                    }
                    valued
                };
                (docs, valued, Some(at))
            }
            _ => match &renew {
                Some(h) => {
                    let (docs, at) = made::Docs::renewed(&h.docs, documents, context, given);
                    renewed_at = Some(at);
                    (docs, added_valued, None)
                }
                None => (made::Docs::new(documents, context, given), added_valued, None),
            },
        };
        // The chunks' made documents (decision 0683): each slot shared that this batch holds as it is and has not
        // taken from a held batch, where the chunk's projection makes a document as this batch's does.
        let mut docs = docs;
        let share = std::mem::take(&mut grown.share);
        if !share.is_empty() {
            let (mut shared, mut alike, mut held) = (0, 0, 0);
            for from in &share {
                held += from.len();
                if made::Making::alike(&from.projection, &projection) {
                    alike += 1;
                    shared += docs.share(from);
                }
            }
            crate::code_rule_dsl::logic::profile::decision("the corpus batch's documents shared from the chunks (decision 0683)", || {
                format!("{shared} of {} documents shared, of the {held} the chunks made; {alike} of {} chunks' batches made them alike", docs.len(), share.len())
            });
        }
        // Each lazy family's strings, where the batch has documents of its dialect, interned with the batch's.
        let vocabulary: Vec<Option<u8>> = families().iter().map(|f| crate::code_rule_dsl::language::tape_tag(f.dialect()).filter(|&tag| (0..docs.len()).any(|i| docs.tag(i) == tag))).collect();
        let named: Vec<&str> = families().iter().zip(&vocabulary).filter(|(_, v)| v.is_some()).flat_map(|(f, _)| f.strings().iter().copied()).collect();
        let mut atoms = store.intern_atoms(&named)?.into_iter();
        let bound: Vec<Option<Box<dyn BoundFamilies>>> = families()
            .iter()
            .zip(vocabulary)
            .map(|(f, v)| {
                v.map(|tag| {
                    let strings: Vector<i64> = f.strings().iter().map(|_| i64::from(atoms.next().expect("a family string's atom"))).collect();
                    f.bind(tag, &dialects[tag].catalog, &strings, docs.len())
                })
            })
            .collect();
        let n = docs.len();
        // The documents by tag (`by_tag`, `tag_at`): counted, then placed, in the batch's block.
        let mut tag_at = [0u32; 257];
        for doc in 0..n {
            tag_at[usize::from(docs.tag(doc)) + 1] += 1;
        }
        for t in 0..256 {
            tag_at[t + 1] += tag_at[t];
        }
        let by_tag = Cells::build(&block, n, |cells| {
            let mut next = tag_at;
            for doc in 0..n {
                let t = usize::from(docs.tag(doc));
                cells[next[t] as usize] = doc as u32;
                next[t] += 1;
            }
            n
        })
        .expect("a batch's block holds its indexes");
        // The programs among the documents, by file (decision 0431 §4): a program's file is its guest's (`Guest::file`).
        let mut programs: Vec<[u32; 2]> = (0..n).filter_map(|i| {
            let file = Guest::file_key(docs.guest(i).filter(|_| shape == Shape::Core), docs.key(i));
            (file != docs.key(i)).then_some([file, i as u32])
        }).collect();
        programs.sort_unstable();
        let programs = in_block(&block, &programs);
        let mut batch = Batch {
            docs,
            programs,
            valued,
            dialects,
            offsets: made::Offsets::default(),
            kinds: (0..=u8::MAX).filter(|&t| tag_at[usize::from(t) + 1] > tag_at[usize::from(t)]).map(|t| (t, OnceLock::new())).collect(),
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            kind_table: OnceLock::new(),
            unit_flags: (0..=u8::MAX).filter(|&t| tag_at[usize::from(t) + 1] > tag_at[usize::from(t)]).map(|t| (t, OnceLock::new())).collect(),
            fields: OnceLock::new(),
            kind_bits: std::sync::Mutex::new(Vec::new()),
            bits_gen: std::sync::atomic::AtomicU32::new(1),
            by_tag,
            tag_at: in_block(&block, &tag_at),
            shape,
            families: bound,
            made: BTreeSet::new(),
            block,
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            views: OnceLock::new(),
            projection,
            matches: matches.to_vec(),
            markers: markers.to_vec(),
            metal,
            atoms: store.atoms_handle(),
            wave,
            rows: made::Rows::new(n, Vec::new(), Vec::new(), Vec::new(), None, &HashMap::new()),
            given_rows: OnceLock::new(),
            given_passed: Default::default(),
            by_path: OnceLock::new(),
            path_roots: OnceLock::new(),
            guests_of: OnceLock::new(),
            by_file_key: OnceLock::new(),
            spike: OnceLock::new(),
            by_module: OnceLock::new(),
            cone_values: Default::default(),
            shared: Arc::clone(&grown.shared),
            outer: if alone { last.clone() } else { None },
            keeps_strings: grown.keeps_strings && !alone,
            renewed: renew.is_some(),
        };
        // What a group makes: an empty group's relations, which answer what each is before its rows are made.
        let empty = batch.make_rows(&[], true, &[], None)?;
        grown.made.extend(empty.read.iter().copied());
        batch.made = grown.made.clone();
        let statics: Vec<&'static str> = empty.relations.iter().map(|(name, _)| *name).collect();
        let template: Vec<(String, Arc<Relation>)> = empty
            .relations
            .into_iter()
            .map(|(name, r)| (name.to_owned(), Arc::new(r)))
            .chain(empty.matched.into_iter().map(|(name, r)| (name, Arc::new(r))))
            .chain(empty.waved.into_iter().map(|(name, r)| (name, Arc::new(r))))
            .collect();
        let (names, template): (Vec<String>, Vec<Arc<Relation>>) = template.into_iter().unzip();
        let prior = match (&last, prior_at) {
            (Some(last), Some(at)) => Some((last.rows.whole(), at)),
            _ => None,
        };
        let node_columns: HashMap<String, Vec<usize>> = batch
            .wave
            .as_ref()
            .map(|(m, _)| m.node_columns())
            .unwrap_or_default()
            .into_iter()
            .chain(guests::OWN_NODES.iter().chain(tree::OWN_NODES).map(|&(name, cols)| (name.to_owned(), cols.to_vec())))
            .collect();
        batch.rows = made::Rows::new(n, names, template, statics, prior.as_ref().map(|(whole, at)| (whole, at.clone())), &node_columns);
        if let (Some(h), Some(at)) = (&renew, &renewed_at) {
            let [groups, docs, runs, left] = batch.rows.take(&h.rows, at);
            let shared = at.iter().filter(|a| a.is_some()).count();
            crate::code_rule_dsl::logic::profile::decision("a session's corpus batch renewed (decision 0616)", || {
                format!("{groups} of {} groups taken, {docs} documents, {runs} runs; {left} groups left past the segment limit; {shared} of {} documents' slots shared", h.rows.groups(), h.docs.len())
            });
        }
        let batch = Arc::new(batch);
        #[cfg(any(test, feature = "test-hooks"))]
        BATCHES.lock().push((batch.docs.keys().collect::<Vec<u32>>(), Arc::downgrade(&batch)));
        if !alone {
            grown.last = Some(Arc::clone(&batch));
            return Ok((batch, None));
        }
        // A tape value alone: made at once, its rows staged to follow the chunk's; one held given more places, theirs.
        let mut grew: Vec<(Arc<Batch>, usize, &Document, std::ops::Range<usize>, bool)> = Vec::new();
        for d in held.iter().map(Input::document) {
            let (Some(guest), Some((value, known, withheld))) = (d.guest.as_deref(), grown.values.get_mut(&d.key)) else { continue };
            // The value's projection in the batch it was admitted with: an answer's values are admitted together.
            if let Made::Tape { places: all } = &guest.made
                && all.len() > known.len()
                && let Some(at) = value.docs.position(d.key)
            {
                let range = known.len()..all.len();
                *known = all.clone();
                grew.push((Arc::clone(value), at, d, range, *withheld));
            }
        }
        let places: Vec<(&Projected, &Document, std::ops::Range<usize>, bool)> =
            grew.iter().map(|(value, at, d, range, withheld)| (&value.docs[*at], *d, range.clone(), *withheld)).collect();
        let made = batch.make_rows(&(0..batch.docs.len()).collect::<Vec<_>>(), false, &places, Some(&grown.values))?;
        drop(places);
        drop(grew);
        for i in 0..batch.docs.len() {
            if let Some(Made::Tape { places }) = batch.docs.guest(i).map(|g| g.made) {
                grown.values.insert(batch.docs.key(i), (Arc::clone(&batch), places.to_vec(), batch.docs.made(i).withheld));
            }
        }
        Ok((batch, Some(made)))
    }

    /// The rows of the documents `group` (indexes, ascending), made together (decision 0494): the batch's small
    /// relations (`doc`, `pkg`, `syntax_error`, `text`, `intval`, `op`), those of core.rerail's the program reads that T
    /// had not (`Extra`), the `match_all` relations among them (of the batch's regexes) apart, and the `ast`
    /// matchers'. A text-only document (`core::TEXT`) has the document's relations and its text's, and no node. Its
    /// strings are the batch's (`Shared`), the new ones interned. `first`: the batch's first rows, written into their
    /// block relations (else staged to go on in them). `held`: tape values the batch's growth holds, given more places
    /// (decision 0431 §6): each one's projection, document, new places and whether it is withheld.
    fn make_rows(
        &self,
        group: &[usize],
        first: bool,
        held: &[(&Projected, &Document, std::ops::Range<usize>, bool)],
        prior_values: Option<&std::collections::BTreeMap<u32, (Arc<Batch>, Vec<TapePlace>, bool)>>,
    ) -> StoreResult<made::Made> {
        let _kind = rerail_prof::work::doing(rerail_prof::work::BUILD);
        let projection = &*self.projection;
        let (shape, matches, markers, metal) = (projection.shape, &self.matches[..], &self.markers[..], self.metal);
        let documents: Vec<&Document> = group.iter().map(|&i| self.docs.input(i)).collect();
        // Each document made before the batch's strings are held (`Shared`): a projection, the span prefilter and the
        // matchers may run on the pool, whose waiting thread may run a job that makes another group of this batch.
        for &i in group {
            self.docs.made(i);
        }
        let core = shape == Shape::Core;
        // What the program reads, for the relations made only for a program that reads them (`Extra` and those beside
        // it); a projection that names none (T's, `Projection::core`'s) reads none of them.
        let none = BTreeSet::new();
        let reads = projection.reads.as_ref().unwrap_or(&none);
        // Rows with string indexes; the indexes become atoms once the batch's strings are interned.
        let (mut pkg, mut unpackaged) = (Vec::new(), Vec::new());
        // `path_part(d, s)`: each directory of a document's path and its file name; `file_name(d, s)`: the last.
        let (mut path_part, mut file_name): (Vector<[i64; 2]>, Vector<[i64; 2]>) = (rerail_blocks::vector::Vector::new(), rerail_blocks::vector::Vector::new());
        // `text`, `intval`, T's `op` and the text relations (`NodeRows`).
        let mut rows = NodeRows::default();
        // `syntax_error(d)`: the documents whose parse has an error (`Facts::syntax_errors`); `core.rerail`'s
        // `syntax_error(d, l, msg)` (`core_rr`): the first error's line and message.
        let mut errors = Vec::new();
        // The nodes visited for their scalar rows (`NodeRows::document`'s, `core_rr::CoreRows::node`'s).
        let mut visited = 0usize;
        let span_text = [crate::code_rule_dsl::logic::front::ast::SpanIn::Source, crate::code_rule_dsl::logic::front::ast::SpanIn::Line].map(|within| !core || projection.wants_span_text(within));
        let mut extra = Extra::new(reads, matches, shape, span_text);
        let mut tree = tree::Tree::new(reads);
        // `core.rerail`'s (decision 0046).
        let mut c = core_rows_for(projection);
        // Node identity/ancestry and line views do not require scalar rows or text interning. `rr_value_lit` is
        // `value`'s eager half (`lower::ON_REQUEST`): with `name` and `comment` node reads (decision 0353 row 7), a
        // program may read no other relation of the walk's. `text` is a view and `op_at` a node read: no walk for either.
        let scalar_nodes=!core || ["name","str","strprefix","value","value_type","value_type_of","static_value","static_value_type_of","rr_value_lit","comment","op_t","intval","str_part","str_part_start","str_part_word"]
            .into_iter().any(|r|projection.wants(r));
        let wants_any = |rels: &[&str]| rels.iter().any(|r| projection.wants(r));
        let core_nodes = core && scalar_nodes;
        // T's per-node relations the program reads as rows (`NodeRows`): in core.rerail's shape `intval` and `op_t`.
        let t_wants = TRel::ALL.map(|r| (!core || matches!(r, TRel::Intval | TRel::Op)) && projection.wants(r.relation(core)));
        // `rr_value_lit` holds the literals of the documents W reads no values of (`unvalued`, `values_of`): where no
        // other relation reads a literal's value or rows, a document W values makes none, and its walk visits only the
        // nodes whose text a rule reads. Made for every node and dropped, hogql's literals had `node rows` visit all
        // 1.3 M nodes.
        let value_lit_only = wants_any(&["rr_value_lit"]) && !wants_any(&["str", "strprefix", "value", "static_value", "static_value_type_of", "value_type_of", "value_type"]);
        let wants_long_text_nodes = projection.wants("rr_long_text_node");
        let mut long_text_nodes = Vec::new();
        // Asked once for the batch, not per node (a lookup in the program's set of read relations).
        let (wants_parts, wants_part_starts, wants_words) = (projection.wants("str_part"), projection.wants("str_part_start"), projection.wants("str_part_word"));
        let wants_clone_lines = core && projection.wants("clone_line");
        // Only a program that reads it: every node's hash is a symbol.
        let wants_units = core && projection.reads.as_ref().is_some_and(|r| r.contains("def_digest"));
        // `rx_span`'s regexes, compiled once for the run's projection (`CompiledSpans`).
        let rx_spans: Vec<core_rr::SpanPattern> = if core {
            let compiled = projection.compiled_rx.of(&projection.rx_spans)?;
            projection.rx_spans.iter().zip(compiled).map(|((within, re), (r, prefilter))| (within.clone(), re.as_str(), r, prefilter)).collect()
        } else {
            Vec::new()
        };
        // The AST patterns, compiled once per grammar; one a grammar does not parse matches nothing there.
        let mut ast_patterns: HashMap<u8, Vec<(&str, ast_grep_core::matcher::Pattern)>> = HashMap::new();
        // Every prefiltered pattern's marks over every file, in one batch of block programs (decision 0081 §3): one
        // launch of the executor (decision 0100 §13), on the cores or, under the device binding, the GPU, as its price
        // places it. `span_ends[doc][pattern]`.
        let span_ends: Vec<Vec<Option<Vector<u64>>>> = {
            use crate::code_rule_dsl::facts::span_prefilter::{RanOn, SpanEnds, launch as ends_launch};
            let filters: Vec<(usize, &Arc<dyn SpanEnds>)> = rx_spans.iter().enumerate().filter_map(|(i, (_, _, _, f))| f.as_ref().map(|f| (i, f))).collect();
            let mut out: Vec<Vec<Option<Vector<u64>>>> = vec![vec![None; rx_spans.len()]; documents.len()];
            if !filters.is_empty() && !documents.is_empty() {
                let mut at = Vec::new();
                let mut sources: Vec<Arc<crate::code_rule_dsl::tape::Text>> = Vec::new();
                let mut files: Vec<(usize, usize)> = Vec::new();
                for (j, d) in documents.iter().enumerate().filter(|(_, d)| d.guest.is_none()) {
                    sources.push(Arc::clone(&d.facts.source));
                    for (f, _) in filters.iter().enumerate() {
                        at.push((j, filters[f].0));
                        files.push((sources.len() - 1, f));
                    }
                }
                let _span = crate::code_rule_dsl::logic::profile::span(|| "span prefilter".into());
                let programs: Vec<Arc<dyn SpanEnds>> = filters.iter().map(|(_, f)| Arc::clone(f)).collect();
                let (ends, ran) = ends_launch(&crate::code_rule_dsl::facts::core::executor_for(metal), &programs, &sources, &files, metal).map_err(StoreError::Invalid)?;
                crate::code_rule_dsl::logic::profile::decision("span prefilter", || match ran {
                    RanOn::Metal => "metal".into(),
                    RanOn::Cpu => "cpu".into(),
                });
                for ((j, i), e) in at.into_iter().zip(ends) {
                    out[j][i] = Some(e);
                }
            }
            out
        };
        // The batch's strings (`Shared`), held from here to the group's atoms.
        let mut shared = self.shared.lock();
        let strings_from = shared.vocabulary.len();
        let Shared { vocabulary, met: seen, produced } = &mut *shared;
        // Kept by the batch's groups and the batches it grows into (`ProducerRun::relations`): what a producer knows of
        // a file (its annotations) stays for its guests a later group or round adds.
        let produced = produced.get_or_insert_with(|| producers().iter().map(|producer| (crate::code_rule_dsl::language::tape_tag(producer.dialect()), producer.start(reads, markers))).collect());
        // Every string of every node passes here: its atom, the atoms directory's, through the group's memo of what it
        // interned (scratch, dropped with the group: Fx, not SipHash, a third of the projection's time with SipHash).
        let mut memo: rustc_hash::FxHashMap<Box<str>, u32> = rustc_hash::FxHashMap::default();
        let mut failed: Option<StoreError> = None;
        let atoms_dir = Arc::clone(&self.atoms);
        // A batch that keeps its groups' strings (decision 0616) notes the atoms the group uses.
        let keeps = self.keeps_strings;
        let mut used: Vec<u32> = Vec::new();
        let mut string = |s: &str| -> usize {
            if let Some(&a) = memo.get(s) {
                return a as usize;
            }
            let a = atoms_dir.intern(s).unwrap_or_else(|e| {
                failed.get_or_insert(e);
                0
            });
            memo.insert(s.into(), a);
            a as usize
        };
        // Decision 0055: each document's role, root and tape; each guest's place, and its nodes' host nodes. A guest's
        // key is past every file's (`corpus::guests`), so its host is projected first and its lines are known.
        let mut g = GuestRows::default();
        // The documents W reads no values of (`Dialect::values`).
        let mut unvalued: std::collections::HashSet<u32> = std::collections::HashSet::new();
        for (j, (&i, d)) in group.iter().zip(&documents).enumerate() {
            let made::MadeDoc { p, withheld, error } = self.docs.made(i);
            let (withheld, tag) = (*withheld, self.docs.tag(i));
            // The document's own dialect (`Facts::tag`): a text-only document has none, and no node.
            let dialect = if tag == TEXT { None } else { self.dialects.get(tag) };
            let guest = d.guest.as_deref().filter(|_| core);
            if core && !projection.ast_patterns.is_empty() && guest.is_none() && !withheld
                && let Some(dialect) = dialect
                && let Some(lang) = crate::code_rule_dsl::language::from_tape_tag(tag)
            {
                let compiled = ast_patterns.entry(tag).or_insert_with(|| {
                    projection
                        .ast_patterns
                        .iter()
                        .filter_map(|t| crate::code_rule_dsl::language::rule_pattern(crate::code_rule_dsl::language::pattern_source(t), lang).ok().map(|p| (t.as_str(), p)))
                        .collect()
                });
                let tape = d.tape.as_ref().map(|(t, _)| in_batch(t, self.docs.cache()));
                c.patterns(p, tape.as_ref(), dialect, lang, compiled, &mut string);
            }
            if dialect.is_some_and(|d| !d.values) {
                unvalued.insert(d.key);
            }
            let key = i64::from(d.key);
            // core.rerail: a module for Python and Rust files, "" for the others; `pkg` for Python only. T's has both
            // for every file.
            // A tape value (decision 0431) is no file's: no `doc` row (a view of the documents, `tape_rows::DocRow`),
            // no module or package.
            let tape_value = d.guest.as_deref().is_some_and(|g| matches!(g.made, Made::Tape { .. }));
            let py_file = !tape_value && (d.path.ends_with(".py") || d.path.ends_with(".pyi"));
            let named = d.module.as_deref();
            if !core || py_file {
                let package = match named {
                    Some(m) => package_of(&d.path, m),
                    None => package(&d.path),
                };
                pkg.push([key, string(&package) as i64]);
            }
            if py_file && d.unpackaged {
                unpackaged.push(key);
            }
            // A path's parts read where it lies, each once: a few, so each is checked against those before it (a
            // list and a set a document before).
            let parts = || d.path.split('/').filter(|s| !s.is_empty());
            if let Some(last) = parts().next_back() {
                file_name.push([key, string(last) as i64]);
            }
            for (i, part) in parts().enumerate() {
                if !parts().take(i).any(|q| q == part) {
                    path_part.push([key, string(part) as i64]);
                }
            }
            if d.facts.has_syntax_error() {
                errors.push(key);
            }
// Core.rerail's per-node rows. Tape answers become tape views, and derived values become
// rules computed on demand, written once (decision 0353).
            let nodes_span = crate::code_rule_dsl::logic::profile::span(|| "node rows".into());
            const NODE_ROWS: rerail_prof::copies::Site = rerail_prof::copies::Site::new(7, "3", "core.rerail's and the vtab's per-node rows (node rows)");
            let (copying, rows_before) = (NODE_ROWS.start(), rows.bytes() + c.bytes());
            if let Some(dialect) = dialect {
                // In core.rerail's shape `NodeRows` makes only `intval` and T's `op` (`op_t`); in either, only those a
                // rule reads as rows (a bound node's are read, `t_value`).
                if t_wants.contains(&true) {
                    let _s = crate::code_rule_dsl::logic::profile::span(|| "scalar rows (T's per-node relations)".into());
                    visited += p.len() as usize;
                    rows.document(p, dialect, t_wants, &mut string);
                }
                if core_nodes || wants_long_text_nodes {
                    let kept = (c.skip.literal_rows, c.skip.literal_value);
                    if value_lit_only && dialect.values {
                        (c.skip.literal_rows, c.skip.literal_value) = (true, true);
                    }
                    let visits = c.visits(wants_parts, wants_part_starts, wants_words);
                    // Which of core's per-node relations the walk makes, by the skips: the profile's span names them.
                    let _s = crate::code_rule_dsl::logic::profile::span(|| format!("core per-node rows ({})", c.making(wants_parts, wants_part_starts, wants_words, wants_long_text_nodes)));
                    for (local, id, n) in p.node_ids() {
                        if wants_long_text_nodes && (p.f().end(id) - p.f().start(id)) as usize > core_rr::TEXT_INLINE {
                            long_text_nodes.push(n);
                        }
                        if core_nodes && c.visited(visits) {
                            visited += 1;
                            c.node(p, dialect, local, id, n, &mut string, wants_parts, wants_part_starts, wants_words);
                        }
                    }
                    (c.skip.literal_rows, c.skip.literal_value) = kept;
                }
                if let Some((line, msg)) = error {
                    let line = p.extra.as_ref().map_or(*line, |x| x.file_line(*line));
                    c.withheld(p, &(line, msg.clone()), &mut string);
                }
            }
            copying.done((rows.bytes() + c.bytes()).saturating_sub(rows_before));
            drop(nodes_span);
            let document_span = crate::code_rule_dsl::logic::profile::span(|| "document rows".into());
            // A text-only document has core.rerail's text rows too (its lines), and no tokens.
            if core && (!withheld || guest.is_none()) {
                let s = crate::code_rule_dsl::logic::profile::span(|| "core document rows".into());
                c.document(p, guest.is_none(), projection);
                drop(s);
                // A file's own lines: a guest's text is part of its file's.
                if wants_clone_lines && guest.is_none() {
                    let hash = crate::code_rule_dsl::language::hash_comments(crate::code_rule_dsl::language::from_tape_tag(tag), &d.path);
                    c.clone_lines(p, hash);
                }
                if let Some(dialect) = dialect
                    && wants_units
                    && !withheld
                {
                    let _s = crate::code_rule_dsl::logic::profile::span(|| "digests".into());
                    c.def_digests(p, dialect, &mut string);
                }
            }
            if d.guest.is_none() {
                // A text document's lines split as W's `lines` regexes split any file's. A withheld document has no
                // `rx_span` matches.
                let rx = if withheld { &[][..] } else { &rx_spans[..] };
                {
                    let _s = crate::code_rule_dsl::logic::profile::span(|| "extra document rows".into());
                    extra.document(p, d, dialect, rx, &span_ends[j], &mut rows.text, &mut string)?;
                }
                // Its comments' and matches' ids, one run of the growth's (plan "Chunk node numbers").
                if extra.later > 0 {
                    self.docs.later_ids(i, extra.later);
                }
                let _s = crate::code_rule_dsl::logic::profile::span(|| "tree document rows".into());
                tree.document(p, dialect, &mut string);
            } else {
                // A guest's nodes have their places in its file (`Locs::place`); W's values, f-string trees and CPython's
                // verdicts are a file's, read off its tape; an embedded program or tape value keeps its own (decisions 0222, 0431).
                if d.tape.is_some() || (d.facts.tape.is_some() && d.facts.grammar().is_some()) {
                    extra.values(p, d, dialect, &mut string)?;
                }
                extra.nodes(p, &mut string);
                if let Some(dialect) = dialect {
                    tree.operators(p, dialect, &mut string);
                }
            }
            // A guest's are read only by a producer of guests' rows (string annotations); the others' are its file's.
            for (own, run) in produced.iter_mut() {
                if d.guest.is_none() || run.reads_guests() {
                    let _s = crate::code_rule_dsl::logic::profile::span(|| format!("produced rows: {}", run.name()));
                    run.document(p, d, dialect, *own == Some(tag), &mut string)?;
                }
            }
            drop(document_span);
        }
        // The guests' rows, once every document is projected: a guest's host may be a guest after it. Either shape:
        // a program that declares its base relations itself (T's) reads guests as core.rerail's do. A tape value's hosts
        // are the chunk's (`outer`).
        let hosts = guests::HostsOf { docs: &self.docs, outer: self.outer.as_ref().map(|b| &b.docs), values: prior_values };
        let wants = [projection.wants("host_node"), projection.wants("unparse_of"), projection.wants("guest_of"), projection.wants("guest_place")];
        for (&i, d) in group.iter().zip(&documents) {
            let m = self.docs.made(i);
            g.document(&m.p, d, d.guest.as_deref(), m.withheld, &hosts, wants, &mut string);
        }
        for &(p, d, ref new, withheld) in held {
            let Some(guest) = d.guest.as_deref() else { continue };
            if let Made::Tape { places } = &guest.made {
                g.places_added(p, d, &guest.grammar, &places[new.clone()], withheld, &hosts, [wants[0], wants[2], wants[3]], &mut string);
                if wants[3]
                    && let Some(vs) = prior_values
                {
                    g.nested_places_added(d.key, &places[new.clone()], vs, &hosts);
                }
            }
        }
        let docs: Vec<&Projected> = group.iter().map(|&i| &self.docs[i]).collect();
        crate::code_rule_dsl::logic::profile::decision("input payload", || {
            let identities: usize = docs.iter().map(|p| p.ranks().bytes()).sum();
            serde_json::json!({"documents": docs.len(), "coreColumnBytes": docs.iter().map(|p| p.facts.bytes()).sum::<usize>(), "identityCapacityBytes": identities}).to_string()
        });
        crate::code_rule_dsl::logic::profile::decision("projection demand",||serde_json::json!({"coreNodes":if core_nodes {docs.iter().map(|p| p.len() as usize).sum::<usize>()}else{0},"scalarNodes":visited,"nodes":docs.iter().map(|p| p.len() as usize).sum::<usize>(),"strings":memo.len(),"reads":projection.reads}).to_string());
        if let Some(e) = failed {
            return Err(e);
        }
        // The group's strings, into the batch's vocabulary (each atom once).
        let met: Vec<u32> = memo.into_values().collect();
        crate::code_rule_dsl::logic::profile::work(crate::code_rule_dsl::logic::profile::Unit::Value, met.len() as u64);
        let mut sorted = met;
        sorted.sort_unstable();
        if keeps {
            used.extend_from_slice(&sorted);
        }
        for a in sorted {
            meet(vocabulary, seen, a);
        }
        // A string's id is its atom.
        let atom = |a: i64| a;
        let _relations_span = crate::code_rule_dsl::logic::profile::span(|| "relations".into());
        // A value alone's rows are staged: they are written once, past the chunk's relations' rows (`Grower::admit`).
        let relation: Make = if first { written } else { written_staged };
        let pairs = |columns: &[&str], rows: &[[i64; 2]], sym: [bool; 2]| {
            relation(columns, &mut rows.iter().map(|&[a, b]| rerail_facts_base::row![if sym[0] { atom(a) } else { a }, if sym[1] { atom(b) } else { b }])).with_atoms(&sym)
        };
        let mut relations = vec![
            (LONG_TEXT_NODES, relation(&["n"], &mut long_text_nodes.iter().map(|&n| rerail_facts_base::row![n]))),
            ("pkg", pairs(&["d", "p"], &pkg, [false, true])),
            ("unpackaged", relation(&["d"], &mut unpackaged.iter().map(|&d| rerail_facts_base::row![d]))),
            // The tape's own verdict: tree-sitter's ERROR and MISSING nodes (`Facts::syntax_errors`).
            ("tape_error", relation(&["d"], &mut errors.iter().map(|&d| rerail_facts_base::row![d]))),
            ("path_part", pairs(&["d", "s"], &path_part, [false, true])),
            ("file_name", pairs(&["d", "s"], &file_name, [false, true])),
            ("intval", pairs(&["n", "v"], &rows.intval, [false, false])),
            ("op_t", pairs(&["n", "s"], &rows.op, [false, true])),
        ];
        relations.extend(g.relations(&atom, relation));
        if core {
            extra.literal_values(c.values_of(&unvalued, |n| self.cell_at(n, &mut 0).map(|(doc, _)| self.docs.key(doc))));
        }
        // In core.rerail's shape `Extra`'s spans' text is their own relation (none for a node or position: the `text`
        // view's), bound after the view's rows (`places::join`).
        let span_text = core && extra.text && extra.spans();
        let (mut read, matched) = extra.relations(&atom, relation);
        if span_text {
            read.push(("text", pairs(&["n", "s"], &rows.text, [false, true])));
        }
        read.extend(tree.relations(&atom, relation));
        for (_, run) in produced.iter_mut() {
            read.extend(run.relations(&atom));
        }
        // The relations made for what the program reads are the batch's: in `core.rerail`'s shape they stand in for
        // `core_rr`'s rows and the views of the same name (W's values, the spans and places `match_all` reads,
        // `op_at`'s operators, `visit_index`'s CPython order).
        let made: BTreeSet<&'static str> = read.iter().map(|(name, _)| *name).collect();
        if core {
            relations.extend(c.relations(&atom).into_iter().filter(|(name, _)| !made.contains(name)));
        } else {
            // T's `syntax_error(d)`, or core.rerail's `syntax_error(d, l, msg)` (CPython's verdict) where the program
            // declares that one (`Projection::verdict`).
            let syntax_error = if projection.verdict {
                c.relations(&atom).into_iter().find(|(name, _)| *name == "syntax_error").map(|(_, r)| r).expect("core_rr makes syntax_error")
            } else {
                relation(&["d"], &mut errors.iter().map(|&d| rerail_facts_base::row![d]))
            };
            relations.extend([
                ("text", pairs(&["n", "s"], &rows.text, [false, true])),
                ("op", pairs(&["n", "s"], &rows.op, [false, true])),
                ("name", pairs(&["n", "s"], &rows.name, [false, true])),
                ("str", pairs(&["n", "s"], &rows.strs, [false, true])),
                ("strprefix", pairs(&["n", "s"], &rows.strprefix, [false, true])),
                ("syntax_error", syntax_error),
            ]);
        }
        relations.extend(read);
        // The strings released before the matchers run (on the pool, `make_rows`' first lines).
        drop(shared);
        // The `ast` matchers' relations over the group's tapes (decision 0106).
        let waved = match &self.wave {
            Some((matchers, binding)) if !matchers.is_empty() => {
                // Tape values (decision 0431, e.g. parsed annotations) hold their tape on `facts` with `d.tape == None`;
                // open a `TapeDoc` on demand when a matcher accepts the document's grammar tag.
                let has_tape = |d: &Document| d.tape.is_some() || (d.facts.tape.is_some() && d.facts.grammar().is_some());
                let held: Vector<usize> = group.iter().copied().filter(|&i| {
                    let d = self.docs.input(i);
                    has_tape(d) && matchers.accepts(crate::code_rule_dsl::facts::core::facts_tag(&d.facts))
                }).collect();
                let tapes: Vec<(Arc<Facts>, crate::code_rule_dsl::tape::TapeDoc, String)> = held
                    .iter()
                    .map(|&i| self.docs.input(i))
                    .filter_map(|d| {
                        let tape = match &d.tape {
                            Some((t, _)) => in_batch(t, self.docs.cache()),
                            None => {
                                let t = crate::code_rule_dsl::tape::TapeDoc::over(
                                    Arc::clone(d.facts.tape.as_ref()?),
                                    Arc::clone(d.facts.grammar()?),
                                    Arc::clone(&d.facts.lines),
                                );
                                in_batch(&t, self.docs.cache())
                            }
                        };
                        Some((Arc::clone(&d.facts), tape, d.path.clone()))
                    })
                    .collect();
                let at: Vec<Option<&Projected>> = held.iter().map(|&i| Some(&self.docs[i])).collect();
                match &matchers.0 {
                    Some(wave) => wave.matched(&tapes, &at, *binding, &*self.atoms)?,
                    None => Vec::new(),
                }
            }
            _ => Vec::new(),
        };
        // What each of the batch's relations holds (0353 step 3's row 7 is these rows): its bytes of values, by name.
        if crate::code_rule_dsl::logic::profile::on() {
            for (name, r) in &relations {
                crate::code_rule_dsl::prof::count_named_args(format_args!("batch relation {name} (bytes of values)"), 8 * Source::len(r) * Source::columns(r).len());
            }
        }
        let used = keeps.then(|| {
            used.sort_unstable();
            used.dedup();
            used
        });
        Ok(made::Made { relations, matched, waved, read: made, strings_from, used })
    }

    /// A batch of `documents` taking what `earlier` holds of them as made, as a run's corpus batch does
    /// (`with_matchers_from`: decisions 0616, 0683), with no matchers.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn after(store: &dyn FactStore, documents: Vec<impl Into<Input>>, projection: &Projection, earlier: Earlier) -> StoreResult<Arc<Self>> {
        let mut growth = Growth { renew: earlier.held, keeps_strings: earlier.session, share: earlier.chunks, ..Growth::default() };
        Self::add(&mut growth, store, inputs(documents), projection, &[], &[], false, None, &HashMap::new(), false).map(|(batch, _)| batch)
    }
    /// Its vocabulary's strings (`vocabulary`), sorted: a text test's scan reads them.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn vocabulary_strings(&self) -> Vec<String> {
        let mut v: Vec<String> = self.vocabulary().0;
        v.sort();
        v
    }

    /// How many groups of documents the batch has made rows of (decision 0494).
    pub fn groups(&self) -> usize {
        self.rows.groups()
    }

    /// How many groups it has made, those set aside because another read made one of their documents first too: its
    /// groups, unless a document was made twice.
    pub fn makes(&self) -> usize {
        self.rows.makes()
    }

    /// The node view's first rows by document.
    pub fn nodes(&self) -> made::Firsts<'_> {
        self.firsts(View::Node)
    }

    /// The view's first rows by document (decision 0494), in the batch's views' directory (decision 0353 step 3 on the
    /// CPU): written once, for every view, from each document's counts (those given, the documents' table's, else
    /// its made projection's) on the first read of any.
    pub(super) fn firsts(&self, view: View) -> made::Firsts<'_> {
        self.firsts_at(slot_of(view))
    }

    /// Whether the views' first rows are written (`firsts`): a view's `len` before them is its counts given.
    pub(super) fn firsts_written(&self) -> bool {
        self.offsets.counted.get().is_some()
    }

    /// The first rows by document of the directory's slot `slot` (`view_reads::ROWS`' order; `firsts`), a view's or a
    /// relation of the tape's answers' (`tape_rows::TapeRows::slot`).
    pub(super) fn firsts_at(&self, slot: usize) -> made::Firsts<'_> {
        use rerail_clif::view_reads::{ROWS, TAPE, ViewDir};
        let free = tape_rows::free_slots();
        // The slots no view's counts give (`doc`'s): written alone, first, so a read of one makes no document.
        self.offsets.free.get_or_init(|| {
            let dir = self.docs.dir().cast_mut();
            let n = self.docs.len();
            let mut at = [0u32; 1];
            for i in 0..=n {
                for (k, &s) in free.iter().enumerate() {
                    // SAFETY: the directory `made::directory` wrote in the batch's block; slot `s` of row `i` is
                    // written by this alone, once (the views' fill below leaves it).
                    unsafe {
                        if i == n {
                            std::ptr::addr_of_mut!((*dir).ends[s]).write(at[k]);
                        } else {
                            std::ptr::addr_of_mut!((*ViewDir::block_rows(dir).add(ViewDir::row_at(dir, i as u32) as usize)).rows[s]).write(at[k]);
                        }
                    }
                }
                if i < n {
                    for (a, c) in at.iter_mut().zip(tape_rows::count_free(self, i)) {
                        *a = u32::try_from(*a as usize + c).expect("a view's rows past u32");
                    }
                }
            }
        });
        if free.contains(&slot) {
            return made::Firsts::new(&self.docs, slot);
        }
        // The documents the fill below would make one at a time, made first on the cores, outside its once (a pool
        // thread that waits on a once runs no job).
        if self.offsets.counted.get().is_none() {
            self.docs.make_uncounted();
        }
        self.offsets.counted.get_or_init(|| {
            let dir = self.docs.dir().cast_mut();
            let (wants_field, wants_sibling) = (self.projection.wants("field"), self.projection.wants("next_sibling"));
            let (wants_spread, wants_end) = (self.projection.wants("spread"), self.projection.wants("end_point"));
            // `op`'s names are made only where its program reads it (`names`): else it has no rows to read them for.
            let wants_op = self.projection.wants("op");
            let mut at = [0u32; ROWS];
            let n = self.docs.len();
            let row32 = |v: usize| u32::try_from(v).expect("a view's rows past u32");
            for i in 0..=n {
                // SAFETY: the directory `made::directory` wrote in the batch's block; row `i` is one of its, its slots
                // but the free ones (written above, read meanwhile) written by this alone (its search layer's keys
                // are read beside it, field by field).
                unsafe {
                    for k in (0..ROWS).filter(|k| !free.contains(k)) {
                        if i == n {
                            std::ptr::addr_of_mut!((*dir).ends[k]).write(at[k]);
                        } else {
                            std::ptr::addr_of_mut!((*ViewDir::block_rows(dir).add(ViewDir::row_at(dir, i as u32) as usize)).rows[k]).write(at[k]);
                        }
                    }
                }
                if i == n {
                    break;
                }
                let counts = self.docs.counts(i);
                let c = counts.map(|c| c as usize);
                let [nodes, fielded, siblings, locs] = [c[0], c[1], c[2], c[3]];
                let own = [nodes, nodes.saturating_sub(1), if wants_field { fielded } else { 0 }, if wants_sibling { siblings } else { 0 }, locs];
                // `ROWS`' order: node, child, field, core_node, line, the four `Loc` views, tape, ast_depth,
                // node_order, `op`, a token's four `Loc` views, `doc` (a free slot, written above), `visit_index`
                // (`tape_rows::count`'s), `text`, `def_unit`, then siblings; then the host's alone: the token order's four,
                // `spread`, `end_point`, and the tape's other relations (`tape_rows`), whose token order's four it counts too.
                // A token's `Loc` views have the positions the tape stores alone, its nodes then its tokens (decision
                // 0724 §3).
                let (node_locs, tokens) = (own[4], if own[4] == 0 { 0 } else { nodes + c[4] });
                let views: [usize; TAPE] = [
                    own[0], own[1], own[2], own[0], own[0], node_locs, node_locs, node_locs, node_locs, own[0], own[0], own[0], if wants_op { c[9] } else { 0 },
                    tokens, tokens, tokens, tokens, 0, 0, c[11], own[0],
                    own[3], 0, 0, 0, 0, if wants_spread { c[5] } else { 0 }, if wants_end { nodes } else { 0 },
                ];
                let mut by: [usize; ROWS] = std::array::from_fn(|k| views.get(k).copied().unwrap_or(0));
                tape_rows::count(self, i, &counts, &mut by);
                for k in 0..ROWS {
                    at[k] = row32(at[k] as usize + by[k]);
                }
            }
            // SAFETY: as above.
            unsafe { std::ptr::addr_of_mut!((*dir).counted).write(1) };
        });
        made::Firsts::new(&self.docs, slot)
    }
    /// The document and its row index of `row`: the directory's search (`ViewDir::doc_of_row`), `memo` the
    /// caller's. Rows are read in runs of one document, so the document found last is tried before the search: a
    /// stale memo costs a comparison, never a wrong document (the search per row was 13 s of the pack's cold run).
    /// A memo is the caller's for one view of one batch: a reader of several keeps one each.
    pub fn locate(&self, view: View, row: usize, memo: &mut u32) -> (&Projected, usize) {
        let (doc, i) = self.locate_doc(view, row, memo);
        (&self.docs[doc], i)
    }
    /// `locate`'s document, by index, and the row's index in it, with no document made.
    pub fn locate_doc(&self, view: View, row: usize, memo: &mut u32) -> (usize, usize) {
        let firsts = self.firsts(view);
        let doc = firsts.doc_of(row, *memo);
        *memo = doc as u32;
        (doc, row - firsts.at(doc))
    }
    /// The documents of file `file`'s programs (decision 0431 §4).
    fn programs_of(&self, file: u32) -> impl Iterator<Item = usize> + '_ {
        let at = self.programs.partition_point(|&[f, _]| f < file);
        self.programs[at..].iter().take_while(move |&&[f, _]| f == file).map(|&[_, d]| d as usize)
    }
    /// Cell `n`'s document in the batch and its low bits (a node's, a stored token's or a span's id; decision 0724
    /// §9): the one read of a cell's document on the host, `memo` the document tried first. `None` for a negative
    /// cell or one of no document of the batch.
    pub fn cell_at(&self, n: i64, memo: &mut u32) -> Option<(usize, u32)> {
        if n < 0 {
            return None;
        }
        if rerail_blocks::located::is_based_cell(n) && let Some(cell) = self.docs.of_cell(n as u32) {
            return Some(cell);
        }
        // A keyed id: a span's, and every id where cells are keyed; below `1 << 32`, one of a document keyed 0's
        // (`rerail_blocks::located`), which no taken page holds.
        let doc = self.doc(rerail_blocks::located::Located::key_wide(n), memo)?;
        Some((doc, rerail_blocks::located::Located(n).low()))
    }
    /// `cell_at`, its document found from `hint` (`doc_near`).
    fn cell_near(&self, n: i64, hint: &mut u32) -> Option<(usize, u32)> {
        if n < 0 {
            return None;
        }
        if rerail_blocks::located::is_based_cell(n) && let Some(cell) = self.docs.of_cell(n as u32) {
            return Some(cell);
        }
        // A keyed id: a span's, and every id where cells are keyed; below `1 << 32`, one of a document keyed 0's
        // (`rerail_blocks::located`), which no taken page holds.
        let doc = self.doc_near(rerail_blocks::located::Located::key_wide(n), hint)?;
        Some((doc, rerail_blocks::located::Located(n).low()))
    }
    /// The cell of low bits `low` of document `doc` of the batch (`cell_at`'s inverse): a node's or a token's its
    /// document's base and its tape position where the cells are based, a span's (and every keyed one) its key
    /// above it.
    pub fn cell(&self, doc: usize, low: u32) -> i64 {
        match self.docs[doc].cells() {
            Some(base) if granules::span_of(low).is_none() => i64::from(base + low),
            _ => rerail_blocks::located::Located::new(self.docs.key(doc), low).0,
        }
    }
    /// The document of key `d`, by index: the directory's search (`ViewDir::doc_of_key`), `memo` the caller's, as
    /// `locate`'s.
    fn doc(&self, d: i64, memo: &mut u32) -> Option<usize> {
        let d = u32::try_from(d).ok()?;
        let found = self.docs.position_from(d, *memo)?;
        *memo = found as u32;
        Some(found)
    }
    /// `doc`, from `hint` (the document a probe before found): checked, then the next one, then searched.
    fn doc_near(&self, d: i64, hint: &mut u32) -> Option<usize> {
        let d = u32::try_from(d).ok()?;
        let h = *hint as usize;
        for i in [h, h + 1] {
            if i < self.docs.len() && self.docs.key(i) == d {
                *hint = i as u32;
                return Some(i);
            }
        }
        let i = self.docs.position(d)?;
        *hint = i as u32;
        Some(i)
    }
    /// `node`, its document found from `hint` (`doc_near`).
    fn node_near(&self, n: i64, hint: &mut u32) -> Option<(usize, u32)> {
        self.node_nearer(n, hint, &mut { rerail_clif::ids::NONE })
    }
    /// `node_near`, the id's slot entry first looked for at `slot` (`Projected::local_of_near`), checked there.
    fn node_nearer(&self, n: i64, hint: &mut u32, slot: &mut u32) -> Option<(usize, u32)> {
        let (doc, low) = self.cell_near(n, hint)?;
        let local = self.docs[doc].local_of_near(low, slot)?;
        (local < self.docs[doc].len()).then_some((doc, local))
    }
    /// The document index and node of id `n`.
    pub fn node(&self, n: i64, memo: &mut u32) -> Option<(usize, u32)> {
        let (doc, low) = self.cell_at(n, memo)?;
        let local = self.docs[doc].local_of(low)?;
        (local < self.docs[doc].len()).then_some((doc, local))
    }
    /// `node_near`, and the node's tape node (`Projected::node`) where it is known: a rule's body probes several views
    /// by the same node in turn (`kind(n, k)`, `text(n, s)`, `docof(n, d)`), and each probe searched the id's granule
    /// and selected its tape node again, a sixth of `all`'s per-file samples. `memo` is the read's (`NodeMemo`, which
    /// the join hands from step to step): the id it holds, where it is `n` of these documents, else `n` found and kept.
    #[inline]
    /// Missed, the id is searched from `slot` (`node_nearer`, the probe's own hint of where its last id lay).
    fn node_hint(&self, n: i64, hint: &mut u32, slot: &mut u32, memo: &std::cell::Cell<super::NodeMemo>) -> Option<(usize, u32, u32)> {
        let m = memo.get();
        let docs = self.docs.addr();
        if m.docs == docs && m.id == n && (m.doc as usize) < self.docs.len() && std::ptr::from_ref(&self.docs[m.doc as usize]) as usize == m.at {
            return Some((m.doc as usize, m.local, m.x));
        }
        let (doc, local) = self.node_nearer(n, hint, slot)?;
        let p = &self.docs[doc];
        let at = std::ptr::from_ref(p) as usize;
        // Ids that are tape positions carry their tape node.
        let x = if p.tape_ids() { p.position_of(n) } else { NONE };
        memo.set(super::NodeMemo { docs, id: n, doc: doc as u32, local, x, at });
        Some((doc, local, x))
    }
    /// Node `local` of document `doc`'s tape node, id `n`: selected, and kept in `memo` where it holds that node
    /// (`node_hint`).
    #[inline]
    fn tape_node(&self, doc: usize, local: u32, n: i64, memo: &std::cell::Cell<super::NodeMemo>) -> u32 {
        let p = &self.docs[doc];
        if p.tape_ids() {
            return p.position_of(n);
        }
        let x = p.node(local);
        let m = memo.get();
        if m.docs == self.docs.addr() && m.id == n && m.doc as usize == doc && m.local == local && m.at == std::ptr::from_ref(p) as usize {
            memo.set(super::NodeMemo { x, ..m });
        }
        x
    }
    /// The `node` view's rows by kind over a views' directory of `batches` (the batch's own, or a layered one's: the
    /// chunk's batch, then its values', `views_over`), as a stage probing the view by its kind reads them
    /// (`rerail_reads::views::KindTable`): every batch's rows of each kind of its tape tags' dialects (`KindRows`,
    /// decision 0700: made once a batch and a kind, here where not yet), and a table naming where each kind's rows
    /// lie, written into the first batch's block (every batch's: a layered directory's are one block). Its offset in
    /// the block, `None` where its offsets there are past 32 bits (decision 0740). A table of where the rows lie, not a
    /// copy of them (decision 0353: an index in its relation's block).
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub(super) fn kind_table_over(batches: &[&Batch]) -> Option<u64> {
        use rerail_clif::view_reads::{KindSeg, KindTable};
        let block = &batches[0].block;
        let stride = i64::from(crate::code_rule_dsl::facts::core::KIND_STRIDE);
        // Each batch's rows of each kind, its first document of the directory (the documents before it), in the
        // directory's batches' order.
        let mut lists: Vec<(i64, u32, &[u32])> = Vec::new();
        let mut base = 0u32;
        for b in batches {
            debug_assert!(Arc::ptr_eq(&b.block, block), "a layered directory's batches share one block");
            for &(tag, _) in &b.kinds {
                let Some(dialect) = b.dialects.get(tag) else { continue };
                for code in 0..dialect.canonical.len() as i64 {
                    let kind = i64::from(tag) * stride + code;
                    let rows = b.by_kind(kind);
                    if !rows.is_empty() {
                        lists.push((kind, base, rows));
                    }
                }
            }
            base += b.docs.len() as u32;
        }
        // The kinds, ascending, each with its runs in the batches' order (a stable sort).
        lists.sort_by_key(|l| l.0);
        let (mut kinds, mut vstart, mut segs) = (Vec::new(), Vec::new(), Vec::new());
        let mut v = 0u32;
        for &(kind, doc_base, rows) in &lists {
            if kinds.last() != Some(&kind) {
                kinds.push(kind);
                vstart.push(v);
            }
            segs.push(KindSeg { v, doc_base, at: u32::try_from(block.offset_of(rows.as_ptr())).ok()? });
            v += rows.len() as u32;
        }
        vstart.push(v);
        let (pk, pv, ps, pt) = (block.alloc_t::<i64>(kinds.len().max(1)), block.alloc_t::<u32>(vstart.len()), block.alloc_t::<KindSeg>(segs.len().max(1)), block.alloc_t::<KindTable>(1));
        // SAFETY: each just allocated in the block, as many as written.
        unsafe {
            std::ptr::copy_nonoverlapping(kinds.as_ptr(), pk, kinds.len());
            std::ptr::copy_nonoverlapping(vstart.as_ptr(), pv, vstart.len());
            std::ptr::copy_nonoverlapping(segs.as_ptr(), ps, segs.len());
            pt.write(KindTable { nkinds: kinds.len() as u32, nsegs: segs.len() as u32, kinds: u32::try_from(block.offset_of(pk)).ok()?, vstart: u32::try_from(block.offset_of(pv)).ok()?, segs: u32::try_from(block.offset_of(ps)).ok()? });
        }
        crate::code_rule_dsl::prof::count("views.kind_table.segments", segs.len());
        Some(block.offset_of(pt) as u64)
    }
    /// The batch's own `kind_table_over`, made once.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub(super) fn kind_table(&self) -> Option<u64> {
        *self.kind_table.get_or_init(|| Batch::kind_table_over(&[self]))
    }
    /// The `node` view's rows whose `kind` (column 2) is `kind`, ascending (`KindRows`).
    fn by_kind(&self, kind: i64) -> &[u32] {
        let stride = i64::from(crate::code_rule_dsl::facts::core::KIND_STRIDE);
        let (Ok(tag), true) = (u8::try_from(kind / stride), kind >= 0) else { return &[] };
        let Ok(at) = self.kinds.binary_search_by_key(&tag, |e| e.0) else { return &[] };
        let Some(dialect) = self.dialects.get(tag) else { return &[] };
        let places = self.kinds[at].1.get_or_init(|| (0..dialect.canonical.len()).map(|_| OnceLock::new()).collect());
        let Some(place) = places.get((kind % stride) as usize) else { return &[] };
        &place.get_or_init(|| { let _kind = rerail_prof::work::doing(rerail_prof::work::BUILD); KindRows::new(self, tag, kind as u32) }).rows
    }
    /// `by_kind`'s rows, each with its document and local id.
    fn kind_matches(&self, kind: i64) -> impl Iterator<Item = (usize, u32)> + '_ {
        let (rows, nodes) = (self.by_kind(kind), self.nodes());
        // The first row's document by search, then each next row's by advancing: the rows ascend.
        let first = rows.first().map_or(0, |&r| {
            let (mut lo, mut hi) = (0, self.docs.len());
            while lo + 1 < hi {
                let mid = (lo + hi) / 2;
                if nodes.at(mid) <= r as usize { lo = mid } else { hi = mid }
            }
            lo
        });
        let mut doc = first;
        rows.iter().map(move |&r| {
            while nodes.at(doc + 1) <= r as usize {
                doc += 1;
            }
            (doc, (r as usize - nodes.at(doc)) as u32)
        })
    }
    /// The `field` view's rows whose field is `field`, in row order, where the field index was built ahead (decision
    /// 0706 E4, `Source::build_value_index`: the planner builds an index a join needs, a lookup does not): `None` before.
    fn by_field(&self, field: i64) -> Option<&[[u32; 4]]> {
        self.fields.get().map(|k| k.of(field))
    }
    /// The `field` view's rows whose field is `field` (`by_field`'s), and their order by parent (`FieldRows::by_up`:
    /// indices into all the fields' rows, so into the first slice less its start, the second value).
    fn by_field_parent(&self, field: i64) -> (&[[u32; 4]], &[u32], u32) {
        let k = self.fields.get_or_init(|| FieldRows::new(self));
        k.keys.binary_search(&field).map_or((&[][..], &[][..], 0), |i| {
            let (s, e) = (k.starts[i] as usize, k.starts[i + 1] as usize);
            (&k.at[s..e], &k.by_up[s..e], s as u32)
        })
    }
    /// The document index and node or span of id `n`.
    fn loc(&self, n: i64, memo: &mut u32) -> Option<(usize, u32)> {
        let (doc, low) = self.cell_at(n, memo)?;
        let local = self.docs[doc].local_of(low)?;
        (local < self.docs[doc].len() || local < self.docs[doc].locs()).then_some((doc, local))
    }
    /// The view's row of node `local` of document `doc`, if it has one.
    fn row(&self, view: View, doc: usize, local: u32) -> Option<usize> {
        match view {
            View::Field | View::Sibling | View::Spread => self.row_of_node(view, doc, local, self.docs[doc].node(local)),
            // A token's row is found by its tape node (`row_of_node`), not its node's.
            View::Op => None,
            _ => self.row_of_node(view, doc, local, NONE),
        }
    }
    /// The name atom of anonymous child `x` of a numbered node of `p` (`op`'s `s`): its tape code's, in the document's
    /// entry (`ViewDoc::names`), the table the kernels' `view_op` reads.
    pub(super) fn op_atom(&self, p: &Projected, x: u32) -> i64 {
        let entry = view_docs::ViewEntry::new(p.block(), p, self.dialects.get(p.tag()), self.docs.names());
        entry.names().get(p.f().tape_code(x) as usize).map_or(-1, |&a| i64::from(a))
    }
    /// The strings `op`'s `s` column holds in this batch's made documents, and their atoms (`op_atom`): each
    /// anonymous child's kind name (`Item::Op`, as the view reads it), from its document's entry (`ViewDoc::names`).
    /// They are atoms of the tape's codes, not strings a document's walk interns, so a text test over `op`
    /// (`op(n, o), o = "=="`, decision 0037) tests them from here: the batch's strings alone held no operator. None
    /// where the batch reads no `op` (its entries hold no names).
    pub(super) fn op_vocabulary(&self) -> (Vec<String>, Vec<u32>) {
        if self.docs.names().is_none() {
            return (Vec::new(), Vec::new());
        }
        let mut ops: std::collections::BTreeMap<u32, String> = std::collections::BTreeMap::new();
        for i in (0..self.docs.len()).filter(|&i| self.docs.is_made(i)) {
            let p = &self.docs[i];
            // A document of no grammar (held by its path alone) has no tokens.
            let Some(d) = self.dialects.get(p.tag()) else { continue };
            let entry = view_docs::ViewEntry::new(p.block(), p, Some(d), self.docs.names());
            let (f, names) = (p.f(), entry.names());
            let codes: BTreeSet<u32> = p.ranks().iter(Item::Op).map(|(_, x)| f.tape_code(x)).collect();
            for c in codes {
                if let Some(&a) = names.get(c as usize) {
                    ops.entry(a).or_insert_with(|| d.atom_name(f.code_entry(c).0).to_owned());
                }
            }
        }
        ops.into_iter().map(|(a, s)| (s, a)).unzip()
    }
    /// Each node and position with the text whose atom is `atom` (`text` read by its `s`, decision 0656 step 4): its
    /// document, local id and a node's tape node. Only the documents whose index says a node or span can have the text
    /// are made and walked (`DocIndex::may_have_text`; a text-only document's source searched), each one's rows
    /// compared by their bytes, no text interned.
    fn text_matches(&self, atom: i64, mut each: impl FnMut(usize, u32, u32)) {
        let Some(text) = u32::try_from(atom).ok().and_then(|a| self.atoms.value(a).ok().flatten()) else { return };
        let t = text.as_bytes();
        let mut needle = rerail_tape_format::doc_index::TextNeedle::new(t);
        for doc in 0..self.docs.len() {
            let facts = &self.docs.input(doc).facts;
            let source = facts.source.as_bytes();
            let found = if facts.tape.is_none() {
                needle.find_in(source).map(Some)
            } else {
                facts.alone(|f| f.index().find_text_with(&mut needle, source))
            };
            let Some(first_hit) = found else {
                continue;
            };
            self.docs[doc].text_rows_of_with(&mut needle, first_hit, |local, x| each(doc, local, x));
        }
    }
    /// `row`, the node's tape node `x` known (read only by the `field` view: its rows are the fielded nodes).
    fn row_of_node(&self, view: View, doc: usize, local: u32, x: u32) -> Option<usize> {
        let within = match view {
            View::Node | View::Line | View::Tape | View::Core | View::Depth | View::Order | View::Unit | View::End => Some(local as usize),
            View::Loc(place) => self.docs[doc].loc_row(place.token(), local).map(|r| r as usize),
            View::Child => (local > 0).then(|| local as usize - 1),
            View::Field => self.docs[doc].ranks().local(Item::Field, x).map(|r| r as usize),
            View::Sibling => self.docs[doc].ranks().local(Item::Sibling, x).map(|r| r as usize),
            View::Spread => self.docs[doc].ranks().local(Item::Spread, x).map(|r| r as usize),
            View::Op => self.docs[doc].ranks().local(Item::Op, x).map(|r| r as usize),
            View::Text => self.docs[doc].text_row_of(local, x).map(|r| r as usize),
        }?;
        Some(self.firsts(view).at(doc) + within)
    }
    /// The rows of nodes with ids in `lo..=hi`.
    fn between(&self, view: View, lo: i64, hi: i64) -> rerail_blocks::vector::Vector<usize> {
        let mut rows = rerail_blocks::vector::Vector::new();
        // Cells (decision 0724 §9): each document's are its base and up, its bases in no order of its keys. The
        // documents whose cells meet the range, their ids that fall in it.
        for doc in 0..self.docs.len() {
            let Some(first) = self.docs.node_cell(doc, 0) else { continue };
            let p = &self.docs[doc];
            if first + p.f().len() as i64 <= lo || first > hi {
                continue;
            }
            let ids: Box<dyn Iterator<Item = (u32, i64)>> = if matches!(view, View::Loc(_) | View::Text) { Box::new(p.loc_ids()) } else { Box::new(p.node_ids().map(|(l, _, n)| (l, n))) };
            let mut locals: Vector<u32> = ids.filter(|&(_, n)| (lo..=hi).contains(&n)).map(|(l, _)| l).collect();
            locals.sort_unstable();
            rows.extend(locals.into_iter().filter_map(|local| self.row(view, doc, local)));
        }
        rows
    }
}

struct Viewed {
    batch: Arc<Batch>,
    view: View,
    /// The view's relation of no columns, its indexes' block, for a view the device reads in place (decision 0478 step
    /// 3): made the first time it is read there. `None` inside when no block could be had.
    home: std::sync::OnceLock<Option<crate::code_rule_dsl::facts::rows::Part>>,
}
/// Whether a base relation's column of this name holds a node, as the batch's makers name them (`n`, `p`, `c`, `a`,
/// `b`: `intval(n, v)`, `child(p, c, i)`; a tape's parent `par`, -1 at a root), where no declaration says
/// (`place_type::base_node_column`).
pub fn node_column_name(column: &str) -> bool {
    matches!(column, "n" | "p" | "c" | "a" | "b" | "par")
}

impl Viewed {
    fn columns(view: View) -> &'static [&'static str] {
        match view {
            View::Node => &["d", "n", "kind", "start", "end_"],
            View::Line => &["n", "l"],
            View::Child => &["p", "c", "idx"],
            View::Field => &["p", "f", "c"],
            View::Tape => &["n", "par", "size", "depth"],
            View::Core => &["d", "t", "n"],
            View::Depth => &["n", "k"],
            View::Order => &["n", "k"],
            View::Sibling => &["a", "b"],
            View::Unit => &["n", "u"],
            View::Op | View::Text => &["n", "s"],
            View::End => &["n", "p"],
            View::Spread => &["n"],
            View::Loc(Place::Line | Place::EndLine | Place::TokenLine | Place::TokenEndLine) => &["n", "l"],
            View::Loc(Place::Col | Place::TokenCol) => &["n", "c"],
            View::Loc(Place::Docof | Place::TokenDocof) => &["n", "d"],
            View::Loc(Place::Report) => &["n", "line", "column", "end_line", "end_column"],
        }
    }
    /// What column `column` holds, its documents made or not (`value_of`, `loc_value`): a document's key, a node of
    /// the batch's (`node_order`'s key is one: `key << 32 | order`), or a `u32` (a kind, a field, a position, a
    /// line, a column, a depth, a size, a child's place, a tape id; the report's columns, `col + 1`, are too: a
    /// position is a `u32` offset in a text of at most `u32::MAX` bytes, so a column is at most `u32::MAX - 1`). Not
    /// known: `tape`'s parent (its root's is `-1`).
    pub(super) fn col_kind(&self, column: usize) -> Option<made::ColKind> {
        Self::kind_of(self.view, column)
    }
    /// `col_kind` of view `view`'s column `column`.
    fn kind_of(view: View, column: usize) -> Option<made::ColKind> {
        use made::ColKind;
        match (view, *Self::columns(view).get(column)?) {
            (View::Tape, "par") => None,
            (View::Node | View::Core | View::Loc(Place::Docof | Place::TokenDocof), "d") => Some(ColKind::Key),
            (View::Loc(Place::Col | Place::TokenCol), "c") => Some(ColKind::U32),
            // -1 for none: no sibling before (`prev_id`), no end point made (`end_id`).
            (View::Sibling, "a") | (View::End, "p") => Some(ColKind::NodeOrNone),
            // A text's atom (`Projected::text_atom`), an anonymous child's name's (`ViewDoc::names`).
            (View::Text | View::Op, "s") => Some(ColKind::Atom),
            (View::Order, "k") => Some(ColKind::Node),
            (_, c) if node_column_name(c) => Some(ColKind::Node),
            (View::Node, "kind" | "start" | "end_")
            | (View::Child, "idx")
            | (View::Field, "f")
            | (View::Tape, "size" | "depth")
            | (View::Core, "t")
            | (View::Depth, "k")
            | (View::Line | View::Loc(Place::Line | Place::EndLine | Place::TokenLine | Place::TokenEndLine), "l")
            | (View::Loc(Place::Report), "line" | "column" | "end_line" | "end_column") => Some(ColKind::U32),
            _ => None,
        }
    }
    /// Document `doc`'s `n` rows, as they lie, onto `laid`. A row is a numbered item's, in the order the tape holds
    /// them (local ids: nodes in preorder, which a node's id rises with, decision 0724 §1), so a view of nodes is in
    /// order on its own column (`node`'s on its document, then the node). A `Loc` view's rows are its positions: its
    /// nodes, then its tokens, then its spans, each part rising on `n` and each span slot's spans apart
    /// (`granules::span_low`): a run each. `text`'s nodes with text, then its positions, and `op`'s tokens (each row
    /// its token's parent, which falls where a token follows a nested node's) are split where `n` falls, walked off
    /// the tape.
    fn doc_runs(&self, doc: usize, n: u32, laid: &mut rerail_blocks::order::Laid) {
        use rerail_blocks::order::Order;
        let on = |c: usize, then: &[usize]| Order::on(c, then);
        let walk = |laid: &mut rerail_blocks::order::Laid, lo: u32, hi: u32| {
            let p = &self.batch.docs[doc];
            let mut last: Option<i64> = None;
            let lead = on(0, &[]);
            for i in lo..hi {
                let v = self.value_at(p, i as usize, 0);
                laid.push_joined(1, &lead, last.is_some_and(|l| l <= v));
                last = Some(v);
            }
        };
        match self.view {
            View::Node | View::Core => laid.push(n, on(0, &[1])),
            View::Line | View::Tape | View::Depth | View::Order | View::Unit | View::End | View::Spread => laid.push(n, on(0, &[])),
            View::Child | View::Sibling => laid.push(n, on(1, &[])),
            View::Field => laid.push(n, on(2, &[])),
            View::Loc(_) => {
                let p = &self.batch.docs[doc];
                let (nodes, tokens) = (p.len().min(n), p.tokens().min(n.saturating_sub(p.len())));
                laid.push(nodes, on(0, &[]));
                laid.push(tokens, on(0, &[]));
                let mut at = nodes + tokens;
                while at < n {
                    let k = (n - at).min(granules::INDEX - (at - nodes - tokens) % granules::INDEX);
                    laid.push(k, on(0, &[]));
                    at += k;
                }
            }
            View::Text | View::Op => walk(laid, 0, n),
        }
        #[cfg(debug_assertions)]
        {
            let p = &self.batch.docs[doc];
            let end = laid.len();
            for (a, b, o) in laid.within(end - n, end) {
                let row = |i: u32| move |c: usize| self.value_at(p, (i - (end - n)) as usize, c);
                debug_assert!((a + 1..b).all(|i| o.le(&row(i - 1), &row(i))), "{:?}: document {doc}'s rows {a}..{b} not in {o:?}", Self::columns(self.view));
            }
        }
    }
    /// The column holding the row's own node, which ranges and direct lookups address.
    fn own(&self) -> usize {
        match self.view {
            View::Node | View::Child | View::Sibling => 1,
            View::Line | View::Depth | View::Order | View::Unit | View::End | View::Spread | View::Loc(_) | View::Text => 0,
            View::Field | View::Core => 2,
            View::Tape => 0,
            // No column is a token's own: a lookup by `n` is by its node (`lookup_docs`).
            View::Op => 2,
        }
    }
    /// The column holding the row's parent, looked up through the children lists.
    fn parent(&self) -> Option<usize> {
        Self::parent_of(self.view)
    }
    /// `parent` of view `view`.
    fn parent_of(view: View) -> Option<usize> {
        match view {
            View::Child | View::Field => Some(0),
            View::Tape => Some(1),
            View::Node | View::Line | View::Core | View::Depth | View::Order | View::Sibling | View::Unit | View::Op | View::End | View::Spread | View::Loc(_) | View::Text => None,
        }
    }
}
/// `node`'s column `column` over `batch`, counted without reading its rows (decision 0329): its distinct values, the
/// sum of their counts' squares, and each value's count. A kind's count is its codes' nodes, a document's its nodes;
/// `n` is the key (each value once, no counts). `None` for another column (`node_column_counted`).
///
/// Each document's nodes and codes are its index's counts where they answer for its projection (decision 0656 step
/// 4, `Docs::indexed_codes`): no document is made to count them. Else its projection's, made (`doc_codes`).
pub fn node_column_counts(batch: &Batch, column: usize) -> Option<(i64, i64, Option<Vec<(i64, i64)>>)> {
    let squares = |counts: &[(i64, i64)]| counts.iter().map(|&(_, n)| n * n).sum::<i64>();
    let docs = 0..batch.docs.len();
    match column {
        0 => {
            let counts: Vec<(i64, i64)> = docs.map(|i| (i64::from(batch.docs.key(i)), i64::from(doc_codes(batch, i, false).0))).filter(|&(_, n)| n > 0).collect();
            Some((counts.len() as i64, squares(&counts), Some(counts)))
        }
        1 => {
            let n: i64 = docs.map(|i| i64::from(doc_codes(batch, i, false).0)).sum();
            Some((n, n, None))
        }
        2 => {
            // Each code read as the column reads it (`Dialect::kind`: its canonical code).
            let mut by: HashMap<i64, i64> = HashMap::new();
            for i in docs {
                let tag = batch.docs.tag(i);
                let Some(dialect) = batch.dialects.get(tag) else { continue };
                for (code, n) in doc_codes(batch, i, true).1 {
                    *by.entry(i64::from(kind_atom(tag, dialect.canonical.get(usize::from(code)).copied().unwrap_or(code)))).or_default() += i64::from(n);
                }
            }
            let mut counts: Vec<(i64, i64)> = by.into_iter().collect();
            counts.sort_unstable();
            Some((counts.len() as i64, squares(&counts), Some(counts)))
        }
        _ => None,
    }
}

/// Document `i`'s nodes, and (`codes`) each of their codes' count as the `node` view reads the code (`Dialect::code`):
/// off its index where that answers for its projection (`Docs::indexed_codes`), made or not: counted off a made
/// projection, every node's kind was read at each of the planner's counts, once `text`'s view had
/// made the documents); else off its projection, made.
fn doc_codes(batch: &Batch, i: usize, codes: bool) -> (u32, Vec<(u16, u32)>) {
    if let Some(x) = batch.docs.indexed_codes(i) {
        return x;
    }
    let p = batch.docs.get(i).expect("a document of the batch");
    let mut by: std::collections::BTreeMap<u16, u32> = Default::default();
    // A text-only document has no dialect and no nodes.
    if let Some(dialect) = batch.dialects.get(p.tag()).filter(|_| codes) {
        for (_, id) in p.nodes() {
            *by.entry(dialect.code(p.f(), id)).or_default() += 1;
        }
    }
    (p.len(), by.into_iter().collect())
}

/// Whether `node_column_counts` counts `node`'s column `column`: known before it counts, which makes the documents
/// whose index does not answer for them.
pub fn node_column_counted(column: usize) -> bool {
    column <= 2
}

impl Source for Viewed {
    fn syntax_batch(&self)->Option<Arc<dyn std::any::Any + Send + Sync>> {Some(Arc::clone(&self.batch) as _)}
    fn cells(&self) -> Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Cells>> {
        Some(Arc::clone(&self.batch) as _)
    }
    /// `docof`'s document column: a document's rows are its own, at its offsets, each counted under its file as its
    /// input names it (`Docs::file`, as a made one's): no document is made, where walking the made documents made
    /// every one.
    fn column_counts(&self, c: usize) -> Option<Vec<(i64, u64)>> {
        if !matches!((self.view, c), (View::Loc(Place::Docof | Place::TokenDocof), 1)) {
            return None;
        }
        let offsets = self.batch.firsts(self.view);
        let mut by: std::collections::BTreeMap<i64, u64> = std::collections::BTreeMap::new();
        for i in 0..self.batch.docs.len() {
            let n = offsets.range(i).len() as u64;
            if n > 0 {
                *by.entry(i64::from(self.batch.docs.file(i))).or_default() += n;
            }
        }
        Some(by.into_iter().collect())
    }
    /// A view's rows are in document order (decision 0494): a document's lie at its offset, counted.
    fn rows_of_documents(&self, docs: &BTreeSet<u32>) -> Option<rerail_blocks::vector::Vector<usize>> {
        let offsets = self.batch.firsts(self.view);
        Some(docs.iter().filter_map(|&k| self.batch.docs.position(k)).flat_map(|i| offsets.at(i)..offsets.at(i + 1)).collect())
    }
    fn host_view(&self) -> Option<crate::code_rule_dsl::facts::vtab::HostView> {
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        {
            // The views' directory at the host's addresses (`ViewsInPlace::host`), which holds every document's lines
            // and `Loc` rows or refuses those views.
            let view = device_chunk::device_view(self.view)?;
            let v = device_chunk::views_in_place(&self.batch)?;
            if (view == device_chunk::VIEW_LINE && !v.host.lines) || (matches!(self.view, View::Loc(_)) && !v.host.locs) {
                return None;
            }
            return Some(crate::code_rule_dsl::facts::vtab::HostView { dir: v.host.dir, kind: device_chunk::read_kind(view), rows: self.len(), keep: Arc::clone(&self.batch) as Arc<dyn std::any::Any + Send + Sync> });
        }
        #[allow(unreachable_code)]
        None
    }
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    fn device_view(&self) -> Option<crate::code_rule_dsl::facts::vtab::DeviceView> {
        let view = device_chunk::device_view(self.view)?;
        // A view is read in place where the device reads every tape (and for `line`, every document's lines; for the
        // `Loc` views and `text`, every document's places), or not at all: nothing makes its rows (decision 0353 step
        // 4). `text`'s atoms are its entries' (`tape_rows::texts`): every document's interned, before its directory.
        let loc = matches!(self.view, View::Loc(_) | View::Text);
        // The directory is of the process's device's addresses, which the stages read it by (decision 0440 step C):
        // none where its buffers have none (`views_in_place`), or there is no process device.
        let in_place = device_chunk::views_in_place(&self.batch)
            .filter(|v| {
                let (lines, locs) = v.holds();
                (view != device_chunk::VIEW_LINE || lines) && (!loc || locs)
            })
            .and_then(|v| v.read_of(view, Arc::clone(&self.batch) as Arc<dyn std::any::Any + Send + Sync>));
        let in_place = in_place.filter(|_| {
            let held = match self.view {
                View::Text => (0..self.batch.docs.len()).all(|d| self.batch.docs[d].derived.texts_held()),
                View::Unit => (0..self.batch.docs.len()).all(|d| self.batch.docs[d].derived.unit_held()),
                _ => true,
            };
            if !held {
                crate::code_rule_dsl::prof::count("views.refused.not_derived", 1);
            }
            held
        });
        let Some(in_place) = in_place else {
            crate::code_rule_dsl::prof::count(["views.refused.not_on_device.node", "views.refused.not_on_device.child", "views.refused.not_on_device.field", "views.refused.not_on_device.core", "views.refused.not_on_device.axis", "views.refused.not_on_device.line", "views.refused.not_on_device.end_line", "views.refused.not_on_device.col", "views.refused.not_on_device.docof", "views.refused.not_on_device.tline", "views.refused.not_on_device.tape", "views.refused.not_on_device.depth", "views.refused.not_on_device.order", "views.refused.not_on_device.op", "views.refused.not_on_device.doc", "views.refused.not_on_device.visit", "views.refused.not_on_device.text", "views.refused.not_on_device.unit"].get(view as usize).copied().unwrap_or("views.refused.not_on_device.other"), 1);
            return None;
        };
        // Room for an index at every entry of its directory, found again by every later binding (with room for one, each
        // binding probing it by another key made a fresh home of its own, never found again: ab138).
        let home = self.home.get_or_init(|| crate::code_rule_dsl::facts::rows::Part::for_device_indexed(0, self.len(), rerail_blocks::relation::ADDED_INDEXES).ok()).clone()?;
        Some(crate::code_rule_dsl::facts::vtab::DeviceView { view, rows: self.len(), in_place, home })
    }
    fn has_value(&self, column: usize, value: i64) -> Option<bool> {
        if column == self.own() {
            return None;
        }
        let (mut memo, mut any) = (crate::code_rule_dsl::facts::vtab::NO_MEMO, false);
        self.lookup_runs(column, value, None, &mut memo, &mut |r| any |= !r.is_empty()).then_some(any)
    }
    /// The `node` view's rows by kind (`Batch::kind_table`), where the view is read in place.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    fn kind_table(&self) -> Option<crate::code_rule_dsl::facts::vtab::KindTableAt> {
        let v = device_chunk::views_in_place(&self.batch).filter(|_| matches!(self.view, View::Node))?;
        Some(crate::code_rule_dsl::facts::vtab::KindTableAt { at: self.batch.kind_table()?, dir: v.host.dir, dir_at: v.at as u64 })
    }
    fn columns(&self) -> Vec<String> {
        Self::columns(self.view).iter().map(|c| (*c).to_owned()).collect()
    }
    fn col_bounds(&self, column: usize) -> Option<[i64; 2]> {
        self.col_kind(column).map(|k| self.batch.bounds_of(k))
    }
    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }
    /// Each document's rows, in its runs (`doc_runs`).
    fn laid(&self) -> rerail_blocks::order::Laid {
        let firsts = self.batch.firsts(self.view);
        let mut laid = rerail_blocks::order::Laid::no_rows();
        for doc in 0..firsts.len() {
            let n = firsts.range(doc).len() as u32;
            if n > 0 {
                self.doc_runs(doc, n, &mut laid);
            }
        }
        laid
    }
    /// In `node` and `core_node`, each `doc_runs` run is one document's rows so column 0 (`d`) is constant within
    /// every run. Projections omitting `d` (such as `kind` reading `[1, 2]`) still inherit the `n` order per run.
    fn run_constant_cols(&self) -> &[usize] {
        match self.view {
            View::Node | View::Core => &[0],
            _ => &[],
        }
    }
    fn len(&self) -> usize {
        self.batch.firsts(self.view).total()
    }
    /// A node's document or column found from its id (`docof`, `col`: 4 and 3.5 derived lookups), a parent's
    /// children listed (`child` 2, `field` 1.7): decision 0312. The rest about one.
    fn lookup_cost(&self, column: usize) -> f64 {
        match (self.view, column) {
            (View::Loc(Place::Docof | Place::TokenDocof), 0) => 4.0,
            (View::Loc(Place::Col | Place::TokenCol), 0) => 3.5,
            (View::Child, 0) => 2.0,
            (View::Field, 0) => 1.7,
            _ => 1.0,
        }
    }
    fn estimated_matches(&self, column: usize, batch: bool) -> usize {
        let per = if column == self.own() {
            1
        } else if Some(column) == self.parent() {
            4
        } else if matches!(self.view, View::Node | View::Core) && column == 0 {
            self.len() / self.batch.docs.len().max(1)
        } else if matches!(self.view, View::Order) && column == 1 {
            1
        } else if matches!(self.view, View::Core) && column == 1 {
            // One probe per document of the batch.
            self.batch.docs.len()
        } else {
            (self.len() / 64).max(1)
        };
        if batch { per * 8 } else { per }
    }
    fn indexed(&self, column: usize) -> bool {
        column == self.own()
            || Some(column) == self.parent()
            || matches!(self.view, View::Node) && matches!(column, 0 | 2)
            || matches!(self.view, View::Core) && matches!(column, 0 | 1)
            || matches!(self.view, View::Order) && column == 1
            || matches!(self.view, View::Sibling) && column == 0
            || matches!(self.view, View::Unit) && column == 1
            || matches!(self.view, View::Op) && column == 0
            || matches!(self.view, View::Text) && column == 1
            || matches!(self.view, View::End) && column == 1
            || matches!(self.view, View::Loc(Place::Docof | Place::TokenDocof)) && column == 1
    }
    /// Its own column's range (`Batch::between`): each document's rows in it, ascending, documents in row order.
    fn range_indexed(&self, column: usize) -> Option<super::RangeListing> {
        (column == self.own()).then_some(super::RangeListing::Rows)
    }
    fn range_lookup(&self, column: usize, lower: Option<(i64, bool)>, upper: Option<(i64, bool)>) -> Option<rerail_blocks::vector::Vector<usize>> {
        let _kind = rerail_prof::work::doing(rerail_prof::work::VIEW);
        if column != self.own() {
            return None;
        }
        let lo = match lower {
            None => 0,
            Some((v, inclusive)) => v.saturating_add(i64::from(!inclusive)),
        };
        let hi = match upper {
            None => i64::MAX,
            Some((v, inclusive)) => v.saturating_sub(i64::from(!inclusive)),
        };
        Some(if lo > hi { rerail_blocks::vector::Vector::new() } else { self.batch.between(self.view, lo, hi) })
    }
    fn lookup_read(&self, column: usize, value: i64, columns: &[usize], each: &mut dyn FnMut(usize, &[i64])) -> bool {
        self.read_matches(column, value, columns, &mut super::ProbeCursor::default(), each)
    }
    fn lookup_read_at(&self, column: usize, value: i64, columns: &[usize], cursor: &mut super::ProbeCursor, each: &mut dyn FnMut(usize, &[i64])) -> bool {
        let _kind = rerail_prof::work::doing(rerail_prof::work::VIEW);
        let outer = each;
        let each: &mut dyn FnMut(usize, &[i64]) = &mut |r, v| { let _caller = _kind.paused(); outer(r, v) };
        self.read_matches(column, value, columns, cursor, each)
    }
    /// Decision 0706 E1: a batch of nodes by their own ids, each one's row's columns `reads` (`Source::read_own_batch`,
    /// the one read of rows by their own id: a batched walk's step, a fused row program's view tests, a walk's step
    /// that can't batch), as `read_matches` reads a probe by the own column (a node's one row): every id found first
    /// (its document, local id, tape node and row), then each read, through the document's directory row where the
    /// view is the kernels', else off the tape. The cursor is the caller's, kept from batch to batch: its hints, its
    /// node memo (the read's, `node_hint`, which also keeps the tape node a directory read selected) and its plan of
    /// the reads (`plan_for`, made on the first batch).
    fn read_own_batch(&self, column: usize, values: &[i64], reads: &[usize], out: &mut [i64], found: &mut [u8], cursor: &mut super::ProbeCursor) -> bool {
        let _kind = rerail_prof::work::doing(rerail_prof::work::VIEW);
        use read_op::*;
        // An operator's rows are its tokens' (several to a node).
        if column != self.own() || matches!(self.view, View::Spread | View::Op) {
            return false;
        }
        // A place's and a text's rows (a node's or a position's, one): each read as a probe reads it
        // (`read_matches`), the batch's ids one after another with the caller's cursor.
        if matches!(self.view, View::Loc(_) | View::Text) {
            let k = reads.len();
            for (r, &v) in values.iter().enumerate() {
                let (o, f) = (&mut out[r * k..(r + 1) * k], &mut found[r]);
                *f = 0;
                if !self.read_matches(column, v, reads, cursor, &mut |_, got| {
                    o.copy_from_slice(got);
                    *f = 1;
                }) {
                    *f = 2;
                }
            }
            return true;
        }
        const B: usize = 256;
        let b = &*self.batch;
        let (firsts, kernel, view) = (b.firsts(self.view), self.kernel_view(), self.view);
        // The plan of the reads (at most 8 columns), else each column's op made here.
        let plan = self.plan_for(column, reads, cursor);
        let made: Vec<u8>;
        let (ops, needs): (&[u8], u8) = match &plan {
            Some(p) => (&p.ops[..usize::from(p.len)], p.needs),
            None => {
                made = reads.iter().map(|&r| Self::read_op(view, r).0).collect();
                (&made, reads.iter().fold(0, |n, &r| n | Self::read_op(view, r).1))
            }
        };
        let own = std::cell::Cell::new(super::NodeMemo::default());
        let shared = cursor.node.clone();
        let node: &std::cell::Cell<super::NodeMemo> = shared.as_deref().unwrap_or(&own);
        let k = reads.len();
        // Each value's place, written for the chunk's values before any is read: not zeroed (6 KB a call, for a
        // probe of a few values more than its reads).
        let mut at = [const { std::mem::MaybeUninit::<(usize, u32, u32, usize)>::uninit() }; B];
        for (c, vs) in values.chunks(B).enumerate() {
            // Every node of the chunk found, then every one's columns read.
            for (&v, f) in vs.iter().zip(at.iter_mut()) {
                f.write(b
                    .node_hint(v, &mut cursor.hint[0], &mut cursor.near[0], node)
                    .and_then(|(doc, local, x)| Some((doc, local, x, if x != NONE { b.row_of_node(view, doc, local, x) } else { b.row(view, doc, local) }?)))
                    .unwrap_or((usize::MAX, 0, 0, 0)));
            }
            // SAFETY: the loop above wrote the first `vs.len()` entries.
            let found_at = unsafe { std::slice::from_raw_parts(at.as_ptr().cast::<(usize, u32, u32, usize)>(), vs.len()) };
            for (j, (&v, &(doc, local, x, row))) in vs.iter().zip(found_at.iter()).enumerate() {
                let r = c * B + j;
                found[r] = u8::from(doc != usize::MAX);
                if doc == usize::MAX {
                    continue;
                }
                let o = &mut out[r * k..(r + 1) * k];
                if kernel
                    && let Some(d) = b.docs.read(doc, false)
                {
                    let i = row - firsts.at(doc);
                    let d = match view {
                        _ if x == NONE => d,
                        View::Field => d.knowing(local, x, i as u32),
                        _ => d.knowing(local, x, u32::MAX),
                    };
                    for (o, &rd) in o.iter_mut().zip(reads) {
                        *o = self.read_value(&d, i, rd);
                    }
                    // The tape node the read selected, kept in the memo, as a probe's match keeps it.
                    if x == NONE
                        && k > 0
                        && let s = d.selected()
                        && s.l == local
                    {
                        let m = node.get();
                        if m.id == v && m.doc as usize == doc && m.local == local {
                            node.set(super::NodeMemo { x: s.x, ..m });
                        }
                    }
                    continue;
                }
                let p = &b.docs[doc];
                let x = if x != NONE || needs & NEED_X == 0 { x } else { b.tape_node(doc, local, v, node) };
                let up = if needs & NEED_UP != 0 { Self::parent_id_of(p, local, x) } else { 0 };
                for (o, &op) in o.iter_mut().zip(ops) {
                    *o = Self::op_value(b, p, local, x, v, up, Known::default(), op);
                }
            }
        }
        true
    }
    /// A node's row by its id, tested (`kind(n, k)`, `node(n, _, k)` bound): its tape node found once, each tested
    /// column read off the tape and compared as read, the first other value ending it. A view with a row for every
    /// node alone: no row is found, no values handed on.
    fn test_at(&self, column: usize, value: i64, columns: &[usize], want: &[i64], cursor: &mut super::ProbeCursor) -> Option<bool> {
        let _kind = rerail_prof::work::doing(rerail_prof::work::VIEW);
        use read_op::*;
        if column != self.own() || !matches!(self.view, View::Node | View::Line | View::Tape | View::Core | View::Depth | View::Order | View::Unit | View::End) {
            return None;
        }
        let plan = self.plan_for(column, columns, cursor)?;
        let b = &*self.batch;
        // Each hint is checked against this document's tables: another document's gives the same answer.
        let Some((doc, local)) = b.node_nearer(value, &mut cursor.hint[0], &mut cursor.near[0]) else { return Some(false) };
        let p = &b.docs[doc];
        // Ids that are tape positions carry their tape node: no select of the local id.
        let x = if plan.needs & NEED_X == 0 {
            NONE
        } else if p.tape_ids() {
            p.position_of(value)
        } else {
            p.node_near(local, &mut cursor.near[1])
        };
        let up = if plan.needs & NEED_UP != 0 { Self::parent_id_of(p, local, x) } else { 0 };
        Some(plan.ops[..usize::from(plan.len)].iter().zip(want).all(|(&op, &w)| Self::op_value(b, p, local, x, value, up, Known::default(), op) == w))
    }
    fn lookup(&self, column: usize, values: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> {
        // A field's rows from the batch's field index, where it was built ahead (decision 0706 E4).
        if matches!(self.view, View::Field) && column == 1 && let Some(f) = self.batch.fields.get() {
            let firsts = self.batch.firsts(View::Field);
            let mut rows: rerail_blocks::vector::Vector<usize> = values.iter().flat_map(|&v| f.of(v).iter().map(|e| firsts.at(e[0] as usize) + e[1] as usize)).collect();
            if values.len() > 1 {
                rows.sort_unstable();
                rows.dedup();
            }
            return Some(rows);
        }
        self.lookup_docs(column, values, None)
    }
    fn looks_up_columns(&self) -> bool {
        matches!(self.view, View::Loc(Place::Docof | Place::TokenDocof))
    }
    /// `docof(n, d)` with both bound (a join's membership step): a node's id names its document (its cell's,
    /// `Batch::cell_at`), so a node of another document than `d` has no row and none is made. Probed by `n` alone and checked for
    /// `d`, it made `n`'s document, 295 of the data layer's 518 at an edit's derive of one stratum (t43 step 21).
    fn lookup_columns(&self, columns: &[usize], values: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> {
        if !self.looks_up_columns() || values.len() != 2 {
            return None;
        }
        let (n, d) = match columns {
            [0, 1] => (values[0], values[1]),
            [1, 0] => (values[1], values[0]),
            _ => return None,
        };
        // The node's document is its cell's (decision 0724 §9: a based cell's page, a keyed one's key), never its high
        // word: a based cell's is 0, and every probe found no row.
        let docs = &self.batch.docs;
        match self.batch.cell_at(n, &mut 0) {
            Some((i, _)) if i64::from(docs.file(i)) == d => {}
            _ => return Some(rerail_blocks::vector::Vector::new()),
        }
        Some(self.lookup(0, &[n])?.into_iter().filter(|&r| self.value(r, 1) == d).collect())
    }
    fn build_value_index(&self, column: usize) -> Option<usize> {
        if !matches!(self.view, View::Field) || column != 1 {
            return None;
        }
        let mut built = None;
        self.batch.fields.get_or_init(|| {
            let rows = FieldRows::new(&self.batch);
            built = Some(rows.len());
            rows
        });
        built
    }
    fn build_value_bits(&self, node: usize, column: usize, value: i64) -> Option<usize> {
        if !matches!(self.view, View::Node) || node != self.own() || column != 2 {
            return None;
        }
        let b = &*self.batch;
        if b.kind_bits.lock().unwrap().iter().any(|&(k, _)| k == value) {
            return None;
        }
        // Each node of the kind, its document and local id (`kind_matches`).
        let nodes: Vec<(usize, u32)> = b.kind_matches(value).collect();
        // Bounded by a bitmap of every node of the batch, and a word a group past it.
        let all: usize = (0..b.docs.len()).map(|d| b.docs[d].len() as usize).sum();
        let (at, _, _) = rerail_blocks::relation::node_bits_chunk(&b.block, nodes.len() as u32, |r| {
            let (d, l) = nodes[r as usize];
            b.docs[d].global(l)
        }, false, all / 64 + nodes.len() / 2 + 1024)?;
        let mut kb = b.kind_bits.lock().unwrap();
        if kb.iter().any(|&(k, _)| k == value) {
            return None;
        }
        kb.push((value, at));
        b.bits_gen.fetch_add(1, std::sync::atomic::Ordering::Release);
        Some(nodes.len())
    }
    fn value_bits(&self, node: usize, column: usize, value: i64) -> Option<crate::code_rule_dsl::facts::vtab::ValueBits> {
        if !matches!(self.view, View::Node) || node != self.own() || column != 2 {
            return None;
        }
        let b = &*self.batch;
        let at = b.kind_bits.lock().unwrap().iter().find(|&&(k, _)| k == value)?.1;
        Some(crate::code_rule_dsl::facts::vtab::ValueBits { bits: b.block.ptr::<u8>(at).cast_const(), others: Arc::from([]), other_cells: Arc::from([]) })
    }
    fn value_bits_gen(&self) -> u32 {
        if matches!(self.view, View::Node) { self.batch.bits_gen.load(std::sync::atomic::Ordering::Acquire) } else { 0 }
    }
    /// A kind's nodes read in their list (`Batch::by_kind`), not one run each; the other lookups' runs (a document's
    /// rows are one) listed.
    fn lookup_seq(&self, column: usize, value: i64) -> Option<crate::code_rule_dsl::facts::vtab::Seq<'_>> {
        use crate::code_rule_dsl::facts::vtab::Seq;
        let b = &*self.batch;
        if matches!(self.view, View::Node) && column == 2 {
            let rows = b.by_kind(value);
            return Some(Seq::new(rows.len(), move |i| rows[i] as usize));
        }
        let (mut runs, mut memo) = (Vec::new(), crate::code_rule_dsl::facts::vtab::NO_MEMO);
        self.lookup_runs(column, value, None, &mut memo, &mut |r| runs.push(r)).then(|| Seq::runs(runs))
    }
    fn keys_rows(&self, column: usize) -> bool {
        column == self.own()
    }
    /// A child by its parent and place (a parent's place is one child); a field's child by its parent and a field no
    /// node of its dialect's grammar holds twice (`language::field_repeats`: by the shape), else one no parent of the
    /// batch holds twice (`FieldRows::single`, the index built if it was not: by its rows).
    fn names_one_row(&self, keyed: &[(usize, Option<i64>)]) -> crate::code_rule_dsl::facts::vtab::OneRow {
        use crate::code_rule_dsl::facts::vtab::OneRow;
        let has = |c: usize| keyed.iter().any(|&(k, _)| k == c);
        let field = keyed.iter().find_map(|&(k, v)| (k == 1).then_some(v).flatten());
        match self.view {
            View::Child if has(0) && has(2) => OneRow::Shape,
            View::Field if has(0) && field.is_some_and(single_by_grammar) => OneRow::Shape,
            View::Field if has(0) && field.is_some_and(|f| self.batch.fields.get_or_init(|| FieldRows::new(&self.batch)).single(f)) => OneRow::Rows,
            _ => OneRow::No,
        }
    }
    fn keys_documents(&self, column: usize) -> bool {
        matches!((self.view, column), (View::Node | View::Core, 0) | (View::Loc(Place::Docof | Place::TokenDocof), 1))
    }
    /// A column of a known kind other than a node's (a kind, a position, an atom, a key) holds no node id.
    fn keys_nodes(&self, column: usize) -> bool {
        matches!(self.col_kind(column), Some(made::ColKind::Node) | None)
    }
    /// A place's `docof` is its file's (a program's host's); every other view's columns are its documents' own.
    fn rows_of_own_documents(&self) -> bool {
        !matches!(self.view, View::Loc(_))
    }
    /// `lookup_docs`' own column, for one value.
    fn key_row(&self, column: usize, value: i64) -> Option<usize> {
        // The directory's searches' memo, this read's (decision 0353 step 3 on the CPU).
        let mut memo = crate::code_rule_dsl::facts::vtab::NO_MEMO;
        debug_assert_eq!(column, self.own());
        let b = &*self.batch;
        let found = if matches!(self.view, View::Loc(_) | View::Text) { b.loc(value, &mut memo) } else { b.node(value, &mut memo) };
        found.and_then(|(doc, local)| b.row(self.view, doc, local))
    }
    /// A field's children by parent and field (`field($a, #f, $t)`, `$a` bound): each child's field read off the
    /// tape as the children are walked, not its row's values found again. By child and field (`field(_, #f, $n)`,
    /// `$n` bound: whether `$n` is its parent's `#f`), the child's own field read off the tape: its one row or
    /// none. Found by child and filtered, `nameref`'s `!field(_, #f65541, $n)` took 300 ns a probe, 25 M probes of a
    /// cold PostHog run.
    fn lookup_eq(&self, column: usize, value: i64, eqs: &[(usize, i64)]) -> Option<rerail_blocks::vector::Vector<usize>> {
        // The directory's searches' memo, this read's (decision 0353 step 3 on the CPU).
        let mut memo = crate::code_rule_dsl::facts::vtab::NO_MEMO;
        let mut rows = rerail_blocks::vector::Vector::new();
        self.eq_rows(column, value, eqs, &mut memo, &mut |r| rows.push(r)).then_some(rows)
    }
    /// `lookup_eq` of each value apart, the directory's searches' memo the batch's (its values' documents in order).
    fn lookup_eq_each(&self, column: usize, values: &[i64], eqs: &[(usize, i64)], each: &mut dyn FnMut(usize, usize)) -> bool {
        let mut memo = crate::code_rule_dsl::facts::vtab::NO_MEMO;
        values.iter().enumerate().all(|(i, &v)| self.eq_rows(column, v, eqs, &mut memo, &mut |r| each(i, r)))
    }
    /// `lookup_each` of each value apart (`lookup`'s rows of one value: the field index's, else its runs), the
    /// directory's searches' memo the batch's.
    fn lookup_each_of(&self, column: usize, values: &[i64], each: &mut dyn FnMut(usize, usize)) -> bool {
        if matches!(self.view, View::Field) && column == 1 && let Some(f) = self.batch.fields.get() {
            let firsts = self.batch.firsts(View::Field);
            for (i, &v) in values.iter().enumerate() {
                for e in f.of(v).iter() {
                    each(i, firsts.at(e[0] as usize) + e[1] as usize);
                }
            }
            return true;
        }
        let mut memo = crate::code_rule_dsl::facts::vtab::NO_MEMO;
        values.iter().enumerate().all(|(i, &v)| self.lookup_runs(column, v, None, &mut memo, &mut |r| r.for_each(|x| each(i, x))))
    }
    /// `lookup_in` of each value apart: the document found once, the directory's searches' memo the batch's.
    fn lookup_in_each(&self, column: usize, values: &[i64], doc: i64, each: &mut dyn FnMut(usize, usize)) -> bool {
        if !self.kept_to_doc(column) {
            return false;
        }
        let mut memo = crate::code_rule_dsl::facts::vtab::NO_MEMO;
        let Some(doc) = self.batch.doc(doc, &mut memo) else { return true };
        values.iter().enumerate().all(|(i, &v)| self.lookup_runs(column, v, Some(doc), &mut memo, &mut |r| r.for_each(|x| each(i, x))))
    }
    fn doc_column(&self) -> Option<usize> {
        matches!(self.view, View::Node | View::Core).then_some(0)
    }
    fn kept_to_doc(&self, column: usize) -> bool {
        matches!((self.view, column), (View::Node, 2) | (View::Core, 1))
    }
    fn lookup_in(&self, column: usize, values: &[i64], doc: i64) -> Option<rerail_blocks::vector::Vector<usize>> {
        // The directory's searches' memo, this read's (decision 0353 step 3 on the CPU).
        let mut memo = crate::code_rule_dsl::facts::vtab::NO_MEMO;
        if !self.kept_to_doc(column) {
            return None;
        }
        // A document not in the batch has no rows.
        Some(match self.batch.doc(doc, &mut memo) {
            Some(doc) => self.lookup_docs(column, values, Some(doc))?,
            None => rerail_blocks::vector::Vector::new(),
        })
    }
    fn value(&self, row: usize, column: usize) -> i64 {
        self.row_value(row, column, &mut { super::NO_MEMO })
    }
    /// Document by document, with no search for each row's document. (A merge had left this in `impl Viewed`,
    /// where the trait's per-row scan, a document search for each row, shadowed it.)
    fn filter_eq(&self, eqs: &[(usize, i64)]) -> Vector<u32> {
        let offsets = self.batch.firsts(self.view);
        let mut out = rerail_blocks::vector::Vector::new();
        let cols: Vec<usize> = eqs.iter().map(|&(c, _)| c).collect();
        for doc in 0..self.batch.docs.len() {
            let base = offsets.at(doc);
            self.each_row(doc, offsets.at(doc + 1) - base, &cols, |i, value| {
                if eqs.iter().zip(value).all(|(&(_, v), &got)| got == v) {
                    out.push((base + i) as u32);
                }
            });
        }
        out
    }
    fn for_rows(&self, columns: &[usize], each: &mut dyn FnMut(usize, &[i64])) {
        let offsets = self.batch.firsts(self.view);
        for doc in 0..self.batch.docs.len() {
            let base = offsets.at(doc);
            self.each_row(doc, offsets.at(doc + 1) - base, columns, |i, value| each(base + i, value));
        }
    }
    fn for_rows_in(&self, range: std::ops::Range<usize>, columns: &[usize], each: &mut dyn FnMut(usize, &[i64]) -> bool) {
        let offsets = self.batch.firsts(self.view);
        let mut go = true;
        // The documents the range holds: from the one holding its first row.
        let first = if range.start >= offsets.total() { offsets.len() } else { offsets.doc_of(range.start, rerail_clif::view_reads::NO_DOC) };
        for doc in first..self.batch.docs.len() {
            let base = offsets.at(doc);
            if !go || base >= range.end {
                break;
            }
            self.each_row(doc, offsets.at(doc + 1) - base, columns, |i, value| {
                if !go || !range.contains(&(base + i)) {
                    return;
                }
                go = each(base + i, value);
            });
        }
    }
    fn for_rows_keyed(&self, column: usize, keys: &rustc_hash::FxHashSet<i64>, columns: &[usize], each: &mut dyn FnMut(usize, &[i64]) -> bool) -> bool {
        // A row's own column (a node's or a location's id) names its document in its high half: only those documents
        // are walked.
        if column != self.own() {
            return false;
        }
        // Each key's row found by its node (`key_row`), then read in row order. A walk of every row of each document
        // a key named read every node of almost every document for a semi-join's held nodes (8.6 M of PostHog's 41
        // M). A node's id is not in its row's order (a granule's), so the rows found are sorted. A token's row is not
        // found by its node (`row`): its documents' rows are walked.
        if !matches!(self.view, View::Op) {
            let mut sorted: Vec<i64> = keys.iter().copied().collect();
            sorted.sort_unstable();
            let b = &*self.batch;
            let mut memo = crate::code_rule_dsl::facts::vtab::NO_MEMO;
            let mut rows: Vec<usize> = sorted
                .into_iter()
                .filter_map(|k| {
                    let found = if matches!(self.view, View::Loc(_) | View::Text) { b.loc(k, &mut memo) } else { b.node(k, &mut memo) };
                    found.and_then(|(doc, local)| b.row(self.view, doc, local))
                })
                .collect();
            rows.sort_unstable();
            let mut row = vec![0i64; columns.len()];
            for r in rows {
                self.row_at(r, columns, &mut row);
                if !each(r, &row) {
                    break;
                }
            }
            return true;
        }
        // Each key's document: a based cell's by its page (`Cells::document`), a keyed id's its key.
        let docs: rustc_hash::FxHashSet<i64> = keys.iter().filter_map(|&k| crate::code_rule_dsl::facts::vtab::Cells::document(&*self.batch, k)).collect();
        let offsets = self.batch.firsts(self.view);
        // The columns read, then the key's.
        let read: Vec<usize> = columns.iter().copied().chain([column]).collect();
        let mut go = true;
        for doc in 0..self.batch.docs.len() {
            if !go {
                break;
            }
            if !docs.contains(&i64::from(self.batch.docs.key(doc))) {
                continue;
            }
            let base = offsets.at(doc);
            self.each_row(doc, offsets.at(doc + 1) - base, &read, |i, value| {
                if !go || !keys.contains(&value[columns.len()]) {
                    return;
                }
                go = each(base + i, &value[..columns.len()]);
            });
        }
        true
    }
    /// A column that is a row's id, or its document (`node` and `core`'s first): every row of a document has its key.
    fn documents_of(&self, column: usize, each: &mut dyn FnMut(usize, i64)) {
        // A view is its file's (decision 0652): a column of its row's own node, or of another node (a parent, a child,
        // a field's), is its row's document's.
        let kind = self.col_kind(column);
        let own = match self.view {
            View::Loc(_) => column == 0,
            View::Node | View::Core if column == 0 => true,
            _ => self.reads_id(column) || kind == Some(made::ColKind::Node),
        };
        if !own {
            // A node or -1 for none (a sibling before, an end point, a tape node's parent): a node's document by its
            // cell's page (decision 0724 §9). Any other value its own "document" below `1 << 32` (`memo::document_of`).
            let nodes = kind == Some(made::ColKind::NodeOrNone) || (matches!(self.view, View::Tape) && Self::columns(self.view).get(column) == Some(&"par"));
            let mut memo = 0;
            return self.for_rows(&[column], &mut |r, row| {
                let v = row[0];
                let d = if nodes && v >= 0 { self.batch.cell_at(v, &mut memo).map(|(doc, _)| i64::from(self.batch.docs.key(doc))) } else { None };
                each(r, d.unwrap_or_else(|| rerail_blocks::located::document_of(v)));
            });
        }
        let offsets = self.batch.firsts(self.view);
        let node = matches!(self.view, View::Node) && column == 0;
        for doc in 0..self.batch.docs.len() {
            // A projection's file (`Projected::file`), from its input: no document is made for it.
            let key = self.batch.docs.key(doc);
            let d = if node { Guest::file_key(self.batch.docs.guest(doc), key) } else { key };
            for r in offsets.at(doc)..offsets.at(doc + 1) {
                each(r, i64::from(d));
            }
        }
    }
    /// The row's node selected once (`Projected::node`), however many columns read it.
    fn row_at(&self, row: usize, columns: &[usize], out: &mut [i64]) {
        let _kind = rerail_prof::work::doing(rerail_prof::work::VIEW);
        self.row_at_memo(row, columns, out, &mut { super::NO_MEMO });
    }
    fn value_memo(&self, row: usize, column: usize, memo: &mut u32) -> i64 {
        self.row_value(row, column, memo)
    }
    /// The row read through its document's directory row (`view_reads::Doc`, decision 0353 step 3 on the CPU), its
    /// document found by the memo; read off the projection where the row has no tape read (`Docs::reads`, counted).
    fn row_at_memo(&self, row: usize, columns: &[usize], out: &mut [i64], memo: &mut u32) {
        let (doc, i) = self.batch.locate_doc(self.view, row, memo);
        if self.kernel_view()
            && let Some(d) = self.batch.docs.read(doc, matches!(self.view, View::Loc(_)))
        {
            self.read_row(&d, i, columns, out);
            return;
        }
        let (p, i) = (&self.batch.docs[doc], i);
        if matches!(self.view, View::Loc(_)) {
            for (o, &c) in out.iter_mut().zip(columns) {
                *o = self.value_at(p, i, c);
            }
            return;
        }
        // The slots' ops and the inputs they need, decided once for the row (`read_op`), the inputs computed once
        // and the slots filled from them (`op_value`): no cell or closure a column.
        use read_op::*;
        let (local, x) = self.local_of_row(p, i);
        let mut ops = [0u8; 16];
        let mut needs = 0u8;
        for (k, &c) in columns.iter().enumerate().take(16) {
            let (op, need) = Self::read_op(self.view, c);
            ops[k] = op;
            needs |= need;
        }
        if columns.len() > 16 {
            for (o, &c) in out.iter_mut().zip(columns) {
                *o = self.value_at(p, i, c);
            }
            return;
        }
        let x = if x == NONE && needs & (NEED_X | NEED_UP) != 0 { p.node(local) } else { x };
        let n = if needs & NEED_ID != 0 { p.global(local) } else { 0 };
        let up = if needs & NEED_UP != 0 { Self::parent_id_of(p, local, x) } else { 0 };
        let b = &*self.batch;
        for (o, &op) in out.iter_mut().zip(&ops[..columns.len()]) {
            *o = Self::op_value(b, p, local, x, n, up, Known::default(), op);
        }
    }
}
impl Viewed {
    /// The rows whose `column` is one of `values`, in document `only` (by index) where the column spans the
    /// documents (a kind, a tape node), else in every document.
    fn lookup_docs(&self, column: usize, values: &[i64], only: Option<usize>) -> Option<rerail_blocks::vector::Vector<usize>> {
        // The directory's searches' memo, this read's (decision 0353 step 3 on the CPU).
        let mut memo = crate::code_rule_dsl::facts::vtab::NO_MEMO;
        let mut rows = rerail_blocks::vector::Vector::new();
        for &v in values {
            if !self.lookup_runs(column, v, only, &mut memo, &mut |r| rows.extend(r)) {
                return None;
            }
        }
        Some(rows)
    }
    /// What column `column` of this view reads of a match, as a plan's op, and the inputs it needs (`read_matches`):
    /// `value_of`'s columns, decided once a step.
    fn read_op(view: View, column: usize) -> (u8, u8) {
        use read_op::*;
        match (view, column) {
            (View::Node, 0) => (FILE, 0),
            (View::Core, 0) => (KEY, 0),
            (View::Core, 1) => (TAPE, NEED_X),
            (View::Node, 2) => (KIND, NEED_X),
            (View::Node, 3) => (START, NEED_X),
            (View::Node, 4) => (END, NEED_X),
            (View::Line, 1) => (LINE, NEED_X),
            (View::Child | View::Field, 0) | (View::Tape, 1) => (UP, NEED_X | NEED_UP),
            (View::Child, 2) => (IDX, 0),
            (View::Field, 1) => (FIELD, NEED_X),
            (View::Tape, 2) => (SIZE, 0),
            (View::Tape, 3) | (View::Depth, 1) => (DEPTH, 0),
            (View::Order, 1) => (ORDER, 0),
            (View::Sibling, 0) => (PREV, 0),
            (View::Unit, 1) => (UNIT, 0),
            (View::Op, 1) => (OP, NEED_X),
            (View::Text, 1) => (TEXT, 0),
            (View::End, 1) => (ENDP, 0),
            _ => (ID, NEED_ID),
        }
    }

    /// Slot op `op` (`read_op`) of the match at `local` of `p`: its tape node `x`, own id `n` and parent's id `up` as
    /// the plan's needs had them computed, and its place, depth and the sibling before where the walk or the probe
    /// knows them (`known`).
    #[inline]
    #[allow(clippy::too_many_arguments)]
    fn op_value(b: &Batch, p: &Projected, local: u32, x: u32, n: i64, up: i64, known: Known, op: u8) -> i64 {
        use read_op::*;
        match op {
            FILE => i64::from(p.file()),
            KEY => i64::from(p.key()),
            TAPE => i64::from(x),
            KIND => b.dialects[p.tag()].kind(p.f(), x),
            START => i64::from(p.f().start(x)),
            END => i64::from(p.f().end(x)),
            LINE => i64::from(p.f().start_line(x)),
            UP => up,
            IDX => i64::from(known.idx.unwrap_or_else(|| p.idx(local as usize))),
            FIELD => i64::from(field_atom(p.tag(), p.f().field(x))),
            SIZE => i64::from(p.size(local as usize)),
            DEPTH => i64::from(known.depth.unwrap_or_else(|| p.depth(local as usize))),
            ORDER => rerail_blocks::located::Located::new(p.key(), p.order(local)).0,
            PREV => known.prev.unwrap_or_else(|| Self::prev_id(p, local)),
            UNIT => Self::unit_id(b, p, local),
            OP => b.op_atom(p, x),
            TEXT => p.text_atom(&*b.atoms, local, x),
            ENDP => Self::end_id(p, local),
            _ => n,
        }
    }

    /// `lookup_eq`'s rows of `value` given to `each`, `memo` the directory's searches' (the read's); false where it has
    /// no such lookup: a field's children by its parent (`column` 0) or its own node (2), its field `eqs`' one.
    fn eq_rows(&self, column: usize, value: i64, eqs: &[(usize, i64)], memo: &mut u32, each: &mut dyn FnMut(usize)) -> bool {
        let &[(1, f)] = eqs else { return false };
        if !matches!(self.view, View::Field) {
            return false;
        }
        let b = &*self.batch;
        if column == 2 {
            let Some((doc, local)) = b.node(value, memo) else { return true };
            let p = &b.docs[doc];
            let x = p.node(local);
            if i64::from(field_atom(p.tag(), p.f().field(x))) == f {
                b.row_of_node(View::Field, doc, local, x).into_iter().for_each(&mut *each);
            }
            return true;
        }
        if column != 0 {
            return false;
        }
        if let Some((doc, local)) = b.node(value, memo) {
            let p = &b.docs[doc];
            p.each_child_node(local, |c, x| {
                if i64::from(field_atom(p.tag(), p.f().field(x))) == f {
                    b.row_of_node(View::Field, doc, c, x).into_iter().for_each(&mut *each);
                }
            });
        }
        true
    }

    /// `lookup_docs`' rows for one value, given to `each` as runs of rows, in their order; `false` where it has no
    /// such lookup. A document's rows (a file's nodes, its places, its programs') are one run each: counted or drawn
    /// from with none listed (`Source::lookup_seq`). `memo`: the directory's searches' memo, the read's.
    fn lookup_runs(&self, column: usize, v: i64, only: Option<usize>, memo: &mut u32, each: &mut dyn FnMut(std::ops::Range<usize>)) -> bool {
        let b = &*self.batch;
        // A lookup kept to a file keeps to its programs too (decision 0431 §4).
        let kept = |doc: &usize| only.is_none_or(|o| o == *doc || b.file(*doc) == b.docs.key(o));
        let mut one = |r: Option<usize>| if let Some(r) = r { each(r..r + 1) };
        if column == self.own() {
            let found = if matches!(self.view, View::Loc(_) | View::Text) { b.loc(v, memo) } else { b.node(v, memo) };
            one(found.and_then(|(doc, local)| b.row(self.view, doc, local)));
        } else if Some(column) == self.parent() {
            if v == -1 && matches!(self.view, View::Tape) {
                (0..b.docs.len()).filter(|&doc| b.docs[doc].len() > 0).for_each(|doc| one(Some(b.nodes().at(doc))));
            } else if let Some((doc, local)) = b.node(v, memo) {
                b.docs[doc].each_child(local, |c| one(b.row(self.view, doc, c)));
            }
        } else if matches!(self.view, View::Order) && column == 1 {
            // An order key: its document, and the node with that key (`Projected::local_of_order`).
            let key = (v & 0xffff_ffff) as u32;
            one(b.doc(rerail_blocks::located::Located::key_wide(v), memo).filter(|_| v >= 0).and_then(|doc| b.docs[doc].local_of_order(key).and_then(|local| b.row(self.view, doc, local))));
        } else if matches!(self.view, View::Text) && column == 1 {
            // The nodes and positions with text `v`, in the documents whose index can hold it.
            let firsts = b.firsts(View::Text);
            b.text_matches(v, |doc, local, x| one(b.docs[doc].text_row_of(local, x).map(|r| firsts.at(doc) + r as usize)));
        } else if matches!(self.view, View::End) && column == 1 {
            // An end point's node: its place among the end points.
            if let Some((doc, l)) = b.loc(v, memo) {
                let p = &b.docs[doc];
                let from = p.extra.as_ref().map_or(u32::MAX, |x| p.len() + x.ends_from());
                if l >= from && l - from < p.len() {
                    one(b.row(self.view, doc, l - from));
                }
            }
        } else if matches!(self.view, View::Op) && column == 0 {
            // A node's anonymous children.
            if let Some((doc, local)) = b.node(v, memo) {
                let p = &b.docs[doc];
                p.f().each_child(p.node(local), |x| one(b.row_of_node(self.view, doc, local, x)));
            }
        } else if matches!(self.view, View::Unit) && column == 1 {
            // A unit's nodes, walked on the tape (`Projected::each_of_unit`); the root's are those no unit holds.
            // Unit -1 is the roots' (the root has none): each document's root.
            if v == -1 {
                (0..b.docs.len()).filter(|&doc| b.docs[doc].len() > 0).for_each(|doc| one(b.row(self.view, doc, 0)));
            } else if let Some((doc, local)) = b.node(v, memo) {
                let p = &b.docs[doc];
                p.each_of_unit(&b.dialects[p.tag()], local, |l| one(b.row(self.view, doc, l)));
            }
        } else if matches!(self.view, View::Sibling) && column == 0 {
            // The row of `a`'s next sibling: a hop along the tape's siblings.
            one(b.node(v, memo).and_then(|(doc, local)| b.docs[doc].next_sibling(local).and_then(|s| b.row(self.view, doc, s))));
        } else if matches!(self.view, View::Core) && column == 0 {
            each(b.doc(v, memo).map_or(0..0, |doc| b.nodes().at(doc)..b.nodes().at(doc + 1)));
        } else if matches!(self.view, View::Node) && column == 0 {
            // A file's rows, then its programs' (decision 0431 §4).
            let Ok(file) = u32::try_from(v) else { return true };
            for doc in b.doc(v, memo).into_iter().chain(b.programs_of(file)) {
                each(b.nodes().at(doc)..b.nodes().at(doc + 1));
            }
        } else if matches!(self.view, View::Loc(Place::Docof | Place::TokenDocof)) && column == 1 {
            // A file's places, then its programs' (decision 0431 §4): at their documents' offsets, none made, where
            // an index of the view's every row made every document.
            let Ok(file) = u32::try_from(v) else { return true };
            let offsets = b.firsts(self.view);
            for doc in b.doc(v, memo).into_iter().chain(b.programs_of(file)) {
                each(offsets.range(doc));
            }
        } else if matches!(self.view, View::Core) && column == 1 {
            // A tape node of each document that has it as a node; the statement filters `d`.
            let Ok(t) = u32::try_from(v) else { return true };
            for (doc, p) in b.docs.iter().enumerate().filter(|(doc, _)| kept(doc)) {
                if let Some(local) = p.ranks().local(Item::Node, t) {
                    one(Some(b.nodes().at(doc) + local as usize));
                }
            }
        } else if matches!(self.view, View::Node) && column == 2 {
            if only.is_none() {
                b.by_kind(v).iter().for_each(|&r| one(Some(r as usize)));
            } else {
                b.kind_matches(v).filter(|(doc, _)| kept(doc)).for_each(|(doc, local)| one(Some(b.nodes().at(doc) + local as usize)));
            }
        } else if matches!(self.view, View::Field) && column == 1 && let Some(rows) = b.by_field(v) {
            // A field's rows by the field alone, from the batch's index of them where it was built ahead (decision 0706
            // E4); else the general lookup (`false`).
            let firsts = b.firsts(View::Field);
            rows.iter().filter(|e| kept(&(e[0] as usize))).for_each(|e| one(Some(firsts.at(e[0] as usize) + e[1] as usize)));
        } else {
            return false;
        }
        true
    }
    /// `Source::lookup_read`: `lookup_docs`'s matches for one value, each row's `columns` read from what found it.
    /// A lookup by a node's id knows the row's id; by its parent, the parent's id and each child's tape node; by a
    /// kind or a tape node, the tape node: no select, granule search or parent search a row for those. Views whose
    /// rows are not one a node (`field`, `loc`), and the other lookups, read none (`false`).
    ///
    /// The step's cursor (`Source::lookup_read_at`) holds where the probe before ended (`[document, granule]`, so a
    /// probe in key order finds its document and its matches' granule without a search) and the plan of the reads
    /// (`read_op`, made on the step's first probe): a match computes only the inputs the plan needs, the ones the
    /// probe did not bring, then fills each slot from its op.
    /// The cursor's plan of a match's reads for key `column` and output `columns`, made on the step's first probe.
    fn plan_for(&self, column: usize, columns: &[usize], cursor: &mut super::ProbeCursor) -> Option<super::ReadPlan> {
        if !cursor.plan.is_for(column, columns) {
            let mut plan = super::ReadPlan::new(column, columns)?;
            for (k, &c) in columns.iter().enumerate() {
                let (op, needs) = Self::read_op(self.view, c);
                plan.ops[k] = op;
                plan.needs |= needs;
            }
            cursor.plan = plan;
        }
        Some(cursor.plan)
    }
    fn read_matches(&self, column: usize, value: i64, columns: &[usize], cursor: &mut super::ProbeCursor, each: &mut dyn FnMut(usize, &[i64])) -> bool {
        let _kind = rerail_prof::work::doing(rerail_prof::work::VIEW);
        let outer = each;
        let each: &mut dyn FnMut(usize, &[i64]) = &mut |r, v| { let _caller = _kind.paused(); outer(r, v) };
        use read_op::*;
        // A place's row by its node or position (`line`, `col`, `docof`, by `n`): its values read off its span, into
        // an array, no vector a probe. By another column (`docof` by file), refused.
        if let View::Loc(place) = self.view {
            let b = &*self.batch;
            if column != 0 || columns.len() > 8 {
                return false;
            }
            if let Some((doc, local)) = b.loc(value, &mut cursor.hint[0])
                && let Some(row) = b.row(self.view, doc, local)
            {
                let p = &b.docs[doc];
                let mut vals = [0i64; 8];
                for (o, &c) in vals.iter_mut().zip(columns) {
                    *o = match (c, place.base()) {
                        (0, _) => value,
                        (_, Place::Docof) => i64::from(p.file()),
                        _ => Self::loc_value(p, place, 0, p.span(local), c),
                    };
                }
                each(row, &vals[..columns.len()]);
            }
            return true;
        }
        // A text's row by its node or position (`n`), or the rows of a text (`s`, `Batch::text_matches`): each match's
        // id and atom where the probe knows them, the rest read.
        if matches!(self.view, View::Text) {
            let b = &*self.batch;
            if column > 1 || columns.len() > 8 {
                return false;
            }
            let firsts = b.firsts(View::Text);
            let mut vals = [0i64; 8];
            let mut emit = |doc: usize, local: u32, x: u32| {
                let p = &b.docs[doc];
                let Some(r) = p.text_row_of(local, x) else { return };
                for (o, &c) in vals.iter_mut().zip(columns) {
                    *o = match (c, column) {
                        (0, 0) | (1, 1) => value,
                        (0, _) => p.global(local),
                        _ => p.text_atom(&*b.atoms, local, x),
                    };
                }
                each(firsts.at(doc) + r as usize, &vals[..columns.len()]);
            };
            if column == 0 {
                if let Some((doc, local)) = b.loc(value, &mut cursor.hint[0]) {
                    emit(doc, local, NONE);
                }
            } else {
                b.text_matches(value, emit);
            }
            return true;
        }
        // A field's rows by the field alone (`field($p, #f, $c)`, neither node bound): the batch's index of them
        // (`Batch::by_field`, where it was built ahead: decision 0706 E4), each row's values its parent's id, the field
        // and the child's id (from the last one's granule, `global_near`, while the rows stay in a document), no row
        // found and read again. The general lookup took 978 ns a row out on idc (3.1 s), and a walk of every node for
        // the few in the field 572.
        if matches!(self.view, View::Field) && column == 1 && columns.len() <= 8 && columns.iter().all(|&c| c < 3) && let Some(rows) = self.batch.by_field(value) {
            let b = &*self.batch;
            let (firsts, mut vals) = (b.firsts(View::Field), [0i64; 8]);
            let (mut doc_at, mut near, mut up_near, mut last_up) = (u32::MAX, 0u32, 0u32, (NONE, -1i64));
            for &[doc, r, l, up] in rows {
                if doc != doc_at {
                    (doc_at, near, up_near, last_up) = (doc, 0, 0, (NONE, -1));
                }
                let p = &b.docs[doc as usize];
                let parent = match up {
                    NONE => -1,
                    q if q == last_up.0 => last_up.1,
                    q => {
                        last_up = (q, p.global_near(q, &mut up_near));
                        last_up.1
                    }
                };
                let child = p.global_near(l, &mut near);
                for (o, &c) in vals.iter_mut().zip(columns) {
                    *o = match c {
                        0 => parent,
                        1 => value,
                        _ => child,
                    };
                }
                each(firsts.at(doc as usize) + r as usize, &vals[..columns.len()]);
            }
            return true;
        }
        // A field's rows by parent and field (`field(p, #f, $c)`, `p` bound): the parent's run among the field's rows
        // by parent (`FieldRows::by_up`), found by stepping on from the last probe's run, each row's values its parent's
        // id, the field and the child's id (from the last one's granule). The parent's local id from the read's memo
        // (`node_hint`): a body probes `kind(p, k)` first.
        if matches!(self.view, View::Field)
            && Some(column) == self.parent()
            && let Some((1, f)) = cursor.also
            && columns.len() <= 8
            && columns.iter().all(|&c| c < 3)
        {
            if value == -1 {
                return false;
            }
            let b = &*self.batch;
            let own_node = std::cell::Cell::new(super::NodeMemo::default());
            let node: &std::cell::Cell<super::NodeMemo> = cursor.node.as_deref().unwrap_or(&own_node);
            let [doc_hint, granule] = &mut cursor.hint;
            let Some((doc, local, _)) = b.node_hint(value, doc_hint, &mut cursor.near[0], node) else { return true };
            let (rows, by_up, start) = b.by_field_parent(f);
            let key = |i: usize| {
                let e = &rows[(by_up[i] - start) as usize];
                (e[0], e[3])
            };
            let want = (doc as u32, local);
            let n = by_up.len();
            // The first entry at or past the parent: on from the last probe's run where that is this field's and before
            // it, else searched (the cursor's place is among all the fields' rows, so another field's is no place here).
            let at = cursor.at.wrapping_sub(start) as usize;
            let mut i = at.min(n);
            if at > n || (i > 0 && key(i - 1) >= want) {
                i = by_up.partition_point(|&k| {
                    let e = &rows[(k - start) as usize];
                    (e[0], e[3]) < want
                });
            } else {
                let mut step = 1;
                while i + step <= n && key(i + step - 1) < want {
                    i += step;
                    step *= 2;
                }
                let hi = (i + step).min(n);
                i += by_up[i..hi].partition_point(|&k| {
                    let e = &rows[(k - start) as usize];
                    (e[0], e[3]) < want
                });
            }
            let (p, first, mut vals) = (&b.docs[doc], b.firsts(View::Field).at(doc), [0i64; 8]);
            while i < n && key(i) == want {
                let e = &rows[(by_up[i] - start) as usize];
                let child = if columns.contains(&2) { p.global_near(e[2], granule) } else { 0 };
                for (o, &c) in vals.iter_mut().zip(columns) {
                    *o = match c {
                        0 => value,
                        1 => f,
                        _ => child,
                    };
                }
                each(first + e[1] as usize, &vals[..columns.len()]);
                i += 1;
            }
            cursor.at = start + i as u32;
            return true;
        }
        // A field's rows are its fielded nodes: a probe's match without a field has no row (`row_of_node`), and is
        // passed over.
        let Some(plan) = self.plan_for(column, columns, cursor) else { return false };
        let (len, view, b) = (usize::from(plan.len), self.view, &*self.batch);
        let cursor_also = cursor.also;
        // The read's node memo (`node_hint`), shared by the probe's own lookup and its matches' tape nodes; a lookup
        // alone, its own.
        let own_node = std::cell::Cell::new(super::NodeMemo::default());
        let node: &std::cell::Cell<super::NodeMemo> = cursor.node.as_deref().unwrap_or(&own_node);
        let [doc_hint, granule] = &mut cursor.hint;
        // Where the last probe's id was found (`ProbeCursor::near`): checked before use.
        let [slot_hint, group_hint] = &mut cursor.near;
        let mut vals = [0i64; 8];
        let (firsts, kernel) = (b.firsts(view), self.kernel_view());
        // The directory row read last (`Docs::read`): a probe's matches are mostly one document's.
        let mut open: Option<(usize, Option<rerail_tape_format::view_reads::Doc<'_>>)> = None;
        // A match: its document, local id, tape node (`NONE`: unknown), own id and parent's id where known, and its place
        // and depth where the probe knows them (a probe by parent: the hop's counter, one below the parent).
        let mut emit = |doc: usize, local: u32, x: u32, id: Option<i64>, up: Option<i64>, known: Known| {
            // The row by the tape node in hand (the hop's): no select for a view whose rows are an item's.
            let row = if x != NONE || matches!(view, View::Op) { b.row_of_node(view, doc, local, x) } else { b.row(view, doc, local) };
            let Some(row) = row else { return };
            // Read through the document's directory row (decision 0353 step 3 on the CPU), as a scan reads it; off the
            // plan where the view is the host's alone or the row has no tape read.
            if kernel {
                if open.as_ref().is_none_or(|o| o.0 != doc) {
                    open = Some((doc, b.docs.read(doc, false)));
                }
                if let Some((_, Some(d))) = &open {
                    let i = row - firsts.at(doc);
                    for ((o, &c), &op) in vals[..len].iter_mut().zip(columns).zip(&plan.ops) {
                        *o = self.read_known(d, i, InHand { local, x, id, up, known }, op, c);
                    }
                    // A match by its own id: the tape node its read selected, kept in the read's memo (`node_hint`),
                    // so the next probe of that id selects none.
                    if x == NONE
                        && let Some(n) = id
                        && let s = d.selected()
                        && s.l == local
                    {
                        let m = node.get();
                        if m.id == n && m.doc as usize == doc && m.local == local {
                            node.set(super::NodeMemo { x: s.x, ..m });
                        }
                    }
                    each(row, &vals[..len]);
                    return;
                }
            }
            let p = &b.docs[doc];
            // A match by its own id: its tape node through the read's memo (`Batch::tape_node`).
            let x = match id {
                _ if x != NONE || plan.needs & NEED_X == 0 => x,
                Some(n) => b.tape_node(doc, local, n, node),
                None => p.node(local),
            };
            let n = match id {
                Some(n) => n,
                None if plan.needs & NEED_ID != 0 => p.global_near(local, granule),
                None => 0,
            };
            let up = match up {
                Some(up) => up,
                None if plan.needs & NEED_UP != 0 => Self::parent_id_of(p, local, x),
                None => 0,
            };
            for (o, &op) in vals[..len].iter_mut().zip(&plan.ops) {
                *o = Self::op_value(b, p, local, x, n, up, known, op);
            }
            each(row, &vals[..len]);
        };
        if column == self.own() {
            if let Some((doc, local, x)) = b.node_hint(value, doc_hint, slot_hint, node) {
                emit(doc, local, x, Some(value), None, Known::default());
            }
        } else if Some(column) == self.parent() {
            if value == -1 {
                return false;
            }
            if let Some((doc, local)) = b.node_nearer(value, doc_hint, slot_hint) {
                // The children's place is the hop's counter and their depth the parent's and one, read once a probe
                // where the plan reads it. Narrowed to anchors, a node's place counts the nodes under left-out ones too
                // (`Projected::anchored`): there the place is read as before.
                let p = &b.docs[doc];
                let depth = if plan.ops[..len].contains(&DEPTH) { p.depth(local as usize) + 1 } else { 0 };
                let counted = !p.anchored;
                // A child probed by its place too (`child(p, c, i)`): that child alone, where the hop counts places.
                let at = match (view, cursor_also) {
                    (View::Child, Some((2, i))) if counted => u32::try_from(i).ok(),
                    _ => None,
                };
                // A field probed by its parent and field (`field(p, f, c)`): the children under that field alone.
                let field = match (view, cursor_also) {
                    (View::Field, Some((1, f))) => Some(f),
                    _ => None,
                };
                // By field, where no op reads a child's place: each child's field read off the tape first, and only
                // a match's local id found (a rank a child: most of a probe's walk).
                if let Some(f) = field
                    && at.is_none()
                    && !plan.ops[..len].contains(&IDX)
                {
                    let known = if counted { Known { idx: None, depth: Some(depth), prev: None } } else { Known::default() };
                    p.f().each_child_field(p.node_near(local, group_hint), |x, code| {
                        if i64::from(field_atom(p.tag(), code)) == f {
                            let c = p.local_of_node(x);
                            if c != NONE {
                                emit(doc, c, x, None, Some(value), known);
                            }
                        }
                    });
                    return true;
                }
                let mut i = 0;
                p.each_child_of_node(p.node_near(local, group_hint), |c, x| {
                    if at.is_some_and(|a| a != i) || field.is_some_and(|f| i64::from(field_atom(p.tag(), p.f().field(x))) != f) {
                        i += 1;
                        return;
                    }
                    emit(doc, c, x, None, Some(value), if counted { Known { idx: Some(i), depth: Some(depth), prev: None } } else { Known::default() });
                    i += 1;
                });
            }
        } else if matches!(self.view, View::Core) && column == 1 {
            let Ok(t) = u32::try_from(value) else { return true };
            for (doc, p) in b.docs.iter().enumerate() {
                if let Some(local) = p.ranks().local(Item::Node, t) {
                    emit(doc, local, t, None, None, Known::default());
                }
            }
        } else if matches!(self.view, View::Op) && column == 0 {
            // A node's anonymous children, each with its tape node; the node's id is the key.
            if let Some((doc, local)) = b.node_near(value, doc_hint) {
                let p = &b.docs[doc];
                let r = p.ranks();
                p.f().each_child(p.node(local), |x| {
                    if r.is(Item::Op, x) {
                        emit(doc, local, x, Some(value), None, Known::default());
                    }
                });
            }
        } else if matches!(self.view, View::Unit) && column == 1 {
            // A unit's nodes, walked on the tape: each match with its local id. Unit -1: each document's root.
            if value == -1 {
                for doc in (0..b.docs.len()).filter(|&doc| b.docs[doc].len() > 0) {
                    emit(doc, 0, NONE, None, None, Known::default());
                }
            } else if let Some((doc, local)) = b.node_near(value, doc_hint) {
                let p = &b.docs[doc];
                p.each_of_unit(&b.dialects[p.tag()], local, |l| emit(doc, l, NONE, None, None, Known::default()));
            }
        } else if matches!(self.view, View::Node) && column == 2 {
            // The batch's index by kind (`Batch::by_kind`): each match's document and local id; its tape node selected
            // where a column reads it.
            for (doc, local) in b.kind_matches(value) {
                emit(doc, local, NONE, None, None, Known::default());
            }
        } else {
            return false;
        }
        true
    }
    fn row_value(&self, row: usize, column: usize, memo: &mut u32) -> i64 {
        let (doc, i) = self.batch.locate_doc(self.view, row, memo);
        // A view the host reads alone (`kernel_view`) has no directory read: off the projection, as `each_row`'s.
        match self.kernel_view().then(|| self.batch.docs.read(doc, matches!(self.view, View::Loc(_)))).flatten() {
            Some(d) => self.read_value(&d, i, column),
            None => self.value_at(&self.batch.docs[doc], i, column),
        }
    }
    /// Row `i`'s `columns` through its document's directory row (`read_value`), its node selected once however many
    /// columns read it (`in_hand`).
    #[inline]
    fn read_row(&self, d: &rerail_tape_format::view_reads::Doc<'_>, i: usize, columns: &[usize], out: &mut [i64]) {
        if columns.len() < 2 {
            for (o, &c) in out.iter_mut().zip(columns) {
                *o = self.read_value(d, i, c);
            }
            return;
        }
        let m = self.in_hand(d, i);
        for (o, &c) in out.iter_mut().zip(columns) {
            *o = self.read_known(d, i, m, Self::read_op(self.view, c).0, c);
        }
    }
    /// Row `i`'s numbered node and its tape node, selected (`InHand`): what its columns' reads share. `NONE` for a
    /// view whose columns read no tape node.
    #[inline]
    fn in_hand(&self, d: &rerail_tape_format::view_reads::Doc<'_>, i: usize) -> InHand {
        let i = i as u32;
        let (local, x) = match self.view {
            View::Node | View::Line | View::Core | View::Tape | View::Depth => (i, d.tape_node(i)),
            View::Child => (i + 1, d.tape_node(i + 1)),
            View::Field => d.fielded(i),
            View::Sibling => d.after_sibling(i),
            _ => (i, NONE),
        };
        InHand { local, x, id: None, up: None, known: Known::default() }
    }
    /// `read_value` of a probe's match (`read_matches`), with what the probe has of it (`InHand`). Those in hand are
    /// not read again: no select of the row's tape node, no id, parent, place or depth read. `op` is column `c`'s
    /// (`read_op`).
    #[inline]
    fn read_known(&self, d: &rerail_tape_format::view_reads::Doc<'_>, i: usize, m: InHand, op: u8, c: usize) -> i64 {
        let InHand { local, x, id, up, known } = m;
        let got = match (op, id, up, known.idx, known.depth) {
            (read_op::ID, Some(id), ..) => id,
            (read_op::UP, _, Some(up), ..) => up,
            (read_op::IDX, _, _, Some(idx), _) => i64::from(idx),
            (read_op::DEPTH, .., Some(depth)) => i64::from(depth),
            _ => {
                let (i, c) = (i as u32, c as u32);
                match self.view {
                    View::Node => d.node_at(i, x, c),
                    View::Line => d.line_at(i, x, c),
                    View::Child => d.child_at(i, x, c),
                    View::Core => d.core_at(i, x, c),
                    View::Tape => d.tape_row_at(i, x, c),
                    View::Depth => d.depth_row_at(i, x, c),
                    View::Field if x != NONE => d.field_at(local, x, c),
                    View::Sibling if x != NONE => d.sibling_at(local, x, c),
                    _ => return self.read_value(d, i as usize, c as usize),
                }
            }
        };
        debug_assert_eq!(got, self.read_value(d, i, c), "a match's known read (column {c}, op {op})");
        got
    }
    /// Row `i` of a document's rows in this view, column `c`, read through its directory row (`view_reads::Doc`).
    pub(super) fn read_value(&self, d: &rerail_tape_format::view_reads::Doc<'_>, i: usize, c: usize) -> i64 {
        use rerail_tape_format::view_reads::Place as P;
        let (i, c) = (i as u32, c as u32);
        match self.view {
            View::Node => d.node(i, c),
            View::Line => d.line(i, c),
            View::Child => d.child(i, c),
            View::Field => d.field(i, c),
            View::Tape => d.tape_row(i, c),
            View::Core => d.core(i, c),
            View::Depth => d.depth_row(i, c),
            View::Order => d.order_row(i, c),
            View::Sibling => d.sibling(i, c),
            View::Op => d.op(i, c),
            View::Loc(place) => {
                let base = match place.base() {
                    Place::Line => P::Line,
                    Place::EndLine => P::EndLine,
                    Place::Col => P::Col,
                    Place::Docof => P::Docof,
                    _ => P::Report,
                };
                d.loc(base, i, c)
            }
            View::Spread | View::End | View::Unit | View::Text => unreachable!("a view the host reads alone has no directory read (`kernel_view`)"),
        }
    }
}

impl Viewed {
    /// Each of document `doc`'s `n` rows in this view, in order: its index and its `columns`' values. Each row is read
    /// through the document's directory row (`view_reads::Doc`, decision 0353 step 3 on the CPU), as the kernels read
    /// it; off the projection (`each_row_projected`) where the row has no tape read (`Docs::read`, counted by why) or
    /// the view is the host's alone (no kernel reads it: `kernel_view`).
    fn each_row(&self, doc: usize, n: usize, columns: &[usize], mut row: impl FnMut(usize, &[i64])) {
        if self.kernel_view()
            && let Some(d) = self.batch.docs.read(doc, matches!(self.view, View::Loc(_)))
        {
            let mut vals = vec![0i64; columns.len()];
            for i in 0..n {
                self.read_row(&d, i, columns, &mut vals);
                row(i, &vals);
            }
            return;
        }
        self.each_row_projected(&self.batch.docs[doc], n, columns, row);
    }
    /// Whether a kernel reads this view (`view_reads::VIEWS`, and `next_sibling`): the directory has its reads
    /// (`read_value`). The token order's views, `spread`, `end_point`, `unit` and `text` are the host's alone.
    fn kernel_view(&self) -> bool {
        !matches!(self.view, View::Spread | View::End | View::Unit | View::Text)
    }
    /// `each_row` off the projection. The slots' ops and the inputs they need are decided once (`read_op`); a row
    /// computes those inputs alone and fills the slots from them (`op_value`), with no reader a column. A view whose
    /// rows are nodes visits them in order (`Projected::nodes`), so a row's tape node comes with it; where the ops read
    /// the parent, a place, a depth or the sibling before, the walk carries them too, not a read a row.
    fn each_row_projected(&self, p: &Projected, n: usize, columns: &[usize], mut row: impl FnMut(usize, &[i64])) {
        use read_op::*;
        let b = &*self.batch;
        let mut vals = vec![0i64; columns.len()];
        if let View::Loc(place) = self.view {
            // Each position by its row (`Projected::loc_row`): a node's view leaves the tokens out, a token's takes
            // them alone.
            for ((l, (_, span)), (_, g)) in p.spans().enumerate().zip(p.loc_ids()) {
                let Some(i) = p.loc_row(place.token(), l as u32) else { continue };
                if i as usize >= n {
                    break;
                }
                for (o, &c) in vals.iter_mut().zip(columns) {
                    *o = Self::loc_value(p, place, g, span, c);
                }
                row(i as usize, &vals);
            }
            return;
        }
        let mut ops = Vec::with_capacity(columns.len());
        let mut needs = 0u8;
        for &c in columns {
            let (op, need) = Self::read_op(self.view, c);
            ops.push(op);
            needs |= need;
        }
        let mut fill = |i: usize, l: u32, x: u32, n: i64, up: i64, known: Known| {
            for (o, &op) in vals.iter_mut().zip(&ops) {
                *o = Self::op_value(b, p, l, x, n, up, known, op);
            }
            row(i, &vals);
        };
        let (only, skip) = match self.view {
            View::Child => (None, 1),
            // The nodes below the root with a field, in order (`fielded`); the nodes after a sibling; the spread nodes.
            View::Field => (Some(Item::Field), 1),
            View::Sibling => (Some(Item::Sibling), 1),
            View::Spread => (Some(Item::Spread), 0),
            // The nodes with text in preorder, then the positions with text.
            View::Text => {
                for i in 0..(p.text_rows() as usize).min(n) {
                    let (l, x) = p.text_local(i as u32);
                    let id = if needs & NEED_ID != 0 { p.global(l) } else { 0 };
                    fill(i, l, x, id, -1, Known::default());
                }
                return;
            }
            // The anonymous children in preorder, each with its node.
            View::Op => {
                let need_l = needs & (NEED_ID | NEED_UP) != 0;
                for (i, (_, x)) in p.ranks().iter(Item::Op).enumerate().take(n) {
                    let l = if need_l { p.f().parent(x).map_or(0, |q| p.local_of_node(q)) } else { 0 };
                    let id = if needs & NEED_ID != 0 { p.global(l) } else { 0 };
                    let up = if needs & NEED_UP != 0 { Self::parent_id(p, l) } else { 0 };
                    fill(i, l, x, id, up, Known::default());
                }
                return;
            }
            _ => (None, 0),
        };
        let (mut i, rows) = (0, n);
        // At most the document's `n` rows, as its first rows count them: `end_point` has a row a node only where its
        // program reads it (each node's end made among its positions), and none otherwise.
        let mut each = |l: u32, x: u32, n: i64, up: i64, known: Known| {
            if i >= rows || l < skip || only.is_some_and(|item| !p.ranks().is(item, x)) {
                return;
            }
            fill(i, l, x, n, up, known);
            i += 1;
        };
        // A parent's id, a child's place, a depth and the sibling before are carried in the walk (decision 0353 step 3)
        // where the ops read them; the sibling only where the walk's parents are the tape's (`Projected::anchored`).
        let walked = needs & NEED_UP != 0;
        let carried = ops.iter().any(|&o| matches!(o, IDX | DEPTH)) || ops.contains(&PREV) && !p.anchored;
        let ids = walked || needs & NEED_ID != 0;
        if walked || carried {
            // The open subtrees: each one's end on the tape, its id, its children so far and its last child's id.
            let mut open: Vec<(u32, i64, u32, i64)> = Vec::new();
            let mut step = |l: u32, x: u32, n: i64| {
                while open.last().is_some_and(|&(end, _, _, _)| end <= x) {
                    open.pop();
                }
                let depth = open.len() as u32;
                let (up, idx, prev) = match open.last_mut() {
                    Some(o) => {
                        o.2 += 1;
                        let prev = o.3;
                        o.3 = n;
                        (o.1, o.2 - 1, prev)
                    }
                    None => (-1, 0, -1),
                };
                open.push((p.f().subtree_end(x), n, 0, -1));
                // A walk without ids carries none: then no op reads the parent's or the sibling's.
                let known = Known { idx: Some(idx), depth: Some(depth), prev: ids.then_some(prev) };
                each(l, x, n, up, known);
            };
            if ids {
                for (l, x, n) in p.node_ids() {
                    step(l, x, n);
                }
            } else {
                for (l, x) in p.nodes() {
                    step(l, x, 0);
                }
            }
        } else if ids {
            for (l, x, n) in p.node_ids() {
                each(l, x, n, 0, Known::default());
            }
        } else {
            for (l, x) in p.nodes() {
                each(l, x, 0, 0, Known::default());
            }
        }
    }

    /// Whether column `column` of this view is the row's id (`value_of`'s last arm).
    fn reads_id(&self, column: usize) -> bool {
        !matches!(
            (self.view, column),
            (View::Node | View::Core, 0)
                | (View::Core, 1)
                | (View::Node, 2..=4)
                | (View::Line, 1)
                | (View::Child | View::Field, 0)
                | (View::Tape, 1..=3)
                | (View::Child, 2)
                | (View::Field, 1)
                | (View::Depth, 1)
                | (View::Order, 1)
                | (View::Unit, 1)
                | (View::Op, 1)
                | (View::Text, 1)
                | (View::End, 1)
        )
    }

    /// The id of node `local`'s end point (`Locs::ends`), `-1` where the document has none.
    fn end_id(p: &Projected, local: u32) -> i64 {
        p.extra.as_ref().filter(|x| local < x.ends).map_or(-1, |x| p.global(p.len() + x.ends_from() + local))
    }

    /// The id of node `local`'s definition unit (`Projected::unit_of`), `-1` for the root.
    fn unit_id(b: &Batch, p: &Projected, local: u32) -> i64 {
        p.unit_of(&b.dialects[p.tag()], local).map_or(-1, |u| p.global(u))
    }

    /// The id of node `local`'s numbered sibling before it (`Projected::prev_sibling`), `-1` for none.
    fn prev_id(p: &Projected, local: u32) -> i64 {
        p.prev_sibling(local).map_or(-1, |a| p.global(a))
    }

    /// The id of node `local`'s parent (`Projected::parent`), `-1` above the root.
    fn parent_id(p: &Projected, local: u32) -> i64 {
        match p.parent(local as usize) {
            NONE => -1,
            q => p.global(q),
        }
    }
    /// `parent_id`, the node's tape node in hand (not selected again).
    fn parent_id_of(p: &Projected, local: u32, x: u32) -> i64 {
        if local == 0 {
            return -1;
        }
        match p.parent_of_node(x) {
            NONE => -1,
            q => p.global(q),
        }
    }

    /// Column `column` of a `Loc` view's row: a node's or span's id `g`, and its place from its byte span.
    fn loc_value(p: &Projected, place: Place, g: i64, span: [u32; 2], column: usize) -> i64 {
        let place = place.base();
        if column == 0 {
            return g;
        }
        if matches!(place, Place::Docof) {
            return i64::from(p.file());
        }
        // `rr_report_location(n, line, column, end_line, end_column)`: each end's line and its column from 1.
        if matches!(place, Place::Report) {
            let at = span[(column - 1) / 2];
            let (line, _, col) = p.extra.as_ref().expect("core.rerail's lines").place([at, at]);
            return i64::from(if column % 2 == 1 { line } else { col + 1 });
        }
        let (line, last, col) = p.extra.as_ref().expect("core.rerail's lines").place(span);
        match place {
            Place::Line => i64::from(line),
            Place::EndLine => i64::from(last),
            Place::Col => i64::from(col),
            _ => unreachable!(),
        }
    }

    /// Column `column` of row `i` of document `p` in this view.
    fn value_at(&self, p: &Projected, i: usize, column: usize) -> i64 {
        if let View::Loc(place) = self.view {
            let local = p.loc_position(place.token(), i as u32);
            return match (column, place.base()) {
                (0, _) => p.global(local),
                (_, Place::Docof) => i64::from(p.file()),
                _ => Self::loc_value(p, place, 0, p.span(local), column),
            };
        }
        use read_op::*;
        let (local, x) = self.local_of_row(p, i);
        let (op, needs) = Self::read_op(self.view, column);
        let x = if x == NONE && needs & (NEED_X | NEED_UP) != 0 { p.node(local) } else { x };
        let n = if needs & NEED_ID != 0 { p.global(local) } else { 0 };
        let up = if needs & NEED_UP != 0 { Self::parent_id_of(p, local, x) } else { 0 };
        Self::op_value(&self.batch, p, local, x, n, up, Known::default(), op)
    }

    /// The local id of document `p`'s row `i` in this view, and its tape node where finding the row read it (the
    /// `field` view's: a select among the fielded nodes), else `NONE`.
    fn local_of_row(&self, p: &Projected, i: usize) -> (u32, u32) {
        match self.view {
            View::Node | View::Line | View::Tape | View::Core | View::Depth | View::Order | View::Unit | View::End => (i as u32, NONE),
            View::Loc(place) => (p.loc_position(place.token(), i as u32), NONE),
            View::Child => (i as u32 + 1, NONE),
            View::Field => {
                let x = p.ranks().select(Item::Field, i as u32).expect("a field row");
                (p.ranks().rank(Item::Node, x), x)
            }
            View::Sibling => {
                let x = p.ranks().select(Item::Sibling, i as u32).expect("a sibling row");
                (p.ranks().rank(Item::Node, x), x)
            }
            View::Spread => {
                let x = p.ranks().select(Item::Spread, i as u32).expect("a spread row");
                (p.ranks().rank(Item::Node, x), x)
            }
            View::Op => {
                let x = p.ranks().select(Item::Op, i as u32).expect("an op row");
                (p.f().parent(x).map_or(0, |q| p.local_of_node(q)), x)
            }
            View::Text => p.text_local(i as u32),
        }
    }
}

/// The ops of a view's read plan (`Viewed::read_op`): what a slot reads of a match, and the inputs a plan needs.
mod read_op {
    pub const FILE: u8 = 0;
    pub const KEY: u8 = 1;
    pub const TAPE: u8 = 2;
    pub const KIND: u8 = 3;
    pub const START: u8 = 4;
    pub const END: u8 = 5;
    pub const LINE: u8 = 6;
    pub const UP: u8 = 7;
    pub const IDX: u8 = 8;
    pub const FIELD: u8 = 9;
    pub const SIZE: u8 = 10;
    pub const DEPTH: u8 = 11;
    pub const ORDER: u8 = 12;
    pub const PREV: u8 = 13;
    pub const ID: u8 = 14;
    pub const UNIT: u8 = 15;
    pub const OP: u8 = 16;
    pub const ENDP: u8 = 17;
    /// `text`'s `s` (`Projected::text_atom`).
    pub const TEXT: u8 = 18;
    /// The match's tape node, own id and parent's id.
    pub const NEED_X: u8 = 1;
    pub const NEED_ID: u8 = 2;
    pub const NEED_UP: u8 = 4;
}

/// What a probe has of a match, for its directory read (`Viewed::read_known`): its local id (the numbered node), its
/// tape node (`NONE`: not known), its id and its parent's id where known, and its place and depth (`Known`).
#[derive(Clone, Copy)]
struct InHand {
    local: u32,
    x: u32,
    id: Option<i64>,
    up: Option<i64>,
    known: Known,
}

/// What a walk or a probe already has of a match (`Viewed::op_value`): its place among its parent's children, its depth
/// and the numbered sibling before it, by id (`next_sibling`'s `a`); read off the tape where not.
#[derive(Clone, Copy, Default)]
struct Known {
    idx: Option<u32>,
    depth: Option<u32>,
    prev: Option<i64>,
}

/// The field atom of field `code` in the dialect whose tape tag is `tag`.
pub use rerail_tape_format::codes::field_atom;

/// T's nine base relations over `documents`, and the `py.*` families, by table name.
pub fn sources(store: &dyn FactStore, documents: Vec<Document>) -> StoreResult<Vec<(&'static str, Arc<dyn Source>)>> {
    shaped(store, documents, &Projection::default())
}

/// The base relations over `documents` in `projection`'s shape, and the `py.*` families, by table name.
pub fn shaped(store: &dyn FactStore, documents: Vec<Document>, projection: &Projection) -> StoreResult<Vec<(&'static str, Arc<dyn Source>)>> {
    let batch = Batch::new(store, documents, projection, &[], &[], false, None, &HashMap::new())?;
    let mut out: Vec<(&'static str, Arc<dyn Source>)> = made_sources(&batch).into_iter().filter_map(|(_, name, source)| Some((name?, source))).collect();
    out.extend(views(&batch));
    places::join(&mut out, &batch);
    places::typed(&mut out);
    Ok(out)
}

/// The views a batch of `shape` binds by name (`views`).
fn named_views(shape: Shape) -> Vec<(&'static str, View)> {
    let mut named = vec![("node", View::Node), ("child", View::Child), ("field", View::Field), ("tape", View::Tape), ("core_node", View::Core), ("node_order", View::Order)];
    // A node's depth is the tape's (`at.depth`) in either shape: the cross part reads it as a measure's key (decision
    // 0364 R6) whatever the program's shape.
    named.push(("ast_depth", View::Depth));
    named.push(("def_unit", View::Unit));
    match shape {
        Shape::T => named.push(("line", View::Line)),
        Shape::Core => named.extend([
            ("rr_report_location", View::Loc(Place::Report)),
            ("line", View::Loc(Place::Line)),
            ("end_line", View::Loc(Place::EndLine)),
            ("col", View::Loc(Place::Col)),
            // `core.rerail`'s `docof(x: loc, d)` is an input (`rr::lower`): nodes' and spans' documents.
            ("docof", View::Loc(Place::Docof)),
            // A token's own places (decision 0724 §3), over its document's tokens alone.
            ("token_line_number", View::Loc(Place::TokenLine)),
            ("token_end_line_number", View::Loc(Place::TokenEndLine)),
            ("token_start_column", View::Loc(Place::TokenCol)),
            ("token_document", View::Loc(Place::TokenDocof)),
            // A token's text: the `text` view's, which reads it off the tape (a token is a position it stores).
            ("token_text", View::Text),
            ("next_sibling", View::Sibling),
            ("end_point", View::End),
            ("spread", View::Spread),
            ("op", View::Op),
            ("text", View::Text),
        ]),
    }
    named
}

/// Whether a batch of `shape` binds a view named `name`.
pub fn has_view(shape: Shape, name: &str) -> bool {
    named_views(shape).iter().any(|(n, _)| *n == name) || tape_rows::served(shape).any(|n| n == name)
}

/// Each of the batch's views' rows read both ways, for the tests (decision 0353 step 3 on the CPU): its name, its row,
/// the projection's values (`Viewed::value_at`), the values read through its document's directory row
/// (`view_reads::Doc`), the source's (`Source::value`) and its whole row's (`row_at`). `Err` names a document whose
/// row is not read through the directory, and why.
#[cfg(feature = "test-hooks")]
#[allow(clippy::type_complexity)]
pub fn views_read_both_ways(batch: &Arc<Batch>) -> Result<Vec<(&'static str, usize, [Vec<i64>; 4])>, String> {
    use crate::code_rule_dsl::facts::vtab::NO_MEMO;
    let mut out = Vec::new();
    for (name, view) in named_views(batch.shape) {
        let v = Viewed { batch: Arc::clone(batch), view, home: std::sync::OnceLock::new() };
        // A view the host reads alone has no directory read to compare (`kernel_view`).
        if !v.kernel_view() {
            continue;
        }
        let ncols = v.columns().len();
        let all: Vec<usize> = (0..ncols).collect();
        let mut memo = NO_MEMO;
        for row in 0..v.len() {
            let (doc, i) = batch.locate_doc(view, row, &mut memo);
            let d = batch.docs.read(doc, matches!(view, View::Loc(_))).ok_or_else(|| format!("{name}: document {doc}'s row is not read ({:?})", batch.docs.reads(doc).err()))?;
            let p = &batch.docs[doc];
            let mut whole = vec![0i64; ncols];
            v.row_at(row, &all, &mut whole);
            out.push((name, row, [(0..ncols).map(|c| v.value_at(p, i, c)).collect(), (0..ncols).map(|c| v.read_value(&d, i, c)).collect(), (0..ncols).map(|c| v.value(row, c)).collect(), whole]));
        }
    }
    Ok(out)
}

/// The batch's views: `node`, `child`, `field`, `tape` and the `py.*` families.
pub fn views(batch: &Arc<Batch>) -> Vec<(&'static str, Arc<dyn Source>)> {
    let mut out: Vec<(&'static str, Arc<dyn Source>)> = Vec::new();
    let named = named_views(batch.shape);
    // A relation the batch made as rows (`Batch::made`: its spans have places too) is bound in place of the view. `op`
    // reads its codes' names, which a batch interns where its projection reads `op` (`Docs::names`): none, no view.
    for (name, view) in named.into_iter().filter(|(name, _)| !batch.made.contains(name) && (*name != "op" || batch.docs.names().is_some())) {
        out.push((name, Arc::new(Viewed { batch: Arc::clone(batch), view, home: std::sync::OnceLock::new() })));
    }
    // The relations of the tape's answers no maker makes as rows (`tape_rows`): the token relations, `rr_token_named`.
    out.extend(tape_rows::views(batch));
    for (at, families) in families().iter().enumerate() {
        for (family, &name) in families.names().iter().enumerate() {
            let empty = Relation::new(families.columns()[family], rerail_blocks::order::Order::on(0, &[]));
            out.push((name, Arc::new(FamilySource { batch: Arc::clone(batch), at, family, empty })));
        }
    }
    out
}


impl Batch {

    /// The node id of row `row` of the node view.
    pub fn id(&self, row: usize, memo: &mut u32) -> i64 {
        let (p, local) = self.locate(View::Node, row, memo);
        p.global(local as u32)
    }

    /// Node `n`'s row (the `node` view's: its document's first row and its local id), if it is one of the batch's.
    pub fn row_of(&self, n: i64, memo: &mut u32) -> Option<u32> {
        self.node(n, memo).map(|(doc, local)| (self.nodes().at(doc) + local as usize) as u32)
    }

    /// SPIKE (`spike_eval`): the `text` of document `doc`'s local node `local`, as the `text` view gives it; `None`
    /// where the view has no row of it.
    pub fn text_at(&self, doc: usize, local: u32) -> Option<i64> {
        let p = &self.docs[doc];
        let x = p.node(local);
        p.text_row_of(local, x)?;
        Some(p.text_atom(&*self.atoms, local, x))
    }

    /// SPIKE (`spike_strata`): the batch's nodes by row, each value as its view gives it: the node's id, kind (`kind`),
    /// and document (its place in the batch); each document's first row and file (the `node` view's `d`).
    pub fn tree_core(&self) -> TreeCore {
        let n = self.nodes().total();
        let docs = self.docs.len();
        let mut t = TreeCore { low: Vec::with_capacity(n), kind: Vec::with_capacity(n), doc: Vec::with_capacity(n), base: Vec::with_capacity(docs), file: Vec::with_capacity(docs), key: Vec::with_capacity(docs) };
        for (doc, p) in self.docs.iter().enumerate() {
            let d = &self.dialects[p.tag()];
            t.base.push(self.nodes().at(doc) as u32);
            t.file.push(i64::from(p.file()));
            // A node's id is its cell (its base and tape position, decision 0724 §9): 0 above it; a document with no
            // base its key.
            let key = if p.cells().is_some() { 0 } else { p.key() };
            t.key.push(key);
            for l in 0..p.len() {
                let x = p.node(l);
                t.doc.push(doc as u32);
                let id = p.global(l);
                debug_assert_eq!(rerail_blocks::located::Located(id).key(), key);
                t.low.push(id as u32);
                t.kind.push(u32::try_from(d.kind(p.f(), x)).expect("a kind atom is 32 bits"));
            }
        }
        t
    }

    /// SPIKE (`spike_strata`): the batch's named tree by node row: each node's parent row (`NONE` for a root), place
    /// among its siblings (`child`'s `idx`) and field (`field`, `i64::MIN` for none).
    pub fn tree_shape(&self) -> TreeShape {
        let n = self.nodes().total();
        let mut t = TreeShape { parent: Vec::with_capacity(n), idx: Vec::with_capacity(n), field: Vec::with_capacity(n) };
        let check = std::env::var_os("RERAIL_SPIKE_CHECK").is_some();
        let mut differ = 0usize;
        // Each document's nodes in one preorder walk of its open subtrees (`places`): a node's parent is the innermost
        // open one, its place the count of that one's children before it; no node's parent or place searched for.
        let mut open: Vec<(u32, u32, u32)> = Vec::new();
        for (doc, p) in self.docs.iter().enumerate() {
            let base = self.nodes().at(doc) as u32;
            open.clear();
            for (l, x) in p.ranks().iter(Item::Node) {
                while open.last().is_some_and(|&(end, _, _)| end <= x) {
                    open.pop();
                }
                let (parent, idx) = match open.last_mut() {
                    None => (NONE, 0),
                    Some(o) => {
                        o.1 += 1;
                        (base + o.2, o.1 - 1)
                    }
                };
                open.push((p.f().subtree_end(x), 0, l));
                if check && (parent != p.parent(l as usize).checked_add(base).unwrap_or(NONE) || idx != p.idx(l as usize)) {
                    differ += 1;
                }
                t.parent.push(parent);
                t.idx.push(idx);
                t.field.push(if l > 0 && p.ranks().is(Item::Field, x) { i64::from(field_atom(p.tag(), p.f().field(x))) } else { i64::MIN });
            }
        }
        if check {
            eprintln!("SPIKE SHAPE {} nodes, {differ} whose parent or place the walk finds otherwise", t.parent.len());
        }
        t
    }

    /// SPIKE (`spike_strata`): each node row's span, the `node` view's `start` and `end`.
    pub fn tree_spans(&self) -> (Vec<u32>, Vec<u32>) {
        let n = self.nodes().total();
        let (mut start, mut end) = (Vec::with_capacity(n), Vec::with_capacity(n));
        for p in self.docs.iter() {
            for l in 0..p.len() {
                let x = p.node(l);
                start.push(p.f().start(x));
                end.push(p.f().end(x));
            }
        }
        (start, end)
    }
}

/// SPIKE: `Batch::tree_core`'s arrays, one value a node row (each document's, one a document).
pub struct TreeCore {
    /// Each node's id's low 32 bits: its id is its document's `key` above them (`DocTape::global`): 0 for a cell.
    pub low: Vec<u32>,
    pub kind: Vec<u32>,
    pub doc: Vec<u32>,
    pub base: Vec<u32>,
    pub file: Vec<i64>,
    pub key: Vec<u32>,
}

/// SPIKE: `Batch::tree_shape`'s arrays, one value a node row.
pub struct TreeShape {
    pub parent: Vec<u32>,
    pub idx: Vec<u32>,
    pub field: Vec<i64>,
}

/// T's base relations over `documents` (`sources`) in `projection`'s shape and those of core.rerail's the program reads
/// that T had not (`Extra`), each of `tests`' relations, and each of `sets` (a relation and its set's kind atoms):
/// `rr_nearest_<set>(n, a)`, the nearest ancestor in the set, `rr_inside_<set>(n, a)`, every one (decision 0036), or
/// `rr_has_<set>(n, a)`, n in the set and a each of its strict ancestors. Each is made per looked-up node on the host
/// (`within::Axis`), or for the whole batch by the transducer's file-local FIX (`typing::file_local::nearest`, bound
/// `binding`) where the planner expects more lookups than that costs (decision 0143).
pub fn with_nearest(
    store: &dyn FactStore,
    documents: Vec<Document>,
    sets: &[(String, Vector<i64>)],
    tests: &Arc<crate::code_rule_dsl::logic::strings::Vocabulary>,
    binding: crate::code_rule_dsl::facts::nearest::Binding,
    projection: &Projection,
) -> StoreResult<Vec<(String, Arc<dyn Source>)>> {
    with_matchers(store, documents, sets, &Matchers::default(), tests, binding, projection, &HashMap::new())
}

/// A program's `ast` matchers (decision 0106) as one wave over a batch's tapes (decision 0107), which the engine
/// compiles from the matchers' text (`AstCompiler`): facts runs the wave where `with_matchers` binds, and keeps no
/// matcher of its own.
pub trait AstWave: Send + Sync {
    /// How many matchers the wave runs.
    fn len(&self) -> usize;
    /// Whether any compiled matcher reads this tape grammar, for files and guests alike.
    fn accepts(&self, tag: u8) -> bool;
    /// Each matcher's structural identity (`matcher_roots`' key).
    fn identities(&self) -> Vec<[u8; 32]>;
    /// Each matcher's relation over `tapes` (each a batch document's facts, tape and path, its projection `at`): its
    /// matched nodes, and the captures it binds, staged (a batch's group goes on in its block relation, decision 0494).
    fn matched(
        &self,
        tapes: &[(Arc<Facts>, crate::code_rule_dsl::tape::TapeDoc, String)],
        at: &[Option<&Projected>],
        binding: crate::code_rule_dsl::facts::nearest::Binding,
        atoms: &dyn crate::content_store::AtomTable,
    ) -> StoreResult<Vec<(String, Relation)>>;
    /// Each matcher's relation and its columns past `n` that hold a node of the row's own document (its node
    /// captures, not a `transform`'s text): a probe of one makes the documents its values name (decision 0494).
    fn node_columns(&self) -> Vec<(String, Vec<usize>)> {
        Vec::new()
    }
}

/// A program's matchers, as the engine compiled them; none by default.
#[derive(Clone, Default)]
pub struct Matchers(Option<Arc<dyn AstWave>>);

impl Matchers {
    pub fn new(wave: Arc<dyn AstWave>) -> Self {
        Self(Some(wave))
    }
    pub fn len(&self) -> usize {
        self.0.as_ref().map_or(0, |wave| wave.len())
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn accepts(&self, tag: u8) -> bool {
        self.0.as_ref().is_some_and(|wave| wave.accepts(tag))
    }
    /// Its matchers' identities as `matcher_roots` names them.
    pub fn identities(&self) -> Vec<[i64; 2]> {
        self.0.as_ref().map_or_else(Vec::new, |wave| wave.identities().iter().map(matcher_roots::words).collect())
    }
    /// `AstWave::node_columns`.
    pub fn node_columns(&self) -> Vec<(String, Vec<usize>)> {
        self.0.as_ref().map_or_else(Vec::new, |wave| wave.node_columns())
    }
}

/// What compiles a program's `ast` matchers (`rel`, the matcher's text, its captures) over its first `.policy`: the
/// engine's (`waves::policies`), registered at load.
pub trait AstCompiler: Send + Sync {
    /// `demand`: per matcher, the matchers whose roots hold every node its rows are read at (`None`: everywhere).
    fn compile(&self, matchers: &[(String, String, Vec<String>)], demand: &[Option<rerail_blocks::vector::Vector<usize>>], policies: &[serde_json::Value]) -> Result<Matchers, String>;
}

static AST_COMPILER: std::sync::OnceLock<&'static dyn AstCompiler> = std::sync::OnceLock::new();

/// Registers the compiler of `ast` matchers (once, at load).
pub fn install_ast_compiler(compiler: &'static dyn AstCompiler) {
    let _ = AST_COMPILER.set(compiler);
}

/// `matchers` compiled; a program with matchers and no registered compiler fails, naming the first.
pub fn compile_matchers(matchers: &[(String, String, Vec<String>)], demand: &[Option<rerail_blocks::vector::Vector<usize>>], policies: &[serde_json::Value]) -> Result<Matchers, String> {
    if matchers.is_empty() {
        return Ok(Matchers::default());
    }
    match AST_COMPILER.get() {
        Some(compiler) => compiler.compile(matchers, demand, policies),
        None => Err(format!("{}: no compiler of `ast` matchers is registered", matchers[0].0)),
    }
}

/// A chunk's batch names the document of each of its node cells (decision 0724 §9).
impl crate::code_rule_dsl::facts::vtab::Cells for Batch {
    fn document(&self, cell: i64) -> Option<i64> {
        if cell < 0 {
            return None;
        }
        if !rerail_blocks::located::is_based_cell(cell) {
            return Some(rerail_blocks::located::Located::key_wide(cell));
        }
        let (doc, _) = self.cell_at(cell, &mut 0)?;
        Some(i64::from(self.docs.key(doc)))
    }
    fn doc_file(&self, cell: i64) -> Option<i64> {
        if cell < 0 {
            return None;
        }
        if !rerail_blocks::located::is_based_cell(cell) {
            let k = rerail_blocks::located::Located::key_of(cell)?;
            return Some(i64::from(self.docs.position(k).map_or(k, |doc| Guest::file_key(self.docs.guest(doc), k))));
        }
        let (doc, _) = self.cell_at(cell, &mut 0)?;
        Some(i64::from(Guest::file_key(self.docs.guest(doc), self.docs.key(doc))))
    }
    fn located(&self, cell: i64) -> i64 {
        if !rerail_blocks::located::is_based_cell(cell) {
            return cell;
        }
        match self.docs.of_cell(cell as u32) {
            Some((doc, x)) => rerail_blocks::node_id::NodeId::new(x).located(rerail_blocks::located::DocKey(self.docs.key(doc))).0,
            None => cell,
        }
    }
    fn cell_of(&self, v: i64) -> i64 {
        if !rerail_blocks::located::is_located(v) {
            return v;
        }
        let at = rerail_blocks::located::Located(v);
        if granules::span_of(at.low()).is_some() {
            return v;
        }
        self.docs.position(at.key()).and_then(|i| self.docs.node_cell(i, at.low())).unwrap_or(v)
    }
    fn range(&self, doc: i64) -> Option<[i64; 2]> {
        let i = self.docs.position(u32::try_from(doc).ok()?)?;
        let first = self.docs.node_cell(i, 0)?;
        Some([first, first + self.docs[i].f().len() as i64])
    }
    fn max_doc(&self) -> i64 {
        self.docs.keys().map(i64::from).max().unwrap_or(0)
    }
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    fn node_view(&self, keep: Arc<dyn std::any::Any + Send + Sync>) -> Option<crate::code_rule_dsl::facts::vtab::ViewInPlace> {
        let v = device_chunk::views_in_place(self)?;
        // The device reads the sources in slabs (`node_texts_in_place`).
        v.sources.then(|| v.read_of(device_chunk::VIEW_NODE, keep)).flatten()
    }
}

/// A batch's documents as given, made or pending (`Input`).
fn inputs(documents: Vec<impl Into<Input>>) -> Vec<Input> {
    documents.into_iter().map(Into::into).collect()
}

/// [`with_nearest`], with each of `matchers`' relations over the documents' tapes (decision 0106).
pub fn with_matchers(
    store: &dyn FactStore,
    documents: Vec<impl Into<Input>>,
    sets: &[(String, Vector<i64>)],
    matchers: &Matchers,
    tests: &Arc<crate::code_rule_dsl::logic::strings::Vocabulary>,
    binding: crate::code_rule_dsl::facts::nearest::Binding,
    projection: &Projection,
    given: &HashMap<u32, made::ViewCounts>,
) -> StoreResult<Vec<(String, Arc<dyn Source>)>> {
    Grower::default().sources_of(store, inputs(documents), Some(matchers), tests, binding, projection, given, false).map(|(out, batch)| finish(out, &batch, sets, projection, binding))
}

/// What a run's corpus batch takes from the batches made before it.
#[derive(Default)]
pub struct Earlier {
    /// A session's last run's corpus batch, which this one is renewed from where it can be (decision 0616).
    pub held: Option<Arc<Batch>>,
    /// A session's batch: its groups keep their strings for the next run's (decision 0616).
    pub session: bool,
    /// The run's chunks' made documents, shared where they are made alike (decision 0683).
    pub chunks: Vec<made::Projections>,
}

/// [`with_matchers`]'s sources of a run's corpus batch, taking what `earlier` holds of its documents as made.
#[allow(clippy::too_many_arguments)]
pub fn with_matchers_from(
    store: &dyn FactStore,
    documents: Vec<impl Into<Input>>,
    sets: &[(String, Vector<i64>)],
    matchers: &Matchers,
    tests: &Arc<crate::code_rule_dsl::logic::strings::Vocabulary>,
    binding: crate::code_rule_dsl::facts::nearest::Binding,
    projection: &Projection,
    given: &HashMap<u32, made::ViewCounts>,
    earlier: Earlier,
) -> StoreResult<Vec<(String, Arc<dyn Source>)>> {
    let mut grower = Grower::default();
    grower.growth.renew = earlier.held;
    grower.growth.keeps_strings = earlier.session;
    grower.growth.share = earlier.chunks;
    grower.sources_of(store, inputs(documents), Some(matchers), tests, binding, projection, given, false).map(|(out, batch)| finish(out, &batch, sets, projection, binding))
}

/// Whether two projections make the same rows (decision 0616): every field but the compiled regexes' cache.
fn same_projection(a: &Projection, b: &Projection) -> bool {
    let bare = |p: &Projection| {
        let mut p = p.clone();
        p.compiled_rx = Default::default();
        format!("{p:?}")
    };
    bare(a) == bare(b)
}

/// A chunk's sources that grow by its rounds' documents (decision 0431 §6): the batch is made once, and a round's tape
/// values and programs are added to it (`Growth`), not built again with it. Each of the batch's relations is one
/// block relation (decision 0494), which the round's groups go on in (`Relation::grown`), its rows read through the
/// round's batch (`made::MadeRows`); the views and axes are made over the grown batch.
#[derive(Default)]
pub struct Grower {
    growth: Growth,
    /// Each relation with the rows of the tape values admitted since (decision 0431 §8, `admit`): the chunk's rows,
    /// then the values', in the same block relation. The chunk's relations stay its own rows.
    with_values: Vec<(String, Arc<Relation>)>,
    /// The last batch's text tests, whose probes the next round's keep: each string is tested once a run.
    tested: Vec<Arc<made::TextTest>>,
}

impl Grower {
    /// The batch it grew last, which holds every document of its rounds (decision 0431 §6).
    pub fn batch(&self) -> Option<&Arc<Batch>> {
        self.growth.last.as_ref()
    }

    /// [`with_matchers`]'s sources, and the grower that adds a round's documents to them.
    #[allow(clippy::too_many_arguments)]
    pub fn start(
        store: &dyn FactStore,
        documents: Vec<impl Into<Input>>,
        sets: &[(String, Vector<i64>)],
        matchers: &Matchers,
        tests: &Arc<crate::code_rule_dsl::logic::strings::Vocabulary>,
        binding: crate::code_rule_dsl::facts::nearest::Binding,
        projection: &Projection,
        given: &HashMap<u32, made::ViewCounts>,
    ) -> StoreResult<(Vec<(String, Arc<dyn Source>)>, Grower)> {
        let mut grower = Grower::default();
        let (out, batch) = grower.sources_of(store, inputs(documents), Some(matchers), tests, binding, projection, given, false)?;
        Ok((finish(out, &batch, sets, projection, binding), grower))
    }

    /// The sources with `documents` added: a round's, past every document the batch holds.
    pub fn grow(
        &mut self,
        store: &dyn FactStore,
        documents: Vec<impl Into<Input>>,
        sets: &[(String, Vector<i64>)],
        tests: &Arc<crate::code_rule_dsl::logic::strings::Vocabulary>,
        binding: crate::code_rule_dsl::facts::nearest::Binding,
        projection: &Projection,
    ) -> StoreResult<Vec<(String, Arc<dyn Source>)>> {
        let (out, batch) = self.sources_of(store, inputs(documents), None, tests, binding, projection, &HashMap::new(), false)?;
        Ok(finish(out, &batch, sets, projection, binding))
    }

    /// The sources of tape values `documents`, admitted inside the chunk's fixpoint (decision 0431 §8): one answer's
    /// values, made together as one batch of their own, projected into the chunk's block, their hosts' lines and their
    /// strings the growth's, their rows a part of each of the chunk's sources (`values::Layered`). A document the batch
    /// holds (a value given a place more) has the rows of those places alone. Admitted one at a time, each value paid
    /// a batch's fixed work (its projection, text tests, axes and a copy of the parts' keys): on corpus0 × B-now, 13,483
    /// values made 40 GB of the run's peak and 55 s of its CPU.
    pub fn admit(
        &mut self,
        store: &dyn FactStore,
        documents: Vec<Document>,
        sets: &[(String, Vector<i64>)],
        tests: &Arc<crate::code_rule_dsl::logic::strings::Vocabulary>,
        binding: crate::code_rule_dsl::facts::nearest::Binding,
        projection: &Projection,
    ) -> StoreResult<Vec<(String, Arc<dyn Source>)>> {
        let (out, batch) = self.sources_of(store, documents.into_iter().map(Input::from).collect(), None, tests, binding, projection, &HashMap::new(), true)?;
        Ok(finish(out, &batch, sets, projection, binding))
    }


    /// Tape value's relation `name`, its rows admitted (decision 0431 §8): written once, past the chunk's rows of
    /// `name` and the values' admitted before, in the same block relation (`Relation::grown`), so that the device
    /// binds the chunk's and the values' rows whole; read as the rows past those (`values::Slice`). A relation the
    /// chunk makes none of, or one read with its batch (`as_source`), is the value's own.
    fn admitted(&mut self, name: &str, rows: Relation, batch: &Arc<Batch>) -> Arc<dyn Source> {
        let chunk = self.growth.last.as_ref().map(|b| b.rows.whole()).unwrap_or_default();
        let at = self.with_values.iter().position(|(n, _)| n == name);
        let prev = at.map(|i| &self.with_values[i].1).or_else(|| chunk.get(name));
        let Some(prev) = prev.filter(|p| name != LONG_TEXT_NODES && Source::columns(p.as_ref()) == Source::columns(&rows)) else {
            return as_source(name, Arc::new(rows), batch);
        };
        let start = Source::len(prev.as_ref());
        let whole = Arc::new(prev.grown(rows));
        match at {
            Some(i) => self.with_values[i].1 = Arc::clone(&whole),
            None => self.with_values.push((name.to_owned(), Arc::clone(&whole))),
        }
        Arc::new(values::Slice::new(whole, start))
    }

    /// The batch's relations and text tests (`alone`: a tape value's, admitted), and the batch.
    #[allow(clippy::too_many_arguments)]
    fn sources_of(
        &mut self,
        store: &dyn FactStore,
        documents: Vec<Input>,
        matchers: Option<&Matchers>,
        tests: &Arc<crate::code_rule_dsl::logic::strings::Vocabulary>,
        binding: crate::code_rule_dsl::facts::nearest::Binding,
        projection: &Projection,
        given: &HashMap<u32, made::ViewCounts>,
        alone: bool,
    ) -> StoreResult<(Vec<(String, Arc<dyn Source>)>, Arc<Batch>)> {
        let built = crate::code_rule_dsl::logic::profile::span(|| "project and intern".into());
        let metal = matches!(binding, crate::code_rule_dsl::facts::nearest::Binding::Metal);
        if let Some(m) = matchers {
            self.growth.wave = Some((m.clone(), binding));
        }
        // Run the chunk's `ast` matchers on admitted tape values too (`matchers.accepts` filters by dialect tag, so
        // Python matchers run on Python annotation fragments and never on SQL value tapes).
        let wave = self.growth.wave.clone();
        let (batch, made) = Batch::add(&mut self.growth, store, documents, projection, &tests.matches, &tests.markers, metal, wave, given, alone)?;
        drop(built);
        let Some(made) = made else {
            // The batch's relations, the `match_all` relations (`preparation::text::TextRelations`: each regex's matches in
            // the batch's spans) and the `ast` matchers', made by group (decision 0494), but none the program derives.
            let mut out: Vec<(String, Arc<dyn Source>)> = made_sources(&batch).into_iter().map(|(name, _, source)| (name.to_owned(), source)).collect();
            // The text tests' relations (decision 0037): each a test of a string, which a probe asks of the probed
            // strings and a scan of the batch's (decision 0494), each string tested once a run.
            let answers = match self.tested.first() {
                Some(t) if t.tested().of(tests) => Arc::clone(t.tested()),
                _ => Arc::new(made::Tested::new(tests, store.atoms_handle())),
            };
            let scanned = Arc::new(std::sync::atomic::AtomicBool::new(false));
            let tested: Vec<Arc<made::TextTest>> = (0..tests.tests.len()).map(|k| Arc::new(made::TextTest::new(&batch, k, &answers, &scanned))).collect();
            out.extend(tests.tests.iter().zip(&tested).map(|((name, _), t)| (name.clone(), Arc::clone(t) as Arc<dyn Source>)));
            self.tested = tested;
            return Ok((out, batch));
        };
        crate::code_rule_dsl::logic::profile::work(crate::code_rule_dsl::logic::profile::Unit::Node, batch.nodes().total() as u64);
        // An admitted value's relations are a part of the chunk's (`admitted`), never merged into its own.
        let made::Made { relations, matched, waved, read: _, strings_from, used: _ } = made;
        let mut out: Vec<(String, Arc<dyn Source>)> = Vec::new();
        for (name, r) in relations.into_iter().filter(|(name, _)| !projection.derived.contains(*name)) {
            out.push((name.to_owned(), self.admitted(name, r, &batch)));
        }
        for (name, r) in matched {
            out.push((name.clone(), self.admitted(&name, r, &batch)));
        }
        for (name, r) in waved {
            out.push((name.clone(), self.admitted(&name, r, &batch)));
        }
        // The text tests' relations (decision 0037): the value's new strings that pass each.
        let text = crate::code_rule_dsl::logic::profile::span(|| "text tests".into());
        let (strings, symbols) = {
            let shared = self.growth.shared.lock();
            texts_of(&*batch.atoms, &shared.vocabulary[strings_from..])?
        };
        crate::code_rule_dsl::logic::profile::work(crate::code_rule_dsl::logic::profile::Unit::Value, strings.len() as u64);
        let tested: Vec<(String, Relation)> = tests
            .tests
            .iter()
            .zip(tests.rows(|i| strings[i].as_str(), &symbols))
            .map(|((name, _), rows)| {
                // Its passing strings as tested, in runs of rising atoms.
                let mut r = Relation::new(&["s"], rerail_blocks::order::Order::on(0, &[]));
                rows.into_iter().for_each(|s| r.push(&[s]));
                (name.clone(), r)
            })
            .collect();
        for (name, r) in tested {
            out.push((name.clone(), self.admitted(&name, r, &batch)));
        }
        drop(text);
        Ok((out, batch))
    }
}

/// `out` (the batch's relations and text tests) with the batch's views, its kind-set axes and containment's.
fn finish(mut out: Vec<(String, Arc<dyn Source>)>, batch: &Arc<Batch>, sets: &[(String, Vector<i64>)], projection: &Projection, binding: crate::code_rule_dsl::facts::nearest::Binding) -> Vec<(String, Arc<dyn Source>)> {
    let batch = Arc::clone(batch);
    let rows_named: BTreeSet<String> = out.iter().map(|(n, _)| n.clone()).collect();
    let viewing = crate::code_rule_dsl::logic::profile::span(|| "views".into());
    out.extend(views(&batch).into_iter().filter(|(name, _)| !projection.derived.contains(*name)).map(|(name, source)| (name.to_owned(), source)));
    places::join(&mut out, &batch);
    places::typed(&mut out);
    drop(viewing);
    // The kind-set axes, made per looked-up node like containment (decision 0050): a set no join reads, and the nodes
    // no join binds, cost nothing. Their statistics come from the tree.
    // SPIKE (throw-away, t61): `RERAIL_SPIKE_TREE=kind,child,field`: those views' rows read once for the chunk into
    // indexed relations, bound in their place, so every stratum's joins probe one shared index, not the views.
    if let Some(names) = std::env::var_os("RERAIL_SPIKE_TREE") {
        let _span = crate::code_rule_dsl::logic::profile::span(|| "spike: the tree's relations, made once".into());
        let names = names.to_string_lossy().into_owned();
        for (name, source) in out.iter_mut() {
            if !names.split(',').any(|n| n == name) {
                continue;
            }
            let columns = source.columns();
            let all: Vec<usize> = (0..columns.len()).collect();
            let mut rows: Vec<rerail_facts_base::code_rule_dsl::facts::vtab::Row> = Vec::with_capacity(source.len());
            source.for_rows(&all, &mut |_, row| rows.push(row.iter().copied().collect()));
            let names: Vec<&str> = columns.iter().map(String::as_str).collect();
            *source = Arc::new(Relation::from_rows(&names, rerail_blocks::order::Order::on(0, &[]), &mut rows.into_iter()));
        }
    }
    let _nearest = crate::code_rule_dsl::logic::profile::span(|| "nearest".into());
    use crate::code_rule_dsl::logic::front::ast::{AXIS, DESCENDANTS};
    // The axes over one set of kinds share their solves (`within::Solves`, decision 0494 step 7): each mode's is made
    // once, and an `inside` whose set nests nowhere is its `nearest`.
    let mut solves: Vec<(BTreeSet<i64>, Arc<within::Solves>)> = Vec::new();
    for (name, members) in sets {
        // `nearest(n, a, set, c)`'s rows: its own solve of the batch's tapes (`within::NearestChild`).
        if crate::code_rule_dsl::logic::front::ast::near_child(name).is_some() {
            out.push((name.clone(), Arc::new(within::NearestChild::new(Arc::clone(&batch), members, binding))));
            continue;
        }
        let axis = if name.starts_with(DESCENDANTS) {
            within::Axis::Has
        } else if name.starts_with(AXIS) {
            within::Axis::Inside
        } else {
            within::Axis::Nearest
        };
        let set: BTreeSet<i64> = members.iter().copied().collect();
        let shared = match solves.iter().find(|(s, _)| *s == set) {
            Some((_, shared)) => Arc::clone(shared),
            None => {
                let shared = Arc::new(within::Solves::default());
                solves.push((set, Arc::clone(&shared)));
                shared
            }
        };
        let w = within::Within::axis(Arc::clone(&batch), axis, members, binding).sharing(shared);
        // SPIKE (S3): `RERAIL_SPIKE_PARENT_SET=child=parent`: axis `child`'s members have a parent in axis `parent`'s set.
        let parent = std::env::var("RERAIL_SPIKE_PARENT_SET").ok().and_then(|v| {
            let (c, q) = v.split_once('=')?;
            (c == name).then(|| q.to_owned())
        });
        let w = match parent.and_then(|q| sets.iter().find(|(n, _)| *n == q)) {
            Some((_, kinds)) => w.parent_in(Arc::new(within::Within::axis(Arc::clone(&batch), within::Axis::Nearest, kinds, binding))),
            None => w,
        };
        out.push((name.clone(), Arc::new(w)));
    }
    // The stored-projection spike (measurement only): the relations the program reads, but the per-node axes.
    if let Some(db) = std::env::var_os("RERAIL_SPIKE_PROJECTION") {
        let viewed: BTreeSet<&str> = views(&batch).iter().map(|(n, _)| *n).collect();
        let read: Vec<(String, Arc<dyn Source>, stored_spike::Kind)> = out
            .iter()
            .filter(|(n, _)| projection.wants(n))
            .filter_map(|(n, s)| {
                let kind = if rows_named.contains(n) { stored_spike::Kind::Rows } else if viewed.contains(n.as_str()) { stored_spike::Kind::View } else { return None };
                Some((n.clone(), Arc::clone(s), kind))
            })
            .collect();
        let keys: Vector<u32> = batch.docs.keys().collect();
        drop(_nearest);
        stored_spike::run(&db, &read, &keys);
        return out_with_within(out, &batch, binding);
    }
    // Containment (decision 0050): made per looked-up node, so a program that never reads it pays nothing.
    out_with_within(out, &batch, binding)
}

/// `out` with containment's two relations (decision 0050).
/// Containment is solved where the run is bound (a Metal run's on the device, its batch's and its tape values' in one
/// relation, decision 0431 §8; the host's where the device cannot).
fn out_with_within(mut out: Vec<(String, Arc<dyn Source>)>, batch: &Arc<Batch>, binding: crate::code_rule_dsl::facts::nearest::Binding) -> Vec<(String, Arc<dyn Source>)> {
    out.push((WITHIN.to_owned(), Arc::new(within::Within::new(Arc::clone(batch), within::Mode::Tree).bound(binding))));
    out.push((SPAN_WITHIN.to_owned(), Arc::new(within::Within::new(Arc::clone(batch), within::Mode::Span))));
    out
}

/// The planner's statistics of `source` (`stat_col`'s rows, ndv, sq and sqd per column, `sqd` by
/// document `d = id >> 32`), for a relation made at bind time rather than at ingestion: its estimate where it gives one
/// (`Source::estimated_statistics`).
pub fn statistics(source: &dyn Source) -> Vec<(String, i64, i64, i64, i64)> {
    if let Some(known) = source.estimated_statistics() {
        return known;
    }
    measured(source)
}

/// A relation's column statistics (`syntax::statistics`: rows, ndv, sq, sqd) measured over `first` rows, scaled to
/// `rows`. A key column stays a key; a column with many values (over one row in 16 distinct: node ids, strings) gains
/// values in proportion, one with few (kinds, field names) keeps them and its postings grow. `sq` keeps the postings'
/// sizes against the values, and `sqd` grows with the documents, whose postings keep their sizes.
pub fn scaled_statistics(measured: &[(String, i64, i64, i64, i64)], first: usize, rows: usize) -> Vec<(String, i64, i64, i64, i64)> {
    let r = rows as f64 / first as f64;
    let n = rows as i64;
    measured
        .iter()
        .map(|(name, m_rows, ndv, sq, sqd)| {
            if n == 0 {
                return (name.clone(), 0, 0, 0, 0);
            }
            if ndv == m_rows {
                return (name.clone(), n, n, n, n);
            }
            let ndv_scaled = if ndv * 16 > *m_rows { (*ndv as f64 * r).round() as i64 } else { *ndv }.clamp(1, n);
            let sq_scaled = (*sq as f64 * r * r * (*ndv as f64 / ndv_scaled as f64)).round() as i64;
            let sqd_scaled = (*sqd as f64 * r).round() as i64;
            (name.clone(), n, ndv_scaled, sq_scaled.max(n), sqd_scaled.max(n))
        })
        .collect()
}

/// `statistics`, measured from the rows (a source that keeps its own calls this once).
///
/// Two walks of the source (`for_rows`), no sort: the first finds the key columns (strictly increasing: every value
/// once) and whether the rows come in document order; the second counts each other column's values, over all rows
/// (ndv, and sq from each value's count) and within each document (sqd), a document's counts closed where its rows
/// end. Rows out of document order are measured by sorting (`measured_sorted`). The two give the same numbers.
pub fn measured(source: &dyn Source) -> Vec<(String, i64, i64, i64, i64)> {
    let rows = source.len();
    let names = source.columns();
    let width = names.len();
    if rows == 0 {
        return names.into_iter().map(|name| (name, 0, 0, 0, 0)).collect();
    }
    let all: Vector<usize> = (0..width).collect();
    // The first walk: each column's strictly increasing, documents' order, and column 0's run stats when non-decreasing
    // (100% of sorted `retain_cells` outputs, avoiding per-value HashMaps on col 0 completely).
    let (mut increasing, mut ordered, mut nondec0) = (vec![true; width], true, true);
    let mut last: Option<Vector<i64>> = None;
    let (mut ndv0, mut sq0, mut sqd0) = (0i64, 0i64, 0i64);
    let (mut run0, mut run_doc0, mut prev_doc0) = (0i64, 0i64, 0i64);
    source.for_rows(&all, &mut |_, row| {
        let d = rerail_blocks::located::Located::key_wide(row[0]);
        if let Some(was) = &mut last {
            ordered &= prev_doc0 <= d;
            nondec0 &= was[0] <= row[0];
            if nondec0 {
                if row[0] == was[0] {
                    run0 += 1;
                    if d == prev_doc0 {
                        run_doc0 += 1;
                    } else {
                        sqd0 += run_doc0 * run_doc0;
                        run_doc0 = 1;
                    }
                } else {
                    ndv0 += 1;
                    sq0 += run0 * run0;
                    sqd0 += run_doc0 * run_doc0;
                    run0 = 1;
                    run_doc0 = 1;
                }
            }
            for c in 0..width {
                increasing[c] &= was[c] < row[c];
            }
            was.copy_from_slice(row);
            prev_doc0 = d;
        } else {
            last = Some(row.iter().copied().collect::<rerail_blocks::vector::Vector<_>>());
            prev_doc0 = d;
            ndv0 = 1;
            run0 = 1;
            run_doc0 = 1;
        }
    });
    if nondec0 {
        sq0 += run0 * run0;
        sqd0 += run_doc0 * run_doc0;
    }
    if !ordered {
        return measured_sorted(source);
    }
    let shadow = crate::code_rule_dsl::logic::plan::sketch::shadowing();
    let key = (rows as i64, rows as i64, rows as i64, rows as i64);
    let col0_done = nondec0 && !increasing[0] && !shadow;
    let counted: Vector<usize> = (0..width).filter(|&c| !increasing[c] && !(c == 0 && col0_done)).collect();
    // The second walk, of the other columns: every value's count, and its count in the document under way.
    struct Count {
        all: rustc_hash::FxHashMap<i64, i64>,
        doc: rustc_hash::FxHashMap<i64, i64>,
        sqd: i64,
    }
    impl Count {
        fn close(&mut self) {
            self.sqd += self.doc.drain().map(|(_, n)| n * n).sum::<i64>();
        }
    }
    let mut counts: Vec<Count> = counted.iter().map(|_| Count { all: Default::default(), doc: Default::default(), sqd: 0 }).collect();
    if !counted.is_empty() {
        let mut read: Vector<usize> = rerail_blocks::vector![0];
        read.extend(counted.iter().copied().filter(|&c| c != 0));
        let at: Vector<usize> = counted.iter().map(|c| read.iter().position(|r| r == c).expect("read")).collect();
        let mut doc = None;
        source.for_rows(&read, &mut |_, row| {
            let d = rerail_blocks::located::Located::key_wide(row[0]);
            if doc != Some(d) {
                doc = Some(d);
                counts.iter_mut().for_each(Count::close);
            }
            for (count, &i) in counts.iter_mut().zip(&at) {
                *count.all.entry(row[i]).or_default() += 1;
                *count.doc.entry(row[i]).or_default() += 1;
            }
        });
        counts.iter_mut().for_each(Count::close);
    }
    let mut counts = counts.into_iter();
    names
        .into_iter()
        .enumerate()
        .map(|(c, name)| {
            if increasing[c] {
                return (name, key.0, key.1, key.2, key.3);
            }
            if c == 0 && col0_done {
                return (name, rows as i64, ndv0, sq0, sqd0);
            }
            let count = counts.next().expect("a count per counted column");
            let sq = count.all.values().map(|n| n * n).sum::<i64>();
            if shadow {
                let mut sketch = crate::code_rule_dsl::logic::plan::sketch::Sketch::default();
                let mut values: Vec<(i64, i64)> = count.all.iter().map(|(v, n)| (*v, *n)).collect();
                values.sort_unstable();
                for (v, n) in values {
                    sketch.add(v, n);
                }
                crate::code_rule_dsl::logic::plan::sketch::shadow("measured", &name, rows as i64, count.all.len() as i64, sq, &sketch);
            }
            (name, rows as i64, count.all.len() as i64, sq, count.sqd)
        })
        .collect()
}

/// `measured` by sorting each column's (value, document) pairs: for rows out of document order.
pub fn measured_sorted(source: &dyn Source) -> Vec<(String, i64, i64, i64, i64)> {
    let rows = source.len();
    // Each row's document (the first column's high half), read once for every column. Every read here is the
    // source's walk (`for_rows`): a view of a batch's documents reads each document's nodes once, where a read by
    // row locates the row in the batch first (0.9 s for a hogql run's two largest base relations, three such reads
    // a value).
    let mut docs: Vector<i64> = rerail_blocks::vector::Vector::with_capacity(rows);
    source.for_rows(&[0], &mut |_, v| docs.push(rerail_blocks::located::Located::key_wide(v[0])));
    // One sort per column by (value, document): a run of one value is its postings (ndv, and the sum of squares of
    // their lengths), and within it a run of one document is that document's (the sum of squares per document).
    source
        .columns()
        .into_iter()
        .enumerate()
        .map(|(c, name)| {
            let mut values: Vec<(i64, i64)> = Vec::with_capacity(rows);
            source.for_rows(&[c], &mut |r, v| values.push((v[0], docs[r])));
            // A key column (strictly increasing, as a node column of a relation in node order): every value once,
            // and so every (document, value) once. No sort.
            if values.windows(2).all(|w| w[0].0 < w[1].0) {
                return (name, rows as i64, rows as i64, rows as i64, rows as i64);
            }
            values.sort_unstable();
            let (mut ndv, mut sq, mut sqd) = (0i64, 0i64, 0i64);
            // The shadow's sketch, made only when a shadow is written: a sketch is a block's chunk, and one a column
            // that nothing reads took 177 MB of blocks on the data layer's 50 files (R7 against 0458).
            let mut sketch = crate::code_rule_dsl::logic::plan::sketch::shadowing().then(crate::code_rule_dsl::logic::plan::sketch::Sketch::default);
            let mut at = 0;
            while at < values.len() {
                let v = values[at].0;
                let end = at + values[at..].partition_point(|x| x.0 == v);
                if let Some(sketch) = &mut sketch {
                    sketch.add(v, (end - at) as i64);
                }
                ndv += 1;
                sq += ((end - at) * (end - at)) as i64;
                let mut d = at;
                while d < end {
                    let doc = values[d].1;
                    let de = d + values[d..end].partition_point(|x| x.1 == doc);
                    sqd += ((de - d) * (de - d)) as i64;
                    d = de;
                }
                at = end;
            }
            if let Some(sketch) = &sketch {
                crate::code_rule_dsl::logic::plan::sketch::shadow("measured", &name, rows as i64, ndv, sq, sketch);
            }
            (name, rows as i64, ndv, sq, sqd)
        })
        .collect()
}

/// Fails if a document's facts are not those its `#core:` name binds now (§4).
pub fn fresh(graph: &(impl Graph + ?Sized), documents: &[Document]) -> StoreResult<()> {
    for d in documents {
        if graph.binding(&d.core)? != Some(d.digest) {
            return Err(StoreError::Invalid(format!("stale core facts for {}", d.core)));
        }
    }
    Ok(())
}

/// Binds T's base relations over `documents` on `db`, after checking that each document's facts are
/// those its `#core:` name binds now (§4): a stale document fails the binding.
pub fn bind(modules: &Modules, db: &Connection, graph: &(impl Graph + ?Sized), documents: Vec<Document>) -> StoreResult<()> {
    fresh(graph, &documents)?;
    for (name, source) in sources(graph.store(), documents)? {
        modules.bind(db, name, source).map_err(StoreError::Database)?;
    }
    Ok(())
}

// cratify: `tests` is rerail-engine's (it mounts it)

/// A view's slot in the directory's first rows (`view_reads::ROWS`' order): the views over the nodes share the `node`
/// view's, the `Loc` views theirs.
fn slot_of(view: View) -> usize {
    match view {
        View::Node | View::Line | View::Tape | View::Core | View::Depth | View::Order => 0,
        View::Child => 1,
        View::Field => 2,
        View::Loc(place) if place.token() => 13,
        View::Loc(_) => 5,
        View::Sibling => rerail_clif::view_reads::SIBLING,
        View::Unit => 0,
        View::Op => rerail_clif::view_reads::OP,
        View::Spread => rerail_clif::view_reads::SPREAD,
        View::End => rerail_clif::view_reads::END,
        View::Text => rerail_clif::view_reads::TEXT,
    }
}


// cratify: `candidate_spike` is rerail-lang-python's (it mounts it)
// cratify: `annotation` is rerail-lang-python's (it mounts it)
// cratify: `cpython` is rerail-lang-python's (it mounts it)
// cratify: `fstring` is rerail-lang-python's (it mounts it)
pub mod tree;
// cratify: `ast_wave` is rerail-engine's (it mounts it)
// cratify: `py_families` is rerail-lang-python's (it mounts it)
// cratify: `python_core` is rerail-lang-python's (it mounts it)
// cratify: `ecma_core` is rerail-lang-ecma's (it mounts it)
// cratify: `rr_core` is rerail-logic's (it mounts it)

