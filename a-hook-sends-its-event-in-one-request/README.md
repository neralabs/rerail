# Hooks: two fewer requests per event to the same installation's running daemon

For the pull request of branch `JeanFrancoisGagne/a-hook-sends-its-event-in-one-request`, not opened yet, head 48cbf666f515. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should a hook ask whether Rerail runs here on the event request itself?**

**We recommend:** use the event request when the running daemon supports it, before the hook touches session files. Keep the separate lookup for older daemons.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 892 lines in 21 files: 364 ship, 528 are tests and text | Performance. No change to visible answers or settings. | Review and CI. No other change must land first. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A. Checkout state | Check the checkout first _(code comment)_ | Two separate reads before the event _(SQLite counters)_ | Closes the gap. |
| B. Session answers | Keep the same note _(a test's name)_ | Next prompt repeated both reads _(HTTP count)_ | Closes the gap. |

19 December 2026, on Linux x64 with six sessions and the dashboard open.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A. Checkout state | At `1775b902a3ce`, `src/presentation/session-presentation.ts:562` calls this 'A hook's start check, before its event'. `src/harness/hook-host.ts:103-111` uses the local reader if the daemon cannot answer. | `src/presentation/session-presentation.ts:583-587` asks for presentation data. `src/runtime/daemon-control.ts:1273-1284` probes health separately before the event. The runtime checks the start again at `src/runtime/runtime.ts:1883-1893`. |
| B. Session answers | At `1775b902a3ce`, `test/hosts/claude/claude-hook.test.ts:507` says 'gives the session note its link and rules from the daemon's answer to the session's start, reading neither again'. | The hook reads start state independently of the event connection. Counting only fetch calls misses the engine socket. The installed package showed the same extra reads on all three hooks and the stream. |

</details>

## 3. Where to look

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, Ask before sending the body, high risk, 260 lines; B, Use that request across hosts, medium risk, 104 lines. Read first: src/runtime/daemon/engine-link.ts, src/runtime/engine-service.ts, src/harness/hook-host.ts. To skim: 519 lines of tests and 9 lines of threat model and upgrade note.">

1. **Read first**, 4 min: `src/runtime/daemon/engine-link.ts`: `openHookRequest`, `postEngineEvent`. Can a connection failure ever send the event body twice?
2. **Read first**, 2 min: `src/runtime/engine-service.ts`: `awaitsEvent`, `preparedEvent`. Does authentication come first? When do the deadline and log clock start?
3. **Read first**, 3 min: `src/harness/hook-host.ts`: `withHookStart`, `checkHookStart`. Can an off hook consume session files?
4. 3 min: `src/runtime/daemon-control.ts`, `src/daemon/daemon.ts`, `src/api/stores.ts`, `src/runtime/repository-start.ts`, `src/presentation/hook-presentation.ts`.
5. 2 min: `src/harness/event-stream.ts`, `src/hosts/claude/claude-hook.ts`, `src/hosts/codex/codex-hook.ts`, `src/hosts/cursor/cursor-hook.ts`.

**Then skim**, 2 min: Compare request counts and the daemon's answers. Check the session note, pending patch, empty hooks and partial upload. Read the threat model and release note.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, Start check, high risk: independent review does not hold yet, Windows 11: no new failure does not hold yet. B, Hook callers, medium risk: independent review does not hold yet, users lose nothing holds with a limit, Windows 11: no new failure does not hold yet. CI at this head does not hold yet for every change.">

Start with what the daemon knows before the hook sends a body.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| A. Start check | independent review | No independent review of this revision yet. |
| A. Start check | Windows 11: no new failure | On Windows a hook makes 2 requests per event. At c7a7c92c818d the counting cases passed 30 runs in a row on GitHub's Windows runner. |
| B. Hook callers | independent review | No independent review of this revision yet. |
| B. Hook callers | users lose nothing | The installed hook checks use recorded inputs, not agent processes. Windows needs a separate pipe proof. |
| B. Hook callers | Windows 11: no new failure | On Windows a hook makes 2 requests per event. At c7a7c92c818d the counting cases passed 30 runs in a row on GitHub's Windows runner. |
| A and B | CI at this head | Our fork's CI passed at 48cbf666f515 on Linux and Windows. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. Ask before sending the body**, high risk. A session's start and a later prompt each made three requests on Linux before and one after.

- **Problem:** Each hook reads the checkout state and checks daemon health before the event reaches the daemon.
- **Who meets it:** In a Linux run with a 2 GB database, 1,086 events came with 1,085 presentation reads and 1,086 health checks.
- **What it does:** The daemon checks access, PID and checkout before asking for the body. A stopped checkout gets 204; any other answer, or none in 2 seconds, sends the hook to a local start read and the health lookup. After a 102, the first byte starts the upload deadline. A request the daemon closed before the event is not used.
- **Risk:** High. A wrong start decision could skip an event or let a hook change files in a stopped checkout.
- **Check:** Check the listener identity, fallback before the body and when the read clock starts. A hook may prepare after admission, but shutdown still cuts stalled connections.
- **Picture:** Two hook calls made two presentation reads, two health checks and two event posts before. After, only the two event posts remained.
- **Method:** Count HTTP requests on both listeners. Refuse the start check with 400 and 401. Hold a Cursor lock for 29 seconds on a test clock. Send headers alone, a 401 or one late byte. Close an admitted request before its event, with and without a restarted service. See the pipe proof first on a stand-in Windows machine.

**B. Use that request across hosts**, medium risk. Three built hooks made 18 requests for six active calls before and six after.

- **Problem:** Checking only the final event answer would let an adapter use pending session files before learning that Rerail is off.
- **Who meets it:** The three command hooks check each call. The built event stream checks each frame too.
- **What it does:** The host waits for the start answer before touching pending files. The first event uses the open request. If there is none, the hook ends the body. Later events and receipts use the ordinary connection.
- **Risk:** Medium. A host that sends no event could leave a request open. An extra event could repeat the first one.
- **Check:** Trace the off answer back to each host. Check the unused request cleanup and the session-end handover after the body finishes writing.
- **Picture:** Six active command calls dropped from 18 to 6 requests. Three stream frames dropped from 9 to 3 requests.
- **Method:** I ran the installed hooks and daemon with main's source before this branch took main 75812009b9, one start and prompt per host, then three stream frames with known IDs.

</details>

<details><summary><b>6. The decisions</b></summary>

**When should the daemon answer the start check?**

**We chose** the request headers, before adapters touch pending files. **Would change our mind:** a host that cannot wait for a provisional HTTP response.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Answer on the headers **(chosen)** | One request, with an answer before the adapter runs. | The hook waits for a provisional reply and must close unused requests. | Older daemons need the old lookup. |
| Answer after ingestion | One final reply. | The host prepares an event even when off. | Codex can read pending patch state before ingestion. |
| Keep separate reads | No change to the protocol. | Two more requests per active hook. | The redundant reads remain. |
| HTTP's Expect: 100-continue | A standard provisional answer. | The same header for the process and checkout, and a second entry point in the daemon beside its request handler. | Without that entry point Node answers 100 before the access check, as every older daemon would. |

**Evidence.** All four callers made six requests on main for two events. Dropping the open request at any one caller failed its own count. A stopped Codex hook left its patch alone.

</details>

<details><summary><b>7. How it fits</b></summary>

#1717 also has Git merge conflicts in the Claude Code hook and its test. #1744 has Git merge conflicts with main alone.

The change stands on main. One open draft also has Git merge conflicts in the Claude Code hook and its test. Another has Git merge conflicts with main whether or not this lands.

**Trial merges.** This branch merged main at 75812009b9, with #1716 and #1814, and merges with it cleanly. #1717 has Git merge conflicts with main itself in 25 files. #1744 has the same 7 Git merge conflicts with main with or without this change.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 1 smaller gap, 1 limit that stays</summary>

1. **Windows** GitHub's Windows runner counted 2 requests per event at c7a7c92c818d, in 30 runs. On Windows 11 the mapped drive cases passed there, 4 of 4.
2. **Starting daemon** The session start that launches the daemon still makes two requests. No daemon has recorded itself when that hook checks.

**Smaller gaps**

- **Verification** No live coding agent and no macOS run. Every unit and integration test passed in our fork's CI on Linux, and every unit test on Windows.

**Limits that stay**

- Older daemons and explicit endpoints keep the separate lookup. The runtime checks for a stop again at ingestion. Only an admitted hook may prepare without a body deadline until it sends a byte or closes.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

Before and after gives the counts. How you tested it names the Linux checks and their limits.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | Requests per event | Running daemon: 3 with main at 75812009b9, 1 at 74b922b13140, for a start and a later prompt. The start that launches the daemon: 2 and 2. No daemon: 0 and 0. |
| Linux x64 | Wall time | 20 interleaved hooks per side. Start median 118.8 to 94.7 ms, prompt 96.9 to 88.6 ms, one-minute load 9.39 to 9.94 on 16 cores. |
| Linux x64 | Changed files | At 48cbf666f515 the six changed test files passed 30 of 30 rounds on Linux and on Windows, and our fork's whole CI passed. The commit checks passed at each commit, without the Justfile formatter, which the host lacks. |
| Windows 11 (CI) | Requests per event | At 74b922b13140: 2, POST /proof and POST /events, for the Claude Code, Codex, Cursor and event stream cases. Eight cases there read the daemon's answers before the last one finished. On Linux x64, with each answer's finish held until the hook had its reply, those eight failed with the earlier counting and passed with the new. |
| Linux x64 | Reversals | Each failed its case at its assertion. Earlier: a 400 or 401 read as off, no Windows spelling, no ordinary upload limit, a limit from the first byte or after access, a pipe record that stats, a start check under the lock, an address without a fresh look. At dc3fbd830072: main's request deadline, no headers' limit, no pipe proof or a later one, no spelling in the shared helper. |
| Linux x64 | Importers | At dc3fbd830072, over this change and over main, with no failure: 755 unit files on Linux, 756 on Windows and 39 integration files. |
| Linux x64 | Headers-first answers | Node 24.21: with Expect: 100-continue a request without the capability got 100 before the request listener's 401, and a checkContinue listener kept the request listener from running. With the header of its own: 401 without the capability, 102 with it, nothing from a server that does not know it. |
| Linux x64 | Original run on main | At 100 MB and 2 GB, 2.999 requests per hook. The daemon ran 61.370 and 59.934 SQL statements per event for those requests. |

**Sources.** Git compares main `75812009b9` with `dc3fbd830072`. Node diagnostics count requests at both HTTP listeners and in the hook process. The database figures come from main `1775b902a3ce` alone.

</details>
