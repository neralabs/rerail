# The file-replace give-up case counts the removal's waits

For [pull request #1334](https://github.com/neralabs/rerail/pull/1334), head 77f9d26e4c. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May the give-up case of `removeWithRetry` against a held file decide by the waits it asks for, in place of racing a 6.5 s timer?**

**We recommend:** approve it: with late waits the old case fails while the removal still gives up after its 10 waits naming the file; a removal that never gives up fails the new one.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 34 lines in 1 file: 0 ship, 34 are the tests it changes, 0 are other tests and text | Fast. Test code only: the automated reviewer's approval merges it. | Nothing. No CI run at this head yet: not pushed. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Give-up case | 10 retries, 5.5 s of waits _(code comment)_ | Kept promise failed on CI _(CI job 143007787552)_ | Closes the gap. |

Found on 1 December 2026 on `main`'s CI, then timed on Windows 11 machines.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Give-up case | `removeWithRetry`'s comment, `src/engine/file-replace.ts` at `main` 496f702a12, lines 264 to 266: "the removal is tried again {@link FOLDER_REMOVAL_RETRIES} times, 5.5 s of waits in all, then fails: on Windows with an error that names the file". | The case gives the 11 tries and every late wait one second. On a Windows 11 machine the give-up took 5,598 to 5,934 ms; with each of the 10 waits ending 100 ms late, the race was lost 5 of 5 times while the removal still gave up after its 10 waits and named the file. |

</details>

## 3. Where to look

1. **Read first**, 4 min: `file-replace.test.ts`: `promisedWaits` and the case against a held file. Can a removal that gives up too late, too early or without naming the file still pass?

**Then skim**, 1 min: The mocked give-up case takes `PROMISED_WAITS` for the same literal list.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. give-up case, low risk: independent review does not hold yet. CI at this head holds with a limit for every change.">

One change of test code. Start at `promisedWaits`, which ends the case on an 11th wait.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| give-up case | independent review | No independent review of this head yet. |
| give-up case | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. The commit hook's type-check passes. |

</details>

## 5. The changes

**Give-up case decided by its waits**, low risk: `main`'s CI failed the case after 6,691 ms; with late waits the removal still gives up as promised.

<details><summary><b>6. The decisions</b></summary>

**What decides that the removal gives up after its waits and names the file?**

**We chose** the waits it asks for, recorded through its `sleep` option, and the error it throws, since neither moves with load. **Would change our mind:** A promise about wall time that a person depends on, which no document makes for this function.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Record the waits, return at once **(chosen)** | A case that fails only when the removal asks for other waits, never gives up or names no file, in about 60 ms. | The case no longer waits in real time; the case beside it does. | Nothing a person has: only test code changes. |
| A longer timer | One edited number. | Nothing to build. | Still a clock: a runner busy enough fails any bound. |
| Record the waits and wait for real | The same facts. | 5.5 s more each run. | Nothing, but the clock adds no fact. |
| Fake timers | The waits in fake time. | The case must advance the clock between tries it cannot see. | The real `rm` completes on I/O, outside fake time. |

**Evidence.** At `main` the give-up took 5,598 to 5,934 ms over 30 runs; with each wait 100 ms late the race was lost 5 of 5 times, 50 ms late won 5 of 5. The never-give-up mutant fails the new case at once.

</details>

<details><summary><b>7. How it fits</b></summary>

It stands alone on `main` 496f702a12: it needs nothing, nothing needs it, and no open pull request changes `test/engine/file-replace.test.ts` or `src/engine/file-replace.ts`.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 1 smaller gap, 2 limits that stay</summary>

1. **macOS** never ran; the case runs on Windows alone.
2. **The whole `npm test`** not run at this head; this pull request's CI runs it.

**Smaller gaps**

- **Other cases on a wall clock** the same shape with more room in `remove-folder.test.ts` and in this file's release case; listed in the description, not changed.

**Limits that stay**

- The case runs on Windows alone, as at `main`: elsewhere deleting an open file succeeds.
- The mocked give-up cases of this file would loop without end under a removal that never gives up; this change leaves them as they are.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs at `main` and at the head.

**Sources.** The branch at 77f9d26e4c, on `main` 496f702a12, and its diff, read on 1 December 2026; `main`'s CI log; runs on Windows 11 machines.

</details>
