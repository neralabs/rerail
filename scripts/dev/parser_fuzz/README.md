# Parser and tape fuzzing

Run these commands from the repository root.

## Closed-loop TDD workflow

Every bug discovered by fuzzing becomes a permanent regression testcase AND a mutation seed for future runs:

1. **Inspect findings** (deduplicated by signature, prioritizing crashes, OOMs, and timeouts):
   ```sh
   scripts/dev/fuzz-parsers --triage --out "$HOME/.local/state/rerail/parser-fuzzing"
   # or: just fuzz-triage
   ```
2. **Minimize a large reproducer** with delta-debugging (lines -> tokens -> bytes, preserving signature):
   ```sh
   scripts/dev/fuzz-parsers --minimize <finding-input> --dialect <lang>
   ```
3. **Promote the reproducer** to `native/crates/tests_tape/src/code_rule_dsl/tape/fuzz_regressions.jsonl`:
   ```sh
   scripts/dev/fuzz-parsers --promote <finding-input> --dialect <lang> --id <slug> --issue "<why>"
   ```
4. **Run the failing test (red)** and **fix the parser (green)**:
   ```sh
   just fuzz-regressions <slug>
   just fuzz-scaling   # runs regressions + adversarial linear-scaling + budget/control-byte suites
   ```
5. **Track performance & fallback rates** across the corpus:
   ```sh
   just fuzz-fallbacks
   ```
6. **Commit and keep fuzzing**:
   - The continuous campaign automatically syncs newly checked-in entries from `fuzz_regressions.jsonl` into each target's `seeds/` directory on the next turn so mutations explore around every fixed bug.
   - Committing moves `git rev-parse HEAD`, which automatically un-holds any targets that were held on the previous revision.

## Hardening, performance oracles, & nightly sanitizers

- **Overflow checks (NE-5)**: the instrumented fuzz build enables `-C overflow-checks=on` in every instrumented parser, tape, reader, and regex crate so integer underflows/overflows panic immediately as `crash-*` artifacts.
- **Time, memory, & linear-work oracles (NE-1..NE-4)**:
  - libFuzzer runs with `-timeout=5` and `-rss_limit_mb=2048`, streaming `crash-*`, `oom-*`, `timeout-*`, and `slow-unit-*` artifacts back into `<out>/<target>/findings/<attempt>/`.
  - Every `Target::File` callback enforces a **linear-work oracle** via counting `budget()` ticks (catching `O(n²)` and `O(2^d)` backtracking in milliseconds on small inputs) and randomly exercises early budget cancellation.
  - File targets allow control bytes (`\0`, `\x0b`, `\x0c`, `\x1b`) to catch lexer sentinel bugs.
  - The `rr` target also exercises full `.rerail` rule lowering (`RrFile::read` -> `lower_module_in_written`), and `literal-regex` exercises `rerail_facts_base::code_rule_dsl::text::check_regex_compile` (verifying the 10 MiB Thompson NFA limit).
- **`.bitlex`-generated AOT parser targets (`aot-json`, `aot-kotlin`, `aot-python`, `aot-rr`, `aot-uglycl`)**:
  - `build.py` instruments all five generated AOT crates (`rerail-json-aot`, `rerail-kotlin-aot`, `rerail-python-aot`, `rerail-rr-aot`, `rerail-uglycl`) with LLVM edge counters and `-C overflow-checks=on`.
  - Each `aot-*` target checks tier-1 serial (`lex`) vs. parallel chunked (`lex_chunked` across 1/2/3-block chunk edges) parity, Python `strata` SIMD lexer parity, `.rerail` CPU (`parse`) vs. device single-loop (`parse_loop`) parity, full format-16 tape round-trip & oracle parity against tree-sitter (or `.rerail` lean / UglyCL structural invariants), and valid-vs-malformed fallback rates.
  - Existing full-target continuous campaigns automatically adopt newly added `aot-*` targets on resume and bootstrap their corpora from the corresponding language corpora.
