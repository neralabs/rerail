# AD-019: A membership of a kind or field is a relation of its members, not a rule per member

Numbered AD-012 where it was written (v16-tape-completion, e0612bbd30); renumbered at its merge, where AD-012 was
already "a probe's rows arrive in its read's order".

Status: built (2026-12-02).

## Intro

A rule's disjunction of one variable's values, `(k = "a" ; k = "b")`, is one membership test in the front
(`equals($k, set("a", "b"))`, `rr::lower`'s `test_set`). Lowering then made a membership of a kind or field a rule per
member, each comparing `$k` with one kind's atom (`Memberships`, commit 40649b6698, 2026-11-06). That was a fix of a type
error, "$k is a Kind and a Name": the test had made its strings names. The pass after it (`Lowering`) has since tested
a kind's or field's membership on atoms (`@in($k, {atoms})`), so the copies were no longer needed for the types.

The copies cost the planner and the run. Each copy was planned and run apart, so whatever did not read `$k` was done
once a member, and two disjunctions in one rule multiplied: UP034's `attempt` read 6 kinds of one node and 3 of
another, 18 joins, each a walk of every first child (about half the nodes). 84 of the Python pack's 546 rules, and 245
rule files of every pack and the library, write such a disjunction. The user (2026-12-02), of the planner, the rules
and the copies: "the planner needs to be efficient, rules should be efficient and hinted, duplicate work cut and hot
paths optimized"; of this: "do it".

## Decision

A positive membership of a kind or field variable (`@equals($k, {"a", "b"}) = 1`, `$k` a kind or field by the rule's
domains) becomes an atom of a relation of the set's members, `rr_members_<digest>($k)`:

- The relation is declared `(v: sym)` and its facts are the members, in the pass's `finish`; the facts' strings become
  kind or field atoms with every other fact's (`FactsAndSets`), by the column's domain, which the rule's use gives.
- Its name is a digest of its members (FNV-1a over them in order), so a set written in several rules is one relation.
- The rule stays one rule. The planner starts from the members where that is cheapest (a scan of a few rows, then a
  lookup by `$k` of the atom reading it: what each copy's `$k = <atom>` gave) or tests `$k` against them later (a
  membership probe). Nothing new in any executor: a relation of facts is what SQL, the native engine, the join classes
  and the device already read.
- A membership that must not hold stays a comparison per member (`$k != "a"`), in the one rule, as before.
- A set with a member that is not a plain string (none in the packs) keeps the rule per member.

`RERAIL_MEMBERSHIPS=one` (a measurement aid) skips the pass: the membership is one `@in` test, with no relation to
start from.

This is lowering, not a rewrite of a rule's shape for a cheaper primitive: a disjunction is lowered one way or
another, and this replaces the way it was lowered.

## Measured

The Python pack (537 policies, posthog's corpus), 17p, a cold run each, this Mac under load (20 to 110), in two
A/Bs: the rule per member against one `@in` test, then this lowering against one `@in` test (the second's three
pairs, at loads of 20 to 50):

| lowering | profiled: user s, instr | plain: user s, instr |
|---|---|---|
| a rule per member (before) | 96.4, 1,177 G | 83.1, 1,022 G |
| one `@in` test (`RERAIL_MEMBERSHIPS=one`) | 79.4, 1,137 G; 97.3, 1,147 G | 84.8, 985 G; 90.7, 986 G; 85.6, 990 G |
| a relation of the members (this) | 89.6, 1,138 G | 90.5, 987 G; 84.9, 988 G |

The instructions fall 3.4% from the rule per member, the same with the relation as with the plain test: over the
pack, the copies' repeated work was what cost, and the starts from a set's members (which the plain test does not
have) save what the copies' constants saved. User CPU moves with the load by more than that (a first profiled run
of this lowering, at a load of 65, took 1,203 G and 124 s). Every run's outputs are the same bytes (`outputs.rro`,
digest 2ee19ada464e). UP034's rule as it was written
(disjunctions) over 5 PostHog files and its own cases: one `attempt` join, planned from the 3 inner kinds' members, then
the nodes of each (426), then their parents; the same outputs as the rule per member.

## Checked

- `plan::lower::tests::a_kind_membership_compares_kind_atoms` (its assertion moved: one rule, its `$k` read by a
  relation whose facts are the two kinds' atoms; negated, a comparison with each) and the module's other tests.
- `plan::corpus::base_tests::a_kind_disjunction_compares_kinds` (W's call and attribute nodes; negated, W's
  identifiers under neither).

## Open

None.
