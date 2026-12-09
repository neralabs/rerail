//! Repository indexing: the host drives the index of the attached Git worktree one bounded chunk
//! per call (`WorkspaceIndexTask`), restoring completed clean directories and reading the rest.
//!
//! File set: the index evaluates exactly the files the host's walk selects (`walk`), which leaves
//! out what Git ignores only when the host follows `.gitignore`; `.rerailignore` and Rerail's
//! built-in ignores decide only which of them the store may restore.
//!
//! Memory bound: a chunk reads at most `INDEX_BATCH_FILES` files and stops reading once it holds
//! `INDEX_BATCH_BYTES` of source, so it holds less than that plus one file (at most
//! `max_file_bytes`). Its apply publishes the batch and releases every source and tape before the
//! chunk returns, so between chunks the workspace retains per-file results only.

use super::api::{WORKSPACE_BUSY, WorkspaceApplyTask, close_poisoned, cpu_slot};
use super::crossfile::CrossFileScheduler;
use super::global::record_evidence;
use super::ingest::{RepositoryContext, repository_context};
use super::ingest::{Request, WireFile, make_file};
use super::persisted::{candidate_catalog, file_context, restore_complete_results};
use super::storage::StorageContext;
use super::{
    Candidates, REUSE_DIRECTORY_RESULTS, REUSE_LOCAL_RESULTS, WorkspaceState, check_closed,
};
use crate::code_rule_dsl::json::{invalid, json_error};
use crate::code_rule_dsl::language::adapter::{module_path, package_manifests};
use crate::code_rule_dsl::model::FileInput;
use crate::content_store::{
    CandidateCatalogIdentity, DirectoryReuse, HashKey, StoredFile, StoredLocalResult,
    StoredPathObjects,
};
use crate::git_workspace;
use napi::{Env, Result, Task};
use napi_derive::napi;
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

/// Files one index chunk reads at most.
const INDEX_BATCH_FILES: usize = 32;
/// Names submitted to one language classification phase.
const LANGUAGE_BATCH_FILES: usize = 4096;
/// Source bytes after which an index chunk stops reading.
const INDEX_BATCH_BYTES: usize = 1024 * 1024;
/// How much of an oversized unlisted file is checked for a NUL byte (Git's binary test), as it is
/// never read whole.
const BINARY_PREFIX_BYTES: u64 = 8000;

type SourceClassifier = fn(
    &Path,
    &Path,
    Option<crate::content_store::analysis_scope::AnalysisOwner>,
    &[String],
    &git_workspace::snapshot::SourceLanguages,
) -> std::result::Result<HashMap<String, String>, String>;
static SOURCE_CLASSIFIER: OnceLock<SourceClassifier> = OnceLock::new();

pub fn install_source_classifier(classify: SourceClassifier) {
    let _ = SOURCE_CLASSIFIER.set(classify);
}

/// A task's run (decision 0441), from the logic crate above this one, which owns runs and their profile reports.
#[derive(Clone, Copy)]
pub struct TaskRun {
    /// Opens the task's run: the corpus runs inside it (each language batch's) join it. Dropped, it ends.
    pub scope: fn() -> Box<dyn std::any::Any>,
    /// Writes the run's profile report (`logic::profile::report::write`) into a directory, under a header.
    pub report: fn(&Path, &str) -> std::io::Result<()>,
}
/// The registered task run (`TaskRun`): boot's.
pub static TASK_RUN: rerail_registry::Slot<TaskRun> =
    rerail_registry::Slot::new("a workspace index task's run (workspace::index::TASK_RUN)");

#[cfg(any(test, feature = "test-hooks"))]
thread_local! {
    /// Runs inside `plan` on this thread once the scoped files are listed, before the restore.
    static PLAN_GATE: std::cell::RefCell<Option<Box<dyn FnOnce()>>> =
        const { std::cell::RefCell::new(None) };
}

/// Run `gate` inside the next index plan on this thread, before it restores any file.
#[cfg(any(test, feature = "test-hooks"))]
pub fn gate_next_plan(gate: impl FnOnce() + 'static) {
    PLAN_GATE.with(|slot| *slot.borrow_mut() = Some(Box::new(gate)));
}

