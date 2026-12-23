# Rule checks: retry missed edits and recover dropped steers

For the pull request of branch `JeanFrancoisGagne/every-check-runs-and-its-findings-reach-the-agent`, not opened yet, head 632557ac502e. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should Rerail check an edit again, without another write, when its check did not run or its steer was dropped?**

1. The agent hears a missed check's warning without writing the file again.

**We recommend:** check it again once, then at each turn's end; deliver its findings.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 6,349 lines in 30 files: 2,824 ship, 3,525 are tests and text | Maintainer review. A person approves changes to when Rerail steers. | Review and CI. Check the same turn on Windows too. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A. Missed edits | Report late findings _(Reference)_ | No warning in 12 hooks _(Linux hook replay)_ | Closes the gap, changes answer 1. |
| B. Tie | Writer hears its lines _(Issue #1820)_ | Line 1 lost after a tie _(Native test)_ | Closes the gap. |

A file-local check expired in the queue. A native exception and a tie between two sessions also lost a warning.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A. Missed edits | `docs/reference.md` describes late findings but does not promise to retry a check that never ran. | The pool removed an expired request. A native failure released its edit. |
| B. Tie | #1820: after a tie, B heard only line 3 in all three runs on Linux x64. | The tie's adoption replaced the writer's saved text with the text the other session saw. |

</details>

## 3. Where to look

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, Retry missed edits, medium risk, 1,600 lines; B, Deliver dropped warnings, medium risk, 1,224 lines. Read first: rr-edit-runs.ts, rr-local-pool.ts, code-rule-enforcer.ts. To skim: 3,347 lines of tests and 178 lines of design record, reference retries and release note..">

1. **Read first**, 6 min: `rr-edit-runs.ts`: `OwedEdits` and `OwedAttempt`. Can any exit leave an owed edit without a retry or a final result?
2. **Read first**, 4 min: `rr-local-pool.ts`: the kept turn. Does an expired edit's retry run at its own turn, and never after the pool closes?
3. **Read first**, 6 min: `code-rule-enforcer.ts`: native attempts and the tie. Can a moved line warn without a new write? Does the writer hear each line once after a tie?
4. 4 min: `runtime.ts`: drops kept per check kind.
5. 6 min: rr-local-checks.ts, rr-edit-checks.ts, rr-checkout-runs.ts, rr-run-queue.ts.
6. 4 min: steer-publication.ts, generated-lines.ts, code-rule.ts, checkout-file.ts.

**Then skim**, 1 min: Read the design record on missed checks and the release note.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, Missed edits, medium risk: independent review does not hold yet, users lose nothing holds with a limit, rules scan: nothing new does not hold yet. B, Delivery, medium risk: independent review does not hold yet, users lose nothing holds with a limit, rules scan: nothing new does not hold yet. CI at this head does not hold yet for every change.">

At 3f3f10a22050 14 test files passed three times; the tie and turn-end cases fail over 9d7f82172dab. Over main 2c6e74e904, 125 of 346 fail.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| A. Missed edits | independent review | No independent review at this commit. |
| A. Missed edits | users lose nothing | A check stopped at its own budget stays final. A retry cannot recover lines the file no longer holds. What is owed ends with the session or the daemon. |
| A. Missed edits | rules scan: nothing new | Rerail's own rules have not been run at this head; the last run, at 03dd31f7eed4, found nothing new in its 29 files. |
| B. Delivery | independent review | No independent review at this commit. |
| B. Delivery | users lose nothing | Native repository audits work as on main. A warning dropped at its own revision has no newer revision to check. |
| B. Delivery | rules scan: nothing new | Rerail's own rules have not been run at this head; the last run, at 03dd31f7eed4, found nothing new in its 29 files. |
| A and B | CI at this head | No CI result at this commit. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. Retry missed edits**, medium risk. A check that did not run must run again without another write.

- **Problem:** A file-local check that waited past its queue deadline, a failed check, a changed rule file, or a cross-file check of a file another program changed meanwhile left a gap, and nothing checked the file again.
- **Who meets it:** Agents whose checks queue or fail: several sessions at once, or one large rule set.
- **What it does:** Keep each edit owed until its check runs. An expired file-local check keeps its turn in the queue and runs there.
- **Risk:** Medium: a retry can report a problem after the original hook returned.
- **Check:** Does an expired edit's check run at its own turn, before checks queued after it?
- **Picture:** On main the worker never checked a.py after its deadline passed. Here it checked a.py once, at its kept turn, before b.py.
- **Method:** Hold the only worker, let a.py's check expire, queue b.py, then free the worker. Compare main 2c6e74e904 with this head.

**B. Deliver dropped warnings**, medium risk. A dropped warning must reach the agent.

- **Problem:** A tie between two sessions, or another write that moved the file on, dropped the writer's queued warning, and the next check measured from the newer text.
- **Who meets it:** Agents working beside another session or another program.
- **What it does:** Keep each dropped warning per check kind and file, and check the file again for the agent's lines it still holds.
- **Risk:** Medium: a warning can go missing or the agent can hear it twice.
- **Check:** After a tie, does the writer hear both of its lines once each?
- **Picture:** On main B heard only src/app.py line 3. Here B heard lines 1 and 3, once each.
- **Method:** Two sessions tie on a clean addition after B's first warning was queued; B then writes again. Compare main 2c6e74e904 with this head.

</details>

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

The branch merges main 2c6e74e904 after #1848: every check and retry keeps its cold-compile deadline and rule fingerprint, and #1587's source gaps. Main, #1768 and #1855 merge cleanly. #1590, #1673 and #1692 conflict only outside this change. #1717 and #1744 conflict in shared check code.

Main, #1768 and #1855 merge cleanly. #1590, #1673 and #1692 conflict only outside this change. #1717 and #1744 conflict in shared check code.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 5 limits that stay</summary>

1. **Discarded warnings** The runtime must know the newer file revision. Dropping a warning at its own revision does not trigger a retry.
2. **Other systems** Windows 11 and macOS did not run. On Windows Server the whole suite passed at 632557ac502e, and the changed test files passed 30 of 30 rounds.
3. **Repeated failure** A check that fails or misses its turn again waits for each turn's end. A second native timeout ends the edit checked alone.

**Limits that stay**

- Two sessions on one file: a shared warning that arrives while one is still unheard, or after the session writes again, can be said twice or never heard (#1903; main loses these too).
- The shared 15 s wait limits the time spent on edit checks, not the entire hook.
- A change in one file can still lose a warning about another.
- A changed rule file holds the edit's other rules until the next reading, one event later than main ran them.
- An edit whose text could not be read, or a check still owed when the session or the daemon ends, is not checked again.

</details>

## 9. What we ask of you

Ask 1 rules on answer 1.

1. **Should Rerail check an edit again, without another write, when its check did not run or its steer was dropped?** We recommend check it again once, then at each turn's end; deliver its findings..

<details><summary><b>10. Evidence</b></summary>

The retry alone, with main 843fafcc3942 merged. Each figure names the commit it was measured at.

| Where | What ran | Result |
|---|---|---|
| This head | Run the changed test files three times, the two that read its modules once, each red and each reversal. | At 632557ac502e: the two changed files 52 of 52 three times, the 12 files 347 of 347; each new case failed over 4f27deff1979's product files; 5 reversals each failed its case. At 4f27deff1979: 342 of 342 three times; 16 reversals each failed a case. |
| Main | Run this change's test files over main's source. | At 2af27c1ed80f, 115 of the 320 cases failed over main 2c6e74e904's source, in each of the 12 files. |
| Tie warning and turn end | Run the cases the tie fix changed or added over 9d7f82172dab's source. | 8 of 74 failed: the dropped tie rows heard nothing or the session's old line, and the turn's end waited for the quiet period. |
| The merge | Reverse each line the merge wrote, alone. | Each failed one case: #1848's cold-deadline case, the newest-write case, the warm-measure case, and the new replaced-turn case. |
| Each commit | Run each commit's tests over the commit before it and at it. | Each commit's own cases failed over the commit before it and passed at it. The stored-case case of the check from disk failed over 6960124af454 and passed here. |
| Wider tests | Run the other 511 files that reach a changed module, at 6960124af454 and over main. | Same results on both sides: 11,121 passed, the same 2 failed. At 632557ac502e the whole of our fork's CI passed. |
| Regression checks | Reverse one fix decision at a time. | Seven one-line reversals (tie, drop per check kind, kept turn, native timeout, another program's change, the path inside the checkout, the file identity) each failed its own case at the intended assertion. |
| The first review's reversals | Reverse each line written for the first review, alone. | Each failed its own cases: the turn-end rejoin, each line that holds a tie's warning, the record's guard, and the re-check lead on a trimmed steer. |

**Sources.** Linux tests at this head, trial merges and the rules review.

</details>
