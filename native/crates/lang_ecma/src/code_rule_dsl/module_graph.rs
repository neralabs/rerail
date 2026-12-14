//! Next.js's App Router server module graph (`file.package.serverGraph`): the modules of a
//! package that depends on `next` which Next bundles as Server Components. A server graph starts
//! at the App Router's server file conventions (`page`, `layout`, `template`, `default`, `loading`,
//! `not-found`, `forbidden`, `unauthorized`, `global-not-found`, `route` and the metadata image and
//! route files) under `app/` or `src/app/`, outside private `_` folders. It follows each module's
//! static imports, `export … from`, `import()` and `require()` of a string literal, and stops at a
//! module whose directive prologue holds `"use client"`: that module and what only it imports are
//! client code. Specifiers resolve as Next resolves them in the package: relative paths, then the
//! package's `tsconfig.json` (else `jsconfig.json`) `paths` and `baseUrl`, following relative
//! `extends`; a module of another package (a bare specifier, a file below a nested
//! `package.json`) is no edge.
//!
//! Every ingestion path builds the graph from the same reading (`summarize`, `Config::read`,
//! `server_graph`): file sets (snapshots, editors, workspaces without host facts) from their own
//! entries, hosts and the native repository index from the package on disk (`on_disk`).

use crate::code_rule_dsl::tree::Tree;
use ast_grep_core::{Doc, Node};
use ast_grep_language::LanguageExt;
use indexmap::IndexSet;
use parking_lot::Mutex;
use regex::Regex;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};
use std::time::{Duration, SystemTime};

use crate::code_rule_dsl::language::adapter::package_manifests;
use crate::code_rule_dsl::language::{dialect_by_label, label_of_path};

/// The package a manifest's `dependsOn` must name for its files to have a server graph.
pub(crate) const NEXT: &str = "next";

/// A package with more source files than this on disk gets no server graph: neither membership
/// holds for its files.
pub const MAX_GRAPH_FILES: usize = 20_000;
/// A package whose sources read on disk total more bytes than this gets no server graph, as past
/// `MAX_GRAPH_FILES`: the host's audit budget (`AUDIT_MAX_SOURCE_BYTES`).
pub const MAX_GRAPH_BYTES: u64 = 512 * 1024 * 1024;
/// A package whose disk walk lists more entries than this (files and folders, those it skips
/// included) gets no server graph, as past `MAX_GRAPH_FILES`: the host's audit bound
/// (`AUDIT_MAX_FILES`).
pub const MAX_GRAPH_ENTRIES: usize = 100_000;
/// A source larger than this is not read for imports; it imports nothing.
pub const MAX_SOURCE_BYTES: u64 = 1024 * 1024;
/// How many `extends` a configuration chain follows.
pub const MAX_EXTENDS: usize = 8;
/// How many entries of one configuration's `extends` array are followed, the first ones; later
/// ones are not read.
const MAX_EXTENDS_ENTRIES: usize = 16;
/// How many `paths` patterns a configuration maps, the first by pattern text (the order
/// `serde_json` keeps an object's keys in); later ones map nothing.
pub const MAX_PATHS_PATTERNS: usize = 64;
/// How many targets of one `paths` pattern are tried; later ones are not.
pub const MAX_PATHS_TARGETS: usize = 16;
/// The extensions an import resolves to, in Next's (webpack's) order.
const EXTENSIONS: [&str; 8] = [".tsx", ".ts", ".jsx", ".js", ".mjs", ".cjs", ".mts", ".cts"];

/// The App Router's server file conventions, relative to the package's folder.
static SERVER_ENTRY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:src/)?app/(?:[^/_][^/]*/)*(?:page|layout|template|default|loading|not-found|forbidden|unauthorized|global-not-found|route|icon|apple-icon|opengraph-image|twitter-image|sitemap|robots|manifest)\.(?:tsx|ts|jsx|js)$",
    )
    .expect("the server entry pattern compiles")
});

/// What the graph reads of one module: whether its directive prologue holds `"use client"`,
/// and the specifiers it imports, each once, in source order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub client: bool,
    pub specifiers: Vec<String>,
}

#[cfg(any(test, feature = "test-hooks"))]
thread_local! {
    /// ECMA sources `summarize` parsed on this thread.
    pub static SUMMARIES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Server graph over the selected Git tree, with the same file and byte bounds as the disk walk.
fn snapshot_graph(directory: &Path, folder: &str, config: &Config) -> Option<BTreeSet<String>> {
    use crate::git_workspace::snapshot;
    let mut pending = vec![String::new()];
    let mut files = BTreeMap::new();
    let mut entries = MAX_GRAPH_ENTRIES;
    let mut budget = MAX_GRAPH_BYTES;
    while let Some(prefix) = pending.pop() {
        let listing = snapshot::listing(directory.join(&prefix)).ok()?;
        entries = entries.checked_sub(listing.len())?;
        for (name, is_directory) in listing {
            let relative = join(&prefix, &name);
            let file = directory.join(&relative);
            if is_directory {
                if !skipped_folder(&name) && !snapshot::is_file(file.join("package.json")) {
                    pending.push(relative);
                }
                continue;
            }
            if !is_source(&relative) || name.starts_with('.') {
                continue;
            }
            let source = match snapshot::read_bounded(&file, MAX_SOURCE_BYTES) {
                Ok(bytes) => {
                    budget = budget.checked_sub(bytes.len() as u64)?;
                    String::from_utf8_lossy(&bytes).into_owned()
                }
                Err(error) if error.kind() == std::io::ErrorKind::FileTooLarge => String::new(),
                Err(_) => return None,
            };
            let path = join(folder, &relative);
            if let Some(summary) = summarize(&path, &source) {
                files.insert(path, summary);
                if files.len() > MAX_GRAPH_FILES {
                    return None;
                }
            }
        }
    }
    Some(server_graph(
        folder,
        &files,
        config,
        snapshot::is_dir(directory.join("app")),
    ))
}

/// The summary of the ECMA source at `path`; `None` for a path of no ECMA dialect.
pub fn summarize(path: &str, source: &str) -> Option<Summary> {
    let dialect = dialect_by_label(ecma_label(path)?)?;
    #[cfg(any(test, feature = "test-hooks"))]
    SUMMARIES.set(SUMMARIES.get() + 1);
    let tree = dialect.ast_grep(source);
    Some(summary_of(&tree.root()))
}

/// The label of the dialect the registry routes `path` to, where its family reads package
/// manifests (`Adapter::PACKAGE_MANIFESTS`: the files whose imports a package's graph follows).
fn ecma_label(path: &str) -> Option<&'static str> {
    label_of_path(path).filter(|label| package_manifests(label))
}

