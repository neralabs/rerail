//! A long-lived corpus runner (decision 0063): what a process that runs the same program again and again keeps from
//! one run to the next, so that a run after an edit costs what the edit changed. The browser's engine is one: the
//! explorer runs a rule over the files on its page at each keystroke, in one instance of the engine.
//!
//! A session keeps:
//!
//! - its store, so atoms are never given out again (decision 0049) and keep their meaning from run to run: the
//!   compiled program's constants and the memoised rows are under them;
//! - nothing of the program itself: decision 0060's caches keep it for the process (`combine` by its texts, the
//!   prepared program by its texts and additions, its atoms checked against this store), so an edit to a file
//!   neither parses nor lowers the rule again;
//! - each file's file-local rows (decision 0052's memo), in memory, under its content, path and the file-local
//!   program: an unchanged file is neither parsed nor evaluated. The memo holds what fits its byte budget, by program
//!   (decision 0786, `memo::Held`).
//!
//! The cross-file part reuses unchanged retained strata. Gates reuse only a complete unchanged program.
//! A run with T's facts or typing is not a session's
//! (`corpus::run_with_options`).

use super::memo;
use crate::content_store::ContentStore;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub(in crate::code_rule_dsl) struct Session {
    /// The store's file, which each run's SQL connection opens (its atoms are the store's).
    pub(super) path: PathBuf,
    pub(super) store: ContentStore,
    /// The memo, which the session's handle also holds, to tell it when a check begins outside the session's lock.
    pub(super) memo: Arc<memo::Held>,
    /// The cross-file part as the last run left it (decision 0077): an edit runs the strata whose inputs changed. One
    /// per cross program (`retain::keys`' second, of the cross program alone, which a file-local rule's edit leaves):
    /// a run's passes are different programs, and one would take the other's place.
    pub(super) cross: Mutex<ProgramsKept<super::retain::Retained>>,
    /// Each output a run of the session wrote (`out/<rel>`): the program's cross-file key and its rows. A later run of
    /// that program whose output stratum is clean leaves it in the stack as it is.
    pub(super) written: Mutex<std::collections::HashMap<PathBuf, ([u8; 32], usize)>>,
    /// Each output directory's stack as the session's last run there left it (`out`): what a stat of its file finds,
    /// and its depth. A stack that is not as it was holds no output of the session's.
    pub(super) stacks: Mutex<std::collections::HashMap<PathBuf, Stack>>,
    /// Each memoised program's base relations' statistics, kept by file (decision 0096 §3, `keptstats`).
    /// The kept statistics, by the memo's space, with the whole file-local program they were kept under: valid only
    /// while that program is the last whose entries the space holds (decision 0225 §2).
    pub(super) stats: Mutex<ProgramsKept<([u8; 32], super::keptstats::Keeper)>>,
    /// Its runs' connections and stores, kept from run to run (`connections`): an edit's run opens none.
    pub(super) connections: Arc<parking_lot::Mutex<super::connections::Connections>>,
}

const MAX_SESSION_STACKS: usize = 128;
const MAX_GROUPINGS: usize = 4096;
const MAX_PHASES: usize = 256;
const MAX_PHASE_EXPORTS: usize = 256;

static STACK_TICK: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

impl Session {
    /// Drops `stacks` and `written` records for output folders that no longer exist on disk,
    /// notifies the file observer to forget those folders, and bounds live `stacks` to `MAX_SESSION_STACKS`.
    pub(super) fn prune_retired_outputs(
        active_out: &Path,
        written: &mut std::collections::HashMap<PathBuf, ([u8; 32], usize)>,
        stacks: &mut std::collections::HashMap<PathBuf, Stack>,
    ) {
        let mut retired: Vec<PathBuf> = stacks
            .keys()
            .filter(|dir| dir.as_path() != active_out && !dir.exists())
            .cloned()
            .collect();
        for dir in &retired {
            stacks.remove(dir);
        }
        while stacks.len() >= MAX_SESSION_STACKS {
            let Some(oldest) = stacks
                .iter()
                .filter(|(dir, _)| dir.as_path() != active_out)
                .min_by_key(|(_, stack)| stack.used)
                .map(|(dir, _)| dir.clone())
            else {
                break;
            };
            stacks.remove(&oldest);
            retired.push(oldest);
        }
        if !retired.is_empty() {
            written.retain(|path, _| path.parent().is_some_and(|dir| dir == active_out || stacks.contains_key(dir)));
            super::observe(|o| {
                for dir in &retired {
                    o.retire_own_output(dir);
                }
            });
        }
    }
}

/// Bounded map evicting the least recently accessed key when inserting past `bound`.
pub(in crate::code_rule_dsl) struct LruMap<K, V> {
    bound: usize,
    tick: u64,
    entries: std::collections::HashMap<K, (V, u64)>,
}

impl<K: Eq + std::hash::Hash, V> LruMap<K, V> {
    pub(in crate::code_rule_dsl) fn new(bound: usize) -> Self {
        Self { bound: bound.max(1), tick: 0, entries: std::collections::HashMap::new() }
    }

    pub(in crate::code_rule_dsl) fn get<Q>(&mut self, key: &Q) -> Option<&V>
    where
        K: std::borrow::Borrow<Q>,
        Q: std::hash::Hash + Eq + ?Sized,
    {
        self.tick = self.tick.wrapping_add(1);
        let tick = self.tick;
        let (value, used) = self.entries.get_mut(key)?;
        *used = tick;
        Some(value)
    }

    pub(in crate::code_rule_dsl) fn insert(&mut self, key: K, value: V) {
        self.tick = self.tick.wrapping_add(1);
        let tick = self.tick;
        if !self.entries.contains_key(&key) && self.entries.len() >= self.bound {
            self.evict_oldest();
        }
        self.entries.insert(key, (value, tick));
    }

    fn evict_oldest(&mut self) {
        let Some(&min_used) = self.entries.values().map(|(_, used)| used).min() else { return };
        let mut evicted = false;
        self.entries.retain(|_, (_, used)| {
            if !evicted && *used == min_used {
                evicted = true;
                false
            } else {
                true
            }
        });
    }

    #[cfg(any(test, feature = "test-hooks"))]
    pub(in crate::code_rule_dsl) fn len(&self) -> usize {
        self.entries.len()
    }
}

static GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// The checks begun in this process, in any of its sessions (`check`, `batch_begins`): what the process keeps of each
/// program it ran (`ProgramsKept`) goes first where no check has used it since the latest began.
static CHECKS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The checks begun in this process so far (`CHECKS`).
pub(super) fn checks() -> u64 {
    CHECKS.load(std::sync::atomic::Ordering::Relaxed)
}

