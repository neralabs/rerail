# Tests: the hook cases read every answer up to the Stop

For [pull request #1397](https://github.com/neralabs/rerail/pull/1397), head 54c8de054e. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May the Claude Code hook cases read each steer in every answer to its edit's agent up to the `Stop`, `PreToolUse` and `SubagentStop` included?**

**We recommend:** approve it: one test file and one record sentence; with one steer late, `main`'s first case failed every run and passes here, on Linux x64 and, with a pause before its third edit, Windows 11.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 111 lines in 2 files: 0 ship, 108 are the tests it changes, 3 are other tests and text | Fast. Tests and one record sentence: the automated reviewer can approve. | Nothing. No CI run at this head yet. | 6 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| The steered reads | Every answer to turn end _(the file's comment, docs)_ | PreToolUse answers left out _(late-steer runs)_ | Closes the gap. |
| A subagent's steer | A subagent's steer at its stop _(docs)_ | No case sent the stop _(late-steer runs)_ | Closes the gap. |
| The decision record | The record says where _(a decision record)_ | It names the old read _(reading)_ | Closes the gap. |

Found on 1 December 2026 in the pack rules cases' fix, then shown with a late steer on Linux x64 and Windows 11.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| The steered reads | `integration/claude-hook-rules.test.ts` at `main` 6010a3f8c1: `writeTooComplex` returns only the `PostToolUse` answer. `docs/in-session-surfaces.md`: "Slower checks steer at the next hook, reply or poll." | `src/runtime/runtime.ts`: an edit's result waits `HOOK_EDIT_CHECK_MS` (1 s) for its check; while a check is overdue, `waitsBehind` makes later results answer at once, so the next steer rides the session's next answer, often the next edit's `PreToolUse`. |
| A subagent's steer | `docs/attribution-registry.md`, C6: "A steer goes to the agent the change is attributed to, at that agent's next call or its `SubagentStop`." `integration/claude-hook-rules.test.ts` at `main` 348c37acfc sends no `SubagentStop`. | Since #1295, `src/runtime/runtime.ts` `#collectPendingSteers` gives an answer only the steers of the agent it answers, so a subagent's late steer waits for that subagent's next call or stop, which no case sent. |
| The decision record | `docs/final-shape/decisions/0727-a-checkouts-rerail-rules-check-each-edit-in-a-resident-session.md`, "Checked". | #1336 moved the reads and left the sentence. |

</details>

## 3. Where to look

1. **Read first**, 5 min: `claude-hook-rules.test.ts`: `sessionHook`, `answersFrom`, `expectSteeredByStop` and `endSubagent`. Does each read still fail when a steer never reaches the agent by its turn's end?

**Then skim**, 1 min: The eight-subagent read, through `expectSteeredByStop`, and the record's one sentence.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Every answer, low risk: independent review does not hold yet, rules scan: nothing new holds with a limit. CI at this head holds with a limit for every change.">

One change, low risk: one test file and one record sentence.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Every answer | independent review | No second reader has checked this head yet. |
| Every answer | rules scan: nothing new | The reviewer's rules over the diff: no new finding, none existing in the changed files, from Rerail built from `main`; the published 0.1.1 cannot load `main`'s pack. |
| Every answer | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. |

</details>

## 5. The changes

**Every answer kept to the Stop**, low risk: With one check late, `main` failed every run, this change none.

<details><summary><b>6. The decisions</b></summary>

**Keep every answer with its session, or have each edit return both of its answers?**

**We chose** keep every answer with its session and agent: a late steer rides that agent's next hook, so a fact decides. **Would change our mind:** A maintainer who wants one helper for both hook test files; a later change can move it to `integration/support/`.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Each session's answers kept beside it, filled by one function **(chosen)** | Every hook call of the helpers counts, and no session record changes. | A table beside the sessions. | Nothing a person gets. |
| A field on each session | The answers live in the session record. | Nine session literals change. | The two worktree cases change too. |
| Each edit returns both of its answers | No kept table. | Each read builds its own list. | A hook between an edit and its `Stop` is missed again. |

**Evidence.** With one steer 4 s late, the next edit's steer rode the third edit's `PreToolUse` and `main`'s read failed every run; here it passed. With no `PreToolUse` answer kept, the case failed.

