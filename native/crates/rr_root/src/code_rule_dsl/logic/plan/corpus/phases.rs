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

use rerail_blocks::vector::Vector;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use super::super::{Error, Result};
use super::{Report, Typing};
use crate::code_rule_dsl::logic::front::Value;
use crate::code_rule_dsl::logic::program_image::Version;
use crate::code_rule_dsl::logic::program_image::fields::ProgramFields;
use crate::code_rule_dsl::typing::file_local::Binding;

use crate::code_rule_dsl::logic::plan::phased::SEP;

/// The phases whose runs are under way, outermost first, in the run's context: a phase reading a later phase's export
/// runs that phase inside its own run, so a phase met again is a cycle. A run in a job is inside the same phases.
#[derive(Clone, Default)]
struct Phases(std::sync::Arc<Vec<String>>);

/// While a phase runs, what it reads from earlier phases, the innermost last, in the run's context: worked out once
/// (`facts`), and taken as it is by the phase's own run, which would otherwise run those phases again.
#[derive(Clone, Default)]
struct HandedDown(std::sync::Arc<Vec<(String, std::sync::Arc<Facts>)>>);

/// Phase 1's name (`sources.rerail`): run first, once for a run, by the runner (`corpus::run_observed`), not as a phase a
/// program's reads start.
pub(super) const SOURCES: &str = "sources";

/// What phase 1 handed on, for the run that ran it and every phase run inside that run: its documents are theirs.
#[derive(Clone)]
pub struct PhaseOne {
    /// The tree it read, and its grammar: a run of another tree or grammar (phase 0's) does not take its documents.
    pub(super) root: PathBuf,
    pub(super) label: String,
    /// The source files it made documents of, `(path, grammar, content)`, in the order given.
    pub documents: Vec<(String, String, String)>,
    /// The library documents the imports reached, `(canonical path, module, grammar, content)`.
    pub libraries: Vec<(String, String, String, String)>,
    /// The canonical paths of those read from their source (`source_library`): a program that reads that export
    /// takes these of the libraries as its documents.
    pub source_libraries: std::collections::BTreeSet<String>,
    /// Its exports, as a reader of `sources__<export>` takes them.
    rows: BTreeMap<String, Vec<Vec<Value>>>,
}

/// Phase 1's result, for the run that ran it and every phase and job inside that run (the run's context).
#[derive(Clone, Default)]
struct HeldPhaseOne(Option<std::sync::Arc<PhaseOne>>);

/// Holds phase 1's result for the run until dropped.
pub struct PhaseOneHeld {
    _one: crate::code_rule_dsl::logic::profile::Bound,
}
impl PhaseOneHeld {
    pub fn enter(one: PhaseOne) -> PhaseOneHeld {
        PhaseOneHeld { _one: crate::code_rule_dsl::logic::profile::bind(HeldPhaseOne(Some(std::sync::Arc::new(one)))) }
    }
}

/// Phase 1's result, while a run that ran it is under way here, if it read `root` in `label`.
pub fn phase_one(root: &Path, label: &str) -> Option<std::sync::Arc<PhaseOne>> {
    crate::code_rule_dsl::logic::profile::bound::<HeldPhaseOne>().0.filter(|o| o.root == root && o.label == label)
}

/// Hands phase `name`'s upstream facts to its run until dropped.
struct HandingDown {
    _handed: crate::code_rule_dsl::logic::profile::Bound,
}
impl HandingDown {
    fn enter(name: &str, facts: Facts) -> HandingDown {
        let mut handed = Vec::clone(&crate::code_rule_dsl::logic::profile::bound::<HandedDown>().0);
        handed.push((name.to_owned(), std::sync::Arc::new(facts)));
        HandingDown { _handed: crate::code_rule_dsl::logic::profile::bind(HandedDown(std::sync::Arc::new(handed))) }
    }
}

/// What an asked phase's rounds measure once (decision 0705): each round runs the same prepared program over the
/// same tree, so a statistic one round measured (a chunk mix's constants, `corpus::Own`) is a later round's, as a
/// later chunk of the mix reads the first chunk's within one run. Bound for the rounds' runs, by the measuring run's
/// key; outside them, nothing is kept.
#[derive(Clone, Default)]
pub struct RoundsMeasured(Option<std::sync::Arc<parking_lot::Mutex<std::collections::HashMap<String, std::sync::Arc<dyn std::any::Any + Send + Sync>>>>>);

impl RoundsMeasured {
    /// What an earlier round of the phase under way measured under `key`.
    pub fn get<T: Clone + Send + Sync + 'static>(key: &str) -> Option<T> {
        let kept = crate::code_rule_dsl::logic::profile::bound::<RoundsMeasured>().0?;
        let kept = kept.lock();
        kept.get(key)?.downcast_ref::<T>().cloned()
    }

    /// Keeps `value` under `key` for the later rounds of the phase under way; outside a phase's rounds, nothing.
    pub fn put<T: Send + Sync + 'static>(key: String, value: T) {
        if let Some(kept) = crate::code_rule_dsl::logic::profile::bound::<RoundsMeasured>().0 {
            kept.lock().insert(key, std::sync::Arc::new(value));
        }
    }
}

/// Marks `name`'s run under way until dropped.
struct Running {
    _phases: crate::code_rule_dsl::logic::profile::Bound,
}
impl Running {
    fn enter(name: &str) -> Result<Running> {
        let mut r = Vec::clone(&crate::code_rule_dsl::logic::profile::bound::<Phases>().0);
        if r.iter().any(|n| n == name) {
            return Err(Error::Plan(format!("phases read each other: {} -> {name}", r.join(" -> "))));
        }
        r.push(name.to_owned());
        Ok(Running { _phases: crate::code_rule_dsl::logic::profile::bind(Phases(std::sync::Arc::new(r))) })
    }
}

/// What a program says of itself as a phase: its name and its exports; and, for an asked phase (decision 0705), the
/// exports its rounds hand back to it (`.rounds ask_in, sym_in`) and how its exports are keyed (`.export asked_at by_path 1,
/// resolved by_key`), as written: `keyed` checks them.
pub struct Declared {
    pub(crate) name: String,
    /// The exports' names, as their readers read them (`<phase>__<export>`).
    pub exports: Vec<String>,
    /// Each export's relation in the program, where it is not the export's name (`asks_at as asked_at`).
    pub relations: BTreeMap<String, String>,
    /// The exports each round is handed back as the last round left them: none for a phase run once.
    pub rounds: Vec<String>,
    /// Each export written with a key after it (`asked_at by_path 1`), and its key's words.
    pub keyed: Vec<(String, Vec<String>)>,
}

impl Declared {
    /// The relation the program makes export `export` of.
    pub fn relation<'a>(&'a self, export: &'a str) -> &'a str {
        self.relations.get(export).map_or(export, String::as_str)
    }
}

/// The phase `prog` declares (`.phase NAME`, `.export a, b by_key`), if any.
pub fn declared(prog: &(impl ProgramFields + ?Sized)) -> Option<Declared> {
    let setting = |key: &str| prog.setting_values(key);
    let name = setting("phase").into_iter().next()?;
    let items = crate::code_rule_dsl::logic::plan::phased::export_items(&setting("export"));
    let exports = items.iter().map(|(_, e, _)| e.clone()).collect();
    let relations = items.iter().filter(|(r, e, _)| r != e).map(|(r, e, _)| (e.clone(), r.clone())).collect();
    let keyed = items.into_iter().filter(|(_, _, w)| !w.is_empty()).map(|(_, e, w)| (e, w)).collect();
    let rounds = setting("rounds").iter().flat_map(|r| r.split(',')).map(|r| r.trim().trim_end_matches('.').to_owned()).filter(|r| !r.is_empty()).collect();
    Some(Declared { name, exports, relations, rounds, keyed })
}


/// The most rounds an asked phase runs (decision 0705): a chain of re-exports this deep is an ask that makes a new key
/// from itself, and a run stopped short would hand on a partial answer, so it fails.
pub const MAX_ROUNDS: usize = 16;

/// How `program`'s exports are keyed (`.export R by_path [C]`, `.export R by_key [C]`, `phased::key_of`): `R` a symbol in
/// column 0, `C` another symbol column of it. Read off the program as lowered; `phased::declared_key` reads the same
/// line off the engine's phase programs' files, for a check outside a run.
fn keyed(name: &str, program: &(impl ProgramFields + ?Sized), declared: &Declared) -> Result<Vec<(String, crate::code_rule_dsl::logic::plan::phased::Keyed)>> {
    use crate::code_rule_dsl::logic::plan::phased::{Keyed, key_of};
    declared
        .keyed
        .iter()
        .map(|(rel, words)| {
            let line = format!("{rel} {}", words.join(" "));
            let keyed = key_of(words).map_err(|e| Error::Plan(format!("{name}.rerail: `.export {line}`: {e}")))?;
            let cols = program.columns_of(declared.relation(rel)).unwrap_or_default();
            if let Keyed::ByPath(Some(c)) | Keyed::ByKey(Some(c)) = keyed
                && (c == 0 || cols.get(c).is_none_or(|(_, t)| t != "symbol" && t != "sym"))
            {
                return Err(Error::Plan(format!("{name}.rerail: `.export {line}`: {rel}'s column {c} is not a symbol, which a key is")));
            }
            Ok((rel.clone(), keyed))
        })
        .collect()
}

/// The asks an asked phase's last run over `root` ended with (decision 0705), where its next run starts: an edit that
/// changes no ask then takes one round. Kept by the phase, its program's text and the root.
fn kept_asks_key(name: &str, src: &str, root: &Path) -> String {
    use sha2::Digest as _;
    let digest: [u8; 32] = sha2::Sha256::digest(src.as_bytes()).into();
    format!("asked-phase/v2:{name}:{}:{}", digest.iter().map(|b| format!("{b:02x}")).collect::<String>(), root.display())
}

fn encode_rows(rows: &[Vec<Value>]) -> Vec<u8> {
    let cell = |v: &Value| match v {
        Value::Int(i) => format!("i{i}"),
        Value::Str(s) => format!("s{s}"),
        other => format!("s{other:?}"),
    };
    rows.iter().map(|r| r.iter().map(cell).collect::<Vec<_>>().join("\u{1f}")).collect::<Vec<_>>().join("\u{1e}").into_bytes()
}

fn decode_rows(bytes: &[u8]) -> Option<Vec<Vec<Value>>> {
    let text = std::str::from_utf8(bytes).ok()?;
    if text.is_empty() {
        return Some(Vec::new());
    }
    text.split('\u{1e}')
        .map(|r| {
            r.split('\u{1f}')
                .map(|c| match c.split_at_checked(1)? {
                    ("i", n) => n.parse().ok().map(Value::Int),
                    ("s", t) => Some(Value::Str(t.to_owned().into())),
                    _ => None,
                })
                .collect()
        })
        .collect()
}

/// A set of rows, to compare one round's asks with the last's.
/// The rounds' exports' rows as one list to keep, each row led by its export's name.
fn tagged(asks: &BTreeMap<String, Vec<Vec<Value>>>) -> Vec<Vec<Value>> {
    asks.iter().flat_map(|(r, rows)| rows.iter().map(move |row| std::iter::once(Value::Str(r.as_str().into())).chain(row.iter().cloned()).collect())).collect()
}

/// `tagged`'s list, by export, for the exports `rounds` names: a kept row of another is dropped.
fn untagged(rows: Vec<Vec<Value>>, rounds: &[String]) -> BTreeMap<String, Vec<Vec<Value>>> {
    let mut out: BTreeMap<String, Vec<Vec<Value>>> = rounds.iter().map(|r| (r.clone(), Vec::new())).collect();
    for row in rows {
        if let Some((Value::Str(r), rest)) = row.split_first()
            && let Some(rows) = out.get_mut(&**r)
        {
            rows.push(rest.to_vec());
        }
    }
    out
}

fn row_set(rows: &[Vec<Value>]) -> BTreeSet<String> {
    rows.iter().map(|r| format!("{r:?}")).collect()
}

/// The phase program `name`, with its `#include`s read in: `<phase_dir>/<name>.rerail` when the run's options name a
/// `phase_dir`, else `typing/programs/<name>.rerail`.
fn source(name: &str, dir: Option<&Path>) -> Result<Option<String>> {
    let Some(path) = locate(name, dir) else {
        return Ok(None);
    };
    crate::code_rule_dsl::logic::settings::program_text(&path).map(Some).map_err(Error::Plan)
}