/// The host's bounds for one repository index; every chunk call carries the same.
#[napi(object)]
pub struct RepositoryIndexOptions {
    /// Scoped files the index covers at most (restored or read); beyond them it is over budget.
    pub max_files: u32,
    /// Source bytes the index reads at most in total; beyond them it is over budget.
    pub max_source_bytes: u32,
    /// A larger source is reported as over its per-file budget and not evaluated.
    pub max_file_bytes: u32,
    /// Directory names never indexed, at any depth below the workspace root.
    pub ignored_directories: Vec<String>,
    /// The file label of each extension the host evaluates (`.py` → `python`, `.md` →
    /// `markdown`), keyed lowercase with its dot; a file with no listed label is indexed as `text`
    /// only for a code rule that reads text (`CompiledCodeRule::reads_text`).
    pub source_languages: HashMap<String, String>,
    /// The file label of each file the host evaluates by its whole name (`.npmignore` → `text`),
    /// keyed lowercase; it wins over `source_languages`.
    pub source_names: Option<HashMap<String, String>>,
    /// Folders below the workspace root, workspace-relative, that are checkouts judged by their
    /// own rules: the walk neither lists nor reads them, and reports the ones it reached. Any
    /// other folder is walked, whether or not it holds a `.git` entry.
    pub nested_checkouts: Vec<String>,
    /// Whether files Git ignores (nested `.gitignore`s, `.git/info/exclude`, `core.excludesFile`;
    /// never a tracked file) are left out of the walk, as the host's own walks leave them out.
    pub follow_gitignore: bool,
    /// Optional source paths in a historical repository scan. A directory selects its descendants.
    pub paths: Option<Vec<String>>,
}

pub struct WorkspaceIndexTask {
    pub(super) state: Arc<Mutex<WorkspaceState>>,
    pub(super) closed: Arc<AtomicBool>,
    /// The workspace's shared object (decision 0442): the task's run is on it.
    pub(super) shared: Arc<crate::code_rule_dsl::logic::profile::Shared>,
    pub options: RepositoryIndexOptions,
}

#[cfg(any(test, feature = "test-hooks"))]
impl WorkspaceIndexTask {
    /// One index call over `state`, with sources above `max_file_bytes` refused and `.git` ignored
    /// as the host ignores it.
    pub fn for_test(
        state: Arc<Mutex<WorkspaceState>>,
        closed: Arc<AtomicBool>,
        max_file_bytes: u32,
    ) -> Self {
        Self {
            state,
            closed,
            // A test's index runs on the tests' shared object.
            shared: crate::code_rule_dsl::logic::profile::default_shared(),
            options: RepositoryIndexOptions {
                max_files: u32::MAX,
                max_source_bytes: u32::MAX,
                max_file_bytes,
                ignored_directories: vec![".git".to_owned()],
                source_languages: [
                    (".py", "python"),
                    (".ts", "typescript"),
                    (".md", "markdown"),
                ]
                .into_iter()
                .map(|(extension, label)| (extension.to_owned(), label.to_owned()))
                .collect(),
                nested_checkouts: Vec::new(),
                source_names: None,
                follow_gitignore: false,
                paths: None,
            },
        }
    }
}

/// The index of one workspace: the scoped files not yet read, and what it has covered so far.
pub(super) struct RepositoryIndex {
    pending: VecDeque<PendingFile>,
    discovered: usize,
    restored: usize,
    reusable_directories: usize,
    read_files: usize,
    read_bytes: u64,
    /// The scoped files or their sources exceeded the host's bounds; the rest is not indexed.
    over_budget: bool,
    /// Directories the plan could not list, reported by the next chunk.
    failures: Vec<Value>,
    /// The host's nested checkouts the walk reached, sorted: each is a separate checkout judged by
    /// its own rules, so this index neither lists nor reads them.
    nested_checkouts: Vec<String>,
    /// The `package.json` files read so far, by directory.
    manifests: Box<dyn RepositoryContext>,
}

struct PendingFile {
    repository_path: String,
    path: String,
    language: String,
    /// The host lists no language for the file: it is read as `text` for a code rule that reads
    /// text, and dropped without a failure where it turns out binary.
    unlisted: bool,
}

/// The clean trees under the workspace root, keyed by their workspace-relative prefix. A tree's
/// markers cover what its files' context reads outside it: the Python package markers of its
/// ancestors, and the `package.json` its ECMA files inherit from above it.
pub(super) fn reusable_directories(
    repository: &git_workspace::GitWorkspace,
    repository_prefix: &str,
    manifests: &mut dyn RepositoryContext,
) -> Vec<DirectoryReuse> {
    let root = repository_prefix.trim_end_matches('/');
    repository
        .clean_trees()
        .into_iter()
        .filter_map(|(prefix, tree)| {
            let logical_prefix = if root.is_empty() {
                prefix.clone()
            } else if prefix == root {
                String::new()
            } else {
                prefix.strip_prefix(repository_prefix)?.to_owned()
            };
            let mut marker_bytes = b"rerail-package-markers-v1\0".to_vec();
            let mut ancestor = std::path::PathBuf::new();
            let package_marker = |directory: &std::path::Path| {
                let marker = repository.worktree_root.join(directory).join("__init__.py");
                if repository.snapshot.is_some() {
                    git_workspace::snapshot::is_file(marker)
                } else {
                    marker.exists()
                }
            };
            marker_bytes.push(u8::from(package_marker(std::path::Path::new(""))));
            for component in std::path::Path::new(&prefix).components() {
                ancestor.push(component);
                marker_bytes.extend_from_slice(ancestor.to_string_lossy().as_bytes());
                marker_bytes.push(0);
                marker_bytes.push(u8::from(package_marker(&ancestor)));
            }
            // A file directly in the tree inherits the manifest at or above it.
            let inherited = manifests.of_directory(&repository.worktree_root.join(&prefix));
            marker_bytes.extend_from_slice(b"\0package\0");
            if let Some(manifest) = inherited {
                marker_bytes.extend_from_slice(manifest.digest());
            }
            Some(DirectoryReuse {
                prefix: logical_prefix,
                tree,
                package_markers: HashKey::sha256(&marker_bytes),
            })
        })
        .collect()
}