/// What the process keeps of each program it runs, by the program's key, at most `bound` of them (decision 0786): its
/// combined program, its prepared program, its plans' choices (`corpus::PROGRAMS_KEPT`). A check runs its programs in
/// turn and the next check runs them all again, so a cache that let one go for each new one would hold none of them
/// when they came round (as one cleared whole past its bound did, at every check of a set of packs with more
/// programs than the bound). Past the bound, the program no check has used since the latest began and used longest
/// ago goes; where every one held was used in this check, the new one is not kept.
pub struct ProgramsKept<V> {
    bound: usize,
    held: std::collections::HashMap<[u8; 32], (V, u64)>,
}

impl<V> ProgramsKept<V> {
    pub fn new(bound: usize) -> Self {
        ProgramsKept { bound, held: Default::default() }
    }

    /// What is kept for `key`, used in this check.
    pub fn used(&mut self, key: &[u8; 32]) -> Option<&mut V> {
        self.used_in(key, checks())
    }

    /// Keeps `value` for `key`, used in this check, where it fits (`ProgramsKept`).
    pub fn keep(&mut self, key: [u8; 32], value: V) {
        self.keep_in(key, value, checks());
    }

    fn used_in(&mut self, key: &[u8; 32], check: u64) -> Option<&mut V> {
        let (value, used) = self.held.get_mut(key)?;
        *used = check;
        Some(value)
    }

    fn keep_in(&mut self, key: [u8; 32], value: V, check: u64) {
        if !self.held.contains_key(&key) && self.held.len() >= self.bound {
            let Some(oldest) = self.held.iter().filter(|(_, (_, used))| *used < check).min_by_key(|(_, (_, used))| *used).map(|(k, _)| *k) else { return };
            self.held.remove(&oldest);
        }
        self.held.insert(key, (value, check));
    }

    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.held.values().map(|(value, _)| value)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&[u8; 32], &V)> {
        self.held.iter().map(|(key, (value, _))| (key, value))
    }

    pub fn clear(&mut self) {
        self.held.clear();
    }

    pub fn remove(&mut self, key: &[u8; 32]) -> Option<V> {
        self.held.remove(key).map(|(value, _)| value)
    }

    pub fn len(&self) -> usize {
        self.held.len()
    }

    pub fn is_empty(&self) -> bool {
        self.held.is_empty()
    }
}

/// A session, owned by whoever keeps it from run to run: a long-lived process (the browser's engine, `repeat`) keeps
/// one, a test opens its own. Nothing about it is the process's: two sessions run side by side, each with its store.
#[derive(Clone)]
pub struct Handle {
    /// Its runs' kept plans and derived values are taken back only by its own runs. Outside the lock, so a run can
    /// name its session before it holds it.
    generation: u64,
    session: Arc<parking_lot::Mutex<Session>>,
    /// The exports each phase's readers in this session's runs read (`phases::run_phase`, decision 0728), by the
    /// phase's key, each with the last check that read it: a run of a batch makes them all at once, so the next check's
    /// runs of it are one run of one program. Outside the lock: a phase runs inside its reader's run, which holds it.
    phase_exports: Arc<Mutex<PhaseExports>>,
    /// Each policy text's grouping (`rr::grouping`, decision 0728), by the text's digest, with the library files it
    /// includes as they read: a resident session's every check groups the same policies. The session's, so it goes
    /// with it.
    groupings: Arc<Mutex<LruMap<[u8; 32], KeptGrouping>>>,
    /// Each phase program's text and program (`phases::parsed`, decision 0729), by its file, with the files it reads
    /// as they read: each of a check's programs read and lowered the phase programs it reads again.
    phases: Arc<Mutex<LruMap<PathBuf, KeptPhase>>>,
    /// Each policy file's expanded text (`settings::program_texts`), by path, with every file it read or probed.
    policy_texts: Arc<Mutex<BoundedCache<PathBuf, KeptPolicyText>>>,
    /// Each program text's parsed phase-0 seed (`corpus::Texts::of`), by text SHA-256 digest.
    text_seeds: Arc<Mutex<BoundedCache<[u8; 32], Option<super::phase0::Seed>>>>,
    /// Whether an observed module text references cross-file components (`corpus::run_with_options`), by `(path, digest)`.
    component_scans: Arc<Mutex<BoundedCache<(PathBuf, [u8; 32]), bool>>>,
    /// Per-checkout corpus listings and known file digests, updated incrementally from changed paths.
    corpora: Arc<Mutex<BoundedCorpora>>,
    #[cfg(any(test, feature = "test-hooks"))]
    corpus_work: Arc<CorpusWorkCounters>,
    /// The session's memo (`Session::memo`).
    memo: Arc<memo::Held>,
    /// Kept join plans shared across worker threads running checks on this session handle.
    plans: Arc<Mutex<Option<crate::code_rule_dsl::logic::plan::SessionPlans>>>,
    /// Kept derived join specs shared across worker threads running checks on this session handle.
    derived: Arc<Mutex<Option<crate::code_rule_dsl::logic::derived::Memo>>>,
    /// Per-session hot-path work counters for unit tests.
    #[cfg(any(test, feature = "test-hooks"))]
    hot_path: Arc<HotPathCounters>,
}

/// Cap on kept join plans and line orders retained across runs of one session.
const MAX_SESSION_PLANS: usize = 16_384;

#[cfg(any(test, feature = "test-hooks"))]
#[derive(Default)]
pub(in crate::code_rule_dsl) struct HotPathCounters {
    pub plans_reused: std::sync::atomic::AtomicUsize,
    pub derived_reused: std::sync::atomic::AtomicUsize,
    pub normalized_builds: std::sync::atomic::AtomicUsize,
    pub combined_clones: std::sync::atomic::AtomicUsize,
    pub foldable_builds: std::sync::atomic::AtomicUsize,
    pub dfa_image_store_opens: std::sync::atomic::AtomicUsize,
    pub cross_eval_runs: std::sync::atomic::AtomicUsize,
    pub message_templates_builds: std::sync::atomic::AtomicUsize,
}

#[cfg(any(test, feature = "test-hooks"))]
#[derive(Debug, Default, PartialEq, Eq)]
pub struct HotPathWork {
    pub plans_reused: usize,
    pub derived_reused: usize,
    pub normalized_builds: usize,
    pub combined_clones: usize,
    pub foldable_builds: usize,
    pub dfa_image_store_opens: usize,
    pub cross_eval_runs: usize,
    pub message_templates_builds: usize,
}

