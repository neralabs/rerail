# Planted-breaks simulator

Reproduces the scripted half of the Rerail field load test locally on Linux or Windows 11 (Node and Git Bash, no `/proc` or `ps`).

Builds the synthetic Git repository and worktree field (`factory` with linked worktrees, nested `tool`/`lib`/`review`, `graph`, and `repo-NN`), sets up local rule packs offline (`complexity`, `javascript`, `python`, `typescript`), registers hooks for Claude Code and/or Codex CLI, replays the seeded multi-session workload (`bandit-b101-assert-used` on, steer mode), and joins every planted break with:

- write time (`writeT`, `writeAtMs`)
- daemon check enqueue time (`audits.started_at`)
- worker execution start time (from the daemon's V8 Inspector IPC observer, or `null` if never taken by a worker)
- check finish time (`audits.finished_at`)
- delivery outcome (`own_answer`, `later` with the exact hook event, or `never`)
- daemon record reason (audit status, failure codes/messages, later appends, and cause group)

## Usage

Build the JS bundles first (`npm run build:js`), then run:

```sh
# Full scale (8 sessions, 190 worktrees, 20 minutes, both clients)
node benchmark/planted-breaks/run.mjs --client both --sessions 8 --worktrees 190 --minutes 20

# Smaller scale for fast iteration
node benchmark/planted-breaks/run.mjs --client claude-code --sessions 8 --worktrees 16 --files 300 --side-worktrees 2 --other-repos 2 --minutes 3 --think-ms 4000 --fleet-think-ms 2500 --drain-seconds 90

# Include second-writer parity check (or run it standalone with --second-writer-only)
node benchmark/planted-breaks/run.mjs --second-writer-only
```

Pass `--repo DIR` to use another built checkout's CLI, daemon, packs and revision with this same simulator. Each client's JSON records its file count and the host's one-minute load average at start and end (`hostLoad1m`, zero on Windows). For each break, the report matches the file and the rule in the worker request. `workerRuleIds`, `workerFileCount` and `workerFinishedAtMs` describe that run. `ruleSetCount` counts distinct rule sets that checked the file during the audit. A missing match stays empty rather than borrowing a sibling's time.

Temporary worktrees and profiles are written under `NF_SEAT_DISK` (or `os.tmpdir()`) and removed automatically when the run finishes (pass `--keep` to preserve them). Pass `--out <file.json>` to write the full per-break JSON report.
