//! Per-thread SQLite connections, connection pragmas, and the busy retry every store write runs
//! under.

use super::{ContentStore, StoreError, StoreResult};
use parking_lot::{ArcMutexGuard, Mutex as ParkingMutex, RawMutex};
use rerail_blocks::block::Flush;
use rusqlite::{Connection, OpenFlags, TransactionBehavior};
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// How long the store writes of one operation wait out other writers before they report `Busy`.
/// Each attempt waits at most one busy timeout (`wait_for_writer`), so a cancelled write notices
/// between attempts.
const BUSY_DEADLINE: Duration = Duration::from_secs(10);
/// The first and the largest backoff between a write's attempts.
const BUSY_BACKOFF_FIRST: Duration = Duration::from_millis(2);
const BUSY_BACKOFF_MAX: Duration = Duration::from_millis(200);
/// How long one attempt waits on another writer inside SQLite before it reports `Busy`.
const BUSY_TIMEOUT: Duration = Duration::from_millis(250);
/// SQLite's own delays between the checks of a busy lock (`sqliteDefaultBusyCallback`).
const BUSY_POLL_DELAYS_MS: [u64; 12] = [1, 2, 5, 10, 15, 20, 25, 25, 25, 50, 50, 100];

#[cfg(any(test, feature = "test-hooks"))]
type AttemptHook = Box<dyn FnMut(Duration) -> Duration>;
#[cfg(any(test, feature = "test-hooks"))]
type WaitHook = Box<dyn FnMut(usize)>;
#[cfg(any(test, feature = "test-hooks"))]
thread_local! {
    /// Replaces `BUSY_DEADLINE` for writes on this thread, so a test reaches the deadline fast.
    pub static BUSY_DEADLINE_OVERRIDE: std::cell::Cell<Option<Duration>> =
        const { std::cell::Cell::new(None) };
    /// Replaces the busy timeout (one attempt's wait) of writes on this thread, so a test's
    /// deadline spans many attempts instead of one or two: a scheduler stall
    /// then cannot decide how many retries it sees.
    pub static BUSY_TIMEOUT_OVERRIDE: std::cell::Cell<Option<Duration>> =
        const { std::cell::Cell::new(None) };

    /// Runs on each of this thread's write attempts that found the store busy, with how long the
    /// operation's writes have waited so far, and returns time to add to that wait without
    /// sleeping it: a test spends a deadline without waiting for it.
    pub static BUSY_ATTEMPT_HOOK: RefCell<Option<AttemptHook>> =
        const { RefCell::new(None) };
    /// Runs on each check of a busy lock inside SQLite on this thread, with the number of checks
    /// so far in that wait: a test releases a writer once another is waiting on it.
    pub static BUSY_WAIT_HOOK: RefCell<Option<WaitHook>> =
        const { RefCell::new(None) };
}

