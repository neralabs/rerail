# A rule's history follows the outcome chip

For [pull request #1528](https://github.com/neralabs/rerail/pull/1528), head 7bddcb3a84f5. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should History by rule filter the selected rule before paging?**

**We recommend:** yes; use the same outcome for the rows, summary and Load more count.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 626 lines in 14 files: 310 ship, 316 are tests and text | Human review. The dashboard and database code are high-risk paths. | Maintainer approval. A person reviews the dashboard change. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Rule detail | Read only the selected outcome _(issue #1024)_ | The detail mixed outcomes _(Chromium comparison)_ | Closes the gap. |
| Later pages | Keep older matches reachable _(issue #840)_ | A late reply restored stale rows _(History paging test)_ | Closes the gap. |

Reported while reviewing a rule with many violations in History by rule.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Rule detail | The December 7 triage of #1024 and #840 asks for filtering before paging. | The detail did not send the outcome. A filtered answer also needs the same database view for its page and badges. |
| Later pages | A decline moves a violation out of Steered while the reader stays on the selected rule. | A failed poll can leave a page request running. Its reply can arrive after a later poll refreshes the same list. |

</details>

<img src="before.png" width="544" alt="Before: the Declined chip is selected but the rule detail shows both Declined and Steered rows">
<img src="after.png" width="544" alt="After: the same selection shows one Declined row, with its reason">

## 3. Where to look

1. **Read first**, 2 min: Read the page and badges together in `operations.ts`. Can a feedback commit change the badges without changing the page?
2. 2 min: `operation.ts`, `stores.ts`, `audit-store.ts`, `database.ts`, `session-store.ts`, `history-model.js`, `poll.js`, `history.js`.

**Then skim**, 1 min: Read the snapshot and late-response cases, then the Chromium count check.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Outcome filter, medium risk: independent review does not hold yet, users lose nothing holds with a limit. CI at this head does not hold yet for every change.">

The selected outcome determines the page, total and badge evidence.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Outcome filter | independent review | The dashboard and the shared database connection need a maintainer's review. |
| Outcome filter | users lose nothing | All keeps both outcomes. The browser check does not count every row under All. |
| Outcome filter | CI at this head | Hosted CI has not run. |

</details>

## 5. The changes

**Keep History on the selected outcome**, medium risk: Six rows before filtering, one Declined row after, with the agent's reason.

<details><summary><b>6. The decisions</b></summary>

**Filter before paging or after the browser loads a page?**

**We chose** Filter on the server so matches can fill the page. **Would change our mind:** A view that always reads the entire history.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Filter on the server **(chosen)** | The page and total describe the selected outcome. | The query must match receipt or note evidence before paging. | Existing callers can omit the option. |
| Filter in the browser | Uses the unfiltered response. | Readers must look through later pages for matches. | A page can look empty when later matches exist. |

**Evidence.** The route fixture checks both pages and all 51 IDs.

</details>

<details><summary><b>7. How it fits</b></summary>

Main has #1430's counts and neutral All summary. The outcome filter applies before paging without changing violation identity. This change is merged with main's #1502 and #1520: the poller keeps #1502's refused-cursor recovery and this change's stale-reply checks. Merges cleanly with #1327.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified</summary>

1. **Long histories** The cost of counting matches and rereading loaded pages was not measured on long histories.
2. **Browser coverage** The Chromium case does not check the Load more label or the late reply after a failed poll.
3. **Platforms** macOS and hosted CI have not run.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The screenshots come from an earlier Linux Chromium comparison with the same rule and Declined chip.

| Where | What ran | Result |
|---|---|---|
| Chromium on Linux x64 | Earlier comparison with six violations and Declined selected | Six rows before, one after. The decline reason remains visible. |
| Vitest on Linux x64 | Release a held reply after the retry shows newer rows | Five cases restored old rows before the fix. At this head, all 70 cases in the paging and HTTP files passed. |

**Sources.** Issues #1024 and #840, the History browser test, Dashboard paging tests and Violations HTTP tests.

</details>
