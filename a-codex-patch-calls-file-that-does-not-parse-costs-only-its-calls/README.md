# Hooks: a damaged file kept between hooks costs only its entries

For the pull request of branch `JeanFrancoisGagne/a-codex-patch-calls-file-that-does-not-parse-costs-only-its-calls`, not opened yet, head 2d9de9d1a2. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May one reader handle the five files hooks keep as JSON, with a check for direct parsing elsewhere?**

**We recommend:** approve it: hooks can read past damage without quoting the file. Today one damaged file stops later Codex hooks and two Cursor files fail silently.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 1,109 lines in 23 files: 566 ship, 543 are tests and text | Code owner. User-facing text in rerail status; no high-risk path. | Code owner. User-facing text in rerail status needs approval. | 5 |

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

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, One reader for held files, low risk, 329 lines; B, A check and the log line, low risk, 237 lines. Read first: held-file.ts, check-owned-builtins.mjs, cursor-cloud-session.ts. To skim: 513 lines of tests and 30 lines of two release notes, troubleshooting and privacy lines.">

1. **Read first**, 4 min: `held-file.ts`: `readHeldFile`, `heldValue`, `putInPlace`. Does a locked read name the damage without quoting it, even if the repair fails?
2. **Read first**, 4 min: `check-owned-builtins.mjs`: `FileTexts`, `checkDecode`. Does the row catch a reader written as `main`'s five were?
3. **Read first**, 2 min: `cursor-cloud-session.ts`: `readCloudStart`, `RECORDED_START`. Is a damaged start rightly written back as owing nothing?
4. 3 min: `hook-adapter.ts`, `cursor-transcript.ts`, `cursor-tool-calls.ts`, `codex-hook-adapter.ts`, `index.ts`, `cursor-hook-adapter.ts`.
5. 2 min: `hook-failures.ts`, `hook-host.ts`, `event-stream.ts`, `claude-hook.ts`.

**Then skim**, 3 min: The new cases, two release notes, and the lines in `troubleshooting.md` and `privacy.md`.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, One reader, low risk: the first five checks hold. B, Check, log, low risk: Windows 11: no new failure holds with a limit. CI at this head holds with a limit for every change.">

Two low-risk changes: start with the reader.

<details><summary>Each half mark's limit</summary>

| Change | Check | It holds with this limit |
|---|---|---|
| B. Check, log | Windows 11: no new failure | The four test files passed 30 of 30 rounds with their neighbours on Windows 11 at `58ad8ac16a`. The late Claude Code session-end case is skipped on Windows. |
| A and B | CI at this head | Upstream CI has not run at this release-note head. The existing Linux and Windows repeats stand for it. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. One reader for held files**, low risk. Five readers become one; a hook names damage and can read past a refused repair.

- **Problem:** A damaged file of waiting patch calls stops every later Codex hook of the session; Cursor's damaged files of open calls and of a cloud start are read as empty without a word.
- **Who meets it:** A person using Codex or Cursor once such a file is left damaged by a crash just after Rerail wrote it, or a hand edit. Rare; no count exists.
- **What it does:** Under the session lock, `readHeldFile` names a damaged file by path and tries to remove or replace it. If it stays damaged, the next hook to read it under the lock names it again. A hook without the lock leaves it alone.
- **Risk:** Low: healthy files keep their formats, and the tests cover refused removals and rewrites as well as successful ones.
- **Check:** Should each list be removed, and the cloud start and transcript mark written back? Does each line say what the damage costs?
- **Picture:** Linux has sixteen red-to-green reader cases across two comparisons. Windows has thirteen with a recorded red; all sixteen pass on both systems at 58ad8ac16a.
- **Method:** Ten Linux cases, seven with a Windows red, compare against `main` at the earlier heads. Six review cases compare against `16edf462f1` on both systems. All sixteen pass at `58ad8ac16a`.

**B. A check and the log line**, low risk. The check flags all five old readers; the three catch-alls log parser errors without the input.

