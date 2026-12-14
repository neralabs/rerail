//! What a run keeps on its thread, and what a job on another thread takes from it (O-run-state-threads, decision
//! 0192).
//!
//! The engine keeps a run's context in thread-locals: how deep the run is nested, the phases under way, the kept
//! plans, the profile, the device binding. A job that runs part of the run on another thread (`threads::Jobs::spawn`,
//! `threads::beside`) must see the same context, or a nested run there would act as an outermost one: take the
//! session's switches again, see no phase under way, plan without the run's kept plans.
//!
//! Every thread-local of the engine's source (`native/src`, `native/crates/*/src`) is listed in [`STATE`] with its
//! class:
//!
//! - **Carried**: the run's context. [`Carry::here`] takes it on the caller's thread and [`Carry::enter`] puts it
//!   on a job's thread while the job runs, then puts back what that thread had (a pool thread may take a job of
//!   another run while it waits). Since decision 0442 that is the run and its context (`rerail_context`'s `RUN` and
//!   `CONTEXT`): every setting and shared value of an extent of the run is a binding in the context, which the job
//!   reads as its caller does. What stays a part here is a job's own buffer (its plans, its observations, its test's
//!   store), merged into the run's as the job ends.
//! - **Thread**: correct on whichever thread reads it: caches whose every entry is the same on any thread, counts
//!   of a thread's own work, a thread's own connections, codecs, device queue and open spans.
//! - **Call**: the state of one call in progress, set and read within it on the thread that runs it. A call that
//!   hands its work to another thread must carry it, and the state moves to **Carried**.
//! - **Outermost**: read and written only by a thread's outermost run (a session's state between its runs). A nested
//!   run, on any thread, never touches it.
//! - **NotYet**: the run's context, not carried yet. A job does not see it. The list is pinned and may only shrink.
//!
//! Thread-locals declared for tests alone (under `#[cfg(test)]` or `#[cfg(any(test, feature = "test-hooks"))]`, or
//! in a test file) are left out: a test sets them on its own thread.
//!
//! The tests below read the source: every thread-local is listed, every listed one exists, and every **Carried**
//! one is taken by [`Carry::here`]. `scripts/check/check_thread_state.py` refuses a commit that adds an unlisted
//! thread-local, before it is made.

use std::any::Any;

/// How a job on another thread treats a thread-local ([module docs](self)).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class {
    Carried,
    Thread,
    Call,
    Outermost,
    NotYet,
}
use Class::*;

