//! Decision 0494's requirements over whole runs, one test each (R1–R3 are `facts::vtab::syntax`'s, over batches):
//! a batch makes a document when first read. A requirement is not dropped or weakened here without the user.
//!
//! The corpus batch was made for the cross part's reads of base relations, which 0727 §2 and 0729 forbid. The user
//! (2026-11-28): rewrite each test to a program that keeps 0729's rules, and "nothing should still read them... if you
//! find anything, I want to know about it". So each program here crosses files only through relations that name their
//! documents, and each test checks that no base relation is read in the cross part, beside its own requirement.

use crate::code_rule_dsl::typing::file_local::Binding;
use std::collections::BTreeSet;
use std::path::PathBuf;

/// Cross-file: `later` joins two files' identifiers on their text, by their modules (decision 0727: the cross part reads
/// relations of names, never a base relation or a node). `shared` reads it in a file, staged, for the file's own
/// identifiers; `spelled` reads each one's `text` and `named` tests it, each in its file.
const PROGRAM: &str = r#"
.decl ident(a: node, t: symbol)
ident(a, t) :- kind(a, "identifier"), text(a, t).
.decl ident_in(p: symbol, t: symbol)
ident_in(p, t) :- ident(a, t), docof(a, d), doc(d, _, p).
.decl later_pair(p: symbol, q: symbol, t: symbol) cross_file
later_pair(p, q, t) :- ident_in(p, t), ident_in(q, t), p < q.
.decl later(p: symbol, t: symbol)
later(p, t) :- later_pair(p, _, t).
.decl shared(a: node)
shared(a) :- ident(a, t), docof(a, d), doc(d, _, p), later(p, t).
.decl spelled(t: symbol)
spelled(t) :- shared(a), text(a, t).
.decl named(t: symbol)
named(t) :- spelled(t), contains("o", t).
.output ident, shared, spelled, named
"#;

const FILES: &[(&str, &str)] = &[
    ("a.py", "def foo(x):\n    return x\n\ndef bar():\n    pass\n"),
    ("b.py", "from a import foo\n\ndef go(y):\n    return foo(y)\n"),
    ("c.py", "from b import go\n\ndef h():\n    pass\n"),
];

/// The cross part's reads of base relations a run's profile records (decision 0458's versions and statistics, and
/// the corpus batch's row space, 0494): under 0727 and 0729, none.
fn base_reads(made: &std::collections::BTreeMap<(String, String), u64>) -> BTreeSet<String> {
    made.keys()
        .filter(|(t, _)| t == "the base relations' versions (decision 0458)" || t == "the base relations' statistics (decision 0458)" || t == "the corpus batch's row space (decision 0494)")
        .map(|(t, x)| format!("{t}: {x}"))
        .collect()
}

struct Corpus {
    dir: PathBuf,
    marker: String,
    program: String,
    /// The output a run's rows are of (`run_over`).
    output: &'static str,
    runs: usize,
}

impl Corpus {
    fn new(name: &str) -> Corpus {
        let dir = crate::code_rule_dsl::fixtures::temp().with_extension(format!("made-batch-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let marker = format!("# {name} {:?}\n", std::time::SystemTime::now());
        let rule = dir.join("program.rerail");
        std::fs::write(&rule, PROGRAM).unwrap();
        let program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
        let c = Corpus { dir, marker, program, output: "named", runs: 0 };
        for (file, body) in FILES {
            c.write(file, body);
        }
        c
    }

    fn write(&self, file: &str, body: &str) {
        let path = self.dir.join("src").join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, format!("{}{body}", self.marker)).unwrap();
    }

    /// A run over the store `store`: its report and its output's rows (`output`).
    fn run_over(&mut self, store: &str) -> (super::Report, BTreeSet<Vec<String>>) {
        self.runs += 1;
        let out = self.dir.join(format!("out{}", self.runs));
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(self.dir.join(store)));
        let report = super::run(&self.program, &self.dir.join("src"), None, &out, "program", Binding::Cpu, 1 << 18).unwrap();
        (report, crate::code_rule_dsl::logic::plan::output::shown(&out, self.output).unwrap_or_default().into_iter().collect())
    }
}

