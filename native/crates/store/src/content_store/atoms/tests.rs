use super::super::*;

/// A test database's path, in a directory of its own that goes with it: the store's side files (WAL, locks, the
/// files database) too. Bound before the stores opened on it, so it is dropped after them.
struct TestPath {
    path: std::path::PathBuf,
    _dir: tempfile::TempDir,
}

impl std::ops::Deref for TestPath {
    type Target = std::path::Path;
    fn deref(&self) -> &std::path::Path {
        &self.path
    }
}

impl AsRef<std::path::Path> for TestPath {
    fn as_ref(&self) -> &std::path::Path {
        &self.path
    }
}

fn path(label: &str) -> TestPath {
    let dir = tempfile::Builder::new().prefix(&format!("rerail-atoms-{label}-")).tempdir().unwrap();
    TestPath { path: dir.path().join("store.sqlite"), _dir: dir }
}

/// The store's atoms, by id, as its blocks hold them on its rows (read on a connection of its own): what any process
/// opening it reads.
fn stored(path: &std::path::Path) -> Vec<String> {
    super::super::atoms::stored::every_stored(&rusqlite::Connection::open(path).unwrap()).unwrap()
}

/// Appends `strings` at the store's end, as another process (giving out provisional ids, decision 0160) would.
fn another(path: &std::path::Path, strings: &[&str]) {
    let strings: Vec<String> = strings.iter().map(|s| (*s).to_owned()).collect();
    super::super::atoms::stored::append_as_another(&rusqlite::Connection::open(path).unwrap(), &strings).unwrap();
}

#[test]
fn atoms_are_dense_stable_and_survive_reopening() {
    let path = path("dense");
    let store = ContentStore::open(&path).unwrap();
    assert_eq!(store.atom("").unwrap(), Some(0));
    assert_eq!(store.intern_atoms(&["a", "b", "a"]).unwrap(), [1, 2, 1]);
    assert_eq!(store.intern_atoms(&["b", "c"]).unwrap(), [2, 3]);
    assert_eq!(store.atom("d").unwrap(), None);
    // Closing writes the pending atoms.
    drop(store);
    assert_eq!(stored(&path), ["", "a", "b", "c"]);
    let store = ContentStore::open(&path).unwrap();
    assert_eq!(store.atom("c").unwrap(), Some(3));
    assert_eq!(store.atom_value(2).unwrap().as_deref(), Some("b"));
    assert_eq!(store.atom_value(9).unwrap(), None);
    assert_eq!(store.intern_atoms(&["d"]).unwrap(), [4]);
}

#[test]
fn two_handles_on_one_store_allocate_the_same_ids() {
    let path = path("shared");
    let one = ContentStore::open(&path).unwrap();
    let two = ContentStore::open(&path).unwrap();
    assert_eq!(one.intern_atoms(&["x"]).unwrap(), [1]);
    // One arena per database in a process: `two` sees `x` at once.
    assert_eq!(two.intern_atoms(&["y", "x"]).unwrap(), [2, 1]);
    assert_eq!(one.atom("y").unwrap(), Some(2));
    assert_eq!(one.intern_atoms(&["z"]).unwrap(), [3]);
    assert_eq!(two.atom_value(3).unwrap().as_deref(), Some("z"));
}

/// The invariant's write side: a store transaction appends the pending atoms before its own rows,
/// in the same commit.
#[test]
fn pending_atoms_commit_with_the_rows_that_name_them() {
    let path = path("with-rows");
    let store = ContentStore::open(&path).unwrap();
    let [p] = store.intern_atoms(&["p"]).unwrap()[..] else { panic!() };
    assert!(store.atoms.pending());
    assert_eq!(stored(&path), [""], "interning alone writes nothing");
    store
        .immediate_transaction(|transaction| {
            let _ = p;
            transaction.execute("INSERT OR REPLACE INTO push_pending(pending) VALUES (1)", [])?;
            Ok(())
        })
        .unwrap();
    assert!(!store.atoms.pending());
    assert_eq!(stored(&path), ["", "p"]);
}

/// The invariant's guard: a commit that writes the store without appending the pending atoms is
/// refused, and one written as SQL commits through `atoms::commit`.
#[test]
fn a_commit_without_the_pending_atoms_is_refused() {
    let path = path("refused");
    let store = ContentStore::open(&path).unwrap();
    let [p] = store.intern_atoms(&["p"]).unwrap()[..] else { panic!() };
    let connection = store.open_connection().unwrap();
    let _ = p;
    let write = "BEGIN; INSERT OR REPLACE INTO push_pending(pending) VALUES (1);";
    connection.execute_batch(write).unwrap();
    assert!(connection.execute_batch("COMMIT").is_err());
    assert!(connection.is_autocommit(), "the refused commit rolled back");
    let bound: i64 = connection.query_row("SELECT count(*) FROM push_pending", [], |row| row.get(0)).unwrap();
    assert_eq!(bound, 0);
    // A transaction that writes only another database commits; the atoms stay pending.
    connection.execute_batch("ATTACH ':memory:' AS scratch; CREATE TABLE scratch.t(a); BEGIN; INSERT INTO scratch.t VALUES (1); COMMIT; DETACH scratch;").unwrap();
    assert!(store.atoms.pending());
    connection.execute_batch(write).unwrap();
    super::super::atoms::commit(&connection).unwrap();
    assert!(!store.atoms.pending());
    assert_eq!(stored(&path), ["", "p"]);
    assert_eq!(p, 1);
}

/// SQL reads atoms through the arena, pending ones included: by id, by value, by range and whole.
#[test]
fn sql_reads_atoms_through_the_arena() {
    let path = path("vtab");
    let store = ContentStore::open(&path).unwrap();
    store.intern_atoms(&["beta", "alpha", "alphabet", "gamma"]).unwrap();
    let connection = store.open_connection().unwrap();
    let one = |sql: &str| connection.query_row(sql, [], |row| row.get::<_, String>(0)).unwrap();
    assert_eq!(one("SELECT value FROM atoms WHERE atom = 2"), "alpha");
    assert_eq!(one("SELECT CAST(atom AS TEXT) FROM atoms WHERE value = 'gamma'"), "4");
    assert_eq!(one("SELECT group_concat(value, ',') FROM (SELECT value FROM atoms WHERE value >= 'alpha' AND value < 'alpi')"), "alpha,alphabet");
    assert_eq!(one("SELECT group_concat(value, ',') FROM (SELECT value FROM atoms WHERE value > 'alpha' AND value < x'')"), "alphabet,beta,gamma");
    assert_eq!(one("SELECT CAST(count(*) AS TEXT) FROM atoms"), "5");
    assert_eq!(one("SELECT CAST(count(*) AS TEXT) FROM atoms WHERE value = 'delta'"), "0");
    assert!(store.atoms.pending(), "reading wrote nothing");
}

/// A corpus scratch database borrows symbols, but has no atom_blocks table.
/// Contention makes setfix flush due atoms through this connection.
#[test]
fn shared_scratch_flushes_atoms_to_their_owning_store() {
    let owner = path("owner");
    let scratch_path = path("scratch");
    let store = ContentStore::open(&owner).unwrap();
    let mut scratch = rusqlite::Connection::open(&scratch_path).unwrap();
    store.share_atoms_with(&scratch_path);
    let arena = super::super::atoms::Atoms::install(&mut scratch).unwrap();
    assert!(std::sync::Arc::ptr_eq(&arena, &store.atoms));
    let ids = store.intern_atoms(&["borrowed"]).unwrap();
    arena.flush(&scratch).unwrap();
    assert!(!arena.pending());
    assert_eq!(stored(&owner), ["", "borrowed"]);
    let count: i64 = scratch.query_row("SELECT count(*) FROM sqlite_schema WHERE name = 'atom_blocks'", [], |r| r.get(0)).unwrap();
    assert_eq!(count, 0, "scratch must not acquire an independent atom store");
    assert_eq!(ContentStore::open(&owner).unwrap().atom("borrowed").unwrap(), Some(ids[0]));
}

