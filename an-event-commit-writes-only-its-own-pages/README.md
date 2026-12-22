# Recording an event writes less to disk

For [pull request #1855](https://github.com/neralabs/rerail/pull/1855), head 076a3f232035. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should Rerail keep a binary copy only when JSON loses information and index only the event kinds that need it?**

**We recommend:** a maintainer checks [the index rebuild and scrub recovery](#3-where-to-look) before approving, since this changes `src/engine/storage/` and `src/cli/`, high-risk paths in REVIEW.md. The upgrade leaves existing event rows alone.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 461 lines in 17 files: 142 ship, 319 are tests and text | Person approves. REVIEW.md requires approval for database and CLI changes. | Nothing. #1744 has Git merge conflicts in two shared files. | 3 |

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

**Then skim**, 3 min: Check the two competing writers, the kind-filter check, page owners, coverage plans and copy fidelity. The reference describes the recovery message.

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

**Trial merges and shared files.** At d4efb21cb7d4 main and #1768 merge cleanly. #1718 has a Git merge conflict in `repository-start.ts` as it does with main alone. #1717 moves the steer receipt's writer into `steer-receipt-write.ts`, which stores a binary copy of every receipt: whichever lands second makes that writer call `binaryCopy`. #1590, #1673 and #1692 have Git merge conflicts only in files this change does not touch. A new read of an indexed kind, such as `steering-delivered`, that skips `eventsOfKind` fails the kind-filter check.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 4 limits that stay</summary>

1. **Linux x64** The whole CI passed on our fork at d4efb21cb7d4, the Rust tests aside. At this head all six changed test files passed 30 runs in a row on Linux and Windows.
2. **Windows** Every unit shard passed on our fork at d4efb21cb7d4.
3. **macOS** It did not run.

**Limits that stay**

- SQLite still updates `sqlite_sequence`. The remote outbox relies on event numbers never repeating after reset.
- Upgrading does not clear copies from existing rows.
- In a 200,000-event session with no prompt, rule evidence's prompt lookback takes 19 ms against 0.04 ms on main, and the support bundle's per-kind counts 64 ms against 7.9 ms.
- The first writer holds the lock to rebuild the index. It took 117 ms at 103 MB and 1,616 ms at 2 GB. Equal and newer generations need no rebuild.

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
| Linux x64 | Kind-filter check and fingerprint at d4efb21cb7d4 | Five rewrites the old check refused and eight older harmless edits pass. Thirteen bare filters each fail at their own line, three of which the old check passed. A changed condition and changed columns at generation one fail the new fingerprint. |
| Linux x64 | First writable open at 103 MB and 2 GB, b95919dbcfc9 | Rebuilding wrote 2,060,032 and 42,621,432 log bytes. A second open after a checkpoint wrote none. Load was 13.18 on 16 cores. |
| Linux x64 | Reversals at b95919dbcfc9 | Seven focused cases passed. Each of 15 reversals failed its own case. Three edits that preserve behavior passed. The generated schema matched the source. |
| Linux x64 | Six sessions at 100 MB and 2 GB | Pages per hook event fell from 7.44 and 7.40 on main to 5.63 and 5.57 at a7445b7f3bb9. This predates the index check and scrub changes. |

**Sources.** The diff at 076a3f232035 against main 75812009b9be; 076a3f232035 changes only a release note and two comments over d4efb21cb7d4, where the runs named without a commit ran. The upgrade timings and reversals at b95919dbcfc9 use the same product code. The hook figures come from a7445b7f3bb9.

</details>
