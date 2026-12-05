# AD-003: Format 17 is read standalone, raw, with its checkpoints

Status: superseded by AD-004 (2026-12-01: 12 nodes to a 64-byte group). Was decided (2026-12-01), by the user, replacing AD-002's reading of format 17 through the block cache and its
17z. On AD-002's measurements through the cache: "no, the block cache is testing the wrong thing. 17 needs to be
standalone without the cost of a block cache. I want those operations tested including the decompression. They can
require scratch space but each read needs to be independent." On the standalone reads' measurements (below): "sounds
like we can't use lz4 in v17 and may need to store more redundant information like v16".

## Intro

Format 17 is 16z's container with every piece raw and every block's checkpoints stored, as format 16 stores them (one
every 8 nodes). It is read in place, with no cache and no decode (`reads::tape::f17::S`; `Tape16Z::standalone` and
`f16::F17` over it; the views' `view_reads::Tape::standalone`). A read:

- finds its node's block's piece (codes, slots, gaps or lengths) in the piece index: one load;
- reads its cell there as format 16 reads its column, an escaped cell's value from the piece's side part;
- reads a start as format 16 does: its checkpoint and at most 7 gaps, folded in one word at a byte's width.

A format 17 tape with an LZ4 piece is refused (`Tape16Z::from_bytes`), and `Tape16Z::reader` (the cache's reader)
refuses format 17. AD-002's checkpoint rebuild (`f17::checkpoints`) is gone.

`f16::tests::format_17_reads_as_format_16` holds every read (code, subtree end, start, end, span, parent, a cursor's
starts, the code groups of two sets) to format 16's, node by node, for four trees at gaps of 1, 2 and 3 bytes.

## Measured (2026-12-01, an M3, `tape_lab`)

### Standalone with LZ4 (17z): not taken

Each read decoded its piece from its first byte to its cell into scratch, nothing kept (C, ns a node or a call):

| | 16 | 16z (cache, cold) | 17 standalone | 17z standalone |
|---|---|---|---|---|
| scan_kinds | 1.30 | 10.9 | 4.1 | 251 |
| scan_spans | 2.46 | 18.1 | 10.0 | 527 |
| point_kind | 1.12 | 17.7 | 3.3 | 246 |
| point_span | 9.8 | 24.8 | 35.1 | 615 |

A read decodes half a 1 KB piece on average: 14 to 36 times 16z. Without checkpoints a raw start summed half a
block's gaps: 3.5 to 4 times format 16's.

### Raw, with checkpoints (this decision)

Seven languages (C, Python, Go, JSON, Kotlin, Scala, Swift), cold, every answer the same in every format. Medians
across languages, ns; 17/16 the range across them:

| | 16 | 16z | 17 | 17/16 |
|---|---|---|---|---|
| scan_kinds | 1.29 | 10.2 | 1.57 | 1.12–1.25 |
| scan_spans | 2.31 | 16.8 | 6.71 | 2.85–3.04 |
| scan_columns | 16.4 | 31.5 | 19.1 | 1.09–1.19 |
| point_kind | 1.25 | 17.4 | 1.59 | 1.26–1.35 |
| point_size | 1.61 | 17.0 | 3.55 | 1.82–2.29 |
| point_span | 10.7 | 25.3 | 8.53 | 0.76–0.82 |
| nav_parent | 15.3 | 35.2 | 19.3 | 1.21–1.40 |
| nav_children | 10.9 | 39.4 | 19.6 | 1.75–1.84 |
| view_number_scan | 1.44 | 14.7 | 1.60 | 1.03–1.17 |
| view_span_point | 12.2 | 37.2 | 12.9 | 0.98–1.07 |

Over every accessor 17 takes 0.64 to 3.0 times format 16's time, most 1.1 to 1.5, and 16z 1 to 14 times. The cost
over 16 is the piece index's load before each read. Its homes are format 16's size and 0.3% more (the piece index).

So format 17 is now format 16's bytes behind an indirection. What it should store to be smaller than 16 while read in
place is open.