impl Drop for Corpus {
    fn drop(&mut self) {
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = None);
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// R4: a text test is a test of a string. After an edit, its results are a cold run's over the edited tree; the test
/// is in a file's part (`named`), and the cross part reads no base relation, so no text test there is given a
/// version (decision 0729).
#[test]
fn r4_a_text_test_has_no_version_after_an_edit() {
    use crate::code_rule_dsl::logic::profile;
    let mut c = Corpus::new("r4");
    let (_, cold) = c.run_over("kept.sqlite");
    assert!(!cold.is_empty(), "the corpus exercises the test: {cold:?}");
    let edits: &[(&str, &str)] = &[
        ("a.py", "def foo(x, y):\n    return x\n\ndef bar():\n    pass\n\ndef solo():\n    pass\n"),
        ("b.py", "from a import foo\nfrom a import solo\nfrom a import bar\n\ndef go(y):\n    return foo(y)\n"),
        ("a.py", "def bar():\n    pass\n\ndef solo():\n    pass\n"),
    ];
    let mut read = BTreeSet::new();
    for (i, (file, body)) in edits.iter().enumerate() {
        c.write(file, body);
        // The run resets the profile as it starts; the test's scope keeps its records after (decision 0442).
        let _run = crate::code_rule_dsl::logic::run::scope(crate::code_rule_dsl::logic::native::width::Settings::from_env);
        profile::set(true);
        profile::take_decisions();
        let (_, rows) = c.run_over("kept.sqlite");
        let made = profile::take_decisions();
        profile::set(false);
        read.extend(base_reads(&made));
        if super::fresh_tier::compared(i, edits.len()) {
            let (_, fresh) = c.run_over(&format!("fresh{i}.sqlite"));
            assert_eq!(rows, fresh, "edit {i} ({file}): the outputs are a cold run's");
        }
    }
    assert!(read.is_empty(), "the cross part reads base relations (0727, 0729): {read:?}");
}

/// R5: a cold run and a one-file edit give a cold run's outputs, over R6's program (`SHAPES`), whose files' parts read
/// `field` and `within` whole. The corpus batch was made for the cross part's reads of base relations (its row
/// space, its kept counts and statistics): its cross part reads none (0727, 0729), so no run makes it.
#[test]
fn r5_the_documents_counts_are_kept_and_given_to_the_corpus_batch() {
    use crate::code_rule_dsl::logic::profile;
    let mut c = Corpus::new("r5");
    let rule = c.dir.join("shapes.rerail");
    std::fs::write(&rule, SHAPES).unwrap();
    c.program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    c.output = "twins";
    c.write("c.py", "def foo(z):\n    return z\n\ndef h():\n    pass\n");
    let row_space = |c: &mut Corpus, store: &str| {
        // The run resets the profile as it starts; the test's scope keeps its records after (decision 0442).
        let _run = crate::code_rule_dsl::logic::run::scope(crate::code_rule_dsl::logic::native::width::Settings::from_env);
        profile::set(true);
        profile::take_decisions();
        let (_, rows) = c.run_over(store);
        let made = profile::take_decisions();
        profile::set(false);
        (rows, base_reads(&made))
    };
    let (cold_rows, cold) = row_space(&mut c, "kept.sqlite");
    assert!(!cold_rows.is_empty(), "the corpus exercises the joins");
    assert!(cold.is_empty(), "a cold run's cross part reads base relations (0727, 0729): {cold:?}");
    c.write("b.py", "from a import foo\nfrom a import bar\n\ndef go(y):\n    return foo(y)\n");
    let (rows, edit) = row_space(&mut c, "kept.sqlite");
    assert!(edit.is_empty(), "an edit's cross part reads base relations (0727, 0729): {edit:?}");
    let (fresh, _) = row_space(&mut c, "fresh.sqlite");
    assert_eq!(rows, fresh, "the edit's outputs are a cold run's");
}

/// R6's program: cross-file pairs of two files' functions of one name, by their modules (`pair`, decision 0727), and
/// of each pair the views (`child`, `field`) and the containment axis (`within`) of its functions' nodes, each read
/// in the function's own file: the first's children (`twins`), the second's body's nodes (`bodies`).
const SHAPES: &str = r#"
.decl named_in(f: node, t: symbol)
named_in(f, t) :- kind(f, "function_definition"), field(f, "name", c), text(c, t).
.decl name_in(p: symbol, t: symbol)
name_in(p, t) :- named_in(f, t), docof(f, d), doc(d, _, p).
.decl pair(p: symbol, q: symbol, t: symbol) cross_file
pair(p, q, t) :- name_in(p, t), name_in(q, t), p < q.
.decl first(p: symbol, t: symbol)
first(p, t) :- pair(p, _, t).
.decl second(q: symbol, t: symbol)
second(q, t) :- pair(_, q, t).
.decl twins(t: symbol, b: node)
twins(t, b) :- named_in(f, t), docof(f, d), doc(d, _, p), first(p, t), child(f, b, _).
.decl bodies(t: symbol, x: node)
bodies(t, x) :- named_in(g, t), docof(g, e), doc(e, _, q), second(q, t), field(g, "body", y), within(x, y).
.output twins, bodies
"#;

/// R6: after an edit, the outputs are a cold run's, and the cross part reads no base relation (0727, 0729): none is
/// read through, and none has statistics.
#[test]
fn r6_an_edit_reads_no_base_relation_through() {
    use crate::code_rule_dsl::logic::profile;
    let mut c = Corpus::new("r6-through");
    let rule = c.dir.join("shapes.rerail");
    std::fs::write(&rule, SHAPES).unwrap();
    c.program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    c.write("c.py", "def foo(z):\n    return z\n\ndef h():\n    pass\n");
    let shown = |c: &mut Corpus, store: &str| {
        c.runs += 1;
        let out = c.dir.join(format!("out{}", c.runs));
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(c.dir.join(store)));
        super::run(&c.program, &c.dir.join("src"), None, &out, "program", Binding::Cpu, 1 << 18).unwrap();
        crate::code_rule_dsl::logic::plan::output::shown(&out, "twins").unwrap_or_default().into_iter().collect::<BTreeSet<Vec<String>>>()
    };
    let cold = shown(&mut c, "kept.sqlite");
    assert!(!cold.is_empty(), "the corpus exercises the joins");
    c.write("a.py", "def foo(x, y):\n    w = x\n    return w\n\ndef bar():\n    pass\n");
    // The run resets the profile as it starts; the test's scope keeps its records after (decision 0442).
    let _run = crate::code_rule_dsl::logic::run::scope(crate::code_rule_dsl::logic::native::width::Settings::from_env);
    profile::set(true);
    profile::take_decisions();
    let rows = shown(&mut c, "kept.sqlite");
    let made = profile::take_decisions();
    profile::set(false);
    let read = base_reads(&made);
    assert!(read.is_empty(), "the cross part reads base relations (0727, 0729): {read:?}");
    assert_eq!(rows, shown(&mut c, "fresh.sqlite"), "the edit's outputs are a cold run's");
}