thread_local! {
    /// How long this thread has waited on the lock inside the current SQLite wait.
    static WAIT_SPENT: std::cell::Cell<Duration> = const { std::cell::Cell::new(Duration::ZERO) };
    /// How long this thread has waited on the lock inside SQLite since its write attempt began.
    static ATTEMPT_WAITED: std::cell::Cell<Duration> =
        const { std::cell::Cell::new(Duration::ZERO) };
    /// Whether this thread's SQLite waits give up at once (`immediate_transaction_no_wait`).
    static NO_BUSY_WAIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Whether this thread runs an attempt of `retry_busy`, or one attempt its caller retries
    /// (`immediate_transaction_once`): a `begin` inside one leaves the retry to it.
    static IN_RETRY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

thread_local! {
    /// How long the writes under this thread's `OperationDeadline` have waited on other writers;
    /// `None` outside one, where each write has a deadline of its own.
    static OPERATION_WAITED: std::cell::Cell<Option<Duration>> =
        const { std::cell::Cell::new(None) };
}

/// Makes every store write this thread runs while it lives share one `BUSY_DEADLINE` instead of
/// one each: an apply publishing in several passes, promoting, renewing and removing waits on
/// other writers for one deadline in all, not one per write; a Git snapshot publication likewise
/// across its batches. The deadline is the time the operation's writes spent waiting: attempts
/// that found the store busy, the backoff after them, and the time any attempt, a successful one
/// included, spent waiting for the write lock inside SQLite. Work between writes never spends it.
/// Once it is spent, a write makes a single attempt, and reports `Busy` if that finds the store
/// held, without retrying; a free store is still written. Writes outside a deadline
/// (maintenance) keep a deadline of their own. Entering one inside another joins the outer one.
pub struct OperationDeadline {
    owned: bool,
}

impl OperationDeadline {
    pub fn enter() -> Self {
        let owned = OPERATION_WAITED.get().is_none();
        if owned {
            OPERATION_WAITED.set(Some(Duration::ZERO));
        }
        Self { owned }
    }
}

impl Drop for OperationDeadline {
    fn drop(&mut self) {
        if self.owned {
            OPERATION_WAITED.set(None);
        }
    }
}

fn busy_deadline() -> Duration {
    #[cfg(any(test, feature = "test-hooks"))]
    if let Some(deadline) = BUSY_DEADLINE_OVERRIDE.get() {
        return deadline;
    }
    BUSY_DEADLINE
}

/// What other writers cost a write: its attempts that found the store busy, and the time those
/// attempts and the backoff after them took.
#[derive(Clone, Copy, Debug, Default)]
pub struct BusyRetries {
    pub retries: usize,
    pub wait_nanoseconds: u64,
}

/// Runs `attempt` until it returns anything but `Busy`, re-running it whole after a jittered
/// exponential backoff; `Busy` once `BUSY_DEADLINE` of waiting has passed, counting what the
/// thread's other writes under the same `OperationDeadline` already waited. Every store write
/// that takes the write lock runs under it, so one writer's long transaction delays the others
/// instead of failing them.
pub(super) fn retry_busy<T>(
    retries: &mut BusyRetries,
    mut attempt: impl FnMut() -> StoreResult<T>,
) -> StoreResult<T> {
    let deadline = busy_deadline();
    let mut waited = OPERATION_WAITED.get().unwrap_or_default();
    let shared = OPERATION_WAITED.get().is_some();
    let mut backoff = BUSY_BACKOFF_FIRST;
    loop {
        ATTEMPT_WAITED.set(Duration::ZERO);
        let attempt_started = Instant::now();
        let outer = IN_RETRY.replace(true);
        let outcome = attempt();
        IN_RETRY.set(outer);
        match outcome {
            Err(StoreError::Busy) => {
                let attempted = attempt_started.elapsed();
                waited = waited.saturating_add(attempted);
                #[cfg(any(test, feature = "test-hooks"))]
                {
                    let spent = waited;
                    waited = waited.saturating_add(BUSY_ATTEMPT_HOOK.with(|hook| {
                        hook.borrow_mut()
                            .as_mut()
                            .map_or(Duration::ZERO, |hook| hook(spent))
                    }));
                }
                let Some(remaining) = deadline.checked_sub(waited) else {
                    if shared {
                        OPERATION_WAITED.set(Some(waited));
                    }
                    return Err(StoreError::Busy);
                };
                let delay = jittered(backoff).min(remaining);
                waited = waited.saturating_add(delay);
                if shared {
                    OPERATION_WAITED.set(Some(waited));
                }
                retries.retries += 1;
                retries.wait_nanoseconds = retries.wait_nanoseconds.saturating_add(
                    u64::try_from(attempted.saturating_add(delay).as_nanos()).unwrap_or(u64::MAX),
                );
                std::thread::sleep(delay);
                backoff = backoff.saturating_mul(2).min(BUSY_BACKOFF_MAX);
            }
            result => {
                // An attempt that got the lock after waiting for it inside SQLite still spent
                // that time.
                if shared {
                    OPERATION_WAITED.set(Some(waited.saturating_add(ATTEMPT_WAITED.get())));
                }
                return result;
            }
        }
    }
}

/// SQLite's busy handler of every store connection: waits for the write lock the way SQLite's
/// own busy timeout does (`BUSY_TIMEOUT` in all, `BUSY_POLL_DELAYS_MS` between checks), and
/// records what it waited, which an attempt that then gets the lock would otherwise leave
/// uncounted. It runs on the thread that runs the statement.
fn wait_for_writer(checks: i32) -> bool {
    if NO_BUSY_WAIT.get() {
        return false;
    }
    let spent = if checks <= 0 {
        Duration::ZERO
    } else {
        WAIT_SPENT.get()
    };
    let Some(remaining) = busy_timeout()
        .checked_sub(spent)
        .filter(|remaining| !remaining.is_zero())
    else {
        return false;
    };
    #[cfg(any(test, feature = "test-hooks"))]
    BUSY_WAIT_HOOK.with(|hook| {
        if let Some(hook) = hook.borrow_mut().as_mut() {
            hook(usize::try_from(checks).unwrap_or_default());
        }
    });
    let index = usize::try_from(checks)
        .unwrap_or_default()
        .min(BUSY_POLL_DELAYS_MS.len() - 1);
    let delay = Duration::from_millis(BUSY_POLL_DELAYS_MS[index]).min(remaining);
    let started = Instant::now();
    std::thread::sleep(delay);
    WAIT_SPENT.set(spent.saturating_add(delay));
    ATTEMPT_WAITED.set(ATTEMPT_WAITED.get().saturating_add(started.elapsed()));
    true
}

fn busy_timeout() -> Duration {
    #[cfg(any(test, feature = "test-hooks"))]
    if let Some(timeout) = BUSY_TIMEOUT_OVERRIDE.get() {
        return timeout;
    }
    BUSY_TIMEOUT
}

/// How long the writes under this thread's `OperationDeadline` have waited so far.
#[cfg(any(test, feature = "test-hooks"))]
pub fn operation_waited() -> Option<Duration> {
    OPERATION_WAITED.get()
}

/// `backoff` jittered to between half and all of it, so writers that found the same writer
/// holding the store do not retry in step.
pub(super) fn jittered(backoff: Duration) -> Duration {
    let half = backoff / 2;
    let span = u64::try_from((backoff - half).as_nanos())
        .unwrap_or(u64::MAX)
        .max(1);
    // A fresh `RandomState` is randomly keyed per thread and differs per call.
    half + Duration::from_nanos(RandomState::new().hash_one(Instant::now()) % span)
}

type SharedConnection = Arc<ParkingMutex<Option<Connection>>>;

/// A file's device and inode: which file a path names.
pub(super) type FileKey = (u64, u64);

/// The file at `path` now (`None` where unknown: no such file, or a system without inodes).
pub(super) fn file_key(path: &Path) -> Option<FileKey> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        std::fs::metadata(path).ok().map(|m| (m.dev(), m.ino()))
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        None
    }
}

/// A thread's connection to a store: the store's identity (`store_identity`), the file it opened, and the connection.
type HeldConnection = (i64, Option<FileKey>, SharedConnection);

thread_local! {
    /// By shared object (its `Connections`' number) and database path: the store's identity (`store_identity`), the
    /// file the connection opened (the path named it before and after the open), and the connection to it.
    static THREAD_CONNECTIONS: RefCell<HashMap<(u64, PathBuf), HeldConnection>> =
        RefCell::new(HashMap::new());
}

/// The identity of the store at `path`, when this thread holds an open connection to it and the path still names the
/// file that connection opened: an open file's inode is not reused, so the path's file is the store the connection
/// read, its identity read and its schema checked as it opened (`ContentStore::open_with`). `None` otherwise: no
/// connection here, it is in use or closed, or the file at the path is another (a store created again there).
pub(super) fn held_here(path: &Path) -> Option<i64> {
    let now = file_key(path)?;
    let number = connections().number;
    THREAD_CONNECTIONS.with(|connections| {
        let connections = connections.borrow();
        let (identity, file, connection) = connections.get(&(number, path.to_path_buf()))?;
        (*file == Some(now) && connection.try_lock().is_some_and(|c| c.is_some()))
            .then_some(*identity)
    })
}

