//! The converter's run over the data-layer pack, and checks of what it writes.

use rerail_blocks::vector::Vector;
use super::*;
use crate::code_rule_dsl::model::{ClauseKind, Query};
use crate::code_rule_dsl::test_support::{CAPABILITIES, pack_test_data};
use std::path::{Path, PathBuf};

mod reference_tests;
mod reference_stage_tests;
mod cost_shape_tests;

/// The rules converted: the pack as rewritten by PIAT (`rules-ast`, decision 0037 step 1).
const RULES: &str = "rules-ast";

/// The data-layer pack's candidates, pack test data (`packs/data-layer/upstream/lint/`, not in git).
fn pack() -> PathBuf {
    pack_test_data("packs/data-layer/upstream/lint/authored/packs/data-layer/candidates")
}

/// The authored overlay's files (`convert` module doc): `<rule-id>.rerail`. Each is the staged copy where the tree
/// stages one (`publish/`, what `npm run fixtures:stage` wrote for the next archive: the tree's code reads it, as 0612's
/// `src_line` for `tape_line`), else the pulled one: a directory of links to them, made once a process.
fn authored() -> PathBuf {
    static DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let pulled = pack().join("datalog").join("authored");
        let staged = crate::source_tree::native().join("../packs/data-layer/upstream/lint/publish/authored/packs/data-layer/candidates/datalog/authored");
        if !staged.is_dir() {
            return pulled;
        }
        let dir = crate::code_rule_dsl::fixtures::temp().with_extension("authored-staged");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let names: BTreeSet<std::ffi::OsString> = [&pulled, &staged].iter().flat_map(|d| std::fs::read_dir(d).unwrap().map(|e| e.unwrap().file_name())).collect();
        for name in names {
            let from = if staged.join(&name).exists() { staged.join(&name) } else { pulled.join(&name) };
            #[cfg(unix)]
            std::os::unix::fs::symlink(&from, dir.join(&name)).unwrap();
            #[cfg(not(unix))]
            std::fs::copy(&from, dir.join(&name)).unwrap();
        }
        dir
    })
    .clone()
}

/// What one rule's conversion gave: its program, and per clause whether it converted or is authored, and why not.
struct Converted {
    program: String,
    clauses: Vec<(String, Result<Origin, Gap>)>,
    approx: BTreeSet<String>,
    /// Whether the run's options differ from the policy's own (its config, else its defaults), or its clauses were
    /// edited: what an authored file, written for the policy as it is, does not follow.
    configured: bool,
    /// The clauses whose Python matchers carry `when` (an option condition), with those conditions: what they
    /// convert to holds for this run's options only.
    when: BTreeMap<String, Vec<String>>,
}

/// Why a rule did not convert: the run's configuration does not apply to it, or its authored file is wrong.
#[derive(Debug)]
enum Failure {
    Config(String),
    Authored(String),
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Failure::Config(e) => write!(f, "the configuration does not apply: {e}"),
            Failure::Authored(e) => f.write_str(e),
        }
    }
}

fn scope_globs(document: &serde_json::Value, key: &str) -> Vec<String> {
    document.get("scope").and_then(|s| s.get(key)).and_then(|v| v.as_array()).into_iter().flatten().filter_map(|g| g.as_str().map(str::to_owned)).collect()
}

/// The policy's reference graph configuration: the sibling links and constructor fields of its `calls { graph:
/// references }` terms and relational `references` inputs, each distinct one once.
fn reference_graphs(document: &serde_json::Value) -> Vec<serde_json::Map<String, serde_json::Value>> {
    fn walk(value: &serde_json::Value, out: &mut Vec<serde_json::Map<String, serde_json::Value>>) {
        match value {
            serde_json::Value::Object(map) => {
                for (key, inner) in map {
                    let graph = match (key.as_str(), inner.as_object()) {
                        ("calls", Some(calls)) if calls.get("graph").and_then(|g| g.as_str()) == Some("references") => Some(calls),
                        ("references", Some(references)) if references.contains_key("language") => Some(references),
                        _ => None,
                    };
                    if let Some(graph) = graph {
                        let config: serde_json::Map<_, _> = ["siblingLinks", "constructorFields"].iter().filter_map(|k| graph.get(*k).map(|v| ((*k).to_owned(), v.clone()))).collect();
                        if !out.contains(&config) {
                            out.push(config);
                        }
                    }
                    walk(inner, out);
                }
            }
            serde_json::Value::Array(items) => items.iter().for_each(|item| walk(item, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(document, &mut out);
    out
}

/// How a replay event adjusts a rule: its scope, which clauses it keeps, and an edit of the policy document before it
/// compiles (option values, clause edits) that says whether it edited clauses, or why it cannot apply.
#[derive(Default)]
struct Adjust {
    scope: Option<(Vec<String>, Vec<String>)>,
    keep: Option<Keep>,
    policy: Option<PolicyEdit>,
}

/// Which clauses a replay event keeps, by id (`Adjust::keep`).
type Keep = Box<dyn Fn(&str) -> bool + Send + Sync>;

/// An edit of a policy document before it compiles (`Adjust::policy`).
type PolicyEdit = Box<dyn Fn(&mut Json) -> Result<bool, String> + Send + Sync>;

/// The leaves of a JSON value, each at its JSON pointer (RFC 6901: `/a/0`, `~` and `/` in keys as `~0`, `~1`).
fn json_leaves(value: &Json, pointer: String, out: &mut Vec<(String, Json)>) {
    match value {
        Json::Object(members) => {
            for (key, member) in members {
                json_leaves(member, format!("{pointer}/{}", key.replace('~', "~0").replace('/', "~1")), out);
            }
        }
        Json::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                json_leaves(item, format!("{pointer}/{i}"), out);
            }
        }
        leaf => out.push((pointer, leaf.clone())),
    }
}

/// A policy's option values, clause by clause: its config's, else the option's default.
fn option_values(document: &serde_json::Value) -> Vec<(usize, String, serde_json::Value)> {
    let mut out = Vec::new();
    for (i, clause) in document["clauses"].as_array().into_iter().flatten().enumerate() {
        let define = &clause["define"];
        for (name, option) in define["options"].as_object().into_iter().flatten() {
            let value = define["config"].get(name).unwrap_or(&option["default"]);
            out.push((i, name.clone(), value.clone()));
        }
    }
    out
}

thread_local! {
    /// Compiled rule files by their text (`convert`).
    static COMPILED: std::cell::RefCell<std::collections::HashMap<String, std::sync::Arc<crate::code_rule_dsl::model::CompiledCodeRule>>> = Default::default();
}

/// The suffixes of the files of no grammar W reads as text (its documentation and configuration; never a run's own
/// `.csv` or `.sqlite` outputs, nor binaries).
const W_TEXT_SUFFIXES: [&str; 9] = ["md", "markdown", "rst", "txt", "toml", "cfg", "ini", "yaml", "yml"];

/// The `.scope text` setting of a converted program: W's text documents (`W_TEXT_SUFFIXES`, in any case), read
/// as text only by the corpus runner (the program's `text_globs`).
fn w_text_scope() -> String {
    let any_case = |s: &str| s.chars().map(|c| format!("[{}{}]", c.to_ascii_lowercase(), c.to_ascii_uppercase())).collect::<String>();
    let globs = W_TEXT_SUFFIXES.iter().map(|s| format!("\"**/*.{}\"", any_case(s))).collect::<Vec<_>>();
    format!("text {}", globs.join(", "))
}

/// One rule file as a program: its scope as path globs and each forbid clause's matcher as rules deriving
/// `violation(rule, clause, code, path, line)`, under the rule's authored file (`authored()`) where it has one. An
/// error is the authored file's.
fn convert(path: &Path, adjust: &Adjust) -> Result<Converted, Failure> {
    convert_over(path, adjust, Some(&authored()))
}

/// `convert` with the authored files in `authored`, or none.
fn convert_over(path: &Path, adjust: &Adjust, authored: Option<&Path>) -> Result<Converted, Failure> {
    let text = std::fs::read_to_string(path).unwrap();
    let mut document: serde_json::Value = serde_json::from_str(&text).unwrap();
    let original = document.clone();
    let edited = match &adjust.policy {
        Some(edit) => edit(&mut document).map_err(Failure::Config)?,
        None => false,
    };
    let configured = edited || option_values(&original) != option_values(&document);
    // The reference graph `python/references.rerail` derives, under the `.references` setting: the policy's, one per policy.
    let graphs = reference_graphs(&document);
    if graphs.len() > 1 {
        return Err(Failure::Config(format!("{} configures more than one reference graph", document["id"])));
    }
    let id = document["id"].as_str().unwrap().to_owned();
    // A relational clause is SQL stages: it is not converted but written by hand in `.rerail` (list step 30). It is
    // taken out before the rest compiles, since the newer rules' stages use forms (`escape: sql`, `message`,
    // `line`) only their SQL engine reads.
    let mut relational = Vec::new();
    let order: Vec<String> = document["clauses"].as_array().into_iter().flatten().map(|c| c["id"].as_str().unwrap_or_default().to_owned()).collect();
    if let Some(list) = document["clauses"].as_array_mut() {
        list.retain(|c| {
            let sql = c.get("relational").is_some();
            if sql {
                relational.push(c["id"].as_str().unwrap_or_default().to_owned());
            }
            !sql
        });
    }
    let text = if relational.is_empty() && document == original { text } else { document.to_string() };
    // Only relational clauses report: nothing is left to compile.
    let reports = document["clauses"].as_array().into_iter().flatten().any(|c| c.get("define").is_none());
    // A rule file compiles once per test process: the replay converts the same rule for each of its events, and
    // compiling builds every matcher of the rule (most of the replay's CPU before). Only `adjust` differs per event.
    // A rule that does not compile as the oracle configured it is a configuration the replay cannot run.
    let compiled = match reports.then(|| {
        COMPILED.with(|cache| -> Result<std::sync::Arc<crate::code_rule_dsl::model::CompiledCodeRule>, String> {
            if let Some(c) = cache.borrow().get(text.as_str()) {
                return Ok(c.clone());
            }
            let c = crate::code_rule_dsl::rule_api::compile(&text, "json", CAPABILITIES).map_err(|e| e.reason.to_string())?.inner;
            cache.borrow_mut().insert(text.clone(), c.clone());
            Ok(c)
        })
    }) {
        Some(Ok(c)) => Some(c),
        Some(Err(e)) if configured => return Err(Failure::Config(format!("{id} does not compile so configured: {e}"))),
        Some(Err(e)) => panic!("{id}: {e}"),
        None => None,
    };
    let mut e = Emitter::new(GrammarDialect::Python);
    let (include, exclude) = adjust.scope.clone().unwrap_or_else(|| (scope_globs(&document, "include"), scope_globs(&document, "exclude")));
    // The scope: a document in an include glob and in no exclude glob.
    for g in &include {
        e.rule("in_scope($d)", "d: int", vec!["doc($d, $p, _)".into(), format!("@glob($p, {})", quote(g))]);
    }
    for g in &exclude {
        e.rule("out_scope($d)", "d: int", vec!["doc($d, $p, _)".into(), format!("@glob($p, {})", quote(g))]);
    }
    if include.is_empty() {
        e.decls.insert("in_scope".into(), "d: int".into());
    }
    let excludes = !exclude.is_empty();
    e.decls.insert("violation".into(), "rule: sym, clause: sym, code: sym, path: sym, line: int".into());
    // The report gate (`report_when: {count: {gt: k}}`, once, on a define clause, as the run configures it): a fact
    // the authored file reads; the converter's own clauses cannot be gated by it, which counts every clause's
    // findings, so in a gated policy they are gaps.
    let report_when_gt = document["clauses"].as_array().into_iter().flatten().find_map(|c| c["define"]["report_when"]["count"]["gt"].as_u64());
    e.decls.insert("report_when_gt".into(), "k: int".into());
    if let Some(k) = report_when_gt {
        e.facts.push(format!("report_when_gt({k})."));
    }
    // The options as this run resolves them, for the authored file (`GIVEN`): booleans that hold, array items,
    // other values as text, and the leaves of JSON values (an object or array, or a string holding one, as
    // `parameters` does) by JSON pointer, as W's `json_extract` reads them.
    e.decls.insert("option_on".into(), "name: sym".into());
    e.decls.insert("option_item".into(), "name: sym, i: int, v: sym".into());
    e.decls.insert("option_value".into(), "name: sym, v: sym".into());
    e.decls.insert("option_json".into(), "name: sym, pointer: sym, v: sym".into());
    // The tape's verdict (tree-sitter's ERROR and MISSING nodes), for the authored file (`GIVEN`): the converter's
    // `syntax_error(d)`, under a name of its own, since core.rerail's `syntax_error` is the engine's (decision 0141).
    e.rule("tape_syntax_error($d)", "d: int", vec!["syntax_error($d)".into()]);
    let as_text = |v: &Json| v.as_str().map_or_else(|| v.to_string(), str::to_owned);
    let mut option_facts = BTreeSet::new();
    for (_, name, value) in option_values(&document) {
        match &value {
            Json::Bool(true) => {
                option_facts.insert(format!("option_on({}).", quote(&name)));
            }
            Json::Bool(false) | Json::Null => {}
            Json::Array(items) => option_facts.extend(items.iter().enumerate().map(|(i, item)| format!("option_item({}, {i}, {}).", quote(&name), quote(&as_text(item))))),
            other => {
                option_facts.insert(format!("option_value({}, {}).", quote(&name), quote(&as_text(other))));
            }
        }
        let json = match &value {
            Json::String(s) => serde_json::from_str::<Json>(s).ok().filter(|j| j.is_object() || j.is_array()),
            Json::Object(_) | Json::Array(_) => Some(value.clone()),
            _ => None,
        };
        let mut leaves = Vec::new();
        if let Some(json) = &json {
            json_leaves(json, String::new(), &mut leaves);
        }
        option_facts.extend(leaves.into_iter().map(|(pointer, leaf)| format!("option_json({}, {}, {}).", quote(&name), quote(&pointer), quote(&as_text(&leaf)))));
    }
    e.facts.extend(option_facts);
    // The clauses whose Python matchers carry `when`: their conversion follows this run's options only.
    let when: BTreeMap<String, Vec<String>> = document["clauses"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| {
            let ast = &c["forbid"]["ast"];
            let matchers: Vec<&Json> = ast.as_array().map_or_else(|| vec![ast], |a| a.iter().collect());
            let conditions: Vec<String> = matchers.iter().filter(|m| m["language"] == "python").filter_map(|m| m.get("when")).map(Json::to_string).collect();
            (!conditions.is_empty()).then(|| (c["id"].as_str().unwrap_or_default().to_owned(), conditions))
        })
        .collect();
    let mut clauses: Vec<(String, Result<Origin, Gap>)> = relational
        .into_iter()
        .filter(|c| adjust.keep.as_ref().is_none_or(|keep| keep(c)))
        .map(|c| (c, Err(Gap("relational (SQL stages)".into()))))
        .collect();
    for clause in compiled.iter().flat_map(|c| &c.clauses) {
        if adjust.keep.as_ref().is_some_and(|keep| !keep(&clause.id)) {
            continue;
        }
        // A clause that fails leaves nothing it emitted.
        let result = e.clause(|e| -> Res<()> {
            let matchers = match &clause.kind {
                ClauseKind::Forbid(Query::Ast { matchers, .. }) => matchers,
                ClauseKind::Forbid(Query::Regex { .. }) => return gap("a regex over file content or paths"),
                ClauseKind::Forbid(Query::SelectWhen { .. }) => return gap("select/when"),
                ClauseKind::RequireEach { .. } => return gap("require each (define)"),
                ClauseKind::Budget { .. } => return gap("budget"),
                _ => return gap("another clause kind"),
            };
            let mut pythons = matchers.iter().filter(|m| m.language == GrammarDialect::Python);
            let Some(grammar) = pythons.next() else { return gap("no Python matcher") };
            // W reads a file with the first matcher whose `when` and file condition hold (`eval::query::grammar_matcher`).
            if pythons.next().is_some() {
                return gap("several Python matchers (the first that applies to a file)");
            }
            if !grammar.applies {
                return Ok(());
            }
            if grammar.document.is_some() {
                return gap("an embedded program");
            }
            e.captures.clear();
            let mut body = e.body(&grammar.matcher, "$n")?;
            body = nonempty(body, "$n");
            if let Some(file) = &grammar.file {
                if file.module_name.is_some() || file.package.is_some() || file.in_package.is_some() || file.manifest.is_some() || file.declaration.is_some() {
                    return gap("a file condition on module names or packages");
                }
                body.push("doc($d, $p, $m)".into());
                if let Some(c) = &file.path {
                    body.extend(e.condition(c, "$p")?);
                }
                if let Some(c) = &file.module {
                    body.extend(e.condition(c, "$m")?);
                }
            }
            // Where the violation is: the witness's first line, a capture's, or the file's first.
            let at = match &clause.violation.anchor {
                crate::code_rule_dsl::model::Anchor::Capture(name) => match e.captures.get(name) {
                    Some(v) => v.clone(),
                    None => return gap("an anchor on a capture the rule does not bind"),
                },
                _ => "$n".to_owned(),
            };
            body.extend(["node($d, $n, _, _, _)".to_owned(), "in_scope($d)".to_owned()]);
            // `syntax`: whether the file has a syntax error (an `ERROR` node; missing tokens are not nodes).
            if let Some(invalid) = grammar.invalid_syntax {
                body.push(if invalid { "syntax_error($d)".into() } else { "!syntax_error($d)".into() });
            }
            if excludes {
                body.push("!out_scope($d)".into());
            }
            body.push("doc($d, $p, _)".to_owned());
            let line = if clause.violation.anchor == crate::code_rule_dsl::model::Anchor::FileStart {
                "1".to_owned()
            } else {
                body.push(format!("line({at}, $l)"));
                "$l".to_owned()
            };
            if report_when_gt.is_some() {
                return gap("report_when (a gate on the count of all the rule's findings)");
            }
            e.rules.push(format!("violation({}, {}, {}, $p, {line}) :- {}.", quote(&id), quote(&clause.id), quote(&clause.violation.code), body.join(", ")));
            Ok(())
        });
        clauses.push((clause.id.clone(), result.map(|()| Origin::Converted)));
    }
    clauses.sort_by_key(|(c, _)| order.iter().position(|o| o == c));
    // The emitter's text, in `.rerail`: every program the converter gives is Soufflé form (decision 0043).
    let text = crate::code_rule_dsl::logic::rr::translate(&e.program(&["violation"])).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let read = crate::code_rule_dsl::logic::rr::parse_version(&text).unwrap_or_else(|e| panic!("{}: {e:?}", path.display()));
    let mut settings = crate::code_rule_dsl::logic::program_image::fields::ProgramFields::settings(&*read);
    // W reads its documentation and configuration files as text: the `.scope text` setting (`w_text_scope`).
    settings.push(("scope".into(), w_text_scope()));
    // The `.references` setting: the graph's configuration over the run's scope.
    if let Some(mut graph) = graphs.into_iter().next() {
        graph.insert("scope".into(), serde_json::json!({"include": include, "exclude": exclude}));
        settings.push(("references".into(), serde_json::Value::Object(graph).to_string()));
    }
    let prog = {
        let mut b = crate::code_rule_dsl::logic::program_image::Builder::on(&read);
        b.fields().set_field(crate::code_rule_dsl::logic::program_facts::Field::Settings(&settings));
        b.finish().unwrap_or_else(|e| panic!("{}: {e}", path.display())).0
    };
    // The authored file's clauses over the converter's, with only what `violation` reaches.
    let file = authored.map(|dir| dir.join(format!("{id}.rerail"))).filter(|f| f.exists());
    let prog = if let Some(file) = file {
        let authored = crate::code_rule_dsl::logic::rr::parse_file_version(&file).map_err(|e| Failure::Authored(format!("{}: {e:?}", file.display())))?;
        let (prog, given) = overlay(&prog, &authored, &id, &order, &|c| adjust.keep.as_ref().is_none_or(|keep| keep(c))).map_err(|e| Failure::Authored(format!("{}: {e}", file.display())))?;
        for (clause, result) in &mut clauses {
            if given.contains(clause) {
                *result = Ok(Origin::Authored);
            }
        }
        prog
    } else {
        reachable(&prog).map_err(|e| Failure::Authored(format!("{id}: {e}")))?
    };
    let program = crate::code_rule_dsl::logic::rr::print_version(&prog).map_err(|e| Failure::Authored(format!("{id}: the merged program does not print: {e:?}")))?;
    Ok(Converted { program, clauses, approx: e.approx.clone(), configured, when })
}

/// The rules the converter reads, by id: the 60 of PIAT's rewrite (`rules-ast`), then the
/// newer rules of Data-layer-rule-expressivity (its candidates in `rules`, its certified rules in the pack's
/// `rules`), each rule once, the first source winning.
fn rule_files() -> Vec<PathBuf> {
    let mut by_id = BTreeMap::<String, PathBuf>::new();
    for dir in [pack().join(RULES), pack().join("rules"), pack().join("../rules")] {
        for e in std::fs::read_dir(&dir).unwrap() {
            let p = e.unwrap().path();
            if p.extension().is_some_and(|x| x == "json") {
                by_id.entry(p.file_stem().unwrap().to_string_lossy().into_owned()).or_insert(p);
            }
        }
    }
    by_id.into_values().collect()
}

/// The codes a hand-written rule reports in log mode (`.mode log A, B`): the suite plugin, the production entry,
/// drops them, as it drops a linter's `audit` severity. A violation's code is its `code "X"`, else its name.
fn log_codes(check: &str) -> Vec<String> {
    let path = hand_dir().join(format!("{}.rerail", check.replace('_', "-")));
    let Ok(text) = std::fs::read_to_string(path) else { return vec![] };
    let code_of = |name: &str| {
        text.lines()
            .filter_map(|l| l.trim().strip_prefix(".violation "))
            .find(|l| l.split('(').next() == Some(name))
            .and_then(|l| l.split(" code \"").nth(1).and_then(|c| c.split('"').next()))
            .unwrap_or(name)
            .to_owned()
    };
    text.lines()
        .filter_map(|l| l.split("//").next().unwrap().trim().strip_prefix(".mode log "))
        .flat_map(|names| names.split(',').map(str::trim).filter(|n| !n.is_empty()).map(code_of).collect::<Vec<_>>())
        .collect()
}

/// Where the hand-written data-layer rules are: `docs/rule-syntax/data-layer` (More-ergonomic's drafts), or
/// `RERAIL_HAND_DIR`.
fn hand_dir() -> PathBuf {
    std::env::var_os("RERAIL_HAND_DIR").map(PathBuf::from).unwrap_or_else(|| crate::code_rule_dsl::logic::rr::library().join("../data-layer"))
}

/// A check's hand-written rule (`docs/rule-syntax/data-layer/<check>.rerail`, includes resolved), as `.rerail` text, where
/// it lowers and the check has no authored file (`authored()`, which follows the oracle's configurations: on
/// layer-violations, missing-async-pairs, post-op-no-internal-dispatch, public-api-triples and swallowed-exceptions
/// it gives 107 of 107 events, the hand-written rules 97 of 98 and none of the 9 configured).
/// `RERAIL_REPLAY_HAND_WRITTEN` runs the hand-written rule over an authored file; `RERAIL_REPLAY_CONVERTED` replays
/// the converted JSON (and its authored file) instead. `given`: the files are a test's own (`hand_written_once`).
fn hand_written(check: &str, given: bool) -> Option<String> {
    let overlay = authored().join(format!("data-layer-{}.rerail", check.replace('_', "-")));
    if std::env::var_os("RERAIL_REPLAY_CONVERTED").is_some() || (overlay.exists() && std::env::var_os("RERAIL_REPLAY_HAND_WRITTEN").is_none()) {
        return None;
    }
    // Read and printed once per check: the replay asks for each of the check's events.
    thread_local! {
        static PRINTED: std::cell::RefCell<std::collections::HashMap<(String, bool), Option<String>>> = Default::default();
    }
    let key = (check.to_owned(), given);
    if let Some(text) = PRINTED.with(|p| p.borrow().get(&key).cloned()) {
        return text;
    }
    let text = hand_written_once(check, given);
    PRINTED.with(|p| p.borrow_mut().insert(key, text.clone()));
    text
}

fn hand_written_once(check: &str, given: bool) -> Option<String> {
    let path = hand_dir().join(format!("{}.rerail", check.replace('_', "-")));
    if !path.exists() {
        return None;
    }
    // A rule that does not lower falls back to the converted JSON; say why, so a broken rule is not silent.
    let mut program = match crate::code_rule_dsl::logic::rr::parse_file_version(&path) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{check}: the hand-written rule does not lower: {e}");
            return None;
        }
    };
    // `given`: the files are a test's own (`scan_files`, a recorded event's), with no discovery.
    if given {
        program = crate::code_rule_dsl::logic::rr::files_given(&program).unwrap_or_else(|e| panic!("{check}: {e}"));
    }
    let text = crate::code_rule_dsl::logic::rr::print_version(&program).unwrap_or_else(|e| panic!("{check}: {e}"));
    // `RERAIL_REPLAY_DUMP=<dir>`: the program as replayed, `<dir>/<check>.rerail`.
    if let Some(dir) = std::env::var_os("RERAIL_REPLAY_DUMP") {
        std::fs::write(PathBuf::from(dir).join(format!("{check}.rerail")), &text).unwrap();
    }
    Some(text)
}