- **Per-language dictionaries, wide lines, & smart campaign scheduling**:
  - `dictionaries.py` auto-generates a libFuzzer `-dict=dict.txt` per target from each `*_lean` crate's lexer tables plus shared Unicode/delimiter/backtracking tokens.
  - Every 4th turn on file targets raises `max_len` to 131,072 bytes to stress `u16::MAX` column/delta/offset boundaries.
  - After every target finishes its first pass, `campaign.py` weights target visits by recent coverage velocity (`delta_edges`) + staleness fairness, and runs `-merge=1` corpus distillation every 8 turns per target to keep corpus startup fast.
  - Each turn deduplicates diagnostic findings by normalized signature (up to 16 distinct signatures per turn) and tracks valid-vs-malformed fallback rates (`just fuzz-fallbacks`).
- **Nightly ASan + UBSan corpus replay**:
  ```sh
  just fuzz-asan-replay --farm        # packages all persisted corpora and replays on a Linux farm host under ASan + UBSan
  just fuzz-asan-replay --dry-run     # inspect input counts without building
  ```

## Background fuzzing for the build farm

`scripts/dev/fuzz-background` separates compiling the instrumented binary from running libFuzzer so a build farm or host scheduler can start and preempt CPU fuzzing in milliseconds without running `cargo`, holding GPU resources, or losing progress.

### 1. Build and cache the binary (outside `target/`)

```sh
scripts/dev/fuzz-background build --json
```

- Compiles the instrumented test binary at `nice -n 19` with `--features test-hooks` (keeping the configured compiler wrapper).
- Copies the executable atomically into `~/.cache/rerail-parser-fuzz/<checkout-hash>/bin/fuzzer-<rev>-<sha256>` (override with `--cache-dir` or `RERAIL_FUZZ_CACHE_DIR`), keeping the last 2 binaries so `scripts/dev/clean-target` and ordinary builds never remove or overwrite a running fuzzer binary.
- Writes `<cache-dir>/current.json` atomically. Re-running `build` for the same `HEAD` is a `< 20 ms` cache hit (pass `--force` to rebuild dirty edits).

### 2. Run preemptible background workers

```sh
state="$HOME/.local/state/rerail/parser-fuzz-bg"
scripts/dev/fuzz-background run \
  --state "$state" \
  --workers 2 \
  --no-build \
  --allow-stale \
  --stop-on-eof \
  --json-events
```

- **Fast startup**: runs libFuzzer workers directly against `<state>/<target>/{corpus,seeds,findings/<attempt>}` without invoking `cargo` or zipping corpora. Seed sync is skipped when `HEAD` and `fuzz_regressions.jsonl` have not changed since the last run.
- **CPU-only by default**: runs all 64 CPU libFuzzer targets (`file`, `fragment-*`, `literal-*`, `tape`, `tree-*`, `aot-*`) and excludes `reader-vector`/`reader-metal`/`reader-cuda` so background work never touches the GPU or spawns `cargo test`.
- **Priority**: raises its own process to `nice 19` (and `ionice -c 3` on Linux when available) so every libFuzzer child inherits idle priority without a wrapper subprocess.
- **Multi-worker safety**: `--workers N` schedules `N` disjoint targets concurrently (never double-booking a target) and shares `campaign.sqlite3` in SQLite WAL mode. All existing `fuzz-parsers --status/--triage/--fallbacks/--minimize/--promote` commands read the same state directory directly.

### 3. Instant preemption & signal contract

All libFuzzer child processes stay in the **same process group** as `fuzz-background` and run with `-handle_term=1 -handle_int=1 -handle_usr1=1`:

