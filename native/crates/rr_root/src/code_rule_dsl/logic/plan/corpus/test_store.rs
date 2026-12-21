//! Each test's own store, copied from a template (the data-layer repository's SQLite fixtures, `conform/conftest.py`).
//!
//! A test that does not name a store (`TEST_TAPE_CACHE`, `RERAIL_TAPE_CACHE`) gets one of its own on first use: a
//! copy of the template, cloned (APFS `clonefile`, else a copy) into a directory of its own, and removed when the
//! test's thread ends. No test sees what another left behind, and none waits on another's leases (O146).
//!
//! The template holds what every test would otherwise make first: the rule library's phase 0 (each module's tape and
//! its loads, `bootstrap.rerail`'s plan) and the core program's plan. It is made once per build (keyed by the build's
//! identities, `build_ids`), by the first test process that wants it, under a file lock; the processes after it find
//! it ready (`<key>.ready`). It is written to a staging store, drained (atoms, queued writes), and published with
//! `VACUUM INTO` and a rename, so a reader never sees half of one. A binary that registers no language (a lower
//! crate's) cannot run phase 0: its template is an empty store, and it says so once.
//!
//! A store a test names (`TEST_TAPE_CACHE`, or one it hands a process it starts) begins as a copy of the template too,
//! where it is not there yet (`begun`): a fresh store is one that holds nothing of the test's own program.
//!
//! A copy is a new store: the template has no identity, and a copy takes its own (`store_identity`) at its first open,
//! as a store created does. So a copy is a clone and nothing more.
use std::path::{Path, PathBuf};

/// Where templates are kept, one per build.
fn templates() -> PathBuf {
    harness_folder(super::user_temp_directory("rerail-store-templates"))
}

/// Where the tests' stores are: one directory each, `<pid>-<n>`, so that sweeping them reads only theirs.
fn copies() -> PathBuf {
    harness_folder(super::user_temp_directory("rerail-test-stores"))
}

/// One of the test harness's own folders, kept to the mapped files' rules (`rerail_blocks::mapped`): the user's alone.
/// Folders made before the rules (a umask of 002 made them 775, their files 664) have group and world access taken
/// off them and everything under them, once a process. The harness's own: a product run refuses such a folder.
fn harness_folder(dir: PathBuf) -> PathBuf {
    static DONE: std::sync::Mutex<Vec<PathBuf>> = std::sync::Mutex::new(Vec::new());
    let mut done = DONE.lock().unwrap_or_else(|e| e.into_inner());
    if !done.contains(&dir) {
        #[cfg(unix)]
        fn private(p: &Path) {
            use std::os::unix::fs::{MetadataExt, PermissionsExt};
            let Ok(m) = std::fs::symlink_metadata(p) else { return };
            // SAFETY: `geteuid` reads the process's effective user id; it cannot fail and touches no memory.
            if m.file_type().is_symlink() || m.uid() != unsafe { libc::geteuid() } {
                return;
            }
            if m.mode() & 0o077 != 0 {
                let _ = std::fs::set_permissions(p, std::fs::Permissions::from_mode(m.mode() & 0o7700));
            }
            if m.is_dir() {
                for e in std::fs::read_dir(p).into_iter().flatten().flatten() {
                    private(&e.path());
                }
            }
        }
        #[cfg(unix)]
        private(&dir);
        done.push(dir.clone());
    }
    dir
}

/// Another build's template unused this long is removed: every build of the engine has its own (an edit is a new
/// build), so they are many while one works.
const STALE: std::time::Duration = std::time::Duration::from_secs(3600);

