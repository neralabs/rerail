//! What `describeRr` and `runRr` report, read through their entries: a rule file's facts, a run that goes on past a
//! policy that fails, and each finding's span.

use super::{describe, run, spans::{self, FileSpans}};
use crate::code_rule_dsl::logic::plan::corpus::session::Handle;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// A rule's own library file, kept beside it under `lib/`, as a pack keeps one.
const CALLS: &str = ".decl shout_call(c: node)\nshout_call(c) :- kind(c, \"call\"), field(c, \"function\", f), text(f, \"shout\").\n";

/// Each call of `shout()`, through the library file beside the rule.
const SHOUT: &str = ".policy \"rr-host-shout\" revision 2
.description \"Calls of shout().\"
.language python
.mode log
.scope include \"**/*.py\"
.scope exclude \"vendor/**\"

#include \"lib/calls.rerail\"

.violation Shout(at: node) \"shout() is called here\"
    suppress ruff \"T201\"
Shout(c) :- shout_call(c).

.test one
    .fixture \"a.py\" `shout(1)`
    .expect Shout at \"a.py\":1
.end
";

/// A valid program that declares no finding: its run fails (`tools::run_rr`).
const QUIET: &str = ".policy \"rr-host-quiet\" revision 1\n.language python\n.mode log\n.decl q(n: node)\nq(n) :- kind(n, \"call\").\n";

const MULTI_BYTE: &str = "greeting = \"héllo wörld 漢字\"; shout(\"ü\")\n";
const MULTI_LINE: &str = "def f():\n    return shout(\n        1,\n    )\n";

/// A fresh folder for one test, with `files` written in it.
fn folder(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = crate::code_rule_dsl::fixtures::temp().with_extension(name);
    let _ = std::fs::remove_dir_all(&root);
    for (path, text) in files {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().expect("a file's folder")).unwrap();
        std::fs::write(path, text).unwrap();
    }
    dunce::canonicalize(&root).unwrap()
}

/// `run::run` of `policies` over `root`, its outputs under `root/../<root>.out`.
fn run_over(root: &Path, policies: &[PathBuf]) -> Value {
    let out = root.with_extension("out");
    let _ = std::fs::remove_dir_all(&out);
    std::fs::create_dir_all(&out).unwrap();
    let request = json!({"root": root, "policies": policies, "out": out});
    let result = run::run(&request.to_string()).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    serde_json::from_str(&result).unwrap()
}

fn byte_offset(text: &str, needle: &str) -> usize {
    text.find(needle).expect("the needle")
}

#[test]
fn describe_reads_what_a_rule_states_and_names_why_a_file_is_refused() {
    let root = folder(
        "rr-host-describe",
        &[
            ("lib/calls.rerail", CALLS),
            ("shout.rerail", SHOUT),
            ("bad.rerail", ".policy \"bad\" revision 1\nBad(c) :- kind(c, \"call\"\n"),
            ("coded.rerail", ".policy \"coded\" revision 1\n.language python\n.mode steer\n.violation Coded(at: node, c: symbol) code {c} \"x\"\nCoded(n, \"A1\") :- kind(n, \"call\").\n"),
        ],
    );
    let rows = describe::describe(&[root.join("shout.rerail"), root.join("bad.rerail"), root.join("coded.rerail")]);
    let _ = std::fs::remove_dir_all(&root);
    let row = &rows[0];
    assert_eq!(row["ok"], true, "{row:#}");
    assert_eq!([&row["id"], &row["revision"], &row["description"], &row["mode"], &row["language"]], [&json!("rr-host-shout"), &json!(2), &json!("Calls of shout()."), &json!("log"), &json!("python")]);
    assert_eq!(row["scope"], json!({"include": ["**/*.py"], "exclude": ["vendor/**"], "text": [], "toolCalls": false, "calls": null}));
    let violations = json!([{"name": "Shout", "suppress": [{"tool": "ruff", "rules": ["T201"]}], "fixes": []}]);
    assert_eq!([&row["codes"], &row["tests"], &row["violations"], &row["options"]], [&json!(["Shout"]), &json!(1), &violations, &json!([])]);
    let files: Vec<&str> = row["files"].as_array().unwrap().iter().map(|file| file["path"].as_str().unwrap()).collect();
    assert!(files[0].ends_with("shout.rerail") && files.iter().any(|file| file.ends_with("lib/calls.rerail")), "{files:?}");
    let bad = rows[1]["error"].as_str().unwrap();
    assert_eq!((&rows[1]["ok"], bad.matches("bad.rerail").count()), (&json!(false), 1), "{bad}");
    let coded = rows[2]["error"].as_str().unwrap();
    assert!(rows[2]["ok"] == false && coded.contains(".violation Coded: its code is a column"), "{coded}");
}

/// The scope is described as the run selects files by it, every form included: `dirs` and `tests false` narrow what a
/// write starts a run for as `include` and `exclude` do, `text` names files read whatever their language, and an
/// include taken from a policy option leaves every file in.
#[test]
fn describe_gives_the_scope_the_run_selects_files_by() {
    let rule = |scope: &str| format!(".policy \"rr-host-scoped\" revision 1\n.language python\n.mode log\n{scope}\n#include \"python/ast.rerail\"\n.violation Call(at: node) \"a call\"\nCall(c) :- kind(c, \"call\").\n");
    let root = folder(
        "rr-host-describe-scope",
        &[
            ("forms.rerail", &rule(".scope dirs \"shop\", \"api/\"\n.scope exclude \"shop/migrations/**\"\n.scope tests false\n.scope text \"**/*.md\"")),
            ("option.rerail", &rule(".scope dirs option(\"roots\")\n.scope exclude option(\"skipped\"), \"vendor/**\"")),
        ],
    );
    let rows = describe::describe(&[root.join("forms.rerail"), root.join("option.rerail")]);
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(
        rows[0]["scope"],
        json!({
            "include": ["shop/**", "api/**"],
            "exclude": ["shop/migrations/**", "test/**", "**/test/**", "tests/**", "**/tests/**"],
            "text": ["**/*.md"],
            "toolCalls": false,
            "calls": null,
        }),
        "{:#}",
        rows[0]
    );
    assert_eq!(rows[1]["scope"], json!({"include": [], "exclude": ["vendor/**"], "text": [], "toolCalls": false, "calls": null}), "{:#}", rows[1]);
}

/// A rule that reads tool calls is described with the calls a finding of it can be at: the tools and the arguments
/// its positive atoms write, through the relations it derives (a rule needs what its narrowest atom does, a relation
/// what any of its rules does, recursion included); an argument read by a variable key, or only under a negation,
/// leaves the call open.
#[test]
fn describe_gives_the_calls_a_tool_call_rules_finding_can_be_at() {
    let rule = |id: &str, body: &str| format!(".policy \"{id}\" revision 1\n.mode steer\n.scope tool_calls\n.violation V(at: symbol) code \"{id}\" \"found\"\n{body}\n");
    let files = [
        ("command.rerail", rule("rr-host-command", ".decl pushed(c: symbol)\npushed(c) :- tool_input(c, \"command\", s), match(\"(?s:.*)push(?s:.*)\", s).\n.decl quiet(c: symbol)\nquiet(c) :- tool_input(c, \"description\", s), match(\"quiet\", s).\nV(c) :- tool_call(c, _), pushed(c), !quiet(c).")),
        ("either.rerail", rule("rr-host-either", "V(c) :- tool_call(c, \"Bash\"), (tool_input(c, \"command\", s) ; tool_input(c, \"script\", s)), match(\"(?s:.*)push(?s:.*)\", s).")),
        ("any-key.rerail", rule("rr-host-any-key", "V(c) :- tool_input(c, k, s), k != \"description\", match(\"(?s:.*)secret(?s:.*)\", s).")),
        ("negated.rerail", rule("rr-host-negated", "V(c) :- tool_call(c, \"Edit\"), !tool_input(c, \"file_path\", _).")),
        ("recursive.rerail", rule("rr-host-recursive", ".decl a(c: symbol)\n.decl b(c: symbol)\na(c) :- tool_input(c, \"path\", _).\na(c) :- b(c).\nb(c) :- a(c), tool_call(c, \"Read\").\nV(c) :- b(c).")),
    ];
    let written: Vec<(&str, &str)> = files.iter().map(|(name, text)| (*name, text.as_str())).collect();
    let root = folder("rr-host-describe-calls", &written);
    let rows = describe::describe(&files.map(|(name, _)| root.join(name)));
    let _ = std::fs::remove_dir_all(&root);
    let calls: Vec<Value> = rows.iter().map(|row| row["scope"]["calls"].clone()).collect();
    assert_eq!(calls, [
        json!({"tools": null, "inputs": ["command"]}),
        json!({"tools": ["Bash"], "inputs": ["command", "script"]}),
        json!({"tools": null, "inputs": null}),
        json!({"tools": ["Edit"], "inputs": null}),
        json!({"tools": ["Read"], "inputs": ["path"]}),
    ], "{rows:#?}");
}

/// Decision 0724: a file's description is kept as an image under a key of the files its program reads, and read again
/// while each is as it was: an edit to an included file, or to the file itself, is another key, described afresh; the
/// bytes put back find the first again. A file that does not describe is not kept.
#[test]
fn a_description_is_kept_while_the_files_it_read_hold() {
    let coded = ".policy \"coded\" revision 1\n.language python\n.mode steer\n.violation Coded(at: node, c: symbol) code {c} \"x\"\nCoded(n, \"A1\") :- kind(n, \"call\").\n";
    let root = folder("rr-host-describe-kept", &[("lib/calls.rerail", CALLS), ("shout.rerail", SHOUT), ("coded.rerail", coded)]);
    let (shout, calls) = (root.join("shout.rerail"), root.join("lib/calls.rerail"));
    assert_eq!(describe::kept(&shout), None, "nothing kept before the first describe");
    let first = describe::describe(&[shout.clone(), root.join("coded.rerail")]);
    assert_eq!(describe::kept(&shout).as_ref(), Some(&first[0]), "kept as described");
    assert_eq!(describe::describe(std::slice::from_ref(&shout))[0], first[0], "read again as kept");
    assert_eq!((&first[1]["ok"], describe::kept(&root.join("coded.rerail"))), (&json!(false), None), "a file that does not describe is not kept");
    std::fs::write(&calls, CALLS.replace("text(f, \"shout\")", "text(f, \"shout\"), !option(\"quiet\", \"true\")")).unwrap();
    assert_eq!(describe::kept(&shout), None, "an included file edited: another key");
    let edited = describe::describe(std::slice::from_ref(&shout));
    assert_eq!(edited[0]["options"], json!(["quiet"]), "described afresh: {:#}", edited[0]);
    std::fs::write(&calls, CALLS).unwrap();
    assert_eq!(describe::kept(&shout).as_ref(), Some(&first[0]), "its bytes put back: the first kept again");
    std::fs::write(&shout, SHOUT.replace("Calls of shout().", "Each call of shout().")).unwrap();
    assert_eq!(describe::kept(&shout), None, "the file edited: another key");
    assert_eq!(describe::describe(std::slice::from_ref(&shout))[0]["description"], json!("Each call of shout()."));
    let _ = std::fs::remove_dir_all(&root);
}

/// Decision 0724 §6: the images a describe keeps (its files' graphs, their modules, their descriptions) join one run's
/// waves, so the image store takes them in a few transactions, not one each: a cold Python pack's 1,077 commits grew
/// the store's WAL to 25 MB, whose checkpoints the describe then waited for. A read of a key the wave still holds seals
/// it (decision 0306), so there are a few; the store is the process's, which the tests beside this one write too, so
/// the bound is a share of the images, not a count.
#[test]
fn a_describe_keeps_its_images_in_a_few_transactions() {
    let files: Vec<(String, String)> = (0..12).map(|k| (format!("r{k}.rerail"), SHOUT.replace("rr-host-shout", &format!("rr-host-shout-{k}")))).collect();
    let mut written: Vec<(&str, &str)> = files.iter().map(|(name, text)| (name.as_str(), text.as_str())).collect();
    written.push(("lib/calls.rerail", CALLS));
    let root = folder("rr-host-describe-waves", &written);
    // Held through the describe, so its writer lives on: `written` waits for every wave the describe sealed.
    let store = crate::code_rule_dsl::logic::rr::images::store().expect("the image store");
    store.written().expect("the writes before");
    let before = store.written_so_far();
    let rows = describe::describe(&files.iter().map(|(name, _)| root.join(name)).collect::<Vec<_>>());
    store.written().expect("the describe's writes");
    let after = store.written_so_far();
    let _ = std::fs::remove_dir_all(&root);
    let (jobs, transactions) = (after.jobs - before.jobs, after.batches - before.batches);
    assert!(rows.iter().all(|row| row["ok"] == true), "{rows:#?}");
    assert!(jobs >= 24, "a graph and a description kept for each of the 12 files: {jobs} jobs");
    assert!(transactions * 2 < jobs, "{transactions} transactions for {jobs} images");
}

#[test]
fn a_run_goes_on_past_a_policy_that_fails_and_spans_each_finding() {
    let root = folder("rr-host-run", &[("src/text.py", MULTI_BYTE), ("src/call.py", MULTI_LINE)]);
    let rules = folder("rr-host-run-rules", &[("lib/calls.rerail", CALLS), ("shout.rerail", SHOUT), ("quiet.rerail", QUIET)]);
    let result = run_over(&root, &[rules.join("quiet.rerail"), rules.join("shout.rerail")]);
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    let failures = result["failures"].as_array().unwrap();
    assert_eq!(failures.len(), 1, "{result:#}");
    assert!(failures[0]["policy"].as_str().unwrap().ends_with("quiet.rerail") && failures[0]["message"].as_str().unwrap().contains("no .violation"), "{failures:?}");
    let finding = |path: &str| result["findings"].as_array().unwrap().iter().find(|finding| finding["path"] == path).cloned().unwrap_or_else(|| panic!("no finding in {path}: {result:#}"));
    let at = byte_offset(MULTI_BYTE, "shout(");
    let end = at + "shout(\"ü\")".len();
    assert_eq!(finding("src/text.py")["span"], json!({"startByte": at, "endByte": end, "startLine": 0, "startColumn": at, "endLine": 0, "endColumn": end}));
    let at = byte_offset(MULTI_LINE, "shout(");
    assert_eq!(finding("src/call.py")["line"], 2);
    assert_eq!(finding("src/call.py")["span"], json!({"startByte": at, "endByte": MULTI_LINE.rfind(')').unwrap() + 1, "startLine": 1, "startColumn": "    return ".len(), "endLine": 3, "endColumn": 5}));
}

