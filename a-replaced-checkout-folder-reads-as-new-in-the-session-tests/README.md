# Tests: replaced checkout folders read as new, by inode or birth time

For [pull request #1806](https://github.com/neralabs/rerail/pull/1806), head 63159462b51d. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Is this test fix ready to merge once CI passes?**

**We recommend:** merge it: the one source change is a constructor argument that only tests pass, with main's read as its default.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 67 lines in 2 files: 26 ship, 41 are tests and text | Bot. One constructor argument, the old read its default. | CI. No other change is needed. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Replaced folder | A replaced folder starts a new process _(a test's name)_ | The test reused inode and birth time _(30 runs, Linux x64)_ | Closes the gap. |

Runs of the session tests on a loaded 16-core Linux x64 machine with ext4, 5 to 18 December 2026.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Replaced folder | `test/engine/rr/rr-checkout-session.test.ts:400` at main: "closes its process and starts another, reading cold, where the checkout's folder was replaced at its path". `src/engine/rr/rr-checkout-session.ts:170`: "What tells the folder at `root` from another made at its path later (a checkout removed and cloned again, or a worktree added where it was): its device, its file id and its birth." | The case removed and remade the folder within milliseconds. On ext4 the next folder can get the inode a removed one freed, and birth times move in 4 ms steps, so both folders had the same device, inode and birth time. A real checkout is made well before a session starts in it, so its replacement gets a later birth time: 40 real worktree and clone replacements at one path got the old inode back, none its birth time. |

</details>

## 3. Where to look

1. **Read first**, 2 min: `rr-checkout-session.ts`: `ReadFolder`, `folderIdentity`, the constructor. Is `statSync` with `bigint` still the default, and do both reads of the folder go through the reader?

**Then skim**, 2 min: The two replaced-folder cases in `rr-checkout-session.test.ts`: the moved-aside case reads the disk; the born-later case gives a reader whose birth time moves 4 ms on.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Replaced cases, low risk: independent review does not hold yet. CI at this head does not hold yet for every change.">

One source file and one test file change: read the reader, then the two cases.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Replaced cases | independent review | No independent review yet. |
| Replaced cases | CI at this head | The pull request's CI has no result yet. |

</details>

## 5. The changes

**Replaced cases and the reader**, low risk: Main's file failed 17 of 30 runs on ext4; here 0 of 30, and a check without birth time fails.

**6. The decisions:** we made no choice here that a maintainer could have made differently.

<details><summary><b>7. How it fits</b></summary>

No open pull request changes either file. The trial merge with main is clean.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified</summary>

1. **No birth time** No case covers a file system that records no birth time, where the folder check reads device and inode alone.
2. **macOS** No macOS run. A maintainer's run on macOS passed main's case 20 of 20.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

Before and after, How it works and How you tested it in the description give these runs.

| Where | What ran | Result |
|---|---|---|
| Linux x64, ext4 | Main's file 30 times, in turn with an earlier version of this branch; the file 30 times at this one | 17 of 30 failed at main, each at this case with `[false, 1]`; 0 of 30 here. |
| Linux x64, ext4 | Each change to Rerail's check alone: the replacement check turned off, the identity without the inode, without the birth time, the reader ignored, the read through `lstatSync` | Turned off: both cases failed 3 of 3. Without the inode: both passed 3 of 3. Without the birth time: the born-later case failed 10 of 10. Reader ignored: the born-later case failed 3 of 3. Through `lstatSync`: both passed 3 of 3. |
| Linux x64, ext4 | 20 worktree and 20 clone replacements at one path of a one-file repository | 40 of 40 got the old inode back, 0 of 40 its birth time; births 4 to 12 ms apart. |

**Sources.** [Issue #1454](https://github.com/neralabs/rerail/issues/1454) and the runs above.

</details>
