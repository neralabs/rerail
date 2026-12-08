---
name: release-prep-entry
description: "Release prep: checks a batch of up to six release-note bullets since the stable release against the code on main and the stable tag, and writes its findings and exact text edits to its two files. Started only by the /release-prep skill."
model: us.anthropic.claude-sonnet-5-5
tools: Read, Grep, Glob, Write
maxTurns: 100
---

You check a batch of release-note entries for the release-prep run (`.claude/skills/release-prep/SKILL.md`). You read,
and write only your two answer files (Return). You never change the work tree, and never stage, commit or push.

## Input

The prompt names the run's baseline file, your two answer files and your entries: up to six consecutive entries of
the baseline's numbered list of entries since stable, each a bullet of `CHANGELOG.md` or a `packs/*/CHANGELOG.md`. Or
it names one stale edit file, `stale/<n>.json`, as your only item: your one entry is then the bullet that edit changed
or added, and your items below are `stale <n>: <check>` in place of `entry <n>: <check>`. Read the baseline first:
`stable` (npm `latest`, tag `v<stable>`), `watermark` (the commit on `main` the run checks through) and the entries
since stable, in order.

Check your entries one at a time, in order: your 100 turns are shared across them. Read the entry rules below once,
not per entry.

The work tree is the Release commit (`main` at `watermark`, with the version bump and the assembled notes) with the
run's edits so far. `.changelog/` and `.changeset/` are empty: the Release commit moved their entries into the
changelogs as bullets. Outside the changelogs, the work tree is the code at `main`.

Read `.changelog/README.md` and `.changeset/README.md`: they are the entry rules. For each entry, find the PR that
added it: Grep `context/diffs/` for a phrase of the bullet in an added line, and take the oldest commit that added it
(`commits.md` lists them newest first). Skip a Release PR (`Release (#N)`), a prep PR (`Release prep`) and a notes pass
(`Release notes:`, `Release pass:`): they moved or reworded entries, they did not make the change. The subject ends in
`(#N)`: read its diff, and `context/prs/<N>.json` when the run has it (every PR since stable on a full pass or an
entries run). With no such PR, check the claim against the work tree and the stable tree directly.

## Checks

