---
name: release-prep
description: "Keeps the Release pull request ready: on its assembled notes, checks the pull requests merged since the last run (everything since the stable release on a full pass) through subagents, applies their text edits, and writes status.md. Run only as /release-prep, after scripts/release/prep/plan.mjs has written plan.json."
---

# Release prep

You are the orchestrator of a release-prep run on the Release pull request (`changeset-release/main`). Subagents
check; you are the only writer, and you change the work tree only through `scripts/release/prep/apply.mjs` (step 4).
Everything else you write goes in `$RELEASE_PREP_OUT`. After you stop, the workflow derives the run's edit set from the
work tree (`export.mjs`), and the push step (`push.mjs`) commits it on the Release commit, pushes, and writes the status
comment with its hand-edit note, its own "Needs you (push step)" section and its markers. Work in order.

Never commit, stage, switch or check out, reset, stash, push, or run `gh` other than to read. Never run `plan.mjs`,
`export.mjs`, `push.mjs` or `release-version.mjs`. Keep subagent answers in files, not in memory: a full pass does not
fit in your context.

## 1. Plan

1. `RELEASE_PREP_OUT` must be an absolute path outside the checkout: files the run leaves inside it would count as
   its edits. When it is unset or inside the checkout, or `$RELEASE_PREP_OUT/plan.json` does not exist, write nothing
   and stop with: "No
   plan. For a local run, make a throwaway clone of the repository, run `node scripts/release/prep/plan.mjs <out-dir>`
   there (it checks out the Release commit), with `<out-dir>` an absolute path outside the clone, then run
   `/release-prep` in that clone with `RELEASE_PREP_OUT=<out-dir>`."
2. Read `plan.json`: `kind`, `since`, `watermark`, `release`, `prs`, `stable`, `stale`. Unless `kind` is
   `incremental` or `full`, write nothing and stop, naming the kind: a `reproduce`, `skip` or `foreign` run has no
   model step.
3. `git rev-parse HEAD` prints `release`, else write nothing and stop: the checkout is not the plan step's.
4. `mkdir -p "$RELEASE_PREP_OUT"/{findings,edits,undo,stale}`.

## 2. Baseline

The work tree is the Release commit (`release`: `main` at `watermark` with the release's version bump and assembled
notes) with the previous run's edits already applied. `.changelog/` and `.changeset/` are empty: the Release commit
moved their entries into `CHANGELOG.md` and `packs/*/CHANGELOG.md` as bullets.

Write `$RELEASE_PREP_OUT/baseline.md`, which every subagent reads:

- `stable` (npm `latest`, tag `v<stable>`); `watermark`, the commit on `main` the run checks through; `release`; the
  kind of run; and the **version released**: the first heading of `CHANGELOG.md`, `## <version> (<date>)`.
- The **release candidates rolled in**: each dated section of `CHANGELOG.md` below the first and above
  `## <stable> (`.
- The **entries since stable**, one per line, in order: each bullet of `CHANGELOG.md`'s first section and of the
  release candidates' sections, as `CHANGELOG.md <version> <type>: <opening words>`. Then, for each pack changelog
  the Release commit changed (`git diff --name-only <watermark> <release> -- 'packs/*/CHANGELOG.md'`), each bullet of
  its sections above the version npm `latest` has for that pack (`npm view <name> version`, the name from its
  `package.json`), the same way with its path.

Also note, for yourself:

- The **current lead**: the paragraph between the first heading of `CHANGELOG.md` and its first `### ` heading or
  bullet; none when there is none.
- The **checklist**: the items of `BEFORE_MERGING` in `scripts/release/release-version.mjs`, read as text (never
  import or run that file); each label is its opening bold text. With no item about skills and slash commands, add
  "Skills and slash commands: `skills/`, `plugins/*/skills/` and the `/rerail-*` commands in
  `src/harness/rerail-commands.ts` name only commands, flags and output the CLI has, and describe the engine as it is."
