# Rerail rule engine edit-check latency: round 3 measurements, fixes, and remaining floors

Linux measurements of Claude Code hooks against a built Rerail daemon in a 2,000-file TypeScript/JavaScript git repository with 20 linked worktrees (67 active `.rerail` rules across the `complexity`, `javascript`, and `typescript` packs: 66 file-local rules and 1 cross-file rule `eslint-no-loss-of-precision`).

## Environment and git lineage

- System: Linux (`linux 7.0.0-48-generic`, AMD Ryzen 9 9950X 16-Core Processor, 8 CPUs in container, Node.js v24.22.2)
- Round start (`refs/neon/neon-1212/main`, `origin/neon-hooks-engine`): `7a22428435357aab11afbe4fbe9cd5c2f2d4d2ae`
- Fix branch base (`refs/neon/neon-1211/main`): `8c2e94f0da453efec4aba14a2386d54cb6f2e301`
- Baseline (`baseline_sha` on `neon-hooks-engine`): `f8ef9a9108522d38ecb42ded4230b5aa46e8d412`
  - Built from `refs/neon/neon-hooks-cc/neon-hooks-claude-code` (`ce648d6323`, containing the eight `neon-hooks-cc/fix/*` branches) merged with `refs/neon/neon-1212/main` (`7a22428435`), keeping `f5548c85c7` (skip session file work on idle tool calls), `262eec2c4b` (daemon hook timeout log line), `3029cbb0e1` (over-budget `.rerail` rule turn-off), and `7a22428435` (TMPDIR daemon test fix).
  - Baseline merge conflicts resolved by keeping both sides' invariants:
    - `src/harness/hook-adapter.ts`: kept lazy CJS `node:crypto` (`adapterCrypto`) from `8e543044b` with `f5548c85c7`'s lazy session locking and `3a6421e42`'s leading BOM strip.
    - `src/harness/hook-host.ts`: kept lazy dynamic loading of `hook-fallback.js` and `hook-embedded.js` with `f5548c85c7`'s lazy session lock and `needsRouting` check.
    - `src/hosts/claude/claude-hook-adapter.ts`: kept deferred `pathOf` thunk and `answerClaudeDeliveries` (`02ad8b209`) and zero-Zod `linkHookDeliveries` (`8e543044b`) with `f5548c85c7`'s lock parameter and session file guards.
    - `test/engine/git-start.test.ts`: kept `#994`'s `nodeStarts` count (`10f56761e`) with `7a22428435`'s `useDaemon` helper and atomic `reads.json` publish.
- Fix branches (each a single commit branched from `8c2e94f0da453efec4aba14a2386d54cb6f2e301`, merged with `--no-ff` into `neon-hooks-engine`):
  1. `fix/rule-file-sha256-stamp-cache` (`53ca152d4cf958298dd05ed70170fd9028eec9af`), merged at `671c8adcd`
  2. `fix/native-policy-parse-and-prepare-cache` (`8a70830c629b66f71b15f838990b0bffdd86a87f`), merged at `a439b086b`
  3. `fix/incremental-corpus-and-slot-concurrency` (`8fd33b6c96bb9d5e457e83c8ad6d12c4cb58f0d8`), merged at `42d75375e`
  4. `fix/non-blocking-session-open` (`b39b2f0c0714b39719b8a798c8e920e0c3165193`), merged at `69454db03`
  5. `fix/native-retired-outputs-and-bounded-state` (`95688405d9a6c9482559b7dbfbf49a80d77e8586`), merged at `3eb9fb6b2`
  6. `fix/native-session-hot-path-caches` (`f864f5795951f111b687736cb923cbb016d498e9`), merged at `2d4398416`
  7. `fix/rule-catalog-stamp-cache` (`b9de39bcece628ecfde9a020f005a3b45f48599a`), merged at `94a85d576`
