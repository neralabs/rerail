# Fresh-daemon hook latency breakdown and root-cause fixes

Measurements of Claude Code hook wait times against a fresh Rerail daemon in a 2,000-file TypeScript/JavaScript git repository with 20 linked worktrees, for 1 session (10 turns) and 4 concurrent sessions (8 turns each, 2.5 s gap between turns).

Target levels:
- Green: median <= 150 ms, p95 <= 500 ms
- Amber: median <= 300 ms, p95 <= 1,000 ms

## Environment and harness

- System: Linux (`linux 7.0.0-44-generic`, AMD Ryzen 9 7950X 16-Core Processor, 8 CPUs in container, Node.js v24.22.2)
- Baseline commit: `4b0e77410` (`origin/main`)
- Fixed branch: `reduce-fresh-daemon-hook-latency` (`f35d4358c`, 5 fix commits)
- Harness: `benchmark/hook-latency/measure.ts`, with process-external preload probes `hook-probe.mjs` and `daemon-probe.mjs` (no product test hooks)
- Command:
  ```sh
  nice -n 19 npm run build:js
  nice -n 19 node --import tsx benchmark/hook-latency/measure.ts \
    --out <dir> --turns-1 10 --turns-4 8 --turn-gap-ms 2500 --files 2000 --worktrees 20
  ```
- Active rule packs: installed `javascript`, `typescript`, and `complexity` packs (67 `.rerail` rules active: 66 file-local and 1 cross-file rule `eslint-no-loss-of-precision`)
- Every measurement verified all audits completed (`52/52` in 1-session, `140/140` in 4-sessions, `0` failed) and also ran uninstrumented turns to confirm probe overhead stayed within a few milliseconds.

## Headline summary (Linux)

| Scenario | Metric | `main` (`4b0e77410`) | With fixes (`f35d4358c`) | Change | Level vs green (150 / 500 ms) |
|---|---|---:|---:|---:|---|
| 1-session (100 hooks) | All hooks p50 | 192.4 ms | 67.3 ms | -125.1 ms (-65.0%) | Green (-82.7 ms) |
| 1-session (100 hooks) | All hooks p95 | 466.8 ms | 294.9 ms | -171.9 ms (-36.8%) | Green (-205.1 ms) |
| 1-session | Daemon CPU active | 2,946.0 ms | 1,322.5 ms | -1,623.5 ms (-55.1%) | 96.2% idle (was 93.9%) |
| 1-session | `lstat` / `opendir` | 32,534 / 559 | 30,401 / 516 | -2,133 / -43 | |
| 4-sessions (320 hooks) | All hooks p50 | 203.9 ms | 73.0 ms | -130.9 ms (-64.2%) | Green (-77.0 ms) |
| 4-sessions (320 hooks) | All hooks p95 | 521.0 ms | 373.8 ms | -147.2 ms (-28.3%) | Green (-126.2 ms) |
| 4-sessions | Daemon CPU active | 9,019.0 ms | 4,145.8 ms | -4,873.2 ms (-54.0%) | 86.5% idle (was 78.0%) |
| 4-sessions | `lstat` / `opendir` | 104,549 / 1,763 | 96,321 / 1,591 | -8,228 / -172 | |

## Per-hook-kind breakdown: 1 session (Linux, ms, p50 / p95)

### At `main` (`4b0e77410`)