/// The phase programs lowered, kept for the process (decision 0442: the shared object's) by their text and include
/// graph (`rr::graph_digest`, as `combine` keys a text) and the switches set: a phase's program is the same in every run, and each run
/// lowered it again (phase 1's `sources.rerail`, 0.05-0.07 s of a run at the tests' opt-level). With each, its entry
/// in the store (`combined::keyed_program`), which the phase's run names in its manifest.
#[derive(Default)]
pub struct PhasePrograms(std::sync::Mutex<HashMap<[u8; 32], (std::sync::Arc<Version>, Option<super::combined::Embedded>)>>);

/// Phase program `src` lowered (`lowered_entry`).
fn lowered(src: &str) -> Result<std::sync::Arc<Version>> {
    lowered_entry(src).map(|(v, _)| v)
}

/// Phase program `src` lowered (`rr::parse_version`), as an earlier run of the process lowered it (`PhasePrograms`),
/// or as an earlier process kept it in the store (`combined::keyed_program`, checked against the library files it
/// read, as a combined program is): each test process lowered `sources.rerail` again. With the store's entry, which
/// the phase's run records when it was made here, and names in its manifest (`base::FactPhase`).
fn lowered_entry(src: &str) -> Result<(std::sync::Arc<Version>, Option<super::combined::Embedded>)> {
    use sha2::Digest as _;
    const KEPT: usize = 16;
    let mut hash = sha2::Sha256::new();
    hash.update(b"rerail/phase-program/v1\0");
    hash.update(src.as_bytes());
    // Under another value of a switch the lowering reads, the same text lowers to another program: those a combine
    // reads (`COMBINING`), set, as a combined program's key holds them (`texts_digest`). A test sets them while others
    // run. Every switch that can change a run's outputs was in it: a run under one the lowering does not read (another
    // test's `RERAIL_INLINE_ONLY`) found no entry, kept one of its own and named it in its manifest.
    for switch in super::COMBINING {
        if let Some(v) = crate::code_rule_dsl::logic::profile::var_os(switch) {
            hash.update(format!("\0{switch}={}", v.to_string_lossy()).as_bytes());
        }
    }
    if let Some(graph) = crate::code_rule_dsl::logic::rr::graph_digest(src)? {
        hash.update(graph);
    }
    let key: [u8; 32] = hash.finalize().into();
    let held = crate::code_rule_dsl::logic::profile::shared::<PhasePrograms>();
    if let Some(found) = held.0.lock().expect("the phase programs").get(&key) {
        return Ok(found.clone());
    }
    let store = if cfg!(feature = "tape-cache") { reading_store() } else { None };
    let found = match store {
        Some(store) => {
            let _reading = store.hold_collection().map_err(|e| Error::Plan(e.to_string()))?;
            super::combined::keyed_program(src, key, &store)?
        }
        None => (crate::code_rule_dsl::logic::rr::parse_version(src)?, None),
    };
    let mut kept = held.0.lock().expect("the phase programs");
    if kept.len() >= KEPT {
        kept.clear();
    }
    kept.insert(key, found.clone());
    Ok(found)
}

/// The engine's own phase programs' directory: where a phase is found when no `phase_dir` is given (`locate`), and
/// where phase 0 finds the phases a program names (`phase0::phase_lib`).
pub(super) fn builtin_dir() -> PathBuf {
    crate::code_rule_dsl::logic::plan::phased::builtin_phase_dir()
}

/// The file of phase program `name` (`source`).
fn locate(name: &str, dir: Option<&Path>) -> Option<PathBuf> {
    candidates(name, dir).into_iter().find(|p| p.exists())
}

/// The keys `v`'s reads of the phases' exports are declared with (decision 0705), by the reader's relation
/// (`<phase>__<export>`), each read off the phase's file where the run will find it (`locate`). Known before the phases
/// run, so the stage cut before them (decision 0709) keys an export as the memo will: by its declaration, not by
/// probes.
pub fn reader_keys(v: &Version, options: &serde_json::Value) -> Vec<(String, crate::code_rule_dsl::logic::plan::phased::Keyed)> {
    use crate::code_rule_dsl::logic::plan::phased::{SEP, STAGE, declared_exports_in};
    let dir = options.get("phase_dir").and_then(|v| v.as_str()).map(PathBuf::from);
    let mut out: Vec<(String, crate::code_rule_dsl::logic::plan::phased::Keyed)> = Vec::new();
    let reads: BTreeSet<&str> = v.rules().flat_map(|r| r.reads().map(|a| v.rel_name(a.rel())).collect::<Vec<_>>()).collect();
    for rel in reads {
        let Some((phase, export)) = rel.split_once(SEP) else { continue };
        if phase.is_empty() || export.is_empty() || phase.starts_with("rr_") || phase.starts_with(STAGE) || phase == "observer" || phase == "sources" {
            continue;
        }
        let Some(path) = locate(phase, dir.as_deref()) else { continue };
        if let Some((_, k)) = declared_exports_in(&path).iter().find(|(e, _)| e == export) {
            out.push((rel.to_owned(), k.clone()));
        }
    }
    out.sort();
    out.dedup();
    out
}

