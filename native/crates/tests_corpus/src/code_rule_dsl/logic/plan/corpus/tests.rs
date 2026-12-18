//! The corpus runner's tests. The engine compiles them (its facade of `logic::plan::corpus`): they parse files, and
//! the languages are registered by the crates above `rerail-logic` as the engine loads.

#[cfg(feature = "tape-cache")]
#[test]
fn edits_keep_other_documents_facts_when_the_input_omits_its_owner() {
    use crate::code_rule_dsl::logic::plan::output;
    use crate::code_rule_dsl::typing::file_local::Binding;

    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("sources");
    let out = temp.path().join("out");
    std::fs::create_dir(&root).unwrap();
    std::fs::write(root.join("keep.py"), "keep = 1\n").unwrap();
    std::fs::write(root.join("base.py"), "base = 1\n").unwrap();
    let rr = r#".decl doc(d: number, path: symbol, module: symbol)
.input doc
.decl request(k: number)
request(1) :- doc(_, "keep.py", _).
request(2) :- doc(_, "remove.py", _).
.output request
"#;
    let run = || {
        super::run(rr, &root, None, &out, "program", Binding::Cpu, 1 << 18).unwrap();
        let mut rows = output::shown(&out, "request").unwrap();
        rows.sort();
        rows
    };
    let previous = super::TEST_TAPE_CACHE.with(|p| p.replace(Some(temp.path().join("kept.sqlite"))));
    assert_eq!(run(), [["1"]]);
    std::fs::write(root.join("remove.py"), "remove = 2\n").unwrap();
    assert_eq!(run(), [["1"], ["2"]]);
    std::fs::remove_file(root.join("remove.py")).unwrap();
    assert_eq!(run(), [["1"]]);
    super::TEST_TAPE_CACHE.with(|p| p.replace(previous));
}

// Both journal settings are process-wide. Switch them back before releasing the store's exclusive guard.
struct WatchedStore {
    journal_before: bool,
    _switches: super::switches::Set,
    _dir: tempfile::TempDir,
}

impl Drop for WatchedStore {
    fn drop(&mut self) {
        use crate::content_store::observe;
        observe::set_journal(self.journal_before);
        observe::set_journal_wait_least(std::time::Duration::from_nanos(observe::JOURNAL_WAIT_LEAST_NS));
    }
}

fn watched_store() -> WatchedStore {
    let journal_before = {
        let _reading = super::switches::reading();
        // The first observer sets the process default for tests without a workload store.
        super::observe(|_| ());
        std::env::var_os("RERAIL_TAPE_CACHE").is_some() && !std::env::var("RERAIL_JOURNAL").is_ok_and(|v| v == "off")
    };
    let dir = tempfile::tempdir().unwrap();
    let switches = super::switches::set(&[("RERAIL_TAPE_CACHE", dir.path().join("store.sqlite").to_str().unwrap())]);
    crate::content_store::observe::set_journal(true);
    crate::content_store::observe::set_journal_wait_least(std::time::Duration::from_secs(2));
    WatchedStore { journal_before, _switches: switches, _dir: dir }
}

#[test]
fn an_edit_lists_the_corpus_once_across_policy_groups() {
    let parent = tempfile::tempdir().unwrap();
    let dir = tempfile::tempdir_in(parent.path()).unwrap();
    let root = dir.path();
    let repo = gix::init(root).unwrap();
    let who = gix::actor::SignatureRef { name: "t".into(), email: "t@t".into(), time: "1 +0000" };
    let source = "export const n = 1;";
    let oid = repo.write_blob(source.as_bytes()).unwrap().detach();
    let entries = vec![gix::objs::tree::Entry { mode: gix::objs::tree::EntryKind::Blob.into(), filename: "a.ts".into(), oid }];
    let tree = repo.write_object(&gix::objs::Tree { entries }).unwrap().detach();
    repo.commit_as(who, who, "HEAD", "initial", tree, std::iter::empty::<gix::ObjectId>()).unwrap();
    let label = crate::code_rule_dsl::language::label_of_path("a.ts").unwrap();
    std::fs::write(root.join("a.ts"), source).unwrap();
    let _store = watched_store();
    let watch = || super::observe(|observer| {
        observer.watch(&[parent.path().to_owned()]);
        assert!(!observer.watched().is_empty());
    });
    {
        let _check = super::ObservedBatch::begin();
        watch();
        // The next batch must see a sibling that was absent from this listing.
        assert_eq!(super::observe(|o| o.listing(parent.path()).unwrap().len()), 1);
        assert_eq!(super::corpus_files(root).unwrap().of(label), ["a.ts"]);
    }
    let other = tempfile::tempdir_in(parent.path()).unwrap();
    std::fs::write(other.path().join("c.ts"), "export const k = 3;").unwrap();
    std::fs::write(root.join("a.ts"), "export const n = 2;").unwrap();
    std::fs::write(root.join("b.ts"), "export const m = 1;").unwrap();
    let decisions = crate::code_rule_dsl::logic::profile::Deciding::open();
    let _check = super::ObservedBatch::begin();
    watch();
    assert_eq!(super::corpus_files(root).unwrap().of(label), ["a.ts", "b.ts"]);
    let _group = super::ObservedBatch::begin();
    let options = serde_json::json!({"secretNames": {"files": ["b.ts"], "folders": []}});
    assert_eq!(super::run_listing(root, &options).unwrap().of(label), ["a.ts"]);
    assert_eq!(super::run_listing(root, &serde_json::Value::Null).unwrap().of(label), ["a.ts", "b.ts"]);
    let listings: u64 = decisions.close().into_iter().filter(|((topic, _), _)| topic == "phase 0: corpus files").map(|(_, count)| count).sum();
    assert_eq!(listings, 1);
    assert_eq!(super::corpus_files(other.path()).unwrap().of(label), ["c.ts"]);

    // The same pinned root can select different paths during the batch.
    let pinned = crate::git_workspace::snapshot::Snapshot::new(root, "HEAD").unwrap();
    assert_eq!(super::corpus_files(pinned.root()).unwrap().of(label), ["a.ts"]);
    pinned.restrict_paths(vec![]).unwrap();
    assert!(super::corpus_files(pinned.root()).unwrap().of(label).is_empty());
}

/// Phase 0 alone over `RERAIL_P0_ROOT`: the corpus's files (from Git in a Git work tree, else the walk) and
/// every Python document's digest, with the observer's counts and the CPU. Run it twice for the warm figure; the
/// observer's store is `<RERAIL_TAPE_CACHE>.files`.
#[test]
#[ignore = "a benchmark: RERAIL_P0_ROOT=<a worktree>"]
fn benchmark_phase_0() {
    let root = std::path::PathBuf::from(std::env::var("RERAIL_P0_ROOT").expect("RERAIL_P0_ROOT"));
    let before = super::observe(|o| {
        o.begin();
        o.counts
    });
    let start = super::thread_usage();
    let files = super::corpus_files(&root).unwrap();
    let listed = super::thread_usage();
    let mut digests = 0;
    for f in files.by_label.get("python").into_iter().flatten() {
        digests += super::observe(|o| o.digest(&root.join(f))).map_or(0, |_| 1);
    }
    let digested = super::thread_usage();
    let did = super::observe(|o| {
        o.flush();
        // Flush queues the final observations. Waiting before it leaves a cold
        // observer store when the process exits immediately after this run.
        if !super::phase0::active() { o.written(); }
        o.counts.since(&before)
    });
    let flushed = super::thread_usage();
    let cpu = |a: (f64, f64), b: (f64, f64)| (b.0 - a.0) + (b.1 - a.1);
    println!(
        "phase 0 over {}: {} python, {} other files; {digests} digests; files {:.2} s, digests {:.2} s, flush {:.2} s CPU; peak RSS {:.0} MB\n  {did}",
        root.display(),
        files.count("python"),
        files.parsed() - files.count("python") + files.text.len(),
        cpu(start, listed),
        cpu(listed, digested),
        cpu(digested, flushed),
        super::usage().2
    );
}
/// Q203 item 3 (ii): a corpus run's chunks read one normalized program, made once, not one each (each chunk's
/// own version held every analysis of it again); the findings are those of one chunk.
#[test]
fn a_runs_chunks_normalize_the_program_once() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("normal-once");
    std::fs::create_dir_all(&dir).unwrap();
    for (i, name) in ["a", "b", "c", "d", "e", "f", "g", "h"].iter().enumerate() {
        std::fs::write(dir.join(format!("{name}.py")), format!("def f{i}():\n    x = {i}\n    return x\n\ndef g{i}():\n    return f{i}()\n")).unwrap();
    }
    let rule = dir.join("calls.rerail");
    std::fs::write(&rule, r#"
.decl def(n: node, x: symbol)
def(n, x) :- kind(n, "function_definition"), field(n, "name", c), text(c, x).
.decl def_name(x: symbol)
def_name(x) :- def(_, x).
.decl calls(n: node, x: symbol)
calls(n, x) :- kind(n, "call"), field(n, "function", c), text(c, x), def_name(x).
.output calls
"#).unwrap();
    let program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    let out = dir.join("out");
    let run = |chunk_nodes: usize, store: &str| {
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join(format!("store-{store}.sqlite"))));
        // The run's own scope, held here: what it normalized is the run's count (decision 0442), read before it ends.
        let _run = crate::code_rule_dsl::logic::run::scope(crate::code_rule_dsl::logic::native::width::Settings::from_env);
        let report = super::run(&program, &dir, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, chunk_nodes).unwrap();
        let normalized = crate::code_rule_dsl::logic::plan::run_counts().normalized.load(std::sync::atomic::Ordering::Relaxed);
        (report.chunks, normalized, crate::code_rule_dsl::logic::plan::output::shown(&out, "calls").unwrap())
    };
    // The process's first run of the program does more than any later one (its images made): a warm-up, then
    // each measured run over a store of its own.
    run(1 << 20, "warm-up");
    let (one, once, whole) = run(1 << 20, "one");
    let (few, fewer, chunked) = run(80, "few");
    let (many, normalized, more_chunked) = run(4, "many");
    assert_eq!(one, 1);
    assert!(few >= 2 && many > few, "the chunked runs' chunks: {few}, {many}");
    assert_eq!(chunked, whole, "the findings of one chunk");
    assert_eq!(more_chunked, whole, "the findings of one chunk");
    assert!(whole.len() >= 4, "{whole:?}");
    // The same at any chunk count (the file-local part's once, the cross part's, ...), none more a chunk; one chunk's
    // run takes a part of its own besides.
    assert_eq!(normalized, fewer, "{normalized} normalizations for {many} chunks, {fewer} for {few}");
    assert!(normalized <= once, "{normalized} normalizations for {many} chunks, {once} for one");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The import closure (`components.rerail`, decision 0450 §3): a program that reads `rr_cx_reach` has its rules added. b
/// imports a; c imports nothing. The cross-file memo's pragma is refused: the memo is removed.
#[test]
fn a_program_reading_the_import_closure_has_its_rules() {
    let marker = format!("# {:?}\n", std::time::SystemTime::now());
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("import-closure");
    std::fs::create_dir_all(&dir).unwrap();
    let write = |file: &str, body: &str| std::fs::write(dir.join(file), format!("{marker}{body}")).unwrap();
    write("a.py", "def f():\n    pass\n");
    write("b.py", "from a import f\ndef g():\n    pass\n");
    write("c.py", "def h():\n    pass\n");
    let program = |text: &str| {
        let rule = dir.join("uses.rerail");
        std::fs::write(&rule, text).unwrap();
        crate::code_rule_dsl::logic::rr::parse_file_version(&rule).map(|p| crate::code_rule_dsl::logic::rr::print_version(&p).unwrap())
    };
    let out = dir.join("out");
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let run = |text: &str| super::run(text, &dir, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18);
    let text = program(
        r#"
#include "core.rerail"
.decl seen(p: symbol, q: symbol) cross_file
.decl doc_path(d: doc, p: symbol)
doc_path(d, p) :- doc(d, p, _).
seen(p, q) :- rr_cx_reach(d, e), d != e, doc_path(d, p), doc_path(e, q).
.output seen
"#,
    )
    .unwrap();
    run(&text).unwrap();
    assert_eq!(crate::code_rule_dsl::logic::plan::output::shown(&out, "seen").unwrap(), [["b.py", "a.py"]]);
    let err = program(".pragma \"cross-memo\" \"seen\"\n.decl seen(p: symbol)\nseen(p) :- doc(_, p, _).\n.output seen\n").err().map(|e| format!("{e:?}")).unwrap_or_default();
    assert!(err.contains("cross-memo") && err.contains("removed"), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0099, the factorized store across the chunk boundary. `outer`'s join of `inside(f, p)` and
/// `bound(p, x)` is handed on as its two parts: the findings are those of the product handed on whole, the memo's
/// entries hold the parts (whose join is the product's rows) and not the product, and a run whose choice differs
/// from the warm memo's (`factorize: off` then on, and back) misses the memo and finds the same.
#[cfg(feature = "tape-cache")]
#[test]
#[ignore = "O-factorize-nothing: `uses` is no longer file-local, so no export is handed on as its parts and the factorized run's plan is the unfactorized one's"]
fn an_export_handed_on_as_its_parts_finds_the_same_and_a_changed_choice_misses_the_memo() {
    use serde_json::{Value, json};
    let marker = format!("# {:?}\n", std::time::SystemTime::now());
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("factorized");
    std::fs::create_dir_all(&dir).unwrap();
    let body = "def f():\n    x = 1\n    y = 2\n    print(x, y)\n    def g():\n        print(x, y)\n        z = x\n    return y\n";
    std::fs::write(dir.join("a.py"), format!("{marker}{body}")).unwrap();
    std::fs::write(dir.join("b.py"), format!("{marker}{body}def h():\n    x = 3\n    print(x)\n")).unwrap();
    let rule = dir.join("outer.rerail");
    // `outer`: a statement of a function's body, and a name the function assigns that some file reads. Its
    // file-local join, `encl(f, p), bound(p, x)`, meets at the function `p`, which it projects away. Its
    // cross-file filter, `named(x)`, binds only `x`: one that bound `f` and `x` both (`uses(f, x)`) would keep the
    // join in the cross part, unpushed (t31 A1), and nothing would be handed on to factorize.
    std::fs::write(&rule, r#"
.decl defined(s: symbol)
defined(s) :- kind(n, "identifier"), text(n, s).
.decl named(x: symbol)
named(x) :- kind(i, "identifier"), text(i, x), defined(x).
.decl encl(f: node, p: node)
encl(f, p) :- kind(p, "function_definition"), child(p, b, _), kind(b, "block"), child(b, f, _).
.decl bound(p: node, x: symbol)
bound(p, x) :- kind(p, "function_definition"), child(p, b, _), kind(b, "block"), child(b, e, _), child(e, a, _), kind(a, "assignment"), field(a, "left", l), text(l, x).
.decl outer(f: node, x: symbol)
outer(f, x) :- named(x), encl(f, p), bound(p, x).
.output outer
"#).unwrap();
    let program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    let out = dir.join("out");
    let store = dir.join("store.sqlite");
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(store.clone()));
    let run = |on: bool| {
        let options = if on { Value::Null } else { json!({"factorize": "off"}) };
        let report = super::run_with_options(&[&program], &dir, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18, &super::Typing::default(), &options).unwrap();
        (report.memo.0, crate::code_rule_dsl::logic::plan::output::shown(&out, "outer").unwrap())
    };
    let (hits, whole) = run(false);
    assert_eq!(hits, 0, "a new memo");
    assert!(whole.len() >= 4, "{whole:?}");
    assert_eq!(run(false), (2, whole.clone()), "the same choice: every file from the memo");
    assert_eq!(run(true), (0, whole.clone()), "factorized: another file-local part, so every file a miss, and the same findings");
    assert_eq!(run(true), (2, whole.clone()), "the factorized run's own entries");
    // The rows the memo holds: of the parts, as the last run left them; then of the product, after a run with it.
    let bound = |prefix: &str| -> (Vec<String>, Vec<Vec<Value>>) {
        let mut executor = crate::code_rule_dsl::sql_executor::CodeRuleSqlExecutor::new(store.to_string_lossy().into_owned()).unwrap();
        let got: Value = serde_json::from_str(&executor.bind_corpus(dir.to_string_lossy().into_owned(), None).unwrap()).unwrap();
        let mut names: Vec<String> = got["relations"].as_object().unwrap().keys().filter(|r| r.starts_with(prefix)).cloned().collect();
        names.sort();
        let rows = names
            .iter()
            .map(|r| serde_json::from_str::<Value>(&executor.query(format!("SELECT * FROM \"{r}\""), None, None).unwrap()).unwrap()["rows"].as_array().unwrap().clone())
            .collect::<Vec<Vec<Value>>>()
            .into_iter()
            .flatten()
            .map(|r| r.as_array().unwrap().clone())
            .collect();
        (names, rows)
    };
    let (parts, _) = bound("fz");
    assert_eq!(parts.len(), 2, "two parts handed on: {parts:?}");
    assert!(bound("fl").0.iter().all(|r| !r.contains("_outer")), "no product handed on");
    // Each part's rows: (the head's column, the key); a node column names the row's document.
    let part = |name: &str| bound(name).1.into_iter().map(|r| (r[0].to_string(), r[1].to_string())).collect::<std::collections::BTreeSet<_>>();
    let (a, b) = (part(&parts[0]), part(&parts[1]));
    let mut joined: std::collections::BTreeSet<(String, String)> = std::collections::BTreeSet::new();
    for (u, k) in &a {
        for (v, k2) in &b {
            if k == k2 {
                joined.insert((u.clone(), v.clone()));
            }
        }
    }
    // The parts are reduced: every row stored joins.
    assert!(a.iter().all(|(_, k)| b.iter().any(|(_, k2)| k == k2)) && b.iter().all(|(_, k)| a.iter().any(|(_, k2)| k == k2)));
    assert_eq!(run(false), (2, whole.clone()), "back to the product: its entries are still kept");
    let (products, _) = bound("fl");
    let product: Vec<&String> = products.iter().filter(|r| r.contains("_outer")).collect();
    assert_eq!(product.len(), 1, "{products:?} of {:?}", bound("").0);
    let rows: std::collections::BTreeSet<(String, String)> = bound(product[0]).1.into_iter().map(|r| (r[0].to_string(), r[1].to_string())).collect();
    assert!(!rows.is_empty());
    // The product's rows, in either order of the head's columns, are the parts' join.
    let flipped: std::collections::BTreeSet<(String, String)> = joined.iter().map(|(u, v)| (v.clone(), u.clone())).collect();
    assert!(rows == joined || rows == flipped, "the parts' join is the product: {} rows against {}", joined.len(), rows.len());
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = None);
    let _ = std::fs::remove_dir_all(&dir);
}

/// t33 K4: with no session, a run starts from the cross-file part its store's frames hold and maintains it from
/// the delta of its inputs, as a session does from memory. After each edit the findings are those of a run with
/// an empty store, and an edit's strata are maintained from deltas; an import cycle made and broken maintains a
/// recursive stratum.
#[test]
fn the_cross_file_part_is_maintained_from_its_frames_in_a_new_process() {
    use crate::code_rule_dsl::typing::file_local::Binding;
    // It ran past its timeout once in 34 runs under load, with no output: a run past 60 s leaves its stacks.
    let _watchdog = watchdog("k4", std::time::Duration::from_secs(60));
    let base = std::env::temp_dir().join(format!("rerail-k4-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let out = base.join("out");
    let findings = || {
        let mut rows: Vec<Vec<String>> = crate::code_rule_dsl::logic::plan::output::shown(&out, "violation").unwrap_or_default();
        rows.sort();
        rows
    };
    // Each run is a new process's as far as the cross-file part goes: no session, the store on disk. One with a
    // store of its own keeps nothing.
    // Each scenario keeps its own store: relations are shared by identity across programs (0103), so a later
    // scenario's first run would find clean those of an earlier one whose inputs have the same rows.
    let fresh = std::cell::Cell::new(0);
    let scenario = std::cell::Cell::new(0);
    let run = |texts: &[&str], src: &std::path::Path, kept: bool| {
        let path = if kept {
            base.join(format!("kept{}.sqlite", scenario.get()))
        } else {
            fresh.set(fresh.get() + 1);
            base.join(format!("fresh{}.sqlite", fresh.get()))
        };
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(path));
        let report = super::run_all(texts, src, &out, "program", Binding::Cpu, 1 << 18).unwrap();
        (report, findings())
    };
    let edit = |texts: &[&str], src: &std::path::Path, edits: &[(&str, &str)]| {
        scenario.set(scenario.get() + 1);
        let (first, expected) = run(texts, src, true);
        let (ran, all) = kept_with_stages(&first).0.expect("a run with a store keeps its cross-file part");
        assert_eq!(ran, all, "the first run evaluates every stratum");
        // Its states: the first run's, then each edit's (`fresh_tier`).
        if super::fresh_tier::compared(0, edits.len() + 1) {
            assert_eq!(run(texts, src, false).1, expected);
        }
        let (mut maintained, mut recursive) = (0, 0);
        for (i, (path, text)) in edits.iter().enumerate() {
            std::fs::write(src.join(path), text).unwrap();
            let (report, got) = run(texts, src, true);
            if super::fresh_tier::compared(i + 1, edits.len() + 1) {
                let (_, want) = run(texts, src, false);
                assert_eq!(got, want, "after editing {path}, the findings are those of a run with an empty store");
            }
            let (kept, m) = kept_with_stages(&report);
            eprintln!("{path}: {kept:?} strata, {m:?} maintained (recursive, derived again; {:?}); {} findings", report.cross_again, got.len());
            maintained += m.0;
            recursive += m.1;
        }
        (maintained, recursive)
    };
    // Joins and negations: two bandit rules.
    let src = base.join("src");
    std::fs::create_dir_all(src.join("pkg")).unwrap();
    std::fs::write(src.join("pkg/__init__.py"), "").unwrap();
    std::fs::write(src.join("pkg/loader.py"), "import pickle as p\n\ndef load(b):\n    return p.loads(b)\n").unwrap();
    std::fs::write(src.join("main.py"), "from pkg.loader import load\nload(b'x')\n").unwrap();
    std::fs::write(src.join("other.py"), "import json\njson.loads('1')\n").unwrap();
    let rules = crate::source_tree::native().join("../packs/python/rules");
    let programs: Vec<String> = ["bandit-b301-pickle.rerail", "bandit-b307-eval.rerail"].iter().map(|r| crate::code_rule_dsl::logic::settings::program_text(&rules.join(r)).unwrap()).collect();
    let texts: Vec<&str> = programs.iter().map(String::as_str).collect();
    let (maintained, _) = edit(
        &texts,
        &src,
        &[
            ("other.py", "import json\nimport pickle\njson.loads('1')\npickle.loads(b'2')\n"),
            ("main.py", "from pkg.loader import load\nload(b'x')\neval('1')\n"),
            ("pkg/loader.py", "import marshal as p\n\ndef load(b):\n    return p.loads(b)\n"),
        ],
    );
    assert!(maintained > 0, "an edit's strata are maintained from deltas");
    // Recursion: an import cycle, broken and closed again.
    let src = base.join("cycle");
    std::fs::create_dir_all(&src).unwrap();
    for (path, text) in [("a.py", "from b import x\n"), ("b.py", "from c import y\n"), ("c.py", "from a import z\n"), ("d.py", "x = 1\n")] {
        std::fs::write(src.join(path), text).unwrap();
    }
    let rule = base.join("reach.rerail");
    std::fs::write(
        &rule,
        ".policy \"test-import-cycle\" revision 1\n.description \"An import that closes a cycle of imports.\"\n.language python\n.mode steer\n\
         .scope include \"**/*.py\"\n#include \"python/names.rerail\"\n.decl dep(a: number, b: number) cross_file\n.decl dep_from(a: doc, m: symbol)\ndep_from(a, m) :- impmod(i, m), docof(i, a).\n.decl mod_doc(d: doc, m: symbol)\nmod_doc(d, m) :- doc(d, _, m).\ndep(a, b) :- dep_from(a, m), mod_doc(b, m).\n\
         .decl reach(a: number, b: number) no_reach cross_file\nreach(a, b) :- dep(a, b).\nreach(a, c) :- reach(a, b), dep(b, c).\n\
         .violation CYC(at: node) code \"CYC\" \"This import closes a cycle of imports.\"\n.decl closes(ma: symbol, m: symbol) staged\ncloses(ma, m) :- dep_from(a, m), mod_doc(a, ma), mod_doc(b, m), reach(b, a).\nCYC(i) :- impmod(i, m), docof(i, a), doc(a, _, ma), closes(ma, m).\n",
    )
    .unwrap();
    let program = crate::code_rule_dsl::logic::settings::program_text(&rule).unwrap();
    let (_, recursive) = edit(&[program.as_str()], &src, &[("c.py", "from d import z\n"), ("d.py", "from a import w\n"), ("b.py", "x = 2\n"), ("b.py", "from c import y\n")]);
    assert!(findings().len() >= 3, "the cycle's imports: {:?}", findings());
    assert!(recursive > 0, "the import cycle's stratum is maintained");
    let _ = std::fs::remove_dir_all(&base);
}

/// A guard that, when the test it guards runs past `after`, samples this process's stacks (macOS `sample`) into
/// a file beside the temp dir and says where: a hang leaves what each thread was doing. Dropped, it does nothing.
/// Imports held as a reach index (decision 0119), declared `reach` so a rule that lost the form fails, not runs as
/// rows. Its readers probe it every way: both columns (`CYC`, an import that closes a cycle), the start alone
/// (`TOF`, a document that reaches `f`), and the relation through it (`SEESE`, a document that can see module `e`).
/// `cyclic`, `reachesf` and `seese` read nothing an edit changes but the index (`no_inline`: strata of their own),
/// so a run that kept them clean when the index changed would give stale findings.
pub(super) const REACH_RULE: &str = r#".policy "test-reach-index" revision 1
.description "Imports through the reach index."
.language python
.mode steer
.scope include "**/*.py"
#include "python/names.rerail"
.decl dep(a: number, b: number) cross_file
.decl dep_from(a: doc, m: symbol)
dep_from(a, m) :- impmod(i, m), docof(i, a).
.decl mod_doc(d: doc, m: symbol)
mod_doc(d, m) :- doc(d, _, m).
dep(a, b) :- dep_from(a, m), mod_doc(b, m).
.decl own(a: doc)
own(a) :- doc(a, _, _).
.decl reach(a: number, b: number) reach cross_file
reach(a, a) :- own(a).
reach(a, c) :- reach(a, b), dep(b, c).
.decl modof(e: doc, q: symbol)
modof(e, q) :- doc(e, _, q).
.decl sees(a: number, q: symbol) reach cross_file
sees(a, q) :- reach(a, e), modof(e, q).
.decl cyclic(a: number) no_inline cross_file
cyclic(a) :- reach(a, b), reach(b, a), a != b.
.decl reachesf(a: number) no_inline cross_file
reachesf(a) :- reach(a, f), mod_doc(f, "f").
.decl seese(a: number) no_inline cross_file
seese(a) :- sees(a, "e").
// Each finding is made in its import's own file, reading the cross part's answer by the file's module (decision 0677).
.violation CYC(at: node) code "CYC" "This import closes a cycle of imports."
.decl closes(ma: symbol, m: symbol) staged
closes(ma, m) :- dep_from(a, m), mod_doc(a, ma), mod_doc(b, m), reach(b, a).
CYC(i) :- impmod(i, m), docof(i, a), doc(a, _, ma), closes(ma, m).
.violation INCYC(at: node) code "INCYC" "This import is in a document on a cycle."
.decl cyclic_mod(ma: symbol) staged
cyclic_mod(ma) :- cyclic(a), mod_doc(a, ma).
INCYC(i) :- impmod(i, _), docof(i, a), doc(a, _, ma), cyclic_mod(ma).
.violation TOF(at: node) code "TOF" "This import is in a document that reaches f."
.decl reachesf_mod(ma: symbol) staged
reachesf_mod(ma) :- reachesf(a), mod_doc(a, ma).
TOF(i) :- impmod(i, _), docof(i, a), doc(a, _, ma), reachesf_mod(ma).
.violation SEESE(at: node) code "SEESE" "This import is in a document that can see module e."
.decl seese_mod(ma: symbol) staged
seese_mod(ma) :- seese(a), mod_doc(a, ma).
SEESE(i) :- impmod(i, _), docof(i, a), doc(a, _, ma), seese_mod(ma).
.violation DIRECT(at: node) code "DIRECT" "This import is in a document that reaches f and sees e."
.decl direct_mod(ma: symbol) staged
direct_mod(ma) :- reach(a, f), mod_doc(f, "f"), sees(a, "e"), mod_doc(a, ma).
DIRECT(i) :- impmod(i, _), docof(i, a), doc(a, _, ma), direct_mod(ma).
"#;

/// Two import components (a cycle `a b c`, a chain `d e`) and a lone `f`, then edits that connect them, close a
/// cycle across them, break it, disconnect them, make a second cycle, and merge every cycle into one.
pub(super) const REACH_START: [(&str, &str); 6] =
    [("a.py", "from b import x\n"), ("b.py", "from c import y\n"), ("c.py", "from a import z\n"), ("d.py", "from e import w\n"), ("e.py", "x = 1\n"), ("f.py", "x = 1\n")];
pub(super) const REACH_EDITS: [(&str, &str, &str); 10] = [
    ("c.py", "from a import z\nfrom d import v\n", "connect the cycle to the chain"),
    ("e.py", "from a import u\n", "close a cycle across both: a b c d e"),
    ("c.py", "from d import v\n", "break the first cycle (a b c d e still one)"),
    ("e.py", "x = 2\n", "break the last cycle"),
    ("c.py", "x = 3\n", "disconnect the parts"),
    ("e.py", "from d import t\n", "a second cycle, d e"),
    ("b.py", "from c import y\nfrom d import s\n", "connect a b c to the d e cycle"),
    ("f.py", "from a import r\n", "connect the lone f"),
    ("a.py", "from b import x\nfrom f import q\n", "a cycle a f"),
    ("d.py", "from a import p\nfrom e import w\n", "merge every cycle into one"),
];

/// The reach index read again after each edit: from a store a new process reads (the frames), every run's findings
/// those of a run with an empty store, whether the edit changed a cycle, joined two parts or split them.
#[test]
fn the_reach_index_is_derived_again_when_cycles_and_connections_change_in_a_new_process() {
    use crate::code_rule_dsl::typing::file_local::Binding;
    let _watchdog = watchdog("reach", std::time::Duration::from_secs(90));
    let base = std::env::temp_dir().join(format!("rerail-reach-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let (src, out) = (base.join("src"), base.join("out"));
    std::fs::create_dir_all(&src).unwrap();
    for (path, text) in REACH_START {
        std::fs::write(src.join(path), text).unwrap();
    }
    let rule = base.join("reach.rerail");
    std::fs::write(&rule, REACH_RULE).unwrap();
    let program = crate::code_rule_dsl::tools::flatten(&rule).unwrap();
    let findings = || {
        let mut rows: Vec<Vec<String>> = crate::code_rule_dsl::logic::plan::output::shown(&out, "violation").unwrap_or_default();
        rows.sort();
        rows
    };
    let fresh = std::cell::Cell::new(0);
    let run = |kept: bool| {
        let path = if kept {
            base.join("kept.sqlite")
        } else {
            fresh.set(fresh.get() + 1);
            base.join(format!("fresh{}.sqlite", fresh.get()))
        };
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(path));
        super::run_all(&[program.as_str()], &src, &out, "program", Binding::Cpu, 1 << 18).unwrap();
        findings()
    };
    let first = run(true);
    // Its states: the first run's, then each edit's (`fresh_tier`).
    let states = REACH_EDITS.len() + 1;
    if super::fresh_tier::compared(0, states) {
        assert_eq!(run(false), first);
    }
    assert!(first.iter().any(|f| f.iter().any(|v| v.contains("CYC"))), "the first cycle's imports: {first:?}");
    let mut codes = std::collections::BTreeSet::new();
    for (i, (path, text, what)) in REACH_EDITS.iter().enumerate() {
        std::fs::write(src.join(path), text).unwrap();
        let got = run(true);
        if super::fresh_tier::compared(i + 1, states) {
            let want = run(false);
            assert_eq!(got, want, "after editing {path} ({what}), the findings are those of a run with an empty store");
        }
        codes.extend(got.iter().flat_map(|f| ["CYC", "INCYC", "TOF", "SEESE", "DIRECT"].into_iter().filter(|c| f.iter().any(|v| v.contains(c)))));
    }
    assert_eq!(codes.len(), 5, "every reader's findings appeared along the edits: {codes:?}");
    let _ = std::fs::remove_dir_all(&base);
}

pub(super) fn watchdog(name: &str, after: std::time::Duration) -> Watchdog {
    let done = std::sync::Arc::new((std::sync::Mutex::new(false), std::sync::Condvar::new()));
    let seen = std::sync::Arc::clone(&done);
    let name = name.to_owned();
    std::thread::spawn(move || {
        let (lock, cv) = &*seen;
        let (finished, _) = cv.wait_timeout_while(lock.lock().unwrap(), after, |d| !*d).unwrap();
        if *finished {
            return;
        }
        let out = std::env::temp_dir().join(format!("rerail-watchdog-{name}-{}.txt", std::process::id()));
        let sampled = std::process::Command::new("sample").arg(std::process::id().to_string()).arg("3").arg("-file").arg(&out).output();
        eprintln!("watchdog {name}: still running after {after:?}; stacks in {} ({:?})", out.display(), sampled.map(|o| o.status));
    });
    Watchdog(done)
}

pub(super) struct Watchdog(std::sync::Arc<(std::sync::Mutex<bool>, std::sync::Condvar)>);

impl Drop for Watchdog {
    fn drop(&mut self) {
        let (lock, cv) = &*self.0;
        *lock.lock().unwrap_or_else(|e| e.into_inner()) = true;
        cv.notify_all();
    }
}

/// Decision 0077 §4: with no session, the cross part's strata are kept in the tape cache. A run over unchanged
/// files evaluates fewer strata than the first; an edit that changes no cross-file row leaves them clean too; an
/// edit that does derives what a run with an empty cache derives.
#[test]
fn cross_file_strata_are_kept_across_runs_in_the_tape_cache() {
    let marker = format!("# {:?}\n", std::time::SystemTime::now());
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("kept-strata");
    std::fs::create_dir_all(&dir).unwrap();
    let write = |file: &str, body: &str| std::fs::write(dir.join(file), format!("{marker}{body}")).unwrap();
    write("a.py", "def f():\n    pass\n");
    write("b.py", "from a import f\ndef g():\n    pass\n");
    write("c.py", "def h():\n    pass\n");
    let rule = dir.join("uses.rerail");
    std::fs::write(&rule, r#"
.decl def(n: node, q: symbol)
def(n, @dot(m, x)) :- kind(n, "function_definition"), field(n, "name", c), text(c, x), docof(n, d), doc(d, _, m).
.decl imp(n: node, q: symbol)
imp(n, @dot(m, x)) :- kind(n, "import_from_statement"), field(n, "module_name", mn), text(mn, m), field(n, "name", xn), text(xn, x).
.decl def_at(d: doc, q: symbol)
def_at(d, q) :- def(f, q), docof(f, d).
.decl imp_at(d: doc, q: symbol)
imp_at(d, q) :- imp(n, q), docof(n, d).
.decl uses(a: number, q: symbol) cross_file
uses(a, q) :- imp_at(a, q), def_at(_, q).
.decl used(q: symbol) staged
used(q) :- uses(_, q).
.decl unused(f: node)
unused(f) :- def(f, q), !used(q).
.output uses
.output unused
"#).unwrap();
    let text = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    let out = dir.join("out");
    let run = |store: &str| {
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join(store)));
        let report = super::run(&text, &dir, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
        let read = |rel: &str| crate::code_rule_dsl::logic::plan::output::shown(&out, rel).unwrap();
        (report.cross_kept, [read("uses"), read("unused")])
    };
    let (first, derived) = run("kept.sqlite");
    let (ran, all) = first.expect("a run with a tape cache keeps its cross-file strata");
    assert_eq!(ran, all, "the first run evaluates every stratum");
    let (again, rows) = run("kept.sqlite");
    assert_eq!(rows, derived);
    assert!(again.unwrap().0 < all, "unchanged: strata kept ({again:?} of {all})");
    // c's function returns: no cross-file row changes.
    write("c.py", "def h():\n    return 1\n");
    let (edited, rows) = run("kept.sqlite");
    assert_eq!(rows, derived);
    assert!(edited.unwrap().0 < all, "no cross-file row changed: strata kept ({edited:?} of {all})");
    // b no longer imports f: uses is empty, f unused; as a run with no kept strata derives.
    write("b.py", "def g():\n    pass\n");
    let (_, rows) = run("kept.sqlite");
    let (_, fresh) = run("fresh.sqlite");
    assert_eq!(rows, fresh);
    assert_ne!(rows, derived);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A `finding` of another shape than the findings form (`finding(key, n)`) is an output like any other, read where it
/// is held, not from a table nothing wrote ("no such table: finding" on internal_dead_code's `finding(category,
/// symbol, n)`). It is made in its node's own file (decision 0727 §3): `used`, a relation of names, is staged (0709)
/// with no `cross_file` declaration, which would keep it in the cross part and the finding's place with it.
#[test]
fn a_finding_of_three_columns_held_cross_file_is_read_where_it_is() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("finding3");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.py"), "def f():\n    pass\n").unwrap();
    std::fs::write(dir.join("b.py"), "from a import f\ndef g():\n    pass\n").unwrap();
    let rule = dir.join("finding.rerail");
    std::fs::write(&rule, r#"
.decl def(n: node, q: symbol)
def(n, @dot(m, x)) :- kind(n, "function_definition"), field(n, "name", c), text(c, x), docof(n, d), doc(d, _, m).
.decl imp(n: node, q: symbol)
imp(n, @dot(m, x)) :- kind(n, "import_from_statement"), field(n, "module_name", mn), text(mn, m), field(n, "name", xn), text(xn, x).
.decl def_at(d: doc, q: symbol)
def_at(d, q) :- def(f, q), docof(f, d).
.decl imp_at(d: doc, q: symbol)
imp_at(d, q) :- imp(n, q), docof(n, d).
// One file's import of another's function (decision 0729 rule 3), read by each file's findings.
.decl used(q: symbol) cross_file staged
used(q) :- imp_at(_, q), def_at(_, q).
.decl finding(category: symbol, q: symbol, n: node)
finding("unused", q, f) :- def(f, q), !used(q).
.output finding
"#).unwrap();
    let text = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    let out = dir.join("out");
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    super::run(&text, &dir, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    let rows = crate::code_rule_dsl::logic::plan::output::shown(&out, "finding").unwrap();
    let names: Vec<&str> = rows.iter().map(|row| row[1].as_str()).collect();
    assert!(rows.iter().all(|row| row.len() == 3 && row[0] == "unused"), "{rows:?}");
    assert!(names.iter().any(|q| q.ends_with("g")) && !names.iter().any(|q| q.ends_with(".f")), "g is unused, f is imported: {rows:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0434 §4, step 6: a run's parses are stored with their presences after them, each tape's home as one: a
/// tape read back from the store holds its document's kinds.
#[test]
fn a_runs_tapes_are_stored_with_their_presences() {
    let marker = format!("# {:?}\n", std::time::SystemTime::now());
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("stored-presences");
    std::fs::create_dir_all(&dir).unwrap();
    let bodies = [("a.py", "def f():\n    pass\n"), ("b.py", "class B:\n    x = 1\n"), ("c.py", "print(1)\n")];
    for (file, body) in bodies {
        std::fs::write(dir.join(file), format!("{marker}{body}")).unwrap();
    }
    let rule = ".decl f(n: node)\nf(n) :- kind(n, \"function_definition\").\n.output f\n";
    let out = dir.join("out");
    let store = dir.join("stored.sqlite");
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(store.clone()));
    super::run(rule, &dir, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = None);
    let cache = crate::content_store::ContentStore::open(&store).unwrap();
    let python = crate::code_rule_dsl::language::dialect_by_label("python").unwrap();
    let tag = i64::from(crate::code_rule_dsl::language::tape_tag(python).unwrap());
    let (gv, fv) = (crate::code_rule_dsl::build_ids::grammar_version(), i64::from(crate::code_rule_dsl::tape::formats::stored_version()));
    // The kind of a `function_definition` node.
    let function = ast_grep_language::LanguageExt::get_ts_language(&python).id_for_node_kind("function_definition", true);
    for (file, body) in bodies {
        let source = cache.source_by_hash(crate::content_store::HashKey::sha256(format!("{marker}{body}").as_bytes())).unwrap().expect("the source, stored");
        let frame = cache.tape_frames_for(&[source], tag, gv, fv).unwrap().remove(0).unwrap_or_else(|| panic!("{file}'s tape, stored"));
        let bytes = frame.bytes().unwrap();
        let presence = crate::code_rule_dsl::tape::stored_presence(&bytes, tag as u8).unwrap_or_else(|| panic!("{file}'s presence, stored with its tape"));
        assert_eq!(presence.has_kind(u32::MAX, function), body.starts_with("def"), "{file}: its document's kinds");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The cone of requests is kept like any relation (t33 K1, K3): its stratum that asks for directories, files and
/// loads and answers them inside its fixpoint is clean while what it reads and its answers are as they were. An
/// edit that changes neither evaluates none of the cone; a new import, or a library file whose own imports
/// change, runs it, and the documents loaded are those a run with nothing kept loads.
#[test]
fn the_cone_of_requests_is_kept_while_its_reads_and_answers_are() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("cone-kept");
    let _ = std::fs::remove_dir_all(&dir);
    let (ws, lib) = (dir.join("ws"), dir.join("ts/stdlib"));
    std::fs::create_dir_all(&ws).unwrap();
    std::fs::create_dir_all(&lib).unwrap();
    std::fs::write(lib.join("VERSIONS"), "builtins: 3.0-\na: 3.0-\nb: 3.0-\nc: 3.0-\n").unwrap();
    std::fs::write(lib.join("builtins.pyi"), "class object: ...\n").unwrap();
    for m in ["a", "b", "c"] {
        std::fs::write(lib.join(format!("{m}.pyi")), format!("def {m}() -> None: ...\n")).unwrap();
    }
    std::fs::write(ws.join("rerail.env"), "python.typeshed = ../ts\n").unwrap();
    std::fs::write(ws.join("main.py"), "import a\n").unwrap();
    let rule = dir.join("p.rerail");
    std::fs::write(&rule, "#include \"python/modules.rerail\"\n.decl n_loaded(p: symbol) cross_file\nn_loaded(p) :- loaded(p, _, _).\n.output n_loaded\n").unwrap();
    let text = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    let out = dir.join("out");
    let run = |store: &str| {
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join(store)));
        let report = super::run(&text, &ws, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
        // Each loaded document's file name.
        let outputs = crate::code_rule_dsl::logic::plan::output::Outputs::open(&out).unwrap();
        let mut loaded: Vec<String> = outputs.rows("n_loaded").iter().map(|r| std::path::Path::new(r.get(0).text().expect("a path")).file_name().unwrap().to_string_lossy().into_owned()).collect();
        drop(outputs);
        loaded.sort();
        (report.cone_kept.expect("a run with a tape cache keeps its cone's strata"), loaded)
    };
    let ((ran, all), first) = run("kept.sqlite");
    // The first run evaluates the cone's strata that phase 1 did not: phase 1 (`sources.rerail`) resolves the same
    // imports first, and a relation is kept under its identity, not its program's (decision 0103).
    assert!(ran > 0 && ran <= all, "the first run evaluates the cone ({ran} of {all} strata)");
    assert_eq!(first, ["a.pyi", "builtins.pyi"]);
    // A comment: the cone reads nothing new, and its answers are as they were.
    std::fs::write(ws.join("main.py"), "import a\n# a note\n").unwrap();
    let ((ran, all), same) = run("kept.sqlite");
    assert_eq!((ran, &same), (0, &first), "an edit that changes no read and no answer evaluates none of the cone (of {all})");
    // A new import: a read changes, and the cone runs.
    std::fs::write(ws.join("main.py"), "import a\nimport b\n# a note\n").unwrap();
    let ((ran, _), grown) = run("kept.sqlite");
    assert!(ran > 0, "a new import runs the cone");
    assert_eq!(grown, run("fresh-1.sqlite").1, "the documents loaded are those a run with nothing kept loads");
    assert_eq!(grown, ["a.pyi", "b.pyi", "builtins.pyi"]);
    // A library file's own import: the answer to its load changes, and the cone runs.
    std::fs::write(lib.join("b.pyi"), "import c\ndef b() -> None: ...\n").unwrap();
    let ((ran, _), deeper) = run("kept.sqlite");
    assert!(ran > 0, "a loaded document's change is a changed answer: the cone runs");
    assert_eq!(deeper, ["a.pyi", "b.pyi", "builtins.pyi", "c.pyi"]);
    assert_eq!(deeper, run("fresh-2.sqlite").1);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The cone's strata are kept for every root (`kept_strata::cone_space_shared`, unless `RERAIL_CONE_SPACE=root`): a
/// corpus's first run finds clean the strata another corpus's run over the same libraries kept, and loads what a run
/// with nothing kept loads.
#[test]
fn a_corpus_first_run_reads_the_cone_strata_another_root_kept() {
    if std::env::var("RERAIL_CONE_SPACE").is_ok_and(|v| v == "root") {
        return;
    }
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("cone-shared");
    let _ = std::fs::remove_dir_all(&dir);
    let (a, b) = (dir.join("a"), dir.join("b"));
    std::fs::create_dir_all(&a).unwrap();
    std::fs::create_dir_all(&b).unwrap();
    std::fs::write(a.join("main.py"), "import os\n").unwrap();
    std::fs::write(b.join("tool.py"), "import os\nx = 1\n").unwrap();
    let rule = dir.join("p.rerail");
    std::fs::write(&rule, "#include \"python/modules.rerail\"\n.decl n_loaded(p: symbol) cross_file\nn_loaded(p) :- loaded(p, _, _).\n.output n_loaded\n").unwrap();
    let text = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    let out = dir.join("out");
    let run = |root: &std::path::Path, store: &str| {
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join(store)));
        let report = super::run(&text, root, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
        let mut loaded = crate::code_rule_dsl::logic::plan::output::shown(&out, "n_loaded").unwrap();
        loaded.sort();
        (report.cone_kept, loaded)
    };
    run(&a, "kept.sqlite");
    let (kept, loaded) = run(&b, "kept.sqlite");
    let (evaluated, of) = kept.expect("a run with a store keeps its cone");
    assert!(evaluated < of, "b's first run evaluates only the strata a's left unclean: {evaluated} of {of}");
    assert_eq!(loaded, run(&b, "fresh.sqlite").1, "b's loads are a run's with nothing kept");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0145: the cone run as rounds from the last run's final round finds what the gated fixpoint over
/// nothing kept finds, edit after edit: a new import, a library's own import, an import taken away (its load is
/// not asked again), and a library file that goes.
#[test]
fn the_cone_maintained_by_rounds_loads_what_a_fresh_cone_loads() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("cone-rounds");
    let _ = std::fs::remove_dir_all(&dir);
    let (ws, lib) = (dir.join("ws"), dir.join("ts/stdlib"));
    std::fs::create_dir_all(ws.join("pkg")).unwrap();
    std::fs::create_dir_all(&lib).unwrap();
    std::fs::write(lib.join("VERSIONS"), "builtins: 3.0-\na: 3.0-\nb: 3.0-\nc: 3.0-\nd: 3.0-\n").unwrap();
    std::fs::write(lib.join("builtins.pyi"), "class object: ...\n").unwrap();
    for m in ["a", "b", "c", "d"] {
        std::fs::write(lib.join(format!("{m}.pyi")), format!("def {m}() -> None: ...\n")).unwrap();
    }
    std::fs::write(ws.join("rerail.env"), "python.typeshed = ../ts\n").unwrap();
    std::fs::write(ws.join("main.py"), "import a\nimport pkg.m\n").unwrap();
    std::fs::write(ws.join("pkg/__init__.py"), "").unwrap();
    std::fs::write(ws.join("pkg/m.py"), "import b\n").unwrap();
    let rule = dir.join("p.rerail");
    std::fs::write(&rule, "#include \"python/modules.rerail\"\n.decl n_loaded(p: symbol) cross_file\nn_loaded(p) :- loaded(p, _, _).\n.output n_loaded\n").unwrap();
    let text = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    let out = dir.join("out");
    let fresh = std::cell::Cell::new(0);
    let run = |store: &str| {
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join(store)));
        let report = super::run(&text, &ws, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
        // Each loaded document's file name.
        let outputs = crate::code_rule_dsl::logic::plan::output::Outputs::open(&out).unwrap();
        let mut loaded: Vec<String> = outputs.rows("n_loaded").iter().map(|r| std::path::Path::new(r.get(0).text().expect("a path")).file_name().unwrap().to_string_lossy().into_owned()).collect();
        drop(outputs);
        loaded.sort();
        (report.cone_rounds, loaded)
    };
    // The edits below, each a state checked against a fresh run's in the full tier, the last in every tier (`fresh_tier`).
    const EDITS: usize = 5;
    let both = |what: &str, want: &[&str]| {
        let (rounds, kept) = run("kept.sqlite");
        fresh.set(fresh.get() + 1);
        if super::fresh_tier::compared(fresh.get() - 1, EDITS) {
            let (none, again) = run(&format!("fresh-{}.sqlite", fresh.get()));
            assert_eq!(none, 0, "{what}: a run with nothing kept runs the fixpoint");
            assert_eq!(kept, again, "{what}: rounds load what the fixpoint loads");
        }
        assert!(rounds > 0, "{what}: the kept run runs rounds");
        assert_eq!(kept, want, "{what}");
    };
    assert_eq!(run("kept.sqlite"), (0, vec!["a.pyi".to_owned(), "b.pyi".to_owned(), "builtins.pyi".to_owned()]), "the first run is the fixpoint");
    std::fs::write(ws.join("main.py"), "import a\nimport pkg.m\nimport c\n").unwrap();
    both("a new import", &["a.pyi", "b.pyi", "builtins.pyi", "c.pyi"]);
    std::fs::write(lib.join("c.pyi"), "import d\ndef c() -> None: ...\n").unwrap();
    both("a library's own import", &["a.pyi", "b.pyi", "builtins.pyi", "c.pyi", "d.pyi"]);
    std::fs::write(ws.join("pkg/m.py"), "x = 1\n").unwrap();
    both("an import taken away", &["a.pyi", "builtins.pyi", "c.pyi", "d.pyi"]);
    std::fs::remove_file(lib.join("d.pyi")).unwrap();
    both("a library file gone", &["a.pyi", "builtins.pyi", "c.pyi"]);
    // The workspace's own module now: the library it shadowed was loaded from the last run's gates, and is taken
    // back (decision 0145).
    std::fs::write(ws.join("c.py"), "x = 2\n").unwrap();
    both("a library shadowed by the workspace's module", &["a.pyi", "builtins.pyi"]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Q224: a run whose loaded document's chunk fails ends with that chunk's error, not waits. Two loads here, one from
/// a file's lines and one from a directory's entries. The hang needed a second load posted ahead and answered after
/// the first's error (the full shape on Metal, 3 of 13 runs); this program's cone does not post them so, and the test
/// passes without `Builder::next`'s stopped check too: it keeps the error's way out, not that order.
#[test]
fn a_load_whose_chunk_fails_ends_the_run_with_its_error() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("load-fails");
    let _ = std::fs::remove_dir_all(&dir);
    let (ws, lib) = (dir.join("ws"), dir.join("lib"));
    std::fs::create_dir_all(&ws).unwrap();
    std::fs::create_dir_all(&lib).unwrap();
    let (fails, other) = (lib.join(super::FAILS_ITS_CHUNK), lib.join("b.pyi"));
    std::fs::write(&fails, "def f() -> None: ...\n").unwrap();
    std::fs::write(&other, "def b() -> None: ...\n").unwrap();
    std::fs::write(ws.join("rerail.env"), "test.libraries = ../lib\n").unwrap();
    std::fs::write(ws.join("main.py"), "x = 1\n").unwrap();
    std::fs::write(ws.join("later.txt"), format!("{}\n", fails.display())).unwrap();
    let rule = dir.join("p.rerail");
    std::fs::write(&rule, format!(
        "#include \"core.rerail\"\nload(p, \"f\", \"python\") :- file_line(\"later.txt\", 1, p).\nload(p, \"b\", \"python\") :- dir_entry(\"{lib}\", \"b.pyi\", 0), p = cat(\"{lib}\", \"/b.pyi\").\n.decl n_loaded(p: symbol) cross_file\nn_loaded(p) :- loaded(p, _, _).\n.output n_loaded\n",
        // Spelled with `/` in the rule's string literal, where `\` would start an escape (Windows takes either).
        lib = lib.display().to_string().replace('\\', "/")
    )).unwrap();
    let text = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    let (out, store) = (dir.join("out"), dir.join("store.sqlite"));
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(store));
        let r = super::run(&text, &ws, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18);
        let _ = tx.send(r.err().map(|e| e.to_string()));
    });
    let err = rx.recv_timeout(std::time::Duration::from_secs(120)).expect("the run ends, not waits for ever");
    let err = err.expect("the run fails");
    assert!(err.contains(super::FAILS_ITS_CHUNK), "the run ends with the chunk's error: {err}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0327, mode (b): a translation unit's answer is kept while the files it read are unchanged. An edit to a
/// header asks again for the units that read it, and for no other; a header made where a unit's search looked first
/// is one it read (its path was looked at). The outputs are those of a run with nothing kept. The workspace is
/// reached through a symbolic link: a unit's reads are kept under their canonical names, and the edit is named
/// under the workspace's as given too (`Observer::changed_since`), as where the temporary directory is a link (macOS's
/// `/var`).
#[test]
fn a_header_edit_asks_again_only_for_the_units_that_read_it() {
    crate::install_store_functions();
    let _store = watched_store();
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("c-units-kept");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("real/sys")).unwrap();
    let ws = dir.join("ws");
    #[cfg(unix)]
    std::os::unix::fs::symlink(dir.join("real"), &ws).unwrap();
    #[cfg(not(unix))]
    let ws = dir.join("real");
    std::fs::write(ws.join("one.c"), "#include \"h.h\"\nint one = H;\n").unwrap();
    std::fs::write(ws.join("two.c"), "#include <g.h>\nint two = G;\n").unwrap();
    std::fs::write(ws.join("three.c"), "int three;\n").unwrap();
    std::fs::write(ws.join("h.h"), "#define H 1\n").unwrap();
    std::fs::write(ws.join("sys/g.h"), "#define G 2\n").unwrap();
    let rule = dir.join("p.rerail");
    std::fs::write(&rule, r#"
.language c
#include "c/preprocess.rerail"
.decl c_file(d: doc, p: symbol) staged  // each file's own, named by its document: `c_tu` is staged (RR326)
c_file(d, p) :- kind(n, "translation_unit"), docof(n, d), doc(d, p, _).
c_lang("c", "c", "gnu17").
c_include_dir("c", 0, "sys", "angle").
c_tu(p, "c") :- c_file(_, p).
.decl entered(t: symbol, p: symbol) cross_file
entered(t, p) :- c_pp_included(t, _, _, _, p, _).
.decl uses(t: symbol, name: symbol, at: symbol) cross_file
uses(t, n, p) :- c_pp_expansion(t, _, _, n, p, _, _, _, _).
.decl active(t: symbol, p: symbol, end: number) cross_file
active(t, p, e) :- c_pp_active(t, _, p, _, e).
.output entered, uses, active
"#).unwrap();
    let text = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    let out = dir.join("out");
    let run = |store: &str| {
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join(store)));
        let report = super::run(&text, &ws, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
        let mut asked: Vec<String> = report.language_asked.iter().filter(|(r, _)| r == "c_pp_tu_req").map(|(_, k)| std::path::Path::new(k).file_name().unwrap().to_string_lossy().into_owned()).collect();
        asked.sort();
        let shown = ["entered", "uses", "active"].map(|r| crate::code_rule_dsl::logic::plan::output::shown(&out, r).unwrap());
        (asked, shown)
    };
    let (asked, first) = run("kept.sqlite");
    assert_eq!(asked, ["one.c", "three.c", "two.c"], "the first run asks for every unit");
    std::fs::write(ws.join("h.h"), "#define H 3\n#define K 4\n").unwrap();
    let (asked, edited) = run("kept.sqlite");
    assert_eq!(asked, ["one.c"], "an edit to h.h asks again for the unit that read it alone");
    assert_eq!(edited, run("fresh-1.sqlite").1, "the kept answers are a fresh run's");
    // `<g.h>` searches the search path alone, not the includer's directory: a `g.h` made there is no file a unit
    // looked at.
    std::fs::write(ws.join("g.h"), "#define G 5\n").unwrap();
    let (asked, _) = run("kept.sqlite");
    assert_eq!(asked, Vec::<String>::new(), "a file no unit looked at asks for none");
    std::fs::write(ws.join("sys/g.h"), "#define G 6\n").unwrap();
    let (asked, last) = run("kept.sqlite");
    assert_eq!(asked, ["two.c"]);
    assert_eq!(last, run("fresh-2.sqlite").1);
    assert_ne!(first, last);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The strata a run maintained from their deltas: its program's cross-file part's, and its stages'. A cross-file
/// relation of names a per-file rule reads is staged before the program (decision 0709), its rows the stage's cross
/// part's, so a program of `used(q) :- uses(_, q)` maintains them there.
fn maintained_with_stages(report: &super::Report) -> usize {
    with_stages(report).map(|r| r.cross_maintained.0).sum()
}

/// A run's report and its stages' (`maintained_with_stages`).
fn with_stages(report: &super::Report) -> impl Iterator<Item = &super::Report> {
    let staged = report.phase_runs.iter().filter(|p| p.name.starts_with(crate::code_rule_dsl::logic::plan::phased::STAGE));
    std::iter::once(report).chain(staged.map(|p| &p.report))
}

/// The strata a run's cross parts and its stages' kept and ran (`cross_kept`, summed), and of those maintained
/// (`cross_maintained`, summed): a finding reads a relation of names staged before the program (decision 0727), so the
/// strata it is derived from are the stage's.
fn kept_with_stages(report: &super::Report) -> (Option<(usize, usize)>, (usize, usize, usize)) {
    let kept = with_stages(report).filter_map(|r| r.cross_kept).reduce(|a, b| (a.0 + b.0, a.1 + b.1));
    let maintained = with_stages(report).fold((0, 0, 0), |a, r| (a.0 + r.cross_maintained.0, a.1 + r.cross_maintained.1, a.2 + r.cross_maintained.2));
    (kept, maintained)
}

/// t32 4.1: a new process maintains its cross-file part from the rows the last process kept, as a session does.
/// After an edit that changes a cross-file row, a changed stratum is maintained from its deltas, not derived
/// again, and the outputs are a run's with an empty store.
#[test]
fn a_new_process_maintains_the_cross_file_part_from_the_kept_rows() {
    let marker = format!("# {:?}\n", std::time::SystemTime::now());
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("kept-part");
    std::fs::create_dir_all(&dir).unwrap();
    let write = |file: &str, body: &str| std::fs::write(dir.join(file), format!("{marker}{body}")).unwrap();
    write("a.py", "def f():\n    pass\ndef k():\n    pass\n");
    write("b.py", "from a import f\ndef g():\n    pass\n");
    write("c.py", "from a import k\ndef h():\n    pass\n");
    let rule = dir.join("uses.rerail");
    std::fs::write(&rule, r#"
.decl def(n: node, q: symbol)
def(n, @dot(m, x)) :- kind(n, "function_definition"), field(n, "name", c), text(c, x), docof(n, d), doc(d, _, m).
.decl imp(n: node, q: symbol)
imp(n, @dot(m, x)) :- kind(n, "import_from_statement"), field(n, "module_name", mn), text(mn, m), field(n, "name", xn), text(xn, x).
.decl def_at(d: doc, q: symbol)
def_at(d, q) :- def(f, q), docof(f, d).
.decl imp_at(d: doc, q: symbol)
imp_at(d, q) :- imp(n, q), docof(n, d).
.decl uses(a: number, q: symbol) cross_file
uses(a, q) :- imp_at(a, q), def_at(_, q).
.decl used(q: symbol) staged
used(q) :- uses(_, q).
.decl unused(f: node)
unused(f) :- def(f, q), !used(q).
.output unused
"#).unwrap();
    let text = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    let out = dir.join("out");
    let run = |store: &str| {
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join(store)));
        let report = super::run(&text, &dir, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
        (maintained_with_stages(&report), crate::code_rule_dsl::logic::plan::output::shown(&out, "unused").unwrap())
    };
    let (cold, derived) = run("kept.sqlite");
    assert_eq!(cold, 0, "nothing kept: every stratum derived");
    // c no longer imports k: k is unused; uses and used are maintained from their deltas.
    write("c.py", "def h():\n    pass\n");
    let (maintained, rows) = run("kept.sqlite");
    let (_, fresh) = run("fresh.sqlite");
    assert_eq!(rows, fresh);
    assert_ne!(rows, derived);
    assert!(maintained > 0, "a changed stratum maintained from the kept rows ({maintained})");
    // And back: the next process maintains from what this one kept.
    write("c.py", "from a import k\ndef h():\n    pass\n");
    let (again, rows) = run("kept.sqlite");
    assert_eq!(rows, derived);
    assert!(again > 0);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0123: an edit's cross part asks no statistics for lines whose kept plans it takes as they are, and makes
/// none late. On callreal (291 files) each edit asked them for about 192 lines: the maintain mode's seed lines,
/// which it never plans, and lines whose kept plan was the store's, not yet the run's ("no kept plan"); and 69
/// were made late, a line at a time, for the mode's own lines. The plans stored hold each run line's work
/// (`plans_to_store` panics where one does not).
#[test]
fn an_edits_cross_part_asks_no_statistics_for_the_plans_it_keeps() {
    let marker = format!("# {:?}\n", std::time::SystemTime::now());
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("edit-statistics");
    std::fs::create_dir_all(&dir).unwrap();
    let write = |file: &str, body: &str| std::fs::write(dir.join(file), format!("{marker}{body}")).unwrap();
    write("a.py", "def f():\n    pass\ndef k():\n    pass\n");
    write("b.py", "from a import f\ndef g():\n    pass\n");
    write("c.py", "from a import k\ndef h():\n    pass\n");
    let rule = dir.join("uses.rerail");
    std::fs::write(&rule, r#"
.decl def(n: node, q: symbol)
def(n, @dot(m, x)) :- kind(n, "function_definition"), field(n, "name", c), text(c, x), docof(n, d), doc(d, _, m).
.decl imp(n: node, q: symbol)
imp(n, @dot(m, x)) :- kind(n, "import_from_statement"), field(n, "module_name", mn), text(mn, m), field(n, "name", xn), text(xn, x).
.decl def_at(d: doc, q: symbol)
def_at(d, q) :- def(f, q), docof(f, d).
.decl imp_at(d: doc, q: symbol)
imp_at(d, q) :- imp(n, q), docof(n, d).
.decl uses(a: number, q: symbol) cross_file
uses(a, q) :- imp_at(a, q), def_at(_, q).
.decl used(q: symbol) staged
used(q) :- uses(_, q).
.decl unused(f: node)
unused(f) :- def(f, q), !used(q).
.output unused
"#).unwrap();
    let text = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    let out = dir.join("out");
    let run = || {
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("kept.sqlite")));
        // The run's own scope, held here: its counts are the run's (decision 0442), read before it ends.
        let _run = crate::code_rule_dsl::logic::run::scope(crate::code_rule_dsl::logic::native::width::Settings::from_env);
        let report = super::run(&text, &dir, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
        let counts = crate::code_rule_dsl::logic::plan::run_counts();
        let [_, batched, late] = counts.statistics.each_ref().map(|c| c.load(std::sync::atomic::Ordering::Relaxed));
        // The cross part is `used`'s stage's (`uses` below it, decision 0729 rule 4): summed with the stages'.
        (maintained_with_stages(&report), batched, late)
    };
    run();
    // Two edits and back: the second and third take the plans the one before kept.
    for (i, body) in ["def h():\n    pass\n", "from a import k\ndef h():\n    pass\n", "def h():\n    pass\n"].into_iter().enumerate() {
        write("c.py", body);
        let (maintained, batched, late) = run();
        assert!(maintained > 0, "edit {i}: maintained from the kept rows");
        if i > 0 {
            assert_eq!((batched, late), (0, 0), "edit {i}: statistics asked in batches, and made late");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0173 (t36 item 7): a maintained run reads its programs as versions, in place: there is no tree form to
/// decode one into (`front::tests::no_tree_program_comes_back`). The outputs are a run's with an empty store.
#[test]
fn a_maintained_run_decodes_and_copies_no_tree() {
    // Its runs compare with each other: the switches held over all of them (`switches::reading`), or a test setting
    // its own on another thread (`RERAIL_INLINE_ONLY`, `RERAIL_CROSS_MEMO`) gave one run a mode another had not. Its
    // child processes take them as they start.
    let _switches = super::switches::reading();
    let marker = format!("# {:?}\n", std::time::SystemTime::now());
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("no-trees");
    std::fs::create_dir_all(&dir).unwrap();
    let write = |file: &str, body: &str| std::fs::write(dir.join(file), format!("{marker}{body}")).unwrap();
    write("a.py", "def f():\n    pass\ndef k():\n    pass\n");
    write("b.py", "from a import f\ndef g():\n    pass\n");
    write("c.py", "from a import k\ndef h():\n    pass\n");
    let rule = dir.join("uses.rerail");
    std::fs::write(&rule, r#"
.decl def(n: node, q: symbol)
def(n, @dot(m, x)) :- kind(n, "function_definition"), field(n, "name", c), text(c, x), docof(n, d), doc(d, _, m).
.decl imp(n: node, q: symbol)
imp(n, @dot(m, x)) :- kind(n, "import_from_statement"), field(n, "module_name", mn), text(mn, m), field(n, "name", xn), text(xn, x).
.decl def_at(d: doc, q: symbol)
def_at(d, q) :- def(f, q), docof(f, d).
.decl imp_at(d: doc, q: symbol)
imp_at(d, q) :- imp(n, q), docof(n, d).
.decl uses(a: number, q: symbol) cross_file
uses(a, q) :- imp_at(a, q), def_at(_, q).
.decl used(q: symbol) staged
used(q) :- uses(_, q).
.decl unused(f: node)
unused(f) :- def(f, q), !used(q).
.output unused
"#).unwrap();
    let text = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    let out = dir.join("out");
    let run = |store: &str| {
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join(store)));
        let report = super::run(&text, &dir, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
        (maintained_with_stages(&report), crate::code_rule_dsl::logic::plan::output::shown(&out, "unused").unwrap())
    };
    run("kept.sqlite");
    write("c.py", "def h():\n    pass\n");
    let (maintained, rows) = run("kept.sqlite");
    let (_, fresh) = run("fresh.sqlite");
    assert_eq!(rows, fresh);
    assert!(maintained > 0, "a changed stratum maintained from the kept rows ({maintained})");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0101 §3: a maintained stratum's pieces run as one component per level, ordered by unit gates (each
/// negation of a piece, `used__minus :- used__del, !used__ins`, reads it once it is whole); a stratum the
/// evaluator's maintain mode takes (decision 0364) is one component with no pieces. Edits that remove, add and move
/// imports delete, insert and derive again; after each, the outputs are a run's with an empty store, under the
/// device's binding too.
#[test]
fn a_maintained_strata_pieces_run_as_one_component() {
    // The counts are the run's (decision 0442): the test holds the run they are read in, which each run joins.
    let _run = crate::code_rule_dsl::logic::run::scope(crate::code_rule_dsl::logic::native::width::Settings::from_env);
    let marker = format!("# {:?}\n", std::time::SystemTime::now());
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("together");
    std::fs::create_dir_all(&dir).unwrap();
    let write = |file: &str, body: &str| std::fs::write(dir.join(file), format!("{marker}{body}")).unwrap();
    write("a.py", "def f():\n    pass\ndef k():\n    pass\n");
    write("b.py", "from a import f\ndef g():\n    pass\n");
    write("c.py", "from a import k\ndef h():\n    pass\n");
    let rule = dir.join("uses.rerail");
    std::fs::write(&rule, r#"
.decl def(n: node, q: symbol)
def(n, @dot(m, x)) :- kind(n, "function_definition"), field(n, "name", c), text(c, x), docof(n, d), doc(d, _, m).
.decl imp(n: node, q: symbol)
imp(n, @dot(m, x)) :- kind(n, "import_from_statement"), field(n, "module_name", mn), text(mn, m), field(n, "name", xn), text(xn, x).
.decl def_at(d: doc, q: symbol)
def_at(d, q) :- def(f, q), docof(f, d).
.decl imp_at(d: doc, q: symbol)
imp_at(d, q) :- imp(n, q), docof(n, d).
.decl uses(a: number, q: symbol) cross_file
uses(a, q) :- imp_at(a, q), def_at(_, q).
.decl used(q: symbol) staged
used(q) :- uses(_, q).
.decl unused(f: node)
unused(f) :- def(f, q), !used(q).
.decl lone(f: node)
lone(f) :- unused(f), def(f, q), !used(q), !imp_at(_, q).
.output unused
.output lone
"#).unwrap();
    let text = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    let out = dir.join("out");
    use crate::code_rule_dsl::typing::file_local::Binding;
    let run_on = |store: &str, binding: Binding| {
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join(store)));
        // The run's own scope, held here: the maintain mode's count is the run's (decision 0442), read before it ends.
        let _run = crate::code_rule_dsl::logic::run::scope(crate::code_rule_dsl::logic::native::width::Settings::from_env);
        let moded = crate::code_rule_dsl::logic::plan::mode_strata();
        let report = super::run(&text, &dir, None, &out, "program", binding, 1 << 18).unwrap();
        let rows = ["unused", "lone"].map(|r| crate::code_rule_dsl::logic::plan::output::shown(&out, r).unwrap());
        // A stratum the evaluator's maintain mode takes (decision 0364) has no pieces: it is one component.
        (maintained_with_stages(&report), rows, (crate::code_rule_dsl::logic::plan::mode_strata() - moded) as usize)
    };
    let run = |store: &str| run_on(store, Binding::Cpu);
    run("kept.sqlite");
    let mut together = 0;
    let edits = [
        ("c.py", "def h():\n    pass\n"),
        ("b.py", "from a import f\nfrom a import k\ndef g():\n    pass\n"),
        ("c.py", "from b import g\ndef h():\n    pass\n"),
        ("b.py", "def g():\n    pass\n"),
    ];
    let n = edits.len();
    for (i, (file, body)) in edits.into_iter().enumerate() {
        write(file, body);
        let (maintained, rows, pieces) = run("kept.sqlite");
        together += pieces;
        if super::fresh_tier::compared(i, n) {
            let (_, fresh, _) = run(&format!("fresh{i}.sqlite"));
            assert_eq!(rows, fresh, "after edit {i} ({file})");
        }
        assert!(maintained > 0, "edit {i}: a changed stratum maintained from the kept rows");
    }
    assert!(together > 0, "a stratum's pieces ran together, or the maintain mode ran it as one component");
    // Under the device's binding the pieces stay apart: the device takes no gates. The outputs are the same.
    write("c.py", "from a import k\ndef h():\n    pass\n");
    let (maintained, rows, pieces) = run_on("kept.sqlite", Binding::Metal);
    let (_, fresh, _) = run("fresh-metal.sqlite");
    assert_eq!(rows, fresh, "under the device's binding");
    assert!(maintained > 0, "under the device's binding: maintained");
    let _ = pieces;
    let _ = std::fs::remove_dir_all(&dir);
}

/// A recursive stratum is maintained by levels (decision 0090) though one relation's cycle is closed only by a rule
/// over a relation with no rows: the cold run leaves that rule out, but every relation of the stratum keeps its rows'
/// levels, so the next run finds them all. (At O125, `garg` and `gcall` closed their cycle through `tmap`, empty,
/// and their stratum of 61 relations was maintained by delete-and-rederive.) The next run is a new process's, so
/// the levels come back from the store's frames. The outputs are a run's with an empty store.
#[test]
fn a_cycle_closed_by_an_empty_relation_still_keeps_levels() {
    let marker = format!("# {:?}\n", std::time::SystemTime::now());
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("levels-kept");
    std::fs::create_dir_all(&dir).unwrap();
    let write = |file: &str, body: &str| std::fs::write(dir.join(file), format!("{marker}{body}")).unwrap();
    write("a.py", "def f():\n    pass\ndef k():\n    pass\n");
    write("b.py", "from a import f\ndef g():\n    pass\n");
    write("c.py", "from b import g\ndef h():\n    pass\n");
    let rule = dir.join("reach.rerail");
    std::fs::write(&rule, r#"
.decl def(n: node, q: symbol)
def(n, @dot(m, x)) :- kind(n, "function_definition"), field(n, "name", c), text(c, x), docof(n, d), doc(d, _, m).
.decl imp(n: node, q: symbol)
imp(n, @dot(m, x)) :- kind(n, "import_from_statement"), field(n, "module_name", mn), text(mn, m), field(n, "name", xn), text(xn, x).
.decl def_at(d: doc, q: symbol)
def_at(d, q) :- def(f, q), docof(f, d).
.decl imp_at(d: doc, q: symbol)
imp_at(d, q) :- imp(n, q), docof(n, d).
.decl uses(a: number, q: symbol) cross_file
uses(a, q) :- imp_at(a, q), def_at(_, q).
.decl never(d: doc)
never(d) :- kind(n, "no_such_kind"), docof(n, d).
.decl reach(a: number, b: number) cross_file
reach(a, b) :- uses(a, q), def_at(b, q).
reach(a, c) :- reach(a, b), uses(b, q), def_at(c, q).
.decl side(a: number) cross_file
side(a) :- reach(a, _).
reach(a, a) :- side(a), never(a).
.output reach
.output side
"#).unwrap();
    let text = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    let out = dir.join("out");
    let run = |store: &str| {
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join(store)));
        let before = super::maintain::strata_by_levels();
        let report = super::run(&text, &dir, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
        let rows = ["reach", "side"].map(|r| crate::code_rule_dsl::logic::plan::output::shown(&out, r).unwrap());
        (report.cross_maintained, rows, super::maintain::strata_by_levels() - before)
    };
    run("kept.sqlite");
    write("b.py", "from a import f\nfrom a import k\ndef g():\n    pass\n");
    let ((maintained, recursive, _), rows, by_levels) = run("kept.sqlite");
    let (_, fresh, _) = run("fresh.sqlite");
    assert_eq!(rows, fresh);
    assert!(maintained > 0 && recursive > 0, "the recursive stratum is maintained ({maintained}, {recursive})");
    assert!(by_levels > 0, "and by levels: `side` kept its rows' levels");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0364: the evaluator's maintain mode keeps an aggregate by its groups and a rule whose head computes a
/// term. `fanout` counts each definition's users, grouped by the definition; `most` is the largest count, over no
/// group; `named` computes its head. Each edit's run starts from the last run's rows. Its outputs are those of a run
/// with an empty store, and the mode maintained strata (none derived again by a form).
#[test]
fn the_maintain_mode_keeps_aggregates_by_their_groups_and_computed_heads() {
    // The counts are the run's (decision 0442): the test holds the run they are read in, which each run joins.
    let _run = crate::code_rule_dsl::logic::run::scope(crate::code_rule_dsl::logic::native::width::Settings::from_env);
    let marker = format!("# {:?}\n", std::time::SystemTime::now());
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("mode-aggregates");
    std::fs::create_dir_all(&dir).unwrap();
    let write = |file: &str, body: &str| std::fs::write(dir.join(file), format!("{marker}{body}")).unwrap();
    write("a.py", "def f():\n    pass\ndef k():\n    pass\n");
    write("b.py", "from a import f\ndef g():\n    pass\n");
    write("c.py", "from a import f\nfrom b import g\ndef h():\n    pass\n");
    let rule = dir.join("agg.rerail");
    std::fs::write(&rule, r#"
.decl def(n: node, q: symbol)
def(n, @dot(m, x)) :- kind(n, "function_definition"), field(n, "name", c), text(c, x), docof(n, d), doc(d, _, m).
.decl imp(n: node, q: symbol)
imp(n, @dot(m, x)) :- kind(n, "import_from_statement"), field(n, "module_name", mn), text(mn, m), field(n, "name", xn), text(xn, x).
.decl def_at(d: doc, q: symbol)
def_at(d, q) :- def(f, q), docof(f, d).
.decl imp_at(d: doc, q: symbol)
imp_at(d, q) :- imp(n, q), docof(n, d).
.decl uses(a: number, q: symbol) cross_file
uses(a, q) :- imp_at(a, q), def_at(_, q).
.decl fanout(q: symbol, n: number) cross_file
fanout(q, n) :- def_at(_, q), n = count : { uses(_, q) }.
.decl most(m: number) cross_file
most(m) :- fanout(_, _), m = max x : { fanout(_, x) }.
.decl named(n: node, q: symbol)
.decl uses_mod(ma: symbol, q: symbol) staged
.decl mod_doc(d: doc, m: symbol)
mod_doc(d, m) :- doc(d, _, m).
uses_mod(ma, q) :- uses(a, q), mod_doc(a, ma).
named(n, @dot(q, q)) :- imp(n, q), docof(n, a), doc(a, _, ma), uses_mod(ma, q).
.output fanout
.output most
.output named
"#).unwrap();
    let text = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    let out = dir.join("out");
    let run = |store: &str| {
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join(store)));
        // The run's own scope, held here: the maintain mode's count is the run's (decision 0442), read before it ends.
        let _run = crate::code_rule_dsl::logic::run::scope(crate::code_rule_dsl::logic::native::width::Settings::from_env);
        let before = crate::code_rule_dsl::logic::plan::mode_strata();
        super::run(&text, &dir, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
        let rows = ["fanout", "most", "named"].map(|r| {
            let mut rows = crate::code_rule_dsl::logic::plan::output::shown(&out, r).unwrap();
            rows.sort();
            rows
        });
        (rows, crate::code_rule_dsl::logic::plan::mode_strata() - before)
    };
    run("kept.sqlite");
    let edits = [
        ("b.py", "from a import f\nfrom a import k\ndef g():\n    pass\n", "a use of k added: its group's count and the most move"),
        ("c.py", "def h():\n    pass\n", "two uses gone: f's count falls, g's group empties"),
        ("b.py", "def g():\n    pass\n", "every use gone"),
    ];
    let n = edits.len();
    for (i, (file, body, what)) in edits.into_iter().enumerate() {
        write(file, body);
        let (rows, mode) = run("kept.sqlite");
        if super::fresh_tier::compared(i, n) {
            let (fresh, _) = run(&format!("fresh{i}.sqlite"));
            assert_eq!(rows, fresh, "after {what}");
        }
        assert!(mode > 0, "after {what}: the maintain mode maintained strata");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0103 (t33 K1): a relation is kept as a frame under its identity, not its program's. A second program
/// with the same rules for `def`, `imp` and `uses` finds them clean on its first run, and the first program's
/// relations are still clean after it. A rule edit makes new only the relations it reaches.
///
/// Both programs read `uses` in their cross-file parts: `unused` names the definitions no file imports, not their
/// nodes. A per-file reader of `used` would stage it (decision 0709), and a stage keeps its strata in its own space
/// (decision 0083), not the program's.
#[test]
fn a_relation_two_programs_share_is_kept_once_and_a_rule_edit_reaches_only_its_readers() {
    let marker = format!("# {:?}\n", std::time::SystemTime::now());
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("frames-shared");
    std::fs::create_dir_all(&dir).unwrap();
    let write = |file: &str, body: &str| std::fs::write(dir.join(file), format!("{marker}{body}")).unwrap();
    write("a.py", "def f():\n    pass\n");
    write("b.py", "from a import f\ndef g():\n    pass\n");
    let shared = r#"
.decl def(n: node, q: symbol)
def(n, @dot(m, x)) :- kind(n, "function_definition"), field(n, "name", c), text(c, x), docof(n, d), doc(d, _, m).
.decl imp(n: node, q: symbol)
imp(n, @dot(m, x)) :- kind(n, "import_from_statement"), field(n, "module_name", mn), text(mn, m), field(n, "name", xn), text(xn, x).
.decl def_at(d: doc, q: symbol)
def_at(d, q) :- def(f, q), docof(f, d).
.decl imp_at(d: doc, q: symbol)
imp_at(d, q) :- imp(n, q), docof(n, d).
.decl uses(a: number, q: symbol) cross_file
uses(a, q) :- imp_at(a, q), def_at(_, q).
.output uses
"#;
    let unused = ".decl used(q: symbol) cross_file\nused(q) :- uses(_, q).\n.decl unused(q: symbol) cross_file\nunused(q) :- def_at(_, q), !used(q).\n.output unused\n";
    let named = ".decl named(q: symbol) cross_file\nnamed(q) :- uses(_, q).\n.output named\n";
    let out = dir.join("out");
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("kept.sqlite")));
    let run = |extra: &str| {
        let rule = dir.join("p.rerail");
        std::fs::write(&rule, format!("{shared}{extra}")).unwrap();
        let text = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
        let report = super::run(&text, &dir, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
        report.cross_kept.expect("a run with a tape cache keeps its cross-file strata")
    };
    let (ran, all) = run(unused);
    assert_eq!(ran, all, "the first run evaluates every stratum");
    let (ran_b, all_b) = run(named);
    assert!(ran_b < all_b, "the shared relations are clean for another program ({ran_b} of {all_b})");
    let (ran_a, _) = run(unused);
    assert!(ran_a < all, "the first program's relations are still kept ({ran_a} of {all})");
    // An edit to `unused`'s rule: `uses` and what it reads stay clean.
    let (edited, all_e) = run(&unused.replace("!used(q)", "!used(q), q != \"a.g\""));
    assert!(edited < all_e, "a rule edit reruns only what it reaches ({edited} of {all_e})");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0089: a library is held once, and a request's cone once per distinct request. Two programs ask
/// `compare.rerail` the same, a third asks something else, a fourth asks nothing and reads the library's own copy.
#[test]
fn libraries_are_held_once_and_equal_requests_share_one_cone() {
    let ask = |kind: &str, own: &str| {
        format!(
            "#include \"python/compare.rerail\"\ncmp_same_ask(a, b) :- kind(a, \"{kind}\"), kind(b, \"{kind}\"), a < b.\n.decl {own}(a: node)\n{own}(a) :- cmp_same(a, _).\n.output {own}\n"
        )
    };
    let quiet = "#include \"python/compare.rerail\"\n.decl quiet(a: node)\nquiet(a) :- cmp_same(a, _).\n.output quiet\n".to_owned();
    let texts = [ask("call", "one"), ask("call", "two"), ask("name", "three"), quiet];
    let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
    let rules = super::combine_texts(&texts).unwrap().heads_and_reads();
    let heads = |rel: &str| rules.iter().filter(|(h, _)| h == rel).count();
    // The library's rule once, unprefixed, whatever the programs read.
    assert_eq!(heads("cmp_same"), 1);
    // Programs 0 and 1 ask the same: one copy of the cone; program 2 its own.
    let copies: std::collections::BTreeSet<&str> = rules.iter().map(|(h, _)| h.as_str()).filter(|r| r.starts_with('q') && r.ends_with("_cmp_same")).collect();
    assert_eq!(copies.len(), 2, "{copies:?}");
    assert!(copies.iter().all(|r| heads(r) == 1));
    assert!(!rules.iter().any(|(h, _)| h.starts_with('p') && h.ends_with("_cmp_same")));
    // Each asker reads its request's copy; the quiet one reads the library's.
    let reads = |head: &str| -> Vec<String> {
        rules.iter().filter(|(h, _)| h == head).flat_map(|(_, reads)| reads.iter().map(|(_, r)| r.clone())).collect()
    };
    let (one, two, three) = (reads("p0_one"), reads("p1_two"), reads("p2_three"));
    assert_eq!(one, two);
    assert_ne!(one, three);
    assert_eq!(reads("p3_quiet"), ["cmp_same"]);
}

/// A library's kind set that its own rules read only as a set (`tsx/react-class.rerail`'s `inside(c, m, keyed_kind)`) is a
/// relation of the library held once all the same: a program that reads it as one (`kind(p, k), keyed_kind(k)`, react's
/// no-access-state-in-setstate) finds its rows in a pack. The library linked alone dropped it, and the react pack
/// failed on `no such table: main.keyed_kind`. PR #508's 363b91c0b (t47).
#[test]
fn a_librarys_kind_set_is_a_relation_its_includers_read_in_a_pack() {
    use crate::code_rule_dsl::logic::program_image::fields::ProgramFields as _;
    let reads = ".language typescript\n#include \"tsx/react-class.rerail\"\n.decl keyed(p: node)\nkeyed(p) :- kind(p, k), keyed_kind(k).\n.output keyed\n";
    let other = ".language typescript\n#include \"tsx/react-class.rerail\"\n.decl state(c: node)\nstate(c) :- set_state_in(c, _).\n.output state\n";
    let v = super::combine_texts(&[reads, other]).unwrap_or_else(|e| panic!("{e}"));
    assert!(reads_of(&v, "p0_keyed").iter().any(|r| r == "keyed_kind"), "{:?}", reads_of(&v, "p0_keyed"));
    assert!(v.declares("keyed_kind"), "keyed_kind is no relation of the pack");
    assert_eq!(v.fact_rows("keyed_kind").len(), 5);
}

/// A value cycle that a library relation bounds (`deparen(e, a)`: a is e or below it) is bounded in a pack too, where
/// a program is lowered without its library's rules: typescript-eslint's no-duplicate-enum-values (`enum_number`) and
/// vitest's expect-expect (`name_of`) failed the typescript pack as unbounded value cycles, though each is bounded
/// alone. PR #508's 363b91c0b (t47).
#[test]
fn a_value_cycle_a_library_relation_bounds_is_bounded_in_a_pack() {
    let cycle = ".language typescript\n#include \"tsx/ts-b.rerail\"\n\
                 .decl ua(x: node, a: node)\nua(x, a) :- kind(x, \"unary_expression\"), field(x, \"argument\", e), deparen(e, a).\n\
                 .decl num(x: node, f: float)\nnum(x, to_float(v)) :- kind(x, \"number\"), value(x, v).\n\
                 num(x, 0.0 - f) :- ua(x, a), num(a, f).\n.output num\n";
    let other = ".language typescript\n#include \"tsx/ts-b.rerail\"\n.decl d(e: node, a: node)\nd(e, a) :- deparen(e, a).\n.output d\n";
    super::combine_texts(&[cycle]).unwrap_or_else(|e| panic!("alone: {e}"));
    let v = super::combine_texts(&[cycle, other]).unwrap_or_else(|e| panic!("in a pack: {e}"));
    assert!(v.heads_and_reads().iter().any(|(h, _)| h == "p0_num"));
}

/// A program that states facts of a library relation (`lit_repr_threshold(16384).`, an `extensible` one) asks of the
/// library as one that derives it does (decision 0089 §3): its readers in the library (`dec_lit_repr`) are copied into
/// its request, over its facts. Taken as the library's, they read the library's relation without them, and
/// clippy-decimal-literal-representation found nothing in a pack. PR #508's 363b91c0b (t47). The library's own
/// `lit_repr_threshold`, which its own rules still read, is stated empty: a run constant, not a relation of no location
/// that would take every reader through it to the cross-file part (decision 0677, node-trace's `module_global`).
#[test]
fn a_programs_facts_of_a_library_relation_ask_of_the_library() {
    use crate::code_rule_dsl::logic::program_image::fields::ProgramFields as _;
    let stating = ".language rust\n#include \"rust/syntax-literals.rerail\"\n.decl hit(n: node)\nhit(n) :- dec_lit_repr(n).\n.output hit\nlit_repr_threshold(16384).\n";
    let other = ".language rust\n#include \"rust/syntax-literals.rerail\"\n.decl lit(n: node, v: number)\nlit(n, v) :- int_lit_value(n, v).\n.output lit\n";
    let v = super::combine_texts(&[stating, other]).unwrap_or_else(|e| panic!("{e}"));
    let read = reads_of(&v, "p0_hit");
    let copy = read.iter().find(|r| r.starts_with('q') && r.ends_with("_dec_lit_repr")).unwrap_or_else(|| panic!("p0_hit reads {read:?}"));
    assert!(!read.iter().any(|r| r == "dec_lit_repr"), "p0_hit reads the library's dec_lit_repr: {read:?}");
    let threshold = copy.replace("_dec_lit_repr", "_lit_repr_threshold");
    assert_eq!(v.fact_rows(&threshold).len(), 1, "{threshold}: {:?}", v.fact_names().into_iter().filter(|k| k.contains("threshold")).collect::<Vec<_>>());
    assert!(v.fact_names().iter().any(|k| k == "lit_repr_threshold") && v.fact_rows("lit_repr_threshold").is_empty(), "the shared one stated empty: {:?}", v.fact_names().into_iter().filter(|k| k.contains("threshold")).collect::<Vec<_>>());
}

/// match-frames' `mf_def` (the innermost def around a node, read off the tree per node) has the rows of the climb it
/// replaced: `mf_up`, the innermost def, class or decorator, a decorator standing for its definition, climbed through
/// the classes. Over nested defs and classes, decorated defs and classes, decorators with lambdas and calls, and a
/// decorated class inside a decorated class.
#[test]
fn mf_def_is_the_climb_through_classes() {
    let program = ".language python\n#include \"data-layer/match-frames.rerail\"\n\
        .decl om(k: symbol)\nom(\"function_definition\"). om(\"class_definition\"). om(\"decorator\").\n\
        .decl oup(n: node, o: node)\n\
        oup(n, o) :- nearest(n, o, om), !kind(o, \"decorator\").\n\
        oup(n, o) :- nearest(n, dc, om), kind(dc, \"decorator\"), child(dd, dc, _), field(dd, \"definition\", o).\n\
        .decl odef(n: node, f: node)\n\
        odef(n, f) :- oup(n, f), kind(f, \"function_definition\").\n\
        odef(n, f) :- oup(n, k), kind(k, \"class_definition\"), odef(k, f).\n\
        .decl gap(side: symbol, k: symbol, l: number, lf: number)\n\
        gap(\"new\", k, l, lf) :- mf_def(n, f), !odef(n, f), kind(n, k), node_line_number(n, l), node_line_number(f, lf).\n\
        gap(\"old\", k, l, lf) :- odef(n, f), !mf_def(n, f), kind(n, k), node_line_number(n, l), node_line_number(f, lf).\n\
        gap(\"new up\", k, l, lf) :- mf_up(n, f), !oup(n, f), kind(n, k), node_line_number(n, l), node_line_number(f, lf).\n\
        gap(\"old up\", k, l, lf) :- oup(n, f), !mf_up(n, f), kind(n, k), node_line_number(n, l), node_line_number(f, lf).\n.output gap\n\
        .decl mf_paths(n: node_path, f: node_path)\nmf_paths(pn, pf) :- mf_def(n, f), pn = @node_path(n), pf = @node_path(f).\n.decl rows(k: number) cross_file\nrows(k) :- k = count : { mf_paths(_, _) }.\n.output rows\n\
        .decl decorated(l: number, lf: number)\n\
        decorated(l, lf) :- mf_def(n, f), kind(n, \"identifier\"), text(n, x), (x = \"w\" ; x = \"v\" ; x = \"arg\" ; x = \"q\" ; x = \"p\" ; x = \"c\"), node_line_number(n, l), node_line_number(f, lf).\n.output decorated\n";
    let py = "@top(lambda q: q)\ndef f(a=lambda: 1):\n    class B:\n        x = 1\n        @staticmethod\n        def m(self):\n            def g():\n                return h(1)\n            return g\n        @deco(arg(2))\n        class Inner:\n            y = 2\n    return B\n@cls_deco(z)\nclass C:\n    def n(self):\n        @wrap(w)\n        class D:\n            @d2(v)\n            class E:\n                pass\n        return D\nu = 3\ndef outer():\n    @wrap2(p)\n    def inner():\n        return p2\n    if p:\n        @a\n        @b(c)\n        def k(): pass\n    return inner\n";
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("mf-def");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.py"), py).unwrap();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let out = dir.join("out");
    super::run_all(&[program], &dir, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap_or_else(|e| panic!("{e}"));
    let read = |rel: &str| crate::code_rule_dsl::logic::plan::output::shown(&out, rel).unwrap_or_default();
    let (gap, rows, decorated) = (read("gap"), read("rows"), read("decorated"));
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = None);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(gap.is_empty(), "mf_def against the climb: {gap:?}");
    let n: usize = rows.first().and_then(|r| r.first()).and_then(|k| k.parse().ok()).unwrap_or(0);
    assert!(n > 40, "mf_def's rows: {rows:?}");
    // `q` (top's lambda, f's decorator) is f's (line 2); `arg` (Inner's decorator) is f's, through B and Inner;
    // `w` (D's decorator) is n's (line 16); `v` (E's, a class decorating inside a decorated class) is n's too. In a
    // function's body, `p` (inner's decorator, line 25) is inner's (26); `if p` (28) is outer's (24); `c` (k's
    // second decorator, 30) is k's (31).
    let mut got: Vec<(String, String)> = decorated.iter().map(|r| (r[0].clone(), r[1].clone())).collect();
    got.sort();
    let want: Vec<(String, String)> = [("1", "2"), ("10", "2"), ("17", "16"), ("19", "16"), ("25", "26"), ("28", "24"), ("30", "31")].iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
    assert_eq!(got, want);
}

/// `@node_path` made for a join's chunk of rows together (`Source::node_reads_ahead`, their new bases interned in one
/// batch) gives each node the path it is read back from (`@path_node`), one path a node.
#[test]
fn node_paths_made_a_chunk_at_once_read_back_to_their_nodes() {
    let program = ".language python\n\
        .decl at(n: node, t: node_path)\nat(n, t) :- kind(n, \"identifier\"), t = @node_path(n).\n\
        .decl bad(t: node_path)\nbad(t) :- at(n, t), m = @path_node(t), m != n.\n\
        .decl dup(t: node_path)\ndup(t) :- at(n, t), at(m, t), m != n.\n.output at, bad, dup\n";
    let py = "import os\nclass A:\n    def f(self, x, y):\n        z = x + y\n        def g(w):\n            return w * z\n        return g\n\n\ndef h(a, b=1, *c, **d):\n    if a:\n        return [i for i in c if i]\n    return {k: v for k, v in d.items()}\n";
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("paths-ahead");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.py"), py).unwrap();
    std::fs::write(dir.join("b.py"), py.replace("A", "B")).unwrap();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let out = dir.join("out");
    let before = crate::code_rule_dsl::facts::vtab::syntax::NODE_PATHS_AHEAD.load(std::sync::atomic::Ordering::Relaxed);
    super::run_all(&[program], &dir, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap_or_else(|e| panic!("{e}"));
    let ahead = crate::code_rule_dsl::facts::vtab::syntax::NODE_PATHS_AHEAD.load(std::sync::atomic::Ordering::Relaxed) - before;
    let read = |rel: &str| crate::code_rule_dsl::logic::plan::output::shown(&out, rel).unwrap_or_default();
    let (at, bad, dup) = (read("at"), read("bad"), read("dup"));
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = None);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(at.len() > 40, "identifiers' paths: {}", at.len());
    assert!(bad.is_empty() && dup.is_empty(), "each path read back to its node ({bad:?}), one path a node ({dup:?})");
    assert!(ahead >= at.len() as u64, "the paths were made a chunk at a time: {ahead} of {}", at.len());
}

/// A library's kind set that a program reads by `nearest` (ruff-n807's `nearest(f, s, scope)` over python/names.rerail's
/// `scope`) has the library's kinds in a pack, as alone. Lowered in its library's scope, the program was seeded the
/// set's declaration but not its facts, so it held `scope` empty, and its `nearest` climbed to nothing: ruff-n807,
/// RUF033, AIR303 and F406 found nothing in the python pack. PR #508's afeb076e5 (t47).
#[test]
fn a_programs_nearest_over_a_library_kind_set_finds_in_a_pack_what_it_finds_alone() {
    use crate::code_rule_dsl::logic::program_image::fields::ProgramFields as _;
    let near = ".language python\n#include \"python/names.rerail\"\n.decl top(x: symbol)\n\
                top(x) :- kind(f, \"function_definition\"), field(f, \"name\", c), text(c, x), nearest(f, s, scope), kind(s, \"module\").\n.output top\n";
    let other = ".language python\n#include \"python/names.rerail\"\nrotgt(s, \"zz\") :- kind(s, \"module\").\n\
                 .decl bound(x: symbol)\nbound(x) :- bound_in(_, x).\n.output bound\n";
    let (alone, together) = alone_and_together("library-kind-set", ("a.py", "def f():\n    def g():\n        pass\nclass C:\n    def m(self):\n        pass\n"), near, other, "top");
    // Every set a rule climbs to is a set of the combined program, with its kinds.
    let v = super::combine_texts(&[near, other]).unwrap_or_else(|e| panic!("{e}"));
    let sets = v.kindsets();
    for r in v.rules() {
        let shown = v.show_rule(r);
        for (_, rest) in shown.match_indices("nearest(").map(|(i, _)| shown.split_at(i)) {
            let set = rest.split(')').next().and_then(|args| args.rsplit(", ").next()).unwrap_or("");
            assert!(sets.get(set).is_some_and(|k| !k.is_empty()), "{shown}: {set} is no set of the pack: {:?}", sets.get(set));
        }
    }
    assert_eq!(alone, [["f"]], "f's nearest scope is the module; g's is f, m's is C");
    assert_eq!(together, alone);
}

/// A library relation of kinds that no library rule climbs to (eslint-a-control.rerail's `breakable_kind(k) :-
/// loop_kind(k)`), and a program's own set over one (`stop(k) :- function_kind(k)`), hold the library's kinds where a
/// program climbs to them in a pack, as alone: eslint's no-extra-label found nothing in a pack, no-unsafe-finally
/// climbed past functions. PR #508's 4146acbd9 (t47).
#[test]
fn a_programs_nearest_over_a_library_relation_of_kinds_finds_in_a_pack_what_it_finds_alone() {
    let near = ".language typescript\n#include \"tsx/eslint-a-control.rerail\"\n.decl left(k: symbol)\n\
                left(k) :- kind(j, \"break_statement\"), nearest(j, s, breakable_kind), kind(s, k).\n.output left\n\
                .decl stop(k: symbol)\nstop(\"program\").\nstop(k) :- function_kind(k).\n\
                .decl stopped(k: symbol)\nstopped(k) :- kind(j, \"return_statement\"), nearest(j, s, stop), kind(s, k).\n.output stopped\n";
    let other = ".language typescript\n#include \"tsx/eslint-a-control.rerail\"\n.decl j(n: node)\nj(n) :- jump(n, _).\n.output j\n";
    let ts = "function f() { for (;;) { if (a) { break; } return 1; } }\nswitch (b) { case 1: break; }\n";
    let (alone, together) = alone_and_together("library-kind-relation", ("a.ts", ts), near, other, "left");
    assert_eq!(alone, [["for_statement"], ["switch_statement"]]);
    assert_eq!(together, alone);
    let (alone, together) = alone_and_together("library-kind-relation-own", ("a.ts", ts), near, other, "stopped");
    assert_eq!(alone, [["function_declaration"]]);
    assert_eq!(together, alone);
}

/// `first`'s `rel` over the one file `file` (its name and text): run alone, and in a pack with `other`.
fn alone_and_together(name: &str, file: (&str, &str), first: &str, other: &str, rel: &str) -> (Vec<Vec<String>>, Vec<Vec<String>>) {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension(name);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(file.0), file.1).unwrap();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let run = |programs: &[&str], out: &str| {
        let out = dir.join(out);
        super::run_all(programs, &dir, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap_or_else(|e| panic!("{e}"));
        let read = |rel: &str| crate::code_rule_dsl::logic::plan::output::shown(&out, rel).unwrap_or_default();
        let rows = read(&format!("p0_{rel}"));
        if rows.is_empty() { read(rel) } else { rows }
    };
    let alone = run(&[first], "alone");
    let together = run(&[first, other], "together");
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = None);
    let _ = std::fs::remove_dir_all(&dir);
    (alone, together)
}

/// RUF034 alone: `value` answered on request, and python/ast.rerail's demand on `unparen`. `value`'s request reads
/// `unparen`, whose demand comes from `same_pair`, which negates `same_leaf`, which reads `value`: the demand leaves
/// `same_pair` out to stay stratified, and then joins the compared nodes by a child's position only, across files. Its
/// answer was cross-file once preparation applied the demand, after combining had judged it file-local, and the run
/// was refused ("`value` is answered on request in the cross-file part"). Beside another program reading `value` (each
/// file's, whose values cross: decision 0727) it ran, `value` eager. Alone it runs too, and finds what it finds there.
#[test]
fn an_answer_the_programs_demand_puts_across_files_is_eager_alone_as_in_a_pack() {
    let same = ".language python\n#include \"python/compare.rerail\"\n.decl same(l: number)\nsame(l) :- branches(e, a, b), cmp_same(a, b), node_line_number(e, l).\n\
                .decl branches(e: node, a: node, b: node)\nbranches(e, a, b) :- kind(e, \"conditional_expression\"), child(e, a, 0), child(e, b, 2).\n\
                cmp_same_ask(a, b) :- branches(_, a, b).\n.output same\n";
    let across = ".language python\n.decl int_in(v: symbol, d: doc)\nint_in(v, d) :- kind(n, \"integer\"), docof(n, d), value(n, v).\n\
                  .decl twin(v: symbol) cross_file\ntwin(v) :- int_in(v, d), int_in(v, e), d != e.\n.output twin\n";
    let py = "x = 1 if f else 1\ny = 1 if f else 0\nz = 0x10 if f else 16\nw = (2) if f else 2.0\n";
    let (alone, together) = alone_and_together("demand-across-files", ("a.py", py), same, across, "same");
    assert_eq!(together, [["1"], ["3"]], "the same branches, literals by value");
    assert_eq!(alone, together);
}

/// A `match_all` over a library relation's node (FAST003's over `route_path`'s `s`, a string by `plain_str`) scans
/// the spans the library's rules bind it to in a pack, as alone: the program held the library relation declared and
/// not derived, ran no pattern, and ruff-fast003 found nothing in a pack. PR #508's 4146acbd9 (t47).
#[test]
fn a_match_over_a_library_relations_node_finds_in_a_pack_what_it_finds_alone() {
    let words = ".language python\n#include \"python/ast.rerail\"\n.decl word(k: symbol)\n\
                 word(k) :- plain_str(s, _), match_all(\"(?<K>[a-z]+)\", s), text(K, k).\n.output word\n";
    let other = ".language python\n#include \"python/ast.rerail\"\n.decl inner(e: node)\ninner(m) :- unparen(_, m).\n.output inner\n";
    let (alone, together) = alone_and_together("library-span", ("a.py", "x = \"ab cd\"\n"), words, other, "word");
    assert_eq!(alone, [["ab"], ["cd"]]);
    assert_eq!(together, alone);
}

/// Each test's store is its own: a copy of the template (the library's phase 0 in it), with an identity of its own,
/// and closed and removed when the test ends (`test_store`). Two tests at once have two stores.
#[test]
fn a_tests_store_is_a_copy_of_the_template_and_goes_with_its_test() {
    if std::env::var_os("RERAIL_TAPE_CACHE").is_some() {
        return;
    }
    let template = super::test_store::template().to_path_buf();
    let count = |path: &std::path::Path, sql: &str| -> i64 { rusqlite::Connection::open(path).unwrap().query_row(sql, [], |r| r.get(0)).unwrap() };
    let tapes = count(&template, "SELECT count(*) FROM tape_objects");
    assert!(tapes > 0, "the template holds the library's tapes");
    assert_eq!(count(&template, "SELECT count(*) FROM store_identity"), 0, "the template is no store until copied");
    let probe = |n: usize| {
        let template = template.clone();
        // A thread named as the harness names a test's.
        std::thread::Builder::new().name(format!("corpus::tests::probe{n}")).spawn(move || {
            let dir = tempfile::tempdir().unwrap();
            std::fs::write(dir.path().join("a.py"), "def f():\n    return 1\n").unwrap();
            let text = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_version("#include \"core.rerail\"\n.decl defs(s: symbol)\ndefs(x) :- kind(n, \"function_definition\"), field(n, \"name\", i), text(i, x).\n.output defs\n").unwrap()).unwrap();
            let out = dir.path().join("out");
            super::run(&text, dir.path(), None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
            assert_eq!(crate::code_rule_dsl::logic::plan::output::shown(&out, "defs").unwrap(), [["f"]]);
            let path = super::tape_cache_path().unwrap();
            assert_ne!(path, template);
            assert!(path.to_string_lossy().contains("rerail-test-stores"), "{}", path.display());
            let count = |sql: &str| -> i64 { rusqlite::Connection::open(&path).unwrap().query_row(sql, [], |r| r.get(0)).unwrap() };
            assert!(count("SELECT count(*) FROM tape_objects") > tapes, "the library's tapes and the test's own");
            assert_eq!(crate::content_store::holding(&path), (0, 0), "the run left store handles or connections open (handles, connections)");
            (path.parent().unwrap().to_path_buf(), count("SELECT id FROM store_identity"))
        }).unwrap()
    };
    let (a, b) = (probe(0), probe(1));
    let ((a, ia), (b, ib)) = (a.join().unwrap(), b.join().unwrap());
    assert_ne!(a, b, "two tests, two stores");
    assert_ne!(ia, ib, "each copy took an identity of its own");
    for dir in [a, b] {
        assert!(!dir.exists(), "{} is removed with its test", dir.display());
        #[cfg(target_vendor = "apple")]
        assert_eq!(super::test_store::held_under(&dir), Vec::<String>::new(), "nothing of {} is held open after its test (handles, connections: {:?})", dir.display(), crate::content_store::holding(&dir.join("store.sqlite")));
    }
}

/// What a test's store costs to make and remove (`test_store::copy`), the template already made: wall, CPU and the
/// process's instructions per copy, over 200.
#[test]
#[ignore = "a benchmark: the cost of a test's store"]
fn benchmark_test_store_copy() {
    let _ = super::test_store::template();
    drop(super::test_store::copy());
    let n = 200;
    let (i0, _) = rerail_compiler::native_cpu_codegen::retired();
    let cpu0 = super::usage();
    let t = std::time::Instant::now();
    for _ in 0..n {
        let store = super::test_store::copy();
        assert!(store.path().exists());
    }
    let wall = t.elapsed().as_secs_f64();
    let cpu1 = super::usage();
    let (i1, _) = rerail_compiler::native_cpu_codegen::retired();
    eprintln!(
        "test store copy: {:.0} µs wall, {:.0} µs user+sys, {:.2} M instructions, each (template {} bytes)",
        wall * 1e6 / n as f64,
        ((cpu1.0 - cpu0.0) + (cpu1.1 - cpu0.1)) * 1e6 / n as f64,
        (i1 - i0) as f64 / 1e6 / n as f64,
        std::fs::metadata(super::test_store::template()).unwrap().len()
    );
}

/// `benchmark_test_store_copy`'s steps apart: the clone, the identity's write (as `copy` makes it, and without a
/// journal or a sync), a first open as a store, and the removal.
/// APFS's `clonefile`: macOS only (elsewhere a test's store is a copy, `test_store::clone_file`).
#[cfg(target_vendor = "apple")]
#[test]
#[ignore = "a benchmark: the steps of a test's store"]
#[cfg(target_vendor = "apple")] // `clonefile` is APFS's
fn benchmark_test_store_copy_steps() {
    use std::os::unix::ffi::OsStrExt as _;
    let template = super::test_store::template().to_path_buf();
    let base = tempfile::tempdir().unwrap();
    let n = 100;
    let step = |label: &str, f: &mut dyn FnMut(usize)| {
        let (i0, _) = rerail_compiler::native_cpu_codegen::retired();
        let t = std::time::Instant::now();
        for k in 0..n {
            f(k);
        }
        let (i1, _) = rerail_compiler::native_cpu_codegen::retired();
        eprintln!("{label:<44} {:>7.0} µs wall {:>7.2} M instructions", t.elapsed().as_secs_f64() * 1e6 / n as f64, (i1 - i0) as f64 / 1e6 / n as f64);
    };
    let path = |round: &str, k: usize| base.path().join(format!("{round}-{k}.sqlite"));
    let clone = |to: &std::path::Path| {
        let a = std::ffi::CString::new(template.as_os_str().as_bytes()).unwrap();
        let b = std::ffi::CString::new(to.as_os_str().as_bytes()).unwrap();
        // SAFETY: NUL-terminated paths that outlive the call.
        assert_eq!(unsafe { libc::clonefile(a.as_ptr(), b.as_ptr(), 0) }, 0);
    };
    step("clonefile", &mut |k| clone(&path("a", k)));
    step("identity: UPDATE (journal, full sync)", &mut |k| {
        rusqlite::Connection::open(path("a", k)).unwrap().execute("UPDATE store_identity SET id = random() WHERE singleton = 1", []).unwrap();
    });
    step("clonefile again", &mut |k| clone(&path("b", k)));
    step("identity: UPDATE, journal off, no sync", &mut |k| {
        let db = rusqlite::Connection::open(path("b", k)).unwrap();
        db.execute_batch("PRAGMA journal_mode=OFF; PRAGMA synchronous=OFF; UPDATE store_identity SET id = random() WHERE singleton = 1;").unwrap();
    });
    step("first open as a store (ContentStore::open)", &mut |k| drop(crate::content_store::ContentStore::open(&path("b", k)).unwrap()));
    step("remove the file and its sidecars", &mut |k| {
        for p in std::fs::read_dir(base.path()).unwrap().flatten().map(|e| e.path()) {
            if p.file_name().unwrap().to_string_lossy().starts_with(&format!("b-{k}.")) {
                let _ = std::fs::remove_file(p);
            }
        }
    });
}

/// A module is named as Python imports it, from its package root, not from the path below the corpus root: in a
/// `src` layout `src/shop/base.py` is `shop.base`, so `from shop.base import Base` reaches the class of the run
/// (`subclass`). A file in no package keeps its path's name. And a relative import of any number of dots binds its
/// names to their qualified names (`sym_of`), where only one dot did before: `from ..x import two` in `a.b.c.m` is
/// `a.b.x.two`. An import that climbs above the top package binds an unknown name, as before.
#[test]
fn modules_are_named_from_their_package_roots_and_relative_imports_of_any_depth_resolve() {
    let base = crate::code_rule_dsl::fixtures::temp().with_extension("package-roots");
    let _ = std::fs::remove_dir_all(&base);
    let src = base.join("tree");
    for (path, text) in [
        ("src/shop/__init__.py", ""),
        ("src/shop/base.py", "class Base: pass\n"),
        ("src/shop/child.py", "from shop.base import Base\nclass Child(Base): pass\n"),
        ("src/manage.py", "x = 1\n"),
        ("a/__init__.py", ""),
        ("a/b/__init__.py", ""),
        ("a/b/c/__init__.py", ""),
        ("a/x.py", "def three(): pass\n"),
        ("a/b/x.py", "def two(): pass\n"),
        ("a/b/c/x.py", "def one(): pass\n"),
        ("a/b/c/m.py", "from .x import one\nfrom ..x import two\nfrom ...x import three\nfrom ....x import four\none(); two(); three(); four()\n"),
    ] {
        let p = src.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    let rule = base.join("names.rerail");
    std::fs::write(
        &rule,
        ".language python\n.scope include \"**/*.py\"\n#include \"python/names.rerail\"\n\
         .decl mods(p: symbol, m: symbol)\nmods(p, m) :- doc(_, p, m).\n\
         .decl subs(q: symbol)\nsubs(q) :- subclass(_, q, \"shop.base.Base\").\n\
         .decl syms(q: symbol)\nsyms(q) :- kind(k, \"call\"), field(k, \"function\", c), sym_of(c, q).\n\
         .decl open_names(x: symbol)\nopen_names(x) :- rotgt(_, x).\n\
         .output mods, subs, syms, open_names\n",
    )
    .unwrap();
    let program = crate::code_rule_dsl::logic::settings::program_text(&rule).unwrap();
    let out = base.join("out");
    super::run(&program, &src, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    let read = |rel: &str| crate::code_rule_dsl::logic::plan::output::shown(&out, rel).unwrap_or_default();
    let mods = read("mods");
    for row in [["src/shop/__init__.py", "shop"], ["src/shop/base.py", "shop.base"], ["src/shop/child.py", "shop.child"], ["src/manage.py", "src.manage"], ["a/b/c/m.py", "a.b.c.m"]] {
        assert!(mods.iter().any(|l| *l == row), "{row:?} in:\n{mods:?}");
    }
    assert_eq!(read("subs"), [["shop.child.Child"]]);
    assert_eq!(read("syms"), [["a.b.c.x.one"], ["a.b.x.two"], ["a.x.three"]]);
    assert_eq!(read("open_names"), [["four"]]);
    let _ = std::fs::remove_dir_all(&base);
}

/// `unpackaged(d)` holds for a Python file no regular package holds: one at the tree's root, or in a folder with no
/// `__init__.py`. Ruff names such a file by its stem and resolves no relative import in it, and
/// `python/references.rerail` does the same, from this fact alone, so its file-local part reads no other document. A
/// folder that gains an `__init__.py` makes its files packaged in the next run (the memo keys on the folders).
#[test]
fn a_python_file_no_package_holds_is_unpackaged() {
    let base = crate::code_rule_dsl::fixtures::temp().with_extension("unpackaged");
    let _ = std::fs::remove_dir_all(&base);
    let src = base.join("tree");
    for (path, text) in [
        ("top.py", "x = 1\n"),
        ("loose/x.py", "x = 1\n"),
        ("pkg/__init__.py", ""),
        ("pkg/m.py", "x = 1\n"),
        ("pkg/sub/n.py", "x = 1\n"),
    ] {
        let p = src.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    let rule = base.join("unpackaged.rerail");
    std::fs::write(
        &rule,
        ".language python\n.scope include \"**/*.py\"\n\
         .decl loose(p: symbol)\nloose(p) :- unpackaged(d), doc(d, p, _).\n.output loose\n",
    )
    .unwrap();
    let program = crate::code_rule_dsl::logic::settings::program_text(&rule).unwrap();
    let out = base.join("out");
    let run = || {
        let _ = std::fs::remove_dir_all(&out);
        super::run(&program, &src, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
        crate::code_rule_dsl::logic::plan::output::shown(&out, "loose").unwrap_or_default()
    };
    assert_eq!(run(), [["loose/x.py"], ["pkg/sub/n.py"], ["top.py"]]);
    std::fs::write(src.join("loose/__init__.py"), "").unwrap();
    assert_eq!(run(), [["pkg/sub/n.py"], ["top.py"]]);
    let _ = std::fs::remove_dir_all(&base);
}

/// A request's context is every literal beside it (`rr::lower`'s `request_context`): `type_ctx(r) :- type_ctx(s),
/// str_node(s), parsed(s, "annotation", r)` asks to parse the strings in a type context, not every string of the
/// file. Its context was the inputs alone (`str_node`), and a module of 111k string pairs (netbox's `un_locode.py`)
/// asked for every one: 297k parses, past 25 minutes and 33 GB.
#[test]
fn a_parse_request_asks_only_for_the_strings_its_rule_reads() {
    let base = crate::code_rule_dsl::fixtures::temp().with_extension("request-context");
    let _ = std::fs::remove_dir_all(&base);
    let src = base.join("tree");
    std::fs::create_dir_all(&src).unwrap();
    let data: String = (0..50).map(|i| format!("    ('AD-{i:03}', 'Place {i}'),\n")).collect();
    std::fs::write(src.join("data.py"), format!("CODES = (\n{data})\n")).unwrap();
    std::fs::write(src.join("types.py"), "from typing import List\nx: \"List[int]\" = []\ny = \"not a type\"\n").unwrap();
    let rule = base.join("typing.rerail");
    std::fs::write(&rule, ".language python\n.scope include \"**/*.py\"\n#include \"python/typing.rerail\"\n.decl typed(n: node)\ntyped(n) :- type_ctx(n).\n.output typed\n").unwrap();
    let program = crate::code_rule_dsl::logic::settings::program_text(&rule).unwrap();
    let out = base.join("out");
    super::run(&program, &src, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    let asked = crate::code_rule_dsl::logic::plan::output::shown(&out, "rr_embed_req").unwrap_or_default();
    assert_eq!(asked.len(), 1, "only \"List[int]\" is asked for:\n{asked:?}");
    let _ = std::fs::remove_dir_all(&base);
}

/// A file whose scope table cannot be built (nesting past `MAX_BUILD_DEPTH`) gives no `string_annotation` rows and
/// the run goes on: one such file ended a 30k-file run (posthog). The other files' annotations are read as before.
#[test]
fn a_file_too_deep_for_the_scope_table_leaves_the_run_going() {
    let base = crate::code_rule_dsl::fixtures::temp().with_extension("too-deep");
    let _ = std::fs::remove_dir_all(&base);
    let src = base.join("tree");
    std::fs::create_dir_all(&src).unwrap();
    let depth = crate::code_rule_dsl::scope::MAX_BUILD_DEPTH as usize + 100;
    std::fs::write(src.join("deep.py"), format!("x = {}1{}\n", "[".repeat(depth), "]".repeat(depth))).unwrap();
    std::fs::write(src.join("typed.py"), "def f(a: \"int\") -> None: pass\n").unwrap();
    let rule = base.join("annotated.rerail");
    std::fs::write(&rule, ".language python\n.scope include \"**/*.py\"\n.decl annotated(p: symbol)\nannotated(p) :- string_annotation(s), docof(s, d), doc(d, p, _).\n.output annotated\n").unwrap();
    let program = crate::code_rule_dsl::logic::settings::program_text(&rule).unwrap();
    let out = base.join("out");
    let stack = std::thread::Builder::new().stack_size(64 << 20);
    let run = stack.spawn(move || super::run(&program, &src, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).map(|_| out)).unwrap();
    let out = run.join().unwrap().unwrap();
    assert_eq!(crate::code_rule_dsl::logic::plan::output::shown(&out, "annotated").unwrap_or_default(), [["typed.py"]]);
    let _ = std::fs::remove_dir_all(&base);
}

/// Decision 0284: the directory a run writes its outputs into is rerail's own: the observer leaves it out of a
/// listing, beside the corpus it read.
#[test]
fn a_runs_output_directory_is_rerails_own() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a.py"), "def f():\n    return 1\n").unwrap();
    let text = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_version("#include \"core.rerail\"\n.decl defs(s: symbol)\ndefs(x) :- kind(n, \"function_definition\"), field(n, \"name\", i), text(i, x).\n.output defs\n").unwrap()).unwrap();
    let out = dir.path().join("out");
    super::run(&text, dir.path(), None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    // One output image, no csv (decision 0239): the run wrote its rows there.
    assert_eq!(crate::code_rule_dsl::logic::plan::output::shown(&out, "defs").unwrap_or_default(), [["f"]]);
    let names: Vec<String> = super::observe(|o| o.listing(dir.path()).unwrap().iter().map(|(n, _)| n.clone()).collect());
    assert_eq!(names, ["a.py"], "the outputs are not in the listing");
}

/// `start` (a process a test starts, `switches::started`) while another thread holds `switch` through `switches::set`,
/// as a test beside it does (`cross_file_rows_are_memoised_per_import_component`'s `RERAIL_INLINE_ONLY`, the session
/// tests' `RERAIL_CROSS_K4`): the process waits for it, and takes none of it.
///
/// A test holding the switches over its runs (`switches::reading`) lets them go for this (`held`), and takes them again
/// after: the other thread's `set` waits for every reader, the test's too, and the test waits for it to set.
fn beside_a_switch<T>(switch: (&'static str, &'static str), held: &mut Option<super::switches::Reading>, start: impl FnOnce() -> T) -> T {
    let reading = held.take().is_some();
    let (held_by_other, holding) = std::sync::mpsc::channel();
    let other = std::thread::spawn(move || {
        let _switched = super::switches::set(&[switch]);
        held_by_other.send(()).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(200));
    });
    holding.recv().unwrap();
    let out = start();
    other.join().unwrap();
    if reading {
        *held = Some(super::switches::reading());
    }
    out
}

/// The run after a cold one, over what the cold run read unchanged, writes nothing (`RERAIL_WARM`): it names the same
/// sources and plans, so it records no manifest of its own, and it makes no choice the cold run did not keep. It was
/// news three ways: the cold run named a source no later run reads (a chunk's tree counts, still written though frames
/// carry their own statistics since); a nested run reused whole (`reuse::reused`) named none of its plans; and the
/// cross part whose every stratum was kept, a program of no rules, kept planning choices of its own. Each run is a
/// process of its own, as the CLI's are: this test binary again, running `one_corpus_run_for_a_parent`. The warm one is
/// started while another test holds `RERAIL_CROSS_K4=off` (`beside_a_switch`): started holding nothing, it took it and
/// wrote ("a write gathered for the store in a warm run").
#[test]
fn the_run_after_a_cold_one_writes_nothing() {
    // Its runs compare with each other: the switches held over all of them (`switches::reading`), or a test setting
    // its own on another thread (`RERAIL_INLINE_ONLY`, `RERAIL_CROSS_MEMO`) gave one run a mode another had not. Its
    // child processes take them as they start.
    let mut switches = Some(super::switches::reading());
    let temp = tempfile::tempdir().unwrap();
    // `RERAIL_TEST_KEEP=<dir>`: the runs' store and outputs left there, to look at.
    let kept = std::env::var_os("RERAIL_TEST_KEEP").map(std::path::PathBuf::from);
    cold_then_warm(kept.as_deref().unwrap_or(temp.path()), None, PICKLE_PACKAGE, &mut switches);
}

/// The same with tape values (decision 0431): a policy that parses string annotations. The warm run reads each
/// file's rows from its memo entry and parses no string, so the entry names the values it was made of (`memo::VALUES`)
/// and the warm run names their sources as the cold one did, which parsed them.
#[test]
fn the_run_after_a_cold_one_with_tape_values_writes_nothing() {
    let temp = tempfile::tempdir().unwrap();
    let c408 = rerail_store::source_tree::native().join("../packs/python/rules/ruff-c408-unnecessary-collection-call.rerail");
    let files = [("pkg/__init__.py", ""), ("pkg/a.py", "from typing import List\n\na: \"dict()\" = {}\nb: List[\"list()\"] = []\n"), ("main.py", "c: \"tuple()\" = ()\n")];
    cold_then_warm(temp.path(), Some(&c408), &files, &mut None);
}

/// The same through a phase (decision 0665's `tsx_names`): the phase's run is warm too, its program read from the
/// store as the cold run kept it, and its exports handed on from its kept parts.
#[test]
fn the_run_after_a_cold_one_through_a_phase_writes_nothing() {
    let temp = tempfile::tempdir().unwrap();
    let program = temp.path().join("names.rerail");
    std::fs::write(&program, ".language typescript\n#include \"tsx/names.rerail\"\n.decl used(n: node, q: symbol)\nused(n, q) :- sym_of(n, q).\n.output used\n").unwrap();
    let files = [("a.ts", "import { g } from \"./b\";\ng();\n"), ("b.ts", "export function g() {}\n")];
    cold_then_warm(&temp.path().join("w"), Some(&program), &files, &mut None);
}

/// The same policy over sources with no string annotation: no tape value.
#[test]
fn the_run_after_a_cold_one_of_a_names_policy_writes_nothing() {
    let temp = tempfile::tempdir().unwrap();
    let c408 = rerail_store::source_tree::native().join("../packs/python/rules/ruff-c408-unnecessary-collection-call.rerail");
    let files = [("pkg/__init__.py", ""), ("pkg/a.py", "from typing import List\n\na: dict = dict()\nb: List[int] = list()\n"), ("main.py", "c = tuple()\n")];
    cold_then_warm(temp.path(), Some(&c408), &files, &mut None);
}

/// `cold_then_warm`'s sources by default: a small Python package and a file importing it.
const PICKLE_PACKAGE: &[(&str, &str)] = &[("pkg/__init__.py", ""), ("pkg/loader.py", "import pickle as p\n\ndef load(b):\n    return p.loads(b)\n"), ("main.py", "from pkg.loader import load\nload(b'x')\n")];

/// The same, over sources reached through a symlink, as every run under macOS's `$TMPDIR` is (`/var` is
/// `/private/var`): the run reads its files by their canonical paths, so the corpus walk reads the real part of the
/// root before the waves as well. Reading only the part named, the warm run asked for the real one inside the waves
/// and faulted "the observer's store not asked inside the waves". PR #508's 0206654a5 (t47).
#[cfg(unix)]
#[test]
fn the_run_after_a_cold_one_through_a_symlink_writes_nothing() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::create_dir(temp.path().join("real")).unwrap();
    std::os::unix::fs::symlink(temp.path().join("real"), temp.path().join("link")).unwrap();
    cold_then_warm(&temp.path().join("link"), None, PICKLE_PACKAGE, &mut None);
}

/// A cold run of `program` (else the pickle pack's) over `files` under `base`, then a warm one under
/// `RERAIL_WARM=list`, which writes nothing.
fn cold_then_warm(base: &std::path::Path, program: Option<&std::path::Path>, files: &[(&str, &str)], switches: &mut Option<super::switches::Reading>) {
    let src = base.join("src");
    for (path, text) in files {
        let at = src.join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    // Past the observer's racy window: a file changed within it of its answer is hashed again by the next run, and
    // its answer recorded again (`RACY_NS`). The claim is of sources older than that; a cold run fast enough to read
    // them inside it made the warm run's writes (the answers, the manifest, the statistics).
    super::test_store::past_test_racy_window();
    let store = base.join("store.sqlite");
    // Begun from the template (`test_store::begun`): its child processes would each fill an empty one first.
    super::test_store::begun(&store);
    let manifests = || -> Vec<(Vec<u8>, Vec<u8>)> {
        let db = rusqlite::Connection::open(&store).unwrap();
        crate::content_store::install_kept_tables(&db).unwrap();
        let mut rows: Vec<(Vec<u8>, Vec<u8>)> = db.prepare("SELECT digest, sources FROM corpus_manifests").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().flatten().collect();
        rows.sort();
        rows
    };
    // `warm`: the run under `RERAIL_WARM=list`, which ends its process with status 3 if it wrote anything.
    let run = |warm: bool| {
        let mut child = std::process::Command::new(std::env::current_exe().unwrap());
        child
            .args(["--exact", "code_rule_dsl::logic::plan::corpus::tests::one_corpus_run_for_a_parent", "--ignored", "--test-threads", "1", "--nocapture"])
            .env("RERAIL_TAPE_CACHE", &store)
            .env("RERAIL_CHILD_RUN", &src)
            .env("RERAIL_CHILD_OUT", base.join("out"))
            .env("RERAIL_RACY_MS", super::test_store::TEST_RACY_MS);
        if let Some(program) = program {
            child.env("RERAIL_CHILD_PROGRAM", program);
        }
        if warm {
            child.env("RERAIL_WARM", "list");
        }
        let output = super::switches::started(|| child.output()).unwrap();
        // Each fault and the two lines after it, which say what was written and in which span.
        let stderr = String::from_utf8_lossy(&output.stderr);
        let lines: Vec<&str> = stderr.lines().collect();
        let faults: Vec<String> = lines.iter().enumerate().filter(|(_, l)| l.starts_with("rerail: RERAIL_WARM")).map(|(i, l)| format!("{l}{}", lines[i + 1..(i + 3).min(lines.len())].iter().map(|n| format!(" ({})", n.trim())).collect::<String>())).collect();
        // No fault named: the process failed some other way, and its stderr's tail says how.
        let tail = if faults.is_empty() { lines[lines.len().saturating_sub(30)..].join("\n") } else { String::new() };
        assert!(output.status.success(), "the run's process: {}; {}{tail}", output.status, faults.join("; "));
    };
    run(false);
    let cold = manifests();
    assert!(!cold.is_empty(), "the cold run recorded its manifests");
    beside_a_switch(("RERAIL_CROSS_K4", "off"), switches, || run(true));
    let warm = manifests();
    let new: Vec<&(Vec<u8>, Vec<u8>)> = warm.iter().filter(|m| !cold.contains(m)).collect();
    assert!(new.is_empty(), "the warm run named what the cold run named: no manifest of its own ({} new)", new.len());
}

/// A rule's edit over files the stat index knows writes their memo entries with no SQL in the waves (decision 0104,
/// `RERAIL_SQL_STRICT`). The edit keeps the memo's space (the same relations, `memo::space_digest`), so each file's entry is found
/// by its stat before the first wave, unhashed, and misses the edited relation: the file is built, its content a
/// stored source with no digest. Its entry's write, on the chunk's thread, needs that digest: the run hashes the text
/// it holds (`build_doc`); read from the store, it was `source_digests` inside the waves, and the strict run aborted
/// (e70f79dab). The runs are processes of their own, as `the_run_after_a_cold_one_writes_nothing`'s are.
#[test]
fn a_rule_edit_over_known_files_writes_their_entries_with_no_sql_in_the_waves() {
    // Its runs compare with each other: the switches held over all of them (`switches::reading`), or a test setting
    // its own on another thread (`RERAIL_INLINE_ONLY`, `RERAIL_CROSS_MEMO`) gave one run a mode another had not. Its
    // child processes take them as they start.
    let _switches = super::switches::reading();
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path();
    let src = base.join("src");
    std::fs::create_dir_all(&src).unwrap();
    for i in 0..3 {
        std::fs::write(src.join(format!("m{i}.py")), format!("x{i} = 1
y = x{i} + 2
")).unwrap();
    }
    let rule = |name: &str, extra: &str| {
        let path = base.join(name);
        std::fs::write(&path, format!("#include \"core.rerail\"\n.decl idents(s: number, e: number)\nidents(s, e) :- node(_, n, \"identifier\", s, e), kind(n, \"identifier\"){extra}.\n.output idents\n")).unwrap();
        path
    };
    let (before, edited) = (rule("before.rerail", ""), rule("edited.rerail", ", s >= 0"));
    // Past the observer's racy window, so the second run knows each file by its stat (`TEST_RACY_MS`).
    super::test_store::past_test_racy_window();
    let store = base.join("store.sqlite");
    // Begun from the template (`test_store::begun`): its child processes would each fill an empty one first.
    super::test_store::begun(&store);
    let run = |program: &std::path::Path, strict: bool| {
        let mut child = std::process::Command::new(std::env::current_exe().unwrap());
        child
            .args(["--exact", "code_rule_dsl::logic::plan::corpus::tests::one_corpus_run_for_a_parent", "--ignored", "--test-threads", "1", "--nocapture"])
            .env("RERAIL_TAPE_CACHE", &store)
            .env("RERAIL_CHILD_RUN", &src)
            .env("RERAIL_CHILD_OUT", base.join("out"))
            .env("RERAIL_CHILD_PROGRAM", program)
            .env("RERAIL_COSTS", base.join("costs.sqlite"))
            .env("RERAIL_IMAGE_STORE", base.join("images"))
            .env("RERAIL_RACY_MS", super::test_store::TEST_RACY_MS);
        if strict {
            child.env("RERAIL_SQL_STRICT", "1");
        }
        let output = super::switches::started(|| child.output()).unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        let mut fault: Vec<&str> = stderr.lines().skip_while(|l| !l.starts_with("rerail: RERAIL_SQL_STRICT")).take(200).collect();
        if fault.is_empty() {
            // Another failure: its last lines.
            let lines: Vec<&str> = stderr.lines().collect();
            fault = lines[lines.len().saturating_sub(30)..].to_vec();
        }
        assert!(output.status.success(), "the run's process: {}; {}", output.status, fault.join("\n"));
    };
    run(&before, false);
    run(&edited, true);
}

/// A string test compared with `!=` runs natively (decision 0680): the plan search's inlining (decision 0173 §7)
/// unfolds `!bb_mangled(v)`, bugbear's `identifier(v), prefix("__", v), !suffix("__", v)`, into one copy per literal,
/// each negated: `@prefix(v, "__") != 1`. A test's value is 0 or 1, so the native engine runs it as `= 0`. Before, it
/// declined the stratum, and the 300-file bench's strict run stopped on SQL inside the waves. Here `inline` asks for
/// the unfolding, in a strict run of a process of its own, as a corpus run keeps plans.
#[test]
fn a_string_tests_inequality_runs_natively() {
    let _switches = super::switches::reading();
    let temp = tempfile::tempdir().unwrap();
    let base = temp.path();
    let src = base.join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(src.join("a.py"), "a = '__x'\nb = '__y__'\nc = 'z'\n").unwrap();
    let program = base.join("t.rerail");
    std::fs::write(
        &program,
        ".decl strv(n: node, s: symbol)\nstrv(n, s) :- kind(n, \"string\"), value(n, s).\n\
         .decl seen(s: symbol)\nseen(s) :- strv(_, s).\n\
         .decl mangled(s: symbol) inline\nmangled(s) :- seen(s), prefix(\"__\", s), !suffix(\"__\", s).\n\
         .decl plain(n: node)\nplain(n) :- strv(n, s), seen(s), !mangled(s).\n.output plain\n",
    )
    .unwrap();
    let store = base.join("store.sqlite");
    super::test_store::begun(&store);
    let mut child = std::process::Command::new(std::env::current_exe().unwrap());
    child
        .args(["--exact", "code_rule_dsl::logic::plan::corpus::tests::one_corpus_run_for_a_parent", "--ignored", "--test-threads", "1", "--nocapture"])
        .env("RERAIL_TAPE_CACHE", &store)
        .env("RERAIL_CHILD_RUN", &src)
        .env("RERAIL_CHILD_OUT", base.join("out"))
        .env("RERAIL_CHILD_PROGRAM", &program)
        .env("RERAIL_COSTS", base.join("costs.sqlite"))
        .env("RERAIL_IMAGE_STORE", base.join("images"))
        .env("RERAIL_SQL_STRICT", "1");
    let output = super::switches::started(|| child.output()).unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    let fault: Vec<&str> = stderr.lines().skip_while(|l| !l.starts_with("rerail: RERAIL_SQL_STRICT")).take(4).collect();
    assert!(output.status.success(), "the run's process: {}; {}", output.status, if fault.is_empty() { stderr.lines().rev().take(20).collect::<Vec<_>>().join("\n") } else { fault.join("\n") });
    let rows = crate::code_rule_dsl::logic::plan::output::shown(&base.join("out"), "plain").unwrap();
    assert_eq!(rows.len(), 2, "`__y__` and `z`, not the mangled `__x`: {rows:?}");
}

/// One corpus run in a process of its own, for `the_run_after_a_cold_one_writes_nothing`.
#[test]
#[ignore = "a parent test runs it in a process of its own"]
fn one_corpus_run_for_a_parent() {
    let (Some(src), Some(out)) = (std::env::var_os("RERAIL_CHILD_RUN"), std::env::var_os("RERAIL_CHILD_OUT")) else { return };
    // `RERAIL_CHILD_PROGRAM=<file.rerail>`: that rule file, else the pickle pack's.
    let rules = crate::source_tree::native().join("../packs/python/rules");
    let file = std::env::var_os("RERAIL_CHILD_PROGRAM").map_or_else(|| rules.join("bandit-b301-pickle.rerail"), std::path::PathBuf::from);
    let program = crate::code_rule_dsl::logic::settings::program_text(&file).unwrap();
    // `RERAIL_CHILD_RUNS=<n>`: n runs in this one process, as a daemon's or `repeat`'s; under `RERAIL_CHILD_SESSION`,
    // runs of one session.
    let runs: usize = std::env::var("RERAIL_CHILD_RUNS").ok().and_then(|n| n.parse().ok()).unwrap_or(1);
    let _session = std::env::var_os("RERAIL_CHILD_SESSION").map(|dir| super::session::start(std::path::Path::new(&dir)).unwrap());
    for _ in 0..runs {
        super::run_all(&[program.as_str()], std::path::Path::new(&src), std::path::Path::new(&out), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    }
}

/// A second run in one process names what the first named: no manifest of its own. Its process-memory answers (the
/// planning choices kept, the groups of automata kept) skipped the store reads that named their sources, so its
/// manifest left them out, and the next process's run, naming them again, recorded one more. Each process is started
/// holding the switches (`switches::started`): the process of two is started while another thread holds a switch, as
/// `cross_file_rows_are_memoised_per_import_component` holds `RERAIL_INLINE_ONLY`, and takes none of it (it took it,
/// ran another plan and recorded two manifests of its own).
#[test]
fn a_second_run_in_one_process_records_the_first_runs_manifest() {
    // Its runs compare with each other: the switches held over all of them (`switches::reading`), or a test setting
    // its own on another thread (`RERAIL_INLINE_ONLY`, `RERAIL_CROSS_MEMO`) gave one run a mode another had not. Its
    // child processes take them as they start.
    let mut switches = Some(super::switches::reading());
    let temp = tempfile::tempdir().unwrap();
    let kept = std::env::var_os("RERAIL_TEST_KEEP").map(std::path::PathBuf::from);
    let base = kept.as_deref().unwrap_or(temp.path());
    let src = base.join("src");
    std::fs::create_dir_all(src.join("pkg")).unwrap();
    std::fs::write(src.join("pkg/__init__.py"), "").unwrap();
    std::fs::write(src.join("pkg/loader.py"), "import pickle as p\n\ndef load(b):\n    return p.loads(b)\n").unwrap();
    std::fs::write(src.join("main.py"), "from pkg.loader import load\nload(b'x')\n").unwrap();
    let store = base.join("store.sqlite");
    // Begun from the template (`test_store::begun`): its child processes would each fill an empty one first.
    super::test_store::begun(&store);
    let manifests = || -> Vec<(Vec<u8>, Vec<u8>)> {
        let db = rusqlite::Connection::open(&store).unwrap();
        crate::content_store::install_kept_tables(&db).unwrap();
        let mut rows: Vec<(Vec<u8>, Vec<u8>)> = db.prepare("SELECT digest, sources FROM corpus_manifests").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().flatten().collect();
        rows.sort();
        rows
    };
    let run = |runs: usize| {
        let mut child = std::process::Command::new(std::env::current_exe().unwrap());
        child
            .args(["--exact", "code_rule_dsl::logic::plan::corpus::tests::one_corpus_run_for_a_parent", "--ignored", "--test-threads", "1", "--nocapture"])
            .env("RERAIL_TAPE_CACHE", &store)
            .env("RERAIL_CHILD_RUN", &src)
            .env("RERAIL_CHILD_OUT", base.join("out"))
            .env("RERAIL_CHILD_RUNS", runs.to_string());
        let output = super::switches::started(|| child.output()).unwrap();
        assert!(output.status.success(), "the runs' process: {}", output.status);
    };
    // A process first keeps phase 0's graphs as images (decision 0246): every later run reads them, and so names none
    // of the bootstrap run's plans (`phase0::Images`). Without it, the baseline's run derived the graphs and named
    // those plans, which the runs after it, reading the images, do not.
    run(1);
    // A process of one run: what a run names.
    run(1);
    let one = manifests();
    // A process of two: the second names the same. Another test's switch is held as it is started.
    beside_a_switch(("RERAIL_INLINE_ONLY", "near"), &mut switches, || run(2));
    let two = manifests();
    let new: Vec<&(Vec<u8>, Vec<u8>)> = two.iter().filter(|m| !one.contains(m)).collect();
    assert!(new.is_empty(), "each run named what a process's first run names: no manifest of its own ({} new)", new.len());
}

/// Decision 0275: one program handed to its run (`run_read`) is hidden once and kept under its texts' digest, as a
/// pack is: the hidden program read back is the one hiding makes, and a second combine is the store's.
#[test]
fn a_handed_programs_hidden_form_is_kept_under_its_texts() {
    let src = "#include \"core.rerail\"\n.decl defs(s: symbol)\ndefs(x) :- kind(n, \"function_definition\"), field(n, \"name\", i), text(i, x).\n.output defs\n";
    let read = crate::code_rule_dsl::logic::rr::parse_version(src).unwrap();
    let (made, hidden, kept) = super::combine_handed(&read).unwrap();
    let id = |v: &std::sync::Arc<crate::code_rule_dsl::logic::program_image::Version>| (v.size(), v.digest());
    assert_eq!(id(&made), id(&hidden), "a miss hides the program handed: {}", crate::code_rule_dsl::logic::program_image::differences(&made, &hidden));
    assert_eq!(kept.as_ref().map(id), Some(id(&hidden)), "kept under the texts' digest, read back as hidden");
    let (again, _, _) = super::combine_handed(&read).unwrap();
    assert_eq!(id(&again), id(&hidden), "the store's, the second time");
}

/// Two programs combined with the library they share stratify (decision 0174, E32): PYI062's `literal_down` negates
/// `typing_subscript`, which reads `value` through `exports`. The node attributes are answered on request over
/// the combined program's readers; each part lowered alone made `rr_value_req` read `literal_leaf`, recursive
/// with `value` through that negation, and the pair was refused as not stratifiable.
#[test]
fn a_pair_of_programs_asking_for_an_attribute_through_the_library_stratifies() {
    use crate::code_rule_dsl::typing::file_local::Binding;
    let dir = std::env::temp_dir().join(format!("rerail-pyi062-pyi059-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("src/a.py"), "from typing import Generic, Literal, TypeVar\nT = TypeVar('T')\nx: Literal[1, 1]\nclass C(Generic[T], int): pass\n").unwrap();
    let rules = crate::source_tree::native().join("../packs/python/rules");
    let programs: Vec<String> = ["ruff-pyi062-duplicate-literal-member.rerail", "ruff-pyi059-generic-not-last-base-class.rerail"]
        .iter()
        .map(|r| crate::code_rule_dsl::logic::settings::program_text(&rules.join(r)).unwrap())
        .collect();
    let out = dir.join("out");
    let ran = super::run_all(&programs.iter().map(String::as_str).collect::<Vec<_>>(), &dir.join("src"), &out, "program", Binding::Cpu, 1 << 18);
    let findings = format!("{:?}", crate::code_rule_dsl::logic::plan::output::shown(&out, "violation").unwrap_or_default());
    let _ = std::fs::remove_dir_all(&dir);
    ran.unwrap();
    assert!(findings.contains("PYI062") && findings.contains("PYI059"), "both rules' findings: {findings}");
}

/// Programs combined that make guests are each hidden alone; each part's on-request rewrite (decision 0174) is undone
/// before that, not after: hiding copied `token`'s answer rules into its grammar-scoped copy (`rr_in_<g>_token`),
/// the undo then dropped the inputs they read (`rr_token_anon`, `rr_token_named`), and the combined run failed on an
/// undeclared relation (Q67: these three of the data-layer pack, on any file).
#[test]
#[ignore = "data-layer packs disabled (packs/data-layer/DISABLED.md)"]
fn programs_hidden_alone_keep_their_attribute_copies_declared() {
    use crate::code_rule_dsl::typing::file_local::Binding;
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("token-copies");
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("src/a.py"), "def f(x: int) -> int:\n    if x is not None:\n        return 1\n    return 0\n").unwrap();
    // Pack test data (`packs/data-layer/upstream/lint/`, not in git since 5e0b69a104): pulled, or the test says so.
    let rules = crate::code_rule_dsl::test_support::pack_test_data("packs/data-layer/upstream/lint/authored/packs/data-layer/candidates/datalog/authored");
    let programs: Vec<String> = ["data-layer-schema-bootstrap-contracts.rerail", "data-layer-unresolved-forward-refs.rerail", "data-layer-versioned-merged-identity.rerail"]
        .iter()
        .map(|r| crate::code_rule_dsl::logic::settings::program_text(&rules.join(r)).unwrap())
        .collect();
    let ran = super::run_all(&programs.iter().map(String::as_str).collect::<Vec<_>>(), &dir.join("src"), &dir.join("out"), "program", Binding::Cpu, 1 << 18);
    let _ = std::fs::remove_dir_all(&dir);
    ran.unwrap();
}

/// A text test over `node_text` whose rule reads what the cross-file part gives (`passes` reads `used`, the names of
/// `uses`, which joins two files) gives a run's outputs with an empty store after each edit, and no cross-file stratum
/// made natively is derived again. The cross part reads no base relation (decision 0727): it hands on the used names,
/// a relation of names, and each file tests its own definitions' texts.
#[test]
fn a_cross_file_text_test_is_maintained_as_a_filter() {
    let marker = format!("# {:?}\n", std::time::SystemTime::now());
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("text-filter");
    std::fs::create_dir_all(&dir).unwrap();
    let write = |file: &str, body: &str| std::fs::write(dir.join(file), format!("{marker}{body}")).unwrap();
    write("a.py", "def f():\n    pass\ndef k():\n    return 1\n");
    write("b.py", "from a import f\ndef g():\n    pass\n");
    write("c.py", "def h():\n    pass\n");
    let rule = dir.join("named.rerail");
    std::fs::write(&rule, r#"
.decl def(n: node, q: symbol)
def(n, @dot(m, x)) :- kind(n, "function_definition"), field(n, "name", c), text(c, x), docof(n, d), doc(d, _, m).
.decl imp(n: node, q: symbol)
imp(n, @dot(m, x)) :- kind(n, "import_from_statement"), field(n, "module_name", mn), text(mn, m), field(n, "name", xn), text(xn, x).
.decl def_at(d: doc, q: symbol)
def_at(d, q) :- def(f, q), docof(f, d).
.decl imp_at(d: doc, q: symbol)
imp_at(d, q) :- imp(n, q), docof(n, d).
.decl uses(a: number, q: symbol) cross_file
uses(a, q) :- imp_at(a, q), def_at(_, q).
.decl used(q: symbol) staged
used(q) :- uses(_, q).
.decl passes(f: node)
passes(f) :- def(f, q), used(q), node_text(f, t), contains("pass", t).
.output passes
"#).unwrap();
    let text = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    let out = dir.join("out");
    use crate::code_rule_dsl::typing::file_local::Binding;
    let run = |store: &str| {
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join(store)));
        let report = super::run(&text, &dir, None, &out, "program", Binding::Cpu, 1 << 18).unwrap();
        (report, crate::code_rule_dsl::logic::plan::output::shown(&out, "passes").unwrap())
    };
    run("kept.sqlite");
    let edits = [
        ("c.py", "from a import k\ndef h():\n    pass\n"),
        ("b.py", "from a import f\nfrom a import k\ndef g():\n    pass\n"),
        ("a.py", "def f():\n    return 2\ndef k():\n    pass\n"),
        ("b.py", "def g():\n    pass\n"),
    ];
    let mut tested = false;
    let n = edits.len();
    for (i, (file, body)) in edits.into_iter().enumerate() {
        write(file, body);
        let (report, rows) = run("kept.sqlite");
        if super::fresh_tier::compared(i, n) {
            let (_, fresh) = run(&format!("fresh{i}.sqlite"));
            assert_eq!(rows, fresh, "after edit {i} ({file})");
        }
        // The program's one native is the text test.
        assert!(!report.cross_again.contains_key("a relation made natively"), "edit {i}: the text test is maintained, not derived again: {:?}", report.cross_again);
        tested |= report.text.0 > 0;
    }
    assert!(tested, "the program has a text test");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A text a `join` makes, read by `cat(w, ":", j)`, gives its row in a store where neither text is an atom yet. The cat
/// checks `j` against the text it recovers from `m`: a test of a bound slot, whose `j` the walk made and deferred
/// (`Deferred`). Looked up as a probe's text, a deferred text was no atom, and the row was dropped: phase 0 planned no
/// module of two files (`core:a+b`), and every program reading one failed ("in no module of phase 0's plan").
#[test]
fn a_cat_of_a_text_its_join_made_keeps_its_row() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("cat-of-join");
    std::fs::create_dir_all(dir.join("corpus")).unwrap();
    // Texts no store holds: the joined texts and the names are made in this run.
    let nonce = format!("{:x}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos());
    let program = format!(r#"
.decl g(p: symbol)
.decl member(p: symbol, q: symbol)
.decl name(p: symbol, m: symbol) cross_file
g("a"). g("b"). g("c").
member("a", "x1{nonce}"). member("a", "x2{nonce}"). member("b", "y{nonce}"). member("c", "z1{nonce}"). member("c", "z2{nonce}"). member("c", "z3{nonce}").
name(p, m) :- g(p), j = join q by q sep "+" : {{ member(p, q) }}, m = cat("core", ":", j).
.output name
"#);
    let out = dir.join("out");
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    super::run(&program, &dir.join("corpus"), None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    let mut rows = crate::code_rule_dsl::logic::plan::output::shown(&out, "name").unwrap();
    rows.sort();
    let _ = std::fs::remove_dir_all(&dir);
    let want: Vec<Vec<String>> = vec![
        vec!["a".into(), format!("core:x1{nonce}+x2{nonce}")],
        vec!["b".into(), format!("core:y{nonce}")],
        vec!["c".into(), format!("core:z1{nonce}+z2{nonce}+z3{nonce}")],
    ];
    assert_eq!(rows, want, "each group's name, its members joined");
}

/// A cross-file reader of a node's text (`passes` reads `uses`, which joins two files) finds it (O-cross-file-answers):
/// its request is narrowed to the node's own document (`file_local::requests_file_local`, the hub's work-queue
/// question 2, option a), at `def(f, q)`, so the text is answered in the chunk that holds it. Asked in
/// the cross-file part, the chunk's batch was gone and the text was empty: no row.
#[test]
fn a_cross_file_reader_finds_the_text_of_another_files_node() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("cross-text");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.py"), "def f():\n    pass\ndef k():\n    return 1\n").unwrap();
    std::fs::write(dir.join("b.py"), "from a import f\nfrom a import k\n").unwrap();
    let rule = dir.join("named.rerail");
    std::fs::write(&rule, r#"
.decl def(n: node, q: symbol)
def(n, @dot(m, x)) :- kind(n, "function_definition"), field(n, "name", c), text(c, x), docof(n, d), doc(d, _, m).
.decl imp(n: node, q: symbol)
imp(n, @dot(m, x)) :- kind(n, "import_from_statement"), field(n, "module_name", mn), text(mn, m), field(n, "name", xn), text(xn, x).
.decl def_at(d: doc, q: symbol)
def_at(d, q) :- def(f, q), docof(f, d).
.decl imp_at(d: doc, q: symbol)
imp_at(d, q) :- imp(n, q), docof(n, d).
.decl uses(a: number, q: symbol) cross_file
uses(a, q) :- imp_at(a, q), def_at(_, q).
.decl used(q: symbol) staged
used(q) :- uses(_, q).
.decl passes(f: node)
passes(f) :- def(f, q), used(q), node_text(f, t), contains("pass", t).
.output passes
"#).unwrap();
    let text = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    let out = dir.join("out");
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    super::run(&text, &dir, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    // The output is its image (decision 0239): read back as rows, not a .csv.
    let rows = crate::code_rule_dsl::logic::plan::output::shown(&out, "passes").unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(rows.len(), 1, "f, whose body is `pass`, and not k: {rows:?}");
}

/// Every switch the lowering and preparation sources read is classified: it changes the prepared program (in its key,
/// `corpus::PREPARING`) or does not (`NOT_PREPARING`). An unlisted one would let a program prepared under
/// one value be reused under another, or make a session's next run cold.
#[test]
fn every_switch_lowering_reads_is_classified() {
    /// The switches combining, lowering and preparation read that change no prepared program: checks, dumps, traces
    /// and profiles, the store's and the cost model's paths, the session's binding.
    const NOT_PREPARING: &[&str] = &[
        "RERAIL_BLESS_CENSUS",
        "RERAIL_IDEMPOTENCY_DUMP",
        "RERAIL_MAGIC_CHECK",
        "RERAIL_MERGE_WHY",
        "RERAIL_SPLIT_CHECK",
        "RERAIL_SPLIT_DUMP",
        "RERAIL_NODE_CROSSINGS",
        "RERAIL_DEMAND_DUMP",
        "RERAIL_PREPARED_TRACE",
        // Whether the program reads the relations its stage derives from the stage's entries (decision 0734): the cut
        // of the run's file-local part, made after the program is prepared; the prepared program is the same.
        "RERAIL_STAGE_SHARED",
        // How the combine's link is made (decision 0373): spliced into the last one, linked whole, or both and compared;
        // the program is the same (`check` asserts it).
        "RERAIL_COMBINE_LINK",
        // How the combine's tail is run (decision 0393): kept, whole, or both and compared; the program is the same
        // (`check` asserts it).
        "RERAIL_COMBINE_TAIL",
        // A measurement aid: the program as the passes before lowering leave it, written to a directory.
        "RERAIL_FRONT_DUMP",
        // A measurement aid (decision 0173): each version a program takes, written to a directory; the program is the same.
        "RERAIL_VERSION_TRACE",
        // A profile's live heap by allocating stack (`heap-frames.tsv`): a diagnostic; the program is the same.
        "RERAIL_HEAP_FRAMES",
        "RERAIL_SPIKE_PROJECTION",
        // A measurement aid (decision 0725): the asks of the exported relations, recorded; the program is the same.
        "RERAIL_ASKS",
        // A diagnostic: a refused component's members, printed (`front::unstratified_trace`).
        "RERAIL_STRATA_COUNTS",
        "RERAIL_TAPE_CACHE",
        // Where rule images are read from, kept and exported (decision 0264): an image is the program's stored form,
        // keyed by its bytes' digest, so the program is the same wherever it is found, or with no image at all.
        "RERAIL_SHIPPED_IMAGES",
        "RERAIL_IMAGE_STORE",
        "RERAIL_EXPORT_IMAGES",
        "RERAIL_MODULE_IMAGES",
        "RERAIL_DUMP_PROGRAMS",
        "RERAIL_TIMELINE",
        "RERAIL_PROFILE",
        "RERAIL_SQL_STRICT",
        "RERAIL_WARM",
        "RERAIL_MEMO_PROGRAM_DUMP",
        "RERAIL_STATS_KEEP_TRACE",
        // A measurement aid: writes each program made from another to a trace directory (`version_trace`).
        "RERAIL_VERSION_TRACE",
        "RERAIL_SESSION",
        // The library's directory: its files' paths and digests are in the texts' digest (the module graph).
        "RERAIL_RR_LIB",
        // The cost model's file: its estimates steer plan choices, which keep the program's meaning (`plan::run`).
        "RERAIL_COSTS",
        // The join model (decision 0354): its prices choose among a line's candidate orders, as the cost model's do.
        "RERAIL_JOIN_MODEL",
        // Keyed through what it adds: the observer's facts (the source files), which the prepared key hashes.
        "RERAIL_SOURCES_PHASE",
        // Where rule images are read from and kept (decision 0246 §6): an image is keyed by its text, its scope and
        // the format, so whichever store gives it, it is the same program; off, the text is lowered again.
        "RERAIL_MODULE_IMAGES",
        "RERAIL_IMAGE_STORE",
        "RERAIL_SHIPPED_IMAGES",
        // A bundle's export: the images written beside the store as well.
        "RERAIL_EXPORT_IMAGES",
        // A measurement aid (decision 0173): each version written out, the program unchanged.
        "RERAIL_VERSION_TRACE",
    ];
    // Every switch named, however it is read (`var`, `var_os`, a constant, a helper's argument).
    let read = regex::Regex::new(r#""(RERAIL_[A-Z0-9_]+)""#).unwrap();
    // A file's own test module (`#[cfg(test)]`, `#[cfg(all(test, …))]`), which ends it.
    let test_module = regex::Regex::new(r"\n#\[cfg\([^\]]*\btest\b[^\]]*\)\]\n(?:pub(?:\([^)]*\))? )?mod tests\b").unwrap();
    let sources = |places: &[&str]| -> Vec<(String, String)> {
        let mut files = Vec::new();
        // Each place in every crate that keeps a part of it.
        let found = |p: &&str| crate::source_tree::source_paths(&if *p == "." { "code_rule_dsl".to_owned() } else { format!("code_rule_dsl/{p}") });
        let missing: Vec<&&str> = places.iter().filter(|p| found(p).is_empty()).collect();
        assert!(missing.is_empty(), "places that are gone: {missing:?}");
        let mut pending: Vec<std::path::PathBuf> = places.iter().flat_map(found).collect();
        while let Some(p) = pending.pop() {
            if p.is_dir() {
                pending.extend(std::fs::read_dir(&p).unwrap().map(|e| e.unwrap().path()));
            } else if p.extension().is_some_and(|e| e == "rs") && !p.file_name().unwrap().to_string_lossy().contains("tests") {
                // Up to its own test module, as a test file is left out: a test's switches (a child process's) key
                // no program.
                let mut text = std::fs::read_to_string(&p).unwrap();
                if let Some(m) = test_module.find(&text) {
                    text.truncate(m.start());
                }
                // Named by its path under `code_rule_dsl`, whichever crate keeps it.
                let name = p.to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/");
                files.push((name.rsplit_once("/src/code_rule_dsl/").map_or(name.clone(), |(_, under)| under.to_owned()), text));
            }
        }
        files
    };
    // A switch read through a helper (`syntax::definition_ids()` for `RERAIL_NODE_IDS`) is read where the helper is
    // called: every short function of the tree (under 20 lines) that names a switch, by a name no other function has.
    let accessors: std::collections::HashMap<String, Vec<String>> = {
        let every = sources(&["."]);
        let fn_start = regex::Regex::new(r"(?m)^[ \t]*(?:pub(?:\([^)]*\))? )?(?:const )?fn ([a-z_][a-z0-9_]*)").unwrap();
        let mut found: std::collections::HashMap<String, (usize, Vec<String>)> = std::collections::HashMap::new();
        for (_, text) in &every {
            let starts: Vec<(usize, String)> = fn_start.captures_iter(text).map(|c| (c.get(0).unwrap().start(), c[1].to_owned())).collect();
            for (i, (at, name)) in starts.iter().enumerate() {
                let end = starts.get(i + 1).map_or(text.len(), |n| n.0);
                let body = &text[*at..end];
                let switches: Vec<String> = read.captures_iter(body).map(|c| c[1].to_owned()).collect();
                let e = found.entry(name.clone()).or_insert((0, Vec::new()));
                e.0 += 1;
                if body.lines().count() < 20 {
                    e.1.extend(switches);
                }
            }
        }
        found.into_iter().filter(|(_, (n, sw))| *n == 1 && !sw.is_empty()).map(|(name, (_, sw))| (name, sw)).collect()
    };
    let call = regex::Regex::new(r"\b([a-z_][a-z0-9_]*)\(").unwrap();
    let reads = |text: &str| -> Vec<String> {
        let mut all: Vec<String> = read.captures_iter(text).map(|c| c[1].to_owned()).collect();
        for c in call.captures_iter(text) {
            let before = &text[..c.get(0).unwrap().start()];
            if !before.ends_with("fn ") {
                all.extend(accessors.get(&c[1]).into_iter().flatten().cloned());
            }
        }
        all
    };
    // `corpus.rs` itself: its preparation (`run_observed` up to the prepared program); and the corpus's base
    // (`corpus/base.rs`, rerail-rr-root's), whose `combine_tail` combines the texts.
    let corpus = std::fs::read_to_string(crate::source_tree::source_file("code_rule_dsl/logic/plan/corpus.rs")).unwrap();
    let base = std::fs::read_to_string(crate::source_tree::source_file("code_rule_dsl/logic/plan/corpus/base.rs")).unwrap();
    let region_of = |file: &str, text: &str, from: &str, to: &str| -> String {
        let a = text.find(from).unwrap_or_else(|| panic!("{file} has no {from:?}"));
        let b = a + text[a..].find(to).unwrap_or_else(|| panic!("{file} has no {to:?} after {from:?}"));
        text[a..b].to_owned()
    };
    let region = |from: &str, to: &str| region_of("corpus.rs", &corpus, from, to);
    let base_region = |from: &str, to: &str| region_of("corpus/base.rs", &base, from, to);
    // Combining: `combine_tail` (its link, `combine_linked_as`, and its tail, `tail_version`), what it calls that
    // reads a switch (`scoping`, the tail's passes), the `.rerail` lowering its `rr::parse` runs (`logic/rr`,
    // `front`), and `answers_where_documents_are_version`. The combined program is kept under `COMBINING` alone. The
    // program's own demand is preparation's: it judges an answer on the split it makes (`Deferral::with_round_undone`).
    let mut combining = sources(&[
        "logic/rr", "logic/front.rs", "logic/front", "logic/plan/corpus/scoping.rs", "logic/plan/corpus/preparation/whole.rs",
        "logic/plan/corpus/preparation/on_request.rs", "logic/plan/corpus/preparation/hide.rs", "logic/plan/corpus/link.rs",
    ]);
    combining.push(("corpus/base.rs, answers_where_documents_are_version".to_owned(), base_region("\npub fn answers_where_documents_are_version(", "\n/// The programs `programs` linked into one")));
    combining.push(("corpus/base.rs, combine_tail".to_owned(), base_region("\npub fn combine_tail(", "\n}\n")));
    combining.push(("corpus/base.rs, the combine's tail".to_owned(), base_region("\npub enum Tail {", "\n/// The programs `programs` linked into one")));
    // The link: `combine_linked_as`, its modes, `combine_linked_spliced` and the splice (`combine_spliced`).
    combining.push(("corpus/base.rs, combine_linked_as".to_owned(), base_region("\npub fn combine_linked_as<", "Ok((all, Tail::Many { hide, policies, kept }))")));
    // Preparing: `run_observed` up to the prepared program, what it calls that reads a switch (memo,
    // session, profile, costs) and the passes. The prepared key holds `PREPARING` and the combined program's
    // key. Not `plan/keeps.rs` and `plan/choices.rs`: what a relation keeps is chosen in `plan::run` and kept under
    // `choices::key`, which holds the switches those read (`RERAIL_INLINE`, `RERAIL_INLINE_ONLY`,
    // `RERAIL_OBSERVED_STEPS`).
    let mut preparing = sources(&[
        // The tree passes that were `logic/simplify.rs` and `logic/magic.rs` are the preparation's now (0276 step 6).
        "logic/strings.rs", "logic/reach_form.rs", "logic/magic", "logic/plan/lower.rs",
        "logic/plan/corpus/import_closure.rs", "logic/plan/corpus/hiding.rs", "logic/plan/corpus/memo.rs", "logic/plan/corpus/prepared.rs",
        // Its passes, on the version (`preparation`): the front's, the lowering's and the merges, and
        // the combine's fact spaces.
        "logic/plan/corpus/preparation.rs", "logic/plan/corpus/preparation",
        "logic/plan/corpus/session.rs", "logic/profile.rs", "logic/costs.rs", "typing/file_local.rs", "typing/file_local",
    ]);
    preparing.push(("corpus.rs, run_observed's preparation".to_owned(), region("\nfn run_observed(", "Arc::new(Prepared {")));
    let mut unlisted = std::collections::BTreeSet::new();
    let mut seen = std::collections::BTreeSet::new();
    for (files, allowed) in [(&combining, vec![super::COMBINING]), (&preparing, vec![super::COMBINING, super::PREPARING])] {
        for (name, text) in files.iter() {
            for switch in reads(text) {
                seen.insert(switch.clone());
                if !allowed.iter().any(|l| l.contains(&switch.as_str())) && !NOT_PREPARING.contains(&switch.as_str()) {
                    let list = if allowed.len() == 1 { "COMBINING" } else { "PREPARING" };
                    unlisted.insert(format!("{switch} in {name} (wants {list})"));
                }
            }
        }
    }
    assert!(unlisted.is_empty(), "switches read in combining or preparing, in neither its list nor NOT_PREPARING: {unlisted:?}");
    // And the other way: a listed switch keys what it changes, read in combining or preparing, or after them by what
    // hangs off the prepared key (the run's extraction: `with_long_text_parts`'s text nodes and anchors, the span
    // prefilter, both in `facts/vtab/syntax.rs`; the rest of `run_observed`). One read nowhere there keys nothing it
    // changes: a session's next run cold for nothing.
    for text in sources(&["facts/vtab/syntax.rs"]).into_iter().map(|(_, t)| t).chain([region("\nfn run_observed(", "\n}\n")]) {
        seen.extend(reads(&text));
    }
    let unread: Vec<&str> = super::COMBINING.iter().chain(super::PREPARING).copied().filter(|s| !seen.contains(*s)).collect();
    assert!(unread.is_empty(), "switches listed as combining or preparing that nothing there reads: {unread:?}");
}

/// Q22, a guard: a run after a rule's edit parses no file the last run read. The edit makes a new lane (the programs'
/// texts) and plan, and the tapes are found by the root's last runs (`root_sources`), read before the first wave
/// (decision 0104). It regressed unseen: the tapes were looked up by lane, which every edit changes. A tape value's
/// tape is found the same way (decision 0431 R6, `a_run_stores_its_tape_values_by_their_text`).
#[test]
fn an_edit_parses_no_file_the_last_run_read() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("file-tapes");
    let _ = std::fs::remove_dir_all(&dir);
    let ws = dir.join("ws");
    std::fs::create_dir_all(&ws).unwrap();
    std::fs::write(ws.join("a.py"), "from typing import List, Optional\n\nx: \"List[int]\" = []\n\ndef f(a: \"Optional[Foo]\") -> \"Baz\":\n    pass\n").unwrap();
    std::fs::write(ws.join("b.py"), "y: \"Optional[int]\" = None\n").unwrap();
    let program = |extra: &str| format!(r#"
.decl node(d: number, n: node, kind: symbol, start: number, end: number)
.decl text(n: node, s: symbol)
.decl names(x: symbol)
names(x) :- string_annotation(n), parsed(n, "annotation", r), within(m, r), node(_, m, "identifier", _, _), text(m, x){extra}.
.output names
"#);
    let out = dir.join("out");
    let run = |text: &str| {
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
        super::run(text, &ws, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap()
    };
    // The first run's files are parsed by its sources phase, which runs first, and found by the run itself.
    let first = run(&program(""));
    assert_eq!(first.file_tapes.0 + first.file_tapes.1, 2, "{:?}", first.file_tapes);
    // An edited rule: a new lane and plan; the files are as they were.
    let edited = run(&program(", x != \"q22\""));
    assert_eq!(edited.file_tapes.1, 0, "no file is parsed again (found, parsed): {:?}", edited.file_tapes);
    assert!(edited.file_tapes.0 > 0, "the files' tapes are the last run's: {:?}", edited.file_tapes);
    // And again: a run that found its tapes names them, so the next finds them too.
    let again = run(&program(", x != \"q22b\""));
    assert_eq!(again.file_tapes.1, 0, "{:?}", again.file_tapes);
    assert!(again.file_tapes.0 > 0, "{:?}", again.file_tapes);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The relations `head`'s rules read, in a combined program.
fn reads_of(v: &crate::code_rule_dsl::logic::program_image::Version, head: &str) -> Vec<String> {
    v.heads_and_reads().into_iter().filter(|(h, _)| h == head).flat_map(|(_, reads)| reads.into_iter().map(|(_, r)| r)).collect()
}

/// Decision 0431 R6's runs: a workspace, a store, and a run of `names` (the annotations' identifiers, plus `extra` in
/// the rule's body) over it, giving the run's report.
fn tape_value_runs(name: &str, files: &[(&str, &str)]) -> (std::path::PathBuf, impl Fn(&str) -> super::Report) {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension(name);
    let _ = std::fs::remove_dir_all(&dir);
    let ws = dir.join("ws");
    std::fs::create_dir_all(&ws).unwrap();
    for (path, text) in files {
        std::fs::write(ws.join(path), text).unwrap();
    }
    let (d, w) = (dir.clone(), ws.clone());
    let run = move |extra: &str| {
        let program = format!(r#"
.decl names(x: symbol)
names(x) :- string_annotation(n), parsed(n, "annotation", r), within(m, r), kind(m, "identifier"), text(m, x){extra}.
.output names
"#);
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(d.join("store.sqlite")));
        super::run(&program, &w, None, &d.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap()
    };
    (dir, run)
}

/// Decision 0431 R7's program: a cross-file rule (`refers`) joins an annotation's identifier (a node of its tape value,
/// `guest_of`) in one file with a class of that name in another, by the name and the class's file (no node crosses,
/// decision 0677). The identifier's facts are its file's: each file gives its annotations' names and lines through the
/// string (`ann_line`, by `guest_place`) and its path (`doc_path`), and `shown` joins them with `refers`, so the cross
/// part reads no base relation (decision 0727).
const CROSS_FILE_VALUES: &str = r#"
.decl ann_node(m: node, x: symbol)
ann_node(m, x) :- string_annotation(n), parsed(n, "annotation", _), guest_of(m, n), kind(m, "identifier"), text(m, x).
.decl cls(c: node, x: symbol)
cls(c, x) :- kind(c, "class_definition"), field(c, "name", i), text(i, x).
.decl ann_at(x: symbol, a: doc)
ann_at(x, a) :- ann_node(m, x), docof(m, a).
.decl cls_at(x: symbol, d: doc)
cls_at(x, d) :- cls(c, x), docof(c, d).
.decl refers(x: symbol, d: number) cross_file
refers(x, d) :- ann_at(x, _), cls_at(x, d).
.decl ann_line(d: doc, x: symbol, l: number)
ann_line(d, x, l) :- ann_node(m, x), guest_place(m, _, l, _), docof(m, d).
.decl doc_path(d: doc, p: symbol)
doc_path(d, p) :- doc(d, p, _).
.decl shown(x: symbol, p: symbol, l: number) cross_file
shown(x, p, l) :- ann_line(_, x, l), refers(x, d), doc_path(d, p).
.output shown
"#;

/// A run of `CROSS_FILE_VALUES` over `ws` in the store and output of `dir`: its report and `shown`'s rows.
fn cross_file_values_run(dir: &std::path::Path) -> (super::Report, Vec<Vec<String>>) {
    crate::install_store_functions();
    let rule = dir.join("program.rerail");
    std::fs::write(&rule, CROSS_FILE_VALUES).unwrap();
    let program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let report = super::run(&program, &dir.join("ws"), None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    let rows = super::super::output::Outputs::open(&dir.join("out")).unwrap().get("shown").map(|r| r.shown()).unwrap_or_default();
    (report, rows)
}

/// Decision 0431 R7: a file read from the memo has its tape values for a cross-file rule. `a.py` is not edited, so
/// the second run reads it from the memo; its annotation's line, which its file's tape value gave (`ann_line`), is
/// still there, and the rows are a fresh run's.
#[test]
fn a_file_read_from_the_memo_has_its_tape_values_for_a_cross_file_rule() {
    let files = [("a.py", "x: \"Foo\" = 1\n"), ("b.py", "class Foo:\n    pass\n")];
    let make = |name: &str| {
        let dir = crate::code_rule_dsl::fixtures::temp().with_extension(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("ws")).unwrap();
        for (path, text) in files {
            std::fs::write(dir.join("ws").join(path), text).unwrap();
        }
        dir
    };
    let dir = make("r7-values");
    let (_, first) = cross_file_values_run(&dir);
    assert_eq!(first, [["Foo", "b.py", "1"]].map(|r| r.map(str::to_owned).to_vec()).to_vec(), "a full run's rows");
    std::fs::write(dir.join("ws/b.py"), "# an edit\nclass Foo:\n    pass\n").unwrap();
    let (edited, rows) = cross_file_values_run(&dir);
    assert_eq!(edited.memo.0, 1, "a.py is read from the memo: {:?}", edited.memo);
    assert_eq!(edited.guest_parses, 0, "no text is parsed: {}", edited.guest_parses);
    let fresh = make("r7-values-fresh");
    std::fs::write(fresh.join("ws/b.py"), "# an edit\nclass Foo:\n    pass\n").unwrap();
    let (_, want) = cross_file_values_run(&fresh);
    assert_eq!(rows, want, "a.py's tape value, read from the memo, is a fresh run's");
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&fresh);
}

/// A stage of a count of classes by name (`known`, declared `cross_file staged`: it counts every file's `named`, and a
/// file's rule reads it, decision 0729 rule 4), and the program left: `known_at`, at each one class's name. `p`, the
/// file's path, places `named`; `known(x) :- named(x, _), …` reads it through a relation of names
/// (`phases::existence_reads`, `rr_any_named_0`). `def`, below the stage, is read by the program too.
const STAGED_COUNT: &str = r#"
.decl def(f: node, x: symbol)
def(f, x) :- kind(f, "class_definition"), field(f, "name", i), text(i, x).
.decl named(d: doc, x: symbol, p: symbol)
named(d, x, p) :- def(f, x), docof(f, d), doc(d, p, _).
// Counted over every file, and read by each file's `known_at`: declared so (decision 0729 rule 4).
.decl known(x: symbol) cross_file staged
known(x) :- named(_, x, _), n = count : { named(_, x, _) }, n = 1.
.decl known_at(i: node, x: symbol)
known_at(i, x) :- def(f, x), field(f, "name", i), known(x).
.output known_at
"#;

/// A run of `STAGED_COUNT` over `dir`'s workspace in its store: its report and `known_at`'s names, sorted.
fn staged_count_run(dir: &std::path::Path) -> (super::Report, Vec<Vec<String>>) {
    crate::install_store_functions();
    let rule = dir.join("program.rerail");
    std::fs::write(&rule, STAGED_COUNT).unwrap();
    let program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let report = super::run(&program, &dir.join("ws"), None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    let mut rows: Vec<Vec<String>> = super::super::output::Outputs::open(&dir.join("out")).unwrap().get("known_at").map(|r| r.shown().into_iter().map(|r| r[1..].to_vec()).collect()).unwrap_or_default();
    rows.sort();
    (report, rows)
}

/// A fresh directory of `name` with `STAGED_COUNT`'s workspace: `a.py` and `d.py` both define `A`, so only `B` is one
/// class.
fn staged_count_dir(name: &str) -> std::path::PathBuf {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("ws")).unwrap();
    for (path, text) in [("a.py", "class A:\n    pass\n"), ("b.py", "class B:\n    pass\n"), ("c.py", "x = 1\n"), ("d.py", "class A:\n    pass\n")] {
        std::fs::write(dir.join("ws").join(path), text).unwrap();
    }
    dir
}

/// A stage's count of a per-file relation of symbols (`named`, as `rf_named_class` is for `rf_global_class`) keeps the
/// stage's memo: an edit of one file derives that file's rows of the stage again, and reads every other file's from the
/// memo. (Once the count's rows were an export with no location column, and the memo was off.)
#[test]
fn a_count_of_a_relation_of_symbols_reads_its_rows_and_keeps_the_memo() {
    let dir = staged_count_dir("staged-count-memo");
    let (_, first) = staged_count_run(&dir);
    assert_eq!(first, [["B"]].map(|r| r.map(str::to_owned).to_vec()).to_vec(), "a full run's rows");
    std::fs::write(dir.join("ws/c.py"), "x = 2\n").unwrap();
    let (edited, rows) = staged_count_run(&dir);
    assert_eq!(edited.memo.0, edited.files - 1, "every file but the edited one is read from the memo: {:?} of {}", edited.memo, edited.files);
    let staged: Vec<_> = edited.phase_runs.iter().filter(|r| r.name.starts_with("staged_")).collect();
    assert!(!staged.is_empty(), "the count is staged: {:?}", edited.phase_runs.iter().map(|r| &r.name).collect::<Vec<_>>());
    for r in staged {
        assert_eq!(r.report.memo.0, r.report.files - 1, "the stage {} reads every file but the edited one from its memo: {:?} of {}", r.name, r.report.memo, r.report.files);
    }
    assert_eq!(rows, first, "the rows of a run of memo hits are a full run's");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A staged program whose stage reads the rules' reference graph (`python/references.rerail`), with `call_of` below
/// the stage and read by the program too.
const STAGED_REF: &str = r##".language python
.scope include "**/*.py"
#include "python/references.rerail"
.decl call_of(c: node, d: doc, name: symbol)
call_of(c, d, x) :- ast(d, c, {"language": "python", "rule": {"all": [{"kind": "call"}, {"has": {"pattern": "$FN", "field": "function"}}]}}, FN: n), text(n, x).
.decl called(d: doc, name: symbol) cross_file staged  // by the call's document (RR326)
called(d, x) :- call_of(_, d, x), reference_edge(_, _, _).
.decl site(c: node, x: symbol)
site(c, x) :- call_of(c, _, x), called(_, x).
.output site
"##;

/// `STAGED_REF`'s run over a small package, with `env` set: its report and `site`'s rows.
fn staged_ref_run(name: &str, env: &[(&str, &str)]) -> (super::Report, Vec<Vec<String>>) {
    staged_ref_run_of(STAGED_REF, "site", name, env)
}

/// `program`'s run over `STAGED_REF`'s package, with `env` set: its report and `output`'s rows.
fn staged_ref_run_of(program: &str, output: &str, name: &str, env: &[(&str, &str)]) -> (super::Report, Vec<Vec<String>>) {
    crate::install_store_functions();
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension(name);
    let _ = std::fs::remove_dir_all(&dir);
    for (path, text) in idc_package() {
        std::fs::create_dir_all(dir.join("ws").join(&path).parent().unwrap()).unwrap();
        std::fs::write(dir.join("ws").join(&path), text).unwrap();
    }
    let rule = dir.join("program.rerail");
    std::fs::write(&rule, program).unwrap();
    let program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    // The test's own switches (`switches::set`): set in the process, they reached the runs of every test beside it.
    let switches = super::switches::set(env);
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let report = super::run(&program, &dir.join("ws"), None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18);
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = None);
    drop(switches);
    let report = report.unwrap_or_else(|e| panic!("{e}"));
    let mut rows: Vec<Vec<String>> = super::super::output::Outputs::open(&dir.join("out")).unwrap().get(output).map(|r| r.shown()).unwrap_or_default();
    rows.sort();
    let _ = std::fs::remove_dir_all(&dir);
    (report, rows)
}

/// Decision 0734 with the reference graph in the stage: the stage writes its files' entries, so the program takes
/// `call_of` from them, and the rows are those of the program deriving it again (`RERAIL_STAGE_SHARED=off`).
#[test]
fn a_stage_reading_reference_graph_hands_its_relations_to_the_program() {
    let (shared, rows) = staged_ref_run("staged-ref-shared", &[]);
    assert!(shared.phase_runs.iter().any(|r| r.name.starts_with("staged_")), "the run is staged: {:?}", shared.phase_runs.iter().map(|r| &r.name).collect::<Vec<_>>());
    assert_eq!(shared.stage_shared, 1, "the program takes call_of from the stage's entries");
    assert!(!rows.is_empty(), "the program ran: {rows:?}");
    let (apart, want) = staged_ref_run("staged-ref-apart", &[("RERAIL_STAGE_SHARED", "off")]);
    assert_eq!(apart.stage_shared, 0);
    assert_eq!(rows, want, "the same rows, call_of taken or derived again");
}

/// Decision 0734: `def`, below the stage and read by the program left too, is derived once, in the stage's run; the
/// program's chunks read it from the stage's entries, cold and after an edit (the edited file's entry the stage's run
/// just wrote), and their rows are the same.
#[test]
fn a_relation_below_a_stage_the_program_reads_is_derived_by_the_stage_alone() {
    let dir = staged_count_dir("staged-count-shared");
    let (first, rows) = staged_count_run(&dir);
    assert_eq!(first.stage_shared, 1, "the program reads def from the stage's entries");
    assert_eq!(rows, [["B"]].map(|r| r.map(str::to_owned).to_vec()).to_vec(), "a full run's rows");
    std::fs::write(dir.join("ws/b.py"), "class B:\n    x = 1\n").unwrap();
    let (edited, rows) = staged_count_run(&dir);
    assert_eq!(edited.stage_shared, 1, "and after an edit");
    assert_eq!(rows, [["B"]].map(|r| r.map(str::to_owned).to_vec()).to_vec(), "the edited run's rows");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A stage holds a relation for the program with every column (decision 0734, `STAGE_KEEPS`), not only those the
/// program's rules name: `own`'s `i` is `_` in every reader, but the program's count reads `own` whole, so its
/// preparation keeps `i`, while the stage, its own rules reading `own(d, _, _, x)`, would drop it. Narrowed so, the
/// stage's rows were not the program's (the data layer's `csa_owner` under CONN300's count), and the program derived
/// them again (or, without a fallback, refused the stage).
#[test]
fn a_stage_holds_a_relation_for_the_program_with_every_column() {
    let program = r#"
.decl own(d: doc, f: node, i: node, x: symbol)
own(d, f, i, x) :- kind(f, "class_definition"), field(f, "name", i), text(i, x), docof(f, d).
.decl named(d: doc, x: symbol, p: symbol)
named(d, x, p) :- own(d, _, _, x), doc(d, p, _).
.decl known(x: symbol) cross_file staged
known(x) :- named(_, x, _), n = count : { named(_, x, _) }, n = 1.
.decl known_at(f: node, x: symbol)
known_at(f, x) :- own(d, f, _, x), known(x), n = count : { own(d, _, _, x) }, n = 1.
.output known_at
"#;
    let dir = staged_count_dir("staged-every-column");
    let rule = dir.join("program.rerail");
    std::fs::write(&rule, program).unwrap();
    let text = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    crate::install_store_functions();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let report = super::run(&text, &dir.join("ws"), None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    let rows: Vec<Vec<String>> = super::super::output::Outputs::open(&dir.join("out")).unwrap().get("known_at").map(|r| r.shown().into_iter().map(|r| r[1..].to_vec()).collect()).unwrap_or_default();
    assert_eq!(rows, [["B"]].map(|r| r.map(str::to_owned).to_vec()).to_vec(), "the one class's rows");
    assert!(report.stage_shared >= 1, "the program takes own from the stage's entries: {}", report.stage_shared);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A count below a bound over a relation of values (decision 0680): p297's `refers` (UP032), a format string's `{}`
/// field takes the positional argument of its place among the string's `{}` fields. `field_of` is a relation of the
/// strings' values, so its rank (`rr_rank`, `rank_form`) is the cross part's, `slot`. Since decision 0677 no node
/// crosses into that part, and a file's rule that reads it is the part's too, so what it gives is a relation of values:
/// each file's arguments by their texts (`arg_text`, a union of one file's values, per-file: 0680 §1) placed by the
/// string's value. (The library's `brace_arg` is keyed by the call since 0677's third tail, 6d59c0b734.)
const RANK_OF_VALUES: &str = r#"
#include "core.rerail"
#include "python/upgrade-format.rerail"
// Each file's fields, by its document: the cross-file rank reads them by that column (decision 0729 rule 3).
.decl field_of(d: doc, v: symbol, k: number)
field_of(d, v, k) :- format_call(c, v), brace_arg(c, k, ""), docof(c, d).
// A format string's fields over every file: its rank counts each field once, whichever files hold it.
.decl fmt_field(v: symbol, k: number) cross_file
fmt_field(v, k) :- field_of(_, v, k).
.decl slot(v: symbol, k: number, r: number) cross_file
slot(v, k, r) :- fmt_field(v, k), r = count : { fmt_field(v, k2), k2 < k }.
.decl arg_text(d: doc, v: symbol, r: number, x: symbol)
arg_text(d, v, r, x) :- format_call(c, v), call_pos(c, r, e), text(e, x), docof(c, d).
.decl place(v: symbol, k: number, x: symbol) cross_file
place(v, k, x) :- slot(v, k, r), arg_text(_, v, r, x).
.output place
"#;

/// A run of `RANK_OF_VALUES` over `ws` in the store and output of `dir`: its report and `place`'s rows.
fn rank_of_values_run(dir: &std::path::Path) -> (super::Report, Vec<Vec<String>>) {
    crate::install_store_functions();
    let rule = dir.join("program.rerail");
    std::fs::write(&rule, RANK_OF_VALUES).unwrap();
    let program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let report = super::run(&program, &dir.join("ws"), None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    let mut rows = super::super::output::Outputs::open(&dir.join("out")).unwrap().get("place").map(|r| r.shown()).unwrap_or_default();
    rows.sort();
    (report, rows)
}

/// Decision 0680: a cross-file rank's native reads of a relation of values read its located form. Its asked rows
/// (`rr_rankq`) left naming the unlocated relation, they made it an export without a location column, and the
/// memo was off for the whole run: on the 300-file bench, every file was evaluated again after one file's edit.
#[test]
fn a_cross_file_rank_of_values_keeps_the_memo_on() {
    let files = [("a.py", "x = \"{} {}\".format(a, b)\n"), ("b.py", "y = \"{0} {x}\".format(c, x=d)\n"), ("c.py", "z = \"{} {}\".format(e, f)\n")];
    let make = |name: &str| {
        let dir = crate::code_rule_dsl::fixtures::temp().with_extension(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("ws")).unwrap();
        for (path, text) in files {
            std::fs::write(dir.join("ws").join(path), text).unwrap();
        }
        dir
    };
    let dir = make("rank-values");
    let (_, first) = rank_of_values_run(&dir);
    // Each `{}` field's argument: b.py's `{0}` and `{x}` are no `{}` fields.
    let mut fields: Vec<[&str; 2]> = first.iter().map(|row| [row[1].as_str(), row[2].as_str()]).collect();
    fields.sort();
    assert_eq!(fields, [["0", "a"], ["0", "e"], ["1000", "b"], ["1000", "f"]], "a cold run's fields and their arguments: {first:?}");
    std::fs::write(dir.join("ws/b.py"), "# an edit\ny = \"{0} {x}\".format(c, x=d)\n").unwrap();
    let (edited, rows) = rank_of_values_run(&dir);
    assert_eq!(edited.memo.0, 2, "a.py and c.py are read from the memo: {:?}", edited.memo);
    let fresh = make("rank-values-fresh");
    std::fs::write(fresh.join("ws/b.py"), "# an edit\ny = \"{0} {x}\".format(c, x=d)\n").unwrap();
    let (_, want) = rank_of_values_run(&fresh);
    assert_eq!(rows, want, "the edited run's ranks are a fresh run's");
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&fresh);
}

/// A program whose per-file rule reads the project's settings (decision 0665): a function of a file under a package
/// of `"type": "module"`.
const SETTINGS_READ: &str = r#"
.decl typed(n: node)
typed(n) :- kind(n, "function_definition"), docof(n, d), doc(d, p, _), package_for(p, dir), package_field(dir, "type", "module").
.output typed
.decl shown(p: symbol, x: symbol)
shown(p, x) :- typed(n), field(n, "name", i), text(i, x), docof(n, d), doc(d, p, _).
.output shown
"#;

/// A run of `SETTINGS_READ` over `ws` in the store and output of `dir`: its report and `shown`'s rows.
fn settings_read_run(dir: &std::path::Path) -> (super::Report, Vec<Vec<String>>) {
    crate::install_store_functions();
    let rule = dir.join("program.rerail");
    std::fs::write(&rule, SETTINGS_READ).unwrap();
    let program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let report = super::run(&program, &dir.join("ws"), None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    let mut rows = super::super::output::Outputs::open(&dir.join("out")).unwrap().get("shown").map(|r| r.shown()).unwrap_or_default();
    rows.sort();
    (report, rows)
}

/// Decision 0665: a file's memo entry is kept under its own package's settings. Two packages, `a` (a module, two
/// files) and `b` (one file). A source file's edit leaves the settings as they were, and the other files are read
/// from the memo; an edit of `b/package.json` misses `b`'s files alone; and after each edit the rows are a fresh
/// run's.
#[test]
fn a_files_entry_is_kept_under_its_own_packages_settings() {
    let files = [
        ("a/package.json", "{\"name\": \"a\", \"type\": \"module\"}\n"),
        ("a/x.py", "def f():\n    pass\n"),
        ("a/y.py", "def g():\n    pass\n"),
        ("b/package.json", "{\"name\": \"b\"}\n"),
        ("b/z.py", "def h():\n    pass\n"),
    ];
    let make = |name: &str, edits: &[(&str, &str)]| {
        let dir = crate::code_rule_dsl::fixtures::temp().with_extension(name);
        let _ = std::fs::remove_dir_all(&dir);
        for (path, text) in files.iter().chain(edits) {
            let to = dir.join("ws").join(path);
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::write(to, text).unwrap();
        }
        dir
    };
    let fresh = |name: &str, edits: &[(&str, &str)]| {
        let dir = make(name, edits);
        let (_, rows) = settings_read_run(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        rows
    };
    let row = |p: &str, x: &str| vec![p.to_owned(), x.to_owned()];
    let dir = make("settings-memo", &[]);
    let (first, rows) = settings_read_run(&dir);
    assert_eq!(rows, [row("a/x.py", "f"), row("a/y.py", "g")], "a full run's rows");
    assert!(first.settings.is_some(), "the file-local part reads the settings");
    // The documents under `b`: `z.py`, and `package.json` where the run reads JSON as documents.
    let under_b = first.files - 2;
    // A source file's edit: the settings are as they were, and every other file is read from the memo.
    let source_edit = [("b/z.py", "# an edit\ndef h():\n    pass\n")];
    std::fs::write(dir.join("ws/b/z.py"), source_edit[0].1).unwrap();
    let (edited, rows) = settings_read_run(&dir);
    assert_eq!(edited.settings, first.settings, "a source file's edit changes no setting");
    assert_eq!(edited.memo.0, edited.files - 1, "every other file is read from the memo: {:?} of {}", edited.memo, edited.files);
    assert_eq!(rows, fresh("settings-memo-fresh-1", &source_edit), "the rows are a fresh run's");
    // `b` becomes a module: its files miss, `a`'s are read from the memo.
    let package_edit = [("b/package.json", "{\"name\": \"b\", \"type\": \"module\"}\n")];
    std::fs::write(dir.join("ws/b/package.json"), package_edit[0].1).unwrap();
    let (edited, rows) = settings_read_run(&dir);
    assert_ne!(edited.settings, first.settings, "an edit of a package.json changes the settings");
    assert_eq!(edited.memo.0, edited.files - under_b, "the files under b alone miss: {:?} of {}", edited.memo, edited.files);
    assert_eq!(rows, [row("a/x.py", "f"), row("a/y.py", "g"), row("b/z.py", "h")]);
    assert_eq!(rows, fresh("settings-memo-fresh-2", &[source_edit[0], package_edit[0]]), "the rows are a fresh run's");
    // `a` is no module: `a`'s files miss, `b`'s are read from the memo.
    std::fs::write(dir.join("ws/a/package.json"), "{\"name\": \"a\"}\n").unwrap();
    let (edited, rows) = settings_read_run(&dir);
    assert_eq!(edited.memo.0, under_b, "the files under a alone miss: {:?} of {}", edited.memo, edited.files);
    assert_eq!(rows, [row("b/z.py", "h")]);
    assert_eq!(rows, fresh("settings-memo-fresh-3", &[source_edit[0], package_edit[0], ("a/package.json", "{\"name\": \"a\"}\n")]), "the rows are a fresh run's");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0665: module resolution handed on by the phase `tsx_names` keys a file's memo entry by its own rows. `a.ts`
/// imports `g` from `./b`, `c.ts` imports `h` from `./d`. Adding `g` to `b.ts`'s exports misses `b.ts` (edited) and
/// `a.ts` (its target's exports changed) alone: `c.ts` and `d.ts` are read from the memo, and the rows are a fresh
/// run's. Under the whole export's digest (0083 §2.3) every file missed.
#[test]
fn a_files_entry_is_kept_under_its_own_imports_resolution() {
    const PROGRAM: &str = ".language typescript\n#include \"tsx/names.rerail\"\n.decl used(n: node, p: symbol, q: symbol)\nused(n, p, q) :- sym_of(n, q), docof(n, d), doc(d, p, _).\n.output used\n";
    let files = [
        ("a.ts", "import { g } from \"./b\";\ng();\n"),
        ("b.ts", "export function f() {}\n"),
        ("c.ts", "import { h } from \"./d\";\nh();\n"),
        ("d.ts", "export function h() {}\n"),
    ];
    let edit = ("b.ts", "export function f() {}\nexport function g() {}\n");
    let make = |name: &str, edits: &[(&str, &str)]| {
        let dir = crate::code_rule_dsl::fixtures::temp().with_extension(name);
        let _ = std::fs::remove_dir_all(&dir);
        for (path, text) in files.iter().chain(edits) {
            let to = dir.join("ws").join(path);
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::write(to, text).unwrap();
        }
        dir
    };
    let run = |dir: &std::path::Path| -> (super::Report, Vec<Vec<String>>) {
        crate::install_store_functions();
        let rule = dir.join("program.rerail");
        std::fs::write(&rule, PROGRAM).unwrap();
        let program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
        let report = super::run(&program, &dir.join("ws"), None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
        // Each row's file and symbol (the node is the row's location, kept so a file's rows are memoised).
        let mut rows: Vec<Vec<String>> = super::super::output::Outputs::open(&dir.join("out")).unwrap().get("used").map(|r| r.shown()).unwrap_or_default().into_iter().map(|r| r[1..].to_vec()).collect();
        rows.sort();
        (report, rows)
    };
    let dir = make("tsx-names-memo", &[]);
    let (_, rows) = run(&dir);
    let row = |p: &str, q: &str| vec![p.to_owned(), q.to_owned()];
    assert_eq!(rows, [row("c.ts", "d#h")], "only h resolves, through the phase's exports, to d's own module: {rows:?}");
    std::fs::write(dir.join("ws").join(edit.0), edit.1).unwrap();
    let (edited, rows) = run(&dir);
    assert_eq!(rows, [row("a.ts", "b#g"), row("c.ts", "d#h")], "g resolves now: {rows:?}");
    assert_eq!(edited.memo.0, edited.files - 2, "b.ts and its importer a.ts alone miss: {:?} of {}", edited.memo, edited.files);
    let fresh = make("tsx-names-memo-fresh", &[edit]);
    assert_eq!(rows, run(&fresh).1, "the rows are a fresh run's");
    let _ = std::fs::remove_dir_all(&fresh);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0709: a cross-file relation of names a per-file rule reads is staged before the program, and a file's
/// memo entry is keyed by the rows of it the file reads. `defined(x)` holds every file's function names; `used` reads
/// it at a call's own name. `b.py` calls `g`, `c.py` calls `h`, which `d.py` defines. Adding `g` to `a.py` misses
/// `a.py` (edited) and `b.py` (its probe `g` has a row now) alone: `c.py` and `d.py` are read from the memo, and the
/// rows are a fresh run's.
#[test]
fn a_files_entry_is_kept_under_the_stages_rows_it_reads() {
    // `defined` is the route of `used`'s cross-file read, declared (decision 0729 rule 4).
    const PROGRAM: &str = r#"
.decl defined(d: doc, x: symbol) cross_file staged
defined(d, x) :- kind(n, "function_definition"), field(n, "name", i), text(i, x), docof(n, d).
.decl used(n: node, p: symbol, x: symbol)
used(n, p, x) :- kind(n, "call"), field(n, "function", f), text(f, x), defined(_, x), docof(n, d), doc(d, p, _).
.output used
"#;
    let files = [("a.py", "def f():\n    pass\n"), ("b.py", "g()\n"), ("c.py", "h()\n"), ("d.py", "def h():\n    pass\n")];
    let edit = ("a.py", "def f():\n    pass\n\ndef g():\n    pass\n");
    let make = |name: &str, edits: &[(&str, &str)]| {
        let dir = crate::code_rule_dsl::fixtures::temp().with_extension(name);
        let _ = std::fs::remove_dir_all(&dir);
        for (path, text) in files.iter().chain(edits) {
            let to = dir.join("ws").join(path);
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::write(to, text).unwrap();
        }
        dir
    };
    let run = |dir: &std::path::Path| -> (super::Report, Vec<Vec<String>>) {
        crate::install_store_functions();
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
        let report = super::run(PROGRAM, &dir.join("ws"), None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
        let mut rows: Vec<Vec<String>> = super::super::output::Outputs::open(&dir.join("out")).unwrap().get("used").map(|r| r.shown()).unwrap_or_default().into_iter().map(|r| r[1..].to_vec()).collect();
        rows.sort();
        (report, rows)
    };
    let row = |p: &str, x: &str| vec![p.to_owned(), x.to_owned()];
    let dir = make("staged-memo", &[]);
    let (first, rows) = run(&dir);
    assert_eq!(rows, [row("c.py", "h")], "{rows:?}");
    assert!(first.phase_runs.iter().any(|r| r.name.starts_with(crate::code_rule_dsl::logic::plan::phased::STAGE) && r.exports.iter().any(|(e, n)| e == "defined" && *n == 2)), "`defined` is staged: {:?}", first.phase_runs.iter().map(|r| (&r.name, &r.exports)).collect::<Vec<_>>());
    std::fs::write(dir.join("ws").join(edit.0), edit.1).unwrap();
    let (edited, rows) = run(&dir);
    assert_eq!(rows, [row("b.py", "g"), row("c.py", "h")], "g is defined now: {rows:?}");
    assert_eq!(edited.memo.0, edited.files - 2, "a.py and b.py, whose probe g changed, alone miss: {:?} of {}", edited.memo, edited.files);
    let fresh = make("staged-memo-fresh", &[edit]);
    assert_eq!(rows, run(&fresh).1, "the rows are a fresh run's");
    let _ = std::fs::remove_dir_all(&fresh);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A staging probe of values alone (`_v`, a rule binding no location) is the values the file's own rows fix an export's
/// read at. Where every other read of the rule is another export's, the values are every file's: `pairs` reads `defs(x)`
/// and `calls(y)`, staged (each has a per-file reader) and sharing no variable, and its probe of `both` was their product
/// (25 M rows for the points-to rules' `pt_type_of_all`). Such a read is read whole, as a probe could key no entry by it.
#[test]
fn a_probe_of_other_exports_alone_is_not_their_product() {
    const PROGRAM: &str = r#"
.decl defs(d: doc, x: symbol) cross_file staged
defs(d, x) :- kind(n, "function_definition"), field(n, "name", i), text(i, x), docof(n, d).
.decl calls(d: doc, y: symbol) cross_file staged
calls(d, y) :- kind(n, "call"), field(n, "function", f), text(f, y), docof(n, d).
.decl both(x: symbol, y: symbol) cross_file staged
both(x, y) :- defs(_, x), calls(_, y), x != y.
.decl used(n: node, x: symbol)
used(n, x) :- kind(n, "call"), field(n, "function", f), text(f, x), defs(_, x).
.decl defined_called(n: node, y: symbol)
defined_called(n, y) :- kind(n, "function_definition"), field(n, "name", i), text(i, y), calls(_, y).
.decl paired(n: node, x: symbol)
paired(n, x) :- kind(n, "call"), field(n, "function", f), text(f, x), both(x, _).
.decl pairs(x: symbol, y: symbol) cross_file
pairs(x, y) :- defs(_, x), calls(_, y), both(x, y).
.output used
.output defined_called
.output paired
.output pairs
"#;
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("probe-product");
    let _ = std::fs::remove_dir_all(&dir);
    let names = ["a", "b", "c", "d", "e"];
    for (i, x) in names.iter().enumerate() {
        let to = dir.join("ws").join(format!("m{i}.py"));
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::write(to, format!("def {x}():\n    pass\n\n{}()\n", names[(i + 1) % names.len()])).unwrap();
    }
    crate::install_store_functions();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let deciding = crate::code_rule_dsl::logic::profile::Deciding::open();
    super::run(PROGRAM, &dir.join("ws"), None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    let staging: Vec<String> = deciding.close().into_iter().map(|d| format!("{d:?}")).filter(|d| d.contains("staging") && d.contains("probes")).collect();
    let pairs = super::super::output::Outputs::open(&dir.join("out")).unwrap().get("pairs").map(|r| r.shown()).unwrap_or_default().len();
    assert_eq!(pairs, names.len() * (names.len() - 1), "every def with every other call");
    // The three per-file readers' probes, located by their calls and definitions. `pairs`, declared `cross_file`, is
    // the cross part's: it is probed not at all (`phases::stage`, the `cross` readers), and reads the exports as its
    // inputs, so none of its reads is a probe of the others' product.
    assert!(staging.iter().any(|d| d.contains("3 staged") && d.contains("3 probes, 0 exports read whole")), "{staging:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A program's stage cut (`phases::cut`) is kept in the store beside its combined program: the next run reads its
/// layers back, cuts nothing, and writes what a run that cut its stages writes, as does a run on a fresh store.
#[test]
fn a_second_run_reads_its_stage_cut_from_the_store() {
    const PROGRAM: &str = r#"
.decl defs(d: doc, x: symbol) cross_file staged
defs(d, x) :- kind(n, "function_definition"), field(n, "name", i), text(i, x), docof(n, d).
.decl calls(d: doc, y: symbol) cross_file staged
calls(d, y) :- kind(n, "call"), field(n, "function", f), text(f, y), docof(n, d).
.decl used(n: node, x: symbol)
used(n, x) :- kind(n, "call"), field(n, "function", f), text(f, x), defs(_, x).
.decl unused(n: node, x: symbol)
unused(n, x) :- kind(n, "function_definition"), field(n, "name", i), text(i, x), !called(x).
.decl called(y: symbol) cross_file staged
called(y) :- calls(_, y).
.output used
.output unused
"#;
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("stage-cut");
    let _ = std::fs::remove_dir_all(&dir);
    let names = ["a", "b", "c", "d"];
    for (i, x) in names.iter().enumerate() {
        let to = dir.join("ws").join(format!("m{i}.py"));
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        let call = if i + 1 < names.len() { format!("{}()\n", names[i + 1]) } else { String::new() };
        std::fs::write(to, format!("def {x}():\n    pass\n\n{call}")).unwrap();
    }
    crate::install_store_functions();
    let run = |store: &str, out: &str| -> (Vec<String>, Vec<Vec<String>>) {
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join(store)));
        let deciding = crate::code_rule_dsl::logic::profile::Deciding::open();
        super::run(PROGRAM, &dir.join("ws"), None, &dir.join(out), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
        let cut: Vec<String> = deciding.close().into_iter().map(|d| format!("{d:?}")).filter(|d| d.contains("the program's stages")).collect();
        let outputs = super::super::output::Outputs::open(&dir.join(out)).unwrap();
        let rows = ["used", "unused"].map(|name| {
            let mut rows: Vec<String> = outputs.get(name).map(|r| r.shown()).unwrap_or_default().into_iter().map(|row| format!("{row:?}")).collect();
            rows.sort();
            rows
        });
        (cut, rows.to_vec())
    };
    let (first, cut_rows) = run("store.sqlite", "out-1");
    assert!(first.is_empty(), "the first run cuts its stages: {first:?}");
    assert_eq!(cut_rows[1].len(), 1, "a is called by none: {cut_rows:?}");
    let (second, kept_rows) = run("store.sqlite", "out-2");
    assert!(second.iter().any(|d| d.contains("1 layers, read from the store")), "the second reads its one layer: {second:?}");
    assert_eq!(kept_rows, cut_rows, "the kept cut's outputs are the cut's");
    let (_, fresh_rows) = run("fresh.sqlite", "out-3");
    assert_eq!(fresh_rows, cut_rows, "and a fresh store's");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A staging probe joins another read only through the file's own rows. `hit(n, c)` reads `defs(c)` (staged) at a `c`
/// that `sup`, a cross-file relation, binds and no row of the file does: a probe fixing `defs`' read at `c` was the
/// file's calls times every `c` of every file (`internal_dead_code`'s `reach_edges`, `hierarchy(o, c, _)` beside
/// `declarations(c, …)`: 51 M rows over `all`). The read is read whole, as a probe could key no entry by it.
#[test]
fn a_probe_reads_no_cross_file_relation_its_files_rows_do_not_join() {
    const PROGRAM: &str = r#"
.decl defs(d: doc, x: symbol) cross_file staged
defs(d, x) :- kind(n, "function_definition"), field(n, "name", i), text(i, x), docof(n, d).
.decl sup(x: symbol, y: symbol) cross_file staged
sup(x, y) :- defs(_, x), defs(_, y), x != y.
.decl hit(n: node, c: symbol)
hit(n, c) :- kind(n, "call"), sup(_, c), defs(_, c).
.output hit
"#;
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("probe-cross");
    let _ = std::fs::remove_dir_all(&dir);
    let names = ["a", "b", "c", "d", "e"];
    for (i, x) in names.iter().enumerate() {
        let to = dir.join("ws").join(format!("m{i}.py"));
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::write(to, format!("def {x}():\n    pass\n\n{}()\n", names[(i + 1) % names.len()])).unwrap();
    }
    crate::install_store_functions();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let deciding = crate::code_rule_dsl::logic::profile::Deciding::open();
    super::run(PROGRAM, &dir.join("ws"), None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    let staging: Vec<String> = deciding.close().into_iter().map(|d| format!("{d:?}")).filter(|d| d.contains("staging") && d.contains("probes")).collect();
    let hits = super::super::output::Outputs::open(&dir.join("out")).unwrap().get("hit").map(|r| r.shown()).unwrap_or_default().len();
    assert_eq!(hits, names.len() * names.len(), "each file's call with every name some other defines");
    // `sup` is read by a per-file rule, so declared staged (decision 0729 rule 4): an export too, read whole as `defs` is.
    assert!(staging.iter().any(|d| d.contains("0 probes, 2 exports read whole")), "{staging:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A cross-file relation below a staged one that the program reads too is handed on by the stage (decision 0747):
/// `reach` is under `deep`, and `pair` reads both. Derived by the stage alone, the program reads the stage's `reach`
/// instead of deriving it again, as each of the typing program's five stages and the program derived points-to's solver.
#[test]
fn a_cross_file_relation_the_program_reads_below_a_staged_one_is_handed_on() {
    const PROGRAM: &str = r#"
.decl defs(d: doc, x: symbol)
defs(d, x) :- kind(n, "function_definition"), field(n, "name", i), text(i, x), docof(n, d).
.decl calls_in(d: doc, y: symbol)
calls_in(d, y) :- kind(n, "call"), field(n, "function", i), text(i, y), docof(n, d).
.decl reach(x: symbol, y: symbol) cross_file
reach(x, y) :- defs(d, x), calls_in(d, y).
reach(x, z) :- reach(x, y), defs(d, y), calls_in(d, z).
.decl deep(x: symbol) staged
deep(x) :- reach(x, y), reach(y, x).
.decl pair(x: symbol, y: symbol) cross_file
pair(x, y) :- reach(x, y), deep(x).
.output pair
"#;
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("hand-cross");
    let _ = std::fs::remove_dir_all(&dir);
    let names = ["a", "b", "c", "d", "e"];
    for (i, x) in names.iter().enumerate() {
        let to = dir.join("ws").join(format!("m{i}.py"));
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::write(to, format!("def {x}():\n    pass\n\n{}()\n", names[(i + 1) % names.len()])).unwrap();
    }
    crate::install_store_functions();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let deciding = crate::code_rule_dsl::logic::profile::Deciding::open();
    super::run(PROGRAM, &dir.join("ws"), None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    let staging: Vec<String> = deciding.close().into_iter().map(|d| format!("{d:?}")).filter(|d| d.contains("staging") && d.contains("probes")).collect();
    let pairs = super::super::output::Outputs::open(&dir.join("out")).unwrap().get("pair").map(|r| r.shown()).unwrap_or_default().len();
    assert_eq!(pairs, names.len() * names.len(), "every name reaches every name on the cycle");
    assert!(staging.iter().any(|d| d.contains("1 staged, 1 handed on (reach)")), "{staging:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A relation of constants is no file's rows: `hook("a")` binds the same value in every file, so a probe of `defs`' read
/// keyed by it alone held every file's calls with every hook (`internal_dead_code`'s `reach_edges`, its `decl_class`
/// probe keyed by `constructor_hook(n)`: 4.4 M rows over `all`, each chunk the same). The read is read whole.
#[test]
fn a_probe_is_not_keyed_by_a_relation_of_constants() {
    const PROGRAM: &str = r#"
.decl defs(d: doc, x: symbol) cross_file staged
defs(d, x) :- kind(n, "function_definition"), field(n, "name", i), text(i, x), docof(n, d).
.decl hook(x: symbol)
hook("a"). hook("c").
.decl hooked(n: node, x: symbol)
hooked(n, x) :- kind(n, "call"), hook(x), defs(_, x).
.output hooked
"#;
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("probe-constants");
    let _ = std::fs::remove_dir_all(&dir);
    let names = ["a", "b", "c", "d", "e"];
    for (i, x) in names.iter().enumerate() {
        let to = dir.join("ws").join(format!("m{i}.py"));
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::write(to, format!("def {x}():\n    pass\n\n{}()\n", names[(i + 1) % names.len()])).unwrap();
    }
    crate::install_store_functions();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let deciding = crate::code_rule_dsl::logic::profile::Deciding::open();
    super::run(PROGRAM, &dir.join("ws"), None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    let staging: Vec<String> = deciding.close().into_iter().map(|d| format!("{d:?}")).filter(|d| d.contains("staging") && d.contains("probes")).collect();
    let hooked = super::super::output::Outputs::open(&dir.join("out")).unwrap().get("hooked").map(|r| r.shown()).unwrap_or_default().len();
    assert_eq!(hooked, names.len() * 2, "each file's call with each hook some file defines");
    assert!(staging.iter().any(|d| d.contains("0 probes, 1 exports read whole")), "{staging:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Where the file's own rows fix a column of a staged read, its probe is keyed by that column alone: `hit` reads
/// `both(x, y)` at the file's call `x`, and `y` through `link(x, y)`, another export. Keyed by both, the probe held the
/// file's calls times every `y` `link` gives them (`internal_dead_code`'s `public_candidate`, its `decl_class(id, cn)`
/// probe through two `declarations` reads: 4.4 M rows over `all`).
#[test]
fn a_probe_is_keyed_by_the_columns_its_files_rows_fix() {
    const PROGRAM: &str = r#"
.decl defs(d: doc, x: symbol)
defs(d, x) :- kind(n, "function_definition"), field(n, "name", i), text(i, x), docof(n, d).
.decl link(x: symbol, y: symbol) cross_file staged
link(x, y) :- defs(_, x), defs(_, y), x != y.
.decl both(x: symbol, y: symbol) cross_file staged
both(x, y) :- defs(_, x), defs(_, y).
.decl hit(n: node, y: symbol)
hit(n, y) :- kind(n, "call"), field(n, "function", f), text(f, x), link(x, y), both(x, y).
.output hit
"#;
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("probe-own-columns");
    let _ = std::fs::remove_dir_all(&dir);
    let names = ["a", "b", "c", "d", "e"];
    for (i, x) in names.iter().enumerate() {
        let to = dir.join("ws").join(format!("m{i}.py"));
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::write(to, format!("def {x}():\n    pass\n\n{}()\n", names[(i + 1) % names.len()])).unwrap();
    }
    crate::install_store_functions();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let deciding = crate::code_rule_dsl::logic::profile::Deciding::open();
    super::run(PROGRAM, &dir.join("ws"), None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    let staging: Vec<String> = deciding.close().into_iter().map(|d| format!("{d:?}")).filter(|d| d.contains("staging") && d.contains("probes")).collect();
    let hits = super::super::output::Outputs::open(&dir.join("out")).unwrap().get("hit").map(|r| r.shown()).unwrap_or_default().len();
    assert_eq!(hits, names.len() * (names.len() - 1), "each file's call with every other name");
    assert!(staging.iter().any(|d| d.contains("__both@0") && !d.contains("__both@0_1") && d.contains("__link@0")), "{staging:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0709 §1, under 0729 rule 4: whether any file has a row (`def(_, x)`: is `x` a function anywhere) is read
/// from a relation of the names it fixes, declared `cross_file staged` (`def_named`): a per-file rule's `def(_, x)` is
/// its own document's (rule 2). `called` is per-file, an edit adding `g` misses `a.py` and `b.py` (whose probe `g` has
/// a row now) alone, and the rows are a fresh run's.
#[test]
fn an_existence_read_is_staged_as_a_relation_of_names() {
    const PROGRAM: &str = r#"
.decl def(n: node, x: symbol)
def(n, x) :- kind(n, "function_definition"), field(n, "name", i), text(i, x).
.decl def_named(d: doc, x: symbol) cross_file staged
def_named(d, x) :- def(n, x), docof(n, d).
.decl called(n: node, p: symbol, x: symbol)
called(n, p, x) :- kind(n, "call"), field(n, "function", f), text(f, x), def_named(_, x), docof(n, d), doc(d, p, _).
.output called
"#;
    let files = [("a.py", "def f():\n    pass\n"), ("b.py", "g()\n"), ("c.py", "h()\n"), ("d.py", "def h():\n    pass\n")];
    let edit = ("a.py", "def f():\n    pass\n\ndef g():\n    pass\n");
    let make = |name: &str, edits: &[(&str, &str)]| {
        let dir = crate::code_rule_dsl::fixtures::temp().with_extension(name);
        let _ = std::fs::remove_dir_all(&dir);
        for (path, text) in files.iter().chain(edits) {
            let to = dir.join("ws").join(path);
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::write(to, text).unwrap();
        }
        dir
    };
    let run = |dir: &std::path::Path| -> (super::Report, Vec<Vec<String>>) {
        crate::install_store_functions();
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
        let report = super::run(PROGRAM, &dir.join("ws"), None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
        let mut rows: Vec<Vec<String>> = super::super::output::Outputs::open(&dir.join("out")).unwrap().get("called").map(|r| r.shown()).unwrap_or_default().into_iter().map(|r| r[1..].to_vec()).collect();
        rows.sort();
        (report, rows)
    };
    let row = |p: &str, x: &str| vec![p.to_owned(), x.to_owned()];
    let dir = make("existence-memo", &[]);
    let (first, rows) = run(&dir);
    assert_eq!(rows, [row("c.py", "h")], "{rows:?}");
    let any = "def_named";
    assert!(first.phase_runs.iter().any(|r| r.name.starts_with(crate::code_rule_dsl::logic::plan::phased::STAGE) && r.exports.iter().any(|(e, n)| *e == any && *n == 2)), "`{any}` is staged: {:?}", first.phase_runs.iter().map(|r| (&r.name, &r.exports)).collect::<Vec<_>>());
    std::fs::write(dir.join("ws").join(edit.0), edit.1).unwrap();
    let (edited, rows) = run(&dir);
    assert_eq!(rows, [row("b.py", "g"), row("c.py", "h")], "g is defined now: {rows:?}");
    assert_eq!(edited.memo.0, edited.files - 2, "a.py and b.py, whose probe g changed, alone miss: {:?} of {}", edited.memo, edited.files);
    let fresh = make("existence-memo-fresh", &[edit]);
    assert_eq!(rows, run(&fresh).1, "the rows are a fresh run's");
    let _ = std::fs::remove_dir_all(&fresh);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0729 rule 4 in a stage: a relation declared `cross_file staged` whose rule reads one document's facts and
/// no cross-file relation (`reported(d, p, x) :- site(d, x), doc(d, p, _)`, eager-resolve's `er_reported_payload`) runs
/// per document in its stage, as a `staged` one's rule does (`rr::document_rules`), its export every file's rows. Its
/// stage keeping the declaration put the rule in the stage's cross part, refused for its read of `doc` (0727).
#[test]
fn a_cross_file_staged_relation_over_one_documents_facts_runs_per_document_in_its_stage() {
    const PROGRAM: &str = r#"
.decl site(d: doc, x: symbol)
site(d, x) :- kind(n, "call"), field(n, "function", f), text(f, x), docof(n, d).
.decl reported(d: doc, p: symbol, x: symbol) cross_file staged
reported(d, p, x) :- site(d, x), doc(d, p, _).
.decl unreported(n: node, p: symbol, x: symbol)
unreported(n, p, x) :- kind(n, "function_definition"), field(n, "name", i), text(i, x), !reported(_, _, x), docof(n, d), doc(d, p, _).
.output unreported
"#;
    let files = [("a.py", "def f():\n    pass\n"), ("b.py", "f()\n"), ("c.py", "def g():\n    pass\n")];
    let (report, rows) = staged_rows("cross-staged-per-document", PROGRAM, &files, "unreported");
    assert_eq!(rows, [vec!["c.py".to_owned(), "g".to_owned()]], "{rows:?}");
    assert!(staged(&report, "reported", 1), "`reported` is staged: {:?}", stages(&report));
}

/// Decision 0729 rule 2 when a per-file relation also reads a `staged` relation: `limit` has one rule reading a
/// `staged` relation (`web_lim`) and another reading a per-file relation (`cfg_lim`) whose rows live in another file.
/// Its rules bind their document (`doc(d, "b.py", _)`), so `limit` is keyed like every other per-file relation and
/// evaluates over one document: `b.py` reads the staged `web_lim` row, and `a.py` never sees `cfg.py`'s row. Unkeyed,
/// it read `cfg_lim_rr_dk` at `_`, every file's rows that its chunk held.
#[test]
fn a_per_file_relation_reading_a_staged_relation_stays_per_document() {
    const PROGRAM: &str = r#"
.decl cfg_lim(x: symbol)
cfg_lim(x) :- doc(d, "cfg.py", _), kind(n, "function_definition"), field(n, "name", i), text(i, x), docof(n, d).
.decl web_src(d: doc, x: symbol)
web_src(d, x) :- doc(d, "web.py", _), kind(n, "function_definition"), field(n, "name", i), text(i, x), docof(n, d).
.decl web_given(x: symbol) cross_file
web_given(x) :- web_src(_, x).
.decl web_lim(x: symbol) cross_file staged
web_lim(x) :- web_given(x).
.decl limit(d: number, x: symbol)
limit(d, x) :- doc(d, "a.py", _), cfg_lim(x).
limit(d, x) :- doc(d, "b.py", _), web_lim(x).
.decl hit(n: node, p: symbol, x: symbol)
hit(n, p, x) :- kind(n, "call"), field(n, "function", f), text(f, x), docof(n, d), doc(d, p, _), limit(d, x).
.output hit
"#;
    let files = [
        ("cfg.py", "def from_cfg():\n    pass\n"),
        ("web.py", "def from_web():\n    pass\n"),
        ("a.py", "from_cfg()\n"),
        ("b.py", "from_web()\n"),
    ];
    let (report, rows) = staged_rows("staged-reader-stays-per-document", PROGRAM, &files, "hit");
    assert_eq!(rows, [vec!["b.py".to_owned(), "from_web".to_owned()]], "{rows:?}");
    assert!(staged(&report, "web_lim", 1), "`web_lim` is staged: {:?}", stages(&report));

    // Also under `.policy` + `.violation` (which lowers `rr_unplaced_at` reading the violation): the findings' cone keys
    // its placeless relations (`cfg_lim`, `limit`); the finding, holding its node, keeps its places.
    const POLICY: &str = r#"
.policy "test:staged-reader-per-doc" revision 1
.language python
.mode steer
.decl cfg_lim(x: symbol)
cfg_lim(x) :- doc(d, "cfg.py", _), kind(n, "function_definition"), field(n, "name", i), text(i, x), docof(n, d).
.decl web_src(d: doc, x: symbol)
web_src(d, x) :- doc(d, "web.py", _), kind(n, "function_definition"), field(n, "name", i), text(i, x), docof(n, d).
.decl web_given(x: symbol) cross_file
web_given(x) :- web_src(_, x).
.decl web_lim(x: symbol) cross_file staged
web_lim(x) :- web_given(x).
.decl limit(d: number, x: symbol)
limit(d, x) :- doc(d, "a.py", _), cfg_lim(x).
limit(d, x) :- doc(d, "b.py", _), web_lim(x).
.violation Hit(at: node, x: symbol) "hit {x}"
Hit(n, x) :- kind(n, "call"), field(n, "function", f), text(f, x), docof(n, d), limit(d, x).
"#;
    let version = crate::code_rule_dsl::logic::rr::parse_version(POLICY).unwrap();
    let placed = crate::code_rule_dsl::logic::plan::body::Placed::whole(version.clone());
    let keyed = crate::code_rule_dsl::logic::plan::corpus::preparation::doc_key::keyed(&version, &placed.fields().unwrap());
    for rel in ["cfg_lim", "limit"] {
        assert!(keyed.contains(rel), "`{rel}` must stay keyed under Decision 0729 rule 2, got: {keyed:?}");
    }
    for rel in ["Hit", "rr_unplaced", "rr_unplaced_node", "web_given", "web_lim"] {
        assert!(!keyed.contains(rel), "`{rel}` must stay unkeyed, got: {keyed:?}");
    }
    let expected = [vec!["Hit".to_owned(), "Hit".to_owned(), "b.py".to_owned(), "1".to_owned(), "0".to_owned()]];
    let (_, policy_rows) = staged_rows("staged-reader-policy-stays-per-document", POLICY, &files, "violation");
    assert_eq!(policy_rows, expected, "only b.py's staged hit should fire, never a.py's cross-chunk leak: {policy_rows:?}");
    // Chunk-size invariance: one chunk (1 << 18) and one file per chunk (1) must produce identical findings.
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("staged-reader-policy-chunk-invariance");
    let _ = std::fs::remove_dir_all(&dir);
    for (path, text) in &files {
        let to = dir.join("ws").join(path);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::write(to, text).unwrap();
    }
    let one_file_out = dir.join("out-1");
    let options = serde_json::json!({ "memo": "off" });
    super::run_with_options(&[POLICY], &dir.join("ws"), None, &one_file_out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1, &Default::default(), &options).unwrap();
    let mut one_file_rows: Vec<Vec<String>> = super::super::output::Outputs::open(&one_file_out).unwrap().get("violation").map(|r| r.shown()).unwrap_or_default().into_iter().map(|r| r[1..].to_vec()).collect();
    one_file_rows.sort();
    assert_eq!(one_file_rows, policy_rows, "1-file chunks vs 1-chunk output diverged");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0729 rule 2 in a policy's findings' cone: a placeless per-file relation (`local_def`, `seen`) is keyed,
/// so a finding reading it at its own document (`Local`) matches its own file's names alone, at every chunk size. A
/// relation whose rule reads two documents as written (`a_names`: each file's path beside `a.py`'s names) is not
/// keyed, and a finding reading another document's facts (`FromA`, `SeesA`) keeps its matches in every file.
#[test]
fn a_findings_cone_keys_its_placeless_relations_and_keeps_cross_file_reads() {
    const POLICY: &str = r#"
.policy "test:findings-cone" revision 1
.language python
.mode steer
.decl local_def(x: symbol)
local_def(x) :- kind(n, "function_definition"), field(n, "name", i), text(i, x).
.decl seen(d: number, x: symbol)
seen(d, x) :- doc(d, _, _), local_def(x).
.violation Local(at: node, x: symbol) "local {x}"
Local(c, x) :- kind(c, "call"), field(c, "function", f), text(f, x), docof(c, d), seen(d, x).
.decl a_names(p: symbol, x: symbol)
a_names(p, x) :- doc(e, p, _), doc(d, "a.py", _), kind(n, "function_definition"), field(n, "name", i), text(i, x), docof(n, d).
.violation FromA(at: node, x: symbol) "from a {x}"
FromA(c, x) :- kind(c, "call"), field(c, "function", f), text(f, x), docof(c, e), doc(e, p, _), a_names(p, x).
.violation SeesA(at: node) "sees a.py"
SeesA(n) :- kind(n, "module"), doc(d, "a.py", _), document_line_by_number(d, 1, _).
"#;
    let version = crate::code_rule_dsl::logic::rr::parse_version(POLICY).unwrap();
    let placed = crate::code_rule_dsl::logic::plan::body::Placed::whole(version.clone());
    let keyed = crate::code_rule_dsl::logic::plan::corpus::preparation::doc_key::keyed(&version, &placed.fields().unwrap());
    for rel in ["local_def", "seen"] {
        assert!(keyed.contains(rel), "`{rel}` is keyed: {keyed:?}");
    }
    for rel in ["a_names", "Local", "FromA", "SeesA"] {
        assert!(!keyed.contains(rel), "`{rel}` is not keyed: {keyed:?}");
    }
    let files = [("a.py", "def from_a():\n    pass\n\nfrom_b()\n"), ("b.py", "def from_b():\n    pass\n\nfrom_a()\nfrom_b()\n")];
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("findings-cone");
    let _ = std::fs::remove_dir_all(&dir);
    for (path, text) in &files {
        std::fs::create_dir_all(dir.join("ws")).unwrap();
        std::fs::write(dir.join("ws").join(path), text).unwrap();
    }
    let run = |chunk_nodes: usize| {
        let out = dir.join(format!("out-{chunk_nodes}"));
        let options = serde_json::json!({ "memo": "off" });
        super::run_with_options(&[POLICY], &dir.join("ws"), None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, chunk_nodes, &Default::default(), &options).unwrap();
        let mut rows: Vec<Vec<String>> = super::super::output::Outputs::open(&out).unwrap().get("violation").map(|r| r.shown()).unwrap_or_default().into_iter().map(|r| r[1..].to_vec()).collect();
        rows.sort();
        rows
    };
    let row = |name: &str, path: &str, line: &str| [name, name, path, line, "0"].map(str::to_owned).to_vec();
    let expected = vec![row("FromA", "b.py", "4"), row("Local", "b.py", "5"), row("SeesA", "a.py", "1"), row("SeesA", "b.py", "1")];
    assert_eq!(run(1 << 18), expected, "one chunk");
    // `Local` reads its own document alone: a file per chunk finds the same. (`FromA` and `SeesA` read `a.py` from
    // `b.py`, which a chunk holding `b.py` alone does not hold, unkeyed as keyed.)
    let local: Vec<_> = run(1).into_iter().filter(|r| r[0] == "Local").collect();
    assert_eq!(local, [row("Local", "b.py", "5")], "a file per chunk");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0677 in a policy's findings' cone: placeless relations joined by a value (`foreign(x, p) :- calls(x, p),
/// defs(m, x), m != p`: a call in one file of a name another file defines) ask other files by symbol, and the finding
/// reads the answer back by its own file's path (`CallsForeign`). DocKey keys none of them: keyed, each file's
/// `foreign` read its own `defs` alone, and the policy (as the pytest and SQLAlchemy packs' cross-file rules) found
/// nothing.
#[test]
fn a_findings_cone_leaves_a_join_of_placeless_relations_by_a_value_unkeyed() {
    const POLICY: &str = r#"
.policy "test:findings-cone-value-join" revision 1
.language python
.mode steer
.decl defs(m: symbol, x: symbol)
defs(p, x) :- kind(n, "function_definition"), field(n, "name", i), text(i, x), docof(n, d), doc(d, p, _).
.decl calls(x: symbol, p: symbol)
calls(x, p) :- kind(c, "call"), field(c, "function", f), text(f, x), docof(c, d), doc(d, p, _).
.decl foreign(x: symbol, p: symbol)
foreign(x, p) :- calls(x, p), defs(m, x), m != p.
.violation CallsForeign(at: node, x: symbol) "calls {x} from another file"
CallsForeign(c, x) :- kind(c, "call"), field(c, "function", f), text(f, x), docof(c, d), doc(d, p, _), foreign(x, p).
"#;
    let version = crate::code_rule_dsl::logic::rr::parse_version(POLICY).unwrap();
    let placed = crate::code_rule_dsl::logic::plan::body::Placed::whole(version.clone());
    let keyed = crate::code_rule_dsl::logic::plan::corpus::preparation::doc_key::keyed(&version, &placed.fields().unwrap());
    for rel in ["defs", "calls", "foreign", "CallsForeign"] {
        assert!(!keyed.contains(rel), "`{rel}` is not keyed: {keyed:?}");
    }
    let files = [("a.py", "def from_a():\n    pass\n\nfrom_b()\n"), ("b.py", "def from_b():\n    pass\n\nfrom_a()\nfrom_b()\n")];
    let (_, rows) = staged_rows("findings-cone-value-join", POLICY, &files, "violation");
    let row = |path: &str, line: &str| ["CallsForeign", "CallsForeign", path, line, "0"].map(str::to_owned).to_vec();
    assert_eq!(rows, [row("a.py", "4"), row("b.py", "4")], "{rows:?}");
}

/// Stages in layers: a staged relation whose cone holds a per-file relation reading another staged one (`called`
/// over `call_of`, which reads `defined`; the data layer's `la_over` over `la_hit`) is made by a stage after the one
/// making `defined`, each file's `call_of` reading the first stage's rows, and the program reads both stages' exports.
/// One stage could not make it: a file's `call_of` would read rows that stage holds only once every file's are made.
#[test]
fn a_staged_relation_over_a_files_reads_of_another_is_made_by_a_later_stage() {
    const PROGRAM: &str = r#"
.decl defined(d: doc, x: symbol) cross_file staged
defined(d, x) :- kind(n, "function_definition"), field(n, "name", i), text(i, x), docof(n, d).
.decl call_of(d: doc, x: symbol)
call_of(d, x) :- kind(n, "call"), field(n, "function", f), text(f, x), defined(_, x), docof(n, d).
.decl called(d: doc, x: symbol) cross_file staged
called(d, x) :- call_of(d, x).
.decl dead(n: node, p: symbol, x: symbol)
dead(n, p, x) :- kind(n, "function_definition"), field(n, "name", i), text(i, x), !called(_, x), docof(n, d), doc(d, p, _).
.output dead
"#;
    let files = [("a.py", "def f():\n    pass\n\ndef g():\n    pass\n"), ("b.py", "f()\nh()\n")];
    let evaluated = crate::code_rule_dsl::logic::plan::corpus::phases::StagesEvaluated(Some(Default::default()));
    let (report, rows, cut) = {
        let _counted = crate::code_rule_dsl::logic::profile::bind(evaluated.clone());
        checked_rows("staged-layers", PROGRAM, &files, "dead")
    };
    assert_eq!(rows, [vec!["a.py".to_owned(), "g".to_owned()]], "{rows:?}");
    // Cut in one pass, the second layer over the first's program, as the loop of whole stages cuts it.
    assert!(cut.iter().any(|l| l == "2 layers, the same as the loop's"), "the cut checked: {cut:?}");
    let stage_of = |e: &str| report.phase_runs.iter().position(|r| r.name.starts_with(crate::code_rule_dsl::logic::plan::phased::STAGE) && r.exports.iter().any(|(x, _)| x == e));
    let (first, second) = (stage_of("defined"), stage_of("called"));
    assert!(first.is_some() && second.is_some() && first != second, "two stages: {:?}", stages(&report));
    assert!(staged(&report, "defined", 2) && staged(&report, "called", 1), "{:?}", stages(&report));
    // The first stage is evaluated once: the second's own run, which plans the stages its program reads again, takes
    // its rows as the run made them (`StageMemo`); run again, the 50-file data layer made its first stage's rows twice.
    let counts = evaluated.0.as_ref().expect("bound").lock().clone();
    assert!(counts.len() == 2 && counts.values().all(|&n| n == 1), "each stage evaluated once: {counts:?}");
}

/// Three layers (decision 0729 rule 4, the one-pass cut): `live` reads a file's definitions of what `called` holds,
/// which reads a file's calls of what `defined` holds, so each is made by a stage after the last. The second and the
/// third layers stage over the first layer's program, reading the earlier layers' exports as inputs
/// (`FileLocal::staging_after`): the cut, its stages' programs and the program left are the loop's, each layer
/// staged over the program the last left (`RERAIL_CUT_CHECK`), and each split is a whole one (`RERAIL_SPLIT_CHECK`).
#[test]
fn three_stage_layers_are_cut_in_one_pass_as_the_loop_cuts_them() {
    const PROGRAM: &str = r#"
.decl defined(d: doc, x: symbol) cross_file staged
defined(d, x) :- kind(n, "function_definition"), field(n, "name", i), text(i, x), docof(n, d).
.decl call_of(d: doc, x: symbol)
call_of(d, x) :- kind(n, "call"), field(n, "function", f), text(f, x), defined(_, x), docof(n, d).
.decl called(d: doc, x: symbol) cross_file staged
called(d, x) :- call_of(d, x).
.decl live_def(d: doc, x: symbol)
live_def(d, x) :- kind(n, "function_definition"), field(n, "name", i), text(i, x), called(_, x), docof(n, d).
.decl live(d: doc, x: symbol) cross_file staged
live(d, x) :- live_def(d, x).
.decl dead_call(n: node, p: symbol, x: symbol)
dead_call(n, p, x) :- kind(n, "call"), field(n, "function", f), text(f, x), !live(_, x), docof(n, d), doc(d, p, _).
.output dead_call
"#;
    let files = [("a.py", "def f():\n    pass\n\ndef g():\n    pass\n"), ("b.py", "f()\nh()\n")];
    let (report, rows, cut) = checked_rows("staged-three-layers", PROGRAM, &files, "dead_call");
    assert_eq!(rows, [vec!["b.py".to_owned(), "h".to_owned()]], "{rows:?}");
    let stage_of = |e: &str| report.phase_runs.iter().position(|r| r.name.starts_with(crate::code_rule_dsl::logic::plan::phased::STAGE) && r.exports.iter().any(|(x, _)| x == e));
    let (first, second, third) = (stage_of("defined"), stage_of("called"), stage_of("live"));
    assert!(first.is_some() && second.is_some() && third.is_some() && first < second && second < third, "three stages in order: {:?}", stages(&report));
    assert!(staged(&report, "defined", 2) && staged(&report, "called", 1) && staged(&report, "live", 1), "{:?}", stages(&report));
    assert!(cut.iter().any(|l| l == "3 layers, the same as the loop's"), "the cut checked: {cut:?}");
}

/// A native operator inside a stage (`dfs_first_memo`, the data layer's `la_line` over `la_edge`): the stage holds the
/// relations it reads by name (its edges, targets and roots), and keyed by their documents (decision 0729 rule 2) each
/// keeps the projection the native reads (`doc_key`'s `named_outside`): its own rule reads them by name. Read keyed,
/// no rule read the projections, and the native met input relations nothing made (a strict run stopped there).
#[test]
fn a_native_operator_in_a_stage_reads_its_inputs_by_name() {
    const PROGRAM: &str = r#"
.decl e(a: symbol, b: symbol, o: number)
e(x, y, 0) :- kind(n, "function_definition"), field(n, "name", i), text(i, x), within(c, n), kind(c, "call"), field(c, "function", f), text(f, y).
.decl t(x: symbol)
t(x) :- e(_, x, _), x = "io".
.decl roots(r: symbol, k: number)
roots(r, 1) :- e(r, _, _), r = "main".
.decl hit(r: symbol, h: symbol, f: symbol)
hit(r, h, f) :- dfs_first_memo(r, h, f, e, t, roots).
.decl reaches(r: symbol) cross_file staged
reaches(r) :- hit(r, _, _).
.decl tainted(n: node, p: symbol, x: symbol)
tainted(n, p, x) :- kind(n, "function_definition"), field(n, "name", i), text(i, x), reaches(x), docof(n, d), doc(d, p, _).
.output tainted
"#;
    let files = [("a.py", "def main():\n    step()\n"), ("b.py", "def step():\n    io()\n")];
    let (report, rows) = staged_rows("staged-native", PROGRAM, &files, "tainted");
    assert_eq!(rows, [vec!["a.py".to_owned(), "main".to_owned()]], "{rows:?}");
    assert!(staged(&report, "reaches", 1), "`reaches` is staged: {:?}", stages(&report));
}

/// A run of `program` over `files`, no stratum declined by the native engine (a strict run's stop): its report and
/// `output`'s rows but their node.
fn staged_rows(name: &str, program: &str, files: &[(&str, &str)], output: &str) -> (super::Report, Vec<Vec<String>>) {
    let (report, rows, _) = staged_run(name, program, files, output);
    (report, rows)
}

/// `staged_rows` with the one-pass cut checked against the loop of whole stages, and every split against a whole one
/// (`RERAIL_CUT_CHECK`, `RERAIL_SPLIT_CHECK`, decision 0729 rule 4): a difference fails the run. Its lines: each cut's.
fn checked_rows(name: &str, program: &str, files: &[(&str, &str)], output: &str) -> (super::Report, Vec<Vec<String>>, Vec<String>) {
    let _checks = super::switches::set(&[("RERAIL_CUT_CHECK", "1"), ("RERAIL_SPLIT_CHECK", "1")]);
    // The run resets the profile as it starts; the test's scope keeps its records after (decision 0442).
    let _run = crate::code_rule_dsl::logic::run::scope(crate::code_rule_dsl::logic::native::width::Settings::from_env);
    staged_run(name, program, files, output)
}

/// `staged_rows`, and the one-pass cut's checks' lines (`RERAIL_CUT_CHECK`).
fn staged_run(name: &str, program: &str, files: &[(&str, &str)], output: &str) -> (super::Report, Vec<Vec<String>>, Vec<String>) {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension(name);
    let _ = std::fs::remove_dir_all(&dir);
    for (path, text) in files {
        let to = dir.join("ws").join(path);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::write(to, text).unwrap();
    }
    crate::install_store_functions();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    use crate::code_rule_dsl::logic::profile;
    profile::set(true);
    let ran = super::run(program, &dir.join("ws"), None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18);
    let declined = profile::declined();
    let cut: Vec<String> = profile::decisions().into_keys().filter(|(title, _)| title.starts_with("the one-pass cut checked")).map(|(_, line)| line).collect();
    profile::set(false);
    let report = ran.unwrap();
    assert!(declined.is_empty(), "no stratum the native engine declined: {declined:?}");
    let mut rows: Vec<Vec<String>> = super::super::output::Outputs::open(&dir.join("out")).unwrap().get(output).map(|r| r.shown()).unwrap_or_default().into_iter().map(|r| r[1..].to_vec()).collect();
    rows.sort();
    let _ = std::fs::remove_dir_all(&dir);
    (report, rows, cut)
}

/// Whether a stage of `report` exports `rel` with `rows` rows.
fn staged(report: &super::Report, rel: &str, rows: usize) -> bool {
    report.phase_runs.iter().any(|r| r.name.starts_with(crate::code_rule_dsl::logic::plan::phased::STAGE) && r.exports.iter().any(|(e, n)| e == rel && *n == rows))
}

/// Each stage of `report` by its exports, for a failure's message.
fn stages(report: &super::Report) -> Vec<(&String, &Vec<(String, usize)>)> {
    report.phase_runs.iter().map(|r| (&r.name, &r.exports)).collect()
}

/// Decision 0686 under 0727: a flag over every file that only gates per-file work is a relation of names, staged
/// before the program (decision 0709), and each file reads it. `docin(p)` holds the files defining a name another file
/// defines too, else, when there is none, every file (pure-lazy-runtime-purity's `plp_docin`). Each file derives
/// `inrec`, `checked` and `unchecked` against it in its own part (the run's split, `RERAIL_SPLIT_DUMP`, names none of
/// them cross-file). An edit that turns the flag over for every file (b.py no longer shares `f`) gives every file's
/// rows under the other value, and the rows are a fresh run's. `named_in(x, d)` is placed by a document's id, and the
/// cross-file part reads it (`named`, then `both`), as pure-lazy's walk reads `plp_id_in`.
///
/// No node crosses into the cross-file part (decision 0677), and it reads no base relation (0727): `shared` holds a
/// definition's path and name, a name defined in another file too, and each file's rules relate its own definitions
/// to it.
#[test]
fn a_flag_over_every_file_is_applied_last() {
    const PROGRAM: &str = r#"
.decl def(n: node, x: symbol)
def(n, x) :- kind(n, "function_definition"), field(n, "name", i), text(i, x).
.decl def_path(d: doc, p: symbol, x: symbol)
def_path(d, p, x) :- def(n, x), docof(n, d), doc(d, p, _).
.decl shared(p: symbol, x: symbol) cross_file
shared(p, x) :- def_path(_, p, x), def_path(_, q, x), p != q.
.decl cand(p: symbol) cross_file
cand(p) :- shared(p, _).
.decl any() cross_file
any() :- cand(_).
.decl file_path(d: doc, p: symbol)
file_path(d, p) :- doc(d, p, _).
.decl docin(p: symbol) cross_file staged
docin(p) :- cand(p).
docin(p) :- file_path(_, p), !any().
.decl inrec(n: node)
inrec(n) :- def(n, _), docof(n, d), doc(d, p, _), docin(p).
.decl checked(n: node, p: symbol, x: symbol)
checked(n, p, x) :- inrec(n), def(n, x), docof(n, d), doc(d, p, _).
.decl unchecked(n: node, p: symbol, x: symbol)
unchecked(n, p, x) :- def(n, x), !inrec(n), docof(n, d), doc(d, p, _).
.decl named_in(x: symbol, d: doc)
named_in(x, d) :- inrec(n), def(n, x), docof(n, d).
.decl named(x: symbol) cross_file
named(x) :- named_in(x, _).
.decl both(c: number, p: symbol, x: symbol) cross_file
both(0, p, x) :- named(x), shared(p, x).
.output checked, unchecked, both
"#;
    let files = [("a.py", "def f():\n    pass\n\ndef h():\n    pass\n"), ("b.py", "def f():\n    pass\n"), ("c.py", "def g():\n    pass\n")];
    let edit = ("b.py", "def k():\n    pass\n");
    let make = |name: &str, edits: &[(&str, &str)]| {
        let dir = crate::code_rule_dsl::fixtures::temp().with_extension(name);
        let _ = std::fs::remove_dir_all(&dir);
        for (path, text) in files.iter().chain(edits) {
            let to = dir.join("ws").join(path);
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::write(to, text).unwrap();
        }
        dir
    };
    let run = |dir: &std::path::Path| -> Vec<(String, Vec<String>)> {
        crate::install_store_functions();
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
        // SAFETY: nextest runs each test in a process of its own.
        unsafe { std::env::set_var("RERAIL_SPLIT_DUMP", dir.join("split.txt")) };
        super::run(PROGRAM, &dir.join("ws"), None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
        let outputs = super::super::output::Outputs::open(&dir.join("out")).unwrap();
        let mut rows: Vec<(String, Vec<String>)> = ["checked", "unchecked", "both"]
            .iter()
            .flat_map(|o| outputs.get(o).map(|r| r.shown()).unwrap_or_default().into_iter().map(move |r| (o.to_string(), r[1..].to_vec())))
            .collect();
        rows.sort();
        rows
    };
    let row = |o: &str, p: &str, x: &str| (o.to_owned(), vec![p.to_owned(), x.to_owned()]);
    let dir = make("flag-last", &[]);
    let rows = run(&dir);
    assert_eq!(rows, [row("both", "a.py", "f"), row("both", "b.py", "f"), row("checked", "a.py", "f"), row("checked", "a.py", "h"), row("checked", "b.py", "f"), row("unchecked", "c.py", "g")], "{rows:?}");
    // The run's split: none of the gated relations is cross-file.
    let causes: String = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.to_string_lossy().ends_with(".causes.txt"))
        .map(|p| std::fs::read_to_string(p).unwrap())
        .collect();
    assert!(!causes.is_empty(), "no split dumped");
    for r in ["inrec", "checked", "unchecked"] {
        assert!(!causes.lines().any(|l| l.split('\t').next().is_some_and(|h| h == r || h.ends_with(&format!("_{r}")))), "{r} is cross-file:\n{causes}");
    }
    std::fs::write(dir.join("ws").join(edit.0), edit.1).unwrap();
    let rows = run(&dir);
    assert_eq!(rows, [row("checked", "a.py", "f"), row("checked", "a.py", "h"), row("checked", "b.py", "k"), row("checked", "c.py", "g")], "no file shares a name: every file is in: {rows:?}");
    let fresh = make("flag-last-fresh", &[edit]);
    assert_eq!(rows, run(&fresh), "the rows are a fresh run's");
    let _ = std::fs::remove_dir_all(&fresh);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A reader's demand guarding a per-file relation all of whose readers are per-file is each file's own (decision 0692):
/// versioned-merged-identity's shape, `callee(f, x)` asked for at the constructor's name and at each alias of it. The
/// guard's rows are names from every file's aliases, but each file's readers ask only for their own: a run's rows are
/// a whole run's, the guard is derived in the files' part, and an edit dropping a file's alias gives a fresh run's rows.
#[test]
fn a_readers_demand_over_per_file_readers_is_each_files_own() {
    const PROGRAM: &str = r#"
.decl alias(i: node, x: symbol)
alias(i, x) :- kind(i, "aliased_import"), field(i, "alias", a), text(a, x).
.decl rr_reader_demand_callee(x: symbol)
rr_reader_demand_callee("Target").
rr_reader_demand_callee(x) :- alias(_, x).
.decl callee(f: node, x: symbol)
callee(f, x) :- rr_reader_demand_callee(x), kind(f, "identifier"), text(f, x).
.decl ctor(c: node, x: symbol)
ctor(c, "Target") :- kind(c, "call"), field(c, "function", f), callee(f, "Target").
ctor(c, x) :- kind(c, "call"), field(c, "function", f), callee(f, x), alias(i, x), docof(c, d), docof(i, d).
.decl found(c: node, p: symbol, x: symbol)
found(c, p, x) :- ctor(c, x), docof(c, d), doc(d, p, _).
.output found
"#;
    let files = [
        ("a.py", "from m import Target as T\nT()\nTarget()\n"),
        ("b.py", "from m import Target as U\nU()\nT()\n"),
        ("c.py", "T()\nU()\n"),
    ];
    let edit = ("b.py", "U()\nT()\n");
    let make = |name: &str, edits: &[(&str, &str)]| {
        let dir = crate::code_rule_dsl::fixtures::temp().with_extension(name);
        let _ = std::fs::remove_dir_all(&dir);
        for (path, text) in files.iter().chain(edits) {
            let to = dir.join("ws").join(path);
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::write(to, text).unwrap();
        }
        dir
    };
    let run = |dir: &std::path::Path| -> Vec<Vec<String>> {
        crate::install_store_functions();
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
        // SAFETY: nextest runs each test in a process of its own.
        unsafe { std::env::set_var("RERAIL_SPLIT_DUMP", dir.join("split.txt")) };
        super::run(PROGRAM, &dir.join("ws"), None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
        let outputs = super::super::output::Outputs::open(&dir.join("out")).unwrap();
        let mut rows: Vec<Vec<String>> = outputs.get("found").map(|r| r.shown()).unwrap_or_default().into_iter().map(|r| r[1..].to_vec()).collect();
        rows.sort();
        rows
    };
    let row = |p: &str, x: &str| vec![p.to_owned(), x.to_owned()];
    let dir = make("reader-demand", &[]);
    let rows = run(&dir);
    assert_eq!(rows, [row("a.py", "T"), row("a.py", "Target"), row("b.py", "U")], "{rows:?}");
    let read = |suffix: &str| -> String {
        std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.to_string_lossy().ends_with(suffix))
            .map(|p| std::fs::read_to_string(&p).unwrap().lines().map(|l| format!("{}\t{l}\n", p.file_name().unwrap().to_string_lossy())).collect::<String>())
            .collect()
    };
    let (causes, local) = (read(".causes.txt"), read(".local.rerail"));
    assert!(local.contains("rr_reader_demand_callee("), "the guard is derived in the files' part:\n{local}");
    for r in ["rr_reader_demand_callee", "callee", "ctor", "found"] {
        let named: Vec<&str> = causes.lines().filter(|l| l.split('\t').nth(1) == Some(r)).collect();
        assert!(named.is_empty(), "{r} is cross-file: {named:?}");
    }
    std::fs::write(dir.join("ws").join(edit.0), edit.1).unwrap();
    let rows = run(&dir);
    assert_eq!(rows, [row("a.py", "T"), row("a.py", "Target")], "b.py's alias is gone: {rows:?}");
    let fresh = make("reader-demand-fresh", &[edit]);
    assert_eq!(rows, run(&fresh), "the rows are a fresh run's");
    let _ = std::fs::remove_dir_all(&fresh);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A declared input nothing gives (`node-resolve.rerail`'s `spec_resolved`, a proposed core input) is empty: a
/// file-local rule reads it so, positive and negated, as the cross-file part does (decision 0709: the Node pack's
/// readers of it are per-file once the names they read are staged).
#[test]
fn a_declared_input_nothing_gives_is_empty_in_a_files_part() {
    const PROGRAM: &str = r#"
.decl given(n: node, f: symbol)
.input given
.decl free(n: node)
free(n) :- kind(n, "call"), !given(n, _).
.decl taken(n: node, f: symbol)
taken(n, f) :- kind(n, "call"), given(n, f).
.output free, taken
"#;
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("given-nothing");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("ws")).unwrap();
    std::fs::write(dir.join("ws").join("a.py"), "f()\ng()\n").unwrap();
    crate::install_store_functions();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    super::run(PROGRAM, &dir.join("ws"), None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    let outputs = super::super::output::Outputs::open(&dir.join("out")).unwrap();
    assert_eq!(outputs.get("free").map(|r| r.shown().len()), Some(2), "every call is free");
    assert_eq!(outputs.get("taken").map_or(0, |r| r.shown().len()), 0, "none is taken");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0677, fix 2: Python's names through the phase `py_names`. `sym_of` and `site_exported` read the phase's
/// rows at their own file's path (or by a module those name), so they are file-local, and they find what the cross-file
/// rules found before: `site_exported`'s is written out here (`old_exported_at`) and runs beside it, and `sym_of`'s
/// answers are written out as rows (`PY_NAMES_OLD`). The workspace
/// has a package re-exporting a class from a submodule, a chain of two re-exports, a star import under `__all__` and
/// one without, a class's nested class and method read as its attributes, and a module outside the workspace.
const PY_NAMES_FILES: [(&str, &str); 6] = [
    ("pkg/__init__.py", "from .core import App\nfrom .more import *\nfrom .nall import *\n"),
    ("pkg/core.py", "class App:\n    class Meta:\n        pass\n\n    def run(self):\n        pass\n"),
    ("pkg/more.py", "__all__ = [\"helper\"]\n\n\ndef helper():\n    pass\n\n\ndef hidden():\n    pass\n"),
    ("pkg/nall.py", "def visible():\n    pass\n\n\ndef _private():\n    pass\n"),
    ("pkg/chain.py", "from pkg import App as Root\n"),
    ("use.py", "import os\nfrom pkg import App, helper, visible\nfrom pkg.chain import Root\nApp.Meta\nApp.run\nRoot\nhelper\nvisible\nos.path.join\n"),
];

const PY_NAMES_PROGRAM: &str = r#".language python
#include "python/names.rerail"
.decl at(n: node, p: symbol, l: number)
at(n, p, l) :- kind(e, "expression_statement"), child(e, n, 0), node_line_number(n, l), docof(n, d), doc(d, p, _).
.decl used(p: symbol, l: number, q: symbol)
used(p, l, q) :- at(n, p, l), sym_of(n, q).
.output used
.decl exported_at(p: symbol, x: symbol)
exported_at(p, x) :- site_exported(site), binding(s, x, site, _), docof(s, d), doc(d, p, _).
.output exported_at
"#;

/// The rule `py_names` replaced for `site_exported` (before 0677 fix 2): it reads every file's rows. `sym_of`'s old
/// rules (`old_sym`: rules 1 and 3, a module's names resolved through every file's exports) carried a reference's
/// node across files, which 0677's check refuses; this test ran them beside the phase, and they gave the rows its
/// first assertion names.
const PY_NAMES_OLD: &str = r#"
.decl old_exported_at(p: symbol, x: symbol)
old_exported_at(p, x) :- binding(s, x, site, _), kind(s, "module"), module_of(s, m), public_name(m, x), docof(s, d), doc(d, p, _).
.output old_exported_at
"#;

/// The workspace `files` (with `edits` written over them) in a fresh directory named for `name`.
fn py_names_workspace(name: &str, edits: &[(&str, &str)]) -> std::path::PathBuf {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension(name);
    let _ = std::fs::remove_dir_all(&dir);
    for (path, text) in PY_NAMES_FILES.iter().chain(edits) {
        let to = dir.join("ws").join(path);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::write(to, text).unwrap();
    }
    dir
}

/// `program` run over `dir`'s workspace: the report, and each output's rows, shown, by name.
fn py_names_run(dir: &std::path::Path, program: &str) -> (super::Report, std::collections::BTreeMap<String, Vec<Vec<String>>>) {
    crate::install_store_functions();
    let rule = dir.join("program.rerail");
    std::fs::write(&rule, program).unwrap();
    // The Django pack's library, beside the program as beside the pack's rules (`lib/django.rerail`, #930).
    django_beside(dir);
    let program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let report = super::run(&program, &dir.join("ws"), None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    let outputs = super::super::output::Outputs::open(&dir.join("out")).unwrap();
    let rows = ["used", "exported_at", "old_used", "old_exported_at"]
        .into_iter()
        .filter_map(|name| {
            let mut rows: Vec<Vec<String>> = outputs.get(name).map(|r| r.shown())?;
            rows.sort();
            Some((name.to_owned(), rows))
        })
        .collect();
    (report, rows)
}

#[test]
fn python_names_through_the_phase_are_the_cross_file_rules_answers() {
    let dir = py_names_workspace("py-names", &[]);
    let (_, rows) = py_names_run(&dir, &format!("{PY_NAMES_PROGRAM}{PY_NAMES_OLD}"));
    let row = |p: &str, l: i64, q: &str| vec![p.to_owned(), l.to_string(), q.to_owned()];
    assert_eq!(
        rows["used"],
        [
            row("use.py", 4, "pkg.App.Meta"),
            row("use.py", 4, "pkg.core.App.Meta"),
            row("use.py", 5, "pkg.App.run"),
            row("use.py", 5, "pkg.core.App.run"),
            row("use.py", 6, "pkg.core.App"),
            row("use.py", 7, "pkg.more.helper"),
            row("use.py", 8, "pkg.nall.visible"),
            row("use.py", 9, "os.path.join"),
        ],
        "each name, re-exports and star imports followed, and each member of a class read as its attribute (the rows the \
         cross-file rules found): {rows:?}"
    );
    assert_eq!(rows["exported_at"], rows["old_exported_at"], "site_exported finds what the cross-file rule found");
    let exported = |p: &str, x: &str| rows["exported_at"].contains(&vec![p.to_owned(), x.to_owned()]);
    assert!(exported("pkg/more.py", "helper") && !exported("pkg/more.py", "hidden"), "__all__ names helper alone: {:?}", rows["exported_at"]);
    assert!(exported("pkg/nall.py", "visible") && !exported("pkg/nall.py", "_private"), "without __all__, no leading _: {:?}", rows["exported_at"]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0677, fix 2, and 0705's keying by a file's asks: an edit misses the files whose asks' answers changed. A
/// body edit in pkg/core.py misses that file alone. A method added to `App`, which no file asks for, misses it alone
/// too. `App.run` renamed `App.go` changes the answer to use.py's ask `App.run`: core.py and use.py miss, and
/// pkg/__init__.py and chain.py, which re-export App but ask nothing of its members, are read from the memo. The rows
/// are a fresh run's.
#[test]
fn a_python_files_entry_is_kept_under_its_own_names_resolution() {
    let body = ("pkg/core.py", "class App:\n    class Meta:\n        pass\n\n    def run(self):\n        return 1\n");
    let method = ("pkg/core.py", "class App:\n    class Meta:\n        pass\n\n    def run(self):\n        return 1\n\n    def stop(self):\n        pass\n");
    let dir = py_names_workspace("py-names-memo", &[]);
    let (_, before) = py_names_run(&dir, PY_NAMES_PROGRAM);
    std::fs::write(dir.join("ws").join(body.0), body.1).unwrap();
    let (edited, rows) = py_names_run(&dir, PY_NAMES_PROGRAM);
    assert_eq!(rows, before, "a body edit changes no name");
    assert_eq!(edited.memo.0, edited.files - 1, "a body edit misses its own file alone: {:?} of {}", edited.memo, edited.files);
    std::fs::write(dir.join("ws").join(method.0), method.1).unwrap();
    let (edited, rows) = py_names_run(&dir, PY_NAMES_PROGRAM);
    assert_eq!(edited.memo.0, edited.files - 1, "a method no file asks for misses its own file alone: {:?} of {}", edited.memo, edited.files);
    let fresh = py_names_workspace("py-names-memo-fresh", &[method]);
    assert_eq!(rows, py_names_run(&fresh, PY_NAMES_PROGRAM).1, "the rows are a fresh run's");
    let _ = std::fs::remove_dir_all(&fresh);
    let renamed = ("pkg/core.py", method.1.replace("def run(self)", "def go(self)"));
    std::fs::write(dir.join("ws").join(renamed.0), &renamed.1).unwrap();
    let (edited, rows) = py_names_run(&dir, PY_NAMES_PROGRAM);
    assert_eq!(edited.memo.0, edited.files - 2, "core.py and use.py, whose ask App.run changed, alone miss: {:?} of {}", edited.memo, edited.files);
    assert!(!rows["used"].contains(&vec!["use.py".to_owned(), "5".to_owned(), "pkg.core.App.run".to_owned()]), "App.run is gone: {rows:?}");
    let fresh = py_names_workspace("py-names-memo-fresh", &[(renamed.0, &renamed.1)]);
    assert_eq!(rows, py_names_run(&fresh, PY_NAMES_PROGRAM).1, "the rows are a fresh run's");
    let _ = std::fs::remove_dir_all(&fresh);
    let _ = std::fs::remove_dir_all(&dir);
}

/// 0677 fix 3a: a class's ancestors through the phase `py_names` (`ancestor`, keyed by the class's module): a chain
/// across three modules through a package's re-export, a library base through a module alias, an `enum` base, a
/// builtin, and a base of the class's own module.
const PY_CLASSES_FILES: [(&str, &str); 5] = [
    ("models_base.py", "from django.db import models\n\n\nclass Base(models.Model):\n    pass\n"),
    ("app/__init__.py", "from .base import Mid\n"),
    ("app/base.py", "from models_base import Base\n\n\nclass Mid(Base):\n    pass\n"),
    ("other.py", "import os\n\n\nclass Other(Exception):\n    pass\n"),
    ("use.py", "import enum\nfrom app import Mid\n\n\nclass Leaf(Mid):\n    pass\n\n\nclass Color(enum.Enum):\n    pass\n\n\nclass Plain:\n    pass\n\n\nclass Local(Plain):\n    pass\n"),
];

const PY_CLASSES_PROGRAM: &str = r#".language python
#include "python/names.rerail"
.decl anc(p: symbol, q: symbol, b: symbol)
anc(p, q, b) :- class_anc(c, b), class_def(c, q), docof(c, d), doc(d, p, _).
.output anc
.decl lib(p: symbol, q: symbol, b: symbol)
lib(p, q, b) :- class_lib_anc(c, b), class_def(c, q), docof(c, d), doc(d, p, _).
.output lib
"#;

/// The rule `class_anc` replaced for a class's own ancestry (python/scopes' `subclass`, a closure over every file's
/// classes).
const PY_CLASSES_OLD: &str = r#"
.decl old_anc(p: symbol, q: symbol, b: symbol) cross_file
.decl class_at(d: doc, p: symbol, q: symbol)
class_at(d, p, q) :- class_def(c, q), docof(c, d), doc(d, p, _).
.decl class_name(d: doc, q: symbol) staged
class_name(d, q) :- class_def(c, q), docof(c, d).
old_anc(p, q, b) :- class_at(_, p, q), subclass(_, q, b).
.output old_anc
.decl old_lib(p: symbol, q: symbol, b: symbol) cross_file
old_lib(p, q, b) :- class_at(_, p, q), subclass(_, q, b), !class_name(_, b).
.output old_lib
"#;

/// The workspace `PY_CLASSES_FILES` (with `edits` written over them) in a fresh directory named for `name`.
fn py_classes_workspace(name: &str, edits: &[(&str, &str)]) -> std::path::PathBuf {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension(name);
    let _ = std::fs::remove_dir_all(&dir);
    for (path, text) in PY_CLASSES_FILES.iter().chain(edits) {
        let to = dir.join("ws").join(path);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::write(to, text).unwrap();
    }
    dir
}

/// `dir/lib/django.rerail`, the Django pack's library (`packs/django/rules/lib`) as the tree has it now: a program of
/// `dir` includes `lib/django.rerail` beside it, as the pack's own rules do. A copy of its own: not a symbolic link,
/// which the file observer lists as no directory, and not a hard link, through which a later copy onto it (another
/// test's, into the same directory) truncated the checkout's own library to nothing, and every test after it, and the
/// farm's mirror of the checkout, read an empty pack ("relation dj_qs_root is read by the rule for hk and not
/// declared"). A target already there is removed first, so a copy never opens the source as its own target.
fn django_beside(dir: &std::path::Path) {
    let lib = crate::source_tree::root().expect("a checkout").join("packs/django/rules/lib/django.rerail");
    std::fs::create_dir_all(dir.join("lib")).unwrap();
    let to = dir.join("lib/django.rerail");
    match std::fs::remove_file(&to) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => panic!("{}: {e}", to.display()),
    }
    assert!(std::fs::metadata(&lib).unwrap().len() > 0, "{}: the checkout's Django library is empty", lib.display());
    std::fs::copy(&lib, &to).unwrap();
}

/// `anc` and `old_anc`'s rows of a run of `program` over `dir`'s workspace.
fn py_classes_run(dir: &std::path::Path, program: &str) -> (super::Report, std::collections::BTreeMap<String, Vec<Vec<String>>>) {
    crate::install_store_functions();
    let rule = dir.join("program.rerail");
    std::fs::write(&rule, program).unwrap();
    // The Django pack's library, beside the program as beside the pack's rules (`lib/django.rerail`, #930).
    django_beside(dir);
    let program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let report = super::run(&program, &dir.join("ws"), None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    let outputs = super::super::output::Outputs::open(&dir.join("out")).unwrap();
    let rows = ["anc", "old_anc", "lib", "old_lib", "call", "kw", "ref", "meth", "dq", "df", "dk", "dm", "mg", "mc", "mu", "mo", "da", "mm", "hk", "rd"]
        .into_iter()
        .filter_map(|name| {
            let mut rows: Vec<Vec<String>> = outputs.get(name).map(|r| r.shown())?;
            rows.sort();
            Some((name.to_owned(), rows))
        })
        .collect();
    (report, rows)
}

#[test]
fn python_class_ancestry_through_the_phase_is_the_cross_file_closures() {
    let dir = py_classes_workspace("py-classes", &[]);
    let (_, rows) = py_classes_run(&dir, &format!("{PY_CLASSES_PROGRAM}{PY_CLASSES_OLD}"));
    let row = |p: &str, q: &str, b: &str| vec![p.to_owned(), q.to_owned(), b.to_owned()];
    assert_eq!(
        rows["anc"],
        [
            row("app/base.py", "app.base.Mid", "django.db.models.Model"),
            row("app/base.py", "app.base.Mid", "models_base.Base"),
            row("models_base.py", "models_base.Base", "django.db.models.Model"),
            row("other.py", "other.Other", "builtins.Exception"),
            row("use.py", "use.Color", "enum.Enum"),
            row("use.py", "use.Leaf", "app.base.Mid"),
            row("use.py", "use.Leaf", "django.db.models.Model"),
            row("use.py", "use.Leaf", "models_base.Base"),
            row("use.py", "use.Local", "use.Plain"),
        ],
        "each class's ancestors, re-exports followed, a library's base by its name: {rows:?}"
    );
    assert_eq!(rows["anc"], rows["old_anc"], "class_anc finds what the cross-file closure found");
    assert_eq!(
        rows["lib"],
        [
            row("app/base.py", "app.base.Mid", "django.db.models.Model"),
            row("models_base.py", "models_base.Base", "django.db.models.Model"),
            row("other.py", "other.Other", "builtins.Exception"),
            row("use.py", "use.Color", "enum.Enum"),
            row("use.py", "use.Leaf", "django.db.models.Model"),
        ],
        "each class's library ancestors: {rows:?}"
    );
    assert_eq!(rows["lib"], rows["old_lib"], "class_lib_anc finds what the cross-file rule found");
    let _ = std::fs::remove_dir_all(&dir);
}

/// What a class's ancestors of the run assign and define, by symbol (decision 0677 fix 3b: python/names' class_anc_call,
/// class_anc_kw, class_anc_ref, class_anc_method): an ancestor's in a module the class's file never imports
/// (models_base, for use.py's Leaf) included, a callee resolved through its file's imports, and a class's own members
/// not among them.
#[test]
fn python_class_members_reach_each_subclass_through_the_phase() {
    let edits = [
        (
            "models_base.py",
            "from django.db import models\n\n\nclass Base(models.Model):\n    name = models.CharField(max_length=10, unique=True)\n\n    def label(self):\n        return self.name\n",
        ),
        ("app/base.py", "from django.db import models\nfrom models_base import Base\n\n\nclass Mid(Base):\n    objects = models.Manager()\n"),
    ];
    let dir = py_classes_workspace("py-members", &edits);
    let program = r#".language python
#include "python/names.rerail"
.decl call(q: symbol, x: symbol, f: symbol)
call(q, x, f) :- class_anc_call(c, x, f), class_def(c, q).
.output call
.decl kw(q: symbol, x: symbol, k: symbol, v: symbol)
kw(q, x, k, v) :- class_anc_kw(c, x, k, v), class_def(c, q).
.output kw
.decl ref(q: symbol, x: symbol, s: symbol)
ref(q, x, s) :- class_anc_ref(c, x, s), class_def(c, q), s = "django.db.models.Manager".
.output ref
.decl meth(q: symbol, x: symbol)
meth(q, x) :- class_anc_method(c, x), class_def(c, q).
.output meth
"#;
    let (_, rows) = py_classes_run(&dir, program);
    let r = |xs: &[&str]| xs.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        rows["call"],
        [
            r(&["app.base.Mid", "name", "django.db.models.CharField"]),
            r(&["use.Leaf", "name", "django.db.models.CharField"]),
            r(&["use.Leaf", "objects", "django.db.models.Manager"]),
        ],
        "each class's ancestors' calls, its own not among them: {rows:?}"
    );
    assert_eq!(
        rows["kw"],
        [
            r(&["app.base.Mid", "name", "max_length", "10"]),
            r(&["app.base.Mid", "name", "unique", "True"]),
            r(&["use.Leaf", "name", "max_length", "10"]),
            r(&["use.Leaf", "name", "unique", "True"]),
        ],
        "{rows:?}"
    );
    assert_eq!(rows["ref"], [r(&["use.Leaf", "objects", "django.db.models.Manager"])], "{rows:?}");
    assert_eq!(rows["meth"], [r(&["app.base.Mid", "label"]), r(&["use.Leaf", "label"])], "{rows:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A model class read by its symbol in another file (decision 0677 fix 3b: python/django's dj_model_named,
/// dj_model_field, dj_model_field_kw, dj_model_has_method): a queryset in views.py starts at `Book`, defined in
/// shop/models.py, and reads Book's own fields and method and those it inherits from `Base`, in a module views.py
/// never imports, each at the queryset's own root.
#[test]
fn a_django_model_is_read_by_its_symbol_in_another_file() {
    let edits = [
        (
            "models_base.py",
            "from django.db import models\n\n\nclass Base(models.Model):\n    name = models.CharField(max_length=10, unique=True)\n",
        ),
        ("shop/__init__.py", ""),
        (
            "shop/models.py",
            "from django.db import models\nfrom models_base import Base\n\n\nclass Book(Base):\n    pages = models.IntegerField()\n    author = models.ForeignKey(\"Author\", to_field=\"code\")\n\n    def label(self):\n        return self.pages\n",
        ),
        ("views.py", "from shop.models import Book\n\n\ndef count():\n    return Book.objects.filter(pages=1).count()\n"),
    ];
    let dir = py_classes_workspace("dj-models", &edits);
    let program = r#".language python
#include "lib/django.rerail"
.decl dq(p: symbol, mq: symbol)
dq(p, mq) :- dj_qs_class(q, mq), docof(q, d), doc(d, p, _).
.output dq
.decl df(p: symbol, x: symbol, t: symbol)
df(p, x, t) :- dj_qs_model(q, r), dj_model_field(r, x, t), docof(q, d), doc(d, p, _).
.output df
.decl dk(p: symbol, x: symbol, k: symbol, v: symbol)
dk(p, x, k, v) :- dj_qs_model(q, r), dj_model_field_kw(r, x, k, v), docof(q, d), doc(d, p, _).
.output dk
.decl dm(p: symbol, x: symbol)
dm(p, x) :- dj_qs_model(q, r), dj_model_has_method(r, x), docof(q, d), doc(d, p, _).
.output dm
"#;
    django_beside(&dir);
    let (_, rows) = py_classes_run(&dir, program);
    let r = |xs: &[&str]| xs.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>();
    assert_eq!(rows["dq"], [r(&["views.py", "shop.models.Book"])], "{rows:?}");
    assert_eq!(
        rows["df"],
        [
            r(&["views.py", "author", "ForeignKey"]),
            r(&["views.py", "name", "CharField"]),
            r(&["views.py", "pages", "IntegerField"]),
        ],
        "Book's own fields and Base's: {rows:?}"
    );
    assert_eq!(
        rows["dk"],
        [
            r(&["views.py", "author", "to_field", "\"code\""]),
            r(&["views.py", "name", "max_length", "10"]),
            r(&["views.py", "name", "unique", "True"]),
        ],
        "{rows:?}"
    );
    assert_eq!(rows["dm"], [r(&["views.py", "label"])], "{rows:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A model's Meta options and managers read by its symbol in another file (decision 0677 fix 3c: the phase py_names'
/// Django section, python/django's dj_model_group and the rest). views.py imports shop.models alone; the Meta options
/// and the manager's methods come from models_base and shop.managers, which it never imports, each by Django's
/// inheritance: Plank's Meta subclasses its abstract base's (`class Meta(Named.Meta)`), Board declares a Meta of its
/// own and takes none of Named's, Part takes its concrete base's constraints, and Part's manager builds a queryset
/// class that defines get_or_create.
#[test]
fn a_django_models_meta_and_managers_are_read_by_their_symbol_in_another_file() {
    let edits = [
        (
            "models_base.py",
            "from django.db import models\n\n\nclass Named(models.Model):\n    name = models.CharField(max_length=50)\n    owner = models.ForeignKey(\"auth.User\", on_delete=models.CASCADE)\n\n    class Meta:\n        abstract = True\n        unique_together = (\"name\", \"owner\")\n\n\nclass Coded(models.Model):\n    code = models.CharField(max_length=10)\n    kind = models.CharField(max_length=10)\n\n    class Meta:\n        constraints = [\n            models.UniqueConstraint(fields=[\"code\"], name=\"c\"),\n            models.UniqueConstraint(fields=[\"code\", \"kind\"], condition=models.Q(kind=\"a\"), name=\"d\"),\n        ]\n",
        ),
        ("shop/__init__.py", ""),
        (
            "shop/managers.py",
            "from django.db import models\n\n\nclass SlugQuerySet(models.QuerySet):\n    def get_or_create(self, **kw):\n        return super().get_or_create(**kw)\n\n\nclass SlugManager(models.Manager):\n    def get_queryset(self):\n        return SlugQuerySet(self.model, using=self._db)\n",
        ),
        (
            "shop/models.py",
            "from django.db import models\nfrom django.db.models.functions import Lower\nfrom models_base import Coded, Named\nfrom shop.managers import SlugManager\n\n\nclass Plank(Named):\n    class Meta(Named.Meta):\n        ordering = [\"name\"]\n\n\nclass Board(Named):\n    class Meta:\n        managed = False\n\n\nclass Part(Coded):\n    objects = SlugManager()\n\n\nclass Tag(models.Model):\n    label = models.CharField(max_length=10)\n\n    class Meta:\n        constraints = [models.UniqueConstraint(Lower(\"label\"), name=\"l\")]\n",
        ),
        ("views.py", "from shop.models import Board, Part, Plank, Tag\n\n\ndef make():\n    Plank.objects.get_or_create(name=\"n\")\n    Board.objects.get_or_create(name=\"n\")\n    Part.objects.get_or_create(code=\"c\")\n    Tag.objects.get_or_create(label=\"l\")\n"),
    ];
    let dir = py_classes_workspace("dj-meta", &edits);
    let program = r#".language python
#include "lib/django.rerail"
.decl at_view(e: node, mq: symbol)
at_view(e, mq) :- dj_qs_root(_, e), dj_model_named(e, mq), docof(e, d), doc(d, "views.py", _).
.decl mg(mq: symbol, g: symbol, x: symbol)
mg(mq, g, x) :- at_view(e, mq), dj_model_group(e, g, x).
.output mg
.decl mc(mq: symbol, g: symbol, x: symbol)
mc(mq, g, x) :- at_view(e, mq), dj_model_cond_group(e, g, x).
.output mc
.decl mu(mq: symbol)
mu(mq) :- at_view(e, mq), dj_model_unmanaged(e).
.output mu
.decl mo(mq: symbol)
mo(mq) :- at_view(e, mq), dj_model_opaque(e).
.output mo
.decl da(p: symbol, mq: symbol)
da(p, mq) :- dj_model_abstract(e), dj_model_named(e, mq), docof(e, d), doc(d, p, _).
.output da
.decl mm(mq: symbol, a: symbol, x: symbol)
mm(mq, a, x) :- at_view(e, mq), dj_model_manager_method(e, a, x).
.output mm
"#;
    django_beside(&dir);
    let (_, rows) = py_classes_run(&dir, program);
    let r = |xs: &[&str]| xs.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        rows["mg"],
        [
            r(&["shop.models.Part", "models_base.Coded#constraints.0", "code"]),
            r(&["shop.models.Plank", "models_base.Named#unique_together", "name"]),
            r(&["shop.models.Plank", "models_base.Named#unique_together", "owner"]),
        ],
        "Plank takes its abstract base's Meta, Board does not, Part its concrete base's: {rows:?}"
    );
    assert_eq!(
        rows["mc"],
        [r(&["shop.models.Part", "models_base.Coded#constraints.1", "code"]), r(&["shop.models.Part", "models_base.Coded#constraints.1", "kind"])],
        "{rows:?}"
    );
    assert_eq!(rows["mu"], [r(&["shop.models.Board"])], "{rows:?}");
    assert_eq!(rows["mo"], [r(&["shop.models.Tag"])], "an expression constraint: {rows:?}");
    assert_eq!(rows["da"], [r(&["models_base.py", "models_base.Named"]), r(&["shop/models.py", "models_base.Named"])], "{rows:?}");
    assert_eq!(rows["mm"], [r(&["shop.models.Part", "objects", "get_or_create"])], "{rows:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A model's hooks read by its symbol in another file (decision 0677 fix 3d: the phase py_names' Django section,
/// python/django's dj_model_hook and dj_receiver_def). views.py imports shop.models alone. Book's save() is
/// inherited from Stamped, in models_base, which views.py never imports; Book's receivers are connected in
/// shop/signals.py, which nothing imports: a decorated def, and a def connected with `.connect`, both for sender Book.
/// Note's save() only calls the base class's, so it is no hook. signals.py's own defs know they are receivers.
#[test]
fn a_django_models_hooks_are_read_by_their_symbol_in_another_file() {
    let edits = [
        (
            "models_base.py",
            "from django.db import models\n\n\nclass Stamped(models.Model):\n    class Meta:\n        abstract = True\n\n    def save(self, *args, **kwargs):\n        self.updated = None\n        super().save(*args, **kwargs)\n",
        ),
        ("shop/__init__.py", ""),
        (
            "shop/models.py",
            "from django.db import models\nfrom models_base import Stamped\n\n\nclass Book(Stamped):\n    title = models.CharField(max_length=10)\n\n\nclass Note(models.Model):\n    def save(self, *args, **kwargs):\n        \"\"\"Just super.\"\"\"\n        return super().save(*args, **kwargs)\n",
        ),
        (
            "shop/signals.py",
            "from django.db.models.signals import post_save, pre_save\nfrom django.dispatch import receiver\n\nfrom .models import Book\n\n\n@receiver([pre_save, post_save], sender=Book)\ndef book_saved(sender, instance, **kwargs):\n    pass\n\n\ndef book_checked(sender, instance, **kwargs):\n    pass\n\n\npre_save.connect(book_checked, sender=Book)\n",
        ),
        ("views.py", "from shop.models import Book, Note\n\n\ndef bulk():\n    Book.objects.update(title=\"t\")\n    Note.objects.update(title=\"t\")\n"),
    ];
    let dir = py_classes_workspace("dj-hooks", &edits);
    let program = r#".language python
#include "lib/django.rerail"
.decl hk(mq: symbol, k: symbol, h: symbol)
hk(mq, k, h) :- dj_qs_root(_, e), dj_model_named(e, mq), docof(e, d), doc(d, "views.py", _), dj_model_hook(e, k, h).
.output hk
.decl rd(p: symbol, f: symbol, mq: symbol)
rd(p, x, mq) :- dj_receiver_def(f, mq), def_name(f, x), docof(f, d), doc(d, p, _).
.output rd
"#;
    django_beside(&dir);
    let (_, rows) = py_classes_run(&dir, program);
    let r = |xs: &[&str]| xs.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        rows["hk"],
        [
            r(&["shop.models.Book", "save", "Stamped.save() (models_base.py:8)"]),
            r(&["shop.models.Book", "save", "post_save/pre_save receiver `book_saved` (shop/signals.py:7)"]),
            r(&["shop.models.Book", "save", "pre_save receiver `book_checked` (shop/signals.py:16)"]),
        ],
        "Book's inherited save() and its receivers; Note's bare save() is none: {rows:?}"
    );
    assert_eq!(
        rows["rd"],
        [r(&["shop/signals.py", "book_checked", "shop.models.Book"]), r(&["shop/signals.py", "book_saved", "shop.models.Book"])],
        "{rows:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A body edit misses its own file alone; a changed base misses the files whose own classes' ancestry changes
/// (decision 0705's keys: a file's own definitions that facts are handed on of, `own_at`, and their facts; decision
/// 0709 §3's probes read those rows): not other.py, which reaches no class of the hierarchy, nor app/__init__.py,
/// which re-exports Mid and defines no class.
#[test]
fn a_python_files_entry_is_kept_under_its_own_classes_ancestry() {
    let body = ("app/base.py", "from models_base import Base\n\n\nclass Mid(Base):\n    x = 1\n");
    let rebased = ("models_base.py", "from django.db import models\n\n\nclass Base(Exception):\n    pass\n");
    let dir = py_classes_workspace("py-classes-memo", &[]);
    let (_, before) = py_classes_run(&dir, PY_CLASSES_PROGRAM);
    std::fs::write(dir.join("ws").join(body.0), body.1).unwrap();
    let (edited, rows) = py_classes_run(&dir, PY_CLASSES_PROGRAM);
    assert_eq!(rows, before, "a body edit changes no ancestry");
    assert_eq!(edited.memo.0, edited.files - 1, "a body edit misses its own file alone: {:?} of {}", edited.memo, edited.files);
    std::fs::write(dir.join("ws").join(rebased.0), rebased.1).unwrap();
    let (edited, rows) = py_classes_run(&dir, PY_CLASSES_PROGRAM);
    assert_eq!(edited.memo.0, 2, "other.py and app/__init__.py alone hit: {:?} of {}", edited.memo, edited.files);
    let fresh = py_classes_workspace("py-classes-memo-fresh", &[body, rebased]);
    assert_eq!(rows, py_classes_run(&fresh, PY_CLASSES_PROGRAM).1, "the rows are a fresh run's");
    let _ = std::fs::remove_dir_all(&fresh);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0665: a rule over another file's rows, read through an option (`doc_ignored`: a decorator the
/// `pydocstyle.ignore-decorators` option lists, resolved across files), and a constant of the run's settings
/// (`py_version`: `env`, else a file read, else a default). The option's name reaches `option_item` from its
/// reader, as `naming.rerail`'s `method_dec_named(e, o)` from `method_dec_named(e, "pep8-naming.…")`. And an option
/// named by a computed name, as pytest's
/// `option(cat(c, "-require-match-for"), p)`: `option` stays an input, `option_item` is stated still.
const OPTION_READ: &str = r#"
.decl def(n: node, x: symbol)
def(n, x) :- kind(n, "function_definition"), field(n, "name", i), text(i, x).
.decl def_at(x: symbol, d: doc)
def_at(x, d) :- def(n, x), docof(n, d).
// An option's item that names a definition of any file (by its name: no node crosses, decision 0677), read by a
// per-file rule: a relation of names, staged (decision 0729 rule 4).
.decl dec_named(d: doc, o: symbol) cross_file staged
dec_named(d, o) :- option_item(o, _, q), def_at(q, d).
.decl ver(v: symbol)
ver(v) :- env("demo.version", v).
ver(v) :- !env("demo.version", _), env("demo.venv", e), f = cat(e, "/demo.cfg"), file_line(f, _, v).
ver("3.13") :- !env("demo.version", _), !env("demo.venv", _).
.decl shown(p: symbol, x: symbol)
shown(p, x) :- def(n, x), !dec_named(_, "ignore"), ver("3.13"), docof(n, d), doc(d, p, _).
.output shown
.decl flagged(n: node)
flagged(n) :- def(n, x), option(cat(x, "-on"), _).
.output flagged
"#;

/// A run of `OPTION_READ` with `options` over `ws` in the store and output of `dir`: its report and `shown`'s rows.
fn option_read_run(dir: &std::path::Path, options: &serde_json::Value) -> (super::Report, Vec<Vec<String>>) {
    crate::install_store_functions();
    let rule = dir.join("program.rerail");
    std::fs::write(&rule, OPTION_READ).unwrap();
    let program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let report = super::run_with_options(&[&program], &dir.join("ws"), None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18, &Default::default(), options).unwrap();
    let mut rows = super::super::output::Outputs::open(&dir.join("out")).unwrap().get("shown").map(|r| r.shown()).unwrap_or_default();
    rows.sort();
    (report, rows)
}

/// Decision 0665: the run's options and settings are decided before the run. With no `ignore` option, the rule that
/// reads every file's definitions through it cannot hold and goes, and with no `env` the version is the default,
/// folded first: `shown` is per-file, and an edit of one file reads the others from the memo. With the option set,
/// the rule holds and reads across files. Each run's rows are a fresh run's.
#[test]
fn an_option_the_run_does_not_set_is_decided_before_the_run() {
    let make = |name: &str| {
        let dir = crate::code_rule_dsl::fixtures::temp().with_extension(name);
        let _ = std::fs::remove_dir_all(&dir);
        for (path, text) in [("x.py", "def f():\n    pass\n"), ("y.py", "def g():\n    pass\n"), ("z.py", "def h():\n    pass\n")] {
            let to = dir.join("ws").join(path);
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::write(to, text).unwrap();
        }
        dir
    };
    let row = |p: &str, x: &str| vec![p.to_owned(), x.to_owned()];
    let none = serde_json::Value::Null;
    let dir = make("option-decided");
    let (first, rows) = option_read_run(&dir, &none);
    assert_eq!(rows, [row("x.py", "f"), row("y.py", "g"), row("z.py", "h")], "no option: nothing ignored, the default version");
    std::fs::write(dir.join("ws/z.py"), "# an edit\ndef h():\n    pass\n").unwrap();
    let (edited, rows) = option_read_run(&dir, &none);
    assert_eq!(edited.memo.0, edited.files - 1, "shown is per-file: every other file is read from the memo: {:?} of {} (first {:?})", edited.memo, edited.files, first.memo);
    assert_eq!(rows, [row("x.py", "f"), row("y.py", "g"), row("z.py", "h")]);
    let _ = std::fs::remove_dir_all(&dir);
    // The option set: any file defining `h` ignores every definition.
    let set = serde_json::json!({"ignore": ["h"]});
    let dir = make("option-set");
    let (_, rows) = option_read_run(&dir, &set);
    assert_eq!(rows, Vec::<Vec<String>>::new(), "the option set: every definition ignored");
    let _ = std::fs::remove_dir_all(&dir);
    let set = serde_json::json!({"ignore": ["k"]});
    let dir = make("option-set-unmatched");
    let (_, rows) = option_read_run(&dir, &set);
    assert_eq!(rows, [row("x.py", "f"), row("y.py", "g"), row("z.py", "h")], "an option naming no definition ignores none");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0665: which settings a memoised relation's rows can read. A read keyed by the file's own path, or by a
/// folder its own path's row names (directly, or through a relation keyed by it), is the file's own; one through
/// another key (a constant folder, any file's row) is every file's. A phase's exports are no settings (decision 0709:
/// probes key them, `a_files_entry_is_kept_under_its_own_imports_resolution`).
#[test]
fn a_relation_reads_its_own_files_settings_only_through_its_own_path() {
    use crate::code_rule_dsl::logic::plan::corpus::memo::{SettingsScope, settings_scopes};
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("settings-scopes");
    std::fs::create_dir_all(&dir).unwrap();
    let rule = dir.join("program.rerail");
    std::fs::write(&rule, r#"
.decl dep(dir: symbol, m: symbol)
dep(dir, m) :- package_field(dir, "dependencies/react", m).
.decl own(n: node)
own(n) :- kind(n, "function_definition"), docof(n, d), doc(d, p, _), package_for(p, dir), dep(dir, _).
.output own
.decl any(n: node)
any(n) :- kind(n, "function_definition"), package_for(_, dir), dep(dir, _).
.output any
.decl root(n: node)
root(n) :- kind(n, "function_definition"), package_field(".", "type", "module").
.output root
.decl none(n: node)
none(n) :- kind(n, "function_definition").
.output none
.decl tsx_names__target_at(p: symbol, s: symbol, t: symbol)
.decl tsx_names__resolved(k: symbol, q: symbol)
.decl tgt(d: number, s: symbol, t: symbol)
tgt(d, s, t) :- doc(d, p, _), tsx_names__target_at(p, s, t).
.decl resolved(n: node, t: symbol)
resolved(n, t) :- kind(n, "identifier"), text(n, s), docof(n, d), tgt(d, s, t), tsx_names__resolved(t, _).
.output resolved
.decl other(n: node, t: symbol)
other(n, t) :- kind(n, "identifier"), text(n, t), tsx_names__resolved(t, _).
.output other
"#).unwrap();
    let v = crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap();
    let placed = crate::code_rule_dsl::logic::plan::body::Placed::whole(v);
    let rels = ["own", "any", "root", "none", "resolved", "other"].map(str::to_owned).into_iter().collect();
    let scopes = settings_scopes(&placed, &rels);
    assert_eq!(scopes.get("own"), Some(&SettingsScope::OwnFile), "{scopes:?}");
    assert_eq!(scopes.get("any"), Some(&SettingsScope::All), "{scopes:?}");
    assert_eq!(scopes.get("root"), Some(&SettingsScope::All), "{scopes:?}");
    assert_eq!(scopes.get("none"), None, "{scopes:?}");
    // A target its own path's row names, carried by a derived relation (`tgt`), keys its module's read as its own.
    assert_eq!(scopes.get("resolved"), Some(&SettingsScope::OwnFile), "{scopes:?}");
    assert_eq!(scopes.get("other"), Some(&SettingsScope::All), "{scopes:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0431 R11 (step 6): a file's programs are made once, at its parse, and kept with its tape. A fresh run
/// makes the HTML file's script at its parse and the batch reads it off the file's record; a run of another program
/// (no memo hit) finds the file's tape in the store and its script with it, parsing nothing; a tape whose record is
/// not known (stored before step 6) has its script made in the batch. The rows are the same each time.
#[test]
fn a_files_programs_are_kept_with_its_tape() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("programs-kept");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("ws")).unwrap();
    std::fs::write(dir.join("ws/a.html"), "<p>x</p>\n<script>f(1)</script>\n").unwrap();
    let run = |extra: &str| -> (super::Report, Vec<Vec<String>>) {
        crate::install_store_functions();
        let rule = dir.join("program.rerail");
        let text = format!(".language javascript\n.embedded on\n.decl calls(x: symbol, p: symbol, l: number)\ncalls(x, p, l) :- kind(c, \"call_expression\"), text(c, x), docof(c, d), doc(d, p, _), node_line_number(c, l).\n.output calls\n{extra}");
        std::fs::write(&rule, text).unwrap();
        let program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
        let out = dir.join("out");
        let _ = std::fs::remove_dir_all(&out);
        let report = super::run(&program, &dir.join("ws"), None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
        let rows = super::super::output::Outputs::open(&out).unwrap().get("calls").map(|r| r.shown()).unwrap_or_default();
        (report, rows)
    };
    let want = [["f(1)", "a.html", "2"]].map(|r| r.map(str::to_owned).to_vec()).to_vec();
    let (fresh, rows) = run("");
    assert_eq!(rows, want, "a fresh run's rows");
    assert_eq!(fresh.programs, (1, 0), "made at the parse, read off the record: none by an embedder in the batch");
    // Another program: no memo hit, the file's tape found by its text.
    let (stored, rows) = run(".decl other(x: symbol)\nother(x) :- kind(c, \"identifier\"), text(c, x).\n.output other\n");
    assert_eq!(rows, want, "a stored tape's rows");
    assert_eq!(stored.file_tapes, (1, 0), "the file's tape is found, not parsed: {:?}", stored.file_tapes);
    assert_eq!(stored.programs, (1, 0), "its script found with it: {:?}", stored.programs);
    // A tape stored with no record: its script made in the batch, as before step 6.
    rusqlite::Connection::open(dir.join("store.sqlite")).unwrap().execute("UPDATE tape_objects SET programs = -1", []).unwrap();
    let (unknown, rows) = run(".decl third(x: symbol)\nthird(x) :- kind(c, \"number\"), text(c, x).\n.output third\n");
    assert_eq!(rows, want, "an unrecorded tape's rows");
    assert_eq!(unknown.programs, (0, 1), "made by its embedder in the batch: {:?}", unknown.programs);
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = None);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A place relation read where a chunk's tape values are admitted, on the CPU (setfix): `line` is
/// the `Loc` view's rows then `Extra`'s spans' (a match's, `places::Places`), and a string annotation's tree is a value
/// whose rows the chunk layers over it (`values::Layered`). The layered view kept the placed view's kind with the
/// values' directory, which the host's join program read as a `PlacedDir`: its directory pointer was the directory's
/// offset in its block, and the run faulted (the 57 data-layer rules over 50 files, every cold run). The lines of the annotation's
/// tree's nodes, the host file's names and the match are each read.
#[test]
fn a_place_relation_with_spans_and_tape_values_is_read_on_the_cpu() {
    let program = "#include \"core.rerail\"\n.language python\n\
        .decl ann_name(x: symbol, l: number)\nann_name(x, l) :- kind(s, \"string\"), parsed(s, \"annotation\", r), within(n, r), text(n, x), node_line_number(n, l).\n\
        .decl host_name(x: symbol, l: number)\nhost_name(x, l) :- kind(n, \"identifier\"), text(n, x), node_line_number(n, l).\n\
        .decl todo(l: number)\ntodo(l) :- document_source(_, sp), line_regex_match(\"TODO\", sp, m), place_line_number(m, l).\n\
        .decl lines(k: symbol, x: symbol, l: number)\nlines(\"ann\", x, l) :- ann_name(x, l).\nlines(\"host\", x, l) :- host_name(x, l).\nlines(\"todo\", \"TODO\", l) :- todo(l).\n.output lines\n";
    let file = "x: \"List[Node]\" = 1\n# TODO\ny = 2\n";
    let (_, rows) = batch_run_on("places-values-cpu", &[("a.py", file)], program, "lines", crate::code_rule_dsl::typing::file_local::Binding::Cpu);
    let mut rows = rows;
    rows.sort();
    let (ann, rest): (Vec<_>, Vec<_>) = rows.into_iter().partition(|r| r[0] == "ann");
    // The annotation's tree's nodes, each on the host's line 1 (`List`, `Node`, and the trees holding them).
    assert!(["List", "Node"].iter().all(|x| ann.iter().any(|r| r[1] == *x && r[2] == "1")), "the annotation's names: {ann:?}");
    assert!(ann.iter().all(|r| r[2] == "1"), "every annotation node on line 1: {ann:?}");
    let want: Vec<Vec<String>> = [["host", "x", "1"], ["host", "y", "3"], ["todo", "TODO", "2"]].map(|r| r.map(str::to_owned).to_vec()).to_vec();
    assert_eq!(rest, want);
}

/// Decision 0431 R5's run: `program` (`.rerail`, with its includes) over `files` in a store of its own, giving the report
/// and the rows of `output`, as shown.
fn batch_run(name: &str, files: &[(&str, &str)], program: &str, output: &str) -> (super::Report, Vec<Vec<String>>) {
    batch_run_on(name, files, program, output, crate::code_rule_dsl::typing::file_local::Binding::Cpu)
}

/// `batch_run` under `binding`.
fn batch_run_on(name: &str, files: &[(&str, &str)], program: &str, output: &str, binding: crate::code_rule_dsl::typing::file_local::Binding) -> (super::Report, Vec<Vec<String>>) {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension(name);
    let _ = std::fs::remove_dir_all(&dir);
    let ws = dir.join("ws");
    std::fs::create_dir_all(&ws).unwrap();
    for (path, text) in files {
        std::fs::write(ws.join(path), text).unwrap();
    }
    let rule = dir.join("program.rerail");
    std::fs::write(&rule, program).unwrap();
    let flat = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let report = super::run(&flat, &ws, None, &dir.join("out"), "program", binding, 1 << 18).unwrap();
    let rows = super::super::output::Outputs::open(&dir.join("out")).unwrap().get(output).map(|r| r.shown()).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    (report, rows)
}

/// Decision 0431 R5: a chunk's batch is built once: an HTML file's scripts are its grammar's programs (§4), made from
/// its tape at its load, so the batch is built with them; no slice round asks for them, the batch never grows, and
/// every script's calls are read.
#[test]
fn a_files_programs_build_no_second_batch() {
    let html = "<!doctype html>\n<script>\nlet a = f(1);\n</script>\n<script type=\"module\">g(2)</script>\n";
    let (_, calls) = batch_run("r5-programs", &[("a.html", html)], r#"
.language html
#include "html/embeds.rerail"
.decl calls(x: symbol)
calls(x) :- kind(r, "raw_text"), parsed(r, "javascript", p), within(c, p), kind(c, "call_expression"), text(c, x).
.output calls
"#, "calls");
    assert_eq!(calls, [["f(1)"], ["g(2)"]].map(|r| r.map(str::to_owned).to_vec()).to_vec(), "both scripts' calls");
}

/// Decision 0597 rule 8, within a run: a tape value is its text's, not its place's. Two files' strings holding one
/// annotation text are one value, made and parsed once, given both places; a rule reading it through either place
/// finds its nodes (the files' rows are each their own).
#[test]
fn one_annotation_text_in_two_files_is_one_value() {
    let program = r#"
.language python
.decl ann_in(f: symbol, x: symbol)
ann_in(f, x) :- string_annotation(s), docof(s, d), doc(d, f, _), parsed(s, "annotation", r), within(m, r), kind(m, "identifier"), text(m, x).
.output ann_in
"#;
    let files = [("a.py", "x: \"List[int]\" = []\n"), ("b.py", "def g(y: \"List[int]\"): pass\n")];
    let (report, rows) = batch_run("r8-one-text", &files, program, "ann_in");
    assert_eq!((report.values_admitted, report.guest_parses), (1, 1), "one text, one value, parsed once");
    let set = rows.into_iter().map(|r| r.join("\t")).collect::<std::collections::BTreeSet<String>>();
    assert_eq!(set, ["a.py\tList", "a.py\tint", "b.py\tList", "b.py\tint"].map(str::to_owned).into(), "both places read the value");
}

/// Decision 0431 R10: a string a rule parses is parsed in the program's fixpoint (§8). No slice round runs and the
/// batch never grows: each value is admitted once at its first lookup, `'Foo'` (a string inside an annotation's value)
/// in the same run, and parsed once. A scan lists no value's nodes (`flat`: a.py's identifiers alone).
#[test]
fn tape_values_are_read_in_the_fixpoint() {
    let program = r#"
.language python
.decl ann(n: node)
ann(r) :- string_annotation(s), parsed(s, "annotation", r).
ann(r) :- ann(s), kind(s, "string"), parsed(s, "annotation", r).
ann(c) :- ann(p), child(p, c, _).
.decl names(x: symbol)
names(x) :- ann(m), kind(m, "identifier"), text(m, x).
.decl flat(x: symbol)
flat(x) :- kind(m, "identifier"), text(m, x).
.output names, flat
"#;
    let files = [("a.py", "x: \"List[int]\" = []\ndef f(a: \"Optional['Foo']\"): pass\n")];
    let (report, names) = batch_run("r10-names", &files, program, "names");
    assert_eq!(report.values_admitted, 3, "the two annotations' values and 'Foo''s, each admitted once");
    assert_eq!(report.guest_parses, 3, "each value parsed once");
    let set = |rows: Vec<Vec<String>>| rows.into_iter().map(|r| r.join("\t")).collect::<std::collections::BTreeSet<String>>();
    assert_eq!(set(names), ["Foo", "List", "Optional", "int"].map(str::to_owned).into(), "both levels' values are read");
    let (_, flat) = batch_run("r10-flat", &files, program, "flat");
    assert_eq!(set(flat), ["a", "f", "x"].map(str::to_owned).into(), "no scan lists a value's nodes");
}

/// Decision 0431 R8: CPU and Metal give the same rows, the device reading the same tapes, with both kinds: tape values
/// read in the fixpoint (R10's program: values, a value inside one, and a scan that lists none), and a file's programs
/// (an HTML file's scripts), whose `docof` and lines are the file's (R1).
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
#[test]
fn cpu_and_metal_read_the_same_tape_values() {
    use crate::code_rule_dsl::typing::file_local::Binding;
    let values = r#"
.language python
.decl ann(n: node)
ann(r) :- string_annotation(s), parsed(s, "annotation", r).
ann(r) :- ann(s), kind(s, "string"), parsed(s, "annotation", r).
ann(c) :- ann(p), child(p, c, _).
.decl names(x: symbol)
names(x) :- ann(m), kind(m, "identifier"), text(m, x).
.decl flat(x: symbol)
flat(x) :- kind(m, "identifier"), text(m, x).
.output names, flat
"#;
    let files = [("a.py", "x: \"List[int]\" = []\ndef f(a: \"Optional['Foo']\"): pass\n")];
    // Every stratum the device can run is placed there (`placement::Binding::Always`), and the rows it reads, the
    // chunk's and its values', are read where they are (copy 0353 step 6 is not taken for them): a run with values
    // uploads no more than the same program over a file with none (whose uploads are the engine's, its empty versions
    // and the like), but for `parsed`: the grammar its atoms give is a filter of the input, and an input a constant
    // filters is uploaded still (Q310), its rows' three columns.
    let q266 = |rows: u64| 8 * 3 * rows;
    let uploaded = || rerail_prof::copies::sites().into_iter().filter(|(site, _)| site.name.contains("DevRel::upload")).map(|(_, t)| t.bytes).sum::<u64>();
    let on_device = |name: &str, files: &[(&str, &str)], program: &str, output: &str| {
        let bound = crate::code_rule_dsl::logic::plan::placement::set_binding(crate::code_rule_dsl::logic::plan::placement::Binding::Always);
        let before = uploaded();
        let got = batch_run_on(name, files, program, output, Binding::Metal);
        drop(bound);
        (got, uploaded() - before)
    };
    let none = [("a.py", "x = []\ndef f(a): pass\n")];
    for output in ["names", "flat"] {
        let (cpu, on_cpu) = batch_run_on(&format!("r8-{output}-cpu"), &files, values, output, Binding::Cpu);
        let ((metal, on_metal), bytes) = on_device(&format!("r8-{output}-metal"), &files, values, output);
        let (_, base) = on_device(&format!("r8-{output}-none"), &none, values, output);
        // `parsed`'s rows: the three annotations' places.
        assert!(bytes <= base + q266(3), "{output}: the values' rows are read where they lie ({bytes} bytes uploaded, {base} with no values)");
        assert!(!on_cpu.is_empty(), "{output}: rows");
        assert_eq!(on_metal, on_cpu, "{output}: the device's rows are the CPU's");
        assert_eq!((metal.values_admitted, metal.guest_parses), (cpu.values_admitted, cpu.guest_parses), "{output}: the same values, read alike");
    }
    let html = "<!doctype html>\n<script>\nlet a = f(1);\n</script>\n<script type=\"module\">g(2)</script>\n";
    let programs = r#"
.language html
#include "html/embeds.rerail"
.decl calls(x: symbol, d: number, l: number)
calls(x, d, l) :- kind(r, "raw_text"), parsed(r, "javascript", p), within(c, p), kind(c, "call_expression"), text(c, x), docof(c, d), node_line_number(c, l).
.output calls
"#;
    let (_, on_cpu) = batch_run_on("r8-programs-cpu", &[("a.html", html)], programs, "calls", Binding::Cpu);
    // The programs are the grammar's, made with the batch (§4): their rows are read where they lie, as the file's are,
    // and a run uploads no more than over a file with no script, but for `parsed`'s rows (Q310), one a script.
    let ((_, on_metal), bytes) = on_device("r8-programs-metal", &[("a.html", html)], programs, "calls");
    let (_, base) = on_device("r8-programs-none", &[("a.html", "<!doctype html>\n<p>x</p>\n")], programs, "calls");
    assert!(bytes <= base + q266(2), "a file's programs are read where they lie ({bytes} bytes uploaded, {base} with none)");
    assert_eq!(on_cpu.len(), 2, "both scripts' calls: {on_cpu:?}");
    assert_eq!(on_cpu[0][1], on_cpu[1][1], "both scripts are the file's: {on_cpu:?}");
    // Each call's line is its host's: `f(1)` on line 3, `g(2)` on line 5 (an embedded program's places read through its
    // segments, decision 0665).
    let mut lines: Vec<&str> = on_cpu.iter().map(|r| r[2].as_str()).collect();
    lines.sort_unstable();
    assert_eq!(lines, ["3", "5"], "the calls' host lines: {on_cpu:?}");
    assert_eq!(on_metal, on_cpu, "a file's programs: the device's rows are the CPU's");
}

/// Decision 0431 R6, a guard of today's: within one run, equal texts are parsed once, whichever files hold them.
#[test]
fn equal_texts_are_parsed_once_a_run() {
    let (dir, run) = tape_value_runs("tv-once", &[("a.py", "x: \"List[int]\" = []\ny: \"Baz\" = 1\n"), ("b.py", "z: \"List[int]\" = []\n")]);
    let first = run("");
    assert_eq!(first.guest_parses, 2, "\"List[int]\" and \"Baz\", once each");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0431 R6: a text the last run parsed is not parsed again when its file is edited elsewhere. The file is
/// evaluated again; its annotation's tape is the last run's, found by the text's key.
#[test]
fn an_edit_elsewhere_parses_no_text_the_last_run_parsed() {
    let (dir, run) = tape_value_runs("tv-edit", &[("a.py", "x: \"List[int]\" = []\n")]);
    assert_eq!(run("").guest_parses, 1);
    std::fs::write(dir.join("ws/a.py"), "# an edit elsewhere\nx: \"List[int]\" = []\n").unwrap();
    let edited = run("");
    assert_eq!(edited.guest_parses, 0, "the annotation's text is the last run's");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0431 R6: a new file holding a text a run parsed before parses nothing: one text is one tape, wherever.
#[test]
fn a_new_file_with_a_text_parsed_before_parses_nothing() {
    let (dir, run) = tape_value_runs("tv-new-file", &[("a.py", "x: \"List[int]\" = []\n")]);
    assert_eq!(run("").guest_parses, 1);
    std::fs::write(dir.join("ws/b.py"), "y: \"List[int]\" = []\n").unwrap();
    assert_eq!(run("").guest_parses, 0, "b.py's annotation is a.py's tape");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0431 R6: an edited rule (a new program, every file evaluated again) parses no text the last run parsed,
/// as an edit parses no file (`an_edit_parses_no_file_the_last_run_read`).
#[test]
fn an_edited_rule_parses_no_text_the_last_run_parsed() {
    let (dir, run) = tape_value_runs("tv-rule-edit", &[("a.py", "x: \"List[int]\" = []\n"), ("b.py", "y: \"Optional[Foo]\" = None\n")]);
    assert_eq!(run("").guest_parses, 2);
    assert_eq!(run(", x != \"r6\"").guest_parses, 0, "the annotations' tapes are the last run's");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The prepared program is keyed by the linked program's version (0276 §2): an edit of a finding's words alone finds
/// it prepared (decision 0225 §3: the words are the writer's), and an edit of a rule prepares another.
#[test]
fn a_message_edit_finds_the_program_prepared_and_a_rule_edit_does_not() {
    crate::install_store_functions();
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("prepared-key");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.py"), "assert x\nwhile y:\n    pass\n").unwrap();
    let policy = |words: &str, kind: &str| {
        format!(".policy \"p\" revision 1\n.language python\n.violation P(at: node) \"{words}\"\nP(n) :- kind(n, \"{kind}\").\n")
    };
    let keys = |text: &str| {
        super::run(text, &dir, None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
        super::with_prepared(|kept| kept.keys().copied().collect::<std::collections::BTreeSet<_>>())
    };
    super::with_prepared(|kept| kept.clear());
    let first = keys(&policy("one", "assert_statement"));
    assert!(!first.is_empty(), "the run kept its prepared program");
    assert_eq!(keys(&policy("two words", "assert_statement")), first, "the words alone changed: the same key");
    let edited = keys(&policy("one", "while_statement"));
    assert_eq!(edited.difference(&first).count(), 1, "a rule edit prepares another program");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0431 R9 (django-bugs' 2e9d16bc8, ported): a finding's lowering derives `rr_unplaced(clause)` for a finding
/// at a node whose document is no file's, an output; a run whose `rr_unplaced` holds rows is refused, naming the
/// clauses. A finding at a file's node derives none, and its run is not refused.
#[test]
fn a_finding_no_file_holds_is_refused_naming_its_clause() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("unplaced");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("ws")).unwrap();
    std::fs::write(dir.join("ws/a.py"), "assert x\n").unwrap();
    let text = ".policy \"p\" revision 1\n.language python\n.violation Assert(at: node) \"an assert\"\nAssert(n) :- kind(n, \"assert_statement\").\n";
    let v = crate::code_rule_dsl::logic::rr::parse_version(text).unwrap();
    let shown = v.show();
    // The nodes of no file's document, and the finding's rule refusing one of them by its clause.
    let unplaced = crate::code_rule_dsl::logic::rr::UNPLACED_NODE;
    assert!(shown.contains("rr_unplaced(\"Assert\") :- ") && shown.contains(&format!("{unplaced}($rr_n) :- ")) && shown.contains("!doc("), "the lowering writes R9's rules:\n{shown}");
    assert!(v.output_names().iter().any(|o| o == crate::code_rule_dsl::logic::rr::UNPLACED));
    let out = dir.join("out");
    let run = |text: &str, out: &std::path::Path| super::run(text, &dir.join("ws"), None, out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18);
    run(text, &out).unwrap();
    assert_eq!(crate::code_rule_dsl::logic::plan::output::shown(&out, "violation").unwrap().len(), 1, "a file's node: found");
    assert!(crate::code_rule_dsl::logic::plan::output::shown(&out, crate::code_rule_dsl::logic::rr::UNPLACED).unwrap().is_empty(), "and placed");
    // A run whose `rr_unplaced` holds a row (here derived outright) is refused, naming the clause.
    // Its rule reads `kind(_, "assert_statement")`, merged into `Assert`: an export now, the first run's output alone.
    // The file's memo entry holds no exported rows of it, so the file is a miss, not a hit with none.
    let second = format!("{text}rr_unplaced(\"Assert\") :- kind(_, \"assert_statement\").\n");
    let out2 = dir.join("out2");
    let err = run(&second, &out2).err().map(|e| e.to_string()).unwrap_or_default();
    assert!(err.contains("Assert") && err.contains("tape value"), "{err:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A rule whose head holds no variable, over a file's nodes (`zz("A") :- kind(_, "assert_statement")`), holds its row
/// when a node matches, as one with a variable does, in a language's run (its program split by file).
#[test]
fn a_constant_head_over_a_files_nodes_holds_its_row() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("constant-head");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("ws")).unwrap();
    std::fs::write(dir.join("ws/a.py"), "assert x\n").unwrap();
    let text = "\
.policy \"p\" revision 1
.language python
.violation Assert(at: node) \"an assert\"
Assert(n) :- kind(n, \"assert_statement\").
.decl c1(c: symbol)
c1(\"A\") :- kind(_, \"assert_statement\").
.decl c2(c: symbol)
c2(c) :- kind(_, \"assert_statement\"), c = \"A\".
.decl c3(c: symbol)
c3(\"A\") :- kind(n, \"assert_statement\"), n = n.
.decl v(n: node)
v(n) :- kind(n, \"assert_statement\").
.output c1, c2, c3, v
";
    let out = dir.join("out");
    super::run(text, &dir.join("ws"), None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    let got: Vec<(String, usize)> = ["c1", "c2", "c3", "v"].iter().map(|r| (r.to_string(), crate::code_rule_dsl::logic::plan::output::shown(&out, r).unwrap().len())).collect();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(got, [("c1".to_owned(), 1), ("c2".to_owned(), 1), ("c3".to_owned(), 1), ("v".to_owned(), 1)]);
}

/// The engine's Git programs (`git::SOURCE_CHECKS`, `ROOT_TREE`, `INVENTORY`) each read as one program, their library
/// modules included by name and each read once: what each derives is declared, and so are the trailers `git.rerail`
/// includes (`git/messages.rerail`, which includes `git.rerail` again).
#[test]
fn the_git_programs_read_their_library_once() {
    for (name, text, derives) in [
        ("source checks", super::git::SOURCE_CHECKS, "git_selected_source_blob"),
        ("root tree", super::git::ROOT_TREE, "git_root_tree_error"),
        ("inventory", super::git::INVENTORY, "inventory_error"),
    ] {
        let v = crate::code_rule_dsl::logic::rr::parse_version(text).unwrap_or_else(|e| panic!("{name}: {e}"));
        for rel in [derives, "git_trailer", "git_tree_entry"] {
            assert!(v.decl_of(rel).is_some(), "{name}: {rel} is not declared");
        }
    }
}

/// Decision 0597 (`logic::contexts`), through the library: a context of quoted annotations holds its own instance of the library's `unparen` (and what it reads),
/// while the host keeps its own for its own rules; the roots are the annotations' trees the host parses.
#[test]
fn a_context_holds_the_librarys_rules_it_reaches_as_its_own() {
    use crate::code_rule_dsl::logic::rr::parse_version;
    let rules_of = |v: &crate::code_rule_dsl::logic::program_image::Version, rel: &str| -> Vec<String> { v.rules().filter(|r| v.rel_name(r.head().rel()) == rel).map(|r| v.show_rule(r)).collect() };
    let text = "\
.language python
#include \"python/ast.rerail\"
.decl quoted_root(r: node)
quoted_root(r) :- string_annotation(s), parsed(s, \"annotation\", r).
.decl quoted_inner(r: node, e: node)
quoted_inner(r, e) :- quoted_root(r), unparen(r, e).
.decl host_inner(e: node)
host_inner(e) :- kind(n, \"parenthesized_expression\"), unparen(n, e).
.decl seen(e: node)
seen(e) :- quoted(_, e).
seen(e) :- host_inner(e).
.output seen
.context quoted of python roots quoted_root exports quoted_inner
.from python quoted_root for quoted
.from quoted quoted_inner as quoted
";
    let v = parse_version(text).unwrap();
    let all = v.show();
    assert!(!rules_of(&v, "rr_pass_quoted_unparen").is_empty(), "the context's own unparen: {all}");
    assert!(rules_of(&v, "rr_pass_quoted_quoted_inner").iter().all(|r| r.contains("rr_pass_quoted_unparen(") && r.contains(" quoted_root(")), "{all}");
    assert!(!rules_of(&v, "unparen").is_empty() && rules_of(&v, "host_inner").iter().all(|r| r.contains(" unparen(")), "the host's own: {all}");
    assert!(rules_of(&v, "seen").iter().any(|r| r.contains("rr_pass_quoted_quoted_inner(")), "{all}");
}

// ---- decision 0597: a guest context is a pass of its own rules (step 2's ladder) ----

/// A host whose annotations are a context: the context's identifiers, read back by the host (`quoted_names`).
const ANNOTATION_PASS: &str = "\
.language python
#include \"python/ast.rerail\"
.decl quoted_root(r: node)
quoted_root(r) :- string_annotation(s), parsed(s, \"annotation\", r).
.decl ann_ident(x: symbol)
ann_ident(x) :- kind(i, \"identifier\"), text(i, x).
.decl quoted_names(x: symbol)
quoted_names(x) :- names(x).
.output quoted_names
.context quoted of python roots quoted_root exports ann_ident
.from quoted ann_ident as names
";

/// A program of no context, for a pack beside one.
const PLAIN_PASS: &str = ".language python\n#include \"python/ast.rerail\"\n.decl inner(e: node)\ninner(m) :- unparen(_, m).\n.output inner\n";

/// `program` over one file read as a policy file is (`parse_file_version`), printed, and run (`corpus::run`): the rows
/// of `rel`.
fn printed_run(name: &str, file: (&str, &str), program: &str, rel: &str) -> Vec<Vec<String>> {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension(name);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(file.0), file.1).unwrap();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let path = dir.join("g.rerail");
    std::fs::write(&path, program).unwrap();
    let printed = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&path).unwrap()).unwrap();
    let out = dir.join("out");
    super::run(&printed, &dir, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap_or_else(|e| panic!("{e}"));
    let rows = crate::code_rule_dsl::logic::plan::output::shown(&out, rel).unwrap_or_default();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = None);
    let _ = std::fs::remove_dir_all(&dir);
    rows
}

/// 0597 rung 2.2: a program whose host reads a context's export runs on each path a program is read by: a policy
/// file read and printed, a run of it alone, and a pack beside a program of no context.
#[test]
fn a_host_reading_a_contexts_export_runs_on_every_reading_path() {
    let file = ("a.py", "x: \"List[int]\" = []\n");
    let printed = printed_run("pass-printed", file, ANNOTATION_PASS, "quoted_names");
    let (alone, together) = alone_and_together("pass-paths", file, ANNOTATION_PASS, PLAIN_PASS, "quoted_names");
    for (path, rows) in [("printed", &printed), ("alone", &alone), ("in a pack", &together)] {
        assert!(rows.contains(&vec!["List".to_owned()]) && rows.contains(&vec!["int".to_owned()]), "{path}: {rows:?}");
    }
}

/// A relation of names over a guest's code, read by a per-file rule, declared `staged` (decisions 0709, 0727, 0729
/// rule 4), and the stage asks for the guests itself: it holds the demand (`rr_embed_req`) the lowering derives beside
/// `parsed`, which none of the staged rules reads. Without it the stage's `parsed` was empty, and so every name. No
/// context reads the annotations here (`python/ast.rerail`'s `annotation` does: under decision 0597 step 4 a host
/// rule's reads of their nodes are then bounded to the host's, in a stage as in the program; the next test).
#[test]
fn a_staged_relation_over_a_guests_code_asks_for_the_guest() {
    let program = "\
.language python
.decl quoted_root(s: node, r: node)
quoted_root(s, r) :- string_annotation(s), parsed(s, \"annotation\", r).
.decl inner(d: doc, x: symbol) cross_file staged
inner(d, x) :- quoted_root(s, r), within(n, r), kind(n, \"identifier\"), place_text(n, x), docof(s, d).
.decl named(n: node, x: symbol)
named(n, x) :- kind(n, \"string\"), inner(_, x).
.output named
";
    let rows = printed_run("staged-guest", ("a.py", "x: \"List[int]\" = []\n"), program, "named");
    let names: std::collections::BTreeSet<&str> = rows.iter().map(|r| r[1].as_str()).collect();
    assert_eq!(names, std::collections::BTreeSet::from(["List", "int"]), "{rows:?}");
}

/// As the last, where a context reads the annotations: the names are the annotation context's export (`ann_dotted`),
/// as a guest of a context is read by the context's rules alone (decision 0597 step 4), and a stage is prepared as its
/// program, the context with it (2b93934287).
#[test]
fn a_staged_relation_over_a_contexts_export_asks_for_the_guest() {
    let program = "\
.language python
#include \"python/ast.rerail\"
.decl inner(d: doc, x: symbol) cross_file staged
inner(d, x) :- ann_dotted(s, x), docof(s, d).
.decl named(n: node, x: symbol)
named(n, x) :- kind(n, \"string\"), inner(_, x).
.output named
";
    let rows = printed_run("staged-context", ("a.py", "x: \"List[int]\" = []\n"), program, "named");
    let names: std::collections::BTreeSet<&str> = rows.iter().map(|r| r[1].as_str()).collect();
    assert_eq!(names, std::collections::BTreeSet::from(["List", "int"]), "{rows:?}");
}

/// 0597 rung 2.3: a context's views give its roots' nodes alone: the annotation's identifiers are `List` and `int`,
/// never the host's `x`.
#[test]
fn a_contexts_views_are_its_roots_nodes_alone() {
    let file = ("a.py", "x: \"List[int]\" = []\ndef f(y: float): ...\n");
    let (alone, together) = alone_and_together("pass-views", file, ANNOTATION_PASS, PLAIN_PASS, "quoted_names");
    assert_eq!(alone, [["List"], ["int"]]);
    assert_eq!(together, alone);
}

/// A host whose classes a context reads (`.from python defined`), and whose classes the context's names reach back.
const RESOLVING_PASS: &str = "\
.language python
#include \"python/ast.rerail\"
.decl defined(x: symbol)
defined(x) :- kind(c, \"class_definition\"), field(c, \"name\", n), text(n, x).
.decl quoted_root(r: node)
quoted_root(r) :- string_annotation(s), parsed(s, \"annotation\", r).
.decl ann_ident(x: symbol)
ann_ident(x) :- kind(i, \"identifier\"), text(i, x).
.decl resolved(x: symbol)
resolved(x) :- ann_ident(x), defined(x).
.decl quoted_resolved(x: symbol)
quoted_resolved(x) :- res(x).
.decl unnamed(x: symbol)
unnamed(x) :- defined(x), !res(x).
.output quoted_resolved, unnamed
.context quoted of python roots quoted_root exports resolved
.from python defined for quoted
.from quoted resolved as res
";

/// 0597 rung 2.5: a context reads its host's finished rows: `x: \"Foo\"` resolves to the class `Foo`, `y: \"Bar\"`
/// names no class and resolves to none.
#[test]
fn a_context_reads_its_hosts_finished_rows() {
    let file = ("a.py", "class Foo: ...\nclass Baz: ...\nx: \"Foo\" = 1\ny: \"Bar\" = 1\n");
    let (alone, together) = alone_and_together("pass-from", file, RESOLVING_PASS, PLAIN_PASS, "quoted_resolved");
    assert_eq!(alone, [["Foo"]]);
    assert_eq!(together, alone);
}

/// 0597 rung 2.6: host, context, host in one plan: the classes no annotation names (`Baz`) are the host's rows after
/// the context's, which are after the host's classes.
#[test]
fn a_host_reads_a_context_that_read_the_host() {
    let file = ("a.py", "class Foo: ...\nclass Baz: ...\nx: \"Foo\" = 1\ny: \"Bar\" = 1\n");
    let (alone, together) = alone_and_together("pass-order", file, RESOLVING_PASS, PLAIN_PASS, "unnamed");
    assert_eq!(alone, [["Baz"]]);
    assert_eq!(together, alone);
}

/// 0597 rung 2.7: an annotation inside an annotation (`q: "Opt['Baz']"`): a pass's roots are its host's and its own,
/// the roots relation's rules over the pass's own nodes, so the inner string's tree is the context's too.
#[test]
fn an_annotation_inside_an_annotation_is_the_contexts_own_root() {
    let file = ("a.py", "class Baz: ...\nclass Opt: ...\nq: \"Opt['Baz']\" = 1\n");
    let (alone, together) = alone_and_together("pass-nested", file, RESOLVING_PASS, PLAIN_PASS, "quoted_resolved");
    assert_eq!(alone, [["Baz"], ["Opt"]]);
    assert_eq!(together, alone);
}

/// A host whose f-strings' format specs are a context of region roots: the spec's subtree, parsed already, but for
/// its holes (a nested field's `{w}`), which are the host's code.
const SPEC_PASS: &str = "\
.language python
#include \"python/ast.rerail\"
.decl spec_root(s: node)
spec_root(s) :- kind(i, \"interpolation\"), field(i, \"format_specifier\", s).
.decl spec_hole(h: node)
spec_hole(h) :- spec_root(s), child(s, h, _), kind(h, \"format_expression\").
.decl spec_ident(x: symbol)
spec_ident(x) :- kind(i, \"identifier\"), text(i, x).
.decl spec_kind(k: symbol)
spec_kind(k) :- node(_, n, k, _, _).
.decl host_ident(x: symbol)
host_ident(x) :- kind(i, \"identifier\"), text(i, x).
.decl spec_names(x: symbol)
spec_names(x) :- names(x).
.decl spec_kinds(k: symbol)
spec_kinds(k) :- kinds(k).
.output spec_names, spec_kinds, host_ident
.context spec of python roots spec_root holes spec_hole exports spec_ident, spec_kind
.from spec spec_ident as names
.from spec spec_kind as kinds
";

/// 0597 rung 5.1: a region root is bounded at each read, and its holes are its host's: in `f\"{x:>{w}}\"` the spec
/// context sees the `format_specifier` and no identifier, nor the nested field; the host sees `x` and `w`.
#[test]
fn a_regions_holes_are_its_hosts_code() {
    let file = ("a.py", "s = f\"{x:>{w}}\"\n");
    for rel in ["spec_names", "spec_kinds", "host_ident"] {
        let (alone, together) = alone_and_together(&format!("pass-holes-{rel}"), file, SPEC_PASS, PLAIN_PASS, rel);
        assert_eq!(together, alone, "{rel}");
        let has = |x: &str| alone.iter().any(|r| r == &[x]);
        match rel {
            "spec_names" => assert!(alone.is_empty(), "the spec's identifiers: {alone:?}"),
            "spec_kinds" => assert!(has("format_specifier") && !has("format_expression") && !has("identifier") && !has("interpolation"), "the spec's kinds: {alone:?}"),
            _ => assert!(has("x") && has("w") && has("s"), "the host's identifiers: {alone:?}"),
        }
    }
}

/// 0597 rung 5.2: `python/format-spec.rerail` reads a spec's mini-language in the format-spec context, and the host
/// reads its parts: a standard spec's parts as written, a datetime's own spec as no standard one, and a spec with a
/// nested field as neither.
#[test]
fn a_format_spec_is_read_in_its_own_context() {
    let file = ("a.py", "a = f\"{x:>10.2f}\"\nb = f\"{d:%Y}\"\nc = f\"{x:*^+#012,.3e}\"\nd = f\"{x:{w}}\"\ne = f\"{x:}\"\n");
    let program = "\
.language python
#include \"python/format-spec.rerail\"
.decl parts(t: symbol, p: symbol, v: symbol)
parts(t, p, v) :- fmt_spec_part(s, p, v), text(s, t).
.decl std(t: symbol)
std(t) :- fmt_spec_std(s), text(s, t).
.decl other(t: symbol)
other(t) :- fmt_spec_other(s), text(s, t).
.output parts, std, other
";
    let row = |r: &[&str]| r.iter().map(|x| x.to_string()).collect::<Vec<String>>();
    let (parts, together) = alone_and_together("spec-parts", file, program, PLAIN_PASS, "parts");
    assert_eq!(together, parts);
    let want: Vec<Vec<String>> = [
        [":*^+#012,.3e", "align", "^"],
        [":*^+#012,.3e", "alt", "#"],
        [":*^+#012,.3e", "fill", "*"],
        [":*^+#012,.3e", "grouping", ","],
        [":*^+#012,.3e", "precision", "3"],
        [":*^+#012,.3e", "sign", "+"],
        [":*^+#012,.3e", "type", "e"],
        [":*^+#012,.3e", "width", "12"],
        [":*^+#012,.3e", "zero", "0"],
        [":>10.2f", "align", ">"],
        [":>10.2f", "precision", "2"],
        [":>10.2f", "type", "f"],
        [":>10.2f", "width", "10"],
    ]
    .iter()
    .map(|r| row(r))
    .collect();
    let mut got = parts.clone();
    got.sort();
    assert_eq!(got, want);
    let (mut std, _) = alone_and_together("spec-std", file, program, PLAIN_PASS, "std");
    std.sort();
    assert_eq!(std, [row(&[":"]), row(&[":*^+#012,.3e"]), row(&[":>10.2f"])]);
    let (other, _) = alone_and_together("spec-other", file, program, PLAIN_PASS, "other");
    assert_eq!(other, [row(&[":%Y"])]);
}

/// 0597 rung 5.4: `python/sql-template.rerail` reads SQL in an f-string's template in the context `sql`, by the SQL
/// library's rules: the tables a query names, and each hole's place in it, read by the host at its f-strings. A
/// string that reads as no query is no root.
#[test]
fn sql_in_a_template_is_read_in_its_own_context() {
    let file = ("a.py", "def f(db, table, uid, col):\n    db.execute(f\"SELECT name FROM users WHERE id = {uid}\")\n    db.execute(f\"SELECT {col} FROM {table} WHERE a = {uid}\")\n    print(f\"hello {uid} from here\")\n");
    let program = "\
.language python
#include \"python/sql-template.rerail\"
.decl tables(x: symbol, l: number)
tables(x, l) :- sql_template_table(s, x), node_line_number(s, l).
.decl holes(x: symbol, k: symbol, l: number)
holes(x, k, l) :- sql_template_hole(_, i, k), text(i, x), node_line_number(i, l).
.output tables, holes
";
    let row = |r: &[&str]| r.iter().map(|x| x.to_string()).collect::<Vec<String>>();
    let (tables, together) = alone_and_together("sqlt-tables", file, program, PLAIN_PASS, "tables");
    assert_eq!(together, tables);
    assert_eq!(tables, [row(&["users", "2"])]);
    let (mut holes, together) = alone_and_together("sqlt-holes", file, program, PLAIN_PASS, "holes");
    let mut together = together;
    together.sort();
    holes.sort();
    assert_eq!(together, holes);
    assert_eq!(holes, [row(&["{col}", "name", "3"]), row(&["{table}", "table", "3"]), row(&["{uid}", "value", "2"]), row(&["{uid}", "value", "3"])]);
}

/// Decision 0597 rule 8: a pass's kept rows are an input of every chunk, bound empty where the chunk admits no tape
/// value. PYI050 as it was written before d6fec0755c (its `parsed` in a branch of its own body), beside ASYNC100,
/// makes the annotation context's pass read `def_outside`, whose kept rows (`…_rr_kept`) the program declares; over a
/// file with no string to parse, the chunk answers no request in its fixpoint, and they were left unbound: its plan
/// failed ("no statistics for rr_pass_annotation_def_outside_rr_kept.c0") where the engine before the hub's merge ran.
#[test]
fn a_pass_kept_rows_are_bound_in_a_chunk_that_admits_no_value() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("pass-kept-empty");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.py"), "x = 1\n").unwrap();
    let pack = crate::source_tree::native().join("../packs/python/rules");
    let async100 = std::fs::read_to_string(pack.join("ruff-async100-cancel-scope-no-checkpoint.rerail")).unwrap();
    let pyi050 = "\
.policy \"t:pyi050-before\" revision 1
.language python
#include \"python/typing.rerail\"
#include \"python/version.rerail\"
.violation PYI050(at: node) code \"PYI050\" \"NoReturn as a parameter's annotation\"
PYI050(t) :- kind(f, \"function_definition\"), applies(f), sig_param(f, _, _, _, _, a, _), !unset(a), type_bare(a, t),
    (typing_sym(t, \"NoReturn\") ; parsed(t, \"annotation\", r), type_bare(r, n), typing_sym(n, \"NoReturn\")).
.decl applies(f: node)
applies(f) :- in_stub(f).
applies(f) :- kind(f, \"function_definition\"), targets(11).
";
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    // As the `logic` command runs a folder of rule files: one run of them all, the memo on.
    let options = serde_json::json!({ "reuse": true });
    let ran = super::run_with_parsed(&[async100.as_str(), pyi050], &[None, None], &dir, None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18, &super::Typing::default(), &options);
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = None);
    let found = crate::code_rule_dsl::logic::plan::output::shown(&dir.join("out"), "violation").unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    ran.unwrap_or_else(|e| panic!("the run fails: {e}"));
    assert!(found.is_empty(), "no finding over a file of no def or with: {found:?}");
}

/// 0597 rung 2.8: a finding at a context's node stands at its string's line in the file (0431 §3, R9's
/// `guest_place`): the unresolved name of `y: "Bar"`, on line 3.
#[test]
fn a_finding_at_a_contexts_node_stands_at_its_strings_line() {
    let root = crate::code_rule_dsl::fixtures::temp().with_extension("pass-place");
    let (src, rules) = (root.join("src"), root.join("rules"));
    std::fs::create_dir_all(&src).unwrap();
    std::fs::create_dir_all(&rules).unwrap();
    std::fs::write(src.join("a.py"), "class Foo: ...\nx: \"Foo\" = 1\ny: \"Bar\" = 1\n").unwrap();
    let policy = rules.join("unresolved.rerail");
    std::fs::write(
        &policy,
        "\
.policy \"t:unresolved\" revision 1
.language python
#include \"python/ast.rerail\"
.decl defined(x: symbol)
defined(x) :- kind(c, \"class_definition\"), field(c, \"name\", n), text(n, x).
.decl quoted_root(r: node)
quoted_root(r) :- string_annotation(s), parsed(s, \"annotation\", r).
.decl ann_unresolved(i: node)
ann_unresolved(i) :- kind(i, \"identifier\"), text(i, x), !defined(x).
.violation Unresolved(at: node) code \"unresolved\" \"an annotation names no class\"
Unresolved(i) :- unresolved(i).
.context quoted of python roots quoted_root exports ann_unresolved
.from python defined for quoted
.from quoted ann_unresolved as unresolved
",
    )
    .unwrap();
    let report = crate::code_rule_dsl::tools::run_policies(std::slice::from_ref(&policy), &src, &root.join("out"), &serde_json::Value::Null).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    let found: Vec<(u64, String)> = report["diagnostics"].as_array().unwrap().iter().map(|d| (d["line"].as_u64().unwrap_or(0), d["code"].as_str().unwrap_or("").to_owned())).collect();
    assert_eq!(found, [(3, "unresolved".to_owned())], "{report:#}");
}

/// 0597 rung 2.10: a run over files with no root runs no rule of the context (0563 A: no rule can fill it): its nodes
/// are empty, so each of its strata is held empty, no component opened. With a root, its rules run. The profile is the
/// process's, so each run is a child process of its own (`context_root_child`), its heads read from its `heads.tsv`.
#[test]
fn a_run_with_no_root_runs_no_stratum_of_the_context() {
    let ran = |source: &str| -> Vec<String> {
        let directory = tempfile::tempdir().unwrap();
        let profile = directory.path().join("profile");
        let mut child = std::process::Command::new(std::env::current_exe().unwrap());
        child
            .args(["--exact", "code_rule_dsl::logic::plan::corpus::tests::context_root_child", "--ignored", "--nocapture"])
            .env("RERAIL_PROFILE", &profile)
            .env("CONTEXT_ROOT_SOURCE", source);
        let status = crate::code_rule_dsl::logic::plan::corpus::switches::started(|| child.status()).unwrap();
        assert!(status.success());
        // part, head, cpu_s, work (rows into the head's steps), plans
        let heads = std::fs::read_to_string(profile.join("heads.tsv")).unwrap();
        heads.lines().skip(1).filter(|l| l.split('\t').nth(1).is_some_and(|h| h.starts_with("rr_pass_quoted_"))).map(str::to_owned).collect()
    };
    let none = ran("x = 1\ndef f(y: int): ...\n");
    assert!(none.is_empty(), "no root, no rule of the context runs: {none:?}");
    let some = ran("x: \"List[int]\" = []\n");
    // The pass's relation, kept by its tape (rule 8), is derived as `rr_pass_quoted_ann_ident_rr_kd`.
    assert!(some.iter().any(|h| h.split('\t').nth(1).is_some_and(|h| h.starts_with("rr_pass_quoted_ann_ident"))), "with a root they run: {some:?}");
}

#[test]
#[ignore = "child process of a_run_with_no_root_runs_no_stratum_of_the_context"]
fn context_root_child() {
    let source = std::env::var("CONTEXT_ROOT_SOURCE").unwrap();
    printed_run("pass-root", ("a.py", &source), ANNOTATION_PASS, "quoted_names");
}

/// 0597 rung 7.1 (rule 7 on the memo path): an edit that changes no root and nothing the context reads runs none of
/// its strata. A comment added to a file whose annotation is unchanged leaves the context's roots (its values, keyed
/// by their text) and its reads as they were: no stratum of the context runs. An edit of the annotation's text makes
/// a new root, and they run. Each run is a child process (`context_edit_child`) into one store, its heads read from
/// its profile's `heads.tsv`, as rung 2.10's are.
#[test]
fn a_memo_edit_that_changes_no_root_runs_no_stratum_of_the_context() {
    let directory = tempfile::tempdir().unwrap();
    let step = |k: &str, source: &str| -> (Vec<String>, Vec<Vec<String>>) {
        let profile = directory.path().join(format!("profile-{k}"));
        let mut child = std::process::Command::new(std::env::current_exe().unwrap());
        child
            .args(["--exact", "code_rule_dsl::logic::plan::corpus::tests::context_edit_child", "--ignored", "--nocapture"])
            .env("RERAIL_PROFILE", &profile)
            .env("CONTEXT_EDIT_DIR", directory.path())
            .env("CONTEXT_EDIT_SOURCE", source);
        let status = crate::code_rule_dsl::logic::plan::corpus::switches::started(|| child.status()).unwrap();
        assert!(status.success(), "{k}");
        let heads = std::fs::read_to_string(profile.join("heads.tsv")).unwrap_or_default();
        let ran = heads.lines().skip(1).filter_map(|l| l.split('\t').nth(1)).filter(|h| h.contains("rr_pass_quoted_")).map(str::to_owned).collect();
        let rows = crate::code_rule_dsl::logic::plan::output::shown(&directory.path().join("out"), "quoted_names").unwrap_or_default();
        (ran, rows)
    };
    let (cold, rows) = step("cold", "x: \"List[int]\" = []\n");
    assert!(!cold.is_empty() && rows.contains(&vec!["List".to_owned()]), "a cold run runs the context: {cold:?} {rows:?}");
    let (comment, rows) = step("comment", "# a comment\nx: \"List[int]\" = []\n");
    assert!(comment.is_empty(), "a comment changes no root: no stratum of the context runs: {comment:?}");
    assert!(rows.contains(&vec!["List".to_owned()]) && rows.contains(&vec!["int".to_owned()]), "the context's rows stand: {rows:?}");
    let (text, rows) = step("text", "# a comment\nx: \"List[str]\" = []\n");
    assert!(!text.is_empty(), "a new annotation text is a new root: the context runs");
    assert!(rows.contains(&vec!["str".to_owned()]) && !rows.contains(&vec!["int".to_owned()]), "the new text's rows: {rows:?}");
}

#[test]
#[ignore = "child process of a_memo_edit_that_changes_no_root_runs_no_stratum_of_the_context"]
fn context_edit_child() {
    let dir = std::path::PathBuf::from(std::env::var("CONTEXT_EDIT_DIR").unwrap());
    std::fs::write(dir.join("a.py"), std::env::var("CONTEXT_EDIT_SOURCE").unwrap()).unwrap();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let path = dir.join("g.rerail");
    std::fs::write(&path, ANNOTATION_PASS).unwrap();
    let printed = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&path).unwrap()).unwrap();
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::copy(dir.join("a.py"), src.join("a.py")).unwrap();
    super::run(&printed, &src, None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap_or_else(|e| panic!("{e}"));
}

/// 0597 rung 7.2 (rule 8 across chunks): a text a later chunk places is given the pass's rows the first chunk kept
/// under its value, and runs none of the pass's strata. Two files holding one annotation text, each a chunk of its
/// own (`RERAIL_PROBE_NODES`, `RERAIL_CHUNK_NODES`), do the pass's work of one file; both files' rows stand. Each run
/// is a child process (`context_chunks_child`), its heads read from its profile's `heads.tsv` (part, head, cpu_s,
/// work, plans), as rung 2.10's are.
#[test]
fn a_text_a_later_chunk_places_runs_no_stratum_of_the_context() {
    let run = |files: usize| -> (std::collections::BTreeMap<String, u64>, String, Vec<Vec<String>>) {
        let directory = tempfile::tempdir().unwrap();
        let profile = directory.path().join("profile");
        let mut child = std::process::Command::new(std::env::current_exe().unwrap());
        child
            .args(["--exact", "code_rule_dsl::logic::plan::corpus::tests::context_chunks_child", "--ignored", "--nocapture"])
            .env("RERAIL_PROFILE", &profile)
            .env("RERAIL_PROBE_NODES", "1")
            .env("RERAIL_CHUNK_NODES", "1")
            .env("RERAIL_CHUNKS_AT_ONCE", "1")
            .env("CONTEXT_CHUNKS_DIR", directory.path())
            .env("CONTEXT_CHUNKS_FILES", files.to_string());
        let status = crate::code_rule_dsl::logic::plan::corpus::switches::started(|| child.status()).unwrap();
        assert!(status.success(), "{files} files");
        let heads = std::fs::read_to_string(profile.join("heads.tsv")).unwrap_or_default();
        let mut work: std::collections::BTreeMap<String, u64> = std::collections::BTreeMap::new();
        for l in heads.lines().skip(1) {
            let cols: Vec<&str> = l.split('\t').collect();
            if let (Some(h), Some(w)) = (cols.get(1).filter(|h| h.contains("rr_pass_quoted_")), cols.get(3).and_then(|w| w.parse::<u64>().ok())) {
                *work.entry((*h).to_owned()).or_default() += w;
            }
        }
        let report = std::fs::read_to_string(profile.join("profile.txt")).unwrap_or_default();
        let rows = crate::code_rule_dsl::logic::plan::output::shown(&directory.path().join("out"), "quoted_names").unwrap_or_default();
        (work, report, rows)
    };
    let (one, _, rows) = run(1);
    assert!(!one.is_empty() && rows.contains(&vec!["List".to_owned()]), "one file runs the context: {one:?} {rows:?}");
    let (two, report, rows) = run(2);
    assert!(report.contains("2 made in chunks"), "each file a chunk of its own: the text is a value of each");
    assert_eq!(two, one, "the second chunk is given the first's rows: the pass's work is one file's");
    assert!(rows.contains(&vec!["List".to_owned()]) && rows.contains(&vec!["int".to_owned()]), "the rows stand: {rows:?}");
}

#[test]
#[ignore = "child process of a_text_a_later_chunk_places_runs_no_stratum_of_the_context"]
fn context_chunks_child() {
    let dir = std::path::PathBuf::from(std::env::var("CONTEXT_CHUNKS_DIR").unwrap());
    let files: usize = std::env::var("CONTEXT_CHUNKS_FILES").unwrap().parse().unwrap();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let path = dir.join("g.rerail");
    std::fs::write(&path, ANNOTATION_PASS).unwrap();
    let printed = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&path).unwrap()).unwrap();
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    for i in 0..files {
        std::fs::write(src.join(format!("f{i}.py")), format!("v{i}: \"List[int]\" = []\n")).unwrap();
    }
    super::run(&printed, &src, None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap_or_else(|e| panic!("{e}"));
}

/// 0597 rung 2.12: one mechanism on the CPU and the device: 2.3's context views and 2.5's `.from` read give Metal's
/// rows equal to the CPU's, every stratum the device can run placed there.
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
#[test]
fn a_contexts_rows_on_metal_are_the_cpus() {
    use crate::code_rule_dsl::typing::file_local::Binding;
    let file = [("a.py", "class Foo: ...\nx: \"List[int]\" = []\ny: \"Foo\" = 1\nz: \"Bar\" = 1\ndef f(w: float): ...\n")];
    for (name, program, output) in [("views", ANNOTATION_PASS, "quoted_names"), ("from", RESOLVING_PASS, "quoted_resolved")] {
        let (_, cpu) = batch_run_on(&format!("pass-{name}-cpu"), &file, program, output, Binding::Cpu);
        let bound = crate::code_rule_dsl::logic::plan::placement::set_binding(crate::code_rule_dsl::logic::plan::placement::Binding::Always);
        let (_, metal) = batch_run_on(&format!("pass-{name}-metal"), &file, program, output, Binding::Metal);
        drop(bound);
        assert!(!cpu.is_empty(), "{name}: rows");
        assert_eq!(metal, cpu, "{name}: the device's rows are the CPU's");
    }
}

/// A Vue program for `alone_and_together`'s second: one that reads the component and makes no context.
const VUE_PLAIN: &str = ".language vue\n#include \"vue/component.rerail\"\n.decl setup(d: number)\nsetup(d) :- vsetup_doc(d).\n.output setup\n";

/// 0597 rung 5.5: a component's code is two contexts. `script` (vue/script) over its script blocks exports what they
/// declare; `expression` (vue/expression) over the template's code exports the names each piece reads, the template's
/// alone (the script's `base` is never one), and which of them a script declares, read of `script`'s export. The host
/// reads them by each piece's host node (rule 1: no rule sees another context's nodes), here its line.
#[test]
fn a_components_template_and_script_are_contexts_of_their_own() {
    let file = ("a.vue", "<script setup>\nconst count = base\nfunction inc() {}\n</script>\n<template>\n  <button @click=\"inc\">{{ count + other }}</button>\n</template>\n");
    let program = "\
.language vue
#include \"vue/expression.rerail\"
.decl names(x: symbol)
names(x) :- vscript_name(_, x).
.decl reads(x: symbol, l: number)
reads(x, l) :- vtemplate_ref(a, x), node_line_number(a, l).
.decl script_reads(x: symbol)
script_reads(x) :- vtemplate_script_ref(_, x).
.output names, reads, script_reads
";
    let row = |r: &[&str]| r.iter().map(|x| x.to_string()).collect::<Vec<String>>();
    let sorted = |(mut a, mut b): (Vec<Vec<String>>, Vec<Vec<String>>)| {
        a.sort();
        b.sort();
        assert_eq!(b, a);
        a
    };
    assert_eq!(sorted(alone_and_together("vue-names", file, program, VUE_PLAIN, "names")), [row(&["count"]), row(&["inc"])]);
    assert_eq!(sorted(alone_and_together("vue-reads", file, program, VUE_PLAIN, "reads")), [row(&["count", "6"]), row(&["inc", "6"]), row(&["other", "6"])]);
    assert_eq!(sorted(alone_and_together("vue-script-reads", file, program, VUE_PLAIN, "script_reads")), [row(&["count"]), row(&["inc"])]);
}

/// 0597 rung 5.6: no-template-shadow reads a `<script setup>`'s names of the context `script`: `item` of the script
/// shadowed by a v-for's alias is found; a name only the template reads (`items`) is no shadow.
#[test]
fn no_template_shadow_reads_the_scripts_names_of_its_context() {
    let policy = crate::source_tree::native().join("../packs/vue/rules/eslint-plugin-vue-no-template-shadow.rerail");
    let policy = std::fs::read_to_string(policy).unwrap();
    assert!(policy.contains("vscript_name"), "the policy reads the script's names of its context");
    let file = ("a.vue", "<script setup>\nconst item = 1\n</script>\n<template>\n  <ul><li v-for=\"item in items\">{{ item }}</li><li v-for=\"x in items\">{{ x }}</li></ul>\n</template>\n");
    let (found, together) = alone_and_together("vue-shadow", file, &policy, VUE_PLAIN, "shadow");
    assert_eq!(together, found);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].last().map(String::as_str), Some("item"), "{found:?}");
}

/// 0597 step 5: a Vue component's code is pieces of their own, made where a rule asks for one (`demand` embeddings,
/// `embed::vue_code`): each `<script>`, `{{ }}`, directive value and v-for part a TypeScript program at its host node,
/// its nodes at the file's lines and its `docof` the file's (decision 0431 §4). A v-on value is statements, never an
/// expression; v-for's value is its alias and its list. The pieces' nodes are read in the contexts (`expression`,
/// `script`): a guest a context reads is read by the context's rules alone (step 4).
#[test]
fn a_components_code_is_pieces_made_where_a_rule_asks() {
    let file = ("a.vue", "<script setup>\nconst count = base\nfunction inc() {}\n</script>\n<template>\n  <button @click=\"inc\">{{ count + other }}</button>\n  <li v-for=\"(item, i) in items\" :key=\"item\">{{ i }}</li>\n</template>\n");
    let program = "\
.language vue
#include \"vue/script.rerail\"
.decl pieces_in(r: symbol, x: symbol, l: number)
pieces_in(r, x, l) :- vcode(_, g, r), within(i, g), kind(i, \"identifier\"), text(i, x), node_line_number(i, l).
.decl names_in(x: symbol)
names_in(x) :- vscript(p, \"true\"), decl_site(p, x, _, _, _).
.context expression of vue roots vexpr_root exports pieces_in
.context script of vue roots vscript_root exports names_in
.from expression pieces_in
.from script names_in
.decl pieces(r: symbol, x: symbol, l: number)
pieces(r, x, l) :- pieces_in(r, x, l).
.decl files(f: symbol)
files(f) :- vcode(_, g, _), docof(g, d), doc(d, f, _).
files(f) :- vscript(p, _), docof(p, d), doc(d, f, _).
.decl names(x: symbol)
names(x) :- names_in(x).
.output pieces, files, names
";
    let row = |r: &[&str]| r.iter().map(|x| x.to_string()).collect::<Vec<String>>();
    let sorted = |(mut a, mut b): (Vec<Vec<String>>, Vec<Vec<String>>)| {
        a.sort();
        b.sort();
        assert_eq!(b, a);
        a
    };
    let pieces = sorted(alone_and_together("vue-pieces", file, program, VUE_PLAIN, "pieces"));
    let want = [["vue-expression", "count", "6"], ["vue-expression", "i", "7"], ["vue-expression", "item", "7"], ["vue-expression", "other", "6"], ["vue-for-alias", "i", "7"], ["vue-for-alias", "item", "7"], ["vue-for-source", "items", "7"], ["vue-statements", "inc", "6"]];
    assert_eq!(pieces, want.map(|r| row(&r)));
    assert_eq!(sorted(alone_and_together("vue-files", file, program, VUE_PLAIN, "files")), [row(&["a.vue"])]);
    assert_eq!(sorted(alone_and_together("vue-names", file, program, VUE_PLAIN, "names")), [row(&["count"]), row(&["inc"])]);
}

/// A policy's id (its `.policy "<id>"` line).
fn policy_id(program: &str) -> String {
    program.lines().find_map(|l| l.strip_prefix(".policy \"")).and_then(|l| l.split('"').next()).unwrap_or_default().to_owned()
}

/// The rows of `violation` (policy, …, path, line, column, …) of `programs` run as one pack over `files` (path,
/// text) under a directory of their own (`name`).
fn pack_findings(name: &str, files: &[(String, &str)], programs: &[&str]) -> Vec<Vec<String>> {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension(name);
    for (path, text) in files {
        let at = dir.join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let out = dir.join("out");
    let ran = super::run_all(programs, &dir, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18);
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = None);
    ran.unwrap_or_else(|e| panic!("{e}"));
    let rows = crate::code_rule_dsl::logic::plan::output::shown(&out, "violation").unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    rows
}

/// `program`'s relation `rel` over the one file `file`, run alone, and its findings (its rows of `violation`: path,
/// line, column, sorted).
fn findings_alone(name: &str, file: (&str, &str), program: &str, rel: &str) -> (Vec<Vec<String>>, Vec<Vec<String>>) {
    let id = policy_id(program);
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension(name);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(file.0), file.1).unwrap();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let out = dir.join("alone");
    let ran = super::run_all(&[program], &dir, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18);
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = None);
    ran.unwrap_or_else(|e| panic!("{e}"));
    let read = |rel: &str| crate::code_rule_dsl::logic::plan::output::shown(&out, rel).unwrap_or_default();
    let rows = read(&format!("p0_{rel}"));
    let mut found: Vec<Vec<String>> = read("violation").into_iter().filter(|r| r.first() == Some(&id)).map(|r| r[3..].to_vec()).collect();
    found.sort();
    let rows = if rows.is_empty() { read(rel) } else { rows };
    let _ = std::fs::remove_dir_all(&dir);
    (rows, found)
}

/// Each case of the Vue pack's tables: the policy, a component, its violation, and the last column of each finding
/// (`*`: a finding, whatever it says). Each finds that alone, and the same in the pack (rule 5: a relation has one
/// meaning in every program): every case's policy run together, beside no-template-shadow, whose code is the
/// contexts' alone, and no-mutating-props, which reads both contexts, over every case's component, each in a
/// directory of its own (`case<k>/a.vue`). A case's findings in the pack are its policy's in its file.
fn vue_pack_cases(cases: &[(&str, String, &str, Vec<&str>)]) {
    let read = |policy: &str| std::fs::read_to_string(crate::source_tree::native().join(format!("../packs/vue/rules/eslint-plugin-vue-{policy}.rerail"))).unwrap();
    let mut policies: Vec<&str> = cases.iter().map(|c| c.0).chain(["no-template-shadow", "no-mutating-props"]).collect();
    policies.sort_unstable();
    policies.dedup();
    let texts: Vec<String> = policies.iter().map(|p| read(p)).collect();
    let files: Vec<(String, &str)> = cases.iter().enumerate().map(|(k, c)| (format!("case{k}/a.vue"), c.1.as_str())).collect();
    let pack = pack_findings("vue-pack-together", &files, &texts.iter().map(String::as_str).collect::<Vec<_>>());
    let mut wrong = Vec::new();
    for (k, (policy, text, rel, want)) in cases.iter().enumerate() {
        let program = read(policy);
        let id = policy_id(&program);
        let path = format!("case{k}/a.vue");
        let mut together: Vec<Vec<String>> = pack
            .iter()
            .filter(|r| r.first() == Some(&id) && r.get(3) == Some(&path))
            .map(|r| std::iter::once("a.vue".to_owned()).chain(r[4..].iter().cloned()).collect())
            .collect();
        together.sort();
        let run = std::panic::catch_unwind(|| findings_alone(&format!("vue-pack-{policy}"), ("a.vue", text.as_str()), &program, rel));
        let Ok((found, alone)) = run else {
            let e = run.err().unwrap();
            let e = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| (*s).to_owned())).unwrap_or_default();
            wrong.push(format!("{policy} on {text:?}: {e}"));
            continue;
        };
        let mut got: Vec<String> = found.iter().map(|r| if want.first() == Some(&"*") { "*".to_owned() } else { r.last().cloned().unwrap_or_default() }).collect();
        got.sort();
        if got != *want || alone.len() != found.len() || together != alone {
            wrong.push(format!("{policy} on {text:?}: {found:?} (findings {alone:?}, in the pack {together:?}), wanted {want:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// 0597 rung 5.7: the Vue pack's policies that read the template's code find on the examples their headers give what
/// those say (before step 5 the engine parsed no template code: each found nothing there).
#[test]
fn the_vue_packs_template_policies_find_their_examples() {
    let t = |body: &str| format!("<template>\n  {body}\n</template>\n");
    vue_pack_cases(&[
        ("no-unused-vars", t("<ul><li v-for=\"(item, i) in items\">{{ i }}</li></ul>"), "unused_var", vec![]),
        ("no-unused-vars", t("<ul><li v-for=\"(item, i) in items\">{{ item }}</li></ul>"), "unused_var", vec!["i"]),
        ("no-unused-vars", t("<comp v-slot=\"{ a, b }\">{{ b }}</comp>"), "unused_var", vec!["a"]),
        ("no-use-v-if-with-v-for", t("<ul><li v-for=\"u in users\" v-if=\"u.active\">{{ u }}</li></ul>"), "v_if_with_v_for", vec!["*"]),
        ("no-use-v-if-with-v-for", t("<ul><li v-for=\"u in users\" v-if=\"shown\">{{ u }}</li></ul>"), "v_if_with_v_for", vec!["*"]),
        ("valid-v-for", t("<div><my-item v-for=\"x in xs\" /></div>"), "valid_v_for", vec!["*"]),
        ("valid-v-for", t("<ul><li v-for=\"x in xs\" :key=\"id\" /></ul>"), "valid_v_for", vec!["*"]),
        ("valid-v-for", t("<ul><li v-for=\"x in xs\" :key=\"x\" /></ul>"), "valid_v_for", vec![]),
        ("valid-v-for", t("<ul><li v-for=\"(x, 1) in xs\" :key=\"x\" /></ul>"), "valid_v_for", vec!["*"]),
        ("no-v-html", t("<div v-html=\"raw\" />"), "no_v_html", vec!["*"]),
        ("no-unused-refs", t("<div ref=\"box\" />"), "unused_ref", vec!["box"]),
        ("no-unused-refs", t("<div ref=\"box\" @click=\"$refs.box.focus()\" />"), "unused_ref", vec![]),
        ("no-template-shadow", t("<ul><li v-for=\"item in items\"><p v-for=\"item in item.parts\" /></li></ul>"), "shadow", vec!["item"]),
        (
            "no-template-shadow",
            format!("<script>\nexport default {{ data() {{ return {{ item: 1 }} }} }}\n</script>\n{}", t("<ul><li v-for=\"item in items\" /></ul>")),
            "shadow",
            vec!["item"],
        ),
        ("no-template-shadow", t("<ul><li v-for=\"item in items\" /></ul>"), "shadow", vec![]),
    ]);
}

/// 0597 rung 5.9: the Vue pack's policies that read the scripts are context policies (rule 6): their rules run in the
/// context `script` (and `expression`, for the template's code), and each finds on its header's examples what it says,
/// alone and in a pack.
#[test]
fn the_vue_packs_script_policies_find_their_examples() {
    let s = |code: &str| format!("<script>\n{code}\n</script>\n");
    let setup = |code: &str| format!("<script setup>\n{code}\n</script>\n");
    vue_pack_cases(&[
        ("no-async-in-computed-properties", s("export default { computed: { async a() { return 1 } } }"), "async_computed", vec!["*"]),
        ("no-export-in-script-setup", setup("export const a = 1"), "export_in_setup", vec!["*"]),
        ("no-export-in-script-setup", "<script setup lang=\"ts\">\nexport type T = 1\n</script>\n".to_owned(), "export_in_setup", vec![]),
        ("no-dupe-keys", s("export default { props: ['foo'], computed: { foo() { return 1 } } }"), "dupe_key", vec!["foo"]),
        ("no-side-effects-in-computed-properties", s("export default { computed: { a() { this.n++; return 1 } } }"), "side_effect", vec!["*"]),
        ("no-setup-props-reactivity-loss", s("export default { setup({ count }) {} }"), "lost", vec!["*"]),
        ("no-ref-as-operand", setup("import { ref } from 'vue'\nconst n = ref(0)\nif (n) {}"), "ref_operand", vec!["*"]),
        ("no-watch-after-await", s("import { watch } from 'vue'\nexport default { async setup() { await load(); watch(a, f) } }"), "watch_after_await", vec!["*"]),
        ("no-watch-after-await", s("import { watch } from 'vue'\nexport default { async setup() { await load(); const stop = watch(a, f) } }"), "watch_after_await", vec![]),
        ("require-valid-default-prop", s("export default { props: { n: { type: Number, default: '' } } }"), "invalid", vec!["*"]),
        ("return-in-computed-property", s("export default { computed: { foo() { if (a) return 1 } } }"), "no_return", vec!["*"]),
        ("no-mutating-props", s("export default { props: ['list'], methods: { f() { this.list.push(1) } } }"), "mutated", vec!["list"]),
        ("no-mutating-props", format!("{}<template>\n  <div @click=\"list = []\" />\n</template>\n", s("export default { props: ['list'] }")), "mutated", vec!["list"]),
        ("no-unused-refs", format!("{}<template>\n  <div ref=\"box\" />\n</template>\n", s("export default { mounted() { this.$refs.box.focus() } }")), "unused_ref", vec![]),
    ]);
}

/// A guest copy made only of base atoms (`rr_in_typescript_0_decl_site`, over `kind` and `field`) runs above the
/// request whose answer makes the documents it reads (decision 0597): a Vue template's pieces are made where a rule
/// asks, in the run, and `tvar`, vue/code's alone, found nothing until another rule of the program happened to place
/// the copy above the request.
#[test]
fn a_guest_copy_reads_the_pieces_a_request_made_in_its_run() {
    let file = ("a.vue", "<template>\n  <ul><li v-for=\"x in xs\" :key=\"x\" /></ul>\n</template>\n");
    let program = ".language vue\n#include \"vue/code.rerail\"\n.decl o(x: symbol)\no(x) :- tvar(_, x, _, _).\n.output o\n";
    let (alone, together) = alone_and_together("guest-copy-after-request", file, program, VUE_PLAIN, "o");
    assert_eq!((alone, together), (vec![vec!["x".to_owned()]], vec![vec!["x".to_owned()]]));
}

/// 0597 rung 5.8: a context policy over a Vue component's code (rule 6): its rules run in the context `expression`,
/// its violation is the host's read of their export, and a finding at a piece's node stands at that node's own line in
/// the file (a piece's code is the file's bytes): `items` on line 3, in a `{{ }}` that opens on line 2.
#[test]
fn a_finding_at_a_pieces_node_stands_at_its_own_bytes() {
    let root = crate::code_rule_dsl::fixtures::temp().with_extension("piece-place");
    let (src, rules) = (root.join("src"), root.join("rules"));
    std::fs::create_dir_all(&src).unwrap();
    std::fs::create_dir_all(&rules).unwrap();
    std::fs::write(src.join("a.vue"), "<template>\n  <p>{{\n    items\n  }}</p>\n</template>\n").unwrap();
    let policy = rules.join("named.rerail");
    std::fs::write(
        &policy,
        "\
.policy \"t:named\" revision 1
.language vue
#include \"vue/expression.rerail\"
.decl named_at(i: node)
named_at(i) :- vexpr_root(g, _), within(i, g), kind(i, \"identifier\").
.context expression of vue roots vexpr_root exports named_at
.from expression named_at as named
.violation Named(at: node) code \"named\" \"a name\"
Named(i) :- named(i).
",
    )
    .unwrap();
    let report = crate::code_rule_dsl::tools::run_policies(std::slice::from_ref(&policy), &src, &root.join("out"), &serde_json::Value::Null).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    let found: Vec<(u64, String, String)> = report["diagnostics"].as_array().unwrap().iter().map(|d| (d["line"].as_u64().unwrap_or(0), d["path"].as_str().unwrap_or("").to_owned(), d["code"].as_str().unwrap_or("").to_owned())).collect();
    assert_eq!(found, [(3, "a.vue".to_owned(), "named".to_owned())], "{report:#}");
}

/// 0597 rung 5.10: a policy's own rule of a library's context reads the library's relations of that context by their
/// own names (`vname`, vue/component's, which the combined library holds as the context's instance alone), alone and
/// in a pack.
#[test]
fn a_policys_rule_of_a_librarys_context_reads_the_librarys_relations() {
    let program = ".language vue\n#include \"vue/script.rerail\"\n.decl names_in(g: symbol, x: symbol)\nnames_in(g, x) :- vname(_, g, x, _).\n.context script of vue roots vscript_root exports names_in\n.from script names_in as names\n.decl o(g: symbol, x: symbol)\no(g, x) :- names(g, x).\n.output o\n";
    // An object's key, and an array's string (its value, asked of the string's tape in the context).
    let mut got = Vec::new();
    for props in ["{ foo: String }", "['foo']"] {
        let text = format!("<script>\nexport default {{ props: {props} }}\n</script>\n");
        got.push((props, alone_and_together("library-context-relation", ("a.vue", &text), program, VUE_PLAIN, "o")));
    }
    let want = vec![vec!["props".to_owned(), "foo".to_owned()]];
    assert!(got.iter().all(|(_, (alone, together))| *alone == want && together == alone), "{got:?}");
}

/// The texts the combine last read (`kept_texts`): a text's kept modules stand while the text and each library file
/// they list are as kept, so the combine does not read it again. An edited text, or one whose library file changed,
/// is read again.
#[test]
fn a_kept_texts_modules_stand_while_it_and_its_files_are_as_kept() {
    use crate::code_rule_dsl::logic::rr::Modules;
    use std::collections::BTreeSet;
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("kept-texts");
    std::fs::create_dir_all(&dir).unwrap();
    let (a, b) = (dir.join("a.rerail"), dir.join("b.rerail"));
    std::fs::write(&a, ".decl x(n: number)\n").unwrap();
    std::fs::write(&b, ".decl y(n: number)\n").unwrap();
    let (a, b) = (a.canonicalize().unwrap(), b.canonicalize().unwrap());
    let digest = |p: &std::path::Path| -> [u8; 32] {
        use sha2::Digest as _;
        sha2::Sha256::digest(std::fs::read(p).unwrap()).into()
    };
    let modules = |files: &[&std::path::Path], head: &str| Modules {
        files: files.iter().map(|p| (p.to_path_buf(), digest(p), BTreeSet::from([p.file_stem().unwrap().to_string_lossy().into_owned()]))).collect(),
        heads: BTreeSet::from([head.to_owned()]),
        declared: BTreeSet::new(),
    };
    let store = crate::content_store::ContentStore::open(&dir.join("store.sqlite")).unwrap();
    let programs = ["p(1) :- x(1).", "q(1) :- y(1).", "r(1)."];
    let modular = vec![Some(modules(&[&a], "p")), Some(modules(&[&a, &b], "q")), None];
    super::kept_texts::keep(&store, &programs, &modular);
    store.written().unwrap();
    let shown = |known: Vec<Option<Option<Modules>>>| known.into_iter().map(|k| k.map(|m| m.map(|m| format!("{m:?}")))).collect::<Vec<_>>();
    let kept: Vec<_> = modular.iter().map(|m| Some(m.as_ref().map(|m| format!("{m:?}")))).collect();
    assert_eq!(shown(super::kept_texts::known(&store, &programs)), kept, "every text as kept");
    let edited = ["p(1) :- x(1).", "q(2) :- y(1).", "r(1)."];
    assert_eq!(shown(super::kept_texts::known(&store, &edited)), [kept[0].clone(), None, kept[2].clone()], "the edited text is read again");
    std::fs::write(&b, ".decl y(n: number)\n.decl z(n: number)\n").unwrap();
    assert_eq!(shown(super::kept_texts::known(&store, &programs)), [kept[0].clone(), None, kept[2].clone()], "b.rerail changed: its includer is read again");
    drop(store);
    let _ = std::fs::remove_dir_all(&dir);
}

/// t17's catalogue builtins of internal-dead-code's relative imports, as its SQL computes them: `@sub` of three
/// (`length(base) - length(ltrim(base, '.')) - 1`), `@drop_components` (the package less its last parts) and
/// `@join_nonempty` (the non-empty parts joined).
#[test]
fn the_relative_import_builtins_are_the_sqls() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("import-builtins");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.py"), "x = 1\n").unwrap();
    let program = ".language python\n.decl base(b: symbol)\n.decl target(b: symbol, up: number, t: symbol) cross_file\n.output target\n\
                   base(\"..sub\"). base(\".\"). base(\"...\").\n\
                   target(b, up, t) :- base(b), up = @sub(@length(b), @length(@ltrim(b, \".\")), 1),\n\
                       prefix = @drop_components(\"p.q.r\", up), t = @join_nonempty(\".\", prefix, @ltrim(b, \".\"), \"x\").\n";
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let out = dir.join("out");
    let ran = super::run_all(&[program], &dir, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18);
    let got = crate::code_rule_dsl::logic::plan::output::shown(&out, "target").unwrap_or_default();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = None);
    let _ = std::fs::remove_dir_all(&dir);
    ran.unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(got, [[".", "0", "p.q.r.x"], ["...", "2", "p.x"], ["..sub", "1", "p.q.sub.x"]]);
}

/// `.rerail`'s `@substr(s, start, length)` counts from 0: the data-layer programs' forms of SQL's `substr` (a prefix
/// `substr(s, 1, n)`, a suffix `substr(s, -6)`, the rest `substr(s, k + 1)`) give the SQL's texts.
#[test]
fn substr_counts_from_zero_as_the_programs_write_it() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("substr");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.py"), "x = 1\n").unwrap();
    let program = ".language python\n.decl name(n: symbol)\n.decl cut(a: symbol, b: symbol, c: symbol, d: symbol) cross_file\n.output cut\n\
                   name(\"impl/x_async\").\n\
                   cut(a, b, c, d) :- name(n), a = @substr(n, 0, 4), b = @substr(n, @sub(@length(n), 6), 6),\n\
                       c = @substr(n, 0, @sub(@length(n), 6)), d = @substr(n, 5, @length(n)).\n";
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let out = dir.join("out");
    let ran = super::run_all(&[program], &dir, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18);
    let got = crate::code_rule_dsl::logic::plan::output::shown(&out, "cut").unwrap_or_default();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = None);
    let _ = std::fs::remove_dir_all(&dir);
    ran.unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(got, [["impl", "_async", "impl/x", "x_async"]]);
}

/// The data-layer prelude's module path is the path below the package root's parent (`p = @cat(b, "/", q)`): a
/// package at `src/impl` gives `impl/a.py`, one at the top gives the path itself.
#[test]
fn the_data_layer_module_path_is_below_the_package_roots_parent() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("dl-module-path");
    for (path, text) in [("src/impl/__init__.py", ""), ("src/impl/a.py", "x = 1\n"), ("top/__init__.py", ""), ("top/b.py", "y = 2\n")] {
        std::fs::create_dir_all(dir.join(path).parent().unwrap()).unwrap();
        std::fs::write(dir.join(path), text).unwrap();
    }
    let programs = crate::source_tree::native().join("src/code_rule_dsl/logic/programs/data_layer");
    let prelude = std::fs::read_to_string(programs.join("prelude.rerail")).unwrap().replace(".input reference_def, reference_edge\n", "reference_def(n, s) :- kind(n, \"\\u0000\"), text(n, s).\nreference_edge(s, s, s) :- reference_def(_, s).\n");
    let program = format!(".language python\n{prelude}\n.decl path_of(p: symbol, q: symbol)\npath_of(p, q) :- dl_module_path(d, q), doc(d, p).\n.output path_of\n");
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let out = dir.join("out");
    let ran = super::run_all(&[program.as_str()], &dir, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18);
    let mut got = crate::code_rule_dsl::logic::plan::output::shown(&out, "path_of").unwrap_or_default();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = None);
    let _ = std::fs::remove_dir_all(&dir);
    ran.unwrap_or_else(|e| panic!("{e}"));
    got.sort();
    assert_eq!(got, [["src/impl/__init__.py", "impl/__init__.py"], ["src/impl/a.py", "impl/a.py"], ["top/__init__.py", "top/__init__.py"], ["top/b.py", "top/b.py"]]);
}

/// internal_dead_code resolves each base of a class on its own, as the SQL's `coalesce` does per `raw_bases` row: a
/// class with an imported base and a base of its own module has both edges, each at its own ordinal. (The fallback
/// was keyed by the class: one imported base hid every module-local one, and every edge took every base's ordinal.)
/// The program splits with no node crossing (decisions 0677, 0727), and its finding is made in its node's file.
#[test]
fn idc_resolves_each_base_of_a_class_on_its_own() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("idc-bases");
    std::fs::create_dir_all(dir.join("impl")).unwrap();
    std::fs::write(dir.join("impl/__init__.py"), "").unwrap();
    std::fs::write(dir.join("impl/base.py"), "class Imported:\n    pass\n").unwrap();
    std::fs::write(dir.join("impl/a.py"), "from impl.base import Imported\n\n\nclass _Mixin:\n    pass\n\n\nclass Sub(_Mixin, Imported):\n    pass\n\n\ndef _unused():\n    pass\n").unwrap();
    let programs = crate::source_tree::native().join("src/code_rule_dsl/logic/programs/data_layer");
    let read = |name: &str| std::fs::read_to_string(programs.join(name)).unwrap();
    // The prelude's reference graph (`reference_def`, `reference_edge`) has no producer yet (it is W's linker's); the
    // bases do not read it, so it is derived empty here. The edges between definitions are cross-file, as core
    // declares them, made from the program's own per-file `reference_at`, which names its document (decision 0729
    // rule 3, RR320: a cross rule reads no per-file relation that names none).
    let prelude = read("prelude.rerail")
        .replace(".decl reference_edge(src: symbol, dst: symbol, via: symbol)\n", ".decl reference_edge(src: symbol, dst: symbol, via: symbol) cross_file\n")
        .replace(".input reference_def, reference_edge\n", "reference_def(n, s) :- kind(n, \"\\u0000\"), text(n, s).\nreference_edge(s, s, s) :- reference_at(_, _, s).\n");
    let program = format!("{prelude}\n{}\n.output base_edges\n", read("internal_dead_code.rerail"));
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let out = dir.join("out");
    let ran = super::run_all(&[program.as_str()], &dir, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 20);
    let got = crate::code_rule_dsl::logic::plan::output::shown(&out, "base_edges").unwrap_or_default();
    let findings = crate::code_rule_dsl::logic::plan::output::shown(&out, "finding").unwrap_or_default();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = None);
    let _ = std::fs::remove_dir_all(&dir);
    ran.unwrap_or_else(|e| panic!("{e}"));
    // A finding is made in its node's own file from the cross part's names (decision 0727): the private function no
    // module reads is one.
    let dead: Vec<(&str, &str)> = findings.iter().map(|r| (r[0].trim_matches('"'), r[1].trim_matches('"'))).collect();
    assert!(dead.contains(&("high_confidence_functions", "impl.a::_unused")), "{findings:?}");
    let mut pairs: Vec<(String, String)> = got.iter().map(|r| (r[0].clone(), r[1].clone())).collect();
    pairs.sort();
    assert_eq!(pairs, [("impl.a::Sub".to_owned(), "impl.a::_Mixin".to_owned()), ("impl.a::Sub".to_owned(), "impl.base::Imported".to_owned())], "{got:?}");
    assert_ne!(got[0][2], got[1][2], "each base at its own ordinal: {got:?}");
}

/// The join rows a run's components made, from the frames file (`RERAIL_JOIN_FRAMES`, `forms::account`): each
/// `rows <form> <component> made R walked W generic G` line's rows made and its generic joins' rows. A count of the
/// run's join work that the machine's load and the build do not move.
fn join_rows_of(frames: &std::path::Path) -> u64 {
    std::fs::read_to_string(frames).unwrap_or_default().lines().filter(|l| l.starts_with("rows ")).map(join_rows_of_line).sum()
}

/// One `rows` line's rows made and generic joins' rows (`join_rows_of`).
fn join_rows_of_line(l: &str) -> u64 {
    let w: Vec<&str> = l.split(' ').collect();
    let at = |k: &str| w.iter().position(|x| *x == k).and_then(|i| w.get(i + 1)).and_then(|x| x.parse::<u64>().ok()).unwrap_or(0);
    at("made") + at("generic")
}

/// `program` over `files` in a fresh store, its join rows counted (`join_rows_of`), with `env` set for the run; the
/// outputs `shown`.
fn counted_run(name: &str, files: &[(String, String)], program: &str, env: &[(&str, &str)], shown: &[&str]) -> (u64, Vec<Vec<Vec<String>>>) {
    let (rows, got, _) = counted_run_report(name, files, program, env, shown);
    (rows, got)
}

/// Each run's documents built from a kept tape and built by a parse (`Report::file_tapes`): the program's, then each
/// phase's run (`sources`, the stage's, `phase_runs`) by name.
fn documents_of(r: &super::Report) -> Vec<(String, usize, usize)> {
    let one = |name: &str, r: &super::Report| (name.to_owned(), r.file_tapes.0, r.file_tapes.1);
    std::iter::once(one("program", r)).chain(r.phase_runs.iter().map(|p| one(&p.name, &p.report))).collect()
}

/// `counted_run`, with the run's documents (`documents_of`).
fn counted_run_report(name: &str, files: &[(String, String)], program: &str, env: &[(&str, &str)], shown: &[&str]) -> (u64, Vec<Vec<Vec<String>>>, Vec<(String, usize, usize)>) {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension(name);
    let _ = std::fs::remove_dir_all(&dir);
    for (path, text) in files {
        std::fs::create_dir_all(dir.join(path).parent().unwrap()).unwrap();
        std::fs::write(dir.join(path), text).unwrap();
    }
    let frames = dir.with_extension("frames");
    let _ = std::fs::remove_file(&frames);
    // The run's frames file and the test's switches, the test's own (`switches::set`): set in the process, another
    // test's run wrote its frames here and ran with this one's switches (the dead-code budget counted 7895 rows of
    // 7088 beside `a_staged_relation_adds_no_join_work`'s `RERAIL_STAGE_SHARED=off`).
    let frames_path = frames.to_string_lossy().into_owned();
    let mut vars: Vec<(&str, &str)> = vec![("RERAIL_JOIN_FRAMES", frames_path.as_str())];
    vars.extend_from_slice(env);
    let switches = super::switches::set(&vars);
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let out = dir.join("out");
    let ran = super::run_all(&[program], &dir, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 20);
    let got = shown.iter().map(|rel| crate::code_rule_dsl::logic::plan::output::shown(&out, rel).unwrap_or_default()).collect();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = None);
    drop(switches);
    let rows = join_rows_of(&frames);
    // RERAIL_TEST_FRAMES_TOP=1: the run's largest join components, to find what a failed budget spent.
    if std::env::var_os("RERAIL_TEST_FRAMES_TOP").is_some() {
        let text = std::fs::read_to_string(&frames).unwrap_or_default();
        let mut lines: Vec<&str> = text.lines().filter(|l| l.starts_with("rows ")).collect();
        lines.sort_by_key(|l| std::cmp::Reverse(join_rows_of_line(l)));
        eprintln!("FRAMES {name}:\n{}", lines.iter().take(12).copied().collect::<Vec<_>>().join("\n"));
        let mut by: std::collections::BTreeMap<&str, u64> = Default::default();
        for l in &lines { *by.entry(l.split(' ').nth(2).unwrap_or("")).or_default() += join_rows_of_line(l); }
        eprintln!("COMPONENTS {name}: {by:?}");
    }
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_file(&frames);
    let ran = ran.unwrap_or_else(|e| panic!("{e}"));
    (rows, got, documents_of(&ran))
}

/// A small package for internal_dead_code: modules that import each other, classes with bases and methods, functions
/// called across files and some called by none. Fixed, so its join rows are a fixed number.
fn idc_package() -> Vec<(String, String)> {
    let mut files = vec![("impl/__init__.py".to_owned(), String::new())];
    for i in 0..6 {
        let next = (i + 1) % 6;
        let text = format!(
            "from impl.m{next} import C{next}, f{next}\n\n\nclass _Mixin{i}:\n    def helper(self):\n        return 1\n\n\nclass C{i}(_Mixin{i}):\n    def run(self):\n        return f{next}() + self.helper()\n\n    def _unused(self):\n        pass\n\n\ndef f{i}():\n    return C{next}().run()\n\n\ndef _dead{i}():\n    return 0\n"
        );
        files.push((format!("impl/m{i}.py"), text));
    }
    files
}

/// The internal_dead_code program, on its prelude, as `idc_resolves_each_base_of_a_class_on_its_own` runs it.
fn idc_program() -> String {
    let programs = crate::source_tree::native().join("src/code_rule_dsl/logic/programs/data_layer");
    let read = |name: &str| std::fs::read_to_string(programs.join(name)).unwrap();
    let prelude = read("prelude.rerail")
        .replace(".decl reference_edge(src: symbol, dst: symbol, via: symbol)\n", ".decl reference_edge(src: symbol, dst: symbol, via: symbol) cross_file\n")
        .replace(".input reference_def, reference_edge\n", "reference_def(n, s) :- kind(n, \"\\u0000\"), text(n, s).\nreference_edge(s, s, s) :- reference_at(_, _, s).\n");
    format!("{prelude}\n{}\n", read("internal_dead_code.rerail"))
}

/// The dead-code program's join work over a fixed package is held under a budget: a change that makes it derive more
/// fails here, not on a cost run. The budget is the work measured when it was set (2026-11-30, 9485fdfaf6), and a
/// change that lowers the work lowers it. What it caught, measured on this package before it was set: the per-name
/// fork's `pn_path_module` (a row a node for each document's module, 812 G of 591 G on `all`) and the push of
/// `flow0`'s join of `dead_traits` with itself into a run constant (20 M rows on `all`).
#[test]
fn the_dead_code_programs_join_work_is_within_its_budget() {
    let budget_file = crate::source_tree::native().join("crates/tests_corpus/budgets/dead_code_join_rows.txt");
    let text = std::fs::read_to_string(&budget_file).unwrap();
    let budget: u64 = text.lines().find(|l| !l.starts_with('#') && !l.trim().is_empty()).and_then(|l| l.trim().parse().ok()).expect("a budget");
    // The process loads its rule files once (phase 0, `bootstrap.rerail`): a first run pays it, the run measured not.
    let _ = counted_run("idc-budget-warm", &idc_package(), &idc_program(), &[], &[]);
    let (rows, got) = counted_run("idc-budget", &idc_package(), &idc_program(), &[], &["finding"]);
    let dead: Vec<String> = got[0].iter().map(|r| r[1].trim_matches('"').to_owned()).collect();
    assert!(dead.iter().any(|x| x == "impl.m0::_dead0"), "the program ran: {dead:?}");
    eprintln!("JOIN_ROWS {rows}");
    assert!(rows <= budget, "{rows} join rows over the budget of {budget} (tests_corpus/budgets/dead_code_join_rows.txt)");
}

/// A program with one staged relation, `called`, read by a per-file rule (`unused`, each file's functions no file
/// calls): the stage derives `called` before the program (decisions 0709, 0727).
const STAGED_PROGRAM: &str = r##"
.decl fn_def(f: node, d: doc, name: symbol)
fn_def(f, d, x) :- ast(d, f, {"language": "python", "rule": {"all": [{"kind": "function_definition"}, {"has": {"pattern": "$NAME", "field": "name"}}]}}, NAME: n), text(n, x).
.decl call_of(c: node, d: doc, name: symbol)
call_of(c, d, x) :- ast(d, c, {"language": "python", "rule": {"all": [{"kind": "call"}, {"has": {"pattern": "$FN", "field": "function"}}]}}, FN: n), text(n, x).
.decl called(d: doc, name: symbol) cross_file staged  // by the call's document (RR326)
called(d, x) :- call_of(_, d, x).
.decl unused(f: node)
unused(f) :- fn_def(f, _, x), !called(_, x).
.output unused
"##;

/// A staged run parses each file once (`sources`) and builds each document at most twice: in the stage, and in the
/// program after it (`Report::file_tapes`, the program's and each phase's). The program's second build is the gap still
/// open: its own per-file relations (`fn_def` here), which no staged relation reads, are not the stage's (decision 0734
/// hands the program only those below the stage), so it builds every document again to derive them. On `all` the hub's
/// dead-code program built 109 G of documents in its stage and 6.7 G in the program; here, every document twice. When
/// the stage derives them too, the bound is one build a file.
#[test]
fn a_staged_run_parses_each_file_once_and_builds_it_at_most_twice() {
    let program = STAGED_PROGRAM;
    let files = idc_package();
    let (_, got, docs) = counted_run_report("built-at-most-twice", &files, program, &[], &["unused"]);
    assert!(docs.iter().any(|(n, _, _)| n.starts_with(crate::code_rule_dsl::logic::plan::phased::STAGE)), "the run is staged: {docs:?}");
    assert!(!got[0].is_empty(), "the program ran: {got:?}");
    let py = files.iter().filter(|(p, _)| p.ends_with(".py")).count();
    let (taped, parsed) = docs.iter().fold((0, 0), |(b, p), (_, x, y)| (b + x, p + y));
    assert!(parsed <= py, "{parsed} files parsed for {py} files: {docs:?}");
    assert!(taped <= 2 * py, "{taped} documents built from tapes for {py} files: {docs:?}");
    let program = docs.iter().find(|(n, _, _)| n == "program").map_or(0, |(_, x, y)| x + y);
    assert!(program <= py, "the program built {program} documents for {py} files: {docs:?}");
}

/// The stage's relations handed to the program (decision 0734) add no join work: the run makes no more join rows than
/// with the program deriving them again (`RERAIL_STAGE_SHARED=off`), and the same rows. (Unstaged, `RERAIL_STAGE=off`,
/// the program is refused: its per-file `unused` reads the cross-file `called`, decision 0677.) Each run's rule files
/// are loaded first (phase 0, `bootstrap.rerail`, once a process), so the runs measured count their own work alone.
#[test]
fn a_staged_relation_adds_no_join_work() {
    let program = STAGED_PROGRAM;
    let files = idc_package();
    // The process loads its rule files once (phase 0, `bootstrap.rerail`): a first run pays it, the runs measured not.
    let _ = counted_run("staged-work-warm", &files, program, &[], &[]);
    let (staged, got) = counted_run("staged-work", &files, program, &[], &["unused"]);
    let (apart, want) = counted_run("unshared-work", &files, program, &[("RERAIL_STAGE_SHARED", "off")], &["unused"]);
    assert_eq!(got, want, "the same rows, the stage's relations shared or not");
    assert!(!got[0].is_empty(), "{got:?}");
    assert!(staged <= apart, "shared: {staged} join rows; the program deriving them again: {apart}");
}

/// An `ast` atom's capture naming a group of a regex on the root node binds the group's text, as the data layer's
/// `capture.BASE` reads it: none where the group takes no part (`import z`), one row per binding under `each`
/// (`ENTRY` twice in one module), and a name W binds stays W's.
#[test]
fn a_capture_naming_a_regex_group_binds_its_text() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("group-captures");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.py"), "from .pkg import y\nimport z\nimportlib.import_module('p').q\nimportlib.import_module(\"r\").s\n").unwrap();
    let program = ".language python\n.decl base(b: symbol)\n.decl entry(e: symbol)\n.decl top(k: symbol)\n.output base, entry, top\n\
                   base(b) :- ast(d, i, {\"language\":\"python\",\"rule\":{\"all\":[{\"any\":[{\"kind\":\"import_from_statement\"},{\"kind\":\"import_statement\"}]},{\"regex\":\"(?s)^(?:from\\\\s+(?P<BASE>[^\\\\s]+)\\\\s+)?import\\\\s+(?P<ITEMS>.*)$\"}]}}, BASE: b).\n\
                   entry(e) :- ast(d, x, {\"language\":\"python\",\"rule\":{\"all\":[{\"kind\":\"module\"},{\"regex\":\"(?P<ENTRY>\\\\bimport_module\\\\(\\\\s*['\\\"](?P<module>[^'\\\"]+)['\\\"]\\\\s*\\\\)\\\\.(?P<attr>[A-Za-z_]\\\\w*))\"}]}}, ENTRY: e).\n\
                   top(k) :- ast(d, i, {\"language\":\"python\",\"rule\":{\"all\":[{\"kind\":\"import_statement\"},{\"pattern\":\"$ENTRY\"},{\"regex\":\"(?P<ENTRY>z)\"}]}}, ENTRY: n), kind(n, k).\n";
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let out = dir.join("out");
    let ran = super::run_all(&[program], &dir, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18);
    let read = |rel: &str| crate::code_rule_dsl::logic::plan::output::shown(&out, rel).unwrap_or_default();
    let got = (read("base"), read("entry"), read("top"));
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = None);
    let _ = std::fs::remove_dir_all(&dir);
    ran.unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(got.0, [[".pkg"]], "BASE binds in `from .pkg import y` alone");
    assert_eq!(got.1, [["import_module(\"r\").s"], ["import_module('p').q"]], "ENTRY binds at each of its bindings");
    assert_eq!(got.2, [["import_statement"]], "a name a pattern binds is W's node");
}

/// A matcher whose captures are its root's field children (as `Absorb` writes them, decision 0106 §4) has its rows
/// read from the tape at the transducer's roots (`ast_wave::direct_captures`, t50 step 6): the same rows as W's matcher
/// at each root (`RERAIL_AST_DIRECT_CAPTURES=off`), a capture in a field holding two kinds and a root with none.
#[test]
fn field_captures_read_from_the_tape_are_ws() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("field-captures");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.py"), "a.b.c\nx.y\nf(1).z\ng(h)\nk.m(n)\n").unwrap();
    let program = ".language python\n.decl attr(t: symbol)\n.decl callee(t: symbol)\n.output attr, callee\n\
                   attr(t) :- ast(d, r, {\"language\":\"python\",\"rule\":{\"all\":[{\"kind\":\"attribute\"},{\"has\":{\"field\":\"attribute\",\"kind\":\"identifier\",\"pattern\":\"$C1\",\"stopBy\":\"neighbor\"}}]}}, C1: x), text(x, t).\n\
                   callee(t) :- ast(d, r, {\"language\":\"python\",\"rule\":{\"all\":[{\"kind\":\"call\"},{\"has\":{\"field\":\"function\",\"kind\":\"identifier\",\"pattern\":\"$C1\",\"stopBy\":\"neighbor\"}}]}}, C1: x), text(x, t).\n";
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let run = |out: &str| {
        let out = dir.join(out);
        super::run_all(&[program], &dir, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap_or_else(|e| panic!("{e}"));
        let read = |rel: &str| crate::code_rule_dsl::logic::plan::output::shown(&out, rel).unwrap_or_default();
        (read("attr"), read("callee"))
    };
    let direct = run("direct");
    let by_w = {
        let _off = super::switches::set(&[("RERAIL_AST_DIRECT_CAPTURES", "off")]);
        run("by-w")
    };
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = None);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(direct.0, [["b"], ["c"], ["m"], ["y"], ["z"]]);
    assert_eq!(direct.1, [["f"], ["g"]]);
    assert_eq!(direct, by_w, "the tape's field children are W's captures");
}

/// A matcher's captures read from the tape by their paths from the root (`matcher::bind::Binder`, decision 0107 §2)
/// are W's rows (`RERAIL_AST_DIRECT_CAPTURES=off`): an `inside` to a neighbor and through a field, a chain of
/// relations, a `stopBy` rule among nested functions (a return's nearest function), an `any` whose arms bind the
/// capture by different paths, a `has` to a field child where it is absent, a regex group beside a node capture, and
/// sibling walks: a `not` of a `follows`, and a capture its nearest earlier sibling. `classed` is `raw_module_name`'s
/// shape: an `any` of `inside … end` arms that bind the capture, one testing a nested `inside … end` at each ancestor
/// (read from the root's ancestors, read once: `bind::At`).
#[test]
fn captures_read_by_their_paths_are_ws() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("path-captures");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("a.py"),
        "from .pkg import y\nfrom ..up.down import z\n@dec\ndef f(a, b: int, c=1) -> str:\n    def g(d: bool):\n        return d\n    return a\n@deco\nclass K(Base, Other):\n    def m(self) -> K:\n        return self\ndef h(p, q, /, r, s):\n    pass\n",
    )
    .unwrap();
    let program = r#".language python
.decl decorated(dec: node, def: node)
.decl annotated(type: node, owner: symbol)
.decl returns(ret: node, owner: symbol)
.decl param(p: symbol)
.decl base(b: symbol, class: symbol)
.decl from(base: symbol, module: node)
.decl positional(p: symbol)
.decl before(p: symbol, q: symbol)
.decl classed(t: symbol, c: symbol)
.output decorated, annotated, returns, param, base, from, positional, before, classed
decorated(r, x) :- ast(d, r, {"language":"python","rule":{"kind":"decorator","inside":{"kind":"decorated_definition","stopBy":"neighbor","has":{"pattern":"$D","any":[{"kind":"function_definition"},{"kind":"class_definition"}],"stopBy":"neighbor"}}}}, D: x).
annotated(r, o) :- ast(d, r, {"language":"python","rule":{"kind":"type","any":[{"inside":{"field":"return_type","kind":"function_definition","stopBy":"end","has":{"field":"name","pattern":"$O","stopBy":"neighbor"}}},{"inside":{"field":"type","kind":"typed_parameter","stopBy":"end","inside":{"kind":"function_definition","stopBy":"end","has":{"field":"name","pattern":"$O","stopBy":"neighbor"}}}}]}}, O: x), text(x, o).
returns(r, o) :- ast(d, r, {"language":"python","rule":{"kind":"return_statement","inside":{"kind":"function_definition","stopBy":{"kind":"function_definition"},"has":{"field":"name","pattern":"$F","stopBy":"neighbor"}}}}, F: x), text(x, o).
param(t) :- ast(d, r, {"language":"python","rule":{"inside":{"kind":"parameters","stopBy":"neighbor"},"any":[{"kind":"identifier","pattern":"$P"},{"kind":"typed_parameter","has":{"kind":"identifier","pattern":"$P","stopBy":"neighbor"}},{"kind":"default_parameter","has":{"field":"name","pattern":"$P","stopBy":"neighbor"}}]}}, P: x), text(x, t).
base(b, c) :- ast(d, r, {"language":"python","rule":{"kind":"identifier","inside":{"kind":"argument_list","stopBy":"neighbor","inside":{"kind":"class_definition","stopBy":"neighbor","has":{"field":"name","pattern":"$C","stopBy":"neighbor"}}}}}, C: x), text(r, b), text(x, c).
from(b, x) :- ast(d, r, {"language":"python","rule":{"kind":"import_from_statement","regex":"^from (?P<BASE>\\.+)","has":{"field":"module_name","pattern":"$M","stopBy":"neighbor"}}}, BASE: b, M: x).
positional(t) :- ast(d, r, {"language":"python","rule":{"kind":"identifier","pattern":"$P","inside":{"kind":"parameters","stopBy":"neighbor","has":{"kind":"positional_separator","stopBy":"neighbor"}},"not":{"follows":{"kind":"positional_separator","stopBy":"end"}}}}, P: x), text(x, t).
before(t, u) :- ast(d, r, {"language":"python","rule":{"kind":"identifier","inside":{"kind":"parameters","stopBy":"neighbor","inside":{"kind":"function_definition","stopBy":"neighbor","has":{"field":"name","regex":"^h$","stopBy":"neighbor"}}},"follows":{"kind":"identifier","pattern":"$Q","stopBy":"end"}}}, Q: x), text(r, t), text(x, u).
classed(t, c) :- ast(d, r, {"language":"python","rule":{"kind":"identifier","any":[{"inside":{"all":[{"kind":"class_definition"},{"has":{"field":"name","pattern":"$C","stopBy":"neighbor"}},{"not":{"inside":{"kind":"function_definition","stopBy":"end"}}}],"stopBy":"end"}},{"inside":{"kind":"function_definition","stopBy":"end","has":{"field":"name","pattern":"$C","stopBy":"neighbor"}}}]}}, C: x), text(r, t), text(x, c).
"#;
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let rels = ["decorated", "annotated", "returns", "param", "base", "from", "positional", "before", "classed"];
    let run = |out: &str| {
        let out = dir.join(out);
        super::run_all(&[program], &dir, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap_or_else(|e| panic!("{e}"));
        rels.map(|rel| crate::code_rule_dsl::logic::plan::output::shown(&out, rel).unwrap_or_default())
    };
    let direct = run("direct");
    let by_w = {
        let _off = super::switches::set(&[("RERAIL_AST_DIRECT_CAPTURES", "off")]);
        run("by-w")
    };
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = None);
    let _ = std::fs::remove_dir_all(&dir);
    let wrong: Vec<_> = rels.iter().zip(direct.iter().zip(&by_w)).filter(|(_, (d, w))| d != w || d.is_empty()).collect();
    assert!(wrong.is_empty(), "each relation has rows, the tape's paths W's captures (relation, (tape, W)): {wrong:?}");
    let mut annotated: Vec<&str> = direct[1].iter().map(|row| row[1].as_str()).collect();
    annotated.sort();
    assert_eq!(annotated, ["f", "f", "g", "m"], "a return type's function, and a typed parameter's");
    let mut owners: Vec<&str> = direct[2].iter().map(|row| row[1].as_str()).collect();
    owners.sort();
    assert_eq!(owners, ["f", "g", "m"], "each return's nearest function");
    assert_eq!(direct[0].len(), 2, "a decorator of a function and one of a class");
    assert_eq!(direct[3], [["a"], ["b"], ["c"], ["d"], ["p"], ["q"], ["r"], ["s"], ["self"]]);
    assert_eq!(direct[4], [["Base", "K"], ["Other", "K"]]);
    assert_eq!(direct[6], [["p"], ["q"]], "the parameters before the separator");
    assert_eq!(direct[7], [["q", "p"], ["r", "q"], ["s", "r"]], "each parameter's nearest earlier one");
    assert_eq!(direct[5].iter().map(|row| row[0].as_str()).collect::<Vec<_>>(), [".", ".."]);
}

// ---- Minimal reproductions (2026-11-28): each the smallest program and edits that show one fault. ----

/// The import-cycle program in 0727's form: the cross part reads the files' exports alone (`dep_from`, `mod_doc`),
/// never a base relation; the finding is made in its import's own file, reading a relation of module names.
const REPRO_CYCLE: &str = r#".policy "repro-cycle" revision 1
.language python
.mode steer
.scope include "**/*.py"
.decl impmod(i: node, m: symbol)
impmod(i, m) :- kind(i, "import_from_statement"), field(i, "module_name", n), text(n, m).
.decl dep_from(a: doc, m: symbol)
dep_from(a, m) :- impmod(i, m), docof(i, a).
.decl mod_doc(d: doc, m: symbol)
mod_doc(d, m) :- doc(d, _, m).
.decl dep(a: number, b: number) cross_file
dep(a, b) :- dep_from(a, m), mod_doc(b, m).
.decl reach(a: number, b: number) no_reach cross_file
reach(a, b) :- dep(a, b).
reach(a, c) :- reach(a, b), dep(b, c).
.decl closes(ma: symbol, m: symbol) staged
closes(ma, m) :- dep_from(a, m), mod_doc(a, ma), mod_doc(b, m), reach(b, a).
.violation CYC(at: node) code "CYC" "This import closes a cycle of imports."
CYC(i) :- impmod(i, m), docof(i, a), mod_doc(a, ma), closes(ma, m).
"#;

/// `program` over `files`, then each edit in turn, every run on one kept store; each run's findings beside a run's
/// over an empty store, and its report.
fn repro_runs(name: &str, program: &str, files: &[(&str, &str)], edits: &[(&str, &str)]) -> Vec<(super::Report, Vec<Vec<String>>, Vec<Vec<String>>)> {
    let base = crate::code_rule_dsl::fixtures::temp().with_extension(name);
    let _ = std::fs::remove_dir_all(&base);
    let (src, out) = (base.join("src"), base.join("out"));
    std::fs::create_dir_all(&src).unwrap();
    for (path, text) in files {
        std::fs::write(src.join(path), text).unwrap();
    }
    let rule = base.join("rule.rerail");
    std::fs::write(&rule, program).unwrap();
    let program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    let fresh = std::cell::Cell::new(0);
    let run = |store: std::path::PathBuf| {
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(store));
        let report = super::run(&program, &src, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
        let mut rows: Vec<Vec<String>> = crate::code_rule_dsl::logic::plan::output::shown(&out, "violation").unwrap_or_default();
        rows.sort();
        (report, rows)
    };
    let mut runs = Vec::new();
    for edit in std::iter::once(None).chain(edits.iter().map(Some)) {
        if let Some((path, text)) = edit {
            std::fs::write(src.join(path), text).unwrap();
        }
        let (report, kept) = run(base.join("kept.sqlite"));
        fresh.set(fresh.get() + 1);
        let (_, want) = run(base.join(format!("fresh{}.sqlite", fresh.get())));
        runs.push((report, kept, want));
    }
    let _ = std::fs::remove_dir_all(&base);
    runs
}

/// The files of the module named in each row (`[policy, code, code, path, line, col]`), for a short message.
fn paths_of(rows: &[Vec<String>]) -> Vec<&str> {
    rows.iter().map(|r| r[3].as_str()).collect()
}

/// Repro 1 (the documents' table under a moving tag): an edit undone. `b.py` drops its import and takes it back; the
/// last state is the first, and the kept run's findings must be a fresh run's. Keyed by a tag of the phases' settings
/// rows, the table the last run read was the first run's, against kept inputs written by the edit between: every
/// document was taken as unchanged, and `b.py`'s import, back again, was never read.
#[test]
fn repro_an_edit_undone_gives_a_fresh_runs_findings() {
    let runs = repro_runs("repro-undone", REPRO_CYCLE, &[("a.py", "from b import x\n"), ("b.py", "from a import y\n")], &[("b.py", "y = 2\n"), ("b.py", "from a import y\n")]);
    for (i, (_, kept, want)) in runs.iter().enumerate() {
        assert_eq!(kept, want, "state {i}: kept {:?}, fresh {:?}", paths_of(kept), paths_of(want));
    }
    assert_eq!(paths_of(&runs[2].1), ["a.py", "b.py"]);
}

/// Repro 2 (a cycle closed by an edit): `a -> b -> c -> d`, and `d.py`'s edit imports `a`. Every import then closes a
/// cycle of four. The kept run found the two imports whose `reach` back to their importer held before the edit's
/// rows were joined (`a.py`, `b.py`), not `c.py`'s and `d.py`'s.
#[test]
fn repro_an_edit_closing_a_cycle_finds_every_import_on_it() {
    let files = [("a.py", "from b import x\n"), ("b.py", "from c import y\n"), ("c.py", "from d import z\n"), ("d.py", "x = 1\n")];
    let runs = repro_runs("repro-closed", REPRO_CYCLE, &files, &[("d.py", "from a import w\n")]);
    let (_, kept, want) = &runs[1];
    assert_eq!(paths_of(want), ["a.py", "b.py", "c.py", "d.py"], "a fresh run finds the cycle's four imports");
    assert_eq!(kept, want, "kept {:?}, fresh {:?}", paths_of(kept), paths_of(want));
}

/// Repro 2, without recursion: `a -> b`, and `b.py`'s edit imports `a`. `closes("b", "a")` joins the edit's own
/// `dep_from` row with a `dep` row the edit did not change; `closes("a", "b")` the edit's `dep` row with an old
/// `dep_from` row. Both imports close the cycle.
#[test]
fn repro_an_edit_closing_a_two_file_cycle_finds_both_imports() {
    const PROGRAM: &str = r#".policy "repro-pair" revision 1
.language python
.mode steer
.scope include "**/*.py"
.decl impmod(i: node, m: symbol)
impmod(i, m) :- kind(i, "import_from_statement"), field(i, "module_name", n), text(n, m).
.decl dep_from(a: doc, m: symbol)
dep_from(a, m) :- impmod(i, m), docof(i, a).
.decl mod_doc(d: doc, m: symbol)
mod_doc(d, m) :- doc(d, _, m).
.decl dep(a: number, b: number) cross_file
dep(a, b) :- dep_from(a, m), mod_doc(b, m).
.decl closes(ma: symbol, m: symbol) staged
closes(ma, m) :- dep_from(a, m), mod_doc(a, ma), mod_doc(b, m), dep(b, a).
.violation CYC(at: node) code "CYC" "This import closes a cycle of imports."
CYC(i) :- impmod(i, m), docof(i, a), mod_doc(a, ma), closes(ma, m).
"#;
    let runs = repro_runs("repro-pair", PROGRAM, &[("a.py", "from b import x\n"), ("b.py", "y = 1\n")], &[("b.py", "from a import y\n")]);
    let (_, kept, want) = &runs[1];
    assert_eq!(paths_of(want), ["a.py", "b.py"], "a fresh run finds both imports");
    assert_eq!(kept, want, "kept {:?}, fresh {:?}", paths_of(kept), paths_of(want));
}

/// Repro 3 (an aggregate over a cross-file relation, derived again): a module's importers counted, one importer
/// added. The count's stratum is maintained by its changed group (decision 0077 §3), not derived again ("a read
/// changed without a version"), and its findings are a fresh run's.
#[test]
fn repro_a_cross_file_count_is_maintained_by_its_group() {
    const PROGRAM: &str = r#".policy "repro-count" revision 1
.language python
.mode steer
.scope include "**/*.py"
.decl impmod(i: node, m: symbol)
impmod(i, m) :- kind(i, "import_from_statement"), field(i, "module_name", n), text(n, m).
.decl dep_from(a: doc, m: symbol)
dep_from(a, m) :- impmod(i, m), docof(i, a).
.decl fan(m: symbol, n: number) cross_file
fan(m, n) :- dep_from(_, m), n = count : { dep_from(_, m) }.
.decl hub(m: symbol) staged
hub(m) :- fan(m, n), n >= 2.
.violation HUB(at: node) code "HUB" "An import of a module two or more files import."
HUB(i) :- impmod(i, m), hub(m).
"#;
    let files = [("a.py", "from c import x\n"), ("b.py", "y = 1\n"), ("c.py", "z = 1\n")];
    let runs = repro_runs("repro-count", PROGRAM, &files, &[("b.py", "from c import y\n")]);
    let (report, kept, want) = &runs[1];
    assert_eq!(paths_of(want), ["a.py", "b.py"]);
    assert_eq!(kept, want);
    let again: Vec<_> = with_stages(report).flat_map(|r| r.cross_again.iter().map(|(k, n)| (*k, *n))).collect();
    assert!(again.is_empty(), "no stratum is derived again: {again:?}");
    assert!(with_stages(report).map(|r| r.cross_maintained.0).sum::<usize>() > 0, "the count is maintained");
}

/// Repro 4 (a context's first run): a quoted annotation's root (`x: "Foo"`) is parsed as Python (`.context`), and
/// its identifiers resolve against the names every file defines (`.from python defined`). `Foo` is a class of the
/// file: the first run, over an empty store, has its row.
#[test]
fn repro_a_contexts_first_run_has_its_rows() {
    let base = crate::code_rule_dsl::fixtures::temp().with_extension("repro-context");
    let _ = std::fs::remove_dir_all(&base);
    let (src, out) = (base.join("src"), base.join("out"));
    std::fs::create_dir_all(&src).unwrap();
    let rule = base.join("context.rerail");
    std::fs::write(
        &rule,
        r#".policy "repro-context" revision 1
.language python
.mode steer
.scope include "**/*.py"
#include "python/ast.rerail"
.decl defined(x: symbol)
defined(x) :- kind(c, "class_definition"), field(c, "name", n), text(n, x).
.decl quoted_root(r: node)
quoted_root(r) :- string_annotation(s), parsed(s, "annotation", r).
.decl resolved(x: symbol)
resolved(x) :- kind(i, "identifier"), text(i, x), defined(x).
.decl quoted_resolved(x: symbol)
quoted_resolved(x) :- res(x).
.output quoted_resolved
.context quoted of python roots quoted_root exports resolved
.from python defined for quoted
.from quoted resolved as res
"#,
    )
    .unwrap();
    std::fs::write(src.join("a.py"), "class Foo: ...\nx: \"Foo\" = 1\n").unwrap();
    let program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(base.join("store.sqlite")));
    super::run(&program, &src, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    let rows = crate::code_rule_dsl::logic::plan::output::shown(&out, "quoted_resolved").unwrap_or_default();
    let _ = std::fs::remove_dir_all(&base);
    assert_eq!(rows, [["Foo"]]);
}

/// The walk enters a directory link only where it leads within the root: one to a folder outside it (a home's
/// `.kube`) lists nothing, one to a folder inside it lists what that folder holds.
#[cfg(unix)]
#[test]
fn the_walk_enters_no_directory_link_out_of_the_root() {
    let base = tempfile::tempdir().unwrap();
    let (root, outside) = (base.path().join("checkout"), base.path().join("home"));
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::create_dir_all(outside.join(".kube")).unwrap();
    std::fs::write(root.join("src/a.yml"), "a: 1\n").unwrap();
    std::fs::write(outside.join(".kube/config.yml"), "token: x\n").unwrap();
    std::os::unix::fs::symlink(outside.join(".kube"), root.join("k")).unwrap();
    std::os::unix::fs::symlink("src", root.join("same")).unwrap();
    let found = super::corpus_files(&root).unwrap();
    let mut all: Vec<String> = found.by_label.into_values().flatten().chain(found.text).collect();
    all.sort();
    assert_eq!(all, ["same/a.yml", "src/a.yml"]);
}

/// Decision 0710: Python's module privacy (D1xx's `doc_public`, Ruff's `is_private_module`) walks the package's folders
/// over `file`, a setting, at the file's own path: no engine table. A segment starting with `_` and no dunder makes a
/// module private; a file outside every regular package (`__init__.py` or `__init__.pyi`) is named by its stem alone.
#[test]
fn a_python_modules_privacy_is_read_over_the_files_at_its_own_path() {
    crate::install_store_functions();
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("py-privacy");
    let _ = std::fs::remove_dir_all(&dir);
    for path in [
        "top.py",
        "_top.py",
        "__main__.py",
        "pkg/__init__.py",
        "pkg/_m.py",
        "pkg/m.py",
        "pkg/_impl/__init__.py",
        "pkg/_impl/m.py",
        "_loose/m.py",
        "stubs/__init__.pyi",
        "stubs/_s.pyi",
    ] {
        let to = dir.join("ws").join(path);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::write(to, "x = 1\n").unwrap();
    }
    let rule = dir.join("program.rerail");
    std::fs::write(
        &rule,
        ".language python\n#include \"python/docstrings.rerail\"\n.decl public_module(p: symbol)\npublic_module(p) :- kind(m, \"module\"), doc_public(m), docof(m, d), doc(d, p, _).\n.output public_module\n",
    )
    .unwrap();
    let program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    super::run(&program, &dir.join("ws"), None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    let outputs = super::super::output::Outputs::open(&dir.join("out")).unwrap();
    let mut rows: Vec<String> = outputs.get("public_module").map(|r| r.shown()).unwrap_or_default().into_iter().flatten().collect();
    rows.sort();
    assert_eq!(rows, ["__main__.py", "_loose/m.py", "pkg/__init__.py", "pkg/m.py", "stubs/__init__.pyi", "top.py"].map(str::to_owned));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0710: an input nothing gives rows is an error naming it, not an empty relation a rule reads nothing from.
/// An `extensible` relation nothing states is an extension with no members: stated empty, and the run goes on.
#[test]
fn an_input_nothing_produces_is_an_error_and_an_unstated_extension_is_empty() {
    crate::install_store_functions();
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("unproduced");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("ws")).unwrap();
    std::fs::write(dir.join("ws/a.py"), "x = 1\n").unwrap();
    let run = |text: &str, out: &str| {
        let rule = dir.join(format!("{out}.rerail"));
        std::fs::write(&rule, text).unwrap();
        let program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
        super::run(&program, &dir.join("ws"), None, &dir.join(out), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18)
    };
    let missing = run(
        ".language python\n.decl nobody_makes(path: symbol)\n.input nobody_makes\n.decl doc_path(d: doc, p: symbol)\ndoc_path(d, p) :- doc(d, p, _).\n.decl hit(p: symbol) cross_file\nhit(p) :- doc_path(_, p), nobody_makes(p).\n.output hit\n",
        "missing",
    );
    let err = missing.err().expect("an input nothing produces fails the run").to_string();
    assert!(err.contains("nobody_makes") && err.contains("nothing gives it rows"), "{err}");
    let extension = run(
        ".language python\n.decl members(path: symbol) extensible\n.decl hit(p: symbol)\nhit(p) :- doc(_, p, _), !members(p).\n.output hit\n",
        "extension",
    );
    extension.expect("an unstated extension is empty");
    let outputs = super::super::output::Outputs::open(&dir.join("extension")).unwrap();
    let rows: Vec<String> = outputs.get("hit").map(|r| r.shown()).unwrap_or_default().into_iter().flatten().collect();
    assert_eq!(rows, ["a.py"]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// `npm_ignored`, the repository input (`facts::repository`), as `package_manifest` reads a package: its `files` list
/// decides where it has one (package.json always published); else its `.npmignore`; and a file under no package.json
/// has no row. Read at each file's own path, it is a per-file setting (`by_path`, decision 0710).
#[test]
fn a_files_npm_leaves_out_are_npm_ignored() {
    crate::install_store_functions();
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("npm-ignored");
    let _ = std::fs::remove_dir_all(&dir);
    for (path, text) in [
        ("lib/package.json", r#"{"name": "lib", "files": ["dist"]}"#),
        ("lib/dist/a.js", "export const a = 1;\n"),
        ("lib/test/a.test.js", "export const t = 1;\n"),
        ("cli/package.json", r#"{"name": "cli"}"#),
        ("cli/.npmignore", "scripts/\n"),
        ("cli/index.js", "export const c = 1;\n"),
        ("cli/scripts/build.js", "export const b = 1;\n"),
        ("tools/x.js", "export const x = 1;\n"),
    ] {
        let to = dir.join("ws").join(path);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::write(to, text).unwrap();
    }
    let rule = dir.join("program.rerail");
    std::fs::write(&rule, ".language javascript\n.decl npm_ignored(path: symbol)\n.input npm_ignored\n.decl left_out(p: symbol)\nleft_out(p) :- doc(_, p, _), npm_ignored(p).\n.output left_out\n").unwrap();
    let program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    super::run(&program, &dir.join("ws"), None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    let outputs = super::super::output::Outputs::open(&dir.join("out")).unwrap();
    let mut rows: Vec<Vec<String>> = outputs.get("left_out").map(|r| r.shown()).unwrap_or_default();
    rows.sort();
    assert_eq!(rows, [vec!["cli/scripts/build.js".to_owned()], vec!["lib/test/a.test.js".to_owned()]]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0691: `spec_resolved` comes from the phase `node_resolve`, which resolves each file's specifiers natively
/// (`module_target`, main's `import_target`) and hands the files on by path. A relative file, an installed package (its
/// `main`, in node_modules, which the repository walk skips), a builtin and a dynamic import resolve; a missing file
/// does not, and is the one `spec_failed`. Adding the file resolves it on the next run.
#[test]
fn node_specifiers_resolve_through_the_phase() {
    crate::install_store_functions();
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("node-resolve");
    let _ = std::fs::remove_dir_all(&dir);
    let ws = dir.join("ws");
    for (path, text) in [
        ("package.json", r#"{"name": "app", "dependencies": {"lodash": "1"}}"#),
        ("src/a.js", "const b = require(\"./b\");\nconst n = require(\"./nope\");\nconst l = require(\"lodash\");\nconst fs = require(\"fs\");\nimport(\"./c.mjs\");\n"),
        ("src/b.js", "module.exports = 1;\n"),
        ("src/c.mjs", "export const c = 1;\n"),
        ("node_modules/lodash/package.json", r#"{"name": "lodash", "main": "main.js"}"#),
        ("node_modules/lodash/main.js", "module.exports = {};\n"),
    ] {
        let to = ws.join(path);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::write(to, text).unwrap();
    }
    let rule = dir.join("program.rerail");
    std::fs::write(&rule, r#".language javascript
#include "tsx/node-resolve.rerail"
.decl resolved(p: symbol, x: symbol, f: symbol)
resolved(p, x, f) :- spec_resolved(n, f), node_target(n, x, _), docof(n, d), doc(d, p, _).
.output resolved
.decl failed(p: symbol, x: symbol)
failed(p, x) :- spec_failed(n), node_target(n, x, _), docof(n, d), doc(d, p, _).
.output failed
"#).unwrap();
    let program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let run = |out: &str| {
        super::run(&program, &ws, None, &dir.join(out), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
        let outputs = super::super::output::Outputs::open(&dir.join(out)).unwrap();
        let rows = |name: &str| {
            let mut rows: Vec<Vec<String>> = outputs.get(name).map(|r| r.shown()).unwrap_or_default();
            rows.sort();
            rows
        };
        (rows("resolved"), rows("failed"))
    };
    let row = |cols: &[&str]| cols.iter().map(|c| (*c).to_owned()).collect::<Vec<_>>();
    let (resolved, failed) = run("out1");
    assert_eq!(
        resolved,
        [
            row(&["src/a.js", "./b", "src/b.js"]),
            row(&["src/a.js", "./c.mjs", "src/c.mjs"]),
            row(&["src/a.js", "fs", "fs"]),
            row(&["src/a.js", "lodash", "node_modules/lodash/main.js"]),
        ]
    );
    assert_eq!(failed, [row(&["src/a.js", "./nope"])]);
    std::fs::write(ws.join("src/nope.js"), "module.exports = 2;\n").unwrap();
    let (resolved, failed) = run("out2");
    assert!(resolved.contains(&row(&["src/a.js", "./nope", "src/nope.js"])), "{resolved:?}");
    assert!(failed.is_empty(), "{failed:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A tsconfig `paths` alias resolves against the effective `baseUrl`, inherited through `extends` from the folder of
/// the configuration that sets it (`tsconfig(dir, base)`, from the root): `web/tsconfig.json` extends
/// `base/tsconfig.base.json`, whose `"baseUrl": "src"` is `base/src`, so `@/model` is `base/src/model.ts`.
#[test]
fn a_paths_alias_resolves_against_an_inherited_base_url() {
    crate::install_store_functions();
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("tsconfig-base");
    let _ = std::fs::remove_dir_all(&dir);
    let ws = dir.join("ws");
    for (path, text) in [
        ("base/tsconfig.base.json", r#"{"compilerOptions": {"baseUrl": "src"}}"#),
        ("web/tsconfig.json", r#"{"extends": "../base/tsconfig.base.json", "compilerOptions": {"paths": {"@/*": ["*"]}}}"#),
        ("base/src/model.ts", "export const value = 1;\n"),
        ("web/main.ts", "import { value as imported } from \"@/model\";\nimported;\n"),
    ] {
        let to = ws.join(path);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::write(to, text).unwrap();
    }
    let rule = dir.join("program.rerail");
    std::fs::write(&rule, ".language typescript\n#include \"tsx/names.rerail\"\n.decl resolved(q: symbol)\nresolved(q) :- kind(n, \"identifier\"), text(n, \"imported\"), sym_of(n, q).\n.output resolved\n").unwrap();
    let program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    super::run(&program, &ws, None, &dir.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    let outputs = super::super::output::Outputs::open(&dir.join("out")).unwrap();
    let resolved: Vec<Vec<String>> = outputs.get("resolved").map(|r| r.shown()).unwrap_or_default();
    assert!(resolved.contains(&vec!["base/src/model#value".to_owned()]), "{resolved:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A per-file relation reading a setting that is one value for the run (`file`, decision 0710) is memoised under that
/// setting's rows: a file added or removed elsewhere changes what an unedited file finds (review B70). `under(d)`
/// holds of a file with a `__init__.py` beside it, as Python's module privacy reads it.
#[test]
fn a_file_added_beside_an_unedited_file_changes_what_it_finds() {
    use crate::code_rule_dsl::typing::file_local::Binding;
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("file-setting");
    let _ = std::fs::remove_dir_all(&dir);
    let src = dir.join("src");
    std::fs::create_dir_all(src.join("pkg")).unwrap();
    std::fs::write(src.join("pkg/m.py"), "def f():\n    return 1\n").unwrap();
    std::fs::write(src.join("other.py"), "def g():\n    return 2\n").unwrap();
    let out = dir.join("out");
    crate::code_rule_dsl::logic::plan::corpus::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let text = crate::code_rule_dsl::logic::rr::print_version(
        &crate::code_rule_dsl::logic::rr::parse_version(
            "#include \"core.rerail\"\n.decl under(p: symbol)\nunder(p) :- doc(_, p, _), contains(\"/\", p), d = @replace_all(p, \"/[^/]*$\", \"\"), file(cat(d, \"/__init__.py\")).\n.output under\n",
        )
        .unwrap(),
    )
    .unwrap();
    let run = || crate::code_rule_dsl::logic::plan::corpus::run_with_options(&[&text], &src, None, &out, "program", Binding::Cpu, 1 << 18, &Default::default(), &serde_json::Value::Null).unwrap();
    let under = || crate::code_rule_dsl::logic::plan::output::shown(&out, "under").unwrap();
    run();
    assert_eq!(under(), Vec::<Vec<String>>::new(), "no __init__.py: nothing");
    std::fs::write(src.join("pkg/__init__.py"), "").unwrap();
    run();
    assert!(under().contains(&vec!["pkg/m.py".to_owned()]), "pkg/m.py is unedited, and its folder now has a __init__.py: {:?}", under());
    std::fs::remove_file(src.join("pkg/__init__.py")).unwrap();
    run();
    assert_eq!(under(), Vec::<Vec<String>>::new(), "the __init__.py removed again: nothing");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Two package roots of one name (a monorepo's `s1/app/` and `s2/app/`, each with an `__init__.py`) make two files
/// one module, `app.m`: a call at one place in each is still its own file's, and runs its own file's definition
/// only (review F7). A file outside every package is named by its folders too (`tests/conftest.py` is
/// `tests.conftest`), so two stems alone do not collide.
#[test]
fn two_modules_of_one_name_keep_their_own_call_targets() {
    use crate::code_rule_dsl::typing::file_local::Binding;
    crate::install_store_functions();
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("same-stem");
    let _ = std::fs::remove_dir_all(&dir);
    let src = dir.join("src");
    std::fs::create_dir_all(src.join("tests")).unwrap();
    std::fs::write(src.join("conftest.py"), "def a():\n    pass\n\ndef go():\n    a()\n").unwrap();
    std::fs::write(src.join("tests/conftest.py"), "def b():\n    pass\n\ndef go():\n    b()\n").unwrap();
    for (root, def) in [("s1", "c"), ("s2", "e")] {
        std::fs::create_dir_all(src.join(root).join("app")).unwrap();
        std::fs::write(src.join(root).join("app/__init__.py"), "").unwrap();
        std::fs::write(src.join(root).join("app/m.py"), format!("def {def}():\n    pass\n\ndef go():\n    {def}()\n")).unwrap();
    }
    let out = dir.join("out");
    crate::code_rule_dsl::logic::plan::corpus::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let text = crate::code_rule_dsl::logic::rr::print_version(
        &crate::code_rule_dsl::logic::rr::parse_version(
            "#include \"core.rerail\"\n#include \"python/points-to.rerail\"\n.decl tgt(p: symbol, f: symbol)\ntgt(p, f) :- call_target(c, f), docof(c, d), doc(d, p, _).\n.output tgt\n",
        )
        .unwrap(),
    )
    .unwrap();
    crate::code_rule_dsl::logic::plan::corpus::run_with_options(&[&text], &src, None, &out, "program", Binding::Cpu, 1 << 18, &Default::default(), &serde_json::Value::Null).unwrap();
    let mut tgt = crate::code_rule_dsl::logic::plan::output::shown(&out, "tgt").unwrap();
    tgt.sort();
    let row = |p: &str, f: &str| vec![p.to_owned(), f.to_owned()];
    assert_eq!(tgt, vec![row("conftest.py", "conftest.a"), row("s1/app/m.py", "app.m.c"), row("s2/app/m.py", "app.m.e"), row("tests/conftest.py", "tests.conftest.b")]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A relation the negation split demands (decision 0048) whose demand would close a cycle through a reach index
/// (decision 0119) is computed in full: the reach stays native, each start's whole closure.
#[test]
fn a_demand_that_would_close_a_cycle_through_a_reach_index_leaves_the_closure_whole() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("demand-reach");
    let _ = std::fs::remove_dir_all(&dir);
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(
        src.join("a.py"),
        "x: \"print(1)\" = 1\ny: \"Tuple[print(2), print(3)]\" = 1\ndef f(a: \"print(5)\") -> \"print(7)\":\n    pass\nv: \"List[Literal['print(10)']]\" = []\n",
    )
    .unwrap();
    std::fs::write(src.join("b.py"), (0..3000).map(|i| format!("a{i} = {i}\n")).collect::<String>()).unwrap();
    let text = crate::code_rule_dsl::logic::rr::print_version(
        &crate::code_rule_dsl::logic::rr::parse_version(
            r#"#include "core.rerail"
.decl ann_tree(r: node)
ann_tree(r) :- string_annotation(s), parsed(s, "annotation", r).
.decl in_ann_tree(e: node) magic
in_ann_tree(e) :- ann_tree(e).
in_ann_tree(e) :- ann_tree(t), within(e, t).
.decl ann_host_up(e: node, h: node)
ann_host_up(e, h) :- in_ann_tree(e), host_node(e, h).
ann_host_up(e, h) :- ann_host_up(e, m), host_node(m, h).
.decl guest_file(e: node, h: node)
guest_file(e, h) :- ann_host_up(e, h), !host_node(h, _), docof(h, _).
.decl found(l: number)
found(l) :- in_ann_tree(c), kind(c, "call"), guest_file(c, h), node_line_number(h, l).
.output found
"#,
        )
        .unwrap(),
    )
    .unwrap();
    let run = |store: &str| {
        let out = dir.join(store).with_extension("out");
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join(store)));
        super::run(&text, &src, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
        crate::code_rule_dsl::logic::plan::output::shown(&out, "found").unwrap()
    };
    let native = run("native.sqlite");
    let rows = {
        let _switched = super::switches::set(&[("RERAIL_REACH_INDEX", "off")]);
        run("rows.sqlite")
    };
    let lines = |ls: &[&str]| ls.iter().map(|l| vec![(*l).to_owned()]).collect::<Vec<_>>();
    assert_eq!(native, rows, "native reach index vs rows");
    assert_eq!(native, lines(&["1", "2", "3", "5"]), "every call in a type string, by the reach's whole closure");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0786: a path a derived relation carries from its own document (`governed(d, f) :- doc(d, f, _), …`, as
/// `tsx/modules.rerail`'s `by_file` reads `package_for(f, dir)`) keys a setting read by it as the file's own. Read as
/// any file's, every file's `package_for` rows keyed the entry, and a file added anywhere (one more row) missed every
/// TypeScript file's entries: 0 of 1,595 from the memo, a check as long as the first run. A column one rule fills from
/// another path is no own path.
#[test]
fn a_path_carried_from_its_own_document_keys_its_settings_as_its_own() {
    use crate::code_rule_dsl::logic::plan::corpus::memo::{SettingsScope, settings_scopes};
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("settings-carried-path");
    std::fs::create_dir_all(&dir).unwrap();
    let rule = dir.join("program.rerail");
    std::fs::write(&rule, r#"
.decl governed(d: doc, f: symbol)
governed(d, f) :- doc(d, f, _), suffix(".ts", f).
.decl by_file(d: doc, t: symbol)
by_file(d, t) :- governed(d, f), package_for(f, dir), package_field(dir, "type", t).
by_file(d, "module") :- governed(d, f), !package_for(f, _).
.decl typed(n: node, t: symbol)
typed(n, t) :- kind(n, "program"), docof(n, d), by_file(d, t).
.output typed
.decl elsewhere(d: doc, f: symbol)
elsewhere(d, f) :- doc(d, f, _).
elsewhere(d, f) :- kind(n, "string"), text(n, f), docof(n, d).
.decl other(n: node, t: symbol)
other(n, t) :- kind(n, "program"), docof(n, d), elsewhere(d, f), package_for(f, dir), package_field(dir, "type", t).
.output other
"#).unwrap();
    let v = crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap();
    let placed = crate::code_rule_dsl::logic::plan::body::Placed::whole(v);
    let scopes = settings_scopes(&placed, &["typed", "other"].map(str::to_owned).into_iter().collect());
    assert_eq!(scopes.get("typed"), Some(&SettingsScope::OwnFile), "{scopes:?}");
    assert_eq!(scopes.get("other"), Some(&SettingsScope::All), "{scopes:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Decision 0789: a worktree added inside the checkout (`git worktree add .claude/worktrees/…`, as Claude Code adds a
/// subagent's) leaves the `file` rows a rule reads as they were, so a session's next run reads every file from the
/// memo, with the same findings.
#[test]
fn a_worktree_added_inside_the_checkout_leaves_a_sessions_memo_whole() {
    let base = crate::code_rule_dsl::fixtures::temp().with_extension("nested-worktree");
    let _ = std::fs::remove_dir_all(&base);
    let (src, out) = (base.join("src"), base.join("out"));
    std::fs::create_dir_all(&src).unwrap();
    let git = |args: &[&str]| assert!(std::process::Command::new("git").env("GIT_CONFIG_GLOBAL", "/dev/null").env("GIT_CONFIG_NOSYSTEM", "1").arg("-C").arg(&src).args(args).output().unwrap().status.success(), "git {args:?}");
    git(&["init", "-q"]);
    std::fs::write(src.join("marker.txt"), "").unwrap();
    for i in 0..3 {
        std::fs::write(src.join(format!("m{i}.py")), format!("shout({i})\n")).unwrap();
    }
    git(&["add", "."]);
    git(&["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "base"]);
    let rule = base.join("shout.rerail");
    std::fs::write(
        &rule,
        r#".policy "nested-worktree-shout" revision 1
.description "Calls of shout() in a checkout with a marker file."
.language python
.mode steer
.scope include "**/*.py"

.violation Shout(at: node) "shout() is called here"
Shout(c) :- kind(c, "call"), field(c, "function", f), text(f, "shout"), file("marker.txt").
"#,
    )
    .unwrap();
    let program = crate::code_rule_dsl::tools::flatten(&rule).unwrap();
    let run = || super::run(&program, &src, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    let findings = || crate::code_rule_dsl::logic::plan::output::shown(&out, "violation").unwrap();
    let session = super::session::start(&base.join("session")).unwrap();
    run();
    let expected = findings();
    assert_eq!(expected.len(), 3);
    assert_eq!(run().memo.0, 3, "an unchanged checkout is read from the memo");
    git(&["worktree", "add", "-q", ".claude/worktrees/agent-1"]);
    assert!(src.join(".claude/worktrees/agent-1/m0.py").is_file());
    assert_eq!((run().memo.0, findings()), (3, expected), "the worktree's files are its own checkout's");
    drop(session);
    let _ = std::fs::remove_dir_all(&base);
}
