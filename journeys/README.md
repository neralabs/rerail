# journeys

Release journeys: what a person does with the installed product, run against a release candidate on `next` before it is
promoted to `latest`.

A journey is one `*.journey.ts` file. It starts in a sandbox with its own home, installs the candidate, drives the
product as a person or a coding agent would, and asserts what it observes. Journeys reach npm, so they are not part of
`npm test`: `vitest.config.ts` leaves `*.journey.ts` out, and `vitest.journeys.config.ts` collects only them.

There are two tiers:

- `scripted`: a scripted agent sends the hook events a coding agent would, so the run is deterministic.
- `agent`: a real coding agent drives the session.

## Adding a journey

1. Write `journeys/<area>/<name>.journey.ts`.
2. Add an entry to `JOURNEYS` in `manifest.ts` with its `id`, `file`, `tier` and `covers`: the CLI commands, skills,
   slash commands, API routes and hosts it exercises, named as `support/inventories.ts` lists them.

The coverage check compares those inventories with every journey's `covers`. It fails an item no journey covers and no
exemption names, and a journey or exemption that names something that no longer exists.

## Exempting an item

Add it to the matching record in `exemptions.ts` with the reason. An exemption without a reason fails the check.

## Running

`npm run journeys -- <vitest arguments>` runs the journeys. `RERAIL_JOURNEY_CORE` names the core version they test, a
published version or `next` (the default); the packs are the candidate set that version resolves to. A failed
journey keeps its sandbox, and says where: set-up's steps and the dashboard's trace are in its `artifacts` folder.

The agent tier (`agent/`) runs real coding agents, so it is skipped unless `RERAIL_JOURNEY_AGENT=1`, and then needs
the provider variables CI's `provider-smoke` and `real-sessions` jobs set; a journey missing one fails, naming it. No
agent reads a login or configuration of your own home, and each gets only the provider variables its job names. The
agents run with full permissions (Claude Code's `bypassPermissions`, Codex's full access, Cursor's `--force`): the
sandbox keeps them from your configuration, but not a command they run from the rest of the machine. So the tier
starts only on a disposable machine: CI's runner (`CI=true`), or a VM or container you name as disposable with
`RERAIL_JOURNEY_AGENT_LOCAL=1`. A1 reads the Claude Code plugin from the candidate's own tag (`v<version>`), so the
checkout needs the release tags (`git fetch --tags`).

`npm run test:journeys:unit` runs the unit tests in this folder, such as `inventories.test.ts`; CI's lint job runs them
on every pull request.

## Layout

- `support/`: the inventories, and the helpers the journeys share.
- `manifest.ts`, `exemptions.ts`: what each journey covers, and what is exempt.