/// The rule file of a recorded check (`async_sync_boundary` → `data-layer-async-sync-boundary`).
fn rule_file(check: &str) -> Option<PathBuf> {
    let name = format!("data-layer-{}", check.replace('_', "-"));
    rule_files().into_iter().find(|p| p.file_stem().is_some_and(|s| s.to_string_lossy() == name))
}

/// The converter's run over the pack: each rule's id and conversion, its authored file merged.
fn convert_pack() -> Vec<(String, Result<Converted, Failure>)> {
    rule_files().into_iter().map(|path| (path.file_stem().unwrap().to_string_lossy().into_owned(), convert(&path, &Adjust::default()))).collect()
}

/// What the converter's run writes into `candidates/datalog`, by file name: every rule's program, `<rule>.rerail` (its
/// authored file merged), and the coverage, `coverage.txt`: clauses converted or authored, the gaps by kind, the
/// approximations.
fn pack_files(run: &[(String, Converted)]) -> BTreeMap<String, String> {
    let mut files = BTreeMap::new();
    let (mut total, mut converted, mut authored, mut by_options) = (0, 0, 0, 0);
    let mut gaps = BTreeMap::<String, usize>::new();
    let mut approx = BTreeMap::<String, usize>::new();
    let mut per_rule = Vec::new();
    for (id, c) in run {
        crate::code_rule_dsl::logic::rr::parse_version(&c.program).unwrap_or_else(|e| panic!("{id}: {e:?}\n{}", c.program));
        files.insert(format!("{id}.rerail"), c.program.clone());
        let ok = c.clauses.iter().filter(|(_, r)| r.is_ok()).count();
        let by_hand = c.clauses.iter().filter(|(_, r)| *r == Ok(Origin::Authored)).count();
        total += c.clauses.len();
        converted += ok - by_hand;
        authored += by_hand;
        for (_, r) in &c.clauses {
            if let Err(Gap(g)) = r {
                // Gaps by kind: the text before any detail.
                let kind = if g.starts_with("a regex on the text") { g.clone() } else { g.split(" of ").next().unwrap_or(g).to_owned() };
                *gaps.entry(kind).or_default() += 1;
            }
        }
        for a in &c.approx {
            *approx.entry(a.clone()).or_default() += 1;
        }
        per_rule.push(format!("{id}: {ok}/{} (authored {by_hand})", c.clauses.len()));
        for (clause, r) in &c.clauses {
            match r {
                Err(Gap(g)) => {
                    let g: String = g.chars().take(160).collect();
                    per_rule.push(format!("    {clause}: {}", g.replace('\n', " ")));
                }
                // Converted for the default options: under others the clause says something else.
                Ok(Origin::Converted) if c.when.contains_key(clause) => {
                    by_options += 1;
                    per_rule.push(format!("    {clause}: converted for the default options only (when {}): author it on option_on/option_item", c.when[clause].join(", ")));
                }
                _ => {}
            }
        }
    }
    let mut report = format!(
        "{}/{total} clauses converted or authored ({converted} converted, {by_options} of them for the default options only; {authored} authored)\n\ngaps (clauses):\n",
        converted + authored
    );
    let mut by_count: Vec<_> = gaps.into_iter().collect();
    by_count.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    for (g, n) in by_count {
        report.push_str(&format!("  {n:5}  {g}\n"));
    }
    report.push_str("\napproximations (rules):\n");
    for (a, n) in approx {
        report.push_str(&format!("  {n:5}  {a}\n"));
    }
    report.push_str("\nper rule:\n");
    for r in per_rule {
        report.push_str(&format!("  {r}\n"));
    }
    files.insert("coverage.txt".to_owned(), report);
    files
}

/// The converter's run, written into the pack (`pack_files`).
#[test]
#[ignore = "data-layer packs disabled (packs/data-layer/DISABLED.md); was: writes the converted rules into the pack"]
fn convert_the_data_layer_pack() {
    let out = pack().join("datalog");
    std::fs::create_dir_all(&out).unwrap();
    let run: Vec<(String, Converted)> = convert_pack().into_iter().map(|(id, c)| (id, c.unwrap_or_else(|e| panic!("{e}")))).collect();
    let files = pack_files(&run);
    for (name, text) in &files {
        std::fs::write(out.join(name), text).unwrap();
    }
    println!("{}", files["coverage.txt"]);
}

/// Every authored file (`datalog/authored/<rule>.rerail`) is a rule's, and merges into its conversion (core.rerail's
/// prelude, decision 0141's checks, `rr::check`, lowering, the overlay's rules), each `violation` at a clause its
/// policy has, which it then authors; and what the pack holds in `datalog` is the converter's run as it is now
/// (`convert_the_data_layer_pack` writes it): every rule's merged program and `coverage.txt`, and no other `.rerail`.
#[test]
#[ignore = "data-layer packs disabled (packs/data-layer/DISABLED.md)"]
fn the_pack_holds_the_converters_run_over_every_authored_file() {
    let run = convert_pack();
    let ids: BTreeSet<&str> = run.iter().map(|(id, _)| id.as_str()).collect();
    let mut errors = Vec::new();
    let mut authored_files = BTreeSet::new();
    for e in std::fs::read_dir(authored()).unwrap() {
        let path = e.unwrap().path();
        if path.extension().is_none_or(|x| x != "rerail") {
            continue;
        }
        let id = path.file_stem().unwrap().to_string_lossy().into_owned();
        if !ids.contains(id.as_str()) {
            errors.push(format!("{}: no rule of the pack has id {id}", path.display()));
        }
        authored_files.insert(id);
    }
    assert!(authored_files.len() > 50, "the authored files: {authored_files:?}");
    for (id, c) in &run {
        let c = match c {
            Ok(c) => c,
            Err(e) => {
                errors.push(format!("{id}: {e}"));
                continue;
            }
        };
        if !authored_files.contains(id) {
            continue;
        }
        // The clauses the file's `violation`s name, each the policy's and authored.
        let file = authored().join(format!("{id}.rerail"));
        let program = crate::code_rule_dsl::logic::rr::parse_file_version(&file).unwrap_or_else(|e| panic!("{}: {e:?}", file.display()));
        let named: BTreeSet<&str> = program.rules().filter_map(|r| violation_of(&program, r)).map(|(_, clause)| clause).collect();
        if named.is_empty() {
            errors.push(format!("{}: no violation", file.display()));
        }
        for clause in named {
            match c.clauses.iter().find(|(c, _)| c == clause) {
                None => errors.push(format!("{}: clause {clause:?} is not the policy's", file.display())),
                Some((_, r)) if *r != Ok(Origin::Authored) => errors.push(format!("{}: clause {clause:?} is not authored ({r:?})", file.display())),
                Some(_) => {}
            }
        }
    }
    assert!(errors.is_empty(), "the authored files:\n{}", errors.join("\n"));
    let run: Vec<(String, Converted)> = run.into_iter().map(|(id, c)| (id, c.unwrap_or_else(|e| unreachable!("{e}")))).collect();
    let fresh = pack_files(&run);
    let out = pack().join("datalog");
    let mut committed = BTreeMap::new();
    for e in std::fs::read_dir(&out).unwrap() {
        let path = e.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_file() && (path.extension().is_some_and(|x| x == "rerail") || name == "coverage.txt") {
            committed.insert(name, std::fs::read_to_string(&path).unwrap());
        }
    }
    // Each merged program's `.global library …` names exactly the library relations it uses: none it does not use, and
    // every relation it uses that the files its authored file includes declare. The pack's copy is compared with it
    // below, line and all: the line decides which relations a combined run shares (`plan::corpus::scoping`).
    for (id, c) in &run {
        let file = authored().join(format!("{id}.rerail"));
        if !file.exists() {
            continue;
        }
        let declared: BTreeSet<String> = library_line(&crate::code_rule_dsl::logic::rr::parse_file_version(&file).unwrap()).unwrap_or_default();
        let merged = crate::code_rule_dsl::logic::rr::parse_version(&c.program).unwrap();
        let used = super::used_relations(&merged);
        let listed = library_line(&merged).unwrap_or_default();
        let unused: Vec<&String> = listed.difference(&used).collect();
        let unlisted: Vec<&String> = used.intersection(&declared).filter(|r| !listed.contains(*r)).collect();
        if !unused.is_empty() || !unlisted.is_empty() {
            errors.push(format!("{id}: `.global library` lists {unused:?}, which the program does not use, and leaves out {unlisted:?}, which it uses"));
        }
    }
    assert!(errors.is_empty(), "the merged programs' library lines:\n{}", errors.join("\n"));
    let stale: Vec<&String> = fresh.keys().chain(committed.keys()).collect::<BTreeSet<_>>().into_iter().filter(|name| fresh.get(*name) != committed.get(*name)).collect();
    assert!(
        stale.is_empty(),
        "{} differs from the converter's run (missing, extra or stale): {stale:?}. The pack's test data stays out of git: run `cargo test --lib convert_the_data_layer_pack -- --ignored`, which writes the run into the pulled data, then `npm run fixtures:stage -- --pack data-layer --tool lint`, which stages each file that differs under the tool-pack's `publish/`, for the publish workflow (docs/upstream.md, \"Publishing pack data\")",
        out.display()
    );
}