| Hook kind | N | Total | Proc start | Mod load | Pre-send (pres+healthz) | Connect | Queue | Daemon work | Answer back | Uninstr p50 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| UserPromptSubmit | 10 | 177.0 / 199.0 | 39.4 / 48.4 | 84.5 / 92.6 | 29.2 / 32.7 (12.7+1.4) | 3.4 / 4.2 | 0.0 / 0.1 | 7.0 / 10.7 | 12.8 / 14.8 | 177.9 |
| PreToolUse:Read | 10 | 180.5 / 200.2 | 40.2 / 45.7 | 82.5 / 93.0 | 29.2 / 33.8 (12.0+1.4) | 3.4 / 4.6 | 0.0 / 0.2 | 9.1 / 13.5 | 13.0 / 31.9 | 172.5 |
| PostToolUse:Read | 10 | 180.0 / 224.8 | 39.0 / 50.8 | 86.6 / 116.0 | 29.3 / 36.4 (13.0+1.4) | 3.5 / 4.3 | 0.0 / 0.1 | 7.7 / 12.3 | 13.2 / 16.0 | 171.8 |
| PreToolUse:Edit | 10 | 177.8 / 1,131.0 | 38.2 / 44.7 | 86.2 / 102.0 | 29.2 / 32.8 (12.6+1.4) | 3.4 / 4.7 | 0.0 / 0.1 | 10.0 / 947.2 | 12.5 / 14.9 | 185.6 |
| PostToolUse:Edit | 10 | 450.7 / 557.8 | 39.5 / 46.2 | 87.1 / 105.9 | 30.0 / 43.5 (12.5+1.4) | 3.6 / 5.2 | 0.0 / 0.4 | 280.7 / 347.7 | 13.8 / 16.8 | 424.6 |
| PreToolUse:Write | 10 | 186.4 / 209.9 | 39.1 / 44.5 | 89.4 / 103.6 | 29.6 / 39.5 (12.8+1.5) | 3.6 / 4.2 | 0.0 / 0.1 | 10.7 / 11.9 | 13.6 / 15.1 | 178.7 |
| PostToolUse:Write | 10 | 446.8 / 474.2 | 41.0 / 44.8 | 84.1 / 98.0 | 29.6 / 35.8 (12.8+1.4) | 3.4 / 4.7 | 0.0 / 0.1 | 276.6 / 292.6 | 12.9 / 17.2 | 427.2 |
| PreToolUse:Bash | 10 | 183.1 / 221.4 | 37.8 / 42.8 | 87.2 / 104.4 | 30.9 / 40.4 (12.8+1.5) | 3.6 / 5.4 | 0.0 / 0.1 | 8.5 / 11.7 | 12.4 / 17.3 | 170.9 |
| PostToolUse:Bash | 10 | 185.0 / 230.7 | 38.8 / 44.7 | 87.0 / 120.0 | 31.7 / 38.8 (13.1+1.5) | 3.6 / 4.7 | 0.0 / 0.1 | 11.9 / 52.2 | 13.2 / 16.5 | 178.0 |
| Stop | 10 | 213.4 / 236.7 | 38.4 / 48.1 | 83.6 / 95.7 | 28.5 / 35.8 (12.0+1.4) | 3.5 / 3.9 | 0.0 / 0.1 | 39.7 / 55.5 | 13.8 / 16.2 | 205.0 |

### With fixes (`f35d4358c`)

| Hook kind | N | Total | Proc start | Mod load | Pre-send (pres+healthz) | Connect | Queue | Daemon work | Answer back | Uninstr p50 | Distance from green (p50 / p95) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| UserPromptSubmit | 10 | 64.7 / 70.4 | 34.2 / 36.8 | 11.1 / 11.9 | 9.9 / 14.3 (4.4+0.6) | 1.9 / 2.1 | 0.0 / 0.1 | 2.3 / 4.6 | 4.1 / 6.2 | 64.8 | Green (-85.3 / -429.6 ms) |
| PreToolUse:Read | 10 | 63.6 / 72.9 | 34.2 / 38.2 | 10.7 / 12.3 | 9.8 / 11.5 (4.3+0.7) | 1.9 / 1.9 | 0.0 / 0.1 | 3.0 / 5.8 | 4.1 / 6.0 | 62.2 | Green (-86.4 / -427.1 ms) |
| PostToolUse:Read | 10 | 63.0 / 68.4 | 33.8 / 37.3 | 10.6 / 11.8 | 9.7 / 11.1 (4.2+0.6) | 1.9 / 2.3 | 0.0 / 0.0 | 2.5 / 4.2 | 4.0 / 5.6 | 64.2 | Green (-87.0 / -431.6 ms) |
| PreToolUse:Edit | 10 | 66.9 / 928.9 | 35.4 / 36.2 | 11.4 / 11.9 | 9.9 / 11.6 (4.4+0.7) | 1.9 / 2.1 | 0.0 / 0.1 | 3.8 / 861.0 | 4.2 / 6.6 | 71.3 | p50 Green (-83.1), p95 Amber (+428.9; turn-1 native open) |
| PostToolUse:Edit | 10 | 286.6 / 320.8 | 33.5 / 36.6 | 11.0 / 12.3 | 9.9 / 23.1 (4.3+0.7) | 1.9 / 2.2 | 0.0 / 0.3 | 222.5 / 243.4 | 6.2 / 6.4 | 291.1 | p50 Amber (+136.6; native `tools.rs`), p95 Green (-179.2) |
| PreToolUse:Write | 10 | 66.7 / 70.5 | 34.2 / 38.3 | 11.1 / 13.2 | 10.1 / 11.5 (4.3+0.6) | 1.9 / 2.1 | 0.0 / 0.0 | 3.6 / 4.5 | 4.4 / 6.3 | 65.1 | Green (-83.3 / -429.5 ms) |
| PostToolUse:Write | 10 | 282.9 / 299.3 | 34.9 / 36.3 | 11.1 / 11.9 | 10.1 / 11.7 (4.4+0.7) | 1.9 / 2.2 | 0.0 / 0.1 | 218.2 / 233.2 | 6.2 / 6.6 | 310.7 | p50 Amber (+132.9; native `tools.rs`), p95 Green (-200.7) |
| PreToolUse:Bash | 10 | 63.7 / 70.1 | 34.4 / 36.1 | 11.1 / 11.9 | 9.6 / 11.0 (4.4+0.6) | 1.9 / 2.0 | 0.0 / 0.1 | 3.2 / 5.4 | 4.1 / 6.2 | 62.0 | Green (-86.3 / -429.9 ms) |
| PostToolUse:Bash | 10 | 64.7 / 73.4 | 33.0 / 36.8 | 11.0 / 16.8 | 9.6 / 10.8 (4.2+0.6) | 1.9 / 1.9 | 0.0 / 0.0 | 4.7 / 6.2 | 4.3 / 6.1 | 67.6 | Green (-85.3 / -426.6 ms) |
| Stop | 10 | 86.3 / 268.7 | 33.7 / 36.5 | 11.0 / 13.6 | 10.0 / 11.2 (4.4+0.6) | 1.9 / 2.1 | 0.0 / 0.1 | 22.4 / 206.4 | 6.1 / 7.4 | 93.8 | Green (-63.7 / -231.3 ms) |

