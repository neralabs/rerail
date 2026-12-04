# AD-007: the single-file wave runs a program's chains over documents

Status: J2 built (2026-12-02): the frames, the five operators, the single-file wave's launches and its file grain,
each operator checked against its twin on the CPU device and Metal; P2 reading l0 gives P2; an edited l0's delta
is the diff of two cold runs. J3 to J5 follow ("Join Phase Build").

## Why

A program's single-file rules read one document's views. Run as chains of operators over frames ("Join Phase Build",
J2), every chain and every document goes through one launch per operator per position. The host queues the
launches and reads nothing between them.

## The decision

**Frames.** A frame is a control block: its tuples' count and stride, then its tuples. A tuple is `[chain,
document, sign, tag, columns…]`, its columns the nodes its steps added (the chain block's widest chain's count). The
tag is the kernel that owns the tuple at the position (high 4 bits), and its count, or then its place, in the next
frame. Two frames alternate. Neither is copied: a column is a node, and every value is read where the tape, the
symbols and the chain block lie.

**The operators** (`delta_exec::wave`, `rerail_delta_twins::wave`, `ukl/wave.uglykl`), each of position `p`:

- `seed`: `open` (one item: frame 0's header, grown to its tuples), then a tuple for each document and single-file
  chain.
- `source`, `join`, `semi` (with `not`), `filter`, each `count` (a lane a tuple: its outputs, its tag), `scan` (one
  item: each owned tuple's place, the next frame grown to them; `source` opens the frame), `write` (a lane a tuple:
  its outputs at its place).
  - A view step's matches are walked as `tape::TapeView` probes them: a bound node read where it lies, a bound
    parent's children, else every node, in node order, each tested column by column.
  - `join` and `source` add the matched node; `semi` keeps a tuple with a match (`not`: with none); `filter`
    compares its two terms.
- `head`: `count` (a tuple whose chain ends at `p`), `size` (the set's table, twice the candidates), `claim` (each
  row into the set by compare-and-swap, a row compared by recomputing it; a duplicate writes nothing), `scan` (each
  relation's writers claimed in its runs at once), `write` (the row, the tuple's sign the diff).

A chain's head names its relation: its port, one of the eight K-form relations, matched by symbol (the chain
block's word 11). A program whose single-file chains have a head of another relation is refused by the wave. The
K-form is the target's scope (P2 reading P2); heads of any relation are the cross-file wave's (J3).

**The chain block grows** (AD-006's header): the symbols of each kind and field by code (`lsyms`, a view cell's
kind and field), the single-file chains' list, the widest chain, and the chains whose head has no port. The host
reads eight words of the answer now, not four.

**The file grain.** L1's machinery (`l1::FileGrain`) is generic over its reader (`l1::Reader`): the selection,
`drop_parts` of the gone documents' kept rows, and the rooms are L1's; the pass is the reader's. `L1` is
`FileGrain<K0>`, `k0_pass`. `FileGrain<Wave>` runs a program's single-file wave. The wave keeps no sizes, so its
runs' room is L1's bound: the documents' nodes and the kept rows.

## Checked

- P2 reads P2 (`p2_reads_p2`): l0's K-form, lowered into its chains (13 single-file, none without a port), run over
  l0's tape, gives each relation's rows of P2 once (all but `k_order`, whose rule reads `boot` across files).
- On disk, as a delta operator (`p2s_wave_over_an_edited_l0_is_the_diff_of_two_cold_runs`): the wave's cold rows of
  l0 are L1's, and an edited l0's delta equals the diff of two cold runs.
- Each operator's UKL version against its twin, on the CPU device and on Metal
  (`every_ukl_version_checks_against_its_twin`). The program is P2 and three probe rules (a filter, a negation, two
  semis). Each operator is checked at its first launch with work, over l0's tape and over a five-line file.

## Found on the way

The CPU device's vector Rust gives an uninitialized `int64_t` whose address is passed (`rr_number(r, n, &x)`) the
registers of a 4-byte scalar ("a double word of a thread's array at byte 0"). Initialized, it is 8 bytes. The
wave's kernels initialize theirs. The backend still has the bug.
