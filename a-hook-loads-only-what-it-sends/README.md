# Command hooks: send events without loading the local database first

For [pull request #1641](https://github.com/neralabs/rerail/pull/1641), head 243950f75b87. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Can hooks use a separate local runtime path and keep one event decoder?**

**We recommend:** load the runtime on demand and keep the shared Zod schemas.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 950 lines in 30 files: 787 ship, 163 are tests and text | Person. The package entry points need a maintainer's review. | Maintainer review. Check the package path and wire contract. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A. Command hook startup | Send an event or answer locally _(code)_ | Every hook loads local code _(built hook)_ | Closes the gap. |
| B. Wire checks | Validate the same event frames _(code)_ | Client imports the daemon service _(source imports)_ | Closes the gap. |

The delay appeared on a stopped Windows 11 checkout. All three command hooks load local runtime code before reading input.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A. Command hook startup | At main, src/harness/hook-host.ts imports RerailRuntime, then chooses the daemon or local path in runHostHookOnce. | Static local imports load SQLite and Drizzle before the hook can look at the input. |
| B. Wire checks | At main, src/runtime/engine-service.ts uses the shared event schemas in src/runtime/event-protocol.ts. | The HTTP client and daemon service shared a module rather than a separate transport and schema module. |

</details>

## 3. Where to look

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, Load the local code on demand, high risk, 353 lines; B, Share the event and receipt schemas, high risk, 434 lines. Read first: hook-host.ts, hook-fallback.ts, engine-link.ts. To skim: 162 lines of tests and 1 line of command hook startup.">

1. **Read first**, 2 min: hook-host.ts: stop check and package path. Does a confirmed stop skip the fallback?
2. **Read first**, 2 min: hook-fallback.ts: database and receipt. Which calls still need the database?
3. **Read first**, 2 min: engine-link.ts: request and reply validation. Do the hook and daemon still validate the same frames?
4. 2 min: package.json, build-hook-fallback.mjs, rerail-dev.mjs, package-root.ts, event-stream.ts, hook-embedded.ts.
5. 2 min: claude-hook.ts, codex-hook.ts, cursor-cloud.ts, cursor-hook.ts, engine-service.ts, event-protocol.ts.
6. 1 min: audit-store.ts, audit.ts, code-rule-bridge.ts, ledger-preimage.ts, database.ts, rerail-home.ts, session-records.ts.

**Then skim**, 2 min: Read the built embedded receipt case and the fresh-process import checks for the three command hooks.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, Local imports, high risk: independent review holds with a limit, users lose nothing holds with a limit. B, Shared schemas, high risk: independent review does not hold yet, users lose nothing holds with a limit, rules scan: nothing new holds with a limit. CI at this head does not hold yet for every change.">

Start with the extra package path and the shared event checks.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| A. Local imports | independent review | The stop test cannot distinguish a hook request timeout from an unexpected fallback load. |
| A. Local imports | users lose nothing | The built-hook test does not replace the package while a hook runs. |
| B. Shared schemas | independent review | The shared client path still needs independent review. |
| B. Shared schemas | users lose nothing | The daemon case uses a current daemon, not an older release. |
| B. Shared schemas | rules scan: nothing new | The receipt case expects a session note without a rule count. |
| A and B | CI at this head | Same-head CI has not run. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. Load the local code on demand**, high risk. A daemon-confirmed stop no longer loads SQLite.

- **Problem:** Even a stopped hook loads the database before it reads input.
- **Who meets it:** People who use Claude Code, Codex or Cursor with Rerail command hooks.
- **What it does:** Load the database fallback on demand. Keep the embedded runtime and its writer in a separate module.
- **Risk:** High: a missing package file can break a local check or lose a receipt.
- **Check:** Verify the built hook can answer a confirmed stop and leave a steer receipt before Stop begins.
- **Picture:** In the earlier Windows comparison, the stopped hook resolved SQLite at main but not with the import split.
- **Method:** Resolve imports in a fresh built Claude Code hook after a real daemon confirms a stop. Check whether Node attempts to resolve the SQLite binding.

**B. Share the event and receipt schemas**, high risk. The hook and daemon share one decoder instead of the draft's two.

- **Problem:** A duplicate decoder can reject a new field before the daemon gets the event.
- **Who meets it:** People whose hooks send event and receipt requests to Rerail.
- **What it does:** Keep the event, answer and refusal schemas. Move the receipt schema to the shared protocol module.
- **Risk:** High: callers can lose events or receipts if validation disagrees.
- **Check:** Read the request, reply and receipt validation in engine-link.ts and engine-service.ts.
- **Picture:** The previous draft had two event decoders. This revision uses one shared decoder, as main does.
- **Method:** Count the independent event decoders in the earlier draft c33e76794f03 and this revision. This comparison is a source count, not a speed measurement.

</details>

<details><summary><b>6. The decisions</b></summary>

**When does a hook load the database?**

**We chose** load it on demand. **Would change our mind:** An update can remove the fallback before the hook opens it.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| One bundle per hook | No lazy import from a changing install. | Every hook loads local code. | Nothing new; all hooks still pay the import cost. |
| Load a fallback on demand **(chosen)** | A daemon-backed hook can send without loading local code. | A local check or receipt can load both bundles. | A hook can lose the lazy file during package replacement. |

**Evidence.** In the earlier Windows 11 comparison, Node resolved SQLite on the original stop path.

**Use the same Zod schemas in the hook and daemon?**

**We chose** share the schemas rather than keep two decoders. **Would change our mind:** A measured cost specific to loading the event validators would justify revisiting it.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Share the schemas **(chosen)** | One place to change the event contract. | Each hook still loads Zod's validators. | No change to the intended wire contract. |
| Use a second event decoder | The hook can skip the shared event validators. | Every protocol change must update both readers. | The hook can reject a valid frame when the readers diverge. |

**Evidence.** The earlier import control replaced Zod and its validators together. It did not isolate the event schemas.

</details>

<details><summary><b>7. How it fits</b></summary>

In hook-host.ts, #1622 checks whether the daemon reply needs a session lock. The receipt callback loads the writer after output succeeds.

Main and four overlapping changes merge cleanly. #1587 conflicts in the headless scan test with or without this change.

**Shared files.** Main, #1530 and #1558 on package.json and #1628 on audit, storage and the code rule bridge merge cleanly. So do the history queries in #1528. For #1587, audit.ts merges cleanly but the headless scan test conflicts with or without this change. #1611 and #1560 merge cleanly.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 2 limits that stay</summary>

1. **Package replacement** The test does not replace an installed package with a hook in flight.
2. **Earlier stop decision** #1124 still asks to decide the stop before loading the Claude Code handler.

**Limits that stay**

- No rule format, data format, daemon endpoint or launcher cache setting changes.
- On Linux, the daemon child folder cleanup test exceeded 90 seconds at this merge and alone on main. The cause is unknown.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

Direct imports took about half as long. The complete stopped hook without a daemon still runs the local start check. These samples do not establish a speedup for that path.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | 20 direct imports per hook and build | Median ms, main to split: Claude Code 146.08 to 58.37, Codex 141.81 to 56.34, Cursor 127.48 to 64.22. |
| Windows 11 x64 | 20 direct imports per hook and build | Claude Code 150.02 to 71.51, Codex 139.54 to 70.73, Cursor 138.74 to 75.20 ms. |
| Linux and Windows | 20 complete stopped Claude Code hooks per build, no daemon | Linux median 192.02 to 182.07 ms; Windows launcher median 304.18 to 296.02 ms. Every hook answered {}. |

**Sources.** These samples compare main 0df8f0945d7d with b3b550895ec6 before the merge, not the current revision. Node 24.21.0, compile cache disabled. The test machines also ran other work.

</details>
