# Daemon: open a session outside a repository without starting Git

For [pull request #1981](https://github.com/neralabs/rerail/pull/1981), head 08b598f7f959. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Skip Git when a session opens outside a repository?**

**We recommend:** approve: three starts disappear and the checker still sees the edit.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 104 lines in 8 files: 24 ship, 80 are tests and text | Performance. Same edits and messages, fewer Git processes. | Nothing. This follows #1978 on main. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| First file list | Check the edit _(issue)_ | Three starts at open _(Linux process count)_ | Closes the gap. |
| Other lookups | No local answer _(code comment)_ | One Git per lookup _(Linux process count)_ | Closes the gap. |

Counting Git at session opening as well as during the shell edit in #1972 exposed three starts left after #1978.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| First file list | #1972, 27 December correction: opening still starts Git for its version, configuration and first file list. | On main, `code-rule-bridge.ts:6888` calls the listing and `git.ts:1481` asks the guard before checking for a repository. |
| Other lookups | `git.ts:1581` and `git.ts:1720` on main describe what to return when Git cannot answer. | On main only the combined ignore and configuration path reader checked first. Both other readers sent `rev-parse` straight to Git. |

</details>

## 3. Where to look

1. **Read first**, 2 min: `git.ts`: `needsRepository`, `readGit` and `streamGit`. Can the guard, or a read of contents, start Git before the search for a repository finishes?
2. 1 min: `git-crlf-reader.ts`: one check fewer.

**Then skim**, 1 min: The bridge counts starts and checks the staged text after a parent git init. The Git tests distinguish a stopped listing from an empty one.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Session open, low risk: independent review does not hold yet, users lose nothing holds with a limit, rules scan: nothing new does not hold yet, Windows 11: no new failure does not hold yet. CI at this head does not hold yet for every change.">

In a checkout both versions still list unmerged and changed files.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Session open | independent review | No independent review yet at this revision. |
| Session open | users lose nothing | The next edit sees a new parent checkout. A marker or read error still lets Git decide. |
| Session open | rules scan: nothing new | The commit checks passed except for Justfile formatting, skipped without just. The separate rules check has not run here. |
| Session open | Windows 11: no new failure | No Windows timing was made. The counts and times are from Linux x64. |
| Session open | CI at this head | No CI result here. |

</details>

## 5. The changes

**Skip Git outside a repository**, low risk: Opening a scratch folder asked Git for its version, configuration and a file list it could not supply.

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

Main merges cleanly. Release #1768 deletes the note this corrects. Regenerate the release if this lands first. If #1768 lands first, add a new entry for opening a session.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 2 limits that stay</summary>

1. **Other systems** Linux counts say nothing about Windows latency.
2. **Slow folders** The test used a local folder, not a deep path on a network drive.

**Limits that stay**

- A .git or HEAD entry on either path, or a read error, leaves the decision to Git.
- Only the current operation shares a search. A later operation looks again.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

Each folder started in a fresh process. A git on PATH logged arguments and ran Git. Counts below are opening, command result and turn end. The checker received all six edits to src/a.py.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | Plain folder | 3/0/0 on main, 0/0/0 here. Stash and exclude lookups each went from one to zero. |
| Linux x64 | Checkout | 10/10/1 with a commit and 10/5/1 before the first commit, on both revisions. Command start was zero throughout. |
| Linux x64 | Parent checkout | The checker received the exact staged CRLF text after git init above the open session, before the first commit. |
| Linux x64 | Opening time | Ten checkout pairs on GitHub's runner. Median 49.1 ms on main, 50.9 ms here, faster here in six. Median paired change: −1.1 ms. |
| Linux x64 | Changed files | Three timed runs per revision. Each had four skips. Main passed 152 cases and this change passed 153. |
| Linux x64 | Reversals | Tests caught all seven changes: three missing checks, skipped checkout reads, wrong cancellation, stale answers and repeated searches. |

**Sources.** #1972 on 9186f0376170 and this change, whose last commit starts the same Gits. Timed only the bridge opening through the first checkpoint, in fresh processes.

</details>