/// Every thread's store connections by database, so an idle store closes them from whichever
/// thread releases it (Rayon workers and libuv threads both read the store).
type ConnectionRegistry = Vec<(PathBuf, std::sync::Weak<ParkingMutex<Option<Connection>>>)>;

/// The shared object's store connections (decision 0442): every thread's, by database, and the store handles open,
/// by database path (`ThreadConnection`). Another object's handles on the same store have connections of their own,
/// as another process's would.
pub(super) struct Connections {
    all: ParkingMutex<ConnectionRegistry>,
    handles: ParkingMutex<HashMap<PathBuf, usize>>,
    /// Its number, unique in the process: a thread's connections are kept by it.
    number: u64,
}

impl Default for Connections {
    fn default() -> Self {
        /// The registries' numbers, unique in the process.
        static MADE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        Connections {
            all: Default::default(),
            handles: Default::default(),
            number: MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        }
    }
}

fn connections() -> Arc<Connections> {
    rerail_prof::code_rule_dsl::logic::profile::shared::<Connections>()
}

/// A store handle's connections: one per thread, shared by the handles on the store. The last handle on a store
/// closes every thread's idle connection to it (`close`), so nothing in the process holds the file open once the
/// store is closed (a run's store is deleted and created again at its path).
pub(super) struct ThreadConnection {
    database_path: PathBuf,
    pinned: Option<SharedConnection>,
    /// The registry of the shared object it was opened in: its connections are that object's.
    connections: Arc<Connections>,
    /// The store's identity when opened: a thread's connection to a store since created again at the path is not
    /// this store's.
    identity: i64,
    /// How the store's writes reach the disk (decision 0481): each connection's `synchronous`.
    flush: Flush,
}

/// A locked thread connection, reopened if an idle release closed it.
pub(super) struct ConnectionGuard(ArcMutexGuard<RawMutex, Option<Connection>>);

impl std::ops::Deref for ConnectionGuard {
    type Target = Connection;
    fn deref(&self) -> &Connection {
        self.0.as_ref().expect("connection opened under the lock")
    }
}

impl std::ops::DerefMut for ConnectionGuard {
    fn deref_mut(&mut self) -> &mut Connection {
        self.0.as_mut().expect("connection opened under the lock")
    }
}

impl ThreadConnection {
    pub(super) fn new(database_path: PathBuf, identity: i64, flush: Flush) -> Self {
        let connections = connections();
        *connections
            .handles
            .lock()
            .entry(database_path.clone())
            .or_default() += 1;
        Self {
            database_path,
            connections,
            identity,
            pinned: None,
            flush,
        }
    }

    /// Keep the verified file open for all phases of collection, including after a path replacement.
    pub(super) fn pinned(
        database_path: PathBuf,
        connection: Connection,
        identity: i64,
        flush: Flush,
    ) -> Self {
        let mut counted = Self::new(database_path, identity, flush);
        counted.pinned = Some(Arc::new(ParkingMutex::new(Some(connection))));
        counted
    }

    pub(super) fn memory(connection: Connection, identity: i64, flush: Flush) -> Self {
        Self {
            database_path: PathBuf::new(),
            connections: connections(),
            identity,
            pinned: Some(Arc::new(ParkingMutex::new(Some(connection)))),
            flush,
        }
    }

    /// How the store's writes reach the disk.
    pub(super) fn flush(&self) -> Flush {
        self.flush
    }

    /// The store's identity when this handle opened it (a sibling handle shares it).
    pub(super) fn identity(&self) -> i64 {
        self.identity
    }

    /// The handle closes (`ContentStore::drop`). Returns whether it was the store's last: then every thread's idle
    /// connection to it is closed.
    pub(super) fn close(&self) -> bool {
        if self.database_path.as_os_str().is_empty() {
            return true;
        }
        let last = {
            let mut handles = self.connections.handles.lock();
            let open = handles
                .get_mut(&self.database_path)
                .expect("a handle counted when made");
            *open -= 1;
            let last = *open == 0;
            if last {
                handles.remove(&self.database_path);
            }
            last
        };
        if last {
            self.release_all();
        }
        last
    }

    /// This thread's connection to the store becomes `connection`, one configured as a runtime connection is
    /// (`configure_connection`) and found to be this store's (its identity read on it), unless the thread holds one
    /// already: the open that checked the schema hands its connection over (`ContentStore::open_with`), not dropped
    /// for this thread's first read to open and configure another, its schema parsed again.
    /// `file` is the file it opened (`file_key`, the same before and after the open), if known.
    pub(super) fn seed(&self, connection: Connection, file: Option<FileKey>) {
        if self.pinned.is_some() {
            return;
        }
        let mut guard = self.slot().lock_arc();
        if guard.is_none() {
            *guard = Some(connection);
            self.opened(file);
        }
    }

    /// Records the file this thread's connection to the store opened.
    fn opened(&self, file: Option<FileKey>) {
        THREAD_CONNECTIONS.with(|connections| {
            if let Some(entry) = connections
                .borrow_mut()
                .get_mut(&(self.connections.number, self.database_path.clone()))
            {
                entry.1 = file;
            }
        });
    }

    /// This thread's slot for its connection to the store: made, and counted in the registry, at the first use.
    fn slot(&self) -> SharedConnection {
        THREAD_CONNECTIONS.with(|connections| {
            let mut connections = connections.borrow_mut();
            let key = (self.connections.number, self.database_path.clone());
            match connections.get(&key) {
                Some((identity, _, connection)) if *identity == self.identity => {
                    Arc::clone(connection)
                }
                _ => {
                    let connection = SharedConnection::default();
                    self.connections
                        .all
                        .lock()
                        .push((self.database_path.clone(), Arc::downgrade(&connection)));
                    connections.insert(key, (self.identity, None, Arc::clone(&connection)));
                    connection
                }
            }
        })
    }

