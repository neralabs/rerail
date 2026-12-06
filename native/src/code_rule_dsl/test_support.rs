//! Helpers shared by the code-rule DSL's unit tests.

use super::matcher::GrammarMatcher;
use super::model::{ClauseKind, Query};
use super::CompiledCodeRuleDsl;
use napi::Result;
use serde_json::{Map, Value, json};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub(super) const CAPABILITIES: &str = include_str!("capabilities.json");

/// Pack test data at `relative` (a repository path under `packs/<id>/upstream/<tool>/`), which is not in
/// git (scripts/s3/pack-fixtures.mjs): its path in the checkout, or a failure saying to fetch and derive it.
/// The data-layer packs are disabled (`packs/data-layer/DISABLED.md`): their data is refused, so a test of them run by
/// name stops saying why rather than running.
pub(super) fn pack_test_data(relative: &str) -> PathBuf {
    assert!(
        !relative.starts_with("packs/data-layer/"),
        "{relative}: the data-layer packs are disabled and not run (packs/data-layer/DISABLED.md)"
    );
    let path = crate::source_tree::native()
    .join("..")
    .join(relative);
    assert!(
        path.exists(),
        "{relative} is missing: pack test data is not in git: run `npm run fixtures:pull` (each \
         tool-pack's archive, which its test-data.lock pins, from S3) (CONTRIBUTING.md, \"Pack test \
         data\")"
    );
    path
}

/// The repository's root, above the engine's crate.
pub(super) fn repository() -> PathBuf {
    PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR")).join("..")
}

/// The rules directories (`packs/<pack>/rules`) of the packs whose rules are translations of JSON
/// rules, by pack name: the packs whose JSON originals the rule syntax's workbench keeps
/// (`docs/rule-syntax/packs/<pack>/originals`).
pub(super) fn translated_packs() -> Vec<PathBuf> {
    let root = repository();
    let workbench = root.join("docs/rule-syntax/packs");
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(root.join("packs"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|pack| {
            pack.file_name()
                .is_some_and(|name| workbench.join(name).join("originals").is_dir())
        })
        .map(|pack| pack.join("rules"))
        .collect();
    dirs.sort();
    dirs
}

/// A translated pack's JSON rules as the pack shipped them before its rules were `.rerail`, its
/// originals (`docs/rule-syntax/packs/<pack>/originals`): the pack's whole JSON catalog, for the
/// tests of the JSON engine that read every rule of a pack.
pub(super) fn json_originals(pack: &str) -> PathBuf {
    repository()
        .join("docs/rule-syntax/packs")
        .join(pack)
        .join("originals")
}

/// The files directly in `dir` whose extension is `ext`, sorted (none when it is not there).
pub(super) fn files_in(dir: &Path, ext: &str) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == ext))
        .collect();
    files.sort();
    files
}

/// The JSON rule documents of the pack at `pack` (a directory under `packs/`), in the order the
/// tests read them while a pack's JSON rules were its `rules/` (`candidates/` sorts before
/// `rules/`): its candidates (`candidates/rules`), then its rules, `rules/` (none where its rules
/// are `.rerail`) or its JSON catalog (`json_originals`).
pub(super) fn json_rule_documents(pack: &Path) -> Vec<PathBuf> {
    let name = pack.file_name().unwrap_or_default().to_string_lossy();
    let mut catalog = files_in(&pack.join("rules"), "json");
    catalog.extend(files_in(&json_originals(&name), "json"));
    let mut documents = files_in(&pack.join("candidates/rules"), "json");
    documents.extend(catalog);
    documents
}

