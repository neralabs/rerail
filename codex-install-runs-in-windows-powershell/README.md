# Codex: run the installer in PowerShell on Windows

For [pull request #1594](https://github.com/neralabs/rerail/pull/1594), head 275df4fde7b2. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Do you approve the Codex plugin's install command for Windows PowerShell?**

**We recommend:** approve; other shells keep their command.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 38 lines in 4 files: 13 ship, 25 are tests and text | Code owner. A person must approve the user-facing Codex plugin change. | Nothing. Keep both shell commands at the release version. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Run setup answers | Run each answer as printed _(install skill)_ | PowerShell stops before setup completes _(issue #1446)_ | Closes the gap. |

Reported in #1446 on Windows 11 with the default Codex configuration folder.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Run setup answers | `plugins/codex/skills/install/SKILL.md` lines 15 to 33 give both commands and tell Codex to run the printed answers. | Bare `npx` resolves to `npx.ps1`, which Restricted policy refuses. Setup prints POSIX answers unless it receives `--powershell`. |

</details>

## 3. Where to look

1. **Read first**, 2 min: `SKILL.md`: choose by shell. Does the skill tell Codex to use the command for its terminal?

**Then skim**, 2 min: The README repeats the commands. The package contract test checks the exact line in each PowerShell fence.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Shell choice, medium risk: rules scan: nothing new holds with a limit, Windows 11: no new failure does not hold yet. CI at this head does not hold yet for every change.">

Start with the shell choice in the install skill.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Shell choice | rules scan: nothing new | The contract test does not run the manual setup shown to ChatGPT users. |
| Shell choice | Windows 11: no new failure | GitHub CI and review by a person are still due. |
| Shell choice | CI at this head | GitHub CI has not run at this head. |

</details>

## 5. The changes

**Choose the install command**, medium risk: Use npm's batch launcher and request PowerShell answers without changing the default execution policy.

<details><summary><b>6. The decisions</b></summary>

**Where should the shell choice live?**

**We chose** Choose by shell in the skill because npm runs before setup. **Would change our mind:** A terminal that cannot identify its shell would need a separate answer.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Choose in the skill **(chosen)** | A launch command and answers for the shell Codex uses. | The skill and README each show two commands. | No change to POSIX setup. |
| Guess the shell in setup | Could choose a format after setup starts. | Guess which shell invoked setup, even when Windows runs Git Bash. | Cannot fix the earlier npm script rejection. |

**Evidence.** Issue #1446 and the Windows shell replay show the launcher rejection and the separate answer parse error.

</details>

<details><summary><b>7. How it fits</b></summary>

This stands alone. Release PR #1557 overlaps both Codex documents.

**Combining with the release.** Git merges this change with its base. With #1557, Git reports a merge conflict in the install skill and merges the README. Keep both shell instructions and match their pins to the release version.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 1 limit that stays</summary>

1. **Signed-in Codex** ran the skill's set-up command and the PowerShell allow answer by approval, each exit 0; the run's turn limit ended it before yes, start and status.
2. **PowerShell 7** was not found on PATH or in the standard install folders on either Windows machine checked. No test ran in that edition.
3. **GitHub CI** has not run at this head.

**Limits that stay**

- The fix covers the default Codex configuration folder. It does not change relocated CODEX_HOME handling, uninstall or Cursor.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

See How you tested it in the pull request description.

| Where | What ran | Result |
|---|---|---|
| Windows PowerShell 5.1 | Packed setup with the plugin's commands | Both old errors reproduced. The fixed command and three printed answers exited 0 under Restricted policy. Status confirmed daemon health and setup registered five hook events. |
| Linux x64 and Windows 11 | Plugin package contract file | 10 cases passed on each system. On Linux both new cases failed against main's documents. An independent change from setup to Setup in each document failed its corresponding case. |
| Git | Trial merges | Clean against main. Release PR #1557 has a merge conflict in the install skill and merges the README cleanly. |

**Sources.** Issue #1446, the Codex install skill and README, setup's answer formatter, and the Windows installer replay.

</details>
