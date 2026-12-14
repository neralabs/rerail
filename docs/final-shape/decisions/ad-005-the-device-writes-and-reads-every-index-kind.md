# AD-005: the device writes and reads every index kind a layer holds

Status: built (2026-12-01): every step, each checked against the twin on Metal and the CPU device.

## Why

Item 3 of the joins design pass ("Incremental Joins: Design Pass", §4.6, agreed 2026-11-30): the join steps probe a
layer by the pattern their bound columns make, so the device has to read every index a layer may hold, and a fold on
the device has to write them. Today the two sides differ:

| | The twin (`rerail_delta_twins::trace`, `State::matching`) | The device (`ukl/trace.uglykl`, `<ukl/delta/trace.h>`) |
|---|---|---|
| Writes | Hash, Order (fences, prints), Bloom, levels, the Packed, Ranged and Dict encodings with Perm | Hash only; another shape is refused (`src_written`) |
| Reads | Bloom (`may_hold`), the canonical order's prefix, an Order's range, Perm's range, a Hash on the key's columns, a delta's key index | the canonical order's prefix, a Hash on one column, a delta's key index |

A shape the device refuses runs on the CPU, and a stratum refused to the CPU is a gap, not a placement.

## The decision

The device's `consolidate` and `merge` write every index kind and encoding the twin writes, each byte for byte the
twin's facts (`trace::facts_of`: an order's ids, fences and prints; a Bloom filter's words). The device's probe reads
each one as `ProbeIter` does, in its order: a Bloom filter rules a layer out, then the canonical prefix, an Order's
range (`order::find`: fences, then prints), Perm's range, a Hash on the key's columns, else the layer's rows. The
probe takes a key of up to `MAX_COLS` columns.

No new index form: the forms are the twin's, which the CPU's readers already read in place.

A probe's key lies where it was given, in no private array: its columns 4 bits each in one word, its values in the
runs row they come from (or its one value). Held as two private arrays of `MAX_COLS` (16) entries indexed by its
loops, the M5's Metal back end (`AGXMetalG17X`) died compiling `replace_rows` and `anti_rows` (the compiler service's
connection interrupted, in under a second, every time); of 8 entries, or masked to 8, it compiled. Decision 0540's M3
miscompiled private arrays the same way.

## Steps

1. **Orders.** Each Order index's elements join the hashed indexes' sort, ranked by (index, the key's values, id);
   placed, they are the order's ids; every `FENCE`th one's leading value is a fence, each one's key's print
   (`order::print_vals`) its print; its directory entry is the twin's (`try_add_order`'s: `ORDER`, its rows, fences
   and prints). The probe reads an Order's range by its fences and prints. Checked: `consolidate` and `merge` cases of
   an Order shape against the twin; a probe of each kind against the brute-force set on the device.
2. **Bloom filters.** A row an item, its key's bits set by an atomic or (the words' result is the twin's whatever the
   order); the probe skips a layer whose filter rules the key out.
3. **Levels.** The level column written and kept as the twin keeps it (0364: a key live at one level).
4. **Encodings.** The device reads a Packed, Ranged or Dict layer's columns and Perm's range, then writes them.

## Step 1: built, 2026-12-01

- The device's `consolidate` and `merge` write `Order` indexes (`ukl/trace.uglykl`): `Keys` holds the hashed keys
  (`nh`), then each order's; an order's elements join the index sort, ranked by its entry's key columns' values, then
  id (`ix_less`); `ixopen` claims its ids, fences and prints and writes its entry (`INDEX_ORDER`), `ixplace` writes
  each id, its print (`own_print`, `order::PRINT_SEED`, `PRINT_MUL`) and every `ORDER_FENCE`th lead. `src_written`
  takes `Hash` and `Order` indexes; Bloom, levels and the encodings stay refused (steps 2 to 4; step 2 took Bloom).
- The device's probe (`<ukl/delta/trace.h>`) takes a key of up to `MAX_COLS` columns and reads, as `ProbeIter`: a
  delta's key index, the canonical order's whole-key prefix, an `Order` (`probe_order`: `order::find`'s fences, prints
  and bisection), a `Hash` on exactly the key's columns (its hash over every value), the canonical order's partial
  prefix, else the rows. `span_at` and `span_len` moved to `<ukl/delta/op.h>`.
