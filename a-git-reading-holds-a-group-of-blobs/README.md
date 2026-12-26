# Daemon: switching branches no longer holds all of Git's copies in memory

For [pull request #1961](https://github.com/neralabs/rerail/pull/1961), head f807cceac0ff. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should the daemon judge files and recover previous text as Git answers, one group at a time?**

**We recommend:** approve: one Git process a read as before, each group let go after use, and the same verdicts and previous texts within Git's time limit.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 535 lines in 10 files: 234 ship, 301 are tests and text | Performance. No change intended to which edits Rerail checks. | Nothing. It stands alone and merges with main cleanly. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Branch switch | Compare files with what Git wrote _(docs)_ | Held 861 MB of Git blobs _(issue #1955)_ | Closes the gap. |
| Agent rewrite | Recover only a matching previous text _(code comment)_ | Held both copies of every file _(estimate from code)_ | Closes the gap. |

On 26 December 2026, two branch switches on a GitHub Linux runner exposed the peak. Reading the code identified a second path.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Branch switch | `docs/reference.md:852` on main: "One written in the command that moved `HEAD` is measured from what Git wrote." | `code-rule-bridge.ts:398` on main collected all the copies in one map. Only one fact needs the full read: if Git cannot list unmerged entries, did a conflict write any file? |
| Agent rewrite | `code-rule-bridge.ts:6576-6577` on main: "else its Git index or `HEAD` blob, each taken only when its SHA-256 is the digest observed before the change." | `recoverFromGit` at `code-rule-bridge.ts:2419` on main read both copies for all unresolved paths into one map. Each match needs only that path's two copies. |

</details>

## 3. Where to look

1. **Read first**, 6 min: `code-rule-bridge.ts`: `readGitView`, `groupVerdicts` and `recoverFromGit`. Does each file get its own verdict and previous text before its group goes?
2. 4 min: `git.ts`: `readGitBlobGroups` and `blobGroups`.

**Then skim**, 3 min: In `git-blob-groups.test.ts`, look for the extra Git query that could hide a late verdict and the rewrite with a different source for each previous text.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Git blobs, medium risk: rules scan: nothing new holds with a limit, Windows 11: no new failure holds with a limit. CI at this head holds for every change.">

Check the stopped merge and the two sources of previous text first. A wrong match changes which lines Rerail checks.

<details><summary>Each half mark's limit</summary>

| Change | Check | It holds with this limit |
|---|---|---|
| Git blobs | rules scan: nothing new | The 10-second limit of a Git read now includes the work on each group, 0.3 of 2.9 s at 11,000 files. |
| Git blobs | Windows 11: no new failure | No macOS run; Linux and Windows ran 30 rounds of the three test files. |

</details>

## 5. The changes

**Use each group as Git answers**, medium risk: The switch in #1955 held 861 MB of Git blobs. Each group now ends after about 8 MiB.

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

Main merges cleanly. The three files shared with #1744 merge cleanly too. Its conflicts are outside this change. A separate change will bound the changed texts that the session folder's walk keeps.

**Two changes touch the same lines.** Both change `BlobAsk` and `commitsMade`. Keep the grouped reader and use the other change's revision choices: the first part's `HEAD` for a walk in parts, or Git's last write for a commit after a switch. The latter also needs both sets of test imports.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 3 limits that stay</summary>

1. **macOS** never ran.
2. **Slow Git** We have not measured how often the extra work inside the 10-second limit leaves a file unanswered.

**Limits that stay**

- This bounds Git blobs, not the question list, verdicts, matched texts or the walk's own copies.
- A group can cross 8 MiB by one file's revisions. Reading the line-ending rules now precedes the blob read.
- Git can wait on its output pipe while the daemon checks a group. A timeout can leave later files without a verdict or previous text.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

See Before and after for the measurements and How you tested it for the checks and their status.

| Where | What ran | Result |
|---|---|---|
| GitHub's Linux runner | The Git read alone, five runs, a process each | At 11,000 files main 2.8 s and 986 MB at most; here 2.9 s and 164 MB. |
| GitHub's Linux runner | The daemon after a switch, one daemon a run | 1,738 and 1,736 MB at main, 899 and 896 here; in another worktree 1,834 against 1,006. |

**Sources.** Issue #1955 for the switch and memory readings, and the branch and its diff on main 735e036724eb, read on 26 December 2026.

</details>
