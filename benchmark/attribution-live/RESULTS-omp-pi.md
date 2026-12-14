# Attribution, live: OMP and Pi subagents

Run on 2026-11-30 with OMP 18.20.0 and Pi 0.80.6, model `gpt-5.6-sol` from the `openai-codex` provider at low
thinking, Node 26.5, macOS on arm64. The runner was `scripts/host/host-subagent.ts`. The build is the attribution
design's working tree on commit 730f4ce761, with `dist/` built from it. Ids are cut to eight characters.

## What the run does

Each run is one sandboxed session of the host, using host-smoke's machinery: the Seatbelt sandbox, an isolated HOME, the
access-only credential import and a private Rerail home. The repository has one code rule on Steer,
`rerail-subagent:MARKER`, that flags `RERAIL_SUBAGENT_MARKER` under `api/`. The parent is told to write nothing and to
dispatch one subagent:

- On OMP, with its `task` tool. OMP 18.20 runs the task in the background, and the parent waits for it with `wait`.
- On Pi, by running `sh tools/child.sh` with `bash`. The script starts a child `pi` that loads the same extension.

The subagent writes the marker three times, once for each attribution rank:

| File | How the subagent writes it | Rank that should decide it |
| --- | --- | --- |
| `api/child_edit.py` | its write tool | 1, the file an edit tool named |
| `api/child_shell.py` | `printf … > api/child_shell.py` | 2, the command's named write target |
| `api/child_script.py` | `python3 tools/write_marker.py` | 3, a call running in the checkout |

Two daemon setups were run:

- **Daemon in the runner:** the daemon runs in the runner's process from `src/`, as in host-smoke, and the sessions
  attach to it.
- **Managed build (`--main-build`):** this tree's `dist/` is installed as the managed build in the sandbox's Rerail
  home, with autostart on, so the first session starts the daemon, as a person's would. Pi run from a checkout keeps a
  runtime in each pi process, so Pi was run only as the managed build.

The sandbox profile gets `(allow signal)` added. Without it, the sandbox denies signal 0 to a daemon outside it, and
Rerail's lookup reads the `EPERM` as another user's daemon and attaches to none. That behaviour predates this design.

## Results

| Run | Child `dispatched_by` | `child_edit.py` | `child_shell.py` | `child_script.py` | Steers in the child's ledger | Steers in the parent's ledger | Parent transcript |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OMP, daemon in the runner | parent (6fab…) | writer, child only | writer, child only | writer, child only | 3 | 0 | no steer |
| OMP, managed build | parent (7c76…) | writer, child only | writer, child only | writer, child only | 3 | 0 | no steer |
| Pi, managed build | parent (7287…) | writer, child only | writer, child only | writer, child only | 3 | 0 | no steer |

Every file has exactly one audit: it is owned by the child's session, its `attribution` is `writer`, and its only
`audit_claimants` row is the child's own agent. All three runs passed all nine checks.

Where each steer reached the child, from the host's own session transcript:

- **OMP:** the write's tool result held the first steer (`toolResult/write`). The later ones came as `rerail.rule`
  messages. They are in the subagent's transcript, `<parent session>/<task id>.jsonl`.
- **Pi:** the child's transcript has `toolResult/write`, then two `rerail.rule` messages.

The parent's transcript holds no Rerail steer. The only steer text it holds is the subagent's report, which comes back
in OMP's `wait` result or in the result of Pi's `bash`.

### What rank 3 had to decide

During the subagent's `python3` call, a call of the parent was running in the same checkout:

- **On OMP,** the parent's `wait` ran from 1.2 s before the child's `python3` call started until 8.8 s after it. `wait`
  is now a dispatch, so it claims nothing.
- **On Pi,** the parent's `bash` (the command that started the child) ran from 9.1 s before the child's `python3` call
  until 15.1 s after it. It is a command running in the checkout, and it lost the change to the child because the
  child's lineage names the parent.

## Before the fixes

These are the same scenarios, earlier the same day, on the tree before two fixes:

- `initialize` of OMP's and Pi's native sessions did not carry `dispatchedBy` to the daemon.
- Claims ignored lineage.

| Run | Child `dispatched_by` | `child_script.py` | Steers in the parent's ledger |
| --- | --- | --- | --- |
| OMP, daemon in the runner (4 runs) | null | tie: parent and child | 1 (`child_script.py`), as a `rerail.rule` message |
| OMP, managed build (2 runs) | null | tie: parent and child | 1 (`child_script.py`) |
| Pi, managed build (2 runs) | null | tie: parent and child | 1 (`child_script.py`) |

The OMP parent's claim came from `wait`, which was not yet classified, so it counted as a call that may write anything.
The Pi parent's claim came from the `bash` running the child. Ranks 1 and 2 were already the child's alone.

Pi run from a checkout, with a runtime in each process, recorded the lineage. But each process audited every write:
two audits per file, and the parent was steered for all three. Only a build run from a Git checkout runs Pi that way.

## The single-agent runs on the same day

These are the existing live checks, run on the tree before the two fixes above. They were not run again after the fixes.

| Check | Result |
| --- | --- |
| `host-lifecycle.ts omp` | passed: 1 steer, in the write's tool result, then an assistant reply |
| `host-lifecycle.ts pi -- --provider openai-codex --model gpt-5.6-luna` | passed. The account rejects Pi's default model, `gpt-5.6-sol`, for that login |
| `host-smoke.ts --host pi`, `RERAIL_PI_MODEL=gpt-5.6-sol` | passed, 11 of 11 |
| `host-smoke.ts --host codex` and `--host codex --apply-patch` (Codex 0.158.0) | passed, 11 of 11 and 14 of 14. Codex had no login of its own, so the runs used the smoke's Azure provider path, pointed at the ChatGPT Codex endpoint with the same account's token |
| `host-smoke.ts --host omp`, `RERAIL_OMP_MODEL=openai-codex/gpt-5.6-sol` | failed: 0 sessions recorded, the same on commit 730f4ce761 itself. The sandbox's `EPERM` above makes OMP's extension find no daemon. The smoke's default model, `openai-codex/gpt-5.5`, does not exist in OMP 18.20 |
