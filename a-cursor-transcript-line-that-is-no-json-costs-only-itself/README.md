# Cursor: a damaged transcript line no longer stops recording the session

For [pull request #1364](https://github.com/neralabs/rerail/pull/1364), head 577cd10709. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May a Cursor transcript line that is no JSON be passed over and named by its number, in place of failing every later hook?**

**We recommend:** approve it: one damaged line then costs that line's prompt or reply alone, where it cost the rest of the session and quoted the reply in `rerail status`.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 136 lines in 5 files: 74 ship, 62 are tests and text | Reviewer. No high-risk path: the automated reviewer may approve it. | Nothing. No CI run at this head yet. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Cursor transcript reading | Read the transcript, say why _(docs)_ | One line stopped the session _(the issue's runs)_ | Closes the gap. |

Found on 1 December 2026: the built CLI, a real daemon and the Cursor hook over a damaged transcript, on Linux and Windows.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Cursor transcript reading | `docs/reference.md`: "Rerail reads the host's JSONL transcript incrementally with a durable byte cursor". `docs/troubleshooting.md`: the `Hooks:` line names the reason. | `ingestCompleteLines` (`src/hosts/cursor/cursor-transcript.ts`) threw on the line, and the offset is saved only after every complete line, so each later hook met the same line before it sent its own event. |

</details>

## 3. Where to look

1. **Read first**, 4 min: `cursor-transcript.ts`: `lineRecord`, `ingestCompleteLines` and `nameSkippedLines`. Does a line that holds no record cost only itself, and does the unfinished last line still wait?

**Then skim**, 2 min: The two cases in `cursor-plugin-contract.test.ts`, one sentence each in `docs/reference.md` and `docs/troubleshooting.md`, and the release note.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Pass over, low risk: the first five checks hold. CI at this head holds with a limit for every change.">

One change, low risk, no high-risk path.

<details><summary>Each half mark's limit</summary>

| Change | Check | It holds with this limit |
|---|---|---|
| Pass over | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. |

</details>

## 5. The changes

**A damaged line costs only itself**, low risk: A damaged transcript line is named by its number, and the session's later calls, results and replies are recorded.

<details><summary><b>6. The decisions</b></summary>

**How should a passed-over line be named?**

**We chose** By its line number and a fixed reason, once, in the hook failure log that `rerail status` prints. **Would change our mind:** A reason to read the transcript's lines from its start at every hook.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Line number in the hook failure log **(chosen)** | A line a person finds in any editor, kept where `rerail status` reads it. | One more read of the transcript when a line is passed over. | Nothing: the sidecar's format stays. |
| Byte offset, as the old error gave it | No second read. | A person needs a tool to find the line. | Nothing. |
| A line count kept in the sidecar | No second read. | A new field in the sidecar. | After a downgrade the older Rerail refuses the sidecar, whose schema is strict, at every hook of the session. |

**Evidence.** The new case damages a reply's line after the first read and checks `line 2`; a mutant that counts from 0 fails it.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing has to merge first: it holds today's `main` fa99865d40; #1295, #1304 and #1274 merge with it cleanly, in any order.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified</summary>

1. **A damaged sidecar** still fails every hook of its session: where to resume needs its own decision.
2. **A write that runs into the next line** makes one line of both, and both are passed over.
3. **macOS** never ran.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "How you tested it" holds the reds, the mutants, the importers and the repeats; "Decisions" holds the options.

| Where | What ran | Result |
|---|---|---|
| Both | The changed test file over `main` fa99865d40's source, and at this head | Over `main`'s source 19 passed, 2 failed on each system; at this head 21 passed on each. |
| Linux x64 | The issue's steps through the built CLI, a real daemon and the built Cursor hook, 5 runs of each | Over `main`'s source 6 of 7 hooks failed and no call, result or reply was recorded, 5 of 5; at this head no hook failed, 2 calls and 2 results were recorded, and the failure log named the line by its number with none of its text. |
| Both | Six mutants at this head | Each failed a case on each system: 1, 1, 1, 2, 1 and 1 failed. |
| Both | 30 rounds of the changed file beside its CI shard neighbours, at this head | Windows 11: 30 of 30 rounds, 115 passed a round. Linux x64: 30 of 30 rounds. |
| Both | The importers at this head and at `main` | Linux x64: 45 passed and 2 failed at this head, 43 passed and 2 failed at `main`; Windows 11: 43 passed, 1 failed at this head, 42 passed at `main`; each failure a daemon case whose hooks name no transcript. |

**Sources.** The branch at 019b464a07 and its diff against `main` fa99865d40, read on 2 December 2026. The description for the runs.

</details>
