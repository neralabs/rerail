# AD-015: Every row is recorded in an order, and a scan's runs and probes plan its head's runs

**Status:** decided, 2026-12-02: step 4 of the design "Planned Row Orders"
(https://claude.ai/artifact/UFmeSg2XwNuTaaWgznjszZ, its section "Step 4, as agreed"), after AD-014. Step 4 is not
done: this is its first part.

## The problem

A source said its order as an `Option`, a relation's record of its ranges (`runs::Sorted`) had gaps, and inputs were
loaded in no order: every reader of such rows took them as in none, and the settle sorted what their writers made.
A relation's first order was its readers' choice, made before any writer ran, so a writer whose rows arrive in
another order had them sorted into it. A writer's scan over several recorded runs (a view's: a run a document) had
no planned run at all, nor a walk whose first atom is probed by a key, nor a scan put in its next probe's key order.

## The decision

- **Every row stored is in an order** (`rerail_blocks::order`: `Order`, led by a column or a hash; `Laid`, runs back
  to back, each in its order). Every source says how its rows lie (`Source::laid`, required); there is no value for
  none. A relation's record (`Sorted::laid`) is an error where a row lies in no recorded run.
- **Inputs are written in order by their loaders**: a stored table by `ORDER BY` every column, a SQL input and a
  program's facts sorted where they come in none, each counted at its site (`input load: ...`). A held relation's
  rows record the runs they lie in (`stated_sorted`).
- **Pass 1 (`plan_orders`)**: at a component's open, each relation not yet holding rows is stored in the order its
  writers' rows arrive in (`natural_arrives`, together on what every writer holds), its other columns after.
  `Rel::want` no longer reorders that order, and it is not deferred.
