# Tests: seven hook cases read each steer up to the Stop

For [pull request #1336](https://github.com/neralabs/rerail/pull/1336), head f6a1960483. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May seven hook cases read each steer at its own answer or a later one, up to the turn's `Stop` answer?**

**We recommend:** approve it: one test file and one docs sentence; with each steer placed 4 s late, six cases fail every run at `main` and pass here on Windows 11 (five of them on Linux x64).

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 107 lines in 2 files: 0 ship, 105 are the tests it changes, 2 are other tests and text | Fast. Tests and docs only: the automated reviewer can approve. | Nothing. No CI run at this head yet. | 5 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| The parallel case's steers | Each parallel edit is steered _(a test's name, docs)_ | One slow check empties the answers read _(CI run, late-steer runs)_ | Closes the gap. |
| Five lone-edit cases | A lone edit is steered _(a test's name)_ | A slow check fails five cases _(loaded runs, late steers)_ | Closes the gap. |
| The held-write case | A held write is steered _(a test's name)_ | A slow check fails the read _(CI run, loaded runs)_ | Closes the gap. |
| The turn end's wait | Turn end waits up to 30 s _(docs)_ | It waits up to 15 s _(one probe run)_ | Closes the gap. |

Found on 1 December 2026 in `main`'s CI, then on loaded Windows 11 and Linux x64 machines.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| The parallel case's steers | `integration/claude-hook-rules.test.ts` at `main` be22412548: `answers.forEach((answer, index) => expectSteered(answer, files[index]!))`. `docs/in-session-surfaces.md`: "Slower checks steer at the next hook, reply or poll." | `src/runtime/runtime.ts`: an edit's result waits `HOOK_EDIT_CHECK_MS` (1 s) for its check; while a check is overdue, `waitsBehind` makes each later result of the session answer at once, so the steer rides a later answer. |
| Five lone-edit cases | `integration/claude-hook-rules.test.ts` at `main` be22412548: `expectSteered(await writeTooComplex(session, files[0]!), files[0]!)` in the first case, and the same read in the VS Code, replaced-checkout and restart cases. | The same one-second wait. With each steer of those sessions placed 4 s late, all five failed 2 of 2 runs at `main` be22412548 on Windows 11 with `expected '' to contain '[complexity-cyclomatic-python]'`. |
| The held-write case | `integration/claude-hook-rules.test.ts` at `main` 496f702a12: `expectSteeredInOne(await runCommand(session, "toolu_after_held_write", async () => undefined), file)`, then `await endTurn(session)` outside the read. | The same one-second wait at the command's result. With the steer of that session placed 4 s late, the case failed 2 of 2 runs at `main` 496f702a12 on Windows 11 with `expected '' to contain 'held_write.py'`. |
| The turn end's wait | `docs/in-session-surfaces.md` at `main` be22412548, "When a steer arrives": "At turn end they wait for all of the turn's checks while the hook waits, up to 30 seconds". `src/runtime/runtime.ts`: `HOOK_TURN_END_WAIT_MS = 15_000`. | #1166 gave a hook host's stop one budget of 15 s for the session's edit checks and the checks no boundary waited for; the hook still waits 30 s for the answer. |

</details>

## 3. Where to look

1. **Read first**, 5 min: `claude-hook-rules.test.ts`: `expectSteeredByStop`, `expectNoSteer`, `codeRulesPending`, the seven cases. Does each read still fail when a steer never reaches the agent by its turn's end?

**Then skim**, 1 min: `docs/in-session-surfaces.md`: one sentence, the turn end's wait of 15 seconds.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Steer to Stop, low risk: independent review does not hold yet, rules scan: nothing new holds with a limit. CI at this head holds with a limit for every change.">

One change, low risk: tests and one docs sentence.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Steer to Stop | independent review | No second reader has checked this head yet. |
| Steer to Stop | rules scan: nothing new | The reviewer's rules over the diff: no new finding, none existing in the changed files, from Rerail built from `main`; the published 0.1.1 cannot load `main`'s pack. |
| Steer to Stop | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. |

</details>

## 5. The changes

**Each steer read up to Stop**, low risk: With each check 4 s late, `main` failed every run, this change none.

<details><summary><b>6. The decisions</b></summary>

**Read each steer up to the Stop, or keep one case on its own answer?**

**We chose** up to the `Stop` answer: it waits for the turn's checks, so a fact, not a clock, decides. **Would change our mind:** A maintainer who wants the file to keep the per-answer promise end to end; that needs a seam for a check's time.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Each steer in its answer or a later one, up to the Stop **(chosen)** | Seven cases pass however long a check takes within the turn's wait, and fail when a steer is lost. | Six more `Stop` hooks, one prompt hook and two support-bundle reads in the file. | No case of the file checks that a lone steer rides its own answer; `steer-strategy.test.ts` holds that on a fake clock. |
| Only the eight-subagent case, as the issue first proposed | A smaller diff. | 8 lines. | Six cases stay on the one-second clock and fail the same way. |
| Keep one case on its own answer | The per-answer promise end to end. | Nothing more to write. | That case fails whenever its one check takes over a second. |

**Evidence.** With each steer 4 s late, `main`'s six cases failed every run on Windows 11 and passed here. With the late steers dropped, or a `Stop` that does not wait, they failed. The restart case's count failed when reopened sessions did not wait for their rules.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing has to merge first: it stands on today's `main` 496f702a12, merged with no conflict. #1295 adds a case calling `expectSteered`, which this removes: Git merges the file, but it would not compile; the second to land changes that call.

</details>

<details><summary><b>8. What is not covered</b>: 5 not verified</summary>

1. **A lone steer's own answer** is no longer checked end to end here; a fake-clock case holds it.
2. **The held-write case's name** says "at the next command", which starts the check; the steer may ride the `Stop`.
3. **The no-steer reads** were not shown failing on a late wrong steer: no mutant made one.
4. **CI's slow check** is not measured.
5. **macOS** never ran.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "How you tested it" holds the late-steer runs at `main` and here, the mutants, the `Stop` probe and the whole-file runs; "Decisions" holds the options.

| Where | What ran | Result |
|---|---|---|
| Windows 11 | The held-write case with its steer 4 s late, at `main` 496f702a12 and at 3fddb527d5 | `main`: 2 of 2 failed with `expected '' to contain 'held_write.py'`. This head: 5 of 5 passed. Its late steer dropped, or a `Stop` that does not wait: 2 of 2 failed each. |
| Linux x64 | The same, and the late steer dropped, and a `Stop` that does not wait | `main`: 2 of 2 failed. This head: 5 of 5 passed. Its late steer dropped, or a `Stop` that does not wait: 1 of 1 failed each. |
| Windows 11 | The five lone-edit cases with each steer 4 s late, at `main` be22412548 and at 0525310886 | `main`: 2 of 2 failed, each case with `expected '' to contain '[complexity-cyclomatic-python]'`. 0525310886: 5 of 5 passed, and on Linux x64 the same. Each mutant failed the cases it touches. |
| Windows 11, Linux x64 | A check held 25 s, then the `Stop` | The `Stop` answered after 15.2 s without that steer. |
| Windows 11, Linux x64 | The whole file at 3fddb527d5, 30 runs each | Windows 11: 30 of 30 passed, 9 cases each. Linux x64: 30 of 30, 8 cases each. At 0525310886, before this read, Windows 11 gave 28 of 30. |

**Sources.** The branch at 3fddb527d5 and its diff against `main` 496f702a12, read on 1 December 2026. Rerail at `main` for the quoted lines. CI runs 46676763432 and 46752331754. The description for the runs.

</details>
