---
name: release-prep
description: "Keeps the Release pull request ready: on its assembled notes, checks the pull requests merged since the last run (every entry too on an entries run, everything since the stable release on a full pass) through subagents, applies their text edits, and writes status.md. Run only as /release-prep <run folder>, after scripts/release/prep/plan.mjs has written plan.json and the run's context there."
---

# Release prep

You are the orchestrator of a release-prep run on the Release pull request (`changeset-release/main`). Subagents
check and write their findings and proposed edits to their own files in the run's folder; you change the work tree,
only through `apply.mjs` (step 4). Everything else you write goes in the run's folder. After you stop, the workflow
derives the run's edit set from the work tree, and Reviewer's push job commits it on the Release commit, pushes, and
writes the status comment: your status after the hand-edit note, then the export step's Notes, its own Push section and
the markers. Work in order.

You have no shell and no network. You read with Read, Grep and Glob; you write files with Write and Edit in the run's
folder only; and you run exactly three commands, each in the form this skill gives (steps 4 and 6). Everything else
you need from history, GitHub and npm's registry the plan step already wrote to the run's `context/` folder. The run's
guard checks your subagents' tool calls as it checks yours, and lets them write only their answer files. Never copy a
subagent's answer into a file, never Read an agent's output file (its completion notification carries its one-line
reply), and read the answer files with Grep, not whole: a full pass does not fit in your context. Grep's `pattern` is a
ripgrep regular expression, with no look-ahead or look-behind.

## 1. Plan

1. The run's folder is the absolute path this skill was started with: `$ARGUMENTS`. When it is empty, or
   `<folder>/plan.json` does not exist, write nothing and stop with: "No plan. For a local run, see 'Run
   release prep locally' in docs/release.md."
2. Read `plan.json`: `kind`, `since`, `watermark`, `release`, `prs`, `stable`, `stale`, `refusedPrevious` (the
   previous run's edits the plan step dropped, each with its path and reason), `droppedPublished` (the previous run's
   edits to sections of `CHANGELOG.md` the stable release, newly promoted, or an older one published, which the plan
   step dropped, each with those sections' versions), and `paths`: `workspace` (the work
   tree, where you are), `out` (the run's folder), `stable` (the repository at the stable release's tag; empty when the
   plan step made none) and `trusted` (where the three scripts run from).
   Unless `kind` is `incremental`, `entries` or `full`, write nothing and stop, naming the kind: a `reproduce`,
   `needs-full`, `skip` or `foreign` run has no model step. An `entries` run is an incremental one that also checks
   every entry since the stable release, before the Release pull request is merged.
3. `out` must not be inside `workspace`: files the run leaves inside the work tree would count as its edits. When it
   is, write nothing and stop.

Below, `<out>`, `<trusted>`, `<workspace>`, `<release>` and `<watermark>` are those values. Every command you run
spells them out in full, as plain absolute paths and shas: no variables, quotes, `~`, globs, pipes or redirections.
The run lets these commands through in exactly the forms below and refuses any other.

## 2. Baseline

The work tree is the Release commit (`release`: `main` at `watermark` with the release's version bump and assembled
notes) with the previous run's edits already applied. `.changelog/` and `.changeset/` are empty: the Release commit
moved their entries into `CHANGELOG.md` and `packs/*/CHANGELOG.md` as bullets.

The context the plan step wrote, in `<out>/context/`:

- `commits.md`: each commit on `main` since the stable release, newest first: its sha (10 characters), subject, the
  first release that has it ("In no release yet" when none does), whether it merged since the last run, and its files.
- `diffs/<sha>.diff`: each of those commits' message and diff against its first parent, cut past 400,000 characters.
- `prs/<n>.json`: the title, body, files and merge commit of each pull request in `prs`, and on a full pass or an
  entries run of every pull request merged since the stable release.
- `overlap/<n>.md`: for each pull request in `prs`, the entries since stable whose pull requests changed a file it
  changed later (no Markdown or lockfile; documentation and tests only when they ship with core), which it may have
  made false, numbered, each in full; "None." when there are none, and "Commit not found among the commits since the
  stable release" when the plan step could not look.