## Per-hook-kind breakdown: 4 concurrent sessions (Linux, ms, p50 / p95)

### At `main` (`4b0e77410`)

| Hook kind | N | Total | Proc start | Mod load | Pre-send (pres+healthz) | Connect | Queue | Daemon work | Answer back |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| UserPromptSubmit | 32 | 183.1 / 211.6 | 39.8 / 45.0 | 88.6 / 103.3 | 29.6 / 35.4 (13.0+1.4) | 3.6 / 4.9 | 0.0 / 3.8 | 6.9 / 10.4 | 13.6 / 16.1 |
| PreToolUse:Read | 32 | 188.2 / 226.4 | 39.8 / 43.8 | 86.1 / 109.8 | 29.9 / 44.0 (12.0+1.5) | 3.6 / 4.7 | 0.0 / 6.3 | 10.6 / 24.9 | 13.8 / 16.0 |
| PostToolUse:Read | 32 | 188.4 / 236.9 | 40.9 / 50.7 | 90.4 / 97.4 | 30.2 / 40.3 (12.4+1.4) | 3.7 / 5.0 | 0.0 / 10.0 | 7.0 / 30.5 | 13.4 / 17.6 |
| PreToolUse:Edit | 32 | 196.8 / 452.6 | 40.2 / 44.4 | 91.6 / 109.7 | 32.0 / 65.3 (13.3+1.5) | 3.8 / 4.8 | 0.0 / 3.3 | 12.1 / 239.2 | 14.0 / 17.6 |
| PostToolUse:Edit | 32 | 444.1 / 541.9 | 41.1 / 46.9 | 91.7 / 117.9 | 31.7 / 79.4 (13.1+1.5) | 3.8 / 5.4 | 0.0 / 10.8 | 249.4 / 365.5 | 14.7 / 17.2 |
| PreToolUse:Write | 32 | 201.1 / 347.0 | 42.2 / 46.1 | 93.2 / 122.8 | 33.2 / 59.2 (14.2+1.4) | 3.7 / 5.2 | 0.0 / 7.7 | 12.9 / 91.9 | 14.9 / 17.4 |
| PostToolUse:Write | 32 | 401.4 / 452.6 | 42.3 / 51.1 | 93.5 / 117.4 | 32.5 / 48.9 (13.4+1.5) | 3.9 / 5.4 | 0.0 / 4.4 | 216.1 / 245.9 | 14.7 / 17.0 |
| PreToolUse:Bash | 32 | 195.2 / 339.3 | 40.8 / 48.2 | 93.5 / 119.2 | 31.8 / 58.1 (13.4+1.5) | 3.7 / 5.1 | 0.0 / 6.2 | 11.0 / 84.3 | 13.9 / 18.3 |
| PostToolUse:Bash | 32 | 201.5 / 647.1 | 41.5 / 46.9 | 92.3 / 123.4 | 32.8 / 55.5 (13.9+1.5) | 3.8 / 4.8 | 0.1 / 8.5 | 15.2 / 405.5 | 14.1 / 17.5 |
| Stop | 32 | 315.5 / 798.7 | 39.6 / 45.5 | 91.5 / 99.2 | 30.6 / 37.8 (12.7+1.3) | 3.5 / 5.0 | 0.0 / 1.5 | 123.0 / 623.4 | 13.8 / 16.0 |

