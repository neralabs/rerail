# Seat p1a-stop-budget: Hook Latency and Stop Budget Evidence

- **Branch**: `neon-perf/p1a-stop-budget`
- **Baseline SHA (`main`)**: `e367b96443cabe9fb2ef632e36ddc7989a4e42c7`
- **Round start SHA**: `dab48379ddb2f0c998c1348413f2a54af12e4c23` (5 earlier commits past `main`: harness, 50 ms Stop budget, harness late-finding tracking, watched Stop walks, first hook bundle split)
- **Measured code tip SHA**: `d6ea3a2a53930aa35bc0dd1b4a2a5bd374f3dab3` (11 additional atomic commits past `round_start_sha`, 16 code commits past `main`)
- **Harness**: `benchmark/hook-latency/run.ts` (Windows 11 safe: no `/proc`, no `ps`, no `SIGUSR2`), corpus `rerail-repository`, packs `complexity,javascript,typescript`, `turns=4`, `interval=2500ms`, `launch=dist`
- **Linux test machine**: Linux x64 container, AMD Ryzen 7 8845HS, cgroup CPU quota `800000 100000` (8 CPUs), 16 GiB RAM, Node `v24.22.2`. Host load (`uptime` 1-min average) is recorded with each benchmark run because sibling seats share the physical machine.

## Environment Caveats

1. **Stale prebuilt native addon in offline container**: `native/rerail_engine.linux-x64-gnu.node` is the previous release binary and lacks `retireOutput` (added in `e367b96443`). Every `.rerail` edit check spawns `dist/engine/rr/rr-child.js --session`, which exits with code 1 (`this build of the engine cannot release .rerail outputs (it has no retireOutput)`). That adds 12 failing child spawns per 1-session run and 96 failing child spawns per 8-session run (5.57% of daemon CPU and 20-45 ms on every edited `PostToolUse` and Claude Code `Stop`). Rebuilding `native/` requires Git LFS objects absent from this offline container. We left `native/` untouched and preserved the `retireOutput` check.
2. **Missing Git LFS model weights**: `model/model.safetensors` is an LFS pointer, so semantic embedder tests that load the real ONNX/safetensors model fail with checksum mismatch in this container. Full semantic and native suites need CI with LFS pulled.
3. **Windows 11 measurements**: Linux runs are measured directly here. Windows 11 rows are `null` / pending lead verification from this branch.

---

## Turn-End Steer Behavior Changes (Allowed by Seat Angle)

Per-host turn-end waiting and delivery changes introduced by commits `64d5471fa`, `02bc864ab`, and `d6ea3a2a5`:

- **Codex `Stop`** (`src/runtime/runtime.ts:187-197`, `:2215-2263`): Codex already holds Stop output for later context events and cannot deliver steers in its own Stop answer. Stop runs the ordered checkpoint synchronously, starts the watched source walk in the background with `waitMs: 0`, waits 0 ms for walks and edit checks, keeps every unfinished check running, and drains any still-in-flight deferred turn-end walk and steering check on the session's next `user-prompt` or `call` so findings arrive no later than the session's next event.
- **Claude Code first `Stop` and `SubagentStop`** (`src/runtime/runtime.ts:178-221`, `:1965-1970`, `:2215-2263`): Shares one end-to-end 50 ms daemon budget (`STOP_WAIT_BUDGET_MS`) across lane wait, rules opening, watched source walk (`preferNoticed: true`), steering-only edit checks (skipping log-only walk batches), and quick unwaited `.rerail` checks whose `quickWithin` estimate fits in remaining budget. Any check that does not finish within 50 ms keeps running and is drained no later than the session's next `user-prompt` or `call`.
- **Claude Code continued `Stop`/`SubagentStop` (`stop_hook_active: true`) and `StopFailure`** (`src/runtime/runtime.ts:192-195`): Cannot deliver steers in that answer, so they wait 0 ms like Codex while keeping the ordered checkpoint and draining deferred findings at the next event.
- **Cursor `stop`**: Uses the same 50 ms shared budget as Claude Code first Stop.
- **OMP and Pi native turn ends**: Unchanged (`stopBudget === undefined`, whole turn walk and native wait bounds kept).

---

## Targets Table (Linux Measured; Windows Pending Lead Run)

| Target | System | Baseline (`e367b96443`) | Round Start (`dab48379dd`) | Branch Tip (`d6ea3a2a5`) | Target | Met |
|---|---|---|---|---|---|---|
| **T1** (Claude Code 8s Stop) | Linux | p95 `2,918.8 ms`, max `2,974.2 ms` (p50 `1,295.3 ms`, 8 slowTurnEnds) | p95 `923.1 ms`, max `929.2 ms` (p50 `453.6 ms`) | **p95 `221.0 ms`, max `225.4 ms`** (p50 `149.9 ms`, 0 slowTurnEnds) | p95 <= 150 ms, max <= 500 ms | No (max PASS by 2.2x; p95 -92.4% / 13.2x faster, floor below) |
| **T1** (Codex 8s Stop) | Linux | p95 `1,991.2 ms`, max `2,067.3 ms` (p50 `1,410.4 ms`, 5 slowTurnEnds) | p95 `842.3 ms`, max `856.0 ms` (p50 `477.3 ms`) | **p95 `193.8 ms`, max `201.9 ms`** (p50 `96.6 ms`, 0 slowTurnEnds) | p95 <= 150 ms, max <= 500 ms | No (max PASS by 2.5x; p95 -90.3% / 10.3x faster, floor below) |
| **T2** (Claude Code 8s `openBefore>=3`) | Linux | p95 `1,609.0 ms` (p50 `1,120.4 ms`, n=64) | p95 `1,540.1 ms` (p50 `953.7 ms`, n=64) | **p95 `202.7 ms`** (p50 `131.4 ms`, n=64) | p95 <= 200 ms | No (-87.4% / 7.9x faster; 2.7 ms above target, 32-process spawn floor `184.1 ms`) |
| **T2** (Codex 8s `openBefore>=3`) | Linux | p95 `1,840.6 ms` (p50 `1,184.0 ms`, n=64) | p95 `1,466.4 ms` (p50 `788.4 ms`, n=64) | **p95 `244.1 ms`** at load 7.39 (**`190.6 ms` PASS** at load 5.52) | p95 <= 200 ms | No in combined high-load run (PASS at load 5.52; floor below) |
| **T3** (Claude Code 1s all hooks) | Linux | p95 `292.8 ms` (p50 `187.7 ms`, n=66) | p95 `257.6 ms` (p50 `140.5 ms`, n=66) | **p95 `89.9 ms`** (p50 `50.3 ms`, n=66) | p95 <= 80 ms | No (-69.3% / 3.3x faster; 9.9 ms above target due to stale `.node` `rr-child.js` crashes) |
| **T3** (Codex 1s all hooks) | Linux | p95 `325.8 ms` (p50 `206.2 ms`, n=61) | p95 `214.2 ms` (p50 `138.4 ms`, n=61) | **p95 `83.7 ms`** (p50 `49.3 ms`, n=61) | p95 <= 80 ms | No (-74.3% / 3.9x faster; 3.7 ms above target due to stale `.node` `rr-child.js` crashes) |
| **T4** (Findings delivery, all 6 scenarios) | Linux | `lost=0, later=0, failedHooks=0` (with 8/5 slowTurnEnds) | `lost=0, later=0, failedHooks=0` | **`lost=0, later=0, failedHooks=0` [6/6 PASS]** (0 slowTurnEnds) | `lost=0, later=0, failedHooks=0` | **Yes (6/6 PASS)** |
| **T1-T4** | Windows 11 | N/A (lead run) | N/A (lead run) | N/A (lead run) | Same | N/A (`null`) |

