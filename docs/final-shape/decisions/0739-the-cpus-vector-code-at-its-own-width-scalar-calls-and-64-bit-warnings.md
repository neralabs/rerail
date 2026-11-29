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

## Prior work

No index in `prior-work/` covers vector code generation. Decision 0567 (UKL as Rust) is the generator's own
record, and this record extends its step 3 (the Rust) to widths below 32 for whole kernels.
