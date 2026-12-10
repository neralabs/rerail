//! `core.rerail`'s `clone_line(d, i, l, before, after)` and `@window_key(before, after, n)`: the lines a
//! duplicate-code check counts, and a key for any run of them, so a rule finds repeated blocks without building its
//! windows in Datalog.
//!
//! A line is normalised as `dupsa` normalises it (Jeremy's spike, `native/lab/dupsa/src/lines.rs`, on
//! `jeremybarnes/duplicated-code-spike`), which is `no-duplicate-blocks.rerail`'s rule: its whitespace runs become one
//! space and it is trimmed; it counts unless it is blank, or starts with `//`, `/*` or `*`, or with `#` when the
//! document's language adapter marks `#` as a line comment (`Adapter::HASH_COMMENTS`). dupsa then finds the repeated
//! runs with one suffix array over every file. A relation
//! here is one document's rows, kept until that document changes, so the corpus-wide step stays the rule's: each
//! file gives a key per run of counted lines, and the rule's cross-file part counts the keys.
//!
//! The keys are a polynomial rolling hash mod the Mersenne prime 2^61 - 1. Each counted line is a coefficient (the
//! first 8 bytes of its normalised text's SHA-256, reduced), and a document's prefix after line i is
//! `P(i + 1) = P(i) * BASE + h(i)`. A row holds the prefix before its line and after it, so the key of counted lines
//! i..=j is `after(j) - before(i) * BASE^(j - i + 1)`: two equal runs have equal keys wherever they stand, and two
//! different runs of n lines share one with probability about n / 2^61.

use sha2::Digest;

/// The modulus, 2^61 - 1 (prime): every prefix and key is below it, so it fits an `i64` and is never negative.
const MODULUS: u64 = (1 << 61) - 1;
/// The hash's base: a fixed value below `MODULUS` (the keys must be the same on every machine and in every run).
const BASE: u64 = 0x0BAD_C0DE_5EED_F00D % MODULUS;

/// `a * b mod MODULUS`.
fn mul(a: u64, b: u64) -> u64 {
    let p = u128::from(a) * u128::from(b);
    let folded = (p & u128::from(MODULUS)) + (p >> 61);
    let r = folded as u64;
    if r >= MODULUS { r - MODULUS } else { r }
}

fn add(a: u64, b: u64) -> u64 {
    let s = a + b;
    if s >= MODULUS { s - MODULUS } else { s }
}

fn pow(mut base: u64, mut e: u64) -> u64 {
    let mut out = 1;
    while e > 0 {
        if e & 1 == 1 {
            out = mul(out, base);
        }
        base = mul(base, base);
        e >>= 1;
    }
    out
}

/// `raw` normalised into `into` (whitespace runs one space, trimmed); whether the line counts.
fn normalise(raw: &str, hash: bool, into: &mut String) -> bool {
    into.clear();
    let mut space = false;
    for c in raw.chars() {
        if c.is_whitespace() {
            space = true;
        } else {
            if space && !into.is_empty() {
                into.push(' ');
            }
            space = false;
            into.push(c);
        }
    }
    !(into.is_empty() || into.starts_with("//") || into.starts_with("/*") || into.starts_with('*') || (hash && into.starts_with('#')))
}

fn line_hash(text: &str) -> u64 {
    let digest = sha2::Sha256::digest(text.as_bytes());
    u64::from_be_bytes(digest[..8].try_into().expect("a SHA-256 has 32 bytes")) % MODULUS
}

/// The counted lines of a document from its `lines` (numbered from 1), skipping `#` lines when `hash_comments` is
/// set: each `[i, l, before, after]`, its index among the counted lines from 0, its line number, and the prefix hashes
/// before and after it.
pub fn clone_lines<'a>(hash_comments: bool, lines: impl Iterator<Item = &'a str>) -> Vec<[i64; 4]> {
    let (mut text, mut prefix, mut out) = (String::new(), 0u64, Vec::new());
    for (l, raw) in lines.enumerate() {
        if normalise(raw, hash_comments, &mut text) {
            let after = add(mul(prefix, BASE), line_hash(&text));
            out.push([out.len() as i64, (l + 1) as i64, prefix as i64, after as i64]);
            prefix = after;
        }
    }
    out
}

/// `@window_key(before, after, n)`: the key of the `n` counted lines from the one whose prefix before is `before` to
/// the one whose prefix after is `after`. `None` for `n` below 1 or a prefix outside the hash's range.
pub fn window_key(before: i64, after: i64, n: i64) -> Option<i64> {
    let (Ok(b), Ok(a), Ok(n)) = (u64::try_from(before), u64::try_from(after), u64::try_from(n)) else { return None };
    if b >= MODULUS || a >= MODULUS || n == 0 {
        return None;
    }
    let shifted = mul(b, pow(BASE, n));
    Some(add(a, MODULUS - shifted) as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The key of a run of counted lines is the same wherever the run stands, whatever lies before it, however it is
    /// indented, and with blank and comment lines between its lines; one changed line, or one line more, changes it.
    #[test]
    fn a_runs_key_is_its_lines_alone() {
        let key = |hash_comments: bool, text: &str, from: usize, n: usize| {
            let rows = clone_lines(hash_comments, text.lines());
            window_key(rows[from][2], rows[from + n - 1][3], n as i64).unwrap()
        };
        let run = "let a = 1;\nlet b = 2;\nlet c = 3;\n";
        let here = key(false, run, 0, 3);
        assert_eq!(here, key(false, &format!("fn f() {{\nx();\n{run}}}\n"), 2, 3));
        assert_eq!(here, key(false, "    let   a = 1;\n\n// note\nlet b = 2;\n  /* c */\n\tlet c = 3;\n", 0, 3));
        assert_ne!(here, key(false, "let a = 1;\nlet b = 2;\nlet c = 4;\n", 0, 3));
        assert_ne!(here, key(false, "let a = 1;\nlet b = 2;\nlet c = 3;\nlet d = 4;\n", 0, 4));
    }

    /// `#` starts a comment only when `hash_comments` is set.
    #[test]
    fn a_hash_line_counts_where_hash_is_no_comment() {
        assert_eq!(clone_lines(true, ["x = 1", "# note", "y = 2"].into_iter()).len(), 2);
        assert_eq!(clone_lines(false, ["#field = 1;", "y = 2;"].into_iter()).len(), 2);
    }

    /// Arguments no prefix can hold, and an empty run, give no key.
    #[test]
    fn a_key_outside_the_range_is_none() {
        assert_eq!(window_key(-1, 0, 1), None);
        assert_eq!(window_key(0, MODULUS as i64, 1), None);
        assert_eq!(window_key(0, 0, 0), None);
    }
}
