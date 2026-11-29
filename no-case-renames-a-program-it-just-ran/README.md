# The Windows hook cases rename no program a hook just ran from

For [pull request #1225](https://github.com/neralabs/rerail/pull/1225), head 85ca1478dd. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should the two Windows hook cases set up each state they check as an install of its own, instead of renaming files between hook starts?**

**We recommend:** approve it: no case renames, removes or overwrites a file after a hook has started, every expected value stays, and the case that failed `main` twice no longer waits on Windows to let go.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 59 lines in 1 file: 0 ship, 59 are the tests it changes, 0 are other tests and text | Fast. One test file, no product code. | Nothing. It stands alone on `main` 402d2e38df. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| The fallback checked | The fallback to node.exe from PATH _(a test's name)_ | EBUSY on the rename, twice _(CI runs on `main`)_ | Closes the gap. |

Found on 23 and 28 November 2026: two of `main`'s CI runs on GitHub's Windows runners.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| The fallback checked | `test/setup/harness-registration.test.ts:720` at `main` 402d2e38df; the rename at line 728: `await rename(nodePath, `${nodePath}.gone`);`, the statement after the first start of the hook. | The case renamed the `node.exe` a hook had run from a moment before. Windows may keep a program's file open after its process ends, so the case decided by how soon Windows let go, not by which Node ran the hook. |

</details>

## 3. Where to look

1. **Read first**, 5 min: `harness-registration.test.ts`: `windowsHookEntry` and the two cases after it. Does each install hold exactly the state its old rename made?

**Then skim**, 1 min: Nothing else changes.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. install/state, low risk: independent review does not hold yet. CI at this head does not hold yet for every change.">

One change, low risk: one test file; no product code changes.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| install/state | independent review | The repository's reviewer approved ec54f838ec with one nit, which this head closes; no reader has read this head yet. |
| install/state | CI at this head | GitHub's CI has no result at this head yet. |

</details>

## 5. The changes

**An install per state**, low risk: Under a holder of the just-run `node.exe`, `main`'s case failed 3 of 3; this head passed 3 of 3.

<details><summary><b>6. The decisions</b></summary>

**How does the fallback half get a recorded Node that is gone?**

**We chose** an install whose recorded Node was never written: there is no file for anything to hold. **Would change our mind:** A maintainer who wants the case to follow one install through the change of state, which only a rename shows.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| An install whose recorded Node was never written **(chosen)** | No rename or removal at all; set-up never starts or reads the recorded Node, so it writes the same entry. | A second install in the case. | Nothing the case checked: the same entry, the same start, the same expected values. |
| A copy removed before the install's first start | The same entry. | One line. | It removes a program file written a moment before, which a scan of a new program file could still hold. |
| A rename that tries again on `EBUSY` or `EPERM` | One helper, as `remove-folder.ts` does for removals. | A few lines. | A wait decides the case: a holder slower than the tries fails it again. |

**Evidence.** Set-up starts only `cmd.exe` before it writes the entry and reads the recorded Node's name, never its file (`cmdRunsCommands`, `isNodeExecutable` in `src/setup/harness-registration.ts`). Under the stand-in, this head passed 3 of 3 rounds and each rename or removal put back failed 3 of 3.

</details>

<details><summary><b>7. How it fits</b></summary>

It stands alone on `main` 402d2e38df; Git merges it with `main`. #1197, a draft, changes lines 1739 and 2144 of this file; Git merges the file cleanly.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 1 limit that stays</summary>

1. **The holder in CI** not known: the logs show only the refused rename; the stand-in holds the file as any holder would.
2. **macOS** never ran; these cases run on Windows only.

**Limits that stay**

- Each case's folders are still removed by the file's `afterEach` through `remove-folder.ts`, which tries again while Windows holds a file, as every test here does.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs at `main` and here.

| Where | What ran | Result |
|---|---|---|
| Windows 11 | The fallback case alone at `main`, 200 rounds, a second test run beside it | 0 of 200 failed: our machines never held the file long enough to refuse the rename, so the red comes from the stand-in. |
| Windows 11 | Both cases under a stand-in that holds the recorded `node.exe` after each start, at `main` and here | `main` failed 3 of 3 rounds with the CI error; this head passed 3 of 3. |
| Windows 11 | Two mutants under the stand-in: the rename after a start put back, the removal after a start put back | Each failed 3 of 3 rounds with `EBUSY`. |
| Windows 11 | The whole file at `main` and at 89046e1b3a, with set-up writing the `node` entry it wrote before #656 | The same 18 cases failed on both sides, 77 passed and 41 skipped; the three hook cases fail at the same check. |
| Windows 11 | Set-up writing the `node` entry where the recorded Node is missing or no program, or the launcher is missing, at 89046e1b3a and here | At 89046e1b3a 2 of the 4 later installs passed; here each of the 4 fails at the comparison of the entry. |
| Windows 11 | Set-up writing `cmd.exe` from another folder, SysWOW64, at ec54f838ec and here | At ec54f838ec the three cases passed; here each of the 7 installs fails the comparison of the entry. |
| Windows 11 | The file 30 times at this head, beside its shard neighbours | 30 of 30: 214 passed and 41 skipped a round. |
| Linux x64 | The file at this head, and 30 times beside its shard neighbours | 130 passed, 6 skipped (the Windows cases), as at `main`; 30 of 30. |

**Sources.** The branch at 85ca1478dd and its diff against `main` 402d2e38df, read on 28 November 2026; CI logs of runs 45231357192 and 46199676128; runs on Windows 11 and Linux x64 machines.

</details>
