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
- **A read's price is its make and its probes over a chunk**: the make a row (and a distinct value for bitmaps), a
  probe, and each row found past a probe's first. The prices are measured, not guessed
  (`block_index_tests::every_forms_make_and_probe_costs`, the profiling profile on a Linux farm host, 1.1 M rows of 4
  columns shaped as `rf_bind_rr_dk`'s, keys of 1 to 3 columns):

  | form | make, a row | probe of a one-row key | a row found |
  |---|---|---|---|
  | in place | 0 | 120 to 140 ns | 10 to 18 ns |
  | block hash index | 32 ns a column (32, 61, 95) | 165 to 230 ns | 31 ns |
  | order made ahead | 32 ns (one column), 134 (more) | 120 to 140 ns | 10 to 18 ns |
  | order written each wave, led by the key | 35 to 60 ns | 170 to 210 ns | 10 to 18 ns |
  | order written each wave, led by its hash | 66 to 98 ns | 245 to 330 ns | 10 to 18 ns |
  | value bitmaps | 31 ns a column, 330 a distinct value | 220 to 450 ns | 26 to 44 ns |

  Probes in key order and at random are within 10% of each other in every form, so a read is not priced by its
  probes' order. An order led by the key's columns costs less to write and to probe than one led by its hash in
  every case measured, so the planner does not choose the hash-led one; it stays an option.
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

- `logic_core::access::tests`: a reader of the order its rows lie in reads in place; a reader probing fewer keys
  than its rows has the producer write an order by its key, never a hash-led one; one probing more has an order made
  for it, as has a one-column key; a relation no producer writes is read by a block hash index, or by bitmaps where
  its key's columns have few values and it is probed rarely; the chosen form costs no more than today's, over a grid
  of reads.
- `block_index_tests::a_reads_form_is_planned_from_the_earlier_chunks_and_written_by_its_producer`: the first chunk's
  read is today's shape; the next chunk's producer writes the order the recorded read chose, read by two strata,
  every key's rows found; a read probing ten times its rows gets an order made ahead, and the producer writes none.
- `bitmaps::tests::a_columns_bitmaps_find_each_values_rows_and_two_intersect`.

## Measured on the all corpus

Pending: P6, against f72c9f8328 (before AD-015's producer rule).