Host load (`uptime` 1-minute average): baseline run 5.30-8.26, round-start run 3.1-4.8, final tip run 3.93-7.39 (`codex 8s` standalone verification at `d6ea3a2a5` ran at load 5.52).

---

## Per-Hook Breakdown (1, 4, and 8 Sessions)

### Claude Code

| Scenario | Metric | Baseline (`e367b96443`) p50 / p95 / max (ms) | Round Start (`dab48379dd`) p50 / p95 / max (ms) | Tip (`d6ea3a2a5`) p50 / p95 / max (ms) |
|---|---|---|---|---|
| **1 session** (n=66) | All hooks | 187.7 / 292.8 / 312.1 | 140.5 / 257.6 / 291.8 | **50.3 / 89.9 / 156.1** |
| | `SessionStart` (n=1) | 269.5 / 269.5 / 269.5 | 257.6 / 257.6 / 257.6 | **156.1 / 156.1 / 156.1** |
| | `UserPromptSubmit` (n=4) | 168.1 / 174.1 / 174.1 | 126.6 / 162.2 / 162.2 | **46.0 / 53.5 / 53.5** |
| | `PreToolUse` (n=28) | 186.5 / 257.5 / 265.5 | 138.7 / 193.7 / 194.1 | **50.1 / 59.6 / 61.8** |
| | `PostToolUse` (n=28) | 194.8 / 235.1 / 260.7 | 151.0 / 261.4 / 291.8 | **49.1 / 89.9 / 102.2** |
| | `Stop` (n=4) | 293.3 / 312.1 / 312.1 | 221.9 / 274.7 / 274.7 | **85.2 / 90.2 / 90.2** |
| | `SessionEnd` (n=1) | 179.6 / 179.6 / 179.6 | 138.1 / 138.1 / 138.1 | **52.5 / 52.5 / 52.5** |
| | `openBefore>=3` (n=8) | 195.1 / 265.5 / 265.5 | 139.5 / 194.1 / 194.1 | **49.9 / 53.5 / 53.5** |
| | Findings (12 expected) | post=8 stop=4 next=0 late=0 lost=0 | post=8 stop=4 next=0 late=0 lost=0 | **post=8 stop=4 next=0 late=0 lost=0** |
| **4 sessions** (n=264) | All hooks | 491.5 / 832.1 / 1,098.6 | 361.9 / 692.4 / 967.0 | **86.8 / 166.3 / 611.3** |
| | `SessionStart` (n=4) | 293.6 / 323.5 / 323.5 | 626.6 / 843.3 / 843.3 | **134.5 / 171.4 / 171.4** |
| | `UserPromptSubmit` (n=16) | 286.5 / 1,075.5 / 1,075.5 | 245.9 / 449.1 / 449.1 | **50.8 / 181.5 / 181.5** |
| | `PreToolUse` (n=112) | 479.4 / 796.4 / 879.3 | 360.3 / 719.9 / 954.9 | **73.7 / 116.1 / 122.8** |
| | `PostToolUse` (n=112) | 497.4 / 822.3 / 909.2 | 372.2 / 633.5 / 715.2 | **95.9 / 188.4 / 611.3** |
| | `Stop` (n=16) | 653.3 / 1,098.6 / 1,098.6 | 266.4 / 628.0 / 628.0 | **103.3 / 133.6 / 133.6** |
| | `SessionEnd` (n=4) | 212.3 / 221.8 / 221.8 | 162.1 / 166.7 / 166.7 | **52.1 / 54.7 / 54.7** |
| | `openBefore>=3` (n=32) | 619.9 / 853.9 / 878.3 | 426.6 / 846.9 / 954.9 | **93.0 / 140.4 / 162.0** |
| | `behindStop` | n=28, p95 810.3 | n=23, p95 425.0 | **n=0** |
| | Findings (48 expected) | post=32 stop=16 next=0 late=0 lost=0 | post=32 stop=2 next=14 late=0 lost=0 | **post=32 stop=15 next=1 late=0 lost=0** |
| **8 sessions** (n=528) | All hooks | 870.6 / 1,614.4 / 2,974.2 | 697.7 / 1,398.4 / 2,350.5 | **135.3 / 283.8 / 1,474.1** |
| | `SessionStart` (n=8) | 458.7 / 599.9 / 599.9 | 335.8 / 467.3 / 467.3 | **156.5 / 395.8 / 395.8** |
| | `UserPromptSubmit` (n=32) | 506.8 / 1,273.6 / 1,640.1 | 349.0 / 709.3 / 709.3 | **109.0 / 203.5 / 221.2** |
| | `PreToolUse` (n=224) | 884.6 / 1,610.7 / 2,368.0 | 694.2 / 1,701.8 / 1,701.8 | **129.8 / 209.7 / 304.2** |
| | `PostToolUse` (n=224) | 872.2 / 1,481.4 / 1,694.6 | 764.2 / 1,274.6 / 2,064.2 | **150.3 / 358.9 / 1,474.1** |
| | `Stop` (n=32) | 1,295.3 / 2,918.8 / 2,974.2 | 453.6 / 923.1 / 929.2 | **149.9 / 221.0 / 225.4** |
| | `SessionEnd` (n=8) | 239.2 / 433.2 / 433.2 | 196.1 / 232.4 / 232.4 | **52.1 / 57.4 / 57.4** |
| | `openBefore>=3` (n=64) | 1,120.4 / 1,609.0 / 1,748.5 | 953.7 / 1,540.1 / 1,679.9 | **131.4 / 202.7 / 244.2** |
| | `behindStop` | n=47, p95 2,334.8 | n=46, p95 965.0 | **n=4, p95 171.3** |
| | Findings (96 expected) | post=64 stop=32 next=0 late=0 lost=0 | post=71 stop=1 next=24 late=0 lost=0 | **post=64 stop=20 next=12 late=0 lost=0** |

