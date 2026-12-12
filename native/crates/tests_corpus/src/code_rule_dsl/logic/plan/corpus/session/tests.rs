//! The session tests (hosted by the engine, `tools/cratify/test-hosts.tsv`).
use super::*;
use crate::code_rule_dsl::typing::file_local::Binding;

/// The Python rule pack's rules: `packs/python/rules` above the crate that compiles these tests (the engine hosts
/// them, `tools/cratify/test-hosts.tsv`; the logic crate's manifest sits two levels lower).
fn packs() -> std::path::PathBuf {
    crate::source_tree::native().ancestors().map(|d| d.join("packs/python/rules")).find(|d| d.is_dir()).expect("the rule packs")
}


/// Two runs of one program in a session: the second compiles nothing and reads the unchanged file from the memo;
/// a third, after an edit, evaluates the edited file only, and every run's findings are a fresh run's.
#[test]
fn a_session_reruns_what_an_edit_changed() {
    let base = crate::code_rule_dsl::fixtures::temp().with_extension("session-run");
    let (src, out) = (base.join("src"), base.join("out"));
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(src.join("a.py"), "import hashlib\nhashlib.md5(b'x')\n").unwrap();
    std::fs::write(src.join("b.py"), "import pickle\npickle.loads(b'x')\n").unwrap();
    let rule = packs().join("bandit-b301-pickle.rerail");
    let program = crate::code_rule_dsl::tools::flatten(&rule).unwrap();
    let run = || super::super::run(&program, &src, None, &out, "program", Binding::Cpu, 1 << 18).unwrap();
    let findings = || crate::code_rule_dsl::logic::plan::output::shown(&out, "violation").unwrap();
    let fresh = run();
    let expected = findings();
    let _ = fresh;
    let session = start(&base.join("session")).unwrap();
    let first = run();
    assert_eq!((first.memo.0, findings()), (0, expected.clone()), "a session's first run evaluates every file");
    let second = run();
    assert_eq!((second.memo.0, findings()), (2, expected.clone()), "an unchanged corpus is read from the memo");
    std::fs::write(src.join("a.py"), "import pickle\nimport hashlib\nhashlib.md5(b'x')\npickle.loads(b'y')\n").unwrap();
    let third = run();
    assert_eq!(third.memo.0, 1, "only the edited file is evaluated");
    assert!(findings().len() == expected.len() + 1, "the edit's finding: {:?}", findings());
    drop(session);
    let _ = std::fs::remove_dir_all(&base);
}

/// A session's runs write their outputs over one stack (decision 0239 stage 4): an edit's run appends an overlay of
/// the rows it changed (or nothing, where none did), and the stack reads as a fresh run's outputs at every step,
/// folded at its depth.
#[test]
fn a_sessions_outputs_are_overlays_of_the_rows_an_edit_changed() {
    use crate::code_rule_dsl::logic::plan::output;
    let base = crate::code_rule_dsl::fixtures::temp().with_extension("session-overlays");
    let (src, out, fresh) = (base.join("src"), base.join("out"), base.join("fresh"));
    std::fs::create_dir_all(&src).unwrap();
    for i in 0..6 {
        std::fs::write(src.join(format!("m{i}.py")), format!("import pickle\npickle.loads(b'{i}')\n")).unwrap();
    }
    let rule = packs().join("bandit-b301-pickle.rerail");
    let program = crate::code_rule_dsl::tools::flatten(&rule).unwrap();
    let run = |to: &std::path::Path| super::super::run(&program, &src, None, to, "program", Binding::Cpu, 1 << 18).unwrap();
    let names = |dir: &std::path::Path| -> Vec<String> { output::Outputs::open(dir).unwrap().names().into_iter().map(str::to_owned).collect() };
    let session = start(&base.join("session")).unwrap();
    run(&out);
    assert_eq!(output::read(&out).unwrap().len(), 1, "a session's first run writes a base");
    let len = || std::fs::metadata(out.join(output::FILE)).unwrap().len();
    let before = len();
    run(&out);
    assert_eq!(len(), before, "nothing changed: nothing written");
    let mut partly = false;
    for step in 0..(output::MAX_DEPTH + 2) {
        // One file's finding moves, another's goes or comes back.
        let i = step % 6;
        std::fs::write(src.join(format!("m{i}.py")), format!("import pickle\n\n{}pickle.loads(b'{step}')\n", "\n".repeat(step))).unwrap();
        if step % 2 == 1 {
            std::fs::write(src.join("m5.py"), if step % 4 == 1 { "x = 1\n".to_owned() } else { "import pickle\npickle.loads(b'5')\n".to_owned() }).unwrap();
        }
        run(&out);
        let stack = output::read(&out).unwrap();
        assert!(stack.len() <= output::MAX_DEPTH, "step {step}: folded at its depth");
        partly |= stack.iter().any(|i| i.entry("violation", output::kind::GONE).is_some());
        // Read as a fresh run's at its last step, at every step in the full tier (`fresh_tier`).
        if super::super::fresh_tier::compared(step, output::MAX_DEPTH + 2) {
            full(|| run(&fresh));
            assert_eq!(names(&out), names(&fresh), "step {step}");
            for rel in names(&fresh) {
                assert_eq!(output::shown(&out, &rel).unwrap(), output::shown(&fresh, &rel).unwrap(), "step {step}: {rel}");
            }
        }
    }
    assert!(partly, "an edit's overlay holds the rows it changed");
    drop(session);
    let _ = std::fs::remove_dir_all(&base);
}

/// A session keeps its cross-file part (decision 0077): a run over unchanged files evaluates no cross-file stratum,
/// a run after an edit evaluates those whose inputs changed, and every run's findings are a full run's.
#[test]
fn a_session_runs_the_cross_file_strata_an_edit_changed() {
    let base = crate::code_rule_dsl::fixtures::temp().with_extension("session-cross");
    let (src, out) = (base.join("src"), base.join("out"));
    std::fs::create_dir_all(src.join("pkg")).unwrap();
    std::fs::write(src.join("pkg/__init__.py"), "").unwrap();
    std::fs::write(src.join("pkg/loader.py"), "import pickle as p\n\ndef load(b):\n    return p.loads(b)\n").unwrap();
    std::fs::write(src.join("main.py"), "from pkg.loader import load\nload(b'x')\n").unwrap();
    std::fs::write(src.join("other.py"), "import json\njson.loads('1')\n").unwrap();
    let rules = packs();
    let programs: Vec<String> = ["bandit-b301-pickle.rerail", "bandit-b307-eval.rerail"].iter().map(|r| crate::code_rule_dsl::tools::flatten(&rules.join(r)).unwrap()).collect();
    let texts: Vec<&str> = programs.iter().map(String::as_str).collect();
    let run = || super::super::run_all(&texts, &src, &out, "program", Binding::Cpu, 1 << 18).unwrap();
    let findings = || {
        let mut rows: Vec<Vec<String>> = crate::code_rule_dsl::logic::plan::output::shown(&out, "violation").unwrap_or_default();
        rows.sort();
        rows
    };
    let full = || {
        let report = full(run);
        assert_eq!(report.cross_strata, None, "a full run is no session's");
        findings()
    };
    let session = start(&base.join("session")).unwrap();
    let first = run();
    let (ran, all) = first.cross_strata.expect("a session's run");
    assert_eq!(ran, all, "the first run evaluates every stratum");
    assert!(all > 0, "the rules have a cross-file part");
    let expected = full();
    assert_eq!(findings(), expected);
    let again = run();
    assert_eq!(again.cross_strata, Some((0, all)), "nothing changed: no stratum runs");
    assert_eq!(findings(), expected);
    let edits: [(&str, &str); 3] = [
        ("other.py", "import json\nimport pickle\njson.loads('1')\npickle.loads(b'2')\n"),
        ("main.py", "from pkg.loader import load\nload(b'x')\neval('1')\n"),
        ("pkg/loader.py", "import marshal as p\n\ndef load(b):\n    return p.loads(b)\n"),
    ];
    let mut maintained = 0;
    for (path, text) in edits {
        std::fs::write(src.join(path), text).unwrap();
        let report = run();
        let got = findings();
        assert_eq!(got, full(), "after editing {path}, the session's findings are a full run's");
        let (ran, _) = report.cross_strata.expect("a session's run");
        assert!(ran <= all, "{path}: {ran} of {all}");
        eprintln!("{path}: {ran} of {all} strata run, {} maintained from deltas ({} recursive); {} findings", maintained_of(&report).0, maintained_of(&report).1, got.len());
        maintained += maintained_of(&report).0;
    }
    assert!(maintained > 0, "an edit's strata are maintained from deltas (stage 2)");
    drop(session);
    let _ = std::fs::remove_dir_all(&base);
}

