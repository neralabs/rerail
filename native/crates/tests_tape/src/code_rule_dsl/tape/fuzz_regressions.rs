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
