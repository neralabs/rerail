# @neralabs/rerail-pack-vue

Every notable change to this rule pack, latest first. Each release says how many rules the pack ships, then lists its changes, rule by rule, under Added, Changed, Deprecated, Removed, Fixed and Security, as in [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/); releases from before the pack's notes took that format list them without those headings. There are two differences: a heading reads `## <version> (<date>)` rather than `## [<version>] - <date>`, and changes waiting for the next release are [changesets](../../.changeset/README.md), so there is no `## Unreleased`.

Versions are numbered as in [Semantic Versioning](https://semver.org/spec/v2.0.0.html), which promises nothing about compatibility below 1.0.0. Below 1.0.0 a version's minor follows the Rerail line it needs (0.2.x needs Rerail 0.2 or newer), and a patch can add, change or remove rules, so read the notes before you update.

## 0.3.2 (2026-12-17)

23 rules, 21 of them on by default.

### Changed

- Every rule in the pack now gives its risk, layer and severity, so the dashboard's Risk filter and search find its rules by what they guard against.

## 0.3.1 (2026-12-16)

23 rules, 21 of them on by default.

### Changed

- The pack now says which languages it is for, which the dashboard's Add rule packs files it under, and each of its rules carries tags the dashboard's search and Tag filter find it by. The pack needs Rerail 0.3.1 or newer.

## 0.3.0 (2026-12-15)

23 rules, 21 of them on by default.

### Changed

- Updated rules for Rerail 0.3.0's declared cross-file placement, typed document and place columns, and explicit guest relations; this release requires Rerail 0.3.0 or newer.

## 0.2.0 (2026-12-02)

23 rules, 21 of them on by default.

### Changed

- Requires Rerail 0.2.3 or newer: the rules are now written in `.rerail`, Rerail's rule language, in place of JSON rule documents. Each is checked against its JSON rule, with the same findings apart from the differences the pack records with evidence, and its options and linter suppression comments.

## 0.1.8 (2026-11-17)

23 rules, 21 of them on by default.

### Changed

- The pack now fits every Rerail from 0.1.0 on, not only 0.1.x, so updating Rerail past 0.1.x no longer leaves it out. Its rules are unchanged.
- The pack's summary line and its README now name the tool versions it matches.

## 0.1.7 (2026-11-06)

23 rules, 21 of them on by default.

### Changed

- The pack's npm page lists keywords: Rerail, its language and the tools it ports, so a search on npm finds it. Its rules are unchanged.

## 0.1.6 (2026-11-04)

23 rules, 21 of them on by default.

- 4 new rules: `eslint-plugin-vue-no-dupe-keys`, `eslint-plugin-vue-require-valid-default-prop` and `eslint-plugin-vue-return-in-computed-property` start in Steer; `eslint-plugin-vue-no-unused-refs` starts off.

## 0.1.5

### Patch Changes

- 7392aea: README and licence notes: the pack's test data now lives outside the package; no rule changes.
- 115b81b: Vue pack: eslint-plugin-vue is gated by port readiness, and 19 rules that pass every rule gate and the pack's conformance check ship: `attribute-hyphenation`, `no-async-in-computed-properties`, `no-child-content`, `no-deprecated-v-on-native-modifier`, `no-duplicate-attributes`, `no-export-in-script-setup`, `no-mutating-props`, `no-ref-as-operand`, `no-side-effects-in-computed-properties`, `no-template-shadow`, `no-unused-vars`, `no-use-v-if-with-v-for`, `no-v-html`, `no-v-text-v-html-on-component`, `no-watch-after-await`, `require-v-for-key`, `v-on-event-hyphenation` and `valid-v-for` on, as `flat/recommended` turns them on, and `no-setup-props-reactivity-loss` off (no recommended eslint-plugin-vue configuration turns it on). The ports report the ranges eslint-plugin-vue reports (the directive, attribute, start tag, identifier or child content, no longer a point at its start), `no-unused-vars` reads a Vue 2 filter's name as no reference, as vue-eslint-parser does, and `no-mutating-props` checks `v-model` before the prop lookup so it stays within the engine's work budget. 5 remain candidates.

## 0.1.4

### Patch Changes

- e06db22: Vue pack: messages whose rewrite only changed the voice are back to their original wording; in an eval with a coding agent, the original and rewritten messages steered it equally well.
- e06db22: Vue pack: every rule description now says in one plain sentence what the rule wants; the exact matching detail moved to the pack README.
- e06db22: Vue pack: every violation message now says in one sentence what to change in the flagged code, without tool names or rule codes.

## 0.1.3

### Patch Changes

- 1fbb06c: Vue pack candidates: script and template-expression ports read the component's program with `ast.embedded: "script-block"`, script markers and template elements through `host`, and template rules reach the program with `embedded`. `no-unused-vars` counts a native descendant tag as a use, as eslint-plugin-vue does, so its declared divergence is gone.

## 0.1.2

### Patch Changes

- da9e12b: First release through the release workflow with npm trusted publishing. The rules are unchanged.

## 0.1.1

### Patch Changes

- 2a303bf: Vue pack: ships no rules yet. Its 24 eslint-plugin-vue ports are candidates until they pass the V1 rule validation gates, and the pack is never recommended while it has no rules.
- 2a303bf: Add the Vue pack: eslint-plugin-vue ports.
