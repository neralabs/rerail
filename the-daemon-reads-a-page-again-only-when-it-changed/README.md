# The daemon keeps its SQLite cache across hook events

For the pull request of branch `JeanFrancoisGagne/the-daemon-reads-a-page-again-only-when-it-changed`, not opened yet, head ccfd7ee0e8d9. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Can the daemon share its SQLite connection without changing how writes wait or how readers notice commits?**

**We recommend:** approve after checking the writer's lock wait, how it defers a write inside a transaction and why the change feed keeps a separate observer.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 517 lines in 11 files: 261 ship, 256 are tests and text | Person approves. A person must review `src/engine/storage/` under `REVIEW.md:61,92,109`. | Nothing. It needs no other change to work. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| The writer's connection | One writer per database file _(code comment)_ | Readers lost cached pages every event _(#1802)_ | Closes the gap. |

On 19 December 2026 a Linux run counted the daemon's page reads per event at 100 MB and 2 GB.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| The writer's connection | At `1775b902a3ce`, `src/engine/storage/record-writes.ts:9` says "One writer per database file in a process, whatever store calls it". `src/runtime/session-store.ts:865` says "The queued record writer keeps its own." | SQLite discards a reader's cached pages when it sees another connection commit. Each recorded hook event made the next check read unchanged pages again. |

</details>

## 3. Where to look

1. **Read first**, 10 min: `record-writes.ts`: `borrowConnection`, `connectionTo`, `#makeNow`, `#madeInTransaction`. Does the writer restore the lock wait and stay out of a store's transaction?
2. 6 min: `database.ts`, `stores.ts`, `session-store.ts`, `audit-store.ts`, `presentation-preference-store.ts` and `code-rule-dsl-catalog.ts`.

**Then skim**, 5 min: Check client identity, events before versions, both schema refusals, the wait after contention and the HUD trace against a read-only reader.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. One connection, medium risk: Windows 11: no new failure does not hold yet. CI at this head does not hold yet for every change.">

Check the sharing tests first. Windows 11 and CI remain open.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| One connection | Windows 11: no new failure | No Windows 11 run covers this revision. |
| One connection | CI at this head | CI has not run at this commit. |

</details>

## 5. The changes

**Share the record writer's connection**, medium risk: The runtime keeps its cache across record writes. The HUD reads rules like a read-only viewer.

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

This change does not require a new session list query or a change to the status line. With #1716 or #1717, keep both native test imports. With #1744, keep the audit reader's opener and call `super(repositoryId)`. Main merged cleanly.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 5 limits that stay</summary>

1. **Importers** include 536 files after 15 exclusions and 20 that need pack fixtures. At 0c5af5f0e1 the Git message tie case failed on both source trees. We did not repeat the full selection at this revision.
2. **Windows 11** did not run at this commit. Linux resident memory cannot establish a Windows working set.
3. **Pi** shares the catalog opener. The native test sends a prompt through OMP, not a separate Pi host.

**Limits that stay**

- At 2 GB the session list can evict pages the checks need from the shared cache. Another process's commit can still reset it.
- `borrowConnection` uses `resolve(path)`, not the real path. Links or letter case can split the cache.
- Without a supplied connection these sites open their own: session-store.ts:911, audit-control.ts:349, audit-store.ts:1347, code-rule-dsl-catalog.ts:849, repository-start.ts:331, rule-store.ts:202 and code-rule-enforcer.ts:846.
- A new viewer could record rules. `recorded-rules.ts:416,428,660` checks the client's read-only flag, but the shared client can write. The HUD skips recording. Audit and preference reads never call it.
- No case checks restoration of the lock wait after a write throws.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description gives the comparison in Before and after, then the cases and their results in How you tested it.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | One session detail request | At 6c4432e18c the shared HUD ran nine rule statements against the read-only viewer's two. At ccfd7ee0e8d9 their statements matched. The test also rejected an empty trace. |
| Linux x64 | Six sessions, 696 events | In three pairs per size, median daemon reads fell from 151,888 to 55,813 at 100 MB and from 1,257,569 to 1,156,582 at 2 GB. We do not know why worker reads nearly doubled at 100 MB but fell at 2 GB. |
| Linux x64 | Cost of sharing | Median SQL statements rose at both sizes. Three runs took longer and three took less time. At 2 GB the session list caused 96% of page misses. |
| Linux x64 | 90 minutes at 100 MB | Private resident memory ended at 199 MiB against main's 205 MiB. Both ended with 44,952 events. We do not know why the change produced 2,347 audits against main's 2,351. |
| Linux x64 | Changed files and rules | At ccfd7ee0e8d9 all 82 cases in three files passed three times. The build from main ran 91 rules and found no new violations. Published 0.1.1 could not load the pack. |
| Linux x64 | Before sending | We run the two test files changed in the last commit 30 times on GitHub's runner: record-writes.test.ts and runtime-database.test.ts. |
| Git | Trial merge | Main at 24dd7397d5 merged cleanly. Three other changes overlap in the native test or the audit store. |

**Sources.** Diff at ccfd7ee0e8d9 against 24dd7397d5. The last commit changed the record writer and its tests. The writer now reads PRAGMA busy_timeout before each lock attempt so it can restore the caller's wait. The paired runs and 90-minute memory measurements at 0c5af5f0e1bf on Linux x64 predate that extra read.

</details>
