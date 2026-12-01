# History by session cases pass when the transcript draws after the cards

For [pull request #1278](https://github.com/neralabs/rerail/pull/1278), head 7d5331b12e. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May two History by session browser cases wait for the transcript's first event row before they read the transcript?**

**We recommend:** approve it: with the transcript held back 600 ms, `main` fails both cases every try and this head passes them; unheld, the times case failed 3 of 60 tries at `main`, 0 of 120 here.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 8 lines in 1 file: 0 ship, 8 are the tests it changes, 0 are other tests and text | Fast. One test file, no product code. | CI. Its browser job on GitHub's Linux runner. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Times counted when drawn | Every time ends at one edge _(case title)_ | Counted before the transcript drew _(repeats, held runs)_ | Closes the gap. |
| Rail dots on cards | Every dot on its card _(case title)_ | Read before the rail drew _(held runs)_ | Closes the gap. |

Found on 30 November 2026 on a 16-core Linux x64 machine: the times case failed 4 of 60 tries at `main`.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Times counted when drawn | `e2e/sessions.spec.ts:155` at `main` 9b91ea0d97, the case's title. Line 167, `expect(shown.length).toBeGreaterThan(1)`, checks that it found the times it compares. | It waited for the first violation card, which the session's violations read draws, and counted at once. The transcript needs two reads, the session's head and then its first page, so at the count it still said Loading…: the failed tries' traces show 5 cards, the Loading… note and no event row. |
| Rail dots on cards | `e2e/sessions.spec.ts:109` at `main` 9b91ea0d97, the case's title. It compares each rail dot's place with its card's title line. | It waited for the first card, turned Show all events on, scrolled, turned it off and read the rail. The page shows the rail and its dots only once the transcript's first page is in (`renderBounds`, `placeTicks` in `ui/render/timeline.js`), so with the page held no dot was there. Unheld, its clicks give the transcript time: it passed 60 of 60 at `main`. |

</details>

## 3. Where to look

1. **Read first**, 3 min: `sessions.spec.ts`: `transcriptDrawn` and its two calls. Does one event row prove every row and time of the first page is drawn?

**Then skim**, 1 min: The other cases that wait for the first card, which retry their checks or wait on their own rows.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Wait for rows, low risk: independent review does not hold yet, Windows 11: no new failure holds with a limit. CI at this head holds with a limit for every change.">

One change, low risk: one test file; the page and every other case are as they were.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Wait for rows | independent review | No review at this head yet. |
| Wait for rows | Windows 11: no new failure | CI runs the browser tests on Linux only, so no Windows run was made. |
| Wait for rows | CI at this head | No CI run on GitHub at this head yet. |

</details>

## 5. The changes

**The cases wait for the transcript**, low risk: Transcript held back: `main` failed both cases every try; here none did.

<details><summary><b>6. The decisions</b></summary>

**What do the cases wait for before they read the transcript?**

**We chose** the first event row: only a transcript read draws one, and a wait that never ends fails the case. **Would change our mind:** A view that draws event rows before the transcript is read, or a default view that hides them.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| The first event row **(chosen)** | The transcript is drawn when a row shows; in this view a row shows only with its card, so both reads are in. | 8 added lines in one test file. | A default view that hid event rows would time both cases out. |
| The Loading… note hidden, as #1277 proposed | The same moment, in the words a person reads. | One line per case. | `toBeHidden()` also passes when nothing matches: a reworded note lets the race back unseen. |
| An `aria-busy` attribute on the transcript | The firmest fact. | A product change in `ui/` made for a test. | Nothing, but #1277 asks for no product change. |

**Evidence.** Event rows come only from the transcript's reads (`loadNewerEvents`, `ui/poll.js`), and the default view shows a row only when it carries a shown card (`renderTimeline`, `ui/render/timeline.js`). On Linux x64 with every case's transcript held back 600 ms, `main` failed both cases every try and this head passed them.

**Which other cases of the file change?**

**We chose** only those a held run fails: the rail dots case beside #1277's. **Would change our mind:** A run without the hold that fails another case for the same reason.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Only what a run shows failing **(chosen)** | Two cases, each with its failing run on `main`. | Nothing beyond them. | Two cases elsewhere that can read early and still pass stay as they are. |
| Every case that waits for the first card | One shape for all of them. | Two more cases change. | It changes cases no run fails. |

**Evidence.** With every case's transcript held back 600 ms, `main` failed these two cases and passed the other 15 of the file, twice each, on Linux x64.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing has to merge first: two commits on `main` 9b91ea0d97. The fix of #1213 and #1220, not opened yet, adds a case to this file; the two merge with no Git merge conflict.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 1 limit that stays</summary>

1. **Windows and macOS** never ran: CI runs the browser tests on Linux only.
2. **The rail dots case** changes on the held run alone: unheld, it passed 60 of 60 at `main`.
3. **`npm test`** was not run at the head; none of its files imports `sessions.spec.ts`.

**Limits that stay**

- Two cases elsewhere can read before their data is in and still pass: `sessions.spec.ts:130` and `history.spec.ts:22`.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs on `main` and here.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | Both cases, every case's transcript first page held back 600 ms, at `main` 9b91ea0d97 and here at once, 5 times each | `main`: each case failed 5 of 5. Here: each passed 5 of 5. |
| Linux x64 | The whole file held back the same way, twice, at `main` and here | `main`: these two cases failed 2 of 2 each, the other 30 tries passed. Here: 34 of 34 passed. |
| Linux x64 | `sessions.spec.ts --repeat-each=60`, 2 workers, retries off, at `main` and twice here, the three at once | `main`: the times case failed 3 of 60, every other case 60 of 60. Here: 1,020 of 1,020 in each run. |
| Linux x64 | The CI job's command, `npm run test:ui:e2e`, 2 workers, CI's one retry | 96 passed, none flaky, none failed. |

**Sources.** The branch at 7d5331b12e and its diff against `main` 9b91ea0d97, read on 1 December 2026; runs at 7d5331b12e, 555281df34 and `main` 9b91ea0d97 on a 16-core Linux x64 machine; #1277 for the runs at `main` fcee4b0555.

</details>
