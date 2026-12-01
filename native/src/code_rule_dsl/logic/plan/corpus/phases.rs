//! Phases over separate fact spaces (decision 0083 §1).
//!
//! A phase is a `.rerail` program that names itself and the relations it hands on:
//!
//! ```text
//! // typing/programs/struct.rerail                    // a later phase, or any rule
//! .phase struct                                   .decl struct__binds(m: symbol, x: symbol, t: symbol)
//! .export unit, def, binds                        r(m, x) :- struct__binds(m, x, _).
//! ```
//!
//! A program reads an earlier phase's export as `<phase>__<export>`. The corpus runner runs the phase first: its own
//! run of the same engine, in its own fact space (its program, its rules, its scratch), to its fixed point. The
//! reader sees only the exports, and only once that run has ended. A relation the phase does not export cannot be
//! read: it is not in the reader's space.
//!
//! **Exports name symbols, never nodes.** A node id names a position in one version of a file, so an edit renumbers
//! it; an export with a `node` column is refused.
//!
//! **A phase's state is its run's relations** (t32 stage 3, decision 0104). The phase's run keeps its relations as
//! every run does: the per-file memo, the kept strata, a session's resident rows. An unchanged phase is a run whose
//! parts are all kept; an edit is maintained by that run as any input change is. Its exports are its run's outputs,
//! handed to the reader as input rows, and the reader's run takes their delta as it takes any input's. There is no
//! store, record or version of a phase's own.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::super::{Error, Result};
use super::{Report, Typing};
use crate::code_rule_dsl::logic::front::{Literal, Program, Value};
use crate::code_rule_dsl::typing::file_local::Binding;

const SEP: &str = "__";

