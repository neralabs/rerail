# Hooks: a damaged file kept between hooks costs only its entries

For the pull request of branch `JeanFrancoisGagne/a-codex-patch-calls-file-that-does-not-parse-costs-only-its-calls`, not opened yet, head 16edf462f1. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May one reader read every file a session's hooks keep and parse, naming damage once without its text, with a check keeping readers on it?**

**We recommend:** approve it: a damaged file then costs only what it held, where today one stops Rerail for the rest of a Codex session and two more are read as empty without a word.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 889 lines in 22 files: 517 ship, 372 are tests and text | Code owner. User-facing text in rerail status; no high-risk path. | Nothing. No CI run at this head yet. | 4 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A. Codex patch calls | Check self-applied patches _(docs)_ | One damaged file stopped every hook _(the new cases)_ | Closes the gap. |
| A. Cursor's two files | Pair failures, give one note _(docs)_ | Damage read as empty, unnamed _(the new cases)_ | Closes the gap. |
| B. The next reader | One reader _(our reading)_ | Readers drift apart _(the row over `main`)_ | Closes the gap. |
| B. The failure log's reason | Say why a hook failed _(docs)_ | The reason quoted the text _(the new case)_ | Closes the gap by naming a `SyntaxError` by its kind. |

Found on 3 and 5 December 2026 in the code of the readers of `<host>-pending/`, then shown by the new cases over `main`'s source.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A. Codex patch calls | `docs/how-rerail-checks.md`: a patch written as a shell heredoc is checked at the next tool call; `docs/reference.md`: a call whose result never comes counts as running until the turn ends. | `openPatches` (`src/hosts/codex/codex-hook-adapter.ts:70` at `main`) parses the file with a bare `JSON.parse` at the start of every hook, before anything writes it again. |
| A. Cursor's two files | `docs/cursor-cloud-agents-prd.md`: CC-9 (an id-less failure takes the latest open match's id) and R3 (the note goes out once per session). | `readCalls` (`cursor-tool-calls.ts:38`) and `readCloudStart` (`cursor-cloud-session.ts:51`) parse in a `try` that returns nothing on any error. |
| B. The next reader | No file at `main` writes it down; #1420 proposes it as a rule. | Each reader picked its own decoder, and no check or type made it use one. |
| B. The failure log's reason | `docs/troubleshooting.md`, `rerail status` says `Hooks run but nothing was recorded`: the line names the reason. | `runHostHook`'s catch (`src/harness/hook-host.ts:215` at `main`) logs any thrown message whole. |

</details>

## 3. Where to look

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, One reader for held files, low risk, 286 lines; B, A check and the log line, low risk, 231 lines. Read first: held-file.ts, check-owned-builtins.mjs, cursor-cloud-session.ts. To skim: 347 lines of tests and 25 lines of two release notes, troubleshooting and privacy lines.">

1. **Read first**, 4 min: `held-file.ts`: `readHeldFile`, `heldValue`, `putInPlace`. Is each damaged file named once, never by its text, and put right as its kind says?
2. **Read first**, 4 min: `check-owned-builtins.mjs`: `FileTexts`, `checkDecode`. Does the row catch a reader written as `main`'s five were?
3. **Read first**, 2 min: `cursor-cloud-session.ts`: `readCloudStart`, `RECORDED_START`. Is a damaged start rightly written back as owing nothing?
4. 3 min: `hook-adapter.ts`, `cursor-transcript.ts`, `cursor-tool-calls.ts`, `codex-hook-adapter.ts`, `index.ts`.
5. 2 min: `hook-failures.ts`, `hook-host.ts`, `event-stream.ts`, `claude-hook.ts`.

**Then skim**, 3 min: The new cases, two release notes, and the lines in `troubleshooting.md` and `privacy.md`.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, One reader, low risk: independent review does not hold yet. B, Check, log, low risk: independent review does not hold yet. CI at this head holds with a limit for every change.">

Two low-risk changes: start with the reader.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| A. One reader | independent review | No review by a second reader of this head yet; the automated reviewer reads it once the pull request opens. |
| B. Check, log | independent review | No review by a second reader of this head yet; the automated reviewer reads it once the pull request opens. |
| A and B | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. One reader for held files**, low risk. Five readers become one: a damaged file is named once, never by its text, and removed or written back.

- **Problem:** A damaged file of waiting patch calls stops every later Codex hook of the session; Cursor's damaged files of open calls and of a cloud start are read as empty without a word.
- **Who meets it:** A person using Codex or Cursor once such a file is left damaged by a crash just after Rerail wrote it, or a hand edit. Rare; no count exists.
- **What it does:** `readHeldFile` reads the file, decodes it by its kind, and for damage writes one hook failure line with its path and fixed words, then removes it or writes back what it reads as. The five readers declare their kind and read through it.
- **Risk:** Low: what a whole file holds is read as at `main`; only damage changes, and each file's put-right has its own case.
- **Check:** Whether removing a list and writing back the cloud start and the transcript mark is right for each file, and whether each line says what its loss costs.
- **Picture:** The reader's new cases: on Linux x64 none of the ten passes over main's source and all ten pass at the head; on Windows 11 the seven of the earlier head, none over main's source and all seven at that head.
- **Method:** The changed test files run once over `main`'s source and once at the head; the cases are those of `codex-hook.test.ts` and `cursor-cloud-hooks.test.ts`, ten at the head on Linux x64 and seven at `e0e43eca74` on Windows 11.

