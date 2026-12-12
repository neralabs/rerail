//! A finding's fix, as `runRr` hands it (decision 0720): the rows of each fix edit's relation (`lower::fixes`), read
//! from the run's outputs, and the first fix of a finding (by its `fix` line) whose edits compose: the edits of every
//! rule of the fix that has rows for the finding (a rule's only where each of its edits has one), as core.rerail's
//! rules derive a fix's edits, each edit's text filled from the file and the edits composed into one replacement, as a
//! JSON rule's violation carries its fix: `{span, text}`.
//!
//! Each edit is placed as core.rerail's "edits" says the applier places it:
//! - `replace` puts its text in place of the target's bytes;
//! - `delete` takes the target's bytes, and in a list one separator with them: the comma after it and the space up to
//!   the next item, or for the last item the comma before it and the space after the item before; a target alone on
//!   its lines (only blanks before it on its first line and after it on its last) takes its whole lines;
//! - `insert_before` and `insert_after` put their text beside the target: in a list with a separator (`text, ` before,
//!   `, text` after), beside a target alone on its lines on a line of its own at the target's indentation, else
//!   right before or after it.
//!
//! A list is a node's parent whose named children are separated by commas, or whose kind is a list's (`LISTS`), where
//! one child shows no comma. A span target (a token, a regex group) is in no list. A replaced or inserted text is
//! reindented to where it lands, as ast-grep's fix does: a node's source put in for a placeholder loses, on its lines
//! after the first, the indentation of the line it starts on, and the text's lines after its first take the
//! indentation of the line the target starts on (an empty line stays empty). It is padded as the applier pads it:
//! where it would start or end with an identifier character beside one outside the edit, a space goes between. Two
//! edits that are the same are one; a fix whose edits overlap (two texts for one node among them) or reach another
//! file is not offered.

use super::spans::FileSpans;
use crate::code_rule_dsl::logic::plan::corpus::guests::Recording;
use crate::code_rule_dsl::logic::plan::output::{self, Node, Outputs, Row};
use crate::code_rule_dsl::logic::rr::lower::fixes::{HEAD, Kind, Part, TARGET_AT, is_fix_edit, template_parts};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

/// The kinds of node whose children are a comma-separated list, where a list of one child shows no comma: argument
/// and parameter lists, arrays, objects, import and export lists, type argument and parameter lists, and Python's
/// lists, tuples, dicts and sets.
const LISTS: [&str; 16] = [
    "arguments", "formal_parameters", "array", "object", "named_imports", "export_clause", "type_arguments", "type_parameters",
    "argument_list", "parameters", "list", "tuple", "dictionary", "set", "object_pattern", "array_pattern",
];

/// A value of a fix edit's row, as an edit reads it: a text, a number, or a node or position of a file of the run (its
/// path and value).
#[derive(Clone, Debug, PartialEq)]
enum Cell {
    Text(String),
    Int(i64),
    Node(String, i64),
    Other,
}

/// Where a span target is, as the run gives it: its line, its byte column and its text.
type SpanAt = (i64, i64, String);

/// One edit of one fix of a finding: which fix, rule and edit it is, the rule's count of edits, what it does, its
/// text's pieces, its target (and where it is, for a span) and its placeholders' values by name.
#[derive(Debug, PartialEq)]
pub struct Edit {
    fix: i64,
    rule: i64,
    edit: i64,
    edits: i64,
    kind: Kind,
    parts: Vec<Part>,
    target: Cell,
    span: Option<SpanAt>,
    holes: Vec<(String, Cell)>,
}

impl Edit {
    /// The node values its target and its placeholders name.
    pub fn nodes(&self) -> impl Iterator<Item = i64> + '_ {
        std::iter::once(&self.target).chain(self.holes.iter().map(|(_, cell)| cell)).filter_map(|cell| match cell {
            Cell::Node(_, value) => Some(*value),
            _ => None,
        })
    }
}

/// A finding's policy, violation, path and `at`, as its JSON holds them: a node's value names it within its file.
type FindingKey = (String, String, String, String);

/// An edit, with the violation's other columns by name, which tell findings at one place apart.
type ColumnsEdit = (Vec<(String, Value)>, Edit);

