# Rerail rule pack: Rerail repository, candidates

The rule documents in `rules/` here were drafted for the pack and not approved, so they don't ship. This file is not
published; the pack's [README](../README.md) covers the rules it ships, and [HISTORY.md](../HISTORY.md) the study
behind every rule that was considered.

## Candidates

| Rule | Why it waits |
|---|---|
| `rerail-cli-entry-no-decisions` | It catches none of its six recorded breaks, which were all written inline, and about half its matches are code it should leave alone |
| `rerail-tape-parse-once` | The compiler enforces it better: route `encode_tape` (`native/src/code_rule_dsl/workspace/evaluate.rs`) through `TapeImage::parse` and make the encoders private |
| `rerail-test-no-duplicate-blocks` | Uses `clone_line` and `@window_key` from #1552 (not yet on `main`); catches exact Type-1 copies today and will expand to Type-2 copies once the 0.3.0 / 0.4.0 engine lands |
| `rerail-test-no-hand-rolled-log-dedup` | Strong precision on `main` (17/18 real), but graded `heavy` on memory (`size^1.58`) and missed `#1327`'s multi-field `runtime.ts` dedup; re-evaluate on 0.3.0 / 0.4.0 |
| `rerail-test-no-duplicate-guard-skeletons` | Needs name- and literal-insensitive Type-2 AST clone primitives in 0.3.0 / 0.4.0; current draft falls back to a narrow `report*Failure` matcher |
| `rerail-test-collapse-sibling-tests` | Needs Type-2 / gap-tolerant Type-3 AST clone primitives in 0.3.0 / 0.4.0 to compare near-identical sibling `it(...)` bodies without noisy string joins |
| `rerail-test-no-duplicate-test-setup` | Needs Type-2 / Type-3 clone primitives in 0.3.0 / 0.4.0; exact `@tree_digest` plus ad-hoc token joins produce too many misfires on lightly edited setup blocks |

## Rule details

What each rule matches beyond its one-line description: exact matching and edge cases.

### `rerail-cli-entry-no-decisions`

A code rule in Log over `scripts/release/**`, `scripts/host/**` and `src/cli/**` (TypeScript and JavaScript, tests and
declaration files left out). It fires when a script whose top level does work when imported gains a branching function
that runs no command and writes no output, and does not export it: such a function belongs in a module beside the
script, where tests can import it (`scripts/release/packs.mjs`, `core-paths.mjs`). The six recorded breaks
([HISTORY.md](../HISTORY.md#rerail-cli-entry-no-decisions-a-script-that-runs-on-import-holds-no-decision-logic-not-approved))
were written inline in the script body rather than as a separate function, so this shape misses them.

### `rerail-tape-parse-once`

A code rule in Log over `native/src/**/*.rs`, leaving out `code_rule_dsl/tape.rs`, `code_rule_dsl/tape/`,
`code_rule_dsl/blade/forte/` and test modules. It flags calls to `TapeImage::encode`, `encode_blade` and
`encode_template`, and a second parse-then-encode of the same file, outside `TapeImage::parse`. Today it matches the
copy in `workspace/evaluate.rs`; #48 and #132 each had to edit both copies.

### `rerail-test-no-duplicate-blocks`

A `.rerail` code rule over `src/**` (excluding declarations, generated files, fixtures, and tests) that flags runs of
10 or more counted implementation lines duplicated within a file or across files using `clone_line` and `@window_key`.
Scored 17/17 real (0 misfires) at cheap linear cost against the #1552 engine; held in `candidates/` until `clone_line`
and 0.3.0 / 0.4.0 clone primitives land on `main`.

### `rerail-test-no-hand-rolled-log-dedup`

A `.rerail` code rule over `src/**` (excluding `src/engine/storage/stored-list.ts`, declarations, and tests) that flags
bespoke per-module or per-instance state built solely to suppress repeated error logs when `nameOnce` or a plain log
line suffices, while exempting teardown guards and genuine circuit breakers (`#outage`). Held in `candidates/` to
eliminate super-linear memory growth (`size^1.58`) and expand recall on 0.3.0 / 0.4.0.

### `rerail-test-no-duplicate-guard-skeletons`

A `.rerail` code rule over `src/**` intended to flag small functions or error-guard blocks copy-pasted across files
with only renamed identifiers or log strings (such as the three `report*Failure` guards on `main`). Held in
`candidates/` until 0.3.0 / 0.4.0 provides name- and literal-insensitive Type-2 AST clone matching.

### `rerail-test-collapse-sibling-tests`

A `.rerail` code rule over `test/**` and `integration/**` intended to flag three or more sibling test cases in the same
suite sharing the same body structure and differing only in inputs or expected values so they collapse into `it.each`.
Held in `candidates/` until 0.3.0 / 0.4.0 provides Type-2 / gap-tolerant Type-3 clone primitives.

### `rerail-test-no-duplicate-test-setup`

A `.rerail` code rule over `test/**` and `integration/**` intended to flag repeated multi-line fixture, daemon,
environment, or mock setup blocks across test files or within a suite. Held in `candidates/` until 0.3.0 / 0.4.0
provides Type-2 / Type-3 clone primitives that handle lightly edited setup blocks cleanly.
