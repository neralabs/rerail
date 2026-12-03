# The daemon leaves closing an idle connection to its client

For [pull request #1406](https://github.com/neralabs/rerail/pull/1406), head 008b91387a. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May the daemon leave each kept-alive connection open until its client closes it, so a client held past 6 s still gets its answer?**

**We recommend:** approve it: an MCP SDK client held to 20% of one core lost its first call in 10 of 10 runs at `main` and got it in 10 of 10 here.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 89 lines in 3 files: 11 ship, 78 are tests and text | Fast. No high-risk path: the automated reviewer's approval merges it. | Nothing. No CI run at this head yet: not pushed. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| MCP over HTTP | MCP over HTTP answers each call _(docs)_ | Call lost after a held loop _(Linux runs, traced)_ | Closes the gap. |

Found on 2 December 2026 while timing an MCP SDK client against the daemon under a CPU limit, on a Linux machine.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| MCP over HTTP | `docs/reference.md` at `main` c8b7680956, the API section and the MCP section. `src/daemon/daemon.ts`, `HTTP_TIMEOUTS`: "Between requests a kept-alive connection is closed by Node's `keepAliveTimeout`". | Node's default `keepAliveTimeout` closes a connection idle 6 s (5 s plus a 1 s buffer). The SDK client compiles every tool's output check inside `listTools()`, holding its loop 8.4 to 11.2 s, then sends its first call at once on the closed connection, before it reads the close. The daemon read none of 30 failed calls. |

</details>

## 3. Where to look

1. **Read first**, 3 min: `daemon.ts`: `HTTP_TIMEOUTS` and its comment. Is there any other clock on an idle connection, and does the close still end every connection?

**Then skim**, 2 min: The new case in `test/daemon/daemon-idle-connections.test.ts`, and the release note.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Idle limit, low risk: independent review does not hold yet. CI at this head holds with a limit for every change.">

One option of the daemon's HTTP server. Start at `HTTP_TIMEOUTS`.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Idle limit | independent review | No independent review of this head yet. |
| Idle limit | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. The commit hook's checks pass. |

</details>

## 5. The changes

**No idle limit on daemon connections**, low risk: With its loop held 8 to 11 s, the SDK client lost every first call at `main`; here none.

<details><summary><b>6. The decisions</b></summary>

**Which side closes a kept-alive connection its client left idle?**

**We chose** the client: the daemon arms no idle limit, so it never closes a connection a client may still send on. **Would change our mind:** Clients of the daemon that keep idle connections open with no limit of their own, in numbers that matter.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| No idle limit (chosen) **(chosen)** | The next request answered after any pause. | An idle connection stays until its client closes it. | Nothing a person has. |
| A longer idle limit | The same, for a shorter pause. | One number. | A longer pause fails the same way. |
| Close after every answer | No reuse, so no race. | A new connection per request. | Every route's answers change. |
| A retry in the client | An unread request sent again. | Not ours: the SDK's transport. | A client cannot tell an unread POST from one acted on. |

**Evidence.** At `main` the daemon closed the connection 6.0 s after its last answer and the client wrote the call 2.5 to 5.7 s later; one loop turn before the call, or an awaited pause, answered 5 of 5.

</details>

<details><summary><b>7. How it fits</b></summary>

It stands alone on `main` c8b7680956. #1327 also changes `src/daemon/daemon.ts`; Git merges the two with no conflict there.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 1 smaller gap, 1 limit that stays</summary>

1. **macOS** never ran.
2. **The whole `npm test`** not run at this head; this pull request's CI runs it.

**Smaller gaps**

- **The engine service's server** on its local socket or pipe keeps Node's idle limit; its clients are hook processes.

**Limits that stay**

- The new case reads what the daemon does with a connection; the pause itself is shown by the runs with a real client.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs at `main` and at the head.

**Sources.** The branch at a545bab886, on `main` c8b7680956, and its diff, read on 3 December 2026; runs on Linux x64 and Windows 11 machines.

</details>