- Harness: unchanged `benchmark/hook-latency/measure.ts`, `hook-probe.mjs`, `daemon-probe.mjs` (1, 4, and 8 sessions at 2.5 s turn cadence; `--scenarios 1,4 --timeline` and `--scenarios 8,unprobed`; synthetic model loaded through `RERAIL_MODEL_PATH`; no product test hooks).
- Native release build in offline container: compiled with `--release --lib --no-default-features` and all 17 non-SQL languages (excluding `lang-sql` because `native/grammars/tree-sitter-sql/src/parser.generated.c.gz` is an unpulled Git LFS pointer) plus a locally generated Unicode `names.bin` (restored to its Git LFS pointer before every commit).
- Host load during final runs (`94a85d576`): 12.13 (1- and 4-sessions) and 10.78 (8-sessions and unprobed); baseline runs (`f8ef9a910`) saw similar shared-host load (bare Node `Process start` p50 was 20.2 to 21.8 ms at baseline and 16.9 to 17.5 ms on final runs).
- Every scenario completed 100% of audits with zero failures (`40/40` in 1-session, `128/128` in 4-sessions, `256/256` in 8-sessions, `40/40` in unprobed 1-session).

## Targets (Linux; Windows 11 pending lead's run)

Warm daemon, 2,000 tracked files, 20 linked worktrees, 2.5 s turn cadence. T2 and T4 use the 10-kind appendix aggregate; Windows 11 rows are left `null` for the lead.

| # | Metric | Baseline (`f8ef9a910`) | With fixes (`94a85d576`) | Target (Linux) | Met | Floor stopping missed target and what crosses it |
|---|---|---:|---:|---:|:---:|---|
| T2 | 1 session, 10 kinds, p95, first edit included (probed / unprobed) | 300.2 / 288.3 ms | 145.8 / 133.4 ms | <= 80 ms | No | 20% of turn hooks are `PostToolUse:Edit` and `PostToolUse:Write` (124.5 to 156.8 ms probed, 118.9 to 149.7 ms unprobed), so p95 lands on them. See T3 floor below; cutting single-file rule evaluation to ~15 ms crosses 80 ms. |
| T3 | Edit and Write checks, p95 (total / daemon p50 / daemon p95) | 339.1 / 238.6 / 296.2 ms (unprobed 318.4 ms) | 149.4 / 101.1 / 113.4 ms (unprobed 136.0 ms) | <= 60 ms | No | Measured floor on 1 edited TS file across 66 file-local rules: ~33 ms outside the rule engine (17.5 ms Node spawn + 10.0 ms T5 + 2.5 ms connect + 3.4 ms answer) + ~15 to 20 ms daemon JS/SQLite/IPC + ~67 to 80 ms native evaluation (51 to 64 ms single-threaded `main:wait` over 763 Datalog strata at ~65 to 85 us/stratum). Crossing 60 ms requires both (1) AOT-compiled (`rerail-rr-aot`) or policy-partitioned parallel file-local evaluation (~10 to 15 ms native) and (2) removing per-hook Node spawn + `/api/presentation` & `/healthz` pre-send (~33 ms to < 5 ms). |
| T3-first | Session's first `PreToolUse:Edit` (1-session probed / unprobed; 4-sessions p95) | 1,530.4 / 1,059.8 ms; 1,260.4 ms (4s) | 52.6 / 41.1 ms; 58.6 ms (4s), 55.5 ms (8s) | < 150 ms | Yes | Met (21x to 29x drop). Workspace open starts `.rerail` warmup without blocking `PreToolUse:Edit`. |
| T4 | 8 sessions at once, median / p95 (`Stop` p50 / p95) | 59.6 / 1,536.9 ms (`Stop` 1,536.9 / 3,030.4 ms) | 38.3 / 138.8 ms (`Stop` 57.2 / 121.7 ms) | <= 40 / 150 ms | Yes | Met on both median and p95 (11.1x aggregate p95 drop; 25x `Stop` p95 drop). |

## 1-session per-hook breakdown (10 turns, 2,000 files, 20 worktrees)

All figures are milliseconds (`p50 / p95`). Stage columns show `p50` from the final probed run (`94a85d576`).