/// Every thread-local outside the tests: `(file under native/, name, class, why)` (Carried ones need no why: they
/// are carried).
pub const STATE: &[(&str, &str, Class, &str)] = &[
    ("crates/setfix/src/code_rule_dsl/logic/native/setfix/replay.rs", "WATCH", Thread, "the join lab's watch of a replay's strata run on this thread (a measuring aid: its sampler and counters), set and told on that one thread"),
    ("crates/blocks/src/census.rs", "ID", Thread, "this thread's number in the anonymous room's census (a measuring aid, off by default)"),
    ("crates/blocks/src/census.rs", "N", Thread, "the census's next thread number, read once by `ID`'s first use on a thread"),
    ("crates/blocks/src/maps.rs", "STACK", Thread, "this thread's handle on its stack's room (`scratch::StackRoom`): the same on any thread"),
    ("crates/blocks/src/maps.rs", "WITHIN", Call, "the owner's room of the structures a call makes while it runs (`maps::within`); work it hands to another thread takes that thread's stack"),
    ("crates/blocks/src/maps.rs", "LONG", Thread, "this thread's long-lived room (`long::LongRoom`, `maps::long`): what outlives the work it is made in"),
    ("crates/blocks/src/scratch.rs", "ID", Thread, "this thread's number, the owner a stack's regions are popped by"),
    ("crates/blocks/src/scratch.rs", "LARGE_ROOM", Thread, "this thread's free-listed blocks for its large regions (`maps::FreeRoom::large`)"),
    ("crates/blocks/src/scratch.rs", "HOLDING", Call, "`holding`'s depth on this thread: while a holding call runs, a settle keeps the pages it pops"),
    ("crates/tape_format/src/lib.rs", "FREE", Thread, "this thread's freed tape buffers, at most `FREE_MAX` of each: storage the next write on this thread reuses"),
    ("crates/tape_format/src/lib.rs", "NODE_AT_A_TIME", Thread, "a test's switch on its own thread: format 17's windows given a node at a time, a run's bytes' reference"),
    ("crates/tape_format/src/newlines.rs", "WORDS", Thread, "this thread's words of line ends (`index_into`): storage each source's pass on this thread reuses"),
    ("crates/tape_format/src/writer16/g17.rs", "OPEN_AFTER", Thread, "`State::run17`'s nodes open after its run: storage its next run on this thread reuses"),
    ("crates/tape_format/src/writer16/g17.rs", "RUN_COLUMNS", Thread, "`State::run17`'s columns of its nodes' parents, places and lines: storage its next run on this thread reuses"),
    ("crates/blocks/src/scratch.rs", "THREAD", Thread, "this thread's stack (decision 0342, amended 2026-11-24): its small structures' and its scratch uses' memory"),
    ("crates/corpus_prep/src/code_rule_dsl/logic/plan/corpus/preparation/rules_pass.rs", "ENGINE", Thread, "this thread's own connection for rules passes (0701 §5.1): each run binds its inputs and forgets its relations"),
    ("crates/c_directives/src/expand.rs", "JIT", Thread, "this thread's Cranelift code of the process's pp words (0348), without a rustc build of them; the same on any thread"),
    ("crates/join_site/src/head.rs", "SEEN_TABLES", Thread, "this thread's tables of a wave's rows seen, given back zeroed: storage the next wave on this thread reuses"),
    ("crates/join_chunk/src/lib.rs", "POOL", Thread, "this thread's chunks given back: storage the next chunk on this thread reuses"),
    ("crates/setfix/src/code_rule_dsl/logic/native/setfix.rs", "WHY_UNPLANNED", Call, "why the writer running on this thread plans no run of an order (AD-010), profiled: set and read within that writer's write"),
    ("crates/setfix/src/code_rule_dsl/logic/native/setfix/class_site.rs", "MADE_TEXTS_DIR", Thread, "this thread's last directory of an arena's runs, read again while no atom was added: the arena's runs, the same on any thread"),
    ("crates/jp_keyed/src/lib.rs", "PLACES", Thread, "this thread's probe places (`Places`), zeroed once: storage each probe on this thread reuses"),
    ("crates/atoms/src/lib.rs", "SEGMENT_BYTES_TEST", Thread, "a test's smaller `SEGMENT_BYTES` on its own thread"),
    ("crates/corpus_memo/src/code_rule_dsl/logic/plan/corpus/memo.rs", "PROBE_SCRATCH", Thread, "this thread's reusable key and range scratch buffers for memo probes"),
    ("crates/plan_search/src/code_rule_dsl/logic/plan/search.rs", "SPECULATIVE_PLANS", Call, "whether this thread is planning speculatively (`with_speculative_plans`): set and cleared within that call"),
    ("crates/planner/src/code_rule_dsl/logic/plan.rs", "PHASE", Thread, "this thread's CPU time per planning phase (measuring aid)"),
    ("crates/setfix/src/code_rule_dsl/logic/native/setfix.rs", "LAST_TEXT", Call, "the last text a function step made on this thread, for a read whose value holds none"),
    ("crates/store/src/content_store/connection.rs", "AFTER_COMMIT", Thread, "callbacks queued to run once this thread's writer batch commits (`after_commit`)"),
    ("crates/store/src/content_store/write_back.rs", "OWN_WRITER", Thread, "the store writer whose thread this is (`start_writer`)"),
    ("crates/tests_tape/src/code_rule_dsl/tape/libfuzzer_tape.rs", "READERS", Thread, "this thread's libfuzzer tape readers"),
    ("crates/ukl_aot/src/exits_lanes_w32.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_aot/src/exits_lanes_w8.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_aot/src/label_leaves_w32.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_aot/src/label_parents_w32.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_aot/src/mix_lanes_w32.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_aot/src/mix_lanes_w8.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_aot/src/nearest_jump_w32.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_aot/src/nearest_jump_w8.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_aot/src/parent_back_w32.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_aot/src/parent_back_w8.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_aot/src/parent_group_w32.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_aot/src/parent_group_w8.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_aot/src/parent_link_w32.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_aot/src/parent_link_w8.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_aot/src/parent_step_w32.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_aot/src/parent_step_w8.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_aot/src/slots_chain_w8.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_aot/src/slots_each_w8.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_aot/src/slots_ret_w8.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_aot/src/wide_lanes_w32.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_aot/src/wide_lanes_w8.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/delta/shared.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/delta/wave_wave_map_count.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/delta/wave_wave_map_write.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/delta_avx2/shared.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/delta_avx2/wave_wave_map_count.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/delta_avx2/wave_wave_map_write.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/delta_avx512/shared.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/delta_avx512/wave_wave_map_count.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/delta_avx512/wave_wave_map_write.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/delta_sve2/shared.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/delta_sve2/wave_wave_map_count.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/delta_sve2/wave_wave_map_write.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/delta_wasm/shared.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/delta_wasm/wave_wave_map_count.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/delta_wasm/wave_wave_map_write.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest/bagRowsBatchKernel.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest/getPartitionSplitsOrdinalBatchKernel.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest/getPartitionSplitsSubsetBatchKernel.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest/shared.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest/testFeatureBatchKernel.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest/updateBucketsBatchKernel.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest_avx2/bagRowsBatchKernel.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest_avx2/getPartitionSplitsOrdinalBatchKernel.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest_avx2/getPartitionSplitsSubsetBatchKernel.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest_avx2/shared.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest_avx2/testFeatureBatchKernel.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest_avx2/updateBucketsBatchKernel.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest_avx512/bagRowsBatchKernel.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest_avx512/getPartitionSplitsOrdinalBatchKernel.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest_avx512/getPartitionSplitsSubsetBatchKernel.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest_avx512/shared.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest_avx512/testFeatureBatchKernel.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest_avx512/updateBucketsBatchKernel.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest_neon_w16/bagRowsBatchKernel.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest_neon_w16/getPartitionSplitsOrdinalBatchKernel.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest_neon_w16/getPartitionSplitsSubsetBatchKernel.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest_neon_w16/shared.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest_neon_w16/testFeatureBatchKernel.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest_neon_w16/updateBucketsBatchKernel.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest_scalar/shared.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest_sve2/bagRowsBatchKernel.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest_sve2/getPartitionSplitsOrdinalBatchKernel.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest_sve2/getPartitionSplitsSubsetBatchKernel.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest_sve2/shared.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest_sve2/testFeatureBatchKernel.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/forest_sve2/updateBucketsBatchKernel.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/label_leaves_avx2_w8.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/label_leaves_avx512_w16.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/label_leaves_sve2_w8.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/label_leaves_w8.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/label_leaves_wasm_w8.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/label_parents_avx2_w8.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/label_parents_avx512_w16.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/label_parents_sve2_w8.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/label_parents_w8.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/ukl_rust/src/label_parents_wasm_w8.rs", "SCRATCH", Thread, "this thread's reusable SIMD scratch buffer"),
    ("crates/blocks/src/mem.rs", "RNG_STATE", Thread, "this thread's ASLR address-hint PRNG state for guarded reservations"),
    ("crates/delta_exec/src/chains.rs", "ORDER_SEED", Thread, "a test's join-order draw seed on its own thread (`with_drawn_orders`)"),
    ("crates/delta_exec/src/dir.rs", "PARAMS", Call, "the launch params of the turn currently counted in trace mode on this thread"),
    ("crates/delta_exec/src/dir.rs", "TURNS", Call, "this thread's turn log while ladder trace mode is on"),
    ("crates/delta_exec/src/ladder/trace.rs", "TURNS", Call, "this thread's per-step turn log while ladder trace mode is on"),
    ("crates/exec/src/pipeline.rs", "CHUNK_POOL", Thread, "this thread's reusable `ChunkBuf` backing buffers between pipeline steps"),
    ("crates/transducer_base/src/code_rule_dsl/transducer/packed/value.rs", "NFA_SCRATCH", Thread, "this thread's reusable byte-NFA scratch buffers"),
    ("crates/ukl_vec/src/exec.rs", "SLOTS", Thread, "this thread's last launches' slots, by their shape: storage the next launch of one reuses, written before it is read"),
    ("crates/ukl_vec/src/fiber.rs", "POOL", Thread, "this thread's spare fiber stacks, each emptied at its next use"),
    ("crates/ukl_vec/src/fiber.rs", "PREPARED", Thread, "the fibers this thread prepared, a count of its own work its tests read"),
    ("crates/ukl_vec/src/run.rs", "SLOTS", Thread, "this thread's last launches' slots, by their shape: storage the next launch of one reuses, written before it is read"),
    ("crates/vector/src/lib.rs", "FOUND", Thread, "the run's room provider, kept once found (`default_room`): registered once at load, the same on any thread"),
    ("crates/compiler/src/pp_words.rs", "HOST_RUNS", Thread, "a count of this thread's work, read by tests and the profile"),
    ("crates/compiler/src/bitlex_masks.rs", "START", Thread, "with `RERAIL_PROVING_TRACE` (a measuring aid), this thread's compile's start: its time, steps left and CPU"),
    ("crates/compiler/src/bitlex_masks.rs", "LAST", Thread, "with `RERAIL_PROVING_TRACE` (a measuring aid), this thread's last phase mark's time and CPU"),
    ("crates/setfix/src/code_rule_dsl/logic/native/setfix/access.rs", "AHEAD", Call, "whether this thread is building a level's orders ahead (`orders_ahead`): set and cleared around that build, on the thread that runs it"),
    ("crates/metal/src/buffer_observation.rs", "ACTIVE", Thread, "this thread's scratch or counters in a backend"),
    ("crates/metal/src/test_pool.rs", "LEDGERS", Thread, "this thread's share of the test pool"),
    ("crates/metal/src/test_pool.rs", "MEASURED", Thread, "this thread's test reads the driver's own figure (a test switch, per thread as the test pool is)"),
    ("crates/metal/src/test_pool.rs", "WORKING_SET", Thread, "this thread's test's working set for the device (a test switch, per thread as the test pool is)"),
    ("crates/prof/src/lib.rs", "LEFT", Thread, "this thread's sampling countdown"),
    ("crates/prof/src/lib.rs", "THREAD_IX", Thread, "this thread's number in the heap samples taken with no span open"),
    ("crates/lang/src/code_rule_dsl/budget.rs", "BUDGET_COUNTDOWN", Call, "the state of one call in progress on this thread"),
    ("crates/lang/src/code_rule_dsl/budget.rs", "MATCH_BUDGET", Call, "the state of one call in progress on this thread, set and read within it"),
    ("crates/lang/src/code_rule_dsl/budget.rs", "STEP_COUNTDOWN", Call, "the state of one call in progress on this thread"),
    ("crates/adapters/src/code_rule_dsl/calls/mod.rs", "EVALUATION", Call, "the state of one call in progress on this thread, set and read within it"),
    ("crates/adapters/src/code_rule_dsl/calls/mod.rs", "FILE_CALLS", Call, "the state of one call in progress on this thread, set and read within it"),
    ("crates/lang_rust/src/code_rule_dsl/calls/rust.rs", "ITEMS", Call, "the state of one call in progress on this thread, set and read within it"),
    ("crates/demand_catalog/src/code_rule_dsl/demand/driver/catalog.rs", "CONNECTION", Thread, "this thread's query connection"),
    ("crates/rules_base/src/code_rule_dsl/eval/query.rs", "EVALUATION_TAPE", Call, "the tape of the evaluation under way on this thread"),
    ("crates/facts_base/src/code_rule_dsl/facts/d_projection.rs", "CURRENT", Call, "the state of one call in progress on this thread, set and read within it"),
    ("crates/workspace/src/code_rule_dsl/facts/facts_a/facts.rs", "KIND_CACHE", Thread, "kind codes by name: any thread's gives the same"),
    ("crates/workspace/src/code_rule_dsl/facts/facts_a/facts.rs", "NAME_CACHE", Thread, "kind names by code: any thread's gives the same"),
    ("crates/facts_base/src/code_rule_dsl/facts/vtab/demand.rs", "FRAMES", Call, "the state of one call in progress on this thread, set and read within it"),
    ("crates/facts_base/src/code_rule_dsl/facts/vtab/lookup_spike.rs", "WORK", Call, "the state of one call in progress on this thread, set and read within it"),
    ("crates/facts/src/code_rule_dsl/facts/vtab/syntax.rs", "KEPT", Thread, "dialects by grammar: any thread's gives the same"),
    ("crates/lang_ecma/src/code_rule_dsl/import_target/mod.rs", "VIEW", Call, "the state of one call in progress on this thread, set and read within it"),
    ("crates/rr_root/src/code_rule_dsl/logic/plan/corpus/combined.rs", "READ_BEFORE", Thread, "the rule files' entries read on this thread before its run, which the outermost run names"),
    ("crates/costs/src/code_rule_dsl/logic/costs.rs", "READING", Thread, "the cost statistics' read runs on this thread: it never waits for itself"),
    ("crates/run/src/code_rule_dsl/logic/lanes.rs", "DEFERRED", Thread, "this thread's device queue: what it issued, it flushes and waits for"),
    ("crates/run/src/code_rule_dsl/logic/lanes.rs", "DONE", Thread, "this thread's device queue: what it issued, it flushes and waits for"),
    ("crates/run/src/code_rule_dsl/logic/lanes.rs", "FLUSHED", Thread, "this thread's device queue: what it issued, it flushes and waits for"),
    ("crates/run/src/code_rule_dsl/logic/lanes.rs", "FLUSHES", Thread, "the flushes on this thread, never taken back: whether this thread flushed since a mark (`lanes::wave::kept_here`)"),
    ("crates/run/src/code_rule_dsl/logic/lanes.rs", "JOINED", Thread, "the submissions to this thread's wave: a stratum that joined one resumes on this thread (`lanes::wave::kept_here`)"),
    ("crates/run/src/code_rule_dsl/logic/lanes.rs", "LEVEL", Thread, "this thread's device queue: what it issued, it flushes and waits for"),
    ("crates/run/src/code_rule_dsl/logic/lanes.rs", "OPEN", Thread, "the open submission of the job running on this thread: each pool job enters its own and puts back the thread's as it leaves (`lanes::wave::Scope`, decision 0386)"),
    ("crates/run/src/code_rule_dsl/logic/lanes.rs", "QUEUED", Thread, "this thread's device queue: what it issued, it flushes and waits for"),
    ("crates/run/src/code_rule_dsl/logic/lanes.rs", "SUSPENDABLE", Thread, "this thread's device queue: what it issued, it flushes and waits for"),
    ("crates/setfix/src/code_rule_dsl/logic/native/setfix.rs", "GROWN", Thread, "this thread's fixpoint statistics, read by the profile and tests"),
    ("crates/setfix/src/code_rule_dsl/logic/native/setfix.rs", "MIXED", Thread, "this thread's fixpoint statistics, read by the profile and tests"),
    ("crates/context/src/lib.rs", "RUN", Carried, ""),
    ("crates/context/src/lib.rs", "CONTEXT", Carried, ""),
    ("crates/context/src/lib.rs", "HEAP_SPAN", Carried, ""),
    ("crates/context/src/mldb.rs", "ENTRIES", Thread, "this thread's entries, one a pool it has worked for (MLDB's `ThreadSpecificInstanceInfo`): the thread's own"),
    ("crates/device_metal/src/code_rule_dsl/logic/native/setfix/device.rs", "BUILDING_AHEAD", Call, "whether this thread is building indexes ahead (`build_index`, decision 0730): set and cleared around that build"),
    ("crates/ukl_rust/src/stage_prof.rs", "TAG", Thread, "this thread's stage profile (`RERAIL_STAGE_PROF`, a measuring aid): the stage it is in"),
    ("crates/ukl_rust/src/stage_prof.rs", "MINE", Thread, "this thread's stage profile's table (`RERAIL_STAGE_PROF`, a measuring aid), merged at exit"),
    ("crates/ukl_rust/src/stage_prof.rs", "TALLY", Thread, "this thread's stage tallies (`RERAIL_STAGE_TALLY`, a measuring aid)"),
    ("crates/context/src/work.rs", "MINE", Thread, "this OS thread's slot in the CPU sampler (`work::mine`): the thread's own, never a job's to carry"),
    ("crates/facts_base/src/code_rule_dsl/facts/rows.rs", "GIVEN", Thread, "the bytes this thread's chunk scopes gave their chunks: the thread's own allocation counts, read against its jemalloc net"),
    ("crates/facts_base/src/code_rule_dsl/facts/rows.rs", "NET", Thread, "inside rows.rs's tests module (a test build only): a test's stand-in for the allocator's net counter"),
    ("crates/facts_base/src/code_rule_dsl/facts/rows.rs", "PEAK", Thread, "this thread's innermost chunk scope's heap peak so far: the thread's own allocation counts (decision 0469)"),
    ("crates/facts_base/src/code_rule_dsl/facts/rows.rs", "PEAK_AT", Thread, "inside rows.rs's tests module (a test build only): a test's stand-in for the allocator's per-thread peak"),
    ("crates/facts_base/src/code_rule_dsl/facts/rows.rs", "TOP", Carried, ""),
    ("crates/boot/src/code_rule_dsl/boot.rs", "COUNTERS", Thread, "jemalloc's counters of this thread's allocations"),
    ("crates/setfix/src/code_rule_dsl/logic/native/setfix.rs", "IN_MORSELS", Thread, "the walks this thread ran in morsels, read by tests"),
    ("crates/setfix/src/code_rule_dsl/logic/native/setfix.rs", "WALK_ENTRY", Call, "the entry of the walk a caller starts on this thread (`RERAIL_PROF`): set by the caller, taken as the walk starts"),
    ("crates/setfix/src/code_rule_dsl/logic/native/setfix.rs", "WALK_SEED", Call, "whether the walk a caller starts on this thread is a seed's (`RERAIL_PROF`): set by the caller, taken as the walk starts"),
    ("crates/setfix/src/code_rule_dsl/logic/native/setfix.rs", "VARIANTS", Thread, "this thread's fixpoint statistics, read by the profile and tests"),
    ("crates/setfix/src/code_rule_dsl/logic/native/setfix/closure.rs", "SEMI_NAIVE_HERE", Thread, "this thread's fixpoint statistics, read by the profile and tests"),
    ("crates/setfix/src/code_rule_dsl/logic/native/setfix/runs.rs", "INLINE", Call, "a lazy order's build under way on this thread (`runs::inline`): its sorts stay on the thread, never handed to the pool"),
    ("crates/device_metal/src/code_rule_dsl/logic/native/setfix/device.rs", "ARENA", Thread, "this thread's device waves and launches"),
    ("crates/device_metal/src/code_rule_dsl/logic/native/setfix/device.rs", "BINDER", Thread, "this thread's device waves and launches"),
    ("crates/device_metal/src/code_rule_dsl/logic/native/setfix/device.rs", "DEPTH", Thread, "this thread's device waves and launches"),
    ("crates/device_metal/src/code_rule_dsl/logic/native/setfix/device.rs", "FLUSHED", Thread, "this thread's device waves and launches"),
    ("crates/device_metal/src/code_rule_dsl/logic/native/setfix/device.rs", "LAST", Thread, "this thread's device waves and launches"),
    ("crates/device_metal/src/code_rule_dsl/logic/native/setfix/device.rs", "OWN_SYMS", Thread, "the slots of the rule this thread is compiling bound from an own relation's symbols (`compile`'s, as `ARENA`)"),
    ("crates/device_metal/src/code_rule_dsl/logic/native/setfix/device.rs", "NODE_TEXT_OF", Thread, "the arena slots of the rule this thread is compiling that hold a node's text, each with its node's slot (`compile`'s, as `ARENA`)"),
    ("crates/device_metal/src/code_rule_dsl/logic/native/setfix/device.rs", "SUSPENDED", Thread, "this thread's device waves and launches"),
    ("crates/device_metal/src/code_rule_dsl/logic/native/setfix/device.rs", "CLASS_SUSPENDED", Thread, "this thread's device waves and launches: its join class strata parked until their wave completes"),
    ("crates/device_metal/src/code_rule_dsl/logic/native/setfix/device.rs", "WAVE_CLASSES", Thread, "this thread's device waves and launches: each wave's join class launches"),
    ("crates/delta_exec/src/heap_watch.rs", "ON", Call, "whether a twin's phase on this thread is watched (`heap_watch::during`, delta_exec's tests alone: `#[cfg(test)] mod heap_watch`)"),
    ("crates/delta_exec/src/heap_watch.rs", "SEEN", Thread, "the allocations this thread's watched phases made, told as the watch ends on it (delta_exec's tests alone)"),
    ("crates/prof/src/code_rule_dsl/logic/profile.rs", "AHEAD", Thread, "marks a thread that prepares the run's work ahead of it (decision 0734), as `BEHIND` marks the store's writer"),
    ("crates/setfix/src/code_rule_dsl/logic/native/setfix.rs", "TEST_SETTLE", Thread, "a test's settle switch on its own thread (`set_settle_sorted`, test hooks alone set it): tests in one process do not set it for each other"),
    ("crates/plan_search/src/code_rule_dsl/logic/plan/search.rs", "OWN_PLANS", Carried, ""),
    ("crates/plan_search/src/code_rule_dsl/logic/plan/search.rs", "OWN_PLANNED", Carried, ""),
    ("crates/plan_search/src/code_rule_dsl/logic/plan/search.rs", "SEED", Call, "the last priced body's cheapest start, read by the same pricing"),
    ("crates/planner/src/code_rule_dsl/logic/plan.rs", "WALK_SALT", Call, "the walks' seeds' salt, set while one search repeats its walks (decision 0247)"),
    ("crates/planner/src/code_rule_dsl/logic/plan/compose.rs", "CACHE", Thread, "compiled compositions by digest: any thread's gives the same"),
    ("crates/logic/src/code_rule_dsl/logic/plan/corpus.rs", "PREPARED", Thread, "prepared programs by key: any thread's gives the same program"),
    ("crates/observe/src/git_snapshot.rs", "REPOSITORY", Thread, "a worker-local gix handle keyed by view and pack epoch"),
    ("crates/corpus_memo/src/code_rule_dsl/logic/plan/corpus/maintain.rs", "BY_LEVELS", Thread, "counts of this thread's own runs, which a test reads beside others (decision 0204)"),
    ("crates/rr_root/src/code_rule_dsl/logic/plan/corpus/test_store.rs", "FILLING", Thread, "this thread fills the test store's template: its own runs take the switches without making it first"),
    ("src/reactor.rs", "KEPT", Outermost, "the reactor's session between its commands, taken by each command (decision 0204)"),
    ("src/reactor.rs", "SHARED", Outermost, "what the instance's commands share by design (decision 0442): its one caller's object"),
    ("crates/rr_root/src/code_rule_dsl/logic/plan/corpus/test_store.rs", "OWN", Carried, ""),
    ("crates/rr_root/src/code_rule_dsl/logic/plan/corpus/test_store.rs", "SINKS", Carried, ""),
    ("crates/corpus_memo/src/code_rule_dsl/logic/plan/corpus/guests.rs", "RECORDED", Carried, ""),
    ("crates/corpus_memo/src/code_rule_dsl/logic/plan/corpus/lane.rs", "RUNS", Carried, ""),
    ("crates/boot/src/code_rule_dsl/rr_host/spans.rs", "SHARED", Call, "the spans one request's run read, kept for its findings while its guard lives on this thread; a finding not found reads its file again"),
    ("crates/plan_search/src/code_rule_dsl/logic/plan/keeps.rs", "OWN_OBSERVED", Carried, ""),
    ("crates/prof/src/code_rule_dsl/logic/profile.rs", "DECIDING", Call, "the decisions of the step open on this thread (decision 0269): a pool job's are the profile's alone"),
    ("crates/prof/src/code_rule_dsl/logic/profile.rs", "BEHIND", Thread, "marks the store's writer thread"),
    ("crates/prof/src/code_rule_dsl/logic/profile.rs", "ACCOUNTED", Thread, "the time this thread's closed scopes accounted for (t56 step 1): an open step's own time is its time less theirs"),
    ("crates/prof/src/code_rule_dsl/logic/profile.rs", "QUIET", Call, "a debug build's tree check beside a pass, its decisions unrecorded for the call (`quiet`): a pool job it starts records its own"),
    ("crates/prof/src/code_rule_dsl/logic/profile.rs", "HELD", Thread, "whether this thread holds the profile's state"),
    ("crates/prof/src/code_rule_dsl/logic/profile.rs", "SHARD", Thread, "this thread's shard of its run's profile records, merged into them as they are read (decision 0442)"),
    ("crates/prof/src/code_rule_dsl/logic/profile.rs", "STACK", Thread, "this thread's open spans; a job opens its span under its caller's (`profile::here`, carried)"),
    ("crates/prof/src/code_rule_dsl/w_joins.rs", "ON", Call, "whether W's joins are counted on this thread, from `begin` to `flush`; a pool job counts its own (`w_joins::counted`)"),
    ("crates/prof/src/code_rule_dsl/w_joins.rs", "TALLY", Call, "this thread's counts of W's joins, merged into the run's (a `rerail_context::local`) at `flush`"),
    ("crates/facts_base/src/code_rule_dsl/facts/vtab.rs", "NEAR", Thread, "this thread's view of the process's interned column lists (`column_names`): the same list on any thread"),
    ("crates/transducer_base/src/code_rule_dsl/transducer/packed.rs", "SPARE_ARENA", Thread, "this thread's transducer execution arena and states between runs, cleared: their containers' room, the same on any thread"),
    ("crates/vector/src/frame.rs", "ARENA", Thread, "this thread's frames' memory (decision 0687, `frame::op`): an operation's working memory, popped as it returns"),
    ("crates/vector/src/probe.rs", "BUSY", Thread, "this thread is in the allocation probe (a measuring aid, off by default)"),
    ("crates/prof/src/code_rule_dsl/logic/profile.rs", "COMMAND", Outermost, "the command's clocks, on the thread that runs it and its outermost run"),
    ("crates/context/src/lib.rs", "ENGINE_POOL", Thread, "whether this thread is one of a pool the engine made, set as the thread starts (`engine_pool`): a fact of the thread, not of a run"),
    ("crates/context/src/lib.rs", "SEEN", Thread, "this thread's copy of the settings its run under way read, held with that run (decision 0442)"),
    ("crates/prof/src/code_rule_dsl/logic/profile.rs", "WARM_SCOPE", Thread, "the warm check's mark of the transaction a store writer has open on this thread; its commit hook runs on it"),
    ("crates/rr_root/src/code_rule_dsl/logic/rr.rs", "READS", Call, "the libraries read while `recording` runs; a job records its own and hands them back (`rr::recorded_on_worker`)"),
    ("crates/facts_base/src/code_rule_dsl/logic/strings/functions.rs", "CACHE", Thread, "compiled regexes by pattern: any thread's gives the same"),
    ("crates/matcher/src/code_rule_dsl/matcher/binding.rs", "FOLLOWING", Call, "the state of one call in progress on this thread, set and read within it"),
    ("crates/d_anchors/src/code_rule_dsl/matcher/d_anchors/sql/corpus.rs", "CURRENT", Call, "the state of one call in progress on this thread, set and read within it"),
    ("crates/matcher/src/code_rule_dsl/matcher/each.rs", "ACTIVE", Call, "the state of one call in progress on this thread, set and read within it"),
    ("crates/matcher/src/code_rule_dsl/matcher/each.rs", "EXCLUDED", Call, "the state of one call in progress on this thread, set and read within it"),
    ("crates/matcher/src/code_rule_dsl/matcher/each.rs", "GENERATION", Call, "the state of one call in progress on this thread"),
    ("crates/matcher/src/code_rule_dsl/matcher/each.rs", "HOSTS", Call, "the state of one call in progress on this thread, set and read within it"),
    ("crates/matcher/src/code_rule_dsl/matcher/gap.rs", "TAPE_GAPS", Call, "one tape's parents' gaps while its facts are found on this thread (`fact_rows`, `GapScope`); outside a scope each test makes its own"),
    ("crates/matcher/src/code_rule_dsl/matcher/embedded/mod.rs", "HOOKS", Call, "the state of one call in progress on this thread, set and read within it"),
    ("crates/matcher/src/code_rule_dsl/matcher/memo.rs", "MEMO", Call, "the matches of the file being matched on this thread"),
    ("crates/matcher/src/code_rule_dsl/matcher/mod.rs", "CLAUSES_BEGUN", Thread, "a count of this thread's work, read by tests and the profile"),
    ("crates/matcher/src/code_rule_dsl/matcher/mod.rs", "UTIL_PEAK", Call, "the state of one call in progress on this thread, set and read within it"),
    ("crates/p_anchors/src/code_rule_dsl/matcher/p_anchors/sql/corpus.rs", "CURRENT", Call, "the state of one call in progress on this thread, set and read within it"),
    ("crates/matcher/src/code_rule_dsl/matcher/parse.rs", "HOOKS", Call, "the state of one call in progress on this thread, set and read within it"),
    ("crates/adapters/src/code_rule_dsl/matcher/resolve.rs", "CURRENT_CLAUSE", Call, "the state of one call in progress on this thread"),
    ("crates/adapters/src/code_rule_dsl/matcher/resolve.rs", "FILE_SCOPES", Call, "the state of one call in progress on this thread, set and read within it"),
    ("crates/adapters/src/code_rule_dsl/matcher/resolve.rs", "JSX_RUNTIME_DERIVATIONS", Thread, "a count of this thread's work, read by tests and the profile"),
    ("crates/adapters/src/code_rule_dsl/matcher/resolve.rs", "SOURCE_TYPE_DERIVATIONS", Thread, "a count of this thread's work, read by tests and the profile"),
    ("crates/adapters/src/code_rule_dsl/matcher/resolve.rs", "SUB_TABLES", Call, "the state of one call in progress on this thread, set and read within it"),
    ("crates/adapters/src/code_rule_dsl/matcher/resolve.rs", "TABLE_BUILDS", Thread, "a count of this thread's work, read by tests and the profile"),
    ("crates/adapters/src/code_rule_dsl/matcher/steps.rs", "CLAUSE_STATE_READS", Thread, "a count of this thread's work, read by tests and the profile"),
    ("crates/adapters/src/code_rule_dsl/matcher/steps.rs", "FILL_STEPS", Thread, "a count of this thread's work, read by tests and the profile"),
    ("crates/adapters/src/code_rule_dsl/matcher/steps.rs", "THREE_VALUED", Call, "the state of one call in progress on this thread, set and read within it"),
    ("crates/adapters/src/code_rule_dsl/matcher/steps.rs", "UNKNOWN", Call, "the state of one call in progress on this thread, set and read within it"),
    ("crates/adapters/src/code_rule_dsl/matcher/steps.rs", "UTIL_DEPTH", Thread, "a count of this thread's work, read by tests and the profile"),
    ("crates/adapters/src/code_rule_dsl/matcher/steps.rs", "UTIL_EXCEEDED", Call, "the state of one call in progress on this thread, set and read within it"),
    ("crates/adapters/src/code_rule_dsl/matcher/steps.rs", "UTIL_STACK_BASE", Thread, "a count of this thread's work, read by tests and the profile"),
    ("crates/adapters/src/code_rule_dsl/matcher/steps.rs", "UTIL_STEPS_LEFT", Thread, "a count of this thread's work, read by tests and the profile"),
    ("crates/matcher/src/code_rule_dsl/profile.rs", "PHASE_STACK", Thread, "this thread's open phase timings"),
    ("crates/matcher/src/code_rule_dsl/profile.rs", "PROFILE", Thread, "the older apply path's profile: each of its workers takes the session itself (`WorkerProfile`)"),
    ("crates/prof/src/code_rule_dsl/sql_frame.rs", "ACTIVE", Thread, "this thread's statement being profiled"),
    ("crates/prof/src/code_rule_dsl/sql_frame.rs", "EXPLAINING", Thread, "this thread's statement being explained"),
    ("crates/prof/src/code_rule_dsl/sql_frame.rs", "FRAME", Thread, "this thread's statement counters"),
    ("crates/matcher/src/code_rule_dsl/profile/trace.rs", "CONTEXT", Call, "the attribution of the work this thread does for one call"),
    ("crates/lang/src/code_rule_dsl/regexes/mod.rs", "LET_GO", Call, "the regexes a document's compilation let go of, kept by the table until that compilation ends"),
    ("crates/rules/src/code_rule_dsl/residency/admission/relational/producer.rs", "READERS", Call, "the state of one call in progress on this thread"),
    ("crates/rules/src/code_rule_dsl/residency/admission/relational/syntax.rs", "POOL", Call, "the state of one call in progress on this thread, set and read within it"),
    ("crates/lang/src/code_rule_dsl/semver/mod.rs", "KEY_COMPARISONS", Thread, "a count of this thread's work, read by tests and the profile"),
    ("crates/lang/src/code_rule_dsl/semver/mod.rs", "PARSES", Thread, "a count of this thread's work, read by tests and the profile"),
    ("crates/lang/src/code_rule_dsl/semver/mod.rs", "SIMPLE_SUBSETS", Thread, "a count of this thread's work, read by tests and the profile"),
    ("crates/sessions_base/src/code_rule_dsl/sql_executor/runtime.rs", "LIMITED", Call, "the state of one call in progress on this thread, set and read within it"),
    ("crates/lang/src/code_rule_dsl/tape.rs", "ALL_TOKENS", Call, "one parse in progress keeps every token (`with_all_tokens`, capture-tapes' format-11 baseline)"),
    ("crates/lang/src/code_rule_dsl/tape.rs", "LAST", Thread, "this thread's previous read of each tape part, for its read-pattern counts (E17)"),
    ("crates/lang/src/code_rule_dsl/tape.rs", "PAUSED", Call, "a decode in progress on this thread, whose reads are not counted (E17)"),
    ("crates/lang/src/code_rule_dsl/tape/navigation.rs", "COUNTERS", Thread, "a count of this thread's tape steps, read by tests"),
    ("crates/adapters/src/code_rule_dsl/value/names.rs", "UNAVAILABLE", Call, "set by a lookup on this thread, taken by its caller (`take_unavailable`)"),
    ("crates/rules_base/src/code_rule_dsl/violations/projection.rs", "CURRENT", Call, "the state of one call in progress on this thread, set and read within it"),
    ("crates/matcher/src/code_rule_dsl/walks.rs", "WALKS", Thread, "a count of this thread's tree walks, read by tests"),
    ("crates/d_relational/src/code_rule_dsl/waves/relational/producer.rs", "READERS", Call, "the state of one call in progress on this thread"),
    ("crates/d_relational/src/code_rule_dsl/waves/relational/syntax.rs", "POOL", Call, "the state of one call in progress on this thread, set and read within it"),
    ("crates/atoms/src/lib.rs", "RESERVING", Thread, "this thread's store write in progress"),
    ("crates/atoms/src/map.rs", "MAPPED", Call, "a write in progress whose symbols are mapped (`atoms::map::mapped`)"),
    ("crates/store_base/src/content_store/compression.rs", "DECODER", Thread, "this thread's codecs"),
    ("crates/store_base/src/content_store/compression.rs", "ENCODED", Thread, "the bytes of frames this thread made, read around a writer's job"),
    ("crates/store_base/src/content_store/compression.rs", "ENCODER", Thread, "this thread's codecs"),
    ("crates/store/src/content_store/connection.rs", "ATTEMPT_WAITED", Thread, "this thread's SQLite connections and their waits"),
    ("crates/store/src/content_store/connection.rs", "BATCH", Thread, "this thread's SQLite connections and their waits"),
    ("crates/store/src/content_store/connection.rs", "IN_RETRY", Call, "an attempt of a retried transaction in progress (`retry_busy`)"),
    ("crates/store/src/content_store/connection.rs", "NO_BUSY_WAIT", Thread, "this thread's SQLite connections and their waits"),
    ("crates/store/src/content_store/connection.rs", "OPERATION_WAITED", Thread, "this thread's SQLite connections and their waits"),
    ("crates/store/src/content_store/connection.rs", "THREAD_CONNECTIONS", Thread, "this thread's SQLite connections and their waits"),
    ("crates/store/src/content_store/connection.rs", "WAIT_SPENT", Thread, "this thread's SQLite connections and their waits"),
    ("crates/store/src/content_store/connection.rs", "WRITTEN_SPACES", Thread, "this thread's open write transaction's kept spaces"),
    ("crates/adapters/src/code_rule_dsl/calls/names.rs", "CACHE", Thread, "this thread's names answered without their shard's lock, each held while cached: the same answer on any thread"),
    ("crates/blocks/src/packed.rs", "CHUNK_BUFS", Thread, "`plan_col`'s chunk buffers for a pass's piece: storage the next pass on this thread reuses, written before it is read"),
    ("crates/context/src/account.rs", "CURRENT", Call, "the account a span on this thread charges, set and restored around the span; a job carries its own (`enter_job`)"),
    ("crates/context/src/account.rs", "LENT", Call, "the counters of the spans measured inside the open one, which it takes off its own at its end"),
    ("crates/delta_exec/src/wave.rs", "PROGRAMS", Thread, "this thread's wave programs made, by their shape: the same program on any thread"),
    ("crates/ukl_label/src/counts.rs", "FD", Thread, "this thread's counter's file, opened once: the same counter on any thread"),
    ("crates/store/src/content_store/kept_facts.rs", "NARROW", Call, "the kept puts' reuse spike (RERAIL_KEPT_REUSE_SPIKE): the narrow bytes of the put being recorded"),
    ("crates/setfix/src/code_rule_dsl/logic/native/setfix/class_site.rs", "REFUSED_AT", Call, "the step `chain` last refused at, set and taken within one `refused_at` call"),
    ("crates/setfix/src/code_rule_dsl/logic/native/setfix/class_site.rs", "REPEATED", Thread, "a checked class run's repeats on this thread (a class runs on one): a measuring aid"),
    ("crates/setfix/src/code_rule_dsl/logic/native/setfix/runs.rs", "ORDERED_HERE", Thread, "the rows this thread put in an order (`ordered_here`): a measuring aid"),
    ("crates/setfix/src/code_rule_dsl/logic/native/setfix/walked.rs", "OVER", Thread, "a test's dump directory over `RERAIL_CLASS_DUMP`'s, on its own thread"),
];

