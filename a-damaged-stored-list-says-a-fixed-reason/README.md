# Storage: a damaged stored list or setting is named without its text

For [pull request #1408](https://github.com/neralabs/rerail/pull/1408), head 0e0a4a939a. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May every line that names a stored row whose text does not parse give the fixed reason `it is no JSON`, never the parser's message?**

**We recommend:** approve it: the parser's message copied the stored characters beside the damage into `daemon.log` and the support bundle, and each line still names the row and column to mend.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 172 lines in 10 files: 37 ship, 135 are tests and text | Person. Touches `src/engine/storage/`, a high-risk path: a maintainer approves. | Nothing. No CI run at this head yet. | 4 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Lines naming damaged rows | Name the row, keep secrets out _(docs)_ | The line quoted stored characters _(the issue's runs)_ | Closes the gap. |

Found on 1 December 2026: the built CLI, a real daemon and a damaged byte in `rerail.sqlite`, on Linux x64 and Windows 11.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Lines naming damaged rows | `docs/threat-model.md` T6: the scrubber covers "stored findings and audit errors, and Rerail's `daemon.log` lines". `docs/reference.md`, `audit_settings_get`: "`daemon.log` names the checkout once". | `storedValue` (`src/engine/storage/stored-list.ts`) returned the `SyntaxError`'s message, which V8 writes with the 10 characters before the bad byte and the 10 from it; `storedObject` did the same. |

</details>

## 3. Where to look

1. **Read first**, 3 min: `stored-list.ts`: `storedValue`. Does every reader of a stored list, through `storedArray`, `storedList` or `storedItems`, now get the fixed reason?
2. 2 min: `rule-quarantine.ts`, `audit-control.ts` and `scrub-cli.ts`: the callers that print the reason.

**Then skim**, 3 min: Each case damages the quote before a stored value, the byte the issue changed, and checks the whole line.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Fixed reason, low risk: the first five checks hold. CI at this head holds with a limit for every change.">

One change, low risk, on a high-risk path.

<details><summary>Each half mark's limit</summary>

| Change | Check | It holds with this limit |
|---|---|---|
| Fixed reason | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. |

</details>

## 5. The changes

**A fixed reason, never stored text**, low risk: A damaged list's line in `daemon.log` reads `(it is no JSON)` where it quoted 9 characters of a stored token.

<details><summary><b>6. The decisions</b></summary>

**Where should a stored text that does not parse get its reason?**

**We chose** A fixed reason in `storedValue`, which `storedObject` reads through, so every line gets it. **Would change our mind:** A reader that needs where the parse stopped, which would need a parser of our own.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| A fixed reason where the text is parsed **(chosen)** | Every line that names a stored row, `rerail scrub`'s included, from two functions. | The line no longer gives the parser's position where it had one. | Nothing a reader parses: no document or script quotes the message. |
| Drop the reason from each line | Lines with no stored text. | A change in each of seven lines. | The words that tell a text that is no JSON from one that parses to another value. |
| Keep the message and scrub the line | The parser's words. | A scrub of each line. | A piece of a token: no rule matches 9 of its 40 characters. |

**Evidence.** The new cases fail over `main`'s source with the stored characters in each line, and pass here; a mutant that puts the message back fails 14 cases.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing merges first: `main` d50e35182e merges with this head with no Git merge conflict, and so does #1327, in either order.

</details>

<details><summary><b>8. What is not covered</b>: 4 not verified</summary>

1. **Lines written earlier** stay in `daemon.log` with their quote until the file is deleted, as the release note says; this change stops new ones.
2. **Files a person keeps** a rule draft or a coding agent's `settings.json` still shows that person the parser's message.
3. **The `damage` helper** gets no guard for a text with no `:"`; each text it damages holds one.
4. **macOS** never ran.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "How you tested it" holds the reds, the mutants, the importers and the repeats; "Decisions" holds the options.

| Where | What ran | Result |
|---|---|---|
| Windows 11 | The changed test files and `scrub-cli.test.ts` over `main` 90edcd850d's source, and at 104c3a5b50 | Over `main`'s source 147 passed, 14 failed, 1 skipped; at 104c3a5b50 161 passed, 1 skipped. Linux x64: 148 passed, 14 failed; at 104c3a5b50 162 passed. |
| Windows 11 | Three mutants at 104c3a5b50 | `storedValue` 14 failed, `storedObject` 2, the settings line 2; on Linux x64 the same. |
| Both | 30 rounds of each changed file, at this head | Windows 11: 30 of 30 beside its CI shard neighbours, 276 passed and 4 skipped a round. Linux x64: 30 of 30 beside them, 347 passed a round. The support bundle case's file 30 of 30 again at this head on each, beside its neighbours there. |
| Both | The importers at this head and at `main` c8b7680956 | Linux x64, all 465, and Windows 11, 351: no failure on either side but in six files that need packs' test data our machines lack, 8 cases `main` fails since 0.2.3 and, on Linux, one case of `main`'s that fails on that machine. |

**Sources.** The branch at 0e0a4a939a and its diff against `main` d50e35182e, read on 3 December 2026. The description for the runs.

</details>