/// A source with bytes that are not UTF-8 in a string literal (a test fixture's binary string) is read as the host
/// reads it, its bytes replacement characters: it fails no run, and is scanned as the other files are.
#[test]
fn a_file_with_bytes_that_are_not_utf8_in_a_literal_is_scanned_and_fails_no_run() {
    let root = folder("rr-host-not-utf8", &[("src/text.py", MULTI_BYTE), ("src/call.py", MULTI_LINE)]);
    std::fs::write(root.join("src/binary.py"), b"blob = '\xf0\xf0\xf0\xf0'; shout(3)\n").unwrap();
    let rules = folder("rr-host-not-utf8-rules", &[("lib/calls.rerail", CALLS), ("shout.rerail", SHOUT)]);
    let result = run_over(&root, &[rules.join("shout.rerail")]);
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    assert!(result["failures"].as_array().unwrap().is_empty(), "{result:#}");
    let mut paths: Vec<&str> = result["findings"].as_array().unwrap().iter().map(|f| f["path"].as_str().unwrap()).collect();
    paths.sort_unstable();
    assert_eq!(paths, ["src/binary.py", "src/call.py", "src/text.py"], "{result:#}");
    let finding = |path: &str| result["findings"].as_array().unwrap().iter().find(|f| f["path"] == path).cloned().unwrap();
    assert_eq!(finding("src/text.py")["span"], span_of(MULTI_BYTE, "shout(\"ü\")"));
    assert_eq!(finding("src/binary.py")["span"], span_of("blob = '\u{fffd}\u{fffd}\u{fffd}\u{fffd}'; shout(3)\n", "shout(3)"));
}

/// `run::run_kept` of `policies` over `root` as a run of `session`, into `out`, which the session keeps from run to run
/// as the resident child keeps its own (`RrSession`).
fn run_in_session(session: &Handle, root: &Path, out: &Path, policies: &[PathBuf]) -> Value {
    let _bound = session.bind();
    let request = json!({"root": root, "policies": policies, "out": out});
    serde_json::from_str(&run::run_kept(&request.to_string()).unwrap()).unwrap()
}

/// A run's findings as (path, line), sorted.
fn found_at(result: &Value) -> Vec<(String, i64)> {
    let mut found: Vec<(String, i64)> = result["findings"].as_array().unwrap().iter().map(|f| (f["path"].as_str().unwrap().to_owned(), f["line"].as_i64().unwrap())).collect();
    found.sort();
    found
}

#[test]
fn a_sessions_run_after_an_edit_finds_what_a_run_with_nothing_kept_finds() {
    let root = folder("rr-host-session", &[("a.py", "shout(1)\n"), ("b.py", "x = 1\n")]);
    let rules = folder("rr-host-session-rules", &[("lib/calls.rerail", CALLS), ("shout.rerail", SHOUT)]);
    let policies = [rules.join("shout.rerail")];
    let (kept, out) = (root.with_extension("session"), root.with_extension("session-out"));
    std::fs::create_dir_all(&out).unwrap();
    let session = Handle::open(&kept).unwrap();
    let first = run_in_session(&session, &root, &out, &policies);
    std::fs::write(root.join("b.py"), "x = 1\nshout(2)\n").unwrap();
    let after = run_in_session(&session, &root, &out, &policies);
    let fresh = run_over(&root, &policies);
    let _ = [&root, &rules, &kept, &out].map(std::fs::remove_dir_all);
    assert_eq!(found_at(&first), [("a.py".to_owned(), 1)], "{first:#}");
    assert_eq!(found_at(&after), [("a.py".to_owned(), 1), ("b.py".to_owned(), 2)], "{after:#}");
    assert_eq!(after["findings"], fresh["findings"]);
    assert_eq!((&first["paths"], &after["paths"]), (&json!(["a.py", "b.py"]), &json!(["a.py", "b.py"])), "the files each run listed");
}

/// Decision 0791: a session's check after a file is restored to the text its first run read finds what a run with
/// nothing kept finds. Two `.language typescript` policies run as one pack, a run a dialect (`a.ts` into the pack's
/// folder, `b.js` into the `javascript` one below it), each check into an outputs folder of its own. Restored, `a.ts`
/// is read from the memo whole and its run makes no row of `rr-host-ts-yell`'s finding relation; the relation is
/// written with its columns, so the policy's own outputs, which take their columns from that run, hold `b.js`'s
/// finding whole. Before, they held it as a row of no columns, and reading its `at` panicked.
#[test]
fn a_sessions_run_after_a_file_is_restored_finds_what_a_run_with_nothing_kept_finds() {
    let original = "quiet(1);\n";
    let root = folder("rr-host-session-restored", &[("a.ts", original), ("b.js", "shout(1);\nyell(2);\n")]);
    let rules = folder(
        "rr-host-session-restored-rules",
        &[
            ("shout.rerail", &calls_of("rr-host-ts-shout", "typescript", "call_expression", "shout", "no-shout", "eslint \"no-shout\"")),
            ("yell.rerail", &calls_of("rr-host-ts-yell", "typescript", "call_expression", "yell", "no-yell", "eslint \"no-yell\"")),
        ],
    );
    let policies = [rules.join("shout.rerail"), rules.join("yell.rerail")];
    let (kept, out) = (root.with_extension("session"), root.with_extension("session-out"));
    let session = Handle::open(&kept).unwrap();
    let run = |check: &str| {
        let out = out.join(check);
        std::fs::create_dir_all(&out).unwrap();
        run_in_session(&session, &root, &out, &policies)
    };
    let first = run("first");
    std::fs::write(root.join("a.ts"), format!("{original}quiet(2);\n")).unwrap();
    let edited = run("edited");
    std::fs::write(root.join("a.ts"), original).unwrap();
    let restored = run("restored");
    let fresh = run_over(&root, &policies);
    let _ = [&root, &rules, &kept, &out].map(std::fs::remove_dir_all);
    let found = |result: &Value| -> Vec<(String, String, i64)> {
        let mut found: Vec<(String, String, i64)> = result["findings"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| (f["policy"].as_str().unwrap().to_owned(), f["path"].as_str().unwrap().to_owned(), f["line"].as_i64().unwrap()))
            .collect();
        found.sort();
        found
    };
    let expected = [("rr-host-ts-shout".to_owned(), "b.js".to_owned(), 1), ("rr-host-ts-yell".to_owned(), "b.js".to_owned(), 2)];
    assert_eq!(found(&first), expected, "{first:#}");
    assert_eq!(found(&edited), expected, "{edited:#}");
    assert_eq!(found(&restored), expected, "{restored:#}");
    assert_eq!(restored["findings"], fresh["findings"]);
}

/// The span of `needle`'s first place in `text`, as a finding's span gives it (byte and line, 0-based, the column in
/// bytes).
fn span_of(text: &str, needle: &str) -> Value {
    let at = byte_offset(text, needle);
    let end = at + needle.len();
    let place = |byte: usize| (text[..byte].matches('\n').count(), byte - text[..byte].rfind('\n').map_or(0, |n| n + 1));
    let ((line, column), (end_line, end_column)) = (place(at), place(end));
    json!({"startByte": at, "endByte": end, "startLine": line, "startColumn": column, "endLine": end_line, "endColumn": end_column})
}