- `order::fence_span` of an order that keeps no fences was empty: it is the whole order.
- `ukl-metal TARGET FILE` (rerail-ukl): a UKL text's Metal source, to compile one kernel's pipeline alone
  (`tmp/metal-pipes.swift`, kept out of the tree, makes each kernel's pipeline and times it).

## Step 2: built, 2026-12-01

- The device's `consolidate` and `merge` write `Bloom` filters as the twin's `orders` does: `bloom_open` (one thread,
  after `ixopen`) claims each filter's descriptor (`BLOOM_DESC_BYTES`) and `layer::bloom_words` of the own rows' words,
  its offset in `LayerHead::blooms` (`LAYER_BLOOMS_AT`); `rowsout` clears the words (a word an item); `places` sets a
  row's bits (`bloom::hash` of `layer::bloom_key`: the one value, else `hash::row_digest`) by two 32-bit atomic ors, a
  filter's row an item. An or is commutative, so the words are the twin's whatever the order.
- The device's probe skips a layer whose filter on exactly the key's columns rules the key out (`probe_may`, as
  `Layer::may_hold`), before its indexes; a delta's key index is read without it, as the twin's.

## Step 3: built, 2026-12-01

- The device's `consolidate` writes a trace of levels: a level is a column, written as any other; `kills` refuses a
  run's row added that leaves its key at two levels (`one_level`, as the twin's: no other row of the run adds the key,
  and each live row below of the key, by a probe of the canonical order less its level, is one the run kills at its
  level), `TRACE_REFUSED_LEVELS`. `merge` folds checked layers, so it checks none, as the twin. `probe_of_cols`: a
  probe of a runs row's key on any columns.