/// Where a phase program `name` is looked for, in order: `dir`, then the engine's own programs.
fn candidates(name: &str, dir: Option<&Path>) -> Vec<PathBuf> {
    dir.into_iter().map(|d| d.join(format!("{name}.rerail"))).chain(std::iter::once(builtin_dir().join(format!("{name}.rerail")))).collect()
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
/// `<phase>__<x>` that no rule of `prog` makes (by its rules' `shape`), where `<phase>` is a phase program.
pub(super) fn wanted_in(prog: &(impl ProgramFields + ?Sized), shape: &super::shape::Shape, dir: Option<&Path>) -> Result<BTreeMap<String, Vec<(String, String)>>> {
    let declared_here = declared(prog);
    // Only the reads an output reaches: a library a program includes for one rule may hold rules that read a phase no
    // output needs (python/calls.rerail's points-to, for a policy that takes `call_arg`), and that phase would run at
    // every run and every edit for nothing. A phase's run names as outputs the exports its reader reads (`facts`); a
    // phase program read as it is, with none, reaches from all its exports. A program that names neither reads all.
    let outputs = prog.output_names();
    let roots: Vec<String> = if outputs.is_empty() { declared_here.iter().flat_map(|d| d.exports.iter().map(|e| d.relation(e).to_owned())).collect() } else { outputs.into_iter().collect() };
    let reached: Option<BTreeSet<&str>> = (!roots.is_empty()).then(|| {
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        let mut todo: Vec<&str> = roots.iter().map(String::as_str).collect();
        while let Some(r) = todo.pop() {
            if seen.insert(r)
                && let Some(reads) = shape.reads_of.get(r)
            {
                todo.extend(reads.iter().map(String::as_str));
            }
        }
        seen
    });
    let own = declared_here.map(|d| d.name);
    let mut out: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for rel in shape.read.iter().map(String::as_str).filter(|r| !shape.made.contains(*r) && prog.declares(r) && reached.as_ref().is_none_or(|s| s.contains(r))) {
        let Some((phase, export)) = rel.split_once(SEP) else { continue };
        if phase.is_empty() || export.is_empty() || own.as_deref() == Some(phase) || phase.starts_with("rr_") {
            continue;
        }
        if staged(phase).is_some() || source(phase, dir)?.is_some() {
            out.entry(phase.to_owned()).or_default().push((rel.to_owned(), export.to_owned()));
        }
    }
    Ok(out)
}

/// Whether `rel` is an input shared by every program of a run (the planner's, `plan::phased`).
pub use crate::code_rule_dsl::logic::plan::phased::is_phased;

/// A batch of policies run one after another over one tree (`tools::run_policies`): while it is held, phase 1's runs
/// are kept by their inputs and taken again by a policy whose run has the same ones. Nothing is kept past it, so an
/// edit between batches is never missed.
///
/// The batch is one run of the frames' spaces too (O-store-single-program): its policies share one run token, as a
/// run's nested programs do. Each policy counted as its own run of the root's cross-file space, so a policy's kept
/// inputs, used once a batch, went unused for 43 of the space's runs and were collected (by recency, before decision 0227) by another
/// policy's write: the next batch found its kept inputs and its memo entries gone.
///
/// The batch is its caller's (decision 0442): held by the thread that entered it and carried to its runs' jobs
/// (`carried`), so two batches at once, on two threads, never see each other's runs.
///
/// Its parts drop in the reverse of their binding (fields drop in order): the reading, the run's count, the batch.
pub struct Batch {
    _reading: Reading,
    _under_way: super::UnderWay,
    _batch: crate::code_rule_dsl::logic::profile::Bound,
}

type BatchRuns = std::collections::HashMap<[u8; 32], (PhaseOne, Vec<(String, usize)>)>;

/// A batch's own: its phase runs by their inputs, and its runs' memo plans by root (`batch_plans`).
#[derive(Default)]
pub(in crate::code_rule_dsl) struct BatchState {
    runs: std::sync::Mutex<BatchRuns>,
    plans: std::sync::Mutex<std::collections::HashMap<String, Vector<[u8; 32]>>>,
}

/// The batch under way (`Batch`), in the run's context: its caller's, and its runs' jobs'.
#[derive(Clone, Default)]
struct BatchUnderWay(Option<std::sync::Arc<BatchState>>);

impl Batch {
    pub fn enter() -> Batch {
        let batch = crate::code_rule_dsl::logic::profile::bind(BatchUnderWay(Some(Default::default())));
        let under_way = super::UnderWay::enter();
        Batch { _reading: Reading::enter(), _under_way: under_way, _batch: batch }
    }

    fn state() -> Option<std::sync::Arc<BatchState>> {
        crate::code_rule_dsl::logic::profile::bound::<BatchUnderWay>().0
    }

    fn active() -> bool {
        Self::state().is_some()
    }

    fn get(key: &[u8; 32]) -> Option<(PhaseOne, Vec<(String, usize)>)> {
        Self::state()?.runs.lock().expect("the batch's phase runs").get(key).cloned()
    }

    fn put(key: [u8; 32], run: (PhaseOne, Vec<(String, usize)>)) {
        if let Some(state) = Self::state() {
            state.runs.lock().expect("the batch's phase runs").insert(key, run);
        }
    }
}



/// While one is held, the reads made outside a run (a combined program, `combine_stored_version`; a rule file's tape was one
/// too until the lean parser read it, decision 0275) share one handle on the tape cache (`reading_store`): each had opened the store and closed it,
/// and the close of the store's last handle closes every thread's connection to it (`ContentStore`'s drop). A warm
/// batch spent 514 of 7,850 samples so, a file at a time. A batch holds one; so does a program's reading.
///
/// The reading is its caller's (decision 0442): bound by the holder that entered it first (a nested holder joins it), in
/// the run's context, so its runs' jobs share it too.
pub struct Reading {
    _outermost: Option<crate::code_rule_dsl::logic::profile::Bound>,
}

/// A reading's handle: the tape cache's path, and the store there (`None`: none), opened at the first read.
#[derive(Default)]
pub(in crate::code_rule_dsl) struct ReadingState(std::sync::Mutex<Option<(std::path::PathBuf, Option<std::sync::Arc<crate::content_store::ContentStore>>)>>);

/// The reading under way (`Reading`), in the run's context.
#[derive(Clone, Default)]
struct ReadingUnderWay(Option<std::sync::Arc<ReadingState>>);

impl Reading {
    pub fn enter() -> Reading {
        // The outermost holder's binding: the shared handle closes as it drops (and the jobs that took it end).
        let outer = crate::code_rule_dsl::logic::profile::bound::<ReadingUnderWay>().0.is_none();
        Reading { _outermost: outer.then(|| crate::code_rule_dsl::logic::profile::bind(ReadingUnderWay(Some(Default::default())))) }
    }
}

/// The tape cache, for a read outside a run: the handle the holders share (`Reading`), opened at the first read; with
/// none under way, or another tape cache this thread's (a test's own), one opened for the read.
pub fn reading_store() -> Option<std::sync::Arc<crate::content_store::ContentStore>> {
    let path = super::tape_cache_path();
    if let Some(reading) = crate::code_rule_dsl::logic::profile::bound::<ReadingUnderWay>().0 {
        let mut r = reading.0.lock().expect("the reading store");
        match (&*r, &path) {
            (Some((held, store)), Some(path)) if held == path => return store.clone(),
            (None, Some(path)) => {
                let store = crate::content_store::ContentStore::open(path).ok().map(std::sync::Arc::new);
                *r = Some((path.clone(), store.clone()));
                return store;
            }
            _ => {}
        }
    }
    path.and_then(|p| crate::content_store::ContentStore::open(&p).ok()).map(std::sync::Arc::new)
}

// The memo plans of the batch's runs so far, by root (O-store-single-program): `BatchState::plans`.

/// The plans a run's manifest over `root` names besides its own (`plan`) and `also`: under a batch, its earlier runs'
/// over the root, and this run's are added. Each policy recorded its own manifest, and collection keeps the plans of a
/// root's last `protected_runs` (2): of a 44-policy batch, 42 plans were dead at the next decision, their memo spaces
/// dropped, and the next batch found a hit's memo entry gone. The batch is one run of the root. `None` outside a
/// batch.
pub fn batch_plans(root: &str, plan: [u8; 32], also: &[[u8; 32]]) -> Option<Vector<[u8; 32]>> {
    let state = Batch::state()?;
    let mut all = state.plans.lock().expect("the batch's plans");
    let plans = all.entry(root.to_owned()).or_default();
    let earlier: Vector<[u8; 32]> = plans.iter().filter(|p| **p != plan && !also.contains(p)).copied().collect();
    for p in std::iter::once(&plan).chain(also) {
        if !plans.contains(p) {
            plans.push(*p);
        }
    }
    Some(earlier)
}

/// The stages of the run under way (decision 0709), by name: each a phase cut from its program (`stage`), held while
/// the run is, and run as a phase is when the program reads its exports.
#[derive(Clone, Default)]
struct Stages(std::sync::Arc<Vec<HeldStage>>);

/// A stage held for a run: its name, its program, its probes and the exports read whole (`Staged`).
struct HeldStage {
    name: String,
    /// None where the run stages nothing, and probes the phases' exports alone.
    program: Option<std::sync::Arc<Version>>,
    probes: Vec<(String, String, Vec<usize>)>,
    whole: BTreeSet<String>,
}

/// The stage `name` of the run under way, if it is one.
fn staged(name: &str) -> Option<std::sync::Arc<Version>> {
    crate::code_rule_dsl::logic::profile::with_bound(|s: &Stages| s.0.iter().find(|h| h.name == name).and_then(|h| h.program.clone()))
}

/// The probes of the stages of the runs under way (`Staged::probes`), and the exports read whole (`Staged::whole`).
pub fn stage_probes() -> (Vec<(String, String, Vec<usize>)>, BTreeSet<String>) {
    crate::code_rule_dsl::logic::profile::with_bound(|s: &Stages| {
        (s.0.iter().flat_map(|h| h.probes.iter().cloned()).collect(), s.0.iter().flat_map(|h| h.whole.iter().cloned()).collect())
    })
}

/// A stage held for a run (`stage`): bound while it lives.
pub struct Staged {
    _bound: crate::code_rule_dsl::logic::profile::Bound,
    /// The stage's name and the relations it exports.
    pub name: String,
    pub exports: Vec<String>,
    /// Each probe (decision 0709 §3): a file-local output of the values a file-local rule reads an export at, by
    /// name, with the export as the program reads it (`<stage>__<relation>`) and the export's columns its own columns
    /// after the first (a node of the reader's document) hold.
    pub probes: Vec<(String, String, Vec<usize>)>,
    /// The exports a file-local rule reads at no probe (inside an aggregate, at no value it fixes, or with no node to
    /// place it): every row of each keys the readers' entries.
    pub whole: BTreeSet<String>,
}

/// Whether `rel` is a stage's probe (`Staged::probes`): an output kept in a file's memo entry, not written out.
pub fn is_probe(rel: &str) -> bool {
    rel.starts_with(PROBE)
}

/// A stage's setting: the program it is cut from loads (`stage`), so the stage is prepared as a loading run is.
pub const STAGE_OF_LOADING: &str = "stage_of_loading";

/// The prefix of a probe's name (`Staged::probes`).
pub use crate::code_rule_dsl::logic::plan::phased::PROBE;

/// A probe of values alone (no location) whose fixed columns the rest of the body does not tie (decision 0709 §3): one
/// probe a group of them, each with its own literals. As one, its rows were every group's rows times every other's
/// (points-to's `pt_type_of_all(n, t) :- pt_vpos_t(n), pt_tv(n, "builtin", v), pt_btype(v, t)`: every position times
/// every builtin's value, past 6 GB on the data layer). A probe of fewer columns keys the file's entry by more of the
/// export's rows, so each still holds every row the read takes.
///
/// `fixed`: each fixed column's variable (`None`, a constant); `others`, `tests`: each other literal's variables and
/// each test's. Each part: its fixed columns (its group's variables and every constant), the literals over its
/// variables or over none, and the tests over them; the whole read, one part, where at most one group is fixed.
pub fn tied_parts<S: PartialEq + Copy>(fixed: &[Option<S>], others: &[Vec<S>], tests: &[Vec<S>]) -> Vec<(Vec<usize>, Vec<usize>, Vec<usize>)> {
    // The groups of variables the other literals and the tests tie, each literal's merged into one.
    let mut groups: Vec<Vec<S>> = Vec::new();
    for vs in others.iter().chain(tests) {
        let mut merged = vs.clone();
        groups.retain(|g| {
            let touches = g.iter().any(|s| merged.contains(s));
            if touches {
                merged.extend(g.iter().copied());
            }
            !touches
        });
        groups.push(merged);
    }
    let group_of = |s: &S| groups.iter().position(|g| g.contains(s));
    let mut tied: Vec<usize> = fixed.iter().filter_map(|t| t.as_ref().and_then(group_of)).collect();
    tied.sort_unstable();
    tied.dedup();
    if tied.len() < 2 {
        return vec![((0..fixed.len()).collect(), (0..others.len()).collect(), (0..tests.len()).collect())];
    }
    tied.into_iter()
        .map(|g| {
            let mine = |vs: &[S]| vs.is_empty() || vs.iter().any(|s| groups[g].contains(s));
            let f: Vec<usize> = (0..fixed.len()).filter(|&i| fixed[i].is_none_or(|s| groups[g].contains(&s))).collect();
            let o: Vec<usize> = (0..others.len()).filter(|&i| mine(&others[i])).collect();
            let ts: Vec<usize> = (0..tests.len()).filter(|&i| mine(&tests[i])).collect();
            (f, o, ts)
        })
        .collect()
}

#[cfg(test)]
mod tied_parts_tests {
    use super::tied_parts;

    /// `pt_type_of_all(n, t) :- pt_vpos_t(n), pt_tv(n, "builtin", v), pt_btype(v, t)`, `pt_tv` and `pt_btype` exports
    /// read at no location: `pt_btype(v, t)`'s probe fixes `v` alone, one part; a read fixing `n` (bound by
    /// `pt_vpos_t`) and `v` (by another export's read, untied) is two, each with its own literal.
    #[test]
    fn a_values_probe_is_one_part_a_group_its_body_ties() {
        // Variables: n 0, v 1, t 2, w 3. A read `e(n, "builtin", v)` with others `vpos(n)` and `bt(v, t)`.
        let (n, v, t) = (0u32, 1u32, 2u32);
        let parts = tied_parts(&[Some(n), None, Some(v)], &[vec![n], vec![v, t]], &[]);
        assert_eq!(parts, [(vec![0, 1], vec![0], vec![]), (vec![1, 2], vec![1], vec![])], "two parts, the constant in each");
        // Tied by a literal over both (`pos_of(n, v)`): one probe, the whole read.
        let one = tied_parts(&[Some(n), None, Some(v)], &[vec![n], vec![v, t], vec![n, v]], &[]);
        assert_eq!(one, [(vec![0, 1, 2], vec![0, 1, 2], vec![])]);
        // Tied by a test (`n < v`) as well.
        let tested = tied_parts(&[Some(n), Some(v)], &[vec![n], vec![v]], &[vec![n, v]]);
        assert_eq!(tested, [(vec![0, 1], vec![0, 1], vec![0])]);
        // A test over one group's variables goes with that group; a literal over none (a flag) with each.
        let split = tied_parts(&[Some(n), Some(v)], &[vec![n], vec![v], vec![]], &[vec![v]]);
        assert_eq!(split, [(vec![0], vec![0, 2], vec![]), (vec![1], vec![1, 2], vec![0])]);
    }
}

/// `v`'s stage (decision 0709), if it has one: the program it leaves, which reads the staged relations as the stage's
/// exports (`<stage>__<relation>`, placeless inputs), and the stage held for the run. The stage is `v`'s rules for
/// the staged relations and every relation below them, a phase exporting the staged ones. The constants' own run, a
/// stage's (a phase named `STAGE…`) and an asked phase's rounds (decision 0705) stage nothing; nor does
/// `RERAIL_STAGE=off`. A phase run once is staged as any program is: its per-file part derives the views of values its
/// cross part reads, and that part reads no base relation (decision 0727), so `points_to`'s solve has the same stages
/// as `calls_p3`'s, the same rules run as a program.
///
/// `again`: `v` is a program an earlier stage left (decision 0729 rule 4, a stage's layers). A staged relation whose
/// cone holds a per-file relation reading another staged one (`plp_docin` over `plp_cand`, which reads `plp_shared`) is
/// no stage's in the first: it is the next's, once the program reads the first's exports as inputs. Such a call stages
/// only relations no earlier stage took, and probes only their reads: the earlier stages' are the program's already.
pub fn stage(v: &std::sync::Arc<Version>, options: &serde_json::Value, again: bool) -> Result<Option<(std::sync::Arc<Version>, Staged)>> {
    use crate::code_rule_dsl::logic::program_image::fields::FieldsMut;
    use crate::code_rule_dsl::logic::program_image::{AtomRef, Builder, Rewrite};
    use crate::code_rule_dsl::logic::plan::phased::STAGE;
    let unstaged_phase = declared(&**v).is_some_and(|d| d.name.starts_with(STAGE) || !d.rounds.is_empty());
    if options.get(super::constants::OWN).is_some() || unstaged_phase || std::env::var("RERAIL_STAGE").is_ok_and(|s| s == "off") {
        return Ok(None);
    }
    // An earlier phase's export the program reads (decision 0709 §3): probed as a stage's is.
    let phase_read = !again && v.rules().any(|r| r.reads().any(|a| crate::code_rule_dsl::logic::plan::phased::is_probed(v.rel_name(a.rel())) && !v.rules().any(|q| q.head().rel() == a.rel())));
    let requests: BTreeSet<String> = {
        let d = crate::code_rule_dsl::logic::program_image::manager::analysis::<crate::code_rule_dsl::logic::plan::fields::FieldsData>(v).map_err(Error::Plan)?;
        let f = crate::code_rule_dsl::logic::plan::fields::Fields::over(v, &d);
        super::world::answers(&f).into_iter().flat_map(|(q, made)| std::iter::once(q).chain(made)).collect()
    };
    // A read that leaves every location column open asks whether any document has such a row: a relation of the
    // columns it fixes, which a stage may take (§1).
    let projected = existence_reads(v)?;
    let v = projected.as_ref().unwrap_or(v);
    // What the run folds before the program (decision 0094 §6): facts by the time any stage runs.
    let constants = super::constants::foldable_of(v)?;
    let mut staging = crate::code_rule_dsl::typing::file_local::FileLocal::staging(v, &requests, &constants).map_err(Error::Plan)?;
    // Only a staged relation the outputs read, through rules, is staged: a library's (`subclass`, `exports`, `runs`)
    // that no output reads is derived by no one, as preparation drops any relation no output reads. Staged, it was the
    // stage's export, and its cone ran: `subclass` reads `sym_of`, which reads `py_names`' exports, and every file ran
    // `py_names`' rounds for rows nothing read (idc_0729 on `all`: 116 s of joins of its 321).
    {
        let d = crate::code_rule_dsl::logic::program_image::manager::analysis::<crate::code_rule_dsl::logic::plan::fields::FieldsData>(v).map_err(Error::Plan)?;
        let f = crate::code_rule_dsl::logic::plan::fields::Fields::over(v, &d);
        let mut read: BTreeSet<&str> = f.outputs().filter_map(|o| v.rel(o).map(|r| v.rel_name(r))).collect();
        let mut todo: Vec<&str> = read.iter().copied().collect();
        while let Some(rel) = todo.pop() {
            for r in v.rules().filter(|r| v.rel_name(r.head().rel()) == rel) {
                for a in r.reads() {
                    let x = v.rel_name(a.rel());
                    if read.insert(x) {
                        todo.push(x);
                    }
                }
            }
        }
        staging.staged.retain(|rel| read.contains(rel.as_str()));
    }
    // Why each relation of names is not staged, also when none is: the report's cause for a chain it flags.
    for (rel, cause) in &staging.refused {
        crate::code_rule_dsl::logic::profile::decision("staging", || format!("{rel}: {cause}"));
    }
    if staging.staged.is_empty() && !phase_read {
        return Ok(None);
    }
    // The staged relations and every derived relation below them, and the guest requests (decision 0431 §8: a string's
    // `parsed`, `host_node`, …) whose answers they read: a stage is a phase that asks its own requests (decision 0727),
    // and its rules read a request's answer as an input, not the request.
    let mut below: BTreeSet<String> = staging.staged.clone();
    let answering = crate::code_rule_dsl::logic::plan::corpus::guests::answering(v);
    // A native's inputs are its reads (`dfs_first_memo`'s edges, targets and roots), as a rule's atoms are: a stage
    // holding the native holds the rules that make them, and so does the program that still reads it.
    let fields_data = crate::code_rule_dsl::logic::program_image::manager::analysis::<crate::code_rule_dsl::logic::plan::fields::FieldsData>(v).map_err(Error::Plan)?;
    let fields = crate::code_rule_dsl::logic::plan::fields::Fields::over(v, &fields_data);
    let native_reads = |rel: &str| -> Vec<&str> { fields.native(rel).map(|n| n.reads.iter().map(|&r| v.rel_name(r)).collect()).unwrap_or_default() };
    // Each relation's reads by its rules, indexed once: walked relation by relation, the rules were scanned for each.
    let mut rule_reads: std::collections::HashMap<&str, Vec<&str>> = std::collections::HashMap::new();
    for r in v.rules() {
        let e = rule_reads.entry(v.rel_name(r.head().rel())).or_default();
        e.extend(r.reads().map(|a| v.rel_name(a.rel())));
    }
    let derived = |x: &str| rule_reads.contains_key(x);
    let made = |x: &str| derived(x) || fields.native(x).is_some();
    let mut todo: Vec<String> = below.iter().cloned().collect();
    loop {
        while let Some(rel) = todo.pop() {
            let mut reads: Vec<&str> = rule_reads.get(rel.as_str()).cloned().unwrap_or_default();
            reads.extend(native_reads(&rel));
            for x in reads {
                if made(x) && below.insert(x.to_owned()) {
                    todo.push(x.to_owned());
                }
            }
        }
        let read_below: BTreeSet<&str> = below.iter().filter_map(|h| rule_reads.get(h.as_str())).flatten().copied().collect();
        todo = answering.iter().filter(|(q, (made, _))| !below.contains(q.as_str()) && made.iter().any(|m| read_below.contains(m.as_str()))).map(|(q, _)| q.clone()).collect();
        if todo.is_empty() {
            break;
        }
        below.extend(todo.iter().cloned());
    }
    // A guest's answer (`parsed`, `sub_tape`: decision 0055) is asked through a demand no staged rule reads
    // (`rr_embed_req`, which the lowering derives beside the read): a stage reading one holds the demands' rules too, and
    // asks for its guests itself, as the program would (decision 0727: a relation declared `staged` over a quoted
    // annotation's code).
    let guests_read = below.iter().filter_map(|h| rule_reads.get(h.as_str())).flatten().any(|x| matches!(*x, "parsed" | "sub_tape"));
    if guests_read {
        let mut todo: Vec<String> = crate::code_rule_dsl::logic::rr::lower::DEMANDS.iter().filter(|d| derived(d)).map(|d| (*d).to_owned()).collect();
        below.extend(todo.iter().cloned());
        while let Some(rel) = todo.pop() {
            for &x in rule_reads.get(rel.as_str()).into_iter().flatten() {
                if derived(x) && below.insert(x.to_owned()) {
                    todo.push(x.to_owned());
                }
            }
        }
    }
    let loads = super::world::wanted(&**v, &super::shape::Shape::of(v));
    // Its name: a digest of its rules.
    let name = {
        use sha2::Digest as _;
        let mut h = sha2::Sha256::new();
        for r in v.rules().filter(|r| below.contains(v.rel_name(r.head().rel()))) {
            h.update(r.hash().to_le_bytes());
        }
        for e in &staging.staged {
            h.update(e.as_bytes());
            h.update([0]);
        }
        let d: [u8; 32] = h.finalize().into();
        format!("{STAGE}{}", d[..6].iter().map(|b| format!("{b:02x}")).collect::<String>())
    };
    let exports: Vec<String> = staging.staged.iter().cloned().collect();
    let stage = (!exports.is_empty()).then(|| {
        let mut b = Builder::on(v);
        b.retain(|r| below.contains(v.rel_name(r.head().rel())));
        // A derived relation's qualifiers stay with its rules: a form asked of one the program keeps (`reach`) would
        // find in the stage a relation no rule reads.
        //
        // A relation declared `cross_file staged` is every file's rows, made here: its rules are the stage's cross part
        // when they read a cross-file relation, and run per document otherwise (`rr::document_rules`, RR324: a finding
        // that binds no document negates it), as a `staged` one's do. The split places a reader of a cross-file relation
        // in the cross part by itself; the declaration kept here put a rule over one document's facts there too
        // (`er_reported_payload(p, …) :- er_site(d, …), doc(d, p, _)`), refused for its read of `doc` (decision 0727).
        // Only a relation each of whose rules reads one document's rows (`one_document`) drops it: one joining two
        // documents' rows (`pair(d, e, t) :- name_in(d, t), name_in(e, t), d < e`) is cross-file as written, and
        // keeps it. Dropped there, the rule ran per document and wrote no column of `pair`.
        // Each row of a read is one document's: a derived relation's at its placing columns (`FileLocal::placing`,
        // decision 0665), a base relation's at its document column (`front::document_column`: `doc(d, p, _)`) and its
        // nodes. A rule's variables placed in one row are one document; the rule reads one document where its rows'
        // places are joined into one (`name_in(f, d) :- named_in(f, _), docof(f, d)`), and two where they are not
        // (`pair(d, e, t) :- name_in(d, t), name_in(e, t)`). Not by column type: types are normalized (a `doc` column
        // reads as `int`), and every number would be a document.
        let one_document = |rel: &str| {
            v.rules().filter(|r| v.rel_name(r.head().rel()) == rel).all(|r| {
                let mut class: Vec<Vec<_>> = Vec::new();
                for a in r.reads().filter(|a| !a.neg()) {
                    let name = v.rel_name(a.rel());
                    let args: Vec<_> = a.args().map(|t| t.var()).collect();
                    let mut placed: Vec<_> = if derived(name) {
                        staging.split.placing(name).iter().filter_map(|&c| args.get(c).copied().flatten()).collect()
                    } else {
                        let nodes = v.columns_of(name).into_iter().flatten().zip(&args).filter(|((_, t), _)| t == "node").filter_map(|(_, x)| *x);
                        crate::code_rule_dsl::logic::front::document_column(name).and_then(|c| args.get(c).copied().flatten()).into_iter().chain(nodes).collect()
                    };
                    if placed.is_empty() {
                        continue;
                    }
                    // The classes this row's places meet become one.
                    let (meet, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut class).into_iter().partition(|c| c.iter().any(|x| placed.contains(x)));
                    class = rest;
                    placed.extend(meet.into_iter().flatten());
                    class.push(placed);
                }
                class.len() <= 1
            })
        };
        let words: Vec<(String, String)> = v.qualifier_map().map_err(Error::Plan)?.into_iter()
            .filter(|(rel, _)| below.contains(rel) || !derived(rel))
            .flat_map(|(rel, ws)| ws.into_iter().map(move |w| (rel.clone(), w)))
            .filter(|(rel, w)| !(w == crate::code_rule_dsl::typing::file_local::CROSS_FILE && staging.staged.contains(rel) && one_document(rel)))
            .collect();
        b.fields().set_qualifiers(&words);
        b.fields().retain_outputs(|_| false);
        for e in &exports {
            b.fields().add_output(e);
        }
        // Cut from a phase, the stage is a phase of its own: the program's name, exports and rounds are not its.
        b.fields().retain_settings(&|k| !matches!(k, "phase" | "export" | "rounds"));
        b.fields().add_setting("phase", &name);
        b.fields().add_setting("export", &exports.join(", "));
        // A stage runs over the program's documents, prepared as the program is: where the program loads, its joins are
        // neither factorized nor deferred (`corpus::prepare`'s `loading_run`), and the stage's are not either. Prepared
        // as a run that loads nothing, a stage's per-file joins (`ghw_model_instance` over `dj_model_at`) were cut into
        // factors and pair caches the cross part met, and nodes crossed (decision 0727).
        if loads {
            b.fields().add_setting(STAGE_OF_LOADING, "true");
        }
        b.finish().map(|(v, _)| v).map_err(Error::Plan)
    }).transpose()?;
    // The program it leaves: no rule makes a staged relation, and each read of one reads the stage's export.
    struct Renamed<'a> {
        v: &'a Version,
        staged: &'a BTreeSet<String>,
        name: &'a str,
    }
    impl Rewrite for Renamed<'_> {
        fn atom_as(&mut self, a: AtomRef<'_>) -> Option<(String, bool, bool)> {
            let rel = self.v.rel_name(a.rel());
            self.staged.contains(rel).then(|| (format!("{}{}{rel}", self.name, crate::code_rule_dsl::logic::plan::phased::SEP), a.neg(), a.gated()))
        }
    }
    let reads_staged = |r: crate::code_rule_dsl::logic::program_image::RuleRef<'_>| r.reads().any(|a| staging.staged.contains(v.rel_name(a.rel())));
    // A read the probes key: of a staged relation, or of an earlier phase's export the program does not derive.
    let probed = |rel: &str| staging.staged.contains(rel) || (!again && crate::code_rule_dsl::logic::plan::phased::is_probed(rel) && !v.rules().any(|q| v.rel_name(q.head().rel()) == rel));
    let (mut probes, mut whole): (Vec<(String, String, Vec<usize>)>, BTreeSet<String>) = Default::default();
    // The relations below the staged ones that the program still reaches: from its outputs and the rules the stage does
    // not take, through the rules below. The others are the stage's alone: their rules and qualifiers go with it. Left
    // in, a relation of a form (`reach`) whose readers were all staged kept its form with no rule (preparation drops
    // rules no output reads), and the form was refused ("no rule reads it").
    let still_read: BTreeSet<&str> = {
        let d = crate::code_rule_dsl::logic::program_image::manager::analysis::<crate::code_rule_dsl::logic::plan::fields::FieldsData>(v).map_err(Error::Plan)?;
        let f = crate::code_rule_dsl::logic::plan::fields::Fields::over(v, &d);
        let mut set: BTreeSet<&str> = f.outputs().filter_map(|o| v.rel(o).map(|r| v.rel_name(r))).collect();
        set.extend(v.rules().filter(|r| !below.contains(v.rel_name(r.head().rel()))).flat_map(|r| r.reads().map(|a| v.rel_name(a.rel()))));
        // The guest requests (`rr_embed_req`) are read by the run, not a rule: a stage that reads a guest asks for its
        // own, and the program keeps its own asks too (a context's roots, `quoted_root`, read through no staged rule).
        set.extend(crate::code_rule_dsl::logic::rr::lower::DEMANDS.iter().filter_map(|d| v.rel(d).map(|r| v.rel_name(r))));
        let mut todo: Vec<&str> = set.iter().copied().collect();
        while let Some(x) = todo.pop() {
            if staging.staged.contains(x) {
                continue;
            }
            for y in rule_reads.get(x).into_iter().flatten().copied().chain(native_reads(x)) {
                if set.insert(y) {
                    todo.push(y);
                }
            }
        }
        set
    };
    let stage_alone = |rel: &str| below.contains(rel) && !staging.staged.contains(rel) && !still_read.contains(rel);
    let left = {
        let mut b = Builder::on(v);
        b.retain(|r| !staging.staged.contains(v.rel_name(r.head().rel())) && !reads_staged(r) && !stage_alone(v.rel_name(r.head().rel())));
        let qualifiers = v.qualifier_map().map_err(Error::Plan)?;
        if qualifiers.keys().any(|rel| stage_alone(rel)) {
            let words: Vec<(String, String)> = qualifiers.into_iter()
                .filter(|(rel, _)| !stage_alone(rel))
                .flat_map(|(rel, ws)| ws.into_iter().map(move |w| (rel.clone(), w)))
                .collect();
            b.fields().set_qualifiers(&words);
        }
        for e in &exports {
            let cols = v.columns_of(e).ok_or_else(|| Error::Plan(format!("stage {name}: {e} is not declared")))?;
            let cols: Vec<(&str, &str)> = cols.iter().map(|(c, t)| (c.as_str(), t.as_str())).collect();
            let read = format!("{name}{}{e}", crate::code_rule_dsl::logic::plan::phased::SEP);
            b.fields().declare(&read, &cols);
            b.fields().add_input(&read);
        }
        let mut rw = Renamed { v, staged: &staging.staged, name: &name };
        for r in v.rules().filter(|r| !staging.staged.contains(v.rel_name(r.head().rel())) && reads_staged(*r)) {
            b.rewrite(v, r, &mut rw).finish().map_err(Error::Plan)?;
        }
        // The probes: for each rule's read of an export, the rule's body without it (its positive atoms,
        // and the comparisons over what they bind), projected on a node of the rule's document and the values the
        // read is fixed at. A read fixed at none, or inside an aggregate, or by a rule binding no node, keys its
        // readers' entries by every row.
        let read_name = |e: &str| if staging.staged.contains(e) { format!("{name}{}{e}", crate::code_rule_dsl::logic::plan::phased::SEP) } else { e.to_owned() };
        // Every per-file reader (decision 0729 rule 4: a probe keys a file's entry by the rows of the export it reads). A
        // reader declared `cross_file` is the cross part's, where the export is an input read whole: probed, its body
        // without the read joined what only the read ties (`rf_target(t, d, "bare") :- rf_ref_sym(_, t, "bare", m, x,
        // _), …, rf_imported(m, x, q), rf_link(q, d)`'s probe was every reference's module and name by every name
        // `rf_link` holds, 102 M rows on `all`).
        // Only a rule the outputs read, through rules, is probed: a probe is an output, and one of a rule no output reads
        // keys no entry and keeps alive all it reads (python/names' resolution, under a program of two of its
        // relations, where the outputs read none of it and the demand leaves it out).
        let demanded: BTreeSet<&str> = {
            let d = crate::code_rule_dsl::logic::program_image::manager::analysis::<crate::code_rule_dsl::logic::plan::fields::FieldsData>(v).map_err(Error::Plan)?;
            let f = crate::code_rule_dsl::logic::plan::fields::Fields::over(v, &d);
            let mut set: BTreeSet<&str> = f.outputs().filter_map(|o| v.rel(o).map(|r| v.rel_name(r))).collect();
            loop {
                let before = set.len();
                for r in v.rules().filter(|r| set.contains(v.rel_name(r.head().rel()))).collect::<Vec<_>>() {
                    set.extend(r.reads().map(|a| v.rel_name(a.rel())));
                }
                if set.len() == before {
                    break set;
                }
            }
        };
        // A rule the stage takes (of a staged relation, or of one the stage alone reads) is no reader of the program: the
        // program reads the stage's export, not that rule. Probed, `eager(q) :- calls(q, g), def_doc(q, d), def_doc(g,
        // d), eager(g)`'s probe read `def_doc`, which the program no longer derives, and shared its probe's relation with
        // a reader's of a node, a document key in its node column (leg_083, 0677).
        let taken = |head: &str| staging.staged.contains(head) || stage_alone(head);
        let fd = crate::code_rule_dsl::logic::program_image::manager::analysis::<crate::code_rule_dsl::logic::plan::fields::FieldsData>(v).map_err(Error::Plan)?;
        let cross = |head: &str| crate::code_rule_dsl::logic::plan::fields::Fields::over(v, &fd).qualified(head, crate::code_rule_dsl::typing::file_local::CROSS_FILE);
        for r in v.rules().filter(|r| demanded.contains(v.rel_name(r.head().rel())) && !taken(v.rel_name(r.head().rel())) && !cross(v.rel_name(r.head().rel())) && r.reads().any(|a| probed(v.rel_name(a.rel())))) {
            use crate::code_rule_dsl::logic::program_image::{Lit, TermRef, build::t_of};
            fn vars_of(t: TermRef<'_>, out: &mut Vec<crate::code_rule_dsl::logic::program_image::Slot>) {
                match t {
                    TermRef::Var(s) => out.push(s),
                    TermRef::Call(_, xs) => xs.for_each(|x| vars_of(x, out)),
                    _ => {}
                }
            }
            // The rule's positive atoms, each other export's read among them: a value bound by one (`reads_at(p, m)`'s
            // module, at the file's own path) fixes another's read (`defined(m, …)`), whose probe then holds the modules
            // the file reaches, not every row (0677's `py_names`). Each probe's body leaves out its own read.
            let kept: Vec<_> = r.body().filter(|l| matches!(l.view(), Lit::Atom(a) if !a.neg() && !probed(v.rel_name(a.rel())))).collect();
            let bound_by = |lits: &mut dyn Iterator<Item = &crate::code_rule_dsl::logic::program_image::LitRef<'_>>| {
                let mut bound = Vec::new();
                for l in lits {
                    match l.view() {
                        Lit::Atom(a) => a.args().for_each(|t| vars_of(t, &mut bound)),
                        Lit::Nearest { n, a, .. } => bound.extend([n, a]),
                        Lit::Ast { document, node, captures, .. } => {
                            bound.extend([document, node]);
                            bound.extend(captures.map(|(_, slot)| slot));
                        }
                        _ => {}
                    }
                }
                bound
            };
            let tests_over = |bound: &[crate::code_rule_dsl::logic::program_image::Slot]| -> Vec<_> {
                r.body()
                    .filter(|l| match l.view() {
                        Lit::Cmp { l: x, r: y, .. } => {
                            let mut vs = Vec::new();
                            vars_of(x, &mut vs);
                            vars_of(y, &mut vs);
                            vs.iter().all(|s| bound.contains(s))
                        }
                        _ => false,
                    })
                    .collect()
            };
            // A location of the rule's document: a node, a document key, or a derived relation's location column.
            let node = kept.iter().find_map(|l| match l.view() {
                Lit::Atom(a) => {
                    let rel = v.rel_name(a.rel());
                    let types = v.columns_of(rel).unwrap_or_default();
                    let at = |c: usize| a.args().nth(c).and_then(|t| t.var()).map(|s| (s, types.get(c).map_or("node".to_owned(), |(_, t)| t.clone())));
                    // A file-local rule's every read is of its document: its own located columns first, else a node.
                    staging.split.locations.get(rel).into_iter().flatten().find_map(|&c| at(c))
                        .or_else(|| a.args().zip(&types).find_map(|(t, (_, ty))| t.var().filter(|_| ty == "node").map(|s| (s, ty.clone()))))
                        .or_else(|| crate::code_rule_dsl::logic::front::document_column(rel).and_then(at))
                }
                _ => None,
            });
            for (at, l) in r.body().enumerate() {
                let (a, in_agg) = match l.view() {
                    Lit::Atom(a) => (a, false),
                    Lit::Agg { atom, .. } => (atom, true),
                    _ => continue,
                };
                let e = v.rel_name(a.rel());
                if !probed(e) {
                    continue;
                }
                // The body without this read: the file-local atoms, and the other exports' reads, with the nearest
                // ancestors and matchers that tie their nodes (`nearest(c, f, dj_region_stop)` between a def and its
                // call): without them a probe joined two nodes of no relation, and the split put it in the cross part
                // (decision 0727).
                let others: Vec<(usize, _)> = r.body().enumerate().filter(|(i, l)| *i != at && matches!(l.view(), Lit::Atom(a) if !a.neg()) || *i != at && matches!(l.view(), Lit::Nearest { .. } | Lit::Ast { .. })).collect();
                let bound = bound_by(&mut others.iter().map(|(_, l)| l));
                let tests = tests_over(&bound);
                let other_names: Vec<String> = others.iter().map(|(_, l)| match l.view() {
                    Lit::Atom(o) => read_name(v.rel_name(o.rel())),
                    _ => String::new(),
                }).collect();
                let fixed: Vec<(usize, TermRef<'_>)> = a
                    .args()
                    .enumerate()
                    .filter(|(_, t)| match t {
                        TermRef::Var(s) => bound.contains(s),
                        TermRef::Int(_) | TermRef::Str(_) | TermRef::Branded(_) => true,
                        _ => false,
                    })
                    .collect();
                // A rule binding no location still fixes the read where the values come from the file's own rows: a
                // relation of values its rules derive per file (decision 0680, `pt_wsown`'s `pt_wsmod(m)`, the file's
                // own module). Its probe is those values alone, and the split places it: per file, it keys the entry
                // by the export's rows at them; elsewhere it keys nothing, and the export is read whole
                // (`memo::StageDigests`), as it was for every such read.
                // An export its phase declares a key for (decision 0705, a setting) is keyed by its declaration where
                // no located probe reads it: a probe of values alone is not made for it.
                let declared = crate::code_rule_dsl::typing::file_local::setting_input(e);
                let (false, false) = (in_agg, fixed.is_empty() || (node.is_none() && (others.is_empty() || declared))) else {
                    whole.insert(read_name(e));
                    continue;
                };
                // A probe of values alone (no location) whose fixed columns the rest of the body does not tie: one probe
                // a group of them, each with its own literals. As one, its rows were every group's rows times every
                // other's (points-to's `pt_type_of_all(n, t) :- pt_vpos_t(n), pt_tv(n, "builtin", v), pt_btype(v, t)`:
                // every position times every builtin's value, past 6 GB on the data layer). A probe of fewer columns
                // keys the file's entry by more of the export's rows, so each still holds every row the read takes.
                let vars = |l: &crate::code_rule_dsl::logic::program_image::LitRef<'_>| -> Vec<crate::code_rule_dsl::logic::program_image::Slot> {
                    match l.view() {
                        Lit::Cmp { l: x, r: y, .. } => {
                            let mut vs = Vec::new();
                            vars_of(x, &mut vs);
                            vars_of(y, &mut vs);
                            vs
                        }
                        _ => bound_by(&mut std::iter::once(l)),
                    }
                };
                let parts = if node.is_none() {
                    let fixed_vars: Vec<_> = fixed.iter().map(|(_, t)| t.var()).collect();
                    let other_vars: Vec<_> = others.iter().map(|(_, l)| vars(l)).collect();
                    let test_vars: Vec<_> = tests.iter().map(&vars).collect();
                    tied_parts(&fixed_vars, &other_vars, &test_vars)
                } else { vec![((0..fixed.len()).collect(), (0..others.len()).collect(), (0..tests.len()).collect())] };
                for (fs, os, ts) in parts {
                    let part_fixed: Vec<(usize, TermRef<'_>)> = fs.iter().map(|&i| fixed[i]).collect();
                    let part_tests: Vec<_> = ts.iter().map(|&i| tests[i]).collect();
                    let cols: Vec<usize> = part_fixed.iter().map(|(c, _)| *c).collect();
                    let probe = {
                        use sha2::Digest as _;
                        let d: [u8; 32] = sha2::Sha256::new().chain_update(e.as_bytes()).finalize().into();
                        // One with no location is another relation (`_v`, its values): its columns are not a located probe's.
                        let valued = if node.is_none() { "_v" } else { "" };
                        format!("{PROBE}{}_{}{valued}", d[..4].iter().map(|b| format!("{b:02x}")).collect::<String>(), cols.iter().map(usize::to_string).collect::<Vec<_>>().join("_"))
                    };
                    if !probes.iter().any(|(p, _, _)| *p == probe) {
                        let types = v.columns_of(e).unwrap_or_default();
                        let mut decl: Vec<(String, String)> = node.iter().map(|(_, t)| ("n".to_owned(), t.clone())).collect();
                        decl.extend(cols.iter().map(|&c| (format!("c{c}"), types[c].1.clone())));
                        let decl: Vec<(&str, &str)> = decl.iter().map(|(c, t)| (c.as_str(), t.as_str())).collect();
                        b.fields().declare(&probe, &decl);
                        b.fields().add_output(&probe);
                        probes.push((probe.clone(), read_name(e), cols.clone()));
                    }
                    let mut head: Vec<_> = node.iter().map(|(n, _)| t_of(r, TermRef::Var(*n))).collect();
                    head.extend(part_fixed.iter().map(|(_, t)| t_of(r, *t)));
                    let mut rb = b.rule().head(probe.as_str(), &head);
                    for ((_, l), named) in os.iter().map(|&i| (&others[i], &other_names[i])) {
                        rb = match l.view() {
                            // Another export's read, under the name the program reads it by (a staged one, its stage's).
                            Lit::Atom(o) if probed(v.rel_name(o.rel())) => {
                                let terms: Vec<_> = o.args().map(|t| t_of(r, t)).collect();
                                rb.atom_with(named.as_str(), &terms, false, o.gated())
                            }
                            _ => rb.lit(v, r, *l),
                        };
                    }
                    for l in &part_tests {
                        rb = rb.lit(v, r, *l);
                    }
                    rb.finish().map_err(Error::Plan)?;

                }
            }
        }
        b.finish().map_err(Error::Plan)?.0
    };
    crate::code_rule_dsl::logic::profile::decision("staging", || format!("{name}: {} staged, {} relations below them; {} probes, {} exports read whole", exports.len(), below.len() - exports.len(), probes.len(), whole.len()));
    let mut held: Vec<HeldStage> = crate::code_rule_dsl::logic::profile::with_bound(|s: &Stages| {
        s.0.iter().map(|h| HeldStage { name: h.name.clone(), program: h.program.clone(), probes: h.probes.clone(), whole: h.whole.clone() }).collect()
    });
    held.push(HeldStage { name: name.clone(), program: stage, probes: probes.clone(), whole: whole.clone() });
    let bound = crate::code_rule_dsl::logic::profile::bind(Stages(std::sync::Arc::new(held)));
    Ok(Some((left, Staged { _bound: bound, name, exports, probes, whole })))
}