/// How many thread-locals are run context not carried yet ([`NotYet`]): lowered as each is carried, never raised.
pub const NOT_YET_PINNED: usize = 0;

/// One carried piece of the run's context, taken on the caller's thread: entering it on another thread returns a
/// guard that puts back what that thread had.
pub trait Part: Send + Sync {
    /// Enters the part, its guard put into `into` (in place: a box a part a job entered was 1.32 M arrays on cold
    /// PostHog).
    fn enter(&self, into: &mut Entered);
}

/// What [`Carry::here`] takes, by the names of the thread-locals each part carries.
pub struct Capture(Vec<(&'static [&'static str], Box<dyn Part>)>);

impl Capture {
    /// Carries `key` (named `name`) by a clone of its value.
    pub fn cloned<T: Clone + Send + Sync + 'static>(&mut self, name: &'static [&'static str], key: &'static std::thread::LocalKey<std::cell::RefCell<T>>) {
        let v = key.with(|c| c.borrow().clone());
        self.0.push((name, Box::new(Cloned(key, v))));
    }

    /// Carries the thread-locals `names` by `part` (shared state, merged back as the job ends).
    pub fn part(&mut self, names: &'static [&'static str], part: impl Part + 'static) {
        self.0.push((names, Box::new(part)));
    }
}

