# Commands keep the Rerail home and its rule files private

For [pull request #1359](https://github.com/neralabs/rerail/pull/1359), head 04283616bc. [report.html](report.html) is the same report as one page: download it and open it.

## 1. The decision

**Do the Rerail home and the rule files under its `created-rules/` now get B6's modes, whichever command writes them with no daemon running?**

**We recommend:** yes: at `main` a home made with `mkdir` stayed 0755 after `rules add` and a rule file was 0644, 5 of 5 runs; now 0700 and 0600, and a `--database` folder keeps its mode.

| Size | Risk and review | Waits on | Not verified |
|---|---|---|---|
| 482 lines in 14 files: 180 ship, 302 are tests and text | Careful. A code owner approves: `src/engine/storage/` is high-risk. | Nothing. No CI run at this head yet: not pushed. | 3 |

## 2. Intent, and the gap

| Change | Intended | Found | Now |
|---|---|---|---|
| Rule files' modes | Folders 0700, files 0600 _(docs)_ | Folders 0755, rule file 0644 _(CLI runs, #1296)_ | Closes the gap. |
| Commands leave home | Home tightened on open _(docs)_ | Commands leave it 0755 _(CLI runs, #1296)_ | Closes the gap. |

Found on 1 December 2026 through the built CLI and a real daemon on Linux x64, under umask 0022 and 0002.

<details><summary>Sources at main, and causes</summary>

| Change | Where main states the intent | The cause, and what was measured |
|---|---|---|
| Rule files' modes | `docs/threat-model.md` at `main` 70d59354f9, B6 ("Data at rest"): "Rerail's files are private to the person's OS user: folders 0700, files 0600 (except the session records `.gitignore`, `0644`, which holds only `*`)". | `writtenRerailRule` made each folder with no mode and wrote each file 0644, and left a file whose text matched as it was. `created-rules` was not among the names `makeRerailHome` keeps private, so a daemon start left it too. |
| Commands leave home | `docs/threat-model.md` at `main` 70d59354f9, B6's controls: "On open, an existing home, database, state file, log or content cache that other users could read is tightened (`src/engine/storage/private-files.ts`)." | These commands, and `rules show`, `reset`, `feedback`, `seed`, `show-me`, `packs calibrate` and `merge-assist`, open the database through `openRerailDatabase`, which never called `makeRerailHome`. Only a daemon start, set-up and a hook's autostart did. |

</details>

## 3. Where to look

1. **Read first**, 4 min: `database.ts`: `openRerailDatabase`, `checkBeforeWriting`. Can a writable open change the mode of a file it then refuses?
2. 3 min: `private-files.ts`, `created-rerail-rule.ts` and `rerail-home.ts`.

**Then skim**, 4 min: Nineteen cases: writable opens on a home made with `mkdir` and on a `--database` folder, five commands on such a home, rule files' modes, Windows' access list.

## 4. Risk against verification

<img src="grid.png" width="544" alt="The changes by risk, high on top, against six checks. home modes, medium risk: users lose nothing does not hold yet. CI at this head holds with a limit for every change.">

One change on a high-risk path. Start at `openRerailDatabase`, which every command and the daemon open the database through.

<details><summary>Each limit, and each check that does not hold yet</summary>

| Change | Check | Its limit, or why it does not hold yet |
|---|---|---|
| home modes | users lose nothing | No independent review of this head yet. |
| home modes | CI at this head | No CI run at this head on GitHub yet: the merge is not pushed. The commit hook's lint and type-check pass. |

</details>

## 5. The changes

**Home and rule files kept private**, medium risk: A home made with `mkdir` stayed 0755 after `rules add`, 5 of 5 runs; now 0700.

<details><summary><b>6. The decisions</b></summary>

**Where does a command that writes the home with no daemon keep it private?**

**We chose** the writable open every command shares, so no command, today's or a later one, can leave it out. **Would change our mind:** A command that wrote the home through a read-only open, which none does.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| The writable open of `openRerailDatabase` keeps its folder private **(chosen)** | Every command and the daemon tighten the home as they open it, a command added later too. | One path comparison, one `lstat` of the folder and one listing of it per writable open. | Nothing a person had: a `--database` folder keeps its mode (the next decision). |
| A second opener the commands move to | The same for the eleven commands moved. | Eleven call sites, two in `runRulesCommand`. | A command added later that opens the database directly leaves the home as made. |
| `makeRerailHome` whole before the open connects | One call in place of two. | Nothing more to build. | A database file the open then refuses has its mode changed, which the refused-file cases forbid. |
| Words only: B6 names the commands that tighten | Nothing changes on disk. | Nothing to build. | B6 would describe homes these commands leave as made. |

**Evidence.** At `main` a writable open already makes its folder 0700 when absent and its file 0600. The mutant that keeps the folder's files private before the stamp check fails the refused-file cases of `database-baseline.test.ts`.

**What does the open do to a folder named with `--database`, which others may share?**

**We chose** narrow a folder only where Rerail made it: the home, or one the open makes. **Would change our mind:** A ruling that `--database` names a folder for Rerail alone.

| Option | What a user gets | Cost | What it breaks |
|---|---|---|---|
| Narrow a folder only where Rerail made it **(chosen)** | A shared folder keeps its mode, as at `main`; Rerail's own files in it are 0600 and `created-rules/` 0700. | One path comparison per writable open. | A file there bearing one of the home's private names, this user's own, is set to 0600 too. |
| Treat every database folder as the home | One rule for every folder. | Nothing more to build. | A shared folder is closed to the others after any command that writes it. |
| Leave every folder as found, the home too | The mode a person set stays everywhere. | Nothing to build. | A home made with `mkdir` stays 0755 until a daemon start: the defect this fixes. |
| Take only the others' listing (0755 to 0711) | Others still reach files they know by name. | A second rule for folders. | Still changes a folder the person shares, and the home stays listable. |

**Evidence.** The person's run with `rerail start --database`: at `main` the folder stays 0755 and `daemon.json` 0644; at this head the folder stays 0755 and the files are 0600. The case for a folder the person made fails under the mutant that narrows every folder.

</details>

<details><summary><b>7. How it fits</b></summary>

It stands alone on `main` 351f610ac8, which it holds. #1298 and #1362 met a Git merge conflict in a test file: both sides' cases stay. #1295, #1385, #1323, #1275, #1335, #1337 and #1366 changed its files on other lines; #1327, open, shares `database.ts` and merges there with no conflict.

**Work on the same files.** #1362 adds two cases where this change adds one, at the end of `describe("rerail scrub")`: the merge keeps all three. #1385 adds a mock and a `describe` there. Their cases read no mode. #1298 removed approval cases beside this change's mode cases in two test files: the merge keeps the mode cases. #1295, #1323, #1275, #1335, #1337 and #1366 changed its files on other lines. Open: #1327 adds a function to `database.ts` that this change does not edit; a trial merge at this head merges that file cleanly.

</details>

<details><summary><b>8. What is not covered</b>: 3 not verified, 5 limits that stay</summary>

1. **macOS** never ran; the modes and `makeRerailHome` are the same code as on Linux.
2. **Linux x64 30 rounds on GitHub's runner** not run yet; they ran 30 of 30 on a lab machine at this head.
3. **The whole `npm test`** not run at this head; the importers of each changed module ran on both systems.

**Limits that stay**

- A folder already 0700 is not listed, since nobody else can enter it: a rule folder an older Rerail writes later inside a `created-rules/` already 0700 keeps its mode, out of others' reach.
- No case reaches a folder swapped for a file as the walk below `created-rules/` reads it: the walk takes it as a folder with nothing in it, as it takes one its owner may not list.
- A read-only open of a file in this build's shape changes no mode: a command that only reads the database leaves the home as it finds it until a command writes it or a daemon starts.
- On Windows an existing home gets its access list at the next daemon launch, as at `main`. The database's folder a writable open makes outside the profile gets it at once; a missing folder above it inherits its parent's.
- A folder named with `--database` that Rerail makes other than through the open, as `rerail start --cursor-cloud` writes its marker there first, is found by the open later and keeps its mode, as at `main`.

</details>

## 9. What we ask of you

We ask no ruling.

<details><summary><b>10. Evidence</b></summary>

The description on GitHub is the record: "How you tested it" holds the runs over `main`'s source and at the head, and the issue's runs.

**Sources.** The branch at 04283616bc, on `main` 351f610ac8, and its diff, read on 3 December 2026; runs on Linux x64 and Windows 11 machines at that head, at 4ce1786c4a, at 6364532991 and at c43b941efc, the branch before its merge of `main` 496f702a12.

</details>
