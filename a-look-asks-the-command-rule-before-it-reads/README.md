# Code rules: leave a file to a running command before reading it

For the pull request of branch `JeanFrancoisGagne/a-look-asks-the-command-rule-before-it-reads`, not opened yet, head d93a41db1a8c. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should every look at a folder decide, before it reads, which files it leaves to a running command, and skip those reads?**

**We recommend:** approve, once you agree that the look's own folder may skip a read whose result it sets aside, as the take of other worktrees now does.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 513 lines in 7 files: 123 ship, 390 are tests and text | Bot review. No high-risk path; a newly unreadable file is reported later. | Nothing. CI and 30 rounds passed on Linux and Windows. | 1 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Own folder read once | Each change read once _(docs)_ | Read at every pass _(audit, hooks probe)_ | Closes the gap. |

Found on 24 December 2026 by an audit of the first change for #1927, read from the code.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Own folder read once | docs/attribution-registry.md:51, C13: "Each change is read, attributed, audited and recorded once." | `#observedFile` in `code-rule-bridge.ts` read each file whose stamp moved, though `#toolChanges` then left it to the next pass whatever the read found. |

</details>

## 3. Where to look

1. **Read first**, 5 min: `code-rule-bridge.ts`: `leftToCommand`, `#observedFile`, `commandSinceApplied`. Does every file a look skips reading stay left at its apply?

**Then skim**, 3 min: `seen-sources-walk-cost.test.ts`: the pass case runs three ways, and one case drops the command from the record during a pass.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. rule first, low risk: Windows 11: no new failure holds with a limit. CI at this head holds for every change.">

Start with `leftToCommand`.

<details><summary>Each half mark's limit</summary>

| Change | Check | It holds with this limit |
|---|---|---|
| rule first | Windows 11: no new failure | A file that becomes unreadable while a command runs is reported after it, unless its size alone shows that. |

</details>

## 5. The changes

**One rule before every read**, low risk: While a shell command runs, a look at the session's folder reads nothing the command may be writing.

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

It follows #1934, the first part of #1927, now in main; #1744 changes the same files, which Git merges. The change for #1920 edits the same rule: the second to land puts its second-boundary rule inside the rule every reader builds.

It builds on main, which holds #1934. The change for #1920 edits the same rule, and the second to land puts its rule inside the one every reader builds; #1744 changes the same files, which Git merges.

</details>

<details><summary><b>8. What is not covered</b>: 1 not verified, 2 limits that stay</summary>

1. **macOS** never ran.

**Limits that stay**

- A file that becomes unreadable while a command runs is reported after it, unless its size alone shows that.
- A command that begins during a look has its files read by that look and left by its apply, as on main.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "How you tested it" holds the runs.

**Sources.** The branch and its diff on main d2229bfe92, read on 25 December 2026.

</details>
