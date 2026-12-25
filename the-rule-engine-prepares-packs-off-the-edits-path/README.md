# Prepare each pack's program once, and let edits wait for it

For [pull request #1717](https://github.com/neralabs/rerail/pull/1717), head d5a17bad61bd. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should an edit wait for the daemon's build of its program instead of compiling its own?**

**We recommend:** wait for a running build of a program of 128 rules or more that no worker holds and that runs at the daemon's priority; else compile in the worker.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 4,614 lines in 50 files: 1,959 ship, 3 run in every test run, 2,652 are tests and text | High risk. Review the CLI and pack installation. | Review. Main 843fafcc3942 merged; check #1718's pool changes. | 4 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A. File-local preparation | Compile once, then check _(main)_ | Each worker compiled again _(#1681)_ | Closes the gap. |
| B. Edit groups | Use prepared programs _(main)_ | Combined program missed _(#1681)_ | Closes the gap. |

Linux tests and first-edit measurements in December 2026.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A. File-local preparation | `src/engine/rr/rr-local-pool.ts:8` says each worker “keeps compiled programs hot”. | No compiled program outlived its worker. Moving the build into installation delayed pack commands. |
| B. Edit groups | `src/engine/rr/rr-local-checks.ts` on main runs an edit with one program of the rules that take its files. | The rules that take a file differ from file to file; a pack's whole active set does not, so the daemon can prepare it. |

</details>

## 3. Where to look

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, Prepare packs off the edit, high risk, 1,066 lines; B, Check edits in prepared groups, high risk, 896 lines. Read first: rule-pack-store.ts, rr-pack-program.ts, rr-local-checks.ts. To skim: 2,642 lines of tests and 10 lines of privacy page, threat model and release note.">

1. **Read first**, 5 min: `rule-pack-store.ts`: `installChecked`. Does a validated installation return without waiting for preparation?
2. **Read first**, 5 min: `rr-pack-program.ts`: `prepareLocalProgram`, `buildingOther` and the refusals. Do the daemon, an opening and an edit share one build, and does a refusal stay with its group?
3. **Read first**, 5 min: `rr-local-checks.ts`: `#checkPrepared`. Does an edit wait only for its own running build, and run only rules that take the file?
4. 25 min: `rr-session.ts`, `rr-child.ts`, `rr-local-pool.ts`, `rr-child-process.ts`, `rr-messages.ts`, `rr-rule-scope.ts`, `rr-budgets.ts` and `rr-checkout-runs.ts`.
5. 20 min: `rr-program-image.ts`, `rr-program-pins.ts`, `rr-checkout-programs.ts`, `rr-preparation-requests.ts`, `daemon.ts`, `check-owned-builtins.mjs` and `pack-compile-checks.ts`.
6. 15 min: `packs-cli.ts`, `packs-calibrate.ts`, `project-cli.ts`, `repository-setup.ts`, `rule-draft.ts`, `repository-operations.ts`, `claude-hook.ts` and `rr-violations.ts`.

**Then skim**, 25 min: Read the first edit, worker reuse and kept-program cases. Test helpers count with tests.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, Preparation, high risk: fails without the fix holds with a limit, independent review does not hold yet, users lose nothing holds with a limit, rules scan: nothing new holds with a limit, Windows 11: no new failure does not hold yet. B, Edit groups, high risk: fails without the fix holds with a limit, independent review does not hold yet, users lose nothing holds with a limit, rules scan: nothing new holds with a limit, Windows 11: no new failure holds with a limit. CI at this head holds with a limit for every change.">

Check first Write delivery separately from the audit. CI passed whole on Linux and Windows.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| A. Preparation | fails without the fix | Medians of 5 at 38c321a412ef against main 843fafcc3942: a first Python edit 19.1 against 37.3 s with the pack prepared, and 30.8 against 30.8 s while it is prepared; no Python finding by Stop on either side. |
| A. Preparation | independent review | A person must review `src/cli/` and `src/setup/rule-pack-store.ts` under REVIEW.md:65,67. |
| A. Preparation | users lose nothing | By the engine's own trace a first Python edit that opened the stored program prepared 0 programs, against 8 with nothing stored; the case fails for an empty store or a copy of another program. |
| A. Preparation | rules scan: nothing new | The rules review at this head: Rerail built from main ran 93 rules: 0 new Steer, Log and complexity findings. |
| A. Preparation | Windows 11: no new failure | CI one test case before this head, run 51735397782, ran and passed the cases on Windows Server 2025, the first Python edit, the preparation lock and the store's moves among them; the times are Linux only. |
| B. Edit groups | fails without the fix | A next Python session's edit is 7.4 against 6.8 s with the pack prepared and 4.9 against 6.4 s after a first edit made during preparation, at 38c321a412ef; a next JavaScript session's edit 1.4 against 2.4 s. |
| B. Edit groups | independent review | A person must review `src/cli/` and `src/setup/rule-pack-store.ts` under REVIEW.md:65,67. |
| B. Edit groups | users lose nothing | A home's first tool call at 38c321a412ef, medians of 12 homes: with the complexity pack 1,230 against 1,308 ms; with one Python rule, 403 against 372 ms, while the start reads the checkout's rules. |
| B. Edit groups | rules scan: nothing new | The rules review at this head: Rerail built from main ran 93 rules: 0 new Steer, Log and complexity findings. |
| B. Edit groups | Windows 11: no new failure | Putting back rr-child.ts's static import of the image module fails rr-child-bundle.test.ts:20. A describing child still starts within 4 ms of main. |
| A and B | CI at this head | Our fork's CI passed whole on Linux and Windows; not macOS. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. Prepare packs off the edit**, high risk. Installing a pack no longer waits for a build; an edit waits for its program's running build.

- **Problem:** The first Python check compiled the pack in each new worker, and Stop sent nothing.
- **Who meets it:** People using installed packs, checkout rules or individually attached rules.
- **What it does:** Commands and setting changes leave the daemon a request. The daemon prepares the pack's program and stores it under the Rerail home, keyed by every input of the program.
- **Risk:** High. Reusing the wrong program could hide a finding.
- **Check:** Hold the build and check the findings before release. Repeat with a stored program. Compare the audit with what Stop sent.
- **Picture:** Median first checks once the daemon prepared, on main and with the change, ten pairs. Python check (ms): 29,300 and 14,700. JavaScript check (ms): 10,700 and 1,400.
- **Method:** Linux x64, ten interleaved pairs at the merge 8f675ea38ece and main 843fafcc3942, the daemon done before the first Write. Median first checks.

**B. Check edits in prepared groups**, high risk. An edit runs its rules in the groups their programs were prepared for.

- **Problem:** A single combined program per language did not match what the daemon prepared ahead.
- **Who meets it:** Every session with installed packs.
- **What it does:** Each installed pack runs as its own group, checkout and attached rules as one. A worker opens the stored program, or prepares the dialects the edit selects, within the deadline of its first check.
- **Risk:** High. A group's failure could drop the other groups' findings.
- **Check:** Run two groups where one stops at its budget and check the other group's findings and each file's source gap.
- **Picture:** Second and third JavaScript checks of a session took 2,000 to 6,528 ms on main and 2,316 to 3,338 ms with the change's worker reuse.
- **Method:** Linux x64, one worker, four JavaScript-family packs. Second and third checks of a session, in milliseconds, on main 24dd7397d5d6 and at 08d728999e91, whose worker reuse is this head's.

</details>

<details><summary><b>6. The decisions</b></summary>

**When should the engine prepare a pack, and should an edit wait for it?**

**We chose** the daemon, once per program; an edit waits for its own program's running build and compiles privately behind another pack's. **Would change our mind:** one compile of each program without putting an edit behind other packs' builds.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| In the daemon, the edit waiting for its running build **(chosen)** | One compile for the first session's edit; installation returns after validation and a request. | The edit waits out the rest of its own build. | Stop still misses the first Python findings with nothing stored. |
| During installation | A successful build leaves a ready program. | The installer waits for locks and native preparation. | Eleven reinstall tests ran out of time with the earlier implementation. |
| In the daemon, the edit never waiting | No edit waits for the daemon. | The first session's edit compiles the program a second time, beside the daemon. | Two compiles of one program on the same cores. |
| In the daemon, the edit waiting in line | One compile of every program. | An edit waits for other packs' builds. | The first JavaScript Write waited 65 s at fec55314c8c1, past Stop, where main delivered both findings. |

**Evidence.** Three pairs at 0182af6a5829 against main 75812009b9be, loads 8.7 to 22.2: a first Python Write once the daemon prepared took 14.0 to 18.1 s (2 of 3 by Stop) against 26.9 to 35.3 s (none); while the daemon prepares 28.7 to 54.9 s against 27.7 to 32.1 s, one preparation against three worker compiles. At fec55314c8c1, waiting in line held a first JavaScript Write 65 s.

</details>

<details><summary><b>7. How it fits</b></summary>

#1718 and #1744 change the same pool and local checks; #1848 and #1875 are merged here; #1673 and #1692 conflict with main. #1716 already gives hooks their lighter loading; this change leaves every hook file as main has it.

This change merges main 843fafcc39, which holds #1848 and #1875. It shares the worker pool with #1718 and #1744.

</details>

<details><summary><b>8. What is not covered</b>: 4 not verified, 5 limits that stay</summary>

1. **First Write** At 38c321a412ef: Python 19.1 against 37.3 s prepared, 30.8 against 30.8 s preparing; at b4c89115f1f1: JavaScript 1.6 against 14.5 s, and 3.6 against 11.1 s preparing (38c321a412ef). No Python finding by Stop.
2. **Windows** Time the first edit on Windows: CI ran its cases there, and every time in this report is from Linux.
3. **Combined performance** The concurrent measurements belong to older builds.
4. **Second session** At 38c321a412ef: Python 7.4 s against 6.8 s once prepared, 4.9 s against 6.4 s after a first edit made during preparation; at b4c89115f1f1: JavaScript 1.4 s against 2.4 s.

**Limits that stay**

- Part of #1681. The compile's own time and the evaluation (#1773) keep the first Python Write past Stop. A worker's first check still has 5 minutes, a later one 60 seconds, and Stop still waits 15 seconds.
- At 281ce5c42875 the 410-rule Ruff program exceeded 512 MiB. The split test uses a smaller selection forced over that bound. It does not measure Ruff ALL.
- Directory scopes and combinations of files can still require compilation. One oversized rule cannot split. A full pool can replace workers. Cross-file rules still prepare in the daemon.
- A missing key, failed publication, busy lock, a build in line behind another pack's, or a missing, evicted, damaged or uncopyable image leaves the worker to prepare its own copy within its first check's deadline, as on main.
- Behind another pack's build the worker compiles a copy the daemon also builds later. Neither a ready image nor a successful audit guarantees delivery by Stop.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The rules review at this head: Rerail built from main ran 93 rules: 0 new Steer, Log and complexity findings.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | Python: ten pairs at the merge 8f675ea38ece with the daemon done, five while it prepares. JavaScript: three pairs each way at 3ea04322628c. Main 843fafcc3942. First Write, Stop, then a second session's Write. | Second session: Python 7.0 vs 5.2 s, JavaScript 1.1 vs 2.3 s. First Write once prepared: Python 16.0 vs 28.6 s, JavaScript 1.3 vs 9.1 s. While preparing: Python 39.4 vs 30.6 s, JavaScript 15.1 vs 8.2 s. Medians; loads 6.7 to 32.6. |
| Linux x64 | Timed packs add at b23d2c1c86d6 against 75812009b9be, three pairs, fresh home, no daemon. | Medians: Python 9,573 vs 9,849 ms, CPU 90.4 vs 95.8 s; four JavaScript packs 3,214 vs 2,972 ms, CPU 19.8 vs 19.8 s. Loads 9.37 to 15.85. |
| Linux x64 | First Write at 6c7efdfdbece against 75812009b9be. Three fresh starts per pack and build. All twelve audits found the expected violations. | Median first checks in ms: Python 28,273 vs 27,110, JavaScript 8,434 vs 10,799. Median Stop responses: Python 15,144 vs 15,254, JavaScript 7,513 vs 9,905. |
| Linux x64 | Changed tests at 3ea04322628c, and the new rules' cases over the source before each | 14 changed files: 260 passed three times; each new rule's case fails over the source before it, and each rule's reversal fails its case at its line. |

**What this report adds to the description**

- **Upgrade from 0.2.7** Git merged #1780 without conflicts. PackStore keeps the invoking core for both catalog reads under the lock. Updates and successor installs keep the selected channel. A failed check restores the prefix. Only successful validation and cleanup leave the preparation request.
- **Describing child** At b23d2c1c86d6 a describing child starts in 72.4 ms against 69.3 ms on main, medians of 20 interleaved starts at load 9.3. Its bundle still imports the image module's Node built-ins at the top.

**Sources.** Diff against main 843fafcc3942 at 3ea04322628c, Linux records, #1681, #1773, #1848 and #1875.

</details>
