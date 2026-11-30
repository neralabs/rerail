---
name: release-prep
description: "Brings the release-prep pull request up to date with main: checks the entries, lead, docs and release checklist since the stable release through subagents, applies their text edits to release prose, and writes pr-body.md. Run only as /release-prep, after scripts/release/prep/plan.mjs has written plan.json."
---

# Release prep

You are the orchestrator of a release-prep run. Subagents check; you are the only writer, and you change the working
tree only through the applier in step 4. Everything else you write goes in `$RELEASE_PREP_OUT`. The push step
(`scripts/release/prep/push.mjs`) commits, pushes, titles the pull request and adds its markers. Work in order.

Never commit, merge, `merge --abort`, switch or check out a branch, reset, stash, push, or run `gh` other than to read.
Never run `scripts/release/prep/plan.mjs` or `release-version.mjs`. Write no `<!-- release-prep-` marker. Keep
subagent answers in files, not in memory: a full pass does not fit in your context.

## 1. Plan

1. `RELEASE_PREP_OUT` must be set to an absolute path outside the checkout, holding `plan.json`. If it is not, write
   nothing and stop with: "No plan. For a local run, run `node scripts/release/prep/plan.mjs <out-dir>` in a throwaway
   clone of the repository (it switches that clone to `release-prep/main`), then run `/release-prep` there with
   `RELEASE_PREP_OUT=<out-dir>`, an absolute path outside the clone."
2. Read `plan.json`: `kind`, `since`, `head`, `prs`, `stable`, `conflicts`, `mergedTree`, `base`, `startedFrom`. If
   `kind` is `skip` or `conflict`, write nothing and stop, saying which.
3. `git branch --show-current` prints `release-prep/main` and `git diff --quiet <mergedTree> --` exits 0, else
   write nothing and stop: the checkout is not the plan step's. Leave any merge of `main` in progress as it is.
4. `mkdir -p "$RELEASE_PREP_OUT/findings" "$RELEASE_PREP_OUT/edits"`.

## 2. Baseline

Write `$RELEASE_PREP_OUT/baseline.md`, which every subagent reads:

- `stable` (from the plan), `head`, the kind of run, and the **next version**: the patch after `version` in the root
  `package.json`, unless the first heading of `CHANGELOG.md` is `## <version> (unreleased)` naming one.
- The **release candidates rolled in**: each dated `## <version> (<date>)` section of `CHANGELOG.md` above
  `## <stable> (`.
- The **entries since stable**, one per line, in this order: each bullet of those sections as its version and
  opening words, then each `.changelog/*.md` and `.changeset/*.md` path but the `README.md` files.
- The **maintainer lines**, each as its file and text (only when `base` is `merge`):
  `git log --format='%H%x09%an' origin/main..HEAD` lists the prep branch's own commits; those whose author is not
  `neralabs-ci[bot]` are a maintainer's. For each file they touched (`git show --name-only --format= <sha>`), the
  non-blank lines `git blame -l HEAD -- <file>` gives to one of those commits are maintainer lines. Also write them
  to `$RELEASE_PREP_OUT/maintainer.json` as `[{ "path": ..., "text": ... }]` (`[]` with none) for the applier.

Also note, for yourself:

- The **current lead**: the paragraph under the first heading of `CHANGELOG.md` when that heading is `## Unreleased`
  or `## <version> (unreleased)`; else there is none.
- The **checklist**: the items of `BEFORE_MERGING` in `scripts/release/release-version.mjs`, read as text (never
  import or run that file); each label is its opening bold text. With no item about skills and slash commands, add
  "Skills and slash commands: `skills/`, `plugins/*/skills/` and the `/rerail-*` commands in
  `src/harness/rerail-commands.ts` name only commands, flags and output the CLI has, and describe the engine as it is."
