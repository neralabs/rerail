# Skip the record read when no untaken event is listed

For the pull request of branch `JeanFrancoisGagne/a-hook-reads-an-untaken-event-only-when-there-is-one`, not opened yet, head 90848ab22414. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Can a hook skip the record read and still find a waiting event?**

1. Check filenames before each of the two record reads. **Changes the intent.**

**We recommend:** check the filenames each time before opening the daemon record.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 127 lines in 4 files: 11 ship, 116 are tests and text | High risk. The event store needs a person's review. | Review. Check that both event observations stay in place. | 4 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Untaken-event check | Find a waiting event _(hook behavior)_ | Two unneeded record reads _(exact path count)_ | **CHANGES THE INTENT: ANSWER 1.** Check names first each time. A maintainer must agree. |

11 December 2026, counting record reads in a focused hook case.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Untaken-event check | `src/harness/hook-host.ts` checks before reading repository start state and again before sending the event. | The check reads the daemon record before listing filenames. |

</details>

## 3. Where to look

1. **Read first**, 2 min: `src/runtime/daemon-control.ts`: `daemonLeftEventUntaken`. Does a matching filename still go through the original checks?
2. 2 min: `src/engine/storage/hook-records/untaken-events.ts`: the filename test.

**Then skim**, 1 min: The hook's two calls and event delivery are unchanged.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Filename check, high risk: independent review does not hold yet, Windows 11: no new failure holds with a limit. CI at this head does not hold yet for every change.">

Read the filename check with the test that leaves an event between observations.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Filename check | independent review | A person still needs to review the event store change. |
| Filename check | Windows 11: no new failure | The focused tests count file opens and check event order. They do not measure hook latency or run the daemon code that takes queued events. |
| Filename check | CI at this head | Full GitHub CI has not run at this head. |

</details>

## 5. The changes

**Check filenames before reading the record**, high risk: Check filenames first. Keep looking twice.

<details><summary><b>6. The decisions</b></summary>

**Check filenames twice or drop one observation?** (ask 1)

**We chose** check filenames each time before opening the daemon record. **Would change our mind:** Evidence that the filename check hides an event the hook should find.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Check filenames twice **(chosen)** | Skip the record reads and keep both observations. | Still list the event folder at each check. | No change to event order or daemon verification. |
| Drop the second check | One fewer observation. | The hook can miss the event that arrives between checks. | The hook can ask a daemon that has left work untaken. |

**Evidence.** Dropping the second check makes the hook send a health request after the loopback listener answers. With both checks, the hook sends no follow-up request and leaves the two events in order.

</details>

<details><summary><b>7. How it fits</b></summary>

Git merged main 7a22428435 without conflicts. A trial merge with #1626 also succeeded. It changes other lines in `src/runtime/daemon-control.ts`.

</details>

<details><summary><b>8. What is not covered</b>: 4 not verified, 1 limit that stays</summary>

1. **Related tests** Before the test revisions, one Linux file timed out with and without the change. Windows repeated a failure from the earlier merge base. The comparison with main on Windows did not finish.
2. **Windows laptop** The read count does not measure laptop latency.
3. **Concurrent sessions** No load measurement for edit checks at this head.
4. **GitHub CI** We owe 30 Linux x64 rounds at 90848ab22414 and the fork's npm run build, npm run check and full npm test there and at main 7a22428435.

**Limits that stay**

- The drain test counts opens in the untaken check, not daemon discovery. The ordering test needs the start request despite an expired deadline and a file write and rename within two seconds.

</details>

## 9. What we ask of you

Ask 1 rules on answer 1.

1. **Can a hook skip the record read and still find a waiting event?** We recommend check the filenames each time before opening the daemon record.

<details><summary><b>10. Evidence</b></summary>

The built hooks count total reads. The focused cases count opens in the untaken check and check ordering at the daemon request.

| Where | What ran | Result |
|---|---|---|
| Linux x64 and Windows 11 | One event per built hook before and after the product change, before the test revisions | Record reads fell from four to two and watch marker reads from two to zero. Each event succeeded. |
| Windows 11 x64 | 30 rounds at 90848ab22414 with its native engine and both the current and previous pairs of CI shard neighbours | All 30 rounds passed. The five files together had eight passes, no failures and no skips each round. |
| Linux x64 | Both cases at 14cb1d569565 before the merge, with and without the second check | Both passed with the check. Without it, only the ordering case failed. The hook sent an extra GET /healthz. |
| Linux x64 and Windows 11 | Three runs with main's source at 0df8f0945d and three at f79ab2153e per system | The drain check opened the record once with main's source and zero times at f79ab2153e. The ordering case passed at both revisions. |
| Linux x64 and Windows 11 | At f79ab2153e, drop the second check or ignore all matching filenames | Only the ordering case failed. Each edit made the hook send GET /healthz after the start request. |

**Sources.** Built-hook file counts, Vitest reports and a trial merge with main.

</details>
