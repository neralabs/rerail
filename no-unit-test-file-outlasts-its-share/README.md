# Tests: split long files and give CI their measured times

For [pull request #1970](https://github.com/neralabs/rerail/pull/1970), head 21680a2dd95b. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Will contributors wait less for the slowest unit job?**

**We recommend:** yes. In one whole CI run the slowest Windows job's tests took 431 seconds against 546 on main. A replay of CI's eight Linux jobs estimates 196 against 382.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 1,579 lines in 42 files: 0 ship, 353 are the tests it changes, 1,226 are other tests and text | Test maintenance. No change to installed software. | Nothing. It stands alone and merges with main cleanly. | 3 |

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

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, Schedule smaller files by measured time, low risk, 222 lines; B, Check each pack once, low risk, 131 lines. Read first: unit-test-times.generated.ts, pack-suite.ts, pack-validation.ts. To skim: 1,210 lines of tests and 16 lines of run both react files and explain pack checks.">

1. **Read first**, 2 min: `test/support/shards/unit-test-times.generated.ts`. Do both systems name each split file and preserve the other weights?
2. **Read first**, 2 min: `test/engine/support/pack-suite.ts`: `rerailPackParts` and `validatePart`. Does only the first rule's file call the full validator?
3. **Read first**, 3 min: `conformance/pack-validation.ts`: `validateRerailRules` and `checkRerailRules`. Does a failing example still name its rule?
4. 2 min: `dispatch.ts`, `status-cli.ts`, `react-practice-rules.ts` and `seed-shares.ts`.

**Then skim**, 4 min: Read the four rule selections and the two-part example. Compare moved tests by name and check the React command.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, Files and time, low risk: fails without the fix holds with a limit, independent review does not hold yet, users lose nothing holds with a limit, rules scan: nothing new does not hold yet, Windows 11: no new failure does not hold yet. B, Pack checks, low risk: independent review holds with a limit, rules scan: nothing new does not hold yet, Windows 11: no new failure does not hold yet. CI at this head holds for every change.">

Windows is faster in CI. Linux's gain rests on the replay, since the fork has two Linux jobs and CI has eight.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| A. Files and time | fails without the fix | With the old times, the replay puts the last Windows job at 438 seconds, above main's 419. Updating only the split files brings it to 348. This is a model, not a timing assertion in a test. |
| A. Files and time | independent review | The review of the earlier split found that CI still used the old times. This revision updates them. No independent review of the new table yet. |
| A. Files and time | users lose nothing | Nothing shipped changes. Run 51987367819 collected five more cases on each system with unchanged skip counts. The React suite checks that the two files cover each rule once. |
| A. Files and time | rules scan: nothing new | The pre-commit hook passed. No rules scan at this commit yet. |
| A. Files and time | Windows 11: no new failure | The old split passed the Windows unit tests but made the slowest job longer. No Windows result yet with the new times. |
| B. Pack checks | independent review | The review asked for the two-rule selection case and a check of assigned rules against the manifests. Both are in the split. No review yet at the merged commit. |
| B. Pack checks | rules scan: nothing new | No rules scan at this commit yet. |
| B. Pack checks | Windows 11: no new failure | The previous split passed the Windows unit jobs in run 51987367819. The new placement has no Windows run yet. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. Schedule smaller files by measured time**, low risk. The split gives CI smaller files and measured weights for all 28 files that share the work.

- **Problem:** A worker runs a file's cases one after another. The scheduler still charged shortened files for cases they lost and used the median for new ones.
- **Who meets it:** Contributors waiting for the last unit job in #1888.
- **What it does:** Group dispatch cases by response, separate connected-agent status cases, alternate React rules and give each crash seed a file. Scale the split files' times from run 51987367819 to the table's machines. Remove the deleted dispatch path.
- **Risk:** Low. The installed CLI does not change. A missing file could drop cases. Unrepresentative weights could leave a long file until late in a job.
- **Check:** Compare collected cases, then compare the last unit job on each system. Check that the table changes only the split files and keeps the first job's allowance.
- **Picture:** Main and this change, in test files: dispatch 1 and 4, React practice 1 and 2, crash seeds 2 and 4.
- **Method:** File counts in Git at 70736f6ad5f5 and 21680a2dd95b. The counts show what the scheduler can place separately, not how long each file takes.

**B. Check each pack once**, low risk. Eight files of whole packs become sixteen files of rules. One file per pack calls the full validator.

- **Problem:** One pack can outlast a worker's share. Checking it in every file that holds one of its rules repeats work.
- **Who meets it:** Contributors waiting for unit tests and maintainers running the pack publish gate.
- **What it does:** The first .rerail rule's file calls `validatePack` and takes the JSON rules. Other files call `validateRerailRules` for their documents, parts, suppression proof, examples and test blocks. They read port metadata without scoring ports.
- **Risk:** Low. The validator does not ship, but losing a rule case could let a broken example pass the publish gate.
- **Check:** Does a failing example on the second file still name the right rule? Does each pack have one owner for all eight checks?
- **Picture:** Main has eight pack validation files under packs-rerail. This change has sixteen.
- **Method:** Count `share-*.test.ts` in `test/engine/catalog/packs-rerail/` at 70736f6ad5f5 and 21680a2dd95b. Run 52003575405 separately counted calls for the SQL pack.

</details>

<details><summary><b>6. The decisions</b></summary>

**How should a large pack share workers?**

**We chose** rules in turn across sixteen files, with only the first rule's file checking the whole pack. **Would change our mind:** Try fewer files if the shorter test span in the replay does not translate into a shorter wait on both systems.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Place whole packs by time | One validation per pack. | A file cannot finish before its slowest pack. | Cannot divide an oversized pack. |
| Split only the largest packs | Fewer files repeat setup. | Needs current times for each pack. | Growing packs can again delay a whole job. |
| Distribute individual rules **(chosen)** | Different workers can test one pack together. | More files read the listing and port metadata. | One file no longer contains a pack's entire suite. |

**Evidence.** Run 52003575405 alternated both versions three times on one Linux runner with three workers. For packs alone, median Vitest time rose from 453 to 467 seconds. Only main's steps included rebuilds. The longest file fell from 223 to 146 seconds. Summed file time rose from 1,079 to 1,180 seconds, up 9%, above the 5% allowance. The replay estimates a shorter wait for the full suite, not less total work.

</details>

<details><summary><b>7. How it fits</b></summary>

This includes main at 70736f6ad5f5. Draft #1673 has a merge conflict in the pack format guide. The edit shared with #1744 merges cleanly.

Main merges cleanly. Of four merge conflicts with #1673, only the pack format paragraph is new. All eight conflicts with #1744 also occur with main alone.

**What the second change meets.** Keep the sixteen files taking rules in turn across packs in `docs/pack-format.md`. The first rule's file runs the pack checks and the JSON cases. Keep #1673's other edits to the guide. Its validator and contributor guide edits merge cleanly. The case #1744 edits stays in `status-cli.test.ts`. Both pull requests also have merge conflicts with main alone.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 2 limits that stay</summary>

1. **Whole suite** The replay excludes setup and later steps. The fork used two Linux shards, not eight. Neither system has a measured whole run with the refreshed weights.
2. **Pack cost** The Linux pack runs took longer despite a shorter longest file. They do not isolate each check's cost or measure Windows setup.
3. **Repeatability** The 30 rounds at this commit have no results yet.

**Limits that stay**

- Three Linux files and one Windows file still exceed one worker's share. None exceeds two.
- Part of #1888. A warning when a file grows remains separate.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

Replay of the longest tests per job in seconds, main then split with old and new times: Linux, 8 shards with 7 workers each, 382, 281, 196. Windows, 16 shards with 3 workers each, 419, 438, 348.

| Where | What ran | Result |
|---|---|---|
| Measured | 52031346932, main at 70736f6ad5f5 against this head | Slowest of sixteen Windows jobs: 431 seconds of tests against 546, with untouched files 4% slower. The fork's two Linux jobs: up to 1,632 against 1,286 on a machine 36% slower, about even once machine speed is taken out. |
| Measured | 51987367819, main at 1e7f6bfb180e against e2b33592eef3, old times | Longest unit tests, Linux with two shards: 1,545 to 1,407 seconds. Windows with sixteen: 437 to 600. The fork's Rust jobs failed before tests. |
| Replay | TimeBalancedSequencer, cold cache, next free worker, fixed main times for 750 untouched files | The split's machines took 14% less time on Linux and 8% more on Windows for those files. The ratios of table to split totals were 1.25132 and 0.91831. |
| Earlier split | 51960942667, all unit test steps summed, main against df56067fee5d | Linux 2,052 to 2,699 seconds. Windows 6,450 to 7,109. These are not pack-only times. |
| Commit checks | Pre-commit hook at each new commit | Passed. The hook skipped Justfile formatting because just was unavailable. |

**Sources.** Issue #1888, the Vitest reports for 51987367819, pack trials in 52003575405, the times table and Git at 70736f6ad5f5 and 21680a2dd95b.

</details>
