# 0748: A keyed stage's scatter walks again only the bindings without finds

## What was there

A relational stage on the CPU (`stage_lanes`, decision 0567) runs twice over its bindings. Its count walks each
binding's group of candidates (its keys hashed and looked up in the relation's index), finds each candidate's row,
tests it, and counts the rows out. The scan makes each binding's place from the counts. Its scatter writes the rows
out at those places. The count keeps each binding's finds (its group's first place and a bit a candidate, for a group
of 32 candidates at most, `FINDS_MAX`), and the scatter writes a binding's rows from its finds, with no probe or
test. A tile of 256 bindings in which one binding's group was longer than 32 walked again whole.

## Measured

`flow0` (the rules over `all`, a DGX Spark, a profiling build, `stage_prof` by ticks). Its keyed join's count and
scatter were half its rounds: 99.4 ms and 73.2 ms. The walk's phases, timed a tile or a chunk at a time
(`stage_prof` kinds 70–73), and its counts (66–69, 74–75):

| The keyed join | |
|---|---|
| bindings | 3.12 million |
| candidates (their groups' places) | 5.85 million |
| rows out | 4.15 million |
| groups longer than 32 | 13,039, with 1.14 million candidates |
| the count's candidates' steps (rows found, keys and tests, verdicts) | 59.8 ms, about 10 ns a candidate |
| the count's groups found (hash, screen, index) | 19.9 ms, about 6 ns a binding |
| the count's candidates expanded, and its chunks' and tiles' ends | 14.9 ms |
| the scatter's tiles walked again (14% of the bindings) | about 39 ms |
| the scatter's tiles out by their finds (86%) | about 34 ms |

So the probe is not the stage's cost; the candidates' steps are. A re-walked tile's other bindings, which had their
finds, were two thirds of its candidates.

## The decision

**A tile's bindings go in order: each run of bindings with finds out by them, each binding without walked again
alone** (`stage_scatter_lanes`). The rows out are in the same order, from the same places.

Measured the same way, two runs: the scatter 73.2 → 68.9–69.3 ms. Its re-walks 39 → about 20 ms, and the finds' runs
about 34 → 49 ms, with 0.42 million more bindings and shorter runs. A binding's rows out by its finds cost about 15 ns
a row: each row is found again and each column written.

## What the counts are for

A binding's count gives its rows' place in the stage's output, which is one run of rows in binding order. Each
binding's group's length bounds its count, and is known when its group is found, before any candidate's step: in
`flow0`, 5.85 million places for 4.15 million rows, 1.41 times. Such a bound places each binding's rows correctly,
and leaves gaps between them that a later move would close. That is not built.

## Checks

`rerail-ukl-rust` and `rerail-device-metal`'s library tests, 165/165 on the Spark (their quick tier). The scatter's
rows are checked by `setfix::device`'s tests, which run every stage at lanes and one binding at a time.

## Each candidate evaluated once: tried, not kept

The count wrote each tile's rows out as it found them, into a scratch of 2 rows a binding of each out column (a
tile's 512 rows where its groups' lengths fit, the job's `h`: placed by the level's size script beside its finds,
else its own). The scatter copied a tile's rows to their places, and a tile whose groups were longer kept its finds.
`flow0`, a DGX Spark, by ticks, the scratch off and on (`RERAIL_JOIN_SCRATCH`):

| | off | on |
|---|---|---|
| the count | 101.1 ms | 148.1 ms (its candidates' steps 61–64 → 109–112) |
| the scatter | 69.5 ms | 53.7 ms (0.58 million bindings by their finds, from 3.1 million) |
| the stratum's CPU | 0.424 s | 0.480 s |
| the run's minor page faults | 6.62 million | 6.84 million |

A row out costs about 13 ns where it is written (its binding's slots gathered, each column packed and stored); a
row found again by its finds, about 2 ns more. So writing in the count saves the second finding only, and the
scratch adds a copy of every row and memory touched for the first time. It was removed; its diff is kept outside
the tree. The rows' writes are the stage's cost after its candidates' steps, wherever they are made.

## Only the live slots written: measured, not kept

Every stage writes each output row's full binding: all the rule's slots, live or not, then its own binds. A slot not
yet bound is copied as garbage, and its bind slot is written twice. The CPU's lanes and the GPU's `write_row` both
do this. To see what that costs, the run wrote only each stage's live slots. A slot is live after a stage when a
later stage's record reads it (a key, a parameter or a column), a later step mentions it, or the head reads it.
Reading the steps alone is not enough: a held `cat`'s operands are read by the stage that compares the cat, not at
the cat's own step, and with steps alone 262 findings changed. With the stage records too, the outputs were the
same as the full run's in every relation (sorted CSVs, compared on the same Spark).

`flow0`'s keyed stages, by shape (the rule's slots, the stage's binds), the same counts both ways:

| shape | rows out | columns stored a row, all → live |
|---|---|---|
| 6 slots, bind 5 (`flow0(m)`'s third atom) | 541,045 | 7 → 3 |
| 4 slots, bind 3 (`flowd(b, p)`'s `base_edges`) | 754,232 | 5 → 3 |
| 3 slots, bind 2 (`flowd(o, p)`'s `base_edges`) | 802,526 | 4 → 3 |
| 2 slots, bind 1 (`flow0(t) :- flow0(n), reach_edges(n, t)`) | 558,152 | 3 → 2 |
| 6 slots, binds 2, 3 (`flow0(m)`'s `declarations`) | 488,676 | 8 → 5 |
| 6 slots, bind 4 (`flow0(m)`'s first `dead_traits`) | 488,676 | 7 → 4 |
| 4 slots, bind 2 (`flowd(b, p)`'s `class_id`) | 488,676 | 5 → 4 |

That is about 22.5 million column stores down to 14.0 million (the live count still writes each bind's slot
twice). Two runs each way, a DGX Spark, a profiling build, by ticks:

| | all slots | live slots |
|---|---|---|
| the keyed join's scatter | 66.7, 67.7 ms | 60.1, 61.7 ms |
| the keyed join's count | 103.0, 104.1 ms | 104.3, 106.7 ms |
| the stratum's CPU | 0.422, 0.435 s | 0.446, 0.452 s |

So 8.5 million fewer stores saved about 6 ms of the scatter, about 0.75 ns a store, and the stratum's CPU shows no
saving (its spread run to run is larger). No shape's scatter time moved by more than its noise, even the one that
went from 7 columns to 3. A column store is a small part of a row out: the "13 ns to write a row" above is mostly
the row's place found again and its relation's columns read, not its stores. Writing fewer columns per row, whether
by dropping dead slots or by writing (binding, row) pairs that later stages read through, can save at most these
stores. The change was removed, and its diff is kept outside the tree.
