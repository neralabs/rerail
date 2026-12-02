# A work link's URL is scrubbed

For [pull request #1337](https://github.com/neralabs/rerail/pull/1337), head e41ed3430d. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Can this merge as the fix of #1320?**

**We recommend:** yes: a work link's URL is stored with a password in it redacted, and `rerail scrub` redacts the URLs earlier versions stored and counts them.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 110 lines in 8 files: 39 ship, 71 are tests and text | Low risk. No high-risk path; the automated reviewer and CI decide. | Nothing. It merges with main and the open pull requests. | 4 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Password stays in link | Known secrets redacted _(docs)_ | A link keeps its password _(CLI runs, #1320)_ | Closes the gap. |

Found on 1 December 2026 through the built CLI, a real daemon and the Claude Code hook on Linux x64.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Password stays in link | `docs/privacy.md`, "Secrets"; `docs/reference.md`, "Reset, scrub and seed". `linkWork` in `src/runtime/session-store.ts` stored the URL as given; `scrubDatabase` in `src/cli/scrub-cli.ts` did not read `work_links`. | `linkWork` stored the URL without `scrubSecrets`, and `rerail scrub` had no pass over `work_links`. |

</details>

## 3. Where to look

1. **Read first**, 3 min: `scrub-cli.ts`: `scrubWorkLinks`, `scrubDatabase`, `printDatabaseReport`. Are the URLs rewritten before the file is erased, and each one read as text?
2. 1 min: `session-store.ts`: `linkWork`.

**Then skim**, 2 min: 2 cases: a link stored redacted, linked and linked again; stored ones redacted by scrub, counted, erased.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. URLs, low risk: independent review does not hold yet. CI at this head holds with a limit for every change.">

One change, low risk: a URL no code opens is redacted. Start at `scrubWorkLinks`.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| URLs | independent review | No independent review of this head yet. |
| URLs | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. The commit hook's lint and type-check pass. |

</details>

## 5. The changes

**Scrub work-link URLs**, low risk: A URL password stayed after two scrubs, 5 of 5 runs; now it is redacted when stored.

<details><summary><b>6. The decisions</b></summary>

**Which columns of a link are scrubbed?**

**We chose** the URL alone, at the write and by `rerail scrub`. **Would change our mind:** A secret found in a link's reference in use, which would need the key rule below.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| The URL (chosen) **(chosen)** | No URL password on disk or in `work_links_list`. | The person reads a redaction where the password was. | Nothing: no code opens a link's URL. |
| The URL and the reference | A secret in a reference goes too. | A rule for two stored links that become one key. | `rerail scrub` on the unique key, unless rows merge. |
| Refuse a URL with a secret | No password stored. | The agent's link is lost. | `work_links_add` for such a URL. |

**Evidence.** The store case links a URL holding a password, links it again, and reads both back redacted; mutants that store either write as given fail it.

</details>

<details><summary><b>7. How it fits</b></summary>

It stands alone on `main` 90edcd850d, which it holds: it needs no other pull request, and nothing needs it. #1335 changes `rerail scrub` elsewhere. #1323's T6 list met a Git merge conflict: its words stay, plus work-link URLs. #1295 and #1304 merge cleanly.

</details>

<details><summary><b>8. What is not covered</b>: 4 not verified, 1 limit that stays</summary>

1. **A link's reference and kind** are stored as given, as at `main`.
2. **A secret in an unknown format** stays in a URL, as in every other write.
3. **macOS** never ran.
4. **Linux x64 30 rounds on GitHub's runner** not run yet; they ran 30 of 30 on a lab machine at this head.

**Limits that stay**

- A link whose URL held a password opens without it: the host may ask the person to sign in.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs over `main`'s source and at the head, and the issue's runs.

**Sources.** The branch at 4af9722e04, on `main` 90edcd850d, read on 2 December 2026; runs on Linux x64 and Windows 11 machines at that head and at 02a8507e41, the branch before its merge of `main` 496f702a12.

</details>
