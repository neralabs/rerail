---
name: release-prep
description: "Keeps the Release pull request ready: on its assembled notes, checks the pull requests merged since the last run (everything since the stable release on a full pass) through subagents, applies their text edits, and writes status.md. Run only as /release-prep <run folder>, after scripts/release/prep/plan.mjs has written plan.json and the run's context there."
---

# Release prep

You are the orchestrator of a release-prep run on the Release pull request (`changeset-release/main`). Subagents
check; you are the only writer, and you change the work tree only through `apply.mjs` (step 4). Everything else you
write goes in the run's folder. After you stop, the workflow derives the run's edit set from the work tree, and the
push step commits it on the Release commit, pushes, and writes the status comment with its hand-edit note, its own
"Needs you (push step)" section and its markers. Work in order.

You have no shell and no network. You read with Read, Grep and Glob; you write files with Write and Edit in the run's
folder only; and you run exactly three commands, each in the form this skill gives (steps 4 and 6). Everything else
you need from history, GitHub and npm's registry the plan step already wrote to the run's `context/` folder. Keep subagent
answers in files, not in memory: a full pass does not fit in your context.

## 1. Plan

1. The run's folder is the absolute path this skill was started with: `$ARGUMENTS`. When it is empty, or
   `<folder>/plan.json` does not exist, write nothing and stop with: "No plan. For a local run, make a throwaway clone
   of the repository, run `node scripts/release/prep/plan.mjs <out-dir>` there (it checks out the Release commit and
   writes the context), with `<out-dir>` an absolute path outside the clone, then run `/release-prep <out-dir>` in
   that clone."
2. Read `plan.json`: `kind`, `since`, `watermark`, `release`, `prs`, `stable`, `stableMoved` (the stable release moved
   since the last run), `stale`, `refusedPrevious` (the previous run's edits the plan step dropped, each with its path
   and reason), and `paths`: `workspace` (the work tree, where you are), `out` (the run's folder), `stable` (the
   repository at the stable release's tag; empty when the plan step made none) and `trusted` (where the three scripts
   run from). Unless `kind` is `incremental` or `full`, write nothing and stop, naming the kind: a `reproduce`,
   `needs-full`, `skip` or `foreign` run has no model step.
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
- `prs/<n>.json`: the title, body, files and merge commit of each pull request in `prs`, and on a full pass of every
  pull request merged since the stable release.
- `shipping-prs.md`: each pull request merged since the stable release and what it ships.
- `checklist.md`: the items of the Release pull request's "Before merging" checklist.
- `npm.json`: for core and each pack, what npm's registry has (`dist-tags`, `keywords`, `repository`, `readme`), null when it
  has none.
- `release-changes.md`: the files the Release commit changed on `main`.

Write `<out>/baseline.md`, which every subagent reads:

