# Finding Delivery Evidence Report (`p3b-finding-delivery`)

Branch: `neon-perf/p3b-finding-delivery`
Base commit: `e367b96443cabe9fb2ef632e36ddc7989a4e42c7`
Machine: Linux x64 container, 8 CPUs (`os.availableParallelism() === 8` on 32-core host), offline (`CARGO_NET_OFFLINE=true`), prebuilt `native/rerail_engine.linux-x64-gnu.node` (release `0.2.7`).
Rule under test: `bandit-b101-assert-used` (`packs/python`, active in `steer` mode alongside the other 248 default-on file-local Python rules).

## 1. Targets Table (`main` vs. with fixes)

Workload: 8 busy sessions in separate Git worktrees, 5 active turns per session, 4 file writes per turn (`21` seeded `bandit-b101-assert-used` breaks: 14 `no-later-write`, 7 `append-after-break`, plus 1 real broken-then-fixed control on session 0 and follow-up read events), default 60 s local queue deadline (`RERAIL_RR_DEADLINE_MS` unset).

| # | Metric | System | At `main` (`e367b9644`) | With fixes (`c98ad9fcb`, host load 7 to 11) | Target | Met |
|---|---|---|---|---|---|---|
| T1 | Seeded breaks never steered (Claude Code, 8 sessions) | Linux | `5/21` (`3` no-later-write, `2` append-after-break) | `0/21` (`0` no-later-write, `0` append-after-break) | `0` | Yes |
| T1 | Seeded breaks never steered (Codex, 8 sessions) | Linux | `6/21` (`4` no-later-write, `2` append-after-break) | `0/21` (`0` no-later-write, `0` append-after-break) | `0` | Yes |
| T1 | Seeded breaks never steered | Windows 11 | `null` (baseline load: 6 and 4 of 21; lead runs on Windows) | `null` | `0` | `null` |
| T2 | Seeded breaks steered at first eligible event (Claude Code, 8 sessions) | Linux | `16/21` (`0` duplicates, `0` false steers) | `21/21` (`0` duplicates, `0` fixed-control false steers) | `21/21` (all) | Yes |
| T2 | Seeded breaks steered at first eligible event (Codex, 8 sessions) | Linux | `15/21` (`0` duplicates, `0` false steers) | `21/21` (`0` duplicates, `0` fixed-control false steers) | `21/21` (all) | Yes |
| T2 | Seeded breaks steered at first eligible event | Windows 11 | `null` | `null` | `all` | `null` |
| T3 | File-local queue wait p95 and expiries (Claude Code, 8 sessions) | Linux | `60,002 ms`, `24` expiries (p50 `43,935 ms`, max `60,008 ms`) | `6,985 ms`, `0` expiries (p50 `1,157 ms`, max `8,960 ms`; earlier low-load run `6,157 ms`) | `<= 500 ms`, `0` expiries | No (expiries met: `0`; wait floored by prebuilt 26-group native addon) |
| T3 | File-local queue wait p95 and expiries (Codex, 8 sessions) | Linux | `60,003 ms`, `30` expiries (p50 `47,137 ms`, max `60,004 ms`) | `7,775 ms`, `0` expiries (p50 `884 ms`, max `9,560 ms`) | `<= 500 ms`, `0` expiries | No (expiries met: `0`; wait floored by prebuilt 26-group native addon) |
| T3 | File-local queue wait p95 and expiries | Windows 11 | `null` | `null` | `<= 500 ms`, `0` expiries | `null` |
| T4 | Turn end (`Stop`) p95 (Claude Code, 8 sessions) | Linux | `15,443.1 ms` (p50 `15,335.8 ms`) | `15,226.5 ms` (p50 `4,128.1 ms`; earlier low-load run `8,749.4 ms` p95 / `3,847.8 ms` p50) | `<= main` | Yes |
| T4 | Turn end (`Stop`) p95 (Codex, 8 sessions) | Linux | `15,479.2 ms` (p50 `15,384.5 ms`) | `13,149.0 ms` (p50 `2,935.8 ms`) | `<= main` | Yes |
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

