# A steer that comes after its edit's answer is led as late

For [pull request #1375](https://github.com/neralabs/rerail/pull/1375), head 7951536ca7. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May a steer whose check ends after the answer that waited for it reach the agent with the late lead the docs give it?**

**We recommend:** approve it: by then the agent's last edit may be another file or none, and a steer that rides the answer that waited for it keeps the edit's lead.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 68 lines in 4 files: 16 ship, 52 are tests and text | Reviewer. No high-risk path: the automated reviewer may approve. | Nothing. No CI run at this head yet. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A late steer's lead | Late findings get the late lead _(docs)_ | They kept the edit's lead _(the issue's runs)_ | Closes the gap. |

Found on 1 December 2026: the built Claude Code and Codex hooks and a real daemon, a check held past the stop, on two systems.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A late steer's lead | `docs/in-session-surfaces.md`, leads by trigger: "Findings arriving after the agent moved on"; Codex: a turn-end steer rides the next hook "led as a late steer". | `#placeSteer` (`src/runtime/runtime.ts`) pended the steer as the check built it; only the experimental digest read `#boundaryPassed`. |

</details>

## 3. Where to look

1. **Read first**, 3 min: `runtime.ts`: `#placeSteer` and `#leadLateOncePassed`. Does a steer placed while a boundary waits for its edit keep the edit's lead in every coding agent?

**Then skim**, 2 min: Four cases now expect the late lead past a wait; two new cases read it after a stop's 15 s; one case ends its check once the stop waits.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Late lead, low risk: independent review does not hold yet. CI at this head holds with a limit for every change.">

One change, low risk, no high-risk path.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Late lead | independent review | No independent review of this head yet. |
| Late lead | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. |

</details>

## 5. The changes

**Late steers take the late lead**, low risk: A steer placed after its edit's answer opens `Rerail finished checking your earlier edits after you moved on:`.

<details><summary><b>6. The decisions</b></summary>

**Where should a steer get the late lead?**

**We chose** At placement in the runtime, by the boundary that waited for its edit, for every coding agent. **Would change our mind:** A coding agent whose next answer after a passed boundary still belongs to the same edit.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| At placement, by `#boundaryPassed` **(chosen)** | One place for every coding agent; the ledger keeps the late lead. | One check of the metadata and two counters per steer. | Nothing: a steer that rides its answer keeps the edit's lead. |
| In each host adapter | A steer's lead decided where it is carried. | Five adapters. | An adapter cannot tell a steer that rode its boundary from one that came after. |
| Where the check ends, in the engine | A steer's lead set once. | A change to the rule engine. | The engine cannot see the agent's boundaries. |

**Evidence.** The new cases fail over `main`'s source with the edit's lead and pass here; mutants fail 6 (relabel dropped), 12 (relabel whatever the boundary) and 8 (guard dropped) cases on both systems.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing has to merge first: it holds today's `main` 1c0318e29b; #1295 and #1327 merge with it with no Git merge conflict, in either order.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified</summary>

1. **A hook that gave up** a steer placed while it waited still goes to the next event with the edit's lead.
2. **Cursor's stop** a steer found within the stop's wait waits for the next turn with the edit's lead.
3. **macOS** never ran.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "How you tested it" holds the reds, the mutants, the importers and the repeats; "Decisions" holds the options.

| Where | What ran | Result |
|---|---|---|
| Both | The two runtime test files over `main` 06690b2c56's source, and at 7c52dbfc8e | Over `main`'s source 6 failed on each system; at 7c52dbfc8e 61 passed on each. |
| Both | The built hooks and a real daemon, a check held past the stop, over `main`'s source and at 7c52dbfc8e | Over `main`'s source 3 of 3 rounds failed, 24 of 24 cases led as the last edit; at 7c52dbfc8e 3 of 3 rounds passed, 24 of 24 led late; on each system. |
| Both | 30 rounds of `test/runtime/runtime.test.ts` beside its CI shard neighbours, at this head | Windows 11: 30 of 30, 74 passed a round. Linux x64: 30 of 30, 94 passed a round. |
| Both | The 123 importers at this head and over `main`'s source | Linux x64: 2,795 passed at this head, 2,793 over `main`'s source, none failed. Windows 11: 9 failed at this head, 8 at `main`; the head's one more, a hook timing case, passed 5 of 5 more rounds on each side. |
| Both | Three mutants at 7c52dbfc8e | The relabel dropped: 6 failed; the relabel whatever the boundary: 12; the generated-edit guard dropped: 8. |

**Sources.** The branch at 284ddfae02 and its diff against `main` 1c0318e29b, read on 2 December 2026. The description for the runs.

</details>