/// The module a host would send for a repository file: derived from the package markers in the
/// same worktree the source is read from, so repository and host ingestion agree.
pub fn repository_module(
    repository: &git_workspace::GitWorkspace,
    repository_path: &str,
    language: &str,
) -> Option<Value> {
    module_path(language, &repository.worktree_root.join(repository_path))
}

/// The package a host would send for a repository file: the nearest `package.json` in the same
/// worktree of a file whose family reads one (`package_manifests`), below the workspace root
/// `manifests` reads.
pub fn repository_package(
    manifests: &mut dyn RepositoryContext,
    repository: &git_workspace::GitWorkspace,
    repository_path: &str,
    language: &str,
) -> Option<crate::code_rule_dsl::language::FileManifest> {
    package_manifests(language)
        .then(|| manifests.of_file(&repository.worktree_root.join(repository_path)))
        .flatten()
}

/// A file a restore may take from the store.
struct RestoreCandidate<'a> {
    /// Its pending entry.
    file: &'a PendingFile,
    /// Its evaluation input.
    input: FileInput,
    /// The stored source its blob alias names.
    stored: &'a StoredPathObjects,
    /// The blob's length.
    length: u64,
    /// The key of its stored results.
    key: (HashKey, HashKey),
}

/// Stored results by the key a candidate names (`RestoreCandidate`).
type StoredResults = HashMap<(HashKey, HashKey), Arc<Vec<StoredLocalResult>>>;

/// A candidate verified for a restore: its input, its stored source and its stored results.
type VerifiedRestore<'a> = (
    FileInput,
    &'a StoredPathObjects,
    &'a Arc<Vec<StoredLocalResult>>,
);

/// The blob alias of each accepted file in a reusable directory that discovery found clean.
fn clean_aliases(
    repository: &git_workspace::GitWorkspace,
    accepted: &[PendingFile],
    reusable_prefixes: &HashSet<String>,
) -> Vec<(String, HashKey)> {
    accepted
        .iter()
        .filter(|file| path_in_prefixes(&file.path, reusable_prefixes))
        .filter_map(|file| {
            repository
                .clean_source_alias(&file.repository_path)
                .map(|alias| (file.path.clone(), alias))
        })
        .collect()
}

/// Each accepted file the store holds a source for, with its evaluation input and the key of its
/// stored results.
fn restore_candidates<'a>(
    repository: &git_workspace::GitWorkspace,
    accepted: &'a [PendingFile],
    stored_paths: &'a HashMap<String, (StoredPathObjects, u64)>,
    manifests: &mut dyn RepositoryContext,
) -> Result<Vec<RestoreCandidate<'a>>> {
    let mut prepared = Vec::with_capacity(stored_paths.len());
    for file in accepted {
        let Some((stored, length)) = stored_paths.get(&file.path) else {
            continue;
        };
        let module = repository_module(repository, &file.repository_path, &file.language);
        let package =
            repository_package(manifests, repository, &file.repository_path, &file.language);
        let input = FileInput::new(
            file.path.clone(),
            file.language.clone(),
            Arc::new(String::new().into()),
            module.as_ref(),
            package,
            &file.path,
        )?;
        let key = (stored.source_hash, file_context(&input));
        prepared.push(RestoreCandidate {
            file,
            input,
            stored,
            length: *length,
            key,
        });
    }
    Ok(prepared)
}

/// The candidates whose stored results cover the catalog and whose worktree file holds the blob's
/// bytes now.
fn holding_blob_bytes<'a>(
    repository: &git_workspace::GitWorkspace,
    prepared: Vec<RestoreCandidate<'a>>,
    result_manifest: &'a StoredResults,
    checked_sources: Option<&HashMap<String, HashKey>>,
) -> Vec<VerifiedRestore<'a>> {
    // Discovery found these files clean at scan start, but a file may change after it, and a
    // checkout conversion keeps a file clean in Git while its bytes differ from the blob's
    // (whose stored source and results another worktree may have published). Restore only a
    // file that holds the blob's bytes now; verify before taking the workspace lock, since a
    // changed stat costs a hash.
    prepared
        .into_iter()
        .filter_map(|candidate| {
            let results = result_manifest.get(&candidate.key)?;
            // A snapshot's checked sources answer for the files it holds; without them, a snapshot's file is read and hashed.
            let path = &candidate.file.repository_path;
            let verified = match checked_sources {
                Some(sources) => sources.get(path) == Some(&candidate.stored.source_hash),
                None if repository.snapshot.is_some() => repository
                    .read_source(path, candidate.length)
                    .is_ok_and(|bytes| HashKey::sha256(&bytes) == candidate.stored.source_hash),
                None => repository.holds_blob_bytes(path, candidate.length),
            };
            verified.then_some((candidate.input, candidate.stored, results))
        })
        .collect()
}