/// Whether `path` names an ECMA source a server graph summarizes.
pub(crate) fn is_source(path: &str) -> bool {
    ecma_label(path).is_some()
}

fn summary_of<D: Doc>(root: &Node<'_, D>) -> Summary {
    let mut summary = Summary::default();
    let mut specifiers = IndexSet::new();
    let mut prologue = true;
    for statement in root.children() {
        match statement.kind().as_ref() {
            "comment" | "hash_bang_line" => continue,
            "expression_statement" if prologue => match directive(&statement) {
                Some(text) => summary.client |= text == "use client",
                None => prologue = false,
            },
            _ => prologue = false,
        }
        match statement.kind().as_ref() {
            "import_statement" if !statement.has_token("type") => {
                let source = statement.field("source").or_else(|| {
                    statement
                        .children()
                        .find(|child| child.kind() == "import_require_clause")
                        .and_then(|clause| clause.field("source"))
                });
                specifiers.extend(source.and_then(|source| literal(&source)));
            }
            "export_statement" if !statement.has_token("type") => {
                specifiers.extend(
                    statement
                        .field("source")
                        .and_then(|source| literal(&source)),
                );
            }
            _ => {}
        }
    }
    let text = root.text();
    if text.contains("import") || text.contains("require") {
        for call in root.dfs().filter(|node| node.kind() == "call_expression") {
            let Some(function) = call.field("function") else {
                continue;
            };
            let dynamic = function.kind() == "import";
            if !(dynamic || function.kind() == "identifier" && function.text() == "require") {
                continue;
            }
            let first = call
                .field("arguments")
                .and_then(|arguments| arguments.first_code());
            specifiers.extend(
                first
                    .filter(|first| first.kind() == "string")
                    .and_then(|first| literal(&first)),
            );
        }
    }
    summary.specifiers = specifiers.into_iter().collect();
    summary
}

/// A directive's text: an expression statement that is only a string literal (comments aside).
fn directive<D: Doc>(statement: &Node<'_, D>) -> Option<String> {
    let mut named = statement.named_code();
    let string = named.next().filter(|child| child.kind() == "string")?;
    named.next().is_none().then(|| literal(&string)).flatten()
}

/// A string literal's text between its quotes.
fn literal<D: Doc>(string: &Node<'_, D>) -> Option<String> {
    let text = string.text();
    let inner = text.get(1..text.len().checked_sub(1)?)?;
    Some(inner.to_owned())
}

/// A package's TypeScript or JavaScript project configuration, as far as the engine reads it:
/// `compilerOptions.baseUrl`, `paths` and `jsxImportSource`.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Config {
    /// The resolved `baseUrl`, workspace-relative.
    pub base_url: Option<String>,
    /// `paths` patterns: the text before and after the `*` (`None` for an exact pattern), and
    /// the targets, workspace-relative, each keeping its `*`.
    pub paths: Vec<(String, Option<String>, Vec<String>)>,
    /// The package the JSX transform imports its runtime from.
    pub jsx_import_source: Option<String>,
    /// The configuration files read, the package's own first, then its `extends` bases.
    pub files: Vec<String>,
}

impl Config {
    /// The configuration of the package in `folder`: its `tsconfig.json`, else its
    /// `jsconfig.json`, as `read` gives a workspace-relative file's text. A configuration over
    /// 1 MiB is absent, whichever path reads it, so the same file is chosen everywhere.
    pub fn read(folder: &str, read: &dyn Fn(&str) -> Option<String>) -> Self {
        let read = |path: &str| read(path).filter(|text| text.len() as u64 <= MAX_SOURCE_BYTES);
        let mut config = Self::default();
        let mut paths_dir = None;
        let Some((path, text)) = ["tsconfig.json", "jsconfig.json"]
            .iter()
            .find_map(|name| read(&join(folder, name)).map(|text| (join(folder, name), text)))
        else {
            return config;
        };
        config.extend(&path, &text, &read, &mut HashSet::new(), &mut paths_dir, 0);
        // Targets resolve against `baseUrl` when one is set, else against the directory of the
        // configuration that sets `paths`.
        if let Some(base) = config.base_url.clone().or(paths_dir) {
            for (_, _, targets) in &mut config.paths {
                for target in targets.iter_mut() {
                    *target = join(&base, target);
                }
            }
        }
        config
    }

