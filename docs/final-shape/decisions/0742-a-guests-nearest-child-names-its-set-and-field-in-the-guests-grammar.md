# 0742: A guest's nearest child names its set and field in the guest's grammar; a fused chunk counts its reads

Status: decided (2026-11-29), by the user: "do all of these" (fix the two failing tests,
`node_reads_that_bind_in_batches_give_each_rows_rows` and `the_vue_packs_template_policies_find_their_examples`).
Built. Amends the guest hiding pass (`hide.rs`) and the pack linker's renames (`link.rs`); keeps 0706 E1's count.

## What was there

1. **`nearest(n, a, S, c)` and `nearest_in_field(n, a, S, f)` over a guest's node kept the run language's set.** The
   near-child relation (`rr_near_child_<set>`, `within::NearestChild`) was copied for no guest, as `inside` and `has`
   are (`rr_in_<grammar>_<set>`). Its set held the host's kinds, and its field atom (`field_atom(tag, code)`) the
   host's field. So no guest node matched: a Vue slot's parameters (`{ a, b }`) were declared by no `decl_site`
   ("param", tsx/names.rerail), and the Vue packs' template policies missed their examples.
2. **The pack linker renamed the axes' relation names to the merged kind sets (`ks<n>`), but not the near-child's.**
   Once two Vue policies ran together, `rr_near_child_<set>` named a set the merge had not kept, with no kinds.
3. **A fused row program's chunk read nodes without counting them.** `ask_view_chunk` read its rows with
   `read_many_at` and never called `kinds::count_for_tests`, so the test's count of the rows each read bound came out
   short of the rows the batches gave.

## The decision

1. **The hiding pass copies the near-child relation for a guest** as it copies `inside` and `has`:
   `rr_near_child_rr_in_<grammar>_<set>`, its kinds qualified in the guest's grammar. Where its field is a plain
   string, the field is qualified too (`"<grammar>:<field>"`, `Edit::RelStr`). The writer carries each string
   argument the rounds changed into the rule it writes.
2. **The linker renames `rr_near_child_<set>` to the merged set**, as it renames `rr_inside_` and `rr_has_`.
3. **A fused chunk counts the rows its read keeps** (the live bits after `read_many_at`), as `run_batch` does.

## Tests

`node_reads_that_bind_in_batches_give_each_rows_rows` and `the_vue_packs_template_policies_find_their_examples`
pass. The library tests of tests-corpus, tests-logic, setfix, corpus-prep and rr-root pass (717/717). In tests-rr
288 of 289 pass. The one that does not, `aggregate_demand_keeps_the_candidates_a_whole_stratification_keeps`,
times out at 240 s, as it already did at 3ed2f8af6f, before this change.
