# The Windows TLS refusal cases decide by facts, not by elapsed time

For [pull request #1270](https://github.com/neralabs/rerail/pull/1270), head 8aeacc1d17. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Can this merge as the fix of #1237?**

**We recommend:** yes: with each Node start held 2.5 s, `main`'s case fails at its 12 s bound and this one passes, and each of five mutants of the start fails its cases.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 202 lines in 1 file: 0 ship, 202 are the tests it changes, 0 are other tests and text | Fast. One test file, no product code. | Nothing. It stands alone on `main`; Git merges it cleanly. | 5 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Node not yet begun | Fails a start waiting past 10 s _(a test's name)_ | Failed at 12 s, 7 times _(lab runs, #1237)_ | Closes the gap. |
| Each case's clean-up | Folder goes once its processes end _(code comment)_ | Ended process still ran, 4 times _(lab runs, #1237)_ | Closes the gap. |
| The five other bounds | Refuse within the start's own bounds _(code comment)_ | Fail once Node takes 4-10 s _(the start's own limits)_ | Closes the gap. |

Found from 17 to 30 November 2026 on busy Windows 11 test machines, in changes that do not touch the daemon.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Node not yet begun | `test/daemon/daemon-tls.test.ts:523` at `main` 9b91ea0d97: "refuses as main does, saying why, once the Node process that would open the key first has not begun within 10 s"; line 536: `expect(ms).toBeLessThan(10_000 + 2_000);`. The start spawns the process (`src/daemon/daemon.ts:1452`), waits `CHILD_START_WAIT_MS` (10 s), then up to `CHILD_END_WAIT_MS` (1 s) for the process it ended to exit. | The bound left about 1 s for the spawn, which took 199 to 683 ms inside the test runner on a quiet machine and more on a busy one. With each Node start held 2.5 s, `main`'s case failed at 13,277 ms. |
| Each case's clean-up | `test/support/platform/remove-folder.ts` at `main`: "A process this test process started that still runs in the folder ... was left running by the test or by the code under test, so the removal fails at once and names it". `afterEach` in `test/daemon/daemon-tls.test.ts` removes each case's folder through it. | The start ends its Node process and waits at most 1 s (`CHILD_END_WAIT_MS`) for it to exit; on a busy machine the process outlives that wait, and `afterEach` finds it still in the folder. With each ended process exiting 1.5 s late, `main`'s case failed there. |
| The five other bounds | `test/daemon/daemon-tls.test.ts` at `main`, lines 459 to 461 and 492 to 494: "Within the start's own bounds (10 s for the Node process that opens the files to start, 2 s for its open), however long that start takes on this machine; never the holder's 60 s." Bounds at lines 461, 494, 519, 555 and 575. | Each bound adds the start's own limits to an allowance for the machine, which a slow Node start spends. What each guards, a start that waits for the holder, shows as the holder no longer running. |

</details>

## 3. Where to look

1. **Read first**, 10 min: `daemon-tls.test.ts`: the recorders, `refusal` and the six Windows refusal cases. Does each case still fail when the start waits for what the case holds back?

**Then skim**, 1 min: Nothing else changes.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. facts/bounds, low risk: the first five checks hold. CI at this head holds for every change.">

One change, low risk: one test file; no product code changes.

## 5. The changes

**Refusal cases decide by facts**, low risk: With each Node start held 2.5 s, `main`'s case took 13,277 ms and failed; cd31400272 passed.

<details><summary><b>6. The decisions</b></summary>

**How does a case know the start did not wait for what it holds back?**

**We chose** the holder still runs when the start returns, and the start ends before a preload's 60 s. **Would change our mind:** A start that reports how long it waited, if the product comes to need one.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| The holder still runs; the 10 s case under the preload's 60 s **(chosen)** | A fact no machine's speed moves: a start that waits for the holder returns only once it has let go. | Each such case's time limit sits 30 s past the 60 s hold. | Nothing: every message check and lower bound stays. |
| The start's own limits plus an allowance, as on `main` | One number per case. | Nothing. | A busy machine spends the allowance: 7 failures at the 10 s case's bound. |
| The start reports how long it waited | An exact measure. | A change to `src/daemon/daemon.ts`. | A product change for a test, which the issue does not ask for. |

**Evidence.** Mutants on Windows 11: a start that opens the files itself failed each of the five holder cases at the holder line after 60 s; a start that waits for its Node process failed the 10 s case at 60,429 ms.