/// The fix edits of a run, by the finding each fixes.
#[derive(Default)]
pub struct Edits {
    by_at: HashMap<FindingKey, Vec<ColumnsEdit>>,
}

/// A row's value as a finding's JSON holds it (`tools::diagnostic`): a text, a number, a node's value, or null.
fn json_of(row: &Row<'_>, c: usize) -> Value {
    match row.get(c) {
        output::Value::Text(t) => json!(t),
        output::Value::Int(n) => json!(n),
        output::Value::Node(_) => json!(row.raw(c)),
        v @ output::Value::Path { .. } => json!(v.to_string()),
        output::Value::Null => Value::Null,
    }
}

/// The path of the file a row's node or place `at` column `c` names (a guest's node, its file's as `made` recorded
/// it); "" for no file's (a tool call's id).
fn path_of(row: &Row<'_>, c: usize, made: &Recording) -> String {
    match row.get(c) {
        output::Value::Node(Node::Of { path: Some(path), .. } | Node::Place { path, .. }) => path.to_owned(),
        output::Value::Node(Node::Guest { doc, .. }) => made.chain(doc).map(|(path, _)| path).unwrap_or_default(),
        _ => String::new(),
    }
}

/// A row's value as an edit reads it: a guest's node is its file's (decision 0725), where `made` recorded the guest.
fn cell_of(row: &Row<'_>, c: usize, made: &Recording) -> Cell {
    match row.get(c) {
        output::Value::Text(t) => Cell::Text(t.to_owned()),
        output::Value::Int(n) => Cell::Int(n),
        output::Value::Node(Node::Of { path: Some(path), value, .. }) => Cell::Node(path.to_owned(), value),
        output::Value::Node(Node::Guest { doc, .. }) => made.chain(doc).map_or(Cell::Other, |(path, _)| Cell::Node(path, row.raw(c))),
        _ => Cell::Other,
    }
}

/// A span target's line, column and text, in the row's columns from `c`; `None` for a node target's (line -1).
fn span_at(row: &Row<'_>, c: usize) -> Option<SpanAt> {
    let line = row.get(c).int().filter(|&line| line >= 0)?;
    Some((line, row.get(c + 1).int()?, row.get(c + 2).text()?.to_owned()))
}

/// The comma-joined names in column `c` of `row`.
fn names(row: &Row<'_>, c: usize) -> Vec<String> {
    row.get(c).text().unwrap_or_default().split(',').filter(|name| !name.is_empty()).map(str::to_owned).collect()
}