- **Problem:** Nothing kept a new reader on the tolerant one, and a hook that threw a parser's error put the text it read into `rerail status`.
- **Who meets it:** A contributor who adds a file a hook keeps; a person whose hook fails on text that does not parse.
- **What it does:** The `held-files` row flags `JSON.parse` when it can trace the text to a file read within a hook module outside `held-file.ts`. `thrownReason` reports `SyntaxError` by kind in the three catch-alls.
- **Risk:** Low: the check runs in `npm run check` only, and the log line changes for a parser's error alone.
- **Check:** Whether the two exempt functions are right, and whether the hooks' code is the right reach for the row until #1420's answer.
- **Picture:** The row held-files run over main's five readers names all five; run over the head's 388 files of src, it names none.
- **Method:** One checker run over `main`'s five reader files and one `npm run check` over all 388 source files at the release-note head.

</details>

<details><summary><b>6. The decisions</b></summary>

**Where are these files read, and what does damage leave?**

**We chose** one reader that tries to remove damaged lists or rewrite the start and mark. **Would change our mind:** #1420's answer, if one reader of every record file takes its place.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| One reader in a module of its own, a kind per file **(chosen)** | One rule for every file, and one owner the check names. | A new module; each reader declares its words. | Nothing: the held steers' and the transcript mark's lines keep their words. |
| The list reader in `hook-adapter.ts`, and another for two files | A smaller diff. | Two readers again, and no single owner for the check. | Nothing. |
| Each reader's decode kept, the log line shared | The smallest diff. | Five decoders, the cause #1409 met. | Nothing. |

**Evidence.** The red runs cover the original damage cases. The review cases fail over `16edf462f1` on both systems and cover refused removal and replacement and reads without the lock.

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

It stands alone. Git merges main and #1438 cleanly; #1445, #1447 and #1450 conflict. A step of #1420's design, which keeps the writers, the update state and the stored columns.

Git merges main and #1438 cleanly. #1445 conflicts in imports, #1447 in nine files, and #1450 in declaredModule. This change builds on #1405 and takes one part of #1420.

**Where the open changes meet.** #1445 and this change keep both sets of Codex test imports. With #1447, keep the shared reader and the scrub rules and writers. With #1450, use one relative-module lookup for both checks; the checker tests merge cleanly.

</details>

<details><summary><b>8. What is not covered</b>: 5 not verified</summary>

1. **What a damaged file held** is lost, as each file's line says.
2. **A file Rerail cannot remove or rewrite** stays on disk. The next locked read names it again.
3. **The check** does not follow text across modules or into rest parameters, or check parses of individual lines.
4. **Importers at this head** ran at earlier commits, not after the release-note edit.
5. **macOS, a real Codex or Cursor** never ran.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "How you tested it" holds the reds, the mutants, the importers and the repeats; "Decisions" holds the options.

| Where | What ran | Result |
|---|---|---|
| Both | Change A: reader cases | Ten red cases on Linux and seven on Windows over main; six more on both over 16edf462f1. All sixteen pass at 58ad8ac16a. |
| Linux x64 | Change B: checker and catch-all | Four checker cases and three catch-all cases pass at 58ad8ac16a. The late Claude Code case skips on Windows. |
| Linux x64 | Importers at e0e43eca74 and over main | 10,684 passed and 1 failed at e0e43eca74; 10,676 and 9 over main. Integration: 134 passed, 8 missing OMP on each side. |
| Windows 11 | 497 importers at ea3df18fea and over main | 10,543 passed, 302 skipped, none failed; over main 10,524 passed, 302 skipped, 19 failed. Sixteen lacked an export; one also fails at main. |
| Both | Six changed test files at 58ad8ac16a | 30 of 30 on Linux in fork run 47515876327 without neighbours; 30 of 30 on Windows with neighbours. Only release notes changed since. |

**Sources.** The diff at 2d9de9d1a2 against main 328864acf9, read on 5 December 2026. The description names the commits and cases for each run.

</details>
