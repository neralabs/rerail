# Steering: another program's save, read late, no longer steers the agent

For [pull request #1976](https://github.com/neralabs/rerail/pull/1976), head 294b00b193fd. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should a file read again late take the file's own times?**

**We recommend:** approve: when Rerail reads a file again late, another program's save just after an agent's command no longer steers that agent.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 88 lines in 3 files: 12 ship, 76 are tests and text | Bug fix. A late reread is dated when the file changed. | Nothing. The change stands alone on main. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Late reread | Steer no one for another's save _(docs)_ | The agent was steered _(Linux person run)_ | Closes the gap. |

A script drove the built CLI, a daemon and the Claude Code hook while another program saved a file the agent's command wrote.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Late reread | `docs/rule-scoping.md:283` on main. | `stampedAsFound` at `code-rule-bridge.ts:1173` on main gave the reread text the time of the change the walk found. |

</details>

## 3. Where to look

1. **Read first**, 2 min: `code-rule-bridge.ts`: `stampedAsRead`. Does a reread that found new bytes take their stamp, and keep the walk's observedAt?

**Then skim**, 1 min: Two cases in worktree-walks.test.ts: another writer last, read while another session's command runs; the agent's command last.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Late reread, low risk: users lose nothing holds with a limit, rules scan: nothing new holds with a limit, Windows 11: no new failure does not hold yet. CI at this head does not hold yet for every change.">

Who wrote a late reread is asked of when the file last changed.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Late reread | users lose nothing | An agent's own write that another program rewrites before the late read is now unattributed. |
| Late reread | rules scan: nothing new | The walk's own read keeps a gap of milliseconds; closing it cost 10.6% on a first walk. |
| Late reread | Windows 11: no new failure | The rules scan and Windows 11 have not run at this revision. |
| Late reread | CI at this head | Linux checks only. No CI result here. |

</details>

## 5. The changes

**Date a late reread by file**, low risk: A save by another program just after an agent's command steered the agent on code it never wrote.

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

Main merges cleanly. #1744 merges cleanly in both files; its conflicts are with main's own files. #1956's change, not open, merges cleanly in either order.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 1 limit that stays</summary>

1. **Windows** No Windows 11 run here; the fork's CI runs it.
2. **Walk's own read** A save between a walk's look and its read still takes the look's time; an fstat closing it cost 10.6% and 4.4%.

**Limits that stay**

- An agent's own write that another program rewrites before Rerail reads it again is unattributed, as a fresh walk says on main.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

Linux x64 runs on a lab host through the repository's own tests and the built CLI.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | Person run | Main steered the agent on the other program's function in 10 of 10 runs; this change in 0 of 10. |
| Linux x64 | Cases | Both cases fail on main and when the found walk's time is put back; a clock dating fails the first, a look dating the second. |
| Linux x64 | Folders | Held by the fork's whole CI at this head. |

**Sources.** The cases, reversals and folders at 294b00b193fd. The person run at 4e606c287f79, whose src equals this head's. Base 996a55fa5fb3.

</details>
