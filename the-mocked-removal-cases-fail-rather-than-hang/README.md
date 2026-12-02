# The mocked removal give-up cases fail rather than hang

For [pull request #1342](https://github.com/neralabs/rerail/pull/1342), head 49c4166dd4. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May the three mocked give-up cases take the bounded wait the held-file case uses, so a removal that never gives up fails them at once?**

**We recommend:** approve it: under such a removal the three cases at `main` never end and no timer of their process fires; at this head all four give-up cases fail at once.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 27 lines in 1 file: 0 ship, 27 are the tests it changes, 0 are other tests and text | Fast. Test code only: the automated reviewer's approval merges it. | Nothing. No CI run at this head yet: not pushed. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Mocked give-up cases | 10 retries, then fails _(code comment)_ | Would hang, not fail _(worker-thread run)_ | Closes the gap. |

Found on 2 December 2026 by running the cases' stand-ins against a removal with its give-up line removed, on Windows 11.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Mocked give-up cases | `removeWithRetry`'s comment, `src/engine/file-replace.ts` at `main` 79d2e68cd3: "the removal is tried again {@link FOLDER_REMOVAL_RETRIES} times, 5.5 s of waits in all, then fails". | Each case passes a wait that returns at once with no bound, so only the removal's own give-up ends it, and its loop runs in microtasks that no timer can interrupt. |

</details>

## 3. Where to look

1. **Read first**, 3 min: `file-replace.test.ts`: `promisedWaits` and the three mocked give-up cases. Can a removal that never gives up, or gives up one wait late, still pass any of them?

**Then skim**, 1 min: `recordedWaits`'s comment says why it stays in the one case a successful try ends.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. mocked cases, low risk: independent review does not hold yet. CI at this head holds with a limit for every change.">

One change of test code. Start at `promisedWaits`, which ends each case on an 11th wait.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| mocked cases | independent review | No independent review of this head yet. |
| mocked cases | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. The commit hook's type-check passes. |

</details>

## 5. The changes

**Mocked give-up cases bound their waits**, low risk: Under a removal that never gives up, the mocked cases made 524,000 tries in 4 s and never ended.

<details><summary><b>6. The decisions</b></summary>

**What ends a mocked give-up case when the removal stops giving up?**

**We chose** the count of waits it asks for, refused past the 10 it promises: no timer fires in its loop. **Would change our mind:** A case that needs more than the 10 promised waits, which none of these does.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| `promisedWaits()` in the three cases **(chosen)** | Three cases that fail at once, naming the 11th wait. | One helper's order changes: it records the refused wait. | Nothing a person has: only test code changes. |
| A case timeout | One option per case. | Nothing to build. | No timer fires while the removal loops in microtasks. |
| A wait that yields to the timer queue | The case's timeout can fire. | The case fails after its timeout, not at once. | The failure names no wait. |

**Evidence.** At `main` under the mutant: more than 524,000 tries in 4 s each, no timer fired. At this head under the same mutant: four failures at once, each naming the 11th wait.

</details>

<details><summary><b>7. How it fits</b></summary>

It stands alone on `main` 79d2e68cd3: it needs nothing, nothing needs it, and no open pull request changes `test/engine/file-replace.test.ts` or `src/engine/file-replace.ts`.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 1 smaller gap, 1 limit that stays</summary>

1. **macOS** never ran.
2. **The whole `npm test`** not run at this head; this pull request's CI runs it.

**Smaller gaps**

- **Other cases on a wall clock** this file's release case keeps its 1 s timer; it passed with every timer 100 ms late and with the release three times as late.

**Limits that stay**

- The change guards the give-up only; what each case checks after it is as at `main`.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs at `main` and at the head.

**Sources.** The branch at 619f4d9522, on `main` 79d2e68cd3, and its diff, read on 2 December 2026; runs on Windows 11 and Linux x64 machines.

</details>
