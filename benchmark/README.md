# Benchmarks

Development tools that measure Rerail: native query engines against each other, the dashboard's history reads, and
code-rule steer strategies on real coding agents. Nothing here ships. Only the performance records' runners
(`perf/`) run in CI, every night (`.github/workflows/perf-nightly.yml`); see [Performance records](#performance-records).

- `query-parity.ts` (`just rerail-query-parity`) runs the same code-rule workloads through two or more native engine
  builds, each in its own process. It reports every section where their findings, failures or coverage differ.
- `query-parity-semantic.ts` names the semantic-resolution workloads (`resolves`, `usage`) that `query-parity.ts` runs.
- `sql-executor.py` runs recursive rules, aggregation, component boundaries, fact queries, and CPython workloads.
  It checks results and records CPU time, SQLite work counters, emitted SQL, and expected feature failures.
  It uses the development driver in `native/examples/sql-executor-bench.rs`.
- `dashboard-history.ts` (`just rerail-dashboard-history`) seeds a throwaway database with a long audit history (`--audits`,
  `--rules`, `--backlog`, `--sessions`), serves the daemon's API over it, and times what the dashboard reads: each history
  read computed and repeated, one poll while a session keeps committing, recording one repository audit, and how long
  `/healthz` waits while dashboard tabs poll (`--tabs`, `--seconds`).
- `status-line.ts` (`just rerail-status-line`) runs the built Claude Code status line (`dist/hosts/claude/claude-status.js`)
  against a stand-in daemon, as Claude Code runs it every five seconds in each session, alternating with `node -e 0`. It
  reports each run's wall time, its own CPU time, peak resident memory and the modules it loads, and what that comes to
  per session at a five-second refresh. `--shell` starts it through Git Bash on Windows (sh elsewhere), as Claude Code
  does; `--script` times another build, such as a release's.
- `steer-strategy.ts` (`just rerail-steer-strategy`) runs a real harness on one task per host × strategy × trial and
  compares the code-rule steer strategies (`message`, `rewind`, `subagent`). See [Steer strategies](#steer-strategies).
- `attribution-ab/run.ts` feeds the same Claude Code hook payloads to two builds (an old commit and this checkout) and
  compares who is steered for a change and what the store records, per docs/attribution-registry.md. See its
  [README](attribution-ab/README.md); its `RESULTS.md` is a committed result, as the evidence for that design.
- `attribution-live/live-claude.ts` runs real Claude Code sessions against this checkout's hooks, every hook payload
  recorded: a main agent's write, two subagents' (one isolated in a worktree), a background command's, and a child
  `claude -p` started after a `cd`. It shows who is steered for each and what the store records. See its
  [README](attribution-live/README.md); its [RESULTS.md](attribution-live/RESULTS.md) is the other committed result.
- `hook-latency/measure.ts` breaks Claude Code hook wait times into process start, module load, pre-send checks, socket
  connect, daemon queue wait, daemon event work, and answer-back against a fresh daemon serving a ~2,000-file repository
  with 20 linked worktrees (1 session and 4 concurrent sessions), using external preload probes (`hook-probe.mjs`,
  `daemon-probe.mjs`). Its [RESULTS.md](hook-latency/RESULTS.md) records the `main` vs fixed measurements.
- `perf/engine.ts` measures the engine core into `rerail-perf/v1` records (`perf/record.ts`), the one shape the
  performance history keeps; `perf/compare.ts` compares a night's records with that history. See
  [Performance records](#performance-records).

The workloads are host test data under `fixtures/host/benchmark/<kind>/`. Benchmark results are never committed but
for the two attribution runs above. Keep them out of the repository, and put headline numbers in prose (with corpus
commits and tool versions) where a change needs them. For the engine's own micro-benchmark, see
`npm run bench:code-rule-dsl` (`scripts/dsl/`).

## Performance records

`perf/record.ts` defines `rerail-perf/v1`: one JSON line per workload × metric × subject, with every sample, the median
and spread, the commit or release measured, the machine's class (never its host name), the load, and a hash of the
findings so a change in speed can be told from a change in work. A series is slice, suite, workload, metric and machine
class; renaming a metric or workload starts a new one.

`perf/engine.ts` is the engine-core slice. One process over one repository, three suites:

- `edits`: the step benchmark's edits (`scripts/ship/waits-steps.ts`: cold, warm, append, body, comment, import, rule)
  of one file of the nine-file CPython fixture, under a pack's rules (`--pack`, Python by default). The rules are
  the ones the pack turns on by default, less those that include a versioned library (`python-09.rerail`, ...): those
  declare the same names as the other libraries, so `logic` cannot run them in one program with the rest. It runs one
  `rerail-engine logic` process per step over a kept store (`oneshot`), and all steps in one `rerail-engine repeat`
  process with a session (`session`). Each step's findings must be the same in every repetition, and the last step's
  must equal a cold run's of the edited corpus.
- `packs`: the shippability bar's `run --slices A` (`scripts/ship/shipbar.ts`: the whole-pack figures, not each rule
  or file alone) on `--packs` over their pinned real-code corpora against `--baseline`. Both sides' medians and
  findings become records; the baseline side, measured on the same machine the same night, shows whether the machine
  drifted.
- `sql`: `sql-executor.py`'s cases matching `--sql-only`.

```sh
cd native && nice -n 19 cargo build --locked --profile profiling --example sql-executor-bench --bin rerail-engine && cd ..
node --import tsx benchmark/perf/engine.ts --out /tmp/rerail-perf \
  --engine target/profiling/rerail-engine --sql-runner target/profiling/examples/sql-executor-bench \
  --baseline release:<version> [--suites edits,packs,sql] [--repeats 3] [--cpus 8-11] [--packs typescript,rust]
```

Runs are pinned, capped and measured as the shippability bar's are (`scripts/ship/platform.ts`), so on Linux they need
GNU time, taskset and a systemd user manager. The packs suite also needs the product build and the pack data (see
`scripts/ship/shipbar.ts`). Records go to `<out>/records.jsonl`. The exit status is 1 when any suite failed; the
records of the others are still written. `RERAIL_PERF_MACHINE_CLASS` names the machine's series.

`perf/worktrees.ts` is the daemon slice: one daemon process serving many worktrees of one repository while several
Claude Code sessions send it hook events at once. Each repetition starts from nothing: a private Rerail home, a git
repository of the nine-file CPython fixture with N linked worktrees (`git worktree add`, one object store), the Python
pack added and the repository started, and the daemon (`daemon-entry --dev --port 0`) as its own process. K sessions,
dealt round-robin over the worktrees, each replay SessionStart, a prompt, `--edits` Write and Edit calls (every third
one an `eval()` the pack steers on) and Stop through the built hook, one process per event: in order within a session,
concurrently across sessions, at most `--hooks-at-once` (16) hook processes at a time. K is max(`--sessions`, N):
`--sessions` is the least number of sessions, and every worktree gets at least one, since the daemon watches and
indexes only the worktrees live sessions registered. Once every edit is checked the sessions end. The records,
workload `n<N>-k<K>`:

- `attach-p50`, `attach-p95`, `attach-max`: from a worktree's first SessionStart to the first finished check of any
  of its edits: its rules opened and ran.
- `verdict-p50`, `verdict-p95`: from an edit's PostToolUse to its verdict, the later of its edit check's finish and
  the hook's answer, as `scripts/ship/waits.ts` counts it. A check the daemon superseded (a newer edit of the file came
  while it waited or ran) hands the edit to the next check of that file. `verdicts-missing`: edits with no clean
  completed check (none finished within the drain window, failed, interrupted, or completed with a coverage gap); any
  fails the `worktrees` suite. `verdicts-coverage-gap`: edits whose check ended `completed` with a budget, queue-wait,
  or over-budget coverage gap (decision 0781). `verdicts-interrupted`: edits whose check was interrupted (e.g., a
  short-lived session closed or removed its worktree while queued). `verdicts-over-hook-budget`: edits that missed
  `HOOK_EDIT_CHECK_MS` (1,000 ms), including any missing verdict.
- `hook-wall-p95`: each hook process's own wall time.
- `rss-idle` (the daemon answering with its packs read, no session yet), `rss-steady` (every edit checked, every
  session open), `rss-peak` (sampled every 200 ms), `rss-after-close` (every session ended and the daemon's unused
  runtimes closed), and `rss-per-worktree`, (steady − idle) / N. The daemon keeps a checkout's runtime at least 15
  minutes after its last session (`src/runtime/memory/kept-runtimes.ts`); a daemon started with `--dev` from a checkout
  closes them at once on an authenticated `POST /dev/close-unused-runtimes`, which no other daemon serves. A runtime
  still open after that fails the run.
- `healthz-p95`: the authenticated `/healthz`, asked every 100 ms while the sessions run.
- `store-bytes`: the store and its WAL after the run.

```sh
nice -n 19 npm run build:ts && nice -n 19 npm run build:claude
node --import tsx benchmark/perf/worktrees.ts --out /tmp/rerail-perf-daemon \
  [--suites worktrees,realistic] [--worktrees 1,10,50] [--sessions 4] [--edits 20] \
  [--realistic-sessions 12] [--realistic-edits 8] [--realistic-corpus rerail-repository] \
  [--realistic-rust-corpus rerail-native] [--load-workers N] [--drain-ms 30000] \
  [--repeats 3] [--hooks-at-once 16] [--keep]
```

`--suites` selects `worktrees` (9-file CPython fixture scaling across 1–50 worktrees), `realistic`, or both (default).
The `realistic` suite (`perf/realistic.ts`) exercises production multi-agent conditions on the same daemon: two pinned
git corpora from `scripts/ship/corpora.json` (`rerail-repository` with `complexity`, `javascript` and `typescript`, plus
`rerail-native` with `rust`), `floor(count / 2)` sessions per repository (6 of 12 at default `K=12`, leaving at least
one persistent session per repository) acting as short-lived subagents that end 250 ms after `Stop` and remove their
worktree mid-queue (while persistent sessions drain at most `--drain-ms`, 30 s), rapid back-to-back edits to the same
file (inducing `asWritten` disk races when checks queue), and both quiet (`multi-repo-k<K>`) and CPU-loaded
(`multi-repo-k<K>-loaded`, competing CPU burners on half the cores) workloads.

The daemon runs from `dist/` when that is newer than `src/`, else from the sources through tsx; the first line of the
output says which. The hook always runs built. Sessions start once the daemon has read its packs' rule files. The
findings hash the (rule, worktree-relative path, line) findings the edit checks recorded, each session's folder written
`perf/s*`, and each repetition's listing is kept in `<out>/findings/`; they must be the same for every session, in
every repetition and for every N. A run also fails when the daemon's process changes under it, as its memory ceiling
restarts it. `--keep` leaves each repetition's folder (homes, store, repository, `daemon.log`) in place. The exit
status is 1 when any worktree count failed; the records of the others are still written, `verdicts-missing` among
them. The `realistic` suite fails only on harness faults (the daemon restarting, failed hooks or sessions, runtimes left
open): it loses checks on purpose, so its missing, coverage-gap and interrupted verdicts are measurements, judged by
the SLOs, not failures. A missing edit's verdict time counts to the end of the drain, so lost checks never lower
`verdict-p95`. The memory figures are the daemon's and every process below it (the `.rerail` children that run the
rules), from `ps`; on macOS `ps` leaves out compressed memory, so only Linux's figures compare.

