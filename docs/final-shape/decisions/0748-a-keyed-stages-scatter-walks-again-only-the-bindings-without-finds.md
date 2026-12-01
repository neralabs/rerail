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