/// R6: after each of two edits, the outputs are a cold run's, and the cross part reads no base relation (0727, 0729):
/// none is read through and no statistic is counted.
#[test]
fn r6_an_edit_counts_no_kept_statistic_again() {
    use crate::code_rule_dsl::logic::profile;
    let mut c = Corpus::new("r6");
    c.run_over("kept.sqlite");
    let edits: &[(&str, &str)] = &[
        ("b.py", "from a import foo\nfrom a import bar\n\ndef go(y):\n    return foo(y)\n"),
        ("a.py", "def foo(x, y):\n    return x\n\ndef bar():\n    pass\n\ndef solo():\n    pass\n"),
    ];
    for (i, (file, body)) in edits.iter().enumerate() {
        c.write(file, body);
        // The run resets the profile as it starts; the test's scope keeps its records after (decision 0442).
        let _run = crate::code_rule_dsl::logic::run::scope(crate::code_rule_dsl::logic::native::width::Settings::from_env);
        profile::set(true);
        profile::take_decisions();
        let (_, rows) = c.run_over("kept.sqlite");
        let made = profile::take_decisions();
        profile::set(false);
        let read = base_reads(&made);
        assert!(read.is_empty(), "edit {i}: the cross part reads base relations (0727, 0729): {read:?}");
        if super::fresh_tier::compared(i, edits.len()) {
            let (_, fresh) = c.run_over(&format!("fresh{i}.sqlite"));
            assert_eq!(rows, fresh, "edit {i} ({file}): the outputs are a cold run's");
        }
    }
}