/// A program's `.global library …` names, if it has the line.
fn library_line(prog: &crate::code_rule_dsl::logic::program_image::Version) -> Option<BTreeSet<String>> {
    use crate::code_rule_dsl::logic::program_image::fields::ProgramFields;
    let prefix = format!("{} ", crate::code_rule_dsl::logic::front::LIBRARY);
    ProgramFields::settings(prog)
        .into_iter()
        .filter(|(key, _)| key == crate::code_rule_dsl::logic::front::GLOBAL)
        .find_map(|(_, value)| value.strip_prefix(&prefix).map(str::to_owned))
        .map(|names| names.split(',').map(str::trim).filter(|n| !n.is_empty()).map(str::to_owned).collect())
}

/// One policy's conversion (`RERAIL_CONVERT_POLICY`: its file, or its rule id), under its authored file: each
/// clause converted, authored or a gap, printed, and the program, printed or written to `RERAIL_CONVERT_OUT`.
#[test]
#[ignore = "data-layer packs disabled (packs/data-layer/DISABLED.md); was: converts one policy; RERAIL_CONVERT_POLICY, --ignored --nocapture"]
fn convert_one_policy() {
    let policy = std::env::var("RERAIL_CONVERT_POLICY").expect("RERAIL_CONVERT_POLICY");
    let path = Some(PathBuf::from(&policy))
        .filter(|p| p.exists())
        .or_else(|| rule_files().into_iter().find(|p| p.file_stem().is_some_and(|s| s.to_string_lossy() == policy)))
        .unwrap_or_else(|| panic!("{policy}: no policy file or rule id"));
    let c = convert(&path, &Adjust::default()).unwrap_or_else(|e| panic!("{e}"));
    let ok = c.clauses.iter().filter(|(_, r)| r.is_ok()).count();
    let authored = c.clauses.iter().filter(|(_, r)| *r == Ok(Origin::Authored)).count();
    println!("{ok}/{} clauses converted or authored (authored {authored})", c.clauses.len());
    for (clause, r) in &c.clauses {
        match r {
            Ok(Origin::Converted) if c.when.contains_key(clause) => println!("  {clause}: converted for the default options only (when {})", c.when[clause].join(", ")),
            Ok(Origin::Converted) => println!("  {clause}: converted"),
            Ok(Origin::Authored) => println!("  {clause}: authored"),
            Err(Gap(g)) => println!("  {clause}: gap: {}", g.chars().take(160).collect::<String>()),
        }
    }
    for a in &c.approx {
        println!("  approx  {a}");
    }
    match std::env::var("RERAIL_CONVERT_OUT") {
        Ok(out) => std::fs::write(out, &c.program).unwrap(),
        Err(_) => println!("{}", c.program),
    }
}

#[test]
fn regexes_become_names_and_string_tests() {
    let parse = |s: &str| regex_syntax::ParserBuilder::new().build().parse(s).unwrap();
    assert!(matches!(shape(&parse("(?s).*")), Some(Shape::Anything)));
    assert!(matches!(shape(&parse(r"\b\B")), Some(Shape::Nothing)));
    let Some(Shape::Names(n)) = shape(&parse("^(?:lazy|pure_lazy)$")) else { panic!() };
    assert_eq!(n.into_iter().collect::<Vec<_>>(), ["lazy", "pure_lazy"]);
    let Some(Shape::Tests(t)) = shape(&parse("_lazy$")) else { panic!() };
    assert_eq!(t, [("suffix", "_lazy".to_owned())]);
    let Some(Shape::Tests(t)) = shape(&parse("^_")) else { panic!() };
    assert_eq!(t, [("prefix", "_".to_owned())]);
    let Some(Shape::Tests(t)) = shape(&parse("Connection|Transaction")) else { panic!() };
    assert_eq!(t, [("contains", "Connection".to_owned()), ("contains", "Transaction".to_owned())]);
    let Some(Shape::Tests(t)) = shape(&parse("(?i)validat")) else { panic!() };
    assert_eq!(t, [("icontains", "validat".to_owned())]);
    let Some(Shape::Names(n)) = shape(&parse(r"^(asyncio\.)?(run|to_thread)$")) else { panic!() };
    assert_eq!(n.into_iter().collect::<Vec<_>>(), ["asyncio.run", "asyncio.to_thread", "run", "to_thread"]);
    assert!(shape(&parse(r"Callable\s*\[")).is_none());
}

/// Regexes become globs exactly: on sample strings each glob set agrees with its regex (decision 0037).
#[test]
fn regexes_become_exact_globs() {
    let parse = |s: &str| regex_syntax::ParserBuilder::new().build().parse(s).unwrap();
    let cases: [(&str, Text, Option<&[&str]>); 13] = [
        (r"^[^_].*_", Text::Name, Some(&["[!_]*_*"])),
        (r"^apply_.*_effect$", Text::Name, Some(&["apply_*_effect"])),
        (r"^_\w*cache\w*$", Text::Name, Some(&["_*cache*"])),
        (r"^Py[A-Z][A-Za-z0-9_]*$", Text::Name, Some(&["Py[A-Z]*"])),
        (r"^_*(?:Async|Lazy)", Text::Name, None),
        (r"\basyncio\s*\.\s*to_thread$", Text::Name, Some(&["*.asyncio.to_thread", "asyncio.to_thread"])),
        (r"^(?:materialize|assert_result|.*_post_op)$", Text::Name, Some(&["*_post_op", "assert_result", "materialize"])),
        (r"(?:^|/)tests(?:/|$)", Text::Path, Some(&["**/tests", "**/tests/**"])),
        (r"^(?:api/)?src/core/query_plan(?:/|$)", Text::Path, None),
        (r"(?:^|/)batching/(?:.*/)?executor\.py$", Text::Path, None),
        (r"(?:^|/)graphql/", Text::Path, None),
        (r"(?i)cursor|^(?:db|conn)$", Text::Name, None),
        (r"^(?:ab|c)+$", Text::Name, Some(&[])),
    ];
    let samples = [
        "a_b", "_ab", "ab", "apply_x_effect", "apply__effect", "_my_cache_x", "cache", "PyResult", "Pyresult", "Py", "_Async", "__Lazy_x", "Lazy",
        "materialize", "x_post_op", "_post_op", "tests", "a/tests", "a/tests/b.py", "tests/b", "attests/b", "a/b/tests/c/d.py", "src/core/query_plan",
        "api/src/core/query_plan/x.py", "src/core/query_planx", "batching/executor.py", "a/batching/x/y/executor.py",
        "xbatching/executor.py", "graphql/a.py", "a/graphql/b/c.py", "graphqlx/a.py", "raw_CURSOR", "db", "dbx", "conn", "asyncio.to_thread", "x.asyncio.to_thread", "xasyncio.to_thread",
    ];
    for (re, text, expect) in cases {
        let got = globs(&parse(re), text);
        if expect == Some(&[]) {
            assert!(got.is_none(), "{re}: a repeated alternation has no glob");
            continue;
        }
        if let Some(expect) = expect {
            assert_eq!(got.as_ref().map(|(g, _, _)| g.iter().map(String::as_str).collect::<Vec<_>>()), Some(expect.to_vec()), "{re}");
        }
        let (gs, fold, _) = got.unwrap_or_else(|| panic!("{re} gave no globs"));
        let m = crate::code_rule_dsl::logic::strings::Matcher::new(if fold { "iglob" } else { "glob" }, &gs).unwrap();
        let r = regex::Regex::new(re).unwrap();
        for s in samples {
            let in_text = match text {
                Text::Name => !s.contains('/') && !s.contains(' '),
                _ => true,
            };
            if in_text {
                assert_eq!(m.is_match(s), r.is_match(s), "{re} on {s:?}: globs {gs:?}");
            }
        }
    }
}

type Json = serde_json::Value;

/// A finding as the replay compares it: (path, line, code), the code `None` where the oracle records none.
type Key = (String, u64, Option<String>);

/// One event the replay runs: an upstream linter call on files, and what it found.
struct Event {
    /// `recordings 1-6` (the baseline the 60 rules were converted against), `batches 7-8 and probes`, or
    /// `batches 9-10 API records`.
    group: &'static str,
    check: String,
    test: String,
    files: Vec<(String, String)>,
    /// The oracle's findings, or why they cannot be compared.
    want: Result<Vec<Key>, String>,
    /// Whether the oracle compares more than the keys (messages, metadata, categories, columns).
    keys_only: bool,
    /// The rule as the oracle ran it, or why it cannot be configured so.
    adjust: Result<Adjust, String>,
    /// Whether the oracle ran the linter unconfigured (a `source_gate` aside: a prefilter of the JSON rules, which
    /// changes no finding), its own path skips on and only the keys compared: what a hand-written rule, which has
    /// no options, replays.
    plain: bool,
    /// Whether the oracle ran the production entry (the suite plugin), which drops a hand-written rule's log-mode
    /// codes (`log_codes`).
    production: bool,
    /// What `adjust` is made from: events of a check with one setting run one program.
    setting: String,
}

/// The recordings of the data-layer port, pack test data (`packs/data-layer/upstream/lint/`, not in git).
fn port() -> PathBuf {
    pack_test_data("packs/data-layer/upstream/lint/authored/fixtures/host/data-layer-port")
}

/// Every event of the oracle (`fixtures/host/data-layer-port`): the recordings and probes, then the API records of
/// batches 9 and 10.
fn events() -> Vec<Event> {
    let mut out = recorded_events();
    out.extend(api_events());
    out
}

/// The recorded events (the upstream linters' tests), as `replay.ts` reads them: every batch's recording and probes.
fn recorded_events() -> Vec<Event> {
    let first = |name: &str| (1..=6).any(|b| name == format!("batch-{b:02}-recording.json"));
    let events = |name: &str| name.starts_with("batch-") && (name.ends_with("-recording.json") || name.ends_with("probes.json"));
    let mut paths: Vec<PathBuf> = std::fs::read_dir(port())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(events))
        .collect();
    paths.sort();
    let mut out = Vec::new();
    for p in paths {
        let recording: Json = serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
        let group = if first(&p.file_name().unwrap().to_string_lossy()) { "recordings 1-6" } else { "batches 7-8 and probes" };
        for event in recording["events"].as_array().into_iter().flatten() {
            if event.get("retained_reason").is_some() || event["upstream_passed"] != Json::Bool(true) {
                continue;
            }
            let files = if event.get("files").is_none_or(Json::is_null) { &recording["files"] } else { &event["files"] };
            let files: Vec<(String, String)> =
                files.as_array().into_iter().flatten().map(|f| (f["path"].as_str().unwrap().to_owned(), f["source"].as_str().unwrap().to_owned())).collect();
            let check = event["check"].as_str().unwrap().to_owned();
            let entry = event["entry"].as_str().unwrap_or_default();
            let truthy = |k: &str| event.get(k).is_some_and(|v| !v.is_null() && v != false && v.as_array().is_none_or(|a| !a.is_empty()));
            // `replay.ts` compares messages, metadata fields and categories where asked, and the backend checks' columns.
            let keys_only = truthy("compare_message") || truthy("compare_fields") || truthy("compare_clause") || check == "backend_type_strings";
            let want = absolute(&files).map_or_else(
                || {
                    Ok(event["findings"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .map(|f| (f["path"].as_str().unwrap().to_owned(), f["line"].as_u64().unwrap_or_default(), f["code"].as_str().map(str::to_owned)))
                        .collect())
                },
                Err,
            );
            let production = event["production_scope"] == true;
            let adjust = recorded_adjust(event, &check, entry, production);
            let config = event.get("oracle_config").filter(|c| !c.is_null());
            let gate_only = config.is_none_or(|c| c.as_object().is_some_and(|c| c.keys().all(|k| k == "source_gate")));
            let plain = gate_only && !truthy("compare_message") && !truthy("compare_fields") && event["path_skip_override"] != true;
            let setting = format!("{entry} {production} {} {} {}", event["oracle_config"], event["scope"], event["path_skip_override"]);
            out.push(Event { group, test: event["test"].as_str().unwrap_or_default().to_owned(), check, files, want, keys_only, adjust, plain, production, setting });
        }
    }
    out
}

/// A recorded event's rule as `replay.ts` runs it: outside production its scope is the event's and `oracleAnalyzer`
/// is on; the oracle's `source_gate`, `categories` (`category-<name>` options, each name in its first category) and
/// `options` set the options the policy declares, and, as in `replay.ts`, an oracle setting the policy declares no
/// option for is left out (the rule has no such switch: `lazy_architecture`'s `oracleAnalyzer`, say); the
/// escape-hatch analyzer calls drop `report_when`; and a `path_skip_override` (the test switched off the linter's
/// own path skips, which are the regex clauses' `paths`, not the scope) drops those `paths`. A signed allowlist is
/// checked by the host, not the rule: that is not replayed.
fn recorded_adjust(event: &Json, check: &str, entry: &str, production: bool) -> Result<Adjust, String> {
    let oracle = &event["oracle_config"];
    if oracle.get("allowlist_signature").is_some_and(|v| !v.is_null()) {
        return Err("a signed allowlist (the host's signature guard)".into());
    }
    let globs = |key: &str| event["scope"][key].as_array().into_iter().flatten().filter_map(|g| g.as_str().map(str::to_owned)).collect::<Vec<_>>();
    let scope = (!production).then(|| if globs("include").is_empty() { (vec![], vec![]) } else { (globs("include"), globs("exclude")) });
    let source_gate = oracle.get("source_gate").filter(|v| !v.is_null()).cloned();
    // No name is in two categories in the recordings, so the order categories are read in does not matter.
    let categories = oracle.get("categories").and_then(Json::as_object).map(|categories| {
        let mut assigned = BTreeSet::new();
        let mut out = BTreeMap::new();
        for (category, names) in categories {
            let names: Vec<Json> = names.as_array().into_iter().flatten().filter(|n| assigned.insert(n.to_string())).cloned().collect();
            out.insert(category.clone(), Json::Array(names));
        }
        out
    });
    let options = oracle.get("options").and_then(Json::as_object).cloned().unwrap_or_default();
    let report_when = check == "sql_grammar_escape_hatches" && entry != "plugin.reporter";
    let path_skip = event["path_skip_override"] == true;
    let policy = move |document: &mut Json| -> Result<bool, String> {
        let mut edited = false;
        for clause in document.get_mut("clauses").and_then(Json::as_array_mut).into_iter().flatten() {
            if path_skip && clause.get_mut("forbid").and_then(|f| f.get_mut("regex")).and_then(Json::as_object_mut).is_some_and(|r| r.remove("paths").is_some()) {
                edited = true;
            }
            let Some(define) = clause.get_mut("define").and_then(Json::as_object_mut) else { continue };
            if report_when && define.remove("report_when").is_some() {
                edited = true;
            }
            let Some(declares) = define.get("options").and_then(Json::as_object).cloned() else { continue };
            let mut config = define.get("config").and_then(Json::as_object).cloned().unwrap_or_default();
            if declares.contains_key("oracleAnalyzer") {
                config.insert("oracleAnalyzer".into(), Json::Bool(!production));
            }
            if let Some(gate) = source_gate.as_ref().filter(|_| declares.contains_key("sourceGate")) {
                config.insert("sourceGate".into(), gate.clone());
            }
            if let Some(categories) = &categories {
                for name in declares.keys().filter(|n| n.starts_with("category-")) {
                    config.insert(name.clone(), categories.get(&name["category-".len()..]).cloned().unwrap_or_else(|| Json::Array(Vec::new())));
                }
            }
            for (name, value) in options.iter().filter(|(name, _)| declares.contains_key(*name)) {
                config.insert(name.clone(), value.clone());
            }
            if !config.is_empty() {
                define.insert("config".into(), Json::Object(config));
            }
        }
        Ok(edited)
    };
    Ok(Adjust { scope, keep: keep(check, entry, production), policy: Some(Box::new(policy)) })
}

