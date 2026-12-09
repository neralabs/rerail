# 0774. A checkout's `.rerail` rules check each edit in a resident engine session, and steer in the edit's answer

Numbered 0727 where it was written.

Status: built. Builds on 0063 (a long-lived run keeps the program compiled and each file's rows), 0077 (a session keeps
its cross-file part), 0116 (what an edit costs), 0183 (a warm batch recomputes nothing) and 0204 (a session is its
caller's, not the process's). Supersedes, for a session's edits, the runs after edits of the `.rerail` runner
(`rr-edit-runs.ts`), which stay only as the fallback named below.

## Intro

A pack's JSON rules steer the coding agent in the edit's own hook answer: the checkout's native workspace applies each
edit incrementally and its violations ride the answer. Since the shipped packs moved to `.rerail` (0722), their rules
did not: the edit's check never waited for them, and after 10 s of quiet (or the turn's end) a child process ran the
rules over the whole checkout, with nothing kept between runs, its findings a late steer at the next boundary. On a
medium repository that run is tens of seconds to minutes (below), so the steer reached an agent that had moved on, and
a cross-file rule's finding in another file waited the same.

The engine already had what a run after an edit needs to cost what the edit changed: a session (`corpus::session`)
keeps the store, each file's file-local rows under its content, path and program, and the retained cross-file strata,
so a run after an edit parses and evaluates only the changed files and reruns only the strata their deltas reach. It
lives in the process that holds it, so the process must live across edits.

## Measured first

A 4-core, 11 GB Linux box, the engine on 2 threads as the product gives a run on such a machine (half the cores),
no tape cache (`RERAIL_TAPE_CACHE=off`, the product's default), the release CLI (`rerail-engine run-policies`, and
`repeat` with `RERAIL_SESSION` for a session). Each pack's rules that start on. "Nothing kept": today's run after an
edit, a process of its own over the whole checkout. "Session": one process, its first run cold, then a run with
nothing changed, then a run after each of four one-file edits (a function appended, appended to again, another file
appended to, the first file restored). Corpora: this repository's own TypeScript tree (602 files) and Django REST
framework (586 files, 155 Python).

| pack (rules on) | corpus | nothing kept, after an edit | session: first run | session: unchanged | session: after a one-file edit | peak memory, nothing kept / session |
|---|---|---:|---:|---:|---:|---:|
| complexity (8) | TypeScript tree | 1.7 s | 1.2 s | 0.19 s | 0.19–0.21 s | 175 MB / 176 MB |
| typescript (23) | TypeScript tree | 39 s | 39 s | 0.48 s | 0.61–0.73 s | 0.9 GB / 1.0 GB |
| javascript (36) | TypeScript tree | 39 s | 41 s | 0.87 s | 1.28–1.52 s | 1.1 GB / 1.7 GB |
| the three together (67) | TypeScript tree | | 68 s | 1.9 s | 1.9–2.3 s | — / 1.4 GB |
| complexity (8) | Django REST framework | 1.1 s | 0.6 s | 0.21 s | 0.21–0.23 s | 0.1 GB / 0.1 GB |
| django (25) | Django REST framework | 24 s | 32 s | 14.1 s | 24.6–25.0 s | 0.8 GB / 3.9 GB |
| python (317), memo bound 4,096 | Django REST framework | 303 s | 275 s | 276 s | (not run) | 0.9 GB / 5.9 GB |
| python (317), memo bound 65,536 | Django REST framework | 303 s | 282 s | 28 s | 102–111 s | 0.9 GB / 6.9 GB |
| django (25) | a 3-file application | | 3.7 s | 0.9 s | 1.3 s | — / 0.3 GB |
| node (11) | a 3-file package | | 1.2 s | 0.22 s | 0.36–0.37 s | — / 0.1 GB |