| Hook | `n` (`main` / tip) | `main` p50 | `main` p95 | `main` max | Fixed (`c98ad9fcb`, load 7 to 11) p50 / p95 / max | Earlier low-load (`7ba399080`) p50 / p95 |
|---|---:|---:|---:|---:|---|---|
| `SessionStart` | 8 / 8 | `507.6 ms` | `567.8 ms` | `567.8 ms` | `449.6 / 494.0 / 494.0 ms` | `499.5 / 546.2 ms` |
| `UserPromptSubmit` | 40 / 40 | `307.6 ms` | `381.9 ms` | `386.0 ms` | `216.4 / 5,169.8 / 5,231.9 ms` | `188.2 / 294.8 ms` |
| `PreToolUse` | 177 / 178 | `399.9 ms` | `607.6 ms` | `4,721.5 ms` | `241.0 / 530.7 / 5,019.5 ms` | `238.1 / 505.7 ms` |
| `PostToolUse` | 177 / 178 | `477.9 ms` | `592.7 ms` | `679.8 ms` | `261.1 / 537.9 / 576.7 ms` | `272.0 / 535.8 ms` |
| `Stop` | 40 / 40 | `15,335.8 ms` | `15,443.1 ms` | `15,460.8 ms` | `4,128.1 / 15,226.5 / 15,285.3 ms` | `3,847.8 / 8,749.4 ms` |
| `SessionEnd` | 8 / 8 | `343.9 ms` | `404.5 ms` | `404.5 ms` | `350.3 / 405.3 / 405.3 ms` | `462.7 / 531.2 ms` |

### Codex

| Hook | `n` (`main` / tip) | `main` p50 | `main` p95 | `main` max | Fixed (`c98ad9fcb`, load 7 to 11) p50 / p95 / max |
|---|---:|---:|---:|---:|---|
| `SessionStart` | 8 / 8 | `582.5 ms` | `641.8 ms` | `641.8 ms` | `455.2 / 502.0 / 502.0 ms` |
| `UserPromptSubmit` | 40 / 40 | `326.3 ms` | `421.5 ms` | `440.2 ms` | `211.5 / 5,191.0 / 5,328.2 ms` |
| `PreToolUse` | 177 / 178 | `416.9 ms` | `530.6 ms` | `5,055.4 ms` | `245.1 / 577.0 / 4,906.2 ms` |
| `PostToolUse` | 177 / 178 | `486.3 ms` | `618.4 ms` | `638.2 ms` | `269.1 / 654.2 / 731.1 ms` |
| `Stop` | 40 / 40 | `15,384.5 ms` | `15,479.2 ms` | `15,673.4 ms` | `2,935.8 / 13,149.0 / 15,308.4 ms` |

## 3. Root Causes (`file:line`) and Cost Analysis

1. **Expired, failed, and killed file-local checks close without retry**
   - Where: `src/engine/rr/rr-local-pool.ts:288-327`, `src/engine/rr/rr-local-pool.ts:454-484`, `src/engine/rr/rr-local-checks.ts:203-221`, `src/engine/rr/rr-local-checks.ts:293-314`.
   - Why it costs what it does: Under 8 busy sessions on 2 workers, queued local checks exceed the 60 s wait timer (`24` expiries on Claude Code, `30` on Codex). On `main`, `RrLocalPool.run` removes the entry and settles `{ status: "waited" }`, and `RerailLocalChecks.#settle` finishes the audit as `"completed"` with coverage-gap failures and no retry. Transient worker failures (`failed`) or memory/deadline evictions (`killed` with `reason !== "aborted"`) also closed without retrying, leaving breaks unsteered whenever no later edit followed (`5/21` Claude, `6/21` Codex on `main`).
   - Fix: Commit `7e410eebe` keeps expired local edits in their queue slot for retry, replaces same-file queued revisions in place, and adds one bounded retry on a fresh worker for transient `failed` or non-aborted `killed` local checks.