thread_local! {
    /// The phases whose runs are under way on this thread, outermost first: a phase reading a later phase's export
    /// runs that phase inside its own run, so a phase met again is a cycle.
    static RUNNING: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    /// While a phase runs, what it reads from earlier phases: worked out once (`facts`), and taken as it is by the
    /// phase's own run, which would otherwise run those phases again.
    static HANDED_DOWN: std::cell::RefCell<Vec<(String, std::sync::Arc<Facts>)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Phase 1's name (`sources.rerail`): run first, once for a run, by the runner (`corpus::run_observed`), not as a phase a
/// program's reads start.
pub(super) const SOURCES: &str = "sources";

/// What phase 1 handed on, for the run that ran it and every phase run inside that run: its documents are theirs.
#[derive(Clone)]
pub(super) struct PhaseOne {
    /// The tree it read, and its grammar: a run of another tree or grammar (phase 0's) does not take its documents.
    pub(super) root: PathBuf,
    pub(super) label: String,
    /// The source files it made documents of, `(path, grammar, content)`, in the order given.
    pub(super) documents: Vec<(String, String, String)>,
    /// The library documents the imports reached, `(canonical path, module, grammar, content)`.
    pub(super) libraries: Vec<(String, String, String, String)>,
    /// Its exports, as a reader of `sources__<export>` takes them.
    rows: BTreeMap<String, Vec<Vec<Value>>>,
}

thread_local! {
    static PHASE_ONE: std::cell::RefCell<Option<std::sync::Arc<PhaseOne>>> = const { std::cell::RefCell::new(None) };
}

/// Carries the phases under way, what they were handed and phase 1's result to a job on another thread
/// (`run_state`): a run there is inside the same phases, and takes the same documents.
pub(in crate::code_rule_dsl) fn carried(c: &mut crate::code_rule_dsl::logic::run_state::Capture) {
    c.cloned(&["RUNNING"], &RUNNING);
    c.cloned(&["HANDED_DOWN"], &HANDED_DOWN);
    c.cloned(&["PHASE_ONE"], &PHASE_ONE);
}

/// Holds phase 1's result for the run until dropped.
pub(super) struct PhaseOneHeld(Option<std::sync::Arc<PhaseOne>>);
impl PhaseOneHeld {
    pub(super) fn enter(one: PhaseOne) -> PhaseOneHeld {
        PhaseOneHeld(PHASE_ONE.with(|p| p.borrow_mut().replace(std::sync::Arc::new(one))))
    }
}
impl Drop for PhaseOneHeld {
    fn drop(&mut self) {
        PHASE_ONE.with(|p| *p.borrow_mut() = self.0.take());
    }
}

/// Phase 1's result, while a run that ran it is under way on this thread, if it read `root` in `label`.
pub(super) fn phase_one(root: &Path, label: &str) -> Option<std::sync::Arc<PhaseOne>> {
    PHASE_ONE.with(|p| p.borrow().clone()).filter(|o| o.root == root && o.label == label)
}

/// Hands phase `name`'s upstream facts to its run until dropped.
struct HandedDown;
impl HandedDown {
    fn enter(name: &str, facts: Facts) -> HandedDown {
        HANDED_DOWN.with(|h| h.borrow_mut().push((name.to_owned(), std::sync::Arc::new(facts))));
        HandedDown
    }
}
impl Drop for HandedDown {
    fn drop(&mut self) {
        HANDED_DOWN.with(|h| h.borrow_mut().pop());
    }
}

/// Marks `name`'s run under way until dropped.
struct Running;
impl Running {
    fn enter(name: &str) -> Result<Running> {
        RUNNING.with(|r| {
            let mut r = r.borrow_mut();
            if r.iter().any(|n| n == name) {
                return Err(Error::Plan(format!("phases read each other: {} -> {name}", r.join(" -> "))));
            }
            r.push(name.to_owned());
            Ok(Running)
        })
    }
}
impl Drop for Running {
    fn drop(&mut self) {
        RUNNING.with(|r| {
            r.borrow_mut().pop();
        });
    }
}

/// What a program says of itself as a phase: its name and its exports.
pub struct Declared {
    pub(crate) name: String,
    pub exports: Vec<String>,
}

/// The phase `prog` declares (`.phase NAME`, `.export a, b`), if any.
pub fn declared(prog: &Program) -> Option<Declared> {
    let setting = |key: &str| prog.settings.iter().filter(|(k, _)| k == key).map(|(_, v)| v.trim().to_owned()).collect::<Vec<_>>();
    let name = setting("phase").into_iter().next()?;
    let list = |key: &str| setting(key).iter().flat_map(|v| v.split(',').map(|e| e.trim().trim_end_matches('.').to_owned()).collect::<Vec<_>>()).filter(|e| !e.is_empty()).collect::<Vec<_>>();
    Some(Declared { name, exports: list("export") })
}

/// The phase program `name`, with its `#include`s read in: the first of `candidates` that exists (`parsed`'s text).
fn source(name: &str, dir: Option<&Path>) -> Result<Option<String>> {
    Ok(parsed(name, dir)?.map(|read| read.0.clone()))
}

/// The phase program `name`'s text (`source`) and program (`rr::parse`), kept by the thread's session while its file
/// and every file its text includes read as they did (`session::kept_phase`, decision 0729): each program of a check
/// read and lowered every phase program it reads again, and so did each check of them (`checked`).
fn parsed(name: &str, dir: Option<&Path>) -> Result<Option<super::session::PhaseProgram>> {
    let Some(path) = locate(name, dir) else {
        return Ok(None);
    };
    if let Some(kept) = super::session::kept_phase(&path) {
        return Ok(Some(kept));
    }
    let raw = std::fs::read_to_string(&path).map_err(|e| Error::Plan(format!("{}: {e}", path.display())))?;
    let read = std::iter::once(path.clone()).chain(crate::code_rule_dsl::logic::rr::included_files(&raw)?);
    let files: Vec<crate::code_rule_dsl::logic::rr::LibraryFile> = read.map(|p| crate::code_rule_dsl::logic::rr::LibraryFile::now(&p)).collect();
    let src = crate::code_rule_dsl::logic::settings::program_text(&path).map_err(Error::Plan)?;
    let program = crate::code_rule_dsl::logic::rr::parse(&src)?;
    let kept = std::sync::Arc::new((src, program));
    super::session::keep_phase(path, files, std::sync::Arc::clone(&kept));
    Ok(Some(kept))
}

/// The engine's own phase programs' directory: where a phase is found when no `phase_dir` is given (`locate`), and
/// where phase 0 finds the phases a program names (`phase0::phase_lib`).
pub(super) fn builtin_dir() -> PathBuf {
    rerail_store::source_tree::native().join("src/code_rule_dsl/typing/programs")
}

/// The rule library's phase programs' directory (decision 0710): a language's or framework's phases (`py_names`,
/// `tsx_names`, `points_to`, `node_resolve`) are the library's, beside the libraries that read them.
pub(super) fn library_dir() -> PathBuf {
    crate::code_rule_dsl::logic::rr::library().join("phases")
}

/// The directories a phase program is found in, in order: the library's, then the engine's own. No name is in both
/// (`phase_programs_are_in_one_directory`), so phase 0, which asks both, loads one.
pub fn dirs() -> [PathBuf; 2] {
    [library_dir(), builtin_dir()]
}

/// The file of phase program `name` (`source`).
fn locate(name: &str, dir: Option<&Path>) -> Option<PathBuf> {
    candidates(name, dir).into_iter().find(|p| p.exists())
}

/// Where a phase program `name` is looked for, in order: `dir`, then `dirs`.
fn candidates(name: &str, dir: Option<&Path>) -> Vec<PathBuf> {
    dir.map(Path::to_path_buf).into_iter().chain(dirs()).map(|d| d.join(format!("{name}.rerail"))).collect()
}

/// The files of every phase program `programs` may read, and of the phases those may read: each phase's `.rerail` and
/// its `#include`s. A run of a phased program is a function of them too, so the whole-run cutoff names them
/// (O-cutoff-phases).
///
/// Read off the texts' declarations (`rr::declared_names`), nothing lowered: lowering the main program to find
/// them was 2.7 s of a one-file edit. A relation declared `<phase>__<x>`, for a phase program, names that phase:
/// a superset of what `wanted` finds (it also counts one a rule of the reader makes), so the record names as many
/// files or more, and the record and its check list them the same way.
/// `read`: the programs' texts, read once by the run (`Texts::names`); a phase program found here is read here.
/// With the places looked in before each one found (or every place, for a phase found nowhere): a phase program
/// appearing there is another run (decision 0275: the whole-run cutoff checks them as files that must still be
/// missing).
pub(super) fn phase_files(read: &[crate::code_rule_dsl::logic::rr::TextNames], dir: Option<&Path>) -> Result<(Vec<PathBuf>, Vec<PathBuf>)> {
    let (mut seen, mut out, mut missed) = (BTreeSet::new(), Vec::new(), Vec::new());
    let mut todo: Vec<(Vec<String>, Option<String>)> = read.iter().map(|t| (t.names.clone(), t.phase.clone())).collect();
    while let Some((names, own)) = todo.pop() {
        let phases: BTreeSet<&str> = names
            .iter()
            .filter_map(|rel| rel.split_once(SEP))
            .filter(|(phase, export)| !phase.is_empty() && !export.is_empty() && own.as_deref() != Some(*phase) && !phase.starts_with("rr_"))
            .map(|(phase, _)| phase)
            .collect();
        for name in phases {
            if !seen.insert(name.to_owned()) {
                continue;
            }
            let looked = candidates(name, dir);
            let found = looked.iter().position(|p| p.exists());
            missed.extend(looked[..found.unwrap_or(looked.len())].iter().cloned());
            let Some(path) = found.map(|k| looked[k].clone()) else { continue };
            let raw = std::fs::read_to_string(&path).map_err(|e| Error::Plan(format!("{}: {e}", path.display())))?;
            out.extend(crate::code_rule_dsl::logic::rr::included_files(&raw)?);
            out.push(path);
            if let Some(src) = source(name, dir)? {
                todo.push(crate::code_rule_dsl::logic::rr::declared_names(&src)?);
            }
        }
    }
    Ok((out, missed))
}

/// The relations `prog` reads from earlier phases, by phase: `(the reader's relation, the export)`. A relation named
/// `<phase>__<x>` that no rule of `prog` makes, where `<phase>` is a phase program.
///
/// Only the reads an output reaches: a library a program includes for one rule may hold rules that read a phase no
/// output needs (`lib/django.rerail` includes python/calls.rerail for `call_arg`, and calls.rerail's points-to reads
/// `points_to`), and that phase would run at every run and every edit for nothing. A phase's run names as outputs the
/// exports its reader reads (`facts`); a phase program read as it is, with none, reaches from all its exports. A
/// program that names neither reads all.
pub(super) fn wanted(prog: &Program, dir: Option<&Path>) -> Result<BTreeMap<String, Vec<(String, String)>>> {
    let made: BTreeSet<&str> = prog.rules.iter().map(|r| r.head.rel.as_str()).collect();
    let read: BTreeSet<&str> = prog.rules.iter().flat_map(|r| r.body.iter().filter_map(Literal::atom).map(|a| a.rel.as_str())).collect();
    let declared_here = declared(prog);
    let roots: Vec<&str> = if prog.outputs.is_empty() { declared_here.iter().flat_map(|d| d.exports.iter().map(String::as_str)).collect() } else { prog.outputs.iter().map(String::as_str).collect() };
    let reached = (!roots.is_empty()).then(|| reached_from(prog, roots));
    let own = declared_here.as_ref().map(|d| d.name.as_str());
    let mut out: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    let candidates = read.into_iter().filter(|r| !made.contains(r) && prog.decls.contains_key(*r) && reached.as_ref().is_none_or(|s| s.contains(r)));
    for (rel, (phase, export)) in candidates.filter_map(|rel| Some((rel, other_phases_export(rel, own)?))) {
        if parsed(phase, dir)?.is_some() {
            out.entry(phase.to_owned()).or_default().push((rel.to_owned(), export.to_owned()));
        }
    }
    Ok(out)
}

/// The relations `prog`'s rules from `roots` read, `roots` with them.
fn reached_from<'p>(prog: &'p Program, roots: Vec<&'p str>) -> BTreeSet<&'p str> {
    let mut reads_of: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for r in &prog.rules {
        reads_of.entry(r.head.rel.as_str()).or_default().extend(r.body.iter().filter_map(Literal::atom).map(|a| a.rel.as_str()));
    }
    let (mut seen, mut todo) = (BTreeSet::new(), roots);
    while let Some(r) = todo.pop() {
        if seen.insert(r) {
            todo.extend(reads_of.get(r).into_iter().flatten().copied());
        }
    }
    seen
}

/// `rel` as `(phase, export)` where it names another phase's export: `<phase>__<export>`, both named, the phase not
/// the program's own (`own`) nor the engine's (`rr_`).
fn other_phases_export<'r>(rel: &'r str, own: Option<&str>) -> Option<(&'r str, &'r str)> {
    let (phase, export) = rel.split_once(SEP)?;
    let named = !phase.is_empty() && !export.is_empty();
    (named && own != Some(phase) && !phase.starts_with("rr_")).then_some((phase, export))
}

