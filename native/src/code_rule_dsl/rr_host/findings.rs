//! A run's findings as `runRr` hands them: each of `run_policies`' diagnostics, with its span (`spans`), its
//! parameters as texts and its fix (`fixes`). A node of a guest document (a Vue `<script>`'s, a Blade view's PHP) is
//! placed in its file through the guest the run recorded (`guests::Recording`, decision 0725). A finding whose `at`
//! the file's tree does not name (a `match` group's span) spans its line's text from the column the run gave its `at`
//! in the findings' `violation` index (decision 0726).

use super::fixes::{self, Edits};
use super::spans::{self, FileSpans, Placed, shared};
use crate::code_rule_dsl::language::{CodeRuleLanguage, dialect_by_label, label, label_named, label_of_path};
use crate::code_rule_dsl::lines::{LineTable, Span, Terminators};
use crate::code_rule_dsl::logic::plan::corpus::guests::Recording;
use crate::code_rule_dsl::logic::plan::output::{self, Node, Outputs};
use crate::code_rule_dsl::logic::rr;
use serde_json::{Map, Value, json};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

/// The findings of the run whose report is `report` and whose outputs are under `out`, over the corpus at `root`; the
/// guests it made recorded in `made`.
pub fn of(root: &Path, out: &Path, report: &Value, made: &Recording) -> Result<Vec<Value>, String> {
    let dirs = output_dirs(out);
    let (nodes, guests) = at_nodes(&dirs)?;
    let mut located = Located { root, nodes, guests, made, edits: Edits::read(&dirs, made)?, languages: languages(report), files: HashMap::new() };
    let diagnostics: Vec<&Value> = report["diagnostics"].as_array().into_iter().flatten().collect();
    let mut placed: Vec<Option<Placed>> = diagnostics.iter().map(|diagnostic| located.span(diagnostic)).collect();
    at_columns(&diagnostics, &mut placed, &columns(&dirs)?, &located);
    Ok(diagnostics.into_iter().zip(placed).map(|(diagnostic, placed)| located.finding(diagnostic, placed.map(|(span, _)| span))).collect())
}

/// A finding as the `violation` index names it: its policy, clause, code, path and line.
type FindingKey = (String, String, String, String, i64);

/// The columns the run gave the findings' `at`s, by the findings' key: `violation`'s `col`, the `at`'s 0-based byte
/// column in its line (`rr::lower`).
type Columns = HashMap<FindingKey, BTreeSet<i64>>;

