# The status budget case reads the held process

For [pull request #1351](https://github.com/neralabs/rerail/pull/1351), head 0b079e9327. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May the status budget case check that the process holding the output still runs when the render answers, rather than timing it against 5 s?**

**We recommend:** approve it: with the render three times slower the old case fails while the render keeps its budget; one that waits for the pipe fails the new one.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 39 lines in 1 file: 0 ship, 39 are the tests it changes, 0 are other tests and text | Fast. Test code only: the automated reviewer's approval merges it. | Nothing. No CI run at this head yet: not pushed. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Budget case | Answer at the 2 s budget _(code comment)_ | Timed against a bound _(Windows 11 runs)_ | Closes the gap. |

Found on 2 December 2026 by running the case with its work three times slower against its bound, on Windows 11.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Budget case | `runClaudeStatus`, `src/hosts/claude/claude-status.ts` at `main` 79d2e68cd3: "A process the command started can hold stdout open past the kill ...; the budget holds without waiting for it to let go". | The render took 2,020 to 2,025 ms; the bound held the work only three times over. |

</details>

## 3. Where to look

1. **Read first**, 3 min: `claude-status.test.ts`: the budget case and `runs`. Can a render that waits for the pipe still pass?

**Then skim**, 1 min: The case before it reads `runs` in place of its own copy.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. budget case, low risk: independent review does not hold yet. CI at this head holds with a limit for every change.">

One change of test code. Start at the budget case, which reads the held process.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| budget case | independent review | No independent review of this head yet. |
| budget case | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. The commit hook's type-check passes. |

</details>

## 5. The changes

**Budget case reads held process**, low risk: The render took 2,020 to 2,025 ms: the bound held three times that work, no more.

<details><summary><b>6. The decisions</b></summary>

**What shows the render did not wait for the output another process holds?**

**We chose** that process still runs when the render answers, since the pipe closes only once it exits. **Would change our mind:** A render that ends such a process itself, which the product's comment says it does not do.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| The held process still runs **(chosen)** | A case that fails only when the render waits for the pipe. | One process id read from a file the command writes. | Nothing a person has: only test code changes. |
| A longer bound | One edited number. | Nothing to build. | Still a clock. |
| Fake timers | The budget in fake time. | The prior command is a real process. | Its start and end stay outside fake time. |

**Evidence.** With the render's budget at 6 s, `main`'s case failed 5 of 5 and this head's passed 5 of 5 on Windows 11.

</details>

<details><summary><b>7. How it fits</b></summary>

It stands alone on `main` 79d2e68cd3: it needs nothing, nothing needs it, and no open pull request changes `test/hosts/claude/claude-status.test.ts` or `src/hosts/claude/claude-status.ts`.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 1 smaller gap, 1 limit that stays</summary>

1. **macOS** never ran.
2. **The whole `npm test`** not run at this head; this pull request's CI runs it.

**Smaller gaps**

- **Other cases on a wall clock** the case before it keeps its 5 s wait for the ended tree to go; it waits on a fact with a bound.

**Limits that stay**

- The case reads one process id that the prior command writes to the case's own folder.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs at `main` and at the head.

**Sources.** The branch at 3643fc4e06, on `main` 79d2e68cd3, and its diff, read on 2 December 2026; runs on Windows 11 and Linux x64 machines.

</details>