- The **previous status**: when `$RELEASE_PREP_OUT/previous-status.md` exists, read it (the plan step left it only
  when it checked it against the status comment's digest). Step 7 starts from it. Never read the status comment or the pull request's description instead.

## 3. Fan out

Start subagents with the Agent tool, several per message, at most eight running at once. Each prompt is the baseline
path, the agent's one item and what this step names for it, nothing else. Name each `<agent>-<item>`, the item as a
file-name slug.

- **Every run:** one `release-prep-pr` per number in `prs`. Its `earlier-entries` check covers the entries since
  stable the PR made false.
- **Full pass** (`kind` is `full`): one `release-prep-entry` per entry since stable; one `release-prep-docs` for the
  Documentation item; one `release-prep-checklist` per other checklist item, with its text, except Release notes and
  Scrub, which take one agent per range of pull requests. List the pull requests merged since stable first:

  ```bash
  git log --first-parent --name-only --format='@%h%x09%s' v<stable>..<watermark> | node --input-type=module -e '
  import { readFileSync } from "node:fs";
  import { shipsWithCore } from "./scripts/release/core-paths.mjs";
  for (const block of readFileSync(0, "utf8").split(/^@/mu).slice(1)) {
    const [head, ...paths] = block.split("\n").filter((line) => line !== "");
    const [sha, subject] = head.split("\t");
    const pr = / \(#(\d+)\)$/u.exec(subject);
    if (pr === null || subject.startsWith("Release (#")) continue;
    const core = paths.filter(shipsWithCore);
    const packs = [...new Set(paths.flatMap((path) => /^packs\/([^/]+)\//u.exec(path)?.[1] ?? []))].map((id) => `pack ${id}`);
    const shipping = [...core.slice(0, 5), ...(core.length > 5 ? [`${core.length - 5} more core paths`] : []), ...packs];
    console.log(`- #${pr[1]} ${sha} ${subject.slice(0, pr.index)}: ${shipping.join(", ") || "ships nothing"}`);
  }' > "$RELEASE_PREP_OUT/shipping-prs.md"
  ```

  Cut `shipping-prs.md` into ranges of about 25 lines. For each range, start one Release notes agent and one Scrub
  agent, naming the path of `shipping-prs.md` and the range's first and last line. Start one more Scrub agent, its range "tracked
  files", for the tracked files and the work tree's changelogs.
- **Stale edits:** write each edit in `stale` to `$RELEASE_PREP_OUT/stale/<n>.json` (`n` from 1) and name that file
  in the prompt of one agent, which redoes the edit or says why to drop it:
  - `{ "lead": ... }`: the lead agent runs (step 5); it needs no file.
  - An edit to `CHANGELOG.md` or a `packs/*/CHANGELOG.md`: the `release-prep-entry` of the bullet it changed or
    added (find it by the edit's text). On a full pass, name the file in that bullet's prompt; otherwise, or when the
    bullet is not in the tree, start one with the file as its item.
  - Any other path: the `release-prep-pr` of the PR in `prs` that changed the path
    (`git log --first-parent --format=%s <since>..<watermark> -- <path>` names it). With none, re-anchor it yourself
    only when the text it changes (its `old` less the lines `new` keeps) is still in the file verbatim, exactly once:
    only its anchor moved. Write the same change against that text to `edits/stale-<n>.json` and apply it as in step
    4. Otherwise, on a full pass, name the file in the prompt of the agent that owns the path (the docs agent for
    `README.md` and `docs/`, else the checklist item's agent); on an incremental run, drop it. Write
    `findings/stale-<n>.json` with one finding, item `stale <n>`, evidence `re-anchored` or `dropped: <why>`.

  Every stale edit dropped goes under "Needs you" with its file, what it changed and why it was dropped.

## 4. Collect and apply

As each agent answers (two fenced `json` blocks: findings, then edits), write the findings block to
`$RELEASE_PREP_OUT/findings/<agent>-<item>.json` and the edits block to `$RELEASE_PREP_OUT/edits/<agent>-<item>.json`.
An answer that is missing or does not parse, or that lacks a check its agent file names (`lead-impact` excepted),
counts as not checked: write a finding saying so (status `needs-you`, evidence "not checked: <why>") to its findings
file. Then apply its edits, one agent's file at a time, in the order they arrive:

```bash
node scripts/release/prep/apply.mjs "$RELEASE_PREP_OUT/edits/<agent>-<item>.json" "$RELEASE_PREP_OUT/undo/<agent>-<item>.json"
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
findings file holds a `lead-impact` finding whose evidence starts `upgrader:`, when `stale` holds a `{ lead }`, or on a
full pass. Give it the baseline path, the current lead verbatim, and every `upgrader:` line
(`grep -h upgrader: "$RELEASE_PREP_OUT"/findings/*`).

- `unchanged`: change nothing.
- `rewrite`: check `wc -w <<'LEAD'` gives 110 or fewer, else send it back once. Write
  `$RELEASE_PREP_OUT/edits/lead-release.json` as `{ "edits": [{ "lead": "<the new paragraph>" }] }` and apply it as in
  step 4: it sets the first section's lead whatever its heading's date. Write the reason as a `fixed` finding to
  `findings/lead-release.json`.

When the `PROMOTE` environment variable names a version, also start one `release-prep-lead` in mode
`promote <version>` with that version's dated lead (the paragraph under `## <version> (`). Apply a rewrite as
`{ "path": "CHANGELOG.md", "old": "<that lead>", "new": "<the new one>" }` (`edits/lead-promote.json`,
`findings/lead-promote.json`). With no such section, say so under "Needs you".

## 6. Check

```bash
node scripts/release/core-changelog-check.mjs <watermark>
git diff -U0 <release> -- CHANGELOG.md 'packs/*/CHANGELOG.md' | node --input-type=module -e '
import { readFileSync } from "node:fs";
import { releaseNoteRefusal } from "./scripts/release/release-notes.mjs";
let [file, line] = ["", 0];
for (const text of readFileSync(0, "utf8").split("\n")) {
  if (text.startsWith("+++ b/")) file = text.slice(6);
  else if (text.startsWith("@@")) line = Number(/\+(\d+)/u.exec(text)[1]);
  else if (text.startsWith("+")) {
    const refusal = text.startsWith("+- ") ? releaseNoteRefusal(text.slice(1)) : null;
    if (refusal !== null) console.log(`${file}:${line}: ${refusal.startsWith("names the ticket") ? "names an internal ticket id" : refusal}`);
    line += 1;
  }
}'
```

The first fails while the first section has no lead, or when the lead names a ticket, pull request or commit. The
second checks each bullet the run wrote and prints nothing when every one passes. Send a failure back once to the agent
whose edit wrote that text, apply its new edits, and run the checks again. When the failure stays, revert that agent's
sets, `undo/<agent>-<item>-retry.json` first, then `undo/<agent>-<item>.json`, each with
`node scripts/release/prep/apply.mjs "$RELEASE_PREP_OUT/undo/<file>"` and no second argument. Rewrite its `fixed`
findings as `needs-you` and put the failure under "Needs you"; when a revert is stale, say the text could not be
reverted. A check that cannot run is not a pass: say under "Needs you" that it did not run,
and why. Never quote a scrub hit from check output: say the file "names an internal ticket id".

## 7. Status

Write `$RELEASE_PREP_OUT/status.md` from `baseline.md`, the files in `findings/` and the previous status, not from
memory: the sections `## Checklist status`, `## Needs you` and `## Changes this run`, in that order, each a list, and
nothing else. Plain Markdown: no title, no hand-edit note, no `<!--` marker, no HTML, and no "Needs you (push step)"
heading; the push step writes those. It is public: no quoted scrub hit; keep it under 50,000 characters.

