//! Callable per-file relations in a corpus run (the "Callable Per-file Relations" page's spike, its corpus layer):
//! the cross part asks for a callable relation by its bound columns, and each ask is answered in the file it names,
//! over that file's relations held where its chunk made them, or where its memo entry kept them.

use std::path::Path;

/// Two functions that touch a name in common (`same_globals`, callable), compared only where one function calls both
/// (`runs_in`, cross-file). `touches` and `calls_in` are each file's.
const PROGRAM: &str = r#"
.decl node(d: doc, n: node, kind: symbol, start: number, end: number)
.decl field(p: node, f: symbol, c: node)
.decl text(n: node, s: symbol)
.input node, field, text
.decl fname(d: doc, f: node, s: symbol)
fname(d, f, s) :- node(d, f, "function_definition", _, _), field(f, "name", x), text(x, s).
.decl touches(d: doc, g: symbol, v: symbol)
touches(d, g, v) :- fname(d, f, g), node(d, f, _, fs, fe), node(d, i, "identifier", s, e), fs < s, e <= fe, text(i, v).
.decl calls_in(d: doc, b: symbol, g: symbol)
calls_in(d, b, g) :- fname(d, f, b), node(d, f, _, fs, fe), node(d, c, "call", s, e), fs < s, e <= fe, field(c, "function", x), text(x, g).
.decl runs_in(b: symbol, d: doc, g: symbol) cross_file   // calls made together: a corpus's question (decision 0652)
runs_in(b, d, g) :- calls_in(d, b, g).
.decl same_globals(d: doc, f: symbol, g: symbol, v: symbol)
.callable same_globals bbbf
same_globals(d, f, g, v) :- touches(d, f, v), touches(d, g, v), f != g.
.decl unsafe_pair(b: symbol, f: symbol, g: symbol, v: symbol) cross_file
unsafe_pair(b, f, g, v) :- runs_in(b, d, f), runs_in(b, d, g), same_globals(d, f, g, v).
.output unsafe_pair
"#;

const A: &str = "x = 0\ndef f0():\n    return x\ndef f2():\n    return x + 1\ndef f4():\n    return 2\ndef run():\n    f0()\n    f2()\n    f4()\n";
const B: &str = "y = 0\ndef f1():\n    return y\ndef f3():\n    return 3\ndef go():\n    f1()\n    f3()\n    f0()\n";
const C: &str = "def lone():\n    return x\ndef h():\n    return x\n";

fn corpus(tag: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension(tag);
    std::fs::create_dir_all(&dir).unwrap();
    for (name, text) in files {
        std::fs::write(dir.join(name), text).unwrap();
    }
    dir
}

