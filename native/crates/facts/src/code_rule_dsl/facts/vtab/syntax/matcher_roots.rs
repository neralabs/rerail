//! The `ast` matchers' roots kept by matcher and tape (decision 0107): each matcher's roots over a tape found once a
//! run, and saved with the file's memo entry for a later run that evaluates the file again.
//!
//! Two phases' programs lower the same `ast` text apart and run it over the same tapes: on callreal (291 files) a cold
//! run asked 10,143 matcher-tapes, and 4,905 of them a phase before had found (the wave's root search 932 samples
//! without, 501 with). A later run reads a file's saved roots where it evaluates the file whose entry it found (a
//! rule's edit, decision 0225 §2): the matchers its edit did not change find nothing again.
//!
//! A matcher is named by its structural identity's first sixteen bytes (`LoweredMatcher::identity`), a tape by its
//! file's path: in a run a path has one content (a guest has no wave of its own), and an entry is read only for its
//! content. Roots are tape preorder, four bytes each, as the wave gives them.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// A file's memo entry's relation of its matchers' roots, one value a row: for each matcher, its identity's two words
/// and its roots' count, then the roots as LEB128 deltas (each root less the one before, the first less -1), eight
/// bytes a word, little-endian, the last padded with zeros. About a byte and a half a root on callreal; as rows of
/// `(matcher, root)` it was 24 bytes a root, 8.2 MB of a cold run's 118.6 MB memo. Not `own:`: a hit read for its
/// outputs alone does not decode it.
pub const ROOTS: &str = "roots:ast";

/// The run's roots, by matcher identity and path.
#[derive(Default)]
pub struct Kept(Mutex<HashMap<([i64; 2], u64), Arc<[u32]>>>);

/// Whether the run keeps its matchers' roots (`RERAIL_MATCHER_ROOTS_KEPT=off`: not).
pub fn on() -> bool {
    std::env::var("RERAIL_MATCHER_ROOTS_KEPT").map_or(true, |v| v != "off")
}

/// Whether a file's entry saves its roots, and a later run reads them (`RERAIL_MATCHER_ROOTS_SAVED=off`: not). Only
/// where the run keeps them.
pub fn saved() -> bool {
    on() && std::env::var("RERAIL_MATCHER_ROOTS_SAVED").map_or(true, |v| v != "off")
}

/// A matcher identity's words, as the store names it.
pub fn words(identity: &[u8; 32]) -> [i64; 2] {
    [i64::from_le_bytes(identity[..8].try_into().expect("8 bytes")), i64::from_le_bytes(identity[8..16].try_into().expect("8 bytes"))]
}

/// A path's key.
pub fn path_key(path: &str) -> u64 {
    std::hash::BuildHasher::hash_one(&rustc_hash::FxBuildHasher, path)
}

/// The run's own (`local`), never its caller's object (`shared`): that one an owner process, or a test's thread, hands to
/// every run it makes, and a path's content is one only within a run. Outside a run, none kept.
fn kept() -> Arc<Kept> {
    crate::code_rule_dsl::logic::profile::local::<Kept>()
}

/// The run's roots of each `(matcher, path)` asked, where it has them.
pub fn get(keys: &[([i64; 2], u64)]) -> Vec<Option<Arc<[u32]>>> {
    let kept = kept();
    let kept = kept.0.lock().unwrap_or_else(|p| p.into_inner());
    keys.iter().map(|k| kept.get(k).cloned()).collect()
}

/// Kept for the run: each matcher's roots at a path.
pub fn put(found: impl IntoIterator<Item = (([i64; 2], u64), Arc<[u32]>)>) {
    let kept = kept();
    kept.0.lock().unwrap_or_else(|p| p.into_inner()).extend(found);
}

