//! The file system a program reads and the documents it loads (t21 E1, E2): the generic half of typing against
//! libraries. No rule here knows a language; a language's `env.rerail` and `modules.rerail` say what to read.
//!
//! A program may read, as relations:
//! - `dir_entry(dir, name, is_dir)`: the entries of a directory;
//! - `file_line(path, i, text)`: the lines of a file, from 1;
//! - `file_digest(path, c)`: the SHA-256 of a file's bytes, hex (what a cache key names a file's content by);
//! - `module_target(k, f)`: the file a module specifier resolves to, `k` being the importing file's path, the specifier
//!   and its style, joined by `\n` (Node's resolution as eslint-plugin-n reads it, `import_target`: the phase
//!   `node_resolve`);
//!
//! and ask for documents with `load(path, module, grammar)`: the file at `path`, parsed in `grammar`, as module
//! `module` (its resolution's answer, which names the document as a file of the corpus is named by its path). A
//! loaded document's path is the file's canonical path, and `loaded(path, module, grammar)` says which documents
//! were loaded, by that path. A loaded document is evaluated like any other.
//!
//! Reading `dir_entry` or `file_line` asks for it: `rr::lower` derives `rr_dir_req(dir)` and `rr_file_req(path)` from
//! the literals that bind the key, as `parsed` asks for a guest (decision 0055). The requests are answered inside the
//! fixpoint (decision 0065 §2a): the cross-file part's cone of requests runs first and pauses for each wave's new
//! requests; a directory is listed, a file read and a document loaded (through the chunk path, as any file is), and
//! the answers are the next wave's rows. The rest of the cross-file part then runs once over every document. This
//! module is the part that touches the file system: what may be read, reading it, and naming a loaded document.
//!
//! Only paths under the corpus root, or under a directory a setting names (`env(k, v)` with v a directory, relative
//! to the root or absolute), are read. A path elsewhere, or missing, has no entries or lines.

use super::front;
use crate::code_rule_dsl::logic::rr::WORLD;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Documents loaded at most, unless `env("load.budget", n)` says otherwise.
const BUDGET: usize = 4000;
/// The request of a load, and the relation of what was loaded.
pub(super) const LOAD: &str = "load";
pub(super) const LOADED: &str = "loaded";

/// Whether the program reads the file system or loads documents.
pub(super) fn wanted(prog: &front::Program) -> bool {
    std::iter::once(LOAD).chain(WORLD.iter().map(|(_, req)| *req)).any(|req| asks(prog, req))
}

/// Whether `prog` makes request `req`: by a rule, or as facts (a constant key lowers to one: `dir_entry("sub", …)`
/// asks with the fact `rr_dir_req("sub")`, `rr::lower`'s `world_demand`).
fn asks(prog: &front::Program, req: &str) -> bool {
    prog.rules.iter().any(|r| r.head.rel == req) || prog.facts.get(req).is_some_and(|rows| !rows.is_empty())
}

/// The requests a program makes, each with what answers it, before a load's per-file rows are added
/// (`corpus::loading`): a directory's entries, a file's lines and a load's `loaded` row.
pub(super) fn answers(f: &crate::code_rule_dsl::logic::plan::fields::Fields<'_>) -> BTreeMap<String, Vec<String>> {
    WORLD
        .iter()
        .map(|(rel, req)| (*req, *rel))
        .chain([(LOAD, LOADED)])
        // By a rule, or as facts, as `asks` counts them (a constant key lowers to a request fact).
        .filter(|(req, _)| f.derives(req) || f.has_facts(req))
        .map(|(req, rel)| (req.to_owned(), vec![rel.to_owned()]))
        .collect()
}

/// A loaded document: its path as the rule gave it, and the module it is.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Loaded {
    pub(super) path: String,
    pub(super) module: String,
    pub(super) grammar: String,
}

#[derive(Default)]
pub(super) struct World {
    roots: Vec<PathBuf>,
    root: PathBuf,
    dirs: BTreeMap<String, Vec<(String, bool)>>,
    files: BTreeMap<String, Vec<String>>,
    digests: BTreeMap<String, String>,
    loads: BTreeMap<String, Loaded>,
    refused: BTreeSet<String>,
    budget: usize,
    /// The documents loaded from beyond the corpus root (the libraries'), which the budget bounds. A source file of
    /// the run's own tree is always loaded (phase 1, `sources.rerail`).
    beyond: usize,
    /// Loads past the budget, or in another grammar than the run's, not taken.
    pub(super) dropped: usize,
    /// Of those, the loads past the budget: where it binds, what is loaded depends on the order loads are taken in.
    pub(super) over_budget: usize,
    /// Documents loaded this run and taken back since (`unload`): out of the budget, their rows still held where
    /// they were made, so a load asked again takes them back in place (`reload`).
    taken: BTreeMap<String, Loaded>,
    /// Each module request's answer (`module_target`), and the resolver that gave them, made at the first request.
    modules: BTreeMap<String, Option<String>>,
    resolver: Option<Box<dyn Fn(&str, &str, &str) -> Option<String>>>,
}