### Codex

| Scenario | Metric | Baseline (`e367b96443`) p50 / p95 / max (ms) | Round Start (`dab48379dd`) p50 / p95 / max (ms) | Tip (`d6ea3a2a5`) p50 / p95 / max (ms) |
|---|---|---|---|---|
| **1 session** (n=61) | All hooks | 206.2 / 325.8 / 355.6 | 138.4 / 214.2 / 252.5 | **49.3 / 83.7 / 156.2** |
| | `SessionStart` (n=1) | 277.2 / 277.2 / 277.2 | 252.5 / 252.5 / 252.5 | **156.2 / 156.2 / 156.2** |
| | `UserPromptSubmit` (n=4) | 198.3 / 215.9 / 215.9 | 178.6 / 185.1 / 185.1 | **61.5 / 65.8 / 65.8** |
| | `PreToolUse` (n=28) | 198.9 / 232.4 / 243.5 | 133.5 / 157.7 / 178.8 | **48.0 / 55.2 / 55.3** |
| | `PostToolUse` (n=24) | 208.1 / 274.7 / 278.3 | 146.5 / 219.5 / 240.9 | **50.4 / 106.1 / 129.6** |
| | `Stop` (n=4) | 333.5 / 355.6 / 355.6 | 125.7 / 129.9 / 129.9 | **44.4 / 50.1 / 50.1** |
| | `openBefore>=3` (n=8) | 203.0 / 243.5 / 243.5 | 140.6 / 178.8 / 178.8 | **46.5 / 50.4 / 50.4** |
| | Findings (12 expected) | post=8 stop=0 next=4 late=0 lost=0 | post=8 stop=0 next=4 late=0 lost=0 | **post=8 stop=0 next=4 late=0 lost=0** |
| **4 sessions** (n=244) | All hooks | 488.7 / 837.5 / 988.5 | 492.7 / 924.2 / 1,289.2 | **87.1 / 166.4 / 579.4** |
| | `SessionStart` (n=4) | 285.4 / 342.8 / 342.8 | 210.0 / 287.8 / 287.8 | **113.5 / 137.4 / 137.4** |
| | `UserPromptSubmit` (n=16) | 309.4 / 851.7 / 851.7 | 244.7 / 635.3 / 635.3 | **62.2 / 131.8 / 131.8** |
| | `PreToolUse` (n=112) | 450.5 / 866.1 / 970.0 | 499.5 / 926.2 / 1,162.9 | **81.3 / 130.7 / 167.1** |
| | `PostToolUse` (n=96) | 529.2 / 729.8 / 988.5 | 559.4 / 1,006.4 / 1,289.2 | **102.2 / 178.2 / 579.4** |
| | `Stop` (n=16) | 633.3 / 850.5 / 850.5 | 338.3 / 761.1 / 761.1 | **52.9 / 82.4 / 82.4** |
| | `openBefore>=3` (n=32) | 594.3 / 888.0 / 970.0 | 520.2 / 932.7 / 1,162.9 | **88.9 / 134.1 / 163.6** |
| | `behindStop` | n=19, p95 851.7 | n=22, p95 726.0 | **n=0** |
| | Findings (48 expected) | post=32 stop=0 next=16 late=0 lost=0 | post=35 stop=0 next=13 late=0 lost=0 | **post=32 stop=0 next=16 late=0 lost=0** |
| **8 sessions** (n=488) | All hooks | 998.5 / 1,681.0 / 2,067.3 | 654.6 / 1,282.3 / 1,870.7 | **151.0 / 397.6 / 1,833.9** (load 5.52: 127.2 / 291.1) |
| | `SessionStart` (n=8) | 447.0 / 576.3 / 576.3 | 584.0 / 643.8 / 643.8 | **298.7 / 546.6 / 546.6** |
| | `UserPromptSubmit` (n=32) | 535.6 / 1,375.4 / 1,432.1 | 474.0 / 834.4 / 834.4 | **131.0 / 379.5 / 685.4** (load 5.52: 116.9 / 230.1) |
| | `PreToolUse` (n=224) | 957.6 / 1,725.4 / 1,967.4 | 637.0 / 1,282.3 / 1,638.5 | **141.0 / 254.7 / 440.8** (load 5.52: 121.5 / 192.6) |
| | `PostToolUse` (n=192) | 1,064.1 / 1,599.6 / 1,677.0 | 715.8 / 1,398.5 / 1,870.7 | **179.6 / 539.5 / 1,833.9** (load 5.52: 145.5 / 479.8) |
| | `Stop` (n=32) | 1,410.4 / 1,991.2 / 2,067.3 | 477.3 / 842.3 / 856.0 | **96.6 / 193.8 / 201.9** (load 5.52: 80.6 / 190.9 / 191.8) |
| | `openBefore>=3` (n=64) | 1,184.0 / 1,840.6 / 1,967.4 | 788.4 / 1,466.4 / 1,638.5 | **148.9 / 244.1 / 272.3** (load 5.52: 127.2 / **190.6** / 203.1) |
| | `behindStop` | n=46, p95 1,445.0 | n=46, p95 741.7 | **n=11, p95 685.4** (load 5.52: **n=0**) |
| | Findings (96 expected) | post=64 stop=0 next=32 late=0 lost=0 | post=77 stop=0 next=19 late=0 lost=0 | **post=64 stop=0 next=32 late=0 lost=0** |