/// A rule file's place in a walk of the packs: its pack (the directory under the workbench's
/// `docs/rule-syntax/packs/`, or `<pack>` of `packs/<pack>/rules`), then its name, so a pack's
/// tables (`rules/lib/`) sit among its rules as they did beside them in the workbench; a file of
/// no pack by its path.
pub(super) fn pack_order(file: &Path) -> (Option<OsString>, PathBuf) {
    let mut dir = file.parent().unwrap_or(file);
    if dir.ends_with("lib") {
        dir = dir.parent().unwrap_or(dir);
    }
    let in_workbench = dir
        .parent()
        .is_some_and(|p| p.ends_with("rule-syntax/packs"));
    let pack = match (dir.ends_with("rules"), in_workbench) {
        (true, _) => dir.parent(),
        (false, true) => Some(dir),
        (false, false) => None,
    };
    match (pack.and_then(Path::file_name), file.file_name()) {
        (Some(pack), Some(name)) => (Some(pack.to_owned()), PathBuf::from(name)),
        _ => (None, file.to_owned()),
    }
}

/// The pack rule files: those directly in each pack directory of the workbench
/// (`docs/rule-syntax/packs/<pack>/`) and in each translated pack's rules and tables
/// (`translated_packs`, and its `lib/`), in `pack_order`.
pub(super) fn pack_rule_files() -> Vec<PathBuf> {
    let workbench = std::fs::read_dir(repository().join("docs/rule-syntax/packs"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|dir| dir.is_dir());
    let shipped = translated_packs()
        .into_iter()
        .flat_map(|rules| [rules.join("lib"), rules]);
    let mut files: Vec<PathBuf> = workbench
        .chain(shipped)
        .flat_map(|dir| files_in(&dir, "rerail"))
        .collect();
    files.sort_by_key(|file| pack_order(file));
    files
}

/// Runs `test` (its whole path, an ignored test of this binary) alone in a child process of this binary. Every test
/// of a run shares the process: its one pool, which a long parallel loop of another test's holds (minutes, on a loaded
/// 4-core runner), and its process-wide counts, which other tests' runs move. In the child, both are the test's own,
/// so what it times, overlaps or counts is its own run's.
pub(super) fn alone(test: &str) {
    let mut command = std::process::Command::new(std::env::current_exe().unwrap());
    command.args(["--exact", test, "--ignored"]);
    let mut process = super::logic::plan::corpus::switches::started(|| command.spawn()).unwrap();
    let started = std::time::Instant::now();
    let status = loop {
        if let Some(status) = process.try_wait().unwrap() {
            break status;
        }
        if started.elapsed() > std::time::Duration::from_secs(120) {
            let _ = process.kill();
            let _ = process.wait();
            panic!("{test} stalled");
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    assert!(status.success(), "{test} failed: {status}");
}

pub(super) const JSX_SOURCE: &str =
    "export const View = () => <button type=\"button\">Go</button>;\n";

pub(super) fn compile_typescript_rule(rule: Value) -> Result<CompiledCodeRuleDsl> {
    let document = json!({
        "format": "rerail.policy/v1",
        "id": "dialects",
        "revision": 1,
        "mode": "block",
        "clauses": [{
            "id": "ast-match",
            "forbid": { "ast": { "language": "typescript", "rule": rule } },
            "violation": { "anchor": "witness.span", "code": "AST_MATCH", "message": "match" },
        }],
    });
    crate::code_rule_dsl::rule_api::compile(&document.to_string(), "json", CAPABILITIES)
}

pub(super) fn evaluate_file(
    compiled: &CompiledCodeRuleDsl,
    language: &str,
    path: &str,
    source: &str,
) -> Value {
    let snapshot = json!({
        "facts": [],
        "files": [{ "language": language, "path": path, "source": source }],
        "format": "rerail.repository-snapshot/v1",
        "revision": 0,
    });
    let output = compiled
        .evaluate(snapshot.to_string(), "report".to_owned())
        .expect("evaluation succeeds");
    serde_json::from_str(&output).expect("evaluation is JSON")
}

pub(super) fn assert_violations(result: &Value, expected: usize) {
    assert_eq!(result["status"], "completed", "{result}");
    assert_eq!(result["failures"], json!([]), "{result}");
    assert_eq!(
        result["violations"].as_array().map(Vec::len),
        Some(expected),
        "{result}"
    );
}

pub(super) fn compile_document_with(
    document: Value,
    capabilities: &Value,
) -> Result<CompiledCodeRuleDsl> {
    crate::code_rule_dsl::rule_api::compile(&document.to_string(), "json", &capabilities.to_string())
}

pub(super) fn clause_document(clause: Value) -> Value {
    json!({ "format": "rerail.policy/v1", "id": "strict", "revision": 1, "mode": "block", "clauses": [clause] })
}

pub(super) fn violation() -> Value {
    json!({ "anchor": "witness.span", "code": "X", "message": "x" })
}

pub(super) fn capabilities_with(edit: impl FnOnce(&mut Value)) -> Value {
    let mut capabilities: Value = serde_json::from_str(CAPABILITIES).expect("capabilities");
    edit(&mut capabilities);
    capabilities
}

pub(super) fn rejection(result: Result<CompiledCodeRuleDsl>) -> String {
    result.err().expect("compile is rejected").reason
}

/// Compiles one typescript ast query; `ast` holds `rule` and optionally `utils`/`constraints`.
pub(super) fn compile_typescript_ast(mut ast: Value) -> Result<CompiledCodeRuleDsl> {
    ast["language"] = json!("typescript");
    compile_document_with(
        clause_document(
            json!({ "id": "ast-match", "forbid": { "ast": ast }, "violation": violation() }),
        ),
        &serde_json::from_str::<Value>(CAPABILITIES).expect("capabilities"),
    )
}

pub(super) fn compiled(ast: Value) -> CompiledCodeRuleDsl {
    compile_typescript_ast(ast).unwrap_or_else(|error| panic!("{}", error.reason))
}

/// ESLint no-dupe-keys as the TypeScript conformance pack ports it (`eslint-no-dupe-keys`): a
/// property whose static key (`compare` text `key`) an earlier property of the same object has;
/// a getter pairs with a setter, and a non-computed `__proto__: value` is no key. It reports the
/// key, `K`.
pub(super) fn no_dupe_keys_ast() -> Value {
    let earlier = |extra: Value| {
        let mut all = vec![json!({ "matches": "cand" })];
        all.extend(extra.as_array().cloned().unwrap_or_default());
        json!({ "count": { "min": 1, "follows": {
            "stopBy": "end",
            "all": all,
            "pattern": "$Q",
            "compare": { "left": "Q", "op": "eq", "right": "P", "text": "key" },
        } } })
    };
    json!({
        "language": "typescript",
        "rule": { "all": [
            { "matches": "cand" },
            { "pattern": "$P" },
            { "any": [
                { "kind": "shorthand_property_identifier", "pattern": "$K" },
                { "has": { "stopBy": "neighbor", "matches": "key", "not": { "kind": "computed_property_name" }, "pattern": "$K" } },
                { "has": { "stopBy": "neighbor", "matches": "key", "kind": "computed_property_name",
                    "has": { "stopBy": "neighbor", "not": { "regex": "^[\\[\\]]$" }, "pattern": "$K" } } },
            ] },
            { "any": [
                { "all": [{ "matches": "getter" }, earlier(json!([{ "not": { "matches": "setter" } }]))] },
                { "all": [{ "matches": "setter" }, earlier(json!([{ "not": { "matches": "getter" } }]))] },
                { "all": [
                    { "not": { "matches": "getter" } },
                    { "not": { "matches": "setter" } },
                    earlier(json!([])),
                ] },
            ] },
        ] },
        "utils": {
            "cand": { "all": [
                { "any": [{ "kind": "pair" }, { "kind": "method_definition" }, { "kind": "shorthand_property_identifier" }] },
                { "inside": { "kind": "object", "stopBy": "neighbor" } },
                { "not": { "matches": "proto" } },
            ] },
            "getter": { "kind": "method_definition", "has": { "stopBy": "neighbor", "regex": "^get$", "not": { "kind": "property_identifier" } } },
            "setter": { "kind": "method_definition", "has": { "stopBy": "neighbor", "regex": "^set$", "not": { "kind": "property_identifier" } } },
            "key": {
                "any": [{ "kind": "property_identifier" }, { "kind": "string" }, { "kind": "number" }, { "kind": "computed_property_name" }],
                "not": { "follows": { "stopBy": "end", "regex": "^:$" } },
            },
            "proto": { "kind": "pair", "has": { "stopBy": "neighbor", "matches": "key", "any": [
                { "kind": "property_identifier", "regex": "^__proto__$" },
                { "kind": "string", "value": { "eq": "__proto__" } },
            ] } },
        },
    })
}

/// Each violation's text, followed by its single-node captures' texts in name order.
pub(super) fn matched_texts(result: &Value, source: &str) -> Vec<String> {
    let text = |span: &Value| {
        let start = span["startByte"].as_u64().expect("start") as usize;
        let end = span["endByte"].as_u64().expect("end") as usize;
        source[start..end].to_owned()
    };
    result["violations"]
        .as_array()
        .expect("findings")
        .iter()
        .map(|violation| {
            let mut parts = vec![text(&violation["span"])];
            for (name, spans) in violation["captures"].as_object().expect("captures") {
                if let [span] = spans.as_array().expect("spans").as_slice() {
                    parts.push(format!("{name}={}", text(span)));
                }
            }
            parts.join(" ")
        })
        .collect()
}

pub(super) fn grammar_matchers(compiled: &CompiledCodeRuleDsl) -> &[GrammarMatcher] {
    let ClauseKind::Forbid(Query::Ast { matchers, .. }) = &compiled.inner.clauses[0].kind else {
        unreachable!()
    };
    matchers
}

pub(super) use super::walks::{Walk, reset_walks, walks};

/// Levels of the utility diamond fixtures: small enough that a walk doubling per level still ends
/// quickly, large enough that it exceeds `linear_walk`.
pub(super) const DIAMOND_DEPTH: usize = 12;

/// The most expansions a walk may spend on a utility chain of `depth` levels: a constant number
/// per utility, whatever the number of paths reaching it.
pub(super) fn linear_walk(depth: usize) -> usize {
    4 * (depth + 1)
}

/// Utilities `u0..=u{depth}`, each `u{n}` matching `u{n-1}` twice: `2^depth` paths reach `u0`.
pub(super) fn utility_diamonds(depth: usize) -> Value {
    let mut utils = Map::new();
    utils.insert("u0".to_owned(), json!({ "kind": "identifier" }));
    for level in 1..=depth {
        let prior = format!("u{}", level - 1);
        utils.insert(
            format!("u{level}"),
            json!({ "all": [{ "matches": prior }, { "matches": prior }] }),
        );
    }
    Value::Object(utils)
}

/// `utility_diamonds` with parameterized utilities, each passing its `P` to both calls.
pub(super) fn parameterized_utility_diamonds(depth: usize) -> Value {
    let mut utils = Map::new();
    utils.insert(
        "u0".to_owned(),
        json!({ "params": ["P"], "rule": { "pattern": "$P" } }),
    );
    for level in 1..=depth {
        let call = json!({ format!("u{}", level - 1): { "P": "$P" } });
        utils.insert(
            format!("u{level}"),
            json!({ "params": ["P"], "rule": { "all": [{ "matches": call }, { "matches": call }] } }),
        );
    }
    Value::Object(utils)
}

/// A query matching the top of `utility_diamonds(depth)`.
pub(super) fn compiled_utility_diamonds(depth: usize) -> CompiledCodeRuleDsl {
    compiled(
        json!({ "rule": { "matches": format!("u{depth}") }, "utils": utility_diamonds(depth) }),
    )
}

/// A query calling the top of `parameterized_utility_diamonds(depth)` with a capture it binds.
pub(super) fn compiled_parameterized_utility_diamonds(depth: usize) -> CompiledCodeRuleDsl {
    compiled(json!({
        "rule": { "all": [
            { "pattern": "$X" },
            { "matches": { format!("u{depth}"): { "P": "$X" } } },
        ] },
        "utils": parameterized_utility_diamonds(depth),
    }))
}

/// Utilities `u0..=u{depth}`, each `u{n}` matching `u{n-1}` once, under a relation beside a kind
/// test: one path reaches each utility, so every walk over it is as long as the chain.
pub(super) fn utility_chain(depth: usize) -> Value {
    let mut utils = Map::new();
    utils.insert("u0".to_owned(), json!({ "pattern": "$A" }));
    for level in 1..=depth {
        utils.insert(
            format!("u{level}"),
            json!({ "has": { "all": [{ "matches": format!("u{}", level - 1) }, { "kind": "identifier" }] } }),
        );
    }
    Value::Object(utils)
}

/// Parameterized utilities that call each other: `V(R)` binds `R` through an outward relation
/// under `any`, or calls `W` with a capture of its own; `W(P)` calls `V` with `P`. Each binds its
/// parameter only through the other's summary, so whichever of them a walk meets first, it reaches
/// the other while the first is still being summarized.
pub(super) fn mutually_recursive_calls() -> Map<String, Value> {
    let utils = json!({
        "V": { "params": ["R"], "rule": { "any": [
            { "follows": { "kind": "expression_statement", "pattern": "$R" } },
            { "has": { "matches": { "W": { "P": "$S" } } } },
        ] } },
        "W": { "params": ["P"], "rule": { "matches": { "V": { "R": "$P" } } } },
    });
    let Value::Object(utils) = utils else {
        unreachable!()
    };
    utils
}

/// `mutually_recursive_calls`' two calls, `V` binding `$A` and `W` binding `$X`, as `any`
/// branches in both orders.
pub(super) fn recursive_call_branch_orders() -> [Value; 2] {
    let v = json!({ "matches": { "V": { "R": "$A" } } });
    let w = json!({ "matches": { "W": { "P": "$X" } } });
    [json!([v.clone(), w.clone()]), json!([w, v])]
}

/// The text `json_encode` with `JSON_INVALID_UTF8_SUBSTITUTE` writes for bytes: one U+FFFD per
/// sequence `php_next_utf8_char` refuses, skipping as far as it does.
pub(super) fn php_lossy(bytes: &[u8]) -> String {
    let lead = |b: u8| b < 0x80 || (0xc2..=0xf4).contains(&b);
    let trail = |b: Option<&u8>| b.is_some_and(|b| (0x80..=0xbf).contains(b));
    let mut out = String::new();
    let mut at = 0;
    while at < bytes.len() {
        let c = bytes[at];
        let width = match c {
            0..=0x7f => Ok(1),
            0xc2..=0xdf => {
                if trail(bytes.get(at + 1)) {
                    Ok(2)
                } else {
                    Err(if bytes.get(at + 1).is_none_or(|b| lead(*b)) {
                        1
                    } else {
                        2
                    })
                }
            }
            0xe0..=0xf4 => {
                let width = if c < 0xf0 { 3 } else { 4 };
                match (1..width).find(|offset| !trail(bytes.get(at + offset))) {
                    Some(offset) => Err((1..=offset)
                        .find(|i| bytes.get(at + i).is_none_or(|b| lead(*b)))
                        .unwrap_or(offset + 1)),
                    None => {
                        if std::str::from_utf8(&bytes[at..at + width]).is_ok() {
                            Ok(width)
                        } else {
                            Err(width)
                        }
                    }
                }
            }
            _ => Err(1),
        };
        match width {
            Ok(width) => {
                out.push_str(std::str::from_utf8(&bytes[at..at + width]).expect("UTF-8"));
                at += width;
            }
            Err(skip) => {
                out.push('\u{fffd}');
                at += skip;
            }
        }
    }
    out
}

/// `0`'s patterns as tree-sitter parses them, every token kept: the reference a tape's patterns
/// (which leave the tokens the grammar implies out, `tape::pattern_doc`) are checked against, on
/// tree-sitter's own tree (decision 0161).
#[derive(Clone, Copy)]
pub(super) struct Unfiltered(pub(super) super::language::GrammarDialect);

impl ast_grep_core::language::Language for Unfiltered {
    fn kind_to_id(&self, kind: &str) -> u16 {
        self.0.kind_to_id(kind)
    }
    fn field_to_id(&self, field: &str) -> Option<u16> {
        self.0.field_to_id(field)
    }
    fn meta_var_char(&self) -> char {
        self.0.meta_var_char()
    }
    fn expando_char(&self) -> char {
        self.0.expando_char()
    }
    fn pre_process_pattern<'q>(&self, query: &'q str) -> std::borrow::Cow<'q, str> {
        self.0.pre_process_pattern(query)
    }
    fn build_pattern(
        &self,
        builder: &ast_grep_core::matcher::PatternBuilder,
    ) -> std::result::Result<ast_grep_core::matcher::Pattern, ast_grep_core::matcher::PatternError>
    {
        match self.0 {
            // Forte's trees are Blade's own: no tree-sitter tree to read.
            super::language::GrammarDialect::Blade => self.0.build_pattern(builder),
            dialect => {
                builder.build(|source| ast_grep_core::tree_sitter::StrDoc::try_new(source, dialect))
            }
        }
    }
}

/// `text` as a pattern over tree-sitter's tree of `lang` (every token kept).
pub(super) fn unfiltered_pattern(
    text: &str,
    lang: super::language::GrammarDialect,
) -> ast_grep_core::matcher::Pattern {
    ast_grep_core::matcher::Pattern::try_new(text, Unfiltered(lang)).unwrap()
}

/// `text` as a pattern over documents of type `D` of `lang`: a tape's (`TapeDoc`), else the unfiltered
/// one over tree-sitter's tree.
pub(super) fn pattern_for<D: 'static>(
    text: &str,
    lang: super::language::GrammarDialect,
) -> ast_grep_core::matcher::Pattern {
    if std::any::TypeId::of::<D>() == std::any::TypeId::of::<super::tape::TapeDoc>() {
        ast_grep_core::matcher::Pattern::try_new(text, lang).unwrap()
    } else {
        unfiltered_pattern(text, lang)
    }
}