/// What resolves a module specifier (`import_target::resolver`, a crate above this one): for the corpus root, a
/// resolver of (importing file, specifier, style) to the file. Registered at load (`install_module_resolver`);
/// without it no specifier resolves.
pub type ModuleResolver = fn(root: &Path) -> Box<dyn Fn(&str, &str, &str) -> Option<String>>;

static MODULE_RESOLVER: std::sync::OnceLock<ModuleResolver> = std::sync::OnceLock::new();

/// Registers what resolves module specifiers (once, at load).
pub fn install_module_resolver(resolver: ModuleResolver) {
    let _ = MODULE_RESOLVER.set(resolver);
}

/// The request relation of `module_target`, whose key names no path (`still` asks it again every run).
pub(super) const MODULE_REQ: &str = "rr_module_req";

impl World {
    /// The roots a request may read: the corpus root, and each setting's value that is a directory.
    pub(super) fn new(root: &Path, prog: &front::Program) -> World {
        let canonical = |p: &Path| dunce::canonicalize(p).ok();
        let mut roots: Vec<PathBuf> = canonical(root).into_iter().collect();
        let mut budget = BUDGET;
        for row in prog.facts.get("env").into_iter().flatten() {
            if let [front::Value::Str(k), front::Value::Str(v)] = row.as_slice() {
                if k == "load.budget" {
                    budget = v.parse().unwrap_or(budget);
                }
                if let Some(dir) = canonical(&root.join(v.as_str())).filter(|p| p.is_dir()) {
                    roots.push(dir);
                }
            }
        }
        // What the requests may read is watched (decision 0105): a directory listed or a file read that the
        // journal says is unchanged is not statted.
        // Not phase 0's root, up front: an empty placeholder (`phase0`); a read under it is watched as it comes.
        let placeholder = super::phase0::active().then(|| canonical(root)).flatten();
        let watched: Vec<PathBuf> = roots.iter().filter(|r| Some(*r) != placeholder.as_ref()).cloned().collect();
        super::observe(|o| o.watch(&watched));
        World { roots, root: root.to_path_buf(), budget, ..World::default() }
    }

    /// The file `asked` names, when it lies under a root: relative to the corpus root, or absolute.
    /// Resolved by phase 0's observer: where the journal says nothing changed, with no `realpath` (decision 0105).
    /// A load's request is resolved once (`resolve`) and its path handed to `bounded`, `loaded_as`, `reload` and
    /// `load`: each resolution takes the observer's lock and, where the journal cannot vouch, a `realpath`.
    pub(super) fn resolve(&self, asked: &str) -> Option<PathBuf> {
        self.allowed(asked)
    }

    /// Each of `asked`'s paths, resolved as [`World::resolve`] does, their `realpath`s at once on the pool.
    pub(super) fn resolve_all(&self, asked: &[String]) -> Vec<Option<PathBuf>> {
        let paths: Vec<PathBuf> = asked.iter().map(|a| self.root.join(a)).collect();
        let canon = crate::content_store::observe::Observer::canonical_all(|f| super::observe(|o| f(o)), &paths);
        canon.into_iter().map(|c| c.filter(|path| self.roots.iter().any(|r| path.starts_with(r)))).collect()
    }

    fn allowed(&self, asked: &str) -> Option<PathBuf> {
        let path = super::observe(|o| o.canonical(&self.root.join(asked)))?;
        self.roots.iter().any(|r| path.starts_with(r)).then_some(path)
    }

    /// A directory's entries, sorted (none when it is refused or missing).
    pub(super) fn dir(&mut self, asked: &str) -> Vec<(String, bool)> {
        if let Some(entries) = self.dirs.get(asked) {
            return entries.clone();
        }
        let Some(path) = self.allowed(asked) else {
            self.refused.insert(asked.to_owned());
            return Vec::new();
        };
        // Phase 0's observer: listed again only when the directory's stat changed.
        let entries: Vec<(String, bool)> = super::observe(|o| o.listing(&path)).map(|l| l.as_ref().clone()).unwrap_or_default();
        self.dirs.insert(asked.to_owned(), entries.clone());
        entries
    }

