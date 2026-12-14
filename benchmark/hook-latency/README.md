# Hook-latency and seeded-break harness

Measures Claude Code hook latency, file-local queue wait, expiries, turn-end latency, and seeded-break steering delivery across 1, 4, and 8 concurrent sessions. Runs unchanged on Linux, macOS, and Windows 11 under Node and Git Bash (no `/proc`, no `ps`, no `SIGUSR2`).

## Build prerequisites

```bash
npm run build:ts && npm run build:claude
```

## Usage

```bash
# Seeded-break mode (8 busy sessions, 21 breaks of bandit-b101-assert-used, 2.5 s per turn)
node --import tsx benchmark/hook-latency/run.ts --mode seeded-breaks

# Assert T1, T2, T3 budgets
node --import tsx benchmark/hook-latency/run.ts --mode seeded-breaks --assert-budgets

# Session-count sweep (1, 4, and 8 sessions) with native timeline phases
node --import tsx benchmark/hook-latency/run.ts --mode latency --timeline

# Second-writer parity check (external edit outside hooks matches fresh full analysis)
node --import tsx benchmark/hook-latency/run.ts --mode second-writer

# Full suite with JSON output
node --import tsx benchmark/hook-latency/run.ts --mode all --json results.json
```

## Options

- `--mode latency|seeded-breaks|second-writer|all` (default: `seeded-breaks`)
- `--sessions <list>` (comma-separated session counts; default `8` for `seeded-breaks`, `1,4,8` for `latency`/`all`)
- `--turns <n>` (turns per session; default `6`)
- `--turn-interval-ms <ms>` (pacing between turns; default `2500`)
- `--breaks <n>` (seeded breaks in `seeded-breaks` mode; default `21`)
- `--rule <id>` (file-local rule to test; default `bandit-b101-assert-used`)
- `--packs <list>` (rule packs enabled; default `python`)
- `--local-workers <n>` (override `RERAIL_RR_LOCAL_WORKERS`)
- `--deadline-ms <ms>` (override `RERAIL_RR_DEADLINE_MS`)
- `--drain-ms <ms>` (post-turn drain wait before follow-up probe; default `90000`)
- `--timeline` (enable `RERAIL_TIMELINE=1` on the daemon)
- `--assert-budgets` (exit non-zero if T1, T2, T3, or second-writer targets fail)
- `--json <path>` (write structured JSON output)
- `--keep` (keep the temporary benchmark directory)