fn restore_prepared_file(
    state: &mut WorkspaceState,
    input: FileInput,
    stored: StoredPathObjects,
    persisted: &[crate::content_store::StoredLocalResult],
) -> Result<bool> {
    // A `calls` closure reads each Python file's call summary, which only a job records.
    if CrossFileScheduler::needs_job(state, &input) {
        return Ok(false);
    }
    let path = input.path.clone();
    let code_rules = state.code_rules.clone();
    let mut file = make_file(
        input,
        state.revision.max(1),
        &code_rules,
        &mut state.candidate_sets,
    );
    let Some(restored) = restore_complete_results(&mut file, &state.code_rules, persisted) else {
        return Ok(false);
    };
    file.source_digest = stored
        .source_hash
        .sha256_bytes()
        .ok_or_else(|| invalid("stored source canonical hash is not SHA-256"))?;
    file.stored = Some(StoredFile {
        source: stored.objects.source,
        tape: None,
    });
    file.restored_local_results = restored.len();
    file.restored_result_ids = restored;
    file.candidates = Arc::new(Candidates::default());
    record_evidence(state, &path, &file);
    state.insert_file(path, file);
    Ok(true)
}

fn path_in_prefixes(path: &str, prefixes: &HashSet<String>) -> bool {
    if prefixes.contains("") {
        return true;
    }
    let mut end = path.len();
    while let Some(index) = path[..end].rfind('/') {
        if prefixes.contains(&path[..index]) {
            return true;
        }
        end = index;
    }
    false
}

/// A source the walk refuses as a symlink is not a file of the workspace, as for the host's walk.
#[cfg(unix)]
fn is_symlink(error: &std::io::Error) -> bool {
    error.raw_os_error() == Some(libc::ELOOP)
}

#[cfg(not(unix))]
fn is_symlink(_error: &std::io::Error) -> bool {
    false
}

fn read_failure(path: &str, code: &str, message: &str) -> Value {
    json!({ "path": path, "code": code, "message": message })
}