thread_local! {
    /// This thread fills the template (`make`): its runs take the switches without making it first.
    static FILLING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether this thread fills the template (`make`). What its runs keep for the process (phase 0's graphs) the process's
/// own runs would find made, and skip the work a test of them compares (`phase0::graphs`).
pub(super) fn filling() -> bool {
    FILLING.with(std::cell::Cell::get)
}

/// The template made, before a test's thread takes the switches (`switches::reading`, `switches::set`): no thread waits
/// for it while it holds them, so its runs never wait behind a thread that waits for it. Off a test's thread (`own`:
/// a pool's, or a process the tests start) nothing reads the template, so nothing makes it.
pub(super) fn ready() {
    if !FILLING.with(std::cell::Cell::get) && std::thread::current().name().is_some_and(|n| n.contains("::")) {
        template();
    }
}

/// The template for this build: made once, by whichever process gets there first.
pub fn template() -> &'static Path {
    static PATH: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    PATH.get_or_init(|| {
        let key = format!("{}-{}", &crate::code_rule_dsl::build_ids::engine()[..16], &crate::code_rule_dsl::build_ids::grammar()[..16]);
        let dir = templates();
        crate::content_store::prepare_cache_directory(&dir).expect("the templates' directory");
        let path = dir.join(format!("{key}.sqlite"));
        let ready = dir.join(format!("{key}.ready"));
        let _lock = Lock::take(&dir.join(format!("{key}.lock")));
        if !(path.exists() && std::fs::read_to_string(&ready).is_ok_and(|k| k == key)) {
            // Test plumbing, not a run's SQL: the strict mode (`RERAIL_SQL_STRICT`) leaves it alone.
            crate::code_rule_dsl::logic::profile::behind(|| make(&path));
            std::fs::write(&ready, &key).expect("the template's ready mark");
        } else {
            // Used: its mark is fresh, so no other process takes it for stale.
            let _ = std::fs::write(&ready, &key);
        }
        sweep_templates(&dir, &key);
        path
    })
}

/// Makes the template at `path`: a staging store filled on a thread of its own (it names its store, as a test does),
/// drained, and published whole.
fn make(path: &Path) {
    let staging = path.with_extension(format!("{}.{}.build", std::process::id(), nanos()));
    crate::content_store::prepare_cache_directory(&staging).expect("the template's staging directory");
    let store = staging.join("store.sqlite");
    let filling = store.clone();
    // The thread fills it for its starter, on its starter's object (decision 0442; a test's: the tests' one).
    let shared = crate::code_rule_dsl::logic::profile::shared_here();
    let filled = std::thread::Builder::new()
        .name("store template".into())
        // Test plumbing, not a run's SQL: the strict mode (`RERAIL_SQL_STRICT`) leaves it alone.
        .spawn(move || {
            let _within = crate::code_rule_dsl::logic::profile::within(shared);
            // Its runs skip `ready` (they fill the template), and take nothing the thread that waits on them holds.
            FILLING.with(|f| f.set(true));
            crate::code_rule_dsl::logic::profile::behind(|| fill(&filling))
        })
        .expect("the template's thread")
        .join()
        .unwrap_or_else(|panic| Err(panic.downcast_ref::<String>().cloned().or_else(|| panic.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()));
    if let Err(why) = filled {
        eprintln!("rerail: the test stores' template holds no library ({why}); every test's store starts empty");
        // The failed fill's runs may have queued writes behind them, and the process holds what it read of the store:
        // its writes drained and the store forgotten before its folder goes. Left, a late write's rows landed in the
        // empty store made in its place, naming kept facts files its folder did not hold, and every copy's first run
        // failed ("a space's kept facts: No such file or directory").
        if let Ok(handle) = crate::content_store::ContentStore::open(&store) {
            let _ = handle.written();
        }
        crate::content_store::ContentStore::forget(&store);
        let _ = remove_tree(&staging);
        crate::content_store::prepare_cache_directory(&staging).expect("the template's staging directory");
        drop(crate::content_store::ContentStore::open(&store).expect("an empty store"));
    }
    // Its atoms' blocks frozen (each shrunk to what it holds: a copy's first write starts its own, decision 0401), and
    // its folders (the atoms', the tapes' and sources', the frames' and the memo's) copied beside it: its rows name them.
    crate::content_store::atoms::freeze_blocks(&store).expect("the template's atoms, frozen");
    let published = path.with_extension(format!("{}.{}.tmp", std::process::id(), nanos()));
    let db = rusqlite::Connection::open(&store).expect("the template's staging store");
    db.execute("VACUUM INTO ?1", [published.to_string_lossy()]).expect("the template, written whole");
    drop(db);
    for suffix in FOLDERS {
        clone_dir(&beside(&store, suffix), &beside(&published, suffix)).expect("the template's folders, copied");
    }
    // Published as a copy needs it: in WAL mode (a store's first open would switch it), and with no identity (each
    // copy takes its own at its first open, `ContentStore::initialize`), so that a copy is a clone and nothing more.
    let db = rusqlite::Connection::open(&published).expect("the published template");
    db.execute_batch("DELETE FROM store_identity; PRAGMA journal_mode=WAL;").expect("the template, made ready to copy");
    drop(db);
    // The folders first: a reader of the template's file finds what it names.
    for suffix in FOLDERS {
        let (made, at) = (beside(&published, suffix), beside(path, suffix));
        if at.exists() {
            remove_tree(&at).expect("the old template's folders");
        }
        if made.exists() {
            std::fs::rename(&made, &at).expect("the template's folders, published");
        }
    }
    std::fs::rename(&published, path).expect("the template, published");
    let _ = remove_tree(&staging);
    crate::content_store::ContentStore::forget(&store);
    held_whole(path);
}

/// The template at `path` holds every kept facts file its rows name: a copy of one that did not failed at its first
/// run, far from the cause.
fn held_whole(path: &Path) {
    let db = rusqlite::Connection::open(path).expect("the published template");
    let mut q = db.prepare("SELECT space, name FROM facts_chain").expect("the template's kept facts");
    let rows: Vec<([u8; 32], String)> = q
        .query_map([], |r| Ok((r.get::<_, Vec<u8>>(0)?.try_into().unwrap_or([0; 32]), r.get(1)?)))
        .expect("the template's kept facts")
        .collect::<Result<_, _>>()
        .expect("the template's kept facts");
    for (space, name) in rows {
        let file = crate::content_store::kept_facts::space_dir(path, &space).join(&name);
        assert!(file.is_file(), "the store template names a kept facts file it does not hold: {}", file.display());
    }
}

/// Phase 0 over every library module, the engine's phase programs and the core program, then a run of the core program
/// over an empty corpus: what a test's first run would do before it reads its own files. Without the phase programs,
/// each test whose runs had phases derived phase 1's graph (`typing/programs/sources.rerail`) in a bootstrap run of
/// its own.
fn fill(store: &Path) -> std::result::Result<(), String> {
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = Some(store.to_owned()));
    let lib = dunce::canonicalize(crate::code_rule_dsl::logic::rr::library()).map_err(|e| e.to_string())?;
    let mut seeds = vec![super::phase0::Seed::Text { t_shape: false, includes: vec![(0, "core.rerail".to_owned())], phases: Vec::new() }];
    let mut modules = Vec::new();
    rule_files(&lib, &mut modules);
    if let Ok(phases) = dunce::canonicalize(super::phases::builtin_dir()) {
        rule_files(&phases, &mut modules);
    }
    modules.sort();
    seeds.extend(modules.into_iter().map(super::phase0::Seed::File));
    super::phase0::graphs(&seeds).map_err(|e| e.to_string())?;
    let program = "#include \"core.rerail\"\n.decl defs(s: symbol)\ndefs(x) :- kind(n, \"function_definition\"), field(n, \"name\", i), text(i, x).\n.output defs\n";
    let program = crate::code_rule_dsl::logic::rr::print_version(&crate::code_rule_dsl::logic::rr::parse_version(program).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let corpus = templates().join("corpus");
    std::fs::create_dir_all(&corpus).map_err(|e| e.to_string())?;
    // One Python file, so the run has phase 1 (`phases::sources`, over the source files of the run's language): its
    // program, the same in every test's run of Python files, is prepared and stored here (decision 0073). Over no file
    // phase 1 did not run, and each test process prepared `sources.rerail` again.
    std::fs::write(corpus.join("a.py"), "import os\n\ndef f():\n    return os.sep\n").map_err(|e| e.to_string())?;
    let out = store.with_extension("out");
    let binding = crate::code_rule_dsl::typing::file_local::Binding::Cpu;
    super::run_with_options(&[&program], &corpus, None, &out, "program", binding, 1 << 18, &Default::default(), &serde_json::Value::Null).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_dir_all(&out);
    super::TEST_TAPE_CACHE.with(|p| *p.borrow_mut() = None);
    let handle = crate::content_store::ContentStore::open(store).map_err(|e| e.to_string())?;
    handle.flush_atoms().map_err(|e| e.to_string())?;
    handle.written().map_err(|e| e.to_string())?;
    // Its segments in one file each kind: every test store copies the template's files, and removes its copy at
    // the end. Filled, the rule library's sources were one segment each (247 files, most of them one source), and
    // copying and removing them was a fifth of a store-heavy test's thread (the reach index's, on m3).
    handle.pack_object_segments().map_err(|e| e.to_string())?;
    handle.pack_memo_pack().map_err(|e| e.to_string())?;
    Ok(())
}

fn rule_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            rule_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rerail") {
            out.push(path);
        }
    }
}