/// Whether `rel` names an earlier phase's export (`<phase>__<export>`): shared by every program of a run
/// (`corpus::combine` does not prefix it).
pub fn is_phased(rel: &str) -> bool {
    rel.split_once(SEP).is_some_and(|(p, e)| !p.is_empty() && !e.is_empty() && !p.starts_with("rr_") && !e.contains(SEP))
}

/// A batch of policies run one after another over one tree (`tools::run_policies`): while it is held, phase 1's runs
/// are kept by their inputs and taken again by a policy whose run has the same ones, and so is every later phase's
/// (`run_phase`). Nothing is kept past it, so an edit between batches is never missed.
///
/// The batch is one run of the frames' spaces too (O-store-single-program): its policies share one run token, as a
/// run's nested programs do. Each policy counted as its own run of the root's cross-file space, so a policy's kept
/// inputs, used once a batch, went unused for 43 of the space's runs and were collected (by recency, before decision 0227) by another
/// policy's write: the next batch found its kept inputs and its memo entries gone.
pub struct Batch(#[allow(dead_code)] super::UnderWay, #[allow(dead_code)] Reading);

type BatchRuns = std::collections::HashMap<[u8; 32], (PhaseOne, Vec<(String, usize)>)>;

static BATCH: std::sync::Mutex<Option<BatchRuns>> = std::sync::Mutex::new(None);

impl Batch {
    pub fn enter() -> Batch {
        *BATCH.lock().expect("the batch's phase runs") = Some(BatchRuns::new());
        *BATCH_PHASES.lock().expect("the batch's phase runs") = Some(Default::default());
        super::session::batch_begins();
        Batch(super::UnderWay::enter(), Reading::enter())
    }

    fn active() -> bool {
        BATCH.lock().expect("the batch's phase runs").is_some()
    }

    fn get(key: &[u8; 32]) -> Option<(PhaseOne, Vec<(String, usize)>)> {
        BATCH.lock().expect("the batch's phase runs").as_ref().and_then(|runs| runs.get(key).cloned())
    }

    fn put(key: [u8; 32], run: (PhaseOne, Vec<(String, usize)>)) {
        if let Some(runs) = BATCH.lock().expect("the batch's phase runs").as_mut() {
            runs.insert(key, run);
        }
    }
}

impl Drop for Batch {
    fn drop(&mut self) {
        *BATCH.lock().expect("the batch's phase runs") = None;
        *BATCH_PHASES.lock().expect("the batch's phase runs") = None;
        *BATCH_PLANS.lock().expect("the batch's plans") = None;
    }
}

/// While one is held, the reads made outside a run (a combined program, `combine_stored`; a rule file's tape was one
/// too until the lean parser read it, decision 0275) share one handle on the tape cache (`reading_store`): each had opened the store and closed it,
/// and the close of the store's last handle closes every thread's connection to it (`ContentStore`'s drop). A warm
/// batch spent 514 of 7,850 samples so, a file at a time. A batch holds one; so does a program's reading.
pub struct Reading(());

/// The holders under way, and the handle they share: the tape cache's path, and the store there (`None`: none).
static READING: std::sync::Mutex<(usize, Option<(std::path::PathBuf, Option<std::sync::Arc<crate::content_store::ContentStore>>)>)> = std::sync::Mutex::new((0, None));

impl Reading {
    pub fn enter() -> Reading {
        READING.lock().expect("the reading store").0 += 1;
        Reading(())
    }
}

impl Drop for Reading {
    fn drop(&mut self) {
        let held = {
            let mut r = READING.lock().expect("the reading store");
            r.0 -= 1;
            if r.0 == 0 { r.1.take() } else { None }
        };
        drop(held);
    }
}

/// The tape cache, for a read outside a run: the handle the holders share (`Reading`), opened at the first read; with
/// none under way, or another tape cache this thread's (a test's own), one opened for the read.
pub(in crate::code_rule_dsl) fn reading_store() -> Option<std::sync::Arc<crate::content_store::ContentStore>> {
    let path = super::tape_cache_path();
    let mut r = READING.lock().expect("the reading store");
    if r.0 > 0 {
        match (&r.1, &path) {
            (Some((held, store)), Some(path)) if held == path => return store.clone(),
            (None, Some(path)) => {
                let store = crate::content_store::ContentStore::open(path).ok().map(std::sync::Arc::new);
                r.1 = Some((path.clone(), store.clone()));
                return store;
            }
            _ => {}
        }
    }
    drop(r);
    path.and_then(|p| crate::content_store::ContentStore::open(&p).ok()).map(std::sync::Arc::new)
}

/// The memo plans of the batch's runs so far, by root (O-store-single-program).
static BATCH_PLANS: std::sync::Mutex<Option<std::collections::HashMap<String, Vec<[u8; 32]>>>> = std::sync::Mutex::new(None);

/// The plans a run's manifest over `root` names besides its own (`plan`) and `also`: under a batch, its earlier runs'
/// over the root, and this run's are added. Each policy recorded its own manifest, and collection keeps the plans of a
/// root's last `protected_runs` (2): of a 44-policy batch, 42 plans were dead at the next decision, their memo spaces
/// dropped, and the next batch found a hit's memo entry gone. The batch is one run of the root. `None` outside a
/// batch.
pub(super) fn batch_plans(root: &str, plan: [u8; 32], also: &[[u8; 32]]) -> Option<Vec<[u8; 32]>> {
    let mut all = BATCH_PLANS.lock().expect("the batch's plans");
    if !Batch::active() {
        return None;
    }
    let plans = all.get_or_insert_with(Default::default).entry(root.to_owned()).or_default();
    let earlier: Vec<[u8; 32]> = plans.iter().filter(|p| **p != plan && !also.contains(p)).copied().collect();
    for p in std::iter::once(&plan).chain(also) {
        if !plans.contains(p) {
            plans.push(*p);
        }
    }
    Some(earlier)
}

/// One phase's run, as the reader's run reports it.
pub struct PhaseRun {
    pub name: String,
    pub report: Report,
    /// The rows of each export its reader read (a run a batch shares makes the others' too, `run_phase`).
    pub exports: Vec<(String, usize)>,
}

pub(crate) type Facts = BTreeMap<String, Vec<Vec<Value>>>;

/// The facts `prog` reads from earlier phases (`<phase>__<export>`), each phase run first in its own space, and the
/// phases' runs, in the order they ran.
pub(crate) fn facts(prog: &Program, root: &Path, scratch: &Path, modes: &str, binding: Binding, chunk_nodes: usize, typing: &Typing, options: &serde_json::Value) -> Result<(Facts, Vec<PhaseRun>)> {
    // A phase's own run: its upstream facts were worked out by the run that started it.
    if let Some(f) = handed_down_to(prog) {
        return Ok((f, Vec::new()));
    }
    let (mut facts, mut runs) = (Facts::new(), Vec::new());
    // The constants' own run (`constants::derive`) reads no phase: its relations are made from no document, and a
    // phase's exports are the run's inputs, never a constant. Run under its options, a phase would be a constants
    // run itself, writing none of its exports.
    if options.get(super::constants::OWN).is_some() {
        return Ok((facts, runs));
    }
    let dir = options.get("phase_dir").and_then(|v| v.as_str()).map(PathBuf::from);
    let site = Site { root, scratch, modes, binding, chunk_nodes, typing, options, dir: dir.as_deref() };
    for (name, reads) in wanted(prog, dir.as_deref())? {
        // Phase 1 ran before any phase, for the run (`PhaseOne`): its exports are handed on as it left them. A run
        // that did not run it (given its files, or with `RERAIL_SOURCES_PHASE=off`) reads none.
        if name == SOURCES {
            hand_on(&reads, &PHASE_ONE.with(|p| p.borrow().as_ref().map(|o| o.rows.clone())).unwrap_or_default(), &mut facts);
            continue;
        }
        let (rows, upstream, own) = run_phase(prog, &name, &reads, &site)?;
        list_once(&mut runs, upstream);
        { let _s = crate::code_rule_dsl::logic::profile::span(|| format!("phase {name}: handed on")); hand_on(&reads, &rows, &mut facts); }
        runs.push(own);
    }
    Ok((facts, runs))
}

/// The facts handed down to `prog`'s run where it is the phase whose run is under way: its upstream phases' exports.
fn handed_down_to(prog: &Program) -> Option<Facts> {
    let me = declared(prog)?;
    HANDED_DOWN.with(|h| h.borrow().last().filter(|(n, _)| *n == me.name).map(|(_, f)| Facts::clone(f)))
}

/// `more`'s runs added to `runs`, each phase listed once (its first run).
fn list_once(runs: &mut Vec<PhaseRun>, more: Vec<PhaseRun>) {
    for r in more {
        if !runs.iter().any(|x| x.name == r.name) {
            runs.push(r);
        }
    }
}

/// Where a reader's phases run: its tree, its scratch, its run's settings, and where phase programs are found.
struct Site<'a> {
    root: &'a Path,
    scratch: &'a Path,
    modes: &'a str,
    binding: Binding,
    chunk_nodes: usize,
    typing: &'a Typing,
    options: &'a serde_json::Value,
    dir: Option<&'a Path>,
}

