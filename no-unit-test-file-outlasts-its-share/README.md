# Tests: split long files and give CI their measured times

For the pull request of branch `JeanFrancoisGagne/no-unit-test-file-outlasts-its-share`, not opened yet, head 18351b01a9e3. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Will contributors wait less for the slowest unit job?**

**We recommend:** yes, by about half a minute. The slowest Windows job's tests took 509 seconds against 531 to 589 in main's last five runs. Linux took 273 against a median of 305, inside main's range.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 4,462 lines in 42 files: 0 ship, 3,236 are the tests it changes, 1,226 are other tests and text | Test maintenance. No change to installed software. | Nothing. It stands alone and merges with main cleanly. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A. Share unit work | Spread work across shards _(shard-split.ts)_ | A split needs new file times _(#1888, times table)_ | Closes the gap. |
| B. Share large packs | Share validation work _(pack-suite.ts)_ | Splitting rules repeated pack checks _(pack-suite.ts, df56067fee5d)_ | Closes the gap. |

Run 51987367819 showed a longer wait on Windows even though the longest file took less time. See #1888.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A. Share unit work | `test/support/shards/shard-split.ts:44-45` at 70736f6ad5f5: "paths by weight, longest first and then by path, each to the shard holding the least so far". | The scheduler assigns whole files. A new file counts as the median until the table names it. |
| B. Share large packs | `test/engine/support/pack-suite.ts:75-76` at 70736f6ad5f5 assigns "packs, heaviest validation work first and then by id, each to the share with the least work so far". | Only one file asserted a pack's checks, but each file called `validatePack`. |

</details>

## 3. Where to look

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, Schedule smaller files by measured time, low risk, 3,106 lines; B, Check each pack once, low risk, 130 lines. Read first: unit-test-times.generated.ts, pack-suite.ts, pack-validation.ts. To skim: 1,210 lines of tests and 16 lines of run both react files and explain pack checks.">

1. **Read first**, 2 min: `test/support/shards/unit-test-times.generated.ts`. Do both systems name each split file, and does the header name this repository's runs alone?
2. **Read first**, 2 min: `test/engine/support/pack-suite.ts`: `rerailPackParts` and `validatePart`. Does only the first rule's file call the full validator?
3. **Read first**, 3 min: `conformance/pack-validation.ts`: `validateRerailRules` and `checkRerailRules`. Does a failing example still name its rule?
4. 2 min: `dispatch.ts`, `status-cli.ts`, `react-practice-rules.ts` and `seed-shares.ts`.

**Then skim**, 4 min: Read the four rule selections and the two-part example. Compare moved tests by name and check the React command.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, Files and time, low risk: users lose nothing holds with a limit, rules scan: nothing new does not hold yet, Windows 11: no new failure does not hold yet. B, Pack checks, low risk: Windows 11: no new failure does not hold yet. CI at this head holds for every change.">

Both systems ran every file in this repository's CI. Windows with the new table is a replay until the merge queue runs it.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| A. Files and time | users lose nothing | Nothing shipped changes. Run 51987367819 collected five more cases on each system with unchanged skip counts. The React suite checks that the two files cover each rule once. |
| A. Files and time | rules scan: nothing new | The split files' times rest on one run on each system. |
| A. Files and time | Windows 11: no new failure | No rules scan at this commit yet. The pre-commit hook passed at each new commit. |
| B. Pack checks | Windows 11: no new failure | No rules scan at this commit yet. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. Schedule smaller files by measured time**, low risk. The split gives CI smaller files and a measured time for each.

- **Problem:** A worker runs a file's cases one after another. The scheduler still charged shortened files for cases they lost and used the median for new ones.
- **Who meets it:** Contributors waiting for the last unit job in #1888.
- **What it does:** Group dispatch cases by response, separate connected-agent status cases, alternate React rules and give each crash seed a file. Write the times table again from CI runs that ran every file.
- **Risk:** Low. The installed CLI does not change. A missing file could drop cases. Unrepresentative weights could leave a long file until late in a job.
- **Check:** Compare collected cases, then compare the last unit job on each system. Check that the table's header names this repository's runs alone.
- **Picture:** Main and this change, in test files: dispatch 1 and 4, React practice 1 and 2, crash seeds 2 and 4.
- **Method:** File counts in Git at 61e8eaf9ec25 and 18351b01a9e3. The counts show what the scheduler can place separately, not how long each file takes.

**B. Check each pack once**, low risk. Eight files of whole packs become sixteen files of rules. One file per pack calls the full validator.