    /// Applies the configuration at `path` over its `extends` chain: bases first.
    fn extend(
        &mut self,
        path: &str,
        text: &str,
        read: &dyn Fn(&str) -> Option<String>,
        seen: &mut HashSet<String>,
        paths_dir: &mut Option<String>,
        depth: usize,
    ) {
        if !seen.insert(path.to_owned()) {
            return;
        }
        self.files.push(path.to_owned());
        let Some(Value::Object(config)) = parse_jsonc(text) else {
            return;
        };
        let directory = parent(path);
        let bases = match config.get("extends") {
            // At the chain's depth bound no base is read.
            _ if depth >= MAX_EXTENDS => Vec::new(),
            Some(Value::String(base)) => vec![base.as_str()],
            Some(Value::Array(bases)) => bases
                .iter()
                .take(MAX_EXTENDS_ENTRIES)
                .filter_map(Value::as_str)
                .collect(),
            _ => Vec::new(),
        };
        for base in bases {
            // A package's configuration (`@tsconfig/next`) is not read: a module graph holds
            // no file of another package. Nor is a base of another name than a project
            // configuration's (`is_module_config`): every ingestion path holds and routes exactly
            // those files, so all of them read the same chain.
            if !base.starts_with('.') {
                continue;
            }
            let Some(mut base) = normalize(&join(directory, base)) else {
                continue;
            };
            if !base.ends_with(".json") {
                base.push_str(".json");
            }
            // A base the chain read already (a cycle, or an entry repeated) is not read again.
            if !is_module_config(&base) || seen.contains(&base) {
                continue;
            }
            if let Some(text) = read(&base) {
                self.extend(&base, &text, read, seen, paths_dir, depth + 1);
            }
        }
        let Some(Value::Object(options)) = config.get("compilerOptions") else {
            return;
        };
        if let Some(Value::String(base_url)) = options.get("baseUrl") {
            self.base_url = normalize(&join(directory, base_url));
        }
        if let Some(Value::String(source)) = options.get("jsxImportSource") {
            self.jsx_import_source = Some(source.clone());
        }
        if let Some(Value::Object(paths)) = options.get("paths") {
            *paths_dir = Some(directory.to_owned());
            self.paths = paths
                .iter()
                .filter_map(|(pattern, targets)| {
                    let (prefix, suffix) = match pattern.split_once('*') {
                        Some((prefix, suffix)) => (prefix.to_owned(), Some(suffix.to_owned())),
                        None => (pattern.clone(), None),
                    };
                    let targets = targets
                        .as_array()?
                        .iter()
                        .filter_map(Value::as_str)
                        .take(MAX_PATHS_TARGETS)
                        .map(str::to_owned)
                        .collect();
                    Some((prefix, suffix, targets))
                })
                .take(MAX_PATHS_PATTERNS)
                .collect();
        }
    }

    /// `compilerOptions.jsxImportSource`, over the `extends` chain.
    pub fn jsx_import_source(&self) -> Option<&str> {
        self.jsx_import_source.as_deref()
    }

    /// The configuration files read (workspace-relative): the package's own, then its bases.
    pub fn files(&self) -> &[String] {
        &self.files
    }

    /// The candidate paths (before extension probing) a non-relative specifier maps to: the
    /// `paths` pattern that matches (an exact one, else the longest prefix), then `baseUrl`.
    pub fn candidates(&self, specifier: &str) -> Vec<String> {
        let exact = self
            .paths
            .iter()
            .find(|(prefix, suffix, _)| suffix.is_none() && prefix == specifier);
        let pattern = exact.or_else(|| {
            self.paths
                .iter()
                .filter(|(prefix, suffix, _)| {
                    suffix.as_ref().is_some_and(|suffix| {
                        specifier.len() >= prefix.len() + suffix.len()
                            && specifier.starts_with(prefix.as_str())
                            && specifier.ends_with(suffix.as_str())
                    })
                })
                .max_by_key(|(prefix, _, _)| prefix.len())
        });
        let mut candidates = Vec::new();
        if let Some((prefix, suffix, targets)) = pattern {
            let star = suffix
                .as_ref()
                .map(|suffix| &specifier[prefix.len()..specifier.len() - suffix.len()]);
            for target in targets {
                candidates.push(match star {
                    Some(star) => target.replacen('*', star, 1),
                    None => target.clone(),
                });
            }
        }
        if let Some(base_url) = &self.base_url {
            candidates.push(join(base_url, specifier));
        }
        candidates
    }
}