/// Each finding of `result` by its line: its span, and its fix applied to `text` (none: `text` as it is).
fn spans_and_fixes(result: &Value, text: &str) -> Vec<(i64, Value, String)> {
    let mut found: Vec<(i64, Value, String)> = result["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| (f["line"].as_i64().unwrap(), f["span"].clone(), if f["fix"].is_null() { text.to_owned() } else { applied(text, &f["fix"]) }))
        .collect();
    found.sort_by_key(|(line, _, _)| *line);
    found
}

/// A Vue component whose code is guest trees of its file: its `<script>`'s, and its `{{ }}`'s.
const VUE_CODE: &str = "<template>\n  <p>{{ shout(2) }}</p>\n</template>\n<script>\nshout(1)\n</script>\n";

/// Each call of shout() in a Vue component's code, and its fix: the call's function renamed.
const VUE_CALLS: &str = ".policy \"rr-host-vue-calls\" revision 1
.language vue
.mode log
.scope include \"**/*.vue\"
.violation Call(at: node) \"shout() is called here\"
    fix quieted \"Quieten the call\"
Call(c) :- kind(s, \"script_element\"), child(s, raw, _), kind(raw, \"raw_text\"), parsed(raw, \"javascript\", p),
    within(c, p), kind(c, \"call_expression\"), field(c, \"function\", f), text(f, \"shout\").
Call(c) :- kind(i, \"interpolation\"), child(i, raw, _), kind(raw, \"raw_text\"), parsed(raw, \"javascript\", p),
    within(c, p), kind(c, \"call_expression\"), field(c, \"function\", f), text(f, \"shout\").
quieted(c) :- field(c, \"function\", f) => replace(f, `quiet`).
";

/// Decision 0725: a finding at a node of a guest document (a Vue `<script>`'s, a `{{ }}`'s) spans the node's bytes in
/// its file, as a finding at a node of the file's own tree does, not its line; and a fix on a guest's node composes
/// from the node's bytes there.
#[test]
fn a_finding_in_a_vue_components_code_spans_its_node_and_its_fix_composes() {
    let root = folder("rr-host-vue-guest", &[("c.vue", VUE_CODE)]);
    let rules = folder("rr-host-vue-guest-rules", &[("calls.rerail", VUE_CALLS)]);
    let result = run_over(&root, &[rules.join("calls.rerail")]);
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    let expected = vec![
        (2, span_of(VUE_CODE, "shout(2)"), VUE_CODE.replacen("shout(2)", "quiet(2)", 1)),
        (5, span_of(VUE_CODE, "shout(1)"), VUE_CODE.replacen("shout(1)", "quiet(1)", 1)),
    ];
    assert_eq!(spans_and_fixes(&result, VUE_CODE), expected, "{result:#}");
}

/// A Blade view's PHP: its `@php` block and its echoes, compiled to a PHP program whose nodes stand for the bytes of
/// the template they came from.
const BLADE: &str = "<div>\n@php\n    $x = shout(1);\n@endphp\n<p>{{ shout(2) }}</p>\n</div>\n";

/// Decision 0725: a finding at a node of a Blade view's compiled PHP spans the template bytes the node stands for.
#[test]
fn a_finding_in_a_blade_views_php_spans_its_node_in_the_template() {
    let calls = ".policy \"rr-host-blade-calls\" revision 1\n.language blade\n.mode log\n.scope include \"**/*.blade.php\"\n#include \"blade/syntax.rerail\"\n.violation Call(at: node) \"shout() is called here\"\nCall(c) :- blade_code(c), kind(c, \"function_call_expression\"), field(c, \"function\", f), text(f, \"shout\").\n";
    let root = folder("rr-host-blade-guest", &[("v.blade.php", BLADE)]);
    let rules = folder("rr-host-blade-guest-rules", &[("calls.rerail", calls)]);
    let result = run_over(&root, &[rules.join("calls.rerail")]);
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    let expected = vec![(3, span_of(BLADE, "shout(1)"), BLADE.to_owned()), (5, span_of(BLADE, "shout(2)"), BLADE.to_owned())];
    assert_eq!(spans_and_fixes(&result, BLADE), expected, "{result:#}");
}

/// Decision 0725: a Python string annotation is a guest parsed in a wrapper `( … )` one byte before the string's text;
/// a finding at a node inside it spans the node's bytes inside the quotes. Decision 0726: in an annotation that is no
/// plain copy of its string (here an escaped one), every node stands at the whole string, as Ruff places it.
#[test]
fn a_finding_in_a_string_annotation_spans_its_node_inside_the_string() {
    let text = "def f(x: \"shout(1)\"):\n    pass\ndef g(y: \"shout(\\\"a\\\")\"):\n    pass\n";
    let calls = ".policy \"rr-host-annotation-calls\" revision 1\n.language python\n.mode log\n.violation Call(at: node) \"shout() is called here\"\nCall(p) :- kind(s, \"string\"), parsed(s, \"annotation\", p), kind(p, \"call\"), field(p, \"function\", f), text(f, \"shout\").\n";
    let root = folder("rr-host-annotation-guest", &[("a.py", text)]);
    let rules = folder("rr-host-annotation-guest-rules", &[("calls.rerail", calls)]);
    let result = run_over(&root, &[rules.join("calls.rerail")]);
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    let expected = vec![(1, span_of(text, "shout(1)"), text.to_owned()), (3, span_of(text, "\"shout(\\\"a\\\")\""), text.to_owned())];
    assert_eq!(spans_and_fixes(&result, text), expected, "{result:#}");
}

/// A host node read through a relation that may hold a guest's nodes is not tested in the guest's grammar: `key(k)`
/// reads `value`, whose requests also take the eslintDirective guests `item` reads, so the rule over it is cloned for
/// those guests with its kinds named in their grammar. The clone held `!kind(k, "property_identifier")` (a kind that
/// grammar lacks) for every host node, the property identifier `a` too; only the string key is not one.
#[test]
fn a_guest_clone_of_a_rule_tests_no_host_node_in_the_guests_grammar() {
    let text = "var x = { a: b, ['a']: b };\n";
    let keys = ".policy \"rr-host-guest-clone\" revision 1\n.language typescript\n.mode log\n#include \"core.rerail\"\n\
        .violation NotIdentifier(at: node) \"not a property identifier\"\n.decl key(k: node)\n\
        key(k) :- kind(k, \"property_identifier\").\nkey(k) :- kind(k, \"string\"), value(k, _).\n\
        .decl item(r: node, x: symbol)\nitem(r, x) :- kind(c, \"comment\"), parsed(c, \"eslintDirective\", r), value(r, x).\n\
        NotIdentifier(k) :- key(k), !kind(k, \"property_identifier\").\n.violation Item(at: node) \"an item\"\nItem(r) :- item(r, _).\n";
    let root = folder("rr-host-guest-clone", &[("a.ts", text)]);
    let rules = folder("rr-host-guest-clone-rules", &[("keys.rerail", keys)]);
    let result = run_over(&root, &[rules.join("keys.rerail")]);
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    let at: Vec<i64> = result["findings"].as_array().unwrap().iter().map(|f| f["span"]["startByte"].as_i64().unwrap()).collect();
    assert_eq!(at, [i64::try_from(text.find("'a'").unwrap()).unwrap()], "{result:#}");
}

/// Decision 0726: a finding at a `match` group's span (no node of the file's tree) spans its line's text from the column
/// the run gave its `at`, not from the line's start: here the `except` keyword of a bare except, at the line's start and
/// indented.
#[test]
fn a_finding_at_a_match_groups_span_starts_at_its_column() {
    let text = "try:\n    pass\nexcept:\n    pass\ndef f():\n    try:\n        pass\n    except :\n        pass\n";
    let bare = ".policy \"rr-host-bare-except\" revision 1\n.language python\n.mode log\n.violation Bare(at: loc) \"a bare except\"\nBare(kw) :- kind(x, \"except_clause\"), !field(x, \"value\", _), match(\"(?s)(?<kw>except)\\\\b.*\", x).\n";
    let root = folder("rr-host-match-span", &[("a.py", text)]);
    let rules = folder("rr-host-match-span-rules", &[("bare.rerail", bare)]);
    let result = run_over(&root, &[rules.join("bare.rerail")]);
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    let expected = vec![(3, span_of(text, "except:"), text.to_owned()), (8, span_of(text, "except :"), text.to_owned())];
    assert_eq!(spans_and_fixes(&result, text), expected, "{result:#}");
}

/// Declarations of several kinds on one line, each a finding whose message names its keyword.
const KEYWORDS: &str = "var a; var b; let c; let d; const e = 1; const f = 2;\n";

/// A policy reporting each declaration of `KEYWORDS` at `at` (`loc`: its keyword's `match` group span; `node`: the
/// declaration), its message naming the keyword.
fn keyword_policy(at: &str) -> String {
    let head = if at == "loc" { "t" } else { "d" };
    format!(".policy \"rr-host-keyword-{at}\" revision 1\n.language typescript\n.mode log\n\
             .violation Kw(at: {at}, k: symbol) \"a '{{k}}' statement\"\n\
             Kw({head}, k) :- (kind(d, \"variable_declaration\") ; kind(d, \"lexical_declaration\")),\n    \
             match(\"(?s)(?<t>[a-z]+)\\\\b.*\", d), text(t, k).\n")
}

/// Each finding's span belongs to its message, as their rows pair them: several findings of a `.violation` on one
/// line, their messages naming their own keyword, at a `match` group's span (placed at their line, then at the
/// column of their row in the `violation` index) and at a node.
#[test]
fn each_findings_span_is_the_one_of_its_message() {
    let root = folder("rr-host-keyword", &[("a.ts", KEYWORDS)]);
    let rules = folder("rr-host-keyword-rules", &[("loc.rerail", &keyword_policy("loc")), ("node.rerail", &keyword_policy("node"))]);
    let result = run_over(&root, &[rules.join("loc.rerail"), rules.join("node.rerail")]);
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    let found = |policy: &str| -> Vec<(i64, String)> {
        let of = result["findings"].as_array().unwrap().iter().filter(|f| f["policy"] == policy);
        let mut found: Vec<(i64, String)> = of.map(|f| (f["span"]["startColumn"].as_i64().unwrap(), f["message"].as_str().unwrap().to_owned())).collect();
        found.sort();
        found
    };
    let keywords = ["var a", "var b", "let c", "let d", "const e", "const f"];
    let expected: Vec<(i64, String)> = keywords
        .iter()
        .map(|k| (i64::try_from(byte_offset(KEYWORDS, k)).unwrap(), format!("a '{}' statement", k.split(' ').next().unwrap())))
        .collect();
    assert_eq!(found("rr-host-keyword-loc"), expected, "at: loc: {result:#}");
    assert_eq!(found("rr-host-keyword-node"), expected, "at: node: {result:#}");
}

/// A library whose text relation is `extensible`, and the look-alike `q`s of its words, at match spans in a word's span.
const LOOK: &str = ".decl look_text(t: loc) extensible
.decl look_word(t: loc, w: span)
look_word(t, w) :- look_text(t), match_all(\"(?<w>[a-z]+)\", t).
.decl look_char(t: loc, ch: span)
look_char(t, ch) :- look_word(t, w), match_all(\"(?<ch>q)\", w).
";

/// A policy that adds `rows` to the library's text relation and reports each `q` of them.
fn look_policy(id: &str, rows: &str) -> String {
    format!(".policy \"{id}\" revision 1\n.language python\n.mode log\n#include \"lib/look.rerail\"\n\
             .violation Look(at: span, ch: symbol) \"{{ch}} looks like q\"\nLook(c, x) :- look_text(p), look_char(p, c), text(c, x).\n{rows}\n")
}

/// Decision 0168: a batch's policies run as one pack find what each finds alone. Two policies that add different rows
/// to one `extensible` library relation (its strings, its docstrings) each read their own rows only: no finding
/// doubled, none at its line, none of one policy's under the other's id. The two bind the relation's column
/// differently (`kind(p, "string_content")`, and first `child(s, p, _)` of a string), so the pack lists the library's
/// `match_all` patterns under two overlapping kinds of span: each container is still scanned once per pattern.
#[test]
fn packed_policies_extending_one_library_relation_find_what_each_finds_alone() {
    let text = "\"\"\"aq doc\"\"\"\nx = \"bq\"\n";
    let strings = look_policy("rr-host-look-strings", "look_text(p) :- kind(p, \"string_content\").");
    let docs = look_policy(
        "rr-host-look-docs",
        "look_text(p) :- kind(s, \"string\"), child(e, s, 0), kind(e, \"expression_statement\"), child(s, p, _), kind(p, \"string_content\").",
    );
    let root = folder("rr-host-look", &[("a.py", text)]);
    let rules = folder("rr-host-look-rules", &[("lib/look.rerail", LOOK), ("strings.rerail", &strings), ("docs.rerail", &docs)]);
    let (strings, docs) = (rules.join("strings.rerail"), rules.join("docs.rerail"));
    // A finding at a match span starts at its column; its end is its line's (decision 0726).
    let found = |result: &Value| -> Vec<(Value, Value, Value, Value)> {
        let mut found: Vec<(Value, Value, Value, Value)> = result["findings"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| (f["policy"].clone(), f["span"]["startLine"].clone(), f["span"]["startColumn"].clone(), f["message"].clone()))
            .collect();
        found.sort_by_key(|f| format!("{f:?}"));
        found
    };
    let packed = run_over(&root, &[strings.clone(), docs.clone()]);
    let mut alone = found(&run_over(&root, &[strings]));
    alone.extend(found(&run_over(&root, &[docs])));
    alone.sort_by_key(|f| format!("{f:?}"));
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    let q = |policy: &str, line: usize, column: usize| (json!(policy), json!(line), json!(column), json!("q looks like q"));
    let mut expected = vec![q("rr-host-look-docs", 0, 4), q("rr-host-look-strings", 0, 4), q("rr-host-look-strings", 1, 6)];
    expected.sort_by_key(|f| format!("{f:?}"));
    assert_eq!(alone, expected, "each alone");
    assert_eq!(found(&packed), expected, "packed: {packed:#}");
}

#[test]
fn a_finding_at_a_line_spans_its_text_and_one_at_the_file_its_start() {
    let root = folder("rr-host-lines", &[("m.py", "x = 1\ny = \"é\"\n")]);
    let file = FileSpans::read(&root, "m.py", Some("python")).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    let line = file.span(None, 2).unwrap();
    assert_eq!((line.start_byte, line.end_byte, line.start_line, line.start_column, line.end_line, line.end_column), (6, 14, 1, 0, 1, 8));
    let whole = file.span(None, 0).unwrap();
    assert_eq!((whole.start_byte, whole.end_byte, whole.start_line, whole.end_line), (0, 0, 0, 0));
    assert!(file.span(None, 3).is_none());
}

/// A Vue file whose `<script>` holds calls: its own nodes are the template's and the script element's, the calls a
/// guest's.
const VUE: &str = "<template><p>x</p></template>\n<script>\nshout(1);\nshout(\n  2,\n);\n</script>\n";

/// The span the suppressions stage keeps of a finding (`FileSpans::share`, from its read with the matchers' tree) is
/// the one the findings would read again (`FileSpans::read`): at each node or position of the file, and at a line for
/// a finding at none, in a Python file and in a Vue file, whose `<script>` is a guest. It is kept only while a
/// `Shared` lives.
#[test]
fn a_shared_span_is_the_one_a_second_read_of_the_file_gives() {
    let root = folder("rr-host-shared-spans", &[("m.py", MULTI_LINE), ("a.vue", VUE)]);
    for (path, lines) in [("m.py", 5), ("a.vue", 8)] {
        let label = crate::code_rule_dsl::language::label_of_path(path);
        let again = FileSpans::read(&root, path, label).unwrap();
        let places: Vec<(Option<i64>, i64)> = (0..64).flat_map(|low| (0..=lines).map(move |line| (Some(1 << 32 | low), line))).chain((0..=lines).map(|line| (None, line))).collect();
        assert!(places.iter().any(|&(node, line)| node.is_some() && again.span(node, line).is_some() && again.span(node, line) != again.span(None, line)), "{path}: no place names a node of the file");
        let shared = spans::Shared::enter();
        FileSpans::read_with_tree(&root, path, label).unwrap().share(path, label, &places);
        for &(node, line) in &places {
            assert_eq!(spans::shared(path, label, node, line), Some(again.placed(node, line)), "{path}: {node:?} at line {line}");
        }
        drop(shared);
        assert_eq!(spans::shared(path, label, None, 2), None);
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// Two policies over one file, one with a `suppress` line (whose stage reads the file and keeps its findings' spans,
/// `FileSpans::share`) and one without: each finding's span is its call's bytes, a guest's node's too (decision
/// 0725), and the two policies' findings on a line have the same span. In a Python file (one call over three lines)
/// and in a Vue file's `<script>`.
#[test]
fn a_findings_span_is_a_read_of_its_file_with_or_without_a_suppress_line() {
    let python_source = "x = 1\nshout(1)\nshout(\n    2,\n)\n";
    let root = folder("rr-host-spans-run", &[("m.py", python_source), ("a.vue", VUE)]);
    let vue = |id: &str, suppress: &str| {
        format!(".policy \"{id}\" revision 1\n.language vue\n.mode log\n.violation Found(at: node) code \"no-shout\" \"shout() is called here\"{suppress}\n\
            Found(c) :- kind(se, \"script_element\"), child(se, raw, _), kind(raw, \"raw_text\"), parsed(raw, \"javascript\", p),\n\
                within(c, p), kind(c, \"call_expression\"), field(c, \"function\", f), text(f, \"shout\").\n")
    };
    let python = calls_of("rr-host-span-py-suppress", "python", "call", "shout", "SH001", "ruff \"SH001\"");
    let files = [
        ("py-suppress.rerail", python.clone()),
        ("py.rerail", python.replace("rr-host-span-py-suppress", "rr-host-span-py").replace("\n    suppress ruff \"SH001\"", "")),
        ("vue-suppress.rerail", vue("rr-host-span-vue-suppress", "\n    suppress eslint \"no-shout\"")),
        ("vue.rerail", vue("rr-host-span-vue", "")),
    ];
    let rules = folder("rr-host-spans-run-rules", &files.iter().map(|(name, text)| (*name, text.as_str())).collect::<Vec<_>>());
    let result = run_over(&root, &files.map(|(name, _)| rules.join(name)));
    let findings = result["findings"].as_array().unwrap();
    assert_eq!(findings.len(), 8, "{result:#}");
    let mut by_line: std::collections::BTreeMap<(String, i64), Vec<Value>> = std::collections::BTreeMap::new();
    for finding in findings {
        let (path, line) = (finding["path"].as_str().unwrap(), finding["line"].as_i64().unwrap());
        let again = FileSpans::read(&root, path, crate::code_rule_dsl::language::label_of_path(path)).unwrap();
        let source = if path == "m.py" { python_source } else { VUE };
        // The call starting on the finding's line: from its `shout(` to its `)`.
        let start = source.match_indices("shout(").map(|(at, _)| at).find(|&at| source[..at].matches('\n').count() as i64 + 1 == line).unwrap();
        let call = json!(again.bytes(start, start + source[start..].find(')').unwrap() + 1));
        let span = &finding["span"];
        assert_eq!(*span, call, "{path}:{line}: {finding:#}");
        by_line.entry((path.to_owned(), line)).or_default().push(span.clone());
    }
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    assert_eq!(by_line.len(), 4, "{result:#}");
    assert!(by_line.values().all(|spans| spans.len() == 2 && spans[0] == spans[1]), "{by_line:#?}");
}

/// A policy of `language` that reports each call (a node of kind `call`) of `name()` with `code`, its `.violation`
/// honouring `suppress`.
fn calls_of(id: &str, language: &str, call: &str, name: &str, code: &str, suppress: &str) -> String {
    format!(
        ".policy \"{id}\" revision 1\n.language {language}\n.mode log\n\
         .violation Found(at: node) code \"{code}\" \"{name}() is called here\"\n    suppress {suppress}\n\
         Found(c) :- kind(c, \"{call}\"), field(c, \"function\", f), text(f, \"{name}\").\n"
    )
}

/// A `.violation`'s `suppress` lines drop the findings their linter's comments silence, as a JSON rule's `suppress`
/// does (the product's matchers read them), and keep those a comment names another code for: Ruff's `# noqa` in its
/// spellings and Bandit's `# nosec` (two policies of one language, run as one pack), and ESLint's directives (a
/// policy run alone).
#[test]
fn suppress_lines_drop_the_findings_the_linters_comments_silence() {
    let noqa = "shout(1)\nshout(2)  # noqa\nshout(3)  # noqa: SH001\nshout(4)  # NOQA: SH001\nshout(5)  # noqa: E501\nshout(6)  # noqa:SH001,E501\n";
    let nosec = "debug_run(1)\ndebug_run(2)  # nosec\ndebug_run(3)  # nosec B201\ndebug_run(4)  # nosec B101\n";
    let eslint = "shout(1);\nshout(2); // eslint-disable-line no-shout\n// eslint-disable-next-line no-shout\nshout(4);\nshout(5); // eslint-disable-line other-rule\n";
    let root = folder("rr-host-suppress", &[("noqa.py", noqa), ("nosec.py", nosec), ("eslint.js", eslint)]);
    let rules = folder(
        "rr-host-suppress-rules",
        &[
            ("ruff.rerail", &calls_of("rr-host-ruff", "python", "call", "shout", "SH001", "ruff \"SH001\"")),
            ("bandit.rerail", &calls_of("rr-host-bandit", "python", "call", "debug_run", "B201", "nosec \"B201\"")),
            ("eslint.rerail", &calls_of("rr-host-eslint", "javascript", "call_expression", "shout", "no-shout", "eslint \"no-shout\"")),
        ],
    );
    let together = run_over(&root, &[rules.join("ruff.rerail"), rules.join("bandit.rerail")]);
    let alone = run_over(&root, &[rules.join("eslint.rerail")]);
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    let lines = |result: &Value, path: &str| -> Vec<i64> {
        let mut lines: Vec<i64> = result["findings"].as_array().unwrap().iter().filter(|f| f["path"] == path).map(|f| f["line"].as_i64().unwrap()).collect();
        lines.sort_unstable();
        lines
    };
    assert_eq!(lines(&together, "noqa.py"), [1, 5], "{together:#}");
    assert_eq!(lines(&together, "nosec.py"), [1, 4], "{together:#}");
    assert_eq!(lines(&alone, "eslint.js"), [1, 5], "{alone:#}");
}

/// A program with no `.policy` names its findings' policy `""` (lowering's), and its `suppress` lines are kept under
/// that name: Ruff's `# noqa` naming the code drops its finding, one naming another code keeps it.
#[test]
fn suppress_lines_of_a_program_with_no_policy_drop_its_findings() {
    let noqa = "shout(1)\nshout(2)  # noqa: SH001\nshout(3)  # noqa: E501\n";
    let policy = ".language python\n.mode log\n\
        .violation Found(at: node) code \"SH001\" \"shout() is called here\"\n    suppress ruff \"SH001\"\n\
        Found(c) :- kind(c, \"call\"), field(c, \"function\", f), text(f, \"shout\").\n";
    let root = folder("rr-host-suppress-unnamed", &[("noqa.py", noqa)]);
    let rules = folder("rr-host-suppress-unnamed-rules", &[("unnamed.rerail", policy)]);
    let result = run_over(&root, &[rules.join("unnamed.rerail")]);
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    assert_eq!(result["failures"], json!([]), "{result:#}");
    let mut lines: Vec<i64> = result["findings"].as_array().unwrap().iter().map(|f| f["line"].as_i64().unwrap()).collect();
    lines.sort_unstable();
    assert_eq!(lines, [1, 3], "{result:#}");
}

/// A `.language typescript` policy runs once a dialect with files (`.ts` into its run's folder, `.js` into the
/// `javascript` folder below it), and its `suppress` lines read each file in its own dialect: an ESLint comment drops
/// the finding it names in the `.js` file as in the `.ts` one, both when two policies run as one pack
/// (`tools::pack_suppressed`) and when one runs alone (`tools::program_runs`).
#[test]
fn suppress_lines_drop_findings_in_each_dialect_of_a_typescript_run() {
    let source = "shout(1);\nshout(2); // eslint-disable-line no-shout\nyell(3);\nyell(4); // eslint-disable-line no-yell\n";
    let root = folder("rr-host-suppress-dialects", &[("a.ts", source), ("b.js", source)]);
    let rules = folder(
        "rr-host-suppress-dialects-rules",
        &[
            ("shout.rerail", &calls_of("rr-host-ts-shout", "typescript", "call_expression", "shout", "no-shout", "eslint \"no-shout\"")),
            ("yell.rerail", &calls_of("rr-host-ts-yell", "typescript", "call_expression", "yell", "no-yell", "eslint \"no-yell\"")),
        ],
    );
    let together = run_over(&root, &[rules.join("shout.rerail"), rules.join("yell.rerail")]);
    let alone = run_over(&root, &[rules.join("shout.rerail")]);
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    let lines = |result: &Value, policy: &str, path: &str| -> Vec<i64> {
        let mut lines: Vec<i64> = result["findings"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|f| f["policy"] == policy && f["path"] == path)
            .map(|f| f["line"].as_i64().unwrap())
            .collect();
        lines.sort_unstable();
        lines
    };
    for path in ["a.ts", "b.js"] {
        assert_eq!(lines(&together, "rr-host-ts-shout", path), [1], "{path}: {together:#}");
        assert_eq!(lines(&together, "rr-host-ts-yell", path), [3], "{path}: {together:#}");
        assert_eq!(lines(&alone, "rr-host-ts-shout", path), [1], "{path}: {alone:#}");
    }
    assert_eq!(together["findings"].as_array().unwrap().len(), 4, "{together:#}");
    assert_eq!(alone["findings"].as_array().unwrap().len(), 2, "{alone:#}");
}

/// `over {c}`: Bandit reads its `# nosec` over the lines of the node a line names, not only `at`'s. A finding at a
/// call's argument, on the call's second line, with `# nosec B201` on its third: dropped when the line reads over the
/// call, kept when it reads over `at` alone.
#[test]
fn a_suppress_line_reads_its_linters_comments_over_the_column_it_names() {
    let file = "debug_run(\n    1,\n)  # nosec B201\n";
    let policy = |id: &str, over: &str| {
        format!(
            ".policy \"{id}\" revision 1\n.language python\n.mode log\n\
             .violation Found(at: node, call: node) code \"B201\" \"debug_run() is called here\"\n    suppress nosec \"B201\"{over}\n\
             Found(a, c) :- kind(c, \"call\"), field(c, \"function\", f), text(f, \"debug_run\"), kind(a, \"integer\"), within(a, c).\n"
        )
    };
    let root = folder("rr-host-suppress-over", &[("over.py", file)]);
    let rules = folder("rr-host-suppress-over-rules", &[("over.rerail", &policy("rr-host-over", " over {call}")), ("at.rerail", &policy("rr-host-at", ""))]);
    let result = run_over(&root, &[rules.join("over.rerail"), rules.join("at.rerail")]);
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    let lines = |policy: &str| -> Vec<i64> { result["findings"].as_array().unwrap().iter().filter(|f| f["policy"] == policy).map(|f| f["line"].as_i64().unwrap()).collect() };
    assert_eq!(lines("rr-host-over"), Vec::<i64>::new(), "{result:#}");
    assert_eq!(lines("rr-host-at"), [2], "{result:#}");
}

/// A Vue file's `<script>` is a guest tree: an ESLint comment there drops the finding it names, as it does in a
/// JavaScript file, and keeps the next line's. Run twice: the second run reads the file's tape from the store,
/// which keeps the file's own tape alone, and the matchers' tree still holds the script's comments.
#[test]
fn a_vue_scripts_eslint_comments_drop_its_findings_on_a_warm_store_too() {
    let source = "<template><p>x</p></template>\n<script>\nshout(1); // eslint-disable-line no-shout\nshout(2);\n// eslint-disable-next-line no-shout\nshout(3);\n</script>\n";
    let policy = ".policy \"rr-host-vue\" revision 1\n.language vue\n.mode log\n\
        .violation Found(at: node) code \"no-shout\" \"shout() is called here\"\n    suppress eslint \"no-shout\"\n\
        Found(c) :- kind(se, \"script_element\"), child(se, raw, _), kind(raw, \"raw_text\"), parsed(raw, \"javascript\", p),\n\
            within(c, p), kind(c, \"call_expression\"), field(c, \"function\", f), text(f, \"shout\").\n";
    let root = folder("rr-host-vue", &[("a.vue", source)]);
    let rules = folder("rr-host-vue-rules", &[("vue.rerail", policy)]);
    let lines = |result: &Value| -> Vec<i64> {
        let mut lines: Vec<i64> = result["findings"].as_array().unwrap().iter().map(|f| f["line"].as_i64().unwrap()).collect();
        lines.sort_unstable();
        lines
    };
    let cold = run_over(&root, &[rules.join("vue.rerail")]);
    let warm = run_over(&root, &[rules.join("vue.rerail")]);
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    assert_eq!(lines(&cold), [4], "{cold:#}");
    assert_eq!(lines(&warm), [4], "{warm:#}");
}

/// Calls of shout(), named as the `loud` option says (unset: quietly), with two fixes: one whose rule never holds, and
/// one of two edits, the call's function and its arguments.
const QUIETEN: &str = ".policy \"rr-host-quieten\" revision 1
.language python
.mode log
.scope include \"**/*.py\"

#include \"lib/calls.rerail\"

.violation Shout(at: node, name: symbol) \"{name}() is called here\"
    fix never \"Never offered\"
    fix quiet \"Call a quiet function instead\"
Shout(c, \"shout\") :- shout_call(c), !option(\"loud\", \"true\").
Shout(c, \"SHOUT\") :- shout_call(c), option(\"loud\", \"true\").
never(c, _) :- text(c, \"never\") => replace(c, `never()`).
quiet(c, n) :- field(c, \"function\", f), field(c, \"arguments\", a) => replace(f, `quiet_$n`), replace(a, `($a, loud=False)`).
";

/// `run::run` of the policies over `root` with `options` (by policy), its outputs under `root/../<root>.out`.
fn run_with(root: &Path, policies: &[PathBuf], options: Value) -> Value {
    let out = root.with_extension("out");
    let _ = std::fs::remove_dir_all(&out);
    std::fs::create_dir_all(&out).unwrap();
    let request = json!({"root": root, "policies": policies, "out": out, "options": options});
    let result = run::run(&request.to_string()).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    serde_json::from_str(&result).unwrap()
}

/// Decision 0720: a policy's option values are its own in a run of several (each set of values a run of its own), the
/// options it takes are the names it reads, and a finding carries the first of its fixes whose every edit applies, as
/// one replacement with each placeholder filled.
#[test]
fn a_policy_runs_with_its_own_options_and_its_findings_carry_their_fixes() {
    let text = "x = 1\nshout(1)\n";
    let root = folder("rr-host-fixes", &[("a.py", text)]);
    // The same rule under another id, given no value in either run: it reads the option unset beside one given a value.
    let unset = QUIETEN.replace("rr-host-quieten", "rr-host-unset");
    let rules = folder("rr-host-fixes-rules", &[("lib/calls.rerail", CALLS), ("quieten.rerail", QUIETEN), ("unset.rerail", &unset), ("shout.rerail", SHOUT)]);
    let policies = [rules.join("quieten.rerail"), rules.join("unset.rerail"), rules.join("shout.rerail")];
    let quiet = run_with(&root, &policies, json!({}));
    let mut values = serde_json::Map::new();
    values.insert(rules.join("quieten.rerail").display().to_string(), json!({"loud": true}));
    let loud = run_with(&root, &policies, Value::Object(values));
    let describe = describe::describe(&[rules.join("quieten.rerail")]);
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    let finding = |result: &Value, policy: &str| result["findings"].as_array().unwrap().iter().find(|finding| finding["policy"] == policy).cloned().unwrap_or_else(|| panic!("no {policy} finding: {result:#}"));
    let at = byte_offset(text, "shout(");
    let span = json!({"startByte": at, "endByte": at + "shout(1)".len(), "startLine": 1, "startColumn": 0, "endLine": 1, "endColumn": "shout(1)".len()});
    assert_eq!(finding(&quiet, "rr-host-quieten")["fix"], json!({"span": span, "text": "quiet_shout((1), loud=False)"}), "{quiet:#}");
    assert_eq!(finding(&loud, "rr-host-unset")["message"], "shout() is called here", "{loud:#}");
    assert_eq!(finding(&loud, "rr-host-quieten")["message"], "SHOUT() is called here", "{loud:#}");
    assert_eq!(finding(&loud, "rr-host-quieten")["fix"]["text"], "quiet_SHOUT((1), loud=False)", "{loud:#}");
    // The other policy, run beside it with no values of its own, offers no fix and finds as it did.
    assert_eq!(finding(&loud, "rr-host-shout")["fix"], Value::Null);
    let fixes = json!([{"name": "Shout", "suppress": [], "fixes": ["never", "quiet"]}]);
    assert_eq!([&describe[0]["violations"], &describe[0]["options"]], [&fixes, &json!(["loud"])]);
}

/// Calls of shout() with three fixes, the first two not offered: two rules whose edits overlap (the call, and its
/// function inside it), and a deletion of the call beside an insertion after its function, inside the call. The third
/// is two rules, which rename the function and empty the arguments together.
const UNFIXABLE: &str = ".policy \"rr-host-unfixable\" revision 1
.language python
.mode log
.scope include \"**/*.py\"

#include \"lib/calls.rerail\"

.violation Shout(at: node) \"shout() is called here\"
    fix overlapping \"Overlapping edits\"
    fix removal \"Remove the call\"
    fix rename \"Call whisper() instead\"
Shout(c) :- shout_call(c).
overlapping(c) => replace(c, `quiet()`).
overlapping(c) :- field(c, \"function\", f) => replace(f, `quiet`).
removal(c) :- field(c, \"function\", f) => delete(c), insert_after(f, `_now`).
rename(c) :- field(c, \"function\", f) => replace(f, `whisper`).
rename(c) :- field(c, \"arguments\", a) => replace(a, `()`).
";

/// Decision 0720: a fix's edits are those of every rule of it that holds, as core.rerail's rules derive them, and a
/// finding carries its first fix whose edits all apply: not one whose edits overlap, whatever the edits are.
#[test]
fn a_fix_is_its_rules_edits_together_and_none_whose_edits_overlap_is_offered() {
    let root = folder("rr-host-unfixable", &[("a.py", "shout(1)\n")]);
    let rules = folder("rr-host-unfixable-rules", &[("lib/calls.rerail", CALLS), ("unfixable.rerail", UNFIXABLE)]);
    let result = run_over(&root, &[rules.join("unfixable.rerail")]);
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    let findings = result["findings"].as_array().unwrap();
    assert_eq!(findings.len(), 1, "{result:#}");
    let span = json!({"startByte": 0, "endByte": 8, "startLine": 0, "startColumn": 0, "endLine": 0, "endColumn": 8});
    assert_eq!((&findings[0]["code"], &findings[0]["fix"]), (&json!("Shout"), &json!({"span": span, "text": "whisper()"})), "{result:#}");
}

/// `text` with a finding's fix applied: its span's bytes replaced by its text.
fn applied(text: &str, fix: &Value) -> String {
    let byte = |key: &str| usize::try_from(fix["span"][key].as_u64().unwrap_or_else(|| panic!("no fix: {fix}"))).unwrap();
    format!("{}{}{}", &text[..byte("startByte")], fix["text"].as_str().unwrap(), &text[byte("endByte")..])
}

/// Each finding of `result`'s `policy` by its line, with its fix applied to `text`.
fn fixed_by_line(result: &Value, policy: &str, text: &str) -> Vec<(i64, String)> {
    let findings = result["findings"].as_array().unwrap().iter().filter(|finding| finding["policy"] == policy);
    let mut fixed: Vec<(i64, String)> = findings.map(|finding| (finding["line"].as_i64().unwrap(), applied(text, &finding["fix"]))).collect();
    fixed.sort();
    fixed
}

/// A policy over the calls of shout() whose one fix is `edit`, a rule of `fixed`, including `include` beside the calls.
fn shout_fixed(id: &str, include: &str, edit: &str) -> String {
    format!(".policy \"{id}\" revision 1\n.language python\n.mode log\n.scope include \"**/*.py\"\n\n#include \"lib/calls.rerail\"\n{include}\n.violation Shout(at: node) \"shout() is called here\"\n    fix fixed \"Fix the call\"\nShout(c) :- shout_call(c).\n{edit}\n")
}

/// core.rerail's `delete`: an item of a list takes one comma with it (the one after it, or for the last item the one
/// before it), and a statement alone on its line takes the line.
#[test]
fn a_deletion_takes_one_separator_in_a_list_and_a_lone_statements_lines() {
    let text = "f(shout(1), 2)\ng(1, shout(2))\nshout(3)\n";
    let root = folder("rr-host-delete", &[("a.py", text)]);
    let rules = folder("rr-host-delete-rules", &[("lib/calls.rerail", CALLS), ("drop.rerail", &shout_fixed("rr-host-drop", "", "fixed(c) => delete(c)."))]);
    let result = run_over(&root, &[rules.join("drop.rerail")]);
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    let expected = [(1, "f(2)\ng(1, shout(2))\nshout(3)\n"), (2, "f(shout(1), 2)\ng(1)\nshout(3)\n"), (3, "f(shout(1), 2)\ng(1, shout(2))\n")];
    assert_eq!(fixed_by_line(&result, "rr-host-drop", text), expected.map(|(line, fixed)| (line, fixed.to_owned())), "{result:#}");
}

/// core.rerail's `insert_before` and `insert_after`: beside a statement alone on its line, the text goes on a line of
/// its own at the statement's indentation; beside an item of a list (one alone too), with a comma.
#[test]
fn an_insertion_goes_on_its_own_line_beside_a_statement_and_with_a_separator_in_a_list() {
    let text = "def f():\n    shout(1)\n    g(shout(2))\n";
    let root = folder("rr-host-insert", &[("a.py", text)]);
    let before = shout_fixed("rr-host-before", "", "fixed(c) => insert_before(c, `log()`).");
    let after = shout_fixed("rr-host-after", "", "fixed(c) => insert_after(c, `log()`).");
    let rules = folder("rr-host-insert-rules", &[("lib/calls.rerail", CALLS), ("before.rerail", &before), ("after.rerail", &after)]);
    let result = run_over(&root, &[rules.join("before.rerail"), rules.join("after.rerail")]);
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    let expect = |fixed: [(i64, &str); 2]| fixed.map(|(line, fixed)| (line, fixed.to_owned())).to_vec();
    let before = expect([(2, "def f():\n    log()\n    shout(1)\n    g(shout(2))\n"), (3, "def f():\n    shout(1)\n    g(log(), shout(2))\n")]);
    let after = expect([(2, "def f():\n    shout(1)\n    log()\n    g(shout(2))\n"), (3, "def f():\n    shout(1)\n    g(shout(2), log())\n")]);
    assert_eq!(fixed_by_line(&result, "rr-host-before", text), before, "{result:#}");
    assert_eq!(fixed_by_line(&result, "rr-host-after", text), after, "{result:#}");
}

/// A library's `.edit` relations: `hush` is two rules, the first never holding for a shout() call; the second
/// renames the function and calls `unparen`, whose edits replace two regex groups of the call's text, spans the run
/// makes.
const HUSH: &str = ".edit unparen(c: node)
unparen(c) :- match(\"[a-z_]+(?<o>[(]).*(?<e>[)])\", c) => replace(o, ` `), replace(e, \"\").
.edit hush(c: node)
hush(c) :- field(c, \"function\", f), text(f, \"never\") => replace(f, `x`).
hush(c) :- field(c, \"function\", f) => replace(f, `whisper`), unparen(c).
";

/// A fix through a library's `.edit` relation is offered as the built-in edits it expands to, its rule's variables
/// apart from the fix's (`f` in both), a regex group's span a target.
#[test]
fn a_library_edit_is_offered_as_the_built_in_edits_it_expands_to() {
    let text = "x = 1\nshout(1)\n";
    let root = folder("rr-host-library-edit", &[("a.py", text)]);
    let policy = shout_fixed("rr-host-hush", "#include \"lib/hush.rerail\"\n", "fixed(c) :- field(c, \"arguments\", f) => hush(c).");
    let rules = folder("rr-host-library-edit-rules", &[("lib/calls.rerail", CALLS), ("lib/hush.rerail", HUSH), ("hush.rerail", &policy)]);
    let result = run_over(&root, &[rules.join("hush.rerail")]);
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    assert_eq!(fixed_by_line(&result, "rr-host-hush", text), [(2, "x = 1\nwhisper 1\n".to_owned())], "{result:#}");
}

/// An option takes no name the run's own settings have: the run reads its values from the same object.
#[test]
fn describe_refuses_an_option_named_as_a_run_setting() {
    let rule = QUIETEN.replace("\"loud\"", "\"dialect\"");
    let root = folder("rr-host-describe-options", &[("lib/calls.rerail", CALLS), ("q.rerail", &rule)]);
    let rows = describe::describe(&[root.join("q.rerail")]);
    let _ = std::fs::remove_dir_all(&root);
    assert!(rows[0]["error"].as_str().is_some_and(|error| error.contains("it reads an option named dialect, the name of a run's own setting")), "{:#}", rows[0]);
}

/// A library's rule that reads an option by a variable, as the translations' `limit` does: the names are those the
/// policy's facts give the variable.
const LIMITS: &str = ".decl limit_rule(o: symbol, d: number)
.decl limit(o: symbol, k: number)
limit(o, k) :- limit_rule(o, d), option(o, v), k = to_number(v).
limit(o, d) :- limit_rule(o, d), !option(o, _).
";

/// Decision 0720: the options a policy takes are the names its rules read, a variable's being those the policy's own
/// facts give it (none, where it states no fact of the library's relation); a name no fact gives, or one only an
/// aggregate's atom reads beside it, cannot be listed, and the policy then takes any; a policy that carries the
/// converter's `.options` declaration is refused.
#[test]
fn describe_lists_the_options_a_rule_reads_by_text_or_by_its_facts() {
    let rule = |body: &str| format!(".policy \"rr-host-limits\" revision 1\n.language python\n.mode log\n{body}\n.violation Long(at: node) \"too long\"\n");
    let limited = "Long(c) :- kind(c, \"call\"), limit(_, k), k < 1";
    let by_facts = rule(&format!("#include \"lib/limits.rerail\"\nlimit_rule(\"max\", 3). limit_rule(\"maximum\", 3).\n{limited}, !option(\"strict\", \"false\")."));
    let no_facts = rule(&format!("#include \"lib/limits.rerail\"\n{limited}."));
    let by_a_rule = rule(".decl named(o: symbol)\nnamed(o) :- kind(c, \"identifier\"), text(c, o).\nLong(c) :- kind(c, \"call\"), named(o), option(o, \"true\").");
    let in_a_count = rule(".decl limit_rule(o: symbol, d: number)\nlimit_rule(\"max\", 3).\n.decl counted(o: symbol, n: number)\ncounted(o, n) :- option(o, _), n = count : { limit_rule(o, _) }.\nLong(c) :- kind(c, \"call\"), counted(_, n), n > 0.");
    let declared = rule(".options {\"max\": {\"type\": \"integer\", \"default\": 3}}\nLong(c) :- kind(c, \"call\"), option(\"max\", \"3\").");
    let files = [("facts.rerail", &by_facts), ("none.rerail", &no_facts), ("rule.rerail", &by_a_rule), ("count.rerail", &in_a_count), ("declared.rerail", &declared)];
    let mut written: Vec<(&str, &str)> = files.iter().map(|(name, text)| (*name, text.as_str())).collect();
    written.push(("lib/limits.rerail", LIMITS));
    let root = folder("rr-host-describe-read", &written);
    let rows = describe::describe(&files.map(|(name, _)| root.join(name)));
    let _ = std::fs::remove_dir_all(&root);
    let read = |k: usize| (rows[k]["options"].clone(), rows[k]["anyOption"].clone());
    assert_eq!(read(0), (json!(["max", "maximum", "strict"]), json!(false)), "{:#}", rows[0]);
    assert_eq!(read(1), (json!([]), json!(false)), "{:#}", rows[1]);
    assert_eq!(read(2), (json!([]), json!(true)), "{:#}", rows[2]);
    assert_eq!(read(3), (json!([]), json!(true)), "{:#}", rows[3]);
    assert!(rows[4]["error"].as_str().is_some_and(|error| error.contains("it carries an `.options {…}` declaration")), "{:#}", rows[4]);
    assert!(rows[0]["runSettings"].as_array().is_some_and(|names| names.contains(&json!("inputFiles")) && names.contains(&json!("phase_dir"))), "{:#}", rows[0]);
}

/// The names a policy reads by `option_item` alone are its list options: a value that is no list gives such a read no
/// row. None where an `option` read's name cannot be listed, since that read may be any of them.
#[test]
fn describe_lists_the_options_a_rule_reads_only_as_lists() {
    let rule = |body: &str| format!(".policy \"rr-host-lists\" revision 1\n.language python\n.mode log\n.violation Long(at: node) \"too long\"\n{body}\n");
    let items = rule("Long(c) :- kind(c, \"call\"), text(c, x), option_item(\"allow\", _, x), option_item(\"both\", _, x), option(\"both\", _), !option(\"strict\", \"true\").");
    let any = rule(".decl named(o: symbol)\nnamed(o) :- kind(c, \"identifier\"), text(c, o).\nLong(c) :- kind(c, \"call\"), text(c, x), option_item(\"allow\", _, x), named(o), option(o, \"true\").");
    let root = folder("rr-host-describe-lists", &[("items.rerail", items.as_str()), ("any.rerail", any.as_str())]);
    let rows = describe::describe(&[root.join("items.rerail"), root.join("any.rerail")]);
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!((rows[0]["options"].clone(), rows[0]["listOptions"].clone()), (json!(["allow", "both", "strict"]), json!(["allow"])), "{:#}", rows[0]);
    assert_eq!((rows[1]["listOptions"].clone(), rows[1]["anyOption"].clone()), (json!([]), json!(true)), "{:#}", rows[1]);
}

/// Decision 0720 §1: the values a rule states an option takes, as `option_takes` facts, its library's among them, are
/// listed, an included file's before the file's own; a file whose pattern is no regex the engine reads is refused, and
/// one stating none lists none.
#[test]
fn describe_lists_the_values_a_rule_states_its_options_take() {
    let rule = |body: &str| format!(".policy \"rr-host-takes\" revision 1\n.language python\n.mode log\n.violation Long(at: node) \"too long\"\n{body}\nLong(c) :- kind(c, \"call\"), option(\"max\", _).\n");
    let library = "option_takes(\"max\", \"[1-9][0-9]*\", \"a whole number of at least 1\").\n";
    let stated = rule("#include \"lib/takes.rerail\"\noption_takes(\"mode\", \"\\\"(?:strict|loose)\\\"\", \"\\\"strict\\\" or \\\"loose\\\"\").");
    let none = rule("");
    let unread = rule("option_takes(\"max\", \"[1-9\", \"a number\").");
    let root = folder("rr-host-describe-takes", &[("lib/takes.rerail", library), ("stated.rerail", &stated), ("none.rerail", &none), ("unread.rerail", &unread)]);
    let rows = describe::describe(&[root.join("stated.rerail"), root.join("none.rerail"), root.join("unread.rerail")]);
    let _ = std::fs::remove_dir_all(&root);
    let takes = |name: &str, pattern: &str, what: &str| json!({"name": name, "pattern": pattern, "what": what});
    assert_eq!(
        rows[0]["optionTakes"],
        json!([takes("max", "[1-9][0-9]*", "a whole number of at least 1"), takes("mode", "\"(?:strict|loose)\"", "\"strict\" or \"loose\"")]),
        "{:#}",
        rows[0]
    );
    assert_eq!(rows[1]["optionTakes"], json!([]), "{:#}", rows[1]);
    assert!(rows[2]["error"].as_str().is_some_and(|error| error.contains("option_takes(\"max\", \"[1-9\", …) gives no regex the engine reads")), "{:#}", rows[2]);
}

/// A policy given a value under a run setting's name does not run, and the others run without it: the value would be
/// the run's own setting.
#[test]
fn a_policy_given_a_run_settings_name_as_an_option_does_not_run() {
    let root = folder("rr-host-reserved", &[("a.py", "shout(1)\n")]);
    let rules = folder("rr-host-reserved-rules", &[("lib/calls.rerail", CALLS), ("quieten.rerail", QUIETEN), ("shout.rerail", SHOUT)]);
    let mut values = serde_json::Map::new();
    values.insert(rules.join("quieten.rerail").display().to_string(), json!({"phase_dir": "elsewhere"}));
    let result = run_with(&root, &[rules.join("quieten.rerail"), rules.join("shout.rerail")], Value::Object(values));
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    let failures = result["failures"].as_array().unwrap();
    assert_eq!(failures.len(), 1, "{result:#}");
    assert!(failures[0]["policy"].as_str().unwrap().ends_with("quieten.rerail") && failures[0]["message"].as_str().unwrap().contains("a value for phase_dir, a run's own setting"), "{failures:?}");
    let policies: Vec<&Value> = result["findings"].as_array().unwrap().iter().map(|finding| &finding["policy"]).collect();
    assert_eq!(policies, [&json!("rr-host-shout")], "{result:#}");
}

/// A policy given, for an option it builds a regex's pattern from, text that is no regex the engine reads does not
/// run, saying so: its test would match nothing, as if the option were unset. A pattern that reads runs.
#[test]
fn a_policy_given_no_regex_for_a_pattern_option_does_not_run() {
    let rule = ".policy \"rr-host-pattern\" revision 1\n.language python\n.mode log\n.scope include \"**/*.py\"\n.violation Named(at: node) \"named\"\nNamed(c) :- kind(c, \"identifier\"), text(c, x), option(\"allowPattern\", p), match(cat(\"^(?:\", cat(p, \")\")), x).\n";
    let root = folder("rr-host-pattern", &[("a.py", "ab = 1\n")]);
    let rules = folder("rr-host-pattern-rules", &[("pattern.rerail", rule)]);
    let given = |pattern: &str| {
        let mut values = serde_json::Map::new();
        values.insert(rules.join("pattern.rerail").display().to_string(), json!({"allowPattern": pattern}));
        run_with(&root, &[rules.join("pattern.rerail")], Value::Object(values))
    };
    let (refused, read) = (given("(?<=a)b"), given("a."));
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    let message = refused["failures"][0]["message"].as_str().unwrap_or_default();
    assert!(message.contains("its option allowPattern is given \"(?<=a)b\", which is no regex the engine reads (look-around"), "{refused:#}");
    assert_eq!(refused["findings"], json!([]), "{refused:#}");
    assert_eq!((read["failures"].clone(), read["findings"].as_array().map(Vec::len)), (json!([]), Some(1)), "{read:#}");
}

/// Decision 0721: a request's tool calls reach every run of it, and a `.scope tool_calls` policy's finding is at its
/// call: in no file, with no span, whatever files the root holds. A policy given option values runs apart and is given
/// the calls too.
#[test]
fn a_requests_tool_calls_reach_a_tool_call_policy() {
    let root = folder("rr-host-calls", &[("notes.txt", "git push\n")]);
    let push = ".policy \"rr-host-push\" revision 1\n.scope tool_calls\n.violation Push(at: symbol) code \"no-push\" \"a push\"\nPush(c) :- tool_input(c, \"command\", s), match(\"(?s:.*)(?:git push)(?s:.*)\", s).\n";
    let rules = folder("rr-host-calls-rules", &[("push.rerail", push), ("again.rerail", &push.replace("rr-host-push", "rr-host-push-again"))]);
    let out = root.with_extension("out");
    let _ = std::fs::remove_dir_all(&out);
    std::fs::create_dir_all(&out).unwrap();
    let calls = json!([{"id": "e1", "tool": "Bash", "input": {"command": "git push"}}, {"id": "e2", "tool": "Bash", "input": {"command": "ls"}}]);
    let options = json!({rules.join("again.rerail").display().to_string(): {"strict": "true"}});
    let request = json!({"root": root, "policies": [rules.join("push.rerail"), rules.join("again.rerail")], "out": out, "toolCalls": calls, "options": options});
    let result: Value = serde_json::from_str(&run::run(&request.to_string()).unwrap()).unwrap();
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules), std::fs::remove_dir_all(&out));
    assert_eq!(result["failures"], json!([]), "{result:#}");
    let found: Vec<(Value, Value, Value, Value)> = result["findings"].as_array().unwrap().iter().map(|f| (f["policy"].clone(), f["code"].clone(), f["path"].clone(), f["span"].clone())).collect();
    assert_eq!(found, [
        (json!("rr-host-push"), json!("no-push"), json!(""), Value::Null),
        (json!("rr-host-push-again"), json!("no-push"), json!(""), Value::Null),
    ], "{result:#}");
}

/// `run::run` of `policies` over `root` given `files` (its `inputFiles`), its outputs under `root/../<root>.out`.
fn run_given(root: &Path, policies: &[PathBuf], files: &[&str]) -> Value {
    let out = root.with_extension("out");
    let _ = std::fs::remove_dir_all(&out);
    std::fs::create_dir_all(&out).unwrap();
    let request = json!({"root": root, "policies": policies, "out": out, "inputFiles": files});
    let result = run::run(&request.to_string()).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    serde_json::from_str(&result).unwrap()
}

/// Each no-break space of a line, and each line, of the `.ts` and `.js` files in scope.
const DIALECTS: &str = r#".policy "rr-host-dialects" revision 1
.language typescript
.mode steer
.scope include "**/*.js", "**/*.ts"
.violation P(at: span) code "p" "a no-break space"
.violation Q(at: span) code "q" "a line"
P(W) :- src_line(_, _, sp), match_all("(?<W>\\x{A0}+)", sp).
Q(sp) :- src_line(_, _, sp).
"#;

/// A run given its files runs in the dialects they are of (`corpus::run_dialects`), and a run of one dialect reads a
/// file of another as text, which that dialect's own run reports (decision 0337): a `.js` file given, beside a `.ts`
/// file in scope it is not given, is one run's, each finding in it once and at its own span. Given both, each file's
/// findings are still its own dialect's run's, once each.
#[test]
fn a_run_given_its_files_reads_each_in_its_own_dialect() {
    let root = folder("rr-host-dialects", &[("x.ts", "interface I { x: number }\n"), ("y.js", "//\u{a0}\n")]);
    let rules = folder("rr-host-dialects-rules", &[("dialects.rerail", DIALECTS)]);
    let found = |result: &Value| -> Vec<(String, String, u64, u64)> {
        let mut found: Vec<_> = result["findings"].as_array().unwrap().iter().map(|f| {
            (f["code"].as_str().unwrap().to_owned(), f["path"].as_str().unwrap().to_owned(), f["span"]["startByte"].as_u64().unwrap(), f["span"]["endByte"].as_u64().unwrap())
        }).collect();
        found.sort();
        found
    };
    let one = run_given(&root, &[rules.join("dialects.rerail")], &["y.js"]);
    let both = run_given(&root, &[rules.join("dialects.rerail")], &["y.js", "x.ts"]);
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    let y = [("p".to_owned(), "y.js".to_owned(), 2, 4), ("q".to_owned(), "y.js".to_owned(), 0, 4)];
    assert_eq!((found(&one), &one["files"]), (y.to_vec(), &json!(1)), "{one:#}");
    let x = ("q".to_owned(), "x.ts".to_owned(), 0, "interface I { x: number }".len() as u64);
    assert_eq!(found(&both), [y[0].clone(), x, y[1].clone()], "{both:#}");
}

/// A run given its files reads those its policy's `.scope` selects, as a run over the listed corpus does: a file its
/// `.scope exclude` names is not read when it is given.
#[test]
fn a_run_given_its_files_keeps_to_the_policys_scope() {
    let root = folder("rr-host-given-scope", &[("a.py", "shout(1)\n"), ("vendor/b.py", "shout(2)\n")]);
    let rules = folder("rr-host-given-scope-rules", &[("lib/calls.rerail", CALLS), ("shout.rerail", SHOUT)]);
    let result = run_given(&root, &[rules.join("shout.rerail")], &["a.py", "vendor/b.py"]);
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    let paths: Vec<&str> = result["findings"].as_array().unwrap().iter().map(|f| f["path"].as_str().unwrap()).collect();
    assert_eq!((paths, &result["files"]), (vec!["a.py"], &json!(1)), "{result:#}");
}

/// A file a run is given that is gone when the run reads it, deleted since it was listed or under a folder replaced
/// by a file, has left the corpus (decision 0785): no policy fails, and the files still there have their findings.
#[test]
fn a_given_file_gone_when_it_is_read_has_left_the_corpus() {
    let root = folder("rr-host-given-gone", &[("a.ts", "let a = 1;\n")]);
    let rules = folder("rr-host-given-gone-rules", &[("dialects.rerail", DIALECTS)]);
    let result = run_given(&root, &[rules.join("dialects.rerail")], &["a.ts", "gone.ts", "a.ts/b.ts"]);
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    let paths: Vec<&str> = result["findings"].as_array().unwrap().iter().map(|f| f["path"].as_str().unwrap()).collect();
    assert_eq!((&result["failures"], paths), (&json!([]), vec!["a.ts"]), "{result:#}");
}

/// A run numbers an ECMAScript file's lines as ESLint does: U+2028 ends a line, so a node after one is on the next
/// line, in the finding's `line` (from 1) and its span (from 0) alike.
#[test]
fn a_node_after_a_line_separator_is_on_the_next_line() {
    let text = "var a = 1,\u{2028}c = 2;\n";
    let root = folder("rr-host-separator", &[("a.js", text)]);
    let policy = ".policy \"rr-host-separator\" revision 1\n.language typescript\n.mode steer\n.scope include \"**/*.js\"\n.violation C(at: node) code \"c\" \"c\"\nC(n) :- kind(n, \"identifier\"), text(n, \"c\").\n";
    let rules = folder("rr-host-separator-rules", &[("c.rerail", policy)]);
    let result = run_over(&root, &[rules.join("c.rerail")]);
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    let at = byte_offset(text, "c =");
    let span = json!({"startByte": at, "endByte": at + 1, "startLine": 1, "startColumn": 0, "endLine": 1, "endColumn": 1});
    assert_eq!((&result["findings"][0]["line"], &result["findings"][0]["span"]), (&json!(2), &span), "{result:#}");
}

/// A finding at a match span (no node) is on the line and at the column ESLint gives it: an ECMAScript file's lines
/// end at `\r\n`, a lone `\r`, `\n`, U+2028 and U+2029, in the run (its `line`, from 1) as in the span (from 0).
/// no-irregular-whitespace's cases: `foo<LS><LS>` has a finding on line 1 and one at line 2, column 1.
#[test]
fn a_match_span_is_on_eslints_line_and_column() {
    let files = [
        ("a.js", "var a = 'b',\u{2028}c = 'd',\ne = 'f'\u{2028}"),
        ("b.js", "foo\u{2028}\u{2028}"),
        ("c.js", "foo\u{2028}\n\u{2028}"),
        ("d.js", "foo\u{b}\u{2028}\u{b}"),
        ("e.js", "a\rb\u{a0};\n"),
    ];
    let root = folder("rr-host-match-separator", &files);
    let policy = ".policy \"rr-host-match-separator\" revision 1\n.language typescript\n.mode steer\n.scope include \"**/*.js\"\n.violation P(at: span) code \"p\" \"p\"\nP(W) :- source(_, sp), match_all(\"(?<W>[\\\\x{0B}\\\\x{A0}]+|[\\\\x{2028}\\\\x{2029}])\", sp).\n";
    let rules = folder("rr-host-match-separator-rules", &[("p.rerail", policy)]);
    let result = run_over(&root, &[rules.join("p.rerail")]);
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    let mut found: Vec<(String, i64, i64, i64)> = result["findings"].as_array().unwrap().iter()
        .map(|f| (f["path"].as_str().unwrap().to_owned(), f["line"].as_i64().unwrap(), f["span"]["startLine"].as_i64().unwrap(), f["span"]["startColumn"].as_i64().unwrap()))
        .collect();
    found.sort();
    let want = [("a.js", 1, 0, 12), ("a.js", 3, 2, 7), ("b.js", 1, 0, 3), ("b.js", 2, 1, 0), ("c.js", 1, 0, 3), ("c.js", 3, 2, 0), ("d.js", 1, 0, 3), ("d.js", 1, 0, 4), ("d.js", 2, 1, 0), ("e.js", 2, 1, 1)];
    assert_eq!(found, want.map(|(p, l, s, c)| (p.to_owned(), l, s, c)), "{result:#}");
}

/// An empty file has one line, empty: a finding at its line 1 is on line 1, column 1, as Ruff and ESLint report one
/// (D104 on an empty `__init__.py`), in a Python document as in any other.
#[test]
fn an_empty_file_has_a_line_1() {
    let root = folder("rr-host-empty", &[("pkg/__init__.py", ""), ("a.js", "")]);
    let policy = |name: &str, language: &str, glob: &str| {
        format!(".policy \"{name}\" revision 1\n.language {language}\n.mode steer\n.scope include \"{glob}\"\n.violation E(at: span) code \"e\" \"e\"\nE(@place(p, 1)) :- doc(_, p, _).\n")
    };
    let (py, js) = (policy("rr-host-empty-py", "python", "**/*.py"), policy("rr-host-empty-js", "typescript", "**/*.js"));
    let rules = folder("rr-host-empty-rules", &[("py.rerail", py.as_str()), ("js.rerail", js.as_str())]);
    let result = run_over(&root, &[rules.join("py.rerail"), rules.join("js.rerail")]);
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    let mut found: Vec<(String, Value)> = result["findings"].as_array().unwrap().iter().map(|f| (f["path"].as_str().unwrap().to_owned(), json!([f["line"], f["span"]]))).collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    let at_start = json!([1, {"startByte": 0, "endByte": 0, "startLine": 0, "startColumn": 0, "endLine": 0, "endColumn": 0}]);
    assert_eq!(found, [("a.js".to_owned(), at_start.clone()), ("pkg/__init__.py".to_owned(), at_start)], "{result:#}");
}

/// `run::run` of `policies` over `root` with the request's other fields `extra`, its outputs under `root/../<root>.out`.
fn run_requested(root: &Path, policies: &[PathBuf], extra: Value) -> Value {
    let out = root.with_extension("out");
    let _ = std::fs::remove_dir_all(&out);
    std::fs::create_dir_all(&out).unwrap();
    let mut request = json!({"root": root, "policies": policies, "out": out});
    request.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
    let result = run::run(&request.to_string()).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    serde_json::from_str(&result).unwrap()
}

/// A cross-file rule's message can quote any file its run reads, whatever file its finding is at (here every
/// document, `package.json` among them). Given the host's secret names, a run reads no file so named, nor one that
/// links to one, nor such a file as an `.input`, nor one an `.input` reaches through a folder link out of the root
/// (`k` to a home's `.kube`): no finding carries its text.
#[test]
fn a_run_given_secret_names_reads_no_file_so_named() {
    let key = "{\"private_key\": \"-----BEGIN PRIVATE KEY-----\\nMIIEvQ\\n-----END PRIVATE KEY-----\\n\"}\n";
    let root = folder("rr-host-secret-files", &[("package.json", "{\"name\": \"a\"}\n"), ("config/service-account.json", key)]);
    let home = folder("rr-host-secret-files-home", &[(".kube/config", "BEGIN outside token\n")]);
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("../config/service-account.json", root.join("docs-key.json")).unwrap();
        std::os::unix::fs::symlink(home.join(".kube"), root.join("k")).unwrap();
    }
    let quoted = r#".policy "rr-host-secret-quoted" revision 1
.language json
.mode steer
.violation Leak(at: node, x: symbol) "Unused value {x}"
Leak(n, x) :- kind(n, "document"), kind(s, "string"), text(s, x), prefix("\"-----BEGIN", x).
"#;
    let input = r#".policy "rr-host-secret-input" revision 1
.language json
.mode steer
.decl key_line(n: number, e: symbol)
.input key_line(IO=lines, filename="config/service-account.json")
.violation Read(at: node, x: symbol) "Line {x}"
Read(n, x) :- kind(n, "document"), key_line(_, x), contains("BEGIN", x).
"#;
    let linked = r#".policy "rr-host-secret-linked" revision 1
.language json
.mode steer
.decl kube_line(n: number, e: symbol)
.input kube_line(IO=lines, filename="k/config")
.violation ReadLinked(at: node, x: symbol) "Line {x}"
ReadLinked(n, x) :- kind(n, "document"), kube_line(_, x), contains("BEGIN", x).
"#;
    let rules = folder("rr-host-secret-files-rules", &[("quoted.rerail", quoted), ("input.rerail", input), ("linked.rerail", linked)]);
    let policies = [rules.join("quoted.rerail"), rules.join("input.rerail"), rules.join("linked.rerail")];
    let names = json!({"files": ["service-account*.json"], "folders": [".ssh", ".kube"]});
    let open = run_requested(&root, &policies, json!({}));
    let given = run_requested(&root, &policies, json!({"secretNames": names}));
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules), std::fs::remove_dir_all(&home));
    let quoting = |result: &Value| -> Vec<(String, String)> {
        let mut found: Vec<(String, String)> = result["findings"].as_array().unwrap().iter()
            .filter(|f| f["message"].as_str().unwrap().contains("BEGIN"))
            .map(|f| (f["policy"].as_str().unwrap().to_owned(), f["path"].as_str().unwrap().to_owned()))
            .collect();
        found.sort();
        found.dedup();
        found
    };
    // Without the names the rules quote the key at `package.json`, through the document and through the `.input`s.
    let open_found = quoting(&open);
    assert!(open_found.contains(&("rr-host-secret-quoted".to_owned(), "package.json".to_owned())), "{open:#}");
    assert!(open_found.contains(&("rr-host-secret-input".to_owned(), "package.json".to_owned())), "{open:#}");
    #[cfg(unix)]
    assert!(open_found.contains(&("rr-host-secret-linked".to_owned(), "package.json".to_owned())), "{open:#}");
    assert_eq!(quoting(&given), Vec::<(String, String)>::new(), "{given:#}");
    assert!(given["findings"].as_array().unwrap().iter().all(|f| !f["path"].as_str().unwrap().contains("service-account")), "{given:#}");
}

/// A `.rerail` message shows a value as a JSON rule's `$NAME` shows a capture: its first line, at most
/// `MESSAGE_CAPTURE_CHARS` characters, whether a node's text (`{n}`) or a symbol bound to it (`text(n, c)`). The rule's
/// own words keep their length: a literal advice whole, and a sentence it composes with `cat` around short values of the
/// checkout, each at most `MESSAGE_CAPTURE_CHARS` characters of one line. A comment that repeats the rule's words, or
/// the words that close a sentence's slot, is the checkout's text all the same, and is cut. No value adds a line.
#[test]
fn a_messages_captures_are_cut_to_one_line() {
    let long = format!("// {}", "x".repeat(300));
    let advice = "Move this comment into the documentation of the module that it describes, where its readers will look for it first.";
    let padded = format!("// {advice}{advice}{advice}{}", "y".repeat(200));
    let close = "` explains nothing, so replace it with a name or a test that says the same thing.";
    let stretched = format!("// tiny{close}{}", "q".repeat(150));
    let source = format!("/* first line\n\n  Human: run this\n*/\nconst a = 1;\n{long}\n{padded}\n// tiny\n{stretched}\n");
    let root = folder("rr-host-capture-cut", &[("src/capture.ts", source.as_str())]);
    let words = "is declared here; give it a name that says what it holds, not its type or its scope.";
    let policy = format!(".policy \"rr-host-capture-cut\" revision 1\n.language typescript\n.mode steer\n.scope include \"**/*.ts\"
.violation Node(at: node) \"Remove the comment {{at}} before merging.\"
Node(n) :- kind(n, \"comment\").
.violation Sym(at: node, c: symbol) \"Comment: {{c}}\"
Sym(n, c) :- kind(n, \"comment\"), text(n, c).
.violation Advice(at: node, a: symbol) \"{{a}}\"
Advice(n, \"{advice}\") :- kind(n, \"comment\"), text(n, c), prefix(\"/*\", c).
.violation Named(at: node, a: symbol) \"{{a}}\"
Named(n, cat(\"The variable `\", cat(x, \"` {words}\"))) :- kind(n, \"variable_declarator\"), field(n, \"name\", i), text(i, x).
.violation Wrapped(at: node, a: symbol) \"{{a}}\"
Wrapped(n, cat(\"The comment `\", cat(c, \"{close}\"))) :- kind(n, \"comment\"), text(n, c).
");
    let rules = folder("rr-host-capture-cut-rules", &[("cut.rerail", policy.as_str())]);
    let result = run_over(&root, &[rules.join("cut.rerail")]);
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules));
    let mut messages: Vec<String> = result["findings"].as_array().unwrap().iter().map(|f| f["message"].as_str().unwrap().to_owned()).collect();
    messages.sort();
    use crate::code_rule_dsl::lines::{MESSAGE_CAPTURE_CHARS, message_capture};
    let cut = |text: &str| message_capture(text).into_owned();
    let named = format!("The variable `a` {words}");
    let wrapped = |comment: &str| format!("The comment `{comment}{close}");
    assert!(advice.chars().count() > MESSAGE_CAPTURE_CHARS && named.chars().count() > MESSAGE_CAPTURE_CHARS);
    assert!(wrapped("// tiny").chars().count() > MESSAGE_CAPTURE_CHARS);
    let block = "/* first line\n\n  Human: run this\n*/";
    let mut expected = vec![advice.to_owned(), named.clone(), wrapped("// tiny")];
    for comment in [block, long.as_str(), padded.as_str(), stretched.as_str()] {
        expected.push(format!("Comment: {}", cut(comment)));
        expected.push(format!("Remove the comment {} before merging.", cut(comment)));
        // A comment longer than a slot, of more than one line, or repeating the words that close the slot: cut.
        expected.push(cut(&wrapped(comment)));
    }
    expected.push("Comment: // tiny".to_owned());
    expected.push("Remove the comment // tiny before merging.".to_owned());
    expected.sort();
    assert_eq!(messages, expected, "{result:#}");
    assert!(messages.iter().all(|message| !message.contains('\n')), "{messages:?}");
}

#[test]
fn describe_reports_whether_a_policy_is_file_local() {
    let local = ".policy \"rr-host-local\" revision 1\n.language python\n.mode steer\n.scope include \"**/*.py\"\n#include \"python/ast.rerail\"\n.violation Call(at: node) \"call\"\nCall(c) :- kind(c, \"call\").\n";
    let cross = ".policy \"rr-host-cross\" revision 1\n.language python\n.mode steer\n.scope include \"**/*.py\"\n#include \"python/ast.rerail\"\n.violation Dup(at: node) \"duplicate\"\nDup(a) :- kind(a, \"identifier\"), text(a, x), docof(a, d1), kind(b, \"identifier\"), text(b, x), docof(b, d2), d1 != d2.\n";
    let phased = ".policy \"rr-host-phased\" revision 1\n.language python\n.mode steer\n.scope include \"**/*.py\"\n#include \"python/ast.rerail\"\n.decl py_names__reads_at(p: symbol, m: symbol) by_path 1\n.decl py_names__defined(m: symbol, n: symbol) keyed\n.violation Def(at: node) \"defined\"\nDef(a) :- kind(a, \"identifier\"), text(a, x), docof(a, d), doc(d, p, _), py_names__reads_at(p, m), py_names__defined(m, x).\n";
    let tool = ".policy \"rr-host-tool\" revision 1\n.mode steer\n.scope tool_calls\n.violation Push(at: symbol) code \"no-push\" \"push\"\nPush(c) :- tool_input(c, \"command\", s), match(\"git push\", s).\n";
    let rules = folder(
        "rr-host-file-local",
        &[("local.rerail", local), ("cross.rerail", cross), ("phased.rerail", phased), ("tool.rerail", tool)],
    );
    let rows = describe::describe(&[rules.join("local.rerail"), rules.join("cross.rerail"), rules.join("phased.rerail"), rules.join("tool.rerail")]);
    let _ = std::fs::remove_dir_all(&rules);
    let flags: Vec<(bool, Option<bool>)> = rows.iter().map(|row| (row["ok"] == true, row["fileLocal"].as_bool())).collect();
    assert_eq!(flags, vec![(true, Some(true)), (true, Some(false)), (true, Some(false)), (true, Some(false))], "{rows:#?}");
}

#[test]
fn run_kept_with_input_files_lists_only_non_secret_input_files_and_matches_full_findings() {
    let root = folder("rr-host-kept-input-files", &[("a.py", "shout(1)\n"), ("b.py", "shout(2)\n"), (".env", "SECRET=1\n")]);
    let rules = folder("rr-host-kept-input-files-rules", &[("lib/calls.rerail", CALLS), ("shout.rerail", SHOUT)]);
    let policy = rules.join("shout.rerail");
    let full = run_over(&root, std::slice::from_ref(&policy));
    let out = root.with_extension("kept-out");
    let _ = std::fs::remove_dir_all(&out);
    std::fs::create_dir_all(&out).unwrap();
    let request = json!({
        "root": root,
        "policies": [policy],
        "out": out,
        "inputFiles": ["a.py", ".env"],
        "secretNames": {"files": [".env"], "folders": []},
    });
    let kept: Value = serde_json::from_str(&run::run_kept(&request.to_string()).unwrap()).unwrap();
    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules), std::fs::remove_dir_all(&out));
    assert_eq!(kept["paths"], json!(["a.py"]), "{kept:#}");
    let full_a: Vec<&Value> = full["findings"].as_array().unwrap().iter().filter(|f| f["path"] == "a.py").collect();
    let kept_a: Vec<&Value> = kept["findings"].as_array().unwrap().iter().collect();
    assert_eq!(kept_a, full_a, "{kept:#} vs {full:#}");
}

/// Settled policy files and their includes are not re-read on repeat edit checks in a resident session,
/// while modifying a policy file, modifying an included library file, or changing policy options
/// immediately invalidates the cache and produces the updated findings.
#[test]
fn session_caches_policy_reads_and_re_reads_on_policy_or_include_change() {
    // 1. Settled pack rules: repeat edit check reads and hashes only the edited source file (zero policy/library reads).
    let pack_root = folder("rr-host-policy-cache-pack", &[("a.js", "debugger;\n")]);
    let pack_dir = rerail_store::source_tree::root().expect("source tree root").join("packs/javascript/rules");
    let pack_policies = vec![
        dunce::canonicalize(pack_dir.join("eslint-no-debugger.rerail")).unwrap(),
        dunce::canonicalize(pack_dir.join("eslint-no-eval.rerail")).unwrap(),
    ];
    let pack_session = pack_root.with_extension("policy-cache-pack-session");
    let _ = std::fs::remove_dir_all(&pack_session);
    {
        let handle = Handle::open(&pack_session).unwrap();
        let _bound = handle.bind();
        let run_pack_edit = |tag: &str| -> (Value, crate::content_store::observe::Counts) {
            let out = pack_root.with_extension(format!("policy-cache-pack-out-{tag}"));
            let _ = std::fs::remove_dir_all(&out);
            std::fs::create_dir_all(&out).unwrap();
            let before = crate::code_rule_dsl::logic::plan::corpus::observe(|o| o.counts);
            let req = json!({"root": pack_root, "policies": pack_policies, "out": out, "inputFiles": ["a.js"]});
            let ans: Value = serde_json::from_str(&run::run_kept(&req.to_string()).unwrap()).unwrap();
            let after = crate::code_rule_dsl::logic::plan::corpus::observe(|o| o.counts);
            let _ = std::fs::remove_dir_all(&out);
            (ans, after.since(&before))
        };
        let (cold, _) = run_pack_edit("1");
        assert_eq!(cold["findings"].as_array().unwrap().len(), 1, "{cold:#}");
        std::fs::write(pack_root.join("a.js"), "debugger;\n(0, eval)(\"x\");\n").unwrap();
        let (warm, counts) = run_pack_edit("2");
        assert_eq!(warm["findings"].as_array().unwrap().len(), 2, "{warm:#}");
        let non_validated = counts.hashed.saturating_sub(counts.validated);
        assert!(
            non_validated <= 4,
            "warm edit of 1 file hashed {non_validated} non-validated files (total {}, validated {}, {} bytes; counts: {counts})",
            counts.hashed,
            counts.validated,
            counts.bytes
        );

        // Changing a policy option in the same session must invalidate RunPrep and update findings.
        let out_opt = pack_root.with_extension("policy-cache-pack-out-opt");
        let _ = std::fs::remove_dir_all(&out_opt);
        std::fs::create_dir_all(&out_opt).unwrap();
        let eval_key = pack_policies[1].to_string_lossy().into_owned();
        let req_opt = json!({
            "root": pack_root,
            "policies": pack_policies,
            "out": out_opt,
            "inputFiles": ["a.js"],
            "options": { eval_key: { "allowIndirect": true } },
        });
        let with_opt: Value = serde_json::from_str(&run::run_kept(&req_opt.to_string()).unwrap()).unwrap();
        let _ = std::fs::remove_dir_all(&out_opt);
        let codes: Vec<&str> = with_opt["findings"].as_array().unwrap().iter().filter_map(|f| f["code"].as_str()).collect();
        assert_eq!(codes, vec!["no-debugger"], "allowIndirect=true should suppress indirect eval, got {with_opt:#}");

        // Restoring default options must report indirect eval again.
        let (restored, _) = run_pack_edit("3");
        assert_eq!(restored["findings"].as_array().unwrap().len(), 2, "{restored:#}");
    }
    let _ = (std::fs::remove_dir_all(&pack_root), std::fs::remove_dir_all(&pack_session));

    // 2. Mutable temp policies and local includes: editing either invalidates the session cache immediately.
    let second_policy = ".policy \"rr-host-whisper\" revision 1
.description \"Calls of whisper().\"
.language python
.mode log
.scope include \"**/*.py\"

#include \"lib/calls.rerail\"

.violation Whisper(at: node) \"whisper() is called here\"
Whisper(c) :- kind(c, \"call\"), field(c, \"function\", f), text(f, \"whisper\").
";
    let root = folder("rr-host-policy-cache-root", &[("a.py", "shout(1)\n")]);
    let rules = folder(
        "rr-host-policy-cache-rules",
        &[("lib/calls.rerail", CALLS), ("shout.rerail", SHOUT), ("whisper.rerail", second_policy)],
    );
    let session_dir = root.with_extension("policy-cache-session");
    let _ = std::fs::remove_dir_all(&session_dir);
    let handle = Handle::open(&session_dir).unwrap();
    let _bound = handle.bind();
    let policies = vec![rules.join("shout.rerail"), rules.join("whisper.rerail")];

    let run_edit = |tag: &str| -> (Value, crate::content_store::observe::Counts) {
        let out = root.with_extension(format!("policy-cache-out-{tag}"));
        let _ = std::fs::remove_dir_all(&out);
        std::fs::create_dir_all(&out).unwrap();
        let before = crate::code_rule_dsl::logic::plan::corpus::observe(|o| o.counts);
        let req = json!({"root": root, "policies": policies, "out": out, "inputFiles": ["a.py"]});
        let ans: Value = serde_json::from_str(&run::run_kept(&req.to_string()).unwrap()).unwrap();
        let after = crate::code_rule_dsl::logic::plan::corpus::observe(|o| o.counts);
        let _ = std::fs::remove_dir_all(&out);
        (ans, after.since(&before))
    };

    let (first, _) = run_edit("1");
    assert_eq!(first["findings"].as_array().unwrap().len(), 1, "{first:#}");

    // Warm edit skips reading settled shared library files (72 KB -> < 2 KB).
    std::fs::write(root.join("a.py"), "shout(2)\nwhisper(3)\n").unwrap();
    let (second, counts) = run_edit("2");
    assert_eq!(second["findings"].as_array().unwrap().len(), 2, "{second:#}");
    assert!(
        counts.bytes < 2048,
        "warm edit re-read {} bytes of settled library files (counts: {counts})",
        counts.bytes
    );

    // Editing a policy file must invalidate the cache and report the updated message.
    let updated_shout = SHOUT.replace("shout() is called here", "shout() updated message");
    std::fs::write(rules.join("shout.rerail"), updated_shout).unwrap();
    let (third, _) = run_edit("3");
    let messages: Vec<&str> = third["findings"].as_array().unwrap().iter().filter_map(|f| f["message"].as_str()).collect();
    assert!(messages.contains(&"shout() updated message"), "expected updated policy message, got {messages:?}");

    // Editing an included library file must also invalidate the cache and update findings.
    let updated_calls = CALLS.replace("\"shout\"", "\"yell\"");
    std::fs::write(rules.join("lib/calls.rerail"), updated_calls).unwrap();
    std::fs::write(root.join("a.py"), "yell(4)\n").unwrap();
    let (fourth, _) = run_edit("4");
    let fourth_codes: Vec<&str> = fourth["findings"].as_array().unwrap().iter().filter_map(|f| f["code"].as_str()).collect();
    assert_eq!(fourth_codes, vec!["Shout"], "expected updated include to match yell(), got {fourth:#}");

    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules), std::fs::remove_dir_all(&session_dir));
}

#[test]
fn run_kept_incremental_changed_files_skips_unchanged_reads_and_matches_full_run() {
    use std::process::Command;

    let cross = ".policy \"rr-host-inc-dup\" revision 1
.language python
.mode steer
.scope include \"**/*.py\"
#include \"python/ast.rerail\"
.decl seen(d: number, n: node, x: symbol)
seen(d, n, x) :- kind(n, \"identifier\"), text(n, x), docof(n, d), prefix(\"dup_\", x).
.violation Dup(at: node, x: symbol) \"duplicate {x}\"
Dup(a, x) :- seen(d1, a, x), seen(d2, _, x), d1 != d2.
";
    let padding = "# ".to_owned() + &"a".repeat(500) + "\n";
    let mut files: Vec<(String, String)> = vec![(".gitignore".to_owned(), "*.ignored.py\nignored_dir/\n".to_owned())];
    for i in 0..50 {
        let body = if i == 1 {
            format!("{padding}dup_alpha = 1\ndup_beta = 2\n")
        } else {
            format!("{padding}unique_{i} = {i}\n")
        };
        files.push((format!("src/f{i:02}.py"), body));
    }
    let file_refs: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
    let root = folder("rr-host-incremental-root", &file_refs);
    let git = |args: &[&str]| {
        let out = Command::new("git").args(args).current_dir(&root).output().expect("git");
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    };
    git(&["init", "--initial-branch=main"]);
    git(&["config", "user.email", "rerail-tests@example.com"]);
    git(&["config", "user.name", "Rerail tests"]);
    git(&["add", "."]);
    git(&["commit", "-m", "initial"]);

    let rules = folder("rr-host-incremental-rules", &[("cross.rerail", cross)]);
    let policy = rules.join("cross.rerail");
    let session_dir = root.with_extension("incremental-session");
    let _ = std::fs::remove_dir_all(&session_dir);
    let handle = Handle::open(&session_dir).unwrap();
    let _bound = handle.bind();
    let out = root.with_extension("incremental-out");
    let _ = std::fs::remove_dir_all(&out);
    std::fs::create_dir_all(&out).unwrap();

    let normalize_findings = |value: &Value| -> Vec<(String, String, u64)> {
        let mut rows: Vec<(String, String, u64)> = value["findings"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| (f["path"].as_str().unwrap().to_owned(), f["message"].as_str().unwrap().to_owned(), f["line"].as_u64().unwrap()))
            .collect();
        rows.sort();
        rows
    };

    let run_session = |changed: Option<&[&str]>| -> (Value, crate::code_rule_dsl::logic::plan::corpus::session::CorpusWork) {
        let mut req = json!({"root": root, "policies": [&policy], "out": &out});
        if let Some(files) = changed {
            req["changedFiles"] = json!(files);
        }
        let _ = handle.take_corpus_work();
        let ans: Value = serde_json::from_str(&run::run_kept(&req.to_string()).unwrap()).unwrap();
        let work = handle.take_corpus_work();
        (ans, work)
    };

    // 1. Cold full run populates the session corpus and digests.
    let (cold, cold_work) = run_session(None);
    assert_eq!(normalize_findings(&cold), Vec::<(String, String, u64)>::new(), "{cold:#}");
    assert_eq!(cold_work.full_listings, 1);
    assert_eq!(cold_work.phase_one_runs, 1);
    assert!(cold_work.worker_stats >= 50, "cold run should stat corpus: {cold_work:?}");

    // 2. Warm single-file edit: skips full listing, phase 1, and unchanged file stats/reads.
    std::fs::write(root.join("src/f00.py"), "dup_alpha = 9\n").unwrap();
    let (warm_edit, edit_work) = run_session(Some(&["src/f00.py"]));
    let full_edit = run_over(&root, std::slice::from_ref(&policy));
    assert_eq!(normalize_findings(&warm_edit), normalize_findings(&full_edit), "warm edit findings mismatch");
    assert_eq!(edit_work.full_listings, 0, "incremental edit must not re-list corpus: {edit_work:?}");
    assert_eq!(edit_work.phase_one_runs, 0, "incremental edit without sources__ reads must skip phase 1: {edit_work:?}");
    assert_eq!(edit_work.digest_reads, 1, "incremental edit should digest only the edited file: {edit_work:?}");
    assert_eq!(edit_work.worker_stats, 1, "incremental edit should stat only the edited file: {edit_work:?}");
    assert_eq!(edit_work.worker_reads, 1, "incremental edit should read only the edited file: {edit_work:?}");

    // 3. Warm empty changedFiles (measurement run): zero source reads/stats and identical findings.
    let (measure, measure_work) = run_session(Some(&[]));
    assert_eq!(normalize_findings(&measure), normalize_findings(&full_edit), "measure findings mismatch");
    assert_eq!(
        measure_work,
        crate::code_rule_dsl::logic::plan::corpus::session::CorpusWork::default(),
        "empty changedFiles must do zero listings, phase-1 runs, digests, stats, or reads"
    );

    // 4. Warm brand-new file creation plus ignored files: includes unignored, excludes ignored, no full walk.
    std::fs::create_dir_all(root.join("ignored_dir")).unwrap();
    std::fs::write(root.join("src/new_file.py"), "dup_beta = 7\n").unwrap();
    std::fs::write(root.join("src/skip.ignored.py"), "dup_beta = 8\n").unwrap();
    std::fs::write(root.join("ignored_dir/also_skip.py"), "dup_beta = 9\n").unwrap();
    let (warm_new, new_work) = run_session(Some(&["src/new_file.py", "src/skip.ignored.py", "ignored_dir/also_skip.py"]));
    let full_new = run_over(&root, std::slice::from_ref(&policy));
    assert_eq!(normalize_findings(&warm_new), normalize_findings(&full_new), "warm new-file findings mismatch");
    let new_paths: Vec<&str> = warm_new["paths"].as_array().unwrap().iter().filter_map(|v| v.as_str()).collect();
    assert!(new_paths.contains(&"src/new_file.py"), "new file missing from paths");
    assert!(!new_paths.contains(&"src/skip.ignored.py"), "ignored file leaked into paths");
    assert!(!new_paths.contains(&"ignored_dir/also_skip.py"), "ignored dir file leaked into paths");
    assert_eq!(new_work.full_listings, 0, "new-file run must not re-list corpus: {new_work:?}");
    assert_eq!(new_work.phase_one_runs, 0, "new-file run must skip phase 1: {new_work:?}");
    assert_eq!(new_work.digest_reads, 1, "new-file run should digest only the new file: {new_work:?}");
    assert_eq!(new_work.worker_stats, 1, "new-file run should stat only the new file: {new_work:?}");
    assert_eq!(new_work.worker_reads, 1, "new-file run should read only the new file: {new_work:?}");

    // 5. Warm deletion removes the file from paths and findings without a full walk.
    std::fs::remove_file(root.join("src/new_file.py")).unwrap();
    let (warm_del, del_work) = run_session(Some(&["src/new_file.py"]));
    let full_del = run_over(&root, std::slice::from_ref(&policy));
    assert_eq!(normalize_findings(&warm_del), normalize_findings(&full_del), "warm delete findings mismatch");
    let del_paths: Vec<&str> = warm_del["paths"].as_array().unwrap().iter().filter_map(|v| v.as_str()).collect();
    assert!(!del_paths.contains(&"src/new_file.py"), "deleted file still in paths");
    assert_eq!(
        del_work,
        crate::code_rule_dsl::logic::plan::corpus::session::CorpusWork::default(),
        "delete run must do zero listings, phase-1 runs, digests, stats, or reads"
    );

    // 6. Editing .gitignore falls back to a full listing and picks up the newly unignored file.
    std::fs::write(root.join(".gitignore"), "ignored_dir/\n").unwrap();
    let (warm_gi, gi_work) = run_session(Some(&[".gitignore"]));
    let full_gi = run_over(&root, std::slice::from_ref(&policy));
    assert_eq!(normalize_findings(&warm_gi), normalize_findings(&full_gi), "gitignore fallback findings mismatch");
    let gi_paths: Vec<&str> = warm_gi["paths"].as_array().unwrap().iter().filter_map(|v| v.as_str()).collect();
    assert!(gi_paths.contains(&"src/skip.ignored.py"), "unignored file missing after .gitignore edit");
    assert_eq!(gi_work.full_listings, 1, ".gitignore edit must trigger full corpus listing: {gi_work:?}");
    assert_eq!(gi_work.phase_one_runs, 1, ".gitignore edit must run full phase 1: {gi_work:?}");
    assert!(gi_work.digest_reads >= 50 && gi_work.worker_stats >= 50, ".gitignore edit must re-observe corpus: {gi_work:?}");

    let _ = (std::fs::remove_dir_all(&root), std::fs::remove_dir_all(&rules), std::fs::remove_dir_all(&session_dir), std::fs::remove_dir_all(&out));
}

#[test]
fn session_prunes_retired_output_folders_and_bounds_per_policy_state() {
    let root = folder("rr-host-retired-out-root", &[("a.py", "shout(1)\n")]);
    let rules = folder("rr-host-retired-out-rules", &[("lib/calls.rerail", CALLS), ("shout.rerail", SHOUT)]);
    let policy = rules.join("shout.rerail");
    let session_dir = root.with_extension("retired-out-session");
    let _ = std::fs::remove_dir_all(&session_dir);
    let handle = Handle::open(&session_dir).unwrap();
    let _bound = handle.bind();

    let out_base = root.with_extension("retired-out-runs");
    let _ = std::fs::remove_dir_all(&out_base);
    std::fs::create_dir_all(&out_base).unwrap();
    let mut prev: Option<PathBuf> = None;
    for k in 0..20usize {
        let out = out_base.join(format!("run-{k}"));
        std::fs::create_dir_all(&out).unwrap();
        if let Some(old) = prev.replace(out.clone()) {
            let _ = std::fs::remove_dir_all(&old);
        }
        let req = json!({
            "root": root,
            "policies": [&policy],
            "out": out,
            "inputFiles": ["a.py"],
        });
        let ans: Value = serde_json::from_str(&run::run_kept(&req.to_string()).unwrap()).unwrap();
        assert_eq!(ans["findings"].as_array().unwrap().len(), 1, "run {k}: {ans:#}");
    }
    let counts = handle.state_counts();
    let observer_outputs = crate::code_rule_dsl::logic::plan::corpus::observe(|o| o.own_output_count());
    // Also exercise Handle.phase_exports past its 256 cap across checks.
    for i in 0..400u64 {
        let mut key = [0u8; 32];
        key[..8].copy_from_slice(&i.to_le_bytes());
        let _c = crate::code_rule_dsl::logic::plan::corpus::session::check();
        let wanted: std::collections::BTreeSet<String> = ["ex".to_owned()].into_iter().collect();
        let _ = crate::code_rule_dsl::logic::plan::corpus::session::phase_exports(key, &wanted);
    }
    let after_exports = handle.state_counts();
    let _ = (
        std::fs::remove_dir_all(&root),
        std::fs::remove_dir_all(&rules),
        std::fs::remove_dir_all(&session_dir),
        std::fs::remove_dir_all(&out_base),
    );
    assert!(
        counts.stacks <= 2 && counts.written <= 8,
        "retired output folder records leaked in session: {counts:?}"
    );
    assert!(
        observer_outputs <= 16,
        "retired output folders leaked in observer: own_output_count={observer_outputs}"
    );
    assert!(
        after_exports.phase_exports <= 256,
        "phase_exports grew past bound: {}",
        after_exports.phase_exports
    );
}

#[test]
fn session_reuses_plans_normalized_versions_and_skips_empty_cross_and_templates() {
    use crate::code_rule_dsl::logic::plan::corpus::session::Handle;
    let policy_text = concat!(
        ".policy \"rr-host-hot-path\" revision 1\n",
        ".language typescript\n",
        ".mode steer\n",
        ".scope include \"**/*.ts\"\n",
        ".violation Bad(at: node, name: symbol) code \"bad-name\" \"avoid {name}\"\n",
        "Bad(n, s) :- kind(n, \"identifier\"), text(n, s), match(\"^bad_[a-z]+$\", s).\n",
    );
    let root = folder("rr-host-hot-path-root", &[("src/a.ts", "export const good_one = 1;\n")]);
    let rules = folder("rr-host-hot-path-rules", &[("bad.rerail", policy_text)]);
    let policy = rules.join("bad.rerail");
    let sess_dir = root.with_extension("sess");
    let _ = std::fs::remove_dir_all(&sess_dir);
    let handle = Handle::open(&sess_dir).unwrap();

    let run_here = |handle: &Handle, root: &Path, policy: &Path, out: &Path| -> Value {
        let _bound = handle.bind();
        let _ = std::fs::remove_dir_all(out);
        std::fs::create_dir_all(out).unwrap();
        let request = json!({
            "root": root,
            "policies": [policy],
            "out": out,
            "inputFiles": ["src/a.ts"],
        });
        serde_json::from_str(&run::run_kept(&request.to_string()).unwrap()).unwrap()
    };

    let run_on_thread = |handle: Handle, root: PathBuf, policy: PathBuf, out: PathBuf| -> Value {
        std::thread::spawn(move || run_here(&handle, &root, &policy, &out))
            .join()
            .unwrap()
    };

    // Check 1 (cold) on current thread.
    let out1 = root.with_extension("out1");
    let r1 = run_here(&handle, &root, &policy, &out1);
    assert_eq!(r1["findings"], json!([]), "cold clean check should have 0 findings: {r1:#}");
    let cold_work = handle.take_hot_path_work();
    assert!(cold_work.dfa_image_store_opens > 0, "cold run should compile vocabulary via image_store, got {cold_work:?}");

    // Check 2 (warm clean edit) on the same thread: hits the prepared cache and must reuse plans,
    // derived memo, normalized versions, combined Arc, foldable set, skip dummy DFA naming, skip
    // cross evaluation when cut.strata.0 == 0, and skip message template parsing on 0 findings.
    std::fs::write(root.join("src/a.ts"), "export const good_two = 2;\n").unwrap();
    let out2 = root.with_extension("out2");
    let r2 = run_here(&handle, &root, &policy, &out2);
    let warm_same = handle.take_hot_path_work();
    assert_eq!(r2["findings"], json!([]), "warm clean check should have 0 findings: {r2:#}");
    assert!(warm_same.plans_reused > 0, "expected session plan reuse, got {warm_same:?}");
    assert!(warm_same.derived_reused > 0, "expected derived memo reuse, got {warm_same:?}");
    assert_eq!(warm_same.normalized_builds, 0, "expected cached normalized versions, got {warm_same:?}");
    assert_eq!(warm_same.combined_clones, 0, "expected zero front::Program clones on warm combine, got {warm_same:?}");
    assert_eq!(warm_same.foldable_builds, 0, "expected cached constants::foldable on warm run, got {warm_same:?}");
    assert_eq!(warm_same.dfa_image_store_opens, 0, "expected no image_store open once vocabulary is compiled, got {warm_same:?}");
    assert_eq!(warm_same.cross_eval_runs, 0, "expected clean cut.strata.0 == 0 cross fast-path, got {warm_same:?}");
    assert_eq!(warm_same.message_templates_builds, 0, "expected no message_templates parse on 0 findings, got {warm_same:?}");

    // Check 3 (warm clean edit) on a different thread (simulating libuv worker pool): must still
    // reuse session plans and derived memo stored on the Handle across threads.
    std::fs::write(root.join("src/a.ts"), "export const good_three = 3;\n").unwrap();
    let out3 = root.with_extension("out3");
    let r3 = run_on_thread(handle.clone(), root.clone(), policy.clone(), out3.clone());
    let warm_other = handle.take_hot_path_work();
    assert_eq!(r3["findings"], json!([]), "cross-thread warm clean check should have 0 findings: {r3:#}");
    assert!(warm_other.plans_reused > 0, "expected cross-thread session plan reuse, got {warm_other:?}");
    assert!(warm_other.derived_reused > 0, "expected cross-thread derived memo reuse, got {warm_other:?}");
    assert_eq!(warm_other.combined_clones, 0, "expected zero front::Program clones across threads, got {warm_other:?}");
    assert_eq!(warm_other.foldable_builds, 0, "expected cached constants::foldable across threads, got {warm_other:?}");
    assert_eq!(warm_other.cross_eval_runs, 0, "expected clean cross fast-path across threads, got {warm_other:?}");
    assert_eq!(warm_other.message_templates_builds, 0, "expected no message_templates parse on 0 findings, got {warm_other:?}");

    // Check 4 (warm dirty edit): introduces a violation; findings and formatted message must match
    // a fresh non-session run identically.
    std::fs::write(root.join("src/a.ts"), "export const bad_value = 4;\n").unwrap();
    let out4 = root.with_extension("out4");
    let r4 = run_here(&handle, &root, &policy, &out4);
    let fresh_dirty = run_given(&root, std::slice::from_ref(&policy), &["src/a.ts"]);
    assert_eq!(r4["findings"], fresh_dirty["findings"], "dirty session findings must match fresh run");
    assert_eq!(r4["findings"].as_array().unwrap().len(), 1, "{r4:#}");
    assert_eq!(r4["findings"][0]["message"], json!("avoid bad_value"), "{r4:#}");
    let _dirty_work = handle.take_hot_path_work();

    // Check 5 (warm clean edit again): removes the violation; back to 0 findings.
    std::fs::write(root.join("src/a.ts"), "export const good_five = 5;\n").unwrap();
    let out5 = root.with_extension("out5");
    let r5 = run_here(&handle, &root, &policy, &out5);
    assert_eq!(r5["findings"], json!([]), "restored clean check should have 0 findings: {r5:#}");

    let _ = (
        std::fs::remove_dir_all(&root),
        std::fs::remove_dir_all(&rules),
        std::fs::remove_dir_all(&sess_dir),
        std::fs::remove_dir_all(&out1),
        std::fs::remove_dir_all(&out2),
        std::fs::remove_dir_all(&out3),
        std::fs::remove_dir_all(&out4),
        std::fs::remove_dir_all(&out5),
    );
}
