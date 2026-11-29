//! The lexer of strata (`rerail_python_aot::strata`, decisions 0698 and 0732), written by the Bitlex compiler from the
//! grammar: each stratum against what it is made of, on the chunked tests' cases and the corpus.

use crate::chunked_tests::{corpus, files};
use rerail_python_aot::{padded, strata};

/// Where stratum 1 of each text is not its bytes' classes and escapes.
fn classes_differ(texts: &[String]) -> Vec<String> {
    texts.iter().enumerate().filter_map(|(i, t)| strata::classes_differ(&padded(t.as_bytes()), t.len()).map(|w| format!("text {i}: {w}"))).collect()
}

#[test]
fn stratum_1_is_the_classes() {
    let bad = classes_differ(&files());
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
#[ignore = "the corpus: RERAIL_PYTHON_CORPUS"]
fn corpus_stratum_1_is_the_classes() {
    let bad = classes_differ(&corpus());
    assert!(bad.is_empty(), "{}", bad[..bad.len().min(20)].join("\n"));
}

/// Where stratum 2 of a text (its regions' masks) is not the reference evaluator's (`bitlex::eval`): the first mask
/// and byte that differ. None where the evaluator refuses the text.
fn regions_differ(stmts: &[::bitlex::syntax::Stmt], text: &str) -> Option<String> {
    let tables = std::collections::HashMap::new();
    let ev = ::bitlex::eval::Ev::run(stmts, text.as_bytes(), &tables).ok()?;
    let buf = padded(text.as_bytes());
    let b = strata::classes(&buf, text.len());
    let r = strata::regions(text.len(), &b);
    let mut names: Vec<String> = strata::KIND_NAMES.iter().flat_map(|k| [format!("o_{k}"), format!("f_{k}")]).collect();
    names.extend(["hidden", "i_deep", "i_d0", "i_d1"].map(String::from));
    for name in &names {
        let Some(want) = ev.vars.get(name).and_then(|v| match v {
            ::bitlex::eval::Val::M(m) => Some(m),
            _ => None,
        }) else {
            return Some(format!("the evaluator has no `{name}`"));
        };
        let have = strata::region_mask(&r, name).unwrap_or_else(|| panic!("stratum 2 has no `{name}`"));
        for (q, (&h, &w)) in have.iter().zip(&want.w).enumerate() {
            if h != w {
                let i = 64 * q + (h ^ w).trailing_zeros() as usize;
                return Some(format!("`{name}` at byte {i} ({:?}): stratum 2 {}, the evaluator {}", &text[i.saturating_sub(10)..(i + 10).min(text.len())], h >> (i % 64) & 1, w >> (i % 64) & 1));
            }
        }
    }
    None
}

/// Where stratum 2 of each text the evaluator reads is not its regions; the texts it reads are most of them.
fn all_regions_differ(texts: &[String]) -> Vec<String> {
    let stmts = ::bitlex::syntax::parse(crate::GRAMMAR).expect("the grammar");
    let tables = std::collections::HashMap::new();
    let read = texts.iter().filter(|t| ::bitlex::eval::Ev::run(&stmts, t.as_bytes(), &tables).is_ok()).count();
    eprintln!("the evaluator reads {read} of {} texts", texts.len());
    assert!(2 * read > texts.len(), "the evaluator reads {read} of {} texts", texts.len());
    texts.iter().enumerate().filter_map(|(i, t)| regions_differ(&stmts, t).map(|w| format!("text {i}: {w}"))).collect()
}

#[test]
fn stratum_2_is_the_evaluators_regions() {
    let bad = all_regions_differ(&files());
    assert!(bad.is_empty(), "{}", bad[..bad.len().min(20)].join("\n"));
}

#[test]
#[ignore = "the corpus: RERAIL_PYTHON_CORPUS"]
fn corpus_stratum_2_is_the_evaluators_regions() {
    let bad = all_regions_differ(&corpus());
    assert!(bad.is_empty(), "{} files differ:\n{}", bad.len(), bad[..bad.len().min(20)].join("\n"));
}

/// Where stratum 3 of a text (each count's `.eq(0)`, and whether one passes its bound) is not the reference
/// evaluator's. Past a count's bound the file is refused: its zeros are not compared.
fn counts_differ(stmts: &[::bitlex::syntax::Stmt], text: &str) -> Option<String> {
    let tables = std::collections::HashMap::new();
    let ev = ::bitlex::eval::Ev::run(stmts, text.as_bytes(), &tables).ok()?;
    let buf = padded(text.as_bytes());
    let b = strata::classes(&buf, text.len());
    let r = strata::regions(text.len(), &b);
    let (c, over) = strata::counts(text.len(), &b, &r);
    let Some(::bitlex::eval::Val::C(depth)) = ev.vars.get("depth") else { return Some("the evaluator has no `depth`".into()) };
    let want_over = depth.iter().any(|&d| d > 31);
    if over != want_over {
        return Some(format!("past the bound: stratum 3 {over}, the evaluator {want_over}"));
    }
    if over {
        return None;
    }
    for (i, &d) in depth.iter().enumerate() {
        if (c[i / 64].depth0 >> (i % 64) & 1 == 1) != (d == 0) {
            return Some(format!("`depth.eq(0)` at byte {i} ({:?}): the evaluator's depth {d}", &text[i.saturating_sub(10)..(i + 10).min(text.len())]));
        }
    }
    None
}

fn all_counts_differ(texts: &[String]) -> Vec<String> {
    let stmts = ::bitlex::syntax::parse(crate::GRAMMAR).expect("the grammar");
    texts.iter().enumerate().filter_map(|(i, t)| counts_differ(&stmts, t).map(|w| format!("text {i}: {w}"))).collect()
}

#[test]
fn stratum_3_is_the_evaluators_counts() {
    let mut texts = files();
    // Past the bound, a close with none open, and a block of brackets alone.
    texts.push(format!("x = {}{}\n", "(".repeat(32), ")".repeat(32)));
    texts.push(format!("x = {}{}\n", "(".repeat(31), ")".repeat(31)));
    texts.push(")) x = (1)\n] y = [2]\n".to_owned());
    texts.push(format!("{}\n", "([{}])".repeat(40)));
    let bad = all_counts_differ(&texts);
    assert!(bad.is_empty(), "{}", bad[..bad.len().min(20)].join("\n"));
}

#[test]
#[ignore = "the corpus: RERAIL_PYTHON_CORPUS"]
fn corpus_stratum_3_is_the_evaluators_counts() {
    let bad = all_counts_differ(&corpus());
    assert!(bad.is_empty(), "{} files differ:\n{}", bad.len(), bad[..bad.len().min(20)].join("\n"));
}