impl WorkspaceIndexTask {
    fn lock(&self) -> Result<MutexGuard<'_, WorkspaceState>> {
        self.state.lock().map_err(|error| {
            close_poisoned(error.into_inner(), &self.state, &self.closed, &self.shared)
        })
    }

    fn source_languages(&self) -> git_workspace::snapshot::SourceLanguages {
        git_workspace::snapshot::SourceLanguages {
            suffixes: self
                .options
                .source_languages
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
            names: self
                .options
                .source_names
                .iter()
                .flatten()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
        }
    }

    /// The workspace's scoped sources as the host's walk selects them: every regular file below
    /// the workspace root with a host source language and a code-rule scope, or with no listed
    /// language (read as `text`), a name unlike a secret's (`secret(path)`: the storage's
    /// `withholds`, the host's `sensitiveByName`) and the scope of a code rule that reads text;
    /// outside the host's ignored directories, outside what Git ignores when the host follows
    /// `.gitignore` (a path whose ignore files cannot be read is kept and reported), and never
    /// through a symlink, sorted by path. `scoped(path, text)` is whether a code rule's scope
    /// holds `path`, with `text` one of the code rules that read text. `.rerailignore` and
    /// Rerail's built-in ignores play no part here; they decide only which of these files the
    /// store may restore. Directories it cannot list become read failures. A directory the host
    /// names as a nested checkout is not descended into, only reported. Also returns whether the
    /// files exceed `max_files`, in which case it stops listing.
    fn walk(
        &self,
        storage: &StorageContext,
        repository: &git_workspace::GitWorkspace,
        prefix: &str,
        scoped: impl Fn(&str, bool) -> bool,
        secret: impl Fn(&str) -> bool,
        failures: &mut Vec<Value>,
    ) -> Result<(Vec<PendingFile>, Vec<String>, bool)> {
        let ignored = self
            .options
            .ignored_directories
            .iter()
            .map(String::as_str)
            .collect::<HashSet<_>>();
        let registry = self.source_languages();
        let snapshot = repository
            .snapshot
            .as_deref()
            .filter(|snapshot| snapshot.uses_source_languages(&registry));
        let owner = self
            .lock()?
            .pending_analysis
            .as_ref()
            .map(|(owner, _)| owner.clone());
        let max_files = self.options.max_files as usize;
        let batch_size = max_files.saturating_add(1).clamp(1, LANGUAGE_BATCH_FILES);
        let mut pending = Vec::new();
        let mut git_ignore = if repository.snapshot.is_none() && self.options.follow_gitignore {
            // Under the Git read time limit, as every engine open of a repository.
            let root = repository.worktree_root.clone();
            crate::git_access::pool::run(
                "opening Git's ignore rules",
                &repository.worktree_root,
                crate::git_access::pool::GIT_READ_TIME_LIMIT,
                move || crate::git_ignore::GitIgnore::open(&root),
            )
            .map_err(|error| invalid(error.message))?
            .map_err(invalid)?
        } else {
            None
        };
        let append = |pending: &mut Vec<String>,
                      files: &mut Vec<PendingFile>,
                      git_ignore: &mut Option<crate::git_ignore::GitIgnore>,
                      failures: &mut Vec<Value>|
         -> Result<bool> {
            if let Some(matcher) = git_ignore {
                pending.retain(
                    |path| match matcher.ignored(&format!("{prefix}{path}"), false) {
                        Ok(ignored) => !ignored,
                        Err(message) => {
                            failures.push(read_failure(path, "source-incomplete", &message));
                            true
                        }
                    },
                );
            }
            if pending.is_empty() {
                return Ok(false);
            }
            let mut labels = if let Some(snapshot) = snapshot {
                pending
                    .iter()
                    .filter_map(|path| {
                        Some((
                            path.clone(),
                            snapshot.host_language(&format!("{prefix}{path}"))??,
                        ))
                    })
                    .collect()
            } else {
                let classify = SOURCE_CLASSIFIER
                    .get()
                    .ok_or_else(|| invalid("source language classifier is unavailable"))?;
                let (private, public): (Vec<_>, Vec<_>) =
                    pending.iter().cloned().partition(|path| secret(path));
                let classify_store = if storage.store.is_ephemeral() {
                    Path::new(":memory:")
                } else {
                    storage.store.database_path()
                };
                let mut labels = classify(
                    &repository.worktree_root,
                    classify_store,
                    owner.clone(),
                    &public,
                    &registry,
                )
                .map_err(invalid)?;
                if !private.is_empty() {
                    labels.extend(
                        classify(
                            &repository.worktree_root,
                            Path::new(":memory:"),
                            None,
                            &private,
                            &registry,
                        )
                        .map_err(invalid)?,
                    );
                }
                labels
            };
            for path in pending.drain(..) {
                let (language, unlisted) = match labels.remove(&path) {
                    Some(language) if scoped(&path, false) => (language, false),
                    None if !secret(&path) && scoped(&path, true) => ("text".to_owned(), true),
                    _ => continue,
                };
                let repository_path = format!("{prefix}{path}");
                if files.len() == max_files {
                    return Ok(true);
                }
                files.push(PendingFile {
                    repository_path,
                    path,
                    language,
                    unlisted,
                });
            }
            Ok(false)
        };
        if repository.snapshot.is_some() {
            let mut files = Vec::new();
            for entry in &repository.base_files {
                check_closed(&self.closed)?;
                let Some(path) = entry.path.strip_prefix(prefix) else {
                    continue;
                };
                if path
                    .rsplit_once('/')
                    .is_some_and(|(parent, _)| parent.split('/').any(|part| ignored.contains(part)))
                {
                    continue;
                }
                if self.options.paths.as_ref().is_some_and(|paths| {
                    !paths.iter().any(|selected| {
                        selected.is_empty()
                            || path == selected
                            || path
                                .strip_prefix(selected)
                                .is_some_and(|rest| rest.starts_with('/'))
                    })
                }) {
                    continue;
                }
                if !scoped(path, false) && !scoped(path, true) {
                    continue;
                }
                pending.push(path.to_owned());
                if pending.len() == batch_size
                    && append(&mut pending, &mut files, &mut git_ignore, failures)?
                {
                    return Ok((files, Vec::new(), true));
                }
            }
            let over_budget = append(&mut pending, &mut files, &mut git_ignore, failures)?;
            return Ok((files, Vec::new(), over_budget));
        }
        let pruned = self
            .options
            .nested_checkouts
            .iter()
            .map(String::as_str)
            .collect::<HashSet<_>>();
        let mut files = Vec::new();
        let mut nested_checkouts = BTreeSet::new();
        let mut over_budget = false;
        let mut directories = vec![(repository.worktree_root.join(prefix), String::new())];
        'walk: while let Some((directory, relative)) = directories.pop() {
            check_closed(&self.closed)?;
            let entries = match std::fs::read_dir(&directory) {
                Ok(entries) => entries,
                Err(error) => {
                    failures.push(read_failure(
                        &relative,
                        "source-incomplete",
                        &format!("cannot read workspace directory: {error}"),
                    ));
                    continue;
                }
            };
            for entry in entries {
                let entry = entry.and_then(|entry| entry.file_type().map(|kind| (entry, kind)));
                let (entry, kind) = match entry {
                    Ok(entry) => entry,
                    Err(error) => {
                        failures.push(read_failure(
                            &relative,
                            "source-incomplete",
                            &format!("cannot read workspace directory: {error}"),
                        ));
                        continue;
                    }
                };
                let name = entry.file_name();
                let path = match relative.as_str() {
                    "" => name.to_string_lossy().into_owned(),
                    relative => format!("{relative}/{}", name.to_string_lossy()),
                };
                if !(kind.is_dir() || kind.is_file())
                    || (kind.is_dir() && ignored.contains(name.to_string_lossy().as_ref()))
                {
                    continue;
                }
                if kind.is_file() && !scoped(&path, false) && !scoped(&path, true) {
                    continue;
                }
                if name.to_str().is_none() {
                    // The host's walk cannot open a path it decoded lossily either.
                    failures.push(read_failure(
                        &path,
                        "source-incomplete",
                        "workspace path is not valid UTF-8",
                    ));
                    continue;
                }
                if kind.is_file() {
                    pending.push(path);
                    if pending.len() == batch_size
                        && append(&mut pending, &mut files, &mut git_ignore, failures)?
                    {
                        over_budget = true;
                        break 'walk;
                    }
                    continue;
                }
                if pruned.contains(path.as_str()) {
                    // A nested checkout follows its own repository's ignores, not this one's.
                    nested_checkouts.insert(path);
                    continue;
                }
                if let Some(git_ignore) = git_ignore.as_mut() {
                    match git_ignore.ignored(&format!("{prefix}{path}"), true) {
                        Ok(true) => continue,
                        Ok(false) => {}
                        // Walked as if not ignored: an unreadable `.gitignore` never hides files.
                        Err(message) => {
                            failures.push(read_failure(&path, "source-incomplete", &message))
                        }
                    }
                }
                directories.push((entry.path(), path));
            }
        }
        over_budget |= append(&mut pending, &mut files, &mut git_ignore, failures)?;
        files.sort_unstable_by(|left, right| left.path.cmp(&right.path));
        Ok((files, nested_checkouts.into_iter().collect(), over_budget))
    }

    /// The scoped files under the workspace root, with every completed clean directory restored
    /// from the store; the rest is left for the chunks to read. Planning reads the store and
    /// inserts restored files into this scan's own workspace; it evaluates nothing, so it runs
    /// without the CPU slot and interactive applies proceed meanwhile.
    fn plan(
        &self,
        storage: &StorageContext,
        repository: &git_workspace::GitWorkspace,
    ) -> Result<RepositoryIndex> {
        let code_rules = self.lock()?.code_rules.clone();
        let prefix = storage.repository_prefix.as_str();
        let mut failures = Vec::new();
        let (accepted, nested_checkouts, over_budget) = self.walk(
            storage,
            repository,
            prefix,
            |path, text| {
                code_rules.iter().any(|code_rule| {
                    (!text || code_rule.reads_text()) && code_rule.scope.matches(path)
                })
            },
            |path| storage.withholds(path),
            &mut failures,
        )?;
        let mut manifests = repository_context(
            repository.worktree_root.join(prefix),
            code_rules
                .iter()
                .any(|code_rule| code_rule.reads_server_graph()),
        );
        let directories = reusable_directories(repository, prefix, &mut *manifests);
        let catalog = candidate_catalog(&code_rules)?;
        let reusable_prefixes = if REUSE_DIRECTORY_RESULTS {
            storage
                .store
                .reusable_directory_prefixes(catalog, &directories)
                .map_err(|error| invalid(error.to_string()))?
        } else {
            HashSet::new()
        };
        #[cfg(any(test, feature = "test-hooks"))]
        if let Some(gate) = PLAN_GATE.with(|slot| slot.borrow_mut().take()) {
            gate();
        }
        let restored = if REUSE_LOCAL_RESULTS {
            self.restore(
                storage,
                repository,
                &accepted,
                &reusable_prefixes,
                catalog,
                &mut *manifests,
            )?
        } else {
            HashSet::new()
        };
        let discovered = accepted.len();
        Ok(RepositoryIndex {
            pending: accepted
                .into_iter()
                .filter(|file| !restored.contains(&file.path))
                .collect(),
            discovered,
            restored: restored.len(),
            reusable_directories: reusable_prefixes.len(),
            read_files: 0,
            read_bytes: 0,
            over_budget,
            failures,
            nested_checkouts,
            manifests,
        })
    }

    /// Restore every file of a completed directory that is clean in Git, still holds its committed
    /// blob's bytes, and whose stored results cover all its clauses; returns the restored paths.
    fn restore(
        &self,
        storage: &StorageContext,
        repository: &git_workspace::GitWorkspace,
        accepted: &[PendingFile],
        reusable_prefixes: &HashSet<String>,
        catalog: CandidateCatalogIdentity,
        manifests: &mut dyn RepositoryContext,
    ) -> Result<HashSet<String>> {
        let aliases = clean_aliases(repository, accepted, reusable_prefixes);
        if aliases.is_empty() {
            return Ok(HashSet::new());
        }
        let stored_paths = storage
            .store
            .stored_sources_by_alias(&aliases)
            .map_err(|error| invalid(error.to_string()))?;
        let prepared = restore_candidates(repository, accepted, &stored_paths, manifests)?;
        let keys = prepared
            .iter()
            .map(|candidate| candidate.key)
            .collect::<Vec<_>>();
        let result_manifest = storage
            .store
            .workspace_results(&keys, catalog)
            .map_err(|error| invalid(error.to_string()))?;
        let owner = self
            .lock()?
            .pending_analysis
            .as_ref()
            .map(|(owner, _)| owner.clone());
        let checked_sources = repository.snapshot.as_ref().and_then(|snapshot| {
            let paths = prepared
                .iter()
                .filter(|candidate| result_manifest.contains_key(&candidate.key))
                .map(|candidate| candidate.file.repository_path.clone())
                .collect::<Vec<_>>();
            snapshot
                .checked_sources(storage.store.database_path(), &paths, owner.as_ref())
                .ok()
        });
        let verified = holding_blob_bytes(
            repository,
            prepared,
            &result_manifest,
            checked_sources.as_ref(),
        );
        let mut state = self.lock()?;
        let mut restored = HashSet::new();
        let mut retained = Vec::new();
        for (input, stored, results) in verified {
            let path = input.path.clone();
            let grammar =
                crate::code_rule_dsl::eval::file_language(&input).map(super::persisted::grammar_id);
            if restore_prepared_file(&mut state, input, stored.clone(), results)? {
                if !storage.withholds(&path) {
                    retained.push((path.clone(), stored.source_hash, grammar));
                }
                restored.insert(path);
            }
        }
        let owner = state
            .pending_analysis
            .as_ref()
            .map(|(owner, _)| owner.clone());
        drop(state);
        let entries: Vec<_> = retained
            .iter()
            .map(|(path, hash, grammar)| (path.as_str(), *hash, *grammar))
            .collect();
        if let Err(error) = storage.store.retain_snapshot_files(
            storage.snapshot_id,
            &entries,
            super::persisted::grammar_version(),
            i64::from(crate::code_rule_dsl::tape::formats::stored_version()),
        ) {
            let message = format!("Cannot retain restored snapshot files. {error}");
            if !owner.is_some_and(|owner| owner.warn(message.clone())) {
                return Err(invalid(message));
            }
        }
        Ok(restored)
    }

    /// Read the next batch of pending sources; unreadable ones become read failures.
    fn read_batch(
        &self,
        repository: &git_workspace::GitWorkspace,
        index: &mut RepositoryIndex,
        failures: &mut Vec<Value>,
    ) -> Result<Vec<WireFile>> {
        let max_file_bytes = u64::from(self.options.max_file_bytes);
        let max_source_bytes = u64::from(self.options.max_source_bytes);
        let mut batch = Vec::new();
        let mut batch_bytes = 0_usize;
        while batch.len() < INDEX_BATCH_FILES && batch_bytes < INDEX_BATCH_BYTES {
            let Some(file) = index.pending.pop_front() else {
                break;
            };
            check_closed(&self.closed)?;
            let bytes = match repository.read_source(&file.repository_path, max_file_bytes) {
                Ok(bytes) => bytes,
                Err(error) if error.kind() == std::io::ErrorKind::FileTooLarge => {
                    // An oversized file the host lists no language for is binary, and dropped like
                    // one in budget, where its first bytes hold a NUL.
                    if file.unlisted {
                        match repository
                            .read_source_prefix(&file.repository_path, BINARY_PREFIX_BYTES)
                        {
                            Ok(prefix) if prefix.contains(&0) => continue,
                            Ok(_) => {}
                            Err(error) => {
                                failures.push(read_failure(
                                    &file.path,
                                    "source-incomplete",
                                    &format!("cannot read workspace source: {error}"),
                                ));
                                continue;
                            }
                        }
                    }
                    failures.push(read_failure(
                        &file.path,
                        "budget-exceeded",
                        "Source exceeds the per-file byte budget",
                    ));
                    continue;
                }
                Err(error) if is_symlink(&error) => continue,
                Err(error) => {
                    failures.push(read_failure(
                        &file.path,
                        "source-incomplete",
                        &format!("cannot read workspace source: {error}"),
                    ));
                    continue;
                }
            };
            if bytes.contains(&0) {
                // A file the host lists no language for is text only where it holds no NUL.
                if !file.unlisted {
                    failures.push(read_failure(
                        &file.path,
                        "source-incomplete",
                        "Binary source cannot be evaluated",
                    ));
                }
                continue;
            }
            let length = bytes.len() as u64;
            if index.read_bytes + length > max_source_bytes {
                index.over_budget = true;
                index.pending.clear();
                break;
            }
            index.read_files += 1;
            index.read_bytes += length;
            batch_bytes += bytes.len();
            // As the host decodes a file it reads: invalid UTF-8 becomes replacement characters.
            let source = String::from_utf8(bytes)
                .unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned());
            let module = repository_module(repository, &file.repository_path, &file.language);
            let package = repository_package(
                &mut *index.manifests,
                repository,
                &file.repository_path,
                &file.language,
            );
            batch.push(WireFile {
                path: file.path,
                language: file.language,
                source,
                module,
                package,
            });
        }
        Ok(batch)
    }

    /// The workspace's storage and Git repository, and the index a previous chunk left, taken
    /// from the state.
    fn take_repository_index(
        &self,
    ) -> Result<(
        StorageContext,
        Arc<git_workspace::GitWorkspace>,
        Option<RepositoryIndex>,
    )> {
        let (storage, index) = {
            let mut state = self.lock()?;
            let storage = state
                .storage
                .clone()
                .ok_or_else(|| invalid("repository indexing requires storage"))?;
            (storage, state.repository_index.take())
        };
        let repository = storage
            .repository
            .clone()
            .ok_or_else(|| invalid("repository indexing requires Git discovery"))?;
        Ok((storage, repository, index))
    }

    /// Reads the next batch and applies it under the CPU slot, then reports the chunk. Without the
    /// slot the chunk keeps its index and reports busy, so the host retries.
    fn index_batch(
        &self,
        repository: &git_workspace::GitWorkspace,
        mut index: RepositoryIndex,
    ) -> Result<String> {
        let Some(_slot) = cpu_slot().take(&self.closed) else {
            self.lock()?.repository_index = Some(index);
            return Err(invalid(WORKSPACE_BUSY));
        };
        // Upkeep yields to the batch (decision 0190 §8).
        let _run = rerail_accel::upkeep::run_begins(&[]);
        let mut failures = std::mem::take(&mut index.failures);
        let batch = self.read_batch(repository, &mut index, &mut failures)?;
        let evaluation = self.apply_batch(batch)?;
        let mut state = self.lock()?;
        check_closed(&self.closed)?;
        let done = index.pending.is_empty();
        let response = json!({
            "revision": state.revision,
            "done": done,
            "overBudget": done && index.over_budget,
            "evaluation": evaluation,
            "failures": failures,
            "discoveredFiles": index.discovered,
            "restoredFiles": index.restored,
            "readFiles": index.read_files,
            "readBytes": index.read_bytes,
            "reusableDirectories": index.reusable_directories,
            "nestedCheckouts": index.nested_checkouts,
        });
        state.repository_index = Some(index);
        serde_json::to_string(&response).map_err(json_error)
    }

    /// Applies `batch` with global clauses deferred and returns its evaluation; `null` for an
    /// empty batch.
    fn apply_batch(&self, batch: Vec<WireFile>) -> Result<Value> {
        Ok(if batch.is_empty() {
            Value::Null
        } else {
            let revision = self.lock()?.revision.saturating_add(1);
            let mut apply = WorkspaceApplyTask {
                state: Arc::clone(&self.state),
                closed: Arc::clone(&self.closed),
                shared: Arc::clone(&self.shared),
                request_json: String::new(),
                request_buffer: None,
                request_direct: Some(Request {
                    revision,
                    files: batch,
                    removed: Vec::new(),
                    defer_global: true,
                    quiet: false,
                    carry_replaced: false,
                }),
            };
            let mut output: Value =
                serde_json::from_str(&apply.apply_with_slot()?.text).map_err(json_error)?;
            output["evaluation"].take()
        })
    }
}