/// The members of the server graph of the package in `folder`, relative to `folder`, over its
/// ECMA `files` (workspace-relative path to summary). Next ignores `src/app` where the package has
/// a root `app` folder (`root_app`), so only one of them holds entries.
pub(crate) fn server_graph(
    folder: &str,
    files: &BTreeMap<String, Summary>,
    config: &Config,
    root_app: bool,
) -> BTreeSet<String> {
    let relative = |path: &str| -> String {
        if folder.is_empty() {
            path.to_owned()
        } else {
            path[folder.len() + 1..].to_owned()
        }
    };
    let mut members = HashSet::new();
    let mut queue = VecDeque::new();
    for (path, summary) in files {
        let relative = relative(path);
        if !summary.client
            && SERVER_ENTRY.is_match(&relative)
            && !(root_app && relative.starts_with("src/"))
        {
            members.insert(path.as_str());
            queue.push_back(path.as_str());
        }
    }
    // A specifier resolves once per importing directory, and a non-relative one once for the
    // package, however many modules import it.
    let mut resolutions = HashMap::new();
    while let Some(path) = queue.pop_front() {
        let directory = parent(path);
        for specifier in &files[path].specifiers {
            let from_importer = specifier.starts_with("./")
                || specifier.starts_with("../")
                || specifier == "."
                || specifier == "..";
            let key = (
                if from_importer { directory } else { "" },
                specifier.as_str(),
            );
            let target = *resolutions.entry(key).or_insert_with(|| {
                let candidates = if from_importer {
                    vec![join(directory, specifier)]
                } else if specifier.starts_with('/') {
                    Vec::new()
                } else {
                    config.candidates(specifier)
                };
                candidates
                    .iter()
                    .filter_map(|candidate| normalize(candidate))
                    .find_map(|candidate| resolve(&candidate, files))
            });
            if let Some((target, summary)) = target
                && !summary.client
                && members.insert(target.as_str())
            {
                queue.push_back(target.as_str());
            }
        }
    }
    members.into_iter().map(relative).collect()
}

/// The file `base` names among `files`: itself, with an extension, a TypeScript source for a
/// JavaScript extension, or its `index` file.
fn resolve<'f>(
    base: &str,
    files: &'f BTreeMap<String, Summary>,
) -> Option<(&'f String, &'f Summary)> {
    let mut candidates = vec![base.to_owned()];
    for (javascript, typescript) in [
        (".js", &[".ts", ".tsx"][..]),
        (".jsx", &[".tsx"][..]),
        (".mjs", &[".mts"][..]),
        (".cjs", &[".cts"][..]),
    ] {
        if let Some(stem) = base.strip_suffix(javascript) {
            candidates.extend(
                typescript
                    .iter()
                    .map(|extension| format!("{stem}{extension}")),
            );
        }
    }
    candidates.extend(
        EXTENSIONS
            .iter()
            .map(|extension| format!("{base}{extension}")),
    );
    candidates.extend(
        EXTENSIONS
            .iter()
            .map(|extension| join(base, &format!("index{extension}"))),
    );
    candidates
        .iter()
        .find_map(|candidate| files.get_key_value(candidate.as_str()))
}

fn parent(path: &str) -> &str {
    path.rfind('/').map_or("", |at| &path[..at])
}

fn join(directory: &str, path: &str) -> String {
    if directory.is_empty() {
        path.to_owned()
    } else {
        format!("{directory}/{path}")
    }
}

/// `path` with `.` and `..` resolved; `None` where it leaves the root, or where a name holds a
/// `\`, `:` or NUL: on Windows such a name is another separator, a drive (`C:`) or a UNC share
/// (`\\host\share`), which `Path::join` would read in place of the workspace.
fn normalize(path: &str) -> Option<String> {
    let mut names = Vec::new();
    for name in path.split('/') {
        match name {
            "" | "." => {}
            ".." => {
                names.pop()?;
            }
            name if name.contains(['\\', ':', '\0']) => return None,
            name => names.push(name),
        }
    }
    Some(names.join("/"))
}

/// JSON with comments and trailing commas, as TypeScript reads a configuration file: comments
/// go first, so a trailing comma before a comment and a closing bracket is still dropped.
fn parse_jsonc(text: &str) -> Option<Value> {
    serde_json::from_str(&rerail_lang::code_rule_dsl::tsconfig::strip_jsonc(text)).ok()
}

/// What a cached summary stands on: the file's modification time and length, and what a rewrite
/// restoring the modification time (an archive's extraction, `rsync -t`, a copy that keeps times)
/// still moves: on unix its status-change time and inode; on Windows NTFS's change time, which
/// every write and every time set moves, and its file id, both read with its folder's listing
/// (`listing`). That id is the listing's 64-bit one, which ReFS, whose ids are 128-bit, does not
/// keep unique: there it tells a file a rename put in place only with the two times beside it.
/// The listing gives the copy of the times that the folder's entry for the file's name holds,
/// which NTFS refreshes only when the last handle to the file closes, and only for the name that
/// handle opened: a rewrite through another hard link leaves this stamp as it was, and so does one
/// whose writer still holds its handle, until it closes. `read_dir` gives its modification time
/// and length from the same copy. A restore reads the file's own record (`git_workspace`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stamp {
    modified: SystemTime,
    length: u64,
    #[cfg(unix)]
    changed: (i64, i64),
    #[cfg(unix)]
    file: (u64, u64),
    #[cfg(windows)]
    changed: i64,
    #[cfg(windows)]
    file: i64,
    /// Whether the file's data is not all on this disk (`git_workspace::recalls_data`).
    #[cfg(windows)]
    recalls: bool,
}

#[cfg(windows)]
impl Stamp {
    /// The stamp the folder's listing read with the file; `None` as below.
    pub fn of(facts: &listing::Facts) -> Option<Self> {
        facts.stamp()
    }
}

#[cfg(not(windows))]
impl Stamp {
    /// `None` where the file system gives no modification time: such a file's summary is never
    /// cached.
    pub fn of(metadata: &std::fs::Metadata) -> Option<Self> {
        #[cfg(unix)]
        use std::os::unix::fs::MetadataExt;
        Some(Self {
            modified: metadata.modified().ok()?,
            length: metadata.len(),
            #[cfg(unix)]
            changed: (metadata.ctime(), metadata.ctime_nsec()),
            #[cfg(unix)]
            file: (metadata.dev(), metadata.ino()),
        })
    }
}

