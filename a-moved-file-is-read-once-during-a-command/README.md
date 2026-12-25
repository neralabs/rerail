# Code rules: read a file Git moved once during a command

For the pull request of branch `JeanFrancoisGagne/a-moved-file-is-read-once-during-a-command`, not opened yet, head de349062f71b. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should a look at the other worktrees leave a file a running command may be writing to the next look unread, not read it again?**

**We recommend:** approve, once you agree that a read whose result the look then sets aside can be left out.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 80 lines in 3 files: 29 ship, 51 are tests and text | Bot review. No high-risk path; nothing a person sees changes. | Nothing. Our fork's CI passed one comment earlier. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Moved files read once | Each change read once _(docs)_ | Read at every look _(laptop profiles, hooks probe)_ | Closes the gap. |

Found on 24 December 2026 in profiles of a laptop's daemon, and on a 16-core Linux machine with Claude Code's hooks against a daemon.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Moved files read once | docs/attribution-registry.md:51, C13: "Each change is read, attributed, audited and recorded once." | `#rereadMissingTexts` in `code-rule-bridge.ts` read each source the walk held no text of, though `#toolChanges` then left it to a later walk whatever the read found. |

</details>

## 3. Where to look

1. **Read first**, 5 min: `code-rule-bridge.ts`: `#rereadMissingTexts`, `commandWriting`, `#toolChanges`. Is every source the take leaves unread one `#toolChanges` would leave to the next walk whatever a read found?

**Then skim**, 3 min: `seen-sources-walk-cost.test.ts` gains one case: reads of each moved file at each walk, and the check of the next write.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. read once, low risk: rules scan: nothing new holds with a limit, Windows 11: no new failure holds with a limit. CI at this head holds with a limit for every change.">

Start with `#rereadMissingTexts`.

<details><summary>Each half mark's limit</summary>

| Change | Check | It holds with this limit |
|---|---|---|
| read once | rules scan: nothing new | The counts are from Linux x64 alone; no macOS run. |
| read once | Windows 11: no new failure | One count run a shape, under counting; five timing pairs a shape not run. |
| read once | CI at this head | Not run on the pull request's CI yet. |

</details>

## 5. The changes

**Moved file read once**, low risk: While a shell command runs, a look at the other worktrees no longer reads each file Git moved again.

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

#1717 and #1744 also change `code-rule-bridge.ts`, and #1744 the test file, which Git merges. The change for #1920 edits `#toolChanges` too: the second to land makes the take's read follow its whole rule.

Main merges cleanly. The change for #1920 edits the same clause, and the second to land shares it with the take's read; #1717 and #1744 change the same files, which Git merges.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 2 limits that stay</summary>

1. **Windows 11** did not run; Windows Server 2025 did.
2. **macOS** never ran.

**Limits that stay**

- A session still busy with an earlier take reads once what the walks it missed found, as on main.
- When 1,000 or more calls of the folder's sessions end between a take and its apply, main takes such a change at that walk and this at the next.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "Before and after" holds the counts, "How you tested it" the runs.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | At b6db9decfd97: the changed test file three times, its new case over main's source, one reversal; the 29 test files at the same source; one count run a shape over main's source and at the head | 3 of 3; fails there on the reads alone; the reversal fails; 28 whole, the 29th passing; opens 44,057 to 15,057. |
| GitHub's runners in our fork | At 0b2fcfda18fd: the whole CI, run 51686527761; the changed test file 30 rounds a system | Every job passed; 30 of 30 on Ubuntu 24.04 and on Windows Server 2025. |

**Sources.** The branch and its diff on main 843fafcc3942, read on 24 December 2026.

</details>
