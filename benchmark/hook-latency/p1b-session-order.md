# Seat p1b-session-order: Hook Latency and Session Event Order Evidence

Branch: `neon-perf/p1b-session-order`
Baseline (`refs/lead1214/main`): `e367b96443cabe9fb2ef632e36ddc7989a4e42c7`
Round start (prior seat head on this branch): `e74e2fda9fca09e71b738fa12bfd0a6abfd4f05c`
Latest fix commit: `14a523b43dc79c7915277b27820e2b07bc1225dc`
Environment: Linux x64 container, 16 CPUs, Node v24.22.2, offline (no network, no Git LFS model download, prebuilt release addon in `native/rerail_engine.linux-x64-gnu.node` without `RrSession.prototype.retireOutput`).

Harness command (unchanged `benchmark/hook-latency/run.ts`):

```
node --import tsx benchmark/hook-latency/run.ts --host <claude-code|codex> --sessions 1,4,8 --turns 3 --mode <hook|socket>
```

## 1. Targets Table

All Linux measurements are from `benchmark/hook-latency/run.ts --sessions 1,4,8 --turns 3`. Two transports are reported:
- **Hook mode (`--mode hook`)**: spawns one cold Node process per hook (`dist/hosts/claude/claude-hook.js` or `dist/hosts/codex/codex-hook.js`), matching production Claude Code and Codex hooks.
- **Socket mode (`--mode socket`)**: posts directly over the engine Unix socket from one process, isolating daemon and engine work from per-hook Node process spawn cost.

Windows 11 and the 20-minute 8-session load pair are left `null` for the lead to run from this branch.

### Claude Code (Linux, 1/4/8 sessions x 3 turns)

| Target | Metric | At `main` (`e367b96443`) | At `round_start` (`e74e2fda9`) | At tip (`14a523b43`, calm load 2.6-3.6) | At tip (`14a523b43`, load 4.4 / 7.9) | Target | Met? |
|---|---|---|---|---|---|---|---|
| T1 (hook) | 8s Stop p95 / max | 3,137.3 ms / 3,539.5 ms | 2,255.8 ms / 2,436.8 ms | 472.8 ms / 473.2 ms | 458.4 ms / 463.2 ms (423.2 / 429.7 ms) | <= 150 ms p95, <= 500 ms max | Max met (<= 500 ms); p95 missed (spawn floor) |
| T2 (hook) | 8s `earlierOpen >= 3` p95 | 2,832.0 ms | 1,138.9 ms | 412.5 ms | 498.1 ms (492.0 ms) | <= 200 ms | Missed (spawn floor; 4s = 199.0 ms, 1s = 59.7 ms) |
| T3 (hook) | 1s all hooks p95 | 733.3 ms | 191.9 ms | 76.8 ms | 74.8 ms (94.6 ms at load 7.9) | <= 80 ms | **Met** (74.8 ms, 76.8 ms) |
| T4 (hook) | Findings delivered <= next event; second-writer parity | 39/39 sameTurn, 0 late, 0 missing; `matched=true` | 39/39 sameTurn, 0 late, 0 missing; `matched=true` | 39/39 sameTurn, 0 late, 0 missing; `matched=true` | 39/39 sameTurn, 0 late, 0 missing; `matched=true` | 0 late, 0 missing, `matched=true` | **Met** |
| T1 (socket) | 8s Stop p95 / max | 637.5 ms / 751.5 ms | 490.8 ms / 491.8 ms | 175.1 ms / 178.8 ms (163.7 / 167.3 ms at c13) | 192.5 ms / 193.4 ms | <= 150 ms p95, <= 500 ms max | Max met (<= 500 ms); p95 missed by 25.1 ms (`rr-child.js` fallback floor) |
| T2 (socket) | 8s `earlierOpen >= 3` p95 | 1,228.7 ms | 696.6 ms | **167.5 ms** | **178.2 ms** | <= 200 ms | **Met** |
| T3 (socket) | 1s all hooks p95 | 87.2 ms | 126.2 ms | **52.0 ms** | **61.2 ms** | <= 80 ms | **Met** |
| T4 (socket) | Findings delivered <= next event; second-writer parity | 39/39 sameTurn, 0 late, 0 missing; `matched=true` | 39/39 sameTurn, 0 late, 0 missing; `matched=true` | 39/39 sameTurn, 0 late, 0 missing; `matched=true` | 39/39 sameTurn, 0 late, 0 missing; `matched=true` | 0 late, 0 missing, `matched=true` | **Met** |

### Codex (Linux, 1/4/8 sessions x 3 turns, at tip `14a523b43`)

| Target | Metric | Hook mode (load 7.4) | Socket mode (load 4.5) | Target | Met? |
|---|---|---|---|---|---|
| T1 | 8s Stop p95 / max | 226.2 ms / 236.4 ms | 357.5 ms / 360.0 ms | <= 150 ms p95, <= 500 ms max | Max met; p95 missed (`Bash` edit forces full post-command check + `rr-child.js` fallback) |
| T2 | 8s `earlierOpen >= 3` p95 | 449.3 ms | **106.9 ms** | <= 200 ms | Socket **Met**; hook missed (spawn floor) |
| T3 | 1s all hooks p95 | 98.9 ms (load 7.4; 1s Stop 74.7 ms) | 94.9 ms (3.3 ms p50; `SessionStart` is 2nd slowest of 34 hooks) | <= 80 ms | Missed on 34-hook sample (`SessionStart` = 94.9 ms) |
| T4 | Findings + second-writer parity | 39/39 sameTurn, 0 late, 0 missing; `matched=true` | 39/39 sameTurn, 0 late, 0 missing; `matched=true` | 0 late, 0 missing, `matched=true` | **Met** |

### Windows 11 (pending lead run)

