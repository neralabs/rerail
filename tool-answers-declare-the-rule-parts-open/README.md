# SDK clients list Rerail's tools with a quarter of the CPU

For the pull request of branch `JeanFrancoisGagne/tool-answers-declare-the-rule-parts-open`, not opened yet, head f6baac8ada. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Code owner: may five MCP tools' output schemas declare the code rule document open at its root, its shape given once by library_rules_upsert's input?**

**We recommend:** yes, once a code owner agrees (asked on #1398 on 4 December, not yet answered); an SDK client's listTools() took 205 ms of CPU against 784 ms at main; the daemon checks each answer whole.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 560 lines in 5 files: 91 ship, 469 are tests and text | Code owner. A code owner's word: it changes what five tools declare. | A code owner's word. It stands on main alone; nothing else needs to land. | 4 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Tool output schemas | Each tool's schemas as its route's _(code comment)_ | Clients compile one grammar five times _(client runs, #1398)_ | Closes the gap. |

Found on 2 December 2026: an SDK client against a real daemon on Linux x64, at rest and at a fifth of a core.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Tool output schemas | `src/api/mcp.ts` of `main`, `createRerailMcpServer`: "Every operation becomes one MCP tool with the same id, description, and schemas as its HTTP route". | The SDK's `Client.listTools()` compiles an Ajv check of every listed output schema, each by itself (`cacheToolMetadata`, SDK 1.32.2). Each of the five outputs wrote the whole code rule grammar, so a client compiled it five times; the five took 194, 125, 121, 116 and 97 ms at rest. |

</details>

## 3. Where to look

1. **Read first**, 4 min: `mcp-output-schema.ts`: `CODE_RULE_DOCUMENT`, `OpenDocumentId`, `toolOutputJsonSchema`, `reachedDefinitions`. Does every answer the daemon sends still pass, and is the daemon's own check of it unchanged?
2. 1 min: `toolListing` in `mcp.ts` writes the output schema through `toolOutputJsonSchema`; `COMPONENTS` in `http.ts` takes `CODE_RULE_DOCUMENT`.

**Then skim**, 5 min: Contract: every keyword above the document is the SDK's own; open document: parts by shape; budgets: 1,750 nodes a tool, 10,400 for all; refusal: a broken rule through the daemon.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Open document, medium risk: Windows 11: no new failure holds with a limit. CI at this head holds with a limit for every change.">

One change, medium risk: what five MCP tools declare to every client.

<details><summary>Each half mark's limit</summary>

| Change | Check | It holds with this limit |
|---|---|---|
| Open document | Windows 11: no new failure | A client checks a code rule in an answer only as an object; the daemon checks each answer whole before it sends it, and answers an error in place of a broken rule. |
| Open document | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. |

</details>

## 5. The changes

**Code rule document open in answers**, medium risk: SDK client's listTools(): 784 to 205 ms of CPU at rest on Linux x64; rule tools 654 to 71 ms.

<details><summary><b>6. The decisions</b></summary>

**How much of the code rule document should a tool's output schema declare?**

**We chose** Nothing past its root: one definition that accepts any object, the shape given once by library_rules_upsert's input schema. **Would change our mind:** An MCP listing with definitions shared by tools, or an SDK client that compiles a check at its first answer.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| The document open at its root **(chosen)** | 205 ms of CPU for listTools() at rest, 71 ms for the five rule tools' checks. | A client checks a rule in an answer only as an object; the daemon still checks it whole. | Nothing a client relied on: every answer accepted before is accepted. |
| Only the recursive parts open | 390 ms for listTools(), 259 ms for the five. | Each rule tool still restates the rest of the grammar. | Nothing. |
| One tool declares it, the others refer to it | Nothing: the SDK's client compiles each tool's schema with no loader of another's. | A reference the client cannot resolve. | listTools() would throw. |

**Evidence.** Each form from a daemon built from its own source over main f7f1feb6de, an SDK client on a 32-thread Linux x64 machine, 5 runs at rest each, medians of CPU; the SDK's client/index.js and ajv-provider.js read for the third.

</details>

<details><summary><b>7. How it fits</b></summary>

It stands on `main` alone, merged at 328864acf9 with no Git merge conflict. One name for the document in both documents. No open pull request changes its files; the trial merge with `main` is clean. The SDK's own compile stays; its report is written, not sent.

</details>

<details><summary><b>8. What is not covered</b>: 4 not verified</summary>

1. **A removed rule field with a default** the daemon's parse fills it in, so its check does not refuse it; the SDK's own listing of main would.
2. **The SDK's compile at each listing** stays: 192 ms here, for every tool, called or not; a report for the SDK's project is written and not yet sent.
3. **Claude Code's own client** not checked whether it compiles every output check at listing; the runs used the SDK's own `Client`.
4. **macOS** never ran.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "How you tested it" holds the measurement, the reds, the mutants, the importers and the repeats; "The decisions" holds the forms measured.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | An SDK client's listTools() at main, with only the recursive parts open, and at the head, each from a build of its own source, 5 runs at rest | Medians of CPU: listTools() 784, 390 and 205 ms; the 36 checks 767, 369 and 192 ms; the five rule tools' 654, 259 and 71 ms. |
| Both | The test file over `main`'s source, and at the head | Over `main`'s source the open document, budget, listing budget and answers cases failed on each system; the contract and refusal cases passed, `main`'s daemon checking each answer too. At the head the file passed (67 of 67 on Linux x64; 64 passed, 3 skipped on Windows 11). |
| Both | Mutants of each deciding line | No output schema registered, or a tools/call handler of the daemon's own: the refusal case failed. One recursive part kept: the open document and contract cases. The definition closed: the answers case failed in the SDK's own client. Bare or annotated: every case passed; with `properties`, `required`, a `$ref` or `anyOf`: the open document case. At b20dcb2683: closed records dropped, the contract case; written out, open document and budget. |
| Windows 11 | 30 runs of the test file at the head beside CI's shard neighbours | 30 of 30, 170 cases passed and 3 skipped in each. Linux x64's 30 run on GitHub's runner before the ready mark. |
| Linux x64 | The test files that reach the changed modules, at b20dcb2683 and over `main` f7f1feb6de's source | At b20dcb2683 125 of 127 files passed and 1 was skipped; one attribution timing case failed once under load, as it did over `main`'s source in 1 of 10 runs. Over `main`'s source this change's three cases failed. Integration 19 of 19 at both. Windows 11 not run: no machine had 16.6 GB free. The list is the same at this head; not run again. |

**Sources.** The branch at 03dfad180e and its diff against `main` 328864acf9, read on 5 December 2026. The description for the runs.

</details>
