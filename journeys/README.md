# journeys

Release journeys: what a person does with the installed product, run against a release candidate on `next` before it is
promoted to `latest`, and every night against a build of `main`, so that a journey `main` has broken is found before a
release candidate is cut.

A journey is one `*.journey.ts` file. It starts in a sandbox with its own home, installs the candidate, drives the
product as a person or a coding agent would, and asserts what it observes. Journeys reach npm, so they are not part of
`npm test`: `vitest.config.ts` leaves `*.journey.ts` out, and `vitest.journeys.config.ts` collects only them.

There are two suites:

- **Flows** are user stories, all happy paths: what a person does with Rerail from one day to the next. Each is a
  sequence of steps the journey review shows (`review/steps.ts`), so a failed step says which part of a person's day
  broke. There are six, in `flows/`:
  1. `first-day`: set-up in a React and TypeScript repository with the defaults, for Claude Code, Codex and Cursor;
     the first session is steered and its fix passes; the slash commands work; the dashboard's Overview shows the
     repository.
  2. `own-rules`: a person and an agent each create a rule, and it steers at once; a noisy rule is turned off and to
     Log on the dashboard; the agent declines a steer with a reason.
  3. `packs`: a published pack is added, updated and removed; a pack made in the repository is added.
  4. `team`: a rule committed on one machine steers a teammate's clone; the repository's rule settings move between
     machines with `rules export` and `rules import`.
  5. `working-day`: the next morning a session restarts the daemon; edits in a linked worktree and by shell command
     are steered; two sessions at once are each steered for their own writes; code that already breaks a rule steers
     no one.
  6. `update-and-leave`: an update from today's `latest`, a rolling window of the two releases before it, and the oldest
     release tested keeps the rules, history and steering without touching repository files, and spreads uncommitted
     main-checkout `.rerail/rules/` to linked worktrees; an update from the last 0.2 release of a team whose repository
     holds its own rule packs, with rules kept on this computer and rule settings, which keeps the packs' rules and
     their findings, the kept rules and every setting, for the person and for a teammate who updates later. Both update
     before one explicitly migrates the repository's files and the other pulls the commit. A private corpus run supplies
     its known positive totals as `RERAIL_JOURNEY_UPGRADE_EXPECTED_TESTS` and `RERAIL_JOURNEY_UPGRADE_EXPECTED_FINDINGS`
     alongside `RERAIL_JOURNEY_UPGRADE_CORPUS`, so empty or failed baselines cannot pass; an
     uninstall that keeps the data, then a set-up again that brings it back; then an uninstall that removes everything.

  The agent tier's `agent/skills.journey.ts` plays the first two with a real Claude Code, and is reviewed as a flow.
- **Checks** are generated or exhaustive coverage that catches drift, and are not reviewed: in `checks/`, every command
  of the usage text (`commands`), every pack published to the registry (`published-packs`), the dashboard's API routes
  no flow calls (`api-routes`), the registry's faults (`registry-faults`), the packs set-up recommends for other kinds
  of repository (`pack-recommendations`); and in `agent/`, each coding agent Rerail supports, driven for real
  (`real-agents`).

And two tiers:

- `scripted`: a scripted agent sends the hook events a coding agent would, so the run is deterministic.
- `agent`: a real coding agent drives the session.

## Adding to the journeys

The journeys stay six flows and the checks. A new journey is not added:

- A new behaviour a person meets is a step of one of the six flows, where it falls in a person's day, with its step in
  `review/steps/<flow>.ts`. A behaviour no flow reaches is a test outside the journeys (`test/`, `integration/` or
  `e2e/`).
- A new command, route, pack or coding agent is covered by its check: a case in `checks/commands.ts`, a call in
  `checks/api-routes.journey.ts`, and so on.
- A bug's regression test goes in the integration tests (`integration/`), or lower (`docs/testing.md`): never a
  journey of its own, nor a step that only that bug needs.

Each journey file has an entry in `JOURNEYS` in `manifest.ts`, with its `id`, `file`, `suite`, `tier` and `covers`: the
CLI commands, skills, slash commands, API routes, hosts and situations it exercises, named as `support/inventories.ts`
and `support/situations.ts` list them. A step added to a flow adds what it exercises to the flow's `covers`.

