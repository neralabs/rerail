# Attribution A/B

A black-box comparison of two builds of Rerail on who gets steered for a change, and what the store records, under the
design in [docs/attribution-registry.md](../../docs/attribution-registry.md). `run.ts` feeds the same Claude Code hook
payloads, in the same order and with the same file writes between them, to each build. No coding agent and no model
run: the payloads stand in for the agent, and the harness's file writes stand in for its tools and for a person.

## Running it

Each build is a checkout with `dist/` built. The new build is this checkout; the old one is a worktree of the commit to
compare against, which shares this checkout's `node_modules` (the dependencies must match) and loads an engine built from
its own `native/` sources:

```sh
git worktree add --detach <old-tree> <old-commit>
ln -s "$PWD/node_modules" <old-tree>/node_modules
(cd <old-tree> && nice -n 19 npm run build:js)
nice -n 19 node --import tsx benchmark/attribution-ab/run.ts --old <old-tree> --old-engine <engine.node> --runs 3
git worktree remove --force <old-tree>
```

Options: `--new <tree>` and `--new-engine <engine.node>` (default: this checkout and its own engine), `--runs N`
(default 3), `--scenarios S1,S2a,…`, `--out <dir>` (default `tmp/attribution-ab/`, which Git ignores) and
`--results <file>` (default `RESULTS.md` beside this file). `--note <text>` adds a line about the run to the report.
`--report-only` runs nothing: it judges the raw files of the last run again and rewrites the report.
It runs on macOS and Linux; the access-time probes need a file system that moves
an access time older than the file's change time on a read (APFS does; Linux's `relatime` does).

## What a run does

Each scenario, for each build and each run, gets a folder of its own:

- a Git repository whose main checkout and linked worktrees `w1`, `w2`, `w3` sit side by side, as Orca lays them out;
- a code rule on Steer that flags `AB_MARKER(` in Python files, stored in the library, approved and added to the
  repository with the build's own code (as `test/support/repository-rules.ts` does);
- its own user home, Rerail home, content store and Git settings, so nothing of the person running it is read or
  written.

The hook runs as `hooks/claude.json` runs it: `node <tree>/dist/hosts/claude/claude-hook.js`, one process per event,
the payload on stdin, `CLAUDE_PLUGIN_ROOT` and `CLAUDE_PROJECT_DIR` set. The first hook starts the build's daemon in the
scenario's Rerail home, as it does for a person; the harness stops it with `rerail daemon stop` at the end. Each
session waits, through read-only calls, until its code rules are open (no new `code-rules-pending` event), so a run does
not depend on how long the engine took to start. Every write is followed by 1.5 s for the file watch to see it. Each
run ends the same way: quiet, one read call by each session's agent, each session's turn end (`Stop`), quiet.

## What it observes

- Steers: every hook answer whose text carries the rule's message, by the agent the hook ran for (`A/X` is subagent X of
  session A) and the hook event. Notes: answers with context and no steer, past the session start.
- Audits: rows of `audits` that found the rule's violation, with owner, `attribution`, `log_reason` and
  `audit_claimants` where the build's store has them.
- Folders read: each checkout's `pkg/` folder and `pkg/existing.py` get an access time in 2020 before the first hook.
  A read moves it, so a moved time means some process (the daemon, or a Git it ran) listed the folder or read the file.
  A control folder outside the repository shows nothing else moves it. File watches (FSEvents on macOS) hold no file
  descriptor and the daemon reports none, so which folders are watched is not observable from outside.

Every payload, answer, store row and probe goes to `<out>/raw/<scenario>/<build>-run<N>.json`, and `RESULTS.md` is
generated from those files.
