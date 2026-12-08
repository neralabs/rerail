# 0780. A removed checkout's `.rerail` work starts no child and ends interrupted, saying the checkout was removed

Status: built. Builds on 0727 (a checkout's `.rerail` rules check each edit in a resident session, its runs taking
turns in the process's pool, with runs after edits as the fallback).

## Intro

Claude Code runs each subagent in a worktree of its own (`.claude/worktrees/agent-<id>`) and removes it once the
subagent is done. With several subagents the `.rerail` pool's queue (`PROCESS_SLOTS`, one child computing at a time)
is minutes deep, so a subagent's last checks often wait there past its worktree's removal. When such a check's turn
came, the checkout's session started its child (or used the one it had) on a folder that was gone; the engine answered
`<worktree>: not a readable directory`, the check recorded a `failed` audit with that failure for every rule (99 on
the repository that showed it), the session was lost to the failed run, and its later edits' runs after edits failed
the same way, each starting a child, the daemon logging `repository reuse is disabled: cannot discover Git
repository` for the gone folder. That is load on a queue already saturated, and failed audits on the dashboard and in
its history for work nobody could have checked.

The code already tells work that was left from work that failed: a run its session left ends `interrupted`, one whose
rules changed while it ran `superseded` (`rr-edit-runs.ts`), and neither fails its rules (`rrStoppedFailures` gives an
aborted run none).

## Decision

1. **Removed is no directory at the checkout's path** (`rr-removed-checkout.ts`, `checkoutRemoved`): nothing there,
   or no folder. A folder this process may not read is still there, and a run's failure there says why.
2. **Checked when the pool's turn comes, and again when a run gave no findings.** The checkout's session checks at the
   start of its turn (`CheckoutRrSession`'s run): a removed checkout starts no child, the session's child (if any) is
   closed and leaves the pool's memory, and the run fails with nothing read, without losing the session, so a worktree
   added again at the path starts a new one cold. The runs after edits check as their turn comes (`claim`): their
   gathered files are dropped and the run asks for no child. Both also check when a run that started ended without
   findings, a removal that cut it short.
3. **The audit ends `interrupted` with one failure** (`removedCheckoutResult`): no rule, clause `source`, code
   `source-incomplete`, stage `read`, the message naming the checkout and saying nothing was checked, as a file the
   session could not read is recorded. `interrupted` is the status of work left unfinished: the status line reports
   only a `failed` audit as trouble (`auditItems`), and a failure that names no rule is in no rule's figures. A check's
   files go to no run after edits; files gathered for one are dropped.
4. **No watcher.** A removal is seen when the checkout's work next takes its turn. A child with no work waiting in a
   removed checkout lives until then, until the pool's memory budget ends it as the least recently used, or until the
   sessions working there end; a watch of every checkout's folder would cost more than the memory it frees sooner.

Rejected: recording no audit for work that never ran (the edit's audit has started by the time its check waits, and
a person reading the history should see why that edit has no findings); a status of its own for removal (a new
`AuditStatus` reaches the store's schema, the API and every reader, for what `interrupted` already says); keeping
the failures and only dropping the child (the dashboard would still show 99 failures for nothing that ran).

## Checked

- `rr-edit-checks.test.ts` "ends a check of a checkout removed while it waited for the pool's turn interrupted,
  starting no child and letting the session's go": a warmed checkout in a pool whose turn another checkout's run
  holds; an edit's check waits; the folder is removed; the other run ends. No run reaches the child, the one child
  started is closed and none starts, the audit ends `interrupted` with the one failure, nothing goes to the runs
  after edits.
- `rr-edit-runs.test.ts` "starts no child for a checkout removed while its run waited for the turn, and records its
  audit interrupted as removed": the same with a run after edits; no child runs, its audit ends the same way.
- `rr-checkout-session.test.ts`: its checkouts are real folders now, since a run in a missing one starts no child.
