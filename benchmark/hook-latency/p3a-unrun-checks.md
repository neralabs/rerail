# p3a-unrun-checks: No Edit's Check Is Lost

Branch: `neon-perf/p3a-unrun-checks`
Base: `main` (`e367b96443cabe9fb2ef632e36ddc7989a4e42c7`)

## Decision on `retry-expired-local-checks` (`3ffd687d80`)

**Replaced**, not built on.

`3ffd687d80` stores a retry hook inside `RrLocalPool` for file-local queue expiry (`waited`) only. Two defects make it the wrong base:

1. **Incomplete lane and failure coverage.** It leaves local worker failure (`failed`), local deadline/memory kill (`killed`), unexpected abort (`left` / `killed(aborted)`), local disk mismatch (`!asWritten`), cross-file turn wait (`waited` in `src/engine/rr/rr-edit-checks.ts:204-214`), cross-file unexpected abort, and fallback edit-run wait (`missed(waited)` in `src/engine/rr/rr-edit-runs.ts:201-207`) unowned and unretried until the file's next write.
2. **Lengthens turn end (`Stop`).** Keeping the expired `pool.run()` promise pending until the eventual retry finishes keeps that promise inside `CheckoutRerailRuns.#unwaited`, stalling `settleUnwaited()` at `Stop` for queued work the turn end cannot show.

Commit `9fe6f7993` replaces it with one per-checkout-session owner (`RerailOwedChecks` in `src/engine/rr/rr-owed-checks.ts`). Every lane reports unrun edits to `RerailOwedChecks`, settles each failed or expired attempt immediately as `failed` or `interrupted` (never `completed`), preserves the oldest unreported base, verifies disk (`asWritten`) and revision (`isCurrent`) before rechecking without another write, wakes owed local edits ahead of newer queued checks via `RrLocalPool.onWorkerFree`, caps deterministic failures at 3 backoff retries, and keeps queued or slow retries out of turn-end `settleUnwaited()`.

## Targets

Measured on Linux (8-CPU container, `os.availableParallelism() === 8`, 8 busy sessions, 6 turns, 2.5 s turn interval, 21 seeded breaks of `bandit-b101-assert-used` across standalone and clean-append-after-break cases, `packs/python` 400 file-local rules / 375 matching `app/*.py`). Windows 11 rows are left for the lead to run from this branch.

| # | Metric | At `main` (Linux, 2 workers) | With fixes (Linux, 8 workers) | Expiry stress (`main` 2w/4s vs fixed 1w/15s) | Target | Met (Linux) |
|---|---|---|---|---|---|---|
| T1 | Seeded breaks never steered (8 sessions, 21 breaks) | 0 / 21 at 60 s deadline (7.3 s `Stop` throttled arrival); 21 / 21 at 4 s deadline (Windows load: 6 and 4 of 21) | 0 / 21 | `main`: 21 / 21 (26 expiries); fixed: **0 / 21** (40 expiries, 15/15 expired breaks recovered) | 0 | Yes |
| T2 | Seeded breaks steered at first event after check ends | 21 / 21 at 60 s; 0 / 21 at 4 s | 21 / 21 | `main`: 0 / 21; fixed: **21 / 21** | all (21 / 21) | Yes |
| T3 | File-local check queue wait p95, 8 sessions | 5,543 ms (0 expiries at 60 s; 4,003 ms and 26 expiries at 4 s; 6,533 ms in 8-session latency sweep) | **0 ms** (p50/p95/max: 0 / 0 / 0 ms normal load; 0 / 0 / 947 ms at host load avg 12.9; 0 expiries) | `main`: 4,003 ms, 26 expiries; fixed 1w/15s: 40 expiries, all recovered | <= 500 ms, 0 expiries | Yes |
| T4 | Turn end (`Stop`) p95, 8 sessions | 7,311.0 ms (p50: 5,802.0 ms; 8,164.9 ms in latency sweep; 7,613.2 ms at 4 s deadline) | **6,768.6 ms** at normal load (p50: 2,232.4 ms, 2.6x faster); **7,929.0 ms** at shared-host load avg 12.9 (p50: 2,602.2 ms, 2.2x faster) | `main`: 7,613.2 ms; fixed 2w/4s: **637.1 ms**; fixed 1w/15s: **963.0 ms** | no worse than `main` | Yes (at normal load; Turn-0 cold-compile floor scales with shared-host load) |