| Preemption trigger | Behavior | Expected stop time | Exit code |
|---|---|---|---|
| `kill -TERM <pid>` / `SIGINT` / `SIGHUP` | Sends `SIGUSR1` to every live worker, waits up to `--stop-grace` (default `1.5s`), escalates stragglers to `SIGTERM` (`0.25s`) then `SIGKILL`, flushes `summary.json` and SQLite rows as `paused` | Typically `50–250 ms` (hard-bounded `< 2s`) | `0` |
| `killpg(<pgid>, SIGTERM)` (e.g. `farm-agent`) | Runner and all libFuzzer workers receive `SIGTERM` simultaneously; workers flush `summary.json` via `atexit` (`try_lock`, deadlock-free); runner finalizes SQLite as `paused` | Typically `50–250 ms` (hard-bounded `< 2s`) | `0` |
| Closing stdin (`--stop-on-eof`) | EOF watcher triggers the same graceful shutdown when the supervisor closes the pipe or crashes | Typically `50–250 ms` (hard-bounded `< 2s`) | `0` |
| `scripts/dev/fuzz-background stop --state DIR` | Idempotent stop (writes `stop.request`, sends `SIGTERM`, waits up to `--timeout`, escalates to `SIGKILL` on PGID if stuck) | Typically `50–250 ms` | `0` |
| `killpg(<pgid>, SIGSTOP)` / `SIGCONT` | Entire process tree freezes/thaws immediately; active-time & stall timers bound tick deltas (`<= 2s`) so paused time never causes false timeouts | Instant | stays running |
| `killpg(<pgid>, SIGKILL)` | Runner and every libFuzzer child die immediately with **zero orphans**; corpus & findings are already atomically on disk and the next `run` recovers `running` rows cleanly | Instant | killed |

Exit codes for `fuzz-background run`:
- `0`: stopped cleanly (preempted, `--max-seconds` reached, or `stop.request`/`pause.request`)
- `75` (`EX_TEMPFAIL`): `--no-build` was specified and no usable cached binary is ready (run `fuzz-background build` or pass `--allow-stale`)
- `73`: another fuzzer instance already holds the lock on `--state`
- `2`: invalid arguments or unrecoverable error

### 4. Register as a build-farm idle job

The build farm's `idle` system runs a registered command on every idle host from a pushed GitHub commit, automatically pausing (`SIGSTOP`/`SIGCONT`) when other work runs, stopping (`SIGTERM`) on leases or memory pressure, and pulling `work/out/` every 5 minutes.

1. Push the branch so farm hosts can fetch the commit from GitHub:
   ```sh
   git push
   ```
2. Register `scripts/dev/fuzz-background idle` (use `--os any` when macOS hosts have Homebrew `llvm`, or `--os linux`; `--memory 6` requires 10 GB free with the farm's 4 GB headroom, skipping 6 GB VMs):
   ```sh
   ~/.local/share/rerail-farm/idle register parser-fuzz --os any --memory 6 --follow -- \
     python3 scripts/dev/fuzz-background idle
   ~/.local/share/rerail-farm/idle plan
   ~/.local/share/rerail-farm/idle place
   ```
3. What `fuzz-background idle` handles automatically on each host:
   - Stores SQLite state in `$RERAIL_FARM_IDLE_DIR/state` and the cached instrumented binary in `$RERAIL_FARM_IDLE_DIR/cache` (outside `CARGO_TARGET_DIR` and `work/out/`).
   - Auto-sizes worker count from `$RERAIL_FARM_IDLE_HOST_CORES` (`2..8` workers at `1024 MB` RSS limit each) so multi-core hosts stay well above the farm's `5%` starvation floor while using modest RAM.
   - Disables libFuzzer's wall-clock `-timeout` and `-report_slow_units` (`-timeout=0 -report_slow_units=0`) by default because `farm-agent` freezes idle jobs with `SIGSTOP`/`SIGCONT` for 30–600 s (which advances libFuzzer's wall clock and would trigger false timeouts or `slow-unit-*` files on thaw); deterministic linear-work budgets in the parser driver and `fuzz-background`'s `SIGSTOP`-safe active idle watchdog catch real hangs instead.
   - Diversifies the starting PRNG seed and initial target rotation per host so parallel farm hosts explore distinct targets and mutation streams.
   - Exports only immutable SHA-1/SHA-256-verified `corpus/` entries, `findings/`, and a compact `summary.json` into `$RERAIL_FARM_IDLE_DIR/out` (automatically pulled by `idle` every 5 minutes into `~/.local/state/rerail-farm/idle/parser-fuzz/<host>/`).
   - Ingests any corpora pushed with `idle push parser-fuzz <dir>` from `$RERAIL_FARM_IDLE_DIR/in`.
   - Stops cleanly with exit `0` in `< 100 ms` on `SIGTERM` or `$RERAIL_FARM_IDLE_DIR/shutdown`.
