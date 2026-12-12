# Tests: read the whole process list during daemon cleanup

For [pull request #1657](https://github.com/neralabs/rerail/pull/1657), head 55b9046040df. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should test cleanup read the full process list even when it exceeds 1 MiB?**

**We recommend:** approve it, since cleanup can then distinguish a clean run from a daemon left at the end of a long list.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 35 lines in 2 files: 0 ship, 35 are the tests it changes, 0 are other tests and text | Bot. Only test support changes. | CI. No other change needs to land first. | 1 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Long process lists | Report only daemons the test left running _(Code comment)_ | Cleanup failed above 1 MiB _(Linux x64, #1642)_ | Closes the gap. Read the entire process list |

On 12 December 2026, issue #1642 reported 90 test files failing during cleanup on a busy Linux machine.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Long process lists | At main, test/support/setup-rerail-home.ts:54 says "Daemons this test file spawned that are still running." Lines 96 to 100 stop and report those daemons. | At line 61, execFileSync used Node's default 1 MiB output limit. One extra byte made it throw ENOBUFS before the helper could compare parent IDs or commands. |

</details>

## 3. Where to look

1. **Read first**, 1 min: `test/support/setup-rerail-home.ts`: `strandedDaemons`. Does removing the output limit leave the parent and command checks intact?
2. 1 min: `test/support/processes/stranded-daemons.test.ts`.

**Then skim**, 1 min: The Windows branch expects no signal for either list.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Daemon cleanup, low risk: independent review does not hold yet, rules scan: nothing new holds with a limit, Windows 11: no new failure holds with a limit. CI at this head does not hold yet for every change.">

Linux exercises the output limit. Windows keeps its existing skip.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Daemon cleanup | independent review | No independent review yet. |
| Daemon cleanup | rules scan: nothing new | Rerail built from main ran 45 rules with no new finding. The pack data publishing rule did not run. Published Rerail could not load the pack format. |
| Daemon cleanup | Windows 11: no new failure | On Windows 11 both cases passed. Windows skips the process listing, so this run does not exercise the buffer limit. |
| Daemon cleanup | CI at this head | Full CI has no result yet. |

</details>

## 5. The changes

**Daemon cleanup after each test file**, low risk: At 1,048,577 bytes, cleanup now passes instead of failing with ENOBUFS when no daemon remains.

<details><summary><b>6. The decisions</b></summary>

**How should cleanup handle long process lists?**

**We chose** to remove the limit on this call so cleanup checks every record with the existing filters. **Would change our mind:** A run where holding the list in memory exhausts a test worker would favour streaming.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Read the full list **(chosen)** | Cleanup can find a daemon even in the last record. | Memory grows with the list. | No change to which processes match or which signals cleanup requests. |
| Raise the fixed limit | Longer lists work up to the new limit. | Someone must choose a size for every machine. | Cleanup still fails above that size. |
| Filter in ps | Less output to read. | Parent filters need different options across systems. | A name alone cannot distinguish a daemon from other Node programs. |
| Read one record at a time | Cleanup need not hold the whole list. | The helper must handle partial lines and wait for ps to exit. | To preserve the current error behaviour, cleanup must not act on a partial list if ps fails. |

**Evidence.** The registered cleanup passed at 1 MiB and failed one byte later with the old helper. The fix passed at both sizes. When I discarded the excess instead, the test detected that cleanup missed the last daemon.

</details>

<details><summary><b>7. How it fits</b></summary>

No other open pull request shared these files when checked. The trial merge with main was clean.

</details>

<details><summary><b>8. What is not covered</b>: 1 not verified, 1 limit that stays</summary>

1. **Process exit** The test intercepts the signal and reports that the process has already exited. It does not start or stop a real daemon.

**Limits that stay**

- The helper still holds the process list in memory while it checks each line.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

Before and after shows the failure. How you tested it gives the runs with and without a daemon.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | Run the new file with each helper three times | Both cases failed each time with the old helper and passed each time here. Median file time was 36.93 ms before and 29.26 ms after. |
| Linux x64 | All 703 unit files here and 702 on main | 15,298 passed here and 15,296 on main. Both skipped 209 tests, included the 21 files needing pack data and excluded 19 files by configuration. |
| Linux x64 | All 37 integration files | Both versions passed 150 tests and skipped four with the pinned OMP executable. Without it, the same eight tests failed on each. |
| Linux x64 | Call cleanup three times at each size | Both versions passed at 1,048,576 bytes. With one extra byte, only the fix passed. When I cut off the list at 1 MiB without an error, only the final daemon case failed. |
| Windows 11 | New file and its two neighbours in the CI shard | All 30 runs here and all three with the old helper passed with 31 passes and one skip each. Both new cases passed every time. |

**Sources.** [Issue #1642](https://github.com/neralabs/rerail/issues/1642).

</details>
