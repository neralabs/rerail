# The dashboard says Steered only for a steer that reached the agent

For [pull request #1371](https://github.com/neralabs/rerail/pull/1371), head 617d4c254e. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should the dashboard say Steered only for a steer that reached the agent, and Not sent for one dropped or not yet sent?**

**We recommend:** approve: the badge, its tip and the steered counts now read the session's receipts, as its own Steered count already does, shown by runs on Linux x64 and Windows 11.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 324 lines in 17 files: 200 ship, 124 are tests and text | Standard. No high-risk path; the automated reviewer approves. | CI. Not pushed yet, so no CI run at this head. | 4 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A. A finding's badge | Steered means sent _(docs)_ | Dropped steers read Steered _(runs at main)_ | Closes the gap. |
| A. History's counts | Steered counts what was sent _(docs)_ | Counted by mode _(runs at main)_ | Closes the gap. |
| B. A session's steered count | Counts steers given _(docs)_ | Counted by mode _(runs at main)_ | Closes the gap. |

Found on 2 December 2026 on Linux x64 and Windows 11 machines, with a build of `main` fa99865d40.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A. A finding's badge | `docs/reference.md` at fa99865d40, History by rule: "Steered (sent to the agent)". `ui/render/timeline.js`, `updateCorr`: the tip "Rerail told the coding agent." for anything `violationOutcome` does not call logged. | `violationOutcome` returns `finding.logged ? "logged" : "steered"`: the audit's mode alone. Nothing reads the `steering-delivered` receipts that the session's own Steered count reads. |
| A. History's counts | `docs/reference.md` at fa99865d40, History by rule. | `violationOutcomes` takes steered as all less logged and declined. |
| B. A session's steered count | `docs/in-session-surfaces.md` at fa99865d40, "Exact counting": "Steered counts lines you saw". | `sessionPageRows` takes a session's steered as its violations less the logged. |

</details>

## 3. Where to look

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, The badge and History&#x27;s counts, medium risk, 191 lines; B, A session&#x27;s steered count, low risk, 9 lines. Read first: session-store.ts, derive.js, sessions-model.js. To skim: 113 lines of tests and 11 lines of the reference&#x27;s outcomes and the release note..">

1. **Read first**, 8 min: `session-store.ts`: `deliveredAudits`, `deliveredSteers`, `deliveredByRule`, `deliveredViolationCount`. Does an audit count only when a receipt naming its rule came after it finished?
2. **Read first**, 3 min: `derive.js`: `violationOutcome`, `violationOutcomes`, `deliveredNotDeclined`. Does an older daemon's answer read as before?
3. **Read first**, 1 min: `sessions-model.js`: `violationCounts`. Is the row's count the delivered one when the daemon gives it?
4. 4 min: `operations.ts`, `timeline.js`, `history.js`, `history-model.js`, `sessions.css`, `history.css`: fields, badge, rows.
5. 1 min: `sessions.js`: the header's count.

**Then skim**, 4 min: The API case's audits in one session: two finished before one receipt, a next one started before it and finished after; the page cases' older-daemon answers.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, badge, History, medium risk: independent review does not hold yet. B, session count, low risk: independent review does not hold yet. CI at this head holds with a limit for every change.">

Start with change A: its read in `session-store.ts` decides every badge and count.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| A. badge, History | independent review | No independent review of this head yet. |
| B. session count | independent review | No independent review of this head yet. |
| A and B | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. The badge and History's counts**, medium risk. A dropped steer read Steered in 20 of 20 runs at `main`; at this head it reads Not sent.

- **Problem:** The card says "Rerail told the coding agent." for a steer Rerail dropped, and History counts it steered.
- **Who meets it:** A person reading the dashboard after a session that ended while a check ran, or after a newer edit of a file.
- **What it does:** Counts each receipt for every audit of its rule that finished before it, and reads `delivered` per violation and per rule.
- **Risk:** Medium: every history read runs the new read of receipts.
- **Check:** The time bound in `deliveredAudits`: an audit counts when it finished at or before its session's latest receipt naming its rule.
- **Picture:** At main 6010a3f8c1, 20 of 20 dropped steers read Steered: 10 sessions that ended first and 10 overtaken steers, 5 runs of each on Linux x64 and Windows 11. At this head, 0 of 20 read Steered: each reads Not sent.
- **Method:** A build holding one steer; Claude Code's built hook against a real daemon; 5 runs on each system at `main` and at this head.

**B. A session's steered count**, low risk. A session whose steer was dropped counted 1 steered at `main`; at this head it counts 0.

- **Problem:** A session's row and header counted steered every violation recorded in Steer mode.
- **Who meets it:** A person reading History by session after a dropped steer.
- **What it does:** `violationCounts` reads the row's `deliveredViolations`, and the header reads it too.
- **Risk:** Low: a count on the page; an older daemon's row reads as before.
- **Check:** `violationCounts` in `sessions-model.js`.
- **Picture:** For a session whose one steer was dropped, the page counted 1 steered at main and counts 0 at this head, in 10 of 10 runs on each.
- **Method:** The same runs as change A: 5 on each system at `main` and at this head.

</details>

<details><summary><b>6. The decisions</b></summary>

**How should the dashboard tell a steer that reached the agent?**

**We chose** the receipts already stored, each counting for every audit of its rule that finished before it. **Would change our mind:** The rule engine naming the audits each steer renders, so a receipt can name them.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Every audit of the rule finished before a receipt **(chosen)** | The right badge for every session already recorded; two files steered in one answer both read Steered. | A receipt keeps no audit, so time decides. | Nothing a person has today; one file edited twice still reads its dropped older steer Steered, as on `main`. |
| Only the latest audit before each receipt | Exact for one file edited twice. | The same reading by time. | The earlier of two files steered in one answer reads Not sent where `main` read Steered. |
| Record the audits on each receipt | Exact for new sessions. | The rule engine names its audit on each steer; the runtime carries it through every hook. | Receipts already stored still need this read. |
| Keep the badge by mode, reword the tip | Nothing wrong said in words. | One string. | The badge and the counts stay wrong. |

**Evidence.** The API case holds two audits of one rule finished before one receipt, both delivered, and a next audit that started before the receipt and finished after it, not delivered; read by start, or by the latest audit alone, the case fails (both systems).

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing has to merge first: on `main` 6010a3f8c1, and nothing waits on it. #1295 has Git merge conflicts with it in six files; whichever lands second keeps both.

The pull request stands on main at 6010a3f8c1; nothing else has to merge first, and nothing waits on it.

**The open pull requests that share files.** #1304, #1346 and #1364 merge with no conflict, in either order. #1156 conflicts with `main` itself, in files this does not touch. #1295 counts a violation any audit steered as Steered and attributes a tie's audit to each claimant; the second to land counts delivered violations in that order and counts a receipt for a tie's audit through its claimants.

</details>

<details><summary><b>8. What is not covered</b>: 4 not verified, 1 limit that stays</summary>

1. **One file edited twice** its dropped older steer reads Steered when the newer one reached the agent, as on `main`; telling them apart needs the rule engine to name its audit on each steer.
2. **Other coding agents** Cursor, Codex, OMP and Pi write the same receipts; not run through their hooks.
3. **A receipt recorded late** one kept on disk until the daemon's next start is timed then, so it may count for an audit that finished in between; read, not run.
4. **The page in a browser** not opened at this head; the runs read the daemon's answers through the page's own functions.

**Limits that stay**

- Decline notes are still placed by start, as `main` places them (#1361).

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs.

| Where | What ran | Result |
|---|---|---|
| Linux x64, Windows 11 | A build of `main` 6010a3f8c1 holding one steer; Claude Code's built hook against a real daemon; six sessions | 5 of 5 runs on each system: the dropped and the overtaken steer read Steered, counted steered, 0 deliveries; every other card read Steered. |
| Linux x64, Windows 11 | The same runs at this head | 5 of 5 on each: both read Not sent, counted not sent; the delivered steer read Steered and counted 1; two files steered in one answer and one file edited twice read Steered, as at `main`. |
| Linux x64, Windows 11 | The changed test files at this head, then over `main`'s source | 73 of 73 passed at the head on Linux x64; 9 failed over `main`'s source on each system. |
| Linux x64, Windows 11 | Each changed test file 30 times beside its CI shard neighbours | 30 of 30 for each file on each system. |
| Linux x64, Windows 11 | Five mutants of the new lines, each alone | 5 of 5 failed the API case on Linux x64; 5 of 5 on Windows 11. |
| Linux x64, Windows 11 | The 36 test files that import a changed module, `main` beside this head | Linux x64: 566 passed at this head, the 9 cases above alone failed over `main`'s source; Windows 11: 577 passed at this head, the same 9 alone failed over `main`'s source. |

**Sources.** The branch at ff5b12402a and its diff against `main` 6010a3f8c1, read on 2 December 2026; runs on Linux x64 and Windows 11 machines.

</details>
