# Finding Delivery Evidence Report (`p3b-finding-delivery`)

Branch: `neon-perf/p3b-finding-delivery`
Base commit: `e367b96443cabe9fb2ef632e36ddc7989a4e42c7`
Machine: Linux x64 container, 8 CPUs (`os.availableParallelism() === 8`), offline (`CARGO_NET_OFFLINE=true`), prebuilt `native/rerail_engine.linux-x64-gnu.node` (release `0.2.7`).
Rule under test: `bandit-b101-assert-used` (`packs/python`, active in `steer` mode alongside the other 248 default-on file-local Python rules).

## 1. Targets Table (`main` vs. with fixes)

Workload: 8 busy sessions in separate Git worktrees, 5 active turns per session, 4 file writes per turn (`21` seeded `bandit-b101-assert-used` breaks: 14 `no-later-write`, 7 `append-after-break`, plus 1 fixed-before-delivery control and follow-up read events), default 60 s local queue deadline (`RERAIL_RR_DEADLINE_MS` unset).

| # | Metric | System | At `main` (`e367b9644`) | With fixes (`7ba399080`) | Target | Met |
|---|---|---|---|---|---|---|
| T1 | Seeded breaks never steered (Claude Code, 8 sessions) | Linux | `5/21` (`3` no-later-write, `2` append-after-break) | `0/21` (`0` no-later-write, `0` append-after-break) | `0` | Yes |
| T1 | Seeded breaks never steered (Codex, 8 sessions) | Linux | `6/21` (`4` no-later-write, `2` append-after-break) | `0/21` (`0` no-later-write, `0` append-after-break) | `0` | Yes |
| T1 | Seeded breaks never steered | Windows 11 | `null` (baseline load: 6 and 4 of 21; lead runs on Windows) | `null` | `0` | `null` |
| T2 | Seeded breaks steered at first eligible event (Claude Code, 8 sessions) | Linux | `16/21` (`0` duplicates, `0` false steers) | `21/21` (`0` duplicates, `0` false steers) | `21/21` (all) | Yes |
| T2 | Seeded breaks steered at first eligible event (Codex, 8 sessions) | Linux | `15/21` (`0` duplicates, `0` false steers) | `21/21` (`0` duplicates, `0` false steers) | `21/21` (all) | Yes |
| T2 | Seeded breaks steered at first eligible event | Windows 11 | `null` | `null` | `all` | `null` |
| T3 | File-local queue wait p95 and expiries (Claude Code, 8 sessions) | Linux | `60,002 ms`, `24` expiries (p50 `43,935 ms`, max `60,008 ms`) | `6,157 ms` (`8,547 ms` at host load 38), `0` expiries (p50 `979 ms`) | `<= 500 ms`, `0` expiries | No (expiries met: `0`; wait floored by prebuilt 26-group native addon) |
| T3 | File-local queue wait p95 and expiries (Codex, 8 sessions) | Linux | `60,003 ms`, `30` expiries (p50 `47,137 ms`, max `60,004 ms`) | `9,719 ms` (`10,424 ms` at host load 38), `0` expiries (p50 `1,164 ms`) | `<= 500 ms`, `0` expiries | No (expiries met: `0`; wait floored by prebuilt 26-group native addon) |
| T3 | File-local queue wait p95 and expiries | Windows 11 | `null` | `null` | `<= 500 ms`, `0` expiries | `null` |
| T4 | Turn end (`Stop`) p95 (Claude Code, 8 sessions) | Linux | `15,443.1 ms` (p50 `15,335.8 ms`) | `8,749.4 ms` (`12,982.7 ms` at host load 38; p50 `3,847.8 ms`) | `<= main` | Yes |
| T4 | Turn end (`Stop`) p95 (Codex, 8 sessions) | Linux | `15,479.2 ms` (p50 `15,384.5 ms`) | `13,074.0 ms` (p50 `6,718.6 ms`, host load 31) | `<= main` | Yes |
| T4 | Turn end (`Stop`) p95 | Windows 11 | `null` | `null` | `<= main` | `null` |

### Scaling and Concurrency Measurements

