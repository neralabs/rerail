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
struct HandedDown(std::sync::Arc<Vec<(String, std::sync::Arc<Facts>, std::sync::Arc<super::memo::BlockFacts>)>>);

/// Thread-bound capture slot for a phase run's block-resident atom-space exports (`BlockExport`), avoiding the
/// `InRel -> output::Rows -> output::Image -> Vec<Vec<Value>> -> atoms_source` roundtrip across phases.
#[derive(Clone, Default)]
struct BlockCapture(Option<std::sync::Arc<BlockCaptureInner>>);

struct BlockCaptureInner {
    /// Internal relation name -> list of exported alias names (handles `.export asks_at as asked_at`, etc.).
    wanted: BTreeMap<String, Vec<String>>,
    /// Captured exports keyed by their exported alias name.
    captured: parking_lot::Mutex<super::memo::BlockFacts>,
    /// Previous frame's `LayerRef`s (keyed by exported alias name), populated when `reuse::reused` sees a miss so
    /// unchanged exports can reuse their existing `.blk` files on disk with zero writes.
    prior_layers: parking_lot::Mutex<BTreeMap<String, super::frame::LayerRef>>,
}

struct CapturingBlocks {
    _bound: crate::code_rule_dsl::logic::profile::Bound,
}

impl CapturingBlocks {
    fn enter(wanted: BTreeMap<String, Vec<String>>) -> (Self, std::sync::Arc<BlockCaptureInner>) {
        let inner = std::sync::Arc::new(BlockCaptureInner {
            wanted,
            captured: Default::default(),
            prior_layers: Default::default(),
        });
        let bound = crate::code_rule_dsl::logic::profile::bind(BlockCapture(Some(std::sync::Arc::clone(&inner))));
        (Self { _bound: bound }, inner)
    }
}

/// Whether the enclosing phase run is capturing block exports.
pub(super) fn block_capture_active() -> bool {
    crate::code_rule_dsl::logic::profile::bound::<BlockCapture>().0.is_some()
}

/// Internal relation names -> exported alias names the enclosing phase run wants captured directly in block form.
pub fn block_capture_wanted() -> Option<BTreeMap<String, Vec<String>>> {
    crate::code_rule_dsl::logic::profile::bound::<BlockCapture>().0.map(|c| c.wanted.clone())
}

/// Record one captured block export by its internal relation name, storing it under every alias mapped from it.
pub fn block_capture_put(internal_rel: &str, export: super::memo::BlockExport) {
    if let Some(c) = crate::code_rule_dsl::logic::profile::bound::<BlockCapture>().0
        && let Some(aliases) = c.wanted.get(internal_rel)
    {
        let mut guard = c.captured.lock();
        for alias in aliases {
            guard.insert(alias.clone(), export.clone());
        }
    }
}

/// Record one captured block export directly by its exported alias name (used when `reuse::reused` mmaps a `LayerBlock`).
pub(super) fn block_capture_put_export(alias: String, export: super::memo::BlockExport) {
    if let Some(c) = crate::code_rule_dsl::logic::profile::bound::<BlockCapture>().0 {
        c.captured.lock().insert(alias, export);
    }
}

/// Snapshot the captured block exports for the enclosing phase run (used by `reuse::record`).
pub(super) fn block_capture_snapshot() -> super::memo::BlockFacts {
    crate::code_rule_dsl::logic::profile::bound::<BlockCapture>().0.map(|c| c.captured.lock().clone()).unwrap_or_default()
}

/// Remember the prior frame's `LayerRef`s so `reuse::record` skips rewriting unchanged `.blk` files.
pub(super) fn block_capture_set_prior_layers(layers: Vec<super::frame::LayerRef>) {
    if let Some(c) = crate::code_rule_dsl::logic::profile::bound::<BlockCapture>().0 {
        let mut guard = c.prior_layers.lock();
        for l in layers {
            guard.insert(l.export.clone(), l);
        }
    }
}

/// Snapshot the prior frame's `LayerRef`s.
pub(super) fn block_capture_prior_layers() -> BTreeMap<String, super::frame::LayerRef> {
    crate::code_rule_dsl::logic::profile::bound::<BlockCapture>().0.map(|c| c.prior_layers.lock().clone()).unwrap_or_default()
}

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
    /// Shared `path -> content_digest` index built once across all downstream phases (`py_names` rounds, `main`).
    digests: std::sync::Arc<std::sync::OnceLock<rustc_hash::FxHashMap<String, String>>>,
    /// Additional path digests observed by downstream phases (e.g. files not emitted as Phase 1 documents).
    extra_digests: std::sync::Arc<parking_lot::Mutex<rustc_hash::FxHashMap<String, String>>>,
    /// Unscoped directory walk from Phase 1 (`corpus_files(root)`), reused across downstream phases (`py_names` R1/R2)
    /// so they do not re-walk and re-sort the full repository tree.
    corpus_files: Option<std::sync::Arc<super::base::CorpusFiles>>,
    /// Package-marker (`__init__.py`) existence cache populated during Phase 1 and shared across downstream phases.
    package_markers: std::sync::Arc<parking_lot::Mutex<HashMap<String, bool>>>,
}

impl PhaseOne {
    /// Attaches Phase 1's unscoped directory walk and `__init__.py` marker cache for downstream phases to reuse.
    pub fn with_listing(mut self, files: super::base::CorpusFiles, markers: &HashMap<String, bool>) -> Self {
        self.corpus_files = Some(std::sync::Arc::new(files));
        self.package_markers.lock().extend(markers.iter().map(|(k, &v)| (k.clone(), v)));
        self
    }

    /// Reuses Phase 1's unscoped directory listing if present.
    pub fn corpus_files(&self) -> Option<super::base::CorpusFiles> {
        self.corpus_files.as_deref().cloned()
    }

    /// Copies cached `__init__.py` marker lookups into `dst` so downstream phases skip redundant `stat()` calls.
    pub fn seed_package_markers(&self, dst: &mut HashMap<String, bool>) {
        let g = self.package_markers.lock();
        dst.reserve(g.len());
        for (k, &v) in g.iter() {
            dst.entry(k.clone()).or_insert(v);
        }
    }

    /// Records any newly observed `__init__.py` marker lookups back into the shared run cache.
    pub fn record_package_markers(&self, src: &HashMap<String, bool>) {
        let mut g = self.package_markers.lock();
        if src.len() > g.len() {
            for (k, &v) in src {
                g.entry(k.clone()).or_insert(v);
            }
        }
    }

    /// Lazily-built `path -> content_digest` map over `documents` and `libraries`, shared across phases.
    pub fn digest_map(&self) -> &rustc_hash::FxHashMap<String, String> {
        self.digests.get_or_init(|| {
            let mut m = rustc_hash::FxHashMap::with_capacity_and_hasher(
                self.documents.len() + self.libraries.len(),
                Default::default(),
            );
            for (p, _, c) in &self.documents {
                m.insert(p.clone(), c.clone());
            }
            for (p, _, _, c) in &self.libraries {
                m.insert(p.clone(), c.clone());
            }
            m
        })
    }

    /// Look up digests for paths not in `digest_map()` that an earlier phase already observed in this run.
    pub fn extra_digest(&self, path: &str) -> Option<String> {
        self.extra_digests.lock().get(path).cloned()
    }

    /// Record digests observed for paths not in `digest_map()` so later rounds/phases reuse them without re-observing.
    pub fn record_extra_digests(&self, pairs: impl IntoIterator<Item = (String, String)>) {
        let mut g = self.extra_digests.lock();
        g.extend(pairs);
    }
}

/// Phase 1's result, for the run that ran it and every phase and job inside that run (the run's context).
#[derive(Clone, Default)]
struct HeldPhaseOne(Option<std::sync::Arc<parking_lot::Mutex<Option<std::sync::Arc<PhaseOne>>>>>);

/// Holds phase 1's result for the run until dropped (or cleared early via [`PhaseOneHeld::clear`]).
pub struct PhaseOneHeld {
    slot: std::sync::Arc<parking_lot::Mutex<Option<std::sync::Arc<PhaseOne>>>>,
    _one: crate::code_rule_dsl::logic::profile::Bound,
}
impl PhaseOneHeld {
    pub fn enter(one: PhaseOne) -> PhaseOneHeld {
        let slot = std::sync::Arc::new(parking_lot::Mutex::new(Some(std::sync::Arc::new(one))));
        PhaseOneHeld {
            slot: std::sync::Arc::clone(&slot),
            _one: crate::code_rule_dsl::logic::profile::bind(HeldPhaseOne(Some(slot))),
        }
    }
    /// Releases the cached `PhaseOne` payload early while keeping the context `Bound` guard in LIFO order.
    pub fn clear(&self) {
        *self.slot.lock() = None;
    }
}

/// Phase 1's result, while a run that ran it is under way here, if it read `root` in `label`.
pub fn phase_one(root: &Path, label: &str) -> Option<std::sync::Arc<PhaseOne>> {
    let slot = crate::code_rule_dsl::logic::profile::bound::<HeldPhaseOne>().0?;
    slot.lock().as_ref().filter(|o| o.root == root && o.label == label).cloned()
}

/// Phase 1's result for `root` regardless of phase `label`, for reusing content SHA-256 digests across phases.
pub fn phase_one_for_root(root: &Path) -> Option<std::sync::Arc<PhaseOne>> {
    let slot = crate::code_rule_dsl::logic::profile::bound::<HeldPhaseOne>().0?;
    slot.lock().as_ref().filter(|o| o.root == root).cloned()
}

/// Hands phase `name`'s upstream facts to its run until dropped.
struct HandingDown {
    _handed: crate::code_rule_dsl::logic::profile::Bound,
}
impl HandingDown {
    fn enter(name: &str, facts: Facts, blocks: super::memo::BlockFacts) -> HandingDown {
        let mut handed = Vec::clone(&crate::code_rule_dsl::logic::profile::bound::<HandedDown>().0);
        handed.push((name.to_owned(), std::sync::Arc::new(facts), std::sync::Arc::new(blocks)));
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

/// In-memory `CorpusMemoLayer` carried from Round 1 to Round 2 of a cold asked phase so Round 1 avoids writing a
/// throwaway `.blk` snapshot to disk and builds it asynchronously during Round 1's `stats`/`cross` while Round 2
/// reads it directly from RAM. If Round 1 unexpectedly converges with 0 asks, `flush_if_unconsumed` joins and flushes
/// it to disk so subsequent runs still get warm hits.
type RoundsMemoBuilt = (std::sync::Arc<dyn std::any::Any + Send + Sync>, Box<dyn FnOnce() + Send>);
type RoundsMemoSlot = std::thread::JoinHandle<Option<RoundsMemoBuilt>>;

#[derive(Clone, Default)]
pub struct RoundsMemoLayer(Option<std::sync::Arc<parking_lot::Mutex<Option<RoundsMemoSlot>>>>);

/// Bound during Round 1 of an asked phase when the starting asks are empty (cold run).
#[derive(Clone, Default)]
struct ColdFirstRound(bool);

impl RoundsMemoLayer {
    /// Whether the run is currently inside Round 1 of a cold asked phase (starting asks empty).
    pub fn in_cold_first_round() -> bool {
        crate::code_rule_dsl::logic::profile::bound::<ColdFirstRound>().0
            && crate::code_rule_dsl::logic::profile::bound::<RoundsMemoLayer>().0.is_some()
    }

    /// Spawns a background builder for Round 1's in-memory `CorpusMemoLayer` so it overlaps with Round 1's
    /// `stats`/`cross` and Round 2's prepare.
    pub fn spawn<T, F, Fl>(build: F)
    where
        T: Send + Sync + 'static,
        F: FnOnce() -> Option<(T, Fl)> + Send + 'static,
        Fl: FnOnce() + Send + 'static,
    {
        if let Some(slot) = crate::code_rule_dsl::logic::profile::bound::<RoundsMemoLayer>().0 {
            let carry = crate::code_rule_dsl::logic::profile::carry();
            let state_here = crate::code_rule_dsl::logic::run_state::Carry::here();
            let handle = std::thread::Builder::new()
                .name("rerail-memo-r1".into())
                .spawn(move || {
                    crate::code_rule_dsl::logic::profile::engine_thread();
                    let _in = carry.enter("phases::memo_r1");
                    let _state = state_here.enter();
                    let build = build;
                    build().map(|(val, flush)| {
                        let boxed_val: std::sync::Arc<dyn std::any::Any + Send + Sync> = std::sync::Arc::new(val);
                        let boxed_flush: Box<dyn FnOnce() + Send> = Box::new(flush);
                        (boxed_val, boxed_flush)
                    })
                });
            if let Ok(h) = handle {
                *slot.lock() = Some(h);
            }
        }
    }

    /// Takes the previous round's in-memory `CorpusMemoLayer` (joining its background builder if still running).
    pub fn take<T: Clone + Send + Sync + 'static>() -> Option<T> {
        let slot = crate::code_rule_dsl::logic::profile::bound::<RoundsMemoLayer>().0?;
        let handle = slot.lock().take()?;
        let built = handle.join().ok()??;
        built.0.downcast_ref::<T>().cloned()
    }

    /// Joins and flushes any unconsumed in-memory layer to disk (called after the asked-phase loop converges).
    fn flush_if_unconsumed() {
        if let Some(slot) = crate::code_rule_dsl::logic::profile::bound::<RoundsMemoLayer>().0
            && let Some(handle) = slot.lock().take()
            && let Ok(Some((_, flush))) = handle.join()
        {
            flush();
        }
    }
}

/// The programs of a run's phases prepared ahead (decision 0734): each phase that reads another is prepared on a thread
/// of its own as the run's phases start, handed the relations it reads with no rows, since a program's preparation
/// reads its inputs' names, never their rows (the phases' exports are bound as relations once it is prepared). Its
/// run takes the program from here (`Ahead::take`), waiting for one under way, where it prepared it once the phases
/// it reads had ended: `points_to`'s 0.31 s of preparation ran after `struct`'s and `types`' runs.
#[derive(Clone, Default)]
pub struct Ahead(Option<std::sync::Arc<AheadState>>);

#[derive(Default)]
pub struct AheadState {
    slots: parking_lot::Mutex<HashMap<String, AheadSlot>>,
}

enum AheadSlot {
    UnderWay,
    /// Prepared under its key (the corpus run's `Prepared`, a crate above), or why it was not.
    Done(std::result::Result<([u8; 32], std::sync::Arc<dyn std::any::Any + Send + Sync>, &'static str), String>),
    /// Its run took it.
    Taken,
}

/// `Ahead::apart`'s bindings, dropped in the reverse of their order (a struct's fields drop in theirs).
pub struct Apart {
    _slots: crate::code_rule_dsl::logic::profile::Bound,
    _whole: crate::code_rule_dsl::logic::profile::Bound,
}

/// Bound in a preparation ahead: its run ends once its program is prepared (`Ahead::prepared`).
#[derive(Clone, Default)]
struct PreparingAhead(bool);

/// Bound for the lifetime of a preparation-ahead thread (not cleared by `Ahead::apart`): its run and any nested
/// constants run (`constants::derive`) must not lock `session::current()`, because the phase's run may already hold
/// the session lock while waiting in `Ahead::take`.
#[derive(Clone, Default)]
struct InAheadThread(bool);

impl Ahead {
    /// Whether the run under way is a preparation ahead: it ends once its program is prepared, and runs no stage.
    pub fn only() -> bool {
        crate::code_rule_dsl::logic::profile::bound::<PreparingAhead>().0
    }

    /// Whether this thread is running a preparation ahead (including nested runs like `constants::derive`).
    pub fn in_thread() -> bool {
        crate::code_rule_dsl::logic::profile::bound::<InAheadThread>().0
    }

    /// The preparation ahead's program, prepared under `key`, kept for its phase's run, with where the preparation
    /// found it (`from`: kept by this process, read from the store, or prepared).
    pub fn prepared<P: Send + Sync + 'static>(key: [u8; 32], p: std::sync::Arc<P>, from: &'static str) {
        if let (Some(state), Some(name)) = (crate::code_rule_dsl::logic::profile::bound::<Ahead>().0, current()) {
            state.slots.lock().insert(name, AheadSlot::Done(Ok((key, p, from))));
        }
    }

    /// The program prepared ahead for the phase whose run is under way, under `key`: waited for while it is prepared
    /// (the caller runs the pool's jobs meanwhile). None where none was prepared, or under another key.
    pub fn take<P: Send + Sync + 'static>(key: &[u8; 32], holds: impl Fn(&P) -> bool) -> Option<(std::sync::Arc<P>, &'static str)> {
        if Self::only() {
            return None;
        }
        let state = crate::code_rule_dsl::logic::profile::bound::<Ahead>().0?;
        let name = current()?;
        if !state.slots.lock().contains_key(&name) {
            return None;
        }
        // A phase prepared ahead is taken by its run, or the run stops: a program prepared again where one was prepared
        // ahead is the preparation's whole cost on the run's critical path, and hid that the preparation ahead failed.
        let done = rerail_accel::exec::help_until_as("a phase's program prepared ahead", || {
            let mut slots = state.slots.lock();
            let slot = slots.get_mut(&name)?;
            match slot {
                AheadSlot::UnderWay => None,
                AheadSlot::Taken => Some(Err(format!("{name}'s program prepared ahead was taken already"))),
                AheadSlot::Done(_) => match std::mem::replace(slot, AheadSlot::Taken) {
                    AheadSlot::Done(d) => Some(d),
                    _ => unreachable!("the slot was done"),
                },
            }
        });
        let (k, p, from) = done.unwrap_or_else(|e| panic!("phase {name}: its program prepared ahead: {e}"));
        let k_hex: String = k.iter().map(|b| format!("{b:02x}")).collect();
        let key_hex: String = key.iter().map(|b| format!("{b:02x}")).collect();
        assert!(k == *key, "phase {name}: its program was prepared ahead under key {k_hex}, its run's is {key_hex}");
        let p = p.downcast::<P>().unwrap_or_else(|_| panic!("phase {name}: its program prepared ahead is of another type"));
        assert!(holds(&p), "phase {name}: its program prepared ahead holds another store's atoms");
        crate::code_rule_dsl::logic::profile::decision("a phase's program prepared ahead", || format!("{name}: taken by its run ({from})"));
        Some((p, from))
    }

    /// Binds, until dropped, a run nested in a phase's run or in its preparation ahead that is not the phase's own: the
    /// constants' run (`constants::derive`). It runs whole, as its rows read no phase's: nested in a preparation ahead,
    /// it ended once prepared, wrote none, and its fold was kept with no rows (a stage reading `py_names`' exports
    /// read `lscope` empty, and `scope_up` with it, from then on). And it neither takes the phase's program prepared
    /// ahead nor puts its own in the phase's slot: under the stage's name, it took the stage's, under another key, and
    /// the stage's run prepared its program again.
    pub fn apart() -> Apart {
        let whole = crate::code_rule_dsl::logic::profile::bind(PreparingAhead(false));
        Apart { _slots: crate::code_rule_dsl::logic::profile::bind(Ahead(None)), _whole: whole }
    }

