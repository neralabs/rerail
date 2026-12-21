//! The run's frame (t33 K4, after t23 §4): a run whose every read is as it was writes the outputs it wrote. The frame
//! is phase 1's (`frame`): the leaves the run read, each with its digest, and the image it wrote, under its identity,
//! checked by the leaves' readers (`leaves`, through `base::changes_of`), as phase 1's frame is.
//!
//! A run consults a known set of things, and nothing else:
//! - its programs' text, with the root's settings;
//! - the library files that text includes;
//! - the workspace's documents;
//! - what its resolution rules listed, read, loaded, or found missing (`world::World::consulted`).
//!
//! After a run, its frame keeps all of these, each with its digest, under a key of the text, the options, the
//! root, the modes and the engine, together with the outputs it wrote. The next run under the same key asks phase
//! 0's observer about each consulted thing. That costs a `stat` each, and a read only for what changed. When all
//! are as they were, the run writes the kept outputs and evaluates nothing: the empty delta stops before phase 1.
//!
//! The frame is kept and read with `options.reuse`: the command line's runs, and phase 0's. A run that reads something it cannot name does not record. That covers typing inputs,
//! T facts, a program reading another phase's exports, or a run that consulted no file.

use rerail_blocks::vector::Vector;
use super::{Report, Result, Typing, observe};
use super::Error;
use sha2::{Digest as _, Sha256};
use std::path::Path;

/// Whether the run's frame applies to a run with these options and typing inputs. `RERAIL_FRAME_OFF` (a measurement
/// switch) runs without it: what a new process costs with every stratum clean (t33 K4's cuts).
pub fn wanted(options: &serde_json::Value, typing: &Typing, t_facts: Option<&Path>) -> bool {
    let asked = options.get("reuse").and_then(serde_json::Value::as_bool).unwrap_or(false) && std::env::var_os("RERAIL_FRAME_OFF").is_none();
    // A run asked for a debugging dump runs: kept outputs carry none. A profile does not turn the frame off: a
    // profiled warm run is measured as it runs, and its profile says the frame applied.
    let side_output = std::env::vars_os().any(|(k, _)| k.to_str().is_some_and(|k| k.starts_with("RERAIL_DUMP_")));
    let wanted = asked && !side_output && t_facts.is_none() && typing.declarations.is_empty() && typing.site.is_none() && typing.summarize.is_none() && super::tape_cache_path().is_some();
    if !wanted {
        miss(&format!("not wanted (asked {asked}, dump {side_output}, t facts {}, typing {}, tape cache {})", t_facts.is_some(), !typing.declarations.is_empty() || typing.site.is_some() || typing.summarize.is_some(), super::tape_cache_path().is_some()));
    }
    wanted
}

/// The run's key: everything it is a function of besides what it consults.
/// Switches that change how a run is measured or held, never what it outputs: left out of the key. A profile's path
/// differs every run, so with it in the key no profiled run ever found the last run's record.
const NOT_OUTPUTS: &[&str] = &["RERAIL_TAPE_CACHE", "RERAIL_PROFILE", "RERAIL_W_JOINS", "RERAIL_REUSE_TRACE", "RERAIL_DEADLINE", "RERAIL_SQL_STRICT", "RERAIL_WARM", "RERAIL_WRITE_QUEUE_MB", "RERAIL_WRITES", "RERAIL_STATS_KEEP_TRACE", "RERAIL_JOURNAL_TRACE", "RERAIL_UPKEEP", "RERAIL_UPKEEP_CPU", "RERAIL_UPKEEP_MB", "RERAIL_UPKEEP_IDLE", "RERAIL_UPKEEP_BATTERY", "RERAIL_UPKEEP_JOBS", "RERAIL_UPKEEP_LOG", "RERAIL_JOINS", "RERAIL_JOINS_LOG", "RERAIL_JOIN_SLOW", "RERAIL_JOIN_SLOW_ROWS", "RERAIL_JOIN_CRITICAL", "RERAIL_JOIN_EXPLORE", "RERAIL_JOIN_MARGIN", "RERAIL_JOIN_SEED", "RERAIL_OBSERVE_TRACE",
    // A profile's and the heap sampler's (`profile::memory`, `rerail_prof`): a measurement's cold runs sample the heap
    // and its warm runs do not, so with these in the key no warm run found the cold run's record (decision 0376).
    "RERAIL_PROF", "RERAIL_PROFILE_EACH", "RERAIL_PROFILE_PROBES", "RERAIL_HEAP_SAMPLE", "RERAIL_HEAP_AT", "RERAIL_HEAP_FRAMES", "RERAIL_PROF_MEMORY_MS", "RERAIL_TIMELINE",
    // The width census of the run's relations (`profile::memory::width_census`): what a layout would hold, measured.
    "RERAIL_WIDTH_CENSUS",
    // The stores a measurement keeps apart (the cost model's, the rule images'): a plan's costs and a program's stored
    // form, never the run's outputs.
    "RERAIL_COSTS", "RERAIL_IMAGE_STORE", "RERAIL_EXPORT_IMAGES",
    "RERAIL_FRAMES_TRACE",
    "RERAIL_KEPT_CLOCK",
    // The memory ceiling (decision 0462): a run past it is stopped and keeps nothing; one under it outputs the same.
    "RERAIL_MEMORY_MAX_MB",
    // The observer's racy window (`content_store::racy_ns`): which answers a run trusts by their stat, never what it
    // outputs.
    "RERAIL_RACY_MS",
    // Product, daemon, test-harness, and thread-count settings that never change what a rule run or description
    // outputs (leaving them in the key broke `warm-pack-descriptions.ts` sharing across per-test homes and
    // child-process manifest reuse in `a_second_run_in_one_process_records_the_first_runs_manifest`).
    "RERAIL_HOME", "RERAIL_CONTENT_STORE_PATH", "RERAIL_TEST_PACKS_WARMED", "RERAIL_PACK_FIXTURES_IN_CONFORMANCE",
    "RERAIL_CHILD_RUN", "RERAIL_CHILD_OUT", "RERAIL_CHILD_RUNS", "RERAIL_CHILD_PROGRAM", "RERAIL_CHILD_SESSION",
    "RERAIL_THREADS", "RERAIL_AUTOSTART", "RERAIL_DEVICE_SECRET_STORE", "RERAIL_MODIFY_PATH", "RERAIL_TRAY"];

