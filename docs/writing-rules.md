# Writing rules for your repository

A Rerail rule checks a coding agent's work as it goes. When the work breaks a rule, Rerail tells the agent in the session
("steers" it), and the agent fixes it.

Start with `/rerail-create` in your coding agent (`$rerail-create` in Codex):

| You type | What happens |
|---|---|
| `/rerail-create` | The agent suggests rules from this repo's sessions and written standards, tests them, and asks before adding the ones that pass, each in the mode its draft sets |
| `/rerail-create use our logger, not console.log` | The agent writes that rule |
| `/rerail-create the no-sync rule keeps telling you to use fs/promises in our CLI` | The agent tunes that rule, or offers to switch it to Log |

The agent tests each draft. A rule you asked for is read back and written to the repo's `.rerail/rules/` folder only after you say yes. Rules it suggests are listed once they pass and written to `.rerail/rules/` after you say yes, with what each one tells the agent. Every rule runs as it is set at once. The dashboard lists them in Custom rules, where a rule's page sets it to Log only or turns it off, and removes any existing rule kept on this computer; a rule in the repo is removed by deleting its file. A coding agent adds and changes rules as you do ([coding agents](rule-scoping.md#coding-agents)): a rule file it writes in `.rerail/rules/` shows in the pull request like any other change. To move existing rules kept on this computer into `.rerail/rules/`, run `rerail rules move` in a terminal of your own.

<details>
<summary>Where the agent's method comes from</summary>

Every path ends the same way: test, read back, add on your yes. The agent follows the skill in
[`skills/rerail-create/`](../skills/rerail-create/SKILL.md), which ships in the package. The skill's references are the
detailed guide to everything on this page: which rules to write, how to write and test them, and how to fix one that
misfires.

</details>

## Which rules are worth having

Rules from your repo's own conventions pay off; generic style rules do not.

A rule is worth writing when:

- you have corrected the agent on it, or written it down as a standard;
- the repo already follows it almost everywhere;
- following the steer can never break working code;
- nothing else (a linter, formatter or type-checker) enforces it.

<details>
<summary>How Rerail measured this</summary>

Rerail replayed 69 real pull requests with steering off and on:

| Rule type | Result |
|---|---|
| **The repo's own conventions or docs** | Violations left at the end fell to zero, for 1% to 15% more cost |
| **Cheap defects** fixed on the first steer (an `async` function that never awaits) | Paid for themselves |
| **Generic style rules that clash with the repo** | Steered again and again; no fix made the code more correct |
| **Rules that go against the repo's convention** | Quality fell and cost rose by half |

</details>

[Suggesting rules](../skills/rerail-create/references/suggesting-rules.md) has the full scoring.

### Evidence from your sessions

`rerail rules evidence` lists what Rerail recorded for the repository that could become rules. It changes nothing.

```sh
rerail rules evidence [--repo <dir>] [--days <n>] [--limit <n>] [--json]
```

<details>
<summary>What it lists, with sample output</summary>

It covers the last 30 days, across every coding agent and every worktree of the repository. A session that started
earlier counts when it was still active in that time, and only what it did then is counted; a correction still shows
the calls just before it, even ones from before that time.

| It lists | Which can become |
|---|---|
| Your corrections, with what the agent had just done | A code rule, or a command rule |
| Risky commands the agent ran: force pushes, skipped hooks, hard resets, recursive deletes, publishes | A command rule |
| How often each rule steered | A rule to tune, not a new one |
| Standards files (CLAUDE.md, AGENTS.md, CONTRIBUTING.md, linter configs, Cursor and Copilot instructions) | Rules from the standards they state |

```text
● acme-web: 42 sessions in the last 30 days (claude-code 30, codex 12), 310 prompts.
  Corrections: 9.
    2026-10-12 claude-code [standing instruction] Don't use console.log, we use the logger in src/log.ts
      after: Edit src/api/orders.ts
  Risky commands:
    force push ×2  git push --force origin feature/x
  Steers by rule:
    n-no-sync ×12
  Standards files: AGENTS.md, CONTRIBUTING.md, eslint.config.js
```

</details>

## Two kinds of rule

Code rules check the files the agent edits; command rules check the commands it runs.

- **A code rule** is a `.rerail` file in Rerail's rule language, or a `rerail.policy/v1` JSON document; either gives a scope and clauses that match text, paths or syntax.
- **A command rule** is a conversation rule that matches `input.command`. Conversation rules are
  [internal testing](internal-testing.md) and experimental: none runs unless `RERAIL_EXPERIMENTAL_CONVERSATION_RULES=1`.

<details>
<summary>What each kind catches</summary>

- **Code rules** catch cross-layer imports, a call that bypasses a helper, a blocking call in async code, an old path
  still written in a `Justfile`, or a file in the wrong folder. A clause is a `regex` over a file's text or path, a
  `file` query, or a syntax query over Python, JavaScript, TypeScript, PHP, Blade, Rust, SQL, Vue, Java, C, C++, C#,
  Go, HTML, CSS, Markdown or JSON.
- **Command rules** catch force pushes, `--no-verify` or publishing.

</details>

Guides:

- [Writing a code rule](../skills/rerail-create/references/code-rules.md)
- [Writing path and text rules](path-and-text-rules.md): text and paths in any file
- [Architecture rule examples](architecture-rule-examples.md): rules that hold a design in place
- [Writing a command rule](../skills/rerail-create/references/conversation-rules.md)
- [tool-call-rules.md](tool-call-rules.md): regex technique for command rules

### Engine version header and migrating 0.2.x `.rerail` rules to 0.3.0

From Rerail 0.3.0 on, `.rerail` policy files can declare the Rerail engine version they target:

```rerail
.policy "local:my-rule" revision 1
.engine "0.3.0"
```

Files declaring a newer `.engine` version than the installed Rerail are refused so an older engine never silently
mis-evaluates newer semantics. Files declaring an older `.engine` version run with a warning during transition, and
missing or outdated `.engine` headers are flagged by `rr-engine-version` (`RR407`/`RR408`) in `packs/rerail`.

Summary of breaking `.rerail` changes in 0.3.0:

| 0.2.x construct | 0.3.0 replacement |
|---|---|
| No `.engine` header | Add `.engine "0.3.0"` below `.policy` (`RR407`/`RR408`). |
| `loc`, `span` columns; `d: number` document columns | Use typed `node`, `line`, `token`, `match`, or `place`, and `d: doc` (`RR405`/`RR406`). |
| `src_line_lf`, `tape_line`, `split_line`, `lf_line`; untyped `line`, `end_line`, `col`, `source`, `src_line`, `first_token`, `last_token`, `token_before`, `token_after`, `end_point` | Use typed `document_line`, `document_line_by_number`, `document_source`, `node_line_number`, `node_end_line_number`, `node_start_column`, `node_to_first_token`, `node_to_end_position`, etc. (`RR403`/`RR404`). |
| Implicit cross-file relations or passing `node` across files | Declare `cross_file` (and `staged` when read from per-file rules), include an explicit `doc` column on per-file relations read cross-file, never read base relations in `cross_file` rules, and pass symbols or `@node_path` instead of `node` (`RR301`, `RR320`–`RR326`). |
| `guest`, `doc_role`, `doc_root`, `.guests on/off` | Use `parsed(at, grammar, root)`, `guest_of(n, s)`, `guest_place(n, s, l, c)`, `doc_grammar(d, g)`, and `.embedded on` (`RR401`/`RR402`). |

`rerail rules migrate --dry-run` reports each repository rule separately: what can be ported, what still loads,
and what needs a manual change. It preserves rule ids, comments, fixtures and formatting outside the changed spans.
It checks proposed files with the running engine and runs their `.test` blocks before writing them; missing fixtures
or failing tests leave the rule unchanged. A rule with no tests is reported as untested, not proven equivalent.
JSON rules keep their existing format; the migration does not add tags or other fields older readers refuse.

Once every teammate, CI job and scanner runs the new release, apply with
`rerail rules migrate --apply --repository-files` and commit the result. Neither `rerail update` nor an apply without
`--repository-files` changes repository rules. Rerail 0.2.7 ignores `.engine`, so that header alone cannot protect
older teammates from a rule ported to the new language.

The automatic port covers retired guest directives, `tape_line`, and typed text/location/regex readers where the
input type is known. Removed guest-document relations and line splitters, ambiguous types and cross-file placement
need manual review. Changes to `src_line`'s trailing empty line and per-document reads are reported per rule and leave
legacy files unchanged and unstamped, even if their fixtures pass. Old implicit Python annotation queries and
`vue/vue-01.rerail` script queries need explicit `.context`/`.from` queries; those are also reported without stamping.
Passing fixtures establishes only those examples, not equivalence over all inputs.

To lint and auto-fix custom `.rerail` rules in your repository, install Rerail's own authoring pack:

```sh
rerail packs add rerail
```

## Testing a draft

A draft is the rule plus the cases it must catch and pass; test it before adding it.

`rerail rules test` and `rerail rules add` read this envelope, not the bare rule. `rerail rules test --help` prints it.

```json
{
  "kind": "code",
  "rule": { "format": "rerail.policy/v1", "id": "local:…", "revision": 1, "mode": "steer", "title": "…", "description": "…", "scope": { "include": ["…"], "exclude": [] }, "clauses": ["…"] },
  "cases": {
    "caught": [{ "path": "src/a.ts", "content": "…" }],
    "passed": [{ "path": "src/a.ts", "content": "…" }]
  }
}
```

<details>
<summary>Draft fields</summary>

| Field | What it holds |
|---|---|
| `kind` | `code` |
| `rule` | the rule document |
| `rule.title` | the rule in your own words, as the dashboard lists it; the agent never reads it. `rules add` refuses a rule without one. |
| `folder` | optional: the repository folder to add the rule at, `""` for the whole repository. Absent, a new rule goes to the whole repository and one already added stays where it is. |
| `cases.caught`, `cases.passed` | files the rule must catch, and must let pass: `{ "path", "content" }` |

</details>

[Writing path and text rules](path-and-text-rules.md#text-in-files) has complete drafts to start from.

```sh
rerail rules test draft.json            # validate, run the cases, list the matches in the repo; writes nothing
rerail rules test draft.json --json     # the same, listing every match and every file the rule could not check
rerail rules test rule.rerail           # a .rerail rule file: run its .test blocks and list its matches in the repo
rerail rules add draft.json             # update an existing local rule or save an edited copy of a By Rerail rule
rerail rules add rule.rerail            # the same for a .rerail rule file: its tests must pass
rerail rules export --output rules.json # your rules, to read or edit one
rerail rules show <id> > draft.json     # one rule as a draft, a By Rerail one too; adding it back stores your copy
```

A `.rerail` file is a rule in Rerail's new rule language. `rules test` runs its tests from any install, and checks
the repo as it does a draft ([what the report shows](#what-the-report-shows-and-skips)).

<details>
<summary>Adding a rule written in .rerail</summary>

`rerail rules add <rule>.rerail` updates an existing local rule or stores an edited copy of a By Rerail rule (brand-new
custom rules are refused and belong in `.rerail/rules/`): added where the rule is added already, and run as it is set at
once. Its `.policy` id is its id, and its `.description` is how the dashboard lists it, so `rules add` refuses a file
without one.

- **Tags.** `.tags "logging", "error-handling"` names the topics the dashboard's search finds the rule by, from
  Rerail's fixed list ([rule dimensions](rule-dimensions.md#tags)); a JSON rule gives `"tags"`. A rule naming a tag
  outside the list is refused, with the list.

- **Includes.** `#include` finds core's `.rerail` library, then files beside the rule (`lib/<name>.rerail`). Those
  files are stored with the rule.
- **Tests.** Its `.test` blocks run where the file is, so fixtures beside it are found. One that fails refuses the
  rule. A test that reads a fixture file that is not there (a pack's `cases/`, which npm does not publish) is not run,
  and `rules add` says which; the others run and count. One test at least must run: `rules add` refuses a file none of
  whose tests ran, and says why. `rules test` runs them first, then counts the rule's matches in the repo; a file with
  no `.test` blocks, or none that ran, is never a pass there.
  It reads the file as `rules add` will: an edited copy saved without the original's `lib/` takes the original's, and
  the tests it does not run are named (`testsNotRun` in `--json`).
- **Limits.** Those of a pack's `.rerail` rule ([what it cannot do yet](pack-format.md#rules-written-in-rerail)):
  no Block, no `.scope tool_calls`, no `fix`, no options.
- **Editing.** `rerail rules show <id>` prints the file. Save it, edit it, and add it again. A pack's `.rerail` rule
  is stored as your copy (`<id>-copy`, its `.policy` changed to match), added where the original is, and turns the
  original off there. It keeps the files the original includes from beside it, unless the edited file has its own
  beside it.
- **Where it is kept.** The library holds its text; Rerail writes it out under `created-rules/` beside the database
  for the `.rerail` runner, one folder for each version, and never removes one. A file there edited or removed by
  hand fails the rule's runs until Rerail reads the rule again (the daemon's next start, or a change to the rule).
  The engine's reading of the rule is kept beside its folder (`<folder>.readings.json`, for each engine build), so the
  daemon runs the rule as soon as `rules add` returns. A daemon of another engine build reads the rule first, which
  takes a second or two: meanwhile the rule is listed as being read (code `being-read` in `quarantined` of
  `GET /api/library-rules`, reason `being-read` in `unavailable` of `GET /api/repository/rules`), and no check fails
  for it.
- **Rules dump.** `rerail rules export` writes it as the library stores it (`"written": "rerail"`), and `rerail
  rules import` reads it back the same way. A Rerail older than this one refuses such a dump.

</details>

<details>
<summary>What the report shows and skips</summary>

The text report shows the first five matches and the count; `--json` lists all. Path and `file` matches name the file
with no line. Binary files in scope are counted; no rule reads them.

The repo pass looks only where the added rule would run, so the count is what it would catch: for a rule of yours,
the draft's `folder` and the folders it is already added at; for your copy of a By Rerail rule, the folders the
original is added at. A new rule that names no `folder` is checked across the whole repo. A count over part of the
repo names the folders; `--json` lists them in `repository.folders`, where `""` is the whole repo.

Where `rules add` would refuse a code rule's draft as it is, the report says why, in the words `rules add` gives
(`refusal` in `--json`): a copy's draft that names a `folder`, a By Rerail rule that is not added here or already has
your copy here, or your copy made for another repo where the original runs. The cases alone still decide the exit
code. Where Rerail cannot read where the rule is added, the report says so (`repository.notNarrowed`), and the count
covers the draft's `folder`, else the whole repo.

A `.rerail` file's report has the same fields, with its `.test` blocks in `tests` in place of `cases`. Its repo pass
reads the files a draft's would, those its `.language` and `.scope` take, and runs them through the `.rerail` runner,
which has a deadline and a memory budget (`RERAIL_RR_DEADLINE_MS`, `RERAIL_RR_MEMORY_MB`). Two things differ from a
draft:

- **What could not be checked** is reported for the rule as a whole (`repository.unchecked.unattributed`), never for
  one file: the runner does not name the file.
- **A run that stops** past its deadline or its memory budget, or that fails, lists no match. The report says the repo
  was not checked, and why (`repository.notCompleted`), and it is no pass: never a rule that matched nothing.

The exit code is 1 when a `.test` block fails, when the run stopped, or when the file has no `.test` blocks.

The repo pass skips, and counts without naming:

- hidden files and folders;
- files whose names usually hold secrets (`*.pem`, `id_rsa*`, `.ssh/`, …);
- files Git ignores, unless the repository's Follow .gitignore setting is off.

[Reference](reference.md#scan-and-settings-controls) has the full list.

</details>

**Before adding a draft, check:**

- **Cases.** All pass, including a near miss: code that looks like a violation but is not.
- **Repo matches.** Each is a real violation, and there are a handful, not hundreds. Hundreds mean the repo's
  convention says otherwise, unless you are adopting a new one: then they are the code that has not changed yet, and
  Log or a scope that leaves that code alone lets the rule start without steering every edit near it.
- **Message.** Following it cannot break working code.

[Rule quality](../skills/rerail-create/references/rule-quality.md) has the gates, the five kinds of harmful steering, and
the fix ladder for a misfiring rule.

## Steer or Log

A rule's mode decides whether the agent hears about a violation.

- **Steer (`steer`)** tells the agent in the session. Use it when you are sure of the rule.
- **Log (`log`)** records it and tells no one. Use it on trial, for a convention you are adopting, or when existing code
  breaks it too often.

A rule from `/rerail-create` is never `block`. New rules go in the repository's own `.rerail/rules/` folder.

## A repository's own rules

<a id="a-rule-for-one-worktree-only"></a>

A JSON or `.rerail` file in the repository's `.rerail/rules/` folder is a rule of the repository's own. It runs as soon
as the file is there, and for everyone using Rerail in the repository once it is committed.

Use it for a convention the team shares, or, kept out of Git, for a branch experiment, a migration in progress or a
convention on trial. Each JSON file holds one rule document (the draft's `rule`, without the cases). A `.rerail` file is the rule, with the limits a pack's `.rerail` rule
has; the files it includes from beside it go in a folder below, such as `.rerail/rules/lib/`.

```text
acme-web/                 the repository
└── .rerail/
    └── rules/
        ├── no-legacy-client.json
        └── use-new-logger.json
```

**Keep the folder out of Git** while a rule is an experiment: add `.rerail/rules/` to `.git/info/exclude`.

<details>
<summary>How a repository's own rules run</summary>

- **Scope.** Each rule is on, in its own mode, for every folder in the repository. A rule in a main checkout (a clone's
  own, not a linked worktree) runs in every checkout of the repository on this computer, committed or not; one in a
  linked worktree runs there alone until it is merged and reaches a main checkout.
- **Edits.** A changed file applies at the agent's next edit, with nothing else to do. So does a changed file a
  `.rerail` rule includes. The repository's other checkouts pick up a main checkout's change within seconds.
- **Setup.** Nothing to install or add, but Rerail must be started and the repository set up, as for any rule.
- **Git.** A committed `.rerail/rules/` runs in every checkout of that branch on any computer with Rerail started, and
  its messages reach the coding agent there. `rerail rules export` carries the files of a repository that keeps them out
  of Git to another computer.

`/rerail-create` writes new rules — both rules you ask for and rules it suggests — here, as files on the branch you have
checked out: commit them like any other change, and everyone using Rerail in the repository gets them once merged. To
move existing rules kept on this computer into `.rerail/rules/`, run `rerail rules move`.

</details>

<details>
<summary>Checking what Rerail loaded</summary>

`rerail rules test .rerail/rules/<name>.json` validates a hand-written file and counts its repo matches, as it does a
draft. It has no cases to run, so a draft with cases is still how you prove a rule. `rerail rules test
.rerail/rules/<name>.rerail` runs a `.rerail` file's own tests and counts its repo matches the same way, and `rerail
rules show <id>` prints the file.

`rerail packs list` in the repository shows what Rerail loaded, whether it runs, and why a file was left out (invalid, an id
another rule already has, a rule the engine cannot run):

```text
This repository's own rules, in /src/acme-web/.rerail/rules (pack worktree): 2
  Not running: this repo is not set up yet, so no rule runs here. `rerail start` sets it up.
  local:no-legacy-client (code, steer)
  local:use-new-logger (code, log)
  left out: draft.json: clauses Too small: expected array to have >=1 items
```

The `Not running` line shows only while Rerail is off here or the repo is not set up.

In the dashboard (`rerail manage`), these rules are in **Custom rules**, and a rule's details say where it lives: In the
repo, in `.rerail/rules`. The rules kept on this computer are listed beside them. Turning one
of the repository's own rules on or off there changes it only here, not for anyone else. Its Overview lists each
left-out file and why, until it is fixed or removed.

</details>

[A repository's own rules](rule-packs.md#a-repositorys-own-rules) has every check Rerail makes.