The coverage check compares those inventories with every journey's `covers`. It fails an item no journey covers and no
exemption names, and a journey or exemption that names something that no longer exists. It also fails a flow the
review does not show, and a reviewed journey that is not a flow.

## A journey for a feature not released yet

Journeys run from `main` against a candidate that may be older than `main`: the packs' promotion and a rerun by hand
test the core on `next`. A journey of a feature that `main` has and no release has yet would fail there, so it is
gated on the candidate's version, never on probing for the feature (a probe would skip the check that catches a
release losing it):

1. Add `FIRST_CORE_<FEATURE>` to `support/candidate-features.ts`: the first core release that will have it, noting
   `(PR #N, not yet tagged)` in its doc comment (replaced with `, first tagged in vX.Y.Z` once that release is tagged).
2. In the journey, `if (predatesRelease(candidate.core, FIRST_CORE_<FEATURE>)) context.skip("<why>")`. A prerelease of
   that release counts as the release.

The generated checks need no gate: the commands check, first-day's slash commands, and the agent tier's A4, check what
the candidate itself ships (its own `rerail help`, the command files its set-up registered). An item `main` has and the
candidate lacks is skipped as "not in <version>", unless today's `latest` had it, which fails as a regression
(`support/inventories.ts`, which reads `latest`'s source at its release tag).

## A bug still open

A journey asserts what the product documents, and fails while a bug breaks it: there is no list of known bugs that
passes in its place. Name the issue in the test's title or a comment beside the assertion.

## Exempting an item

Add it to the matching record in `exemptions.ts` with the reason. An exemption without a reason fails the check.

## Running

```bash
npm run journeys -- [--core <published version | next> | --build <folder>] [--agent] [<vitest arguments>]
```

- `--core` names the core version under test: one npm has published (a release on `next`, or a `-next.N` preview), or
  `next`, the default. The packs are the candidate set that version resolves to
  (`support/candidate-set.ts`). It sets `RERAIL_JOURNEY_CORE`, which a run without the flag reads instead.
- `--build` names a folder holding a build no registry has: core's tarball and its engine packages', as `package.yml`
  uploads them (`rerail-package`). Every sandbox's registry then serves the build beside npm's packages, as if it were
  published to `next`, each version signed with a key made for the run (`support/registry/local-build.ts`). So the
  journeys install it the way people install a release: `npx` from a registry, the managed install, and its
  `npm audit signatures` step. The packs are npm's, the candidate set of the build's version. Nothing is published.
- A tarball given to `--core` is refused. Handed to npm as a file it has no registry signatures, so the managed
  install's `npm audit signatures` step would refuse it, and getting past that would test another install path than
  the one people take. Publish it to `next`, tag a `-next.N` preview, or give its folder to `--build`.
- `--agent` runs the agent tier too (`RERAIL_JOURNEY_AGENT=1`); see below.
- Everything else goes to vitest: `npm run journeys -- --core next journeys/flows/update-and-leave.journey.ts -t "packs"`.

A failed journey keeps its sandbox, and says where: set-up's steps and the dashboard's trace are in its `artifacts`
folder, and the daemon's, the hooks' and npm's logs in `artifacts/logs`, with the dashboard's access token blanked.
`artifacts/logs/rerail-home/events.tsv` is each session's events in order, with how long after the session's start each
came (the timeline that shows, say, a write made before the session's code rules opened, #623). A kept sandbox drops
its npm cache; with `RERAIL_JOURNEY_KEEP=artifacts`, as CI sets it, it keeps `artifacts/` alone, so a run's failed
journeys cannot fill the runner's disk. Only `artifacts/` leaves CI's runner, so nothing else of the sandbox (its
database, its device secrets) is uploaded.

The agent tier (`agent/`) runs real coding agents, so it is skipped unless `RERAIL_JOURNEY_AGENT=1`, and then needs
the provider variables CI's `provider-smoke` and `real-sessions` jobs set; a journey missing one fails, naming it. No
agent reads a login or configuration of your own home, and each gets only the provider variables its job names. The
agents run with full permissions (Claude Code's `bypassPermissions`, Codex's full access, Cursor's `--force`): the
sandbox keeps them from your configuration, but not a command they run from the rest of the machine. So the tier
starts only on a disposable machine: CI's runner (`CI=true`), or a VM or container you name as disposable with
`RERAIL_JOURNEY_AGENT_LOCAL=1`. A1 reads a release's Claude Code plugin from its own tag (`v<version>`), so the
checkout needs the release tags (`git fetch --tags`). A canary has no tag: A1 reads its exact public npm manifest,
requires the recorded `gitHead` commit in the checkout, and extracts that commit's plugin, pinning its install skill
to the canary version. Missing or invalid provenance fails; the current checkout is never a fallback. With `--build`,
A1 reads the checkout's plugin and pins it to the build's version, so the checkout must be the commit the build was made from.

## In CI

`.github/workflows/journeys.yml` runs the suite around a release, never on a pull request: on every canary build
(`release-canary.yml`, nightly and on demand), after core's publish to `next` (`release.yml`), before the packs'
promotion (`release-packs.yml`), and by hand:

```bash
gh workflow run journeys.yml --ref main -f core=<version | next>
gh workflow run journeys.yml --ref main -f core=<canary version> -f channel=canary
```

`channel` names where each pack's version comes from: `next` (the default), as `rerail update --channel next` installs
it, or `canary`, a canary build's set, as a consumer on `canary` installs it (its `canary`, else its `next`, else its
`latest`). The jobs hand it to the journeys as `RERAIL_JOURNEY_CHANNEL` (`support/run-config.ts`), which a local run
can set too; the updates from older releases then update on that channel.

It resolves the candidate set once, runs the scripted tier on Linux x64, macOS arm64 and Windows x64 and the agent tier
on Linux x64 (with S5's Claude Code session on macOS arm64 and Windows x64 too), and, when every job passes, records the
set it tested as the artifact `journeys-pass-<hash>`, and, on the canary channel, as `journeys-pass-canary-<hash>`.
Each promotion refuses unless a pass names the set npm holds once it is approved
(`scripts/release/candidates/journeys-record.mjs check`; [docs/release.md](../docs/release.md#before-promoting)).
Core and pack releases reach `next` only after matching canary contents and an exact full-set journeys pass, then
protected `release` approval (`journeys-record.mjs canary` / `packs-canary`;
[docs/release.md](../docs/release.md#before-publishing-to-next)).
The run summary lists only failures and the passed count, each agent journey that passed only on its retry, and the
packs left out of the candidate set, so not tested, with why.

`.github/workflows/release-canary.yml` runs it every night on `main`, on the canary build it published, or on the newest
core on `canary`, `next` or `latest` on a quiet night, with the canary pack set, and on every canary run by hand
(docs/release.md, "Automatic canary builds"). A canary goes to the downstream consumers only once they pass on it.
One issue tracks a nightly failure for as long as it lasts (`scripts/release/candidates/nightly-issue.mjs`): the first
night that fails opens it, each later one comments on it and brings its description up to that night's failures and
journey review, and the first night that
passes closes it; the next failure opens a new one. A re-run of an older night, once a newer one has reported, leaves
the issue as it is. To test `main` again once a fix is merged, publish a canary of it, whose run runs the journeys:

```bash
gh workflow run release-canary.yml --ref main
```

`npm run test:journeys:unit` runs the unit tests in this folder, such as `inventories.test.ts`; CI's lint job runs them
on every pull request.

## Journey review

Every flow (the six and the agent tier's skills journey, listed in `review/steps.ts`) records each step a person or coding
agent takes, with its response time and interactions, against a performance budget in `review/steps/`. The `summary`
job builds a page per journey from them, and an index that names the release candidate, uploaded as the artifact
`journeys-review`, and lists each step that needs attention. It is informational only. See
[review/README.md](review/README.md).

## Layout

- `flows/`: the six scripted flows.
- `checks/`: the scripted checks; `checks/commands.ts` holds a case for every command.
- `agent/`: the agent tier, one flow (`skills.journey.ts`) and one check (`real-agents.journey.ts`).
- `support/`: the inventories, and the helpers the journeys share.
- `manifest.ts`, `exemptions.ts`: what each journey covers, and what is exempt.
- `run.ts`: `npm run journeys`, which reads `--core`, `--build` and `--agent` and hands the rest to vitest.
- `review/`: the journey review's budgets, recorder and page builder.
