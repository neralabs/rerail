//! A finding's span, read after the run from the file it is in: the byte range of the node or position its `at` names,
//! and their lines and byte columns as the JSON path gives a violation's (`lines::LineTable`, 0-based).
//!
//! A run numbers a file's nodes and positions in its projection (`syntax::Projected`, `core.rerail`'s shape, every
//! node: a policy's run is never narrowed by anchors, which only a phase whose exports hold no node is). The file is
//! parsed again here and projected the same way, so a node id's low bits name the same node. A guest's node (code a
//! file holds in another grammar: a Vue `<script>`, a Blade view's PHP) is read in its guest made again over the file
//! as the run made it, from what the run recorded of it (`guests::Recording`, decision 0725), and placed in the file
//! as the run placed it. Nothing is added to the run itself. Where that cannot name the place exactly (a `@place`, a
//! comment or match span, a guest the run did not record, a file whose tree has errors and whose positions a run may
//! have withheld), the span is the finding's line's text (`placed` says it is not the `at`'s own); a node whose start
//! is not on the finding's line is not taken either. The findings start such a span at the column the run gave its
//! `at` (`at_column`, decision 0726).
//!
//! The suppressions stage reads a file this way too, during the run (`suppressions`). While a `Shared` lives, it keeps
//! the spans of the findings in each file it reads (`FileSpans::share`), and the findings take theirs from there
//! (`shared`): a file is parsed once for both.

use crate::code_rule_dsl::facts::core::{self, Built, Facts, Source};
use crate::code_rule_dsl::facts::vtab::syntax::core_rr::Lines;
use crate::code_rule_dsl::facts::vtab::syntax::{Dialect, Document, Placement, Projected, Shape};
use crate::code_rule_dsl::logic::plan::corpus::{guests::{self, GuestDoc}, texts};
use crate::code_rule_dsl::lines::Span;
use crate::code_rule_dsl::tape::TapeDoc;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

/// A finding's span, and whether it is its `at`'s own (else its line's text).
pub type Placed = (Span, bool);