/// Whether a switch only measures a run, never changes what it outputs: left out of the run's key.
pub fn measures_only(name: &str) -> bool {
    NOT_OUTPUTS.contains(&name)
}

/// Every engine switch that can change what a run outputs (`RERAIL_*` less `NOT_OUTPUTS`), in name order, as bytes for
/// the run's key, and for any key of what the engine derives that they may change (a rule file's description).
pub fn switches() -> Vec<u8> {
    // The process's and those the run's context sets for its runs (`profile::vars`, a test's `switches::set`), by name.
    let switches: Vec<(String, String)> = crate::code_rule_dsl::logic::profile::vars().into_iter().filter(|(k, _)| !measures_only(k)).collect();
    let mut out = Vec::new();
    for (k, v) in switches {
        out.extend_from_slice(k.as_bytes());
        out.push(0);
        out.extend_from_slice(v.as_bytes());
        out.push(0);
    }
    out
}

/// The run's key: its frame's (`frame::get`).
pub fn key_of(given: &super::Texts<'_>, root: &Path, options: &serde_json::Value, modes: &str, typing: &Typing) -> Result<[u8; 32]> {
    Ok(key(given, &settings(root, options)?, root, options, modes, typing))
}

fn key(given: &super::Texts<'_>, added: &super::added::Added, root: &Path, options: &serde_json::Value, modes: &str, typing: &Typing) -> [u8; 32] {
    let mut h = Sha256::new();
    // v4: the run's settings keyed as the rows it adds (decision 0249), the texts as the files'.
    h.update(b"rerail.run-reuse/v4\0");
    for p in given.programs {
        h.update((p.len() as u64).to_le_bytes());
        h.update(p.as_bytes());
    }
    // A handed program's plan key omits message text. These outputs contain rendered messages.
    if let Some(read) = given.read {
        for (_, template) in crate::code_rule_dsl::logic::program_image::fields::ProgramFields::settings(&**read).iter().filter(|(key, _)| key == crate::code_rule_dsl::logic::rr::lower::findings::MESSAGE) {
            h.update(b"rendered-message\0");
            h.update((template.len() as u64).to_le_bytes());
            h.update(template.as_bytes());
        }
    }
    added.hash(&mut h);
    h.update(options.to_string().as_bytes());
    h.update([0]);
    // A Git snapshot's root by what it is of (its repository's facts and the selected object), not by its view's path,
    // which a named analysis makes again each run (`snapshot::run_identity`).
    match crate::git_workspace::snapshot::run_identity(root) {
        Some(identity) => h.update(identity.as_bytes()),
        None => h.update(crate::git_workspace::snapshot::canonicalize(root).unwrap_or_else(|_| root.to_path_buf()).to_string_lossy().as_bytes()),
    }
    h.update([0]);
    h.update(modes.as_bytes());
    h.update(format!("\0{typing:?}\0").as_bytes());
    // A phase's run is a function of the facts handed down to it (its files, for phase 1), which no consulted file
    // names: the same program over other files is another run.
    if let Some(d) = super::phases::handed_down_digest() {
        h.update(d);
    }
    h.update([0]);
    h.update(crate::code_rule_dsl::build_ids::engine().as_bytes());
    // The node id scheme byte, 0 since ids are never by definition: keys made before stay valid.
    h.update([0]);
    // What can change the outputs from outside the text: every engine switch (a sample of the corpus, decision 0091's
    // guards, the matcher and planner switches). Listing only some reused a run made under others: a run with
    // `RERAIL_AST_PARTS=off` answered with the outputs of one with it on. The cache's own path names the store.
    h.update(switches());
    h.finalize().into()
}

/// The key's parts, each as a short digest, and the options (`RERAIL_REUSE_TRACE`): which part made a run miss.
fn key_parts(programs: &[&str], root: &Path, options: &serde_json::Value, typing: &Typing) -> String {
    if std::env::var_os("RERAIL_REUSE_TRACE").is_none() {
        return String::new();
    }
    let short = |b: &[u8]| rerail_prof::code_rule_dsl::prof::lower_hex(&Sha256::digest(b)[..3]);
    let texts: Vec<u8> = programs.iter().flat_map(|p| p.bytes()).collect();
    format!(
        "texts {}, root {} ({}), typing {}, handed down {}, switches {}, options {}",
        short(&texts),
        short(root.to_string_lossy().as_bytes()),
        root.display(),
        short(format!("{typing:?}").as_bytes()),
        super::phases::handed_down_digest().map_or_else(|| short(&[]), |d| rerail_prof::code_rule_dsl::prof::lower_hex(&d[..3])),
        short(&switches()),
        options.to_string().chars().take(300).collect::<String>()
    )
}