| Target | System | Baseline | With fixes | Target | Met |
|---|---|---|---|---|---|
| T1 | Windows 11 | null | null | 150 ms p95, 500 ms slowest | null |
| T2 | Windows 11 | null | null | 200 ms p95 | null |
| T3 | Windows 11 | null | null | 80 ms p95 | null |
| T4 | Windows 11 | null | null | 0 late, 0 missing | null |

## 2. Per-Hook Breakdown

### 2.1 Claude Code, Hook Mode: `main` (`e367b96443`) vs Tip (`14a523b43`, calm load 2.59)

| Sessions | Hook Kind | n | `main` p50 / p95 / max (ms) | Tip p50 / p95 / max (ms) | Speedup (p95) |
|---|---|---|---|---|---|
| 1 | All hooks | 44 | 410.9 / 733.3 / 813.2 | 53.0 / 76.8 / 159.9 | 9.5x |
| 1 | `SessionStart` | 1 | 503.9 / 503.9 / 503.9 | 159.9 / 159.9 / 159.9 | 3.2x |
| 1 | `UserPromptSubmit` | 4 | 366.5 / 399.6 / 399.6 | 52.2 / 56.6 / 56.6 | 7.1x |
| 1 | `PreToolUse` | 22 | 418.7 / 724.0 / 749.8 | 52.0 / 67.4 / 76.8 | 10.7x |
| 1 | `PostToolUse` | 13 | 410.9 / 813.2 / 813.2 | 53.3 / 94.3 / 94.3 | 8.6x |
| 1 | `Stop` | 3 | 541.3 / 733.3 / 733.3 | 49.9 / 55.9 / 55.9 | 13.1x |
| 1 | `SessionEnd` | 1 | 558.2 / 558.2 / 558.2 | 53.1 / 53.1 / 53.1 | 10.5x |
| 1 | `earlierOpen >= 3` | 10 | 724.0 p95 (n=12) | 50.6 / 59.7 / 59.7 | 12.1x |
| 4 | All hooks | 176 | 819.8 / 2,123.1 / 2,331.9 | 123.4 / 227.0 / 326.4 | 9.4x |
| 4 | `SessionStart` | 4 | 777.7 / 1,000.3 / 1,000.3 | 203.7 / 205.0 / 205.0 | 4.9x |
| 4 | `UserPromptSubmit` | 16 | 744.5 / 1,043.3 / 1,043.3 | 53.4 / 70.9 / 70.9 | 14.7x |
| 4 | `PreToolUse` | 88 | 923.9 / 2,151.2 / 2,281.2 | 147.4 / 205.6 / 221.4 | 10.5x |
| 4 | `PostToolUse` | 52 | 673.3 / 1,624.6 / 2,331.9 | 94.9 / 243.3 / 326.4 | 6.7x |
| 4 | `Stop` | 12 | 859.3 / 2,155.5 / 2,155.5 | 208.3 / 259.5 / 259.5 | 8.3x |
| 4 | `SessionEnd` | 4 | 282.4 / 341.9 / 341.9 | 62.7 / 67.5 / 67.5 | 5.1x |
| 4 | `earlierOpen >= 3` | 49 | 2,151.2 p95 (n=57) | 104.2 / 199.0 / 211.2 | 10.8x |
| 8 | All hooks | 352 | 1,311.4 / 2,817.2 / 3,539.5 | 244.3 / 492.5 / 621.8 | 5.7x |
| 8 | `SessionStart` | 8 | 613.1 / 753.8 / 753.8 | 311.1 / 334.8 / 334.8 | 2.3x |
| 8 | `UserPromptSubmit` | 32 | 591.0 / 3,009.1 / 3,398.0 | 76.3 / 127.9 / 131.1 | 23.5x |
| 8 | `PreToolUse` | 176 | 1,599.5 / 2,807.8 / 3,420.2 | 281.8 / 412.5 / 470.5 | 6.8x |
| 8 | `PostToolUse` | 104 | 1,030.3 / 2,307.0 / 2,951.9 | 222.7 / 560.7 / 621.8 | 4.1x |
| 8 | `Stop` | 24 | 2,128.3 / 3,137.3 / 3,539.5 | 369.9 / 472.8 / 473.2 | 6.6x |
| 8 | `SessionEnd` | 8 | 335.9 / 467.8 / 467.8 | 98.3 / 114.1 / 114.1 | 4.1x |
| 8 | `earlierOpen >= 3` | 115 | 2,832.0 p95 (n=93) | 240.5 / 412.5 / 470.5 | 6.9x |

### 2.2 Claude Code, Socket Mode: `main` (`e367b96443`) vs Tip (`14a523b43`, calm load 3.62)

