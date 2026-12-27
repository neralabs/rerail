# Tests: balance pack files by the cost of their rules

For [pull request #1974](https://github.com/neralabs/rerail/pull/1974), head e9671d3bc0b7. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should the sixteen pack files share work by case cost?**

**We recommend:** yes. In four CI runs, at the same machine speed, the longest pack file took at most 224 seconds instead of 285 on Windows, and 129 instead of 158 on Linux.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 109 lines in 3 files: 0 ship, 72 are the tests it changes, 37 are other tests and text | Test maintenance. Nothing installed changes. | Nothing. New CI times can follow the split. | 2 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Share validation work | Share pack work evenly _(pack-suite.ts)_ | Equal rule counts hid unequal work _(Linux, 996a55fa5fb3)_ | Closes the gap. |

In run 52102455965 the first pack file took 374 seconds on Windows and 222 on Linux, longest on both. See #1888.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Share validation work | `test/engine/support/pack-suite.ts:75-77` at 996a55fa5fb3 says the files hold "about one file's share of every large pack, whatever its rules cost". | Taking turns counts a rule without cases the same as one with 32 inline tests and two examples. |

</details>

## 3. Where to look

1. **Read first**, 2 min: `test/engine/support/pack-suite.ts`: `packWork` and `dealPackRules`. Does each pack's first rule still carry all eight checks exactly once?

**Then skim**, 2 min: Read the two cases at the top of the pack validation test: the limit on a file's estimated work, and how the estimates of small rules compare.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. Rule costs, low risk: users lose nothing holds with a limit, rules scan: nothing new holds with a limit, Windows 11: no new failure does not hold yet. CI at this head holds for every change.">

The longest pack file falls on both systems. The slowest whole job does not yet.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| Rule costs | users lose nothing | The first rule's file keeps the pack checks and JSON rules. A rule with no cases needs no separate setup. |
| Rule costs | rules scan: nothing new | Whole CI jobs show no clear change yet. CI places the files by their old rows until the times table is made again. |
| Rule costs | Windows 11: no new failure | The pre-commit hook passed at each commit. The rules review found nothing new. |

</details>

## 5. The changes

**Balance work across sixteen pack files**, low risk: Give each rule to the file with the least work so far, starting with the costliest rules.

<details><summary><b>6. The decisions</b></summary>

**What predicts the work in a file?**

**We chose** weigh each test and example pair, more for Python, and charge a pack's checks by its number of rules. **Would change our mind:** Revisit the weights if full CI runs still leave a pack file much slower than the rest.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Keep counting rules | Almost equal rule counts. | 797 rules have no tests or examples. | An extra rule moves every later pack's assignments. |
| Keep per-rule times | A weight for each measured rule. | A file's first assertion waits for several rules together. Separate timers would need regular runs. | New rules have no times. |
| Count cases by cost **(chosen)** | New tests and examples count immediately. | Each file reads rule documents during collection. | A new heavy rule can still move lighter rules between files. |

**Evidence.** Weights fitted to main's pack parts explain 0.69 of the spread in other parts' times on Linux and 0.48 on Windows. A first version, which counted four units for any pack's checks and six for a Python pair, explained 0.54 and 0.38.

</details>

<details><summary><b>7. How it fits</b></summary>

This includes main at 996a55fa5fb3. Draft #1673 already conflicts with main in four files. Only `docs/pack-format.md` overlaps this change.

**What the second change keeps.** Keep the split by case cost and the first rule's file checking the pack once. Keep #1673's description of which rule formats remain. This change adds no conflicting file.

</details>

<details><summary><b>8. What is not covered</b>: 2 not verified, 1 limit that stays</summary>

1. **Whole jobs** In this run the slowest took 460 seconds of tests against 473 on Windows, and 1,348 against 1,261 in the fork's two Linux jobs.
2. **Scheduling** CI places these files by their old rows until the times table is made again, which needs runs of the new split.

**Limits that stay**

- The separate warning when a file grows remains open on #1888.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

One CI run of main and three of this split on GitHub's runners. Each pack file's time is divided by how its job ran the files the change leaves alone.

| Where | What ran | Result |
|---|---|---|
| GitHub's runners | Our fork's runs 52126720340 on main and 52146808089 on this head, every test file, and two earlier commits with the same pack files | Longest pack file at main's speed: 216, 224, 212 seconds against 285 on Windows, 120, 129 against 158 on Linux. As measured: 224, 295, 238 and 172, 135. A job's speed ranged from 0.55 to 1.87 times main's. |
| GitHub's runners | The 396 pack parts of run 52126720340 on each system: main's files and a first version of these | Weights fitted to main's files alone explain 0.69 of the spread in the others' times on Linux and 0.48 on Windows. The first version's explained 0.54 and 0.38. |
| Linux | The work limit and the estimate, then one decision changed at a time | Dealing in turn fails the limit's case alone: 213 units against 176.5. Seven wrong estimates each fail the estimate's case. |

**Sources.** Issue #1888, CI run 52102455965, the unit times table and Git at 996a55fa5fb3, 44fd5f0f1ee3 and db119fd4dacf.

</details>
