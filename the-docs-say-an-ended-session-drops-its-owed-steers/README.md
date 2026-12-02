# The in-session page says what a session's end does with owed steers

For [pull request #1343](https://github.com/neralabs/rerail/pull/1343), head 21916b5c24. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Does the in-session page now say what a session's end does with the steers it still owes, and what Claude Code's end hook waits for?**

**We recommend:** approve: two sentences say what `main` does, as runs on Linux x64 and Windows 11 and the runtime's own test show.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 2 lines in 1 file: 0 ship, 2 are the tests it changes, 0 are other tests and text | Fast. One document, no code. | Nothing. No CI run on GitHub yet: not pushed. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Owed steers at end | An end drops what is owed _(code comment)_ | No document says so _(runs at main)_ | Closes the gap. |
| Claude Code's end hook | Not written down _(our reading)_ | End hook waited 9 s _(runs at main)_ | Closes the gap. |

Found on 2 December 2026 on Linux x64 and Windows 11 machines, with a build of `main`.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Owed steers at end | `src/runtime/runtime.ts` at 06690b2c56, the `keepsOwed` field; `#owedAtClose` keeps owed steers only "when the close keeps them (`keepsOwed`); none at its end". `docs/in-session-surfaces.md`, "Wait times": "Slower checks steer at the next hook, reply or poll." | `closeSession` takes what the session owes and drops it, as `keepsOwed` is false at an end, then marks the session closed; a steer whose check ends later finds it closed, and `#placeSteer` discards it. The finding was recorded before, so the session's record keeps it. |
| Claude Code's end hook | `docs/in-session-surfaces.md` at 06690b2c56, "What follows from that" under "How Claude Code draws it". The hook's answer is waited for 30 s (`ENGINE_ANSWER_WAIT_MS`, `src/runtime/daemon-control.ts`). | The session's end reaches `closeSession` (`src/runtime/host-runtime.ts`), which awaits the code-rule bridge's close, and the bridge's close waits for the session's checks; the hook answers after that. |

</details>

## 3. Where to look

1. **Read first**, 2 min: `in-session-surfaces.md`: "Wait times" under "When a steer arrives". Do the two sentences match what `closeSession` drops and waits for?

**Then skim**, 1 min: Nothing else changes: no code, test or release note.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. end of session, low risk: fails without the fix holds with a limit, independent review does not hold yet. CI at this head holds with a limit for every change.">

One change, low risk: one document; the product is as it was.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| end of session | fails without the fix | No test reads the docs; the runs at `main` in the evidence part show what the new sentences say. |
| end of session | independent review | No independent review of this head yet. |
| end of session | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. |

</details>

## 5. The changes

**What a session's end drops**, low risk: At `main`, a steer whose check outlasted the session was dropped in 10 of 10 runs; the docs said nothing.

<details><summary><b>6. The decisions</b></summary>

**Should the page say an end drops owed steers, or should a resume get them?**

**We chose** the page: it says what `main` does, and keeping them is a product change for the maintainers to weigh. **Would change our mind:** A maintainer who wants a resumed session to get the steers its earlier part was owed.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Say what an end drops **(chosen)** | A sentence true of `main`; nothing in the product changes. | 2 lines of docs. | Nothing. |
| Keep an ended session's owed steers for a resume under the same id | A resumed session's agent hears of findings from before the end. | `#owedAtClose` keeps them at an end too, a steer that comes after the close goes to the ledger, the end hook keeps its held steers, and the runtime's test of the drop flips. | A session never resumed keeps an owed entry in its ledger; a resumed agent meets a steer about an edit from before the end. |

**Evidence.** At `main`, 10 of 10 ended sessions dropped the steer and their resume got nothing; `runtime-owed.test.ts` pins the drop.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing has to merge first: one commit on `main` 06690b2c56, and nothing waits on it. #1336 changes another line of the same "Wait times" block; Git merges the two with no conflict, in either order.

The pull request stands on main at 06690b2c56; nothing else has to merge first, and nothing waits on it.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 1 limit that stays</summary>

1. **The 30 s bound** read in the code, not run; the longest end hook in the runs took 9.0 s.
2. **Cursor, OMP and Pi** their ends go through the same close; read, not run.

**Limits that stay**

- A check still running its rules at the end is interrupted, its finding not recorded: read, not run, so the page speaks only of a finding already recorded.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | A build of `main` holding one steer 25 s; Claude Code's hooks against a real daemon; the session ends at the turn end, then resumes | 5 of 5 runs: steer dropped, resume got nothing, end hook 8.9 to 9.0 s. |
| Windows 11 | The same test | 5 of 5 runs: the same. |
| Linux x64 | `test/runtime/runtime/runtime-owed.test.ts` at this head | 19 of 19 passed, the drop at an end among them. |
| Linux x64 | The repository's pre-commit check at this head | Passed: `npm run check`, `check:ui-tokens`, `check:reference` and the release-note check. |

**Sources.** The branch at 641c071178 and its diff against `main` 06690b2c56, read on 2 December 2026; runs at `main` 90edcd850d, whose `src/` is the same.

</details>
