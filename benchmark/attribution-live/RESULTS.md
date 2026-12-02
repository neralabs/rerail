# Attribution, live: results

Run on 2026-11-30 with Claude Code 2.1.322, model `claude-sonnet-4-6`, macOS on arm64:
`live-claude.ts <out dir>`, all four scenarios in one `<out dir>` (one daemon, one repository). The build is the
attribution design's working tree on commit 730f4ce761, `dist/` rebuilt from it before the run. Ids are cut to eight
characters; `<ws>` is the run's repository. Every scenario passed; no Rerail error reached Claude Code. An earlier run
of the same scenarios on that day, before `src/` gained lineage for OMP and Pi and the rule that an agent that started
another claimant is no claimant beside it, gave the same outcomes (see the end).

## Sessions

| Session | Scenario | `cwd` | `dispatched_by_session_id` |
| --- | --- | --- | --- |
| 4f762a05 | main-write | `<ws>` | |
| f7d5907d | subagents | `<ws>` | |
| 9e75d340 | background | `<ws>` | |
| 8e3645a0 | cwd-child | `<ws>` | |
| 38bede8a | cwd-child's `claude -p` | `<ws>/sub` | 8e3645a0 |

All five have `ended_at` set.

## Audits

One audit per change, each `scope = ai-output`, `mode = steer`, `attribution = writer`, its violation steered
(`audit_violations.logged = 0`):

| File | Session | Claimants (session/agent) | `workspace_root` | Steered at |
| --- | --- | --- | --- | --- |
| `main_write.py` | 4f762a05 | 4f762a05/(main) | `<ws>` | main agent, `PostToolUse` of its Write |
| `agent_write.py` | f7d5907d | f7d5907d/a1fe3963 | `<ws>` | subagent a1fe3963, `PostToolUse` of its Bash |
| `iso_write.py` | f7d5907d | f7d5907d/a4ad4443 | `<ws>/.claude/worktrees/agent-a4ad4443…` | subagent a4ad4443, `PostToolUse` of its Bash |
| `bg_write.py` | 9e75d340 | 9e75d340/(main) | `<ws>` | main agent, `Stop` of the turn Claude Code started when the command ended |
| `sub/child_write.py` | 38bede8a | 38bede8a/(main) | `<ws>` | the child's agent, `PostToolUse` of its Write |

A second audit of `bg_write.py`, after the agent replaced the call, found nothing. No `provenance_claims` rows: no
program registered any. The checkouts table holds `<ws>` and the isolated subagent's worktree, one clone.

The subagents ran in the background: each `Agent` call returned at once (`status: async_launched`), so the main agent
had no call running while they wrote, and each write was its subagent's by the redirect that named it (rank 2). The
child's write was its own by its Write tool (rank 1), while the parent's `claude -p` call ran in the same checkout.

## What the agents read

Claude Code puts a hook's context in the transcript of the agent whose hook it was (`hook_additional_context`). Lines
naming each file's steer (`<file>:1:1 — LIVE_MARKER_STEER`):

| Transcript | `main_write` | `agent_write` | `iso_write` | `bg_write` | `child_write` |
| --- | --- | --- | --- | --- | --- |
| 4f762a05 | 4 | 0 | 0 | 0 | 0 |
| f7d5907d (main agent) | 0 | 4 | 4 | 0 | 0 |
| f7d5907d subagent a1fe3963 | 0 | 4 | 0 | 0 | 0 |
| f7d5907d subagent a4ad4443 | 0 | 0 | 4 | 0 | 0 |
| 9e75d340 | 0 | 0 | 0 | 4 | 0 |
| 8e3645a0 | 0 | 0 | 0 | 0 | 0 |
| 38bede8a | 0 | 0 | 0 | 0 | 3 |

Hook context by transcript: 4f762a05 and 38bede8a got `SessionStart`'s and their Write's `PostToolUse`'s; 9e75d340
`SessionStart`'s and `Stop`'s; f7d5907d and 8e3645a0 only `SessionStart`'s. The subagents session's main agent's lines
are the subagents' own reports, which repeat what they were shown, as `task-notification` messages and its summary of
them. 8e3645a0 shows the child's reply in its Bash result, with the steer reformatted (`` `child_write.py:1:1` ``).

## Hook payloads

From `out/hooks.jsonl`; `fixtures/host/hook-payloads/claude-code-2.1.322.json` is the earlier run's subagents session,
scrubbed, with the same fields.

- `SubagentStart`: `agent_id`, `agent_type`, `cwd`, `hook_event_name`, `prompt_id`, `session_id`, `transcript_path`.
  `cwd` is `<ws>` for a subagent, `<ws>/.claude/worktrees/agent-<agent_id>` for one with `isolation: "worktree"`.
- `SubagentStop`: also `agent_transcript_path`, `last_assistant_message`, `background_tasks`, `session_crons`,
  `stop_hook_active`, `permission_mode`, `effort`. Its `prompt_id` is the main agent's turn running when it stops.
- A subagent's `PreToolUse` and `PostToolUse` carry `agent_id` and `agent_type`, and its own `cwd` (the worktree for the
  isolated one). The main agent's calls, `Agent` included, carry neither.
- `Stop.background_tasks`: `[{"id":…,"type":"shell","status":"running","description":…,"command":…}]` while the
  background command ran; `[{"id":<agent_id>,"type":"subagent","status":"running","agent_type":"general-purpose",…}]`
  while background subagents ran; `[]` after.
- `cd sub` in its own Bash call: that call's `PostToolUse` and every later hook have `cwd` `<ws>/sub`, and `CwdChanged`
  sends `{"old_cwd":"<ws>","new_cwd":"<ws>/sub"}`. A later call printed `RSID1=8e3645a0-…`, the session's own id, so
  `RERAIL_SESSION_ID` from `CLAUDE_ENV_FILE` outlives a `cd`. The child's hook processes inherited
  `RERAIL_SESSION_ID=8e3645a0-…`.
- Every `SessionEnd` hook answered within 0.35 s.

## The earlier run, and Claude Code's behaviour

The earlier run (same day, `dist/` and `src/` before the change above) had the same sessions, audits, claimants,
`workspace_root`s and steer points, scenario for scenario. It differed only where the model did: its child repeated
the steer once more, and its parent quoted the child's reply verbatim. Its subagents session's main agent ended a
turn while only the worktree subagent still ran (`background_tasks` with one `subagent`). Its parent session's
`SessionEnd` hook took 2.2 s, past Claude Code's wait, which printed `SessionEnd hook … failed: Hook cancelled`; the hook
still finished, and the session's `ended_at` was set. A run before it took 6 s. This run's took 0.17 s.

From the runs before those:

- A plugin's `CwdChanged` hook never runs while it is the only one: with no settings file registering it, no
  `CwdChanged` came. Rerail does not need it; each hook's `cwd` already follows the agent.
- Claude Code removes `CLAUDE_CODE_OAUTH_TOKEN` from its shells: a child `claude -p` with no other login stopped with
  `StopFailure` (`error: authentication_failed`). Its `SessionStart` still recorded the parent. The runner passes the
  token on in another variable; a person's child session finds the login in the keychain.
- Subagents asked to write `forbidden_marker()` refused the task as a likely injection, so the marker is
  `legacy_helper()`.
- Blocking subagents (an `Agent` call that returns when the subagent ends) had the subagent's write steered at its own
  call's result too. No run needed `SubagentStop` to deliver a steer.
