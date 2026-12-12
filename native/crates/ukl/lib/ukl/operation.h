// ukl/operation.h: an operation's interface (decision 0736, Operations §3), declared once, in UKL.
//
// `DECLARE_KERNEL2(Library, Name, rows...)` is a kernel definition's head without a body: its rows are the
// operation's interface. Each slot is a buffer row: its access is the slot's mode (`ROBUFFER` read, `WOBUFFER`
// written, `RWBUFFER` read and written), its type the kind of block it takes (below), its name the slot's; a
// `RWBUFFER` of a scratch block is the operation's scratch (written and read inside it, nothing kept). Then one
// `ARGS` row: the params' structure, the Rust `params!` struct of that name (`ParamsLayout::ukl`).
//
// Before the `ARGS` row, a `REFERS` row names a slot's references, which its operation writes in the block's
// reference table first, in its header phase (AD-003 A4: "the operation that fills the block writes its header
// first"): `REFERS, slot, field, "n"`, the params' `n` pairs from field `field` on, each a block id then the offset in
// it (a `NONE` id refers to nothing). The runner adds the phase (`<name>_header`, from `<ukl/delta/op.h>`'s
// `delta_refer`) to the operation's twin and its UKL version alike. A `RUNS` row (`RUNS, slot, "", ""`) names a δ runs
// block the operation writes: where the directory made it and no writer has begun it, the header phase writes its
// header, from its shape and room in the params' tail (`<ukl/delta/op.h>`'s `delta_begin_runs`).
//
// The executor's registry is built from these declarations (`rerail_delta_exec`'s build reads them into its table of
// interfaces), and every version of the operation (its Rust twin, its UKL kernels) is registered against one. Nothing
// launches a declaration: on every backend it emits nothing.
#pragma once

// A slot's type: the kind of block it takes (`rerail_blocks::block::kind`), its bytes read through the slot.
typedef uint8_t ukl_facts_block;
typedef uint8_t ukl_scratch_block;
typedef uint8_t ukl_atoms_block;
typedef uint8_t ukl_control_block;
typedef uint8_t ukl_cache_block;
typedef uint8_t ukl_tape_block;
// Any block (`kind::ANY`): an operation over every block alike.
typedef uint8_t ukl_any_block;

#define DECLARE_KERNEL2(Library, Name, ...)
