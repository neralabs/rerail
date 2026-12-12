# Claude Code hook latency: round 2 measurements, fixes, and remaining floors

Interleaved Linux measurements of Claude Code hooks against a built Rerail daemon in a 2,000-file TypeScript/JavaScript git repository with 20 linked worktrees (67 active `.rerail` rules across the `complexity`, `javascript`, and `typescript` packs: 66 file-local and 1 cross-file rule `eslint-no-loss-of-precision`).

## Environment and git lineage

- System: Linux (`linux 7.0.0-44-generic`, AMD Ryzen 9 7950X 16-Core Processor, 8 CPUs in container, Node.js v24.22.2)
- Round start (`refs/neon/main`): `8c2e94f0da453efec4aba14a2386d54cb6f2e301`
- Baseline (`baseline_sha` on `neon-hooks-claude-code`): `c019e18210f2c352cf4cee6eb29e0fa23e9c706d`
  - Merged in order: P1 (`634e9f7490`), P2 (`29e425fd6e`), P3 (`e14982def0`), P7 (`387501a291`), `#994` (`4949d79ddb`)
  - Baseline merge conflicts resolved by keeping both sides' intents and tests: `src/harness/hook-host.ts` (P1 with P2), `package.json` (P1 with `#994`), and `test/runtime/daemon-control.test.ts` (`#994` with `main`)
- Harness: `benchmark/hook-latency/measure.ts`, `benchmark/hook-latency/hook-probe.mjs`, `benchmark/hook-latency/daemon-probe.mjs` (extended from `refs/neon/hook-latency-harness`, cherry-picking `02d44f022` and `aaa49d606` only; no product test hooks). Baseline and fixed runs were interleaved using the identical harness (`hook-probe.mjs` loads `node:http` via `createRequire` + `syncBuiltinESMExports()` so probe overhead stays near 0 ms).
- Host load during final interleaved runs: load average 18 to 24 on the shared lab host; every comparison paired baseline and fixed runs back to back on the same host.
- Every warm scenario completed 100% of audits with zero failures and zero hook failures (`40/40` in 1-session, `128/128` in 4-sessions, `256/256` in 8-sessions).

## Targets (Linux; Windows 11 pending lead's run)

Warm daemon, 2,000 files, 20 linked worktrees, 2.5 s turn cadence unless noted. T1/T2/T4 report the 10-kind appendix aggregate (matching D-3735); all-12-kind totals (including `SessionStart` and `SessionEnd`) appear beside them below.

