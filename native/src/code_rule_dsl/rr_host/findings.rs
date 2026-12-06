//! A run's findings as `runRr` hands them: each of `run_policies`' diagnostics, with its span (`spans`) and its
//! parameters as texts, but those its violation's `suppress` lines let a linter's comment silence (`# noqa: B005`).

use super::spans::FileSpans;
use crate::code_rule_dsl::lines::Span;
use crate::code_rule_dsl::suppress::{self, Suppress};
use crate::code_rule_dsl::language::{CodeRuleLanguage, label, label_named, label_of_path};
use crate::code_rule_dsl::logic::plan::output::{self, Node, Outputs};
use crate::code_rule_dsl::logic::rr;
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// The findings of the run whose report is `report` and whose outputs are under `out`, over the corpus at `root`, in
/// the report's order; and a failure (`{policy, message}`) for each policy whose `suppress` lines do not read.
pub fn of(root: &Path, out: &Path, report: &Value) -> Result<(Vec<Value>, Vec<Value>), String> {
    let (suppressions, failures) = suppressions(report);
    let mut located = Located { root, nodes: file_nodes(out)?, languages: languages(report), files: HashMap::new(), suppressions };
    let diagnostics: Vec<&Value> = report["diagnostics"].as_array().into_iter().flatten().collect();
    // A file's findings together, under the file's slot: a linter's comments are read once a file (`file_index`).
    let mut order: Vec<usize> = (0..diagnostics.len()).collect();
    order.sort_by_key(|&i| diagnostics[i]["path"].as_str().unwrap_or(""));
    let mut found: Vec<Option<Value>> = vec![None; diagnostics.len()];
    for file in order.chunk_by(|&a, &b| diagnostics[a]["path"] == diagnostics[b]["path"]) {
        let path = diagnostics[file[0]]["path"].as_str().unwrap_or("");
        let _slot = rerail_boot::code_rule_dsl::matcher::FileScopeSlot::install(Vec::new(), None, false).path(path);
        for &i in file {
            found[i] = located.finding(diagnostics[i]);
        }
    }
    Ok((found.into_iter().flatten().collect(), failures))
}

/// What a finding's span is read from: the nodes of the run's files its findings name, each policy's language, and
/// each file read so far.
struct Located<'r> {
    root: &'r Path,
    nodes: HashSet<(String, i64)>,
    languages: HashMap<String, Option<String>>,
    files: HashMap<(String, Option<&'static str>), Option<FileSpans>>,
    /// What each violation's `suppress` lines ask, by its policy's id and its name (the finding's `clause`).
    suppressions: HashMap<(String, String), Suppress>,
}

impl Located<'_> {
    /// The finding `d`, or none where its violation's `suppress` lets a comment at its span's start silence it.
    fn finding(&mut self, d: &Value) -> Option<Value> {
        let span = self.span(d);
        let key = (d["policy"].as_str().unwrap_or("").to_owned(), d["clause"].as_str().unwrap_or("").to_owned());
        if let (Some((file, span)), Some(suppress)) = (&span, self.suppressions.get(&key)) {
            let file = self.files[file].as_ref().expect("a span is read off its file");
            if file.suppresses(d["code"].as_str().unwrap_or(""), suppress, span) {
                return None;
            }
        }
        let span = span.map_or(Value::Null, |(_, span)| json!(span));
        Some(json!({
            "policy": d["policy"], "clause": d["clause"], "code": d["code"], "message": d["message"], "path": d["path"],
            "line": d["line"], "span": span, "tag": d["tag"], "parameters": parameters(&d["parameters"]),
        }))
    }

    /// The finding's span, with the key of the file it is read off; none for a finding in no file (a tool call's), or
    /// in a file that no longer reads.
    fn span(&mut self, d: &Value) -> Option<((String, Option<&'static str>), Span)> {
        let path = d["path"].as_str().filter(|path| !path.is_empty())?;
        let language = d["policy"].as_str().and_then(|policy| self.languages.get(policy)).cloned().flatten();
        let label = parsed_as(language.as_deref(), path);
        let node = d["at"].as_i64().filter(|&at| self.nodes.contains(&(path.to_owned(), at)));
        let root = self.root;
        let file = self.files.entry((path.to_owned(), label)).or_insert_with(|| FileSpans::read(root, path, label));
        let span = file.as_ref()?.span(node, d["line"].as_i64().unwrap_or(0), d["col"].as_i64().unwrap_or(0))?;
        Some(((path.to_owned(), label), span))
    }
}

/// The dialect a policy of `language` parses the file at `path` in: the file's own, where the language has it (or
/// the policy names none); `None` where the run reads the file as text.
fn parsed_as(language: Option<&str>, path: &str) -> Option<&'static str> {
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

