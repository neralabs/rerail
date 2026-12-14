# AD-006: Format 17 holds each node's lines, 48 nodes to a 64-byte line group

Status: decided (2026-12-01), by the user. On reading lines from the source's text: "the idea was that we would carry
everything we needed in the 17x tape so that we would NOT need the source". Between a line step and a column a node
(A, 2.1 bytes a node) and a line step alone (B, 1.07): "I am leaning towards B here but please validate", then, the
count of line reads in a run not taken (below): "just do B".

## Intro

A rule reads a node's lines through `line(n, l)` (`node_line_number`, `@line`), `end_line` and `col`: about 1,560
lines of rule bodies, against 42 for the column. Most read the line of a node a rule has found, at its end. Some read
every node's (`state_signatures_1.rerail`'s `line_node`: the nodes on a line). Format 16 answers each with a search of
the newline index (75 ns a line and column, on an M3).

Format 17 now holds, after its code column, a line group a 48 nodes (`reads::tape::f17::S::line`, `end_line`):

```
[line of the first node's start, u32][48 line steps, a byte a node][48 end lines, two bits a node]   = 64 bytes
```

- A line step: the lines from the node before's start to the node's own. 255 escapes to a side list (none in the
  lab's files). A node's line is its group's first line and the steps folded from the same line (words, as starts).
- An end line: the lines from the node's last leaf's start (the node before its subtree's end) to its end, 0 to 2,
  3 escaping to a side list. A node's end line is its last leaf's line and that.
- The column stays the newline index's: the node's start less its line's start (one select).
- `Tape::held_line` and `held_end_line` read them (`None` for a format that holds none).

One bit a node for the end lines, set where they differ, and the lines in the side list: Go's statements end with a
newline token, so most statements and their ancestors had an entry, 0.68 bytes a node. Two bits leave 0.002 to 0.06.

`f16::tests::format_17_groups_read_as_format_16` holds every node's line and end line to format 16's newline index.

## Not counted

How many line reads a data-layer run makes was not measured: the data-layer pack is disabled (`DISABLED.md`), the
engine's data-layer programs run only under the corpus tests' shapes, and the Python pack's runs on this branch stop
in a launch-budget hard failure (`setfix/device.rs:2017`) before their end.

## Measured (2026-12-01, an M3, `tape_lab`, 7 languages, every answer the same)

Homes: 17 is 38 to 51% over format 16 (C +42%, Python +38%, Go +47%, JSON +51%), from AD-005's 23 to 39%: the line
groups are 1.33 bytes a node, their side lists 0.002 to 0.06.

Medians across languages, ns a call:

| | 16 | 17 | 17/16 |
|---|---|---|---|
| a node's line (`point_line_only`) | 51.5 | 13.2 | 0.25 |
| its end's line (`point_end_line`) | 60.2 | 18.1 | 0.30 |
| its line and column (`point_line`) | 74.4 | 39.7 | 0.53 |
| every node's line in order (`line_point_in_order`) | 28.6 | 7.7 | 0.28 |
| a cursor through the lines (`line_cursor`) | 6.1 | 6.0 | 0.98 |

The column's select is now most of `point_line`.
