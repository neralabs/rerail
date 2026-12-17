# 0799. An edit whose `.rerail` check did not run is checked again without another write, each finding steers once at its own revision, and file-local workers scale with the cores

Status: built. Revises 0781 §2 (a check whose turn did not come is checked again rather than left to the file's next
write) and 0795 §3 and §4 (pool size, batching, warm-up and waiting for large rule sets). Keeps 0781 §5 and 0796 §1–2: a
warm check past its own budget is final, and a wait or a kill is a coverage gap. Builds on 0729 (a check is waited for within the
boundary's wait).

## Intro

With eight agent sessions editing at once on an 8-core machine, seeded findings never reached the agent in three ways:

1. **A check that did not run was dropped.** A file-local check that waited past its 60 s queue deadline, a worker
   that failed, a cross-file check whose turn did not come, a run after edits that waited or failed, a check some of
   whose rules were left out because a file of each had changed since the catalog read it, and a change no session
   made whose resident run failed each kept at most the edit's preimage. Only the session's next write of the file
   checked it again (and a left-out rule never), so an agent that did not write the file again never heard the
   finding.
2. **A steer lost before delivery lost its lines.** Each lane forgot an edit's base before its steer went out. When a
   newer write dropped that steer before the agent read it, or the runtime discarded it as it arrived, the next check
   measured from the newer preimage and reported nothing for the older lines. One lane's drop was also read by every
   other lane, which then repeated findings they had delivered.
3. **Two workers queued every session.** The pool started a quarter of the cores, two on eight, so eight sessions'
   checks waited seconds for a worker and, under load, past their deadline.

## Decision

1. **One record per lane and owner of what is still owed** (`OwedEdits`, `rr-edit-runs.ts`): each file's newest
   revision, the oldest preimage whose lines no check reported, and the retries pending. The resident checks and the
   runs after edits share the session's record; the file-local checks keep their own; a repository's change has its
   own. A check that waited or failed asks again at once without another write; one that fails again waits for the
   agent's turn end. A check one of whose rules had a file changed since the catalog read it runs no rule: it waits
   for the catalog's next reading of the rules (each event reads them; `rulesChanged`), whether or not that reading's
   version moved (a rule file changed and changed back leaves it as it was), and then runs every rule
   (`OwedEdits.holds`), so the changed rule checks the edit too. Where that reading left a rule changed (a rule file
   edited by hand under `created-rules/` is read again only at the daemon's start or a change to the rule), the check
   runs the others, as before, rather than wait for good; with none unchanged it waits for the next version, so no
   event records it failed again. A change no session made whose resident run failed is checked again in the resident
   session, as any failure is; a session's goes to the runs after edits, as before. Each retry runs only files still
   at their newest revision, with the line checks below. A file-local edit keeps its place in the queue past its
   deadline: its audit ends then, its caller goes on, and its check is rebuilt with the rules of its turn; a newer
   write of the same files takes its place. Native edit checks have their own `OwedEdits` record. A failed native
   evaluation waits for the next event or turn end. A retry inside the evaluator's loop would keep a persistent
   failure running without a break. The retry starts a new audit and reads the source's current package facts.
   When rules change during evaluation, the replacement workspace replays applied edits but publishes no findings
   for them. Put the current edit back in the queue so the new rules check and report it. Each workspace records
   the package facts it received, including on replay. Separately keep the sources whose facts changed during
   replay or whose manifest edit never reported. The next manifest edit checks them even if it agrees with replay.
   A newer write takes the edit's place. `OwedAttempt` guards rule selection and the result of each `.rerail` check.
   An unexpected exit records a failure and retries the current files. A rejected retry waits for turn end.
2. **Charge a check only for its own budget.** A `.rerail` run stopped at its time or memory limit ends `completed`
   with a `budget-exceeded` gap for each rule. If a worker checked several requests together, that result cannot
   say which request used up the budget. Run each request alone, even if it has to queue again. A check stopped
   alone gets no retry on a warm worker. Compiling the Python rules alone can take longer than the warm 60 s
   deadline. Allow 180 s on the first run of a policy set and one separate retry if that run hits its limit.
   At most three workers compile at once. A wait uses no execution budget. A native timeout closes the workspace. Give the edit one
   retry in a fresh workspace at the next event. After a shared timeout, retry each edit alone in queue order so
   later checks can read the earlier edits. A second timeout ends only that edit and leaves its reason in the audit.
   Other errors do not spend that retry.
3. **A finding steers once, at its own revision.** A steered file's base stays owed until the runtime queues its steer,
   and the file's next write takes it back when the runtime says that lane's steer was dropped before it reached the
   agent (`wasUndelivered`, per lane: `rr-local`, `rr-checkout`, `native`). Where no write of the session's dropped it
   (another writer's change took the file to a newer revision), the next event, which reads the checkout's rules, or the
   turn's end checks the file again from that base at the file's revision now (`sourceRevision`), so its lines steer
   without a write that may never come. Native `touched-files` checks read the file on disk, not the session's
   old text at the new revision. In `ai-output`, file-local retries match the session's surviving lines against
   the disk text and leave the other writer's lines out. Other checks wait for the session's text or its next write.
   A multi-file steer keeps the unaffected files' findings. Send each file's own findings at its revision, even
   after a retry. A steer discarded on arrival keeps its base just like a queued steer dropped later. A delivery
   error leaves the file pending until turn end.

   A checkout rule can find a problem in a file the edit did not write. Keep those finding IDs with the edits
   that sent the warning. On a retry, the resident check or the queued check reports only IDs it still finds,
   even if the resident check has seen them before. If the edits now have different revisions, the newest group
   carries those findings once. A native manifest edit can change a source's findings too. Retry the source at
   the revision that reported it. If storing its current text fails, read it again at the next event. Projecting
   a file-local retry onto newer text does not give it another cold start.
4. **The pool scales with the cores** (`localWorkerCount`, `RrLocalPool`): up to one worker per core, at most 8,
   started as checks ask. Waiting checks for one checkout and rule set can run together. Each sees only its own
   files' findings. Above 32 active file-local rules, compile stable groups by language, scope and includes.
   Measure a group's second run on a sample file. In a pool of three or more, background and library checks
   can use at most half the slots, rounded up. The hook can return a quick group's warning before the others
   finish. Each group keeps its own owed edits so a completed check cannot clear a sibling's warning. When
   groups merge, compare each rule's findings with the text that rule still owes.

   Wait for the first warm-up. Later, while a group is busy, an idle worker can compile a second copy with no
   input files. Leave the edit queued for whichever worker is ready first. Count copies still compiling toward
   the limit of two. After a quiet minute close spare workers beyond two, preserving each group's last warm copy.
5. **A queued check can still steer at turn end.** A busy pool lets the tool result go ahead. The turn's end still
   waits for the session's checks that can steer, within the shared 15 s budget (0774).

Rejected: repeating a warm `.rerail` check at the same budget (0781 rejected the longer deadline for the same
reason: a run after edits reads the checkout cold and holds the pool's one turn for its 5 minutes); retrying a failure
on a timer with a count of tries (the turn end is the fact that a retry can wait for); one owner object per checkout
session across lanes with timed backoff, which ended waits and kills `failed`, against 0781 §5; half the cores as
burst workers (one 8-session harness kept a queue wait p95 of 6 to 7 s at four workers; another measured 5.4 s at six
and none at eight).

## Checked

- `rr-local-checks.test.ts`: an edit that outwaited the worker is checked at its place in the queue and steers before
  later work, its first audit a completed gap; after a shared run hits its limit, each check runs alone and only the
  one that exceeds the limit alone stops. A failed worker gets another attempt; a worker start
  failure at the retry waits for the turn end; the newest write takes an expired edit's place; a second writer's
  lines stay out of the retry. A dropped steer's line returns at the next write or, if another writer dropped it, at
  the next event or the turn's end with no write, once; an edit one of whose two rules changed before its
  check runs no rule, then both at the catalog's next reading, whether it reads the rule again or finds it changed
  back, and the other alone where that reading left it changed; an edit whose only rule a reading left changed waits
  for the next version, not for the same one again nor the turn end.
- `rr-edit-checks.test.ts`: a cross-file check whose turn did not come steers its oldest lines without another write,
  and at a newer write; a dropped steer's line is reported at the next check; an edit one of whose rules changed
  before its check runs no rule, then all of them at the catalog's next reading; a change no session made whose run
  failed is checked again in the session.
- `rr-edit-runs.test.ts`: a run killed past its deadline is a gap and runs no more after the turn end; a run that waited
  or failed is checked again; a line whose steer was dropped or discarded is reported at the next write, one that was
  queued is not; files of different revisions steer one steer each; a gathered edit one of whose rules changed, before
  the write or while the run waited for its turn, starts no run, and every rule runs at the catalog's next reading.
- `rr-local-pool.test.ts`, `rr-budgets.test.ts`, `rr-checkout-runs.test.ts`: waiting checks of one checkout and rule
  set run together, each told its own findings; checks asked during the warm-up run on its worker; surplus workers
  close after an idle minute; the worker count; each read of the rules asks every lane to check what waits for it;
  a change no session made whose resident run failed twice is checked again at the turn's end.
- `rerail-expired-local-check.test.ts`: through the code-rule enforcer and the checkout's runs, an edit whose
  file-local check outwaited the busy worker steers its finding with no other write of the file.
- `finding-delivery.test.ts`, `ai-output-redelivery.test.ts`: drops kept per lane; a multi-file steer trimmed, not
  dropped; a discarded native steer's base reported again. A second writer replaces the finding on line 1 with
  one on line 2. Only line 2 steers at the new revision.
- `code-rule-enforcer-mechanical.test.ts`, `ecma/source-type.test.ts`: only the replacement rule steers a current
  edit, including a source whose package changed. A timeout followed by a package change gives the same findings
  as a fresh audit. A second timeout ends the check with its reason, not the other checks in the batch.
- `integration/rerail-pack-rules.test.ts`: a session and a run killed past their deadline are their rules' coverage
  gaps, unchanged.
