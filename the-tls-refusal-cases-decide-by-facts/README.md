# The Windows TLS refusal cases decide by facts, not by elapsed time

For [pull request #1270](https://github.com/neralabs/rerail/pull/1270), head cd31400272. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should the Windows TLS refusal cases decide by what the start says and does, not by how long it took on the machine running them?**

**We recommend:** approve it: with each Node start held 2.5 s, `main`'s case fails at its 12 s bound and this one passes, and every mutant of the start fails its case.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 161 lines in 1 file: 0 ship, 161 are the tests it changes, 0 are other tests and text | Fast. One test file, no product code. | Nothing. It stands alone on `main`; Git merges it cleanly. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Node never begins | Refuses when Node never begins _(a test's name)_ | Failed at 12 s, 7 times _(lab runs, #1237)_ | Closes the gap. |
| The six other bounds | Within the start's own bounds _(code comment)_ | Fail once Node takes 4-10 s _(the start's own limits)_ | Closes the gap. |

Found from 17 to 30 November 2026 on busy Windows 11 test machines, in changes that do not touch the daemon.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Node never begins | `test/daemon/daemon-tls.test.ts:523` at `main`; line 536: `expect(ms).toBeLessThan(10_000 + 2_000);`. The start it times spawns the process (`src/daemon/daemon.ts:1429`), waits `CHILD_START_WAIT_MS` (10 s), then up to `CHILD_END_WAIT_MS` (1 s) for the process it ended to exit. | The bound left about 1 s for the spawn, which took 199 to 683 ms inside the test runner on a quiet machine and more on a busy one. When the ended process outlived the start's 1 s wait, `afterEach` removed the folder it still ran in. |
| The six other bounds | `test/daemon/daemon-tls.test.ts` at `main`, lines 459 to 461 and 492 to 494: "Within the start's own bounds (10 s for the Node process that opens the files to start, 2 s for its open), however long that start takes on this machine; never the holder's 60 s." Bounds at lines 461, 494, 519, 555 and 575. | Each bound adds the start's own limits to an allowance for the machine, which a slow Node start spends. What each guards, a start that waits for the holder, shows as the holder no longer running. |

</details>

## 3. Where to look

1. **Read first**, 10 min: `daemon-tls.test.ts`: `recordStarts`, `stillRuns`, `exitOfEnded`, `refusal` and the six Windows refusal cases. Does each case still fail when the start waits for what the case holds back?

**Then skim**, 1 min: Nothing else changes.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. facts/bounds, low risk: independent review does not hold yet. CI at this head does not hold yet for every change.">

One change, low risk: one test file; no product code changes.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| facts/bounds | independent review | No reader has read this head yet. |
| facts/bounds | CI at this head | GitHub's CI has no result at this head yet. |

</details>

## 5. The changes

**Refusal cases decide by facts**, low risk: With each Node start held 2.5 s, `main`'s case took 13,277 ms and failed; this head passed.

<details><summary><b>6. The decisions</b></summary>

**How does a case know the start did not wait for what it holds back?**

**We chose** the holder still runs when the start returns; where a preload holds Node, the start ends before its 60 s. **Would change our mind:** A maintainer who wants the start itself to report how long it waited, which changes the daemon.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| The holder still runs; the 10 s case under the preload's 60 s **(chosen)** | A fact no machine's speed moves: a start that waits for the holder returns only once it has let go. | Each such case's time limit sits 30 s past the 60 s hold. | Nothing: every message check and lower bound stays. |
| The start's own limits plus an allowance, as on `main` | One number per case. | Nothing. | A busy machine spends the allowance: 7 failures at the 10 s case's bound. |
| The start reports how long it waited | An exact measure. | A change to `src/daemon/daemon.ts`. | A product change for a test, which the issue does not ask for. |

**Evidence.** Mutants on Windows 11: a start that opens the files itself failed each of the five holder cases at the holder line after 60 s; a start that waits for its Node process failed the 10 s case at 60,429 ms.

</details>

<details><summary><b>7. How it fits</b></summary>

It stands alone on `main`; Git merges it with `main` 2b47d6a312. No open pull request changes `test/daemon/daemon-tls.test.ts`.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 1 limit that stays</summary>

1. **The product's own wait** 494, 555 and 575 still fail where a Node process takes longer than the start's own wait to begin: the start then says so.
2. **The spawn's cost** not explained: inside the test runner the spawn call took 199 to 683 ms, outside it 2 to 57 ms.
3. **macOS** never ran; all but the lease case run on Windows only.

**Limits that stay**

- The Linux lease case keeps its 1 s bound: its start spawns nothing and waits for nothing; 582 recorded runs took at most 325 ms.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs at `main` and here.

| Where | What ran | Result |
|---|---|---|
| Windows 11 | The 10 s case with each Node start held 2.5 s, at `main` and here | `main` failed at its 12 s bound (13,277 ms); this head passed. |
| Windows 11 | The 10 s case with each ended Node kept 1.5 s, at `main` and here | `main` failed in its clean-up with the issue's error; this head passed. |
| Windows 11 | Five mutants of the start: waits for its Node process, drops the reason, returns before 10 s, ends nothing, opens the files itself | Each failed its cases at the line that says so. |
| Windows 11 | The file 30 times beside its shard neighbour, and 30 times with each Node start held 2.5 s | 30 of 30, and 30 of 30. |
| Linux x64 | The file at this head | 31 passed; the 7 Windows cases skip. |

**Sources.** The branch at 17e2e72889 and its diff against `main`, read on 30 November 2026; the issue's record of lab runs; runs on Windows 11 and Linux x64 machines.

</details>
