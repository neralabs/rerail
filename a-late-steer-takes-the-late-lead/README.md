# A late steer reads as late; every run end waits 15 s

For the pull request of branch `JeanFrancoisGagne/a-late-steer-takes-the-late-lead`, not opened yet, head 19b7df494b. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**May a steer whose check outlasts its wait reach the agent with the late lead, and every agent's run end wait 15 s?**

**We recommend:** approve it: by then the agent's last edit may be another file or none, a steer that rides its own answer keeps the edit's lead, and nothing in OMP or Pi set 10 s.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 334 lines in 9 files: 86 ship, 248 are tests and text | Reviewer. No high-risk path: the automated reviewer may approve. | Nothing. No CI run at this head yet. | 5 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A late steer's lead | Late findings get the late lead _(docs)_ | They kept the edit's lead _(the issue's runs)_ | Closes the gap. |
| Run-end wait | One wait as a run ends _(maintainer)_ | OMP and Pi waited 10 s _(the code)_ | Closes the gap. |

Found on 1 December 2026: the built Claude Code and Codex hooks and a real daemon, a check held past the stop, on two systems.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A late steer's lead | `docs/in-session-surfaces.md`, leads by trigger: "Findings arriving after the agent moved on"; Codex: a turn-end steer rides the next hook "led as a late steer". | `#placeSteer` (`src/runtime/runtime.ts`) pended the steer as the check built it; only the experimental digest read `#boundaryPassed`. |
| Run-end wait | A maintainer's comment on this pull request: "Worth aligning the wait times across harnesses here as well". | `yieldDeliveries` waited within `NATIVE_EDIT_CHECK_MS`, a tool result's cap; no limit of OMP's or Pi's set it. |

</details>

## 3. Where to look

1. **Read first**, 4 min: `runtime.ts`: `#placeSteer`, `#leadLateOncePassed`, `RUN_END_WAIT_MS` and `yieldDeliveries`. Does a steer placed while its boundary waits keep the edit's lead, and does every run's end wait alike?

**Then skim**, 2 min: Four cases expect the late lead past a wait, two read it after a stop's wait, and ten read each agent's run end at 12 s.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Late lead, low risk: users lose nothing does not hold yet. CI at this head holds with a limit for every change.">

One change, low risk, no high-risk path.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Late lead | users lose nothing | No independent review of this head yet. |
| Late lead | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. |

</details>

## 5. The changes

**Late lead, one run-end wait**, low risk: A late steer opens `Rerail finished checking your earlier edits after you moved on:`; every run's end waits the same.

<details><summary><b>6. The decisions</b></summary>

**Where should a steer get the late lead?**

**We chose** At placement in the runtime, by the boundary that waited for its edit, for every coding agent. **Would change our mind:** A coding agent whose next answer after a passed boundary still belongs to the same edit.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| At placement, by `#boundaryPassed` **(chosen)** | One place for every coding agent; the ledger keeps the late lead. | One check of the metadata and two counters per steer. | Nothing: a steer that rides its answer keeps the edit's lead. |
| In each host adapter | A steer's lead decided where it is carried. | Five adapters. | An adapter cannot tell a steer that rode its boundary from one that came after. |
| Where the check ends, in the engine | A steer's lead set once. | A change to the rule engine. | The engine cannot see the agent's boundaries. |

**Evidence.** The new cases fail over `main`'s source with the edit's lead and pass here; mutants fail 6 (relabel dropped), 12 (relabel whatever the boundary) and 8 (guard dropped) cases on both systems.

**Which waits should be one value across coding agents?**

**We chose** The end of the run, one wait in every agent from one constant; the other waits stay. **Would change our mind:** A limit of OMP's or Pi's on the hook that ends their run under the run's wait plus the last model call's.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| 15 s at every run's end **(chosen)** | OMP and Pi get the steers of slower checks before the run ends. | Up to 5 s more at an OMP or Pi run's end that waits for a slow check. | Nothing: no limit of OMP's or Pi's sets the 10 s. |
| 10 s at every run's end | The shorter end. | Claude Code, Codex and Cursor lose the wait set for them. | Their steers of slower checks come after the run. |
| One value at every boundary | One number for a tool result too. | 10 s holds a hook's edit result that long when its check is slow; 1 s moves OMP and Pi steers off it. | The agent's flow, or the steer's place under its edit. |

**Evidence.** Pi's extension runner times no handler; the 30 s limit Rerail's code names for OMP is on `tool_call` handlers; the yield runs no walk and an answer past 10 s comes through the deferred reply. Three mutants fail 2, 2 and 11 cases.

</details>

<details><summary><b>7. How it fits</b></summary>

It holds `main` 351f610ac8: the merge keeps #1397's hook-test comment, with this change's constant; #1379 merges clean. #1327 meets #1295 alone.

</details>

<details><summary><b>8. What is not covered</b>: 5 not verified</summary>

1. **A hook that gave up** a steer placed while it waited still goes to the next event with the edit's lead.
2. **Cursor's stop** a steer found within the stop's wait waits for the next turn with the edit's lead.
3. **OMP's run end after a slow model call** it gets what is left of the 25 s OMP's stop hook gives Rerail, as before.
4. **Within one OMP or Pi run** a check a model call's end found and gave up on can keep the edit's lead at a later model call's end or the run's end.
5. **macOS** never ran.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description is the record: "How you tested it" holds the reds, the mutants, the importers and the repeats; "Decisions" holds the options.

| Where | What ran | Result |
|---|---|---|
| Linux x64 | The OMP and Pi next-run cases over `f88e2c08f1`'s `runtime.ts`, and mutants at `19b7df494b` | Over `f88e2c08f1`'s source both fail with the edit's lead; without the new line they fail, also with 1, 2, 3, 4 or 6 awaits or a turn of the event loop added; the case as `72cf6e3d16` had it passed with 2 to 6. |
| Both | 30 rounds beside CI's shard neighbours: `runtime.test.ts` at `19b7df494b`, the two integration files at `72cf6e3d16` | Each file 30 of 30 on each system, the hook file's subagent cases included; `runtime.test.ts` 69 passed a Windows round. |
| Both | The 262 importers at `72cf6e3d16` and over `main` 351f610ac8's source | None fails at the head alone on either system. Over main's source 14 more fail on each, all this change's runtime cases. |
| Both | The two runtime test files over `main` 06690b2c56's source, and at 7c52dbfc8e | Over `main`'s source 6 failed on each system; at 7c52dbfc8e 61 passed on each. |
| Both | The built hooks and a real daemon, a check held past the stop, over `main`'s source and at 7c52dbfc8e | Over `main`'s source 3 of 3 rounds failed, 24 of 24 cases led as the last edit; at 7c52dbfc8e 3 of 3 rounds passed, 24 of 24 led late; on each system. |
| Both | 30 rounds of `test/runtime/runtime.test.ts` beside its CI shard neighbours, at `284ddfae02` | Windows 11: 30 of 30, 74 passed a round. Linux x64: 30 of 30, 94 passed a round. |
| Both | The 123 importers at `284ddfae02` and over `main`'s source | Linux x64: 2,795 passed at `284ddfae02`, 2,793 over `main`'s source, none failed. Windows 11: 9 failed at `284ddfae02`, 8 at `main`; the head's one more, a hook timing case, passed 5 of 5 more rounds on each side. |
| Both | Three mutants at 7c52dbfc8e | The relabel dropped: 6 failed; the relabel whatever the boundary: 12; the generated-edit guard dropped: 8. |

**Sources.** The branch at 19b7df494b and its diff against `main` 351f610ac8, read on 3 December 2026. The description for the runs.

</details>
