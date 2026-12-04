# AD-024: Node paths' steps are read from format 17, and nothing of a node is kept

Status: built (2026-12-03). Design page "E Steps from the Tape" (https://claude.ai/artifact/V5nNsrJUP1gur6eaguT1X7).

## Intro

Decision 0722 §2's step form E (chosen 2026-11-27 for its stability and size) codes a step by its slot, its kind's
rank in a kind-grouped slot, and its ordinal among its slot's children (of its kind, where the slot is kind-grouped).
As built, a step counted its parent's children, twice for each chain node and again for its anchors and bits: 2,679 ns
a node over the corpus, the worst file 122 µs a node, quadratic under a wide parent. Four maps hid it: each node's word
(`Batch::node_words`), each word read back (`path_words`), each base's atom (`DocPaths::bases`) and each document's
paths (`Batch::node_paths`).

Format 17 holds each node's place among its named siblings (AD-005), one read. An E ordinal is that place at 95% of the
steps (measured over the corpus's 19.4 M steps). The user (2026-12-03), after the spike's measures: "okay so complete
the work".

## Decision

### 1. Format 17's writer lays the E list

At `finish_17`, after the tail, presence and index, the writer makes one pass over its parents (`g17::e_list`) and
lays two lists after the index, as its side lists are laid (starts a block of 1,024 nodes, then `(node, value)`
entries, by node), their start in header byte 68 (`E_AT`):

- each path child whose step codes an ordinal (a kind-grouped slot, or a slot holding more than one child) and whose E
  ordinal is not its held place, with its ordinal;
- each parent whose table lists slots and which has a path child in a field the table lacks (its slot width is one
  wider).

The writer knows each slot from its language's `EPlan` (by parent kind and child field: unlisted, listed,
kind-grouped), made once from the node path tables by facts (`paths::e_plan`) and registered by boot
(`g17::set_e_planner`). A reader takes the home as ending at `E_AT` (`g17::home_end`) for its presence and index. The
stored layout is 12 (`F16_LAYOUT`): a store's older tapes read cold.

### 2. A step is a few reads

`paths::step_at` makes a step from: the child's field and its parent's table (slot), its kind (rank), its ordinal (its
entry, else its held place), "more than one in its slot" (an entry, or a path sibling next to it in its field), and its
parent's escape (the list). `DocPaths::place` reads each chain node's step once; its anchors (`cuts_of`), its own bits
and an anchored base's text (`base_of`) are made from those steps. No sibling is counted. `Steps::of` (a parent's
children counted) is kept for reading a path back, where it is the step's oracle in the tests.

A tape without the list (format 16 or 16z, or a language with no plan) has its document's list made by the same pass
in the facts (`EOrds::of`), once, held with its paths.

### 3. A document's paths are held with its projection; no node's are kept

`Projected::doc_paths` holds a document's `DocPaths` beside its granules (`path_keyed`): its root, its granules' base
atoms (interned in one batch, the first time one is asked, or a chunk's documents' together in
`Batch::node_paths_ahead`), its keys by key for a path read back, and its list where its tape has none. A narrowed
batch's whole projection is held in its document's slot (`made::Docs::whole`). `node_words`, `path_words`, `bases`,
the batch's `node_paths` map and their `Shards` are removed: each ask makes its word, each read-back decodes.

## Measured

The dead-code program (`data_layer/internal_dead_code.rerail`) over `tmp/corpora/all` (8,890 Python files), profiling
build, sampled at 1 ms; busy samples. Rows the same in every run (e991216e71bf19db66b4286b0cbf4333).

| | the maps (before) | steps from the tape (this) |
|---|---|---|
| Warm store (tapes stored, results not reused), `@node_path` | 808 / 892 / 922 | 660 / 760 / 738 / 820 |
| of which the steps (`step_to`, `step_at`) | 229 / 260 / 250 | 83 / 84 / 90 / 109 |
| Warm, instructions | 263–265 G | 260–261 G |
| Cold (tapes written), the writer's E list | — | 296 (load 33) |

The warm runs before were at loads 8–12, after at 22–33. Of `@node_path` now, about half is a document's granule cut
(`granules::number_keyed`, 307–380), made once a document.

`measure_e_steps` (by hand, 2,000 files): E as built 2,856 ns a node; from a list, 613 ns; the chain's place, field and
kind alone, 200 ns.

## Consequences

- Every path word is the same as 0722 §2 makes it (`each_step_from_the_tapes_list_is_the_step_counted_among_its_siblings`,
  ten grammars; the round trips; the rules' path tests).
- A tape grows by 8 bytes an entry and 8 a parent escaped, plus 4 a block of 1,024 nodes, about 7% of path nodes
  having an entry over the corpus.
- Reading a path back still counts the children of each parent on its chain (`Steps::of`): linear in their widths, no
  memo.