/// The run's frame key while the run is under way (`Naming`), for its manifest to name (`frame::named`): collection
/// keeps the frame while it keeps the run.
#[derive(Clone, Default)]
struct RunFrame(std::sync::Arc<Vec<[u8; 32]>>);

/// Names frame `key` to the run's manifest until dropped, with the frames named already (a command's, then its run's).
pub struct Naming {
    _key: crate::code_rule_dsl::logic::profile::Bound,
}
impl Naming {
    pub fn enter(key: [u8; 32]) -> Naming {
        let mut keys = Vec::clone(&crate::code_rule_dsl::logic::profile::bound::<RunFrame>().0);
        keys.push(key);
        Naming { _key: crate::code_rule_dsl::logic::profile::bind(RunFrame(std::sync::Arc::new(keys))) }
    }
}

/// The frames of the run under way, which its manifest names.
pub fn naming() -> Vec<[u8; 32]> {
    Vec::clone(&crate::code_rule_dsl::logic::profile::bound::<RunFrame>().0)
}

/// The record's entry of the texts' include graphs (`Texts::graphs`), each one's digest or none: with every rule file
/// as recorded, the same graphs list the same rule files, so the check need not list them again (decision 0275).
const GRAPHS: &str = "graphs";
/// The frame's entries of a file's syntax or parse gap (`path`, `message`), kept across whole-run cutoffs.
const SOURCE_GAP_INCOMPLETE: &str = "source-gap:incomplete";
const SOURCE_GAP_PARTIAL: &str = "source-gap:partial";

/// The texts' include graphs as the record's entry holds them.
fn graphs_line(graphs: &[Option<[u8; 32]>]) -> String {
    let mut h = Sha256::new();
    for g in graphs {
        match g {
            Some(d) => {
                h.update([1]);
                h.update(d);
            }
            None => h.update([0]),
        }
    }
    rerail_prof::code_rule_dsl::prof::lower_hex(&h.finalize()[..])
}

/// The root's settings (`<root>/rerail.env`, the `env` option), as the rows the run adds (decision 0249).
fn settings(root: &Path, options: &serde_json::Value) -> Result<super::added::Added> {
    let flags: Vec<String> = options.get("env").and_then(|v| v.as_array()).into_iter().flatten().filter_map(|v| v.as_str().map(str::to_owned)).collect();
    if crate::git_workspace::snapshot::contains(root) {
        // A Git snapshot's `<root>/rerail.env` is fixed by the tree OID already hashed into `snapshot::run_identity`:
        // reading it here decodes the root tree before the frame check even on a warm reuse hit or metadata-only scan.
        let settings = crate::code_rule_dsl::logic::settings::settings_with_file(root, &flags, false).map_err(Error::Plan)?;
        return Ok(super::added::Added::of(&settings, options));
    }
    // A snapshot's settings file that does not read is keyed as unreadable: the run reads it only if its program needs it.
    let (mut settings, unread) = crate::code_rule_dsl::logic::settings::settings_as_read(root, &flags).map_err(Error::Plan)?;
    settings.extend(unread.map(|why| ("rerail.env unread".to_owned(), why)));
    Ok(super::added::Added::of(&settings, options))
}

/// The library files the programs include, each with its digest now: the record's `rule` entries.
///
/// Read off phase 0's graphs (decision 0246): each text's includes (`Graph::digests`) and the phase programs its
/// declarations name, with theirs (`Graph::rules`), which `bootstrap.rerail` resolved as it loaded the modules. Nothing is
/// parsed: listing them by reading every module again was 4.3 G of a one-file run, the parse the shipped bundle saves.
/// A text phase 0 has no graph of (it includes nothing, or the run was handed it read), or a `phase_dir` the graph
/// does not search, lists them as before (`listed`). `RERAIL_REUSE_CHECK` lists both and says where they differ.
pub fn rule_files(given: &super::Texts<'_>, options: &serde_json::Value) -> Result<Vec<(String, String, String)>> {
    let dir = options.get("phase_dir").and_then(|v| v.as_str()).map(std::path::PathBuf::from);
    let (paths, missed) = match graph_files(given, dir.as_deref()) {
        Some((paths, missed)) => {
            if std::env::var_os("RERAIL_REUSE_CHECK").is_some() {
                let (old, old_missed) = listed(given, dir.as_deref())?;
                let old: std::collections::BTreeSet<_> = old.into_iter().collect();
                let new: std::collections::BTreeSet<_> = paths.iter().cloned().collect();
                eprintln!("RERAIL_REUSE_CHECK rule files: {} from the graph, {} listed; only the graph's {:?}; only listed {:?}", new.len(), old.len(), new.difference(&old).collect::<Vec<_>>(), old.difference(&new).collect::<Vec<_>>());
                let old_missed: std::collections::BTreeSet<_> = old_missed.into_iter().collect();
                let new_missed: std::collections::BTreeSet<_> = missed.iter().cloned().collect();
                eprintln!("RERAIL_REUSE_CHECK missing phase programs: {} from the graph, {} listed; only the graph's {:?}; only listed {:?}", new_missed.len(), old_missed.len(), new_missed.difference(&old_missed).collect::<Vec<_>>(), old_missed.difference(&new_missed).collect::<Vec<_>>());
            }
            (paths, missed)
        }
        None => listed(given, dir.as_deref())?,
    };
    let mut out = Vec::new();
    // Phase 1's program (`sources.rerail`), which every run's documents come from: its includes are core's, as the
    // programs' are.
    let sources = super::phases::sources_path();
    let digest = observe(|o| o.digest(&sources)).map(|d| crate::content_store::observe::hex(&d)).unwrap_or_default();
    out.push(("rule".to_owned(), sources.to_string_lossy().into_owned(), digest));
    for path in paths {
        let digest = observe(|o| o.digest(&path)).map(|d| crate::content_store::observe::hex(&d)).unwrap_or_default();
        out.push(("rule".to_owned(), path.to_string_lossy().into_owned(), digest));
    }
    // The places a phase program was looked for and not found: no digest, so one appearing there differs.
    out.extend(missed.into_iter().map(|path| ("rule".to_owned(), path.to_string_lossy().into_owned(), String::new())));
    out.sort();
    out.dedup();
    Ok(out)
}