**Send each subagent's `SubagentStop`, or read its steer up to the session's `Stop`?**

**We chose** send it, as Claude Code does: since #1295 it is the last answer a subagent's steer can ride. **Would change our mind:** A `SubagentStop` that no longer waits for the session's edit checks; a case would then read the subagent's next call.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Each case ends each subagent it starts **(chosen)** | Each subagent's steer is read up to its own stop, as Claude Code runs a subagent. | One more hook event per subagent in four cases. | Nothing a person gets. |
| Read a subagent's steer up to the session's `Stop` alone | No change to the cases. | None to write. | The read ends where the steer never goes: a late one fails the case. |

**Evidence.** With each subagent's steer 4 s late on Linux x64, the whole file passed 2 of 2; with one case's `endSubagent` call removed, that case failed 2 of 2, for the first, eight-subagent and restart cases.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing has to merge first: the head holds today's `main` c8b7680956, merged with no conflict. #1375 changes both files: the second to land resolves one comment, keeping this change's words with `RUN_END_WAIT_MS`.

**#1295's case and #1375's conflict.** #1295 added a case to this file; the merge passes its writer to `expectSteeredByStop`, so it reads the same two answers as on `main`. #1375 renames `HOOK_TURN_END_WAIT_MS` to `RUN_END_WAIT_MS` in the comment above `expectSteeredByStop`, which this change rewrites: Git meets a conflict there and merges the decision record with none. Under #1375 a subagent's stop still waits for the session's edit checks, so the cases' `SubagentStop` reads hold.

</details>

<details><summary><b>8. What is not covered</b>: 6 not verified</summary>

1. **The late subagent steer** was placed in each case on one system: the VS Code case's on Windows 11, the other three on Linux x64.
2. **Windows 11 with the late steer alone** failed 1 of 2 runs at `main`; a red every run needs a 6 s wait before the third edit.
3. **A steer handed to another subagent** was not placed by a patch.
4. **The pack rules file** has the same gap until its own change lands.
5. **CI's slow check** is not measured.
6. **macOS** never ran.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "How you tested it" holds the late-steer runs at `main` and here, the mutants and the whole-file runs; "Decisions" holds the options.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | The `main_edit.py` steer 4 s late, at `main` 6010a3f8c1 | 2 of 2 failed at line 391; the `subagent_edit.py` steer rode the third edit's `PreToolUse` each run. |
| Windows 11 | The same, with a 6 s wait before the third edit, at `main` | 2 of 2 failed; both steers rode the third edit's `PreToolUse`. |
| Windows 11, Linux x64 | The same late steer at 2f14f3bbca | 3 of 3 passed on each system. |
| Windows 11, Linux x64 | No `PreToolUse` answer kept, at 2f14f3bbca | 2 of 2 failed on each system. |
| Linux x64 | The `subagent_edit.py` steer 4 s late at be2e698932, which sent no `SubagentStop`; each subagent's steer 4 s late at 1f45908f5e, then each case's `endSubagent` call removed alone | 2 of 2 failed at be2e698932; at 1f45908f5e the whole file passed 2 of 2, and the first, eight-subagent and restart cases each failed 2 of 2 without their call. |
| Windows 11 | The VS Code case's subagent steer 4 s late at 1f45908f5e; then its `endSubagent` call removed | 2 of 2 passed; 2 of 2 failed without the call, at the `vscode_subagent_edit.py` read. |
| Linux x64, Windows 11 | Every steer handed to the session's own agent, the cases that start a subagent, at e1d0ec0602 and at the head 54c8de054e | 2 of 2 passed at e1d0ec0602 and 2 of 2 failed at the head, on each system, each case at its subagent's read. |
| Linux x64, Windows 11 | The whole file at 1f45908f5e, at e1d0ec0602, the merge of today's `main`, and at the head 54c8de054e: 30 runs each | 30 of 30 on Linux x64 and 30 of 30 on Windows 11, at each of the three. |

**Sources.** The branch at 2f14f3bbca and its diff against `main` 6010a3f8c1, its merge of `main` 348c37acfc at be2e698932, 1f45908f5e, e1d0ec0602, the merge of today's `main` c8b7680956, and its head 54c8de054e, read on 3 December 2026. Rerail at `main` for the quoted lines. The description for the runs.

</details>