**B. A check and the log line**, low risk. `npm run check` fails a parse of a file's text outside the reader; a parser's error is logged by kind.

- **Problem:** Nothing kept a new reader on the tolerant one, and a hook that threw a parser's error put the text it read into `rerail status`.
- **Who meets it:** A contributor who adds a file a hook keeps; a person whose hook fails on text that does not parse.
- **What it does:** The row `held-files` follows a file's text through each file of `src/hosts/` and `src/harness/` and refuses a `JSON.parse` of it outside `held-file.ts`. `thrownReason` names a `SyntaxError` by its kind for the three catch-alls.
- **Risk:** Low: the check runs in `npm run check` only, and the log line changes for a parser's error alone.
- **Check:** Whether the two exempt functions are right, and whether the hooks' code is the right reach for the row until #1420's answer.
- **Picture:** The row held-files run over main's five readers names all five; run over the head's 388 files of src, it names none.
- **Method:** The row run over the five reader files `main` has and over every file of `src/` at the head, once each.

</details>

<details><summary><b>6. The decisions</b></summary>

**Where are these files read, and what does damage leave?**

**We chose** one reader, a kind per file; lists removed, the start and the mark written back. **Would change our mind:** #1420's answer, if one reader of every record file takes its place.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| One reader in a module of its own, a kind per file **(chosen)** | One rule for every file, and one owner the check names. | A new module; each reader declares its words. | Nothing: the held steers' and the transcript mark's lines keep their words. |
| The list reader in `hook-adapter.ts`, and another for two files | A smaller diff. | Two readers again, and no single owner for the check. | Nothing. |
| Each reader's decode kept, the log line shared | The smallest diff. | Five decoders, the cause #1409 met. | Nothing. |

**Evidence.** Over `main`'s source the new cases fail on both systems; a mutant of each deciding line fails a case on both.

**Where does the rule that keeps readers on it live?**

**We chose** a row of `check-owned-builtins.mjs` over the hooks' code. **Would change our mind:** #1420's answer for a steer rule in `packs/rerail`.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| A row of `check-owned-builtins.mjs` **(chosen)** | `npm run check` fails at once; that check already walks `src/` and resolves `node:fs` names. | Two functions exempt, each with its reason. | Nothing. |
| A check script of its own | A file for the rule alone. | `scripts/check/` holds 25 files, the structure gate's limit for a folder. | The structure gate. |
| A steer rule in `packs/rerail` | Coding agents are told as they write. | It fails nothing, and waits for #1420's answer. | Nothing. |

**Evidence.** The row names `main`'s five readers and none at the head; a reader planted in `src/hosts/cursor/` fails the check's process.

</details>

<details><summary><b>7. How it fits</b></summary>

Merges `main` clean; #1445 and our draft #1274 each meet a Git merge conflict in import or export lines. A step of #1420's design, which keeps the writers, the update state and the stored columns.

This change builds on #1405's reader of held steers, merged, and is a step of #1420's design, which waits on the code owners. Git merges it with main clean; with #1445 it meets a conflict in a test file's import lines, and with our draft #1274 in the harness's export lines; #1438 merges clean.

</details>

<details><summary><b>8. What is not covered</b>: 4 not verified</summary>

1. **What a damaged file held** is lost, as each file's line says.
2. **The check** reads the hooks' code only; other folders stay for #1420.
3. **Windows importers** refused under the test machines' free memory.
4. **macOS, a real Codex or Cursor** never ran.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "How you tested it" holds the reds, the mutants, the importers and the repeats; "Decisions" holds the options.

| Where | What ran | Result |
|---|---|---|
| Both | The changed test files over `main`'s source, then at the head | Over `main`'s source 8 failed, every other case passed, on each system; at the head 220 passed on Linux x64, 219 and 1 skipped on Windows 11. |
| Both | A mutant of each deciding line, each alone | 9 of 9 fail a case on each system. |
| Linux x64 | The 498 unit and 34 integration importers at the head, then over `main`'s source | 10684 passed and 1 failed, then 10676 and 9: the eight new cases and `main`'s own timed-out case; integration 134 and 8 on each side, all a missing OMP executable. |
| Both | The changed test files with their CI shard neighbours, 30 rounds at the head | 30 of 30 on each system, each changed file and each neighbour; no round failed. |

**Sources.** The branch at 16edf462f1 and its diff against `main` 328864acf9, read on 5 December 2026. The description for the runs.

</details>
