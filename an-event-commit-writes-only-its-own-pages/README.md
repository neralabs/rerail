# Recording an event writes less to disk

For the pull request of branch `JeanFrancoisGagne/an-event-commit-writes-only-its-own-pages`, not opened yet, head 5a7ec703dba9. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should Rerail keep a binary copy only when JSON loses information and index only the event kinds that need it?**

**We recommend:** a maintainer checks [the index rebuild and scrub recovery](#3-where-to-look) before approving, since this changes `src/engine/storage/` and `src/cli/`, high-risk paths in REVIEW.md. The upgrade leaves existing event rows alone.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 365 lines in 17 files: 152 ship, 213 are tests and text | Person approves. REVIEW.md requires approval for database and CLI changes. | Nothing. #1744 has Git merge conflicts in two shared files. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| The kind index | Lookups use the kind index _(code comment)_ | Every event writes a leaf of it _(WAL frames by owner)_ | Closes the gap. |
| The payload copy | Preserve the whole payload _(docs)_ | Even ordinary JSON gets a copy _(WAL frames by owner)_ | Closes the gap. |

On 19 December 2026 a count of the pages written per hook event showed the same cost at 100 MB and 2 GB on Linux.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| The kind index | On main, `src/engine/storage/schema.ts:477` indexes every event. `src/runtime/session-store.ts` describes a lookup as one read on `events_session_kind_sequence`. | SQLite needs the partial index condition in the query. `eventsOfKind` supplies it. Comparing SQL text made builds replace each other's indexes. A writer now reads the generation in the same SQLite schema row and checks again under the lock. An unmarked index counts as zero. This build writes one. Increase it when the index changes. Readers never need that upgrade. |
| The payload copy | On main, `docs/reference.md:168` says the writer stores a copy with every payload. `src/runtime/session-store.ts:1252` serializes it. `src/cli/scrub-cli.ts:109` and `:178` also write copies. | A successful JSON encoding can lose a Date's type, an undefined member or the sign of negative zero. Compare the parsed text with the original value and keep a binary copy when they differ or JSON fails. When only the text survives, report recovery of the payload rather than claiming to rebuild a binary copy. |

</details>

## 3. Where to look

1. **Read first**, 5 min: `database.ts`: check the generation twice. Can two builds share a file without replacing each other's index?
2. 8 min: `schema.ts`, `schema-sql.generated.ts`, `session-store.ts`, `repository-start.ts`, `feedback-cli.ts`, `rule-evidence.ts`, `event-payload.ts`, `scrub-cli.ts`.

**Then skim**, 3 min: Check the two competing writers, the kind reads' plans, page owners and copy fidelity. The reference describes the recovery message and when payload_v8 is null.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Event pages, medium risk: rules scan: nothing new does not hold yet, Windows 11: no new failure holds with a limit. CI at this head does not hold yet for every change.">

The 400 single-event commits saved 516 page writes. The kind index accounts for 436 of them.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Event pages | rules scan: nothing new | A person needs to review the database upgrade and the new recovery message. |
| Event pages | Windows 11: no new failure | Rule evidence looks up prompts and calls without the kind index and may examine the entire earlier session to find a prompt with text. |
| Event pages | CI at this head | See the checks on the pull request for hosted results. |

</details>

## 5. The changes

**An event writes its own pages**, medium risk: Through the daemon's path the store wrote 6.1525 pages per event on main and 4.8625 with this change.

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

#1744 has Git merge conflicts with this change in `scrub-cli.ts` and `session-store.ts`. Keep its audit history changes and this change's `binaryCopy`, `eventsOfKind` and recovery counter.

**Trial merges and shared files.** At 5a7ec703dba9 main 0108da61d6d7 and #1768 merge cleanly. #1718 has Git merge conflicts with main in two files this change does not touch. #1717 has the same 27 conflicts with main and with this change. It moves the steer receipt's writer into `steer-receipt-write.ts`, which stores a binary copy of every receipt: whichever lands second makes that writer call `binaryCopy`. #1590, #1673 and #1692 have Git merge conflicts only in files this change does not touch.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 4 limits that stay</summary>

1. **Linux x64** At 5a7ec703dba9 the whole CI passed on our fork, Rust tests included, and the six test files passed 30 runs of 30.
2. **Windows** At 5a7ec703dba9 every unit shard passed on our fork, and the six test files passed 30 runs of 30 beside their CI neighbours.
3. **macOS** One job of the Rust engine asks for it; no runner took it.

**Limits that stay**

- SQLite still updates `sqlite_sequence`. The remote outbox relies on event numbers never repeating after reset.
- Upgrading does not clear copies from existing rows.
- In a 200,000-event session with no prompt, rule evidence's prompt lookback takes 19 ms against 0.04 ms on main, and the support bundle's per-kind counts 64 ms against 7.9 ms.
- The first writer holds the lock to rebuild the index: 7.3 to 20.4 s at 12 GB. Hooks keep their events; a second writer of this build stops after 5 s; main's short-lived writers drop their records.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description separates the measurements at this head from the earlier ones it keeps.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | Store writes through the shared connection, main 75812009b9be and this change | After 3,000 warm events, 400 single-event commits wrote 2,461 and 1,945 pages. The table fell from 532 to 467, the kind index from 468 to 32, page one from 74 to 59. Duplicate keys stayed at 498, session order at 489 and sqlite_sequence at 400. |
| Linux x64 | Upgrade of files main and the older base wrote | Each reached the generation-one index in one writable open with main's new table present and every row by kind unchanged. A second open changed nothing. |
| Linux x64 | Main's build on a file this change upgraded, 076a3f232035 | Read-only, then writable: one partial kind index kept, schema version unchanged, the HUD's coverage and steer count and the session's gaps the same as before the upgrade. It recorded three events; this change's build then kept the index and read what main's build read after them. |
| Linux x64 | Kind reads' plans and short check, 125796e5134e | Both test files passed every case in three runs: session-store.test.ts in 5,130 ms, event-kind-reads.test.mjs in 42 ms (medians). Each of the 14 store reads, switched alone to main's filter, and eventsOfKind without the index's condition fail the plan case at its assertion; main's filter in feedback-cli.ts or repository-start.ts, and in nine of the ten Drizzle store reads, fails the short check; without the parentheses only the NOT case fails. |
| Linux x64 | Other writers during the rebuild of a 12 GB file main wrote, 5a7ec703dba9 | This build's rerail feedback held the lock 15.2 s. Main's running daemon answered 80 tool-call hooks in 0.14 to 0.24 s and kept every event. A second rerail feedback exited 1 after 5.6 s. A writer of this build failed after 5.9 s; a short-lived writer of main's build dropped its 2 records. During the daemon's own 7.3 s rebuild, 34 hooks answered in under 0.4 s, events kept. |
| Linux x64 | Callers' test files and page count, 125796e5134e | The test files of feedback-cli.ts, repository-start.ts and the store's other readers, six files: 139 cases passed, 7 skipped, none failed. Through the shared connection, 400 single-event commits wrote 4.8625 pages each, the same owners as at bd60a62b44fb; no row held a binary copy. |
| Linux x64 | Generation fingerprint at d4efb21cb7d4 | A changed condition and changed columns at generation one fail the fingerprint at its assertion. |
| Linux x64 | Reversals at b95919dbcfc9 | Seven focused cases passed. Each of 15 reversals failed its own case. Three edits that preserve behavior passed. The generated schema matched the source. |

**Sources.** The diff at 5a7ec703dba9 against main 0108da61d6d7, whose merge base 2c6e74e9041c it merges into 125796e5134e; main's side changed none of the 17 files. 125796e5134e changes the kind reads' tests, eventsOfKind's parentheses, comments and texts over 076a3f232035, which changes a release note and two comments over d4efb21cb7d4, where the runs named without a commit ran. The reversals at b95919dbcfc9 use the same product code but for the parentheses.

</details>
