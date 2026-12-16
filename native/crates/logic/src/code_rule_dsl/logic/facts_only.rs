//! Everything kept is facts (decision 0104): the checks that keep a cache from being built beside them.
//!
//! A cache is a rule that makes a key fact from what decides validity, and a rule that makes the result from the
//! key by a native step. The engine keeps both like any fact, so an unchanged key is no delta and the step does not
//! run again. Nothing else may keep a result for a later run, a later chunk or a later process.
//!
//! These tests read the engine's source. Each store table and each process-wide or thread-local map is listed under
//! what it is:
//!
//! - **fact store**: where facts and documents live (atoms, tapes, sources, the writer's queue);
//! - **scratch**: a table a query makes and drops inside one statement or one test lab;
//! - **state**: what is not kept for later use (registries of open things, queues, profiling, switches);
//! - **not yet facts**: a cache still to move. Each names the step of 0104 that moves it.
//!
//! A new table or map in none of the lists fails. So does a listed one that is gone: the list is cut, never left
//! stale. The not-yet-facts lists may only shrink: their sizes are pinned, and a move lowers the pin.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Tables where facts and documents live: the store's atoms, sources and tapes, the writer's queue, repository
/// objects, and a run's relations held in SQLite.
const FACT_STORE: &[&str] = &[
    "atoms",
    "atom_blocks",
    "strings",
    "hashes",
    "paths",
    "source_objects",
    "source_aliases",
    "tape_objects",
    "file_documents",
    "object_pins",
    "store_state",
    // The store's identity: its atoms and connections belong to this store only.
    "store_identity",
    // The segment files objects (sources, tapes) are in, by number (decision 0295), and each guest's key, an identity
    // interned to its number as `strings` and `hashes` are (decision 0391; frames retired, 0439).
    "object_segments",
    // The sum of the bytes of the store's files its rows name (`bytes`), kept by their triggers: the store's
    // bookkeeping its capacity check reads in one row, as `store_state` is.
    "store_bytes",
    "guest_keys",
    "push_pending",
    "rows",
    "git_alias",
    "git_trees",
    "git_tree_entries",
    "snapshots",
    "snapshot_files",
    "workspaces",
    // A store session per durable owner (decision 0450 §2): which data the store keeps.
    "store_sessions",
    // The archive of aged sources and tapes (decision 0450 step 4): their bytes, compressed.
    "object_archive",
    "workspace_overlay",
    "analysis_scope_manifest",
    // The same table, rebuilt once without its key to the corpus runs' retired manifests table (t33 step 3).
    "analysis_scope_manifest_new",
    "analysis_scope_snapshot",
    "analysis_scope_generation",
    "analysis_directory_acquisition",
    "analysis_scope_workspace_snapshot",
    "analysis_scope_collect",
    "analysis_scope_release",
    // Pending acquisitions and the scope, run, and snapshot facts published together on success.
    "analysis_scope_pending",
    "analysis_history_scope",
    "analysis_scope_run",
    "analysis_run_workspace_snapshot",
    // Index of each history scope's stop ancestors, populated on insert and removed by foreign-key cascade.
    "analysis_history_ancestor",
    "node",
    "tape",
    "node_type",
    // A space's kept facts (decisions 0401, 0456): which files its chain has.
    "facts_chain",
    // The per-file memo's entries (decision 0240 §4): where each one's bytes are in the pack beside the store, and the
    // packs. They replace the memo's frames (`local`, `local_out`): the same entries, no new cache.
    "memo_entries",
    "memo_packs",
    // The observer's own journal (decision 0433): the paths its listings named changed, by generation. What it
    // observed, as `samples` are measurements.
    "observed_changes",
    // The executor's measured jobs (decision 0100 §14), the cost model's data: kept as the measurements they are.
    "samples",
    // The SQL executor's planning observations (`costs::sql_plans`), its plan model's data: measurements, as `samples`.
    "sql_plan_observations",
    // The kernels' forms per machine (decision 0202): each compiled or interpreted, its compile time, what it missed;
    // measurements of the machine, as `samples`, ranked for the upkeep job that compiles them.
    "kernel_forms",
    // Each program's measured steps per unit of size, and its overruns (decision 0334): what a task's budgets are
    // predicted from (`evaluation_costs`); measurements, as `samples`.
    "program_steps",
    // The join steps' estimates and what they made (decision 0354, `costs::join_steps`): the learned correction's
    // data, measurements, as `samples`.
    "join_steps",
    "{p}_out in code_rule_dsl/logic/native.rs",
    "{p}_out in code_rule_dsl/logic/native/extension.rs",
    "{} in code_rule_dsl/logic/plan.rs",
    "{0} in code_rule_dsl/logic/plan.rs",
    "{r}__m in code_rule_dsl/logic/plan.rs",
    "delta_{r} in code_rule_dsl/logic/plan.rs",
    "lfx_{rel}_{kind} in code_rule_dsl/logic/plan.rs",
];
/// Tables made and dropped inside one statement, one lab or one older pipeline's query.
const SCRATCH: &[&str] = &[
    // The device parity tests' temporary inputs and heads (`setfix/device/parity.rs`, a `#[cfg(test)]` module the
    // file filter cannot leave out by name).
    "ia", "ib", "ic", "iz", "io", "ie", "dn", "sn", "sm", "sp", "h0",
    "x",
    "t",
    "input",
    "value",
    "events",
    "owners",
    "meta",
    "rdl_int",
    "rerail_capture",
    "rerail_terminal_match",
    "capture_tapes",
    "stat_meta",
    "stat_col",
    "stat_kind",
    "stat_edge",
    "stat_val",
    "stat_docrange",
    "{table} in code_rule_dsl/logic/native/setfix/lab.rs",
    // The slice's run: the documents whose kept rows it does not read, and the memo's rows of the documents it
    // reused (`slice::kept::views`), beside the kept ones it reads in place.
    "slice_fresh",
    "{} in code_rule_dsl/slice/kept.rs",
    // A test's in-memory input (`plan/acyclic/queries.rs`).
    "facts",
];
/// Caches between runs not yet facts: (table, the 0104 step that moves it).
const NOT_YET_TABLES: &[(&str, &str)] = &[];
/// The pinned size of `NOT_YET_TABLES`: lowered by each move, never raised. Raised once, 61 to 62, by the merge of
/// the cost classifier's per-machine `models` (2026-11-10), which a move to facts has yet to take; back to 61 once a
/// merge took one out (2026-11-12); 58 when the cross-file memo's three tables went (decision 0450 §3, 2026-11-19); 57 when `local_check_results`, which nothing wrote, went (0450 step 2); 56 when
/// `corpus_stats` went, a corpus file's content the observer's answer (t33 K2, 2026-11-21); 54 when the observer's
/// answers and settings (`observed`, `observer_meta`) became kept facts of the content store (t33 K2); 49 when the
/// slice's last run per scope became kept facts of the scope's space (t33 step 3), and `slice_fresh` was found to be
/// the run's scratch; 48 when the Neural Engine's compiled models became kept facts, their archives sources (t33 step 6); 45 when
/// the compiled plans, the statistics they read and their feedback became kept facts (t33 step 6); 39 when the facts
/// memo's last users became kept facts and its three tables went (and the sweep of its retired schemas), with the workspace pipeline's result pages and the
/// predecessor's tree result segments, which nothing called outside their tests (t33 step 3); 33 when the workspace's
/// results, their catalogs and checks and its completed directories became entries of the per-file memo (t33 step 8); 31
/// when the fact relations' column statistics went, which nothing wrote but the demand's terminal estimate, now a kept
/// fact (t33 step 6); 30 when the corpus path's statistics (`stat_blob`) became kept relations, one partition a memo
/// plan (t33 step 6); 14 when the prefilter's per-tape access paths, its store-wide counts and both vocabularies became
/// kept facts of the store, read through virtual tables of their names (t33 steps 6 and 7); 13 when the search index
/// did (t33 step 7); 12 when the observer's run records (the Git files' listing, the cone's rounds, the Git functors'
/// answers, the constants, the whole-run cutoff) became kept facts of the observer's space (t33 step 1); 9 when the
/// derivation graph (names' bindings, derivations and their inputs) became kept facts of the store, read through virtual
/// tables of their names (t33 step 1); 8 when the cost model saved per machine became a kept fact of the statistics' store
/// (`costs::models`, t33 step 6); 0 when the corpus runs' eight tables (roots, manifests and their plans, live
/// tapes, plans and their relations, the state and the last decision) became kept facts of the store, read through
/// virtual tables of their names (t33 step 3).
const NOT_YET_TABLES_PIN: usize = 0;