/// The programs' rule files from phase 0's graphs, where every text has one and no `phase_dir` shadows the phase
/// programs' directory the graphs were resolved in; with the phase programs' candidates that were not there
/// (`Graph::absent`), which a run checks are still missing (decision 0275), as `listed`'s.
#[allow(clippy::type_complexity)]
fn graph_files(given: &super::Texts<'_>, dir: Option<&Path>) -> Option<(Vec<std::path::PathBuf>, Vec<std::path::PathBuf>)> {
    if dir.is_some() || given.graphs.is_empty() || given.graphs.iter().any(Option::is_none) || given.derived.len() != given.graphs.len() {
        return None;
    }
    let mut paths: Vec<std::path::PathBuf> = given.derived.iter().flat_map(|g| g.digests.keys().chain(g.rules.keys()).cloned()).collect();
    paths.extend(crate::code_rule_dsl::logic::rr::engine_files());
    let missed = given.derived.iter().flat_map(|g| g.phases.values().flatten().map(|(_, c)| c).filter(|c| g.absent.contains(c)).cloned()).collect();
    Some((paths, missed))
}

/// The programs' rule files read off their texts (`Texts::names`, which resolves each text's includes again) and
/// the phase programs their declarations name (`phases::phase_files`, which reads each), with the places a phase
/// program was looked for and not found.
#[allow(clippy::type_complexity)]
fn listed(given: &super::Texts<'_>, dir: Option<&Path>) -> Result<(Vec<std::path::PathBuf>, Vec<std::path::PathBuf>)> {
    let read = given.names()?;
    let (mut paths, missed) = super::phases::phase_files(read, dir)?;
    for t in read {
        paths.extend(t.included.iter().cloned());
    }
    Ok((paths, missed))
}

/// A record's lists as bytes: the observer's codec (one definition for every record, `observe::encode_lists`).
pub use crate::content_store::observe::{decode_lists, encode_lists};

/// A record's consulted list as bytes (`encode_lists`): each entry its kind, its path and its digest.
pub fn encode_consulted(consulted: &[(String, String, String)]) -> Vec<u8> {
    let flat: Vec<&str> = consulted.iter().flat_map(|(w, p, d)| [w.as_str(), p, d]).collect();
    encode_lists(&[&flat[..]])
}

/// The list `encode_consulted` made, or none where the bytes are not one.
pub fn decode_consulted(bytes: &[u8]) -> Option<Vec<(String, String, String)>> {
    let [flat]: [Vec<String>; 1] = decode_lists(bytes)?.try_into().ok()?;
    if flat.len() % 3 != 0 {
        return None;
    }
    let mut it = flat.into_iter();
    Some(std::iter::from_fn(|| Some((it.next()?, it.next()?, it.next()?))).collect())
}

/// Last leaf `(root, rel_path)` observed changed by `applied()`, used purely as a check-order hint so nested phase
/// frames (`py_names`) check the already-known changed leaf first and miss immediately.
static LAST_CHANGED_LEAF: std::sync::Mutex<Option<(std::path::PathBuf, String)>> = std::sync::Mutex::new(None);

/// The outputs a run wrote, as one file: a base of the relations `names` of the stack in `out` (decision 0239).
fn outputs_of<'a>(out: &Path, names: impl Iterator<Item = &'a str>) -> Vec<(String, Vec<u8>)> {
    crate::code_rule_dsl::logic::plan::output::base_of(out, names).map(|bytes| vec![(crate::code_rule_dsl::logic::plan::output::FILE.to_owned(), bytes)]).unwrap_or_default()
}

/// The kept outputs written into `out`, when every leaf of the last run under this key is as it was.
#[allow(clippy::too_many_arguments)]
pub fn reused(given: &super::Texts<'_>, key: &[u8; 32], root: &Path, out: &Path, typing: &Typing, options: &serde_json::Value, captured: Option<&mut Vec<u8>>) -> Result<Option<Report>> {
    applied(Some(given), key, root, out, typing, options, captured)
}