    pub(super) fn lock(&self) -> Result<ConnectionGuard, String> {
        if let Some(connection) = &self.pinned {
            return Ok(ConnectionGuard(connection.lock_arc()));
        }
        let mut guard = self.slot().lock_arc();
        if guard.is_none() {
            let before = file_key(&self.database_path);
            // Its configuring reads (`page_count`, `journal_mode`) wait for another process's writer as a write
            // does: busy past one wait, they are tried again, not failed (every caller expects its connection).
            let opened = retry_busy(&mut BusyRetries::default(), || {
                open_runtime_connection(&self.database_path, self.flush)
            })
            .map_err(|error| error.to_string())?;
            // The file at the path is this handle's store only while its identity is: a store deleted and created
            // again there is another, which this handle's writes (its atoms) must not reach.
            let identity: i64 = opened
                .query_row(
                    "SELECT id FROM store_identity WHERE singleton = 1",
                    [],
                    |row| row.get(0),
                )
                .map_err(|error| error.to_string())?;
            if identity != self.identity {
                return Err(format!(
                    "the store at {} was created again: this handle's store is gone",
                    self.database_path.display()
                ));
            }
            *guard = Some(opened);
            let after = file_key(&self.database_path);
            self.opened(before.filter(|b| Some(*b) == after));
        }
        Ok(ConnectionGuard(guard))
    }

    /// Closes every thread's idle connection to this database; one in use stays open.
    pub(super) fn release_all(&self) {
        if !self.database_path.as_os_str().is_empty() {
            release_in(&self.connections, &self.database_path);
        }
    }
}

/// Closes every thread's idle connection to the database at `database_path`, whatever store was opened there; one
/// in use stays open.
pub(super) fn release_all_at(database_path: &Path) {
    release_in(&connections(), database_path);
}

/// Closes every thread's idle connection registered in the active shared state (used before clearing a closed
/// workspace's shared object so `THREAD_CONNECTIONS` drops every idle SQLite handle immediately).
pub(super) fn release_all_in_shared() {
    let Some(held) = rerail_prof::code_rule_dsl::logic::profile::shared_object()
        .and_then(|shared| shared.get_if_any::<Connections>())
    else {
        return;
    };
    held.all.lock().retain(|(_, connection)| {
        let Some(connection) = connection.upgrade() else {
            return false;
        };
        if let Some(mut connection) = connection.try_lock()
            && connection.as_ref().is_none_or(Connection::is_autocommit)
        {
            connection.take();
        }
        true
    });
}

/// Closes every thread's idle connection to any store under `directory` so Windows can rename or delete `directory`.
pub(super) fn release_under(directory: &Path) {
    let canonical = dunce::canonicalize(directory).ok();
    let under = |path: &Path| {
        path.starts_with(directory)
            || canonical.as_ref().is_some_and(|c| {
                path.starts_with(c) || dunce::canonicalize(path).is_ok_and(|g| g.starts_with(c))
            })
    };
    connections().all.lock().retain(|(path, connection)| {
        let Some(connection) = connection.upgrade() else {
            return false;
        };
        if under(path)
            && let Some(mut connection) = connection.try_lock()
            && connection.as_ref().is_none_or(Connection::is_autocommit)
        {
            connection.take();
        }
        true
    });
}

fn release_in(connections: &Connections, database_path: &Path) {
    let canonical = dunce::canonicalize(database_path).ok();
    let matches = |path: &Path| {
        path == database_path
            || canonical
                .as_ref()
                .is_some_and(|c| path == c || dunce::canonicalize(path).is_ok_and(|g| g == *c))
    };
    connections.all.lock().retain(|(path, connection)| {
        let Some(connection) = connection.upgrade() else {
            return false;
        };
        // One inside a transaction stays: the writer's batch holds its transaction open between jobs.
        if matches(path)
            && let Some(mut connection) = connection.try_lock()
            && connection.as_ref().is_none_or(Connection::is_autocommit)
        {
            connection.take();
        }
        true
    });
}

/// What in this process still holds the store at `database_path`: its open handles, and the thread connections to it
/// that are open (a test checks a closed store's are none).
#[cfg(any(test, feature = "test-hooks"))]
pub(super) fn holding(database_path: &Path) -> (usize, usize) {
    let connections = connections();
    let handles = connections
        .handles
        .lock()
        .get(database_path)
        .copied()
        .unwrap_or(0);
    let open = connections
        .all
        .lock()
        .iter()
        .filter(|(path, _)| path == database_path)
        .filter_map(|(_, connection)| connection.upgrade())
        .filter(|connection| connection.try_lock().is_none_or(|c| c.is_some()))
        .count();
    (handles, open)
}

/// A connection's page cache at rest, in KiB.
pub(super) const CACHE_KIB: i64 = 1_024;

/// When profiling, each statement of a store connection is reported to the profile, which counts the ones a wave's
/// thread runs while waves are under way as hazards (decision 0104: no wave waits for SQL).
fn trace_for_hazards(connection: &Connection) {
    use rusqlite::ffi;
    unsafe extern "C" fn trace(
        event: u32,
        _: *mut std::ffi::c_void,
        p: *mut std::ffi::c_void,
        x: *mut std::ffi::c_void,
    ) -> std::ffi::c_int {
        if event == ffi::SQLITE_TRACE_STMT {
            // SAFETY: for SQLITE_TRACE_STMT, P is the statement.
            let text = unsafe {
                std::ffi::CStr::from_ptr(ffi::sqlite3_sql(p.cast::<ffi::sqlite3_stmt>()))
            }
            .to_string_lossy();
            super::hazards::statement("store", &text);
        }
        if event == ffi::SQLITE_TRACE_PROFILE {
            // SAFETY: for SQLITE_TRACE_PROFILE, P is the statement and X its time in nanoseconds.
            let (text, ns) = unsafe {
                (
                    std::ffi::CStr::from_ptr(ffi::sqlite3_sql(p.cast::<ffi::sqlite3_stmt>()))
                        .to_string_lossy(),
                    *x.cast::<i64>() as u64,
                )
            };
            // Its words, one space apart, in the thread's buffer: a list and a string a statement were 1.5 M + 0.59 M
            // on cold PostHog's profiled run.
            thread_local!(static WORDS: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) });
            WORDS.with_borrow_mut(|words| {
                words.clear();
                for w in text.split_whitespace() {
                    if !words.is_empty() {
                        words.push(' ');
                    }
                    words.push_str(w);
                }
                super::hazards::sql_in_wave("store", words, ns);
            });
        }
        0
    }
    if super::hazards::on() {
        // SAFETY: the callback keeps no state; the connection is live.
        unsafe {
            ffi::sqlite3_trace_v2(
                connection.handle(),
                ffi::SQLITE_TRACE_PROFILE | ffi::SQLITE_TRACE_STMT,
                Some(trace),
                std::ptr::null_mut(),
            )
        };
    }
}