The JSON edit check's budget is the boundary's wait for an edit's checks: 1 s for a one-shot hook (Claude Code, Codex,
Cursor: `HOOK_EDIT_CHECK_MS`), 10 s for OMP and Pi (`NATIVE_EDIT_CHECK_MS`). In a session, complexity and typescript
check a one-file edit inside a hook's second; javascript, and the three TypeScript-tree packs together, inside OMP's
and Pi's ten, 0.3–1.3 s past a hook's. The Django and Python packs do not meet either budget on a medium application
(see Gaps); Django's checks on a small one are 0.3 s past a hook's.

The session's memo of file-local rows was cleared at 4,096 entries (decision 0063), an entry per file and program: the
Python pack's 317 rules run as 109 programs, so its session cleared the memo within every run and recomputed
everything, edit or none. The bound is now 65,536 (`memo::HELD_ENTRIES`); the session child's memory budget bounds
what that keeps.

So the session decides the design for the packs whose cross-file part is small, and is no worse than a run with
nothing kept for the others: their checks steer late, as every `.rerail` steer did before.

## Decision

1. **Where the session lives: a resident child process per checkout.** `rr-child.ts --session <dir>` loads the addon,
   opens an engine session (`RrSession`, a napi class over `session::Handle`) with its store in a temporary directory
   of its own, its working directory too (never the checkout, which Windows would then refuse to remove or replace;
   each run names the checkout it reads, and the child holds no file there between runs; a checkout whose folder was
   replaced at its path gets a new session at its next run), and answers each run its parent sends over the IPC channel
   as a run of that session
   (`rr_host::run_kept`: `runRr`'s run, bound to the session, leaving the join searches to the idle job as a
   long-lived caller does, decision 0272). Not the daemon's addon: the run path's thread pool, its caches and its join
   searches are the process's, the session's memory reaches gigabytes (table above), and only a process of its own can
   be killed at a budget without taking the daemon and the JSON workspace with it. The child is bounded as a run's
   child is (`rr-budgets.ts`): its threads (half the cores), its resident memory (half the machine's,
   `RERAIL_RR_MEMORY_MB`), each run's deadline. One child per checkout where a session works (`rr-checkout-session.ts`,
   shared by every session of the process in that checkout, held and released by each); killed with the last session
   there, and with the daemon.

   **The children are one pool, which takes half the machine** (`rr-run-slots.ts`). The daemon's `.rerail` children
   (each checkout's resident child, and the slot's child of a run after edits or an audit) take turns in one queue
   (`PROCESS_SLOTS`): a session's every run, its cold first run included, waits for the runs asked for before it, and
   the runs asked for after it wait for it. One child computes at a time, so the threads working are one child's, half
   the cores, however many checkouts are open. Their memory is one budget, the same cap (`PoolMemory`,
   `rrMemoryBytes`): each child's memory reports (every 200 ms, read where its own cap is checked) are summed, the
   turn's child's with the residents', and while the sum is past the budget the least recently used session not
   holding the turn is ended, its checkout's edits going to the runs after edits (6); a check of it waiting for its
   turn ends failed. The turn's child is never ended for the budget: its own cap, the same one, bounds it. A first
   version of this decision gave each resident child its own half of the cores and let it run beside the slot's
   child, the residents together holding half the memory and the slot's child the other half: with several worktrees
   checking at once that was half the cores per checkout and the whole machine's memory, where the runs before it
   (one child at a time, `rr-run-slots.ts` since #930) held half of each however many checkouts there were.
2. **The first run when the checkout's rules load.** The enforcer's `openWorkspace` starts it (`CheckoutRerailRuns.open`)
   and waits for it at most 5 s (`OPEN_WAIT_MS`), with the check with nothing changed that it starts as it ends (5): on
   a small checkout the rules open warm and measured, so the first edit after they open is checked warm, in its own
   answer; on a larger one opening goes on, the first run in the background. A reopened session's boundary already
   waits up to 20 s for its rules to open (`REOPENED_RULES_WAIT_MS`, `RULES_OPEN_WAIT_MS` since 0794, which makes a
   new session's first edit wait too), inside a hook's 30 s. A session whose edits no
   boundary waits for (a headless `rerail scan`, which makes none: no `editCheckWaitMs`) opens none.
3. **An edit reaches the session inside its hook.** `auditGeneratedEdits` hands the batch's files that some `.rerail`
   rule takes to `RerailEditChecks.check`, whose promise the enforcer tracks as a generated edit's audit: the
   boundary's wait for the edit's checks (`settleGeneratedEdits`) waits for it, as for a JSON check. The check asks the
   session for a run that starts after the edit (`CheckoutRrSession.check`); checks asked while a run goes on share the
   next one. Every run carries every active `.rerail` rule of the checkout, whichever files changed: the session keeps
   its work under the program it ran, and a run of another rule set would compute again what the last one kept.
4. **What a check reports, in the same shape as a run after edits.** The run's findings become violations of their
   rules at their placement's mode (`rrViolations`), and the edit's own are chosen as before (`editViolations`: the
   lines written since the file's oldest unreported edit in `ai-output` scope, the whole file in `touched-files`), with
   each check an audit of its own (`ongoing`). As the native workspace reports a source an edit gave other facts, a
   check also reports the findings its run has in files it did not write that the run before it, of the same rules,
   read and did not have, where such a file was not written since that run started and the run before ran the
   finding's rule: a cross-file rule's finding the edit caused elsewhere (a model field turned numeric, a function
   marked deprecated). A rule whose policy failed in the run before (past the engine's work budget, its error) left no
   findings there, so its findings now are none of the edit's; where a failure there names no policy, no finding
   elsewhere is (`CheckoutRrSession`'s last run keeps its failures). After the rules changed, the run before carried
   another program, whose findings say nothing of the edit's: a check then reports none elsewhere
   (`CheckoutRrSession`'s last run keeps its rule set). A session's run lists the files it read
   (`paths`, `rr_host::run_kept`), so a file that only now came into the checkout's listing (one another program held
   from every read) is no finding of the edit's. A file the session could not read is recorded as a failure to read
   it, as the native check records one. Its steer goes out as `deliverSteer`'s background steer at the check's
   revision: in the edit's answer when the run ends within the wait, else at the session's next boundary. A change no
   session made (owner `repository`) is checked and recorded as the repository's, in Log, steering no one.
5. **Past the budget, the late steer.** A check whose run ends after the boundary's wait still steers, at the next
   boundary, as any late steer does. A boundary waits for a check only where the session ends one within the host's
   own wait (`CheckoutRrSession.quickWithin`, given the host's `editCheckWaitMs`: 1 s for a hook, 10 s for OMP and Pi):
   it has completed a run of the rules asked for now, and its last run after one of the same rules ended within that
   wait. A cold run (the first, or the first of rules just changed) reads every file and starts the engine, so it says
   little of what a check costs: as it ends, the session runs one check with nothing changed, in the background
   (`#measure`), the cheapest warm check there is (decision 0729: the Python pack's 2.84 s, the three TypeScript-tree
   packs' 0.79 s, milliseconds on a small checkout), and that check's time decides the next edit; a check an edit asked
   for during the cold run measures instead. Until it has ended, what a check costs is unknown, and unknown is not
   quick. The waits that cover a cold run cover it too: opening's (2) and the prompt's after the rules change
   (`takeRulesWarming`). Otherwise (the first run still going, the first run of rules just changed or its measuring
   check still going, or a pack whose checks take longer, Django's in a hook) the check goes on unwaited: a boundary
   would stop waiting for it anyway, and a check left going past a boundary's wait makes the session's later
   boundaries answer without waiting for any edit's check, JSON ones included, until it ends (`waitsBehind`). The
   turn's end waits for such a check of the session's edits, made once the session was ready (`settleUnwaitedChecks`,
   never overdue): the end of every agent's run, a hook's stop as the end of an OMP or Pi agent's run, within one
   budget of 15 s for the edit checks and these together (`RUN_END_WAIT_MS`, half the 30 s a hook's answer is waited
   for); its findings ride that answer, as a JSON check's do, or, past it, steer at the next boundary. A check made
   during a cold run waits behind it, and no boundary, turn ends included, waits for it. Nor is a check waited for
   while another run holds or waits for the pool's turn: it would wait behind that run, which may take minutes. A
   check is waited for at an edit only where the last one ended 150 ms inside the host's wait (`QUICK_MARGIN_MS`);
   after the rules change, how long checks took is forgotten until the new rules' cold run is measured.
6. **The whole-checkout runs after edits are the fallback only** (`rr-edit-runs.ts`): for a session's files whose text
   on disk is not what the edit wrote (another writer changed it, before or after the run), and for every file of a
   session's edits once the checkout's session is lost (killed at a budget, its process ended, a run of it failed,
   or ended by the resident sessions' memory budget) or could not start. A session lost to a run that failed (the
   engine's error, or a panic it contained) may hold part of that run in its store: its child is killed, and the next
   load of the checkout's rules starts a new one, whether or not they changed: a session's tool calls read them again
   (`refreshCodeRules`), so its edits do not stay on whole-checkout runs. A session started again whose run of the same
   rules fails again is not started again for them until a rules change: an error the engine meets at every run would
   otherwise make each tool call a cold run. A session the memory budget ended starts again at the next rules load too;
   each starts again only where what its child last held fits beside the other sessions. Any other lost session is not
   started again while sessions hold it; the next session to open in the checkout after the last one closes starts a
   new one. A run of another rule set writes its outputs in a directory of its own (`RrSession`'s `out/<n>`, the
   earlier ones removed): the engine reads every outputs directory below the one it is given, and one an earlier run of
   other rules left there placed a run's findings and fixes by files as they were. A run of the same rules writes over
   the last one's, as the engine does best.
7. **What invalidates the session.** Nothing is invalidated by hand: every run reads the checkout from disk, and the
   session keys a file's rows by its content, so a change outside the session (a `git checkout`, another tool) is
   simply what the next run reads, parsed and evaluated again. A change to the checkout's `.rerail` rules (a pack
   updated, a rule turned on or off, an option set) changes the catalog's version; the session runs the new rule set
   in the background (`warm`), and its program, memo and retained strata follow the new program. A rule whose file
   changed on disk since the catalog read it is left out of the run with a failure (`rr-rule-files.ts`), as before.

## Gaps

Decision 0728 found each one's cause and closed them in part: after a one-file edit, the JavaScript pack 0.73–0.78 s,
the Django pack 4.7–5.1 s, the Python pack 13–17 s in 2.4 GB.

- **The Django pack, 14–25 s a check where a hook waits 1 s and OMP 10 s.** Profiled (`RERAIL_PROFILE`, the session's
  unchanged run and its run after an edit): 12.2 s of the unchanged run's 14.2 s is the typing phase `points_to`'s
  cross-file part, 10.3 s of it one stratum, `pt_type_miss__sup0`, whose join takes 292,152 rows to 24,249,334 (the
  profile's `JOIN_FANOUT` finding on `type_of($n, $t0), pt_tsub($n, $t0, $u), type_of($n, $t), !pt_tsub($n, $t, $u)`).
  With no input changed, 19 of that part's 522 strata still ran: those whose relations the session did not keep, this
  one's rows past the retained budget of the cross-file part (256 MB, decision 0077 §1), and the strata that read them.
  After an edit the phase's work grows to 18 s, and the fixpoint's requests take 6 s more. The fix is the join's plan
  (demand on `$n` before the fanout), not the session; until then a Django checkout's checks steer at the next
  boundary, sooner than a run with nothing kept did (24 s, after 10 s of quiet).
- **The Python pack, 102–111 s a check, and 6.9 GB.** Its 317 rules run as 109 programs (95 rules alone, 104 in one
  pack, the rest in small ones), and each program is a run of its own after every edit, its typing phases (`py_names`,
  `struct`, …) run again with it: the Django pack's profile of one check on a 3-file application shows its phases at
  0.6 s of the check's 1.3 s, and the Python pack's check costs about 1 s a program (167 s of CPU on 2 threads). An
  unchanged run (28 s) costs each program its fixed part. The fix is in the batch, not the session: phases shared by
  a batch's programs, or the pack's rules packed into fewer programs (decision 0168 packs a third of them). Until then
  a Python checkout's checks steer steps later, still sooner than a run with nothing kept (303 s); on a 16 GB laptop,
  whose half the resident sessions share, it may pass its memory budget and fall back to those runs.
- **The JavaScript pack in a hook, 1.3–1.5 s where a hook waits 1 s.** Its 36 rules run as 4 programs, each a run per
  dialect the checkout holds, and each run costs its fixed part even when nothing in it changed (listing and hashing
  the files, replaying the memo, measuring the statistics, reading the outputs): 0.87 s for an unchanged checkout,
  against 0.48 s for the TypeScript pack's 23 rules and 0.19 s for complexity's 8. OMP and Pi (10 s) get it at the
  edit; a hook gets it at the next step.
- **A medium checkout's first run** takes what a run with nothing kept takes (40 s for the TypeScript packs, minutes
  for Python's 317 rules): edits made before it ends steer late.
- **Several checkouts on one machine share half of it, and wait for each other.** The pool's budget is read from the
  reports of its children, 200 ms apart, so a sum may pass it for that long. A checkout whose session the budget
  ended stays on runs after edits while the others hold what it needs; on a 16 GB laptop, three Python checkouts of
  the size above (2.4 GB each) fit while no other run holds the turn, a fourth does not. A check waits for every run
  asked for before it, of any checkout: a cold first run (40 s for the TypeScript packs, minutes for Python's) or a
  run after edits holds every other checkout's checks for its length, which then steer at the next boundary.

## Checked

- Unit tests: `test/engine/rr/rr-checkout-session.test.ts` (the session's lifecycle: first run at warm, rule changes,
  shared runs, deadlines, which sessions are waited for, the check that measures a cold run, loss, a session started
  again after a failed run and only once for the same rules, the pool's memory budget with the turn's run counted in
  it, the pool's queue taken by a session's runs, no wait while another run holds or waits for the turn, release),
  `test/engine/rr/rr-checkout-runs.test.ts` (a lost session started again at a rules load that changed nothing),
  `test/engine/rr/rr-edit-checks.test.ts` (steers at the edit, a finding caused elsewhere and the ones that are not,
  a rule that failed in the run before among them, `ai-output` lines, the fallback, files that could not be read, the
  repository's changes, a closed session), `test/engine/rr/rr-session.test.ts` (the resident child with the addon:
  runs in one process, killed at memory or deadline, its directory removed), the enforcer's
  (`code-rule-enforcer-mechanical.test.ts`: each owner's write goes to the session), and the engine's
  `rr_host::tests::a_sessions_run_after_an_edit_finds_what_a_run_with_nothing_kept_finds`.
- Integration: `integration/rerail-pack-rules.test.ts` steers in the edit's answer or a later one, at the latest the
  turn's `Stop`, on the shipped complexity pack's rule, the shipped node pack's import rule (resolved against the
  checkout's other files), the fixture's cross-file rule and a finding it causes in a file the edit did not write
  (`test/runtime/runtime.test.ts` checks that the edit's own answer carries the steer when its check ends within that
  answer's wait); it checks the shipped Django pack's model
  rule across files at each edit, in the file written and in the view whose model the edit changed, its steer in the
  answer or a step later (above); and with the session lost at its deadline, the runs after edits record the rules'
  failure. `integration/claude-hook-rules.test.ts` and `integration/daemon/hook-write-lock.test.ts` run the shipped
  `.rerail` complexity pack again: the first reads each edit's steer in every hook answer to the agent that made the
  edit, from the edit's to its turn's Stop, the second at each edit's own answer.
