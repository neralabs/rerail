//! Checked-in TDD regression cases promoted from parser and tape fuzzing findings.
//!
//! Every entry in `fuzz_regressions.jsonl` is also loaded as a starting seed by
//! `scripts/dev/fuzz-parsers`, so fixed bugs remain permanently guarded in unit tests
//! and continue guiding future fuzzing campaigns.
//!
//! Filter a single case or dialect during TDD with `RERAIL_REGRESSION_FILTER=<id-or-dialect>`.

use super::*;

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

fn check_regression(case: &RegressionCase) -> Result<(), String> {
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
    check_case(&grammar, &case.text, seed).map(|_| ())
}

#[test]
fn fuzz_regressions_pass() {
    let filter = std::env::var("RERAIL_REGRESSION_FILTER").ok();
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
        if let Err(err) = check_regression(case) {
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