/// SQL functions every connection gets, beside the store's own: the engine's, set as it loads.
static CONNECTION_FUNCTIONS: std::sync::OnceLock<fn(&Connection) -> rusqlite::Result<()>> =
    std::sync::OnceLock::new();

/// Sets the SQL functions every connection the store opens gets, beside its own; the first setting stays. The
/// engine sets them as it loads, before it opens a store.
pub fn set_connection_functions(install: fn(&Connection) -> rusqlite::Result<()>) {
    let _ = CONNECTION_FUNCTIONS.set(install);
}

/// The store's flush mode (decision 0481): how a write reaches the disk, for SQLite (`synchronous`) and for the
/// blocks the store's rows name, which follow it. `RERAIL_FLUSH` (`synced`, `os`, `none`) names it; by default
/// `os`, and `none` in the store's own tests (the engine's test binary sets `none` too, `test_flush`).
pub fn store_flush() -> StoreResult<Flush> {
    Flush::from_env_or(if cfg!(test) { Flush::None } else { Flush::Os })
        .map_err(StoreError::Invalid)
}

/// SQLite's `synchronous` for `flush`: `FULL` waits for the disk at each commit, as `Synced` blocks do; `NORMAL` (in
/// WAL) syncs only at checkpoints; `OFF` never.
fn synchronous(flush: Flush) -> &'static str {
    match flush {
        Flush::Synced => "FULL",
        Flush::Os => "NORMAL",
        Flush::None => "OFF",
    }
}

// `flush_of` is the store base's (`base.rs`), re-exported here.
pub use super::base::flush_of;

pub(super) fn configure_connection(connection: &mut Connection, flush: Flush) -> StoreResult<()> {
    trace_for_hazards(connection);
    connection.set_prepared_statement_cache_capacity(256);
    // A statement is planned once, whatever is bound to it: without this, SQLite 3.54 re-plans a cached statement at
    // each new value of a parameter it reads as a possible integer constant, so every source lookup by its hash
    // (`h.lane0 = ?2`, …) was prepared again at each call, some 800 times in an unchanged run.
    connection.set_db_config(
        rusqlite::config::DbConfig::SQLITE_DBCONFIG_ENABLE_QPSG,
        true,
    )?;
    connection.busy_handler(Some(wait_for_writer))?;
    // `auto_vacuum` takes only on an empty file, before `journal_mode = WAL` writes its header: set later, inside the
    // creating transaction, it was ignored, so no store returned freed pages (decision 0053 §4).
    let pages: i64 = connection.query_row("PRAGMA page_count", [], |row| row.get(0))?;
    if pages == 0 {
        connection.pragma_update(None, "auto_vacuum", "INCREMENTAL")?;
    }
    connection.pragma_update(None, "foreign_keys", "ON")?;
    // Readers never block the writer, nor it them: every worker thread reads while one apply
    // publishes.
    let _: String = connection.query_row("PRAGMA journal_mode=WAL", [], |row| row.get(0))?;
    connection.pragma_update(None, "synchronous", synchronous(flush))?;
    // A store may be opened by each of Rerail's worker threads. Keep their aggregate page-cache
    // residency bounded; active reads still use the decompressed cache above.
    connection.pragma_update(None, "cache_size", -CACHE_KIB)?;
    // Reads through a map of the file (the OS's page cache, shared by every connection and not the process's own
    // memory), not `pread` into the 1 MB cache: with the map off, a one-file edit spent 0.5 s in `pread`, the writer's
    // index descents reading the same pages again. `RERAIL_STORE_MMAP_MB` sets the map's bound (0: off).
    let mmap = rerail_prof::code_rule_dsl::logic::profile::setting(|| {
        mmap_bytes(std::env::var("RERAIL_STORE_MMAP_MB").ok().as_deref())
    });
    connection.pragma_update(None, "mmap_size", mmap)?;
    connection.pragma_update(None, "journal_size_limit", 16_777_216_i64)?;
    // Temporary B-trees (a statement's materialized CTEs and sorts, the prefilter's stages) stay
    // in memory, not in temp files read back through the 1 MB cache (decision 0024 §6).
    connection.pragma_update(None, "temp_store", "MEMORY")?;
    rusqlite::vtab::array::load_module(connection)?;
    super::postings::install(connection)?;
    super::vocabulary::install(connection)?;
    // The engine's SQL functions (its text tests, the prefilter's tapes), handed over as it loads.
    if let Some(install) = CONNECTION_FUNCTIONS.get() {
        install(connection)?;
    }
    // `atoms` over this process's arena, and the commit hook that keeps pending atoms out of
    // committed rows (decision 0049).
    super::install_atoms(connection)?;
    Ok(())
}

/// The store map's bound in MB when `RERAIL_STORE_MMAP_MB` does not set it: 4 GB, and none on Windows, which keeps
/// the map off as every platform had it before.
const DEFAULT_MMAP_MB: i64 = if cfg!(windows) { 0 } else { 4096 };

/// The store map's bound in bytes for a `RERAIL_STORE_MMAP_MB` setting: the MB it names, or `DEFAULT_MMAP_MB`.
fn mmap_bytes(setting: Option<&str>) -> i64 {
    setting
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(DEFAULT_MMAP_MB)
        << 20
}

