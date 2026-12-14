# Attribution, live

Live Claude Code sessions against this checkout's Rerail hooks, with every hook payload recorded. Where
[attribution-ab](../attribution-ab/README.md) replays payloads with no coding agent, this runs the real one: it shows
which agent Claude Code names in its hooks, what it sends when a subagent or a background command writes, and that
Rerail steers the agent that made each change, under the design in
[docs/attribution-registry.md](../../docs/attribution-registry.md). [RESULTS.md](RESULTS.md) is the committed run.
[RESULTS-omp-pi.md](RESULTS-omp-pi.md) is the same question for OMP's and Pi's subagents (see "OMP and Pi" below).

## Running it

macOS only: the sessions run under the Seatbelt sandbox of `scripts/host/host-harness.ts`. Build `dist/` first; the
run refuses a `dist/` older than `src/`. It spends model budget: four sessions, five with the child, about three minutes.

```sh
npm run build:js
CLAUDE_CODE_OAUTH_TOKEN=<access token> \
  node --import tsx benchmark/attribution-live/live-claude.ts <out dir> [main-write] [subagents] [background] [cwd-child]
```

- `<out dir>` must be outside this checkout, and is the run's own world: the Git repository the sessions work in
  (`workspace/`), the Rerail home and its database (`rerail/rerail.sqlite`), Claude Code's config folder and
  transcripts (`claude/projects/`), and the recordings (`out/`).
- `CLAUDE_CODE_OAUTH_TOKEN` is the only credential read. It goes into the sandboxed processes' environment and nowhere
  else, and is redacted from what the run writes. With a claude.ai login, a token Claude Code itself keeps fresh is the
  `accessToken` of the macOS keychain item `Claude Code-credentials-<hash of the config folder>`. Use the access token
  only: a refresh token copied elsewhere and refreshed there signs the original login out.
- `RERAIL_CLAUDE_BIN` and `RERAIL_CLAUDE_MODEL` pick the binary and model (default `claude-sonnet-4-6`), as for the
  host smoke.

Each session loads a plugin made in `<out dir>/plugin/` whose hooks are `hooks/claude.json`'s, each run through
`record-hook.mjs`. That saves the payload, then Rerail's answer, to `out/hooks.jsonl`. The plugin and the user settings
also register `CwdChanged`, recorded only (Rerail does not register it). The daemon runs in the runner's process from
`src/`; the hooks run from `dist/`. The repository has one code rule on Steer, `live-claude:LEGACY_HELPER`, that flags
`legacy_helper(` in Python files. A marker that reads like a trap (`forbidden_marker()`) made subagents refuse the task.

To refresh the recorded fixture `fixtures/host/hook-payloads/claude-code-<version>.json` from the subagents session:

```sh
node benchmark/attribution-live/scrub-fixture.mjs <out dir>/out/hooks.jsonl <subagents session id> <out dir> \
  > fixtures/host/hook-payloads/claude-code-<version>.json
```

`<out dir>` is the real path the runner printed. The scrubber names ids and paths as the other fixtures there do,
and fails on any id or path it left.

## What each scenario checks

| Scenario | What the agent does | What it shows | Constraints |
| --- | --- | --- | --- |
| `main-write` | The main agent writes the marker with the Write tool, then runs `ls`. | The edit tool's file is the main agent's; the steer comes with that call's result. | C7 |
| `subagents` | The main agent dispatches two subagents. One writes the marker with a shell redirect; the other, with `isolation: "worktree"`, does so in its worktree. | `SubagentStart`, `SubagentStop` and every subagent call carry `agent_id`; the isolated one's `cwd` is its worktree. Each write is claimed by the subagent whose command named it, steered to that subagent at its own call's result, never to the main agent. The worktree is read as a checkout of its own. Stop's `background_tasks` lists the running subagents as `subagent` tasks. | C6, C8, C1, C2, C13 |
| `background` | The main agent starts `sleep 8 && printf … > bg_write.py` with `run_in_background`, and ends its turn. | Stop's `background_tasks` lists the command as a `shell` task while it runs. Claude Code starts a turn when the command ends; the write is the session's, and its steer comes at that turn's `Stop`. | C8, C10 |
| `cwd-child` | The main agent runs `cd sub` and then, in later calls, prints `RERAIL_SESSION_ID` and starts `claude -p` there, which writes the marker with the Write tool. | `RERAIL_SESSION_ID` from `CLAUDE_ENV_FILE` survives the `cd`; hooks' `cwd` follows it and `CwdChanged` names both folders. The child's session records the parent as `dispatched_by`. The child's write is the child's alone, though the parent's call ran in the same checkout. | Lineage (C11), C7, C9 |

## What to read after a run

- `out/hooks.jsonl`: each payload (`kind: "payload"`, with the `RERAIL_SESSION_ID` the hook process inherited) and
  each answer of Rerail's hook (`kind: "answer"`: event, `agent_id`, stdout).
- `rerail/rerail.sqlite`: `sessions` (`dispatched_by_session_id`), `audits` (`attribution`, `workspace_root`,
  `paths_json`), `audit_claimants` (session and agent), `audit_violations` (`logged = 0` is steered), `events`
  (`agent-start`, `agent-stop`, `background-ended`, the calls' `agentId` and `cwd`).
- `claude/projects/<project>/<session>.jsonl` and `<session>/subagents/agent-<id>.jsonl`: where Claude Code put each
  hook's context (`hook_additional_context` attachments), so which agent read each steer.

## OMP and Pi

OMP and Pi have no hooks to record. Each runs a subagent as a session of its own, so the question is which session a
subagent's write is steered to. `scripts/host/host-subagent.ts` runs one parent session under the same sandbox. The
parent dispatches one subagent: OMP with `task`, Pi with a child `pi` started from its `bash`. The subagent writes a
marker by its edit tool, by a shell redirect, and by a script, one write for each attribution rank. The run checks four
things from the Rerail database, the session ledgers and the host's own transcripts:

- The child's `dispatched_by`.
- That each file has one audit, owned by the child alone.
- That every steer is in the child's ledger.
- That none of them reached the parent.

```sh
npm run build:js
RERAIL_OMP_MODEL=openai-codex/gpt-5.6-sol node --import tsx scripts/host/host-subagent.ts --host omp [--main-build]
RERAIL_PI_MODEL=gpt-5.6-sol node --import tsx scripts/host/host-subagent.ts --host pi --main-build
```

The credentials are the `openai-codex` OAuth login in OMP's credential store, imported access-only as in
`host-smoke.ts`. `--main-build` installs this checkout's `dist/` as the managed build in the sandbox's Rerail home with
autostart on. Pi needs it, since Pi run from a checkout keeps a runtime in each process. `SUBAGENT_KEEP=1` keeps the
sandbox, and so its database and transcripts.
