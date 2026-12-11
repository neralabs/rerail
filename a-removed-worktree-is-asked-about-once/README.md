# Stop starting Git for a removed worktree

For [pull request #1602](https://github.com/neralabs/rerail/pull/1602), head 69d4560add01. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**How can the daemon skip Git for a missing worktree without keeping stale answers?**

**We recommend:** check for a directory entry before starting Git, and do not cache the missing answer.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 164 lines in 4 files: 12 ship, 152 are tests and text | Fast. No high-risk files, wording or option changes. | Tests. GitHub CI has not run at this commit. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Missing worktree | Skip Git while the path is missing _(Issue #1592)_ | Three lookups started Git three times _(Red test)_ | Closes the gap. |

A daemon kept a session open after Claude Code stopped without sending SessionEnd and its worktree was removed.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Missing worktree | Issue #1592 asks Rerail to stop looking for Git in a removed folder until the folder exists again. | Placement called Git before it checked for a missing directory entry. The next lookup tried again. |

</details>

## 3. Where to look

1. **Read first**, 2 min: `repository-identity.ts`: `gitFindsNone` before Git starts. Does it tell absence apart from a dangling link or a failed read?

**Then skim**, 1 min: The tests count starts when placement returns the right answer, and still compare answers with Git.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Worktree path, low risk: the first five checks hold. CI at this head does not hold yet for every change.">

A directory-entry check before Git placement.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Worktree path | CI at this head | No GitHub CI run at this commit. |

</details>

## 5. The changes

**Skip Git for a missing worktree**, low risk: Check the directory entry before starting Git. Check again on the next lookup.

<details><summary><b>6. The decisions</b></summary>

**What should the next lookup do?**

**We chose** Check for a directory entry again instead of keeping the missing answer. **Would change our mind:** A supported path where lstat reports absence but Git can still enter the worktree.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Check the directory entry **(chosen)** | No Git for a missing path. The next lookup can see a replacement. | One lstat when the existing fast checks do not settle placement. | No API, rule format or stored data changes. |
| Keep the missing answer | Could reuse a result while a path remains missing. | Needs a path check anyway and a new cache entry. | The result must not outlive the missing path. |
| Retry on a timer | Fewer path reads while the path stays missing. | A delay before trying placement again. | A lookup can miss a worktree that returned before the timer fires. |

**Evidence.** The resolver finds a linked worktree before removal. Three lookups after removal start no Git at the fix.

</details>

<details><summary><b>7. How it fits</b></summary>

#1575 changes the rule catalog. This fix leaves that file alone and merges cleanly with #1575 at c8cf74a5a2ad.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 2 smaller gaps, 1 limit that stays</summary>

1. **Full CI** Not run. The full unit selection did not finish on either system, and the Windows integration run did not finish.
2. **Linux integration** The 34 selected files had the same counts at main and the fix. Eight tests failed because standalone OMP was not configured.
3. **One-second deadline** Not measured at 1, 4, 8 or 13 sessions, cold or warm.

**Smaller gaps**

- **Session cleanup** The daemon still keeps a session open when it did not send SessionEnd.
- **Catalog refresh** Main can report a returning stopped worktree as unrecorded on the first refresh. This fix does not change that.

**Limits that stay**

- The unit tests count starts at the Git runner. They do not measure hook latency.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description lists the assertion failures and changed-file results.

**Sources.** The diff against main 4b0e7741056b and the two changed test files.

</details>
