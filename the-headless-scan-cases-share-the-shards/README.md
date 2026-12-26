# Tests: the headless scan's cases share the unit shards

For [pull request #1953](https://github.com/neralabs/rerail/pull/1953), head 2f600837f763. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should the headless scan's tests run as seven files, and the times table weigh a split file from its new runs alone?**

**We recommend:** approve: every case keeps its name, assertions and time limit, and the times table is its generator's own output.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 11,823 lines in 13 files: 141 ship, 11,682 are tests and text | Tests only. No product source changes: tests and their table's generator. | Nothing. Tests alone; no person's approval is needed. | 4 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A. Even unit shards | Even shards _(ci.yml)_ | One file outlasts them _(issue #1888)_ | Closes the gap. |
| B. True times after splits | True times _(README)_ | Old weight kept _(issue #1888)_ | Closes the gap. |

Our fork's CI run of 25 December 2026: the slowest Windows unit job held the headless scan's file.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A. Even unit shards | issue #1888: "test/cli/headless-scan.test.ts, 640 s on Windows and 434 s on Linux in these runs, is next." | Vitest runs one file's cases in turn on one worker, and the split places files, not cases. |
| B. True times after splits | issue #1888: "keeps each file's median" | The median took every run the generator read, whatever file each run timed under that name. |

</details>

## 3. Where to look

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, Share the cases between files, low risk, 79 lines; B, Weigh by the runs since, low risk, 62 lines. Read first: headless-scan.ts, unit-test-times.mjs. To skim: 8,942 lines of tests and 2,740 lines of the generated times table and one readme line.">

1. **Read first**, 2 min: `test/cli/scan/support/headless-scan.ts`: `useScanSuite`. Does every file get the experiment, the time limits and the folder clean-up main's file set at its top?
2. **Read first**, 2 min: `scripts/generate/tests/unit-test-times.mjs`: `fileSamples`. Does a file keep only runs whose count matches its newest run, the newest by highest id?

**Then skim**, 5 min: The six files under test/cli/scan/ and the kept file hold main's lines moved; git diff --color-moved shows them.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, Seven files, low risk: rules scan: nothing new holds with a limit, Windows 11: no new failure holds with a limit. B, Newest count, low risk: rules scan: nothing new holds with a limit. CI at this head holds for every change.">

Each case runs once, in one of seven files.

<details><summary>Each half mark's limit</summary>

| Change | Check | It holds with this limit |
|---|---|---|
| A. Seven files | rules scan: nothing new | The longest of the seven by the times table: 92 s on Linux (-caches) and 119 s on Windows (the kept file), where the old file took 407 and 556 s. |
| A. Seven files | Windows 11: no new failure | One case fails on a machine with Git 2.47.3, at main as at this head: it compares Git's choice among equally recent message matches. |
| B. Newest count | rules scan: nothing new | A file whose cases change with the same count, or whose count returns to an older value, keeps its runs from before. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. Share the cases between files**, low risk. The headless scan's 183 tests run as seven files the shards run side by side, each case unchanged.

- **Problem:** Vitest ran the file's cases one after another on one worker: in our fork's CI run of 25 December it took 625 s of the 737 s the slowest Windows job's tests ran, against 576 s for the next job's.
- **Who meets it:** Everyone whose pull request waits in the merge queue for the slowest unit job.
- **What it does:** Six files under test/cli/scan/ take the cases by what they share; the kept file holds the cases #1744 edits and those the package workflow names; a support module holds the checkout, the scan and the folder clean-up.
- **Risk:** Low: a case lost between the files would go untested; the collected names at main and at this head are compared.
- **Check:** Does each file pass alone, and is the set of case names the same as main's?
- **Picture:** In our fork's CI the slowest Windows unit job's tests took 737 s before and 550 s with the split, one run each.
- **Method:** Main's file and the seven collected on Linux, each file alone three times, the seven together, and #1744's patch applied to this head.

**B. Weigh by the runs since**, low risk. The generator weighs each file only from runs with as many tests as its newest run.

- **Problem:** The generator kept a file's median over every run it read, so a split or grown file kept the weight of the runs from before the change; the headless scan's split needed its logs cut by hand.
- **Who meets it:** Whoever makes the times table again after a test file is split or grows, and every pull request whose unit shards that table splits.
- **What it does:** parseUnitLog keeps each file's count of tests beside its time, each job carries its run's id, and fileSamples keeps a file's times only from runs whose count matches the newest run's.
- **Risk:** Low: a file whose count changes between runs gets fewer samples until more runs come.
- **Check:** Does a file whose count changed take its median from the runs since, whatever order the runs are named in?
- **Picture:** By main's table headless-scan.test.ts weighs 407 s on Linux; by this change's, which reads a run of the split, 57 s.
- **Method:** One case in the generator's own test file, red over main's generator and green here, and seven wrong generators.

</details>

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

Git merges it with main cleanly, and #1744's change to test/cli/headless-scan.test.ts applies to it with no conflict.

It builds on main and merges cleanly. #1744's change to the kept test file applies with no conflict.

</details>

<details><summary><b>8. What is not covered</b>: 4 not verified, 1 limit that stays</summary>

1. **Other long files** eleven on Linux and six on Windows still take more than one worker's share by the table; #1888 stays open for them.
2. **Times table** the seven files' rows come from one CI run on our fork; the command cannot read it from this repository.
3. **#1744's new cases** not timed; they need its source.
4. **Windows 11 and macOS** did not run.

**Limits that stay**

- On one Linux machine at loads of 10 to 42 a file's time varied between runs, -caches from 52.9 to 88.0 s.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "Before and after" holds the times and "How you tested it" the runs.

| Where | What ran | Result |
|---|---|---|
| GitHub's runners | The whole CI at this head, on our fork | Passed; in the run before the last two commits the slowest Windows unit job's tests took 550 s, the next 489 s; in the run of 25 December, 737 and 576 s. |
| Linux x64 | Main's file and the seven collected, no case run | The same 183 names on both sides. |
| Linux x64 | Each of the seven files alone, three times | Every case passed but the Git case that fails at main; medians 34.6 to 70.7 s a file. |
| Linux x64 | The seven files together, four workers | 182 passed, 1 failed: the Git case that fails at main. |
| Git | #1744's patch to the file, on this head | git apply --3way: no conflict. |

**Sources.** Issue #1888, the branch at 2f600837f763 on main 5ab1579b1be3, our fork's CI, runs on one 16-core Linux machine, and Git trial merges.

</details>