impl Stamp {
    /// Whether `cached` shows the same last write as this stamp: its modification time and
    /// length. A change to the file's permissions moves NTFS's change time alone, so a source
    /// that can no longer be read keeps the summary of that write.
    #[cfg(windows)]
    fn same_write(&self, cached: &Self) -> bool {
        self.modified == cached.modified && self.length == cached.length
    }

    /// Whether `cached` shows the same last write as this stamp: the whole stamp, since a change
    /// to the file's permissions moves the status-change time as a write does.
    #[cfg(not(windows))]
    fn same_write(&self, cached: &Self) -> bool {
        self == cached
    }

    /// Whether the summary cached at `cached` stands for the file this stamp shows: the whole
    /// stamp is the same or, where the file's data is not all on this disk, its last write is
    /// (`same_write`). Freeing a cloud file placeholder moves its change time alone, and a read
    /// would make its provider download it.
    #[cfg(windows)]
    fn stands_for(&self, cached: &Self) -> bool {
        self == cached || self.recalls && self.same_write(cached)
    }

    /// Whether the summary cached at `cached` stands for the file this stamp shows: the whole
    /// stamp is the same.
    #[cfg(not(windows))]
    fn stands_for(&self, cached: &Self) -> bool {
        self == cached
    }

    /// Whether NTFS's change time is older than the file clock's reading `clock`, so every later
    /// change moves it (`git_workspace::changed_before`).
    #[cfg(windows)]
    fn changed_before(&self, clock: Option<i64>) -> bool {
        crate::git_workspace::changed_before(self.changed, clock)
    }

    /// No file clock is read off Windows (`git_workspace::file_clock`): the modification time
    /// alone decides.
    #[cfg(not(windows))]
    fn changed_before(&self, _clock: Option<i64>) -> bool {
        true
    }
}

/// One summary read from disk, kept while the file's `Stamp` stands.
type CachedSummary = (Stamp, Arc<Summary>);

/// Summaries of files on disk, by absolute path, across calls.
#[derive(Default)]
struct DiskSummaries(Mutex<HashMap<PathBuf, CachedSummary>>);
/// The disk cache is dropped whole beyond this many entries.
const MAX_CACHED_SUMMARIES: usize = 200_000;
/// A file modified less than this long before it is read is not cached: a rewrite within the
/// same timestamp tick (up to 2 s on FAT) would leave its stamp unchanged.
const SETTLED_AFTER: Duration = Duration::from_secs(2);

/// The server graph of the package whose folder (workspace-relative) is `folder`, read on disk
/// below `root` with its `config`: its source files outside hidden folders, the host's ignored
/// ones (`git_workspace::ignored_directories`), nested packages and nested checkouts (a folder holding `.git`).
/// `overlay` replaces one source's text with a host's (`None`: deleted), for a source being
/// edited that disk does not hold yet. `None` where the package has no graph rather than a
/// partial one: a folder or source cannot be read (a source keeps the summary cached for its last
/// write: `Stamp::same_write`), its walk lists more than `MAX_GRAPH_ENTRIES`
/// entries, or it holds more than `MAX_GRAPH_FILES` sources or `MAX_GRAPH_BYTES` of them. The
/// failure is not cached, so the next call reads it again. The walk is not cancellable; it lists
/// and inspects at most `MAX_GRAPH_ENTRIES` entries and reads at most `MAX_GRAPH_BYTES`.
pub fn on_disk(
    root: &Path,
    folder: &str,
    config: &Config,
    overlay: Option<(&str, Option<&str>)>,
) -> Option<BTreeSet<String>> {
    let directory = package_directory(root, folder);
    if crate::git_workspace::snapshot::contains(&directory) {
        return snapshot_graph(&directory, folder, config);
    }
    let mut sources = Vec::new();
    let mut budget = MAX_GRAPH_BYTES;
    let mut entries = MAX_GRAPH_ENTRIES;
    if !walk(
        &directory,
        &directory,
        &mut sources,
        &mut budget,
        &mut entries,
    ) {
        return None;
    }
    let mut files = disk_summaries(folder, sources, overlay)?;
    let mut root_app = directory.join("app").is_dir();
    if let Some(overlay) = overlay {
        root_app |= overlay_source(&directory, folder, overlay, &mut files);
    }
    // The walk read one source past the bound, so an overlay's deletion can bring the package
    // back within it; past it, the package has no graph, as a file set has none.
    if files.len() > MAX_GRAPH_FILES {
        return None;
    }
    Some(server_graph(folder, &files, config, root_app))
}

/// The folder of the package at `folder` (workspace-relative) below `root`.
fn package_directory(root: &Path, folder: &str) -> PathBuf {
    if folder.is_empty() {
        root.to_path_buf()
    } else {
        root.join(folder)
    }
}

/// A source the disk cache holds no summary for at its `stamp`: its workspace path, absolute path
/// and length, and the summary cached for its last write, if any (`Stamp::same_write`).
struct Miss {
    path: String,
    absolute: PathBuf,
    length: u64,
    stamp: Option<Stamp>,
    kept: Option<Arc<Summary>>,
}