4. Collect pulled farm results into a local campaign directory and triage:
   ```sh
   ~/.local/share/rerail-farm/idle pull parser-fuzz
   scripts/dev/fuzz-background collect --idle-name parser-fuzz --to "$HOME/.local/state/rerail/parser-fuzzing"
   scripts/dev/fuzz-parsers --triage --out "$HOME/.local/state/rerail/parser-fuzzing"
   ```

### 5. Inspect and merge state directly

```sh
scripts/dev/fuzz-background status --state "$state" --json
scripts/dev/fuzz-background stop --state "$state" --json
scripts/dev/fuzz-background merge --from "$host_state" --to "$central_state" --json
```

`merge` and `collect` verify SHA-1/SHA-256 digests and copy newly discovered `corpus/` inputs and `findings/` into `--to` atomically without colliding attempt directories.

## Run a continuous campaign

Choose a directory on a persistent disk. On macOS, this command starts the campaign as a user service.

```sh
state="$HOME/.local/state/rerail/parser-fuzzing"
nice -n 19 scripts/dev/fuzz-parsers --continuous --launchd --farm --out "$state"
```

The service starts at login and resumes after an unexpected exit. To run in a terminal on Linux or macOS, omit `--launchd`.
On the first start, add `--import-corpus OLD_DIRECTORY` for each prior campaign. The import keeps one copy of each coverage input per target.

```sh
scripts/dev/fuzz-parsers --status --out "$state"
scripts/dev/fuzz-parsers --pause --out "$state"
nice -n 19 scripts/dev/fuzz-parsers --continuous --launchd --out "$state"
```

The last command resumes a paused service. The farm setting, target order, time budget, and seed stay in the campaign database.
For a finite session, use `--turns N` in a terminal. To set the duration of each visit, supply `--turn-seconds N` at creation.

LLVM libFuzzer spends ten minutes mutating inputs per target visit by default. The timer starts after libFuzzer loads the corpus.
The worker sends new coverage inputs, findings, and counters to the coordinator about every five seconds.
Each checkpoint leaves the fuzzer running. A farm disconnect can lose work since the last checkpoint.
The worker stops a stalled driver after ten minutes without a new fuzz callback, including during corpus loading.
On recovery, the worker loads the saved corpus, uses a new random seed, and finishes the remaining time for that target.
LibFuzzer reconstructs its edge map from the corpus. Its in-memory mutation sequence starts anew.

The default schedule covers the file, fragment, literal, and tape targets. Seventeen expression grammars also have a `tree-LANGUAGE` target.
These targets mutate five-byte recipes for valid wide, balanced, nested, and mixed trees.
Each visit doubles the size limit, up to 1,048,576 children.
Python, Java, and Rust reach 65,536 nested groups. JSON reaches 32,768. Rerail stops at 192. The other expression targets reach 16,384.
The status output gives the greatest measured depth and child count for each target.

The tape target checks the Rust and Cranelift readers. Separate visits check newly retained tape inputs on the vector interpreter, vector JIT, Metal, and CUDA.
Each backend records the input hashes after a successful batch of up to 256 inputs. An unavailable device gets another visit on the next round.
An interrupted batch can repeat. Each backend skips the hashes it already checked.

`campaign.sqlite3` records each attempt, revision, target, time, and counters.
Each target keeps its seeds, coverage corpus, and findings in its own directory.
Findings use the attempt number to preserve the recipe tier and its diagnostic.
A parser disagreement increments the findings count. A failed worker test holds that target for the current revision. Other targets continue.

## Run the fuzzer

```sh
nice -n 19 scripts/dev/fuzz-parsers --out tmp/parser-fuzz --seed 19701
```

The default run covers the registered file, fragment, and literal parsers and the tape reader model. Rerail, Python, JSON, Java, and Rust run first. Each gets 10,000 executions. Each remaining target gets 2,000 executions. Use `--runs` and `--other-runs` to change these limits.

To run one target, add `--dialect java`, `--dialect fragment-jsx`, `--dialect literal-rustFormat`, or `--dialect tape`. Repeat the flag to select several targets.

