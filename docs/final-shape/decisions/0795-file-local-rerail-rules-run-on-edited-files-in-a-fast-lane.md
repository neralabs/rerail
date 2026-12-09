# 0795. File-local `.rerail` rules check edited files in a dedicated fast lane outside `PROCESS_SLOTS`

Status: built. Builds on 0727 (resident `.rerail` sessions), 0781 (bounded `.rerail` checks and turn priority) and 0790 (one resident session per repository).

## Intro

Every `.rerail` rule in a checkout previously ran inside one whole-checkout resident session (`CheckoutRrSession` / `RepositoryRrSession`), serialized across the entire daemon through `PROCESS_SLOTS` (one child computing at a time on half the cores). Under multi-agent load (several coding agents editing worktrees or repositories concurrently):

1. **Whole-checkout cold warmup blocked every rule.** Even single-file `.rerail` rules waited behind the checkout's cold first run over all files, whereas JSON rules evaluate only the edited file with zero warmup.
2. **One global lock serialized all agents.** Every agent's edit check waited behind every other agent's turn in `PROCESS_SLOTS`, missing the 1 s hook wait (`HOOK_EDIT_CHECK_MS`), piling up queues, and dropping checks when subagents closed or worktrees were removed.
3. **One cross-file budget kill locked out every rule.** A cross-file pack exceeding its deadline or memory cap under CPU load marked the whole rule set over budget for the repository (`rr-over-budget.ts`), stopping file-local rules too.

Most shipped `.rerail` rules are file-local: their findings for an edited file depend only on that file (plus options and repository settings that `run_policies` with `inputFiles` already populates), with no cross-file strata and no corpus-wide phases.

## Decision

1. **`describeRr` classifies file-local policies (`fileLocal`)** (`rr_host/describe.rs`, `rr/images.rs` description key v3). A policy is `fileLocal` when it is not `.scope tool_calls`, has outputs, reaches no phase export declaration (`phases::is_phased`, checking `program.decls` as `phases::wanted` does since phase exports are declared with `.decl ... keyed` / `by_path` rather than `.input`), and every derived relation reachable from its finding and fix relations is file-local or constant in the engine's own split of the program's version (`file_local::FileLocal`, after `strings::as_relations`, as `corpus.rs` splits a run's program: string filters, covered views and path keys, decisions 0037, 0652 and 0665). Cached descriptions from older builds have no `fileLocal` and are read as cross-file (`kept-rerail-descriptions.ts`), the conservative path.
2. **`run_kept` skips the full directory walk when `inputFiles` is given** (`rr_host/run.rs`). It returns the non-secret `inputFiles` directly as `paths` instead of calling `corpus_files(&request.root)`. `RrSession.#outputsFor` (`rr-session.ts`) allocates a fresh output directory per `inputFiles` request so earlier single-file runs never leak output files into later checks.
3. **A small pool of 1-thread resident workers serves file-local checks (`RrLocalPool`, `rr-local-pool.ts`)** outside `PROCESS_SLOTS`. Pool size defaults to `clamp(floor(cores / 4), 1, 4)` (`RERAIL_RR_LOCAL_WORKERS` overrides it), each worker running with 1 thread (`localWorkerBudgets`, 60 s default deadline, `store: false`), lazily spawned and released when the last checkout closes. Workers report memory to `PoolMemory` and prefer reusing a worker warm for the same policy set. A failed/killed worker is retired and replaced on the next check with no repository-wide over-budget lockout.
4. **`CheckoutRerailRuns` routes by `fileLocal`** (`rr-checkout-runs.ts`, `rr-local-checks.ts`):
   - **File-local rules** run on `inputFiles: [editedPaths]` in `RerailLocalChecks`, carrying only the rules that take an edited file. At `open()` (and on `rulesChanged()`), `RerailLocalChecks.warm()` primes a local worker with `inputFiles: []` (reading no files) and runs a second empty-input pass to measure the warm fixed cost (`#lastWallMs`), waited for within `OPEN_WAIT_MS` when `RrLocalPool.hasCapacity` is true (matching decision 0792 for the cross-file lane so a new session's first edit is already known to be quick when the pack is fast). A boundary waits for a file-local check only where the pool has a free worker (`hasCapacity`) and the checkout's last check (or warm measurement) ended within the boundary's wait, 150 ms to spare (`RerailLocalChecks.quickWithin`, as `CheckoutRrSession.quickWithin` for the cross-file lane): a check waited for past the wait would make the session's later boundaries answer without waiting for any edit's check (0727 §5). Otherwise the check goes on unwaited and the turn's end waits for it (`settleUnwaited`). On `!asWritten` disk races, `RerailLocalChecks` keeps the oldest unreported preimage without spawning a whole-checkout `rr-edit-runs` fallback.
   - **Cross-file rules** stay on the shared `RepositoryRrSession` in `PROCESS_SLOTS`, now carrying only the cross-file subset (and starting no whole-checkout warmup at all when a checkout has only file-local rules).
   - Full repository/touched-files scans (`RrAuditRun`) continue to run all active `.rerail` rules.

## Measured

An 18-core Mac, load average 7 to 10, at `nice -n 19`, this branch's release engine.

- **Classification** (`describeRr` over each pack's `rules/`): complexity 8/8 file-local, javascript 120/121, typescript 64/65, react 41/51, rust 33/33, python 400/538, vue 21/23, node 26/37, django 0/22, prisma 1/3, tanstack-query 0/3.
- **Equivalence**: for every file-local policy of complexity, javascript, typescript and react over this repository's `src/engine/rr` (23 files, 1,433 findings across the 242 pre-fix subset, a strict superset of the 233 file-local policies), and for Python over `scripts/profiling` (85 files, 424 findings across the 520 pre-fix subset, a strict superset of the 400 file-local policies), each file's findings from a run given `inputFiles: [file]` equal its findings from a run over the whole corpus, and the single-file run reports no other path: 0 mismatches.
- **Single-file check on one warm worker** (1 engine thread, those 242 policies): the first 3.2 s, then 1.96 s median, 2.2 s at the 90th percentile. That is past a hook's 1 s wait, so on hook hosts those checks steer at the turn's end (or OMP's and Pi's 10 s wait) rather than at the edit, but they no longer wait behind any whole-checkout run in `PROCESS_SLOTS` or for a cold first run, and run beside other checkouts' checks. Each program's fixed cost per run (0727 Gaps) is what remains; it is the engine's to cut.

## Checked

- Rust unit tests (`rr_host/tests.rs`): `describe_reports_whether_a_policy_is_file_local` verifies `fileLocal` for single-file, cross-file, phased, and tool-call rules; `run_kept_with_input_files_lists_only_non_secret_input_files_and_matches_full_findings` verifies `paths` filtering and finding equivalence with a full run.
- TypeScript unit tests (`rr-local-pool.test.ts`, `rr-local-checks.test.ts`, `rr-checkout-runs.test.ts`, `rr-budgets.test.ts`, `rr-session.test.ts`): parallel file-local checks while `PROCESS_SLOTS` is held, worker reuse/queuing/recovery/shutdown, isolated `inputFiles` outputs on one `RrSession`, and two-lane routing in `CheckoutRerailRuns`.