/// The summaries of the walked `sources` by workspace path, but the overlay's source, whose text
/// replaces disk's: each from the disk cache while its `Stamp` stands, else read from disk and
/// cached once settled (`SETTLED_AFTER`). `None` where a source cannot be read and the cache holds
/// no summary of its last write; the summary of that write stands in for one it can, uncached, so
/// the next walk reads the source again.
fn disk_summaries(
    folder: &str,
    sources: Vec<Walked>,
    overlay: Option<(&str, Option<&str>)>,
) -> Option<BTreeMap<String, Summary>> {
    let (mut files, misses) = cached_summaries(folder, sources, overlay);
    // Both read before the sources: a write a read misses comes after them.
    let now = SystemTime::now();
    let clock = crate::git_workspace::file_clock();
    let mut read = Vec::new();
    for miss in misses {
        let (Some(summary), from_disk) = read_miss(&miss)? else {
            continue;
        };
        if let Some(stamp) = miss
            .stamp
            .filter(|stamp| from_disk && settled(stamp, now, clock))
        {
            read.push((miss.absolute, (stamp, Arc::new(summary.clone()))));
        }
        files.insert(miss.path, summary);
    }
    remember(read);
    Some(files)
}

/// The disk cache's summaries of `sources` whose `Stamp` stands, by workspace path, and the
/// sources it holds none for; the overlay's source is in neither.
fn cached_summaries(
    folder: &str,
    sources: Vec<Walked>,
    overlay: Option<(&str, Option<&str>)>,
) -> (BTreeMap<String, Summary>, Vec<Miss>) {
    // The cache's lock is held only to sort its hits from its misses: the misses are read and
    // summarized once it is released, so a cold walk holds up no other caller.
    let mut hits = Vec::with_capacity(sources.len());
    let mut misses = Vec::new();
    {
        let held_ = crate::code_rule_dsl::logic::profile::shared::<DiskSummaries>();
        let cache = held_.0.lock();
        for (relative, absolute, facts) in sources {
            let path = join(folder, &relative);
            if overlay.is_some_and(|(overlaid, _)| overlaid == path) {
                continue;
            }
            let stamp = Stamp::of(&facts);
            match (stamp, cache.get(&absolute)) {
                (Some(stamp), Some((cached, summary))) if stamp.stands_for(cached) => {
                    hits.push((path, Arc::clone(summary)));
                }
                (_, cached) => misses.push(Miss {
                    kept: kept(stamp, cached),
                    path,
                    absolute,
                    length: facts.len(),
                    stamp,
                }),
            }
        }
    }
    let files = hits
        .into_iter()
        .map(|(path, summary)| (path, (*summary).clone()))
        .collect();
    (files, misses)
}

/// The summary cached for the last write `stamp` shows (`Stamp::same_write`).
fn kept(stamp: Option<Stamp>, cached: Option<&CachedSummary>) -> Option<Arc<Summary>> {
    let (cached, summary) = cached?;
    stamp?.same_write(cached).then(|| Arc::clone(summary))
}

/// The summary of the source `miss` names, read from disk, and `true`: no summary where it is gone
/// since its folder was listed or `summarize` leaves it out. Where it cannot be read, the summary
/// cached for its last write (`Miss::kept`) and `false`, since the source may hold other bytes
/// under the same last write; else `None`.
fn read_miss(miss: &Miss) -> Option<(Option<Summary>, bool)> {
    match source_text(&miss.absolute, miss.length) {
        Ok(source) => Some((summarize(&miss.path, &source), true)),
        Err(error) if gone(&error) => Some((None, true)),
        Err(_) => miss.kept.as_deref().map(|kept| (Some(kept.clone()), false)),
    }
}

/// The text of the source at `absolute`, `length` bytes long, as the host decodes a file it reads:
/// invalid UTF-8 becomes replacement characters. A source over 1 MiB is read as empty.
fn source_text(absolute: &Path, length: u64) -> std::io::Result<String> {
    if length > MAX_SOURCE_BYTES {
        return Ok(String::new());
    }
    std::fs::read(absolute).map(|bytes| {
        String::from_utf8(bytes)
            .unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned())
    })
}

/// Whether a source whose read began at `now`, with the file clock reading `clock`
/// (`git_workspace::file_clock`), is settled: no later rewrite can leave its stamp as it is. Its
/// modification time is `SETTLED_AFTER` old and, on Windows, its change time older than the
/// reading, which a rewrite in the change's own tick shares (`Stamp::stands_for`).
///
/// On a network share the change time comes from the server's clock and the reading from this
/// machine's, so with a server clock behind this one a summary can be cached under a change time
/// that a rewrite in the same tick of the server's clock also gets. The walk takes a share's
/// change time all the same, where a restore leaves a share's file to its stat
/// (`git_workspace::holds_blob_bytes`): the listing gives it with no query, and one that moved
/// costs the walk one source's read, where a restore would read the whole file over the network
/// at every scan; without it, a rewrite that keeps the size and modification time would keep its
/// summary however long after its read it came.
fn settled(stamp: &Stamp, now: SystemTime, clock: Option<i64>) -> bool {
    now.duration_since(stamp.modified)
        .is_ok_and(|age| age >= SETTLED_AFTER)
        && stamp.changed_before(clock)
}

/// Puts `read` in the disk cache, first dropping the cache whole past `MAX_CACHED_SUMMARIES`.
fn remember(read: Vec<(PathBuf, CachedSummary)>) {
    if read.is_empty() {
        return;
    }
    let held_ = crate::code_rule_dsl::logic::profile::shared::<DiskSummaries>();
    let mut cache = held_.0.lock();
    if cache.len() > MAX_CACHED_SUMMARIES {
        cache.clear();
    }
    cache.extend(read);
}

