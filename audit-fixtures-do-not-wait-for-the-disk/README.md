# Tests: fewer slow-runner timeouts in the audit provenance and OMP footer cases

For [pull request #1959](https://github.com/neralabs/rerail/pull/1959), head ff69063fa462. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May a test's own writes skip the disk's sync, where Rerail's connections keep theirs?**

**We recommend:** approve: three files under test/, no product code; the test makes 562 disk syncs where it made 1,490.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 103 lines in 3 files: 0 ship, 103 are the tests it changes, 0 are other tests and text | Bot review. Tests only; no high-risk path. | Nothing. It stands alone and merges with main cleanly. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Time without the disk | No wait for the disk _(issue #1909)_ | 1,490 disk syncs _(CI, issue)_ | Closes the gap. |

Four cases failed once each on GitHub's runners in December, on changes that did not touch them.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Time without the disk | #1909; SQLite's synchronous pragma; vitest.config.ts, testTimeout. | The test wrote its rows with SQLite's default and built each case's older database file from scratch. |

</details>

## 3. Where to look

1. **Read first**, 4 min: `audit-rule-provenance.test.ts`: each writer, and `copiesOf`. Does a case here test a power cut, and is each copy what the older build left?
2. 1 min: `extension.test.ts`: the indexing footer; `unsynced-writer.ts`: the writer.

**Then skim**, 1 min: Nothing else changes.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Fixture syncs, low risk: rules scan: nothing new holds with a limit, Windows 11: no new failure holds with a limit. CI at this head holds for every change.">

Start with the writer: it is the whole idea.

<details><summary>Each half mark's limit</summary>

| Change | Check | It holds with this limit |
|---|---|---|
| Fixture syncs | rules scan: nothing new | audit-history.test.ts does not change; #1744 rewrites it, and #1909 stays open for it. |
| Fixture syncs | Windows 11: no new failure | No macOS run; Linux and Windows ran 30 rounds of both files. |

</details>

## 5. The changes

**Fixtures without disk syncs**, low risk: The test's own writes skip the disk's sync, and each older-build file is made once and copied.

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

It stands alone on main, and no open pull request but #1744 touches the audit tests; #1744 leaves these files as they are.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified</summary>

1. **macOS** never ran.
2. **audit-history.test.ts** its longest cases would take about 70 s at 200 ms a sync.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "Before and after" holds the counts and times, "How you tested it" the rest.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | Each sync 200 ms late | The named cases take 1.4 and 1.7 s, against 6.6 and 2.5 s at main. |
| Linux x64 | No delay, three runs | About 27 s for the file, against 35 s at main. |

**Sources.** The branch and its diff on main 5ab1579b1be3, read on 26 December 2026.

</details>
