# The pipelined cut-off case steps the close's looks

For [pull request #1348](https://github.com/neralabs/rerail/pull/1348), head f5cd6f2a27. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May the pipelined cut-off case step the close's looks itself and check which one cuts the stalled request off, not reading the clock?**

**We recommend:** approve it: with less room the old case fails while the close cuts at its second look after the answer; a close cutting a look early or never fails the new one.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 40 lines in 1 file: 0 ship, 40 are the tests it changes, 0 are other tests and text | Fast. Test code only: the automated reviewer's approval merges it. | Nothing. No CI run at this head yet: not pushed. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Cut-off case | Cut at the second look _(code comment)_ | Read from the clock _(Windows 11 runs)_ | Closes the gap. |

Found on 2 December 2026 by running the case with its window's room cut to a third, on Windows 11.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Cut-off case | `cutStalledRequests`, `src/runtime/engine-service.ts` at `main` 79d2e68cd3: "cuts off each connection still sending a request once two looks `STALLED_REQUEST_MS` apart find it has sent nothing between them ... a next request that stalls is cut after that answer". | The looks fall on whole seconds of the close and the answer about 1.5 s in, so the cut came about 1.5 s after the answer, near the window's end. |

</details>

## 3. Where to look

1. **Read first**, 4 min: `engine-service-concurrency.test.ts`: the case, `nextLook` and `KeptConnection.cut`. Can a close that cuts a look early, or never, still pass?

**Then skim**, 1 min: `whenCut`'s comment names the close's start alone, as its four other readers use it.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. cut-off case, low risk: independent review does not hold yet. CI at this head holds with a limit for every change.">

One change of test code. Start at the case, which steps the looks.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| cut-off case | independent review | No independent review of this head yet. |
| cut-off case | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. The commit hook's type-check passes. |

</details>

## 5. The changes

**Cut-off case steps the looks**, low risk: The cut came 1,471 to 1,518 ms after the answer, against a window ending at 1,950.

<details><summary><b>6. The decisions</b></summary>

**What shows the close cut the stalled request at its second look after the answer?**

**We chose** stepping the looks under fake `setInterval` alone and reading the server's side after each. **Would change our mind:** The close moving its looks off `setInterval`.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Fake setInterval, step the looks **(chosen)** | A case that fails only when another look cuts the request. | The case names the close's 1 s. | Nothing a person has: only test code changes. |
| A wider window | One edited number. | Nothing to build. | Still a clock. |
| A look count from the service | The count from the product. | A new seam in `src/`. | Nothing, but a test seam the interval already gives. |

**Evidence.** With the window's room cut to a third, `main`'s case failed 5 of 5 on Windows 11, the cut 1,471 to 1,518 ms after the answer.

</details>

<details><summary><b>7. How it fits</b></summary>

It stands alone on `main` 79d2e68cd3. #1295 adds a case to the same file; the two merge with no conflict in either order.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 1 smaller gap, 1 limit that stays</summary>

1. **macOS** never ran.
2. **The whole `npm test`** not run at this head; this pull request's CI runs it.

**Smaller gaps**

- **The other four whenCut cases** keep the window; they passed with its room cut to a third.

**Limits that stay**

- `LOOK_MS` must follow `STALLED_REQUEST_MS` if the close's pace changes.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs at `main` and at the head.

**Sources.** The branch at 1f3ee2760b, on `main` 79d2e68cd3, and its diff, read on 2 December 2026; runs on Windows 11 and Linux x64 machines.

</details>