To run on the build farm, add `--farm`. The default architecture is arm64. For the x86 JSON implementations, add `--farm-arch x86_64`.

```sh
nice -n 19 scripts/dev/fuzz-parsers --farm --out tmp/parser-fuzz --seed 19701
```

The farm runner returns the seeds, coverage corpus, findings, and logs to your output directory.
It also accepts `--resume`, `--replay`, and `--additional-seeds`.

The build uses the repository's Rust toolchain and LLVM's libFuzzer runtime. On Debian or Ubuntu, the runner can extract the runtime from the compiler-rt package into the user cache. On macOS, it checks the installed Clang resources, and Homebrew LLVM. To select an archive, set `LIBFUZZER_RUNTIME` to the path of the platform's `fuzzer_no_main` static archive.

## Seeds and replay

To inspect the starting corpus before the build, add `--prepare-only`. To add your own inputs, put them in a directory with one subdirectory per target. Pass the directory to `--additional-seeds`.

Each target keeps its starting inputs in `seeds/`. Its `seeds.json` records their origins, lengths, and SHA-256 hashes. The source catalog uses repository fixtures and source literals from parser tests. The tape model uses CPython and Blade Forte reference trees and tape block boundaries.

LibFuzzer saves inputs that add coverage in `corpus/`. To continue from that corpus, use the same output directory and a new random seed.

```sh
nice -n 19 scripts/dev/fuzz-parsers --out tmp/parser-fuzz --resume --seed 19702
```

Each run saves up to eight distinct disagreement inputs per target. Each input has a diagnostic. The runner replays each saved input in a new process and compares the diagnostic. To replay one manually, select its target and use a fresh output directory.

```sh
unzip -q benchmark/parser-fuzzing-findings.zip -d tmp/parser-findings
nice -n 19 scripts/dev/fuzz-parsers --farm --out tmp/parser-replay --dialect go --replay tmp/parser-findings/go/482b2e5f4c10158e8df065c99356dbdc57b772641b438017394576723ef4cabf.input
```

## What the results mean

LibFuzzer mutates corpus entries and uses LLVM edge counters and comparison feedback to select new inputs. The build records the instrumented Rust crates and runtime hash. Native C libraries and the generated Cranelift machine code run without Rust edge counters.

The source targets accept UTF-8 source text with tabs and line breaks. Each file target runs the production parser and checks all six persisted layouts. The checks compare restored node records and use an independent parser where available. The report counts inputs that the selected parser passes to tree-sitter. Fragment targets compare six layouts and check the span of each refused fragment. Literal targets compare the parser tree with the flat subtree reader.

The tape target treats its input as tree-shape instructions. It writes each tree in six layouts. It checks node codes, spans, parents, first children, and subtree boundaries against the model through both Rust and Cranelift readers.

Read `run-001.json` for execution counts, initial and final edge coverage, fallback counts, and replay results. Each target also keeps libFuzzer's log. A disagreement count measures executions. Several executions can expose the same defect.

Exit status 0 means the completed checks agreed. Status 1 reports a disagreement. Status 2 reports an incomplete target or a replay that produced a different diagnostic.


## Replay the tape corpus on more readers

Pass the tape target's `corpus/` directory to the reader test. The findings archive includes the tape corpus from the recorded run. Select `rust`, `vector`, or `device`. The device test requires a Metal or CUDA device.

```sh
nice -n 19 python3 scripts/dev/parser_fuzz/readers.py vector tmp/parser-fuzz/tape/corpus
nice -n 19 scripts/dev/test-remote --os macos --tree tmp/parser-fuzz/tape/corpus --dir . -- nice -n 19 python3 scripts/dev/parser_fuzz/readers.py device tmp/parser-fuzz/tape/corpus
```

The GPU runs cover six layouts. The CPU vector test checks five layouts at three byte offsets through the interpreter and JIT.

The compiled-parser tests take the Rerail, Python, Kotlin, and JSON corpora. The Bitlex tree grammar tests use the JSON corpus.

```sh
nice -n 19 scripts/dev/fuzz-compiled-parsers --campaign tmp/parser-fuzz
```
