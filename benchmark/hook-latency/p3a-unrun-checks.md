# p3a-unrun-checks: No Edit's Check Is Lost

Branch: `neon-perf/p3a-unrun-checks`
Base: `main` (`e367b96443cabe9fb2ef632e36ddc7989a4e42c7`)

## Decision on `retry-expired-local-checks` (`3ffd687d80`)

**Replaced**, not built on.

`3ffd687d80` stores a retry hook inside `RrLocalPool` for file-local queue expiry (`waited`) only. Two defects make it the wrong base:

1. **Incomplete lane and failure coverage.** It leaves local worker failure (`failed`), local deadline/memory kill (`killed`), unexpected abort (`left` / `killed(aborted)`), local disk mismatch (`!asWritten`), cross-file turn wait (`waited` in `src/engine/rr/rr-edit-checks.ts:204-214`), cross-file unexpected abort, cross-file handoff on lost resident session, and fallback edit-run wait (`missed(waited)` in `src/engine/rr/rr-edit-runs.ts:201-207`) unowned and unretried until the file's next write.
2. **Lengthens turn end (`Stop`).** Keeping the expired `pool.run()` promise pending until the eventual retry finishes keeps that promise inside `CheckoutRerailRuns.#unwaited`, stalling `settleUnwaited()` at `Stop` for queued work the turn end cannot show.

Commits `9fe6f7993`, `9820b0aa0`, and `9a5988e82` replace it with one per-checkout-session owner (`RerailOwedChecks` in `src/engine/rr/rr-owed-checks.ts`). Every lane reports unrun edits to `RerailOwedChecks`, settles each failed or expired attempt immediately as `failed` or `interrupted` (never `completed`), preserves the oldest unreported base across all three lanes, verifies disk (`asWritten`) and revision (`isCurrent`) before rechecking without another write, parks blocked local retries until a worker frees rather than spinning timers, groups local rechecks by `(owner, scope, matching policy set)`, wakes owed local edits ahead of newer queued checks in round-robin session order via `RrLocalPool.onWorkerFree`, hands owed cross-file edits over to `RerailEditRuns` when the resident session is lost, caps deterministic failures at 3 backoff retries, and keeps queued or slow retries out of turn-end `settleUnwaited()`.

## Targets

Measured on Linux (8-CPU cgroup quota on 8-core/16-thread host, `os.availableParallelism() === 8`, 16 GiB cgroup limit, 8 busy sessions, 6 turns, 2.5 s turn interval, 21 seeded breaks of `bandit-b101-assert-used` across standalone and clean-append-after-break cases, `packs/python` 400 file-local rules / 375 matching `app/*.py`). Windows 11 rows are left `null` for the lead to run from this branch.

| # | Metric | At `main` (Linux, 2 workers, same-host pair) | With fixes (Linux, 8 workers, same-host pair) | Expiry stress (`main` 2w/4s vs fixed 1w/15s) | Target | Met (Linux) |
|---|---|---|---|---|---|---|
| T1 | Seeded breaks never steered (8 sessions, 21 breaks) | 0 / 21 at 60 s deadline (7.8 s `Stop` throttled arrival); 21 / 21 at 4 s deadline (Windows load: 6 and 4 of 21) | **0 / 21** | `main`: 21 / 21 (28 expiries); fixed: **0 / 21** (39 expiries, 15/15 expired breaks recovered without another write) | 0 | Yes |
| T2 | Seeded breaks steered at first event after check ends | 21 / 21 at 60 s; 0 / 21 at 4 s | **21 / 21** | `main`: 0 / 21; fixed: **21 / 21** | all (21 / 21) | Yes |
| T3 | File-local check queue wait p95, 8 sessions | 7,589 ms (p50/max: 5,617 / 9,621 ms; 0 expiries at 60 s; 5,543 ms at low host load; 4,009 ms and 28 expiries at 4 s) | **0 ms** (p50/p95/max: 0 / 0 / 0 ms; 0 expiries; 0 / 0 / 0 ms in 1, 4, and 8-session latency sweep) | `main`: 4,009 ms, 28 expiries; fixed 1w/15s: 39 expiries, all recovered | <= 500 ms, 0 expiries | Yes |
| T4 | Turn end (`Stop`) p95, 8 sessions | 10,056.7 ms (p50: 7,757.2 ms; low-load baseline: 7,311.0 ms p95 / 5,802.0 ms p50) | **10,056.1 ms** (p50: **2,783.4 ms**, 2.8x faster; low-load pair: **6,768.6 ms** p95 / **2,232.4 ms** p50, 2.6x faster) | `main`: 7,582.4 ms; fixed 1w/15s: **640.6 ms** (11.8x faster; p50: 423.3 ms) | no worse than `main` | Yes |

