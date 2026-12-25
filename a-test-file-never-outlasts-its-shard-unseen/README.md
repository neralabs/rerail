# Tests: fail when one unit test file is twice its share

For [pull request #1942](https://github.com/neralabs/rerail/pull/1942), head e7d12dda5413. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should a test fail when one unit test file weighs more than twice its shard's share by the times table?**

**We recommend:** approve: in each of 54 recorded jobs such a file ended its job after every job of its run without one, and the last month's table runs put no file that high by noise.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 269 lines in 23 files: 154 ship, 115 are tests and text | Tests only. No product source changes: test/ and scripts/generate/. | Nothing. The property tests' split it built on landed as #1928. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A. Even unit shards | Even shards _(time-balanced-sequencer.ts)_ | One file outlasts them _(issue #1888)_ | Closes the gap. |
| B. One share per file | One share each _(pack-suite.ts)_ | A copy runs twice _(review)_ | Closes the gap. |
| C. The table's rows | Files CI runs _(generator README)_ | Excluded rows kept _(review)_ | Closes the gap. |
| D. The install case's seconds | The printed figure _(setup-cli.test.ts)_ | Any of ten _(review)_ | Closes the gap. |

The merge queue's runs of 22 December 2026: the slowest Windows unit job held one test file.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A. Even unit shards | time-balanced-sequencer.ts: "Stale times only make the split less even". | Vitest runs one file's cases in turn on one worker, and the split places whole files. |
| B. One share per file | pack-suite.ts: "each a share balanced by their count of .rerail rules". | Each file passed a typed share number. |
| C. The table's rows | scripts/generate/README.md: "each unit test file's median time in CI's unit test jobs". | The generator asked whether the checkout has the file, not whether a run collects it. |
| D. The install case's seconds | setup-cli.test.ts: "says the new daemon is upgrading the database, and for how long". | A fixed range stood for the time the case took. |

</details>

## 3. Where to look

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, Fail on a file too heavy, low risk, 72 lines; B, Split files share by name, low risk, 43 lines; C, Rows of files no run collects, low risk, 25 lines; D, Upgrade seconds from the record, low risk, 14 lines. Read first: unit-test-times.test.mjs, file-share.ts, unit-test-times.mjs. To skim: 113 lines of tests and 2 lines of which rows a table run drops.">

1. **Read first**, 3 min: `unit-test-times.test.mjs`: `MOST_SHARES`, `HELD`, `shardWorkers`, `heavyFiles`. Is the share the split's own, are shards and workers read where CI sets them, and is the hold right?
2. **Read first**, 2 min: `file-share.ts`: `fileShare`. Does a name outside the shares fail to load, and do the partition checks read the files' names?
3. **Read first**, 2 min: `unit-test-times.mjs`: `main`. Is npm test's list the right one for the rows a table keeps?
4. 2 min: `setup-cli.test.ts`, `seed-shares.ts`, `pack-suite.ts`, `rerail-pack-share.ts`.

**Then skim**, 3 min: The twelve share files change one line each.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, Table check, low risk: rules scan: nothing new holds with a limit, Windows 11: no new failure does not hold yet. B, Share by name, low risk: the first five checks hold. C, Table rows, low risk: Windows 11: no new failure holds with a limit. D, Upgrade time, low risk: Windows 11: no new failure holds with a limit. CI at this head holds for every change.">

The table check names one held file by main's table, and each reversal fails its case.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| A. Table check | rules scan: nothing new | A file between 1.1 and 2 shares still ends its own shard; the line leaves it, since table runs move files across a lower line by noise alone. |
| A. Table check | Windows 11: no new failure | headless-scan.test.ts stays held until it is split; no other file is over 1.6 shares by main's table. |
| C. Table rows | Windows 11: no new failure | A table run starts vitest list once to read which files the unit runs collect. |
| D. Upgrade time | Windows 11: no new failure | A runner busy for 10 s or more between the record and the read would let a message 10 s too long pass. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. Fail on a file too heavy**, low risk. A test names each unit test file that would end its shard alone.

- **Problem:** A shard ends no sooner than its longest file, and nothing named a file heavy enough to end its shard alone, so a slow merge queue was found by reading logs.
- **Who meets it:** Everyone whose pull request waits in the merge queue for the slowest unit job.
- **What it does:** Reads the times table, the shard counts and each job's workers, and fails naming each file over twice its job's share; a change that did not make the file slow holds it by name.
- **Risk:** Low: a table run can put a file near the line over it, and the test then asks for a split or a hold.
- **Check:** Is twice the share the right line, given how far table runs move a file by noise?
- **Picture:** Before, no check named a file over twice its share; by main's table the new case names headless-scan.test.ts on Linux, held by name.
- **Method:** Reversals of its hold, the line tried on every table run of the last month, and main's table.

**B. Split files share by name**, low risk. The pack suites' split files take their share from their names, as the property files do.

- **Problem:** Each pack share file passed a share number, so a file copied under another's name ran the other's share with every check green.
- **Who meets it:** A maintainer who adds a share file.
- **What it does:** One helper gives a split file its share from its own name; a name that is none of the shares fails to load.
- **Risk:** Low: a file renamed outside the share names fails to load, which is the point.
- **Check:** Do the partition checks now read what each file runs?
- **Picture:** A copy of share 2 over share 3 validated share 2 again before, and validates share 3 now.
- **Method:** Copies of a share file under another's name, collected at main's wiring and with the helper, and reversals.

**C. Rows of files no run collects**, low risk. A table run drops the row of a test file no unit run collects.

- **Problem:** The generator kept the row of every file the checkout had, so a file the config excludes kept its old time for good.
- **Who meets it:** A maintainer who refreshes the times table.
- **What it does:** Keeps a row only for a file npm test collects, as select-tests lists them.
- **Risk:** Low: a table run lists the test files once, a few seconds.
- **Check:** Is the select-tests list the right one for the unit jobs' files?
- **Picture:** Before, a table run kept the row of a file vitest.config.ts excludes; now it drops it.
- **Method:** A case red with main's generator, and a reversal to the checkout's file check.

**D. Upgrade seconds from the record**, low risk. The install case holds its upgrade seconds from the time since its record.

- **Problem:** The case accepted 10 to 19 s for a record of 15 s, so a message 4 s short passed and a runner busy for 5 s failed it.
- **Who meets it:** A maintainer whose CI runs the install cases on a busy runner.
- **What it does:** Takes the time when it writes the record and holds the figure between 15 s and 15 s plus the seconds since.
- **Risk:** Low: the case reads one more clock.
- **Check:** Does any fixed figure remain in the three upgrade-wait cases?
- **Picture:** Before, the case took any figure from 10 to 19 s; now it takes 15 s up to 15 s plus the seconds since its record.
- **Method:** A message 10 s too long through the duration formatter, failing the upgrade-wait cases.

</details>

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

Git merges it with main baab0155fc23 cleanly. #1673, a draft, changes scripts/generate/README.md; Git merges its lines cleanly. #1744 changes headless-scan.test.ts, held here.

It builds on #1928's split of the property tests and merges cleanly with main. #1744 changes the headless scan's tests, held by name here; #1673 changes the generator README, and Git merges both cleanly.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 2 limits that stay</summary>

1. **Headless scan** its test file stays over the line on Linux until it is split; an open pull request changes it.
2. **New files** a new file, or one that grew, is weighed only from the next table run.
3. **macOS** never ran.

**Limits that stay**

- A file between 1.1 and 2 shares still ends its own shard; the line catches it only past 2.
- The workers of a runner without a core count in its name are not known; the test then fails saying so.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "How you tested it" holds the runs and the line's figures.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | The table check with its hold removed | Fails naming headless-scan.test.ts at 2.79 shares on Linux. |
| Linux x64 | The generator's case with main's generator | Fails: the excluded file's row is kept. |
| Linux x64, reversals | Each new rule, and a message 10 s too long | Each fails its case. |
| Fork CI records | 688 Windows unit jobs of 43 whole runs, 16 x 3 | A file of 2 shares or more ended after every job without one, 54 of 54. |

**Sources.** Issue #1888, the branch at 5e67b8ac1b3a on main baab0155fc23, a fork's whole CI runs, the times table's history, runs on one 16-core Linux machine, and a Git trial merge.

</details>