#[test]
fn shared_scratch_writes_do_not_use_the_owner_commit_guard() {
    let owner = path("owner-guard");
    let store = ContentStore::open(&owner).unwrap();
    let scratch_path = path("scratch-guard");
    let mut scratch = rusqlite::Connection::open(&scratch_path).unwrap();
    store.share_atoms_with(&scratch_path);
    let arena = super::super::atoms::Atoms::install(&mut scratch).unwrap();
    store.intern_atoms(&["pending"]).unwrap();
    scratch.execute_batch("CREATE TABLE work(x INTEGER); INSERT INTO work VALUES (1);").unwrap();
    assert!(arena.pending(), "scratch SQL does not commit the durable store");
    arena.flush(&scratch).unwrap();
    assert!(!arena.pending());
}

/// A store deleted and created again at its path, here by another process (a copy of a store made elsewhere), has
/// atoms of its own: this process, still holding the old store's, neither reads nor writes the new one with them.
#[test]
fn a_store_created_again_at_its_path_has_its_own_atoms() {
    let (at, elsewhere) = (path("recreated"), path("recreated-elsewhere"));
    let old = ContentStore::open(&at).unwrap();
    assert_eq!(old.intern_atoms(&["old"]).unwrap(), [1]);
    old.flush_atoms().unwrap();
    {
        let other = ContentStore::open(&elsewhere).unwrap();
        assert_eq!(other.intern_atoms(&["new", "old"]).unwrap(), [1, 2]);
    }
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(super::super::atoms::suffixed(&at, suffix));
    }
    copy_store(&elsewhere, &at);
    let store = ContentStore::open(&at).unwrap();
    assert!(!std::sync::Arc::ptr_eq(&store.atoms, &old.atoms));
    assert_eq!(store.atom_value(1).unwrap().as_deref(), Some("new"));
    assert_eq!(store.atom("old").unwrap(), Some(2));
    assert_eq!(store.intern_atoms(&["next"]).unwrap(), [3]);
    // Closing writes `next` to the new store, on a connection to it rather than the old one's: the path's writer
    // (which `old` still holds) writes it behind the close, so a reader waits for the queue (`written`) first.
    drop(store);
    old.written().unwrap();
    assert_eq!(stored(&at), ["", "new", "old", "next"]);
    drop(old);
}

/// A store this thread holds open is opened again on the connection it holds (`connection::held_here`): the same
/// store, its identity not read again. The open of a store found as it is leaves its connection to this thread, one
/// whose `atoms` table is the store's; an open that made the store leaves none (its connection was configured before
/// the store had an identity, over atoms of no store).
#[test]
fn a_store_held_open_here_is_opened_again_on_its_connection() {
    use crate::content_store::connection::held_here;
    let at = path("held-again");
    let made = ContentStore::open(&at).unwrap();
    assert_eq!(held_here(&at), None, "an open that made the store leaves no connection");
    made.intern_atoms(&["kept"]).unwrap();
    made.flush_atoms().unwrap();
    made.written().unwrap();
    drop(made);
    let first = ContentStore::open(&at).unwrap();
    let identity = first.connection.identity();
    assert_eq!(held_here(&at), Some(identity), "the open of a store found as it is left its connection here");
    let read: i64 = first.connection.lock().unwrap().query_row("SELECT atom FROM atoms WHERE value='kept'", [], |r| r.get(0)).unwrap();
    assert_eq!(first.atom("kept").unwrap().map(|a| a as i64), Some(read), "its `atoms` table is the store's");
    let second = ContentStore::open(&at).unwrap();
    assert_eq!(second.connection.identity(), identity);
    assert!(std::sync::Arc::ptr_eq(&second.atoms, &first.atoms));
    assert_eq!(second.intern_atoms(&["shared"]).unwrap(), first.intern_atoms(&["shared"]).unwrap());
    // On another thread, which holds no connection to it, it is opened in full: the same store still.
    let elsewhere = std::thread::spawn({
        let at = at.path.clone();
        move || (held_here(&at), ContentStore::open(&at).unwrap().connection.identity())
    }).join().unwrap();
    assert_eq!(elsewhere, (None, identity));
}

const CHILD: &str = "RERAIL_ATOMS_CHILD";

/// Runs `test` in a child process of this test binary, with `CHILD` set to `role`.
fn child(test: &str, role: &str, path: &std::path::Path) -> std::process::Child {
    std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", test, "--nocapture", "--test-threads=1"])
        .env(CHILD, format!("{role}\n{}", path.display()))
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap()
}

fn role() -> Option<(String, std::path::PathBuf)> {
    let value = std::env::var(CHILD).ok()?;
    let (role, path) = value.split_once('\n')?;
    Some((role.to_owned(), path.into()))
}

/// The child of `a_crash_loses_only_pending_atoms_and_leaves_the_store_consistent`: commits a row
/// naming `kept`, interns `lost`, then dies without closing anything.
#[test]
#[ignore = "a child process of the crash test"]
fn crash_child() {
    let Some((role, path)) = role() else { return };
    assert_eq!(role, "crash");
    let store = ContentStore::open(&path).unwrap();
    store.bind_names(&[crate::content_store::Binding { name: "kept".into(), digest: [1; 32] }]).unwrap();
    store.intern_atoms(&["lost"]).unwrap();
    std::process::abort();
}

#[test]
fn a_crash_loses_only_pending_atoms_and_leaves_the_store_consistent() {
    let path = path("crash");
    drop(ContentStore::open(&path).unwrap());
    let status = child("content_store::atoms_store::tests::crash_child", "crash", &path).wait().unwrap();
    assert!(!status.success(), "the child aborted");
    let store = ContentStore::open(&path).unwrap();
    // The row the child committed names an atom that is stored; the pending one is gone.
    let named: i64 = store.connection.lock().unwrap().query_row("SELECT name_atom FROM name_bindings", [], |row| row.get(0)).unwrap();
    assert_eq!(store.atom_value(named as u32).unwrap().as_deref(), Some("kept"));
    assert_eq!(store.atom("lost").unwrap(), None);
    assert_eq!(stored(&path), ["", "kept"]);
    // The dead child's lease is free at once, and its lost id is given out again.
    assert_eq!(store.intern_atoms(&["new"]).unwrap(), [2]);
}

/// The child of `a_process_waiting_for_the_lease_gets_it_after_a_flush`: holds pending atoms and
/// keeps interning (as a chunked run does) until it sees the waiter, which makes it flush.
#[test]
#[ignore = "a child process of the lease test"]
fn lease_child() {
    let Some((role, path)) = role() else { return };
    assert_eq!(role, "lease");
    let store = ContentStore::open(&path).unwrap();
    store.intern_atoms(&["held"]).unwrap();
    std::fs::write(path.with_extension("ready"), "").unwrap();
    for i in 0..2_000 {
        std::thread::sleep(std::time::Duration::from_millis(5));
        store.intern_atoms(&[&format!("held{i}")]).unwrap();
        if !store.atoms.pending() {
            break;
        }
    }
    // Stays alive (holding nothing) until the parent is done.
    std::thread::sleep(std::time::Duration::from_secs(5));
}