/// R7: a run after an edit with nothing changed since is a warm run: it builds, parses and makes no document (Q332:
/// ep2's run after its two file edits cost 32 G instructions against a warm run's 15). Over R6's program (`SHAPES`),
/// whose files' parts read `within` whole; its cross part reads no base relation (0727, 0729).
#[test]
fn r7_a_run_after_an_edit_makes_no_document() {
    use crate::code_rule_dsl::logic::profile;
    let mut c = Corpus::new("r7");
    let rule = c.dir.join("shapes.rerail");
    std::fs::write(&rule, SHAPES).unwrap();
    c.program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    c.output = "twins";
    c.write("c.py", "def foo(z):\n    return z\n\ndef h():\n    pass\n");
    let (_, cold) = c.run_over("kept.sqlite");
    assert!(!cold.is_empty(), "the corpus exercises the joins");
    c.write("a.py", "def foo(x, y):\n    w = x\n    return w\n\ndef bar():\n    pass\n");
    c.run_over("kept.sqlite");
    // The run resets the profile as it starts; the test's scope keeps its records after (decision 0442).
    let (report, rows, read, whole, route) = {
        let _run = crate::code_rule_dsl::logic::run::scope(crate::code_rule_dsl::logic::native::width::Settings::from_env);
        profile::set(true);
        profile::take_decisions();
        let (report, rows) = c.run_over("kept.sqlite");
        let made = profile::take_decisions();
        profile::set(false);
        let whole: BTreeSet<String> = made.keys().filter(|(t, _)| t.contains("row space") || t.contains("every document") || t == "documents" || t.contains("statistics") || t.contains("semi-join") || t.contains("measured")).map(|(t, x)| format!("{t}: {}", x.chars().take(160).collect::<String>())).collect();
        let of = |title: &str| -> BTreeSet<String> { made.keys().filter(|(t, _)| t == title).map(|(_, x)| x.clone()).collect() };
        (report, rows, base_reads(&made), whole, of("the kept inputs (decision 0117 steps 1, 2)"))
    };
    let docs = report.corpus_docs;
    assert!(read.is_empty(), "the cross part reads base relations (0727, 0729): {read:?}");
    assert_eq!((docs.from_tape, docs.parsed), (0, 0), "Q332: no document is built after an edit with nothing changed since: {docs:?}; the reads that made them: {whole:#?}; the kept inputs: {route:?}");
    assert_eq!(docs.made, 0, "Q332: no document's rows are made after an edit with nothing changed since: {docs:?}; the kept inputs: {route:?}");
    let (_, fresh) = c.run_over("fresh.sqlite");
    assert_eq!(rows, fresh, "the outputs are a cold run's");
}

