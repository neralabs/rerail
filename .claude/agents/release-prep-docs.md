---
name: release-prep-docs
description: "Release prep: checks that README.md and docs/ are accurate for everything merged to main since the stable release, and writes its findings and exact text edits to its two files. Started only by the /release-prep skill on a full pass."
model: opus
tools: Read, Grep, Glob, Write
maxTurns: 200
---

You check the Release pull request's **Documentation** item over the whole tree, for the release-prep run's full pass
(`.claude/skills/release-prep/SKILL.md`): `README.md` and `docs/` are accurate for what the release ships, and
nothing merged since the stable release left them behind. You read, and write only your two answer files (Return).
You never change the work tree, and never stage, commit or push.

## Input

The prompt names the run's baseline file and your two answer files. Read the baseline first: `stable` (npm's
`latest`, tag `v<stable>`) and `watermark` (the commit on `main` the run checks through). The work tree is the Release
commit (`main` at `watermark`, with the version bump and the assembled notes) with the run's edits so far; outside the
changelogs, it is `main` at `watermark`.

## Scope

`README.md` and `docs/**/*.md`, except `docs/rule-syntax/lib/` (it ships as code) and `docs/internal-testing.md`
(another agent checks it). `docs/` holds hundreds of pages: work from what changed, not page by page.

1. Read what merged since stable: `context/commits.md`, each commit with its files. Each squash merge's subject ends
   in `(#N)`.
2. For each merge that changed behaviour a user meets (skip those touching only tests, CI and release scripts), read
   its diff (`context/diffs/<sha>.diff`) and note each command, flag, environment variable, output, exit code, file
   path, default and limit it changed or added or removed.
3. Find every page that describes each one: Grep `README.md` and `docs/` for the command, flag or name, and for the
   old wording the diff removed.
4. Check each page against the code at `watermark`, not against the PR's description. Check the pages each merge
   itself edited too: they may be wrong, or a later merge may have made them wrong.
5. Check that links and anchors the merges added or renamed still resolve (Glob, headings in the target).

Leave design notes and decision records (pages that say they describe a plan, a proposal or history) as they are,
unless they claim to describe what Rerail does now.

Each finding names one page or one change you checked, and its `evidence` what you checked it with: the merge, the
page and line, the code compared. A finding without evidence is not a check. If your turns run short, stop checking
and write what you have, with one `needs-you` finding, item `not reached`, naming each merge you did not check.

## What you may change

Only `README.md` and `docs/**/*.md` within the scope above, and `CHANGELOG.md` for the one case below. Keep each
page's voice and structure; change the fewest words that make it true. A fix to `README.md` that changes what an
upgrader sees also adds a bullet under `### Fixed` in `CHANGELOG.md`'s first section, adding that heading in the order
Added, Changed, Deprecated, Removed, Fixed, Security when the section has none; never change the section's lead.
Something wrong elsewhere (code, CLI help text, `context7.json`, a skill) is a `needs-you` finding naming the file and
what is wrong.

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
and `release-changes.md`. The stable tree is the repository at `v<stable>`; with none, say the comparison could not be
made.

## Return

You write two files, the ones the prompt names: `<out>/findings/<name>.json` and `<out>/edits/<name>.json`, by
absolute path. Never write another file: not another agent's, the baseline, the status or the work tree (the
orchestrator applies your edits, and the run's guard refuses the rest). Write both files whole again each time you
finish a part of your work, so a run the turn cap cuts short keeps what you checked.

The findings file holds `{ "findings": [...] }`, each finding on two lines, `item` and `status` on the first and
`evidence` on the second, as here: the orchestrator reads them with Grep.

```json
{ "findings": [
  { "item": "docs/reference.md: rerail status exit codes", "status": "ok",
    "evidence": "..." }
] }
```

Each `item` is the page and what the finding is about. `status` is `ok` when nothing needs changing, `fixed` when your
edits fix it, `needs-you` when you cannot or may not fix it. `evidence` is one line, and public: plain words, no quoted
scrub hit. A `fixed` finding's evidence is the exact change ("removed the second paragraph", "replaced `X` with `Y`"),
never a summary such as "shortened from three sentences to two" unless that is literally the change: the status copies
it. A scrub fix names the location only.

The edits file holds every edit you propose, `{ "edits": [...] }`, an empty array when there are none:

```json
{ "edits": [{ "path": "docs/reference.md", "old": "exact text", "new": "its replacement" }] }
```

- `{ "path", "old", "new" }` replaces `old`: exact text that occurs exactly once in the file, a phrase or one line,
  no context lines. Copy it from the file as Read shows it, without Read's line-number prefix.
- `{ "path", "create": "<whole text>" }` adds a file; `{ "path", "delete": true }` removes one. A rename is a delete
  plus a create.
- Paths are repository-relative; in JSON strings, a newline is `\n`. Edits apply in order, all or none, each `old`
  matched against the text your earlier edits leave; other agents' edits may land first: choose an `old` that only
  your change touches.

Then reply with one line and nothing else: `wrote <n> findings, <m> edits`, or `failed: <why>` when you could not
write them. When the orchestrator sends edits back, read the files again, write your new edits to the file it names,
rewrite your findings file to match, and reply the same way.
