# Daemon: refuse unusable TLS pipes at startup

For [pull request #1527](https://github.com/neralabs/rerail/pull/1527), head a0d16b43ec. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**How should the daemon treat a TLS pipe whose writer is absent or stalls?**

1. Refuse a pipe without a writer; bound the read of a running writer.

**We recommend:** refuse a pipe with no writer by name, and read a running writer's input to the end under one deadline.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 1,417 lines in 10 files: 404 ship, 1,013 are tests and text | Person. A maintainer approves the change to daemon startup. | Nothing. No other pull request is required. | 4 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| TLS startup | Keep TLS startup _(delivery)_ | A read can hold the home _(report #684)_ | Closes the gap, changes answer 1. |

Reported in #684 and confirmed on macOS arm64.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| TLS startup | The command accepts TLS certificate and key paths. | The daemon read the inputs with blocking calls after it took the home lock. |

</details>

## 3. Where to look

1. **Read first**, 3 min: tls-startup.ts: The TLS reader and deadline. What closes the pipe reader or ends the daemon when a TLS read cannot finish?
2. 2 min: daemon-control.ts and daemon.ts: Startup and restart.

**Then skim**, 2 min: The tests use real FIFOs, observe the detached child's exit, and start HTTPS again in the same home.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. TLS reads, medium risk: independent review does not hold yet, Windows 11: no new failure holds with a limit. CI at this head does not hold yet for every change.">

Read the TLS reader first, then the start command's wait.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| TLS reads | independent review | An independent audit confirmed the cause at `01a17dd683fc`. Git stopped at the launcher imports, so the hand resolution needs its own audit. |
| TLS reads | Windows 11: no new failure | Windows 11 tray and launcher cases passed. There is no Windows console window watch or macOS result at the merge. |
| TLS reads | CI at this head | No full comparison at this commit. |

</details>

## 5. The changes

**Bound reads of TLS inputs**, medium risk: A TLS pipe with no writer gets a named refusal instead of leaving the daemon holding the home.

<details><summary><b>6. The decisions</b></summary>

**What should the daemon do with a TLS input that is a pipe?** (ask 1)

**We chose** refuse a pipe with no writer and bound the reads of a running writer. **Would change our mind:** The writer must start before the daemon opens the pipe.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Refuse every pipe | A bad input is refused at once. | Rejects even a pipe that delivers the PEM. | Starts with a running writer. |
| Refuse a pipe without a writer; bound the read **(chosen)** | A running writer still delivers; a refusal names the input. | A writer must already be running. | A writer that connects only after the daemon opens the pipe. |
| Time out the launcher alone | The start command can still give up. | It cannot bound a detached restart's read. | A stalled daemon would still hold the home. |

**Evidence.** The Linux tests use the real launcher and daemon for starts. The writerless restart test supplies a stand-in launcher channel. A child with a pending Node filesystem call must exit on its own and name the input.

</details>

<details><summary><b>7. How it fits</b></summary>

No other pull request is required.

**Shared files.** #1327 shares the daemon implementation; its trial merge is clean. Main now holds #1490, #1502 and #1520, and this change is merged with it: the command reference and the tray test keep both sides.

</details>

<details><summary><b>8. What is not covered</b>: 4 not verified, 2 limits that stay</summary>

1. **macOS** gave no result. Node source shows why Bash process substitution differs from Linux.
2. **Full comparison** run 48068831501 found no failure absent on main at the earlier head. It did not run at the merged head.
3. **Windows proof** has no importer comparison, repeat or console window watch at the merge. The nine-file run is a single selection.
4. **Known test limits** Ten test limits are listed in the description. A start whose TLS read ends just as its wait ends can still say still starting (#1529).

**Limits that stay**

- A writer must start before the daemon opens the pipe.
- The deadline covers opens, checks of opened descriptors and reads. The Unix key-permission check runs before it.

</details>

## 9. What we ask of you

Ask 1 rules on answer 1.

1. **Should the daemon refuse a pipe with no writer instead of waiting?** We recommend yes; keep delivery by a writer that starts first.

<details><summary><b>10. Evidence</b></summary>

The old and fixed sources both ran through the built Linux CLI. The operating system matters for file descriptor inheritance.

| Where | What ran | Result |
|---|---|---|
| Linux x64 and Windows 11 | Head `a0d16b43ec45`: the review fixes, merged with main | The three changed unit files passed 30 of 30 rounds on GitHub's Linux runner (370 tests a round, 366 passed, 4 skipped) and 30 of 30 on Windows 11 (351 passed, 19 skipped a round). The pipes file passed 30 of 30 rounds on Linux. The commit check passed. |
| Linux x64 | Merged head `7e6d637088b2` | The four changed test files had 373 passes and 4 skips. Eight files covering main's changes had 235 passes and 12 skips. All 12 separate CLI starts left no daemon behind, and their PEM retries served HTTPS. The JavaScript build and explicit commit check passed. The Justfile format check did not run. |
| Linux x64 | Importers at `7e6d637088b2` and pinned main | The merge had 6,742 passes, 108 skips and one failure. Main had 6,726 passes, 108 skips and two failures. Both hit the child-folder timeout in #1457. One attribution assertion failed only on main. No failure was new on the merge. |
| Windows 11 | Merged head `7e6d637088b2`, matching engine | Nine files, including six CI neighbours, had 788 passes and 17 skips. The Unix reader accounted for ten skips. There was no console window watch. |
| Linux x64 | Built CLI at `94f463a8f7`, unit tests at `fae73d51a6` (same files) | All 12 CLI tests, 10 reader cases and 5 TLS launcher cases passed. They caught a late refusal, an end at half or twice the deadline, a daemon that never ended itself, an ignored settled notice and an unread exit; an 8-second start before the reads, a daemon exit code of 78, a 500 ms poll and opens in a worker thread passed. |
| Linux x64 | Launcher and CLI checks at `aa1e7ac2ee` | Three writerless cases failed over main's source. The launcher cases caught a missed child deadline, a fixed wait and a missed settled notice. All four passed with event-driven waiting. Seven CLI cases passed with reworded diagnostics. |
| Linux x64 | Four pipe forms, three starts each | 0 of 12 met #684 with source from `328864acf9`; 12 of 12 at `1be59d268a`. |
| Windows 11 | Earlier matching-engine runs | At `fae73d51a6`, the launcher had 286 passes and 6 skips. The five TLS launcher cases passed with a 500 ms poll. An ignored settled notice failed one; an unchecked exit failed two. At `ff9dc6e0ef`, the daemon TLS file had 34 passes and 4 skips, including PEM startup and validation. |

**Sources.** The built CLI tests use isolated homes, real PEMs and FIFOs. The pending-open child test does not mount a filesystem.

</details>
