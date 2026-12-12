# The `rerail-engine` rules: the new engine's coding requirements

Rules over the Rust of decision 0736's crates (`native/crates/{blocks,delta_core,delta_exec,delta_device,delta_twins}`),
each a requirement AGENTS.md, a decision or the user has set for that code, written as the syntax the old engine's
rules read. The old engine runs them (`rerail-engine test-rr`, `run-policies`); `scripts/check/check_engine_rules.py`
runs both:

```sh
python3 scripts/check/check_engine_rules.py            # each rule's tests, then every rule over the checkout
python3 scripts/check/check_engine_rules.py --list     # and list each Log rule's findings
RERAIL_ENGINE=path/to/rerail-engine python3 scripts/check/check_engine_rules.py engine-host-never-sorts
```

A Steer rule holds on the tree, and a finding of one fails the check. A Log rule names code worth a look: its findings
are information for a design, not a count to drive to zero. The vocabulary the rules share is
`docs/rule-syntax/lib/rust/rerail-engine.rerail`: test code (by file name, and the items `#[test]`, `#[cfg(test)]` and
`#[cfg(any(test, …))]` apply to), operation code, a call's name and arguments.

Every rule reads the new engine's crates only (the user, 2026-12-01: "you may exclude the old engine from the
rules").

## No marks