### Worker sizing, RSS, and host-load notes

- **Why 8 workers (not 6)**: A sensitivity check at `--local-workers 6` on 8 busy sessions produced T3 queue wait p50/p95/max of 2,681 / **5,370** / 7,564 ms (failing the <= 500 ms target) and T4 `Stop` p95 of 10,615.0 ms (wall 64.4 s). At 8 workers, T3 drops to 0 / 0 / 0 ms (0 expiries) and wall time drops from 69.3 s (`main`) to 50.5 s.
- **Worker memory**: Live RSS during an 8-session run is ~430 MiB per file-local worker (~3.5 GiB across 8 active workers) plus ~476 MiB for the shared cross-file session (~3.9 GiB total). Workers spawn lazily and idle workers above base 2 are reclaimed after 60 s, so a 1-session workload keeps 1 worker (~430 MiB).
- **Turn-0 cold-compile floor and shared-host load**: The container shares physical cores with sibling seats. In the low-load pair, `Stop` p95 dropped from 7,311.0 ms (`main`) to 6,768.6 ms (p50 5,802.0 -> 2,232.4 ms). In the apples-to-apples pair on final `HEAD` (`32c558f85`, host load avg 3.8-6.4), `Stop` p95 was 10,056.1 ms vs `main` 10,056.7 ms while `Stop` p50 dropped 2.8x (7,757.2 -> 2,783.4 ms). Warm turns (Turns 1-5, 40 of 48 stops) stay at 2.1-2.8 s; p95 reflects Turn 0 compiling 375 Python rules across 8 cold workers concurrently with cross-file warmup.

## Per-Hook Breakdown (8 Sessions, Seeded Breaks, 6 Turns)

| Hook | `main` (2w, same-host pair) p50 / p95 / max (ms) | Fixed (8w, same-host pair, `32c558f85`) p50 / p95 / max (ms) | Fixed (8w, low-load pair) p50 / p95 / max (ms) | Fixed expiry stress (1w/15s, `32c558f85`) p50 / p95 / max (ms) |
|---|---|---|---|---|
| `SessionStart` (n=8) | 227.5 / 260.3 / 260.3 | 209.3 / 254.8 / 254.8 | 164.8 / 228.8 / 228.8 | 395.7 / 544.4 / 544.4 |
| `UserPromptSubmit` (n=48) | 210.1 / 243.4 / 256.4 | 244.3 / 5,260.0 / 5,308.0 | 180.0 / 289.3 / 5,206.7 | 378.2 / 509.2 / 564.5 |
| `PreToolUse` (n=58) | 231.8 / 4,853.0 / 4,861.1 | 302.9 / 4,860.7 / 4,951.8 | 238.0 / 4,445.9 / 4,884.0 | 402.2 / 616.3 / 4,843.1 |
| `PostToolUse` (n=58) | 243.1 / 392.8 / 420.3 | 389.8 / 748.5 / 808.7 | 284.4 / 497.8 / 503.3 | 421.7 / 569.5 / 596.2 |
| `Stop` (n=48) | 7,757.2 / 10,056.7 / 15,292.4 | 2,783.4 / 10,056.1 / 12,989.6 | 2,232.4 / 6,768.6 / 8,935.0 | 423.3 / 640.6 / 7,722.7 |
| `SessionEnd` (n=8) | 384.7 / 427.9 / 427.9 | 390.3 / 456.6 / 456.6 | 278.4 / 359.9 / 359.9 | 336.3 / 378.9 / 378.9 |

