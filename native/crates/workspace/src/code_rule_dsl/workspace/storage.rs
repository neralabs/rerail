//! The shared content store: the process-wide store registry, background maintenance (search-index
//! backlog) and a workspace's storage context.

use super::persisted::{grammar_set, grammar_version, tape_dialect};
use crate::code_rule_dsl::json::invalid;
use crate::code_rule_dsl::lines::{LineTable, Terminators};
use crate::code_rule_dsl::tape;
use crate::content_store::secret_names::SecretNames;
use crate::content_store::{
    CapacityState, ContentStore, OperationDeadline, SnapshotId, StoreError, StoreResult,
    WorkspaceId, WorkspaceRegistration,
};
use crate::git_workspace;
use napi::Result;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Arc as StdArc, Mutex};
use std::time::{Duration, Instant};

pub struct StoreRegistryEntry {
    store: std::sync::Weak<ContentStore>,
    maintenance: std::sync::Weak<StorageMaintenance>,
}

/// The shared object's content stores, by path (decision 0442): another object's workspaces on a store open their
/// own, as another process's would.
#[derive(Default)]
pub struct ContentStores(pub Mutex<HashMap<std::path::PathBuf, StoreRegistryEntry>>);

pub fn shared_content_store(
    path: std::path::PathBuf,
) -> StoreResult<(StdArc<ContentStore>, StdArc<StorageMaintenance>)> {
    let held = crate::code_rule_dsl::logic::profile::shared::<ContentStores>();
    let mut stores = held
        .0
        .lock()
        .map_err(|_| StoreError::Invalid("content store registry mutex poisoned".to_owned()))?;
    if let Some(store) = stores.get(&path).and_then(|entry| entry.store.upgrade()) {
        let maintenance = stores
            .get(&path)
            .and_then(|entry| entry.maintenance.upgrade())
            .unwrap_or_else(|| StdArc::new(StorageMaintenance::start(StdArc::clone(&store))));
        stores.insert(
            path,
            StoreRegistryEntry {
                store: StdArc::downgrade(&store),
                maintenance: StdArc::downgrade(&maintenance),
            },
        );
        return Ok((store, maintenance));
    }
    stores.retain(|_, entry| entry.store.strong_count() > 0);
    let store = StdArc::new(ContentStore::open(&path)?);
    let maintenance = StdArc::new(StorageMaintenance::start(StdArc::clone(&store)));
    stores.insert(
        path,
        StoreRegistryEntry {
            store: StdArc::downgrade(&store),
            maintenance: StdArc::downgrade(&maintenance),
        },
    );
    Ok((store, maintenance))
}

pub struct StorageMaintenance {
    stop: StdArc<AtomicBool>,
    workspaces: StdArc<Mutex<HashMap<WorkspaceId, (String, usize)>>>,
    thread: Option<std::thread::JoinHandle<()>>,
    /// The store's upkeep jobs (decision 0190): its collection, its search indexes' backlog and its SQLite
    /// file, run by `rerail_accel::upkeep` when the machine is idle (collection past the soft limit at once).
    _jobs: Vec<rerail_accel::upkeep::Registered>,
}