struct Cloned<T: Clone + Send + Sync + 'static>(&'static std::thread::LocalKey<std::cell::RefCell<T>>, T);
struct RestoreCloned<T: 'static>(&'static std::thread::LocalKey<std::cell::RefCell<T>>, Option<T>);
impl<T: 'static> Drop for RestoreCloned<T> {
    fn drop(&mut self) {
        if let Some(prev) = self.1.take() {
            self.0.with(|c| *c.borrow_mut() = prev);
        }
    }
}
impl<T: Clone + Send + Sync + 'static> Part for Cloned<T> {
    fn enter(&self, into: &mut Entered) {
        let prev = self.0.with(|c| std::mem::replace(&mut *c.borrow_mut(), self.1.clone()));
        into.push(RestoreCloned(self.0, Some(prev)));
    }
}

/// A part built from a pair of the owning module's functions: what to take, and how to enter it.
pub struct Shared<T: Clone + Send + Sync + 'static, G: 'static>(pub T, pub fn(T) -> G);
impl<T: Clone + Send + Sync + 'static, G: 'static> Part for Shared<T, G> {
    fn enter(&self, into: &mut Entered) {
        into.push((self.1)(self.0.clone()));
    }
}

/// The modules whose thread-locals are carried, each taking its own, in the order they are entered. The program's
/// composition registers them (boot, or a crate's own test binary as it loads): they are the run's, the planner's
/// and setfix's, and the planner is a crate above this one (`logic::CARRIERS`). The run comes first: entered first,
/// it is put back last, so every other part's guard drops inside it (a plans guard's drop counts into the run).
pub static CARRIERS: rerail_registry::Slot<&'static [fn(&mut Capture)]> = rerail_registry::Slot::new("the run's carried context (run_state::CARRIERS)");

