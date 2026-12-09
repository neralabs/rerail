# 0794. A new session's first edit waits for its rules, as a reopened session's does

Status: built. Builds on 0727 (§2: a reopened session's boundary waits up to 20 s for its rules) and 0792 (a
checkout's rules wait to open only for a first run the pool starts now). Departs from #143 for a hook host's first
start: a boundary there no longer answers at once while the session's rules open.

## Intro

A session's code rules open after it starts: the storage attach, then the checkout's `.rerail` open, which waits up
to `OPEN_WAIT_MS` (5 s) for the first run (0792). At a first start, every boundary before that answered without code
rules (`code-rules-pending`). A tool call answered so was never begun on the evaluator: no pre-image was read, nothing
was claimed in the repository's claims, and its edit was found by the session's first walk, later. That one gap gave:

- the first edit steered a turn late (#623), on most first edits since #1166 made the open wait for the first run
  (#1458);
- a short headless session's edit never checked: it ended before any walk found it (#1425);
- the late check reporting the file's old violations, on lines the edit did not touch: no pre-image (#1439);
- another session's reader recording the edit as no agent's: the call was claimed only once the rules opened (#1459).

A reopened session (after an idle close, a daemon restart or a resume) did not have the gap: since #503 its
boundaries that need the rules wait for them, up to 20 s, inside a hook's 30 s.

## Decision

1. **A hook host's session waits for its rules at its first start too** (`rulesWaitWhileOpening`, in place of
   `rulesWaitOnReopen`). Claude Code, Codex and Cursor; OMP and Pi, whose tool calls run in the agent's own process,
   still do not wait. The bound is the reopen's, renamed `RULES_OPEN_WAIT_MS` (20 s, was `REOPENED_RULES_WAIT_MS`),
   and so is the rest of its policy: a read or search does not wait; past the bound, the session's later tool calls do
   not wait again and only its turn ends do. A call that waited is begun as every later one is, and its edit is checked
   at its own result. A call whose hook gives up while it waits stops waiting and goes on without the rules, its window
   opened then, as before this decision: its tool may run before the rules open, and the session's first walk, which
   the open starts, must find its write inside a window of the session's.
2. **A call made while the evaluator opens is claimed at once.** The bridge is told its session when it is built
   (`sessionId`), so `#beginClaim` registers the call in the repository's claims before the open names the session.
   The session is not `live` until its open registers its home, so another session's reader that finds the write first
   audits it once as that session's and owes it the steer (`steerTied`). This covers the calls that do not wait. Where
   the evaluator cannot open, those claims are interrupted and let go, as a close lets them go.

The open still waits for the first `.rerail` run (0792 is unchanged): without it the first edit's `.rerail` check
would run on a session not yet measured, which no boundary waits for (0727 §5, `quickWithin`).

Rejected: reading pre-images in the window without waiting (05af1bfdf took that out of #665: a call the daemon takes
up after its tool wrote reads the edit's own text as the pre-image); dropping the open's wait for the first run (the
first edit's `.rerail` steer would come late); a shorter bound than the reopen's (the open on a large checkout can
take longer than 5 s, and a bound past which the edit is unchecked at its result should be the one sessions already
have).

Left open: a first open that takes longer than 20 s still checks those edits late, its turn end still waiting; a
session that ends while its rules still open past the bound checks nothing at its end.

## Checked

- `code-rule-runtime-lifecycle.test.ts`, "a Claude Code session's first start while its rules open": its first edit
  and shell command wait; its steer names only the lines its first edit changed; a read does not wait; past the bound
  the agent is held once and the turn end still waits; a call its hook gave up on is still checked.
- `call-claims.test.ts`, "a call made while the session's evaluator still opens"; `who-wrote-it.test.ts`, a call made
  while its session's rules open, found first by another session, steers that session once.
- A daemon of this build and the built Claude Code hook (macOS, Apple silicon), a new checkout per session with the
  complexity, JavaScript and TypeScript packs, the first Write right after the prompt, 5 sessions each:

  | | before | after |
  |---|---:|---:|
  | first PreToolUse answered in (a hook alone: 0.15-0.2 s) | 0.16-0.18 s | 1.36-1.78 s |
  | first Write's steer | none in the turn, in 5 of 5 | in its own PostToolUse, in 5 of 5 |