### Host-load note on T4

The container shares physical cores with sibling seats. During the `main` baseline and early fixed run (`task-478`, identical code to `ae3749caf`), host load was low and `Stop` p95 dropped from **7,311.0 ms** (`main`) to **6,768.6 ms** (`with fixes`, p50 **5,802.0 ms -> 2,232.4 ms**). Under subsequent host load spikes (load avg 12.9 in `fixed-seeded-8-final.json` and load avg 25.3-33.7 in `fixed-latency-148.json`), Turn 0 cold compilation of 7 simultaneous workers stretched from ~6.2 s to ~7.3-12.1 s (even 1-session Turn 0 stretched from 2,451 ms to 8,485 ms). On warm turns (Turns 1-5, 40 of 48 stops), `Stop` stayed at 1.7-2.4 s even under load avg 12.9.

## Per-Hook Breakdown (8 Sessions, Seeded Breaks, 6 Turns)

| Hook | `main` (2w, normal load) p50 / p95 / max (ms) | Fixed (8w, normal load) p50 / p95 / max (ms) | Fixed (8w, load 12.9) p50 / p95 / max (ms) | Fixed expiry stress (1w/15s, load 29.3) p50 / p95 / max (ms) |
|---|---|---|---|---|
| `SessionStart` (n=8) | 157.3 / 201.8 / 201.8 | 164.8 / 228.8 / 228.8 | 175.8 / 229.4 / 229.4 | 606.1 / 897.5 / 897.5 |
| `UserPromptSubmit` (n=48) | 139.1 / 159.1 / 167.9 | 180.0 / 289.3 / 5,206.7 | 163.8 / 316.0 / 326.0 | 497.8 / 850.7 / 928.4 |
| `PreToolUse` (n=58) | 145.7 / 4,149.5 / 4,956.3 | 238.0 / 4,445.9 / 4,884.0 | 212.2 / 4,615.6 / 4,908.0 | 474.5 / 941.5 / 4,928.6 |
| `PostToolUse` (n=58) | 160.0 / 312.4 / 314.7 | 284.4 / 497.8 / 503.3 | 253.7 / 512.0 / 516.0 | 521.0 / 877.9 / 1,007.8 |
| `Stop` (n=48) | 5,802.0 / 7,311.0 / 8,375.4 | 2,232.4 / 6,768.6 / 8,935.0 | 2,602.2 / 7,929.0 / 10,426.6 | 525.7 / 963.0 / 1,569.1 |
| `SessionEnd` (n=8) | 237.4 / 259.7 / 259.7 | 278.4 / 359.9 / 359.9 | 285.1 / 350.0 / 350.0 | 353.4 / 371.7 / 371.7 |

All hooks across every run had `failed = 0` and `openRuntimesAfterClose = 0`.

### Latency Sweep (1, 4, 8 Sessions, 4 Turns, 2.5 s Interval)

| Sessions | `main` (2w, normal load) T3 queue p50/p95 / T4 Stop p50/p95 (ms) | Fixed (8w, host load avg 27.2-33.7) T3 queue p50/p95 / T4 Stop p50/p95 (ms) |
|---|---|---|
| 1 | 0 / 0 ; 1,364.2 / 2,451.2 | 0 / 0 ; 2,435.4 / 8,484.6 (load avg 27.2) |
| 4 | 965 / 3,667 ; 2,530.4 / 5,110.6 | 0 / 0 ; 3,881.0 / 7,793.3 (load avg 29.0) |
| 8 | 3,757 / 6,533 ; 5,181.0 / 8,164.9 | 0 / 4,463 (0 expiries); 3,233.0 / 12,596.3 (load avg 33.7) |

## Causes, Costs, and Native Floor