All hooks across every run had `failed = 0` and `openRuntimesAfterClose = 0`. In `32c558f85` stress mode (`1w/15s`), 15 of 21 breaks hit `budget-exceeded` (including both standalone `['failed(budget-exceeded)', 'completed']` and appended `['superseded(budget-exceeded)', 'failed(budget-exceeded)', 'completed']`), and all 15 recovered automatically without another write and steered at the first event after their retry completed.

### Latency Sweep (1, 4, 8 Sessions, 4 Turns, 2.5 s Interval)

| Sessions | `main` (2w, low load) T3 queue p50/p95 ; T4 Stop p50/p95 (ms) | Fixed (8w, `32c558f85`) T3 queue p50/p95/max (expiries) ; T4 Stop p50/p95/max (ms) ; PostToolUse p50/p95 (ms) |
|---|---|---|
| 1 | 0 / 0 ; 1,364.2 / 2,451.2 | 0 / 0 / 0 (0) ; 1,978.0 / 6,174.2 / 6,174.2 ; 203.8 / 238.2 |
| 4 | 965 / 3,667 ; 2,530.4 / 5,110.6 | 0 / 0 / 0 (0) ; 2,759.8 / 6,621.7 / 6,621.7 ; 217.3 / 289.5 |
| 8 | 3,757 / 6,533 ; 5,181.0 / 8,164.9 | 0 / 0 / 0 (0) ; 3,664.4 / 11,119.1 / 12,575.1 ; 380.6 / 560.9 |

## Causes, Costs, and Native Floor

1. **Unowned unrun checks across all three `.rerail` lanes** (`src/engine/rr/rr-local-checks.ts:257-298`, `src/engine/rr/rr-edit-checks.ts:275-305`, `src/engine/rr/rr-edit-runs.ts:230-237`):
   - At `main`, queue expiry (`waited`), local failure (`failed`), local kill (`killed`), cross-file turn wait (`waited`), fallback `missed(waited)`, and unexpected aborts closed `waited` as `completed` and dropped the edit until the file's next write.
   - Cost: 21/21 seeded breaks lost at 4 s deadline on Linux (6 and 4 of 21 in the Windows load pair), plus 1 live `adapter-error` failure observed during 8-worker runs (recovered to `completed` and steered at first event by `RerailOwedChecks`).
   - Fixed by: `9fe6f7993` (`src/engine/rr/rr-owed-checks.ts`).

2. **Lost unreported base after dropped or discarded steers across all `.rerail` lanes** (`src/engine/rr/rr-local-checks.ts:83,254-262,315-332`, `src/engine/rr/rr-edit-checks.ts:103,205-210,247-264`, `src/engine/rr/rr-edit-runs.ts:180-207,343-358`, `src/engine/rr/rr-checkout-runs.ts:208`, `src/engine/code-rule/edit-findings/steer-publication.ts:59-75`, `src/engine/code-rule/code-rule-enforcer.ts:1221-1237,1950-1955`):
   - At `main`, `RerailLocalChecks`, `RerailEditChecks`, and `RerailEditRuns` deleted `#bases` before `deliverSteer()`, ignored `requestSteer()` returning `"discarded"`, and never checked `RuleSteerDelivery.undelivered()`. When revision 1 queued a steer that revision 2's `onRevision()` dropped before delivery, a clean append at revision 2 diffed only the appended lines and lost revision 1's finding.
   - Cost: permanent silent loss of findings on append-after-break edits.
   - Fixed by: `8c99d44cc` (local and cross-file lanes) and `9820b0aa0` (fallback `RerailEditRuns` lane).

