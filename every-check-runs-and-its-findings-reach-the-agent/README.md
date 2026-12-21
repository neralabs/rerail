# Rule checks: retry missed edits and return quick warnings with the edit

For the pull request of branch `JeanFrancoisGagne/every-check-runs-and-its-findings-reach-the-agent`, not opened yet, head b5c6a0af9946. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should Rerail retry missed edits and return quick warnings before the whole pack finishes?**

1. An edit can produce a warning after a missed check without another write.

**We recommend:** retry missed edits and return quick warnings before slower checks finish.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 11,199 lines in 48 files: 4,006 ship, 2,950 run in every test run, 4,243 are tests and text | Maintainer review. A person approves changes to when Rerail steers. | Review and CI. Check the same turn on Windows too. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A. Missed edits | Report late findings _(Reference)_ | No warning in 12 hooks _(Linux hook replay)_ | Closes the gap, changes answer 1. |
| B. Turn end | Steer at turn end _(Runtime tests)_ | Stop missed app.js _(Pack test)_ | Closes the gap. |
| C. Worker count | Serve concurrent edits _(Reference)_ | Two workers on eight cores _(Worker defaults)_ | Closes the gap. |

A file-local check expired in the queue. A native exception also lost an edit.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A. Missed edits | `docs/reference.md` describes late findings but does not promise to retry a check that never ran. | The pool removed an expired request. A native failure released its edit. |
| B. Turn end | `runtime.test.ts` waits for an edit's check that ends 12 seconds into the turn-end wait. | The short wait expired before the finding arrived. |
| C. Worker count | `docs/reference.md` on main sets aside a quarter of the cores, at most four. | A small pool queued checks even when more cores were available. |

</details>

## 3. Where to look

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, Retry missed edits, medium risk, 1,624 lines; B, Keep current findings, medium risk, 1,194 lines; C, Share file-local workers, medium risk, 4,138 lines. Read first: rr-edit-runs.ts, code-rule-enforcer.ts, runtime.ts. To skim: 4,044 lines of tests and 199 lines of retries, worker sharing, waits and simulator instructions..">

1. **Read first**, 5 min: `rr-edit-runs.ts`: `OwedEdits`. Can a log audit take a warning that still needs to reach the agent?
2. **Read first**, 5 min: `code-rule-enforcer.ts`: native attempts. Can a moved line warn without a new write? What if the prior edit cannot be read?
3. **Read first**, 4 min: `runtime.ts`: dropped warnings. What happens when only one file changes?
4. 8 min: rr-local-checks.ts, rr-edit-checks.ts, rr-checkout-runs.ts, rr-local-shards.ts, rr-rule-scope.ts.
5. 7 min: steer-publication.ts, code-rule.ts, generated-lines.ts, code-rule-languages.ts, repository-start.ts.
6. 8 min: rr-local-pool.ts, rr-budgets.ts, rr-rule-reads.ts.
7. 10 min: breaks.mjs, daemon.mjs, field.mjs, report.mjs, rng.mjs, run.mjs, sessions.mjs, steers.mjs.

**Then skim**, 1 min: Read the design record on missed edits and the release note.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, Missed edits, medium risk: independent review does not hold yet, users lose nothing holds with a limit, Windows 11: no new failure does not hold yet. B, Delivery, medium risk: independent review does not hold yet, users lose nothing holds with a limit, Windows 11: no new failure does not hold yet. C, Workers, medium risk: independent review does not hold yet, users lose nothing holds with a limit, Windows 11: no new failure does not hold yet. CI at this head does not hold yet for every change.">

At b5c6a0af9946 all 440 cases in the 16 changed files passed three times. Pre-commit passed 25 checks.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| A. Missed edits | independent review | No independent review at this commit. |
| A. Missed edits | users lose nothing | A warm check that uses its whole budget alone still stops. A first cold timeout gets one separate retry. |
| A. Missed edits | Windows 11: no new failure | Windows CI still needs to check this revision. |
| B. Delivery | independent review | No independent review at this commit. |
| B. Delivery | users lose nothing | A retry cannot recover deleted lines. Native repository audits work as on main. |
| B. Delivery | Windows 11: no new failure | Windows CI still needs to check this revision. |
| C. Workers | independent review | No independent review at this commit. |
| C. Workers | users lose nothing | An idle worker keeps the last warm copy of a group. The memory limit still uses host RAM. |
| C. Workers | Windows 11: no new failure | Windows CI still needs to check this revision. |
| A to C | CI at this head | No CI result at this commit. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. Retry missed edits**, medium risk. A retry must not repeat a warning that reached the agent.

- **Problem:** An edit could disappear when rule selection, a check or delivery failed. Starting a retry could itself lose the edit.
- **Who meets it:** Agents whose last write still needs a check.
- **What it does:** Keep each rule's unreported text. A log audit checks its own edit without taking the agent's warning.
- **Risk:** Medium: a retry can report a problem after the original hook returns.
- **Check:** If only one warning failed to arrive, does the next check send only that one?
- **Picture:** Before the fix both warnings came back. After it only the missing rule-48 came back.
- **Method:** Combine two groups after only rule-00 reached the agent. Compare ae958b2268f3 with the fix.

