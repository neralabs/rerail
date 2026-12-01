    use crate::code_rule_dsl::typing::file_local::Binding;

    /// Phase 1 (`sources.rerail`, decision 0104): a run's documents are those phase 1 loads, one per source file's key.
    /// After an edit, only the edited file is built again, in either phase: the others are their memos' entries.
    #[test]
    fn a_runs_documents_come_from_phase_1_and_an_edit_builds_only_its_file() {
        let dir = crate::code_rule_dsl::fixtures::temp().with_extension("sources");
        let _ = std::fs::remove_dir_all(&dir);
        let src = dir.join("src");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("a.py"), "def f():\n    return 1\n").unwrap();
        std::fs::write(src.join("b.py"), "def g():\n    return 2\n").unwrap();
        let out = dir.join("out");
        crate::code_rule_dsl::logic::plan::corpus::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
        let text = crate::code_rule_dsl::logic::rr::print(
            &crate::code_rule_dsl::logic::rr::parse("#include \"core.rerail\"\n.decl defs(s: symbol)\ndefs(x) :- kind(n, \"function_definition\"), field(n, \"name\", i), text(i, x).\n.output defs\n").unwrap(),
        )
        .unwrap();
        let run = || crate::code_rule_dsl::logic::plan::corpus::run_with_options(&[&text], &src, None, &out, "program", Binding::Cpu, 1 << 18, &Default::default(), &serde_json::Value::Null).unwrap();
        let defs = || crate::code_rule_dsl::logic::plan::output::shown(&out, "defs").unwrap();
        let first = run();
        let sources = first.phase_runs.iter().find(|r| r.name == "sources").expect("phase 1 ran");
        assert_eq!(sources.exports, vec![("document".to_owned(), 2), ("library".to_owned(), 0)], "each source file is a document of phase 1's, and no library is set");
        assert_eq!(defs(), [["f"], ["g"]]);
        std::fs::write(src.join("a.py"), "def h():\n    return 1\n").unwrap();
        let second = run();
        assert_eq!(defs(), [["g"], ["h"]], "the findings follow the edit");
        let sources = second.phase_runs.iter().find(|r| r.name == "sources").expect("phase 1 ran");
        assert_eq!(sources.report.memo.0, 1, "phase 1 builds only the edited file");
        assert_eq!(second.memo.0, 1, "so does the run");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Phase 1 resolves the imports to their fixed point: a library an import reaches is loaded, and its own imports in
    /// turn. A program that reads `sources__library` takes those documents as its own loaded documents, and loads
    /// nothing. An edit of a library file is followed; the tree's file is not built again.
    #[test]
    fn phase_1_loads_the_libraries_the_imports_reach_and_a_reader_takes_them() {
        let dir = crate::code_rule_dsl::fixtures::temp().with_extension("sources-libraries");
        let _ = std::fs::remove_dir_all(&dir);
        let (src, lib) = (dir.join("src"), dir.join("ts/stdlib"));
        std::fs::create_dir_all(&src).unwrap();
        std::fs::create_dir_all(&lib).unwrap();
        std::fs::write(src.join("rerail.env"), "python.typeshed = ../ts\n").unwrap();
        std::fs::write(src.join("m.py"), "import a\n\ndef own():\n    return 1\n").unwrap();
        std::fs::write(lib.join("VERSIONS"), "builtins: 3.0-\na: 3.0-\nb: 3.0-\nc: 3.0-\n").unwrap();
        std::fs::write(lib.join("builtins.pyi"), "class object: ...\n").unwrap();
        std::fs::write(lib.join("a.pyi"), "import b\ndef fa() -> None: ...\n").unwrap();
        std::fs::write(lib.join("b.pyi"), "def fb() -> None: ...\n").unwrap();
        std::fs::write(lib.join("c.pyi"), "def fc() -> None: ...\n").unwrap();
        let out = dir.join("out");
        crate::code_rule_dsl::logic::plan::corpus::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
        let reader = "#include \"core.rerail\"\n.decl sources__library(p: symbol, m: symbol, g: symbol, c: symbol)\n.decl lib(m: symbol)\nlib(m) :- sources__library(_, m, _, _).\n.decl defs(s: symbol)\ndefs(x) :- kind(n, \"function_definition\"), field(n, \"name\", i), text(i, x).\n.output lib, defs\n";
        let text = crate::code_rule_dsl::logic::rr::print(&crate::code_rule_dsl::logic::rr::parse(reader).unwrap()).unwrap();
        let run = || crate::code_rule_dsl::logic::plan::corpus::run_with_options(&[&text], &src, None, &out, "program", Binding::Cpu, 1 << 18, &Default::default(), &serde_json::Value::Null).unwrap();
        let rows = |rel: &str| {
            let mut v: Vec<Vec<String>> = crate::code_rule_dsl::logic::plan::output::shown(&out, rel).unwrap();
            v.sort();
            v
        };
        let first = run();
        assert_eq!(first.phase_runs.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["sources"]);
        let sources = first.phase_runs.iter().find(|r| r.name == "sources").expect("phase 1 ran");
        assert_eq!(sources.exports, vec![("document".to_owned(), 1), ("library".to_owned(), 3)], "m, and builtins, a and b: c is imported by none");
        assert_eq!(rows("lib"), [["a"], ["b"], ["builtins"]]);
        assert_eq!(rows("defs"), [["fa"], ["fb"], ["own"]], "the libraries are the reader's documents");
        std::fs::write(lib.join("b.pyi"), "import c\ndef fb2() -> None: ...\n").unwrap();
        let second = run();
        assert_eq!(rows("lib"), [["a"], ["b"], ["builtins"], ["c"]], "the edited library's import is followed");
        assert_eq!(rows("defs"), [["fa"], ["fb2"], ["fc"], ["own"]]);
        let sources = second.phase_runs.iter().find(|r| r.name == "sources").expect("phase 1 ran");
        assert_eq!(sources.report.memo.0, 3, "phase 1 reads m, builtins and a from the memo, and builds only the edited library and the new one");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A phase runs in its own space: a reader sees its exports and nothing else, and an export naming a node is
    /// refused. The phase keeps nothing of its own: across runs, its run keeps its relations as any run does, and the
    /// reader's rows follow every edit.
    #[test]
    fn a_phase_hands_on_its_exports_and_its_reader_follows_each_edit() {
        let dir = crate::code_rule_dsl::fixtures::temp().with_extension("phases");
        let _ = std::fs::remove_dir_all(&dir);
        let (src, phases) = (dir.join("src"), dir.join("phases"));
        std::fs::create_dir_all(&src).unwrap();
        std::fs::create_dir_all(&phases).unwrap();
        let write = |name: &str, text: &str| std::fs::write(src.join(name), text).unwrap();
        write("a.py", "def f():\n    return 1\n\ndef g():\n    return 2\n");
        let phase = |exports: &str, extra: &str| {
            std::fs::write(phases.join("p1.rerail"), format!(r#"
#include "core.rerail"
.phase p1
.export {exports}
.decl unit(s: symbol, h: symbol)
unit("m", h) :- def_digest(n, h), kind(n, "module").
unit(@cat("m", x), h) :- def_digest(n, h), field(n, "name", i), text(i, x).
.decl def(s: symbol, k: symbol)
def(@cat("m", x), k) :- kind(n, k), k = "function_definition", field(n, "name", i), text(i, x).
def("m", "module") :- kind(_, "module").
.decl private(s: symbol)
private(s) :- def(s, _).
.decl at(n: node, s: symbol)
at(n, s) :- kind(n, "function_definition"), field(n, "name", i), text(i, s).
{extra}
"#)).unwrap();
        };
        let reader = |reads: &str| format!("{reads}\n.decl r(s: symbol)\nr(s) :- p1__def(s, _).\n.output r\n");
        let out = dir.join("out");
        crate::code_rule_dsl::logic::plan::corpus::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
        let options = serde_json::json!({ "phase_dir": phases.to_string_lossy() });
        let run = |text: &str| crate::code_rule_dsl::logic::plan::corpus::run_with_options(&[text], &src, None, &out, "program", Binding::Cpu, 1 << 18, &Default::default(), &options);
        let print = |text: &str| crate::code_rule_dsl::logic::rr::print(&crate::code_rule_dsl::logic::rr::parse(text).unwrap()).unwrap();
        // A private relation is not the reader's to read.
        phase("unit, def", "");
        let err = run(&print(&reader(".decl p1__def(s: symbol, k: symbol)\n.decl p1__private(s: symbol)\n.decl q(s: symbol)\nq(s) :- p1__private(s).\n.output q"))).err().expect("a private relation refused").to_string();
        assert!(err.contains("does not export private"), "{err}");
        // An export naming a node is refused.
        phase("unit, def, at", "");
        let err = run(&print(&reader(".decl p1__def(s: symbol, k: symbol)"))).err().expect("a node export refused").to_string();
        assert!(err.contains("is a node"), "{err}");
        phase("unit, def", "");
        let text = print(&reader(".decl p1__def(s: symbol, k: symbol)"));
        let first = run(&text).unwrap();
        let r = || crate::code_rule_dsl::logic::plan::output::shown(&out, "r").unwrap();
        assert_eq!(r(), [["m"], ["m.f"], ["m.g"]]);
        // The reader reads `def` alone, so the phase's run makes `def` alone (`unit` is no output of it, 0702).
        assert_eq!(first.phase_runs.iter().find(|r| r.name == "p1").expect("p1 ran").exports, [("def".to_owned(), 3)]);
        assert_eq!(first.files, 0, "the reader reads only the phase's exports, so no file");
        // Unchanged, a comment, a body: the exports the reader reads are as they were.
        run(&text).unwrap();
        assert_eq!(r(), [["m"], ["m.f"], ["m.g"]]);
        write("a.py", "# note\ndef f():\n    x = 1\n    return x\n\n\ndef g():  # g\n    return 2\n");
        run(&text).unwrap();
        assert_eq!(r(), [["m"], ["m.f"], ["m.g"]]);
        // A function added, then one removed: the phase's run follows, and so does the reader.
        write("a.py", "def f():\n    return 1\n\ndef g():\n    return 2\n\ndef h():\n    pass\n");
        run(&text).unwrap();
        assert_eq!(r(), [["m"], ["m.f"], ["m.g"], ["m.h"]]);
        write("a.py", "def f():\n    return 1\n\ndef h():\n    pass\n");
        run(&text).unwrap();
        assert_eq!(r(), [["m"], ["m.f"], ["m.h"]]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A phase's run makes only the exports its reader reads (decision 0702): the others are no outputs of it, so
    /// preparation drops them with the rules only they reach, and the phases only they read do not run. And a phase
    /// that no output reaches does not run at all: `lib/django.rerail` includes python/calls.rerail for `call_arg`,
    /// whose points-to rules read `points_to`, which no Django output needs.
    #[test]
    fn a_phase_makes_only_the_exports_its_reader_reads() {
        let dir = crate::code_rule_dsl::fixtures::temp().with_extension("phases-wanted");
        let _ = std::fs::remove_dir_all(&dir);
        let (src, phases) = (dir.join("src"), dir.join("phases"));
        std::fs::create_dir_all(&src).unwrap();
        std::fs::create_dir_all(&phases).unwrap();
        std::fs::write(src.join("a.py"), "def f():\n    return 1\n\ndef g():\n    return 2\n").unwrap();
        std::fs::write(phases.join("p2.rerail"), r#"
#include "core.rerail"
.phase p2
.export tag
.decl tag(s: symbol)
tag(x) :- kind(n, "function_definition"), field(n, "name", i), text(i, x).
"#).unwrap();
        std::fs::write(phases.join("p1.rerail"), r#"
#include "core.rerail"
.phase p1
.export def, tagged
.decl def(s: symbol, k: symbol)
def(@cat("m", x), k) :- kind(n, k), k = "function_definition", field(n, "name", i), text(i, x).
.decl p2__tag(s: symbol)
.decl tagged(s: symbol)
tagged(@cat("t", s)) :- p2__tag(s).
"#).unwrap();
        let out = dir.join("out");
        crate::code_rule_dsl::logic::plan::corpus::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
        let options = serde_json::json!({ "phase_dir": phases.to_string_lossy() });
        let print = |text: &str| crate::code_rule_dsl::logic::rr::print(&crate::code_rule_dsl::logic::rr::parse(text).unwrap()).unwrap();
        let run = |text: &str| crate::code_rule_dsl::logic::plan::corpus::run_with_options(&[&print(text)], &src, None, &out, "program", Binding::Cpu, 1 << 18, &Default::default(), &options).unwrap();
        let rows = |rel: &str| {
            let mut v: Vec<Vec<String>> = crate::code_rule_dsl::logic::plan::output::shown(&out, rel).unwrap();
            v.sort();
            v
        };
        let ran = |r: &crate::code_rule_dsl::logic::plan::corpus::Report| r.phase_runs.iter().filter(|p| p.name != "sources").map(|p| (p.name.clone(), p.exports.clone())).collect::<Vec<_>>();
        let one = run(".decl p1__def(s: symbol, k: symbol)\n.decl r(s: symbol)\nr(s) :- p1__def(s, _).\n.output r\n");
        assert_eq!(rows("r"), [["m.f"], ["m.g"]]);
        assert_eq!(ran(&one), [("p1".to_owned(), vec![("def".to_owned(), 2)])], "p1 makes `def` alone, and p2, which only `tagged` reads, does not run");
        let both = run(".decl p1__def(s: symbol, k: symbol)\n.decl p1__tagged(s: symbol)\n.decl r(s: symbol)\nr(s) :- p1__def(s, _).\nr(s) :- p1__tagged(s).\n.output r\n");
        assert_eq!(rows("r"), [["m.f"], ["m.g"], ["t.f"], ["t.g"]]);
        assert_eq!(ran(&both), [("p2".to_owned(), vec![("tag".to_owned(), 2)]), ("p1".to_owned(), vec![("def".to_owned(), 2), ("tagged".to_owned(), 2)])], "read, `tagged` is made, and p2 runs first for it");
        // A rule no output reaches reads `p1__tagged`: no phase runs for it.
        let unreached = run(".decl p1__tagged(s: symbol)\n.decl idle(s: symbol)\nidle(s) :- p1__tagged(s).\n.decl r(s: symbol)\nr(\"x\") :- kind(_, \"module\").\n.output r\n");
        assert_eq!(rows("r"), [["x"]]);
        assert_eq!(ran(&unreached), [], "no output reaches a phase's export, so no phase runs");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Within a batch (`Batch`, decision 0728), the batch's programs that read a phase over the same documents take one
    /// run of it: a reader of exports no run of the batch made runs it again with those and every one read before, and a
    /// reader of exports a run made takes that run (its report no run's of its own). Each reader reads the rows its own
    /// run made outside a batch.
    #[test]
    fn a_batchs_programs_take_one_run_of_a_phase() {
        let dir = crate::code_rule_dsl::fixtures::temp().with_extension("phases-batch");
        let _ = std::fs::remove_dir_all(&dir);
        let (src, phases) = (dir.join("src"), dir.join("phases"));
        std::fs::create_dir_all(&src).unwrap();
        std::fs::create_dir_all(&phases).unwrap();
        std::fs::write(src.join("a.py"), "def f():\n    return 1\n\ndef g():\n    return 2\n").unwrap();
        std::fs::write(phases.join("p1.rerail"), r#"
#include "core.rerail"
.phase p1
.export def, tagged
.decl def(s: symbol, k: symbol)
def(@cat("m", x), k) :- kind(n, k), k = "function_definition", field(n, "name", i), text(i, x).
.decl tagged(s: symbol)
tagged(@cat("t", s)) :- def(s, _).
"#).unwrap();
        let out = dir.join("out");
        crate::code_rule_dsl::logic::plan::corpus::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
        let options = serde_json::json!({ "phase_dir": phases.to_string_lossy() });
        let print = |text: &str| crate::code_rule_dsl::logic::rr::print(&crate::code_rule_dsl::logic::rr::parse(text).unwrap()).unwrap();
        let run = |text: &str| crate::code_rule_dsl::logic::plan::corpus::run_with_options(&[&print(text)], &src, None, &out, "program", Binding::Cpu, 1 << 18, &Default::default(), &options).unwrap();
        let rows = || {
            let mut v: Vec<Vec<String>> = crate::code_rule_dsl::logic::plan::output::shown(&out, "r").unwrap();
            v.sort();
            v
        };
        // Each p1 run's exports, and whether the run was the reader's own (a run taken again reports none of its phases).
        let ran = |r: &crate::code_rule_dsl::logic::plan::corpus::Report| r.phase_runs.iter().filter(|p| p.name == "p1").map(|p| (p.exports.clone(), !p.report.phases.is_empty())).collect::<Vec<_>>();
        let def = ".decl p1__def(s: symbol, k: symbol)\n.decl r(s: symbol)\nr(s) :- p1__def(s, _).\n.output r\n";
        let tagged = ".decl p1__tagged(s: symbol)\n.decl r(s: symbol)\nr(s) :- p1__tagged(s).\n.output r\n";
        let (d, t) = (|n: usize| ("def".to_owned(), n), |n: usize| ("tagged".to_owned(), n));
        let alone = [(run(def), rows()), (run(tagged), rows())];
        let batch = crate::code_rule_dsl::logic::plan::corpus::phases::Batch::enter();
        let first = run(def);
        assert_eq!(rows(), alone[0].1);
        let second = run(tagged);
        assert_eq!(rows(), alone[1].1);
        let third = run(def);
        assert_eq!(rows(), alone[0].1);
        drop(batch);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(ran(&alone[0].0), [(vec![d(2)], true)]);
        assert_eq!(ran(&alone[1].0), [(vec![t(2)], true)]);
        assert_eq!(ran(&first), [(vec![d(2)], true)], "the batch's first reader runs p1");
        assert_eq!(ran(&second), [(vec![t(2)], true)], "a reader of `tagged` runs it again, with `def` too");
        assert_eq!(ran(&third), [(vec![d(2)], false)], "a reader of `def` takes that run");
    }

    /// Phases chain: a phase may read an earlier phase's exports (0083: struct, then types, then the analysis), and
    /// the reader sees only the last phase's. Phases that read each other are refused, not run forever.
    #[test]
    fn a_phase_reads_an_earlier_phase_and_a_cycle_is_refused() {
        let dir = crate::code_rule_dsl::fixtures::temp().with_extension("phases-chain");
        let _ = std::fs::remove_dir_all(&dir);
        let (src, phases) = (dir.join("src"), dir.join("phases"));
        std::fs::create_dir_all(&src).unwrap();
        std::fs::create_dir_all(&phases).unwrap();
        std::fs::write(src.join("a.py"), "class A:\n    pass\n\nclass B(A):\n    pass\n").unwrap();
        let p1 = r#"
#include "core.rerail"
.phase p1
.export def, base
.decl def(s: symbol, k: symbol)
def(x, "class") :- kind(n, "class_definition"), field(n, "name", i), text(i, x).
.decl base(s: symbol, b: symbol)
base(x, b) :- kind(n, "class_definition"), field(n, "name", i), text(i, x), field(n, "superclasses", l), child(l, e, _), text(e, b).
"#;
        // The typing phase reads only p1's exports: the classes' ancestors, as a later phase would read them.
        let p2 = r#"
.phase p2
.export anc
.decl p1__def(s: symbol, k: symbol)
.decl p1__base(s: symbol, b: symbol)
.decl anc(s: symbol, a: symbol)
anc(s, a) :- p1__base(s, a), p1__def(a, _).
anc(s, a) :- anc(s, b), p1__base(b, a).
"#;
        std::fs::write(phases.join("p1.rerail"), p1).unwrap();
        std::fs::write(phases.join("p2.rerail"), p2).unwrap();
        let out = dir.join("out");
        crate::code_rule_dsl::logic::plan::corpus::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
        let options = serde_json::json!({ "phase_dir": phases.to_string_lossy() });
        let run = |text: &str| crate::code_rule_dsl::logic::plan::corpus::run_with_options(&[text], &src, None, &out, "program", Binding::Cpu, 1 << 18, &Default::default(), &options);
        let reader = crate::code_rule_dsl::logic::rr::print(&crate::code_rule_dsl::logic::rr::parse("#include \"core.rerail\"\n.decl p2__anc(s: symbol, a: symbol)\n.decl r(s: symbol, a: symbol)\nr(s, a) :- p2__anc(s, a).\n.output r\n").unwrap()).unwrap();
        let report = run(&reader).unwrap();
        assert_eq!(crate::code_rule_dsl::logic::plan::output::shown(&out, "r").unwrap(), [["B", "A"]]);
        // Phase 1 (`sources`) first, which gives every run its documents, then both phases, listed flat, in the order
        // they ran; p2's own run checked p1 once, not again.
        let names: Vec<&str> = report.phase_runs.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, ["sources", "p1", "p2"]);
        assert!(report.phase_runs[2].report.phase_runs.is_empty(), "p1 is not checked again inside p2's run");
        // Nothing changed: the same rows.
        run(&reader).unwrap();
        assert_eq!(crate::code_rule_dsl::logic::plan::output::shown(&out, "r").unwrap(), [["B", "A"]]);
        // p1 changed (its program: no class has a base now): p2, which reads it, is not kept.
        std::fs::write(phases.join("p1.rerail"), p1.replace("text(e, b).", "text(e, b), b = \"none\".")).unwrap();
        run(&reader).unwrap();
        assert_eq!(crate::code_rule_dsl::logic::plan::output::shown(&out, "r").unwrap(), Vec::<Vec<String>>::new(), "p2 run again over p1's new exports");
        // A reader of p2 that loads documents itself is refused: p1 loaded none, so first give p1 a load.
        std::fs::write(phases.join("p1.rerail"), format!("{p1}\nload(\"x.pyi\", \"x\", \"python\") :- def(\"A\", _).\n")).unwrap();
        let loading = reader.replace(".output r", "load(\"y.pyi\", \"y\", \"python\") :- r(_, _).\n.output r");
        let err = run(&loading).err().expect("a later phase's reader that loads").to_string();
        assert!(err.contains("loads documents itself"), "{err}");
        // p1 reading p2's export: each runs the other first.
        std::fs::write(phases.join("p1.rerail"), format!("{p1}\n.decl p2__anc(s: symbol, a: symbol)\n.decl seen(s: symbol)\nseen(s) :- p2__anc(s, _).\n.output seen\n")).unwrap();
        let err = run(&reader).err().expect("a cycle refused").to_string();
        assert!(err.contains("phases read each other"), "{err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A reader with a constant of its own (made from the run's settings alone, folded first by `constants`) reads a
    /// phase: the constants' run starts no phase, so the phase runs once, as itself, and writes its exports.
    #[test]
    fn a_reader_with_constants_runs_its_phases_once_as_themselves() {
        let dir = crate::code_rule_dsl::fixtures::temp().with_extension("phases-constants");
        let _ = std::fs::remove_dir_all(&dir);
        let (src, phases) = (dir.join("src"), dir.join("phases"));
        std::fs::create_dir_all(&src).unwrap();
        std::fs::create_dir_all(&phases).unwrap();
        std::fs::write(src.join("a.py"), "class A:\n    pass\n").unwrap();
        std::fs::write(phases.join("p1.rerail"), "#include \"core.rerail\"\n.phase p1\n.export def\n.decl def(s: symbol, k: symbol)\ndef(x, \"class\") :- kind(n, \"class_definition\"), field(n, \"name\", i), text(i, x).\n").unwrap();
        let out = dir.join("out");
        crate::code_rule_dsl::logic::plan::corpus::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
        let options = serde_json::json!({ "phase_dir": phases.to_string_lossy(), "env": ["mode=strict"] });
        let reader = "#include \"core.rerail\"\n.decl mode(m: symbol)\nmode(m) :- env(\"mode\", m).\n.decl p1__def(s: symbol, k: symbol)\n.decl r(s: symbol, m: symbol)\nr(s, m) :- p1__def(s, _), mode(m), kind(_, \"module\").\n.output r\n";
        let reader = crate::code_rule_dsl::logic::rr::print(&crate::code_rule_dsl::logic::rr::parse(reader).unwrap()).unwrap();
        let report = crate::code_rule_dsl::logic::plan::corpus::run_with_options(&[&reader], &src, None, &out, "program", Binding::Cpu, 1 << 18, &Default::default(), &options).unwrap();
        assert_eq!(crate::code_rule_dsl::logic::plan::output::shown(&out, "r").unwrap(), [["A", "strict"]]);
        assert_eq!(report.phase_runs.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["sources", "p1"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Decision 0710: a language's phases are the library's (`phases::library_dir`), the engine's own stay in
    /// `typing/programs`, and no phase program is in both (phase 0 asks both directories and loads what is there).
    #[test]
    fn phase_programs_are_in_one_directory() {
        let names = |dir: &std::path::Path| -> std::collections::BTreeSet<String> {
            std::fs::read_dir(dir).unwrap().filter_map(Result::ok).filter_map(|e| e.file_name().to_str()?.strip_suffix(".rerail").map(str::to_owned)).collect()
        };
        let [library, builtin] = super::dirs();
        let (library, builtin) = (names(&library), names(&builtin));
        assert!(library.is_disjoint(&builtin), "in both: {:?}", library.intersection(&builtin).collect::<Vec<_>>());
        for language in ["py_names", "tsx_names", "points_to", "node_resolve"] {
            assert!(library.contains(language), "{language} is the library's: {library:?}");
        }
    }

    /// A session keeps a phase program read and lowered while its file reads as it did (decision 0729): its runs after
    /// an edit of the phase program read the edited program, a session's run reads what a run of no session reads.
    #[test]
    fn a_sessions_phase_program_is_read_again_once_its_file_changed() {
        let dir = crate::code_rule_dsl::fixtures::temp().with_extension("phases-kept");
        let _ = std::fs::remove_dir_all(&dir);
        let (src, phases) = (dir.join("src"), dir.join("phases"));
        std::fs::create_dir_all(&src).unwrap();
        std::fs::create_dir_all(&phases).unwrap();
        std::fs::write(src.join("a.py"), "def f():\n    return 1\n").unwrap();
        let phase = |prefix: &str| format!("#include \"core.rerail\"\n.phase p1\n.export def\n.decl def(s: symbol)\ndef(@cat(\"{prefix}\", x)) :- kind(n, \"function_definition\"), field(n, \"name\", i), text(i, x).\n");
        std::fs::write(phases.join("p1.rerail"), phase("alpha")).unwrap();
        let out = dir.join("out");
        crate::code_rule_dsl::logic::plan::corpus::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(dir.join("store.sqlite")));
        let options = serde_json::json!({ "phase_dir": phases.to_string_lossy() });
        let text = crate::code_rule_dsl::logic::rr::print(&crate::code_rule_dsl::logic::rr::parse(".decl p1__def(s: symbol)\n.decl r(s: symbol)\nr(s) :- p1__def(s).\n.output r\n").unwrap()).unwrap();
        let run = || {
            crate::code_rule_dsl::logic::plan::corpus::run_with_options(&[&text], &src, None, &out, "program", Binding::Cpu, 1 << 18, &Default::default(), &options).unwrap();
            crate::code_rule_dsl::logic::plan::output::shown(&out, "r").unwrap()
        };
        let session = crate::code_rule_dsl::logic::plan::corpus::session::start(&dir.join("session")).unwrap();
        let first = run();
        assert_eq!(run(), first, "the kept phase program, the same rows");
        std::fs::write(phases.join("p1.rerail"), phase("omega_edited")).unwrap();
        let edited = run();
        drop(session);
        let fresh = run();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(first.len() == 1 && first[0].concat().contains("alpha"), "the first phase program's rows: {first:?}");
        let edited_text = edited.iter().map(|r| r.concat()).collect::<String>();
        assert!(edited.len() == 1 && edited_text.contains("omega") && !edited_text.contains("alpha"), "the edited phase program's rows: {edited:?}");
        assert_eq!(fresh, edited, "a run of no session reads the same");
    }