/// The prefix of an existence read's relation (`existence_reads`).
pub const ANY: &str = "rr_any_";

/// `v` with each read of a located relation that leaves every placing column open (`class_def(_, c)`: is `c` a class
/// in any file) read from a relation of the columns it fixes, `rr_any_<relation>_<columns>(c) :- class_def(_, c)`
/// (decision 0709 §1): a relation of names, where none of those columns is a node. Its rows are the read's: a rule's
/// meaning is unchanged. `None` where no read is such.
fn existence_reads(v: &std::sync::Arc<Version>) -> Result<Option<std::sync::Arc<Version>>> {
    use crate::code_rule_dsl::logic::program_image::fields::FieldsMut;
    use crate::code_rule_dsl::logic::program_image::{Builder, Lit, TermRef, build::{T, t_of}};
    let whole = crate::code_rule_dsl::logic::program_image::manager::analysis::<crate::code_rule_dsl::typing::file_local::FileLocal>(v).map_err(Error::Plan)?;
    // The relations rules derive, once: asked per atom of each rule, the rules were scanned for each.
    let derived: BTreeSet<_> = v.rules().map(|q| q.head().rel()).collect();
    // The read's relation and the columns it keeps, where it is one.
    let open = |a: crate::code_rule_dsl::logic::program_image::AtomRef<'_>| -> Option<(String, Vec<usize>)> {
        let rel = v.rel_name(a.rel());
        let placing = whole.placing(rel);
        // A finding's place (`rr_place_…`, also under a combined run's prefix, `p31_rr_place_…`: a path and a line,
        // decision 0290) is read to place its finding, not asked of every file: through a relation of its path and
        // line, its reader was no output, and the split refused the move that places it.
        let place = rel.starts_with("rr_place_") || rel.split_once('_').is_some_and(|(p, r)| p.len() > 1 && p.starts_with('p') && p[1..].bytes().all(|b| b.is_ascii_digit()) && r.starts_with("rr_place_"));
        if placing.is_empty() || place || !derived.contains(&a.rel()) {
            return None;
        }
        let types = v.columns_of(rel)?;
        let args: Vec<TermRef<'_>> = a.args().collect();
        if !placing.iter().all(|&c| matches!(args.get(c), Some(TermRef::Wild))) {
            return None;
        }
        let kept: Vec<usize> = (0..args.len()).filter(|&c| !matches!(args[c], TermRef::Wild)).collect();
        (!kept.is_empty() && kept.iter().all(|&c| types.get(c).is_some_and(|(_, t)| t != "node"))).then(|| (rel.to_owned(), kept))
    };
    let name = |rel: &str, cols: &[usize]| format!("{ANY}{rel}_{}", cols.iter().map(usize::to_string).collect::<Vec<_>>().join("_"));
    // A native's rule is its spec's read of its input, kept as written: the native reads the input itself (a
    // `match_all` over a context that also holds the node placing each text, decision 0677, reads its texts, column 0,
    // in each file). Read through a relation of the text alone, the native moved into the cross-file part, where the
    // context it scans is no table.
    let natives = {
        let d = crate::code_rule_dsl::logic::program_image::manager::analysis::<crate::code_rule_dsl::logic::plan::fields::FieldsData>(v).map_err(Error::Plan)?;
        let f = crate::code_rule_dsl::logic::plan::fields::Fields::over(v, &d);
        v.rules().map(|r| r.head().rel()).filter(|&h| f.native(v.rel_name(h)).is_some()).collect::<BTreeSet<_>>()
    };
    // A callable's rule (decision 0725) is kept as written too: it runs in the file its request is routed to, and its
    // read with the placing columns open (`qtouch(_, q, v)`) is of that file's rows, not of any file's. Read through a
    // relation of names, the callee read no relation of its file, and the call was refused.
    let callables: BTreeSet<String> = rerail_corpus_prep::code_rule_dsl::logic::plan::corpus::preparation::callable::declared(v)
        .map_err(Error::Plan)?
        .into_iter()
        .map(|c| c.rel)
        .collect();
    let reading: Vec<_> = v
        .rules()
        .filter(|r| !natives.contains(&r.head().rel()) && !callables.contains(v.rel_name(r.head().rel())))
        .filter(|r| r.body().any(|l| matches!(l.view(), Lit::Atom(a) if open(a).is_some())))
        .collect();
    if reading.is_empty() {
        return Ok(None);
    }
    let mut b = Builder::on(v);
    let ids: BTreeSet<_> = reading.iter().map(|r| r.id()).collect();
    b.retain(|r| !ids.contains(&r.id()));
    let mut made: BTreeSet<String> = BTreeSet::new();
    for r in &reading {
        for l in r.body() {
            if let Lit::Atom(a) = l.view()
                && let Some((rel, kept)) = open(a)
                && made.insert(name(&rel, &kept))
            {
                let types = v.columns_of(&rel).unwrap_or_default();
                let cols: Vec<(String, String)> = kept.iter().map(|&c| (format!("c{c}"), types[c].1.clone())).collect();
                let cols: Vec<(&str, &str)> = cols.iter().map(|(c, t)| (c.as_str(), t.as_str())).collect();
                let any = name(&rel, &kept);
                b.fields().declare(&any, &cols);
                let vars: Vec<String> = (0..types.len()).map(|c| format!("c{c}")).collect();
                let head: Vec<T<'_>> = kept.iter().map(|&c| T::Var(vars[c].as_str())).collect();
                let body: Vec<T<'_>> = (0..types.len()).map(|c| if kept.contains(&c) { T::Var(vars[c].as_str()) } else { T::Wild }).collect();
                b.rule().head(any.as_str(), &head).atom(rel.as_str(), &body).finish().map_err(Error::Plan)?;
            }
        }
    }
    for r in &reading {
        let mut rb = b.rule().head_from(v, *r, r.head());
        for l in r.body() {
            rb = match l.view() {
                Lit::Atom(a) if let Some((rel, kept)) = open(a) => {
                    let args: Vec<TermRef<'_>> = a.args().collect();
                    let terms: Vec<T<'_>> = kept.iter().map(|&c| t_of(*r, args[c])).collect();
                    let any = made.get(&name(&rel, &kept)).expect("made above");
                    rb.atom_with(any.as_str(), &terms, a.neg(), a.gated())
                }
                _ => rb.lit(v, *r, l),
            };
        }
        rb.finish().map_err(Error::Plan)?;
    }
    Ok(Some(b.finish().map_err(Error::Plan)?.0))
}

