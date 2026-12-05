# Files renamed or linked into place are synced first

For [pull request #1450](https://github.com/neralabs/rerail/pull/1450), head daef0c09ea. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May files Rerail renames or links into place be synced first through `file-replace.ts`, with `npm run check` holding writers there, session records aside?**

**We recommend:** approve it: the clone's id file and `rerail update`'s lock are synced first; its database copy, synced by SQLite, joins the owner; session records stay unsynced: a sync cost a hook 5.5 ms on Linux.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 871 lines in 18 files: 312 ship, 559 are tests and text | Careful. It edits `src/engine/storage/` and `src/cli/`, high-risk paths. | Nothing. On `main` 328864acf9; draft #1449 conflicts in the check. | 5 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A. The next writer | One writer places a file _(code comment)_ | Writers kept their own copies _(reviews of the fixes)_ | Closes the gap. |
| B. Session records | Hooks never wait on the disk _(release note)_ | A sync cost each hook _(timing)_ | Closes the gap. Records stay unsynced, as at main |
| C. The clone's id file | Writes survive a crash _(release note)_ | The id linked before a sync _(watched calls, #1410)_ | Closes the gap. |
| D. The update's copy | One owner renames every file _(code comment)_ | Copy renamed outside the owner _(the new check row)_ | Closes the gap. |
| E. The update's lock | A lock that works without the engine _(code comment)_ | Owner renamed in before a sync _(a review)_ | Closes the gap by writing the owner file through `replaceFile`. |

Found on 3 to 5 December 2026 on Linux x64, beside #1382, in reviews of the first fixes, and by timing a hook's writes.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A. The next writer | `src/engine/file-replace.ts` at `main`, its opening comment: "Every rename in `src/` goes through them: `npm run check:owned-builtins` fails on any other." #1420 proposes a guard for "no new file renamed or linked into place outside `file-replace.ts`". | The check's `file-replace` row owns `rename` and `renameSync` of `node:fs` alone; `renameWithRetry` is open to any file, and `link` to none of the rows. |
| B. Session records | 0.2.2's release note in `CHANGELOG.md`: "Hooks no longer wait for the disk at each write, up to a second when busy." | A hook rewrites these records while its coding agent waits, and its answer is its process's exit, so it cannot answer before a sync. |
| C. The clone's id file | #1382's release note, as above; `docs/rule-scoping.md` says the clone id lives in `rerail-repository-id`. | `readOrCreateIdentity` (`src/engine/catalog/repository-identity.ts`) links rather than renames, so it kept its own copy of the write. |
| D. The update's copy | `src/engine/file-replace.ts` at `main`, its opening comment: "Every rename in `src/` goes through them: `npm run check:owned-builtins` fails on any other." `docs/how-setup-works.md` names the copy: `rerail.sqlite.pre-update`, the database before the now-active version. | `keepSnapshot` (`src/cli/project-cli.ts`) called `renameWithRetrySync` on the staged copy. SQLite 3.53.4 gives a `VACUUM INTO` copy the source's sync level and syncs it at commit; Rerail's read-only source keeps SQLite's default, which syncs. |
| E. The update's lock | `src/engine/native/file-lock.ts` at `main`, its opening comment: "`rerail update` is how a person replaces a Rerail whose engine does not load, so the update lock alone asks for a lock that works without it." | `takeFolderLock` wrote the owner with `writeFile`, which the check did not watch, and the table excused the folder's rename. |

</details>

## 3. Where to look

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, One owner, and a check, medium risk, 236 lines; B, Session records stay unsynced, low risk, 33 lines; C, Clone id linked after its sync, low risk, 22 lines; D, The update&#x27;s copy through the owner, low risk, 13 lines; E, The update&#x27;s lock synced, low risk, 8 lines. Read first: file-replace.ts, check-owned-builtins.mjs, ledger-paths.ts. To skim: 536 lines of tests and 23 lines of `docs/windows.md`, `scripts/readme.md`, `contributing.md` and one release note.">

1. **Read first**, 6 min: `file-replace.ts`: `linkNewFileSync`, `placeFileSync`, `replaceFile`'s `sync`. Is the new file removed whatever fails, and the file already there left as it was?
2. **Read first**, 6 min: `check-owned-builtins.mjs`: `LEFT_OUT`, `moduleNamed`, rows `file-link`, `file-place` and `unsynced-replace`. Is each file the table leaves out a move of what it did not write unsynced, or internal testing?
3. **Read first**, 2 min: `ledger-paths.ts`: `writeLedgerFile`. Does the folder check still run before the write?
4. 4 min: `repository-identity.ts`, `project-cli.ts`, `file-lock.ts`.

**Then skim**, 10 min: Each case watches a sync and a datasync alike (`durable-writes.ts`); the check's cases plant a writer of each kind. Three documents, one release note.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, owner, check, medium risk: independent review does not hold yet, Windows 11: no new failure holds with a limit. B, records, low risk: independent review does not hold yet, Windows 11: no new failure holds with a limit. C, clone id, low risk: independent review does not hold yet. D, update copy, low risk: independent review does not hold yet, users lose nothing holds with a limit, Windows 11: no new failure holds with a limit. E, update lock, low risk: independent review does not hold yet, Windows 11: no new failure holds with a limit. CI at this head does not hold yet for every change.">

Start with the owner's forms and the check's table: a writer left out, or a form that leaves its new file, is where a mistake would cost.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| A. owner, check | independent review | No review by another reader yet: our own reading against the repository's review points only. |
| A. owner, check | Windows 11: no new failure | A file in the `LEFT_OUT` table can gain a writer the check will not see: the table names files, not functions. |
| B. records | independent review | No review by another reader yet: our own reading against the repository's review points only. |
| B. records | Windows 11: no new failure | A crash just after a record's rename can still leave it empty, as at `main` (#1407 stays open). |
| C. clone id | independent review | No review by another reader yet: our own reading against the repository's review points only. |
| D. update copy | independent review | No review by another reader yet: our own reading against the repository's review points only. |
| D. update copy | users lose nothing | No person's run of `rerail update`: the case runs `updateWithSnapshot`. |
| D. update copy | Windows 11: no new failure | One more sync of the whole copy per version change, of a file SQLite has just synced; not timed. |
| E. update lock | independent review | No review by another reader yet: our own reading against the repository's review points only. |
| E. update lock | Windows 11: no new failure | No person's run of `rerail update` without its engine: the case takes the lock as it does. |
| A to E | CI at this head | No CI run at this head yet: not pushed. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. One owner, and a check**, medium risk. Three forms put a file in place, each synced first; the check fails a writer outside them.

- **Problem:** `replaceFile` synced before its rename since #1382, but writers kept their own copies of the write: the check owned `rename` alone, so a writer could hand its own file to `renameWithRetry`, or link it in.
- **Who meets it:** The reviewer and the next author of a writer, and through them every person whose files Rerail writes.
- **What it does:** `linkNewFileSync` (write, sync, link where no file is) and `placeFileSync` (sync a file another writer made, then rename) join `replaceFile`; each removes its new file when a step fails. The check fails `link` and the owner's `renameWithRetry` outside six named files, and `replaceFile` told not to sync outside `ledger-paths.ts`.
- **Risk:** Medium: a move a later change needs fails the check until its file joins the table with a reason.
- **Check:** Read `linkNewFileSync`, `placeFileSync` and the `file-place` and `unsynced-replace` rows: is any way left to rename or link an unsynced file outside the table?
- **Picture:** Over main's src/ four shipping files rename or link a file into place outside the owner and pass npm run check: session records, the clone id, the update's copy (SQLite syncs it) and the update's lock. Here the last three go through the owner, which syncs them; session records pass sync: false, allowed there alone.
- **Method:** The check run over `main`'s `src/`, and planted writers through `npm run check`'s own script, on Linux x64.

**B. Session records stay unsynced**, low risk. A held-steers record keeps `main`'s unsynced write, since a hook waits on it.

- **Problem:** `writeLedgerFile` renames a record into place with no sync, so a crash just after can leave it empty (#1407); a sync there is paid by the hook that writes it.
- **Who meets it:** A person whose coding agent runs Rerail's hooks: Cursor's at every tool call, Codex's at every patch call, any agent's while a steer waits.
- **What it does:** `writeLedgerFile` keeps its folder check and calls `replaceFile` with `sync: false`; its own copy of the write goes.
- **Risk:** Low: what a crash loses stays as at `main`.
- **Check:** Read `writeLedgerFile` and the `unsynced-replace` row: can any other writer skip the sync?
- **Picture:** Timed on a Linux x64 test machine, both builds in one process: a sync before each session record's rename added 5.5 ms to a hook's median; at this head, unsynced as at main, it adds 0.01 ms.
- **Method:** Both builds loaded in one process, their writes taking turns, 300 to 1,200 writes a kind, on two Linux x64 test machines and Windows 11.

**C. Clone id linked after its sync**, low risk. The clone's id file is synced before its link, and no file is left behind when it fails.

- **Problem:** `readOrCreateIdentity` linked its new file in with no sync, so a crash just after could leave an empty id file, which every reader refuses (#1410).
- **Who meets it:** A person whose machine loses power just after Rerail first records a clone; `rerail start` then stops in that checkout.
- **What it does:** `readOrCreateIdentity` calls `linkNewFileSync`; its own link, `EEXIST` handling and removal go. The reader's refusal of an empty file stays.
- **Risk:** Low: once per clone.
- **Check:** Read `readOrCreateIdentity`: does a file another process made first still win?
- **Picture:** The built resolveCloneId records a new Git clone: over main's source the id file was linked with no sync before it in 5 of 5 runs; here a sync came before the link in every run.
- **Method:** The issue's probe of the built `resolveCloneId`, on Linux x64, 5 runs here and over `main`'s source.

**D. The update's copy through the owner**, low risk. The database copy `rerail update` keeps goes in through the owner, which syncs it again.

- **Problem:** `keepSnapshot` renamed the copy with `renameWithRetrySync`, outside the owner's forms, which the new `file-place` row fails. SQLite had synced the copy at its commit, so a crash left it whole.
- **Who meets it:** The next author of a writer: nothing changes for a person running `rerail update`.
- **What it does:** `keepSnapshot` calls `placeFileSync`, which syncs the copy, then renames it; its comment says SQLite synced it first.
- **Risk:** Low: a failed sync drops the copy and the update goes on, as a failed rename did.
- **Check:** Read `keepSnapshot`: is the copy still discarded, and the update still done, when the placing fails?
- **Picture:** One version change through the built updateWithSnapshot, every fsync and rename logged at libc: over main's source SQLite synced the whole copy once before the rename, in 5 of 5 runs; here SQLite's sync and then Rerail's came before it.
- **Method:** The built `updateWithSnapshot` under a shim that logs each sync and rename at libc, 5 runs a side, Linux x64.

**E. The update's lock synced**, low risk. The update's lock without the engine is synced before its folder is renamed in.

- **Problem:** `takeFolderLock` wrote its owner file unsynced, then renamed its folder in as the lock; an empty owner file reads as an unknown holder's, so every later taker answers busy.
- **Who meets it:** A person repairing an install whose engine does not load with `rerail update`, after a crash just after it took its lock.
- **What it does:** The owner file goes through `replaceFile`, synced before the folder's rename.
- **Risk:** Low: one sync and one rename more per lock taken without the engine.
- **Check:** Read `takeFolderLock`: does a failed write still remove the staged folder?
- **Picture:** The folder lock without the engine: over the earlier source no sync of the owner file came before its folder was renamed in; here one did, holding its whole text, while no lock folder stood there.
- **Method:** The case through `withHomeLock` with no engine, on Linux x64 and Windows 11, here and over the earlier source.

</details>

<details><summary><b>6. The decisions</b></summary>

**How do the writers get #1382's sync, and keep it?**

**We chose** One owner placing each renamed or linked file, in three forms that sync first and clean up on failure. **Would change our mind:** A writer that needs a fourth way of placing, which would become a fourth form here.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| One owner with a form per way of placing **(chosen)** | The sync, the placing and the removal in one module; a later change there, such as a folder sync, reaches every writer. | Two new exports in `file-replace.ts`. | Nothing: each file's name, place and text stay. |
| A sync line copied into each writer | The sync. | A copy of the write per writer, which is how these writers missed #1382. | Nothing. |
| A shared write-and-sync helper, each writer placing the file itself | The sync in one place. | Each writer keeps its own placing and removal, and the check cannot tell a writer that calls the helper from one that does not. | A failed write or sync left a file in `.git/` on the first fix for the id file. |

**Evidence.** Over `main`'s source, each moved writer's case finds no sync before the placing; here a sync of the placed file, whole, while the old file still stood. Mutants that drop each form's sync or removal each fail a case.

**How does `npm run check` stop the next writer?**

**We chose** Rows on `link` and `renameWithRetry` outside six named files, and on `replaceFile`'s `sync` outside `ledger-paths.ts`. **Would change our mind:** A writer added to one of the six, which would ask the check to follow each name to the function that uses it.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Rows on `link` and on `renameWithRetry`, with a table of files **(chosen)** | Both ways around fail the check; over `main`'s `src/` the rows flag the files moved here and no other. | A file in the table can gain a writer unseen. | Nothing at `main`'s `src/`. |
| Rows on `rename` and `link` alone | A smaller check. | A writer can still hand its own file to `renameWithRetry`, the way the copies took. | Nothing. |
| A steer rule in `packs/rerail`, as #1420 proposed | A coding agent is steered as it writes. | It fails no build: a person or an agent that ignores it lands the writer. | Nothing. |
| The table names functions, not files | A file in the table cannot gain a writer unseen. | The check would follow every use of an imported name, which it does not today. | Nothing. |

**Evidence.** A planted writer of each kind fails the check; with its row taken out it passes. A planted writer that tells `replaceFile` not to sync fails it, and passes once it lets it sync.

**Do session records get the sync too?**

**We chose** No: they keep `main`'s unsynced write, through `replaceFile`'s `sync: false`, which a check row holds to `ledger-paths.ts`. **Would change our mind:** A reader that takes a damaged record as none (#1409, #1420), or a sync a hook does not wait for.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Keep them unsynced through an option the check holds to one file **(chosen)** | No wait added to a hook; one write of a placed file in the owner. | A crash just after a record's rename can still leave it empty, as at `main`. | Nothing a person gets from `main`. |
| Sync them, as every other placed file | A record survives a crash wherever a sync keeps its promise. | +5.5 ms and +4.4 ms at a hook's median on two Linux test machines, over the 5 ms we allow a change to add to a hook's median; its answer is its process's exit. | Each Cursor tool call's two hooks, Codex patch calls and steers held for a later turn wait longer. |
| Keep `writeLedgerFile`'s own copy of the write, its file in `LEFT_OUT` | No wait added to a hook. | The copy of the write that missed #1382's sync comes back. | Nothing. |
| Sync while the hook waits for the daemon | The sync overlaps a wait the hook pays anyway. | Every hook's steps change order, and a held-steers write comes only after the daemon's answer. | Nothing known; untried. |

**Evidence.** Both builds in one process, their writes taking turns: a synced record added +5.36 to +5.55 ms at the median on one Linux test machine, +4.36 pooled over 3,600 writes on the other, +0.72 on Windows 11; at this head +0.01 on Linux and +0.00 on Windows.

</details>

<details><summary><b>7. How it fits</b></summary>

It stands alone on `main` 328864acf9. Draft #1449 reads a relative import its own way in the same check; whichever lands second keeps one. It joins two branches of ours for #1407 and #1410 that never opened, and is the first part of #1420's design.

The change is built on main at 328864acf9, which holds #1382's synced rename. Its trial merge with main is clean; draft #1449 changes the same check script and conflicts with it in one function. One reader for session records, #1409 and the reader half of #1420, comes next.

**What stays for #1420's design.** Session records that survive a crash with no sync in a hook's path, which one reader that takes a damaged record as none gives (#1409's change and the reader half of #1420); files written at their final name; and whether a synced write also syncs the folder it puts the file in.

</details>

<details><summary><b>8. What is not covered</b>: 5 not verified, 2 limits that stay</summary>

1. **Session records** keep their unsynced write, as at `main` (#1407): a crash just after a rename can leave one empty.
2. **Files written at their final name** such as the backups of a coding agent's settings and of a shell startup file, are not synced; the description names each.
3. **Two writers in internal testing** keep their unsynced writes: the remote sink's machine id and the rewind strategy's rollback; the table names them.
4. **A sync of the folder** is left to #1420's design: without it a crash can undo the placing, leaving the old file or none.
5. **A real power cut, and macOS** were not run: the cases show the order of the calls, not what a disk keeps.

**Limits that stay**

- A file in the table can gain a writer the check will not see.
- An installed version's folder is renamed into place with no sync of the files `npm` wrote in it: a folder, which no form here places.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "How you tested it" holds the reds, the mutants, the person's runs, the importers, the repeats and the timing; "Decisions" holds the options.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | The seven case files here, and over `main`'s source | Here 243 pass; over `main`'s source 16 fail, each a new or changed case, and no other. |
| Windows 11 | The seven case files here, and over `main`'s source | Here 233 pass, 13 skip; over `main`'s source 14 fail, each a new or changed case. |
| Both | The seven case files with `file-lock.ts` as before its fix | The lock's owner file case alone fails. |
| Windows 11 | The seven case files with their CI shard neighbours, 30 rounds | 30 of 30 for every file. |
| Linux x64 | The issues' probes of the built writers, 5 runs a side | Here a sync before the clone id's link in every run, none over `main`'s source; session records renamed with no sync, as at `main`. |
| Both | The 453 test files reaching a changed module, with the check's own, here and over `main`'s source | On each system no case fails here that does not also fail over `main`'s source, or at `main` itself in runs of its own: `main` failed one Windows case 3 of 20. |
| Linux x64 | Five mutants of this round's lines, and planted writers through the check | Each mutant fails a case; a writer telling `replaceFile` not to sync fails the check, and passes letting it sync. |
| Both | A sync's cost in a hook's path, both builds in one process | +5.5 and +4.4 ms at a hook's median on two Linux test machines, +0.7 on Windows 11; at this head +0.01 and +0.00. |

**Sources.** The branch and its diff against `main` 328864acf9, read on 5 December 2026. The description for the runs.

</details>
