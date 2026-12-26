# Tests: cases reading an edit's own steer pass on slow runners

For [pull request #1964](https://github.com/neralabs/rerail/pull/1964), head e9a1e9a13c4d. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should tests of an edit's own result pause timeouts while the engine checks the edit?**

**We recommend:** yes. A later answer cannot prove that Rerail could roll back the edit.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 118 lines in 7 files: 0 ship, 118 are the tests it changes, 0 are other tests and text | Bot review. Tests only. No high-risk path. | CI. 30 rounds on Linux and Windows run beside it. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Rollback before reply | Rollback in the edit's own result _(code comment)_ | A busy machine can decide the test _(#1910 and source)_ | Closes the gap. |
| Saved audit mode | Read the saved mode _(test assertions)_ | The result can precede the record _(source reading)_ | Closes the gap. |

On 26 December 2026 the new-file case got an empty result in a Linux x64 run of the test on main.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Rollback before reply | src/runtime/runtime.ts:2181-2199 at ae2bacc34264: 'A steer from now on is a message'. Lines 144 and 153 set the hook and native waits. | A hook can answer before the check ends. A later steer can still reach the agent but cannot undo the edit. The same race applies to native results at ten seconds. |
| Saved audit mode | test/runtime/audit-control-polling.test.ts:685-707 at ae2bacc34264 reads the recorded modes. src/runtime/runtime.ts:2192 says the result waits only for checks that may steer. | A tool result can precede the audit record. Log mode need not produce any steer. |

</details>

## 3. Where to look

1. **Read first**, 1 min: `edit-result.ts`: `inResultWindow`. Can any work the result needs depend on another timeout this helper pauses?
2. 3 min: Callers and related checks: steer-strategy.test.ts, rule-compile-off-the-hook.test.ts, code-rule-runtime-lifecycle.test.ts, audit-control-polling.test.ts, unresolved-calls.test.ts, attribution-scene.ts.

**Then skim**, 1 min: The two subagent assertions match a complete finding line, including the file, location and rule id.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Edit result, low risk: Windows 11: no new failure holds with a limit. CI at this head does not hold yet for every change.">

Read the hook deadline cases beside the helper. The real engine still checks the text.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Edit result | Windows 11: no new failure | The saved-mode cases need Windows to open the same folder under two spellings, so only the Windows rounds run them. |
| Edit result | CI at this head | No CI result for e360bac328bd in this report. |

</details>

## 5. The changes

**Steer in the edit's result**, low risk: The rollback test advances the clock to 999 ms. Its neighbour lets the 1,000 ms wait expire.

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

This change stands alone on main. Both files shared with #1744 merge cleanly. Git stops in eight other files, as on main. #1855 merges cleanly. Keep its event size calculation beside the result checks.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 2 limits that stay</summary>

1. **Linux** No run at this commit with or without a delay. The checks against broken rollback and compilation paths also need results.
2. **Windows** No run of the saved audit cases or the other changed tests.
3. **Cost** No before and after test times or repeated runs.

**Limits that stay**

- The helper pauses setTimeout callbacks throughout the result call, not just the edit deadline. It does not measure engine speed.
- The note on the attribution scene's write method advises callers. It cannot catch direct runtime calls.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

See 'Before and after' for the failed assertion on main and 'How you tested it' for the checks at this commit.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | Commit checks | The final commit passed the checks that ran, including 25 structure checks. The hook skipped Justfile formatting because just was unavailable. |

**Sources.** Diff of ae2bacc34264 and e360bac328bd, the commit hook output and the Linux x64 Vitest report for the new-file case on main. The log check failed, so the report does not establish the delay.

</details>