/// A test's own store: its directory goes when it is dropped.
#[derive(Debug)]
pub struct Store {
    dir: PathBuf,
    path: PathBuf,
}

impl Store {
    /// The store's file.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for Store {
    fn drop(&mut self) {
        // Its observer goes with it (`observe::forget`): the store's own handles have closed with the test's runs.
        crate::content_store::observe::forget(&crate::content_store::observe::store_beside(&self.path));
        crate::content_store::ContentStore::forget(&self.path);
        let _ = remove_tree(&self.dir);
    }
}

/// The files under `dir` this process holds open, each named once a descriptor (macOS: `F_GETPATH`).
#[cfg(target_vendor = "apple")]
pub fn held_under(dir: &Path) -> Vec<String> {
    let dir = dunce::canonicalize(dir).unwrap_or_else(|_| dir.to_owned());
    let prefix = format!("{}/", dir.display());
    (0..8192)
        .filter_map(|fd| {
            let mut buf = [0u8; libc::PATH_MAX as usize];
            // SAFETY: F_GETPATH writes at most PATH_MAX bytes into `buf`.
            let named = unsafe { libc::fcntl(fd, libc::F_GETPATH, buf.as_mut_ptr()) } == 0;
            let path = std::ffi::CStr::from_bytes_until_nul(&buf).ok()?.to_string_lossy().into_owned();
            (named && path.starts_with(&prefix)).then(|| format!("{fd}: {path}"))
        })
        .collect()
}