/// The `violation` index of the outputs in `dirs`.
fn columns(dirs: &[PathBuf]) -> Result<Columns, String> {
    let mut out = Columns::new();
    for dir in dirs {
        let outputs = Outputs::open(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        for row in outputs.rows("violation") {
            let text = |c: usize| row.get(c).text().unwrap_or_default().to_owned();
            let (Some(line), Some(col)) = (row.get(4).int(), row.get(5).int()) else { continue };
            out.entry((text(0), text(1), text(2), text(3), line)).or_default().insert(col);
        }
    }
    Ok(out)
}

/// Finding `d`'s key in the `violation` index.
fn key_of(d: &Value) -> FindingKey {
    let text = |key: &str| d[key].as_str().unwrap_or_default().to_owned();
    (text("policy"), text("clause"), text("code"), text("path"), d["line"].as_i64().unwrap_or(0))
}

/// Starts each finding whose span is its line's text (its `at` no node the file's tree names: a `match` group's span)
/// at the column the run gave its `at`. Of a key's columns, those no finding of the key placed at its node starts at
/// go to its findings placed at their line, both in order (a group's spans are numbered along the text); where they
/// do not pair one to one, the line's text stays.
fn at_columns(diagnostics: &[&Value], placed: &mut [Option<Placed>], columns: &Columns, located: &Located) {
    // By key: the findings placed at their line, and the columns of those placed at their node.
    let mut by_key: HashMap<FindingKey, (Vec<usize>, BTreeSet<i64>)> = HashMap::new();
    for (k, (d, found)) in diagnostics.iter().zip(placed.iter()).enumerate() {
        let Some((span, exact)) = found else { continue };
        let (lines, nodes) = by_key.entry(key_of(d)).or_default();
        if *exact {
            nodes.insert(span.start_column as i64);
        } else {
            lines.push(k);
        }
    }
    for (key, (mut lines, nodes)) in by_key {
        let left: Vec<i64> = columns.get(&key).into_iter().flatten().filter(|col| !nodes.contains(col)).copied().collect();
        if lines.is_empty() || left.len() != lines.len() {
            continue;
        }
        lines.sort_by_key(|&k| diagnostics[k]["at"].as_i64());
        for (k, col) in lines.into_iter().zip(left) {
            let moved = placed[k].and_then(|(span, _)| located.at_column(diagnostics[k], span, usize::try_from(col).ok()?));
            placed[k] = moved.map(|span| (span, false)).or(placed[k]);
        }
    }
}

/// A file as its policy's run parses it: its path and dialect.
type FileKey = (String, Option<&'static str>);

/// Nodes of the run's files, each with its file's path.
type FileNodes = HashSet<(String, i64)>;

/// What a finding's span and fix are read from: the nodes of the run's files its findings name, the nodes of guests
/// they name, the guests the run made, its fixes' edits, each policy's language, and each file read so far.
struct Located<'r> {
    root: &'r Path,
    nodes: FileNodes,
    guests: HashSet<i64>,
    made: &'r Recording,
    edits: Edits,
    languages: HashMap<String, Option<String>>,
    files: HashMap<FileKey, Option<FileSpans>>,
}

impl Located<'_> {
    fn finding(&mut self, d: &Value, span: Option<Span>) -> Value {
        json!({
            "policy": d["policy"], "clause": d["clause"], "code": d["code"], "message": d["message"], "path": d["path"],
            "line": d["line"], "span": span.map_or(Value::Null, |span| json!(span)), "tag": d["tag"],
            "parameters": parameters(&d["parameters"]), "fix": self.fix(d),
        })
    }

    /// The key of finding `d`'s file as its policy's run parses it (its path and dialect), read into `files` once;
    /// `None` for a finding in no file (a tool call's).
    fn file_key(&mut self, d: &Value) -> Option<FileKey> {
        let path = d["path"].as_str().filter(|path| !path.is_empty())?;
        let language = d["policy"].as_str().and_then(|policy| self.languages.get(policy)).cloned().flatten();
        let key = (path.to_owned(), parsed_as(language.as_deref(), path));
        let root = self.root;
        self.files.entry(key.clone()).or_insert_with(|| FileSpans::read(root, path, key.1));
        Some(key)
    }

    /// The finding's span, and whether it is its `at`'s own; none for a finding in no file (a tool call's), or in a file
    /// that no longer reads.
    fn span(&mut self, d: &Value) -> Option<Placed> {
        let line = d["line"].as_i64().unwrap_or(0);
        match self.guest_node(d) {
            Some((key, at)) => self.files.get(&key).and_then(Option::as_ref).and_then(|file| file.placed(Some(at), line)),
            None => self.file_span(d, line),
        }
    }

    /// The span of finding `d` at a node of its file's own tree, or at line `line`: the suppressions stage's, where
    /// it read the file (`spans::shared`), so the file is not parsed again.
    fn file_span(&mut self, d: &Value, line: i64) -> Option<Placed> {
        let path = d["path"].as_str().filter(|path| !path.is_empty())?;
        let language = d["policy"].as_str().and_then(|policy| self.languages.get(policy)).cloned().flatten();
        let node = d["at"].as_i64().filter(|&at| self.nodes.contains(&(path.to_owned(), at)));
        if let Some(span) = shared(path, parsed_as(language.as_deref(), path), node, line) {
            return span;
        }
        let key = self.file_key(d)?;
        self.files.get(&key).and_then(Option::as_ref).and_then(|file| file.placed(node, line))
    }

    /// Finding `d`'s file and its `at`, where that is a node of a guest document of the file the run recorded, made
    /// again in the file (`add_guest`).
    fn guest_node(&mut self, d: &Value) -> Option<(FileKey, i64)> {
        let at = d["at"].as_i64().filter(|at| self.guests.contains(at))?;
        let key = self.file_key(d)?;
        self.add_guest(&key, at).then_some((key, at))
    }

    /// Whether the guest document node `value` is in was recorded as one of the file of `key`'s, and is made again in
    /// it (`FileSpans::add_guest`; one that does not make again gives its nodes no span).
    fn add_guest(&mut self, key: &FileKey, value: i64) -> bool {
        let Some((_, chain)) = self.made.chain(value >> 32).filter(|(path, _)| *path == key.0) else { return false };
        let Some(file) = self.files.get_mut(key).and_then(Option::as_mut) else { return false };
        file.add_guest(value >> 32, &chain);
        true
    }

    /// The finding's first fix whose edits all apply, as one replacement (`fixes`); `null` for none.
    fn fix(&mut self, d: &Value) -> Value {
        if self.edits.of(d).is_empty() {
            return Value::Null;
        }
        let Some(key) = self.file_key(d) else { return Value::Null };
        // The guests whose nodes the edits name, made again in the file.
        let nodes: Vec<i64> = self.edits.of(d).iter().flatten().flat_map(|edit| edit.nodes()).collect();
        for value in nodes {
            self.add_guest(&key, value);
        }
        let Some(file) = self.files.get(&key).and_then(Option::as_ref) else { return Value::Null };
        self.edits.of(d).iter().find_map(|edits| fixes::compose(file, &key.0, edits)).unwrap_or(Value::Null)
    }

    /// Line span `line` of finding `d` (its line's text, `placed`) from byte column `col` of that line on
    /// (`spans::at_column`). A line the run counts at `\n` alone may hold terminators the file's lines end at too (an
    /// ECMAScript file's U+2028 or U+2029, a lone `\r`): the span then starts at that byte's line and column in the
    /// file's lines, as ESLint counts them.
    fn at_column(&self, d: &Value, line: Span, col: usize) -> Option<Span> {
        if line.start_line == line.end_line {
            return spans::at_column(line, col);
        }
        let start = line.start_byte.checked_add(col).filter(|&start| start <= line.end_byte)?;
        let path = d["path"].as_str()?;
        let language = d["policy"].as_str().and_then(|policy| self.languages.get(policy)).cloned().flatten();
        let dialect = parsed_as(language.as_deref(), path).and_then(dialect_by_label)?;
        let source = std::fs::read_to_string(self.root.join(path)).ok()?;
        Some(LineTable::new(&source, Terminators::of(dialect)).span(start, line.end_byte))
    }
}

