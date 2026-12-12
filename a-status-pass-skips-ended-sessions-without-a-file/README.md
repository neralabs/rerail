# Claude Code status: skip finished sessions without files

For [pull request #1637](https://github.com/neralabs/rerail/pull/1637), head c89b41d249d0. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Which finished sessions should a Claude Code status refresh check?**

**We recommend:** skip finished sessions with no status file.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 87 lines in 4 files: 29 ship, 58 are tests and text | Person. The status writer needs a maintainer's review. | Maintainer review. Check refresh after restart and resume. | 1 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Claude Code status | Refresh Claude Code status files _(code comment)_ | Refresh reads finished sessions without files _(built product)_ | Closes the gap. |

A status refresh with a long test history read finished sessions whose status files were gone.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Claude Code status | On main, `src/runtime/session-store.ts:1325` describes recent sessions and named sessions regardless of activity. | The query looks up the latest event before it checks the session's age and file name. |

</details>

## 3. Where to look

1. **Read first**, 2 min: session-store.ts: drawnSessions. Do both checks use the same bound list and keep the named files?
2. 1 min: claude-status-files.ts: forget unread sessions.

**Then skim**, 1 min: Read the assertions on event reads, selected sessions and the status line.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Status refresh, high risk: rules scan: nothing new does not hold yet, Windows 11: no new failure holds with a limit. CI at this head does not hold yet for every change.">

Review the named-file exception and what the writer remembers after removing a file.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Status refresh | rules scan: nothing new | A maintainer has not reviewed the status writer at this revision. |
| Status refresh | Windows 11: no new failure | The in-process test checks a status line and event rows through a view. It does not count physical index-page visits. |
| Status refresh | CI at this head | No pull request CI result at this revision. |

</details>

## 5. The changes

**Skip finished sessions without files**, high risk: Before the merge, 10,007 sessions yielded seven rows instead of 2,807. Both versions kept the same seven files.

<details><summary><b>6. The decisions</b></summary>

**Where should the refresh skip ended sessions without files?**

**We chose** skip them in the query before it reads their last events. **Would change our mind:** A file from a previous daemon can belong to a session the database marks as ended even though the person is still working.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Filter in the reader **(chosen)** | Skips event reads for finished sessions with no file. | The query still considers session rows. | Named files still pass. |
| Filter in the writer | Hands fewer sessions to the drawing loop. | The reader still looks up last events for ended sessions. | No change to status text. |

**Evidence.** Before the merge the test failed when the query aggregated event sequences before excluding finished sessions with no file.

</details>

<details><summary><b>7. How it fits</b></summary>

Main counts rules Rerail turned off for exceeding their budget. The store filters sessions without changing that count.

**Shared files.** Main, #1611, #1560 and #1628 merge cleanly. The store merges cleanly with #1528 and #1628. Git reports the same merge conflict with #1528 in ui/render/panel.js as on main alone.

</details>

<details><summary><b>8. What is not covered</b>: 1 not verified, 2 limits that stay</summary>

1. **What the counts mean** Returned rows are not SQLite index visits. We did not measure live Claude Code hook latency or retained memory.

**Limits that stay**

- Linux ran all 270 unit files that import the store. 7,353 tests passed and 94 skipped. One daemon startup test timed out after 90 seconds here and on main on the same machine.
- The workload used a temporary home with generated history. I did not repeat it or the 30 consecutive runs on either system after the merge.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

Before the merge, both versions kept the same seven files. The changed query returned seven rows instead of 2,807 on both systems.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | One full refresh per version | Original 131.55 ms; changed 145.05 ms. |
| Windows 11 x64 | One full refresh per version | Original 209.19 ms; changed 148.62 ms. |

**Sources.** These runs compared the two product files at `e0d06329e0ee` and `d29b09b7fa1f` using 10,007 generated sessions with 12 events each. They do not measure the merge or establish a general speedup.

</details>