/// A phase's exports' rows, by export.
type Rows = BTreeMap<String, Vec<Vec<Value>>>;

/// A phase's run for a reader (`run_phase`): its exports' rows, the runs of the phases it read, and its own run.
type PhaseExports = (std::sync::Arc<Rows>, Vec<PhaseRun>, PhaseRun);

/// Phase `name`'s run for `prog`, which reads `reads` of its exports: the exports' rows, the runs of the phases it read
/// (they ran first, inside its run: struct, then types), and its own run.
///
/// Within a batch (`Batch`, decision 0728), a phase runs once for all the batch's programs that read it over the same
/// documents and settings: a run that made every export `prog` reads is taken again; else the phase runs with those and
/// every export the batch's and the session's readers of it read before (`Shared::exports`), so the next reader takes
/// it. An export's rows are the same whichever others the run makes: the rules an export reaches are the same.
fn run_phase(prog: &Program, name: &str, reads: &[(String, String)], site: &Site<'_>) -> Result<PhaseExports> {
    // An earlier phase that reads a phase of its own runs that one first, inside its run (struct, then types).
    let _running = Running::enter(name)?;
    let (src, program, mut handed) = phase_program(prog, name, reads, site.dir)?;
    let wanted: BTreeSet<String> = reads.iter().map(|(_, e)| e.clone()).collect();
    let shared = Shared::of(name, &src, &handed, site);
    if let Some(found) = shared.as_ref().and_then(|s| s.taken(&wanted)) {
        crate::code_rule_dsl::logic::profile::decision("a phase a batch's programs share (decision 0728)", || format!("{name}: the batch's run with {} exports, taken again", found.exports.len()));
        return Ok(found.again(&wanted));
    }
    // The phase's run: its own program, its own scratch, the exports it makes written as its outputs (decision 0702).
    // An export no reader reads is no output, so preparation drops it and every rule only it reached, and an earlier
    // phase only it read does not run.
    let exports: Vec<String> = shared.as_ref().map_or_else(|| wanted.clone(), |s| s.exports(&wanted)).into_iter().collect();
    handed.outputs.extend(exports.iter().cloned());
    let (rows, upstream_runs, report) = phase_run(name, &program, &handed, &exports, site)?;
    let own = PhaseRun { name: name.to_owned(), report, exports: counted(&wanted, &rows) };
    if let Some(shared) = &shared {
        shared.keep(SharedRun { exports: exports.into_iter().collect(), rows: rows.clone(), upstream: upstream_runs.iter().map(Ran::of).collect(), own: Ran::of(&own) });
    }
    Ok((rows, upstream_runs, own))
}

