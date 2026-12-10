# A rule's history follows the outcome chip

For [pull request #1528](https://github.com/neralabs/rerail/pull/1528), head c839386eeb42. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should History by rule filter the selected rule before paging?**

**We recommend:** yes; use the same outcome for the rows, summary and Load more count.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 587 lines in 35 files: 377 ship, 210 are tests and text | Human review. A person approves dashboard changes. | Maintainer approval. The review covers filtering, navigation and wording. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A. Rule detail | Read only the selected outcome _(issue #1024)_ | The detail mixed outcomes _(Chromium comparison)_ | Closes the gap. |
| B. One mode name | Keep one meaning for Log only _(December 9 review)_ | Logged meant two different things _(dashboard wording)_ | Closes the gap. |

People reported mixed outcomes in History by rule in #1024 and #840.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A. Rule detail | The December 7 triage comments on #1024 and #840 ask for filtering before paging. | The detail did not send the outcome when it requested violations. |
| B. One mode name | The review of #1528 distinguishes the Log only outcome from all detected violations. The API already makes the distinction. | Some labels used logged for the generic count. Other labels used it for violations in Log mode only. |

</details>

## 3. Where to look

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, Filter the chosen rule, medium risk, 223 lines; B, Name the Log only outcome, low risk, 154 lines. Read first: audit-store.ts, poll.js, overview.js. To skim: 201 lines of tests and 9 lines of reference and release note.">

1. **Read first**, 2 min: `audit-store.ts`: `historyOutcomeMatching`. Does filtering precede both the page and count?
2. **Read first**, 2 min: `poll.js`: `readHistoryRule`. Does the request use the selected rule and outcome?
3. **Read first**, 1 min: `overview.js`: `updateRuleRow`. Does the generic count describe every violation?
4. 1 min: `shell.js`: `startRouting`.
5. 2 min: `operations.ts`, `session-store.ts`, `history-model.js`, `history.js`.
6. 1 min: `derive.js`, `topbar.js`, `pack-model.js`, `panel.js`, `rule-sheet-actions.js`, `rule-sheet-model.js`.
7. 1 min: `rules.js`, `timeline.js`, `state.js`, `pack.js`, `sessions.js`, `first-open.js`, `ui/README.md`.

**Then skim**, 1 min: Read the Chromium chip switch and the paging test for a hash change after a render.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, Outcome filter, medium risk: independent review does not hold yet, users lose nothing holds with a limit. B, Log only, low risk: independent review does not hold yet. CI at this head does not hold yet for every change.">

Start with the outcome filter and the first visible row.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| A. Outcome filter | independent review | The dashboard change still needs a maintainer's approval. |
| A. Outcome filter | users lose nothing | The browser test checks the first page. The HTTP and paging tests check continuation. |
| B. Log only | independent review | A maintainer still reviews the dashboard wording. |
| A and B | CI at this head | Hosted CI has not run at this revision. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. Filter the chosen rule**, medium risk. Six rows before filtering, one Declined row after, with the agent's reason.

- **Problem:** The chip changes which rules appear, but the selected rule can still show unrelated violations.
- **Who meets it:** People reading why a coding agent declined a steer.
- **What it does:** Filters before counting and paging. When the outcome changes, History reads the first page for the selected rule.
- **Risk:** Medium. A wrong result can hide an agent's decline reason or make the count disagree with the rows.
- **Check:** Read the query and Load more test. The browser case checks the rows and summary after switching chips.
- **Picture:** The same rule under Declined showed six rows before and one after filtering.
- **Method:** Earlier Linux Chromium comparison of the same rule and Declined chip. Both screenshots are in the description.

**B. Name the Log only outcome**, low risk. Overview says Most violations. Log only names one mode and one outcome.

- **Problem:** The dashboard used logged both for violations in one mode and for all detected violations.
- **Who meets it:** People comparing counts across Overview, History, a rule sheet and a session.
- **What it does:** Uses Log only for the mode and outcome. Says found or just violations elsewhere.
- **Risk:** Low. The changes affect dashboard text, not rule settings or API values.
- **Check:** Compare the mode picker, counts, empty states and outcome badges with the wording in the review.
- **Picture:** Before, logged meant either any detection or a Log outcome. After, Log only names one mode and its outcome.
- **Method:** The December 9 review lists both uses of logged and the new wording for each.

</details>

<details><summary><b>6. The decisions</b></summary>

**Filter before paging or after the browser loads a page?**

**We chose** Filter on the server so matches can fill the page. **Would change our mind:** A view that always reads the entire history.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Filter on the server **(chosen)** | The page and total describe the selected outcome. | The query must match receipt or note evidence before paging. | Existing callers can omit the option. |
| Filter in the browser | Uses the unfiltered response. | Readers must look through later pages for matches. | A page can look empty when later matches exist. |

**Evidence.** The HTTP test checks both pages and all 51 matching IDs. The browser sees five Steered rows and five in the summary.

**Read on the outcome switch or wait for a dashboard poll?**

**We chose** Read the first page when History selects the rule for the new outcome. **Would change our mind:** A dashboard poll that could deliver the new page without waiting on unrelated reads.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Read on the switch **(chosen)** | The request uses the rule History selects for the new outcome. | The first matching page needs a reply. | A link without a rule can still wait for the poll. |
| Wait for the poll | The dashboard poll still loads the matching page. | The page read waits for other dashboard requests. | History cannot show the new rows until the poll reaches the page read. |

**Evidence.** The chip can select another rule. readOutcome reads that rule and invalidates the view when the request finishes.

</details>

<details><summary><b>7. How it fits</b></summary>

#1430 supplies violation identity and the neutral All summary. Git merges cleanly with main at 061750388b and #1560. #1435 and #1565 conflict in the same five dashboard files. The hash change handler merges cleanly.

This change keeps #1430's violation identity. Git reports conflicts with #1435 and #1565 in the same five files.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified</summary>

1. **Long histories** The cost of counting matches with years of findings was not measured.
2. **Hosted CI** No hosted CI result for this revision.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The screenshots show the same rule and Declined chip in an earlier Linux Chromium comparison.

| Where | What ran | Result |
|---|---|---|
| Chromium on Linux x64 | Earlier Declined comparison | Six rows before, one after. The decline reason remains visible. |
| Linux x64 and Windows 11 | Paging file at c839386eeb42 | All 22 cases passed on each system. On Linux the file took 68 ms, versus 61 ms for 20 cases on main. |
| Chromium on Linux x64 | History file at c839386eeb42 | All 10 cases passed without retries at each revision. The run took 17.002 s here and 15.907 s on main. |
| Chromium 158.0.8127.18 on Linux x64 | 12 samples per switch at each revision | The hash and click medians were 7 and 17 ms here, versus 2 and 21.5 ms on main. Main already showed a Steered row before each switch. |
| Chromium on Linux x64 | Overview file at 989286b9d30d | All 10 cases passed without retries. This revision did not change the file. |
| Linux x64 and Windows 11 | Linked outcome at 653692ab8733 | The old hash handler failed the retained linked-outcome test on both systems. |
| Linux x64 and Windows 11 | HTTP filters at 74ab057d19d3 | The padded-ID assertions passed on both systems. The old ID handling returned zero results for Steered and Declined. |

**Sources.** Issues #1024 and #840, the History browser test, dashboard paging tests and violations HTTP tests.

</details>