| Hook kind | N | Baseline probed | Baseline unprobed | Fixes probed | Fixes unprobed | Proc start | Mod load | Pre-send (`pres` + `hz`) | T5 | Connect | Queue | Daemon work (p50 / p95) | Answer back |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| SessionStart | 1 | 190.6 / 190.6 | 132.6 / 132.6 | 129.8 / 129.8 | 117.8 / 117.8 | 16.4 | 1.8 | 32.8 (14.5+1.1) | 34.7 | 2.2 | 0.1 | 70.8 / 70.8 | 5.4 |
| UserPromptSubmit | 10 | 51.1 / 56.4 | 43.4 / 50.1 | 35.9 / 46.6 | 34.3 / 41.7 | 17.7 | 2.0 | 7.9 (4.7+3.5) | 9.9 | 2.4 | 0.0 | 2.8 / 11.6 | 2.3 |
| PreToolUse:Read | 10 | 50.6 / 61.6 | 43.8 / 54.7 | 37.8 / 57.0 | 33.8 / 43.6 | 17.7 | 2.0 | 8.0 (4.9+3.8) | 10.1 | 2.4 | 0.0 | 3.7 / 11.3 | 2.7 |
| PostToolUse:Read | 10 | 45.6 / 58.2 | 41.2 / 49.0 | 36.4 / 40.0 | 32.2 / 38.2 | 16.9 | 2.1 | 7.6 (4.7+3.6) | 9.7 | 2.5 | 0.1 | 3.4 / 7.5 | 3.2 |
| PreToolUse:Edit | 10 | 54.0 / 1,530.4 | 44.4 / 1,059.8 | 37.4 / 52.6 | 34.2 / 41.1 | 17.5 | 2.0 | 8.4 (4.8+3.7) | 10.5 | 2.5 | 0.1 | 4.7 / 10.5 | 2.9 |
| PostToolUse:Edit | 10 | 276.2 / 339.1 | 261.7 / 288.3 | 141.8 / 156.8 | 131.5 / 149.7 | 17.8 | 2.1 | 7.8 (4.7+3.7) | 10.0 | 2.6 | 0.1 | 109.2 / 117.1 | 3.4 |
| PreToolUse:Write | 10 | 46.8 / 62.1 | 39.1 / 53.3 | 35.9 / 48.6 | 34.3 / 40.2 | 16.8 | 2.0 | 7.8 (4.7+3.7) | 9.8 | 2.4 | 0.0 | 4.2 / 5.8 | 2.4 |
| PostToolUse:Write | 10 | 276.6 / 359.4 | 274.2 / 345.4 | 124.5 / 146.4 | 118.9 / 129.8 | 17.2 | 2.1 | 8.1 (4.9+3.8) | 10.2 | 2.4 | 0.0 | 92.4 / 113.3 | 3.5 |
| PreToolUse:Bash | 10 | 47.1 / 59.4 | 49.3 / 56.5 | 36.8 / 41.8 | 34.8 / 40.7 | 17.6 | 2.1 | 7.4 (4.5+3.4) | 9.3 | 2.4 | 0.0 | 3.5 / 6.3 | 2.6 |
| PostToolUse:Bash | 10 | 48.5 / 54.6 | 44.7 / 61.5 | 38.1 / 44.9 | 37.7 / 40.8 | 17.5 | 2.0 | 7.6 (4.7+3.6) | 9.7 | 2.4 | 0.0 | 5.5 / 7.4 | 2.6 |
| Stop | 10 | 68.6 / 408.5 | 71.4 / 350.2 | 56.9 / 549.5 | 54.5 / 540.6 | 17.1 | 2.1 | 8.1 (4.8+3.7) | 10.1 | 2.5 | 0.1 | 24.3 / 517.2 | 3.1 |
| SessionEnd | 1 | 90.5 / 90.5 | 79.0 / 79.0 | 62.5 / 62.5 | 69.5 / 69.5 | 17.9 | 1.9 | 22.3 (4.4+0.8) | 24.2 | 2.7 | 0.1 | 13.8 / 13.8 | 3.8 |
| **Appendix 10 kinds** | 100 | **53.8 / 300.2** | **48.3 / 288.3** | **38.7 / 145.8** | **36.3 / 133.4** | **17.5** | | | **10.0** | | | | |
| **All 12 kinds** | 102 | **54.0 / 300.2** | **49.0 / 288.3** | **39.0 / 145.8** | **36.7 / 133.4** | **17.5** | | | **10.0** | | | | |

