# Rules: say when a stored rule cannot run

For the pull request of branch `JeanFrancoisGagne/a-stored-rule-that-cannot-run-says-so`, not opened yet, head ee96be25336e. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**What should the CLI say when it cannot validate or run a rule?**

**We recommend:** say where validation stopped or why the stored rule does not run.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 242 lines in 4 files: 86 ship, 156 are tests and text | Code owner. CLI output changes need a person's approval. | Approval. REVIEW.md requires human review. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Stored rule | Keep the draft and explain inactivity _(Issue #724)_ | CLI omits reason or misstates verdict _(Java rule)_ | Closes the gap. |

Issue #724 shows a Java JSON draft tested, added and shown through the CLI.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Stored rule | The issue gives the API's inactivity reason and asks for it in the CLI. | Test treats a compiler stop as a verdict. Show and Add do not forward the compiler's reason. |

</details>

## 3. Where to look

1. **Read first**, 1 min: `src/cli/rule-draft.ts`: the compiler verdict and stored reason. Does Test leave the verdict open? Do Show and both Add writes give the compiler's reason on stderr?

**Then skim**, 1 min: One Test case checks the unfinished verdict. Three Show rows and two Add rows check the compiler's reason and what stays on stdout.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Inactive rules, medium risk: fails without the fix holds with a limit, independent review holds with a limit, users lose nothing holds with a limit, rules scan: nothing new holds with a limit, Windows 11: no new failure does not hold yet. CI at this head does not hold yet for every change.">

The CLI says why a saved rule does not run without adding Java support.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Inactive rules | fails without the fix | Storage, the shown draft and Add's stdout stay unchanged. |
| Inactive rules | independent review | The null JSON verdict applies only when an unsupported feature stops compilation. |
| Inactive rules | users lose nothing | The command still exits 1 when it cannot finish validation. |
| Inactive rules | rules scan: nothing new | The draft test file ran 30 times on Linux x64 and on Windows 11 at this head with no failed round. |
| Inactive rules | Windows 11: no new failure | This CLI change needs a person's approval. |
| Inactive rules | CI at this head | Hosted CI has not run at this commit. |

</details>

## 5. The changes

**Explain inactive JSON rules**, medium risk: Report unfinished validation and keep Show and Add stdout unchanged.

<details><summary><b>6. The decisions</b></summary>

**What should an unsupported test exit mean?**

**We chose** Keep exit 1 and report unfinished validation with valid: null. **Would change our mind:** Revisit if the CLI defines a separate exit code for an unchecked draft.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Keep exit 1 **(chosen)** | Scripts still see an unsuccessful test. | Read the report to tell invalid from unchecked. | No exit contract. JSON gives a null verdict. |
| Return exit 0 | The command exits without an error. | A script can read it as a pass even though no tests ran. | The unsuccessful-test exit. |

**Evidence.** The compiler stops before it can check the rest of the draft. It gives a reason but no completed verdict.

</details>

<details><summary><b>7. How it fits</b></summary>

The draft stays on Show's stdout. Add's stdout, the rule engine, new-rule placement and migration stay unchanged.

**Shared files.** #1545 places new custom rules in `.rerail/rules/`. Git trial merges with main and #1527 and #1528 are clean. Both pull requests share `docs/reference.md`. No tests ran on those combinations.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 4 limits that stay</summary>

1. **Other unchecked drafts** An unavailable engine or disabled feature can still get an invalid verdict. See #1540.
2. **Other commands** Move, configured pack Show, pack updates and conversation notices stay unchanged.

**Limits that stay**

- The Test fixture has neither an earlier invalid clause nor any supplied cases.
- Show compares parsed JSON, not stdout bytes.
- Add does not read back the edit. Separate buffers do not establish when the CLI writes to each stream.
- The five name-resolution cases skip if every supported language gains scope. The Java calls case has its own guard.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description lists the CLI cases and the JSON compatibility change.

| Where | What ran | Result |
|---|---|---|
| Linux x64 and Windows 11 | Draft file | 71 passed on Linux. Windows passed 70 with one platform skip. Without the fix, only the pack-copy row failed on either system because stderr was empty. |
| Linux x64 | Assertion checks | Dropping the notice or reason failed both Add and all three Show rows. Forwarding only resolves failed only the pack copy. Rewording passed; a false verdict, reversed order or missing ownership failed the affected rows. |
| Linux x64 | Built CLI and daemon | Two replays per version; four daemon replies at HTTP 200. The two Add and two Show commands kept exit 0 and identical stdout. Only the fixed pack-copy Add printed the new reason. |
| Linux x64 | Pre-commit and file time | Pre-commit exited 0. Median file time was 8.80 s on main and 10.20 s with the fix, three runs each at different host loads. |
| Rules review | Reviewer built from the merge base | No new findings. Maximum edited or added complexity was 6. The published reviewer could not load the base's pack. |
| Git | Trial merges | Trials with main and both overlapping pull requests were clean. |

**Sources.** Vitest results and Git merge-tree results.

</details>
