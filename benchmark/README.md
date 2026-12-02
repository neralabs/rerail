# Benchmarks

Development tools that measure Rerail: native query engines against each other, the dashboard's history reads, and
code-rule steer strategies on real coding agents. Nothing here ships, and nothing here runs in CI.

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

The workloads are host test data under `fixtures/host/benchmark/<kind>/`. Benchmark results are never committed but
for the two attribution runs above. Keep them out of the repository, and put headline numbers in prose (with corpus
commits and tool versions) where a change needs them. For the engine's own micro-benchmark, see
`npm run bench:code-rule-dsl` (`scripts/dsl/`).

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
