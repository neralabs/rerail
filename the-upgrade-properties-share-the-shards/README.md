# Tests: share rerail migrate's seeded properties between five files

For the pull request of branch `JeanFrancoisGagne/the-upgrade-properties-share-the-shards`, not opened yet, head 1154a5061592. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should rerail migrate's property tests run as five files that CI's shards run side by side, each case unchanged?**

**We recommend:** approve: no case, seed or assertion changes, and one seed still runs alone; the times table takes the five files' rows after the merge.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 1,793 lines in 16 files: 162 ship, 1,631 are tests and text | Tests only. No product source changes: test/ and scripts/generate/. | The merge queue's run. The table takes its rows from it afterwards. | 4 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A. Even unit shards | Even shards _(ci.yml)_ | One file outlasts them _(issue #1888)_ | Closes the gap. |
| B. Fresh times table | Latest runs _(generator README)_ | Old runs only _(issue #1888)_ | Closes the gap. |

The merge queue's runs of 22 December 2026: the slowest Windows unit job held one test file.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A. Even unit shards | ci.yml, the unit job: "three even ones end with the Windows shards". | Vitest runs one file's cases in turn on one worker, and the split places files, not cases. |
| B. Fresh times table | scripts/generate/README.md: "main's five latest successful CI runs that ran unit tests". | Pushes to main run no unit tests while the merge queue is tiered. |

</details>

## 3. Where to look

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, Share the seeds between files, low risk, 33 lines; B, Queue runs and kept rows, low risk, 129 lines. Read first: seed-shares.ts, unit-test-times.mjs. To skim: 1,629 lines of tests and 2 lines of which runs the generator reads.">

1. **Read first**, 3 min: `seed-shares.ts`: `fileSeeds`. Does every seed fall to one file for any range RERAIL_UPGRADE_SEEDS names, and does each file's name give its share?
2. **Read first**, 2 min: `unit-test-times.mjs`: `queueRunsOnMain`, `fileMedians`, `firstShardExtraMs`. Is a queue run's tree on main the sign its code landed, and is a kept row right?

**Then skim**, 5 min: The five test files and test/support/upgrade/ hold main's lines moved; git diff --color-moved shows them.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, Seed shares, low risk: rules scan: nothing new holds with a limit, Windows 11: no new failure does not hold yet. B, Queue runs, low risk: Windows 11: no new failure holds with a limit. CI at this head does not hold yet for every change.">

Each case runs once, in one of five files; one seed still runs alone.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| A. Seed shares | rules scan: nothing new | The largest file, the crash seeds 2 and 4, took 30% of the old file's time on one Linux machine: about 190 s on Windows CI, 130 s on Linux. |
| A. Seed shares | Windows 11: no new failure | The times table has no rows for the five files until its generator reads the merge queue's run; a pull request's CI runs them on Linux alone. |
| B. Queue runs | Windows 11: no new failure | A queue run older than main's last 100 commits is not read. |
| A and B | CI at this head | No CI run of this head yet. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. Share the seeds between files**, low risk. rerail migrate's property tests run as five files the shards run side by side, each case unchanged.

- **Problem:** Vitest ran the file's 35 cases one after another on one worker, so the shard holding it ended last: 821 to 1,033 s on Windows against a mean near 580 s.
- **Who meets it:** Everyone whose pull request waits in the merge queue for the slowest unit job.
- **What it does:** Three files share the no-loss property's twelve seeds and two the crash property's four, each seed in one file by its value, each file's share by its own name.
- **Risk:** Low: a seed lost between the files would go untested; seed-shares.test.ts fails when one is.
- **Check:** Does every seed of any range RERAIL_UPGRADE_SEEDS names fall to exactly one file?
- **Picture:** On one Linux machine the old file took 758 s and the slowest of the five 229 s, medians of three runs.
- **Method:** The five files run, one seed run alone across test/upgrade/, a copy of a file under another's name, and reversals of the share.

**B. Queue runs and kept rows**, low risk. The times generator reads the merge queue's runs and keeps the rows they did not run.

- **Problem:** Pushes to main run no unit tests while the queue is tiered, and a queue run may run only the files its batch reaches, so the table lost the rows of files its runs left out.
- **Who meets it:** A maintainer who refreshes the times table.
- **What it does:** Adds the queue's successful runs whose tree reached main, keeps the table's row for a file they did not run, and keeps the first shard's step time unless a run of every file gives it.
- **Risk:** Low: a row kept for a file no run ran stays as old as the run that last timed it.
- **Check:** Is a kept row better than the median weight a file without one gets?
- **Picture:** Before, the generator read only main's dispatched runs; now it also reads the merge queue's runs whose tree reached main.
- **Method:** Cases with a fake GitHub CLI that answers only the calls the generator makes, a probe at main's generator, and reversals.

</details>

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

Git merges it with main 843fafcc3942 cleanly. #1673, a draft, changes scripts/generate/README.md; Git merges its lines with this change's cleanly.

It builds on main and merges cleanly. #1673 changes the generator README, and Git merges both changes' lines cleanly.

</details>

<details><summary><b>8. What is not covered</b>: 4 not verified, 2 limits that stay</summary>

1. **Headless scan** its test file still outlasts a shard's mean; an open pull request changes it.
2. **Long files** no check names a file whose time exceeds a shard's parallel share; by the table eleven do on Linux and seven on Windows.
3. **Times table** no rows for the five files until the merge queue runs them.
4. **Windows 11** did not run at this head.

**Limits that stay**

- Until the table has their rows, each new file weighs as the median file and the split can place one beside a full shard.
- The no-loss seeds' times vary from 1 s to 49 s on one machine, so the three no-loss files differ by up to 30 s.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "Before and after" holds the forecasts and "How you tested it" the runs.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | The five files and two support tests, three times at 67a36d76e378 | 37 of 37 each time. |
| Linux x64 | RERAIL_UPGRADE_SEEDS=7-7 over test/upgrade/ | Seed 7 ran once for each property; the empty crash file skipped; exit 0. |
| Linux x64, reversals | Two of the share, three of the generator | Each fails its case. |
| Linux x64, timings | Main's file and the five files, three runs in turn | Old file 758 s; the five 90 to 229 s, medians of three. |

**Sources.** Issue #1888, the branch at 67a36d76e378 on main 843fafcc3942, runs on one 16-core Linux machine, and a Git trial merge.

</details>
