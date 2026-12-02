# Scrub: a password in escaped quotes is redacted in the session ledger

For [pull request #1362](https://github.com/neralabs/rerail/pull/1362), head d42aa3d484. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May the keyed rule read a value in escaped quotes (`PGPASSWORD=\"...\"`) as it reads one in plain quotes, so JSON text loses it?**

**We recommend:** approve it: one more branch of one expression, which reads each value in one pass, and the password goes from the session ledger, stored events and `daemon.log`.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 74 lines in 5 files: 32 ship, 42 are tests and text | Fast. No high-risk path: the automated reviewer can approve. | Nothing. No CI run at this head yet. | 4 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| The keyed quoted branch | Keyed values redacted everywhere _(docs)_ | Escaped quotes kept the value _(the issue's runs)_ | Closes the gap. |

Found on 1 December 2026: a Claude Code Bash call through the built hook and a real daemon, on Linux x64 and Windows 11.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| The keyed quoted branch | `docs/threat-model.md` T6: the scrubber covers "ledger entries" and redacts "Assigned values to a secret-like key". `docs/privacy.md`: "Redaction covers stored events, session ledgers, findings and `daemon.log`". | `KEYED`'s double-quoted branch refuses a backslash, so after `=` only the bare branch matched, taking the backslash alone, too short to redact. |

</details>

## 3. Where to look

1. **Read first**, 4 min: `secret-scrub.ts`: `KEYED` and `keyedReplacer`. Does the new branch start only on the literal `\"`, read 512 characters at most, once, as a plain run matches?
2. 1 min: `scrub-cli.ts`: the comment on `scrubbedUnreadList`.

**Then skim**, 1 min: The two cases: one at the scrubber, one through `rerail scrub` over a ledger, an event and `daemon.log`.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Escaped quotes, low risk: the first five checks hold. CI at this head holds with a limit for every change.">

One change, low risk.

<details><summary>Each half mark's limit</summary>

| Change | Check | It holds with this limit |
|---|---|---|
| Escaped quotes | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. |

</details>

## 5. The changes

**The keyed rule reads escaped quotes**, low risk: A Bash call's `PGPASSWORD="..."` is redacted in the session ledger, as it already was in `rerail.sqlite`.

<details><summary><b>6. The decisions</b></summary>

**How should the scrubber reach a value inside JSON text?**

**We chose** A branch of the keyed rule for a value in escaped quotes. **Would change our mind:** A text format whose escapes are not `\"`.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| A branch of the keyed rule **(chosen)** | Every text the scrubber reads: a ledger sample, a JSON file in a tool's input, a log line ending in JSON. | One alternative and one group in one expression; linear. | Nothing it redacted before. |
| Parse each text that is JSON and walk it | Every form a value can take inside JSON. | A parse of every sample and log line. | Misses text that is JSON only in part, and rewrites the text's form. |

**Evidence.** The two new cases fail over `main`'s source on both systems and pass here; `main`'s linear-time case holds over the new units, and a read-ahead mutant fails it.

**How should the escaped branch read its value?**

**We chose** In one pass: a look-ahead takes the run and the group reads it again, so `main`'s backtrack count holds. **Would change our mind:** A value class that takes a backslash, where a shorter run could end at the escaped quote.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| A look-ahead that takes the run, read again by its group **(chosen)** | The same matches and group as a plain run, with no backtrack into the value. | A look-ahead and a back-reference in one alternative. | Nothing: a shorter run is always followed by a value character, never by `\"`. |
| A plain run of 1 to 512 characters | The same matches, in the form of the other quoted branches. | Up to 512 backtracks at each start when no `\"` follows. | `main`'s count of 256 backtracks a search, on `token=\"` with 600 characters. |
| Let `main`'s case allow 512 backtracks a search | The plain run, unchanged. | A looser bound for every expression the case counts. | A bound `main`'s plain-quoted branches already meet, loosened to fit one branch. |

**Evidence.** At this head both test files pass on Windows 11 (83 passed, 1 skipped); with the plain run in its place the `token=\"` unit fails that count (1 of 58 failed).

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing has to merge first: it holds today's `main` fa99865d40, with #1332, #1335 and #1337 merged in. No open pull request changes its files; our fix for #1296, not open yet, adds a case beside its own.

</details>

<details><summary><b>8. What is not covered</b>: 4 not verified</summary>

1. **A value holding a backslash** stays as at `main`, as the plain double-quoted branch leaves one.
2. **Text escaped twice** stays as at `main`.
3. **A repeated key, escaped quotes** #1335's check now reads it in a row's text; no case holds that form.
4. **macOS** never ran.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "How you tested it" holds the reds, the mutants, the importers and the repeats; "Decisions" holds the options.

| Where | What ran | Result |
|---|---|---|
| Both | The two changed test files at this head, and the 65 importers over `main` fa99865d40's source | At this head: Windows 11 83 passed, 1 skipped; Linux x64 84 passed. Over `main`'s source only the two new cases failed, on both. |
| Both | `main`'s backtrack-counting case with this change's two units, at this head | Both units and `main`'s END-line unit pass on both systems. |
| Both | Five mutants of `secret-scrub.ts`: two at this head, three at fea9872fed | 21 and 1 cases failed at this head, 2, 1 and 2 at fea9872fed, on each system. |
| Both | 30 rounds of both files beside their CI shard neighbours, at this head | Each file 30 of 30 on both systems. |
| Both | The 65 importers at this head | None failed: Windows 11 1,777 passed, 18 skipped; Linux x64 1,764 passed, 31 skipped. |

**Sources.** The branch at f4e132d639 and its diff against `main` fa99865d40, read on 2 December 2026. The description for the runs.

</details>