/// An edit of a file-local rule leaves the cross-file part's program as it was: the session finds its part kept
/// under that program (not the whole program, whose key the edit changes), and runs no cross-file stratum; the rows
/// are a full run's.
#[test]
fn a_session_keeps_its_cross_part_across_a_file_local_edit() {
    let base = crate::code_rule_dsl::fixtures::temp().with_extension("session-local-edit");
    let (src, out) = (base.join("src"), base.join("out"));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(src.join("a.py"), "def helper(x):\n    assert x\n    return x\n\ndef other(y):\n    while y:\n        assert y\n    return helper(y)\n").unwrap();
    std::fs::write(src.join("b.py"), "from a import helper, other\n\ndef main():\n    assert True\n    helper(1)\n    other(2)\n").unwrap();
    // `at` is the cross-file part, of symbols and numbers alone (0727: no node crosses; each file's nodes read in its
    // own `called_at` and `defined_name`); `flagged`, file-local, is the rule edited.
    let program = |kind: &str| format!(
        "#include \"core.rerail\"\n.decl called(c: node, x: symbol)\ncalled(c, x) :- kind(c, \"call\"), field(c, \"function\", f), text(f, x).\n.decl defined(d: node, x: symbol)\ndefined(d, x) :- kind(d, \"function_definition\"), field(d, \"name\", n), text(n, x).\n.decl call_col(d: doc, x: symbol, k: number)\ncall_col(d, x, k) :- called(c, x), node_start_column(c, k), docof(c, d).\n.decl def_name(d: doc, x: symbol)\ndef_name(d, x) :- defined(n, x), docof(n, d).\n.decl at(x: symbol, k: number) cross_file\nat(x, k) :- call_col(_, x, k), def_name(_, x).\n.decl flagged(n: node)\nflagged(n) :- kind(n, \"assert_statement\"), !kind(n, \"{kind}\").\n.decl flag_line(l: number)\nflag_line(l) :- flagged(n), node_line_number(n, l).\n.output at, flag_line\n"
    );
    let program = |kind: &str| crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_version(&program(kind)).unwrap()).unwrap();
    let run = |text: &str| super::super::run(text, &src, None, &out, "program", Binding::Cpu, 1 << 18).unwrap();
    let rows = || ["at", "flag_line"].map(|r| {
        let mut v: Vec<String> = std::fs::read_to_string(out.join(format!("{r}.csv"))).unwrap_or_default().lines().map(str::to_owned).collect();
        v.sort();
        v
    });
    let expected = full(|| { run(&program("while_statement")); rows() });
    let session = start(&base.join("session")).unwrap();
    let first = run(&program("try_statement"));
    let (_, all) = first.cross_strata.expect("a session's run");
    assert!(all > 0, "the program has a cross-file part");
    let edited = run(&program("while_statement"));
    assert_eq!(rows(), expected, "the edited run's rows are a full run's");
    assert!(edited.cross_changed.is_empty(), "no input of the cross part changed: {:?}", edited.cross_changed);
    assert_eq!(edited.cross_strata, Some((0, all)), "the cross part's program is as it was: no stratum runs");
    drop(session);
    let _ = std::fs::remove_dir_all(&base);
}

/// A recursive cross-file stratum (import reachability) is maintained by delete-and-rederive (decision 0077 §3):
/// an edit that breaks a cycle deletes the rows that lost every derivation, one that closes it again inserts them,
/// and every run's findings are a full run's.
#[test]
fn a_session_maintains_a_recursive_cross_file_stratum() {
    let ran = recursive_cross_file_stratum();
    assert!(ran.recursive > 0, "the recursive stratum is maintained");
}

/// A run's cross parts, its own and its stages' (as `corpus::tests::maintained_with_stages` counts them): a finding is made in its node's own file, reading a relation of names
/// staged before the program (decision 0727), so the cross part it is derived from runs in the stage's run.
fn runs(report: &super::super::Report) -> impl Iterator<Item = &super::super::Report> {
    let staged = report.phase_runs.iter().filter(|p| p.name.starts_with(crate::code_rule_dsl::logic::plan::phased::STAGE));
    std::iter::once(report).chain(staged.map(|p| &p.report))
}

/// The strata a run's cross parts maintained (`cross_maintained`), summed.
fn maintained_of(report: &super::super::Report) -> (usize, usize, usize) {
    runs(report).fold((0, 0, 0), |a, r| (a.0 + r.cross_maintained.0, a.1 + r.cross_maintained.1, a.2 + r.cross_maintained.2))
}

/// The strata a run's cross parts passed on as quiet (`cross_quiet`), summed.
fn quiet_of(report: &super::super::Report) -> (usize, usize) {
    runs(report).fold((0, 0), |a, r| (a.0 + r.cross_quiet.0, a.1 + r.cross_quiet.1))
}

/// Why a run's cross parts derived strata again (`cross_again`), summed.
fn again_of(report: &super::super::Report) -> std::collections::BTreeMap<&'static str, usize> {
    let mut all = std::collections::BTreeMap::new();
    for r in runs(report) {
        for (k, n) in &r.cross_again {
            *all.entry(*k).or_insert(0) += n;
        }
    }
    all
}

/// What a session's edits did with their cross-file strata, summed over the edits.
#[derive(Default)]
struct Ran {
    /// Strata the maintain mode maintained (`cross_maintained.0`), recursive ones (`.1`), and `.2`.
    mode: usize,
    recursive: usize,
    third: usize,
    /// Strata derived again past 0090 §4's threshold (0364 R4).
    past_theta: usize,
    /// Why each edit's strata were derived again (`cross_again`), as said.
    again: Vec<String>,
}

impl Ran {
    fn add(&mut self, report: &super::super::Report) {
        let (m, again) = (maintained_of(report), again_of(report));
        self.mode += m.0;
        self.recursive += m.1;
        self.third += m.2;
        self.past_theta += again.get(crate::code_rule_dsl::logic::plan::corpus::maintain::reason_class(crate::code_rule_dsl::logic::plan::corpus::maintain::THRESHOLD)).copied().unwrap_or(0);
        if !again.is_empty() {
            self.again.push(format!("{again:?}"));
        }
    }
}

fn recursive_cross_file_stratum() -> Ran {
    let base = crate::code_rule_dsl::fixtures::temp().with_extension("session-reach");
    let (src, out) = (base.join("src"), base.join("out"));
    std::fs::create_dir_all(&src).unwrap();
    let rule = base.join("reach.rerail");
    std::fs::write(
        &rule,
        r#".policy "test-import-cycle" revision 1
.description "An import that closes a cycle of imports."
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
.decl reach(a: number, b: number) no_reach cross_file
reach(a, b) :- dep(a, b).
reach(a, c) :- reach(a, b), dep(b, c).
.violation CYC(at: node) code "CYC" "This import closes a cycle of imports."
.decl closes(ma: symbol, m: symbol) staged
closes(ma, m) :- dep_from(a, m), mod_doc(a, ma), mod_doc(b, m), reach(b, a).
CYC(i) :- impmod(i, m), docof(i, a), doc(a, _, ma), closes(ma, m).
"#,
    )
    .unwrap();
    for (path, text) in [("a.py", "from b import x\n"), ("b.py", "from c import y\n"), ("c.py", "from a import z\n"), ("d.py", "x = 1\n")] {
        std::fs::write(src.join(path), text).unwrap();
    }
    let program = crate::code_rule_dsl::tools::flatten(&rule).unwrap();
    let run = || super::super::run(&program, &src, None, &out, "program", Binding::Cpu, 1 << 18).unwrap();
    let findings = || {
        let mut rows: Vec<Vec<String>> = crate::code_rule_dsl::logic::plan::output::shown(&out, "violation").unwrap_or_default();
        rows.sort();
        rows
    };
    let full = || {
        full(run);
        findings()
    };
    let session = start(&base.join("session")).unwrap();
    run();
    assert_eq!(findings(), full());
    assert!(findings().len() >= 3, "the cycle's imports: {:?}", findings());
    let edits: [(&str, &str); 4] = [
        ("c.py", "from d import z\n"),
        ("d.py", "from a import w\n"),
        ("b.py", "x = 2\n"),
        ("b.py", "from c import y\n"),
    ];
    let mut ran = Ran::default();
    for (path, text) in edits {
        std::fs::write(src.join(path), text).unwrap();
        let report = run();
        let got = findings();
        assert_eq!(got, full(), "after editing {path}, the session's findings are a full run's");
        eprintln!("{path}: {:?} strata run, {:?} maintained (recursive); {} findings", report.cross_strata, maintained_of(&report), got.len());
        ran.add(&report);
    }
    drop(session);
    let _ = std::fs::remove_dir_all(&base);
    ran
}

