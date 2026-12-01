# A held ask whose client is gone leaves nothing in the daemon

For [pull request #1276](https://github.com/neralabs/rerail/pull/1276), head e8c4e3aa8e. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May TCP keepalive alone end a held ask whose client is gone, with no bound on the hold?**

1. A session whose client drops off the network is let go again.

**We recommend:** approve it: in 3 of 3 Linux runs the probes ended a gone client's connection within 75 s and its session within 135 s; a client that is fine pays one probe each 30 s.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 247 lines in 5 files: 42 ship, 205 are tests and text | Person review. It takes one of two ways a maintainer named. | Nothing. It stands alone on `main` 018144abe3. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A gone client's session | A gone client's session is retired _(code comment)_ | Kept until the daemon restarts _(the issue's runs)_ | Closes the gap, changes answer 1. |
| A left ask | Nothing of a left ask stays _(our reading)_ | Two promises kept per ask _(a case at main)_ | Closes the gap. |

Run on 30 November 2026 on Linux x64 and Windows 11 x64 at `main` 018144abe3.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A gone client's session | `native-session-server.ts:615` at `main`: "A session whose client is gone: no request of it for a whole lease, and no ask of it held (its client still connected)." `leaseRanOut` returns `!session.deliveryWait.held && session.leaseExpiresAt <= Date.now()`. | `held` drops only when the ask's signal aborts, which needs Node to see the socket close. The daemon's server sets `headersTimeout` and `requestTimeout` only, so a peer gone with no close leaves the socket open: `ss` showed it established 135 s after the cut, with no timer. |
| A left ask | `delivery-wait.ts:40` at `main`: `await Promise.race([this.#wake.promise, gone.promise]);` where `#wake` lives until the next `wake()`. | When `gone` wins, the race's reaction stays on `#wake.promise`, holding the race's promise and the one its reaction makes, until the session's next steer or close. |

</details>

## 3. Where to look

1. **Read first**, 5 min: `daemon.ts`: `createDaemonServer`, `PEER_PROBE_AFTER_MS`. Is 30 s of quiet the right point for the system to start asking?
2. 5 min: `delivery-wait.ts`.

**Then skim**, 5 min: Five new cases: the probe in process and through a daemon process, the daemon's close, a daemon from the built CLI, and 2,000 left asks.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Held asks, medium risk: independent review does not hold yet, Windows 11: no new failure holds with a limit. CI at this head does not hold yet for every change.">

Start at `createDaemonServer` in `daemon.ts`: one line decides the fix.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Held asks | independent review | No reader outside the author has read this head yet. |
| Held asks | Windows 11: no new failure | On Windows 11 the changed case file passes 30 of 30; no run there could cut a connection without a firewall change, so the probes' timing rests on libuv's code. |
| Held asks | CI at this head | GitHub's CI has no result at this head yet. |

</details>

## 5. The changes

**A gone client's ask ends cleanly**, medium risk: Five sessions whose client was cut off: all 5 outlived their lease at `main`, none here.

<details><summary><b>6. The decisions</b></summary>

**What ends a held ask whose client is gone with no close?** (ask 1)

**We chose** TCP keepalive on the daemon's connections, so the system's answer decides, not a clock of ours. **Would change our mind:** A maintainer wanting the ask ended in a known time even behind a proxy that answers probes for a client that is gone.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| TCP keepalive: 30 s of quiet, then 10 probes 1 s apart **(chosen)** | A gone client's connection ends after 30 s of quiet and 10 unanswered probes, within 75 s in each run, and its session a lease later; a client that is fine sees nothing. | One probe and its answer each 30 s on a quiet connection; a proxy or a frozen client answers the probes. | Nothing found. |
| A bound on the hold below the lease, say 30 s | A held ask ends within the bound whatever answers the probes. | A clock of ours every idle session pays for ever: a daemon timer and a request each 30 s per session. | Nothing. |
| A cap on the client's ask | The client asks again after the cap. | A client that is gone sends nothing, so the daemon is never told. | The fix itself. |

**Evidence.** Linux x64, the daemon and the client in network namespaces of their own, 3 runs: no daemon socket left 75 s after the cut, no session 135 s after; at `main` every session stayed, 5 of 5 runs.

</details>

<details><summary><b>7. How it fits</b></summary>

It stands alone on `main` 018144abe3, which merged #1235; nothing needs it first and nothing waits on it. No open pull request changes any of its files; a trial merge with `main` is clean.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 2 limits that stay</summary>

1. **A cut on Windows 11** no run could cut a connection there without a firewall change; the probes' timing rests on libuv's code for Windows 10 1709 and later.
2. **macOS** never ran; libuv sets the same three options there.
3. **Linux, 30 rounds** run on GitHub's runner before the merge.

**Limits that stay**

- A proxy that keeps its own connection to the daemon answers the probes for a client that is gone.
- A client stopped in a debugger keeps its session until it runs or ends.

</details>

## 9. What we ask of you

Ask 1 rules on answer 1.

1. **May keepalive alone end a held ask whose client is gone, with no bound on the hold?** We recommend yes: the fact decides, and no idle session pays a timer.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs at `main` and here.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | Five sessions held, the client's link cut and the client killed, 5 runs at `main`, 3 here | At `main` 5 of 5 sessions answered a poll 135 s after the cut, each keeping 11.6 MB and 240 timer callbacks a minute; here none did, and every session's end was recorded. |
| Windows 11 x64 | Five sessions held through a relay that goes silent, 5 runs at `main` | 5 of 5 sessions answered a poll 135 s later, each keeping 17.6 MB and 240 timer callbacks a minute. |
| Linux x64, Windows 11 | The new cases over `main`'s source; 5 mutants; 27 importer files at the head and at `main`; 30 rounds on Windows 11 | The new cases fail over `main`; 4 mutants fail a case; the importers pass here as at `main`; 0 of 30 rounds failed. |

**Sources.** The branch at bd38a68e46, five commits on `main` 018144abe3, and its diff against that `main`, read on 30 November 2026; runs on Linux x64 and Windows 11 x64 machines at f7bc3e3425, whose source is the head's, and the changed test files again at the head.

</details>
