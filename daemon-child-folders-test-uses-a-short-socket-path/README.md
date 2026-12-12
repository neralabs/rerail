# Tests: daemon tests pass with a 28 to 35-byte TMPDIR

For [pull request #1634](https://github.com/neralabs/rerail/pull/1634), head e6268822f898. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Nothing here needs a maintainer's ruling.**

**We recommend:** approve it, since the child-folder test now fits its sockets under a short temporary folder, and the daemon tests stop with the daemon's message when it exits early.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 197 lines in 6 files: 0 ship, 186 are the tests it changes, 11 are other tests and text | Bot. Only tests and test helpers change. | CI. No other code change is required. | 1 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Long symlink target | Leave room for the sockets _(#1457)_ | Counted the link, used the target _(Linux x64)_ | Closes the gap. Measure before choosing the folder |
| Live directory alias | Keep the live run _(#1457)_ | Cleanup removed the active run _(Linux x64)_ | Closes the gap. Exclude the live directory by resolved name |
| Early daemon exit | Report the startup error _(#1457)_ | Timeout hid stderr _(Test output)_ | Closes the gap. Observe close before polling |

The daemon child-folder test ran on Linux with a temporary directory that left too little socket space.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Long symlink target | The child-folder test and the temp folder setup tests. | Setup counted the short link while the fixture used the longer target. |
| Live directory alias | The live-run check uses one link as both the input and the fallback. | The sweep excluded one spelling of the folder but still listed the other. |
| Early daemon exit | The child-folder and two Git startup tests. | The tests waited for output before observing close. |

</details>

## 3. Where to look

1. **Read first**, 2 min: `test/support/temporary/run-folder.ts`. Does cleanup recognize the live folder through either path without lengthening its sockets?
2. 2 min: `test/support/processes/daemon-home.ts`, `test/daemon/daemon-child-folders.test.ts`, `test/engine/git-start.test.ts`, and `test/support/temporary/run-folder.test.ts`.

**Then skim**, 1 min: The child-folder assertions still run against a real daemon.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Daemon tests, low risk: rules scan: nothing new does not hold yet, Windows 11: no new failure holds with a limit. CI at this head does not hold yet for every change.">

The tests cover folder cleanup, temp selection, and daemon startup.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Daemon tests | rules scan: nothing new | The 30-round checks have not run at this revision. |
| Daemon tests | Windows 11: no new failure | The socket-path cases are skipped on Windows, where the daemon uses named pipes. |
| Daemon tests | CI at this head | The full CI run has no result. |

</details>

## 5. The changes

**Daemon startup in tests**, low risk: Keep the short socket path and compare resolved names during cleanup.

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

#1626 adds Git start counts in test/engine/git-start.test.ts. This change edits other tests there. The trial merge was clean.

</details>

<details><summary><b>8. What is not covered</b>: 1 not verified, 1 limit that stays</summary>

1. **Platform scope** The socket-path budget checks are Unix-only. The moved-Git case is Linux-only. No macOS result is claimed.

**Limits that stay**

- A daemon that neither becomes ready nor exits still hits the existing readiness deadline.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

At 9753359fffd9 a short link to a 70-byte directory named both TMPDIR and the fallback. The sweep removed its own run folder through the resolved path.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | Three files, direct TMPDIR and symlinked TMPDIR | All three runs per layout passed. Each run had 37 passes and two skips. |
| Linux x64 | All 23 files that reach the changed modules | 1,166 passed, nine skipped. No file excluded by Vitest or missing pack data. |
| Windows 11 | Three files, paired with main at f5548c85c78e | All three pairs passed. Each run here had 13 passes and 26 skips. Main had 12 passes and 24 skips. |
| Windows 11 | Separate folder checks with junctions and named pipes | A same-PID folder and a short alias failed at 1a9c6cab77bc and passed here. The byte check rejected 216 bytes against a test allowance of 179. |

**Sources.** [Issue #1457](https://github.com/neralabs/rerail/issues/1457).

</details>
