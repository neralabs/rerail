# Daemon: committing in a new worktree holds half the memory

For [pull request #1946](https://github.com/neralabs/rerail/pull/1946), head 876016e850e8. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should a reading of Git's verdicts ask only for the file contents a verdict can read?**

**We recommend:** yes, with every verdict kept; the texts a first look holds need another change.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 149 lines in 4 files: 86 ship, 63 are tests and text | Bug fix. No high-risk path; performance with no visible change. | Nothing. #1940, which it follows, is in main. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Blobs a verdict reads | Commits write no file _(code comment)_ | Blobs read for nothing _(Linux probe, #1914)_ | Closes the gap. |

Measuring an agent's new worktree at three file sizes on a 16-core Linux x64 machine, 24 December 2026.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Blobs a verdict reads | At main, `code-rule-bridge.ts:5920-5922`, `#gitVerdicts`: `Git wrote a file that now holds exactly HEAD's blob, unless only commits moved HEAD since the last walk: a commit writes no file`; `holdsGitBlob` reads `HEAD`'s blob only `!view.committed`, the index's only `view.stopped`. | `gitRevisions` asked four revisions of every change (the index's, both stages, `HEAD`'s) whatever the reading knew before the read, and `readGitBlobs` kept every blob in one map until `#readGitVerdicts` returned. |

</details>

## 3. Where to look

1. **Read first**, 5 min: `code-rule-bridge.ts`: `readGitView`, `gitRevisions` and the readers of `view.blobs`. Does each verdict still find every blob it reads?
2. 1 min: `git.ts`: one variable's name.

**Then skim**, 2 min: Check the three cases and the release note.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Git&#x27;s blobs, medium risk: Windows 11: no new failure holds with a limit. CI at this head holds for every change.">

Start with code-rule-bridge.ts, then its cases.

<details><summary>Each half mark's limit</summary>

| Change | Check | It holds with this limit |
|---|---|---|
| Git's blobs | Windows 11: no new failure | The reversals ran at 9cbddf9342, which also holds a second change not part of this pull request. |

</details>

## 5. The changes

**Ask only blobs a verdict reads**, medium risk: A reading asked Git for four revisions of every file; now only those a verdict can read.

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

It follows #1940, which reads the branches' trees in parts, on main b5afe80861; two changes that bound a first look's texts follow it. #1744 shares three files with this change, which merge cleanly; it conflicts with main itself elsewhere.

Built on main, which holds #1940. Merges cleanly, in the files they share, with #1744.

**Shared files.** Two changes of ours not yet open change code-rule-bridge.ts too; each merges cleanly with this one.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 1 limit that stays</summary>

1. **Texts** The first look still holds every file's text: 279 to 802 MB in the issue's worktree with no commit.
2. **macOS** never ran.

**Limits that stay**

- A merge stopped in a checkout no walk has read costs one more git cat-file.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

See How you tested it for each run.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | Main, two runs | 11,000 files of 40 KB, added and committed in: 284 to 1,827 and 286 to 1,816 MB; the look took 18 s. |
| Linux x64 | This change, two runs | The same: 282 to 908 and 284 to 910 MB; the look took 13 s. |

**Sources.** The description's memory table: one daemon a run on a GitHub Linux runner, main and this change in turn.

</details>