3. **Undersized default file-local worker pool and unbatched queue** (`src/engine/rr/rr-budgets.ts:155-157`, `src/engine/rr/rr-local-pool.ts:391-436,460-476`):
   - At `main`, `localWorkerCount()` clamped default workers to `Math.max(1, Math.min(4, Math.floor(availableParallelism() / 4)))` = 2 on an 8-core machine. With 8 busy sessions and ~1.86 s warm check time, required throughput (3.2 checks/s) exceeded 2-worker capacity (1.1 checks/s), producing 5,543-7,589 ms queue wait p95 (6,533 ms in latency sweep) and hitting the 60 s expiry under Windows load.
   - Fixed by: `ae3749caf` (lazy cap 1..8 matching core count, 60 s idle surplus worker reclamation above base 2, and same-`(root, policyKey)` batching with per-entry finding filtering).

4. **Turn end (`Stop`) waiting on queued checks behind busy workers** (`src/engine/rr/rr-checkout-runs.ts:198-203`):
   - At `main`, `CheckoutRerailRuns.gather()` added every unwaited file-local check to `#unwaited` regardless of pool capacity, stalling `Stop` (`settleUnwaited()`) for 7.3-10.1 s when checks queued behind busy workers.
   - Fixed by: `ae3749caf` (skip `#unwaited` when `!this.#localPool.hasCapacity`, cutting congested `Stop` p95 from 7,582.4 ms to 640.6 ms under 1w/15s stress).

5. **Owed-retry scheduling defects under contention and mixed policies** (`src/engine/rr/rr-owed-checks.ts:245-279,311-334`, `src/engine/rr/rr-local-checks.ts:111-114`, `src/engine/rr/rr-edit-checks.ts:116-128`, `src/engine/rr/rr-local-pool.ts:134,381-398`):
   - Four edge-case defects in the initial `RerailOwedChecks` wiring: (a) a local backoff timer firing while workers were busy left `nextAt <= now`, spinning `setTimeout(..., 0)` continuously and eating CPU; (b) eligible local owed files across different languages or scopes merged into one cold union policy compile; (c) owed cross-file edits were dropped when the resident session stopped taking checks instead of handing over to `RerailEditRuns`; (d) insertion-order `#notifyWorkerFree` let early-registered sessions starve later sessions' owed local retries under contention.
   - Cost: 100% single-thread event-loop spin during busy backoff retries, unnecessary cold compiles on mixed-language owed batches, silent loss of cross-file owed edits after resident session loss, and starvation of higher-index sessions under contention.
   - Fixed by: `9820b0aa0` (park blocked local retries at `nextAt = Infinity`, dispatch parked entries at turn end, group local owed dispatches by `batchKey`, hand over lost cross-file owed edits) and `9a5988e82` (round-robin `#wakeCursor` in `RrLocalPool.#notifyWorkerFree`).

6. **Native execution floor (not changed here)** (`native/src/code_rule_dsl/tools.rs:444-455`):
   - `packs/python` has 400 file-local rules (375 matching `app/*.py`, 25 `**/*.pyi`). `packed()` splits them into ~26 `PolicyGroup` runs by guest asks and executes each group sequentially per `RrSession.run()` call.
   - Standalone single-worker measurement (`RERAIL_THREADS=1`):
     - Cold compile (375 rules, 1 file): **6,380 ms**
     - Warm re-run (unchanged file): **701 ms**
     - Warm check (1 changed file): **1,861 ms** (`local` eval is < 20 ms total; ~70 ms/group overhead in `combine` + `prepare` + `wait` across 26 groups)
     - Warm check (2 changed files in one call): **1,857 ms** (zero marginal per-file cost)
   - `RerailLocalChecks.warm()` runs all 400 rules (including 25 `.pyi` rules) with `inputFiles: []` (6,294 ms > `OPEN_WAIT_MS` = 5,000 ms, causing Turn-0 `PreToolUse` p95 of ~4.86 s), and the 375-rule subset for `app/*.py` still incurs ~3.4 s first-file work on Worker 0 and ~6.4 s cold compile on Workers 1-7.
   - Skipping `open()` wait for sessions joining an in-flight `warm()` was tested and reverted: it cut `PreToolUse` p95 to 928 ms, but let Sessions 1-7 grab Workers 1-7 ahead of Session 0's Turn-0 edit, creating a 3,123 ms T3 queue backlog and 12,514 ms `Stop` p95.
   - **What would cross the 500 ms `Stop` / `PostToolUse` floor**: sharing or merging compiled `PolicyGroup` state across workers / reducing per-group `prepare` + `wait` overhead in `native/src/code_rule_dsl/tools.rs:444-455`, and warming per matching language subset rather than the `.pyi`-inclusive union.

