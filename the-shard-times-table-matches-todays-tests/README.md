# Report drift in unit test shard timings

For [pull request #1491](https://github.com/neralabs/rerail/pull/1491), head 87ba7c19b2. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**The code owner requested this CI work. `REVIEW.md` requires a person's approval for `.github/` changes. Please review the workflow.**

**We recommend:** refresh the timing table and check it daily.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 2,602 lines in 6 files: 118 ship, 2,447 run in every test run, 37 are tests and text | Review. REVIEW.md marks workflows as high risk. | Person's approval. The work changes a CI workflow. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Unit test timing | Balance shards by file time _(sequencer)_ | No check when weights go stale _(five successful runs)_ | Closes the gap. |

On 7 December 2026, comparing the full unit jobs in five successful CI runs.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Unit test timing | `test/support/shards/time-balanced-sequencer.ts:2-11` describes the weights and median fallback. | Nothing compared newer measurements with the committed table. |

</details>

## 3. Where to look

1. **Read first**, 2 min: `unit-test-shard-drift.mjs`: compare the two splits. Do both splits use the same recent measurements?
2. 2 min: `unit-test-shard-drift.yml`, `unit-test-times.mjs`, `unit-test-times.generated.ts`.

**Then skim**, 1 min: Read the generator guide and the tests for the cutoff and missing weights.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Timing drift, high risk: independent review does not hold yet, rules scan: nothing new does not hold yet. CI at this head does not hold yet for every change.">

The split rule and pull request CI stay unchanged.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Timing drift | independent review | No independent audit at this revision. |
| Timing drift | rules scan: nothing new | REVIEW.md requires a person's approval for the workflow. |
| Timing drift | CI at this head | No paired fork run or standalone workflow run at this revision. |

</details>

## 5. The changes

**Check unit test timing drift**, high risk: Refresh the weights and report what to run when newer measurements make them stale.

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

Trial merges with main at `3975064970` and with draft #1435 are clean. #1435 adds a Host entry in `scripts/generate/README.md`; this change updates the Tests section.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 2 limits that stay</summary>

1. **Fork CI** The paired full run, 30 repeats and the standalone workflow run still need exact-head results.
2. **Wall time** The replay compares sums of file times, not job wall times.

**Limits that stay**

- The public fork lacks upstream pack test data.
- The five saved runs have no timing for one of the 650 files.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

CI checks generated output instead of writing it. A separate job can report drift without hiding the green runs it needs or changing pull request CI.

| Where | What ran | Result |
|---|---|---|
| Saved CI logs | Score the December and refreshed splits with the same 40 jobs | Excess over even in file-seconds: Linux 180.766 to 0.167, Windows 267.012 to 0.212. |
| Linux x64 and Windows 11 x64 | Run the changed test file | Eight cases passed on each. On Linux the fixed cutoff passed the original seven and failed the new 1,000 ms boundary case. |

**Sources.** Successful main runs 47897948207, 47886232736, 47877387885, 47872374130 and 47423518693.

</details>
