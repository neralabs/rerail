# The reference says every event keeps its node:v8 copy

For [pull request #1286](https://github.com/neralabs/rerail/pull/1286), head fb8672e9cf. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Does the reference's line on the `events` table now say what Rerail stores in each payload column, and which reads use each?**

**We recommend:** approve: the line now says what `eventRow` writes for every event and what `rerail scrub` reads, and a database made at `main` held a copy for 18 of 18 events in 5 of 5 runs.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 2 lines in 1 file: 0 ship, 2 are the tests it changes, 0 are other tests and text | Fast. One line of docs, no code. | Nothing. No CI run on GitHub yet: not pushed. | 1 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Every event's copy | Every event stored as JSON and copy _(the writer's code)_ | Docs say copy only when needed _(probe runs at main)_ | Closes the gap. |

Found on 1 December 2026 on a Linux x64 machine, in a database the built CLI, hook and daemon made.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Every event's copy | `src/runtime/session-store.ts` at 9b91ea0d97, `eventRow`: `payloadJson: stableJsonText(event.payload) ?? JSON.stringify({ encoding: "node:v8" })` and `payloadV8: serialize(event.payload)`. Every insert takes its row from `eventRow`. | `docs/reference.md` line 158 came with #425 (1615adceaa) and is in every release from 0.1.1 to 0.2.2. The writer has stored the copy for every event since #1 (042d82ebb2). No placeholder text was found: every payload of those sessions had a JSON form. |

</details>

## 3. Where to look

1. **Read first**, 3 min: `reference.md`: the `events` line under "Schema, access and columns". Does it match `eventRow` in `session-store.ts` and `scrubbedPayload` in `scrub-cli.ts`?

**Then skim**, 1 min: Nothing else changes: no code, test or release note.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. events line, low risk: fails without the fix holds with a limit, independent review does not hold yet, Windows 11: no new failure holds with a limit. CI at this head holds with a limit for every change.">

One change, low risk: one line of the reference; the product is as it was.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| events line | fails without the fix | No test reads the docs; the runs at `main` in the evidence part show the old line false. |
| events line | independent review | No independent review of this head yet. |
| events line | Windows 11: no new failure | Windows 11 not run: the event writer and the scrub's read take no branch by platform. |
| events line | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. |

</details>

## 5. The changes

**The events line says the copy**, low risk: At `main`, every event a Claude Code session wrote held a `payload_v8` copy; the line said some did.

<details><summary><b>6. The decisions</b></summary>

**Should the line change, or the writer, to match the other?**

**We chose** the line: the writer has stored the copy for every event since the first release, and the scrub reads it. **Would change our mind:** A maintainer who wants the copy written only for payloads with no JSON form, which is a change of what is stored.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Say what is stored and which reads use it **(chosen)** | A line true at every release from 0.1.1. | One line of docs. | Nothing. |
| Write the copy only when the payload has no JSON form | No second copy of a payload that has a JSON form, as the old line says. | A change to the writer and the scrub, with its own issue and tests. | Every database written so far still holds the copies. |

**Evidence.** At `main`, every event of each run's database held a copy, and `rerail scrub` reads the copy before the JSON text.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing has to merge first: one commit on `main` 9b91ea0d97, and nothing waits on it. #1166, #1196, #1197, #1260 and #1275 change other lines of `docs/reference.md` and merge with it cleanly.

The pull request stands on main at 9b91ea0d97; nothing else has to merge first, and nothing waits on it.

**The trial merges.** Git's trial merges of this head: with `main` 9b91ea0d97, #1166, #1196, #1197, #1260 and #1275, no Git merge conflict. #1268 has a Git merge conflict in `docs/reference.md` near line 907 and in `src/cli/rule-draft.ts` with `main` alone; with this change it is the same conflict, and line 158 is not in it.

</details>

<details><summary><b>8. What is not covered</b>: 1 not verified, 1 limit that stays</summary>

1. **Windows 11 and macOS** not run: the writer and the scrub's read take no branch by platform.

**Limits that stay**

- A database edited by hand can hold an event with no copy; the line says what Rerail writes.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs at `main` and at this head.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | The built CLI, a real daemon and a Claude Code session through the built hook at `main`; the rows counted | 5 of 5 runs: 14 of 14 events of the hook's session and 18 of 18 in the database with a copy, 0 placeholders. |
| Linux x64 | The same steps once at this head | All 14 events of the hook's session and all 18 in the database with a copy, 0 placeholders; `rerail scrub` exit 0, then 0. |
| Linux x64 | The repository's pre-commit check at this head | Passed: `npm run check`, `check:ui-tokens`, `check:reference` and the release-note check. |

**Sources.** The branch at fb8672e9cf and its diff against `main` 9b91ea0d97, read on 1 December 2026; runs on Linux x64 machines.

</details>
