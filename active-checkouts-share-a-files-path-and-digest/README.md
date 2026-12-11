# Active checkouts share matching paths and digests

For [pull request #1606](https://github.com/neralabs/rerail/pull/1606), head df0385f44814. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**How can active checkouts share file names and digests without sharing their changes?**

**We recommend:** share matching text through the existing checkout maps and keep each checkout's own observations.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 663 lines in 8 files: 195 ship, 468 are tests and text | Standard. Performance change without visible behavior changes. | Review and CI. No other pull request must land first. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Checkout memory | Separate observations in each active checkout _(docs)_ | Identical paths and digests kept twice _(heap snapshots)_ | Closes the gap. |

Measured on Linux x64 on 10 December 2026.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Checkout memory | `docs/attribution-registry.md` describes one CheckoutReader per starting checkout and WorktreeWalks for other checkouts a session works in. | A reader cannot borrow matching strings without the same common Git directory or when it restores an observation without checking peers. |

</details>

## 3. Where to look

1. **Read first**, 2 min: `src/engine/code-rule/attribution/observation-strings.ts`. Does a saved observation check active peers while an unchanged active observation skips the lookup?
2. 3 min: `src/engine/code-rule/code-rule-bridge.ts`, `src/engine/code-rule/worktree-walks.ts` and `src/engine/code-rule/attribution/checkout-reader.ts`.

**Then skim**, 2 min: The bridge tests count path and digest nodes in live maps. One opens a peer while a deletion audit is waiting on the evaluator, then releases that audit to reject.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Observation, medium risk: rules scan: nothing new holds with a limit. CI at this head holds for every change.">

Match digests before borrowing them. Keep stamps and times with their own checkout.

<details><summary>Each half mark's limit</summary>

| Change | Check | It holds with this limit |
|---|---|---|
| Observation | rules scan: nothing new | The heap reader checks direct slice backing, not absolute strings held by part of a concatenation. |

</details>

## 5. The changes

**Share matching text**, medium risk: Reuse one path and digest even when the main Git directory is linked or a rejected deletion restores an observation.

<details><summary><b>6. The decisions</b></summary>

**Where should shared paths and digests live?**

**We chose** the existing reader and walk maps. **Would change our mind:** An unchanged observation in an active reader skips peer lookup. A new or returning observation can look through every active peer when no digest matches.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Reuse strings from active checkouts **(chosen)** | Separate observations without a second string store. | Look up the path in the other active maps. | No digest can be borrowed when the contents differ everywhere. |
| Add a shared string table | Look up a string in one place. | Track when the last checkout stops using a string. | A missed removal would keep strings after the relevant reader or walk ends. |

**Evidence.** Earlier Linux x64 snapshots counted zero duplicate bytes across two active readers with 01381af6369a source. The bridge tests catch duplicates when the main Git directory is linked or a rejected deletion restores an observation.

</details>

<details><summary><b>7. How it fits</b></summary>

This change includes main at `4b0e774105` and needs no other pull request to land.

**The shared file.** The change keeps main's `walkPath` copy and reuses its result.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 2 limits that stay</summary>

1. **Divergent worktrees** Many active worktrees with different contents were not timed.
2. **Final release** The heap tests inspect live observations, not release after the last watcher leaves.

**Limits that stay**

- Sharing concerns path and digest text. Each worktree keeps its own observation map.
- The Codex apply_patch attribution test can also fail on Windows main (#1453).

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description names the fixtures, runs and limits.

| Where | What ran | Result |
|---|---|---|
| Linux x64 and Windows 11 | Main .git directory link | The two readers held four nodes without the link lookup and two with it. |
| Linux x64 and Windows 11 | Rejected deletion audit | The two readers held four nodes after a direct restore and two after the restored observation checked its peers. |
| Linux x64 | Built-CLI reopen replay | Across 80 matching files, closing and reopening a checkout's session left 11,520 duplicate path and digest bytes with 01381af6369a source and zero at 0549607f8c. |
| Windows 11 | Integration imports | Both sides passed 134 cases, failed the same four socket and file-mode cases, and skipped five. |

**Sources.** The earlier 10,000-file run kept both readers active throughout. The bridge tests cover the directory-link layout, rollback after a rejected audit, reopening and resume.

</details>