Note on `Stop` turn 1 max/p95 in 1-session (549.5 ms): turn 1's `Stop` waits for the first background `.rerail` warmup check to finish so turn end still reads every file (`docs/in-session-surfaces.md:225`), instead of blocking turn 1's `PreToolUse:Edit` for 1,530.4 ms. Steady `Stop` median is 56.9 ms (54.5 ms unprobed).

### First edit apart (1-session, turn 1 vs steady turns 2 to 10)

| Metric | Baseline probed (`f8ef9a910`) | Baseline unprobed | Fixes probed (`94a85d576`) | Fixes unprobed |
|---|---:|---:|---:|---:|
| `PreToolUse:Edit` turn 1 | 1,530.4 ms | 1,059.8 ms | 52.6 ms | 41.1 ms |
| `PreToolUse:Edit` steady (p50 / p95) | 54.0 / 61.6 ms | 44.4 / 50.1 ms | 37.4 / 44.3 ms | 34.2 / 36.1 ms |
| `PostToolUse:Edit` turn 1 (total / daemon) | 339.1 / 296.2 ms | 250.8 ms | 60.8 / 23.2 ms | 51.8 ms |
| `PostToolUse:Edit` steady (total p50/p95; daemon p50/p95) | 276.2 / 317.5; 240.1 / 279.4 ms | 262.0 / 288.3 ms | 144.2 / 156.8; 111.1 / 117.1 ms | 133.4 / 149.7 ms |
| `PostToolUse:Write` turn 1 (total / daemon) | 359.4 / 303.1 ms | 240.0 ms | 46.6 / 8.9 ms | 42.9 ms |
| `PostToolUse:Write` steady (total p50/p95; daemon p50/p95) | 276.6 / 300.2; 236.8 / 261.6 ms | 275.0 / 345.4 ms | 127.6 / 146.4; 93.2 / 113.3 ms | 119.8 / 129.8 ms |

## 4-sessions and 8-sessions breakdowns (8 turns per session)

All figures are milliseconds (`p50 / p95`).