| Sessions | Hook Kind | n | `main` p50 / p95 / max (ms) | Tip p50 / p95 / max (ms) | Speedup (p95) |
|---|---|---|---|---|---|
| 1 | All hooks | 44 | 31.3 / 87.2 / 141.2 | 3.4 / 52.0 / 100.4 | 1.7x |
| 1 | `SessionStart` | 1 | 141.2 / 141.2 / 141.2 | 100.4 / 100.4 / 100.4 | 1.4x |
| 1 | `UserPromptSubmit` | 4 | 7.7 / 13.1 / 13.1 | 3.3 / 4.5 / 4.5 | 2.9x |
| 1 | `PreToolUse` | 22 | 37.3 / 87.2 / 110.7 | 3.1 / 32.1 / 33.5 | 2.7x |
| 1 | `PostToolUse` | 13 | 34.8 / 77.4 / 77.4 | 3.3 / 52.0 / 52.0 | 1.5x |
| 1 | `Stop` | 3 | 24.7 / 71.4 / 71.4 | 5.7 / 72.5 / 72.5 | 1.0x |
| 1 | `SessionEnd` | 1 | 14.6 / 14.6 / 14.6 | 6.7 / 6.7 / 6.7 | 2.2x |
| 1 | `earlierOpen >= 3` | 3 | 110.7 p95 (n=4) | 18.2 / 25.2 / 25.2 | 4.4x |
| 4 | All hooks | 176 | 159.6 / 380.4 / 493.2 | 15.9 / 132.7 / 148.6 | 2.9x |
| 4 | `SessionStart` | 4 | 322.9 / 324.1 / 324.1 | 147.8 / 148.6 / 148.6 | 2.2x |
| 4 | `UserPromptSubmit` | 16 | 29.4 / 112.0 / 112.0 | 5.3 / 8.4 / 8.4 | 13.3x |
| 4 | `PreToolUse` | 88 | 227.0 / 437.5 / 493.2 | 17.0 / 94.6 / 96.5 | 4.6x |
| 4 | `PostToolUse` | 52 | 109.8 / 295.9 / 312.7 | 17.8 / 131.3 / 134.6 | 2.3x |
| 4 | `Stop` | 12 | 121.2 / 229.7 / 229.7 | 12.1 / 142.8 / 142.8 | 1.6x |
| 4 | `SessionEnd` | 4 | 40.2 / 40.4 / 40.4 | 13.0 / 13.8 / 13.8 | 2.9x |
| 4 | `earlierOpen >= 3` | 37 | 486.4 p95 (n=24) | 32.5 / 95.4 / 96.5 | 5.1x |
| 8 | All hooks | 352 | 443.6 / 1,073.5 / 1,250.1 | 62.9 / 175.1 / 280.9 | 6.1x |
| 8 | `SessionStart` | 8 | 508.8 / 582.4 / 582.4 | 255.1 / 280.9 / 280.9 | 2.1x |
| 8 | `UserPromptSubmit` | 32 | 216.9 / 507.7 / 532.9 | 9.2 / 54.2 / 56.3 | 9.4x |
| 8 | `PreToolUse` | 176 | 608.7 / 1,185.6 / 1,250.1 | 66.4 / 156.5 / 172.3 | 7.6x |
| 8 | `PostToolUse` | 104 | 317.5 / 671.4 / 827.2 | 63.5 / 205.3 / 208.2 | 3.3x |
| 8 | `Stop` | 24 | 451.6 / 637.5 / 751.5 | 82.1 / 175.1 / 178.8 | 3.6x |
| 8 | `SessionEnd` | 8 | 162.5 / 189.1 / 189.1 | 38.3 / 42.4 / 42.4 | 4.5x |
| 8 | `earlierOpen >= 3` | 105 | 1,228.7 p95 (n=64) | 73.3 / 167.5 / 172.3 | 7.3x |

### 2.3 Codex, Hook Mode and Socket Mode at Tip (`14a523b43`)

| Sessions | Hook Kind | n | Hook p50 / p95 / max (ms) | Socket p50 / p95 / max (ms) |
|---|---|---|---|---|
| 1 | All hooks | 34 | 56.3 / 98.9 / 154.2 | 3.3 / 94.9 / 112.4 |
| 1 | `SessionStart` | 1 | 154.2 / 154.2 / 154.2 | 94.9 / 94.9 / 94.9 |
| 1 | `UserPromptSubmit` | 4 | 51.3 / 56.3 / 56.3 | 3.5 / 5.1 / 5.1 |
| 1 | `PreToolUse` | 13 | 57.6 / 83.4 / 83.4 | 3.4 / 9.9 / 9.9 |
| 1 | `PostToolUse` | 13 | 52.6 / 98.9 / 98.9 | 1.9 / 5.4 / 5.4 |
| 1 | `Stop` | 3 | 74.2 / 74.7 / 74.7 | 32.2 / 112.4 / 112.4 |
| 4 | All hooks | 136 | 105.8 / 334.7 / 555.9 | 6.3 / 146.8 / 208.1 |
| 4 | `Stop` | 12 | 92.8 / 116.9 / 116.9 | 91.8 / 208.1 / 208.1 |
| 4 | `earlierOpen >= 3` | 46 (hook) / 4 (socket) | 133.9 / 252.0 / 261.1 | 59.1 / 60.3 / 60.3 |
| 8 | All hooks | 272 | 196.2 / 589.8 / 984.7 | 22.5 / 214.9 / 360.0 |
| 8 | `SessionStart` | 8 | 308.7 / 320.2 / 320.2 | 221.5 / 247.2 / 247.2 |
| 8 | `UserPromptSubmit` | 32 | 61.9 / 128.1 / 144.5 | 4.5 / 83.4 / 87.9 |
| 8 | `PreToolUse` | 104 | 298.8 / 449.3 / 506.7 | 19.4 / 104.8 / 106.9 |
| 8 | `PostToolUse` | 104 | 189.8 / 888.2 / 984.7 | 21.9 / 84.0 / 85.0 |
| 8 | `Stop` | 24 | 126.4 / 226.2 / 236.4 | 150.9 / 357.5 / 360.0 |
| 8 | `earlierOpen >= 3` | 95 (hook) / 8 (socket) | 196.2 / 449.3 / 506.7 | 105.1 / 106.9 / 106.9 |

## 3. Root Causes and Measured Costs

Each root cause was located by profiling and eliminated in its own commit:

