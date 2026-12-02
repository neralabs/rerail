# The daemon's MCP case checks only the tools it calls

For [pull request #1368](https://github.com/neralabs/rerail/pull/1368), head e01390d9dc. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May the daemon's MCP tools case compile each answer check when its tool first answers, rather than for every listed tool?**

**We recommend:** approve it: held to 40% of one core, `main`'s case timed out and this head's passed 30 of 30; each structured answer the case gets is still checked, and no product code changes.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 19 lines in 1 file: 0 ship, 19 are the tests it changes, 0 are other tests and text | Fast. Test code only: the automated reviewer's approval merges it. | Nothing. No CI run at this head yet: not pushed. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| MCP tools case | Check the MCP tools _(code comment)_ | Most time on unused checks _(CI and Linux runs)_ | Closes the gap. |

Found on 2 December 2026 after two timeouts in `main`'s CI, by timing each stage of the case under a CPU limit on Linux.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| MCP tools case | `createRerailMcpServer`, `src/api/mcp.ts` at `main` 6010a3f8c1; the case checks it within vitest's default 5 s on Linux. | The SDK client's `listTools()` compiles a check for every listed tool: about 70% of the case's time. |

</details>

## 3. Where to look

1. **Read first**, 3 min: `daemon.test.ts`: `checksCompiledAtFirstAnswer` and the MCP case's client. Is every answer the case gets still checked against its tool's output schema?

**Then skim**, 1 min: The rest of the case is as at `main`.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. MCP case, low risk: independent review does not hold yet. CI at this head holds with a limit for every change.">

One change of test code. Start at the helper the MCP case's client takes.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| MCP case | independent review | No independent review of this head yet. |
| MCP case | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. The commit hook's type-check passes. |

</details>

## 5. The changes

**MCP case compiles checks on use**, low risk: About 70% of the case's time was the client compiling checks for tools it never calls.

<details><summary><b>6. The decisions</b></summary>

**What keeps the case inside 5 s on a slow runner without a longer clock?**

**We chose** doing only the work its checks read: each answer check compiled when its tool first answers. **Would change our mind:** A case that must show every listed tool's output schema compiles, which is a check of the schemas, not of the answers.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Compile at first answer **(chosen)** | The same checks of the same answers, about 40% less work. | A helper of 14 lines in the test file. | Nothing a person has: only test code changes. |
| A longer limit | One edited number. | Nothing to build. | Still a clock, over work no assertion reads. |
| No answer checks | The least work. | Nothing to build. | Drops the check of the answers the case gets. |
| Tool list built once per daemon | A faster `tools/list`, about 23% of the case. | A product change. | Leaves the client's compile, most of the time. |

**Evidence.** Held to 40% of one core, the case took 2,190 ms at the median against 3,686 at `main`; at rest 878 against 1,483.

</details>

<details><summary><b>7. How it fits</b></summary>

It stands alone on `main` 6010a3f8c1. #1295 also changes `test/daemon/daemon.test.ts`, in other cases; Git merges the two with no conflict there.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 2 smaller gaps, 1 limit that stays</summary>

1. **macOS** never ran.
2. **The whole `npm test`** not run at this head; this pull request's CI runs it.

**Smaller gaps**

- **The daemon's `tools/list`** still builds every tool's JSON Schema at each request: 354 ms at rest, once per connection.
- **`api-mcp-caller.test.ts`** lists the tools with the same client; not seen failing, left as it is.

**Limits that stay**

- On Windows every case has 30 s, so the timeout is Linux's.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs at `main` and at the head.

**Sources.** The branch at e01390d9dc, on `main` 6010a3f8c1, and its diff, read on 2 December 2026; runs on Linux x64 and Windows 11 machines.

</details>