With a previous status that holds these sections, start from them and change only the lines this run's findings, edits
and checks affect, so the status comment stays the same where nothing changed. A previous status with none of them
counts as none: build the status afresh.

- **Checklist status:** one line per checklist item, `- **<label>** done: <what was checked, and the evidence>` or
  `- **<label>** left: <what is left>`. An item with a "not checked" finding, or an `ok` whose evidence names nothing
  checked, is left; a missing answer is not a check. The Scrub line is never done: it says the run covered internal
  ticket ids and old product names only, where it looked, and that customer names, internal names and internal URLs
  are the merger's to check.
- **Needs you:** `- <file or location>: <what is wrong, and what you propose>`, for every `needs-you` finding, every
  stale edit dropped, every set still stale or refused after its second try, every refused path, and every check that
  failed or did not run. Keep a previous line that still holds; remove one this run fixed. A scrub hit outside the
  editable files is named by location only: commit hash, PR number and field, or file and line. With none, write
  `- Nothing from the run's checks.`
- **Changes this run:** one line per file the work tree differs from the Release commit in
  (`git diff --name-only <release>` and `git ls-files --others --exclude-standard`),
  ``- `<path>`: <what changed and why>``. Say when an entry or doc a PR author wrote was corrected, retyped,
  shortened, merged or deleted. With none, write `- Nothing.`

Then stop. Say in two lines what changed and what needs a person.
