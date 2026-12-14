# 0790. A repository's checkouts share one resident `.rerail` session, each keeping its own runs

Status: built. Builds on 0727 (a checkout's `.rerail` rules check each edit in a resident session), 0780 (a removed
checkout's work starts no child), 0781 (`.rerail` checks end in bounded time with a true status) and 0789 (the
repository walk enters no nested checkout).

## Intro

0727 gave each checkout a resident session child of its own. A Claude Code session whose subagents each work in a
worktree of their own (`.claude/worktrees/agent-<id>`) so opens one child per worktree, and each opens with a cold run
of every rule over the whole worktree, though its files are the main checkout's: 113 s for the TypeScript pack's 23
rules on a 1,769-file repository, 200 s for the TypeScript, JavaScript and complexity packs' 67, past the 600 s
deadline for the person's 99. With 0781 those runs end, but every worktree pays one, one at a time, in the pool's one
queue, and each child holds 1-1.2 GB.

The engine keys what a session keeps of a file by its path in its checkout and its content, and the native
`RrSession` already takes the checkout root per run. One session given another worktree's root ran that worktree's
first run in 1.5 s (TypeScript) and 2.8 s (67 rules) with byte-identical findings to a fresh session's, each further
worktree adding 10-25 MB. Between the main checkout and the worktrees nested in it a run cost about 58 s, the walk
under the `file` and `package*` rows entering the nested worktrees; 0789 removes that.

## Decision

1. **One child per repository and pool** (`rr-repository-session.ts`, `RepositoryRrSession`). A repository is its
   common Git folder (`repositoryOf`, as 0781's over-budget memory keys it); a checkout outside Git is its own. The
   first checkout of the repository that runs starts the child; every other checkout's runs go to it, each naming its
   checkout (`RrSession.run(root, …)`). A clone with a Git folder of its own is another repository.
2. **What a check is judged by stays the checkout's** (`CheckoutRrSession`): its last completed run and rule set (a
   check's `before`, so no finding of another checkout's run is a change an edit made), how long its checks take
   (`quickWithin`), its waiting check (checks asked in two checkouts are two runs, never one), its folder identity,
   its holders, its lost and retry state. A checkout's first run has no run before it, wherever the child was warm:
   it takes a scan's deadline and the `run` priority, as before.
3. **Runs go one at a time through the child** (`RrSession`'s tail), each a whole request, each a turn of the pool.
4. **Outputs by checkout, then rule set** (`out/<checkout>/<rule set>`). The child removes only the checkout's earlier
   rule-set directories (`rr-child.ts`), never another checkout's; a checkout that stops using the session has its
   directory removed after the runs asked before (`RrSession.forget`).
   **Amended.** The session now uses numbered directories (`out/<number>`) instead. When it retires an output,
   it releases the records between runs and removes the directory separately. It reuses the path only after
   both steps succeed.
5. **Counted once, let go with the last checkout.** The repository's session is the pool's memory member: one child,
   its size the most it reported. A checkout whose last holder ends, or whose folder is removed or replaced, stops
   using it (`#leave`); the child is killed only when no checkout uses it. A removed checkout's place goes at its
   check's turn (0780) or the pool's next turn (`sweep`), logged with how many other checkouts keep the child.
6. **Whatever ends the child ends it for every checkout using it.** An eviction marks each as evicted (each starts it
   again where its size fits, once per rule set, as 0781 §6), logged once naming the checkouts. A run that failed in
   the child or was killed at a budget ends it for the others too (`RepositoryRrSession.ended`): each is lost with
   the reason and starts another child at its next check or rules load, reading cold, since nothing it ran failed.
   The checkout whose run passed a budget is lost for those rules alone (0781 §3), and a first run that did is still
   kept for the repository, so the others skip theirs; a check that did is not, the others' next run being a first
   run of a child that holds nothing yet. A child that exited on its own stays lost for the checkouts that ran on it;
   a checkout that had not starts a new one. A check queued after its checkout's warm run, whose child was ended while
   it waited, keeps its place in the pool's queue, but its turn runs it as the first run it is: skipped where another
   checkout's first run passed a budget, with a scan's deadline, and a kill of it is a first run's.

Rejected: copying a warm checkout's session store to a new worktree (the store is not the warm state: `Handle::open`
starts memo, retained strata and plans empty, so the copy reads cold); sharing a memo between separate children (an
atom-safe shared memo is native work and leaves each child its own cross-file state and plans); a session per
checkout within one child (each would keep an empty memo of its own); a key by commit (worktrees on other commits
share most files, and the engine checks each file's content anyway); remembering a killed check for the repository
(`overBudgetMessage` speaks of a first run, and a child holding three checkouts' state is no evidence one fits alone).

## Checked

- `rr-checkout-session.test.ts`, "a repository's resident .rerail session, shared by its checkouts": the main
  checkout and a worktree run on one child, each run naming its checkout, each check's `before` its own checkout's
  findings, two checks asked together two runs, the worktree's first run a scan's deadline; letting one checkout go
  forgets its outputs and keeps the child, the last closes it; a removed worktree stops using the child at the pool's
  next turn and its check fails as removed, the main checkout's check running on the same child; the child counts
  once in the pool's memory, an eviction ends it for both checkouts, logged once, and both start one new child; a run
  killed at its memory cap or failed in the child ends it for the other checkout, which starts another and reads cold,
  while the first is lost for its rules alone.
- `rr-session.test.ts`: one session's runs over two checkouts, one edited between, find in each what a fresh session
  finds there, spans and fixes alike, each checkout's outputs kept until it is forgotten.
- On a 4-vCPU, 12 GiB machine (the child's engine on 1 thread), the person's repository with the TypeScript,
  JavaScript and complexity packs (67 rules), this build over Rerail 0.2.4 and its engine (without 0789), the replay
  of one Claude Code session with 4 subagents in new worktrees, 6 writes each, 30 s apart. First replay, daemon just
  started: the main checkout's cold run took 330 s and the first worktree's first run after it about 290 s (the main
  checkout's walk entered the 4 worktrees nested in it: 0789's cost); that worktree's 6 writes completed, and the
  other 3 worktrees' 18 checks ended not checked at their 600 s wait. Second replay, 4 new worktrees on the warm child:
  each worktree's first run took 7-9 s, and all 24 writes' audits completed, 3.3 s median from the write to the
  audit's end (8-11 s for each worktree's first write, 3.1-3.6 s for the rest), no failure. One child, about 2 GB,
  served the main checkout and the 5 worktrees that ran.