/// A policy file's expanded text as a session keeps it, keyed by its path and validated against every file it read or probed.
#[derive(Clone)]
pub(in crate::code_rule_dsl) struct KeptPolicyText {
    pub files: Vec<crate::code_rule_dsl::logic::rr::LibraryFile>,
    pub text: String,
}

/// A small bounded map with oldest-access eviction so per-policy session caches never grow without limit.
struct BoundedCache<K, V> {
    bound: usize,
    tick: u64,
    entries: std::collections::HashMap<K, (V, u64)>,
}

impl<K: Eq + std::hash::Hash + Clone, V> BoundedCache<K, V> {
    fn new(bound: usize) -> Self {
        Self { bound, tick: 0, entries: std::collections::HashMap::new() }
    }

    fn get(&mut self, key: &K) -> Option<&V> {
        let (value, used) = self.entries.get_mut(key)?;
        self.tick += 1;
        *used = self.tick;
        Some(value)
    }

    fn contains(&self, key: &K) -> bool {
        self.entries.contains_key(key)
    }

    fn insert(&mut self, key: K, value: V) {
        if !self.entries.contains_key(&key)
            && self.entries.len() >= self.bound
            && let Some(oldest) = self.entries.iter().min_by_key(|(_, (_, used))| *used).map(|(k, _)| k.clone())
        {
            self.entries.remove(&oldest);
        }
        self.tick += 1;
        self.entries.insert(key, (value, self.tick));
    }
}

/// Deterministic per-session work counters used by unit tests to verify incremental corpus skips
/// without touching process-global profiler state.
#[cfg(any(test, feature = "test-hooks"))]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CorpusWork {
    pub full_listings: u64,
    pub phase_one_runs: u64,
    pub digest_reads: u64,
    pub worker_stats: u64,
    pub worker_reads: u64,
}

#[cfg(any(test, feature = "test-hooks"))]
#[derive(Default)]
pub(in crate::code_rule_dsl) struct CorpusWorkCounters {
    pub full_listings: std::sync::atomic::AtomicU64,
    pub phase_one_runs: std::sync::atomic::AtomicU64,
    pub digest_reads: std::sync::atomic::AtomicU64,
    pub worker_stats: std::sync::atomic::AtomicU64,
    pub worker_reads: std::sync::atomic::AtomicU64,
}

#[cfg(any(test, feature = "test-hooks"))]
impl CorpusWorkCounters {
    fn take(&self) -> CorpusWork {
        use std::sync::atomic::Ordering::Relaxed;
        CorpusWork {
            full_listings: self.full_listings.swap(0, Relaxed),
            phase_one_runs: self.phase_one_runs.swap(0, Relaxed),
            digest_reads: self.digest_reads.swap(0, Relaxed),
            worker_stats: self.worker_stats.swap(0, Relaxed),
            worker_reads: self.worker_reads.swap(0, Relaxed),
        }
    }
}

const MAX_KEPT_CORPORA: usize = 64;

/// A checkout's kept corpus listing and SHA-256 content digests across session runs.
struct KeptCorpus {
    files: super::CorpusFiles,
    git_mode: bool,
    site: bool,
    digests: Arc<parking_lot::RwLock<std::collections::HashMap<String, [u8; 32]>>>,
}

#[derive(Default)]
struct BoundedCorpora {
    tick: u64,
    entries: std::collections::HashMap<PathBuf, (KeptCorpus, u64)>,
}

impl BoundedCorpora {
    fn get_mut(&mut self, root: &Path) -> Option<&mut KeptCorpus> {
        self.tick = self.tick.wrapping_add(1);
        let tick = self.tick;
        let (kept, used) = self.entries.get_mut(root)?;
        *used = tick;
        Some(kept)
    }

    fn insert(&mut self, root: PathBuf, kept: KeptCorpus) {
        self.tick = self.tick.wrapping_add(1);
        let tick = self.tick;
        if !self.entries.contains_key(&root)
            && self.entries.len() >= MAX_KEPT_CORPORA
            && let Some(oldest) = self.entries.iter().min_by_key(|(_, (_, used))| *used).map(|(k, _)| k.clone())
        {
            self.entries.remove(&oldest);
        }
        self.entries.insert(root, (kept, tick));
    }
}

/// The active corpus view for one `run_kept` request, carried across nested runs and worker threads.
pub(in crate::code_rule_dsl) struct ActiveCorpus {
    pub(in crate::code_rule_dsl) root: PathBuf,
    pub(in crate::code_rule_dsl) files: Arc<super::CorpusFiles>,
    pub(in crate::code_rule_dsl) incremental: bool,
    pub(in crate::code_rule_dsl) changed: Arc<std::collections::HashSet<String>>,
    pub(in crate::code_rule_dsl) digests: Arc<parking_lot::RwLock<std::collections::HashMap<String, [u8; 32]>>>,
    #[cfg(any(test, feature = "test-hooks"))]
    pub(in crate::code_rule_dsl) work: Option<Arc<CorpusWorkCounters>>,
}

impl ActiveCorpus {
    /// Cached SHA-256 digest for an unchanged root-relative corpus file during an incremental run.
    pub(in crate::code_rule_dsl) fn unchanged_digest(&self, path: &str) -> Option<[u8; 32]> {
        if !self.incremental || self.changed.contains(path) {
            return None;
        }
        self.digests.read().get(path).copied()
    }

    /// Stores fresh SHA-256 digests for root-relative paths read during this run.
    pub(in crate::code_rule_dsl) fn record_digests(&self, entries: impl IntoIterator<Item = (String, [u8; 32])>) {
        let mut iter = entries.into_iter().filter(|(p, _)| !Path::new(p).is_absolute());
        let Some(first) = iter.next() else { return };
        let mut map = self.digests.write();
        map.insert(first.0, first.1);
        for (path, digest) in iter {
            map.insert(path, digest);
        }
    }
}

/// Restores the thread's previous `ActiveCorpus` when dropped.
pub struct CorpusScope(Option<Arc<ActiveCorpus>>);

impl CorpusScope {
    fn enter(active: Arc<ActiveCorpus>) -> Self {
        Self(ACTIVE_CORPUS.with(|c| c.replace(Some(active))))
    }
}

impl Drop for CorpusScope {
    fn drop(&mut self) {
        let previous = self.0.take();
        ACTIVE_CORPUS.with(|c| *c.borrow_mut() = previous);
    }
}