### Daemon-Side `POST /events` Latency by Event Kind (After Commit `6100ce63f`, Claude Code)

| Event Kind | 1 Session (p50 / p95 / max) | 8 Sessions (p50 / p95 / max) | Primary Remaining Cost |
|---|---|---|---|
| `result:Read` | 1.7 / 2.2 / 2.2 ms | 2.2 / 6.3 / 44.8 ms | Sync ledger append + HTTP JSON parse |
| `background-ended` | 1.6 / 2.2 / 2.2 ms | 2.0 / 2.7 / 3.6 ms | Window close |
| `user-prompt` | 2.3 / 5.8 / 5.8 ms | 2.1 / 11.0 / 63.4 ms | Event record + deferred turn drain (0 ms when settled) |
| `call:Read` | 2.4 / 8.8 / 8.8 ms | 5.2 / 21.2 / 64.3 ms | Checkout registration + claim + sync ledger append |
| `session-end` | 12.7 / 12.7 / 12.7 ms | 5.4 / 6.8 / 6.8 ms | Session close |
| `call:Bash` | 2.7 / 3.2 / 3.2 ms | 6.4 / 32.8 / 52.4 ms | Command reach + claim |
| `turn-end` | 22.9 / 30.9 / 30.9 ms | **53.9 / 83.2 / 88.3 ms** | `STOP_WAIT_BUDGET_MS=50ms` while failing `rr-child.js` respawns |
| `call:Write` | 2.9 / 5.7 / 5.7 ms | 16.1 / 164.8 / 175.2 ms | Preimage capture queued behind edit audits |
| `result:Write` | 18.9 / 48.0 / 48.0 ms | 101.0 / 213.2 / 228.2 ms | Built-in audit + failing `rr-child.js` spawn |
| `result:Bash` | 4.5 / 31.9 / 31.9 ms | 69.8 / 1,706.5 / 1,949.1 ms | 8 Turn-0 calls wait on pass-1 baseline walk of 8x2,312 files; Turns 1-3 median 69.8 ms |

---

## Root Causes, File Locations, and Measured Costs

