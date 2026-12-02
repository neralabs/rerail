# A ledger line that is no JSON no longer stops its session

For [pull request #1360](https://github.com/neralabs/rerail/pull/1360), head fbc11d011a. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Can this merge as the fix of #1305?**

**We recommend:** yes: a session whose ledger holds a whole line that is no JSON opens again after a restart and is checked, and `daemon.log` names the ledger and the line's number, never its text.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 84 lines in 3 files: 47 ship, 37 are tests and text | Low risk. No high-risk path; the automated reviewer and CI decide. | Nothing. It stands alone on today's main. | 4 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Session stops after restart | Session reopens after restart _(test file comment)_ | One bad line stops it _(CLI runs, #1305)_ | Closes the gap. |

Found on 1 December 2026 through the built CLI, a real daemon and the Claude Code hook on Linux x64.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Session stops after restart | `readSessionLedger` in `src/runtime/runtime.ts`: "read back whole each time a daemon opens the session: after an update, a `rerail daemon stop` or a restart" (the test file's header). `readLines` said "A line that is no JSON fails the read". | `readLines` handed each line but the last to `JSON.parse` and let its error out; `#openLedger` did not catch it, so each hook's open failed with a 400. |

</details>

## 3. Where to look

1. **Read first**, 3 min: `runtime.ts`: `readLines`, `lineValue`, `unreadLinesNote`. Is a whole line that is no JSON passed over, and its text kept out of `daemon.log`?

**Then skim**, 2 min: 1 case: a ledger with two such lines opens with its three rules, one note, the file unchanged.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. no-JSON line, low risk: independent review does not hold yet, rules scan: nothing new holds with a limit. CI at this head holds with a limit for every change.">

One change, low risk: a read that failed now reads past one line. Start at `readLines`.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| no-JSON line | independent review | No independent review of this head yet. |
| no-JSON line | rules scan: nothing new | The reviewer's rules built from `main` fa99865d40 over the diff: no new finding; every added or edited function at 5 or less. The published Rerail cannot load `main`'s rule pack. |
| no-JSON line | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. The commit hook's lint and type-check pass. |

</details>

## 5. The changes

**Read past a no-JSON line**, low risk: After a restart the session failed every hook, 5 of 5 runs; now it opens and is checked.

<details><summary><b>6. The decisions</b></summary>

**What does the open do with a whole line that is no JSON?**

**We chose** pass over it, count it, and name the ledger and its first such line once in `daemon.log`. **Would change our mind:** A maintainer's word that such a session must stop and say so in `rerail status`.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Pass over it and name it **(chosen)** | The session opens and is checked; the person can find the line. | The entry on that line is lost to the session. | Nothing a session read before. |
| Fail the open, as at main | Nothing is lost silently. | The session is never checked again; its hooks exit 0. | Every steer for the rest of the session. |
| Cut the ledger at the line | The next read is clean. | Every entry after the line is lost. | Most of the session's record. |

**Evidence.** The changed case opens a ledger holding two such lines and gets its three rules back; a mutant that lets `JSON.parse` throw again fails it with the issue's error.

</details>

<details><summary><b>7. How it fits</b></summary>

It stands alone on today's `main`, merged in with no conflict; #1295 and #1327 also change `runtime.ts` and merge with it cleanly. The fix of #1293 edits another function of `runtime.ts`; Git merges the two cleanly.

</details>

<details><summary><b>8. What is not covered</b>: 4 not verified, 1 limit that stays</summary>

1. **The entry on the line** is lost to the session; the line stays in the file.
2. **A ledger of only such lines** opens as one with no lines.
3. **`rerail status`** does not name the line; `daemon.log` does.
4. **macOS** never ran.

**Limits that stay**

- A key on such a line stays until `rerail scrub` redacts it, which the fix of #1293 makes it do.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs over `main`'s source and at the head, and the issue's runs.

**Sources.** The branch at 193a3ccb62, the fix 32e4a72dd7 and Git's merge of `main` fa99865d40, read on 2 December 2026; runs on Linux x64 and Windows 11 machines at that head and at the fix.

</details>
