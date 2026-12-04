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
  ordinal is not its held place, or whose path siblings either side do not show that its slot holds more than one (its
  field's other children lie past another field's), with its ordinal;
- each parent whose table lists slots and which has a path child in a field the table lacks (its slot width is one
  wider).

The writer knows each slot from its language's `EPlan` (by parent kind and child field: unlisted, listed,
kind-grouped), made once from the node path tables by facts (`paths::e_plan`) and registered by boot
(`g17::set_e_planner`). A reader takes the home as ending at `E_AT` (`g17::home_end`) for its presence and index. The
stored layout is 13 (`F16_LAYOUT`; 12 lacked the second kind of entry): a store's older tapes read cold.

No bit marks a node with an entry: format 17's group is full (a start and 12 nodes of 5 bytes fill its 64), so a step
that codes an ordinal searches its block of the list. Measured below: 5 to 20 ns more than the place alone, on 28 to
65% of steps.

### 2. A step is a few reads

`paths::step_at` makes a step from: the child's field and its parent's table (slot), its kind (rank), its ordinal (its
entry, else its held place), "more than one in its slot" (an entry, the next path sibling in its field, or the previous
one where its ordinal is over 0), and its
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

`measure_e_steps` over the tape library's homes (`rerail-shared/tape-homes`, 30 to 300 files a language), profiling
build, at loads of 27 to 60. Every step from the tape's list is the step counted among its siblings in all eight.

| Language | Path nodes | Entries | List bytes (of the tape's) | Steps that search | A search, against the place alone |
|---|---|---|---|---|---|
| Python | 425,724 | 6.7% | 4.16% | 38.9% | 19.1 against 6.7 ns |
| JSON | 2,120,898 | 0 | 0.06% | 50.0% | 15.9 against 11.7 ns |
| C | 432,906 | 10.3% | 5.96% | 29.3% | 19.5 against 6.4 ns |
| C++ | 459,488 | 12.0% | 6.36% | 27.9% | 20.7 against 7.4 ns |
| Go | 413,640 | 5.1% | 3.57% | 29.1% | 20.6 against 8.8 ns |
| Kotlin | 180,424 | 3.4% | 2.26% | 64.9% | 14.0 against 6.5 ns |
| Scala | 222,173 | 9.1% | 4.31% | 30.5% | 28.2 against 9.1 ns |
| Swift | 236,899 | 20.2% | 9.37% | 63.1% | 30.1 against 9.4 ns |

The list as first built (5084e787d4) lacked the second kind of entry: 1,822 steps in Swift, 27 in Scala and 28 in C
were not 0722's. The snippet tests had no such slot, and the program's rows (Python) did not show it.

## Consequences

- Every path word is the same as 0722 §2 makes it (`each_step_from_the_tapes_list_is_the_step_counted_among_its_siblings`,
  eleven grammars; `measure_e_steps` over eight languages' homes; the round trips; the rules' path tests).
- A tape grows by 8 bytes an entry and 8 a parent escaped, plus 4 a block of 1,024 nodes: 0.06% (JSON) to 9.4% (Swift)
  of its bytes.
- The rest of `@node_path` is mostly a document's granule cut (`number_keyed`): under tape ids the only cut a run makes,
  one walk over a document's nodes (`granules::cut`, 204 of its 282 samples in the cold run).
- Reading a path back still counts the children of each parent on its chain (`Steps::of`): linear in their widths, no
  memo.
