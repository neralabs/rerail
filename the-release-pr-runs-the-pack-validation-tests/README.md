# CI: catch pack version mismatches on the Release pull request

For [pull request #1515](https://github.com/neralabs/rerail/pull/1515), head d00889db866b. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should a Release pull request check that packs support the core versions they claim?**

**We recommend:** Yes, run the pack range tests on Linux before merge.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 336 lines in 8 files: 161 ship, 175 are tests and text | Person approves. This changes a workflow under .github/. | Merged-head checks. The merged head needs its own audit and rounds. | 1 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Release pack validation | Catch stale ranges before merge _(issue)_ | Main failed after merge _(CI run)_ | Closes the gap. Check pack ranges on the Release PR |

Main's unit tests failed after Release #1026 and again after Release #1099. Both bumps left old peer ranges in packs.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Release pack validation | Issue #1478 and CI run 46957401659. | Ordinary unit jobs skip Release. The publish workflow only checks packs it can publish. |

</details>

## 3. Where to look

1. **Read first**, 2 min: .github/workflows/ci.yml: Release pack check. Does a failing pack test fail the required CI result?
2. 2 min: conformance/pack-validation.ts, scripts/check/ci/release-pack-tests.mjs, fixtures/packs/rr-curly/package.json and fixtures/packs/rr-curly/package.stale.json.

**Then skim**, 1 min: Full pack validation stays as it was. An empty selection fails instead of running all unit tests.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Pack ranges, high risk: Windows 11: no new failure does not hold yet. CI at this head holds with a limit for every change.">

The fork tests the live Release job with stale and corrected ranges.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Pack ranges | Windows 11: no new failure | A maintainer must approve the workflow change. |
| Pack ranges | CI at this head | The Release-shaped runs predate the merge of main. |

</details>

## 5. The changes

**Catch pack version mismatches before release**, high risk: The Release job runs ordinary CI's range suite without fetching archived fixture data.

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

#1418 checks what can be published. This change also checks the private pack and test fixtures before Release merges. Git merged main alone. #1383 and #1496 merge cleanly. #789's shared docs merge cleanly; the Git merge conflicts also occur against main.

</details>

<details><summary><b>8. What is not covered</b>: 1 not verified, 2 limits that stay</summary>

1. **Merged-head proof** The historical Release runs do not exercise the full workflow at the merged head.

**Limits that stay**

- The selector replay supplies its own Bash flags and step environment. It does not model the job environment or include scripts moved out of the workflow.
- The selector replay does not exercise the required CI result.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The range suite runs without archived fixtures or a JavaScript build.

| Where | What ran | Result |
|---|---|---|
| Linux x64 and Windows 11 | Range suite at 1ec4b0a16e | All 39 cases passed on each system without archives or a JavaScript build. |
| Linux x64 and Windows 11 | Release selector at 8133e1a4afe7 | Both cases passed. Dropping or splitting a path, or ignoring an empty selection, failed an assertion. |
| Fork CI | Release-shaped runs 48068417690 and 48071902822 | The pack core-range step failed on exactly the four stale packs, then passed with the ranges restored. |
| Fork CI | Changed tests, run 48081937398 | Passed once at 8133e1a4afe7. |
| Linux x64 and Windows 11 | Narrow runs at a94519584b5a | Linux passed 108 tests in five files. Windows passed 90 in six, then all 30 rounds beside the shard neighbors. |

**Sources.** Issue #1478, the fork CI runs and the narrow results at the merged head.

</details>
