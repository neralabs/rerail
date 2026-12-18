# Start the daemon sooner and load less on each hook call

For [pull request #1716](https://github.com/neralabs/rerail/pull/1716), head fbd7da534231. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Can a Windows hook reuse a recent daemon check, and can the launcher leave the first SQLite check to the daemon?**

1. Reuse the start proof for one event lookup within 12 seconds. **Changes the intent.**
2. Check SQLite in the launcher only after the daemon exits early.

**We recommend:** let the daemon check SQLite first and allow proof reuse only for the same live daemon within 12 seconds.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 2,133 lines in 48 files: 1,366 ship, 767 are tests and text | High risk. Maintainers review startup and proof timing. | Maintainer review. Both changes affect daemon startup. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A. Daemon identity | Prove the daemon before sending the event _(Threat model)_ | One call checks the same daemon twice _(Windows counts)_ | **CHANGES THE INTENT: ANSWER 1.** Reuse the proof for one event lookup. A maintainer must agree. |
| B. First session | Return context on the first call _(Issue #994)_ | The hook waited for a separate check _(Issue #994)_ | Closes the gap, changes answer 2. |
| C. Local delivery | Send one event and return its answer _(Hook tests)_ | Idle hooks loaded unused code _(Import tests)_ | Closes the gap. |

December 2026, in Windows and Linux hook measurements.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A. Daemon identity | Threat T14 and the daemon lookup in daemon-control.ts. | Startup and delivery each request a proof. |
| B. First session | Issue #994 and the launcher's SQLite check in daemon-control.ts. | The launcher checks SQLite separately and Node resolves the daemon's imports at startup. |
| C. Local delivery | The hook host, receipt and bundle cost tests. | Top-level imports brought Git, presentation and the HTTP client into every hook. |

</details>

## 3. Where to look

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, Reach the recorded daemon, high risk, 366 lines; B, Start one daemon bundle, high risk, 382 lines; C, Load less to deliver events, high risk, 618 lines. Read first: src/runtime/daemon-control.ts, src/cli/daemon-entry.ts, src/presentation/hook-presentation.ts. To skim: 762 lines of tests and 5 lines of proof lifetime and one release note..">

1. **Read first**, 5 min: Check src/runtime/daemon-control.ts. Which lookup may reuse a proof?
2. **Read first**, 2 min: Read src/cli/daemon-entry.ts. Does SQLite open before the daemon claims its home?
3. **Read first**, 3 min: Read src/presentation/hook-presentation.ts. What does an idle hook still load?
4. 4 min: Startup: package.json, src/engine/package-root.ts, src/runtime/sqlite-repair.ts, src/runtime/daemon/engine-proof.ts, src/runtime/daemon/engine-pipe.ts.
5. 4 min: Hooks: src/harness/hook-host.ts, src/harness/hook-adapter.ts, src/harness/event-stream.ts, src/hosts/claude/claude-hook-adapter.ts, src/presentation/session-presentation.ts, src/engine/file-replace/async.ts, src/engine/secret-scrub.ts.
6. 4 min: Delivery: src/runtime/daemon/engine-link.ts, src/runtime/engine-service.ts, src/runtime/daemon/http.ts, src/api/mcp-bridge.ts, src/runtime/session-paths.ts, src/engine/adapter-contract.ts.
7. 4 min: Dependencies: src/engine/git.ts, src/engine/node/crypto.ts, src/engine/system-programs.ts, src/setup/published-packs.ts, src/engine/storage/hook-records/untaken-events.ts, src/engine/storage/rule-provenance-move.ts, src/engine/storage/windows-acl.ts.

**Then skim**, 3 min: Skim the release note and compare the proof window with threat T14.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, Windows proof, high risk: fails without the fix holds with a limit, independent review does not hold yet, users lose nothing holds with a limit, Windows 11: no new failure holds with a limit. B, Cold start, high risk: users lose nothing holds with a limit, Windows 11: no new failure holds with a limit. C, Hook imports, high risk: fails without the fix holds with a limit, independent review does not hold yet, users lose nothing holds with a limit, Windows 11: no new failure holds with a limit. CI at this head does not hold yet for every change.">

The earlier measurements isolate each change. They do not time this combined build.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| A. Windows proof | fails without the fix | The Windows lookup tests count pipe listings and proofs. The earlier component run recorded two of each before, one after. |
| A. Windows proof | independent review | Maintainers must decide whether the proof is recent enough. |
| A. Windows proof | users lose nothing | A changed record needs a new proof. The event still uses a separate connection. |
| A. Windows proof | Windows 11: no new failure | The Windows counts cover this change alone, not the combined build. |
| B. Cold start | users lose nothing | Ten Linux pairs, reviewed then revised: cold medians 1,438 and 1,385 ms, warm 341 and 309 ms. Median paired changes were +6.5 and -7.5 ms. Bundles matched byte for byte. All 40 calls kept context and valid links. Warm calls reused their daemon. |
| B. Cold start | Windows 11: no new failure | The earlier Windows cold start comparison covered the startup change alone. |
| C. Hook imports | fails without the fix | TypeScript rejected the transport at both the endpoint and the bridge before the fix and accepted it at both after the fix. |
| C. Hook imports | independent review | The reviewer asked to remove the cast to a full Fetch response. |
| C. Hook imports | users lose nothing | The bridge reads the status, headers and body. The transport still checks the recorded certificate for HTTPS. |
| C. Hook imports | Windows 11: no new failure | Windows import time barely changed after #1641. Without that change the import took longer. |
| A to C | CI at this head | No CI result for this revision. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. Reach the recorded daemon**, high risk. One idle Windows tool call went from two pipe listings and proofs to one each.

- **Problem:** A tool hook repeats the check it just made at startup.
- **Who meets it:** Windows users with a running daemon pay twice per tool call.
- **What it does:** The event lookup reuses the proof when the record matches, the process still runs and the check is at most 12 seconds old. The MCP bridge uses the actual daemon response type.
- **Risk:** High. The event uses a separate connection after the proof.
- **Check:** Compare the daemon identity checks with threat T14. Check when the hook discards the saved proof.
- **Picture:** Each Windows hook made two pipe listings and two proofs before, one of each after.
- **Method:** Earlier Windows 11 test of a built hook talking to a real daemon. These are counts per idle call, not latency.

**B. Start one daemon bundle**, high risk. In the earlier Linux comparison the first hook took 460 ms instead of 783.5 ms.

- **Problem:** When no daemon runs, the hook waits for many files to load and an extra process to check SQLite.
- **Who meets it:** Claude Code users starting a session after the daemon stopped.
- **What it does:** Bundle the daemon like the CLI. Open SQLite before claiming the daemon home. After an early exit the launcher can check the binding, repair it and retry once.
- **Risk:** High. A startup failure can leave the first session without its context.
- **Check:** Follow the version refusal before startup and the failure path back to the launcher. Check which error permits a repair.
- **Picture:** Earlier Linux cold starts took a median 783.5 milliseconds before and 460 milliseconds after.
- **Method:** Earlier Linux x64 comparison against 061750388b. Ten registered SessionStart calls per build with no running daemon. The bars show median microseconds, labels show milliseconds.

**C. Load less to deliver events**, high risk. After #1641, the installed hook's median Linux import fell from 47.80 to 45.12 ms.

- **Problem:** A fresh hook loads libraries it does not need to send a local event.
- **Who meets it:** Claude Code, Codex and Cursor start a new Node process for each hook call.
- **What it does:** Load the HTTP client on first use. Keep Git, the status line and the version library off an idle hook's path. The MCP bridge accepts the response fields the client supplies.
- **Risk:** High. A transport or fallback mistake can lose an event or send it twice.
- **Check:** Trace a receipt, a locked database and a failed request. Check the bridge reads only the response fields that exist.
- **Picture:** Importing the installed hook took 47.80 milliseconds before and 45.12 milliseconds after on Linux.
- **Method:** Earlier import comparison after #1641 on Linux x64. Twenty fresh processes per build. The bars show median microseconds, labels show milliseconds. This excludes event processing.

</details>

<details><summary><b>6. The decisions</b></summary>

**When must a hook prove the daemon again?** (ask 1)

**We chose** Reuse the proof at the first matching event lookup. **Would change our mind:** Keep the second proof if a separate connection must always prove identity anew.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Reuse a recent proof **(chosen)** | One listing and proof per idle call. | Remember the start proof within the hook. | The sending connection does not get a fresh proof. |
| Prove again at delivery | Checks the daemon again before sending. | Repeats the listing and proof for an unchanged record. | No change to the earlier behavior. |

**Evidence.** Windows hooks listed pipes and proved the same daemon twice per idle call. Reuse cut both counts to one. The limit applies at lookup, not when the event arrives.

**Which process should check SQLite first?** (ask 2)

**We chose** Let the daemon open an in-memory database before claiming its home. **Would change our mind:** Keep the separate check if repair has to precede any daemon launch.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Check in the daemon **(chosen)** | No separate probe for a healthy start. | An early exit can require repair and one retry. | The launcher no longer diagnoses a bad binding before starting the daemon. |
| Check in the launcher first | Diagnoses the binding before launching. | Every cold start waits for another process. | No change to the earlier behavior. |

**Evidence.** A healthy launch avoids a process. The earlier comparison also bundled the daemon, so its timing does not isolate the SQLite check.

</details>

<details><summary><b>7. How it fits</b></summary>

#1641 is on main. This change starts from it. Main at 9212fee5cb merged cleanly in a trial. Earlier trials: main at 99b50010a7, #1628, #1673, #1693, #1710, #1713, #1715, #1736 and #1739 merged cleanly.

The database fallback in #1641, now on main, lets the hook deliver a local event without loading the database first.

**What the second change meets.** Reconcile daemon startup in daemon-control.ts with #1626, and hook delivery, transport and tests with the draft #1717. #1714 merges cleanly with main. Its trial with this branch stops in a hook receipt test this change does not touch.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 1 limit that stays</summary>

1. **Windows 11** No fresh combined measurement on the busy Windows machine in #994.
2. **Concurrent sessions** No comparison of edit checks under concurrent load.
3. **SQLite repair** The test simulates a rebuild.

**Limits that stay**

- No signed-in Claude Code session. The hook starts from its registered command.

</details>

## 9. What we ask of you

Asks 1 and 2 rule on answers 1 and 2.

1. **May one event lookup use the proof for up to 12 seconds?** We recommend Yes, only for the same live daemon record..
2. **May the launcher wait for early exit before checking SQLite?** We recommend Yes, keep the daemon's check before it claims its home..

<details><summary><b>10. Evidence</b></summary>

The latest review asked for a description of the current head, no test hook in the shipped daemon entry and a bundle comparison that can fail.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | Run the bundle and Git start tests at 0a45d3830c3c, the head's tree | 4 of 4 and 25 passed, the Windows case skipped. The built daemon entry no longer holds the channel's name. |
| Linux x64 | Leave the engine's Git start off in the daemon entry | Both Linux daemon cases of the Git start test failed: Node started all 20 Git reads. |
| Linux x64 | Run the 11 unit test files that reach the changed modules and the hook bundle cost test | 506 passed with 6 skipped, and 6 of 6. |
| Linux x64 | Build the daemon for node24, or compare Node 24 builds with Node 22 builds | Both passed. esbuild writes the same file for both targets. |
| Linux x64 | Build the daemon with no target, with the bundle test of this head and of fca92c8 | The daemon row failed at its comparison in both. The code the daemon bundles holds `using` today. |
| Linux x64 | Run npm run build with its native part, the pre-commit check and Rerail's own rules at the head | All passed. The rules found nothing new. |

**Sources.** Issue #994, the reviews of fca92c8 and earlier heads, and earlier measurements of the individual changes.

</details>