- A refused case is checked: `Registry::check` runs each side to its facts whether it refused or not
  (`execute_outcome`), the control's refusal code among them; a block holding no committed layer has that as its one
  fact (`trace::facts_of`). Whether a launch raised the stop word is not compared (a device's K0 raises it so a
  batch's later launches bail; its twin needs none). The twin's `drive` takes a refusal as the device's read-back
  does (`Drove::Refused`), and `execute` errs on a refusal on either side: a device launch outside a batch that
  refused had answered `Ok`.

## Step 4, reads: built, 2026-12-01

- `<ukl/delta/packed.h>`: the floor's reads of a layer's encoded rows, in place: an `IntCol`'s value by its tag
  (`CONST`, `PACK`, `RUNS` by a search of its runs' starts, `LINE` with the 128-bit line from 64-bit products,
  `GROUPS`, `DICT`), a packed column whole, split or relative to column 0 (`ColDec::get`), a ranged column by its
  range, and a permutation index's span of positions (`Layer::perm_range`). A span counts in its item's alignment
  (`flat::Rel`): 4 bytes for `RangedCol`s, 8 for the rest (`*_ALIGN` in `layout.h`).
- `Layer` holds its encoded form (`LayerHead::enc`, as `OwnRows::of`); `layer_get` reads an encoded layer's rows
  there; `layer_end` takes an encoded layer's count from its form (its relation may hold none), for `layer_of` and
  `delta_start`.
- The probe reads a packed layer's `Perm` index on the key's one column after an `Order` and before a `Hash`, as
  `ProbeIter` (`PROBE_PERM`: positions in its `perm`, each an own row).
- Writing the encodings was refused (`src_written`) until step 4's write half, below.

## Step 4, writes: built, 2026-12-01

The device writes the twin's forms, the same plan and choices, so a layer is the same whichever side wrote it.
`src_written` takes a Packed, Dict or Ranged layer and its `Perm` indexes (a Ranged layer with permutations stays
refused, as the twin refuses it).

- **Own rows.** An encoded layer keeps no rows in its relation: `place` writes each added row's item (`addsrc`), and
  every later phase reads its own rows through `Own` (`own_get`: the run's row by its item), the sort, the hashes, the
  Bloom filters, the sketches and the statistics alike.
- **Sorted extras.** A `Perm` index's column, and each column of a Dict layer, join the index sort as extra keys past
  the directory's (`Keys::ne`, `np`), ranked by the one column's value then position: their places are the
  permutation's positions and the dictionary's order.
- **Six phases after `places`** (`<ukl/delta/packw.h>` the twin's arithmetic: `Stats`, `Sizes`, `pick`, `dict`, the
  128-bit line and residuals as two 64-bit words):
  `enc`, each column's statistics in each of its six forms over groups of 128 rows; `encsum`, their prefixes and
  totals; `encruns`, the sorted extras' runs (a permutation's keys and starts, a dictionary's values); `enckeys`, the
  keys' and starts' statistics; `encplan`, one thread's choice of every column's forms (`plan_col`, `ColPlan::cost`),
  the dictionaries' (`Sizes::dict`) and every part's words claimed (a claim short of room reruns the launch, 0736
  D6); `encwords`, a word an item, each from the values whose bits fall in it (no clearing, no atomics).
- **Facts.** `trace::facts_of` gives an encoded layer's form: each column's split and relative flags and each part's
  `IntCol` fields (tag, bits, count, run bits, runs, base, slope, residual minimum), each range's, and each `Perm`
  index's fields and its keys, starts and positions. The words follow from the fields and the rows.
- The vector Rust backend refuses a nested structure copied to a local and passed on (`Sw x = e.x; f(x)`, "a thread
  variable's address at one lane") and a structure of structures in a loop: the phases read `e.x` in place and keep
  their statistics in scalars. Metal's `constant` is a keyword: no field takes the name.

The plan the phases follow:

1. **Packed columns.** Each column's statistics in every form it may take (`plan_col`: whole, split at `ID_SPLIT`,
   less column 0's), a reduction of pieces of whole groups (`Stats::join` is associative); the choice (`Stats::choice`,
   `ColPlan::cost`) one thread's arithmetic; each part's words written a word an item (each word from the values whose
   bits fall in it: no clearing, no atomics); `RUNS`' starts and `GROUPS`' offsets by a scan.
2. **Perm.** A permutation index's positions are an `Order`'s ids on its column (the index sort, ranked by value then
   position); its keys and starts, the runs of that order; each of the three chosen as `choose` chooses (`scan`,
   `line_fit`'s sample then its exact residuals).
3. **Dict.** A column's distinct values, sorted (the same sort), its codes by their place among them; `DICT` where
   `Sizes::dict` takes it.
4. **Ranged.** Each range of `RANGE` rows a column of its own, chosen and written as a whole column.

## Tests

- `delta_device::tests::every_ukl_version_checks_against_its_twin`, on the M5's Metal and the CPU device (cargo):
  `consolidate_orders_case` and `merge_orders_case` (`orders_shape`: an order by column 1 with fences and prints, one
  by columns 2 and 1 with prints alone, a hash on column 2; 400 to 700 rows, a key's rows crossing fences) write the
  twin's facts; `semi_change_orders_case` probes `B` by a column only an `Order` serves.
- Step 2, the same check: `orders_shape` holds a Bloom filter on columns 1 and 2 (a key's digest), so the consolidate
  and merge cases compare its words; the semi case's `B` holds one on its probe column, and 30 of `A`'s keys are in no
  layer of `B` (each filter rules them out; a filter that ruled out a key it holds would lose `A`'s matches).
- Step 3, the same check: `consolidate_levels_case` (rewrites to new levels, a rewrite of a rewrite, new keys)
  taken; `consolidate_levels_refused_case` (a second level of a live key, two levels of a new key in one run, among
  rewrites) refused with the twin's code. `trace::tests::levels_are_a_column_one_live_a_key` (Relax): commit's
  refusal still names "two levels".
- Step 4's reads, the same check: `semi_change_{packed,ranged,dict}_case`: `A` and `B` in the encoding, `A`'s rows
  written out whole (four columns, keyed by its second), its columns shaped so the floor's writer takes every form: a
  node id column split (its high part `RUNS`, its low `PACK`), one relative to it, `LINE`, `CONST`, `DICT` and
  `GROUPS` (Dict's whole columns); `B` probed through its `Perm` index (Packed, Dict; its keys, starts and positions
  `LINE`s) or its rows (Ranged).
- Step 4's writes, the same check: `consolidate_{packed,dict,ranged}_case` and `merge_{packed,dict,ranged}_case`
  (`encoded_shape`: six columns, node ids split and one relative to them, a line, a few wide values, long runs, narrow
  groups of a wide range; an order and a hash, and in Packed and Dict permutations on two columns; 2,000 rows then
  4,500 and 4,500 more, so a Ranged layer holds three ranges) write the twin's facts. The reference's forms take every
  tag (`CONST`, `PACK`, `RUNS`, `LINE`, `GROUPS`, `DICT`), split and relative columns, and a permutation's three
  parts; a word with one bit flipped fails the check.
- `order::tests::an_orders_search_finds_a_scans_span`: with no fences, by fences alone, and printed.
- `trace::tests::every_index_kind_answers_its_probes` and `ukl::tests::the_layout_header_is_the_twins` (Relax).

## Open
