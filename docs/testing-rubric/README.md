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
  subset (`reproduction`, `repo_gates`), floored to `0.0` whenever `reproduction` scores `0.0` on a `bug_fix`,
  `feature`, or `pack` pull request (`reproduction.1` fails and `reproduction.2` is `n/a` or fails). Clears the
  blocking testing bar at `1.0`.
- **Advisory findings — `advisory_findings`:** Failed predicates under the advisory criteria (`layer`, `clocks`,
  `conciseness`, `contracts`, and `review_conduct` — i.e., the `layering`, `determinism`, and `restraint` lenses plus
  the `review_conduct` criterion in `invariants`), reported as an actionable list with file/line citations and
  in-place remedies rather than folded into `proof_and_gates_score`.
- **Diagnostic outputs — `composite`, `failed_predicates`, `mechanical_pass_rate`:** `composite` reports the mean across
  all applicable criteria in all 5 lenses (with the same `0.0` floor when `reproduction` scores `0.0` on a `bug_fix`,
  `feature`, or `pack`); `failed_predicates` lists every failed predicate across all lenses; `mechanical_pass_rate`
  tracks the two mechanical gates (`repo_gates.2`, `repo_gates.4`) alone.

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
  findings under the advisory criteria (`layer`, `clocks`, `conciseness`, `contracts`, `review_conduct`) are
  non-blocking follow-ups or nits.
- **Do not penalise transparency.** An author's honest disclosure of known test limits in the pull request description
  is not in itself a predicate failure; fail a predicate only when the diff itself breaches what that predicate requires.

## Changes in `0.2.0`

Following the empirical evaluation of `0.1.0` on `#1553`, version `0.2.0` moves the primary metric to
`proof_and_gates_score` with advisory criteria reported separately under `advisory_findings`, adds `conciseness.4`
(test scope) and `contracts.3` (exact assertions), tightens predicate and mechanical-gate wording, and adds the
disclosed-limits rule. See the `changelog` entry in [`testing.scoring-spec.yaml`](testing.scoring-spec.yaml) for the
complete predicate-by-predicate record.