    /// A file's lines (none when it is refused or missing).
    pub(super) fn file(&mut self, asked: &str) -> Vec<String> {
        if let Some(lines) = self.files.get(asked) {
            return lines.clone();
        }
        let Some(text) = self.allowed(asked).and_then(|p| super::observe(|o| o.read(&p))).and_then(|(bytes, _)| String::from_utf8(bytes).ok()) else {
            self.refused.insert(asked.to_owned());
            return Vec::new();
        };
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        let lines: Vec<String> = text.split_terminator('\n').map(str::to_owned).collect();
        self.files.insert(asked.to_owned(), lines.clone());
        lines
    }

    /// A file's content digest (none when it is refused or missing): the observer's, read only where it cannot vouch
    /// for the file.
    pub(super) fn digest(&mut self, asked: &str) -> Option<String> {
        if let Some(d) = self.digests.get(asked) {
            return Some(d.clone());
        }
        let Some(d) = self.allowed(asked).filter(|p| p.is_file()).map(|p| bytes_digest(&p)).filter(|d| !d.is_empty()) else {
            self.refused.insert(asked.to_owned());
            return None;
        };
        self.digests.insert(asked.to_owned(), d.clone());
        Some(d)
    }

    /// The file a module request resolves to (`module_target`): its key is the importing file's path, the specifier and
    /// its style, joined by `\n`. None where it does not resolve, or the key is not three parts.
    pub(super) fn module(&mut self, asked: &str) -> Option<String> {
        if let Some(found) = self.modules.get(asked) {
            return found.clone();
        }
        let found = (|| {
            let (importer, rest) = asked.split_once('\n')?;
            let (name, style) = rest.rsplit_once('\n')?;
            if self.resolver.is_none() {
                self.resolver = Some(MODULE_RESOLVER.get()?(&self.root));
            }
            (self.resolver.as_ref()?)(importer, name, style)
        })();
        self.modules.insert(asked.to_owned(), found.clone());
        found
    }