1. **Bloated hook startup graph and duplicate TCP connections** (`src/runtime/daemon/daemon-read.ts`, `src/runtime/daemon/event-wire.ts`, `src/runtime/daemon/daemon-https.ts`, `src/harness/hook-host.ts`): static imports pulled Zod v4, semver, `git.ts`, `worker_threads`, native addon bindings, `windows-acl.ts`, `untaken-events.ts`, `secret-scrub.ts`, and `node:https`/`node:tls` into a 695 KB startup graph (+62 ms parse/load per spawned hook), and `/api/presentation` + `/healthz` opened two loopback TCP connections. Fixed in `e1111d118` (Claude bundle 694.6 KB -> 96.8 KB static graph / 38.7 KB entry; cold startup 81.8 ms -> 34.4 ms).
2. **`node:http` cold-load in hook transports** (`src/runtime/daemon/net-http.ts:49`, `src/runtime/daemon/daemon-read.ts:22`, `src/runtime/daemon/engine-client.ts:16`, `src/runtime/daemon/engine-proof.ts:7`): top-level `process.getBuiltinModule("node:http")` added 22.7 ms to every spawned Node 24.22.2 hook process (39.5 ms for `node:http` vs 17.3 ms for `node:net`). Replacing plain-HTTP/Unix/named-pipe client paths with a small `node:net` HTTP/1.1 client and keep-alive pool (`NetHttpPool`) dropped hook-mode T3 from 93.9 ms to 74.8-76.8 ms (met <= 80 ms). Fixed in `14a523b43`.
3. **Edit-tool audits held the per-session serialization lane** (`src/engine/code-rule/code-rule-bridge.ts:3638`, `src/runtime/runtime.ts`): `CodeRuleBridge.beginFinish` awaited `#enqueue(() => #finishEdit(...))` inside the session lane for edit tools and unchecked `Read` calls alike, blocking concurrent `PreToolUse(Read)` and `PostToolUse(Read)` behind `PostToolUse(Write)`'s `auditGeneratedEdits`. Splitting Phase 1 (capture edited text and mark handed inside the lane) from Phase 2 (`complete: () => work` outside `SessionLanes` and `#ingestLanes`) let parallel `Read` hooks answer immediately while keeping edit order and reserved steers intact. Fixed in `1039aed4c`.
4. **Unwatched initial baseline walks and forced full tree walks on `Stop`** (`src/engine/code-rule/code-rule-bridge.ts:4423,4734,6240`, `src/engine/code-rule/worktree-notices.ts:887`):
   - `SessionNotices` was attached only after baseline discovery finished, and on Linux inotify watches were added after Pass 1 read subdirectories, forcing `passAfterBaseline` (Pass 2) to re-list and re-walk all 200 files a second time.
   - `checkpoint("turn")` forced a full folder walk at every `Stop` even when `SessionNotices` was active and no shell command had run.
   - Watching folders before listing (`followBeforeRead`), batching sibling `TreeWatch.watch` calls per tree depth (`pendingWatchFolders`), and draining `TreeWatch` notices on watched `Stop` without shell commands cut directory listings in half (10 -> 5 on initial pass, 5 -> 0 on watched `Stop`) while preserving external second-writer detection. Fixed in `a9589d444`, `6cca8c042`, `2a497733f`.