**How does the clean-up wait for a process the start ended?**

**We chose** the process's own exit. **Would change our mind:** A start that returns only once the process it ended has exited.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| The process's own exit, for each process sent its end **(chosen)** | The folder goes as soon as the process has gone, on any machine; the hook's time limit is the only clock. | The case must see the process, which `recordStarts` gives. | Nothing: a process never ended still fails the removal at once, named. |
| Wait a fixed time | One line. | A clock in place of a fact. | Fails on a machine slower than the wait. |
| The start waits longer for the exit | No test change. | A change to `src/daemon/daemon.ts`. | The start's 1 s end wait keeps `rerail daemon start` inside its 15 s. |

**Evidence.** On Windows 11, with each ended Node process exiting 1.5 s late, `main`'s case failed in its clean-up with the issue's error and cd31400272 passed; the whole file passed under the same delay, 34 passed and 4 skipped.

**How does a case know the start's own waits are short?**

**We chose** the start's timers, added up. **Would change our mind:** `START_TIMEOUT_MS` within a daemon test's reach.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| The start's timers, added up **(chosen)** | A fact no machine's speed moves. | The figure is written in the test. | Nothing. |
| Elapsed time from the process's `b` | The wait as it ran. | Nothing. | Late timers on a busy machine count. |
| The waits exported and added up | Runs everywhere. | A product change. | Checks constants, not what runs. |

**Evidence.** With the open's wait at 20 s on Windows 11, four cases failed at `expected 31000 to be less than 15000`.

</details>

<details><summary><b>7. How it fits</b></summary>

It stands alone; its head holds `main` 018144abe3, and since then `main` changed no file it touches. No open pull request changes `test/daemon/daemon-tls.test.ts`.

</details>

<details><summary><b>8. What is not covered</b>: 5 not verified, 1 limit that stays</summary>

1. **The product's own wait** the cases at 494, 555 and 575 fail when Node takes longer than the start's own wait to begin, as the start then says.
2. **The start's wait in the test** the check names the figure; a new `START_TIMEOUT_MS` misses it.
3. **The spawn's cost** not explained: the spawn call took 199 to 683 ms inside the test runner and 2 to 57 ms outside it, in 50 runs (#1237).
4. **macOS** never ran; most cases run on Windows only.
5. **The whole run with pack data** the whole `npm test` with the packs' test data, which needs read access (#1284).

**Limits that stay**

- The Linux lease case keeps its 1 s bound: its start spawns nothing and waits for nothing; 582 recorded runs took at most 325 ms.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs at `main` and here.

| Where | What ran | Result |
|---|---|---|
| Windows 11 | The 10 s case with each Node start held 2.5 s, `main`'s test file and this one | `main` failed at its 12 s bound (13,277 ms); cd31400272 passed. |
| Windows 11 | The 10 s case with each ended Node process exiting 1.5 s late, `main`'s test file and this one | `main` failed in its clean-up with the issue's error; cd31400272 passed. |
| Windows 11 | Five mutants of the start: waits for its Node process, drops the reason, returns before 10 s, ends nothing, opens the files itself | Each failed its cases at the line that says so. |
| Windows 11 | The file 30 times at this head beside its CI shard neighbour `test-selection.test.mjs` | 30 of 30: 51 passed and 4 skipped a round, 53 to 63 s a round. |
| Linux x64 | The file 30 times at this head beside its CI shard neighbours `release-core.test.mjs` and `check-ci-paths.test.mjs` | 30 of 30 for each of the three files. |
| Windows 11 and Linux x64 | The file alone 30 times on each at cd31400272, Linux on GitHub's runner | 30 of 30 each: 34 passed and 4 skipped a round on Windows, 31 passed and 7 skipped on Linux. |
| Linux x64 | The whole `npm test` at cd31400272, after `npm run build`, without the packs' test data | 11,917 tests passed and 207 skipped; the 988 that failed are in four pack test files and stop at data that is not in git (#1284). |
| Windows 11 | The file 30 times with each Node start held 2.5 s, at 57cab281e5, whose test file is cd31400272's | 30 of 30: 34 passed and 4 skipped a round. |

**Sources.** The branch at 8aeacc1d17 and its diff against `main` 9b91ea0d97, read on 1 December 2026; the issue's record of lab runs; runs on Windows 11 and Linux x64 machines and on GitHub's runner.

</details>