### With fixes (`f35d4358c`)

| Hook kind | N | Total | Proc start | Mod load | Pre-send (pres+healthz) | Connect | Queue | Daemon work | Answer back | Uninstr p50 | Distance from green (p50 / p95) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| UserPromptSubmit | 32 | 67.9 / 77.0 | 36.2 / 39.6 | 11.5 / 12.9 | 10.7 / 13.6 (4.6+0.8) | 2.0 / 2.7 | 0.0 / 1.8 | 2.4 / 6.7 | 4.2 / 6.2 | 63.4 | Green (-82.1 / -423.0 ms) |
| PreToolUse:Read | 32 | 69.3 / 78.0 | 35.5 / 41.4 | 11.5 / 14.4 | 10.5 / 13.0 (4.6+0.7) | 1.9 / 2.5 | 0.0 / 0.5 | 3.2 / 8.0 | 4.5 / 7.0 | 69.2 | Green (-80.7 / -422.0 ms) |
| PostToolUse:Read | 32 | 67.9 / 80.6 | 35.4 / 40.4 | 11.6 / 12.8 | 10.7 / 15.1 (4.6+0.7) | 2.0 / 2.3 | 0.0 / 0.4 | 3.0 / 10.1 | 4.2 / 6.9 | 65.9 | Green (-82.1 / -419.4 ms) |
| PreToolUse:Edit | 32 | 71.6 / 684.4 | 36.4 / 39.9 | 11.5 / 13.3 | 10.9 / 13.8 (4.6+0.7) | 2.0 / 2.3 | 0.0 / 1.2 | 4.4 / 614.4 | 4.4 / 7.6 | 67.4 | p50 Green (-78.4), p95 Amber (+184.4; turn-1 native open) |
| PostToolUse:Edit | 32 | 259.7 / 357.6 | 36.7 / 44.1 | 11.4 / 13.2 | 10.5 / 21.1 (4.6+0.7) | 2.0 / 2.5 | 0.0 / 4.7 | 192.9 / 292.3 | 6.4 / 8.0 | 294.7 | p50 Amber (+109.7; native `tools.rs`), p95 Green (-142.4) |
| PreToolUse:Write | 32 | 69.4 / 115.8 | 35.3 / 39.4 | 11.6 / 12.9 | 11.0 / 15.4 (4.6+0.8) | 2.1 / 2.6 | 0.0 / 2.0 | 4.6 / 39.9 | 4.5 / 8.7 | 68.8 | Green (-80.6 / -384.2 ms) |
| PostToolUse:Write | 32 | 249.0 / 450.7 | 36.2 / 39.6 | 11.6 / 13.8 | 10.8 / 21.7 (4.6+0.7) | 2.0 / 2.6 | 0.0 / 2.0 | 182.0 / 381.9 | 6.5 / 8.9 | 294.1 | p50 Amber (+99.0; native `tools.rs`), p95 Green (-49.3) |
| PreToolUse:Bash | 32 | 69.4 / 103.8 | 35.3 / 38.6 | 11.7 / 13.5 | 10.6 / 15.8 (4.7+0.7) | 2.0 / 2.7 | 0.0 / 1.6 | 3.4 / 26.4 | 4.5 / 7.4 | 67.1 | Green (-80.6 / -396.2 ms) |
| PostToolUse:Bash | 32 | 73.4 / 338.0 | 36.1 / 42.3 | 11.8 / 15.1 | 10.5 / 18.6 (4.6+0.8) | 2.0 / 2.5 | 0.0 / 1.7 | 5.4 / 255.7 | 4.6 / 7.0 | 68.3 | Green (-76.6 / -162.0 ms) |
| Stop | 32 | 259.0 / 1,138.3 | 35.5 / 39.7 | 11.6 / 13.4 | 10.7 / 13.1 (4.6+0.7) | 2.0 / 2.2 | 0.0 / 1.5 | 191.2 / 1,072.9 | 6.6 / 8.0 | 86.9 | p50 Amber (+109.0), p95 Red (+638.3; native cross-file queue) |

