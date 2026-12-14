# AD-026: join shape hints are K-form, and they narrow the planner's search

Status: built (2026-12-04) on the CPU's twins and the CPU's vector device. P8 of the *Priced Chain Orders* page
(PZ5NZ9G72mFKWy7RzNRh2w), its open point "rule hints".

## The problem

Decision 0137 gave the rule language a hint, written after a rule: `.shape B after A` (a literal of `B` is joined
only once a literal of `A` is) or `.shape B bound x, y` (only once `x` and `y` are bound). It narrows the planner's
search where statistics mislead it. The delta engine's program form (the K-form, decision 0736) did not carry it,
so a hint written in a program was refused by the K0 pass ("a statement that is no clause") and could never reach
`plan_order`.

## The decision

- **A ninth K-form relation.** `k_shape(m, head, lit, wait, name, s)`: in module `m`, the rules of relation `head`
  hold an atom of `lit` back until `wait` (the symbol `after` or `bound`) is met for `name` (a relation or a
  variable). A row a name: `bound y, z` is two rows, both to be met. `s` is the setting's node, a local id column
  (`kform::ID_COLS`). Its trace is partitioned by module and sorted by its columns, so a line's hints are one probe by
  `(m, head)`.
- **The K0 pass reads it** (`k0::statement`, the UKL's `k0_shape`). A setting whose name is `shape` is a hint. Its
  rule is the clause above it, past the hints between: the twin walks the statements before it, the UKL walks back
  along the statements' list in control. Two refusals join `WHY`: a hint above every rule, and one that is neither
  `B after A` (one name) nor `B bound x, …` (a name or more). Any other setting is refused as before.
- **Names.** `shape`, `after` and `bound` join `chains::CHAIN_NAMES` (interned with the language, before the step
  kinds), so the K0 pass finds them as it finds `atom`, `not` and `cmp` (its control holds six symbols now), and the
  planner reads `after` and `bound` from the chain block's names.
- **The single-file wave's ports stay eight.** No rule derives `k_shape`: `wave::single_file` binds the relations a
  rule can derive (`chains::KFORM`, the first eight) and leaves `k_shape`'s runs to the K0 pass.
- **The planner honours it** (`Line::admitted`, the UKL's `po_admitted`). A step that joins is admitted once each
  hint on its relation is met: for `after A`, a literal of `A` placed; for `bound x`, `x` bound. Key order's walk,
  greedy's, a given order's walk, the tests' closure and the search's transitions all take only admitted steps.
  - The term's change is placed at the walk's start, so the side that changed is never held back (0137's driver).
  - A wait no other step of the line can meet (no other atom of `A`, no other atom binding `x`) is not this line's: a
    hint is its head's, and one rule of the head may lack what another has.
  - Hints that wait on each other leave no step admitted: the walk and the search then take every step, planned
    without the hints (0137's "unsatisfiable").
  - The first lowering, before any plan, is key order as written, as before.
- **Slots.** `chains`, `plan_order` and `plan_lines` take `k_shape`'s head after `k_order`'s; `k0_pass` writes its
  runs after `k_order`'s. Their slot constants follow the twins (`layout.h`, generated).

## What `bootstrap-l0.rerail` does not do

The rules of l0 read a K0 tape into the same rows as the K0 pass (P2 reads P2). They do not read hints: "the clause
above, past the hints between" needs the statement before another, which rules without arithmetic cannot say. l0 has
no hint, so the self-reading check is unchanged. A hint in a bootstrap file would be read by the pass alone.

## Tests

- `tests::k0_pass_reads_join_shape_hints`: two hints after one rule and one after another, their rows by hand, each
  hint its node; the refusals (a hint above every rule, `near`, `after` of two names, `bound` of none, another
  setting).
- `ukl::tests::a_join_shape_hint_binds_the_search`: P3's rule, whose `a` term is cheaper with `c` before `b`.
  Unhinted, `a, c, b`; with `.shape c bound y` or `.shape c after b`, `a, b, c`; with `b` and `c` each after the
  other, `a, c, b` (planned without). Never above key order.
- `ladder::tests::p8_a_join_shape_hint_is_carried_to_the_plan`: `q(x, y) :- g(x), e(x, y), f(x, _).` with
  `.shape f bound y`, its states by hand, every checker (`check::hint_case`). The ladder's rules carry their hints
  (`spec::Rule::shapes`), written after the rule; the oracle reads none.
- `p8_a_join_shape_hint_holds_on_the_device_or_mixed` (delta_device): the same case on the device's runner and a mixed
  one.
- C9: `k0_pass` over hints (one after another, hints across the scan's rounds in the large case) and a refused hint;
  `plan_order` over the hinted rule (`plan_hinted_case`). UKL against twin.
- Green on the CPU's twins: the engine library's suite, all but R9's closure (seed 2, k 20.65, as before: P9's).
- Green on the CPU's vector device: C9, every order, R1 to R4, the whole ladder, P7's and P8's cases.

## Found on the way

`op::tests::params_give_ukl_their_layout` expected `MergeP` without the `sym` P5 gave it (03e16cfe08). Its expected text
now has the field.
