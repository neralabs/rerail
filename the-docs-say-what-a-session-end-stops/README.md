# The docs say what a session's end stops and how long

For [pull request #1380](https://github.com/neralabs/rerail/pull/1380), head d9a52085c0. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Does the in-session page now say that a session's end stops a running check, which records no finding, and gives Claude Code's 1.5 s?**

**We recommend:** approve it: each sentence says what `main` does, and 7 of 7 sessions on Linux and 12 of 12 on Windows that ended during a check recorded no finding.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 2 lines in 1 file: 0 ship, 2 are the tests it changes, 0 are other tests and text | Reviewer. Docs alone, no high-risk path: the automated reviewer may approve. | Nothing. No CI run at this head yet. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A stopped check | A recorded finding stays _(docs)_ | A stopped check records none _(the issue's runs)_ | Closes the gap. |
| The end hook's time | Up to 30 s _(docs)_ | Claude Code gives 1.5 s _(the issue's runs)_ | Closes the gap. |

Found on 2 December 2026: the built Claude Code hook and a real daemon, sessions ended during a check, on two systems.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A stopped check | `docs/in-session-surfaces.md`, "When a steer arrives": "the steers that session still owes the agent are dropped, those of checks still running included ... a finding already recorded stays on the dashboard's session timeline". | `closeSession` (`src/runtime/runtime.ts`) keeps nothing the session owes at an end (`#owedAtClose`) and calls `interrupt()` on the session's code-rule bridge, which stops its checks; an interrupted audit carries no finding. |
| The end hook's time | `docs/in-session-surfaces.md`, "When a steer arrives", the paragraph's last sentence. | The 30 s are a hook's own wait for a busy Rerail. `claudeUserSettings` (`src/setup/harness-registration.ts`) writes no `timeout`, so Claude Code's 1.5 s applies; Rerail's end hook answered in 0.14 to 0.29 s on Linux and 0.21 to 1.57 s on Windows. |

</details>

## 3. Where to look

1. **Read first**, 2 min: `in-session-surfaces.md`: the paragraph on a session's end, under "When a steer arrives". Does each sentence say what a person meets when a session ends during a check?

**Then skim**, 1 min: Nothing else changes: no code, test or release note.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Session end, low risk: independent review does not hold yet, Windows 11: no new failure holds with a limit. CI at this head holds with a limit for every change.">

One docs change, low risk, no high-risk path.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Session end | independent review | No independent review of this head yet. |
| Session end | Windows 11: no new failure | The session runs ran on Windows 11 at `main`; Claude Code's own limit was measured on Linux only. |
| Session end | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. |

</details>

## 5. The changes

**What a session's end stops**, low risk: Said: the end hook waits 30 s. Now: Claude Code's own limit, and a stopped check records nothing.

<details><summary><b>6. The decisions</b></summary>

**Should the docs say the finding is lost, or should the code keep it?**

**We chose** The docs, as the issue asks: they say what `main` does today, and the code change is the maintainers' call. **Would change our mind:** A maintainer who wants a check the end stops to finish in the daemon and record its finding.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| The docs say what the end stops **(chosen)** | A paragraph true of `main`: a person knows that ending a session during a check loses that check's finding. | One paragraph. | Nothing. |
| Let a stopped check finish in the daemon and record its finding | Log and the session timeline show the finding of the session's last edit. | A code change in how a session closes, and a check that runs on after its session ended. | Nothing a person sees; the daemon works on for a session that is over. |
| Keep the steer for a resume | A resume under the same id gets the steer, as a session whose memory is freed does. | A code change in what a session's end keeps. | Nothing, where a steer whose file changed since is dropped, as for a freed session. |

**Evidence.** The issue's runs at `main` 89eb56882d: the built Claude Code hook and a real daemon, Linux x64 and Windows 11, 7 of 7 and 12 of 12 sessions ended during a check recorded no finding.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing has to merge first. #1375 changes a line two above this paragraph; Git merges the two cleanly in either order.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified</summary>

1. **Claude Code on Windows** its end hook limit was measured on Linux only.
2. **macOS** never ran.
3. **Other coding agents** the end of a Codex, Cursor, OMP or Pi session was read in the code, not run.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "How you tested it" holds the runs at `main` and the checks at this head.

| Where | What ran | Result |
|---|---|---|
| Both | The built Claude Code hook and a real daemon at `main` 89eb56882d, sessions ended during a check of the Python pack | Linux x64: 7 of 7 recorded no finding; Windows 11: 12 of 12, 4 of them after the turn end's 15 s wait. |
| Linux x64 | Claude Code 2.1.322, `claude -p` against a stand-in API, a 9 s `SessionEnd` hook | No `timeout`: SIGTERM 1.5 s after the hook started, 3 of 3; `"timeout": 60`: the hook ran its 9 s, 3 of 3. |
| Linux x64 | The pre-commit check and `npm run check:reference` at this head; CI's test selection | Passed; 0 differ; 0 of 600 test files, prose alone, no Windows shard. |

**Sources.** The branch at d9a52085c0 and its diff against `main` 697212f6bc, read on 2 December 2026. The issue's runs at `main` 89eb56882d, which differs from 697212f6bc in release notes and three docs pages only.

</details>