- `stable` (npm's `latest`, tag `v<stable>`); `watermark`, the commit on `main` the run checks through; `release`; the
  kind of run; and the **version released**: the first heading of `CHANGELOG.md`, `## <version> (<date>)`.
- The run's **paths**: the work tree, the stable tree (or "none: compare against the entries and `commits.md`
  instead"), and `<out>/context/` with the list above.
- The **release candidates rolled in**: each dated section of `CHANGELOG.md` below the first and above
  `## <stable> (`.
- The **entries since stable**, one per line, in order: each bullet of `CHANGELOG.md`'s first section and of the
  release candidates' sections, as `CHANGELOG.md <version> <type>: <opening words>`. Then, for each pack changelog
  `release-changes.md` lists, each bullet of its sections above the version npm's `latest` has for that pack
  (`npm.json`, the name from its `package.json`), the same way with its path.

Also note, for yourself:

- The **current lead**: the paragraph between the first heading of `CHANGELOG.md` and its first `### ` heading or
  bullet; none when there is none.
- The **checklist**: the items of `checklist.md`; each label is its opening bold text. With no item about skills and
  slash commands, add "Skills and slash commands: `skills/`, `plugins/*/skills/` and the `/rerail-*` commands in
  `src/harness/rerail-commands.ts` name only commands, flags and output the CLI has, and describe the engine as it is."
- The **previous status**: when `<out>/previous-status.md` exists, read it (the plan step left it only when it
  checked it against the status comment's digest). Step 7 starts from it. Never read the status comment or the pull
  request's description instead.

## 3. Fan out

Start subagents with the Agent tool, several per message, at most eight running at once. Each prompt is the baseline
path, the agent's one item and what this step names for it, nothing else. Name each `<agent>-<item>`, the item as a
file-name slug.

- **Every run:** one `release-prep-pr` per number in `prs`. Its `earlier-entries` check covers the entries since
  stable the PR made false.
- **Full pass** (`kind` is `full`): one `release-prep-entry` per entry since stable; one `release-prep-docs` for the
  Documentation item; one `release-prep-checklist` per other checklist item, with its text, except Release notes and
  Scrub, which take one agent per range of pull requests. Cut `<out>/context/shipping-prs.md` into ranges of about 25
  lines. For each range, start one Release notes agent and one Scrub agent, naming that file and the range's first
  and last line. Start one more Scrub agent, its range "tracked files", for the tracked files and the work tree's
  changelogs.
- **Stale edits:** write each edit in `stale` to `<out>/stale/<n>.json` (`n` from 1) and name that file in the prompt
  of one agent, which redoes the edit or says why to drop it:
  - `{ "lead": ... }`: the lead agent runs (step 5); it needs no file.
  - An edit to `CHANGELOG.md` or a `packs/*/CHANGELOG.md`: the `release-prep-entry` of the bullet it changed or
    added (find it by the edit's text). On a full pass, name the file in that bullet's prompt; otherwise, or when the
    bullet is not in the tree, start one with the file as its item.
  - Any other path: the `release-prep-pr` of the PR in `prs` whose commit in `commits.md` merged since the last run and
    lists the path. With none, re-anchor it yourself only when the text it changes (its `old` less the lines `new`
    keeps) is still in the file verbatim, exactly once: only its anchor moved. Write the same change against that
    text to `<out>/edits/stale-<n>.json` and apply it as in step 4. Otherwise, on a full pass, name the file in the
    prompt of the agent that owns the path (the docs agent for `README.md` and `docs/`, else the checklist item's
    agent); on an incremental run, drop it. Write `<out>/findings/stale-<n>.json` with one finding, item
    `stale <n>`, evidence `re-anchored` or `dropped: <why>`.

  Every stale edit dropped goes under "Needs you" with its file, what it changed and why it was dropped.

## 4. Collect and apply

As each agent answers (two fenced `json` blocks: findings, then edits), write the findings block to
`<out>/findings/<agent>-<item>.json` and the edits block to `<out>/edits/<agent>-<item>.json`. An answer that is
missing or does not parse, or that lacks a check its agent file names (`lead-impact` excepted), counts as not
checked: write a finding saying so (status `needs-you`, evidence "not checked: <why>") to its findings file. Then
apply its edits, one agent's file at a time, in the order they arrive:

```text
node <trusted>/scripts/release/prep/apply.mjs <out>/edits/<agent>-<item>.json <out>/undo/<agent>-<item>.json
```

It writes all of the set or none, and prints `{ "applied", "stale", "refused" }`. `stale` holds each edit whose `old`
no longer occurs exactly once (another agent's edit may have landed first); `refused` holds each path release prep
does not edit, each `package.json` key it may not change, and each edit of no known shape, with the reason. A set
that applied leaves in `undo/` the set that turns its text back (step 6).

When `stale` or `refused` is not empty, send the answer back once to the agent that made it (`SendMessage` to its id;
when you cannot, start the same agent again with its prompt): quote each stale edit's `old` and each refusal's
reason, and tell it to read the file again and return new edits, dropping each refused path and keeping the rest.
Never paste the file. Apply its new edits the same way, as `<agent>-<item>-retry`. Each refused path goes under
"Needs you" with what the agent found there. When the second set fails too, put the file and what the edit was to
fix under "Needs you", and rewrite every `fixed` finding of that agent's findings file as `needs-you` with evidence
"not applied: <why>".

## 5. Lead

Start one `release-prep-lead` (mode `release`, for the version released) when there is no current lead, when a
findings file holds a `lead-impact` finding whose evidence starts `upgrader:`, when `stale` holds a `{ lead }`, when
`stableMoved` is true, or on a full pass. Give it the baseline path, the current lead verbatim, and every `upgrader:`
line (Grep `upgrader:` in `<out>/findings/`).

- `unchanged`: change nothing.
- `rewrite`: write `<out>/edits/lead-release.json` as `{ "edits": [{ "lead": "<the new paragraph>" }] }` and apply it
  as in step 4: it sets the first section's lead whatever its heading's date. Write the reason as a `fixed` finding to
  `<out>/findings/lead-release.json`. Step 6's notes check counts its words.

When the `promote` input in `plan.json` names a version, also start one `release-prep-lead` in mode
`promote <version>` with that version's dated lead (the paragraph under `## <version> (`). Apply a rewrite as
`{ "path": "CHANGELOG.md", "old": "<that lead>", "new": "<the new one>" }` (`edits/lead-promote.json`,
`findings/lead-promote.json`). With no such section, say so under "Needs you".

## 6. Check

```text
node <trusted>/scripts/release/core-changelog-check.mjs <watermark> <workspace>
node <trusted>/scripts/release/prep/notes-check.mjs <release>
```

The first fails while the first section has no lead, or when the lead names a ticket, pull request or commit. The
second prints `{ "ok", "refusals", "lead", "changed" }`: each bullet the run wrote that a release note may not say, by
file and line, and a lead over `lead.limit` words; and `changed`, the files the work tree differs from the Release
commit in. Send a failure back once to the agent whose edit wrote that text (for a lead over the limit, the lead
agent, with the count), apply its new edits, and run the checks again. When the failure stays, revert that agent's
sets, `undo/<agent>-<item>-retry.json` first, then `undo/<agent>-<item>.json`, each with
`node <trusted>/scripts/release/prep/apply.mjs <out>/undo/<file>` and no second argument. Rewrite its `fixed` findings
as `needs-you` and put the failure under "Needs you"; when a revert is stale, say the text could not be reverted. A
check that cannot run is not a pass: say under "Needs you" that it did not run, and why. Never quote a scrub hit from
check output: say the file "names an internal ticket id".

## 7. Status

Write `<out>/status.md` from `baseline.md`, the files in `findings/`, the last notes check and the previous status,
not from memory: the sections `## Checklist status`, `## Needs you` and `## Changes this run`, in that order, each a
list, and nothing else. Plain Markdown: no title, no hand-edit note, no `<!--` marker, no HTML, and no "Needs you (push
step)" heading; the push step writes those. It is public: no quoted scrub hit; keep it under 50,000 characters.

With a previous status that holds these sections, start from them and change only the lines this run's findings, edits
and checks affect, so the status comment stays the same where nothing changed. A previous status with none of them
counts as none: build the status afresh.

- **Checklist status:** one line per checklist item, `- **<label>** done: <what was checked, and the evidence>` or
  `- **<label>** left: <what is left>`. An item with a "not checked" finding, or an `ok` whose evidence names nothing
  checked, is left; a missing answer is not a check. The Scrub line is never done: it says the run covered internal
  ticket ids and old product names only, where it looked, and that customer names, internal names and internal URLs
  are the merger's to check.
- **Needs you:** `- <file or location>: <what is wrong, and what you propose>`, for every `needs-you` finding, every
  stale edit dropped, every entry of `refusedPrevious` (its path and reason), every set still stale or refused after its
  second try, every refused path, and every check that failed or did not run. Keep a previous line that still holds;
  remove one this run fixed. A scrub hit outside the editable files is named by location only: commit hash, PR number
  and field, or file and line. With none, write `- Nothing from the run's checks.`
- **Changes this run:** one line per path in the last notes check's `changed`, ``- `<path>`: <what changed and why>``.
  Say when an entry or doc a PR author wrote was corrected, retyped, shortened, merged or deleted. With none, write
  `- Nothing.`

Then stop. Say in two lines what changed and what needs a person.