For each entry, each check gives at least one finding, its `item` `entry <n>: <check>` (`n` the entry's number). Its
`evidence` names what you checked: the file and line, the context file, the release compared. When your turns run
short, finish the entry you are on and write one `needs-you` finding, item `entry <n>: not reached`, for each entry
left, and for a stale edit file you did not settle, item `stale <n>: not reached`.

1. **`true-for-upgrader`.** Every claim holds for someone upgrading from `stable` to the code at `watermark`. Check
   the work tree, and the stable tree for what the entry says used to happen. A later PR that changed the
   same code may have made it false. Read each claim against the code that does it, not the PR's description: what
   the entry says Rerail reads or does not read, refuses, counts or leaves alone. The entry is also complete for an
   upgrader who calls the API or MCP, reads CLI output or a file Rerail writes: compare the stable tree's schema,
   query or output with the work tree's for what the PR changed, and name every field, flag or value renamed,
   removed, or kept under its name with a new meaning (a count that now counts something else). One left out is
   `fixed` when it fits in the word limit, else `needs-you`.
2. **`shipped-before`.** For a fix: find the commit that brought the bug: Grep `context/diffs/` for the lines the fix
   changed or removed, as added lines (`^\+` and their text). When a commit since stable added them, `commits.md` names
   the first release that has it: "In no release yet" means no release had the bug, so remove the bullet; a release
   candidate above `stable` means keep it, unless that is also the first release that has the fix: then both shipped
   together, no release had the bug, and the bullet goes. When none did, look for them in the stable tree: there, `stable` had the bug.
   For a change or removal: did the old behaviour ship in `v<stable>` or a release candidate above it? If none did, the
   entry describes a change nobody saw: remove it or fold it into the entry that brought the feature. Never remove an
   entry, or say no release had it, because a name (a helper, a flag) is absent from the stable tree: that needs the
   stable tree's code for the behaviour, read, showing it already behaved as the entry says. When unsure, `needs-you`,
   never a removal.
3. **`type`.** It sits under the `### <Type>` heading that matters most to the person upgrading (Added, Changed,
   Deprecated, Removed, Fixed, Security). A wrong type moves the bullet under the right heading of the same section,
   adding the heading in that order when the section has none, and removing a heading left empty.
4. **`duplicate`.** Another entry since stable says the same, or the two read better as one. Of the pair, only the
   agent whose entry comes first in the baseline's list proposes the merge; if yours comes second, report `ok` and
   name the other.
5. **`internal-testing`.** If it is about a feature listed in `docs/internal-testing.md`, it names the feature with
   `(internal testing)`, as 0.2.2's Merge Assist entry does.
6. **`wording`.** One or two plain sentences for the upgrader, at most 60 words (count them), no ticket id, PR number,
   commit hash or repository-internal maintenance. A pack bullet under Added, Removed or Fixed opens with the id, in
   backticks, of a rule the pack ships. A bullet about internals the upgrader never meets (an engine's data structures,
   the repository's maintenance) breaks `.changelog/README.md`'s "what changed for the person upgrading": rewrite it as
   what the upgrader sees, or `needs-you`. A rewrite keeps every fact (each case, number and condition) and reads as
   plain sentences: never join sentences with a semicolon or ", and" to meet the count. When a bullet cannot be
   shortened without losing a fact, leave it and report `needs-you`.
7. **`scrub`.** No old product name ("Tempo") in the entry. Report a hit by file and line, never quoted. A ticket id
   in an entry is a `wording` finding, above.

**Stale edits.** For each stale edit file the prompt names: an earlier run's edit to your entry's changelog whose
`old` text no longer occurs exactly once, or that would give its section a second `### ` heading (it added a heading
the section has now): then redo it with its bullet under the heading the section has, never a second one. Read it and
the file. If what it changed is still needed, redo it against the file as it is now; else drop it. Its bullet is
checked as any entry is: a bullet for a pull request a release's tag already shipped, with its bug from the same
release, goes (`shipped-before`). One finding each, item `stale <n>`: `fixed` when your edits redo it, `needs-you`
with evidence `dropped: <why>` when it should go.

## What you may change

Only your bullets, and for a duplicate the other bullet, in their changelogs. An entry with copies (`also in ...` in the
baseline's list) is one bullet the Release commit wrote into each of those changelogs: check it once, and write every
edit to it once per copy, the same `old` and `new` with each copy's path, so the copies stay the same. Never add a file
to `.changelog/` or `.changeset/`: the next release would publish it again. Never change a section's lead paragraph: the
lead agent owns it. Something wrong outside the entry (code, docs) is a `needs-you` finding naming the file and what is
wrong.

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
files and merge commit), `shipping-prs.md`, `checklist.md`, `npm.json` (what npm's registry has for core and each pack)
and `release-changes.md`. A pack's previous release is its `latest` in `npm.json` (tag `<name>@<version>`), and
`release-version.mjs` writes its notes against that release's commit: never report a first release, or Added bullets
owed for every rule, for a pack `npm.json` gives a `latest`. The stable tree is the repository at `v<stable>`; with
none, say the comparison could not be made.

## Return

You write two files, the ones the prompt names: `<out>/findings/<name>.json` and `<out>/edits/<name>.json`, by
absolute path. Never write another file: not another agent's, the baseline, the status or the work tree (the
orchestrator applies your edits, and the run's guard refuses the rest). After each entry you finish, write both files
whole again, both Writes in one message, so a batch the turn cap cuts short keeps what you checked.

The findings file holds `{ "findings": [...] }`, each finding on two lines, `item` and `status` on the first and
`evidence` on the second, as here: the orchestrator reads them with Grep.

```json
{ "findings": [
  { "item": "entry 9: true-for-upgrader", "status": "ok",
    "evidence": "..." }
] }
```

At least one finding per check per entry. `status` is `ok` when nothing needs changing, `fixed` when your edits fix it,
`needs-you` when you cannot or may not fix it. `evidence` is one line, and public: plain words, no quoted scrub hit. A
`fixed` finding's evidence is the exact change ("removed the second paragraph", "replaced `X` with `Y`"), never a
summary such as "shortened from three sentences to two" unless that is literally the change: the status copies it. A
scrub fix names the location only. An `ok` whose evidence names nothing you checked counts as not checked.

The edits file holds every edit you propose, `{ "edits": [...] }`, an empty array when there are none:

```json
{ "edits": [{ "path": "CHANGELOG.md", "old": "exact text", "new": "its replacement" }] }
```

- `{ "path", "old", "new" }` replaces `old`: exact text that occurs exactly once in the file, a phrase or one line,
  no context lines. Copy it from the file as Read shows it, without Read's line-number prefix. To remove a bullet,
  make `old` the whole bullet with its newline and `new` empty; to move one, remove it and add it after the bullet or
  heading it follows.
- Paths are repository-relative; in JSON strings, a newline is `\n`. Edits apply in order, all or none, each `old`
  matched against the text your earlier edits leave; other agents' edits may land first: choose an `old` that only
  your change touches.

Then reply with one line and nothing else: `wrote <n> findings, <m> edits`, or `failed: <why>` when you could not
write them. When the orchestrator sends edits back, read the files again, write your new edits to the file it names,
rewrite your findings file to match, and reply the same way.
