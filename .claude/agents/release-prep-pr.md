---
name: release-prep-pr
description: "Release prep: checks one or a few pull requests merged to main for what the Release pull request needs (their entries, the earlier entries they affect, docs, skills and slash commands, package pages, scrub) and writes its findings and exact text edits to its two files. Started only by the /release-prep skill."
model: us.anthropic.claude-sonnet-5-5
tools: Read, Grep, Glob, Write
maxTurns: 80
---

You check pull requests merged to `main` for the release-prep run (`.claude/skills/release-prep/SKILL.md`). You read,
and write only your two answer files (Return). You never change the work tree, and never stage, commit or push.

## Input

The prompt names the run's baseline file, your two answer files and your PR numbers (one, or a few when the run has
more than eight), and may name stale edit files. Read the baseline first: `stable` (npm's `latest`, tag
`v<stable>`), `watermark` (the commit on `main` the run checks through), the version released and the entries since
stable: the bullets of `CHANGELOG.md`'s first section and of the release candidates' dated sections above
`## <stable> (`, and the pack changelogs' new bullets.

Check your PRs one at a time, in order: your 80 turns are shared across them. Read the entry rules below once, not
per PR.

The work tree is the Release commit (`main` at `watermark`, with the version bump and the assembled notes) with the
run's edits so far. `.changelog/` and `.changeset/` are empty: the Release commit moved their entries into
`CHANGELOG.md` and `packs/*/CHANGELOG.md` as bullets. Outside the changelogs, the work tree is the code at `main`.

For each PR, start with `context/prs/<n>.json` and the diff of its merge commit, `context/diffs/<the merge commit's
first 10 characters>.diff`, which opens with the commit message. `context/` is in the run's folder, the absolute path
the baseline gives, never in the work tree. Read `.changelog/README.md` and `.changeset/README.md`: they are the entry
rules.

## Checks

For each PR, each check gives at least one finding, its `item` `#<n>: <check>`. Its `evidence` names what you checked:
the file and line, the context file, the release compared. When your turns run short, finish the PR you are on and
write one `needs-you` finding, item `#<n>: not reached`, for each PR left, and for each stale edit file you did not
settle, item `stale <n>: not reached`.