/// A maintained stratum whose deltas are all empty is passed on as its kept relations, not opened (decision 0101
/// §1): an edit adds an import that `via_h` filters out, so `seen`, which reads only `via_h`, deletes and derives
/// nothing. The findings are a full run's, with the skip and without it.
#[test]
fn a_session_passes_on_a_quiet_stratum() {
    let base = crate::code_rule_dsl::fixtures::temp().with_extension("session-quiet");
    let (src, out) = (base.join("src"), base.join("out"));
    std::fs::create_dir_all(&src).unwrap();
    let rule = base.join("quiet.rerail");
    std::fs::write(
        &rule,
        r#".policy "test-quiet" revision 1
.description "An import in a file that imports h."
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
.decl via_h(a: number) cross_file
via_h(a) :- dep(a, b), mod_doc(b, "h").
.decl seen(a: number) cross_file
seen(a) :- via_h(a).
.violation IMP(at: node) code "IMP" "An import in a file that imports h."
.decl seen_mod(ma: symbol) staged
seen_mod(ma) :- seen(a), mod_doc(a, ma).
IMP(i) :- impmod(i, _), docof(i, a), doc(a, _, ma), seen_mod(ma).
"#,
    )
    .unwrap();
    for (path, text) in [("a.py", "from h import x\n"), ("h.py", "x = 1\n"), ("d.py", "y = 2\n")] {
        std::fs::write(src.join(path), text).unwrap();
    }
    let program = crate::code_rule_dsl::tools::flatten(&rule).unwrap();
    let run = || super::super::run(&program, &src, None, &out, "program", Binding::Cpu, 1 << 18).unwrap();
    let findings = || {
        let mut rows: Vec<Vec<String>> = crate::code_rule_dsl::logic::plan::output::shown(&out, "violation").unwrap_or_default();
        rows.sort();
        rows
    };
    let full = || {
        full(run);
        findings()
    };
    let session = start(&base.join("session")).unwrap();
    run();
    assert_eq!(findings(), full());
    assert_eq!(findings().len(), 1, "a.py's import of h: {:?}", findings());
    std::fs::write(src.join("a.py"), "from h import x\nfrom d import y\n").unwrap();
    let report = run();
    let (quiet, unmeasured) = quiet_of(&report);
    let got = findings();
    eprintln!("{:?} strata run, {:?} maintained; {quiet} quiet; {} findings", report.cross_strata, maintained_of(&report), got.len());
    assert_eq!(got, full(), "the session's findings are a full run's");
    assert_eq!(got.len(), 2, "both of a.py's imports: {got:?}");
    assert!(quiet > 0, "`seen`'s stratum is quiet: nothing deleted, nothing to derive");
    // Each relation held as kept is planned with its columns' statistics, not its rows' count alone (t39: a probe of
    // one was priced as all its rows, and a 3-row delta was read after a scan of it).
    assert_eq!(unmeasured, 0, "quiet relations held with no column measured");
    drop(session);
    let _ = std::fs::remove_dir_all(&base);
}

/// A stratum a changed read reaches, none of whose rules sees a row the read's delta gained or lost, is passed on as
/// kept (decision 0563 B): an edit adds an assignment to a file. `wh` reads `kind` only for `while` statements, which
/// the edit's nodes are none of (the delta's own rows), and `wh_in` names each file that has one; `pair` pairs those
/// files (by their document keys, decision 0677), and `W` joins `node`'s new rows to `wh`, which holds none of their
/// nodes (a derived witness, read through its index). `rr_unplaced` (decision 0431 R9) joins the findings `W` to
/// the nodes no file places, each file's own (`rr_unplaced_node`, decision 0677), which no edit of a placed file
/// changes: no edit reaches it. A second edit adds a `while` loop, which `pair` sees; a third moves a.py's loop a line
/// down (`Net`). Each run's findings are a full run's.
#[test]
fn a_session_passes_on_a_stratum_its_changed_kinds_do_not_reach() {
    let base = crate::code_rule_dsl::fixtures::temp().with_extension("session-unseen");
    let (src, out) = (base.join("src"), base.join("out"));
    std::fs::create_dir_all(&src).unwrap();
    let rule = base.join("unseen.rerail");
    std::fs::write(
        &rule,
        r#".policy "test-unseen" revision 1
.description "A while loop in a file, where another file has one too."
.language python
.mode steer
.scope include "**/*.py"
.decl wh(n: number)
wh(n) :- kind(n, "while_statement").
.decl wh_in(d: doc)
wh_in(d) :- wh(n), node(d, n, _, _, _).
.decl pair(a: number, b: number) cross_file
pair(a, b) :- wh_in(a), wh_in(b), a != b.
.violation W(at: node) code "W" "A while loop in a file, where another file has one too."
.decl paired(ma: symbol) staged
.decl mod_doc(d: doc, m: symbol)
mod_doc(d, m) :- doc(d, _, m).
paired(ma) :- pair(a, _), mod_doc(a, ma).
W(n) :- wh(n), node(a, n, _, _, _), doc(a, _, ma), paired(ma).
"#,
    )
    .unwrap();
    for (path, text) in [("a.py", "while a:\n    pass\n"), ("b.py", "while b:\n    pass\n"), ("c.py", "x = 1\n")] {
        std::fs::write(src.join(path), text).unwrap();
    }
    let program = crate::code_rule_dsl::tools::flatten(&rule).unwrap();
    let run = || super::super::run(&program, &src, None, &out, "program", Binding::Cpu, 1 << 18).unwrap();
    let findings = || {
        let mut rows: Vec<Vec<String>> = crate::code_rule_dsl::logic::plan::output::shown(&out, "violation").unwrap_or_default();
        rows.sort();
        rows
    };
    let full = || {
        full(run);
        findings()
    };
    let session = start(&base.join("session")).unwrap();
    run();
    assert_eq!(findings().len(), 2, "a.py's and b.py's loops: {:?}", findings());
    std::fs::write(src.join("c.py"), "x = 1\ny = x + 2\n").unwrap();
    let report = run();
    let got = findings();
    assert_eq!(got, full(), "the session's findings are a full run's");
    unplaced_not_reached(&report);
    std::fs::write(src.join("c.py"), "x = 1\nwhile x:\n    x = 0\n").unwrap();
    run();
    let got = findings();
    assert_eq!(got, full(), "the session's findings are a full run's");
    assert_eq!(got.len(), 3, "c.py's loop pairs too: {got:?}");
    // A line put at a.py's top moves its loop down and keeps its id (`granules`): `node`'s rows past it change only
    // in their places. The nodes no file places are none of them, so `rr_unplaced` is not reached, though `W` holds
    // the loop; `violation` reads its line, which moved, so it is reached. The finding moves with the loop.
    let was = findings();
    std::fs::write(src.join("a.py"), "import os\nwhile a:\n    pass\n").unwrap();
    let report = run();
    let got = findings();
    assert_eq!(got, full(), "the session's findings are a full run's");
    assert_ne!(got, was, "a.py's finding is a line lower");
    unplaced_not_reached(&report);
    assert!(!report.cross_unseen.iter().any(|k| k == "violation"), "`violation` reads the moved loop's line: {:?} unseen", report.cross_unseen);
    drop(session);
    let _ = std::fs::remove_dir_all(&base);
}

/// An edit of a placed file changes none of the nodes no file places (`rr_unplaced_node`, made in the file's part,
/// decision 0677), so the cross-file part's `rr_unplaced` is not reached by it: not an input that changed, nor a
/// stratum reached that saw no row.
fn unplaced_not_reached(report: &super::super::Report) {
    use crate::code_rule_dsl::logic::rr::lower::findings::{UNPLACED, UNPLACED_NODE};
    assert!(!report.cross_changed.iter().any(|k| k == UNPLACED_NODE), "no node of a placed file is unplaced: {:?} changed", report.cross_changed);
    assert!(!report.cross_unseen.iter().any(|k| k == UNPLACED), "`rr_unplaced` is not reached: {:?} unseen", report.cross_unseen);
}

