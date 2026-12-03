# Hooks: a held-steers file that does not parse no longer stops steers

For [pull request #1405](https://github.com/neralabs/rerail/pull/1405), head 4deed46380. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May a held-steers file that does not parse be read as holding no steers and named once, rather than failing every later hook?**

**We recommend:** approve it: the damage then costs the steers that file held, where it cost every steer for the rest of the session and could quote a steer in `rerail status`.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 215 lines in 10 files: 67 ship, 148 are tests and text | Reviewer. No high-risk path: the automated reviewer may approve it. | Nothing. No CI run at this head yet. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Held steers | Hold steers, say why _(docs)_ | One damaged file stopped every steer _(the issue's runs)_ | Closes the gap. |

Found on 2 December 2026: the built CLI, a real daemon and the Claude Code and Codex hooks over a damaged held-steers file.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Held steers | `docs/reference.md`: "Held steers: `.rerail/sessions/<host>-pending/*.json`, under the hook's session lock." `docs/troubleshooting.md`: the `Hooks:` line names the reason. | `readPending` (`src/harness/hook-adapter.ts`) threw for a file that did not parse, and `routeDeliveries` and `persistPending` call it before they write the file, so each later hook met the same file and lost its steers. |

</details>

## 3. Where to look

1. **Read first**, 4 min: `hook-adapter.ts`: `readPending`, `heldList` and `recordHeldSteersDropped`. Is dropping the file's steers right, and is the file named once without its text?
2. 1 min: The event each caller passes, in `hook-adapter.ts`, `claude-hook-adapter.ts`, `cursor-hook-adapter.ts`, `cursor-transcript.ts` and `cursor-cloud-session.ts`.

**Then skim**, 2 min: The cases in `hook-host.test.ts`, `claude-hook.test.ts` and `cursor-plugin-contract.test.ts`, one paragraph in `docs/troubleshooting.md`, and the release note.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Read as none, low risk: the first five checks hold. CI at this head holds with a limit for every change.">

One change, low risk, no high-risk path.

<details><summary>Each half mark's limit</summary>

| Change | Check | It holds with this limit |
|---|---|---|
| Read as none | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. |

</details>

## 5. The changes

**Damaged held steers cost only themselves**, low risk: A damaged held-steers file is named once, for its hook, and read as holding no steers; the hook goes on.

<details><summary><b>6. The decisions</b></summary>

**What happens to the steers a held-steers file that does not parse held?**

**We chose** Dropped: nothing else keeps them, and a file that does not parse holds no text Rerail can trust. **Would change our mind:** A daemon that keeps the steers it gave until a hook reports them shown.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Read the file as holding none **(chosen)** | Every steer from that hook on reaches the agent; the file is named once. | The steers the file held, once, every agent's of the session. | Nothing: the file's format stays. |
| Read what parses out of it | The steers before a cut, when the damage is a cut. | Hands the model text the parser refused, as Rerail's words; a hand edit could have written it. | Nothing. |
| Keep the damaged file beside the new one | A person can read what it held. | A file no part of Rerail reads or removes. | Nothing. |

**Evidence.** In the issue's steps with the fix no hook failed after the damage and the steer found after it reached the agent; a mutant that throws again, or reads JSON that is no list as none without naming it, fails a new case.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing merges first; #1274 meets `main`'s own conflict in `hook-adapter.ts`. Main's #1295 and #1382 are merged in, both sides kept.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified</summary>

1. **The damaged file's steers** are lost, every agent's of the session: nothing else keeps them.
2. **A real daemon** never met a damaged file in a Cursor session or a Claude Code subagent; those cases give the daemon's answers.
3. **macOS** never ran.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "How you tested it" holds the reds, the mutants, the importers and the repeats; "Decisions" holds the options.

| Where | What ran | Result |
|---|---|---|
| Both | The changed test files over the merge of `main` c8b7680956, and at `47a2f2897b` | Over the merge's source the Claude Code subagent case failed on each system (event `Stop`), 107 passed; at `47a2f2897b` both files passed on each. |
| Both | The 142 importers that need no pack test data: passed and failed at this head, then over `main`'s source | Linux 3167 and 1, 3154 and 14; Windows 3102 and 1, 3088 and 15. None fails at this head alone. Over `main`'s source the 13 new cases fail; a known load failure on Linux and `show-me.test.ts` on Windows, which CI runs on Linux only, fail on both sides; one daemon timing case failed over `main`'s source alone on Windows while the machine was short of memory. |
| Both | The issue's steps through the built CLI, a real daemon and the built Claude Code and Codex hooks, 5 runs of each damage, at the fix's first commit | Over `main`'s source every later Claude Code hook failed (30 of 30 per damage, Codex 25 of 30) and no steer reached the agent; with the fix none failed, the new steer reached the agent 5 of 5, and the failure log named the file once. |
| Both | Three mutants of the lines the merge of `main` c8b7680956 and the commit after it decide, at `47a2f2897b` | `routeDeliveries` without its hook: 8 failed; Claude Code's `SubagentStop` passing no hook: 1; `holdStopSteers` naming `Stop`: 1; the same on each system. |
| Both | The three changed test files with their CI shard neighbours, 30 rounds at this head | 30 of 30 on each system; no round failed. |

**Sources.** The branch at 937decd24d and its diff against `main` 351f610ac8, read on 3 December 2026. The description for the runs.

</details>
