# The `rerail-engine` rules: the new engine's coding requirements

Rules over the Rust of decision 0736's crates (`native/crates/{blocks,delta_core,delta_exec,delta_device,delta_twins}`),
each a requirement AGENTS.md, a decision or the user has set for that code, written as the syntax the old engine's
rules read. The old engine runs them (`rerail-engine test-rr`, `run-policies`); `scripts/check/check_engine_rules.py`
runs both:

```sh
python3 scripts/check/check_engine_rules.py            # each rule's tests, then every rule over the checkout
python3 scripts/check/check_engine_rules.py --list     # and list each Log rule's findings (none is Log today)
RERAIL_ENGINE=path/to/rerail-engine python3 scripts/check/check_engine_rules.py engine-host-never-sorts
```

A Steer rule holds on the tree, and a finding of one fails the check. A Log rule names code that still breaks it;
its findings are the work its requirement asks for. The Python checks in `scripts/check/` read the lines a commit
adds; these read the whole tree, so what came in unchecked (a merge, a moved file, a crate a check's list leaves
out) is seen too. The vocabulary they share is `docs/rule-syntax/lib/rust/rerail-engine.rerail`: test code (by file
name, and the items `#[test]`, `#[cfg(test)]` and `#[cfg(any(test, …))]` apply to), a call's name and arguments, and a
comment's mark on a line or the line above.

