# AD-002: Format 17 is 16z's pieces without checkpoints

Status: superseded by AD-003 (2026-12-01: format 17 is read standalone, raw, with its checkpoints). Was decided (2026-11-30), by the user, replacing AD-001's block form (its dictionary and text chunks stand). On the
block form's decode: "clearly we should not be filling in holes in nodes on decode, we should store those parts
contiguously. I want you to get 17 back much closer to 16, even at the expense of compression, and get 17z down too.
it's okay if readers are affected".

## Intro

AD-001's block form stored structure, not values: each node's closes, lead gaps and lengths in close order. A decode
rebuilt the slots, gaps, lengths and checkpoints by matching each node's opens to its close, a serial walk. On an M3 that
made a block's decode 6.5 to 8.5 µs raw and 9.4 to 12 µs with LZ4, against 16z's 2.2 to 3.0.

Format 17 now stores 16z's pieces as they are: each block's codes, slots, gaps and lengths, at format 16's cells. It
drops one thing: of each block's checkpoints it keeps the first. A decode puts the pieces where 16z's does and sums the
gaps for the rest of the checkpoints (`reads::tape::f17::checkpoints`): one word of gaps a checkpoint at a byte's
width, its lanes folded, escaped lanes' values taken from the side part in order. Nothing is matched and no node's value
is filled in. Every read of a decoded block is format 16's, as before.

Pieces are raw (17) or LZ4 (17z), each where that saves a tenth, as 16z's are.

## Why checkpoints

`tape_lab`'s layout survey (`TAPE_LAB_LAYOUTS=1`, `f16::layout_sizes`) sized each block of the lab's homes in layouts a
reader could take in place:

- each block at its own widths saves 1 to 3% raw;
- slots and lengths split by leaves and inner nodes cost 3 to 9% more;
- the checkpoints are 9 to 14% of a block's LZ4 bytes (C, Python, JSON), and LZ4 does not shrink them.

So the checkpoints are the one part a decode can drop and rebuild without a walk.

## Measured (2026-11-30, an M3, `tape_lab`)

The tapes' bytes, without their presence and index, all LZ4 HC level 4 (the writer's):

| | C | Python | JSON |
|---|---|---|---|
| 16z | 1,541,828 | 1,560,380 | 3,963,792 |
| 17z | 1,394,468 (−9.6%) | 1,427,984 (−8.5%) | 3,178,968 (−19.8%) |
| AD-001's 17z (greedy LZ4) | about −21% | about −24% | about −33% |

A block's decode alone (`TAPE_LAB_DECODE`, a cache emptied in place), µs:

| | C | Python | JSON |
|---|---|---|---|
| 16z | 2.3 | 1.9 | 3.0 |
| 17 | 0.49 | 0.42 | 0.53 |
| 17z | 2.6 | 2.2 | 3.2 |
| AD-001's 17 / 17z | 6.5 / 9.4 | | 8.5 / 12.0 |

## Not taken

- **Reading 17 in place without a cache.** With its checkpoints stored, a raw 17 block is format 16's block: format 16
  is that format. The survey found no in-place layout that is more than 3% smaller.
- **AD-001's block form.** Its 8 to 13 more points of compression cost 3 to 4 times 16z's decode.
