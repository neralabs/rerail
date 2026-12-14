# 0724. Join classes read the data in place; the join programs are deleted

Status: decided (2026-11-29), by the user: "Option 1, and that should also happen for Metal, which should read the
data in place. The \"join programs\" are fucking wrong, they were always supposed to read the data in place, and
never to transform it on the CPU with 10x the amount of work than the actual GPU kernel. I want the \"join programs\"
FUCKING DELETED and the classes implementable DIRECTLY on the GPU with NO conversion." Earlier the same day: "they are
supposed to adapt to the EXACT shape that the data comes in, reading it directly in the input format. Not to
transform it."

Reverses the user decision of 2026-11-27 recorded at `placement::host_joins` (the join program as the CPU's join
engine). Supersedes the device site of the design "Drop-in Join Classes" (the class job inside the join program, its
stages encoded "exactly as today"), which kept the conversion this decision removes. Holds decisions 0353 (blocks
never copied), "tape read in place" and "slabs: host blocks, device-compatible".

## Intro

A join class is generated code for one join shape. It reads a join's inputs as the store holds them (its relations'
block parts, their indexes, the atoms) and writes the head's rows into the store. The join programs
(`rerail_ukl_rust::join_program` on the CPU, the Metal join program) did not: each run's inputs were encoded into a
batch, uploaded, sorted, run as stages, and its rows decoded back into the store. On the small corpus that host work
(encode 368 ms CPU, decode 75 ms) was larger than the joins themselves, and setfix's plain walk beat the program on
the CPU (8.7 s against 10.3 s process CPU).

## What is decided

1. **CPU.** A stratum bound to the CPU runs at setfix's site, its rules' classes called where the walk is, over
   `store.rels` as they lie, their rows offered through `Fresh`. No encoding, uploads, sorts or decoding. A shape with
   no class is work to close (its parts built), not a reason to keep another route.
2. **Metal.** The classes are implementable directly on the GPU: generated kernels per shape that read the same blocks
   in place (shared memory: the slabs are host blocks, device-compatible), probe the relations' own indexes, and write
   the head's rows where the store reads them. No conversion on the CPU before or after a launch.
3. **The join programs are deleted**: the CPU's (`join_program`, its class items and class jobs, `host_joins`,
   `RERAIL_CPU_JOINS`, `RERAIL_CLASS_ITEM`, `RERAIL_JOIN_CLASSES`) and the Metal one with its batch encode, uploads,
   sorts and decode, each removed whole once nothing runs it.

## Order of work

1. CPU: setfix with its classes is the CPU's join engine; every refused shape gets its class (`rr_node_text_any` and
   views a range narrows, the chains not built, `let` and `to_string`, `sql_instr`, regex tests, string joins), each
   held to the walk by check mode on the corpora.
2. The CPU join program and its class items removed.
3. The GPU classes' design, as a page: the block layouts a kernel reads in place, the indexes it probes, where its
   rows go, launches per stratum.
4. The GPU classes built; the Metal join program removed.

## Progress

- Step 1 (2026-11-30): setfix's classes are on by default at its site; the CPU binding never places a stratum on a
  device program; whole-key probes of a key a column read the relation's sorted hash (`Form::Hashed`).
- Step 2 (2026-11-30): `rerail_ukl_rust::join_program` is deleted, with its class items, the Metal class jobs
  (`class_item`, `ClassRecord`, `PK_CLASS_*`), `join_classes::item`, the host layer (`shared::on_host`,
  `host_layer`, the inline CPU queue, `host_program_with`) and the switches `RERAIL_CPU_JOINS`,
  `RERAIL_CLASS_ITEM`, `RERAIL_JOIN_CLASSES`. The CPU device refuses the join program
  (`metal_join::available` is false on it). The join lab keeps the Metal and scalar engines and the generator; the
  program's record layout it reads is its own (`join_lab::layout`) until step 4.