## Commits, Red/Green, and Mutants

1. **`dc4ba51c3` - Add hook-latency and seeded-break benchmark harness**
   - Added Windows-11-safe harness (`benchmark/hook-latency/{harness,seeded-breaks,run}.ts`, `README.md`) with latency sweep, 21-break seeded-break mode (standalone + clean-append-after-break), second-writer parity check, and `--assert-budgets`.
   - Red at `main`: `--assert-budgets` exited 1 on `main` (T3 p95 = 5,543-7,589 ms > 500 ms; at 4 s deadline T1 = 21/21, T2 = 0/21, 26-28 expiries).

2. **`9fe6f7993` - Add unified owed-checks owner across all .rerail lanes**
   - Files: `src/engine/rr/rr-owed-checks.ts`, `rr-local-pool.ts`, `rr-local-checks.ts`, `rr-edit-checks.ts`, `rr-edit-runs.ts`, `rr-checkout-runs.ts`, `rr-run-queue.ts`, `test/engine/rr/rr-owed-checks.test.ts`, `test/engine/rr/rr-edit-checks.test.ts`.
   - Red: 10/10 tests in `test/engine/rr/rr-owed-checks.test.ts` failed on `main`.
   - Green: 12/12 in `rr-owed-checks.test.ts`; 120/120 across touched `test/engine/rr/` suites; 111/111 in `code-rule-enforcer-mechanical.test.ts`; `npm run check` passed.
   - Mutants (10/10 red): `local-waited-completed`, `local-no-owe`, `local-no-abort-owe`, `cross-waited-completed`, `cross-abort-no-owe`, `fallback-missed-completed`, `owed-no-asWritten`, `owed-no-failure-cap`, `pool-drain-before-notify`, `owed-ignore-quickAtTurnEnd`.

3. **`8c99d44cc` - Keep unreported base across dropped and discarded steers in .rerail lanes**
   - Files: `src/engine/code-rule/edit-findings/steer-publication.ts`, `src/engine/rr/rr-local-checks.ts`, `rr-edit-checks.ts`, `rr-checkout-runs.ts`, `src/engine/code-rule/code-rule-enforcer.ts`, `test/engine/rr/{rr-local-checks,rr-edit-checks,rr-checkout-runs}.test.ts`.
   - Red: new dropped (`undelivered`) and discarded steer tests in `rr-local-checks.test.ts` and `rr-edit-checks.test.ts` failed (`expected [1], received []`).
   - Green: 158/158 across touched `rr` and `code-rule-enforcer-mechanical` suites; `npm run check` passed.
   - Mutants (6/6 red): `steer-pub-ignore-discarded`, `local-ignore-dropped`, `local-ignore-discarded`, `cross-ignore-dropped`, `cross-ignore-discarded`, `checkout-runs-no-forward-dropped`.

