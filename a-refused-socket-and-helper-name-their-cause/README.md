# Refusals: state the socket limit or duplicate clause ID

For [pull request #1538](https://github.com/neralabs/rerail/pull/1538), head 761f68526be4. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**What should these refusals tell the reader?**

**We recommend:** Lead with the socket length limit. End the quoted reason once.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 244 lines in 12 files: 113 ship, 131 are tests and text | Person approves. REVIEW.md requires approval for setup and storage changes. | Review. The change is not published. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| A. Pack refusal | End the reason once _(issue)_ | Two periods before rollback advice _(Command)_ | Closes the gap. |
| B. Socket refusal | Name the reason first _(issue)_ | The heading blames permissions _(Command)_ | Closes the gap. |

Socket startup blamed permissions when both paths were too long. A duplicate clause refusal put two periods before the rollback advice.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| A. Pack refusal | #1290 | The installer appended punctuation without distinguishing the supplied ID from the sentence. |
| B. Socket refusal | #1288 | The selector used one heading for every refusal. |

</details>

## 3. Where to look

<img src="map.png" width="544" alt="The changed files as bars sized by changed lines, grouped by change and coloured by risk. Code to read: A, Pack schema reasons and rollback advice, medium risk, 87 lines; B, Socket length and status, low risk, 26 lines. Read first: rule-pack-store.ts, engine-service.ts, rule-packs.ts. To skim: 130 lines of tests and 1 line of one core release note.">

1. **Read first**, 1 min: Rollback in rule-pack-store.ts. Does the same install still roll back?
2. **Read first**, 1 min: Socket paths in engine-service.ts. Do mixed refusals still have the same heading?
3. **Read first**, 1 min: Names in rule-packs.ts. Does install output preserve the exact ID and the relative manifest name?
4. 1 min: repository-model.ts, rule-catalog.ts and code-rule-schema.ts.
5. 1 min: hook-failures.ts and sentence.ts.

**Then skim**, 1 min: Read the three regression test files.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. A, Pack refusal, medium risk: independent review does not hold yet, Windows 11: no new failure holds with a limit. B, Socket refusal, low risk: fails without the fix does not hold yet, Windows 11: no new failure holds with a limit. CI at this head does not hold yet for every change.">

The tests check the heading, quoted reason and refusal outcome.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| A. Pack refusal | independent review | A person must review the setup changes. |
| A. Pack refusal | Windows 11: no new failure | Other refusal builders in #1525 keep their wording. |
| B. Socket refusal | fails without the fix | A person must review the storage change. |
| B. Socket refusal | Windows 11: no new failure | The Darwin test supplies the platform. There was no macOS bind. |
| A and B | CI at this head | A hosted CI result is separate from the narrow checks. |

</details>

<details><summary><b>5. The changes</b></summary>

**A. Pack schema reasons and rollback advice**, medium risk. Quote the duplicate ID before giving rollback advice.

- **Problem:** The installer adds a second period to the duplicate clause reason.
- **Who meets it:** People installing a pack with a repeated clause ID.
- **What it does:** Quote the original ID, name pack.json without its full path, and drop the period before joining a schema reason to the next refusal.
- **Risk:** Medium: an install refusal changes wording. An invalid pack still rolls back.
- **Check:** The tests check the refusal text and that the rejected pack is not installed.
- **Picture:** The terminal output for the ID pass-statement had two periods before Nothing was changed. The new refusal quotes the ID and ends with one period.
- **Method:** Run the pack cases through the installer with real pack files and a stand-in for npm.

**B. Socket length and status**, low risk. If neither path fits, the daemon tells you what to shorten.

- **Problem:** The daemon tells readers to check permissions even when it refused both paths before checking their folders.
- **Who meets it:** People whose temp folder and Rerail home both produce Unix socket paths over the limit.
- **What it does:** Use the length heading when neither path fits. Reuse the daemon's final period in status.
- **Risk:** Low: the first error line changes, with the same socket paths, order, byte limits and permissions checks.
- **Check:** The tests check the platform's byte limit and the status reason.
- **Picture:** Status used to end the daemon's shorter-folder remedy with two periods. Now it ends that line with one.
- **Method:** Supply Linux and Darwin to the socket selector and use multibyte paths.

</details>

<details><summary><b>6. The decisions</b></summary>

**Where does the refusal get its wording?**

**We chose** Keep the reason from the check that refused the path or rule. **Would change our mind:** Mixed socket refusals and unrelated pack producers keep their wording.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Use the known refusal reason **(chosen)** | The first line says what to shorten; a period in an ID stays part of the name. | Carry the duplicate ID to install formatting. | No change to path selection or the install outcome. |
| Use a generic heading and trim punctuation at the CLI | One formatting rule at the end. | Readers must find the length advice below the heading. | A dot in an ID can be lost. |

**Evidence.** The issue reproductions show why the messages must distinguish the refusal reason from the advice.

</details>

<details><summary><b>7. How it fits</b></summary>

The branch includes main at e03b425423 and merges cleanly with main at 108e111c00. Git also merges it with #1327, which edits engine-service.ts. #1511 has Git merge conflicts in rule-catalog.ts and rule-pack-store.ts. Keep both sets of install checks when the second lands.

The branch merges cleanly with main and #1327. Git reports a conflict with #1511 in rule-catalog.ts and rule-pack-store.ts.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 2 limits that stay</summary>

1. **macOS** The selector takes the Darwin platform in the test. No socket bound on macOS.
2. **Hosted runs** The full build and whole suite are separate from these checks.
3. **Narrowed scope** #1525 holds the installer's rule for untagged errors, conversation-rule validation, npm errors, the unquoted option-name dot, and mismatched rule IDs that end with a dot.

**Limits that stay**

- This change covers socket refusals, startup advice in status, and schema refusals during pack install.
- Path selection, pack validation, rollback and exit codes stay the same.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

Three review cases failed on the prior source on both systems: JSON lost the duplicate ID, the schema error was named Error, and two refusals joined with a period before the semicolon.

| Where | What ran | Result |
|---|---|---|
| Debian 13 x64 | Nine CI files at 761f68526be4 | 212 cases passed and 13 skipped in the first run. All 30 repeats and the CI lint steps passed, including 210 release journey support cases. |
| Windows 11 build 26300 | Nine CI files at 761f68526be4 | 318 cases passed and 16 skipped in the first run. All 30 repeat runs passed. |
| Git | Trial merges against the December 9 snapshot | Pinned main and #1327 merge cleanly; #1511 conflicts in two files. |

**Sources.** Issues #1288, #1290 and #1525, Vitest and the diff against main 108e111c00.

</details>
