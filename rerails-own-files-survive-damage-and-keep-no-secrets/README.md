# Storage: scrub damaged records, preserve later writes and report lost history

For [pull request #1714](https://github.com/neralabs/rerail/pull/1714), head 2138f9e9f8d8. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May scrub discard the only unreadable copy of an event payload?**

1. Removing a binary-only payload loses it for good.
2. Sync added about 5.5 ms per replacement, over the 5 ms allowance. **Changes the intent.**

**We recommend:** rebuild from cleaned JSON when possible and remove unreadable bytes that could still hold secrets.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 2,676 lines in 69 files: 1,376 ship, 1,300 are tests and text | Code owners. Storage and CLI changes require review. | Two decisions. Code owners decide #1271 and #1407. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A. Event copies | Clean events and audits _(reference)_ | One bad copy stops cleanup _(#1271)_ | Closes the gap, changes answer 1. Rebuild from JSON or remove unreadable bytes. |
| A. Session files | Clean complete lines _(reference)_ | Joined lines and copies keep secrets _(#1293)_ | Closes the gap. |
| A. Held steer copies | Clean held steers _(reference)_ | Copies cause a permanent retry _(#1292)_ | Closes the gap. |
| A. Hook failures | Redact hook failures _(issue #1421)_ | Both logs keep secrets _(#1421)_ | Closes the gap. |
| B. Held steers | Skip the wait _(Existing cost test)_ | Contents at risk _(Write trace)_ | **CHANGES THE INTENT: ANSWER 2.** Wait before rename. A maintainer must agree. |
| B. Ledger replay | Replay saved entries _(Reference)_ | Lost entries _(Replay test)_ | Closes the gap. Check the tail |
| C. A damaged page | Status reports an engine problem _(docs)_ | Hooks fail, status exits 0 _(#1210, session cases)_ | Closes the gap by reporting damage and rechecking on restart. |
| D. An omitted row | Identify the skipped row _(docs)_ | Only a hook saw it _(#1236, CLI case)_ | Closes the gap by storing notices with the upgrade. |

The eight issues describe failures when reading, cleaning and replacing records.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A. Event copies | `docs/reference.md:193` lists event payloads and audits. Line 160 names the binary copy and JSON placeholder. | The decode at `scrub-cli.ts:156` throws inside the transaction. A rejected update can also roll back the batch. |
| A. Session files | `docs/reference.md:194` says `Every text of each line is scrubbed`. | `scrub-cli.ts:664` treats damaged text like an unfinished append. Line 833 opens only the original. |
| A. Held steer copies | `docs/reference.md:195` includes held steer files. It also requires exit 1 for a file that is not JSON. | `scrub-cli.ts:752` asks for a lock that `hook-adapter.ts:450` accepts only for session digests. |
| A. Hook failures | `docs/privacy.md:128` describes the live and previous logs. Issue #1421 asks to include both in scrub. | `hook-failures.ts:130` saves raw messages. `scrub-cli.ts:1024` reads only the daemon log. |
| B. Held steers | Issue #1407 and main's decision at src/engine/storage/ledger-paths.ts:271-274. | The session writer skipped sync unless a store opted in. Only the Cursor transcript mark did. |
| B. Ledger replay | Issue #1420, docs/reference.md:194 and test/runtime/runtime/session-records.test.ts. | The end seen on open or after a failed write can change before the next append. |
| C. A damaged page | `docs/reference.md:436` at `e808e991aa43` gives exits 3 for a stopped daemon, 4 for no answer and 5 for engine or model problems. | Callers could swallow a failed read. Remote status opened the file directly. A process cannot remember damage after restart, and a repair can keep the file identity. |
| D. An omitted row | `docs/how-setup-works.md:844-845` at `e808e991aa43`: "the process that ran the step names the row once on its error output" and "a hook's error output reaches no one". | `applySchema` printed after commit. The completed step never runs again, and no row kept its message. |

</details>

## 3. Where to look

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, Clean damaged records and hook logs, high risk, 637 lines; B, Protect session writes, high risk, 167 lines; C, Report database damage, including remote status, medium risk, 486 lines; D, Remember what an upgrade omitted, medium risk, 86 lines. Read first: scrub-cli.ts, session-records.ts, observed-sqlite.ts. To skim: 1,204 lines of tests and 96 lines of storage, commands, troubleshooting and release notes.">

1. **Read first**, 4 min: `scrub-cli.ts`: event recovery. When does cleanup lose the only copy?
2. **Read first**, 4 min: `session-records.ts`: retry after a partial write. Can a retry cut a completed rewrite?
3. **Read first**, 4 min: `observed-sqlite.ts`: calls after open. Do later counters see all four connection methods and queries on existing statements?
4. 6 min: Cleanup and appends: `check-owned-builtins.mjs`, `event-payload.ts`, `hook-failures.ts`, `private-files.ts`, `rerail-home.ts`, `remote-outbox.ts`, `session-store.ts`, `file-replace.ts`, `async.ts`, `file-lines.ts`, `ledger-paths.ts`, `claude-hook-adapter.ts`, `runtime.ts`.
5. 6 min: Notices: `database.ts`, `migrations.ts`, `schema.ts`, `index.ts`, `schema-sql.ts`, `schema-sql.generated.ts`, `support-bundle.ts`.
6. 6 min: Hooks: `hook-host.ts`, `claude-hook.ts`, `codex-hook.ts`, `cursor-hook.ts`, `cursor-hook-adapter.ts`, `rerail-summary.ts`.
7. 6 min: Damage reports: `stores.ts`, `cli.ts`, `project-cli.ts`, `daemon.ts`, `history-sync.ts`, `database-damage.ts`, `write-lock-wait-worker.ts`, `daemon-control.ts`, `engine-service.ts`, `event-protocol.ts`.

**Then skim**, 5 min: Check the warnings, saved bytes and upgrade notices.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, Scrub, high risk: independent review does not hold yet, users lose nothing holds with a limit, Windows 11: no new failure does not hold yet. B, Session files, high risk: independent review does not hold yet, users lose nothing holds with a limit, Windows 11: no new failure does not hold yet. C, Database, medium risk: independent review does not hold yet, users lose nothing holds with a limit, Windows 11: no new failure does not hold yet. D, Skipped rows, medium risk: independent review does not hold yet, Windows 11: no new failure does not hold yet. CI at this head does not hold yet for every change.">

The two choices that need approval are data loss and waiting for disk.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| A. Scrub | independent review | No independent review of this revision. |
| A. Scrub | users lose nothing | Only the placeholder survives if scrub cannot rebuild an unreadable payload. A rejected row still needs attention. |
| A. Scrub | Windows 11: no new failure | No Windows 11 run at this revision. |
| B. Session files | independent review | No independent review of this revision. |
| B. Session files | users lose nothing | Sync protects contents, not the directory. Waiting for disk exceeded 5 ms. Concurrent writers can still interleave. |
| B. Session files | Windows 11: no new failure | No Windows 11 run at this revision. |
| C. Database | independent review | No independent review of this revision. |
| C. Database | users lose nothing | HTTP kept status 400. Scripts now see exit 5 instead of success after damage. |
| C. Database | Windows 11: no new failure | No Windows 11 run at this revision. |
| D. Skipped rows | independent review | No independent review of this revision. |
| D. Skipped rows | Windows 11: no new failure | No Windows 11 run at this revision. |
| A to D | CI at this head | No pull request CI result for this revision. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. Clean damaged records and hook logs**, high risk. Scrub recovers events from JSON and checks copies anywhere under `.rerail/sessions/`.

- **Problem:** One unreadable event stops cleanup. A copy can keep a secret through every retry.
- **Who meets it:** People cleaning stored sessions before sharing diagnostic data.
- **What it does:** Rebuild from clean JSON. Name each copy cleaned through its last byte. Skip links and leave live appends intact. Redact failures and scrub both log parts.
- **Risk:** High. When the JSON holds only a placeholder, removing the binary copy loses the payload.
- **Check:** Compare parsed copies and check for the original token. A stray file without JSON or a newline must still give exit 1 on the second run.
- **Picture:** Of four copies, none passed before the folder fix. All four pass now.
- **Method:** Put the same held steer under four folder names. Count copies that lost the secret with exit 0, before this folder fix and after it.

**B. Protect session writes**, high risk. A surviving filename should point to all the steers the hook saved.

- **Problem:** A cut line can hide the next good entry. A crash can leave a filename without the text.
- **Who meets it:** A coding agent waiting to receive instructions on its next turn.
- **What it does:** Check the live end before trimming or appending. Sync nonempty replacements before rename. Skip empty markers.
- **Risk:** High. The hook waits while the operating system writes to disk.
- **Check:** Compare the bytes at the last successful sync with the file read at the published path. Check the previous contents and count syncs for empty markers.
- **Picture:** Across two publications, the base syncs neither replacement. The proposed writer syncs both.
- **Method:** The existing crash model records bytes at a successful sync. The file operations are real. No power cut is involved.

**C. Report database damage, including remote status**, medium risk. Linux x64: 0 of 3 refused starts gave recovery advice before, 3 of 3 now.

- **Problem:** One checkout can lose events while another still works and status reports success.
- **Who meets it:** People whose checkout reads a damaged page. #1210 shows a second checkout still working. It does not measure how often damage occurs.
- **What it does:** Status reports damage even on a local outbox read. Scrub and reset give the same recovery steps instead of suggesting a retry. A restart checks reported files.
- **Risk:** Medium: scripts can see exit 5 instead of 0. Checking a large reported file can delay daemon startup.
- **Check:** Damage the events page with a remote configured. Check exit 5 with a running daemon and 3 when stopped. Install counters after opening the connection.
- **Picture:** In the earlier Linux comparison all three hooks gave recovery advice after the fix, none before.
- **Method:** One Linux x64 start per host against a running daemon with an unreadable audit_settings page. Compare the Claude Code and Codex systemMessage and Cursor's additional_context with the expected recovery steps.

**D. Remember what an upgrade omitted**, medium risk. Linux x64: later status named the skipped request 0 times before and once now.

- **Problem:** An upgrade can omit a request or audit from the history it builds. A hook runs the step once and the person never sees its warning.
- **Who meets it:** Anyone whose database upgrade encounters a broken list. #1236 gives a scan request with a truncated list of audits.
- **What it does:** `runSteps` stores each message with its audit or request before commit. `applySchema` prints it afterwards. `upgradeNoticeLines` adds the current file path when status or the support bundle reads it. Deleting the source row removes its notices.
- **Risk:** Medium: a separate commit could lose a warning. A notice without its source could outlive a reset or disappear with another repository's history.
- **Check:** Check that the migration, notices and version stamp commit together. Check the bundle scrub and the foreign keys for requests and audits. Reset one of two repositories sharing a database.
- **Picture:** After an upgrade at session start, status printed no line naming request-1 on main and one at this revision.
- **Method:** On Linux x64, truncate the audit list of request-1 and remove the audits-origin step. Open through the session-start reader and close it. Main lost the notice. The test also mends the row before reading status and collecting the bundle.

</details>

<details><summary><b>6. The decisions</b></summary>

**What should a hook do before publishing a nonempty replacement?** (ask 2)

**We chose** Use the existing full sync, subject to approval for the cost. **Would change our mind:** Prefer a cheaper method if it protects the same bytes within the allowance.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Full sync **(chosen)** | One rule for every nonempty replacement. | The hook waits for the disk. | Exceeded the 5 ms allowance in Linux comparisons. |
| Data-only sync | Flush contents and the metadata needed to read them. | Another write path for little measured benefit. | Also exceeded 5 ms. |
| Write-through | Ask for durable writes when opening the file. | Needs a fallback where unavailable. | Also exceeded 5 ms. Only the timing comparison completed. |
| Skip sync | Keeps the previous timing. | Leaves the crash window open. | A surviving name can point to missing text. |

**Evidence.** Earlier Linux measurements added 10.643 ms per Cursor tool call and 5.470 ms per Codex Stop. A comparison added 5.42 ms for full sync, 5.23 for data-only sync and 5.55 for write-through.

**Keep bytes this version cannot decode?** (ask 1)

**We chose** to remove unreadable bytes and rebuild from real JSON, subject to code owner approval. **Would change our mind:** A way to recover a binary-only payload without leaving a secret on disk.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Replace unreadable bytes **(chosen)** | Cleanup can finish. | Only the JSON value survives. | A binary-only payload is lost. |
| Keep bytes and exit 1 | Another runtime might recover the payload. | The bytes can contain secrets. | Retrying cannot finish cleanup. |
| Drop without rebuilding | Removes the damaged bytes. | Wastes intact JSON. | A binary reader loses recoverable values. |

**Evidence.** The database case checks secret and clean JSON, plain text and the binary-only placeholder.

**Where should Rerail detect damage and when should it clear the warning?**

**We chose** report at the connection and recheck the reported file at daemon startup. **Would change our mind:** A driver change that provides the same coverage without wrapping statements.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Catch only failed events | A small change in the event handler. | Other readers need their own catches. | Native sessions, timers and local hooks can fail without a report. |
| Remember only the file identity | A warning across restarts. | No way to confirm an in-place repair. | Status can keep exiting 5 on a restored file. |
| Recheck the reported file **(chosen)** | A restart preserves a justified warning and clears one after a successful check. | One quick check at startup on a reported file. | Scripts see exit 5 instead of 0 after damage. |

**Evidence.** With the same file identity, status exited 5 before the startup check and 0 after it passed. A still damaged page kept exit 5.

</details>

<details><summary><b>7. How it fits</b></summary>

Main, #1713, #1715 and #1718 merged cleanly in trials. Five trials found conflicts. Seven revisions were unavailable.

Conflicts involve the CLI, home paths, engine tests, hook replies and session records.

**Shared files.** Trial merges with main, #1713, #1715 and #1718 were clean. Resolve the CLI in #1626, home paths and permissions in #1689, engine tests in #1692 and the built hook test in #1716 and #1717. Keep both ownership checks, hook replies and session records in #1717. Seven revisions were unavailable for a trial. Compare docs in #1590, #1673 and #1693, migrations and outbox reads in #1628, exports in #1694 and #1724, and exports, summaries and runtime handling in #1736.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 3 limits that stay</summary>

1. **Windows 11** No Windows run on this revision.
2. **Real agents** Tests cover hook replies, not how each application displays them.
3. **Durability** No physical crash, power cut or concurrent load measurement.

**Limits that stay**

- A later runtime might decode a discarded payload. An unfinished live line can still contain a secret, and scrub then exits 1.
- No database repair or replay. A read-only directory can prevent recording damage. Past upgrades cannot supply notices.
- A file sync does not sync its directory. Concurrent writers can interleave.

</details>

## 9. What we ask of you

Asks 1 and 2 rule on answers 1 and 2.

1. **Code owners, for #1271 may scrub discard the only unreadable payload when JSON holds just the node:v8 placeholder?** We recommend removing it and reporting the loss.
2. **Code owners, for #1407 may a hook spend about 5.5 ms per synced replacement, over its 5 ms allowance?** We recommend waiting for disk, subject to approval.
3. **Where should damage and omissions appear?** We recommend status, affected sessions and logs, plus omissions in support bundles.

<details><summary><b>10. Evidence</b></summary>

These Linux x64 results distinguish the individual fixes from the combined change.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | 2138f9e9f8d8 | Six cases red at cd775345270f pass here: the moved hook log's cut line, exit 0 with unfinished lines, retry advice for an unknown writer, one copy count, /rerail with a stopped daemon, the append's error. Ten isolated changes each failed a case. 19 files: 534 passed. 583 importers: 13,851 passed, three failed; two fail at main too, one hit a 60 s limit under load. |
| Linux x64 | cd775345270f | Five cases failed at e251b2950888. Here 10 focused cases passed. Each of 13 isolated changes failed its intended test. Scrub cleaned both copies and kept a readable undefined. Three damage cases gave the status advice. In 19 files, 531 passed and four skipped. No lost redactions across 1,464 texts. The wider 583-file run did not finish. |
| Linux x64 | e251b2950888 | Three failed at 5a9fd744f460. All 10 focused tests passed at e251b2950888. In 19 changed files, 526 passed and four skipped. Tests caught 12 faults, including a 5,000 ms timeout. Across 583 unit files, 13,844 passed, 178 skipped and two failed: Git message selection and process reuse after folder replacement. A separate complexity count peaked at 6. |
| Linux x64 | Scrub at 6fd218191473 | 329 passed, one skipped. All 19 focused cases passed. Tests caught 39 earlier faults and 16 here. No lost redactions across 1,435 texts. |
| Linux x64 | Ledger at ffa332d77629 | 232 passed and four skipped in seven files. Five compiled replays kept both good records. Five isolated retry faults failed the intended assertions. |
| Linux x64 | Database at eaa5c1bc42f8 | 50 tests in five files and the daemon timer integration passed. Nine SQL executions, no new prepares. Tests caught ten earlier faults and the frozen method lookup. |
| Linux x64 | 101d363f96b9 | Five audit cases failed at dcfafd923b44 before the wider run stopped. The wrapper now preserves methods on individual statements. All 72 audit tests, both SQL counts, seven OMP cases, six bundle checks, the timer test and the structure check passed. That run stopped short of 581 files. |
| Linux x64 | 6a5d4d4f41df | 665 passed, four skipped in 28 files. All six built starts gave advice after the reader and hook shared the file path. Restoring separate maps failed the new test. No npm packages at command hook or OMP startup. That revision lacked a full build and a result for all 611 files. |

**Sources.** Diff against `e808e991aa43`, issues #1271, #1293, #1292, #1421, #1420, #1407, #1210 and #1236 and the Linux runs in the description.

</details>