/// The carriers of a program of the run alone (`rerail-run`'s own test binary): the run's. Setfix's test binary adds
/// its own (`setfix::RUN_CARRIERS`).
pub const RUN_CARRIERS: &[fn(&mut Capture)] = &[super::run::carried];

/// The run's context on the caller's thread, for a job on another to enter ([module docs](self)).
pub struct Carry {
    parts: Vec<(&'static [&'static str], Box<dyn Part>)>,
    /// The profile's span open where the job was started: the job's span is under it, on whichever thread runs it.
    under: Option<String>,
}

/// The guards an `Entered` holds in place, and the room of each.
const HELD: usize = 8;
const GUARD_WORDS: usize = 8;

/// A part's guard held in place: its bytes, and how to drop them.
struct Held {
    bytes: std::mem::MaybeUninit<[usize; GUARD_WORDS]>,
    drop: unsafe fn(*mut u8),
}

/// While it lives, a job's thread is in its caller's context; dropped, the thread's own is back. Its parts' guards
/// are held in place (`HELD` of at most `GUARD_WORDS` words each); a larger one, or one past them, is boxed.
pub struct Entered {
    held: [std::mem::MaybeUninit<Held>; HELD],
    len: usize,
    boxed: Vec<Box<dyn Any>>,
    /// Its guards put back the thread they were entered on: not sent.
    _here: std::marker::PhantomData<*const ()>,
}

