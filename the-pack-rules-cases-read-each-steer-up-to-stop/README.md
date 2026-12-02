# Tests: two pack rules cases read each steer up to the Stop

For [pull request #1358](https://github.com/neralabs/rerail/pull/1358), head f4f6dd01c5. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May the two `.rerail` pack rules cases read each edit's steer at its own answer or a later one, up to the turn's `Stop` answer?**

**We recommend:** approve it: one test file; with one edit's steer placed 4 s late, each of the five reads fails every run at `main` and the cases pass here, on Windows 11 and Linux x64.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 80 lines in 1 file: 0 ship, 80 are the tests it changes, 0 are other tests and text | Fast. Tests only: the automated reviewer can approve. | Nothing. No CI run at this head yet. | 5 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| The first case's reads | Each edit is steered _(a test's name, docs)_ | One slow check fails its read _(late-steer runs)_ | Closes the gap. |
| The node pack case | The import rule steers _(a test's name)_ | A slow check fails the read _(late-steer runs)_ | Closes the gap. |

Found on 1 December 2026 in a search for reads on #1309's wait, then shown with late steers on Windows 11 and Linux x64.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| The first case's reads | `integration/rerail-pack-rules.test.ts` at `main` 06690b2c56: `expectSteered(views, "rr-sample-assert", "views.py")` and three more reads of one answer. `docs/in-session-surfaces.md`: "Slower checks steer at the next hook, reply or poll." | `src/runtime/runtime.ts`: an edit's result waits `HOOK_EDIT_CHECK_MS` (1 s) for its check; while a check is overdue, `waitsBehind` makes each later result answer at once, so the steer rides a later answer. |
| The node pack case | `integration/rerail-pack-rules.test.ts` at `main` 06690b2c56: `expectSteered(await session.write("src/app.js", WEB_APP), IMPORT_RULE, "app.js")`. | The same one-second wait at the edit's result. |

</details>

## 3. Where to look

1. **Read first**, 4 min: `rerail-pack-rules.test.ts`: `expectSteeredByStop` and the first two cases. Does each read still fail when a steer never reaches the agent by its turn's end?

**Then skim**, 1 min: The two cases' new names and the file's opening comment: "by its turn's end", not "at its own answer".

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Steer to Stop, low risk: independent review does not hold yet, rules scan: nothing new holds with a limit. CI at this head holds with a limit for every change.">

One change, low risk: one test file.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Steer to Stop | independent review | No second reader has checked this head yet. |
| Steer to Stop | rules scan: nothing new | The reviewer's rules over the diff: no new finding, none existing in the changed file, from Rerail built from `main`; the published 0.1.1 cannot load `main`'s pack. |
| Steer to Stop | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. |

</details>

## 5. The changes

**Each steer read up to Stop**, low risk: With one check late, `main` failed every run, this change none.

<details><summary><b>6. The decisions</b></summary>

**Read each steer up to the Stop, or keep one read on its own answer?**

**We chose** up to the `Stop` answer: it waits for the turn's checks, so a fact, not a clock, decides. **Would change our mind:** A maintainer who wants this file to keep the per-answer promise end to end; that needs a seam for a check's time.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Each steer in its answer or a later one, up to the Stop **(chosen)** | Five reads pass however long a check takes within the turn's wait, and fail when a steer is lost. | Two more `Stop` hooks in the file. | No case of the file checks that a lone steer rides its own answer; `runtime.test.ts` holds that in-process. |
| Keep one read on its own answer | The per-answer promise end to end. | Nothing more to write. | That read fails whenever its one check takes over a second. |
| A longer wait for the test daemon | The same assertions as `main`. | One setting in the test. | Still a clock a slower runner beats. |

**Evidence.** With one steer 4 s late, `main`'s five reads failed every run on Windows 11 and Linux x64 and passed here. With the late steers dropped, or a `Stop` that does not wait, the cases failed.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing has to merge first: it stands on today's `main` 06690b2c56. #1304 changes the same file and #1336 makes the same change in another file: Git merges each with no conflict.

</details>

<details><summary><b>8. What is not covered</b>: 5 not verified</summary>

1. **A lone steer's own answer** is no longer checked end to end here; an in-process case holds it.
2. **The no-steer reads** stay at their own answer: a late wrong steer would not fail them.
3. **The decision record's list of checks** still says this file steers in the edit's own answer.
4. **CI's slow check** is not measured; no CI failure of this file is known.
5. **macOS** never ran.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "How you tested it" holds the late-steer runs at `main` and here, the mutants and the whole-file runs; "Decisions" holds the options.

| Where | What ran | Result |
|---|---|---|
| Windows 11, Linux x64 | Each read with its edit's steer 4 s late, at `main` 06690b2c56 | 2 of 2 failed for each of the five reads, on each system, each with `expected '' to contain '[<rule>]'`. |
| Windows 11, Linux x64 | Every steer of both sessions 4 s late, at f4f6dd01c5 | 3 of 3 passed on each system. |
| Windows 11, Linux x64 | The late steers dropped; a `Stop` that does not wait; the person's-line read at its own answers | Each failed the cases it touches. |
| Windows 11, Linux x64 | The whole file at f4f6dd01c5, 30 runs each | 30 of 30 passed on each system, 6 cases each. |

**Sources.** The branch at f4f6dd01c5 and its diff against `main` 06690b2c56, read on 2 December 2026. Rerail at `main` for the quoted lines. The description for the runs.

</details>