| Hook kind | 4s Baseline total | 4s Fixes total | 4s Fixes daemon | 8s Baseline total | 8s Fixes total | 8s Fixes daemon |
|---|---:|---:|---:|---:|---:|---:|
| SessionStart | 88.9 / 166.1 | 70.2 / 127.9 | 20.5 / 70.6 | 140.5 / 176.5 | 76.3 / 128.2 | 21.0 / 73.7 |
| UserPromptSubmit | 48.2 / 61.7 | 34.9 / 48.4 | 3.0 / 7.9 | 48.5 / 72.7 | 34.6 / 53.6 | 2.7 / 10.3 |
| PreToolUse:Read | 49.3 / 61.5 | 36.9 / 46.5 | 3.6 / 9.0 | 51.9 / 100.4 | 35.8 / 51.1 | 3.4 / 11.0 |
| PostToolUse:Read | 48.3 / 63.0 | 35.9 / 44.0 | 3.3 / 7.5 | 51.4 / 85.8 | 35.1 / 44.8 | 2.9 / 7.5 |
| PreToolUse:Edit | 51.9 / 921.9 | 39.3 / 55.8 | 4.9 / 9.6 | 55.2 / 144.9 | 37.3 / 53.4 | 4.4 / 11.9 |
| PostToolUse:Edit | 280.9 / 341.1 | 136.9 / 159.6 | 104.9 / 124.3 | 267.8 / 335.3 | 137.4 / 152.8 | 105.2 / 119.2 |
| PreToolUse:Write | 52.9 / 117.8 | 38.4 / 43.5 | 5.0 / 9.1 | 52.4 / 114.9 | 36.1 / 50.0 | 4.0 / 9.7 |
| PostToolUse:Write | 245.6 / 374.2 | 126.5 / 148.1 | 92.5 / 110.0 | 245.0 / 309.5 | 124.8 / 141.6 | 92.6 / 107.4 |
| PreToolUse:Bash | 52.9 / 137.6 | 36.8 / 50.3 | 3.6 / 10.1 | 53.7 / 99.2 | 35.8 / 51.6 | 3.6 / 11.2 |
| PostToolUse:Bash | 58.0 / 542.2 | 39.4 / 53.4 | 5.8 / 11.5 | 58.5 / 1,038.8 | 37.9 / 55.8 | 5.8 / 20.3 |
| Stop | 171.8 / 1,391.2 | 58.8 / 520.9 | 26.6 / 484.4 | 1,536.9 / 3,030.4 | 57.2 / 121.7 | 24.8 / 83.0 |
| SessionEnd | 71.1 / 87.4 | 55.5 / 71.6 | 5.3 / 17.1 | 72.8 / 95.1 | 52.7 / 64.1 | 4.3 / 19.3 |
| **Appendix 10 kinds** | **57.9 / 394.4** | **40.6 / 147.0** | | **59.6 / 1,536.9** | **38.3 / 138.8** | |
| **All 12 kinds** | **59.4 / 394.4** | **41.0 / 147.0** | | **60.4 / 1,536.9** | **38.5 / 138.8** | |
| **First `PreToolUse:Edit` (turn 1 p50 / p95)** | **513.5 / 1,260.4** | **42.0 / 58.6** | | **143.9 / 1,171.3** | **48.5 / 55.5** | |
| **T3 Edit+Write (total p50/p95; daemon p50/p95)** | **264.2 / 364.6; 221.6 / 324.7** | **131.5 / 155.6; 99.1 / 117.2** | | **259.2 / 315.5; 218.0 / 275.0** | **132.3 / 151.9; 100.4 / 116.7** | |

## Native `RERAIL_TIMELINE` phases and daemon CPU

### Native phases (`RERAIL_TIMELINE=1`, total CPU across scenario)

| Phase | 1s Baseline | 1s Fixes (`94a85d576`) | Change | 4s Baseline | 4s Fixes (`94a85d576`) | Change |
|---|---:|---:|---:|---:|---:|---:|
| `main:combine` | 4.985 s (64) | 0.721 s (58) | 6.9x faster | 15.492 s (150) | 1.811 s (138) | 8.6x faster |
| `main:prepare` | 2.657 s (64) | 0.986 s (58) | 2.7x faster | 5.661 s (150) | 1.832 s (138) | 3.1x faster |
| `main:wait` | 4.311 s (136) | 2.568 s (104) | 1.7x faster | 10.186 s (302) | 6.741 s (287) | 1.5x faster |
| `sources:wait` | 1.626 s (104) | 0.157 s (8) | 10.4x faster | 5.271 s (302) | 0.640 s (32) | 8.2x faster |
| `sources:stats` | 0.528 s (46) | 0.023 s (2) | 23.0x faster | 2.429 s (136) | 0.106 s (8) | 22.9x faster |
| `main:cross` | 0.592 s (64) | 0.454 s (58) | 1.3x faster | 1.677 s (150) | 1.360 s (138) | 1.2x faster |
| `main:constants` | 0.255 s (64) | 0.014 s (58) | 18.2x faster | 0.680 s (150) | 0.021 s (138) | 32.4x faster |
| `main:write` | 0.219 s (64) | 0.018 s (58) | 12.2x faster | 0.610 s (150) | 0.061 s (138) | 10.0x faster |

### Daemon CPU profile summary

