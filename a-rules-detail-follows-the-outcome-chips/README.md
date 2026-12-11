# A rule's history follows the outcome chip

For [pull request #1528](https://github.com/neralabs/rerail/pull/1528), head 6ac44b5c6129. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should History by rule filter the selected rule before paging?**

**We recommend:** yes; use the same outcome for the rows, summary and Load more count.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 796 lines in 37 files: 470 ship, 326 are tests and text | Human review. A person approves dashboard changes. | Maintainer approval. The review covers filtering, navigation and wording. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A. Rule detail | Read only the selected outcome _(issue #1024)_ | The detail mixed outcomes _(Chromium comparison)_ | Closes the gap. |
| B. One mode name | Keep one meaning for Log only _(December 9 review)_ | Logged meant two different things _(dashboard wording)_ | Closes the gap. |

People reported mixed outcomes in History by rule in #1024 and #840.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A. Rule detail | The December 7 triage comments on #1024 and #840 ask for filtering before paging. | The detail did not send the outcome. Reading badge evidence after selecting a filtered page could still make the two disagree. |
| B. One mode name | The review of #1528 distinguishes the Log only outcome from all detected violations. The API already makes the distinction. | Some labels used logged for the generic count. Other labels used it for violations in Log mode only. |

</details>

## 3. Where to look

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, Filter the chosen rule, medium risk, 313 lines; B, Name the Log only outcome, low risk, 157 lines. Read first: audit-store.ts, poll.js, overview.js. To skim: 317 lines of tests and 9 lines of reference and release note.">

1. **Read first**, 2 min: `audit-store.ts`: `withViolationHistory`. Do the page, count and badge evidence come from one SQLite snapshot?
2. **Read first**, 2 min: `poll.js`: `readHistoryRule`. Does the request use the selected rule and outcome?
3. **Read first**, 1 min: `overview.js`: `updateRuleRow`. Does the generic count describe every violation?
4. 1 min: `shell.js`: `startRouting`.
5. 2 min: `operations.ts`, `operation.ts`, `stores.ts`, `session-store.ts`, `history-model.js`, `history.js`.
6. 1 min: `derive.js`, `topbar.js`, `pack-model.js`, `panel.js`, `rule-sheet-actions.js`, `rule-sheet-model.js`.
7. 1 min: `rules.js`, `timeline.js`, `state.js`, `pack.js`, `sessions.js`, `first-open.js`, `ui/README.md`.

**Then skim**, 1 min: Read the Chromium chip switch and the paging test for a hash change after a render.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, Outcome filter, medium risk: rules scan: nothing new holds with a limit. B, Log only, low risk: independent review does not hold yet. CI at this head does not hold yet for every change.">

Start with the outcome filter and the first visible row.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| A. Outcome filter | rules scan: nothing new | One refresh reads up to 200 matching rows. Load more reaches later matches. |
| B. Log only | independent review | A maintainer still reviews the dashboard wording. |
| A and B | CI at this head | Hosted CI has not run at this revision. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. Filter the chosen rule**, medium risk. Six rows before filtering, one Declined row after, with the agent's reason.

- **Problem:** The chip changes which rules appear, but the selected rule can still show unrelated violations.
- **Who meets it:** People reading why a coding agent declined a steer.
- **What it does:** Filters whole violations before paging. Reads counts and badge evidence in one SQLite snapshot. If History cannot show matching rows, it keeps the count visible.
- **Risk:** Medium. Reading notes after page selection can show a Declined row in the Steered list.
- **Check:** Read the HTTP case that commits a decline between reads and the Chromium case for a positive count with no readable rows.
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

This keeps #1430's violation identity and #1574's Recent sessions. Overview says No violations found above the list. Main and five pull requests merged cleanly. #1435, #1565 and #1581 need manual merges.

This change keeps #1430's violation identity and #1574's Recent sessions in ranges without violations. Git could not combine #1435 or #1565 in the same five files, or #1581 in three files.

**Trial merges.** Git combined this revision with main at 4b0e774105, #1496, #1560, #1575 at c8cf74a5a2, #1576 and #1584. It could not combine #1435 or #1565 in the dashboard README, rule sheet, rule list, Overview and pack view, but #1565's API operation merged cleanly. #1581 needs a manual merge in the rule sheet test, panel and sheet model.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified</summary>

1. **Long histories** The cost of counting matches with years of findings was not measured.
2. **Daemon startup test** Of 356 Linux unit files, 352 passed, three skipped and one timed out. The startup case also timed out alone before and after these fixes.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The screenshots show the same rule and Declined chip in an earlier Linux Chromium comparison.

| Where | What ran | Result |
|---|---|---|
| Chromium on Linux and Windows | Log only titles | Both titles failed on old source and passed with the fix. On each system, restoring either old title on its own failed just that assertion. |
| Linux x64 and Windows 11 | Five unit files that reach the renderers | All 115 cases passed on each system. No files were excluded or needed pack test data. |
| Linux x64 and Windows 11 | One SQLite snapshot at bab310b89a53 | All 43 HTTP cases passed with the fix. The regression failed on old source and with just the outer transaction removed. |
| Chromium on Linux x64 | Positive count with no readable rows at bab310b89a53 | The old renderer and each one-line reversion failed the focused case. The fix passed all 106 cases in 18 specs without retries. |
| Linux x64 and Windows 11 | 356 unit files per system at bab310b89a53 | Windows passed 7,017 cases and skipped 172. Linux passed 7,102, skipped 108 and timed out in one daemon startup case. |
| Linux x64 | Rules review at 6ac44b5c6129 | Rerail built from main found no new rule or complexity findings. The published version could not load the pack and gave no verdict. |
| Linux x64 and Windows 11 | Off note with another rule on | The old note failed and the selected rule's note passed on both systems. All 212 cases in the 12 unit files that reach the rule sheet passed on each system. |
| Linux x64 and Windows 11 | Seven changed unit files at 7e174c6ec479 | All 175 cases passed on each system, including padded session requests. Both systems caught all five unit mutations. |

**Sources.** Issues #1024 and #840, the History browser test, dashboard paging tests and violations HTTP tests.

</details>