/// A run admits no guest where none of its documents embeds a program (decision 0563 A) and its file-local part
/// answers no request: here the program reads a guest relation, `host_node`, and asks no request. (A request the cross-file part asks, as ep2's string annotations
/// were asked across files, names its node there, in the request's cover, and is refused: decision 0677.) So no part
/// answers it. Python embeds HTML only by call argument (`Markup("…")`), so a batch whose texts name no such callee
/// drops the guest rules: the first run (no text in the store yet: the embedder's own test) and the next (each text
/// recorded with no programs). An edit that adds a `Markup` call may embed, so the run keeps them. Each run's
/// findings are a full run's.
#[test]
fn a_session_drops_the_guest_rules_where_no_document_embeds() {
    let base = crate::code_rule_dsl::fixtures::temp().with_extension("session-no-guest");
    let (src, out) = (base.join("src"), base.join("out"));
    std::fs::create_dir_all(&src).unwrap();
    let rule = base.join("guests.rerail");
    std::fs::write(
        &rule,
        r#".policy "test-no-guest" revision 1
.description "A call."
.language python
.mode steer
.scope include "**/*.py"
.decl at_call(n: number)
at_call(n) :- kind(n, "call").
.violation C(at: node) code "C" "A call."
C(n) :- at_call(n).
// Each node that hosts an embedded program (Python's HTML by call argument): a guest relation, read in the file's
// part, which asks no request.
.decl hosted(h: node)
hosted(h) :- host_node(_, h).
.output hosted
"#,
    )
    .unwrap();
    std::fs::write(src.join("a.py"), "f(1)\n").unwrap();
    std::fs::write(src.join("b.py"), "g(2)\n").unwrap();
    let program = crate::code_rule_dsl::tools::flatten(&rule).unwrap();
    let run = || super::super::run(&program, &src, None, &out, "program", Binding::Cpu, 1 << 18).unwrap();
    let findings = || {
        let mut rows: Vec<Vec<String>> = crate::code_rule_dsl::logic::plan::output::shown(&out, "violation").unwrap_or_default();
        rows.sort();
        rows
    };
    let full = || {
        full(run);
        findings()
    };
    let session = start(&base.join("session")).unwrap();
    let first = run();
    assert_eq!(findings(), full(), "the session's findings are a full run's");
    assert!(first.unfillable > 0, "no text names a call-argument callee: the guest rules go");
    std::fs::write(src.join("b.py"), "g(2)\nh(3)\n").unwrap();
    let report = run();
    assert_eq!(findings(), full(), "the session's findings are a full run's");
    assert!(report.unfillable > 0, "a.py is recorded with no programs, b.py names no callee");
    std::fs::write(src.join("b.py"), "from markupsafe import Markup\nMarkup(\"<b>x</b>\")\n").unwrap();
    let report = run();
    assert_eq!(report.unfillable, 0, "b.py may embed HTML: the guest rules stay");
    let got = findings();
    assert_eq!(got, full(), "the session's findings are a full run's");
    assert_eq!(got.len(), 2, "a.py's call and b.py's: {got:?}");
    drop(session);
    let _ = std::fs::remove_dir_all(&base);
}

/// A cross-file relation recomputed in its readers (decision 0099, `.decl … inline`) has no rows to keep: the
/// run keeps the others, and the next run derives it again ("no such table: py_f" at O125 before). Every run's
/// findings are a full run's.
#[test]
fn a_session_keeps_its_part_around_an_inlined_relation() {
    let base = crate::code_rule_dsl::fixtures::temp().with_extension("session-inlined");
    let (src, out) = (base.join("src"), base.join("out"));
    std::fs::create_dir_all(&src).unwrap();
    let rule = base.join("near.rerail");
    std::fs::write(
        &rule,
        r#".policy "test-imported-back" revision 1
.description "An import of a module that imports this one."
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
.decl back(a: number, b: number) inline cross_file
back(a, b) :- dep(b, a).
.violation BACK(at: node) code "BACK" "This import's module imports this one."
.decl back_mod(ma: symbol, m: symbol) staged
back_mod(ma, m) :- back(a, b), mod_doc(a, ma), mod_doc(b, m).
BACK(i) :- impmod(i, m), docof(i, a), doc(a, _, ma), back_mod(ma, m).
"#,
    )
    .unwrap();
    for (path, text) in [("a.py", "from b import x\n"), ("b.py", "from a import y\n"), ("c.py", "x = 1\n")] {
        std::fs::write(src.join(path), text).unwrap();
    }
    let program = crate::code_rule_dsl::tools::flatten(&rule).unwrap();
    let run = || super::super::run(&program, &src, None, &out, "program", Binding::Cpu, 1 << 18).unwrap();
    let findings = || {
        let mut rows: Vec<Vec<String>> = crate::code_rule_dsl::logic::plan::output::shown(&out, "violation").unwrap_or_default();
        rows.sort();
        rows
    };
    let full = || {
        full(run);
        findings()
    };
    let session = start(&base.join("session")).unwrap();
    run();
    assert_eq!(findings(), full());
    assert_eq!(findings().len(), 2, "both imports of the pair: {:?}", findings());
    for (path, text) in [("c.py", "from a import z\n"), ("a.py", "from c import x\n"), ("b.py", "x = 2\n")] {
        std::fs::write(src.join(path), text).unwrap();
        let report = run();
        assert_eq!(findings(), full(), "after editing {path}, the session's findings are a full run's");
        assert!(report.cross_strata.is_some(), "a session's run");
    }
    drop(session);
    let _ = std::fs::remove_dir_all(&base);
}

/// An insert into a recursive stratum stops at the rows that survived (decision 0090): an edge that adds no
/// reachability (`a` imports `c`, which it reached through `b`) inserts the new edge and nothing of `reach`.
/// Without the stop, the inserts walked the closure from the new edge again (9,000,000 rows on `session_costs`).
/// The rows inserted were counted by the delete-and-rederive forms, gone with 0364 stage 6c; the maintain mode adds
/// a row once, so the session's findings are checked against a full run's, with the stratum maintained.
#[test]
fn a_session_inserts_only_rows_new_against_the_survivors() {
    let base = crate::code_rule_dsl::fixtures::temp().with_extension("session-ins");
    let (src, out) = (base.join("src"), base.join("out"));
    std::fs::create_dir_all(&src).unwrap();
    let rule = base.join("reach.rerail");
    std::fs::write(
        &rule,
        r#".policy "test-import-reach" revision 1
.description "An import of a module that reaches back to its importer."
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
.decl reach(a: number, b: number) no_reach cross_file
reach(a, b) :- dep(a, b).
reach(a, c) :- reach(a, b), dep(b, c).
.violation CYC(at: node) code "CYC" "This import closes a cycle of imports."
.decl closes(ma: symbol, m: symbol) staged
closes(ma, m) :- dep_from(a, m), mod_doc(a, ma), mod_doc(b, m), reach(b, a).
CYC(i) :- impmod(i, m), docof(i, a), doc(a, _, ma), closes(ma, m).
"#,
    )
    .unwrap();
    for (path, text) in [("a.py", "from b import x\n"), ("b.py", "from c import y\n"), ("c.py", "from d import z\n"), ("d.py", "x = 1\n")] {
        std::fs::write(src.join(path), text).unwrap();
    }
    let program = crate::code_rule_dsl::tools::flatten(&rule).unwrap();
    let run = || super::super::run(&program, &src, None, &out, "program", Binding::Cpu, 1 << 18).unwrap();
    let findings = || {
        let mut rows: Vec<Vec<String>> = crate::code_rule_dsl::logic::plan::output::shown(&out, "violation").unwrap_or_default();
        rows.sort();
        rows
    };
    let session = start(&base.join("session")).unwrap();
    run();
    std::fs::write(src.join("a.py"), "from b import x\nfrom c import q\n").unwrap();
    let report = run();
    let got = findings();
    full(run);
    drop(session);
    let _ = std::fs::remove_dir_all(&base);
    assert!(maintained_of(&report).1 > 0, "the recursive stratum is maintained: {:?}", maintained_of(&report));
    assert_eq!(got, findings(), "the session's findings after the edge a -> c are a full run's");
}

/// A cross-file stratum with aggregates is maintained by its changed groups (decision 0077 §3): a module's
/// importers counted, up and down to none, give a full run's findings.
#[test]
fn a_session_maintains_a_cross_file_aggregate() {
    let ran = cross_file_aggregate();
    assert_eq!(ran.third, 0, "no stratum is derived again: {:?}", ran.again);
    assert!(ran.mode > 0);
}

/// Decision 0090 §4 (0364 R4): with no θ and no floor, every stratum an edit reaches is derived again past the
/// threshold, none maintained. Its relations' changes are what the strata above read, so the findings stay a full
/// run's: over recursion and aggregates.
#[test]
fn a_session_derives_again_the_strata_its_deltas_outgrow() {
    let ran = derive_again_with(&[("RERAIL_AGAIN_THETA", "0"), ("RERAIL_AGAIN_MIN", "0")]);
    assert!(ran.past_theta > 0, "strata derived again past θ");
    assert_eq!(ran.mode, 0, "none maintained");
}

/// §4 at a θ with no floor: in one session a stratum is derived again where an edit's delta reaches past θ of the
/// rows its changed reads hold and maintained where it reaches less, and the findings stay a full run's. (The forms'
/// pricing that once chose between them is retired with the forms, 0364.) θ is 1 here, not the default 0.25: over
/// four files every edit's delta is a quarter or more of its reads' rows (R4 measures θ over those, not the
/// stratum's kept rows), so at 0.25 none is maintained; at 1, 27 strata are derived again and 29 maintained.
#[test]
fn a_session_derives_again_past_theta_and_maintains_below_it() {
    let ran = derive_again_with(&[("RERAIL_AGAIN_MIN", "0"), ("RERAIL_AGAIN_THETA", "1")]);
    assert!(ran.past_theta > 0 && ran.mode > 0, "both: {} past θ, {} maintained", ran.past_theta, ran.mode);
}

fn derive_again_with(vars: &[(&str, &str)]) -> Ran {
    let switched = super::super::switches::set(vars);
    let run = std::panic::catch_unwind(|| {
        let mut ran = recursive_cross_file_stratum();
        let more = cross_file_aggregate();
        ran.mode += more.mode;
        ran.recursive += more.recursive;
        ran.third += more.third;
        ran.past_theta += more.past_theta;
        ran
    });
    drop(switched);
    match run {
        Ok(ran) => ran,
        Err(e) => std::panic::resume_unwind(e),
    }
}