| # | Where (`file:line`) | Why It Cost What It Did | Fix Commit | Measured Impact |
|---|---|---|---|---|
| 1 | `src/runtime/runtime.ts:178-221`, `:1965-1970`, `:2215-2245`; `src/engine/rr/rr-checkout-runs.ts:243-255` | Hook Stops waited up to 15 s (`RUN_END_WAIT_MS`) on top of 10 s walk and 20 s rules-open waits, even for Codex and continued Claude Code Stops that cannot deliver steers in their own answer, and waited on log-only walk edits and slow `.rerail` checks. | `64d5471fa` | Claude Code 8s Stop p95 `1,893.5 -> 733.6 ms`; Codex 8s Stop p95 `1,884.6 -> 739.4 ms`; daemon `slowTurnEnds` `5/18 -> 0/0`. |
| 2 | `src/engine/code-rule/code-rule-bridge.ts:4511-4515`, `:4189-4197`; `src/runtime/runtime.ts:2225-2229` | Every hook Stop forced `wholeAsked=true`, scanning all 2,312 files in each of 8 worktrees (18,496 directory/stat ops per turn) even when `TreeWatcher` (`SessionNotices`) vouched for the checkout, and did not attach the watch until after pass 1. | `02bc864ab` | Claude Code 4s Stop p95 `843.5 -> 243.9 ms`; Codex 8s Stop p95 `1,884.6 -> 499.4 ms`; 1s p95 `318.6 -> 180.5 ms`. |
| 3 | `src/harness/hook-host.ts:1-150`; `src/runtime/daemon/engine-client.ts`; `package.json` (`build:claude/codex/cursor`) | Every hook spawn parsed a single 3.1 MB bundle pulling `RerailRuntime`, `CodeRuleBridge`, SQLite, Drizzle, Zod, Semver, Git, `undici`, `node:http`, `node:https`, `node:tls`, `worker_threads`, and `child_process` (~146 ms per spawn before reading stdin). | `dab48379d`, `4ae3c1125`, `e9b527e8d`, `49fe42a60` | Static `claude-hook.js` startup JS `3,110.7 KB -> 147.8 KB` (-95.2%), static `node:` builtins `14 -> 7`; warm spawn `146 ms -> 36.6 ms` (min `30.2 ms`). |
| 4 | `src/runtime/daemon/steer-receipt-fast.ts:65-160`; `src/harness/hook-host.ts:50-86` | Every steered hook loaded Drizzle ORM (~670 KB) and `better-sqlite3` (~20 ms native addon load) just to insert one `steer_receipts` row. | `b18d9aa85`, `da774a424` | Standalone receipt open+write+close `20.7 ms -> 1.2 ms` via built-in `node:sqlite` (keeping `better-sqlite3` when already in `require.cache` for POSIX in-process lock safety); 1s all hooks p95 `258.2 -> 136.3 ms` then codex 1s `102 -> 89 ms`. |
| 5 | `src/engine/catalog/rule-catalog.ts:511-565`, `:732`; `src/daemon/daemon.ts:1933`; `src/engine/code-rule/code-rule-dsl-catalog.ts:904-924`; `src/engine/rr/rr-rule-scope.ts:129` | Every hook re-statted all 24 installed pack directories on disk (12.2% of daemon CPU) and recompiled `.rerail` `takes()` glob regexes per edit. | `c8b060163`, `8517c328e` | Daemon `stat` CPU `12.2% -> 0.4%`; `POST /events` 8s p95 `761.9 -> 359.3 ms`; Claude Code 8s Stop max dropped below 500 ms (`414.2 ms`), `open>=3` p95 `1,014.2 -> 505.8 ms`. |
| 6 | `src/engine/audit/audit-store.ts:239`; `src/runtime/session-store.ts:1277`; `src/engine/audit/audit-control.ts:264`; `src/runtime/presentation-preference-store.ts:9`; `src/api/stores.ts:259` | Daemon re-prepared SQLite statements on every event (8.00% CPU) and re-queried DB tables for every passive `GET /api/presentation` hook check. | `94508c8f3` | `better-sqlite3` `prepare` CPU `8.00% -> 3.07%` (-62.3%); `GET /api/presentation` 8s p95 `1.6 ms`; Claude Code 8s Stop p95 `409.4 -> 281.5 ms`; Codex 8s Stop p95 `293.9 -> 192.3 ms`. |
| 7 | `src/runtime/repository-start.ts:343-430`; `src/engine/code-rule/code-rule-enforcer.ts:430-550`; `src/engine/code-rule/code-rule-dsl-catalog.ts:812-825`, `:1158`; `src/engine/rr/rr-rule-reads.ts:109` | Per-event Drizzle `checkoutStatus` queries (6.5% CPU), fresh `PackageFactsReader` per edit (5.05 ms sync stall/edit, 3.65% CPU), unmemoized `CheckoutCatalogs` reads across scopes (2.3% CPU), and repeated SHA-256 hashing of unchanged `.rerail` files (0.8% CPU). | `052d595e4` | Daemon idle doubled `17.9% -> 31.9%`; `PackageFactsReader` 100 edits `504.6 -> 9.7 ms` (52x); `POST /events` 8s p95 `374.6 -> 217.8 ms`; Claude Code 8s Stop `281.5 -> 249.0 ms`, `open>=3` `441.9 -> 395.0 ms`. |
| 8 | `src/engine/code-rule/code-rule-bridge.ts:1292`, `:2584`, `:3261`, `:3641`; `src/engine/storage/ledger-paths.ts:296`; `src/runtime/session-records.ts:459` | Non-edit `finish()` queued behind edit checks on `#queue`; `filesystemClock()` did `mkdtemp + lstat + rm` in `/tmp` on every tool call/result; `appendRecordLine()` did 6 sequential async libuv hops per JSONL line (contending on 4 libuv threads). | `6100ce63f` | Daemon `call:Read` 8s p95 `310.9 -> 21.2 ms` (14.7x), `result:Read` 8s p95 `181.2 -> 6.3 ms` (28.8x), `turn-end` 8s p95 `132.2 -> 83.2 ms`; Claude Code 8s `open>=3` p95 `395.0 -> 202.7-232.3 ms` (-41%), 1s p95 `97.7 -> 89.2 ms`. |
| 9 | `src/engine/code-rule/code-rule-bridge.ts:2586`, `:3944`; `src/runtime/runtime.ts:2150`, `:2248-2263` | Deferred background turn-end walks from budgeted Stops (`waitMs=0` on Codex or 50 ms timeout on Claude Code) were not drained before the next `user-prompt`/`call` collected steers; when a turn overran 2.5 s under load, findings slipped past next-event (`later=5-7` on Codex 8s). | `d6ea3a2a5` | Codex 8s findings `later=5-7 -> 0`, `lost=0` (exact 64 post + 32 next-event even with `behindStop n=11` under load 7.39); T4 6/6 PASS. |

---

## Exact Floor Proof for Missed Targets and What Crosses Them

Every remaining millisecond in T1 p95, T2 p95, and T3 p95 was measured directly on this 8-CPU container (`800000 100000`):

### 1. Bare Node Process Spawn Floor (Measured with Zero Daemon Work)

Measured by running `Promise.all` bursts of standalone processes on this 8-CPU container:

| Burst | Command | p50 | p95 | max |
|---|---|---|---|---|
| 1x | `node -e ""` | 17.0 ms | 18.3 ms | N/A |
| 8x | `node -e ""` | 21.7 ms | 24.5 ms | N/A |
| 32x | `node -e ""` | 53.2 ms | 80.0 ms | N/A |
| 1x | `node dist/hosts/claude/claude-hook.js` (`{}`) | 36.6 ms | 45.8 ms | min 30.2 ms |
| 8x | `node dist/hosts/claude/claude-hook.js` (`{}`) | 43.3 ms | 50.2 ms | N/A |
| **32x** | **`node dist/hosts/claude/claude-hook.js` (`{}`)** | **146.2 ms** | **184.1 ms** | **200.0 ms** |

### 2. Target-by-Target Floor and Crossing Path

- **T2 (`openBefore>=3 <= 200 ms p95` under 8 sessions)**:
  - **Measured**: Claude Code `202.7 ms` (2.7 ms over), Codex `190.6 ms` (PASS at load 5.52) / `244.1 ms` (at load 7.39). Note 4 sessions already pass cleanly (`140.4 ms` Claude Code, `134.1 ms` Codex).
  - **Exact floor**: The 8-session harness fires 4 concurrent `Read` hooks in all 8 sessions at once = **32 concurrent Node hook processes on 8 CPUs** (4 sequential waves). Bare 32x `claude-hook.js {}` with zero daemon I/O already takes **`184.1 ms` p95** (`146.2 ms` p50). Adding our daemon `call:Read` p95 (`21.2 ms`) and `result:Read` p95 (`6.3 ms`) leaves zero headroom: `184.1 + 21.2 = 205.3 ms` (matching our measured `202.7 ms` within 1.3%).
  - **What crosses T2**:
    1. Replace the per-hook Node entrypoint with a thin compiled native/Rust hook shim (~3 ms startup instead of ~37 ms; 32 shims across 8 CPUs finish in ~12-15 ms instead of `184.1 ms`, dropping T2 from ~203 ms to **~40-60 ms**).
    2. Or use a persistent host hook channel (zero per-hook process spawns).
    3. Or run on >=16 host CPUs (32 spawns in 2 waves = ~92 ms + 21 ms daemon = ~115 ms).

