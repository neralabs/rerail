//! npm's version ranges, as eslint-plugin-n compares a configured Node range to a supported one: node-semver 7's
//! grammar, by the one definition the delta engine runs too (`rerail_delta_twins::functions::semver`).
//!
//! `semver/subset_cases.json` holds node-semver 7.8.5's own answers, recorded by
//! `scripts/generate/semver/semver-subset-cases.mjs`. The tests hold the grammar to them, but for the malformed ranges
//! node-semver's regex rewrites take by accident (`NOT_NODE_SEMVERS`, each with the grammar's answer).

use rerail_delta_twins::functions::semver;

/// Test-only tallies, per thread, of the work a range does that must stay bounded on the untrusted ranges manifests
/// give.
#[cfg(any(test, feature = "test-hooks"))]
pub mod tally {
    use std::cell::Cell;

    thread_local! {
        /// `Range::parse` calls.
        pub static PARSES: Cell<usize> = const { Cell::new(0) };
        /// `Range::is_subset_of` calls.
        pub static SUBSETS: Cell<usize> = const { Cell::new(0) };
    }
}

/// A range, parsed: its text, which `semver` reads again for each question.
#[derive(Clone, Debug)]
pub struct Range {
    text: String,
}

impl Range {
    /// `new Range(text)`; `None` for a text outside the grammar.
    pub fn parse(text: &str) -> Option<Self> {
        #[cfg(any(test, feature = "test-hooks"))]
        tally::PARSES.set(tally::PARSES.get() + 1);
        semver::valid(text.as_bytes()).then(|| Self {
            text: text.to_owned(),
        })
    }

    /// `subset(self, dom)`: whether every version `self` admits `dom` admits too.
    pub fn is_subset_of(&self, dom: &Range) -> bool {
        #[cfg(any(test, feature = "test-hooks"))]
        tally::SUBSETS.set(tally::SUBSETS.get() + 1);
        semver::subset(self.text.as_bytes(), dom.text.as_bytes()) == Some(true)
    }

    /// The text: ranges of the same text answer alike.
    pub fn text(&self) -> &str {
        &self.text
    }
}

#[cfg(test)]
pub mod tests {
    use super::{Range, semver};
    use std::cell::Cell;

    /// `[configured, given, subset(new Range(configured), given)]` and `[text, parses]`, recorded
    /// from node-semver 7.8.5.
    const CASES: &str = include_str!("subset_cases.json");

    /// The recorded ranges outside the grammar that node-semver's regex rewrites take by accident, and the grammar's
    /// answer to `validRange` for each: a `*` stuck to a version (`replaceStars` drops it), an operator alone before
    /// another, build metadata apart from its version or twice over.
    const NOT_NODE_SEMVERS: &[(&str, bool)] = &[
        ("1.2.3*", false),
        ("~ > 1.2", false),
        ("1.2.3 +build", false),
        ("1.2.3+build.1+build.2", false),
    ];

    #[test]
    fn matches_node_semver_but_its_accidents() {
        let cases: serde_json::Value = serde_json::from_str(CASES).unwrap();
        let differs = |text: &str| {
            NOT_NODE_SEMVERS
                .iter()
                .find(|(t, _)| *t == text)
                .map(|&(_, v)| v)
        };
        let mut wrong = Vec::new();
        for case in cases["valid"].as_array().unwrap() {
            let (text, recorded) = (case[0].as_str().unwrap(), case[1].as_bool().unwrap());
            let expected = differs(text).unwrap_or(recorded);
            if Range::parse(text).is_some() != expected {
                wrong.push(format!("parse {text:?}: expected valid = {expected}"));
            }
        }
        for case in cases["subset"].as_array().unwrap() {
            let (configured, given) = (case[0].as_str().unwrap(), case[1].as_str().unwrap());
            if differs(configured).is_some() || differs(given).is_some() {
                continue;
            }
            let expected = case[2].as_bool().unwrap();
            let (Some(sub), Some(dom)) = (Range::parse(configured), Range::parse(given)) else {
                wrong.push(format!("subset {configured:?} {given:?}: does not parse"));
                continue;
            };
            if sub.is_subset_of(&dom) != expected {
                wrong.push(format!(
                    "subset {configured:?} {given:?}: expected {expected}"
                ));
            }
        }
        assert!(
            wrong.is_empty(),
            "{} wrong:\n{}",
            wrong.len(),
            wrong.join("\n")
        );
    }

    /// A range repeating its comparators answers `subset` as it does without the repeats; a null set among them is
    /// the range alone.
    #[test]
    fn a_range_keeps_each_comparator_once() {
        let range = Range::parse(">=1.2.0 <2.0.0 >=1.2.0 >1.0.0 <2.0.0").unwrap();
        assert!(range.is_subset_of(&Range::parse(">=1.0.0 <3.0.0").unwrap()));
        assert!(!range.is_subset_of(&Range::parse(">=1.3.0").unwrap()));
        let null = Range::parse(">=1.2.0 >=1.2.0 <0.0.0-0 >=3.0.0").unwrap();
        assert!(null.is_subset_of(&Range::parse("<0.0.0-0").unwrap()));
    }

    /// A manifest's `engines.node` is untrusted, so a range of 50,000 distinct comparators parses, and is a subset,
    /// in reads linear in its length.
    #[test]
    fn a_range_of_many_comparators_parses_in_linear_work() {
        let text = (0..50_000)
            .map(|minor| format!(">=1.{minor}.0"))
            .collect::<Vec<_>>()
            .join(" ");
        let reads = Cell::new(0);
        assert!(semver::valid_reads(text.as_bytes(), &reads));
        assert!(
            reads.get() <= 8 * text.len() as u64,
            "{} reads of {} bytes",
            reads.get(),
            text.len()
        );
        let reads = Cell::new(0);
        assert_eq!(
            semver::subset_reads(text.as_bytes(), b">=1.0.0", &reads),
            Some(true)
        );
        assert!(
            reads.get() <= 32 * text.len() as u64,
            "{} reads of {} bytes",
            reads.get(),
            text.len()
        );
    }

    /// A configured range of many `||` versions is checked against a range of a few alternatives in reads of at most
    /// a constant times alts(a)·|b| + alts(b)·|a|.
    #[test]
    fn a_long_alternation_is_a_subset_in_bounded_reads() {
        let configured = (0..1_000)
            .map(|minor| format!("1.{minor}.0"))
            .collect::<Vec<_>>()
            .join(" || ");
        for (given, expected) in [
            (">=0.0.0 <0.1.0 || >=1.0.0 <2.0.0", true),
            (">=1.0.0 <1.500.0 || >=3.0.0", false),
            ("*", true),
        ] {
            let reads = Cell::new(0);
            assert_eq!(
                semver::subset_reads(configured.as_bytes(), given.as_bytes(), &reads),
                Some(expected),
                "{given}"
            );
            let bound = 1_000 * given.len() + 3 * configured.len();
            assert!(
                reads.get() <= 16 * bound as u64,
                "{} reads, bound {bound}",
                reads.get()
            );
        }
    }
}
