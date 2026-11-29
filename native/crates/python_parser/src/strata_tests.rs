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
