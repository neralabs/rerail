# Rerail testing rubric

Version `0.1.0` (`draft`). Machine-readable scoring specification
([`testing.scoring-spec.yaml`](testing.scoring-spec.yaml)) for evaluating the tests in a Rerail pull request.

This rubric pairs with [`docs/testing.md`](../testing.md) (the narrative testing guide) and
[`docs/pull-request-rubric/`](../pull-request-rubric/README.md) (the whole-PR rubric). It follows the same scoring-spec
schema (`version`, `lenses`, `criteria`, `predicates`, `judge`, `thresholds`, `reporting`) so both humans and automated
rubric scorers can evaluate a pull request's test diff consistently.

## Lenses and criteria

5 lenses, 7 criteria, 20 pass/fail/n-a predicates (2 mechanical, 18 judged). A criterion scores
`passes / applicable_predicates`; the headline `composite` score is the mean across applicable criteria (`1.0` = every
applicable predicate passes).

| Lens | Criterion | Predicates | Focus |
| --- | --- | --- | --- |
| **Effectiveness** (`effectiveness`) | `reproduction` | `reproduction.1`–`reproduction.3` | Fails without the fix, proves real product code, refactors pass before & after |
| **Layering** (`layering`) | `layer` | `layer.1`–`layer.3` | Lowest layer (`test/` or `native/` before `integration/` or `e2e/`), right suite placement |
| **Determinism** (`determinism`) | `clocks` | `clocks.1`–`clocks.3` | Deterministic fake timers (scoped `toFake` across OS/native seams), event-driven `vi.waitFor`, no blind sleeps |
| **Restraint** (`restraint`) | `conciseness` | `conciseness.1`–`conciseness.3` | Uniform `it.each` tables, helper reuse, failure-mode-proportional scaffolding, no tests of ad-hoc fakes |
| **Restraint** (`restraint`) | `contracts` | `contracts.1`–`contracts.2` | Observable contracts and deterministic resource-cost guards over arbitrary structural ceilings or timing ratios |
| **Invariants** (`invariants`) | `repo_gates` | `repo_gates.1`–`repo_gates.4` | Rust engine tests, `lint-config` 100% coverage, Windows branch-revert tests, `removeFolder` & `check:boundaries` |
| **Invariants** (`invariants`) | `review_conduct` | `review_conduct.1`–`review_conduct.2` | Close real coverage gaps concisely in the same PR; decline nits & already-covered test follow-ups in one line |

## Severity and remedy policy

- **Never recommend splitting tests into a follow-up pull request.** Over-built or wrong-layer tests are simplified,
  collapsed, or moved down a layer in the same PR; real coverage gaps are closed concisely in the same PR.
- **Keep style and restraint critiques non-blocking.** What blocks a merge is set by [`REVIEW.md`](../../REVIEW.md);
  this rubric is an offline scoring spec, and findings under the layering, determinism, and restraint lenses are
  non-blocking follow-ups or nits.
