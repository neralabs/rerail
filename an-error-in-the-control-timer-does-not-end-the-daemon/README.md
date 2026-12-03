# A control timer or idle sweep error no longer crashes the daemon

For [pull request #1327](https://github.com/neralabs/rerail/pull/1327), head ea3a36a31d. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Can this merge as the fix of #1208? Whether both timers and the newer-database stop belong here is asked there, not answered yet.**

**We recommend:** approve it: a catch where the two timers start, each cause written once, and the open's own refusal deciding the stop.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 1,014 lines in 14 files: 265 ship, 749 are tests and text | Person approves. `database.ts` is under `src/engine/storage/`, a high-risk path. | Nothing. No CI run at this head yet: not pushed. | 4 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Timer error ends daemon | Reads settings every 250 ms _(code comment)_ | One read error ends the daemon _(CLI runs, #1208)_ | Closes the gap. |
| Idle sweep ends daemon | Sweeps idle sessions every 60 s _(code comment)_ | A failed sweep ends the daemon _(test run, this change)_ | Closes the gap. |
| Newer schema refused | A newer file is refused, saying why _(docs)_ | Daemon kept up answering no such column _(CLI runs, this change)_ | Closes the gap. |
| Stop cut short | A stop closes the daemon _(code comment)_ | One failed end cuts it short _(test run, this change)_ | Closes the gap. |

Found on 27 November 2026 through the built CLI, a real daemon and the built Claude Code hook on Linux x64 and Windows 11.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Timer error ends daemon | `#pollControlsWhileSessionsOpen` in `src/runtime/runtime.ts` at 53cf91066e: `setInterval(() => this.#pollAuditControls(), 250)` with no catch, and `src/` registers no `uncaughtException` handler. | `#pollAuditControls` reads `getWorkspaceSettings` on the daemon's thread; a `SqliteError` there reaches Node uncaught from the timer, which ends the process. |
| Idle sweep ends daemon | `sweepIdle` in `src/runtime/engine-service.ts` at `main` 6f2bfc1272, run every 60 s by `setInterval(() => void sweepIdleSessions(), IDLE_SWEEP_MS)`. | The timer drops the sweep's promise (`void`), so a rejection is unhandled and Node ends the process. |
| Newer schema refused | `docs/how-setup-works.md`, Database compatibility, at 53cf91066e; the refusal is `schemaRefusal` in `src/engine/storage/database.ts`: 'Update Rerail to open it, or move the file aside to start fresh.' | The catch kept the daemon up on any read error, so no hook opened the file itself and met the open's refusal, as the hooks did at `main` once the uncaught error had ended the daemon. |
| Stop cut short | `daemonExit` in `src/daemon/daemon-exit.ts` at `main` 6f2bfc1272. `RerailDaemon.close` in `src/daemon/daemon.ts` closes the native session server, then in the same `try` the engine service, whose `close` ends its Git asks in a `finally` (#1076). | The server's `close` awaited every session's end with `Promise.all`; each end reads the refused settings and throws, so the first rejection skipped `engineService.close()`. |

</details>

## 3. Where to look

1. **Read first**, 8 min: `runtime.ts`: `#pollAuditControls`, `#readControls`, `#controlsUnread`, `#controlsNotApplied`, `#refusedDatabase`, `#controlsReadAgain`. Can a failed read on a file this build opens stop the daemon?
2. 6 min: `database.ts`, `audit-control.ts`, `daemon-exit.ts`, `daemon.ts`, `engine-service.ts`, `native-session-server.ts`: the refusal, and who hands the stop on.

**Then skim**, 10 min: Twelve runtime cases with fake timers, the refused stop, the native close, two other-database cases, the idle sweep and the daemon case.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. timer catches, low risk: independent review does not hold yet, rules scan: nothing new holds with a limit. CI at this head holds with a limit for every change.">

One change, low risk: a mistake writes too many lines or too few, or stops a daemon needlessly. Start at `#refusedDatabase`.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| timer catches | independent review | No independent review of this head yet. |
| timer catches | rules scan: nothing new | The reviewer's rules from `main`: no new finding; the published Rerail could not load the pack. |
| timer catches | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. The commit hook's lint and type-check pass. |

</details>

## 5. The changes

**The two timers catch their errors**, low risk: A damaged settings page ended the daemon in 0.1 to 0.3 s; now one `daemon.log` line.

<details><summary><b>6. The decisions</b></summary>

**What does the daemon do with a database a newer Rerail upgraded?**

**We chose** stop in order, the open's own refusal as its `daemon.log` line, so the next hook prints it as at `main`. **Would change our mind:** Keeping the daemon up for the other checkouts, accepting a file this build may misread.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Stop in order, saying the refusal in `daemon.log` **(chosen)** | Each next hook and `rerail status` print what to do, as at `main`; a newer Rerail's hook starts its own daemon. | One option through the daemon to the runtimes, and one exported function of `database.ts`. | Nothing a person had at `main`: the daemon ended there too. |
| Keep the daemon up, answering each event with the refusal | The hook prints the sentence while the daemon runs. | A new answer on the request's path. | The daemon goes on reading and writing a file whose raised floor says this build misreads it. |
| Go on as after any read error | The fewest lines. | None. | Each hook prints `400 no such column`, which tells the person nothing to do. |

**Evidence.** The issue's steps through the built CLI, hook and daemon, 3 runs: with only the catch every hook printed `400 no such column`; at `main` and here each hook printed the newer-Rerail line and `rerail status` exited 1 with it.

**Where does the catch go?**

**We chose** one per session inside the tick, and one at the change counter's read. **Would change our mind:** One catch for the whole tick, accepting that one failing session holds back the others.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| One catch per session, and one at the change counter **(chosen)** | A session whose read fails holds back no other session's settings or scans. | Two small methods. | Nothing. |
| One catch around the whole tick | The daemon goes on. | None. | A session after the failing one in the same runtime is never read while the error stands, nor its scans claimed. |
| A process-wide `uncaughtException` handler | Covers code not written yet. | A rule for all background work, a maintainer's call. | Keeps a daemon whose state may be half changed after any throw. |

**Evidence.** A runtime case opens two sessions, makes one's read throw, and has the other's queued scan completed while the error stands; the mutant with a catch around the tick fails it.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing has to merge first; it holds today's `main` 351f610ac8, and the files both sides changed hold. Git merges each shared file with #1194, #1274, #1359 and #1375 alone; #1194 also edits `startEngineService`.

</details>

<details><summary><b>8. What is not covered</b>: 4 not verified, 1 limit that stays</summary>

1. **The checkout whose settings cannot be read** keeps no checks: its events get `400`, unrecorded, as at `main`.
2. **A floor step the settings read never meets** stops no daemon.
3. **An OMP or Pi session at the stop** gets no recorded end; `daemon.log` names it.
4. **macOS** never ran.

**Limits that stay**

- A cause is the error's class and SQLite code: two errors of one code with different messages write one line, the first's, until a tick reads again, and a floor raised under such a standing error stops no daemon.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs over `main`'s source, over 5d119cfec5's and here.

**Sources.** The branch at ea3a36a31d and its diff against `main` 351f610ac8, read on 2 December 2026; runs on Linux x64 machines and Windows 11 machines.

</details>