/// Puts the overlay's source in `files` in place of disk's: its text (`None`: deleted) summarized
/// where the walk below `directory` would read it, not below a folder it skips (`skips`). Whether
/// that source makes the package's `app` folder present, which a file there does whether or not
/// the graph reads it as a source.
fn overlay_source(
    directory: &Path,
    folder: &str,
    (path, source): (&str, Option<&str>),
    files: &mut BTreeMap<String, Summary>,
) -> bool {
    files.remove(path);
    let (Some(relative), Some(source)) = (relative_to(folder, path), source) else {
        return false;
    };
    let mut names = relative.split('/').collect::<Vec<_>>();
    names.pop();
    let walked = !names
        .iter()
        .enumerate()
        .any(|(depth, name)| skips(name, &directory.join(names[..=depth].join("/"))));
    if let Some(summary) = summarize_bounded(path, source).filter(|_| walked) {
        files.insert(path.to_owned(), summary);
    }
    relative.starts_with("app/")
}

/// The summary of the ECMA source at `path`, read as a disk walk reads it: a source over 1 MiB
/// imports nothing.
pub(crate) fn summarize_bounded(path: &str, source: &str) -> Option<Summary> {
    summarize(
        path,
        if source.len() as u64 > MAX_SOURCE_BYTES {
            ""
        } else {
            source
        },
    )
}

/// The configuration of the package whose folder (workspace-relative) is `folder`, read on disk
/// below `root` (`Config::read`): regular files of at most 1 MiB, symlinks followed, whose
/// canonical path lies below the root's, so a symlink on the way leads nowhere outside the
/// workspace.
pub fn config_on_disk(root: &Path, folder: &str) -> Config {
    let Ok(canonical_root) = crate::git_workspace::snapshot::canonicalize(root) else {
        return Config::default();
    };
    let read = |path: &str| {
        // Only a path of plain names below `root`: `join` reads an absolute or prefixed one (a
        // Windows drive or UNC share) in place of the workspace.
        if !Path::new(path)
            .components()
            .all(|component| matches!(component, std::path::Component::Normal(_)))
        {
            return None;
        }
        let file = root.join(path);
        if crate::git_workspace::snapshot::contains(root) {
            return String::from_utf8(
                crate::git_workspace::snapshot::read_bounded(&file, MAX_SOURCE_BYTES).ok()?,
            )
            .ok();
        }
        let metadata = std::fs::metadata(&file).ok()?;
        if !metadata.is_file() || metadata.len() > MAX_SOURCE_BYTES {
            return None;
        }
        let file = dunce::canonicalize(file).ok()?;
        file.starts_with(&canonical_root)
            .then(|| std::fs::read_to_string(file).ok())
            .flatten()
    };
    Config::read(folder, &read)
}

/// Whether a server graph skips a folder of this name: a hidden one, or one the host's walk
/// ignores (`git_workspace::ignored_directories`).
fn skipped_folder(name: &str) -> bool {
    name.starts_with('.') || crate::git_workspace::ignored_directory(name)
}

/// Collects the ECMA source files below `directory` (paths relative to `top`), skipping the
/// folders `skipped_folder` names, nested packages and nested checkouts (a folder holding
/// `.git`); `false` where a folder or entry cannot be read (one deleted since its folder was
/// listed is absent), more than one past `MAX_GRAPH_FILES` (`on_disk` decides the bound once an
/// overlay applies), the sources it would read (of at most 1 MiB) total more than `budget`
/// bytes, or it lists more than `entries` entries (files and folders, skipped ones included),
/// both of which it counts down.
pub fn walk(
    top: &Path,
    directory: &Path,
    sources: &mut Vec<Walked>,
    budget: &mut u64,
    entries: &mut usize,
) -> bool {
    let Some(listed) = listed(directory, entries) else {
        return false;
    };
    listed
        .iter()
        .all(|entry| visit(top, directory, entry, sources, budget, entries))
}

/// A source `walk` found: its path relative to the walk's top, its absolute path and its facts.
type Walked = (String, PathBuf, listing::Facts);

/// The entries of `directory` in name order, each counted down from `entries`: none where the
/// folder is gone (deleted since its parent was listed); `None` where it or an entry cannot be
/// read, or it lists more than `entries`.
pub fn listed(directory: &Path, entries: &mut usize) -> Option<Vec<listing::Entry>> {
    let found = match listing::list(directory) {
        Ok(found) => found,
        Err(error) => return gone(&error).then(Vec::new),
    };
    let mut listed = Vec::new();
    for entry in found {
        *entries = entries.checked_sub(1)?;
        listed.push(entry.ok()?);
    }
    listed.sort_by_key(listing::Entry::name);
    Some(listed)
}

/// Takes one entry of `directory` into `walk`: a folder is walked unless the walk skips it
/// (`skips`), an ECMA source is added (`add_source`); `false` where the walk stops.
fn visit(
    top: &Path,
    directory: &Path,
    entry: &listing::Entry,
    sources: &mut Vec<Walked>,
    budget: &mut u64,
    entries: &mut usize,
) -> bool {
    let file_name = entry.name();
    let path = directory.join(&file_name);
    let name = file_name.to_string_lossy();
    match entry.kind() {
        Ok(listing::Kind::Folder) => {
            skips(&name, &path) || walk(top, &path, sources, budget, entries)
        }
        Ok(listing::Kind::File) if ecma_label(&name).is_some() => {
            add_source(top, path, entry, sources, budget)
        }
        Ok(_) => true,
        Err(error) => gone(&error),
    }
}