/// Maps (file, static) that keep nothing for later use: registries of open things, queues, switches, profiling, and
/// the engine's own facts in memory within a run.
const STATE: &[(&str, &str)] = &[
    // What a crate above registers at load, as the crate split made them (a function or a device, set once).
    ("code_rule_dsl/logic/costs/join_steps.rs", "INSTALL"),
    ("code_rule_dsl/logic/strings.rs", "FUNCTORS"),
    ("code_rule_dsl/logic/strings/functions.rs", "PY_REPR"),
    ("code_rule_dsl/logic/strings/functions.rs", "TO_PRECISION"),
    // The guests this thread's runs make while a `Recording` lives (decision 0725), read back to place their
    // findings in the file: state of the run in progress, gone when the recording ends.
    ("code_rule_dsl/logic/plan/corpus/guests.rs", "RECORDED"),
    // The rule being compiled: the step that first bound each slot, for a refusal's message.
    ("code_rule_dsl/logic/native/setfix/device.rs", "BINDER"),
    // What registers at load: the world's files with the answerers installed, and the record's kinds' applies.
    ("code_rule_dsl/logic/rr/lower.rs", "ALL"),
    ("content_store/record.rs", "KINDS"),
    // This thread's run's binding (CPU or Metal).
    ("code_rule_dsl/logic/device/binding.rs", "Device"),
    // This thread's run's frame keys while the run is under way, for its manifest to name: the run's binding.
    ("code_rule_dsl/logic/plan/corpus/reuse.rs", "RunFrame"),
    // Profiling: the placements a recording run made, and the writer's jobs by kind.
    ("code_rule_dsl/logic/plan/placement.rs", "Recording"),
    // The coverage check's census of the shipped rule files, read once by a test process.
    // A rule's pattern compiled on this thread (decision 0161's group patterns, where `GROUPS` was): the in-memory form of
    // the rule's own text, made again from it; compiling a regex is cheap, so nothing is written (t33 step 7).
    ("code_rule_dsl/logic/strings/functions.rs", "CACHE"),
    // A production's profiling counter's name, made once per name: a counter, not a result (t33 step 7).
    // A test thread's prepared programs (`with_prepared`): the in-memory copy of their pointers' kept facts and their
    // texts' sources, read back from them by a new process (t33 step 2).
    ("code_rule_dsl/logic/plan/corpus.rs", "PREPARED"),
    ("code_rule_dsl/text.rs", "NAMES"),
    ("code_rule_dsl/logic/plan/coverage.rs", "CENSUS"),
    // The process's interned relation names (`front::Name`): one allocation per distinct name, not a result kept.
    // The relations' numbers (decision 0209 step 1, `table::rel_id`): an interner as `TABLE`, one number per name.
    // Decision 0203: the batch predictor a crate above registers (`joins::set_pricer`), the wider searches queued for
    // the idle `join-search` upkeep job, and that job's one registration.
    // Decision 0203's feedback as measured: each line's notes, exact pair statistics, proposals and trials, written
    // back with the kept plans (`joins::to_store`) and read from them; measurements, as the cost model's `FITTED`.
    // The gate of the RERAIL_* switches (`corpus::switches`): its readers, writer and waiters, no value kept.
    ("code_rule_dsl/logic/plan/corpus/switches.rs", "STATE"),
    // The SQL executor's plan model, fitted from `sql_plan_observations`, and the observations queued for writing.
    // The join steps submitted at their lines' ends, queued for the cost statistics' writer (decision 0354).
    // The SQL lane's executor, and the work a thread's device wave runs when flushed (`lanes::wave`).
    ("code_rule_dsl/logic/lanes.rs", "DEFERRED"),
    // The programs of a run's phases prepared ahead (decision 0734), bound in its context and dropped at its end: the
    // run's own in-memory work, as its prepared programs are, not a result kept.
    ("code_rule_dsl/logic/plan/corpus/phases.rs", "Ahead"),
    // The device's waves on this thread (decision 0113 §3; the open one is the job's, `lanes::OPEN`): the waves
    // flushed, the strata waiting for theirs; and the rule being compiled's arena-text slots and its own relation's
    // symbol slots (`OWN_SYMS`). State of the run, not a result kept.
    ("code_rule_dsl/logic/native/setfix/device.rs", "FLUSHED"),
    ("code_rule_dsl/logic/native/setfix/device.rs", "SUSPENDED"),
    ("code_rule_dsl/logic/native/setfix/device.rs", "ARENA"),
    // As `ARENA`: the slots of the rule this thread is compiling, scratch of `compile`, not a result kept.
    ("code_rule_dsl/logic/native/setfix/device.rs", "OWN_SYMS"),
    ("code_rule_dsl/logic/native/setfix/device.rs", "NODE_TEXT_OF"),
    // A test hook's record of the indexes a stratum's own batch built (decision 0730): what tests read, not a result kept.
    ("code_rule_dsl/logic/native/setfix/device.rs", "STRATUM_BUILDS"),
    // The join lab's watch of a replay's strata on this thread: a measuring aid's callback, not a result kept.
    ("code_rule_dsl/logic/native/setfix/replay.rs", "WATCH"),
    // The job's open device submission its strata share (`lanes::open`): an open thing, as `WAVE`.
    ("code_rule_dsl/logic/lanes.rs", "OPEN"),
    ("code_rule_dsl/logic/lanes.rs", "DONE"),
    ("code_rule_dsl/logic/lanes.rs", "QUEUED"),
    // The mixed index spike's per-thread counters (the shape grown wave by wave): a measurement, not a result kept.
    ("code_rule_dsl/logic/native/setfix.rs", "GROWN"),
    ("code_rule_dsl/logic/native/setfix.rs", "VARIANTS"),
    // The entry of the walk a caller starts (`RERAIL_PROF`): a switch the caller sets and the walk takes.
    ("code_rule_dsl/logic/native/setfix.rs", "WALK_ENTRY"),
    // The relations whose first row out of their plan's order a verify run said (`order_violated`, AD-012): each said
    // once, not a result kept.
    ("code_rule_dsl/logic/native/setfix.rs", "SAID"),
    // Profiled: why the writer running on this thread plans no run of an order (AD-010), set and read within its own
    // write: a reason given, not a result kept.
    ("code_rule_dsl/logic/native/setfix.rs", "WHY_UNPLANNED"),
    // A thread's last directory of an arena's runs, read again while no atom was added (`made_texts`): where the
    // runs are, the arena's own, not a result kept.
    ("code_rule_dsl/logic/native/setfix/class_site.rs", "MADE_TEXTS_DIR"),
    // The cone baseline lab's capture (`RERAIL_CONE_CAPTURE`): each run's atoms and capture tables, a measuring aid, not a result kept.
    ("code_rule_dsl/logic/native/setfix.rs", "ATOMS"),
    ("code_rule_dsl/logic/native/setfix.rs", "DONE"),
    ("code_rule_dsl/logic/native/setfix.rs", "JOINS"),
    ("code_rule_dsl/logic/native/setfix.rs", "LAST_ATOMS"),
    ("code_rule_dsl/logic/native/setfix.rs", "LAST_TEXT"),
    ("code_rule_dsl/logic/native/setfix.rs", "NAMED"),
    ("code_rule_dsl/logic/native/setfix.rs", "PENDING"),
    ("code_rule_dsl/logic/native/setfix.rs", "READS"),
    ("code_rule_dsl/logic/native/setfix.rs", "SEEN"),
    ("code_rule_dsl/logic/native/setfix/class_site.rs", "SEEN"),
    // The current phase name while profiling (`plan.rs`), a diagnostic, not a result kept.
    ("code_rule_dsl/logic/plan.rs", "PHASE"),
    // Reusable scratch buffer for memo probe lookups (`memo.rs`): storage, not a result kept.
    ("code_rule_dsl/logic/plan/corpus/memo.rs", "PROBE_SCRATCH"),
    // Session-bound phase export & grouping caches (decisions 0728, 0442), scoped to a single session/check.
    ("code_rule_dsl/logic/plan/corpus/phases.rs", "PhaseExportsCache"),
    ("code_rule_dsl/logic/rr.rs", "GroupingCache"),
    // Transaction commit callbacks (`connection.rs`) and per-thread write-back handle (`write_back.rs`): live state, not cached results.
    ("content_store/connection.rs", "AFTER_COMMIT"),
    ("content_store/write_back.rs", "OWN_WRITER"),
    // A test process's own tape cache path (`corpus::test_tape_cache`): where the store is, not a result kept.
    ("code_rule_dsl/logic/plan/corpus/base.rs", "PATH"),
    ("code_rule_dsl/logic/native/setfix/device.rs", "LAST"),
    // The walked joins' dump (`RERAIL_CLASS_DUMP`, the join lab's input): its directory and its open files, a
    // measuring aid's output, not a result kept.
    ("code_rule_dsl/logic/native/setfix/walked.rs", "DIR"),
    ("code_rule_dsl/logic/native/setfix/walked.rs", "FILES"),
    ("code_rule_dsl/logic/native/setfix/walked.rs", "OVER"),
    // core.rerail's declarations (decision 0161), read once from the engine's own library text: not a result kept.
    ("code_rule_dsl/logic/rr/lower/core.rs", "DECLS"),
    // core.rerail's declarations' column types (`place_type::core_decls`), read once from the library text: not a result kept.
    ("code_rule_dsl/logic/rr/place_type.rs", "DECLS"),
    // core.rerail's `.keyed` relations and a document's own facts (the document rules' lints, decision 0729), read once
    // from the library text: not a result kept.
    ("code_rule_dsl/logic/rr/document_rules.rs", "KEYED"),
    ("code_rule_dsl/logic/rr/document_rules.rs", "BASE"),
    // This thread's zstd decompression context (decision 0161): an open thing, not a result.
    ("content_store/compression.rs", "DECODER"),
    // The store handles open in this process, by path (decision 0161): a registry of open things.
    ("code_rule_dsl/logic/plan/choices.rs", "DurableSide"),
    ("code_rule_dsl/logic/plan/corpus/base.rs", "TEST_TAPE_CACHE"),
    // A test's own store, the template's path and the threads said to ask off a test's (`test_store`): which files
    // the tests' stores are, not results.
    // The caller's options for its runs' inputs (`--facts`, `--require-facts`, `--base`; decision 0442).
    ("code_rule_dsl/logic/plan/corpus/inputs.rs", "Options"),
    // The harness folders already made private this process (decision 0574): which folders, not results.
    ("code_rule_dsl/logic/plan/corpus/test_store.rs", "DONE"),
    ("code_rule_dsl/logic/plan/corpus/test_store.rs", "Handed"),
    ("code_rule_dsl/logic/plan/corpus/test_store.rs", "OWN"),
    ("code_rule_dsl/logic/plan/corpus/test_store.rs", "PATH"),
    ("code_rule_dsl/logic/plan/corpus/test_store.rs", "SAID"),
    ("code_rule_dsl/logic/plan/corpus/test_store.rs", "SINKS"),
    // The dialect of each run under way and how many of the other dialects' files it read as text (`corpus::lane`,
    // decision 0767): the run's context, gone when it ends.
    ("code_rule_dsl/logic/plan/corpus/lane.rs", "RUNS"),
    // The stores this process owns or was refused, with their held locks, and the slot it took of each base store
    // (`corpus::owner`): which files are this process's, not results.
    ("code_rule_dsl/logic/plan/corpus/owner.rs", "CLAIMS"),
    // Profiling totals, consumed and cleared by each report; no reusable results.
    ("code_rule_dsl/logic/plan/corpus/phases.rs", "HandedDown"),
    // Phase 1's exports while the run that ran it is under way: the run's own facts, gone when it ends.
    ("code_rule_dsl/logic/plan/corpus/phases.rs", "HeldPhaseOne"),
    ("code_rule_dsl/logic/plan/corpus/phases.rs", "Phases"),
    // The run's stages (decision 0709) while the run is under way: its own program's parts, gone when it ends.
    ("code_rule_dsl/logic/plan/corpus/phases.rs", "Stages"),
    // The keys the run's phases declare for their exports (decision 0705), bound while the run is under way: how its
    // readers' entries are keyed, not results.
    ("code_rule_dsl/logic/plan/phased.rs", "DeclaredKeys"),
    ("code_rule_dsl/logic/profile.rs", "Dir"),
    // The invocation's rule sources (decision 0488's report of authored joins), bound while a run profiles them.
    ("code_rule_dsl/logic/profile/author_joins.rs", "Held"),
    // Ended threads' CPU accounts and their CPU outside spans, summed for the report; no reusable results.
    ("code_rule_dsl/logic/profile.rs", "EXITED"),
    ("code_rule_dsl/logic/profile.rs", "EXITED_GAPS"),
    // Each nameless system thread's dispatch queue as last seen, naming its CPU in the report: records, no results.
    ("code_rule_dsl/logic/profile.rs", "QUEUE_LABELS"),
    // Each thread's shard of its run's profile records, merged into the run's as they are read: records, no
    // reusable results.
    ("code_rule_dsl/logic/profile.rs", "SHARD"),
    ("code_rule_dsl/logic/profile.rs", "STACK"),
    ("code_rule_dsl/logic/profile.rs", "THREADS"),
    // Each nameless system thread's dispatch queue as last seen (macOS), to name its CPU in the report.
    ("code_rule_dsl/logic/profile.rs", "QUEUE_LABELS"),
    // The frame keys of the run under way, for its manifest to name: bound while the run runs, gone when it ends.
    ("code_rule_dsl/logic/plan/corpus/reuse.rs", "RunFrame"),
    // The keys the run's phases declared on their exports (decision 0705), bound once they ran: the run's own
    // binding, gone when it ends.
    ("code_rule_dsl/logic/plan/phased.rs", "DeclaredKeys"),
    // What an asked phase's first round measured (a chunk mix's constants), bound for its rounds alone (decision
    // 0705): the rounds' own state, as a run's chunks share their first chunk's within it; gone when the rounds end.
    ("code_rule_dsl/logic/plan/corpus/phases.rs", "RoundsMeasured"),
    ("code_rule_dsl/logic/profile/memory.rs", "DOING"),
    ("code_rule_dsl/logic/profile/memory.rs", "SAMPLED"),
    // The width census's counts by relation and by span (`RERAIL_WIDTH_CENSUS`), printed at the run's end: a
    // measurement's records, no reusable results.
    ("code_rule_dsl/logic/profile/memory.rs", "BY_NAME"),
    ("code_rule_dsl/logic/profile/memory.rs", "BY_SPAN"),
    // The world's rows (`rr::lower::World`), made once the languages are installed: a registry of what is
    // installed, as `FUNCTORS`.
    ("code_rule_dsl/logic/rr/lower.rs", "ALL"),
    ("code_rule_dsl/logic/rr.rs", "CORE"),
    ("code_rule_dsl/logic/rr.rs", "READS"),
    // `core.rerail`'s columns declared `node` (`core_node_columns`): read off its text once, as `CORE`, the same for every run.
    ("code_rule_dsl/logic/rr.rs", "NODES"),
    // `core_names` less 0174's on-request relations: a set of the engine's own, as `CORE`, the same for every run.
    ("code_rule_dsl/logic/rr.rs", "SHAPE"),
    // The kind set rules (0701 §5.1): a program of the engine's own files, lowered once, as `CORE`, the same for
    // every run.
    ("code_rule_dsl/logic/rr.rs", "RULES"),
    // A thread's connection for rules passes (0701 §5.1): scratch, its inputs bound and its relations forgotten
    // within each run, nothing kept from one run for another.
    ("code_rule_dsl/logic/plan/corpus/preparation/rules_pass.rs", "ENGINE"),
    // The frame keys of the run under way (`reuse::Naming`), bound to the run's context for its manifest to name: the
    // run's own, gone with it, nothing kept for another.
    ("code_rule_dsl/logic/plan/corpus/reuse.rs", "RunFrame"),
    // The profiler's labels of the system's dispatch queues by thread port (macOS), noted as it samples: a measurement's,
    // never a result.
    ("code_rule_dsl/logic/profile.rs", "QUEUE_LABELS"),
    // The library images shipped beside the executable (0264), read once: an input, as `CORE`'s core.rerail, no result.
    ("code_rule_dsl/logic/rr/images.rs", "SHIPPED"),
    // The rule files' entries a thread read before its run (0275), taken by the run's manifest: a queue.
    ("code_rule_dsl/logic/plan/corpus/combined.rs", "READ_BEFORE"),
    // rerail's own files the process names to its observers (0284): a registry.
    // Profiling (0288): the command's clocks, the process's start, the run thread's phases, each step's decisions.
    ("code_rule_dsl/logic/profile.rs", "COMMAND"),
    ("code_rule_dsl/logic/profile.rs", "DECIDING"),
    ("code_rule_dsl/logic/profile/life.rs", "ENTERED"),
    // Each database file's identity, read once a file: a registry, as CANONICAL is.
    ("content_store/compression.rs", "ENCODER"),
    ("content_store/connection.rs", "ATTEMPT_WAITED"),
    ("content_store/connection.rs", "BUSY_ATTEMPT_HOOK"),
    ("content_store/connection.rs", "BUSY_DEADLINE_OVERRIDE"),
    ("content_store/connection.rs", "BUSY_TIMEOUT_OVERRIDE"),
    ("content_store/connection.rs", "BUSY_WAIT_HOOK"),
    ("content_store/connection.rs", "CONNECTION_FUNCTIONS"),
    ("content_store/connection.rs", "OPERATION_WAITED"),
    ("content_store/connection.rs", "THREAD_CONNECTIONS"),
    ("content_store/connection.rs", "WAIT_SPENT"),
    // The spaces the open write transaction has written once (decision 0677 fix 3: one sweep a space a transaction),
    // cleared when its scope closes: state of an open thing, kept for no later use.
    ("content_store/connection.rs", "WRITTEN_SPACES"),
    // A switch: testing mode's store (decision 0130).
    ("code_rule_dsl/logic/plan/corpus/base.rs", "UseStore"),
    // Phase 1's runs within one batch of policies over one tree, dropped with it: nothing kept past the batch.
    ("code_rule_dsl/logic/plan/corpus/phases.rs", "BatchUnderWay"),
    // A registry of an open thing: the holders of the rule files' shared tape-cache handle, and the handle.
    ("code_rule_dsl/logic/plan/corpus/phases.rs", "ReadingUnderWay"),
    // The journal's open streams, one a root (decision 0105): open things.
    // A job's own plans and observations (decisions 0113, 0116), taken into the run's as the job ends: the run's own
    // state on the job's thread, gone with it.
    ("code_rule_dsl/logic/plan/search.rs", "OWN_PLANS"),
    ("code_rule_dsl/logic/plan/search.rs", "OWN_PLANNED"),
    ("code_rule_dsl/logic/plan/keeps.rs", "OWN_OBSERVED"),
    ("content_store/reclamation.rs", "EXECUTED_COLLECT_SQL"),
    ("content_store/prefilter.rs", "REJECT_TERM"),
    ("content_store/schema.rs", "SCHEMA_OBJECTS"),
    ("content_store/snapshots.rs", "AFTER_GIT_TREE_TRANSACTION"),
    // The session this thread's runs are runs of (decision 0204): the caller's handle, set and taken back by it. A
    // session is its store and connections, open things (t33 step 3): its runs keep their results as kept facts.
    ("code_rule_dsl/logic/plan/corpus/session.rs", "InSession"),
    // The record kinds' applies, registered at load.
    ("content_store/record.rs", "KINDS"),
    // The evaluation of a Git revision the run reads (`strings::git::Evaluation`), bound by its scope.
    ("code_rule_dsl/logic/strings/git.rs", "GitEvaluation"),
    // The invoking audit's store path while its inventory program runs.
    ("code_rule_dsl/logic/plan/corpus/base.rs", "SelectedStore"),
    // The unfiltered files of each root for one observer batch, dropped with the request.
    ("code_rule_dsl/logic/plan/corpus/base.rs", "BatchListings"),
    // The engine's own answers (`rr::lower::World`), listed once from its constants.
    ("code_rule_dsl/logic/rr/lower.rs", "ENGINE"),
    // A run's plans, its derived values and its observed keeps, in the run's context (decisions 0038, 0113, 0301),
    // each made empty at the run's start and gone at its end: across runs, plans and their feedback are the store's
    // kept facts (`compiled_plans`, `plan_feedback`, t33 step 6), a session's runs' as a new process's (t33 step 3).
    ("code_rule_dsl/logic/plan/base.rs", "KeptPlans"),
    ("code_rule_dsl/logic/derived.rs", "Memoized"),
    ("code_rule_dsl/logic/plan/keeps.rs", "ObservedAt"),
    // Switches: the run's key checking, read once from its setting; the class site's mode bound for a run's scope
    // (`with_mode`, the relational lab's walk-or-class switch).
    ("code_rule_dsl/logic/native/setfix.rs", "MODE"),
    ("code_rule_dsl/logic/native/setfix/class_site.rs", "Forced"),
    // Measuring aids: the orders rows settled as they came were found in (the lab's print), the class capture's
    // files taken so far (`class_site::capture`), and the set heads' dedups as their selector chose them (a profile's).
    ("code_rule_dsl/logic/native/setfix.rs", "SETTLE_ORDERS"),
    ("code_rule_dsl/logic/native/setfix/class_site.rs", "TAKEN"),
    ("code_rule_dsl/logic/native/setfix/device.rs", "CHOSEN"),
    // Bookkeeping of the device's waves: join class strata parked until their wave completes, and each wave's class
    // launches (as `SUSPENDED`): no relation's rows.
    ("code_rule_dsl/logic/native/setfix/device.rs", "CLASS_SUSPENDED"),
    ("code_rule_dsl/logic/native/setfix/device.rs", "WAVE_CLASSES"),
    // A run's context, bound while it runs and gone at its end (decision 0442): the strata loop's program and its
    // strata's ancestors (0742 §2); the stages' shared inners and their rows made in the runs under way (0734), and a
    // test's count of their evaluations; the relations a stage keeps whole for its readers.
    ("code_rule_dsl/logic/plan.rs", "StrataSeen"),
    ("code_rule_dsl/logic/plan/corpus/phases.rs", "SharedInners"),
    ("code_rule_dsl/logic/plan/corpus/phases.rs", "StageMemo"),
    ("code_rule_dsl/logic/plan/corpus/phases.rs", "StagesEvaluated"),
    ("code_rule_dsl/logic/plan/demand.rs", "KeptWhole"),
    // The order check's relations already reported (`order_violated`, RERAIL_ORDER_VERIFY: the first row out of order
    // of each said once), and why this thread's writer plans no run (profiled): diagnostics, not a result kept.
    ("code_rule_dsl/logic/native/setfix.rs", "SAID"),
    ("code_rule_dsl/logic/native/setfix.rs", "WHY_UNPLANNED"),
    // This thread's last directory of an arena's runs, read again only while the arena has no atom it did not: the
    // arena's own runs as laid out, not a result kept.
    ("code_rule_dsl/logic/native/setfix/class_site.rs", "MADE_TEXTS_DIR"),
    // The kept puts' reuse spike (RERAIL_KEPT_REUSE_SPIKE): its file and the put's narrow bytes, a measuring aid.
    ("content_store/kept_facts.rs", "FILE"),
    ("content_store/kept_facts.rs", "NARROW"),
    // Compiled cone bytecode & registered executors (`cone_vm.rs`), keyed by program digest: in-memory compiled
    // form of the rule text itself (as regex `CACHE`), not a kept query result.
    ("code_rule_dsl/logic/plan/corpus/cone_vm.rs", "COMPILED_CACHE"),
    // In-flight background memo-layer writes (`memo_layer.rs`): live writer queue, not a kept result.
    ("code_rule_dsl/logic/plan/corpus/memo_layer.rs", "PENDING_WRITES"),
    // Run-scoped phase block capture and in-memory round-1 -> round-2 handoff (`phases.rs`): gone when the phase ends.
    ("code_rule_dsl/logic/plan/corpus/phases.rs", "BlockCapture"),
    ("code_rule_dsl/logic/plan/corpus/phases.rs", "RoundsMemoLayer"),
    // Check-order hint of the last changed leaf path (`reuse.rs`): accelerates exact miss checks, holds no result.
    ("code_rule_dsl/logic/plan/corpus/reuse.rs", "LAST_CHANGED_LEAF"),
];
/// Maps (file, static) that are caches not yet facts, with the 0104 step that moves each.
const NOT_YET_MAPS: &[(&str, &str, &str)] = &[];
/// The pinned size of `NOT_YET_MAPS`: lowered by each move, never raised. 7 when a rule pattern's compiled form and a
/// production's counter name were found to be state, no cache (t33 step 7, 2026-11-21); 6 when the prepared
/// programs' pointers became kept facts, the map their in-memory copy (t33 step 2); 5 when a session's runs became
/// its store's, a session its store and connections (t33 step 3); 3 when a session's plans and derived values between
/// its runs went with it (t33 step 3: its runs read the store's plans, and derive their own values, as a new
/// process's do); 0 when a run's plans, derived values and observed keeps were found to be the run's alone (no
/// session's copy of them is kept between runs: t33 steps 3 and 6).
const NOT_YET_MAPS_PIN: usize = 0;

