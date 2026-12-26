# Tests: twelve cases read a steer up to the turn's end

For [pull request #1957](https://github.com/neralabs/rerail/pull/1957), head fafda60e246c. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May twelve cases take a write's steer by the turn's end, as the docs say it may come?**

**We recommend:** approve: six test files, no product code; with the check held 1.5 s, each of the twelve fails at main and passes here.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 67 lines in 6 files: 0 ship, 67 are the tests it changes, 0 are other tests and text | Bot review. Tests only; no high-risk path. | Nothing. It stands alone and merges with main cleanly. | 1 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Steer by turn's end | A steer by the turn's end _(docs)_ | Only the first second read _(CI, issue)_ | Closes the gap. |

unattributed.test.ts failed once on GitHub's Windows runner on 23 December, on a change to the dashboard and tests alone.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Steer by turn's end | docs/in-session-surfaces.md:194-197; HOOK_EDIT_CHECK_MS and RUN_END_WAIT_MS in src/runtime/runtime.ts. | The cases took the one-second wait for the promise, so a check a busy runner held longer failed them. |

</details>

## 3. Where to look

1. **Read first**, 2 min: `runtime-checkout-owners.test.ts`: the `write` helper ends the turn after each result. Does the turn's end after the first write change what the second write meets?
2. 2 min: The same join at a stop: unresolved-calls.test.ts, who-wrote-it.test.ts, provenance.test.ts, unattributed.test.ts, watched-checkouts.test.ts.

**Then skim**, 1 min: Nothing else changes.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Late steer, low risk: Windows 11: no new failure holds with a limit. CI at this head holds for every change.">

Read each case's joined answers.

<details><summary>Each half mark's limit</summary>

| Change | Check | It holds with this limit |
|---|---|---|
| Late steer | Windows 11: no new failure | No macOS run; Linux and Windows ran 30 rounds of each of the six files. |

</details>

## 5. The changes

**Steer up to the turn's end**, low risk: Twelve cases take a write's steer from its result or from the turn's end, never from the first second alone.

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

It stands alone on main. #1744 changes who-wrote-it.test.ts one line below this change, so the second to land keeps both lines by hand.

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
| Linux x64 | The check held 1.5 s, each case alone | Main fails 12 of 12; this head passes 12 of 12. |
| Linux x64 | Wrong versions of the product | Each fails the cases it should. |

**Sources.** The branch and its diff on main 5ab1579b1be3, read on 26 December 2026.

</details>