/// The dialect a policy of `language` parses the file at `path` in: the file's own, where the language has it (or
/// the policy names none); `None` where the run reads the file as text.
pub(super) fn parsed_as(language: Option<&str>, path: &str) -> Option<&'static str> {
    let own = label_of_path(path)?;
    match language.map(dialect_labels) {
        Some(labels) if !labels.contains(&own) => None,
        _ => Some(own),
    }
}

/// The labels of the dialects a language named `name` reads (TypeScript's: `.ts`, `.tsx` and `.js`).
fn dialect_labels(name: &str) -> Vec<&'static str> {
    match CodeRuleLanguage::ALL.into_iter().find(|language| language.name() == name) {
        Some(language) => language.dialects().iter().filter_map(|dialect| label(*dialect)).collect(),
        None => label_named(name).into_iter().collect(),
    }
}

/// Each policy's `.language`, by its `.policy` id, from the runs' records (`rr::metadata`'s settings).
fn languages(report: &Value) -> HashMap<String, Option<String>> {
    let settings = report["runs"].as_array().into_iter().flatten().filter_map(|run| run["metadata"]["settings"].as_array());
    settings.filter_map(|settings| Some((setting(settings, "policy")?.split('"').nth(1)?.to_owned(), setting(settings, "language").map(|l| l.trim().trim_matches('"').to_owned())))).collect()
}

/// The first setting `key` of `[key, text]` pairs.
fn setting<'v>(settings: &'v [Value], key: &str) -> Option<&'v str> {
    settings.iter().find(|pair| pair[0] == key).and_then(|pair| pair[1].as_str())
}

/// The `at` of every finding of the outputs in `dirs` that is a node of a file of the run (not a place), with its
/// file's path, and of every one that is a node of a guest document: those whose span is read off a tree.
fn at_nodes(dirs: &[PathBuf]) -> Result<(FileNodes, HashSet<i64>), String> {
    let at = rr::DIAGNOSTIC_HEAD.iter().position(|column| *column == "at").ok_or("a finding has no `at` column")?;
    let (mut nodes, mut guests) = (HashSet::new(), HashSet::new());
    for dir in dirs {
        let outputs = Outputs::open(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        for row in outputs.names().into_iter().filter(|rel| rr::is_diagnostic(rel)).flat_map(|rel| outputs.rows(rel)) {
            match row.get(at) {
                output::Value::Node(Node::Of { path: Some(path), value, .. }) => nodes.insert((path.to_owned(), value)),
                output::Value::Node(Node::Guest { .. }) => guests.insert(row.raw(at)),
                _ => false,
            };
        }
    }
    Ok((nodes, guests))
}

/// `dir` and every directory under it that holds a run's outputs.
fn output_dirs(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(dir) = pending.pop() {
        if dir.join(output::FILE).is_file() {
            found.push(dir.clone());
        }
        let entries = std::fs::read_dir(&dir).into_iter().flatten().flatten();
        pending.extend(entries.map(|entry| entry.path()).filter(|path| path.is_dir()));
    }
    found
}

/// A finding's parameters, each value as a text (a number as written; none for a value that is none).
fn parameters(parameters: &Value) -> Map<String, Value> {
    let texts = parameters.as_object().into_iter().flatten().filter_map(|(name, value)| match value {
        Value::String(text) => Some((name.clone(), json!(text))),
        Value::Null => None,
        other => Some((name.clone(), json!(other.to_string()))),
    });
    texts.collect()
}