/// The kept outputs of the run's frame `key`, given its texts where they are read (`reused`), or none: a command's
/// frame led to it (`command`), whose rule files, as recorded, make the same texts and graphs.
#[allow(clippy::too_many_arguments)]
fn applied(given: Option<&super::Texts<'_>>, key: &[u8; 32], root: &Path, out: &Path, typing: &Typing, options: &serde_json::Value, captured: Option<&mut Vec<u8>>) -> Result<Option<Report>> {
    // A run an analysis run owns (decision 0547) publishes what it recorded as the owner finishes: a hit re-owns the
    // manifests the recorded run wrote (`own_recorded_manifests`), below. Skipped instead, every `logic` command's
    // warm run evaluated again (each begins an analysis run).
    let owner = super::ThreadStore::owner(root).filter(|owner| owner.is_staged());
    let programs: &[&str] = given.map_or(&[], |g| g.programs);
    let checking = super::thread_usage();
    let store = super::phases::reading_store();
    let kept = store.as_deref().and_then(|store| { let _s = crate::code_rule_dsl::logic::profile::span(|| "the run's frame, read".into()); super::frame::get_meta(store, key) });
    let Some(kept) = kept else {
        miss(&format!("no frame under the run's key {} (programs {}; {})", &crate::content_store::observe::hex(key)[..12], programs.len(), key_parts(programs, root, options, typing)));
        return Ok(None);
    };
    let kept_layers = kept.layers;
    if super::phases::in_phase() && !kept_layers.is_empty() {
        super::phases::block_capture_set_prior_layers(kept_layers.clone());
    }
    let _s = crate::code_rule_dsl::logic::profile::span(|| "the run's frame, its leaves checked".into());
    let plans = kept.plans;
    let image_size = kept.size;
    let (graphs, consulted): (Vec<_>, Vec<_>) = kept.reads.into_iter().partition(|c| c.0 == GRAPHS);
    let (gaps, consulted): (Vec<_>, Vec<_>) = consulted.into_iter().partition(|c| c.0 == SOURCE_GAP_INCOMPLETE || c.0 == SOURCE_GAP_PARTIAL);
    let Some(summary) = super::Summary::decode(&kept.summary) else {
        miss("the frame's summary does not decode");
        return Ok(None);
    };
    // The library files first (a `stat` each), then the documents and the resolution rules' reads.
    let (rules, rest): (Vec<_>, Vec<_>) = consulted.into_iter().partition(|c| c.0 == "rule");
    // What the frame names by its digest, first: an edit's document or rule file differs here, before the rule
    // files are listed again (each phase program parsed). Batch-check digests in parallel once and skip re-checking
    // `"doc"` / `"phase_doc"` inside `changes_of_checked` below.
    // Under a Git snapshot whose blob objects are recorded as `git_object_request` leaves, relative workspace
    // documents are fixed by the snapshot's tree (already in `snapshot::run_identity`) and verified via their
    // `git_object_request` storage stamps in `changes_of_checked` below without decoding Git trees eagerly here.
    let git_verified = crate::git_workspace::snapshot::contains(root) && rest.iter().any(|c| c.0 == super::git::OBJECT);
    let check_docs: Vec<&(String, String, String)> = rules.iter().chain(rest.iter().filter(|c| c.0 == "doc" || c.0 == "phase_doc")).collect();
    let to_digest: Vec<usize> = check_docs
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            let is_doc = c.0 == "doc" || c.0 == "phase_doc";
            !(is_doc && (c.2.is_empty() || (git_verified && crate::git_workspace::snapshot::contains(&root.join(&c.1)))))
        })
        .map(|(i, _)| i)
        .collect();
    if !to_digest.is_empty() {
        // Pure check-order hint: if an earlier frame check in this process already observed a changed leaf under
        // `root`, check that single leaf first so a phase frame (`py_names`) misses in <1 ms instead of formatting
        // 30k hex digests again. Exactness is unchanged: any differing leaf is an exact miss, and if the hint leaf
        // matches we fall through to check every leaf in `to_digest`.
        if let Some(hint) = LAST_CHANGED_LEAF.lock().ok().and_then(|g| g.clone())
            && hint.0 == root
            && let Some(&i) = to_digest.iter().find(|&&i| check_docs[i].1 == hint.1)
        {
            let now = super::world::bytes_digest(&root.join(&check_docs[i].1));
            if now.as_str() != check_docs[i].2.as_str() {
                let c = check_docs[i];
                miss(&format!("{} {} changed", c.0, c.1));
                return Ok(None);
            }
        }
        let paths: Vec<std::path::PathBuf> = to_digest.iter().map(|&i| root.join(&check_docs[i].1)).collect();
        let now = super::world::bytes_digests(&paths);
        if let Some((i, _)) = to_digest.iter().copied().zip(&now).find(|(i, d)| d.as_str() != check_docs[*i].2.as_str()) {
            let c = check_docs[i];
            if let Ok(mut g) = LAST_CHANGED_LEAF.lock() {
                *g = Some((root.to_path_buf(), c.1.clone()));
            }
            miss(&format!("{} {} changed", c.0, c.1));
            return Ok(None);
        }
    }
    // Decision 0275, rederived until a key settles it: with every rule file as recorded (a `stat` each, then its
    // sha), the same include graphs list the same rule files; the frame's are compared, and the rule files are
    // listed again only for a frame that has none.
    match (given, graphs.first()) {
        (None, _) => {}
        (Some(given), Some(g)) if g.2 != graphs_line(&given.graphs) => {
            miss("the include graphs differ");
            return Ok(None);
        }
        (Some(_), Some(_)) => {}
        (Some(given), None) if rule_files(given, options)? != rules => {
            miss("the rule files differ");
            return Ok(None);
        }
        (Some(_), None) => {}
    }
    if !super::base::changes_of_checked(programs, given.map_or(&[], |g| &g.graphs[..]), given.and_then(|g| g.read), root, typing, options, &rest, Some(summary), true, false)?.is_some_and(|c| c.is_empty()) {
        miss("a leaf changed");
        return Ok(None);
    }
    if owner.is_some() && !own_frame_manifests(root, &plans)? {
        miss("the recorded run's manifests are gone, or its owner may no longer publish");
        return Ok(None);
    }
    // Open any phase exports persisted as committed `blocks::layer::Layer` `.blk` files (Option A): check
    // `Atoms::reads_in_place(atoms_max)` (decision 0456 / 0170) and mmap in place; fall back to miss on fork or error.
    let mut loaded_layers: Vec<(String, super::memo::BlockExport)> = Vec::new();
    if !kept_layers.is_empty() {
        if !super::phases::block_capture_active() {
            miss("frame holds Layer blocks while block handoff is off");
            return Ok(None);
        }
        let Some(store_ref) = store.as_deref() else {
            miss("frame holds Layer blocks with no store");
            return Ok(None);
        };
        let atoms = store_ref.atoms_handle();
        let dir = super::frame::layers_dir(store_ref);
        for lr in &kept_layers {
            if lr.atoms_max > 0 && atoms.reads_in_place(i64::from(lr.atoms_max)).ok() != Some(true) {
                miss(&format!("layer {} atoms past fork (0170)", lr.export));
                return Ok(None);
            }
            let Some(domains) = super::frame::decode_domains(&lr.domains) else {
                miss(&format!("layer {} invalid domains", lr.export));
                return Ok(None);
            };
            let Ok(lb) = crate::code_rule_dsl::facts::layer_source::LayerBlock::open(&dir.join(&lr.file)) else {
                miss(&format!("layer {} block missing or invalid", lr.export));
                return Ok(None);
            };
            if lb.state_digest() != lr.state_digest {
                miss(&format!("layer {} state_digest mismatch", lr.export));
                return Ok(None);
            }
            loaded_layers.push((lr.export.clone(), super::memo::BlockExport::from_layer(lb, domains, true, Some((0, 0)))));
        }
    }
    let Some(bytes) = store.as_deref().and_then(|store| { let _s = crate::code_rule_dsl::logic::profile::span(|| "the run's frame, image read".into()); super::frame::get_image(store, key, image_size) }) else {
        miss("the frame's image does not read");
        return Ok(None);
    };
    crate::code_rule_dsl::logic::profile::decision("the run's frame (t33 K4)", || "every read as it was: the kept outputs written, nothing evaluated".into());
    if captured.is_none() { crate::content_store::prepare_cache_directory(out).map_err(|e| Error::Plan(format!("{}: {e}", out.display())))?; }
    let mut report = Report { plans, ..Report::default() };
    let name = crate::code_rule_dsl::logic::plan::output::FILE;
    let bytes = bytes.as_slice();
    if let Some(target) = captured {
        target.extend_from_slice(bytes);
    } else {
        crate::code_rule_dsl::logic::plan::output::replace(out, &[bytes]).map_err(|e| Error::Plan(format!("{name}: {e}")))?;
    }
    if !bytes.is_empty() {
        let image = crate::code_rule_dsl::logic::plan::output::Image::one(bytes).map_err(|e| Error::Plan(format!("{name}: {e}")))?;
        for rel in image.names() {
            report.rows.insert(rel.to_owned(), image.rel(rel).expect("named").rows);
        }
    }
    for (export, block) in loaded_layers {
        report.rows.insert(export.clone(), block.row_count());
        super::phases::block_capture_put_export(export, block);
    }
    let now = super::thread_usage();
    report.phases.push(("the run's frame: every read as it was, outputs kept", now.0 - checking.0, now.1 - checking.1, super::usage().2, 0));
    // The documents the run read: the workspace's and those its requests loaded, each once. Phase 1 loads a
    // workspace document by its absolute path, which the run lists by its path from the root: counted twice, a warm
    // run of one file reported two.
    let base = crate::git_workspace::snapshot::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let read: std::collections::BTreeSet<std::path::PathBuf> =
        rest.iter().filter(|c| (c.0 == "doc" && !c.2.is_empty()) || c.0 == "load").map(|c| base.join(&c.1)).collect();
    report.files = read.len();
    report.consulted = rest;
    report.source_gaps = gaps
        .into_iter()
        .map(|(kind, path, message)| {
            let code = if kind == SOURCE_GAP_INCOMPLETE { "source-incomplete" } else { "source-partial" };
            (path, (code.to_owned(), message))
        })
        .collect();
    Ok(Some(report))
}

