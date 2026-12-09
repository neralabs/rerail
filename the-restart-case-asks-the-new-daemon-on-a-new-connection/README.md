# Tests: ask a restarted daemon on a connection of its own

For [pull request #1539](https://github.com/neralabs/rerail/pull/1539), head e406ed6e6659. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should the daemon tests' raw requests open a connection each, so a restarted daemon gets every request meant for it?**

**We recommend:** Yes: pass agent: false in rawRequest, and keep a case that forces a kept connection of the port's earlier server.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 124 lines in 1 file: 0 ship, 124 are the tests it changes, 0 are other tests and text | Person reviews. A test-only change; REVIEW.md decides whether it needs approval. | Audit and Linux rounds. The audit and the Linux rounds come after this draft. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Restart case | Remembered browser resumes _(test name)_ | First request reset _(Windows 11 run)_ | Closes the gap. |

Windows 11 runs of the unit tests failed the restart case with read ECONNRESET; labelled requests showed which connection carried it.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Restart case | test/daemon/daemon.test.ts at e03b4254230d: lets a browser it remembers in after a restart, on the origin it connected on alone. | Node's shared pool sent that request on a connection the stopped daemon had accepted. |

</details>

## 3. Where to look

1. **Read first**, 2 min: daemon.test.ts: rawRequest and the new case. Does the new case force the kept connection the restart case met?

**Then skim**, 1 min: The callers of rawRequest pass daemon.url in place of the daemon.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Own connection, low risk: Windows 11: no new failure holds with a limit. CI at this head does not hold yet for every change.">

Start with rawRequest's agent option; the rest follows it.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Own connection | Windows 11: no new failure | Why Node's pool on Windows 11 still holds the stopped daemon's connection is not explained. |
| Own connection | CI at this head | No pull request CI has run at this commit. |

</details>

## 5. The changes

**Raw requests open their own connection**, low risk: The new case fails without agent: false and passes with it on Linux x64 and Windows 11.

<details><summary><b>6. The decisions</b></summary>

**Where should the fix go?**

**We chose** In the test's raw request helper. **Would change our mind:** A product client that meets the same kept connection.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| agent: false in rawRequest **(chosen)** | Each request reaches the daemon it names. | One connection per request in one test file. | Nothing a person runs. |
| Retry a reset request | The case passes when the pool hands over a dead connection. | A retry count where a fact decides. | It could hide a reset the product meets. |
| Change the daemon | Nothing: the daemon already closes every connection when it stops. | Product code for a test fault. | The dashboard keeps access today. |

**Evidence.** The 120-round loop beside 132 files on Windows 11: 120 of 120 failed at main, 0 of 120 with the change.

</details>

<details><summary><b>7. How it fits</b></summary>

#1448 also changes test/daemon/daemon.test.ts and adds no rawRequest call. The trial merges with main and with #1448 are clean.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 2 limits that stay</summary>

1. **Independent audit** The audit of the tests comes after this draft.
2. **Linux rounds** Linux x64 30 rounds run on GitHub's runner.

**Limits that stay**

- Why Node's pool on Windows 11 still holds the stopped daemon's connection is not explained.
- macOS was not run.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

See How you tested it for the runs and Known test limits for what they do not prove.

| Where | What ran | Result |
|---|---|---|
| Linux x64 and Windows 11 | The new case with and without agent: false at e406ed6e6659 | Fails with the old helper, passes with the change, on both. |
| Windows 11 | 120 restart rounds beside 132 test files at main and with the change | 120 of 120 failed at main; 0 of 120 with the change; 1,320 requests, none on a reused connection. |
| Windows 11 | The changed file and its two CI neighbours at e406ed6e6659 | 186 passed and 3 skipped. |

**Sources.** Diff from e03b4254230d to e406ed6e6659.

</details>