/// An edit that takes a file's row away makes that file's document alone: no join reads `docof` of another file's
/// nodes, so no probe of it makes another document (ep2's insert: a removal join over `future_annotations`'s gone
/// row, in the cross part, made 121 documents, 0.74 s). Here `called` is an identifier naming a function any file
/// defines, read in its file through the staged names (`defined_name`, decision 0729: a node is no cross-file row),
/// and an edit takes a.py's `__future__` import away: its `lead` row goes, a.py's `late` rows with it, and b.py's and
/// c.py's documents are not made (`Report::corpus_docs`). The edit's rows are a cold run's.
#[test]
fn a_removal_join_computes_docof_from_the_node() {
    const LATE: &str = r#"
.decl lead(d: number)
lead(d) :- kind(i, "future_import_statement"), docof(i, d).
.decl defined(f: node, t: symbol)
defined(f, t) :- kind(f, "function_definition"), field(f, "name", x), text(x, t).
.decl defined_name(t: symbol)
defined_name(t) :- defined(_, t).
.decl called(n: node)
called(n) :- kind(c, "call"), field(c, "function", n), text(n, t), defined_name(t).
.decl late(n: node)
late(n) :- called(n), docof(n, d), lead(d).
.output called, late
"#;
    let mut c = Corpus::new("docof-removal");
    let rule = c.dir.join("late.rerail");
    std::fs::write(&rule, LATE).unwrap();
    c.program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    c.output = "late";
    // Many nodes in each file and few calls, as ep2's.
    let pad: String = (0..150).map(|i| format!("v{i} = [{i}, {i} + 1, ({i}, {i})]\n")).collect();
    c.write("a.py", &format!("from __future__ import annotations\nfrom b import g\n{pad}\ndef f(x):\n    return g(x)\n"));
    c.write("b.py", &format!("from __future__ import annotations\n{pad}\ndef g(y):\n    return y\n"));
    c.write("c.py", &format!("from __future__ import annotations\nfrom b import g\n{pad}\ndef h(z):\n    return g(g(z))\n"));
    let (_, cold) = c.run_over("kept.sqlite");
    let in_a = |rows: &BTreeSet<Vec<String>>| rows.iter().filter(|r| r.iter().any(|x| x.contains("a.py"))).count();
    assert!(in_a(&cold) > 0 && cold.len() > in_a(&cold), "calls in a.py and c.py: {cold:?}");
    c.write("a.py", &format!("from b import g\n{pad}\ndef f(x):\n    return g(x)\n"));
    // The run resets the profile as it starts; the test's scope keeps its records after (decision 0442).
    let (report, rows, probed) = {
        use crate::code_rule_dsl::logic::profile;
        let _run = crate::code_rule_dsl::logic::run::scope(crate::code_rule_dsl::logic::native::width::Settings::from_env);
        profile::set(true);
        profile::take_decisions();
        let (report, rows) = c.run_over("kept.sqlite");
        let made = profile::take_decisions();
        profile::set(false);
        (report, rows, made.into_keys().collect::<BTreeSet<(String, String)>>())
    };
    assert_eq!((in_a(&rows), rows.len()), (0, cold.len() - in_a(&cold)), "a.py's calls are no longer late: {rows:?}");
    // Each of the edit's batches (the main run's and its phases') makes a.py's document alone.
    let docs: Vec<super::CorpusDocs> = std::iter::once(report.corpus_docs).chain(report.phase_runs.iter().map(|p| p.report.corpus_docs)).collect();
    assert!(docs.iter().all(|d| d.made <= 1 && d.from_tape + d.parsed == 0), "the edit makes only the changed file's document: {docs:?}");
    let read = base_reads(&probed.iter().map(|k| (k.clone(), 0u64)).collect());
    assert!(read.is_empty(), "the cross part reads base relations (0727, 0729): {read:?}");
    assert!(!probed.contains(&("a batch's documents made by a probe (decision 0494)".to_owned(), "docof column 0".to_owned())), "no probe of `docof` by its node makes a document: {probed:?}");
    let (_, fresh) = c.run_over("fresh.sqlite");
    assert_eq!(rows, fresh, "the outputs are a cold run's");
}