/// Re-owns the manifests recorded for a reused frame under the current staged analysis owner (decision 0547).
/// Requires the frame's own manifest (`plans[0]`) to still be present and owned before re-owning nested plans
/// (`plans[1..]`), so a freshly created nested helper manifest (e.g. `prime_root`) never masks a deleted outer
/// manifest after `delete_analysis_scope`.
pub(super) fn own_frame_manifests(root: &Path, plans: &[[u8; 32]]) -> Result<bool> {
    let Some(owner) = super::ThreadStore::owner(root).filter(|owner| owner.is_staged()) else {
        return Ok(true);
    };
    let Some((first, rest)) = plans.split_first() else {
        return Ok(false);
    };
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    let manifest_root = super::manifest_root(root);
    crate::code_rule_dsl::logic::profile::around_the_run(|| -> Result<bool> {
        let Some(store) = super::tape_cache().map_err(|e| Error::Plan(format!("the tape cache: {e}")))? else {
            return Ok(false);
        };
        let own = store
            .own_recorded_manifests(&manifest_root, std::slice::from_ref(first), &owner, now)
            .map_err(|e| Error::Plan(format!("the recorded run's manifests: {e}")))?;
        if own == 0 {
            return Ok(false);
        }
        if !rest.is_empty() {
            store
                .own_recorded_manifests(&manifest_root, rest, &owner, now)
                .map_err(|e| Error::Plan(format!("the recorded run's manifests: {e}")))?;
        }
        Ok(true)
    })
}

