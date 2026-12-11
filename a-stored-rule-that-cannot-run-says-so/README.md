# Rules: say when a stored rule cannot run

For the pull request of branch `JeanFrancoisGagne/a-stored-rule-that-cannot-run-says-so`, not opened yet, head 86c9f1d234f3. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**What should the CLI say when it cannot check or run a rule?**

**We recommend:** explain why the check stopped or the saved rule cannot run.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 179 lines in 4 files: 57 ship, 122 are tests and text | Code owner. CLI output changes need a person's approval. | Approval. REVIEW.md requires a person's approval. | 1 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Rule diagnostic | Keep the rule and explain what stopped _(Issue #724)_ | Incorrect verdict or missing reason _(Rule CLI)_ | Closes the gap. |

A Java rule uses a feature that Rerail's compiler does not yet support. See #724.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Rule diagnostic | The issue gives the CLI output for a Java rule using name resolution. | Test treated the compiler's unsupported feature as a validation error. Show and Add did not give the compiler's reason for those stored rules. |

</details>

## 3. Where to look

1. **Read first**, 2 min: `src/cli/rule-draft.ts`: the unchecked verdict and stored rule notice. Does Test report why no cases ran? Do Show and both Add writes keep their stdout?

**Then skim**, 1 min: Five CLI regression cases cover Test in text and JSON, both Show paths and both Add writes.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Rule notice, medium risk: rules scan: nothing new does not hold yet, Windows 11: no new failure does not hold yet. CI at this head does not hold yet for every change.">

The CLI explains why the unsupported rule cannot run.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Rule notice | rules scan: nothing new | The 30 repeats on each system are still due. |
| Rule notice | Windows 11: no new failure | This CLI change needs a person's approval. |
| Rule notice | CI at this head | Hosted CI has not run at this commit. |

</details>

## 5. The changes

**Explain why a rule cannot run**, medium risk: Tell the author what the compiler does not support without hiding the draft or placement.

<details><summary><b>6. The decisions</b></summary>

**What exit code should an unchecked test use?**

**We chose** Keep exit 1 and report unchecked validation with valid: null. **Would change our mind:** Revisit if the CLI defines a separate exit code for an unchecked draft.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Keep exit 1 **(chosen)** | Scripts still see an unsuccessful test. | Read the report to tell invalid from unchecked. | No exit contract. |
| Return exit 0 | The command exits without an error. | A script can read it as a pass even though no cases ran. | The unsuccessful-test exit. |

**Evidence.** The Test case supplies two examples. The unchecked report contains no case results.

</details>

<details><summary><b>7. How it fits</b></summary>

The rule format, API, native Engine and new-rule placement stay unchanged.

**Shared files.** Main includes #1579 and #1578. Git merged #1496, #1565, #1575, #1576, #1584 and #1587 cleanly. The Git merge conflict in #1528's dashboard code also occurs on main alone; the reference merges cleanly. No tests ran on those combinations.

</details>

<details><summary><b>8. What is not covered</b>: 1 not verified, 1 limit that stays</summary>

1. **Language support** The fix explains why a Java rule cannot run. It does not add Java name resolution.

**Limits that stay**

- Show compares parsed JSON. Separate buffers do not establish the timing of writes across stdout and stderr.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

Reproduce the issue with a Java draft using name resolution, then Show or update the stored rule.

| Where | What ran | Result |
|---|---|---|
| Linux x64 and Windows 11 | Five CLI regression cases | Main failed all five with the tests applied. The merge passed all five. |
| Linux x64 and Windows 11 | Importer tests | All 41 unit test files passed on main, at the merge and with the Add read-back checks. The Show Me integration test also passed on Linux x64. |
| Windows 11 | Add write checks | Each skipped write failed its own case. Both Add cases and the compiled CLI replay passed with the writes restored. |
| Git | Merges | Main and six other pull requests merged cleanly. The Git merge conflict with #1528 is also present on main. |
| Pre-commit | Add read-back commit | The checks passed. Justfile formatting was skipped because just was unavailable. |

**Sources.** Vitest, pre-commit and Git merge-tree output.

</details>