    /// A load's document: the file's canonical path, when it is new, allowed, in the run's grammar and within the
    /// budget. A file of the corpus is a document already, so its load takes nothing. A loaded document is named by
    /// its canonical path: the same file is one document, and its key and memo entries are the same in every
    /// workspace.
    /// The corpus's documents as canonical paths, as `load` compares them, with their given names too.
    pub(super) fn canonical_corpus<'a>(&self, paths: impl IntoIterator<Item = &'a String>) -> BTreeSet<String> {
        let paths: Vec<&String> = paths.into_iter().collect();
        let joined: Vec<PathBuf> = paths.iter().map(|p| self.root.join(p)).collect();
        let canon = crate::content_store::observe::Observer::canonical_all(|f| super::observe(|o| f(o)), &joined);
        let mut out = BTreeSet::new();
        for (p, c) in paths.into_iter().zip(canon) {
            if let Some(c) = c {
                out.insert(c.to_string_lossy().into_owned());
            }
            out.insert(p.clone());
        }
        out
    }

    /// The document a load gave earlier in this run, if any, by its request's path (`resolve`): a load asked again
    /// is answered alike.
    pub(super) fn loaded_as(&self, path: Option<&Path>) -> Option<Loaded> {
        self.loads.get(path?.to_string_lossy().as_ref()).cloned()
    }

    /// `path` is `asked` resolved (`resolve`).
    pub(super) fn load(&mut self, asked: &str, path: Option<&Path>, module: &str, grammar: &str, run_grammar: &str, corpus: &BTreeSet<String>) -> Option<Loaded> {
        if corpus.contains(asked) || self.refused.contains(asked) {
            return None;
        }
        let Some(path) = path.filter(|p| p.is_file()).map(|p| p.to_string_lossy().into_owned()) else {
            self.dropped += 1;
            self.refused.insert(asked.to_owned());
            return None;
        };
        // `corpus` is canonical (`canonical_corpus`): a workspace file reached through an import is not loaded again.
        if corpus.contains(&path) || self.loads.contains_key(&path) {
            return None;
        }
        let own = self.own(&path);
        if grammar != run_grammar {
            self.dropped += 1;
            self.refused.insert(asked.to_owned());
            return None;
        }
        // Past the budget is not refused for good: a load taken back frees its place, and a load asked again then
        // is weighed again.
        if !own && self.beyond >= self.budget {
            self.dropped += 1;
            self.over_budget += 1;
            return None;
        }
        let loaded = Loaded { path: path.clone(), module: module.to_owned(), grammar: grammar.to_owned() };
        self.beyond += usize::from(!own);
        self.loads.insert(path, loaded.clone());
        Some(loaded)
    }

    /// Whether `path` is under the corpus root: a file of the run's own tree, which the budget does not bound.
    fn own(&self, path: &str) -> bool {
        self.roots.first().is_some_and(|r| Path::new(path).starts_with(r))
    }

    /// The documents taken back this run and not loaded again: not the run's documents.
    pub(super) fn taken_paths(&self) -> impl Iterator<Item = &String> {
        self.taken.keys()
    }

    /// Whether a load is one the budget bounds, by its request's path (`resolve`): a file beyond the corpus root, not
    /// loaded yet this run.
    pub(super) fn bounded(&self, path: Option<&Path>) -> bool {
        path.is_some_and(|p| {
            let p = p.to_string_lossy();
            !self.own(&p) && !self.loads.contains_key(p.as_ref())
        })
    }

    /// Takes back every document loaded from beyond the corpus root this run: a cone that starts again in levels
    /// (decision 0145) asks them again, level by level. How many.
    pub(super) fn take_back_libraries(&mut self) -> usize {
        let paths: Vec<String> = self.loads.keys().filter(|p| !self.own(p)).cloned().collect();
        paths.iter().filter(|p| self.unload(p)).count()
    }

    /// Takes back the document loaded from `path` this run (decision 0145, a load taken back): its place in the
    /// budget is free again. Whether it was loaded.
    pub(super) fn unload(&mut self, path: &str) -> bool {
        let Some(loaded) = self.loads.remove(path) else { return false };
        self.beyond -= usize::from(!self.own(path));
        self.taken.insert(path.to_owned(), loaded);
        true
    }

    /// The document of a request's path (`resolve`) taken back this run, loaded again when the budget allows: it is
    /// the same document, with the rows it was given (`unload`).
    pub(super) fn reload(&mut self, path: Option<&Path>) -> Option<Loaded> {
        let path = path?.to_string_lossy().into_owned();
        if !self.taken.contains_key(&path) {
            return None;
        }
        let own = self.own(&path);
        if !own && self.beyond >= self.budget {
            self.dropped += 1;
            self.over_budget += 1;
            return None;
        }
        let loaded = self.taken.remove(&path)?;
        self.beyond += usize::from(!own);
        self.loads.insert(path, loaded.clone());
        Some(loaded)
    }

    /// What the run's requests consulted, each as (what, path, digest): a directory's entries, a file's lines, a
    /// loaded document's bytes, and for a path refused or missing what is there now (decision 0083 §2). A run whose
    /// consulted things are all as they were would ask, load and derive the same (`still`).
    pub(super) fn consulted(&self) -> Vec<(String, String, String)> {
        let mut out = Vec::new();
        for (asked, entries) in &self.dirs {
            out.push(("dir".to_owned(), asked.clone(), listing_digest(entries)));
        }
        for asked in self.files.keys() {
            out.push(("file".to_owned(), asked.clone(), self.allowed(asked).map(|p| bytes_digest(&p)).unwrap_or_default()));
        }
        for (asked, d) in &self.digests {
            out.push(("digest".to_owned(), asked.clone(), d.clone()));
        }
        for path in self.loads.keys() {
            out.push(("load".to_owned(), path.clone(), bytes_digest(Path::new(path))));
        }
        for asked in &self.refused {
            out.push(("refused".to_owned(), asked.clone(), self.probe(asked)));
        }
        // A resolution reads many files (package.json, tsconfig, node_modules): it is checked by resolving again.
        for (asked, found) in &self.modules {
            out.push(("module".to_owned(), asked.clone(), found.clone().unwrap_or_default()));
        }
        out
    }

    /// Whether each of `consulted` (`consulted`) is as it was: the requests would be answered alike. Phase 0's
    /// observer answers each by a `stat`, reading only what changed.
    pub(super) fn still(&mut self, consulted: &[(String, String, String)]) -> bool {
        self.changed(consulted).is_none()
    }

    /// The first of `consulted` that would be answered otherwise now, with its answer now (`None` for a kind of
    /// request no longer asked).
    pub(super) fn changed<'c>(&mut self, consulted: &'c [(String, String, String)]) -> Option<(&'c (String, String, String), Option<String>)> {
        consulted.iter().find_map(|c| {
            let (what, path, digest) = c;
            let now = match what.as_str() {
                "dir" => listing_digest(&self.dir(path)),
                "file" | "digest" => self.allowed(path).map(|p| bytes_digest(&p)).unwrap_or_default(),
                "load" => bytes_digest(Path::new(path)),
                "refused" => self.probe(path),
                "module" => self.module(path).unwrap_or_default(),
                _ => return Some((c, None)),
            };
            (now != *digest).then_some((c, Some(now)))
        })
    }

    /// What a refused path is now: outside the roots or missing, a file, or a directory.
    fn probe(&self, asked: &str) -> String {
        use crate::content_store::observe::Kind;
        match self.allowed(asked).map(|p| super::observe(|o| o.kind(&p))) {
            None | Some(Kind::Missing) => "none",
            Some(Kind::File) => "file",
            Some(Kind::Dir) => "dir",
            Some(Kind::Other) => "other",
        }
        .to_owned()
    }

    pub(super) fn summary(&self, pauses: usize) -> String {
        let entries: usize = self.dirs.values().map(Vec::len).sum();
        let lines: usize = self.files.values().map(Vec::len).sum();
        format!(
            "requests answered in {pauses} pauses of the fixpoint: {} directories ({entries} entries), {} files ({lines} lines), {} documents loaded; {} paths refused or missing, {} loads not taken",
            self.dirs.len(),
            self.files.len(),
            self.loads.len(),
            self.refused.len(),
            self.dropped
        )
    }
}