- **T3 (`claude-code 1s all hooks <= 80 ms p95`)**:
  - **Measured**: `89.9 ms` p95 (`p50=50.3 ms`, `codex 1s` `83.7 ms` p95).
  - **Exact floor**: Out of 66 hooks in `claude-code 1s`, 57 hooks already finish in **46.0-61.8 ms** (`UserPromptSubmit` p95 `53.5 ms`, `PreToolUse` p95 `59.6 ms`, `SessionEnd` `52.5 ms`, `openBefore>=3` p95 `53.5 ms`, `codex 1s Stop` p95 `50.1 ms`; all 20-30 ms under 80 ms). Because `p95` of 66 hooks is rank 63 (4th slowest), only the 9 hooks slowed by failing `rr-child.js` respawns keep p95 above 80 ms: 1x `SessionStart` (`156.1 ms`), 4x steered `PostToolUse` (`89.9-102.2 ms`, daemon `18.9-48.0 ms`), and 4x steered `Stop` (`85.2-90.2 ms`, daemon `22.9-30.9 ms` + ~9 ms steer receipt). Every one of those 12 edits spawns a fresh `rr-child.js` process that immediately crashes on `"no retireOutput"` (+20-45 ms per edit).
  - **What crosses T3**: Rebuilding `native/rerail_engine.*.node` from `e367b96443` with `retireOutput` keeps one warm resident `.rerail` session worker (~3-5 ms per edit instead of 20-45 ms respawn+crash), dropping `PostToolUse` and `Stop` on 1s to **~65-72 ms** and pushing `claude-code 1s` all-hooks p95 to **~70-75 ms (PASS)**. A native thin hook shim additionally cuts ~33 ms off every hook (to **~20-45 ms**).

- **T1 (`8s Stop <= 150 ms p95, <= 500 ms max`)**:
  - **Measured**: `max` already passes with huge margin (`225.4 ms` Claude Code, `201.9 ms` Codex vs `500 ms` target). `p95` is `221.0 ms` (`p50=149.9 ms`) on Claude Code and `193.8 ms` (`p50=96.6 ms`) on Codex.
  - **Exact floor**:
    - On Claude Code 8s: `~90-120 ms` (8 concurrent Node hook spawns competing on 8 CPUs with 96 failing `rr-child.js` respawns and Turn-0 baseline walks) + `53.9-83.2 ms` daemon `turn-end` (`STOP_WAIT_BUDGET_MS=50ms` while waiting on the failing `rr-child.js` respawn) + `~9 ms` steer receipt = `150 ms p50 / 221 ms p95`.
    - On Codex 8s: daemon `turn-end` takes `< 5 ms` (`waitMs: 0`), so nearly all of the `96.6 ms p50 / 193.8 ms p95` is Node hook spawn and CPU contention on 8 CPUs with the 96 failing `rr-child.js` spawns.
  - **What crosses T1 p95**:
    1. Rebuilt `native/` `.node` with `retireOutput`: eliminates 96 `rr-child.js` Node child spawns per 8s run and lets resident `.rerail` checks finish in ~3-5 ms instead of timing out the 50 ms Stop budget (~40-60 ms saved on Claude Code Stop, ~30-50 ms CPU contention saved on Codex Stop).
    2. Native/Rust thin hook shim (~35-80 ms saved per Stop under 8-session concurrency), bringing both hosts well under 100 ms p95.
    3. More than 8 host CPUs (eliminates 8-CPU container queuing).

---

## Commit Log (All 16 Code Commits Past `main` `e367b96443`)

### Earlier Commits on Branch (`e367b96443..dab48379dd`)

1. **`85a8f0109`**: *Add hook-latency benchmark harness for Claude Code and Codex*
   - Added Windows-safe `benchmark/hook-latency/run.ts` (1, 4, 8 sessions, 2.5 s cadence, `openBefore>=3`, `behindStop`, `RERAIL_TIMELINE`, T4 finding tracker).
2. **`64d5471fa`**: *Bound hook Stop waits to deliverable checks under one 50 ms budget*
   - Red: 8/8 new tests in `test/runtime/runtime/stop-budget.test.ts` and `rr-checkout-runs.test.ts` failed on `main`.
   - Green: 10/10 `rr-checkout-runs`, 7/7 `stop-budget`, 7/7 `stop-hook-gave-up`, 51/51 non-LFS runtime, 56/56 `code-rule-runtime-lifecycle`, 47/47 `preimages-and-listings`.
   - Mutants: 6/6 killed. Measured 8s Stop p95 `1,893.5 -> 733.6 ms` (CC), `1,884.6 -> 739.4 ms` (Codex).
3. **`69f5b4452`**: *Record late findings on pre-bash and turn-end setup hooks in harness*
   - Fixed harness classification so late steers on setup hooks are recorded as `later` instead of misreported as `lost`.
4. **`02bc864ab`**: *Use watched change notices on hook Stop walks instead of whole-folder scans*
   - Red: 3/3 new tests failed before fix (`session-notices.test.ts`, `stop-budget.test.ts`).
   - Green: 36/36 `session-notices`, 48/48 `worktree-walks-notices`, 8/8 `stop-budget`.
   - Mutants: 3/3 killed. Measured CC 4s Stop p95 `843.5 -> 243.9 ms`, Codex 8s Stop p95 `1,884.6 -> 499.4 ms`.
5. **`dab48379d`** (`round_start_sha`): *Split daemon, runtime, and SQLite modules out of hook startup bundles*
   - Red: 3/3 `hook-bundles.test.ts` startup tests failed before fix.
   - Green: 6/6 `hook-bundles`, 66/66 `hook-host`, 7/7 `hook-steer-receipt`, 11/11 `off-here`, 51/51 `codex-hook`, 2/2 `cursor-hook`.
   - Mutants: 4/4 killed. Static `claude-hook.js` `3,110.7 -> 1,213.9 KB`, warm spawn `136 -> 82.8 ms`.

