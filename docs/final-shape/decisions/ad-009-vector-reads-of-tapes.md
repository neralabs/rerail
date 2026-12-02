# AD-009: Vector reads of tapes, kept where they win

Status: built (2026-12-01). The user: "please do another pass on the operations, and make as many as possible use SIMD
operations".

## What is vector now

- **A node's start and its lines (format 17).** `f17::S::start_stated` and `f17::S::line` sum the gaps or line steps
  before a node in its group as 16-byte lanes:
  - the lanes past the node are cleared;
  - one add across the vector gives the sum;
  - one compare finds an escape.

  This replaces the eight-byte word arithmetic. `crate::lanes::B16` holds the lanes: NEON on aarch64, SSE2 on x86_64
  (each the target's baseline, so nothing is chosen at run time), and a lane at a time elsewhere.
- **Parents in order (format 17).** `Tape::each_parent(from, to, f)` reads a group's steps, with one vector compare for
  escapes, then each node less its step.
  - Format 16 keeps the subtrees open around the nodes.
  - Most of the gain is reading the stored step instead of keeping that stack. The vector compare only takes the escape
    check out of the loop.
- **Kind selection (both formats).** The lab's `kinds_by_scan` and `kinds_by_presence` now take `match_groups(_in)`: 64
  codes a step through the nibble tables (`rerail_simd8`), not a code read a node.
- **Spans in order.** `Tape::each_span` is the cursor (a gap's add a node), and the lab's scans take it instead of a
  point read a node: `scan_columns`, `scan_index_image`, `text_eq_scan` and `term_atoms_hash`.
- **Children.** `Tape::each_child` (hops) and `view_reads::Tape::children`: `child_in` and the lab's child walks use
  them.

## What was tried and dropped

- **A group's children in one vector compare.** A lane is `p`'s child where its step equals its distance from `p`. This
  was slower everywhere: `nav_children` 1.35×, `nav_field_child` 1.36×, `nav_nth_child_walk` 1.62× on C, and the same
  on JSON and Python.
  - Most reads stop at a family's first child or two.
  - A hop to a leaf sibling reads the line already loaded.
  - So the compare and mask cost more than the hops they save.
- **A group's starts by a vector prefix sum.** No faster than the cursor's one add a node (1.12× on C). The caller's
  work per node is the cost.

## Measured (2026-12-01, this Mac, `tape_lab --profile profiling`)

ns a read: the faster of two runs, then the median of C, Python, Go and JSON. "Before" is the build of ce6574c610.

| read | 16 before | 16 after | 17 before | 17 after |
|---|---|---|---|---|
| point_line_only | 44.8 | 44.4 | 11.8 | 6.28 (0.53×) |
| point_end_line | 49.3 | 48.8 | 16.6 | 10.1 (0.61×) |
| line_point_in_order | 22.6 | 22.4 | 4.95 | 2.75 (0.56×) |
| point_line | 66.3 | 65.2 | 33.8 | 27.3 (0.81×) |
| point_span | 9.02 | 8.95 | 4.66 | 3.48 (0.75×) |
| id_span_preorder | 9.00 | 8.88 | 5.60 | 3.52 (0.63×) |
| view_node_row | 62.7 | 60.5 | 14.0 | 11.2 (0.80×) |
| view_span_point | 9.97 | 9.54 | 8.86 | 7.72 (0.87×) |
| scan_parents | 4.42 | 4.63 | 3.81 | 1.44 (0.38×) |
| kinds_by_scan | 1.71 | 0.57 | 1.66 | 0.58 (0.35×) |
| kinds_by_presence | 1.60 | 0.57 | 1.40 | 0.57 (0.41×) |
| scan_columns | 14.1 | 8.04 | 9.03 | 7.03 (0.78×) |
| scan_index_image | 14.9 | 8.73 | 9.86 | 7.84 (0.80×) |
| text_eq_scan | 9,542 | 5,547 | 9,525 | 5,193 (0.55×) |
| scan_spans | 2.02 | 1.76 | 1.97 | 1.58 (0.80×) |

No other read moved by more than run-to-run noise, with one exception: `may_have_text_index` and
`may_have_text_source` are 1.2× slower in both formats in the new build, in every run.
- Neither reads the tape: they are a `memmem` of the source, after the index's vocabulary in the first.
- No code on their path changed.
- `memmem`'s searcher has the same alignment (mod 64) in both binaries.
- The timed region is about 2 µs a file, after the context's setup.

So it is not explained yet, and nothing here claims a cause.

`f16::tests::format_17_groups_read_as_format_16` checks `each_child`, `each_span` and `each_parent` (and the views'
`children` and `spans`) against format 16's, over whole tapes and partial ranges, in every variant.