#[test]
fn a_process_waiting_for_the_lease_gets_it_after_a_flush() {
    let path = path("lease");
    drop(ContentStore::open(&path).unwrap());
    let mut holder = child("content_store::atoms_store::tests::lease_child", "lease", &path);
    let ready = path.with_extension("ready");
    let started = std::time::Instant::now();
    while !ready.exists() {
        assert!(started.elapsed() < std::time::Duration::from_secs(30), "the child never started");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let store = ContentStore::open(&path).unwrap();
    // Waits for the child's lease; the child flushes and gives it back.
    let [mine] = store.intern_atoms(&["mine"]).unwrap()[..] else { panic!() };
    let _ = holder.kill();
    let _ = holder.wait();
    assert_eq!(store.atom_value(1).unwrap().as_deref(), Some("held"));
    assert!(mine > 1, "after the child's atoms");
    assert_eq!(store.atom_value(mine).unwrap().as_deref(), Some("mine"));
}

/// The store at `from` copied to `to` with its blocks (its `.atoms` folder, in place of any there): by SQLite
/// (`VACUUM INTO`), not as a file, since the store's checkpoint thread may still be writing the file's pages, and a
/// file copied then is torn ("database disk image is malformed"). A process still reading the folder it replaces keeps
/// its files (unlinked, not truncated).
fn copy_store(from: &std::path::Path, to: &std::path::Path) {
    rusqlite::Connection::open(from).unwrap().execute("VACUUM INTO ?1", [to.to_str().unwrap()]).unwrap();
    super::super::atoms::copy_blocks(from, to).unwrap();
}

/// The store at `path`, copied to a path of its own: opened there, it is a new process's (its atoms are mapped from
/// its files, not the ones this process holds for `path`).
fn elsewhere(path: &std::path::Path, label: &str) -> TestPath {
    let copy = self::path(label);
    copy_store(path, &copy);
    copy
}

/// A-R3 (decision 0401): a new process's atoms over a store of 100,000 hold none of them on its heap. It finds and
/// reads every one where it lies, and new ids continue after them.
#[test]
fn the_stores_atoms_are_mapped_not_read() {
    let path = path("mapped");
    let store = ContentStore::open(&path).unwrap();
    let words: Vec<String> = (0..100_000).map(|i| format!("word-{i}")).collect();
    let ids = store.intern_atoms(&words.iter().map(String::as_str).collect::<Vec<_>>()).unwrap();
    drop(store);
    let copy = elsewhere(&path, "mapped-again");
    let store = ContentStore::open(&copy).unwrap();
    let handle = store.atoms_handle();
    assert!(handle.ready_for_run().unwrap());
    for (w, &id) in words.iter().zip(&ids) {
        assert_eq!(handle.get(w), Some(id), "{w}");
        assert_eq!(handle.with_str(id, str::to_owned).as_deref(), Some(w.as_str()));
    }
    assert!(handle.bytes() < 1 << 20, "{} heap bytes over a mapped store", handle.bytes());
    assert!(handle.in_memory(super::super::atoms::Interner::mapped) > 1 << 20, "the blocks are mapped");
    handle.run_over();
    assert_eq!(store.intern_atoms(&["word-7", "new"]).unwrap(), [ids[7], 100_001]);
}

/// A block the store's rows name that cannot be read: the report names the block's file.
#[test]
fn an_unreadable_atom_block_names_its_path() {
    let path = path("missing");
    drop(ContentStore::open(&path).unwrap());
    let db = rusqlite::Connection::open(&path).unwrap();
    db.execute_batch("INSERT INTO atom_blocks(seq, name, first, upto, tag, bytes) VALUES (1, 'd1.blk', 1, 2, 1, 0)").unwrap();
    // The store finds its blocks beside the path SQLite gives for the database, so the case takes that path too.
    let dir = super::super::atoms::stored::atoms_dir(std::path::Path::new(db.path().unwrap()));
    super::super::atoms::stored::private_dir(&dir).unwrap();
    let error = super::super::atoms::stored::every_stored(&db).unwrap_err();
    let missing = std::io::Error::from_raw_os_error(2);
    assert_eq!(error.to_string(), format!("corrupt content store: atoms blocks: open {}: {missing}", dir.join("d1.blk").display()));
}

/// A capture that cannot put the atoms blocks beside its file: the report names the folder it copies them from and
/// the one it copies them into.
#[test]
fn a_capture_that_cannot_copy_its_atoms_names_both_folders() {
    let path = path("capture");
    let store = ContentStore::open(&path).unwrap();
    let capture = path.with_file_name("capture.sqlite");
    // A file where the capture's blocks folder goes: the copy cannot clear it.
    let into = atoms_dir(&capture);
    std::fs::write(&into, []).unwrap();
    let error = store.capture_prefilter(&capture, &[]).unwrap_err();
    let cause = std::fs::remove_dir_all(&into).unwrap_err();
    let from = atoms_dir(store.database_path());
    assert_eq!(error.to_string(), format!("content store I/O error: copy {} to {}: {cause}", from.display(), into.display()));
}

/// A capture whose copy of a kept facts file fails names the file and its copy, whichever one failed: a source that
/// is a folder, not a file, and a copy whose name a folder holds.
#[test]
fn a_capture_copy_that_fails_names_both_files() {
    let (mut got, mut want) = (Vec::new(), Vec::new());
    for blocked in ["source", "copy"] {
        let path = path(blocked);
        let store = ContentStore::open(&path).unwrap();
        let capture = path.with_file_name("capture.sqlite");
        let space = super::super::prefilter::kept::space();
        let (from, to) = (kept_facts::space_dir(store.database_path(), &space), kept_facts::space_dir(&capture, &space));
        let (source, copy) = (from.join("c1.blk"), to.join("c1.blk"));
        if blocked == "source" {
            prepare_cache_directory(&source).unwrap();
        } else {
            prepare_cache_directory(&from).unwrap();
            std::fs::write(&source, b"facts").unwrap();
            prepare_cache_directory(&copy).unwrap();
        }
        got.push(store.capture_prefilter(&capture, &[]).unwrap_err().to_string());
        let cause = std::fs::copy(&source, &copy).unwrap_err();
        want.push(format!("content store I/O error: copy {} to {}: {cause}", source.display(), copy.display()));
    }
    assert_eq!(got, want);
}

/// A-R4: atoms appended in a transaction that rolled back are not the store's. A new process reads none of them and
/// gives their ids out again; this process stores them with its next write.
#[test]
fn an_append_not_committed_is_not_the_stores() {
    let path = path("rolled-back");
    let store = ContentStore::open(&path).unwrap();
    assert_eq!(store.intern_atoms(&["a", "b"]).unwrap(), [1, 2]);
    let connection = store.open_connection().unwrap();
    connection.execute_batch("BEGIN IMMEDIATE").unwrap();
    assert_eq!(store.atoms.write_pending(&connection).unwrap(), 3);
    connection.execute_batch("ROLLBACK").unwrap();
    assert!(store.atoms.pending(), "still pending here");
    let copy = elsewhere(&path, "rolled-back-again");
    let other = ContentStore::open(&copy).unwrap();
    assert_eq!(other.atom("a").unwrap(), None, "past the committed end");
    assert_eq!(other.intern_atoms(&["c"]).unwrap(), [1]);
    drop(other);
    assert_eq!(stored(&copy), ["", "c"], "appended over the rolled-back bytes");
    store.flush_atoms().unwrap();
    assert_eq!(stored(&path), ["", "a", "b"]);
}

/// A-R5: atoms another process committed are read here once the store's end is read again.
#[test]
fn another_process_commit_is_seen_by_catching_up() {
    let path = path("catching-up");
    let store = ContentStore::open(&path).unwrap();
    assert_eq!(store.intern_atoms(&["a"]).unwrap(), [1]);
    store.flush_atoms().unwrap();
    another(&path, &["p", "q"]);
    assert_eq!(store.atom("q").unwrap(), Some(3));
    assert_eq!(store.atom_value(2).unwrap().as_deref(), Some("p"));
    assert_eq!(store.intern_atoms(&["r", "p"]).unwrap(), [4, 2]);
}

/// The store's rows: each block's file name, first id and end.
fn blocks(path: &std::path::Path) -> Vec<(String, u32, u32)> {
    super::super::atoms::stored::rows(&rusqlite::Connection::open(path).unwrap()).unwrap().into_iter().map(|r| (r.name, r.first, r.upto)).collect()
}

/// A commit past a block's room starts the next, twice as large; past four deltas they are rolled into one base (A5).
/// Every atom reads back in a new process, and none is left on this one's heap.
#[test]
fn a_commit_past_a_blocks_room_starts_the_next() {
    let path = path("next-block");
    let store = ContentStore::open(&path).unwrap();
    let cap = super::super::atoms::stored::first_cap();
    let first: Vec<String> = (0..=cap).map(|i| format!("v{i}")).collect();
    store.intern_atoms(&first.iter().map(String::as_str).collect::<Vec<_>>()).unwrap();
    store.immediate_transaction(|_| Ok(())).unwrap();
    assert_eq!(blocks(&path), [("d1.blk".to_owned(), 1, 1 + cap), ("d2.blk".to_owned(), 1 + cap, 2 + cap)]);
    let words: Vec<String> = (0..70_000).map(|i| format!("w{i}")).collect();
    let ids = store.intern_atoms(&words.iter().map(String::as_str).collect::<Vec<_>>()).unwrap();
    store.immediate_transaction(|_| Ok(())).unwrap();
    assert!(!store.atoms.pending());
    assert!(store.atoms.with_interner(|i| i.pending_blocks() == 0), "the pending atoms' blocks, wholly stored, let go (decision 0478 step 2a)");
    let rows = blocks(&path);
    assert!(rows.len() == 1 && rows[0].0.starts_with('b') && (rows[0].1, rows[0].2) == (1, 70_002 + cap), "one base: {rows:?}");
    for i in [0, 69_999] {
        assert_eq!(store.atom(&words[i]).unwrap(), Some(ids[i]), "read through the base here");
    }
    // Decision 0478 step 2b: every atom read through the directory, by the reads written once in CLIF, is the
    // store's: across the base, and the pending blocks of atoms interned since.
    let more: Vec<String> = (0..300).map(|i| format!("x{i}")).collect();
    let more_ids = store.intern_atoms(&more.iter().map(String::as_str).collect::<Vec<_>>()).unwrap();
    {
        store.atoms.with_interner(|atoms| {
        let dir = atoms.dir();
        let last = *more_ids.last().unwrap();
        for id in (0..=last).step_by(97).chain([1, cap, cap + 1, 70_001 + cap, more_ids[0], last]) {
            // SAFETY: a host directory over blocks this process maps.
            let got = unsafe { rerail_blocks::atoms::str_in(dir.root(), id) };
            assert_eq!(got, atoms.str(id).map(str::as_bytes), "id {id}");
        }
        // SAFETY: as above.
        assert_eq!(unsafe { rerail_blocks::atoms::str_in(dir.root(), last + 1) }, None, "past every atom");
        });
    }
    drop(store);
    let copy = elsewhere(&path, "next-block-again");
    let store = ContentStore::open(&copy).unwrap();
    for i in [0, 15, 16, 65_536, 69_999] {
        assert_eq!(store.atom(&words[i]).unwrap(), Some(ids[i]));
        assert_eq!(store.atom_value(ids[i]).unwrap().as_deref(), Some(words[i].as_str()));
    }
    assert_eq!(store.atom_value(cap + 1).unwrap().as_deref(), Some(first[cap as usize].as_str()));
}

/// A stored atom's hash read under `with_hashes` keeps the view it found for the id before (`Stored::hash_near`):
/// across two blocks, ids read in an order that leaves a block and comes back, below and past every atom, each hash
/// is its text's (`hash_str`), as a search of the views a value gives.
#[test]
fn hashes_read_across_blocks_are_their_texts() {
    let path = path("hashes-across");
    let store = ContentStore::open(&path).unwrap();
    let cap = super::super::atoms::stored::first_cap();
    let words: Vec<String> = (0..=cap + 3).map(|i| format!("h{i}")).collect();
    let ids = store.intern_atoms(&words.iter().map(String::as_str).collect::<Vec<_>>()).unwrap();
    store.immediate_transaction(|_| Ok(())).unwrap();
    drop(store);
    assert!(blocks(&path).len() >= 2, "two blocks: {:?}", blocks(&path));
    let copy = elsewhere(&path, "hashes-across-again");
    let store = ContentStore::open(&copy).unwrap();
    let handle = store.atoms_handle();
    assert!(handle.ready_for_run().unwrap());
    let last = *ids.last().unwrap();
    let order = [ids[0], ids[1], ids[cap as usize], ids[2], ids[cap as usize + 2], ids[cap as usize - 1], ids[0], last, last + 1, 0, ids[3]];
    let got: Vec<Option<u64>> = handle.with_hashes(|hash| order.iter().map(|&id| hash(id)).collect());
    let want: Vec<Option<u64>> = order
        .iter()
        .map(|&id| if id == 0 { Some(super::super::atoms::hash_str("")) } else { ids.iter().position(|&x| x == id).map(|k| super::super::atoms::hash_str(&words[k])) })
        .collect();
    assert_eq!(got, want);
}

/// A-R7: deltas rolled into a base read the same ids, here and in a new process; a view of the old files mapped before
/// still reads them after they are removed; the next write removes them.
#[test]
fn a_roll_up_keeps_every_id() {
    let path = path("roll-up");
    let store = ContentStore::open(&path).unwrap();
    let mut words: Vec<String> = Vec::new();
    let mut ids: Vec<u32> = Vec::new();
    let mut batch = |n: usize, store: &ContentStore| {
        let more: Vec<String> = (words.len()..words.len() + n).map(|i| format!("r{i}")).collect();
        ids.extend(store.intern_atoms(&more.iter().map(String::as_str).collect::<Vec<_>>()).unwrap());
        store.flush_atoms().unwrap();
        words.extend(more);
    };
    batch(40, &store);
    assert!(blocks(&path).iter().all(|(name, _, _)| name.starts_with('d')), "deltas yet");
    // A reader of the deltas as they are now.
    let connection = rusqlite::Connection::open(&path).unwrap();
    let rows = super::super::atoms::stored::rows(&connection).unwrap();
    let mut old = super::super::atoms::stored::Stored::new(Some(&path));
    old.learn(&rows);
    old.view_to(super::super::atoms::stored::end_of(&rows)).unwrap();
    for _ in 0..8 {
        batch(60, &store);
    }
    let rows = blocks(&path);
    assert!(rows[0].0.starts_with('b') && rows.len() <= 5, "rolled up: {rows:?}");
    // The next write after a roll-up's commit removes what it replaced (a write that is a roll-up itself leaves them).
    for _ in 0..3 {
        batch(1, &store);
        if blocks(&path).last().is_some_and(|(name, _, _)| name.starts_with('d')) {
            break;
        }
    }
    let named: std::collections::BTreeSet<String> = blocks(&path).into_iter().map(|(name, _, _)| name).collect();
    let files: std::collections::BTreeSet<String> = std::fs::read_dir(super::super::atoms::stored::atoms_dir(&path)).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(files, named, "only the blocks the rows name are left");
    for (w, &id) in words.iter().zip(&ids).take(40) {
        assert_eq!(old.str(id), Some(w.as_str()), "the old files still read");
    }
    for (w, &id) in words.iter().zip(&ids) {
        assert_eq!(store.atom(w).unwrap(), Some(id));
    }
    drop(store);
    let copy = elsewhere(&path, "roll-up-again");
    let store = ContentStore::open(&copy).unwrap();
    for (w, &id) in words.iter().zip(&ids) {
        assert_eq!(store.atom(w).unwrap(), Some(id), "{w} in a new process");
    }
}

/// A-R6 (0401 A7, by the store's floor): a store of an older floor (its atoms in segment rows) is refused, not
/// misread; the store is a cache, and this build's has another file name.
#[test]
fn an_older_floor_store_is_refused() {
    let path = path("older-floor");
    drop(ContentStore::open(&path).unwrap());
    rusqlite::Connection::open(&path).unwrap().pragma_update(None, "user_version", 5).unwrap();
    let refused = ContentStore::open(&path).err().map(|e| e.to_string()).unwrap_or_default();
    assert!(refused.contains("older than this build's floor"), "{refused}");
}

/// Decision 0111's measurement, by hand: `RERAIL_ATOMS_PROBE=<store>` times a process's first lookup, an id's
/// string and a new atom on that store, reading the atoms alone (no store set-up).
#[test]
#[ignore = "a measurement on a store named by RERAIL_ATOMS_PROBE"]
fn probe_a_store() {
    let Some(path) = std::env::var_os("RERAIL_ATOMS_PROBE").map(std::path::PathBuf::from) else { return };
    let atoms = super::super::atoms::Atoms::of_path(&path);
    let t = std::time::Instant::now();
    let found = atoms.lookup("node").unwrap();
    eprintln!("first lookup: {found:?} in {:.3} s; heap {:.1} MB", t.elapsed().as_secs_f64(), atoms.bytes() as f64 / 1e6);
    let t = std::time::Instant::now();
    let value = atoms.value(4_000_000).unwrap();
    eprintln!("id 4000000: {:?} in {:.3} s; heap {:.1} MB", value.map(|v| v.chars().take(40).collect::<String>()), t.elapsed().as_secs_f64(), atoms.bytes() as f64 / 1e6);
    let t = std::time::Instant::now();
    let fresh = format!("probe-{}", std::process::id());
    let id = atoms.intern(&fresh).unwrap();
    eprintln!("a new atom: {id} of {} in {:.3} s; heap {:.1} MB, mapped {:.1} MB", atoms.len(), t.elapsed().as_secs_f64(), atoms.bytes() as f64 / 1e6, atoms.in_memory(super::super::atoms::Interner::mapped) as f64 / 1e6);
}

/// Decision 0114 §4: atoms a component makes ahead of the run's order are reserved, not counted by the commit
/// check, until it retires; then they are pending as any, and the next commit writing rows appends them.
#[test]
fn reserved_atoms_wait_for_their_component_then_commit_with_rows() {
    let path = path("reserved");
    let store = ContentStore::open(&path).unwrap();
    let arena = std::sync::Arc::clone(&store.atoms);
    // Made on another thread inside a reservation: held there, not pending to a commit here.
    let reserved = std::thread::scope(|s| {
        s.spawn(|| {
            let r = super::super::atoms::reserving(&arena);
            assert_eq!(arena.intern_all(&["r1", "r2"]).unwrap(), [1, 2]);
            r.end()
        })
        .join()
        .unwrap()
    });
    assert_eq!(reserved.len(), 2);
    assert!(!store.atoms.pending(), "reserved atoms are no row's yet");
    // A commit that writes rows meanwhile is not refused.
    let connection = store.open_connection().unwrap();
    connection.execute_batch("BEGIN; INSERT OR REPLACE INTO push_pending(pending) VALUES (1); COMMIT;").unwrap();
    // Retired: pending, so a commit that does not append them is refused again.
    drop(reserved);
    assert!(store.atoms.pending());
    connection.execute_batch("BEGIN; INSERT OR REPLACE INTO push_pending(pending) VALUES (1);").unwrap();
    assert!(connection.execute_batch("COMMIT").is_err());
    connection.execute_batch("BEGIN; INSERT OR REPLACE INTO push_pending(pending) VALUES (1);").unwrap();
    super::super::atoms::commit(&connection).unwrap();
    assert!(!store.atoms.pending());
    // Another arena's atoms are not this reservation's.
    let other_path = self::path("reserved-other");
    let other = ContentStore::open(&other_path).unwrap();
    let r = super::super::atoms::reserving(&arena);
    other.intern_atoms(&["o"]).unwrap();
    assert!(other.atoms.pending(), "made in another arena: pending as usual");
    assert_eq!(r.end().len(), 0);
}

/// A run after the first (a phase's) holds every stored atom as the first did: the lease given back at the first's end
/// and taken again keeps its lookups out of the database (decision 0104). Before, every miss read the store's key.
#[test]
fn a_second_run_still_holds_every_atom() {
    let path = path("second-run");
    let store = ContentStore::open(&path).unwrap();
    let atoms = store.atoms_handle();
    assert!(atoms.ready_for_run().unwrap());
    store.intern_atoms(&["a", "b"]).unwrap();
    atoms.run_over();
    // The first run's end: its atoms written, the lease given back.
    store.flush_atoms().unwrap();
    assert!(!atoms.leased_now());
    // A new string before the next run's `ready_for_run` takes the lease again: still complete.
    assert_eq!(store.intern_atoms(&["c"]).unwrap(), [3]);
    assert!(atoms.complete_now());
    assert!(atoms.ready_for_run().unwrap());
    assert_eq!(store.intern_atoms(&["a", "d"]).unwrap(), [1, 4]);
}

/// A reservation made while another is open on the thread (a component's job run by another's wait) holds its own
/// atoms; the outer one goes on when it ends, holding its own before and after.
#[test]
fn a_reservation_inside_another_holds_its_own_atoms() {
    let path = path("nested");
    let store = ContentStore::open(&path).unwrap();
    let arena = std::sync::Arc::clone(&store.atoms);
    let outer = super::super::atoms::reserving(&arena);
    arena.intern_all(&["outer-1"]).unwrap();
    let inner = super::super::atoms::reserving(&arena);
    arena.intern_all(&["inner-1", "inner-2"]).unwrap();
    let inner = inner.end();
    arena.intern_all(&["outer-2"]).unwrap();
    let outer = outer.end();
    assert_eq!((inner.len(), outer.len()), (2, 2));
    assert!(!store.atoms.pending(), "both still reserved");
    drop(inner);
    assert!(store.atoms.pending(), "the inner one retired: its atoms are pending");
    drop(outer);
}

/// Decision 0170: ids given out here while another process stored atoms past this one's end are not the store's. This
/// process forks: its pending strings are stored under ids of their own (a string the store has takes its id), and a
/// kept entry's atom columns are the store's ids in its block.
#[test]
fn atoms_another_process_stored_past_this_ones_end_are_mapped_after_a_fork() {
    let path = path("forked");
    let store = ContentStore::open(&path).unwrap();
    store.intern_atoms(&["a"]).unwrap();
    store.flush_atoms().unwrap();
    assert_eq!(store.intern_atoms(&["b", "y"]).unwrap(), [2, 3]);
    // Another process stores its own atoms 2 and 3 (as one taking no lease would): `z`, and this one's `y`.
    another(&path, &["z", "y"]);
    store.flush_atoms().unwrap();
    let handle = store.atoms_handle();
    assert!(handle.forked());
    assert!(!handle.pending(), "every atom has its store id");
    assert_eq!(stored(&path), ["", "a", "z", "y", "b"], "`b` stored after the other's atoms, `y` found in them");
    // A kept entry of `b`, `y` and `a` holds the store's ids in its block (4, 3, 1), mapped as it is written.
    let space = [7u8; 32];
    let put = crate::content_store::kept_facts::KeptPut {
        rel: "r".into(),
        ident: [1; 32],
        part: 0,
        digest: 9,
        reads: Vec::new(),
        types: vec![b's', b'i'],
        what: crate::content_store::kept_facts::KeptWhat::Picked(Box::new(crate::content_store::kept_facts::BlockFlat::of_rows(&[2, 2, 3, 3, 1, 1], 2, false))),
    };
    super::super::atoms::mapped(|| store.queue_kept(space, vec![put]));
    let row = store.kept_row(&space).unwrap().expect("written");
    let (_, kept) = store.open_kept(&space, row).unwrap().expect("kept");
    let view = kept.view();
    let entry = rerail_blocks::kept::KeptRead::get(&view, &rerail_blocks::kept::FactKey { rel: "r", ident: &[1; 32], part: 0 }).expect("the entry");
    // In canonical order (decision 0456 K3): by the store's ids.
    let rows: Vec<Vec<i64>> = (0..3).map(|id| entry.row(id)).collect();
    assert_eq!(rows, [vec![1, 1], vec![3, 3], vec![4, 2]], "the store's ids (b 4, y 3, a 1), each integer with its row");
    // The other process's `z` is held here under an id of this process's.
    let mut z = [2i64];
    handle.to_local(StoreIds::as_stored(&mut z)).unwrap();
    assert_eq!(handle.with_str(z[0] as u32, str::to_owned).as_deref(), Some("z"));
    // A write that does not declare its symbols mapped is refused after the fork.
    store.intern_atoms(&["c"]).unwrap();
    let refused = store.immediate_transaction(|_| Ok(()));
    assert!(refused.as_ref().is_err_and(|e| e.to_string().contains(super::super::atoms::DIVERGED_TEXT)), "{refused:?}");
}

/// Decision 0170: a write transaction that finds another process's atoms past this one's end, with none pending here,
/// moves this process's end past them before its rows are made. An id given out while it runs is not one of theirs,
/// and the process does not fork. (The writer's batch gave ids under the other's, and its later job forked: the
/// jobs before had written rows of them, unmapped.)
#[test]
fn a_write_that_finds_the_store_moved_gives_ids_past_its_end() {
    let path = path("moved");
    let store = ContentStore::open(&path).unwrap();
    store.intern_atoms(&["a"]).unwrap();
    store.flush_atoms().unwrap();
    another(&path, &["z"]);
    let given = store.in_one_transaction(|| store.intern_atoms(&["b"]).unwrap()).unwrap();
    assert_eq!(given, [3], "past the other process's `z`");
    let handle = store.atoms_handle();
    assert!(!handle.forked());
    assert!(!handle.pending());
    assert_eq!(stored(&path), ["", "a", "z", "b"]);
}

/// After a fork (decision 0170), the derivation tables name the store's ids: a forked process binds and records under
/// them, reads its own bindings back, and another process reading the store finds them under the right strings. The
/// `atoms` table answers in the store's ids.
#[test]
fn a_forked_processs_derivations_name_the_stores_atoms() {
    let path = path("forked-derivations");
    let store = ContentStore::open(&path).unwrap();
    store.intern_atoms(&["a"]).unwrap();
    store.flush_atoms().unwrap();
    assert_eq!(store.intern_atoms(&["b", "y"]).unwrap(), [2, 3]);
    another(&path, &["z", "y"]);
    store.flush_atoms().unwrap();
    assert!(store.atoms_handle().forked());
    let digest = |n: u8| [n; 32];
    let record = crate::content_store::DerivationRecord {
        output: "b".into(),
        producer: digest(1),
        inputs: vec![crate::content_store::DerivationInput { name: Some("y".into()), digest: digest(2) }],
        digest: digest(3),
        status: 0,
        cost: 0,
    };
    store.record_derivations(&[record]).unwrap();
    store.bind_names(&[crate::content_store::Binding { name: "y".into(), digest: digest(2) }]).unwrap();
    // The store holds `b` as 4 and `y` as 3 (the other process's).
    let connection = rusqlite::Connection::open(&path).unwrap();
    crate::content_store::install_kept_tables(&connection).unwrap();
    let bound: Vec<(i64, Vec<u8>)> = connection.prepare("SELECT name_atom, digest FROM name_bindings ORDER BY name_atom").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
    assert_eq!(bound, [(3, digest(2).to_vec()), (4, digest(3).to_vec())]);
    let input: i64 = connection.query_row("SELECT name_atom FROM derivation_inputs WHERE output_atom = 4", [], |r| r.get(0)).unwrap();
    assert_eq!(input, 3);
    // This process reads them back by its own ids.
    assert_eq!(store.binding("b").unwrap(), Some(digest(3)));
    assert!(store.derivation_valid("b").unwrap());
    assert_eq!(store.derivations_reading(&["y".into()]).unwrap().iter().map(|d| d.output.as_str()).collect::<Vec<_>>(), ["b"]);
    assert_eq!(store.readers_of(3).unwrap(), [2], "`y` is read by `b`, in this process's ids");
    assert_eq!(store.derivation_of(2).unwrap().unwrap().inputs, [(Some(3), digest(2))]);
    // Another process reads the store's.
    crate::content_store::forget_held_snapshot(path.to_str().unwrap());
    let other = ContentStore::open(&path).unwrap();
    assert_eq!(other.binding("b").unwrap(), Some(digest(3)));
    assert_eq!(other.binding("z").unwrap(), None);
    // The `atoms` table answers in the store's ids, as the tables it joins hold them.
    let sql = store.open_connection().unwrap();
    let value = |atom: i64| sql.query_row("SELECT value FROM atoms WHERE atom = ?1", [atom], |r| r.get::<_, String>(0)).unwrap();
    assert_eq!([value(1), value(3), value(4)], ["a", "y", "b"]);
    let atom: i64 = sql.query_row("SELECT atom FROM atoms WHERE value = 'b'", [], |r| r.get(0)).unwrap();
    assert_eq!(atom, 4);
}

/// An append a fork made in a transaction that rolled back is forgotten: its atoms are pending again, and the next
/// write stores them.
#[test]
fn a_forks_append_rolled_back_is_forgotten() {
    let path = path("fork-rollback");
    let store = ContentStore::open(&path).unwrap();
    store.intern_atoms(&["a"]).unwrap();
    store.flush_atoms().unwrap();
    store.intern_atoms(&["b"]).unwrap();
    another(&path, &["z"]);
    let handle = store.atoms_handle();
    let connection = store.open_connection().unwrap();
    connection.execute_batch("BEGIN IMMEDIATE").unwrap();
    handle.begin_write(&connection).unwrap();
    assert!(handle.forked());
    let mut b = [2i64];
    handle.to_store(&connection, ProcessIds::of_process(&mut b)).unwrap();
    assert_eq!(b, [3]);
    connection.execute_batch("ROLLBACK").unwrap();
    assert_eq!(stored(&path), ["", "a", "z"]);
    store.flush_atoms().unwrap();
    assert!(!handle.pending());
    assert_eq!(stored(&path), ["", "a", "z", "b"]);
}

/// Decision 0170's guard: every integer, untyped and blob column of a store's schema is classified, as holding atoms
/// (`ATOM_COLUMNS`, with how it is mapped across numberings) or not (`NOT_ATOMS`). A new column in neither fails here,
/// so a column of atoms is never kept unmapped; an entry for a column the schema no longer has fails too.
#[test]
fn every_stored_column_is_classified() {
    let path = path("classified");
    let store = ContentStore::open(&path).unwrap();
    drop(store);
    let connection = rusqlite::Connection::open(&path).unwrap();
    let columns: Vec<(String, String, String)> = connection
        .prepare("SELECT m.name, p.name, upper(p.type) FROM sqlite_master m, pragma_table_info(m.name) p WHERE m.type = 'table' ORDER BY 1, p.cid")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let atoms: std::collections::HashSet<(&str, &str)> = super::super::atoms::map::ATOM_COLUMNS.iter().map(|(t, c, _)| (*t, *c)).collect();
    let not: std::collections::HashSet<(&str, &str)> = super::super::atoms::map::NOT_ATOMS.iter().flat_map(|(t, cs)| cs.iter().map(move |c| (*t, *c))).collect();
    let both: Vec<_> = atoms.intersection(&not).collect();
    assert!(both.is_empty(), "classified both ways: {both:?}");
    let unclassified: Vec<String> = columns
        .iter()
        .filter(|(_, _, ty)| ty.starts_with("INT") || ty.starts_with("BLOB") || ty == "ANY" || ty.is_empty())
        .filter(|(t, c, _)| !atoms.contains(&(t.as_str(), c.as_str())) && !not.contains(&(t.as_str(), c.as_str())))
        .map(|(t, c, ty)| format!("{t}.{c} ({ty})"))
        .collect();
    assert!(unclassified.is_empty(), "columns neither in ATOM_COLUMNS nor NOT_ATOMS (decision 0170): {unclassified:?}");
    let tables: std::collections::HashSet<&str> = columns.iter().map(|(t, _, _)| t.as_str()).collect();
    let present: std::collections::HashSet<(&str, &str)> = columns.iter().map(|(t, c, _)| (t.as_str(), c.as_str())).collect();
    let stale: Vec<_> = atoms.iter().chain(&not).filter(|(t, c)| tables.contains(t) && !present.contains(&(*t, *c))).collect();
    assert!(stale.is_empty(), "classified columns the schema does not have: {stale:?}");
}

/// A forked process (decision 0170) holds strings under ids of its own: one the store has and one it lacks. Both are
/// pending until a write's rows name them, and that write maps them (`to_store`). So nothing queues a write for them:
/// not the run's end, not the store's close.
#[test]
fn a_forked_processs_unnamed_atoms_queue_no_write() {
    let path = path("forked-unnamed");
    let store = ContentStore::open(&path).unwrap();
    assert_eq!(store.intern_atoms(&["a"]).unwrap(), [1]);
    store.flush_atoms().unwrap();
    assert_eq!(store.intern_atoms(&["c"]).unwrap(), [2]);
    another(&path, &["b", "c"]);
    let handle = store.atoms_handle();
    // A stored row read names another process's atom past this one's end: this process forks.
    handle.hold_named(&[3]).unwrap();
    assert!(handle.forked());
    store.intern_atoms(&["d"]).unwrap();
    assert!(handle.pending(), "neither has a store id");
    assert!(!handle.flush_wanted(), "and no write needs one");
    drop(store);
    drop(handle);
    assert_eq!(stored(&path), ["", "a", "b", "c"], "nothing stored at the close");
}

/// A run that gave its lease back to another process waiting for it (`committed`, decision 0104) still makes new
/// atoms in its waves: provisional ids (decision 0160), with no lease taken again and so no read of the store's end there.
#[test]
fn a_run_whose_lease_another_process_took_makes_atoms_in_its_waves_without_sql() {
    let path = path("lease-wanted");
    let store = ContentStore::open(&path).unwrap();
    let atoms = store.atoms_handle();
    assert!(atoms.ready_for_run().unwrap());
    assert!(atoms.leased_now(), "a run holds the lease from before its first wave");
    store.intern_atoms(&["before"]).unwrap();
    // Another process waits for the lease: its `acquire` holds the want file shared.
    let want = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(false)
        .open(super::super::atoms::suffixed(&path, "-atoms.want")).unwrap();
    want.lock_shared().unwrap();
    // The commit looks at the want file again, not at what the arena saw before the lock (`WANT_CHECK`).
    atoms.forget_wanted();
    store.immediate_transaction(|_| Ok(())).unwrap();
    assert!(!atoms.leased_now(), "the run gave its lease to the process waiting for it");
    drop(want);
    // And the interning sees no process waiting now, so it queues no flush: the next commit writes the atom.
    atoms.forget_wanted();
    let waves = rerail_prof::code_rule_dsl::logic::profile::waves();
    let made = store.intern_atoms(&["in the waves"]).unwrap();
    assert!(!atoms.leased_now(), "the run took the lease again inside its waves, reading the store's end there");
    drop(waves);
    assert_eq!(store.atom_value(made[0]).unwrap().as_deref(), Some("in the waves"));
    // Written behind the waves with the next commit, at the id the run gave out.
    store.immediate_transaction(|_| Ok(())).unwrap();
    atoms.run_over();
    assert_eq!(stored(&path).get(made[0] as usize).map(String::as_str), Some("in the waves"));
}

/// A connection that read its database's identity just before a store was made there (by another thread, as runs at
/// once each open the process's new store, or by another process) found none. Kept, that read was the file's
/// identity for its life: every connection opened on the store later took atoms of its own (none's), and the store's
/// writes appended their pending atoms in one arena while each connection's commit hook guarded another, so a wave's
/// commit was refused (decision 0049). The read is made again, and every connection's atoms are the store's.
#[test]
fn an_identity_read_as_the_store_is_made_is_read_again() {
    let path = path("identity-race");
    let made: std::rc::Rc<std::cell::RefCell<Option<ContentStore>>> = Default::default();
    let early = rusqlite::Connection::open(&path).unwrap();
    let (store_path, slot) = (path.to_path_buf(), std::rc::Rc::clone(&made));
    atoms::AFTER_IDENTITY_READ.with(|s| *s.borrow_mut() = Some(Box::new(move || *slot.borrow_mut() = Some(ContentStore::open(&store_path).unwrap()))));
    let early_atoms = super::Atoms::attach(&early).unwrap();
    let store = made.borrow_mut().take().expect("the store made between the read and its keeping");
    assert!(std::sync::Arc::ptr_eq(&early_atoms, &store.atoms), "the read from before the store is made again");
    let mut later = rusqlite::Connection::open(&path).unwrap();
    assert!(std::sync::Arc::ptr_eq(&super::Atoms::install(&mut later).unwrap(), &store.atoms), "a later connection's commit hook guards the store's atoms");
    // A write on it with the store's atoms pending appends them, and its commit is not refused.
    store.intern_atoms(&["pending as the later connection writes"]).unwrap();
    later.execute_batch("BEGIN IMMEDIATE; CREATE TABLE written(x INTEGER); INSERT INTO written VALUES (1);").unwrap();
    atoms::commit(&later).unwrap();
    assert!(!store.atoms.pending());
}

/// Forking (decision 0170) releases `<db>-atoms.lock` so another process can take the lease: both when the fork
/// happens while this process already holds the lease (`hold_named`, `begin_write`) and when `acquire` itself forks
/// during `read_end`. Once forked, neither `ready_for_run` nor `intern_atoms` takes `<db>-atoms.lock` again.
#[test]
fn forking_releases_the_atoms_lease() {
    let lock_is_free = |db: &std::path::Path| {
        let lock = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(super::super::atoms::suffixed(db, "-atoms.lock"))
            .unwrap();
        lock.try_lock().is_ok()
    };

    // Case 1: holding the lease when another process appends and `hold_named` forks.
    let path1 = path("fork-releases-held-lease");
    let store1 = ContentStore::open(&path1).unwrap();
    let atoms1 = store1.atoms_handle();
    assert_eq!(store1.intern_atoms(&["a"]).unwrap(), [1]);
    store1.flush_atoms().unwrap();
    assert_eq!(store1.intern_atoms(&["local"]).unwrap(), [2]);
    assert!(atoms1.leased_now(), "interning took the lease");
    another(&path1, &["other-1", "other-2"]);
    atoms1.hold_named(&[3]).unwrap();
    assert!(atoms1.forked());
    assert!(!atoms1.leased_now(), "forking must drop the lease");
    assert!(lock_is_free(&path1), "another process must be able to lock -atoms.lock after fork");
    assert!(atoms1.ready_for_run().unwrap());
    assert!(!atoms1.leased_now(), "ready_for_run must not take the lease once forked");
    assert!(lock_is_free(&path1));
    atoms1.run_over();

    // Case 2: lease yielded during a run, pending provisional atoms exist, another process appends, and the next
    // `ready_for_run` -> `acquire` -> `read_end` forks.
    let path2 = path("fork-during-acquire");
    let store2 = ContentStore::open(&path2).unwrap();
    let atoms2 = store2.atoms_handle();
    assert!(atoms2.ready_for_run().unwrap());
    store2.intern_atoms(&["before"]).unwrap();
    let want = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(super::super::atoms::suffixed(&path2, "-atoms.want"))
        .unwrap();
    want.lock_shared().unwrap();
    // The commit looks at the want file again, not at what the arena saw before the lock (`WANT_CHECK`).
    atoms2.forget_wanted();
    store2.immediate_transaction(|_| Ok(())).unwrap();
    assert!(!atoms2.leased_now(), "lease yielded to waiting process");
    drop(want);
    // And the interning sees no process waiting now. Within `WANT_CHECK` of the commit's look, it saw the one that
    // left still waiting and queued a flush: the store's writer then stored "provisional" before `another` did, and
    // there was nothing to fork over.
    atoms2.forget_wanted();
    let waves = rerail_prof::code_rule_dsl::logic::profile::waves();
    store2.intern_atoms(&["provisional"]).unwrap();
    drop(waves);
    atoms2.run_over();
    another(&path2, &["remote-1", "remote-2"]);
    assert!(atoms2.ready_for_run().unwrap());
    assert!(atoms2.forked(), "acquire -> read_end forked over provisional pending atoms");
    assert!(!atoms2.leased_now(), "acquire must release -atoms.lock when read_end forks");
    assert!(lock_is_free(&path2), "-atoms.lock must be free for other processes");
    atoms2.run_over();
}

/// Two shared objects of one process (decision 0442: e.g. `default_shared()` and a `CodeRuleDslWorkspace`'s own
/// `Shared`) each have their own `Atoms` arena and writer over `<db>-atoms.lock`. A second object waiting on
/// `-atoms.want` must receive the lease promptly across all three holder states:
/// 1. `intern_atoms` took the lease with `< DUE_ATOMS` pending before any wave started the writer.
/// 2. The writer parked in `recv()` while unleased, then `ready_for_run()` took the lease with `pending == 0`.
/// 3. The writer parked in `recv()` while unleased, then `Atoms::intern_all` took the lease directly (as `setfix` does).
#[test]
fn a_second_shared_object_takes_the_atoms_lease_promptly() {
    use rerail_prof::code_rule_dsl::logic::profile::{Shared, shared_here, within};
    let path = path("two-shared-handoff");
    let machine = std::sync::Arc::clone(shared_here().machine());
    let shared_a = Shared::on(&machine);
    let shared_b = Shared::on(&machine);
    let store_a = {
        let _a = within(std::sync::Arc::clone(&shared_a));
        ContentStore::open(&path).unwrap()
    };
    let store_b = {
        let _b = within(std::sync::Arc::clone(&shared_b));
        ContentStore::open(&path).unwrap()
    };
    assert!(!std::sync::Arc::ptr_eq(&store_a.atoms, &store_b.atoms), "distinct Shared objects hold distinct Arenas");

    // Case 1: unstarted writer holding pending atoms below DUE_ATOMS.
    {
        let _a = within(std::sync::Arc::clone(&shared_a));
        assert_eq!(store_a.intern_atoms(&["from-a-1"]).unwrap(), [1]);
        assert!(store_a.atoms.leased_now());
    }
    let started = std::time::Instant::now();
    {
        let _b = within(std::sync::Arc::clone(&shared_b));
        assert_eq!(store_b.intern_atoms(&["from-b-1"]).unwrap(), [2]);
        store_b.flush_atoms().unwrap();
    }
    assert!(started.elapsed() < std::time::Duration::from_secs(10), "case 1 stalled {:?}", started.elapsed());
    assert!(!store_a.atoms.leased_now(), "holder A yielded the lease");

    // Case 2: writer already started and parked in `recv()` while unleased, then `ready_for_run()` takes lease with pending == 0.
    let run_a = {
        let _a = within(std::sync::Arc::clone(&shared_a));
        assert!(!store_a.atoms.leased_now());
        let (complete, guard) = store_a.atoms_handle().enter_run().unwrap();
        assert!(complete);
        assert!(store_a.atoms.leased_now());
        assert!(!store_a.atoms.pending());
        guard
    };
    let started = std::time::Instant::now();
    let run_b = {
        let _b = within(std::sync::Arc::clone(&shared_b));
        let (complete, guard) = store_b.atoms_handle().enter_run().unwrap();
        assert!(complete);
        guard
    };
    assert!(started.elapsed() < std::time::Duration::from_secs(10), "case 2 stalled {:?}", started.elapsed());
    assert!(!store_a.atoms.leased_now(), "holder A yielded its zero-pending run lease");
    drop(run_b);
    drop(run_a);

    // Case 3: writer parked in `recv()` while unleased, then direct `Atoms::intern_all` takes lease with pending > 0.
    {
        let _a = within(std::sync::Arc::clone(&shared_a));
        assert!(!store_a.atoms.leased_now());
        assert_eq!(store_a.atoms_handle().intern_all(&["direct-from-a"]).unwrap(), [3]);
        assert!(store_a.atoms.leased_now());
    }
    let started = std::time::Instant::now();
    {
        let _b = within(std::sync::Arc::clone(&shared_b));
        assert_eq!(store_b.intern_atoms(&["from-b-2"]).unwrap(), [4]);
        store_b.flush_atoms().unwrap();
    }
    assert!(started.elapsed() < std::time::Duration::from_secs(10), "case 3 stalled {:?}", started.elapsed());
    drop(store_b);
    drop(store_a);
    assert_eq!(stored(&path), ["", "from-a-1", "from-b-1", "direct-from-a", "from-b-2"]);
}

/// `put_prefilters_bulk` and `put_search_indexes_bulk` must intern new atoms before taking SQLite's write lock
/// (`BEGIN IMMEDIATE`), otherwise a second shared object/process holding `<db>-atoms.lock` with pending atoms cannot
/// flush into SQLite (`flush_atoms`) and both deadlock for `LEASE_WAIT` (60 s).
#[test]
fn prefilter_and_search_index_writes_do_not_deadlock_against_atoms_lease() {
    use rerail_prof::code_rule_dsl::logic::profile::{Shared, shared_here, within};
    let path = path("no-abba-deadlock");
    let machine = std::sync::Arc::clone(shared_here().machine());
    let shared_a = Shared::on(&machine);
    let shared_b = Shared::on(&machine);
    let store_a = {
        let _a = within(std::sync::Arc::clone(&shared_a));
        ContentStore::open(&path).unwrap()
    };
    let store_b = {
        let _b = within(std::sync::Arc::clone(&shared_b));
        ContentStore::open(&path).unwrap()
    };

    // Holder A holds `<db>-atoms.lock` with pending atoms; holder B publishes a prefilter with a brand-new term.
    {
        let _a = within(std::sync::Arc::clone(&shared_a));
        assert_eq!(store_a.intern_atoms(&["held-by-a-1"]).unwrap(), [1]);
    }
    let started = std::time::Instant::now();
    {
        let _b = within(std::sync::Arc::clone(&shared_b));
        let mut postings = std::collections::BTreeMap::new();
        postings.insert((1u32, "prefilter-term-b".to_owned()), vec![0u32]);
        let set = crate::content_store::prefilter::TapePrefilter {
            tape_id: TapeId(1),
            lang: 1,
            nodes: 1,
            kinds: vec![(1, 1, 0, Vec::new())],
            postings,
            cover: std::collections::BTreeMap::new(),
            missing: std::collections::BTreeMap::new(),
            residue: std::collections::BTreeMap::new(),
        };
        store_b.put_prefilters_bulk(&[set]).unwrap();
    }
    assert!(started.elapsed() < std::time::Duration::from_secs(10), "put_prefilters_bulk stalled {:?}", started.elapsed());

    // Holder A takes the lease again with pending atoms; holder B publishes a search index with a brand-new token.
    {
        let _a = within(std::sync::Arc::clone(&shared_a));
        store_a.intern_atoms(&["held-by-a-2"]).unwrap();
    }
    let started = std::time::Instant::now();
    {
        let _b = within(std::sync::Arc::clone(&shared_b));
        store_b
            .put_search_indexes_bulk(&[TapeSearchIndex {
                tape_id: TapeId(1),
                index_version: 1,
                node_count: 1,
                has_errors: false,
                kind_tokens: "k9001".to_owned(),
            }])
            .unwrap();
    }
    assert!(started.elapsed() < std::time::Duration::from_secs(10), "put_search_indexes_bulk stalled {:?}", started.elapsed());
    drop(store_b);
    drop(store_a);
    let all = stored(&path);
    assert!(all.iter().any(|s| s == "held-by-a-1"), "{all:?}");
    assert!(all.iter().any(|s| s == "prefilter-term-b"), "{all:?}");
    assert!(all.iter().any(|s| s == "held-by-a-2"), "{all:?}");
    assert!(all.iter().any(|s| s == "k9001"), "{all:?}");
}

/// `Atoms::enter_run` pairs `ready_for_run()` with a `Drop` guard so an early error return never leaks `runs`
/// or leaves `<db>-atoms.lock` pinned.
#[test]
fn enter_run_releases_the_atoms_lease_when_dropped_early() {
    let path = path("enter-run-guard");
    let store = ContentStore::open(&path).unwrap();
    let atoms = store.atoms_handle();
    fn failing_run(atoms: &std::sync::Arc<super::Atoms>) -> Result<(), &'static str> {
        let (complete, _guard) = atoms.enter_run().unwrap();
        assert!(complete);
        assert!(atoms.leased_now());
        Err("simulated early failure")
    }
    assert!(failing_run(&atoms).is_err());
    assert!(!atoms.leased_now(), "dropping RunLease must release the lease when pending == 0");
    let lock = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(super::super::atoms::suffixed(&path, "-atoms.lock"))
        .unwrap();
    assert!(lock.try_lock().is_ok(), "-atoms.lock must be free after RunLease drops");
}
