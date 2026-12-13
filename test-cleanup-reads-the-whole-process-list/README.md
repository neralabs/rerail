# Tests and scripts: read process lists beyond 1 MiB

For [pull request #1657](https://github.com/neralabs/rerail/pull/1657), head 212b8b288518. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should tests and the memory watcher read process lists beyond 1 MiB?**

**We recommend:** approve it, since a long list can fail a clean test or hide a memory sample.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 149 lines in 7 files: 0 ship, 121 are the tests it changes, 28 are other tests and text | Bot. These tests and scripts do not ship in the package. | CI. No other change needs to land first. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Complete process lists | Check every process record _(Code and tests)_ | Reads failed above 1 MiB _(Linux x64, #1642)_ | Closes the gap. Read the entire process list |

Issue #1642 reports 90 Linux test files failing in cleanup. In a separate measurement, long commands took 573 processes to 1,181,566 bytes.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Complete process lists | On main, test/support/setup-rerail-home.ts:54-100 checks for daemons. See also integration/rerail-pack-rules.test.ts:251, test/support/platform/console-probe.ts:116 and scripts/ship/platform-watch.mjs:56. | Node limits child output to 1 MiB by default. The watcher catches the error and returns an empty tree. |

</details>

## 3. Where to look

1. **Read first**, 1 min: `test/support/processes/process-list.ts`. Do both the synchronous and asynchronous calls remove the output limit?
2. 2 min: `test/support/processes/stranded-daemons.ts`, `test/support/setup-rerail-home.ts`, `test/support/platform/console-probe.ts`, `integration/rerail-pack-rules.test.ts` and `scripts/ship/platform-watch.mjs`.

**Then skim**, 1 min: `test/support/processes/stranded-daemons.test.ts` uses a real pipe and intercepts the signal.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Process lists, low risk: rules scan: nothing new holds with a limit, Windows 11: no new failure holds with a limit. CI at this head does not hold yet for every change.">

Linux exercises the output limit. Windows skips both cleanup cases.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Process lists | rules scan: nothing new | Rerail built from main ran 45 rules without a new finding. The pack data publishing rule did not run. Published Rerail could not load the pack format. |
| Process lists | Windows 11: no new failure | The console and memory checks used synthetic process records on Linux. Windows skips both cleanup cases. |
| Process lists | CI at this head | CI has no result for 212b8b288518. |

</details>

## 5. The changes

**Four checks read complete process lists**, low risk: A clean list one byte over 1 MiB now passes. Cleanup still reports a daemon after 3 MiB.

<details><summary><b>6. The decisions</b></summary>

**How should the checks handle long process lists?**

**We chose** to remove the cap on these four reads and leave their filters alone. **Would change our mind:** A worker running out of memory while reading the list would favour streaming.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Read the full list **(chosen)** | All four checks see the last record. | Memory grows with the list. | No change to which processes match. |
| Raise the limit | Longer lists fit. | Someone must pick a new size. | The next longer list can still fail. |
| Filter in ps | Less output to read. | Parent filters differ across systems. | The watcher needs descendants across generations. |
| Stream records | The reader can keep less in memory. | It must handle partial lines and wait for the program to exit. | Acting on partial results could change what happens when the command fails. |

**Evidence.** Restoring the default limit failed both cases. Cutting the list short without reporting an error failed only the case with the daemon at the end.

</details>

<details><summary><b>7. How it fits</b></summary>

No other open pull request shared these files when checked. The trial merge with main was clean.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 3 limits that stay</summary>

1. **Process exit** The test intercepts the signal and reports that the process has exited. It never stops a real daemon.
2. **Windows unit tests** Across 682 files, 13,509 tests passed and 388 skipped. One failed at code-rule-runtime-lifecycle.test.ts:2002. I did not run this set on main.
3. **Other systems** Windows cleanup does not call ps. The large console list came from a Linux stand-in for PowerShell. I did not run macOS.

**Limits that stay**

- Each reader holds the output in memory.
- A fixed limit above the largest fixture could pass both cases.
- A change to the exact daemon report would require updating the assertion.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

Each Linux comparison uses the same oversized input before and after the fix. The repeat runs use the system's own process list.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | Run test/cli/home-folder.test.ts from #1642 three times per size | The assertion always passed. Cleanup on main passed at 1,048,576 bytes and failed at 1,048,577. Here it passed at both sizes. |
| Linux x64 | Call cleanup three times with each implementation | Two failures with main's code and two passes here each time. Median file time was 33.59 ms before and 26.38 ms after. |
| Linux x64 | Add 1,049,600 bytes before the real process list | In three runs per version the integration file had five passes and one failure on main, six passes here. Median file time was 26.62 s before and 24.06 s after. |
| Linux x64 and Windows 11 | Run the integration file alone 30 times on each system | All six tests passed every time. Median file times were 20.27 s on Linux and 37.85 s on Windows. Windows run 22 took 190.1 s. |
| Windows 11 | Run the cleanup file with both neighbours on unit shard 6 of 12 | Each of 30 runs had 29 passes and three skips: both ps cases and one folder-permission case. |
| Windows 11 | Compare three runs with main's readers and three with the fix | Median integration file times were 43.6 s and 39.1 s. Both versions skipped both cleanup cases. |
| Linux x64 | Send 1,122,067 bytes to the console probe and 1,080,020 to the memory watcher | The console check found the single console host instead of throwing ENOBUFS. The watcher reported 4,321 KB instead of zero. |
| Linux x64 | Run all configured unit files and all 37 integration files separately | Here 15,298 unit tests passed and 209 skipped. On main 15,295 passed, 209 skipped and rr-checkout-session.test.ts:422 failed before cleanup. Both versions passed 150 integration tests and skipped four. |

**Sources.** [Issue #1642](https://github.com/neralabs/rerail/issues/1642).

</details>