/// The roots the run holds at `path` of the matchers `of` (a program's), as an entry's `ROOTS` values (matchers in
/// `of`'s order).
pub fn rows_of(path: &str, of: &[[i64; 2]]) -> Vec<i64> {
    let p = path_key(path);
    let kept = kept();
    let kept = kept.0.lock().unwrap_or_else(|p| p.into_inner());
    let mut out = Vec::new();
    let mut bytes: Vec<u8> = Vec::new();
    for m in of {
        let Some(roots) = kept.get(&(*m, p)) else { continue };
        out.extend([m[0], m[1], roots.len() as i64]);
        bytes.clear();
        let mut prev = -1i64;
        for &r in roots.iter() {
            let mut d = (i64::from(r) - prev) as u64;
            prev = i64::from(r);
            loop {
                let low = (d & 0x7f) as u8;
                d >>= 7;
                if d == 0 {
                    bytes.push(low);
                    break;
                }
                bytes.push(low | 0x80);
            }
        }
        out.extend(bytes.chunks(8).map(|w| {
            let mut word = [0u8; 8];
            word[..w.len()].copy_from_slice(w);
            i64::from_le_bytes(word)
        }));
    }
    out
}

/// An entry's `ROOTS` values (`rows_of`) at `path`, kept for the run; how many matchers'. None where they do not
/// decode.
pub fn load(path: &str, values: &[i64]) -> Option<usize> {
    let p = path_key(path);
    let mut by: Vec<(([i64; 2], u64), Arc<[u32]>)> = Vec::new();
    let mut at = 0;
    while at < values.len() {
        let [w0, w1, n] = *values.get(at..at + 3)? else { return None };
        at += 3;
        let n = usize::try_from(n).ok()?;
        let mut roots = Vec::with_capacity(n);
        let (mut prev, mut d, mut shift) = (-1i64, 0u64, 0u32);
        let mut words = 0;
        'read: while roots.len() < n {
            let word = values.get(at + words)?.to_le_bytes();
            words += 1;
            for byte in word {
                d |= u64::from(byte & 0x7f) << shift;
                if byte & 0x80 != 0 {
                    shift += 7;
                    continue;
                }
                prev += d as i64;
                roots.push(u32::try_from(prev).ok()?);
                (d, shift) = (0, 0);
                if roots.len() == n {
                    break 'read;
                }
            }
        }
        at += words;
        by.push((([w0, w1], p), Arc::from(roots)));
    }
    let n = by.len();
    put(by);
    Some(n)
}

#[cfg(test)]
mod tests {
    /// A path's roots made into an entry's rows and read back are the same, a matcher that found none with them; a
    /// long run of roots, deltas of one byte and of several, spans words.
    #[test]
    fn a_paths_roots_are_saved_as_rows_and_read_back() {
        assert!(super::get(&[([1, 2], super::path_key("x.py"))])[0].is_none());
        super::put([(([1, 2], super::path_key("x.py")), std::sync::Arc::from(vec![5u32]))]);
        assert!(super::get(&[([1, 2], super::path_key("x.py"))])[0].is_none(), "outside a run, none kept");
        let _run = crate::code_rule_dsl::logic::profile::test_run();
        let (a, b) = ([1i64, 2], [3i64, 4]);
        super::put([((a, super::path_key("x.py")), std::sync::Arc::from(vec![5u32, 9])), ((b, super::path_key("x.py")), std::sync::Arc::from(Vec::<u32>::new())), ((a, super::path_key("y.py")), std::sync::Arc::from(vec![1u32]))]);
        let rows = super::rows_of("x.py", &[b, a, [7, 7]]);
        // b's none; a's two, 5 and 9 as deltas 6 and 4 in one word.
        assert_eq!(rows, vec![3, 4, 0, 1, 2, 2, 6 | 4 << 8]);
        assert_eq!(super::load("z.py", &rows), Some(2));
        let got = super::get(&[(a, super::path_key("z.py")), (b, super::path_key("z.py"))]);
        assert_eq!(got[0].as_deref(), Some(&[5u32, 9][..]));
        assert_eq!(got[1].as_deref(), Some(&[][..]));
        let many: Vec<u32> = (0..100u32).map(|i| i * i * 37).collect();
        super::put([((a, super::path_key("w.py")), std::sync::Arc::from(many.clone()))]);
        let rows = super::rows_of("w.py", &[a]);
        assert!(rows.len() < 3 + 100 * 3 / 8 + 1, "{} values for 100 roots", rows.len());
        assert_eq!(super::load("v.py", &rows), Some(1));
        assert_eq!(super::get(&[(a, super::path_key("v.py"))])[0].as_deref(), Some(&many[..]));
        assert_eq!(super::load("u.py", &rows[..rows.len() - 1]), None, "cut short: none");
    }
}
