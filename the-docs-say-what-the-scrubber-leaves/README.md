# The threat model and privacy page say what the scrubber leaves

For [pull request #1323](https://github.com/neralabs/rerail/pull/1323), head 4facc28e4d. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Do the threat model and privacy page now say which writes the secret scrubber covers, and that a rule's own text is stored as written?**

**We recommend:** approve: the sentences now list what the code redacts, and at `main` a key written into a rule stayed after `rerail scrub` ran twice, in 5 of 5 runs for each of the two places.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 37 lines in 3 files: 0 ship, 37 are the tests it changes, 0 are other tests and text | Fast. Two documents, no code. | Nothing. No CI run on GitHub yet: not pushed. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Rules in your library | Every disk write scrubbed _(the threat model)_ | Library rules kept as written _(runs at main)_ | Closes the gap. |
| Rules added in-session | Session ledgers redacted _(the privacy page)_ | Session rule text kept _(runs at main)_ | Closes the gap. |

Found on 1 December 2026 on a Linux x64 machine, with the CLI built from `main`.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Rules in your library | `docs/threat-model.md` at 9b91ea0d97, T6 "Redaction" and the non-goal note; `docs/privacy.md`, "How redaction works". | `writeLibraryRule`, which `rerail rules add`, `rerail rules import` and `library_rules_upsert` store through, and `writtenRerailRule` call no scrubber, and `rerail scrub` rewrites events, findings and audit errors only. |
| Rules added in-session | `docs/privacy.md` at 9b91ea0d97, "How redaction works"; `docs/threat-model.md`, T6 "Redaction" ("ledger entries"). | `ledgerEntryForDisk` scrubs sample text and delivery content and withholds a pre-edit text holding a secret, never a `rule-mutation` line; only a program using the exported `RerailRuntime` with conversation rules on writes such a line. |

</details>

## 3. Where to look

1. **Read first**, 3 min: `threat-model.md`: T6 "Redaction" and "What remains". Does the list match what `ledgerEntryForDisk` and `scrub-cli.ts` redact?
2. 1 min: `privacy.md` and the `rerail scrub` line of `reference.md`.

**Then skim**, 1 min: Nothing else changes: no code, test or release note.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. redaction text, low risk: fails without the fix holds with a limit, independent review does not hold yet, Windows 11: no new failure holds with a limit. CI at this head holds with a limit for every change.">

One change, low risk: two documents; the product is as it was.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| redaction text | fails without the fix | No test reads the docs; the runs at `main` in the evidence part show the old sentences false. |
| redaction text | independent review | No independent review of this head yet. |
| redaction text | Windows 11: no new failure | Windows 11 not run: neither write path calls the scrubber, on any system. |
| redaction text | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. |

</details>

## 5. The changes

**The sentences name what is scrubbed**, low risk: At `main`, a key in a rule outlived two `rerail scrub` runs; the threat model said every write is scrubbed.

<details><summary><b>6. The decisions</b></summary>

**Should the documents change, or the code, so the two agree?**

**We chose** the documents: a rule's text is what it matches and steers with, so redacting it changes the rule. **Would change our mind:** A maintainer who wants rule text free of keys at rest, with a way to keep the rule working.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Say what is stored **(chosen)** | Sentences true of `main`; every rule works as written. | 37 lines of docs. | Nothing. |
| Scrub rule text when stored and in `rerail scrub` | No key left in a rule's text. | A code change with its own issue and tests. | A rule that forbids a key by its literal value would no longer look for the key. |

**Evidence.** At `main`, both stores kept the key after two scrubs, while the same key in `daemon.log` was redacted.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing has to merge first: three commits and two merges of `main`, the last c7a6039437, and nothing waits on it. #1275 changes other lines of `docs/reference.md` and merges cleanly; #1295 and #1304 conflict with `main` alone, not with these lines.

The pull request stands on main at c7a6039437, merged with no conflict; nothing else has to merge first, and nothing waits on it.

**The trial merges.** Git's trial merges of this head with `main` cf4f749a3d and #1275 have no Git merge conflict. #1295 and #1304 stop on conflicts each meets with `main` c7a6039437 alone, in other files and other lines of `docs/reference.md`; this change's lines merge cleanly with both. A fix for #1306, not yet opened, rewrites the same T6 sentence: the second to land keeps this change's list and adds "the reasons `rerail feedback` keeps".

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 1 limit that stays</summary>

1. **Windows 11 and macOS** not run: neither write path calls the scrubber, on any system.
2. **rerail rules import** stores through the same `writeLibraryRule`; read in the code, not run.

**Limits that stay**

- Two more stores call no scrubber and are not described here: `rerail feedback` reasons (#1306) and Merge Assist conflicts (#1318 for a file named like one that holds secrets).

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs at `main`.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | The CLI built from `main`: two rules holding a key added with `rerail rules add`, `rerail scrub` twice | 5 of 5 runs: 8 copies before and after; the `daemon.log` control redacted, 1 then 0. |
| Linux x64 | The CLI built from `main` and a real daemon: one rule added through `PUT /api/library-rules/{id}`, one through `library_rules_upsert`, `rerail scrub` twice | 5 of 5 runs: each rule's row held 4 copies before and 4 after; the `daemon.log` control 1 then 0. |
| Linux x64 | A conversation rule added through the exported `RerailRuntime`, `rerail scrub` twice | 5 of 5 in each of two runs: 2 copies left in its ledger line. |
| Linux x64 | The repository's pre-commit check at this head | Passed: `npm run check`, `check:ui-tokens`, `check:reference` and the release-note check. |

**Sources.** The branch at 1e26c3f3ff and its diff against `main` c7a6039437, read on 1 December 2026; runs on Linux x64 machines at `main` 9b91ea0d97 and d2d90539d6.

</details>
