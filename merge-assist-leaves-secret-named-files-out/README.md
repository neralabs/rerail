# Merge Assist leaves a secret-like file's lines out of its conflicts

For [pull request #1319](https://github.com/neralabs/rerail/pull/1319), head db8a66ec8c. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Does a Merge Assist conflict in a secret-like file now leave out the file's lines, while every other file's conflict keeps both hunks?**

**We recommend:** approve: the new case fails over `main`'s source and passes at this head on Linux x64 and Windows 11, and five changes to its deciding lines each fail it on both.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 213 lines in 6 files: 60 ship, 153 are tests and text | Low risk. No high-risk path; the automated reviewer and CI decide. | Nothing. #1295 and #1298 share one document; each merges cleanly. | 4 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Conflict keeps file lines | A secret-like file's text is not stored _(docs)_ | A conflict keeps its lines _(test case, CLI runs)_ | Closes the gap. |
| T15 names the note | Hunks reach the agent in a note _(docs)_ | The tools hand over whole hunks _(code read, new case)_ | Closes the gap. |

Found on 1 December 2026 by a case of the repository's tests and the built CLI with a real daemon, on Linux x64.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Conflict keeps file lines | `docs/privacy.md`, "Secret-like files". At `main`, `overlapConflict` in `src/runtime/merge-assist/conflict-detect.ts` built both sides' hunks (`hunkText`) and the title's symbol (`enclosingSymbol`) for every contested file and stored them; `merge_assist_get` and `merge_assist_scan` return what is stored. | `overlapConflict` checked no file name: it built `hunkText` for both sides and `enclosingSymbol` for the title of every contested file, `.env` and `config/secrets.yaml` included. |
| T15 names the note | `docs/threat-model.md`, T15, "Other people's text". `conflictNote` in `src/engine/merge-assist/conflict-note.ts` carries no hunk; `merge_assist_get` and `merge_assist_scan` hand both hunks to the agent whole. | T15 names the note as the way hunks reach the agent; the two MCP tools hand them over whole, and the storage table said every conflict keeps its hunks. |

</details>

## 3. Where to look

1. **Read first**, 4 min: `conflict-detect.ts`: `quotedText`, `theirSide`, `mySide`, `overlapConflicts`. Does every path that builds a hunk or a symbol go through `quotedText`?

**Then skim**, 3 min: One case calls both MCP tools over real Git, for another branch and another checkout's edit; a control file keeps both hunks.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. secret files, low risk: independent review does not hold yet, rules scan: nothing new holds with a limit. CI at this head holds with a limit for every change.">

One change, low risk: a secret-like file's conflict keeps no lines. Start at `quotedText`.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| secret files | independent review | No independent review of this head yet. |
| secret files | rules scan: nothing new | The reviewer's rules built from `main` f894e93454 over the change: 0 new findings, no function over 2. The published Rerail cannot load `main`'s rule pack. |
| secret files | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. The pre-commit check's lint and type-check pass. |

</details>

## 5. The changes

**Secret-like files' lines left out**, low risk: A `.env` conflict kept both sides' lines at `main`; now it holds none and says why.

<details><summary><b>6. The decisions</b></summary>

**Where are a secret-like file's lines left out?**

**We chose** at detection, so the store, the card, the CLI, the hook command and both tools get none. **Would change our mind:** A maintainer's word that the person's card should keep the diff for such a file.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| At detection, for every surface **(chosen)** | No line of the file in `rerail.sqlite`, the card, the CLI, the hook command or the MCP tools. | The card shows no diff for such a file; the person opens the file to see both sides. | Nothing: the conflict's schema already allows a null hunk, and its id and question do not change. |
| In the two MCP tools' answers only | The person keeps the diff on the card and in the CLI. | The lines stay in `rerail.sqlite` and reach the hook command. | The secret-like file rule `docs/privacy.md` states. |
| Words only: T15 names the tools | Nothing changes in what is stored or shown. | Merge Assist stays the one part that keeps such a file's lines. | The secret-like file rule gains an exception. |

**Evidence.** The new case calls both tools for another branch and for another checkout's uncommitted edit; mutants that keep either hunk, keep the symbol or drop the sentence each fail it. `checkoutPathBoundary` is the judgment a tool call naming the file meets.

</details>

<details><summary><b>7. How it fits</b></summary>

It stands alone on today's `main`: it needs no other pull request, and none needs it. #1295 and #1298 change other lines of `docs/threat-model.md`; Git merges each with this head cleanly, in either order.

</details>

<details><summary><b>8. What is not covered</b>: 4 not verified, 1 limit that stays</summary>

1. **A conflict stored by an earlier build** keeps its hunks until the next detection pass in its checkout replaces it: a session's start, an edit or a scan.
2. **A conflict's id and question** are SHA-256 prefixes over the file's path and its contested base lines, as at `main`. They quote no line; Rerail keeps such a file's pre-edit text as SHA-256 too.
3. **A file not named like one** that holds a password, such as a `config.yaml`, keeps its hunks, as at `main`.
4. **macOS** never ran; nor the dashboard card in a browser, whose code draws no diff for a null hunk.

**Limits that stay**

- The person's card shows no diff for a secret-like file's conflict: the file's name, both commits and places, and why.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs over `main`'s source and at the head, the mutants, the 30 rounds and the importers.

**Sources.** The branch at db8a66ec8c, three commits and a merge of `main` 397a8a155f, read on 1 December 2026; runs on Linux x64 and Windows 11 machines at that head and at 1a90273a91, whose source and test file are the same.

</details>