/// One round of an asked phase (decision 0705): the rows of its asks it ended with, and its per-file memo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Round {
    /// The rows of the rounds' export it ended with.
    pub asks: usize,
    /// The run's files, and its per-file memo: files read from it, and chunks whose rows it could not keep
    /// (`Report::files`, `Report::memo`).
    pub files: usize,
    pub memo: (usize, usize),
    /// The most rules a chunk of its partial hits ran (`Report::memo_partial_rules`).
    pub partial_rules: usize,
    /// The chunk mixes whose constants it measured (`Report::constants_measured`).
    pub constants_measured: usize,
}

/// One phase's run, as the reader's run reports it.
pub struct PhaseRun {
    pub name: String,
    pub report: Report,
    /// The rows of each export its reader read (the run made no other).
    pub exports: Vec<(String, usize)>,
    /// An asked phase's rounds (decision 0705), in order: none for a phase run once.
    pub rounds: Vec<Round>,
    /// How the exports its reader read are keyed in the reader's memo, by the reader's relation (decision 0705).
    pub keys: Vec<(String, crate::code_rule_dsl::logic::plan::phased::Keyed)>,
    /// The phase's frame (`frame`): its key, and its facts where this run made them (the reader's run keeps them, and
    /// names the frame either way, so collection keeps it while it keeps the run).
    pub frame: Option<([u8; 32], Option<super::frame::Frame<'static>>)>,
}

pub(crate) type Facts = BTreeMap<String, Vec<Vec<Value>>>;

/// The facts `prog` reads from earlier phases (`<phase>__<export>`), each phase run first in its own space, and the
/// phases' runs, in the order they ran.
pub fn facts(prog: &(impl ProgramFields + ?Sized), shape: &super::shape::Shape, root: &Path, modes: &str, binding: Binding, chunk_nodes: usize, typing: &Typing, options: &serde_json::Value) -> Result<(Facts, Vec<PhaseRun>)> {
    facts_in(prog, shape, root, modes, binding, chunk_nodes, typing, options, &mut BTreeMap::new())
}

/// A stage's exports as its run left them, by its name and the exports made (`facts_in`'s memo).
type StageRows = BTreeMap<(String, Vec<String>), BTreeMap<String, Vec<Vec<Value>>>>;

/// `facts`, each stage run once for the whole call. A stage reading an earlier stage's exports (layered stages, a
/// later one over a file's reads of an earlier one's) runs that one first, inside its own run, as an upstream phase;
/// the program reads both. A stage's exports are its rules' over the run's documents, the same each time asked: run
/// again for the program, the earlier stage made them twice (two of the 50-file data layer's seven stages).
#[allow(clippy::too_many_arguments)]
fn facts_in(prog: &(impl ProgramFields + ?Sized), shape: &super::shape::Shape, root: &Path, modes: &str, binding: Binding, chunk_nodes: usize, typing: &Typing, options: &serde_json::Value, stage_rows: &mut StageRows) -> Result<(Facts, Vec<PhaseRun>)> {
    // A phase's own run: its upstream facts were worked out by the run that started it. Its own stage (decision 0709,
    // `stage`: a phase run once is staged as a program is) is not one of those: it is cut from the phase's program in
    // its own run, and run here.
    let handed = declared(prog).and_then(|me| crate::code_rule_dsl::logic::profile::with_bound(|h: &HandedDown| h.0.last().filter(|(n, _)| *n == me.name).map(|(_, f)| Facts::clone(f))));
    let (mut facts, mut runs) = (handed.clone().unwrap_or_default(), Vec::new());
    if handed.is_some() && !wanted_in(prog, shape, options.get("phase_dir").and_then(|v| v.as_str()).map(Path::new))?.keys().any(|n| staged(n).is_some()) {
        return Ok((facts, runs));
    }
    // The constants' own run (`constants::derive`) reads no phase: its relations are made from no document, and a
    // phase's exports are the run's inputs, never a constant. Run under its options, a phase would be a constants
    // run itself, writing none of its exports.
    if options.get(super::constants::OWN).is_some() {
        return Ok((facts, runs));
    }
    let dir = options.get("phase_dir").and_then(|v| v.as_str()).map(PathBuf::from);
    for (name, reads) in wanted_in(prog, shape, dir.as_deref())? {
        // A stage (decision 0709): a phase cut from the program it runs before, held for the run, not a file.
        let staged = staged(&name);
        if handed.is_some() && staged.is_none() {
            continue;
        }
        // Phase 1 ran before any phase, for the run (`PhaseOne`): its exports are handed on as it left them. A run
        // that did not run it (given its files, or with `RERAIL_SOURCES_PHASE=off`) reads none.
        if name == SOURCES {
            // Its program is there (a builtin), though phase 1 ran it already.
            let _ = source(&name, dir.as_deref())?.expect("sources.rerail, a builtin phase program");
            let rows = crate::code_rule_dsl::logic::profile::with_bound(|p: &HeldPhaseOne| p.0.as_ref().map(|o| o.rows.clone())).unwrap_or_default();
            hand_on(&reads, &rows, &mut facts);
            continue;
        }
        // An earlier phase that reads a phase of its own runs that one first, inside its run (struct, then types).
        let _running = Running::enter(&name)?;
        // A stage's program is held for the run, lowered there; a phase file's is lowered with its store entry.
        // A stage's program has no source; a phase file's text keys its asked rounds' kept asks (decision 0705).
        let src = match &staged {
            Some(_) => String::new(),
            None => source(&name, dir.as_deref())?.expect("a phase program"),
        };
        let (program, entry) = match &staged {
            Some(p) => (std::sync::Arc::clone(p), None),
            None => lowered_entry(&src)?,
        };
        // A later phase sees the libraries only through what earlier ones hand on (0083 §1: P3 loads nothing). A stage
        // is the program's own rules: it loads what the program does.
        if staged.is_none() && shape.made.contains("load") && loads_documents(&program, dir.as_deref(), &mut BTreeSet::new())? {
            return Err(Error::Plan(format!("a program reading phase {name}, whose fixed point loaded documents, loads documents itself: it reads the libraries through {name}'s exports")));
        }
        let declared = declared(&*program).ok_or_else(|| Error::Plan(format!("{name}.rerail: no `.phase {name}`")))?;
        if declared.name != name {
            return Err(Error::Plan(format!("{name}.rerail says `.phase {}`", declared.name)));
        }
        for export in &declared.exports {
            let cols = program.columns_of(declared.relation(export)).ok_or_else(|| Error::Plan(format!("{name}.rerail exports {export}, which it does not declare")))?;
            if let Some((c, _)) = cols.iter().find(|(_, t)| t == "node") {
                return Err(Error::Plan(format!("{name}.rerail exports {export}, whose column {c} is a node: an export names symbols, which an edit does not renumber")));
            }
            if staged.is_none() && cols.first().is_none_or(|(_, t)| t != "symbol" && t != "sym") {
                return Err(Error::Plan(format!("{name}.rerail exports {export}: its first column, the row's granule, must be a symbol")));
            }
        }
        for (rel, export) in &reads {
            if !declared.exports.contains(export) {
                return Err(Error::Plan(format!("{rel}: phase {name} does not export {export} (a phase's other relations are its own)")));
            }
            let (want, have) = (program.columns_of(declared.relation(export)).unwrap_or_default(), prog.columns_of(rel).unwrap_or_default());
            let ty = |t: &str| if t == "sym" { "symbol".to_owned() } else if t == "int" { "number".to_owned() } else { t.to_owned() };
            if want.len() != have.len() || want.iter().zip(&have).any(|((_, a), (_, b))| ty(a) != ty(b)) {
                return Err(Error::Plan(format!("{rel}: {} columns, where phase {name}'s {export} has {}", have.len(), want.len())));
            }
        }
        // The phase's run: its own program, its own scratch, the exports its reader reads written as its outputs. An
        // export no rule of the reader reads is no output, so preparation drops it and every rule only it reached
        // ("relations no output reads"): `bandit-b113` reads none of `py_names`' Django facts, which made 700,000 rows
        // over 224 files. The earlier phases it reads run first (struct, then types), and are listed with the
        // reader's, in the order they ran, each once.
        let wanted: Vec<String> = reads.iter().map(|(_, e)| e.clone()).collect::<BTreeSet<String>>().into_iter().collect();
        // An asked phase (decision 0705): it runs in rounds, each handed the export `.rounds` names as the last round
        // left it, under its own name (`py_names__ask_in`), until a round leaves it as it was handed. Its exports are
        // keyed in its readers' memo as it declares (`.export asked_at by_path 1`).
        let keys = keyed(&name, &*program, &declared)?;
        let rounds_of = declared.rounds.clone();
        // Each rounds' export and the name a round reads its last rows under (`py_names__ask_in`).
        let own_reads: Vec<(String, String)> = rounds_of.iter().map(|r| (r.clone(), format!("{name}{SEP}{r}"))).collect();
        for (r, own) in &own_reads {
            if !declared.exports.contains(r) {
                return Err(Error::Plan(format!("{name}.rerail: `.rounds {r}`: {r} is not an export")));
            }
            if program.columns_of(own).map(|c| c.iter().map(|(_, t)| t.clone()).collect::<Vec<_>>()) != program.columns_of(declared.relation(r)).map(|c| c.iter().map(|(_, t)| t.clone()).collect::<Vec<_>>()) {
                return Err(Error::Plan(format!("{name}.rerail: `.rounds {r}`: it reads the last round's as {own}, declared as {r} is")));
            }
            if !keys.iter().any(|(e, k)| e == r && matches!(k, crate::code_rule_dsl::logic::plan::phased::Keyed::ByPath(_))) {
                return Err(Error::Plan(format!("{name}.rerail: `.rounds {r}`: {r} is read at a file's own path, so it is declared `{r} by_path`")));
            }
        }
        let made: Vec<String> = wanted.iter().cloned().chain(rounds_of.iter().cloned()).collect::<BTreeSet<String>>().into_iter().collect();
        let memo_key = (staged.is_some() && rounds_of.is_empty()).then(|| (name.clone(), made.clone()));
        if let Some(rows) = memo_key.as_ref().and_then(|k| stage_rows.get(k)) {
            hand_on(&reads, rows, &mut facts);
            continue;
        }
        // Its exports are its outputs: the program read, given them (decision 0249), not its text with an `.output`
        // after it read again. A phase naming no language runs in its reader's (as phase 1 does): a library read by
        // programs of several languages (tsx/names.rerail, by TypeScript's and Vue's) resolves over the reader's
        // documents (decision 0665). The reader's dialect is in the options both runs share.
        let handed = {
            use crate::code_rule_dsl::logic::program_image::fields::FieldsMut;
            let mut b = crate::code_rule_dsl::logic::program_image::Builder::on(&program);
            let mut settings = ProgramFields::settings(&*program);
            if !settings.iter().any(|(k, _)| k == "language")
                && let Some(language) = ProgramFields::settings(prog).into_iter().find(|(k, _)| k == "language")
            {
                settings.push(language);
                b.fields().set_field(crate::code_rule_dsl::logic::program_facts::Field::Settings(&settings));
            }
            for e in &made {
                b.fields().add_output(declared.relation(e));
            }
            b.finish().map_err(Error::Plan)?.0
        };
        // The phases it reads, as far as its wanted exports reach.
        let (upstream, upstream_runs) = facts_in(&*handed, &crate::code_rule_dsl::logic::program_image::manager::analysis::<super::shape::Shape>(&handed).unwrap_or_else(|_| std::sync::Arc::new(super::shape::Shape::of(&handed))), root, modes, binding, chunk_nodes, typing, options, stage_rows)?;
        for r in upstream_runs {
            if !runs.iter().any(|x: &PhaseRun| x.name == r.name) {
                runs.push(r);
            }
        }
        // Its own reads of the rounds' exports, keyed by a file's own path in its own run, as a reader's are.
        let own_keys: Vec<(String, crate::code_rule_dsl::logic::plan::phased::Keyed)> =
            own_reads.iter().filter_map(|(r, own)| keys.iter().find(|(e, _)| e == r).map(|(_, k)| (own.clone(), k.clone()))).collect();
        let kept_key = (!rounds_of.is_empty()).then(|| kept_asks_key(&name, &src, root));
        // Round 1 starts from the asks the last run over this root ended with: an edit that changes no ask takes one
        // round. A stale ask is made again from nothing (the rounds' exports are derived afresh each round), so where
        // it starts changes no answer.
        let kept_rows: Option<Vec<u8>> = kept_key.as_ref().and_then(|k| super::observe(|o| o.run_record(k))).map(|(_, rows)| rows);
        let mut asks: BTreeMap<String, Vec<Vec<Value>>> = untagged(kept_rows.as_deref().and_then(decode_rows).unwrap_or_default(), &rounds_of);
        let mut rounds: Vec<Round> = Vec::new();
        let _measured = (!rounds_of.is_empty()).then(|| crate::code_rule_dsl::logic::profile::bind(RoundsMeasured(Some(Default::default()))));
        let (report, rows) = loop {
            let mut down = upstream.clone();
            for (r, own) in &own_reads {
                down.insert(own.clone(), asks.get(r).cloned().unwrap_or_default());
            }
            let _keys = (!own_keys.is_empty()).then(|| crate::code_rule_dsl::logic::plan::phased::bind_keys(own_keys.clone()));
            let _down = HandingDown::enter(&name, down);
            let mut image = Vec::new();
            let report = {
                // The phase's own run, its jobs' spans under it (`profile::span_at`).
                let _s = crate::code_rule_dsl::logic::profile::span(|| format!("phase {name}: run"));
                super::run_read_handing(&handed, None, root, Path::new(""), modes, binding, chunk_nodes, typing, options, Some(&mut image), super::FactPhase::of(entry.as_ref()))?
            };
            let rows = { let _s = crate::code_rule_dsl::logic::profile::span(|| format!("phase {name}: its exports read")); read_exports(&name, &*program, &declared, &made, &image)? };
            if rounds_of.is_empty() {
                break (report, rows);
            }
            let got: BTreeMap<String, Vec<Vec<Value>>> = rounds_of.iter().map(|r| (r.clone(), rows.get(r).cloned().unwrap_or_default())).collect();
            rounds.push(Round { asks: got.values().map(Vec::len).sum(), files: report.files, memo: report.memo, partial_rules: report.memo_partial_rules, constants_measured: report.constants_measured });
            let changed: Vec<(&String, BTreeSet<String>)> = rounds_of
                .iter()
                .filter_map(|r| {
                    let (was, now) = (row_set(asks.get(r).map_or(&[][..], Vec::as_slice)), row_set(&got[r]));
                    (was != now).then(|| (r, now.difference(&was).cloned().collect()))
                })
                .collect();
            if changed.is_empty() {
                break (report, rows);
            }
            if rounds.len() >= MAX_ROUNDS {
                let added = changed.iter().map(|(r, added)| format!("{} asks of {r}, {:?}", added.len(), added.iter().take(8).collect::<Vec<_>>())).collect::<Vec<_>>().join("; ");
                return Err(Error::Plan(format!("phase {name}: its asks still grow after {MAX_ROUNDS} rounds (decision 0705): the last round added {added}; a rule that makes a new ask from an answer of its own never ends")));
            }
            asks = got;
        };
        // Written only when the asks changed: a run that ends with the asks it started from writes nothing (`RERAIL_WARM`).
        if let Some(k) = &kept_key {
            let was = untagged(kept_rows.as_deref().and_then(decode_rows).unwrap_or_default(), &rounds_of);
            let same = kept_rows.is_some() && rounds_of.iter().all(|r| row_set(was.get(r).map_or(&[][..], Vec::as_slice)) == row_set(asks.get(r).map_or(&[][..], Vec::as_slice)));
            if !same {
                super::observe(|o| o.put_run_record(k, &super::reuse::encode_lists::<&str>(&[]), &encode_rows(&tagged(&asks))));
            }
        }
        { let _s = crate::code_rule_dsl::logic::profile::span(|| format!("phase {name}: handed on")); hand_on(&reads, &rows, &mut facts); }
        let exports: Vec<(String, usize)> = wanted.iter().map(|e| (e.clone(), rows.get(e).map_or(0, |v| v.len()))).collect();
        if let Some(k) = memo_key {
            stage_rows.insert(k, rows);
        }
        crate::code_rule_dsl::logic::profile::decision(&format!("phase {name}: handed on"), || {
            let all: usize = exports.iter().map(|(_, n)| n).sum();
            let each = exports.iter().map(|(e, n)| format!("{e} {n}")).collect::<Vec<_>>().join(", ");
            let rounds = rounds.iter().map(|r| format!("{} asks, {} of {} files built", r.asks, r.files - r.memo.0, r.files)).collect::<Vec<_>>().join("; ");
            format!("{all} rows: {each}{}", if rounds.is_empty() { String::new() } else { format!("; rounds: {rounds}") })
        });
        // How the reader's relations are keyed in its memo: as the phase declares its exports.
        let reader_keys = reads.iter().filter_map(|(rel, e)| keys.iter().find(|(k, _)| k == e).map(|(_, k)| (rel.clone(), k.clone()))).collect();
        runs.push(PhaseRun { name, report, exports, frame: None, rounds, keys: reader_keys });
    }
    Ok((facts, runs))
}

/// The facts handed down to the innermost phase under way on this thread (phase 1's `observer__source_file`), as text:
/// a phase's run is a function of them as of its program, so the whole-run cutoff keys its record by them too.
pub(super) fn handed_down_text() -> String {
    crate::code_rule_dsl::logic::profile::with_bound(|h: &HandedDown| h.0.last().map(|(n, f)| format!("{n}\0{f:?}")).unwrap_or_default())
}

/// Content already observed for source requests, available before the request waves start.
pub fn observed_source_digests() -> Vec<[u8; 32]> {
    crate::code_rule_dsl::logic::profile::with_bound(|handed: &HandedDown| {
        handed.0.last().and_then(|(_, facts)| facts.get("observer__source_file"))
            .into_iter().flatten()
            .filter_map(|row| match row.get(3) {
                Some(Value::Str(digest)) => crate::content_store::observe::unhex(digest),
                _ => None,
            })
            .collect::<std::collections::BTreeSet<_>>().into_iter().collect()
    })
}

/// The files handed down to the innermost phase under way on this thread (phase 1's `observer__source_file`, with
/// `observer__source_path`), known before its first wave: each one's paths (as given, and as loaded where that is
/// another), its module and its content's digest.
pub(super) fn handed_files() -> Vec<(Vec<String>, String, [u8; 32])> {
    crate::code_rule_dsl::logic::profile::with_bound(|handed: &HandedDown| {
        let Some((_, facts)) = handed.0.last() else { return Vec::new() };
        let text = |v: Option<&Value>| match v {
            Some(Value::Str(s)) => Some(s.to_string()),
            _ => None,
        };
        let loaded: HashMap<String, String> = facts.get("observer__source_path").into_iter().flatten().filter_map(|r| Some((text(r.first())?, text(r.get(1))?))).collect();
        facts
            .get("observer__source_file")
            .into_iter()
            .flatten()
            .filter_map(|r| {
                let path = text(r.first())?;
                let digest = crate::content_store::observe::unhex(&text(r.get(3))?)?;
                let mut paths = vec![path.clone()];
                paths.extend(loaded.get(&path).filter(|f| **f != path).cloned());
                Some((paths, text(r.get(1))?, digest))
            })
            .collect()
    })
}

/// Whether a phase's run is under way on this thread (its documents are its own: phase 1 does not run inside it).
pub fn in_phase() -> bool {
    crate::code_rule_dsl::logic::profile::with_bound(|r: &Phases| !r.0.is_empty())
}

/// The innermost phase whose run is under way on this thread, if any: its facts are its own fact space's.
pub fn current() -> Option<String> {
    crate::code_rule_dsl::logic::profile::with_bound(|r: &Phases| r.0.last().cloned())
}

/// Phase 1's program, the builtin one.
pub(super) fn sources_path() -> PathBuf {
    rerail_store::source_tree::native().join("src/code_rule_dsl/typing/programs/sources.rerail")
}

/// Phase 1, `sources` (decision 0104): the run's source files, each `(path, module, grammar, content digest)`, loaded
/// as documents by `sources.rerail`, its own run of the same engine, with the libraries their imports reach. What it hands
/// on is each file that became a document, `(path, grammar, content)`, in the order given, and each library document:
/// the later phases' documents.
pub fn sources(
    files: &[(String, String, String, String)],
    // The texts the run read for `files`' digests, which this phase's builder borrows (decision 0300).
    texts: &super::texts::Sources,
    label: &str,
    root: &Path,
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
        return Ok((one, PhaseRun { name: NAME.to_owned(), report: Report::default(), exports, frame: None, rounds: Vec::new(), keys: Vec::new() }));
    }
    // The phase's identity across processes (`frame`): the batch's key's parts and the engine.
    let identity: [u8; 32] = {
        use sha2::Digest as _;
        let mut hash = sha2::Sha256::new();
        hash.update(b"rerail.phase-frame/v1\0");
        hash.update(crate::code_rule_dsl::build_ids::engine().as_bytes());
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
        hash.finalize().into()
    };
    let (program, entry) = lowered_entry(&src)?;
    let declared = declared(&*program).ok_or_else(|| Error::Plan(format!("{NAME}.rerail: no `.phase {NAME}`")))?;
    // Its documents are those it loads: it is given no file of its own, and its language is the run's. The program
    // read, given that language and its exports as its outputs (decision 0249), not its text with directives after it.
    let handed = {
        use crate::code_rule_dsl::logic::program_image::fields::FieldsMut;
        let mut b = crate::code_rule_dsl::logic::program_image::Builder::on(&program);
        let mut settings = ProgramFields::settings(&*program);
        settings.push(("language".to_owned(), label.to_owned()));
        b.fields().set_field(crate::code_rule_dsl::logic::program_facts::Field::Settings(&settings));
        for e in &declared.exports {
            b.fields().add_output(declared.relation(e));
        }
        b.finish().map_err(Error::Plan)?.0
    };
    // Its run asks for the whole-run cutoff (`reuse`), whatever the run's own options say, as phase 0's runs do: its
    // key holds the files handed down to it, and its record what it consulted (the directories, files and library
    // documents its imports read). A run over the same files as the last one (a session's run with nothing edited,
    // a full run beside it, a rule's edit) writes its exports again and evaluates nothing. Asked only where the run
    // asked, every run of a session evaluated `sources.rerail` over its unchanged files again.
    let mut options = options.clone();
    if let Some(o) = options.as_object_mut() {
        o.insert("inputFiles".to_owned(), serde_json::Value::Array(Vec::new()));
        o.insert("reuse".to_owned(), serde_json::Value::Bool(true));
    } else {
        options = serde_json::json!({ "inputFiles": [], "reuse": true });
    }
    // Kept by an earlier process, and every read of its run as it was: its exports, the phase not run.
    let store = if super::keeps_store() { reading_store() } else { None };
    if let Some(kept) = store.as_deref().and_then(|store| { let _s = crate::code_rule_dsl::logic::profile::span(|| "phase 1's frame, read".into()); super::frame::get(store, &identity) }) {
        let _s = crate::code_rule_dsl::logic::profile::span(|| "phase 1's frame, its reads checked".into());
        let summary = super::Summary::decode(&kept.summary);
        let changes = match summary {
            Some(summary) => super::changes_of(&[], &[], Some(&handed), root, typing, &options, &kept.reads, Some(summary))?,
            None => None,
        };
        match changes {
            Some(changed) if changed.is_empty() => {
                crate::code_rule_dsl::logic::profile::decision("phase 1 (sources.rerail)", || format!("kept: every one of its run's {} reads as it was, its exports taken, not run (t33 K4)", kept.reads.len()));
                // Its exports, read off the image its run wrote, as that run read them.
                let rows = read_exports(NAME, &*program, &declared, &declared.exports, &kept.image)?;
                let (one, exports) = one_of_rows(root, label, files, &declared, rows);
                let report = Report { consulted: kept.reads, plans: kept.plans, ..Report::default() };
                return Ok((one, PhaseRun { name: NAME.to_owned(), report, exports, frame: Some((identity, None)), rounds: Vec::new(), keys: Vec::new() }));
            }
            Some(changed) => crate::code_rule_dsl::logic::profile::decision("phase 1 (sources.rerail)", || format!("its frame not taken: {} documents it read changed", changed.len())),
            None => crate::code_rule_dsl::logic::profile::decision("phase 1 (sources.rerail)", || "its frame not taken: a read of its run changed".to_owned()),
        }
    }
    // The observer's facts: stated, handed down as a phase's exports are (they are its inputs, not its program).
    let stated: Vec<Vec<Value>> = files.iter().map(|(p, m, g, c)| vec![Value::Str(p.clone().into()), Value::Str(m.clone().into()), Value::Str(g.clone().into()), Value::Str(c.clone().into())]).collect();
    // Each file's canonical path, by the observer's (a directory at a time, on the pool, and each one this run
    // resolved before as it was): spelled with `/` on every OS, as the rules join and split paths (`corpus::slashed`).
    let canonical: Vec<Option<PathBuf>> = if crate::git_workspace::snapshot::contains(root) {
        Vec::new()
    } else {
        let joined: Vec<PathBuf> = files.iter().map(|(p, ..)| root.join(p)).collect();
        crate::content_store::observe::Observer::canonical_all(|f| super::observe(|o| f(o)), &joined)
    };
    let paths = files.iter().enumerate().filter_map(|(i, (p, _, _, _))| {
        let file = if crate::git_workspace::snapshot::contains(root) { p.clone() } else { super::slashed(canonical[i].as_deref()?) };
        Some(vec![Value::Str(p.clone().into()), Value::Str(file.into())])
    }).collect();
    let _down = HandingDown::enter(NAME, Facts::from([
        ("observer__source_file".to_owned(), stated),
        ("observer__source_path".to_owned(), paths),
    ]));
    let mut image = Vec::new();
    let report = {
        let _s = crate::code_rule_dsl::logic::profile::span(|| format!("phase {NAME}: run"));
        super::run_read_handing(&handed, Some(texts), root, Path::new(""), modes, binding, chunk_nodes, typing, &options, Some(&mut image), super::FactPhase::of(entry.as_ref()))?
    };
    let rows = { let _s = crate::code_rule_dsl::logic::profile::span(|| format!("phase {NAME}: its exports read")); read_exports(NAME, &*program, &declared, &declared.exports, &image)? };
    // Its frame, for a later process: where the run consulted what it read (a run that read nothing it can name is
    // not comparable, `changes_of`) and a store keeps it.
    let frame = (store.is_some() && !report.consulted.is_empty())
        .then(|| super::Summary::of(&[], &[], &[], Some(&handed), root, &options).ok().and_then(|s| s.encode()))
        .flatten()
        .map(|summary| (identity, Some(super::frame::Frame { reads: report.consulted.clone(), plans: report.plans.clone(), summary, image: image.into(), then: None })));
    let (one, exports) = one_of_rows(root, label, files, &declared, rows);
    if let Some(k) = key {
        Batch::put(k, (one.clone(), exports.clone()));
    }
    Ok((one, PhaseRun { name: NAME.to_owned(), report, exports, frame, rounds: Vec::new(), keys: Vec::new() }))
}

