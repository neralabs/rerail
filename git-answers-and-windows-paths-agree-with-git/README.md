# Git folders, failed Git calls and path spellings agree with Git

For [pull request #1713](https://github.com/neralabs/rerail/pull/1713), head 23d8adb2599d. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May Rerail stop or skip, rather than guess a folder, when a Git call ends without an answer?**

1. `rerail install` stops and names the Git command when Git gives no answer.
2. Pack suggestions answer 503 `git-could-not-answer` when no checkout is confirmed.
3. Enter in `rules move --all` skips a checkout Git cannot locate or check.

**We recommend:** stopping, skipping and answering 503 as this does: a guessed folder writes settings a person can commit by mistake, and each case recovers once Git works again.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 2,234 lines in 43 files: 1,538 ship, 696 are tests and text | Code owners. Set-up, CLI and CI workflow changes need a person. | Three rulings. Code owners rule on the three answers above. | 4 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A. Nested worktrees | Leave out nested worktrees of this repository _(code comment)_ | Two layouts walked the nested worktree _(#1603)_ | Closes the gap. |
| A. Daemon reads | Never block the daemon's thread _(code comment)_ | A pipe held a thread for good _(reviewer, F2)_ | Closes the gap. |
| B. Set-up folder | Status line in the main checkout _(code comment)_ | A failed Git wrote it elsewhere _(#1136)_ | Closes the gap, changes answer 1 and stops set-up, naming the Git command. |
| B. Pack suggestions | Suggest packs from the main checkout _(code comment)_ | They came from the newest worktree _(#1137)_ | Closes the gap, changes answer 2. |
| B. Rules move default | Enter writes only to a clean checkout _(code comment)_ | Enter wrote to a linked worktree _(reviewer, F1)_ | Closes the gap, changes answer 3. |
| C. One record per file | One record per file _(our reading)_ | Three of six paths returned _(native tests)_ | Closes the gap and keys rows by the path's parts. |

Found in December 2026 on Linux x64, macOS and Windows 11, by issue reports, our tests and the repository's reviewer.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A. Nested worktrees | `src/engine/code-rule/code-rule-bridge.ts:2024-2028` at main: "Whether the folder at `absolute` ... is the top folder of a linked worktree of the repository whose common Git folder `common` gives". | `gitCommonFolder` read a `.git` link and a `commondir` through a link by text, removing `link/..` before following the link. |
| A. Daemon reads | `src/engine/git-guard/git-folder.ts` at `0b24d3e959`: "the daemon answers them without blocking its thread". | `readFile` opened the `commondir` and waited for a writer, and read any size. The walk reads one in every nested Git folder. |
| B. Set-up folder | `src/setup/harness-registration.ts:1511` at main: "The main checkout of the repository at `directory`, the first worktree Git lists ... undefined when Git names none." | `mainCheckoutRoot` caught every failure of `runGit` and every non-zero exit as Git naming no checkout. |
| B. Pack suggestions | `src/api/repository-operations.ts:838` at main: "A checkout of the repository that is on disk to scan: the target's, else the main checkout, else the most recently ...". | A worktree Git could not place read as a main checkout outside Git. |
| B. Rules move default | `src/cli/migration/rule-migration-cli.ts` at main: `isRecommendedCheckoutSafe` takes a checkout with no changes and no operation in progress. | A checkout Git gave no answer for read as clean, then as left out, so the next checkout became the default. |
| C. One record per file | `native/crates/observe/src/content_store/observe.rs` at main compares paths in memory part by part, as Rust's `Path` does, and stores them as text. | The store keyed rows by the caller's spelling and read its change log by a text range of the root's path. |

</details>

## 3. Where to look

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, Git folders found as Git does, high risk, 1,018 lines; B, No answer is never an answer, high risk, 225 lines; C, One record per path spelling, medium risk, 295 lines. Read first: git-folder.ts, harness-registration.ts, observe.rs. To skim: 680 lines of tests and 16 lines of set-up, rules move, windows and release notes.">

1. **Read first**, 15 min: `git-folder.ts`: `checkoutGit`, `linkedCommon`, `fileStart`. Does each rule read what Git reads, and never wait on a pipe?
2. **Read first**, 8 min: `harness-registration.ts`: `mainCheckoutRoot`, `checkoutOutput`. Which Git endings should stop set-up?
3. **Read first**, 10 min: `observe.rs`: `stored`, `load_changes`. Does every spelling reach one key?
4. 15 min: `checkout-owner.ts`, `git-placement.ts`, `repository-registry.ts`, `code-rule-bridge.ts`, `submodule-state.ts`, `git-head-reader.ts`, `rr-over-budget.ts`, `command-reach.ts`.
5. 5 min: `branch-git.ts`, `git-ignore-answers.ts`, `check-git-folder-rules.mjs`, `package.json`.
6. 10 min: `rule-migration.ts`, `rule-migration-cli.ts`, `repository-operations.ts`, `declared-submodules.ts`.
7. 3 min: `facts.rs`, `ci.yml`.

**Then skim**, 10 min: The tests compare each answer with Git's own on real repositories, and the `rules move` cases read the exact prompt lines.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, Git folders, high risk: independent review holds with a limit, users lose nothing holds with a limit, Windows 11: no new failure does not hold yet. B, No answer, high risk: independent review holds with a limit, users lose nothing holds with a limit, Windows 11: no new failure does not hold yet. C, Path spellings, medium risk: independent review holds with a limit, users lose nothing holds with a limit, rules scan: nothing new holds with a limit, Windows 11: no new failure holds with a limit. CI at this head does not hold yet for every change.">

Start with the Git folder module and set-up: both change what many callers get.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| A. Git folders | independent review | The repository's reviewer read `0b24d3e959` and found the unbounded `commondir` read that could wait on a pipe. This head fixes it. No review of this head yet. |
| A. Git folders | users lose nothing | A `.git` file over 1 MiB is refused, as Git refuses it. A `commondir` over 1 MiB, which Git would read, reads as unreadable. |
| A. Git folders | Windows 11: no new failure | No Windows 11 run at this head. Cases that need links or pipes skip on Windows. |
| B. No answer | independent review | The repository's reviewer read `0b24d3e959` and found `rules move` dropping a checkout Git gave no answer for. This head fixes it. No review of this head yet. |
| B. No answer | users lose nothing | Set-up stops where it guessed before. Rerunning `rerail install` once Git works repairs the status line. |
| B. No answer | Windows 11: no new failure | No Windows 11 run at this head. |
| C. Path spellings | independent review | The repository's reviewer read this fix and raised only the Windows note's wording, fixed here. |
| C. Path spellings | users lose nothing | A store from an earlier version drops its Watchman and FSEvents positions once, so the next run checks those folders by their files' stats. |
| C. Path spellings | rules scan: nothing new | Rerail 0.3.1, published and built from `main` at `cb0f09fdb5`, ran 91 rules over the 43 changed files: nothing new. No rule reads Rust functions' complexity. |
| C. Path spellings | Windows 11: no new failure | Windows 11 with Rust 1.99.1 at the fix's own commit, before it merged here. No Windows run at this head. |
| A to C | CI at this head | No pull request CI result for this revision. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. Git folders found as Git does**, high risk. A nested worktree of the same repository is left out of the walk, as Git leaves it out.

- **Problem:** In two layouts from #1603 Rerail named another common Git folder than Git, so it checked a nested worktree's files as the outer checkout's own.
- **Who meets it:** People with linked worktrees nested in a checkout, or a `.git` or `commondir` that goes through a link. #1603 reproduced it on Linux and macOS.
- **What it does:** `git-folder.ts` reads `gitdir:` and `commondir` as Git does and every reader uses it. Budget stops key by the common folder. The daemon reads a Git file only when it is a regular file, at most 1 MiB.
- **Risk:** High. The walk, budget stops, the registry and the Git guard all take their Git folders from one module now.
- **Check:** Read `git-folder.ts` against Git's `setup.c`: a link followed before `..`, the `HEAD`, `objects` and `refs` test, and the read that never opens a pipe. Then check that each reader passes its own reads.
- **Picture:** Checking 300 nested repositories took 0.05 ms on main and 5.72 ms with the fix: about 19 microseconds each.
- **Method:** Checked 300 nested repositories made by `git init`, median of 7 passes, on a shared 16-core Linux x64 machine, at an earlier commit of this fix and on `main`.

**B. No answer is never an answer**, high risk. Install stops and names the Git command instead of writing settings into a linked worktree.

- **Problem:** When Git failed to start or ran out of time, Rerail read it as no repository: set-up wrote Claude Code's status line in a linked worktree, and pack suggestions came from the newest worktree.
- **Who meets it:** People whose Git cannot start or times out, in a linked worktree or a repository with submodules (#1136, #1137, #1158).
- **What it does:** Set-up stops and names the command. Pack suggestions keep the recorded main checkout or answer 503. `rules move` ranks a checkout Git did not answer for before linked worktrees, and Enter skips it. Submodule reads ask Git again.
- **Risk:** High. Set-up is a high-risk path, and three answers a person sees change.
- **Check:** In `mainCheckoutRoot` and `checkoutOutput`, check that only Git's own refusal, exit 129 for `worktree list -z` or no Git program keeps the workspace, and that every other ending stops set-up.
- **Picture:** Of five installs with Git exiting 127, five wrote settings into the linked worktree before the fix and none after it.
- **Method:** Five installs and five runs of the built code on each revision, with `git rev-parse --show-toplevel` made to exit 127 in a linked worktree.

**C. One record per path spelling**, medium risk. On Windows, `main`'s reader returned three of six paths; with the fix it returns all six.

- **Problem:** The file observer stored `c:\w\a.py` and `C:\w\a.py` as two rows, so a check could read old text, repeat a fixed finding or miss a new one.
- **Who meets it:** People on Windows whose tools spell a drive letter, a `.` part or a separator differently.
- **What it does:** `stored` and `Facts::under` write one key built from the path's parts. `load_changes` reads the change log by listing generation. An earlier store drops its Watchman and FSEvents positions once.
- **Risk:** Medium. The store's keys change, and an earlier store's positions are dropped once.
- **Check:** Check that every writer and reader of the store builds the key through `stored`, and that the one-time drop runs only on a store an earlier version wrote.
- **Picture:** Main's reader returned three of six expected paths on Windows 11; the fix returned six of six.
- **Method:** Four native tests on Windows 11 with Rust 1.99.1, at the fix's own commit, against `main`'s reader.

</details>

<details><summary><b>6. The decisions</b></summary>

**Should set-up stop when Git cannot answer where the main checkout is?** (ask 1)

**We chose** Stop and name the command: a guessed folder leaves a file a person can commit. **Would change our mind:** Reports of this stop where Git works when run again.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Stop and name the Git command **(chosen)** | No settings file in the wrong folder. | Set-up does not finish until Git works. | Nothing that worked: Git gave no answer. |
| Guess the workspace, as main did | Set-up always finishes. | A settings file a person can commit by mistake. | The status line in a linked worktree. |
| Ask Git again before stopping | Rides out a brief failure. | A wait in set-up decided by a clock. | Nothing more than stopping, later. |

**Evidence.** Five installs on each revision with `git rev-parse --show-toplevel` exiting 127 in a linked worktree: before the fix each left `.claude/settings.local.json` there, after it none did.

**How much of a Git file should the daemon read?**

**We chose** Only a regular file, at most 1 MiB, Git's bound on a `.git` file. **Would change our mind:** A layout Git writes with a larger `commondir`.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Regular files, at most 1 MiB **(chosen)** | No wait on a pipe; memory bounded. | One `lstat` before each read. | A `commondir` over 1 MiB, which Git reads. |
| No bound, as `readFile` | Reads all Git reads. | A pipe holds a thread for good. | The daemon's thread pool. |
| Bound at 4 KiB | Less memory. | Refuses `.git` files Git reads. | Agreement with Git. |

**Evidence.** Git 2.47.3 refuses a 1,048,649-byte `.git` file as too large and reads a 1,048,073-byte one. A pipe as `commondir` held the daemon's thread until a writer came.

</details>

<details><summary><b>7. How it fits</b></summary>

Builds on `main` at `ce7a0d1161` and needs no other pull request. A trial merge with `main` at `cb0f09fdb5` is clean. #1626, #1692 and #1715 meet it in shared files: whichever lands second keeps both sides.

The change builds on main. Trial merges with #1626, #1715 and #1692 meet it in shared files; thirteen other open pull requests merge cleanly.

**Shared files.** Trial merges with #1590, #1628, #1673, #1693, #1710, #1711, #1714, #1716, #1717, #1718, #1736, #1739 and #1741 were clean. #1626 shares lines in pack suggestions, submodule reads, `rules move` and set-up. #1715 shares the walk and the budget stop. #1692 shares engine tests `main` brought in.

</details>

<details><summary><b>8. What is not covered</b>: 4 not verified, 4 limits that stay</summary>

1. **Windows 11** No Windows run at this head.
2. **macOS** No macOS run.
3. **Integration** No integration test file ran at this head, and 102 of the 507 unit test files that reach the changed modules ran.
4. **Real agents** No end-to-end run in a coding agent.

**Limits that stay**

- These readers ignore `GIT_DIR`, `GIT_COMMON_DIR` and `GIT_OBJECT_DIRECTORY`. The one-time `checkouts-main` backfill keeps its old rule.
- A `commondir` over 1 MiB reads as unreadable, where Git would read it.
- A verbatim drive root such as `\\?\C:\w` still reads back as a network path. A Rerail 0.3.0 process still running after the upgrade can write old keys.
- Other reads of Git files outside `git-folder.ts` keep their own bounds; the description names each.

</details>

## 9. What we ask of you

Asks 1 to 3 rule on answers 1 to 3.

1. **May `rerail install` stop and name the Git command when Git gives no answer?** We recommend stopping.
2. **May pack suggestions answer 503 when no checkout is confirmed?** We recommend the 503.
3. **May Enter in `rules move --all` skip a checkout Git cannot locate or check?** We recommend skipping; typing 1 still writes there.

<details><summary><b>10. Evidence</b></summary>

The runs below are at this head; "How you tested it" in the description gives them and the earlier runs of each fix.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | Five changed test files; the new cases over `0b24d3e959`'s source; four single changes; 102 unit test files that reach the changed modules. | The new cases failed over `0b24d3e959`'s source and pass here; each single change failed its case. Of 3,566 tests in the 102 files, 3,519 passed, 46 skipped and one, which compares a folder's identity, failed; it fails over `0b24d3e959`'s source too, 2 of 4. |

**Sources.** Diff against `main` at `cb0f09fdb5`, issues #1603, #1136, #1137 and #1158, the repository reviewer's findings at `0b24d3e959`, and the runs in the description.

</details>
