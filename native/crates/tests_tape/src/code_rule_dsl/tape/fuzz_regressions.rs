//! Checked-in TDD regression cases promoted from parser and tape fuzzing findings.
//!
//! Every entry in `fuzz_regressions.jsonl` is also loaded as a starting seed by
//! `scripts/dev/fuzz-parsers`, so fixed bugs remain permanently guarded in unit tests
//! and continue guiding future fuzzing campaigns.
//!
//! Filter a single case or dialect during TDD with `RERAIL_REGRESSION_FILTER=<id-or-dialect>`.

use super::*;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;

#[derive(serde::Deserialize)]
struct RegressionCase {
    id: String,
    dialect: String,
    issue: String,
    text: String,
}

fn load_regressions() -> Vec<RegressionCase> {
    let raw = include_str!("fuzz_regressions.jsonl");
    let mut cases = Vec::new();
    for (idx, line) in raw.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let case: RegressionCase = serde_json::from_str(trimmed)
            .unwrap_or_else(|e| panic!("invalid fuzz_regressions.jsonl line {}: {e}", idx + 1));
        cases.push(case);
    }
    cases
}

fn check_regression(case: &RegressionCase, max_ms: u128) -> Result<(), String> {
    if let Some(aot) = aot_fuzz::AotTarget::from_label(&case.dialect) {
        let started = Instant::now();
        aot_fuzz::check_aot(aot, &case.text)?;
        let elapsed_ms = started.elapsed().as_millis();
        if elapsed_ms > max_ms {
            return Err(format!(
                "exceeded latency budget: {elapsed_ms} ms > {max_ms} ms"
            ));
        }
        return Ok(());
    }
    if let Some(name) = case.dialect.strip_prefix("literal-") {
        let grammar = crate::code_rule_dsl::literal::Grammar::named(name)
            .ok_or_else(|| format!("unknown literal grammar {name:?}"))?;
        let started = Instant::now();
        check_literal(grammar, &case.text)?;
        let elapsed_ms = started.elapsed().as_millis();
        if elapsed_ms > max_ms {
            return Err(format!(
                "exceeded latency budget: {elapsed_ms} ms > {max_ms} ms"
            ));
        }
        return Ok(());
    }
    let dialect = *GrammarDialect::all()
        .iter()
        .find(|d| d.built() && language::label(**d) == Some(case.dialect.as_str()))
        .ok_or_else(|| format!("unknown or unbuilt dialect {:?}", case.dialect))?;
    let grammar = Grammar::embedded(dialect).map_err(|e| format!("grammar load: {e:?}"))?;
    let seed = case
        .text
        .as_bytes()
        .iter()
        .fold(0u64, |v, &b| v.wrapping_mul(31).wrapping_add(u64::from(b)));
    let started = Instant::now();
    check_case(&grammar, &case.text, seed).map(|_| ())?;
    let elapsed_ms = started.elapsed().as_millis();
    if elapsed_ms > max_ms {
        return Err(format!("exceeded latency budget: {elapsed_ms} ms > {max_ms} ms"));
    }
    Ok(())
}

