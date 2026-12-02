# Scrub: a token held as a key or repeated key is redacted

For [pull request #1335](https://github.com/neralabs/rerail/pull/1335), head 5e194dba28. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May the scrubber scrub an object's or map's keys, and `rerail scrub` rewrite a row whose text alone holds a secret?**

**We recommend:** approve it: a token held as a key, or under the first of two equal keys, goes where the same token as a value already goes.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 166 lines in 5 files: 0 ship, 110 run in every test run, 56 are tests and text | Fast. No high-risk path: the automated reviewer can approve. | Nothing. No CI run at this head yet. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| The walk's keys | Tool inputs redacted _(docs)_ | A key kept the token _(the issue's runs)_ | Closes the gap. |
| A repeated key | Findings scrubbed _(docs)_ | The first key stayed _(the issue's runs)_ | Closes the gap. |

Found on 1 December 2026: tool calls through the built hook and a real daemon, and hand-edited rows, on Linux x64 and Windows 11.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| The walk's keys | `docs/threat-model.md` T6: the scrubber covers "stored events (prompts, replies, tool inputs and outputs, errors) ... stored findings". | `scrubValue` walked `Object.entries` and judged each value, never the key. |
| A repeated key | `docs/reference.md`: `rerail scrub` covers event payloads and audit findings. | `JSON.parse` keeps the last of two equal keys, and the scrub judged only the parsed value. |

</details>

## 3. Where to look

1. **Read first**, 4 min: `secret-scrub.ts`: `structureChanges` and `scrubbedStructure`. Is each key judged in `structureChanges` and copied scrubbed in `scrubbedStructure`, with the value judged under the original key?
2. 3 min: `scrub-cli.ts`: `heldOnlyInText`.

**Then skim**, 1 min: The split of `changes` and `scrubbedCopy` moves lines without changing what they do.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Keys, low risk: the first five checks hold. CI at this head holds with a limit for every change.">

Two changes, low risk.

<details><summary>Each half mark's limit</summary>

| Change | Check | It holds with this limit |
|---|---|---|
| Keys | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. |

</details>

## 5. The changes

**Keys and repeated keys**, low risk: A token held as a key, or under a repeated key, goes as the same token as a value does.

<details><summary><b>6. The decisions</b></summary>

**How should `rerail scrub` treat a row whose text alone holds a secret?**

**We chose** Write it again from its parsed value, when that gives other text. **Would change our mind:** A reader that reads the first of two equal keys.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Write it from its parsed value **(chosen)** | The text the store writes now; the earlier key goes. | One text pass per row the walk leaves. | Nothing a reader of these rows sees. |
| Scrub the stored text as text | The secret goes and both keys stay. | The same pass. | The text and its `node:v8` copy part ways, and the repeated key stays. |

**Evidence.** The `rerail scrub` case: the repeated key goes from a payload and from violations, a row the store writes as it is stays, and a second run changes nothing.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing has to merge first: it holds today's `main` 496f702a12; #1313's fix merges with it cleanly, in either order. The fix for #1330 rewrites the linear-time case: Git merges the two cleanly and that file passes at the merge.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified</summary>

1. **Ledger lines and held steers** with a repeated key keep the first value, as at `main`.
2. **Two keys that scrub alike** keep the later one's value.
3. **macOS** never ran.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "How you tested it" holds the reds, the mutants, the importers and the repeats; "Decisions" holds the options.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | The two changed test files over `main` 496f702a12's source | 75 passed, 2 failed (the new cases). |
| Windows 11 | The same over `main` be22412548's source | 74 passed, 2 failed (the new cases), 1 skipped. |
| Both | 30 rounds of both files beside their CI shard neighbours, at this head | 30 of 30 on Linux x64 and on Windows 11. |
| Both | The 57 importers at this head | Linux x64 1,645 passed, 31 skipped; Windows 11 1,658 passed, 18 skipped. |

**Sources.** The branch at 295a9a81eb and its diff against `main` 496f702a12, read on 2 December 2026. The description for the runs.

</details>
