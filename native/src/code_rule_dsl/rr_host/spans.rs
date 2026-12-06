//! A finding's span, read after the run from the file it is in: the byte range of the node or position its `at` names,
//! and their lines and byte columns as the JSON path gives a violation's (`lines::LineTable`, 0-based).
//!
//! A run numbers a file's nodes and positions in its projection (`syntax::Projected`, `core.rerail`'s shape, every
//! node: a policy's run is never narrowed by anchors, which only a phase whose exports hold no node is). The file is
//! parsed again here and projected the same way, so a node id's low bits name the same node. Nothing is added to the
//! run itself. Where that cannot name the place (a comment or match span the run made, a guest's node, a file whose
//! tree has errors and whose positions a run may have withheld), the finding's column the run read (its row's `col`)
//! places it: the span is that position, empty. With no column (0: a `@place`, a file's error), it is the finding's
//! line's text; a node whose start is not on the finding's line is not taken either.

use crate::code_rule_dsl::facts::core::{self, Built, Facts, Source};
use crate::code_rule_dsl::facts::vtab::syntax::{Dialect, Projected, Shape};
use crate::code_rule_dsl::language::{Family, GrammarDialect, adapter::pack as language_pack};
use crate::code_rule_dsl::lines::{LineTable, Span};
use crate::code_rule_dsl::suppress::Suppress;
use crate::code_rule_dsl::tape::{TapeDoc, Text};
use ast_grep_core::AstGrep;
use std::path::Path;
use std::sync::Arc;

/// A file's tree as a run projects it, with its lines as the run counts them (the projection's own).
pub struct FileSpans {
    facts: Arc<Facts>,
    projected: Projected,
    /// Whether the tree has errors: a run may withhold such a file's tree, and with it its token positions.
    errors: bool,
    /// The tree the facts were read off, kept (decision 0106), and its dialect: what a linter's suppression comments
    /// are read from (`suppresses`). None for a file read as text.
    tree: Option<Tree>,
}

/// A file's tree as the facts were read off it, and its grammar's dialect.
type Tree = (AstGrep<TapeDoc>, GrammarDialect);

impl FileSpans {
    /// The file at `path` under `root`, parsed as `label`'s dialect (`None`: read as text, as a run reads a file of
    /// no grammar of its own); `None` where it cannot be read.
    pub fn read(root: &Path, path: &str, label: Option<&str>) -> Option<FileSpans> {
        let source = Arc::new(Text::from(std::fs::read_to_string(root.join(path)).ok()?));
        let parsed = label.and_then(|label| parse(label, &source));
        let (facts, dialect, tree) = match parsed {
            Some((facts, dialect, tree)) => (facts, Some(dialect), tree),
            None => (Arc::new(core::text(Arc::clone(&source))), None, None),
        };
        let mut projected = Projected::new(0, Arc::clone(&facts), dialect.as_ref(), Shape::Core, false, None);
        // A run that reads `end_point` numbers each node's end after the lines; no other position follows them.
        let nodes = projected.len();
        if let Some(extra) = projected.extra.as_mut() {
            extra.ends = nodes;
        }
        let errors = facts.alone(|f| f.syntax_errors());
        Some(FileSpans { facts, projected, errors, tree })
    }

    /// The span of the finding at line `line` (1-based; 0 for the file as a whole) and byte column `col` (the run's,
    /// 0 for none) whose `at` is the file's node or position `node` (`doc << 32 | low`), or no node of the file.
    pub fn span(&self, node: Option<i64>, line: i64, col: i64) -> Option<Span> {
        node.and_then(|value| self.at((value & 0xffff_ffff) as u32, line)).or_else(|| self.column(line, col)).or_else(|| self.line(line))
    }

    /// The empty span at byte column `col` (0-based, past 0) of line `line` (1-based), within the line's text.
    fn column(&self, line: i64, col: i64) -> Option<Span> {
        let (Ok(l @ 1..), Ok(c @ 1..)) = (usize::try_from(line), usize::try_from(col)) else { return None };
        let lines = self.lines();
        if l > lines.count() {
            return None;
        }
        let [start, end] = lines.text_of(l, self.facts.source.as_bytes());
        let at = start as usize + c;
        (at <= end as usize).then(|| lines.span(at, at))
    }

    /// Whether `suppress` silences a finding of code `code` at `span`: the linters' comments it names, read as the
    /// file's language's adapter reads them for a JSON rule's violation (`violations::suppresses`), at the span's start.
    /// Never in a file read as text.
    pub fn suppresses(&self, code: &str, suppress: &Suppress, span: &Span) -> bool {
        let Some((tree, dialect)) = &self.tree else { return false };
        let pack = language_pack::pack(Family::of(*dialect));
        let (start, end) = (span.start_byte, span.end_byte);
        language_pack::suppresses(pack, code, suppress, &tree.root(), &self.facts.source, self.lines(), start..end, (start, end))
    }

    /// The file's lines as the run counts them: the facts' (`Facts::lines`, the one definition of a place, decision
    /// 0612), which the projection's places read too.
    fn lines(&self) -> &LineTable {
        &self.facts.lines
    }

    /// Node or position `low`'s span, where it starts on line `line`.
    fn at(&self, low: u32, line: i64) -> Option<Span> {
        let p = &self.projected;
        let local = p.local_of(low).filter(|&local| local < p.locs())?;
        if local >= p.len() && self.errors {
            return None;
        }
        let [start, end] = p.span(local);
        (self.lines().line(start as usize) as i64 + 1 == line).then(|| self.lines().span(start as usize, end as usize))
    }

    /// Line `line`'s text, before its terminator; the file's start for line 0.
    fn line(&self, line: i64) -> Option<Span> {
        let lines = self.lines();
        let [start, end] = match usize::try_from(line) {
            Ok(0) => [0, 0],
            Ok(l) if l <= lines.count() => lines.text_of(l, self.facts.source.as_bytes()),
            _ => return None,
        };
        Some(lines.span(start as usize, end as usize))
    }
}

/// `source` parsed as `label`'s dialect, the dialect, and the tree the facts were read off with its grammar's dialect;
/// `None` where it does not parse within the parser's limits.
fn parse(label: &str, source: &Arc<Text>) -> Option<(Arc<Facts>, Dialect, Option<Tree>)> {
    let Ok((Built::Facts(facts), tape)) = core::build_with_tape(&Source { language: label.to_owned(), source: Arc::clone(source) }, true) else { return None };
    let dialect = Dialect::new(facts.tag).ok()?;
    let tree = tape.map(|tape| {
        let grammar = tape.grammar().dialect();
        (AstGrep::doc(tape), grammar)
    });
    Some((Arc::new(facts), dialect, tree))
}