| Scenario (Claude Code, `seeded-breaks`) | Workers | T1 | T2 | T3 queue wait p50 / p95 / max | Expiries | T4 `Stop` p50 / p95 |
|---|---:|---:|---:|---|---:|---|
| 1 session, 3 turns, 4 edits/turn (`main`) | 2 | `0/1` | `1/1` | `0 / 5,159 / 5,159 ms` | 0 | `5,080.0 / 7,080.7 ms` |
| 1 session, 3 turns, 4 edits/turn (with fixes) | 4 | `0/1` | `1/1` | `0 / 0 / 0 ms` | 0 | `2,632.3 / 6,649.1 ms` |
| 4 sessions, 3 turns, 4 edits/turn (`main`) | 2 | `0/7` | `7/7` | `6,254 / 12,674 / 14,036 ms` | 0 | `9,310.5 / 15,230.8 ms` |
| 4 sessions, 3 turns, 4 edits/turn (with fixes) | 4 | `0/7` | `7/7` | `357 / 5,891 / 6,078 ms` | 0 | `2,942.6 / 15,198.7 ms` |
| 8 sessions, 6 turns, 1 edit/turn (`main`) | 2 | `0/20` | `20/20` | `7,297 / 9,593 / 10,716 ms` | 0 | `10,246.9 / 12,602.4 ms` |
| 8 sessions, 6 turns, 1 edit/turn (with fixes) | 4 | `0/21` | `21/21` | `938 / 5,634 / 6,223 ms` | 0 | `4,211.3 / 9,457.8 ms` |
| 8 sessions, 5 turns, 4 edits/turn (`--shared-checkout`, with fixes) | 4 | `0/21` | `21/21` | `1,028 / 3,925 / 4,920 ms` | 0 | `3,558.8 / 4,364.5 ms` |
| 8 sessions, 5 turns, 4 edits/turn (probe: 4 workers, low load) | 4 | `0/21` | `21/21` | `979 / 6,157 / 8,091 ms` | 0 | `3,847.8 / 8,749.4 ms` |
| 8 sessions, 5 turns, 4 edits/turn (probe: 6 workers, low load) | 6 | `0/21` | `21/21` | `989 / 6,305 / 8,727 ms` | 0 | `4,995.4 / 11,283.1 ms` |
| 8 sessions, 5 turns, 4 edits/turn (probe: 8 workers, oversubscribed) | 8 | `0/21` | `21/21` | `906 / 8,098 / 9,686 ms` | 0 | `5,962.2 / 15,735.7 ms` |

Worker-count sweep note: running 8 workers on 8 CPUs oversubscribed the machine beside the daemon, 8 hook processes, and cross-file warm-up, worsening both queue wait p95 (`8,098 ms` vs `6,157 ms`) and `Stop` p95 (`15,735.7 ms` vs `8,749.4 ms`). Half the cores (`4` on 8 CPUs) gave the best latency on every hook.

## 2. Per-Hook Breakdown (8 Sessions, 5 Turns, 4 Edits/Turn)

### Claude Code

| Hook | `n` | `main` p50 | `main` p95 | `main` max | Fixed (4w, low load) p50 / p95 | Fixed (4w, load 38) p50 / p95 |
|---|---:|---:|---:|---:|---|---|
| `SessionStart` | 8 | `507.6 ms` | `567.8 ms` | `567.8 ms` | `499.5 / 546.2 ms` | `613.4 / 689.9 ms` |
| `UserPromptSubmit` | 40 | `307.6 ms` | `381.9 ms` | `386.0 ms` | `188.2 / 294.8 ms` | `265.9 / 471.0 ms` |
| `PreToolUse` | 177 | `399.9 ms` | `607.6 ms` | `4,721.5 ms` | `238.1 / 505.7 ms` | `393.2 / 751.3 ms` |
| `PostToolUse` | 177 | `477.9 ms` | `592.7 ms` | `679.8 ms` | `272.0 / 535.8 ms` | `427.2 / 741.6 ms` |
| `Stop` | 40 | `15,335.8 ms` | `15,443.1 ms` | `15,460.8 ms` | `3,847.8 / 8,749.4 ms` | `6,135.6 / 12,982.7 ms` |
| `SessionEnd` | 8 | `343.9 ms` | `404.5 ms` | `404.5 ms` | `462.7 / 531.2 ms` | `460.0 / 512.0 ms` |

### Codex