/// Phase `name`'s program for reader `prog` (which reads `reads` of its exports), checked (`checked`): its text, the
/// program, and the program as its run is given it, in the reader's language where it names none. Its exports are its
/// outputs: the program read, given them (decision 0249), not its text with an `.output` after it read again. A phase
/// naming no language runs in its reader's (as phase 1 does): a library read by programs of several languages
/// (tsx/names.rerail, by TypeScript's and Vue's) resolves over the reader's documents (decision 0665). The reader's
/// dialect is in the options both runs share.
fn phase_program(prog: &Program, name: &str, reads: &[(String, String)], dir: Option<&Path>) -> Result<(String, Program, Program)> {
    let read = parsed(name, dir)?.expect("a phase program");
    let (src, program) = (read.0.clone(), read.1.clone());
    checked(prog, name, &program, reads, dir)?;
    let mut handed = program.clone();
    if !handed.settings.iter().any(|(k, _)| k == "language")
        && let Some(language) = prog.settings.iter().find(|(k, _)| k == "language")
    {
        handed.settings.push(language.clone());
    }
    Ok((src, program, handed))
}

/// Phase `name`'s run of `handed` (`program` with its outputs, `exports`): the phases it reads run first, as far as
/// its exports reach, and handed down to it; then its exports' rows as it wrote them, the phases' runs, and its report.
fn phase_run(name: &str, program: &Program, handed: &Program, exports: &[String], site: &Site<'_>) -> Result<(std::sync::Arc<Rows>, Vec<PhaseRun>, Report)> {
    let (upstream, upstream_runs) = self::facts(handed, site.root, site.scratch, site.modes, site.binding, site.chunk_nodes, site.typing, site.options)?;
    let _down = HandedDown::enter(name, upstream);
    let out = site.scratch.join(format!("phase-{name}"));
    let report = {
        // The phase's own run, its jobs' spans under it (`profile::span_at`).
        let _s = crate::code_rule_dsl::logic::profile::span(|| format!("phase {name}: run"));
        super::run_read(handed, site.root, &out, site.modes, site.binding, site.chunk_nodes, site.typing, site.options)?
    };
    let _s = crate::code_rule_dsl::logic::profile::span(|| format!("phase {name}: its exports read"));
    Ok((std::sync::Arc::new(read_exports(name, program, exports, &out)?), upstream_runs, report))
}