- `unmatched.md`: the bullets since stable in the Release commit that no entry file added since then reads as
  (written by hand, generated from a pack's rules, or from a changeset older than the stable release), each in full.
- `entries.md`: the entries since stable, numbered from 1, one per line, each with its changelog, version, type and
  opening words. A bullet the Release commit wrote into several changelogs (one changeset for several packs) is one
  entry, `also in` its other copies; `overlap/<n>.md` lists it once the same way.
- `shipping-prs.md`: each pull request merged since the stable release and what it ships.
- `unreleased-prs.md`: the lines of `shipping-prs.md` whose pull requests no release has yet (`commits.md` says "In no
  release yet"), the ones whose entries belong in the release being prepared; "None." when there are none. A pull
  request a release's tag has shipped, a release candidate's above `stable` included, has its notes in that release's
  section as that release settled them.
- `checklist.md`: the items of the Release pull request's "Before merging" checklist.
- `npm.json`: for core and each pack, what npm's registry has (`dist-tags`, `keywords`, `repository`, `readme`), null when it
  has none.
- `release-changes.md`: the files the Release commit changed on `main`.

Write `<out>/baseline.md`, which every subagent reads:

- `stable` (npm's `latest`, tag `v<stable>`); `watermark`, the commit on `main` the run checks through; `release`; the
  kind of run; and the **version released**: the first heading of `CHANGELOG.md`, `## <version> (<date>)`.
- The run's **paths**, each spelled out as its absolute path, never as a placeholder: the work tree, the stable tree
  (or "none: compare against the entries and `commits.md` instead"), and the context folder (`<out>` followed by
  `/context/`) with the list above. Say that `context/` means that folder, never one in the work tree.
- The **release candidates rolled in**: each dated section of `CHANGELOG.md` below the first and above
  `## <stable> (`.
- The **entries since stable**: read `context/entries.md` and copy its numbered lines into the baseline verbatim, in
  order, every line as it is. It numbers each bullet of `CHANGELOG.md`'s first section and of the release candidates'
  sections, then of each pack changelog `release-changes.md` lists, down to the version npm's `latest` has for that
  pack; a bullet is each `- ` line with the indented lines under it, under a `### ` heading or above the first one.
  plan.json's `entriesTotal` is how many it holds. On a full pass or an entries run the export step calls every entry
  checked only when the baseline holds that list verbatim and each of 1 to `entriesTotal` has its entry agent's
  findings: a number names the entry the list gives it, never one you counted yourself.

Also note, for yourself:

- The **current lead**: the paragraph between the first heading of `CHANGELOG.md` and its first `### ` heading or
  bullet; none when there is none.
- The **candidate lead**, when there is no current lead: the lead of the first release candidate rolled in (the
  paragraph between its `## <version> (` heading and its first `### ` heading or bullet), with its version; none when
  it has none.
- The **checklist**: the items of `checklist.md`; each label is its opening bold text. With no item about skills and
  slash commands, add "Skills and slash commands: `skills/`, `plugins/*/skills/` and the `/rerail-*` commands in
  `src/harness/rerail-commands.ts` name only commands, flags and output the CLI has, and describe the engine as it is."
- The **previous status**: when `<out>/previous-status.md` exists, read it (the plan step left it only when it
  checked it against the status comment's digest). Step 7 starts from it. Never read the status comment or the pull
  request's description instead.

## 3. Fan out

Start subagents with the Agent tool, several per message, at most eight running at once. Give each a name (below) and
a prompt of the baseline path, its two answer files, `<out>/findings/<name>.json` and `<out>/edits/<name>.json`, its
items and what this step names for it, nothing else. Never give the Agent tool a `model`: each agent's file names
the model it runs on, and a model on the call would replace it with an alias the run's Bedrock role may not allow.

- **Every run:** split `prs`, in order, over at most eight `release-prep-pr` agents: one PR each while there are eight
  or fewer, else runs of consecutive PRs as even as possible (20 PRs: four of three, four of two). Name each
  `pr-<first>-<last>`, its first and last PR numbers. Their `earlier-entries` check covers the entries since stable a
  PR made false: a verdict on each bullet `context/overlap/<n>.md` lists, then a scan of the rest and of
  `context/unmatched.md`.
- **Every entry** (`kind` is `full` or `entries`): the entries since stable in batches of up to six consecutive ones,
  one `release-prep-entry` each, named `entry-<first>-<last>` by their numbers in the baseline. An `entries` run starts
  no docs or checklist agent.
- **Full pass** (`kind` is `full`): one `release-prep-docs`, `docs`, for the Documentation item; one
  `release-prep-checklist` per other checklist item, with its text, named `checklist-<label as a file-name slug>`,
  except Release notes and Scrub, which take one agent per range of pull requests. Release notes covers only the pull
  requests no release has yet: cut `<out>/context/unreleased-prs.md` into ranges of about 25 lines and start one
  Release notes agent per range, naming that file and the range's first and last line
  (`checklist-release-notes-<first>-<last>`); when it says "None.", start none, and write
  `<out>/findings/checklist-release-notes-none.json` with one `ok` finding, item `Release notes`, evidence "no pull
  request since the stable release is in no release yet (context/unreleased-prs.md)". Scrub covers every pull request
  since the stable release: cut `<out>/context/shipping-prs.md` the same way and start one Scrub agent per range
  (`checklist-scrub-<first>-<last>`). Start one more Scrub agent, `checklist-scrub-tracked-files`, its range "tracked
  files", for the tracked files and the work tree's changelogs.
- **Stale edits** (an incremental or entries run only: a full pass starts from the Release commit, with no previous
  edits): write each edit in `stale` to `<out>/stale/<n>.json` (`n` from 1) and name that file in the prompt of one
  agent, which redoes the edit or says why to drop it. An edit to a changelog may be stale though its `old` still
  occurs once: the plan step held it back because it would give its section a second `### ` heading (a heading it added
  that the rebuilt Release commit now has):
  - `{ "lead": ... }`: the lead agent runs (step 5); it needs no file.
  - An edit to `CHANGELOG.md` or a `packs/*/CHANGELOG.md`: start one `release-prep-entry`, `entry-stale-<n>`, with the
    file as its only item.
  - Any other path: the PR batch holding the PR in `prs` whose commit in `commits.md` merged since the last run and
    lists the path. With none, re-anchor it yourself only when the text it changes (its `old` less the lines `new`
    keeps) is still in the file verbatim, exactly once: only its anchor moved. Write the same change against that
    text to `<out>/edits/stale-<n>.json` and apply it as in step 4; otherwise drop it. Write
    `<out>/findings/stale-<n>.json` with one finding, item `stale <n>`, evidence `re-anchored` or `dropped: <why>`.

  Every stale edit dropped goes under "Needs you" with its file, what it changed and why it was dropped.

## 4. Collect and apply

Each agent writes its two files and answers in one line, `wrote <n> findings, <m> edits`. Any other answer (`failed:
<why>`, an error, the turn cap, none) means it was cut short. As each answers:

1. Grep `"item"` in its findings file (a missing file has none). Write a `needs-you` finding, evidence "not checked:
   <why>", to `<out>/findings/<name>-not-checked.json` for each of these, its item what it covers:
   - In an entry or PR batch, each entry (item `entry <n>`) or PR (`#<n>`) with neither a `not reached` finding nor
     one for every check: for an entry `true-for-upgrader`, `shipped-before`, `type`, `duplicate`,
     `internal-testing`, `wording` and `scrub`; for a PR `entry`, `earlier-entries` (its scan, item exactly
     `#<n>: earlier-entries`), `docs`, `skills-and-slash-commands`, `npm-pages` and `scrub`. An `entry-stale-<n>`
     agent's items are `stale <n>: <check>`, checked the same way (item `stale <n>`).
   - In a PR batch, for each PR with no `not reached` finding, each bullet its `<out>/context/overlap/<n>.md` lists
     with no finding whose item is exactly `#<n>: earlier-entries <k>` (item `#<n>: earlier-entries <k>`): an item
     for bullet 1 is not one for bullet 10. Grep `^## [0-9]+\.` in that file: one heading `## <k>.` per bullet; a
     file that says "None." lists none. A missing file means none of the PR's earlier entries were checked: item
     `#<n>: earlier-entries`, evidence "not checked: the plan step wrote no context/overlap/<n>.md". So does a file
     that says "Commit not found among the commits since the stable release" (Grep it): item `#<n>: earlier-entries`,
     evidence "not checked: the plan step did not find the PR's commit among the commits since the stable release".
   - Each stale file named in its prompt with no `stale <n>` finding (item `stale <n>`).
   - A docs or checklist agent cut short: its item (`docs`, or the checklist label with its range), evidence that its
     findings cover only part of it.
   - A lead agent cut short or with no `lead` finding (item `lead`).
2. Apply its edits, one agent's file at a time, in the order they arrive:

   ```text
   node <trusted>/scripts/release/prep/apply.mjs <out>/edits/<name>.json <out>/undo/<name>.json
   ```

It writes all of the set or none, and prints `{ "applied", "stale", "refused" }`. `stale` holds each edit whose `old`
no longer occurs exactly once (another agent's edit may have landed first); `refused` holds each path release prep
does not edit, each `package.json` key it may not change, and each edit of no known shape, with the reason. A file
that is missing or not a set is refused as "not a JSON object": its edits count as not checked, as in 1, and are not
sent back. A set that applied leaves in `undo/` the set that turns its text back (step 6).

When `stale` or `refused` holds an edit, send it back once to the agent that made it (`SendMessage` to its id; when
you cannot, start the same agent again with its prompt): quote each stale edit's `old` and each refusal's reason, and
tell it to read the file again and write new edits to `<out>/edits/<name>-retry.json`, dropping each refused path and
keeping the rest. Never paste the file. Apply them the same way, as `<name>-retry`. Each refused path goes under
"Needs you" with what the agent found there. When the second set fails too, put the file and what the edit was to
fix under "Needs you", and for each of that agent's `fixed` findings (Grep them) write a `needs-you` finding with the
same item, evidence "not applied: <why>", to `<out>/findings/<name>-not-applied.json`.

## 5. Lead

Every run that reaches this step writes and updates the lead in the same run, never as a separate step: start one
`release-prep-lead`, `lead-release` (mode `release`, for the version released), once every other agent has answered
and its edits are applied, so it reads the notes as this run leaves them. Give it the baseline path, its two answer
files, the current lead verbatim (with none, the candidate lead verbatim, named as `<version>`'s lead, or `none`), and
the pull requests in `prs`, the ones merged since the last run (`none` when it is empty). It checks the lead against
every entry since stable, those pull requests' first, and writes the new lead (a high-level summary: the release's one
main idea and what it means for a user, never a list of its changes) to its edits file when the lead must change, and
no edit when it keeps it: apply that file as in step 4. Step 6's notes check counts its words.

When the `promote` input in `plan.json` names a version, also start one `release-prep-lead`, `lead-promote`, in mode
`promote <version>` with that version's dated lead (the paragraph under `## <version> (`), and apply its edits the same
way; when you send its edit back, tell it to read `CHANGELOG.md` again, as its `old` is the lead now in the file. With
no such section, say so under "Needs you".

## 6. Check

```text
node <trusted>/scripts/release/core-changelog-check.mjs <watermark> <workspace>
node <trusted>/scripts/release/prep/notes-check.mjs <release> <out>
```

The first fails while the first section has no lead, when the lead names a ticket, pull request or commit, or when a
section of `CHANGELOG.md` holds one `### ` heading twice. The second prints `{ "ok", "refusals", "lead", "published",
"changed" }`: each bullet the run wrote that a release note may not say, by file and line, a lead over `lead.limit`
words, a changed `context7.json` outside its schema's limits, an entry whose copies (`also in`) no longer read the same,
and a section of `CHANGELOG.md` or of a changed pack changelog that holds one `### ` heading twice; `published`, the
version of each dated section of `CHANGELOG.md` below the first that the run changed, whose notes are already published;
and `changed`, the files the work tree differs from the Release commit in. Send a failure back once to the agent whose
edit wrote that text (for a lead over the limit, the lead agent, with the count; for `context7.json`, each agent whose
edits file names it: Grep `context7.json` in `<out>/edits/`; for an entry's copies, the entry agent whose batch holds
that entry, or with none, each agent whose edits file names one of its files, telling it to make every copy read the
same; for a heading held twice, each agent whose edits file adds that heading: Grep it in `<out>/edits/`, telling it to
put its bullets under the one the section has), naming `<out>/edits/<name>-check.json` for its new edits; apply them as
in step 4, as `<name>-check`, and run the checks again. When the failure stays, revert that agent's sets, newest first
(`undo/<name>-check.json`, `undo/<name>-retry.json`, then `undo/<name>.json`, each that exists), each with `node
<trusted>/scripts/release/prep/apply.mjs <out>/undo/<file>` and no second argument. Write each of its `fixed` findings
again, same item, as `needs-you` to `<out>/findings/<name>-not-applied.json` and put the failure under "Needs you"; when
a revert is stale, say the text could not be reverted. A check that cannot run is not a pass: say under "Needs you" that
it did not run, and why. Never quote a scrub hit from check output: say the file "names an internal ticket id".

## 7. Status

Write `<out>/status.md` from `baseline.md`, the files in `findings/`, the last notes check and the previous status, not
from memory. A number you write comes from a file: `plan.json` (`prs`, `entriesTotal`), a check's output, or the lines
one Grep returned. Never a sum of your own across files: the overlap files list one entry under each pull request that
touched it, so say "the earlier entries each pull request's overlap file lists", not a count. Read the findings with
Grep: `"status":\s*"(needs-you|fixed)"` with the line after it (the evidence), and `not reached`. For each
checklist line, Grep the findings of the checks that cover it (the checklist or docs agent's on a full pass, else the PR
agents' `docs`, `skills-and-slash-commands`, `npm-pages` and `scrub`) for `"status":\s*"ok"` too, with the line after
it. A `not-checked` or `not-applied` finding outweighs the finding it names. Write the sections `## Checklist status`,
`## Needs you` and `## Changes this run`, in that order, each a list, and nothing else. Plain Markdown: no title, no
hand-edit note, no `<!--` marker, no HTML, and no Notes or Push section; the export step and Reviewer's push job write
those. It is public: no quoted scrub hit; keep it under 50,000 characters.

With a previous status that holds these sections, start from them and change only the lines this run's findings, edits
and checks affect, so the status comment stays the same where nothing changed. A previous status with none of them
counts as none: build the status afresh.

- **Checklist status:** one line per checklist item, `- **<label>** done: <what was checked, and the evidence>` or
  `- **<label>** left: <what is left>`. An item is left when a check that covers it has a "not checked" or "not
  reached" finding, or an `ok` whose evidence is empty or names nothing checked; a missing answer is not a check. The
  Scrub line is never done: it says the run covered old product names only, where it looked, and that customer names,
  internal names and internal URLs are the merger's to check. It never mentions ticket ids: the scrub does not look
  for them.
- **Needs you:** `- <file or location>: <what is wrong, and what you propose>`, for every `needs-you` finding, every
  stale edit dropped, every entry of `refusedPrevious` (its path and reason), every set still stale or refused after its
  second try, every refused path, and every check that failed or did not run. Keep a previous line that still holds;
  remove one this run fixed, and every previous scrub line that reports an internal ticket id in pull request text or
  a commit message: the scrub no longer looks for them. With `droppedPublished` not empty, remove every previous line,
  here and in the other sections, about the run's edits to the published notes of a version it names: the plan step
  dropped those edits, and the export step's notes say so. A notes check failure that a bullet the run wrote names an
  internal ticket id is a failed check, not a scrub line: it stays while it holds. A scrub hit outside the editable
  files is named by location only: commit hash, PR number and field, or file and line. A previous line about a pull
  request's title or body holds only while `context/prs/<n>.json`, which the plan step reads again for every pull
  request the previous Needs you names, still has the hit in that field: remove it when the field no longer has one,
  since someone edited it, and keep it when that file is missing. With none, write `- Nothing from the run's checks.`
- **Changes this run:** one line per path in the last notes check's `changed`, ``- `<path>`: <what changed and why>``.
  What changed is the evidence of the `fixed` findings whose edits changed that path, copied, not paraphrased or summed
  up, with nothing of your own added: no "so ...", no conclusion about what an entry now covers. Leave out its line
  numbers ("on line 427"): an edit is put back by its text after every rebuild, where merges move its line, so a line
  kept from an earlier run would name the wrong one. For each version in the
  last notes check's `published`, the `CHANGELOG.md` line says the run changes that version's published notes ("changes
  0.2.2's published notes"). Say when an entry or doc a PR author wrote was corrected, retyped, shortened, merged or
  deleted. The lead is the one exception to copying. A `fixed` lead finding's evidence is copied as above. When the
  lead finding is `ok` and the previous `CHANGELOG.md` line says what a run did to the lead (it wrote or rewrote it, or
  the section had none), replace that part with "`<version>`'s lead is the one an earlier run wrote, unchanged since:
  <what it covers>", taken from that part, with no word count. Each rebuild from `main` drops a lead only this pull
  request sets, and each run puts the same lead back, so the line stays the same on every run that keeps the lead.
  Never copy an `ok` lead finding's evidence into it: it names the run's pull requests. With none, write `- Nothing.`

Then stop. Say in two lines what changed and what needs a person.
