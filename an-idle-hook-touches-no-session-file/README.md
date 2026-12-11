# Idle tool hooks skip session file work after a daemon answer

For [pull request #1622](https://github.com/neralabs/rerail/pull/1622), head 29e425fd6ebb. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Can a Claude Code or Codex hook skip its session lock when the daemon answers an idle tool call?**

**We recommend:** skip the lock only when there is no steer work, no competing hook may be writing a steer, and no other session state needs updating.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 532 lines in 6 files: 264 ship, 268 are tests and text | Standard. No hook output change intended. | Windows timing. Measure the hook on a laptop with Defender enabled. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Idle tool hook | Protect held steer order _(our reading)_ | Five operations on an idle hook _(built hook probe)_ | Closes the gap. |

11 December 2026, built hooks and a real daemon on Linux x64.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Idle tool hook | On main, the hook releases its session lock during ingest and takes it back before returning to the adapter. | The hook takes the lock on entry, retakes it after ingest, and tries to remove an absent pending file. |

</details>

## 3. Where to look

1. **Read first**, 3 min: `src/harness/hook-adapter.ts`: take the lock before returning the reply. Does a waiting hook take the lock before the adapter gets the reply?
2. 2 min: `src/harness/hook-host.ts`, `src/hosts/claude/claude-hook-adapter.ts`, `src/hosts/codex/codex-hook-adapter.ts`.

**Then skim**, 1 min: The idle cases count operations on the session paths and check the exact hook reply and tool event.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Session lock, medium risk: rules scan: nothing new does not hold yet, Windows 11: no new failure does not hold yet. CI at this head does not hold yet for every change.">

Read the lock decision at the daemon answer first, then the exact replies of the parallel cases.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Session lock | rules scan: nothing new | Windows laptop timing with Defender enabled remains open. |
| Session lock | Windows 11: no new failure | The earlier 19-case file passed 30 of 30 runs on each system at 1f5f127e91. The added EPERM case requires new repeats on both systems. |
| Session lock | CI at this head | The earlier file passed 30 of 30 on both systems. The updated file's repeats and the pull request's own CI are due. |

</details>

## 5. The changes

**Lock before returning steer replies**, medium risk: With no steer work or competing writer, each tested hook skipped five file operations.

<details><summary><b>6. The decisions</b></summary>

**When should a hook take its session lock?**

**We chose** When the daemon answers if a steer is new, held, or may be waiting on a writer. **Would change our mind:** An observed change in which call carries a held steer.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Keep eager locking | Each hook takes and retakes the lock. | Four idle lock operations. | No change to main. |
| Wait until routing | No lock on an idle hook. | A later reply can take the held steer. | In both hook tests, the second call carries it. |
| Decide when the daemon answers **(chosen)** | The first reply with held work retakes the lock before routing. | Check for a competing holder before checking the pending file. | No change in the tested call order. |

**Evidence.** Both host tests pause the first call after ingest. They pass only when it carries the steer and the second call returns an empty object.

</details>

<details><summary><b>7. How it fits</b></summary>

Stands alone on main. No open pull request changes these files.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 2 limits that stay</summary>

1. **Windows latency** No hook latency measurement with Defender enabled.
2. **Parallel scheduling** One call order with a steer on disk. The tests do not force publication races, a waiter that skips the owner read, or earlier steers in a multi-event hook.
3. **GitHub CI** The 30-run results cover the earlier test file, not this one. The pull request's own CI and the whole npm test at this head are still due.

**Limits that stay**

- When the daemon cannot take an event, a Codex Read still locks to check for pending patches.
- Cursor keeps eager locking.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

See Before and after for the operation counts, and How you tested it for the exact replies.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | Built hooks with a real daemon | Same empty reply, five fewer file operations per idle hook. |
| Linux x64 and Windows 11 | Focused session lock file | At 909ff72289, 20 passes on each system. Without the Windows EPERM branch, one failure and 19 skipped on each. At 1f5f127e91 over main source, four idle checks fail and both order cases pass. |

**Sources.** Built-hook probe and focused Vitest reports. The file operation counts are not latency estimates.

</details>