impl Entered {
    fn new() -> Self {
        Entered { held: [const { std::mem::MaybeUninit::uninit() }; HELD], len: 0, boxed: Vec::new(), _here: std::marker::PhantomData }
    }

    /// Holds guard `g` until the context is left, after every guard held before it.
    pub fn push<G: 'static>(&mut self, g: G) {
        unsafe fn drop_as<G>(p: *mut u8) {
            // SAFETY: `p` holds a `G` written by `push`, dropped once (`Drop for Entered`).
            unsafe { std::ptr::drop_in_place(p.cast::<G>()) }
        }
        let fits = size_of::<G>() <= size_of::<[usize; GUARD_WORDS]>() && align_of::<G>() <= align_of::<usize>();
        // Once one is boxed, the later ones are too: the boxed are put back first, so the order of entry holds.
        if fits && self.len < HELD && self.boxed.is_empty() {
            let mut held = Held { bytes: std::mem::MaybeUninit::uninit(), drop: drop_as::<G> };
            // SAFETY: the bytes are large and aligned enough for a `G` (`fits`).
            unsafe { held.bytes.as_mut_ptr().cast::<G>().write(g) };
            self.held[self.len].write(held);
            self.len += 1;
        } else {
            self.boxed.push(Box::new(g));
        }
    }
}

