# A feedback note goes on the steer it answers

For [pull request #1379](https://github.com/neralabs/rerail/pull/1379), head 2e422aca15. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May a `rerail feedback` note go on the last steer of its rule that reached the agent before it, as the steer receipts record?**

**We recommend:** approve it: the note then shows on the steer the agent read and declined, and a check still running, or finished after that steer reached the agent, no longer takes it.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 85 lines in 5 files: 38 ship, 47 are tests and text | Reviewer. No high-risk path: the automated reviewer may approve. | Nothing. No CI run at this head yet. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A note's steer | A note shows on its steer _(docs)_ | It showed on a later check _(the issue's runs, #1361)_ | Closes the gap. |

Found on 2 December 2026: the built Claude Code hook and a real daemon, each steer held 6 s after its check, on two systems.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A note's steer | `docs/reference.md`, Steer feedback: "The dashboard's History by session shows each note on the steer it answers: the card reads Declined beside Steered, with the agent's reason." | `DECLINED_AUDIT` (`src/runtime/session-store.ts`) took the latest audit of the note's session that steered the rule and started at or before the note. A check starts at the edit and its steer goes out after it finishes, so a later check whose steer had not reached the agent took the note. |

</details>

## 3. Where to look

1. **Read first**, 4 min: `session-store.ts`: `LAST_STEER_SENT` and `DECLINED_AUDIT`. Can an audit whose steer had not reached the agent when the note was written still take the note?
2. 1 min: `operations.ts`: what a note's `auditId` names.

**Then skim**, 3 min: One new API case places a note past three later checks and four receipts that say nothing of its steer; two decline cases give their audits a finish.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Note placement, low risk: independent review does not hold yet. CI at this head holds with a limit for every change.">

One change, low risk, no high-risk path.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Note placement | independent review | No independent review of this head yet. |
| Note placement | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. |

</details>

## 5. The changes

**A note goes on its steer**, low risk: A note shows on the last steer of its rule that reached the agent before it.

<details><summary><b>6. The decisions</b></summary>

**Which time should place a note on a steer?**

**We chose** the audit's finish, bounded by the note's rule's last receipt before it: that steer had reached the agent. **Would change our mind:** The rule engine putting its audit ids on each steer, so a receipt could name the audits it carried.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Finish by the last receipt of the rule before the note **(chosen)** | The note on the steer the agent had read, past a check still running and past one whose steer waited. | One read of the session's receipts per note, and a key probe of each audit it passes. | Nothing on `main`'s paths. A check that finished before an earlier steer's answer but was not in it can still take a later note. |
| Finish by the note's own time | A check still running no longer takes the note, with one condition. | A key probe of each audit it passes. | A check finished with its steer waiting still takes the note: over the issue's run on Linux x64 the note stayed on the second check's card, 5 of 5. |
| The receipt names the audits it carried | Exact placement, with no time bound. | A field on the rule engine's steer, the hook's answer and every receipt. | Nothing, once the engine's owners put audit ids on each steer. |

**Evidence.** Over `main`'s source the new case fails on both systems; at this head it passes. Through the built hook and a real daemon, 5 runs a side: `main`'s placement put the note on the second check's card 5 of 5 on each system, and placing by finish alone did the same on Linux x64; this head put it on the answered steer's, 5 of 5 on each. Every mutant of the new lines fails a case, on both systems.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing merges first: one commit and a merge of `main` 79b70bcfe9; #1295, #1304 and #1364 merge with it with no Git conflict, in any order.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified</summary>

1. **A check finished before an earlier steer's answer** and not in it, its own steer still on its way, can still take a note written after that answer: a receipt names rules, not audits.
2. **Codex, Cursor, OMP and Pi** not run end to end; the placement reads only the database.
3. **macOS** never ran.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "How you tested it" holds the reds, the mutants, the importers and the repeats; "Decisions" holds the options.

| Where | What ran | Result |
|---|---|---|
| Both | `test/api/api-http.test.ts` over `main`'s source and at this head | Over `main`'s source the new case failed on each system; at this head the file passed: 30 cases on Linux x64, and with the importers on Windows 11. |
| Both | The issue's run through the built hook and a real daemon, 5 runs a side | This head: the note on the answered steer's card 5 of 5 on each system. `main`'s placement: on the second check's card 5 of 5 on each. Placing by finish alone, Linux x64: on the second 5 of 5. |
| Both | 30 rounds of `test/api/api-http.test.ts` beside its CI shard neighbours | 30 of 30 on each system. |
| Both | Eight mutants of the new lines | Each fails a case on each system: seven the new case, one the two existing decline cases. |
| Both | The 29 importers and `scrub-cli.test.ts` at this head and over `main`'s source | At this head 519 passed on Linux x64 and 529 on Windows 11, none failed; over `main`'s source only the new case failed, on each system. |

**Sources.** The branch at 7fec05d417 and its diff against `main` 79b70bcfe9, read on 2 December 2026. The description for the runs.

</details>
