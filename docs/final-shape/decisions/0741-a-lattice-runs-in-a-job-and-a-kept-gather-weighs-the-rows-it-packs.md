# 0741: A lattice runs in a job, and a kept gather weighs the rows it packs

Status: decided (2026-11-29), by the user: "address all of these" (the lattice strata on the loop's thread, the
export's string annotations, the store writer's backlog, writing the outputs, kept plans, the time before the cross
run). Built. Amends 0113 (which strata a job may take), 0124 (when an unbounded lattice runs natively) and the
kept-facts writer's gather (decision 0736's measurements).

## What was there

On the rules run over `all`, the CPU device, a DGX Spark (20 cores, Linux), measured with `tmp/refs/three/occ.sh`
(each thread's CPU and run-queue wait, the scoreboard's jobs, the strata, the kept puts, on one clock):

1. **Lattice strata ran on the loop's thread, in walk order.** `strand_reads_with` refused any stratum holding a
   lattice, so the loop reached each one only when its walk did: about 4.3 s of the cross run's critical path, the
   loop waiting on them. The cross run took 7.24–10.49 s.
2. **`native_stratum_` declined every lattice of unbounded height without a widen**, so a group's least (`first`,
   `min`) fell back to the SQL wave kernel. Unbounded height matters only where the relation reaches itself.
3. **The input view shortcut kept every row of a lattice.** `low(q, f) :- m(q, f)`, held as a view of `m`, never
   folded: the view is right only where a key column is the input's row column (`Source::row_column`).
4. **The kept-facts writer worked at the end.** A gather closed at `gather_cap()` (16 MB of the share) by the bytes
   it held, and a lent relation holds 64 bytes, so a run's 10,646 puts stayed in one gather until the wave was
   sealed. The writer then packed 3.07 s of puts serially, and the main thread waited 6.4 s for "puts written".
   Puts with a symbol column were never staged (`stages` excluded them for a forked process, which must map atoms at
   the commit), so they too were packed inside the transaction.
5. **The cross part's input digests were taken one after another** on the main thread: 0.14 s before the first
   stratum.

## The decision

1. **A lattice stratum is issued as any native stratum is** (0113): it runs in a job when its producers end. One that
   `native_stratum` declines goes back to the loop's thread, as any member does.
2. **An unbounded lattice without a widen is declined only where it is cyclic** in its stratum. A relation no rule of
   its stratum reads back is one fold of its seeds, which ends.
3. **A lattice is held as a view of its input only where one of its key columns is the input's row column**: at most
   one row per key, so the fold changes nothing. Else its rows are derived and folded.
4. **A gather has a weight** (`Gather::weight`, default its bytes) and closes when the weight reaches the cap. A kept
   gather weighs its bytes plus the rows it will pack (`packing`, `expected_bytes` of each put, less the puts dropped
   or replaced). So a run's gathers close while the run goes on, and the writer stages and packs them beside it.
5. **A put with a symbol column is staged when the process is not forked** (`stages(p, forked)`): its ids are the
   store's already. A forked process still maps them at the commit.
6. **The input digests are taken beside each other** (`profile::par_pieces`). The base relations' digests, taken when
   their sources were made (0458), are reused as before.

## Measured

Quiet machine, three runs each, the same tree otherwise:

| | 0736 | 0741 |
|---|---|---|
| The whole run | 24.65–25.81 s | 19.94–20.75 s |
| The cross run | 7.24–10.49 s | 4.07–4.63 s |
| The loop's waits in the cross run | 4.29 s | 0.05 s |
| Main's wait for "puts written" | 6.4 s | gone (staging runs at 20–22.5 s, inside the cross run) |
| Write the outputs | 1.6 s | 0.5 s |

The cross run's critical path is now 3.88 s of job runtime. Its longest strata are `rf_method` (1.02 s) and `flow0`
(0.89 s).

The export's string annotations (`export_names`) run in a job, 0.45–2.03 s into the cross run, and are not on the
critical path.

## What stays

- The kept part's changes, put: 0.48 s, serial after the cross run.
- Kept plans, queued: 0.38 s, with 0243's `joins::drain` inside it.
- After the report, a kept-facts write on the main thread waits on an fsync: 0.63 s on a quiet machine. Under host
  disk load (`jbd2_log_wait_commit`) it reached 5–10 s. This is durability, and it is unchanged.
- Before the cross run: 0.55 s, stats 0.28 s (string annotations, 0.13 s of it, per document over 257 documents) and
  the digests.
- Two tests were red before this change and stay red: `node_reads_that_bind_in_batches_give_each_rows_rows` (red on
  0736 as well) and `the_vue_packs_template_policies_find_their_examples`.

## Tests

- `a_lattice_stratum_runs_in_a_job` (tests_logic, `first_tests.rs`): a group's least is issued ahead (none "here"),
  runs natively, keeps one row per group, its least, and a stratum reading it gets the right rows.
- `a_kept_gather_weighs_the_rows_it_packs_and_stages_atoms_unforked` (store, `kept_facts/tests.rs`): `packing` follows
  the puts added and replaced, the weight is bytes plus packing, and a symbol put is staged only when not forked.