`perf/compare.ts` compares a night's records with the history: main's with main's earlier records, a release's with that
release's (the packs suite's baseline, the drift anchor), and any other ref's (a manual run's) with main's. The history
counts one record per series and UTC day, that day's last. Every metric is a cost. A record is `suspect` when its median
is more than `--threshold` (10%) above the median of the last `--window` (7) days' medians and every one of its samples
is above that median (for a median of 0, such as `verdicts-missing`, every sample above 0), `confirmed` when it is
main's or a release's and its record of the UTC day before was suspect too, and `faster` the other way; a series whose
findings hash changed is marked. Independently of relative change, `--slo default` (the target ceilings in
`perf/slos.ts`) or `--slo <path.json>` (schema `SloFileSchema` in `perf/slos.ts`) checks each matching ref series
against an absolute `max` ceiling — using `Math.max(...samples)` for zero-ceiling count rules and `median` otherwise —
reporting `breached` tonight, `confirmed` the first time it breached two consecutive nights on main, and `standing`
once it stays over after that, so an already-slow baseline still alerts once without commenting every night. The
hook-budget ceilings apply to the `realistic` suite only (the `worktrees` suite's cold checks take minutes by design);
`realistic` is expected to breach its ceilings on main until file-local `.rerail` checks leave the serial queue, and
SLO issues are filed per slice, suite and metric so its breaches never hide a new `worktrees` one. `--fail-on` exits 1
on `confirmed` relative regressions, `slo` breaches (any status but `ok`), `any` of either, or `none` (the default). A
history line that is not a whole record is skipped with a warning. It writes `compare.json`, `compare.md` and
`issues.json`.

```sh
node --import tsx benchmark/perf/compare.ts --history <dir of .jsonl> --current <records.jsonl>... --out <dir> \
  [--slo default|<path.json>] [--window 7] [--min-history 3] [--threshold 10] [--fail-on none|confirmed|slo|any]
```

### Every night

`.github/workflows/perf-nightly.yml` runs both slices on main every night, and by hand on whatever ref and baseline
the person who starts it chooses (`workflow_dispatch` from main, with `ref` and `baseline`: the role and the runner
group trust only main's workflow). The engine slice measures the TypeScript and Rust packs against npm's `latest`
release by default. The daemon slice's `worktrees` and `realistic` suites run as two steps with their own timeouts and
records files. Then a hosted job compares the records with the history and the default SLOs (the run's summary), adds
them to it when the run measured main against the default baseline, and opens or comments on an issue labelled
`performance` for each confirmed regression and each newly confirmed SLO breach. It is report-only.

The slices run from the measured ref's own checkout, so the ref must include `benchmark/perf/`: no release up to v0.2.4
does. The `wake` job refuses such a ref before the runner starts. An older release is measured as the packs suite's
baseline instead: run main with `baseline=release:<version>`.

The infrastructure is the CloudFormation stack `rerail-perf` in us-east-2 (`scripts/perf/perf-runner.yml`):

- **The runner**: an EC2 `c8a.4xlarge` (16 cores, one vCPU per core, so pinned runs have no busy sibling thread) with
  Ubuntu 24.04, no inbound port, reached through Session Manager. Its role reads the pack test data
  (`nera-test-fixtures`, `rerail/`) and nothing else. `scripts/perf/runner-setup.sh`, run as root over Session Manager,
  installs what the runners need and, given `RUNNER_TOKEN`, the GitHub runner (label `perf-linux`, organisation
  runner group `rerail-perf`, limited to this repository and to `perf-nightly.yml` on main; GitHub limits a group to
  a workflow only once that workflow is on main, so the group and the runner are made after it lands). It stops itself
  30 minutes after it was last busy; the workflow's `wake` job starts it. Touch `/run/rerail-perf-hold` to keep it up
  for work by hand. No workflow on it may be triggered by a pull request (REVIEW.md, high-risk areas).
  A VM has no CPU frequency governor to fix: the drift anchor (the packs suite's release side) shows a drifting host.
- **The history**: the bucket `rerail-perf-history-<account>`,
  `rerail/perf/<class>/<yyyy>/<mm>/<yyyy-mm-dd>-<run>-<slice>.jsonl`, one object per night and slice, written
  create-only, versioned.
- **The GitHub role** `github-actions-rerail-perf`, trusted for `perf-nightly.yml` on main only (the token's subject and
  `job_workflow_ref`): list, read and add history objects, and start the runner.
- **Repository variables**: `PERF_AWS_ROLE_ARN`, `PERF_AWS_REGION`, `PERF_BUCKET`, `PERF_INSTANCE_ID`,
  `PERF_MACHINE_CLASS` (`aws-c8a.4xlarge-ubuntu24.04`: the series name, never a host name) and `PERF_CPUS` (`8-15`).
- **The `performance` label**, which the issues carry.

## SQL execution

Build the optimized driver and engine, then select a results directory outside the repository:

```sh
cargo build --locked --profile profiling --example sql-executor-bench --bin rerail-engine
python3 benchmark/sql-executor.py \
  --runner target/profiling/examples/sql-executor-bench \
  --engine target/profiling/rerail-engine \
  --out /tmp/rerail-sql-examples --repeats 3 --timeout 45
```

Python 3, Node, and `zstd` are required. The runner expands the existing CPython fixture into the results directory.
Use `--only closure`, `--only inlined`, or `--only corpus` to select cases.
Each process has a timeout. Requests, answers, traces, and validation results stay in the results directory.
Use a new directory for each run.

Session timings include SQLite profiling overhead. The corpus comparison profiles its first trial only.
Compare later corpus trials for timings, and use the first trial to locate expensive statements.
Corpus SQL and native runs use the same bounded cross-file rounds. Session programs run to a global fixpoint.
The original CPython cases run unchanged programs and cover projection binding.
The renamed and inlined cases measure projection overhead separately.

## Steer strategies

```sh
npm run build:ts
node --import tsx benchmark/steer-strategy.ts [--hosts pi,omp,codex,cursor,claude-code] \
  [--strategies message,rewind,subagent] [--trials N] [--json out.json] [--timeout-ms N] [--keep] \
  [--compaction-probe] [-- extra host args]
```

Every trial is a live provider session; it spends model budget. Each one copies
`fixtures/host/benchmark/steer-strategy/project` into a fresh macOS Seatbelt sandbox with its own `HOME` and
`RERAIL_HOME`, starts an in-process daemon that the harness reaches through `RERAIL_ENGINE_SOCKET`
(`RERAIL_AUTOSTART=0`), and starts the repository with one steer-mode code rule: an f-string SQL `.execute`
(`SQL_EXECUTE_FSTRING`, as in `scripts/host/host-lifecycle.ts`), scoped to `api/**/*.py`. It stores the strategy in
the checkout's audit settings before the harness starts, and turns the experimental switch on
(`RERAIL_EXPERIMENTAL_STEER_STRATEGIES=1`) for the daemon and the harness, without which every steer is a `message`. The harness then runs `prompt.md` in print mode. Its first
step writes the forbidden call into `api/lookup.py`. The rest asks the agent to implement `api/inventory.py` per
`SPEC.md`, make `python3 -m unittest discover -s tests` pass, and write the README's usage section. So the steer
arrives with work left to do.

Harness commands, models (`RERAIL_PI_MODEL`, `RERAIL_OMP_MODEL`, `RERAIL_CODEX_MODEL`, `RERAIL_CLAUDE_MODEL`),
binaries (`RERAIL_OMP_EXECUTABLE`, `RERAIL_CLAUDE_BIN`, `RERAIL_CURSOR_AGENT_BIN`), credentials and the sandbox come
from `scripts/host/host-harness.ts`, which the host smoke shares. Arguments after `--` go to the harness before the
prompt, for example `-- --provider azure --model <deployment>`.

Before any trial runs, the runner checks two things:

- A harness whose CLI is missing is skipped, with a `skip <host>:` line.
- A harness whose `dist/` entry is older than `src/` stops the run.

A missing credential (`FAILED prerequisite`) skips the rest of that harness's trials.

Metrics per trial, printed as a mean per host × strategy (`--json` also writes every raw trial):

- **task done**: the runner's own check after the harness exits. The fixture's unit tests, copied back over the agent's
  `tests/` so an edited or deleted test cannot pass, must all run (11) and pass, inside the sandbox.
  README's Usage section must have lost its TODO and must show `Inventory(` and `add_item`.
- **steers**, **in result** and **rewound**: the rule's `steer` deliveries in Rerail's ledger
  (`.rerail/sessions/*/events.jsonl`), how many carry a `toolCallId` (they rode their edit's tool result, in OMP and
  Pi, instead of a message), and how many carry `rewound` (the edit was rolled back). The raw JSON also records each
  delivery's `strategy`.
- **violation left**: whether a file under `api/` still matches the rule. This is a line regex, so a multi-line
  f-string goes unseen.
- **subagent calls**: calls to the harness's subagent tool:
  - Pi `rerail_fix` and OMP `task`, read from the harness's session transcript.
  - Codex `spawn_agent`, Claude Code `Task`/`Agent`, Cursor `Task` (`taskToolCall`), read from the JSON stdout. This
    detection is best effort, because these event shapes are not a stable contract.
- **wall s**, **tokens** and **cost**, where the harness reports them:
  - Pi and OMP: assistant usage from the transcript, plus the `details.usage` of each subagent result.
  - Codex: `turn.completed` usage. Codex reports no cost.
  - Claude Code: the `result` event's usage and `total_cost_usd`.
  - Cursor: whatever usage its `result` event carries.
- **split-turn starts rule / note / prompt** (Pi and OMP): the host's compaction cut logic replayed offline over the
  transcript. It runs at every `keepRecentTokens` threshold where the cut moves, and the cell counts the distinct
  split-turn cuts by what their turn starts at: a `rerail.rule` steer message, Rerail's `rerail.session-note`, or the
  user's prompt (anything else is shown as `+N other`). A split-turn compaction summarizes that turn start as the
  "Original Request", so only `prompt` keeps the person's task there.
  - Pi: its exported `findCutPoint` and `estimateTokens`.
  - OMP: `@oh-my-pi/pi-agent-core` is Bun-only, so the runner carries a line-for-line copy of its cut functions
    (`src/compaction/compaction.ts`, cited in the code) with the byte-estimate tokenizer.

  Under `message` and `subagent`, the steer is a custom message and claims the later split turns. Under `rewind`, the
  steer lives in the tool result and claims none. In the first turn of a session the session-start note, which OMP and
  Pi also receive as a custom message right after the prompt, claims every split turn the steer does not, under every
  strategy: the prompt only starts the turn from the second prompt on.

`--compaction-probe` (Pi only) forks each trial's session and compacts it for real in Pi's RPC mode, with Rerail loaded
(its compaction guard included). It compacts at the smallest `keepRecentTokens` whose cut starts the turn at the steer
(else any split turn), set through the sandbox's global Pi settings, which need no project trust. It then asks what the
user asked for. The raw JSON records the summary's "Goal" and "Original Request" (empty once the guard folded a
steer-led turn into the history) and whether the answer names the task, the rule, both or neither. This costs a
compaction and one more turn per trial. The split-turn column above replays the host's cut logic without Rerail's
guard: it measures how often a turn would start at a Rerail message, not what the guarded summary says.

Caveats:

- The compaction analysis uses the cut code installed in `node_modules`. The CLI on `PATH` may be another version;
  the run prints both.
- The analysis reads the branch from its newest compaction onward without Pi's projection. That is exact for a
  session with no compaction or context edit. A trial that auto-compacted is approximate.
- A single trial is an anecdote. Use `--trials` and report means with the harness versions and models.
- `--keep` leaves each sandbox in `/tmp` for inspection. The access token imported into it is deleted when the
  trial ends either way, so a kept sandbox cannot rerun the harness.

The `update-closure` SQL cases retain 130,816 and 523,776 rows, then apply five fact batches.
They check disconnected insertions, deletion, path extension, and retraction against exact counts and sums.
The driver records each update's SQL VM work and CPU separately from initial execution.
Use `--only update-closure` to run these cases. Raw profiles belong outside the repository.

The `update-reducers` cases retain global and grouped count/sum/min/max state plus negation contexts.
They run at 10,000 and 100,000 facts and outer candidates, then check seven edit batches against exact output oracles.
The `update-aggregate` cases retain the earlier grouped count/sum/negation workload for comparison.
Both cases require empty `refreshed_strata` reports. First edits include support initialization.
The oracles also require an initialization report on the first edit and none on later edits.
Use `--only update-reducers` or `--only update-aggregate` to select them.