- **A scan over several recorded runs plans a run of the head for each** (`planned_arrives` gives each run's order):
  the walk starts a planned run at the first row of each (`order_part`, a fused chunk ended there first), the class
  reads its scan a window a run.
- **A first atom probed by a key** plans the head's runs from its probe's order (`probed_arrives`), a run a probe, in
  the walk and in the class (`First`). **A scan put in its next probe's key order** (`scan_order`) plans them from
  that order (`scan_by`).

## Measured

`all` corpus, `idc_tree_new`, a Linux farm host, profiling build:

- Findings: identical to 61af181ed8's (a `git archive` tree in its own target, run just before): 0 files differ.
- `RERAIL_ORDER_VERIFY=1`: no row out of its plan's order.
- Rows sorted in no planned run: 8,575,317 (AD-014's run: 10,411,312). In planned runs, merged: 22,642,938
  (14,215,584). A led run's ties put in order (AD-013): 6,532,448 (2,884,782): more runs are planned, and more of
  them led by the first order's leading columns alone.
- Every site: 34,451,570 rows put in order (31,188,925): the inputs' loaders' sorts are counted now, and the ties.

No time is claimed.

What is left of step 4: writers whose plan derives no order (4.5 M rows offered), or one that leads with none of the
head's first order (3.5 M), need the producer to write the order their scan reads (pass 2) or the planner to choose
another driving scan; a class whose first part is a view's (2.3 M) and probes in no order known (1.9 M); the settle's
unplanned path, `Arrives::none`, and `members`.

## Afterwards

- **A led run's ties are put in order whatever else its wave holds.** The settle sorted a led run's ties (AD-013)
  only where every row of the wave came in a planned run; in a wave with other rows, a led stretch of `IN_ORDER` rows
  or more was taken as in order with its ties unsorted. Measured: ties put in order 7,999,915 (6,553,213), every site
  35,931,007 (34,439,132), findings identical. A screened scan is planned from its range as it lies (its rows are
  chosen from it in order); no change measured.
- **A writer whose rows lead with none of its relation's first order writes them sorted** (the plan's item 2): pass 1
  prices each relation's first order by its writers' sorts (each writer's rows as its plan estimates them, by their
  logarithm) and plans every writer whose order leads with none of it to write its run sorted
  (`JoinRule::write_sorted`), counted by relation. Measured: rows sorted in no planned run 4,884,023, the writers'
  planned sorts 8,512,595, every site 40,453,202. A planned run is sorted whole, where the settle merged stretches
  already in order: the next items (another driving scan, the producers' orders, hashed writes) take these down.
- **No first order is left unbuilt** (the plan's item 1): a relation's first order is built at its first wave, its
  columns, where no plan chose them, the sets its probes bind first and the rest as its first rows lie
  (`Rel::choose_first_order`). The relation's set no longer answers in its place (`defer_first`, `probe_whole` and
  `RERAIL_FIRST_ORDER` are gone). Measured: rows sorted in no planned run 3,682,495 (4,884,023), the writers'
  planned sorts 9,429,172 (8,512,595), every site 40,358,517 (40,453,202); findings identical, no row out of its
  plan's order.
- **A writer's planned sort and its planned runs hold in every `Fresh` its walk writes**: a walk deferring its made
  texts (`whole`) and each morsel write into a `Fresh` of their own, which took neither the writer's planned sort
  nor any planned run: their rows were in none. Now the planned sort is carried into each (and kept, as one sorted run,
  where the made texts' atoms replace their deferred values, `map_rows`), and a morsel's range plans its head's runs
  as the walk's range does. Measured: rows sorted in no planned run 2,586,103 (3,682,495), the writers' planned sorts
  11,547,456 (9,429,172), every site 41,381,961 (40,358,517); findings identical, no row out of its plan's order.
- **A class going on from a cut plans its runs from the rows the cut left in place** (decision 0206: those it left
  in the order they lie, a subset of the range's recorded runs); each run starts at its first row's place among them.
  Measured: rows sorted in no planned run 1,606,223 (2,586,103), the writers' planned sorts 12,222,884, every site
  41,218,560; findings identical, no row out of its plan's order.
- **A walk going on from a cut reads the rows it left in place as the range is planned**: where the cut walk read
  its range as it lay, the rows it left lie in the range's recorded runs, and the range's plan holds for them (its
  runs start by row id).
- **A planned run stays known whatever else its wave holds**: a run in the whole first order is recorded as led by
  every column (`led`, `usize::MAX`), as a led run is; rows outside planned runs that come out of order throughout
  mark those rows alone as in no order (`scrambled`), where they marked the whole wave (`lost`) and the planned runs
  in it were sorted again; a morsel's settled rows are a run known in the first order (`absorb`), not a break among
  many; a walk's made texts' atoms put in place (`map_rows`) keep each planned run led by the first order's columns
  before the first made one. Measured: rows sorted in no planned run 928,057 (2,401,778 with the cut's rows planned
  alone, 1,606,223 before them), every site 39,993,520 (41,218,560); findings identical, no row out of its plan's
  order.
- **Morsels read their scan as it lies where its plan derives the head's runs from it** (as the walk does): they put
  it in their next probe's key order (`scan_order`) whatever the plan, and each morsel's rows were in no planned run.
  A morsel's rows listed ascending are planned as the range they lie in, listed in the probe's order by that order
  (`scan_by`). Measured: rows sorted in no planned run 554,009 (928,057), every site 40,153,984; findings identical
  (61af181ed8's run again as the baseline), no row out of its plan's order.
- **A walk over a level's pairs plans its head's runs**: the pairs are in left row order, then right row order
  (`Kernel::Join`), so left rows ascending are the first atom's rows as they lie, and the plan derives the head's
  order from their recorded runs, the right rows for one left row in no order known (`planned_arrives`'s `unknown`).
  Measured: rf_fn_seen_rr_dk's 274,363 rows sorted in no planned run gone; all 545,817; findings identical, no row
  out of its plan's order.
- **A cut records the order of the rows it leaves** (`Rows0::by`: the columns the cut walk put its scan in order on,
  `scan_by`), and the walk going on from it reads them so and plans its head's runs by that order, where it sorted
  them again into its probe's key order, or kept them in the cut's order unplanned. Measured: rows sorted in no
  planned run 274,464 (545,817); findings identical, no row out of its plan's order.
- **A writer planned again (`Reprobe`) has its write planned as at open** (`plan_write`, pass 1's, for each writer):
  its new rule wrote in no planned run where its plan derived no order. Measured: rows sorted in no planned run
  240,800 (274,464); findings identical, no row out of its plan's order.
- **A run whose plan derives no order of its head, or one that leads with none of its first order, is written
  sorted by its writer** (the plan's item 2), each walk's and class's run as its own derivation finds it before any
  row is written, where pass 1 found an order at open (the run's scan lies in other runs than it foresaw). Not taken
  as the scan read as it lies (`OrderCheck::sorted`): the scan is still put in its probe's key order where that
  derives one. Measured: rows sorted in no planned run 164,129 (240,800), the writers' planned sorts 11,877,770;
  findings identical, no row out of its plan's order.
- **A lattice's rows are recorded in an order** (item 1): settled into its first order and folded a key at a time
  in the order the keys came, the rows a fold adds lie in that order where it leads with the keys; else each a run
  of its own. Their deltas were read as in no recorded order. **A class over a level's pairs plans its head's runs**
  as the walk's does. Measured: rows sorted in no planned run 68,870 (164,129); findings identical, no row out of
  its plan's order.
- **A walk's planned runs hold with its made texts' atoms in place**: a plan orders a made column only as a function
  of columns before it in the order, or as one value a run (`arrives`: `deps`, `fixed`), and its atom is a function of
  the same columns; the walk cut each run's lead at the first made column, and a run led by one alone was in no
  order. A class over a level's pairs reads its left rows' runs from the first step (its parts' steps start at the
  second). Measured: rows sorted in no planned run 32,885 (rf_sym_rr_dk's 45,256 gone); findings identical, no row
  out of its plan's order.
- **A first scan narrowed by a range plans its head's runs** (`ranged_order`, `ranged_as_lies`): read through the
  component's order that leads with the range's column (one run over every row), a binding's rows lie in that order,
  a planned run each, in the walk and in the class; read from the range as it lies (no such order), they lie in the
  range's recorded runs, each run's first place found among the binding's ids. Pass 1 takes the ranged scan's order as
  its writer's. Measured: rows sorted in no planned run 5,046 (32,885), the writers' planned sorts 12,653,524, every
  site 40,659,034; findings identical, no row out of its plan's order.
- **A cut's order is carried through the class, and a ranged scan's through the walk's cut**: a class going on from a
  cut whose rows it reads in the order the cut recorded (`Rows0::by`) plans its head from that order, and records it
  again where it cuts (a ranged scan's order where it read through one); the walk's cut records a ranged scan's order.
  **A walk's scan whose plan writes its run sorted is read as it lies where its next probe names no key order**
  (`scan_by`): it was put in an order no plan knew. Measured: rows sorted in no planned run 2,193 to 8,163 across
  runs: what is left differs with where a budget's cuts fall (public_candidate's walk going on from a cut, 0 to
  5,975); findings identical, no row out of its plan's order.
- **A class whose first part is a scan through a block's index plans its head's runs**: a bucket holds its rows in
  id order (`Index::offs`), so a key's rows are some of the relation's as they lie, in its recorded runs; each run's
  first place is found among them where the scan is windowed, and a scan run whole plans where they lie in one run.
  Measured: rows sorted in no planned run 106 (the run before: 2,193); findings identical (61af181ed8's run again as
  the baseline), no row out of its plan's order. Offered in no planned run still: a walk's first atom scanned again
  (import_package_rr_dk, 54,115), another writer of the relation (2,777), a view read through its source (42).
- **A later atom with no key keeps the walk's plan** where it is read in the order the plan takes it in
  (`probe_order`: as it lies in one recorded run, or in no order known): the walk ended the plan at any keyless
  atom entered again, taking it for the first atom scanned again. **A cut's rows kept as it left them** (ascending,
  where its next probe's key order was not taken) are planned as the range is. Measured: rows sorted in no planned
  run 171 (import_package_rr_dk's 54,115 rows offered in no planned run gone; public_candidate's cut, 3,017 sorted
  in the run before, did not fall in the measured run); findings identical, no row out of its plan's order.
- **A cut probe's trial rows are written sorted** (`keep_trial_rows`, O169): collected by the trial in no order its
  plan carried, they were offered to the wave in none; its writer now writes them a run of their own, sorted as
  planned (item 2). Measured: rows sorted in no planned run 43 (171), the writers' planned sorts 12,538,510, every
  site 40,908,799; findings identical, no row out of its plan's order.
- **A class's keyed first scan read through an index's runs plans from its probe's order** (`probed_arrives`, as the
  class reads it), one run. **A view's range is read by its recorded order** (`cands::scan_within` asked `sorted`,
  empty for a view, where `InRel::orders` holds a view's laid runs): a range that lies in its column's order is two
  searches and the rows as they lie, not its source's lookup in no order known. Measured: rows sorted in no planned
  run 0, rows offered in no planned run 0; the writers' planned sorts 12,699,735, every site 40,842,541; findings
  identical, no row out of its plan's order.
- **The settle has no unplanned path**: every row is offered in a run its writer opened, planned (`plan_run`,
  `plan_run_led`) or sorted (`plan_open`); a row offered in none panics. The batch no longer compares rows to find
  where they leave the first order (`unplanned`, `scrambled` and the rule counters go), and a stretch between breaks
  with no run is a panic, not a sort. A wave whose relation was reordered under it (`lost`) is the one batch still
  sorted whole, counted "sorted again"; the corpus has none. The counter "sorted in no planned run" goes. Each
  writer opens its run: the walk and its morsels, a class, SQL seed rows, edge rules; `settle`, `settle_as_came`
  and `absorb` reopen the run the writer had. Measured: rows sorted again 0, the writers' planned sorts 12,025,846;
  findings identical.
- **A relation's record of its runs has no default, and covers every row** (`Sorted::no_rows` for a relation of no
  rows; `Default` goes): a relation frozen with a row in no range panics, naming the relation and its rows
  (`InRel::moved`). A relation given its rows flat (`InRel::from_flat`) records them as they lie (`stated_sorted`, a
  run where a row falls below the one before it), and a kept relation with no sort key the same. `Source::laid` is
  required of every source already (steps 1–3). The block-index tests' rows are recorded in order on column 1, so
  their probe of column 0 is one the recorded order does not serve; a key to a relation's index is given in the
  index's column order, its relation's recorded order where it reads in place. Findings identical.
- **A relation's first order is fixed when it is made, and no reader's key changes it** (`Rel::new` takes the order,
  a permutation of its columns; `order_planned`, `choose_first_order` and `lost` go). A reader's key gives an extra
  order (`want`), never the first; pass 1's probe (`want_planning`) is the one that may lead the first order, before
  any row. A batch's carried order is the first order or none (an empty one: its writer writes its runs sorted);
  `absorb` takes the first batch's and asserts every other's is the same.
- **A class's runs are the rows it made in them**: rows held for their made texts (`MadeHead`) are passed on at each
  binding's run end and each part's start, not at the class's end, where a later run's rows had landed in an
  earlier run's and broken its order (`rf_field_cand`: the merge trusted the runs, and `flow0` lost rows). A ranged
  first scan of an input read through its step's order on the range's column (`index_then`) is planned on that
  order (`ranged_order`), not as it lies (`rf_fn_last_rr_dk`). Under `RERAIL_ORDER_VERIFY` a class's violation names
  its plan, its scan's recorded runs, and its cut's or range's rows where they are out of order. Measured on the
  corpus (release single- and multi-threaded, and a debug build): findings identical, no row out of its plan's
  order.
- **A reader's key that no order answers is an order led by the key's hash** (`Index::hashed`, the user's
  direction of 2026-12-02: "why would we resort rather than make it output a hash on the correct column?"): its
  lead is the key's 64-bit hash (`sorted_hash::hash_key`, the one key hash every index and kernel uses), then the
  key's columns, then the first order's others. Each wave's rows are written into it as into any order
  (`set_delta`); a probe gives its key, the order puts the hash in front (`Index::find`). No order holding rows is
  reordered for a reader (`want`; `Index::reorder` refuses a hash-led order): only the first order, before any row
  (pass 1, `want_planning`), may lead with a reader's key. A hash-led order is the relation's own, never its block's
  directory's (`in_block_orders`); a scan is not sorted for its probes (`scan_by`, `scan_order`), its keys in no
  order of their columns; statistics and leads read its groups of one column's value (`Index::groups_on`). Findings
  identical, no row out of its plan's order (release single-threaded; a debug build). The inputs' orders built at
  first probe (`Csr`) are not yet the producer's.
- **Every planned run is checked as its rows are offered** (`Fresh::offer`, debug builds and `RERAIL_ORDER_VERIFY`):
  each row against the last of its run, on the columns its claim names. The checks had been in the walk's and the
  class's own head rows; the native CPU path (`rf_def_rr_dk` and its readers) opened planned runs with none, and a
  wrong claim there changed the findings with no violation reported. With the check, a spike's wrong claim showed 8
  relations out of order; the tree shows none.
- **Pass 1 prices a led run's ties as a sort of its rows** (the user's decision of 2026-12-03, from the spikes of
  "The settle's planned sorts"): the settle's ties pass costs about as much a row of a led run as a whole sort does
  a row (about 620 instructions each), where pass 1 had priced the ties at one a row against a sort's `log2` rows.
  A lead alone then saves its writer nothing, and a relation keeps its readers' order unless a writer's rows arrive
  in the one chosen. Measured on m3 (`idc_tree_new`, `all`, CPU): relations moved off their readers' order 309 →
  44; the planned sorts don't fall (rows move from ties back to whole sorts), the readers' work does (joins −1.25 G,
  `set_delta` −0.34 G, close's tiering −0.30 G instructions); the run 407.0 / 406.1 G against 408.0 / 407.5 G.
  Findings identical, no row out of its plan's order.
- **A scan's runs are cut where its leading node's document falls, where that gives the head's order whole** (step 1
  of "The settle's planned sorts", the user's choice of 2026-12-03 to read documents, not to rely on how two
  documents' nodes compare). A syntax relation's recorded runs span documents: `Relation::push` starts a run only
  where a row falls below the last. But a document's nodes are one range of cells (`Cells::range`, decision 0724 §9;
  a located node's, those its key leads), so a run in order on a node holds each document's rows back to back.
  `document_starts` cuts such a run where the next document's key is below the last's (a document at a time, its
  rows' end by a binary search): in each run the node's document then does not fall, one value for each node.
  `arrives::of_join_documents` takes the first atom's runs so cut (`Runs::Documents`): that node's document
  (`docof(n, d)`, the item or the view's atom, binding `d` or testing a `d` bound before, as `module_names`'
  `raw_module_name(w, d, n), docof(w, d)`) is fixed, in order first or after the node. A fixed column in an order is
  passed over (`Arrives::holds`): it orders nothing. Not where a keyed batch puts the bindings in order (a batch may
  span documents), nor in a join that reads no `docof`. `planned_arrives` takes the cut runs where they hold the
  head's first order whole and the runs as they lie do not; a view's scan through a block's index is cut only where
  it is windowed. Pass 1 takes that order (`natural_arrives`), with a candidate of a writer's fixed columns first.
  A merge of pieces joins neighbours in order as they lie (`runs::joined`, a comparison a piece). Measured on m3
  (`idc_tree_new`, `all`, CPU, two runs a side): rows sorted whole 5,396,140 → 4,881,383, their span 3.37 → 3.15 G
  instructions, ties unchanged; the run 405.4 / 405.1 G against 407.4 / 405.7 G. Findings identical (CSV rows), no
  row out of its plan's order. Cutting at every document, and wherever a cut lengthened a lead, were measured first:
  the class's window a run (`run_site`) cost 0.74 G more, the merge of the pieces 0.72 G (before `joined`), short
  ties 0.24 G, and the run gained nothing.
- **Measured, not taken: a keyed relation read at any document as in order past its document** (step 1's B: "a
  stored relation's leading column, read with `_`"). A rule of another relation reads a keyed relation (decision 0729
  rule 2, `R_rr_dk`) at any document: `inventory_start(n, x) :- rr_any_inv_0_2_rr_dk(_, n, x)`. Each document's rows
  are in order past the document, so the scan's run is one run on the rest wherever no document's first row is below
  the last's, and is cut where one is (sound for any rows). Measured on m3 (`idc_tree_new`, `all`, two runs a side),
  findings identical, no row out of its plan's order: cut and merged, rows sorted whole 4,881,390 → 4,708,252 but the
  merge of the cut runs 1.13 → 1.81 G, the run 405.2 / 407.2 G against 405.3 / 405.0 G; taken only where a range
  stays one run, rows sorted whole 4,881,386 → 4,909,540, the run 405.9 / 406.1 G against 405.5 / 406.1 G. The
  corpus's nodes are a chunk's cells, whose documents' ranges do not rise with the documents' keys, so a keyed
  relation in order on its key is seldom in order on its nodes past it: its runs were short, and pass 1's candidate
  of the order past the key moved relations off their readers' for none. Kept outside the tree
  (`tmp/ab-spike/keyed-cut-b.patch`).
- **Measured, not taken: a writer's genuine reorders written in an order led by the key's hash** (step 4 of "The
  settle's planned sorts", the user's direction of 2026-12-02 for a writer: "why would we resort rather than make it
  output a hash on the correct column?"). The writers whose head leads with a value a probe binds, or a recursion's
  new end (C3: `flowd`, `reach_edges`, `annotation_names`, `py_want`, `resolved_names`, `module_names`, `flow0`;
  about 1.3 M rows sorted whole on `idc_tree_new` over `all`). Join order gives them a lead, not the whole order,
  and since pass 1 prices ties as a sort a lead saves nothing; the producer already writes its readers' orders. A
  relation's first order is its dedup order on every column (`held_sorted`), so a writer's rows are put in a full
  order whatever its readers probe by, and a hash-led one changes the key, not the work. Measured (m3, two runs a
  side, findings identical, no row out of its plan's order): a lab sort of 200 K rows, 570-600 instructions a row by
  value, 93-192 placed by a hash's top bits; in the settle, the same runs each placed by a hash as a discarded copy
  beside today's sort, 435 instructions a row against 645 (2.12 against 3.15 G for 4.88 M rows), most of a row's cost
  being its values read through the slots, which any order pays. A least-significant-digit radix value sort lost
  (the whole sorts 3.15 to 3.77 G: the settle's runs are short). The ceiling for C3 is about 0.27 G (0.07% of the
  run), for every whole-sorted relation about 1.0 G, at the price of a hash-led first order in the dedup test, the
  settle's merge, tiering, `first_order`'s readers and the outputs, which refuse one today, and of readers' scans in
  value order. Kept outside the tree (`tmp/ab-spike/step4-hash-spike.patch`).
- **A class whose head makes texts starts each planned run where its rows start** (`HeadState::plan_run_led`): its
  rows are held until their texts are interned (`MadeHead`), and a run started while they were held started before
  any of them, at the head's first row, so the runs of a scan's recorded parts were taken as one, in the first
  part's order. Each start is now noted at its first held row, and the held rows are offered a run at a time
  (`HeadState::settle`). Found by the document rules' test programs (`rr_probe_*_rr_dk`: a scan of `dc_key`, a row
  a run, making node texts).

- **A producer writes the orders its readers asked for in an earlier chunk** (the user's direction of 2026-12-02:
  "wire the orders through the earlier plans first"; it overrides decision 0706 E5's "an order is wanted by its plan,
  not by an earlier chunk's use"): a reader whose key no kept order answers, building one at its open (`made_index`
  paths 10 and 11), notes the key as its plan's (`ReadKeys`, one per run); at the next chunk's open, each relation
  holding no row takes those keys before its rows (`written_for_readers`, `want_planning`), so its producer writes an
  order serving each, and its readers read it (path 2). A join's head order stops at an atom that can give one
  binding again (one binding a `_` column: `arrives::of_join`'s `closed`), so a later probe's rows for it, read
  again, are not taken as ordering the head (the class `pn_rf_mlive_n_rr_dk`, whose rows broke its plan's order).
  A probe of a hash-led order starts each run's search where its hash lies by value (`Index::hash_guess`).
  Measured (profiling build, a Linux farm host, two runs each against `git archive` of f72c9f8328): orders built at
  open (path 10) 4,482 → 312, their time 2,154 → 581 ms; findings identical (release single- and multi-threaded, a
  debug build), no row out of its plan's order. Join rows' CPU rose, 57.1–58.0 s → 60.9–61.5 s, in "engine run
  (joins)" own time: not yet explained.

- **A hash-led order holds its rows' hashes, 32 bits a row by row id** (`Index::hashes`, `row_hash`): each row's key
  hashed once as its row is ordered, read by every sort, merge, fence and search (`HashLed`), not hashed again at
  each comparison; trimmed to its rows when the relation freezes. 32 bits suffice: keys sharing them are ordered by
  their columns, which follow. Measured, the cost of the producers' orders (one build, `RERAIL_READ_KEYS=off`
  against on, two profiles each, a Linux farm host): join rows 57.6–58.0 s off, 61.3–61.6 s on. Of the rise: the
  orders' writes 1.35 s (6,822 waves' runs, about 61 ns a row; 22 M rows over about 30 relations, `RERAIL_HASH_ORDERS`),
  against 1.35 s of open builds saved; their probes slower than the block's hash table they replace
  (`rf_bind_rr_dk` by (0, 2, 3): 351 ns a probe off, 758–778 on, 659 with the held hashes); the rest spread over walks
  (+1.3 s), head rows (+0.6 s) and untagged work. The lab `runs::tests::hash_led_order_costs` (1.3 M rows, 64 waves):
  an order led by the key's columns 39 ns a row written, 43 merged, 74 a probe; led by the hash 33, 81, 213 before
  the held hashes, 42, 70, 201 after: a hash order's rows and probes land anywhere in it, a key-led one's near the last.

## Tests

- `a_waves_planned_runs_are_merged_not_sorted` (`setfix.rs`, renamed from decision 0187's
  `a_waves_rows_in_order_are_merged_not_sorted`): planned runs in the first order and runs their writer sorts
  between, with repeats and held rows, leave the relation as one sorted run would.

- `plan::tests::a_reader_of_the_producers_arrival_order_builds_no_index_and_sorts_nothing`: the producer alone sorts
  nothing, a reader of its arrival order builds no index.
- `block_index_tests::a_probe_skips_the_dead_rows_of_the_blocks_index`: a held relation's index on its first column is
  its recorded order.
- Every walk and class run in a debug build checks each head row against its planned run's order.
- `posted_tests::a_planned_runs_rows_are_checked_against_its_claim_as_offered`: a row offered out of its run's claim
  fails as it is offered.
- `order_at_close_tests::a_lead_that_leaves_ties_does_not_move_a_relation_off_its_readers_order`: a writer led by
  column 0 alone leaves its relation in its reader's order `[1, 0]`.
- `arrives::tests::a_scans_runs_cut_by_document_fix_its_leading_nodes_document`: `docof` of the scan's leading node,
  item or view atom, is fixed in a run cut by document; not without a document in the head, off the lead, or batched.
- `order_at_close_tests::a_heads_document_of_its_scans_node_cuts_its_runs_by_document`: `head d n x :- in(n, x),
  docof(n, d)` over three documents in one run keeps its reader's order `(d, n, x)`, no row put in order, by the walk
  and the class; `a_runs_rows_are_cut_where_their_documents_key_falls`: the cuts.
- `runs::tests::pieces_in_order_are_joined_not_merged`: pieces that come in order compare once a piece and move nothing.
- `order_at_close_tests::a_made_heads_held_rows_start_their_planned_runs_in_place`: a class making a text over an
  input in five runs writes five planned runs, its rows in order and recorded so.
- `block_index_tests::a_readers_key_is_written_by_the_next_chunks_producer_and_read_by_both_strata`: the first chunk's
  reader builds an order and notes its key; the next chunk's producer writes it, and two readers read it, building none.
- `arrives::tests::a_binding_given_again_ends_the_order_at_its_atom`: a scan skipping a column ends the head's order
  at its own; an atom binding nothing does not.
- `runs::tests::a_hash_led_order_finds_each_keys_rows_by_its_hash`.
- `posted_tests::indexes_are_orders_shared_by_a_maintained_relation`: a frozen hash-led order holds under 9.5 bytes a
  row (its hashes 4).