impl StorageMaintenance {
    fn start(store: StdArc<ContentStore>) -> Self {
        let stop = StdArc::new(AtomicBool::new(false));
        let workspaces = StdArc::new(Mutex::new(HashMap::<WorkspaceId, (String, usize)>::new()));
        use crate::content_store::upkeep::{Collect, SqliteFile, Tables};
        use rerail_accel::upkeep::register;
        let jobs = vec![
            register(Box::new(Collect::new(&store))),
            register(Box::new(crate::content_store::upkeep::MemoSweep::new(
                store.database_path(),
            ))),
            register(Box::new(SearchIndex::new(&store))),
            register(Box::new(SqliteFile::new(
                store.database_path(),
                Tables::All,
            ))),
        ];
        rerail_accel::upkeep::start();
        let thread_stop = StdArc::clone(&stop);
        let thread_workspaces = StdArc::clone(&workspaces);
        let thread = rerail_accel::exec::service("rerail-store-maintenance", None, move || {
            loop {
                std::thread::park_timeout(Duration::from_secs(30));
                if thread_stop.load(Ordering::Acquire) {
                    break;
                }
                let active = thread_workspaces
                    .lock()
                    .map(|workspaces| {
                        workspaces
                            .iter()
                            .map(|(workspace_id, (owner, _))| (*workspace_id, owner.clone()))
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                if let Ok(now) = unix_seconds() {
                    let leases = active
                        .iter()
                        .map(|(workspace_id, owner)| (*workspace_id, owner.as_str()))
                        .collect::<Vec<_>>();
                    let _ = store.renew_workspace_leases(&leases, now + 120);
                }
            }
        })
        .expect("start content-store maintenance thread");
        Self {
            stop,
            workspaces,
            thread: Some(thread),
            _jobs: jobs,
        }
    }

    fn register(&self, workspace_id: WorkspaceId, owner: &str) {
        if let Ok(mut workspaces) = self.workspaces.lock() {
            let entry = workspaces
                .entry(workspace_id)
                .or_insert_with(|| (owner.to_owned(), 0));
            entry.0 = owner.to_owned();
            entry.1 += 1;
        }
    }

    fn unregister(&self, workspace_id: WorkspaceId) {
        if let Ok(mut workspaces) = self.workspaces.lock()
            && let Some((_, count)) = workspaces.get_mut(&workspace_id)
        {
            *count -= 1;
            if *count == 0 {
                workspaces.remove(&workspace_id);
            }
        }
    }
}

/// The search indexes' backlog as an upkeep job (decision 0190 §4): due while stored tapes have no index (idle
/// work, run after a minute of waiting, as the maintenance thread's wake every 30 s did before).
pub struct SearchIndex {
    store: std::sync::Weak<ContentStore>,
    name: String,
    cursor: Option<crate::content_store::TapeId>,
    stop: AtomicBool,
}

impl SearchIndex {
    pub fn new(store: &StdArc<ContentStore>) -> Self {
        let name = store
            .database_path()
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        SearchIndex {
            store: StdArc::downgrade(store),
            name: format!("search-index {name}"),
            cursor: None,
            stop: AtomicBool::new(false),
        }
    }
}

impl rerail_accel::upkeep::Job for SearchIndex {
    fn name(&self) -> String {
        self.name.clone()
    }

    fn file(&self) -> Option<std::path::PathBuf> {
        self.store
            .upgrade()
            .map(|s| s.database_path().to_path_buf())
    }

    fn due(&mut self) -> rerail_accel::upkeep::Due {
        // Upkeep is behind the run: its SQL is on its own connections, never a wave's (decision 0104).
        crate::code_rule_dsl::logic::profile::behind_the_run();
        use rerail_accel::upkeep::Due;
        let Some(store) = self.store.upgrade() else {
            return Due::No;
        };
        // From the start: a backlog below the cursor is the backlog too.
        match store.tapes_without_search_index_after(
            grammar_version(),
            i64::from(tape::formats::stored_version()),
            None,
            1,
        ) {
            Ok(b) if !b.is_empty() => Due::Idle {
                starve: Duration::from_secs(60),
            },
            _ => Due::No,
        }
    }

    fn step(
        &mut self,
        slice: &rerail_accel::upkeep::Slice,
    ) -> std::result::Result<rerail_accel::upkeep::Step, String> {
        crate::code_rule_dsl::logic::profile::behind_the_run();
        use rerail_accel::upkeep::Step;
        let Some(store) = self.store.upgrade() else {
            return Ok(Step::Done);
        };
        // A run that begins stops it between batches, the backlog still due (`Slice::over`).
        index_stored_tapes_until(&store, &self.stop, &mut self.cursor, slice.until, &|| {
            slice.over()
        });
        Ok(if self.cursor.is_none() {
            Step::Done
        } else {
            Step::More
        })
    }
}

/// Builds the search (selector) indexes of stored tapes that have none, for at most about a
/// second per maintenance wake: publication never waits on them, and a tape without an index is
/// simply not narrowed (`restore_persisted_file`).
///
/// The keyset cursor only moves forward until the backlog after it is empty, so a batch this build
/// cannot index never pins it; then it starts over and picks up tapes stored below it meanwhile.
/// A tape this build can never decode leaves the backlog with an incomplete index set.
pub fn index_stored_tapes(
    store: &ContentStore,
    stop: &AtomicBool,
    cursor: &mut Option<crate::content_store::TapeId>,
) {
    index_stored_tapes_until(
        store,
        stop,
        cursor,
        Instant::now() + Duration::from_secs(1),
        &|| false,
    );
}

/// [`index_stored_tapes`] until `until`.
pub fn index_stored_tapes_until(
    store: &ContentStore,
    stop: &AtomicBool,
    cursor: &mut Option<crate::content_store::TapeId>,
    until: Instant,
    over: &dyn Fn() -> bool,
) {
    let mut grammars = HashMap::<i64, Arc<tape::Grammar>>::new();
    while Instant::now() < until && !stop.load(Ordering::Acquire) && !over() {
        let Ok(backlog) = store.tapes_without_search_index_after(
            grammar_version(),
            i64::from(tape::formats::stored_version()),
            *cursor,
            64,
        ) else {
            // Retry this batch on the next maintenance wake.
            return;
        };
        let Some(last) = backlog.last().map(|unindexed| unindexed.tape) else {
            *cursor = None;
            return;
        };
        let mut tapes = Vec::with_capacity(backlog.len());
        let mut documents = Vec::with_capacity(backlog.len());
        let mut undecodable = Vec::new();
        for unindexed in backlog {
            let tape_id = unindexed.tape;
            match decode_stored_tape(unindexed, &mut grammars, stop) {
                Some(document) => {
                    tapes.push(tape_id);
                    documents.push(document);
                }
                // A restore the stop flag cancelled says nothing about the tape.
                None if stop.load(Ordering::Acquire) => return,
                None => undecodable.push(tape_id),
            }
        }
        *cursor = Some(last);
        // A failed write leaves its tapes in the backlog for the next pass over it.
        if !undecodable.is_empty()
            && store
                .put_unavailable_search_indexes(
                    &undecodable,
                    crate::code_rule_dsl::search_index::POSITIONAL_INDEX_VERSION,
                )
                .is_err()
        {
            return;
        }
        if !tapes.is_empty()
            && crate::code_rule_dsl::search_index::persist_search_index_batch(
                store, &tapes, &documents,
            )
            .is_err()
        {
            return;
        }
    }
}

/// The tape document of one backlog tape, or `None` when this build cannot decode it: an unknown
/// grammar tag, a source that is not UTF-8, or a tape image this grammar rejects. A derived
/// document's tape (`file_documents`) is an ordinary row: it decodes in its own dialect over its
/// own text, and gets a search index of its own.
fn decode_stored_tape(
    unindexed: crate::content_store::UnindexedTape,
    grammars: &mut HashMap<i64, Arc<tape::Grammar>>,
    stop: &AtomicBool,
) -> Option<tape::TapeDoc> {
    let language = tape_dialect(unindexed.grammar)?;
    let grammar = match grammars.get(&unindexed.grammar) {
        Some(grammar) => Arc::clone(grammar),
        None => {
            let loaded = tape::Grammar::new(language).ok()?;
            grammars.insert(unindexed.grammar, Arc::clone(&loaded));
            loaded
        }
    };
    let source = std::str::from_utf8(&unindexed.source).ok()?.to_owned();
    let image = tape::TapeImage::from_bytes(&unindexed.image, &grammar).ok()?;
    let lines = Arc::new(image.lines(
        &source,
        crate::code_rule_dsl::lines::terminators(language),
        false,
    ));
    let image = tape::FileImage::single(image, &source);
    tape::TapeDoc::restore_with_lines(Arc::new(source.into()), grammar, &image, lines, &|| {
        stop.load(Ordering::Acquire)
    })
    .ok()
}

impl Drop for StorageMaintenance {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            thread.thread().unpark();
            let _ = thread.join();
        }
    }
}