/// Decision 0122 §2: a maintained component's first wave is driven by its inputs' changes alone; its kept rows are
/// no wave's delta. Each test below edits so that a new or rederived row has a derivation in which no atom of the
/// stratum's own relations changed, so only a seed that reads a lower stratum's change (or a rederive from
/// survivors) can find it. Each run's findings must be a full run's, and the stratum must be maintained (not
/// derived again: `RERAIL_AGAIN=off`), in both the default and `RERAIL_WAVE0=kept`.
fn wave0_case(tag: &str, rules: &str, files: &[(&str, &str)], edits: &[(&str, &str)]) {
    for mode in ["changes", "kept"] {
        let switched = super::super::switches::set(&[("RERAIL_AGAIN", "off"), ("RERAIL_WAVE0", mode)]);
        let run = std::panic::catch_unwind(|| wave0_session(&format!("{tag}-{mode}"), rules, files, edits));
        drop(switched);
        if let Err(e) = run {
            eprintln!("wave0 case {tag} failed with RERAIL_WAVE0={mode}");
            std::panic::resume_unwind(e);
        }
    }
}

fn wave0_session(tag: &str, rules: &str, files: &[(&str, &str)], edits: &[(&str, &str)]) {
    let base = crate::code_rule_dsl::fixtures::temp().with_extension(format!("session-w0-{tag}"));
    let _ = std::fs::remove_dir_all(&base);
    let (src, out) = (base.join("src"), base.join("out"));
    std::fs::create_dir_all(&src).unwrap();
    let rule = base.join("w0.rerail");
    let head = ".policy \"test-wave0\" revision 1\n.description \"A maintained stratum's first wave.\"\n.language python\n.mode steer\n.scope include \"**/*.py\"\n#include \"python/names.rerail\"\n.decl dep(a: number, b: number) cross_file\n.decl dep_from(a: doc, m: symbol)\ndep_from(a, m) :- impmod(i, m), docof(i, a).\n.decl mod_doc(d: doc, m: symbol)\nmod_doc(d, m) :- doc(d, _, m).\ndep(a, b) :- dep_from(a, m), mod_doc(b, m).\n";
    std::fs::write(&rule, format!("{head}{rules}")).unwrap();
    for (path, text) in files {
        std::fs::write(src.join(path), text).unwrap();
    }
    let program = crate::code_rule_dsl::tools::flatten(&rule).unwrap();
    let run = || super::super::run(&program, &src, None, &out, "program", Binding::Cpu, 1 << 18).unwrap();
    let findings = || {
        let mut rows: Vec<Vec<String>> = crate::code_rule_dsl::logic::plan::output::shown(&out, "violation").unwrap_or_default();
        rows.sort();
        rows
    };
    // The oracle: a run from nothing kept. A run with no session keeps its cross-file part too (in the store's frames,
    // K4, and t32 4.1's kept part) and maintains it from them, so a plain full run after the first one shares any
    // missed derivation of the mode under test. This one keeps none, and must maintain no stratum.
    let full = || {
        let switched = super::super::switches::set(&[("RERAIL_CROSS_K4", "off"), ("RERAIL_KEPT_PART", "off"), ("RERAIL_WAVE0", "kept")]);
        let report = full(run);
        drop(switched);
        assert_eq!((maintained_of(&report).0, maintained_of(&report).1), (0, 0), "{tag}: the oracle maintains nothing");
        findings()
    };
    let session = start(&base.join("session")).unwrap();
    run();
    assert_eq!(findings(), full(), "{tag}: the first run");
    let mut recursive = 0;
    let mut counts = std::collections::BTreeSet::new();
    counts.insert(findings().len());
    for (path, text) in edits {
        std::fs::write(src.join(path), text).unwrap();
        let report = run();
        let got = findings();
        assert_eq!(got, full(), "{tag}: after editing {path}, the session's findings are a full run's");
        eprintln!("{tag} {path}: {:?} strata run, {:?} maintained; {} findings {got:?}", report.cross_strata, maintained_of(&report), got.len());
        recursive += maintained_of(&report).1;
        counts.insert(got.len());
    }
    drop(session);
    let _ = std::fs::remove_dir_all(&base);
    assert!(recursive > 0, "{tag}: the recursive stratum is maintained from deltas");
    assert!(counts.len() > 1, "{tag}: the edits change how many findings there are: {counts:?}");
}

/// An aggregate inside a recursive stratum (maintained by delete-and-rederive): an edit raises a module's importers
/// from one to two, so a kept `reach(a, b)` with an unchanged `dep(b, c)` now derives `reach(a, c)`. Only the insert
/// rule seeded by the changed group (`reach__grp…`) finds it.
#[test]
fn wave0_an_aggregate_inside_recursion() {
    wave0_case(
        "agg",
        ".decl reach(a: number, b: number) cross_file\nreach(a, b) :- dep(a, b).\nreach(a, c) :- reach(a, b), dep(b, c), n = count : { dep(_, b) }, n >= 2.\n.violation FAR(at: node) code \"FAR\" \"A module that reaches one it does not import.\"\n.decl far_mod(ma: symbol) cross_file staged\nfar_mod(ma) :- reach(a, c), !dep(a, c), mod_doc(a, ma).\nFAR(i) :- impmod(i, _), docof(i, a), doc(a, _, ma), far_mod(ma).\n",
        &[("a.py", "from b import x\n"), ("b.py", "from c import y\n"), ("c.py", "from d import z\n"), ("d.py", "x = 1\n"), ("e.py", "x = 1\n")],
        &[("e.py", "from b import q\n"), ("e.py", "x = 2\n"), ("e.py", "from b import q\n")],
    );
}

/// A negation inside recursion: a module stops being blocked (it drops its import of `stop`), so `reach` may pass
/// through it again; the rows past it are derived from kept rows and the negation's loss (`blocked__minus`) alone.
#[test]
fn wave0_a_negation_gain_inside_recursion() {
    wave0_case(
        "neg",
        ".decl blocked(b: number) cross_file\nblocked(b) :- dep(b, s), mod_doc(s, \"stop\").\n.decl reach(a: number, b: number) cross_file\nreach(a, b) :- dep(a, b), !blocked(b).\nreach(a, c) :- reach(a, b), dep(b, c), !blocked(c).\n.violation FAR(at: node) code \"FAR\" \"A module that reaches one it does not import.\"\n.decl far_mod(ma: symbol) cross_file staged\nfar_mod(ma) :- reach(a, c), !dep(a, c), mod_doc(a, ma).\nFAR(i) :- impmod(i, _), docof(i, a), doc(a, _, ma), far_mod(ma).\n",
        &[("a.py", "from b import x\n"), ("b.py", "from c import y\n"), ("c.py", "from stop import q\nfrom d import z\n"), ("d.py", "from e import w\n"), ("e.py", "x = 1\n"), ("stop.py", "q = 1\n")],
        &[("c.py", "from d import z\n"), ("c.py", "from stop import q\nfrom d import z\n"), ("c.py", "from d import z\n")],
    );
}

/// A diamond: `a` reaches `d` and `e` through `b` and through `c`. Dropping `a`'s import of `b` over-deletes them, and
/// they must be derived again from the survivors (through `c`) alone; then dropping `c`'s import of `d` deletes them.
#[test]
fn wave0_a_row_derived_again_from_survivors() {
    wave0_case(
        "diamond",
        ".decl reach(a: number, b: number) no_reach cross_file\nreach(a, b) :- dep(a, b).\nreach(a, c) :- reach(a, b), dep(b, c).\n.violation FAR(at: node) code \"FAR\" \"A module that reaches one it does not import.\"\n.decl far_mod(ma: symbol) cross_file staged\nfar_mod(ma) :- reach(a, c), !dep(a, c), mod_doc(a, ma).\nFAR(i) :- impmod(i, _), docof(i, a), doc(a, _, ma), far_mod(ma).\n",
        &[("a.py", "from b import x\nfrom c import y\n"), ("b.py", "from d import z\n"), ("c.py", "from d import z\n"), ("d.py", "from e import w\n"), ("e.py", "x = 1\n")],
        &[("a.py", "from c import y\n"), ("c.py", "x = 2\n"), ("c.py", "from d import z\n"), ("a.py", "from b import x\nfrom c import y\n")],
    );
}