| Scenario | Baseline active CPU / idle% | Fixes active CPU / idle% | Reduction |
|---|---:|---:|---:|
| 1-session | 2,491.0 ms (92.8% idle) | 1,480.1 ms (94.9% idle) | -40.6% |
| 4-sessions | 6,910.3 ms (77.1% idle) | 3,968.1 ms (83.3% idle) | -42.6% |
| 8-sessions | 12,967.5 ms (68.5% idle) | 7,383.8 ms (70.6% idle) | -43.1% |

In 8-sessions, `loadRuleCatalog` dropped from 1,798.5 ms (19.7% of active daemon CPU before `fix/rule-catalog-stamp-cache`) to 226.4 ms, with `rerailFilesUnchanged` dropping from 1,446.9 ms to 0.4 ms.

## Root causes, fixes, baseline overlaps, and red-first proofs

| Branch (commit) | Root cause (`file:line`) | Smallest fix | Baseline files touched | Red-first test and mutant proof |
|---|---|---|---|---|
| `fix/rule-file-sha256-stamp-cache` (`53ca152d4`) | `src/engine/rr/rr-rule-reads.ts:94` (`ruleFileSha256`) opened, read, and SHA-256 hashed every active `.rerail` file and include on every Edit/Write check. | Bounded LRU cache keyed by path and `(dev, ino, size, mtimeNs, ctimeNs)` via `statSync(..., { bigint: true })` for settled regular files past the 2 s racy window. | None | `test/engine/rr/rr-rule-file-stamp-cache.test.ts`: red 200 opens/reads across 20 checks of 10 files; green 10/10; 8/8 mutants killed. |
| `fix/native-policy-parse-and-prepare-cache` (`8a70830c6`) | `native/src/code_rule_dsl/tools.rs:398-445` and `rr_host/run.rs:200-204` re-read policy files, phase-0 includes/seeds, component scans, and `Prepared` metadata on every check. | Session-scoped bounded caches (`policy_texts`, `text_seeds`, `component_scans`) keyed by file stamp, lazy `TextRead`, cached `Prepared::{verified_sessions, static_prep, run_prep}`, fast-return empty diagnostics. | None | `rr_host::tests::session_caches_policy_reads_and_re_reads_on_policy_or_include_change`: red re-read policies on repeat checks; green; 4/4 mutants killed. |
| `fix/incremental-corpus-and-slot-concurrency` (`8fd33b6c9`) | `native/src/code_rule_dsl/rr_host/run.rs:66` walked the full 2,000-file corpus on every cross-file run; `src/engine/rr/rr-run-slots.ts:173,273` serialized all runs globally (`maxConcurrent = 1`). | Per-checkout `BoundedCorpora` in `session.rs` updated incrementally from `changedFiles`; skip `phases::sources` when no `sources__*` decl and `phases::wanted` empty; reuse cached doc digests; JS `changedFiles` coalescing and bounded `RrRunSlots` concurrency. | `src/engine/rr/rr-checkout-runs.ts`, `rr-checkout-session.ts`, `rr-edit-checks.ts` | `rr_host::tests::run_kept_incremental_changed_files_skips_unchanged_reads_and_matches_full_run` + `test/engine/rr/rr-incremental-corpus-and-slots.test.ts`: red full corpus walks + serial slots; green; 13/13 mutants killed. |
| `fix/non-blocking-session-open` (`b39b2f0c0`) | `src/engine/rr/rr-checkout-runs.ts:70,123-134` blocked `open()` for up to `OPEN_WAIT_MS` (5,000 ms) while `.rerail` calibrated, holding turn 1's `PreToolUse:Edit` for 1,260 to 1,530 ms. | Add `waitMs` parameter to `open(waitMs = OPEN_WAIT_MS)` and call `open(0)` from `code-rule-enforcer.ts` so warmup runs in the background while keeping the 1 s edit wait (`docs/in-session-surfaces.md:193`) and turn-end settle (`:225`). | `src/engine/rr/rr-checkout-runs.ts` | `test/engine/rr/rr-non-blocking-open.test.ts`: red blocked for 500 ms before returning; green 5/5; 3/3 mutants killed. |
| `fix/native-retired-outputs-and-bounded-state` (`95688405d`) | `native/src/code_rule_dsl/logic/plan/corpus/session.rs` and `content_store/observe.rs` kept retired deleted output folder entries in `stacks`, `written`, and `Observer.own_outputs`, and left `groupings`, `phases`, `cross`, `stats`, and `phase_exports` unbounded. | Prune missing retired output folders from `Session` and `Observer`, bound `groupings`/`phases` (`LruMap`), `cross`/`stats` (`ProgramsKept`), and `phase_exports`. | None | `rr_host::tests::session_prunes_retired_output_folders_and_bounds_per_policy_state` + `observe::tests`: red unbounded growth (`stacks=20`, `own_outputs=20`); green; 4/4 mutants killed. |
| `fix/native-session-hot-path-caches` (`f864f5795`) | Warm native checks missed thread-local `SESSION_PLANS`/`SESSION_MEMO` across Node's libuv worker threads, rebuilt `Placed::normalized` 3x per check, cloned the combined `front::Program` and recomputed `constants::foldable`, reopened `rerail-images` SQLite on compiled vocabularies, ran full cross setup when `cut.strata.0 == 0`, and parsed all policy message templates on 0 findings. | Share bounded `SessionPlans` and `derived::Memo` on `session::Handle`; cache `Placed::normalized` on `program_image::Store`; share `CombinedEntry` via `Arc` with cached `foldable` and guest world; skip `image_store()` when `Vocabulary::is_compiled()`; fast-path clean `cut.strata.0 == 0` cross checks; lazily parse message templates only when diagnostic rows are non-empty. | None | `rr_host::tests::session_reuses_plans_normalized_versions_and_skips_empty_cross_and_templates`: red 0 plan/derived reuse + redundant work on warm runs; green; 8/8 mutants killed. |
| `fix/rule-catalog-stamp-cache` (`b9de39bce`) | `src/engine/catalog/rule-catalog.ts:186,533,564` re-read `package.json` files in `activeCoreVersion` and `installedPackDirectories`, ran `packDirectoriesOnDisk` twice, and rebuilt a Set + 20 KB string while `statSync`-ing all 195 `.rerail` files in immutable registry packs on every hook (1,798.5 ms in 8-sessions). | Cache `PACKAGE_ROOT` core version once, stamp-cache `current/package.json`, defer `installedPackDirectories` to cache miss, and check precomputed `RerailFileStamp` entries in place for local-folder packs (`localSource.kind === "folder"`) while registry packs rely on `installedStamp` and check-time `unchangedRules`. | None | `test/engine/catalog/rerail-rules/rerail-catalog-stamp-cache.test.ts`: red 30 `readFileSync` calls + 50 registry `.rerail` `statSync` calls across 10 warm hits; green 50/50 catalog tests; 8/8 mutants killed. |

