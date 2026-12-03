# AD-001: Format 17: 16z's blocks with frame records, an optional dictionary per tape, and optional text in 2 KB chunks

Status: decided (2026-11-30), by the user. On the form: "please call this format 17". On the chunk size: "let's do 2kb chunks
+ dictionary". On the format's choice: "that should be chosen by the writer, default 16. We need to be sure that we can
identify the format tape by tape". On the dictionary: "The dictionary should be something that can be skipped if we
don't want to pay to write it". Design and measurements: the page "Format 17"
(https://claude.ai/artifact/BSMgZj8hqBLWHDvDtbXSce). Measured by `native/crates/python_lean/tests/z16_next.rs`.

## Intro

Format 17 replaces 16z. It keeps format 16's blocks of 1,024 nodes and the cache entry every reader reads, and drops
what a block can rebuild:

- the checkpoints;
- the slots;
- the gap and length columns.

The block stores instead:

- a leaf bit and a count of the subtrees each node closes;
- each node's lead gap;
- the lengths of one-node subtrees and the tail gaps;
- a frame record: the block's open ancestors, the nodes it leaves open, and its first start and line.

That makes each block decode alone, by prefix sums. Two parts are optional:

- **A dictionary**, one per tape, stored in the tape and counted in its size. A writer may skip it.
- **The text** of the tape, as 0156 §6's stream of pieces: lead gaps, leaf terms and tail gaps. Their ids replace the
  gap and length columns, and the tape then needs no source.

The writer chooses the format, and format 16 stays the default. Each tape names its format by its magic, so a store
reads any tape whatever the run's default.

## The text's pools

- **Two id spaces**, GAPS and TERMS, numbered from 1, most frequent first.
- **Id 0 means "seen once"**: the piece's bytes come next in ONCE, in source order.
- **Each entry stores** its length, its newline count and the line starts within it.
- **The pools are stored in 2 KB chunks, each coded with LZ4 against the tape's dictionary.** A small table of each
  chunk's first id finds an id's chunk.
- A read decodes one block of nodes and one 2 KB chunk into the cache. That fits L1, and it fits a threadgroup's memory
  on the device.

## Measured (2026-11-30, HC 12)

The inputs are the 300 Python files of corpus0 and 10 simdjson JSON examples. Each "with a dictionary" figure counts the
dictionary's bytes.

| | Python | JSON |
|---|---|---|
| Format 16 tapes | 2,226,298 | 5,239,950 |
| Today's 16z | 1,559,144 | 1,771,652 |
| Format 17 | 1,039,494 (−33.3%) | 640,944 (−63.8%) |
| Format 17, with a dictionary | 966,032 (−38.0%) | 502,758 (−71.6%) |
| Format 16 + zstd source | 2,938,577 | 7,149,182 |
| Format 17 + zstd source | 1,751,773 | 2,550,176 |
| Format 17 with text, 64 KB chunks, no dictionary | 1,682,434 | 3,062,610 |
| Format 17 with text, 2 KB chunks, fixed dictionary | 1,740,714 (+3.4%) | 3,146,599 (+2.8%) |
| Format 17 with text, 2 KB chunks, no dictionary | 1,773,589 (+5.4%) | 3,906,619 (+27.6%) |

Checks, all passing:

- every block decodes alone to the tape's slots, starts and lengths;
- the pieces rebuild each source byte for byte;
- the pieces' newline counts are the tape's.

## Open

- **The last node's slot.** A leaf with no next node has no rule in the reference decoder yet (one node per file).
- **The text costs more than zstd source on numeric JSON** (canada, mesh, marine_ik): LZ4 against zstd, on pieces seen
  once.
- **Steps 1 and 3–7 of the page remain:**
  - 1: the store's key;
  - 3: the stored form;
  - 4: the three decoders;
  - 5: the writers and the dictionary build;
  - 6: text reads;
  - 7: matching over pieces.
