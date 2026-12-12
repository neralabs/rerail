# Dashboard: Log only, Steered and Declined each mean one thing

For [pull request #1528](https://github.com/neralabs/rerail/pull/1528), head ce6f1392ebcc. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**At `ce6f1392ebcc`, History filters before paging, without read-ahead, snapshots or rereading loaded pages, as you asked on 9 and 10 December.**

**We recommend:** approve the filter and the **Log only** wording.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 660 lines in 35 files: 386 ship, 274 are tests and text | Human review. A person approves dashboard changes. | Maintainer approval. The review covers filtering, navigation and wording. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A. Rule detail | Read only the selected outcome _(issue #1024)_ | The detail mixed outcomes _(Chromium comparison)_ | Closes the gap. |
| B. One mode name | Keep one meaning for Log only _(December 9 review)_ | Logged meant two different things _(dashboard wording)_ | Closes the gap. |

People reported mixed outcomes in History by rule in #1024 and #840.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A. Rule detail | The December 7 triage comments on #1024 and #840 ask for filtering before paging. | The detail request omitted the outcome, so the server counted and returned every outcome. |
| B. One mode name | The review of #1528 distinguishes the Log only outcome from all detected violations. The API already makes the distinction. | Some labels used logged for the generic count. Other labels used it for violations in Log mode only. |

</details>

## 3. Where to look

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, Filter the chosen rule, medium risk, 229 lines; B, Name the Log only outcome, low risk, 157 lines. Read first: audit-store.ts, poll.js, overview.js. To skim: 265 lines of tests and 9 lines of reference and release note.">

1. **Read first**, 2 min: `audit-store.ts`: `historyOutcomeMatching`. Does the server filter whole violations before counting and paging?
2. **Read first**, 2 min: `poll.js`: `readHistoryRule`. Does the request use the selected rule, checkout and outcome?
3. **Read first**, 1 min: `overview.js`: `updateRuleRow`. Does the generic count describe every violation?
4. 1 min: `shell.js`: `startRouting`.
5. 2 min: `operations.ts`, `session-store.ts`, `history-model.js`, `history.js`.
6. 1 min: `derive.js`, `topbar.js`, `pack-model.js`, `panel.js`, `rule-sheet-actions.js`, `rule-sheet-model.js`.
7. 1 min: `rules.js`, `timeline.js`, `state.js`, `pack.js`, `sessions.js`, `first-open.js`, `ui/README.md`.

**Then skim**, 1 min: Read the Chromium chip switch and the paging test for a hash change after a render.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, Outcome filter, medium risk: rules scan: nothing new holds with a limit. B, Log only, low risk: independent review does not hold yet. CI at this head does not hold yet for every change.">

Start with the outcome filter and the first visible row.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| A. Outcome filter | rules scan: nothing new | The timing covers the mature example, not a repository with years of findings. |
| B. Log only | independent review | A maintainer still reviews the dashboard wording. |
| A and B | CI at this head | Hosted CI has not run at this revision. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. Filter the chosen rule**, medium risk. Six rows before filtering, one Declined row after, with the agent's reason.

- **Problem:** The chip changes which rules appear, but the selected rule can still show unrelated violations.
- **Who meets it:** People reading why a coding agent declined a steer.
- **What it does:** Filters whole violations before counting or paging. History reads the first page on a chip change and keeps the filter on Load more. If History cannot show matching rows, it keeps the count visible.
- **Risk:** Medium. Filtering a page in the browser would hide later matches and leave the count wrong.
- **Check:** Compare the 51 matching IDs in the HTTP test with both pages. In Chromium, select Declined and read the agent's reason.
- **Picture:** The same rule under Declined showed six rows before and one after filtering.
- **Method:** Earlier Linux Chromium comparison of the same rule and Declined chip. Both screenshots are in the description.

**B. Name the Log only outcome**, low risk. Overview says Most violations. Log only names one mode and one outcome.

- **Problem:** The dashboard used logged both for violations in one mode and for all detected violations.
- **Who meets it:** People comparing counts across Overview, History, a rule sheet and a session.
- **What it does:** Uses Log only for the mode and outcome. Both History hover tips say Found on Log only. Counts say found or just violations.
- **Risk:** Low. The changes affect dashboard text, not rule settings or API values.
- **Check:** Follow a Log only History row to its session. Both badges have the same title.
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

The sheet keeps #1629's budget warning and Try again for the displayed rule, labels the range and waits for #1581's pack details. History filters whole violations within the checkout. It keeps #1430's violation identity and #1575's checkout scope. Overview keeps #1574's Recent sessions.

History keeps violation identity and checkout scope. Git merge conflicts affect the dashboard and pack docs in #1435 and #1565, API and rule code in #1565 and the rule sheet in #1632.

**Trial merges.** Git combined the change with main, #1496, #1560, #1615, #1628 and #1637. In session-store.ts, #1637 changes a different function. Git merge conflicts remain with #1435 in the dashboard and pack docs, #1565 there and in API and rule changes, and #1632 in ui/render/panel.js.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified</summary>

1. **Long histories** The cost of counting matches with years of findings was not measured.
2. **Complexity check** The check flagged updateRow at 17 against 6. Main also counts 17. The only change there replaces last logged with last found.
3. **Combined filters** The HTTP tests cover checkout and outcome separately. No case sends both filters in the same request.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The screenshots show the same rule and Declined chip in an earlier Linux Chromium comparison.

| Where | What ran | Result |
|---|---|---|
| Linux x64 and Windows 11 | Seven changed Vitest files at ce6f1392ebcc | All 178 cases passed once on each system. The HTTP test covers padded session IDs and filtering before paging. |
| Linux x64 Chromium | Four changed specs at ce6f1392ebcc | All 34 cases passed once without skips or retries. All 11 changed test files need fresh repeats. |
| Linux x64 | Unit files that import a changed module | Of 411 files, Vitest excludes 13 and 18 need pack test data. Of the remaining 380, 377 passed and three skipped. The 7,491 passes and 109 skips include the seven changed files. |
| Linux x64 Chromium | Log only to Steered in the mature example | At ce6f1392ebcc, 12 hash changes took 7 to 16 ms and 12 clicks took 14 to 21 ms. On the same host, main 7a2242843535 took 1 to 3 ms and 36 to 49 ms respectively. Main already showed a Steered row. The loads differed. |
| Linux x64 and Windows 11 | Earlier repeats at ed95d4f772b5 | All 30 passed. Each time Linux passed 481 unit cases with six skips and 34 browser cases. Windows passed 424 unit cases. Unit counts include other files in the same shards. |
| Linux x64 and Windows 11 | Comparison at 311f59e76cfa | With main's product code, ten Vitest and eight Chromium cases failed on each system. Both control cases passed. |

**Sources.** Issues #1024 and #840, the History browser test, dashboard paging tests and violations HTTP tests.

</details>