pub struct StorageRegistration {
    maintenance: StdArc<StorageMaintenance>,
    workspace_id: WorkspaceId,
    transient_store: Option<StdArc<ContentStore>>,
}

impl Drop for StorageRegistration {
    fn drop(&mut self) {
        self.maintenance.unregister(self.workspace_id);
        if let Some(store) = &self.transient_store {
            let _ = store.retire_workspace(self.workspace_id);
        }
    }
}

#[derive(Clone)]
pub struct StorageContext {
    pub store: StdArc<ContentStore>,
    pub repository: Option<StdArc<git_workspace::GitWorkspace>>,
    /// The workspace root relative to the repository worktree (`""`, or `dir/` with a trailing
    /// slash). Workspace paths are root-relative; `repository_prefix + path` is the repository path.
    pub repository_prefix: String,
    pub workspace_id: WorkspaceId,
    pub snapshot_id: SnapshotId,
    pub owner: String,
    /// The names the host judges secret-like: a file so named is never written to the store.
    pub secret_names: StdArc<SecretNames>,
    pub _maintenance: Option<StdArc<StorageRegistration>>,
}

impl StorageContext {
    /// Whether `path` (workspace-relative) is named like one holding secrets, judged by its path in
    /// the repository: the store keeps no copy of such a file, not its source, tapes or results.
    pub(super) fn withholds(&self, path: &str) -> bool {
        self.secret_names.matches(&self.repository_prefix, path)
    }
}

