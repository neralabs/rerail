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

Pending: P6, against f72c9f8328 (before AD-015's producer rule).
