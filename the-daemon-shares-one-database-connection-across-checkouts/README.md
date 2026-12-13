# Share one SQLite connection across checkouts in the daemon

For [pull request #1663](https://github.com/neralabs/rerail/pull/1663), head 55462b4d00fa. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**How many connections do 20 checkouts need for their runtime stores?**

**We recommend:** share one per database path until the last runtime closes, and keep the queued writer on its own.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 336 lines in 9 files: 146 ship, 190 are tests and text | Standard. Performance only. The automated reviewer can approve. | CI and review. No CI result or independent review yet. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Runtime connections | Reuse connections _(Performance goal)_ | Five per checkout _(Daemon run)_ | Closes the gap. |

I ended one session in each of 20 linked worktrees and counted the daemon's database handles.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Runtime connections | The reproduction on Linux x64 at main 7a2242843535. | Each checkout opened a database for its catalog, start watch, sessions, audit history and audit controls. |

</details>

## 3. Where to look

1. **Read first**, 2 min: `session-store.ts`: `openRuntimeDatabase`. Can a second close take the connection away from a checkout still using it?
2. 3 min: `runtime.ts`, `audit-control.ts`, `audit-store.ts`, `repository-start.ts` and `code-rule-dsl-catalog.ts` borrow the connection.

**Then skim**, 1 min: Six cases cover live clients through the last close, failed startup, rejected session close, duplicate release, separate files and the mode applied after a local write.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Connections, medium risk: independent review does not hold yet. CI at this head does not hold yet for every change.">

Closing too early could break another checkout. Missing a local write could leave settings stale.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Connections | independent review | No independent review of this revision yet. |
| Connections | CI at this head | No GitHub CI run at this commit. |

</details>

## 5. The changes

**Share the runtime database**, medium risk: At d6aa1dbc77b5 the daemon held 16 database handles on Windows 11 after 20 sessions, down from 313.

<details><summary><b>6. The decisions</b></summary>

**Who should own the connection?**

**We chose** one owner per resolved database path beside session storage, so standalone and daemon runtimes use the same lifetime. **Would change our mind:** A transaction that needs to wait for another JavaScript task while holding the shared connection.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Share by database path **(chosen)** | One connection across all retained runtimes using that path. | Count borrowers. Include local changes in the version used to skip reads. | No change to commands opening their own database. |
| Share within each runtime | Simple ownership and isolation between checkouts. | 20 checkouts still need 20 connections. | The number of open connections still grows with checkout count. |
| Keep a registry in the engine service | One connection per path in each service. | Pass both the connection and its release through routing. Handle standalone runtimes separately. | No data format change, but two services could still open the file twice. |

**Evidence.** No transaction holds this connection across an await. The three places that turn off lock waits use synchronous transactions and restore the timeout before returning. The queued writer keeps its own zero timeout.

</details>

<details><summary><b>7. How it fits</b></summary>

This stands on main alone. It merges cleanly with #1528, #1626, #1628 and #1637. The other changes touch the same files but do not change who owns the connection.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 4 limits that stay</summary>

1. **Long sessions** The measurements cover 20 checkouts and a 20-minute wait on main, not a whole day of concurrent editing.
2. **Wider tests** Of 250 Linux unit files that import runtime.ts, Vitest excludes none and 12 need separate pack data. I left out 32 integration files.

**Limits that stay**

- The shutdown test closes a runtime directly. It does not cover the service's separate receipt writers on failure.
- The tests count SQLite clients, not file handles or memory. The daemon measurements predate the cleanup fix.
- A rolled-back write can cause one more settings read.
- Hook times include process startup on shared machines. A smaller handle count does not imply faster hooks.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

See Before and after for file counts and How you tested it for the regression checks.

| Where | What ran | Result |
|---|---|---|
| Linux x64 and Windows 11 | Fail startup or save log on the shared connection | The tests accepted four store reorderings and a bound settings method. They caught five missed closes and two queries that missed the update. |
| Linux x64 | 238 unit files that import runtime.ts at 265e82bb2af6 | 5,715 tests passed, 89 skipped and none failed. Vitest skipped three files. The Codex case in #1453 passed. The checkout process case in #1454 falls outside this selection. |
| Linux x64 | 370 unit files across all changed modules at 6102d0407d12 | 7,284 tests passed, 110 skipped and two failed. Both failures match reports on main: an unexpected Codex steer in #1453 and a checkout process that stayed open in #1454. |
| Linux x64 and Windows 11 | Three runs per revision, bf7d1e770274 to 86003474353e | Linux passed 27 and skipped three. Windows passed all 30. Median database time in ms: Linux 710 to 744, Windows 1,114 to 1,032. Polling: Linux 5,147 to 5,054, Windows 6,263 to 5,914. |
| Linux x64 | 20 checkouts, main to d6aa1dbc77b5 | Database, log and shared memory descriptors fell from 107/107/1 to 8/8/1. Resident memory fell from 362.51 to 323.64 MiB. After closing all runtimes, 16 descriptors remained instead of 115. |
| Windows 11 | 20 checkouts, main to d6aa1dbc77b5 | Database, log and shared memory handles fell from 104/104/105 to 5/5/6. Resident memory fell from 238.27 to 191.99 MiB. |
| Linux x64 and Windows 11 | 31 Read calls per system, main to d6aa1dbc77b5 | Median time before Read fell from 171.8 to 164.1 ms on Linux and rose from 210.6 to 233.9 ms on Windows. The description gives both hooks and their 95th percentiles. |
| Linux x64 and Windows 11 | Earlier checks at bf7d1e770274 | The tests caught early release and shutdown that stopped waiting after the first rejection. They accepted a local factory and a linked folder but rejected the wrong file. |

**Sources.** Diff from main 7a2242843535 to 86003474353e. Only the two test files changed after bf7d1e770274. The daemon and hook measurements used d6aa1dbc77b5 before the cleanup fix. Counts include other daemon services.

</details>