/// The API records of batches 9 and 10 (`batch-nine.ts`, `batch-ten.ts`): each linter entry point's result on its
/// files, the test passed, each distinct record once.
fn api_events() -> Vec<Event> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for name in ["batch-09-complete-api.json", "batch-10-complete-api.json.gz", "batch-10-file-contract-regressions.json", "batch-10-repair-regressions.json"] {
        let path = port().join(name);
        let bytes = if name.ends_with(".gz") {
            let mut out = Vec::new();
            std::io::Read::read_to_end(&mut flate2::read::GzDecoder::new(std::fs::File::open(&path).unwrap()), &mut out).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            out
        } else {
            std::fs::read(&path).unwrap()
        };
        let oracle: Json = serde_json::from_slice(&bytes).unwrap();
        let records = oracle.get("records").or_else(|| oracle.get("cases").filter(|c| c.is_array()));
        let passed = |test: &str| oracle["cases"].get(test).and_then(Json::as_array).is_none_or(|phases| phases.iter().all(|p| p["outcome"] == "passed"));
        for record in records.and_then(Json::as_array).into_iter().flatten() {
            let test = record["test"].as_str().unwrap_or_default().to_owned();
            let mut content = record.clone();
            content.as_object_mut().unwrap().remove("test");
            if !passed(&test) || !seen.insert(content.to_string()) {
                continue;
            }
            let check = record["check"].as_str().unwrap().to_owned();
            let entry = record["entry"].as_str().unwrap_or_default().to_owned();
            let files: Option<Vec<(String, String)>> = record["files"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|f| {
                    let source = f["source"].as_str().or_else(|| f["sourceSha256"].as_str().and_then(|s| oracle["sources"][s].as_str()));
                    source.map(|s| (f["path"].as_str().unwrap().to_owned(), s.to_owned()))
                })
                .collect();
            let (want, files) = match files {
                Some(files) => (absolute(&files).map_or_else(|| api_want(&check, &entry, &record["expected"], &files), Err), files),
                None => (Err("a file whose source is not recorded".into()), Vec::new()),
            };
            let production = record["production"] == true;
            let adjust = Ok(api_adjust(&check, &entry, &record["parameters"], production));
            let setting = if production { "production".to_owned() } else { format!("{entry} {}", record["parameters"]) };
            out.push(Event { group: "batches 9-10 API records", check, test, files, want, keys_only: true, adjust, plain: false, production, setting });
        }
    }
    out
}

/// Why an event whose files the oracle wrote at an absolute path (its pytest temporary directory) is not replayed:
/// the linter ran from a root the recording does not keep, and the replay's corpus is one directory.
fn absolute(files: &[(String, String)]) -> Option<String> {
    files.iter().any(|(path, _)| Path::new(path).is_absolute()).then(|| "a file at an absolute path: the oracle's root is not recorded".to_owned())
}

/// An API record's rule as `batch-nine.ts` and `batch-ten.ts` run it: outside production, every clause's options
/// configured with the entry point and the parameters, and every file in scope.
fn api_adjust(check: &str, entry: &str, parameters: &Json, production: bool) -> Adjust {
    if production {
        return Adjust::default();
    }
    let entry = Json::String(if check == "connection_service_architecture" && entry == "lint" { "all".into() } else { entry.into() });
    let parameters = Json::String(parameters.to_string());
    let policy = move |document: &mut Json| -> Result<bool, String> {
        for clause in document.get_mut("clauses").and_then(Json::as_array_mut).into_iter().flatten() {
            let Some(define) = clause.get_mut("define").and_then(Json::as_object_mut) else { continue };
            if define.get("options").is_none_or(Json::is_null) {
                continue;
            }
            let mut config = define.get("config").and_then(Json::as_object).cloned().unwrap_or_default();
            config.insert("entryPoint".into(), entry.clone());
            config.insert("parameters".into(), parameters.clone());
            define.insert("config".into(), Json::Object(config));
        }
        Ok(false)
    };
    Adjust { scope: Some((vec!["**/*".into()], Vec::new())), keep: None, policy: Some(Box::new(policy)) }
}

/// An API record's result as keys: rows of a path (`path`, `file_path`, `file`, or the one file), a line (`line`,
/// `line_number`) and a code (`code`, `rule`, `rule_id`) where it has one; or why it is not findings.
fn api_want(check: &str, entry: &str, expected: &Json, files: &[(String, String)]) -> Result<Vec<Key>, String> {
    let Some(rows) = expected.as_array() else { return Err("the oracle's result is an exception, not findings".into()) };
    rows.iter()
        .map(|row| {
            let Some(row) = row.as_object() else { return Err("findings recorded as text, not rows".into()) };
            let text = |keys: &[&str]| keys.iter().find_map(|k| row.get(*k).and_then(Json::as_str)).map(str::to_owned);
            let path = match text(&["path", "file_path", "file"]) {
                // The scan reports its temporary copy: `tmp/embedding_vector_orchestration_scan/<digest>/<path>`.
                Some(p) if check == "embedding_vector_orchestration" && entry == "scan_source" => {
                    p.strip_prefix("tmp/embedding_vector_orchestration_scan/").and_then(|r| r.split_once('/')).map_or(p.clone(), |(_, rest)| rest.to_owned())
                }
                Some(p) => p,
                None if files.len() == 1 => files[0].0.clone(),
                None => return Err("a finding without a path".into()),
            };
            let Some(line) = ["line", "line_number"].iter().find_map(|k| row.get(*k).and_then(Json::as_u64)) else { return Err("a finding without a line".into()) };
            Ok((path, line, text(&["code", "rule", "rule_id"])))
        })
        .collect()
}

/// The replay's clause filters (`replay.ts`), by check and entry.
fn keep(check: &str, entry: &str, production: bool) -> Option<Keep> {
    let entry = entry.to_owned();
    match check {
        "no_blanket_grammar_bypass" if !production => {
            let public = entry == "check_no_public_grammar_methods";
            Some(Box::new(move |c: &str| (c == "public-methods") == public))
        }
        "type_safety_patterns" if !production && ["check_function_signatures", "check_file_for_patterns"].contains(&entry.as_str()) => {
            let sig = entry == "check_function_signatures";
            Some(Box::new(move |c: &str| if sig { c.starts_with("signature-") } else { c.starts_with("text-") }))
        }
        "transaction_closures" if entry.ends_with(".visit") => {
            let prefix = if entry == "TransactionClosureLinter.visit" { "inline-" } else { "named-" };
            Some(Box::new(move |c: &str| c.starts_with(prefix)))
        }
        "sql_grammar_escape_hatches" if entry.starts_with("scan_usages") => Some(Box::new(|c: &str| c.starts_with("usage-"))),
        _ => None,
    }
}

/// What the replay counts, per group and check.
#[derive(Default)]
struct Row {
    events: usize,
    /// Events it can run: a rule file, comparable findings, a configuration that applies.
    replayable: usize,
    /// Replayable events whose kept clauses are all converted or authored, run.
    run: usize,
    exact: usize,
    /// Of the exact, those whose oracle compares more than (path, line, code), which the replay does not.
    keys_only: usize,
    errors: usize,
    /// Run events configured otherwise than the policy is, with an authored clause, which follows the policy's own
    /// options: their mismatches are listed apart.
    config_authored: usize,
    config_authored_exact: usize,
    /// Run events whose oracle (or program) gave one key more than once: findings are a set of keys (J1), so they
    /// count once.
    collapsed: usize,
    /// Why the other events were not run, by reason.
    not_run: BTreeMap<String, usize>,
}

impl Row {
    fn add(&mut self, o: &Row) {
        self.events += o.events;
        self.replayable += o.replayable;
        self.run += o.run;
        self.exact += o.exact;
        self.keys_only += o.keys_only;
        self.errors += o.errors;
        self.config_authored += o.config_authored;
        self.config_authored_exact += o.config_authored_exact;
        self.collapsed += o.collapsed;
        for (reason, n) in &o.not_run {
            *self.not_run.entry(reason.clone()).or_default() += n;
        }
    }

    fn line(&self) -> String {
        let mut line = format!(
            "events {}, replayable {}, run {}, exact {} (keys only {}), errors {}, config+authored {} (exact {}), duplicates collapsed {}",
            self.events, self.replayable, self.run, self.exact, self.keys_only, self.errors, self.config_authored, self.config_authored_exact, self.collapsed
        );
        if !self.not_run.is_empty() {
            let reasons: Vec<String> = self.not_run.iter().map(|(r, n)| format!("{r} {n}")).collect();
            line.push_str(&format!("; not run: {}", reasons.join(", ")));
        }
        line
    }
}

/// What replaying one event gave.
#[derive(Clone)]
enum Outcome {
    /// Not replayable, and why.
    Skipped(String),
    /// Replayable, not run: these clauses are still gapped.
    Gapped(Vec<String>),
    /// Replayable, and an error: the rule did not convert (an authored file's error; `run` false) or its run failed.
    Error { run: bool, error: String },
    /// Run: the oracle's findings and the program's, each a sorted set of keys (J1: several of one clause on one line
    /// are one), whether that collapsed some, and whether the event is configured with an authored clause, or its
    /// oracle compares more than the keys.
    Run { want: Vec<String>, got: Vec<String>, collapsed: bool, config_authored: bool, keys_only: bool },
}

/// The program an event runs: its check's hand-written rule, or its rule converted (with its authored file) as the
/// oracle configured it, whether the one or the other, and whether it is configured with an authored clause.
#[derive(Clone)]
struct Replayed {
    text: String,
    hand: bool,
    config_authored: bool,
}

/// Replays event `k` in `root/e<k>`: `replay_program`, then `replay_run`.
fn replay(k: usize, event: &Event, root: &Path) -> Outcome {
    match replay_program(event) {
        Ok(program) => replay_run(k, event, &program, root),
        Err(outcome) => outcome,
    }
}

/// The program `event` runs, or what replaying it gives without a run. Of the events of a check with findings to
/// compare, those of one `Event::setting` and `Event::plain` give one.
fn replay_program(event: &Event) -> Result<Replayed, Outcome> {
    let Some(rule) = rule_file(&event.check) else { return Err(Outcome::Skipped("no rule file".into())) };
    if let Err(reason) = &event.want {
        return Err(Outcome::Skipped(reason.clone()));
    }
    // A hand-written `.rerail` that lowers wins over the converted JSON. It has no options, so it replays the events
    // the oracle ran unconfigured (`Event::plain`).
    match hand_written(&event.check, true) {
        Some(_) if !event.plain => Err(Outcome::Skipped("configured (the hand-written rule has no options)".into())),
        Some(text) => Ok(Replayed { text, hand: true, config_authored: false }),
        None => {
            let adjust = event.adjust.as_ref().map_err(|reason| Outcome::Skipped(reason.clone()))?;
            let c = match convert(&rule, adjust) {
                Ok(c) => c,
                Err(Failure::Config(reason)) => return Err(Outcome::Skipped(reason)),
                Err(e @ Failure::Authored(_)) => return Err(Outcome::Error { run: false, error: e.to_string() }),
            };
            let gaps: Vec<String> = c.clauses.iter().filter(|(_, r)| r.is_err()).map(|(id, _)| id.clone()).collect();
            if !gaps.is_empty() {
                return Err(Outcome::Gapped(gaps));
            }
            let config_authored = c.configured && c.clauses.iter().any(|(_, r)| *r == Ok(Origin::Authored));
            Ok(Replayed { text: c.program, hand: false, config_authored })
        }
    }
}

/// Runs `program` over event `k`'s files in `root/e<k>`, and compares its findings with the oracle's. Reads the
/// environment `converted_rules_give_the_recorded_findings` documents.
fn replay_run(k: usize, event: &Event, program: &Replayed, root: &Path) -> Outcome {
    let Ok(want) = &event.want else { unreachable!("replay_program skips an event without findings to compare") };
    let Replayed { text: program, hand, config_authored } = program.clone();
    let dir = root.join(format!("e{k}"));
    write_files(&dir, event.files.iter().map(|(p, s)| (p.as_str(), s.as_str())));
    // The script scans the files a test gives it (`scan_files`), with no discovery: a rule's `.scope` selects
    // a repository's files, so here the files are given (`.scope given`).
    let program = format!("{program}\n.scope given\n");
    // `RERAIL_REPLAY_SHOW=a,b`: relations a and b are outputs too, and their rows are printed.
    let show: Vec<String> = std::env::var("RERAIL_REPLAY_SHOW").map(|s| s.split(',').map(str::to_owned).collect()).unwrap_or_default();
    let program = show.iter().fold(program, |p, r| format!("{p}\n.output {r}\n"));
    // `RERAIL_REPLAY_EXTRA=<file>`: `.rerail` rules added to every replayed program, to try a change to a rule.
    let program = match std::env::var("RERAIL_REPLAY_EXTRA") {
        Ok(f) => format!("{program}\n{}\n", std::fs::read_to_string(f).unwrap()),
        Err(_) => program,
    };
    // `RERAIL_REPLAY_PROFILE=<dir>`: each event's run profiled into <dir>/e<k> (`logic::profile`), to be summed.
    if let Ok(profiles) = std::env::var("RERAIL_REPLAY_PROFILE") {
        crate::code_rule_dsl::logic::profile::set(true);
        crate::code_rule_dsl::logic::profile::set_directory(&std::path::Path::new(&profiles).join(format!("e{k}")));
    }
    let mut got = match finding_keys(&program, &dir) {
        Ok(got) => got,
        Err(error) => return Outcome::Error { run: true, error },
    };
    for r in &show {
        match crate::code_rule_dsl::logic::plan::output::shown(&dir.join(".out"), r) {
            Ok(rows) => eprintln!("{} {r}:\n{rows:?}", event.test),
            Err(_) => eprintln!("{} {r}:\n(no relation)", event.test),
        }
    }
    // Where the oracle records no code, (path, line) only.
    let codeless = want.iter().any(|(_, _, code)| code.is_none());
    let key = |path: &str, line: u64, code: Option<&str>| match code {
        Some(code) if !codeless => format!("{path}:{line}:{code}"),
        _ => format!("{path}:{line}"),
    };
    let mut want: Vec<String> = want.iter().map(|(p, l, c)| key(p, *l, c.as_deref())).collect();
    // The suite plugin (a production event) drops a hand-written rule's log-mode codes.
    if event.production && hand {
        let log = log_codes(&event.check);
        got.retain(|(_, _, c)| !log.contains(c));
    }
    let mut got: Vec<String> = got.iter().map(|(p, l, c)| key(p, *l, Some(c))).collect();
    let n = (want.len(), got.len());
    want.sort();
    want.dedup();
    got.sort();
    got.dedup();
    let collapsed = n != (want.len(), got.len());
    Outcome::Run { want, got, collapsed, config_authored, keys_only: event.keys_only || codeless }
}

/// Each event's name in the baseline: `<group> | <check> | <n> | <test>`, `n` its index among the group's events of
/// that check and test (an API record's test can give several).
fn event_ids(events: &[Event]) -> Vec<String> {
    let mut seen = BTreeMap::<(&str, &str, &str), usize>::new();
    events
        .iter()
        .map(|e| {
            let n = seen.entry((e.group, &e.check, &e.test)).or_default();
            *n += 1;
            format!("{} | {} | {} | {}", e.group, e.check, *n - 1, e.test)
        })
        .collect()
}