## Measured floor on missed targets (T2 and T3)

On a warm `PostToolUse:Edit` or `PostToolUse:Write` of a single TypeScript file (1-session `94a85d576`: `PostToolUse:Edit` 141.8 / 156.8 ms probed, 131.5 / 149.7 ms unprobed; `PostToolUse:Write` 124.5 / 146.4 ms probed, 118.9 / 129.8 ms unprobed):

1. **Outside the rule engine (~33 to 36 ms p50)**: Node process start (17.2 to 17.8 ms) + T5 module load and parallel `/api/presentation` & `/healthz` pre-send (10.0 to 10.2 ms) + socket connect (2.4 to 2.6 ms) + answer back (3.4 to 3.5 ms).
2. **Daemon JS + IPC + audit SQLite (~15 to 20 ms p50)**: event routing, `unchangedRules` stamp verification, SQLite audit row writes (`prepareOneTimeQuery`), JSON IPC round-trip to the persistent `rr-child` workers, and response formatting.
3. **Inside the native file-local worker (~67 to 80 ms wall)**: `RERAIL_TIMELINE` and `RERAIL_PROFILE` on the 66 file-local TypeScript/JavaScript/complexity rules over 1 edited file show:
   - `main:combine`: 1.7 ms; `main:constants`: 0.0 ms; `main:prepare`: 3.8 ms; `main:write`: 0.3 ms; `main:stats`: 0.9 ms; `main:cross`: 7.8 to 8.6 ms.
   - `main:wait`: **50.9 to 63.2 ms wall** on 1 CPU thread (1 document = 1 chunk = 1 Rayon task), executing **763 sequential native Datalog strata** (~65 to 85 us per stratum for `setfix::open`, `issue::Board`, and join dispatch).