impl Drop for Entered {
    fn drop(&mut self) {
        // Put back in the reverse order of entry: the boxed (entered last) first.
        while let Some(g) = self.boxed.pop() {
            drop(g);
        }
        while self.len > 0 {
            self.len -= 1;
            // SAFETY: slots below `len` were written by `push` and not yet dropped.
            unsafe {
                let held = self.held[self.len].assume_init_mut();
                (held.drop)(held.bytes.as_mut_ptr().cast::<u8>());
            }
        }
    }
}

impl Carry {
    /// Takes the run's context on this thread.
    pub fn here() -> Carry {
        let mut c = Capture(Vec::new());
        for f in CARRIERS.get().unwrap_or_else(|missing| panic!("{missing}: no program registered what a job carries")) {
            f(&mut c);
        }
        Carry { parts: c.0, under: super::profile::here() }
    }

    /// Puts the context on this thread while the guard lives.
    pub fn enter(&self) -> Entered {
        let mut entered = Entered::new();
        for (_, p) in &self.parts {
            p.enter(&mut entered);
        }
        entered
    }

    /// The profile's span open where it was taken.
    pub fn under(&self) -> Option<&str> {
        self.under.as_deref()
    }

    /// The thread-locals it carries.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn names(&self) -> Vec<&'static str> {
        self.parts.iter().flat_map(|(n, _)| n.iter().copied()).collect()
    }
}