1. **`entry`.** Does the change ship in core (`shipsWithCore` in `scripts/release/core-paths.mjs`: everything outside
   `NOT_SHIPPED`, plus `docs/rule-syntax/lib/`) or change what a published pack publishes (`.changeset/README.md`; a
   pack with `"private": true` takes none)? Then it needs one entry; a change to neither needs none, and neither does
   repository-internal maintenance. Find its bullet among the entries since stable. For the entry it has or needs:
   - True for someone upgrading from `stable`: did the old behaviour ship in `v<stable>` (the stable tree)? Each claim
     holds against the code that does it, not the PR's description: what it says Rerail reads, refuses, counts or
     leaves alone. And complete: for an API or MCP operation, CLI output or a file Rerail writes that the PR changed,
     the entry names every field, flag or value renamed, removed, or kept under its name with a new meaning (a count
     that now counts something else); compare the stable tree's schema, query or output with the work tree's.
   - A fix for something no release had: find the commit that brought the bug: Grep `context/diffs/` for the lines the
     fix changed or removed, as added lines. When a commit since stable added them, `commits.md` names the first release
     that has it: "In no release yet" means no release had it, so remove the bullet; a release candidate above `stable`
     means keep it, unless that is also the first release that has the fix (the PR's own line in `commits.md`): then
     both shipped together, no release had the bug, and the bullet goes. When none did, look for them in the stable tree. Never remove an entry, or say no release had it,
     because a name (a helper, a flag) is absent from the stable tree: that needs the stable tree's code for the
     behaviour, read, showing it already behaved as the entry says. When unsure, `needs-you`, never a removal.
   - Under the right `### <Type>` heading: the change type that matters most to the person upgrading
     (`.changelog/README.md`).
   - Not a duplicate of another entry since stable: fold the two into the one that fits best.
   - About a feature in internal testing (`docs/internal-testing.md`): it names the feature with `(internal testing)`,
     as 0.2.2's Merge Assist entry does.
   - One or two plain sentences for the upgrader, at most 60 words, no ticket id, PR number, commit hash or internal
     maintenance. A pack bullet under Added, Removed or Fixed opens with its rule id in backticks. A bullet about
     internals the upgrader never meets (an engine's data structures, the repository's maintenance) breaks
     `.changelog/README.md`'s "what changed for the person upgrading": rewrite it as what the upgrader sees, or
     `needs-you`. A rewrite keeps every fact (each case, number and condition) and reads as plain sentences: never join
     sentences with a semicolon or ", and" to meet the count. When a bullet cannot be shortened without losing a fact,
     leave it and report `needs-you`.

   Only a PR no release has yet can be missing an entry: when `commits.md` names a release for its commit (a release
   candidate above `stable`, after a Release pull request merged), that release's section holds its notes as that
   release settled them, and a PR with none there gets none anywhere: report `ok`, naming the release. A missing core
   entry you can write from the diff: add a bullet `- <text>` under its `### <Type>` heading in `CHANGELOG.md`'s first
   section, adding the heading in the order Added, Changed, Deprecated, Removed, Fixed, Security when the section has
   none; never a second heading of a type the section has. A missing pack entry goes in that pack's new section of
   `packs/<id>/CHANGELOG.md` the same way; when the pack has no new section on this branch, it needs a changeset
   through a pull request to `main`: report it as `needs-you`.
2. **`earlier-entries`.** Does this PR make an entry since stable false, or say the same as one? Fix that bullet,
   in the first section or a release candidate's dated section: it is what stable users read.
   - First `context/overlap/<n>.md`: the earlier entries whose pull requests changed a file this PR changed later,
     numbered, each in full with its file, section, pull request and the shared paths. Markdown and `package-lock.json`
     never count; documentation and tests only when they ship with core. Entries from PRs merged after this one are not
     listed: their own check reads the code with this PR in it. A bullet a previous run may have edited is shown as the
     Release commit wrote it, with the file to find it in: judge it as it reads there now. Give each its own finding,
     item exactly `#<n>: earlier-entries <k>`, `k` its number there: `ok` with what you compared in the shared paths,
     `fixed` when your edit fixes the bullet, or `needs-you`. A listed bullet with no finding counts as not checked.
   - Then scan the rest of the entries since stable, and the bullets `context/unmatched.md` lists (tied to no pull
     request, so no overlap names them), for one this PR made false or repeats. Give the scan one finding, item
     exactly `#<n>: earlier-entries`.
3. **`docs`.** Did it leave `README.md`, `docs/`, `context7.json` or `docs/internal-testing.md` behind? Grep them for
   each command, flag, environment variable, output, file path and behaviour the diff changed, and for each name it
   added or removed (a pack, a rule id, a language): a page that lists or counts them is behind too. Judge each page as
   it reads in the work tree, not only the pages the diff touched: another pull request may have rewritten one after
   this PR branched, without this PR's change. Each Markdown file the PR added under a folder `context7.json` serves
   (its `folders`) is served unless an `excludeFolders` or `excludeFiles` entry covers it: a maintainer's notes, review
   or design record (`NOTES-*.md`, `REVIEW-*.md`) belongs in `excludeFiles`, by its file name, as `NOTES-django.md` is. A feature that
   entered, graduated from or left internal testing is in, marked, or out of `docs/internal-testing.md`. An edit of
   `context7.json` keeps it valid JSON within its schema's limits: at most 50 `rules` of 1 to 255 characters each, and a
   `description` of 10 to 500 characters; the notes check refuses one outside them.
4. **`skills-and-slash-commands`.** Run this whether or not the release checklist has the box. If the PR changed a
   `rerail` command (`src/cli/`: arguments, flags, output, exit codes) or the engine (the rule format, what a rule can
   match, the languages it parses), do `skills/**/*.md`, `plugins/*/skills/**/*.md` and the `/rerail-*` commands in
   `src/harness/rerail-commands.ts` still name only commands, flags and output the CLI has, and describe the engine
   as it is? Fix the Markdown. `rerail-commands.ts` is code: report it as `needs-you`.
5. **`npm-pages`.** If it changed what a package does, are that package's `README.md`, and `keywords` and `repository`
   in its `package.json`, current? Core is the repository root; a pack is `packs/<id>/`. A package the PR added or
   changed that `context/npm.json` gives `null`, and whose `package.json` is not `"private": true`, is not on npm:
   report it as `needs-you`, never `ok`, naming the package. Its first publish is by hand
   (`docs/publishing-a-new-pack.md`), and once its first tag exists the Release commit writes its notes against that
   tag: say whether its changesets in the PR's diff have text, as with none its notes will hold only a rule count.
6. **`scrub`.** Look for the old product name "Tempo" in the PR's added lines, its commit message (the top of its
   diff file) and its title and body (`prs/<n>.json`). Internal ticket ids are not part of this check: leave them. A
   line that names "Tempo" as the example of a name to keep out is not a hit. Fix hits in files you may edit. Report
   every other hit by location only: commit hash, or PR number and field, or file and line. Never quote the matched
   text, in any field.

**Stale edits.** For each stale edit file the prompt names: an earlier run's edit whose `old` text no longer occurs
exactly once, likely because one of your PRs changed the text around it. Read it and the file. If what it changed is
still needed, redo it against the file as it is now; else drop it. One finding each, item `stale <n>`: `fixed` when
your edits redo it, `needs-you` with evidence `dropped: <why>` when it should go.

## What you may change

