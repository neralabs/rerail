# AD-028: Node paths' granules are read from format 17, and the writer makes both lists in one walk

Status: built (2026-12-04). Design page "Granules from the Tape" (https://claude.ai/artifact/GmimSecXQFdRCiCHYvHqKW).
Follows AD-024.

## Intro

After AD-024 about half of `@node_path` was a document's granule cut: `number_keyed`, the node numbering's own
function (decision 0083 §3), which walks every node of the projection, places each granule in a slot and builds the id
table (counts, runs, jumps). Node paths read three things of it: a node's granule, a granule's start and parent, and
the keys. The spike (b1b51c864b) measured two ways to cut less:

- the granules alone, from the same walk, no id table: no gain in the program (the walk is the cost);
- the granules read from a list format 17's writer lays: the document's cut warm about 225 samples against about 530.

The user chose to build the second ("go ahead", 2026-12-04), with the writer's added cost made as small as it can be:
one walk for both of the writer's lists, memory as deep as the tree, a node one load.

## Decision

### 1. Format 17's writer lays a granule list after its E list

At `finish_17` the writer's lists (`g17::e_list`) are now one preorder walk of the laid tape with a frame for each open
node. A frame holds its children's counts for the E list (its segment of three shared vectors, settled when it closes)
and the granule rule's state: its granule, whether it starts one or a wrapper claimed it, and its named parent's flags
and start. A node is one load of a per-code table (`codes`: named, extra, kind, field, granule flags), made once a
language from its code table, its named codes and its `GPlan`.

The granule rule is decision 0083 §3's, unfolded, over the document's named nodes, as facts' `granules::cut` applies it:
a definition, a statement of the root or of a container's body (the owner starting a granule), a wrapper that holds a
definition (which it claims). Each start past the root's is laid with its parent granule, `(u32, u32)`, in preorder.

The lists' header is 24 bytes: the E list's two (starts, entries) pairs, then the granule list's (entries, count),
entries 0 for none. The kinds' flags come from facts (`granules::g_plan`), registered by boot (`g17::set_g_planner`), as
the E list's `EPlan`. The stored layout is 14 (`F16_LAYOUT`): a store's older tapes read cold.

### 2. A document's granules for node paths are read, not cut

`Projected::path_keyed` holds `granules::PathCut` (each granule's start, end and parent; `granule_of` searches the
starts) and the keys. Where the tape holds the list, `granules::granule_cut` reads the starts and parents, takes each
end from its start's subtree and makes the keys a granule at a time, each granule's nested ones from the parent links:
no node of the document is walked and no id table built. A tape without the list (format 16 or 16z, a language with no
plan) or a document whose granules would fold (more than the slots) takes `number_keyed`'s cut (`table_cut`), as
before. The keys stay in the facts: a name is the grammar's text and a digest of a granule's own text, work a granule.

The spike's walk-only cut and its switches (`RERAIL_G_CUT`, `RERAIL_G_TAPE`) are removed.

## Measured

`measure_e_steps` (by hand) over the tape library's homes, profiling build, loads 17–42:

| Language | Writer's pass, E list alone | With the granule list | Granule list (of the tape's bytes) | Cut: the table's | From the list |
|---|---|---|---|---|---|
| Python | 16.0 ns a node | 15.5 ns | 1.46% | 50.6 µs a file | 11.5 µs |
| JSON | 11.5 | 12.1 | 0.00% | 1,229 | 346 |
| C | 14.6 | 14.0 | 1.07% | 69.6 | 16.6 |
| C++ | 18.9 | 18.1 | 0.99% | 89.1 | 20.5 |
| Go | 17.7 | 16.6 | 1.23% | 67.8 | 12.5 |
| Kotlin | 15.9 | 14.8 | 1.29% | 34.5 | 8.2 |
| Scala | 18.3 | 16.5 | 1.02% | 46.1 | 9.9 |
| Swift | 20.2 | 18.5 | 2.83% | 68.2 | 22.4 |

The granule list adds no time the measure can see: the two passes are within run to run noise (the second, with the
granules, ran after the first on warm caches). In every file of the eight, the cut from the list is the table's, every
E step is the step counted among its siblings, and the pass makes, byte for byte, the lists the store holds.

The dead-code program (`data_layer/internal_dead_code.rerail`) over `tmp/corpora/all` (8,890 Python files), profiling
build, sampled at 1 ms; busy samples; the rows e991216e71bf19db66b4286b0cbf4333 in every run.

| | Before (the table's cut) | The spike's list | This (one walk, always laid) |
|---|---|---|---|
| Warm, `@node_path` | 1,291 / 1,013 | 657 / 620 | 962 / 566 |
| Warm, of which the document's cut | 638 / 425 | 222 / 231 | 365 / 198 |
| Warm, instructions | 357–358 G | 354 G | 264–265 G |
| Cold, the writer's lists (`g17::lists`) | E list alone: 146–479 | — | both: 490 / 279 |

The runs before were at loads 38–92, these at 70–80; the warm instructions are not comparable across the two sets
(the earlier warm runs' stores were seeded by another build).

## Consequences

- A tape grows by 8 bytes a granule and 8 in its header: 0.00% (JSON) to 2.83% (Swift) of its bytes.
- The writer's lists need memory as deep as the tree, not as wide as the document.
- The id table under granule ids keeps its own cut; it could take its starts from the list too, not part of this
  decision.
