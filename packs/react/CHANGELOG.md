# @neralabs/rerail-pack-react

Every notable change to this rule pack, latest first. Each release says how many rules the pack ships, then lists its changes, rule by rule, under Added, Changed, Deprecated, Removed, Fixed and Security, as in [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/); releases from before the pack's notes took that format list them without those headings. There are two differences: a heading reads `## <version> (<date>)` rather than `## [<version>] - <date>`, and changes waiting for the next release are [changesets](../../.changeset/README.md), so there is no `## Unreleased`.

Versions are numbered as in [Semantic Versioning](https://semver.org/spec/v2.0.0.html), which promises nothing about compatibility below 1.0.0. Below 1.0.0 a version's minor follows the Rerail line it needs (0.2.x needs Rerail 0.2 or newer), and a patch can add, change or remove rules, so read the notes before you update.

## 0.3.2 (2026-12-17)

51 rules, 32 of them on by default.

### Changed

- Every rule in the pack now gives its risk, layer and severity, so the dashboard's Risk filter and search find its rules by what they guard against.

## 0.3.1 (2026-12-16)

51 rules, 32 of them on by default.

### Changed

- The pack now says which languages it is for, which the dashboard's Add rule packs files it under, and each of its rules carries tags the dashboard's search and Tag filter find it by. The pack needs Rerail 0.3.1 or newer.

## 0.3.0 (2026-12-15)

51 rules, 32 of them on by default.

### Changed

- Updated rules for Rerail 0.3.0's declared cross-file placement, typed document and place columns, and explicit guest relations; this release requires Rerail 0.3.0 or newer.

## 0.2.2 (2026-12-08)

51 rules, 32 of them on by default.

### Fixed

- `react-hooks-set-state-in-effect` no longer takes minutes on large checkouts. It compared every call with every earlier `if` in every function, React or not; it now does that only in the effects it checks. It reports the same.
- `react-jsx-no-undef` no longer looks up every name of every file. It searched the scopes around each identifier, JSX or not; it now looks up only the names in JSX tags, and works out a file's first scopes only where it has a tag. It reports the same.
- `react-practice-fresh-dependency` now reads argument and parameter lists only in files that list a React Hook's dependencies, so files without React cost it nearly nothing. It reports the same.
- `react-practice-selector-returns-new-collection` now reads object and array literals only in files that call a store Hook, so files without one cost it nearly nothing. It reports the same.

## 0.2.1 (2026-12-04)

51 rules, 32 of them on by default.

### Fixed

- `react-jsx-no-constructed-context-values` needs Rerail 0.2.4 or later, the first release that tells a package using the React Compiler apart, so the pack now asks for it. On Rerail 0.2.3, `rerail packs update` could not load React 0.2.0 because of this rule and kept the version you had.
- `react-jsx-no-constructed-context-values` no longer asks for `useMemo` in a package that uses the React Compiler, which memoizes context values itself. A file is skipped when its package.json lists `babel-plugin-react-compiler` or `react-compiler-runtime` among its dependencies.

## 0.2.0 (2026-12-02)

51 rules, 32 of them on by default.

### Changed

- Requires Rerail 0.2.3 or newer: the rules are now written in `.rerail`, Rerail's rule language, in place of JSON rule documents. Each is checked against its JSON rule, with the same findings apart from the differences the pack records with evidence, and its options and linter suppression comments.

## 0.1.12 (2026-11-24)

51 rules, 32 of them on by default.

### Fixed

- `react-hooks-rules-of-hooks` no longer reports a `use` call the file binds to something other than React, such as chai's imported `use(plugin)`, markdown-it's `Md.use(plugin)` or a test fixture's `use` parameter, as a Hook called outside a component. React's `use`, imported from `react` or unbound, is still checked.

## 0.1.11 (2026-11-20)

51 rules, 32 of them on by default.

### Fixed

- `react-jsx-no-target-blank` treats `target` and `rel` conditionals whose tests are both something other than a name, such as `url.startsWith("http") ? …`, as one test, as eslint-plugin-react does: only the `rel` branch beside an exact `_blank` must hold `noreferrer`. Such links are no longer reported, and one whose target is `_BLANK` now is.

## 0.1.10 (2026-11-17)

51 rules, 32 of them on by default.

### Changed

- The pack now fits every Rerail from 0.1.0 on, not only 0.1.x, so updating Rerail past 0.1.x no longer leaves it out. Its rules are unchanged.
- The pack's summary line and its README now name the tool versions it matches.

## 0.1.9 (2026-11-12)

51 rules, 32 of them on by default.

### Added

- `react-practice-cache-update-in-mutate-call` (starts in Steer): Update the query cache in a mutation's own options, not in callbacks passed to mutate(); those are dropped if the component unmounts before the mutation finishes.
- `react-practice-callback-for-dom-only` (starts in Steer): Don't wrap a function in useCallback when it is only called or passed to built-in elements' event props; nothing reads its identity, so the memo is wasted work.
- `react-practice-fresh-dependency` (starts in Steer): Keep values rebuilt on every render, such as filter or map results and the props object, out of effect, memo and callback dependency arrays.
- `react-practice-hoist-static-value` (starts in Steer): Move objects, arrays and functions that read nothing from a component or hook to module scope when they are passed to child components, custom hooks or dependency arrays.
- `react-practice-lifecycle-hook` (starts in Steer): Use useEffect instead of once-on-mount hooks from hook libraries when the callback reads props or state; those hooks hide the reads from dependency checks.
- `react-practice-memo-trivial-expression` (starts in Steer): Don't wrap a dependency, or a cheap operator or property-read expression over only the dependencies, in useMemo; use or compute it during render.
- `react-practice-mounted-ref-never-reset` (starts in Steer): Set a mount ref back to true in the effect's setup when its cleanup sets it false; a Strict Mode re-run or an Activity re-show otherwise leaves it false for good.
- `react-practice-selector-returns-new-collection` (starts in Steer): Avoid selectors on the app's own store hooks that return a new object or array without a shallow comparison; the component may re-render on every store change.
- `react-practice-side-effect-in-render` (starts in Steer): Don't navigate, send analytics events or dispatch store actions in the body of a component or hook; do it in an event handler or an effect, since render can run many times.
- `react-practice-then-without-stale-guard` (starts in Steer): Ignore stale results when an effect with dependencies writes a .then result to state; an earlier, slower response can overwrite the state of the latest run.
- `react-practice-request-beside-data-library` (starts in Log): Fetch server data with a query hook in files that already use a data-fetching library, not with a request in useEffect saved to useState; the library handles caching and races.

## 0.1.8 (2026-11-06)

40 rules, 21 of them on by default.

### Changed

- The pack's npm page lists keywords: Rerail, its language and the tools it ports, so a search on npm finds it. Its rules are unchanged.

## 0.1.7 (2026-11-04)

40 rules, 21 of them on by default. No change to its rules.

## 0.1.6 (2026-11-04)

40 rules, 21 of them on by default.

- 40 new rules (30 from eslint-plugin-react and 10 from eslint-plugin-react-hooks): 20 start in Steer, 1 in Log and 19 off.

## 0.1.5

### Patch Changes

- 7392aea: README and licence notes: the pack's test data now lives outside the package; no rule changes.
- 211e8b5: The note on the port readiness recording in each `licenses/*/UPSTREAM.md` names the upstream licence file kept beside it (`LICENSE`) by its own name.

## 0.1.4

### Patch Changes

- e06db22: React pack: messages whose rewrite only changed the voice are back to their original wording; in an eval with a coding agent, the original and rewritten messages steered it equally well.
- e06db22: React pack: every rule description now says in one plain sentence what the rule wants; the exact matching detail moved to the pack README.
- e06db22: React pack: every violation message now says in one sentence what to change in the flagged code, without tool names or rule codes.

## 0.1.3

### Patch Changes

- 3049ced: The match definition names its npm dependencies in the new form, `{ "dependencies": { "ecosystem": "npm", "names": [...] } }`, which core reads alongside PyPI and Composer dependencies. Which repositories the pack fits is unchanged.
- ac01449: React pack: every rule skips files whose JSX belongs to another library (an `@jsx`/`@jsxImportSource` pragma naming it, `h` or `createElement` imported from Stencil, Preact, Vue, Solid, Hyperapp or Mithril, or a package that depends on Vue, Preact or another such library and not on React), so Stencil components no longer get `jsx-key` and `react-in-jsx-scope` findings and Vue's `useId` is no longer a React Hook.

## 0.1.2

### Patch Changes

- da9e12b: First release through the release workflow with npm trusted publishing. The rules are unchanged.

## 0.1.1

### Patch Changes

- a0200c4: The package names the repository and directory it is published from, `neralabs/rerail` at `packs/<id>`.
- 37c902a: React pack: the candidates honour Oxlint 1.88.0's suppression comments naming their rule (`// oxlint-disable-next-line rules-of-hooks` and the other `oxlint-disable` forms), as well as ESLint's. The 12 candidates Biome 2.5.15 has a rule the same as honour `biome-ignore` comments naming it (`// biome-ignore lint/correctness/useHookAtTopLevel: reason` and the other `biome-ignore` forms).
- 7cf1eeb: React pack: `conformance.json` lists every port again, so CI scores the candidates and reports them without gating, and re-recording no longer crashes; `react-no-array-index-key` reports the upstream rule id and is recorded.
- fbb6104: React pack: ships no rules yet. Its 21 eslint-plugin-react and eslint-plugin-react-hooks ports are candidates until they pass the V1 rule validation gates, and the pack is never recommended while it has no rules.
- 740cf08: One rule id style in every pack, before any pack is published: lowercase letters, digits and dashes, the same string as the rule's document file name and its port's id in `conformance.json`. JavaScript's `eslint:<rule>` and `unicorn:<rule>` ids become `eslint-<rule>` and `unicorn-<rule>`, with their documents renamed to match; TypeScript's `typescript-eslint:<rule>` become `typescript-eslint-<rule>`; Python's `python-conformance:<tool>-<rule>` become `<tool>-<rule>`; React's `react:no-array-index-key` becomes `react-no-array-index-key`; Next's probe documents are named for their ids; the complexity rules become `complexity-cyclomatic-<language>`. TypeScript's `no-explicit-any` candidate is converted from the older policy format to `rerail.policy/v1` and moves to `candidates/rules/`. The JavaScript and TypeScript packs say how many of their rules start on.
