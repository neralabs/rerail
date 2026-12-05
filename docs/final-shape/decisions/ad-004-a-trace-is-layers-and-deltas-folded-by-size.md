# AD-004: a trace is layers and deltas, folded by size

Status: building (2026-12-01).

## Why

A trace consolidated its runs into a sorted, indexed layer at every "commit": the want's, a step's outputs and
asks, each read's tape, blobs, answers, places and leaves. Then a geometric roll-up merged what those commits made.
The user, 2026-12-01: "why cant we read previous steps without a consolidate? you dont need to commit in a database to
read a transaction's writes!" and "we should be parsimonious in our consolidation as we want to achieve the complexity
guarantees that log structured consolidation gives us. consolidating on 'commit' is problematic. and who even invented
the idea of a commit anyway?"

Nobody designed it. 0678 had the right shape. A probe is "a range in the version and one in the delta", and "a delta
grows until it is folded into a new version". 0736 §B2 (2026-11-25) read the user's two states as "the committed one
and the run's open layer on it", and wired `Trace::commit` to consolidate. From then on every state was a
consolidated layer, and consolidation was an event: a step's end, a read's end, a full room. AD-002 and AD-003 built
on it: the commit's answer was a host point, and the per-step commits forced chains of dependencies between steps.

## The shape

**A trace's chain holds layers and deltas.** A layer is what consolidate and merge write: sorted, indexed, its kills
by id. A delta is a δ runs block as its writers left it: `(row, diff)` pairs in claim order. Its header names the
member below it, so a chain walk reads both kinds. Nothing sorts a delta.

