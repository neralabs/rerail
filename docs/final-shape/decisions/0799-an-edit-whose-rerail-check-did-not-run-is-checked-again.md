# 0799. An edit whose `.rerail` check did not run is checked again without another write, and each finding steers once at its own revision

Status: built. Revises 0781 §2 (a check whose turn did not come is checked again rather than left to the file's next
write). Keeps 0781 §5 and 0796 §1–2: a warm check past its own budget is final, and a wait or a kill is a coverage
gap. Builds on 0729 (a check is waited for within the boundary's wait).

## Intro

With eight agent sessions editing at once on an 8-core machine, seeded findings never reached the agent in two ways:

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

## Decision

1. **One record per lane and owner of what is still owed** (`OwedEdits`, `rr-edit-runs.ts`): each file's newest
   revision, the oldest preimage whose lines no check reported, and the retries pending. The resident checks and the
   runs after edits share the session's record; the file-local checks keep their own; a repository's change has its
   own; the native checks have theirs (§2). A check that waited or failed is tried again once without another write;
   one that waits or fails again at that revision waits for the agent's turn end, which tries every owed file again,
   so no check runs in a loop while its cause stays (a pool that stays full, a rule that keeps failing). A reading of
   the rules that releases a held check, or a dropped steer's recovery, does not spend that one retry. A check one
   of whose rules had a file changed since the catalog read it runs no rule: it waits
   for the catalog's next reading of the rules (each event reads them; `rulesChanged`), whether or not that reading's
   version moved (a rule file changed and changed back leaves it as it was), and then runs every rule
   (`OwedEdits.holds`), so the changed rule checks the edit too. It holds the unchanged rules with it, one event later
   than they ran before, because the record keeps one preimage and one sent steer per file: running them at once and
   the changed rule at the reading would need two of each, since a clean first run lets go of the preimage the held
   rule still measures from, and the runtime keeps a drop per file, lane and revision, so it could not tell which of
   two steers of a file at one revision dropped. Where that reading left a rule changed (a rule file
   edited by hand under `created-rules/` is read again only at the daemon's start or a change to the rule), the check
   runs the others, as before, rather than wait for good; with none unchanged it waits for the next version, so no
   event records it failed again. A change no session made whose resident run failed is checked again in the resident
   session, as any failure is; a session's goes to the runs after edits, as before. Each retry runs only files still
   at their newest revision, with the line checks below. A file-local edit keeps its place in the queue past its
   deadline: its audit ends then, its caller goes on, and when its turn comes its check is rebuilt with the rules of
   that turn; a newer write of the same files takes its place, a write's check only a write's and a log audit's only
   a log audit's, since the record keeps the two apart. `OwedAttempt` guards rule selection and the result of each
   `.rerail` check. An unexpected exit records a failure and retries the current files; an error thrown after the
   outcome was recorded goes to the daemon's log. A rejected retry waits for turn end. Every check that reads a file
   on disk for what it owes, each retry's look included, reads it through one reader
   (`edit-findings/checkout-file.ts`): the regular file within the walk's byte cap that the path names inside the
   checkout, opened without following a link at its name and without waiting (a FIFO is refused), and where the
   opened file lies is asked of its handle on Linux and checked elsewhere by resolving the path again after the read;
   only the first look at a write reads the file as that write left it, through a link at its name (`asWritten`).

   What is owed lives in the daemon's memory: a check still owed when its session or the daemon ends is not run, and
   a retry checks only the lines the file still holds.
2. **Native edit checks** keep their own `OwedEdits` record. A failed native evaluation is checked again at the next
   event, not inside the evaluator's loop, where a persistent failure would run without a break; one that fails again
   waits for the turn's end, as in §1. The retry starts a new audit, reads the file through the reader of §1 and the
   source's current package facts. In `ai-output`, a file that is gone, holds none of the agent's lines or cannot be
   read is not checked again; one that cannot be read is first recorded with the failure the edit's own check
   records. A newer write that took the file while the retry waited owes the file itself, so the retry records and
   forgets nothing of it. A failure to look for what is owed (the runtime's drop query throwing) is listed under its own name until
   a look succeeds. When rules change during evaluation, the replacement workspace replays applied edits but
   publishes no findings for them, and the current edit goes back in the queue so the new rules check and report it.
   Each workspace records the package facts it received, replay included; the sources whose facts changed during
   replay or whose manifest edit never reported are kept apart, and the next manifest edit checks them even if it
   agrees with replay. A newer write takes the edit's place.
3. **Charge a check only for its own budget.** A `.rerail` run stopped at its time or memory limit ends `completed`
   with a `budget-exceeded` gap for each rule and is not run again (0781 §5). A wait uses no execution budget, so a
   check that waited runs again. A native timeout closes the workspace, and the edit gets one retry in a fresh
   workspace at the next event; after a shared timeout each edit is retried alone in queue order, so later checks can
   read the earlier edits. A second timeout ends only that edit and leaves its reason in the audit. Other errors do
   not spend that retry: they have their own (§2).
4. **A finding steers once, at its own revision.** A steered file's base stays owed until the runtime queues its steer,
   and the file's next write takes it back when the runtime says that lane's steer was dropped before it reached the
   agent (`wasUndelivered`, per lane: `rr-local`, `rr-checkout`, `native`). Where no write of the session's dropped it
   (another writer's change took the file to a newer revision), the next event, which reads the checkout's rules, or the
   turn's end checks the file again from that base at the file's revision now (`sourceRevision`), so its lines steer
   without a write that may never come. Native `touched-files` checks read the file on disk, not the session's
   old text at the new revision. In `ai-output`, native and `.rerail` checks match the session's surviving lines
   against the disk text. A log audit records the other writer's lines separately. It cannot take the warning.
   A multi-file steer one of whose files a newer revision overtook keeps the other files' findings and its own first
   line (an edit's, or a re-check's). Each file's own findings go at its revision, even after a retry. A steer
   discarded on arrival keeps its base just like a queued steer dropped later. A delivery error leaves the file
   pending until turn end. When a tie between two sessions drops the writer's queued steer
   (#1820), the writer keeps the text from before its oldest unheard edit, and its next check reports each surviving
   finding once, or once more when a retry at the tie's revision drops after the agent heard the tie. The tie's own
   steer, which the check in another claimant's evaluator found, reaches each session that took the change at that
   session's revision, and each of its lanes holds it as a steer it sent: one dropped before the agent heard it is
   checked again from the tie's preimage, as above, and an earlier steer of the session's that the agent heard is not.
   A session that still owes an earlier warning of the file keeps that one alone, so the tie's can be said twice, or
   not again once dropped (#1903).

   A checkout rule can find a problem in a file the edit did not write. Keep those finding IDs with the edits
   that sent the warning. On a retry, the resident check or the queued check reports only IDs it still finds,
   even if the resident check has seen them before. If the edits now have different revisions, the newest group
   carries those findings once. A native manifest edit can change a source's findings too. Retry the source at
   the revision that reported it. If storing its current text fails, read it again at the next event.
5. **A queued check can still steer at turn end.** A busy pool lets the tool result go ahead. The turn's end still
   waits for the session's checks that can steer, the file-local retries it starts included, within the shared 15 s
   budget (0774).

Rejected: repeating a warm `.rerail` check at the same budget (0781 rejected the longer deadline for the same
reason: a run after edits reads the checkout cold and holds the pool's one turn for its 5 minutes); retrying a failure
on a timer with a count of tries (the turn end is the fact that a retry can wait for); one owner object per checkout
session across lanes with timed backoff, which ended waits and kills `failed`, against 0781 §5.

## Checked

- `rr-local-checks.test.ts`: an edit that outwaited the worker is checked at its place in the queue and steers before
  later work, its first audit a completed gap. A failed worker gets another attempt; a worker start failure at the
  retry waits for the turn end; the newest write takes an expired edit's place; a second writer's lines stay out of
  the retry. A dropped steer's line returns at the next write or, if another writer dropped it, at the next event or
  the turn's end with no write, once; an edit one of whose two rules changed before its check runs no rule, then both
  at the catalog's next reading, whether it reads the rule again or finds it changed back, and the other alone where
  that reading left it changed; an edit whose only rule a reading left changed waits for the next version, not for
  the same one again nor the turn end.
- `rr-edit-checks.test.ts`: a cross-file check whose turn did not come steers its oldest lines without another write,
  and at a newer write; a dropped steer's line is reported at the next check; an edit one of whose rules changed
  before its check runs no rule, then all of them at the catalog's next reading; a change no session made whose run
  failed is checked again in the session.
- `rr-edit-runs.test.ts`: a run killed past its deadline is a gap and runs no more after the turn end; a run that waited
  or failed is checked again; a line whose steer was dropped or discarded is reported at the next write, one that was
  queued is not; files of different revisions steer one steer each; a gathered edit one of whose rules changed, before
  the write or while the run waited for its turn, starts no run, and every rule runs at the catalog's next reading; a
  file another program changed before the run's turn or while the run read it is checked at the turn's end with no
  other write, for the session's line it still holds and not the one that program added, and with the product's own
  quiet period that check starts at once; a tie's line whose steer another program's change dropped is checked at
  the turn's end.
- `rr-edit-runs.test.ts`, the retry bound: a run that keeps missing its turn while the slot stays held is tried once
  more at once, then only at each turn's end, and steers once when it runs; an edit a reading of its rules released is
  tried once more at once when its run misses its turn; an edit whose run waited or failed and whose file became a
  link out of the checkout or a FIFO runs nothing more; an error a check throws after recording its outcome is logged
  once.
- `rr-local-pool.test.ts`: an expired edit's retry runs at the turn it kept, before a check queued after it, and not
  at all once the pool closes. `rr-local-checks.test.ts`: a write's queued check and a log audit's of one file each
  run once, neither interrupted.
- `from-disk/retry-read.test.ts`: the native check from disk reads nothing through a folder that became a link out of
  the checkout, one that is such a link but at the first look at it, or a file another took the name of after it was
  opened; a file gone, rewritten by another program or unreadable is opened once and owed no more, the unreadable one
  recorded; a newer write that lands while that check waits has its own failed check tried again; where the system
  cannot say where an open file lies, one whose path leads out of the checkout once read gives nothing.
- `rr-checkout-runs.test.ts`: each read of the rules asks every lane to check what waits for it; a change no session
  made whose resident run failed twice is checked again at the turn's end.
- `rerail-expired-local-check.test.ts`: through the code-rule enforcer and the checkout's runs, an edit whose
  file-local check outwaited the busy worker steers its finding with no other write of the file; a tie's line whose
  steer the session's next write or another program's change dropped is said once, none is said again once the agent
  heard it, and the session's earlier steer the agent heard is not said again.
- `finding-delivery.test.ts`, `ai-output-redelivery.test.ts`: drops kept per lane; a multi-file steer trimmed, not
  dropped, under its own first line; a discarded native steer's base reported again; a native check that always
  throws runs once more at the next event, then only at the turn's end; a failed look for what is owed is listed under
  its own name until a look succeeds. A second writer replaces the finding on line 1 with
  one on line 2. Only line 2 steers at the new revision.
- `tie-redelivery.test.ts`, `ai-output-redelivery.test.ts`: after a tie drops the writer's queued steer, the writer
  hears each of its findings once; a tie's native line whose steer another program's change dropped is said once at
  the next event, and the session's earlier steer the agent heard is not said again.
- `code-rule-enforcer-mechanical.test.ts`, `ecma/source-type.test.ts`: only the replacement rule steers a current
  edit, including a source whose package changed. A timeout followed by a package change gives the same findings
  as a fresh audit. A second timeout ends the check with its reason, not the other checks in the batch.
- `integration/rerail-pack-rules.test.ts`: a session and a run killed past their deadline are their rules' coverage
  gaps, unchanged.