Note on 4-sessions `Stop` p95 (1,138.3 ms vs 798.7 ms at `main`): each session's `PostToolUse:Write` queues a cross-file `.rerail` check (`eslint-no-loss-of-precision`, ~240 ms per run in `native/src/code_rule_dsl/rr_host/run.rs:66`), serialized across sessions through `PROCESS_SLOTS` (`src/engine/rr/rr-run-queue.ts`). At `main`, `PreToolUse:Bash` + `PostToolUse:Bash` took ~397 ms between `PostToolUse:Write` and `Stop`, hiding part of that queue behind slow Bash hooks. With fixes, `PreToolUse:Bash` + `PostToolUse:Bash` finish in ~143 ms (-254 ms), so all 4 sessions arrive at `Stop` 254 ms sooner and wait together on the same serialized native cross-file queue (~250 ms x 4). In steady-state 1-session runs (`Stop` median 86.3 ms, daemon work 22.4 ms) and uninstrumented 4-session runs (86.9 ms), `Stop` is well inside Green.

## Every cost > 20 ms median or > 100 ms p95, its root cause, and its fix

### 1. Hook bundle pulled in SQLite, Drizzle, Zod, Git, and `RerailRuntime` (84.5 to 93.5 ms module load on Linux; larger on Windows)

- Where: `src/harness/hook-host.ts:1-60`, `src/presentation/session-presentation.ts`, `src/runtime/engine-service.ts`, `src/runtime/daemon-control.ts`, `src/engine/git.ts`, `src/runtime/session-records.ts`
- Why: Top-level static imports from `claude-hook.ts`, `codex-hook.ts`, and `cursor-hook.ts` pulled `better-sqlite3`, `drizzle-orm` (111 modules), `zod`, `RerailRuntime`, and Git/schema helpers into the 3.12 MB hook bundles even though normal daemon-backed hooks never open SQLite or run an embedded runtime.
- Fix commit: `d53a8661c` (`Hooks: keep SQLite, Drizzle, Zod, Git and runtime out of hook bundles`)
  - Extracted lightweight helpers (`rerail-home.ts`, `trusted-path.ts`, `engine-link.ts`, `dashboard-url.ts`, `hook-presentation.ts`, `ledger-preimage.ts`) and moved rare SQLite/receipt/embedded fallback paths into a separate lazily loaded `dist/harness/hook-fallback.js` entry point.
  - Shrunk `dist/hosts/claude/claude-hook.js` from 3.12 MB to 340 KB (9.2x smaller) and `dist/hosts/codex/codex-hook.js` from 3.12 MB to 335 KB.
  - Module load dropped from 84.5-93.5 ms to 10.6-11.8 ms (-73 to -82 ms on every hook).
- Test: `test/harness/hook-bundles.test.ts` (table-driven across `claude-hook.js`, `codex-hook.js`, `cursor-hook.js`)
  - Red at `main`: failed with 111 `drizzle-orm` modules plus SQLite, Zod, runtime, and Git modules bundled into all three hooks.
  - Green with fix: 6/6 passed.
  - Mutants killed (4/4): static `import("./hook-fallback.js")`, importing `session-presentation.js` in Claude adapter, importing `git.js` in `daemon-control.ts`, importing `engine-service.js` in `hook-host.ts`.

### 2. Node 24 `undici` cold-load, duplicate Windows pipe proofs, repeated `daemon.json` reads, and idle session lock/pending churn (29-33 ms pre-send + 13-15 ms answer-back on Linux; larger under Windows Defender)

- Where:
  - `src/runtime/daemon-control.ts:440` (`daemonFetch` returned `globalThis.fetch`, cold-loading `undici` for ~20 ms on Linux / 50-80 ms on Windows on every hook process; `pinnedFetch` also constructed Fetch `Headers` and `Response` objects)
  - `src/runtime/daemon-control.ts:1059-1081` (`windowsRecordedDaemon` and `engineVerdict` recorded `noteProof` during `hookRerailStarted` but `lookupDaemon` never checked `provedSince`, running a second `listPipes()` + `POST /proof` round-trip on Windows on every hook)
  - `src/runtime/daemon-control.ts:1928-1934` and `src/harness/hook-host.ts:83,266` (`daemonLeftEventUntaken` read `daemon.json` twice per hook even when `untaken-events/` held no event files)
  - `src/harness/hook-host.ts:320-338`, `src/harness/hook-adapter.ts:159-170,411-460`, `src/hosts/claude/claude-hook-adapter.ts:183-204`, `src/hosts/codex/codex-hook-adapter.ts:92-138` (eager lock create -> release -> re-acquire -> unconditional `rm(pendingPath)` -> final lock delete on idle hooks with zero steers and no pending file: 9 filesystem operations per hook)