/// Each of `exports` with its rows' count in `rows`.
fn counted(exports: &BTreeSet<String>, rows: &Rows) -> Vec<(String, usize)> {
    exports.iter().map(|e| (e.clone(), rows.get(e).map_or(0, Vec::len))).collect()
}

/// Refuses phase program `program` (phase `name`) for reader `prog`, which reads `reads` of its exports, where it is no
/// phase of that name, an export names a node or is keyed by no symbol, the reader reads no export of it or reads one
/// with other columns, or it loads documents where its reader does.
fn checked(prog: &Program, name: &str, program: &Program, reads: &[(String, String)], dir: Option<&Path>) -> Result<()> {
    // A later phase sees the libraries only through what earlier ones hand on (0083 §1: P3 loads nothing).
    if derives_load(prog) && loads_documents(program, dir, &mut BTreeSet::new())? {
        return Err(Error::Plan(format!("a program reading phase {name}, whose fixed point loaded documents, loads documents itself: it reads the libraries through {name}'s exports")));
    }
    let declared = declared(program).ok_or_else(|| Error::Plan(format!("{name}.rerail: no `.phase {name}`")))?;
    if declared.name != name {
        return Err(Error::Plan(format!("{name}.rerail says `.phase {}`", declared.name)));
    }
    for export in &declared.exports {
        checked_export(name, program, export)?;
    }
    reads.iter().try_for_each(|(rel, export)| checked_read(name, prog, program, &declared, rel, export))
}

/// Refuses export `export` of phase program `program` where it names a node or is keyed by no symbol.
fn checked_export(name: &str, program: &Program, export: &str) -> Result<()> {
    let cols = program.decls.get(export).ok_or_else(|| Error::Plan(format!("{name}.rerail exports {export}, which it does not declare")))?;
    if let Some((c, _)) = cols.iter().find(|(_, t)| t == "node") {
        return Err(Error::Plan(format!("{name}.rerail exports {export}, whose column {c} is a node: an export names symbols, which an edit does not renumber")));
    }
    if cols.first().is_none_or(|(_, t)| t != "symbol" && t != "sym") {
        return Err(Error::Plan(format!("{name}.rerail exports {export}: its first column, the row's granule, must be a symbol")));
    }
    Ok(())
}

/// Refuses the reader's relation `rel`, read as phase `name`'s export `export`, where the phase does not export it or
/// its columns are not the export's.
fn checked_read(name: &str, prog: &Program, program: &Program, declared: &Declared, rel: &str, export: &str) -> Result<()> {
    if !declared.exports.iter().any(|e| e == export) {
        return Err(Error::Plan(format!("{rel}: phase {name} does not export {export} (a phase's other relations are its own)")));
    }
    let (want, have) = (&program.decls[export], &prog.decls[rel]);
    let ty = |t: &str| if t == "sym" { "symbol".to_owned() } else if t == "int" { "number".to_owned() } else { t.to_owned() };
    if want.len() != have.len() || want.iter().zip(have).any(|((_, a), (_, b))| ty(a) != ty(b)) {
        return Err(Error::Plan(format!("{rel}: {} columns, where phase {name}'s {export} has {}", have.len(), want.len())));
    }
    Ok(())
}

/// A phase's run as its batch keeps it (`run_phase`): the exports it made and their rows, and the runs it reported (the
/// phases it read, then its own).
#[derive(Clone)]
struct SharedRun {
    exports: BTreeSet<String>,
    rows: std::sync::Arc<Rows>,
    upstream: Vec<Ran>,
    own: Ran,
}

impl SharedRun {
    /// The run, taken again by a reader of `wanted`: its rows, and its runs as the reader reports them.
    fn again(self, wanted: &BTreeSet<String>) -> PhaseExports {
        let own = PhaseRun { exports: counted(wanted, &self.rows), ..self.own.again() };
        (self.rows, self.upstream.iter().map(Ran::again).collect(), own)
    }
}

/// What a reader's report keeps of a phase's run it takes again: its name and exports, and what its record names (the
/// plans its runs used, decision 0183, and what they consulted).
#[derive(Clone)]
struct Ran {
    name: String,
    exports: Vec<(String, usize)>,
    plans: Vec<[u8; 32]>,
    consulted: Vec<(String, String, String)>,
}

impl Ran {
    fn of(run: &PhaseRun) -> Ran {
        Ran { name: run.name.clone(), exports: run.exports.clone(), plans: run.report.plans.clone(), consulted: run.report.consulted.clone() }
    }

    fn again(&self) -> PhaseRun {
        PhaseRun { name: self.name.clone(), report: Report { plans: self.plans.clone(), consulted: self.consulted.clone(), ..Report::default() }, exports: self.exports.clone() }
    }
}

/// The batch's phase runs, by `Shared::run`: `None` outside a batch.
static BATCH_PHASES: std::sync::Mutex<Option<std::collections::HashMap<[u8; 32], SharedRun>>> = std::sync::Mutex::new(None);

/// A phase's run under a batch (`run_phase`): its key among the batch's runs (the phase's, the documents phase 1 gave and
/// what was handed down to the run that reads it), and the phase's key among the session's (its program, settings, tree
/// and options).
struct Shared {
    run: [u8; 32],
    phase: [u8; 32],
}

