# @neralabs/rerail-pack-complexity

Every notable change to this rule pack, latest first. Each release says how many rules the pack ships, then lists its changes, rule by rule, under Added, Changed, Deprecated, Removed, Fixed and Security, as in [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/); releases from before the pack's notes took that format list them without those headings. There are two differences: a heading reads `## <version> (<date>)` rather than `## [<version>] - <date>`, and changes waiting for the next release are [changesets](../../.changeset/README.md), so there is no `## Unreleased`.

Versions are numbered as in [Semantic Versioning](https://semver.org/spec/v2.0.0.html), which promises nothing about compatibility below 1.0.0. Below 1.0.0 a version's minor follows the Rerail line it needs (0.2.x needs Rerail 0.2 or newer), and a patch can add, change or remove rules, so read the notes before you update.

## 0.3.2 (2026-12-17)

8 rules, all on by default.

### Changed

- Every rule in the pack now gives its risk, layer and severity, so the dashboard's Risk filter and search find its rules by what they guard against.

## 0.3.1 (2026-12-16)

8 rules, all on by default.

### Changed

- The pack now says which languages it is for, which the dashboard's Add rule packs files it under, and each of its rules carries tags the dashboard's search and Tag filter find it by. The pack needs Rerail 0.3.1 or newer.

## 0.3.0 (2026-12-15)

8 rules, all on by default.

### Changed

- Updated rules for Rerail 0.3.0's declared cross-file placement, typed document and place columns, and explicit guest relations; this release requires Rerail 0.3.0 or newer.

## 0.2.0 (2026-12-02)

8 rules, all on by default.

### Changed

- Requires Rerail 0.2.3 or newer: the rules are now written in `.rerail`, Rerail's rule language, in place of JSON rule documents. Each is checked against its JSON rule, with the same findings apart from the differences the pack records with evidence, and its options and linter suppression comments.

## 0.1.9 (2026-11-20)

8 rules, all on by default.

### Changed

- Every rule now takes a `ceiling` option, the highest cyclomatic complexity a function may have (default 6). Set it for one rule with a rule setting's `config`; in internal testing, `rerail scan` also reads it for all 8 rules from `.rerail/packs.json`. The message names the ceiling in effect. Without it, the rules flag exactly what they did.
- Each rule's title now says what its description says, in the same words: "Keep TypeScript functions to 6 or fewer paths" rather than "at cyclomatic complexity 6 or lower". The limit, the rule ids and the message the coding agent reads are unchanged.

## 0.1.8 (2026-11-17)

8 rules, all on by default.

### Added

- `complexity-cyclomatic-java` (starts in Steer): Keep Java methods and constructors to 6 or fewer paths (cyclomatic complexity), counting each if, for, while, catch, switch, ternary and && or ||, so they stay easy to read and test.
- `complexity-cyclomatic-java`: set-up now recommends the pack for a repository with Java source.

### Changed

- The pack's npm keywords now name Blade, as its description does. Its rules are unchanged.
- The pack is now titled "Function complexity". Its rule descriptions explain the count in plain words, as paths through a function, and why it matters. The limit of 6 and the message the coding agent reads are unchanged.
- This version needs the Rerail released with it, or a newer one: update Rerail when you update the pack (`rerail update`). An older Rerail leaves the whole pack out.
- The pack's summary line and its README now name the tool versions it matches.

## 0.1.7 (2026-11-06)

7 rules, all on by default.

### Changed

- The pack's npm page lists keywords: Rerail, its language and the tools it ports, so a search on npm finds it. Its rules are unchanged.

## 0.1.6 (2026-11-04)

7 rules, all on by default.

### Changed

- The pack is now titled "Cyclomatic complexity". The limit is still 6 and now appears in the line under the title.

## 0.1.5 (2026-11-04)

7 rules, all on by default.

- 4 new rules: `complexity-cyclomatic-php`, `complexity-cyclomatic-blade`, `complexity-cyclomatic-rust` and `complexity-cyclomatic-vue` start in Steer.
- Set-up now recommends the pack for PHP, Blade, Rust and Vue source too, not only Python, TypeScript and JavaScript.

## 0.1.4

### Patch Changes

- e95629a: Complexity pack: a `switch` or `match` counts once however many cases it has, as slapkit scores a function, so a flat dispatch table no longer steers an agent to split it. Each steer now names the function, and says it is over the ceiling of 6 and to decompose it.
- 7392aea: README and licence notes: the pack's test data now lives outside the package; no rule changes.

## 0.1.3

### Patch Changes

- e06db22: Complexity pack: every rule description now says in one plain sentence what the rule wants; the exact matching detail moved to the pack README.

## 0.1.2

### Patch Changes

- 3049ced: Complexity pack: set-up recommends it for a repository with Python, TypeScript or JavaScript source (outside tests), as it does every other pack. Core no longer ships it inside its own package; install it like any pack.

## 0.1.1

### Patch Changes

- fbb6104: Complexity pack: the three cyclomatic complexity rules move to packs/complexity, with their pack definition. Core still ships them inside its own package.
- c5128c8: READMEs: JavaScript is parsed with the vendored, patched tree-sitter-javascript 0.25.0, and the patched tree-sitter-typescript reads vscode's import types, so the JavaScript and TypeScript packs declare no divergences (the eleven were files the grammars could not parse).
- a0200c4: The package names the repository and directory it is published from, `neralabs/rerail` at `packs/<id>`.
- 740cf08: One rule id style in every pack, before any pack is published: lowercase letters, digits and dashes, the same string as the rule's document file name and its port's id in `conformance.json`. JavaScript's `eslint:<rule>` and `unicorn:<rule>` ids become `eslint-<rule>` and `unicorn-<rule>`, with their documents renamed to match; TypeScript's `typescript-eslint:<rule>` become `typescript-eslint-<rule>`; Python's `python-conformance:<tool>-<rule>` become `<tool>-<rule>`; React's `react:no-array-index-key` becomes `react-no-array-index-key`; Next's probe documents are named for their ids; the complexity rules become `complexity-cyclomatic-<language>`. TypeScript's `no-explicit-any` candidate is converted from the older policy format to `rerail.policy/v1` and moves to `candidates/rules/`. The JavaScript and TypeScript packs say how many of their rules start on.