/// The spans of findings a request's run read, by file (its path), then the dialect it was read as (`None`: as text),
/// the finding's `at` (a node of the file's, as `span` takes it) and its line.
type Known = HashMap<String, HashMap<(Option<&'static str>, Option<i64>, i64), Option<Placed>>>;

thread_local! {
    static SHARED: RefCell<Option<Known>> = const { RefCell::new(None) };
}

/// While it lives, the spans of the findings in each file the suppressions stage reads are kept, and the findings take
/// theirs from them: one request's run and its findings (`run::run`). Its spans go with it. Entered within another,
/// the outer one keeps them. It stays on the thread that entered it, whose spans it holds.
#[must_use = "the spans are kept only while the guard lives"]
pub struct Shared {
    outer: bool,
    thread: std::marker::PhantomData<*const ()>,
}

impl Shared {
    pub fn enter() -> Shared {
        SHARED.with(|shared| {
            let mut shared = shared.borrow_mut();
            let outer = shared.is_none();
            if outer {
                *shared = Some(Known::new());
            }
            Shared { outer, thread: std::marker::PhantomData }
        })
    }
}

impl Drop for Shared {
    fn drop(&mut self) {
        if self.outer {
            SHARED.with(|shared| *shared.borrow_mut() = None);
        }
    }
}

/// The span `FileSpans::share` kept of the finding at `node` and `line` of the file at `path`, read as `label`, as
/// `placed` gives it; `None` where none was kept (no `Shared`, or a file or finding the suppressions stage did not read).
pub fn shared(path: &str, label: Option<&'static str>, node: Option<i64>, line: i64) -> Option<Option<Placed>> {
    SHARED.with(|shared| shared.borrow().as_ref()?.get(path)?.get(&(label, node, line)).copied())
}

/// Line span `line` (a finding's line's text, `placed`) from byte column `col` of its line on: where the run's column
/// of the finding's `at` is known and the file's tree names no node there (a `match` group's span). `None` for a
/// column past the line's end.
pub fn at_column(line: Span, col: usize) -> Option<Span> {
    (line.start_line == line.end_line && line.start_column + col <= line.end_column)
        .then(|| Span { start_byte: line.start_byte + col, start_column: line.start_column + col, ..line })
}

/// A file's tree as a run projects it, with its lines as the run counts them (the projection's own).
pub struct FileSpans {
    facts: Arc<Facts>,
    projected: Projected,
    /// Whether the tree has errors: a run may withhold such a file's tree, and with it its token positions.
    errors: bool,
    /// The file's tree as the matchers read it (`read_with_tree`), from the same parse.
    tree: Option<TapeDoc>,
    /// The dialect the file was parsed in, which names its nodes' kinds; `None` for a file read as text.
    dialect: Option<Dialect>,
    /// The file's path as the run names it: its guests are made again over it (`add_guest`).
    path: String,
    /// The guest documents of the file whose nodes a finding or a fix names, by key, each made again as the run made
    /// it (decision 0725); `None` for one that is not made again.
    guests: HashMap<u32, Option<GuestSpans>>,
}

impl FileSpans {
    /// The file at `path` under `root`, parsed as `label`'s dialect (`None`: read as text, as a run reads a file of
    /// no grammar of its own), its text decoded as the run decodes it (`texts::decode`); `None` where it cannot be
    /// read.
    pub fn read(root: &Path, path: &str, label: Option<&str>) -> Option<FileSpans> {
        Self::read_as(root, path, label, false)
    }

    /// `read`, keeping the file's tree as the matchers read it (`tree`): its document's own, no guest's.
    pub fn read_with_tree(root: &Path, path: &str, label: Option<&str>) -> Option<FileSpans> {
        Self::read_as(root, path, label, true)
    }

    fn read_as(root: &Path, path: &str, label: Option<&str>, keep: bool) -> Option<FileSpans> {
        let source = Arc::new(texts::decode(std::fs::read(root.join(path)).ok()?));
        let parsed = label.and_then(|label| parse(label, &source, keep));
        let (facts, dialect, tree) = match parsed {
            Some((facts, dialect, tree)) => (facts, Some(dialect), tree),
            None => (Arc::new(core::text(Arc::clone(&source))), None, None),
        };
        let mut projected = Projected::new(0, Arc::clone(&facts), dialect.as_ref(), Shape::Core, false, None);
        // A run that reads `end_point` numbers each node's end after the lines; no other position follows them.
        if let Some(extra) = projected.extra.as_mut() {
            extra.ends = projected.core.len() as u32;
        }
        let errors = !facts.errors().is_empty();
        Some(FileSpans { facts, projected, errors, tree, dialect, path: path.to_owned(), guests: HashMap::new() })
    }

    /// Guest document `key` of the file, made again from `chain` (the guests from the file to it, outermost first,
    /// `guests::Recording::chain`), so its nodes' spans are read in the file (`range`, `siblings`).
    pub fn add_guest(&mut self, key: i64, chain: &[(i64, GuestDoc)]) {
        let Ok(key) = u32::try_from(key) else { return };
        if !self.guests.contains_key(&key) {
            let made = self.host(chain).and_then(|host| guests::remake(host, chain, Shape::Core).ok().flatten());
            self.guests.insert(key, made.and_then(GuestSpans::of));
        }
    }

    /// The file as the run's document whose guests `chain` names, under the key the run gave it; none for a file read
    /// as text, which has none.
    fn host(&self, chain: &[(i64, GuestDoc)]) -> Option<Document> {
        let key = u32::try_from(chain.first()?.1.at >> 32).ok().filter(|_| self.dialect.is_some())?;
        let (facts, path) = (Arc::clone(&self.facts), self.path.clone());
        Some(Document { key, core: format!("/c#core:{path}"), path, digest: core::digest(&facts), facts, guest: None, module: None, tape: None })
    }

    /// The guest document of the file node or position `value` is in (decision 0725): `Some(None)` for one not made
    /// again; `None` for a node of the file's own tree.
    fn guest(&self, value: i64) -> Option<Option<&GuestSpans>> {
        self.guests.get(&((value >> 32) as u32)).map(Option::as_ref)
    }

    /// The file's tree as the matchers read it, where `read_with_tree` read one (a file of no grammar has none).
    pub fn tree(&self) -> Option<&TapeDoc> {
        self.tree.as_ref()
    }

    /// The byte where line `line` (1-based, as the run counts lines) starts.
    pub fn line_start(&self, line: i64) -> Option<usize> {
        let lines = self.lines()?;
        let line = usize::try_from(line).ok().filter(|&l| l >= 1 && l <= lines.count())?;
        Some(lines.span(line)[0] as usize)
    }

    /// The named children (comments among them) of the parent of the file's node `node` (`doc << 32 | low`, a node of
    /// one of its guests too), each as its bytes in the file, the node's index among them, and the parent's kind;
    /// `None` for a position that is no node, and the root.
    pub fn siblings(&self, node: i64) -> Option<(Vec<[usize; 2]>, usize, &'static str)> {
        match self.guest(node) {
            Some(guest) => guest?.siblings(node),
            None => siblings(&self.facts, &self.projected, self.dialect.as_ref(), node, |span| span),
        }
    }

    /// The span of the finding at line `line` (1-based; 0 for the file as a whole) whose `at` is the file's node or
    /// position `node` (`doc << 32 | low`, a node of one of its guests too), or no node of the file.
    pub fn span(&self, node: Option<i64>, line: i64) -> Option<Span> {
        self.placed(node, line).map(|(span, _)| span)
    }

    /// `span`, and whether it is the node's own (else the line's text).
    pub fn placed(&self, node: Option<i64>, line: i64) -> Option<Placed> {
        node.and_then(|value| self.at(value, line)).map(|span| (span, true)).or_else(|| self.line(line).map(|span| (span, false)))
    }

    /// Keeps the span of each finding at `places` (its `at` and line, as `span` takes them) of this file, the one at
    /// `path` read as `label`, for the findings to take (`shared`) while a `Shared` lives; nothing without one.
    pub fn share(&self, path: &str, label: Option<&'static str>, places: &[(Option<i64>, i64)]) {
        SHARED.with(|shared| {
            let mut shared = shared.borrow_mut();
            let Some(known) = shared.as_mut() else { return };
            let file = known.entry(path.to_owned()).or_default();
            for &(node, line) in places {
                file.entry((label, node, line)).or_insert_with(|| self.placed(node, line));
            }
        });
    }

    /// The span of the file's node or position `node` (`doc << 32 | low`), wherever it starts; `None` where the
    /// projection cannot name it exactly.
    pub fn node_span(&self, node: i64) -> Option<Span> {
        let [start, end] = self.range(node)?;
        Some(self.bytes(start as usize, end as usize))
    }

    /// The file's lines as the run counts them: the projection's (`Shape::Core` always has them).
    fn lines(&self) -> Option<&Lines> {
        self.projected.extra.as_ref().map(|extra| extra.lines())
    }

    /// Node or position `value`'s bytes (`doc << 32 | low`; a guest's, where the guest is made again, in the file);
    /// none where the run may have withheld the position.
    pub fn range(&self, value: i64) -> Option<[u32; 2]> {
        if let Some(guest) = self.guest(value) {
            return guest?.range(value);
        }
        projected_range(&self.projected, self.errors, value)
    }

    /// The file's text.
    pub fn source(&self) -> &str {
        &self.facts.source
    }

    /// The span of the file's bytes from `start` to `end`.
    pub fn bytes(&self, start: usize, end: usize) -> Span {
        self.facts.lines.span(start, end)
    }

    /// Node or position `value`'s span, where it starts on line `line`. A run numbers a finding's line as the tape
    /// does (at `\n`) or, for the ECMAScript names a rule reads through its line tables, by the file's own terminators
    /// (U+2028 and U+2029 end a line too), as the span counts them: a node starting on either is the finding's.
    fn at(&self, value: i64, line: i64) -> Option<Span> {
        let [start, end] = self.range(value)?;
        let span = self.bytes(start as usize, end as usize);
        let tape = i64::from(self.lines()?.line(start));
        (tape == line || i64::try_from(span.start_line).ok()? + 1 == line).then_some(span)
    }

    /// Line `line`'s text, before its terminator; the file's start for line 0.
    fn line(&self, line: i64) -> Option<Span> {
        let lines = self.lines()?;
        let [start, end] = match usize::try_from(line) {
            Ok(0) => [0, 0],
            Ok(l) if l <= lines.count() => lines.span(l),
            _ => return None,
        };
        Some(self.facts.lines.span(start as usize, end as usize))
    }
}

/// Node or position `value`'s bytes in `p`'s document (its low 32 bits name it); none where the run may have withheld
/// the position (the tree has `errors`, and it is no node).
fn projected_range(p: &Projected, errors: bool, value: i64) -> Option<[u32; 2]> {
    let local = p.local_of((value & 0xffff_ffff) as u32).filter(|&local| local < p.locs())?;
    if local >= p.len() && errors {
        return None;
    }
    Some(p.span(local))
}

/// The named children (comments among them) of the parent of node `node` of `p`'s document (`facts`), each as its
/// bytes `place` puts in the file, the node's index among them, and the parent's kind in `dialect`.
fn siblings(facts: &Facts, p: &Projected, dialect: Option<&Dialect>, node: i64, place: impl Fn([u32; 2]) -> [u32; 2]) -> Option<(Vec<[usize; 2]>, usize, &'static str)> {
    let local = p.local_of((node & 0xffff_ffff) as u32).filter(|&local| local < p.len())?;
    let id = p.core[local as usize];
    let parent = facts.parent(id)?;
    let named: Vec<u32> = facts.children(parent).into_iter().filter(|&c| facts.named(c)).collect();
    let at = named.iter().position(|&c| c == id)?;
    let bytes = named.iter().map(|&c| place([facts.start(c), facts.end(c)]).map(|b| b as usize)).collect();
    Some((bytes, at, dialect.map_or("", |d| d.name(facts, parent))))
}

/// A guest document of a file made again as the run made it (decision 0725): its tree, projected as the run projected
/// it, and where its bytes stand in the file (`Guest::in_file`).
struct GuestSpans {
    facts: Arc<Facts>,
    projected: Projected,
    errors: bool,
    dialect: Dialect,
    place: Placement,
}

impl GuestSpans {
    fn of(doc: Document) -> Option<GuestSpans> {
        let guest = doc.guest.as_deref()?;
        let dialect = Dialect::new(doc.facts.tag).ok()?;
        let lines = Arc::new(Lines::new("", false));
        let mut projected = Projected::new(doc.key, Arc::clone(&doc.facts), Some(&dialect), Shape::Core, false, Some((guest, lines)));
        if let Some(extra) = projected.extra.as_mut() {
            extra.ends = projected.core.len() as u32;
        }
        Some(GuestSpans { errors: !doc.facts.errors().is_empty(), place: guest.in_file.clone(), projected, facts: Arc::clone(&doc.facts), dialect })
    }

    /// Node or position `value`'s bytes in the file.
    fn range(&self, value: i64) -> Option<[u32; 2]> {
        projected_range(&self.projected, self.errors, value).map(|span| self.place.host(span))
    }

    fn siblings(&self, node: i64) -> Option<(Vec<[usize; 2]>, usize, &'static str)> {
        siblings(&self.facts, &self.projected, Some(&self.dialect), node, |span| self.place.host(span))
    }
}

/// `source` parsed as `label`'s dialect, the dialect, and with `keep` the tree the matchers read; `None` where it does
/// not parse within the parser's limits. Kept for the process by the text, the dialect and `keep`: a resident session's
/// every check reads again each file its findings are in (the suppressions stage, then the findings' spans), most of
/// them unchanged, and parsed them at every check (0.1 s of the three TypeScript-tree packs' check, decision 0728).
fn parse(label: &str, source: &Arc<String>, keep: bool) -> Option<(Arc<Facts>, Dialect, Option<TapeDoc>)> {
    use sha2::Digest as _;
    type Kept = HashMap<(String, bool, [u8; 32]), (Arc<Facts>, Option<TapeDoc>)>;
    static KEPT: std::sync::LazyLock<std::sync::Mutex<Kept>> = std::sync::LazyLock::new(Default::default);
    let key = (label.to_owned(), keep, sha2::Sha256::digest(source.as_bytes()).into());
    let found = KEPT.lock().expect("the findings' files").get(&key).cloned();
    let (facts, tree) = match found {
        Some(found) => found,
        None => {
            let Ok((Built::Facts(facts), tree)) = core::build_with_tape(&Source { language: label.to_owned(), source: Arc::clone(source) }, keep) else { return None };
            let made = (Arc::new(facts), tree);
            let mut kept = KEPT.lock().expect("the findings' files");
            if kept.len() >= 1024 {
                kept.clear();
            }
            kept.insert(key, made.clone());
            made
        }
    };
    let dialect = Dialect::new(facts.tag).ok()?;
    Some((facts, dialect, tree))
}