- **Problem:** One pack can outlast a worker's share. Checking it in every file that holds one of its rules repeats work.
- **Who meets it:** Contributors waiting for unit tests and maintainers running the pack publish gate.
- **What it does:** The first .rerail rule's file calls `validatePack` and takes the JSON rules. Other files call `validateRerailRules` for their documents, parts, suppression proof, examples and test blocks. They read port metadata without scoring ports.
- **Risk:** Low. The validator does not ship, but losing a rule case could let a broken example pass the publish gate.
- **Check:** Does a failing example on the second file still name the right rule? Does each pack have one owner for all eight checks?
- **Picture:** Main has eight pack validation files under packs-rerail. This change has sixteen.
- **Method:** Count `share-*.test.ts` in `test/engine/catalog/packs-rerail/` at 61e8eaf9ec25 and 18351b01a9e3. Run 52003575405 separately counted calls for the SQL pack.

</details>

<details><summary><b>6. The decisions</b></summary>

**How should a large pack share workers?**

**We chose** rules in turn across sixteen files, with only the first rule's file checking the whole pack. **Would change our mind:** Try fewer files if the merge queue's Windows jobs do not end sooner than main's.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Place whole packs by time | One validation per pack. | A file cannot finish before its slowest pack. | Cannot divide an oversized pack. |
| Split only the largest packs | Fewer files repeat setup. | Needs current times for each pack. | Growing packs can again delay a whole job. |
| Distribute individual rules **(chosen)** | Different workers can test one pack together. | More files read the listing and port metadata. | One file no longer contains a pack's entire suite. |

**Evidence.** Run 52003575405 alternated both versions three times on one Linux runner with three workers. For packs alone, median Vitest time rose from 453 to 467 seconds. Only main's steps included rebuilds. The longest file fell from 223 to 146 seconds. Summed file time rose from 1,079 to 1,180 seconds, up 9%, above the 5% allowance. The replay estimates a shorter wait for the full suite, not less total work.

</details>

<details><summary><b>7. How it fits</b></summary>

This includes main at 61e8eaf9ec25. Draft #1673 has a merge conflict in the pack format guide. The edit shared with #1744 merges cleanly.

Main merges cleanly. Of four merge conflicts with #1673, only the pack format paragraph is new. All eight conflicts with #1744 also occur with main alone.

**What the second change meets.** Keep the sixteen files taking rules in turn across packs in `docs/pack-format.md`. The first rule's file runs the pack checks and the JSON cases. Keep #1673's other edits to the guide. Its validator and contributor guide edits merge cleanly. The case #1744 edits stays in `status-cli.test.ts`. Both pull requests also have merge conflicts with main alone.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 2 limits that stay</summary>

1. **Windows** No measured Windows run places its jobs by the new table yet. The merge queue makes the first. Linux's gain lies inside main's own range.
2. **Pack cost** The Linux pack runs took longer despite a shorter longest file. They do not isolate each check's cost or measure Windows setup.
3. **One run** The split files' rows come from one run on each system. The next writing of the table gives them medians.

**Limits that stay**

- In run 52087984755 four Linux files and one Windows file exceed one worker's share, by 41% at most.
- Part of #1888. A warning when a file grows remains separate.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

Slowest job in seconds, main then this split placed by hand-scaled times then by this table. Replay: Linux, 8 jobs with 7 workers each, 258, 221, 211. Windows, 16 jobs with 3 workers each, 424, 387, 349.

| Where | What ran | Result |
|---|---|---|
| Measured | 52087984755, this pull request, every file, jobs placed by scaled times | Slowest job's tests 285 seconds on Linux and 509 on Windows. All 24 unit jobs passed. |
| Measured | 52077613797, 52034722295, 52011156301, 51973984043 and 51967844283, main's last five full runs | Slowest job's tests 257 to 348 seconds on Linux, median 305, and 531 to 589 on Windows, median 542. |
| Measured | 52092227728, this head, Linux alone | Slowest job's tests 273 seconds. |
| Replay | assignShards with each table, longest file first to the next free worker | Fullest job, all files summed: Linux 1,445, 1,550 and 1,116 seconds. Windows 1,174, 1,161 and 1,043. |
| Commit checks | Pre-commit hook at each new commit | Passed. The hook skipped Justfile formatting because just was unavailable. |

**Sources.** Issue #1888, the unit jobs' logs of the three runs named, pack trials in 52003575405, the times table and Git at 61e8eaf9ec25 and 18351b01a9e3.

</details>
