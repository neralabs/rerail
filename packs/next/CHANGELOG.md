# @neralabs/rerail-pack-next

Every notable change to this rule pack, latest first. Each release says how many rules the pack ships, then lists its changes, rule by rule, under Added, Changed, Deprecated, Removed, Fixed and Security, as in [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/); releases from before the pack's notes took that format list them without those headings. There are two differences: a heading reads `## <version> (<date>)` rather than `## [<version>] - <date>`, and changes waiting for the next release are [changesets](../../.changeset/README.md), so there is no `## Unreleased`.

Versions are numbered as in [Semantic Versioning](https://semver.org/spec/v2.0.0.html), which promises nothing about compatibility below 1.0.0. Below 1.0.0 a version's minor follows the Rerail line it needs (0.2.x needs Rerail 0.2 or newer), and a patch can add, change or remove rules, so read the notes before you update.

## 0.3.2 (2026-12-17)

23 rules, all on by default.

### Changed

- Every rule in the pack now gives its risk, layer and severity, so the dashboard's Risk filter and search find its rules by what they guard against.

## 0.3.1 (2026-12-16)

23 rules, all on by default.

### Changed

- The pack now says which languages it is for, which the dashboard's Add rule packs files it under, and each of its rules carries tags the dashboard's search and Tag filter find it by. The pack needs Rerail 0.3.1 or newer.

## 0.3.0 (2026-12-15)

23 rules, all on by default.

### Changed

- Updated rules for Rerail 0.3.0's declared cross-file placement, typed document and place columns, and explicit guest relations; this release requires Rerail 0.3.0 or newer.

## 0.2.1 (2026-12-04)

23 rules, all on by default. No change to its rules.

## 0.2.0 (2026-12-02)

23 rules, all on by default.

### Added

- `next-practice-redirect-in-try` (starts in Steer): Call redirect(), notFound() and the other throwing next/navigation functions outside a try whose catch swallows errors, or rethrow them from the catch with unstable_rethrow(err).
- `next-practice-revalidate-unknown-target` (starts in Steer): Revalidate a route the app has; a misspelt, renamed or untyped revalidatePath target refreshes nothing, and readers keep serving stale data.

### Changed

- Needs Rerail 0.2.3 or newer: its App Router rules written in .rerail give dimensions, and redirect-in-try resolves imports through the tsconfig's `paths`, which older Rerail does not read.
- Requires Rerail 0.2.3 or newer: the rules are now written in `.rerail`, Rerail's rule language, in place of JSON rule documents. Each is checked against its JSON rule, with the same findings apart from the differences the pack records with evidence, and its options and linter suppression comments.

## 0.1.8 (2026-11-17)

21 rules, all on by default.

### Changed

- The pack now fits every Rerail from 0.1.0 on, not only 0.1.x, so updating Rerail past 0.1.x no longer leaves it out. Its rules are unchanged.
- The pack's summary line and its README now name the tool versions it matches.

## 0.1.7 (2026-11-06)

21 rules, all on by default.

### Changed

- The pack's npm page lists keywords: Rerail, its language and the tools it ports, so a search on npm finds it. Its rules are unchanged.

### Fixed

- `next-no-assign-module-variable` now reports `module` declared in the head of a `for…of` or `for…in` loop, such as `for (const module of mods)`, as `@next/eslint-plugin-next` does. It reports at the `const`, `let` or `var` keyword.

## 0.1.6 (2026-11-04)

21 rules, all on by default. No change to its rules.

## 0.1.5 (2026-11-04)

21 rules, all on by default.

- No change to its rules.

## 0.1.4

### Patch Changes

- 9c30a1e: Next.js pack: the 15 rules `@next/eslint-plugin-next`'s recommended configuration sets to `warn` now start in `log` mode, recorded but not steered: `no-img-element`, `no-head-element`, `no-sync-scripts`, `no-css-tags`, `google-font-display`, `google-font-preconnect`, `next-script-for-ga`, `no-unwanted-polyfillio`, `no-styled-jsx-in-document`, `no-title-in-document-head`, `no-async-client-component`, `no-before-interactive-script-outside-document`, `no-typos`, `no-page-custom-font` and `no-location-assign-relative-destination`. The six it sets to `error` still steer.
- 7392aea: README and licence notes: the pack's test data now lives outside the package; no rule changes.
- d0dd309: README: internal ticket references removed; no rule changes.
- 211e8b5: The note on the port readiness recording in each `licenses/*/UPSTREAM.md` names the upstream licence file kept beside it (`LICENSE`) by its own name.

## 0.1.3

### Patch Changes

- e06db22: Next.js pack: messages whose rewrite only changed the voice are back to their original wording; in an eval with a coding agent, the original and rewritten messages steered it equally well.
- e06db22: Next.js pack: every rule description now says in one plain sentence what the rule wants; the exact matching detail moved to the pack README.
- e06db22: Next.js pack: every violation message now says in one sentence what to change in the flagged code, without tool names or rule codes.

## 0.1.2

### Patch Changes

- 0ab3ced: Next pack: `next-no-img-element`'s message now says what switching to `next/image` needs (`width` and `height`, or `fill`, unless `src` is a static import; a matching `images.remotePatterns` entry for a remote `src`) and that `// eslint-disable-next-line @next/next/no-img-element -- <reason>` keeps `<img>`, for example for images from arbitrary hosts. What it reports is unchanged.
- d1e67d7: Next.js pack: `google-font-display`, `no-head-element`, `no-location-assign-relative-destination` and `no-page-custom-font` pass every rule gate and ship, all on; 21 rules ship and none remain candidates.
- ac01449: Next probes: the app-router, pages-router, route-handler, segment-config, middleware and client-hook probes read `app/`, `src/app/`, `pages/` and `middleware` paths relative to the nearest `package.json` that depends on `next`, so a Next app in a subfolder (`apps/web/app/page.tsx`) is checked and an `app/` folder of a package without `next` is not.
- ac01449: Next probes: the client-hook probe reports a hook only in a module of the app's server module graph (`file.package.serverGraph`), so a hook module that only a `"use client"` module imports, or that nothing imports, is no longer reported, and one a server page reaches through a `tsconfig.json` alias is.
- 3049ced: The match definition names its npm dependencies in the new form, `{ "dependencies": { "ecosystem": "npm", "names": [...] } }`, which core reads alongside PyPI and Composer dependencies. Which repositories the pack fits is unchanged.

## 0.1.1

### Patch Changes

- 93bce5e: Recordings: two cases Rerail wrote, an `<img>` and a `<script>` whose `src` holds a bare `&`, now scored against the plugin.
- 37c902a: Next.js pack: every rule honours Oxlint 1.88.0's suppression comments naming it (`// oxlint-disable-next-line no-img-element` and the other `oxlint-disable` forms), as well as ESLint's. The 9 rules Biome 2.5.15 has a rule the same as honour `biome-ignore` comments naming it (`// biome-ignore lint/performance/noImgElement: reason` and the other `biome-ignore` forms), as do 2 candidates.
- fbb6104: First release: 17 @next/eslint-plugin-next 16.3.8 rules ported to Rerail code rules.
- a0200c4: The package names the repository and directory it is published from, `neralabs/rerail` at `packs/<id>`.
- 740cf08: One rule id style in every pack, before any pack is published: lowercase letters, digits and dashes, the same string as the rule's document file name and its port's id in `conformance.json`. JavaScript's `eslint:<rule>` and `unicorn:<rule>` ids become `eslint-<rule>` and `unicorn-<rule>`, with their documents renamed to match; TypeScript's `typescript-eslint:<rule>` become `typescript-eslint-<rule>`; Python's `python-conformance:<tool>-<rule>` become `<tool>-<rule>`; React's `react:no-array-index-key` becomes `react-no-array-index-key`; Next's probe documents are named for their ids; the complexity rules become `complexity-cyclomatic-<language>`. TypeScript's `no-explicit-any` candidate is converted from the older policy format to `rerail.policy/v1` and moves to `candidates/rules/`. The JavaScript and TypeScript packs say how many of their rules start on.