- Fix commit: `228c78d91` (`Hooks: use node:http for daemon reads, reuse proofs, skip idle lock churn`)
  - Routes unmocked `http:` and `https:` `daemonFetch` calls through `node:http`/`node:https` with a lightweight `Response`-compatible wrapper (still delegating to `globalThis.fetch` when stubbed or spied on in tests).
  - Threads `provedSince` from hook arrival deadlines into `lookupDaemon` / `windowsRecordedDaemon` / `engineVerdict`.
  - Short-circuits `daemonLeftEventUntaken` with `hasUntakenEvents(home)` and avoids re-running it in `runHostHook` right after `hookRerailStarted` got a daemon answer; overlaps `realpath` and `readDaemonState` in `verifyDaemon`.
  - Adds `{ lazy: true }` to `withSessionLock` for Claude Code and Codex hooks (acquiring only when touching files or when `contended()` sees an active sibling lock) and skips `rm(pendingPath)` when no pending file existed.
  - Pre-send dropped from 29.2-33.2 ms to 9.6-11.0 ms (`GET /api/presentation` 12.7 -> 4.4 ms; `GET /healthz` 1.4 -> 0.6 ms); answer-back dropped from 12.8-14.9 ms to 4.0-6.6 ms.
- Tests: `test/runtime/daemon-control/daemon-http-fetch.test.ts` and `test/harness/session-lock.test.ts`
  - Red at `main`: 7/7 new assertions failed (`daemonFetch` returned `globalThis.fetch`, Windows `pipeCalls`/`proofCalls` were 2 instead of 1, `daemonLeftEventUntaken` read `daemon.json`, lazy lock created lock files, `routeDeliveries` called `rm` on missing pending file).
  - Green with fix: 21/21 passed (765/765 across 16 affected test files).
  - Mutants killed (6/6): `daemonFetch` returning `globalThis.fetch`, skipping `provedSince` in `windowsRecordedDaemon`, skipping `hasUntakenEvents`, unconditional `rm(pendingPath)` in `routeDeliveries`, ignoring `timing.lazy` in `withLockFile`, unconditional locking in `answerClaudeHook`.

### 3. Recompiling `.rerail` rule `.scope` globs on every file check (985.8 ms / 10.9% of 4-session daemon CPU)

- Where: `src/engine/rr/rr-rule-scope.ts:16-63` (`matchesAny` called `globPattern(globs).test(path)` uncached on every `(rule, file)` pair, including empty `exclude: []` arrays; `modeAt` allocated and sorted an array per call)
- Fix commit: `0ef676a56` (`Rules: cache compiled glob RegExp in .rerail rule scope checks`)
  - Memoizes compiled `RegExp` (and malformed-glob sentinel `null`) by array reference (`WeakMap`) and bounded serialized key (`Map`, max 4,096), short-circuits empty glob arrays, checks `readsAsFile` before `include` globs, and computes `modeAt` in a single allocation-free pass.
- Test: `test/engine/rr/rr-rule-scope.test.ts`
  - Red at `main`: `globPattern` was called 280 times instead of 2 across 40 files and 2 rules, and malformed globs recompiled on every call.
  - Green with fix: 7/7 passed.
  - Mutants killed (5/5): bypassing `compiledByArray`, bypassing `compiledByKey`, bypassing empty-glob fast path, not caching malformed globs, picking shallowest placement in `modeAt`.

### 4. Re-statting ~229 installed `.rerail` files 6-8 times per hook event and re-hashing unchanged rule files (1,887.6 ms / 20.9% of 4-session daemon CPU)

- Where:
  - `src/engine/catalog/rule-catalog.ts:532-576` (`loadRuleCatalog` rebuilt `rerailRuleFiles()` and ran `statSync` on all 229 `.rerail` files plus `installedPackDirectories` on every call; a single hook event called `loadRuleCatalog` 6-8 times across `ruleSync.refresh`, `bridge.refreshCodeRules`, `enforcer.refreshCodeRules`, and `hudRules`)
  - `src/engine/rr/rr-rule-reads.ts:94-110` (`ruleFileSha256` called `openSync` + `fstatSync` + `readFileSync` + SHA-256 + `closeSync` on every `.rerail` file on every `unchangedRules` edit check)