/// The converted rules, with their authored files, on every event of the oracle (`events`), each configured as its
/// oracle ran (`recorded_adjust`, `api_adjust`); a check with a hand-written rule that lowers (`hand_written`) runs
/// that instead, on its unconfigured events (`Event::plain`), unless `RERAIL_REPLAY_CONVERTED` is set. Per group and
/// check: the events, those it can replay, those whose kept clauses are all converted or authored (run), how many
/// give the oracle's findings exactly as a set of (path, line, code) keys (J1: a key found twice is one; the events
/// where that collapsed some are counted), and why the rest were not run; then per check the clauses still gapped,
/// the first misses, and the mismatches of configured events with authored clauses. The result must be the
/// baseline's (`check_baseline`): worse or better fails, and `RERAIL_REPLAY_BLESS=1` records it.
/// `RERAIL_REPLAY_CHECK` (check names) and `RERAIL_REPLAY_RULE` (rule ids), comma-separated, select;
/// `RERAIL_REPLAY_EVENT` keeps the events whose name contains it; `RERAIL_REPLAY_MISSES` is how many misses are
/// printed (40); `RERAIL_REPLAY_SHOW` and `RERAIL_REPLAY_EXTRA` print relations' rows and add rules (`replay`).
/// `a_sample_of_the_replay_gives_the_recorded_findings` runs a sample of it with the library's tests.
#[test]
#[ignore = "data-layer packs disabled (packs/data-layer/DISABLED.md); was: runs every recorded event through the corpus runner (about 17 minutes)"]
fn converted_rules_give_the_recorded_findings() {
    let list = |var: &str| std::env::var(var).ok().map(|s| s.split(',').map(str::to_owned).collect::<Vec<_>>());
    let (checks, rules) = (list("RERAIL_REPLAY_CHECK"), list("RERAIL_REPLAY_RULE"));
    let selected = |check: &str| {
        (checks.is_none() && rules.is_none())
            || checks.as_ref().is_some_and(|c| c.iter().any(|c| c == check))
            || rules.as_ref().is_some_and(|r| r.iter().any(|r| *r == format!("data-layer-{}", check.replace('_', "-"))))
    };
    // `RERAIL_REPLAY_EVENT=<text>`: only the events whose name contains it.
    let only_event = std::env::var("RERAIL_REPLAY_EVENT").ok();
    let shown: usize = std::env::var("RERAIL_REPLAY_MISSES").ok().map_or(40, |n| n.parse().expect("RERAIL_REPLAY_MISSES: a count"));
    let mut per_check = BTreeMap::<(&'static str, String), Row>::new();
    let mut gapped = BTreeMap::<String, BTreeSet<String>>::new();
    let (mut misses, mut config_misses) = (Vec::new(), Vec::new());
    let (mut now, mut ran) = (Baseline::default(), BTreeSet::new());
    let root = crate::code_rule_dsl::fixtures::temp().with_extension("replay");
    let events = events();
    let ids = event_ids(&events);
    for (k, (event, id)) in events.iter().zip(&ids).enumerate() {
        if !selected(&event.check) || only_event.as_ref().is_some_and(|e| !event.test.contains(e)) {
            continue;
        }
        ran.insert(id.clone());
        let row = per_check.entry((event.group, event.check.clone())).or_default();
        row.events += 1;
        let outcome = replay(k, event, &root);
        row.replayable += usize::from(!matches!(outcome, Outcome::Skipped(_)));
        match outcome {
            Outcome::Skipped(reason) => *row.not_run.entry(reason.chars().take(120).collect()).or_default() += 1,
            Outcome::Gapped(gaps) => {
                *row.not_run.entry("clauses gapped".to_owned()).or_default() += 1;
                gapped.entry(event.check.clone()).or_default().extend(gaps);
            }
            Outcome::Error { run, error } => {
                row.run += usize::from(run);
                row.errors += 1;
                misses.push(format!("{} {}: error {error}", event.check, event.test));
                now.misses.insert(id.clone(), "error".to_owned());
            }
            Outcome::Run { want, got, collapsed, config_authored, keys_only } => {
                row.run += 1;
                row.config_authored += usize::from(config_authored);
                row.collapsed += usize::from(collapsed);
                if got == want {
                    row.exact += 1;
                    row.keys_only += usize::from(keys_only);
                    row.config_authored_exact += usize::from(config_authored);
                } else {
                    let miss = format!("{} {}: want {want:?} got {got:?}", event.check, event.test);
                    if config_authored { config_misses.push(miss) } else { misses.push(miss) }
                    now.misses.insert(id.clone(), "miss".to_owned());
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&root);
    let mut report = String::new();
    let mut sums = BTreeMap::<&str, Row>::new();
    for ((group, check), row) in &per_check {
        report.push_str(&format!("  {group} {check}: {}\n", row.line()));
        for key in [*group, "all"] {
            sums.entry(key).or_default().add(row);
        }
        now.counts.insert(((*group).to_owned(), check.clone()), [row.events, row.replayable, row.run, row.exact, row.errors]);
    }
    for (group, sum) in &sums {
        report.push_str(&format!("total ({group}): {}\n", sum.line()));
    }
    report.push_str("\nclauses still gapped, by check:\n");
    for (check, clauses) in &gapped {
        report.push_str(&format!("  {check}: {}\n", clauses.iter().cloned().collect::<Vec<_>>().join(", ")));
    }
    println!("{report}");
    println!("misses: {} (the first {})", misses.len(), shown.min(misses.len()));
    for m in misses.iter().take(shown) {
        println!("{m}");
    }
    println!("\nconfigured events with authored clauses that miss: {} (the first {})", config_misses.len(), shown.min(config_misses.len()));
    for m in config_misses.iter().take(shown) {
        println!("{m}");
    }
    // A selection of checks compares their counts; a selection of events, only whether each is exact.
    let whole = checks.is_none() && rules.is_none() && only_event.is_none();
    let counted = |key: &(String, String)| only_event.is_none() && selected(&key.1);
    check_baseline(&now, &ran, &counted, whole);
}

/// Events per check the replay sample runs: one that finds something, one that finds nothing.
const SAMPLED: usize = 2;

/// A sample of the replay (`converted_rules_give_the_recorded_findings`, ignored for its time), run with the library's
/// tests: per group and check, up to `SAMPLED` events the baseline records exact (`sample_check`). Each must give the
/// oracle's findings exactly: a broken authored file, hand-written rule or converter fails here. The checks share a
/// few threads, each keeping its own prepared programs.
#[test]
#[ignore = "data-layer packs disabled (packs/data-layer/DISABLED.md)"]
fn a_sample_of_the_replay_gives_the_recorded_findings() {
    // Every check's sampled events through its prepared programs: about 11 minutes on CI's 4-vCPU runner (2 cores,
    // hyperthreaded) beside the rest of its leg, past a test's 10. More than that, never hours.
    crate::test_watchdog::allow(std::time::Duration::from_secs(1500));
    let start = std::time::Instant::now();
    let baseline = Baseline::read().unwrap_or_else(|e| panic!("{e}"));
    let events = events();
    let ids = event_ids(&events);
    let root = crate::code_rule_dsl::fixtures::temp().with_extension("replay-sample");
    let _ = std::fs::remove_dir_all(&root);
    // Per group and check, its events with findings to compare that the baseline records exact.
    let mut by_check = BTreeMap::<(&str, &str), Vector<usize>>::new();
    for (k, (event, id)) in events.iter().zip(&ids).enumerate() {
        // `RERAIL_REPLAY_CHECK`: only the checks whose group or name holds it (one check, to time or profile it).
        let named = std::env::var("RERAIL_REPLAY_CHECK").map_or(true, |c| event.group.contains(&c) || event.check.contains(&c));
        if event.want.is_ok() && !baseline.misses.contains_key(id) && named {
            by_check.entry((event.group, &event.check)).or_default().push(k);
        }
    }
    let checks = by_check.len();
    let queue = std::sync::Mutex::new(by_check.into_iter().collect::<Vec<_>>());
    let next = || queue.lock().expect("the sample's checks").pop();
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8);
    // Per check: the events run, the failures, the time taken.
    let sampled: Vec<(usize, Vec<String>, std::time::Duration, String)> = std::thread::scope(|s| {
        let workers: Vec<_> = (0..threads)
            .map(|k| {
                // Named as a test's thread is, so each worker runs on a store of its own (`test_store::own`), not on
                // the process's, which every worker would share.
                std::thread::Builder::new().name(format!("convert::tests::replay_sample_{k}")).spawn_scoped(s, || {
                    let mut out = Vec::new();
                    while let Some(((group, check), ks)) = next() {
                        let begun = std::time::Instant::now();
                        let (run, failures) = sample_check(&events, &ids, &ks, &baseline, &root);
                        out.push((run, failures, begun.elapsed(), format!("{group} | {check}")));
                    }
                    out
                })
                .expect("a sample thread")
            })
            .collect();
        workers.into_iter().flat_map(|w| w.join().expect("a sample thread")).collect()
    });
    let _ = std::fs::remove_dir_all(&root);
    let run: usize = sampled.iter().map(|(run, ..)| run).sum();
    let failures: Vec<&str> = sampled.iter().flat_map(|(_, failures, ..)| failures.iter().map(String::as_str)).collect();
    let mut slowest: Vec<(std::time::Duration, &str)> = sampled.iter().map(|(_, _, took, check)| (*took, check.as_str())).collect();
    slowest.sort_by(|a, b| b.cmp(a));
    let slowest: Vec<String> = slowest.iter().take(5).map(|(took, check)| format!("{check} {took:.1?}")).collect();
    println!("replay sample: {run} events of {checks} checks, on {threads} threads, in {:.1?}; slowest: {}", start.elapsed(), slowest.join(", "));
    assert!(run > 0, "the replay sample ran no event");
    assert!(failures.is_empty(), "{} of the replay sample's {run} events do not give the recorded findings:\n{}", failures.len(), failures.join("\n"));
}

/// The replay sample of one check, of its events `ks`: the first that finds something, then the first that finds
/// nothing, then any that finds a code the others do not, up to `SAMPLED`, all of the first one's setting so they run
/// one program. Gaps the baseline records (fewer events run than replayable) are not run. Returns how many events
/// ran, and the failures.
fn sample_check(events: &[Event], ids: &[String], ks: &[usize], baseline: &Baseline, root: &Path) -> (usize, Vec<String>) {
    let mut programs = std::collections::HashMap::<(&str, bool), Result<Replayed, Outcome>>::new();
    let mut setting: Option<&str> = None;
    // The codes found (`""` where the oracle records none), and whether an event that finds nothing ran.
    let (mut codes, mut nothing) = (BTreeSet::<&str>::new(), false);
    let (mut run, mut failures) = (0, Vec::new());
    for pass in ["something", "nothing", "a new code"] {
        for &k in ks {
            let (event, id) = (&events[k], &ids[k]);
            let Ok(want) = &event.want else { unreachable!("the sample's events have findings to compare") };
            if run == SAMPLED {
                return (run, failures);
            }
            if setting.is_some_and(|s| s != event.setting) {
                continue;
            }
            let found: BTreeSet<&str> = want.iter().map(|(_, _, code)| code.as_deref().unwrap_or_default()).collect();
            let wanted = match pass {
                "something" => codes.is_empty() && !found.is_empty(),
                "nothing" => !nothing && found.is_empty(),
                _ => !found.is_subset(&codes),
            };
            if !wanted {
                continue;
            }
            let program = programs.entry((&event.setting, event.plain)).or_insert_with(|| replay_program(event)).clone();
            match program.map_or_else(|outcome| outcome, |program| replay_run(k, event, &program, root)) {
                Outcome::Skipped(_) => continue,
                Outcome::Gapped(gaps) => {
                    let [_, replayable, recorded_run, ..] = baseline.counts.get(&(event.group.to_owned(), event.check.clone())).copied().unwrap_or_default();
                    if replayable > recorded_run {
                        continue;
                    }
                    failures.push(format!("{id}: clauses gapped: {}", gaps.join(", ")));
                }
                Outcome::Error { error, .. } => failures.push(format!("{id}: error {error}")),
                Outcome::Run { want, got, .. } => {
                    if got != want {
                        failures.push(format!("{id}: want {want:?} got {got:?}"));
                    }
                }
            }
            run += 1;
            setting = Some(&event.setting);
            nothing |= found.is_empty();
            codes.extend(found);
        }
    }
    (run, failures)
}

/// Writes `files` (path, source) under `dir`, which is made though there are none (an event of no files is an empty
/// corpus).
fn write_files<'a>(dir: &Path, files: impl IntoIterator<Item = (&'a str, &'a str)>) {
    std::fs::create_dir_all(dir).unwrap();
    for (path, source) in files {
        let p = dir.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, source).unwrap();
    }
}

/// A program's findings over the files under `dir` (the corpus runner), each `path:line:code`.
fn findings(program: &str, dir: &Path) -> Result<Vec<String>, String> {
    Ok(finding_keys(program, dir)?.into_iter().map(|(path, line, code)| format!("{path}:{line}:{code}")).collect())
}

/// A program's findings over the files under `dir`: (path, line, code). On the device as the CLI places it
/// (`tools::cli_in`): `RERAIL_DEVICE=metal` (by price) or `always` (wherever it can), on the process's GPU, whichever
/// backend it is; else on the CPU.
fn finding_keys(program: &str, dir: &Path) -> Result<Vec<(String, u64, String)>, String> {
    use crate::code_rule_dsl::typing::file_local::Binding;
    let out = dir.join(".out");
    let binding = if std::env::var("RERAIL_DEVICE").is_ok_and(|v| v == "metal" || v == "always") { Binding::Metal } else { Binding::Cpu };
    super::super::plan::corpus::run(program, dir, None, &out, "program", binding, 1 << 18).map_err(|e| e.to_string())?;
    // Every output is in the image, empty or not: no `violation` is a program without violations.
    let outputs = crate::code_rule_dsl::logic::plan::output::Outputs::open(&out).map_err(|e| format!("violation: {e}"))?;
    let violation = outputs.get("violation").ok_or("violation: no such relation")?;
    let mut keys: Vec<(String, u64, String)> = violation
        .rows()
        .map(|r| (r.get(3).to_string(), r.get(4).int().and_then(|l| u64::try_from(l).ok()).unwrap_or_default(), r.get(2).to_string()))
        .collect();
    keys.sort();
    Ok(keys)
}

/// `has` filters its ancestor, the node it is at, by that node's kinds, not the descendant's: the executor's typed
/// parameters (a `has` within the `parameters` field) and the tag conditions (a `has` from the condition) are
/// found as W finds them.
#[test]
#[ignore = "data-layer packs disabled (packs/data-layer/DISABLED.md)"]
fn has_filters_the_ancestor_by_its_own_kinds() {
    let path = "l2070_batching/executor.py";
    let source = "def run(step: ServerPlanStep, other: int):\n    if step_tags(step):\n        pass\n    if \"x\" in step_tags(step):\n        pass\n";
    let rule = rule_file("serverplan_target_architecture").unwrap();
    let c = convert_over(&rule, &Adjust::default(), None).unwrap();
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("has-ancestor");
    let _ = std::fs::remove_dir_all(&dir);
    write_files(&dir, [(path, source)]);
    let mut got = findings(&c.program, &dir).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    got.sort();
    // W, on the same source: its findings of the clauses converted (its lines 0-based).
    let compiled = crate::code_rule_dsl::rule_api::compile(&std::fs::read_to_string(&rule).unwrap(), "json", CAPABILITIES).unwrap();
    let result = crate::code_rule_dsl::test_support::evaluate_file(&compiled, "python", path, source);
    let converted: BTreeSet<&str> = c.clauses.iter().filter(|(_, r)| r.is_ok()).map(|(id, _)| id.as_str()).collect();
    let mut w: Vec<String> = result["violations"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v["clauseId"].as_str().is_some_and(|id| converted.contains(id)))
        .map(|v| format!("{path}:{}:{}", v["span"]["startLine"].as_u64().unwrap() + 1, v["code"].as_str().unwrap()))
        .collect();
    w.sort();
    let want = [format!("{path}:1:SPTA006"), format!("{path}:2:SPTA007"), format!("{path}:4:SPTA007")];
    assert_eq!(w, want, "W");
    assert_eq!(got, want);
}

/// A converted rule's findings on one file, and W's of the clauses converted (its lines 0-based), each sorted.
fn converted_and_w(rule: &Path, path: &str, source: &str, name: &str) -> (Vec<String>, Vec<String>) {
    let c = convert_over(rule, &Adjust::default(), None).unwrap();
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension(name);
    let _ = std::fs::remove_dir_all(&dir);
    write_files(&dir, [(path, source)]);
    let mut got = findings(&c.program, &dir).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let compiled = crate::code_rule_dsl::rule_api::compile(&std::fs::read_to_string(rule).unwrap(), "json", CAPABILITIES).unwrap();
    let result = crate::code_rule_dsl::test_support::evaluate_file(&compiled, "python", path, source);
    let converted: BTreeSet<&str> = c.clauses.iter().filter(|(_, r)| r.is_ok()).map(|(id, _)| id.as_str()).collect();
    let mut w: Vec<String> = result["violations"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v["clauseId"].as_str().is_some_and(|id| converted.contains(id)))
        .map(|v| format!("{path}:{}:{}", v["span"]["startLine"].as_u64().unwrap() + 1, v["code"].as_str().unwrap()))
        .collect();
    for keys in [&mut got, &mut w] {
        keys.sort();
        keys.dedup();
    }
    (got, w)
}

/// A metavariable bound around a helper relation (an `any` branch, a `not`) is a column of it, passed in: here the
/// call's argument must be the name the assignment binds (`$X`), as W finds, not any name: `x = f(x)` is SAME, and
/// `y = f(z)`, whose argument is not `$X`, is OTHER (the negation). The constructor rule's "parameter named
/// `$PARAM`" was such a helper.
#[test]
fn helpers_take_the_metavariables_bound_around_them() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("metavariables");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let rule = dir.join("probe.json");
    let same = serde_json::json!({"any": [{"pattern": "$X"}, {"kind": "call", "has": {"field": "arguments", "stopBy": "neighbor", "has": {"pattern": "$X", "stopBy": "neighbor"}}}]});
    let clause = |id: &str, code: &str, right: Json| {
        serde_json::json!({"id": id, "forbid": {"ast": {"language": "python", "rule": {"all": [
            {"kind": "assignment"},
            {"has": {"field": "left", "stopBy": "neighbor", "pattern": "$X"}},
            {"has": {"field": "right", "stopBy": "neighbor", "all": [{"kind": "call"}, right]}},
        ]}}}, "violation": {"anchor": "witness.span", "code": code, "message": id}})
    };
    let policy = serde_json::json!({"format": "rerail.policy/v1", "id": "probe", "revision": 1, "mode": "block", "scope": {"include": ["**/*.py"], "exclude": []},
        "clauses": [clause("same", "SAME", same.clone()), clause("other", "OTHER", serde_json::json!({"not": same}))]});
    std::fs::write(&rule, policy.to_string()).unwrap();
    let (got, w) = converted_and_w(&rule, "a.py", "x = f(x)\ny = f(z)\n", "metavariables-run");
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(w, ["a.py:1:SAME", "a.py:2:OTHER"], "W");
    assert_eq!(got, w);
}