impl Edits {
    /// The fix edits in the run's output directories `dirs`; the guests the run made recorded in `made`.
    pub fn read(dirs: &[PathBuf], made: &Recording) -> Result<Edits, String> {
        let mut edits = Edits::default();
        for dir in dirs {
            let outputs = Outputs::open(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            for rel in outputs.names().into_iter().filter(|rel| is_fix_edit(rel)) {
                outputs.rows(rel).iter().for_each(|row| edits.add(row, made));
            }
        }
        Ok(edits)
    }

    /// One row of a fix edit's relation (`HEAD`, the violation's columns, the target and where it is, the
    /// placeholders); a row of another shape is no edit.
    fn add(&mut self, row: &Row<'_>, made: &Recording) {
        let (columns, holes) = (names(row, 7), names(row, 8));
        let at = HEAD.len();
        let target = at + columns.len();
        let (Some(policy), Some(violation), Some(template), Some(kind)) = (row.get(0).text(), row.get(1).text(), row.get(6).text(), row.get(9).text().and_then(Kind::named)) else { return };
        let Some(parts) = template_parts(template).filter(|_| row.len() == target + 1 + TARGET_AT + holes.len() && !columns.is_empty()) else { return };
        let int = |c: usize| row.get(c).int().unwrap_or(-1);
        let edit = Edit {
            fix: int(2), rule: int(3), edit: int(4), edits: int(5), kind, parts,
            target: cell_of(row, target, made),
            span: span_at(row, target + 1),
            holes: holes.iter().enumerate().map(|(k, hole)| (hole.clone(), cell_of(row, target + 1 + TARGET_AT + k, made))).collect(),
        };
        let others = columns.iter().enumerate().skip(1).map(|(k, name)| (name.clone(), json_of(row, at + k))).collect();
        let key = (policy.to_owned(), violation.to_owned(), path_of(row, at, made), json_of(row, at).to_string());
        self.by_at.entry(key).or_default().push((others, edit));
    }

    /// The fixes that may fix finding `d` (`tools::diagnostic`'s JSON), in the order of their `fix` lines: each the
    /// edits of every rule of it that has rows for the finding, as rules derive rows (core.rerail, "edits"), a rule's
    /// only where each of its edits has one.
    pub fn of(&self, d: &Value) -> Vec<Vec<&Edit>> {
        let text = |key: &str| d[key].as_str().unwrap_or_default().to_owned();
        let key = (text("policy"), text("clause"), text("path"), d["at"].to_string());
        let agrees = |others: &[(String, Value)]| others.iter().all(|(name, value)| d["parameters"].get(name).is_none_or(|given| given.is_null() || given == value));
        let mut fixes: BTreeMap<i64, Vec<&Edit>> = BTreeMap::new();
        for (_, edit) in self.by_at.get(&key).into_iter().flatten().filter(|(others, _)| agrees(others)) {
            fixes.entry(edit.fix).or_default().push(edit);
        }
        fixes.into_values().filter_map(whole_rules).collect()
    }
}

/// One fix's `edits`, each once, in the order of their rules and edits, less those of a rule some edit of which has no
/// row; `None` where none is left.
fn whole_rules(edits: Vec<&Edit>) -> Option<Vec<&Edit>> {
    let mut unique: Vec<&Edit> = Vec::with_capacity(edits.len());
    for edit in edits {
        if !unique.contains(&edit) {
            unique.push(edit);
        }
    }
    let whole = |rule: i64, count: i64| (0..count).all(|k| unique.iter().any(|edit| edit.rule == rule && edit.edit == k));
    let mut kept: Vec<&Edit> = unique.iter().copied().filter(|edit| whole(edit.rule, edit.edits)).collect();
    kept.sort_by_key(|edit| (edit.rule, edit.edit));
    (!kept.is_empty()).then_some(kept)
}

/// The fix `edits` make in `file`, the finding's at `path`, as one replacement `{span, text}`: none where an edit's
/// target or a placeholder's node is elsewhere, or two edits overlap.
pub fn compose(file: &FileSpans, path: &str, edits: &[&Edit]) -> Option<Value> {
    let mut replaced = edits.iter().map(|edit| placed(file, path, edit)).collect::<Option<Vec<(usize, usize, String)>>>()?;
    replaced.sort_by_key(|(start, end, _)| (*start, *end));
    replaced.dedup();
    let (start, end) = (replaced.first()?.0, replaced.iter().map(|(_, end, _)| *end).max()?);
    let mut text = String::new();
    let mut at = start;
    for (from, to, with) in replaced {
        text.push_str(file.source().get(at..from)?);
        text.push_str(&with);
        at = to;
    }
    text.push_str(file.source().get(at..end)?);
    Some(json!({"span": file.bytes(start, end), "text": text}))
}

/// The bytes an edit takes in `file` and the text it puts there (the module doc); none where its target or a
/// placeholder's node is not one of `file`'s (at `path`) that the run's tree holds.
fn placed(file: &FileSpans, path: &str, edit: &Edit) -> Option<(usize, usize, String)> {
    let [start, end] = target_range(file, path, edit)?;
    let text = filled(file, path, edit, start)?;
    let source = file.source();
    Some(match edit.kind {
        Kind::Replace => (start, end, padded(source, start, end, text)),
        Kind::Delete => {
            let [start, end] = deleted(file, edit, start, end);
            (start, end, String::new())
        }
        Kind::InsertBefore => (start, start, inserted(file, edit, [start, end], text)),
        Kind::InsertAfter => (end, end, inserted(file, edit, [start, end], text)),
    })
}

/// An edit's text with its placeholders filled, reindented to the line of `start`, where its target starts (the
/// module doc).
fn filled(file: &FileSpans, path: &str, edit: &Edit, start: usize) -> Option<String> {
    let mut text = String::new();
    for part in &edit.parts {
        match part {
            Part::Text(t) => text.push_str(t),
            Part::Hole(name) => text.push_str(&hole_text(file, path, edit.holes.iter().find(|(hole, _)| hole == name).map(|(_, cell)| cell)?)?),
        }
    }
    Some(indented(&text, line_indent(file.source(), start)))
}

/// The blanks that start the line of `source` holding byte `at`.
fn line_indent(source: &str, at: usize) -> &str {
    let line = &source[source[..at].rfind('\n').map_or(0, |i| i + 1)..];
    &line[..line.len() - line.trim_start_matches([' ', '\t']).len()]
}

/// `text` with `indent` before each of its lines after the first that is not empty.
fn indented(text: &str, indent: &str) -> String {
    let mut lines = text.split('\n');
    let first = lines.next().unwrap_or_default().to_owned();
    lines.fold(first, |out, line| if line.is_empty() { format!("{out}\n") } else { format!("{out}\n{indent}{line}") })
}

/// `text` with each of its lines after the first less up to `width` blanks at its start.
fn dedented(text: &str, width: usize) -> String {
    let mut lines = text.split('\n');
    let first = lines.next().unwrap_or_default().to_owned();
    lines.fold(first, |out, line| {
        let blanks = line.len() - line.trim_start_matches([' ', '\t']).len();
        format!("{out}\n{}", &line[blanks.min(width)..])
    })
}

/// The bytes of an edit's target in `file`, at `path`: a node's from the tree, a span's from its line, column and
/// text, which the file must hold there.
fn target_range(file: &FileSpans, path: &str, edit: &Edit) -> Option<[usize; 2]> {
    let Some((line, col, text)) = &edit.span else { return node_range(file, path, &edit.target) };
    if matches!(&edit.target, Cell::Node(at, _) if at != path) {
        return None;
    }
    let start = file.line_start(*line)? + usize::try_from(*col).ok()?;
    let end = start + text.len();
    (file.source().get(start..end)? == text).then_some([start, end])
}

/// The bytes of node `cell` in `file`, at `path`.
fn node_range(file: &FileSpans, path: &str, cell: &Cell) -> Option<[usize; 2]> {
    let Cell::Node(at, value) = cell else { return None };
    let [start, end] = file.range(*value).filter(|_| at == path)?;
    Some([start as usize, end as usize])
}

/// A placeholder's text: a node's source (its lines after the first less its first line's indentation), a symbol, a
/// number.
fn hole_text(file: &FileSpans, path: &str, cell: &Cell) -> Option<String> {
    match cell {
        Cell::Text(t) => Some(t.clone()),
        Cell::Int(n) => Some(n.to_string()),
        Cell::Node(..) => {
            let [start, end] = node_range(file, path, cell)?;
            let source = file.source();
            Some(dedented(source.get(start..end)?, line_indent(source, start).len()))
        }
        Cell::Other => None,
    }
}

/// `text` in place of `source[start..end]`, with a space where it would join an identifier outside the edit.
fn padded(source: &str, start: usize, end: usize, text: String) -> String {
    let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '$');
    let before = word(source[..start].chars().next_back()) && word(text.chars().next());
    let after = word(source[end..].chars().next()) && word(text.chars().next_back());
    format!("{}{text}{}", if before { " " } else { "" }, if after { " " } else { "" })
}

