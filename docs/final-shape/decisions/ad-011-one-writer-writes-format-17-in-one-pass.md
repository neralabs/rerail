# AD-011: One writer, parameterized by format, writes format 17 in place in one pass

Status: built (2026-12-01) for every producer of a document's tape; the tapes the C preprocessor, uglycl and the
`.rerail` parser keep for their own readers are still written as format 16 (below, "Not yet").

## Intro

AD-010 had format 17 made two ways: the writer kept a record of its nodes and laid the tape from it at `finish`
(`g17::lay`), and a producer that wrote format 16 alone (the compiled transducer, the C preprocessor, uglycl) had its
16 home converted (`g17_with`) in `TapeImage::written_16`. The user (2026-12-01):

> all must write 17 directly including the lean parsers. abstract out and parameterize the writers so that they write
> in place in one pass and dont convert

## Decision

### 1. One writer, given its format

`rerail_tape_format::Format` (`F16`, `F16Z`, `F17(Holds)`; its names, `parse`, `from_env`, the store's version) moves
from lang into the tape crate, so every producer and the engine take one definition. The engine reads it once a run
(lang's `OfRun::of_run`: `RERAIL_TAPE`, or a test's thread setting); a producer outside the engine (a lean crate's
`Named`, the compiled Kotlin and Python parsers) reads `Format::from_env`.

The writer (`f16::Writer`) is given the format in its `Document` (`z`, `g17`) and, for 17's places, the named codes
(`Document::named`: the set the auxiliary index is built with, `Grammar::aux_named`; else the language's own,
`Lang::named_codes`, from its table's names). `Sixteen` carries both for the lean parsers' writer. Every path into the
writer takes them: the ops (`open`, `leaf`, `close`, `commit`, `retag`, `set_start`), the cursor (`writer16::Cursor`,
JSON's tier 2), the compiled transducer's CLIF ops, `write_present`, the interpreter's `stream::image16_by`.

### 2. Format 17's ops write each node where it lies

`writer16::g17` holds format 17's ops over the writer's state, as `writer16`'s are format 16's. An open writes all its
group holds of the node that the open knows: the code byte (in the codes' part), the start or gap, the step to its
parent and its place among its named siblings (the parent's open frame counts them), its line (a cursor moved along
the newline index), its presence bits and its fault. Its close writes its size, its length and its end's lines. A
value past its byte is escaped: its list's mask marks the node and the value is kept as written (node and list, value:
8 bytes), and `finish` places each kept value at its rank among the list's marked nodes (a popcount of the masks), the
last kept for a node winning, as format 16's writers from the middle place theirs (decision 0726): no sort. A retag
rewrites the code byte and moves the open parent's count; one that changes a closed node's namedness has `finish` make
every family again, and one that changes a code has it make the presence again. `set_start` rewrites the gaps and
lines either side.

`finish` lays the tail after the groups in the same buffer: the codes, the line groups, the side lists, the newline
index and the header, then the presence and the auxiliary index after them. The tape's part is at a cache line
(`g17::aligned_room`, grown at one) and is given out as the tape's home (`Tape17::from_home`): no copy, and
`Writer::recycle` takes it back as the next tape's part.

The new parts are the state's (`CODES17`, `LINES17`, `MASKS17`, `KEPT17`, `NAMED17`, `VARS17`, `OPS17`), in
`rerail_clif::writer::State` and `writer16::State` alike.

### 3. The compiled transducer's ops call format 17's

The compiled transducer's tier 2 calls the writer's ops as CLIF functions defined in its own module (`define_ops`).
Each public op defined there begins with a test of the state's flag `G17`: where it is set, the op calls the host's
format 17 op (Rust, `writer16::OPS17`, a C function each, whose table the state's `OPS17` part points at) and returns
its result. Format 16's body is unchanged, and the ops `funcs()` gives the device backends have no such branch. One
implementation of format 17's ops serves the host writer, the cursor and the compiled program.

### 4. Nothing converts

`TapeImage::written_16` holds each tape as its writer wrote it. `g17_with`, `g17_of` and `g17::lay` are the tests' and
the lab's (behind `test-hooks`): the oracle the writer is held to.

## Measured

The lab's `write` rows (`tape_lab --profile profiling`, the 200 C files of 517,587 nodes replayed through the writer's
ops, a commit a node, an auxiliary index laid from the record; this Mac at a load of 14 to 23; the faster of two
passes, the second of two runs), ns a node:

| variant | write 16 + `g17_with` | the writer in the format |
|---|---|---|
| 16 | | 83.1 |
| 17p | 103.4 | 67.4 |
| 17 | 147.4 | 75.2 |
| 17b | 99.0 | 65.5 |

AD-010's record-then-lay writer took 75.2, 133.2 and 81.6 (17p, 17, 17b) at a load of about 18.

## Tests

- `f16::tests::the_writer_writes_format_17_as_the_conversion_makes_it`: the writer's 17 is `g17_with`'s of its 16,
  byte for byte, its presence and index too, in 17p, 17, 17l and 17b, by the ops, by the ops with retags and moved
  starts (nodes opened with another code and an earlier start), and by the cursor.
- `rerail-cpu-stream`'s `tier2_writes_format_16_by_the_ops` and `edits_of_nodes_passed_reach_the_ops`: the compiled
  program's tape (its retags included) is the interpreter's in every format of `Format::ALL`.
- `rerail-parser-tests`' `json_rusts_tapes_are_the_jits`: JSON's compiled program and its Rust cursor write the same
  tape in every format.
- The Kotlin and Python compiled parsers' tests against their lean parsers, both now in `RERAIL_TAPE`'s format.

## Not yet

The tapes the C preprocessor (`rerail_c_pp::tape::image`, and the directive grammar's in `rerail_c_directives`),
uglycl and the `.rerail` parser (`rr_syntax`'s own `tape`, `rr_parser`) write for their own readers are asked for as
format 16 by name (`Format::F16`), as those readers take `Tape16`. They are read in the process that writes them and
never stored; making them the run's format is making those readers format-generic (`Written::reader`, `AnyTape`).
