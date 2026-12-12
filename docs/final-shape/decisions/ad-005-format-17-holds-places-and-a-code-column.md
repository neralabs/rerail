# AD-005: Format 17 holds each node's place in its group, and its codes in a column

Status: decided (2026-12-01), by the user ("go ahead"), on the proposals after AD-004: "The per-block SIBLINGS for
nav_place" and "Code-only reads: test 64 codes at a time across five groups instead of 12 per group, to win back the
1.2–1.4×". Amends AD-004's group.

## Intro

AD-004's group held 12 code bytes, so a pass over codes alone read five lines where format 16 reads one; and a place
(a node's index among its parent's named children) was still the auxiliary index's binary search over the whole
document's SIBLINGS, then a walk.

Both are answered by one move:

- The codes leave the group for a byte column after the groups (format 16's code byte, 64 to a line, at a line,
  `columns[2]`). Code-only reads use format 16's nibble tables over it (`code_groups`), in place; a code past the
  cutoff takes its low part from its side list, as before.
- The 12 freed bytes hold each node's place (its named siblings before it), 255 escaping to a sixth side list.
  `columns[3]` says a tape holds places: the converter takes them from the home's index (`aux_index::place`), so a
  home without one has none and reads places through the index as before.

`Tape::held_place` reads it (`None` for formats that hold none), and `aux_index::place` and the views'
`place` take it first. No per-block SIBLINGS was needed: a held place is one cell of the line the node's other reads
already read.

`f16::tests::format_17_groups_read_as_format_16` now builds each tree's index, and holds format 17's places (its own
and the views') to `aux_index::place` over format 16, every node.

## Measured (2026-12-01, an M3, `tape_lab`, 7 languages, every answer the same)

Homes grow: 17 is 23–39% over format 16 (C 5.78 against 4.57 MB, +27%; JSON 34.0 against 24.4, +39%: JSON's large
arrays escape their places). AD-004's group was 13–19%.

Medians across languages, ns a node or a call:

| | 16 | AD-004's 17 | 17 | 17/16 |
|---|---|---|---|---|
| view_place | 52.1 | 41.6 | 1.37 | 0.03 |
| id_place_preorder | 33.6 | 24.5 | 1.98 | 0.06 |
| id_place_rank | 49.6 | 40.2 | 6.98 | 0.14 |
| nav_place | 41.2 | 31.1 | 6.96 | 0.17 |
| scan_kinds | 1.23 | 1.46 | 1.26 | 0.99 |
| point_kind | 1.19 | 1.74 | 1.26 | 1.05 |
| kinds_by_scan | 2.52 | 3.11 | 2.85 | 1.13 |
| num_build | 3.14 | 4.14 | 3.70 | 1.18 |

Every other read stays as AD-004 measured it (parent 0.12, span 0.53, depth climb 0.21).
