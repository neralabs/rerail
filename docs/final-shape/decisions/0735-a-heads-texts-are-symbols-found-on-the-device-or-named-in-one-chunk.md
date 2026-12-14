# 0735: A head's texts become symbols on the device, or are named by the host in one program per chunk

Status: both built (2026-11-29), for comparison; the choice between them is the user's. Asked by the user: "rather
than back it out, I want you to propose a better solution", then "If the better shape is two launches, then try it,
all I would ask is that the work be done in a chunk, not a new launch for each and every stratum", and "take it to
the point where we can compare two viable solutions". Follows 0659 (canonical arenas), 0603 and 0648 (the one-launch
check, room growth) and 0310 (the reads written once).

## The problem

A rule's head can make a text: a `cat(...)` or a slot that holds a string built by an earlier step. On the device
such a text is first written into the run's arena, a buffer of bytes. Its value in a row is an *arena value*:
`i64::MIN | offset << 24 | length`, a negative number that says where the bytes are.

Everywhere else in the engine a text is a *symbol*: an atom id (0 or more), interned once in the run's `Atoms`, so
two equal texts have the same value and a join can compare them as integers. A head's rows are kept in a relation
that other strata and other runs read, so its texts must be symbols before the rows go there.

Until now `complete` did this on the host, row by row, after the stratum's program had run: it read each row back,
named each arena value (`node_atom`, `intern_all`), checked the relation (`rel.contains`) and added the row
(`fresh.add`). On `all` (m3, the CPU device) this took 1.5 s, and 0.8 s more went to `encode_levels`.

The *one-launch check* (`one_launch`, test-hooks only, 0603 and 0648) asserts that a component's strata run as one
device program, not one per stratum: it exists to stop work being split into many small launches. Naming texts on
the host between two programs breaks that, so either the naming moves into the program or the second program must
be shared by a whole chunk of strata.

## Solution A: the host names, then one more program per chunk ("named")

1. The stratum's program runs as before and leaves its head rows, with arena values, in the run's `uniq` table.
2. The host names the texts in place in that table (`Table::rewrite`, `name_texts`, `text_symbols`): each arena value
   is replaced by its atom. Nothing is copied: the column is rewritten where it lies.
3. A second program places the named heads into their relations (`place(..., Some(atoms))`, deduplicated by
   `encode_head_place` since equal texts now have equal values).
4. For strata run in a wave, the second program is one per wave: `name_wave`, at the wave's first resume, names and
   places every stratum's text heads together. The one-launch check allows `programs == 1 + named` with
   `named <= 1` (`Report::named`).

On the CPU device strata are not run in waves (`device_host`), so there the second program runs once per stratum
that makes texts.

## Solution B: the device finds the symbol ("found", the default)

1. The join program gains a flag, `ROW_FIND_TEXT` (bit 12 of a stage's `agg[0]`). On a stage with it, the value
   written for a text is its atom when the run's atoms already hold the text (`atom_of_text`), and otherwise the
   text's canonical arena value: one arena value per content (0659), so equal new texts still compare equal.
2. The flag goes on the stage that makes the text when only the head reads it, and otherwise on a find stage added
   after the steps. A `cat` head stage takes `ROW_FIND | ROW_FIND_TEXT`. Both join program sources do this: the Rust
   (`ukl_rust::join_program`, `found_value`) and the UKL (`join_stages.uglykl`); `JOIN_PROGRAM` holds the new digest.
3. The head is placed by the stratum's own program (`encode_place`), as any other head. One program per component.
4. After the program the host interns only the texts that were new (the values still negative) and writes their atoms
   in place (`name_found`, `Part::put`).
5. A batch makes its arena canonical only when one of its runs has a found head (`Batch::texts_canonical`, asked by
   `encode_levels`, `open_wave` and the `now` batch of `submit_units`).
6. Heads of recursive components that read their own texts (`own_texts`) keep arena values, as before.

## The switch

`RERAIL_TEXT_HEADS=named` selects A; anything else, or nothing, selects B. It is read once (`found_heads`).

## Measured

`all` on m3, the CPU device, one build, back to back; findings 15,028 in both:

| | CPU | instructions | `complete` |
|---|---|---|---|
| before both | — | about 633 G | 1.5 s |
| A (named) | 51.6 s | 631 G | 1.41 s (naming 0.62 s, the second program 0.57 s) |
| B (found) | 51.4 s | 626 G | 0.30 s (`name_found` 0.15 s) |

B's lookup on the device (`found_value`) costs 0.445 s. The device tests (device_metal, both modes, rooms default and
64) pass but for `file_local::cross_file_filters_keep_independent_node_positions_out_of_local_products`, red before.

## Room growth re-points every wrap of a block

B's tests found a fault of room growth (0603), not of B: when a program parks for rooms, `Kit::grow_rooms` grows a
block and `rebind` re-points the addresses the program holds. It re-pointed only the block's kept wrap, while the
program could still hold an older, shorter wrap of the same block (1 MB, against the kept 2 MB); rows written past the
old wrap's end were lost (`parity_row_texts`, rows past 5104 zero). `grow_rooms` now re-points every wrap of the block
the program uses (`self.uses`, matched by `contents()`).