impl Shared {
    /// Phase `name`'s (its text `src`, run as `handed`) at `site`; `None` outside a batch.
    fn of(name: &str, src: &str, handed: &Program, site: &Site<'_>) -> Option<Shared> {
        use sha2::Digest as _;
        if !Batch::active() {
            return None;
        }
        let mut hash = sha2::Sha256::new();
        for part in [name, src, &format!("{:?}", handed.settings), &site.root.display().to_string(), site.modes, &format!("{:?}", site.binding), &site.chunk_nodes.to_string(), &format!("{:?}", site.typing), &site.options.to_string()] {
            hash.update(part.as_bytes());
            hash.update(b"\0");
        }
        let phase: [u8; 32] = hash.finalize().into();
        let mut hash = sha2::Sha256::new();
        hash.update(phase);
        hash.update(handed_down_text().as_bytes());
        hash.update(b"\0");
        if let Some(one) = PHASE_ONE.with(|p| p.borrow().clone()) {
            hash.update(format!("{:?}\0{}\0{:?}\0{:?}", one.root, one.label, one.documents, one.libraries).as_bytes());
        }
        Some(Shared { run: hash.finalize().into(), phase })
    }

    /// The batch's run of the phase, where it made every export of `wanted`.
    fn taken(&self, wanted: &BTreeSet<String>) -> Option<SharedRun> {
        BATCH_PHASES.lock().expect("the batch's phase runs").as_ref()?.get(&self.run).filter(|s| wanted.is_subset(&s.exports)).cloned()
    }

    /// The exports the phase runs with for a reader of `wanted`: those, and those the batch's run of it made and the
    /// session's readers of it read (`session::phase_exports`).
    fn exports(&self, wanted: &BTreeSet<String>) -> BTreeSet<String> {
        let mut exports = super::session::phase_exports(self.phase, wanted);
        if let Some(had) = BATCH_PHASES.lock().expect("the batch's phase runs").as_ref().and_then(|runs| runs.get(&self.run)) {
            exports.extend(had.exports.iter().cloned());
        }
        exports
    }

    fn keep(&self, run: SharedRun) {
        if let Some(runs) = BATCH_PHASES.lock().expect("the batch's phase runs").as_mut() {
            runs.insert(self.run, run);
        }
    }
}

/// The facts handed down to the innermost phase under way on this thread (phase 1's `observer__source_file`), as text:
/// a phase's run is a function of them as of its program, so the whole-run cutoff keys its record by them too.
pub(super) fn handed_down_text() -> String {
    HANDED_DOWN.with(|h| h.borrow().last().map(|(n, f)| format!("{n}\0{f:?}")).unwrap_or_default())
}

/// Whether a phase's run is under way on this thread (its documents are its own: phase 1 does not run inside it).
pub(super) fn in_phase() -> bool {
    RUNNING.with(|r| !r.borrow().is_empty())
}

/// The innermost phase whose run is under way on this thread, if any: its facts are its own fact space's.
pub(super) fn current() -> Option<String> {
    RUNNING.with(|r| r.borrow().last().cloned())
}

/// Phase 1's program, the builtin one.
pub(super) fn sources_path() -> PathBuf {
    rerail_store::source_tree::native().join("src/code_rule_dsl/typing/programs/sources.rerail")
}

/// Phase 1, `sources` (decision 0104): the run's source files, each `(path, module, grammar, content digest)`, loaded
/// as documents by `sources.rerail`, its own run of the same engine, with the libraries their imports reach. What it hands
/// on is each file that became a document, `(path, grammar, content)`, in the order given, and each library document:
/// the later phases' documents.
pub(super) fn sources(
    files: &[(String, String, String, String)],
    // The texts the run read for `files`' digests, which this phase's builder borrows (decision 0300).
    texts: &super::texts::Sources,
    label: &str,
    root: &Path,
    scratch: &Path,
    modes: &str,
    binding: Binding,
    chunk_nodes: usize,
    typing: &Typing,
    options: &serde_json::Value,
) -> Result<(PhaseOne, PhaseRun)> {
    const NAME: &str = SOURCES;
    let _running = Running::enter(NAME)?;
    let dir = options.get("phase_dir").and_then(|v| v.as_str()).map(PathBuf::from);
    let src = source(NAME, dir.as_deref())?.expect("sources.rerail, a builtin phase program");
    // Within a batch of policies (`Batch`), a run over the same files, tree, language and options as an earlier one
    // is that one: phase 1 is a function of them (O-batch-phase-sources).
    let key = Batch::active().then(|| {
        use sha2::Digest as _;
        let mut hash = sha2::Sha256::new();
        for part in [src.as_str(), label, &root.display().to_string(), modes, &format!("{binding:?}"), &chunk_nodes.to_string(), &format!("{typing:?}"), &options.to_string()] {
            hash.update(part.as_bytes());
            hash.update(b"\0");
        }
        for (p, m, g, c) in files {
            for part in [p, m, g, c] {
                hash.update(part.as_bytes());
                hash.update(b"\0");
            }
        }
        <[u8; 32]>::from(hash.finalize())
    });
    if let Some(found) = key.and_then(|k| Batch::get(&k)) {
        crate::code_rule_dsl::logic::profile::decision("phase 1 (sources.rerail)", || "the batch's run of the same files, taken again".into());
        let (one, exports) = found;
        return Ok((one, PhaseRun { name: NAME.to_owned(), report: Report::default(), exports }));
    }
    let program = crate::code_rule_dsl::logic::rr::parse(&src)?;
    let declared = declared(&program).ok_or_else(|| Error::Plan(format!("{NAME}.rerail: no `.phase {NAME}`")))?;
    // Its documents are those it loads: it is given no file of its own, and its language is the run's. The program
    // read, given that language and its exports as its outputs (decision 0249), not its text with directives after it.
    let mut handed = program.clone();
    handed.settings.push(("language".to_owned(), label.to_owned()));
    handed.outputs.extend(declared.exports.iter().cloned());
    let mut options = options.clone();
    if let Some(o) = options.as_object_mut() {
        o.insert("inputFiles".to_owned(), serde_json::Value::Array(Vec::new()));
    } else {
        options = serde_json::json!({ "inputFiles": [] });
    }
    // The observer's facts: stated, handed down as a phase's exports are (they are its inputs, not its program).
    let stated: Vec<Vec<Value>> = files.iter().map(|(p, m, g, c)| vec![Value::Str(p.clone().into()), Value::Str(m.clone().into()), Value::Str(g.clone().into()), Value::Str(c.clone().into())]).collect();
    let _down = HandedDown::enter(NAME, Facts::from([("observer__source_file".to_owned(), stated)]));
    let out = scratch.join(format!("phase-{NAME}"));
    let report = {
        let _s = crate::code_rule_dsl::logic::profile::span(|| format!("phase {NAME}: run"));
        super::run_read_handing(&handed, Some(texts), root, &out, modes, binding, chunk_nodes, typing, &options)?
    };
    let rows = { let _s = crate::code_rule_dsl::logic::profile::span(|| format!("phase {NAME}: its exports read")); read_exports(NAME, &program, &declared.exports, &out)? };
    let text = |v: &Value| match v {
        Value::Str(s) => Some(s.to_string()),
        // A path is text: an atom (decision 0270) is none.
        Value::Int(_) | Value::Branded(_) => None,
    };
    let made: std::collections::HashSet<String> = rows.get("document").into_iter().flatten().filter_map(|r| r.first().and_then(text)).collect();
    let documents: Vec<(String, String, String)> = files.iter().filter(|(p, _, _, _)| made.contains(p)).map(|(p, _, g, c)| (p.clone(), g.clone(), c.clone())).collect();
    let mut libraries: Vec<(String, String, String, String)> = rows
        .get("library")
        .into_iter()
        .flatten()
        .filter_map(|r| match r.as_slice() {
            [p, m, g, c] => Some((text(p)?, text(m)?, text(g)?, text(c)?)),
            _ => None,
        })
        .collect();
    libraries.sort();
    libraries.dedup_by(|a, b| a.0 == b.0);
    let exports: Vec<(String, usize)> = declared.exports.iter().map(|e| (e.clone(), rows.get(e).map_or(0, Vec::len))).collect();
    let one = PhaseOne { root: root.to_path_buf(), label: label.to_owned(), documents, libraries, rows };
    if let Some(k) = key {
        Batch::put(k, (one.clone(), exports.clone()));
    }
    Ok((one, PhaseRun { name: NAME.to_owned(), report, exports }))
}