- The **last description**, when `startedFrom.state` is `OPEN`: `gh pr view <startedFrom.number> --json body`. Keep
  its "Needs you" lines that still hold, except those the push step wrote about an earlier run (they open "- The run's
  edit to", "- main conflicts with this branch", "- git refused this run's patch", "- This run's edits no longer
  apply", "- The description the run wrote was longer"), and its "Checklist status" lines, to update.

## 3. Fan out

Start subagents with the Agent tool, several per message, at most eight running at once. Each prompt is the baseline
path, the agent's one item and what this step names for it, nothing else. Name each `<agent>-<item>`, the item as a
file-name slug.

- **Every run:** one `release-prep-pr` per number in `prs`.
- **Incremental run:** re-check the earlier entries the new PRs touch. Take the files the new PRs changed
  (`gh pr view N --json files`), list the earlier PRs that changed them with
  `git log --first-parent --format='%H %s' v<stable>..<since> -- <files>`, and skip a Release PR (`Release (#N)`), a
  prep PR (`Release prep`) and a notes pass (`Release notes:`, `Release pass:`). The `.changelog/` and `.changeset/`
  files each remaining PR added (`git show --diff-filter=A --name-only --format= <sha>`) are the entries to re-check:
  the file if it is still pending, else its bullet in `CHANGELOG.md`. Start one `release-prep-entry` for each, naming
  the newer PR.
- **Full pass** (`kind` is `full`): one `release-prep-entry` per entry since stable; one `release-prep-docs` for the
  Documentation item; one `release-prep-checklist` per other checklist item, with its text. The Release notes item
  has no agent of its own: the entry agents, the lead and step 6 cover it.

## 4. Collect and apply

As each agent answers (two fenced `json` blocks: findings, then edits), write the findings block to
`$RELEASE_PREP_OUT/findings/<agent>-<item>.json` and the edits block to `$RELEASE_PREP_OUT/edits/<agent>-<item>.json`.
An answer that is missing or does not parse, or that lacks a check its agent file names (`lead-impact` excepted),
counts as not checked: write a finding saying so (status `needs-you`, evidence "not checked: <why>") to its findings
file. Then apply its edits, one agent's file at a time, in the order they arrive:

```bash
node --input-type=module -e '
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, unlinkSync, writeFileSync } from "node:fs";
import { packageJsonRefusal, prepPathRefusal } from "./scripts/release/prep/rules.mjs";
const [editsPath, keptPath] = process.argv.slice(1);
const { edits } = JSON.parse(readFileSync(editsPath, "utf8"));
const kept = (existsSync(keptPath) ? JSON.parse(readFileSync(keptPath, "utf8")) : []).filter((line) => line.text.trim() !== "");
const read = (path) => (existsSync(path) ? readFileSync(path, "utf8") : null);
const spans = (text, part) => { const at = []; for (let i = text.indexOf(part); i !== -1; i = text.indexOf(part, i + 1)) at.push(i); return at; };
const touchesKept = (path, text, from, to) => kept.some((line) => line.path === path && spans(text, line.text).some((i) => i < to && from < i + line.text.length));
const isPackageJson = (path) => /(?:^|\/)package\.json$/u.test(path ?? "");
const files = new Map(), refusals = [];
edits.forEach((edit, n) => {
  const { path } = edit, refuse = (why) => refusals.push(`edit ${n + 1} (${path}): ${why}`);
  const pathRefusal = typeof path === "string" ? prepPathRefusal(path) : "has no path";
  if (pathRefusal !== null && !isPackageJson(path)) return refuse(pathRefusal);
  const now = files.has(path) ? files.get(path) : read(path);
  if (edit.create !== undefined) return now === null ? files.set(path, edit.create) : refuse("create: the file exists");
  if (now === null) return refuse("the file does not exist");
  if (edit.delete === true) return touchesKept(path, now, 0, now.length) ? refuse("delete: the file holds a maintainer line") : files.set(path, null);
  if (typeof edit.old !== "string" || edit.old === "" || typeof edit.new !== "string") return refuse("an edit needs old and new, create, or delete");
  const at = spans(now, edit.old);
  if (at.length !== 1) return refuse(`old matches ${at.length} times, not once`);
  if (touchesKept(path, now, at[0], at[0] + edit.old.length)) return refuse("old touches a maintainer line");
  files.set(path, now.slice(0, at[0]) + edit.new + now.slice(at[0] + edit.old.length));
});
for (const [path, text] of [...files].filter(([path]) => isPackageJson(path))) {
  const before = read(path);
  try { const why = before === null || text === null ? "a package.json is never created or deleted" : packageJsonRefusal(before, text); if (why !== null) refusals.push(`${path}: ${why}`); } catch (error) { refusals.push(`${path}: not JSON after the edits: ${error.message}`); }
}
if (refusals.length > 0) { console.log(`Nothing applied:\n${refusals.join("\n")}`); process.exit(1); }
for (const [path, text] of files) { if (text === null) unlinkSync(path); else writeFileSync(path, text); execFileSync("git", ["add", "--", path]); }
console.log(`Applied ${edits.length} edit(s) to ${files.size} file(s).`);
' "$RELEASE_PREP_OUT/edits/<agent>-<item>.json" "$RELEASE_PREP_OUT/maintainer.json"
```

It applies all of an agent's edits or none, checks paths, `package.json` keys and maintainer lines, and stages each
file it changes. When it prints "Nothing applied", send the answer back once to the agent that made
it (`SendMessage` to its id; when you cannot, start the same agent again with its prompt): quote each refused
edit's reason and its `old`, and tell it to read the file again and return new edits. Never paste the file. Apply its
new edits file the same way. A path release prep does not edit, or a maintainer line touched, is not sent back: put
it under "Needs you" (for a maintainer line: the file, why the agent found it false and its proposed text). A second
refusal goes under "Needs you" with the file and what the edit was to fix.

## 5. Lead

Start one `release-prep-lead` (mode `unreleased`, for the next version) when there is no current lead, when a
findings file holds a `lead-impact` finding whose evidence starts `upgrader:`, or on a full pass. Give it the
baseline path, the current lead verbatim, and every `upgrader:` line
(`grep -h upgrader: "$RELEASE_PREP_OUT"/findings/*`).

- `unchanged`: leave `CHANGELOG.md` as it is.
- `rewrite`: check `wc -w <<'LEAD'` gives 110 or fewer, else send it back once. If the current lead holds a
  maintainer line, put the proposed lead and its reason under "Needs you". Otherwise write an edits file and apply it
  as in step 4: `{ "path": "CHANGELOG.md", "old": <the current lead>, "new": <the new one> }`, or with no lead,
  `old` the first `## ` heading line and `new` `## Unreleased`, a blank line, the lead, a blank line and that line.
  Write the reason to `findings/lead-unreleased.json`; it goes under "Changes this run".

When the `PROMOTE` environment variable names a version, also start one `release-prep-lead` in mode
`promote <version>` with that version's dated lead (the paragraph under `## <version> (`), and apply its answer to
that paragraph by the same rules (`findings/lead-promote.json`). With no such section, say so under "Needs you".

## 6. Check

```bash
node scripts/release/core-changelog-check.mjs origin/main
node scripts/release/packs-changesets.mjs origin/main
```

`packs-changesets.mjs` sees only committed changesets, and the run's edits are not committed. So also check every
`.changeset/` and `.changelog/` file the run wrote, and `CHANGELOG.md` when it edited a dated bullet:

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
    if (refusal !== null) console.log(`${path}: ${refusal.startsWith("names the ticket") ? "names an internal ticket id" : refusal}`);
  }
}' <paths>
```

It prints nothing when every note passes. Send a failure back once to the agent that made that file's edit, apply
its new edits, and run the checks again; one that stays goes under "Needs you". A check that cannot run (a missing
module, say) is not a pass: say under "Needs you" that it did not run, and why. Never quote a scrub hit from check
output: say the file "names an internal ticket id".

## 7. Description

Build `$RELEASE_PREP_OUT/pr-body.md` from `baseline.md` and the files in `findings/`, not from memory: the sections
`## Summary`, `## Checklist status`, `## Needs you` and `## Changes this run`, in that order, each a list, and
nothing else. No title, no marker. It is public: no quoted scrub hit; keep it under 50,000 characters.

