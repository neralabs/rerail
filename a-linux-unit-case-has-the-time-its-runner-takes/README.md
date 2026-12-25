# Tests: a busy Linux shard no longer times out slow cases

For [pull request #1938](https://github.com/neralabs/rerail/pull/1938), head 6e35d965c29e. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May every system give a case 30 s and a hook 60 s, as Windows does, so a limit bounds a stuck case?**

**We recommend:** approve: one config setting and its comments; only the cases and hooks that set no limit of their own move, and a stuck asynchronous case still fails by name.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 13 lines in 3 files: 0 ship, 11 are the tests it changes, 2 are other tests and text | Bot review. Test config only; no high-risk path. | Nothing. It stands alone and merges with main cleanly. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A case's time limit | A limit above a whole run's time _(config)_ | Linux cases timed out under load _(CI)_ | Closes the gap. |

Found on GitHub's Linux runner in CI run 51667347274, on a change of other test files, and in the two runs #1815 names.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A case's time limit | vitest.config.ts:52-54 at main: Windows got 30 s because a case there takes 2 to 9 s in a whole run. | A Linux shard runs seven files at once on eight cores, and the 5 s default measured that load. |

</details>

## 3. Where to look

1. **Read first**, 2 min: `vitest.config.ts`: `testTimeout`, `hookTimeout`. Does a case or file that sets its own limit keep it?
2. 1 min: `warm-pack-descriptions.ts`: its first comment.

**Then skim**, 1 min: Nothing else changes.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. One limit, low risk: users lose nothing does not hold yet, Windows 11: no new failure holds with a limit. CI at this head holds with a limit for every change.">

Start with `vitest.config.ts`.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| One limit | users lose nothing | No independent review of this head yet. |
| One limit | Windows 11: no new failure | No macOS or Windows 11 run; Windows Server 2025 passed in our fork's CI. |
| One limit | CI at this head | Not run on the pull request's CI yet. |

</details>

## 5. The changes

**Every system gets the same limits**, low risk: A case or hook that sets no limit gets 30 s or 60 s on every system, as on Windows.

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

It stands alone on main. #1744 also changes audit-history.test.ts, in other lines; Git merges it.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 2 limits that stay</summary>

1. **Windows 11** did not run; its limits do not change.
2. **macOS** never ran.

**Limits that stay**

- A case that hangs holds its worker 30 s, not 5 s, before it fails.
- Cases that are slow for their own work stay as slow; #1815's own proposal would make its two cases cheaper.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "Before and after" holds the probes and the limits, "How you tested it" the runs.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | At 2aa46dc6d4af: two probe cases under each config; each case's limit over 132 files under each config; run-folder.test.ts | The 6 s case passes at the head and fails at main; 2,259 limits move from 5 s to 30 s, no other moves; 10 passed, 1 skipped. |
| GitHub's runners in our fork | At this head: the whole CI, run 51700867556; audit-history.test.ts 30 rounds a system | Every job passed; 30 of 30 on Ubuntu 24.04 and on Windows Server 2025. |

**Sources.** The branch and its diff on main 843fafcc3942, read on 24 December 2026.

</details>
