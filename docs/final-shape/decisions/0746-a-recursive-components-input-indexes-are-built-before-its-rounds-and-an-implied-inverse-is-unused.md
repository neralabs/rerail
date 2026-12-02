# 0746: A recursive component's input indexes are built before its rounds, and a concatenation's inverse that holds is unused

Status: decided (2026-11-29), by the user: "Profile flow0 on the Spark … Each of those has a different fix" and "Then
the rest of the chain. rf_super_method (0.85 s) and reach_edges (0.42 s), the same way: sample first, then cut what
the samples show". Built.

## How it was measured

`perf` is installed on the DGX Sparks, but their kernels refuse unprivileged events (`kernel.perf_event_paranoid` 4),
and raising it needs root. The join program's own profile (`RERAIL_STAGE_PROF`) measured instead: its
cycles column on Linux is now nanoseconds of the CPU's timer (`CNTVCT_EL0` on arm64, the TSC on x86-64), where it was
0 (`stage_prof::counts`). The strata the CPU walker runs it does not see: their profile spans and plans' step counts
did.

## What was there

The cross part's critical chain, `rf_super_method` → `rf_target` → `reach_edges` → `flow0`, on a DGX Spark (the
data layer's rules over the corpus, profiled):

1. **`flow0` rebuilt its inputs' indexes every round.** Its 29 rounds made 807 ms of join-program work. 36% of it
   was index building (`ix_mark`, `ix_key`, `ix_offs`): 13.4 M rows indexed. Its inputs are 0.95 M rows
   (`reach_edges` by its first column 678 k, `declarations` 159 k, `dead_traits` 80 k, `decl_class` 37 k). The
   delta rules' stages built their inputs' indexes in the rounds' own phases, and a round's end jumps back to the
   first of those (`round_end`): each pass of template 0 built them again, 14 times.
2. **`rf_method`, `rf_super_method` and `reach_edges` ran on the CPU walker**, refused by the device as "a cat's text
   read by str_between has no device form". `q = @concat(b, ".", f)` gets its inverses `b = @str_between(q, "",
   "." ++ f)` and `f = @str_between(q, b ++ ".", "")` (`simplify::ConcatInverses`, so a plan that reaches `q` first
   binds the parts from it). A plan that binds `b` and `f` first makes `q`, and the inverses are tests that hold of
   every row. They read `q` as a whole text, which the device does not, and on the CPU each row paid for them and
   for the two concatenations they read: about a quarter of its time a row.

## The decision

1. **A recursive component's delta rules' input indexes are built before its rounds' first phase**
   (`inputs_first`): where `index_stages` would build them ahead (read in place, by their key columns), into the
   program's batch before `next_phase`. The templates' stages find them built in the batch.
2. **A concatenation's inverse whose part is bound, tested where a concatenation of its parts made the text, is
   unused** (`implied_inverses`, `Step::Unused` with its proof, beside `last_splits`): `$x = @str_between($v, before,
   after)` where `str_concat` steps made `$v` of `before`, `$x` and `after`, the empty text left out. A
   `str_concat` whose text no step reads is unused too (`liveness::sums`). Both the CPU walk and the device lowering
   pass an unused step.

## Measured

On the DGX Spark, profiled (`stageprof.sh`, `RERAIL_PROFILE` on):

| | Before | Inputs first | And the inverses |
|---|---|---|---|
| `flow0`'s rounds, join program | 807 ms | 529 ms | 391 ms |
| Rows indexed in them | 13.4 M | 3.0 M | 0.68 M |
| `flow0`, CPU | 0.925 s | 0.647 s | 0.492 s |
| `rf_method`, CPU | 1.054 s | | 0.574 s |
| `rf_super_method`, CPU | 0.923 s | | 0.482 s |
| `reach_edges`, CPU | 0.650 s | | 0.452 s |
| The chain's end (`flow0` done) | 4.84 s | | 3.67 s |

## What is next on the chain

The three strata still run on the CPU walker, refused now for their inputs: `rf_method` and `rf_super_method` read
`fl1350001794_rf_method` and `reach_edges` reads `xd_fz662104260_module_names`, joins made per chunk whose rows are in
no block ("a relation not read in place (rows in no block)"). `flow0`'s rounds are now their probes (43%) and the
set's dedup (25%).

## Tests

`a_concatenations_inverse_of_bound_parts_is_unused`: the two inverses and their concatenations unused, the text kept;
an inverse of another part kept.

The device lowering's tests (`setfix::device`, 58 of 58) pass. The data layer's rules over the corpus on the Apple M3
Max (load 32-34): findings' rows equal to W's; the head's wall 18.6 s, CPU 49.6 s, 500 G instructions, 1782 MB peak,
against 23.0 s, 49.5 s, 499 G and 1794 MB before (load 38-41).
