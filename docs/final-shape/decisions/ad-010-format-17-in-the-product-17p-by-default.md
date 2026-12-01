# AD-010: Format 17 in the product, switchable, 17p by default; GPUs write format 17

Status: built (2026-12-01), but for the GPU's writer (below).

## Intro

Format 17 (AD-002 to AD-009) was built and read in the tape crate and the lab, and the product wrote, stored and read
formats 16 and 16z alone. The plan for hooking it in was the page "Format 17 Hookup Plan"
(https://claude.ai/artifact/TrqmrRM3QkAHJanfSisnQx). It asked for two decisions, and the user (2026-12-01) took them:

> 1. make it switchable, default 17p.
> 2. GPUs write format 17

## Decision

### 1. The run's format: `RERAIL_TAPE`, 17p by default

`Format` (lang `tape/formats.rs`) is `F16`, `F16Z` or `F17(Holds)`. `RERAIL_TAPE` takes `17p` (the default), `17`,
`17l`, `17b`, `16` and `16z`; another value stops the run. The store's key is the same for every format (AD-001): a
run reads each stored tape in the format its writer chose, by its magic, so a store written by a run of 16 is read by
a run of 17p and the other way.

A run of format 17 makes each document's home from its writer's format 16 home, its presence and auxiliary index
included (`g17_with`), at a cache line (`Tape17::aligned`), in `TapeImage::written_16`. That is one pass over the home
at write time, on the CPU, where every writer of the product runs. The pass reads no parent, place or line by a
search: the subtrees open around a node, each with its named children so far, give its parent and place, and its
start's line moves on along the newline index (starts only rise in preorder); its end lines take the start lines it
found. Measured by the lab's `g17_with` row (`tape_lab --profile profiling`, one C file of 979 nodes, this Mac at a load
of about 40, the faster of two runs), ns a node:

| variant | a search a read | one pass |
|---|---|---|
| 17p | 42.1 | 14.3 |
| 17 | 135.0 | 49.6 |
| 17b | 26.8 | 14.7 |

A writer that writes 17 directly would save the rest of this pass. It is not built: the writer is one writer in
Rust, CLIF and UKL, held to the same bytes, and the pass is now the cost of reading the 16 home once.

### 2. Every reader reads format 17

- **Rust**: `AnyTape::F17` and `with_tape!`'s arm, so every reader generic over the tape takes 17;
  `view_reads::Tape::new` sends a view of format 17 to `Tape::F17`, and refuses a format it does not know.
- **Engine**: `Held::F17` (a `Tape17` holding its home in place: no copy into lines), its line index
  (`lines::Index::F17`), a stored tape read back by its magic (`TapeImage::sixteen`), a stored presence read from a 17
  header (`StoredPresence`), rr's line reads by the held line groups, and a stored 17 tape admitted into a device slab
  and read there in place (`resident::Stored::F17`).
- **JIT (CLIF)**: the reads whose answer format 17 lays out apart (size, number, start and end as stated, length,
  start_next, parent, place) have bodies of their own (`f17_*`), picked by the view's format at the read's entry;
  the side lists are one cold read (`tape_f17_side`). Lines and presence are format 16's.
- **Device (UKL)**: `<ukl/reads/tape_f17.h>`, by hand (decision 0524), the same reads; the public reads and the
  generated view reads send a format 17 view to them. The label passes read a format 17 node's parent in one read.

### 3. The engine uses what format 17 holds

- **Lines**: a node's line is its held line where its tape holds line groups (17, 17l): the views' `line` and `Loc`
  reads (`Tape::held_line`; not for a span placed in a host), the facts' `start_line` and the first syntax error's
  line. Else the newline index, as before. (The lab, AD-009: a node's line 44.4 → 6.28 ns.)
- **Places**: the views' `place_by` and the JIT's and device's `tape_place` read the held place first (17p, 17).
- **Parents in order**: `TapeDoc::transducer_each_parent` replaces the iterator `transducer_parents`: the format
  dispatched once, then the tape's own `each_parent` (format 17's stored steps, a group at a time). Its callers: the
  packed syntax columns (rules, d_relational), the workspace's facts, the transducer's child sets and the label
  passes' nesting bound. (The lab: 4.63 → 1.44 ns a node.)
- **Kinds**: the engine's kind selection already took `match_groups(_in)` (AD-009).
- **Formats tested**: every `F16Z_FORMAT` test is "16z sets up its cache, else read in place", right for 17. The
  Metal backend's `reads_z` no longer builds 16z's reads for a batch of 17 tapes alone.

### 4. GPUs write format 17

The user's requirement for every tape the GPU writes. No GPU tape writer runs on this branch: JSON's tier 2 on the
device (`<ukl/t2_phases.h>`, decision 0726) was deleted at 2ca1c112ad, and the device's ops writer (`<ukl/writer.h>`)
runs only in the tape crate's replay test. The requirement holds for the device writer when it is built again.

## Tests

- `format_17_groups_read_as_format_16` (tape_format): `AnyTape`'s reads, and the JIT's reads of all four variants,
  against format 16's.
- `the_device_reads_read_every_node_as_the_crate_does` (tape_format, Metal): every node of a format 17 tape through
  `tape.h` and `tape_z.h` on the device.
- `the_tape_headers_constants_are_the_views` (clif): `tape_common.h`'s format 17 constants are `rerail_reads`'.
- `Format::ALL` holds 17p and 17: `the_clif_reads_read_every_format_as_the_document_does` and the slabs' placement
  take them. `no_intermediate_tape` and `the_cursor_walk_writes_each_format_directly`: every parser writes the run's
  17p. `a_run_reads_the_tapes_another_formats_run_stored`: 16 and 17p both ways, 17 by 16z.
  `a_stored_tape_holds_the_presence_its_writer_made`: 17p's.
- The label kernels' Rust made again from their source; `the_label_passes_parents_are_the_hosts`.