**A delta indexes its own pairs by value as they are written.** It holds a flat map (`<ukl/flat.h>`, `flat::Map`)
over its pairs, keyed by the first pair of each value (compared by the pair's cells where they lie). Each key has a
net: the sum of the diffs of the pairs of that value. A pair's writer claims its value's slot and adds its diff to
the slot's net, in `runs_diff`. That is written once in `<ukl/delta/runs.h>`, and once in Rust for the host's and the
twins' writers. Its cells are written before the claim, behind a device fence. Its digest is added to the delta's
state digest word, so a cache key reads a delta's state as it reads a layer's. No writer changes.

**Readers read a chain with deltas in place** (`<ukl/delta/trace.h>` and `rerail_delta_core::trace`, the reads written
once):
- A delta's ids continue the member below it: pair `k` is id `start + k`.
- Pair `k` is a live row when it is its value's first pair and its value's net is positive, and no member above
  kills it.
- A delta kills a row below it whose value's net in the delta is negative.
- A delta's candidates for a change are its pairs: new ids, and the ids its negative nets kill, each found by a
  probe of the state below on every column.
- A probe by column scans a delta's pairs. The fold below bounds what a scan reads.

**No commit.** A writer's runs block is its trace's new head when it is opened for the writer: a delta on the chain,
and the host's record of the chain gains it. A launch queued after the writer reads it there. The host's one read
after a step is each runs block's counters (`claimed`, `needed`, by `Directory::words`). That answer sizes the
record, and an outgrown block reruns the step at the room it needed, with the step's deltas taken off the chain.

**Folding is by size.** A delta becomes a layer only when the chain's geometric policy makes it due:
- `Trace::due` over the host's record of each member's rows, a delta counted by its pairs;
- or when a delta passes `DELTA_FOLD` pairs, which bounds a probe's scan.

A fold is a `merge` of the due members, deltas among them: merge's source reads a delta's pairs as items with their
diffs. The folds a run needs are queued as one wide `merge`. No control-flow point folds anything.

**Two states are two heads.** The before is the head at the run's start, a member of the after's chain. A delta that
is a before is written no more: each step opens its own runs blocks, so a step's deltas stack on the chain until a
fold.

## Steps

1. A runs block is a chain member: its header's below and start, its value index and net, its digest, written by
   `runs_diff` (UKL) and the Rust writers. The reads of a chain with deltas: `trace.h`, `delta_core::trace`, the twins.
   Checked: a random chain of layers and deltas reads as the flat set at both states, on the CPU and the device.
2. `merge` folds deltas: its source reads a delta's pairs. Checked: a fold of any run of members reads as before it.
3. The host: `Trace` pushes deltas and folds by size; the step's answer is the counters; `commit_wide_rooms`, the
   read's commit and `drop_from`'s commits are removed; kept traces fold their deltas at keep. Checked: the boot
   chain, the laws' launch counts, the replicas run.

## Step 1: a runs block is a chain member, 2026-12-01

**The value index.** A runs block's header gains its index: each place's slot, and per slot a key (its value's first
place plus one) and a net, `2·cap` slots at least, a power of two. It also gains its digest, a 64-bit sum kept as two
32-bit words, the low word's carry added into the high one (Metal has no 64-bit atomics). Each pair is indexed as it
is written, in one place for each writer: `runs_diff`'s `runs_index` (UKL), `runs_set_in` (one writer) and
`RunsW::index` (many writers, by atomics). The cells are fenced before the slot is claimed, a slot is claimed by
compare-and-swap, a value another place holds is compared on that place's cells, and the diff is added to the net.
The layout is computed once a side, the twins' `runs_layout` and the UKL's `delta_begin_runs`, with `RUNS_*`
constants in `layout.h`. The room is found by a binary search, since the index grows with the room.

**The reads.**
- A delta names the member below as its reference table's first entry. A chain is deltas above layers
  (`ChainError::LayerOnDelta` otherwise).
- `trace.h`'s `Layer` gains `delta`. `layer_get`, `own_alive`, `member_kills`, `killed_above`, `own_live` and the
  probe read both kinds of member: a delta is probed by a scan. Semi's change candidates are `member_kills_n` and
  `member_kill`: for a delta, its pairs, and for a negative net, the row a probe of the state below finds.
  `drop_part` takes a delta's pairs of its partition as they come.
- `delta_core::trace::State` reads `Member`s (a `Layer` or a `Delta`): `members`, `end`, `digest`, `live`,
  `live_word`, `killed_above`, `matching`, `scan`, `flips_since`, `stats`.

**A run's pairs are facts.** A runs block is now a `FACTS` block, and so is a plan block, which holds runs
sections. It is a trace's next member, read through the same slots as its layers. `open_runs` and `Plan::write` make
them that kind. In `operations.uglykl` every runs, rows, keys, given and plan slot is `ukl_facts_block`, and the
registry's `RUNS` check asks for a facts block it writes. Only consolidate's and merge's own working space stays
`SCRATCH`. Consolidate reads its runs and never writes them, so `delta_runs` is a read slot. A `RUNS` row's shape
(`of`) is its head's, a layer's or a delta's: `with_begins` (Rust) and `delta_runs_shape_of` (UKL).

**What is no longer ascending.** A delta's kills come in its pairs' order, after the layers' kills, which are still
merged ascending. A scan gives a delta's rows after the layers' merge. The readers that used the order were one
test's: `bistate::check` now takes the ids gone and added as sets, each once. A delta records no partitions, so
`changed_parts_since` says so, and `Bistate::changed_parts` reads the change from its rows. A delta's statistics are
its pairs' bounds, and the sketch is the newest layer's, an estimate.

**Checked.**
- `trace::tests::a_chain_of_layers_and_deltas_reads_as_its_set`: layers and then deltas, and deltas alone, against
  the set. Each state's rows, live ids, partitions, probes and digest. Each change's L1, rows gone and added, least
  change and partitions.
- The UKL cases `drop_parts_deltas_case`, `semi_change_deltas_case` and `change_rows_deltas_case`, against their
  twins, on the CPU and on Metal.

## Step 2: merge folds deltas, 2026-12-01

Merge's source reads a delta as items of its own. A layer gives its own rows at +1 and its kills at −1. A delta
gives its pairs, each with its own diff, and no kills. Merge's sum of equal items then gives each value's net
across the folded members:
- a pair that cancels within or across deltas sums to nothing;
- a delta's −1 against a folded layer's row cancels that row;
- a −1 against a row below the fold is found by merge's kill search in the state below, as consolidate finds it.

Written once a side: the UKL's `layer_kills_n`, `src_diff` and the source's shape (a delta head's shape is its runs
header's), and the twin's `Src::Layers` over chain `Member`s. A fold takes every delta, so the member below it is a
layer. Ids are renumbered by the fold, and each row keeps its value.

**Checked.**
- `trace::tests::a_fold_of_deltas_and_layers_reads_as_before_it`: a random chain of layers and deltas (and deltas
  alone), folded at every depth at varied tilings. Each fold's state is the newest set, one layer over the layers it
  kept, with its digest; the change from each kept state is L1 and the least one.
- The UKL cases `merge_delta_case` (a layer and a delta) and `merge_deltas_case` (two deltas), against the twin, on
  the CPU and on Metal.

## Step 3: the host pushes deltas and folds by size, 2026-12-01

**Push.** `Trace::push_wide` replaces `commit_wide_rooms`, and `push_open` replaces `commit_open`. A step's runs
block becomes its trace's new head where the step hands its runs back, not when it is opened. That is the same point
for every reader the engine has: an operator reads its outputs' kept state, never its open runs. The host's one read
is each block's counters, read once its writers are done:
- `claimed`;
- `needed`: past the room, the step reruns at `claimed`, nothing is pushed, and every block is let go;
- `changed`: a new header word, the values whose net is not 0.

A writer keeps `changed` as it keeps `claimed`. The diff that moves a net away from 0 adds one, and the diff that
brings it back takes one away (`changed_by`, written once in Rust and once in `runs.h`). A block with `changed` 0 is
no change: the trace stays where it was, as the commit's answer had it. Without it, a step whose pairs cancel moved
its trace's head, and the identity runs' cut-offs (L4, L6) failed. Each pushed delta's reference to the head below it
is written by `refs`, one wide launch over the step's deltas; it takes the launch `consolidate` was.

**Fold.** One wide `merge` (`fold_wide`). `Trace::due` reads the host's record:
- a layer's rows and kills, and a delta's `changed`;
- each delta's pairs (`delta_pairs`), which give a fold's room and the `DELTA_FOLD` bound.

The geometric policy runs over the members, and a fold always takes every delta. The ∅ below the chain's first member
counts as a member of no rows, so a delta over ∅ folds: a cold load is a layer, not a delta of the whole set that
every probe scans. Every delta also folds once their pairs pass `DELTA_FOLD` = 64, or the chain nears `MAX_LAYERS`.
64 holds because a probe of a delta is a scan: the growth laws (`the_work_of_one_edit_does_not_grow_with_the_rest`,
`letting_one_document_go_…`) failed at 4096.

A `Geometric` trace folds at its push. A `Never` trace (one a run reads as a chain: the tape, the want, the asks, the
outputs read as chains) folds at its run's end, in `roll_up_run`, by the same policy. Its `since` is gone: a run's
end folds what is due, not what the run made. The laws' harness ends its runs as `boot::run` does.

**Kept.** A kept trace's deltas lie where a run's blocks lie. Its deltas are folded just before the run's pins are
kept (`fold_kept`), and in its `roll_up_run`.

**What follows a fold.** A fold is the same state at a new head. So a host record keyed by a head follows it:
- the want's last given rows (`roll_up_want`);
- the document set's `covered`, each of its two heads on its own.

A cache key is the sum of the member digest words: a layer's state digest word, plus each delta's own digest word
above it (`cache::state_digest`, a delta's member below by `Directory::below`). A fold leaves the key as it was.

**Readers that took a member as a layer.** These now take any member:
- the cache twin's `order` (a chain `Member`);
- the toy's walk of members, by `Directory::below`.

**`consolidate` stays**, as `Trace::consolidate`: a layer made from given pairs, for the tests' chains of layers and
the harness's `push_with`. No step of the engine calls it.

**Checked.**
- delta_exec's library, 118 tests. They include the boot chain (`the_boot_runs_as_a_delta`: an identity run's one
  launch), the laws' launch counts and growth laws, L6 and L9 on pipelines, the replicas, kept restarts, and
  `a_fold_of_deltas_and_layers_reads_as_before_it`.
- `every_ukl_version_checks_against_its_twin` on the CPU. delta_device's library on Metal, whose replica test
  (`the_boot_run_on_replicas_moves_only_what_the_host_reads`) now names the step's answer, "a runs block's counters"
  (32 range reads of 8 bytes), where "the commit's answer" was.
- delta_core, the twins, and blocks' layer, bistate and relation tests.

## Step 4: folds by size alone, 2026-12-01

Step 3 left three folds that did not come from size. Each made a fold follow a control-flow point, against **Folding
is by size** above:
- `fold_kept` folded every kept trace's deltas at every run's end, however small the change: a commit per run.
- `DELTA_FOLD` = 64 folded any step past 64 pairs at once: the old commit, for any big step.
- Nothing kept a reader's before from being folded away, and a fold renumbers the rows it folds. A reader whose
  before was folded reads its change by ids, in the state's size, not the change's.

Folding by the geometric policy alone gives the log-structured bound: a row is folded O(log n) times, so a change of
k rows costs O(k log n) in folds, amortized. The fold of a delta over ∅ (step 3's ∅ rule) and the fold at
`MAX_LAYERS` stay. Each turns a delta into a layer once, O(1) more per row.

**Kept deltas lie in kept files.** A runs block is placed where its trace's members lie (`try_open_runs`, by the
shape's placement), so keeping a run folds nothing. `fold_kept` is removed. A resumed head may be a delta, so a
resumed trace learns its deltas from the directory (`Trace::learn`). It reads each member's mark and counters where
they lie and walks down by `Directory::below` to the first layer, or ∅. A run's scratch rows (read and let go, never
pushed) stay where a run's blocks lie (`open_scratch`).

A runs block's body is now the room its writer lays out (`Directory::grow_body`, at open). A writer lays a runs
block's arrays over the whole reservation (`runs_cap`). A freeze cuts a block to its body, and cuts a kept file to
the byte. A runs block in a kept file lost its value index, so its rows read as not alive. A run's block had only
escaped because its freeze keeps whole MBs; a big one would not have.

**Each delta has a key index**, so a probe reads its matches, not its pairs:
- **Columns.** It indexes each key column, the ones a layer's probe answers by an index: the canonical order's first
  column and each declared index's first column (`runs::key_cols`).
- **Layout.** Per key column there are buckets (`mask + 1`, as the value index has), each the head of a list of
  values' first places, and a next per place. `RunsHead::kix_at` says where each column's index lies (0 when the
  column has none).
- **Writers.** A value is linked once, by the writer whose place took its slot first, with one atomic exchange of
  its bucket's head. All three writers do this: `runs_set_in`, `RunsW::index` and the UKL's `runs_index`.
- **Readers.** `ProbeIter` (a `Keyed` candidate list) and `trace.h`'s `PROBE_KEYED` walk the key's bucket. They keep
  the same checks as before: the column's value, and whether the row is live.

`DELTA_FOLD` is removed. A probe on a column with no index scans a delta, as it scans a layer. The planner's bounds
of a column (`State::stats`) still scan a delta's pairs.

**Holds.** A reader holds its before (`Trace::hold`, `let_go`), and no fold takes a held state or a member below it
(`Trace::due` cuts a fold to the members above the held state, when they are every delta, and otherwise waits). The
holders are:
- the threaded pipeline: each stage's sources' befores, until every stage has read them;
- L9's outputs' befores, until their change is checked;
- the laws harness's befores.
These were `_held` block handles. Those kept the blocks alive, but not their places in the chain.

**Checked.**
- delta_exec's library, 120 tests, among them:
  - `a_probe_of_a_delta_reads_its_keys_bucket`: two deltas of 8000 and 2000 pairs; a key's probe reads at most 24
    rows, and a probe on another column scans and finds the same rows;
  - `a_fold_never_reaches_below_a_held_state`, which fails without the hold;
  - `a_kept_trace_lies_in_its_files_and_opens_again`, whose runs now lie in kept files;
  - the L1 restart (`a_later_process_starts_where_the_last_run_left_off`);
  - the growth laws, without `DELTA_FOLD`.
- The UKL code regenerated: `every_ukl_version_checks_against_its_twin` on the CPU, and delta_device's library on
  Metal (19 tests, the replicas among them).
- delta_core, the twins, and blocks' layer, bistate and relation tests.

## Step 5: a delta keeps its bounds, 2026-12-01

The planner's bounds of a state's column (`State::stats`) read a layer's stats from its header, but scanned a
delta's pairs. That cost a delta's size for each column asked, every time it was asked.

Its writers now keep each delta's bounds as they write it. `RunsHead::bounds` holds four words per column,
`[lo_min, lo_max, hi_min, hi_max]`, over the value's order words (`runs::bound_words`: the value with its sign bit
flipped, unsigned). Each word is kept by a 32-bit atomic min or max: every backend has those, and not 64-bit ones.
- A 32-bit column's value is one word (`lo`), so its bounds are exact.
- A 64-bit column keeps its high word's min and max exactly, and its low words' min and max over all its values. Those
  are bounds still: the true minimum's high word is `hi_min`, and its low word is at least `lo_min`. They are exact
  wherever the values share a high word, as ids and small numbers do.
- Only a pair of positive diff moves the bounds. A row a delta takes away was a row below it, already in that member's
  bounds, as a layer's stats count the rows it added.
- A writer loads a word first, and takes the atomic only when its value moves it, so most writes are loads.

All three writers keep them: `runs_set_in`, `RunsW::index` and the UKL's `runs_index`. `delta_begin_runs` and
`init_runs` begin every min at the most and every max at the least (`NO_BOUNDS`), and `runs::bounds_of` reads them
back (`None`: nothing added). `State::stats` reads a delta's bounds there and scans nothing.

**Checked.** `a_deltas_bounds_are_its_writers`: two columns, 32 and 64 bits, with negative values, values past 32
bits and a row taken away. The 32-bit column's bounds are exact, the 64-bit column's hold, and a 64-bit column whose
values share a high word is exact. Run under Relax with `a_probe_of_a_delta_reads_its_keys_bucket` and the layout
header test. `every_ukl_version_checks_against_its_twin` passes on the CPU under cargo; under Relax it fails in the
twin's trace, the known Relax miscompile of the generated delta Rust. The neon code is regenerated. The avx2 and
avx512 code is not yet: it follows with the generator's speed-up.
