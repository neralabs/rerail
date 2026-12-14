# AD-004: Format 17 is 12 nodes to a 64-byte group, one cache line each

Status: decided (2026-12-01), by the user, replacing AD-003's form of format 17 (16z's container read in place). On a
proposal of 3 times format 16's memory: "nope, 3x is far too much of a price to pay. the problem is not a few shift
instructions in point accesses, it's the number of memory reads required. plesae find a better tradeoff point in the
design". On the group form: "yes, please build and test the 12-node group idea. ideally we will find a way to make sure
that each 64-byte region is cacheline aligned".

## Intro

Format 16 stores each value in the right width but the wrong place: a block's codes, slots, gaps, lengths and
checkpoints are five runs of 1,024 cells, so a span reads three lines (a checkpoint, the gaps, the length) and a parent
up to eight (each leaf's slot names its previous sibling).

Format 17 puts 12 nodes in a 64-byte group (`f16::g17`, `reads::tape::f17`):

```
[first start u32][12 codes][12 sizes][12 gaps][12 lengths][12 parent steps]   = 64 bytes
```

- A byte a value; 255 escapes it to its field's side list (node and value, u32s, with a start a block of 1,024 nodes).
  A code byte past the cutoff has its low part there, as format 16's.
- Each node holds its step back to its parent, so a parent is one read, not a walk.
- A node's group is `i / 12`, its start the group's first and at most 11 gaps folded from the same line.
- The groups start at a multiple of 64 in the home, and `Tape17` holds the home in 64-byte lines, so each group is one
  cache line (half an Apple 128-byte line).
- Codes are tested 12 a group by NEON's nibble tables (`match_groups`).

`f16::tests::format_17_groups_read_as_format_16` holds every read and the views' reads to format 16's, node by node,
for four trees at gaps of 1, 2 and 3 bytes, and the groups at cache lines.

## Survey (`tape_lab`, `TAPE_LAB_GROUPS=1`)

Format 16's node columns are 4.6 to 4.9 bytes a node; its homes 8.6 to 11.5 (the newline index, the auxiliary index and
the presence). Values under 255: codes 92 to 100%, sizes 96 to 98%, gaps 99.7 to 100%, lengths 97 to 98%, parent steps
96 to 99% (JSON 83%).

## Measured (2026-12-01, an M3, `tape_lab`, cold, 7 languages, every answer the same)

Homes: 13 to 19% larger than format 16's (C 5.25 against 4.57 MB, JSON 29.2 against 24.4).

Medians across languages, ns a node or a call; 17/16 the median ratio:

| | 16 | 16z | 17 | 17/16 |
|---|---|---|---|---|
| nav_parent | 16.3 | 36.0 | 1.69 | 0.11 |
| view_parent_point | 13.3 | 37.0 | 1.62 | 0.11 |
| depth_climb | 169 | 259 | 37.3 | 0.21 |
| nav_ancestors | 21.2 | 34.1 | 6.0 | 0.29 |
| scope_walk_up | 11.7 | 28.6 | 4.1 | 0.36 |
| point_span | 10.7 | 25.2 | 5.8 | 0.54 |
| nav_next_sibling | 22.5 | 60.1 | 12.5 | 0.55 |
| scan_columns | 16.5 | 31.9 | 10.6 | 0.65 |
| gaps_per_parent | 47.5 | 90.0 | 29.3 | 0.62 |
| point_size | 1.61 | 16.9 | 1.21 | 0.75 |
| nav_place | 38.1 | 77.1 | 31.1 | 0.82 |
| scan_kinds | 1.15 | 10.2 | 1.46 | 1.26 |
| point_kind | 1.18 | 17.6 | 1.74 | 1.35 |
| num_build | 2.99 | 11.3 | 4.14 | 1.37 |

Reads of codes alone are 1.2 to 1.4 times format 16's (12 codes a line, not 64); every read of structure or spans is
faster.

The text's line reads (`point_line_text`, `line_of_text`: a newline count every 512 bytes of source and a NEON count
of the bytes after it, the column by `memrchr`) answer as the newline index does, in 31.7 against 75.1 ns and 18.4
against 47.7: in any format.