| Hook | `n` | `main` p50 | `main` p95 | `main` max | Fixed (4w, load 31) p50 / p95 / max |
|---|---:|---:|---:|---:|---|
| `SessionStart` | 8 | `582.5 ms` | `641.8 ms` | `641.8 ms` | `636.1 / 703.6 / 703.6 ms` |
| `UserPromptSubmit` | 40 | `326.3 ms` | `421.5 ms` | `440.2 ms` | `297.6 / 509.1 / 612.2 ms` |
| `PreToolUse` | 177 | `416.9 ms` | `530.6 ms` | `5,055.4 ms` | `342.3 / 767.4 / 5,083.8 ms` |
| `PostToolUse` | 177 | `486.3 ms` | `618.4 ms` | `638.2 ms` | `364.8 / 741.3 / 857.2 ms` |
| `Stop` | 40 | `15,384.5 ms` | `15,479.2 ms` | `15,673.4 ms` | `6,718.6 / 13,074.0 / 14,395.0 ms` |

## 3. Root Causes (`file:line`) and Cost Analysis

1. **Expired, failed, and killed file-local checks close without retry**
   - Where: `src/engine/rr/rr-local-pool.ts:227-267`, `src/engine/rr/rr-local-pool.ts:295-342`, `src/engine/rr/rr-local-checks.ts:246-261`.
   - Why it costs what it does: Under 8 busy sessions on 2 workers, queued local checks exceed the 60 s wait timer (`24` expiries on Claude Code, `30` on Codex). On `main`, `RrLocalPool.run` removes the entry and settles `{ status: "waited" }`, and `RerailLocalChecks.#settle` finishes the audit as `"completed"` with coverage-gap failures and no retry. Similarly, transient worker crashes (`failed`) or memory/deadline evictions (`killed` with `reason !== "aborted"`) close without retrying, leaving breaks unsteered whenever no later edit follows (`5/21` Claude, `6/21` Codex on `main`).
   - Fix: Commit `7e410eebe` keeps expired local edits in their queue slot for retry, replaces same-file queued revisions in place, and adds one bounded retry on a fresh worker for transient `failed` or non-aborted `killed` local checks.

2. **Published preimage deleted before steer delivery; dropped or discarded steers lose older broken lines on append**
   - Where: `src/engine/rr/rr-local-checks.ts:266-268`, `src/engine/rr/rr-edit-checks.ts:186`, `src/engine/rr/rr-edit-runs.ts:241`, `src/engine/rr/rr-edit-runs.ts:279-284`, `src/engine/code-rule/edit-findings/steer-publication.ts:59-74`.
   - Why it costs what it does: All three `.rerail` lanes deleted `#bases` (or `#gathered`) before `deliverSteer` returned and discarded `requestSteer`'s `"discarded"` result. When Check 1 finishes and queues a steer in `pendingSteers`, and Edit 2 (a clean append) fires `onRevision(2)` before any hook drains `pendingSteers`, Check 2 starts with `base = edit2` (`previousText` already contains the broken line), so `editViolations` reports zero findings and permanently loses the broken line.
   - Fix: Commit `7e410eebe` returns `"queued" | "discarded" | "none"` from `deliverSteer`, keeps `#bases` until after `#steer`, and retains `#published` `{ base, revision }` until a non-dropped edit supersedes it cleanly.

3. **Single-consumer `undeliveredSources.delete` collides across lanes; `onRevision` drops untouched files from multi-file steers**
   - Where: `src/runtime/runtime.ts:3105-3108` (`undelivered`), `src/runtime/runtime.ts:3328-3343` (`onRevision`), `src/runtime/runtime.ts:2607-2611` (`#stillOwed`).
   - Why it costs what it does: `undelivered(sessionId, path)` deleted `path` from a single `Set<string>` on the first call, so when multiple lanes evaluate the same file (`CodeRuleEnforcer` plus `RerailLocalChecks`/`RerailEditChecks`/`RerailEditRuns`), the second lane saw `false` and lost the dropped steer's preimage. Separately, `CodeRuleBridge.onRevision` ran before `auditGeneratedEdits` and dropped multi-file pending steers whole whenever one file in `scope` was revised, permanently losing untouched files' findings because `onRevision` returned no surviving paths. In `#stillOwed`, files edited externally while a session was closed failed `changedFiles` without setting `undeliveredSources` when `codeRuleSourceVersions` had not advanced.
   - Fix: Commit `8cc403ce2` adds non-consuming `undeliveredRevisions` and `RuleSteerDelivery.wasUndelivered(sessionId, path, revision)`, keeps in-memory `generatedEdit` findings on `PendingSteer` so `onRevision` and `revised` trim multi-file steers in place to untouched files (preserving strategy and late lead, with zero stored-data changes), and passes `changedFiles` to `#recordUndelivered`.