impl Task for WorkspaceIndexTask {
    type Output = String;
    type JsValue = String;

    /// One chunk: plan on the first call, then read one batch and apply it with global clauses
    /// deferred (the host's closing apply evaluates them). Only the read and apply hold the CPU
    /// slot: an interactive apply waits for one batch at most, and if it holds the slot the
    /// chunk keeps its plan and reports busy, so the host retries.
    fn compute(&mut self) -> Result<String> {
        crate::panic_boundary::contain_panic(std::any::type_name::<Self>(), || {
            // The task's run, on the workspace's shared object (decision 0442).
            let _in_run = crate::code_rule_dsl::logic::profile::within(Arc::clone(&self.shared));
            // The chunk is one run (decision 0441): its walk's language batches (a corpus run each) and the batch it reads
            // join it. Its profile is one (0442), written once at the chunk's end, not by each batch over the last.
            let _run = TASK_RUN.try_get().map(|run| (run.scope)());
            use crate::code_rule_dsl::logic::profile;
            let profiled = if profile::on() {
                profile::hold_records()
            } else {
                None
            };
            if profiled.is_some() {
                profile::reset();
            }
            check_closed(&self.closed)?;
            let (storage, repository, index) = self.take_repository_index()?;
            let planned = index.is_none();
            let index = match index {
                Some(index) => index,
                None => self.plan(&storage, &repository)?,
            };
            let output = self.index_batch(&repository, index)?;
            if profiled.is_some()
                && let Some(dir) = profile::directory()
                && let Some(run) = TASK_RUN.try_get()
            {
                let header = format!(
                    "Profile of a workspace index chunk{}\n",
                    if planned {
                        ": its walk planned, the language of each file it lists decided, and its first batch read"
                    } else {
                        ": one batch read"
                    }
                );
                (run.report)(&dir, &header).map_err(|e| invalid(format!("profile: {e}")))?;
            }
            Ok(output)
        })
    }

    fn resolve(&mut self, _env: Env, output: String) -> Result<String> {
        check_closed(&self.closed)?;
        Ok(output)
    }
}
