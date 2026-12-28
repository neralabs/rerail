# Tests: name gone owners and hold files open without helper processes

For [pull request #1991](https://github.com/neralabs/rerail/pull/1991), head f313e123b13e. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**How should the Windows tests hold a file without depending on process timing?**

**We recommend:** open a separate handle in the test and give abandoned files a process ID no writer can hold.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 179 lines in 15 files: 0 ship, 179 are the tests it changes, 0 are other tests and text | Fast. Tests only. REVIEW.md requires no personal approval. | Windows tests. Check deletion and reads through separate handles. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A. Held events | Distinguish readable and locked events _(test and comment)_ | The helper waited on another process _(CI and inspection)_ | Closes the gap. |
| B. Abandoned files | Clean up after the writer exits _(test names)_ | A live ID prevents cleanup _(CI and reproduction)_ | Closes the gap. |

Two unrelated changes failed the same Windows test on December 28.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A. Held events | At `9186f0376170`, `untaken-events.test.ts:75-93` describes the two holds. Lines 576-604 require the event to be 'handed on at most once'. | The helper started PowerShell and waited for a signal that the file was open. The log does not say whether the delay came before or after that signal. |
| B. Abandoned files | At `9186f0376170`, `untaken-events.test.ts:187` says 'remove it once let go'. `updater.test.ts:473` says 'puts back a current link'. Both check the process ID in the name. | A new process can take the old ID. Another open handle could also prevent deletion. The earlier shared ID, 4194303, is within Linux's range. Node rejects 4294967296 without asking the system. |

</details>

## 3. Where to look

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, Hold files without PowerShell, low risk, 73 lines; B, Share one absent process ID, low risk, 106 lines. Read first: untaken-events.test.ts, dead-pid.ts, process-liveness.test.ts. To skim: 0 lines of tests and 0 lines of no documentation changes..">

1. **Read first**, 2 min: `untaken-events.test.ts`: file holds. Do lines 191-198 and 576-587 catch early release and a missing byte lock?
2. **Read first**, 1 min: `dead-pid.ts`: process limits. Can any supported system assign the ID, even after Windows rounds down?
3. **Read first**, 1 min: `process-liveness.test.ts`: signal zero. Would a rejected argument pass the check at line 58?
4. 1 min: Shared ID in `daemon-home.ts`, `file-lock.test.ts`, `session-lock.test.ts` and `updater.test.ts`.
5. 1 min: Missing owners in `mcp-bridge.test.ts`, `claude-status-files.test.ts`, `scrub-cli.test.ts` and `rr-child-process.test.ts`.
6. 1 min: Owner records in `engine-service-dead-daemon.test.ts`, `engine-service-runtimes.test.ts`, `merge-assist/service.test.ts` and `record-writes.test.ts`.

**Then skim**, 1 min: The running writer at line 145 still uses the test process. The separate child folder case at line 129 still exercises reuse.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, File holds, low risk: fails without the fix holds with a limit, independent review does not hold yet. B, Absent owner, low risk: fails without the fix holds with a limit, independent review does not hold yet, rules scan: nothing new does not hold yet, Windows 11: no new failure does not hold yet. CI at this head does not hold yet for every change.">

The tests change who holds the file and which ID names a missing process. The product does not change.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| A. File holds | fails without the fix | A live writer reproduced the leftover file on Linux without a hold. The Windows logs do not identify the cause. |
| A. File holds | independent review | No review by another person yet. |
| B. Absent owner | fails without the fix | Linux reported ESRCH for 1073741824. The same assertion failed with 4294967296. A live ID reproduced the cleanup failure on main, but the CI log cannot prove reuse. |
| B. Absent owner | independent review | No review by another person yet. |
| B. Absent owner | rules scan: nothing new | TypeScript and the repository checks passed. The separate rules review has not run. |
| B. Absent owner | Windows 11: no new failure | The Windows run must also check that the process lookup reports no such process. |
| A and B | CI at this head | No full CI result for this commit. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. Hold files without PowerShell**, low risk. Three Windows tests hold the file themselves rather than start PowerShell.

- **Problem:** One case ran past 30 seconds with PowerShell still running. A different run left the file behind.
- **Who meets it:** Contributors whose changes fail an unrelated Windows test.
- **What it does:** Open a separate read-only handle. Lock its bytes when another reader must fail. Release both before the next cleanup pass.
- **Risk:** Low. A wrong sharing mode could make the test check the wrong event delivery order.
- **Check:** While held, a readable event must reach the handler and a locked event must not. Both files must remain. After release both must go, each delivered once.
- **Picture:** The three holds used to start PowerShell three times. They now start it zero times.
- **Method:** The counts are PowerShell starts for one pass through the three Windows cases, not a timing measurement.

**B. Share one absent process ID**, low risk. Signal zero must report no such process, not a number that Node refuses to look up.

- **Problem:** The system can reuse an exited child's ID. Linux can assign the old shared ID too.
- **Who meets it:** Anyone running tests that distinguish abandoned records from active ones.
- **What it does:** Use 1073741824 in abandoned filenames and records. Keep live owners alongside them. Existing callers of daemon-home still get the same shared definition.
- **Risk:** Low. An out-of-range number could make the tests pass before any system lookup.
- **Check:** Require ESRCH from signal zero itself before checking the result of processState. A rejected number cannot satisfy that assertion.
- **Picture:** Four copies of the old ID become one shared definition.
- **Method:** Count definitions of DEAD_PID in the test tree, not uses or re-exports.

</details>

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

Main and #1855 merge cleanly. With #1717 the second to land must combine the imports in `rr-child-process.test.ts`. Both tests shared with #1744 merge cleanly. Its merge fails in eight files outside this change.

The tests exercise the existing cleanup and liveness checks. Only the imports shared with #1717 need combining in this change.

**What the second change keeps.** Keep #1717's added imports and the shared ID. The deleted helper no longer needs `spawnSync` or `processState`. The two tests shared with #1744 are `scrub-cli.test.ts` and `engine-service-runtimes.test.ts`. #1855 also edits the scrub test.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 1 limit that stays</summary>

1. **Windows** The holds passed 30 rounds. The time to take each handle was not measured: the CI durations cover whole cases.
2. **CI causes** Neither failure identifies who held the ID on the last pass or how long PowerShell took to start.

**Limits that stay**

- No macOS run. Linux cannot demonstrate Windows deletion or read sharing.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

See How you tested it and What is not covered in the description.

| Where | What ran | Result |
|---|---|---|
| Debian 13 Linux x64 | Original tests at 9186f0376170 | 25 untaken event cases passed, 4 skipped. Both selected link swap cases passed. |
| Debian 13 Linux x64 | Used the running test process's ID instead of an exited writer's at 9186f0376170. Omitted the Windows hold. | The sidecar stayed at line 210. The warning was missing at 180. Both files stayed at 157. The updater could not find current at line 482. |
| Debian 13 Linux x64 | Two temporary checks at 96ff2b60aad8 | Both holds left the bytes unchanged and released the file. Only the locked hold refused a second exclusive lock. |
| Debian 13 Linux x64 | Liveness at 96ff2b60aad8, then the ESRCH assertion with 4294967296 | One passed before the change. The new assertion failed at line 60 with the out-of-range ID. |
| Debian 13 Linux x64 | Commit checks at 096e923e9345 and f313e123b13e | TypeScript, import boundaries, folder removal and all 25 structure checks passed. Justfile formatting did not run. At the second, all 48 cases of `record-writes.test.ts` passed. |
| Ubuntu 24.04 | Run 52318466253 for 096e923e9345 | All 30 selected cases passed, including ESRCH for 1073741824. The 12 files changed by then gave 481 passes and 13 skips. |
| Ubuntu 24.04 | Other tests using the two helpers or referring to paths in strings | 19 other importers gave 562 passes and 6 skips. The 24 other path matches gave 911 passes. Vitest excludes one file and 20 need pack data. |
| Linux x64 | Branch hotspot report against 9186f0376170 | This step alone failed in run 52318466253. The checkout lacked the base commit. With history at 096e923e9345 the report flagged no file for refactoring. |

**Sources.** [Issue #1983](https://github.com/neralabs/rerail/issues/1983) links both Windows runs, 52261021176 and 52286339273. The description links the focused Linux run 52318466253. The 28 December list at 15:00 UTC still shows the same three overlapping pull requests at the revisions used for trial merges.

</details>
