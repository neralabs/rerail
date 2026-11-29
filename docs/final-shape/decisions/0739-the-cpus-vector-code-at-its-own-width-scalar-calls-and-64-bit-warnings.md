# 0739: The CPU's vector code at its own width: scalar calls, and a warning at each 64-bit lane operation

Status: built (2026-11-29), in rerail-ukl-vec's Rust generator (`rs.rs`) and the CPU device's delta groups.

## The user's requests (2026-11-29)

1. "A whole kernel can't run below 32 lanes yet, because most delta kernels use SIMD-group operations and barriers,
   which the generator refuses at narrower widths. --> fix this. The natural width for the CPU is usually 4 or 8, or
   maybe 16 on AVX-512"
2. "each function should be able to have a scalar version. Calls that apply to a small number of lanes or are on
   very cold paths should call the scalar version in a loop. We can use UKL_LIKELY / UKL_UNLIKELY / UKL_COLD analysis
   for this"
3. "we need to drastically reduce the number of 64 bit operations in vector code. Please make the compiler warn where
   we are using them."

## 1. A group of one SIMD group at any width

`rs::kernel_group` wrote a kernel for groups of one SIMD group of 32 lanes only. It now takes the width (4, 8, 16 or
32). A group is one chunk of `w` lanes, so its barriers are met where they are written, and its SIMD groups'
operations (ballot, reductions, shuffles) run across the chunk's lanes. The shuffles' lanes are the group's
(`& (w - 1)`, `< w`).

- The CPU device's delta groups are 8 lanes (rerail-delta-device's `CPU_GROUP`): two NEON registers. The program
  text defines `UKL_SIMD_WIDTH` as the group. `delta_files` reads the width from the programs' `DELTA_TG`, one width
  for all of them.
- `rerail_ukl_vec::preprocess` no longer predefines the width, so a program's own define stands. The vector shim's
  default of 32 applies otherwise. `preprocess_at(w)` sets the width explicitly.
- At two registers the generator wrote each operation out per register and per lane, and the delta kernels' Rust
  was 7.1 MB, 3.4 times the 32-lane Rust. A group's operations are now always the prelude's over its registers
  (`rolled`). At 8 lanes the delta Rust is 1.8 MB, against 2.1 MB at 32 lanes.

AVX-512's 16 lanes is a width the generator takes, but the Rust it writes is NEON's (aarch64): an x86 back end is
not part of this record.

## 2. A scalar version of each function, called once a lane

A function's instance of one value (every parameter one lane's) is its scalar version. A call that runs it runs
it once for each running lane, in a loop over the lanes' bits (`one_calls`). The scalar version is used:

