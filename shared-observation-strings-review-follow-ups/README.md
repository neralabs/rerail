# Linked worktrees: restore text first and reuse the Git folder lookup

For [pull request #1635](https://github.com/neralabs/rerail/pull/1635), head 457a13a955a3. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Do you approve letting a resumed session answer its first event before the Git folder lookup finishes?**

1. The first event no longer waits for the Git folder lookup.

**We recommend:** restore the text first and reuse one lookup per scan.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 123 lines in 5 files: 17 ship, 106 are tests and text | Person approves. The first event waits for text, not Git. | Test repeats. Repeat the revised test with its current CI neighbours. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| First event on resume | Restore the text before a rewrite _(code comment)_ | Git delayed the read _(review)_ | Closes the gap, changes answer 1. Restores text first |
| Nested worktree scan | Find the common folder _(code comments)_ | One scan, two reads _(review)_ | Closes the gap. |
| Git entry listing | Use the real .git file _(code comment)_ | Missing check went unnoticed _(review)_ | Closes the gap. |

Issue #1631 records five points from the review of #1606.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| First event on resume | At 3029cbb0e1fe, runtime.ts:3188 waits for heldTextsRead. In code-rule-bridge.ts:3022 the lookup comes first. | The bridge looked up the Git folder before it asked for the held text. |
| Nested worktree scan | At 3029cbb0e1fe, code-rule-bridge.ts:4702 gives the walk a lookup and line 4709 calls gitCommonFolder again for sharing. | The scan used a second lookup to choose sharing peers after the walk. |
| Git entry listing | At 3029cbb0e1fe, code-rule-bridge.ts:2075 explains why only the exact name in the listing can identify the .git entry. | Changing the spelling alone left the entry type unchanged. Both paths still saw a file. |

</details>

## 3. Where to look

1. **Read first**, 2 min: `src/engine/code-rule/code-rule-bridge.ts`: `#openEvaluator` and `#scanWorktree`. Does resume restore text first? Does each scan reuse the lookup while still checking for removal after Git answers?
2. 1 min: `src/engine/code-rule/attribution/observation-strings.ts`: `peerStrings`.

**Then skim**, 1 min: Check the paused lookup, the directory iterator, the read count and the limits on what the heap helper sees.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Git lookup, low risk: independent review does not hold yet, users lose nothing holds with a limit, Windows 11: no new failure holds with a limit. CI at this head does not hold yet for every change.">

Both systems caught late restoration, a repeated lookup and the missing name check.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Git lookup | independent review | The review of #1606 identified the five points. The revised test and release note still need independent review. |
| Git lookup | users lose nothing | The tests confirm restored text and shared paths and digests. They do not check the next audit after a rewrite or time the first event. |
| Git lookup | Windows 11: no new failure | All 13 cases passed with the two Windows neighbours. The real rename passed. The full Windows suite did not run. |
| Git lookup | CI at this head | The pull request's CI has not run. |

</details>

## 5. The changes

**Restore text first, reuse the lookup**, low risk: The first event stops waiting for Git. A nested scan saves one lookup.

<details><summary><b>6. The decisions</b></summary>

**When should a resumed session look up the Git folder?** (ask 1)

**We chose** to restore held text first. The first event needs that text, not the repository identity. **Would change our mind:** If restoring the text needed the repository identity, the lookup would have to come first.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Restore text first **(chosen)** | The first event can finish while Git waits. | The lookup starts after the read. | No change to which files Rerail restores. |
| Keep the old order | The same checks as before. | One more lookup before text is ready. | A slow lookup delays the first event. |
| Start both together | Text restoration can start immediately. | Rerail must manage both operations at once. | No known change to the result. I did not test this option. |

**Evidence.** On Linux and Windows, pausing the lookup left readiness pending on main. With the order reversed, the text was ready during the pause.

</details>

<details><summary><b>7. How it fits</b></summary>

Follows #1606. Trial merges with main 3029cbb0e1fe and #1628 at 3bfb8e200c were clean. #1628 edits the bridge and the helper this test imports. The combined tree passed the TypeScript check. Its tests did not run.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 3 limits that stay</summary>

1. **CI repeats** The 30 rounds on each system at 6e0b3ef88bb6 used the prior test and neighbours. They do not cover this edit.
2. **Broader tests** No other test imports the edited test. The tests that import the product modules did not all run at this head.
3. **Full suite** The full build, full suite and macOS did not run.

**Limits that stay**

- The test counts readFile calls on one string path, not handle reads. It does not check exclusion or sharing in that same scan.
- The listing uses the opendir iterator. The tests do not model file URLs. The real rename requires case-insensitive lookup.
- Only slices report backing text, at most 1,024 characters of the direct parent.

</details>

## 9. What we ask of you

Ask 1 rules on answer 1.

1. **Approve the change to what the first event waits for?** We recommend restoring text before looking up the Git folder.

<details><summary><b>10. Evidence</b></summary>

The tests measure how much work a scan does and what the first event waits for. They do not time a session.

| Where | What ran | Result |
|---|---|---|
| Linux x64 and Windows 11 | Main source 3029cbb0e1fe | The revised cases found two reads and pending text readiness on both systems. |
| Linux x64 and Windows 11 | Head 039dbc5d9b0a | All three focused cases passed. Six changes made one at a time each failed the intended assertion. |
| Linux x64 | CI shard 2 of 8 | The file and its two neighbours ran together once. Fourteen cases passed and one skipped. |
| Windows 11 x64 | CI shard 11 of 11 | All 13 cases passed in one run with both neighbours and the engine for this commit's native tree. |
| Linux x64, 32 CPUs | Three file runs per revision | Median 4.781 s at 3029cbb0e1fe and 4.908 s at 039dbc5d9b0a. Starting load averages ranged from 18.82 to 21.13. |
| Windows 11, 8 virtual CPUs | Three file runs per revision | Median 14.574 s at 3029cbb0e1fe and 17.507 s at 039dbc5d9b0a. Starting CPU use ranged from 0% to 3%. |

**Sources.** Issue #1631, the diff and Vitest runs at 039dbc5d9b0a. Rerail built from main found no new violations. The published comparison could not load the newer pack.

</details>
