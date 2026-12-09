# Dependency audit covers standalone Rust builds

For [pull request #1514](https://github.com/neralabs/rerail/pull/1514), head 92bb5586b531. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**A person must approve the change to `.github/workflows/ci.yml` under REVIEW.md. The code owner requested it while reviewing #1441.**

**We recommend:** Verify the pull-request and full audit events at the merged head.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 1,001 lines in 18 files: 782 ship, 219 are tests and text | Maintainer. A person must approve the workflow change. | GitHub runs. Verify the pull-request audit and the full audit. | 1 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A. Rust build check | Check each Rust build _(issue #1481)_ | Only the root build was checked _(issue #1481)_ | Closes the gap. |
| B. Correct dependency pins | Update affected build locks _(issue #1481)_ | Existing pins blocked updates _(Locked resolution)_ | Closes the gap. |

While reviewing #1441, the code owner checked independent Rust builds.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A. Rust build check | #1481: every lockfile that resolves a build is audited, or is listed as exempt with a reason. | CI passed the root lockfile to Cargo and did not select the other workspaces. |
| B. Correct dependency pins | #1481 names seven affected builds. The three generators described there as test inputs also build binaries. | Statbench pinned an older SQLite wrapper. Tape16's compression pins disagreed with its optional parser. The feasibility scanner pinned an older JSON library. |

</details>

## 3. Where to look

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, Check every tracked Rust build, high risk, 96 lines; B, Clear reports in ten build lockfiles, high risk, 686 lines. Read first: scripts/check/ci/dependency-audit.mjs, .github/workflows/ci.yml, fixtures/rust/language/feasibility/Cargo.toml. To skim: 218 lines of tests and 1 line of names tools using the corrected libraries..">

1. **Read first**, 2 min: `scripts/check/ci/dependency-audit.mjs`. Does a report block a pull request only when it is new to that lockfile?
2. **Read first**, 1 min: `.github/workflows/ci.yml`. Does each workflow event keep its rules for choosing a base?
3. **Read first**, 1 min: fixtures/rust/language/feasibility/Cargo.toml. Does the scanner pin match the JSON version in its lockfile?
4. 1 min: fixtures/rust/language/feasibility/Cargo.lock, fixtures/rust/language/feasibility/generate.py, fixtures/rust/language/grammar/Cargo.lock, fixtures/vue/language/grammar/dump/Cargo.lock.
5. 1 min: native/lab/tape16/Cargo.toml, native/lab/tape16/Cargo.lock, docs/final-shape/notes/0096-statbench/Cargo.toml, docs/final-shape/notes/0096-statbench/Cargo.lock.
6. 1 min: docs/rule-syntax/tools/rrlab/Cargo.lock, scripts/profiling/preparation/Cargo.lock, scripts/profiling/reachability/Cargo.lock, tools/bitlex/Cargo.lock, tools/matrix-offload/extract/Cargo.lock.

**Then skim**, 1 min: An inherited report in the same lockfile is still a warning.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, Build locks, high risk: users lose nothing does not hold yet, rules scan: nothing new does not hold yet, Windows 11: no new failure does not hold yet. B, Rust locks, high risk: rules scan: nothing new does not hold yet, Windows 11: no new failure holds with a limit. CI at this head does not hold yet for every change.">

Read the selection and same-lockfile comparison first.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| A. Build locks | users lose nothing | A person must approve the workflow change. |
| A. Build locks | rules scan: nothing new | The GitHub audit events are due. |
| A. Build locks | Windows 11: no new failure | The full suite and 30 Linux rounds are due. |
| B. Rust locks | rules scan: nothing new | The GitHub runs must confirm the live fetch. |
| B. Rust locks | Windows 11: no new failure | Unmaintained, unsound and yanked warnings are not blocking reports. |
| A and B | CI at this head | GitHub workflow proof has not run. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. Check every tracked Rust build**, high risk. The check now selects all 16 build lockfiles in the current tree.

- **Problem:** CI checked the root but skipped independent Rust builds, including tools that generate test data.
- **Who meets it:** People who review or build the standalone Rust tools.
- **What it does:** Selects tracked lockfiles at each revision, with two exact exceptions, and compares findings per build.
- **Risk:** High: the pull request changes the CI workflow.
- **Check:** The CLI cases catch a blanket fixture skip and a report attributed to the wrong lockfile.
- **Picture:** The audit selects 1 of 16 build lockfiles before and 16 of 16 after.
- **Method:** Real Git checkouts with synthetic npm and Cargo replies.

**B. Clear reports in ten build lockfiles**, high risk. All 16 selected lockfiles have zero blocking reports on the dated RustSec snapshot.

- **Problem:** Seven standalone builds and three generators needed corrected dependencies.
- **Who meets it:** People who build these tools outside the root workspace.
- **What it does:** Updates only the dependencies and pins needed for the corrected resolutions.
- **Risk:** High: Tape16's optional parser updates much of the generated lockfile.
- **Check:** The dated snapshot checks every selected lockfile separately.
- **Picture:** On one dated snapshot the number of build locks with blocking reports drops from 10 to zero.
- **Method:** Cargo generated the locks; cargo-audit 0.23.0 checked them offline.

</details>

<details><summary><b>6. The decisions</b></summary>

**List each lockfile or find them in Git?**

**We chose** Find tracked lockfiles in Git and name the two inert copies. **Would change our mind:** A tracked lockfile is not used to resolve a build.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Find the files in Git **(chosen)** | New tracked workspaces join without a list edit. | A Git tree listing for each revision. | No build is excluded by its parent directory. |
| Keep an explicit list | A fixed list to review. | Update it on every new build. | A new build can be missed. |

**Evidence.** The CLI cases detect a build under fixtures and ignore untracked files and both inert copies.

</details>

<details><summary><b>7. How it fits</b></summary>

The selection change depends only on main. The merge with main keeps #1383's release journeys support tests, #1515's Release PR pack validation and #1531's action pins alongside the Dependency audit comment.

The change builds on main. It shares the workflow file with #1496 and #1508 but needs neither pull request.

**Shared workflow.** #1496's workflow edits merge cleanly. The Tape16 manifest and lockfile have a merge conflict (Git's); preserve the reference-writer feature and reconcile the pins before regenerating the lockfile. #1508 merges cleanly.

</details>

<details><summary><b>8. What is not covered</b>: 1 not verified, 1 limit that stays</summary>

1. **GitHub** The live audit events, full suite and 30 Linux rounds beside the shard neighbors are due.

**Limits that stay**

- The tests drive the real audit command with synthetic registry replies. The dated inventory uses a real Cargo audit and an offline database. Nonblocking warnings remain.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The same test file passes with the changed reader on Linux x64 and Windows 11.

| Where | What ran | Result |
|---|---|---|
| Linux x64 and Windows 11 | Vitest at f012cf642e5e | All 13 dependency audit tests pass on each system. The new assertions catch repeated database fetches and a missed fetch when only the base has a lockfile. |
| Windows 11 | 30 rounds at f012cf642e5e | The audit file passed all 30 rounds beside its two CI shard neighbors. Each round passed 17 tests and skipped 10 under the Windows platform guard. |
| Linux x64 | Cargo and Rust 1.95.0 and 1.99.0 | All three fixture generators pass their locked checks with their own pins. |
| Linux x64 | cargo-audit 0.23.0, offline | Zero blocking reports across 16 selected locks at d800f15edc4d. The audit reader and lockfiles are unchanged at the merged head. |

**Sources.** RustSec b5747e8b3a855e37e7667a550df07110e553de13 of 7 December 2026, audited on 8 December. #1481 supplies the maintainer's account.

</details>