/// A copy of the template, in a directory of its own: a clone, which becomes a store of its own (its identity) at its
/// first open.
pub fn copy() -> Store {
    let template = template();
    static SWEPT: std::sync::Once = std::sync::Once::new();
    SWEPT.call_once(sweep_copies);
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = copies().join(format!("{}-{n}", std::process::id()));
    let _ = remove_tree(&dir);
    crate::content_store::prepare_cache_directory(&dir).expect("a test store's directory");
    let path = dir.join("store.sqlite");
    clone_file(template, &path).expect("a copy of the template");
    for suffix in FOLDERS {
        clone_dir(&beside(template, suffix), &beside(&path, suffix)).expect("a copy of the template's folders");
    }
    Store { dir, path }
}

/// The racy window (`RERAIL_RACY_MS`, `content_store::racy_ns`) of the tests whose runs trust their unchanged files by
/// their stat: set on their child processes, or for their own runs (`switches::set`). Past the default 2 s they slept
/// 2.1 s each (7 tests of the corpus), on file systems whose times are exact.
pub const TEST_RACY_MS: &str = "100";

/// Waits out `TEST_RACY_MS`, twice over: what was written before now is trusted by its stat by a run under it.
pub fn past_test_racy_window() {
    std::thread::sleep(std::time::Duration::from_millis(2 * TEST_RACY_MS.parse::<u64>().expect("a window in ms")));
}

/// The store a test names at `path` (`TEST_TAPE_CACHE`, or one it hands a child process) begun as a copy of the
/// template where it is not there yet, as a test's own store is (`copy`). A store begun empty ran phase 0 over the rule
/// library and planned the core program again, as `fill` does, before its test's own work: for a test of a few runs
/// over a few files, most of its time (a child's cold run of the pickle policy over three files, 4.3 s, ran phase 0
/// for 0.8 s of it). Not the template's own staging store, nor while the template is filled.
pub fn begun(path: &Path) {
    if filling() || path.starts_with(templates()) || path.exists() {
        return;
    }
    let template = template();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).expect("a test store's directory");
    }
    // The folders first, then the file under a name of its own, renamed: a reader of the store's file finds what it names.
    for suffix in FOLDERS {
        clone_dir(&beside(template, suffix), &beside(path, suffix)).expect("a copy of the template's folders");
    }
    let at = path.with_extension(format!("{}.{}.begun", std::process::id(), nanos()));
    clone_file(template, &at).expect("a copy of the template");
    std::fs::rename(&at, path).expect("a test store, begun from the template");
}

thread_local! {
    /// This test's store (`own`), made on first use and removed when the test's thread ends.
    static OWN: std::cell::OnceCell<Store> = const { std::cell::OnceCell::new() };
}