5. **Redundant baseline reads, SHA-256 hashing, `git status` spawns, and N-API gitignore calls across peer worktrees** (`src/engine/code-rule/attribution/git-index-digests.ts:288`, `src/engine/code-rule/worktree-walks.ts`, `src/engine/native/git-ignore-answers.ts`, `src/engine/code-rule/code-rule-enforcer.ts:984`): 8 concurrent peer worktrees of the same repository each read, `lstat`'d twice, SHA-256 hashed, N-API gitignore-checked, and ran `git status` on the same 602 committed files. Parsing and SHA-1-checksum-verifying v2/v3 `.git/index` (with racy-git and `config.worktree` guards) shares content digests across peer worktrees keyed by `(commonDir, oidHex, size)` with in-flight coalescing, skips `gitModifiedOrUntrackedPaths` when all `firstSeen` files are `cleanInIndex`, answers tracked-path ignore queries in JS without crossing N-API, and caches `CodeRuleEnforcer.#readsPath` per catalog version digest. Fixed in `2498f2e59`.
6. **Baseline walk saturation of the libuv threadpool during foreground hook bursts** (`src/engine/code-rule/code-rule-bridge.ts:128`): 8 simultaneous baseline walks ran up to 128 concurrent `lstat`/read operations on the 4-thread libuv pool, starving foreground hook events. Capping daemon-wide baseline walks (64 global, 16/walk) and throttling to 8/walk during live `call`/`result` foreground events via `withForegroundEventPriority` (restoring 16/walk when `Stop` awaits discovery) dropped socket T2 from 324.0 ms to 143.5-167.5 ms. Fixed in `2a497733f` and tuned in `2498f2e59`.
7. **Repeated rule catalog `statSync` / `openSync` / SHA-256 and WAL-triggered watch invalidation** (`src/engine/catalog/rule-catalog.ts:687,767`, `src/engine/rr/rr-rule-reads.ts:101`): `loadRuleCatalog` ran 17-23 `statSync` calls per event, home-root watches were invalidated by `rerail.sqlite-wal` writes (162 ms of synchronous `statSync` CPU across 8 sessions), and `unchangedRules` ran `openSync` + `readFileSync` + SHA-256 on all 17 `.rerail` files per edit. Watching `packs/` and `.rerail` folders with filtered home-root notices, sticky dirty flags, and watched digest lookup reduced clean hits to 0 `statSync` and 0 `openSync` calls. Fixed in `9d6b969a9`, `17bce6ce8`, `a8bfc41cd`.
8. **Hot SQLite statement preparation, Drizzle compilation, and `PackageFactsReader` churn** (`src/runtime/repository-start.ts:330`, `src/engine/audit/audit-control.ts:833`, `src/api/stores.ts:228`, `src/engine/audit/audit-store.ts`, `src/runtime/session-store.ts`, `src/engine/storage/migrations.ts`, `src/engine/code-rule/code-rule-enforcer.ts`): every event invalidated `RepositoryStartWatch` on unrelated `PRAGMA data_version` bumps (4 Drizzle queries/event), prepared 7 statements for `/api/presentation`, prepared Drizzle SQL on every audit/session insert and empty queue claim (~65 ms), scanned `sqlite_master` on `openRerailDatabase` (~37 ms), and rebuilt `PackageFactsReader` on every edit (~5.2 ms/edit). Caching prepared statements via `WeakMap`, validating cached start/presentation state against table-version queries, reading `PRAGMA user_version` directly, and reusing `PackageFactsReader` across single-file edits cut socket 8s p50 from 73.3 ms to 50.0 ms. Fixed in `9d6b969a9` and `7cf07e616`.
9. **Repeated `git` subprocess spawns on `SessionStart` and exclude/config lookup** (`src/engine/git.ts:1627`, `src/engine/catalog/checkouts/kept-remote.ts:177`, `src/engine/catalog/repository-registry.ts`): `GIT_CONFIG_GLOBAL=/dev/null` bypassed config caching, automatic `recordCheckout` ran remote lookups when no remote-keyed repository existed in SQLite, and `gitConfigFiles` + `gitExcludeFiles` spawned 6 `git` processes per session (48 spawns across 8 sessions, 45.5 ms synchronous CPU). Caching null-device configs, gating empty automatic remote lookups, and resolving `.git` layout and default exclude files directly via `readSmallNoFollow` cut `startedByEngine` CPU from 58.5 ms to 18.3 ms. Fixed in `17bce6ce8`, `6cca8c042`, `2a497733f`.
10. **Doomed `rr-child.js --session` spawns when native addon lacks `retireOutput`** (`src/engine/rr/rr-session.ts:62`, `src/engine/rr/rr-local-pool.ts`): every edit check and warmup spawned a resident child that loaded the addon and immediately exited code 1 (161 ms daemon CPU across 8 sessions). Checking `RrSession.prototype.retireOutput` once in `residentSessionUnsupported()` eliminated all doomed spawns while leaving `rr-child.ts` and addons with `retireOutput` untouched. Fixed in `e3e10bfd7`.
11. **Hook-side redundant `/healthz` GET, repeated `daemon.json` reads, and heavy steer-receipt writes** (`src/runtime/daemon/daemon-read.ts:70`, `src/runtime/daemon/steer-receipt-fast.ts:123`, `src/harness/hook-host.ts:51`): each hook read `daemon.json` 4 times, sent a redundant `GET /healthz` after `GET /api/presentation` had already authenticated the daemon's capability token, and on steered hooks loaded `session-store.js` (Drizzle + Zod + Git) and `better-sqlite3` native dlopen (~10.5 ms). Caching `daemon.json` and authenticated daemon identity per hook invocation, and writing steer receipts directly via Node 24 built-in `node:sqlite` `DatabaseSync` (~1.3 ms), dropped 1s hook p95 from 180.6 ms to 81.8 ms (before Commit 15). Fixed in `ec484eded`, `d6f7220e5`, `85687ab78`.
12. **Sequential `lstat` loops in `ledgerFolder`** (`src/engine/storage/ledger-paths.ts:52`): `ledgerFolder` checked ancestor directories one by one instead of in parallel. Parallelizing existing-directory `lstat` checks with `Promise.all` (preserving top-down symlink/non-directory refusal order) cut serial FS round-trips from 3 to 1. Fixed in `2a497733f`.

## 4. Commit Ledger (Red, Green, Mutants, Benchmark Deltas)

Prior seat commits already on `neon-perf/p1b-session-order` between `baseline_sha` (`e367b96443`) and `round_start_sha` (`e74e2fda9`):
- `7c21099b7`: Add hook-latency benchmark harness for 1, 4 and 8 sessions.
- `c34a01a3f`: Release session lanes during async waits and skip edit waits for unchecked results.
- `07598960c`: Slim hook startup bundles, avoid undici cold-load, and reuse arrival pipe proof.
- `e74e2fda9`: Cut daemon per-event catalog, start-watch, and filesystem clock work.

Commits added in this round (`e74e2fda9..14a523b43`):

