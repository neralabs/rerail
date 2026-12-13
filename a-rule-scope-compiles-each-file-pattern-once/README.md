# Reuse compiled file patterns across rules

For [pull request #1662](https://github.com/neralabs/rerail/pull/1662), head 248d80b0470a. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Rules that use the same ordered list of file patterns now share one compiled expression, and each file is still tested against it.**

**We recommend:** keep 512 expressions per process and discard the oldest when full.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 53 lines in 3 files: 18 ship, 35 are tests and text | Low risk. The same matcher checks each path. | Tests. Repeat the Linux tests and check CI. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| File scope | Check each file _(rule scope)_ | 988 expressions for 16 texts on Windows _(repeated compilation)_ | Closes the gap. Reuse by pattern text |

Profiling Linux daemon CPU during Edit and Bash checks.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| File scope | `src/engine/rr/rr-rule-scope.ts:25` requests an expression per path. | The matcher translates each list on every call. |

</details>

## 3. Where to look

1. **Read first**, 3 min: `src/engine/catalog/rule-pack-matcher.ts`: `globPattern`. Can a character inside one pattern move the next boundary?

**Then skim**, 2 min: Check reuse and matching after eviction in `test/engine/catalog/rule-packs.test.ts:275-305`.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. File patterns, low risk: the first five checks hold. CI at this head does not hold yet for every change.">

Compare the comma, NUL, pipe and plain text keys.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| File patterns | CI at this head | At d66881ebe4b7, Windows passed all 30 rounds. Linux repeats and full CI remain open. Both systems passed 30 rounds at d17cc85e6d41. |

</details>

## 5. The changes

**Reuse compiled file patterns**, low risk: Compile each list once while it stays cached.

<details><summary><b>6. The decisions</b></summary>

**Where should rules reuse expressions?**

**We chose** to share expressions by list content in the matcher. **Would change our mind:** A caller that mutates expressions or needs rule-specific matching.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Share by text **(chosen)** | Reuse across rules. | Build keys and retain 512 entries. | Callers stay unchanged. |
| Compile per snapshot | Drop unused patterns with the catalog. | Pass expressions through callers. | Changes scope handling. |
| Compile per rule | Isolate rules. | Duplicate common patterns. | No cross-rule reuse. |

**Evidence.** The 1,185 .rerail files in packs/ contain 149 distinct .scope lines in 97 distinct per-file sets. These count source patterns, not live entries.

</details>

<details><summary><b>7. How it fits</b></summary>

#1626's Git listing merges cleanly. Draft #1565's pack tests merge cleanly. The same 18 other files conflict against main alone.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 2 limits that stay</summary>

1. **Windows laptop** No timing.
2. **Concurrent edits** No hook deadline comparison.
3. **Published package** Rerail 0.1.1 rejected the pack format.

**Limits that stay**

- The cache bounds entries, not bytes. Cycling through more than 512 lists in order misses every time.
- The eviction test reads the private decimal constant. Renaming or computing it requires a test edit.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

One app.py Edit per build with Complexity and Python measured work, not time saved. Both systems used 16 expression texts and returned {}. Only a comment changed in the matcher since measurement.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | Daemon at b35435e714fc and c343accc124c. | 982 expressions then 14. Both made 982 checks with 464 matches. |
| Windows 11 x64 | Same builds and edit. | 988 expressions then 14. Both made 988 checks with 467 matches. |
| Linux and Windows | Rule packs at d17cc85e6d41. | 103 passed. Both cases accepted limits of 256 and 1,024 and least-recently-used eviction. Early eviction, deletion on read, late eviction, wrong replacement and pipe collision failed at lines 299, 299, 303, 304 and 284 respectively. |
| Linux x64 | Three runs per revision. | Median duration: 21.10 s on main, 21.38 s at d17cc85e6d41. Both new cases together took 5.11 ms. |
| Linux x64 | Matcher importers at c343accc124c. | Unit files: 490 passed, 5 skipped, 1 daemon start timeout. Integration: 34 passed, 1 skipped. No rerun after #1634 changed the timeout test. |
| Windows 11 x64 | At d66881ebe4b7, rule-packs.test.ts ran with installed-packs.test.ts and packs-lock.test.ts. | 30 of 30 rounds passed. Each passed 142 tests and skipped none. |
| Linux x64 | Rerail 0.2.7 at 70b523daeb2d checked d66881ebe4b7. | 25 Steer and 20 Log rules ran. The pack data publishing rule did not run. |

**Sources.** Daemon counts, Vitest, pack sources, rules checks and trial merges.

</details>
