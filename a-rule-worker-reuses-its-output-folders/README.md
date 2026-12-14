# Rule checks: keep fewer old results in memory across edits

For [pull request #1664](https://github.com/neralabs/rerail/pull/1664), head e8e1ae192fed. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**When can a rule worker reuse an output folder?**

**We recommend:** release the old results between checks and reuse the folder only after removal also succeeds.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 632 lines in 15 files: 279 ship, 353 are tests and text | Maintainer review. Check which records disappear before reuse. | Full test suite. The 30 rounds covered selected files only. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Old results | Forget retired outputs _(Rule checks)_ | Old records survived _(Worker records)_ | Closes the gap. |

The same worker checked 40 edits in 20 worktrees.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Old results | The native session keys output records by path. | Each edit sent a new path. Removing files did not tell the engine to release its records. |

</details>

## 3. Where to look

1. **Read first**, 1 min: Release in `rr-session.ts`. What happens if the engine refuses release?
2. 3 min: Follow release through `rr-local-pool.ts`, `rr-messages.ts`, `rr-child-process.ts`, `rr-child.ts`, `native.ts`, `rr_host/session.rs`, `corpus/session.rs` and `observe.rs`.

**Then skim**, 1 min: Read the sibling and failed removal cases.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Output reuse, medium risk: Windows 11: no new failure does not hold yet. CI at this head does not hold yet for every change.">

These tests count keys and paths. They do not measure memory use.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Output reuse | Windows 11: no new failure | A short replay does not establish the cost of simultaneous edits. |
| Output reuse | CI at this head | No CI result at this commit. |

</details>

## 5. The changes

**Release old results before reuse**, medium risk: If no path is clean, the next check gets a new one.

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

Both merge cleanly in native.ts. Git could not merge #1565 in nine unrelated files. #1587 merges cleanly in rr-session.ts.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 1 limit that stays</summary>

1. **File observer** Observer::open drops from 8 paths to 7, above the complexity limit of 6. Split the existing journal setup in a separate refactor.
2. **Worker exit** A simulated refusal tests worker shutdown and a queued check that never starts. It does not force a native release failure.
3. **Memory and hook waits** A 40-edit replay does not establish sustained memory savings or the cost of simultaneous checks.

**Limits that stay**

- If cleanup falls behind or fails, the worker can need more paths. There is no fixed cap.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The change starts at cb77ec29322e. Only two test files changed between 535e58e117d6 and 75671fdd43d3. Only the release note and two decision records changed after the 30 rounds. The native and wider Linux results below predate those test edits.

| Where | What ran | Result |
|---|---|---|
| Worker tests at 75671fdd43d3 | Run the three changed test files together beside six neighbours on Linux x64 and Windows 11 x64. | Each file passed 30 of 30 rounds on both systems. Each Linux round had 101 passes and 15 skips. Each Windows round had 80 passes and two skips. |
| Native session | Retire six folders with two nested outputs each. Keep one sibling. | Both systems went from 13 stacks and written paths to one of each. |
| Warm-up | Close checkout A while A and B share the pool. | Both systems recorded A, B, A, B before the fix and A, B, B after it. |
| Worker | Run three worker test files with engines built from source. | Linux x64 passed 23 tests. Windows 11 passed 21 and skipped two. Both orders of the checkout scans passed. Sharing the checkout added an unwanted finding. |
| Release | Reword the missing capability error, name the folder in the refusal and choose the output after the release reply. | On both systems the tests accepted both messages and either clean folder. They caught a check starting after refusal, reuse while held and a third path. |
| Earlier Linux imports | Run tests importing the changed product code. | Both revisions passed 138 integration tests and skipped four. At 535e58e117d6 on Linux, 11,568 unit tests passed, 147 skipped and one failed. Codex got another writer's edit at Stop, as in #1453. That file passed on main. The full comparison remains incomplete. |
| Edit hooks | Run 40 checks across 20 worktrees on Linux x64 and Windows 11. | Each system sent 40 paths at cb77ec29322e and two at 673de698be21. This comparison predates the release call. |

**Sources.** Rust tests, Vitest and the short edit replay. The tests count records, not bytes.

</details>