// Its tests read every thread-local of the tree and what the whole program carries (`logic::CARRIERS`):
// `rerail-logic`'s facade of this module mounts `tests.rs`.

#[cfg(test)]
mod entered_tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    struct Small(u32, Rc<RefCell<Vec<u32>>>);
    impl Drop for Small {
        fn drop(&mut self) {
            self.1.borrow_mut().push(self.0);
        }
    }
    struct Large([u64; 16], Small);

    /// Guards are put back in the reverse order of entry, held in place or boxed (one too large, or past `HELD`),
    /// each once.
    #[test]
    fn guards_are_put_back_in_reverse_order_held_or_boxed() {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut e = super::Entered::new();
        e.push(Small(0, Rc::clone(&log)));
        e.push(Small(1, Rc::clone(&log)));
        e.push(Large([7; 16], Small(2, Rc::clone(&log))));
        for i in 3..12 {
            e.push(Small(i, Rc::clone(&log)));
        }
        drop(e);
        assert_eq!(*log.borrow(), (0..12).rev().collect::<Vec<_>>());
        assert_eq!(Rc::strong_count(&log), 1, "every guard dropped");

        let log = Rc::new(RefCell::new(Vec::new()));
        let mut e = super::Entered::new();
        for i in 0..super::HELD as u32 + 3 {
            e.push(Small(i, Rc::clone(&log)));
        }
        drop(e);
        assert_eq!(*log.borrow(), (0..super::HELD as u32 + 3).rev().collect::<Vec<_>>());
    }
}