/// A policy text's grouping as a session keeps it: the library files it includes, as they read, and the grouping.
pub(in crate::code_rule_dsl) type KeptGrouping = (Vec<crate::code_rule_dsl::logic::rr::LibraryFile>, crate::code_rule_dsl::logic::rr::Grouping);

/// A phase program's text and program, as `phases::parsed` reads them.
pub(in crate::code_rule_dsl) type PhaseProgram = Arc<(String, crate::code_rule_dsl::logic::front::Program)>;

/// A phase program as a session keeps it: the files it reads, as they read, and its text and program.
type KeptPhase = (Vec<crate::code_rule_dsl::logic::rr::LibraryFile>, PhaseProgram);

/// The exports a session's phases' readers read (`phase_exports`): the checks begun so far (`check`, `batch_begins`),
/// the checks under way, and by phase, each export with the last check that read it.
#[derive(Default)]
struct PhaseExports {
    checks: u64,
    checking: usize,
    by_phase: std::collections::HashMap<[u8; 32], std::collections::BTreeMap<String, u64>>,
}

impl PhaseExports {
    /// A check begins, unless one is under way: the batches a check runs (a `runRr` request's, one an option group)
    /// are its own, not checks. Whether one began.
    fn begin(&mut self) -> bool {
        let begins = self.checking == 0;
        if begins {
            self.checks += 1;
        }
        begins
    }
}

impl Handle {
    /// A new session, its store in `dir`.
    pub fn open(dir: &Path) -> std::result::Result<Handle, String> {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let path = dir.join("session.sqlite");
        let store = ContentStore::open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let generation = GENERATION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let memo: Arc<memo::Held> = Default::default();
        let session = Session {
            path,
            store,
            memo: Arc::clone(&memo),
            cross: Mutex::new(ProgramsKept::new(super::PROGRAMS_KEPT)),
            written: Mutex::new(Default::default()),
            stacks: Mutex::new(Default::default()),
            stats: Mutex::new(ProgramsKept::new(super::PROGRAMS_KEPT)),
            connections: Arc::new(parking_lot::Mutex::new(super::connections::Connections::kept())),
        };
        Ok(Handle {
            generation,
            session: Arc::new(parking_lot::Mutex::new(session)),
            phase_exports: Default::default(),
            groupings: Arc::new(Mutex::new(LruMap::new(MAX_GROUPINGS))),
            phases: Arc::new(Mutex::new(LruMap::new(MAX_PHASES))),
            policy_texts: Arc::new(Mutex::new(BoundedCache::new(2048))),
            text_seeds: Arc::new(Mutex::new(BoundedCache::new(4096))),
            component_scans: Arc::new(Mutex::new(BoundedCache::new(4096))),
            corpora: Default::default(),
            #[cfg(any(test, feature = "test-hooks"))]
            corpus_work: Default::default(),
            memo,
            plans: Default::default(),
            derived: Default::default(),
            #[cfg(any(test, feature = "test-hooks"))]
            hot_path: Default::default(),
        })
    }

    #[cfg(any(test, feature = "test-hooks"))]
    pub fn take_corpus_work(&self) -> CorpusWork {
        self.corpus_work.take()
    }

    #[cfg(any(test, feature = "test-hooks"))]
    pub fn take_hot_path_work(&self) -> HotPathWork {
        use std::sync::atomic::Ordering::Relaxed;
        HotPathWork {
            plans_reused: self.hot_path.plans_reused.swap(0, Relaxed),
            derived_reused: self.hot_path.derived_reused.swap(0, Relaxed),
            normalized_builds: self.hot_path.normalized_builds.swap(0, Relaxed),
            combined_clones: self.hot_path.combined_clones.swap(0, Relaxed),
            foldable_builds: self.hot_path.foldable_builds.swap(0, Relaxed),
            dfa_image_store_opens: self.hot_path.dfa_image_store_opens.swap(0, Relaxed),
            cross_eval_runs: self.hot_path.cross_eval_runs.swap(0, Relaxed),
            message_templates_builds: self.hot_path.message_templates_builds.swap(0, Relaxed),
        }
    }

    /// A check of this session begins where none is under way (`PhaseExports::begin`): its memo and the process count it.
    fn begin(&self, exports: &mut PhaseExports) {
        if exports.begin() {
            self.memo.check_begins();
            CHECKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    }

    /// Makes the corpus runs this thread starts, until the guard is dropped, this session's runs.
    pub fn bind(&self) -> Bound {
        let before = BOUND.with(|b| b.replace(Some(self.clone())));
        Bound { before }
    }

    #[cfg(any(test, feature = "test-hooks"))]
    pub fn state_counts(&self) -> SessionStateCounts {
        let s = self.session.lock();
        SessionStateCounts {
            cross: s.cross.lock().expect("cross").len(),
            stats: s.stats.lock().expect("stats").len(),
            stacks: s.stacks.lock().expect("stacks").len(),
            written: s.written.lock().expect("written").len(),
            phases: self.phases.lock().expect("phases").len(),
            groupings: self.groupings.lock().expect("groupings").len(),
            phase_exports: self.phase_exports.lock().expect("phase_exports").by_phase.len(),
        }
    }
}

#[cfg(any(test, feature = "test-hooks"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionStateCounts {
    pub cross: usize,
    pub stats: usize,
    pub stacks: usize,
    pub written: usize,
    pub phases: usize,
    pub groupings: usize,
    pub phase_exports: usize,
}

/// A session bound to this thread's runs (`Handle::bind`); dropped, the thread's runs are as they were before.
pub struct Bound {
    before: Option<Handle>,
}

impl Drop for Bound {
    fn drop(&mut self) {
        let before = self.before.take();
        BOUND.with(|b| *b.borrow_mut() = before);
    }
}

thread_local! {
    /// The session this thread's runs are runs of.
    static BOUND: std::cell::RefCell<Option<Handle>> = const { std::cell::RefCell::new(None) };
    /// A full run (`full`) on this thread.
    static FULL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The active corpus view for the current request, carried across nested runs.
    static ACTIVE_CORPUS: std::cell::RefCell<Option<Arc<ActiveCorpus>>> = const { std::cell::RefCell::new(None) };
}

/// The session and the full mode a job on another thread carries (decision 0192): its nested runs are runs of the
/// caller's session, as they were when the session was the process's, and full where the caller's are.
pub(in crate::code_rule_dsl) fn carried(c: &mut crate::code_rule_dsl::logic::run_state::Capture) {
    c.cloned(&["BOUND"], &BOUND);
    c.copy(&["FULL"], &FULL);
    c.cloned(&["ACTIVE_CORPUS"], &ACTIVE_CORPUS);
}

