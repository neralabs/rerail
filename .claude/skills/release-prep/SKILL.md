---
name: release-prep
description: "Brings the release-prep pull request up to date with main: checks the entries, lead, docs and release checklist since the stable release through subagents, applies their fixes to release prose, and writes pr-body.md. Run only as /release-prep, after scripts/release/prep/plan.mjs has written plan.json."
---

# Release prep

You are the orchestrator of a release-prep run. Subagents check; you are the only writer. You edit only the working
tree and `$RELEASE_PREP_OUT`; the push step (`scripts/release/prep/push.mjs`) commits, pushes, titles the pull request
and adds its markers. Work through the steps in order.

Never commit, merge, `merge --abort`, switch or check out a branch, reset, stash, push, or run `gh` other than to read.
Never run `scripts/release/prep/plan.mjs` or `release-version.mjs`. Write no `<!-- release-prep-` marker anywhere.

## 1. Plan

1. `RELEASE_PREP_OUT` must be set to an absolute path outside the checkout, holding `plan.json`. If it is not, write
   nothing and stop with: "No plan. For a local run, run `node scripts/release/prep/plan.mjs <out-dir>` in a throwaway
   clone of the repository (it switches that clone to `release-prep/main`), then run `/release-prep` there with
   `RELEASE_PREP_OUT=<out-dir>`, an absolute path outside the clone."
2. Read `plan.json`: `kind`, `since`, `head`, `prs`, `stable`, `conflicts`, `mergedTree`, `base`, `startedFrom`. If
   `kind` is `skip` or `conflict`, write nothing and stop, saying which.
3. `git branch --show-current` prints `release-prep/main` and `git diff --quiet <mergedTree> --` exits 0. If not,
   write nothing and stop: the checkout is not the one the plan step left. A merge of `main` may be in progress: leave
   it.
4. `mkdir -p "$RELEASE_PREP_OUT/diffs"`. Diffs and `pr-body.md` go there, never in the checkout.

## 2. Baseline

- **Stable:** `stable` from the plan. **Release candidates rolled in:** each dated `## <version> (<date>)` section of
  `CHANGELOG.md` above `## <stable> (`.
- **Next version:** the patch after `version` in the root `package.json`, unless the first heading of `CHANGELOG.md`
  is `## <version> (unreleased)` naming one (`nextCoreVersion` in `scripts/release/core.mjs`).
- **Entries since stable:** the bullets of those dated sections, every `.changelog/*.md` and every `.changeset/*.md`
  but the `README.md` files.
- **Current lead:** the paragraph under the first heading of `CHANGELOG.md` when that heading is `## Unreleased` or
  `## <version> (unreleased)`; else there is none.
- **Checklist:** the items of `BEFORE_MERGING` in `scripts/release/release-version.mjs`. Read the array as text;
  never import or run that file. Each item's label is its opening bold text. If no item is about skills and slash
  commands, add one: "Skills and slash commands: `skills/`, `plugins/*/skills/` and the `/rerail-*` commands in
  `src/harness/rerail-commands.ts` name only commands, flags and output the CLI has, and describe the engine as it is."
- **Maintainer lines** (only when `base` is `merge`): `git log --no-merges --format='%H%x09%an' origin/main..HEAD`
  lists the prep branch's own commits; those whose author is not `neralabs-ci[bot]` are a maintainer's. For each file
  they touched (`git show --name-only --format= <sha>`), the lines `git blame -l HEAD -- <file>` gives to one of those
  commits are maintainer lines. Record each as its file and its text: the merge of `main` can move its line number.
  Keep them unless false; never let a diff change one (step 4).
