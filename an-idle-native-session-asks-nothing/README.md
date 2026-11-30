# An idle OMP or Pi session no longer polls the daemon

For [pull request #1235](https://github.com/neralabs/rerail/pull/1235), head 734fecc973. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May an idle OMP or Pi session's request wait on the daemon until it has a steer, in place of the 100 ms poll?**

1. An idle OMP or Pi session asks nothing until the daemon has a steer.

**We recommend:** approve it: ten idle Pi sessions cost the daemon 1.4 processor seconds in 300 s, not 14 to 21; a steer still arrives at once, and an older daemon is polled as before.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 657 lines in 8 files: 293 ship, 364 are tests and text | Person review. It changes how the daemon and its sessions talk. | Nothing. It stands alone on `main` fcee4b0555, which it merges. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Idle native session | Steers arrive in the background _(docs)_ | Ten polls a second per session _(the issue's runs)_ | Closes the gap, changes answer 1. |

Measured on 26 November 2026 on Linux x64 at `main`; the same lines hold at `main` fcee4b0555.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Idle native session | `docs/reference.md:818` at `main`: "OMP and Pi deliver steers in the background". `native-session-client.ts:31`: `POLL_INTERVAL_MS = 100`; `#schedulePoll` arms the next poll 100 ms after every answer. | The client polls every 100 ms whether or not anything happens, and only a failed poll backs off. Each poll is a deferred request in the daemon, which sets the reply's expiry and its bound and clears both: 17,565 of each in 180 s for ten sessions. The sweep of expired sessions runs every 5 s from the daemon's start. |

</details>

## 3. Where to look

1. **Read first**, 10 min: `native-session-server.ts`: `#awaitDeliveries`, `#inLane`, `#armSweep`, `#sweep`, `leaseRanOut`, `#close`. Does every way a held ask can end (a steer, the session's close, the daemon's, the client's) answer it?
2. 10 min: `native-session-client.ts`, `delivery-wait.ts`, `runtime.ts` and `daemon.ts`.

**Then skim**, 5 min: Eight new cases: ten idle sessions counted over two spans, a steer to an idle session, the lease while an ask waits, close, and a daemon that goes away.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Idle sessions, medium risk: independent review does not hold yet, users lose nothing holds with a limit. CI at this head does not hold yet for every change.">

One change. Start at `#awaitDeliveries` in `native-session-server.ts`, then the client's `#afterPoll`.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Idle sessions | independent review | No reader outside the author has read this head yet. |
| Idle sessions | users lose nothing | Every existing case of the client and the server passes unchanged. A daemon that stops answering on an open connection is now noticed at the session's next event, not within 30 s. |
| Idle sessions | CI at this head | GitHub's CI has no result at this head yet. |

</details>

## 5. The changes

**Idle sessions wait on the daemon**, medium risk: Ten idle Pi sessions over five minutes: the daemon used 13.8 and 20.6 processor seconds at `main`, 1.4 here.

<details><summary><b>6. The decisions</b></summary>

**Where does an idle session's ask wait?** (ask 1)

**We chose** in a request of its own that carries no steer, outside the session's queue; a poll follows its end. **Would change our mind:** A maintainer preferring the poll itself held, with a way to cut it short when the session has an event to send.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| A request of its own that carries nothing; a poll follows **(chosen)** | Events never queue behind a waiting ask, and an answer that goes nowhere loses no steer. | Two requests where a steer comes while the session is idle: the ask's answer and the poll. | Nothing found. |
| The poll itself held by the daemon | One request per steer. | The poll runs in the session's queue and lane, so every event of the session would wait behind it, or the client would have to cut it short and could lose the steers it carried. | Events while a session is idle. |
| A poll that backs off while answers carry nothing | No change to the protocol. | A clock still decides: an idle session keeps asking, less often, and a steer waits up to the longest interval. | A steer's arrival at once. |

**Evidence.** Ten sessions between two prompts a second apart and a minute apart: `main` asked 100 and 6,000 polls; here only the 10 prompts each time, and the daemon made the same number of timers (Linux x64, the server in process).

**How long may an ask wait?**

**We chose** no limit of the daemon's own; on plain http the HTTP client gives up after 300 s, then asks again. **Would change our mind:** A maintainer wanting a daemon that stops answering on an open connection noticed within 30 s while the session is idle, as the poll did.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| No limit of the daemon's own; the HTTP client's stays **(chosen)** | An idle session asks twice in 300 s on http, never on https. | A daemon stuck with its connection open is noticed at the session's next event or after 300 s. | Nothing found. |
| The daemon answers an ask after a bound, say 10 s | A stuck daemon is noticed within that bound. | A clock decides again: one ask per bound per idle session, growing with time. | Nothing. |
| The HTTP client's limit turned off for the ask | Not one request while a session is idle. | Needs `undici` as a dependency of its own; a stuck daemon would hold the ask until the next event. | Nothing found. |

**Evidence.** In 300 s settled, ten idle Pi sessions made the daemon's session server set 20 timers, one poll each when the HTTP client's 300 s passed (Linux x64, the built daemon, at ae7e3712c0).

**What does a session do with a daemon that does not hold an ask?**

**We chose** polls every 100 ms as before: each poll's answer says whether the daemon holds `await-deliveries`. **Would change our mind:** A maintainer content that a client only ever meets its own version's daemon, who would drop the old poll.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Told by each poll's answer; the old poll otherwise **(chosen)** | An older daemon, and every existing case that stands in for one, gets the poll it knows. | The 100 ms poll stays in the client, for that case alone. | Nothing found. |
| Always ask with `await-deliveries` | One path in the client. | An older daemon refuses the request, so the client would ask, fail, poll and ask again with no pause. | A session whose daemon is older. |

**Evidence.** Every existing case of the native session client, whose stand-in daemons answer polls without `waitForDeliveries`, passes unchanged on Linux x64.

</details>

<details><summary><b>7. How it fits</b></summary>

It stands alone on `main` fcee4b0555, which it merges: it changes how the daemon and OMP or Pi sessions talk, and nothing a person sets. The open pull requests #1152, #1196 and #1197 share a file with it, and Git merges each with it alone.

**Where it meets what `main` took.** When a session's daemon stops (#1209), its held request ends, one poll opens the outage, and the host's rebuild attaches it to the daemon that runs, on the same port or another, where it holds one request again; with no daemon it stops asking after the rebuilds. The daemon's close ends held requests before it stops Git's submodule reads (#1221). Beside a held write lock (#1165), a failed attach (#1161) and the tray's Stop (#1129) the request ends as it should.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 2 limits that stay</summary>

1. **A stuck daemon** one that stops answering on an open connection is noticed at the session's next event, or once the HTTP client gives up, not within 30 s.
2. **Other clocks** each session's runtime still reads the database every 250 ms, and the footer asks the daemon for its line every 5 s.
3. **macOS** never ran.

**Limits that stay**

- On plain http an idle session asks twice in each 300 s; on https never.
- A Merge Assist note queued while a session is idle has no case of its own.

</details>

## 9. What we ask of you

Ask 1 rules on answer 1.

1. **May an idle session's request wait on the daemon until it has a steer, with only the HTTP client's limit?** We recommend yes: the poll's cost goes, and a steer still arrives at once.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs at `main` and here.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | Ten Pi sessions through the built client and a real daemon, nothing sent, 300 s settled, two runs a side, at `main` 6b2fc78906 and here | The daemon received 29,488 and 29,371 requests in 300 s at `main`, 20 and 20 here, and used 13.84 and 20.59 processor seconds at `main`, 1.39 and 1.44 here. Its resident memory, 576 and 398 MiB at `main`, 323 and 452 here, does not separate in two runs. |
| Linux x64, Windows 11 | A session whose daemon stops while it holds the request: replaced on the same port, on another port, or never back | The held request ends; on the daemon that runs the session holds one request again after 9 requests in all; with none, it asks three times and stops. |
| Linux x64 | The new cases over `main`'s source; 14 mutants of the deciding lines | The 8 new cases fail over `main` on Linux x64 and Windows 11. |

**Sources.** The branch at 734fecc973, one commit and Git's own merges of `main`, the last of fcee4b0555, which met none of its files, and its diff against that `main`, read on 30 November 2026; runs on Linux x64 and Windows 11 x64 machines, made at ab78e9809c but for the 30 runs of the two case files on each system, made at 734fecc973.

</details>