| # | Metric | Baseline (`c019e1821`) | With fixes | Target (Linux) | Met | Floor stopping the target and what crosses it |
|---|---|---:|---:|---:|---|---|
| T1 | 1 session, 10-kind median (unprobed / probed) | 150.8 / 171.2 ms | 53.3 / 52.9 ms | <= 25 ms | No | Node process start alone is 21.5 ms p50; adding T5 (10.8 ms), connect + answer (7.2 ms), and non-edit daemon work (5.5 to 10.2 ms, of which ~5 to 6 ms is Item 5 `loadRuleCatalog`) sums to ~45 to 53 ms. Crossing 25 ms requires removing per-hook process spawn via the `#745` posted-hook route (measured at **13.0 ms** on `prototype/posted-hook-route`). |
| T2 | 1 session, 10-kind p95 (unprobed / probed) | 477.3 / 515.2 ms | 319.3 / 312.0 ms | <= 80 ms | No | Closed rule engine Items 1, 2, and 3: `PostToolUse:Edit` and `PostToolUse:Write` spend 242.7 to 287.9 ms p50/p95 in native rule evaluation (`tools.rs:398-445` policy reload and `rr_host/run.rs:66` corpus walk), and turn-1 `PreToolUse:Edit` waits 1,275.8 ms on `OPEN_WAIT_MS` (`rr-checkout-runs.ts:70,123-134`). Even on `#745` (zero spawn), T2 is 282.9 ms. Opening the rule engine for Items 1 to 3 crosses T2. |
| T3 | Edit and Write checks p95 (total / daemon) | 589.7 / 398.9 ms (unprobed 490.5 ms) | 341.1 / 287.9 ms (unprobed 327.3 ms) | <= 60 ms | No | Closed rule engine Item 1 (`tools.rs:398-445` re-reads and regroups policies every check: `main:combine` 5.039 s + `main:prepare` 2.427 s CPU across 10 turns) and Item 2 (`rr_host/run.rs:66` whole-corpus walk). Opening the rule engine to keep parsed/grouped policies and incremental corpus state in the persistent `RrSession` crosses T3. |
| T4 | 8 sessions at once, median / p95 | 174.4 / 1,141.3 ms | 69.0 / 1,340.2 ms | <= 40 / 150 ms | No | Median floor is Node process start (~22 ms) + T5 (~12.5 ms under 8x load) + Item 5 (`loadRuleCatalog` contention across 8 sessions); `#745` + P5 crosses 40 ms. p95 floor is closed Item 2 (`PROCESS_SLOTS` serializing cross-file runs one at a time, drained by `Stop`'s `settleUnwaitedChecks`: Stop p50/p95 = 1,315.4 / 3,265.9 ms) plus Item 3 (`PostToolUse:Bash` turn-1 wait p95 = 2,053.1 ms). |
| T5 | Hook first line to request sent (load + pre-send, p50 / p95) | 101.5 / 120.9 ms | 10.8 / 15.6 ms (9.7 ms on Edit; 8.9 to 9.1 ms at low load) | <= 10 ms | Borderline (10.8 ms at host load 20.5) | Broken down as 2.2 ms module load (36.6 KB warm bundle) + 2.0 ms CJS `node:http` load + 5.0 ms parallel `/api/presentation` & `/healthz` + 1.6 ms `daemon.json`/`realpathSync`/untaken check. At lower host load (load <= 4) T5 measured 8.9 to 9.1 ms; under load 20.5 it reads 10.8 ms (all-hook p50) and 9.7 ms (`PostToolUse:Edit`). Dropping `/api/presentation` from pre-send (or moving to `#745`) removes the 5.0 ms HTTP hop. |
| Process start | Reported beside T5 (1-session p50 / p95) | 28.9 / 35.5 ms | 21.5 / 29.3 ms | (floor) | n/a | Bare Node spawn + V8 boot on Linux (`~21 to 29 ms`). Sits near T1 on Linux and above T1 on Windows (`~60 ms`). |
| T6 | First hook with no daemon, fresh home (unprobed p50 / p95) | 1,069.1 / 1,111.1 ms | 943.9 / 1,015.3 ms | <= 250 ms | No | Fresh home compiles all 67 `.rerail` rules into an empty `pack_compile_checks` table on `SessionStart` (`564.4 ms` daemon work inside the closed engine) plus daemon launch and first `/healthz` (`333.3 ms`). |
| T6 | First hook with no daemon, reused home (unprobed p50 / p95) | 672.3 / 688.2 ms | 529.2 / 586.0 ms (351 to 361 ms on small repo) | <= 250 ms | No | Reused home skips rule recompile (`107.5 ms` daemon work: `NativeSemanticEmbedder` 8 MB model load + SQLite open + checkout git locate), but `SessionStart` still blocks on cold `hook-fallback.js` SQLite check (~45 ms) + 4.5 MB `daemon-entry.js` startup with compile cache + first Hono `/healthz` undici init (~250 to 350 ms under load 21). Crossing 250 ms requires either returning `SessionStart` before daemon boot (changing `first-hook-startup.test.ts`'s dashboard-link contract) or splitting daemon boot / lazy model load. |

## 1-session per-hook breakdown (10 turns, 2,000 files, 20 worktrees)

All figures are milliseconds (`p50 / p95`). Baseline and fixes ran back to back on the same host (load ~20).

| Hook kind | N | Baseline probed | Baseline unprobed | Fixes probed | Fixes unprobed | Proc start | Mod load | Pre-send (`pres` + `hz`) | T5 | Connect | Queue | Daemon work | Answer back |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| SessionStart | 1 | 310.8 / 310.8 | 246.8 / 246.8 | 173.1 / 173.1 | 144.6 / 144.6 | 26.4 | 2.9 | 40.3 (18.0+1.4) | 43.2 | 3.3 | 0.2 | 92.3 / 92.3 | 7.7 |
| UserPromptSubmit | 10 | 148.5 / 195.0 | 137.4 / 161.1 | 44.7 / 63.8 | 45.4 / 64.3 | 21.6 | 2.3 | 8.4 (4.7+3.5) | 10.9 | 2.6 | 0.1 | 5.5 / 10.6 | 4.1 |
| PreToolUse:Read | 10 | 165.9 / 188.9 | 139.7 / 176.9 | 52.8 / 70.3 | 45.8 / 59.4 | 21.7 | 2.4 | 10.1 (5.5+4.3) | 13.5 | 2.7 | 0.1 | 10.1 / 12.7 | 4.7 |
| PostToolUse:Read | 10 | 161.8 / 176.3 | 131.7 / 168.7 | 46.3 / 67.8 | 48.0 / 63.2 | 21.5 | 2.2 | 8.2 (5.0+3.8) | 10.5 | 2.7 | 0.1 | 6.6 / 11.6 | 4.6 |
| PreToolUse:Edit | 10 | 171.1 / 1,367.0 | 141.1 / 1,107.0 | 50.9 / 1,275.8 | 48.9 / 1,154.8 | 21.2 | 2.2 | 8.6 (5.2+4.1) | 10.8 | 2.7 | 0.1 | 9.3 / 1,223.4 | 4.5 |
| PostToolUse:Edit | 10 | 495.8 / 626.4 | 439.3 / 521.6 | 286.2 / 354.1 | 305.7 / 333.5 | 20.5 | 2.1 | 7.6 (4.6+3.5) | 9.7 | 2.7 | 0.0 | 246.9 / 308.3 | 4.9 |
| PreToolUse:Write | 10 | 162.0 / 203.7 | 131.3 / 171.6 | 48.6 / 60.4 | 50.2 / 66.2 | 21.8 | 2.2 | 8.3 (5.0+3.8) | 10.4 | 2.7 | 0.1 | 8.1 / 15.4 | 4.1 |
| PostToolUse:Write | 10 | 476.0 / 568.7 | 401.9 / 487.0 | 287.0 / 315.0 | 288.5 / 327.3 | 21.3 | 2.2 | 8.8 (5.2+4.0) | 11.0 | 2.6 | 0.1 | 242.7 / 273.2 | 5.0 |
| PreToolUse:Bash | 10 | 153.0 / 173.2 | 138.7 / 171.1 | 48.2 / 60.9 | 51.1 / 54.6 | 21.2 | 2.3 | 8.3 (5.2+4.0) | 10.6 | 2.7 | 0.0 | 8.6 / 16.6 | 4.5 |
| PostToolUse:Bash | 10 | 157.0 / 179.5 | 149.3 / 164.7 | 49.1 / 63.2 | 49.6 / 63.6 | 20.3 | 2.2 | 8.5 (5.1+4.0) | 10.6 | 2.6 | 0.1 | 10.2 / 18.3 | 4.4 |
| Stop | 10 | 188.7 / 276.6 | 171.6 / 242.2 | 72.6 / 458.4 | 73.1 / 387.1 | 20.9 | 2.2 | 9.2 (5.0+3.7) | 11.5 | 2.7 | 0.1 | 30.8 / 415.9 | 4.8 |
| SessionEnd | 1 | 211.1 / 211.1 | 199.5 / 199.5 | 88.1 / 88.1 | 123.2 / 123.2 | 22.5 | 2.1 | 20.9 (4.7+0.7) | 23.1 | 2.4 | 0.0 | 34.1 / 34.1 | 5.9 |
| **Appendix 10 kinds** | 100 | **171.2 / 515.2** | **150.8 / 477.3** | **52.9 / 312.0** | **53.3 / 319.3** | **21.5** | **2.2** | **8.4** | **10.8** | **2.7** | **0.1** | | **4.6** |
| **All 12 kinds** | 102 | **171.7 / 515.2** | **150.9 / 477.3** | **53.5 / 312.0** | **53.4 / 319.3** | **21.5** | **2.2** | **8.4** | **10.8** | **2.7** | **0.1** | | **4.6** |

- **Probe overhead (probed minus unprobed, 10 kinds)**: `-0.4 ms` p50, `-7.3 ms` p95 on fixes (within run-to-run jitter; down from `+21.5 ms` before fixing `hook-probe.mjs` to use `createRequire("node:http")`).

### First edit apart (1-session, turn 1 vs steady turns 2 to 10)

| Metric | Baseline (`c019e1821`) | With fixes |
|---|---:|---:|
| `PreToolUse:Edit` turn 1 (Item 3 `OPEN_WAIT_MS`) | 1,367.0 ms | 1,275.8 ms |
| `PreToolUse:Edit` steady (turns 2 to 10, p50 / p95) | 171.1 / 190.0 ms | 50.9 / 59.4 ms |
| `PostToolUse:Edit` turn 1 (total / daemon) | 626.4 / 436.6 ms | 354.1 / 308.3 ms |
| `PostToolUse:Edit` steady (total / daemon, p50 / p95) | 495.8 / 589.7 (daemon 345.5 / 398.9) ms | 286.2 / 341.1 (daemon 246.9 / 287.9) ms |
| `PostToolUse:Write` turn 1 (total / daemon) | 512.3 / 358.1 ms | 303.0 / 261.9 ms |
| `PostToolUse:Write` steady (total / daemon, p50 / p95) | 476.0 / 568.7 (daemon 332.2 / 396.9) ms | 287.0 / 315.0 (daemon 242.7 / 273.2) ms |
| All Edit + Write (turns 1 to 10, total / daemon, p50 / p95) | 492.2 / 589.7 (daemon 345.5 / 398.9) ms | 287.0 / 341.1 (daemon 246.9 / 287.9) ms |

## Multi-session scaling (4 sessions and 8 sessions, 8 turns each, 2.5 s cadence)

| Scenario | Metric | Baseline (`c019e1821`) | With fixes | Change |
|---|---|---:|---:|---:|
| 4-sessions (320 appendix hooks, 128/128 audits) | 10-kind p50 / p95 | 253.4 / 1,079.0 ms | 87.3 / 724.7 ms | -65.5% / -32.8% |
| 4-sessions | `PostToolUse:Edit` p50 / p95 (daemon) | 613.7 / 1,085.9 (412.0 / 694.8) ms | 379.7 / 546.2 (306.8 / 459.9) ms | -38.1% / -49.7% |
| 4-sessions | `PostToolUse:Write` p50 / p95 (daemon) | 635.3 / 842.2 (363.3 / 519.0) ms | 326.1 / 549.6 (274.1 / 469.6) ms | -48.7% / -34.7% |
| 4-sessions | `PostToolUse:Bash` p50 / p95 | 267.8 / 1,646.8 ms | 78.8 / 1,248.5 ms | -70.6% / -24.2% |
| 4-sessions | `Stop` p50 / p95 (daemon) | 522.0 / 1,796.3 (296.5 / 1,554.5) ms | 236.6 / 2,236.3 (183.5 / 2,140.8) ms | -54.7% / +24.5% (Item 4) |
| 4-sessions | Daemon CPU active | 17,405.6 ms | 10,920.1 ms | -37.3% |
| 8-sessions (640 appendix hooks, 256/256 audits) | 10-kind p50 / p95 (T4) | 174.4 / 1,141.3 ms | 69.0 / 1,340.2 ms | -60.4% / +17.4% |
| 8-sessions | `UserPromptSubmit` p50 / p95 | 148.4 / 227.2 ms | 54.4 / 103.9 ms | -63.3% / -54.3% |
| 8-sessions | `PostToolUse:Edit` p50 / p95 (daemon) | 416.2 / 854.8 (275.2 / 558.7) ms | 283.7 / 357.7 (234.4 / 292.0) ms | -31.8% / -58.2% |
| 8-sessions | `PostToolUse:Write` p50 / p95 (daemon) | 398.2 / 913.3 (255.7 / 586.0) ms | 263.4 / 324.3 (218.4 / 253.5) ms | -33.9% / -64.5% |
| 8-sessions | `Stop` p50 / p95 (daemon) | 965.1 / 3,812.1 (827.2 / 3,603.0) ms | 1,315.4 / 3,265.9 (1,273.8 / 3,197.0) ms | +36.3% / -14.3% (Item 4) |
| 8-sessions | Daemon CPU active | 20,746.8 ms | 14,788.3 ms | -28.7% |
| 1-session | Daemon CPU active | 3,890.8 ms | 2,357.4 ms | -39.4% |

## Item 4 isolation: why multi-session Stop p95 rises when hooks get faster

Three controlled 4-session runs (2,000 files, 20 worktrees, 8 turns each) isolated the exact cause of Stop p95 rising when non-edit hooks speed up:

| Controlled 4-session run | Audits | Stop wall p50 / p95 | `stop:checkpoint` walk p50 / p95 | `stop:settleGeneratedEdits` p50 / p95 | `stop:settleUnwaitedChecks` p50 / p95 (max) | `PostToolUse:Bash` `result:finish` p50 / p95 |
|---|---:|---:|---:|---:|---:|---:|
| Run 1: baseline phase split (all 67 rules on) | 128/128 | 269.8 / 1,379.7 ms | 72.7 / 164.6 ms | 0.0 / 0.1 ms | 0.0 / 1,049.2 ms (1,280.1 ms) | 7.5 / 913.5 ms |
| Run 2: disable ONLY the 1 cross-file rule (`eslint-no-loss-of-precision`) | 64/64 | 167.1 / 239.7 ms | unchanged | 0.0 / 0.1 ms | **0.0 / 0.0 ms** | 5.7 / 534.5 ms |
| Run 3: all 67 rules on + 120 ms added per hook (simulating `main`'s slower hooks) | 128/128 | 203.0 / 282.1 ms | unchanged | 0.0 / 0.1 ms | **0.0 / 129.3 ms** | 6.8 / 171.4 ms |

Root cause proven:
1. `Stop` calls `settleUnwaitedChecks` (`src/runtime/runtime.ts`), which drains unwaited cross-file checks queued behind `PROCESS_SLOTS` (`src/engine/rr/rr-run-slots.ts:173,273`). Disabling the single cross-file rule drops `stop:settleUnwaitedChecks` p95 from **1,049.2 ms to 0.0 ms** and Stop wall p95 from **1,379.7 ms to 239.7 ms** (-1,140 ms).
2. Speeding up non-edit hooks compresses the spacing between the 4 (or 8) concurrent sessions' `PostToolUse:Edit`/`Write` and `Stop` calls, so more cross-file checks are still queued on `PROCESS_SLOTS` when `Stop` arrives. Adding +120 ms/hook back in Run 3 let the queue drain between hooks and cut `stop:settleUnwaitedChecks` p95 from 1,049.2 ms down to 129.3 ms.
3. Because `PROCESS_SLOTS` and the 237 ms/run cross-file corpus listing (`native/src/code_rule_dsl/rr_host/run.rs:66`) live inside the CLOSED rule engine, Item 4 stays open until Item 2 is fixed in the rule engine.

## Item 5 measured share (left to P5's round)

Measured in daemon CPU profiles (not edited in this round):
- Baseline 1-session: `#signature` / `loadRuleCatalog` (`src/engine/catalog/rule-catalog.ts:564`) / `rerailFilesStamp` took **728.3 ms** of 3,890.8 ms active daemon CPU (**18.7%**; **19.7%** / 3,429.8 ms in 4-sessions).
- With this round's fixes (1-session): `#signature` (**521.1 ms**) / `loadRuleCatalog` (**494.9 ms**) / `rerailFilesStamp` (**413.6 ms**) now account for **22.1%** of all remaining daemon CPU (2,357.4 ms total) and **50 to 59%** of non-edit hook daemon time (~5 to 6 ms per hook).
- `ruleFileSha256` (`src/engine/rr/rr-rule-reads.ts:94`) hashes rule files inside the closed `src/engine/rr/` tree on edit checks.

## Item 8 scale check: 20 vs 200 recorded worktrees

Direct registry timings (500 iterations each, nested checkout resolving ancestor `started` state):

| Function | Baseline 20 wt (p50 / p95) | Baseline 200 wt (p50 / p95) | Fixes 20 wt (p50 / p95) | Fixes 200 wt (p50 / p95) | Speedup at 200 wt |
|---|---:|---:|---:|---:|---:|
| `parentCheckouts` | 0.180 / 0.224 ms | 0.435 / 0.465 ms | 0.097 / 0.174 ms | 0.113 / 0.123 ms | 3.9x p50 (3.8x p95) |
| `checkoutStatus` | 0.132 / 0.280 ms | 0.479 / 0.916 ms | 0.134 / 0.265 ms | 0.129 / 0.152 ms | 3.7x p50 (6.0x p95) |
| `startEverRecorded` | 0.131 / 0.151 ms | 0.474 / 0.882 ms | 0.128 / 0.142 ms | 0.130 / 0.150 ms | 3.6x p50 (5.9x p95) |

SQL prefix pushdown (`checkout_path IN (...)` over ancestor paths plus optional `started IS NOT NULL`) keeps query time flat at O(depth) instead of scanning all worktrees in JavaScript.

## Closed rule-engine findings (measured only; zero edits made)

Native `RERAIL_TIMELINE=1` phase CPU totals across the 1-session 10-turn run (with fixes):
- `main:combine` (60 calls): **5.039 s CPU** (max 0.445 s)
- `main:wait` (108 calls): **4.393 s CPU** (max 0.408 s)
- `main:prepare` (60 calls): **2.427 s CPU** (max 0.402 s)
- `sources:wait` (92 calls): **1.736 s CPU** (max 0.115 s)
- `main:cross` (60 calls): **0.562 s CPU** (max 0.026 s)
- `sources:stats` (44 calls): **0.506 s CPU** (max 0.023 s)
- `main:stats` (60 calls): **0.363 s CPU** (max 0.020 s)

| Item | Location (`file:line`) | Measured cost (Linux) | Proposed change when rule engine opens |
|---|---|---|---|
| Item 1 | `native/src/code_rule_dsl/tools.rs:398-445` (`run_policies`, phase 0 `:412`, `program_texts` `:442`, `policy_groups` `:444`), called via `native/src/code_rule_dsl/rr_host/run.rs:200-204` | `PostToolUse:Edit` / `Write` daemon work **246.9 / 287.9 ms** p50/p95 (`main:combine` 5.039 s + `main:prepare` 2.427 s across 10 turns). | Cache parsed policy ASTs, phase-0 include graphs, and packed `policy_groups` inside the persistent `RrSession` keyed by `(policy_path, mtime/hash, option_values)` instead of re-reading and re-packing all 66 policies on every edit check. |
| Item 2 | `native/src/code_rule_dsl/rr_host/run.rs:66` (`corpus::corpus_files`) and `src/engine/rr/rr-run-slots.ts:173,273` (`PROCESS_SLOTS`) | ~237 ms per cross-file run with no file changed; serialized one run at a time on `PROCESS_SLOTS`, causing 4-session `stop:settleUnwaitedChecks` p95 = **1,049.2 ms** and 8-session `Stop` p50/p95 = **1,315.4 / 3,265.9 ms**. | Maintain the corpus file index incrementally in `RrSession` from the existing tree watch / edit list instead of re-listing all 2,000 files on every cross-file check, and allow concurrent independent checkout/session slots (or coalesce queued cross-file runs per checkout so only the latest revision executes). |
| Item 3 | `src/engine/rr/rr-checkout-runs.ts:70,123-134` (`OPEN_WAIT_MS = 5_000`) | Turn-1 `PreToolUse:Edit` waits **1,275.8 ms** (1-session) and **1,700.7 ms** (4-sessions) while the initial warmup + calibration run finishes. | Decouple the initial calibration run from blocking `PreToolUse:Edit` (start calibration asynchronously after the first edit check, or warm the file-local pool in parallel without holding `PreToolUse` behind the full-corpus cross-file warmup). |

## Fixes landed in this round (each branched from `refs/neon/main` and merged into `neon-hooks-claude-code`)

| Branch | Commit SHA | What changed | Red-first test & mutants | Baseline fix files touched |
|---|---|---|---|---|
| `fix/parent-checkouts-sql-filter` | `404d29d9d` | Pushed `parentCheckouts` ancestor-path prefix filter and `started IS NOT NULL` into SQLite (`src/engine/catalog/repository-registry.ts`). | `test/engine/catalog/repository-registry.test.ts` (red: 203 rows vs 3; green: 53 passed; 4/4 mutants killed). | None |
| `fix/daemon-fetch-node-http` | `1b5c78bc0` | Routed unstubbed `http:` `daemonFetch` over zero-undici `createRequire("node:http")` with lightweight Response/Headers, deferred `node:https`/`node:tls`, and switched `engine-proof.ts`, `engine-service.ts`, and `engine-link.ts` to CJS `node:http`. | `test/runtime/daemon-control/daemon-http-fetch.test.ts` (red: 3/5 failed; green: 5/5 + 287/287 `daemon-control.test.ts`; 7/7 mutants killed). | P1 (`engine-service.ts`, `engine-link.ts`), P3/#994 (`daemon-control.ts`) |
| `fix/hook-slim-zero-zod-and-semver` | `8e543044b` | Removed `semver`, `zod`, `git.ts`, and eager ESM `node:crypto` from warm hook bundles via `predatesProof`, `system-programs.ts`, `event-wire.ts`, `hook-presentation.ts`, and plain Cursor record validators (`claude-hook.js` 1,162 KB -> 275 KB). | `test/runtime/daemon-control/hook-slim-imports.test.ts` (red: 3/5 failed; green: 6/6; 6/6 mutants killed). | P1, P2, P3/#994 (`daemon-control.ts`, `session-records.ts`, `hook-host.ts`, `claude-hook-adapter.ts`, `engine-link.ts`) |
| `fix/hook-lazy-handler-and-compile-cache` | `c5e158040` (`c0f623c37`) | Item 7: split 1.9 KB `claude-hook.ts` entry calling `module.enableCompileCache()` before importing `claude-hook-runner.js`, deferred `claude-hook-adapter.js` past `supportsClaudeHook` + `hookRerailStarted`, shared `WeakMap`s across split bundles via `Symbol.for`, moved remaining open-tree ESM `node:crypto`/`node:net` to `createRequire` (closed `src/engine/native/file-lock.ts` kept untouched). | `test/hosts/claude/claude-hook-lazy-load.test.ts` (red: 4/4 failed; green: 4/4 + `hook-receipt.test.ts` + `hook-bundle-cost.test.ts`; 5/5 mutants killed). | P1, P2, P3/#994 (`claude-hook.ts`, `hook-adapter.ts`, `daemon-control.ts`) |
| `fix/hook-warm-fast-path-and-lazy-crypto` | `02ad8b209` | Added self-contained 36.6 KB POSIX warm fast path (`warm-hook-client.ts`, `claude-warm-hook.ts`) with parallel `GET /api/presentation` + `GET /healthz`, preserving all security checks (`win32`, `https:`, stubbed `fetch`, schema upgrade, `packageRoot`, dead pid, pre-0.1.5 versions, untaken events; zero proof reuse across connections) and deferring `backgroundPath` SHA-256. Cut hook mod load 69 -> 2.2 ms and T5 101.5 -> 10.8 ms. | `test/runtime/daemon-control/warm-hook-client.test.ts` (red: 3/3 failed; green: 3/3 + 18/18 unit + 7/7 integration; 7/7 mutants killed). | P1, P2 (`claude-hook.ts`, `claude-hook-adapter.ts`, `package.json`) |
| `fix/cold-start-daemon-launch` | `d244a4091` | Item 6: replaced flat 100 ms startup polling with adaptive schedule (`10 -> 25 -> 50 -> 100 ms`), passed `NODE_COMPILE_CACHE` in `daemonEnvironment` (respecting `NODE_DISABLE_COMPILE_CACHE`), deferred `node:https`/`node:tls` in `daemon.ts`, extracted zero-Zod/zero-semver `start-state.ts` and `steer-receipt-write.ts` (shrinking `hook-fallback.js` from 1.5 MB to 469 KB), and overlapped `loadClaudeHookAdapter()` with daemon startup. | `test/runtime/daemon-control/cold-start-launch.test.ts` (red: 5/5 failed; green: 5/5 + 318/318 `daemon-control`/`daemon-tls` + 2/2 `first-hook-startup.test.ts`; 6/6 mutants killed). | P1 (`hook-fallback.ts`), P3/#994 (`daemon-control.ts`), `#994` (`daemon.ts`) |
| `fix/glob-pattern-cache` | `5e2fe4437` | Bounded (512-entry) content-keyed cache for stateless `u`-flag `RegExp` in `globPattern` (`src/engine/catalog/rule-pack-matcher.ts`), leaving closed `src/engine/rr/rr-rule-scope.ts` untouched. Removed 7.5% of 1-session and ~18 to 25% of 4-session Edit/Bash daemon CPU. | `test/engine/catalog/rule-packs.test.ts` (red: cache reuse failed on main; green: 103/103; 4/4 mutants killed). | None |
| `fix/walk-hot-loop-overhead` | `4bb914c7a` (`dc0d51385`) | Computed `join(absolute, entry.name)` once per directory entry in `CodeRuleBridge.#expandDirectory`, pre-filtered `#rerailState` overlap per walk (`#keptByRerailFor`), and checked `staleStamp` before `sourceLocation`/`sourceLanguageOfPath` while still statting every file on turn end (`docs/in-session-surfaces.md:225`). | `test/engine/code-rule/worktree-walks/walk-hot-loop.test.ts` (red: 255 joins vs <= 160, 120 `sourceLanguageOfPath` calls vs 0; green: 2/2 + 47/47 walk tests; 4/4 mutants killed). | P7 (`src/engine/code-rule/code-rule-bridge.ts`) |

## `#745` posted-hook route prototype (`prototype/posted-hook-route`, NOT merged)

- Branch / commit: `prototype/posted-hook-route` at `68d16dc6d1ad4a8a6b289762d87c9ac4c1d1fca3` (prototype commit `f52f325ef0477a8619052091872b1368e9068f7e`; left unmerged for maintainer review; listed in `decisions_open`).
- Route: `POST /api/hooks/claude-code` in `src/daemon/daemon.ts` behind existing `hostAllowlist`, `accessCapability` (`x-rerail-access`), `requestBodyLimit`, and `Origin` header refusal (403); handler `handlePostedClaudeHook` injected from `src/cli/daemon-entry.ts` using `engineService.ingestWithFacts` and `engineService.recordReceipt` in-process (fresh TCP connection per request with `agent: false`; zero proof reuse).
- Test: `test/daemon/posted-hook-route.test.ts` (2/2 passed: 401 without token, 403 with `Origin`, `{}` for unsupported/stopped, full `SessionStart` dashboard link and tool ingestion).
- Measured on the same 10-turn, 2,000-file, 20-worktree, 2.5 s cadence workload (`40/40` audits completed, `0` failed):

| Hook kind | Warm CLI with fixes (unprobed p50 / p95) | `#745` posted-hook route (p50 / p95, max) |
|---|---:|---:|
| SessionStart | 144.6 / 144.6 ms | 92.1 / 92.1 ms (92.1) |
| UserPromptSubmit | 45.4 / 64.3 ms | **8.4 / 12.5 ms** (99.7) |
| PreToolUse:Read | 45.8 / 59.4 ms | **10.5 / 14.1 ms** (23.2) |
| PostToolUse:Read | 48.0 / 63.2 ms | **8.5 / 15.0 ms** (16.3) |
| PreToolUse:Edit | 48.9 / 1,154.8 ms | **12.5 / 29.6 ms** (1,251.2 turn 1) |
| PostToolUse:Edit | 305.7 / 333.5 ms | 267.4 / 287.0 ms (294.2) |
| PreToolUse:Write | 50.2 / 66.2 ms | **12.0 / 14.8 ms** (33.9) |
| PostToolUse:Write | 288.5 / 327.3 ms | 267.8 / 279.6 ms (282.9) |
| PreToolUse:Bash | 51.1 / 54.6 ms | **10.7 / 11.9 ms** (18.3) |
| PostToolUse:Bash | 49.6 / 63.6 ms | **13.1 / 15.6 ms** (18.8) |
| Stop | 73.1 / 387.1 ms | **38.0 / 46.5 ms** (591.1 turn 1) |
| SessionEnd | 123.2 / 123.2 ms | 38.9 / 38.9 ms (38.9) |
| **T1 (10-kind median)** | 53.3 ms | **13.0 ms** (crosses <= 25 ms target) |
| **T2 (10-kind p95)** | 319.3 ms | **282.9 ms** (bounded by closed rule engine) |
| **All 12 kinds p50 / p95** | 53.4 / 319.3 ms | **13.1 / 279.6 ms** |

## Caveats

- Windows 11 figures are `null` / pending the lead's Windows 11 run (`measure.ts` preserves all Windows compatibility requirements: no `SIGUSR2`, no negative-pid kill, junctions not symlinks, file URLs for preloads, `pwsh`/`powershell` shells, and process-tree daemon stop fallback).
- Offline container lacks Git LFS `model/model.safetensors`, so benchmarks and `integration/daemon/first-hook-startup.test.ts` use a matching-shape synthetic safetensors artifact (tests reading the repo's LFS pointer directly, such as `claude-hook.test.ts` model-loading cases and `native-session-client.test.ts`, fail with checksum mismatch offline and need CI with LFS pulled).
- `test/engine/git-start.test.ts:127` (`SigIgn` mismatch) is a pre-existing container signal-mask difference against the prebuilt native addon; needs CI verification.
- `native/` was not modified or rebuilt (closed rule engine; native builds also require Git LFS objects).