/// The store of the test whose run a job works for (`carried`), in the job's context.
#[derive(Clone, Default)]
struct Handed(Option<PathBuf>);

/// Carries the test's store to a job on another thread (`run_state`): the job's runs use the store of the test that
/// started it, not the process's.
pub fn carried(c: &mut crate::code_rule_dsl::logic::run_state::Capture) {
    let named = std::thread::current().name().is_some_and(|n| n.contains("::"));
    // The store this thread's runs use (`tape_cache_path`'s order): the one its test names (`TEST_TAPE_CACHE`), else
    // the one it was handed, else the process's when it names one (`RERAIL_TAPE_CACHE`, `use_store`: the job's runs
    // find it themselves), else its own. Handed its own over the process's, a job wrote a fresh copy where the test's
    // runs read the named store.
    let mine = super::TEST_TAPE_CACHE
        .with(|p| p.borrow().clone())
        .or_else(handed)
        .or_else(|| (named && !super::names_its_store()).then(|| OWN.with(|own| own.get_or_init(copy).path.clone())));
    c.part(&["OWN"], crate::code_rule_dsl::logic::run_state::Shared(mine, hand));
    c.part(&["SINKS"], crate::code_rule_dsl::logic::run_state::Shared(sinks(), hand_sinks));
}

/// The files a test's runs append their split's crossings to (`crossings_checked`, `nodes_checked`,
/// `positions_checked`), in place of `RERAIL_CROSSINGS`, `RERAIL_NODE_CROSSINGS` and `RERAIL_POSITIONS`: the
/// environment is the process's, and the tests of one process (`cargo test`) run at once, each its own lists.
#[derive(Clone, Debug)]
pub struct Sinks {
    pub crossings: PathBuf,
    pub nodes: PathBuf,
    pub positions: PathBuf,
}

thread_local! {
    /// This thread's test's sinks (`with_sinks`), or those of the test a job on it works for (`carried`).
    static SINKS: std::cell::RefCell<Option<Sinks>> = const { std::cell::RefCell::new(None) };
}

/// The sinks of the test whose run this thread works for, if it named any.
pub fn sinks() -> Option<Sinks> {
    SINKS.with(|s| s.borrow().clone())
}

/// While the guard lives, this thread's runs (and the jobs they start) append their crossings to `sinks`.
pub fn with_sinks(sinks: Sinks) -> impl Drop {
    hand_sinks(Some(sinks))
}

fn hand_sinks(sinks: Option<Sinks>) -> impl Drop {
    struct Handed(Option<Sinks>);
    impl Drop for Handed {
        fn drop(&mut self) {
            SINKS.with(|s| s.replace(self.0.take()));
        }
    }
    Handed(SINKS.with(|s| s.replace(sinks)))
}

/// The store this job was handed (`carried`), if any.
pub(super) fn handed() -> Option<PathBuf> {
    crate::code_rule_dsl::logic::profile::bound::<Handed>().0
}

/// While the guard lives, this job's runs use `store` (another thread's test's).
fn hand(store: Option<PathBuf>) -> crate::code_rule_dsl::logic::profile::Bound {
    crate::code_rule_dsl::logic::profile::bind(Handed(store))
}

/// The store of the test on this thread, made on first use; on a job's thread, the store of the test that started it
/// (`carried`). Off a test's thread (one the harness did not name after a test: a pool's), `None`, said once per
/// thread name.
pub(super) fn own() -> Option<PathBuf> {
    if let Some(handed) = handed() {
        return Some(handed);
    }
    let thread = std::thread::current();
    let name = thread.name().unwrap_or("");
    if !name.contains("::") {
        static SAID: std::sync::Mutex<std::collections::BTreeSet<String>> = std::sync::Mutex::new(std::collections::BTreeSet::new());
        if SAID.lock().unwrap_or_else(|e| e.into_inner()).insert(name.to_owned()) {
            eprintln!("rerail: a store asked for off a test's thread ({name:?}): the process's");
        }
        return None;
    }
    Some(OWN.with(|own| own.get_or_init(copy).path.clone()))
}