pub(super) fn unix_seconds() -> Result<i64> {
    crate::content_store::unix_seconds().map_err(|error| invalid(error.to_string()))
}

/// A workspace's storage context over an explicit store file, discovering its Git worktree, with
/// no secret-like names.
#[cfg(any(test, feature = "test-hooks"))]
pub fn storage_context_in(root: &str, store_path: std::path::PathBuf) -> Result<StorageContext> {
    let discovered = git_workspace::discover(std::path::Path::new(root))
        .map_err(|error| invalid(error.to_string()))?;
    match attach_storage(root, discovered, store_path, StdArc::default(), false)? {
        Attached::Storage(context) => Ok(context),
        Attached::Unavailable(reason) => Err(invalid(reason)),
    }
}

/// What a storage attach produced.
pub(super) enum Attached {
    Storage(StorageContext),
    /// The store could not open or persist this workspace.
    Unavailable(String),
}

/// The storage context of the workspace at `root` in the `discovered` Git worktree, over an
/// explicit store file, never holding files `secret_names` names.
pub(super) fn attach_storage(
    root: &str,
    discovered: git_workspace::GitWorkspace,
    store_path: std::path::PathBuf,
    secret_names: StdArc<SecretNames>,
    transient: bool,
) -> Result<Attached> {
    let busy = |during: &str| {
        Attached::Unavailable(format!(
            "content store busy: another writer held it past the write deadline {during}"
        ))
    };
    // One write deadline for the whole attach: the open's schema setup and the snapshot
    // publication share it (`publish_snapshot` joins it).
    let _deadline = OperationDeadline::enter();
    let repository_prefix = repository_prefix(root, &discovered.worktree_root)?;
    let (store, maintenance) = if store_path == std::path::Path::new(":memory:") {
        let store = match ContentStore::open_ephemeral() {
            Ok(store) => store,
            Err(error) => return Ok(Attached::Unavailable(error.to_string())),
        };
        (StdArc::new(store), None)
    } else {
        match shared_content_store(store_path) {
            Ok((store, maintenance)) => (store, Some(maintenance)),
            Err(StoreError::Busy) => return Ok(busy("while opening the store")),
            Err(error) => return Ok(Attached::Unavailable(error.to_string())),
        }
    };
    let mut owner = format!(
        "rerail:{}:{}",
        std::process::id(),
        discovered.worktree_root.to_string_lossy()
    );
    let registered = if transient {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let invocation = format!(
            "{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        owner.push_str(&invocation);
        discovered
            .worktree_root
            .join("rerail-invocations")
            .join(invocation)
    } else {
        discovered.worktree_root.clone()
    };
    let published = store.publish_snapshot(
        &discovered.trees,
        discovered.root_tree,
        1,
        grammar_set(),
        i64::from(tape::formats::stored_version()),
        &WorkspaceRegistration {
            root: registered.to_string_lossy().as_ref(),
            repository: discovered.common_directory.to_string_lossy().as_ref(),
            owner: &owner,
            generation: 1,
            lease_seconds: 120,
        },
    );
    let (snapshot, workspace_id) = match published {
        Ok(published) => published,
        Err(StoreError::Busy) => return Ok(busy("while publishing the Git snapshot")),
        Err(error) => {
            return Ok(Attached::Unavailable(format!(
                "snapshot publication failed: cannot persist Git snapshot: {error}"
            )));
        }
    };
    let registration = maintenance.map(|maintenance| {
        maintenance.register(workspace_id, &owner);
        StdArc::new(StorageRegistration {
            maintenance,
            workspace_id,
            transient_store: transient.then(|| StdArc::clone(&store)),
        })
    });
    Ok(Attached::Storage(StorageContext {
        store,
        repository: Some(StdArc::new(discovered)),
        repository_prefix,
        workspace_id,
        snapshot_id: snapshot,
        owner,
        secret_names,
        _maintenance: registration,
    }))
}

/// `root` relative to `worktree` as a path prefix: `""` at the worktree root, else `dir/`.
fn repository_prefix(root: &str, worktree: &std::path::Path) -> Result<String> {
    let root = git_workspace::snapshot::canonicalize(root)
        .map_err(|error| invalid(format!("cannot resolve workspace root: {error}")))?;
    let relative = root
        .strip_prefix(worktree)
        .map_err(|_| invalid("workspace root is outside its Git worktree"))?;
    let mut prefix = String::new();
    for component in relative.components() {
        let name = component
            .as_os_str()
            .to_str()
            .ok_or_else(|| invalid("workspace root path is not UTF-8"))?;
        prefix.push_str(name);
        prefix.push('/');
    }
    Ok(prefix)
}