/// This test binary as a child process at the lowest priority (AGENTS.md: every test run at a high nice value):
/// at nice 19 on Unix, set in the child before it runs (`nice -n 19`'s `setpriority`), the binary itself the program
/// started: a runner that knows its own executable (Relax runs a spawn of it as the same program) sees it, where
/// `nice <binary>` is a spawn of another program. On Windows, which has no `nice`, started in the idle priority class.
pub(crate) fn niced_self() -> std::process::Command {
    let exe = std::env::current_exe().expect("the test binary's path");
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt as _;
        let mut c = std::process::Command::new(exe);
        // SAFETY: runs in the child between fork and exec, calling only `setpriority` (async-signal-safe). Lowering
        // a process's own priority needs no privilege; where it fails the child runs at its parent's.
        unsafe {
            c.pre_exec(|| {
                libc::setpriority(libc::PRIO_PROCESS as _, 0, 19);
                Ok(())
            });
        }
        c
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        use windows_sys::Win32::System::Threading::{BELOW_NORMAL_PRIORITY_CLASS, GetCurrentProcess, GetPriorityClass, IDLE_PRIORITY_CLASS};
        let mut c = std::process::Command::new(exe);
        // Windows' classes are strict where Unix's nice is a share: a child in a class below the tests beside it
        // (the farm runs them below normal) gets no core while they run (a 15 s graph took 37 s under the quick
        // tier). A test already below normal hands its class on (a child inherits it); one at normal or above starts
        // its child below normal.
        // SAFETY: the process's pseudo-handle; no arguments otherwise.
        let mine = unsafe { GetPriorityClass(GetCurrentProcess()) };
        if mine != BELOW_NORMAL_PRIORITY_CLASS && mine != IDLE_PRIORITY_CLASS {
            c.creation_flags(BELOW_NORMAL_PRIORITY_CLASS);
        }
        c
    }
    #[cfg(not(any(unix, windows)))]
    std::process::Command::new(exe)
}
