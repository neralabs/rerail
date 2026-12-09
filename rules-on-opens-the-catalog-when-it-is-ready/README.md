# Dashboard: show the result you asked for

For [pull request #1537](https://github.com/neralabs/rerail/pull/1537), head 5e56d2e22a. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should the Overview tile wait and the browser-link fix ship together?**

**We recommend:** keep the two dashboard fixes together and leave the four proposed code moves out.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 2,069 lines in 34 files: 739 ship, 1,330 are tests and text | Code owner. Both code-owner questions are still open. | Dashboard approval. A person must approve changes under REVIEW.md. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A. Wait for replies | Open the known destination _(Overview)_ | Catalog opens too early _(issue #1213)_ | Closes the gap. |
| B. Open a History link | Keep the requested link _(dashboard URL)_ | Redraw restores Overview _(issue #1213)_ | Closes the gap. |

The wrong page opened during a slow load or redraw. A selected view could also report a false empty result.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A. Wait for replies | Rules on can be clicked as soon as Overview draws. | Overview made the tile clickable before it knew where Rules on should go. |
| B. Open a History link | The dashboard applies browser links and also writes the address after a click. | A redraw could overwrite an unapplied address. Navigation within a view could skip a route without parameters. |

</details>

## 3. Where to look

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, Wait for the relevant reply, medium risk, 603 lines; B, Keep the browser&#x27;s new link, medium risk, 136 lines. Read first: ui/state.js, ui/shell.js, ui/views/overview.js. To skim: 1,329 lines of tests and 1 line of dashboard loading and browser links.">

1. **Read first**, 2 min: `ui/state.js`: when a reply answers the view. Can an unanswered read still appear as a final count?
2. **Read first**, 2 min: `ui/shell.js`: keep browser links. Does a link to the current view apply before the dashboard writes it back?
3. **Read first**, 1 min: `ui/views/overview.js`: tiles and lists. Can Rules on go anywhere before its destination is known?
4. 2 min: `ui/poll.js`, `ui/history-model.js`, `ui/views/history.js`, `ui/css/overview.css`.
5. 2 min: `ui/pack-model.js`, `ui/views/pack.js`, `ui/views/packs.js`, `ui/render/pack-panel.js`, `ui/views/create.js`.
6. 2 min: `ui/render/panel.js`, `ui/render/rules.js`, `ui/views/no-repo.js`, `ui/views/settings.js`.
7. 2 min: `ui/routes.js`, `ui/views/index.js`, `ui/sessions-model.js`, `ui/views/sessions.js`, `ui/render/timeline.js`.

**Then skim**, 2 min: The tests hold replies, change ranges and traverse browser history.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, Reply checks, medium risk: independent review does not hold yet, users lose nothing holds with a limit, Windows 11: no new failure holds with a limit. B, Browser links, medium risk: independent review does not hold yet, users lose nothing holds with a limit, Windows 11: no new failure holds with a limit. CI at this head does not hold yet for every change.">

Wait for the relevant replies and keep the requested link.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| A. Reply checks | independent review | Independent review at this head is separate from the merge read. |
| A. Reply checks | users lose nothing | Paged violations keep their order. A same-range rolling refresh can keep its current rows. |
| A. Reply checks | Windows 11: no new failure | The Chromium proof selects dashboard cases and is not a whole browser suite. |
| B. Browser links | independent review | Independent review at this head is separate from the merge read. |
| B. Browser links | users lose nothing | The automatic repository selection case keeps both the ID and filter while the list is held. |
| B. Browser links | Windows 11: no new failure | The browser cases use Chromium, not Firefox or Safari. |
| A and B | CI at this head | GitHub CI has not run at this head. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. Wait for the relevant reply**, medium risk. An unanswered read is not a zero or an empty result.

- **Problem:** Rules on can open the pack catalog too early. Counts, filters and rule details can treat a missing reply as an empty result.
- **Who meets it:** Someone opening a view or changing the range while the daemon still has replies to send.
- **What it does:** Checks whether the reply belongs to the chosen repository, range and page before showing counts or absence.
- **Risk:** Medium. A person must approve dashboard changes.
- **Check:** With the activity reply held, History's Show all has no count and Has violations shows loading.
- **Picture:** Two false empty results before the filter fix and none after it.
- **Method:** Hold the selected activity reply in two Chromium cases against a seeded daemon on Linux x64, before and after the filter fix.

**B. Keep the browser's new link**, medium risk. The dashboard applies the new address, even on the same view.

- **Problem:** A redraw can erase a History link. Back or automatic repository selection can replace the requested session with the newest one.
- **Who meets it:** Someone following a History link or using Back or Forward, including between sessions in one checkout.
- **What it does:** Applies unfiltered History links and restores the session named in the address on Back or Forward.
- **Risk:** Medium. Every view shares the URL writer.
- **Check:** Back selects the earlier session. Forward selects the later one. Both addresses keep the same checkout.
- **Picture:** The older session was lost before the fix and restored after it.
- **Method:** Open session A in Chromium, follow a History fragment, open session B from a violation, then use Back and Forward.

</details>

<details><summary><b>6. The decisions</b></summary>

**Can a delay make either action safe?**

**We chose** Check which replies have answered and which address the dashboard has applied. **Would change our mind:** A same-range rolling refresh keeps usable figures. A fresh Overview waits for its first whole poll.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Check replies and the address **(chosen)** | Show answers for the right range and keep browser links. | Record which reads and address the dashboard has applied. | No loaded tile destinations. |
| Wait longer | Would avoid some timing failures. | A slower reply can still show false figures or lose a link. | No reliable fix. |

**Evidence.** The Chromium tests reproduced wrong destinations and premature results with replies held.

</details>

<details><summary><b>7. How it fits</b></summary>

Main includes #1430, #1502 and #1520. Git reports merge conflicts with the open #1435 and #1528 in shared dashboard files.

This branch includes #1430, #1502 and #1520 on main. Git reports conflicts with #1435 in rules and packs and #1528 in History.

**Shared files.** The merge keeps main's separate violation and steer counts and #1502's last-active Sessions order and row dates. A filter change keeps a linked session selected while its list loads. Preserve #1435's rule table and search without reporting no matches while the reply is pending. Keep #1528's History outcome filter and stale-page checks without showing results for a range that has not answered.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 2 limits that stay</summary>

1. **CI and repeats** Linux repeats and independent review are due. GitHub CI, the whole test suite and a Windows importer comparison did not run.
2. **Dashboard approval** A person must approve dashboard changes under REVIEW.md.
3. **Other browsers** The cases run Chromium, not Firefox or Safari. No macOS run or before-and-after screen capture is included.

**Limits that stay**

- The change does not replace the paging or ordering of violation lists. A rolling refresh can keep rows from the same range.
- The pack and rule answers that appear too early are tracked in #1526.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The browser cases run against a daemon with seeded repositories.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | Rules on and Overview redraw at 687dbf3f558c and ad63f478ae7b | Both Chromium tests failed on main at the wrong addresses and passed at the merge. Both runs used a network with only loopback. |
| Linux x64 | Seven changed browser files at c74e9da299ee | All 95 Chromium cases passed without retries or skips in a network with only loopback. Removing only the linked-session fix made the filter case open the newest session. |
| Linux x64 and Windows 11 | Follow a bare History link from filtered History | Before the fix, All was not selected. With the fix, All stayed selected and the address kept its bare fragment after another render. |
| Linux x64 and Windows 11 | History, Overview lists, session titles and the catalog count | At c70dac69b4cb, each system passed eight focused Chromium cases. Six wrong versions failed at the intended assertions, and three correct variations passed four cases per system. |
| Linux x64 | Hold pack origins and the rule list separately | The two tests first failed with the enabled bulk switch and the false removal label. The fixes passed on both systems. |
| Linux x64 | Rules review at c74e9da299ee | Rerail built from main ran 41 rules with no new findings. One rule did not run. The published version could not load the pack. |
| Linux x64 and Windows 11 | Changed unit files at c74e9da299ee | Linux passed all 124 cases in four unit files. Windows 11 passed 189 tests in 12 files once and in each of 30 more rounds, without a failure or skip. |
| Linux x64 | Importer comparison at 70dec7a66dc6 and c74e9da299ee | Both reported all 505 files. Main passed 10,987 and failed two; the head passed 10,990 and failed one. Both had 163 pending. Both hit #1457; only main hit #1453. No test failed only at the head. |

**Sources.** Issue #1213, raw Chromium and Vitest reports, rules review and trial merges.

</details>