**B. Keep current findings**, medium risk. A moved warning must reach the agent without a new write.

- **Problem:** A log audit changed the file revision. Rerail treated the new text as proof that another check would warn the agent.
- **Who meets it:** Agents working alongside another writer.
- **What it does:** Let the log update the file. Keep the original write and retry from disk if the log overtakes the native check or its warning.
- **Risk:** Medium: a warning can go missing or the agent can hear it twice.
- **Check:** If a second writer inserts a finding above the agent's line, which one comes back?
- **Picture:** Before the fix none of the five cases returned a warning. All five now return the agent's line 2 and skip the other writer's line 0 in ai-output.
- **Method:** Insert line 0 before or during a check, on failure, before publication or on a failed send. End the turn. Compare 520410623693 with 1ee8527e37e0.

**C. Share file-local workers**, medium risk. A quick group can warn before the rest finish.

- **Problem:** A busy pool could leave an edit waiting behind several sessions. New workers could repeat the first compilation.
- **Who meets it:** Agents with several checkouts on one machine.
- **What it does:** Reserve capacity for quick checks. Let an idle worker compile one spare copy, leaving the edit for the first available worker.
- **Risk:** Medium: more workers use more memory. The wrong batch could report another request's findings.
- **Check:** Can a waiting edit use the original worker while the spare still compiles?
- **Picture:** Four busy worker and two quiet minute cases failed before the change. All six passed after it.
- **Method:** Run the same six busy and idle worker cases on 2d3cb98b7f33 and the earlier fix.

</details>

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

The branch already includes main 24dd7397d5. A log audit updates the file without cancelling the agent's native check or warning. Four trial merges are clean, including main. Four conflict in shared files and two only outside this change.

Four trial merges are clean, including main. Four conflict in shared files and two only outside this change.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 3 limits that stay</summary>

1. **Discarded warnings** The runtime must know the newer file revision. Dropping a warning at its own revision does not trigger a retry.
2. **Other systems** No Windows run here. The simulator replays hooks without a live agent.
3. **Repeated failure** A second native timeout ends the edit checked alone. Other persistent errors wait for a later event.

**Limits that stay**

- The shared 15 s wait limits the time spent on edit checks, not the entire hook.
- Waiting past 430 ms could raise hook p95. Codex CLI missed its limit after two optimizations came out. The memory budget still uses host RAM.
- In two short replays both warnings came with the edit. Tool-hook p95 exceeded its limit at bf0b0a15fa and 0fa730c639: 788 and 691 ms against 585 and 589. A change in one file can still lose a warning about another.

</details>

## 9. What we ask of you

Ask 1 rules on answer 1.

1. **Should Rerail retry missed edits and return quick warnings before the whole pack finishes?** We recommend retry missed edits and return quick warnings before slower checks finish..

<details><summary><b>10. Evidence</b></summary>

At 1ee8527e37e0 the log can arrive before the native check starts or while the result waits for delivery. The agent still hears about the surviving line without writing again. Daemon and simulator measurements come from earlier commits.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | Run each changed test file three times. | At b5c6a0af9946 all 440 passed in 59, 57 and 62 s. None skipped. Pre-commit skipped Justfile formatting. |
| Live daemon | Expire an edit behind a busy worker, release it and send twelve hooks, three runs per side. | Main never checked a.py. At bf0b0a15fa the daemon checked it once per run and delivered one warning. With a second writer the check matched a fresh run. |
| Other tests | Compare 582 files at 1ee8527e37e0 with 578 on main 24dd7397d5d6. | 14,118 passed here, 13,969 on main. Both skipped 173 and failed the Git timestamp tie. Only main returned an extra warning at Stop and kept the old process after folder replacement. Both exited 1. |
| Workers | Start a second copy, release each worker first in turn, then advance a fake clock one minute. | The first free worker took the edit. The pool closed the spare. The test caught a fourth worker when I dropped the warm copy and an extra compile even without a new worker. |
| Simulator | Give the earlier worker the right file but a different rule. | The report chose the matching worker at 130 ms instead of the unrelated run at 112 ms. |
| Regression checks | Reverse one decision at a time. | At b5c6a0af9946 the large pack test rejected 25 and 217 shards against a limit of 12. Five reversals lost the warning at 1ee8527e37e0. All 21 failed as expected at 520410623693. |
| Earlier Linux replays | Eight sessions, 190 worktrees, 20 minutes. Load 7 to 76. | Of 21 planted assertions, main returned none with the edit. Quick groups returned 20 in Claude Code, 21 and 17 in Codex CLI. The rest arrived later. |
| Check time | Compare writes with check completion. | In a separate experiment with 26 streams and load from 13 to 277, all 21 came later for both clients. Four stalled runs do not count. Check p95 fell from 56.3 to 23.1 seconds in Claude Code and from 44.7 to 20.9 seconds in Codex CLI. |

**Sources.** Linux tests, earlier simulator measurements in the description, trial merges and worker defaults.

</details>