What crosses the remaining targets:
- **T2 (<= 80 ms)**: cutting native single-file evaluation of the 66 file-local rules from ~67 to 80 ms down to ~10 to 15 ms, either by enabling AOT-compiled rule tiers (`rerail-rr-aot`, which eliminates per-stratum interpreter dispatch) or by partitioning independent file-local policies across worker threads when checking a single file.
- **T3 (<= 60 ms)**: requires both the native single-file speedup above AND removing the ~33 to 36 ms per-hook Node process spawn and `/api/presentation` + `/healthz` round-trips (posted-hook route or compiled thin hook client).

## Verification and caveats

- **Checks green on `94a85d576`**:
  - `npm run check`: 11/11 checks passed (`tsc --noEmit`, `check:boundaries`, `check:structure` 25/25, `check:windows-paths`, `check:owned-builtins`, `check:folder-removal`, `check:internal-refs`, `check:node-structures`, `check:pins`, `check:ci-paths`, `check:install-scripts`).
  - Targeted JS tests (25 files): 20 files under `test/engine/rr/` (all except `react-pack-scale.test.ts` and pre-existing container PID-1 race `rr-runner.test.ts:301`), `test/engine/catalog/rerail-rules/{rerail-catalog-stamp-cache,rerail-pack-rules}.test.ts`, `test/engine/catalog/installed-packs.test.ts`, and `test/engine/code-rule/{code-rule-enforcer-mechanical,code-rule-dsl-catalog}.test.ts`: 768 passed, 1 skipped (platform), 0 failed.
  - Native checks on `2d4398416` (identical native code to `94a85d576`): `cargo clippy -p rerail-store -p rerail-logic -p rerail-engine --lib --no-default-features --features "<17 non-SQL langs>,test-hooks" -- -D warnings` clean (0 warnings); `code_rule_dsl::rr_host::tests::` 50/50 passed; `corpus::session::tests::` 18/18 passed (1 ignored); `rerail-store` `observe::tests::` 18/18 passed.
  - All 48 deciding-line mutants across the 7 fix branches were killed (8 + 4 + 13 + 3 + 4 + 8 + 8 = 48/48).
- **Caveats for CI and lead**:
  - **Missing Git LFS objects in offline container**: `native/grammars/tree-sitter-sql/src/parser.generated.c.gz`, `native/src/code_rule_dsl/value/names/names.bin`, `native/models/model2vec/model.safetensors`, and pack fixture datasets (`npm run fixtures:pull`) are unpulled Git LFS pointers in this container. Local release builds excluded `lang-sql` and used a locally generated `names.bin` (restored to its LFS pointer before committing); benchmarks loaded a matching synthetic model via `RERAIL_MODEL_PATH`. CI must run full `npm run build:native` (with `lang-sql` and real LFS objects), `npm run fixtures:pull`, and the full Rust/TS suites on Linux and Windows 11.
  - **Pre-existing container test issues (untouched files)**: `test/engine/rr/rr-runner.test.ts:301` (`the runner's child > ends itself...`) times out in this container due to PID-1 reparenting before `rr-child.ts` finishes booting and starts `PARENT_WATCH`; `test/harness/hook-entries.test.ts:81` and the model2vec LFS test in `checkout-code-rule-router.test.ts` fail offline without LFS/network.
  - **Windows 11 measurements**: not run on this Linux seat (`null` in return JSON); the lead runs `benchmark/hook-latency/measure.ts` on Windows 11 against `baseline_sha` (`f8ef9a910`) and `neon-hooks-engine` tip.
