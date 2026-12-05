# Scrub: a secret under any key its store does not keep goes

For [pull request #1447](https://github.com/neralabs/rerail/pull/1447), head f4bd015828. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May findings, ledger lines and held steers be written by their writers and `rerail scrub` alike, every string scrubbed but what the store keeps?**

**We recommend:** approve it: a secret under a key no list named goes, the writers and the scrub share one form per store, and what identifies a finding, a conversation rule and a preimage's digest stay.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 466 lines in 11 files: 0 ship, 249 run in every test run, 217 are tests and text | Person approves. A raw-text check in src/cli/, a high-risk path. | Nothing. No CI run at this head yet. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A stored violation | Findings scrubbed _(docs)_ | A renamed key kept it _(#1285's runs)_ | Closes the gap. |
| Ledgers, held steers | Ledgers scrubbed _(docs)_ | A changed key kept it _(#1289's runs)_ | Closes the gap. |

Found on 1 December 2026: the built CLI, a real daemon and the Claude Code hook, one key changed, on Linux x64 and Windows 11.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A stored violation | `docs/reference.md`: the scrub covers "audit findings (message, captured variables, fix text)". | `storedViolations` scrubbed three keys by name and passed every other key on as it was. |
| Ledgers, held steers | `docs/threat-model.md`: the scrub redacts "every recorded checkout's ledgers and held steers". | The writers and the scrub each kept a list of fields to scrub, and the scrub's schema dropped keys it did not know. |

</details>

## 3. Where to look

1. **Read first**, 3 min: `runtime.ts`: `ledgerLineForDisk`, `appendLedgerEntry`. Does every ledger append go through the function the scrub calls, keeping only a rule and a preimage's text?
2. 4 min: `hook-adapter.ts`, `owed-ledger.ts`, `secret-scrub.ts`, `audit-store.ts`, `scrub-cli.ts`.

**Then skim**, 1 min: The reference's lines on what the scrub covers, and the release note.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. One form, low risk: the first five checks hold. CI at this head holds with a limit for every change.">

One change, low risk.

<details><summary>Each half mark's limit</summary>

| Change | Check | It holds with this limit |
|---|---|---|
| One form | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. |

</details>

## 5. The changes

**One form per store**, low risk: Writers and `rerail scrub` write one form: every string scrubbed but what the store keeps.

<details><summary><b>6. The decisions</b></summary>

**What holds a writer and the scrub to the same form?**

**We chose** One function per store, which every writer and `rerail scrub` call. **Would change our mind:** The code owners choosing a type for every stored field in #1421.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| One function per store **(chosen)** | The writers and the scrub write the same bytes; a field nobody named is scrubbed. | A writer added later must call it; a case drives each writer today. | Nothing a reader sees. |
| Widen the scrub's list alone | The renamed keys the issues show. | Two lists kept apart by hand. | A rule's title in a steer stays as written. |
| A type only that function makes | A new writer that skips it does not compile. | A typed seam for every write of these files. | Nothing, but it is #1421's second step. |

**Evidence.** Over `main`'s source, the writer cases find a rule's title written as given; at this head every writer's file is what `rerail scrub` leaves.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing merges first: it holds today's `main` 328864acf9; one draft conflicts on an import line, the rest merge cleanly with its files. #1292 and #1293 are other defects in the same scrubs and stay their own changes; the rest of #1421's design stays for later.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified</summary>

1. **A key renamed to an identity name** of a violation keeps its secret, as the issue's note said.
2. **A file path holding a secret** is redacted in a ledger line: after a restart, an open call of that file is not checked again, and its owed steer counts as stale.
3. **macOS** never ran.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "How you tested it" holds the reds, the mutants, the differential, the importers and the repeats; "Decisions" holds the options.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | The three changed test files over `main` 328864acf9's source | 120 passed, 8 failed (the new cases). |
| Linux x64 | The same files and `steer-strategy.test.ts` at this head | 151 passed. |
| Linux x64 | Thirteen mutants, each alone | Twelve fail a case; the preimage read twice fails none, as designed. |
| Linux x64 | Main's record scrubs against the head's, 576 texts at 32 places | No span main redacted is kept. |
| Windows 11 | The three changed test files at the head, and over `main`'s source | 125 passed; over main, 8 failed (the new cases). |
| Windows 11 | Each changed test file beside its shard neighbours, 30 rounds | 30 of 30 for each changed file. |

**Sources.** The branch at f4bd015828 and its diff against `main` 328864acf9, read on 4 December 2026. The description for the runs.

</details>