    /// Whether `name`'s run took its program prepared ahead.
    fn taken(name: &str) -> bool {
        crate::code_rule_dsl::logic::profile::bound::<Ahead>().0.is_some_and(|s| matches!(s.slots.lock().get(name), Some(AheadSlot::Taken)))
    }
}

/// Waits, as it is dropped, until no preparation ahead is under way: each holds the run's context, and ends inside it.
struct AheadJoin(std::sync::Arc<AheadState>);
impl Drop for AheadJoin {
    fn drop(&mut self) {
        rerail_accel::exec::help_until_as("the phases' preparations ahead: their end", || (!self.0.slots.lock().values().any(|s| matches!(s, AheadSlot::UnderWay))).then_some(()));
    }
}

/// Whether the run's phases are prepared ahead (`RERAIL_PREPARE_AHEAD=off`: each as its run starts).
fn prepare_ahead() -> bool {
    crate::code_rule_dsl::logic::profile::var("RERAIL_PREPARE_AHEAD").map_or(true, |v| v != "off")
}

/// Phase `node`'s program prepared ahead of its run (`Ahead`), handed the relations it reads, `down`, with no rows: its
/// run as `run_planned`'s first round starts it, ended once its program is prepared.
#[allow(clippy::too_many_arguments)]
fn prepare_planned(node: &Planned, down: Facts, root: &Path, modes: &str, binding: Binding, chunk_nodes: usize, typing: &Typing, options: &serde_json::Value) -> Result<()> {
    let name = node.name.clone();
    let _running = Running::enter(&name)?;
    let (handed, declared, keys) = (&node.handed, &node.declared, &node.keys);
    let mut down = down;
    let mut own_keys = Vec::new();
    for r in &declared.rounds {
        let own = format!("{name}{SEP}{r}");
        down.insert(own.clone(), Vec::new());
        if let Some((_, k)) = keys.iter().find(|(e, _)| e == r) {
            own_keys.push((own, k.clone()));
        }
    }
    let _keys = (!own_keys.is_empty()).then(|| crate::code_rule_dsl::logic::plan::phased::bind_keys(own_keys));
    let _down = HandingDown::enter(&name, down, Default::default());
    let _in_ahead = crate::code_rule_dsl::logic::profile::bind(InAheadThread(true));
    let _only = crate::code_rule_dsl::logic::profile::bind(PreparingAhead(true));
    let _s = crate::code_rule_dsl::logic::profile::span(|| format!("phase {name}: prepared ahead"));
    let mut image = Vec::new();
    super::run_read_handing(handed, None, root, Path::new(""), modes, binding, chunk_nodes, typing, options, Some(&mut image), super::FactPhase::of(node.entry.as_ref()))?;
    Ok(())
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
    use crate::code_rule_dsl::logic::front::ast::Setting;
    use crate::code_rule_dsl::logic::plan::phased::{Keyed, key_of};
    let mut out: Vec<(String, Keyed)> = declared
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
        .collect::<Result<_>>()?;
    // Also accept 0710 `.decl ... setting / keyed / by_path [C]` qualifiers on exported relations.
    let quals = program.qualifiers();
    for rel in &declared.exports {
        if out.iter().any(|(r, _)| r == rel) {
            continue;
        }
        if let Some(qs) = quals.get(declared.relation(rel))
            && let Some(setting) = Setting::of(qs.iter().map(String::as_str))
        {
            let k = match setting {
                Setting::Whole => Keyed::Whole,
                Setting::Keyed => Keyed::ByKey(None),
                Setting::ByPath(c) => Keyed::ByPath(c),
            };
            out.push((rel.clone(), k));
        }
    }
    Ok(out)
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

/// The rule library's phase programs' directory (decision 0710): a language's or framework's phases (`py_names`,
/// `dj_names`, `tsx_names`, `points_to`, `node_resolve`) are the library's, beside the libraries that read them.
pub(super) fn library_dir() -> PathBuf {
    crate::code_rule_dsl::logic::plan::phased::library_phase_dir()
}

/// The directories a phase program is found in, in order: the library's, then the engine's own.
pub fn dirs() -> [PathBuf; 2] {
    crate::code_rule_dsl::logic::plan::phased::phase_dirs()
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
        if staged(phase).is_some() || locate(phase, dir).is_some() {
            out.entry(phase.to_owned()).or_default().push((rel.to_owned(), export.to_owned()));
        }
    }
    // A stage's typing relations (`typing::HELD`, exported by `stage`): the typing outputs read them by name after the
    // run, as no rule does, so each stage the program reads hands them on too. Only for a program whose typing outputs
    // are written (it declares `declared_ret`), and at their widths: a library's own `returns` (`python/typing.rerail`,
    // two columns) is not the typing's, and handed on as one it was a read no rule of the program makes.
    if prog.declares("declared_ret") {
        for (phase, reads) in out.iter_mut() {
            let Some(stage) = staged(phase) else { continue };
            let outputs = stage.output_names();
            for (rel, width) in rerail_corpus_memo::code_rule_dsl::logic::plan::corpus::typing::HELD {
                if outputs.iter().any(|o| o == rel) && stage.columns_of(rel).is_some_and(|c| c.len() == width) && !reads.iter().any(|(_, e)| e == rel) {
                    reads.push((format!("{phase}{SEP}{rel}"), (*rel).to_owned()));
                }
            }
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

/// A phase's run as its batch keeps it (`run_planned`, decision 0728): its exports and rows, and the plans and
/// consulted items its report recorded.
#[derive(Clone)]
struct SharedPhaseRun {
    exports: BTreeSet<String>,
    rows: std::sync::Arc<BTreeMap<String, Vec<Vec<Value>>>>,
    plans: Vec<[u8; 32]>,
    consulted: Vec<(String, String, String)>,
}

/// The exports a session's phases' readers read (`PhaseExportsCache`), across option groups of a check (decision 0728).
#[derive(Default)]
struct PhaseExportsInner {
    checks: u64,
    checking: usize,
    by_phase: std::collections::HashMap<[u8; 32], BTreeMap<String, u64>>,
}

impl PhaseExportsInner {
    fn begin(&mut self) {
        if self.checking == 0 {
            self.checks += 1;
            rerail_logic_core::code_rule_dsl::logic::programs_kept::check_begins();
        }
    }
}

/// Per-session tracker of phase exports across batches of one check (`session::Handle::bind`).
#[derive(Clone, Default)]
pub struct PhaseExportsCache(Option<std::sync::Arc<parking_lot::Mutex<PhaseExportsInner>>>);

impl PhaseExportsCache {
    pub fn new() -> Self {
        Self(Some(std::sync::Arc::new(parking_lot::Mutex::new(PhaseExportsInner::default()))))
    }

    pub fn bind(&self) -> crate::code_rule_dsl::logic::profile::Bound {
        crate::code_rule_dsl::logic::profile::bind(self.clone())
    }
}

/// A check of this thread's session, until dropped (`check`): its batches count as one.
pub struct Check(Option<std::sync::Arc<parking_lot::Mutex<PhaseExportsInner>>>);

impl Drop for Check {
    fn drop(&mut self) {
        if let Some(inner) = self.0.take() {
            inner.lock().checking -= 1;
        }
    }
}

/// Begins a check of this thread's session (`rr_host::run`, decision 0729 §4).
pub fn check() -> Check {
    let inner = crate::code_rule_dsl::logic::profile::bound::<PhaseExportsCache>().0;
    if let Some(inner) = &inner {
        let mut g = inner.lock();
        g.begin();
        g.checking += 1;
    }
    Check(inner)
}

/// Records that a batch begins in this thread's session (`Batch::enter`).
pub fn batch_begins() {
    if let Some(inner) = crate::code_rule_dsl::logic::profile::bound::<PhaseExportsCache>().0 {
        inner.lock().begin();
    }
}

pub fn session_phase_exports(phase: [u8; 32], wanted: &BTreeSet<String>) -> BTreeSet<String> {
    let Some(inner) = crate::code_rule_dsl::logic::profile::bound::<PhaseExportsCache>().0 else {
        return wanted.clone();
    };
    let mut g = inner.lock();
    let check = g.checks;
    let exports = g.by_phase.entry(phase).or_default();
    exports.extend(wanted.iter().map(|e| (e.clone(), check)));
    exports.retain(|_, read| *read + 1 >= check);
    exports.keys().cloned().collect()
}

/// A batch's own: its phase runs by their inputs, its shared later phases, and its runs' memo plans by root (`batch_plans`).
#[derive(Default)]
pub(in crate::code_rule_dsl) struct BatchState {
    runs: std::sync::Mutex<BatchRuns>,
    phases: std::sync::Mutex<std::collections::HashMap<[u8; 32], SharedPhaseRun>>,
    plans: std::sync::Mutex<std::collections::HashMap<String, Vector<[u8; 32]>>>,
}

/// The batch under way (`Batch`), in the run's context: its caller's, and its runs' jobs'.
#[derive(Clone, Default)]
struct BatchUnderWay(Option<std::sync::Arc<BatchState>>);

impl Batch {
    pub fn enter() -> Batch {
        let batch = crate::code_rule_dsl::logic::profile::bind(BatchUnderWay(Some(Default::default())));
        batch_begins();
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

    fn get_phase(key: &[u8; 32], wanted: &BTreeSet<String>) -> Option<SharedPhaseRun> {
        Self::state()?.phases.lock().expect("the batch's phases").get(key).filter(|s| wanted.is_subset(&s.exports)).cloned()
    }

    fn phase_exports(phase: [u8; 32], key: &[u8; 32], wanted: &BTreeSet<String>) -> BTreeSet<String> {
        let mut exports = session_phase_exports(phase, wanted);
        if let Some(had) = Self::state().and_then(|s| s.phases.lock().expect("the batch's phases").get(key).cloned()) {
            exports.extend(had.exports.iter().cloned());
        }
        exports
    }

    fn put_phase(key: [u8; 32], run: SharedPhaseRun) {
        if let Some(state) = Self::state() {
            state.phases.lock().expect("the batch's phases").insert(key, run);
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
    /// The derived relations below the staged ones that the program left derives and reads too: the stage's run holds
    /// them in its entries, and the program's chunks read them there (`calls::Shared`, decision 0734).
    pub shared: BTreeSet<String>,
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
pub fn stage(v: &std::sync::Arc<Version>, options: &serde_json::Value, again: bool, layers: Option<&mut Option<Layers>>) -> Result<Option<(std::sync::Arc<Version>, Staged)>> {
    use crate::code_rule_dsl::logic::program_image::fields::FieldsMut;
    use crate::code_rule_dsl::logic::program_image::{AtomRef, Builder, Rewrite};
    use crate::code_rule_dsl::logic::plan::phased::STAGE;
    let unstaged_phase = declared(&**v).is_some_and(|d| d.name.starts_with(STAGE) || !d.rounds.is_empty());
    if options.get(super::constants::OWN).is_some() || unstaged_phase || std::env::var("RERAIL_STAGE").is_ok_and(|s| s == "off") {
        return Ok(None);
    }
    // An earlier phase's export the program reads (decision 0709 §3): probed as a stage's is.
    let phase_read = !again && {
        let derived: std::collections::HashSet<_> = v.rules().map(|q| q.head().rel()).collect();
        v.rules().any(|r| r.reads().any(|a| crate::code_rule_dsl::logic::plan::phased::is_probed(v.rel_name(a.rel())) && !derived.contains(&a.rel())))
    };
    let requests: BTreeSet<String> = {
        let d = crate::code_rule_dsl::logic::program_image::manager::analysis::<crate::code_rule_dsl::logic::plan::fields::FieldsData>(v).map_err(Error::Plan)?;
        let f = crate::code_rule_dsl::logic::plan::fields::Fields::over(v, &d);
        super::world::answers(&f).into_iter().flat_map(|(q, made)| std::iter::once(q).chain(made)).collect()
    };
    // A read that leaves every location column open asks whether any document has such a row: a relation of the
    // columns it fixes, which a stage may take (§1).
    let began = std::time::Instant::now();
    let (rels_in, rules_in) = (v.decls().len(), v.size());
    // The first layer's existence reads are every layer's: a later layer's program reads the earlier stages' exports,
    // placeless inputs, and adds none (`RERAIL_CUT_CHECK` runs them, and fails on one).
    let one_pass = again && layers.as_deref().is_some_and(Option::is_some);
    let projected = match one_pass {
        true => {
            if cut_check() && let Some(p) = existence_reads(v)? {
                return Err(Error::Plan(format!("the one-pass cut: a later layer adds existence reads ({} relations to {})", v.decls().len(), p.decls().len())));
            }
            None
        }
        false => existence_reads(v)?,
    };
    let projecting = began.elapsed();
    let v = projected.as_ref().unwrap_or(v);
    // The program's rules by their heads, once: asked per relation (and per read, by `probed`), every rule was scanned
    // for each (the merge d3ef9c85b8 dropped the index; 4.1 s of the 50-file data layer's main thread in `stage`).
    // The version's read graph, held by it: the last layer built it for the program it left, this layer's.
    let graph = crate::code_rule_dsl::logic::program_image::manager::analysis::<crate::code_rule_dsl::logic::program_image::cones::Graph>(v).map_err(Error::Plan)?;
    // Each relation's rules and their reads, asked of the graph, which indexes them by relation: a map of every
    // relation's, made a layer, was 8 ms of each of the data layer's 80 ms later layers.
    let v_rules_of = |rel: &str| v.rel(rel).map_or(&[][..], |r| graph.rules_of(r)).iter().filter_map(|&id| v.rule(id)).collect::<Vec<_>>();
    let v_derives = |rel: &str| v.rel(rel).is_some_and(|r| !graph.rules_of(r).is_empty());
    let rule_reads_of = |rel: &str| v.rel(rel).map_or(&[][..], |r| graph.rule_reads_of(r)).iter().map(|&x| v.rel_name(x)).collect::<Vec<_>>();
    // What the run folds before the program (decision 0094 §6): facts by the time any stage runs.
    let constants = super::constants::foldable_in(v, &graph)?;
    // A callable (decision 0725), its router and the router's asks are read by name by the callable split, after
    // staging: they stay the program's, as a request's cone does. Until the split writes the asks, a router reads an
    // input nothing makes, so it looked a relation of names (`pt_tm_file`), and was staged: the split then found it
    // with no rules, and wrote a request through a router copy it never declared. A callable's readers stay too, with
    // what they read: the split makes each request of its reader's body, and of a body read through stages it made
    // none (0 calls, the callable's rows empty).
    let requests: BTreeSet<String> = {
        use rerail_corpus_prep::code_rule_dsl::logic::plan::corpus::preparation::callable;
        let mut requests = requests;
        let callables: BTreeSet<String> = callable::declared(v).map_err(Error::Plan)?.into_iter().map(|c| c.rel).collect();
        for r in v.rules().filter(|r| r.reads().any(|a| callables.contains(v.rel_name(a.rel())))) {
            requests.insert(v.rel_name(r.head().rel()).to_owned());
        }
        requests.extend(callables);
        for h in callable::routers(v) {
            requests.insert(format!("{h}{}", callable::ASK));
            requests.insert(h);
        }
        requests
    };
    let before_staging = began.elapsed();
    let mut staging = match layers.as_deref().and_then(Option::as_ref).filter(|_| one_pass) {
        Some(l) => crate::code_rule_dsl::typing::file_local::FileLocal::staging_after(&l.first, &l.shared, &l.earlier, &l.alone, &l.carry, &l.gone, &requests, &constants),
        None => crate::code_rule_dsl::typing::file_local::FileLocal::staging(v, &requests, &constants),
    }
    .map_err(Error::Plan)?;
    let staged_at = began.elapsed();
    // Only a staged relation the outputs read, through rules, is staged: a library's (`subclass`, `exports`, `runs`)
    // that no output reads is derived by no one, as preparation drops any relation no output reads. Staged, it was the
    // stage's export, and its cone ran: `subclass` reads `sym_of`, which reads `py_names`' exports, and every file ran
    // `py_names`' rounds for rows nothing read (idc_0729 on `all`: 116 s of joins of its 321).
    // The relations the outputs read, through rules: once, for this and for the probes (`demanded`), by the graph's
    // reads.
    let demanded: BTreeSet<&str> = {
        let d = crate::code_rule_dsl::logic::program_image::manager::analysis::<crate::code_rule_dsl::logic::plan::fields::FieldsData>(v).map_err(Error::Plan)?;
        let f = crate::code_rule_dsl::logic::plan::fields::Fields::over(v, &d);
        let mut read: std::collections::HashSet<crate::code_rule_dsl::logic::program_image::RelId> = f.outputs().filter_map(|o| v.rel(o)).collect();
        let mut todo: Vec<_> = read.iter().copied().collect();
        while let Some(rel) = todo.pop() {
            for &x in graph.rule_reads_of(rel) {
                if read.insert(x) {
                    todo.push(x);
                }
            }
        }
        read.into_iter().map(|r| v.rel_name(r)).collect()
    };
    staging.staged.retain(|rel| demanded.contains(rel.as_str()));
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
    // Each relation's reads by its rules, the graph's (`rule_reads_of`): walked relation by relation, the rules were
    // scanned for each.
    let derived = |x: &str| v_derives(x);
    let made = |x: &str| derived(x) || fields.native(x).is_some();
    let mut todo: Vec<String> = below.iter().cloned().collect();
    loop {
        while let Some(rel) = todo.pop() {
            let mut reads: Vec<&str> = rule_reads_of(&rel);
            reads.extend(native_reads(&rel));
            for x in reads {
                if made(x) && below.insert(x.to_owned()) {
                    todo.push(x.to_owned());
                }
            }
        }
        let read_below: BTreeSet<&str> = below.iter().flat_map(|h| rule_reads_of(h)).collect();
        todo = answering
            .iter()
            .filter(|(q, (made, _))| !below.contains(q.as_str()) && made.iter().any(|m| read_below.contains(m.as_str())))
            .map(|(q, _)| q.clone())
            .chain(
                crate::code_rule_dsl::logic::rr::WORLD
                    .iter()
                    .filter(|&(answer, req)| read_below.contains(*answer) && derived(req) && !below.contains(*req))
                    .map(|&(_, req)| req.to_owned()),
            )
            .collect();
        if todo.is_empty() {
            break;
        }
        below.extend(todo.iter().cloned());
    }
    // A guest's answer (`parsed`, `sub_tape`: decision 0055) is asked through a demand no staged rule reads
    // (`rr_embed_req`, which the lowering derives beside the read): a stage reading one holds the demands' rules too, and
    // asks for its guests itself, as the program would (decision 0727: a relation declared `staged` over a quoted
    // annotation's code).
    let guests_read = below.iter().flat_map(|h| rule_reads_of(h)).any(|x| matches!(x, "parsed" | "sub_tape"));
    if guests_read {
        let mut todo: Vec<String> = crate::code_rule_dsl::logic::rr::lower::DEMANDS.iter().filter(|d| derived(d)).map(|d| (*d).to_owned()).collect();
        below.extend(todo.iter().cloned());
        while let Some(rel) = todo.pop() {
            for x in rule_reads_of(&rel) {
                if derived(x) && below.insert(x.to_owned()) {
                    todo.push(x.to_owned());
                }
            }
        }
    }
    // The cross-file relations below the staged ones that the program's own rules read are handed on too (decision
    // 0747): exported beside the staged ones, and read by the program as the stage's, so neither the program nor a later
    // stage cut from it derives them again. A stage holds the cone of its staged relations, and the program read the
    // same relations below it: points-to's solver (`pt_bv`, `pt_pv`, …, 72 relations in one component) sat under every
    // one of the typing program's five stages and was derived six times, in each stage's cross part and the program's
    // (`a_moved_definition_costs_about_itself`: 11,748 of the move's 28,548 joins' work). Decision 0734 hands on only
    // per-file relations, through each file's entry; these have no file, and are handed as exports.
    // Not handed: a per-file relation (0734's route), one with a located column or a column of nodes, places or
    // documents (an export is read by name, and a location read across files is refused: decision 0727), a request
    // (0065 §2a: the program's asks derive it), and an output (written by the program: handed on, `base_edges` was
    // written empty).
    // Only relations reachable from the program's outputs (plus typing's held outputs when present, matching
    // `wanted_in`): dead library rules left in the program must not force cross-exports that `wanted_in` never asks the
    // stage for, nor keep world requests alive in `left` (decision 0710/0747).
    let live_left: Option<BTreeSet<crate::code_rule_dsl::logic::program_image::RelId>> = {
        let mut roots: Vec<_> = fields.outputs().filter_map(|o| v.rel(o)).collect();
        if !roots.is_empty() && v.declares("declared_ret") {
            roots.extend(
                rerail_corpus_memo::code_rule_dsl::logic::plan::corpus::typing::HELD
                    .iter()
                    .filter_map(|(rel, width)| v.columns_of(rel).filter(|c| c.len() == *width).and_then(|_| v.rel(rel))),
            );
        }
        (!roots.is_empty()).then(|| {
            let mut seen = BTreeSet::new();
            let mut todo = roots;
            while let Some(r) = todo.pop() {
                if seen.insert(r) {
                    todo.extend(graph.rule_reads_of(r).iter().copied());
                }
            }
            seen
        })
    };
    let cross_exports: BTreeSet<String> = if staging.staged.is_empty() {
        BTreeSet::new()
    } else {
        let outs: BTreeSet<&str> = fields.outputs().filter_map(|o| v.rel(o).map(|r| v.rel_name(r))).collect();
        let read_by_program: BTreeSet<&str> = graph
            .with_rules()
            .filter(|&h| !below.contains(v.rel_name(h)) && live_left.as_ref().is_none_or(|live| live.contains(&h)))
            .flat_map(|h| graph.rule_reads_of(h).iter().map(|&x| v.rel_name(x)))
            .collect();
        let plain = |x: &str| v.columns_of(x).is_some_and(|c| c.iter().all(|(_, t)| !matches!(t.as_str(), "node" | "match" | "place" | "line" | "token" | "doc")));
        below
            .iter()
            .filter(|x| !staging.staged.contains(*x) && !staging.split.local.contains(*x) && !requests.contains(*x) && !outs.contains(x.as_str()))
            .filter(|x| plain(x) && staging.split.locations.get(x.as_str()).is_none_or(|l| l.is_empty()) && read_by_program.contains(x.as_str()))
            .cloned()
            .collect()
    };
    // What the stage exports, and the program reads as its: the staged relations and those handed on.
    let exported: BTreeSet<String> = staging.staged.union(&cross_exports).cloned().collect();
    let loads = super::world::wanted_by(&**v, &v_derives);
    // Its name: a digest of its rules.
    let name = {
        use sha2::Digest as _;
        let mut h = sha2::Sha256::new();
        // In the version's order (its rules' ids ascend in `rules`' order), by the graph's index of each relation's.
        let mut ids: Vec<_> = below.iter().filter_map(|r| v.rel(r)).flat_map(|r| graph.rules_of(r).iter().copied()).collect();
        ids.sort_unstable();
        for r in ids.into_iter().filter_map(|id| v.rule(id)) {
            h.update(r.hash().to_le_bytes());
        }
        for e in &exported {
            h.update(e.as_bytes());
            h.update([0]);
        }
        let d: [u8; 32] = h.finalize().into();
        format!("{STAGE}{}", d[..6].iter().map(|b| format!("{b:02x}")).collect::<String>())
    };
    let mut exports: Vec<String> = exported.iter().cloned().collect();
    // The relations the typing outputs read by name after the run (`typing::HELD`: `returns`, `functions`) that the
    // stage derives at their widths: handed on as its exports are, so the run reads them where the stage made them.
    // Left in the stage alone, the program held none, and the summaries and conflicts were of no function.
    let held: Vec<String> = rerail_corpus_memo::code_rule_dsl::logic::plan::corpus::typing::HELD
        .iter()
        .filter(|(rel, width)| v.declares("declared_ret") && below.contains(*rel) && derived(rel) && v.columns_of(rel).is_some_and(|c| c.len() == *width) && !exports.iter().any(|e| e == rel))
        .map(|(rel, _)| (*rel).to_owned())
        .collect();
    if !exports.is_empty() {
        exports.extend(held);
    }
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
        //
        // Only a relation each of whose rules reads one document's rows (`one_document`) drops it: one joining two
        // documents' rows (`pair(d, e, t) :- name_in(d, t), name_in(e, t), d < e`) is cross-file as written, and
        // keeps it. Dropped there, the rule ran per document and wrote no column of `pair`.
        // Each row of a read is one document's: a derived relation's at its placing columns (`FileLocal::placing`,
        // decision 0665), a base relation's at its document column (`front::document_column`: `doc(d, p, _)`) and its
        // nodes. A rule's variables placed in one row are one document; the rule reads one document where its rows'
        // places are joined into one (`name_in(f, d) :- named_in(f, _), docof(f, d)`), and two where they are not
        // (`pair(d, e, t) :- name_in(d, t), name_in(e, t)`). Not by column type: types are normalized (a `doc` column
        // reads as `int`), and every number would be a document.
        // A derived read with `_` at a placing column (`used(q) :- imp_at(_, q), def_at(_, q)`) is a document of its
        // own, as `rr::document_rules` reads it (RR303, RR326): skipped, two such reads were one document, and the
        // stage ran a join of two files' rows per document.
        // So is an existence read (`existence_reads`: `rr_any_imp_at_1(q) :- imp_at(_, q)`), which the stage reads in
        // the place of the read at `_`. Taken for no document, the two read `used(q) :- rr_any_imp_at_1(q),
        // rr_any_def_at_1(q)` were one, `used` ran per document, and the session, evaluating only the edited file, lost
        // the names another file imports (`a_finding_s_places_moved_are_maintained`). Only those: a per-file relation
        // keyed by its path (`bcgp_first_def(p, m, a)`) is its path's document, and the rule's `doc(d, p, _)` ties it.
        let one_document = |rel: &str| {
            v_rules_of(rel).iter().all(|r| {
                let mut class: Vec<Vec<_>> = Vec::new();
                let mut alone = 0usize;
                use crate::code_rule_dsl::logic::program_image::Lit;
                let lits: Vec<_> = r.body().collect();
                // The variables a literal names (an atom's, an aggregate's atom's and its result, a comparison's sides).
                let vars_of = |l: &Lit<'_>| -> Vec<_> {
                    match *l {
                        Lit::Atom(a) => a.args().filter_map(|t| t.var()).collect(),
                        Lit::Agg { atom, .. } => atom.args().filter_map(|t| t.var()).collect(),
                        Lit::Cmp { l, r, .. } => [l, r].into_iter().filter_map(|t| t.var()).collect(),
                        _ => Vec::new(),
                    }
                };
                for (i, lit) in lits.iter().enumerate() {
                    let view = lit.view();
                    let (a, agg) = match view {
                        Lit::Atom(a) if !a.neg() => (a, false),
                        Lit::Agg { atom, .. } => (atom, true),
                        _ => continue,
                    };
                    let name = v.rel_name(a.rel());
                    let terms: Vec<_> = a.args().collect();
                    let args: Vec<_> = terms.iter().map(|t| t.var()).collect();
                    // An aggregate ranges over its relation's rows, not one row: it reads one document only where each
                    // column placing them (a derived relation's placing columns, a base one's document column, a node)
                    // is a variable the rest of the rule binds. Its own variable there (`join … : { cpl_runtime_last(src,
                    // x, s) }`) or `_` (`count : { la_hit(c, _, _, _, _) }`) reads every document's rows, and the rule is
                    // cross-file as written. Taken for one document, the stage dropped `cpl_runtime_hash`'s `cross_file`
                    // and hashed each file's share of the runtime's definitions apart. A relation keyed by its path alone
                    // (`count : { bcgp_member(p, l), … }`, `p` the rule's) places nothing here: the reads below tie it.
                    if agg {
                        let outside: Vec<_> = r.head().args().filter_map(|t| t.var()).chain(lits.iter().enumerate().filter(|(j, _)| *j != i).flat_map(|(_, l)| vars_of(&l.view()))).collect();
                        // One grouped by nothing the rule binds (`p = join q by x sep "|" : { cpl_runtime_last(src, x, s),
                        // … }`, lowered to a helper of strings, no place among its columns) is the whole relation's: every
                        // document's rows, the rule's one value of the run. Run per document, the hash named no document
                        // its rows could be filed under, and its stage kept no file's entry (`Locate`'s blocked). A group
                        // the rule binds (`pc_first`'s `min j : { pc_base(m, cq, j, …), … }`, by its module) is not.
                        if !args.iter().flatten().any(|x| outside.contains(x)) {
                            return false;
                        }
                        let nodes = v.columns_of(name).into_iter().flatten().enumerate().filter(|(_, (_, t))| t == "node").map(|(c, _)| c);
                        let at: BTreeSet<usize> = if derived(name) {
                            staging.split.placing(name).iter().copied().chain(nodes).collect()
                        } else {
                            crate::code_rule_dsl::logic::front::document_column(name).into_iter().chain(nodes).collect()
                        };
                        if at.iter().any(|&c| !args.get(c).copied().flatten().is_some_and(|x| outside.contains(&x))) {
                            return false;
                        }
                    }
                    let mut placed: Vec<_> = if derived(name) {
                        let at = staging.split.placing(name);
                        if at.is_empty() && name.starts_with(ANY) {
                            alone += 1;
                            continue;
                        }
                        if !at.is_empty() && at.iter().all(|&c| matches!(terms.get(c), Some(crate::code_rule_dsl::logic::program_image::TermRef::Wild))) {
                            alone += 1;
                            continue;
                        }
                        at.iter().filter_map(|&c| args.get(c).copied().flatten()).collect()
                    } else {
                        // The run's relation of no document (`dir_entry`, `loaded`): its rows lie in the cross part
                        // alone, so the rule is the stage's cross part, as `rr::document_rules` counts it (RR326).
                        if rerail_rr::code_rule_dsl::logic::rr::document_rules::the_runs(name) {
                            return false;
                        }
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
                class.len() + alone <= 1
            })
        };
        let mut dropped: Vec<String> = Vec::new();
        let words: Vec<(String, String)> = v.qualifier_map().map_err(Error::Plan)?.into_iter()
            .filter(|(rel, _)| below.contains(rel) || !derived(rel))
            .flat_map(|(rel, ws)| ws.into_iter().map(move |w| (rel.clone(), w)))
            .filter(|(rel, w)| {
                let drop = w == crate::code_rule_dsl::typing::file_local::CROSS_FILE && staging.staged.contains(rel) && one_document(rel);
                if drop { dropped.push(rel.clone()); }
                !drop
            })
            .collect();
        crate::code_rule_dsl::logic::profile::decision("`cross_file staged` run per document (one document a rule)", || format!("{name}: {}", dropped.join(", ")));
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
    let reads_staged = |r: crate::code_rule_dsl::logic::program_image::RuleRef<'_>| r.reads().any(|a| exported.contains(v.rel_name(a.rel())));
    // A read the probes key: of a staged relation, or of an earlier phase's export the program does not derive.
    let probed = |rel: &str| exported.contains(rel) || (!again && crate::code_rule_dsl::logic::plan::phased::is_probed(rel) && !v_derives(rel));
    let (mut probes, mut whole): (Vec<(String, String, Vec<usize>)>, BTreeSet<String>) = Default::default();
    // The stage's relations alone: the internals of the cone of its exports (decision 0765's `cone_of`, over the read
    // graph above), where what leaves is what the stage leaves the program: its exports, every relation the program
    // keeps (a rule's or a native's, live or not: the program reads it, and a pass reads its own by name), and what the
    // run reads by name, the guest requests (`rr_embed_req`: a stage that reads a guest asks for its own, and the
    // program keeps its own asks too, a context's roots, `quoted_root`, read through no staged rule). Their rules and
    // qualifiers go with the stage. Left in, a relation of a form (`reach`) whose readers were all staged kept its form
    // with no rule (preparation drops rules no output reads), and the form was refused ("no rule reads it"). An exit is
    // a relation, not its component: a stage hands on some of points-to's one component (decision 0747), and holds the
    // rest alone.
    let alone: BTreeSet<String> = {
        use crate::code_rule_dsl::logic::program_image::RelId;
        let exits: BTreeSet<RelId> = exported.iter().filter_map(|e| v.rel(e)).collect();
        let mut demands: BTreeSet<RelId> = crate::code_rule_dsl::logic::rr::lower::DEMANDS.iter().filter_map(|d| v.rel(d)).collect();
        let mut world_stage_only: Vec<String> = Vec::new();
        for &(answer, req) in crate::code_rule_dsl::logic::rr::WORLD.iter() {
            if !below.contains(req) {
                continue;
            }
            let left_reads = graph
                .with_rules()
                .filter(|&h| !below.contains(v.rel_name(h)) && live_left.as_ref().is_none_or(|live| live.contains(&h)))
                .any(|h| graph.rule_reads_of(h).iter().any(|&x| v.rel_name(x) == answer));
            if left_reads {
                if let Some(id) = v.rel(req) {
                    demands.insert(id);
                }
            } else {
                world_stage_only.push(req.to_owned());
            }
        }
        let exit_list: Vec<RelId> = exits.iter().copied().collect();
        let mut alone: BTreeSet<String> = graph
            .cone_leaving(&exit_list, &|r| exits.contains(&r) || demands.contains(&r) || !below.contains(v.rel_name(r)))
            .map(|c| c.relations.iter().filter(|r| c.exits.binary_search(r).is_err()).map(|r| v.rel_name(*r).to_owned()).collect())
            .unwrap_or_default();
        alone.extend(world_stage_only);
        alone
    };
    let stage_alone = |rel: &str| alone.contains(rel);
    // The rules of the relations `heads`, in the version's order (ids ascend in `rules`' order), by the graph's index of
    // each relation's rules: the left program's walks below ask only the relations whose rules they touch, not every rule.
    fn ids_of(graph: &crate::code_rule_dsl::logic::program_image::cones::Graph, heads: impl Iterator<Item = crate::code_rule_dsl::logic::program_image::RelId>) -> Vec<crate::code_rule_dsl::logic::program_image::RuleId> {
        let mut ids: Vec<_> = heads.flat_map(|h| graph.rules_of(h).iter().copied()).collect();
        ids.sort_unstable();
        ids
    }
    // The rules that read a staged relation (or one handed on), of the relations whose rules read one.
    let readers_of_exported: Vec<_> = ids_of(&graph, graph.with_rules().filter(|&h| graph.rule_reads_of(h).iter().any(|&x| exported.contains(v.rel_name(x)))))
        .into_iter()
        .filter_map(|id| v.rule(id))
        .filter(|r| reads_staged(*r))
        .collect();
    let left = {
        let mut b = Builder::on(v);
        // Gone: the rules of a staged relation, of one handed on or of one the stage alone reads, and every reader of
        // an export (rewritten below where the program keeps it).
        for id in ids_of(&graph, graph.with_rules().filter(|&h| exported.contains(v.rel_name(h)) || stage_alone(v.rel_name(h)))) {
            b.remove(id);
        }
        for r in &readers_of_exported {
            b.remove(r.id());
        }
        let qualifiers = v.qualifier_map().map_err(Error::Plan)?;
        if qualifiers.keys().any(|rel| stage_alone(rel)) {
            let words: Vec<(String, String)> = qualifiers.into_iter()
                .filter(|(rel, _)| !stage_alone(rel))
                .flat_map(|(rel, ws)| ws.into_iter().map(move |w| (rel.clone(), w)))
                .collect();
            b.fields().set_qualifiers(&words);
        }
        // Each copy's relation's digest here (`cones::COPY_DIGEST`): a cone reading the copy is the one reading the relation.
        let cone_graph = {
            use crate::code_rule_dsl::logic::program_image::cones;
            let about = crate::code_rule_dsl::logic::program_image::About::of(v);
            cones::Graph::of(v, &about, &|_| false, &|_| None).map_err(|e| Error::Plan(format!("stage {name}: the cones: {e}")))?
        };
        for e in &exports {
            let cols = v.columns_of(e).ok_or_else(|| Error::Plan(format!("stage {name}: {e} is not declared")))?;
            let cols: Vec<(&str, &str)> = cols.iter().map(|(c, t)| (c.as_str(), t.as_str())).collect();
            let read = format!("{name}{}{e}", crate::code_rule_dsl::logic::plan::phased::SEP);
            b.fields().declare(&read, &cols);
            b.fields().add_input(&read);
            if let Some(r) = v.find(e).and_then(|a| v.rel_of(a)) {
                b.fields().add_setting(crate::code_rule_dsl::logic::program_image::cones::COPY_DIGEST, &format!("{read} {:016x}", cone_graph.digest(r)));
            }
        }
        let mut rw = Renamed { v, staged: &exported, name: &name };
        // A rule the stage alone needs goes with it, a reader of a staged relation too: `pub_member`'s count helper
        // (`rr_h_agg_…`, reading `tk_method`) was kept here, renamed, read by no rule, and made in every file.
        for &r in readers_of_exported.iter().filter(|r| !exported.contains(v.rel_name(r.head().rel())) && !stage_alone(v.rel_name(r.head().rel()))) {
            b.rewrite(v, r, &mut rw).finish().map_err(Error::Plan)?;
        }
        // The probes: for each rule's read of an export, the rule's body without it (its positive atoms,
        // and the comparisons over what they bind), projected on a node of the rule's document and the values the
        // read is fixed at. A read fixed at none, or inside an aggregate, or by a rule binding no node, keys its
        // readers' entries by every row.
        let read_name = |e: &str| if exported.contains(e) { format!("{name}{}{e}", crate::code_rule_dsl::logic::plan::phased::SEP) } else { e.to_owned() };
        // Every per-file reader (decision 0729 rule 4: a probe keys a file's entry by the rows of the export it reads). A
        // reader declared `cross_file` is the cross part's, where the export is an input read whole: probed, its body
        // without the read joined what only the read ties (`rf_target(t, d, "bare") :- rf_ref_sym(_, t, "bare", m, x,
        // _), …, rf_imported(m, x, q), rf_link(q, d)`'s probe was every reference's module and name by every name
        // `rf_link` holds, 102 M rows on `all`).
        // Only a rule the outputs read, through rules, is probed: a probe is an output, and one of a rule no output reads
        // keys no entry and keeps alive all it reads (python/names' resolution, under a program of two of its
        // relations, where the outputs read none of it and the demand leaves it out).
        // `demanded`, above.
        // A rule the stage takes (of a staged relation, or of one the stage alone reads) is no reader of the program: the
        // program reads the stage's export, not that rule. Probed, `eager(q) :- calls(q, g), def_doc(q, d), def_doc(g,
        // d), eager(g)`'s probe read `def_doc`, which the program no longer derives, and shared its probe's relation with
        // a reader's of a node, a document key in its node column (leg_083, 0677).
        let taken = |head: &str| exported.contains(head) || stage_alone(head);
        let fd = crate::code_rule_dsl::logic::program_image::manager::analysis::<crate::code_rule_dsl::logic::plan::fields::FieldsData>(v).map_err(Error::Plan)?;
        let fields = crate::code_rule_dsl::logic::plan::fields::Fields::over(v, &fd);
        let cross = |head: &str| fields.qualified(head, crate::code_rule_dsl::typing::file_local::CROSS_FILE);
        // The relations declared callable, read once: asked per rule, the program's settings were read for each.
        let callables: BTreeSet<String> = rerail_corpus_prep::code_rule_dsl::logic::plan::corpus::preparation::callable::names(v).into_iter().collect();
        let probing = ids_of(&graph, graph.with_rules().filter(|&h| {
            let head = v.rel_name(h);
            demanded.contains(head) && !taken(head) && !cross(head) && graph.rule_reads_of(h).iter().any(|&x| probed(v.rel_name(x)))
        }));
        for r in probing.into_iter().filter_map(|id| v.rule(id)).filter(|r| r.reads().any(|a| probed(v.rel_name(a.rel())))) {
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
            // A callable's read (decision 0725) is an ask, its pattern's columns bound before it: in a probe, which
            // leaves out the read that bound them (`nsame(f, g, _)` beside `runs_in(b, _, g)` alone), it is left out
            // too, which only widens the probe.
            let callable = |rel: &str| callables.contains(rel);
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
                let mut others: Vec<(usize, _)> = r.body().enumerate().filter(|(i, l)| *i != at && matches!(l.view(), Lit::Atom(a) if !a.neg() && !callable(v.rel_name(a.rel()))) || *i != at && matches!(l.view(), Lit::Nearest { .. } | Lit::Ast { .. })).collect();
                // Another export's read, or a read of a relation the split keeps in the cross part, joins the probe
                // only through the file's own rows: a variable it shares with them, directly or through the other reads
                // that do. One that shares its values with this read alone (`reach_edges`' `hierarchy(o, c, _)`, a
                // cross-file relation, beside the staged `declarations(c, …)`) fixed the read at every file's values: the
                // probe was the file's rows times every class's base (51 M rows over `all`).
                let is_export = |l: &crate::code_rule_dsl::logic::program_image::LitRef<'_>| {
                    matches!(l.view(), Lit::Atom(o) if {
                        let rel = v.rel_name(o.rel());
                        probed(rel) || (!staging.split.local.contains(rel) && v_derives(rel))
                    })
                };
                // A relation of constants (`constructor_hook("__init__")`, the program's facts; the run's options and
                // settings; a relation derived from them alone) is no file's rows: it
                // binds the same values in every file, and a probe keyed by it alone held every file's rows of the other
                // reads in each chunk (`reach_edges`' `decl_class` probe: 4.4 M rows, 15 s of joins over `all`).
                let own = |l: &crate::code_rule_dsl::logic::program_image::LitRef<'_>| {
                    !is_export(l) && !matches!(l.view(), Lit::Atom(o) if {
                        let rel = v.rel_name(o.rel());
                        staging.split.constants.contains(rel)
                            || crate::code_rule_dsl::typing::file_local::run_constant(&**v, rel)
                            || (v.find(rel).and_then(|a| v.facts(a)).is_some_and(|f| !f.about()) && !v_derives(rel))
                    })
                };
                let mut joined = bound_by(&mut others.iter().filter(|(_, l)| own(l)).map(|(_, l)| l));
                let mut tied: Vec<bool> = others.iter().map(|(_, l)| own(l)).collect();
                while let Some(k) = (0..others.len()).find(|&k| !tied[k] && bound_by(&mut std::iter::once(&others[k].1)).iter().any(|s| joined.contains(s))) {
                    tied[k] = true;
                    joined.extend(bound_by(&mut std::iter::once(&others[k].1)));
                }
                let mut keep = tied.iter();
                others.retain(|_| *keep.next().unwrap_or(&true));
                // Where the file's own rows fix a column of the read, the probe is keyed by what they fix alone: a
                // further column, bound through other exports, multiplied it by their rows (`public_candidate`'s
                // `decl_class(id, cn)`: the file's methods `id`, and through two `declarations` reads and `hierarchy`,
                // every class `cn` of their module; 4.4 M rows over `all`, and placed in the cross part by `hierarchy`).
                // The chain through other exports stays for a read the file's rows fix no column of (0677's `py_names`).
                let own_bound = bound_by(&mut others.iter().filter(|(_, l)| own(l)).map(|(_, l)| l));
                if a.args().any(|t| matches!(t, TermRef::Var(s) if own_bound.contains(&s))) {
                    others.retain(|(_, l)| own(l));
                }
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
                // relation of values its rules derive per file (decision 0680, `pt_wsown`'s `pt_wsmod(_, m)`, the file's
                // own module). Its probe is those values alone, and the split places it: per file, it keys the entry
                // by the export's rows at them; elsewhere it keys nothing, and the export is read whole
                // (`memo::StageDigests`), as it was for every such read.
                // An export its phase declares a key for (decision 0705, a setting) is keyed by its declaration where
                // no located probe reads it: a probe of values alone is not made for it.
                let declared = crate::code_rule_dsl::typing::file_local::setting_input(e);
                // Values the file's own rows give: one of the other reads is no export. Where every one is another
                // export's (`pt_type_of_all`'s `pt_vpos_t(n)` and `pt_btype(v, t)`, staged), the values are every file's,
                // and two reads sharing no variable gave their product (25 M rows for `pt_tv`'s): read whole.
                let own_rows = others.iter().any(|(_, l)| own(l));
                let (false, false) = (in_agg, fixed.is_empty() || (node.is_none() && (others.is_empty() || declared || !own_rows))) else {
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
                        // A located probe whose location column is `doc` (or another non-`node` type) must not share a
                        // relation with a `node`-typed probe: mixing a based `node` cell into a `doc`-typed column
                        // leaves it unlocated on exit (`got.nodes` only locates `node` columns), so `document_of` reads
                        // the based cell as a foreign document key.
                        let suffix = match node.as_ref() {
                            None => "_v".to_owned(),
                            Some((_, ty)) if ty == "node" => String::new(),
                            Some((_, ty)) => format!("_{ty}"),
                        };
                        format!("{PROBE}{}_{}{suffix}", d[..4].iter().map(|b| format!("{b:02x}")).collect::<String>(), cols.iter().map(usize::to_string).collect::<Vec<_>>().join("_"))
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
    crate::code_rule_dsl::logic::profile::decision("staging", || format!("{name}: {} staged, {} handed on ({}), {} relations below them; {} probes, {} exports read whole ({})", staging.staged.len(), cross_exports.len(), cross_exports.iter().cloned().collect::<Vec<_>>().join(", "), below.len() - exports.len(), probes.len(), whole.len(),
        probes.iter().map(|(_, e, cols)| format!("{e}@{}", cols.iter().map(usize::to_string).collect::<Vec<_>>().join("_"))).collect::<Vec<_>>().join(", ")));
    // The relations below the staged ones the program left derives too, where the program reads them: read by one of
    // its rules outside them, or an output. The stage's run holds those (`calls::Shared`), and the program's chunks
    // read them from its entries instead of deriving them again (decision 0734). One read only inside them is not.
    // The program's rules by their heads, once: asked per relation below, every rule was scanned for each.
    let left_graph = crate::code_rule_dsl::logic::program_image::manager::analysis::<crate::code_rule_dsl::logic::program_image::cones::Graph>(&left).map_err(Error::Plan)?;
    let by_head: HashMap<&str, Vec<_>> = left_graph.with_rules().map(|h| (left.rel_name(h), left_graph.rules_of(h).iter().filter_map(|&id| left.rule(id)).collect::<Vec<_>>())).collect();
    let rules_of = |rel: &str| by_head.get(rel).map_or(&[][..], Vec::as_slice);
    let both: BTreeSet<&str> = below.iter().map(String::as_str).filter(|r| !exported.contains(*r) && by_head.contains_key(r)).collect();
    let outputs: BTreeSet<&str> = left.outputs().map(|o| left.text(o)).collect();
    // A relation each rule of which reads one input alone (`kind(n, k) :- node(_, n, k, _, _)`) is a read of the tape (a
    // view, decision 0353): the program reads it there, never from an entry that would hold its rows a second time.
    let view_read = |rel: &str| {
        rules_of(rel).iter().all(|q| {
            let mut body = q.body();
            matches!((body.next().map(|l| l.view()), body.next()), (Some(crate::code_rule_dsl::logic::program_image::Lit::Atom(a)), None) if !a.neg() && !by_head.contains_key(left.rel_name(a.rel())))
        })
    };
    // A relation one of whose rules has an `ast` atom (decision 0106; its matcher's rows once prepared): held, so the
    // program, where its split puts the relation per file, reads it from the entries and runs not that matcher again.
    // The program's split is made after the stage has run; a relation the program's cross part derives (`param` from
    // `raw_parameter`) leaves the relations under it read by its file-local part, and the matcher readers are where
    // that part reaches the tape. One the stage's preparation narrows (a column no stage rule reads) is the program's
    // own (`calls::SharedInner::held`'s columns).
    let reads_matcher = |rel: &str| rules_of(rel).iter().any(|q| q.body().any(|l| matches!(l.view(), crate::code_rule_dsl::logic::program_image::Lit::Ast { .. })));
    // What the program's rules outside them read, once. A relation among them that is never per file (`cross_file`,
    // `staged`) is the program's own whatever the stage holds, so its rules read from outside too: the data layer's
    // `pt_outside_dec_l_0` (`staged`) read `pt_nameref`, which the program then derived again beside the stage.
    let never_per_file = |r: &str| {
        use crate::code_rule_dsl::typing::file_local::{CROSS_FILE, STAGED};
        fields.qualified(r, CROSS_FILE) || fields.qualified(r, STAGED)
    };
    let read_outside: BTreeSet<&str> = left_graph.with_rules().filter(|&h| { let h = left.rel_name(h); !both.contains(h) || never_per_file(h) }).flat_map(|h| left_graph.rule_reads_of(h).iter().map(|&x| left.rel_name(x))).collect();
    let shared: BTreeSet<String> = both
        .iter()
        .filter(|r| !view_read(r))
        .filter(|r| reads_matcher(r) || outputs.contains(**r) || read_outside.contains(**r))
        .map(|r| (*r).to_owned())
        .collect();
    crate::code_rule_dsl::logic::profile::decision("stage sharing (decision 0734)", || {
        let apart: Vec<&str> = both.iter().copied().filter(|r| !shared.contains(*r)).collect();
        format!("{name}: {} shared ({}); {} derived by both, not shared ({})", shared.len(), shared.iter().map(String::as_str).collect::<Vec<_>>().join(", "), apart.len(), apart.join(", "))
    });
    // The columns of each relation the stage holds for the program that the program's preparation keeps, which the
    // stage's keeps too though no rule of the stage reads them (`preparation::simplify::STAGE_KEEPS`): the stage's rows
    // then hold the program's, and its run takes its columns of them (decision 0734). Read as that preparation reads
    // them (`simplify::rules_read`): whole where an aggregate other than an existence count reads the relation
    // (CONN300's count of `csa_owner`, whose class column every reader writes `_`), else the columns its atoms name. An
    // output is read whole. Before, the stage narrowed `import_alias` to the columns its own rules read, the program
    // read one more, and its run refused the stage's rows, so it would derive them again.
    // Of the rules that read a shared relation alone (the graph's reads by head): the columns of the others are not asked.
    let read = {
        let mut ids: Vec<_> = left_graph.with_rules().filter(|&h| left_graph.rule_reads_of(h).iter().any(|&x| shared.contains(left.rel_name(x)))).flat_map(|h| left_graph.rules_of(h).iter().copied()).collect();
        ids.sort_unstable();
        crate::code_rule_dsl::logic::plan::corpus::preparation::simplify::rules_read_of(&left, ids.into_iter().filter_map(|id| left.rule(id)))
    };
    let keeps: Vec<String> = shared
        .iter()
        .filter_map(|r| {
            let cols = left.columns_of(r)?;
            match read.get(r.as_str()) {
                _ if outputs.contains(r.as_str()) => Some(r.clone()),
                Some(None) => Some(r.clone()),
                Some(Some(at)) if !at.is_empty() => Some(format!("{r} {}", at.iter().filter_map(|&c| cols.get(c).map(|(n, _)| n.as_str())).collect::<Vec<_>>().join(" "))),
                _ => None,
            }
        })
        .collect();
    let stage = match stage {
        Some(st) if !keeps.is_empty() => {
            let mut b = Builder::on(&st);
            for k in &keeps {
                b.fields().add_setting(crate::code_rule_dsl::logic::plan::corpus::preparation::simplify::STAGE_KEEPS, k);
            }
            Some(b.finish().map(|(v, _)| v).map_err(Error::Plan)?)
        }
        st => st,
    };
    crate::code_rule_dsl::logic::profile::decision("the stage cut's layer (decision 0729 rule 4)", || {
        format!(
            "{name}: {rels_in} relations and {rules_in} rules in, {} added by its existence reads; {} staged ({} refused); {:.3} s its existence reads, {:.3} s to staging, {:.3} s staging, {:.3} s whole",
            v.decls().len().saturating_sub(rels_in), staging.staged.len(), staging.refused.len(), projecting.as_secs_f64(), before_staging.as_secs_f64(), (staged_at - before_staging).as_secs_f64(), began.elapsed().as_secs_f64()
        )
    });
    // What the next layer stages over: the first layer's program, this layer's relations gone from it.
    if let Some(slot) = layers {
        let alone_now: BTreeSet<String> = below.iter().filter(|r| stage_alone(r)).cloned().collect();
        // What the next layer's program changes of the one this layer's split is of: the exports but those staged (the
        // split's own, `staging_in`, took those), and the relations alone.
        let gone: BTreeSet<String> = exported.iter().chain(&alone_now).filter(|r| !staging.staged.contains(*r)).cloned().collect();
        let (first, shared, mut earlier, mut alone) = match slot.take().filter(|_| one_pass) {
            Some(l) => (l.first, l.shared, l.earlier, l.alone),
            None => (v.clone(), std::sync::Arc::new(crate::code_rule_dsl::typing::file_local::Layered::of(v)), BTreeSet::new(), BTreeSet::new()),
        };
        earlier.extend(exported.iter().cloned());
        alone.extend(alone_now);
        *slot = Some(Layers { first, shared, earlier, alone, carry: staging.carry, gone });
    }
    Ok(Some((left, bind_staged(name, stage, exports, probes, whole, shared))))
}

/// The stage `name` held for the run under way, after those it holds (`Stages`): its program (none where it stages
/// nothing), the exports the program reads, its probes and its exports read whole, and the relations it shares.
fn bind_staged(name: String, program: Option<std::sync::Arc<Version>>, exports: Vec<String>, probes: Vec<(String, String, Vec<usize>)>, whole: BTreeSet<String>, shared: BTreeSet<String>) -> Staged {
    let mut held: Vec<HeldStage> = crate::code_rule_dsl::logic::profile::with_bound(|s: &Stages| {
        s.0.iter().map(|h| HeldStage { name: h.name.clone(), program: h.program.clone(), probes: h.probes.clone(), whole: h.whole.clone() }).collect()
    });
    held.push(HeldStage { name: name.clone(), program, probes: probes.clone(), whole: whole.clone() });
    let bound = crate::code_rule_dsl::logic::profile::bind(Stages(std::sync::Arc::new(held)));
    Staged { _bound: bound, name, exports, probes, whole, shared }
}

/// The relation of a stage cut's layers, in a cut's entry (`cut`): its place, its name, whether it holds a program
/// ("1"), and its exports, its exports read whole and the relations it shares, each a line apiece.
const CUT_LAYER: &str = "rr_stage_cut_layer";

/// The relation of a stage cut's probes (`Staged::probes`): the layer's place, the probe, the export it reads, and
/// the export's columns it holds, by commas.
const CUT_PROBE: &str = "rr_stage_cut_probe";

/// The switches that change what a cut makes of one program, besides those that change combining it
/// (`corpus::COMBINING`, in its key): `stage`'s, and the split's (`file_local::push_equal_columns`).
const CUT_SWITCHES: [&str; 2] = ["RERAIL_STAGE", "RERAIL_PUSH_EQUAL_COLUMNS"];

/// `v`'s stage layers (decision 0729 rule 4), each `stage` of the program the last left, `v` left as the program they
/// leave. A function of the program combined of texts `texts` (`base::combine_version`'s key), of the phases' reader
/// keys bound for it (`reader_keys`, digest `keys`) and of the switches `CUT_SWITCHES`: kept in the store under them,
/// beside the combined program (`combined`), and read back on the next run. Cut again, the program's split was made
/// twice a run, for the stage and for the program it leaves (0.3 s of the main thread on a 317-file pack's edit).
/// Kept only for a run's own program, outside a phase and under no other stage.
pub fn cut(v: &mut std::sync::Arc<Version>, options: &serde_json::Value, texts: &[u8; 32], keys: &[u8; 32]) -> Result<Vec<Staged>> {
    use super::combined;
    use sha2::Digest as _;
    let store = (super::keeps_store() && !in_phase() && !super::phase0::active() && options.get(super::constants::OWN).is_none())
        .then(reading_store)
        .flatten()
        .filter(|_| crate::code_rule_dsl::logic::profile::with_bound(|s: &Stages| s.0.is_empty()));
    let key: [u8; 32] = {
        let mut hash = sha2::Sha256::new();
        hash.update(b"rerail/stage-cut/v1\0");
        hash.update(texts);
        hash.update(keys);
        for switch in CUT_SWITCHES {
            hash.update(format!("\0{switch}={}", std::env::var(switch).unwrap_or_default()).as_bytes());
        }
        // The cones made by executors (decision 0766, `corpus::swap_cones`): whether they are, and which could be.
        hash.update(format!("\0RERAIL_CONES={}", crate::code_rule_dsl::logic::profile::var("RERAIL_CONES").unwrap_or_default()).as_bytes());
        for e in crate::code_rule_dsl::facts::vtab::syntax::cones::executors() {
            hash.update(format!("\0cone {} {}\0", e.name(), e.version()).as_bytes());
            for (r, d) in e.relations() {
                hash.update(format!("{r}\0{d:016x}\0").as_bytes());
            }
        }
        hash.finalize().into()
    };
    let layer_key = |i: usize| -> [u8; 32] { sha2::Sha256::new().chain_update(b"rerail/stage-cut/v1/layer\0").chain_update(key).chain_update((i as u64).to_le_bytes()).finalize().into() };
    // The layers as the loop of whole stages cuts them (`RERAIL_CUT_CHECK`): what the one pass must make.
    let oracle = match cut_check() {
        true => {
            let mut left = v.clone();
            let mut layers: Vec<Staged> = Vec::new();
            while let Some((next, held)) = stage(&left, options, !layers.is_empty(), None)? {
                left = next;
                layers.push(held);
            }
            let programs: Vec<Option<std::sync::Arc<Version>>> = crate::code_rule_dsl::logic::profile::with_bound(|s: &Stages| s.0.iter().map(|h| h.program.clone()).collect());
            let made = cut_digests(&left, &layers, &programs)?;
            // The bindings drop in reverse (decision 0442).
            while let Some(layer) = layers.pop() {
                drop(layer);
            }
            Some(made)
        }
        false => None,
    };
    // Checked, a kept cut is read as any is, and is the loop's too: the store's rows checked, the run's the same.
    if let Some(store) = &store
        && let Some((left, layers)) = cut_kept(store, &key, &layer_key)
    {
        crate::code_rule_dsl::logic::profile::decision("the program's stages (decision 0729 rule 4)", || format!("{} layers, read from the store", layers.len()));
        let mut staged = Vec::with_capacity(layers.len());
        for (i, (name, program, exports, probes, whole, shared)) in layers.into_iter().enumerate() {
            combined::read_before_the_run(layer_key(i));
            staged.push(bind_staged(name, program, exports, probes, whole, shared));
        }
        combined::read_before_the_run(key);
        *v = left;
        if let Some(oracle) = &oracle {
            the_loops(v, &staged, oracle, "read from the store")?;
        }
        return Ok(staged);
    }
    let mut staged: Vec<Staged> = Vec::new();
    let mut layers: Option<Layers> = None;
    while let Some((left, held)) = stage(v, options, !staged.is_empty(), Some(&mut layers))? {
        *v = left;
        staged.push(held);
    }
    if let Some(oracle) = &oracle {
        the_loops(v, &staged, oracle, "one pass")?;
    }
    if let Some(store) = &store {
        let programs: Vec<Option<std::sync::Arc<Version>>> = crate::code_rule_dsl::logic::profile::with_bound(|s: &Stages| s.0.iter().map(|h| h.program.clone()).collect());
        let lines = |set: &mut dyn Iterator<Item = &String>| set.map(String::as_str).collect::<Vec<_>>().join("\n");
        let mut layer_rows = Vec::new();
        let mut probe_rows = Vec::new();
        for (i, (st, program)) in staged.iter().zip(&programs).enumerate() {
            layer_rows.push(vec![i.to_string(), st.name.clone(), if program.is_some() { "1" } else { "0" }.to_owned(), lines(&mut st.exports.iter()), lines(&mut st.whole.iter()), lines(&mut st.shared.iter())]);
            for (probe, export, cols) in &st.probes {
                probe_rows.push(vec![i.to_string(), probe.clone(), export.clone(), cols.iter().map(usize::to_string).collect::<Vec<_>>().join(",")]);
            }
            if let Some(program) = program {
                combined::record_version_rows(store, "a stage of the program", &layer_key(i), program, Vec::new());
                combined::read_before_the_run(layer_key(i));
            }
        }
        combined::record_version_rows(store, "the program its stages leave", &key, v, vec![(CUT_LAYER, layer_rows), (CUT_PROBE, probe_rows)]);
        combined::read_before_the_run(key);
    }
    Ok(staged)
}

/// The one-pass cut (decision 0729 rule 4) between layers: the first layer's program, what every layer's program of it
/// shares (`Layered`), and the relations the layers took from it: staged and handed on, read as inputs; each stage's
/// alone, read by none (`FileLocal::staging_after`).
pub struct Layers {
    first: std::sync::Arc<Version>,
    shared: std::sync::Arc<crate::code_rule_dsl::typing::file_local::Layered>,
    earlier: BTreeSet<String>,
    alone: BTreeSet<String>,
    /// The last layer's split, of the program its staged relations left (`Staging::carry`, by relation id), and what
    /// the next layer's program changes of it: carried in waves (`FileLocal::staging_after`).
    carry: crate::code_rule_dsl::typing::file_local::Carried,
    gone: BTreeSet<String>,
}

/// Whether the cut checks its one pass against the loop of whole stages (`RERAIL_CUT_CHECK`).
/// Under `RERAIL_CUT_CHECK`: the cut `staged`, leaving `left`, is the loop's (`oracle`, its `cut_digests`); `how` it was
/// made, for a difference's message.
fn the_loops(left: &std::sync::Arc<Version>, staged: &[Staged], oracle: &[String], how: &str) -> Result<()> {
    let programs: Vec<Option<std::sync::Arc<Version>>> = crate::code_rule_dsl::logic::profile::with_bound(|s: &Stages| s.0.iter().map(|h| h.program.clone()).collect());
    let made = cut_digests(left, staged, &programs)?;
    if made != oracle {
        let differs: Vec<String> = made.iter().zip(oracle).filter(|(a, b)| a != b).map(|(a, b)| format!("{how} {a}\n  loop {b}")).collect();
        return Err(Error::Plan(format!("the cut ({how}) differs from the loop's ({} lines against {}):\n{}", made.len(), oracle.len(), differs.join("\n"))));
    }
    crate::code_rule_dsl::logic::profile::decision("the one-pass cut checked (RERAIL_CUT_CHECK)", || format!("{} layers, the same as the loop's", staged.len()));
    Ok(())
}

fn cut_check() -> bool {
    crate::code_rule_dsl::logic::profile::var_os("RERAIL_CUT_CHECK").is_some()
}

/// A cut as lines to compare (`RERAIL_CUT_CHECK`): each layer's name, exports, probes, exports read whole, shared
/// relations and program (its image's digest), and the program left's.
fn cut_digests(left: &std::sync::Arc<Version>, layers: &[Staged], programs: &[Option<std::sync::Arc<Version>>]) -> Result<Vec<String>> {
    use sha2::Digest as _;
    let image = |v: &std::sync::Arc<Version>| -> Result<String> {
        let folded = v.fold().map_err(Error::Plan)?;
        let bytes = folded.base_bytes().ok_or_else(|| Error::Plan("a folded version with no image".into()))?;
        let d: [u8; 32] = sha2::Sha256::digest(bytes).into();
        Ok(d[..8].iter().map(|b| format!("{b:02x}")).collect())
    };
    let mut out = Vec::new();
    for (i, st) in layers.iter().enumerate() {
        let program = match programs.get(i).cloned().flatten() {
            Some(p) => image(&p)?,
            None => "none".to_owned(),
        };
        out.push(format!("layer {i} {}: exports {:?}; probes {:?}; whole {:?}; shared {:?}; program {program}", st.name, st.exports, st.probes, st.whole, st.shared));
    }
    out.push(format!("left: {}", image(left)?));
    Ok(out)
}

/// A stage layer as `cut` keeps it: its name, its program, its exports, its probes, its exports read whole and the
/// relations it shares.
type CutLayer = (String, Option<std::sync::Arc<Version>>, Vec<String>, Vec<(String, String, Vec<usize>)>, BTreeSet<String>, BTreeSet<String>);

/// The cut kept under `key` (`cut`): the program it leaves and its layers, in order; `None` where the store keeps it
/// not whole.
fn cut_kept(store: &crate::content_store::ContentStore, key: &[u8; 32], layer_key: &dyn Fn(usize) -> [u8; 32]) -> Option<(std::sync::Arc<Version>, Vec<CutLayer>)> {
    use super::combined;
    let _held = store.hold_collection().ok()?;
    let _reading = crate::code_rule_dsl::logic::profile::span(|| "the program's stages, from the store".into());
    store.settle(&combined::queued(key));
    let left = combined::lookup_version(store, key).ok().flatten()?;
    let lines = |text: &str| -> Vec<String> { if text.is_empty() { Vec::new() } else { text.split('\n').map(str::to_owned).collect() } };
    let mut probes: BTreeMap<usize, Vec<(String, String, Vec<usize>)>> = BTreeMap::new();
    for row in combined::entry_rows(store, key, CUT_PROBE)? {
        let [i, probe, export, cols] = <[String; 4]>::try_from(row).ok()?;
        let cols = if cols.is_empty() { Vec::new() } else { cols.split(',').map(|c| c.parse::<usize>().ok()).collect::<Option<Vec<_>>>()? };
        probes.entry(i.parse().ok()?).or_default().push((probe, export, cols));
    }
    let mut rows: Vec<(usize, CutLayer)> = Vec::new();
    for row in combined::entry_rows(store, key, CUT_LAYER)? {
        let [i, name, held, exports, whole, shared] = <[String; 6]>::try_from(row).ok()?;
        let i: usize = i.parse().ok()?;
        let program = match held.as_str() {
            "1" => {
                store.settle(&combined::queued(&layer_key(i)));
                Some(combined::lookup_version(store, &layer_key(i)).ok().flatten()?)
            }
            _ => None,
        };
        let layer = (name, program, lines(&exports), probes.remove(&i).unwrap_or_default(), lines(&whole).into_iter().collect(), lines(&shared).into_iter().collect());
        rows.push((i, layer));
    }
    rows.sort_by_key(|(i, _)| *i);
    // Every layer, in order: a row lost leaves the cut not whole.
    if rows.iter().enumerate().any(|(k, (i, _))| k != *i) {
        return None;
    }
    Some((left, rows.into_iter().map(|(_, l)| l).collect()))
}

/// The prefix of an existence read's relation (`existence_reads`; one definition, `front::ANY_READ`).
pub const ANY: &str = rerail_rr_syntax::code_rule_dsl::logic::front::ast::ANY_READ;

/// `v` with each read of a located relation that leaves every placing column open (`class_def(_, c)`: is `c` a class
/// in any file) read from a relation of the columns it fixes, `rr_any_<relation>_<columns>(c) :- class_def(_, c)`
/// (decision 0709 §1): a relation of names, where none of those columns is a node. Its rows are the read's: a rule's
/// meaning is unchanged. `None` where no read is such.
fn existence_reads(v: &std::sync::Arc<Version>) -> Result<Option<std::sync::Arc<Version>>> {
    use crate::code_rule_dsl::logic::program_image::fields::FieldsMut;
    use crate::code_rule_dsl::logic::program_image::{Builder, Lit, TermRef, build::{T, t_of}};
    // Its location columns alone (`FileLocal::locations_of`): the split's fixpoints, not the whole split.
    let locations = crate::code_rule_dsl::typing::file_local::FileLocal::locations_of(v).map_err(Error::Plan)?;
    // The relations rules derive, once: asked per atom of each rule, the rules were scanned for each.
    let derived: BTreeSet<_> = v.rules().map(|q| q.head().rel()).collect();
    let callables: BTreeSet<String> = rerail_corpus_prep::code_rule_dsl::logic::plan::corpus::preparation::callable::names(v).into_iter().collect();
    // A relation never per file (`cross_file`, `staged`) holds every file's rows already: its read at `_` by a `doc`
    // column (`!pt_isasync_t(_, f)`, decision 0729 RR326) is its own, as it was before the column. Read through a
    // relation of names that is neither, its reader was keyed by its document, and read `doc` in the cross part.
    let never_per_file: BTreeSet<String> = {
        use crate::code_rule_dsl::typing::file_local::{CROSS_FILE, STAGED};
        let d = crate::code_rule_dsl::logic::program_image::manager::analysis::<crate::code_rule_dsl::logic::plan::fields::FieldsData>(v).map_err(Error::Plan)?;
        let f = crate::code_rule_dsl::logic::plan::fields::Fields::over(v, &d);
        f.decls_by_name().into_iter().map(|(r, _)| r).filter(|r| f.qualified(r, CROSS_FILE) || f.qualified(r, STAGED)).map(str::to_owned).collect()
    };
    // The read's relation and the columns it keeps, where it is one.
    let open = |a: crate::code_rule_dsl::logic::program_image::AtomRef<'_>| -> Option<(String, Vec<usize>)> {
        let rel = v.rel_name(a.rel());
        let placing = locations.get(rel).cloned().unwrap_or_default();
        // A finding's place (`rr_place_…`, also under a combined run's prefix, `p31_rr_place_…`: a path and a line,
        // decision 0290) is read to place its finding, not asked of every file: through a relation of its path and
        // line, its reader was no output, and the split refused the move that places it.
        let place = rel.starts_with("rr_place_") || rel.split_once('_').is_some_and(|(p, r)| p.len() > 1 && p.starts_with('p') && p[1..].bytes().all(|b| b.is_ascii_digit()) && r.starts_with("rr_place_"));
        // A callable (decision 0725) is read by name: each read is its readers' ask, of the columns its declaration
        // writes (`qtouched3(qf, v, _)`), and the split refused a read moved to a relation of the names it fixes.
        let callable = callables.contains(rel);
        if placing.is_empty() || place || callable || never_per_file.contains(rel) || !derived.contains(&a.rel()) {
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
    // An existence relation's own rule (`rr_any_class_def_1(c) :- class_def(_, c)`) is the read it stands for: read
    // through itself, it was its own reader, and every later layer's call (`again`) made a new version of the program
    // that changed no row (the data layer's five, each split whole again).
    let existence = |rel: &str| rel.split_once(ANY).is_some_and(|(p, _)| p.is_empty() || p.ends_with('_'));
    let reading: Vec<_> = v
        .rules()
        .filter(|r| !natives.contains(&r.head().rel()) && !callables.contains(v.rel_name(r.head().rel())) && !existence(v.rel_name(r.head().rel())))
        .filter(|r| r.body().any(|l| matches!(l.view(), Lit::Atom(a) if open(a).is_some())))
        .collect();
    if reading.is_empty() {
        return Ok(None);
    }
    let mut b = Builder::on(v);
    let ids: BTreeSet<_> = reading.iter().map(|r| r.id()).collect();
    b.retain(|r| !ids.contains(&r.id()));
    // Coalesce multiple open-read projections of the same per-file relation into ONE export holding the union of
    // kept non-placing columns: avoids exporting e.g. 5 copies of `rf_unq_sym` or 4 copies of `rf_ref_bare` across
    // every chunk, while preserving the exact single-read name when a relation has only one read pattern.
    let mut union_kept: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
    for r in &reading {
        for l in r.body() {
            if let Lit::Atom(a) = l.view()
                && let Some((rel, kept)) = open(a)
            {
                union_kept.entry(rel).or_default().extend(kept);
            }
        }
    }
    let mut made: BTreeMap<String, (String, Vec<usize>)> = BTreeMap::new();
    for (rel, cols_set) in union_kept {
        let kept: Vec<usize> = cols_set.into_iter().collect();
        let types = v.columns_of(&rel).unwrap_or_default();
        let cols: Vec<(String, String)> = kept.iter().map(|&c| (format!("c{c}"), types[c].1.clone())).collect();
        let cols: Vec<(&str, &str)> = cols.iter().map(|(c, t)| (c.as_str(), t.as_str())).collect();
        let any = name(&rel, &kept);
        b.fields().declare(&any, &cols);
        let vars: Vec<String> = (0..types.len()).map(|c| format!("c{c}")).collect();
        let head: Vec<T<'_>> = kept.iter().map(|&c| T::Var(vars[c].as_str())).collect();
        let body: Vec<T<'_>> = (0..types.len()).map(|c| if kept.contains(&c) { T::Var(vars[c].as_str()) } else { T::Wild }).collect();
        b.rule().head(any.as_str(), &head).atom(rel.as_str(), &body).finish().map_err(Error::Plan)?;
        made.insert(rel, (any, kept));
    }
    for r in &reading {
        let mut rb = b.rule().head_from(v, *r, r.head());
        for l in r.body() {
            rb = match l.view() {
                Lit::Atom(a) if let Some((rel, _)) = open(a) => {
                    let args: Vec<TermRef<'_>> = a.args().collect();
                    let (any, kept) = made.get(&rel).expect("made above");
                    let terms: Vec<T<'_>> = kept.iter().map(|&c| t_of(*r, args[c])).collect();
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
    /// The phases under way when it started, or started with it, beside it (`facts`): none for a phase that ran
    /// alone.
    pub beside: Vec<String>,
    /// Its run took its program prepared ahead (`Ahead`, decision 0734).
    pub prepared_ahead: bool,
}

pub(crate) type Facts = BTreeMap<String, Vec<Vec<Value>>>;

/// A phase the run reads, planned before any phase runs (`plan`): its program, made for every export any of its
/// readers reads, and the phases its own run reads in turn.
struct Planned {
    name: String,
    src: String,
    program: std::sync::Arc<Version>,
    entry: Option<super::combined::Embedded>,
    declared: Declared,
    keys: Vec<(String, crate::code_rule_dsl::logic::plan::phased::Keyed)>,
    /// The language a phase that names none runs in: its first reader's (decision 0665: a library read by programs
    /// of several languages resolves over the reader's documents).
    language: Option<(String, String)>,
    /// Every reader's reads of it, `(the reader's relation, the export)`. A reader's relation is `<phase>__<export>`
    /// whichever program reads it, so the readers' memo keys them alike.
    read_as: BTreeSet<(String, String)>,
    /// Its program with the exports its readers read, and its rounds', as outputs.
    handed: std::sync::Arc<Version>,
    /// The phases its run reads, and its reads of each (`wanted_in` of `handed`).
    ups: BTreeMap<String, Vec<(String, String)>>,
}

impl Planned {
    /// The exports its readers read, each once.
    fn wanted(&self) -> Vec<String> {
        self.read_as.iter().map(|(_, e)| e.clone()).collect::<BTreeSet<String>>().into_iter().collect()
    }
}

/// The phases a run reads, each planned once for all its readers (`plan`), in the order they run when one runs at a
/// time: each after the phases it reads.
struct Plan {
    /// The reader's own reads, by phase.
    top: BTreeMap<String, Vec<(String, String)>>,
    nodes: Vec<std::sync::Arc<Planned>>,
}

/// A phase `name` read by `reader` (`reads`, its relations and the exports): planned once, its wanted exports every
/// reader's. Its program is checked once, each reader's reads of it as they are met. `todo` gets the phase where its
/// exports grew, so its own reads are planned again.
fn want<P: ProgramFields + ?Sized>(reader: &P, reader_loads: bool, name: &str, reads: &[(String, String)], dir: Option<&Path>, pre_sources: &HashMap<String, String>, nodes: &mut BTreeMap<String, Planned>, todo: &mut Vec<String>) -> Result<()> {
    // Phase 1 ran before any phase, for the run (`PhaseOne`): its exports are handed on as it left them.
    if name == SOURCES {
        if !pre_sources.contains_key(name) {
            let _ = source(name, dir)?.expect("sources.rerail, a builtin phase program");
        }
        return Ok(());
    }
    // A stage (decision 0709): a phase cut from the program it runs before, held for the run, not a file.
    let staged = staged(name);
    if !nodes.contains_key(name) {
        // A stage's program is held for the run, lowered there; a phase file's is lowered with its store entry. A
        // stage's program has no source; a phase file's text keys its asked rounds' kept asks (decision 0705).
        let src = match &staged {
            Some(_) => String::new(),
            None => match pre_sources.get(name) {
                Some(s) => s.clone(),
                None => source(name, dir)?.expect("a phase program"),
            },
        };
        let (program, entry) = match &staged {
            Some(p) => (std::sync::Arc::clone(p), None),
            None => lowered_entry(&src)?,
        };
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
        // An asked phase (decision 0705): it runs in rounds, each handed the export `.rounds` names as the last round
        // left it, under its own name (`py_names__ask_in`), until a round leaves it as it was handed. Its exports are
        // keyed in its readers' memo as it declares (`.export asked_at by_path 1`).
        let keys = keyed(name, &*program, &declared)?;
        for r in &declared.rounds {
            let own = format!("{name}{SEP}{r}");
            if !declared.exports.contains(r) {
                return Err(Error::Plan(format!("{name}.rerail: `.rounds {r}`: {r} is not an export")));
            }
            if program.columns_of(&own).map(|c| c.iter().map(|(_, t)| t.clone()).collect::<Vec<_>>()) != program.columns_of(declared.relation(r)).map(|c| c.iter().map(|(_, t)| t.clone()).collect::<Vec<_>>()) {
                return Err(Error::Plan(format!("{name}.rerail: `.rounds {r}`: it reads the last round's as {own}, declared as {r} is")));
            }
            if !keys.iter().any(|(e, k)| e == r && matches!(k, crate::code_rule_dsl::logic::plan::phased::Keyed::ByPath(_))) {
                return Err(Error::Plan(format!("{name}.rerail: `.rounds {r}`: {r} is read at a file's own path, so it is declared `{r} by_path`")));
            }
        }
        let language = (!ProgramFields::settings(&*program).iter().any(|(k, _)| k == "language")).then(|| ProgramFields::settings(reader).into_iter().find(|(k, _)| k == "language")).flatten();
        let handed = std::sync::Arc::clone(&program);
        nodes.insert(name.to_owned(), Planned { name: name.to_owned(), src, program, entry, declared, keys, language, read_as: BTreeSet::new(), handed, ups: BTreeMap::new() });
        todo.push(name.to_owned());
    }
    let node = nodes.get_mut(name).expect("planned above");
    // A later phase sees the libraries only through what earlier ones hand on (0083 §1: P3 loads nothing). A stage
    // is the program's own rules: it loads what the program does.
    if staged.is_none() && reader_loads && loads_documents(&node.program, dir, &mut BTreeSet::new())? {
        return Err(Error::Plan(format!("a program reading phase {name}, whose fixed point loaded documents, loads documents itself: it reads the libraries through {name}'s exports")));
    }
    let grew = {
        let wanted = node.wanted().len();
        for (rel, export) in reads {
            if !node.declared.exports.contains(export) {
                return Err(Error::Plan(format!("{rel}: phase {name} does not export {export} (a phase's other relations are its own)")));
            }
            let (want, have) = (node.program.columns_of(node.declared.relation(export)).unwrap_or_default(), reader.columns_of(rel).unwrap_or_default());
            let ty = |t: &str| if t == "sym" { "symbol".to_owned() } else if t == "int" { "number".to_owned() } else { t.to_owned() };
            if want.len() != have.len() || want.iter().zip(&have).any(|((_, a), (_, b))| ty(a) != ty(b)) {
                return Err(Error::Plan(format!("{rel}: {} columns, where phase {name}'s {export} has {}", have.len(), want.len())));
            }
            node.read_as.insert((rel.clone(), export.clone()));
        }
        node.wanted().len() != wanted
    };
    if grew && !todo.iter().any(|t| t == name) {
        todo.push(name.to_owned());
    }
    Ok(())
}

/// The phases `prog` reads, and the phases those read, each planned once (decision 0083 §1). A phase read by several
/// programs of the run (`struct`, by `types` and by `points_to`) makes every export any of them reads, in one run:
/// each read it apart, and the run made struct's facts twice. A phase's run makes only the exports its readers read
/// (an export no rule reads is no output, so preparation drops it and every rule only it reached: `bandit-b113` reads
/// none of `py_names`' Django facts, which made 700,000 rows over 224 files), so its own reads are planned again
/// whenever its exports grow. Phases that read each other are refused.
///
/// In a phase's own run (`given`, the facts it was handed), only its stages are planned (decision 0709): the phases
/// the run that started it ran are read from those facts.
fn plan(prog: &(impl ProgramFields + ?Sized), shape: &super::shape::Shape, dir: Option<&Path>, given: Option<&Facts>) -> Result<Plan> {
    let is_given = |name: &str| given.is_some() && name != SOURCES && staged(name).is_none();
    let mut top = wanted_in(prog, shape, dir)?;
    if given.is_some() {
        top.retain(|name, _| !is_given(name));
    }
    let mut nodes: BTreeMap<String, Planned> = BTreeMap::new();
    let mut pre_sources: HashMap<String, String> = HashMap::new();
    let mut todo: Vec<String> = Vec::new();
    // Discover all transitive phase files (`struct`, `types`, `points_to`, `py_names`, `sources`, ...) via fast raw
    // text scanning, resolve ALL of their include graphs in ONE batched `settings::program_texts` (`phase0::graphs`)
    // call, and pre-lower all phase programs concurrently in one parallel wave across cores.
    let prelower = |names: &[&str], nodes: &BTreeMap<String, Planned>, pre_sources: &mut HashMap<String, String>| -> Result<()> {
        use crate::code_rule_dsl::logic::profile::CarriedExt;
        use rayon::prelude::*;
        let lib_root = crate::code_rule_dsl::logic::rr::library_root();
        let mut seen_phases: BTreeSet<String> = nodes.keys().cloned().chain(pre_sources.keys().cloned()).collect();
        let mut queue: std::collections::VecDeque<String> = std::collections::VecDeque::new();
        for &name in names {
            if !is_given(name) && staged(name).is_none() && seen_phases.insert(name.to_owned()) {
                queue.push_back(name.to_owned());
            }
        }
        let mut discovered: Vec<(String, PathBuf)> = Vec::new();
        let mut seen_includes: BTreeSet<PathBuf> = BTreeSet::new();
        let scan_text = |text: &str, own_phase: &str, base_dir: &Path, found_phases: &mut Vec<String>, inc_queue: &mut Vec<PathBuf>| {
            for raw_line in text.lines() {
                let line = raw_line.split("//").next().unwrap_or("");
                let trimmed = line.trim_start();
                if let Some(rest) = trimmed.strip_prefix("#include")
                    && let Some(inc) = rest.split('"').nth(1)
                {
                    let cand = lib_root.join(inc);
                    if cand.is_file() {
                        inc_queue.push(cand);
                    } else {
                        let rel = base_dir.join(inc);
                        if rel.is_file() {
                            inc_queue.push(rel);
                        }
                    }
                }
                for tok in line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
                    if let Some((phase, export)) = tok.split_once(SEP)
                        && !phase.is_empty()
                        && !export.is_empty()
                        && phase != own_phase
                        && phase != "observer"
                        && !phase.starts_with("rr_")
                        && !is_given(phase)
                        && staged(phase).is_none()
                    {
                        found_phases.push(phase.to_owned());
                    }
                }
            }
        };
        while let Some(name) = queue.pop_front() {
            let Some(path) = locate(&name, dir) else { continue };
            if name != SOURCES
                && let Ok(raw) = std::fs::read_to_string(&path)
            {
                let mut found_phases = Vec::new();
                let mut inc_queue = Vec::new();
                let parent = path.parent().unwrap_or(&lib_root);
                scan_text(&raw, &name, parent, &mut found_phases, &mut inc_queue);
                while let Some(inc_path) = inc_queue.pop() {
                    if seen_includes.insert(inc_path.clone())
                        && let Ok(inc_text) = std::fs::read_to_string(&inc_path)
                    {
                        let p = inc_path.parent().unwrap_or(&lib_root);
                        scan_text(&inc_text, &name, p, &mut found_phases, &mut inc_queue);
                    }
                }
                for p in found_phases {
                    if !seen_phases.contains(&p) && locate(&p, dir).is_some() && seen_phases.insert(p.clone()) {
                        queue.push_back(p);
                    }
                }
            }
            discovered.push((name, path));
        }
        if !discovered.is_empty() {
            let path_refs: Vec<&Path> = discovered.iter().map(|(_, p)| p.as_path()).collect();
            if let Ok(texts) = crate::code_rule_dsl::logic::settings::program_texts(&path_refs) {
                let mut to_lower: Vec<String> = Vec::with_capacity(texts.len());
                for ((name, _), src) in discovered.into_iter().zip(texts) {
                    to_lower.push(src.clone());
                    pre_sources.insert(name, src);
                }
                if to_lower.len() > 1 {
                    let carry = crate::code_rule_dsl::logic::run_state::Carry::here();
                    crate::code_rule_dsl::logic::profile::on_cores(|| {
                        to_lower.par_iter()
                            .carried()
                            .for_each(|src| {
                                let _in = carry.enter();
                                let _ = lowered_entry(src);
                            });
                    });
                }
            }
        }
        Ok(())
    };
    let top_names: Vec<&str> = top.keys().map(String::as_str).collect();
    prelower(&top_names, &nodes, &mut pre_sources)?;
    for (name, reads) in &top {
        want(prog, shape.made.contains("load"), name, reads, dir, &pre_sources, &mut nodes, &mut todo)?;
    }
    while let Some(name) = todo.pop() {
        let node = &nodes[&name];
        let made: Vec<String> = node.wanted().into_iter().chain(node.declared.rounds.iter().cloned()).collect::<BTreeSet<String>>().into_iter().collect();
        // Its exports are its outputs: the program read, given them (decision 0249), not its text with an `.output`
        // after it read again. A phase naming no language runs in its reader's (as phase 1 does).
        let handed = {
            use crate::code_rule_dsl::logic::program_image::fields::FieldsMut;
            let mut b = crate::code_rule_dsl::logic::program_image::Builder::on(&node.program);
            if let Some(language) = &node.language {
                let mut settings = ProgramFields::settings(&*node.program);
                settings.push(language.clone());
                b.fields().set_field(crate::code_rule_dsl::logic::program_facts::Field::Settings(&settings));
            }
            for e in &made {
                b.fields().add_output(node.declared.relation(e));
            }
            b.finish().map_err(Error::Plan)?.0
        };
        let shape = crate::code_rule_dsl::logic::program_image::manager::analysis::<super::shape::Shape>(&handed).unwrap_or_else(|_| std::sync::Arc::new(super::shape::Shape::of(&handed)));
        let ups = wanted_in(&*handed, &shape, dir)?;
        let up_names: Vec<&str> = ups.keys().filter(|u| !is_given(u)).map(String::as_str).collect();
        prelower(&up_names, &nodes, &mut pre_sources)?;
        for (up, reads) in &ups {
            if !is_given(up) {
                want(&*handed, shape.made.contains("load"), up, reads, dir, &pre_sources, &mut nodes, &mut todo)?;
            }
        }
        let node = nodes.get_mut(&name).expect("planned");
        node.handed = handed;
        node.ups = ups;
    }
    // Each after the phases it reads: depth first from the reader's, by name.
    fn visit(name: &str, nodes: &BTreeMap<String, Planned>, path: &mut Vec<String>, done: &mut BTreeSet<String>, order: &mut Vec<String>) -> Result<()> {
        if name == SOURCES || done.contains(name) || !nodes.contains_key(name) {
            return Ok(());
        }
        if path.iter().any(|n| n == name) {
            return Err(Error::Plan(format!("phases read each other: {} -> {name}", path.join(" -> "))));
        }
        path.push(name.to_owned());
        for up in nodes[name].ups.keys() {
            visit(up, nodes, path, done, order)?;
        }
        path.pop();
        done.insert(name.to_owned());
        order.push(name.to_owned());
        Ok(())
    }
    let (mut order, mut done) = (Vec::new(), BTreeSet::new());
    for name in top.keys() {
        visit(name, &nodes, &mut Vec::new(), &mut done, &mut order)?;
    }
    let mut nodes = nodes;
    let nodes = order.iter().map(|n| std::sync::Arc::new(nodes.remove(n).expect("planned"))).collect();
    Ok(Plan { top, nodes })
}

/// A phase's run: its exports' rows (and block-resident exports), and the run as its reader's report lists it.
struct Ran {
    rows: BTreeMap<String, Vec<Vec<Value>>>,
    blocks: super::memo::BlockFacts,
    run: PhaseRun,
}

/// What a stage's run held for the programs that read its exports (decision 0734, `calls::Shared`).
#[derive(Default)]
pub struct SharedInner {
    /// Those the stage's run held: per file, with a location column, in its file-local part; each with its columns
    /// there, which the stage's preparation may have narrowed under the relation's name.
    pub held: BTreeMap<String, Option<Vec<(String, String)>>>,
    /// Whether the stage's run has begun: a run of the stage's phase after it (one nested in it) is not the stage's.
    pub started: bool,
    /// The stage's memo program, whose entries the program's chunks read; set only where the stage's run was memoised.
    pub plan: Option<crate::code_rule_dsl::logic::plan::corpus::memo::Program>,
    /// Whether each of the stage's chunks wrote its files' entries (or read them from the memo): a chunk's rows not
    /// attributable to its files left none, and the program then derives every relation itself.
    pub complete: bool,
    /// Why the stage's run left the program a relation it cannot take: its run not memoised, or a chunk's rows not
    /// attributable to its files (that chunk's `memo_why`). The program's run fails on any (decision 0734).
    pub why: std::collections::BTreeSet<String>,
    /// The stage's run's `ast` matchers, by their patterns: one the program runs too is matched twice.
    pub matchers: std::collections::BTreeSet<String>,
}

/// Each stage's `SharedInner` by its name, for the whole run (bound beside the run's stages made once, `phases`'s
/// `StageMemo`): a stage two phases' programs both cut is run once, by the first to reach it, and the other's chunks
/// read the entries that run left. Each program bound its own record before: the second's stayed empty, and it
/// derived every relation again while the stage's run still held them all (the data layer's `staged_5422c9467f01`,
/// 206 relations held, none read).
#[derive(Clone, Default)]
pub struct SharedInners(pub Option<std::sync::Arc<parking_lot::Mutex<HashMap<String, std::sync::Arc<parking_lot::Mutex<SharedInner>>>>>>);

impl SharedInners {
    /// Stage `name`'s record: the run's, or a new one where no run is bound.
    pub fn of(name: &str) -> std::sync::Arc<parking_lot::Mutex<SharedInner>> {
        match crate::code_rule_dsl::logic::profile::bound::<SharedInners>().0 {
            Some(all) => all.lock().entry(name.to_owned()).or_default().clone(),
            None => Default::default(),
        }
    }
}

/// A run's stages' exports, by stage, once each (decision 0733): a stage read by another stage's own run (layered
/// stages: `facts` in that run plans the stages its program reads again, a stage never being given) takes the rows its
/// run left, or waits for the run of it under way. Run again, the 50-file data layer's first stage made its rows twice
/// (61 G of 809 G instructions, profiled). A stage's name is its program's hash, and its exports are over the run's
/// documents, the same whoever asks: rows made for a superset of the exports asked serve the ask.
#[derive(Clone, Default)]
struct StageMemo(Option<std::sync::Arc<parking_lot::Mutex<HashMap<String, StageSlot>>>>);

enum StageSlot {
    UnderWay,
    Done(BTreeSet<String>, std::sync::Arc<BTreeMap<String, Vec<Vec<Value>>>>, std::sync::Arc<super::memo::BlockFacts>),
}

/// Each stage's evaluations in the runs under way, by stage, when bound (a test's count; unbound, nothing is kept): a
/// stage's rows taken from `StageMemo` are no evaluation.
#[derive(Clone, Default)]
pub struct StagesEvaluated(pub Option<std::sync::Arc<parking_lot::Mutex<BTreeMap<String, usize>>>>);

/// Clears a stage's `UnderWay` slot if its run fails, so a reader waiting for it runs it itself.
struct StageUnderWay<'a>(&'a parking_lot::Mutex<HashMap<String, StageSlot>>, &'a str, bool);
impl Drop for StageUnderWay<'_> {
    fn drop(&mut self) {
        if !self.2 {
            self.0.lock().remove(self.1);
        }
    }
}

/// Phase `node`'s own run, handed `upstream`, the facts it reads from the phases before it: its own program, its own
/// scratch, its exports written as its outputs; an asked phase's rounds until its asks stay as they were.
fn run_planned(node: &Planned, upstream: Facts, upstream_blocks: super::memo::BlockFacts, beside: Vec<String>, root: &Path, modes: &str, binding: Binding, chunk_nodes: usize, typing: &Typing, options: &serde_json::Value) -> Result<Ran> {
    let name = node.name.clone();
    let (handed, declared, keys) = (&node.handed, &node.declared, &node.keys);
    let wanted = node.wanted();
    let wanted_set: BTreeSet<String> = wanted.iter().cloned().collect();
    let rounds_of = declared.rounds.clone();
    // Within a batch (decision 0728), share non-staged phase runs across policies over the same documents and settings.
    let batch_keys: Option<([u8; 32], [u8; 32])> = (Batch::active() && staged(&name).is_none()).then(|| {
        use sha2::Digest as _;
        let mut h = sha2::Sha256::new();
        for part in [
            name.as_str(),
            node.src.as_str(),
            &format!("{:?}", node.language),
            &root.display().to_string(),
            modes,
            &format!("{binding:?}"),
            &chunk_nodes.to_string(),
            &format!("{typing:?}"),
            &options.to_string(),
        ] {
            h.update(part.as_bytes());
            h.update(b"\0");
        }
        let phase_key: [u8; 32] = h.finalize().into();
        let mut h = sha2::Sha256::new();
        h.update(phase_key);
        for (rel, rows) in &upstream {
            h.update(rel.as_bytes());
            h.update(b"\0");
            h.update(encode_rows(rows));
            h.update(b"\0");
        }
        if let Some(slot) = crate::code_rule_dsl::logic::profile::bound::<HeldPhaseOne>().0
            && let Some(one) = slot.lock().as_ref()
        {
            h.update(format!("{:?}\0{}\0{:?}\0{:?}", one.root, one.label, one.documents, one.libraries).as_bytes());
        }
        (h.finalize().into(), phase_key)
    });
    if let Some((run_key, _)) = &batch_keys
        && let Some(found) = Batch::get_phase(run_key, &wanted_set)
    {
        crate::code_rule_dsl::logic::profile::decision("a phase a batch's programs share (decision 0728)", || {
            format!("{name}: the batch's run with {} exports, taken again", found.exports.len())
        });
        let rows: BTreeMap<String, Vec<Vec<Value>>> = wanted.iter().filter_map(|e| found.rows.get(e).map(|r| (e.clone(), r.clone()))).collect();
        let exports: Vec<(String, usize)> = wanted.iter().map(|e| (e.clone(), rows.get(e).map_or(0, Vec::len))).collect();
        let reader_keys = node.read_as.iter().filter_map(|(rel, e)| keys.iter().find(|(k, _)| k == e).map(|(_, k)| (rel.clone(), k.clone()))).collect();
        let report = Report { plans: found.plans.into_iter().collect(), consulted: found.consulted, ..Report::default() };
        return Ok(Ran { rows, blocks: BTreeMap::new(), run: PhaseRun { name, report, exports, frame: None, rounds: Vec::new(), keys: reader_keys, beside, prepared_ahead: false } });
    }
    // A stage another run of this run made, or is making (`StageMemo`).
    let memo = crate::code_rule_dsl::logic::profile::bound::<StageMemo>().0.filter(|_| staged(&name).is_some() && rounds_of.is_empty());
    let mut claimed = None;
    if let Some(memo) = &memo {
        let hit = rerail_accel::exec::help_until_as("a stage's run under way for another reader", || {
            let mut slots = memo.lock();
            match slots.get(&name) {
                Some(StageSlot::UnderWay) => None,
                Some(StageSlot::Done(made, rows, blocks)) if wanted.iter().all(|e| made.contains(e)) => Some(Some((std::sync::Arc::clone(rows), std::sync::Arc::clone(blocks)))),
                _ => {
                    slots.insert(name.clone(), StageSlot::UnderWay);
                    Some(None)
                }
            }
        });
        match hit {
            Some((rows, blocks)) => {
                let rows: BTreeMap<String, Vec<Vec<Value>>> = wanted.iter().filter_map(|e| rows.get(e).map(|r| (e.clone(), r.clone()))).collect();
                let blocks: super::memo::BlockFacts = wanted.iter().filter_map(|e| blocks.get(e).map(|b| (e.clone(), b.clone()))).collect();
                let exports: Vec<(String, usize)> = wanted
                    .iter()
                    .map(|e| (e.clone(), blocks.get(e).map_or_else(|| rows.get(e).map_or(0, |v| v.len()), |b| b.row_count())))
                    .collect();
                let reader_keys = node.read_as.iter().filter_map(|(rel, e)| keys.iter().find(|(k, _)| k == e).map(|(_, k)| (rel.clone(), k.clone()))).collect();
                return Ok(Ran { rows, blocks, run: PhaseRun { name, report: Report::default(), exports, frame: None, rounds: Vec::new(), keys: reader_keys, beside, prepared_ahead: false } });
            }
            None => claimed = Some(StageUnderWay(memo, node.name.as_str(), false)),
        }
    }
    if staged(&name).is_some()
        && let Some(counts) = crate::code_rule_dsl::logic::profile::bound::<StagesEvaluated>().0
    {
        *counts.lock().entry(name.clone()).or_default() += 1;
    }
    let _running = Running::enter(&name)?;
    // Each rounds' export and the name a round reads its last rows under (`py_names__ask_in`).
    let own_reads: Vec<(String, String)> = rounds_of.iter().map(|r| (r.clone(), format!("{name}{SEP}{r}"))).collect();
    let run_exports: BTreeSet<String> = match &batch_keys {
        Some((run_key, phase_key)) => Batch::phase_exports(*phase_key, run_key, &wanted_set).into_iter().filter(|e| declared.exports.contains(e)).collect(),
        None => wanted_set.clone(),
    };
    let made: Vec<String> = run_exports.iter().cloned().chain(rounds_of.iter().cloned()).collect::<BTreeSet<String>>().into_iter().collect();
    let extra_handed;
    let handed = if run_exports.len() > wanted_set.len() {
        use crate::code_rule_dsl::logic::program_image::fields::FieldsMut;
        let mut b = crate::code_rule_dsl::logic::program_image::Builder::on(handed);
        for e in run_exports.difference(&wanted_set) {
            b.fields().add_output(declared.relation(e));
        }
        extra_handed = b.finish().map_err(Error::Plan)?.0;
        &extra_handed
    } else {
        handed
    };
    // Its own reads of the rounds' exports, keyed by a file's own path in its own run, as a reader's are.
    let own_keys: Vec<(String, crate::code_rule_dsl::logic::plan::phased::Keyed)> =
        own_reads.iter().filter_map(|(r, own)| keys.iter().find(|(e, _)| e == r).map(|(_, k)| (own.clone(), k.clone()))).collect();
    let kept_key = (!rounds_of.is_empty()).then(|| kept_asks_key(&name, &node.src, root));
    // Round 1 starts from the asks the last run over this root ended with: an edit that changes no ask takes one
    // round. A stale ask is made again from nothing (the rounds' exports are derived afresh each round), so where
    // it starts changes no answer.
    let kept_rows: Option<Vec<u8>> = kept_key.as_ref().and_then(|k| super::observe(|o| o.run_record(k))).map(|(_, rows)| rows);
    let mut asks: BTreeMap<String, Vec<Vec<Value>>> = untagged(kept_rows.as_deref().and_then(decode_rows).unwrap_or_default(), &rounds_of);
    let mut asks_blocks: super::memo::BlockFacts = BTreeMap::new();
    let mut rounds: Vec<Round> = Vec::new();
    let _measured = (!rounds_of.is_empty()).then(|| crate::code_rule_dsl::logic::profile::bind(RoundsMeasured(Some(Default::default()))));
    let _rounds_layer = (!rounds_of.is_empty()).then(|| crate::code_rule_dsl::logic::profile::bind(RoundsMemoLayer(Some(Default::default()))));
    // Zero-copy `BlockExport` handoff passes raw store atom IDs across phases and rounds, so it is only valid when
    // every phase shares the same persistent `reading_store()`. Without one (`RERAIL_TAPE_CACHE=off`), each phase
    // opens its own ephemeral/local store with an independent atom table, so exports must be decoded via `read_exports`.
    let block_handoff = super::keeps_store()
        && reading_store().is_some()
        && std::env::var("RERAIL_PHASE_BLOCK_HANDOFF").map_or(true, |v| v != "off");
    let mut block_wanted_all: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut block_wanted_rounds: BTreeMap<String, Vec<String>> = BTreeMap::new();
    if block_handoff {
        for export in &made {
            let internal = declared.relation(export).to_owned();
            block_wanted_all.entry(internal.clone()).or_default().push(export.clone());
            if rounds_of.contains(export) {
                block_wanted_rounds.entry(internal).or_default().push(export.clone());
            }
        }
    }
    let (report, rows, blocks) = loop {
        let cold_first_round = rounds.is_empty() && !rounds_of.is_empty() && kept_rows.is_none() && asks.values().all(Vec::is_empty);
        let mut down = upstream.clone();
        let mut down_blocks = upstream_blocks.clone();
        for (r, own) in &own_reads {
            if let Some(blk) = asks_blocks.get(r) {
                down.insert(own.clone(), Vec::new());
                down_blocks.insert(own.clone(), blk.clone());
            } else {
                down.insert(own.clone(), asks.get(r).cloned().unwrap_or_default());
            }
        }
        let _keys = (!own_keys.is_empty()).then(|| crate::code_rule_dsl::logic::plan::phased::bind_keys(own_keys.clone()));
        let _down = HandingDown::enter(&name, down, down_blocks);
        let _cold_r1 = cold_first_round.then(|| crate::code_rule_dsl::logic::profile::bind(ColdFirstRound(true)));
        let capture_map = if cold_first_round { &block_wanted_rounds } else { &block_wanted_all };
        let capture = (!capture_map.is_empty()).then(|| CapturingBlocks::enter(capture_map.clone()));
        let mut image = Vec::new();
        let report = {
            // The phase's own run, its jobs' spans under it (`profile::span_at`).
            let _s = crate::code_rule_dsl::logic::profile::span(|| format!("phase {name}: run"));
            super::run_read_handing(handed, None, root, Path::new(""), modes, binding, chunk_nodes, typing, options, Some(&mut image), super::FactPhase::of(node.entry.as_ref()))?
        };
        let captured_blocks = capture
            .map(|(_guard, inner)| {
                let mut b = std::mem::take(&mut *inner.captured.lock());
                let prior = inner.prior_layers.lock().clone();
                if !prior.is_empty()
                    && let Some(store) = reading_store()
                {
                    let layers_dir = super::frame::layers_dir(&store);
                    let atoms = store.atoms_handle();
                    for (export, block) in b.iter_mut() {
                        if !block.unchanged || !matches!(block.data, super::memo::BlockData::InRel(_)) {
                            continue;
                        }
                        let Some(prev) = prior.get(export) else { continue };
                        if prev.domains != super::frame::encode_domains(&block.domains) {
                            continue;
                        }
                        if prev.atoms_max > 0 && atoms.reads_in_place(i64::from(prev.atoms_max)).ok() != Some(true) {
                            continue;
                        }
                        if let Ok(existing) = crate::code_rule_dsl::facts::layer_source::LayerBlock::open(&layers_dir.join(&prev.file))
                            && existing.len() == block.row_count()
                            && existing.state_digest() == prev.state_digest
                            && existing.state_digest() == block.state_digest()
                        {
                            block.data = super::memo::BlockData::Layer(existing);
                        }
                    }
                }
                b
            })
            .unwrap_or_default();
        if rounds_of.is_empty() {
            let missing: Vec<String> = made.iter().filter(|e| !captured_blocks.contains_key(*e)).cloned().collect();
            let rows = if missing.is_empty() {
                BTreeMap::new()
            } else {
                let _s = crate::code_rule_dsl::logic::profile::span(|| format!("phase {name}: its exports read"));
                read_exports(&name, &*node.program, declared, &missing, &image)?
            };
            break (report, rows, captured_blocks);
        }
        // Check round convergence using `rounds_of` only (in O(1) via `BlockExport` `(row_count, state_digest)` when
        // captured, avoiding `read_exports` + `format!("{r:?}")` on non-round exports and intermediate rounds).
        let missing_rounds: Vec<String> = rounds_of.iter().filter(|r| !captured_blocks.contains_key(*r)).cloned().collect();
        let mut round_rows: BTreeMap<String, Vec<Vec<Value>>> = if missing_rounds.is_empty() {
            BTreeMap::new()
        } else {
            let _s = crate::code_rule_dsl::logic::profile::span(|| format!("phase {name}: its exports read"));
            read_exports(&name, &*node.program, declared, &missing_rounds, &image)?
        };
        let asks_count: usize = rounds_of
            .iter()
            .map(|r| captured_blocks.get(r).map_or_else(|| round_rows.get(r).map_or(0, Vec::len), |b| b.row_count()))
            .sum();
        rounds.push(Round { asks: asks_count, files: report.files, memo: report.memo, partial_rules: report.memo_partial_rules, constants_measured: report.constants_measured });
        let mut changed_rels: Vec<&String> = Vec::new();
        for r in &rounds_of {
            let same = if let Some(now_b) = captured_blocks.get(r) {
                if let Some(prev_b) = asks_blocks.get(r) {
                    prev_b.row_count() == now_b.row_count() && prev_b.state_digest() == now_b.state_digest()
                } else {
                    let prev_rows = asks.get(r).map_or(&[][..], Vec::as_slice);
                    if prev_rows.is_empty() {
                        now_b.row_count() == 0
                    } else if prev_rows.len() != now_b.row_count() {
                        false
                    } else if let Some(store) = reading_store() {
                        let decoded = now_b.to_values(&store.atoms_handle());
                        row_set(prev_rows) == row_set(&decoded)
                    } else {
                        false
                    }
                }
            } else {
                let prev_rows = asks.get(r).map_or(&[][..], Vec::as_slice);
                let now_rows = round_rows.get(r).map_or(&[][..], Vec::as_slice);
                row_set(prev_rows) == row_set(now_rows)
            };
            if !same {
                changed_rels.push(r);
            }
        }
        if changed_rels.is_empty() {
            // Converged: only now read any missing non-round exports from `image`.
            let missing_other: Vec<String> = made.iter().filter(|e| !captured_blocks.contains_key(*e) && !round_rows.contains_key(*e)).cloned().collect();
            if !missing_other.is_empty() {
                let _s = crate::code_rule_dsl::logic::profile::span(|| format!("phase {name}: its exports read"));
                round_rows.extend(read_exports(&name, &*node.program, declared, &missing_other, &image)?);
            }
            for r in &rounds_of {
                if let Some(b) = captured_blocks.get(r) {
                    asks_blocks.insert(r.clone(), b.clone());
                } else if let Some(rows) = round_rows.get(r) {
                    asks.insert(r.clone(), rows.clone());
                }
            }
            break (report, round_rows, captured_blocks);
        }
        if rounds.len() >= MAX_ROUNDS {
            let store_atoms = reading_store().map(|s| s.atoms_handle());
            let added = changed_rels
                .iter()
                .map(|r| {
                    let was = row_set(asks.get(*r).map_or(&[][..], Vec::as_slice));
                    let now_vec = captured_blocks
                        .get(*r)
                        .and_then(|b| store_atoms.as_ref().map(|a| b.to_values(a)))
                        .or_else(|| round_rows.get(*r).cloned())
                        .unwrap_or_default();
                    let now = row_set(&now_vec);
                    let diff: Vec<String> = now.difference(&was).cloned().collect();
                    format!("{} asks of {r}, {:?}", diff.len(), diff.iter().take(8).collect::<Vec<_>>())
                })
                .collect::<Vec<_>>()
                .join("; ");
            return Err(Error::Plan(format!("phase {name}: its asks still grow after {MAX_ROUNDS} rounds (decision 0705): the last round added {added}; a rule that makes a new ask from an answer of its own never ends")));
        }
        for r in &rounds_of {
            if let Some(b) = captured_blocks.get(r) {
                asks_blocks.insert(r.clone(), b.clone());
                asks.remove(r);
            } else {
                asks_blocks.remove(r);
                asks.insert(r.clone(), round_rows.remove(r).unwrap_or_default());
            }
        }
    };
    // If Cold Round 1 unexpectedly converged with 0 asks, flush its in-memory CorpusMemoLayer to disk now.
    RoundsMemoLayer::flush_if_unconsumed();
    // Written only when the asks changed: a run that ends with the asks it started from writes nothing (`RERAIL_WARM`).
    if let Some(k) = &kept_key {
        let converged_unchanged = rounds.len() == 1 && kept_rows.is_some();
        if !converged_unchanged {
            if !asks_blocks.is_empty()
                && let Some(store) = reading_store()
            {
                let atoms = store.atoms_handle();
                for (r, b) in &asks_blocks {
                    asks.insert(r.clone(), b.to_values(&atoms));
                }
            }
            let was = untagged(kept_rows.as_deref().and_then(decode_rows).unwrap_or_default(), &rounds_of);
            let same = kept_rows.is_some() && rounds_of.iter().all(|r| row_set(was.get(r).map_or(&[][..], Vec::as_slice)) == row_set(asks.get(r).map_or(&[][..], Vec::as_slice)));
            if !same {
                super::observe(|o| o.put_run_record(k, &super::reuse::encode_lists::<&str>(&[]), &encode_rows(&tagged(&asks))));
            }
        }
    }
    let exports: Vec<(String, usize)> = wanted
        .iter()
        .map(|e| (e.clone(), blocks.get(e).map_or_else(|| rows.get(e).map_or(0, |v| v.len()), |b| b.row_count())))
        .collect();
    crate::code_rule_dsl::logic::profile::decision(&format!("phase {name}: handed on"), || {
        let all: usize = exports.iter().map(|(_, n)| n).sum();
        let each = exports.iter().map(|(e, n)| format!("{e} {n}")).collect::<Vec<_>>().join(", ");
        let rounds = rounds.iter().map(|r| format!("{} asks, {} of {} files built", r.asks, r.files.saturating_sub(r.memo.0), r.files)).collect::<Vec<_>>().join("; ");
        format!("{all} rows: {each}{}", if rounds.is_empty() { String::new() } else { format!("; rounds: {rounds}") })
    });
    // How its readers' relations are keyed in their memo: as the phase declares its exports.
    let reader_keys = node.read_as.iter().filter_map(|(rel, e)| keys.iter().find(|(k, _)| k == e).map(|(_, k)| (rel.clone(), k.clone()))).collect();
    let prepared_ahead = Ahead::taken(&name);
    if let Some((run_key, _)) = batch_keys {
        Batch::put_phase(run_key, SharedPhaseRun {
            exports: run_exports,
            rows: std::sync::Arc::new(rows.clone()),
            plans: report.plans.to_vec(),
            consulted: report.consulted.clone(),
        });
    }
    if let (Some(memo), Some(mut c)) = (&memo, claimed) {
        memo.lock().insert(name.clone(), StageSlot::Done(wanted.iter().cloned().collect(), std::sync::Arc::new(rows.clone()), std::sync::Arc::new(blocks.clone())));
        c.2 = true;
    }
    Ok(Ran { rows, blocks, run: PhaseRun { name, report, exports, frame: None, rounds, keys: reader_keys, beside, prepared_ahead } })
}

/// Whether the run's phases that read none of each other run at once (`RERAIL_PHASES_AT_ONCE=off`: one at a time,
/// in the plan's order).
fn at_once() -> bool {
    crate::code_rule_dsl::logic::profile::var("RERAIL_PHASES_AT_ONCE").map_or(true, |v| v != "off")
}

/// The facts `prog` reads from earlier phases (`<phase>__<export>`), each phase run first in its own space, and the
/// phases' runs, in the order of the plan (each after the phases it reads).
///
/// The phases are planned first (`plan`): each once, for every export any of its readers reads. Each starts as soon
/// as the phases it reads have ended, and phases that read none of each other run at once (`py_names` beside
/// `struct`, `types` and `points_to`). One that starts while another runs, or beside another, runs on a thread of
/// its own, which waits for its chunks as the caller's would: nothing that waits for another long job may itself be
/// a job (decision 0100 §12). Meanwhile the caller runs the pool's jobs. A phase alone runs on the caller's thread.
pub fn facts(prog: &(impl ProgramFields + ?Sized), shape: &super::shape::Shape, root: &Path, modes: &str, binding: Binding, chunk_nodes: usize, typing: &Typing, options: &serde_json::Value) -> Result<(Facts, super::memo::BlockFacts, Vec<PhaseRun>)> {
    // A phase's own run: its upstream facts were worked out by the run that started it. Its own stages (decision
    // 0709, `stage`: a phase run once is staged as a program is) are not among them: each is cut from the phase's
    // program in its own run, and run here, its reads of the other phases taken from those facts.
    let handed = declared(prog).and_then(|me| {
        crate::code_rule_dsl::logic::profile::with_bound(|h: &HandedDown| {
            h.0.last()
                .filter(|(n, _, _)| *n == me.name)
                .map(|(_, f, b)| (Facts::clone(f), super::memo::BlockFacts::clone(b)))
        })
    });
    if let Some((f, b)) = &handed
        && !wanted_in(prog, shape, options.get("phase_dir").and_then(|v| v.as_str()).map(Path::new))?.keys().any(|n| staged(n).is_some())
    {
        return Ok((f.clone(), b.clone(), Vec::new()));
    }
    // A preparation ahead is handed no rows: a stage, which reads them, is run by the phase's own run; the preparation
    // takes what they hand it from their plan (`planned_ahead`).
    assert!(!Ahead::only(), "a phase prepared ahead runs no stage of its own: it takes their plan (`planned_ahead`)");
    // The constants' own run (`constants::derive`) reads no phase: its relations are made from no document, and a
    // phase's exports are the run's inputs, never a constant. Run under its options, a phase would be a constants
    // run itself, writing none of its exports.
    if options.get(super::constants::OWN).is_some() {
        let (f, b) = handed.unwrap_or_default();
        return Ok((f, b, Vec::new()));
    }
    let dir = options.get("phase_dir").and_then(|v| v.as_str()).map(PathBuf::from);
    let plan = plan(prog, shape, dir.as_deref(), handed.as_ref().map(|(f, _)| f))?;
    facts_with_plan(plan, handed, root, modes, binding, chunk_nodes, typing, options)
}

#[allow(clippy::too_many_arguments)]
fn spawn_prepare_ahead(state: &std::sync::Arc<AheadState>, node: &std::sync::Arc<Planned>, root: &Path, modes: &str, binding: Binding, chunk_nodes: usize, typing: &Typing, options: &serde_json::Value) {
    {
        let mut slots = state.slots.lock();
        if slots.contains_key(&node.name) {
            return;
        }
        slots.insert(node.name.clone(), AheadSlot::UnderWay);
    }
    let mut down = Facts::new();
    for reads in node.ups.values() {
        for (rel, _) in reads {
            down.entry(rel.clone()).or_default();
        }
    }
    let node = std::sync::Arc::clone(node);
    let (root, modes, typing, options, state) = (root.to_owned(), modes.to_owned(), typing.clone(), options.clone(), std::sync::Arc::clone(state));
    let (carry, state_here) = (crate::code_rule_dsl::logic::profile::carry(), crate::code_rule_dsl::logic::run_state::Carry::here());
    let thread = format!("rerail-prepare {}", node.name);
    let name = node.name.clone();
    let job = {
        let (name, state) = (name.clone(), std::sync::Arc::clone(&state));
        move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _in = carry.enter("a phase prepared ahead");
                let _state = state_here.enter();
                // The run's work ahead of it: no store write here, the symbols it makes included
                // (`Atoms::due`); the store's writer appends them (decision 0104).
                crate::code_rule_dsl::logic::profile::ahead_of_the_run();
                prepare_planned(&node, down, &root, &modes, binding, chunk_nodes, &typing, &options)
            }));
            let mut slots = state.slots.lock();
            // A run that ended before its program was prepared, and why: its run stops on it (`take`).
            let failed = match r {
                Ok(Ok(())) => matches!(slots.get(&name), Some(AheadSlot::UnderWay)).then(|| "its preparation ahead ended before its program was prepared".to_owned()),
                Ok(Err(e)) => Some(format!("its preparation ahead failed: {e}")),
                Err(panic) => Some(format!("its preparation ahead panicked: {}", panic.downcast_ref::<String>().cloned().or_else(|| panic.downcast_ref::<&str>().map(|s| (*s).to_owned())).unwrap_or_default())),
            };
            if let Some(why) = failed {
                slots.insert(name.clone(), AheadSlot::Done(Err(why)));
            }
        }
    };
    if rerail_accel::exec::service(&thread, Some(rerail_accel::exec::POOL_STACK), job).is_err() {
        state.slots.lock().insert(name, AheadSlot::Done(Err("its preparation ahead's thread did not start".to_owned())));
    }
}

#[allow(clippy::too_many_arguments)]
fn facts_with_plan(plan: Plan, handed: Option<(Facts, super::memo::BlockFacts)>, root: &Path, modes: &str, binding: Binding, chunk_nodes: usize, typing: &Typing, options: &serde_json::Value) -> Result<(Facts, super::memo::BlockFacts, Vec<PhaseRun>)> {
    // The run's stages made once (`StageMemo`): bound by the run's own `facts`, read by every phase's run under it.
    let _memo = crate::code_rule_dsl::logic::profile::bound::<StageMemo>().0.is_none().then(|| crate::code_rule_dsl::logic::profile::bind(StageMemo(Some(Default::default()))));
    // And what each stage's run held for the programs that read it (decision 0734), as long.
    let _held = crate::code_rule_dsl::logic::profile::bound::<SharedInners>().0.is_none().then(|| crate::code_rule_dsl::logic::profile::bind(SharedInners(Some(Default::default()))));
    // Phase 1's exports, handed on as it left them. A run that did not run it (given its files, or with
    // `RERAIL_SOURCES_PHASE=off`) reads none.
    let one = crate::code_rule_dsl::logic::profile::with_bound(|p: &HeldPhaseOne| {
        p.0.as_ref().and_then(|slot| slot.lock().as_ref().map(|o| o.rows.clone()))
    })
    .unwrap_or_default();
    let n = plan.nodes.len();
    let index: HashMap<&str, usize> = plan.nodes.iter().enumerate().map(|(i, p)| (p.name.as_str(), i)).collect();
    // The facts a phase reads from the ones before it, from their exports' rows (or block exports).
    let upstream = |i: usize, ran: &[Option<Ran>]| -> (Facts, super::memo::BlockFacts) {
        let mut down = Facts::new();
        let mut down_blocks = super::memo::BlockFacts::new();
        let _s = crate::code_rule_dsl::logic::profile::span(|| format!("phase {}: handed on", plan.nodes[i].name));
        for (up, reads) in &plan.nodes[i].ups {
            match index.get(up.as_str()) {
                Some(&u) => {
                    let r = ran[u].as_ref().expect("a phase starts once those it reads have ended");
                    hand_on(reads, &r.rows, &r.blocks, &mut down, &mut down_blocks);
                }
                None if up == SOURCES => hand_on(reads, &one, &BTreeMap::new(), &mut down, &mut down_blocks),
                // A stage's read of a phase its program's own run was handed: those facts, under the same relations.
                None => {
                    let (given, given_blocks) = handed.as_ref().expect("only a phase's own run plans phases it was handed");
                    for (rel, _) in reads {
                        if let Some(b) = given_blocks.get(rel) {
                            down_blocks.insert(rel.clone(), b.clone());
                            down.entry(rel.clone()).or_default();
                        } else {
                            down.entry(rel.clone()).or_default().extend(given.get(rel).into_iter().flatten().cloned());
                        }
                    }
                }
            }
        }
        (down, down_blocks)
    };
    let ready = |i: usize, ran: &[Option<Ran>]| plan.nodes[i].ups.keys().all(|u| index.get(u.as_str()).is_none_or(|&u| ran[u].is_some()));
    let mut ran: Vec<Option<Ran>> = (0..n).map(|_| None).collect();
    // Each phase that waits for another prepared ahead, on a thread of its own, as the phases start (decision 0734):
    // only the run's own phases (a phase's own run plans its stages alone, which read rows). Inside a batch, a
    // non-staged phase may hit `Batch::get_phase` or widen its `handed` exports via `Batch::phase_exports`, which
    // changes its `prepared_key`, so it is prepared on demand in `run_planned` instead.
    let can_ahead = |i: usize, ran: &[Option<Ran>]| !ready(i, ran) && !(Batch::active() && staged(&plan.nodes[i].name).is_none());
    let ahead: Option<std::sync::Arc<AheadState>> = (handed.is_none() && prepare_ahead() && (0..n).any(|i| can_ahead(i, &ran))).then(Default::default);
    let _ahead_bound = ahead.as_ref().map(|s| crate::code_rule_dsl::logic::profile::bind(Ahead(Some(std::sync::Arc::clone(s)))));
    let _ahead_join = ahead.as_ref().map(|s| AheadJoin(std::sync::Arc::clone(s)));
    if let Some(state) = &ahead {
        for i in (0..n).filter(|&i| can_ahead(i, &ran)) {
            spawn_prepare_ahead(state, &plan.nodes[i], root, modes, binding, chunk_nodes, typing, options);
        }
    }
    let mut started = vec![false; n];
    // What each phase on a thread of its own left, for the caller's wait.
    type Slot = std::sync::Arc<parking_lot::Mutex<Vec<(usize, std::thread::Result<Result<Ran>>)>>>;
    let slot: Slot = Default::default();
    let mut running = 0usize;
    let together = at_once();
    while ran.iter().any(Option::is_none) {
        let mut can: Vec<usize> = (0..n).filter(|&i| !started[i] && ready(i, &ran)).collect();
        if !together && running == 0 {
            can.truncate(1);
        } else if !together {
            can.clear();
        }
        // Alone: on this thread, as a run of one phase at a time is.
        if can.len() == 1 && running == 0 {
            let i = can[0];
            started[i] = true;
            let (down, down_blocks) = upstream(i, &ran);
            ran[i] = Some(run_planned(&plan.nodes[i], down, down_blocks, Vec::new(), root, modes, binding, chunk_nodes, typing, options)?);
            continue;
        }
        let under_way: Vec<usize> = (0..n).filter(|&i| started[i] && ran[i].is_none()).collect();
        for &i in &can {
            started[i] = true;
            running += 1;
            let (down, down_blocks) = upstream(i, &ran);
            let beside: Vec<String> = under_way.iter().chain(&can).filter(|&&j| j != i).map(|&j| plan.nodes[j].name.clone()).collect();
            let node = std::sync::Arc::clone(&plan.nodes[i]);
            let (root, modes, typing, options, left) = (root.to_owned(), modes.to_owned(), typing.clone(), options.clone(), std::sync::Arc::clone(&slot));
            // The run's context (`run_state::Carry`, decision 0442: its store, the planner's and setfix's parts) and
            // the profile's: without the first, a test's phase beside another ran on the process's store, not the
            // test's.
            let (carry, state_here) = (crate::code_rule_dsl::logic::profile::carry(), crate::code_rule_dsl::logic::run_state::Carry::here());
            let thread = format!("rerail-phase {}", node.name);
            let started_thread = rerail_accel::exec::service(&thread, Some(rerail_accel::exec::POOL_STACK), move || {
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let _in = carry.enter("a phase beside another");
                    let _state = state_here.enter();
                    run_planned(&node, down, down_blocks, beside, &root, &modes, binding, chunk_nodes, &typing, &options)
                }));
                left.lock().push((i, r));
            });
            if let Err(e) = started_thread {
                slot.lock().push((i, Ok(Err(Error::Plan(format!("cannot start the thread of phase {}: {e}", plan.nodes[i].name))))));
            }
        }
        if running > 0 {
            let (i, r) = rerail_accel::exec::help_until_as("the phases beside each other", || slot.lock().pop());
            running -= 1;
            match r {
                Ok(Ok(done)) => ran[i] = Some(done),
                // The others end before this returns: each holds the run's context, and ends inside it.
                Ok(Err(e)) => {
                    rerail_accel::exec::help_until_as("the phases beside each other: the others' end", || (slot.lock().len() == running).then_some(()));
                    return Err(e);
                }
                Err(panic) => {
                    rerail_accel::exec::help_until_as("the phases beside each other: the others' end", || (slot.lock().len() == running).then_some(()));
                    std::panic::resume_unwind(panic);
                }
            }
        } else if ran.iter().any(Option::is_none) {
            unreachable!("a phase planned that none of the others lets start: the plan's order puts each after those it reads");
        }
    }
    let (mut facts, mut blocks) = handed.unwrap_or_default();
    for (name, reads) in &plan.top {
        match index.get(name.as_str()) {
            Some(&i) => {
                let r = ran[i].as_ref().expect("ran");
                hand_on(reads, &r.rows, &r.blocks, &mut facts, &mut blocks);
            }
            None => hand_on(reads, &one, &BTreeMap::new(), &mut facts, &mut blocks),
        }
    }
    let runs = ran.into_iter().map(|r| r.expect("ran").run).collect();
    Ok((facts, blocks, runs))
}

/// The phases' programs read on a thread of their own (`read_ahead`), until dropped: the drop waits for the read.
pub struct ReadAhead(std::sync::Arc<std::sync::atomic::AtomicBool>);

/// The programs of the phases `prog` reads, and of those they read, lowered on a thread of their own (`plan`, its
/// result dropped): each is kept for the process (`lowered_entry`), so the run's plan of its phases (`start`, after
/// its stages are cut and phase 1 has run) reads them kept. Read there, each phase's program was a phase 0 run of its
/// own, one after another on the main thread: 1.2 s of the 50-file data layer's, nothing else running. Read beside the
/// stages' cut, which runs no waves; the run waits for it before phase 1: both are runs nested in the run, whose writes
/// stay queued to its end (`corpus::run_observed_within`), and phase 1's waves, reading entries the read's runs wrote
/// (the modules both lower), found them queued (`RERAIL_SQL_STRICT`'s "a read of a queued write"). `None` where
/// `start` would plan nothing: a phase's own run, a preparation ahead, the constants' run.
pub fn read_ahead(prog: &std::sync::Arc<Version>, shape: &std::sync::Arc<super::shape::Shape>, options: &serde_json::Value) -> Option<ReadAhead> {
    if declared(&**prog).is_some() || in_phase() || Ahead::only() || options.get(super::constants::OWN).is_some() {
        return None;
    }
    let done: std::sync::Arc<std::sync::atomic::AtomicBool> = Default::default();
    let (prog, shape, dir, flag) = (std::sync::Arc::clone(prog), std::sync::Arc::clone(shape), options.get("phase_dir").and_then(|v| v.as_str()).map(PathBuf::from), std::sync::Arc::clone(&done));
    let (carry, state_here) = (crate::code_rule_dsl::logic::profile::carry(), crate::code_rule_dsl::logic::run_state::Carry::here());
    let started = rerail_accel::exec::service("rerail-phases-read", Some(rerail_accel::exec::POOL_STACK), move || {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _in = carry.enter("the phases' programs, read ahead");
            let _state = state_here.enter();
            let _s = crate::code_rule_dsl::logic::profile::span(|| "the phases' programs, read ahead".into());
            let _ = plan(&*prog, &shape, dir.as_deref(), None);
        }));
        flag.store(true, std::sync::atomic::Ordering::Release);
    });
    if started.is_err() {
        done.store(true, std::sync::atomic::Ordering::Release);
    }
    Some(ReadAhead(done))
}

impl Drop for ReadAhead {
    fn drop(&mut self) {
        rerail_accel::exec::help_until_as("the phases' programs, read ahead", || self.0.load(std::sync::atomic::Ordering::Acquire).then_some(()));
    }
}

impl Plan {
    /// What the plan's phases hand their reader, as its preparation reads it: the relations `facts` hands it (every
    /// read the plan names, rows or none: `hand_on`), and how each is keyed for its readers (`PhaseRun::keys`).
    fn read(&self) -> (BTreeSet<String>, Vec<(String, crate::code_rule_dsl::logic::plan::phased::Keyed)>) {
        let names = self.top.values().flatten().map(|(rel, _)| rel.clone()).collect();
        let keys = self.nodes.iter().flat_map(|n| n.read_as.iter().filter_map(|(rel, e)| n.keys.iter().find(|(k, _)| k == e).map(|(_, k)| (rel.clone(), k.clone())))).collect();
        (names, keys)
    }
}

/// In a phase's preparation ahead (`Ahead::only`), what `facts` will hand the phase's run, none of its stages (decision
/// 0709) run: the relations it was handed, its stages' exports and their keys (the plan's), as `start` gives the run's. A
/// preparation reads their names, never their rows, and is handed none: it refused a phase with stages of its own,
/// whose run then prepared its program after its upstream phases (`points_to`, and the data layer's chain of four
/// stages, each prepared on the run's critical path). `None` where `facts` plans nothing: no preparation ahead, a phase
/// with no stage of its own (handed its facts), or the constants' run.
#[allow(clippy::too_many_arguments)]
pub fn planned_ahead(prog: &Version, shape: &super::shape::Shape, root: &Path, modes: &str, binding: Binding, chunk_nodes: usize, typing: &Typing, options: &serde_json::Value) -> Result<Option<(BTreeSet<String>, Vec<(String, crate::code_rule_dsl::logic::plan::phased::Keyed)>)>> {
    if !Ahead::only() || options.get(super::constants::OWN).is_some() {
        return Ok(None);
    }
    let dir = options.get("phase_dir").and_then(|v| v.as_str()).map(PathBuf::from);
    let handed = declared(prog).and_then(|me| crate::code_rule_dsl::logic::profile::with_bound(|h: &HandedDown| h.0.last().filter(|(n, _, _)| *n == me.name).map(|(_, f, _)| Facts::clone(f))));
    if handed.is_some() && !wanted_in(prog, shape, dir.as_deref())?.keys().any(|n| staged(n).is_some()) {
        return Ok(None);
    }
    // What `facts` hands its run: the relations the phase was handed, and its stages' exports over them.
    let plan = plan(prog, shape, dir.as_deref(), handed.as_ref())?;
    // Prepare the phase's inner cut stages ahead too, while upstream phases are still running, so they do not pay a
    // cold prepare + constants fold on the critical path once this phase starts.
    if prepare_ahead()
        && let Some(state) = crate::code_rule_dsl::logic::profile::bound::<Ahead>().0
    {
        for node in &plan.nodes {
            spawn_prepare_ahead(&state, node, root, modes, binding, chunk_nodes, typing, options);
        }
    }
    let (mut names, keys) = plan.read();
    names.extend(handed.into_iter().flat_map(|h| h.into_keys()));
    Ok(Some((names, keys)))
}

/// The run's phases under way on a thread of their own (`start`): what `facts` returns, taken by `wait`.
pub struct UnderWay(std::sync::Arc<parking_lot::Mutex<Option<std::thread::Result<Result<(Facts, super::memo::BlockFacts, Vec<PhaseRun>)>>>>>);

/// What `start` hands the run while its phases run: the relations `facts` will hand it (every planned read, with rows
/// or none), and how each is keyed for its readers (`PhaseRun::keys`).
pub type Started = (UnderWay, BTreeSet<String>, Vec<(String, crate::code_rule_dsl::logic::plan::phased::Keyed)>);

/// The run's own phases (`facts`) started on a thread of their own, so the run prepares its program while they run
/// (decision 0738, for the run's program as for a phase's): its preparation reads their exports' names and how they
/// are keyed, both the plan's, never their rows. `None` where `facts` takes no thread: a phase's own run (handed its
/// facts), a preparation ahead, the constants' run, or a program that reads no phase.
#[allow(clippy::too_many_arguments)]
pub fn start(prog: &std::sync::Arc<Version>, shape: &std::sync::Arc<super::shape::Shape>, root: &Path, modes: &str, binding: Binding, chunk_nodes: usize, typing: &Typing, options: &serde_json::Value) -> Result<Option<Started>> {
    if declared(&**prog).is_some() || in_phase() || Ahead::only() || options.get(super::constants::OWN).is_some() {
        return Ok(None);
    }
    let dir = options.get("phase_dir").and_then(|v| v.as_str()).map(PathBuf::from);
    let plan = plan(&**prog, shape, dir.as_deref(), None)?;
    if plan.nodes.is_empty() {
        return Ok(None);
    }
    let (names, keys) = plan.read();
    let slot: std::sync::Arc<parking_lot::Mutex<Option<_>>> = Default::default();
    let (root, modes, typing, options, left) = (root.to_owned(), modes.to_owned(), typing.clone(), options.clone(), std::sync::Arc::clone(&slot));
    let (carry, state_here) = (crate::code_rule_dsl::logic::profile::carry(), crate::code_rule_dsl::logic::run_state::Carry::here());
    let started = rerail_accel::exec::service("rerail-phases", Some(rerail_accel::exec::POOL_STACK), move || {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _in = carry.enter("the run's phases, beside its preparation");
            let _state = state_here.enter();
            facts_with_plan(plan, None, &root, &modes, binding, chunk_nodes, &typing, &options)
        }));
        *left.lock() = Some(r);
    });
    if let Err(e) = started {
        *slot.lock() = Some(Ok(Err(Error::Plan(format!("cannot start the thread of the run's phases: {e}")))));
    }
    Ok(Some((UnderWay(slot), names, keys)))
}