/// The crate's source files, tests left out: a test may make what it likes.
fn files(under: &Path, out: &mut Vec<PathBuf>) {
    let Ok(dir) = std::fs::read_dir(under) else { return };
    for e in dir.flatten() {
        let p = e.path();
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if p.is_dir() {
            if name != "tests" {
                files(&p, out);
            }
        } else if name.ends_with(".rs") && name != "tests.rs" && !name.ends_with("_tests.rs") {
            out.push(p);
        }
    }
}

fn rel(p: &Path) -> String {
    rerail_store::source_tree::module_path(p)
}

/// The files of `path` in the engine's module tree (a file, or a directory's), in whichever crates keep them.
fn tree(path: &str, out: &mut Vec<PathBuf>) {
    for p in rerail_store::source_tree::source_paths(path) {
        if p.is_file() { out.push(p) } else { files(&p, out) }
    }
}

/// The source a run's kept state can live in: the content store (every table of the store a run opens) and the
/// logic engine. The older pipelines' scratch databases (`waves`, `residency`, `matcher`, `prefilter`,
/// `sql_executor`) keep nothing between runs; their tables in the store are the store's, and are checked here.
const KEPT_IN: &[&str] = &["content_store", "code_rule_dsl/logic", "code_rule_dsl/stats", "code_rule_dsl/slice.rs", "code_rule_dsl/slice"];