/// A clause that fails after emitting relations takes them back: the emitter is as it was before the clause.
#[test]
fn a_failed_clause_leaves_nothing() {
    let mut e = Emitter::new(GrammarDialect::Python);
    e.clause(|e| {
        e.rule("in_scope($d)", "d: int", vec!["doc($d, _, _)".into()]);
        Ok(())
    })
    .unwrap();
    let before = e.program(&["violation"]);
    let r = e.clause(|e| {
        let m = e.relation(vec![vec!["node(_, $n, \"call\", _, _)".to_owned()], vec!["node(_, $n, \"attribute\", _, _)".to_owned()]], 0, "$n");
        e.kindset(&[e.kinds.kind_id("call")].into())?;
        e.approx.insert("an approximation".into());
        gap(format!("after {m}"))
    });
    assert!(r.is_err());
    assert_eq!(e.program(&["violation"]), before);
    assert!(e.approx.is_empty());
}

/// Every converted program holds only what `violation` reaches: no rule, declaration, input or kind set of a
/// clause that failed, or of a branch it did not use. Over every rule of the pack, many with failed clauses.
#[test]
#[ignore = "data-layer packs disabled (packs/data-layer/DISABLED.md)"]
fn converted_programs_hold_only_what_violation_reaches() {
    let mut failed = 0;
    for path in rule_files() {
        let c = convert_over(&path, &Adjust::default(), None).unwrap();
        failed += c.clauses.iter().filter(|(_, r)| r.is_err()).count();
        let prog = crate::code_rule_dsl::logic::rr::parse_version(&c.program).unwrap();
        let head = |r: crate::code_rule_dsl::logic::program_image::RuleRef<'_>| prog.rel_name(r.head().rel()).to_owned();
        let (mut reached, mut todo) = (BTreeSet::new(), vec!["violation".to_owned()]);
        while let Some(rel) = todo.pop() {
            if reached.insert(rel.to_string()) {
                todo.extend(prog.rules().filter(|r| head(*r) == rel).flat_map(|r| r.reads().map(|a| prog.rel_name(a.rel()).to_owned()).collect::<Vec<_>>()));
            }
        }
        let id = path.display();
        for r in prog.rules() {
            assert!(reached.contains(&head(r)), "{id}: {} is not reached", head(r));
        }
        for rel in prog.declared_names().into_iter().chain(prog.input_names()) {
            assert!(reached.contains(&rel), "{id}: {rel} is declared and not reached");
        }
        let nearest = prog.rules().flat_map(|r| r.body()).filter_map(|l| match l.view() {
            crate::code_rule_dsl::logic::program_image::Lit::Nearest { kindset, .. } => Some(prog.text(kindset).to_owned()),
            _ => None,
        });
        let sets: BTreeSet<String> = reached.iter().filter_map(|r| crate::code_rule_dsl::logic::front::axis(r).map(|(set, _)| set)).map(str::to_owned).chain(nearest).collect();
        for set in crate::code_rule_dsl::logic::program_image::fields::ProgramFields::kindsets(&*prog).keys() {
            assert!(sets.contains(set), "{id}: kind set {set} is not read");
        }
    }
    assert!(failed > 0, "some clause failed");
}

/// The target architecture rule, its executor fixture, and an authored file for it: `executor-parameters` (which
/// converts) written again as an `if` in a function named `run`, and `required-contracts` (SQL stages) as the
/// module's first line.
const TARGET: &str = "serverplan_target_architecture";
const TARGET_ID: &str = "data-layer-serverplan-target-architecture";
const EXECUTOR: (&str, &str) = ("l2070_batching/executor.py", "def run(step: ServerPlanStep, other: int):\n    if step_tags(step):\n        pass\n    if \"x\" in step_tags(step):\n        pass\n");
const TARGET_AUTHORED: &str = r#"
.decl in_scope(d: number)
.decl violation(rule: symbol, clause: symbol, code: symbol, path: symbol, line: number)
.output violation
.decl executor_parameters_def(kind: symbol)
executor_parameters_def("function_definition").
.decl executor_parameters_run(f: node)
executor_parameters_run(f) :- node(_, f, "function_definition", _, _), field(f, "name", x), text(x, "run").
violation("data-layer-serverplan-target-architecture", "executor-parameters", "SPTA006", p, l) :-
    node(d, s, "if_statement", _, _), inside(s, f, executor_parameters_def), executor_parameters_run(f), in_scope(d), doc(d, p, _), node_line_number(s, l).
.decl required_contracts_module(d: number)
required_contracts_module(d) :- node(d, _, "module", _, _).
violation("data-layer-serverplan-target-architecture", "required-contracts", "SPTA001", p, 1) :- required_contracts_module(d), in_scope(d), doc(d, p, _).
"#;

/// An authored clause replaces the converter's, a relational one is given, and a clause the run leaves out is
/// dropped with its helpers.
#[test]
#[ignore = "data-layer packs disabled (packs/data-layer/DISABLED.md)"]
fn authored_clauses_replace_the_converters() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("authored");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(format!("{TARGET_ID}.rerail")), TARGET_AUTHORED).unwrap();
    let rule = rule_file(TARGET).unwrap();
    let c = convert_over(&rule, &Adjust::default(), Some(&dir)).unwrap();
    let origin = |c: &Converted, id: &str| c.clauses.iter().find(|(c, _)| c == id).map(|(_, r)| r.clone());
    assert_eq!(origin(&c, "executor-parameters"), Some(Ok(Origin::Authored)));
    assert_eq!(origin(&c, "required-contracts"), Some(Ok(Origin::Authored)));
    assert_eq!(origin(&c, "tag-conditions"), Some(Ok(Origin::Converted)));
    assert_eq!(c.program.lines().filter(|l| l.contains("\"executor-parameters\"")).count(), 1, "{}", c.program);
    let run = dir.join("run");
    write_files(&run, [EXECUTOR]);
    let mut got = findings(&c.program, &run).unwrap();
    got.sort();
    let at = |l: usize, code: &str| format!("{}:{l}:{code}", EXECUTOR.0);
    assert_eq!(got, [at(1, "SPTA001"), at(2, "SPTA006"), at(2, "SPTA007"), at(4, "SPTA006"), at(4, "SPTA007")]);
    let without = Adjust { keep: Some(Box::new(|c: &str| c != "executor-parameters")), ..Adjust::default() };
    let c = convert_over(&rule, &without, Some(&dir)).unwrap();
    assert_eq!(origin(&c, "executor-parameters"), None);
    assert!(!c.program.contains("executor-parameters") && !c.program.contains("executor_parameters_"), "{}", c.program);
    let _ = std::fs::remove_dir_all(&dir);
}