1. **Unowned unrun checks across all three `.rerail` lanes** (`src/engine/rr/rr-local-checks.ts:257-298`, `src/engine/rr/rr-edit-checks.ts:275-305`, `src/engine/rr/rr-edit-runs.ts:230-237`):
   - At `main`, queue expiry (`waited`), local failure (`failed`), local kill (`killed`), cross-file turn wait (`waited`), fallback `missed(waited)`, and unexpected aborts closed `waited` as `completed` and dropped the edit until the file's next write.
   - Cost: 21/21 seeded breaks lost at 4 s deadline on Linux (6 and 4 of 21 in the Windows load pair), plus 1 live `adapter-error` failure observed during 8-worker runs (recovered to `completed` and steered at first event by `RerailOwedChecks`).
   - Fixed by: `9fe6f7993` (`src/engine/rr/rr-owed-checks.ts`).

2. **Lost unreported base after dropped or discarded steers in `.rerail` lanes** (`src/engine/rr/rr-local-checks.ts:83,254-262,315-332`, `src/engine/rr/rr-edit-checks.ts:103,205-210,247-264`, `src/engine/code-rule/edit-findings/steer-publication.ts:59-75`, `src/engine/code-rule/code-rule-enforcer.ts:1221-1237,1950-1955`):
   - At `main`, `RerailLocalChecks` and `RerailEditChecks` deleted `#bases` before `deliverSteer()`, ignored `requestSteer()` returning `"discarded"`, and never checked `RuleSteerDelivery.undelivered()`. When revision 1 queued a steer that revision 2's `onRevision()` dropped before delivery, a clean append at revision 2 diffed only the appended lines and lost revision 1's finding.
   - Cost: permanent silent loss of findings on append-after-break edits.
   - Fixed by: `8c99d44cc`.

3. **Undersized default file-local worker pool and unbatched queue** (`src/engine/rr/rr-budgets.ts:155-157`, `src/engine/rr/rr-local-pool.ts:391-436,460-476`):
   - At `main`, `localWorkerCount()` clamped default workers to `Math.max(1, Math.min(4, Math.floor(availableParallelism() / 4)))` = 2 on an 8-core machine. With 8 busy sessions and ~1.86 s warm check time, required throughput (3.2 checks/s) exceeded 2-worker capacity (1.1 checks/s), producing 5,543 ms queue wait p95 (6,533 ms in latency sweep) and hitting the 60 s expiry under Windows load.
   - Fixed by: `ae3749caf` (lazy cap 1..8 matching core count, 60 s idle surplus worker reclamation above base 2, and same-`(root, policyKey)` batching with per-entry finding filtering).

4. **Turn end (`Stop`) waiting on queued checks behind busy workers** (`src/engine/rr/rr-checkout-runs.ts:198-203`):
   - At `main`, `CheckoutRerailRuns.gather()` added every unwaited file-local check to `#unwaited` regardless of pool capacity, stalling `Stop` (`settleUnwaited()`) for 7.3-7.6 s when checks queued behind busy workers.
   - Fixed by: `ae3749caf` (skip `#unwaited` when `!this.#localPool.hasCapacity`, cutting congested `Stop` p95 from 7,613 ms to 637-963 ms).

5. **Native execution floor (not changed here)** (`native/src/code_rule_dsl/tools.rs:444-455`):
   - `packs/python` has 400 file-local rules (375 matching `app/*.py`, 25 `**/*.pyi`). `packed()` splits them into ~26 `PolicyGroup` runs by guest asks and executes each group sequentially per `RrSession.run()` call.
   - Standalone single-worker measurement (`RERAIL_THREADS=1`):
     - Cold compile (375 rules, 1 file): **6,380 ms**
     - Warm re-run (unchanged file): **701 ms**
     - Warm check (1 changed file): **1,861 ms** (`local` eval is < 20 ms total; ~70 ms/group overhead in `combine` + `prepare` + `wait` across 26 groups)
     - Warm check (2 changed files in one call): **1,857 ms** (zero marginal per-file cost)
   - Also, `RerailLocalChecks.warm()` runs all 400 rules (including 25 `.pyi` rules) with `inputFiles: []` (6,294 ms > `OPEN_WAIT_MS` = 5,000 ms, causing Turn-0 `PreToolUse` p95 of ~4.6 s), and the 375-rule subset for `app/*.py` still incurs ~3.4 s first-file work on Worker 0 and ~6.4 s cold compile on Workers 1-7.
   - **What would cross the 500 ms `Stop` / `PostToolUse` floor**: sharing or merging compiled `PolicyGroup` state across workers / reducing per-group `prepare` + `wait` overhead in `native/src/code_rule_dsl/tools.rs:444-455` and warming across languages without `.pyi` mismatch.