### Commits Landed in This Round (`dab48379dd..d6ea3a2a5`)

6. **`4ae3c1125`**: *Drop Zod, Semver, Git, and undici from one-shot hook startup bundles*
   - Red: 3/3 `hook-bundles.test.ts` heavy-import assertions failed (`zod`, `semver`, `undici` in static graph).
   - Green: `hook-bundles`, `hook-presentation`, `hook-host`, `codex-hook`, `cursor-hook`, `npm run check`.
   - Mutants: 4/4 killed. Static `claude-hook.js` `1,213.9 -> 301.0 KB`; warm spawn `98.9 -> 53.0 ms`; CC 8s Stop `923.1 -> 650.9 ms`, `open>=3` `1,540.1 -> 1,032.4 ms`.
7. **`b18d9aa85`**: *Record one-shot hook steer receipts directly in SQLite without loading Drizzle*
   - Red: `steer-receipt-fast.test.ts` and `hook-bundles.test.ts` failed before fix.
   - Green: `steer-receipt-fast`, `hook-steer-receipt`, `hook-bundles`, `hook-host`, `npm run check`.
   - Mutants: 4/4 killed. CC 1s all hooks p95 `258.2 -> 136.3 ms`; 8s all hooks p95 `1,032.4 -> 787.6 ms`.
8. **`c8b060163`**: *Eliminate rule-catalog disk-stat storms and `.rerail` `takes()` regex storms*
   - Red: `rule-catalog-cache.test.ts` and `rr-rule-scope.test.ts` failed before fix.
   - Green: `rule-catalog-cache`, `rr-rule-scope`, `rr-checkout-runs`, `code-rule-runtime-lifecycle`, `npm run check`.
   - Mutants: 5/5 killed. CC 8s Stop `600.1 -> 476.8 ms`, `open>=3` `1,014.2 -> 790.4 ms`.
9. **`e9b527e8d`**: *Replace `node:http` and lazy-load `node:https`/`node:tls` in one-shot hook startup*
   - Red: `hook-bundles.test.ts` (`node:http`/`node:https`/`node:tls` statically imported) and `http-over-net.test.ts` failed before fix.
   - Green: `http-over-net` (3/3), `hook-bundles`, `hook-host`, `npm run check`.
   - Mutants: 5/5 killed. Warm spawn `53.0 -> 42.8 ms`; CC 1s p95 `133.7 -> 117.0 ms`; 8s Stop `476.8 -> 438.2 ms`.
10. **`8517c328e`**: *Watch installed pack directories in daemon and ignore event writes in signature scope*
    - Red: `rule-catalog-cache.test.ts` watch and second-writer tests failed before fix.
    - Green: `rule-catalog-cache`, `code-rule-runtime-lifecycle`, `npm run check`.
    - Mutants: 5/5 killed. Daemon `stat` CPU `12.2% -> 0.4%`; `POST /events` 8s p95 `761.9 -> 359.3 ms`; CC 8s Stop `438.2 -> 409.4 ms` (max `414.2 ms <= 500 ms`), `open>=3` `722.8 -> 505.8 ms`.
11. **`94508c8f3`**: *Pre-prepare hot SQLite statements and cache passive `/api/presentation` in daemon*
    - Red: `sqlite-prepared-hotpaths.test.ts` failed 4/4 before fix.
    - Green: `sqlite-prepared-hotpaths` (4/4), `audit-store` (11/11), `audit-control` (32/32), `npm run check`.
    - Mutants: 5/5 killed. Daemon `prepare` CPU `8.00% -> 3.07%`; `GET /api/presentation` 8s p95 `1.6 ms`; CC 8s Stop `409.4 -> 281.5 ms`, Codex 8s Stop `293.9 -> 192.3 ms`.
12. **`49fe42a60`**: *Extract lightweight hook daemon state and lazy-load cold hook paths*
    - Red: `hook-bundles.test.ts` failed 3/3 (8 heavy modules and 7 extra Node builtins in static graph).
    - Green: `hook-bundles` (9/9), `hook-daemon-state` (4/4), `hook-host` (66/66), `untaken-events`, `npm run check`.
    - Mutants: 5/5 killed. Static `claude-hook.js` `311.4 -> 147.8 KB`, static builtins `14 -> 7`; warm spawn `42.0 -> 36.6 ms`; CC 8s `open>=3` `618.9 -> 441.9 ms`.
13. **`052d595e4`**: *Cache daemon start-watch, `CheckoutCatalogs`, `PackageFactsReader`, and rule SHA-256*
    - Red: 4 new tests failed before fix (20 `RepositoryStartWatch` prepares, 7 `CheckoutCatalogs` queries, 5 `PackageFactsReader` constructs, 5 `ruleFileSha256` rehashes).
    - Green: `daemon-hotpath-caches` (2/2), `rr-rule-file-digests` (4/4), `source-type` (27/27), `repository-start` (26/26), `rr-rule-reads-queue` (5/5), `rr-local-checks` (5/5), `code-rule-runtime-lifecycle` (56/56), `rule-catalog-cache` (3/3), `stop-budget` (8/8), `npm run check`.
    - Mutants: 5/5 killed. Daemon idle `17.9% -> 31.9%`; `PackageFactsReader` 100 edits `504.6 -> 9.7 ms`; CC 8s Stop `281.5 -> 249.0 ms`, `open>=3` `441.9 -> 395.0 ms`; 1s p95 `106.4 -> 97.7 ms`.