| # | Commit | Summary | Red (before fix) | Green (with fix) | Mutants Killed | Benchmark Delta (Claude Code) |
|---|---|---|---|---|---|---|
| 1 | `e1111d118` | Drop Zod, lifecycle, and cold builtins from hook startup and reuse HTTP connections | `hook-bundles.test.ts` 4/7 failed: 695 KB static graph > 150 KB; loaded `tls`, `https`, `worker_threads`; 2 TCP connections | `hook-bundles.test.ts` 7/7 passed: 96.8 KB static graph, 0 forbidden builtins, 1 keep-alive connection | 3/3: `agent:false` (2 vs 1 conn), static `node:https` (loaded `tls`,`https`), `predatesProof=false` (6/6 failed) | Hook 8s Stop p95 `2,255.8 -> 818.5 ms`, T2 `1,138.9 -> 780.4 ms`, cold start `81.8 -> 34.4 ms` |
| 2 | `9d6b969a9` | Watch rule catalog `.rerail` folders and cache daemon SQLite hot reads | `event-refresh-cost.test.ts`: 17 catalog `statSync`s; 20 start-watch, 15 audit-control, 35 presentation prepares | 0 `statSync`s; 0 prepares across all 4 checks | 4/4: disable watch hit (17), disable `tablesVersion` (20), disable `hasQueuedRequest` (10), bypass `repositoryPresentation` (35) | Socket 8s Stop p95 `490.8 -> 231.3 ms`, T2 `696.6 -> 483.8 ms`; Hook 8s Stop `818.5 -> 722.0 ms` |
| 3 | `1039aed4c` | Release session lane before edit-tool audits run in `beginFinish` | `session-event-order.test.ts`: concurrent `Read` during blocked `Edit` audit returned `"blocked"` | Both direct and `EngineService` tests answered immediately; 383 bridge tests green | 2/2: inline `await work` (`"blocked"`), queuing `pending === undefined` (`"blocked"`) | Socket T3 `113.7 -> 64.4 ms` (met); Hook 8s Stop `722.0 -> 589.4 ms`, T2 `803.8 -> 696.3 ms` |
| 4 | `a9589d444` | Attach session folder watch before baseline walk and use noticed passes on watched Stop without commands | `session-notices.test.ts`: 0 folders watched during initial discovery; 5 folders listed on watched `Stop` | 5/5 watched immediately; 0 folders listed on watched `Stop` (still audits external second-writer edit) | 2/2: remove early attach (`Set{}`), force whole on turn (5 folders listed) | Socket 8s Stop p50 `163.6 -> 70.0 ms`; Hook 8s Stop p95 `589.4 -> 528.7 ms` |
| 5 | `ec484eded` | Write steer receipts directly in SQLite and cache `daemon.json` per hook | `hook-steer-receipt.test.ts`: 6 `sqlite_master`/checkout prepares; `hook-bundles.test.ts`: 4 `daemon.json` reads | 0 extra prepares (<= 2 total); 1 `daemon.json` read per hook | 2/2: bypass direct write (6 prepares), disable cache (3 reads) | Hook T3 `180.6 -> 125.5 ms`, 8s Stop `528.7 -> 480.2 ms` (max `487.3 ms`), T2 `696.3 -> 629.8 ms` |
| 6 | `e3e10bfd7` | Short-circuit resident `.rerail` sessions when native build lacks `retireOutput` | `rr-local-pool.test.ts`: 4 doomed `startSessionChild` spawns (480 ms) | 0 spawns (5 ms); 64/64 `rr` tests pass | 2/2: disable `RrSession` guard (1 spawn), disable `RrLocalPool` guard (calls `startPool`) | Socket T3 `126.9 -> 53.6 ms`, T1 `401.4 -> 265.8 ms`, T2 `643.4 -> 366.5 ms`; Hook T3 `125.5 -> 89.8 ms` |
| 7 | `7cf07e616` | Cache hot SQLite write prepares and reuse `PackageFactsReader` across edits | `event-refresh-cost.test.ts`: 30 audit/session prepares, 5 `schemaStamp` prepares; `source-type.test.ts`: 4 `PackageFactsReader` builds | 0 hot write prepares, 0 `schemaStamp` prepares, 1 `PackageFactsReader` build (refreshes to 2 on `package.json` edit) | 4/4: disable audit cache (160), disable session cache (20), re-enable `sqlite_master` scan (2), disable `PackageFactsReader` reuse (4) | Socket 8s Stop p95 `265.8 -> 228.3 ms`, T2 `366.5 -> 278.5 ms`, T3 `53.6 -> 51.3 ms`; Hook T3 `89.8 -> 86.1 ms` |
| 8 | `d6f7220e5` | Skip redundant hook `/healthz` probe after `/api/presentation` authenticates the daemon | `hook-bundles.test.ts`: 2 `/healthz` requests after authenticated `/api/presentation` | 0 `/healthz` requests; `hook-bundles` 9/9, `hook-host` 66/66 pass | 1/1: remove `noteAuthenticatedDaemon` (2 `/healthz` requests) | Hook T3 `86.1 -> 81.8 ms`, T1 `484.3 -> 453.6 ms`, T2 `638.8 -> 507.3 ms` |
| 9 | `17bce6ce8` | Cache null-device git config reads, skip empty automatic remote lookups, and zero-stat watched catalogs | `kept-remote.test.ts`: 1 git spawn under `/dev/null` and 1 on automatic `recordCheckout`; `event-refresh-cost.test.ts`: 6 catalog `statSync`s | 0 git spawns; 0 `statSync` and 0 `readdirSync` calls | 4/4: `isNullDevice` (1 ask), `remoteRepositoryCreated` (1 ask), `adoptRemoteOnce` (1 ask), bypass `watchedCatalogUnchanged` (23 `statSync`s) | Socket 8s `SessionStart` p50 `338 -> 258.8 ms` (-79 ms); Hook 8s `SessionStart` p50 `300.2 ms` |
| 10 | `a8bfc41cd` | Ignore non-catalog home notices in watched catalogs and reuse watched `.rerail` digests | `event-refresh-cost.test.ts`: `packs/` unwatched, WAL notice invalidated watch; `rr-rule-file-digests.test.ts`: 17 `openSync`s in `unchangedRules` | `packs/` watched, 0 `statSync`s on WAL notices, 0 `openSync`s in `unchangedRules` (edits still detected immediately) | 3/3: disable home notice filter (23 `statSync`s), disable sticky dirty flag, disable watched digest lookup (17 `openSync`s) | Socket T3 `77.7 -> 66.0 ms`, T1 `257.8 -> 244.6 ms`; daemon `statSync` CPU `169.5 -> <16 ms` |
| 11 | `6cca8c042` | Watch Linux session folders before listing during initial discovery and resolve git exclude/config files directly | `session-notices.test.ts`: 10 listings on 5-folder initial pass + Pass 2; `git.test.ts`: 6 git spawns for config/excludes | 5 listings (mid-Pass-1 edit still caught); 0 git spawns (falls back when `core.excludesFile` set) | 3/3: disable `followBeforeRead` (10 listings), bypass `directGitLayout` (2 spawns), bypass `excludesFileDefinitelyUnset` (2 spawns) | Socket T1 `244.6 -> 102.1 ms` (103.1 ms max), T3 `66.0 -> 41.5 ms`; `startedByEngine` CPU `58.5 -> 18.3 ms` |
| 12 | `2a497733f` | Batch Linux watch-before-read, cap baseline walk concurrency, and parallelize ledger `lstat`s | `session-notices.test.ts`: 9 watch calls vs <= 5; peak 50 concurrent `lstat`s vs <= 32 and 32 vs <= 8 foreground; `ledger-paths.test.ts`: concurrency 1 vs 3 | <= 5 watch calls, <= 32 global / <= 8 foreground `lstat`s, concurrency 3 in `ledgerFolder`, 0 extra `lstat`s in `directGitLayout` | 5/5: unbatch watches (9), drop cap (50), drop foreground throttle (32), sequential `ledgerFolder` (1), `lstat` in `directGitLayout` (`unreadable-walks` 4 vs 5) | Socket 8s all p95 `295.3 -> 185.5 ms`, T2 `324.0 -> 143.5 ms` (met <= 200 ms) |
| 13 | `2498f2e59` | Reuse Git-index blob digests and tracked-path ignore checks across peer worktrees | `git-index-digests.test.ts`: 40 `WalkReadBuffers.lend` reads across 2 concurrent 20-file peer worktrees vs <= 21 | <= 21 reads; 0 `git status` spawns on clean worktree; 0 N-API matcher calls on tracked paths; 74/74 across 4 suites | 7/7: disable cache (40 reads), drop racy guard, drop SHA-1 checksum check, drop `config.worktree` guard, drop `cleanInIndex` skip, drop checksum check in `GitIgnoreLook`, drop tracked fast path (4 calls) | Socket T1 `350.1 -> 163.7 ms` (167.3 ms max; 79.7 ms unthrottled), T2 `188.4 ms` (met), T3 `42.9 ms` (met) |
| 14 | `85687ab78` | Use built-in `node:sqlite` for direct steer receipts on Node 24+ | `hook-steer-receipt.test.ts`: 2 `better-sqlite3` `Database.prototype.prepare` calls vs 0 on Node 24+ | 0 `better-sqlite3` prepares; receipt row and `payload_v8` match `SqliteSessionReader`; cold receipt ~1.3 ms vs ~10.5 ms | 2/2: disable `supportsBuiltinSqlite()` (2 prepares), drop `existsSync` guard (creates missing DB file) | Hook T1 8s Stop `470.0 ms p95 / 471.7 ms max` (max met <= 500 ms), T2 `474.5 ms` |
| 15 | `14a523b43` | Replace `node:http` with a `node:net` HTTP/1.1 client in hook transports | `hook-bundles.test.ts`: `forbiddenLoaded` returned `['NativeModule http']`; cold `claude-hook.js` 47.3 ms; Hook T3 93.9 ms | `hook-bundles` 10/10 (`forbiddenLoaded = []`, 1 keep-alive TCP conn, 2 Unix socket conns across proof+/events+/receipts); `engine-service-socket` 35/35; cold start 36.9 ms | 3/3: load `node:http` in `daemon-read.ts` (`['NativeModule http']`), load `node:http` in `engine-client.ts`, disable `NetHttpPool.take` (2 vs 1 and 3 vs 2 conns) | Hook T3 `93.9 -> 74.8 ms` (76.8 ms calm, **met <= 80 ms**), 1s Stop `62.6 -> 55.9 ms`, 8s Stop `458.4 / 463.2 ms` (472.8 / 473.2 calm), T2 `412.5 ms` calm |