/// The bytes `delete` takes for a target at `start..end` (the module doc).
fn deleted(file: &FileSpans, edit: &Edit, start: usize, end: usize) -> [usize; 2] {
    let source = file.source();
    if let Some(list) = List::of(file, edit) {
        return match (list.next(source), list.previous(source)) {
            (Some(next), _) => [start, next],
            (None, Some(previous)) => [previous, end],
            (None, None) => [start, end],
        };
    }
    own_lines(source, start, end).map_or([start, end], |(lines, _)| lines)
}

/// The text `insert_before` or `insert_after` puts beside a target at `range` (the module doc).
fn inserted(file: &FileSpans, edit: &Edit, [start, end]: [usize; 2], text: String) -> String {
    let source = file.source();
    let before = edit.kind == Kind::InsertBefore;
    match (List::of(file, edit), own_lines(source, start, end)) {
        (Some(_), _) if before => format!("{text}, "),
        (Some(_), _) => format!(", {text}"),
        (None, Some((_, indent))) if before => format!("{text}\n{indent}"),
        (None, Some((_, indent))) => format!("\n{indent}{text}"),
        (None, None) => {
            let at = if before { start } else { end };
            padded(source, at, at, text)
        }
    }
}

/// The whole lines of a target at `start..end` alone on them (only blanks before it on its first line and after it on
/// its last), its last line's end included, and its indentation; `None` for a target beside other text.
fn own_lines(source: &str, start: usize, end: usize) -> Option<([usize; 2], &str)> {
    let first = source[..start].rfind('\n').map_or(0, |i| i + 1);
    let last = source[end..].find('\n').map_or(source.len(), |i| end + i + 1);
    let blank = |t: &str| t.trim().is_empty();
    (blank(&source[first..start]) && blank(&source[end..last])).then_some(([first, last], &source[first..start]))
}

