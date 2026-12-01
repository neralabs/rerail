# The scrubber's linear-time cases check bounds and count backtracks

For [pull request #1332](https://github.com/neralabs/rerail/pull/1332), head aca529ecb9. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May the scrubber's 18 linear-time cases decide by each rule's bounds and V8's count of its backtracks, in place of timing a megabyte?**

**We recommend:** approve it: the ".eyJ" scrub that failed `main`'s CI is linear by that count; four quadratic or rescanning mutants fail the cases on both systems; the file passes 30 of 30 on each.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 180 lines in 1 file: 0 ship, 180 are the tests it changes, 0 are other tests and text | Fast. Test code only: the automated reviewer's approval merges it. | Nothing. No CI run at this head yet: not pushed. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Linear-time cases | No pass worse than linear _(code comment)_ | Linear scrub failed on CI _(CI job 142927942325)_ | Closes the gap. |

Found on 1 December 2026 on `main`'s CI, then counted and timed on Linux x64 and Windows 11 machines.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Linear-time cases | `test/engine/secret-scrub.test.ts` at `main` cb1e5f8b3d, line 212: "Each run starts a candidate match every few characters; none may make a pass cost more than linear time." | The case times the least of five megabyte scrubs against the least of five turns of four quarter-megabyte scrubs. V8's backtrack count for every expression grows 4.000 times for 4 times the text, at most 3 a character. The runner slowed the megabyte 6 times and the quarters 2.7. With two workers on one CPU, `main`'s cases failed 2 of 10 rounds, on other runs. |

</details>

## 3. Where to look

1. **Read first**, 6 min: `secret-scrub.test.ts`: `unboundedRepetition`, `searchOverBudget`, `nextSearch`, `scrubWatchingSearches`. Can a rule do more than 16 backtracks a character, or rescan, and still pass?

**Then skim**, 2 min: The 18 runs are `main`'s; the timed procedure and its comments go.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. scrub cases, low risk: independent review does not hold yet. CI at this head holds with a limit for every change.">

One change of test code. Start at `searchOverBudget`, which decides each case.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| scrub cases | independent review | No independent review of this head yet. |
| scrub cases | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. The commit hook's type-check passes. |

</details>

## 5. The changes

**Linear-time cases decided by facts**, low risk: `main`'s CI failed the ".eyJ" case at 75.2 ms against 63.4; the scrub's count is linear.

<details><summary><b>6. The decisions</b></summary>

**What decides whether a rule's cost grows faster than the text?**

**We chose** each expression's bounds, then V8's backtrack count per search, since a count does not move with load. **Would change our mind:** A public way to read a search's work in V8, or Node dropping the intrinsic.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Bounds from the source, then V8's backtrack count per search **(chosen)** | A case that fails only when a rule can do more work a character, a rescanning rule too. | An intrinsic of V8 under `--allow-natives-syntax`, not a public API. | Nothing a person has: only test code changes. |
| A wider ratio or more turns | One edited number. | Nothing to build. | Still a clock: the runner already read a linear scrub as 2.37. |
| The bounds alone | No intrinsic. | Nothing more to build. | The JWT rule after `\b` passes, at 960 backtracks a character within its bound. |
| A matcher of our own that counts steps | A count in plain JavaScript. | A second regular expression engine to keep. | It is not the engine the scrubber runs on. |

**Evidence.** Over 4 to 32 KiB of `sk-` the unbounded look-ahead kept 1.33 backtracks a character while its time grew four times a doubling; bounded at 255 it made 84 to 86. Every case passes at a budget of 4.

</details>

<details><summary><b>7. How it fits</b></summary>

It stands alone on today's `main` cb1e5f8b3d: it needs nothing, nothing needs it, and no open pull request changes either scrubber file.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 1 smaller gap, 2 limits that stay</summary>

1. **macOS** never ran; the cases read V8 as on Linux.
2. **The whole `npm test`** not run at this head; this pull request's CI runs it.

**Smaller gaps**

- **This pull request's CI neighbours** no rounds beside the files its own CI selection runs just before and after it.

**Limits that stay**

- V8's count differs by size: the AWS secret rule makes 6.5 backtracks a character over 256 KiB and 1.6 over 1 MiB. The budget is 4 times the most any rule makes over the megabyte searched.
- The intrinsic could change in a later Node; the file then fails at its load with a SyntaxError, not silently.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs at `main` and at the head.

**Sources.** The branch at aca529ecb9, on `main` cb1e5f8b3d, and its diff, read on 1 December 2026; `main`'s CI log; runs on Linux x64 and Windows 11 machines.

</details>