/// Phase 1's answer from its exports' rows: the files that became documents, in the order given, and the library
/// documents, each once; with each export's row count.
fn one_of_rows(root: &Path, label: &str, files: &[(String, String, String, String)], declared: &Declared, rows: BTreeMap<String, Vec<Vec<Value>>>) -> (PhaseOne, Vec<(String, usize)>) {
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
    let source_libraries = rows.get("source_library").into_iter().flatten().filter_map(|r| r.first().and_then(text)).collect();
    let exports: Vec<(String, usize)> = declared.exports.iter().map(|e| (e.clone(), rows.get(e).map_or(0, |v| v.len()))).collect();
    (PhaseOne { root: root.to_path_buf(), label: label.to_owned(), documents, libraries, source_libraries, rows }, exports)
}

/// Whether phase program `program`'s fixed point, or an earlier phase's it reads, loads documents (a `load` rule,
/// decision 0065 §2a; `seen`: the phases looked at, so a cycle, refused when the phases run, ends here).
fn loads_documents(program: &Version, dir: Option<&Path>, seen: &mut BTreeSet<String>) -> Result<bool> {
    let shape = super::shape::Shape::of(program);
    if shape.made.contains("load") {
        return Ok(true);
    }
    for (name, _) in wanted_in(program, &shape, dir)? {
        if !seen.insert(name.clone()) {
            continue;
        }
        let src = source(&name, dir)?.expect("a phase program");
        if loads_documents(&*lowered(&src)?, dir, seen)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// A phase's exports, as its run wrote them in `out` (which goes): each row's values as the export's columns are
/// declared, read from the outputs' image (`output::Outputs`), nothing parsed.
/// The rows of `exports`, the outputs of phase `name`'s run.
fn read_exports(name: &str, program: &(impl ProgramFields + ?Sized), declared: &Declared, exports: &[String], bytes: &[u8]) -> Result<BTreeMap<String, Vec<Vec<Value>>>> {
    use crate::code_rule_dsl::logic::plan::output;
    let outputs = output::Outputs::of(bytes).map_err(|e| Error::Plan(format!("phase {name}: {e}")))?;
    let mut rows: BTreeMap<String, Vec<Vec<Value>>> = BTreeMap::new();
    for export in exports {
        // Its relation's rows (`asks_at as asked_at`), under the export's name.
        let relation = declared.relation(export);
        let rel = outputs.get(relation).ok_or_else(|| Error::Plan(format!("phase {name}: {export}: {relation} is not in its outputs ({:?})", outputs.names())))?;
        let declared_types = program.columns_of(relation).ok_or_else(|| Error::Plan(format!("phase {name}: {export}: {relation} is not declared")))?;
        let types: Vec<&str> = declared_types.iter().map(|(_, t)| t.as_str()).collect();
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
                    // A node path, as its text: the reader's binding makes its word again (`corpus::atoms_source`).
                    (v @ output::Value::Path { .. }, _) => Ok(Value::Str(v.to_string().into())),
                    (v, "symbol" | "sym") => Err(Error::Plan(format!("phase {name}: {export}: a symbol column holds {v:?}"))),
                    (v, _) => v.int().map(Value::Int).ok_or_else(|| Error::Plan(format!("phase {name}: {export}: not a number: {v:?}"))),
                })
                .collect::<Result<Vec<_>>>()?;
            read.push(values);
        }
        rows.insert(export.clone(), read);
    }

    Ok(rows)
}

/// The rows of the exports `reads` names, as the reader's relations' values.
fn hand_on(reads: &[(String, String)], rows: &BTreeMap<String, Vec<Vec<Value>>>, facts: &mut Facts) {
    for (rel, export) in reads {
        facts.entry(rel.clone()).or_default().extend(rows.get(export).into_iter().flatten().cloned());
    }
}

// Its tests run in the engine's test binary (its facade of this module mounts `tests.rs`): they read what the
// engine registers as it loads (the languages, their `.rerail` libraries).
