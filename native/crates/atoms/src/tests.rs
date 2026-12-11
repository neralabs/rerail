//! The interner's own tests (the store's tests of the atoms open a store: `content_store/atoms/tests.rs`).
use super::*;

/// Decision 0478 step 2a: the run's pending atoms are in atoms blocks, the stored chain's format, each string where
/// a block holds it (a device reads it there): none in a heap buffer. The chain grows past its first block, every
/// atom is found by its string and read by its id, and the blocks of atoms stored since are let go.
#[test]
fn pending_atoms_live_in_atoms_blocks() {
    let mut i = Interner::default();
    let n = 3 * pending_first_cap() as usize;
    let strings: Vec<String> = (0..n).map(|k| format!("atom-{k}-{}", "x".repeat(k % 37))).collect();
    let ids: Vec<Sym> = strings.iter().map(|s| i.intern(s)).collect();
    assert_eq!(ids, (1..=n as Sym).collect::<Vec<_>>(), "dense ids from the first");
    let blocks = i.pending_regions();
    assert!(blocks.len() >= 2, "the chain grew past its first block: {blocks:?}");
    for (s, &id) in strings.iter().zip(&ids) {
        let got = i.str(id).expect("a pending atom's string");
        assert_eq!(got, s);
        let at = got.as_ptr() as usize;
        assert!(blocks.iter().any(|&(lo, hi)| at >= lo && at + got.len() <= hi), "{s}: read where an atoms block holds it");
        assert_eq!(i.get(s), Some(id));
        assert_eq!(i.hash_of(id), Some(hash_str(s)));
    }
    assert_eq!(i.intern(&strings[5]), ids[5], "interned again: the same id");
    assert_eq!(i.pending(), (n, strings.iter().map(String::len).sum()));
    assert_eq!(i.len(), n + 1);
}

/// A thread that prepares the run's work ahead of it (a phase prepared ahead, decision 0734) is the run's: a flush of
/// the pending atoms is never due there, as inside a run, though no run holds the mark. Due there, its constants'
/// engine run flushed its symbols on its own thread, outside the waves (`flush_symbols`, the strict mode's abort). On
/// another thread the same atoms are due.
#[test]
fn no_flush_is_due_on_a_thread_ahead_of_the_run() {
    let dir = std::env::temp_dir().join(format!("rerail-atoms-ahead-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    let atoms = Atoms::for_database(&dir.join("store.sqlite"), None);
    atoms.intern_all(&["ahead-a", "ahead-b"]).unwrap();
    // Pending past `DUE_AFTER`, as a slow phase leaves them.
    atoms.state.write().since = Some(Instant::now() - DUE_AFTER - Duration::from_secs(1));
    assert!(atoms.due(), "pending past DUE_AFTER, no run: due");
    let ahead = {
        let atoms = Arc::clone(&atoms);
        std::thread::spawn(move || {
            rerail_prof::code_rule_dsl::logic::profile::ahead_of_the_run();
            atoms.due()
        })
        .join()
        .unwrap()
    };
    assert!(!ahead, "ahead of the run: never due");
    assert!(atoms.due(), "on another thread, still due");
    drop(atoms);
    let _ = std::fs::remove_dir_all(&dir);
}