/// A text test of a string an input binds is probed by it, not scanned: a scan tests every string of the batch, and
/// so makes every document's every relation (ab202: `exists_25`'s `strtest_29($p), doc($d, $p, _)` led with the
/// test, priced at its 81 rows, and made the chunk's 260 documents whole for 71 paths). Its source says what a scan
/// reads a row it gives (`Source::scan_cost`), and the planner leads with `doc`.
#[test]
fn a_text_test_bound_by_an_input_is_probed_not_scanned() {
    use crate::code_rule_dsl::logic::profile;
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("made-batch-text-probed");
    let _ = std::fs::remove_dir_all(&dir);
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    // More documents than the measure's sample (`SAMPLE_DOCS`), each with strings of its own.
    let names: Vec<String> = (0..48).map(|k| format!("{}{k}.py", if k % 3 == 0 { "alpha" } else { "beta" })).collect();
    for (k, name) in names.iter().enumerate() {
        std::fs::write(src.join(name), format!("def f{k}(x):\n    return \"s{k}\" + x.y{k}\n")).unwrap();
    }
    let rule = dir.join("program.rerail");
    std::fs::write(&rule, ".decl has_l(d: number)\nhas_l(d) :- doc(d, p, _), contains(\"l\", p).\n.output has_l\n").unwrap();
    let program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
    let _run = crate::code_rule_dsl::logic::run::scope(crate::code_rule_dsl::logic::native::width::Settings::from_env);
    profile::set(true);
    profile::take_decisions();
    let out = dir.join("out");
    let run = super::run(&program, &src, None, &out, "program", Binding::Cpu, 1 << 18);
    let made = profile::take_decisions();
    profile::set(false);
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = None);
    run.unwrap();
    let rows = crate::code_rule_dsl::logic::plan::output::shown(&out, "has_l").unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(rows.len(), names.iter().filter(|n| n.contains('l')).count(), "the documents whose path holds an l: {rows:?}");
    let whole: Vec<&String> = made.keys().filter(|(t, x)| t.starts_with("a batch's every document made by a whole read") && x.starts_with("the batch's vocabulary")).map(|(_, x)| x).collect();
    assert!(whole.is_empty(), "the text test was scanned, the batch made whole: {whole:?}");
}

/// A batch's failure (decision 0494: a document whose views' counts differ from those it was given, which its
/// readers took for its rows' length) fails the chunk that read it. SQL's reads asked a source's failure at each
/// scan; the native engine's never did, and a run went on with a length that changed under its readers.
#[test]
fn a_batchs_failure_fails_a_native_chunk() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("made-batch-failure");
    let _ = std::fs::remove_dir_all(&dir);
    let src = dir.join("src");
    std::fs::create_dir_all(&src).unwrap();
    for k in 0..4 {
        std::fs::write(src.join(format!("m{k}.py")), format!("def f{k}(x):\n    return x + {k}\n")).unwrap();
    }
    let rule = dir.join("program.rerail");
    std::fs::write(&rule, ".decl named(n: node, s: symbol)\nnamed(n, s) :- name(n, s).\n.output named\n").unwrap();
    let program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_file_version(&rule).unwrap()).unwrap();
    let run = |fail: bool| {
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join(if fail { "failed.sqlite" } else { "store.sqlite" })));
        // SAFETY: nextest runs each test in a process of its own; no other thread reads the environment meanwhile.
        unsafe {
            if fail { std::env::set_var("RERAIL_TEST_FAIL_DOC", "m2.py") } else { std::env::remove_var("RERAIL_TEST_FAIL_DOC") }
        }
        let _run = crate::code_rule_dsl::logic::run::scope(crate::code_rule_dsl::logic::native::width::Settings::from_env);
        let out = dir.join(if fail { "out-failed" } else { "out" });
        let got = super::run(&program, &src, None, &out, "program", Binding::Cpu, 1 << 18).map(|_| crate::code_rule_dsl::logic::plan::output::shown(&out, "named").unwrap_or_default().len());
        super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = None);
        got
    };
    let clean = run(false);
    let failed = run(true);
    unsafe { std::env::remove_var("RERAIL_TEST_FAIL_DOC") };
    let _ = std::fs::remove_dir_all(&dir);
    assert!(clean.as_ref().is_ok_and(|&n| n > 0), "{clean:?}");
    let why = failed.expect_err("the run read a failed batch").to_string();
    assert!(why.contains("m2.py") && why.contains("0494"), "{why}");
}
