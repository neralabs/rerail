//! A run's source texts, read once (decision 0300).
//!
//! A cold run over a tree read each source file three times: the observer's digest before phase 1
//! (`world::bytes_digests`), phase 1's builder, and the outer run's builder (its memo lookup before the first wave,
//! then its wave). The digest's read is now the run's one read: the run keeps what it read (`Sources`), hands it to
//! phase 1's run (`Texts::sources`), whose builder borrows each text, and its own builder takes it. A text is used
//! only while its file's stat is the one taken before it was read: a file changed since is read again.

use crate::code_rule_dsl::tape::Text;
use crate::content_store::FileStat;
use crate::code_rule_dsl::tape::Home;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// Upper bound on raw source bytes held across phases by `Sources` (decision 0300): small/medium corpora stay 100%
/// resident (zero re-reads), while huge repositories (e.g. 30k files / 325 MB) hash and release excess texts instead
/// of pinning hundreds of MB of source buffers across all phases.
pub const MAX_HELD_BYTES: usize = 32 << 20;

/// The texts one run read, by the path it read each at: the run's, gone with it.
/// Each is held where it was read into (`placed::placer`: a slab's room where a device reads sources), and every
/// reader shares it there (decision 0353 step 7).
#[derive(Default)]
pub struct Sources {
    entries: parking_lot::Mutex<HashMap<PathBuf, (Option<FileStat>, Arc<Text>)>>,
    bytes: AtomicUsize,
}

impl Sources {
    /// Whether this cache still has budget to retain another file's text.
    #[inline]
    pub fn has_room(&self) -> bool {
        self.bytes.load(Ordering::Relaxed) < MAX_HELD_BYTES
    }

    /// Keeps the text read at `path` while the file's stat is `stat`. Bytes that are not UTF-8 are no text: a
    /// builder reads and refuses them itself.
    pub fn keep(&self, path: &Path, stat: FileStat, bytes: Home) {
        let len = bytes.len();
        if self.bytes.load(Ordering::Relaxed).saturating_add(len) > MAX_HELD_BYTES {
            return;
        }
        let Ok(text) = Text::new(bytes) else { return };
        let mut all = self.entries.lock();
        if let Some((_, old)) = all.insert(path.to_path_buf(), (Some(stat), Arc::new(text))) {
            self.bytes.fetch_sub(old.len(), Ordering::Relaxed);
        }
        self.bytes.fetch_add(len, Ordering::Relaxed);
    }

    /// A Git source's path includes its immutable object identity, so it needs no filesystem stat. Several paths of
    /// one blob share its text.
    pub fn keep_git(&self, path: &Path, text: &Arc<Text>) {
        let len = text.len();
        if self.bytes.load(Ordering::Relaxed).saturating_add(len) > MAX_HELD_BYTES {
            return;
        }
        let mut all = self.entries.lock();
        if let Some((_, old)) = all.insert(path.to_path_buf(), (None, Arc::clone(text))) {
            self.bytes.fetch_sub(old.len(), Ordering::Relaxed);
        }
        self.bytes.fetch_add(len, Ordering::Relaxed);
    }

    /// The text kept for `path`, if its file is as it was read (else it is dropped): taken, by its last reader,
    /// or shared.
    fn text(&self, path: &Path, take: bool) -> Option<Arc<Text>> {
        let mut all = self.entries.lock();
        let (stat, _) = all.get(path)?;
        if stat.is_some() && crate::git_workspace::snapshot::file_stat(path) != *stat {
            if let Some((_, old)) = all.remove(path) {
                self.bytes.fetch_sub(old.len(), Ordering::Relaxed);
            }
            return None;
        }
        if take {
            all.remove(path).map(|(_, t)| {
                self.bytes.fetch_sub(t.len(), Ordering::Relaxed);
                t
            })
        } else {
            all.get(path).map(|(_, t)| t.clone())
        }
    }

    /// Drops what no builder took (the run's waves are over): how many texts, and their bytes.
    pub fn release(&self) -> (usize, usize) {
        let all = std::mem::take(&mut *self.entries.lock());
        self.bytes.store(0, Ordering::Relaxed);
        (all.len(), all.values().map(|(_, t)| t.len()).sum())
    }
}

/// A builder's texts: its run's own, which it takes (their last reader), and those the run inside which it runs
/// handed it (phase 1's: the outer run's), which it borrows.
#[derive(Clone, Copy)]
pub struct Given<'a> {
    pub own: &'a Sources,
    pub handed: Option<&'a Sources>,
}

impl Given<'_> {
    /// `path`'s text: where the run holds it as the file is now, that text; else, for a file of a grammar, the file
    /// read now and decoded as the host decodes it (`decode`), so one non-UTF-8 byte in a literal fails no run;
    /// else (a text-only file, or one that cannot be read) `None`, and the caller reads the file.
    /// `take`: the caller is its last reader (its wave), not a look before it.
    pub fn text(&self, path: &Path, take: bool) -> Option<Arc<Text>> {
        self.own.text(path, take).or_else(|| self.handed?.text(path, false)).or_else(|| read_grammar_file(path).map(|s| Arc::new(Text::from(s))))
    }
}