- **Always,** on a cold path. That is a call in the side of an `if` that its hint says few lanes take (`UKL_UNLIKELY`'s
  first side, `UKL_LIKELY`'s second), where the chunk's lanes part. It is also a call of a cold function: on the
  vector path `UKL_COLD` and `UKL_RARE` declare `cold` (`backend.h`), and lowering records it (`Func::cold`).
- **Where few lanes run** (at most `FEW`, 2), tested when the call runs: for a call of a function written as a call
  (`joins`) where the lanes may be apart. The lanes' instance runs otherwise. A `?:` arm's call works as before, now
  through the same code.

Only a function with no cross-lane effect qualifies (`lane_free`: no lane id, SIMD-group operation, barrier or
atomic). Its value must be of 32 bits or fewer, of 64, or none, and no argument may be a thread variable's address.
Any other call is the lanes' instance.

## 3. The compiler's warning at each 64-bit lane operation

Vector code holds a lane's 64 bits in two registers' halves. Each operation on them is two or more 32-bit
operations, with a carry between them, and it takes twice the registers. The generator records each one it writes
(`rs::wide_ops`), at its statement's place in the source: a 64-bit arithmetic or logical operation whose high
halves are not known to be 0, a sign extension to 64 bits, a load or store of a lane's 64 bits, and a SIMD-group
operation of 64 bits. It does not record a value of one lane, an address (a base and a lane's 32-bit index), or
an operation that stays 32 bits because the high halves are 0. `delta_files` returns them, and `ukl-delta-rust`
prints each as `warning: a 64-bit lane operation: SITE: FUNCTION: OPERATION`.

So that a warning can name a line, each expression statement of the kernel tape now carries its site (`Expr`'s
`[site]`), as `if`, the loops and `return` already did.

At 8 lanes the delta kernels' Rust had 1557 of them when the warning was built: 683 additions, 357 loads, 73
stores, and the rest compares, products, shifts and masks. By source, the sketch (`ukl/delta/sketch.h`) had 407, the
trace program 171 and the relation reads (`ukl/reads/relation.h`) 145. By function, `desc_row` had 87: its binary
search runs on 64-bit `lo`, `hi` and `n`.

With the scalar calls, the delta Rust is 2.16 MB (it was 1.82 MB before them).

## 4. Fewer 64-bit lane operations: 1557 to 701

The warnings showed where the 64-bit operations come from. Each step is measured as the count the delta kernels'
Rust has at 8 lanes:

| Change | Count |
|---|---|
| When the warning was built | 1557 |
| A function written once for its calls has two instances: one for calls whose arguments are each one value (`one_valued`), one for the others. Joined into one instance, one call with a lane-varying argument made every call 64-bit lane code; `desc_row`'s table, the same for the whole launch, was each lane's pointer. | 1209 |
| A phase's item is no longer each lane's. `delta_instance` returned the instance's first group through a pointer to a thread variable, and in vector code a write through such a pointer is each lane's. `delta_first` returns it as a value (`ukl/delta/op.h`). | 895 |
| `desc_row`'s search is 32-bit (`rerail_blocks::gens::DESC_READS`). | 864 |
| The atoms reads take a block's offsets, counts and ids as 32 bits (`ukl/delta/atoms.h`), a 64-bit word read at its low half, as the other delta reads do. The intern kernel's single-thread table insertion is a call (`intern_place`). | |
| A branch only one lane can take runs its calls as the scalar version: the side of `lid == k`, alone or `&&` another condition (`one_lane`), and what follows `if (lid != k) return;`. That covers the sketch phase's thread that adds the rows. | 701 |

The delta Rust is 2.10 MB. What is left is mostly the relation reads (`clif_col_at`, `clif_rel_group`,
`clif_rel_get`), the sketch's decoder (`sk_decode_in`), and the window reads (`ukl_stc_window`, `ukl_ld_window`):
64-bit values or byte offsets per lane in the kept formats. A text's hash (`atom_hash`, the host's `hash_bytes`) stays
64 bits: changing it changes the format.

## 5. The user's rules for what is left (2026-11-29)

1. "for uglykl, it should respect the types. int64_t and int32_t are easy to distinguish."
2. "for blocks, yes. The blocks can be 4GB and the generated code should be 32 bit offsets. If we arrange for
   alignment on the items, we can have more."

So a kernel source's `int64_t` and `uint64_t` are 64 bits as written: the generator infers no narrower range for
them. A row's values, a digest and a hash stay 64 bits; a count or an offset is narrowed in the source, where it is
declared.

**The block reads (rerail-clif's `ukl.rs`).** A block is at most 4 GiB. The demanded-bits pass (`low_words`), which
made the tape's offsets 32-bit, now runs for every read that stays in one block (`reads::one_block`): every read of
a block's family but the atoms' and the caches'. In those reads:

- every address is an offset in the block: a load's, a store's and an atomic's;
- a call's descriptor is one;
- the descriptor offset a read takes (`a0`, the lines' `la`) is a `uint32_t`;
- the offset that `rows_col`, `col_at` and `rows_at` return is a `uint32_t` (`reads::OFFSET_RESULTS`).

A 64-bit value whose every use reads only its low word is a `uint32_t`, with the same low bits, and a 64-bit word
read only for its low half is its 32-bit load. A comparison, a right shift, a division and a value returned read the
whole value, and stay 64 bits.

The atoms' reads keep 64 bits, because they hold the launch's blocks' addresses (decision 0478). So do the caches'
(`verdict_*`, `text_*`, `cache_*`), because a cache may lie anywhere from its base (decision 0353 step 4b). Making
them 32-bit at first made the device refuse every stratum that reads a text ("a text read of a symbol the atoms
directory does not hold"): an atoms run's address is not an offset in the directory's block.

**One copy of a thread's structure of one value (rerail-ukl-vec).** A thread's structure is held in memory when its
address is passed or an array is in it. Such a structure was one row a lane, even when every lane holds the same
bytes. Every pointer read from it was then each lane's 64-bit value, and so was every address computed from it. The
trace program's `keys_of`, `sw_of` and `ix_of` were three such structures. Now:

- the analysis records each variable's writes' most varying level, joined with the control, the address and the
  returns they are under;
- a variable's node whose writes are all of one value is marked `ONE`;
- the generator writes such a structure as one copy (`[u8; size]`), at one address.

**Counts.** The block reads and the one-copy structures took the count from 701 to 549.

What is left is mostly 64 bits by type:
- a row's values (`int64_t`);
- the sketch's varints (`sk_decode_in`, its stored format's);
- the digests and hashes;
- the tape's reads of 64-bit words;
- the atoms' and caches' addresses.

## Prior work

No index in `prior-work/` covers vector code generation. Decision 0567 (UKL as Rust) is the generator's own
record, and this record extends its step 3 (the Rust) to widths below 32 for whole kernels.