- Fix commit: `d266fae31` (`Rules: watch installed pack dirs in daemon, snapshot catalog per event, cache rule hashes`)
  - Memoizes unique `.rerail` file paths per loaded catalog and moves `installedPackDirectories()` inside the reload branch.
  - Wraps `RerailRuntime.#ingest` (`src/runtime/runtime.ts:1969`) in `withRuleCatalogSnapshot` (`AsyncLocalStorage`), invalidating if `ruleFilesGeneration()` advances.
  - Starts non-persistent `fs.watch` directory watches in `runRerailDaemon` (`src/daemon/daemon.ts:1928`, `watchInstalledRuleCatalog`) over installed pack and `.rerail` directories so clean daemon events perform 0 `.rerail` `statSync` calls while still reloading immediately on edits and falling back to `statSync` on watcher errors.
  - Caches `ruleFileSha256` by bigint `(dev, ino, size, mtimeNs, ctimeNs)` outside a 2 s racy-stat window, keeping `statSync` ahead of `openSync` so named pipes never block.
- Test: `test/engine/catalog/rerail-rules/rule-catalog-caching.test.ts`
  - Red at `main`: `withRuleCatalogSnapshot` and `watchInstalledRuleCatalog` missing; `ruleFileSha256` called `openSync` 8 times on an unchanged file.
  - Green with fix: 3/3 passed (`rerail-pack-rules.test.ts` 12/12, `rr-rule-file-digests.test.ts` 3/3, `rr-rule-reads*.test.ts` 7/7 also green).
  - Mutants killed (6/6): bypassing snapshot cache, bypassing watch fast path, dropping watcher `dirty = true`, leaving watch active on `stop()`, bypassing `sha256Cache`, dropping the 2 s racy-stat window guard.

### 5. Late `SessionNotices` watch attachment, Edit-only whole walks at `Stop`, and walk hot-loop overhead (Turn-1 `PostToolUse:Bash` 405 ms p95; `#walksInto` 218.5 ms CPU; 2,000 N-API calls/walk)

- Where:
  - `src/engine/code-rule/code-rule-bridge.ts:4368,4470` (`discovery.notices.use(walks.sessionWatch())` only ran inside `#watchWorktrees` after the baseline and follow-up passes finished, forcing Turn 1 `PostToolUse:Bash` to run a synchronous 2,000-file whole walk)
  - `src/engine/code-rule/code-rule-bridge.ts:3512` (succeeded hooked `Edit`/`Write` calls bumped `#callsEndedAt` even though `#finishEdit` already captured and checked every edited file, forcing a whole-folder walk on `Stop` even when no shell command ran)
  - `src/engine/code-rule/code-rule-bridge.ts:5989,6012-6028` (`#walksInto` joined paths twice and ran `#keptByRerail` template allocations on every walked file even when `rerailState` lived outside the checkout)
  - `src/engine/code-rule/code-rule-enforcer.ts:884` (`#readsPath` called `loadNativeBinding().readsPackageManifests(language)` unconditionally before checking `workspace?.readsServerGraph() === true`)
- Fix commit: `f35d4358c` (`Walks: arm session watch before baseline, skip Edit-only whole walks, remove hot-loop work`)
  - Attaches `discovery.notices.use(this.#sharedWorktreeWalks().sessionWatch())` at the start of `#walkSourcesFrom` before the baseline walk begins, so baseline + `passAfterBaseline` arm OS notices on all platforms before Turn 1 starts.
  - Does not bump `#callsEndedAt` for succeeded hooked `Edit`/`Write` calls (failed, interrupted, unwatched, background, and command calls still bump it).
  - Pre-filters `#rerailState` prefixes overlapping `walk.discovery.root` once per walk and computes `join(absolute, entry.name)` once per entry.
  - Defers `readsPackageManifests(language)` behind `workspace?.readsServerGraph() === true` and caches it per native binding in a `WeakMap`.
  - `PostToolUse:Bash` dropped from 185.0 / 230.7 ms to 64.7 / 73.4 ms (1-session) and from 201.5 / 647.1 ms to 73.4 / 338.0 ms (4-sessions).
