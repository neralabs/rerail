# Daemon: skip Git starts for shell edits outside a repository

For [pull request #1978](https://github.com/neralabs/rerail/pull/1978), head ea4569f70879. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should Rerail skip Git when no folder above the edit can hold a repository?**

**We recommend:** approve: Rerail still checks the edit and can recover staged text before the first commit.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 173 lines in 10 files: 105 ship, 68 are tests and text | Performance. Fewer processes, same edits and messages. | Nothing. The change stands alone on main. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Who wrote it | Check only the agent's edit _(docs)_ | Asked Git without a repository _(Linux process count)_ | Closes the gap. |
| Previous text | Recover only matching text _(code comment)_ | Asked for copies Git cannot have _(Linux process count)_ | Closes the gap. |

A slower Windows test prompted a count of Git starts during a shell edit on Linux.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Who wrote it | `docs/reference.md:832` on main: "A file Git wrote is no edit at all". | On main, `code-rule-bridge.ts:391-395` starts both reads together. The readers fall back to Git even when there is no checkout. |
| Previous text | `code-rule-bridge.ts:6757` on main requires the digest of the index or HEAD copy to match the earlier file. | `recoverFromGit` at `code-rule-bridge.ts:2582` on main tried both copies when the session lacked the original text. |

</details>

## 3. Where to look

1. **Read first**, 2 min: `git.ts`: `gitMarkerPaths` and `withGitSearch`. Does the search stop at a marker or read error and expire after the operation?
2. 2 min: `git-head-reader.ts`, `git-crlf-reader.ts`, `repository-identity.ts`, `code-rule-bridge.ts`.

**Then skim**, 1 min: The bridge tests count Git starts and record the two read lifetimes. The reader and session tests count processes and filesystem calls separately.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Shell edits, low risk: independent review does not hold yet, users lose nothing holds with a limit, rules scan: nothing new does not hold yet, Windows 11: no new failure does not hold yet. CI at this head does not hold yet for every change.">

The shell edit still reaches the checker. Either checkout read may start first.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Shell edits | independent review | The reader changes have not had an independent review at this revision. |
| Shell edits | users lose nothing | A session in a subfolder recovers the staged CRLF text and checkout reads overlap. A cold ignore lookup can wait for a filesystem check. |
| Shell edits | rules scan: nothing new | The commit checks passed. The separate rules scan has not run at this revision. |
| Shell edits | Windows 11: no new failure | The tests ran on Linux x64, not Windows 11. |
| Shell edits | CI at this head | Linux checks only. No CI result here. |

</details>

## 5. The changes

**Skip Git outside a repository**, low risk: An agent outside a repository waits for Git to answer questions about a checkout that does not exist.

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

Main merges cleanly. Either order with #1744 keeps both changes to the bridge and its checkpoint test. The same eight other files have Git merge conflicts between #1744 and main alone.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 2 limits that stay</summary>

1. **Windows** Linux counts do not measure how much less a Windows user waits.
2. **Wider tests** The 61-file run passed 1,593 cases, skipped 34 and failed one checkpoint test. The rerun after correcting that test, importer comparison and timings remain open.

**Limits that stay**

- A .git or HEAD entry on either path, or an unreadable path, still leaves the question to Git.
- A cold ignore lookup may wait for a marker check. Kept ignore paths and a layout just read need no new search.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

A counter on PATH recorded each Git start. The checker received all nine edits. Opening the session is separate: outside Git its count fell from seven to three, for version, configuration and the initial file list.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | Outside Git | At command start, result and turn end: 0/10/2 on main and 0/0/0 here. Restoring any one of the four fallbacks fails the bridge test. |
| Linux x64 | Inside Git | Both revisions started Git 0/10/1 times for a committed file and 0/4/1 for an untracked file before the first commit. |
| Linux x64 | Staged CRLF text | After git init above the session, the checker got the exact staged copy. Ignoring parents, requiring a commit or remembering absence across commands each lost it. |
| Linux x64 | Branch switch | Sequential reads failed. Parallel reads passed in either order. |
| Linux x64 | Filesystem checks | One search at the result, one more at turn end. The catalog comparison passed all 70 cases in the file. |
| Linux x64 | Read error | Holding the checkpoint on the writer's last tick failed the same assertion on both revisions. Moving the checkpoint past that tick passed on both. Only this test changed after the count. |

**Sources.** Process counts at d9dea8f81dce against 996a55fa5fb3 and 1e7f6bfb180e. The filesystem comparisons and reversals used identical product code at 4d36c59d2645.

</details>