A rule names code by what the code is: its calls, its place (a test, an operation, a function that counts the move
it makes), never by a comment beside it. No rule takes a mark that excuses a line, and a mark is a finding of its own
(`engine-no-opt-out-marks`): `// copy: …` (0353's kinds), `// copy (0353 step N)`,
`// host point: …`, `// zeroing: fresh memory`. `check_engine_rules.py` also refuses a rule, or the rules' library,
that reads a comment (takes a comment node, or a relation made of one): then no wording of a mark can excuse a line.
Where a rule names code that is right, the rule is wrong; a change to a rule goes to the user first, designed: its
true and false positives, its false negatives, and what it does with each (the user, 2026-12-01).

| Rule | The requirement | Mode |
|---|---|---|
| `engine-no-opt-out-marks` | The user, 2026-12-01: "any attempt at opt-outs for your rules a violation"; "any // copy: mark must become an error" | Steer |
| `engine-no-zeroing-on-hand-out` | The user, 2026-11-26: no allocator, room, chunk or region zeroes what it hands out; no "a region reads zero" contract. A fresh allocation's zeros (`alloc_zeroed`, `calloc`) are not a hand-out's; a hand-out's helper zeroing (`try_alloc_chunk` calling `zero(p, n)`) is | Steer |
| `engine-host-never-sorts` | The user, 2026-11-24: "the host should not be sorting ANYTHING" (the executor's crates) | Steer |
| `engine-no-global-state` | Decision 0442, the twins' B1: no mutable static, cell, lock, atomic, `Once` or thread-local in the delta crates | Steer |
| `engine-block-layout-fields` | `Pod` holds no address; 32 bits where they fit; references across blocks are (descriptor, offset): no `usize`, `isize`, pointer or reference in a `Pod` struct | Steer |
| `engine-no-git-processes` | Decision 0497: gix, never a git process | Steer |
| `engine-no-machine-paths` | AGENTS.md: no machine's details in the tree: no home directory in a literal, tests included | Steer |
| `engine-no-language-labels` | No language knowledge in the generic layers (the user, 2026-11-26; REVIEW.md) | Steer |
| `engine-no-device-readback` | The user, 2026-11-30: "getting GPU memory onto the host can be terribly expensive": no `sync_host` when a launch or a flush ends. A readback (`sync_host`, `sync_host_range`, `drop_copy`'s write-back) is allowed only in the directory's three moves, `to_host`, `read_range` and `reserve_room` (`delta_exec/src/dir.rs`), each counted; 0 findings. Which reads meet a device-held block is a run-time fact: the replicas tests count the moves (`Directory::moves_by_use`) | Steer |
| `engine-host-computes-over-blocks` | The user, 2026-11-30: "all computation should be happening in operations": the host loops over no block's rows (a `for`, `while`, `loop` or iterator step whose body reads `r.get(i, c)` or `r.diff(i)`), walks no relation or trace (`Read::matching`, `Read::scan`, `live_ids`, `View::chain`, `State::chain`) and reads no tape (`reads`). A word read once (an answer, a count, a length, a reason) is not computing | Log |
| `engine-host-hashes` | The user, 2026-11-30: "The SHAs should be calculated in parallel in an operation": no host hash | Log |
| `engine-block-copies-kept` | Decision 0353 and AGENTS.md: "does the engine now keep the data in a second structure of its own that readers read instead?" A structure with an entry per row of a block or node of a tape, named where it is built: a field (`KEPT_ROWS`), a staging local (`STAGED_LOCAL`), a caller's buffer (`STAGED_BUFFER`), a second room (`ROOM_COPY`), a macro it cannot read (`MACRO_UNREAD`). A `Vector` of derived entries counts (the user, 2026-12-01); a relation's writer given a rule's head does not. 28 findings over the new engine's crates (2026-12-01), none false | Log |
| `engine-no-raw-neon-or-arch-simd` | No raw NEON or ISA-specific `core::arch` / `std::arch` SIMD imports, intrinsics, or vector types outside the SIMD backend crates (`simd`, `simd8/src/lib.rs`, `ukl_lanes`, `ukl_rust`, `ukl_vec`, generated `ukl_aot/src/*_w{8,32}.rs`): use `rerail_simd`, `rerail_simd8`, or `rerail_ukl_lanes::wide_ops` instead (`_rdtsc` and `_mm_prefetch` hints allowed) | Steer |
| `engine-no-128bit-simd-lanes` | No hardcoded 128-bit SIMD lane widths (`Simd<u8, 16>`, `u8x16`, `u16x8`, `u32x4`, `i64x2`, `uint8x16_t`, `__m128i`, `v128`) outside the SIMD backend crates (`simd`, `simd8/src/lib.rs`, `ukl_lanes`, `ukl_rust`, `ukl_vec`, generated `ukl_aot/src/*_w{8,32}.rs`): use lane-count-generic or wide (64-byte / 256-bit / 512-bit) SIMD shapes | Steer |
| `engine-no-128bit-clif-vectors` | Tracks hardcoded 128-bit Cranelift IR vector types (`types::I8X16`, `I16X8`, `I32X4`, `I64X2`, `F32X4`, `F64X2`) in JIT emitters (`compiler`, `ukl_vec`) so codegen is parameterized by vector width (128 / 256 / 512 bits) | Log |

## Removed (2026-12-01)

`engine-host-reads-blocks` and `engine-host-writes-blocks` named every host read or write of a block but those marked
as a host point. With the marks ignored they found 25 and 10 lines: the reads' two true ones (a lookup's rows matched
on the host, an operator run on the host) are `engine-host-computes-over-blocks`' too, and every write was the runner
binding a launch or the host's own input entering. A read is not the cost; the host computing over it is, and bytes
crossing from a device (`engine-no-device-readback`). They are gone with their marks (the user, 2026-12-01: "the rule
is the problem"), and so is the reads rule's exit criterion ("a step is done when its functions read 0"), which made
the counts the goal.

`engine-block-copies-marked` and `engine-copy-mark-kinds` named a block read whose result lands in a structure, unless
a `// copy:` mark said what kind of copy it was: the marks decided the findings. `engine-block-copies-kept` replaces
them, naming the structure by what the code builds.

## What the rules do not see

- Code a macro writes: a `structure!` struct's fields, or a `thread_local!`'s statics, are token trees.
- Which code runs on the device path: `engine-host-never-sorts` holds the executor's crates whole.
- The UKL kernels' C (`crates/ukl/lib/`): the rules read Rust.
