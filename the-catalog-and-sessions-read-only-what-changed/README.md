# Hooks and sessions read only what changed, and drop removed worktrees

For [pull request #1715](https://github.com/neralabs/rerail/pull/1715), head a57a8106f992. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May hooks reuse rule-file reads until the file watch reports a change, when Windows and macOS report one check late?**

1. On Windows and macOS, one check after an edit may run on older rules.
2. A turn end during a running scan waits for one more whole read.

**We recommend:** merge once a maintainer accepts the one late check on Windows and macOS and the longer turn end, about 16 ms on Linux and 38 ms on Windows.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 3,754 lines in 64 files: 1,890 ship, 334 run in every test run, 1,530 are tests and text | Code owners. High-risk storage path and two timing rulings. | Two rulings. The late check and the turn-end wait. | 4 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A. Rule file freshness | Read rules again after a change _(our reading)_ | Half the busy time on checks _(load runs, #1684)_ | Closes the gap, changes answer 1. |
| B. Removed worktrees | Hold only live worktrees _(our reading)_ | 101 workspaces kept, 2 needed _(one reading)_ | Closes the gap. |
| C. Caches by checkout | Hold only live checkouts _(our reading)_ | Removed entries kept _(one reading)_ | Closes the gap. |
| D. First shell result | Check only changed files _(our reading)_ | 10 of 10 listed again _(#1665, a maintainer's repeat)_ | Closes the gap, changes answer 2. |

Found in December 2026 on a 16-core Linux x64 machine and a Windows 11 laptop, in load runs of several sessions.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A. Rule file freshness | At `main`, `loadRuleCatalog` and the session catalog compare the stamps of every rule file, manifest and include at each hook, and the edit check hashes every `.rerail` rule file, so each hook reads them all to learn that nothing changed. | Each hook ran every freshness check against the disk: a stat per rule file, manifest and include, and a SHA-256 per `.rerail` rule file and include, though the daemon's file watch already reports each change to those folders. |
| B. Removed worktrees | At `main` a session releases what it kept about a checkout only when the session ends; nothing tells the caches kept by checkout that a linked worktree's folder is gone. | A session that reached a linked worktree kept its rules, Git answers, catalogs and watches until the session ended, and kept looking for the folder at each walk. |
| C. Caches by checkout | At `main` the recorded rules, the rule configuration and the repository registry keep entries by checkout path, and only Git pruning clears some of them. | No release reached those caches when a worktree's folder went away; only a session's end or Git pruning cleared parts of them. |
| D. First shell result | `docs/attribution-registry.md` at `main` says a session's walk reads the paths its watch reports; the runtime handed the session its watch only once it joined the shared walk of other worktrees. | The watch started after the initial walk, so the first shell result had no notices and listed the whole folder again. A turn end trusted a running scan that may have passed a folder that became unreadable since. |

</details>

## 3. Where to look

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, Rule files read after a change, high risk, 1,021 lines; B, Removed worktrees leave the session, high risk, 691 lines; C, Caches drop a removed checkout, medium risk, 415 lines; D, A session&#x27;s watch starts first, medium risk, 97 lines. Read first: rule-file-reads.ts, checkout-removal.ts, worktree-walks.ts. To skim: 1,521 lines of tests and 9 lines of release notes and the attribution registry page.">

1. **Read first**, 15 min: `rule-file-reads.ts`: `#read`, `canKeep`, `#noticed`. Can a change go unseen while its read stays kept?
2. **Read first**, 6 min: `checkout-removal.ts`: `onCheckoutRemoval`, `checkoutRecords`. Does every cache by checkout drop a removed path?
3. **Read first**, 8 min: `worktree-walks.ts`: `#walkOnce`, `preparation`, `#start`. Does one session's failure stay its own?
4. 15 min: `rule-catalog.ts`, `checkout-packs.ts`, `packs-file.ts`, `tree-configuration.ts`, `worktree-pack.ts`, `rule-documents.ts`, `rr-rule-reads.ts`, `rr-rule-files.ts`, `rule-packs.ts`, `repository-manifest.ts`, `engine-service.ts`, `index.ts` and `check-owned-builtins.mjs`.
5. 15 min: `code-rule-bridge.ts`, `checkout-code-rule-router.ts`, `registrations.ts`, `git.ts`, `ignore-rule-files.ts`, `worktree-look.ts`, `rule-configuration.ts`, `recorded-rules.ts`, `repository-registry.ts` and `change-stream.ts`.
6. 6 min: `mcp.ts`, `checkout-control.ts`, `checkout-owner.ts`, `declared-submodules.ts`, `rule-migration.ts`, `repository-identity.ts`, `created-rerail-rule.ts`, `checkout-reader.ts`, `folder-auditor.ts`, `code-rule-dsl-catalog.ts`, `code-rule.ts`, `rr-over-budget.ts`, `rr-run-queue.ts`, `ledger-paths.ts` and `kept-runtimes.ts`.
7. 6 min: `runtime.ts`, `worktree-notices.ts`, `check_no_new_caches.py`, `checkout-records.mjs`, `attribution-scene.ts`, `pre-commit.sh` and `package.json`.

**Then skim**, 20 min: Read the second-writer cases in `watched-catalogs.test.ts` and the removal cases in `removed-worktrees.test.ts`: each compares what a session gets with a fresh read.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, Rule files, high risk: independent review holds with a limit, users lose nothing holds with a limit, Windows 11: no new failure does not hold yet. B, Removed trees, high risk: independent review holds with a limit, Windows 11: no new failure holds with a limit. C, Cache release, medium risk: independent review holds with a limit, Windows 11: no new failure does not hold yet. D, Session watch, medium risk: independent review holds with a limit, users lose nothing holds with a limit. CI at this head does not hold yet for every change.">

Start at the kept reads of change A: a stale read there checks an edit against old rules.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| A. Rule files | independent review | The repository reviewer found no blocker at 2e7701a33a. Its follow-ups are answered at the head, which it has not read yet. |
| A. Rule files | users lose nothing | On Windows and macOS one check after an edit may run on rules read before it; the edit check still reads the disk there. |
| A. Rule files | Windows 11: no new failure | No Windows 11 run of this part at the head. |
| B. Removed trees | independent review | The repository reviewer found no blocker; its follow-ups on the cache check are answered at the head, which it has not read yet. |
| B. Removed trees | Windows 11: no new failure | On Windows 11 one run of the six changed test files beside twelve CI neighbours passed 304 and skipped 4 at `08d7e02b3a`. |
| C. Cache release | independent review | The repository reviewer's follow-ups on the cache check are answered at the head, which it has not read yet. |
| C. Cache release | Windows 11: no new failure | No Windows 11 run of the cache check's tests; CI runs them on Linux. |
| D. Session watch | independent review | The repository reviewer escalated the failed preparation at 2e7701a33a; the head answers it and has not been read yet. |
| D. Session watch | users lose nothing | A turn end that arrives during a running scan waits for one more whole read: about 16 ms on Linux and 38 ms on Windows. |
| A to D | CI at this head | No CI result at the head yet. At `660eac56cd` every job of the repository's own passed. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. Rule files read after a change**, high risk. The catalog's share of the daemon's busy time fell from 47.69% to 5.31% with four sessions.

- **Problem:** At every hook the daemon reads every installed rule file, pack manifest and include again, and hashes every `.rerail` rule file, to learn that nothing changed.
- **Who meets it:** Everyone with packs installed, at every hook, more with more packs and sessions: 47.69% of the daemon's busy time with four sessions on a 16-core Linux x64 machine (#1684).
- **What it does:** `rule-file-reads.ts` keeps each stat, listing, text and digest while the file watch reports nothing about the file, its folder or a link on its path. A failed read, an empty digest or a place no watch covers reads the disk at the next check. `rule-file-stamps` refuses a catalog module that reads past it.
- **Risk:** High. A kept read the watch failed to drop would check an edit against old rules or miss a new rule.
- **Check:** Check that every read the session path stamps goes through `ruleFileReads()`, that only a missing entry is kept after an error, and that a notice drops every read of its folder and the folders' lookups.
- **Picture:** The catalog's share of the daemon's busy time fell from 47.69% to 5.31% with four sessions, and from 52.48% to 5.98% with eight.
- **Method:** Hooks from four and eight sessions with seven packs on a 16-core Linux x64 machine shared with other work, `5dd4d7a88f` against `main` `4a842f1afd`, one run each; the share is read from the daemon's CPU profile.

**B. Removed worktrees leave the session**, high risk. Rule workspaces kept after 99 of 100 worktrees were removed fell from 101 to 2.

- **Problem:** After a linked worktree is removed, a session that reached it from another checkout keeps refreshing its rules and holding its Git answers, catalogs and watches.
- **Who meets it:** People who make and remove linked worktrees while a session runs, such as agents working in parallel: 101 rule workspaces kept after 99 of 100 were removed, on Linux x64.
- **What it does:** When a walk finds a linked worktree's folder gone, or a file in its place, `checkout-removal.ts` tells every cache kept by checkout to drop its paths, across database connections. Git pruning does the same. `check_no_new_caches.py` refuses a new TypeScript `Map` or `Set` that neither joins this release nor says what its keys are.
- **Risk:** High. A path dropped while its folder still exists would lose that worktree's rules until the next walk finds it again.
- **Check:** Check that only a missing folder or a file in its place counts as gone, that each cache joined to `checkoutRecords` drops every path under the removed one, and that a returned folder is registered again.
- **Picture:** Rule workspaces kept after 99 of 100 worktrees were removed: 101 on main, 2 with this change, on Linux x64.
- **Method:** One session in a repository of 100 linked worktrees on Linux x64 removed 99 of them and counted the rule workspaces the daemon kept, at `65ebda99d2` against `main`, one run each.

**C. Caches drop a removed checkout**, medium risk. Each cache kept by checkout path drops a removed worktree's entries, across database connections.

- **Problem:** The caches the daemon keeps by checkout path, such as the recorded rules, the rule configuration and the repository registry, held a removed worktree's entries until the daemon ended.
- **Who meets it:** People who remove linked worktrees while the daemon runs; each removed worktree left its entries in every such cache.
- **What it does:** Each cache keyed by a checkout joins `checkoutRecords` and drops a removed path's entries. `check_no_new_caches.py` refuses a new TypeScript `Map` or `Set` that neither joins it nor says what its keys are, runs its Rust checks beside that check, and compares a moved file with its old path.
- **Risk:** Medium. A cache that forgets a live checkout reads it again at the next call, which costs time, not a wrong answer.
- **Check:** Check that each cache that joins drops every path under the removed one and nothing else, and that the cache check refuses a new `Map` with neither a release nor a reason.
- **Picture:** The cache check's cases at 2e7701a33a and at the head: of two cases, none passed before and both pass now.
- **Method:** The check's own two cases, each in a repository of its own: a moved file with an existing `Map`, and a TypeScript `Map` refused beside a new Rust static map, at 2e7701a33a and at the head on Linux x64.

**D. A session's watch starts first**, medium risk. Sessions that listed all five folders again at the first shell result fell from 10 of 10 to 0.

- **Problem:** At a session's first shell result, Rerail lists every folder of the checkout again to find the one file the command changed.
- **Who meets it:** Every session, at its first shell command: 10 of 10 sessions on Linux x64 and on Windows 11, and a maintainer saw the same on 0.2.7 (#1665).
- **What it does:** The runtime hands each session its file watch before its first walk, so the first shell result checks only the paths the watch reports. A turn end during a running scan asks for a fresh read. A session whose preparation for a walk fails walks with the checkouts it holds.
- **Risk:** Medium. A notice missed between the watch's start and the first walk would leave a change unseen until the next whole read.
- **Check:** Check that the watch starts before the walk's first listing, that a turn end during a scan waits for a read that began after it, and that one session's failed preparation leaves the shared walk to the others.
- **Picture:** Sessions that listed all five folders again at the first shell result: 10 of 10 on main, 0 of 10 with this change, on Linux x64 and Windows 11.
- **Method:** Ten sessions, each running one shell command after its initial walk of a checkout of five folders, counted the folders listed again, at `e2aa627c9a` on Linux x64 and `f2a2a8dd51` on Windows 11, against `main`.

</details>

<details><summary><b>6. The decisions</b></summary>

**Should a check on Windows and macOS wait for the engine's report thread?** (ask 1)

**We chose** not to wait: one check may run on older rules, and the next reads again. **Would change our mind:** A Windows or macOS run where the late check costs a finding.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Keep reads; one check may be late **(chosen)** | Every system gets the kept reads at every hook. | On Windows and macOS one check after an edit may run on the rules read before it. | Nothing on Linux, whose watch hands over every change before the check. |
| Wait for the engine's thread before each check | No late check on any system. | A change to the rule engine and a wait at every hook. | The rule engine stays closed to this change. |
| Keep reads on Linux only | No late check anywhere. | Windows and macOS keep main's cost at every hook. | Nothing, but most of the gain on those systems is lost. |

**Evidence.** Linux's watch holds every change the kernel reported before its take, so a check there never runs on an older read. Windows and macOS hand a change over on the engine's thread; `rule-file-reads.ts` states the limit in its header, and the edit check's digests read the disk there.

**Should a turn end during a running scan wait for a fresh read?** (ask 2)

**We chose** one more read: the running scan may have passed a folder that became unreadable. **Would change our mind:** A turn end that misses the agent's deadline because of the wait.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Wait for one more whole read **(chosen)** | A turn end sees every folder as it is after the last tool call. | About 16 ms more on Linux and 38 ms on Windows in a 2,000-file checkout. | Nothing a person sees, but a longer turn end. |
| Trust the running scan | No extra wait. | A folder that became unreadable after the scan passed it goes unreported. | The report of an unreadable folder. |

**Evidence.** Median turn-end wait in a 2,000-file checkout, this change against `main`, on Linux x64 and Windows 11 at `e2aa627c9a`.

**What should a walk do when one session's preparation fails?**

**We chose** that session walks with the checkouts it holds; no other session's walk fails. **Would change our mind:** A failure that leaves that session's checkouts wrong for the walk.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Walk with the checkouts it holds **(chosen)** | Every session gets the walk's findings. | A worktree that came back stays released until a later preparation succeeds. | Nothing more than before the preparation existed. |
| Leave that session out, as a failed start is | No walk from a session in doubt. | That session loses the walk's findings until its next walk. | Findings for that session in that walk. |
| Fail the walk for every session | Nothing. | Every session's walk fails, and the walk is tried again at once. | Every session's findings while the failure lasts. |

**Evidence.** At 2e7701a33a a case with one session's first preparation throwing or rejecting walked twice and prepared twice; at the head it walks once and both sessions take the walk.

</details>

<details><summary><b>7. How it fits</b></summary>

It merges cleanly with `main`. #1626, #1713 and #1717 edit the same lines in places; whichever lands second takes the other. #1673 drops a script line beside the one this adds to `package.json`; the second to land keeps both.

The change builds on main and merges with it cleanly. #1626 meets it in the ignore rules and the worktree look, #1713 and #1717 in the session bridge and the rule catalog, and #1673 in package.json.

**Trial merges with open pull requests.** Trial merges at the head with `git merge-tree`: `main`, #1628, #1710, #1714, #1716, #1718, #1736 and #1739 merge cleanly. #1626 meets it in `ignore-rule-files.ts`, `worktree-look.ts` and two test files; #1713 in `code-rule-bridge.ts` and `rr-over-budget.ts`; #1717 in `repository-registry.ts`, `recorded-rules.ts` and `rule-catalog.ts`; #1673 in `package.json`.

</details>

<details><summary><b>8. What is not covered</b>: 4 not verified, 3 limits that stay</summary>

1. **Windows 11** No Windows 11 run at the head; each part ran there at its own earlier commit.
2. **macOS** No run on macOS; its Unicode file-name forms and late reports are untested.
3. **Repeats** No 30-run repeats of the changed test files at the head on either system.
4. **Whole suite** The whole `npm test` did not run at the head; two test files fail at the head and at 2e7701a33a alike.

**Limits that stay**

- On Windows and macOS one check after an edit may run on rules read before it, and the next check reads again.
- On macOS a notice that spells a name in another Unicode form does not drop the kept read.
- `rule-file-stamps` lets `readFileSync`, `openSync`, `fstatSync`, `realpathSync` and `node:fs/promises` through, and leaves `rule-documents.ts` and `rule-packs.ts` out whole.

</details>

## 9. What we ask of you

Asks 1 and 2 rule on answers 1 and 2.

1. **Code owners: may one check after an edit on Windows and macOS run on the rules read before it?** We recommend accepting it, as the next check reads again.
2. **Code owners: may a turn end during a running scan wait for one more whole read?** We recommend accepting about 16 ms on Linux and 38 ms on Windows.

<details><summary><b>10. Evidence</b></summary>

The description's sections Before and after, How it works and How you tested it hold every figure here, each with its commit.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | The changed test files, the cache check's tests and faults made on purpose, at the head | 260 of 260 tests in the four changed test files, 2 of 2 in the cache check's. The walk case fails at 2e7701a33a for a throw and a rejection; the cache check's two cases fail over its logic there. Six faults each failed its own case; the last-rule case fails only with both of its guards broken. |
| Linux x64 | The 490 unit test files that reach a changed module, at the head | 482 passed, 5 skipped, 3 failed. Two fail the same way over the source of 2e7701a33a: a resident session test where the checkout's folder was replaced, and a Git message-search case. The third passed when run again. |
| Linux x64 | Rules review at the head | Rerail 0.3.1 and Rerail built from `main` `7f2494162d` each ran 91 rules over the 64 changed files: no new finding, two existing ones in edited lines. |
| Linux x64 | Each part's own cases at its own commit | The rule-file change at `a3fa00b302`: 18 of 18 watched-catalog cases and 172 of 172 owned-builtins cases. The session-watch change at `e2aa627c9a`: four cases red on `main`; 15,312 tests passed in the whole suite. The removed-worktree change at `08d7e02b3a`: 19 cases red on `main`. |
| Windows 11 | The session-watch change at `e2aa627c9a` | Four cases red on `main` and green; each changed test file passed 30 of 30 runs beside its CI neighbours. |

**Sources.** The diff against `main` `7f2494162d`, issues #1665 and #1684, the repository reviewer's reviews of 16 and 17 December, and our runs on a 16-core Linux x64 machine and a Windows 11 laptop.

</details>
