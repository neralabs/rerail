# A feedback reason is scrubbed

For [pull request #1366](https://github.com/neralabs/rerail/pull/1366), head 2f27f3921c. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Can this merge as the fix of #1306?**

**We recommend:** yes: `rerail feedback` stores a reason with the secrets it holds redacted, and `rerail scrub` redacts the reasons earlier versions stored and counts them.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 144 lines in 8 files: 55 ship, 89 are tests and text | Low risk. No high-risk path; the automated reviewer and CI decide. | Nothing. It works alone on today's main, which it has merged. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Key stays in reason | Known secrets kept off disk _(docs)_ | A reason keeps its key _(CLI runs, #1306)_ | Closes the gap. |
| BLOB audit error fails | Stored secrets redacted by scrub _(docs)_ | A BLOB error makes scrub exit 1 _(the audit errors' case)_ | Closes the gap. |

Found on 1 December 2026 through the built CLI, a real daemon and the Claude Code hook on Linux x64.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Key stays in reason | `docs/privacy.md`, "Secrets"; `docs/reference.md`, "What each command touches". `record` in `src/cli/feedback-cli.ts` inserted the reason as given; `scrubDatabase` in `src/cli/scrub-cli.ts` rewrote events, audits, audit errors and work-link URLs only. | `rerail feedback` stored the line without `scrubSecrets`, and `rerail scrub` had no pass over `steer_feedback`. |
| BLOB audit error fails | `docs/reference.md`, "What each command touches". At `main`, `scrubDatabase` in `src/cli/scrub-cli.ts` read `repository_audits.error` and `audit_requests.error` as stored and passed each to `scrubSecrets`. | Read as stored, a BLOB reached `scrubSecrets` as bytes, which threw when it held a key; `rerail scrub` then named the database as not scrubbed and exited 1. |

</details>

## 3. Where to look

1. **Read first**, 3 min: `scrub-cli.ts`: `scrubTextColumn`, `scrubDatabase`, `printDatabaseReport`. Are the error columns read as text, the work-link URLs as before, and the reasons before the file is erased?
2. 1 min: `feedback-cli.ts`: `oneLine`.

**Then skim**, 2 min: 3 cases: a new note stored redacted; stored ones, one a BLOB, redacted by scrub, counted, erased; BLOB audit errors redacted, scrub exits 0.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. reasons, low risk: independent review does not hold yet, rules scan: nothing new holds with a limit. CI at this head holds with a limit for every change.">

One change, low risk: a text only people read is redacted, and so is a BLOB audit error. Start at `scrubDatabase`.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| reasons | independent review | No independent review of this head yet. |
| reasons | rules scan: nothing new | The reviewer's rules built from `main` 6010a3f8c1 over the diff: no new finding; every added or edited function at 4 or less. The published Rerail cannot load `main`'s rule pack. |
| reasons | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. The commit hook's lint and type-check pass. |

</details>

## 5. The changes

**Scrub feedback reasons**, low risk: A quoted key stayed after two scrubs, 5 of 5 runs; now it is redacted when stored.

<details><summary><b>6. The decisions</b></summary>

**Where is the reason scrubbed?**

**We chose** at the write, and by `rerail scrub` for reasons earlier versions stored. **Would change our mind:** A maintainer's word that a reason must reach the person as the agent wrote it.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| At the write and by scrub **(chosen)** | No key on disk, in the list, History or `sessions_get`. | The person reads a redaction where the key was. | Nothing: no code matches on a reason. |
| At the readers only | The pasted list holds no key. | The key stays in `rerail.sqlite`. | The privacy page's word for the database. |
| Refuse a reason with a secret | No key stored. | The agent's note is lost unless it writes another. | The note's one-step command. |

**Evidence.** The `rerail feedback` case stores a line quoting a token and reads it back redacted; a mutant that stores the line as given fails it.

</details>

<details><summary><b>7. How it fits</b></summary>

It works alone on today's `main`, which it has merged: #1275 and #1337 added fields to the same report, and the merge keeps all. #1337's `scrubWorkLinks` stays as merged; it and `scrubTextColumn` repeat one sequence; writing it once is left for its own change. #1295 and #1304 merge cleanly.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 1 limit that stays</summary>

1. **A secret in an unknown format** stays in a reason, as in the other writes T6 lists.
2. **A copy of `rerail.sqlite`** other than the pre-update copy is not scrubbed, as at `main`.
3. **macOS** never ran.

**Limits that stay**

- The person reads `[redacted:<kind>:<6 hex>]` where the agent quoted a key.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs over `main`'s source and at the head, and the issue's runs.

**Sources.** The branch at 2d667b8880: the fix d316971e72, Git's merges of `main` fa99865d40 and 6010a3f8c1, and the commits between, read on 2 December 2026; runs on Linux x64 and Windows 11 machines at that head and at the fix.

</details>