## 5. Measured Floor Proofs for Missed Targets

### 5.1 Hook Mode T1 p95 (8s Stop <= 150 ms) and T2 (8s `earlierOpen >= 3` <= 200 ms)

Both targets hit a hard **OS + V8 multi-process spawn floor** on this 16-CPU container. In 8-session Claude Code mode (`benchmark/hook-latency/run.ts:731-827`), each turn launches waves of 32 simultaneous hook processes (8 sessions x [1 `PostToolUse(Write)` + 3 `PreToolUse(Read)`] or 8 sessions x [1 `Stop` + 3 subagent `PreToolUse(Read)`]), plus up to 8 `rr-child.js` subprocesses on the fallback path (up to 40 concurrent Node processes competing for 16 CPUs).

Measured concurrently on this 16-CPU container with a **0-ms in-memory mock daemon** (instant HTTP `/api/presentation` + instant Unix socket `/events`, zero SQLite, zero rule evaluation, zero disk walks):

| Workload (16 CPUs) | Concurrent processes (`n`) | p50 (ms) | p95 (ms) | max (ms) |
|---|---:|---:|---:|---:|
| Bare `node -e ""` | 1 | 18.0 | 21.1 | 21.1 |
| `claude-hook.js` (`Unknown` no-op, zero network) | 1 | 38.7 | 42.6 | 42.6 |
| `claude-hook.js` -> 0-ms mock daemon | 1 | 47.0 | 49.0 | 49.0 |
| Bare `node -e ""` | 8 | 23.2 | 25.8 | 26.9 |
| `claude-hook.js` (`Unknown` no-op, zero network) | 8 | 52.9 | 55.4 | 55.7 |
| `claude-hook.js` -> 0-ms mock daemon | 8 | 61.8 | 66.6 | 66.9 |
| Bare `node -e ""` | 24 | 38.7 | 52.0 | 53.8 |
| `claude-hook.js` (`Unknown` no-op, zero network) | 24 | 120.9 | 158.5 | 162.4 |
| `claude-hook.js` -> 0-ms mock daemon | 24 | 166.6 | 192.3 | 197.3 |
| Bare `node -e ""` | 32 | 41.5 | 77.7 | 84.2 |
| `claude-hook.js` (`Unknown` no-op, zero network) | 32 | 144.0 | **216.0** | **234.5** |
| `claude-hook.js` -> 0-ms mock daemon | 32 | 209.2 | **244.0** | **268.2** |