/// A node target among its list's items (the module doc): their bytes and its index.
struct List {
    items: Vec<[usize; 2]>,
    at: usize,
}

impl List {
    /// The list edit's target is an item of; `None` for a span target, or a node whose parent is no list.
    fn of(file: &FileSpans, edit: &Edit) -> Option<List> {
        let (None, Cell::Node(_, value)) = (&edit.span, &edit.target) else { return None };
        let (items, at, kind) = file.siblings(*value)?;
        let source = file.source();
        let separated = items.windows(2).any(|pair| comma(source, pair[0][1], pair[1][0]));
        (separated || LISTS.contains(&kind)).then_some(List { items, at })
    }

    /// The next item's start, where a comma separates it from the target.
    fn next(&self, source: &str) -> Option<usize> {
        let next = self.items.get(self.at + 1)?;
        comma(source, self.items[self.at][1], next[0]).then_some(next[0])
    }

    /// The previous item's end, where a comma separates it from the target.
    fn previous(&self, source: &str) -> Option<usize> {
        let previous = self.items.get(self.at.checked_sub(1)?)?;
        comma(source, previous[1], self.items[self.at][0]).then_some(previous[1])
    }
}

/// Whether `source[from..to]` is a comma and blanks.
fn comma(source: &str, from: usize, to: usize) -> bool {
    source.get(from..to).is_some_and(|between| between.trim() == ",")
}

#[cfg(test)]
mod tests {
    use super::{dedented, indented, line_indent, own_lines, padded};

    #[test]
    fn a_text_that_would_join_a_word_outside_it_is_padded() {
        assert_eq!(padded("return{a: 1}", 6, 12, "dict(a=1)".to_owned()), " dict(a=1)");
        assert_eq!(padded("d.keys()in x", 0, 8, "d".to_owned()), "d ");
        assert_eq!(padded("if (a) b();", 7, 11, "{b();}".to_owned()), "{b();}");
    }

    #[test]
    fn a_target_alone_on_its_lines_has_them_whole() {
        let source = "a();\n  b(\n  );\nc(); d();\n";
        let b = source.find("b(").unwrap();
        assert_eq!(own_lines(source, b, b + "b(\n  );".len()), Some(([5, 15], "  ")));
        let d = source.find("d()").unwrap();
        assert_eq!(own_lines(source, d, d + 4), None);
    }

    /// ESLint's arrow-body-style case: `{ return {…}; }` unbraced at the arrow, its object's lines moved from the
    /// return's indentation (4) to the declaration's (2).
    #[test]
    fn a_moved_text_is_reindented_to_where_it_lands() {
        let source = "  var f = () => {\n    return {\n      a: 1\n    };\n  };\n";
        let object = source.find("{\n      a").unwrap();
        let value = dedented("{\n      a: 1\n    }", line_indent(source, object).len());
        assert_eq!(value, "{\n  a: 1\n}");
        assert_eq!(indented(&format!("({value})"), line_indent(source, source.find("{\n    return").unwrap())), "({\n    a: 1\n  })");
        assert_eq!(indented("a\n\nb", "  "), "a\n\n  b");
    }
}