fn findings(program: &str, dir: &Path) -> Vec<Vec<String>> {
    let out = dir.join("out");
    crate::code_rule_dsl::logic::plan::corpus::run(program, dir, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap_or_else(|e| panic!("{e}"));
    crate::code_rule_dsl::logic::plan::output::shown(&out, "unsafe_pair").unwrap()
}

/// The decisions of `topics` in the profile report a run wrote to `dir`: a topic's line, then a `- ` line for each
/// run that decided it (the program's, and its phases').
fn decided(dir: &Path, topics: &[&str]) -> Vec<String> {
    let text = std::fs::read_to_string(dir.join("profile.txt")).unwrap_or_default();
    let mut out = Vec::new();
    let mut topic: Option<&str> = None;
    for line in text.lines() {
        match line.strip_prefix("  - ") {
            Some(text) => {
                if let Some(t) = topic {
                    out.push(format!("{t} {text}"));
                }
            }
            None => topic = topics.iter().any(|t| line.starts_with(t)).then_some(line),
        }
    }
    out
}

/// `PROGRAM` keyed by name, not by file: `qsame` is asked by two functions' qualified names (`d:f`, their document's
/// number and name), and its asks are routed by `qhome`, which reads the file off the first (before `:`), as a
/// language's library reads a name's home off it. No column of `qsame` names a document (what it reads does: a file's
/// held rows are kept by it).
const ROUTED: &str = r#"
.decl node(d: doc, n: node, kind: symbol, start: number, end: number)
.decl field(p: node, f: symbol, c: node)
.decl text(n: node, s: symbol)
.input node, field, text
.decl fname(d: doc, f: node, s: symbol)
fname(d, f, s) :- node(d, f, "function_definition", _, _), field(f, "name", x), text(x, s).
.decl touches(d: doc, g: symbol, v: symbol)
touches(d, g, v) :- fname(d, f, g), node(d, f, _, fs, fe), node(d, i, "identifier", s, e), fs < s, e <= fe, text(i, v).
.decl calls_in(d: doc, b: symbol, g: symbol)
calls_in(d, b, g) :- fname(d, f, b), node(d, f, _, fs, fe), node(d, c, "call", s, e), fs < s, e <= fe, field(c, "function", x), text(x, g).
.decl runs_in(b: symbol, d: doc, g: symbol) cross_file
runs_in(b, d, g) :- calls_in(d, b, g).
.decl qtouch(d: doc, q: symbol, v: symbol)
qtouch(d, q, v) :- touches(d, f, v), q = cat(to_string(d), ":", f).
.decl qhome__ask(q: symbol)
.decl qhome(q: symbol, d: number) cross_file   // every file's path: a router reads them all
qhome(q, d) :- qhome__ask(q), match("(?<x>[0-9]+):.*", q), d = to_number(x).
.decl qsame(f: symbol, g: symbol, v: symbol)
.callable qsame bbf by qhome
qsame(f, g, v) :- qtouch(d, f, v), qtouch(d, g, v), f != g.
.decl unsafe_pair(b: symbol, f: symbol, g: symbol, v: symbol) cross_file
unsafe_pair(b, f, g, v) :- runs_in(b, d, f), runs_in(b, d, g), qf = cat(to_string(d), ":", f), qg = cat(to_string(d), ":", g), qsame(qf, qg, v).
.output unsafe_pair
"#;

/// `program` with each `(from, to)` written in, each found: a callable made whole (`whole_qsame`).
fn rewritten(program: &str, edits: &[(&str, &str)]) -> String {
    edits.iter().fold(program.to_owned(), |p, (from, to)| {
        assert!(p.contains(from), "{from:?} not in the program");
        p.replace(from, to)
    })
}

/// `qsame` made whole: a relation of names each file's rows make, which the cross part reads (decision 0729, staged).
/// Made per document, it names its document (RR326), and its reader reads every file's rows (`_`).
fn whole_qsame(program: &str) -> String {
    rewritten(program, &[
        (".decl qsame(f: symbol, g: symbol, v: symbol)\n.callable qsame bbf by qhome\n", ".decl qsame(f: symbol, g: symbol, v: symbol, d: doc) staged\n"),
        ("qsame(f, g, v) :- qtouch(d, f, v)", "qsame(f, g, v, d) :- qtouch(d, f, v)"),
        ("qsame(qf, qg, v).", "qsame(qf, qg, v, _)."),
    ])
}

/// The program with `same_globals` made whole, as it was before it was callable.
fn whole() -> String {
    PROGRAM.replace(".callable same_globals bbbf\n", "")
}

/// A callable relation is answered in its readers' join: the corpus run's findings are those of the relation made
/// whole.
#[test]
fn a_callable_relation_is_answered_in_its_readers_join() {
    let files = [("a.py", A), ("b.py", B), ("c.py", C)];
    let called = findings(PROGRAM, &corpus("callable-called", &files));
    let made = findings(&whole(), &corpus("callable-whole", &files));
    assert_eq!(called, made);
    assert_eq!(called, [["run", "f0", "f2", "x"], ["run", "f2", "f0", "x"]]);
}

/// A callable read negated is a test of its row among the answers to its key: asked by the rule's positive literals
/// as a positive read is, answered in the stratum below, and the reader keeps the pairs a function calls together
/// that touch no name in common. The findings are those of the relation made whole; a negated read with a column no
/// positive literal binds is refused.
#[test]
fn a_callable_read_negated_tests_its_row_among_the_answers() {
    let program = PROGRAM
        .replace(".callable same_globals bbbf\n", "")
        .replace(
            ".decl unsafe_pair(b: symbol, f: symbol, g: symbol, v: symbol) cross_file\nunsafe_pair(b, f, g, v) :- runs_in(b, d, f), runs_in(b, d, g), same_globals(d, f, g, v).\n.output unsafe_pair\n",
            ".decl shares(d: doc, f: symbol, g: symbol)\n.callable shares bbb\nshares(d, f, g) :- touches(d, f, v), touches(d, g, v), f != g.\n.decl unsafe_pair(b: symbol, f: symbol, g: symbol) cross_file\nunsafe_pair(b, f, g) :- runs_in(b, d, f), runs_in(b, d, g), f != g, !shares(d, f, g).\n.output unsafe_pair\n",
        );
    assert!(program.contains("!shares(d, f, g)"), "the program rewritten");
    let files = [("a.py", A), ("b.py", B), ("c.py", C)];
    let dir = corpus("callable-negated", &files);
    let prof = dir.join("prof");
    crate::code_rule_dsl::logic::profile::set(true);
    crate::code_rule_dsl::logic::profile::set_directory(&prof);
    let called = findings(&program, &dir);
    let calls = decided(&prof, &["callable relations' calls"]);
    assert!(calls.iter().any(|l| !l.contains("batches, 0 requests") && l.contains("requests")), "the negated reads were asked as calls: {calls:?}");
    let made = findings(&program.replace(".callable shares bbb\n", ""), &corpus("callable-negated-whole", &files));
    assert_eq!(called, made);
    assert!(called.iter().any(|r| r[..] == ["run", "f0", "f4"]), "f0 and f4 touch no name in common: {called:?}");
    assert!(!called.iter().any(|r| r[..] == ["run", "f0", "f2"]), "f0 and f2 both touch x: {called:?}");
    let unbound = program.replace("!shares(d, f, g)", "!shares(d, f, z)");
    let out = corpus("callable-negated-unbound", &files);
    let err = crate::code_rule_dsl::logic::plan::corpus::run(&unbound, &out, None, &out.join("out"), "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).err().expect("a negated call with a column unbound");
    // The program's grounding check refuses it first; the split refuses it too where that check would not.
    assert!((err.to_string().contains("ungrounded") || err.to_string().contains("negated")) && err.to_string().contains('z'), "{err}");
}

/// A callable asked by name is answered in the file its router reads off the key (`by qhome`): the findings are those
/// of `qsame` made whole, and those of the program keyed by file.
#[test]
fn a_call_routed_by_its_key_is_answered_in_the_file_the_key_names() {
    let files = [("a.py", A), ("b.py", B), ("c.py", C)];
    let dir = corpus("callable-routed", &files);
    let prof = dir.join("prof");
    crate::code_rule_dsl::logic::profile::set(true);
    crate::code_rule_dsl::logic::profile::set_directory(&prof);
    let called = findings(ROUTED, &dir);
    // The asks reached the calls, each in the file its key names (a router made in each file routes none).
    let calls = decided(&prof, &["callable relations' calls"]);
    assert!(calls.iter().any(|l| !l.contains("batches, 0 requests") && l.contains("(0 requests of no file)")), "{calls:?}");
    let made = findings(&whole_qsame(ROUTED), &corpus("callable-routed-whole", &files));
    assert_eq!(called, made);
    assert_eq!(called, [["run", "f0", "f2", "x"], ["run", "f2", "f0", "x"]]);
}

/// A callable whose key names no file (a bare function name, which several files may define) is routed by an exact
/// index of its keys' files: `nkeys(f, d)`, each file's (key, document) pairs, made where the file is and read by the
/// asked key in the cross part (`nidx`), where its index on the key is built in its block. Each name asked goes to
/// every file that defines it, and only those: the findings are those of `nsame` made whole, and no request is of
/// no file.
#[test]
fn a_call_routed_by_an_index_of_its_keys_files_reaches_every_file_that_holds_the_key() {
    let program = PROGRAM
        .replace(".callable same_globals bbbf\n", "")
        .replace(
            ".decl unsafe_pair(b: symbol, f: symbol, g: symbol, v: symbol) cross_file\nunsafe_pair(b, f, g, v) :- runs_in(b, d, f), runs_in(b, d, g), same_globals(d, f, g, v).\n.output unsafe_pair\n",
            ".decl nkeys(f: symbol, d: doc)\nnkeys(f, d) :- touches(d, f, _).\n.decl nidx__ask(f: symbol)\n.decl nidx(f: symbol, d: number) cross_file\nnidx(f, d) :- nidx__ask(f), nkeys(f, d).\n.decl nsame(f: symbol, g: symbol, v: symbol)\n.callable nsame bbf by nidx\nnsame(f, g, v) :- touches(d, f, v), touches(d, g, v), f != g.\n.decl unsafe_pair(b: symbol, f: symbol, g: symbol, v: symbol) cross_file\nunsafe_pair(b, f, g, v) :- runs_in(b, _, f), runs_in(b, _, g), nsame(f, g, v).\n.output unsafe_pair\n",
        );
    assert!(program.contains(".callable nsame bbf by nidx"), "the program rewritten");
    // `f0` and `f2` are defined in a.py and in d.py: a key held by two files.
    let d = "x = 0\ndef f0():\n    return x\ndef f2():\n    return x\ndef call():\n    f0()\n    f2()\n";
    let files = [("a.py", A), ("b.py", B), ("c.py", C), ("d.py", d)];
    let dir = corpus("callable-indexed", &files);
    let prof = dir.join("prof");
    crate::code_rule_dsl::logic::profile::set(true);
    crate::code_rule_dsl::logic::profile::set_directory(&prof);
    let called = findings(&program, &dir);
    let calls = decided(&prof, &["callable relations' calls"]);
    assert!(calls.iter().any(|l| !l.contains("batches, 0 requests") && l.contains("(0 requests of no file)")), "{calls:?}");
    let whole = rewritten(&program, &[
        (".decl nsame(f: symbol, g: symbol, v: symbol)\n.callable nsame bbf by nidx\n", ".decl nsame(f: symbol, g: symbol, v: symbol, d: doc) staged\n"),
        ("nsame(f, g, v) :- touches(d, f, v)", "nsame(f, g, v, d) :- touches(d, f, v)"),
        ("nsame(f, g, v).", "nsame(f, g, v, _)."),
    ]);
    let made = findings(&whole, &corpus("callable-indexed-whole", &files));
    assert_eq!(called, made);
    assert!(called.iter().any(|r| r[..] == ["call", "f0", "f2", "x"]), "{called:?}");
}

/// Two callables asked before the caller waits are answered in one call (`Calls::answer_all`): one batch, each
/// holder entered once for both, and each reader's answers those of its relation made whole.
#[test]
fn two_callables_asked_together_are_answered_in_one_call() {
    let files = [("a.py", A), ("b.py", B), ("c.py", C)];
    let second = ".decl qtouched(q: symbol, v: symbol)\n.callable qtouched bf by qhome\nqtouched(q, v) :- qtouch(_, q, v).\n\
        .decl touch_any(b: symbol, f: symbol, v: symbol) cross_file\ntouch_any(b, f, v) :- runs_in(b, d, f), qf = cat(to_string(d), \":\", f), qtouched(qf, v).\n.output touch_any\n";
    let program = format!("{ROUTED}{second}");
    let dir = corpus("callable-together", &files);
    let prof = dir.join("prof");
    crate::code_rule_dsl::logic::profile::set(true);
    crate::code_rule_dsl::logic::profile::set_directory(&prof);
    let called = findings(&program, &dir);
    let touched = crate::code_rule_dsl::logic::plan::output::shown(&dir.join("out"), "touch_any").unwrap();
    let calls = decided(&prof, &["callable relations' calls"]);
    assert!(calls.iter().any(|l| l.contains(": 1 batches") && !l.contains("batches, 0 requests")), "{calls:?}");
    let whole = rewritten(&whole_qsame(&program), &[
        (".decl qtouched(q: symbol, v: symbol)\n.callable qtouched bf by qhome\n", ".decl qtouched(q: symbol, v: symbol, d: doc) staged\n"),
        ("qtouched(q, v) :- qtouch(_, q, v).", "qtouched(q, v, d) :- qtouch(d, q, v)."),
        ("qtouched(qf, v).", "qtouched(qf, v, _)."),
    ]);
    let made_dir = corpus("callable-together-whole", &files);
    assert_eq!(called, findings(&whole, &made_dir));
    assert_eq!(touched, crate::code_rule_dsl::logic::plan::output::shown(&made_dir.join("out"), "touch_any").unwrap());
    assert!(!touched.is_empty());
}

/// `ROUTED` and a second callable routed by `qhome` (`qtouched`), read by `touch_any`: `extra` is written into its
/// reader's body.
fn two_routed(extra: &str) -> String {
    let second = format!(
        ".decl qtouched(q: symbol, v: symbol)\n.callable qtouched bf by qhome\nqtouched(q, v) :- qtouch(_, q, v).\n\
        .decl wanted(w: symbol) cross_file\nwanted(g) :- runs_in(_, _, g).\n\
        .decl touch_any(b: symbol, f: symbol, v: symbol) cross_file\ntouch_any(b, f, v) :- runs_in(b, d, f), qf = cat(to_string(d), \":\", f), qtouched(qf, v){extra}.\n.output touch_any\n"
    );
    format!("{ROUTED}{second}")
}

/// The callable split of `program`, its caller's rules as text.
fn caller_rules(program: &str) -> Vec<String> {
    let v = crate::code_rule_dsl::logic::rr::parse_version(program).unwrap();
    let v = crate::code_rule_dsl::logic::plan::corpus::preparation::callable::split(&v).unwrap().expect("a callable").caller;
    v.rules().map(|r| v.show_rule(r)).collect()
}

/// Each callable a router routes has its own copy of the router's rules that read the asks (`qhome__by_qsame`,
/// `qhome__by_qtouched`), and its request reads its own: one router's asks shared by every callable put every
/// request in one component, and a callable a negation reads then depended on itself through it.
#[test]
fn each_routed_callable_has_its_own_router() {
    let rules = caller_rules(&two_routed(""));
    for c in ["qsame", "qtouched"] {
        let request = rules.iter().filter(|r| r.starts_with(&format!("{c}__call("))).collect::<Vec<_>>();
        assert!(!request.is_empty(), "{rules:#?}");
        assert!(request.iter().all(|r| r.contains(&format!("qhome__by_{c}("))), "{request:#?}");
        assert!(rules.iter().any(|r| r.starts_with(&format!("qhome__by_{c}(")) && r.contains(&format!("qhome__ask__by_{c}("))), "{rules:#?}");
    }
    assert!(!rules.iter().any(|r| r.contains("qhome__ask(") || r.starts_with("qhome(")), "{rules:#?}");
}

/// A request keeps only the reader's literals joined to its key: `wanted(w)` shares no variable with `qf`, so
/// `qtouched`'s request leaves it out, and the reader keeps it.
#[test]
fn a_request_reads_only_what_binds_its_key() {
    let rules = caller_rules(&two_routed(", wanted(w)"));
    let request: Vec<&String> = rules.iter().filter(|r| r.starts_with("qtouched__call(") || r.starts_with("qhome__ask__by_qtouched(")).collect();
    assert_eq!(request.len(), 2, "{rules:#?}");
    assert!(request.iter().all(|r| !r.contains("wanted(")), "{request:#?}");
    assert!(rules.iter().any(|r| r.starts_with("touch_any(") && r.contains("wanted(")), "{rules:#?}");
}

/// Two bound columns bound by parts of the reader that share no variable would make the request their cross product
/// (every `qf` with every `w`): the split refuses the pattern, naming the columns.
#[test]
fn a_pattern_whose_request_is_a_cross_product_is_refused() {
    let program = two_routed("").replace(".callable qtouched bf by qhome", ".callable qtouched bb by qhome").replace("qtouched(qf, v).", "wanted(v), qtouched(qf, v).");
    let v = crate::code_rule_dsl::logic::rr::parse_version(&program).unwrap();
    let e = crate::code_rule_dsl::logic::plan::corpus::preparation::callable::split(&v).err().expect("refused");
    assert!(e.contains("columns 0 and 1 of callable qtouched") && e.contains("cross product"), "{e}");
}

/// A callable keeps the columns its declaration writes: `qtouched3`'s `d` is read by no reader (`_`), which a pass
/// before the split projected away, and the split then refused the declaration's three letters. Asked, its readers'
/// rows are those of the relation made whole.
#[test]
fn a_callable_keeps_a_column_no_reader_reads() {
    let files = [("a.py", A), ("b.py", B), ("c.py", C)];
    let third = ".decl qtouched3(q: symbol, v: symbol, d: number)\n.callable qtouched3 bff by qhome\nqtouched3(q, v, d) :- qtouch(d, q, v).\n\
        .decl touch3(b: symbol, f: symbol, v: symbol) cross_file\ntouch3(b, f, v) :- runs_in(b, d, f), qf = cat(to_string(d), \":\", f), qtouched3(qf, v, _).\n.output touch3\n";
    let program = format!("{ROUTED}{third}");
    let dir = corpus("callable-unread-column", &files);
    findings(&program, &dir);
    let called = crate::code_rule_dsl::logic::plan::output::shown(&dir.join("out"), "touch3").unwrap();
    let made_dir = corpus("callable-unread-column-whole", &files);
    let whole = rewritten(&program, &[
        (".decl qtouched3(q: symbol, v: symbol, d: number)\n.callable qtouched3 bff by qhome\n", ".decl qtouched3(q: symbol, v: symbol, d: number, e: doc) staged\n"),
        ("qtouched3(q, v, d) :- qtouch(d, q, v).", "qtouched3(q, v, d, d) :- qtouch(d, q, v)."),
        ("qtouched3(qf, v, _).", "qtouched3(qf, v, _, _)."),
    ]);
    findings(&whole, &made_dir);
    assert_eq!(called, crate::code_rule_dsl::logic::plan::output::shown(&made_dir.join("out"), "touch3").unwrap());
    assert!(!called.is_empty());
}

/// Demand (`.pragma "magic-transform"`) keeps a callable's router: no output reads it, only the request the callable
/// split writes after demand, so demand roots it as an output, free. Left out, it dropped the router's rules and the
/// request read an empty router: no call, and `qsame` empty.
#[test]
fn a_routed_call_under_demand_keeps_its_router() {
    let files = [("a.py", A), ("b.py", B), ("c.py", C)];
    let dir = corpus("callable-routed-demand", &files);
    let prof = dir.join("prof");
    crate::code_rule_dsl::logic::profile::set(true);
    crate::code_rule_dsl::logic::profile::set_directory(&prof);
    let program = format!("{ROUTED}\n.pragma \"magic-transform\" \"qtouch\"\n");
    let called = findings(&program, &dir);
    let calls = decided(&prof, &["callable relations' calls"]);
    assert!(calls.iter().any(|l| !l.contains("batches, 0 requests") && l.contains("(0 requests of no file)")), "{calls:?}");
    assert_eq!(called, [["run", "f0", "f2", "x"], ["run", "f2", "f0", "x"]]);
}

/// A router's table of the files is each file's relation, read by the cross part as any export (a language's module
/// table: `fdoc`, a document's number as text): the split keeps it in the files and exports it.
#[test]
fn a_routers_table_of_the_files_is_each_files_relation() {
    let program = ROUTED.replace(
        r#"qhome(q, d) :- qhome__ask(q), match("(?<x>[0-9]+):.*", q), d = to_number(x)."#,
        ".decl fdoc(d: doc, x: symbol)\nfdoc(d, to_string(d)) :- node(d, _, \"module\", _, _).\nqhome(q, d) :- qhome__ask(q), match(\"(?<x>[0-9]+):.*\", q), fdoc(d, x).",
    );
    assert!(program.contains("fdoc(d, x)"), "{program}");
    let v = crate::code_rule_dsl::logic::rr::parse_version(&program).unwrap();
    // The request the callable split writes (`qsame__call`, read through `qhome`) is what the cone is made from.
    let v = crate::code_rule_dsl::logic::plan::corpus::preparation::callable::split(&v).unwrap().expect("a callable").caller;
    let pre = crate::code_rule_dsl::typing::file_local::programs_of(v).unwrap();
    assert!(pre.file_local.contains("fdoc"), "fdoc is cross-file: {:?}", pre.causes.get("fdoc"));
    // Read by the cone of requests, it is exported: a projection of `node` derived again in the cross part read the
    // stored input, whose rows no load answers ("the cone of requests reads base relation node").
    assert!(pre.exports.iter().any(|x| x == "fdoc"), "fdoc is not exported: {:?}", pre.exports);
}

/// A router that reads the files' own table (python/points-to-solve's `pt_tm_file`, a node path's file looked up
/// in `pt_tm_file_path`) is a relation of names over file rows, and its asks have no rules until the callable split
/// writes them: staging (decision 0709) took it into a stage, the split found it with no rules, and the request read
/// a router copy it never declared ("pt_tm_file__by_pt_vopen_l_8 is not a relation of the program"). It stays the
/// program's: run, the findings are those of `qsame` made whole.
#[test]
fn a_router_over_the_files_table_is_not_staged_and_routes_its_asks() {
    let program = ROUTED.replace(
        r#"qhome(q, d) :- qhome__ask(q), match("(?<x>[0-9]+):.*", q), d = to_number(x)."#,
        ".decl fdoc(d: doc, x: symbol)\nfdoc(d, to_string(d)) :- node(d, _, \"module\", _, _).\nqhome(q, d) :- qhome__ask(q), match(\"(?<x>[0-9]+):.*\", q), fdoc(d, x).",
    );
    assert!(program.contains("fdoc(d, x)"), "{program}");
    let files = [("a.py", A), ("b.py", B), ("c.py", C)];
    let called = findings(&program, &corpus("callable-routed-table", &files));
    let made = findings(&whole_qsame(&program), &corpus("callable-routed-table-whole", &files));
    assert_eq!(called, made);
    assert_eq!(called, [["run", "f0", "f2", "x"], ["run", "f2", "f0", "x"]]);
}

/// A call names one file, its column 0, and reads that file's relations alone: `go` in b.py calls `f0`, defined in
/// a.py, so the asks about it are answered from b.py, which defines no `f0`, and give nothing.
#[test]
fn a_call_across_two_files_definitions_enters_neither() {
    let files = [("a.py", A), ("b.py", B)];
    let called = findings(PROGRAM, &corpus("callable-across", &files));
    assert!(called.iter().all(|r| r[0] != "go"), "{called:?}");
    assert_eq!(called, findings(&whole(), &corpus("callable-across-whole", &files)));
}

/// An edit to a file invalidates what called into it: the run after the edit (its other files from the memo, their
/// held rows from their entries) equals a fresh run of the edited corpus.
#[test]
fn an_edit_invalidates_what_called_into_the_file() {
    let dir = corpus("callable-edit", &[("a.py", A), ("b.py", B), ("c.py", C)]);
    assert_eq!(findings(PROGRAM, &dir).len(), 2);
    let edited = A.replace("return 2", "return x * 2");
    std::fs::write(dir.join("a.py"), &edited).unwrap();
    let again = findings(PROGRAM, &dir);
    let fresh = findings(PROGRAM, &corpus("callable-edit-fresh", &[("a.py", &edited), ("b.py", B), ("c.py", C)]));
    assert_eq!(again, fresh);
    assert_eq!(again.len(), 6, "f0, f2 and f4 each with the others, over x: {again:?}");
    // And an edit to a file nothing calls into (c.py) changes nothing, its asks none.
    std::fs::write(dir.join("c.py"), "def lone():\n    return 1\n").unwrap();
    assert_eq!(findings(PROGRAM, &dir), fresh);
}

/// A rule edit of `calls_in` that gives back the calls of `f2` the first program left out: the cross part asks
/// anew, into a.py, where `run` calls `f0` and `f2`, and the callable's answers grow from none to two. `tag` names the
/// corpus; `extra` is added to both programs. Each file is led by a marker, so no other run's entries are found for it.
/// Returns the edit's report, its pairs, its calls' decision, and a fresh run's pairs.
fn edit_to_calls(tag: &str, extra: &str) -> (crate::code_rule_dsl::logic::plan::corpus::Report, Vec<Vec<String>>, Vec<String>, Vec<Vec<String>>) {
    let edited = format!("{PROGRAM}{extra}");
    let program = edited.replace("field(c, \"function\", x), text(x, g).", "field(c, \"function\", x), text(x, g), g != \"f2\".");
    assert_ne!(edited, program, "calls_in's rule edited");
    let led = |marker: &str| [("a.py", format!("{marker}{A}")), ("b.py", format!("{marker}{B}")), ("c.py", format!("{marker}{C}"))];
    let files = led(&format!("# {tag} {:?}\n", std::time::SystemTime::now()));
    let files: Vec<(&str, &str)> = files.iter().map(|(n, s)| (*n, s.as_str())).collect();
    let dir = corpus(tag, &files);
    let run = |program: &str, dir: &Path| {
        let out = dir.join("out");
        let report = crate::code_rule_dsl::logic::plan::corpus::run(program, dir, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap_or_else(|e| panic!("{e}"));
        (report, crate::code_rule_dsl::logic::plan::output::shown(&out, "unsafe_pair").unwrap())
    };
    assert_eq!(run(&program, &dir).1, Vec::<Vec<String>>::new(), "no pair without f2's calls");
    let prof = dir.join("prof");
    crate::code_rule_dsl::logic::profile::set(true);
    crate::code_rule_dsl::logic::profile::set_directory(&prof);
    let (report, again) = run(&edited, &dir);
    crate::code_rule_dsl::logic::profile::set(false);
    let calls = decided(&prof, &["callable relations' calls"]);
    let fresh_files = led(&format!("# {tag} fresh {:?}\n", std::time::SystemTime::now()));
    let fresh_files: Vec<(&str, &str)> = fresh_files.iter().map(|(n, s)| (*n, s.as_str())).collect();
    let fresh = run(&edited, &corpus(&format!("{tag}-fresh"), &fresh_files)).1;
    (report, again, calls, fresh)
}

/// A rule edit that changes a callable's answers: the maintained cross part asks the stratum of its answers again
/// whole, and its readers read the answers it gave. The maintained program holds each kept relation as an input, and
/// a produced relation's answers were dropped as an input's (its rows the caller's to write): `same_globals` kept its
/// last rows (none), its delta was empty, and `unsafe_pair`, held quiet (decision 0563 B), lost both its pairs.
#[test]
fn a_rule_edit_that_changes_a_callables_answers_reaches_their_readers() {
    let (_, again, calls, fresh) = edit_to_calls("callable-answers-edit", "");
    assert_eq!(again, fresh, "{calls:?}");
    assert_eq!(again.len(), 2, "{again:?}");
    assert!(calls.iter().any(|l| !l.contains("batches, 0 requests")), "the edit's run asked anew: {calls:?}");
}

/// An edit that reaches some of a file's relations and not the callable's reads (`calls_in`'s rule, which every file
/// derives, beside `defs`, which it leaves as it was: an entry whose every relation the edit reached is built again
/// whole) makes each file a partial memo hit (decision 0225 §2), its chunk deriving its cone alone, and the callable
/// is asked into them: held where the chunk read it, its entries' rows and the cone's own inputs. Refused, every edit
/// of the Django pack's program failed ("a call into document …, a partial memo hit"): a stage's rows its files'
/// probes read change their entries' identities (decision 0709), so an edit of a staged name made most files partial
/// hits. The run after the edit equals a fresh run of the edited program.
#[test]
fn a_call_into_a_partial_memo_hit_reads_its_rows_where_its_chunk_held_them() {
    let defs = ".decl defs(s: symbol, d: number) cross_file\ndefs(s, d) :- fname(d, _, s).\n.output defs\n";
    let (report, again, calls, fresh) = edit_to_calls("callable-partial", defs);
    assert_eq!(report.memo_partial, 3, "every file a partial hit");
    assert_eq!(again, fresh, "{calls:?}");
    assert_eq!(again.len(), 2, "{again:?}");
    assert!(calls.iter().any(|l| !l.contains("batches, 0 requests")), "the edit's run asked into them: {calls:?}");
}

/// An edit asks again only into the file it changed: the cross-file part asks its callable itself (the program reads
/// no file), maintained by delta as a part without calls, and a request into a file as the last run read it is
/// answered by the last run's answers (`Calls::keep`), entering no file. The run equals a fresh one.
#[test]
fn an_edit_asks_again_only_into_the_file_it_changed() {
    let dir = corpus("callable-kept", &[("a.py", A), ("b.py", B), ("c.py", C)]);
    let prof = dir.join("prof");
    crate::code_rule_dsl::logic::profile::set(true);
    crate::code_rule_dsl::logic::profile::set_directory(&prof);
    assert_eq!(findings(PROGRAM, &dir).len(), 2);
    let asked = decided(&prof, &["callable relations asked"]);
    assert!(asked.iter().any(|l| l.contains("asked in the cross-file part")), "{asked:?}");
    let edited = A.replace("return 2", "return x * 2");
    std::fs::write(dir.join("a.py"), &edited).unwrap();
    let again = findings(PROGRAM, &dir);
    let calls = decided(&prof, &["callable relations' calls, in the cross-file part"]);
    let kept = |l: &String| l.split(" from the memo, ").nth(1).and_then(|r| r.split(' ').next()).and_then(|n| n.parse::<usize>().ok()).unwrap_or(0);
    assert!(calls.iter().any(|l| kept(l) > 0 && l.contains(" 1 files asked")), "b.py's requests answered by the last run's answers, a.py's asked: {calls:?}");
    assert_eq!(again, findings(PROGRAM, &corpus("callable-kept-fresh", &[("a.py", &edited), ("b.py", B), ("c.py", C)])));
}

/// The page's measurement: 3 files of `n` functions, each touching `x` (so every pair of a file shares it), and one
/// function a file calling 4 of them (12 ordered pairs asked a file). `mode` is `whole` (`same_globals` made in full:
/// n(n-1) rows a file), `magic` (made whole, demand by magic sets: `.pragma "magic-transform"`) or `called` (the 12
/// asked). One configuration a process (`cargo test … callable_measure_whole_100 -- --ignored`), so its peak is its
/// own: a line of rows, findings, wall and CPU seconds, and peak MB.
fn measure(n: usize, mode: &str) {
    let mut text = String::from("x = 0\n");
    for i in 0..n {
        text.push_str(&format!("def f{i}():\n    return x\n"));
    }
    text.push_str("def run():\n    f0()\n    f1()\n    f2()\n    f3()\n");
    let files: Vec<(String, String)> = ["a.py", "b.py", "c.py"].iter().map(|p| (p.to_string(), text.clone())).collect();
    let borrowed: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
    let dir = corpus(&format!("callable-measure-{mode}-{n}"), &borrowed);
    let program = match mode {
        "called" => PROGRAM.to_owned(),
        "whole" => whole(),
        "magic" => format!("{}.pragma \"magic-transform\" \"same_globals\"\n", whole()),
        m => panic!("{m}: not a mode"),
    };
    let out = dir.join("out");
    // Profiled in every mode (like with like): the calls' line is a decision of the run's report.
    let prof = dir.join("prof");
    crate::code_rule_dsl::logic::profile::set(true);
    crate::code_rule_dsl::logic::profile::set_directory(&prof);
    let (wall, cpu) = (std::time::Instant::now(), rerail_prof::process_cpu());
    let report = crate::code_rule_dsl::logic::plan::corpus::run(&program, &dir, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap_or_else(|e| panic!("{e}"));
    let (wall, cpu) = (wall.elapsed().as_secs_f64(), (rerail_prof::process_cpu() - cpu).as_secs_f64());
    let found = crate::code_rule_dsl::logic::plan::output::shown(&out, "unsafe_pair").unwrap();
    let _ = report;
    let peak = rerail_prof::code_rule_dsl::prof::max_footprint_mb();
    // The rows the files made of `same_globals` (handed on whole; none, called) and the calls' answers.
    let lines = decided(&prof, &["callable", "rows handed on to the cross-file part"]);
    eprintln!("callable_measure {mode:>6} n={n:>5}: unsafe_pair {}, wall {wall:.2} s, cpu {cpu:.2} s, peak {peak} MB; {lines:?}", found.len());
    // 12 ordered pairs of f0..f3, over x: the same in each file, and `unsafe_pair` names no file.
    assert_eq!(found.len(), 12);
    let _ = std::fs::remove_dir_all(&dir);
}

macro_rules! measures {
    ($($name:ident: $n:expr, $mode:expr;)*) => {$(
        #[test]
        #[ignore = "a measurement: one configuration a process"]
        fn $name() {
            measure($n, $mode);
        }
    )*};
}

measures! {
    callable_measure_whole_10: 10, "whole";
    callable_measure_magic_10: 10, "magic";
    callable_measure_called_10: 10, "called";
    callable_measure_whole_100: 100, "whole";
    callable_measure_magic_100: 100, "magic";
    callable_measure_called_100: 100, "called";
    callable_measure_whole_1000: 1000, "whole";
    callable_measure_magic_1000: 1000, "magic";
    callable_measure_called_1000: 1000, "called";
}

/// The run names the files' relations its cross part could call, by their rows: made whole, `same_globals` is one,
/// its pattern what `unsafe_pair` binds (`bbbf`).
#[test]
fn a_run_names_the_relations_it_could_call() {
    // A corpus of its own: the same files and program as another test's would replay that run's frame, deciding nothing.
    let dir = corpus("callable-candidates", &[("a.py", A), ("b.py", B), ("d.py", "def k():\n    return 1\n")]);
    let prof = dir.join("prof");
    crate::code_rule_dsl::logic::profile::set(true);
    crate::code_rule_dsl::logic::profile::set_directory(&prof);
    findings(&whole(), &dir);
    let lines = decided(&prof, &["callable candidates"]);
    assert!(lines.iter().any(|l| l.contains("same_globals bbbf by file (")), "{lines:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The asks of a program's exported relations are recorded reader by reader (`RERAIL_ASKS`): `unsafe_pair` reads
/// `same_globals` with its file and both functions bound (`bbbf`), so its keys and rows used are two relations
/// named for that shape, and outputs, with the files answering each key (its document column names them); `runs_in`
/// reads `calls_in` with nothing bound.
#[test]
fn the_asks_of_exported_relations_are_recorded_by_shape() {
    use crate::code_rule_dsl::logic::plan::corpus::preparation::asks;
    // With the run's `doc` (a document's path), which a corpus run's programs read.
    let program = format!("{}.decl doc(d: doc, p: symbol, q: symbol)\n.input doc\n", whole());
    let v = crate::code_rule_dsl::logic::rr::parse_version(&program).unwrap();
    let pre = crate::code_rule_dsl::typing::file_local::programs_of(v.clone()).unwrap();
    let got = asks::recorded(&v, &pre.file_local, &pre.locations).unwrap();
    assert!(got.unlocated.is_empty(), "every relation asked by key names its file: {:?}", got.unlocated);
    assert!(got.located.iter().any(|(tag, how)| tag.ends_with("__same_globals__unsafe_pair__bbbf") && how == "document column 0, key 0"), "its key names its file: {:?}", got.located);
    let out = got.version.expect("asks recorded");
    let outputs: Vec<String> = out.outputs().map(|o| out.text(o).to_owned()).collect();
    let named = |prefix: &str, tail: &str| outputs.iter().any(|o| o.starts_with(prefix) && o.ends_with(tail));
    assert!(named(asks::KEY, "__same_globals__unsafe_pair__bbbf"), "{outputs:?}");
    assert!(named(asks::USED, "__same_globals__unsafe_pair__bbbf"), "{outputs:?}");
    assert!(named(asks::USED, "__calls_in__runs_in__fff"), "{outputs:?}");
    assert!(!named(asks::KEY, "__calls_in__runs_in__fff"), "no keys where none is bound: {outputs:?}");
    // `same_globals` names its file by its own document column, no relay: its asked keys' files, and its index.
    assert!(named(asks::FILES, "__same_globals__unsafe_pair__bbbf"), "{outputs:?}");
    assert!(outputs.iter().any(|o| o == &format!("{}same_globals__bbbf", asks::PAIRS)), "{outputs:?}");
    assert!(outputs.iter().any(|o| o == "unsafe_pair"), "the program's own outputs stay");
}