Key facts proven by this measurement:
- Even when the hook process parses no event and talks to no daemon (`Unknown` no-op), 32 concurrent Node spawns on 16 CPUs already reach **216.0 ms p95 / 234.5 ms max**, exceeding both T1 (150 ms p95) and T2 (200 ms p95).
- Talking to a 0-ms mock daemon at `n = 32` reaches **244.0 ms p95 / 268.2 ms max** before adding any real daemon work or `rr-child.js` subprocess spawns.
- In real 8-session runs, the additional ~170-230 ms above the 244 ms 0-ms-daemon floor comes from 8 simultaneous `rr-child.js` fallback spawns (because the container's prebuilt addon lacks `retireOutput`) plus concurrent baseline walks and shared host load (2.6-7.9 load average from other seats).

**What would cross Hook Mode T1 and T2**:
1. Eliminate per-hook Node process spawns by using either a compiled native hook shim (C/Rust binary forwarding stdin to the daemon Unix socket/named pipe in < 2 ms without V8 startup; bare spawn overhead drops from ~47 ms to ~2 ms) or persistent host-to-daemon socket transport (as measured in `--mode socket`, where T2 is already 167.5 ms <= 200 ms and T3 is 52.0 ms <= 80 ms).
2. Ship a native addon build with `RrSession.prototype.retireOutput` so `RrLocalPool` keeps resident sessions warm instead of spawning `rr-child.js` per edit.

### 5.2 Socket Mode T1 p95 (8s Stop <= 150 ms)

In `--mode socket` (Claude Code), T2 (167.5 ms <= 200 ms), T3 (52.0 ms <= 80 ms), T1 max (178.8 ms <= 500 ms), and T4 (39/39, `matched=true`) are all met. Only T1 p95 sits at 163.7-175.1 ms (13.7-25.1 ms over 150 ms).

Measured floor stopping Socket Mode T1 p95:
- The prebuilt `native/rerail_engine.linux-x64-gnu.node` in this offline container lacks `RrSession.prototype.retireOutput`, so every file-local edit check falls back to spawning a one-shot `rr-child.js` Node subprocess (`src/engine/rr/rr-checkout-runs.ts` / `rr-run-slots.ts`, Rule 4 untouched).
- Profiling Turn 1 and Turn 2 `Stop` (after Turn 0's baseline walk has completely finished) shows `Stop` takes ~75 ms wall time with ~90% idle daemon CPU waiting on the ~65 ms one-shot `rr-child.js` subprocess to boot Node, load the native addon, run the single-file check, and exit.
- On Turn 0, that ~65 ms one-shot `rr-child.js` wait stacks on top of 8-way baseline discovery completion (~90-105 ms), producing the 163.7-175.1 ms p95.
- On Codex, `run.ts:762-772` edits via `Bash` rather than `Write`, so `PostToolUse(Bash)` marks `commandSinceWhole = true`, forcing `Stop` to run a post-command scan plus `rr-child.js` fallback (357.5 ms p95 / 360.0 ms max in socket mode).

**What would cross Socket Mode T1 p95**:
- Running against a native addon compiled with `RrSession.prototype.retireOutput` (enabling resident `RrLocalPool` sessions that answer single-file checks in ~2 ms instead of spawning a ~65 ms `rr-child.js` process per edit) removes ~60 ms from `Stop`, bringing Claude Code 8s Stop p95 to ~100-115 ms (well below 150 ms). Notice Commit 11 already measured 102.1 ms p95 on Socket Mode T1 before Commit 12's foreground throttling was added to meet T2.

## 6. Second-Writer Parity and Test Verification

- **Second-writer parity (Rule 2)**: Verified in every benchmark run (`file=src/second-writer-target.ts daemon=["bench-no-debugger"] fresh=["bench-no-debugger"] matched=true`) and in unit tests:
  - `test/engine/code-rule/worktree-walks/session-notices.test.ts`: external edit written during Pass 1 and external edit written before watched `Stop` both trigger full audit with 0 extra directory listings.
  - `test/engine/code-rule/worktree-walks/git-index-digests.test.ts`: external write to a clean index-tracked file invalidates the index match (including within the racy-git same-mtime window) and falls back to disk read and fresh SHA-256.
  - `test/engine/code-rule/ecma/source-type.test.ts`: immediate overwrite of `package.json` within the OS mtime window invalidates `PackageFactsReader` reuse via text fallback.
- **Static checks**: `npm run check` (TypeScript `tsc --noEmit`, `check:boundaries`, 25/25 `check:structure` metrics, `check:windows-paths`, `check:owned-builtins`, `check:folder-removal`, `check:internal-refs`, `check:node-structures`, `check:pins`, `check:ci-paths`, `check:install-scripts`) and `npm run build:js` pass cleanly.
- **Untouched protected files**: `git diff e74e2fda9 -- benchmark/hook-latency/run.ts src/engine/rr/rr-run-slots.ts src/engine/rr/rr-checkout-session.ts src/engine/rr/rr-child.ts` is empty.
- **Tests executed**: 95 touched and importer test files plus `daemon-control.test.ts` (2,237 passing test cases across 92 green files). The only failures in this offline container are the two environment caveats named in `/work/brief.md`:
  - `test/engine/rr/rr-session.test.ts` (12 tests): prebuilt `native/rerail_engine.linux-x64-gnu.node` lacks `RrSession.prototype.retireOutput`.
  - `test/hosts/claude/claude-hook.test.ts` (13), `test/hosts/cursor/cursor-cloud-hooks.test.ts` (3), `test/runtime/engine-service/engine-service-one-runtime.test.ts` (11), `engine-service-runtimes.test.ts` (1), `engine-service-timing-log.test.ts` (1), and `test/daemon/` tests loading default `model/model.safetensors`: repo `model/model.safetensors` is an unpulled Git LFS pointer (real model exists at `/opt/rerail/current/model`).