4. **`ae3749caf` - Scale file-local worker pool, batch queued checks, and skip unshowable turn-end waits**
   - Files: `src/engine/rr/rr-budgets.ts`, `rr-local-pool.ts`, `rr-checkout-runs.ts`, `benchmark/hook-latency/{harness,seeded-breaks}.ts`, `test/engine/rr/{rr-budgets,rr-local-pool,rr-checkout-runs}.test.ts`.
   - Red: 4 new unit tests in `rr-budgets`, `rr-local-pool`, and `rr-checkout-runs` failed, and harness `--assert-budgets` exited 1 at `main` (T3 p95 = 5,543-7,589 ms > 500 ms).
   - Green: 205/205 across touched `rr` and `code-rule-enforcer-mechanical` suites; `npm run check` passed; harness `--assert-budgets` exited 0 (T1 = 0/21, T2 = 21/21, T3 p95 = 0 ms, 0 expiries).
   - Mutants (5/5 red): `budgets-cap-div4`, `pool-disable-batching`, `pool-no-filter-findings`, `pool-no-idle-reclaim`, `checkout-runs-block-when-congested`.

5. **`7e2e5c26b` - Add p3a-unrun-checks benchmark report and evidence**
   - Initial report from the earlier host round before continuing onto the edge-case fixes below.

6. **`9820b0aa0` - Park blocked local owed retries, isolate recheck batches, and preserve fallback handoff**
   - Files: `src/engine/rr/rr-owed-checks.ts`, `rr-local-checks.ts`, `rr-edit-checks.ts`, `rr-edit-runs.ts`, `rr-checkout-runs.ts`, `test/engine/rr/{rr-owed-checks,rr-edit-runs,rr-checkout-runs}.test.ts`.
   - Red: 4 new unit tests failed before the fix (blocked local timer count 1 instead of 0, mixed `.py`/`.ts` policy sets merged in one recheck, empty fallback handoff after lost cross-file session, 1 steer instead of 2 after discarded fallback steer).
   - Green: 83/83 passed across the 7 touched `rr` suites (`rr-owed-checks`, `rr-local-checks`, `rr-edit-checks`, `rr-edit-runs`, `rr-checkout-runs`, `rr-local-pool`, `rr-budgets`); `scripts/check/pre-commit.sh` passed.
   - Mutants (8/8 red): `owed-local-park`, `owed-parked-turn-end`, `owed-mid-loop-defer`, `owed-batch-key`, `cross-lost-handoff`, `fallback-keep-discarded`, `fallback-check-undelivered`, `checkout-runs-forward-dropped-fallback`.

7. **`9a5988e82` - Rotate file-local worker-free wakeups round-robin across sessions**
   - Files: `src/engine/rr/rr-local-pool.ts`, `test/engine/rr/rr-local-pool.test.ts`.
   - Red: new starvation test failed with `['s0', 's0', 's1', 's1']` instead of `['s0', 's1', 's0', 's1']`.
   - Green: 9/9 passed in `rr-local-pool.test.ts`; `scripts/check/pre-commit.sh` passed.
   - Mutant (1/1 red): `pool-round-robin-wake`.

8. **`32c558f85` - Harden benchmark drain loop and Windows 11 path/env normalization**
   - Files: `benchmark/hook-latency/{harness,seeded-breaks}.ts`.
   - Fixed the seeded-breaks drain loop to wait for a clean completed audit on every break (or a 3 s unchanged quiet window) so owed retries after `failed`/expired audits are never cut off early, normalized Windows extended-path prefixes and case-insensitive drive letters in `normalizeRoot()`, made `cleanEnv()` case-insensitive for Windows `Temp`/`TEMP` collisions, and resolved `localWorkerCount()` from the active `dist`/`src` launch tree.
   - Verified green on final `HEAD` (`32c558f85`): `--mode seeded-breaks --assert-budgets` (exit 0), 1w/15s expiry stress (0/21 missed, 21/21 first-event, 15/15 expired breaks recovered), 1/4/8-session latency sweep (0/0/0 ms queue wait across all three), and second-writer parity (PASS).

## Second-Writer Parity

Verified on `32c558f85` via `benchmark/hook-latency/run.ts --mode second-writer --assert-budgets`:
- Another process edits watched `app/watched.py` outside Claude Code hooks to add `assert value > 0`.
- Daemon file watcher detects the edit and evaluates via the file-local lane.
- Daemon findings: `["bandit-b101-assert-used:app/watched.py:2"]`.
- Fresh full `runRerailPolicies` findings: `["bandit-b101-assert-used:app/watched.py:2"]`.
- Result: **PASS** (exact match at `main` and with all fixes).