/// Why the frame did not apply: a profile line, and stderr under `RERAIL_REUSE_TRACE`.
fn miss(why: &str) {
    crate::code_rule_dsl::logic::profile::decision("the run's frame (t33 K4)", || format!("not applied: {why}"));
    if std::env::var_os("RERAIL_REUSE_TRACE").is_some() {
        eprintln!("rerail: the run's frame not applied: {why}");
    }
    // A warm run asked for its frame and evaluates again (`RERAIL_WARM`). One that did not ask (a session's, which
    // maintains its strata instead) is checked by its deltas.
    if !why.starts_with("not wanted") {
        crate::code_rule_dsl::logic::profile::warm_fault("the run's frame did not apply", || why.to_owned());
    }
}

pub fn record(given: &super::Texts<'_>, key: &[u8; 32], root: &Path, out: &Path, options: &serde_json::Value, report: &Report, captured: Option<std::borrow::Cow<'_, [u8]>>) -> Result<()> {
    let programs = given.programs;
    // Every phase's program is among the rule files (`rule_files`), and what each phase consulted is the frame's
    // too: a phase's exports are a function of its program and what it consulted, so a run whose every leaf, its
    // phases' included, is as it was derives the same (O-cutoff-phases). Phase 1's are the source files, and the
    // directories, files and library documents its imports read.
    if report.consulted.is_empty() {
        miss("not recorded: nothing consulted");
        return Ok(());
    }
    let mut reads = rule_files(given, options)?;
    // Distinguish relative workspace documents read only by an earlier phase (e.g. `.pyi` stubs read by unscoped
    // `py_names` when the outer policy scopes to `**/*.py`) as `"phase_doc"` so `changes_of` compares the outer
    // program's scoped file list against its own `"doc"` leaves while still validating every phase document.
    let own_docs: std::collections::BTreeSet<&str> = report.consulted.iter().filter(|c| c.0 == "doc").map(|c| c.1.as_str()).collect();
    let mut read: Vec<(String, String, String)> = report
        .consulted
        .iter()
        .cloned()
        .chain(report.phase_runs.iter().flat_map(|r| {
            r.report.consulted.iter().map(|(k, p, d)| {
                if k == "doc" && !Path::new(p).is_absolute() && !own_docs.contains(p.as_str()) {
                    ("phase_doc".to_owned(), p.clone(), d.clone())
                } else {
                    (k.clone(), p.clone(), d.clone())
                }
            })
        }))
        .collect();
    read.sort();
    read.dedup();
    // One entry a document: a phase that read its bytes names its digest, where another listed it unread.
    let read_docs: std::collections::BTreeSet<(String, String)> = read
        .iter()
        .filter(|c| (c.0 == "doc" || c.0 == "phase_doc") && !c.2.is_empty())
        .map(|c| (c.0.clone(), c.1.clone()))
        .collect();
    read.retain(|c| !((c.0 == "doc" || c.0 == "phase_doc") && c.2.is_empty() && read_docs.contains(&(c.0.clone(), c.1.clone()))));
    reads.extend(read);
    reads.push((GRAPHS.to_owned(), String::new(), graphs_line(&given.graphs)));
    for (path, (code, message)) in &report.source_gaps {
        let kind = if code == "source-incomplete" { SOURCE_GAP_INCOMPLETE } else { SOURCE_GAP_PARTIAL };
        reads.push((kind.to_owned(), path.clone(), message.clone()));
    }
    let Some(summary) = super::Summary::of(programs, &given.files, &given.graphs, given.read, root, options)?.encode() else {
        miss("not recorded: the program's summary does not encode");
        return Ok(());
    };
    // The outputs whole, where the run left them (its capture, or its bytes as written, `Report::outputs_image`), else
    // read back from `out`.
    let image = match captured {
        Some(bytes) => bytes,
        None => outputs_of(out, report.rows.keys().map(String::as_str)).into_iter().next().map(|(_, b)| b).unwrap_or_default().into(),
    };
    let Some(store) = super::phases::reading_store() else { return Ok(()) };
    if std::env::var_os("RERAIL_REUSE_TRACE").is_some() {
        eprintln!("rerail: the run's frame: kept under {} ({} leaves)", &crate::content_store::observe::hex(key)[..12], reads.len());
    }
    if super::phases::in_phase() {
        let blocks = super::phases::block_capture_snapshot();
        if !blocks.is_empty() {
            if std::env::var("RERAIL_PHASE_BLOCK_FRAME").ok().as_deref() == Some("skip") {
                return Ok(());
            }
            let base_image = image.into_owned();
            let prior = super::phases::block_capture_prior_layers();
            let layers_dir = super::frame::layers_dir(&store);
            let key_hex = crate::content_store::observe::hex(key)[..12].to_owned();
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0u128, |d| d.as_nanos());
            super::frame::put_async_with(
                store,
                *key,
                reads,
                report.plans.clone(),
                summary,
                Box::new(move || {
                    let mut refs: Vec<super::frame::LayerRef> = Vec::with_capacity(blocks.len());
                    for (export, block) in &blocks {
                        let domains_str = super::frame::encode_domains(&block.domains);
                        // Unchanged export whose prior `.blk` Layer file still exists with matching row count:
                        // reuse in place with ZERO disk write!
                        if block.unchanged
                            && let Some(prev) = prior.get(export)
                            && prev.domains == domains_str
                            && let Ok(existing) = crate::code_rule_dsl::facts::layer_source::LayerBlock::open(&layers_dir.join(&prev.file))
                            && existing.len() == block.row_count()
                            && existing.state_digest() == prev.state_digest
                        {
                            refs.push(prev.clone());
                            continue;
                        }
                        let file = format!("{key_hex}-{export}-{stamp:x}.blk");
                        let path = layers_dir.join(&file);
                        if let Ok((lb, max_atom)) = block.write_layer(&path) {
                            refs.push(super::frame::LayerRef {
                                export: export.clone(),
                                file,
                                domains: domains_str,
                                atoms_max: max_atom.unwrap_or(0),
                                state_digest: lb.state_digest(),
                            });
                        }
                    }
                    (base_image, refs)
                }),
            );
        } else {
            super::frame::put_async(store, *key, super::frame::Frame { reads, plans: report.plans.clone(), summary, image: image.into_owned().into(), layers: Vec::new(), then: None });
        }
    } else {
        super::frame::put(&store, key, &super::frame::Frame { reads, plans: report.plans.clone(), summary, image, layers: Vec::new(), then: None });
    }
    Ok(())
}

