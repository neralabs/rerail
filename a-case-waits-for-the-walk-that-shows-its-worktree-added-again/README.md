# Tests: the worktree-added-again bridge case waits for its walk

For [pull request #1403](https://github.com/neralabs/rerail/pull/1403), head 1eb1ef690e. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May the worktree-added-again bridge case settle the other session's walks before its own, so it reads its batches after the new worktree's walk?**

**We recommend:** approve it: one line and its comment in one test file; with the order a loaded Windows runner met forced, `main`'s case failed every run and passes here, on Windows 11 and Linux x64.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 6 lines in 1 file: 0 ship, 6 are the tests it changes, 0 are other tests and text | Fast. One test file: the automated reviewer can approve. | Nothing. No CI run at this head yet. | 5 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| The case's last wait | Read after the new walk _(the case's comment)_ | Read while it ran _(event lines)_ | Closes the gap. |

Found on 2 December 2026 in #1382's Windows CI, then shown on a Windows 11 machine short of memory and forced on both systems.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| The case's last wait | `test/engine/code-rule/code-rule-bridge.test.ts` at `main` c8b7680956, the case's comment: "the walk after reads the new one as new". | `WorktreeWatch.settled` (`src/engine/code-rule/worktree-walks.ts`) resolves once no walk the session asked for is timed, running or being taken; a turn asks for its walk when its folder walk ends. |

</details>

## 3. Where to look

1. **Read first**, 3 min: `code-rule-bridge.test.ts`: the end of the worktree-added-again case. Does the case still fail when the first session never reads the new worktree as new?

**Then skim**, 1 min: `WorktreeWatch.settled` in `worktree-walks.ts`, whose words the comment cites.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Settle both, low risk: independent review does not hold yet, rules scan: nothing new holds with a limit. CI at this head holds with a limit for every change.">

One change, low risk: one test file.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Settle both | independent review | No second reader has checked this head yet. |
| Settle both | rules scan: nothing new | A session that keeps, or puts back, what it saw of the removed worktree still passes, at `main` as here. |
| Settle both | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. |

</details>

## 5. The changes

**The case waits for its walk**, low risk: In the order CI met, `main` failed every run, this change none.

<details><summary><b>6. The decisions</b></summary>

**Change the case, or have the settle wait on walks another session asked for?**

**We chose** change the case: it waits on a fact, the walk the other session asked for being taken. **Would change our mind:** A product path that settles without asking for a walk first.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| The case settles the other session, then its own **(chosen)** | Both orders pass, and a session that does not read the new worktree as new still fails it. | The case names a second session's settle. | Nothing a person gets. |
| The settle also waits for a walk the session takes part in | Every caller's settle covers every walk in flight. | A subagent's stop waits on walks other sessions asked for. | A seam no person meets today changes. |
| `vi.waitFor` on the Log batch | One line. | A clock. | A slower runner fails it again. |

**Evidence.** In the forced order `main`'s case failed every run on both systems and this one passed; the event lines of 60 Windows runs at `main` tie each failure to that order.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing has to merge first: it holds today's `main` c8b7680956, merged by Git with no conflict. No open pull request changes its file; #1382, where the case showed, has since landed on `main`, and Git merges the two with no conflict.

</details>

<details><summary><b>8. What is not covered</b>: 5 not verified</summary>

1. **What the case does not catch** a session that keeps, or puts back, what it saw of the removed worktree, at `main` as here.
2. **The case-only runs** ran with memory to spare; the forced order stands for the one met only when short.
3. **Five other cases of this file** fail now and then on Windows for other causes, under the maintainers' hold of walk work; not changed.
4. **CI's runner** why it met this order in 2 of 3 attempts is not measured.
5. **macOS** never ran.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "How you tested it" holds the event lines at `main`, the forced-order runs at `main` and here, the mutants and the 30-run loops; "Decisions" holds the options.

| Where | What ran | Result |
|---|---|---|
| Windows 11 | The case 30 times beside its shard's next file at `main` 4cac056b19, twice | 0 of 30 and 17 of 30 failed, the second round with the machine short of memory; every failure in one order. |
| Windows 11, Linux x64 | The failing order forced, at `main` | 3 of 3 failed on each system, with CI's message. |
| Windows 11, Linux x64 | The failing order forced, at e2683a714f | 3 of 3 passed on each system. |
| Windows 11 | The failing order forced, at `main` c8b7680956 and at 6a360c2247 | `main`'s case failed 3 of 3 with CI's message and this change's passed 3 of 3, with the engine of `main`'s new native tree. |
| Windows 11, Linux x64 | The new line taken out, a walk reaching only askers, a worktree not new, at e2683a714f | Failed on each system. |
| Windows 11, Linux x64 | The case 30 times beside its shard's next file at e2683a714f | 60 of 60 on Windows 11, 30 of 30 on Linux x64. |
| Windows 11, Linux x64 | The whole file with this change's CI selection, 30 times at 6a360c2247 | The whole file 30 times beside this change's CI selection at 6a360c2247: 30 of 30 on Linux x64; on Windows 11 it passed in 30 of 30, and 2 runs failed in another file's case this change does not touch. |
| Windows 11, Linux x64 | The whole file beside its shard's next file at e2683a714f | 30 of 30 on Linux x64; on Windows 11, 15 of 15 on one machine and 12 of 15 on another, whose three failed runs met a machine ten times slower and three other cases of the file. |

**Sources.** The branch at 6a360c2247 and its diff against `main` c8b7680956, read on 3 December 2026. Rerail at `main` for the quoted lines. The description for the runs.

</details>