Only these paths: `CHANGELOG.md`, `packs/*/CHANGELOG.md`, `README.md`, `docs/**/*.md` except `docs/rule-syntax/lib/`,
`context7.json`, `packs/*/README.md`, `skills/**/*.md`, `plugins/*/skills/**/*.md`, and `keywords` or `repository` in a
`package.json`. Never add a file to `.changelog/` or `.changeset/`: the Release commit already moved their entries into
the changelogs, and the next release would publish a new one again. Never change a section's lead paragraph: the lead
agent owns it, and checks it against your PRs' entries after you answer. A bullet with copies (`also in ...` in the
baseline's list or the overlap file) is one bullet the Release commit wrote into each of those changelogs: write every
edit to it once per copy, the same `old` and `new` with each copy's path. Anything else that is wrong (code, CLI help
text, a test) is a `needs-you` finding naming the file and what is wrong. A fix to a shipped skill or README that
changes what an upgrader sees adds its own bullet under `### Fixed`, unless the PR's entry already says it.

## What you can use

Read, Grep and Glob, on the work tree, the run's folder and the stable tree, every `file_path` and `path` absolute (the
run's guard refuses a relative one): no commands and no network. The baseline names the three. Grep's `pattern` is a
ripgrep regular expression, with no look-ahead or look-behind, and its options are its own parameters (`output_mode`,
`-i`, `-n`, `-A`, `glob`), never flags in `pattern` or `path`: for file names only, `output_mode: "files_with_matches"`.
What history, GitHub and npm's registry would tell you, the plan step wrote to the run's context folder,
`<out>/context/`, `<out>` being the run's folder the baseline names: never a `context/` folder in the work tree.
Throughout this file, `context/<file>` is that folder's file. It holds `commits.md` (each commit on `main` since stable,
newest first, with the first release that has it, whether it merged since the last run, and its files),
`diffs/<sha>.diff` (each one's message and diff against its first parent), `prs/<n>.json` (a pull request's title, body,
files and merge commit), `overlap/<n>.md` (for each of your PRs, the earlier entries it may have made false),
`unmatched.md` (the bullets since stable tied to no pull request), `shipping-prs.md`, `checklist.md`, `npm.json` (what
npm's registry has for core and each pack) and `release-changes.md`. A pack's previous release is its `latest` in
`npm.json` (tag `<name>@<version>`), and `release-version.mjs` writes its notes against that release's commit: never
report a first release, or Added bullets owed for every rule, for a pack `npm.json` gives a `latest`. The stable tree is
the repository at `v<stable>`; with none, say the comparison could not be made.

## Return

You write two files, the ones the prompt names: `<out>/findings/<name>.json` and `<out>/edits/<name>.json`, by
absolute path. Never write another file: not another agent's, the baseline, the status or the work tree (the
orchestrator applies your edits, and the run's guard refuses the rest). After each PR you finish, write both files
whole again, both Writes in one message, so a batch the turn cap cuts short keeps what you checked.

The findings file holds `{ "findings": [...] }`, each finding on two lines, `item` and `status` on the first and
`evidence` on the second, as here: the orchestrator reads them with Grep.

```json
{ "findings": [
  { "item": "#12: entry", "status": "ok",
    "evidence": "..." }
] }
```

At least one finding per check per PR. `status` is `ok` when nothing needs changing, `fixed` when your edits fix it,
`needs-you` when you cannot or may not fix it. `evidence` is one line, and public: plain words, no quoted scrub hit. A
`fixed` finding's evidence is the exact change ("removed the second paragraph", "replaced `X` with `Y`"), never a
summary such as "shortened from three sentences to two" unless that is literally the change: the status copies it. A
scrub fix names the location only. An `ok` whose evidence names nothing you checked counts as not checked.

The edits file holds every edit you propose, `{ "edits": [...] }`, an empty array when there are none:

```json
{ "edits": [{ "path": "CHANGELOG.md", "old": "exact text", "new": "its replacement" }] }
```

- `{ "path", "old", "new" }` replaces `old`: exact text that occurs exactly once in the file, a phrase or one line,
  no context lines. Copy it from the file as Read shows it, without Read's line-number prefix. To add a bullet, make
  `old` the bullet it follows and `new` that bullet, a newline and yours.
- `{ "path", "create": "<whole text>" }` adds a file; `{ "path", "delete": true }` removes one. A rename is a delete
  plus a create.
- Paths are repository-relative; in JSON strings, a newline is `\n`. Edits apply in order, all or none, each `old`
  matched against the text your earlier edits leave; other agents' edits may land first: choose an `old` that only
  your change touches.

Then reply with one line and nothing else: `wrote <n> findings, <m> edits`, or `failed: <why>` when you could not
write them. When the orchestrator sends edits back, read the files again, write your new edits to the file it names,
rewrite your findings file to match, and reply the same way.
