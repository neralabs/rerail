# @neralabs/rerail-pack-typescript

Every notable change to this rule pack, latest first. Each release says how many rules the pack ships, then lists its changes, rule by rule, under Added, Changed, Deprecated, Removed, Fixed and Security, as in [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/); releases from before the pack's notes took that format list them without those headings. There are two differences: a heading reads `## <version> (<date>)` rather than `## [<version>] - <date>`, and changes waiting for the next release are [changesets](../../.changeset/README.md), so there is no `## Unreleased`.

Versions are numbered as in [Semantic Versioning](https://semver.org/spec/v2.0.0.html), which promises nothing about compatibility below 1.0.0. Below 1.0.0 a version's minor follows the Rerail line it needs (0.2.x needs Rerail 0.2 or newer), and a patch can add, change or remove rules, so read the notes before you update.

## 0.3.2 (2026-12-17)

65 rules, 23 of them on by default.

### Changed

- Every rule in the pack now gives its risk, layer and severity, so the dashboard's Risk filter and search find its rules by what they guard against.

## 0.3.1 (2026-12-16)

65 rules, 23 of them on by default.

### Changed

- The pack now says which languages it is for, which the dashboard's Add rule packs files it under, and each of its rules carries tags the dashboard's search and Tag filter find it by. The pack needs Rerail 0.3.1 or newer.

## 0.3.0 (2026-12-15)

65 rules, 23 of them on by default.

### Changed

- Updated rules for Rerail 0.3.0's declared cross-file placement, typed document and place columns, and explicit guest relations; this release requires Rerail 0.3.0 or newer.

## 0.2.2 (2026-12-08)

65 rules, 23 of them on by default. No change to its rules.

## 0.2.1 (2026-12-02)

65 rules, 23 of them on by default.

### Changed

- Requires Rerail 0.2.3 or newer: the rules are now written in `.rerail`, Rerail's rule language, in place of JSON rule documents. Each is checked against its JSON rule, with the same findings apart from the differences the pack records with evidence, and its options and linter suppression comments.

## 0.2.0 (2026-11-24)

65 rules, 23 of them on by default.

### Changed

- Needs Rerail 0.2.1 or newer, the first published Rerail after 0.1.5 that loads all of its rules.

### Fixed

- `typescript-eslint-no-invalid-this` no longer tells agents that `this` is undefined in a `function` passed as an argument, such as a Mocha test or a Cypress command, which bind it. There it says to keep the `function` and declare `this` as its first parameter. What the rule reports is unchanged.
- `typescript-eslint-no-invalid-void-type` no longer reports `void` as a function or method call's type argument, such as `Promise.withResolvers<void>()` or `expectTypeOf(x).toEqualTypeOf<void>()`, while generic type arguments are allowed (the default). typescript-eslint still reports these; the steer to `undefined` breaks such code.

## 0.1.9 (2026-11-20)

65 rules, 23 of them on by default.

### Changed

- This version needs Rerail 0.2.1 or newer, where rules that test punctuation or keywords such as `,`, `=>` or `require` run again; 0.2.1 skips the previous version's. What they report is unchanged.

### Fixed

- `typescript-eslint-no-extraneous-class` with `allowWithDecorator` set to `true` no longer reports a class whose decorator stands before `export`, as in `@NgModule({}) export class AppModule {}` or `@Injectable() export default class Store {}`, matching typescript-eslint.
- `typescript-eslint-no-unused-vars` reports an unused `using` or `await using` declaration, as typescript-eslint does.

## 0.1.8 (2026-11-17)

65 rules, 23 of them on by default.

### Changed

- The pack now fits every Rerail from 0.1.0 on, not only 0.1.x, so updating Rerail past 0.1.x no longer leaves it out. Its rules are unchanged.
- The pack's summary line and its README now name the tool versions it matches.

## 0.1.7 (2026-11-06)

65 rules, 23 of them on by default.

### Changed

- The pack's npm page lists keywords: Rerail, its language and the tools it ports, so a search on npm finds it. Its rules are unchanged.

## 0.1.6 (2026-11-04)

65 rules, 23 of them on by default.

### Fixed

- `typescript-eslint-no-unused-expressions` now tells agents to rewrite a short-circuit call such as `a && f()` as an `if` that keeps its condition, and names the condition. Agents given the old message sometimes dropped the condition. What the rule reports is unchanged.

## 0.1.5 (2026-11-04)

65 rules, 23 of them on by default.

- 41 new rules (38 from typescript-eslint and 3 from @vitest/eslint-plugin): 9 start in Steer, 1 in Log and 31 off.

## 0.1.4

### Patch Changes

- 7392aea: README and licence notes: the pack's test data now lives outside the package; no rule changes.
- d0dd309: README: internal ticket references removed; no rule changes.
- 5976319: TypeScript pack: 3 more typescript-eslint 8.70.1 rules ship, all on: `no-empty-object-type`, `no-unsafe-declaration-merging` and `triple-slash-reference` (24 rules, 11 of them off). 12 more ports join the candidates. `no-restricted-types` is out of scope: at its default options it reports nothing. The README says why `no-magic-numbers` stays a candidate and why `init-declarations` can't match upstream's tests.
- 211e8b5: The note on the port readiness recording in each `licenses/*/UPSTREAM.md` names the upstream licence file kept beside it (`LICENSE`) by its own name.

## 0.1.3

### Patch Changes

- e06db22: TypeScript pack: messages whose rewrite only changed the voice are back to their original wording; in an eval with a coding agent, the original and rewritten messages steered it equally well. Messages where the original steered the agent better in that eval are back to their original wording too.
- e06db22: TypeScript pack: every rule description now says in one plain sentence what the rule wants; the exact matching detail moved to the pack README.
- e06db22: TypeScript pack: every violation message now says in one sentence what to change in the flagged code, without tool names or rule codes.

## 0.1.2

### Patch Changes

- 3049ced: The match definition names its npm dependencies in the new form, `{ "dependencies": { "ecosystem": "npm", "names": [...] } }`, which core reads alongside PyPI and Composer dependencies. Which repositories the pack fits is unchanged.
- ac01449: TypeScript pack: every typescript-eslint rule runs on TypeScript files only, so `no-require-imports` no longer reports CommonJS `require` in `.js` and `.cjs` files and no rule reports a JavaScript file its ESLint core twin already reports; the vscode corpus is scored on its TypeScript files.
- d1e67d7: TypeScript pack: `no-wrapper-object-types` moves to `candidates/` after failing the port readiness gates' `engine-reads-goldens` on vscode files the engine cannot fully read; 21 rules ship, 11 off.

## 0.1.1

### Patch Changes

- c5128c8: READMEs: JavaScript is parsed with the vendored, patched tree-sitter-javascript 0.25.0, and the patched tree-sitter-typescript reads vscode's import types, so the JavaScript and TypeScript packs declare no divergences (the eleven were files the grammars could not parse).
- a0200c4: The package names the repository and directory it is published from, `neralabs/rerail` at `packs/<id>`.
- 740cf08: One rule id style in every pack, before any pack is published: lowercase letters, digits and dashes, the same string as the rule's document file name and its port's id in `conformance.json`. JavaScript's `eslint:<rule>` and `unicorn:<rule>` ids become `eslint-<rule>` and `unicorn-<rule>`, with their documents renamed to match; TypeScript's `typescript-eslint:<rule>` become `typescript-eslint-<rule>`; Python's `python-conformance:<tool>-<rule>` become `<tool>-<rule>`; React's `react:no-array-index-key` becomes `react-no-array-index-key`; Next's probe documents are named for their ids; the complexity rules become `complexity-cyclomatic-<language>`. TypeScript's `no-explicit-any` candidate is converted from the older policy format to `rerail.policy/v1` and moves to `candidates/rules/`. The JavaScript and TypeScript packs say how many of their rules start on.
- 2ce6ed7: TypeScript pack: `typescript-eslint-no-unused-expressions` no longer reports `as`/`satisfies` type tests whose type is a name with two or more dots (`z.email() satisfies z.core.$ZodStringFormatTypes;`), matching typescript-eslint. `x as A.B.C;` around a non-call is still reported, as upstream does.
- d91a72b: `typescript-eslint-class-literal-property-style` now tells an agent to check for subclasses that override a getter as an accessor before turning it into a readonly field, since that change breaks the override with TS2611.
- ea66164: TypeScript pack: `typescript-eslint-consistent-generic-constructors` (candidate) tells agents to keep a generic type annotation when the project compiles with `isolatedDeclarations` and the declaration is exported, where moving the type arguments to the constructor fails tsc with TS9010.
- e36b7e0: typescript-eslint-no-namespace does not report `global { … }` inside `declare module 'x' { … }`, a global augmentation, as typescript-eslint does not; the engine now parses it, as an `internal_module` named `global`.
- f3f92c2: TypeScript pack: the 14 ESLint core rules move to the JavaScript pack (11 shipped there, 3 as candidates), so the pack holds no ESLint core rule and ships its 22 typescript-eslint rules.
- 37c902a: TypeScript pack: every rule honours ESLint's suppression comments naming it (`// eslint-disable-next-line @typescript-eslint/consistent-type-definitions` and the other `eslint-disable` forms), as ESLint does, and Oxlint 1.88.0's (`// oxlint-disable-next-line consistent-type-definitions`); before, 6 of the 22 honoured ESLint's and none Oxlint's. The candidates do too. The 16 rules Biome 2.5.15 has a rule the same as honour `biome-ignore` comments naming it (`// biome-ignore lint/style/useConsistentTypeDefinitions: reason` and the other `biome-ignore` forms), as do 17 candidates.
- 3fa1466: TypeScript pack: 16 typescript-eslint rules join the pack (22 rules); 11 typescript-eslint rules start off because no approved typescript-eslint configuration turns them on; `no-this-alias` moves to `candidates/` after failing upstream's tests, and 30 typescript-eslint and @vitest/eslint-plugin ports are candidates. The pack is not released yet.
- 2110bb7: TypeScript pack: the @vitest/eslint-plugin candidate ports (`expect-expect`, `no-disabled-tests`, `no-focused-tests`; scored, not shipped) report a call only when upstream counts it as Vitest's: its head is a global, a binding of `vitest` (a named import, a key destructured from `require` or `await import`, or a `.extend` of a test function so bound) or a test context, and its chain is one the plugin accepts. `it`, `test` and `describe` from `node:test`, `bun:test`, AVA or a local binding are no longer reported. Findings sit where the plugin's do (the `.only`/`.skip` property, an `{ only: true }`/`{ skip: true }` option's key), renamed imports and `.extend`ed tests are followed, and expect-expect reads tests without a callback, table calls (`.each`, `.for`) and helpers a test names; the three ports match the plugin on all its own test cases.
- fbb6104: The TypeScript pack moves to packs/typescript: 22 typescript-eslint rules ported to Rerail code rules.
