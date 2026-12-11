# Rerail testing rubric

Version `0.2.0` (`draft`). Machine-readable scoring specification
([`testing.scoring-spec.yaml`](testing.scoring-spec.yaml)) for evaluating the tests in a Rerail pull request.

This rubric pairs with [`docs/testing.md`](../testing.md) (the narrative testing guide) and
[`docs/pull-request-rubric/`](../pull-request-rubric/README.md) (the whole-PR rubric). It follows the same scoring-spec
schema (`version`, `lenses`, `criteria`, `predicates`, `judge`, `thresholds`, `reporting`) so both humans and automated
rubric scorers can evaluate a pull request's test diff consistently.

## Lenses, criteria, and scoring

5 lenses, 7 criteria, 22 pass/fail/n-a predicates (2 mechanical, 20 judged). Each criterion scores
`passes / applicable_predicates` (criteria whose predicates are all `n/a` drop out of the mean).

- **Primary metric — `proof_and_gates_score`:** Mean over applicable criteria in the blocking proof and repository-gate
  subset (`reproduction`, `repo_gates`), floored to `0.0` whenever a `bug_fix`, `feature`, or `pack` pull request has no
  test that fails on base (`reproduction.1` fails with no test proving the changed behaviour). Clears the blocking
  testing bar at `1.0`.
- **Advisory findings — `advisory_findings`:** Failed predicates under the non-blocking lenses (`layering`,
  `determinism`, `restraint`, and `review_conduct`), reported as an actionable list with file/line citations and
  in-place remedies rather than folded into `proof_and_gates_score`.
- **Diagnostic outputs — `composite`, `failed_predicates`, `mechanical_pass_rate`:** `composite` reports the mean across
  all applicable criteria in all 5 lenses (with the same `0.0` floor when `reproduction.1` fails on an untested change);
  `failed_predicates` lists every failed predicate across all lenses; `mechanical_pass_rate` tracks the two mechanical
  gates (`repo_gates.2`, `repo_gates.4`) alone.

| Lens | Criterion | Predicates | Role | Focus |
| --- | --- | --- | --- | --- |
| **Effectiveness** (`effectiveness`) | `reproduction` | `reproduction.1`–`reproduction.3` | Blocking (`proof_and_gates_score`) | Every changed behaviour fails on base, added/modified cases prove real product code (claimed regression cases fail on base), refactors pass before & after |
| **Layering** (`layering`) | `layer` | `layer.1`–`layer.3` | Advisory | Lowest layer (`test/` or `native/` before `integration/` or `e2e/`), direct calls over heavy subprocess/tree-copy/DB setup, right suite placement |
| **Determinism** (`determinism`) | `clocks` | `clocks.1`–`clocks.3` | Advisory | Deterministic fake timers (scoped `toFake` across OS/native seams), at most one real-deadline case per behaviour, event-driven `vi.waitFor`, no blind sleeps |
| **Restraint** (`restraint`) | `conciseness` | `conciseness.1`–`conciseness.4` | Advisory | Uniform `it.each` tables without duplicate coverage, helper reuse and narrowly scoped mocks, proportional scaffolding, no tests of ad-hoc fakes, tests scoped to changed code |
| **Restraint** (`restraint`) | `contracts` | `contracts.1`–`contracts.3` | Advisory | Observable contracts and deterministic resource-cost guards, exact assertions on fixed Rerail outputs with no unexplained assertion loosening |
| **Invariants** (`invariants`) | `repo_gates` | `repo_gates.1`–`repo_gates.4` | Blocking (`proof_and_gates_score`) | Rust engine tests, `lint-config` 100% coverage (`Unit tests (1/<N>)`), platform checks & non-CI platform verification (Windows & macOS), `removeFolder` & `check:boundaries` (`Lint and type-check`) |
| **Invariants** (`invariants`) | `review_conduct` | `review_conduct.1`–`review_conduct.2` | Advisory | Close real coverage gaps concisely in the same PR; decline nits & already-covered test follow-ups in one line |

## Severity and remedy policy

- **Never recommend splitting tests for changed behaviour into a follow-up pull request.** Over-built or wrong-layer
  tests are simplified, collapsed, or moved down a layer in the same PR; real coverage gaps are closed concisely in the
  same PR. Tests covering unrelated code that the PR did not change are removed from the PR (leaving separate work for
  its own PR).
- **Keep style and restraint critiques non-blocking.** What blocks a merge is set by [`REVIEW.md`](../../REVIEW.md);
  this rubric is an offline scoring spec where `reproduction` and `repo_gates` drive `proof_and_gates_score`, and
  findings under `layering`, `determinism`, `restraint`, and `review_conduct` are non-blocking follow-ups or nits.
- **Do not penalise transparency.** An author's honest disclosure of known test limits in the pull request description
  is not in itself a predicate failure; fail a predicate only when the diff itself breaches what that predicate requires.

## Changes in `0.2.0`

Grounded in the empirical evaluation of `0.1.0` on `#1553` across four maintainer-reviewed commits (`#1524` at first
review and approval, `#1527`, and `#1491`):

- **Fixed scoring inversion on untested changes:** Switched `primary_metric` from unweighted `composite` (where an
  untested bug fix scored `0.875`, above all six runs on sent-back PRs) to `proof_and_gates_score` (`reproduction` +
  `repo_gates` with a `0.0` floor when `reproduction.1` fails with no test), moved non-blocking lenses to
  `advisory_findings`, applied the same `0.0` floor to `composite`, and marked test-diff-only predicates
  (`reproduction.2`, `layer`/`layer.1`, `contracts`/`contracts.1`) `na_allowed` when a diff touches no tests.
- **Raised recall on diff-visible review findings:** Added `conciseness.4` (test scope limited to changed code) and
  `contracts.3` (exact assertions on fixed Rerail outputs and no unexplained loosening of existing assertions);
  tightened `reproduction.1` (every changed behaviour, not just one test), `reproduction.2` (added or modified cases,
  base-passing regression claims fail, clean in-process stubs pass without a real-seam proof), `layer.1`
  (non-exhaustive examples including subprocesses, copied trees or Node binaries, and DB fixtures for pure logic),
  `clocks.1` (at most one real-deadline case per behaviour; untimed immediate retries excluded), `conciseness.1`
  (duplicate coverage omitted), `conciseness.2` (helper reuse, file-wide `vi.mock` scope, and headers only on
  substantial simulation models), and `repo_gates.3` (non-CI platform claims such as macOS, plus clarifying test-only
  `process.platform` guards, unchanged `win32` branches, and `RERAIL_HOME`).
- **Settled mechanical gates, pre-review `n/a`, and disclosed limits:** Named the exact GitHub check runs deciding
  `repo_gates.2` (`Unit tests (1/<N>)`, step `Lint config coverage gate`) and `repo_gates.4` (`Lint and type-check`),
  clarified pre-review `n/a` for `review_conduct.*` and when `tests` kind applies, added removing unrelated tests as a
  remedy in the judge prompt, and added the rule that disclosed test limits are not in themselves a failure.