/// SQLite's memory from jemalloc, the process's allocator, once and before SQLite initializes (it
/// refuses afterwards, and then keeps the system allocator). Freed SQLite pages are then returned
/// with the heap's (`purge_allocator_pages`) instead of staying fragmented in the system's zones:
/// a slice's prefilter and ingest held ~140 MB there for ~30 MB live (O30).
#[cfg(not(any(windows, target_family = "wasm")))]
pub fn sqlite_on_jemalloc() {
    use std::ffi::{c_int, c_void};
    static ONCE: std::sync::Once = std::sync::Once::new();
    // The heap sampler sees SQLite's allocations too (`rerail_prof::heap`).
    unsafe extern "C" fn allocate(bytes: c_int) -> *mut c_void {
        let p = unsafe { tikv_jemalloc_sys::malloc(bytes.max(1) as usize) };
        if rerail_prof::heap::on() {
            rerail_prof::heap::alloc_by(
                p as usize,
                bytes.max(1) as usize,
                rerail_prof::heap::SQLITE,
            );
        }
        p
    }
    unsafe extern "C" fn release(pointer: *mut c_void) {
        if rerail_prof::heap::on() {
            rerail_prof::heap::free(pointer as usize);
        }
        unsafe { tikv_jemalloc_sys::free(pointer) }
    }
    unsafe extern "C" fn resize(pointer: *mut c_void, bytes: c_int) -> *mut c_void {
        if rerail_prof::heap::on() {
            rerail_prof::heap::free(pointer as usize);
        }
        let p = unsafe { tikv_jemalloc_sys::realloc(pointer, bytes.max(1) as usize) };
        if rerail_prof::heap::on() {
            rerail_prof::heap::alloc_by(
                p as usize,
                bytes.max(1) as usize,
                rerail_prof::heap::SQLITE,
            );
        }
        p
    }
    unsafe extern "C" fn size(pointer: *mut c_void) -> c_int {
        unsafe { tikv_jemalloc_sys::malloc_usable_size(pointer) as c_int }
    }
    unsafe extern "C" fn round(bytes: c_int) -> c_int {
        unsafe { tikv_jemalloc_sys::nallocx(bytes.max(1) as usize, 0) as c_int }
    }
    unsafe extern "C" fn init(_: *mut c_void) -> c_int {
        rusqlite::ffi::SQLITE_OK
    }
    unsafe extern "C" fn shutdown(_: *mut c_void) {}
    ONCE.call_once(|| {
        let methods = rusqlite::ffi::sqlite3_mem_methods {
            xMalloc: Some(allocate),
            xFree: Some(release),
            xRealloc: Some(resize),
            xSize: Some(size),
            xRoundup: Some(round),
            xInit: Some(init),
            xShutdown: Some(shutdown),
            pAppData: std::ptr::null_mut(),
        };
        // SQLite copies the methods.
        let code = unsafe {
            rusqlite::ffi::sqlite3_config(rusqlite::ffi::SQLITE_CONFIG_MALLOC, &raw const methods)
        };
        if std::env::var_os("RERAIL_PROF").is_some() {
            eprintln!(
                "SQLite allocator: {}",
                if code == rusqlite::ffi::SQLITE_OK {
                    "jemalloc"
                } else {
                    "the system's (already initialized)"
                }
            );
        }
    });
}

fn open_runtime_connection(path: &Path, flush: Flush) -> StoreResult<Connection> {
    #[cfg(not(any(windows, target_family = "wasm")))]
    sqlite_on_jemalloc();
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE
        | OpenFlags::SQLITE_OPEN_CREATE
        | OpenFlags::SQLITE_OPEN_FULL_MUTEX;
    let mut connection = Connection::open_with_flags(path, flags)?;
    configure_connection(&mut connection, flush)?;
    rerail_prof::count("store.connections_opened", 1);
    Ok(connection)
}

/// Makes this thread's SQLite waits for another writer give up at once while it lives.
struct NoBusyWait;

impl NoBusyWait {
    fn enter() -> Self {
        NO_BUSY_WAIT.set(true);
        Self
    }
}

impl Drop for NoBusyWait {
    fn drop(&mut self) {
        NO_BUSY_WAIT.set(false);
    }
}

impl ContentStore {
    /// A new connection to this store's file, configured as the store's own: for an owner that
    /// keeps its own temp schema and modules (the waves' SQL owner).
    pub fn open_connection(&self) -> StoreResult<Connection> {
        open_runtime_connection(&self.database_path, self.connection.flush())
    }

    /// The store's file.
    pub fn database_path(&self) -> &Path {
        &self.database_path
    }

    /// Runs `operation` in one immediate (write-locking) transaction, retried under `retry_busy`.
    pub(super) fn immediate_transaction<T>(
        &self,
        mut operation: impl FnMut(&Connection) -> StoreResult<T>,
    ) -> StoreResult<T> {
        retry_busy(&mut BusyRetries::default(), || {
            self.immediate_transaction_once(&mut operation)
        })
    }

    /// Runs `operation` in one immediate transaction, attempted once: `Busy` once another writer
    /// held the store for one SQLite busy timeout. For background writes that run again later.
    pub(super) fn immediate_transaction_once<T>(
        &self,
        operation: impl FnOnce(&Connection) -> StoreResult<T>,
    ) -> StoreResult<T> {
        self.immediate_transaction_stopping(None, operation)
    }

    /// `immediate_transaction`, interrupted once `stop` says so (upkeep yielding to a run, decision 0190 §8): a
    /// progress handler's `SQLITE_INTERRUPT`, the transaction rolled back. The handler is the connection's for
    /// this transaction only.
    pub(super) fn immediate_transaction_until<T>(
        &self,
        stop: std::sync::Arc<dyn Fn() -> bool + Send + Sync>,
        mut operation: impl FnMut(&Connection) -> StoreResult<T>,
    ) -> StoreResult<T> {
        retry_busy(&mut BusyRetries::default(), || {
            self.immediate_transaction_stopping(Some(&stop), &mut operation)
        })
    }

