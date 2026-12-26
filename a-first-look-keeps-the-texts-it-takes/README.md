# Daemon: a new worktree with no commit costs far less memory

For the pull request of branch `JeanFrancoisGagne/a-first-look-keeps-the-texts-it-takes`, not opened yet, head 9643bdf8fe89. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should a new worktree's first look ask Git's listing before it reads the files, and keep the text only of those a session takes?**

**We recommend:** yes; an edit undone while Git lists the worktree goes unseen, and after a commit every text is still held.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 365 lines in 8 files: 187 ship, 178 are tests and text | Bug fix. No high-risk path; performance with no visible change. | Nothing. The first part of #1914 is in main. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Texts a look holds | Text only of edits _(code comment)_ | Every text kept _(Linux probe, #1914)_ | Closes the gap. |

Measuring an agent's new worktree at three file sizes on a 16-core Linux x64 machine, 24 December 2026.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Texts a look holds | At main, `code-rule-bridge.ts:620-623`, `observedText`: `A walk reads every file it holds no digest for, such as each file of a worktree it walks first, and text of those would be a string per file that nothing reads.` | Every file of a worktree Git added is stamped since the session opened, and `listedFor` asked Git which files hold `HEAD`'s text only after the read had kept each text. |

</details>

## 3. Where to look

1. **Read first**, 5 min: `worktree-walks.ts`: `OwnListing`, `firstListing` and `#firstListing`. Is the listing asked once, before any file it judges is read?
2. 3 min: `code-rule-bridge.ts`: `listedBeforeRead`, `readText`, `#firstSightTakes`.

**Then skim**, 2 min: Check the cases, the edited put-back case and the release note.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Texts held, medium risk: Windows 11: no new failure holds with a limit. CI at this head holds for every change.">

Start with worktree-walks.ts, then code-rule-bridge.ts and the cases.

<details><summary>Each half mark's limit</summary>

| Change | Check | It holds with this limit |
|---|---|---|
| Texts held | Windows 11: no new failure | After a commit Git gives no listing, and every text is still held. |

</details>

## 5. The changes

**List before the read**, medium risk: The look kept every new file's text until Git's listing; now Git lists first, and only taken files keep it.

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

It follows the first part of #1914, which is in main. #1744 shares three files with this change, which merge cleanly; it conflicts with main itself elsewhere.

Built on main, which holds the first part of #1914. Merges cleanly, in the files they share, with #1744.

**Shared files.** Three changes of ours not yet open change code-rule-bridge.ts too; each merges cleanly with this one.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 2 limits that stay</summary>

1. **Other looks** Every changed text is still held after a commit (450 MB at 11,000 files of 40 KB), a failed listing, or a branch switch in a known worktree.
2. **macOS** never ran.
3. **Memory** Measured on Linux before the last test commits.

**Limits that stay**

- An edit undone while Git lists the worktree is not recorded; main recorded it.
- Four rare kinds of file are read again as the session takes them.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

See How you tested it for each run.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | Main, two runs | 11,000 files of 40 KB, added with no commit: 284 to 789 and 285 to 789 MB. |
| Linux x64 | This branch, two runs | The same: 286 to 340 and 287 to 355 MB, each file read once. |

**Sources.** The description's memory table: one daemon a run on a GitHub Linux runner, main and this branch in turn.

</details>
