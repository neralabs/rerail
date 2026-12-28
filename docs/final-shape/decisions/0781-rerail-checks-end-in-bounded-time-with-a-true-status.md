# 0781. `.rerail` checks end in bounded time with a true status, and a ready checkout's check goes before cold runs

Status: built; §3 superseded and §5 revised by 0796 (Rerail turns an over-budget rule set off for the repository until
the person acts, keeps that across restarts, and shows it on every surface); §2 revised by 0799 (a check whose turn
did not come is checked again without another write). Builds on 0727 (a checkout's `.rerail` rules check each edit in a resident session, its runs taking
turns in the process's pool, with runs after edits as the fallback), 0729 (a check is waited for where its last one
ended within the boundary's wait) and 0780 (a removed checkout's work starts no child).

## Intro

On a 1,769-file TypeScript repository with 99 pack rules (complexity, javascript, typescript, react), one Claude Code
session whose subagents each work in a worktree of their own, no `.rerail` check finished. Each checkout's resident
session opens with a cold run of every pack rule over the whole checkout; there that run never ended within its 600 s
deadline. Five behaviours made that one fact into checks that never ended, and failures that said what had not
happened:

1. **One first-come queue.** Every turn of the daemon (each checkout's cold first run, each edit's check, each run
   after edits, each audit's run) waited behind every turn asked before it, with no limit on the wait. Four worktrees
   opened in a minute queued four 10-minute cold runs; a check asked after them waited 40 minutes or more. Audits stayed
   `running` for 33 minutes on the replay and averaged 23 minutes in the person's database.
2. **A deadline kill lost nothing but the child.** The killed outcome was not a failed run, so the session was not
   started again, and every later edit in that checkout became a run after edits: the same whole-checkout cold run,
   with a 300 s deadline, which could not fit either. Each new worktree of the repository paid another 10 minutes for
   the same end.
3. **Checks that never ran said they ran past a deadline.** A check asked of a session already killed got the killed
   session's starting budgets (`ran past its deadline of 600000 ms`) at its turn, though no run of it had started; a
   check killed at its own 300 s deadline said 600000 too.
4. **Eviction cycled.** Past the pool's memory budget, the least recently used session was ended, though a check of
   it was waiting for its turn (the longer it waited, the older its last use), and that check failed. A rules load
   started it again whenever what it last reported (its idle size) fit; its cold run then peaked higher and ended the
   next session, without end.
5. **The status line said only `audit failed (N failures)`.** `rr-violations.ts` calls a budget kill a coverage gap,
   but the checks and runs after edits recorded it as failed.

Closing a session's lane left its queued checks `running` until their turn or the audit store's idle sweep, and their
late finish hit a closed audit store (`a .rerail check was not recorded: The database connection is not open`). A
worktree's first edit made before any lane of it opened got no audit at all: a walk asked another lane whether the file
was read, and that lane's answer counted its JSON code rules only, not its `.rerail` rules.

## Decision

1. **Checks before cold runs** (`rr-run-slots.ts`). A turn asks with a priority: `check` for a session's run after a
   completed run of the same rules, `run` for every run that reads a checkout cold (a first run, a run after edits, an
   audit's run). The pool begins the first `check` waiting, else the first turn waiting. One child still computes at a
   time: a ready checkout's check waits for the turn going on and the checks before it, never for queued cold runs, and
   a boundary waits for it on that count (`quickWithin` reads `ahead("check")`). A check asked while its own session's
   cold run goes on still follows it.
2. **Every turn waits at most its own deadline** (`TurnAsk.waitMs`, `turnWaitMs`). A turn not begun by then ends
   `waited` (how long, its wait, how many turns were ahead) and starts no child. A session's check counts its wait from
   when the check was asked, its own session's run before it included, and settles `waited` at once when it passes. A
   check's audit so ends within its wait and its deadline; a run after edits that waited out records its gathered
   files as not checked (`RrRunOwner.missed`); an audit's run records each of its rules so.
3. *(Superseded by [0796](0796-rerail-turns-an-over-budget-rerail-rule-off-until-the-person-acts.md) §1–2: a stop holds for the repository,
   across restarts, until the budget is raised, the rules change or the person chooses Try again.)* **A run killed at its deadline or
   memory loses the session for its rules** (`#overBudget`). The session does not
   start again for those rules until they change or the daemon starts again; each later check of them ends at once,
   with no turn, as `unrun` over budget; no run after edits is made for them (`CheckoutRerailRuns.gather` routes by
   `takesChecks`, and a check's files go to no run after edits while `overBudget`). A first run that did so is kept
   for the repository (its common Git folder) and the rule set (rule files inside the checkout taken relative to it),
   for the daemon's life (`rr-over-budget.ts`): every other checkout of the repository skips that first run the same
   way, saying which checkout's run passed which budget.
4. **A check that did not run says so, and why.** A check asked of a session that cannot run ends at once (`RrUnrun`):
   over budget, or lost (its process ended, a run failed, it could not start, its sessions ended), the lost kind
   failing its rules with `The .rerail check did not run: …` and handing its files to the runs after edits as before.
   `RrSession` reports each run's own deadline in a killed outcome, and a run asked of it once lost fails with `the run
   did not start: …` instead of passing on another run's budgets.
5. *(Revised by [0796](0796-rerail-turns-an-over-budget-rerail-rule-off-until-the-person-acts.md) §3–6: the status line also says `N rules
   turned off by Rerail: over budget`, and the stop is shown in the dashboard and told to the agent.)* **Budget
   stops are coverage gaps.** A killed run, a wait past the bound and an over-budget check give each rule a
   `budget-exceeded` failure of clause `run` at stage `evaluate` with no path, which `isCoverageGap` counts: the check
   or run completes unless another failure fails it. The session summary counts these rules apart
   (`outOfBudgetRuleCount`, of `outOfWorkRuleCount`), and the status line says `N rules over budget in this checkout`.
   An audit with exactly one listed failure carries it (`onlyFailure`), and the status line says `audit failed:
   <file>: <reason>`. Both fields are optional in the footer's contract, for a daemon from before them.
6. **Eviction protects waiting checks and cannot cycle** (`PoolMemory`, `CheckoutRrSession`). A session a check waits
   for (`wanted`: asked and not begun) is ended only after every other member not holding the turn; a session's size
   is the most its children reported, not the last report; a check whose session was ended starts it again at its
   turn where that size fits beside the others, reading cold, rather than failing; a session started again after an
   eviction and ended again does not start again for the same rules until they change.
7. **Every kill, eviction, removed child let go, wait past the bound and first skip is written once to `daemon.log`**,
   with the checkout, the reason and the figures (deadline, wall time, peak, or the pool's sum, budget and children).
8. **Closing lets go at once.** `RerailEditChecks.close` records each check going on `interrupted` while the audit
   store is open, and a check's later end records nothing. The last session leaving a checkout ends its waiting check
   and takes it out of the pool's queue. Each turn that begins first lets go of the resident children of checkouts
   removed since (`PoolMemory.sweep`), extending 0780 to idle children.
9. **A worktree's first edit is checked.** `NativeCodeRuleEnforcer.readsPath`, which answers a walk for a worktree
   whose lane is not open, counts the files a `.rerail` rule takes, as its own `acceptsPath` does, so the walk keeps the
   file and opens the worktree's lane.

Rejected: two children computing at once, a check beside a cold run (it would give the engine every core while the
person works, and nothing measured that it pays; with a check first and cold runs bounded the check waits for one turn
at most); one queue per checkout sharing a thread budget (the same two-children question, with more state); falling
back after a budget kill with a longer deadline (the run after edits reads the same checkout cold, with no store);
remembering an over-budget rule set on disk (a machine less loaded, or a daemon updated, should try again); a status
of its own for not checked (`completed` with gaps already means rules that could not finish, and every reader knows
it).

## Checked

- `rr-run-queue.test.ts`: a check asked after two cold runs begins after the turn going on, before them; a turn not
  begun within its wait ends `waited` and starts no child while the turns behind it run; a run after edits that waited
  out tells its owner, which records it, and the next write runs.
- `rr-checkout-session.test.ts`: a first run stopped at its memory loses the session for its rules, later checks end
  at once unrun with no new child, other rules start again; a first run stopped at its deadline in a Git repository makes
  a worktree of it skip its first run, the log told once each; a check whose turn waits past its wait ends `waited`; the
  last session leaving ends a waiting check and empties its place in the queue; a removed checkout's idle child is let
  go at the next turn; a waiting check's session outlives an idle older one under the budget; an evicted session starts
  again at its check's turn where its peak fits, once for its rules; a ready checkout's check goes before other
  checkouts' cold runs.
- `rr-edit-checks.test.ts`: a check killed at 300 s records gaps naming 300000 and hands nothing over, and the next check
  ends at once not checked; a check that waited out completes not checked and its lines are reported at the file's next
  check; closing records a waiting check `interrupted` once, and nothing when its run ends.
- `rr-edit-runs.test.ts`, `rr-session.test.ts`, `rr-checkout-runs.test.ts`, `audit-store.test.ts`,
  `session-presentation.test.ts`, `checkout-code-rule-router.test.ts`: a killed run after edits completes with gaps; a
  run's own deadline is reported and a later run says it did not start; an over-budget checkout gathers no run after
  edits; the summary's `onlyFailure` and `outOfBudgetRuleCount`; the status line's items; a worktree's file only a
  `.rerail` rule takes, found by a walk another lane answered, is checked.