/// A source file's text as the host decodes it (`workspace::index`, the JSON engine's read): bytes that are not
/// UTF-8 become replacement characters.
pub fn decode(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned())
}

/// The text of the file at `path` when it is of a grammar (`decode`); `None` for a text-only file, or one that
/// cannot be read.
fn read_grammar_file(path: &Path) -> Option<String> {
    crate::code_rule_dsl::language::label_of_path(path.to_str()?)?;
    std::fs::read(path).ok().map(decode)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_is_borrowed_then_taken_and_read_again_once_its_file_changed() {
        let dir = std::env::temp_dir().join(format!("rerail-texts-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (a, b) = (dir.join("a.py"), dir.join("b.py"));
        std::fs::write(&a, "x = 1\n").unwrap();
        std::fs::write(&b, "y = 2\n").unwrap();
        let stat = |p: &Path| FileStat::of(&std::fs::metadata(p).unwrap());
        let outer = Sources::default();
        outer.keep(&a, stat(&a), Home::from(rerail_blocks::vector::Vector::from(&b"x = 1\n"[..])));
        outer.keep(&b, stat(&b), Home::from(rerail_blocks::vector::Vector::from(&b"y = 2\n"[..])));
        outer.keep(&dir.join("c.bin"), stat(&a), Home::from(rerail_blocks::vector::Vector::from(&[0xffu8, 0xfe][..])));
        let inner_own = Sources::default();
        let inner = Given { own: &inner_own, handed: Some(&outer) };
        let mine = Given { own: &outer, handed: None };
        assert_eq!(inner.text(&a, true).as_deref().map(Text::as_str), Some("x = 1\n"), "a run handed the texts borrows");
        assert_eq!(mine.text(&a, false).as_deref().map(Text::as_str), Some("x = 1\n"), "a look before the wave leaves it");
        assert_eq!(mine.text(&a, true).as_deref().map(Text::as_str), Some("x = 1\n"), "the run's wave takes it");
        assert_eq!(outer.text(&a, true), None, "taken");
        assert_eq!(mine.text(&a, true).as_deref().map(Text::as_str), Some("x = 1\n"), "not held: a file of a grammar is read");
        assert_eq!(inner.text(&dir.join("c.bin"), false), None, "not UTF-8: not kept");
        // Changed since it was read: not used, and dropped.
        std::thread::sleep(std::time::Duration::from_millis(5));
        std::fs::write(&b, "y = 3\n").unwrap();
        assert_eq!(mine.text(&b, true).as_deref().map(Text::as_str), Some("y = 3\n"), "read again");
        assert_eq!(outer.text(&b, true), None);
        std::fs::write(&b, "y = 2\n").unwrap();
        outer.keep(&b, stat(&b), Home::from(rerail_blocks::vector::Vector::from(&b"y = 2\n"[..])));
        assert_eq!(outer.release(), (1, 6), "what no wave took");
        assert_eq!(outer.text(&b, false), None, "released");
        assert!(outer.has_room(), "room restored after release");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_of_a_grammar_with_bytes_that_are_not_utf8_is_read_as_the_host_decodes_it() {
        let dir = std::env::temp_dir().join(format!("rerail-texts-lossy-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (py, bin) = (dir.join("a.py"), dir.join("c.bin"));
        std::fs::write(&py, b"a = '\xf0\xf0'\nb = None\n").unwrap();
        std::fs::write(&bin, [0xff, 0xfe]).unwrap();
        let own = Sources::default();
        let stat = |p: &Path| FileStat::of(&std::fs::metadata(p).unwrap());
        own.keep(&py, stat(&py), Home::from(rerail_blocks::vector::Vector::from(std::fs::read(&py).unwrap().as_slice())));
        let given = Given { own: &own, handed: None };
        assert_eq!(given.text(&py, true).as_deref().map(Text::as_str), Some("a = '\u{fffd}\u{fffd}'\nb = None\n"), "replacement characters");
        assert_eq!(given.text(&bin, true), None, "a text-only file: its caller reads it");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn held_sources_respect_byte_cap_and_reclaim_on_take() {
        let dir = std::env::temp_dir().join(format!("rerail-texts-cap-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let a = dir.join("a.py");
        let b = dir.join("b.py");
        std::fs::write(&a, "a").unwrap();
        std::fs::write(&b, "b").unwrap();
        let stat_a = FileStat::of(&std::fs::metadata(&a).unwrap());
        let stat_b = FileStat::of(&std::fs::metadata(&b).unwrap());
        let sources = Sources::default();
        let big = vec![b'x'; MAX_HELD_BYTES];
        sources.keep(&a, stat_a, Home::from(rerail_blocks::vector::Vector::from(&big[..])));
        assert!(!sources.has_room(), "at byte cap");
        sources.keep(&b, stat_b, Home::from(rerail_blocks::vector::Vector::from(&b"overflow"[..])));
        let mine = Given { own: &sources, handed: None };
        assert!(sources.text(&b, false).is_none(), "entry past cap is not kept");
        assert!(mine.text(&a, true).is_some(), "taking entry succeeds");
        assert!(sources.has_room(), "taking entry reclaims byte budget");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