/// Each table a `CREATE TABLE` in `KEPT_IN` names, with the files that make it.
fn tables() -> BTreeMap<String, BTreeSet<String>> {
    let mut fs = Vec::new();
    for d in KEPT_IN {
        tree(d, &mut fs);
    }
    let re = regex::Regex::new(r"CREATE\s+(?:TEMP\s+|TEMPORARY\s+)?TABLE\s+(?:IF\s+NOT\s+EXISTS\s+)?(?:[a-z_]+\.)?([A-Za-z_{][A-Za-z_0-9{}:]*)").unwrap();
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for f in fs {
        let text = std::fs::read_to_string(&f).unwrap_or_default();
        for c in re.captures_iter(&text) {
            // A name a `format!` makes is listed with its file: `{name} in content_store/kept_strata.rs`.
            let name = if c[1].contains('{') { format!("{} in {}", &c[1], rel(&f)) } else { c[1].to_owned() };
            out.entry(name).or_default().insert(rel(&f));
        }
    }
    out
}

/// Each `static` behind a lock or a cell that holds more than a number or a flag, in the engine's run path, and each
/// value of the run's context that does (a type bound by `bind`, `bind_here`, or read by `bound`, `with_bound`;
/// decision 0442): (file, name).
fn maps() -> BTreeSet<(String, String)> {
    let mut fs = Vec::new();
    for d in ["code_rule_dsl/logic", "content_store", "code_rule_dsl/text.rs"] {
        tree(d, &mut fs);
    }
    let head = regex::Regex::new(r"^\s*(?:pub(?:\([^)]*\))?\s+)?static\s+([A-Z_][A-Z_0-9]*)\s*:").unwrap();
    let held = regex::Regex::new(r"(Mutex|RwLock|RefCell|OnceLock|LazyLock|Cell)\s*<").unwrap();
    // A plain number, flag or instant holds no result.
    let plain = regex::Regex::new(r"(Mutex|RwLock|RefCell|OnceLock|LazyLock|Cell)\s*<\s*(\(\s*\)|bool|u8|u16|u32|u64|usize|i32|i64|f64|std::time::Instant|Instant|std::time::Duration|Option<\s*(usize|u64|i64|bool|f64|std::time::Instant)\s*>|\(\s*(Option<usize>|usize|u64|f64)\s*,\s*(usize|u64|f64)\s*\))\s*>").unwrap();
    let mut out = BTreeSet::new();
    // The run's context: the types bound, each declared with its field in the module that binds and reads it.
    let binds = regex::Regex::new(r"\bbind(?:_here)?\(\s*([A-Z][A-Za-z0-9]*)[({]|\bbound::<([A-Z][A-Za-z0-9]*)>|\bwith_bound\(\|[a-z_]+: &([A-Z][A-Za-z0-9]*)\|").unwrap();
    let tuple = regex::Regex::new(r"^\s*(?:pub(?:\([^)]*\))?\s+)?struct\s+([A-Z][A-Za-z0-9]*)\((.*)\);").unwrap();
    // A record (named fields) holds more than a number or a flag.
    let record = regex::Regex::new(r"^\s*(?:pub(?:\([^)]*\))?\s+)?struct\s+([A-Z][A-Za-z0-9]*)\s*\{").unwrap();
    let flat = regex::Regex::new(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(bool|u8|u16|u32|u64|usize|i32|i64|f64|&'static str|Option<\s*(usize|u64|i64|bool|f64|&'static str)\s*>)\s*$").unwrap();
    let texts: Vec<(std::path::PathBuf, String)> = fs.iter().map(|f| (f.clone(), std::fs::read_to_string(f).unwrap_or_default())).collect();
    for (f, text) in &texts {
        let bound: BTreeSet<&str> = binds.captures_iter(text).filter_map(|c| c.iter().skip(1).flatten().next().map(|m| m.as_str())).collect();
        for l in text.lines() {
            if let Some(c) = tuple.captures(l)
                && bound.contains(&c[1].as_ref())
                && !flat.is_match(&c[2])
            {
                out.insert((rel(f), c[1].to_owned()));
            }
            if let Some(c) = record.captures(l)
                && bound.contains(&c[1].as_ref())
            {
                out.insert((rel(f), c[1].to_owned()));
            }
        }
    }
    for f in fs {
        let text = std::fs::read_to_string(&f).unwrap_or_default();
        let mut lines: Vec<&str> = text.lines().collect();
        // A file's inline tests (`#[cfg(test)] mod … {`, to its closing brace) are tests, as a test file is: blanked.
        let mut i = 0;
        while i + 1 < lines.len() {
            if lines[i].trim() == "#[cfg(test)]" && lines[i + 1].trim_start().starts_with("mod ") && lines[i + 1].trim_end().ends_with('{') {
                let mut depth = 0i64;
                let mut j = i + 1;
                while j < lines.len() {
                    depth += lines[j].matches('{').count() as i64 - lines[j].matches('}').count() as i64;
                    lines[j] = "";
                    j += 1;
                    if depth <= 0 {
                        break;
                    }
                }
                i = j;
            } else {
                i += 1;
            }
        }
        for (i, l) in lines.iter().enumerate() {
            let Some(c) = head.captures(l) else { continue };
            // The declaration up to its `=`, over a few lines.
            let decl: String = lines[i..(i + 4).min(lines.len())].join(" ");
            let decl = decl.split(" = ").next().unwrap_or("");
            if held.is_match(decl) && !plain.is_match(decl) {
                out.insert((rel(&f), c[1].to_owned()));
            }
        }
    }
    out
}

