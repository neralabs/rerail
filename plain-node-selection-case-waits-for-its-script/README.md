# The repository cases of test selection decide by the script's full answer

For [pull request #1365](https://github.com/neralabs/rerail/pull/1365), head 8bae501e60. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May the three cases of `test-selection.test.mjs` that read the whole repository wait for their answer with no time limit of their own?**

**We recommend:** approve it: with the child Node started 240 s late, the case fails every run at `main` and passes here on Windows 11 and Linux x64; CI's job limit still ends a hang.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 21 lines in 1 file: 0 ship, 21 are the tests it changes, 0 are other tests and text | Fast. One test file, no product code. | Nothing. Merges with `main`; no open pull request changes its file. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| The plain Node case | The script's shards under plain Node _(test name)_ | A 230 s limit ended the script _(CI run)_ | Closes the gap. |

Found on 1 December 2026: two pull requests' Windows unit shards failed the case, neither changing a script.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| The plain Node case | `test/scripts/check/test-selection.test.mjs:192` at `main` 79753f4487. | A time limit stood for a fact the case can read: the script's exit. |

</details>

## 3. Where to look

1. **Read first**, 2 min: `test-selection.test.mjs`: `ON_THE_REPOSITORY` and the plain Node case. Is a cancelled job at 25 minutes an acceptable report for a script that hangs?

**Then skim**, 1 min: Nothing else changes.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. no limit, low risk: the first five checks hold. CI at this head holds with a limit for every change.">

One change, low risk: one test file; the selection script and every other case are as they were.

<details><summary>Each half mark's limit</summary>

| Change | Check | It holds with this limit |
|---|---|---|
| no limit | CI at this head | CI on GitHub runs at this head; the case failed two pull requests' Windows shards on 1 December. |

</details>

## 5. The changes

**The script's full answer decides**, low risk: Windows shards failed a 230 s limit; the case now waits for the script's exit and prints its error output.

<details><summary><b>6. The decisions</b></summary>

**What ends the plain Node case's script on a busy runner?**

**We chose** nothing but its own exit: no limit on the case and none on `spawnSync`. **Would change our mind:** A maintainer who prefers a failed case at a fixed time over a cancelled job when the script hangs.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| No limit; the script's exit decides **(chosen)** | No red shard from a slow runner. | 7 added and 6 removed lines in one test file. | A hang shows as a job cancelled at its 25 minute limit, not as this case failed. |
| Raise the limit again, as #962 and #1101 did | A rarer red. | One edited number. | The next slower runner or larger repository passes it again. |
| `spawn` with `await`, under vitest's limit | vitest stays responsive while the script runs. | About ten lines. | Still a limit a busy runner can pass. |

**Evidence.** vitest 5.1.0 runs a case with `timeout: 0` with no limit, and fails a synchronous case past its limit once it returns; under a 240 s late start `main` fails and the head passes on both systems.

**What does the case do when the script falls back to every shard?**

**We chose** it still fails, and prints the script's error with its output. **Would change our mind:** A maintainer who wants the script itself to exit non-zero when its selection throws.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Fail with the script's error **(chosen)** | A red that names its cause. | Two messages and one longer one. | Nothing found. |
| Pass the case on a fall-back | No red from a fall-back. | A few lines. | Hides the plain Node import failure the case is for. |
| The script exits non-zero when its selection throws | The fall-back shows in the script's own exit. | A change to `scripts/check/ci/`. | Changes what CI's select-tests job does on a failure, outside this test. |

**Evidence.** A forced throw in the script fails the case with the error in its message on Windows 11 and Linux x64; with the two checks put back, the message is the shard lines alone, as in the three earlier fall-backs.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing has to merge first: the branch holds `main` 79753f4487, and Git merges it with `main` with no conflict. No open pull request changes `test/scripts/check/test-selection.test.mjs`.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 2 limits that stay</summary>

1. **macOS** never ran.
2. **The CI failure itself** not reproduced as it happened: the runs start the child late, which is what a busy runner does to it.
3. **The earlier fall-backs** their error is not known: 3 in 60 Windows 11 runs, none in the 120 runs since.

**Limits that stay**

- A script that hangs holds its shard until the job's limit.
- The two in-process cases that share the limit never failed in a run we read.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs at `main` and at the head.

| Where | What ran | Result |
|---|---|---|
| Windows 11 | The plain Node case with the child started 240 s late, at `main` and at the head | `main`: 5 of 5 failed with ETIMEDOUT. Head: passed. |
| Linux x64 | The same, once each | `main` failed; the head passed. |
| Linux x64, Windows 11 | Each limit put back alone, under the same late start | Each fails the case on both systems, with `Test timed out in 240000ms.` and with ETIMEDOUT. |
| Linux x64, Windows 11 | The script made to throw, at the head and with the two checks put back | The head's message holds the script's error; put back, it lacks it. |
| Linux x64, Windows 11 | The file with its CI shard neighbours, 30 runs per machine | 60 of 60 on Windows 11; 30 of 30 on Linux x64. |

**Sources.** The branch at 8bae501e60 and its diff against `main` 79753f4487, read on 2 December 2026; runs on Linux x64 and Windows 11 machines.

</details>