impl UnderWay {
    /// The phases' facts, block exports and runs, once they have run (the caller runs the pool's jobs meanwhile).
    pub fn wait(self) -> Result<(Facts, super::memo::BlockFacts, Vec<PhaseRun>)> {
        let r = rerail_accel::exec::help_until_as("the run's phases, beside its preparation", || self.0.lock().take());
        match r {
            Ok(r) => r,
            Err(panic) => std::panic::resume_unwind(panic),
        }
    }
}

impl Drop for UnderWay {
    /// A run that ends before it waits (an error of its own) waits for its phases all the same: they run in its
    /// context, and end inside it.
    fn drop(&mut self) {
        if std::sync::Arc::strong_count(&self.0) > 1 {
            rerail_accel::exec::help_until_as("the run's phases, beside its preparation: their end", || (std::sync::Arc::strong_count(&self.0) == 1).then_some(()));
        }
    }
}

/// Streaming SHA-256 digest of the facts handed down to the innermost phase under way on this thread, or `None`
/// outside a phase run (preserving the exact outer-run reuse key when nothing is handed down). Avoids formatting
/// tens of thousands of `sources__document` rows via `format!("{n}\0{f:?}")`.
pub(super) fn handed_down_digest() -> Option<[u8; 32]> {
    digest_handed_down(None)
}