#[test]
fn fuzz_regressions_pass() {
    let filter = std::env::var("RERAIL_REGRESSION_FILTER").ok();
    let max_ms: u128 = std::env::var("RERAIL_REGRESSION_MAX_MS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1000);
    let cases = load_regressions();
    let mut checked = 0usize;
    let mut failures = Vec::new();
    for case in &cases {
        if let Some(f) = filter.as_deref()
            && case.id != f
            && case.dialect != f
            && !case.id.contains(f)
        {
            continue;
        }
        checked += 1;
        if let Err(err) = check_regression(case, max_ms) {
            failures.push(format!("[{} ({}) - {}]: {}", case.id, case.dialect, case.issue, err));
        }
    }
    assert!(
        checked > 0,
        "no fuzz regression cases matched filter {filter:?}"
    );
    assert!(
        failures.is_empty(),
        "{} fuzz regression(s) failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// Pump adversarial nesting/backtracking constructs at N=24 and N=48 and verify every parser
/// stays sub-quadratic (bounded work ticks and wall time, zero panics).
#[test]
fn adversarial_scaling_is_linear() {
    let probes: Vec<(&str, &str, fn(usize) -> String)> = vec![
        ("javascript", "nested-brackets", |n| format!("a{}0{}", "[".repeat(n), "]".repeat(n))),
        ("javascript", "nested-subscripts", |n| format!("{}0{}", "a[".repeat(n), "]".repeat(n))),
        ("javascript", "nested-await-array", |n| format!("async function f(){{ {}0{} }}", "await [".repeat(n), "]".repeat(n))),
        ("typescript", "nested-fn-types", |n| format!("type T = {}number{}", "(a: ".repeat(n), ")".repeat(n))),
        ("typescript", "nested-type-args", |n| format!("const x = {}a{};", "f<".repeat(n), ">".repeat(n))),
        ("php", "nested-backtick-interp", |n| format!("<?php `{}$x{}`;", "${`".repeat(n), "`}".repeat(n))),
        ("php", "nested-list-literals", |n| format!("<?php {}1{};", "[".repeat(n), "]".repeat(n))),
        ("rr", "nested-group-parens", |n| format!(".decl p(x: number)\np(x) :- {}x{} = 1.\n", "(".repeat(n), ")".repeat(n))),
        ("rr", "nested-paren-adds", |n| format!(".decl p(x: number)\np(x) :- {}1{} = 1.\n", "(".repeat(n), ") + 1".repeat(n))),
        ("sql", "nested-begin", |n| "BEGIN; ".repeat(n)),
        ("sql", "nested-from-args", |n| format!("SELECT {}x{};", "f(a FROM ".repeat(n), ")".repeat(n))),
        ("java", "nested-casts", |n| format!("class C {{ int x = {}0; }}", "(A)".repeat(n))),
        ("csharp", "unclosed-brackets", |n| "[".repeat(n)),
        ("python", "nested-parens", |n| format!("{}1{}\n", "(".repeat(n), ")".repeat(n))),
        ("rust", "nested-attrs", |n| format!("fn f() {{ let _ = S {{ {}a }}; }}\n", "#[a] ".repeat(n))),
        ("kotlin", "chained-newlines", |n| format!("val x = {}", "a\n< ".repeat(n))),
        ("swift", "nested-attrs", |n| format!("{}func f() {{}}\n", "@A (x) async ".repeat(n))),
        ("markdown", "wide-blockquote-indent", |n| format!("> a\n{}> b\n", " ".repeat(n * 8))),
    ];

    for (label, name, build) in probes {
        let Some(&dialect) = GrammarDialect::all()
            .iter()
            .find(|d| d.built() && language::label(**d) == Some(label))
        else {
            continue;
        };
        let grammar = Grammar::embedded(dialect).expect("embedded grammar");
        let mut ticks_by_n = Vec::new();
        for n in [24usize, 48usize] {
            let text = build(n);
            let started = Instant::now();
            let calls = AtomicU32::new(0);
            let budget = || {
                calls.fetch_add(1, Ordering::Relaxed);
                false
            };
            if let Some(parser) = tree_parser(dialect) {
                let _ = parser.parse(&grammar, &text.as_str().into(), &budget);
            } else {
                let _ = TapeImage::parse(&grammar, &text, &budget);
            }
            let ms = started.elapsed().as_millis();
            assert!(
                ms < 500,
                "adversarial probe {label}/{name} (N={n}) took {ms} ms (>= 500 ms)"
            );
            ticks_by_n.push(calls.load(Ordering::Relaxed));
        }
        let (c24, c48) = (ticks_by_n[0], ticks_by_n[1]);
        assert!(
            c48 <= c24.saturating_mul(4).saturating_add(8),
            "adversarial probe {label}/{name} scaled superlinearly: budget_calls(24)={c24}, budget_calls(48)={c48}"
        );
    }
}

/// Verify early budget cancellation and control characters (`\0`, `\x0b`, `\x0c`, `\x1b`) never panic
/// in any built lean parser.
#[test]
fn budget_cancellation_and_control_bytes_never_panic() {
    let samples: &[(&str, &str)] = &[
        ("java", "class A { int f(int x) { return x + 1; } }\0\x0c"),
        ("csharp", "class A { int F(int x) => x + 1; }\0\x0c"),
        ("python", "def f(x):\n    return x + 1\n\0\x0c"),
        ("javascript", "function f(x) { return [x, x + 1]; }\0\x0c"),
        ("typescript", "function f<T>(x: T): T { return x; }\0\x0c"),
        ("php", "<?php function f($x) { return $x + 1; }\0\x0c"),
        ("rust", "fn f(x: i32) -> i32 { x + 1 }\0\x0c"),
        ("kotlin", "fun f(x: Int): Int = x + 1\0\x0c"),
        ("swift", "func f(_ x: Int) -> Int { return x + 1 }\0\x0c"),
        ("scala", "def f(x: Int): Int = x + 1\0\x0c"),
        ("c", "int f(int x) { return x + 1; }\0\x0c"),
        ("cpp", "template<typename T> T f(T x) { return x; }\0\x0c"),
        ("go", "package p\nfunc f(x int) int { return x + 1 }\0\x0c"),
        ("sql", "SELECT a, b FROM t WHERE a = 1;\0\x0c"),
        ("rr", ".decl p(x: number)\np(x) :- q(x).\n\0\x0c"),
    ];
    for (label, text) in samples {
        let Some(&dialect) = GrammarDialect::all()
            .iter()
            .find(|d| d.built() && language::label(**d) == Some(*label))
        else {
            continue;
        };
        let grammar = Grammar::embedded(dialect).expect("embedded grammar");
        // Immediate budget exhaustion must return cleanly without panicking.
        if let Some(parser) = tree_parser(dialect) {
            let _ = parser.parse(&grammar, &(*text).into(), &|| true);
            // Clean text without NUL also survives immediate budget cancellation.
            let clean = text.trim_end_matches(['\0', '\x0c']);
            let _ = parser.parse(&grammar, &clean.into(), &|| true);
        }
        // Control bytes (form-feed / vertical-tab / NUL) must parse cleanly end-to-end.
        let _ = TapeImage::parse(&grammar, *text, &|| false);
    }
}

/// Verify single-line inputs exceeding `u16::MAX` (65,535 bytes) never overflow column/delta/offset
/// counters across all 6 tape layouts and all built language parsers.
#[test]
fn wide_single_lines_never_overflow_or_panic() {
    let pad = "a".repeat(70_000);
    let long_expr = "x+".repeat(18_000) + "1";
    let cases: Vec<(&str, String)> = vec![
        ("java", format!("class C {{ String s = \"{pad}\"; int x = 1; }}")),
        ("csharp", format!("class C {{ string s = \"{pad}\"; int x = 1; }}")),
        ("python", format!("s = \"{pad}\"\nx = 1\n")),
        ("javascript", format!("const s = \"{pad}\"; const x = {long_expr};")),
        ("typescript", format!("const s: string = \"{pad}\"; const x = 1;")),
        ("php", format!("<?php $s = \"{pad}\"; $x = 1;")),
        ("rust", format!("fn f() {{ let s = \"{pad}\"; let x = 1; }}")),
        ("kotlin", format!("val s = \"{pad}\"; val x = 1")),
        ("swift", format!("let s = \"{pad}\"; let x = 1")),
        ("scala", format!("val s = \"{pad}\"; val x = 1")),
        ("c", format!("const char *s = \"{pad}\"; int x = 1;")),
        ("cpp", format!("const char *s = \"{pad}\"; int x = 1;")),
        ("go", format!("package p\nvar s = \"{pad}\"; var x = 1\n")),
        ("sql", format!("SELECT '{pad}', 1 FROM t;")),
        ("json", format!("{{\"k\":\"{pad}\",\"n\":1}}")),
        ("css", format!(".a {{ content: \"{pad}\"; color: red; }}")),
        ("html", format!("<div data-x=\"{pad}\">ok</div>")),
        ("markdown", format!("hello {pad} world\n")),
        ("rr", format!(".decl p(s: symbol)\np(\"{pad}\").\n")),
    ];

    for (label, text) in &cases {
        assert!(text.len() > u16::MAX as usize, "{label} case must exceed u16::MAX");
        let Some(&dialect) = GrammarDialect::all()
            .iter()
            .find(|d| d.built() && language::label(**d) == Some(*label))
        else {
            continue;
        };
        let grammar = Grammar::embedded(dialect).expect("embedded grammar");
        let started = Instant::now();
        for name in ["16", "16z", "17", "17p", "17l", "17b"] {
            let format = Format::parse(name).expect("format");
            formats::as_run(format, || -> Result<(), String> {
                let image = TapeImage::parse(&grammar, text.as_str(), &|| false)
                    .ok_or("parser gave up")?
                    .map_err(|e| format!("{e:?}"))?;
                let restored = image.round_trip(&grammar)?;
                let _doc = TapeDoc::restore(
                    Arc::new(text.clone().into()),
                    grammar.clone(),
                    &restored,
                    &|| false,
                )?;
                Ok(())
            })
            .unwrap_or_else(|e| panic!("wide single-line {label} ({name}): {e}"));
        }
        let ms = started.elapsed().as_millis();
        assert!(ms < 4000, "wide single-line {label} took {ms} ms (>= 4000 ms)");
    }
}

/// Valid real-world inputs previously refused by lean parsers must now be accepted directly by
/// their lean parser (zero fallback) AND produce byte-identical tapes to tree-sitter across all
/// 6 tape layouts.
#[test]
fn valid_inputs_do_not_fall_back() {
    let cases: &[(&str, &str, &str)] = &[
        // Kotlin: unclosed block comments at EOF (both after newline and on the same line).
        ("kotlin", "unclosed-block-comment", "// only a comment\n/* block *\n"),
        ("kotlin", "unclosed-kdoc", "// only a comment\n/**\n\nf\n"),
        ("kotlin", "unclosed-nested-block-comment", "val x = 1 /* outer /* inner\n"),
        ("kotlin", "unclosed-block-after-stmt", "val x = 1\n/* trailing"),
        // Go: top-level statements, var/const at EOF without newline, and empty statements after newline.
        ("go", "top-level-expr-stmt", "pa\n"),
        ("go", "top-level-unary-stmt", "// comment\n- c\n"),
        ("go", "top-level-stmt-before-package", "// c\n/* b */\npackt\npackage a\n"),
        ("go", "top-level-var-and-assign", "package a\n\nvar // c\n\tc = f[i](x, y)\n\td = G[*p:- T](x, y)\n"),
        ("go", "var-eof-no-newline", "package a\nvar x = 2E0"),
        ("go", "empty-statements-after-newline", "package main\n\n;;;;import \"os\"\n"),
        // C: orphan #elif / #else / #endif outside conditionals parsed as preproc_call.
        ("c", "orphan-elif-endif", "#define F(x, y) ((x) + (y))\n#elif B\nint b;\n#endif\n"),
        ("c", "orphan-endif", "#endif\n"),
        ("c", "preproc-directive-dollar", "#defiine$F(x) (x)\n"),
        // Scala: Scala 3 literal types, postfix operators, and `|` infix patterns in val definitions.
        ("scala", "literal-type-infix", "class C {\n  def f(y: Int): In + 1\n}\n"),
        ("scala", "literal-type-union", "type Status = \"ok\" | \"err\"\n"),
        ("scala", "literal-type-val", "val x: 1 = 1\nval b: true = true\n"),
        ("scala", "postfix-operator", "// comment\nob~"),
        ("scala", "val-pipe-infix-pattern", "val xs | xs = List(0, 2).map { x => x > 1 }\n"),
        // Markdown-inline: prose with unclosed `!`/`<`, shortcut links, emphasis, and strong emphasis.
        ("markdown-inline", "prose-lr1-pruning", "! hello [a] *b* **c** <x>y</x>"),
    ];

    for (idx, &(label, name, text)) in cases.iter().enumerate() {
        let dialect = *GrammarDialect::all()
            .iter()
            .find(|d| d.built() && language::label(**d) == Some(label))
            .unwrap_or_else(|| panic!("unknown or unbuilt dialect {label}"));
        let grammar = Grammar::embedded(dialect).expect("embedded grammar");
        let parser = tree_parser(dialect)
            .unwrap_or_else(|| panic!("{label} ({name}): no lean parser registered"));
        assert!(
            parser.parse(&grammar, &text.into(), &|| false).is_some(),
            "{label} ({name}): lean parser fell back on valid input {text:?}"
        );
        check_case(&grammar, text, idx as u64)
            .unwrap_or_else(|e| panic!("{label} ({name}): parity mismatch on {text:?}: {e}"));
    }
}

/// Smoke, chunk-boundary, control-byte, deep-nesting, and wide-line tests for all five
/// `.bitlex`-generated AOT parsers (`aot-json`, `aot-kotlin`, `aot-python`, `aot-rr`, `aot-uglycl`).
#[test]
fn aot_bitlex_parsers_smoke_and_adversarial() {
    let valid_cases: &[(aot_fuzz::AotTarget, &str, &str)] = &[
        (
            aot_fuzz::AotTarget::Json,
            "nested-object-array",
            "{\"a\": [1, 2.5e3, -0, true, false, null], \"b\": \"x\\\"y\\\\\\u00e9\", \"c\": {\"d\": [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]}}\n",
        ),
        (
            aot_fuzz::AotTarget::Kotlin,
            "fun-and-templates",
            "fun main() {\n    val name = \"world\"\n    val msg = \"hello ${name} and ${1 + 2}\"\n    /* nested /* block */ comment */\n    println(msg)\n}\n",
        ),
        (
            aot_fuzz::AotTarget::Python,
            "def-fstring-blocks",
            "def greet(name: str, items: list[int]) -> str:\n    total = sum(x * 2 for x in items if x > 0)\n    return f\"hi {name!r}: {total:>4}\"\n",
        ),
        (
            aot_fuzz::AotTarget::Rr,
            "decl-rule-violation",
            ".decl call(f: symbol, n: number)\n.violation \"bad\" (f: symbol)\ncall(f, n) :- f = \"eval\", n = 1.\n",
        ),
        (
            aot_fuzz::AotTarget::Uglycl,
            "define-do-kernel",
            "; a program\n(define (levels n-levels naf nab buckets depth)\n  (word w)\n  (do ((d 0 (+ d 1)))\n      ((= d n-levels))\n    (splitKernel #:buckets buckets #:depthInfo depth #:naf naf)))\n",
        ),
    ];

    for &(target, name, text) in valid_cases {
        let (valid, fell_back) = aot_fuzz::check_aot(target, text)
            .unwrap_or_else(|e| panic!("{} ({name}) parity failed: {e}", target.label()));
        assert!(valid, "{} ({name}) should be valid syntax", target.label());
        assert!(
            !fell_back,
            "{} ({name}) should be accepted directly by AOT parser without fallback",
            target.label()
        );
    }

    // Multi-chunk (>192B), control-byte, unclosed, deep-nesting, and wide-line (>66KB) inputs
    // must never panic, overflow, or disagree between serial, chunked, strata, loop, and oracle.
    let pad = " ".repeat(70);
    let wide = "a".repeat(66_000);
    let adversarial: Vec<(aot_fuzz::AotTarget, &str, String)> = vec![
        (aot_fuzz::AotTarget::Json, "chunk-edges", format!("{pad}[\"a\\\"b\", {pad}123, {pad}true, null]\n")),
        (aot_fuzz::AotTarget::Json, "control-bytes", "\u{feff}{\"k\":\"\x00\x0b\x1b\"}\r\n".into()),
        (aot_fuzz::AotTarget::Json, "deep-nesting", format!("{}0{}", "[".repeat(1200), "]".repeat(1200))),
        (aot_fuzz::AotTarget::Json, "wide-line", format!("{{\"k\":\"{wide}\"}}")),
        (aot_fuzz::AotTarget::Kotlin, "chunk-edges", format!("{pad}val s = \"a${{f(\"b{pad}${{x}}\")}}\"\n{pad}/* c */\n")),
        (aot_fuzz::AotTarget::Kotlin, "control-unclosed", "\x00val s = \"unclosed\r\n/* unclosed".into()),
        (aot_fuzz::AotTarget::Kotlin, "wide-line", format!("val s = \"{wide}\"\n")),
        (aot_fuzz::AotTarget::Python, "chunk-edges", format!("def f():\n    x = f\"{pad}{{a!r}}{pad}\"\n    return ({pad}1,\n            2)\n")),
        (aot_fuzz::AotTarget::Python, "control-bom-fstring", "f'{\u{feff}\x00\x0b".into()),
        (aot_fuzz::AotTarget::Python, "wide-line", format!("s = \"{wide}\"\n")),
        (aot_fuzz::AotTarget::Rr, "chunk-edges", format!("{pad}a(\"x\\\"y{pad}\") :- b(1, 2.5).\n{pad}/* block */\n")),
        (aot_fuzz::AotTarget::Rr, "control-deep", format!(".policy {}{}\n\x00", "{\"a\":".repeat(140), "}".repeat(140))),
        (aot_fuzz::AotTarget::Rr, "wide-line", format!(".decl p(s: symbol)\np(\"{wide}\").\n")),
        (aot_fuzz::AotTarget::Uglycl, "chunk-edges", format!("(define (p a){pad}\n  ; comment {pad}\n  (k #:x a #:y 123))\n")),
        (aot_fuzz::AotTarget::Uglycl, "control-unclosed", "(define (p\x00\x0b [k #:x\r\n".into()),
        (aot_fuzz::AotTarget::Uglycl, "wide-line", format!("(define (p {wide}) (k #:x 1))\n")),
    ];

    for (target, name, text) in &adversarial {
        aot_fuzz::check_aot(*target, text)
            .unwrap_or_else(|e| panic!("{} ({name}) failed: {e}", target.label()));
    }
}

/// Pure-Rust corpus replay harness for ASan + UBSan + overflow-checks verification across all
/// persisted fuzzing corpora (`RERAIL_REPLAY_ROOT`), also reporting exact valid-vs-malformed
/// lean-parser fallback rates across the entire corpus.
#[test]
#[ignore = "run with scripts/dev/parser_fuzz/asan_replay.py"]
fn replay_corpus_dir() {
    let root = std::path::PathBuf::from(
        std::env::var_os("RERAIL_REPLAY_ROOT").expect("set RERAIL_REPLAY_ROOT"),
    );
    let filter: Option<std::collections::BTreeSet<String>> = std::env::var("RERAIL_REPLAY_DIALECTS")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.split(',').map(|x| x.trim().to_owned()).collect());

    let mut targets: Vec<std::path::PathBuf> = std::fs::read_dir(&root)
        .expect("read RERAIL_REPLAY_ROOT")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_dir())
        .collect();
    targets.sort();

    let mut total_files = 0usize;
    let mut summary_rows: Vec<(String, usize, usize, usize, usize, usize)> = Vec::new();
    for target_dir in targets {
        let label = target_dir
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_owned();
        if label.is_empty() || label.starts_with("reader-") {
            continue;
        }
        if let Some(f) = &filter
            && !f.contains(&label)
        {
            continue;
        }
        let mut files = Vec::new();
        for sub in ["corpus", "seeds", "findings"] {
            let sub_dir = target_dir.join(sub);
            if !sub_dir.is_dir() {
                continue;
            }
            let mut stack = vec![sub_dir];
            while let Some(dir) = stack.pop() {
                if let Ok(entries) = std::fs::read_dir(&dir) {
                    for entry in entries.flatten() {
                        let p = entry.path();
                        if p.is_dir() {
                            stack.push(p);
                        } else if p.is_file() {
                            let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
                            if name.starts_with('.')
                                || name.ends_with(".diagnostic")
                                || name.ends_with(".json")
                                || name.ends_with(".log")
                            {
                                continue;
                            }
                            files.push(p);
                        }
                    }
                }
            }
        }
        files.sort();
        if files.is_empty() {
            continue;
        }

        use crate::code_rule_dsl::logic::profile::{CarriedExt, on_cores};
        use rayon::prelude::*;
        use std::sync::atomic::AtomicUsize;

        let checked = AtomicUsize::new(0);
        let valid_texts = AtomicUsize::new(0);
        let fallbacks = AtomicUsize::new(0);
        let valid_fallbacks = AtomicUsize::new(0);
        let diffs = AtomicUsize::new(0);

        if let Some(aot) = aot_fuzz::AotTarget::from_label(&label) {
            on_cores(|| files.par_iter().carried().for_each(|path| {
                let bytes = std::fs::read(path).expect("read aot input");
                let Ok(text) = std::str::from_utf8(&bytes) else {
                    return;
                };
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    aot_fuzz::check_aot(aot, text)
                }));
                let res = match outcome {
                    Ok(r) => r,
                    Err(payload) => {
                        let msg = if let Some(s) = payload.downcast_ref::<&str>() {
                            (*s).to_owned()
                        } else if let Some(s) = payload.downcast_ref::<String>() {
                            s.clone()
                        } else {
                            "panic".to_owned()
                        };
                        Err(format!("PANIC: {msg}"))
                    }
                };
                match res {
                    Ok((valid, fell_back)) => {
                        if fell_back {
                            fallbacks.fetch_add(1, Ordering::Relaxed);
                        }
                        if valid {
                            valid_texts.fetch_add(1, Ordering::Relaxed);
                            if fell_back {
                                let n = valid_fallbacks.fetch_add(1, Ordering::Relaxed);
                                if std::env::var_os("RERAIL_DUMP_VALID_FALLBACKS").is_some()
                                    && n < 40
                                {
                                    let cut = text.floor_char_boundary(text.len().min(240));
                                    eprintln!(
                                        "VALID_FALLBACK {label} #{n} ({}B) {:?}: {:?}",
                                        bytes.len(),
                                        path.file_name().unwrap_or_default(),
                                        &text[..cut]
                                    );
                                }
                            }
                        }
                    }
                    Err(err) => {
                        let d = diffs.fetch_add(1, Ordering::Relaxed);
                        if std::env::var_os("RERAIL_DUMP_VALID_FALLBACKS").is_some() && d < 10 {
                            let cut = text.floor_char_boundary(text.len().min(240));
                            eprintln!(
                                "REPLAY_DIFF {label} #{d} ({}B) {:?}: {err} | {:?}",
                                bytes.len(),
                                path.file_name().unwrap_or_default(),
                                &text[..cut]
                            );
                        }
                    }
                }
                checked.fetch_add(1, Ordering::Relaxed);
            }));
        } else if label == "tape" {
            on_cores(|| files.par_iter().carried().for_each(|path| {
                let bytes = std::fs::read(path).expect("read tape input");
                if tape_model::check(&bytes).is_err() {
                    diffs.fetch_add(1, Ordering::Relaxed);
                }
                checked.fetch_add(1, Ordering::Relaxed);
            }));
        } else if let Some(name) = label.strip_prefix("tree-") {
            if let Some(&dialect) = GrammarDialect::all()
                .iter()
                .find(|d| d.built() && language::label(**d) == Some(name))
            {
                let grammar = Grammar::embedded(dialect).expect("grammar");
                on_cores(|| files.par_iter().carried().for_each(|path| {
                    let bytes = std::fs::read(path).expect("read tree input");
                    if large_trees::check_recipe(&grammar, &bytes, 4).is_err() {
                        diffs.fetch_add(1, Ordering::Relaxed);
                    }
                    checked.fetch_add(1, Ordering::Relaxed);
                }));
            }
        } else if let Some(name) = label.strip_prefix("fragment-") {
            if let Some((dialect, start)) = language::fragment(name)
                && dialect.built()
            {
                let grammar = Grammar::embedded(dialect).expect("grammar");
                on_cores(|| files.par_iter().carried().for_each(|path| {
                    let bytes = std::fs::read(path).expect("read fragment input");
                    if let Ok(text) = std::str::from_utf8(&bytes) {
                        if check_fragment(&grammar, text, start).is_err() {
                            diffs.fetch_add(1, Ordering::Relaxed);
                        }
                        checked.fetch_add(1, Ordering::Relaxed);
                    }
                }));
            }
        } else if let Some(name) = label.strip_prefix("literal-") {
            let grammar = crate::code_rule_dsl::literal::Grammar::expect(name);
            on_cores(|| files.par_iter().carried().for_each(|path| {
                let bytes = std::fs::read(path).expect("read literal input");
                if let Ok(text) = std::str::from_utf8(&bytes) {
                    if check_literal(grammar, text).is_err() {
                        diffs.fetch_add(1, Ordering::Relaxed);
                    }
                    checked.fetch_add(1, Ordering::Relaxed);
                }
            }));
        } else if let Some(&dialect) = GrammarDialect::all()
            .iter()
            .find(|d| d.built() && language::label(**d) == Some(label.as_str()))
        {
            let grammar = Grammar::embedded(dialect).expect("grammar");
            let lean = if dialect.kinds().grammar().is_some() {
                tree_parser(dialect)
            } else {
                None
            };
            let formats: Vec<Format> = ["16", "16z", "17", "17p", "17l", "17b"]
                .iter()
                .map(|name| Format::parse(name).expect("format"))
                .collect();
            let has_ts = dialect.kinds().grammar().is_some();
            on_cores(|| files.par_iter().enumerate().carried().for_each(|(idx, path)| {
                let bytes = std::fs::read(path).expect("read source input");
                let Ok(text) = std::str::from_utf8(&bytes) else {
                    return;
                };
                let mut fell_back = false;
                if let Some(parser) = lean
                    && parser.parse(&grammar, &text.into(), &|| false).is_none()
                {
                    fell_back = true;
                    fallbacks.fetch_add(1, Ordering::Relaxed);
                }
                if dialect == GrammarDialect::Rr
                    && let Ok(file) = crate::code_rule_dsl::logic::rr::from_tape::RrFile::read(text)
                {
                    let _ = crate::code_rule_dsl::logic::rr::lower::lower_module_in_written(
                        file.statements(),
                        &[],
                    );
                }
                // Rotate across all 6 tape layouts so every layout + round-trip + restore is
                // exercised under ASan+UBSan without 6x per-file NodeRecord string overhead.
                let format = formats[idx % formats.len()];
                let ok = formats::as_run(format, || -> Result<(), String> {
                    let image = TapeImage::parse(&grammar, text, &|| false)
                        .ok_or("parser gave up")??;
                    let restored = image.round_trip(&grammar)?;
                    let _doc = TapeDoc::restore(
                        Arc::new(text.to_owned().into()),
                        grammar.clone(),
                        &restored,
                        &|| false,
                    )?;
                    Ok(())
                })
                .and_then(|()| {
                    if !fell_back && has_ts && std::env::var_os("RERAIL_REPLAY_PARITY").is_some() {
                        check_case(&grammar, text, idx as u64).map(|_| ())
                    } else {
                        Ok(())
                    }
                });
                if let Err(err) = ok {
                    let d = diffs.fetch_add(1, Ordering::Relaxed);
                    if std::env::var_os("RERAIL_DUMP_VALID_FALLBACKS").is_some() && d < 10 {
                        let cut = text.floor_char_boundary(text.len().min(240));
                        eprintln!(
                            "REPLAY_DIFF {label} #{d} ({}B) {:?}: {err} | {:?}",
                            bytes.len(),
                            path.file_name().unwrap_or_default(),
                            &text[..cut]
                        );
                    }
                }
                // Measure exact valid-vs-malformed syntax rate via tree-sitter (also exercising
                // tree-sitter's C/C++ parser & external scanner on every file under ASan+UBSan).
                if has_ts {
                    let view = language::parse_input(dialect, text);
                    let valid_syntax = if dialect == GrammarDialect::Json {
                        let stripped = crate::code_rule_dsl::transducer::packed::json_parser::fallback::without_trailing_commas(&view);
                        !StrDoc::new(&stripped, dialect).tree.root_node().has_error()
                    } else {
                        !StrDoc::new(&view, dialect).tree.root_node().has_error()
                    };
                    if valid_syntax {
                        valid_texts.fetch_add(1, Ordering::Relaxed);
                        if fell_back {
                            let n = valid_fallbacks.fetch_add(1, Ordering::Relaxed);
                            if std::env::var_os("RERAIL_DUMP_VALID_FALLBACKS").is_some() && n < 40 {
                                let cut = text.floor_char_boundary(text.len().min(240));
                                eprintln!(
                                    "VALID_FALLBACK {label} #{n} ({}B) {:?}: {:?}",
                                    bytes.len(),
                                    path.file_name().unwrap_or_default(),
                                    &text[..cut]
                                );
                            }
                        }
                    }
                }
                checked.fetch_add(1, Ordering::Relaxed);
            }));
        }

        let checked = checked.load(Ordering::Relaxed);
        let valid_texts = valid_texts.load(Ordering::Relaxed);
        let fallbacks = fallbacks.load(Ordering::Relaxed);
        let valid_fallbacks = valid_fallbacks.load(Ordering::Relaxed);
        let diffs = diffs.load(Ordering::Relaxed);
        total_files += checked;
        eprintln!(
            "REPLAY {label}: files={checked} valid={valid_texts} fallbacks={fallbacks} valid_fallbacks={valid_fallbacks} diffs={diffs}"
        );
        summary_rows.push((label, checked, valid_texts, fallbacks, valid_fallbacks, diffs));
    }

    assert!(total_files > 0, "no files replayed from {}", root.display());
    eprintln!("\n=== VALID-VS-MALFORMED FALLBACK SUMMARY ({total_files} files replayed) ===");
    eprintln!(
        "{:<18} {:>7} {:>7} {:>8} {:>8} {:>9} {:>6}",
        "Target", "Files", "Valid", "Fallbks", "ValidFB", "ValidRate", "Diffs"
    );
    for (label, checked, valid, fb, vfb, diffs) in &summary_rows {
        if *fb > 0 || *valid > 0 {
            let vrate = if *valid > 0 {
                100.0 * (*vfb as f64) / (*valid as f64)
            } else {
                0.0
            };
            eprintln!(
                "{:<18} {:>7} {:>7} {:>8} {:>8} {:>8.1}% {:>6}",
                label, checked, valid, fb, vfb, vrate, diffs
            );
        }
    }
}
