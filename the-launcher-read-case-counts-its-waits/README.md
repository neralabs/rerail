# The launcher read case counts its waits

For [pull request #1347](https://github.com/neralabs/rerail/pull/1347), head dbceda9b59. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May the launcher read case decide by the waits its two reads set after each launcher exits, rather than timing them against 3 s?**

**We recommend:** approve it: with every timer 1 s late the old case fails while each read still answers on its 500 ms wait; a read that waits longer or for the close fails the new one.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 22 lines in 1 file: 0 ship, 22 are the tests it changes, 0 are other tests and text | Fast. Test code only: the automated reviewer's approval merges it. | Nothing. No CI run at this head yet: not pushed. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Launcher read case | Answer at the wait after exit _(code comment)_ | Timed against a bound _(Windows 11 runs)_ | Closes the gap. |

Found on 2 December 2026 by running the case with its work three times slower against its bound, on Windows 11.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Launcher read case | `settleWhenDone`, `src/engine/git.ts` at `main` 79d2e68cd3: "Calls `settle` once `child` fails to start, its output closes, or {@link EXIT_DRAIN_MS} after it exits once ended, whichever comes first". | Each read answers on its own wait after its launcher exits; the two took 1,046 to 1,060 ms, a third of the bound. |

</details>

## 3. Where to look

1. **Read first**, 3 min: `child-process.test.ts`: the launcher read case. Can a read that waits longer after the exit, or for the close, still pass?

**Then skim**, 1 min: The stand-in launcher above the case is as at `main`.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. launcher case, low risk: independent review does not hold yet. CI at this head holds with a limit for every change.">

One change of test code. Start at the case, which records the reads' waits.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| launcher case | independent review | No independent review of this head yet. |
| launcher case | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. The commit hook's type-check passes. |

</details>

## 5. The changes

**Launcher read case counts waits**, low risk: Two waits of the product after each exit made most of the reads. 1,046 to 1,060 ms.

<details><summary><b>6. The decisions</b></summary>

**What shows each read answered soon after its launcher's exit, without waiting for the close?**

**We chose** the waits the reads set: 500 ms after each exit, and the read answering on it. **Would change our mind:** A read that answers on something other than a `setTimeout`, which the product does not do.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Record the waits **(chosen)** | A case that fails when a read waits other than its wait after the exit. | The case names the product.s wait. | Nothing a person has: only test code changes. |
| A longer bound | One edited number. | Nothing to build. | Still a clock. |
| Fake timers | The waits in fake time. | Advancing a clock between steps the case cannot see. | The read's start awaits real work. |

**Evidence.** With every timer 1 s late, `main`'s case failed 5 of 5 and this head's passed 5 of 5 on Windows 11.

</details>

<details><summary><b>7. How it fits</b></summary>

It stands alone on `main` 79d2e68cd3: it needs nothing, nothing needs it, and no open pull request changes `test/engine/child-process.test.ts`.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 1 smaller gap, 1 limit that stays</summary>

1. **macOS** never ran.
2. **The whole `npm test`** not run at this head; this pull request's CI runs it.

**Smaller gaps**

- **The product.s wait** a change of `EXIT_DRAIN_MS` fails the case until its list changes with it.

**Limits that stay**

- The case reads `setTimeout` calls of its own process only.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs at `main` and at the head.

**Sources.** The branch at 5436e663df, on `main` 79d2e68cd3, and its diff, read on 2 December 2026; runs on Windows 11 and Linux x64 machines.

</details>
