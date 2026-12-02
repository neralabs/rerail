# A value stored as another type no longer stops `rerail scrub`

For [pull request #1385](https://github.com/neralabs/rerail/pull/1385), head 971b5060e0. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should `rerail scrub` read a value stored as another type as its column's type, and report a checkout whose session files fail as left?**

**We recommend:** yes: a value already of its column's type takes the path it took at `main`, and each of the three values that stopped the scrub has a case that fails without its cast.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 139 lines in 3 files: 30 ship, 109 are tests and text | Automated. No high-risk path in `REVIEW.md`; the reviewer may approve. | Nothing. No CI run at this head yet: not pushed. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A path stops scrub | A failing step costs itself _(docs)_ | One path stops the scrub _(CLI runs, #1281)_ | Closes the gap. |
| A text stops scrub | A run again finishes _(docs)_ | One text stops the scrub _(CLI runs, #1281)_ | Closes the gap. |

Found on 30 November 2026 through the built CLI, a real daemon and the Claude Code hook on Linux x64.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A path stops scrub | `docs/threat-model.md` on `rerail scrub` at `main` 697212f6bc: a failing step is reported, the rest still run, and the command exits 1. | `scrubRecordingDatabase` read `checkout_path` as stored, so better-sqlite3 gave a `Buffer`, and `recordsFolder` passed it to `resolve()`, which threw out of `runScrubCommand`, before the ledgers, held steers and `daemon.log`. |
| A text stops scrub | `docs/reference.md` on `rerail scrub` at `main` 697212f6bc: a failing step is reported, the rest run, and a run again finishes the scrub. | `scrubDatabase` read `payload_json` as stored and handed a `Buffer` to `scrubSecrets`, whose `.replace` failed; `payload_v8` stored as a text reached `deserialize`, which failed the same way. `main` reads the audit errors as text since #1366. |

</details>

## 3. Where to look

1. **Read first**, 4 min: `scrub-cli.ts`: `scrubDatabase`, `scrubRecordingDatabase`, `scrubSessionFiles`. Can a value already of its column's type come back otherwise than at `main`, or a write miss its row?

**Then skim**, 3 min: Four cases: three store a value as the other type with SQL and check the scrub's result; one makes a checkout's listing fail.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. value&#x27;s type, low risk: independent review does not hold yet, rules scan: nothing new holds with a limit, Windows 11: no new failure holds with a limit. CI at this head holds with a limit for every change.">

One change, low risk: a value of its column's type reads as at `main`. Start at `scrubDatabase`'s selects.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| value's type | independent review | No independent review of this head yet. |
| value's type | rules scan: nothing new | The reviewer's rules built from `main` 697212f6bc over the diff: no new finding; `scrubSessionFiles` 5, every other edited function 4 or less. The published Rerail could not load the rule pack. |
| value's type | Windows 11: no new failure | Four mutants, each failing its own case on both systems at e76c370a9e, whose lines this head keeps. 30 rounds beside the shard neighbours at this head: Windows 11 30 of 30; Linux x64 30 of 30, after a series of 29 whose one failure was `main`'s own case, its random password under the scrubber's entropy floor. |
| value's type | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. The commit hook's lint and type-check pass. |

</details>

## 5. The changes

**Scrub reads each value's type**, low risk: A checkout path stored as a BLOB made `rerail scrub` exit 1 in 10 of 10 runs; now none.

<details><summary><b>6. The decisions</b></summary>

**Where is a damaged value turned back into its column's type?**

**We chose** a `CAST` in each select that hands a value to a string function or `deserialize`, as `scrubTextColumn` does. **Would change our mind:** A reader in the scrub that hands another column's text to a string function, which then needs the same `CAST`.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| `CAST` in the selects that need it **(chosen)** | Every damaged value of these kinds scrubbed; one word per value, in the read the scrub already makes. | A later reader of another column takes the same `CAST`. | Nothing: a value of its column's type comes back unchanged. |
| Turn a `Buffer` into a string after each read | The same outcome. | A check per value in three places, and a type that claims a string while a `Buffer` can arrive. | Nothing. |
| Cast the keys too | Nothing more: a key goes only back to its own write. | A key cast to text no longer matches a key stored as a BLOB. | The write misses its row while the scrub counts it scrubbed. |
| Only catch the throw and report the step | The scrub goes on. | The damaged value is never read. | Its secret stays on every run. |

**Evidence.** The issue's runs at `main` 9b91ea0d97 and at e76c370a9e, 5 of 5 per form on Linux x64 and Windows 11: each damaged form exits 0 with the token gone at the change. A session id, a result page and an error row's key stored as a BLOB exit 0 at `main` already.

</details>

<details><summary><b>7. How it fits</b></summary>

It stands alone on `main` 697212f6bc: it needs nothing, and nothing needs it. #1362 and #1359, open, change the same files; Git merges this change with each with no Git merge conflict, in either order.

**Work on the same files.** #1366 (merged) reads the audit errors as text through `scrubTextColumn`; the merge keeps it and drops this change's own select for them. #1275 (merged) reads the findings; this change leaves them to it. #1362 changes the scrubber and a comment in `scrub-cli.ts`; #1359 adds a case to the test file. Neither edits a function this change edits; the merged test files pass.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified</summary>

1. **macOS** never ran.
2. **Linux x64 30 rounds on GitHub's runner** not run yet; 30 rounds ran on a Linux x64 lab machine.
3. **A value whose type became a number** which shifts the rest of its record, is read as SQLite gives it.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs over the base's source and at the head, and the issue's runs.

**Sources.** The branch at 29da29314b, Git's merge of `main` 697212f6bc into the change, and its diff, read on 2 December 2026; runs on Linux x64 and Windows 11 machines at that head, and the mutants and the issue's runs at e76c370a9e.

</details>