- Step 3 (2026-11-30): the GPU classes' design, as a page ("GPU Join Classes").
- Step 4, the parts that read relations (2026-11-30): `join_classes/src/parts.uglykl` holds the device's `Scan`,
  `Filter`, `Map`, `Pass`, `Probe`, `Semi`, `Anti` and `Emit`, each the CPU part of its name over a binding a lane,
  reading relations and their hashed indexes where their blocks lie (`clif_rel_*`) and writing the head's rows into
  the head's block (`Rows.len` claimed, `clif_rows_put`, `needed` past the reserve). `join-lab gen-classes` writes
  `classes.uglykl` beside `classes.rs`, from the same chains: a kernel a chain of those parts, its phases ended by
  probes, each phase's queue claimed by a threadgroup's prefix sum, the phases one chain of dispatches (decision 0674).
  `join_classes::device` holds the records (`ClassPart`) and the run, which launches again only to grow a queue or the
  head. Tests: `Scan, Filter`, `Scan, Semi, Filter` and `Scan, Probe, Probe, Anti` on Metal, each the CPU class's
  rows, each part's rows out (the kernel's own counts) its CPU part's.
- Step 4, the head's rows distinct and new (2026-11-30): each chain's last phase takes the emit's rows from its
  queue, keeps the first of each set of equal rows (a table of item places taken by compare and swap: no lock, no
  wait) less those the head's relation holds already (its index of every column probed where it lies), and writes
  them into the head's block. So the head's relation is distinct and new, as `Fresh::place` takes a lot. Test: `Scan,
  Map` of 5,000 rows, 35 distinct, 4 held: 31 written.
- Step 4, `Agg` (2026-11-30): the device's aggregate folds a binding's matches (a count, a sum, the least, the most)
  as the CPU's does, bound or tested; a sum past 64 bits sets the run's `over`. 128 of the catalogue's chains have a
  kernel. Test: each fold bound and a count tested, each the CPU class's rows.
