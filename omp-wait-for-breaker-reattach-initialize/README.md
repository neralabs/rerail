# Tests: OMP's reattach tests pass when daemon lookup is slow

For [pull request #1627](https://github.com/neralabs/rerail/pull/1627), head a4248dab793c. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Nothing here needs a maintainer's ruling.**

**We recommend:** approve it, since the OMP tests now wait until the mock receives the initialize request, not for a fixed time.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 251 lines in 1 file: 0 ship, 251 are the tests it changes, 0 are other tests and text | Tests only. No installed code changes. | Request arrival. The mock signals when it holds the initialize reply. | 1 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| OMP event accounting | Check event rejection and gap accounting _(existing tests)_ | The test counted requests before initialize arrived _(CI and delay probe)_ | Closes the gap. |

A Linux unit job failed on December 11.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| OMP event accounting | `test/hosts/omp/extension.test.ts` runs these cases through the OMP extension. | The breaker timer starts reattach before daemon routing completes. A count can run before the request reaches the mock. |

</details>

## 3. Where to look

1. **Read first**, 1 min: Held replies in `test/hosts/omp/extension.test.ts`. Does teardown release the reply before shutdown even if initialize has yet to arrive?
2. 1 min: Retry in `test/hosts/omp/extension.test.ts`.

**Then skim**, 1 min: Follow the held replies in the breaker, reload and tool-call cases.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Held reply, low risk: independent review does not hold yet, Windows 11: no new failure holds with a limit. CI at this head does not hold yet for every change.">

All held replies use one mock signal and release.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Held reply | independent review | The new head still needs independent review. |
| Held reply | Windows 11: no new failure | The tests intercept daemon requests. They do not time live daemon lookups. |
| Held reply | CI at this head | The 30-round runs are still due. |

</details>

## 5. The changes

**Wait for the mock daemon**, low risk: Observe initialize arrival and retry. Check the event outcome and count after release.

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

The trial merge with `main` at `0df8f0945d` was clean. No open pull request in the December 11 file list touches the test.

</details>

<details><summary><b>8. What is not covered</b>: 1 not verified</summary>

1. **Real daemon timing** The injected delay checks ordering. It does not measure how often daemon lookup takes that long.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

Issue #1604 records the original count failure followed by a shutdown timeout.

| Where | What ran | Result |
|---|---|---|
| Linux x64, Windows 11 | Old request counts with delayed daemon routing | Both cases failed the count check, then timed out in shutdown. |
| Linux x64, Windows 11 | Full text after a failed attach | Passed without changes to OMP. Late attach and missing retry each failed only the updated test. |
| Linux x64, Windows 11 | Error cause, rebuild flag and poll interval | Accepted the wrapped initialize error, omitted flag and 125 ms poll interval. |
| Linux x64, Windows 11 | Gap recording and tool events | Caught the wrong gap session, early tool return and missing dropped-call count. |
| Linux x64, Windows 11 | Earlier faults retested | Each earlier fault still failed its own assertions. |
| Linux x64 | 11 files selected by CI | 644 tests passed. No importers were left out for Vitest or pack data. |

**Sources.** Issue #1604 and the OMP tests at `e901869a73ff`.

</details>