| Rule | The requirement | Mode | Findings |
|---|---|---|---|
| `engine-block-copies-marked` | Decision 0353: a call that copies values into another structure says which allowed kind it is (`// copy: load \| growth \| derived \| not block data \| index \| memory hierarchy`, `// copy (0353 step N)`) | Steer | 0 |
| `engine-copy-mark-kinds` | 0353: a copy's mark names one of those seven kinds, nothing else | Steer | 0 |
| `engine-no-zeroing-on-hand-out` | The user, 2026-11-26: no allocator, room, chunk or region zeroes what it hands out; no "a region reads zero" contract | Steer | 0 |
| `engine-host-never-sorts` | The user, 2026-11-24: "the host should not be sorting ANYTHING" (the executor's crates) | Steer | 0 |
| `engine-no-global-state` | Decision 0442, the twins' B1: no mutable static, cell, lock, atomic, `Once` or thread-local in the delta crates | Steer | 0 |
| `engine-block-layout-fields` | `Pod` holds no address; 32 bits where they fit; references across blocks are (descriptor, offset): no `usize`, `isize`, pointer or reference in a `Pod` struct | Steer | 0 |
| `engine-no-git-processes` | Decision 0497: gix, never a git process | Steer | 0 |
| `engine-no-machine-paths` | AGENTS.md: no machine's details in the tree: no home directory in a literal, tests included | Steer | 0 |
| `engine-no-language-labels` | No language knowledge in the generic layers (the user, 2026-11-26; REVIEW.md) | Steer | 0 |
| `engine-host-reads-blocks` | The user, 2026-11-30: "the memory is already on the GPU so the next step should stay there": no host read of a block (`dir.read`, a read pin, a block's bytes, a trace's state, a check of what launches wrote), but `// host point: leaves the engine \| enters the engine \| a message \| the run's answer \| launch` | Log | 74 |
| `engine-host-writes-blocks` | The user, 2026-11-30: "all computation should be happening in operations": no host write of a block (a write pin, `bytes_mut`, `set_word`, `RunsW`), but the runner binding a launch (`// host point: launch`) | Log | 54 |
| `engine-host-computes-over-blocks` | The same: no host walk of a layout (`Runs`, `Layer`, `View`, `State`, `Read`, a header's words) and no direct call of an operation's twin code; the runner places every computation, but the five marks the reads rule takes (AD-003) | Log | 111 |
| `engine-host-hashes` | The user, 2026-11-30: "The SHAs should be calculated in parallel in an operation": no host hash | Log | 2 |
| `engine-no-device-readback` | The user, 2026-11-30: "getting GPU memory onto the host can be terribly expensive": no `sync_host` when a launch or a flush ends; a move the runner placed is marked `// host point: a move` (AD-003's residency) | Steer | 0 |

The counts are this tree's. Three rules logged at first (5 zeroed hand-outs, 7 host sorts, 2 global states) and steer
since the code was fixed (decision 0736, "Three logged rules hold"). The copies rule logged 41 and steers since
2026-11-28 (below).

One mark excuses a zeroing: `// zeroing: fresh memory (…)` on a fresh allocation's call (`alloc_zeroed`, `calloc`),
where a reservation must read zero as an OS mapping does (`mem.rs`'s fallback for a platform with no mapping). It
never excuses a `write_bytes` or `fill`.

## What the copies rule logged, and where each went

- **Unmarked copies (0, of 41 on 2026-11-28).** 34 were not copies and carry their kind's mark: a key built in a stack
  array, a sort's or an encoder's scratch, a fact written once where it is computed (a twin's counts, a column's
  encoding, an interned text), a block or a vector that outgrew its room. Two are the memory hierarchy, a kind 0353's
  rule 3 names and the marks lacked (`copy: memory hierarchy`, and `copy: index` beside it): `blocks/src/region.rs`'s
  `m.upload(…)` makes a domain's image of a region current before its command (rule 3's "a driver that holds a
  device's image of a buffer and makes it current", rule 6's "the backend moves the bytes as that device needs"), not
  a home of its own; `delta_core/src/order.rs`'s eight prints read into a register. `BlockArray::copied`, which no one
  called, is gone. Of the six copies of block data into another block, five are gone, each now a read in place:
  - a chunk's documents and memo hits are references of two parts (a block's row in the table its readers bind, and
    an offset there; *Block References Across Blocks*): a tape's columns and a journal's entry are read where they
    lie, and `Block::copy_in` is gone;
  - a memo entry is written where it is kept, in the journal (`Journal::add_entry`; `place` and the maker's own
    writes, as `SegmentBytes::made` and a segment's writer do): `journal::add` and `journal::put` are gone;
  - `Facts`' and `Program`'s own roll-ups are gone, and `blocks::program` with them (*Delta-first engine primitives*
    §13: "its own full/cumulative-delta roll-up goes", the program a trace): the roll-up is the trace's, geometric
    (0736 O5).

  The sixth, `kept.rs`'s `KeptW::copy` (a merged kept file's rows into the merge's file), now runs only when the
  chain would hold more files than a launch binds (`kept::MAX_FILES`, 8) or its bytes are mostly replaced: rows
  stay in the file they were written in until then (the user, 2026-11-28; 0456 K4). It is a chain outgrowing its
  room, moved once (0353 rule 5), and carries `copy: growth`.

## Host computation: what the four Log rules list (2026-11-30)

The executor's crates (`delta_exec`, `delta_device`) are the host: they declare, bind and launch operations. Every
computation over a block is an operation (a twin and a UKL version), which the runner places by where its blocks lie
and what each place costs; a decision on what a launch wrote is the next operation's (a gate, a rerun, a room: 0731),
not a host branch. Operation code in these crates is left out (`in_operation`: a function that takes an operation's
`Ctx`, a signature's `*_facts` reader, and the functions they call), and so is test code. The findings, by file:

| File | HOST_READ | HOST_WRITE | HOST_COMPUTE | HOST_HASH | DEVICE_READBACK |
|---|---:|---:|---:|---:|---:|
| `delta_exec/src/answer.rs` | 2 | 2 | 5 |  |  |
| `delta_exec/src/boot.rs` | 6 | 5 | 15 |  |  |
| `delta_exec/src/cache.rs` | 1 |  | 2 |  |  |
| `delta_exec/src/contract.rs` | 13 | 5 | 12 |  |  |
| `delta_exec/src/dir.rs` | 1 | 6 | 1 |  |  |
| `delta_exec/src/drop.rs` | 4 | 2 | 8 |  |  |
| `delta_exec/src/files.rs` | 11 | 2 | 8 | 1 |  |
| `delta_exec/src/intern.rs` | 1 | 4 | 4 |  |  |
| `delta_exec/src/k0.rs` | 6 | 4 | 15 |  |  |
| `delta_exec/src/l1.rs` | 6 |  | 9 |  |  |
| `delta_exec/src/sym.rs` | 2 |  |  | 1 |  |
| `delta_exec/src/trace.rs` | 18 | 4 | 17 |  |  |
| `delta_exec/src/ukl.rs` | 1 | 20 | 14 |  |  |

Three places carry a host point's mark: the runner's descriptor table (`dir.rs`, launch), a document written to the
store's disk (`files.rs`, leaves the engine) and an atom's name for a message (`sym.rs`). The directory's two moves of a
device's bytes to the host (`to_host`, a host use of a block a device holds; `read_range`, the range a host read
names) carry `a move`, and count in `Directory::moved`. `ukl.rs`'s findings are the
registry's check cases, built on the host each time a runner starts.

## What the rules do not see

- Code a macro writes: a `structure!` struct's fields, or a `thread_local!`'s statics, are token trees.
- A copy written as a loop of stores, or a `collect()` of a block's rows: the rule names the calls 0353's check names
  (the copying calls, an upload, a row or a row's read made a `Vec`).
- Which code runs on the device path: `engine-host-never-sorts` holds the executor's crates whole.
- The UKL kernels' C (`crates/ukl/lib/`): the rules read Rust.
- A device runner's own reads of its control words (`delta_device`'s `read_back`, a local `word(at)` over the mapped
  state): a read per command, of the meters a rerun needs. They go when the reruns are the device's (0731's phases).
- Host computation over values already on the host (a `Vec` of ids, a digest mixed): the rules name block reads and
  layouts, and a value that came from one is flagged where it was read.
