# Rule packs: a broken installed-packs list is named without its text

For [pull request #1373](https://github.com/neralabs/rerail/pull/1373), head 2d52d0e0f9. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May a broken installed-packs list be named `<file> cannot be read: it is no JSON`, never with the parser's message?**

**We recommend:** approve it: the parser's message copied the list's characters, such as the folder a pack came from, into `daemon.log`, the daemon's API and the support bundle; the line still names the list and the pack.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 102 lines in 7 files: 31 ship, 71 are tests and text | Reviewer. No high-risk path: the automated reviewer may approve it. | Nothing. No CI run at this head yet. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Why packs are out | Say why a pack is left out _(docs)_ | The reason quoted the list _(the issue's runs)_ | Closes the gap. |

Found on 1 December 2026: the built CLI and a real daemon over a damaged packs list, on Linux and Windows.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Why packs are out | `docs/rule-packs.md`: "If that `package.json` is missing or unreadable, every pack on disk is reported that way, with why, not as no packs." | `readRecorded` (`src/engine/catalog/rule-catalog.ts`) gave the error's message for any failure but a missing file, and for a list that does not parse that is the `SyntaxError`'s, which V8 writes with the characters around the bad byte. |

</details>

## 3. Where to look

1. **Read first**, 3 min: `rule-catalog.ts`: `readList` and `readRecorded`. Does a list that does not parse get the fixed reason, and an unreadable file keep its own?

**Then skim**, 2 min: One case each where the reason lands: the catalog, `rerail packs list`, `GET /api/rule-packs` with `rule_packs_list`, and the support bundle; one sentence in `docs/rule-packs.md`; the release note.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Fixed reason, low risk: the first five checks hold. CI at this head holds with a limit for every change.">

One change, low risk, no high-risk path.

<details><summary>Each half mark's limit</summary>

| Change | Check | It holds with this limit |
|---|---|---|
| Fixed reason | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. |

</details>

## 5. The changes

**A fixed reason, never the list**, low risk: A pack a broken list leaves out reads `<file> cannot be read: it is no JSON`.

<details><summary><b>6. The decisions</b></summary>

**What should the reason say for a list that does not parse?**

**We chose** `<file> cannot be read: it is no JSON`, the same three words a stored list gets. **Would change our mind:** A maintainer preferring the shorter `<file> is no JSON`.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| `<file> cannot be read: it is no JSON` **(chosen)** | One sentence for every failure but a missing file, and #1312's words. | Three words more than the shortest form. | Nothing a reader parses: no document or script quotes the message. |
| `<file> is no JSON` | A shorter line. | A sentence of its own. | Nothing. |
| `<file> cannot be read` alone | No reason to keep in step. | A file that does not parse reads like one that cannot be opened. | The words that tell the two apart. |

**Evidence.** The new cases fail over `main`'s source with the list's characters in the line, and pass here; a mutant that puts the message back fails them.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing has to merge first: it holds today's `main` fa99865d40; #1295, #1304, #1317 and #1322 merge with it cleanly, in any order.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified</summary>

1. **Lines written earlier** stay in `daemon.log` and in earlier support bundles with their quote.
2. **A list of another shape** still reads as listing no pack, with no reason, as at `main`.
3. **macOS** never ran.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "How you tested it" holds the reds, the mutants, the importers and the repeats; "Decisions" holds the options.

| Where | What ran | Result |
|---|---|---|
| Both | The four changed test files over `main` fa99865d40's source, and at this head | Over `main`'s source 4 failed on each system (Windows 11 250 passed, Linux x64 251 passed); at this head Windows 11 254 passed, 1 skipped, Linux x64 255 passed. |
| Linux x64 | The issue's steps through the built CLI and a real daemon, 5 runs | Over `main`'s source 9 characters of the list in `daemon.log`, `rerail packs list`, `GET /api/rule-packs` and the bundle file, 5 of 5; at this head none, with the fixed reason. |
| Both | Two mutants at this head | Each failed the 4 cases on each system. |
| Both | The importers at this head and at `main` | Windows 11, 32 files: 1,957 passed at this head, 1,954 at `main`. Linux x64: 1,959 passed at this head, 1,956 at `main`. None failed. |
| Linux x64 | 30 rounds of the four changed files beside their CI shard neighbours, at this head | 30 of 30 rounds; each of the twelve files passed in every round. |

**Sources.** The branch at 2a638cd58d and its diff against `main` fa99865d40, read on 2 December 2026. The description for the runs.

</details>