/// Returns the active corpus view when bound to `root` and not inside phase 0 or a full run.
pub(in crate::code_rule_dsl) fn active_corpus(root: &Path) -> Option<Arc<ActiveCorpus>> {
    if super::phase0::active() || FULL.with(std::cell::Cell::get) {
        return None;
    }
    let active = ACTIVE_CORPUS.with(|c| c.borrow().clone())?;
    if active.root == root || dunce::canonicalize(root).ok().as_deref() == Some(active.root.as_path()) {
        Some(active)
    } else {
        None
    }
}

/// Enters a request-scoped corpus listing for `root`, updating the session's kept listing in place
/// when `changed_files` is given and every changed path can be applied incrementally.
pub fn enter_corpus(root: &Path, changed_files: Option<&[String]>) -> super::super::Result<(Arc<super::CorpusFiles>, Option<CorpusScope>)> {
    let sampled = std::env::var("RERAIL_SAMPLE_EVERY").ok().and_then(|n| n.parse::<usize>().ok()).is_some_and(|n| n > 1);
    if sampled {
        super::observe(|o| o.reset_git());
        let (files, _, _) = super::corpus_files_with_meta(root)?;
        return Ok((Arc::new(files), None));
    }
    let real_root = dunce::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let handle = generation().and_then(|_| BOUND.with(|b| b.borrow().clone()));
    if let (Some(handle), Some(changed)) = (&handle, changed_files) {
        let mut corpora = handle.corpora.lock().expect("the session's corpora");
        if let Some(kept) = corpora.get_mut(&real_root)
            && let Some(changed_set) = apply_changed_files(&real_root, kept, changed)
        {
            let active = Arc::new(ActiveCorpus {
                root: real_root,
                files: Arc::new(kept.files.clone()),
                incremental: true,
                changed: Arc::new(changed_set),
                digests: Arc::clone(&kept.digests),
                #[cfg(any(test, feature = "test-hooks"))]
                work: Some(Arc::clone(&handle.corpus_work)),
            });
            let files = Arc::clone(&active.files);
            return Ok((files, Some(CorpusScope::enter(active))));
        }
    }
    #[cfg(any(test, feature = "test-hooks"))]
    if let Some(handle) = &handle {
        handle.corpus_work.full_listings.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    super::observe(|o| o.reset_git());
    let (files, git_mode, site) = super::corpus_files_with_meta(root)?;
    let digests = Arc::new(parking_lot::RwLock::new(std::collections::HashMap::new()));
    if let Some(handle) = &handle {
        handle.corpora.lock().expect("the session's corpora").insert(
            real_root.clone(),
            KeptCorpus { files: files.clone(), git_mode, site, digests: Arc::clone(&digests) },
        );
    }
    let active = Arc::new(ActiveCorpus {
        root: real_root,
        files: Arc::new(files),
        incremental: false,
        changed: Default::default(),
        digests,
        #[cfg(any(test, feature = "test-hooks"))]
        work: handle.as_ref().map(|h| Arc::clone(&h.corpus_work)),
    });
    let files = Arc::clone(&active.files);
    Ok((files, Some(CorpusScope::enter(active))))
}

/// Drops cached content digests for `paths` in `root` when a file-local run touches them.
pub fn evict_corpus_digests(root: &Path, paths: &[String]) {
    if paths.is_empty() {
        return;
    }
    let Some(handle) = generation().and_then(|_| BOUND.with(|b| b.borrow().clone())) else { return };
    let real_root = dunce::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let mut corpora = handle.corpora.lock().expect("the session's corpora");
    let Some(kept) = corpora.get_mut(&real_root) else { return };
    let mut digests = kept.digests.write();
    for raw in paths {
        if let Some(norm) = normalize_relative(raw) {
            digests.remove(&norm);
        }
    }
}

fn normalize_relative(raw: &str) -> Option<String> {
    let trimmed = raw.replace('\\', "/");
    let trimmed = trimmed.strip_prefix("./").unwrap_or(&trimmed);
    if trimmed.is_empty() || trimmed.starts_with('/') {
        return None;
    }
    let mut parts = Vec::new();
    for seg in trimmed.split('/') {
        match seg {
            "" | "." => continue,
            ".." => return None,
            _ => parts.push(seg),
        }
    }
    if parts.is_empty() {
        return None;
    }
    // Drive-letter prefixes on Windows (e.g. `C:...`) are absolute paths, not root-relative.
    if parts[0].contains(':') {
        return None;
    }
    Some(parts.join("/"))
}

fn corpus_contains(files: &super::CorpusFiles, path: &str) -> bool {
    match crate::code_rule_dsl::language::label_of_path(path) {
        Some(label) => files.by_label.get(label).is_some_and(|list| list.binary_search_by(|p| p.as_str().cmp(path)).is_ok()),
        None => files.text.binary_search_by(|p| p.as_str().cmp(path)).is_ok(),
    }
}

fn corpus_insert(files: &mut super::CorpusFiles, path: String) {
    match crate::code_rule_dsl::language::label_of_path(&path) {
        Some(label) => {
            let list = files.by_label.entry(label).or_default();
            if let Err(at) = list.binary_search(&path) {
                list.insert(at, path);
            }
        }
        None if !path.rsplit('/').next().is_some_and(|name| name.starts_with('.')) => {
            if let Err(at) = files.text.binary_search(&path) {
                files.text.insert(at, path);
            }
        }
        None => {}
    }
}

fn corpus_remove(files: &mut super::CorpusFiles, path: &str) {
    if let Some(label) = crate::code_rule_dsl::language::label_of_path(path) {
        if let Some(list) = files.by_label.get_mut(label)
            && let Ok(at) = list.binary_search_by(|p| p.as_str().cmp(path))
        {
            list.remove(at);
            if list.is_empty() {
                files.by_label.remove(label);
            }
        }
    } else if let Ok(at) = files.text.binary_search_by(|p| p.as_str().cmp(path)) {
        files.text.remove(at);
    }
}

/// Checks whether every parent directory symlink along `relative` stays inside `real_root`.
fn parents_within_root(real_root: &Path, relative: &str) -> bool {
    let mut dir = real_root.to_path_buf();
    let Some((parents, _)) = relative.rsplit_once('/') else { return true };
    for seg in parents.split('/') {
        dir.push(seg);
        if dir.is_symlink() && !dunce::canonicalize(&dir).is_ok_and(|real| real.starts_with(real_root)) {
            return false;
        }
    }
    true
}

/// Updates `kept` in place for `changed`, returning the normalized changed set or `None` when a
/// full re-list is required (ignore file edit, `.git` change, directory change, or invalid path).
fn apply_changed_files(real_root: &Path, kept: &mut KeptCorpus, changed: &[String]) -> Option<std::collections::HashSet<String>> {
    let mut changed_set = std::collections::HashSet::with_capacity(changed.len());
    let mut unique = Vec::with_capacity(changed.len());
    for raw in changed {
        let norm = normalize_relative(raw)?;
        let first = norm.split('/').next().unwrap_or("");
        let base = norm.rsplit('/').next().unwrap_or("");
        if first.eq_ignore_ascii_case(".git")
            || base.eq_ignore_ascii_case(".gitignore")
            || base.eq_ignore_ascii_case(".rerailignore")
        {
            return None;
        }
        if changed_set.insert(norm.clone()) {
            unique.push(norm);
        }
    }
    let enters: fn(&str) -> bool = if kept.site { |_| true } else { super::listed_directory };
    let mut deleted: Vec<String> = Vec::new();
    let mut new_candidates: Vec<String> = Vec::new();
    for norm in &unique {
        let full = real_root.join(norm);
        match std::fs::metadata(&full) {
            Ok(meta) => {
                if meta.is_dir() {
                    return None;
                }
                if !meta.is_file() {
                    deleted.push(norm.clone());
                    continue;
                }
                if corpus_contains(&kept.files, norm) {
                    continue;
                }
                let allowed_dirs = norm.rsplit_once('/').is_none_or(|(dirs, _)| dirs.split('/').all(enters));
                if allowed_dirs && parents_within_root(real_root, norm) {
                    new_candidates.push(norm.clone());
                }
            }
            Err(e) if matches!(e.kind(), std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory) => {
                deleted.push(norm.clone());
            }
            Err(_) => return None,
        }
    }
    let added: Vec<String> = if kept.git_mode && !new_candidates.is_empty() {
        let refs: Vec<&str> = new_candidates.iter().map(String::as_str).collect();
        let ignored = crate::git_workspace::is_worktree_path_ignored(real_root, &refs)?;
        new_candidates.into_iter().zip(ignored).filter_map(|(p, skip)| (!skip).then_some(p)).collect()
    } else {
        new_candidates
    };
    {
        let mut digests = kept.digests.write();
        for norm in &changed_set {
            digests.remove(norm);
        }
    }
    for path in deleted {
        corpus_remove(&mut kept.files, &path);
    }
    for path in added {
        corpus_insert(&mut kept.files, path);
    }
    Some(changed_set)
}

/// Opens a session in `dir` and binds it to this thread's runs: they are its runs until the guard is dropped.
pub fn start(dir: &Path) -> std::result::Result<Bound, String> {
    Handle::open(dir).map(|handle| handle.bind())
}

/// The session `RERAIL_SESSION` names (decision 0063), kept by a caller that runs one command after another
/// (`tools::cli`'s callers): the same directory keeps its session, another one opens a new one.
#[derive(Default)]
pub struct Kept(Option<(std::ffi::OsString, Handle)>);

impl Kept {
    /// The session for the next command, bound to this thread until the guard is dropped: none when
    /// `RERAIL_SESSION` is not set.
    pub fn bind_from_env(&mut self) -> std::result::Result<Option<Bound>, String> {
        let Some(dir) = std::env::var_os("RERAIL_SESSION") else { return Ok(None) };
        if self.0.as_ref().is_none_or(|(kept, _)| *kept != dir) {
            self.0 = Some((dir.clone(), Handle::open(Path::new(&dir))?));
        }
        Ok(self.0.as_ref().map(|(_, handle)| handle.bind()))
    }
}

/// The generation of the session this thread's next run is a run of (`None`: no session, or a full run).
pub(in crate::code_rule_dsl) fn generation() -> Option<u64> {
    if super::phase0::active() || FULL.with(std::cell::Cell::get) {
        return None;
    }
    BOUND.with(|b| b.borrow().as_ref().map(|h| h.generation))
}

/// The exports the phase `phase` names (`phases::Shared`) is to run with in this thread's session: `wanted`, and those
/// its runs' readers read in this check or the one before (`check`), `wanted` now among them: an export no reader read
/// since (its rule turned off) is no longer made. `wanted` alone outside a session (or in a full run).
pub fn phase_exports(phase: [u8; 32], wanted: &std::collections::BTreeSet<String>) -> std::collections::BTreeSet<String> {
    let Some(handle) = generation().and_then(|_| BOUND.with(|b| b.borrow().clone())) else { return wanted.clone() };
    let mut kept = handle.phase_exports.lock().expect("the session's phase exports");
    let check = kept.checks;
    if !kept.by_phase.contains_key(&phase) && kept.by_phase.len() >= MAX_PHASE_EXPORTS {
        kept.by_phase.retain(|_, exports| exports.values().any(|read| *read + 1 >= check));
        while kept.by_phase.len() >= MAX_PHASE_EXPORTS {
            let Some(oldest) = kept
                .by_phase
                .iter()
                .min_by_key(|(_, exports)| exports.values().copied().max().unwrap_or(0))
                .map(|(k, _)| *k)
            else {
                break;
            };
            kept.by_phase.remove(&oldest);
        }
    }
    let exports = kept.by_phase.entry(phase).or_default();
    exports.extend(wanted.iter().map(|e| (e.clone(), check)));
    exports.retain(|_, read| *read + 1 >= check);
    exports.keys().cloned().collect()
}

/// A batch of this thread's session begins (`phases::Batch`): a check of its own, outside a check under way (a
/// command's `run-policies`).
pub fn batch_begins() {
    if let Some(handle) = BOUND.with(|b| b.borrow().clone()) {
        handle.begin(&mut handle.phase_exports.lock().expect("the session's phase exports"));
    }
}

/// A check of this thread's session, until dropped (`check`): its batches count as one.
pub struct Check(Option<Handle>);

impl Drop for Check {
    fn drop(&mut self) {
        if let Some(handle) = self.0.take() {
            handle.phase_exports.lock().expect("the session's phase exports").checking -= 1;
        }
    }
}

/// A check of this thread's session begins (a `runRr` request, `rr_host::run`): the batches it runs, one an option
/// group, are one check, so a phase's exports its first group's readers read are not forgotten by its third (decision
/// 0729 §4). Nothing outside a session.
pub fn check() -> Check {
    let handle = BOUND.with(|b| b.borrow().clone());
    if let Some(handle) = &handle {
        let mut kept = handle.phase_exports.lock().expect("the session's phase exports");
        handle.begin(&mut kept);
        kept.checking += 1;
    }
    Check(handle)
}

/// The grouping this thread's session keeps for the policy text of digest `key`, where `fresh` takes it (its library
/// files read as they did); `None` outside a session.
pub(in crate::code_rule_dsl) fn kept_grouping(key: &[u8; 32], mut fresh: impl FnMut(&KeptGrouping) -> bool) -> Option<crate::code_rule_dsl::logic::rr::Grouping> {
    let handle = BOUND.with(|b| b.borrow().clone())?;
    let mut kept = handle.groupings.lock().expect("the session's groupings");
    kept.get(key).filter(|k| fresh(k)).map(|(_, grouping)| grouping.clone())
}

/// Keeps `grouping` for the policy text of digest `key` in this thread's session, if any.
pub(in crate::code_rule_dsl) fn keep_grouping(key: [u8; 32], grouping: KeptGrouping) {
    if let Some(handle) = BOUND.with(|b| b.borrow().clone()) {
        handle.groupings.lock().expect("the session's groupings").insert(key, grouping);
    }
}

/// The expanded policy text this thread's session keeps for `path`, validated by `fresh`; `None` outside a session.
pub(in crate::code_rule_dsl) fn kept_policy_text(path: &Path, mut fresh: impl FnMut(&KeptPolicyText) -> bool) -> Option<String> {
    let handle = generation().and_then(|_| BOUND.with(|b| b.borrow().clone()))?;
    let mut kept = handle.policy_texts.lock().expect("the session's policy texts");
    let entry = kept.get(&path.to_path_buf())?.clone();
    drop(kept);
    fresh(&entry).then_some(entry.text)
}

/// Whether `path` has a kept policy text entry in this thread's session (not yet validated against disk).
pub fn has_policy_text(path: &Path) -> bool {
    let Some(handle) = generation().and_then(|_| BOUND.with(|b| b.borrow().clone())) else { return false };
    handle.policy_texts.lock().expect("the session's policy texts").contains(&path.to_path_buf())
}

/// Keeps `kept` for policy `path` in this thread's session.
pub(in crate::code_rule_dsl) fn keep_policy_text(path: PathBuf, kept: KeptPolicyText) {
    if let Some(handle) = generation().and_then(|_| BOUND.with(|b| b.borrow().clone())) {
        handle.policy_texts.lock().expect("the session's policy texts").insert(path, kept);
    }
}

/// The parsed phase-0 seed this thread's session keeps for a program text of digest `key`.
pub(in crate::code_rule_dsl) fn kept_text_seed(key: &[u8; 32]) -> Option<Option<super::phase0::Seed>> {
    let handle = generation().and_then(|_| BOUND.with(|b| b.borrow().clone()))?;
    handle.text_seeds.lock().expect("the session's text seeds").get(key).cloned()
}

/// Keeps `seed` for a program text of digest `key` in this thread's session.
pub(in crate::code_rule_dsl) fn keep_text_seed(key: [u8; 32], seed: Option<super::phase0::Seed>) {
    if let Some(handle) = generation().and_then(|_| BOUND.with(|b| b.borrow().clone())) {
        handle.text_seeds.lock().expect("the session's text seeds").insert(key, seed);
    }
}

/// Whether module `path` at `digest` was already scanned for cross-file component keywords in this session.
pub(in crate::code_rule_dsl) fn kept_component_scan(path: &Path, digest: [u8; 32]) -> Option<bool> {
    let handle = generation().and_then(|_| BOUND.with(|b| b.borrow().clone()))?;
    handle.component_scans.lock().expect("the session's component scans").get(&(path.to_path_buf(), digest)).copied()
}

/// Keeps the component-keyword scan verdict for module `path` at `digest` in this session.
pub(in crate::code_rule_dsl) fn keep_component_scan(path: PathBuf, digest: [u8; 32], uses: bool) {
    if let Some(handle) = generation().and_then(|_| BOUND.with(|b| b.borrow().clone())) {
        handle.component_scans.lock().expect("the session's component scans").insert((path, digest), uses);
    }
}

/// The phase program of file `path` this thread's session keeps, where every file it read reads as it did; `None`
/// outside a session (or in a full run).
pub(super) fn kept_phase(path: &Path) -> Option<PhaseProgram> {
    let handle = generation().and_then(|_| BOUND.with(|b| b.borrow().clone()))?;
    let mut kept = handle.phases.lock().expect("the session's phase programs");
    let (files, program) = kept.get(path)?;
    files.iter().all(|file| crate::code_rule_dsl::logic::rr::LibraryFile::now(&file.path) == *file).then(|| Arc::clone(program))
}

/// Keeps the phase program of file `path`, which read `files`, in this thread's session, if any.
pub(super) fn keep_phase(path: PathBuf, files: Vec<crate::code_rule_dsl::logic::rr::LibraryFile>, program: PhaseProgram) {
    if let Some(handle) = generation().and_then(|_| BOUND.with(|b| b.borrow().clone())) {
        handle.phases.lock().expect("the session's phase programs").insert(path, (files, program));
    }
}

/// Runs `run` as a full run: as a process without a session would, compiling the program and evaluating every file,
/// so its profile shows every step (`logic --full`). The session is left as it was.
pub fn full<T>(run: impl FnOnce() -> T) -> T {
    struct Reset(bool);
    impl Drop for Reset {
        fn drop(&mut self) {
            FULL.with(|f| f.set(self.0));
        }
    }
    let _reset = Reset(FULL.with(|f| f.replace(true)));
    run()
}

/// Takes this session's kept join plans if bound to the thread with generation `generation`.
pub(in crate::code_rule_dsl) fn take_plans(generation: u64) -> Option<crate::code_rule_dsl::logic::plan::SessionPlans> {
    let handle = BOUND.with(|b| b.borrow().as_ref().filter(|h| h.generation == generation).cloned())?;
    handle.plans.lock().expect("the session's kept plans").take()
}

/// Returns kept join plans to this session handle, resetting maps if they grow past `MAX_SESSION_PLANS`.
pub(in crate::code_rule_dsl) fn put_plans(generation: u64, mut plans: crate::code_rule_dsl::logic::plan::SessionPlans) {
    let Some(handle) = BOUND.with(|b| b.borrow().as_ref().filter(|h| h.generation == generation).cloned()) else {
        return;
    };
    if plans.0.len() > MAX_SESSION_PLANS {
        plans.0.clear();
    }
    if plans.1.len() > MAX_SESSION_PLANS {
        plans.1.clear();
    }
    *handle.plans.lock().expect("the session's kept plans") = Some(plans);
}

/// Takes this session's derived-value memo if bound to the thread with generation `generation`.
pub(in crate::code_rule_dsl) fn take_derived(generation: u64) -> Option<crate::code_rule_dsl::logic::derived::Memo> {
    let handle = BOUND.with(|b| b.borrow().as_ref().filter(|h| h.generation == generation).cloned())?;
    handle.derived.lock().expect("the session's derived memo").take()
}

/// Returns a derived-value memo to this session handle for reuse across worker threads.
pub(in crate::code_rule_dsl) fn put_derived(generation: u64, memo: crate::code_rule_dsl::logic::derived::Memo) {
    let Some(handle) = BOUND.with(|b| b.borrow().as_ref().filter(|h| h.generation == generation).cloned()) else {
        return;
    };
    *handle.derived.lock().expect("the session's derived memo") = Some(memo);
}

/// Records a hot-path counter update against the session currently bound to this thread.
#[cfg(any(test, feature = "test-hooks"))]
pub(in crate::code_rule_dsl) fn note_hot_path(f: impl FnOnce(&HotPathCounters)) {
    BOUND.with(|b| {
        if let Some(handle) = b.borrow().as_ref() {
            f(&handle.hot_path);
        }
    });
}

/// The session, held for a run (`None`: none bound to this thread, or a full run). Only this session's runs wait
/// for one another; a run of no session holds nothing.
pub(super) fn current() -> Held {
    // Phase 0's runs (`phase0`) are never a session's, and may run inside one of the session's runs.
    if super::phase0::active() || FULL.with(std::cell::Cell::get) {
        return Held(None);
    }
    let Some(handle) = BOUND.with(|b| b.borrow().clone()) else { return Held(None) };
    // A run holds its session for all of it, so another run of the same session (a job's: the typing programs beside
    // phase 1, decision 0192) waits for it to end. On a pool thread the wait helps the pool (decision 0100 §12):
    // blocked, the thread held the stolen parts of the holder's own parallel work under it, and neither ended.
    let held = if rerail_accel::exec::on_pool() {
        rerail_accel::exec::help_until_as("the session, held by another run", || handle.session.try_lock_arc())
    } else {
        handle.session.lock_arc()
    };
    Held(Some(held))
}

/// The session held for a run.
pub(super) struct Held(Option<parking_lot::ArcMutexGuard<parking_lot::RawMutex, Session>>);

impl Held {
    pub(super) fn as_ref(&self) -> Option<&Session> {
        self.0.as_deref()
    }
    pub(super) fn as_mut(&mut self) -> Option<&mut Session> {
        self.0.as_deref_mut()
    }
}

// Its tests run in the engine's test binary (its facade of this module mounts `session/tests.rs`): they read what the
// engine registers as it loads (the languages, their `.rerail` libraries).

/// An output stack as a run left it: its file's length and modification time, its images, the rows its overlays
/// added or took away since its base, and each relation's rows' hashes as it reads them (`output::Rel::hash`).
#[derive(Clone, Debug)]
pub(super) struct Stack {
    pub len: u64,
    pub modified: std::time::SystemTime,
    pub depth: usize,
    pub deltas: usize,
    pub used: u64,
    pub rels: std::collections::HashMap<String, Arc<Vec<u128>>>,
}

impl Stack {
    /// The stack in `out` as a stat finds it (no image of it known).
    pub fn stat(out: &std::path::Path) -> Option<Stack> {
        let m = std::fs::metadata(out.join(crate::code_rule_dsl::logic::plan::output::FILE)).ok()?;
        let used = STACK_TICK.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Some(Stack { len: m.len(), modified: m.modified().ok()?, depth: 0, deltas: 0, used, rels: Default::default() })
    }
    /// Whether the stack in `out` is as `self` (its file not written since).
    pub fn stands(&self, out: &std::path::Path) -> bool {
        Stack::stat(out).is_some_and(|s| s.len == self.len && s.modified == self.modified)
    }
}

#[cfg(test)]
mod programs_kept_tests {
    use super::ProgramsKept;

    /// Past its bound, what the process keeps per program holds the programs its checks ran first (decision 0786).
    /// Cleared whole past the bound, it held none of a check's programs when the next check came round to them: a
    /// check of more programs than the bound combined, prepared and planned every one of them again.
    #[test]
    fn past_its_bound_the_programs_a_check_ran_first_stay() {
        let mut kept = ProgramsKept::new(3);
        let programs: Vec<[u8; 32]> = (0..5u8).map(|p| [p; 32]).collect();
        for check in 1..=3 {
            for (n, program) in programs.iter().enumerate() {
                if kept.used_in(program, check).is_none() {
                    kept.keep_in(*program, n, check);
                }
            }
        }
        let held: Vec<usize> = programs.iter().filter_map(|p| kept.used_in(p, 3).copied()).collect();
        assert_eq!(held, [0, 1, 2], "the first three, kept from the first check on");
        // A check that runs other programs lets go those no check has used since it began.
        kept.keep_in([9; 32], 9, 4);
        assert_eq!(kept.used_in(&[9; 32], 4), Some(&mut 9));
        assert_eq!(kept.iter().count(), 3);
    }

    #[test]
    fn handle_phase_and_export_caches_stay_bounded() {
        use super::{Handle, keep_phase, phase_exports};
        use std::collections::BTreeSet;
        let dir = std::env::temp_dir().join(format!("rerail-session-bound-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let handle = Handle::open(&dir).unwrap();
        let _bound = handle.bind();
        let prog = std::sync::Arc::new((String::new(), crate::code_rule_dsl::logic::front::Program::default()));
        for i in 0..400usize {
            let mut key = [0u8; 32];
            key[..8].copy_from_slice(&(i as u64).to_le_bytes());
            let _check = super::check();
            let wanted: BTreeSet<String> = ["ex".to_owned()].into_iter().collect();
            let _ = phase_exports(key, &wanted);
            keep_phase(std::path::PathBuf::from(format!("/phase/p{i}.rerail")), Vec::new(), std::sync::Arc::clone(&prog));
        }
        let phases_len = handle.phases.lock().unwrap().len();
        let exports_len = handle.phase_exports.lock().unwrap().by_phase.len();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(phases_len <= 256, "Handle.phases grew unboundedly to {phases_len}");
        assert!(exports_len <= 256, "Handle.phase_exports grew unboundedly to {exports_len}");
    }
}