/// An edit that kills more than an eighth of `reach`'s kept rows: the relation starts compacted (its rows copied
/// less the dead), not in place, and its first wave is still driven by the changes alone.
#[test]
fn wave0_a_compacted_start() {
    let chain: Vec<(String, String)> = (0..12).map(|k| (format!("m{k}.py"), if k < 11 { format!("from m{} import x\n", k + 1) } else { "x = 1\n".to_owned() })).collect();
    let files: Vec<(&str, &str)> = chain.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
    wave0_case(
        "compact",
        ".decl reach(a: number, b: number) no_reach cross_file\nreach(a, b) :- dep(a, b).\nreach(a, c) :- reach(a, b), dep(b, c).\n.violation FAR(at: node) code \"FAR\" \"A module that reaches one it does not import.\"\n.decl far_mod(ma: symbol) cross_file staged\nfar_mod(ma) :- reach(a, c), !dep(a, c), mod_doc(a, ma).\nFAR(i) :- impmod(i, _), docof(i, a), doc(a, _, ma), far_mod(ma).\n",
        &files,
        &[("m2.py", "x = 2\n"), ("m2.py", "from m3 import x\n")],
    );
}

fn cross_file_aggregate() -> Ran {
    let base = crate::code_rule_dsl::fixtures::temp().with_extension("session-count");
    let (src, out) = (base.join("src"), base.join("out"));
    std::fs::create_dir_all(&src).unwrap();
    let rule = base.join("hub.rerail");
    std::fs::write(
        &rule,
        r#".policy "test-import-hub" revision 1
.description "An import of a module two files import, and an import of a module that imports nothing."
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
.decl fan(b: number, n: number) cross_file
fan(b, n) :- mod_doc(b, _), n = count : { dep(_, b) }.
.decl leaf(b: number) cross_file
leaf(b) :- mod_doc(b, _), count : { dep(b, _) } = 0.
.violation HUB(at: node) code "HUB" "An import of a module two or more files import."
.decl fan_mod(m: symbol, n: number) staged
fan_mod(m, n) :- fan(b, n), mod_doc(b, m).
HUB(i) :- impmod(i, m), fan_mod(m, n), n >= 2.
.violation LEAF(at: node) code "LEAF" "An import of a module that imports nothing."
.decl leaf_mod(m: symbol) staged
leaf_mod(m) :- leaf(b), mod_doc(b, m).
LEAF(i) :- impmod(i, m), leaf_mod(m).
"#,
    )
    .unwrap();
    for (path, text) in [("a.py", "from c import x\n"), ("b.py", "from c import y\n"), ("c.py", "from d import z\n"), ("d.py", "x = 1\n")] {
        std::fs::write(src.join(path), text).unwrap();
    }
    let program = crate::code_rule_dsl::tools::flatten(&rule).unwrap();
    let run = || super::super::run(&program, &src, None, &out, "program", Binding::Cpu, 1 << 18).unwrap();
    let findings = || {
        let mut rows: Vec<Vec<String>> = crate::code_rule_dsl::logic::plan::output::shown(&out, "violation").unwrap_or_default();
        rows.sort();
        rows
    };
    let full = || {
        full(run);
        findings()
    };
    let session = start(&base.join("session")).unwrap();
    run();
    assert_eq!(findings(), full());
    assert!(findings().iter().any(|r| r.iter().any(|v| v.contains("HUB"))) && findings().iter().any(|r| r.iter().any(|v| v.contains("LEAF"))), "{:?}", findings());
    let edits: [(&str, &str); 4] = [
        ("b.py", "x = 2\n"),
        ("d.py", "from a import w\n"),
        ("b.py", "from c import y\nfrom d import q\n"),
        ("d.py", "x = 1\n"),
    ];
    let mut ran = Ran::default();
    for (path, text) in edits {
        std::fs::write(src.join(path), text).unwrap();
        let report = run();
        let got = findings();
        assert_eq!(got, full(), "after editing {path}, the session's findings are a full run's");
        eprintln!("{path}: {:?} strata run, {:?} maintained (recursive, derived again); {} findings", report.cross_strata, maintained_of(&report), got.len());
        ran.add(&report);
    }
    drop(session);
    let _ = std::fs::remove_dir_all(&base);
    ran
}

/// A negation with a wildcard, `!dep(a, _)`, over a relation that loses one of two rows: the negation still fails
/// (spike O125). Delete-and-rederive's insert rule must test it over the new rows, not take the lost row for it.
#[test]
fn a_session_keeps_a_negation_that_still_fails() {
    let base = crate::code_rule_dsl::fixtures::temp().with_extension("session-lone");
    let (src, out) = (base.join("src"), base.join("out"));
    std::fs::create_dir_all(&src).unwrap();
    let rule = base.join("lone.rerail");
    std::fs::write(
        &rule,
        r#".policy "test-unresolved-import" revision 1
.description "An import of no file, in a file that imports none."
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
.violation LONE(at: node) code "LONE" "An import of no file, in a file that imports none."
.decl importer(ma: symbol) staged
importer(ma) :- dep(a, _), mod_doc(a, ma).
LONE(i) :- impmod(i, m), docof(i, a), doc(a, _, ma), !importer(ma).
"#,
    )
    .unwrap();
    for (path, text) in [("a.py", "from b import x\nfrom c import y\nfrom zz import z\n"), ("b.py", "x = 1\n"), ("c.py", "y = 2\n"), ("d.py", "from zz import z\n")] {
        std::fs::write(src.join(path), text).unwrap();
    }
    let program = crate::code_rule_dsl::tools::flatten(&rule).unwrap();
    let run = || super::super::run(&program, &src, None, &out, "program", Binding::Cpu, 1 << 18).unwrap();
    let findings = || {
        let mut rows: Vec<Vec<String>> = crate::code_rule_dsl::logic::plan::output::shown(&out, "violation").unwrap_or_default();
        rows.sort();
        rows
    };
    let full = || {
        full(run);
        findings()
    };
    let session = start(&base.join("session")).unwrap();
    run();
    assert_eq!(findings(), full());
    let mut maintained = 0;
    for (path, text) in [("a.py", "from c import y\nfrom zz import z\n"), ("a.py", "from zz import z\n"), ("a.py", "from b import x\nfrom zz import z\n")] {
        std::fs::write(src.join(path), text).unwrap();
        let report = run();
        assert_eq!(findings(), full(), "after editing {path} to {text:?}, the session's findings are a full run's");
        maintained += maintained_of(&report).0;
    }
    assert!(maintained > 0, "the negation's stratum is maintained");
    drop(session);
    let _ = std::fs::remove_dir_all(&base);
}

/// Where a session's run spends its CPU (decision 0090, step 1): each linear cost's span, for a one-file edit
/// over `RERAIL_SESSION_COST_FILES` modules (default 400) in an import chain, with reachability and counts.
/// A measurement, not a check: `cargo test … session_costs -- --ignored --nocapture`.
#[test]
#[ignore]
fn session_costs() {
    let n: usize = std::env::var("RERAIL_SESSION_COST_FILES").ok().and_then(|v| v.parse().ok()).unwrap_or(400);
    let base = crate::code_rule_dsl::fixtures::temp().with_extension("session-costs");
    let (src, out) = (base.join("src"), base.join("out"));
    std::fs::create_dir_all(&src).unwrap();
    let rule = base.join("costs.rerail");
    std::fs::write(
        &rule,
        r#".policy "test-session-costs" revision 1
.description "Imports that close a cycle, and imports of modules many files import."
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
.decl reach(a: number, b: number) cross_file
reach(a, b) :- dep(a, b).
reach(a, c) :- reach(a, b), dep(b, c).
.decl fan(b: number, n: number) cross_file
fan(b, n) :- mod_doc(b, _), n = count : { dep(_, b) }.
.violation CYC(at: node) code "CYC" "An import that closes a cycle."
.decl closes(ma: symbol, m: symbol) staged
closes(ma, m) :- dep_from(a, m), mod_doc(a, ma), mod_doc(b, m), reach(b, a).
CYC(i) :- impmod(i, m), docof(i, a), doc(a, _, ma), closes(ma, m).
.violation HUB(at: node) code "HUB" "An import of a module four or more files import."
.decl fan_mod(m: symbol, n: number) staged
fan_mod(m, n) :- fan(b, n), mod_doc(b, m).
HUB(i) :- impmod(i, m), fan_mod(m, k), k >= 4.
"#,
    )
    .unwrap();
    // Module i imports i+1 and i/7: a chain, with hubs, so reach is quadratic in a window only.
    let module = |i: usize, extra: &str| format!("from m{} import x\nfrom m{} import y\n{extra}def f{i}(a):\n    return a\n", (i + 1) % (n + 1), i / 7);
    for i in 0..n {
        std::fs::write(src.join(format!("m{i}.py")), module(i, "")).unwrap();
    }
    let program = crate::code_rule_dsl::tools::flatten(&rule).unwrap();
    let run = || super::super::run(&program, &src, None, &out, "program", Binding::Cpu, 1 << 18).unwrap();
    let _run = crate::code_rule_dsl::logic::run::scope(crate::code_rule_dsl::logic::native::width::Settings::from_env);
    crate::code_rule_dsl::logic::profile::set(true);
    let show = |what: &str, report: &super::super::Report| {
        let spans = crate::code_rule_dsl::logic::profile::spans();
        let cross: f64 = spans.iter().filter(|(p, _)| p.ends_with("/cross") || p.as_str() == "cross").map(|(_, t)| t.total).sum();
        eprintln!("{what}: strata {:?}, maintained {:?}; cross {cross:.3} s CPU", report.cross_strata, maintained_of(report));
        for (path, t) in spans.iter().filter(|(p, _)| p.split_once("session/").is_some_and(|(_, rest)| !rest.contains('/'))) {
            eprintln!("    {:>7.3} s  {path}", t.total);
        }
        // The costliest strata, and their parts: loading inputs and indexes, and the joins.
        let mut strata: Vec<(&String, f64)> = spans.iter().filter(|(p, _)| p.contains("session/plan and evaluate/stratum ") && p.matches('/').count() == 3).map(|(p, t)| (p, t.total)).collect();
        strata.sort_by(|a, b| b.1.total_cmp(&a.1));
        // `RERAIL_SESSION_COST_SPANS`: every span of the session's run past 0.1 s, at any depth.
        if std::env::var_os("RERAIL_SESSION_COST_SPANS").is_some() {
            for (path, t) in spans.iter().filter(|(p, t)| p.contains("session/") && t.total > 0.1) {
                eprintln!("    {:>7.3} s  {}", t.total, path.split_once("session/").map_or(path.as_str(), |(_, r)| r));
            }
        }
        for (path, total) in strata.into_iter().take(12) {
            let part = |name: &str| spans.get(&format!("{path}/native/{name}")).map_or(0.0, |t| t.total);
            eprintln!("    {total:>7.3} s  {}: open {:.3} s, joins {:.3} s", path.rsplit('/').next().unwrap_or(""), part("engine open (load inputs, build indexes)"), part("engine run (joins)"));
        }
    };
    let session = start(&base.join("session")).unwrap();
    let r = run();
    show("first run", &r);
    for (k, (i, extra)) in [(n / 2, "z = 1\n"), (n / 3, "from m0 import q\n"), (n / 2, "")].into_iter().enumerate() {
        std::fs::write(src.join(format!("m{i}.py")), module(i, extra)).unwrap();
        let r = run();
        show(&format!("edit {k} (m{i})"), &r);
    }
    drop(session);
    let r = run();
    show("cold run, no session", &r);
    crate::code_rule_dsl::logic::profile::set(false);
    let _ = std::fs::remove_dir_all(&base);
}

