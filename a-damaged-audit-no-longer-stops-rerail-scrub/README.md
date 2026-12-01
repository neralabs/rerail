# A damaged audit no longer stops `rerail scrub`

For [pull request #1275](https://github.com/neralabs/rerail/pull/1275), head b7281c0ba9. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Should `rerail scrub` name a `sqlite3` delete for an audit whose damaged violations it cannot rewrite, and exit 1 until that audit is gone?**

**We recommend:** yes: the run scrubs everything else, erases the freed pages and names the step that finishes; the other ways lose the audit's history, call a kept secret gone, or drop schema triggers at run time.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 376 lines in 4 files: 211 ship, 165 are tests and text | Maintainer. A maintainer rules on the line naming the delete. | A maintainer's ruling. On the delete line; no CI run yet, not pushed. | 6 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| One audit stops scrub | A failing step costs itself _(docs)_ | One audit stops the scrub _(CLI runs, #1219)_ | Closes the gap. |

Found on 28 November 2026 through the built CLI, a real daemon and the Claude Code hook on Linux x64, one byte damaged.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| One audit stops scrub | `docs/reference.md` on `rerail scrub` at `main` 018144abe3: a failing step is reported, the rest run, and a run again finishes it. | `scrubbedFindings` parsed both lists with a bare `JSON.parse` inside the batch's transaction, so one list that did not read rolled back its batch and stopped the rest of the scrub. |

</details>

## 3. Where to look

1. **Read first**, 10 min: `scrub-cli.ts`: `findingsItems`, `scrubbedList`, `scrubbedFindings`, `unreadAudit`, `scrubAudits`, `printUnreadAudits`, `auditDeletion`. Can a list that reads be written otherwise than at `main`, or a left list exit 0?

**Then skim**, 5 min: Four cases change stored findings by a byte: two leave an audit's violations, run the named delete and finish; two scrub a failures list and a page as text.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. each list, low risk: independent review does not hold yet, rules scan: nothing new holds with a limit. CI at this head holds with a limit for every change.">

One change, low risk: a list that reads is written as before. Start at `scrubbedList`.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| each list | independent review | No independent review of this head yet. |
| each list | rules scan: nothing new | The reviewer's rules built from `main` 018144abe3 over the diff: no new finding; every added or edited function at 4 or less. The scan with the published Rerail could not load the rule pack. |
| each list | CI at this head | No CI run at this head on GitHub yet: the branch is not pushed. The commit hook's lint and type-check pass. |

</details>

## 5. The changes

**Scrub reads each list alone**, low risk: One damaged failures list made `rerail scrub` exit 1 in 5 of 5 runs; now 0 of 5.

<details><summary><b>6. The decisions</b></summary>

**What does an audit's own damaged violations text get?**

**We chose** left as it is and named with the delete that removes its audit; the run exits 1 until then. **Would change our mind:** A maintainer preferring the two triggers set aside for that write, or the audit's violation history dropped with the secret.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Leave it, name the delete, exit 1 **(chosen)** | Everything else scrubbed; the line says why and what finishes; the exit code says a secret may stay. | That text stays until the person mends it or deletes the audit, with its history. | Nothing a person had at `main`: the scrub exited 1 there too. |
| Write `[]` over it | The secret goes; exit 0. | The trigger removes the audit's history rows, and the text a person might mend goes. | The rules' activity for that audit's violations. |
| Keep the text inside a JSON list | As one string: nothing, SQLite refuses the write (`malformed JSON`). As an object: the secret goes, exit 0. | As an object, the audit's history rows become one row naming no rule. | As an object, the rules' activity for that audit's violations. |
| Set the two triggers aside for that write | The secret goes; the text and the history stay; exit 0. | A command drops and creates schema triggers at run time, as only upgrade steps do now. | Nothing seen today; a trigger added later on that column refuses the write again. |

**Evidence.** The history trigger reads every text written to `violations_json` with `json_each` and each element with `json_extract`. Each way was written through SQLite as Rerail opens it at `main`'s schema, triggers on, on Linux x64 and Windows 11: the string refused, the object written over the history, the triggers set aside written with the history kept. The scrub case runs the named delete; the next run exits 0 with no copy left.

**What does a list get whose item lacks the text the scrub rewrites?**

**We chose** the same as a list that is no JSON: scrubbed as text, or left and named with exit 1. **Would change our mind:** A maintainer's word that a key Rerail does not write should mark a list as damaged too.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Read it as a list that does not read **(chosen)** | The secret under the changed key goes with the text scrubbed as text; a left list is named. | An audit's violations left until its delete, as for one that is no JSON. | Nothing a person had at `main`: the scrub stopped there. |
| Read past the missing text | Exit 0 and no line. | The secret under the changed key stays, with an exit code that says the scrub finished. | The promise that no secret stays when the run exits 0. |
| Also check every key an item may hold | A byte changed in any key, `variables` and `fix` included, is caught. | A second list of each item's keys beside the types. | An item a later Rerail writes with a new key reads as damaged. |

**Evidence.** The audit store's scrubber reads a violation's message and fix text and a failure's message; with a byte changed in the message key it read `undefined` and the scrub stopped, on Linux x64 and Windows 11. Two cases change that byte in a violations list and in a failures list, and three mutants of the check each fail them.

</details>

<details><summary><b>7. How it fits</b></summary>

Nothing has to merge first: it stands on `main` 018144abe3, which holds #1218 and the issue's other part, #1222. The scrub reads no row #1201 or #1222 guards; an audit an upgrade left out (#1174) is named with its delete.

</details>

<details><summary><b>8. What is not covered</b>: 6 not verified, 1 limit that stays</summary>

1. **An audit's own violations list that does not read** keeps any secret it holds until the person deletes that audit, as the line says.
2. **A byte changed in a violation's `variables` or `fix` key** the list reads without that field, so a secret there stays, unnamed, exit 0, as at `main`. Read in the code.
3. **Stored text the scrub does not read** a scan request's paths, a library rule, a rule setting or scan settings stay as stored, unnamed, damaged or not.
4. **A damaged `node:v8` copy of an event** still stops the database's scrub, as at `main`: every run exits 1.
5. **macOS** never ran.
6. **Linux x64 30 rounds at the head** not run yet.

**Limits that stay**

- The named delete needs SQLite's shell, `sqlite3`, which Rerail does not ship.

</details>

## 9. What we ask of you

1. **Should the scrub's line name a `sqlite3` delete of the damaged audit, or the scrub set the triggers aside?** We recommend the delete line: setting triggers aside changes schema objects at run time..

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs over `main`'s source and here, and the issue's runs.

**Sources.** The branch at a11446479d, with `main` 018144abe3 merged, and its diff against that `main`, read on 1 December 2026; runs on Linux x64 and Windows 11 machines at that head, earlier ones at 0516eb5c5f, the change with `main` 730f4ce761 merged.

</details>
