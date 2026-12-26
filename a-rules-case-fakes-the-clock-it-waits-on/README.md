# Tests: a personal rules case passes when its second check comes late

For [pull request #1949](https://github.com/neralabs/rerail/pull/1949), head d1888bd3a433. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May the personal rules case that forbids an early retry fake the clock its wait reads, as the file's two backoff cases already do?**

**We recommend:** approve: two lines in one test, no product code; with 30 ms of real time put in, the case fails 3 of 3 at main and passes 3 of 3 here.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 4 lines in 1 file: 0 ship, 4 are the tests it changes, 0 are other tests and text | Bot review. Tests only; no high-risk path. | Nothing. It stands alone and merges with main cleanly. | 1 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Wait after failed write | No retry inside the wait _(code)_ | Real time ran the wait out _(CI, issue)_ | Closes the gap. |

Failed on GitHub's Windows runner on 23 December and its Ubuntu runner in CI run 51864640443, on changes touching neither case nor sync.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Wait after failed write | src/daemon/home-rules-sync.ts:91 sets the wait from Date.now(); :66 skips a check of the same input while Date.now() is inside it. | The case left Date real while it faked the interval, so real time a busy runner adds counted toward the wait. |

</details>

## 3. Where to look

1. **Read first**, 1 min: `home-rules-sync.test.ts`: the case at line 135, its `toFake` list and its clock. Does faking Date leave the case's two checks and its recovery as they were?

**Then skim**, 1 min: Nothing else changes.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Fake Date, low risk: Windows 11: no new failure holds with a limit. CI at this head holds with a limit for every change.">

Read the case's `toFake` list.

<details><summary>Each half mark's limit</summary>

| Change | Check | It holds with this limit |
|---|---|---|
| Fake Date | Windows 11: no new failure | No macOS run; on Linux and Windows the file passed 30 of 30 rounds each. |
| Fake Date | CI at this head | Not run on the pull request's CI yet. |

</details>

## 5. The changes

**The case fakes Date**, low risk: The case fakes Date with the interval, and its last check comes during the wait, not as it ends.

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

It stands alone on main; no open pull request changes this file.

</details>

<details><summary><b>8. What is not covered</b>: 1 not verified</summary>

1. **macOS** never ran.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "Before and after" holds the red and green runs, "How you tested it" the rest.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | Main and the faked clock alone, 30 ms put in | Main fails 3 of 3 with CI's message; with the clock faked, 3 of 3 pass. |
| GitHub Linux | This head | The file passes 3 of 3, and 3 of 3 with the 30 ms; both wrong versions fail. |

**Sources.** The branch and its diff on main b5afe80861d0, read on 26 December 2026.

</details>