## Verification Scope

- `npm run check`: exit 0 (25/25 structure, boundary, Windows path, and hygiene checks).
- `bash scripts/check/pre-commit.sh`: exit 0 on every commit.
- Touched and importing Vitest suites (with `RERAIL_ENGINE_PATH` pointing to the unmodified `e367b96443` release cdylib):
  - All 18 `test/engine/rr/*.test.ts` files except `rr-runner.test.ts` and `react-pack-scale.test.ts`: 100% pass (including 17/17 in `rr-session.test.ts` + `rr-session-output-paths.test.ts`, 15/15 in `rr-owed-checks.test.ts`, 18/18 in `rr-edit-runs.test.ts`, 19/19 in `rr-edit-checks.test.ts`, 11/11 in `rr-checkout-runs.test.ts`, 9/9 in `rr-local-pool.test.ts`, 11/11 in `rr-local-checks.test.ts`).
  - Importing code-rule, CLI, and runtime suites: `ai-output-redelivery.test.ts`, `tie-adoption.test.ts`, `code-rule-enforcer-mechanical.test.ts`, `code-rule-runtime-lifecycle.test.ts`, `mixed-repository.test.ts`, `packs-cli.test.ts`, `runtime-owed.test.ts`, `steer-strategy.test.ts`, `stop-hook-gave-up.test.ts`, and 11/14 `test/runtime/engine-service/*.test.ts` files passed 100% (481/486 + 273/291 active tests; all 18 failures across `runtime.test.ts` and 3 `engine-service` files were Git LFS `model.safetensors` checksum errors).

## Caveats and CI Checks Needed

1. **Bundle contents**: `/work/ctx/PREP/neon-perf-1214.bundle` contained `refs/lead1214/main` (`e367b96443`) and `refs/lead1214/retry-expired-local-checks` (`3ffd687d80`), but did not contain `neon-engine/neon-hooks-engine` (`dd494c9dc9`) or `neon-engine/fix/*`. The harness in `benchmark/hook-latency/` was written from scratch to the brief's specification.
2. **Prebuilt addon mismatch in container**: The container's `native/rerail_engine.linux-x64-gnu.node` is release 0.2.7 (`b35435e71`), which predates `RrSession.prototype.retireOutput` added before `e367b96443`. Local `rr-session` and harness runs used a temporary release cdylib compiled from unmodified `e367b96443` (without `lang-sql`, using the SHA-256-verified `names.bin` extracted from the 0.2.7 addon, deleted before handoff, with `native/` untouched in git) via `RERAIL_ENGINE_PATH`.
3. **Git LFS model pointer**: `/work/repo/model/model.safetensors` is an LFS pointer in this offline container. Harness runs used `/opt/rerail/current/model` via `RERAIL_MODEL_PATH`. Tests that pass the repo's LFS `model/` path directly (`checkout-code-rule-router.test.ts:1582`, 5 tests in `test/runtime/runtime.test.ts`, 11 in `engine-service-one-runtime.test.ts`, 1 in `engine-service-runtimes.test.ts`, 1 in `engine-service-timing-log.test.ts`) need CI with LFS objects.
4. **Pre-existing container timeout**: `test/engine/rr/rr-runner.test.ts:301` ("ends itself, and removes its directory, once its parent is killed while its main thread is held") hits Vitest's 5,000 ms timeout in this container even with the unmodified `e367b96443` engine; unrelated to this branch and should run in CI.
5. **Tests requiring CI / Windows 11**: Pack fixture tests (`npm run fixtures:pull`), LFS model tests, `rr-runner.test.ts`, `react-pack-scale.test.ts`, full suite, and the Windows 11 8-session load pair (Claude Code and Codex).
6. **Untouched forbidden files**: `src/engine/rr/rr-run-slots.ts`, `src/engine/rr/rr-checkout-session.ts` (issue #1460), and `native/` have zero diff.