/// A command's frame (t33 K4): what a command line reads before its run, its rule files and their directory, and the
/// run's frame they lead to. Its key is the command's (`command_key`): the rule files by path, with everything else
/// the run's key is of; a command whose every rule file, and its directory's listing, is as recorded makes the same
/// texts and graphs, so the run's frame is checked without reading them (`command_reused`).
pub mod command {
    use super::{Path, Report, Result, Typing};
    use sha2::{Digest as _, Sha256};

    /// The command's key: its rule files' paths, the run's other parts (`key`'s, less the texts) and `extra`, the
    /// command line's own switches.
    pub fn key(files: &[std::path::PathBuf], root: &Path, options: &serde_json::Value, modes: &str, typing: &Typing, extra: &str) -> Result<[u8; 32]> {
        let mut h = Sha256::new();
        h.update(b"rerail.command-frame/v1\0");
        for f in files {
            h.update(f.to_string_lossy().as_bytes());
            h.update([0]);
        }
        super::settings(root, options)?.hash(&mut h);
        h.update(options.to_string().as_bytes());
        h.update([0]);
        match crate::git_workspace::snapshot::run_identity(root) {
            Some(identity) => h.update(identity.as_bytes()),
            None => h.update(crate::git_workspace::snapshot::canonicalize(root).unwrap_or_else(|_| root.to_path_buf()).to_string_lossy().as_bytes()),
        }
        h.update([0]);
        h.update(modes.as_bytes());
        h.update(format!("\0{typing:?}\0{extra}\0").as_bytes());
        h.update(crate::code_rule_dsl::build_ids::engine().as_bytes());
        // As above: the node id scheme byte.
        h.update([0]);
        h.update(super::switches());
        Ok(h.finalize().into())
    }

    /// The command's leaves: its rule directory's listing (where it ran a directory) and each rule file.
    fn leaves(dir: Option<&Path>, files: &[std::path::PathBuf]) -> Vec<(String, String, String)> {
        let hex = crate::content_store::observe::hex;
        let mut out: Vec<_> = dir.into_iter().map(|d| ("rule_dir".to_owned(), d.to_string_lossy().into_owned(), super::observe(|o| o.listing_digest(d)).map(|x| hex(&x)).unwrap_or_default())).collect();
        out.extend(files.iter().map(|f| ("rule".to_owned(), f.to_string_lossy().into_owned(), super::observe(|o| o.digest(f)).map(|x| hex(&x)).unwrap_or_default())));
        out
    }

    /// The run's kept outputs, written into `out`, when the command's frame `key` finds every rule file as recorded
    /// and its run's frame every leaf as recorded: no rule text read.
    /// With the run's report, the number of programs its command ran (a directory's files less those another includes).
    pub fn reused(key: &[u8; 32], root: &Path, out: &Path, typing: &Typing, options: &serde_json::Value) -> Result<Option<(Report, usize)>> {
        let Some(kept) = super::super::phases::reading_store().and_then(|store| { let _s = crate::code_rule_dsl::logic::profile::span(|| "the command's frame, read".into()); super::super::frame::get(&store, key) }) else {
            return Ok(None);
        };
        let (Some(then), Some(programs)) = (kept.then, std::str::from_utf8(&kept.summary).ok().and_then(|n| n.parse().ok())) else { return Ok(None) };
        let mut leaves = super::super::leaves::Leaves::files(Path::new("/"));
        if let Some(c) = kept.reads.iter().find(|c| !leaves.still(c)) {
            super::miss(&format!("the command's {} {} changed", c.0, c.1));
            return Ok(None);
        }
        let report = super::applied(None, &then, root, out, typing, options, None)?;
        Ok(report.map(|mut r| {
            r.phases.insert(0, ("the command's frame: every rule file as it was, no rule text read", 0.0, 0.0, 0.0, 0));
            (Report { frame: Some(then), ..r }, programs)
        }))
    }

    /// Keeps the command's frame `key`: its rule files, as read now, leading to the run's frame `then`, and the
    /// number of programs the command ran.
    pub fn record(key: &[u8; 32], dir: Option<&Path>, files: &[std::path::PathBuf], then: &[u8; 32], programs: usize) {
        let Some(store) = super::super::phases::reading_store() else { return };
        let frame = super::super::frame::Frame { reads: leaves(dir, files), then: Some(*then), summary: programs.to_string().into_bytes(), ..Default::default() };
        super::super::frame::put(&store, key, &frame);
    }
}

// Its tests run in the engine's test binary (its facade of this module mounts `tests.rs`): they read what the
// engine registers as it loads (the languages, their `.rerail` libraries).
