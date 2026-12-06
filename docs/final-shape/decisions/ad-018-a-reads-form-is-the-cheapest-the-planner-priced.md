# AD-018: A derived input's read is served by the form the planner priced cheapest, today's shape among them

**Status:** decided, 2026-12-02: the design "The Order Planner" (https://claude.ai/artifact/VUPtsGSYxgbXxaRcCCqrbc),
steps P1 to P4, after AD-015. It overrides AD-015's bullet "A producer writes the orders its readers asked for in an
earlier chunk": that was a fixed rule, unpriced, and the all corpus's join CPU rose under it.

## The problem

A keyed read of a derived input (a later stratum's probe of a frozen relation) was served by a rule at its reader's
open (`made_index`): in place where its rows lie in the key's order (path 15), else a block hash index built then
(path 10), else an order made at its first probe (path 11). AD-015 added a second rule: the relation's producer, in
the run's next chunks, wrote an order led by the key's hash for every key a reader's open had built for (`ReadKeys`),
and where the relation held no row yet, its first order was led by the key. Nothing priced either rule against the
other, so the run could be slower than before it: it was (join rows 57.6 s to 61.3 s).

## The decision

- **Every form of a read is an option with a price**, kept in decision 0706's catalogue
  (`logic_core::access::Form`, `form_ns`, `cheapest`): in place, a block hash index, an order made ahead of the walk,
  an order the producer writes each wave (led by the key's columns, or by its hash), and value bitmaps. Today's
  shape (in place, else a block hash index) is one of them, so the chosen form never costs more than it
  (`the_chosen_form_costs_no_more_than_todays`).
- **A read's price is its make and its probes over a chunk, by its reader**: the make a row (and a distinct value
  for bitmaps), a probe, and each row found past a probe's first; the walk's probes (`cands::candidates`) at the
  walk's prices, a join class's (`class_site::Ordered::spans`) at the class's, each read's share of its probes a
  class made recorded with it (`JoinRule::classed`). Whole-key tests are priced apart: an order's need a sorted hash
  made (40 ns a row, 190 a test), a block hash index's are its groups. The prices are the run's, timed in it
  (`RERAIL_SPIKE_INDEX`: `O125 walk probes`, `O125 class probes`, `O125 order made`, `O125 index path=10`;
  unprofiled, the all corpus, a Linux farm host pinned to its big cores):

  | form | make, a row | the walk's probe | a class's probe, a key | a row found |
  |---|---|---|---|---|
  | in place | 0 | 270 ns | 215 ns | 14 ns (class 15) |
  | block hash index | 49 ns, and 30 a column past the first | 60 ns | 45 ns | 31 ns (class 15) |
  | order made ahead | 33 ns (one column), 42 (more) | 270 ns | 215 ns | 14 ns (class 15) |
  | order written each wave, led by the key | 125 ns | 470 ns | 215 ns | 14 ns |
  | order written each wave, led by its hash | 210 ns | 1,010 ns | 456 ns | 14 ns |
  | value bitmaps | 31 ns a column, 330 a distinct value | 80, and 120 a column | 110, 205, 430 by columns | 35 ns |

  The walk's probe in the run: an order a reader made 213 to 273 ns, a block hash index 56 to 66 (its candidates
  checked after), a kept chain 450 to 486; the 1 M probes first planned to orders cost 296 ns each as orders, 50 as
  blocks. A class's call holds 2 to 6 keys, so its own cost is most of a key's: an order's 351 to 397 ns a key, a
  block's groups 41 to 53; the 2.5 M keys first planned to orders cost 214 more as orders and 21 less as groups.
  The lab (`block_index_tests::every_forms_make_and_probe_costs`, 1.1 M rows, keys at random; `class_site::form_lab`,
  64 keys a call) priced the walk's order probe at 130 and a block's at 200, and a class's at 92 and 60: a full
  call over a cold relation, not the run's. The lab's figures stand for the bitmaps and the hash-led order, which no
  read in the run chooses.

- **The run's reads are a filed record** (`serving::Reads`, decision 0742): each keyed read of a derived input, by
  relation and key set, its probes, the rows found, the rows it held, a chunk at a time (`access::observe`). A chunk
  plans by the chunks filed when it began, averaged a chunk.
- **Two places act on the choice, from the same record.** The producer, at its component's open
  (`serving::written`), writes each order its readers' reads chose it to write (`Rel::want_order`), always an order
  past its first: the first order is its writers' and same-stratum readers' (`plan_orders`), never a later
  reader's. The reader's open (`made_index`) makes the form chosen from the frozen rows: value bitmaps (path 16), an
  order built ahead of the walk (path 11, E5), or a block hash index (path 10). A read in place, or one an order
  of the relation's answers, is read so before any choice.
- **A read with no record yet takes today's shape**, counted (`a derived input's read served: ..., today's shape
  (unplanned)`); every read's form is counted as planned or not, and a producer's order planned and not written is
  counted. `RERAIL_FORMS=today` (a measurement aid) plans none.
- **Value bitmaps** (`setfix::bitmaps`): a column's distinct values, each with a roaring bitmap of its rows' ids. A
  key on several bitmapped columns is their values' bitmaps intersected, smallest first; a probe's candidates come in
  row order. Every form finds what a scan finds (the lab asserts each form's rows equal over every key set).

## What goes

`ReadKeys` and `written_for_readers`: a reader's open no longer notes its key for the producer, and no producer
reorders its first order for a later reader.

## Tests

- `logic_core::access::tests`: a reader of the order its rows lie in reads in place while its probes are few, and a
  block hash index past them; an order made ahead costs less than one a producer writes, led by the key or its hash;
  the walk's read probing few of its rows has an order made, one probing many a block hash index; a class's read
  probing more keys than its rows, or testing as many, is a block hash index's; a relation no producer writes is read
  by an order, or by bitmaps where its key's columns have few values and it is probed rarely; the chosen form costs
  no more than today's, over a grid of reads, the walk's and a class's.
- `block_index_tests::a_reads_form_is_planned_from_the_earlier_chunks_and_written_by_its_producer`: the first chunk's
  read is today's shape; the next chunk's producer writes the order the recorded read chose, read by two strata,
  every key's rows found; a read probing 1% of its rows gets an order made ahead, one probing ten times its rows a
  block hash index, and the producer writes none.
- `runs::tests::an_orders_groups_by_its_prints_are_its_groups_by_its_rows`: an order's groups found by its prints
  are its groups by its rows, and a walk of them stops where its caller says (`at_most_one`, at the first key of two
  live rows).
- `class_site::form_lab::a_classs_probe_by_value_bitmaps_finds_what_a_groups_finds`.
- `bitmaps::tests::a_columns_bitmaps_find_each_values_rows_and_two_intersect`.

## Measured on the all corpus

Against today's shape (`RERAIL_FORMS=today`), the same tree, unprofiled, pinned to a Linux farm host's big cores
(user CPU, a run; instructions and cycles by the host's counters):

| prices | today | planned |
|---|---|---|
| the lab's, one reader | 111.1 to 111.4 s | 112.3 to 114.2 s (1.62 to 1.64 T instructions against 1.60) |
| a class's from the lab | 111.6 to 112.1 s | 113.0 to 115.2 s |
| a class's from the run | 111.2 to 111.7 s | 111.8 to 112.2 s |
| the walk's and a class's from the run, four pairs | 111.6 to 113.7 s (mean 112.31) | 112.1 to 112.8 s (mean 112.31); instructions +0.14% |

Findings identical in every run. What each step found, by deterministic accounts of the run (`RERAIL_SPIKE_INDEX`):

- **The planner first moved reads to orders the run probes dearly.** Splitting the reads planned as orders by
  reader (`RERAIL_FORMS=class-orders`, `walk-orders`): the class's cost about 2 G cycles more than today, the walk's
  about even; with the lab's prices for both readers, the walk's too.
- **Builds are priced right.** Today's opens make block hash indexes over 30.75 M rows in 1.86 s and orders over
  9.2 M in 0.24 s; the first planned run's, blocks over 9.6 M rows in 0.55 s and orders over 31.4 M in 1.37 s: 0.18 s
  saved. An order's make in the run is 44 ns a row (39 where the rows lie in runs of its order, 50 where they lie in
  none).
- **`at_most_one`'s walk of an order's groups** read every group's rows at each chunk's open (0.19 s today, 0.44 s
  planned): it now stops at the first key of two live rows and compares prints first (0.19 s and 0.20 s).
- At the run's prices: builds 2.00 s against today's 2.10, 0.6 M more class keys and 0.2 M more walk probes by an
  order, about +0.1 s in all, within the runs' spread.

## P4: freeze builds the planned forms (in progress)

- **Freeze builds them.** At its producer's close (`setfix::close`), and at the load of a relation the SQL derived
  (`input_of`, which now names it so its reads are recorded), each read the earlier chunks recorded is opened as its
  reader's open would and kept, and an order's runs made (`serving::build_at_freeze`, in parallel). The readers' opens
  find them made. A first attempt built them as the reader level's items (`ahead_items`); 10,846 of those reads found
  their relation not yet frozen when the level made its items, so freeze is where they are built.
- **A membership step's read is recorded too** (`access::observe`): its open opened the read's index like any step,
  and 363 opens (2.2 M rows) built a block hash index each chunk for a key never recorded.
- **An unplanned read builds nothing at its open.** With no record, its block hash index is made at its first probe
  (`Csr::block_of`, path 10 `lazy`), in its rows' block or, where that block has no room, in a home of its own
  (`InRel::home_index`, as a view's).
- **Every open that builds is counted and named** (`access::built_at_open`: the profile's count, `O125 built at open`
  under `RERAIL_SPIKE_INDEX`), as is each form built ahead and its first read (`access::forms_ahead`).
- Test: `block_index_tests::a_reads_planned_form_is_built_ahead_of_its_readers_and_none_at_an_open`.

- **Only reads made in every chunk that froze their relation are built at freeze** (`serving::Frozen`, the chunks
  that froze each relation, filed as the reads are). A read some chunks made keeps its planned form, made at its first
  probe where a chunk reads it: built at freeze, 844 forms of 3.5 M rows were built and never read; now 45 of 0.2 M.
  The count is a record of its own, a `u32` a relation: every stratum's close writes it, and a stratum's records are
  copies of those its layers wrote (`filed::Snapshot::with`). Kept in `Reads`, keyed by name, its copies cost 11 G
  cycles in the allocator, 4.6 s of CPU.
- **The probe prices are the run's whole probe** (access.rs, `ORDER_PROBE_NS` 475, `IN_PLACE_PROBE_NS` 690,
  `BLOCK_PROBE_NS` 85, `CLASS_ORDER_PROBE_NS` 508, `CLASS_BLOCK_PROBE_NS` 60). The earlier prices took an order's
  search alone (212 ns): the planner moved 1.2 M class keys and 0.45 M walk probes from blocks to orders that cost
  about 510 ns each in the run, 2.2 G cycles more in order searches and prints than the blocks they replaced saved.

On the all corpus, findings identical to today's: forms built at freeze 1,986, read 1,939. User CPU, pinned, three
runs each: on one Linux farm host today 119.46 to 121.02 s, planned 118.18 to 119.28; on another, profiled, planned
+2.0 G cycles of 441 G (+0.45%): the order work the planner still chooses (`first_print`, `Run::of`, its searches,
about +1 G) against the block hash indexes it no longer builds (-1.5 G). Before the two fixes above planned was 1.2 s
slower.

- **What a reader still makes, by reason** (`serving::why_unbuilt`, in each `O125 built at open` line and the
  profile's count). On the all corpus: read in some of the chunks that froze the relation, so the plan makes it at its
  first probe: 586 block hash indexes (4.2 M rows), 975 orders, 56 value bitmaps (0.24 M rows, at their open); no
  record, the chunk having begun before any chunk that read it was filed (about 16 of 65 chunks begin at once): 1,364
  block hash indexes (7.1 M rows) and 255 orders.
- **A read with no record takes today's shape, made at its first probe.** The design's first chunk "plans from
  estimates, as the join search does now"; the search prices every probe of a derived relation alike (`lookup_cost`
  1), and the executed plan carries no estimate a step's read could be priced by. So a read with no record has no
  price to choose by, and takes the form the search's own assumption describes: today's, which costs what today's
  run pays. P5, the search pricing each probe by its form, gives these reads their estimates.

## Integration with the sync-integration-hub-tape branch

A trial merge of that branch (9ea18a8cde) into this one (53ff93c8cc) builds, and setfix's 243 tests pass (this
branch's 194 and that one's); the merge audit's findings are all resolved below. Each contested resolution and the
invariant it keeps:

- `InRel`, `Rel`: both sides' fields (that branch's `syms`, this one's `bitmaps` and `later`).
- `class_site::Form`: that branch's `Hashed(Hashing)`, `HashedRows`, `Read` and `Places`, and this one's `Bits`
  (`form_name` names it). `Ordered`'s probe is that branch's (`spans` = `found`, then `pass_repeats`); the class
  probe spike (`spike_probe`) times the whole of it and names every form. The form's choice: that branch's `Hashed`
  first, then `Bits` where the planner made the read value bitmaps, then that branch's `HashedRows` and `ByValue`.
- `context::filed`: that branch's records are layers (aaaafd46a0). This branch's readers must not see their own
  chunk's writes (a chunk's plan is the chunks' before it), so the merge adds `filed::read_parts` (the layers it began
  from, and its own writes apart); `serving::recorded` and `written` absorb the layers in order (`filed_reads`), and
  `unread` reads its own writes alone.
- The ranged probe's `index_then` edit: one, where this branch moved it (before the key is measured), with that
  branch's `Step::Scalar` arm.
- `arrives`: both (this branch's binding given again ends the order; that branch's `docof` fixes the lead's
  document). `Rel::index_rest`: this branch's (profiled order writes, `RERAIL_HASH_ORDERS`), that branch's span name.
- Decision numbers used twice (0724, 0736, 0741, 0742, 0747) are each side's own, from before the merge base.

**Merged** (the merge after c47eb305f2): the trial's resolutions, with this branch's later commits applied over them
(a three-way merge of 53ff93c8cc, c47eb305f2 and the trial). That branch's records are layers, so the planner's
readers sum a read over the layers where it lies (`serving::layered_read`, `layered_reads_of`) and copy none: the
trial's `filed_reads` absorbed every layer into a copy of `Reads` at each read's open. setfix's 244 tests pass. All
corpus, pinned, three runs each, findings identical to this branch's before the merge in both arms: user CPU today
85.88 to 86.39 s (117 to 121 before the merge), planned 92.08 to 92.46: the planned arm is 6 s slower than today's.

The 6 s was the planner's records read and filed as that branch's layers, not its forms (both arms' probes differed
by milliseconds):
- **Read as the run filed them** (`filed::read_run`, the snapshot's first layer): summed over a stratum's layers at
  every read's open, the reads cost 20 G cycles in searches of each layer. The layers past the first are the chunk's
  own strata's writes, which a chunk's plan does not read. Planned 89.0 s.
- **Never layered** (`Filed::LAYERED`, false for `Reads`, `Frozen`, `Written`): a chunk's layers are filed one by one
  (`Snapshot::with`), each a copy of the record map and its layers' shared counts, and the planner's records, written
  in most strata, made most strata a layer: 6 G cycles in contended reference counts. Their writes reach the run when
  their chunk is filed. Planned 85.52 to 85.72 s, today 85.46 to 85.75: level.

After the merge, the prices must be measured again with the labs and the run's spikes: that branch's class probe
(Group asked a chunk's hashes at once, `HashedRows`, repeats passed over) changes what a class's read costs by form.
That branch's first-order planning (`plan_orders`, priced in rows · log2 rows) and this record's prices (ns) meet at
P4's first-order choice, which is to be priced in this record's units.

## P5: readers re-planned

The join search prices each probe of a derived relation by the form its open would make for its key
(`serving::read_price`), past what it took every probe to cost before (a block hash index's probe, nothing made). One
round: a chunk's plans read the run's record as the chunk began (`read_run`), as P4's forms do.

- **The record** (`serving::Shapes`, filed at each freeze, never layered): a relation's rows, the columns its rows lie
  on (`lying_lead`), and whether a producer writes it.
- **The form** is the one its open makes (`Csr`'s open): the form planned for the earlier chunks' read of the key
  where they read it; else in place where the rows lie on the key; else a block hash index made at its first probe
  (P4: no record, today's shape). Its make is in the price whether the key was read before or not.
- **The search** (`plan_search::search`, `read_work`): the greedy step (`step_all`) and the subset search add the
  probes' price, in its units (`access::PROBE_NS`). A body's probes are priced only where every derived relation it
  reads has a shape (`has_shape`); otherwise the body is planned as before. A step's price may fall below the search's
  (a form's whole-key tests); the plan's total stays 0 or more for its callers.

Three prices the run disproved, each found by the spike of the orders the price changed and the strata that ran slower
(planned with and without the price on the all corpus, a Linux farm host, pinned):
- **The cheapest form for the read**, not the open's: an unread key on three columns of `dead_traits` (80 k rows)
  priced as an order (42 ns a row) against the block its open makes (109) gave its reader a 5 ms saving no run makes.
- **Free where no shape was known**: `flowd(o, n) :- flow0(n), dead_traits(n, _, _, _, "method", _, _), ...` was
  ordered to scan `dead_traits` and probe `flow0` (its own stratum's, no shape, priced as free) to save a block's make
  on `dead_traits` (6 ms): `flow0`'s stratum ran 0.17 s slower (0.34 s today).
- **The make free where the key was read before**: a form is made at a freeze because chunks read its key (P4), so an
  order that stops reading it stops its make. Free, the order that ran first kept its key's form free and every other
  order paid its own: `public_route` scanned 300 k `public_candidate` rows to probe `public_best_len` by a key read
  before (its block, 32 ms at the freeze, unpriced) over a probe of `public_candidate` by a key never read (the same
  32 ms, priced).

The search asks 1.1 M prices a run (5% of them of a relation with a shape); asked and dropped, they cost nothing
measurable (84.82 s against 85.06 to 85.40 with none).

Tests (`plan::search_tests`): `a_reader_with_two_join_orders_takes_the_one_whose_probes_are_in_place` (with `r`'s
shape, from `u` with `r` read in place by `x`, not from the smaller `v` with a block of `r` made by `y`);
`a_body_reading_a_relation_with_no_shape_is_planned_as_with_no_price`.

Measured, all corpus, pinned, findings identical in every run. With and without the price, interleaved: user CPU
85.94, 87.73, 86.68 s against 85.38, 88.07, 87.66; the strata's CPU 0.27 s less with it. Today's arm against the planned, interleaved: today 86.05, 86.01, 85.89 s,
planned 86.19, 86.37, 85.92 (0.03 to 0.36 s above today's in each pair, 0.18 on average: within the runs' spread, on one
side of it); in sequence, today 85.23 to 85.55, planned 85.82 to 86.27.

Pending: P6, against f72c9f8328 (before AD-015's producer rule).
