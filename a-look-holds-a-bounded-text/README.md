# Daemon: a commit or branch switch in another worktree uses less memory

For the pull request of branch `JeanFrancoisGagne/a-look-holds-a-bounded-text`, not opened yet, head bfe7d5e88320. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should the daemon read other worktrees in 64 MiB parts, each waiting up to 30 s for a session, 1 s behind other calls?**

**We recommend:** yes. A normal check of a part ends well within that. A session that is stuck, or queued for a second, keeps its parts for later so the others can go on.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 1,035 lines in 5 files: 451 ship, 584 are tests and text | Bug fix. No high-risk path. Performance with no visible change. | Nothing. It stands alone and merges with main cleanly. | 5 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Text a walk holds | Memory flat in size _(issue #1914)_ | Every text at once _(issue #1914, code)_ | Closes the gap. |

Checking what #1951 left of #1914. The agent commits in the new worktree in the same command.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Text a walk holds | Issue #1914, What happened: `I expected memory that does not grow with the worktree's size.` | A walk kept each text until every session had checked it. Nothing limited their sum. |

</details>

## 3. Where to look

1. **Read first**, 5 min: `code-rule-bridge.ts`: `lendInRoom`, `movedFromText`, `#enqueue`. Does the audit start at the switch's blob? Does the bridge report only calls ahead of it?
2. 3 min: `worktree-walks.ts`: `TextRoom`, `#taken`, `#deliver`.

**Then skim**, 2 min: Check the command table, the held Write case, the switch rows and the release notes.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Texts held, medium risk: rules scan: nothing new holds with a limit, Windows 11: no new failure holds with a limit. CI at this head does not hold yet for every change.">

Start with code-rule-bridge.ts, then worktree-walks.ts and the cases.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Texts held | rules scan: nothing new | A held session keeps each part it has not checked. Together they can exceed the room. |
| Texts held | Windows 11: no new failure | A change put back to HEAD's text before its part reads it goes unseen. |
| Texts held | CI at this head | Our fork's CI at this head is still to run. |

</details>

## 5. The changes

**A room for text**, medium risk: Each walk keeps 64 MiB. A part waits for a session within two limits.

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

This follows #1946, #1951 and #1961, all in main. It stands alone. The two files shared with #1744 merge cleanly. #1768 moves the first-look note.

Built on main with the first two parts of #1914 and #1961. Merges cleanly with main.

**Shared files.** Git reports seven conflicts outside the two files shared with #1744. If #1768 lands first keep its released note. Otherwise release the shorter note.

</details>

<details><summary><b>8. What is not covered</b>: 5 not verified, 1 limit that stays</summary>

1. **Own folder** The session folder's walk can still hold every changed text after a switch or pull. See #1955.
2. **Rereads and blobs** A take can reread missing texts outside the room. A later part can ask Git for three blobs per file in one batch.
3. **Text counter** It assumes the take releases text when it ends. It misses #readSource rereads and does not measure daemon memory.
4. **Queue tests** No case covers the five guards that skip an already finished wait or the exclusion of the session folder's walk from the take's queue time.
5. **macOS** macOS did not run.

**Limits that stay**

- A held session keeps parts over the room. Time queued behind other calls counts against 1 s per session per part, and the whole take against 30 s. A stuck session keeps two walks at most.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

Main with #1961 and this change ran in turn on one runner.

| Where | What ran | Result |
|---|---|---|
| GitHub's Linux runner | 11,000 files of 40 KB | Peak daemon memory: 648 to 655 MiB after a commit against 923 to 933 on main, and 817 to 884 MiB after a switch against 1,021 to 1,028. |
| Linux x64 | Unlimited wait on this branch | A Write held another session's audit. The test timed out at 60 s. |

**Sources.** Run 52007821721, the held Write case over ccf9a1cd9c1e, issues #1914 and #1955.

</details>
