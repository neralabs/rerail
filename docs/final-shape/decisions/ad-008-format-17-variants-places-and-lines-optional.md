# AD-008: Format 17's places and line groups are options, each with its bytes and its reads

Status: built (2026-12-01) as a menu for the user to choose from, not chosen. The user, on the tapes agent's steer: "we
need to be really parsimonious with memory and to only explore steep parts of the performance-per-byte space / I want
this structured as a series of tradeoffs (2 or more) with byte cost / operation speed on each / That way I can choose
the overall tradeoff curve".

## What a tape holds

A format 17 tape holds its groups' four fields (sizes, gaps, lengths, steps), its code column and its side lists. Two
parts are now optional, each written or not by the converter (`g17_with(home, lang, Holds { places, lines })`):

- **places**: a byte a node in the group. A group holds 12 nodes with them, 15 without (`GROUP_NO_PLACES`): a field is
  a byte a node, so a 64-byte group's four fields and its start leave room for 15.
- **line groups** (AD-006): 48 nodes a 64-byte line.

The group size is the tape's: the view carries it (`TapeView::stride`), and `magic(g)` in `side[0]`, so a node's group
is `(i · m) >> 35`, exact for groups of 8 to 16 nodes and tapes under 2^30 nodes. The header's `PLACES_HELD` says which
size, and a line groups offset of 0 says none are held. `from_bytes` checks each region against them.

The lab names the four: `17` (both), `17p` (places), `17l` (lines), `17b` (neither); `TAPE_LAB_FORMATS` picks them.
`f16::tests::format_17_groups_read_as_format_16` reads every variant against format 16, node by node.

## Measured (2026-12-01, an M3, `tape_lab`)

Bytes a node over format 16's home, medians of seven languages (C, Python, Go, JSON, Kotlin, Scala, Swift):

| | 17b | 17p | 17l | 17 |
|---|---|---|---|---|
| B/node over 16 | +1.25 | +2.33 | +2.62 | +3.70 |
| home over 16 | +14% | +25% | +29% | +40% |

Each option's cost adds to the base's: places +1.08 B/node, line groups +1.37.

ns a read, medians of C, Python, Go and JSON; every answer the same as format 16's:

| | 16 | 17b | +places | +lines |
|---|---|---|---|---|
| nav_parent | 14.6 | 1.96 | | |
| point_span | 10.6 | 5.64 | | |
| scan_columns | 17.1 | 11.0 | | |
| view_place | 54.0 | 44.6 | 1.57 | |
| view_node_row | 75.3 | 59.5 | 17.5 | |
| id_place_preorder | 35.1 | 27.1 | 2.13 | |
| point_line_only | 54.4 | 59.0 | | 13.5 |
| point_end_line | 62.5 | 58.4 | | 18.9 |
| line_point_in_order | 30.3 | 31.2 | | 6.46 |

The options don't interact: places change no line read, and line groups change no place read. With neither, the base
is no slower than 16 on any accessor but `block_decode` (a block's first read: 1.23×, a group's line and the code
column's).

Format 16's column above is from a run of format 16 alone. Some runs had format 16 2 to 4 times slower (scan_columns
17 to 47 ns, point_span 11 to 46). The cause was a load crossing a 16 KiB page, not the formats:

- `f16::start_stated` opens with `ldp w12, w24, [x2, #0x24]`, one 8-byte load of the view's bytes 36 to 43
  (`columns[4]` and `stride`).
- The lab's reader (`F16`: the view at its byte 24) lives on `over()`'s stack. Where the reader starts 64 bytes before a
  16 KiB page, that load crosses the page, in every span read.
- On the M3 an `ldp` across a 16 KiB page takes 7.8 ns, at any other offset 0.25 (a C loop of dependent loads).
- The stack's place moves with the environment's length and the binary's frame layout. With the same binary and
  formats, padding the environment in 16-byte steps made it slow at exactly one place in every 16,384 bytes (1 of
  1,025). Which formats ran, and how many, changed the environment's length (`TAPE_LAB_FORMATS`), not the reads.

The product has the same hazard wherever a `TapeView` (136 bytes, 4-aligned: the device's `DocView`) lies across a page
boundary at an offset a hot pair load spans. In an array of views, one in about 120 crosses a page.

## Also here

- `Tape::child_in(p, set)`: a node's first child of a code set, by the hop (the default). A search of the code column
  lost to it (AD-007's run).
- The lab's `view_node_row`: a node row as a join reads it, by its cell (kind, start, end, parent, place).
- `DocIndex::leaves_with_text` and the lab's `text_eq_by_term`: the leaves of a text by its term (the vocabulary's hash,
  then NAMES), no node's text read. 1,049 ns a probe against the scan's 10,913 (C, Python, Go, JSON), the same in
  every format, with no new bytes.