/// Like [`handed_down_digest`], but limited to handed-down relations in `needed`. Returns `None` outside a phase
/// run or when none of the innermost phase's handed-down relations are in `needed`, so constants that do not read
/// handed-down facts keep their cache key across unrelated upstream changes and `prepare_planned` ahead runs.
pub(super) fn handed_down_digest_of(needed: &BTreeSet<String>) -> Option<[u8; 32]> {
    digest_handed_down(Some(needed))
}

fn digest_handed_down(needed: Option<&BTreeSet<String>>) -> Option<[u8; 32]> {
    use sha2::Digest as _;
    crate::code_rule_dsl::logic::profile::with_bound(|h: &HandedDown| {
        let (name, facts, blocks) = h.0.last()?;
        let rels: BTreeSet<&str> = facts.keys().chain(blocks.keys()).map(String::as_str).filter(|r| needed.is_none_or(|n| n.contains(*r))).collect();
        if needed.is_some() && rels.is_empty() {
            return None;
        }
        let mut hasher = sha2::Sha256::new();
        // v3: hash every handed-down relation with the same order-independent row digest whether it arrives as
        // `Vec<Vec<Value>>` (`rel_rows_digest`) or as a zero-copy `BlockExport` (`block_rows_digest`), so Cold
        // Round 2 (`asks_blocks`) and Warm Round 1 (persisted `asks` rows) share the same run-frame key and reuse
        // prior phase-export `.blk` layers without rewriting them.
        hasher.update(b"rerail.handed-down/v3\0");
        hasher.update(name.as_bytes());
        hasher.update([0]);
        let store = (!blocks.is_empty()).then(reading_store).flatten();
        let atoms = store.as_ref().map(|s| s.atoms_handle());
        for rel in rels {
            if let Some(block) = blocks.get(rel) {
                if let Some(a) = &atoms {
                    hasher.update(b"r");
                    hasher.update((rel.len() as u64).to_le_bytes());
                    hasher.update(rel.as_bytes());
                    hasher.update(super::memo::block_rows_digest(block, a));
                } else {
                    hasher.update(b"k");
                    hasher.update((rel.len() as u64).to_le_bytes());
                    hasher.update(rel.as_bytes());
                    hasher.update((block.row_count() as u64).to_le_bytes());
                }
            } else if let Some(rows) = facts.get(rel) {
                hasher.update(b"r");
                hasher.update((rel.len() as u64).to_le_bytes());
                hasher.update(rel.as_bytes());
                hasher.update(super::memo::rel_rows_digest(rows));
            }
        }
        Some(hasher.finalize().into())
    })
}

