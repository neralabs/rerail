# Browser cases no longer fail on a poll in their page's route

For [pull request #1287](https://github.com/neralabs/rerail/pull/1287), head c95d20f012. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May the browser tests' page fixture take every route off its page, with ignoreErrors, as each case ends and before the page closes?**

**We recommend:** approve it: with a `/healthz` poll held in the route as the case ends, `main` ends 25 of 25 tries in an error and this head none; CI's browser job passes here.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 11 lines in 2 files: 0 ship, 8 are the tests it changes, 3 are other tests and text | Fast. Test set-up only, no product code. | CI. Its browser job on GitHub's Linux runner. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Routes off before close | Each route off before the close _(#1283, Playwright's error)_ | Route left on; a poll fails it _(held runs, #1283)_ | Closes the gap. |

Found on 30 November 2026 on a 16-core Linux x64 machine, with a poll held in the route as the case ended.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Routes off before close | #1283: "We expected each case to take its route off before it ends, as Playwright's own message asks." Playwright 1.65.0, on a route that throws as the page closes: "Consider awaiting `await page.unrouteAll({ behavior: 'ignoreErrors' })` before the end of the test to ignore remaining routes in flight." | `openWithUpdate` answers each `/healthz` request with `route.fetch()`, `response.json()` and `route.fulfill()`, and nothing takes the route off. The page polls `/healthz` on its own schedule, so a poll can be in the handler as the case ends; Playwright closes the page under it and the handler throws, in the case's teardown or, after it, outside any case, which leaves the worker's next case unrun. |

</details>

## 3. Where to look

1. **Read first**, 2 min: `dashboard-test.ts`: the `page` fixture's teardown. Can dropping a handler's error after the case hide anything a case checks?

**Then skim**, 1 min: The README's `page` line, and the four routes specs add at `main`, two of which catch their own errors.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Routes off, low risk: independent review does not hold yet, Windows 11: no new failure holds with a limit. CI at this head holds with a limit for every change.">

One change, low risk: one line of test set-up; the page and every case are as they were.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Routes off | independent review | No review at this head yet. |
| Routes off | Windows 11: no new failure | CI runs the browser tests on Linux only, so no Windows run was made. |
| Routes off | CI at this head | No CI run on GitHub at this head yet. |

</details>

## 5. The changes

**The fixture takes routes off**, low risk: Poll held in the route as the case ends: `main` failed every try; here none did.

<details><summary><b>6. The decisions</b></summary>

**Where does the line that takes routes off live?**

**We chose** the `page` fixture: one line reaches the routes every spec adds on that page, now and later. **Would change our mind:** A spec that routes on the browser context or on a page it opens itself, which this line does not reach.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| The `page` fixture in `dashboard-test.ts` **(chosen)** | The routes every spec adds on the fixture's `page`, now and later, with one line; `e2e/README.md` already asks each spec to import `test` from there. | One call to the browser in every case. | A handler that throws after its case ended is no longer reported, in any spec. |
| `test.afterEach` in `update-command.spec.ts`, as #1283 proposed | The three cases #1283 names, with one line. | Each later spec must remember it. | Nothing now; the fix of #1213 and #1220 already needed its own. |
| A `try`/`catch` in `openWithUpdate`'s handler | The same three cases, as `buffering-proxy.spec.ts` does for its route. | Each later route needs its own. | It also drops an error while the case runs. |

**Evidence.** At `main` every spec that adds a route does it on the fixture's `page`. With the poll held, the line removed from the fixture failed the case 3 of 3, and `behavior: "default"` in place of `"ignoreErrors"` 3 of 3.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing has to merge first: one commit on `main` 9b91ea0d97. #1278 and the fix of #1213 and #1220, not opened yet, change other specs; each merges with no Git merge conflict.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 1 limit that stays</summary>

1. **Windows and macOS** never ran: CI runs the browser tests on Linux only.
2. **Without the hold** 0 of 210 case runs failed at `main` on an idle machine; the proof rests on the held order.
3. **`npm test`** was not run at the head; none of its files imports `e2e/`.

**Limits that stay**

- Routes on the browser context, and pages a case opens itself, are not reached by this line. No spec at `main` adds either.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs on `main` and here.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | A copy of the spec whose route holds each later poll until the page closes, 5 times and then 20, at `main` and here | `main`: every try ended in the error, 24 in the case's teardown and 1 outside any case, which left the next case unrun. Here: every try passed, no error outside a case. |
| Linux x64 | The same, each part of the fixture's line removed alone, 3 or 2 times | Each failed every try. |
| Linux x64 | `update-command.spec.ts --repeat-each=30`, 2 workers, then 1 worker, retries off | 90 of 90 passed each time, no error outside a case. |
| Linux x64 | The CI job's command, `npm run test:ui:e2e`, 2 workers, CI's one retry | 95 passed, none failed, 1 flaky: `rule-sheet.spec.ts:157`, a case of `main` with no route, whose first try clicked before History drew. |

**Sources.** The branch at c95d20f012 and its diff against `main` 9b91ea0d97, read on 1 December 2026; runs on a 16-core Linux x64 machine; #1283 for the runs at `main` on 30 November.

</details>