2. **Published preimage deleted before steer delivery; dropped or discarded steers lose older broken lines on append**
   - Where: `src/engine/rr/rr-local-checks.ts:330-353`, `src/engine/rr/rr-edit-checks.ts:215-232`, `src/engine/rr/rr-edit-runs.ts:302-395`, `src/engine/code-rule/edit-findings/steer-publication.ts:59-77`, `src/engine/code-rule/code-rule-enforcer.ts:2736-2809`.
   - Why it costs what it does: All three `.rerail` lanes deleted `#bases` (or `#gathered`) before `deliverSteer` returned and discarded `requestSteer`'s `"discarded"` result. When Check 1 queued a steer and Edit 2 (a clean append) fired `onRevision(2)` before any hook drained `pendingSteers`, Check 2 started with `base = edit2` (`previousText` already contained the broken line), reporting zero findings and losing the broken line. In `NativeCodeRuleEnforcer`, `#recordPublished` also marked `#unreported` published before `#publishRevision`/`#publish` ran, so a pre-publish supersession or `"discarded"` return left the base falsely marked published.
   - Fix: Commits `7e410eebe` and `6c991bfc9` return `"queued" | "discarded" | "none"` from `deliverSteer`, retain `#bases`/`#published` until delivery or clean supersession across all `.rerail` lanes, and flip discarded or pre-publish superseded native bases back to `published: false` in `NativeCodeRuleEnforcer.#markUnreported`.

3. **Single-consumer `undeliveredSources`, shared cross-lane drop tracking, and multi-file steer drop races**
   - Where: `src/runtime/runtime.ts:3112-3126` (`wasUndelivered`), `src/runtime/runtime.ts:4249-4274` (`#placeSteer`), `src/runtime/runtime.ts:4317-4340` (`#rewindSteer`), `src/runtime/runtime.ts:4396-4470` (`#recordUndelivered`, `#pruneStaleSteers`, `#trimPendingSteer`), `src/runtime/runtime.ts:4500-4536` (`#performSteer`), `src/runtime/runtime.ts:2709-2717` (`#takeMissedDigest`), `src/runtime/runtime.ts:2613-2625` (`#stillOwed`).
   - Why it costs what it does:
     - On `main`, `undelivered(sessionId, path)` deleted `path` on the first call, so a second lane checking the same file missed the dropped steer.
     - With a single shared `undeliveredRevisions` map across lanes, a drop in Lane B (e.g. `RerailEditChecks`) caused Lane A (e.g. `RerailLocalChecks`, which already delivered that revision) to re-steer the same finding on the next append (duplicate steer).
     - Revising one file of a multi-file pending steer dropped untouched files whole in `onRevision`, `#placeSteer` (when a multi-file steer arrived after one file was already revised), `#rewindSteer` (when a file was revised during rewind), and `#performSteer` (when `returnUndelivered` returned a steer after a revision).
   - Fix: Commits `8cc403ce2` and `6c991bfc9` keep in-memory `generatedEdit` findings and a `lane` tag (`"native"`, `"rr-local"`, `"rr-edit-checks"`, `"rr-edit-runs"`) on `PendingSteer` and `MissedFinding`, isolate dropped revisions per lane in `undeliveredByLane` (with `undeliveredRevisions` for untagged restored `owed` steers), trim partially stale multi-file steers in place across `#pruneStaleSteers`, `#placeSteer`, `#rewindSteer`, and `#performSteer`, and mark dropped findings in `#takeMissedDigest` and `#stillOwed`.

4. **Multi-revision `.rerail` steers mask stale revisions, superseded `RerailEditRuns` flights drop whole-file bases, and Windows batch path partitioning drops findings**
   - Where: `src/engine/rr/rr-local-checks.ts:356-393`, `src/engine/rr/rr-edit-runs.ts:305-401`, `src/engine/rr/rr-local-pool.ts:397-402`, `src/engine/rr/rr-local-pool.ts:442-449`.
   - Why it costs what it does:
     - `RerailLocalChecks.turnEnded()` and `RerailEditRuns` can check files from different revisions (e.g. `a.py@rev1` and `b.py@rev3`) in one run. Tagging the combined steer with `Math.max(1, 3) = 3` let a stale `a.py@rev1` pass `codeRuleSourceVersions["a.py"] <= 3` even after `a.py` was fixed at rev 2.
     - `RerailEditRuns.#settle` did not filter by `#newest`; when a whole-file edit (`previousReadError`, where `asWritten` returns `true`) was superseded mid-flight by a normal append, the superseded flight completed stale instead of ending `"superseded"` and handing its base to the newer edit.
     - `RrLocalPool.#executeBatch` matched `finding.path` against `entry.request.inputFiles` without normalizing `\` to `/`, which drops findings on Windows when path separators differ, and skipped `#scheduleIdleRetire` on early empty-batch exits.
   - Fix: Commit `0fa9bdb87` groups steering files per revision in `RerailLocalChecks` and `RerailEditRuns` (scoping each steer only to files that actually steered at that revision), filters superseded files and hands their bases forward in `RerailEditRuns.#settle` (tracking `fallBack` revisions in `#newest`), and normalizes slash styles plus schedules idle retirement in `RrLocalPool.#executeBatch`.