/// Content already observed for source requests, available before the request waves start.
pub fn observed_source_digests() -> Vec<[u8; 32]> {
    crate::code_rule_dsl::logic::profile::with_bound(|handed: &HandedDown| {
        handed.0.last().and_then(|(_, facts, _)| facts.get("observer__source_file"))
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
        let Some((_, facts, _)) = handed.0.last() else { return Vec::new() };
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
        return Ok((one, PhaseRun { name: NAME.to_owned(), report: Report::default(), exports, frame: None, rounds: Vec::new(), keys: Vec::new(), beside: Vec::new(), prepared_ahead: false }));
    }
    // The phase's identity across processes (`frame`): keyed by the workspace's file list `(p, m, g)` (without
    // content digests `c`) so single-file content edits still locate the previous frame and can be patched
    // incrementally when imports did not change. Exact content digests are verified against `kept.reads` / `document`
    // before reusing or patching the frame.
    let identity: [u8; 32] = {
        use sha2::Digest as _;
        let mut hash = sha2::Sha256::new();
        hash.update(b"rerail.phase-frame/v2\0");
        hash.update(crate::code_rule_dsl::build_ids::engine().as_bytes());
        for part in [src.as_str(), label, &root.display().to_string(), modes, &format!("{binding:?}"), &chunk_nodes.to_string(), &format!("{typing:?}"), &options.to_string()] {
            hash.update(part.as_bytes());
            hash.update(b"\0");
        }
        for (p, m, g, _) in files {
            for part in [p, m, g] {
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
    if let Some(kept) = store.as_deref().and_then(|store| { let _s = crate::code_rule_dsl::logic::profile::span(|| "phase 1's frame, read".into()); super::frame::get_meta(store, &identity) }) {
        let _s = crate::code_rule_dsl::logic::profile::span(|| "phase 1's frame, its reads checked".into());
        let summary = super::Summary::decode(&kept.summary);
        let changes = match summary {
            Some(summary) => super::base::changes_of_with_loads(&[], &[], Some(&handed), root, typing, &options, &kept.reads, Some(summary))?,
            None => None,
        };
        if let Some(changed_from_reads) = changes {
            // Normalize canonical absolute `"doc"` paths recorded by `sources.rerail` back to workspace-relative paths.
            let root_prefix: Option<String> = (!crate::git_workspace::snapshot::contains(root))
                .then(|| std::fs::canonicalize(root).ok().map(|p| {
                    let mut s = super::slashed(&p);
                    if !s.ends_with('/') { s.push('/'); }
                    s
                }))
                .flatten();
            fn strip_root<'a>(prefix: Option<&str>, p: &'a str) -> &'a str {
                prefix.and_then(|pre| p.strip_prefix(pre)).unwrap_or(p)
            }
            let new_by_path: rustc_hash::FxHashMap<&str, &str> = files.iter().map(|(p, _, _, c)| (p.as_str(), c.as_str())).collect();
            let mut old_by_rel: rustc_hash::FxHashMap<&str, String> = rustc_hash::FxHashMap::default();
            for (k, p, d) in &kept.reads {
                if (k == "doc" || k == "load") && !d.is_empty() {
                    old_by_rel.insert(strip_root(root_prefix.as_deref(), p), d.clone());
                }
            }
            let mut non_workspace_changed = false;
            let mut changed_rel: BTreeSet<&str> = BTreeSet::new();
            for path in &changed_from_reads {
                let rel = strip_root(root_prefix.as_deref(), path);
                if new_by_path.contains_key(rel) {
                    changed_rel.insert(rel);
                } else {
                    non_workspace_changed = true;
                    break;
                }
            }
            if !non_workspace_changed {
                let mut untracked: Vec<(&str, &str)> = Vec::new();
                for (p, _, _, c) in files {
                    match old_by_rel.get(p.as_str()) {
                        Some(old_c) if old_c == c => {}
                        Some(_) => { changed_rel.insert(p.as_str()); }
                        None => untracked.push((p.as_str(), c.as_str())),
                    }
                }
                let mut cached_rows: Option<BTreeMap<String, Vec<Vec<Value>>>> = None;
                let mut untracked_ok = true;
                if !untracked.is_empty() {
                    if let Some(image) = store.as_deref().and_then(|store| super::frame::get_image(store, &identity, kept.size)) {
                        let rows = read_exports(NAME, &*program, &declared, &declared.exports, &image)?;
                        let doc_old: rustc_hash::FxHashMap<&str, &str> = rows
                            .get("document")
                            .into_iter()
                            .flatten()
                            .filter_map(|row| match row.as_slice() {
                                [Value::Str(p), Value::Str(_), Value::Str(c)] => Some((p.as_str(), c.as_str())),
                                _ => None,
                            })
                            .collect();
                        for (p, new_c) in untracked {
                            match doc_old.get(p) {
                                Some(&old_c) if old_c == new_c => {}
                                Some(&old_c) => {
                                    old_by_rel.insert(p, old_c.to_owned());
                                    changed_rel.insert(p);
                                }
                                None => {
                                    untracked_ok = false;
                                    break;
                                }
                            }
                        }
                        cached_rows = Some(rows);
                    } else {
                        untracked_ok = false;
                    }
                }
                if untracked_ok && changed_rel.is_empty() && super::reuse::own_frame_manifests(root, &kept.plans)? {
                    let rows = match cached_rows {
                        Some(rows) => Some(rows),
                        None => store
                            .as_deref()
                            .and_then(|store| super::frame::get_image(store, &identity, kept.size))
                            .map(|image| read_exports(NAME, &*program, &declared, &declared.exports, &image))
                            .transpose()?,
                    };
                    if let Some(rows) = rows {
                        crate::code_rule_dsl::logic::profile::decision("phase 1 (sources.rerail)", || format!("kept: every one of its run's {} reads as it was, its exports taken, not run (t33 K4)", kept.reads.len()));
                        let (one, exports) = one_of_rows(root, label, files, &declared, rows);
                        let report = Report { consulted: kept.reads, plans: kept.plans, ..Report::default() };
                        return Ok((one, PhaseRun { name: NAME.to_owned(), report, exports, frame: Some((identity, None)), rounds: Vec::new(), keys: Vec::new(), beside: Vec::new(), prepared_ahead: false }));
                    }
                } else if untracked_ok {
                    let changed_vec: Vec<&str> = changed_rel.iter().copied().collect();
                    // Fast incremental patch for pure Python content edits: when only a small set of existing
                    // workspace Python files changed (no files added/removed, no rules/env/dir/library changes),
                    // verify via exact CST parse that every changed file's `import_statement` /
                    // `import_from_statement` set is identical (and error-free). If so, `library` and `source_library`
                    // are mathematically unchanged and only `document`'s content digests update.
                    if let Some(store_ref) = store.as_deref()
                        && let Some((one, run)) = try_patch_python_phase_one(
                            store_ref, root, root_prefix.as_deref(), label, files, &*program, &declared, identity, &kept, &changed_vec, &old_by_rel, cached_rows,
                        )?
                    {
                        crate::code_rule_dsl::logic::profile::decision("phase 1 (sources.rerail)", || {
                            format!("patched incrementally: {} Python file(s) changed with identical imports; library closure kept", changed_vec.len())
                        });
                        if let Some(k) = key {
                            Batch::put(k, (one.clone(), run.exports.clone()));
                        }
                        return Ok((one, run));
                    }
                    crate::code_rule_dsl::logic::profile::decision("phase 1 (sources.rerail)", || format!("its frame not taken: {} documents it read changed", changed_vec.len()));
                } else {
                    crate::code_rule_dsl::logic::profile::decision("phase 1 (sources.rerail)", || "its frame not taken: untracked workspace document changed".to_owned());
                }
            } else {
                crate::code_rule_dsl::logic::profile::decision("phase 1 (sources.rerail)", || "its frame not taken: a library or non-workspace document changed".to_owned());
            }
        } else {
            crate::code_rule_dsl::logic::profile::decision("phase 1 (sources.rerail)", || "its frame not taken: a read of its run changed".to_owned());
        }
    }
    // The observer's facts: stated, handed down as a phase's exports are (they are its inputs, not its program).
    // `observer__source_meta` carries (path, module, grammar) without content digests so `sources.rerail`'s request
    // cone keeps its `cone_rounds` frames across content edits (only `doc_key`/`document` read content digests).
    let stated: Vec<Vec<Value>> = files.iter().map(|(p, m, g, c)| vec![Value::Str(p.clone().into()), Value::Str(m.clone().into()), Value::Str(g.clone().into()), Value::Str(c.clone().into())]).collect();
    let meta: Vec<Vec<Value>> = files.iter().map(|(p, m, g, _)| vec![Value::Str(p.clone().into()), Value::Str(m.clone().into()), Value::Str(g.clone().into())]).collect();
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
        ("observer__source_meta".to_owned(), meta),
        ("observer__source_path".to_owned(), paths),
    ]), Default::default());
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
        .map(|summary| (identity, Some(super::frame::Frame { reads: report.consulted.clone(), plans: report.plans.clone(), summary, image: image.into(), layers: Vec::new(), then: None })));
    let (one, exports) = one_of_rows(root, label, files, &declared, rows);
    if let Some(k) = key {
        Batch::put(k, (one.clone(), exports.clone()));
    }
    Ok((one, PhaseRun { name: NAME.to_owned(), report, exports, frame, rounds: Vec::new(), keys: Vec::new(), beside: Vec::new(), prepared_ahead: false }))
}

