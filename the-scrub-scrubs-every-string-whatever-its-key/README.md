# Scrub: a secret under any key its store does not keep goes

For [pull request #1447](https://github.com/neralabs/rerail/pull/1447), head 336e42a35e. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May the writers and `rerail scrub` share one list of stores for a session's records?**

**We recommend:** approve it: the scrub reads every listed store, TypeScript rejects fresh and spread store literals, and the Cursor transcript mark still syncs before rename.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 1,905 lines in 26 files: 923 ship, 44 run in every test run, 938 are tests and text | Person approves. A raw-text check in src/cli/, a high-risk path. | A person and CI. The changed command line needs a maintainer's review. | 5 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A. A stored violation | Findings scrubbed _(docs)_ | A renamed key kept it _(#1285's runs)_ | Closes the gap. |
| A. Ledgers, held steers | Ledgers scrubbed _(docs)_ | A changed key kept it _(#1289's runs)_ | Closes the gap. |
| B. Cursor transcript mark | Sync before rename _(main writer)_ | Rename with no sync _(write-order test)_ | Closes the gap. |

Found on 1 December 2026: the built CLI, a real daemon and the Claude Code hook, one key changed, on Linux x64 and Windows 11.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A. A stored violation | `docs/reference.md`: the scrub covers "audit findings (message, captured variables, fix text)". | `storedViolations` scrubbed three keys by name and passed every other key on as it was. |
| A. Ledgers, held steers | `docs/threat-model.md`: the scrub redacts "every recorded checkout's ledgers and held steers". | The writers and the scrub each kept a list of fields to scrub, and the scrub's schema dropped keys it did not know. |
| B. Cursor transcript mark | `cursor-transcript.ts` called `replaceFile`, which synced the temporary file. | The mark moved to the shared writer, which placed the file without a sync. |

</details>

## 3. Where to look

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, Read every listed store, high risk, 250 lines; B, Share the store writers, medium risk, 717 lines. Read first: scrub-cli.ts, session-records.ts, audit-store.ts. To skim: 922 lines of tests and 16 lines of what the scrub covers, and the fix.">

1. **Read first**, 2 min: `scrub-cli.ts`: `scrubRecordFile, underHookLock`. Does the scrub read every listed store in its disk form?
2. **Read first**, 2 min: `session-records.ts`: `writeRecord, listed`. Does the Cursor mark sync before rename, and do spreads lose the protected mark?
3. **Read first**, 2 min: `audit-store.ts`: `storedViolations, storedFailures`. Does the form redact every string except the fields needed to identify a finding?
4. 2 min: `secret-scrub.ts`, `hook-adapter.ts`, `claude-hook-adapter.ts`, `codex-hook-adapter.ts`, `cursor-cloud-session.ts`, `cursor-tool-calls.ts`.
5. 2 min: `cursor-transcript.ts`, `index.ts`, `owed-ledger.ts`, `runtime.ts`, `check-owned-builtins.mjs`.

**Then skim**, 1 min: The reference's lines on what the scrub covers, and the release note.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, Scrub stores, high risk: independent review does not hold yet, users lose nothing holds with a limit. B, Store writers, medium risk: independent review does not hold yet, users lose nothing holds with a limit. CI at this head does not hold yet for every change.">

The `rerail` command line needs a person's review.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| A. Scrub stores | independent review | The review of the four new fixes has not run. |
| A. Scrub stores | users lose nothing | The prior redaction comparison at `c35180d4e4` lost no spans that main redacted. This answer changes sync and types, not which strings are scrubbed. |
| B. Store writers | independent review | The review of the four new fixes has not run. |
| B. Store writers | users lose nothing | The prior redaction comparison at `c35180d4e4` lost no spans that main redacted. This answer changes sync and types, not which strings are scrubbed. |
| A and B | CI at this head | GitHub CI has not run at this commit. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. Read every listed store**, high risk. The scrub reaches four hook files it did not read before.

- **Problem:** The scrub selected fields and files by name. A secret could remain under a key it did not know.
- **Who meets it:** People scrubbing session records that already hold a secret. Field frequency is unknown.
- **What it does:** Walks each listed store in its disk form. A held file that is not JSON is named and left alone.
- **Risk:** High: the change edits the `rerail` command line.
- **Check:** Start at `scrubRecordFile`. It selects the form from the store, not a second list of files.
- **Picture:** Main read none of these four hook files; the new scrub reads all four.
- **Method:** Count hook file forms in the scrub at main and in `SESSION_RECORD_STORES` at `336e42a35e`. Excludes held steers and watermarks.

**B. Share the store writers**, medium risk. The transcript mark syncs before rename again.

- **Problem:** The shared whole-record writer dropped the Cursor transcript mark's sync before rename.
- **Who meets it:** Cursor users whose transcript mark is written before a crash.
- **What it does:** Routes only that mark through the synced replacement. TypeScript rejects fresh and spread literals for all three store writer kinds.
- **Risk:** Medium: changing these writes can affect what a hook reads at the next event.
- **Check:** Read `writeRecord` and the two Cursor reader schemas. The other eight stores do not gain a sync.
- **Picture:** The reviewed head did not sync the transcript mark. The new head syncs it once before rename.
- **Method:** The regression test records sync and rename calls while writing a mark on Linux x64 and Windows 11.

</details>

<details><summary><b>6. The decisions</b></summary>

**How do the writers and scrub stay on the same list?**

**We chose** One store list, with a protected mark on each store and a check on the ledger writes. **Would change our mind:** A check that also catches writes by another file function.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| One checked store list **(chosen)** | Both sides use one disk form per store. | The table needs an entry per store. | Nothing a reader sees. |
| Expand only the scrub | The scrub reads more keys and files. | Writers and scrub still choose separately. | A new writer can still store an unredacted secret. |

**Evidence.** At `438043817b` the compiler accepted spread stores. It rejects spreads sent to the three shared writers at `336e42a35e`.

</details>

<details><summary><b>7. How it fits</b></summary>

Main `328864acf9` merges cleanly. #1449 shares the host files; #1450 shares the check script. Keep the Cursor mark synced in either order. #1292 and #1293 are other defects in the same scrubs and stay their own changes; the rest of #1421's design stays for later.

This change stands on main. #1449 and #1450 touch some of the same files but neither needs to land first.

</details>

<details><summary><b>8. What is not covered</b>: 5 not verified</summary>

1. **A value under an identity name** of a violation or a failure is kept as written, a secret a hand edit puts there included; a case pins each name.
2. **A held file that is no JSON** is named and stays as it was. The scrub exits 1.
3. **A file path holding a secret** stays in a ledger line, as at main, as it does in a stored violation; a case pins each value.
4. **macOS** never ran.
5. **The type check** rejects fresh and spread stores but does not catch a cast or a direct file write.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "How you tested it" holds the reds, the mutants, the differential, the importers and the repeats; "Decisions" holds the options.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | `336e42a35e`, PR shard files | 24 files, 745 passed. Type check passed. |
| Linux x64 and Windows 11 | `438043817b` with the new transcript test | One failure per system: rename without sync. |
| Linux x64 | Wrong Cursor keys at `438043817b` | TypeScript accepted each one. |
| Windows 11 | `336e42a35e`, PR shard files | All 24 files passed. |

**Sources.** The diff of `336e42a35e` against `328864acf9` and the runs in the pull request description.

</details>
