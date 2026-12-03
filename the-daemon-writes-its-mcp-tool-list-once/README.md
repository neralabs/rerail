# MCP: the daemon writes each tool's listing once, not at every tools/list

For [pull request #1404](https://github.com/neralabs/rerail/pull/1404), head 27359ecccf. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May the daemon keep each MCP tool's listing after its first write, and its tests set up the listing and the case's answer checks once?**

**We recommend:** yes; after a daemon's first listing a listing took 9 ms at rest, where `main` writes every schema again each time (357 ms), and the answer stays the SDK's own.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 207 lines in 4 files: 66 ship, 141 are tests and text | Fast. No high-risk path: the automated reviewer can approve. | Nothing. No CI run at this head yet. | 4 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| The `tools/list` answer | Each tool as its HTTP route _(code comment)_ | Schemas written again per listing _(timing lines, #1387)_ | Closes the gap. |

Found on 2 December 2026 in CI at `main` 6e472b11c2, measured on a Linux x64 machine at rest and at a fifth of one core.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| The `tools/list` answer | `src/api/mcp.ts` at `main` 6e472b11c2, the comment on `createRerailMcpServer`: "Every operation becomes one MCP tool with the same id, description, and schemas as its HTTP route". The handler builds a new server for each request. | The SDK's `McpServer` writes every registered tool's input and output schemas with `toJSONSchema` at each `tools/list`. In input form zod asks `isTransforming` of every schema it writes (`zod/v4/core/to-json-schema.js`, lines 117 and 575, zod 4.6.7), walking its whole reachable graph each time; the recursive code-rule schema makes that walk repeat: 303 ms for the input schemas, 45 ms for the outputs. |

</details>

## 3. Where to look

1. **Read first**, 5 min: `mcp.ts`: `mcpToolRegistration`, `toolListing`, `createRerailMcpServer`. Does the kept listing hold every input the SDK's own listing reads from a registration?
2. 1 min: `index.ts`: one export, the registration, for the contract case.

**Then skim**, 4 min: `daemon.test.ts`: the `beforeAll` hook with `mcpClient` and `answerCheck`, `MCP_CASE_CHECKED_TOOLS`, the count case and the contract case; `index.ts` exports the registration.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Kept listing, medium risk: independent review does not hold yet, users lose nothing holds with a limit. CI at this head holds with a limit for every change.">

One change, medium risk: the answer every MCP client reads, held equal to the SDK's own by a case.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Kept listing | independent review | No second reader has checked this head yet. |
| Kept listing | users lose nothing | The contract case holds the daemon's listing equal to what the SDK writes from the same registrations. The test files that reach the changed modules: no new failure on Windows 11 or Linux x64; each failure at the head also fails over `main`'s source (pack test data the machines lacked, and eight cases red on `main` today). |
| Kept listing | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. |

</details>

## 5. The changes

**Each tool's listing written once**, medium risk: Later listings answer from the kept listing; `main` writes every schema again at each one.

<details><summary><b>6. The decisions</b></summary>

**Keep the listing after its first write, or write it ahead into a module?**

**We chose** keep it: later listings answer from it, and no file is written again when a schema or the SDK changes. **Would change our mind:** A zod release whose input form walks each schema once, or a ruling that the first listing must be cheap.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Keep each listing after its first write **(chosen)** | A later listing took 9 ms at rest and 91 ms at a fifth of one core; the answer is what the SDK writes. | The first listing after each daemon start still writes every schema: 245 ms at rest, 3.3 s at a fifth of a core. | Nothing a person gets. |
| Write the whole listing ahead into a generated module | The first listing took 32 ms at rest and 312 ms at a fifth of one core. | A 776 KB module that each change to an operation's schema, summary or method, the code-rule schema among them, and each SDK or zod upgrade must write again. | Pull requests that change a schema fail a case until they run the generator. |
| zod's `reused: "ref"` option | 219 ms at rest for a first listing. | It acts after the walk that costs the time: 3.4 s at a fifth of a core. | The answer is 512 KB with references the SDK does not write. |

**Evidence.** Each way measured in fresh processes, five runs each, at rest and held to 20% of one core, through the SDK's `tools/list` with the daemon's registration: `main` 273 ms and 3,304 ms; kept 245 ms and 3,306 ms, then 9 ms and 91 ms; written ahead 32 ms and 312 ms.

**Compile the MCP case's answer checks in the set-up hook, or in the case?**

**We chose** the hook: compiling them is the test client's set-up, not what the case checks. **Would change our mind:** Output schemas whose checks compile in a small part of the case's limit; then the hook would only list.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| The hook lists and compiles the two checks **(chosen)** | The MCP case alone at a fifth of one core passed 30 of 30, six at once, at 690 to 1,512 ms. | The hook names the two tools whose answers the case checks and takes 8.0 to 8.5 s there. | Nothing a person gets: the test file alone changes. |
| The hook only lists | The first listing leaves the case. | The case's client compiles the two checks inside its 5 s: 2 of 4 passed one at a time, 0 of 8 four at once. | The case times out on a loaded runner. |
| A longer limit for the case | Nothing measured. | A clock: the case still holds the client's set-up. | Nothing, until a slower runner. |

**Evidence.** The MCP case alone, each run a vitest process of its own held to 20% of one core and pinned to one CPU: with the hook compiling the checks 30 of 30 at this head; with the hook only listing 2 of 4 and 0 of 8 at 8167309d2c.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing has to merge first: four commits on `main` 6e472b11c2, with `main` c8b7680956 merged by Git with no conflict. No open pull request changes one of its files.

</details>

<details><summary><b>8. What is not covered</b>: 4 not verified</summary>

1. **The first listing** after each daemon start still writes every schema, as at `main`; zod's walk is the root, outside this repository.
2. **An agent's own checks** an SDK client compiles a check of each answer against the tool's output schema: 3.6 to 4.2 s at a fifth of a core for two tools; its own issue.
3. **Windows timing** the first listing's time on Windows was not measured.
4. **macOS** never ran.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "How it works" holds the root and the measured alternative, "The decisions" the ways measured, and "How you tested it" the red, the mutants and the 30-run loops.

| Where | What ran | Result |
|---|---|---|
| Windows 11, Linux x64 | The three MCP cases over `main`'s source | The count case failed with `expected 294 to be 147` on each system. |
| Windows 11, Linux x64 | Five deciding lines taken out, each alone | Each failed the count case or the contract case on each system. |
| Linux x64 | The MCP case alone 30 times, each run its own process, held to 20% of one core | 30 of 30 passed, six at once, at 690 to 1,512 ms. |
| Windows 11, Linux x64 | The test file 30 times beside its shard neighbours | 30 of 30 passed on each system: each of the 30 runs passed 90 cases on Windows 11 and 217 on Linux x64. |

**Sources.** The branch at 4166519d3e and its diff against `main` c8b7680956, read on 2 December 2026. zod 4.6.7 and the MCP SDK 1.32.2 as installed at the head. The description for the runs and the timings.

</details>
