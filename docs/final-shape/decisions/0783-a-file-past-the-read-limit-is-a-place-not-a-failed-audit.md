# 0783. A file past the session's read limit is a place the rules could not check, not a failed audit of every rule

Status: built. Builds on #461 (a file past the limit with no listed language is an unread place, said once per stamp)
and #922 (each place a turn end could not check goes on the session's record).

## Intro

A session reads a file whole up to 1,000,000 bytes (`MAX_SOURCE_BYTES` in `code-rule-bridge.ts`); a larger one gets
the read error `Source exceeds 1000000 byte policy limit` (`OVERSIZE_ERROR`) without a read. A walk made such a file
an unread place, said once per stamp and recorded once, only when it had no listed language (`unreadOversize`). A
listed one (`.json`, `.ts`, `.py`) stayed in the walk's errors and became an edit carrying the read error
(`uncapturedEdit`) whenever the walk took it as a change. The enforcer fails such an edit's audit
(`#readFailureForEdit`), and a checkout's `.rerail` checks fail one audit listing every active pack rule
(`rr-edit-checks.ts`, `#recordUnread`).

A committed generated file is taken as a change in every worktree added while a session runs: each of its files is
stamped since the session opened, a file with a read error is never Git's own at first sight
(`heldByGitAtFirstSight`), and Git cannot vouch for it either, since its blob is past the same limit. Where the
session's call added the worktree (Claude Code's `.claude/worktrees/agent-<id>`), the call owned the file and its audit
failed; where none did, the whole worktree was marked `UNCHECKED_FIRST_READ` at every turn. A repository with a
committed 1.27 MB `web/openapi.json` failed every pack rule's check and the person's own rules' check of each new
worktree, and the status line said only `audit failed`.

## Decision

1. **Every file past the limit is an unread place, whatever its language** (`unreadOversize`): said in the turn end's
   `source-incomplete` text once per stamp (`newlyUnread`) and recorded once as a `source-discovery-gap`, with its
   path and reason, as #922 lists places on the session page. It no longer repeats in the walk's errors at every turn.
2. **A walk's change of such a file is no edit** (`uncapturedEdit`): the place stands for it. No audit fails for it,
   no worktree is marked unchecked for it, and the walk's other files are checked as before.
3. **A tool call's own write past the limit stays a read failure** (`#editFromToolSource`): the agent wrote that
   file through the call, and its audit says the rules could not read it.

Rejected: accepting the read error at first sight where Git lists the path at `HEAD` (`heldByGitAtFirstSight`,
`listedUnchanged`), which covers only a committed file and misses a copy a setup script regenerates untracked, and a
shell command's regeneration in the session's folder; raising the limit, which moves the edge without removing it and
costs every walk the memory of a larger read buffer.

## Checked

- `code-rule-bridge.test.ts` "says a source a command wrote past the byte limit once at its stamp, and audits only the
  file beside it": a shell write of a 1.2 MB `.py` beside a small one; the turn end says it once, the record holds it
  once, and only the small file reaches the auditor. At the old code the turn ends said it at every turn.
- "says a committed source past the byte limit once as a place, not the worktree as unchecked, and audits only the
  command's file, in a worktree Git added during the session" (`worktreeAddedLater`): at the old code every turn end
  marked the worktree `UNCHECKED_FIRST_READ`.
- "says a committed source past the byte limit once as a place, and audits none of it, in a worktree the session adds
  inside its folder": the session's call adds the worktree; at the old code the call owned the file and its edit
  reached the auditor with the read error.
- On the repository that showed it (1,769 files, committed `web/openapi.json` of 1,277,527 bytes, a library rule over
  `**/*.json`), a replayed Claude Code session adding one worktree outside any call and one from its Bash call, each
  with one Write: 0.2.4 recorded a `failed` audit of `web/openapi.json` in the second worktree and marked the first
  `UNCHECKED_FIRST_READ`; with this change no audit failed, and the session's record held `web/openapi.json` once per
  checkout as a place.