/// The reach index in a session (decision 0119): after each edit, closing or breaking a cycle, joining two import
/// components or splitting them, the session's findings are a full run's.
#[test]
fn a_session_derives_the_reach_index_again_when_cycles_and_connections_change() {
    use super::super::tests::{REACH_EDITS, REACH_RULE, REACH_START};
    let base = crate::code_rule_dsl::fixtures::temp().with_extension("session-reach-index");
    let _ = std::fs::remove_dir_all(&base);
    let (src, out) = (base.join("src"), base.join("out"));
    std::fs::create_dir_all(&src).unwrap();
    for (path, text) in REACH_START {
        std::fs::write(src.join(path), text).unwrap();
    }
    let rule = base.join("reach.rerail");
    std::fs::write(&rule, REACH_RULE).unwrap();
    let program = crate::code_rule_dsl::tools::flatten(&rule).unwrap();
    let run = || super::super::run(&program, &src, None, &out, "program", Binding::Cpu, 1 << 18).unwrap();
    let findings = || {
        let mut rows: Vec<Vec<String>> = crate::code_rule_dsl::logic::plan::output::shown(&out, "violation").unwrap_or_default();
        rows.sort();
        rows
    };
    let full = || {
        full(run);
        findings()
    };
    let session = start(&base.join("session")).unwrap();
    run();
    assert_eq!(findings(), full());
    for (path, text, what) in REACH_EDITS {
        std::fs::write(src.join(path), text).unwrap();
        run();
        let got = findings();
        assert_eq!(got, full(), "after editing {path} ({what}), the session's findings are a full run's");
        // An unchanged run after the edit reads the same.
        run();
        assert_eq!(findings(), got, "an unchanged run after editing {path} ({what})");
    }
    drop(session);
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn cache_boundary_edits_explain_the_current_snapshot() {
    use crate::code_rule_dsl::logic::{plan::corpus, profile, rr};
    use std::fs;
    let work = tempfile::tempdir().unwrap();
    let root = work.path().join("files");
    fs::create_dir(&root).unwrap();
    fs::write(root.join("input.py"), "x = 1\n").unwrap();
    let rule = work.path().join("join.rerail");
    let mut src = String::from(".decl doc(d:number, path:symbol, module:symbol)\n.input doc\n\
        .decl lhs(a:number,k:number)\n.decl rhs(b:number,k:number)\n.decl wide(a:number,b:number)\n\
        .decl lefts(a:number)\n.decl rights(b:number)\n.output lefts, rights\n\
        wide(a,b) :- lhs(a,k), rhs(b,k).\nlefts(a) :- wide(a,_).\nrights(b) :- wide(_,b).\n\
        .decl extra()\nextra() :- doc(_, \"extra.py\", _).\nlhs(64,0) :- extra().\n");
    for i in 0..64 { src.push_str(&format!("lhs({i},0). rhs({i},0).\n")); }
    // Only the first lefts clause reads wide. Its explanation must point to that clause.
    src.push_str("lefts(a) :- lhs(a,999).\n");
    fs::write(&rule, &src).unwrap();
    let program = rr::parse_version(&src).unwrap();
    let _store = corpus::use_store(work.path().join("store.sqlite"));
    let _session = corpus::session::start(&work.path().join("session")).unwrap();
    struct Profiling(bool);
    impl Drop for Profiling { fn drop(&mut self) { profile::set(self.0); } }
    let _profiling = Profiling(profile::on());
    profile::set(true);
    let _sources = rr::profile_join_sources(&[&rule]);
    // The runs' profiles are the run's (decision 0441): one run under way here holds them for the report.
    let _run = crate::code_rule_dsl::logic::run::scope(crate::code_rule_dsl::logic::native::width::Settings::from_env);
    // The deferred joins are off by default (decision 0488): this test is of them.
    let _deferred = profile::bind(corpus::preparation::DeferredJoins(Some("auto")));
    let run = |out: &std::path::Path| {
        corpus::run_read(&program, &root, out, "program", Binding::Cpu, 4096,
            &Default::default(), &serde_json::Value::Null).unwrap();
        ["lefts", "rights"].map(|name| {
            let mut rows = crate::code_rule_dsl::logic::plan::output::shown(out, name).unwrap();
            rows.sort();
            rows
        })
    };
    for (i, expected_pairs) in [4096, 0, 4096].into_iter().enumerate() {
        match i {
            1 => fs::write(root.join("extra.py"), "extra = 1\n").unwrap(),
            2 => fs::remove_file(root.join("extra.py")).unwrap(),
            _ => {}
        }
        let actual = run(&work.path().join("out"));
        let mut report = String::new();
        profile::author_joins::render(&mut report, &profile::merged());
        assert!(report.contains("join.rerail:9)"), "snapshot {i}: {report}");
        assert!(report.contains("Cache limit 4096 pair witnesses"), "{report}");
        assert!(report.contains(&format!("Observed {expected_pairs} cached pairs"))
            || (expected_pairs == 0 && report.contains("empty cache guard allows zero cached pairs")), "snapshot {i}: {report}");
        assert!(report.contains(if expected_pairs == 0 { "joined the factors directly" } else { "used the pair cache" }), "snapshot {i}: {report}");
        assert!(report.contains("Reader lefts") && report.contains("join.rerail:10)"), "{report}");
        let fresh = corpus::session::full(|| {
            let _fresh = corpus::use_store(work.path().join(format!("fresh-{i}.sqlite")));
            run(&work.path().join(format!("fresh-out-{i}")))
        });
        assert_eq!(actual, fresh);
        for (rows, size) in actual.iter().zip([64 + usize::from(i == 1), 64]) {
            let mut expected: Vec<_> = (0..size).map(|n| vec![n.to_string()]).collect();
            expected.sort();
            assert_eq!(*rows, expected);
        }
    }
}

/// 0597 rung 2.11: a pass runs only on what changed in its inputs (rule 7, 0563 B). In a session, an edit that changes
/// no root and no relation the context reads `.from` (b.py's own line) changes no input of the context, so none of its
/// cross strata runs. Renaming the class the annotation names (a.py's `Foo`, the annotation's text unchanged) changes
/// what the context reads `.from` its host (`defined`, a.py's classes: a per-file relation, one document's, decision
/// 0729 rule 2), so a.py's entry is made again, and the row goes: the cross part sees the context's located rows
/// change. Each run's rows are a full run's.
#[test]
fn a_contexts_strata_run_only_on_changes_to_its_roots_and_reads() {
    contexts_strata_run_only_on_changes(("defined(x: symbol)", "defined(x)", "", "defined(x)"), "session-context");
}

/// The same with the context's read of its host a staged relation (`defined` `cross_file staged`, decision 0729 rule
/// 4): every file's classes, made by its stage before the program. Renaming the class makes the stage's rows again,
/// and the row goes, in the session and in a full run on the same store.
#[test]
fn a_contexts_staged_read_is_made_again_on_an_edit() {
    contexts_strata_run_only_on_changes(("defined(d: doc, x: symbol) cross_file staged", "defined(d, x)", ", docof(c, d)", "defined(_, x)"), "session-context-staged");
}

/// `a_contexts_strata_run_only_on_changes_to_its_roots_and_reads` with `defined` declared as `decl.0`, made as `decl.1`
/// (its document `d`, by `decl.2`) and read as `decl.3`: staged, it names its document (decision 0729, RR326).
fn contexts_strata_run_only_on_changes(decl: (&str, &str, &str, &str), name: &str) {
    let (decl, head, its_doc, read) = decl;
    let base = crate::code_rule_dsl::fixtures::temp().with_extension(name);
    let (src, out) = (base.join("src"), base.join("out"));
    std::fs::create_dir_all(&src).unwrap();
    let rule = base.join("context.rerail");
    std::fs::write(
        &rule,
        format!(
            r#".policy "test-context" revision 1
.language python
.mode steer
.scope include "**/*.py"
#include "python/ast.rerail"
.decl {decl}
{head} :- kind(c, "class_definition"), field(c, "name", n), text(n, x){its_doc}.
.decl quoted_root(r: node)
quoted_root(r) :- string_annotation(s), parsed(s, "annotation", r).
.decl resolved(x: symbol)
resolved(x) :- kind(i, "identifier"), text(i, x), {read}.
.decl quoted_resolved(x: symbol)
quoted_resolved(x) :- res(x).
.output quoted_resolved
.context quoted of python roots quoted_root exports resolved
.from python defined for quoted
.from quoted resolved as res
"#
        ),
    )
    .unwrap();
    std::fs::write(src.join("a.py"), "class Foo: ...\nx: \"Foo\" = 1\n").unwrap();
    std::fs::write(src.join("b.py"), "y = 1\n").unwrap();
    let program = crate::code_rule_dsl::tools::flatten(&rule).unwrap();
    let run = || super::super::run(&program, &src, None, &out, "program", Binding::Cpu, 1 << 18).unwrap();
    let rows = || {
        let mut rows: Vec<Vec<String>> = crate::code_rule_dsl::logic::plan::output::shown(&out, "quoted_resolved").unwrap_or_default();
        rows.sort();
        rows
    };
    let full = || {
        full(run);
        rows()
    };
    let session = start(&base.join("session")).unwrap();
    run();
    assert_eq!(rows(), [["Foo"]]);
    std::fs::write(src.join("b.py"), "y = 2\n").unwrap();
    let report = run();
    assert_eq!(rows(), full(), "the session's rows are a full run's");
    let defined = |c: &str| c == "defined_at" || c.ends_with("__defined");
    assert!(!report.cross_changed.iter().any(|c| c.contains("rr_pass_quoted") || defined(c)), "no input of the context changed: {:?}", report.cross_changed);
    std::fs::write(src.join("a.py"), "class Bar: ...\nx: \"Foo\" = 1\n").unwrap();
    let report = run();
    assert_eq!(rows(), full(), "the session's rows are a full run's");
    assert!(rows().is_empty(), "Foo names no class now: {:?}", rows());
    assert!(report.cross_changed.iter().any(|c| c == "quoted_resolved_at" || c == "quoted_resolved_rr_dk"), "the context's rows changed: {:?}", report.cross_changed);
    drop(session);
    let _ = std::fs::remove_dir_all(&base);
}

/// A session's run with nothing changed derives no stratum again, nor does one whose edit reaches only some: a stratum
/// no changed read reaches is placed as it was, kept or not (a view's, a fact relation's), and made only for a
/// stratum that runs and reads it. Before, every such stratum whose rows were not kept was derived again on every run
/// (`NOT_KEPT`), warm or not.
#[test]
fn a_session_derives_nothing_again_that_no_change_reaches() {
    let base = crate::code_rule_dsl::fixtures::temp().with_extension("session-not-kept");
    let _ = std::fs::remove_dir_all(&base);
    let (src, out) = (base.join("src"), base.join("out"));
    std::fs::create_dir_all(&src).unwrap();
    let rule = base.join("cycle.rerail");
    std::fs::write(
        &rule,
        r#".policy "test-import-cycle-quiet" revision 1
.description "An import that closes a cycle of imports."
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
.decl reach(a: number, b: number) no_reach cross_file
reach(a, b) :- dep(a, b).
reach(a, c) :- reach(a, b), dep(b, c).
.violation CYC(at: node) code "CYC" "This import closes a cycle of imports."
.decl closes(ma: symbol, m: symbol) staged
closes(ma, m) :- dep_from(a, m), mod_doc(a, ma), mod_doc(b, m), reach(b, a).
CYC(i) :- impmod(i, m), docof(i, a), doc(a, _, ma), closes(ma, m).
.decl defines(d: doc)
defines(d) :- kind(n, "function_definition"), docof(n, d).
.decl imports_definer(a: number, m: symbol) cross_file   // a imports m, a module that defines a function (decision 0677)
imports_definer(a, m) :- dep_from(a, m), mod_doc(b, m), defines(b).
.violation SHADOW(at: node) code "SHADOW" "A module that defines a function imports one that does too."
.decl shadows(ma: symbol, m: symbol) staged
shadows(ma, m) :- imports_definer(a, m), mod_doc(a, ma).
SHADOW(i) :- impmod(i, m), docof(i, a), doc(a, _, ma), shadows(ma, m), defines(a).
"#,
    )
    .unwrap();
    for (path, text) in [("a.py", "from b import x\ndef f():\n    pass\n"), ("b.py", "from c import y\ndef g():\n    pass\n"), ("c.py", "from a import z\n"), ("d.py", "x = 1\n")] {
        std::fs::write(src.join(path), text).unwrap();
    }
    let program = crate::code_rule_dsl::tools::flatten(&rule).unwrap();
    let run = || super::super::run(&program, &src, None, &out, "program", Binding::Cpu, 1 << 18).unwrap();
    let session = start(&base.join("session")).unwrap();
    let first = run();
    let findings = |r: &super::super::Report| (r.rows.get("CYC").copied(), r.rows.get("SHADOW").copied());
    let unchanged = run();
    std::fs::write(src.join("d.py"), "x = 2\n").unwrap();
    let edited = run();
    drop(session);
    let _ = std::fs::remove_dir_all(&base);
    assert_eq!((findings(&unchanged), findings(&edited)), (findings(&first), findings(&first)), "a full run's findings");
    assert!(again_of(&unchanged).is_empty(), "nothing changed, nothing derived again: {:?}", again_of(&unchanged));
    assert!(again_of(&edited).is_empty(), "an edit that reaches no import derives nothing again: {:?}", again_of(&edited));
}

/// A session's phase runs make the exports its readers read in this check and the one before: an export no reader read
/// since (its rule turned off) is no longer made, and another session keeps its own. A batch is a check of its own
/// (a command's `run-policies`), but a check's batches (a `runRr` request's option groups, `check`) are one check:
/// its first group's exports are still made for its third.
#[test]
fn a_phases_exports_are_those_its_readers_read_since_the_last_check() {
    let base = crate::code_rule_dsl::fixtures::temp().with_extension("session-phase-exports");
    let set = |names: &[&str]| names.iter().map(|n| (*n).to_owned()).collect::<std::collections::BTreeSet<String>>();
    let phase = [7; 32];
    let session = start(&base.join("session")).unwrap();
    batch_begins();
    assert_eq!(phase_exports(phase, &set(&["def"])), set(&["def"]));
    assert_eq!(phase_exports(phase, &set(&["tagged"])), set(&["def", "tagged"]), "a batch's readers' exports together");
    batch_begins();
    assert_eq!(phase_exports(phase, &set(&["def"])), set(&["def", "tagged"]), "the last batch's readers' too");
    batch_begins();
    assert_eq!(phase_exports(phase, &set(&["def"])), set(&["def"]), "`tagged`, read by no reader since, is gone");
    // Two checks of three option groups each: the groups read `a`, `b` and `c`, and the second check's every group runs
    // the phase with all three, as the first check's last group did (`def`, read by neither, is gone).
    for round in 0..2 {
        let _check = check();
        let mut made = Vec::new();
        for export in ["a", "b", "c"] {
            batch_begins();
            made.push(phase_exports(phase, &set(&[export])));
        }
        if round == 1 {
            assert!(made.iter().all(|m| *m == set(&["a", "b", "c"])), "a check's groups, one export set: {made:?}");
        }
    }
    let other = start(&base.join("other")).unwrap();
    assert_eq!(phase_exports(phase, &set(&["tagged"])), set(&["tagged"]), "another session's are its own");
    drop(other);
    drop(session);
    assert_eq!(phase_exports(phase, &set(&["tagged"])), set(&["tagged"]), "no session: the reader's alone");
    let _ = std::fs::remove_dir_all(&base);
}