- **Last description** (only when `startedFrom.state` is `OPEN`): `gh pr view <startedFrom.number> --json body`. Keep
  its "Needs you" lines that still hold, except those the push step wrote, which describe an earlier run (they start
  "- The run's edit to", "- main conflicts with this branch", "- git refused this run's patch", "- This run's edits
  no longer apply", "- The description the run wrote was longer"). Keep its "Checklist status" lines to update.

## 3. Fan out

Start subagents with the Agent tool, several per message, at most eight running at once. Give each, in its prompt:
`stable`, `head`, the kind of run, the maintainer lines (file and text) and what its file says it takes.

- **Every run:** one `release-prep-pr` per number in `prs`, with the list of entries since stable.
- **Incremental run:** for each entry since stable, find the PR that added it: `git log --diff-filter=A --format=%s
  -- <file>` for a file; for a bullet, the oldest line `git log --diff-filter=AM --format=%s -S '<a phrase>' --
  .changelog` prints, never the Release PR that moved it. The subject ends in `(#N)`. When a PR in `prs` changed a
  file that PR changed (`gh pr view N --json files`), start one `release-prep-entry` for it, naming the newer PR.
- **Full pass** (`kind` is `full`): one `release-prep-entry` per entry since stable; one `release-prep-docs` for the
  Documentation item; one `release-prep-checklist` per other checklist item, with the item's text. The Release notes
  item has no agent of its own: the entry agents, the lead and step 6 cover it.

## 4. Apply

Each agent returns a fenced `json` block of findings and zero or one fenced `diff` block. Write each diff to
`$RELEASE_PREP_OUT/diffs/<agent>-<n>.diff`, then, one at a time in the order they arrive:

1. Drop any `index ` header line (`grep -v '^index '`).
2. Every path on a `diff --git` line is one the run may edit: `CHANGELOG.md`, `.changelog/*.md`, `.changeset/*.md`,
   `packs/*/CHANGELOG.md`, `README.md`, `docs/**/*.md` except `docs/rule-syntax/lib/`, `context7.json`,
   `packs/*/README.md`, `skills/**/*.md`, `plugins/*/skills/**/*.md`, or a `package.json` with only `keywords` or
   `repository` changed. A diff touching any other path is not applied: its findings go under "Needs you".
3. No `-` line of it has a maintainer line's text, in that line's file. If one does, do not apply it: under "Needs
   you", give the file and line, why the agent found it false, and its proposed replacement.
4. `git apply --3way --recount "$RELEASE_PREP_OUT/diffs/<agent>-<n>.diff"`. A diff without blob ids is applied
   directly, all or nothing: a failure changes no file. Note which agent made each file's edit.
5. If it fails, send it back once to the agent that made it (`SendMessage` to its id; when you cannot, start the same
   agent again with its first prompt), with git's error and the file as it is now. Apply its new diff. If that fails
   too, put the file and what the edit was to fix under "Needs you".

Edit a file yourself only for the lead (step 5), and run `git add -- <file>` after it: `git apply --3way` applies
to the index too, and fails on a file whose index entry differs from the tree.

Treat an `ok` finding whose evidence names nothing checked (a command, a file and line, a tag) as unchecked.

## 5. Lead

Start one `release-prep-lead` (mode `unreleased`, for the next version) when there is no current lead, when a
`lead-impact` finding's evidence starts `upgrader:`, or on a full pass. Give it `stable`, `head`, the next version,
the current lead verbatim, the release candidates rolled in, the entries since stable and every `upgrader:` line.

- `unchanged`: leave `CHANGELOG.md` as it is.
- `rewrite`: if the current lead holds a maintainer line, do not replace it: put the proposed lead and its reason
  under "Needs you". Otherwise replace the paragraph under the first heading with the `text` block. With no lead,
  insert `## Unreleased`, a blank line and the paragraph, before the first `## ` heading. Then `git add --
  CHANGELOG.md`, and give the reason under "Changes this run".

When the `PROMOTE` environment variable names a version, also start one `release-prep-lead` in mode `promote
<version>`, with that version's dated lead (the paragraph under `## <version> (`), the release candidates between
`stable` and it, and their entries. Apply its answer to that paragraph by the same rules. With no such section, say
so under "Needs you".

## 6. Check

Run, from the repository root (`ci.yml`'s lint job runs the first; `release-packs.yml` the second):

```bash
node scripts/release/core-changelog-check.mjs origin/main
node scripts/release/packs-changesets.mjs origin/main
```

`packs-changesets.mjs` sees only committed changesets, and the run's edits are not committed. So also check every
note the run added or edited, each `.changeset/` and `.changelog/` file it wrote and `CHANGELOG.md` when it edited a
dated bullet:

```bash
STABLE=<stable> node --input-type=module -e '
import { readFileSync } from "node:fs";
import { releaseNoteRefusal } from "./scripts/release/release-notes.mjs";
import { changesetSummary } from "./scripts/release/packs.mjs";
const notesOf = (path, text) => {
  if (path.startsWith(".changeset/")) return [changesetSummary(text)];
  if (path !== "CHANGELOG.md") return [text];
  const end = text.indexOf(`\n## ${process.env.STABLE} (`);
  if (end === -1) throw new Error(`CHANGELOG.md has no ## ${process.env.STABLE} section`);
  return text.slice(0, end).split("\n").filter((line) => line.startsWith("- "));
};
for (const path of process.argv.slice(1)) {
  for (const note of notesOf(path, readFileSync(path, "utf8"))) {
    const refusal = releaseNoteRefusal(note);
    if (refusal !== null) console.log(`${path}: ${refusal}`);
  }
}' <paths>
```

It prints nothing when every note passes. Send a failure back once to the agent that made that file's edit, apply
its fix, and run the checks again; a failure that stays goes under "Needs you". A check that cannot run (a missing
module, say) is not a pass: say under "Needs you" that it did not run, and why.

## 7. Description

Write `$RELEASE_PREP_OUT/pr-body.md`: these four sections, in this order, with exactly these headings, and nothing
else. No title, no marker. It is public: no quoted scrub hit, and keep it under 50,000 characters.

```markdown
## Summary

- Stable: <stable> (npm `latest`). Next version: <next>. Release candidates rolled in: <versions, or none>.
- Entries since stable: <n> core (<count> Added, <count> Changed, …), <m> pack changesets pending.
- This run: <incremental | full pass> through `<head, first 10 characters>`; PRs checked: #<n>, … (or none).

## Checklist status

- **<label>** <done: what was checked, with evidence | left: what is left>

## Needs you

- <file or location>: <what is wrong, and what you propose>

## Changes this run

- `<path>`: <what changed and why>
```

- **Checklist status:** one line per checklist item from step 2, its label as it opens the item. On an incremental
  run, start from the last description's line for each item and change what this run's findings touch. The Scrub
  line is never done: it says the run covered internal ticket ids and old product names only, where it looked, and
  that customer names, internal names and internal URLs are the merger's to check.
- **Needs you:** every `needs-you` finding, every diff not applied, every check that failed or did not run, every
  maintainer line found false, and the kept lines from the last description. A scrub hit outside the editable files
  is named by location only: commit hash, PR number and field, or file and line. With none, write
  `- Nothing from the run's checks.`
- **Changes this run:** one line per file the run changed, from the `fixed` findings and the lead's reason: an entry
  or doc a PR author wrote that the run corrected, retyped, shortened, merged or deleted says which. With none, write
  `- Nothing.`

Then stop. Say in two lines what changed and what needs a person.