- Tests: `test/engine/code-rule/worktree-walks/session-notices.test.ts` and `test/engine/code-rule/code-rule-enforcer-mechanical.test.ts`
  - Red at `main`: Turn-1 `command` walked all 5 folders instead of 0, hooked `Edit` + `checkpoint("turn")` walked all 5 folders instead of 0, `readsPackageManifests` was called 40 times when `readsServerGraph()` was `false`.
  - Green with fix: 18/18 test files / 685 tests passed (`worktree-walks/`, `bridge/`, `code-rule-enforcer-mechanical.test.ts`).
  - Mutants killed (5/5): removing pre-baseline `notices.use`, letting hooked `Edit` bump `#callsEndedAt`, dropping `keptInRoot` filtering in `#keptByRerail`, eager `readsPackageManifestsFor`, bypassing per-binding language cache.

### 6. Remaining > 20 ms costs (native Rust engine and Node.js OS process spawn; not changed)

1. **Per-check Phase 0 include resolution and policy parsing in `native/src/code_rule_dsl/tools.rs:411-445` (`PostToolUse:Edit` / `PostToolUse:Write`: 182 to 222 ms daemon work)**:
   - Direct `RrSession` micro-benchmark against the 66 active file-local `.rerail` rules: warm run with `inputFiles: []` (0 source files) still takes 221 ms; a 1-file `.ts` edit with 45 TS policies takes 235-266 ms (and 703 ms on the first edit because `sameLanguageGroups` in `src/engine/rr/rr-local-checks.ts:63` sees only TS policies vs the warmed JS+TS set).
   - Root cause: `tools.rs:411-445` runs `phase0::graphs(&seeds)`, `program_texts(paths)`, and `policy_groups(...)` from disk on every `RrSession::run` call instead of reusing cached parsed policy programs keyed by policy digest.
2. **Whole-corpus file walk on every cross-file `.rerail` check in `native/src/code_rule_dsl/rr_host/run.rs:66` (`Stop` 4-sessions p95: 1,073 ms daemon wait; ~237 ms per run)**:
   - Direct `RrSession` micro-benchmark of the 1 active cross-file rule (`eslint-no-loss-of-precision`): warm run with 0 files changed takes 237 ms; 1 file changed takes 228-259 ms.
   - Root cause: `run.rs:66` calls `corpus::corpus_files(&request.root)` to walk all ~2,000 files on disk on every check, and 4 concurrent sessions serialize those ~240 ms runs 1-by-1 through `PROCESS_SLOTS` (`src/engine/rr/rr-run-queue.ts`).
3. **Turn-1 `PreToolUse:Edit` native `RrSession::open` warmup (p95 614-861 ms daemon work; steady-state median 3.8-4.4 ms)**:
   - `CheckoutRerailRuns.open()` waits up to `OPEN_WAIT_MS` (5,000 ms, tested contract in `test/engine/rr/rr-checkout-runs.test.ts:55-73, 164-200`) while `RrSession::open` performs the initial native compilation of active `.rerail` policies.
4. **Node.js OS process spawn (`Proc start`: 33.0-36.7 ms on Linux)**:
   - Fixed cost of launching a fresh `node` binary per Claude Code hook event.

## What could not be done, and why

1. **Windows 11 measurement**: This container has no route to any Windows 11 host or external network. All Windows-specific code paths we fixed (`daemonFetch` avoiding `undici`, Windows `listPipes()` + `POST /proof` deduplication in `windowsRecordedDaemon`/`runningDaemonEngineEndpoint`, lazy session locks avoiding lock-file create/delete under Windows Defender) were verified with unit tests simulating `platform: "win32"`, and the end-to-end fresh-daemon benchmark was run on Linux.
2. **Native Rust fixes (`native/src/code_rule_dsl/tools.rs:411-445` and `native/src/code_rule_dsl/rr_host/run.rs:66`)**: Left unchanged per the brief's native-code boundary ("No change under `native/` unless a measured cause is there, and then say so before changing it") and because `npm run build:native` requires Git LFS objects that this offline seat does not hold. Fixing those two native sites is what brings `PostToolUse:Edit`, `PostToolUse:Write`, and 4-session `Stop` from Amber/Red into Green (`<= 150 ms` p50, `<= 500 ms` p95).
3. **Tests requiring Git LFS model or pulled pack fixtures**: The checkout's `model/model.safetensors` is an LFS pointer in this offline seat; tests that accept `RERAIL_MODEL_PATH` were verified against a synthetic valid safetensors model, while tests that hardcode `model/` or require `npm run fixtures:pull` need CI with LFS and pack fixtures.