    fn immediate_transaction_stopping<T>(
        &self,
        stop: Option<&std::sync::Arc<dyn Fn() -> bool + Send + Sync>>,
        operation: impl FnOnce(&Connection) -> StoreResult<T>,
    ) -> StoreResult<T> {
        let mut connection = self
            .connection
            .lock()
            .expect("content store connection unavailable");
        if let Some(stop) = stop {
            let stop = std::sync::Arc::clone(stop);
            // Not stoppable, the transaction would hold the writers for its length: an error, not a quiet wait.
            connection.progress_handler(1000, Some(move || stop()))?;
        }
        // One attempt: its caller retries, or runs it again later (`begin` leaves the retry to it).
        let outer = IN_RETRY.replace(true);
        let transaction = super::connection::begin(&mut connection, TransactionBehavior::Immediate);
        IN_RETRY.set(outer);
        let value = transaction.and_then(|transaction| {
            let value = operation(&transaction)?;
            self.commit(transaction)?;
            Ok(value)
        });
        // Left installed, the handler would stop the connection's next statements: its error is the result's.
        let cleared = if stop.is_some() {
            connection.progress_handler(0, None::<fn() -> bool>)
        } else {
            Ok(())
        };
        let value = value?;
        cleared?;
        Ok(value)
    }

    /// Runs `operation` in one immediate transaction without waiting: `Busy` if another writer
    /// holds the store now. For the write a caller that must never block (closing a workspace on
    /// the host's thread) tries once.
    pub(super) fn immediate_transaction_no_wait<T>(
        &self,
        operation: impl FnOnce(&Connection) -> StoreResult<T>,
    ) -> StoreResult<T> {
        // Opening the thread's connection (if an idle release closed it) is not a wait for
        // another writer, and must not fail as one.
        let mut connection = self.connection.lock().map_err(StoreError::Invalid)?;
        let _no_wait = NoBusyWait::enter();
        let transaction =
            super::connection::begin(&mut connection, TransactionBehavior::Immediate)?;
        let value = operation(&transaction)?;
        self.commit(transaction)?;
        Ok(value)
    }
}

/// The kept-facts spaces a thread's open write scopes have written: each by its store's path and its key.
type WrittenSpaces = std::collections::HashSet<(std::path::PathBuf, [u8; 32])>;

/// Runs `f` once what this thread wrote is committed: in the writer's batch, after the batch's commit (dropped where
/// the batch rolls back), since a job's own transaction there is a savepoint, committed with the batch or not at all;
/// otherwise now. A kept write's replaced files (`remove_replaced`) are removed so: removed as its savepoint was
/// released, a reader of the store's last commit, which still named them, found them gone ("corrupt content store:
/// a space's kept facts: … No such file or directory", one run in twelve of four data-layer runs at once).
pub(super) fn after_commit(f: Box<dyn FnOnce()>) {
    if BATCH.with(std::cell::Cell::get) {
        AFTER_COMMIT.with(|a| a.borrow_mut().push(f));
    } else {
        f();
    }
}

thread_local! {
    /// What runs once the writer's batch commits (`after_commit`).
    static AFTER_COMMIT: std::cell::RefCell<Vec<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(Vec::new()) };
    /// Whether this thread runs the store writer's batch (`ContentStore::in_one_transaction`).
    static BATCH: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The write scopes open on this thread (a transaction of `begin`'s, the writer's batch), and the kept-facts spaces
    /// their transaction has written, by store (`first_write_of_space`).
    static WRITTEN_SPACES: std::cell::RefCell<(u32, WrittenSpaces)> =
        std::cell::RefCell::new((0, std::collections::HashSet::new()));
}

/// Whether this is the first write of `space` (of the store at `store`) in the transaction open on this thread: its
/// chain's rows as the transaction reads them are then the store's last commit's (a write holds the write lock from its
/// `BEGIN`), and a later write reads the rows the first one left, uncommitted. A sweep by those removed files the
/// committed chain still named, which every other connection read ("corrupt content store", the writer's batch
/// merging a space's newest files in one job and writing the space again in another). Outside a scope of `begin`'s or
/// the batch's, each write is its own transaction: always the first.
pub(super) fn first_write_of_space(store: &std::path::Path, space: &[u8; 32]) -> bool {
    WRITTEN_SPACES.with(|w| {
        let (open, written) = &mut *w.borrow_mut();
        *open == 0 || written.insert((store.to_owned(), *space))
    })
}

/// A write scope opened on this thread (`first_write_of_space`), closed when dropped: its spaces are forgotten once
/// none is open.
struct WriteScope;

impl WriteScope {
    fn open() -> WriteScope {
        WRITTEN_SPACES.with(|w| w.borrow_mut().0 += 1);
        WriteScope
    }
}

impl Drop for WriteScope {
    fn drop(&mut self) {
        WRITTEN_SPACES.with(|w| {
            let (open, written) = &mut *w.borrow_mut();
            *open -= 1;
            if *open == 0 {
                written.clear();
            }
        });
    }
}

/// A store write's transaction: its own, or a savepoint inside the writer's batch, which commits every job it
/// drained at once.
pub(super) enum Tx<'c> {
    Top(Begun<'c>),
    Inner(rusqlite::Savepoint<'c>),
}

/// A transaction of its own on a connection (`begin`): committed by `commit`, rolled back when dropped otherwise.
pub(super) struct Begun<'c> {
    connection: &'c mut Connection,
    open: bool,
    _scope: WriteScope,
}

impl std::ops::Deref for Begun<'_> {
    type Target = Connection;
    fn deref(&self) -> &Connection {
        self.connection
    }
}

impl Begun<'_> {
    pub(super) fn commit(mut self) -> rusqlite::Result<()> {
        self.connection.execute_batch("COMMIT")?;
        self.open = false;
        Ok(())
    }
}

impl Drop for Begun<'_> {
    fn drop(&mut self) {
        if self.open && !self.connection.is_autocommit() {
            let _ = self.connection.execute_batch("ROLLBACK");
        }
    }
}