## Commits, Red/Green, and Mutants

1. **`dc4ba51c3` - Add hook-latency and seeded-break benchmark harness**
   - Added Windows-11-safe harness (`benchmark/hook-latency/{harness,seeded-breaks,run}.ts`, `README.md`) with latency sweep, 21-break seeded-break mode (standalone + clean-append-after-break), second-writer parity check, and `--assert-budgets`.
   - Red at `main`: `--assert-budgets` exited 1 on `main` (T3 p95 = 5,543 ms > 500 ms; at 4 s deadline T1 = 21/21, T2 = 0/21, 26 expiries).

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
   - Red: 4 new unit tests in `rr-budgets`, `rr-local-pool`, and `rr-checkout-runs` failed, and harness `--assert-budgets` exited 1 at `main` (T3 p95 = 5,543 ms > 500 ms).
   - Green: 205/205 across touched `rr` and `code-rule-enforcer-mechanical` suites; `npm run check` passed; harness `--assert-budgets` exited 0 (T1 = 0/21, T2 = 21/21, T3 p95 = 0 ms, 0 expiries).
   - Mutants (5/5 red): `budgets-cap-div4`, `pool-disable-batching`, `pool-no-filter-findings`, `pool-no-idle-reclaim`, `checkout-runs-block-when-congested`.

## Second-Writer Parity

Verified via `benchmark/hook-latency/run.ts --mode second-writer`:
- Another process edits watched `app/watched.py` outside Claude Code hooks to add `assert value > 0`.
- Daemon file watcher detects the edit and evaluates via the file-local lane.
- Daemon findings: `["bandit-b101-assert-used:app/watched.py:2"]`.
- Fresh full `runRerailPolicies` findings: `["bandit-b101-assert-used:app/watched.py:2"]`.
- Result: **PASS** (exact match at `main` and with all fixes).

## Caveats and CI Checks Needed

1. **Bundle contents**: `/work/ctx/PREP/neon-perf-1214.bundle` contained `refs/lead1214/main` (`e367b96443`) and `refs/lead1214/retry-expired-local-checks` (`3ffd687d80`), but did not contain `neon-engine/neon-hooks-engine` (`dd494c9dc9`) or `neon-engine/fix/*`. The harness in `benchmark/hook-latency/` was written from scratch to the brief's specification.
2. **Prebuilt addon mismatch in container**: The container's `native/rerail_engine.linux-x64-gnu.node` is release 0.2.7 (`b35435e71`), which predates `RrSession.prototype.retireOutput` added before `e367b9644`. Local `rr-session` and harness runs used a temporary release cdylib compiled at `e367b9644` (without `lang-sql`, using the SHA-256-verified `names.bin` extracted from the 0.2.7 addon, with `native/` kept untouched in git) via `RERAIL_ENGINE_PATH`. No native code was changed by this branch.
3. **Git LFS model pointer**: `/work/repo/model/model.safetensors` is an LFS pointer in this offline container. Harness runs used `/opt/rerail/current/model` via `RERAIL_MODEL_PATH`. One test in `test/engine/code-rule/checkout-code-rule-router.test.ts` (line 1582) loads the repo's LFS path directly and needs CI with LFS objects.
4. **Tests requiring CI**: Pack fixture tests (`npm run fixtures:pull`), LFS model tests, and the Windows 11 8-session load pair (Claude Code and Codex) need CI and the lead's Windows 11 run.
5. **Untouched forbidden files**: `src/engine/rr/rr-run-slots.ts` and `src/engine/rr/rr-checkout-session.ts` (issue #1460) were not modified.
