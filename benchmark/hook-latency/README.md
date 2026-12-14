# Hook Latency and Finding Delivery Harness

Cross-platform benchmark harness for measuring multi-session hook latency, file-local worker queue wait, and exact seeded-break steering delivery on Linux, macOS, and Windows 11 (Node and Git Bash; uses no `/proc`, `ps`, or `SIGUSR2`).

## Prerequisites

Build the TypeScript daemon and hook bundles first:

```bash
npm run build:ts && npm run build:claude && npm run build:codex
```

## Usage

Run the 8-session seeded-break workload (21 `bandit-b101-assert-used` breaks across 5 turns with 4 edits/turn, or `--edits-per-turn 1` for single-edit cadence):

```bash
node --import tsx benchmark/hook-latency/run.ts --host claude-code --sessions 8 --mode seeded-breaks
node --import tsx benchmark/hook-latency/run.ts --host codex --sessions 8 --mode seeded-breaks
node --import tsx benchmark/hook-latency/run.ts --host both --sessions 8 --turns 6 --edits-per-turn 1 --mode seeded-breaks
```

Run across 1, 4, and 8 sessions or enable native phase timelines (`RERAIL_TIMELINE=1`):

```bash
node --import tsx benchmark/hook-latency/run.ts --sessions 1,4,8 --timeline
```

Simulate an 8-CPU local worker limit (`RERAIL_RR_LOCAL_WORKERS=2`) or assert the target budgets:

```bash
node --import tsx benchmark/hook-latency/run.ts --sessions 8 --local-workers 2 --assert-targets
```

## What It Measures

- **T1**: Seeded breaks never steered (verified directly from hook `additionalContext` output by file, line, and rule id, independent of rule-level receipts).
- **T2**: Seeded breaks steered at the first eligible event after their completed check finishes, delivered once, with a fixed-before-delivery control.
- **T3**: File-local check queue wait p50/p95/max and queue expiry count.
- **T4**: Turn end (`Stop`) p50/p95 and per-hook latency breakdown (`SessionStart`, `UserPromptSubmit`, `PreToolUse`, `PostToolUse`, `Stop`, `SessionEnd`).