/// Exact sorted set of `import_statement` and `import_from_statement` source slices in a Python file, parsed via
/// tree-sitter. Returns `None` if parsing fails or any `ERROR` node is present (falling back conservatively).
fn python_imports_of(text: &str) -> Option<Vec<String>> {
    let dialect = crate::code_rule_dsl::language::dialect_by_label("python")?;
    let tree = crate::code_rule_dsl::embed::Parse::tree_sitter(dialect, text)?;
    let mut out = Vec::new();
    let mut stack = vec![tree.root_node()];
    let bytes = text.as_bytes();
    while let Some(node) = stack.pop() {
        let kind = node.kind();
        if kind == "ERROR" {
            return None;
        }
        if kind == "import_statement" || kind == "import_from_statement" {
            out.push(node.utf8_text(bytes).ok()?.to_owned());
            continue;
        }
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            stack.push(child);
        }
    }
    out.sort();
    out.dedup();
    Some(out)
}

/// Attempts to incrementally patch phase 1 (`sources.rerail`) when `changes_of` found only content edits to a small
/// number of existing workspace Python files whose import statements did not change. Returns `Ok(None)` to fall back
/// to running `sources.rerail` normally whenever any precondition is not met.
#[allow(clippy::too_many_arguments)]
fn try_patch_python_phase_one(
    store: &crate::content_store::ContentStore,
    root: &Path,
    root_prefix: Option<&str>,
    label: &str,
    files: &[(String, String, String, String)],
    program: &(impl ProgramFields + ?Sized),
    declared: &Declared,
    identity: [u8; 32],
    kept: &super::frame::FrameMeta,
    changed: &[&str],
    old_by_rel: &rustc_hash::FxHashMap<&str, String>,
    cached_rows: Option<BTreeMap<String, Vec<Vec<Value>>>>,
) -> Result<Option<(PhaseOne, PhaseRun)>> {
    const NAME: &str = "sources";
    if label != "python" || changed.is_empty() || changed.len() > 32 {
        return Ok(None);
    }
    // Only pure-Python workspaces (no C/C++ translation units or headers whose `#include`s sources.rerail traces).
    if !files.iter().all(|(_, _, g, _)| g == "python") {
        return Ok(None);
    }
    let new_by_path: rustc_hash::FxHashMap<&str, &str> = files.iter().map(|(p, _, _, c)| (p.as_str(), c.as_str())).collect();
    let mut changed_new: rustc_hash::FxHashMap<&str, &str> = rustc_hash::FxHashMap::default();
    for &path in changed {
        let Some(&new_c) = new_by_path.get(path).filter(|c| !c.is_empty()) else {
            return Ok(None);
        };
        let Some(old_c) = old_by_rel.get(path) else {
            return Ok(None);
        };
        let Some(old_sha) = crate::content_store::observe::unhex(old_c) else {
            return Ok(None);
        };
        let Ok(Some(sid)) = store.source_by_hash(crate::content_store::HashKey::from_sha256_digest(old_sha)) else {
            return Ok(None);
        };
        let Ok(old_bytes) = store.get_source(sid) else {
            return Ok(None);
        };
        let Ok(old_text) = String::from_utf8(old_bytes) else {
            return Ok(None);
        };
        let Ok(new_bytes) = crate::git_workspace::snapshot::read(root.join(path)) else {
            return Ok(None);
        };
        let Ok(new_text) = String::from_utf8(new_bytes) else {
            return Ok(None);
        };
        let (Some(old_imp), Some(new_imp)) = (python_imports_of(&old_text), python_imports_of(&new_text)) else {
            return Ok(None);
        };
        if old_imp != new_imp {
            return Ok(None);
        }
        changed_new.insert(path, new_c);
    }
    let mut rows = match cached_rows {
        Some(rows) => rows,
        None => {
            let Some(kept_image) = super::frame::get_image(store, &identity, kept.size) else {
                return Ok(None);
            };
            read_exports(NAME, program, declared, &declared.exports, &kept_image)?
        }
    };
    // Patch `document(p, g, c)` for the changed files.
    let mut patched = 0usize;
    if let Some(doc_rows) = rows.get_mut("document") {
        for row in doc_rows.iter_mut() {
            if let [Value::Str(p), Value::Str(_), Value::Str(c)] = row.as_mut_slice()
                && let Some(&new_c) = changed_new.get(p.as_str())
            {
                *c = new_c.into();
                patched += 1;
            }
        }
    }
    if patched != changed_new.len() {
        return Ok(None);
    }
    // Rebuild the updated `sources` output image (`document`, `library`, `source_library` — all symbol columns).
    use crate::code_rule_dsl::logic::plan::output;
    let mut builder = output::Builder::new(0, false);
    for export in &declared.exports {
        let relation = declared.relation(export);
        let Some(declared_types) = program.columns_of(relation) else {
            return Ok(None);
        };
        let col_types: Vec<u8> = declared_types.iter().map(|_| output::col::TEXT).collect();
        let mut out_rows = output::Rows::new(col_types);
        if let Some(rel_rows) = rows.get(export) {
            let mut cells = Vec::with_capacity(declared_types.len());
            for row in rel_rows {
                cells.clear();
                for v in row {
                    match v {
                        Value::Str(s) => cells.push(output::Cell::Text(s.as_str())),
                        Value::Int(n) => cells.push(output::Cell::Int(*n)),
                        Value::Branded(_) => return Ok(None),
                    }
                }
                out_rows.push(&cells);
            }
        }
        builder.put(relation, &[&out_rows], &[]);
    }
    let new_image = builder.finish();
    let mut reads = kept.reads.clone();
    for (k, p, d) in &mut reads {
        if k == "doc" || k == "load" {
            let rel = root_prefix.and_then(|pre| p.strip_prefix(pre)).unwrap_or(p.as_str());
            if let Some(&new_c) = changed_new.get(rel) {
                *d = new_c.to_owned();
            }
        }
    }
    if !super::reuse::own_frame_manifests(root, &kept.plans)? {
        return Ok(None);
    }
    let new_frame = super::frame::Frame {
        reads: reads.clone(),
        plans: kept.plans.clone(),
        summary: kept.summary.clone(),
        image: new_image.into(),
        layers: Vec::new(),
        then: None,
    };
    let (one, exports) = one_of_rows(root, label, files, declared, rows);
    let report = Report { consulted: reads, plans: kept.plans.clone(), ..Report::default() };
    Ok(Some((
        one,
        PhaseRun {
            name: NAME.to_owned(),
            report,
            exports,
            frame: Some((identity, Some(new_frame))),
            rounds: Vec::new(),
            keys: Vec::new(),
            beside: Vec::new(),
            prepared_ahead: false,
        },
    )))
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
    (
        PhaseOne {
            root: root.to_path_buf(),
            label: label.to_owned(),
            documents,
            libraries,
            source_libraries,
            rows,
            digests: Default::default(),
            extra_digests: Default::default(),
            corpus_files: None,
            package_markers: Default::default(),
        },
        exports,
    )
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
    // Pre-validate relations and declared types up front, then decode (sharing repeated strings via per-export
    // `Name` interning, and decoding in parallel when multiple large exports are present).
    let mut specs: Vec<(&str, output::Relation<'_>, Vec<bool>)> = Vec::with_capacity(exports.len());
    let mut total_rows = 0usize;
    for export in exports {
        let relation = declared.relation(export);
        let rel = outputs.get(relation).ok_or_else(|| Error::Plan(format!("phase {name}: {export}: {relation} is not in its outputs ({:?})", outputs.names())))?;
        let declared_types = program.columns_of(relation).ok_or_else(|| Error::Plan(format!("phase {name}: {export}: {relation} is not declared")))?;
        let is_sym: Vec<bool> = declared_types.iter().map(|(_, t)| t == "symbol" || t == "sym").collect();
        if !(rel.width() == 0 && rel.is_empty()) && rel.width() != is_sym.len() {
            return Err(Error::Plan(format!("phase {name}: {export}: {} columns, not {}", rel.width(), is_sym.len())));
        }
        total_rows += rel.len();
        specs.push((export.as_str(), rel, is_sym));
    }
    let decode_one = |(export, rel, is_sym): (&str, output::Relation<'_>, Vec<bool>)| -> Result<(String, Vec<Vec<Value>>)> {
        if rel.width() == 0 && rel.is_empty() {
            return Ok((export.to_owned(), Vec::new()));
        }
        let mut interned: rustc_hash::FxHashMap<&str, crate::code_rule_dsl::logic::front::Name> = rustc_hash::FxHashMap::default();
        let mut read = Vec::with_capacity(rel.len());
        for row in rel.rows() {
            let mut values = Vec::with_capacity(is_sym.len());
            for (v, &sym) in row.values().zip(&is_sym) {
                let val = match (v, sym) {
                    (output::Value::Text(s), _) => {
                        let name = match interned.get(s) {
                            Some(n) => n.clone(),
                            None => {
                                let n = crate::code_rule_dsl::logic::front::Name::from(s);
                                interned.insert(s, n.clone());
                                n
                            }
                        };
                        Value::Str(name)
                    }
                    // A node path, as its text: the reader's binding makes its word again (`corpus::atoms_source`).
                    (v @ output::Value::Path { .. }, _) => Value::Str(v.to_string().into()),
                    (v, true) => return Err(Error::Plan(format!("phase {name}: {export}: a symbol column holds {v:?}"))),
                    (v, false) => v.int().map(Value::Int).ok_or_else(|| Error::Plan(format!("phase {name}: {export}: not a number: {v:?}")))?,
                };
                values.push(val);
            }
            read.push(values);
        }
        Ok((export.to_owned(), read))
    };
    let decoded: Vec<(String, Vec<Vec<Value>>)> = if specs.len() >= 2 && total_rows >= 4096 {
        use crate::code_rule_dsl::logic::profile::CarriedExt;
        use rayon::prelude::*;
        crate::code_rule_dsl::logic::profile::on_cores(|| specs.into_par_iter().carried().map(decode_one).collect::<Result<Vec<_>>>())?
    } else {
        specs.into_iter().map(decode_one).collect::<Result<Vec<_>>>()?
    };
    Ok(decoded.into_iter().collect())
}

/// The rows of the exports `reads` names, as the reader's relations' values.
/// Each read's relation is the export's rows, in place of any it held: a phase's own run starts from the facts its
/// run handed down (`facts`), which hold a stage's rows already where that run read the stage too, and the stage's
/// rows again (`StageMemo`'s) were added to them: every staged relation the nested run read held each row twice
/// (`staged_…__rf_named_fn` 138,214 rows of the stage's 69,107; `rf_method`'s probes of it gave 719,561 rows of 359,788).
fn hand_on(reads: &[(String, String)], rows: &BTreeMap<String, Vec<Vec<Value>>>, in_blocks: &super::memo::BlockFacts, facts: &mut Facts, blocks: &mut super::memo::BlockFacts) {
    for (rel, export) in reads {
        if let Some(b) = in_blocks.get(export) {
            blocks.insert(rel.clone(), b.clone());
            facts.insert(rel.clone(), Vec::new());
        } else {
            blocks.remove(rel);
            facts.insert(rel.clone(), rows.get(export).cloned().unwrap_or_default());
        }
    }
}

// Its tests run in the engine's test binary (its facade of this module mounts `tests.rs`): they read what the
// engine registers as it loads (the languages, their `.rerail` libraries).

#[cfg(test)]
mod export_tests {
    /// An export no part of the stage's run held is written of no columns (`Builder::put` of no parts) and read as no
    /// rows of its declared columns: whether a chunk hands one depends on how the run was cut, and a stage read it as a
    /// break of its width ("pkg_dev_only: 0 columns, not 2", the node pack, now and then).
    #[test]
    fn an_export_no_part_held_is_read_as_no_rows() {
        use crate::code_rule_dsl::logic::plan::output::{Builder, Rows};
        let program = crate::code_rule_dsl::logic::rr::parse_version(".decl e(a: number, b: symbol)\n.output e\ne(1, \"x\").\n").unwrap();
        let declared = super::Declared { name: "p".into(), exports: vec!["e".into()], relations: Default::default(), rounds: Vec::new(), keyed: Vec::new() };
        let mut none = Builder::new(0, false);
        none.put("e", &[], &[]);
        let rows = super::read_exports("p", &*program, &declared, &declared.exports, &none.finish()).unwrap();
        assert_eq!(rows.get("e").map(Vec::len), Some(0));
        // A width that is not the declaration's, with rows, is still refused.
        let mut one = Rows::new(vec![crate::code_rule_dsl::logic::plan::output::col::INT]);
        one.push(&[crate::code_rule_dsl::logic::plan::output::Cell::Int(1)]);
        let mut wrong = Builder::new(0, false);
        wrong.put("e", &[&one], &[]);
        assert!(super::read_exports("p", &*program, &declared, &declared.exports, &wrong.finish()).is_err());
    }
}

#[cfg(test)]
mod existence_reads_tests {
    /// A program `existence_reads` made is made no further: each existence relation's own rule is the read it stands
    /// for (`rr_any_named_1(x) :- named(_, x, _)`), not one to read through itself. Read so, a later layer's call
    /// (`stage`'s `again`) made a new version of the program every time, its rows the same, and split it whole again.
    #[test]
    fn a_program_of_existence_reads_is_read_as_it_is() {
        let text = ".decl def(f: node, x: symbol)\ndef(f, x) :- kind(f, \"class_definition\"), field(f, \"name\", i), text(i, x).\n.decl named(d: doc, x: symbol, p: symbol)\nnamed(d, x, p) :- def(f, x), docof(f, d), doc(d, p, _).\n.decl known(x: symbol)\nknown(x) :- named(_, x, _).\n.output known\n";
        let v = crate::code_rule_dsl::logic::rr::parse_version(text).unwrap();
        let projected = super::existence_reads(&v).unwrap().expect("`named(_, x, _)` leaves its document open");
        let heads: Vec<&str> = projected.rules().map(|r| projected.rel_name(r.head().rel())).collect();
        assert!(heads.iter().any(|h| h.starts_with(super::ANY)), "an existence relation made: {heads:?}");
        assert!(super::existence_reads(&projected).unwrap().is_none(), "projected again: {:?}", super::existence_reads(&projected).unwrap().map(|p| p.rules().map(|r| p.show_rule(r)).collect::<Vec<_>>()));
    }
}
