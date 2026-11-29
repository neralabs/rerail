# A clone whose id file cannot be read is named, not stopped

For [pull request #1229](https://github.com/neralabs/rerail/pull/1229), head 4dca2d3e96. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should a clone whose id file Rerail refuses read as the checkout recorded at its path, the file named, rather than as stopped?**

**We recommend:** approve it: the clone's rules stay checked in the sessions open there, status and the dashboard name the file and why, and nothing new is recorded until the file holds its id.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 494 lines in 14 files: 207 ship, 287 are tests and text | Automated. No high-risk path in `REVIEW.md`; the reviewer may approve. | Nothing. No CI run at this head yet: not pushed. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Refused read as none | No id file: a removed clone's row _(commit message)_ | A refused file read as no file _(CLI runs, #1228)_ | Closes the gap. |

Found on 29 November 2026 through the built CLI, a real daemon and the built hook on Linux x64 and Windows 11.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Refused read as none | #1164's commit 6824b5aaf1; `readCloneIdAt` in `src/engine/catalog/repository-identity.ts` at 4b6c5567ea returned undefined for every refusal, the value of no file. | `readCloneIdAt` caught every refusal of the file and returned undefined, so `isOwnRow` read the recorded row as a removed clone's. |

</details>

## 3. Where to look

1. **Read first**, 6 min: `repository-identity.ts`: `readCloneIdAt`, `refusal`, `isCloneId`, `idOrThrow`. Can a refused file ever give an id, or a writer write over it?
2. 6 min: repository-registry.ts, repository-start.ts, repository-model.ts, repository-setup.ts, cli.ts, repository-contracts.ts, repository-operations.ts, topbar.js.

**Then skim**, 5 min: One case per state of the file at each seam: the read, the lookups and start checks, the writers, `rerail start`, the dashboard and status.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. refused named, low risk: independent review does not hold yet. CI at this head holds with a limit for every change.">

One change, low risk: a mistake would read a damaged clone as the checkout recorded at its path, which `main` before #1164 did. Start at `readCloneIdAt`.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| refused named | independent review | No independent review of this head yet. |
| refused named | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. The commit hook's lint and type-check pass. |

</details>

## 5. The changes

**A refused id file is named**, low risk: An emptied id file left a clone unchecked and called stopped; here its rules run and status says why.

<details><summary><b>6. The decisions</b></summary>

**What does a lookup take when the id file is refused?**

**We chose** the checkout recorded at that path, as 0.2.2's code does, with the file and why named wherever the person looks. **Would change our mind:** A refused file that should not be trusted to name the recorded checkout.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| The recorded checkout, the file named **(chosen)** | The clone's rules stay checked in the sessions open there; status, the dashboard and `rerail start` say why. | A session started there fails with the same words until the file is fixed. | Nothing a person had at `main`. |
| Read as stopped there, the file named | No lookup trusts a row the file cannot confirm. | No rule runs there until the file is fixed. | The open session's checks, which 0.2.2's code keeps. |

**Evidence.** Mutants of each deciding line fail a case on Linux x64; the issue's states through a real daemon at `main` and here on Linux x64 and Windows 11.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing has to merge first: it stands on `main` 4b6c5567ea. #1187 conflicts in `status-cli.test.ts`, both adding cases; the second to land keeps both. The fix for #1207, not open yet, conflicts in one import line.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 1 smaller gap, 1 limit that stays</summary>

1. **macOS** never ran.
2. **A new session in a refused clone** is not checked: its start fails with the file's words in the hook failure log.
3. **An id cut very short** (under 4 characters of `git:`, or within a UUID's first group) still reads as an id.

**Smaller gaps**

- **A file another account owns** was stood in for by mode 000 on Linux; Windows ran no unreadable state.

**Limits that stay**

- Which tools or events leave an id file in these states on a real machine is not known.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the cases, the mutants and the runs through a real daemon at `main` and here.

**Sources.** The branch at 4dca2d3e96 and its diff against `main` 4b6c5567ea, read on 29 November 2026; runs on a Linux x64 machine and a Windows 11 machine.

</details>