/// What an authored file may not do is a named error.
#[test]
#[ignore = "data-layer packs disabled (packs/data-layer/DISABLED.md)"]
fn overlay_errors_are_named() {
    let rule = rule_file(TARGET).unwrap();
    let c = convert_over(&rule, &Adjust::default(), None).unwrap();
    let converted = crate::code_rule_dsl::logic::rr::parse_version(&c.program).unwrap();
    let clauses: Vec<String> = c.clauses.iter().map(|(c, _)| c.clone()).collect();
    let head = ".decl node(d: number, n: node, kind: symbol, start: number, end: number)\n.decl doc(d: number, path: symbol, module: symbol)\n.decl in_scope(d: number)\n.decl violation(rule: symbol, clause: symbol, code: symbol, path: symbol, line: number)\n";
    let violation = |rule: &str, clause: &str, body: &str| format!("violation({}, {}, \"X\", p, 1) :- {body}, node(d, n, _, _, _), doc(d, p, _).\n", quote(rule), quote(clause));
    let ok = |body: &str| violation(TARGET_ID, "executor-parameters", body);
    let cases = [
        (format!("{head}.decl m5(n: node)\nm5(n) :- node(_, n, \"call\", _, _).\n{}", ok("m5(n)")), "a name the converter makes"),
        (format!("{head}.decl k1(kind: symbol)\nk1(\"call\").\n{}", ok("node(_, n, \"call\", _, _), inside(n, a, k1)")), "kind set k1 has a name the converter makes"),
        (format!("{head}{}", violation("data-layer-other", "executor-parameters", "in_scope(d)")), "a violation of rule"),
        (format!("{head}{}", violation(TARGET_ID, "no-such-clause", "in_scope(d)")), "which the policy has not"),
        (format!("{}.decl text(n: node)\n{}", head, ok("text(n)")), "other columns than the converter's"),
        (format!("{head}in_scope(d) :- doc(d, _, _).\n{}", ok("in_scope(d)")), "read it only"),
        (format!("{head}{}", ok("executor_parameters_undeclared(n)")), "is read and not declared"),
        (format!("{head}.decl executor_parameters_empty(n: node)\n{}", ok("executor_parameters_empty(n)")), "nothing derives or inputs it"),
        (format!("{head}.decl report_when_gt(k: number)\nreport_when_gt(3).\n{}", ok("report_when_gt(_)")), "read it only"),
    ];
    for (text, error) in cases {
        let authored = crate::code_rule_dsl::logic::rr::parse_version(&text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
        match overlay(&converted, &authored, TARGET_ID, &clauses, &|_| true) {
            Ok(_) => panic!("no error, wanted {error:?}:\n{text}"),
            Err(e) => assert!(e.contains(error), "{e}, wanted {error:?}:\n{text}"),
        }
    }
}

/// The report gate: `report_when_gt(k)` holds `k` where the policy, as the run configures it, has
/// `report_when: {count: {gt: k}}`, and nothing where the run drops it; an authored file gates on it, and the
/// converter leaves a gated policy's clauses to the file.
#[test]
#[ignore = "data-layer packs disabled (packs/data-layer/DISABLED.md)"]
fn the_report_gate_is_given() {
    const ID: &str = "data-layer-sql-grammar-escape-hatches";
    let authored = format!(
        r#"
.decl in_scope(d: number)
.decl report_when_gt(k: number)
.decl violation(rule: symbol, clause: symbol, code: symbol, path: symbol, line: number)
.decl usage_0_witness(p: symbol, l: number)
usage_0_witness(p, l) :- node(d, n, "call", _, _), in_scope(d), doc(d, p, _), node_line_number(n, l).
.decl usage_0_quiet(k: number)
usage_0_quiet(k) :- report_when_gt(k), c = count : {{ usage_0_witness(_, _) }}, c <= k.
violation("{ID}", "usage-0", "escape_hatch", p, l) :- usage_0_witness(p, l), !usage_0_quiet(_).
"#
    );
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("report-gate");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(format!("{ID}.rerail")), authored).unwrap();
    let run = dir.join("run");
    write_files(&run, [("impl/a.py", "f()\ng()\n")]);
    let rule = rule_file("sql_grammar_escape_hatches").unwrap();
    let everywhere = || Some((vec!["**/*".to_owned()], Vec::new()));
    // As the policy is: the gate is 16, two findings are under it, and the converter gives no clause of its own.
    let gated = convert_over(&rule, &Adjust { scope: everywhere(), ..Adjust::default() }, Some(&dir)).unwrap();
    assert!(gated.program.contains("report_when_gt(16)."), "{}", gated.program);
    assert!(gated.clauses.iter().all(|(c, r)| c == "usage-0" || r.is_err()), "{:?}", gated.clauses);
    assert_eq!(findings(&gated.program, &run).unwrap(), Vec::<String>::new());
    // As the escape-hatch analyzer calls run it, without the gate: the declaration and no row.
    let drop: PolicyEdit = Box::new(|document| {
        for clause in document["clauses"].as_array_mut().unwrap() {
            if let Some(define) = clause.get_mut("define").and_then(Json::as_object_mut) {
                define.remove("report_when");
            }
        }
        Ok(true)
    });
    let open = convert_over(&rule, &Adjust { scope: everywhere(), policy: Some(drop), ..Adjust::default() }, Some(&dir)).unwrap();
    assert!(open.program.contains(".decl report_when_gt(k: number)") && !open.program.contains("report_when_gt(16)"), "{}", open.program);
    let mut got = findings(&open.program, &run).unwrap();
    got.sort();
    assert_eq!(got, ["impl/a.py:1:escape_hatch", "impl/a.py:2:escape_hatch"]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The options, as the run resolves them, are given to the authored file (`option_on`, `option_item`), and a clause
/// whose matcher is under `when: {option: …}` is marked: `data-layer-transaction-patterns`' `category-1` is only
/// for `oracleAnalyzer` on (off at the defaults), and lists its names in `category-LEGITIMATE`.
#[test]
#[ignore = "data-layer packs disabled (packs/data-layer/DISABLED.md)"]
fn the_options_are_given() {
    const ID: &str = "data-layer-transaction-patterns";
    let rule = rule_file("transaction_patterns").unwrap();
    let plain = convert_over(&rule, &Adjust::default(), None).unwrap();
    assert_eq!(plain.clauses.iter().find(|(c, _)| c == "category-1").map(|(_, r)| r.clone()), Some(Ok(Origin::Converted)));
    assert_eq!(plain.when.get("category-1").map(|v| v.as_slice()), Some(&[r#"{"option":{"oracleAnalyzer":true}}"#.to_owned()][..]));
    let authored = format!(
        r#"
.decl in_scope(d: number)
.decl option_on(name: symbol)
.decl violation(rule: symbol, clause: symbol, code: symbol, path: symbol, line: number)
.decl category_1_def(n: node, s: symbol)
category_1_def(n, s) :- node(_, n, "function_definition", _, _), field(n, "name", x), text(x, s).
violation("{ID}", "category-1", "TEST", p, l) :- option_on("oracleAnalyzer"), category_1_def(n, s), option_item("category-LEGITIMATE", _, s), node(d, n, _, _, _), in_scope(d), doc(d, p, _), node_line_number(n, l).
"#
    );
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("options");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(format!("{ID}.rerail")), authored).unwrap();
    let everywhere = || Some((vec!["**/*".to_owned()], Vec::new()));
    // Each run in a directory of its own: a second corpus run over one output directory in a process decodes
    // its symbols with the first run's atoms.
    let tests = |program: &str, name: &str| {
        let run = dir.join(name);
        write_files(&run, [("impl/a.py", "def __enter__(self):\n    pass\ndef __exit__(self):\n    pass\n")]);
        findings(program, &run).unwrap().into_iter().filter(|f| f.ends_with(":TEST")).collect::<Vec<_>>()
    };
    // The defaults: `oracleAnalyzer` off, `category-LEGITIMATE` its default list.
    let defaults = convert_over(&rule, &Adjust { scope: everywhere(), ..Adjust::default() }, Some(&dir)).unwrap();
    let enter_item = |program: &str| program.lines().any(|l| l.starts_with(r#"option_item("category-LEGITIMATE", "#) && l.ends_with(r#", "__enter__")."#));
    assert!(enter_item(&defaults.program), "{}", defaults.program);
    assert!(!defaults.program.contains(r#"option_on("oracleAnalyzer")."#), "{}", defaults.program);
    assert_eq!(tests(&defaults.program, "defaults"), Vec::<String>::new());
    // As an analyzer event configures it: `oracleAnalyzer` on, the category one name.
    let configure: PolicyEdit = Box::new(|document| {
        for clause in document["clauses"].as_array_mut().unwrap() {
            let Some(define) = clause.get_mut("define").and_then(Json::as_object_mut) else { continue };
            if define.get("options").is_some_and(|o| o.get("oracleAnalyzer").is_some()) {
                define.insert("config".into(), serde_json::json!({"oracleAnalyzer": true, "category-LEGITIMATE": ["__exit__"]}));
            }
        }
        Ok(false)
    });
    let analyzer = convert_over(&rule, &Adjust { scope: everywhere(), policy: Some(configure), ..Adjust::default() }, Some(&dir)).unwrap();
    assert!(analyzer.configured);
    assert!(analyzer.program.contains(r#"option_on("oracleAnalyzer")."#) && !enter_item(&analyzer.program), "{}", analyzer.program);
    assert_eq!(tests(&analyzer.program, "analyzer"), ["impl/a.py:3:TEST"]);
    // JSON options, by pointer, as W's `json_extract` reads `parameters`.
    let mut leaves = Vec::new();
    json_leaves(&serde_json::json!({"connectionPath": "a", "lineCounts": {"x/y.py": 3}, "probe": [true]}), String::new(), &mut leaves);
    let leaves: Vec<(String, String)> = leaves.into_iter().map(|(p, v)| (p, v.as_str().map_or_else(|| v.to_string(), str::to_owned))).collect();
    let want = [("/connectionPath", "a"), ("/lineCounts/x~1y.py", "3"), ("/probe/0", "true")].map(|(p, v)| (p.to_owned(), v.to_owned()));
    assert_eq!(leaves, want);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The replay's recorded result (`replay_baseline.txt`): per group and check, `count | <group> | <check> | events
/// replayable run exact errors`; then each replayable event that is not exact (`event_ids`), `miss | <event>` (it
/// ran and gave other findings) or `error | <event>`.
#[derive(Default)]
struct Baseline {
    counts: BTreeMap<(String, String), [usize; 5]>,
    /// Event → `miss` or `error`.
    misses: BTreeMap<String, String>,
}

impl Baseline {
    fn path() -> PathBuf {
        crate::source_tree::native().join("crates/boot/src/code_rule_dsl/logic/convert/replay_baseline.txt")
    }

    /// The recorded baseline, or why it does not read.
    fn read() -> Result<Baseline, String> {
        let path = Baseline::path();
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut out = Baseline::default();
        for line in text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
            let bad = || format!("{}: not a baseline line: {line}", path.display());
            match line.split_once(" | ") {
                Some(("count", rest)) => {
                    let mut parts = rest.splitn(3, " | ");
                    let (Some(group), Some(check), Some(numbers)) = (parts.next(), parts.next(), parts.next()) else { return Err(bad()) };
                    let numbers: Vector<usize> = numbers.split_whitespace().map(str::parse::<usize>).collect::<Result<_, _>>().map_err(|_| bad())?;
                    out.counts.insert((group.to_owned(), check.to_owned()), <[usize; 5]>::try_from(&numbers[..]).map_err(|_| bad())?);
                }
                Some((kind @ ("miss" | "error"), event)) => {
                    out.misses.insert(event.to_owned(), kind.to_owned());
                }
                _ => return Err(bad()),
            }
        }
        if out.counts.is_empty() {
            return Err(format!("{}: no counts", path.display()));
        }
        Ok(out)
    }

    fn text(&self) -> String {
        let mut text = String::from(
            "# converted_rules_give_the_recorded_findings (RERAIL_REPLAY_BLESS=1 writes this): per group and check,\n\
             # `count | <group> | <check> | events replayable run exact errors`; then each replayable event that is not\n\
             # exact, `miss | <event>` or `error | <event>`, an event `<group> | <check> | <n> | <test>`.\n",
        );
        for ((group, check), n) in &self.counts {
            text.push_str(&format!("count | {group} | {check} | {} {} {} {} {}\n", n[0], n[1], n[2], n[3], n[4]));
        }
        for (event, kind) in &self.misses {
            text.push_str(&format!("{kind} | {event}\n"));
        }
        text
    }

    /// How `now` differs from this, as (worse, better): the counts of the checks `counted` selects, where fewer of
    /// any or more errors is worse, and whether each event `ran` is exact; with the `whole` replay, a recorded event
    /// that is no more is better.
    fn diff(&self, now: &Baseline, ran: &BTreeSet<String>, counted: &dyn Fn(&(String, String)) -> bool, whole: bool) -> (Vec<String>, Vec<String>) {
        let line = |n: &[usize; 5]| format!("events {}, replayable {}, run {}, exact {}, errors {}", n[0], n[1], n[2], n[3], n[4]);
        let (mut worse, mut better) = (Vec::new(), Vec::new());
        let keys: BTreeSet<&(String, String)> = self.counts.keys().chain(now.counts.keys()).filter(|k| counted(k)).collect();
        for key in keys {
            let name = format!("{} | {}", key.0, key.1);
            match (self.counts.get(key), now.counts.get(key)) {
                (Some(was), Some(is)) if was != is => {
                    let lost = (0..5).any(|i| if i == 4 { is[i] > was[i] } else { is[i] < was[i] });
                    let text = format!("{name}: {} (recorded {})", line(is), line(was));
                    if lost { worse.push(text) } else { better.push(text) }
                }
                (Some(was), None) => worse.push(format!("{name}: not replayed (recorded {})", line(was))),
                (None, Some(is)) => better.push(format!("{name}: {} (not recorded)", line(is))),
                _ => {}
            }
        }
        for event in ran {
            match (self.misses.get(event), now.misses.get(event)) {
                (None, Some(is)) => worse.push(format!("{is} (recorded exact): {event}")),
                (Some(was), None) => better.push(format!("exact (recorded {was}): {event}")),
                (Some(was), Some(is)) if was != is => {
                    let text = format!("{is} (recorded {was}): {event}");
                    if is == "error" { worse.push(text) } else { better.push(text) }
                }
                _ => {}
            }
        }
        if whole {
            better.extend(self.misses.iter().filter(|(event, _)| !ran.contains(*event)).map(|(event, was)| format!("no such event (recorded {was}): {event}")));
        }
        (worse, better)
    }
}

/// The replay's result against its baseline (`Baseline`): any difference fails, worse or better, so the baseline is
/// the result and a later loss shows. `RERAIL_REPLAY_BLESS=1` records the whole replay's result instead, printing
/// how it differs. A selection (`ran`, `counted`, not `whole`) compares what it ran.
fn check_baseline(now: &Baseline, ran: &BTreeSet<String>, counted: &dyn Fn(&(String, String)) -> bool, whole: bool) {
    let path = Baseline::path();
    let bless = std::env::var_os("RERAIL_REPLAY_BLESS").is_some();
    let recorded = match Baseline::read() {
        Ok(recorded) => recorded,
        Err(e) if bless => {
            println!("the recorded baseline does not read ({e}): blessing anew");
            Baseline::default()
        }
        Err(e) => panic!("{e}"),
    };
    let (worse, better) = recorded.diff(now, ran, counted, whole);
    if bless {
        let exploring = ["RERAIL_REPLAY_EXTRA", "RERAIL_REPLAY_CONVERTED", "RERAIL_REPLAY_HAND_WRITTEN", "RERAIL_HAND_DIR"];
        assert!(whole && exploring.iter().all(|v| std::env::var_os(v).is_none()), "bless the whole replay as it is: no selection, and none of {exploring:?}");
        for (what, lines) in [("worse", &worse), ("better", &better)] {
            for l in lines {
                println!("blessed, {what} than recorded: {l}");
            }
        }
        std::fs::write(&path, now.text()).unwrap();
        return;
    }
    let list = |lines: &[String]| lines.iter().map(|l| format!("  {l}\n")).collect::<String>();
    assert!(
        worse.is_empty() && better.is_empty(),
        "the replay differs from {}: {} worse, {} better. Fix what is worse; once it is right, RERAIL_REPLAY_BLESS=1 records the result.\nworse:\n{}better:\n{}",
        path.display(),
        worse.len(),
        better.len(),
        list(&worse),
        list(&better)
    );
}

/// A measurement's binding: `RERAIL_MEASURE_BINDING=metal` puts the file-local FIX on the process's GPU (Metal,
/// CUDA or OpenCL), by price, or wherever it can with `RERAIL_DEVICE=always`; else the CPU.
fn measure_binding() -> crate::code_rule_dsl::typing::file_local::Binding {
    match std::env::var("RERAIL_MEASURE_BINDING").as_deref() {
        Ok("metal") => crate::code_rule_dsl::typing::file_local::Binding::Metal,
        _ => crate::code_rule_dsl::typing::file_local::Binding::Cpu,
    }
}

/// The rules `rules` (comma-separated ids, or `*`), each check's hand-written rule replacing its converted one, as in
/// the replay. A run binds one shape of base relations (`core.rerail`'s for the hand-written rules, T's for the converted
/// ones), so the two sets are two runs: the converted rules of the checks with no hand-written rule, then the
/// hand-written rules, and the totals. `RERAIL_MEASURE_HAND=off`, `only` or `skip`: that one run alone.
fn measure_all(corpus: &Path, rules: &str) {
    let mode = std::env::var("RERAIL_MEASURE_HAND").unwrap_or_default();
    if !mode.is_empty() {
        measure_shape(corpus, rules, &mode, "all");
        return;
    }
    let (a, b) = (measure_shape(corpus, rules, "skip", "converted"), measure_shape(corpus, rules, "only", "hand-written"));
    println!("MEASURE total: {} programs, violations {}, CPU {:.2} s, peak RSS {:.0} MB", a.0 + b.0, a.1 + b.1, a.2 + b.2, a.3.max(b.3));
}

/// One run of `measure_all`: `mode` as `RERAIL_MEASURE_HAND` (`off`, `only`, `skip`). Each file parsed and batched
/// once, every rule over each chunk. Prints the run as `measure_converted_rules` does, and the violations per rule.
/// Its programs, violations, CPU and peak RSS.
fn measure_shape(corpus: &Path, rules: &str, mode: &str, label: &str) -> (usize, usize, f64, f64) {
    let ids: Vec<String> = if rules == "*" {
        let mut ids: Vec<String> = std::fs::read_dir(pack().join("datalog")).unwrap().filter_map(|e| {
            let p = e.unwrap().path();
            (p.extension().is_some_and(|x| x == "rerail")).then(|| p.file_stem().unwrap().to_string_lossy().into_owned())
        }).collect();
        ids.sort();
        ids
    } else {
        rules.split(',').map(str::to_owned).collect()
    };
    // A check's hand-written rule (`docs/rule-syntax/data-layer`), where it lowers, replaces its converted one, as in
    // the replay (`RERAIL_MEASURE_HAND=off`: the converted rules only).
    // `RERAIL_MEASURE_HAND=only`: the hand-written rules alone, including the checks the pack has no rule for; `skip`: the
    // converted rules of the other checks. A run binds one shape of base relations (`core.rerail`'s, or T's), so the two
    // sets are two runs.
    let hand = mode != "off";
    let texts: Vec<String> = ids
        .iter()
        .filter_map(|id| {
            // `RERAIL_HAND_SKIP`: checks (comma-separated, as `layer-violations`) whose hand-written rule is left out.
            let skip = std::env::var("RERAIL_HAND_SKIP").unwrap_or_default();
            let skipped = |c: &str| skip.split(',').any(|s| s.trim() == c);
            let written = id.strip_prefix("data-layer-").filter(|c| hand && !skipped(c)).and_then(|c| hand_written(&c.replace('-', "_"), false));
            if written.is_some() {
                println!("HAND {id}");
            }
            match (mode, written) {
                ("only", w) => w,
                ("skip", Some(_)) => None,
                (_, Some(w)) => Some(w),
                _ => Some(std::fs::read_to_string(pack().join("datalog").join(format!("{id}.rerail"))).unwrap()),
            }
        })
        .collect();
    let mut texts = texts;
    // The hand-written rules of checks the pack has no rule for.
    if hand && mode != "skip" && rules == "*" {
        let dir = hand_dir();
        let mut extra: Vec<String> = std::fs::read_dir(&dir).unwrap().filter_map(|e| {
            let p = e.unwrap().path();
            (p.extension().is_some_and(|x| x == "rerail")).then(|| p.file_stem().unwrap().to_string_lossy().into_owned())
        // `x.tables.rerail` and `x.symbols.rerail` are tables a policy includes, not checks.
        }).filter(|c| !c.contains('.') && !ids.contains(&format!("data-layer-{c}"))).filter(|c| !std::env::var("RERAIL_HAND_SKIP").unwrap_or_default().split(',').any(|s| s.trim() == c)).collect();
        extra.sort();
        for c in extra {
            // Repository inputs are read (`corpus::inputs`), `input_error` rows included.
            if let Some(t) = hand_written(&c.replace('-', "_"), false) {
                println!("HAND {c} (no converted rule)");
                texts.push(t);
            }
        }
    }
    let programs: Vec<&str> = texts.iter().map(String::as_str).collect();
    let out = crate::code_rule_dsl::fixtures::temp().with_extension(format!("measure-{label}"));
    if let Some(dir) = std::env::var_os("RERAIL_PROFILE") {
        crate::code_rule_dsl::logic::profile::set_directory(&PathBuf::from(dir).join(label));
    }
    if programs.is_empty() {
        println!("MEASURE {label}: no programs");
        return (0, 0, 0.0, 0.0);
    }
    let r = super::super::plan::corpus::run_all(&programs, corpus, &out, "program", measure_binding(), 1 << 18).unwrap();
    let cpu: f64 = r.phases.iter().map(|p| p.1 + p.2).sum();
    let rss = r.phases.iter().map(|p| p.3).fold(0.0, f64::max);
    println!(
        "MEASURE {label} {} rules: {} files, {} nodes, {} chunks, violations {}, CPU {cpu:.2} s, peak RSS {rss:.0} MB; text tests {} relations, {} strings, {:.3} s CPU",
        programs.len(), r.files, r.nodes, r.chunks, r.rows.get("violation").copied().unwrap_or(0), r.text.0, r.text.1, r.text.2
    );
    for (name, user, sys, rss, statements) in &r.phases {
        println!("  {name:<16} {:.2} s CPU  rss {rss:.0} MB  {statements} statements", user + sys);
    }
    // `RERAIL_MEASURE_KEEP`: a file to copy the findings to, for comparing them with a script's.
    // Of two runs, each its own file (`<file>.converted`, `<file>.hand-written`).
    if let Some(keep) = std::env::var_os("RERAIL_MEASURE_KEEP") {
        let keep = if label == "all" { PathBuf::from(keep) } else { PathBuf::from(format!("{}.{label}", PathBuf::from(keep).display())) };
        // Shown for the script that compares them: each row's values, tab-separated (written, never read back here).
        let shown: String = crate::code_rule_dsl::logic::plan::output::shown(&out, "violation").unwrap().iter().map(|r| r.join("\t") + "\n").collect();
        std::fs::write(keep, shown).unwrap();
    }
    // Violations per rule: the first column of `violation.csv` is the rule's id.
    let mut per: BTreeMap<String, usize> = BTreeMap::new();
    for row in crate::code_rule_dsl::logic::plan::output::shown(&out, "violation").unwrap_or_default() {
        let id = row[0].trim_matches('"').to_owned();
        *per.entry(id).or_default() += 1;
    }
    for (id, n) in &per {
        println!("VIOLATIONS {id} {n}");
    }
    let _ = std::fs::remove_dir_all(&out);
    (programs.len(), r.rows.get("violation").copied().unwrap_or(0), cpu, rss)
}

/// A measurement, not a check: converted rules (`RERAIL_MEASURE_RULES`, comma-separated rule ids) run over a corpus
/// on disk (`RERAIL_MEASURE_CORPUS`), one run each. Prints each run's CPU (user + system) by phase, peak RSS, the
/// violations, and the text tests' work (decision 0037): relations, distinct strings tested, their CPU.
#[test]
#[ignore = "data-layer packs disabled (packs/data-layer/DISABLED.md); was: a measurement over a corpus on disk"]
fn measure_converted_rules() {
    let corpus = PathBuf::from(std::env::var("RERAIL_MEASURE_CORPUS").expect("RERAIL_MEASURE_CORPUS"));
    let rules = std::env::var("RERAIL_MEASURE_RULES").expect("RERAIL_MEASURE_RULES");
    // `RERAIL_MEASURE_ALL=1`: the rules in one run (`corpus::run_all`), `*` for every rule of the pack.
    if std::env::var_os("RERAIL_MEASURE_ALL").is_some() {
        return measure_all(&corpus, &rules);
    }
    for id in rules.split(',') {
        let program = std::fs::read_to_string(pack().join("datalog").join(format!("{id}.rerail"))).unwrap();
        // The relations the cross-file part derives, and the base relations it reads.
        let version = {
            let parsed = crate::code_rule_dsl::logic::rr::parse_version(&program).unwrap();
            let mut p = crate::code_rule_dsl::logic::program_image::manager::Pipeline::new("the text passes", parsed);
            crate::code_rule_dsl::logic::plan::corpus::preparation::text::passes(&mut p, crate::code_rule_dsl::language::GrammarDialect::Python).unwrap();
            p.finish().unwrap().0
        };
        let split = crate::code_rule_dsl::typing::file_local::programs_of(std::sync::Arc::clone(&version)).unwrap();
        let cv = &split.versions.cross;
        let cross: BTreeSet<&str> = cv.rules().map(|r| cv.rel_name(r.head().rel())).collect();
        let local = crate::code_rule_dsl::logic::program_image::manager::analysis::<crate::code_rule_dsl::typing::file_local::FileLocal>(&version).unwrap().local.clone();
        let not_local: BTreeSet<&str> = version.rules().map(|r| version.rel_name(r.head().rel())).filter(|r| !local.contains(*r)).collect();
        println!("CROSS {id}: derives {cross:?}, not file-local {not_local:?}, reads base {:?}", split.base);
        let out = crate::code_rule_dsl::fixtures::temp().with_extension(format!("measure-{id}"));
        // `RERAIL_PROFILE=<dir>`: each rule's profile in `<dir>/<id>` (`logic::profile`).
        if let Some(dir) = std::env::var_os("RERAIL_PROFILE") {
            crate::code_rule_dsl::logic::profile::set_directory(&PathBuf::from(dir).join(id));
        }
        let r = super::super::plan::corpus::run(&program, &corpus, None, &out, "program", measure_binding(), 1 << 18).unwrap();
        let cpu: f64 = r.phases.iter().map(|p| p.1 + p.2).sum();
        let rss = r.phases.iter().map(|p| p.3).fold(0.0, f64::max);
        println!(
            "MEASURE {id}: {} files, {} nodes, {} chunks, violations {}, CPU {cpu:.2} s, peak RSS {rss:.0} MB; text tests {} relations, {} strings, {:.3} s CPU",
            r.files, r.nodes, r.chunks, r.rows.get("violation").copied().unwrap_or(0), r.text.0, r.text.1, r.text.2
        );
        for (name, user, sys, rss, statements) in &r.phases {
            println!("  {name:<16} {:.2} s CPU  rss {rss:.0} MB  {statements} statements", user + sys);
        }
        let _ = std::fs::remove_dir_all(&out);
    }
}

/// A Python module that exercises the python library (`docs/rule-syntax/lib/python/*.rerail`): definitions of every
/// parameter kind, decorators, a class, imports, chained comparisons and assignments, `if`/`elif`/`else`.
const LIBRARY_FIXTURE: (&str, &str) = (
    "pkg/sub/mod.py",
    "\"\"\"Module doc.\"\"\"\nimport os\nfrom . import sibling\nfrom ..pkg.mod import thing as alias\n\nX = 1\n\n\n@decorator(arg)\ndef f(a, /, b: int = 0, *c: str, d, **e) -> None:\n    \"\"\"Doc.\"\"\"\n    global X\n    x = a\n    x = x + 1\n    if a < b <= c:\n        return x\n    elif a or b or d:\n        pass\n    else:\n        g()\n    return os.path.join(x)\n\n\nclass C(Base, metaclass=M):\n    def m(self, y):\n        def inner():\n            return self.m(y)\n        return inner()\n\n\ndef g():\n    f(1, d=2)\n\n\nlam = lambda q, r=1: q\ns = f\"x{X}\"\nt = u = 3\ndel X\n",
);

/// The python library's relations through an overlay that includes them (`#include "python/ast.rerail"`,
/// `"python/calls.rerail"`): for each relation the closure declares, an overlay whose one clause reads it, converted,
/// merged and run by the corpus runner over `LIBRARY_FIXTURE`. Prints, per relation, its rows' count or the error.
#[test]
#[ignore = "data-layer packs disabled (packs/data-layer/DISABLED.md); was: a report: which library relations lower and run through an overlay"]
fn library_relations_through_an_overlay_report() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("library-report");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // One corpus directory per run: a run's store is its own.
    let run = |i: usize| {
        let run = dir.join(format!("run-{i}"));
        write_files(&run, [LIBRARY_FIXTURE]);
        run
    };
    let includes = "#include \"python/ast.rerail\"\n#include \"python/calls.rerail\"\n";
    std::fs::write(dir.join("closure.rerail"), includes).unwrap();
    let closure = crate::code_rule_dsl::logic::rr::parse_file_version(&dir.join("closure.rerail"));
    let closure = match closure {
        Ok(p) => p,
        Err(e) => panic!("the closure does not lower: {e}"),
    };
    let rule = rule_file(TARGET).unwrap();
    let closure_inputs = closure.input_names();
    let decls: Vec<(String, Vec<(String, String)>)> = closure.declared_names().into_iter().map(|r| {
        let cols = closure.columns_of(&r).unwrap_or_default();
        (r, cols)
    }).collect();
    for (i, (rel, cols)) in decls.iter().filter(|(rel, _)| !crate::code_rule_dsl::logic::front::is_axis(rel) && !closure_inputs.iter().any(|i| i == rel)).enumerate() {
        let args = vec!["_"; cols.len()].join(", ");
        let authored = format!(
            "{includes}.decl in_scope(d: number)\n\
             .decl violation(rule: symbol, clause: symbol, code: symbol, path: symbol, line: number)\n\
             violation(\"{TARGET_ID}\", \"executor-parameters\", \"{rel}\", p, 1) :- {rel}({args}), in_scope(d), doc(d, p, _).\n"
        );
        std::fs::write(dir.join(format!("{TARGET_ID}.rerail")), authored).unwrap();
        let only = Adjust { keep: Some(Box::new(|c: &str| c == "executor-parameters")), scope: Some((vec!["**/*".to_owned()], Vec::new())), ..Adjust::default() };
        let result = convert_over(&rule, &only, Some(&dir)).map_err(|e| e.to_string()).and_then(|c| findings(&c.program, &run(i)));
        let _ = std::fs::remove_dir_all(dir.join(format!("run-{i}")));
        match result {
            Ok(rows) => println!("REL {rel}: {}", if rows.iter().any(|r| r.ends_with(&format!(":{rel}"))) { "rows" } else { "no rows" }),
            Err(e) => println!("REL {rel}: ERROR {}", e.lines().next().unwrap_or_default()),
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// An overlay that includes the python library (`#include "python/ast.rerail"`: names, imports, flow, and calls
/// beside it) lowers, merges and runs through the corpus runner: its relations read core.rerail's (`kind`, `within`,
/// `docof`, `unset`, `next_sibling`, `op_at`, `earlier`, `visit_index`, …) with no declaration of them, and give
/// on `LIBRARY_FIXTURE` what the library says: a chained comparison's links, each parameter's kind, the last
/// assignment before a read in CPython's order, owners' dotted paths, calls' names.
#[test]
#[ignore = "data-layer packs disabled (packs/data-layer/DISABLED.md)"]
fn an_overlay_includes_the_python_library() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("library-overlay");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let authored = format!(
        r#"
#include "python/ast.rerail"
#include "python/calls.rerail"
.decl in_scope(d: number)
.decl violation(rule: symbol, clause: symbol, code: symbol, path: symbol, line: number)
.decl library_at(n: node, p: symbol, l: number)
library_at(n, p, l) :- docof(n, d), in_scope(d), doc(d, p, _), node_line_number(n, l).
violation("{TARGET_ID}", "executor-parameters", cat("cmp ", o), p, l) :- cmp_pair(c, _, o, _, _), library_at(c, p, l).
violation("{TARGET_ID}", "executor-parameters", cat("param ", cat(x, cat(" ", k))), p, l) :- sig_param(_, _, nm, _, k, _, _), text(nm, x),
    library_at(nm, p, l).
violation("{TARGET_ID}", "executor-parameters", cat("latest ", cat(x, cat(" ", to_string(la)))), p, l) :- latest_assign(n, x, a),
    node_line_number(a, la), library_at(n, p, l).
violation("{TARGET_ID}", "executor-parameters", cat("owner ", s), p, l) :- owner_path(f, s), library_at(f, p, l).
violation("{TARGET_ID}", "executor-parameters", cat("call ", x), p, l) :- call_name(c, x), library_at(c, p, l).
"#
    );
    std::fs::write(dir.join(format!("{TARGET_ID}.rerail")), authored).unwrap();
    let run = dir.join("run");
    write_files(&run, [LIBRARY_FIXTURE]);
    let only = Adjust { keep: Some(Box::new(|c: &str| c == "executor-parameters")), scope: Some((vec!["**/*".to_owned()], Vec::new())), ..Adjust::default() };
    let c = convert_over(&rule_file(TARGET).unwrap(), &only, Some(&dir)).unwrap_or_else(|e| panic!("{e}"));
    let mut got = findings(&c.program, &run).unwrap_or_else(|e| panic!("{e}\n{}", c.program));
    got.sort();
    let path = LIBRARY_FIXTURE.0;
    let mut want: Vec<String> = [
        (15, "cmp <"),
        (15, "cmp <="),
        (10, "param a posonly"),
        (10, "param b pos"),
        (10, "param c vararg"),
        (10, "param d kwonly"),
        (10, "param e kwarg"),
        (25, "param self pos"),
        (25, "param y pos"),
        (35, "param q pos"),
        (35, "param r pos"),
        (14, "latest x 13"),
        (16, "latest x 14"),
        (21, "latest x 14"),
        (36, "latest X 6"),
        (10, "owner f"),
        (25, "owner C.m"),
        (26, "owner C.m.inner"),
        (31, "owner g"),
        (9, "call decorator"),
        (20, "call g"),
        (21, "call join"),
        (27, "call m"),
        (28, "call inner"),
        (32, "call f"),
    ]
    .iter()
    .map(|(l, code)| format!("{path}:{l}:{code}"))
    .collect();
    want.sort();
    assert_eq!(got, want);
    let _ = std::fs::remove_dir_all(&dir);
}

/// An authored clause with `match_all` and `match_group` (on one match, its column joined to a node's, and under a
/// disjunction) survives the merge and its printing: the merged program prints them as the built-ins (not as
/// relations `match_all_`), reads back to the same program, and the runner gives the clause's findings from it.
#[test]
#[ignore = "data-layer packs disabled (packs/data-layer/DISABLED.md)"]
fn authored_match_built_ins_print_and_run() {
    let re = r"step_tags\\((?P<arg>\\w+)\\)";
    let authored = format!(
        r#"
.decl in_scope(d: number)
.decl violation(rule: symbol, clause: symbol, code: symbol, path: symbol, line: number)
violation("{TARGET_ID}", "executor-parameters", "SPTA006", p, l) :- in_scope(d), doc(d, p, _), document_source(d, sp),
    line_regex_match("{re}", sp, m), line_regex_group("{re}", sp, m, "arg", g), place_text(g, "step"), place_line_number(m, l), (place_start_column(m, c), c = 7 ; place_start_column(m, c), c > 10).
violation("{TARGET_ID}", "executor-parameters", "SPTA006", p, l) :- in_scope(d), doc(d, p, _), node(d, call, "call", _, _),
    node_line_number(call, l), node_start_column(call, c), document_line(d, sp), line_number(sp, l), line_regex_match("{re}", sp, m), place_start_column(m, c), line_regex_group("{re}", sp, m, "arg", g), place_text(g, "step").
violation("{TARGET_ID}", "required-contracts", "SPTA001", p, 1) :- in_scope(d), doc(d, p, _), node(d, _, "module", _, _).
"#
    );
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("authored-match");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(format!("{TARGET_ID}.rerail")), authored).unwrap();
    let c = convert_over(&rule_file(TARGET).unwrap(), &Adjust::default(), Some(&dir)).unwrap();
    assert!(c.program.contains("match_all(\"") && c.program.contains("match_group(\"") && !c.program.contains("match_all_("), "{}", c.program);
    let again = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_version(&c.program).unwrap()).unwrap();
    assert_eq!(again, c.program);
    let run = dir.join("run");
    write_files(&run, [EXECUTOR]);
    let mut got = findings(&c.program, &run).unwrap();
    got.sort();
    got.dedup();
    let at = |l: usize, code: &str| format!("{}:{l}:{code}", EXECUTOR.0);
    assert_eq!(got, [at(1, "SPTA001"), at(2, "SPTA006"), at(2, "SPTA007"), at(4, "SPTA006"), at(4, "SPTA007")]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A merged program's `.global library …` keeps only the relations it still uses, sorted (`library_line_used`): reading
/// the authored file listed every relation its includes declare, in their order, and the line went with any edit of them.
#[test]
fn a_merged_programs_library_line_names_only_the_relations_it_uses() {
    use crate::code_rule_dsl::logic::program_facts::Field;
    use crate::code_rule_dsl::logic::program_image::{Builder, fields::ProgramFields};
    let library = crate::code_rule_dsl::logic::front::LIBRARY;
    let base = crate::code_rule_dsl::logic::rr::parse_version(".decl a(x: symbol)\n.decl c(x: symbol)\n.decl v(x: symbol)\nv(x) :- a(x), c(x).\n.output v\n").unwrap();
    let with_line = |line: String| {
        let mut settings = ProgramFields::settings(&*base);
        settings.push((crate::code_rule_dsl::logic::front::GLOBAL.to_owned(), line));
        let mut b = Builder::derive(&base);
        for r in base.rules() {
            b.copy(&base, r);
        }
        b.fields().set_field(Field::Settings(&settings));
        b.finish().unwrap().0
    };
    let prog = with_line(format!("{library} c, b, a"));
    let kept = super::library_line_used(&prog).unwrap();
    assert_eq!(ProgramFields::settings(&*kept).last(), Some(&(crate::code_rule_dsl::logic::front::GLOBAL.to_owned(), format!("{library} a, c"))), "the used names, sorted");
    let prog = with_line(format!("{library} b, d"));
    assert_eq!(library_line(&super::library_line_used(&prog).unwrap()), None, "no library relation used: no line");
}
