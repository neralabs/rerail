# @neralabs/rerail-pack-php

Every notable change to this rule pack, latest first. Each release says how many rules the pack ships, then lists its changes, rule by rule, under Added, Changed, Deprecated, Removed, Fixed and Security, as in [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/); releases from before the pack's notes took that format list them without those headings. There are two differences: a heading reads `## <version> (<date>)` rather than `## [<version>] - <date>`, and changes waiting for the next release are [changesets](../../.changeset/README.md), so there is no `## Unreleased`.

Versions are numbered as in [Semantic Versioning](https://semver.org/spec/v2.0.0.html), which promises nothing about compatibility below 1.0.0. Below 1.0.0 a version's minor follows the Rerail line it needs (0.2.x needs Rerail 0.2 or newer), and a patch can add, change or remove rules, so read the notes before you update.

## 0.3.2 (2026-12-17)

15 rules, 5 of them on by default.

### Changed

- Every rule in the pack now gives its risk, layer and severity, so the dashboard's Risk filter and search find its rules by what they guard against.

## 0.3.1 (2026-12-16)

15 rules, 5 of them on by default.

### Changed

- The pack now says which languages it is for, which the dashboard's Add rule packs files it under, and each of its rules carries tags the dashboard's search and Tag filter find it by. The pack needs Rerail 0.3.1 or newer.

## 0.3.0 (2026-12-15)

15 rules, 5 of them on by default.

### Changed

- Updated rules for Rerail 0.3.0's declared cross-file placement, typed document and place columns, and explicit guest relations; this release requires Rerail 0.3.0 or newer.

## 0.2.0 (2026-12-02)

15 rules, 5 of them on by default.

### Changed

- Requires Rerail 0.2.3 or newer: the rules are now written in `.rerail`, Rerail's rule language, in place of JSON rule documents. Each is checked against its JSON rule, with the same findings apart from the differences the pack records with evidence, and its options and linter suppression comments.

## 0.1.8 (2026-11-20)

15 rules, 5 of them on by default.

### Changed

- `phpcs-generic-php-backtick-operator` runs again with Rerail 0.2.1, which skips the previous version's: it now matches the backtick shell command as a whole instead of its closing backtick. It reports the same commands.

## 0.1.7 (2026-11-17)

15 rules, 5 of them on by default.

### Changed

- The pack now fits every Rerail from 0.1.0 on, not only 0.1.x, so updating Rerail past 0.1.x no longer leaves it out. Its rules are unchanged.
- The pack's summary line and its README now name the tool versions it matches.

## 0.1.6 (2026-11-06)

15 rules, 5 of them on by default.

### Changed

- The pack's npm page lists keywords: Rerail, its language and the tools it ports, so a search on npm finds it. Its rules are unchanged.

## 0.1.5 (2026-11-04)

15 rules, 5 of them on by default.

- 8 new rules: `phpstan-argument-sprintf` and `phpstan-array-duplicate-key` start in Steer; `phpcs-generic-php-deprecated-functions`, `phpcs-generic-php-forbidden-functions`, `phpcs-generic-php-no-silenced-errors`, `phpcs-squiz-php-disallow-size-functions-in-loops`, `phpstan-if-always-false` and `phpstan-random-int-parameters` start off.
- `phpcs-generic-code-analysis-empty-statement` honours a `phpcs:ignore` or `phpcs:disable` comment naming one of the sniff's message codes, such as `Generic.CodeAnalysis.EmptyStatement.DetectedIf`, as PHP_CodeSniffer does. Before, only the bare sniff code `Generic.CodeAnalysis.EmptyStatement` silenced it.

## 0.1.4

### Patch Changes

- 7392aea: README and licence notes: the pack's test data now lives outside the package; no rule changes.
- c8d1afb: PHP pack: set-up no longer recommends the pack for a repository whose only PHP is tests (`test/`, `tests/`, `Test/`, `Tests/`, `spec/`, `*Test.php`, `*TestCase.php`), scripts and tooling (`scripts/`, `script/`, `bin/`, `tools/`, `ci/`, `.github/`), configuration (`config/`, `*.config.php`, dot-prefixed `.php` files such as `.php-cs-fixer.dist.php`, `rector.php`, `ecs.php`) or documentation (`docs/`, `doc/`), the way the Python and JavaScript packs already leave those out. Blade templates stay excluded. The reason set-up shows reads "PHP source files" instead of "*.php files". Installed packs are unaffected: the rules still run on every `.php` file.
- 211e8b5: PHP pack: PHP_CodeSniffer, PHPStan and Psalm are gated by the port readiness gates, and the seven ports that pass every gate and the pack's conformance check ship: `phpcs-generic-php-lower-case-constant`, `phpstan-argument-sscanf` and `psalm-forbidden-code` on, `phpcs-generic-code-analysis-empty-statement`, `phpcs-generic-php-backtick-operator`, `phpcs-squiz-php-eval` and `phpstan-missing-function-return-type` off; the other 11 stay candidates. `phpcs-generic-php-backtick-operator` reports the closing backtick where it is, not after it, and `psalm-forbidden-code` reports Psalm's whole selection, not its start.
- d0dd309: README: internal ticket references removed; no rule changes.

## 0.1.3

### Patch Changes

- e06db22: PHP pack: messages whose rewrite only changed the voice are back to their original wording; in an eval with a coding agent, the original and rewritten messages steered it equally well.
- e06db22: PHP pack: every rule description now says in one plain sentence what the rule wants; the exact matching detail moved to the pack README.
- e06db22: PHP pack: every violation message now says in one sentence what to change in the flagged code, without tool names or rule codes.

## 0.1.2

### Patch Changes

- da9e12b: First release through the release workflow with npm trusted publishing. The rules are unchanged.

## 0.1.1

### Patch Changes

- a0200c4: The package names the repository and directory it is published from, `neralabs/rerail` at `packs/<id>`.
- 007bb47: `psalm-forbidden-code` no longer steers an agent to remove a var_dump() whose output is captured with ob_start() and ob_get_clean()/ob_get_contents(), or that is the fallback inside a dump() or dd() helper.
- 007869f: `phpstan-if-always-false` no longer steers an agent to delete an `if (false) { class X {} }` declaration stub (deprecation aliases Composer's class map and IDEs read, as Symfony and monolog ship), which broke Symfony before.
- 4d3fc12: `phpcs-generic-php-no-silenced-errors` no longer steers an agent to remove the @ from a race-safe `!@mkdir($dir) && !is_dir($dir)` (or the same re-check after `@rmdir`/`@unlink`) or from `@trigger_error(..., E_USER_DEPRECATED)`, and its message now names the alternatives to removing @.
- 2a303bf: PHP pack: ships no rules until its ports pass the V1 rule validation gates. The 18 PHP_CodeSniffer 4.0.4, PHPStan 2.2.16 and Psalm 6.19.1 ports move to `candidates/rules/`, still scored against the tool's own findings on its tests, and the pack is never recommended while it has no rules.
- fbb6104: PHP pack: 18 rules ported from PHP_CodeSniffer 4.0.4, PHPStan 2.2.16 and Psalm 6.19.1, each scored against the tool's own findings on its tests.
- a05143d: `phpcs-squiz-php-disallow-size-functions-in-loops` no longer steers an agent to hoist count(), sizeof() or strlen() out of a loop that changes the value it measures, which broke work queues, buffers and fixed-point loops.
