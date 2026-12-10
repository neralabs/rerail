# 0792. A checkout's rules wait to open only for a first run the pool starts now, beside the storage attach

Status: built. Builds on 0727 (a checkout's `.rerail` rules check each edit in a resident session, §2's opening wait
and §5's pool), 0781 (`.rerail` checks end in bounded time) and 0790 (a repository's checkouts share one session).

## Intro

A Claude Code subagent's first write in a new worktree (`.claude/worktrees/agent-<id>`) opens that checkout's rules in
the session, and its PostToolUse answers once they have opened. On a 1,769-file repository with 99 rules on, at a
load average of 9 to 12 on an 18-core Mac, that opening took 7.0 to 7.7 s, one after the other:

- the storage attach, whose Git discovery of a worktree no process has read yet takes 1.7 to 2.6 s (0.03 s on the
  main checkout; a second discovery of the same worktree takes 0.05 to 0.18 s);
- then the `.rerail` open (`CheckoutRerailRuns.open`), which waits up to `OPEN_WAIT_MS` (5 s) for the session's first
  run over the checkout and the check that measures it. It hit the 5 s every time: on the shared child the first run
  took 6.5 to 8.5 s and the measuring check 6 to 7 s, and the second and third worktrees' first runs queued behind the
  runs of the worktrees before them.

A Claude Code session's subagents all carry the parent's session id and project folder, so their hooks go to one
lane of the daemon (`engine-service.ts`, `laneOf`): the third subagent's first PostToolUse waited for the second's
opening, then its own (14.7 to 15.4 s), and the subagents' next SubagentStart and PreToolUse waited behind them (5.6
to 7.9 s). Rerail 0.2.4 on the same machine showed the same: 7.1 to 7.9 s, 13.4 s for the third. The E2E replay of
the person's load at a higher load average saw 25.5 s.

The 5 s bought nothing there. A wait for a run that has to queue behind another cannot end within it, which is 0727
§5's own rule for a check (`quickWithin`: a boundary does not wait for a check behind another run); and until the
measuring check ends, the first edit's check is not waited for anyway. On an idle pool the wait still pays: 0790's
first run of a worktree on a warm child is 1.5 to 2.8 s, so the first edit is checked warm and steers in its answer.

## Decision

1. **The `.rerail` open starts beside the storage attach** (`NativeCodeRuleEnforcer.openWorkspace`). It reads the
   catalog's `.rerail` rules, not the native workspace, so the rules open once both have ended: the opening takes the
   longer of the two, not their sum. A failure of the open is still the opening's, thrown once the attach has ended.
2. **The open waits only for a run the pool starts now** (`CheckoutRerailRuns.open`, `CheckoutRrSession.turnFree`).
   Read before the first run is asked for: where no run holds the pool's turn or waits for it, the open waits for the
   first run and its measuring check up to `OPEN_WAIT_MS`, as before; else it returns at once, and the first run goes
   on in the background behind the others, as it did past the 5 s. Its edits are checked as any edit made before the
   first run ends.

Rejected: dropping the wait for every lane but the session's starting checkout (an idle pool's worktree would lose
the warm first edit 0790 bought); a shorter wait (a first run queued behind another cannot end within any wait shorter
than the run ahead of it); opening a subagent's worktree at SubagentStart (Claude Code names no worktree there: its
cwd is the parent's). Left for a decision of its own: a lane per subagent in the daemon, so one subagent's opening
holds no other's hooks; a session's events are ordered by its one lane today, and its records depend on that order.

## Checked

- `code-rule-enforcer-mechanical.test.ts`, "starts the checkout's .rerail open beside the storage attach": the open
  begins while the attach is pending, and the workspace opens only once both have ended.
- `rr-checkout-runs.test.ts`: an open on an idle pool waits for its first run until 5 s have passed; an open while
  another run holds the pool's turn returns with no time passing, its first run asked for.
- `rr-checkout-session.test.ts`, "finds the pool's turn free only while no run holds it or waits for it".
- The replay above (the person's 1,769-file repository, the TypeScript, JavaScript, complexity and React packs; the
  main checkout warm; 3 subagents 4 s apart, each in a new worktree, a Write 2 s after its start and another 10 s
  later), this build's daemon before the change (4 replays) and after it (2), load average 7 to 14, hook times in
  seconds:

  | hook | before | after |
  |---|---:|---:|
  | 1st worktree, first PostToolUse | 7.0-7.7 | 5.4, 5.5 |
  | 2nd worktree, SubagentStart (behind the 1st's PostToolUse) | 5.6-6.4 | 4.0, 4.0 |
  | 2nd worktree, first PostToolUse (pool busy: no open wait) | 7.4-7.7 | 2.5, 2.7 |
  | 3rd worktree, SubagentStart | 1.6-2.4 | 0.2, 0.2 |
  | 3rd worktree, first PostToolUse (behind the 2nd's) | 14.7-15.4 | 5.0, 5.3 |
  | 1st worktree, next PreToolUse (behind the 3rd's PostToolUse) | 7.0-7.9 | 0.2, 0.2 |
  | every later PreToolUse and PostToolUse | 0.2-0.3 | 0.2-0.3 |

  The 1st worktree opened on an idle pool and still waited its 5 s. Every write's check completed where the session
  stayed open after its Stop: from the write to the check's end, 18 to 21 s for the 1st and 2nd worktrees' writes (7
  to 26 s before). The 3rd worktree's first run, asked while the 2nd's ran, waited behind the other worktrees' checks,
  which go first (0781), and started 32 s after it was asked instead of 4 s: its writes' checks ended 41 and 31 s
  after them (23 and 25 s before), the subagents' edits no longer spaced out by the answers that waited. In the replay
  whose daemon stopped at the Stop, those two checks ended `interrupted`.