/// A document's path as the content store keys it: a loaded document's canonical path without its root.
pub(super) fn store_path(path: &str) -> &str {
    path.strip_prefix('/').unwrap_or(path)
}

pub(super) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn listing_digest(entries: &[(String, bool)]) -> String {
    use sha2::Digest;
    let mut h = sha2::Sha256::new();
    for (name, is_dir) in entries {
        h.update(name.as_bytes());
        h.update([0, u8::from(*is_dir)]);
    }
    hex(&h.finalize())
}

/// A file's bytes' digest ("" when it cannot be read), from phase 0's observer: read only when its stat changed.
pub(in crate::code_rule_dsl::logic::plan) fn bytes_digest(path: &Path) -> String {
    super::observe(|o| o.digest(path)).map(|d| hex(&d)).unwrap_or_default()
}

/// Each file's `bytes_digest`, at once: the observer answers what it holds, and the files it must read are read and
/// hashed on the pool, outside its lock, then recorded. One at a time, a run's first pass over PostHog's 29,885
/// files read and hashed each on the main thread, under the observer's lock (1.9 s on an M3 Max, the pool idle).
pub(in crate::code_rule_dsl::logic::plan) fn bytes_digests(paths: &[PathBuf]) -> Vec<String> {
    bytes_digests_held(paths, None)
}

/// `bytes_digests`, the bytes read kept in `hold` for the run's builders: the run's one read of each (decision 0300).
pub(in crate::code_rule_dsl::logic::plan) fn bytes_digests_held(paths: &[PathBuf], hold: Option<&super::texts::Sources>) -> Vec<String> {
    bytes_digests_raw_held(paths, hold).into_iter().map(|d| d.map(|d| hex(&d)).unwrap_or_default()).collect()
}

/// Raw SHA-256 digests for `paths`, holding read bytes in `hold` when provided.
pub(in crate::code_rule_dsl::logic::plan) fn bytes_digests_raw_held(paths: &[PathBuf], hold: Option<&super::texts::Sources>) -> Vec<Option<[u8; 32]>> {
    use crate::content_store::observe::{DigestRead, DigestStep};
    use rayon::prelude::*;
    let steps: Vec<DigestStep> = super::observe(|o| paths.iter().map(|p| o.digest_step(p)).collect());
    let hashed: Vec<Option<(u64, [u8; 32])>> = steps
        .par_iter()
        .zip(paths.par_iter())
        .map(|(s, path)| match s {
            DigestStep::Read(r) => {
                let bytes = r.read()?;
                let hashed = DigestRead::hashed(&bytes);
                if let Some(hold) = hold {
                    let s = r.stat();
                    hold.keep(path, crate::content_store::FileStat { size: s.size, mtime_ns: s.mtime_ns, inode: s.ino }, bytes);
                }
                Some(hashed)
            }
            DigestStep::Answered(_) => None,
        })
        .collect();
    super::observe(|o| {
        steps
            .into_iter()
            .zip(hashed)
            .map(|(s, h)| match s {
                DigestStep::Answered(d) => d,
                DigestStep::Read(r) => o.digest_read(r, h),
            })
            .collect()
    })
}