impl std::ops::Deref for Tx<'_> {
    type Target = Connection;
    fn deref(&self) -> &Connection {
        match self {
            Tx::Top(t) => t,
            Tx::Inner(s) => s,
        }
    }
}

impl Tx<'_> {
    /// Commits it, or releases the savepoint into the batch.
    pub(super) fn commit(self) -> rusqlite::Result<()> {
        match self {
            Tx::Top(t) => t.commit(),
            Tx::Inner(s) => s.commit(),
        }
    }
}

/// `connection`'s transaction for one store write: a savepoint when the writer's batch holds it open on this
/// thread, else a transaction of its own with `behavior`.
///
/// A write's `BEGIN` waits for another writer as every store write does (`retry_busy`): nothing has run yet, so it
/// is tried again until the write's deadline. Callers that began one here and failed it after one busy timeout
/// (a collection pass, a pin, a snapshot file) failed under load, while every other write waited.
pub(super) fn begin(
    connection: &mut Connection,
    behavior: TransactionBehavior,
) -> StoreResult<Tx<'_>> {
    if BATCH.with(std::cell::Cell::get) && !connection.is_autocommit() {
        return Ok(connection.savepoint().map(Tx::Inner)?);
    }
    if !matches!(behavior, TransactionBehavior::Deferred) {
        let sql = if matches!(behavior, TransactionBehavior::Exclusive) {
            "BEGIN EXCLUSIVE"
        } else {
            "BEGIN IMMEDIATE"
        };
        if NO_BUSY_WAIT.get() || IN_RETRY.get() {
            // A write that must not wait (`NoBusyWait`) tries once; one inside a retry leaves it to that retry.
            connection.execute_batch(sql)?;
        } else {
            retry_busy(&mut BusyRetries::default(), || {
                Ok(connection.execute_batch(sql)?)
            })?;
        }
    } else {
        connection.execute_batch("BEGIN DEFERRED")?;
    }
    Ok(Tx::Top(Begun {
        connection,
        open: true,
        _scope: WriteScope::open(),
    }))
}

impl ContentStore {
    /// Runs `body` (the writer's batch of jobs) inside one immediate transaction of this thread's connection,
    /// committed once with the atoms the jobs added: each job's store writes are savepoints in it (`begin`), so a
    /// job that fails rolls back alone. Waits for another writer as one write does.
    pub(super) fn in_one_transaction<T>(&self, body: impl FnOnce() -> T) -> StoreResult<T> {
        retry_busy(&mut BusyRetries::default(), || {
            let connection = self.connection.lock().map_err(StoreError::Invalid)?;
            connection.execute_batch("BEGIN IMMEDIATE")?;
            // Before the jobs make their rows: a fork found now maps the pending atoms first (decision 0170).
            if let Err(e) = self.atoms.begin_write(&connection) {
                let _ = connection.execute_batch("ROLLBACK");
                return Err(e);
            }
            Ok(())
        })?;
        struct Batch;
        impl Drop for Batch {
            fn drop(&mut self) {
                BATCH.with(|b| b.set(false));
            }
        }
        // Forked before the jobs make their rows, or not at all: a fork first met by a job (one that writes atoms in
        // its own savepoint) comes after rows the jobs before it made with this process's ids (decision 0170).
        let forked_before = self.atoms.forked();
        // Whatever a batch before this one left (none: each takes its own) is not this batch's.
        drop(AFTER_COMMIT.with(|a| std::mem::take(&mut *a.borrow_mut())));
        BATCH.with(|b| b.set(true));
        // Before the batch's `BATCH` guard, so dropped after it: no job writes outside the scope.
        let _scope = WriteScope::open();
        let batch = Batch;
        let value = std::panic::catch_unwind(std::panic::AssertUnwindSafe(body));
        drop(batch);
        // Run once committed, dropped otherwise.
        let after = AFTER_COMMIT.with(|a| std::mem::take(&mut *a.borrow_mut()));
        let connection = self.connection.lock().map_err(StoreError::Invalid)?;
        let value = match value {
            Ok(value) => value,
            Err(panic) => {
                let _ = connection.execute_batch("ROLLBACK");
                std::panic::resume_unwind(panic);
            }
        };
        if !forked_before && self.atoms.forked() {
            let _ = connection.execute_batch("ROLLBACK");
            return Err(StoreError::Invalid(super::atoms::DIVERGED_TEXT.to_owned()));
        }
        // The batch's jobs declared their rows' symbols mapped, or ran not at all, after a fork (`write_back::Syms`).
        let atoms = super::hazards::span("the batch's new atoms");
        let committed =
            super::atoms::mapped(|| self.atoms.write_pending(&connection)).and_then(|upto| {
                drop(atoms);
                let _commit = super::hazards::span("the batch's commit");
                connection.execute_batch("COMMIT")?;
                Ok(upto)
            });
        match committed {
            Ok(upto) => {
                let _held = super::hazards::span("the batch's atoms, held as stored");
                self.atoms.committed(upto);
                drop(connection);
                after.into_iter().for_each(|f| f());
                Ok(value)
            }
            Err(error) => {
                if !connection.is_autocommit() {
                    let _ = connection.execute_batch("ROLLBACK");
                }
                Err(error)
            }
        }
    }
}

#[cfg(test)]
mod mmap_tests {
    use super::mmap_bytes;

    #[cfg(not(windows))]
    #[test]
    fn the_store_is_mapped_up_to_4_gb_by_default() {
        assert_eq!(mmap_bytes(None), 4096 << 20);
    }

    #[cfg(windows)]
    #[test]
    fn the_store_is_not_mapped_by_default_on_windows() {
        assert_eq!(mmap_bytes(None), 0);
    }

    #[test]
    fn rerail_store_mmap_mb_sets_the_bound_on_every_platform() {
        assert_eq!(mmap_bytes(Some("64")), 64 << 20);
        assert_eq!(mmap_bytes(Some("0")), 0);
    }
}
