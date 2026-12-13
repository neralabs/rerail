# Reuse compiled file patterns across rules

For [pull request #1662](https://github.com/neralabs/rerail/pull/1662), head d17cc85e6d41. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Rules that use the same ordered list of file patterns now share one compiled expression, and each file is still tested against it.**

**We recommend:** keep 512 expressions per process and discard the oldest when full.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 51 lines in 3 files: 16 ship, 35 are tests and text | Low risk. The same matcher checks each path. | Tests. The 30 runs on each system predate the revised tests. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| File scope | Check each file _(rule scope)_ | Repeated pattern compilation _(repeated compilation)_ | Closes the gap. Reuse by pattern text |

Profiling Linux daemon CPU during Edit and Bash checks.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| File scope | `src/engine/rr/rr-rule-scope.ts:25` asks for an expression each time it tests a path. | The matcher translates the list on every call. |

</details>

## 3. Where to look

1. **Read first**, 3 min: `src/engine/catalog/rule-pack-matcher.ts`: `globPattern`. Can a character inside one pattern ever move the boundary of the next?

**Then skim**, 2 min: Read `test/engine/catalog/rule-packs.test.ts:275-305`. Does a hit avoid compilation? Does the rebuilt expression match the original path?

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. File patterns, low risk: Windows 11: no new failure holds with a limit. CI at this head does not hold yet for every change.">

Compare the key with the comma, NUL, pipe and plain text examples.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| File patterns | Windows 11: no new failure | The test reads the private limit as a decimal literal. Renaming it or computing it would require a test edit. |
| File patterns | CI at this head | All 103 tests passed on Linux x64 and Windows 11 x64. The 30 runs per system at b59a98b57773 predate the test edits. No full GitHub CI result at this revision. |

</details>

## 5. The changes

**Reuse compiled file patterns**, low risk: Compile the same list once while it stays in the cache.

<details><summary><b>6. The decisions</b></summary>

**Where should rules reuse compiled expressions?**

**We chose** to store up to 512 expressions by list content in the matcher. **Would change our mind:** A caller that changes a returned expression or needs matching to depend on rule state.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Share by pattern text **(chosen)** | Share across rules without changing callers, as with other catalog maps. | Build a key on each call and retain up to 512 entries. | No change to which files match. |
| Compile once per catalog snapshot | Share lists by text and discard removed packs with the snapshot. | Callers must carry compiled expressions from code-rule-dsl-catalog.ts:750-753. | Changes how scopes reach the matcher. |
| Keep a copy per rule | No shared result between rules. | Each rule still compiles common patterns and must discard its copy when the rule changes. | Misses reuse across rules on the same edit. |

**Evidence.** The 1,185 .rerail files in packs/ contain 149 distinct .scope lines in 97 distinct per-file sets. These figures describe the source files rather than live cache entries.

</details>

<details><summary><b>7. How it fits</b></summary>

Stands alone. #1626 changes the Git listing in the same matcher and merges cleanly. Draft #1565 adds pack tests. The shared file merges cleanly. Git needs a manual merge in 18 other files with or without this change.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 1 limit that stays</summary>

1. **Windows laptop** Windows tests check results, not CPU savings.
2. **Concurrent edits** No comparison of hook deadlines across concurrent sessions at this revision.
3. **Published package** Rerail 0.1.1 could not load the repository's pack format.

**Limits that stay**

- A 512-entry limit bounds the number of pattern lists kept, not their total byte size. Cycling through more than 512 distinct lists in order misses on every lookup.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

One Edit per build and system measured how many expressions the daemon built, not how much time it saved. The hook returned {} in all four runs. No product code changed after c343accc124c.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | One Edit to app.py through the built hook and daemon with Complexity and Python. | 982 expressions built at b35435e714fc, 14 at c343accc124c. Both runs used 16 distinct expression texts, tested the path 982 times and found 464 matches. |
| Windows 11 x64 | One Edit to app.py with the same two packs. | 988 expressions built at b35435e714fc, 14 at c343accc124c. Both runs used 16 distinct expression texts, tested the path 988 times and found 467 matches. |
| Linux x64 | Run the revised cases with main's matcher, then the file at d17cc85e6d41. | Both failed with main's matcher. All 103 passed with the change. The cases also passed with least-recently-used eviction and limits of 256 and 1,024. |
| Linux x64 | Evict early or late, delete on read, store under the evicted key or join patterns with a pipe, one change at a time. | Each change failed the intended assertion at line 299, 303, 299, 304 or 284 respectively. |
| Windows 11 x64 | Check eviction policy, two different limits and three defects separately. | Both cases passed at 256 and 1,024. All 103 passed with least-recently-used eviction. Late eviction failed at line 303, a wrong replacement at 304 and the pipe collision at 284. |
| Linux x64 | Run each revision's own file three times on a shared machine. | All six runs passed. Median Vitest durations were 21.10 seconds on main and 21.38 seconds here. The two revised cases took 5.11 milliseconds together at the median. No other test file imports this changed test. All 103 passed again in a separate run. |
| Linux x64 | Two runs of tests that import the matcher at c343accc124c. | Of 496 unit files, 490 passed, 5 skipped and 1 failed. Of 35 integration files, 34 passed and 1 skipped. A daemon start test timed out with a 35-byte temporary folder. This branch includes #1634's change to that test. I did not rerun it after the merge. |
| Linux x64 | Rules review at d17cc85e6d41 against main 7a2242843535. | Rerail 0.2.7 built from main ran 45 rules and reported no new findings. The complexity of globPattern rose from 1 to 4. The pack data publishing rule did not run. Published 0.1.1 rejected the pack format. |

**Sources.** Daemon counts, Vitest results, published pack sources, rules review logs, the separate complexity check and trial merges.

</details>