5. **Two fixed file-local workers and unbatched same-checkout runs saturate under 8 busy sessions**
   - Where: `src/engine/rr/rr-budgets.ts:156-167`, `src/engine/rr/rr-local-pool.ts:329-507`.
   - Why it costs what it does: On 8 CPUs, `localWorkerCount()` is `2` (`Math.floor(8 / 4)`). Running all 249 default-on file-local Python rules takes ~2.0 to 2.4 s warm per `worker.session.run()` call, capping 2 workers at ~0.9 checks/s. Eight sessions doing 4 writes/turn submit 32 checks per burst, saturating the queue past 60 s (`24` and `30` expiries) and pinning `Stop` at `RUN_END_WAIT_MS` (`15,000 ms`).
   - Fix: Commit `7ba399080` adds `localBurstWorkerCount()` (half the machine's cores, `4` on 8 CPUs, retiring idle burst workers after 30 s back to `localWorkerCount()` while keeping `localWorkerCount()` and `RERAIL_RR_LOCAL_WORKERS` overrides intact) and batches queued checks sharing `(root, policyKey)` into one `worker.session.run()` call with per-caller finding partitioning.

6. **Rule-level receipt masking (documented open decision; schema untouched per Rule 3)**
   - Where: `src/runtime/session-store.ts:348-366` (`deliveredAudits`), `src/runtime/session-store.ts:377-378`.
   - Why it costs what it does: `steering-delivered` events store only `{ ruleIds: [...] }` and `deliveredAudits` marks every audit for `(session_id, rule_id)` with `finished_at <= max(observed_at)` as delivered. If an earlier audit's steer was dropped and a later audit of the same rule delivered, SQLite counts the earlier dropped audit as delivered. Our fixes prevent drops from losing findings in runtime delivery, and the harness measures delivery directly from hook `additionalContext`; tightening receipts to carry audit IDs is listed in `decisions_open` because changing stored event payloads violates Rule 3.

## 4. Commits: Red, Green, and Mutants

1. **`5e2156a7f` Add hook-latency and seeded-break delivery benchmark harness**
   - Files: `benchmark/hook-latency/run.ts`, `benchmark/hook-latency/README.md`.
   - Red at `main`: `--host both --sessions 8 --turns 5 --edits-per-turn 4 --assert-targets` exited `1`: Claude `T1=5/21, T2=16/21, T3=60,002 ms (24 expiries)`; Codex `T1=6/21, T2=15/21, T3=60,003 ms (30 expiries)`.

2. **`7e410eebe` Retry expired and failed file-local checks and retain dropped steers' bases**
   - Files: `src/engine/code-rule/code-rule.ts`, `src/engine/code-rule/code-rule-enforcer.ts`, `src/engine/code-rule/edit-findings/steer-publication.ts`, `src/engine/rr/rr-local-pool.ts`, `src/engine/rr/rr-local-checks.ts`, `src/engine/rr/rr-edit-checks.ts`, `src/engine/rr/rr-edit-runs.ts`, `.changelog/fixed-finding-delivery.md`, and tests.
   - Red: 5 new tests in `rr-local-checks.test.ts` (3), `rr-edit-checks.test.ts` (1), and `rr-edit-runs.test.ts` (1) failed before the fix (`5 failed | 40 passed`).
   - Green: 7 test files, `198/198` passed.
   - Mutants (6/6 killed): `M2a` (pool expiry resolves waited instead of retry), `M2b` (skip same-file replacement in `#enqueue`), `M2c` (`MAX_TRANSIENT_RETRIES = 0`), `M2d`/`M2e`/`M2f` (ignore `#published`/`#wasDropped` in local/edit-checks/edit-runs).

3. **`8cc403ce2` Keep untouched files and per-revision drop state in runtime steer delivery**
   - Files: `src/runtime/runtime.ts`, `test/runtime/runtime/finding-delivery.test.ts`.
   - Red: all 3 new cases in `finding-delivery.test.ts` failed before the fix (`expected '' to contain 'b.py'`, `wasUndelivered` undefined, multi-lane append recovery `expected [] to have length 1`).
   - Green: `finding-delivery.test.ts` (`3/3`), `runtime-owed.test.ts` (`28/28`), `stop-hook-gave-up.test.ts` (`8/8`), `hook-steer-receipt.test.ts` (`7/7`), `runtime.test.ts` (`53/53` non-LFS).
   - Mutants (3/3 killed): `M3a` (`#trimPendingSteer` returns `undefined`), `M3b` (`#recordUndelivered` skips `undeliveredRevisions.set`), `M3c` (`wasUndelivered` uses `>` instead of `>=`).

4. **`7ba399080` Batch same-checkout file-local checks and scale burst workers to half the cores**
   - Files: `src/engine/rr/rr-budgets.ts`, `src/engine/rr/rr-local-pool.ts`, `test/engine/rr/rr-budgets.test.ts`, `test/engine/rr/rr-local-pool.test.ts`.
   - Red: new batching test in `rr-local-pool.test.ts` failed before the fix (`4` separate runs instead of `3` batched runs) and 8-session `main` queue wait was `60,002 ms` (`24` expiries).
   - Green: `rr-budgets.test.ts` (`6/6`), `rr-local-pool.test.ts` (`9/9`), `rr-local-checks.test.ts` (`8/8`), `rr-checkout-runs.test.ts` (`9/9`); 8-session expiries dropped to `0` on both hosts.
   - Mutants (4/4 killed): `M4a` (disable same-`(root, policyKey)` batching), `M4b` (return unpartitioned findings to all callers), `M4c` (cap `maxWorkers = base`), `M4d` (disable `#scheduleIdleRetire`).

5. **`8442c5b07` Add finding-delivery evidence report and burst-worker queue estimation**
   - Files: `benchmark/hook-latency/p3b-finding-delivery.md`, `benchmark/hook-latency/run.ts`.

6. **`6c991bfc9` Isolate per-lane dropped steers and trim late or returned multi-file steers**
   - Files: `src/engine/code-rule/code-rule.ts`, `src/engine/code-rule/edit-findings/steer-publication.ts`, `src/engine/code-rule/code-rule-enforcer.ts`, `src/engine/rr/rr-local-checks.ts`, `src/engine/rr/rr-edit-checks.ts`, `src/engine/rr/rr-edit-runs.ts`, `src/runtime/runtime.ts`, `test/runtime/runtime/finding-delivery.test.ts`, `test/engine/code-rule/ai-output-redelivery.test.ts`.
   - Red: 4/4 new cases failed before the fix (`wasUndelivered` returned `true` for delivered `"rr-local"` lane; late `#placeSteer` returned `"discarded"` losing `b.py`; `returnUndelivered` redelivery returned `""` losing `b.py`; discarded `NativeCodeRuleEnforcer` publish returned `[]` on append).
   - Green: 9 test files, `212/212` passed (`tsc --noEmit` 0 errors).
   - Mutants (4/4 killed):
     - `M5a`: `runtime.ts` `#recordUndelivered` always writes to `state.undeliveredRevisions` instead of `laneMap ?? state.undeliveredRevisions` -> `isolates dropped steer state per check lane` failed (`expected true to be false`).
     - `M5b`: `runtime.ts` `#placeSteer` skips `#trimPendingSteer` -> `trims a late-arriving multi-file steer in place` failed (`expected 'discarded' to be 'queued'`).
     - `M5c`: `runtime.ts` `#performSteer` skips `#trimPendingSteer` -> `trims a multi-file steer returned by returnUndelivered` failed (`expected '' to contain 'b.py'`).
     - `M5d`: `code-rule-enforcer.ts` `#publish` skips `#markUnreported` on `"discarded"` -> `retains the unreported base when a steer is discarded at publish time` failed (`expected [] to equal [StringContaining 'discarded.py:1:5']`).

7. **`0fa9bdb87` Group multi-revision `.rerail` steers per revision and normalize batch paths**
   - Files: `src/engine/rr/rr-local-checks.ts`, `src/engine/rr/rr-edit-runs.ts`, `src/engine/rr/rr-local-pool.ts`, `test/engine/rr/rr-local-checks.test.ts`, `test/engine/rr/rr-edit-runs.test.ts`, `test/engine/rr/rr-local-pool.test.ts`.
   - Red: 3/3 new cases failed before the fix (`rr-local-checks.test.ts` tagged `a.py@rev1` as rev `3`; `rr-edit-runs.test.ts` merged `rev_a.py@rev1` and `rev_b.py@rev3` into 1 steer; `rr-local-pool.test.ts` returned `[]` for Windows backslash findings).
   - Green: 7 `.rerail` test suites, `87/87` passed (`tsc --noEmit` 0 errors).
   - Mutants (4/4 killed):
     - `M6a`: `rr-local-checks.ts` `#steer` collapses revisions to `Math.max` -> `steers deferred files from different revisions` failed.
     - `M6b`: `rr-edit-runs.ts` `#settle` skips `#newest` filtering (`const current = flight.files`) -> `preserves superseded whole-file bases` failed (`expected 'completed' to be 'superseded'`).
     - `M6c`: `rr-edit-runs.ts` `#steer` collapses revisions to `newest(steering)` -> `steers files gathered at different revisions` failed (`length 1` instead of `2`).
     - `M6d`: `rr-local-pool.ts` `#executeBatch` removes `.replaceAll("\\", "/")` -> `partitions batched findings across slash styles` failed (`expected [] to equal ['app\\a1.py']`).

8. **`c98ad9fcb` Exercise real broken-then-fixed control and exact T2 final-hook scoring in harness**
   - Files: `benchmark/hook-latency/run.ts`.
   - Verified at 8 sessions on both Claude Code and Codex (`T1=0/21`, `T2=21/21`, `0` duplicates, `0` fixed-control false steers, `0` expiries).

## 5. Second-Writer Verification

Verified in unit tests (`test/runtime/runtime/finding-delivery.test.ts`, `test/engine/rr/rr-local-checks.test.ts`) and live against the rebuilt `dist/` `RrLocalPool` + real native `0.2.7` engine (`packs/python/rules/bandit-b101-assert-used.rerail`):
1. Warm pooled worker checked a clean `app/mod.py` -> `[]` (`warmClean: 0`).
2. A separate Node child process overwrote `app/mod.py` outside hooks to add `assert x > 0` on line 2.
3. Re-checking on the warm pooled worker returned `["bandit-b101-assert-used:app/mod.py:2:B101"]`, identical to a brand-new `RrSession` full analysis (`["bandit-b101-assert-used:app/mod.py:2:B101"]`, `equal: true`).

## 6. Floor Analysis for Missed Target (T3 Queue Wait p95 <= 500 ms)

T3 reached `0` expiries on both hosts (`24 -> 0` Claude Code, `30 -> 0` Codex), and cut queue wait p95 by ~8x to 10x (`60,002 -> 6,157 to 6,985 ms` Claude Code, `60,003 -> 7,775 ms` Codex, and `3,925 ms` under `--shared-checkout`), but did not cross `<= 500 ms` across 8 separate worktrees.

### Why the floor stops at ~2 to 7 s on this machine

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
- **Git LFS pointers**: `model/model.safetensors`, `native/grammars/tree-sitter-sql/src/parser.generated.c.gz`, and `native/src/code_rule_dsl/value/names/names.bin` are Git LFS pointers in this offline seat. The harness uses `/opt/rerail/current/model` when `model/model.safetensors` is a pointer; `test/hosts/claude/claude-hook.test.ts` passed `47 passed | 3 skipped` (50/50) and `test/hosts/codex/codex-hook.test.ts` passed `51/51` with `RERAIL_MODEL_PATH=/opt/rerail/current/model`, while 5 tests in `test/runtime/runtime.test.ts`, 1 test in `test/runtime/runtime/held-session.test.ts`, and 5 tests in `test/runtime/session-store/session-store.test.ts` hardcode the repo's `model/` folder and must run in CI with LFS pulled.
- **No `RERAIL_TIMELINE` lines emitted by release 0.2.7 addon**: The harness passes `RERAIL_TIMELINE=1` and parses `RERAIL_TIMELINE main ...` lines when present, but the prebuilt 0.2.7 addon emitted none during daemon runs; native phase timings were measured directly via `RrSession.run` probes.
