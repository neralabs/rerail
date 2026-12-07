<!--
From a fork, this pull request is a proposal: it gets no CI, and a maintainer who takes it ports it to a branch here
and closes this one with a link. Contributors, which Nera Software employees are by default, open pull requests from branches here:
https://github.com/neralabs/rerail/blob/main/CONTRIBUTING.md#how-contribution-works
-->

Fixes #

## What and why

<!--
At most 200 words, for a reader who does not read code. First line: Bug fix, Enhancement, New feature or Maintenance.
Then what happened to a person: what they did, what happened, what they expected instead. Then what it means for
them (who meets it, what it costs them, how often) and whether it is worth fixing now. No file or function names here.
Everything above the checklist: at most 800 words, outside folded sections.
-->

## Before and after

<!--
What the person sees, before and after: a screenshot or short recording (drag it in here) for the dashboard or a coding
agent's session; the terminal output or steer text for a command or hook; one number with its run for what no one sees.
-->

## How it works

<!-- For the reviewer: the root cause and the fix, in a few sentences. Code names belong here. -->

## Options considered

<!-- Each other way a maintainer might expect, and why not, in a sentence or two. "None: there was one way" is fine. -->

## How you tested it

<!-- A few lines. Put long run logs and tables in a <details> section. -->

## Checklist

<!-- From https://github.com/neralabs/rerail/blob/main/CONTRIBUTING.md#before-you-open-a-pull-request -->

- [ ] It links the issue where the approach was agreed, or it's a change that needs none (typo, doc fix, a bug or rule
      fix with its test)
- [ ] `npm run check` and `npm test` pass (`npm run build` first)
- [ ] `npm run check:licenses` and `reuse lint` pass
- [ ] Tests cover the behavior this changes
- [ ] Docs updated? A change to commands, coding agents or setup updates `README.md` and `docs/` in this pull request,
      and `context7.json` where it names what changed
- [ ] A change to a `rerail` command (its arguments, flags, output or exit codes) or to the engine (the rule format,
      what a rule can match, the languages it parses) updates every skill and slash command that runs or describes it
      (`skills/`, `plugins/*/skills/`, `src/harness/rerail-commands.ts`); the changed commands, and each skill or slash
      command that runs or describes what changed or that this changes, ran end to end in a coding agent on this branch
- [ ] A feature that enters, graduates from or leaves internal testing updates `docs/internal-testing.md`
- [ ] It carries only approved Rerail context: the code, the docs, fixtures, comments, the commits, this description
      and any agent session trace hold no private project names, customer names, old product names (such as "Tempo"),
      internal tickets or URLs, private links (Notion, Slack, Orca shares, signed attachment URLs), personal paths or
      research participant details (`npm run check:internal-refs` covers tracked files)
- [ ] A change to what a package does keeps its npm page current: its `README.md`, and `keywords` and `repository` in
      its `package.json`
- [ ] A change to a pack under `packs/` adds a changeset
- [ ] A change to what the core package ships adds an entry file in `.changelog/`, named for its change type
- [ ] The rule-file format, the API and installed packs keep working, or this says above what changes and how
      people upgrade
- [ ] `npm run report:hotspots -- --branch` names no refactor candidate, or this says above which file it names (a
      coding agent also tells the person it works for)