4. **Two fixed file-local workers and unbatched same-checkout runs saturate under 8 busy sessions**
   - Where: `src/engine/rr/rr-budgets.ts:155-157`, `src/engine/rr/rr-local-pool.ts:271-344`.
   - Why it costs what it does: On 8 CPUs, `localWorkerCount()` is `2` (`Math.floor(8 / 4)`). Running all 249 default-on file-local Python rules takes ~2.0 to 2.4 s warm per `worker.session.run()` call, capping 2 workers at ~0.9 checks/s. Eight sessions doing 4 writes/turn submit 32 checks per burst, saturating the queue past 60 s (`24` and `30` expiries) and pinning `Stop` at `RUN_END_WAIT_MS` (`15,000 ms`).
   - Fix: Commit `7ba399080` adds `localBurstWorkerCount()` (half the machine's cores, `4` on 8 CPUs, retiring idle burst workers after 30 s back to `localWorkerCount()` while keeping `localWorkerCount()` and explicit `RERAIL_RR_LOCAL_WORKERS` overrides intact) and batches queued checks sharing `(root, policyKey)` into one `worker.session.run()` call with per-caller finding partitioning.

5. **Rule-level receipt masking (documented open decision; schema untouched per Rule 3)**
   - Where: `src/runtime/session-store.ts:348-366` (`deliveredAudits`), `src/runtime/session-store.ts:377-378`.
   - Why it costs what it does: `steering-delivered` events store only `{ ruleIds: [...] }` and `deliveredAudits` marks every audit for `(session_id, rule_id)` with `finished_at <= max(observed_at)` as delivered. If an earlier audit's steer was dropped and a later audit of the same rule delivered, SQLite counts the earlier dropped audit as delivered. Our fixes prevent the drop from losing findings in runtime delivery, and the harness measures delivery directly from hook `additionalContext`; tightening the receipt table to carry audit IDs is listed in `decisions_open` because changing stored event payloads violates Rule 3.

## 4. Commits: Red, Green, and Mutants

1. **`5e2156a7f` Add hook-latency and seeded-break delivery benchmark harness**
   - Files: `benchmark/hook-latency/run.ts`, `benchmark/hook-latency/README.md`.
   - Red at `main`: `--host both --sessions 8 --turns 5 --edits-per-turn 4 --assert-targets` exited `1`: Claude `T1=5/21, T2=16/21, T3=60,002 ms (24 expiries)`; Codex `T1=6/21, T2=15/21, T3=60,003 ms (30 expiries)`.

2. **`7e410eebe` Retry expired and failed file-local checks and retain dropped steers' bases**
   - Files: `src/engine/code-rule/code-rule.ts`, `src/engine/code-rule/code-rule-enforcer.ts`, `src/engine/code-rule/edit-findings/steer-publication.ts`, `src/engine/rr/rr-local-pool.ts`, `src/engine/rr/rr-local-checks.ts`, `src/engine/rr/rr-edit-checks.ts`, `src/engine/rr/rr-edit-runs.ts`, `.changelog/fixed-finding-delivery.md`, and tests.
   - Red: 5 new tests in `rr-local-checks.test.ts` (3), `rr-edit-checks.test.ts` (1), and `rr-edit-runs.test.ts` (1) failed before the fix (`5 failed | 40 passed`).
   - Green: 7 test files, `198/198` passed.
   - Mutants (6/6 killed):
     - `M2a`: `rr-local-pool.ts` timer calls `finish(waited)` instead of `entry.retry = edit.expired(waited)` -> `rr-local-checks.test.ts` failed (`retries an expired file-local queue wait in place...`).
     - `M2b`: `rr-local-pool.ts` `#enqueue` skips same-file replacement -> `rr-local-pool.test.ts` failed (`replaces queued edits of the same file in place...`).
     - `M2c`: `rr-local-checks.ts` `MAX_TRANSIENT_RETRIES = 0` -> `rr-local-checks.test.ts` failed (`retries failed and non-aborted killed...`).
     - `M2d`: `rr-local-checks.ts` `#gathered` ignores `#published` / `#wasDropped` -> `rr-local-checks.test.ts` failed (`recovers an older broken line on append...`).
     - `M2e`: `rr-edit-checks.ts` `#gathered` ignores `#published` / `#wasDropped` -> `rr-edit-checks.test.ts` failed.
     - `M2f`: `rr-edit-runs.ts` `gather` ignores `#published` / `#wasDropped` -> `rr-edit-runs.test.ts` failed.

3. **`8cc403ce2` Keep untouched files and per-revision drop state in runtime steer delivery**
   - Files: `src/runtime/runtime.ts`, `test/runtime/runtime/finding-delivery.test.ts`.
   - Red: all 3 new cases in `finding-delivery.test.ts` failed before the fix (`expected '' to contain 'b.py'`, `wasUndelivered` undefined, and multi-lane append recovery `expected [] to have length 1`).
   - Green: `finding-delivery.test.ts` (`3/3`), `runtime-owed.test.ts` (`28/28`), `stop-hook-gave-up.test.ts` (`8/8`), `hook-steer-receipt.test.ts` (`7/7`), `runtime.test.ts` (`53/53` non-LFS).
   - Mutants (3/3 killed):
     - `M3a`: `#trimPendingSteer` returns `undefined` -> `keeps untouched files' findings...` failed.
     - `M3b`: `#recordUndelivered` skips `undeliveredRevisions.set` -> both `wasUndelivered` and append-recovery tests failed.
     - `M3c`: `wasUndelivered` checks `dropped > revision` instead of `dropped >= revision` -> both `wasUndelivered` and append-recovery tests failed.

4. **`7ba399080` Batch same-checkout file-local checks and scale burst workers to half the cores**
   - Files: `src/engine/rr/rr-budgets.ts`, `src/engine/rr/rr-local-pool.ts`, `test/engine/rr/rr-budgets.test.ts`, `test/engine/rr/rr-local-pool.test.ts`.
   - Red: new batching test in `rr-local-pool.test.ts` failed before the fix (`calls` had 4 separate runs instead of 3 batched runs) and 8-session `main` queue wait was `60,002 ms` (`24` expiries).
   - Green: `rr-budgets.test.ts` (`6/6`), `rr-local-pool.test.ts` (`9/9`), `rr-local-checks.test.ts` (`8/8`), `rr-checkout-runs.test.ts` (`9/9`); 8-session expiries dropped to `0` on both hosts.
   - Mutants (4/4 killed):
     - `M4a`: disable same-`(root, policyKey)` batching in `#drain` -> `rr-local-pool.test.ts` batching and replacement tests failed.
     - `M4b`: return unpartitioned `outcome.findings` to all batch callers -> `rr-local-pool.test.ts` batching test failed.
     - `M4c`: cap `maxWorkers = base` in `#acquireWorker` -> burst scaling test failed.
     - `M4d`: disable `#scheduleIdleRetire` -> idle burst retirement assertion failed.

## 5. Second-Writer Verification

Verified in both unit tests (`test/runtime/runtime/finding-delivery.test.ts`, `test/engine/rr/rr-local-checks.test.ts`) and against the built `dist/` `RrLocalPool` + real native `0.2.7` engine (`packs/python/rules/bandit-b101-assert-used.rerail`):
1. Warm pooled worker checked a clean `app/mod.py` -> `[]`.
2. A separate Node child process overwrote `app/mod.py` outside hooks to add `assert x > 0` on line 2.
3. Re-checking on the warm pooled worker returned `['bandit-b101-assert-used:app/mod.py:2:B101']`, identical to a brand-new `RrSession` full analysis (`['bandit-b101-assert-used:app/mod.py:2:B101']`).

## 6. Floor Analysis for Missed Target (T3 Queue Wait p95 <= 500 ms)

T3 reached `0` expiries on both hosts (`24 -> 0` Claude Code, `30 -> 0` Codex), and cut queue wait p95 by 6x to 10x (`60,002 -> 6,157 ms` Claude low load, `60,003 -> 9,719 ms` Codex load 31, and `3,925 ms` under `--shared-checkout`), but did not cross `<= 500 ms` across 8 separate worktrees.

### Why the floor stops at ~2 to 6 s on this machine

1. **Per-run native engine floor (`native/src/code_rule_dsl/tools.rs:444-454`)**: Direct probes of the prebuilt `0.2.7` native addon on 1 thread (`RERAIL_THREADS=1`) showed:
   - `bandit-b101-assert-used` alone (1 file, warm): **`9 ms`**.
   - All 249 default-on file-local Python rules (`packs/python`):
     - `cold empty` (`inputFiles: []`): **`3,863 ms`**
     - `warm empty` (`inputFiles: []`): **`676 ms`** (already above `500 ms` with zero files read)
     - `1 file` warm: **`1,877 to 2,480 ms`**
     - `8 files` same root warm: **`2,796 ms`** (~100 ms per extra file)
   - `packed()` splits the 249 Python rules into 26 `(language, guest_asks)` groups and executes them sequentially per `RrSession.run()` call.
2. **8 distinct worktrees cannot batch into one `RrSession.run()` call**: `RrSession.run(root, ...)` takes a single `root: String`. Across 8 worktrees on 4 workers (the empirical CPU optimum on 8 cores), 4 worktrees run immediately and the other 4 wait at least 1 worker run (~2.2 s warm, ~4.5 to 6.0 s during Turn 0 cold compilation across 4 workers).
3. **Why adding more workers cannot cross the floor**: Running 6 or 8 workers on 8 CPUs oversubscribed CPU against the daemon, 8 hook processes, and cross-file warm-up, raising both queue wait p95 (`6,305 ms` at 6 workers, `8,098 ms` at 8 workers) and `Stop` p95 (`11,283 ms` and `15,736 ms`).

### What would cross the 500 ms floor

Rebuilding `native/` (blocked in this offline container by missing Git LFS objects `native/grammars/tree-sitter-sql/src/parser.generated.c.gz` and `native/src/code_rule_dsl/value/names/names.bin`) with:
1. Merging or caching the 26 sequential `(language, guest_asks)` pack groups in `native/src/code_rule_dsl/tools.rs` and `native/src/code_rule_dsl/rr_host/session.rs` so warm 1-file execution over `packs/python` drops from ~2,200 ms to ~100 to 150 ms (matching single-rule execution cost amortized across one shared parse/fact pass).
2. Sharing compiled pack images across file-local workers so Turn 0 burst workers do not pay `4 x 3.8 s` cold compilation simultaneously.
3. Optional multi-root file batching in `RrSession.run` when multiple worktrees share the same policy set.

At `150 ms` per warm 1-file check, 4 workers deliver ~26.7 checks/s, dropping 8-session queue wait p95 well below `500 ms`.

## 7. Caveats for CI and Lead Verification

- **Bundle contents**: `/work/ctx/PREP/neon-perf-1214.bundle` contained only `refs/lead1214/main` (`e367b96443`) and `refs/lead1214/retry-expired-local-checks` (`3ffd687d80`). The earlier `neon-engine/neon-hooks-engine` (`dd494c9dc9`) and `neon-engine/fix/*` refs named in the brief were absent from the bundle, so `benchmark/hook-latency/` was built directly on this branch to match the brief's specification and Windows 11 portability rules.
- **Prebuilt native addon ABI**: `native/rerail_engine.linux-x64-gnu.node` in the container is release `0.2.7` (`b35435e71`), predating `e367b9644` (`RrSession.prototype.retireOutput`). Product code (`src/engine/rr/rr-child.ts`) was left untouched. The harness wraps only the missing `retireOutput` method via `RERAIL_ENGINE_PATH` when absent (a no-op on CI/Windows builds from `main`). The 8 native-backed tests in `test/engine/rr/rr-session.test.ts` fail on unmodified `main` for this reason and must be verified on CI with a native build from `main`.
- **Git LFS pointers**: `model/model.safetensors`, `native/grammars/tree-sitter-sql/src/parser.generated.c.gz`, and `native/src/code_rule_dsl/value/names/names.bin` are Git LFS pointers in this offline seat. The harness uses `/opt/rerail/current/model` when `model/model.safetensors` is a pointer; `test/hosts/claude/claude-hook.test.ts` passed `47 passed | 3 skipped` (50/50) with `RERAIL_MODEL_PATH=/opt/rerail/current/model`, while 5 tests in `test/runtime/runtime.test.ts` hardcode the repo's `model/` folder and must run in CI with LFS pulled.
- **No `RERAIL_TIMELINE` lines emitted by release 0.2.7 addon**: The harness passes `RERAIL_TIMELINE=1` and parses `RERAIL_TIMELINE main ...` lines when present, but the prebuilt 0.2.7 addon emitted none during daemon runs; native phase timings were measured directly via `RrSession.run` probes.