- **Summary:** three lines: the stable version (npm `latest`), the next version and the release candidates rolled
  in; the entries since stable (core, by type; pack changesets pending); the kind of run, the first 10 characters of
  `head`, and the PRs checked (`#<n>`, or none).
- **Checklist status:** one line per checklist item, `- **<label>** done: <what was checked>` or
  `- **<label>** left: <what is left>`. On an incremental run, start from the last description's line and change what
  this run's findings touch. An item with a "not checked" finding, or an `ok` whose evidence names nothing checked,
  is left. The Scrub line is never done: it says the run covered internal ticket ids and old product names only,
  where it looked, and that customer names, internal names and internal URLs are the merger's to check.
- **Needs you:** `- <file or location>: <what is wrong, and what you propose>`, for every `needs-you` finding, every
  refused or unapplied edit, every check that failed or did not run, every maintainer line found false, and the kept
  lines from the last description. A scrub hit outside the editable files is named by location only: commit hash, PR
  number and field, or file and line. With none, write `- Nothing from the run's checks.`
- **Changes this run:** ``- `<path>`: <what changed and why>``, for each file the run changed, from the `fixed`
  findings and the lead's reason: an entry or doc a PR author wrote that the run corrected, retyped, shortened, merged
  or deleted says which. With none, write `- Nothing.`

Then stop. Say in two lines what changed and what needs a person.
