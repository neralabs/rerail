# The daemon keeps its SQLite cache across hook events

For [pull request #1814](https://github.com/neralabs/rerail/pull/1814), head 6c4432e18c92. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Can the daemon share its SQLite connection without changing how writes wait or how readers notice commits?**

**We recommend:** approve after checking the writer's lock wait, how it defers a write inside a transaction and why the change feed keeps a separate observer.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 457 lines in 11 files: 250 ship, 207 are tests and text | Person approves. It changes the high-risk path `src/engine/storage/`. | Nothing. It needs no other change to work. | 3 |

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

**Then skim**, 5 min: Check client identity before opening the feed, version changes across events, both schema refusals, the wait after contention and the row after the transaction.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. One connection, medium risk: Windows 11: no new failure does not hold yet. CI at this head does not hold yet for every change.">

Check the sharing tests first. Windows 11 and CI remain open.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| One connection | Windows 11: no new failure | No Windows 11 run. |
| One connection | CI at this head | CI has not run at this commit. |

</details>

## 5. The changes

**Share the record writer's connection**, medium risk: Across three events the runtime's data_version stayed constant. The API and six runtimes shared the writer's client.

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

This change does not require a new session list query or a change to the status line. With #1716 or #1717, keep both native test imports. With #1744, keep the audit reader's opener and call `super(repositoryId)`. Main merged cleanly.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 2 limits that stay</summary>

1. **Two failures** at eaa31791b8d6 also occurred on main. One test disagreed with Git on a tie. The other missed a replaced folder.
2. **Windows 11** did not run.
3. **Pi** shares the catalog opener. The native test sends a prompt through OMP, not a separate Pi host.

**Limits that stay**

- Another process's commit can invalidate the daemon's page cache. A large scan can evict pages.
- The writer calls `client.pragma` twice per write to set the lock wait and restore it.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description gives page and read counts in Before and after, then the cases and their results in How you tested it.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | API and native prompt cases | Both caught separate connections. Now the stores share the writer's client and the native catalog's version stays constant. |
| Linux x64 | Three changed files, three runs | All 80 cases passed each time at eaa31791b8d6. The transaction cases cover both deferred and immediate mode. |
| Linux x64 | Six sessions, 100 MB | Pages per hook fell from 157.09 to 1.82. Daemon read calls fell from 294.78 to 83.31. |
| Linux x64 | Six sessions, 2 GB | Pages per hook fell from 1989.13 to 1574.45. The unchanged list query still accounts for 1514.41. |
| Linux x64 | Four sessions, 400 events | The daemon made 37,391 read calls before and 27,474 after. |
| Linux x64 | 20 changes reversed separately | All 21 runs failed at the intended point. Removing transaction deferral failed in both modes. Dropping a record on flush left no row after commit. |
| Linux x64 | 536 importer files at eaa31791b8d6 | 11,983 cases passed, 164 skipped and two failed. All 80 cases in the changed files passed again. |
| Linux x64 | Two filesystem cases on main | In 200 attempts each at 1775b902a3ce the replaced folder failed 163 times and the restored Git HEAD failed 18 times. |

**Sources.** The diff at eaa31791b8d6 against 1775b902a3ce and runs on a shared 16-core Linux machine. The page counts come from d6ee43caf05e. Only tests changed afterwards.

</details>
