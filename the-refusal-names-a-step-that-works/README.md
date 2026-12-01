# The Node refusal names the step past the launcher

For [pull request #1274](https://github.com/neralabs/rerail/pull/1274), head c0ac4484d3. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**This changes `src/setup/node-version.ts`, a high-risk path in `REVIEW.md`: will a maintainer review and approve it?**

1. Where the launcher runs an older Node it recorded, the message names the hooks' step.

**We recommend:** yes: where the launcher runs an older Node it recorded, every command and the daemon name the hooks' `install --refresh` step, which got past the refusal in every run; #1188 asks whether all should.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 514 lines in 13 files: 200 ship, 314 are tests and text | Person. `src/setup/` is a high-risk path: a person approves. | Nothing. No CI run at this head yet: not pushed. | 1 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| The refusal's remedy | Install Node 24, run it again _(code comment)_ | The same command loops _(runs through the CLI)_ | Closes the gap, changes answer 1. |

Found on 27 November 2026 through the built CLI with a real Node 22 on Linux x64.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| The refusal's remedy | `renderNodeTooOld` in `src/harness/setup-screens.ts` at b2761659ff: "E2: stop before changing anything, name both versions, and say how to fix it." `refuseUnsupportedNode` in `src/cli/cli.ts` prints it for every command but `setup`, which prints it from its own check in `src/cli/setup-cli.ts`; `src/cli/daemon-entry.ts` prints it from the daemon. | The launcher runs the Node set-up recorded while that file is there, whatever `PATH` holds (`[ -x "$NODE" ] \|\| NODE=node`). The message did not tell the launcher's Node from one `PATH` gives, so its remedy started the older Node again. The hooks' line has told them apart since #1179. |

</details>

## 3. Where to look

1. **Read first**, 5 min: `launcher-node.ts`: `recordedNodeStep`, `stepPastLauncher`, `resolvedPath`. Can a Node other than the recorded file ever get the step?
2. 5 min: `node-version.ts`, `setup-screens.ts`, `cli.ts`, `setup-cli.ts`, `daemon-entry.ts`, `hook-adapter.ts` and `index.ts`: the home passed in, the line printed, the sentence moved.

**Then skim**, 4 min: Unit cases for each answer of the check; an integration case that runs the named step in each shell, then the same command again, `rerail setup` included.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. launcher step, low risk: independent review does not hold yet, rules scan: nothing new holds with a limit. CI at this head holds with a limit for every change.">

One change, low risk: only a Node already refused gets a different message. Start at `recordedNodeStep`.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| launcher step | independent review | No independent review of this head yet. |
| launcher step | rules scan: nothing new | The reviewer's rules built from `main` b2761659ff over the diff: every function it adds or edits counts 8 or under, the two at 8 as on `main`. The scan with the published Rerail could not load the rule pack. |
| launcher step | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. The commit hook's lint and type-check pass. |

</details>

## 5. The changes

**The refusal names a working step**, low risk: Runs where the named step gets the same command past the refusal: `main` 0 of 5, here 5 of 5.

<details><summary><b>6. The decisions</b></summary>

**When should the message name the step past the launcher?**

**We chose** only where the running Node is the file the launcher records: exactly where the same command loops. **Would change our mind:** A person told the step who did not need it, or a launcher that falls back on its own.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Where the running Node is the recorded file **(chosen)** | The step exactly where the same command would start the same Node again. | Two `realpath` calls, only once the Node is already refused. | Nothing: every other refusal keeps its words. |
| The same, whether or not the CLI the step runs is there | The same answer while the install is there. | None in the code. | Once the version folders are gone, a step that fails with `Cannot find module`, where `rerail status` (#1187) names set-up through `npx`. |
| Wherever the launcher records a Node, as the hooks decide | The same answer in the case of this issue. | None in the code. | A person who runs `npx` or `node <cli>` on an older Node, with Node 24 recorded, is told the launcher runs a file that is fine. |
| The launcher falls back to `PATH` when its Node is too old | No refusal at all. | The launcher would start Node to read a version, in a shell script and a batch file. | A launcher already written changes only at the next set-up. |

**Evidence.** Through the built CLI on Linux x64 with a real Node 22 at the recorded path, the step got the same command past the refusal in 5 of 5 runs. Unit cases pin that another Node, a recorded Node that is gone, an install whose version folders are gone and no launcher keep the old words.

**Should `rerail setup`, which makes the check in its own output, name the step too?**

**We chose** yes, where the recorded Node runs it: run by `npx` with another Node, set-up keeps its words. **Would change our mind:** Set-up run by `npx` getting a step it does not need.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Set-up names the step where the recorded Node runs it **(chosen)** | `rerail setup` through the launcher gets past the refusal like every other command. | The same check with set-up's own Rerail home. | Nothing: run by `npx` with another Node, set-up's words are byte for byte as on `main`. |
| Set-up keeps its words everywhere | The same message as on `main`. | None in the code. | `rerail setup` through the launcher loops as this issue describes; the installation page says to run it again to connect a coding agent. |

**Evidence.** Through the built CLI on Linux x64 with a real Node 22 at the recorded path, `rerail setup` through the launcher named the step, and after it got past the check, in 5 of 5 runs; at the previous head 0 of 5.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing has to merge first: it holds `main` e5f4ddc4e3 with #1260; the one Git merge conflict, an export line of `src/harness/index.ts`, keeps both sides. #1298 merges cleanly; #1295 has one Git merge conflict in `hook-adapter.ts`, beside the lines this change moves out; the second to land keeps both.

</details>

<details><summary><b>8. What is not covered</b>: 1 not verified, 1 smaller gap, 1 limit that stays</summary>

1. **macOS** never ran; Homebrew's link to the running keg is covered by a Linux case.

**Smaller gaps**

- **#1260's new flags** No case runs `rerail start --cursor-cloud` or `rerail setup --allow-sessions` on the recorded older Node; the Node check comes first in both paths in the code. A case for each in the integration file would show it.

**Limits that stay**

- A person who installs Node 24 at the recorded path itself needs no step; the message names it anyway, and it works there too.

</details>

## 9. What we ask of you

We ask no ruling.

Answer 1 asks no ruling. The direction said on the issue, in the hooks' own words since #1179.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs over `main`'s source and here.

| Where | What ran | Result |
|---|---|---|
| Linux x64 and Windows 11 | The integration case over `main`'s source and here: `rerail status`, `rerail start`, `rerail update`, `rerail packs add`, `rerail daemon start`, `rerail setup` and the daemon's own start, the named step run in `sh`, `cmd.exe` and PowerShell | `main`: fails in every shell, the same command refused again. Here: passes in every shell. |
| Linux x64 | The issue's run through the built CLI and a real daemon with a real Node 22 at the recorded path, 5 runs each, at 02aba469ec | 5 of 5 replaced, 5 of 5 gone and 5 of 5 set-up get past the refusal; over `main`'s source, 0 of 5 replaced. |
| Linux x64 | Each deciding line changed in turn (10 mutants) at 02aba469ec, the changed test files run | Every one fails a case. |
| Linux x64 and Windows 11 | The 54 test files importing a changed module or pinning the message, here and at `main` b2761659ff | Only the new cases fail at `main`; 11 pack cases whose test data is not on the machine fail at both, and one socket case on Windows. Linux x64: 1465 passed here, 1460 at `main`. Windows 11: 1434 here, 1420 at `main`. |
| Linux x64 and Windows 11 | The 36 test files that import `src/harness/index.ts` or `hook-adapter.ts`, or that #1260 and #1229 added or changed, at this head and at `main` e5f4ddc4e3 | No failure here that `main` lacks. Windows 11: 1037 passed here, 1025 at `main`. Linux x64: 1074 passed here, 1061 at `main`; one case of #1260's Cursor cloud file fails at both. |
| Linux x64 and Windows 11 | Each changed test file 30 times at this head, the unit file beside the files before and after it in its CI shard | 30 of 30 for each. |
| Linux x64 | The reviewer's rules built from `main` b2761659ff over the diff | Every function it adds or edits counts 8 or under; the two at 8 count 8 on `main` too. |

**Sources.** The branch at c0ac4484d3 and its diff against `main` e5f4ddc4e3, read on 1 December 2026; runs on Linux x64 machines and Windows 11 machines.

</details>