/// Whether a program loads documents into its fixed point (a `load` rule, decision 0065 §2a).
fn derives_load(prog: &Program) -> bool {
    prog.rules.iter().any(|r| r.head.rel == "load")
}

/// Whether phase program `program`'s fixed point, or an earlier phase's it reads, loads documents (`seen`: the
/// phases looked at, so a cycle, refused when the phases run, ends here).
fn loads_documents(program: &Program, dir: Option<&Path>, seen: &mut BTreeSet<String>) -> Result<bool> {
    if derives_load(program) {
        return Ok(true);
    }
    for (name, _) in wanted(program, dir)? {
        if !seen.insert(name.clone()) {
            continue;
        }
        let read = parsed(&name, dir)?.expect("a phase program");
        if loads_documents(&read.1, dir, seen)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// A phase's exports, as its run wrote them in `out` (which goes): each row's values as the export's columns are
/// declared, read from the outputs' image (`output::Outputs`), nothing parsed.
fn read_exports(name: &str, program: &Program, exports: &[String], out: &Path) -> Result<BTreeMap<String, Vec<Vec<Value>>>> {
    use crate::code_rule_dsl::logic::plan::output;
    let outputs = output::Outputs::open(out).map_err(|e| Error::Plan(format!("phase {name}: {}: {e}", out.display())))?;
    let mut rows: BTreeMap<String, Vec<Vec<Value>>> = BTreeMap::new();
    for export in exports {
        let rel = outputs.get(export).ok_or_else(|| Error::Plan(format!("phase {name}: {export}: not in its outputs (in {}, which holds {:?})", out.display(), outputs.names())))?;
        let types: Vec<&str> = program.decls[export.as_str()].iter().map(|(_, t)| t.as_str()).collect();
        if rel.width() != types.len() {
            return Err(Error::Plan(format!("phase {name}: {export}: {} columns, not {}", rel.width(), types.len())));
        }
        let mut read = Vec::with_capacity(rel.len());
        for row in rel.rows() {
            let values = row
                .values()
                .zip(&types)
                .map(|(v, t)| match (v, *t) {
                    (output::Value::Text(s), _) => Ok(Value::Str(s.to_owned().into())),
                    (v, "symbol" | "sym") => Err(Error::Plan(format!("phase {name}: {export}: a symbol column holds {v:?}"))),
                    (v, _) => v.int().map(Value::Int).ok_or_else(|| Error::Plan(format!("phase {name}: {export}: not a number: {v:?}"))),
                })
                .collect::<Result<Vec<_>>>()?;
            read.push(values);
        }
        rows.insert(export.clone(), read);
    }
    drop(outputs);
    let _ = std::fs::remove_dir_all(out);
    Ok(rows)
}

/// The rows of the exports `reads` names, as the reader's relations' values.
fn hand_on(reads: &[(String, String)], rows: &Rows, facts: &mut Facts) {
    for (rel, export) in reads {
        facts.entry(rel.clone()).or_default().extend(rows.get(export).into_iter().flatten().cloned());
    }
}

// Its tests run in the engine's test binary (its facade of this module mounts `tests.rs`): they read what the
// engine registers as it loads (the languages, their `.rerail` libraries).
