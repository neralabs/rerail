# 0731. UglyCL: programs of UKL kernels, launched by the runtime

Status: accepted in part (2026-11-28): the user's four choices below. The design itself is a proposal, on its review
page ("UglyCL Operator Language", https://claude.ai/artifact/JYDM4NWWrquMv1sBz1ubXc), and is not decided here.

## The user's request (2026-11-28)

"Please take a look at the MLDB code that launches UglyKL. There is logic there to allow uglyKL kernels to identify
the bounds and sizes required, to automatically add scratch buffers and things like that, and to allow uglykl kernels
to be launched with most of the memory and launch management taken care of. I would like to bring that in to this
tree (in Rust), and to extend it with uglycl, a domain-specific compute operator language which allows chains of
computation involving many kernels and launches to be specified and run, including things like retries on
insufficient memory, launching of many different types of kernels selected on with runtime data, queues, etc.

The goal is that the high-level algorithms that call the code can be generated. We should be able to lower these to
either Rust code AOT, an IR that can be interpreted, or UglyKL device code which does it on the device side via device
enqueues. [...] In the end, I want most logic to be specified in terms of combinations of uglykl functions and all the
mechanics of launching them handled by code generation or the runtime."

Then, on the first revision of the page: "we also need to handle:
1) CPU support (launching either a) a Rust-optimized (probably SIMD) kernel, b) uglykl compiled to SIMD rust or c)
uglykl compiled to the debug host version via C++ coroutines), plus threads and stack shared memory and all that stuff
2) libraries and avoiding massive compile times and inlining
3) launching of slower kernels (eg interpreted) whilst waiting for compiled kernels to be ready
4) exceptions and error message reporting from the kernels, as well as debug prints
5) don't forget about multi-kernel launches (which will need to be lowered into launches of multiple kernels, each
with its own filter on a list)
also take a look at the abstraction design branch to see another place that we want to use it"

## Decided (the user, 2026-11-28)

1. **The host reads device data only through the driver.** "hosts can't read device data except via the GPU driver
   primitives; that way we can run on non-coherent or non-accessible device memory. Coherent memory can be an
   optimization but can't be assumed."
2. **A kernel's launch facts live in its kernel definition's rows**, and the macro is renamed: `DEFINE_KERNEL2` becomes
   `UKL_DEFINE_KERNEL`.
3. **The consumers, in order:** the random forest's training, then its prediction, then the join program.
4. **Text first.** "start with text. I want to get rid of Rust code." The forest's Rust registrations
   (`randomforest_kernels_grid.rs`) and hand-written launch sequence (`randomforest.rs`) are to be replaced by
   UglyCL text and the kernels' rows.

## What the survey found (2026-11-28)

- MLDB's grid runtime: the C++ in `forest/src/mldb/block/` (mldb@e3caed6f), and a partial Rust port,
  `gpu/device/src/mldb/block/compute_kernel_grid.rs`. The port has registrations, length expressions, tuneables,
  constraints and their solver, grid expressions, threadgroup scratch from tuneables, binding by name, and
  `GridLaunchPlan`. It lacks memory regions, events, the multi-device context, and constraints over device memory.
  Only the forest uses it.
- The engine's kernels declare each buffer's length in their rows, and no host code reads it. Their launches bind by
  position and give their groups by hand.
- Orchestration has been built by hand in each of: the join program (0603, 0648), setfix on the device, the label
  passes, the preprocessor (0653), JSON's tiers (0726), the forest, and the delta executor (0686, on
  abstraction-design). That last has its own runner, registry, count kernels, rounds and overflow reruns.
- On the CPU all three forms the user named exist: hand-written SIMD Rust (`rerail_ukl_rust::join_program`), UKL
  compiled to SIMD Rust (`ukl_vec`'s `rs.rs`, checked in), and the debug host build with a stackful coroutine a thread
  (`compute_kernel_cpu.rs`, `ukl_cpu_shim.h`).
- 0028 and 0324 retired G's rule-matching grid, not MLDB's grid compute kernels.

## Steps

The page's order of work. The first is the rename (2 above). The CPU's Rust is keyed by a digest of the source's raw
text (`rerail_ukl_rust::digest`), so the rename rewrites `JOIN_PROGRAM` and `LABEL_PASSES_16` in the same commit,
through the tests that write them.
