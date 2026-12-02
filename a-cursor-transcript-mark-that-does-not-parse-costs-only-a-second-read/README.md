# Cursor: a damaged transcript position file no longer stops recording the session

For [pull request #1370](https://github.com/neralabs/rerail/pull/1370), head 73039a5302. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May a Cursor transcript be read again from its first line when its position file does not parse, instead of every later hook failing?**

**We recommend:** approve it: the damage then costs one second read of the transcript, where it cost the rest of the session and could quote the agent's reply in `rerail status`.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 159 lines in 6 files: 65 ship, 94 are tests and text | Reviewer. No high-risk path: the automated reviewer may approve it. | Nothing. No CI run at this head yet. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Cursor transcript reading | Read the transcript, say why _(docs)_ | One damaged file stopped the session _(the issue's runs)_ | Closes the gap. |

Found on 2 December 2026: the built CLI, a real daemon and the Cursor hook over a damaged position file, on Linux and Windows.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Cursor transcript reading | `docs/reference.md`: "Rerail reads the host's JSONL transcript incrementally with a durable byte cursor". `docs/troubleshooting.md`: the `Hooks:` line names the reason. | `readState` (`src/hosts/cursor/cursor-transcript.ts`) rethrew every failure but a missing file, and `handleCursorEvent` reads the transcript before it sends the hook's own event, so each later hook met the same file and lost its event. |

</details>

## 3. Where to look

1. **Read first**, 4 min: `cursor-transcript.ts`: `readState` and `parsedState`. Is the transcript's first line the right place to go on, and is the file named once without its text?
2. 1 min: `cursor-cloud-session.ts` and `cursor-hook-adapter.ts`: the hook's name passed on.

**Then skim**, 2 min: The two cases in `cursor-transcript-state.test.ts`, one paragraph in `docs/troubleshooting.md`, and the release note.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Read again, low risk: the first five checks hold. CI at this head holds with a limit for every change.">

One change, low risk, no high-risk path.

<details><summary>Each half mark's limit</summary>

| Change | Check | It holds with this limit |
|---|---|---|
| Read again | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. |

</details>

## 5. The changes

**Position file damage costs one reread**, low risk: A damaged position file is named once by its path; the transcript is read again from its first line.

<details><summary><b>6. The decisions</b></summary>

**Where should the reader go on from when the position file does not parse?**

**We chose** The transcript's first line, as with no file: each line keeps its event id, which the daemon drops when held. **Would change our mind:** A daemon that no longer drops an event id the session holds.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| The transcript's first line **(chosen)** | No line lost: those recorded before are recorded once, the ones written since the last good hook are checked. | One more read of the transcript, by the one hook that meets the damage. | Nothing: the file's format stays. |
| The transcript's end at this hook | No second read. | The lines written since the last good hook are never checked. | Nothing. |
| The offset read out of the damaged text | No second read when the offset survived. | Trusts text the parser refused. | Nothing. |

**Evidence.** In the issue's steps at this head the session recorded the same 6 events after the damage as with none; a mutant that reads nothing again fails the new case.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing has to merge first: it holds today's `main` 83ce5a5674; #1364, #1295 and #1274 merge with it cleanly, in any order.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified</summary>

1. **A session that sends its own text** reads its transcript once more until its next prompt hook, as at `main` for a missing file.
2. **The held-steers file** is parsed the same way for every coding agent and still throws: another module's.
3. **macOS** never ran.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "How you tested it" holds the reds, the mutants, the importers and the repeats; "Decisions" holds the options.

| Where | What ran | Result |
|---|---|---|
| Both | The changed test file over `main` 83ce5a5674's source, and at this head | Over `main`'s source 1 passed, 2 failed on each system; at this head 3 passed on each. |
| Linux x64 | The issue's steps through the built CLI, a real daemon and the built Cursor hook, 5 runs of each damage | Over `main`'s source 5 of 5 hooks failed and no event was recorded after the damage, 5 of 5; at this head no hook failed, 6 events were recorded as with no damage, and the failure log named the file once with none of its text. |
| Both | Seven mutants at this head | Each failed a case on each system: 1, 1, 1, 1, 1, 2 and 2 failed. |
| Both | 30 rounds of the changed file beside its CI shard neighbours, at this head | Windows 11: 30 of 30 rounds, 26 passed a round. Linux x64: 30 of 30 rounds. |
| Both | The importers at this head and at `main` | Linux x64: 185 passed and 2 failed at this head, 183 passed and 2 failed at `main`; Windows 11: 173 passed and 1 failed at this head, 171 passed and 1 failed at `main`; each failure also at `main`, in a case that names no damaged file. |

**Sources.** The branch at 287e54a904 and its diff against `main` 83ce5a5674, read on 2 December 2026. The description for the runs.

</details>