14. **`da774a424`**: *Use built-in `node:sqlite` in standalone hook fast steer-receipt path*
    - Red: `hook-bundles.test.ts` failed 3/3 (`better-sqlite3` statically imported in receipt fast chunk).
    - Green: `hook-bundles` (9/9), `steer-receipt-fast` (6/6, including cross-process SQLite `SQLITE_BUSY` contention test), `hook-steer-receipt` (8/8), `npm run check`.
    - Mutants: 4/4 killed. Standalone receipt write `20.7 -> 1.2 ms`; Codex 1s p95 `102 -> 89.0 ms`, Codex 8s `open>=3` `585.7 -> 364.8 ms`.
15. **`6100ce63f`**: *Eliminate read-call bridge queueing, `/tmp` `mkdtemp` clock churn, and async ledger appends*
    - Red: 3/3 new tests failed (`preimages-and-listings.test.ts` read-only finish stalled, `filesystem-clock.test.ts` called `mkdtemp` 11x, `append-record-fastpath.test.ts` called `fs/promises.open` 5x).
    - Green: 48/48 `preimages-and-listings`, 1/1 `filesystem-clock`, 1/1 `append-record-fastpath`, 2/2 `ledger-paths`, 2/2 `session-records`, 8/8 `stop-budget`, 56/56 `code-rule-runtime-lifecycle`, `npm run check`.
    - Mutants: 5/5 killed. Daemon `call:Read` 8s p95 `310.9 -> 21.2 ms`, `result:Read` 8s p95 `181.2 -> 6.3 ms`, `turn-end` 8s p95 `132.2 -> 83.2 ms`; CC 8s `open>=3` `395.0 -> 202.7-232.3 ms`, Stop `249.0 -> 217.2-221.0 ms`; 1s p95 `97.7 -> 89.2-89.9 ms`.
16. **`d6ea3a2a5`**: *Drain deferred turn-end walks and steering checks at the session's next event*
    - Red: new `stop-budget.test.ts` test failed (`expected [] to have length 1` when `user-prompt` arrived immediately after Codex Stop).
    - Green: 9/9 `stop-budget`, 7/7 `stop-hook-gave-up`, 56/56 `code-rule-runtime-lifecycle`, `npm run check`.
    - Mutants: 3/3 killed. Codex 8s T4 `later=5-7 -> 0, lost=0` (6/6 T4 PASS even with `behindStop n=11` under load 7.39); Codex 8s `open>=3` `190.6 ms` PASS at load 5.52.

---

## Second-Writer Correctness Proof

Every cache and skipped-work optimization on this branch invalidates immediately when another process modifies files or SQLite outside hooks, matching a fresh full analysis:

1. **Watched Stop walks (`02bc864ab`)**: `test/engine/code-rule/worktree-walks/session-notices.test.ts` and `worktree-walks-notices.test.ts` (48/48 pass) verify that a file modified outside hooks is delivered through `TreeWatcher` notices on `preferNoticed: true` Stops and produces identical findings to a whole walk, falling back to a whole walk on missing notices, folder/ignore changes, or periodic full-walk intervals.
2. **Installed rule catalog stat & watch cache (`c8b060163`, `8517c328e`)**: `test/engine/catalog/rerail-rules/rule-catalog-cache.test.ts` verifies that editing or adding a `.rerail` rule file in an installed pack directory outside hooks invalidates the watched catalog immediately and returns the new rule set.
3. **`RepositoryStartWatch` cache (`052d595e4`)**: `test/runtime/daemon/daemon-hotpath-caches.test.ts` verifies that an external process starting or stopping a repository in SQLite advances `PRAGMA data_version` and state digest and flips `started()` immediately.
4. **`CheckoutCatalogs` memoization (`052d595e4`)**: `test/runtime/daemon/daemon-hotpath-caches.test.ts` verifies that an external edit to `.rerail/rules` or an external SQLite stop/rule change invalidates `#read` and `ruleConfigurationSignature` on the very next pass.
5. **`PersistentManifestFacts` / `PackageFactsReader` reuse (`052d595e4`)**: `test/engine/code-rule/ecma/source-type.test.ts` verifies that editing `package.json` (`"type": "module"` <-> `"commonjs"`) or creating a nested `src/package.json` outside hooks invalidates the cached manifest reader immediately via racy-clean (>2 s) stamps and ancestor directory `(dev, ino)` checks (and skips caching when `tsconfig.json`/`jsconfig.json` uses `"extends"`).
6. **`ruleFileSha256` cache (`052d595e4`)**: `test/engine/rr/rr-rule-file-digests.test.ts` verifies that rewriting a `.rerail` file with a same-length external edit invalidates the racy-clean (>2 s) stat cache and returns the new SHA-256 digest while preserving non-blocking FIFO rejection.
7. **Passive `/api/presentation` cache (`94508c8f3`)**: `test/runtime/daemon/sqlite-prepared-hotpaths.test.ts` verifies that external updates to `presentation_preferences` or repository start state invalidate `cachedPresentation` via `PRAGMA data_version` + state digest.
8. **Built-in `node:sqlite` steer receipt writer (`da774a424`)**: `test/runtime/daemon/steer-receipt-fast.test.ts` spawns an independent OS child process holding `BEGIN IMMEDIATE` on the SQLite database and verifies `openFastSteerReceiptWriter` observes `SQLITE_BUSY` cleanly and hands off to the daemon, while falling back to `better-sqlite3` whenever `better-sqlite3` is already loaded in `require.cache` (avoiding POSIX per-process `fcntl` lock blind spots in same-process callers).

---

## Scope Discipline: Refused Changes

- **`src/engine/rr/rr-run-slots.ts` and turns in `src/engine/rr/rr-checkout-session.ts`**: Untouched (belongs to maintainer of #1460).
- **`native/`**: Untouched (offline container lacks LFS/native rebuild prerequisites; `retireOutput` contract preserved).
- **`fix/incremental-corpus-and-slot-concurrency`**: Never adopted (known to lose findings on second-writer edits outside hooks).
- **Rule format, HTTP API schemas, stored SQLite/JSONL data schemas**: Untouched; all existing wire contracts and storage layouts remain unchanged.
- **`benchmark/hook-latency/run.ts`**: Unchanged since `69f5b4452`; remains Windows 11 compatible (no `/proc`, `ps`, or `SIGUSR2`).