#[test]
fn every_table_is_facts_or_listed() {
    let found = tables();
    let listed: BTreeSet<&str> = FACT_STORE.iter().chain(SCRATCH).copied().chain(NOT_YET_TABLES.iter().map(|t| t.0)).collect();
    let new: Vec<String> = found.iter().filter(|(t, _)| !listed.contains(t.as_str())).map(|(t, f)| format!("{t}\t{}", f.iter().cloned().collect::<Vec<_>>().join(" "))).collect();
    assert!(new.is_empty(), "tables in no list of decision 0104 (a cache is facts: keep it as rows of a relation, not a table of its own):\n{}", new.join("\n"));
    let gone: Vec<&&str> = listed.iter().filter(|t| !found.contains_key(**t)).collect();
    assert!(gone.is_empty(), "listed tables no longer made (cut them from the list, and lower the pin if moved): {gone:?}");
    let mut seen = BTreeSet::new();
    for t in FACT_STORE.iter().chain(SCRATCH).chain(NOT_YET_TABLES.iter().map(|t| &t.0)) {
        assert!(seen.insert(*t), "{t} is in two lists");
    }
    assert_eq!(NOT_YET_TABLES.len(), NOT_YET_TABLES_PIN, "a cache table moved or added (the list may only shrink): its pin is {NOT_YET_TABLES_PIN}, the list {}", NOT_YET_TABLES.len());
}

#[test]
fn every_kept_map_is_state_or_listed() {
    let found = maps();
    let listed: BTreeSet<(String, String)> =
        STATE.iter().map(|(f, s)| (f.to_string(), s.to_string())).chain(NOT_YET_MAPS.iter().map(|(f, s, _)| (f.to_string(), s.to_string()))).collect();
    let new: Vec<String> = found.difference(&listed).map(|(f, s)| format!("{f}\t{s}")).collect();
    assert!(new.is_empty(), "maps in no list of decision 0104 (a result kept for later use is facts, not a map of its own):\n{}", new.join("\n"));
    let gone: Vec<String> = listed.difference(&found).map(|(f, s)| format!("{f}\t{s}")).collect();
    assert!(gone.is_empty(), "listed maps no longer there (cut them from the list, and lower the pin if moved):\n{}", gone.join("\n"));
    assert_eq!(NOT_YET_MAPS.len(), NOT_YET_MAPS_PIN, "a cache map moved or added (the list may only shrink): its pin is {NOT_YET_MAPS_PIN}, the list {}", NOT_YET_MAPS.len());
}