/// Whether `path` is the store of the test on this thread (its own, not one shared with other threads), or the one a
/// job was handed by its test (`carried`): the same test's store, whose observer goes with it (`Store`'s drop forgets
/// the store's one observer; a job's own would hold its files open past the test).
pub(super) fn is_own(path: &Path) -> bool {
    OWN.with(|own| own.get().is_some_and(|s| s.path == path)) || handed().is_some_and(|h| h == path)
}

/// Removes the directories of test processes that have exited.
fn sweep_copies() {
    for entry in std::fs::read_dir(copies()).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(pid) = name.split('-').next().and_then(|p| p.parse::<i32>().ok()) else { continue };
        if crate::content_store::process_gone(pid) {
            let _ = remove_tree(&entry.path());
        }
    }
}

/// Removes other builds' templates unused for `STALE`, and staging left by a process that died building one.
fn sweep_templates(dir: &Path, key: &str) {
    let now = std::time::SystemTime::now();
    let age = |path: &Path| std::fs::metadata(path).and_then(|m| m.modified()).ok().and_then(|t| now.duration_since(t).ok());
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        // By the template itself: one whose ready mark is gone is swept too, aged by its own time.
        let Some(other) = name.strip_suffix(".sqlite") else { continue };
        if other == key {
            continue;
        }
        let old = age(&dir.join(format!("{other}.ready"))).or_else(|| age(&entry.path())).is_some_and(|age| age > STALE);
        if old {
            for suffix in [".sqlite", ".ready", ".lock"] {
                let _ = std::fs::remove_file(dir.join(format!("{other}{suffix}")));
            }
            for suffix in FOLDERS {
                let _ = remove_tree(&dir.join(format!("{other}.sqlite{suffix}")));
            }
        }
    }
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(pid) = name.split('.').nth(1).and_then(|p| p.parse::<i32>().ok()) else { continue };
        if !(name.ends_with(".build") || name.ends_with(".tmp")) {
            continue;
        }
        if crate::content_store::process_gone(pid) {
            let path = entry.path();
            let _ = if path.is_dir() { remove_tree(&path) } else { remove_file_any(&path) };
        }
    }
}

/// Removes `dir` and its contents; on Windows clears the read-only attribute on frozen `.blk` files first so
/// `remove_dir_all` does not fail with `ERROR_ACCESS_DENIED`.
fn remove_tree(dir: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        clear_readonly_tree(dir);
    }
    std::fs::remove_dir_all(dir)
}

fn remove_file_any(path: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    if let Ok(meta) = std::fs::metadata(path)
        && meta.permissions().readonly()
    {
        let mut perms = meta.permissions();
        perms.set_readonly(false);
        let _ = std::fs::set_permissions(path, perms);
    }
    std::fs::remove_file(path)
}

#[cfg(windows)]
fn clear_readonly_tree(dir: &Path) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if let Ok(ft) = entry.file_type() {
            if ft.is_dir() {
                clear_readonly_tree(&path);
            } else if let Ok(meta) = entry.metadata()
                && meta.permissions().readonly()
            {
                let mut perms = meta.permissions();
                perms.set_readonly(false);
                let _ = std::fs::set_permissions(&path, perms);
            }
        }
    }
}

/// The folders beside a store's file that its rows name files in: its atoms' and kept facts' blocks (decision 0401),
/// its tapes' and sources' segments and its memo's (0295).
const FOLDERS: [&str; 4] = [".atoms", ".facts", ".objects", ".memo"];

/// The folder `suffix` beside the store at `path`.
fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// The files of folder `from` cloned into `to` (made), where there is one, and its folders' in turn: the kept facts
/// are a folder a space (`kept_facts::space_dir`, `.facts/<space>/`), and a copy that took the top level alone held
/// rows naming files it lacked ("a space's kept facts: No such file or directory").
fn clone_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    let Ok(entries) = std::fs::read_dir(from) else { return Ok(()) };
    crate::content_store::prepare_cache_directory(to)?;
    for e in entries.flatten() {
        let kind = e.file_type()?;
        if kind.is_file() {
            clone_file(&e.path(), &to.join(e.file_name()))?;
        } else if kind.is_dir() {
            // A folder's own folders too: the kept facts' blocks are in one per space (`kept_facts::space_dir`,
            // decision 0401). Copied flat, a copy's rows named blocks it did not have, and its first run failed:
            // "a space's kept facts: No such file or directory".
            clone_dir(&e.path(), &to.join(e.file_name()))?;
        }
    }
    Ok(())
}