/// Each violation's `suppress` lines (`rr::lower`'s settings, `V TOOL "name", … [over {c}]`) as the suppression its
/// linters' comments make (`suppress::parse`, a JSON rule's `suppress`), by its policy's id and its name; and a failure
/// of each policy whose lines name a linter the engine does not read, no name, or `over` (no runner reads it yet).
fn suppressions(report: &Value) -> (HashMap<(String, String), Suppress>, Vec<Value>) {
    let (mut found, mut failures) = (HashMap::new(), Vec::new());
    for run in report["runs"].as_array().into_iter().flatten() {
        let Some(settings) = run["metadata"]["settings"].as_array() else { continue };
        let Some(policy) = setting(settings, "policy").and_then(|p| p.split('"').nth(1)) else { continue };
        let mut asked: HashMap<&str, Map<String, Value>> = HashMap::new();
        let mut fail = |message: String| failures.push(json!({"policy": run["path"], "message": message}));
        for line in settings.iter().filter(|pair| pair[0] == "suppress").filter_map(|pair| pair[1].as_str()) {
            let mut words = line.splitn(3, ' ');
            let (Some(name), Some(tool), rest) = (words.next(), words.next(), words.next().unwrap_or("")) else { continue };
            let Some((kind, key)) = kind_of(tool) else {
                fail(format!("suppress {tool} on .violation {name}: no linter the engine reads is {tool}"));
                continue;
            };
            let (names, over) = strings(rest);
            if over {
                fail(format!("suppress {tool} on .violation {name}: `over` is not read by a .rerail run"));
                continue;
            }
            let spec = asked.entry(name).or_default().entry(kind).or_insert_with(|| Value::Object(Map::from_iter([(key.to_owned(), json!([]))])));
            spec[key].as_array_mut().expect("a list").extend(names.into_iter().map(Value::String));
        }
        for (name, asked) in asked {
            match suppress::parse(&Value::Object(asked), &format!(".violation {name}: suppress")) {
                Ok(suppress) => {
                    found.insert((policy.to_owned(), name.to_owned()), suppress);
                }
                Err(e) => fail(e.reason.clone()),
            }
        }
    }
    (found, failures)
}

/// The engine's suppression kind a `suppress TOOL` line names, and the key its spec lists the names under (each kind's
/// `spec`): Ruff's and Flake8's codes are read from `# noqa` comments, as Ruff reads them.
fn kind_of(tool: &str) -> Option<(&'static str, &'static str)> {
    Some(match tool {
        "ruff" | "flake8" | "noqa" => ("noqa", "codes"),
        "nosec" => ("nosec", "codes"),
        "eslint" => ("eslint", "rules"),
        "oxlint" => ("oxlint", "rules"),
        "biome" => ("biome", "rules"),
        "sqlfluff" => ("sqlfluff", "rules"),
        "clippy" => ("clippy", "lints"),
        "phpcs" => ("phpcs", "sniffs"),
        "phpstan" => ("phpstan", "identifiers"),
        "psalm" => ("psalm", "issues"),
        _ => return None,
    })
}

/// The quoted strings of a `suppress` line's rest (`"a", "b"`, as `rr_syntax::quote` writes them), and whether it
/// ends `over {c}`.
fn strings(rest: &str) -> (Vec<String>, bool) {
    let (mut names, mut chars) = (Vec::new(), rest.chars());
    let mut over = false;
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                let mut name = String::new();
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => name.extend(chars.next()),
                        c => name.push(c),
                    }
                }
                names.push(name);
            }
            'o' if chars.as_str().starts_with("ver ") => over = true,
            _ => {}
        }
    }
    (names, over)
}

/// The first setting `key` of `[key, text]` pairs.
fn setting<'v>(settings: &'v [Value], key: &str) -> Option<&'v str> {
    settings.iter().find(|pair| pair[0] == key).and_then(|pair| pair[1].as_str())
}

/// The `at` of every finding of the outputs under `out` that is a node of a file of the run (not a guest's, not a
/// place), with its file's path: those whose span is read off the file's tree.
fn file_nodes(out: &Path) -> Result<HashSet<(String, i64)>, String> {
    let at = rr::DIAGNOSTIC_HEAD.iter().position(|column| *column == "at").ok_or("a finding has no `at` column")?;
    let mut nodes = HashSet::new();
    for dir in output_dirs(out) {
        let outputs = Outputs::open(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        for rel in outputs.names().into_iter().filter(|rel| rr::is_diagnostic(rel)) {
            nodes.extend(outputs.rows(rel).iter().filter_map(|row| file_node(row.get(at))));
        }
    }
    Ok(nodes)
}

/// A node of a file of the run: its file's path and its value.
fn file_node(value: output::Value<'_>) -> Option<(String, i64)> {
    match value {
        output::Value::Node(Node::Of { path: Some(path), value, .. }) => Some((path.to_owned(), value)),
        _ => None,
    }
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
