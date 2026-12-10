# Stop esbuild after test selection

For [pull request #1451](https://github.com/neralabs/rerail/pull/1451), head 1e702c8814e1. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May test selection stop esbuild's service once its builds end?**

**We recommend:** stop it so an idle service does not hold memory during the next selection.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 51 lines in 2 files: 0 ship, 9 run in every test run, 42 are tests and text | Fast. CI tooling and its test only. | Nothing. No other open pull request shares these files. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Idle esbuild service | Memory while the builds run _(code comment)_ | An idle service keeps memory _(Windows process sample)_ | Closes the gap. |

The Windows 11 test file still showed two esbuild services at once after #1441. With the fix, the sampler saw at most one.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Idle esbuild service | `scripts/check/ci/test-selection.mjs:307` at `main` says it bundles entries and the paths they name until none is left. | `importClosures()` calls `build()` but never stops esbuild's background process. #1441 limits entries per build but does not stop that process. |

</details>

## 3. Where to look

1. **Read first**, 2 min: `test-selection.mjs`: `importClosures()`. Does any caller overlap selections in one process?

**Then skim**, 2 min: Two tests check the service stop after success and failure. Neither needs to spawn esbuild.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. esbuild stop, low risk: independent review does not hold yet, users lose nothing holds with a limit. CI at this head does not hold yet for every change.">

One CI script and its test. #1441's batch loop stays as it is.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| esbuild stop | independent review | The automated reviewer has not reviewed this head. The 30 rounds beside the CI shard neighbours remain due on Linux x64 and Windows 11 x64. |
| esbuild stop | users lose nothing | The diff keeps main's bundle loop, batch-limit comment, import closure computation and shard counts. It changes service cleanup and its tests. |
| esbuild stop | CI at this head | GitHub CI passed at 66096f0 but has not run at this head. |

</details>

## 5. The changes

**Stop the esbuild service**, low risk: #1441 caps each build. This change stops the service after the builds.

<details><summary><b>6. The decisions</b></summary>

**Where should the esbuild service stop?**

**We chose** in `importClosures()`, so both successful and failed selections release it. **Would change our mind:** A caller that needs to run several selections at once in the same process.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| In `importClosures()` **(chosen)** | Every selection releases esbuild. | A later selection starts a fresh service. | No known caller runs overlapping selections in one process. |
| In the test file only | The test worker stops its service. | A test hook owns cleanup. | Other callers can leave the service idle. |

**Evidence.** The only production caller awaits closures before returning, and the plain Node test launches its own process.

</details>

<details><summary><b>7. How it fits</b></summary>

#1441 has landed and owns the batch limit. No other open pull request shares the files. The merge keeps #1508's shard counts and tests.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 1 limit that stays</summary>

1. **macOS** not run.
2. **GitHub CI** the historical Windows failure before #1441 was not rerun on the GitHub runner.

**Limits that stay**

- The cases check service cleanup, not a memory ceiling.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description lists the tests and their results.

| Where | What ran | Result |
|---|---|---|
| Windows 11 x64 | Earlier test selection file runs | 17 passed on main and 19 with the fix. |
| Windows 11 x64 | Same process sampler on both revisions | Both passed. The sampler saw two esbuild services at once on main and at most one with the fix. |
| Windows 11 x64 | 14 files that reach the changed code at 0ccfccc | 743 passed on main and 745 with the fix, with 22 skipped on both. |
| Linux x64 | Test selection file at 1e702c8 | Ran once: 19 passed, none failed or skipped. Pre-commit, including npm run check, also passed. |
| Linux x64 | Early-stop check at 66096f0 | With an unawaited build loop, the success case found an early stop and failed as expected. |
| Linux x64 | 14 files that reach the changed code at 0ccfccc | 765 passed with main's files and 767 with the fix. |

**Sources.** Diff of 1e702c8814e1 against 6bdc64043be1. Earlier Windows 11 x64 sampler runs used Node 24.21.0.

</details>
