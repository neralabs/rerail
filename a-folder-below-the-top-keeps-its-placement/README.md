# A session below its checkout's top asks Git where it is once

For [pull request #1227](https://github.com/neralabs/rerail/pull/1227), head f9732c61c5. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should a folder below a checkout's top take Git's kept answer while the facts it was kept under stand?**

**We recommend:** approve it: a session two folders below asks Git 4 times at its start, not 7, later sessions none, not 3, and each change Git reads sends the next lookup to Git.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 298 lines in 3 files: 139 ship, 159 are tests and text | Automated. No high-risk path in `REVIEW.md`; the reviewer may approve. | Nothing. No CI run at this head yet: not pushed. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Each lookup asks Git | Git's answers kept per checkout _(code comment)_ | Each lookup below the top asks Git _(CLI runs, #1224)_ | Closes the gap. |

Found on 28 November 2026 through the built CLI, a real daemon and the built hook on Linux x64 and Windows 11.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Each lookup asks Git | The comment above `heldTopLevels` in `src/engine/catalog/repository-identity.ts` at 402d2e38df; `placed` serves a kept answer only through `placementInputs`, which reads the folder's own `.git`, so a folder below the top always reaches `acceptedByGit`. | `placed` goes to `acceptedByGit` for any folder with no placement inputs, which runs Git on the caller's thread; `keepAcceptance` keeps Git's answer for the worktree registry alone. The status line's request, the stopped-repository check and `recordCheckout` each look the folder up at a session's start. |

</details>

## 3. Where to look

1. **Read first**, 12 min: `repository-identity.ts`: `placed`, `keptBelowTop`, `standingBelowTop`, `searchedPastNothing`, `heldTop`, `heldFor`, `keptOnceTopPlaced`. Can a kept answer serve after a change that moves Git's answer for the folder?

**Then skim**, 6 min: Thirteen cases count Git through the file's own stand-in: each change Git reads sends the next lookup to Git, and Rerail answers as Git does.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. kept below, low risk: independent review does not hold yet. CI at this head holds with a limit for every change.">

One change, low risk: a mistake would name a folder's old top level until Git is asked again. Start at `keptBelowTop`.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| kept below | independent review | No independent review of this head yet. |
| kept below | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. The commit hook's lint and type-check pass. |

</details>

## 5. The changes

**Keep a placement below the top**, low risk: Two folders below, Git held the daemon's thread 356 ms at a session's start; now 164 ms (Windows 11).

<details><summary><b>6. The decisions</b></summary>

**Under which facts may a placement take Git's kept answer for a folder?**

**We chose** the registry's stamp, nothing Git passes below the top, and the top level's own kept answer standing now. **Would change our mind:** A case where Git's answer for the folder moves while all three stand.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Stamp, no marker between, the top level's own kept answer **(chosen)** | Every file Git reads at the top level, its config among them, ends the kept answer; no rule of Git's config written twice. | Until the session's placement holds the top level, lookups on the thread ask Git for the folder. | Nothing a person had at `main`. |
| The registry's stamp alone, with the top level owned | One Git fewer where the top level was never placed. | The stamp reads lstats of `.git` and `HEAD` only. | A `core.worktree` elsewhere, `core.bare`, or `git init` through a `.git` link between leaves the old top level named. |
| A map in each resolver | Fewer Gits within one request. | Each request and start watch asks again; nothing ends an answer inside it. | A folder made a repository during a request keeps its old answer there. |

**Evidence.** Mutants of each deciding line fail a case, on Linux x64 and Windows 11; the registry's rule alone, as the issue's first patch had it, fails four cases, two of them cases `main` already has.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing has to merge first: it stands on `main` 402d2e38df. The fix for #1207, not open yet, changes the same file; one comment conflicts, the second to land keeps both sentences.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 1 smaller gap, 1 limit that stays</summary>

1. **macOS** never ran.
2. **A folder below a `.git` Git passes over** asks Git at every lookup, as on `main`.
3. **A top level whose own files changed** costs the next placement below it off the thread two Gits: the top level's, then the folder's.

**Smaller gaps**

- **Lookup variables and another account's checkout** ask Git at every lookup, as on `main`.

**Limits that stay**

- A process that looks the folder up once and ends, such as the CLI, keeps nothing between runs, as on `main`.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the cases, the mutants, the runs through a real daemon at `main` and here, and the cost of a lookup.

**Sources.** The branch at 36a3ce8edd and its diff against `main` 402d2e38df, read on 28 November 2026; runs on a Linux x64 machine and a Windows 11 machine.

</details>
