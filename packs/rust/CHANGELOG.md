# @neralabs/rerail-pack-rust

Every notable change to this rule pack, latest first. Each release says how many rules the pack ships, then lists its changes, rule by rule, under Added, Changed, Deprecated, Removed, Fixed and Security, as in [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/); releases from before the pack's notes took that format list them without those headings. There are two differences: a heading reads `## <version> (<date>)` rather than `## [<version>] - <date>`, and changes waiting for the next release are [changesets](../../.changeset/README.md), so there is no `## Unreleased`.

Versions are numbered as in [Semantic Versioning](https://semver.org/spec/v2.0.0.html), which promises nothing about compatibility below 1.0.0. Below 1.0.0 a version's minor follows the Rerail line it needs (0.2.x needs Rerail 0.2 or newer), and a patch can add, change or remove rules, so read the notes before you update.

## 0.3.3 (2026-12-18)

33 rules, 16 of them on by default.

### Changed

- `clippy-inconsistent-digit-grouping-no-fractions` now starts off (was in Steer).
- Turned `clippy-inconsistent-digit-grouping-no-fractions` off by default so it does not duplicate `clippy-inconsistent-digit-grouping` out of the box.

### Fixed

- `clippy-redundant-at-rest-pattern` no longer reports slice patterns that include a `_` wildcard beside the rest binding, such as `[_, rest @ ..]` or `[rest @ .., _]`.
- `clippy-unneeded-wildcard-pattern` now scopes struct-field traversal to struct patterns with both a rest pattern and a wildcard field, avoiding full-file sibling scans on large Rust codebases.

## 0.3.2 (2026-12-17)

33 rules, 17 of them on by default.

### Changed

- Every rule in the pack now gives its risk, layer and severity, so the dashboard's Risk filter and search find its rules by what they guard against.

## 0.3.1 (2026-12-16)

33 rules, 17 of them on by default.

### Changed

- The pack now says which languages it is for, which the dashboard's Add rule packs files it under, and each of its rules carries tags the dashboard's search and Tag filter find it by. The pack needs Rerail 0.3.1 or newer.

## 0.3.0 (2026-12-15)

33 rules, 17 of them on by default.

### Changed

- Updated rules for Rerail 0.3.0's declared cross-file placement, typed document and place columns, and explicit guest relations; this release requires Rerail 0.3.0 or newer.

## 0.2.0 (2026-12-02)

33 rules, 17 of them on by default.

### Changed

- Requires Rerail 0.2.3 or newer: the rules are now written in `.rerail`, Rerail's rule language, in place of JSON rule documents. Each is checked against its JSON rule, with the same findings apart from the differences the pack records with evidence, and its options and linter suppression comments.

## 0.1.7 (2026-11-17)

33 rules, 17 of them on by default.

### Changed

- The pack now fits every Rerail from 0.1.0 on, not only 0.1.x, so updating Rerail past 0.1.x no longer leaves it out. Its rules are unchanged.
- The pack's summary line and its README now name the tool versions it matches.

## 0.1.6 (2026-11-06)

33 rules, 17 of them on by default.

### Changed

- The pack's npm page lists keywords: Rerail, its language and the tools it ports, so a search on npm finds it. Its rules are unchanged.

## 0.1.5 (2026-11-04)

33 rules, 17 of them on by default.

- 15 new rules from Clippy: 4 start in Steer and 11 off.

## 0.1.4

### Patch Changes

- 7392aea: README and licence notes: the pack's test data now lives outside the package; no rule changes.
- 115b81b: Rust pack: eighteen Clippy 0.1.99 lints pass every port readiness gate and ship. On: `builtin_type_shadow`, `inconsistent_digit_grouping`, `int_plus_one`, `mixed_case_hex_literals`, `needless_arbitrary_self_type`, `needless_else`, `octal_escapes`, `precedence`, `redundant_at_rest_pattern`, `single_component_path_imports`, `unneeded_wildcard_pattern`, `unusual_byte_groupings` and `zero_prefixed_literal`. Off, as Clippy's default lint levels leave them (pedantic or restriction): `large_digit_groups`, `many_single_char_names`, `needless_raw_string_hashes`, `partial_pub_fields` and `precedence_bits`. 16 ports remain candidates.

## 0.1.3

### Patch Changes

- e06db22: Rust pack: every rule description now says in one plain sentence what the rule wants; the exact matching detail moved to the pack README.
- e06db22: Rust pack: every violation message now says in one sentence what to change in the flagged code, without tool names or rule codes.

## 0.1.2

### Patch Changes

- da9e12b: First release through the release workflow with npm trusted publishing. The rules are unchanged.

## 0.1.1

### Patch Changes

- b1952f2: Rust pack: ships no rules yet. Its 34 Clippy 0.1.99 ports are candidates until they pass the V1 rule validation gates, scored against Clippy's own findings on its UI tests and on pinned ripgrep and tokio checkouts with every disagreement declared with its evidence, and the pack is never recommended while it has no rules. Each rule's id is `clippy-<lint>` (a configuration variant adds its setting, as `clippy-unreadable-literal-no-fractions`), the same string as its document's file name and its port's id in `conformance.json`; the package names the repository and directory it is published from, `neralabs/rerail` at `packs/rust`.