/// `to`, a clone of `from` where the file system makes one (APFS), else a copy.
fn clone_file(from: &Path, to: &Path) -> std::io::Result<()> {
    #[cfg(target_vendor = "apple")]
    {
        use std::os::unix::ffi::OsStrExt as _;
        let a = std::ffi::CString::new(from.as_os_str().as_bytes())?;
        let b = std::ffi::CString::new(to.as_os_str().as_bytes())?;
        // SAFETY: both are NUL-terminated paths that live across the call.
        if unsafe { libc::clonefile(a.as_ptr(), b.as_ptr(), 0) } == 0 {
            return Ok(());
        }
    }
    std::fs::copy(from, to).map(|_| ())
}

fn nanos() -> u128 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos())
}

/// An exclusive lock on a file, across processes, until dropped.
struct Lock(std::fs::File);

impl Lock {
    fn take(path: &Path) -> Lock {
        let file = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(path).expect("the template's lock");
        while let Err(error) = file.lock() {
            assert_eq!(error.kind(), std::io::ErrorKind::Interrupted, "the template's lock: {error}");
        }
        Lock(file)
    }
}

#[cfg(test)]
mod tests {
    /// A store copied as a test's store is (`copy`: its file and `FOLDERS`) carries its memo packs: the copy's rows
    /// find the template's bytes (decision 0240 §4), and its own writes go after them. Its file alone was copied
    /// before, so its rows named a pack the copy's writer began again. PR #508's 62b554c01 (t47).
    #[test]
    fn a_template_is_published_and_copied_with_its_memo_packs() {
        use crate::content_store::{ContentStore, MemoPut};
        let dir = tempfile::tempdir().unwrap();
        // The template's folder is the user's alone, as a store's must be (decision 0574): a temporary folder's mode
        // is the umask's (a host's 002 left it 775, and the template's open refused it).
        #[cfg(unix)]
        std::fs::set_permissions(dir.path(), std::os::unix::fs::PermissionsExt::from_mode(0o700)).unwrap();
        let space = crate::content_store::local_space(&[7u8; 32]);
        let put = |part: i64, byte: u8| MemoPut { part, path: format!("{part}.py"), digest: [part as u8; 32], key: 1, bytes: vec![byte; 100], over: false };
        let template = dir.path().join("template.sqlite");
        ContentStore::open(&template).unwrap().put_memo_entries(&space, (0..4).map(|p| put(p, 1)).collect(), 4).unwrap();
        let copy = dir.path().join("copy/store.sqlite");
        crate::content_store::prepare_cache_directory(copy.parent().unwrap()).unwrap();
        super::clone_file(&template, &copy).unwrap();
        for suffix in super::FOLDERS {
            super::clone_dir(&super::beside(&template, suffix), &super::beside(&copy, suffix)).unwrap();
        }
        let store = ContentStore::open(&copy).unwrap();
        store.put_memo_entries(&space, (4..8).map(|p| put(p, 2)).collect(), 4).unwrap();
        let read = store.memo_entries(&space, &(0..8).collect::<Vec<_>>(), true).unwrap();
        assert_eq!(read.len(), 8, "the template's entries and the copy's each find their bytes");
        for (part, blob) in read {
            assert!(blob.bytes.bytes().iter().all(|&b| b == if part < 4 { 1 } else { 2 }), "part {part} reads the bytes it was put with");
        }
    }

    /// Another build's template unused for an hour goes, by its mark's time or, without one, its own; a fresh one and
    /// this build's stay.
    #[test]
    fn another_builds_template_unused_for_an_hour_is_swept() {
        let dir = tempfile::tempdir().unwrap();
        let at = |name: &str, ago: u64| {
            let file = std::fs::File::create(dir.path().join(name)).unwrap();
            file.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(ago)).unwrap();
        };
        at("old.sqlite", 7200);
        at("old.lock", 7200);
        at("unmarked.sqlite", 7200);
        at("fresh.sqlite", 7200);
        at("fresh.ready", 60);
        at("mine.sqlite", 7200);
        super::sweep_templates(dir.path(), "mine");
        let left: std::collections::BTreeSet<String> = std::fs::read_dir(dir.path()).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        assert_eq!(left, ["fresh.ready", "fresh.sqlite", "mine.sqlite"].map(String::from).into_iter().collect());
    }
}
