# Daemon: restored files among many branches cost less memory and time

For the pull request of branch `JeanFrancoisGagne/the-branch-check-asks-in-parts`, not opened yet, head 93ff2a7fe3b7. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should the branch check read each branch tree once, whole, instead of asking Git about each file at each tip?**

**We recommend:** yes, with every answer kept; whether a new worktree's files are checked stays with the maintainers.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 597 lines in 8 files: 330 ship, 267 are tests and text | Bug fix. No high-risk path; performance with no visible change. | Review. CI and 30 rounds passed on Linux and Windows. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Branch check | Text Git holds looked up _(code comment)_ | Files x tips held at once _(Linux probe)_ | Closes the gap. |

Measuring a restore and a new worktree's first walk with 3,800 branch tips on Linux x64, after a laptop's daemon ran out of memory.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Branch check | At main, `code-rule-bridge.ts:6020-6024`: `only text the repository already holds as an object is looked for in the branches: new text, which most edits write, costs one cat-file --batch-check and no branch is read`. | One string for every file and tip, one input, every answer kept and split, and a map of the answers, all held at once. |

</details>

## 3. Where to look

1. **Read first**, 7 min: `git.ts`: `gitBranchTips`, `gitHeldAtTips` and the walk under it, `readTrees`, `TreesAsked`. Is a file held exactly when a tip holds one of its ids, with each tree read once?
2. 1 min: `code-rule-bridge.ts`: `#restoredFromBranches`.

**Then skim**, 2 min: Check the seven cases and the release note.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Branch check, medium risk: Windows 11: no new failure does not hold yet. CI at this head does not hold yet for every change.">

Start with git.ts, then its cases.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Branch check | Windows 11: no new failure | The figures are Linux's; on Windows Server 2025 the suite and 30 rounds passed. |
| Branch check | CI at this head | Check the Windows job runs the changed test files at this head. |

</details>

## 5. The changes

**Read each tree once**, medium risk: The check asked Git each file at each tip; now it reads each branch tree on the files' paths once.

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

This head holds main df102153af. #1744 changes code-rule-bridge.ts, git-and-sessions.test.ts and bridge-harness.ts; all three merge cleanly with this change.

Built on main. Merges cleanly with main; with #1744 the two shared files merge cleanly.

**Shared files.** #1717 (ours, draft) changes git.ts and already conflicts with main there, in one place this change does not add to.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 1 limit that stays</summary>

1. **Windows** The whole suite and 30 rounds of both test files passed on Windows Server 2025. Windows 11 did not run, and the figures are Linux's.
2. **A folder every branch changed** A file no branch holds is found by reading each distinct tree of its folder whole; where every branch changed that folder, those trees are as many as the branches.
3. **A new worktree's files** Whether the files a new worktree brings should be checked at all decides who wrote them; that stays with the maintainers.

**Limits that stay**

- Past Git's 10 s limit a file no tree read held reads as not restored, as on main.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

See Before and after for the numbers and How you tested it for each run.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | Main | 300 files no branch holds beside 3,800 tips: Git ended at its 10 s limit, memory 227 to 787 MB, another session waited 1.1 s; a 1,500-file restore took the daemon to 2,658 MB. |
| Linux x64 | This change | The same 300 files: 7,600 trees read in 0.52 s of Git, memory 225 to 279 MB, no hold of the daemon's thread; the 1,500-file restore read 366 trees in 9 ms. |

**Sources.** Issue #1890 records main's first figures; every row here comes from one run of the same probes on one host, the three builds in the same hour.

</details>