- Step 4, strata on the classes (2026-11-30): setfix's device run tries a stratum's rules as join classes first
  (`setfix::device_class`, `device::classes`): a stratum whose every live rule has a device form runs on them, the
  rest on the join program, why recorded (`Report::classes_refused`). A stratum is one launch
  (`join_classes::device::run_stratum`): its rules' chains one after another in one pass (`Pass::chain_on`), each
  rule its control words and queues (one buffer, `CTL_QBASE`), a head's rules sharing its distinct table, whose slots
  hold rows by their place in those queues, so a head's rows are distinct across its rules. Each head's rows go into a
  relation of its own (`Part::for_writes`), less the rows it holds (their every-column index found or built), the lot
  the store takes. Forms beyond the first: a range only narrows (the class's filter applies the comparison); a probe
  or aggregate of no keys reads every row; a first atom keyed by constants is the scan of their bucket; a head's
  columns may be constants. Room: heads and queues start at the rules' guessed rows (a scan's where nothing fans out,
  else the planner's estimates); a relaunch grows them. Test: `strata_the_join_classes_run_are_the_cpus_rows`, thirteen
  rules of the first device test's kinds, alone and as one stratum, head empty and holding rows: each ran as its class
  (`Report::classes`), rows the CPU's; one launch without fan-out, two with (one room retry).
- Step 4, recursive strata (2026-11-30): a recursive component runs its rounds on the classes, many rounds a launch
  (`join_classes::device::run_rounds`). A launch: the heads' maps of the rows they have (`class_maps`), then round
  after round of the component's rules' chains (the seeds the first round, the delta rules after), a gate kernel
  between two (`class_gate`): it zeroes the distinct tables and the delta maps' half the round read, checks every
  queue and head against its room, advances each head's rows (`n`, `lo`: its delta `lo..n`), and sizes the next
  round's first phases from them, none once a round made no rows (the fixpoint) or a room was past (the launch's later
  rounds do nothing; the host grows that room and launches again from the round it stopped at). A part over a head
  (`ClassPart::over_head`) reads its delta or its rows so far by the round's words; a keyed one walks a map of the
  head's rows (open addressing, a row plus one a slot) from its keys' slot to the first empty one, rows outside its
  range skipped: a delta's map is two, a round's delta in one while the round's emits fill the other, so a delta probe
  reads the delta alone. Each head's every-column map keeps its rows distinct across rounds (`cp_distinct`). A launch
  runs 32 rounds first, more after (to 256). Setfix's classes name heads through `CompRows` (`head`, `map`);
  `fixpoint_classes` makes every rule's class once (a rule with none: the component is the CPU's, before any launch),
  places each head's rows as they lie, each with its round where the head keeps levels (the seeds' 1, as the CPU's),
  and hands the component back after a narrow seed round (decision 0657's `narrow_work`: a first launch of one round).
  Tests: `a_closures_rounds_on_the_device_are_its_rows` (join classes: a path of 40 edges in 26 rounds, one launch;
  of 220 in 134 rounds, three launches, a head grown at a stop; each row once, both delta rules' rows into their
  emits, one through the head's map), and setfix's device module: the closure's fixpoint the CPU's in at most two
  launches (`a_recursive_stratum_on_the_device_is_the_cpus_fixpoint`), its levels the CPU's
  (`a_leveled_recursion_on_the_device_has_the_cpus_levels`), its hand-back, a set head's map past half full. The
  program's own room tests went with recursive strata leaving it: its budget's and arena's relaunches
  (`a_stratum_is_one_launch_and_its_budgets_relaunches`), its rooms mapped in one program
  (`a_recursive_components_rooms_are_mapped_as_its_rounds_reach_them`, and the leveled test's `RERAIL_ROOMS_MAPPED`
  half), and its captures (`a_launch_captured_names_its_shapes_and_regions`).
- Step 4, waves (2026-11-30): a class stratum placed on the device joins its level's wave (decision 0386) as a
  program stratum does: its launch encoded into the wave's batch (`Batch::class_pass`, committed with it), its
  ticket parked (`submit_classes`), and once the wave is flushed, its launch read (`join_classes::device::Launch`:
  `new`, `encode` into any pass, `after`), launched again on its own where a room ran past, its heads' rows placed
  (`resume_classes`). The wave's class launches count among its launches, which its first program stratum's report
  holds. The three wave tests pass. `text_functions_on_the_device_are_the_cpus` breaks its one-launch check in some
  parallel runs of the module: its text stratum, on the join program, splits into submissions under the Metal budget
  the other tests hold (seven programs); it passes alone.
- Step 4, texts (2026-11-30): `MadeText`, `TextIs` and `TextOp` on the device (`parts.uglykl`'s `cp_made_text`,
  `cp_text_op`), a lane a binding, as the CPU's parts at a site of atoms' ids (`Book::of_ids`: a value no atom is reads
  as no text, nothing flagged). Symbols are read where the atoms blocks hold them, through an atoms directory for the
  device (`join_classes::device::Atoms`, the program's `DevAtoms` moved: setfix's `DeviceClass::texts` asks for one).
  A made text goes into the launch's arena (a buffer each kernel binds; its count says how much it wanted), its value
  its place there: no head holds one and no probe is keyed by one (`made_readers`), so a content need not be one
  value. Found among the atoms, by the store's hash (`cp_store_hash`, moved from the program), it is the atom.
  Past the arena's room, a stratum's launch runs again with it twice what it wanted; a recursive component's gate
  stops the round (and empties the arena between rounds). Tests: join classes'
  `texts_made_and_compared_on_the_device_are_the_cpus` (cats dotted and not, found, digits, between, a replacement,
  a set's test: the CPU's rows, each case's parts keeping some rows and dropping others), and setfix's device module:
  a bound pattern holding the set separator is a set on the classes, as on the CPU
  (`a_bound_pattern_holding_the_set_separator_is_a_set_on_the_classes`; it tested the program's switch to the host,
  which the class has no need of).
- Step 4, inputs of dead rows (2026-11-30): an input's dead rows lie marked in a kills delta of it (`InBlock::dead`,
  the program's `r_dead`), so a part's record names that relation (`ClassPart::kills`, `killed`), whose bits its scan
  and its probes (`cp_holds`) skip a row by; an emit's names the held rows' kills, so a held row that is dead is
  written again (before, the distinct check read the held relation's own bits, and a head whose held rows had kills
  missed the rows killed since). Test: `an_inputs_dead_rows_are_none_of_its_rows` (join classes). `Witness` needs no
  device form: the device runs the class of the form that collects (`Plan::all`), where a witness's steps are its
  probes, semi- and anti-joins, the head's distinct phase taking its rows once; the witness is the offering walk's.
- Step 4, text tests (2026-11-30): a `Func` of setfix's `TextPart::Test` (a test of constant patterns) is
  `cp_func`: its table (`text::table`, made once into the automata block, which each kernel binds as `autos`) walked
  over its subject, a symbol or a made text, a lane a text. A symbol's verdict is read from and kept in the store's
  one rolling cache (decision 0478 step 2d, `vc`, bound at the cache's offset in its block) by the test's id: the
  lanes of a group sharing an entry look it up one after another, as the program's did, so none spins on another's
  making it. Tests: join classes' `a_text_test_on_the_device_walks_its_table` (a table built by hand, over a symbol
  and a dotted cat), and the device module's `a_text_test_on_the_device_shares_its_verdicts_with_the_cpu`, now
  asserting its stratum ran as its class: a verdict the CPU kept is the one taken, and those the class made are the
  CPU's after.
- Step 4, text functions and made heads (2026-11-30): a `Func` of setfix's `TextPart::Func` is `cp_func` too, by
  `caps::device_fn`: a function of texts to a text (`cp_fn_text`: head, dir, substr, slice, the SQL substr, ASCII
  lower and upper, the package's parent, the trims; the program's `TEXTFN_*` numbering) or to a number
  (`cp_fn_num`: compare, length, instr). A text function over a symbol, or over a kept chain's text, keeps its text
  in the store's one rolling cache by the chain's id (`text::automata::text_functions`, `setfix::kept_text`'s
  naming), so the CPU and the device find each other's. A head's made texts (`Plan::made_head`) and a joined head
  (`Term::Cat`, a trailing `MadeText`) are made into the launch's arena, each kept one value there (`cp_canon`: a
  table of the arena's texts, a full table a relaunch); the emit's `cp_head_texts` takes a found one's atom, and the
  host names the rest once the run is done (`name_texts`, `Report::made`). A held cat that is read as a text past
  its holder is made, not held. A recursive head of made texts is refused for now (its rounds would read the texts
  as symbols before they are named). The class runs record each step's counts as the CPU's class does
  (`DeviceClass::step_counts`, from `step_outs`' rule): each part's rows out, and a scan's, a probe's or a filter's
  passed counts (`cp_passed`, `CTL_PASSED`: its matches, then each passed bit's rows). Tests: the device module's
  `text_tests_on_the_device_are_the_cpus` (each rule its class; texts made on the device; its rows and counts per
  step the CPU's), and its kept-texts and verdict tests now asserting their classes.
- Step 4, still to build: device forms of views (read in place through their directories, `vread`, by their own
  indexes: a view kind is a view not in a block), `NodeText`, the other `Func` forms (Unicode lower, the regex
  replacement and extraction, `StrJoin`); lattice heads of recursive components; recursive heads of made texts; the generator named from `setfix::join_shape_parts`; the index builds (`ix_*`) out of
  `join_stages.uglykl`; then the program deleted.
- 2026-12-02, a chain's far base read by block and offset (decision 0353 step 6 on the device): a relation whose
  first rows lie in another block (`Rows::links`: an export's first batch's rows, or a kept relation; `Part::far_link`:
  an index beside a full directory) has one far link, in its own block, which names its base by the base's block's
  descriptor and offset (`try_link` fills `base_block`, as `try_continue_far` does for a trace's layer, and
  `base_block_at`, the block's first byte's offset in the memory its descriptor names: a lease of a region begins
  inside it). Every device read of such a relation reads the link (`<ukl/rel_far.h>`): ids below its `base_rows` are
  the base's, read from its block's first byte (`ukl_far_block`, resolved among the launch's bound blocks, `ukl_ref`)
  at its offset there (`ukl_far_off`), the rest its own block's; each read the generated `clif_rel_get`, its far
  argument 0. A read from the base's descriptor's own address read nothing of the chunks below it in its block (their
  offsets wrap in 32 bits): the first 496 rows of a 3,000-row base. The kernels had passed `clif_rel_get` the two blocks' address difference, which its reads hold in 32
  bits: a far block below or 4 GB past the relation's read the relation's own block, and `all`'s cross-file
  `export_names` lost its first batch's rows on Metal (2,307 rows of 7,798; 16,039 findings of 14,668). The batch
  stages (`RelB`, `Job::rf`/`wf` now the link's reference), the classes (`ClassPart::flink`, `RuleRun::fars`, the far
  block bound among the launch's; `class_index`'s `IW_FLINK`) and the column statistics (`StatCol::Device::link`)
  read it so. Tests: `join_classes`' `a_probe_of_a_relation_through_its_far_base_finds_every_row` (the far block made
  before and after the link's), `rerail-clif`'s `rel_far_offsets_are_the_relations`, `device_metal`'s
  `the_device_reads_a_chain_through_its_far_base` and `an_index_past_a_full_directory_goes_in_a_block_beside`. `all`
  on Metal: 14,668 findings, every relation's rows the CPU's.
