# A clone whose id file cannot be read is named, not stopped

For [pull request #1229](https://github.com/neralabs/rerail/pull/1229), head e89ee44147. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Can this land: a clone whose id file Rerail refuses reads as the checkout recorded at its path, the file named, not as stopped?**

**We recommend:** yes: the clone's rules stay checked in its open sessions, status and the dashboard name the file, why and the recorded id, and new sessions and `rerail start` record nothing until the file holds it.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 653 lines in 16 files: 261 ship, 392 are tests and text | Automated. No high-risk path in `REVIEW.md`; the reviewer may approve. | Nothing. No CI run at this head yet: not sent. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A. Refused read as none | No id file: a removed clone's row _(commit message)_ | A refused file read as no file _(CLI runs, #1228)_ | Closes the gap. |
| B. The remote sink's key | The remote, else the id _(code)_ | A refused file: not seen _(a case)_ | Closes the gap. |

Found on 29 November 2026 through the built CLI, a real daemon and the built hook on Linux x64 and Windows 11.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A. Refused read as none | #1164's commit 6824b5aaf1; `readCloneIdAt` in `src/engine/catalog/repository-identity.ts` at 730f4ce761 returned undefined for every refusal, the value of no file. | `readCloneIdAt` caught every refusal of the file and returned undefined, so `isOwnRow` read the recorded row as a removed clone's. |
| B. The remote sink's key | `repositoryKeyOf` in `src/engine/catalog/repository-identity.ts` at 730f4ce761: the remote's key, else `clone:<id>`. | `readCloneId` reads a refused file as no id, which `repositoryKeyAt` takes for a clone never recorded. |

</details>

## 3. Where to look

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, A refused id file is named, low risk, 256 lines; B, A remote still names it, low risk, 5 lines. Read first: repository-identity.ts, repository-registry.ts, remote-cli.ts. To skim: 385 lines of tests and 7 lines of one paragraph in `docs/rule-scoping.md` and the release note..">

1. **Read first**, 6 min: `repository-identity.ts`: `readCloneIdAt`, `refusal`, `holdsCloneId`, `readCloneId`, `idRefusedNotice`. Can a refused file ever give an id, or a writer write over it?
2. **Read first**, 4 min: `repository-registry.ts`: `isOwnRow`, `lookupAt`, `ownRowAt`, `withRefusal`, `stillPlaces`. Is the recorded row taken only for a refusal, and its id carried only where it decided?
3. **Read first**, 2 min: `remote-cli.ts`: `repositoryKeyAt`. Does a remote still name the repository, and a refused file give its words without one?
4. 4 min: `repository-start.ts`, `repository-model.ts`, `repository-setup.ts`, `cli.ts`, `repository-contracts.ts`, `repository-operations.ts`, `topbar.js`.

**Then skim**, 5 min: One case per state of the file at each seam: the read, the lookups and start checks, the writers, `rerail start`, the dashboard and status.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, refused named, low risk: independent review does not hold yet. B, remote key, low risk: Windows 11: no new failure does not hold yet. CI at this head holds with a limit for every change.">

Two changes, low risk: a mistake in A would read a damaged clone as the checkout recorded at its path, as `main` before #1164 did. Start at `readCloneIdAt`.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| A. refused named | independent review | No independent review of this head yet. |
| B. remote key | Windows 11: no new failure | No independent review of this head yet. |
| A and B | CI at this head | No CI run at this head on GitHub yet: it is not sent. The commit hook's lint and type-check pass. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. A refused id file is named**, low risk. An emptied id file left a clone unchecked and called stopped; here its rules run and status says why.

- **Problem:** With no Git remote, a clone whose id file was emptied, cut short, given a second line, unreadable, a folder or a link read as never started: its rules went unchecked and `rerail start` offered a new repository.
- **Who meets it:** Anyone whose clone's `.git/rerail-repository-id` is damaged or not theirs to read, in a clone Rerail runs in; with an `origin` remote the open session's edits went unchecked.
- **What it does:** A refused file reads apart from no file: every lookup takes the checkout recorded at the path, its rules go on being checked, a session started there records nothing, and status and the dashboard name the file, why and the recorded id. `readCloneId` keeps 0.2.2's answer.
- **Risk:** Low: a mistake would read a damaged clone as the checkout recorded at its path, which `main` before #1164 did.
- **Check:** `readCloneIdAt` and `refusal`: can a refused file give an id? `isOwnRow` and `lookupAt`: is the recorded row taken only for a refusal, and its id carried only where that row decided?
- **Picture:** In a clone with no remote whose id file was emptied, status named the file in 0 of 5 runs at main and 5 of 5 here, and the open session's next edit was checked in 0 of 5 at main and 5 of 5 here.
- **Method:** Cases at each seam for each state of the file, mutants of each deciding line, and the issue's states through the built CLI, a real daemon and the built hook, 5 runs a side, on Linux x64 and Windows 11.

**B. A remote still names it**, low risk. `rerail remote exclude` keys a clone whose id file is refused by its remote, and says why without one.

- **Problem:** With no Git remote, `main` says it has not seen the repository where the clone's id file is refused; reading that file's words first would have stopped the command in a clone with a remote too.
- **Who meets it:** People trying the remote sink, an internal-testing feature, in a clone whose id file is refused and whose path holds no recorded checkout.
- **What it does:** `repositoryKeyAt` reads the id through `readCloneIdOrThrow` where the clone has no Git remote, so the refusal's words come out, and through `readCloneId` where it has one, which keys it by the remote as on `main`.
- **Risk:** Low: one command of an internal-testing feature, answering as `main` does where a remote names the repository.
- **Check:** `repositoryKeyAt` in `src/cli/remote-cli.ts`: one line chooses the reader by whether a remote is there.
- **Picture:** With a Git remote, rerail remote exclude keys a clone whose id file is refused by the remote at main and here; with none, main gives no reason and this change gives the refusal's words.
- **Method:** One case in `test/cli/remote-cli.test.ts`, 30 rounds on Linux x64 and on Windows 11; a mutant of each side on Linux x64.

</details>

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

Nothing has to merge first: `main` 9b91ea0d97 is merged in, and `status-cli.test.ts` keeps #1187's cases beside this change's. Every open pull request merges cleanly with it, in any order. The fix for #1207, not open yet, meets it in one import line.

This change stands on main 9b91ea0d97, merged in, which holds #1164 and #1187. Git merges it with main and with every open pull request, #1260 among them, which shares two of its files; the #1207 fix, not open yet, meets it in one import line and in two files where it meets main too.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 3 smaller gaps, 1 limit that stays</summary>

1. **macOS** never ran.
2. **A new session in a refused clone** is not checked: its start fails with the file's words in the hook failure log.
3. **An id cut very short** (under the 4 characters of `git:`, or within a UUID's first group and its dash) still reads as an id.

**Smaller gaps**

- **A file another account owns** was stood in for by mode 000 on Linux; Windows ran no unreadable state.
- **A checkout recorded under a cut id** is named with that id, which the file is refused with again.
- **A hand-written file with no final newline** holding text a made id would complete, such as `git:42`, is refused as cut short; `main` read it.

**Limits that stay**

- Which tools or events leave an id file in these states on a real machine is not known.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the cases, the mutants and the runs through a real daemon at `main` and here.

**Sources.** The branch at e89ee44147 and its diff against `main` 9b91ea0d97, read on 1 December 2026; runs on Linux x64 machines and Windows 11 machines.

</details>