/// Whether `walk` skips the folder `name` at `path`: one `skipped_folder` names, a nested
/// package or a nested checkout (a folder holding `.git`).
fn skips(name: &str, path: &Path) -> bool {
    skipped_folder(name) || path.join("package.json").exists() || path.join(".git").exists()
}

/// Adds the source `entry` at `path` to `sources`, its bytes (of at most 1 MiB) counted down from
/// `budget`; a source gone since its folder was listed is left out. `false` once `sources` is past
/// `MAX_GRAPH_FILES`, past the budget, or where the source cannot be read.
fn add_source(
    top: &Path,
    path: PathBuf,
    entry: &listing::Entry,
    sources: &mut Vec<Walked>,
    budget: &mut u64,
) -> bool {
    if sources.len() > MAX_GRAPH_FILES {
        return false;
    }
    let facts = match entry.facts() {
        Ok(facts) => facts,
        Err(error) => return gone(&error),
    };
    if !spend(budget, facts.len()) {
        return false;
    }
    sources.push((slash_relative(top, &path), path, facts));
    true
}

/// Counts a source of `length` bytes down from `budget` (one over 1 MiB is read as empty);
/// `false` past it.
fn spend(budget: &mut u64, length: u64) -> bool {
    if length > MAX_SOURCE_BYTES {
        return true;
    }
    budget
        .checked_sub(length)
        .map(|left| *budget = left)
        .is_some()
}

/// `path` relative to `top`, its components joined by `/`.
fn slash_relative(top: &Path, path: &Path) -> String {
    path.strip_prefix(top)
        .map(|relative| {
            relative
                .components()
                .map(|component| component.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/")
        })
        .unwrap_or_default()
}

/// Whether a read failed because the entry no longer exists (deleted since its folder was
/// listed): it is absent, not unreadable.
fn gone(error: &std::io::Error) -> bool {
    error.kind() == std::io::ErrorKind::NotFound
}

/// The server graph of the package in `folder` over a file set's entries: `sources` gives the
/// set's paths and texts, `summaries` the summaries of them computed already, by path, which it
/// completes with those of the sources below `folder` (`summarize_bounded`, `from_summaries`);
/// `None` where the package has no graph.
pub fn in_file_set<'s>(
    folder: &str,
    sources: impl Iterator<Item = (&'s str, &'s str)>,
    summaries: &mut HashMap<String, Option<Summary>>,
    manifest: &dyn Fn(&str) -> bool,
    config: &Config,
) -> Option<BTreeSet<String>> {
    let entries = sources
        .filter(|(path, _)| relative_to(folder, path).is_some())
        .map(|(path, source)| {
            let summary = match summaries.get(path) {
                Some(summary) => summary.clone(),
                None => {
                    let summary = summarize_bounded(path, source);
                    summaries.insert(path.to_owned(), summary.clone());
                    summary
                }
            };
            (path, summary)
        });
    from_summaries(folder, entries, manifest, config)
}

/// The server graph of the package in `folder` over a file set's `entries`: each path with its
/// summary (`summarize_bounded`; `None` for a file of no ECMA dialect), `manifest` whether a
/// directory holds a `package.json`, `config` the package's configuration. It reads the files a
/// disk walk reads (`walk`): a file below a nested `package.json` belongs to that package, and one
/// in a folder `skipped_folder` names to none; past `MAX_GRAPH_FILES` sources the package has no
/// graph (`None`). A file set holds no nested checkout's `.git`, and its host bounds its bytes.
/// Any entry below `app/` marks the root app folder present, as the folder does on disk.
pub(crate) fn from_summaries<'s>(
    folder: &str,
    entries: impl Iterator<Item = (&'s str, Option<Summary>)>,
    manifest: &dyn Fn(&str) -> bool,
    config: &Config,
) -> Option<BTreeSet<String>> {
    let walked = |path: &str, relative: &str| {
        let mut directory = parent(path);
        while directory.len() > folder.len() {
            if manifest(directory) {
                return false;
            }
            directory = parent(directory);
        }
        let mut names = relative.split('/').collect::<Vec<_>>();
        names.pop();
        !names.iter().any(|name| skipped_folder(name))
    };
    let mut files = BTreeMap::new();
    let mut root_app = false;
    for (path, summary) in entries {
        let Some(relative) = relative_to(folder, path) else {
            continue;
        };
        root_app |= relative.starts_with("app/");
        let Some(summary) = summary.filter(|_| walked(path, relative)) else {
            continue;
        };
        if files.len() >= MAX_GRAPH_FILES {
            return None;
        }
        files.insert(path.to_owned(), summary);
    }
    Some(server_graph(folder, &files, config, root_app))
}

/// `path` relative to `folder`; `None` outside it.
fn relative_to<'p>(folder: &str, path: &'p str) -> Option<&'p str> {
    if folder.is_empty() {
        Some(path)
    } else {
        path.strip_prefix(folder)?.strip_prefix('/')
    }
}

/// Whether `path` names a TypeScript or JavaScript project configuration a package's `Config`
/// may read: a `.json` file whose name starts with `tsconfig` or `jsconfig` (`tsconfig.json`,
/// `tsconfig.base.json`, `jsconfig-shared.json`). Hosts route edits of the same names.
pub fn is_module_config(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.ends_with(".json") && (name.starts_with("tsconfig") || name.starts_with("jsconfig"))
}

pub mod listing;
// cratify: `tests` is rerail-engine's (it mounts it)
