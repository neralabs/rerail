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

## Built (2026-11-28)

**The rename.** `DEFINE_KERNEL2` is `UKL_DEFINE_KERNEL` in every shim and source (docs keep the old name where they
quote history). `JOIN_PROGRAM` and `LABEL_PASSES_16` are the digests of the renamed text.

**Kernel compile time** (the user, 2026-11-28: "get a handle on kernel compilation speed please. They need to be
light, by controlling inlining and using libraries as much as possible."). Measured on the M3 from an empty store,
`rerail-engine kernels compile --threads 4`, all 32 fixed kernels:

| | wall | front end (summed) | back end (summed) |
|---|---|---|---|
| before | 88 s | 56 s | 168 s |
| only what a kernel reaches defined | 75 s | 25.6 s | 145 s |

- A split source's units (decision 0571) each carried the whole library: 28 units of about 473 KB each for the
  join's. Each unit and kernel now defines only the functions it reaches (`rerail_ukl::split::reached_only`); every
  other function keeps its declaration. A unit is about 160 KB. A forward declaration is not a use; a directive's
  names are (a source not yet preprocessed). `RERAIL_METAL_REACH=off` compiles every body, for measuring.
- The back end compiles each pipeline from what its function reaches, so unreached bodies cost only the front end.
  What is left is reached code: `label passes 16`, `label sweep 16`, the join's `axis_count` and `axis_write`, and
  `join_phase` take 20–50 s each.
- Preprocessing is not the cost: 30–40 ms a library (`ukl_pp`, the join's and the label passes' sources).

**Static declarations** (the user, 2026-11-28: "MLDB has a way to turn the kernels into static declarations without
needing to run the preprocessor at runtime"). MLDB's CPU shim made each kernel a `Name_ArgInfo` table and a static
registration. Here, `UKL_DECLARATIONS` makes the CPU shim write each `UKL_DEFINE_KERNEL` and `UKL_REFLECT_STRUCT` as
one marker, and `rerail_ukl::declared` reads them. The forest's build step writes its kernels' rows and structures
as statics (`randomforest_kernels_grid::declared`). Its test holds every grid registration to its kernel's declared
rows. The rows had 30 bounds that differed from the registrations, which are the host's allocations
(`bucketNumbers` is `nf + 1` words, `directions` `ceil(numRows / 32)`). The rows now carry those bounds.

**The forest's parameters from its rows.** The grid registrations (`randomforest_kernels_grid.rs`) no longer list
parameters: each takes its kernel's declared rows, each buffer and threadgroup row by name and bound, and each field
of its `ARGS` structures (138 `add_parameter` calls removed). A registration still holds its dimensions, tuneables,
constraints and grid expression.

**The contract rows (Order step 1).** A kernel's launch facts are rows of its `UKL_DEFINE_KERNEL`, in the rows'
four-field form: `DOMAIN, T, name, "[extent]"` (a dimension and the program's extent it takes), `TUNE, T, name,
default` (a tuneable; its default an expression over the launch's other knowns), `SOLVE, T, name, "expr"` (the
solver learns `name == expr`), and `GRID, T, groups, "[..]"` and `GRID, T, threads, "[..]"` (the launch's groups
and a group's threads). The buffer roles `OUTBUF`, `ROOM`, `WORD` and `SCRATCH` are read-write buffers, and `LOCAL`
is threadgroup memory, on every backend (`ukl_macros.h`; `rows.rs` and the OpenCL and Vec runtimes read them). A
fact is no parameter: each shim's inner parameter wrapper drops its row whole (`__UKL_UNLESS_FACT`). The engine's
23 kernel sources preprocess to the same text as before on Metal, CUDA, the CPU, OpenCL and Vec.

- The grid runtime makes a kernel's template from its rows (`GridComputeKernelTemplate::from_declared`), and a
  launch takes the program's host scalars as knowns (`plan_with`): no grid vector. A tuneable's default yields to
  `RERAIL_TUNE_<name>` (`RF_LOCAL_BUCKET_MEM` is `RERAIL_TUNE_localBucketMem`). The declarations' static types are
  `rerail-ukl-rows`, a crate with no dependencies, since `rerail-device` is below `rerail-ukl`.
- Before the registrations were deleted, a test held each of the 17 to the template from its kernel's rows:
  dimensions, parameters, tuneables' values, constraints, grid and block, all equal.
- `randomforest_kernels_grid.rs` is deleted. Kernels are named by their functions (`decompressRowsKernel`, not
  `decodeRows`), and `randomforest_kernels_metal::kernel` makes each from its rows. The prediction group's threads
  are `predictForestKernel`'s `threadsPerGroup` row. Its device tests are `testing/randomforest_device_test.rs`.

**UglyCL text, the checker and the interpreted lowering (Order step 2).** `rerail-uglycl` parses a program (its
host scalars, its buffers as `in`, `out`, `inout` or `word` of an element type, a launch bound, and a body of
launches, `for`, `if` on host scalars and `break`). It checks the program against the kernels' declared rows:
every buffer row of each launch is the program's, of its type, and not written where the program has it `in`; a
`WORD` row is a word; each launch fact's names are known from the host scalars, the loop variables, the tuneables
and the solver's rows; and a condition reads host scalars only (decision 1). `run` walks the program and hands
each launch to a `Launcher`, and a run past the launch bound is an error.

- The forest's levels are `randomforest_train.uglycl` (`train_levels`, `launches <= 7 * levels`), run by the
  interpreter in `schedule_training`, in place of the hand-written depth loop. Its launcher binds each kernel's
  buffer rows to the program's buffers by name, and plans each site once per tree's scalars, as the loop's plans were.
- Binding by name needs one name a buffer, so the training kernels' rows that named a buffer with `Out`
  (`bucketsOut`, `wAllOut`, `featurePartitionSplitsOut`, `allPartitionSplitsOut`, `partitionIndexesOut`,
  `partitionInfoOut`, `smallSideIndexesOut`, `smallSideIndexToPartitionOut`) take the buffer's name, and the
  `DOMAIN` and `GRID` rows say `numActiveFeatures` and `numRows`, as the buffers' bounds do.
- The static declarations' commit (6e8e323978) put the CPU shim's `UKL_DECLARATIONS` block inside
  `__UKL_DEFINE_KERNEL`'s definition, so every kernel built for the CPU lost its entry (`rerail-device`'s CPU runtime
  tests: "no t_ends_after"). The block is after the macro again, and those tests pass on macOS and Linux.
- The forest's tests (43, the two benchmarks aside), UglyCL's (5) and UKL's (19) pass on Metal (the M3, from an empty kernel store) and on CUDA
  (a Linux host), the device's trees equal to the host trainers'.

**Programs in Scheme, read by a Bitlex grammar** (the user, 2026-11-28: "please make the training program some
language that already exists, probably something lispy but open to other suggestions / that program is just too
weired... kernel launches without parameters? what the hell?", and "make sure that you read the program with a
bitlex parser and a tape, not a hand-coded reader").

- A program is one R7RS `define`. Its parameters are the run's buffers and host scalars, untyped. Its body uses
  `do` (counting one variable by 1), `when`, `unless`, `if` and `begin`, and calls its kernels. A call passes each
  argument by keyword (`#:row value`, Racket's and Guile's keyword syntax): each buffer row a parameter, and each
  scalar the kernel's facts use. Nothing is bound implicitly. A parameter's name is the program's (`w-all`), the
  keyword is the row's (`#:wAll`).
- The checker holds each call to its kernel's rows. Every buffer row is passed a parameter, and a parameter is passed
  to rows of one element type and is a buffer or a scalar, never both. Every scalar the `DOMAIN`, `GRID`,
  threadgroup rows and `ARGS` fields use is passed, except tuneables and what the solver learns from the rest. A call
  may pass a tuneable, which overrides its default. A keyword that names nothing of the kernel's is an error, and a
  condition or a loop's range reads scalars only. The launch bound is derived from the loops (`(* levels 7)` for the
  forest's levels), no longer written, and a run past it is an error.
- The reader is `native/crates/uglycl/uglycl.bitlex`: `(`, `)`, comments as extras, and numbers, symbols and
  `#:` keywords as kinds of their own. Its tiers are the Bitlex compiler's Rust (`uglycl/src/tier1.rs`, `tier2.rs`,
  generated; `rerail-parser-tests`' `uglycl_rust_is_current` checks them, `RERAIL_BLESS=1` writes them). Tier 2
  writes a format 16 tape, and `parse` reads it in place (kinds from its code table, text from its spans, a list's
  items as its children). The generator cannot run in `rerail-uglycl`'s own tests: `cpu_stream → metal → accel-gpu
  → forest → uglycl` is a cycle.
- The grammar's three `assume ... at starts` facts (a start is in code, a `;` there opens a comment, a word starts
  there) let tier 1 tell a token by its first byte. Without them the generated loop read masks the generator emits
  only under `test-hooks`, so the crate built only in test builds. That generator gap is open.
- The forest's levels are `randomforest_train.scm` (was `randomforest_train.uglycl`). `schedule_training` binds its
  buffers by the program's parameter names, and the launcher hands each call's rows and scalars to `launch_site`.

Where this differs from the design page (§1, §2) is on its own page, for review
(https://claude.ai/artifact/KziAgo79XMjfH7rdYc3zZR): the rows' four-field form, the `GRID` and `SOLVE` kinds, the
program's buffers as its parameters, Scheme with keyword arguments, and the Bitlex reader.

**The rest of the language, and the generated parser's tests** (the user, 2026-11-28: "Come on, the step is not done
if it's not tested and there are bugs. Stop being lazy / 1. build and test the rest of the language / 2. fix the
bitlex problem and add a testsuite for the generated parser").

- The generated parser (02aa5f70c7). `rerail-parser-tests`' `uglycl_tests` holds UglyCL's generated tiers to the
  grammar's reference parser: every file of up to 5 bytes of `()a1#:; \n[`, block edges and whole programs, and tier 1
  without its `assume` facts. It found two bugs in the generator's template. A root ended at its last token, not at
  the file's end (decision 0628). And an empty or comment-only file was taken, where the reference refuses it. Both
  are fixed, with the other grammars' tiers reblessed. A loop read mask the product reads is no longer gated under
  `test-hooks` (the gap above, closed): `gate_walk` keeps it when the product's code, with its test-only
  statements taken out, names it.
- Declarations, first in a body: `(word w type [#:init (field v) ...])`, a `uint32_t` or a reflected structure
  read by its `uint32_t` fields (`w.field`; the fields' offsets from its definition, `DeclaredStruct::types`);
  `(room r type #:capacity e)`; `(queue q #:capacity e)`, whose rows are `q.slots` and `q.control`, whose control
  words are `q.head`, `q.tail`, `q.active` and `q.overflow`, and whose `q.capacity` is a host value. A `WORD` row takes
  a word only.
- Statements: `(loop #:most m [#:until c] ...)`, `(break)`, `when`, `unless` and `if` on a word, `#:over (dimension e)`
  on a kernel call, `(seed q #:from b #:count n)`, `(drain q #:most m worker)`, `(by-kind #:kinds k #:n n [#:form
  compacted|strided] (code (kernel ...)) ...)`, the library's `scan`, `segmented-scan`, `compact`, `histogram` and
  `radix-sort`, and `(call program #:param value ...)`, inlined with the callee's words renamed. A recursive call is
  an error.
- What the device decides is a gate (`rerail_uglycl::gate`): a u32 stack program, run by one thread
  (`ukl/uglycl.h`'s `uglycl_gate`) between launches over the run's control words. Those hold the words, the queues'
  control, each condition's and loop's flag, each gated launch's counts and each launch by kind's arms. A launch
  under a condition of the device's, or over a word, is an indirect launch from counts its gate wrote: the planned
  groups times its guards, and over a word its `GRID groups` row of the word's value, at most the planned groups. A
  loop until a word is launched its most turns, and the turns after the word holds run no groups. A break under a
  condition of the device's clears its loop's flag. The host reads the control words once, at the end (decision 1).
- A launch by kind (§4) is strided below `BY_KIND_STRIDED` items times arms (`RERAIL_TUNE_byKindStrided`), else
  compacted. Compacted, the runtime counts each kind, a gate sets each arm's start, the runtime scatters the items,
  and each arm launches over its own count. An arm's kernel reads its items through its `kindSel` and `kindInfo`
  rows (`uglycl_kind_item`). The checker refuses a library operator under a condition of the device's (its
  launches are its own) and an `over` whose dimension's extent is not one name.
- `rerail-gpu`'s `uglycl::DeviceRun` runs a program on a queue. Each kernel's launch comes from its rows: `GRID
  groups` and `GRID threads`, the tuneables' defaults, the `ARGS` structure laid out from its fields' types, and
  `RWLOCAL` sizes. `rerail_ukl::declared::declarations_of` and `Declarations::leak` give a checker the declarations of
  a text read at run time. The forest's levels launcher takes the new `Launch`; its program is all the host's.
- Tests. `rerail-uglycl`'s 17 run every construct on a simulated device (the gate by its reference, the kernels as
  Rust), with the checker's errors. `rerail-gpu`'s `uglycl_tests` (7) run every construct on the device, against Rust
  references: the gate kernel equal to `gate::run` on 200 random programs, a queue drained by a binary tree's
  workers, both forms of a launch by kind, the five library operators, and a call. They pass on CUDA (a Linux host),
  on Metal (the M3) and on the CPU device (`RERAIL_GPU=cpu`). The forest's tests pass on both GPUs.

**§3, built** (the user, 2026-11-28: "do the next step"; and, of a launch's arguments, "why are we using ... for the
kernel launch parameters rather than the names? It feels just a bit too magic, we could use it to fill in the scratch
and things like that but I think for the rest having variables is good"). The program never elided arguments: every
launch passes each row by name, and the `...` was the divergence page's shortening, now replaced by the full
program. The only rows the runtime binds itself are a launch's `SCRATCH` rows and a launch by kind's `kindSel` and
`kindInfo`.

- A room's control words (`room.control`, passed by name: `#:outRoom out.control`) are its capacity and its need, in
  its elements. A kernel takes elements with `uglycl_room_take` (`ukl/uglycl.h`): their first, or `UGLYCL_SHORT`
  past the capacity, the need counting them still. A launch that writes a room without its control words is refused.
- After a launch that writes a room the run parks (`Launcher::park`: the queue flushed and waited on, the needs read
  through the driver). For each short room it grows (`Launcher::grow`; `uglycl_grow` keeps what the launches before
  wrote), the gate writes the new capacity and every written room's need back to its value before the launch, and the
  launch runs again from the counts its gate wrote (`Launch::again`), at most `RERUNS` (3) times.
- Capacity: `Rooms` records each room's need at each run's end; a room is `max(need, 2 × average) + ROOM_MARGIN`
  (64) elements, its declared capacity until its first run. `run_kept` sizes from it; `DeviceRun::keeping` takes the
  last run's buffers (`KeptRooms`) where large enough. Rooms are allocated uninitialized, never zeroed.
- Budget: `Rooms::budget` (`RERAIL_UGLYCL_BUDGET`, bytes, over a run's rooms). A grow past it ends the run, naming the
  room, its need in elements and bytes, and the budget.
- Restartable: a launch that writes a room may take a `RWBUFFER` or `WORD` row only for a name it lists in
  `#:accumulates (name ...)`, which it resets itself. `#:accumulates` on a launch that writes no room, or naming what
  it does not read and write, is refused.
- Scratch: a `SCRATCH` row is never passed (refused). The launcher sizes it from its row and the launch's knowns, a
  part of one arena a run; a launch's scratch lives as long as it does and the queue runs its launches in order, so
  the arena is the largest launch's scratch: the peak, not the sum.
- Tests: `rerail-uglycl` 22 (a short room grown and run again, the grow's kept part, the budget, the restartable
  rules, scratch's peak); `rerail-gpu`'s `uglycl_tests` 8, among them a room of 4 that 300 and 200 items emit into,
  grown and rerun in the first run and sized from it in the second. They pass on CUDA, Metal and the CPU device; the
  forest's 27 pass on CUDA.
- Not built: a park after each launch that writes a room, not at a phase's end (several such launches would rerun
  together).

**The compile bound** (the user, 2026-11-28: "did you get the uglykl compilation speed under control? make sure that
you do"). The fixed kernels' cold compiles, each alone (`kernels compile --threads 1`, the stores off):

| | Before | After |
|---|---|---|
| CUDA (a GB10), every fixed kernel | 35.6 s, the label sweep left out: NVRTC had not finished it at 500 s | 40.6 s with the sweep (2.8 s each), the driver's cache off |
| Metal (an M3 Max), every fixed kernel | 115 s: the sweep 28.6 s and 28.9 s, back end 106 s | about 82 s: the sweep 11.2 s and 13.2 s |
| Slowest unit | the sweep (Metal), unbounded (CUDA) | `join join_phase`: 18.3 s (CUDA), 14.7 s (Metal) |

- The label sweep expanded `SWEEP_NODE`, which holds the interpreter's `run_task`, twice (a forward walk and a
  reverse one), so the whole interpreter was compiled into it twice. It is one walk now, its node's index taken either
  way. CUDA's fixed kernels include the sweep again (`nvrtc_unbounded` is deleted).
- `kernels compile` fails when a unit it compiled (not loaded) took past the bound, naming the unit and its time
  (§6: `COMPILE_BOUND_S`, 30 s; `RERAIL_COMPILE_BOUND_S`). nextest's setup runs it, so a unit past the bound stops the
  tests that would wait on it.
- `RERAIL_DIAG_MSL_NONCE` does not make the engine's Metal kernels cold (a nonce run of the sweep compiled in 0.3 s):
  a cold Metal measurement is of a changed source.
- `rerail-tests-admission` built again with `metal-tests` (five type errors in its tests, from the tape and vector
  APIs' changes). Its sweep test, `a_misplanned_label_sweep_runs_again_and_finds_the_full_budgets_roots`, fails
  before and after the sweep's change alike: every matcher's run is refused `BackendCapacity`, so no clause is
  checked.

## The user's request (2026-11-29)

"1. it's too verbose now, there needs to be a balance
2. what are the #: rows and what do they mean? Why do we need to write the types one each kernel call?
3. we should still allow ..., that should bind things to their named slots and take care of all the rest like the
scratch
4. managing scratch memory by hand should be possible, not an error, but usually not needed
5. addresss the root-writing. We probably need a way to expresss a default expression
6. 15-20 second compiles are still far too long. Find a way to get that to a reasonable level"

## Built (2026-11-29)

- **`#:row value`** is a keyword argument: `#:row` is the kernel's row (its `UKL_DEFINE_KERNEL` parameter), the value
  the program's name or expression. A call names no type. A `word`'s and a `room`'s type may be left out
  (`(word depth)`, `(room out #:capacity 4)`): it is the type of the rows it is passed to, and rows of two types are
  an error.
- **`...`** in a call binds each row not passed to the program's name spelled as the row or in Scheme's spelling
  (`#:numRows` by `num-rows`; both present is an error, neither for a needed row is the usual missing argument). It
  binds buffers and the scalars a row's extent uses, not tuneables. A call names what it writes and leaves the rest
  to `...`: the forest's program is one line a launch again, but for the launches that write several buffers.
- **Bound without being written**, `...` or not: a room's control row (the row its `ROOM` row's extent reads,
  `[outRoom[0]]`), a `SCRATCH` row (the arena's part, §3), and a launch by kind's `kindSel` and `kindInfo`. A scratch
  row may be passed by hand: it is then the buffer passed, not the arena's.
- **Phases and defaults** (item 5): `(phase #:accumulates ((b 7) c) body ...)` parks once, at its end: where a room
  its launches write came up short, the rooms grow (what was written before the phase kept) and the whole phase runs
  again. Each name it reads and writes must be declared: a buffer with its default (written by `uglycl_fill`, the
  runtime's kernel, before the phase's first launch that binds it on each run), a word with its own (its `#:init`, or
  the expression given, written by the gate). A launch that writes a room outside a phase is a phase of its own,
  under the same rule (`#:accumulates` on the call). The checker refuses what a run again cannot repeat: a phase
  without a room, a device condition, loop or break in it, a queue push, a nested phase, an undeclared
  read-and-written name, a declared one not read and written, a buffer without its default.
- Tests: `rerail-uglycl` 26; `rerail-gpu`'s `uglycl_tests` 9 (a phase that comes up short and runs again from its
  defaults: a buffer from 7 bumped once, a word from 9 counted down once) on CUDA, Metal and the CPU device; the
  forest's 27 on CUDA.

**The compile bound, again** (item 6). Measured on a GB10 (CUDA 13.0) and an M3 Max, each kernel's compile cold and alone.
On CUDA the join program's unit was 21.6 s. Its two kernels (`join_phase`, `join_chain`) each took 11 s alone; with
one item kind's body kept, each kind cost 0.25 to 2.5 s, adding up to the whole: no one kind, but every kind's body
compiled twice. ptxas compiles a kernel with every function it calls, again for each kernel (the cubin holds
`$join_phase$`, `$join_chain$`, `$axis_count$` copies of the same reads), and analyses them together.

- `join_chain` is `join_phase` (`PhaseP::list` `PHASE_CHAIN`): one kernel, `prog_item` called at one site; the
  CPU device's Rust (`rerail_ukl_rust::join_program`) and its digests likewise.
- The item kinds' bodies are `UKL_LARGE` (calls on CUDA and OpenCL; inlined on Metal and the CPU, as before).
- A cubin is relocatable (`-rdc=true`), its functions compiled once each and in parallel (ptxas's
  `--split-compile=0`, dropped where a toolkit refuses it), linked by the driver as it loads (`cuLink*`, a shipped
  cubin too). PTX stays whole.

| CUDA | Before | After |
|---|---|---|
| `join join_phase` | 21.6 s | 2.9 s (9.7 s folded and called, 3.8 s relocatable, 2.9 s in parallel) |
| `label sweep` | 2.8 s | 1.1 s |
| every fixed kernel, one at a time | 40.6 s | 15.5 s (slowest unit 2.9 s) |

On Metal the fold alone took `join join_phase` from 14.7 s to 7.8 s. `MTLCompileOptions.optimizationLevel = .size`
did not help (8.7 s). The Metal units past that are the interpreter's and the sweep's (9 to 13 s), whose `UKL_LARGE`
bodies Metal inlines (§22 of decision 0576, for run time). Compiled as the G13 compiles them (calls, decision 0672),
on the M3 they take 2.1 to 2.4 s. That form on every Metal GPU is not built: it trades the run time 0576 §22 chose.
The join program stays call-free on Metal (decision 0641).

- Tests: the join program's 16 (`metal_join::tests`) pass on CUDA and Metal, and 15 on the CPU device. The 16th,
  `the_devices_index_of_a_relation_is_the_hosts`, fails its case's own setup (an index's place against its relation's
  buffer, which nothing here changes). `rerail-gpu`'s library, 47, passes on CUDA. The transducer's
  `all_backends_execute_every_verified_instruction_and_mode` fails on CUDA (the device JIT answers
  `BackendCapacity`), with the cubin relocatable or not.

**Metal's calls** (the user, 2026-11-29: "switch to calls / and as much as possible, let the Metal compiler decide
inlining itself"). On Metal `UKL_LARGE` is a call on every GPU (`UKL_ONCE`), as it was on the G13 alone; `UKL_INLINE`
and `UKL_SHARED` are `static`, no hint, the compiler's to inline or call (`unused`: a header's functions a kernel does
not call are not warned of). `UKL_COLD` and `UKL_ONCE` stay calls by force (inlined, 16z's block decode once took 387 s
in Metal's back end). The join program stays call-free (decision 0641): its text defines the four as `static inline`
before its includes, and its code is as before.

| M3 Max, cold, one at a time | Before | After |
|---|---|---|
| interpreter, resident interpreter | 8.9 to 9.7 s | 1.6 to 1.9 s |
| label sweep | 11.2 s, 13.2 s | 1.9 s, 1.7 s |
| label passes | 1.8 to 2.4 s | 2.2 to 2.4 s |
| every fixed kernel | about 82 s | 17.8 s |

- Tests on the M3: `rerail-gpu`'s 47, the join program's 16, `rerail-metal`'s 11 pass. The transducer's tests: 51 pass
  and the same 4 fail with the change and without it (`all_backends_execute_every_verified_instruction_and_mode`,
  `cpu_jit_and_metal_anchor_scan_match_anchored_interpreter`, `production_corpus_executes_all_files_in_one_packed_grid`,
  `sqlite_virtual_table_drives_batched_matching_and_relational_composition`).
- The kernels' run time with the calls is not measured.

**The join program makes calls on Metal too** (the user, 2026-11-29: "why does the metal join phase need to stay
call-free?", then "do that / also, could it be the 255 return code limit we've seen elsewhere? / and why do we need to
do an indirect dispatch? We need to support a fallback to direct dispatch anyway for openCL devices").

0641's hang did not come back. On the M3 the join program with calls, dispatched indirectly, ran 0641's test
(`a_strata_seeds_on_the_device_are_the_cpus_rows_and_counts`) at Metal's default call depth and at 16, its library
whole (`RERAIL_METAL_UNITS=off`) and split (decision 0571, which sets the depth itself). It also passed the join
program's 16 tests on the M3 and the M1 Max. Its cause was not found. A split library's calls past Metal's default
depth of 1 page-fault (0571), and in 0641's form its library may not have been split; but whole at depth 1 it runs now.
Not the G13's exit numbers (0672): those are the M1's back end, and the M3 hung with every thread returning at its
first statement, while a direct dispatch of the same binary ran.

The indirect dispatch stays. A phase's groups are its grid's, which the device writes (`join_grid`); the backends
without an indirect launch (CUDA, OpenCL) start the bound (`PHASE_GROUPS`, 4,096) and the groups past the grid return.
On the M3, the program's GPU time (`measure_one_program_against_a_launch_a_level`, 3 runs):

| | Call-free, indirect | Calls, indirect | Calls, direct at the bound |
|---|---|---|---|
| seeds ×10 | 92.1 ms | 71.2 ms | 73.5 ms |
| closure | 54.2 ms | 38.0 ms | 604.1 ms |
| leveled reach | 27.8 ms | 26.1 ms | 274.7 ms |
| leveled dist (min) | 21.2 ms | 20.2 ms | 147.7 ms |

- `program_source` is the one text on every device; `join_phase` compiles in 4.6 s cold on the M3 (7.8 s inlined).
- The six `setfix::device` tests red on the M3 (the three `parity_*`, `a_views_index_is_in_its_block_for_every_thread`,
  `text_functions_on_the_device_are_the_cpus`, `text_tests_on_the_device_are_the_cpus`) fail with the calls and
  without them.

**An indirect launch where the device has none: a device-side enqueue, else the re-dispatcher** (the user,
2026-11-29, first "cuda has indirect dispatch, why aren't we using it?", then: "nope / we need both option 1 and 2 /
device-side enqueue should work where it is supported by the device and the shape; tail-call enqueue is a special case
that can be called out specifically / otherwise it should fall back / this should be entirely framework-provided").

CUDA's driver has no indirect launch from the host. The earlier form launched the caller's bound (4,096 groups for a
phase), and the groups past the counts returned. Both ways are now the framework's, inside `launch_indirect`; no
caller changed:

- **Device-side enqueue (CUDA).** On an `sm_<N>` target each kernel has a one-thread trampoline beside it
  (`Name__ukl_enqueue`, the shim's `__UKL_ENQUEUE`; the target's `UKL_HAS_DEVICE_ENQUEUE`, so shipped text and the
  device's own are the same). The host gives it the counts' address and the kernel's parameters as they lie in its
  buffer (`cuFuncGetParamInfo`). It launches the kernel at exactly the counts' grid as a **tail launch**
  (`cudaStreamTailLaunch`): that is the shape a host's indirect launch has, a launch that replaces its launcher, and
  the stream's next work waits for it. The calls are CDP2's buffer pair (`cudaGetParameterBufferV2`,
  `cudaLaunchDeviceV2`): on the GB10 with CUDA 13.0, `cudaLaunchDevice` refused every launch (`cudaErrorInvalidValue`),
  in the engine and in a plain nvcc program alike. The relocatable cubin is linked as it loads with the device runtime
  (`cudadevrt`, found beside the NVRTC the process opened, or `CUDA_HOME`'s/`CUDA_PATH`'s). Without it (a machine with
  the driver alone, or `RERAIL_NO_CUDADEVRT`), with a PTX stub of the runtime's two functions (`NO_DEVRT`), which the
  driver compiles: then the module's enqueues are never launched.
- **Otherwise the re-dispatcher (decision 0674).** CUDA and HIP launch the groups the device holds at once (the
  multiprocessors times `cuOccupancyMaxActiveBlocksPerMultiprocessor` at the launch's block and shared memory, at most
  the bound), and each runs the virtual groups `blockIdx.x`, `+ gridDim.x`, … below the counts (the shim's loop, which
  was already there). OpenCL, which has no occupancy query, launches its compute units times 2,048 threads' groups (at
  most 32 a unit). HIP has no device-side launch. Metal's indirect dispatch and the CPU device's read of the counts are
  exact already.
- `rerail_device::device::indirect()` picks the way, `RERAIL_INDIRECT=redispatch` or `set_indirect` for a test or a
  measure.

Checked:

- `an_indirect_launch_runs_the_groups_its_counts_give` now runs 3,125 groups under a bound of 64, under both ways,
  with a launch after it that reads every mark. 9 of 9 `device_tests` pass on CUDA (both ways, and with no
  `cudadevrt`), on OpenCL (the GB10's), on Metal (the M3) and on the CPU device.
- The join program's 16 tests and `rerail-ukl`'s 20 pass on CUDA. `setfix::device`: 52 pass, and the same 6 fail
  under both ways and at HEAD on CUDA (the six red on the M3 too).

The program's GPU time on the GB10 (`measure_one_program_against_a_launch_a_level`, 5 runs; the bound's at 4,096
from before):

| | Bound of 4,096 | Re-dispatcher, resident | Device-side enqueue |
|---|---|---|---|
| seeds ×10 | 324.4 ms | 344.7 ms | 309.0 ms |
| closure | 112.0 ms | 85.1 ms | 85.5 ms |
| leveled reach | 62.6 ms | 21.1 ms | 24.1 ms |
| leveled dist (min) | 225.4 ms | 168.7 ms | 188.9 ms |

- The rows are the same both ways. The enqueue is not faster than the re-dispatcher at these sizes: its trampoline is
  one more launch a phase.
- `join_phase` compiles cold in 4.15 s on the GB10, at a load of 15 (2.9 s before, at another load; not measured at
  the same load). Its load and link take 0.24–0.31 s with `cudadevrt` and without it.

Open:

- OpenCL 2.x device enqueue (`enqueue_kernel`) is not built. Its shim is OpenCL C 1.2, and no device it ran on was
  checked for one: NVIDIA's OpenCL has no device queue, and the runs on the two Windows PCs did not finish (one host's
  rustc died with an illegal instruction; the other's run failed after 849 s with nothing printed).
- A kernel's own tail call (a finisher launching the next phase, 0674) is not offered as a primitive in UKL.
- Where CUDA's gap to the M3 lies is still not profiled.

**A kernel's tail call, and the compile cost settled** (the user, 2026-11-29, of the two open items above: "address
these").

*The tail call.* `ukl_tail_launch(counts)` (`ukl/backend.h`; the CUDA shim's `__ukl_tail_launch`) is the special case
of a device-side enqueue that the user asked to have called out: a kernel that writes the next launch's counts
launches it itself, at them, as its tail launch, with no trampoline and no host between them (decision 0674's
finisher). It is called by one thread, after its writes of the counts.

- **Device side.** On an `sm_<N>` target every kernel has a last parameter, `__ukl_tail`, after its counts: the
  description of the launch the host bound as its tail, or none. `Name__ukl_fn` gives the host each kernel's device
  address, which a description names. The description (`__UklEnqueue`) now leads with that address. Elsewhere
  `ukl_tail_launch` is 0, and nothing is launched.
- **Host side, the framework's.** `GridBindContext::launch_tailed`, `Launch::run_tailed` and
  `Pass::run_bytes_tailed_at` run a launch with another as its tail, at the counts the first writes.
  `GridBindContext::tails` says whether the device launches the tail itself: CUDA's, where both kernels have a
  device-side enqueue and `indirect()` allows it. Then the tail is bound first, its description put in device memory,
  and given to the launch. Else the launch runs, and only then is the tail bound and launched indirectly. Metal's
  binding is its encoder's, so a tail bound before the launch was encoded took the launch's place: both indirect tests
  and the join program's index builds failed on the M3 until the tail was bound after.
- **The join program.** `join_grid`, the one-thread kernel that sizes a phase, now ends with
  `ukl_tail_launch(&grids[a.slot])`, and the host gives it its phase's dispatch as its tail. So a phase sized on the
  device is one host launch on CUDA, not two (or three, with a trampoline). `rerail_ukl_rust::join_program`'s
  `join_grid` has nothing to launch (the CPU device runs the two in turn); its digests are the new source's.

Checked:

- `a_tailed_launch_runs_its_tail_at_the_counts_it_wrote` (`d_count` sizes `d_mark` and tail-launches it): with the
  indirect test, 10 of 10 `device_tests` pass on CUDA (both ways, and without `cudadevrt`), on OpenCL, on Metal (the M3)
  and on the CPU device.
- The join program's 16 pass on CUDA and on the M3. `setfix::device` is 52 passed and the same 6 failed on both, as at
  HEAD.

The program's GPU time on the GB10 (`measure_one_program_against_a_launch_a_level`, 5 runs a measure, the median of
three measures each way, taken in turn at loads of 5 to 12; in one of them the tail ran 32,769 times):

| | Re-dispatcher | Device-side: tail calls, trampolines |
|---|---|---|
| seeds ×10 | 384 ms | 322 ms |
| closure | 99.0 ms | 101.1 ms |
| leveled reach | 26.8 ms | 21.3 ms |
| leveled dist (min) | 203.8 ms | 161.6 ms |

The recursive strata are faster for it, where the trampoline alone was slower (dist 189 ms against 169).

*The compile cost.* The 4.15 s above was not this change's. NVRTC reads and writes CUDA's compute cache
(`~/.nv/ComputeCache`, 1.1 GB on the host), keyed apart from the options: a compile of a text compiled before took
0.16 s, even with a new `-D`. With the cache off (`CUDA_CACHE_DISABLE=1`), `join_phase`'s text compiled, alternately,
in 3.12, 2.92, 3.00 and 2.95 s with its trampolines and in 2.94, 2.96, 2.96 and 3.06 s without them (the same binary,
the define dropped by a switch for the measure): no difference. Its load and link take 0.24–0.31 s with `cudadevrt`
or the stub. A CUDA compile time taken without the cache off may be a hit.

Still open: OpenCL 2.x device enqueue (above; built 2026-11-29, "OpenCL's device-side enqueue, built").

### The six red `setfix::device` tests (2026-11-29)

The user: "do 1 and 2" (1: the six `setfix::device` tests red on CUDA and on Metal; 2: profile CUDA's gap to the M3).
They were red on the CPU device too, so none was a backend's. Two causes, both from main:

- **An integer bind of `i64::MIN`.** A typed slot holds NULL as `i64::MIN` (`output::NULL`), and the CPU's function then
  ends the row's branch; the join program kept the row (`rr_add` of `i64::MIN + 1` and -1). Its `arith` now has no value
  there, in the UglyCL and in its Rust alike (`join_program.rs`; `JOIN_PROGRAM` digests updated).
- **The CPU fuses an atom's input tests into its row program** (main's 2026-11-28 work: 96a6387a04, 351cc3d3a3,
  424486ca61, 0c7c51b7eb), so its counts per step are those of a run of plan steps walked as one; the device asks those
  tests a step each (`device::fused_at`). `counts_agree` now compares such a run (`unwalked_steps`) as one step: its first
  rows in, its last rows out, and only its rows in where the head's step cuts it (`step_tails`). The two text tests
  compare their counts through it too. Rows are compared whole, as before.
- **`a_views_index_is_in_its_block_for_every_thread`** probed the `node` view by its kind, which since 6b4dcc7634 reads
  the batches' kind lists and builds no index: it probes the fourth column now, which is indexed.

58 of 58 `setfix::device` tests pass on CUDA (GB10) and on the CPU device; on the M3 those, the join tests and the join
program's digest test, 74 of 74; the join tests on CUDA, 16 of 16.

### CUDA's gap to the M3, profiled (2026-11-29)

An `nsys` trace of decision 0603's measure (`measure_one_program_against_a_launch_a_level`) on the GB10.

- **`leveled dist`: 160 ms on the device, against the M3's ~20.** One `join_phase` dispatch a run took 135-150 ms of
  it: 32,768 groups emptying the lattice head's key map (`lat_hclear_one`), 8.4 M places, 96 MB, for 81 rows. Where a
  mapped page is no real memory (`map_commits` false: CUDA's pageable memory, committed as touched), a head's rows are
  mapped to its bound, and its map was made for its bound too; its first phase writes every slot, so each run faulted
  96 MB of fresh pages in from the GPU. Touched from the host first (a test), the stratum took 19.6 ms. Now a lattice
  head's map, its rows mapped to its bound, is made for its rows and twice what a round adds, as a set head's is, and
  its gate grows it at half full (`lat_grows`, `map_growth`, the set map's growth made common); where its rows are
  mapped as reached (Metal) it grows with its rooms, as before. Mapping every room as reached on CUDA
  (`RERAIL_ROOMS_MAPPED=0`) gave the map the same, but cost `closure` 85 -> 103 ms and `leveled reach` 20.6 -> 27.4 ms
  in relaunches: the rows' rooms cost nothing at their bound there, only the map did.

  | GB10, device ms (median of 5) | before | after |
  |---|---|---|
  | leveled dist (min) | 172.0 | 18.6 |
  | leveled reach | 20.6 | 19.6 |
  | closure | 85.3 | 86.9 |
  | seeds ×10 | 321.7 | 318.3 |

- **`closure`: ~85 ms against the M3's ~38.** Its tail-launched dispatches are not in CUPTI's trace (gaps after each
  `join_grid`); with the re-dispatcher every launch is the host's and shows. 13 phase dispatches a run hold 58 of its
  70 ms of phases: each round's radix scatter, sorted dedup's keys, copies and stage scatters, 1-1.5 ms each.
  `join_phase` takes 238 registers (one group of 256 a multiprocessor); capped at 96 (`--maxrregcount`, two groups),
  `closure` took 87.0 ms, at 128 80.7, uncapped 79.7: occupancy does not bound them. The GB10 gives no GPU counters, so
  what does is not measured yet.

### CUDA's `closure`: a GPU's first touch of fresh memory (2026-11-29)

The user: "address these" (1: CUDA's `closure` gap; 2: `seeds ×10` against the M3; 4: OpenCL device enqueue; 5: the
`rerail-observe` clippy error and 0641's cause).

`closure`'s 13 slow phase dispatches a run cover real rows (230,000 for its copies, 470,000 for its dedup's keys: the
candidates of its two recursive rules before dedup), the M3's the same; no bound behind them. A copy of 3.7 MB took
~1.1 ms of them, 3.3 GB/s. A standalone measure on the GB10 (CUDA 13.0, 4 KB pages):

| 3.7 MB copied by one kernel | ms |
|---|---|
| into `malloc` memory touched before (by the host or a kernel) | 0.03 |
| into fresh `malloc` or `mmap` memory, the GPU first to touch it | 6.0-7.5 |
| into fresh `mmap` memory populated first (`MADV_POPULATE_WRITE`, 0.87 ms on the host) | 0.04 |

The GPU faults a pageable page in itself, ~1.7 ms a MB; the host's kernel populates one ~7 times faster. A program's
arena and its tables are fresh address space (`device::reserve`) and written whole, so every program paid it. Now
`device::populates` (a CUDA device that reads pageable memory through the host's page tables) has a reservation's
mapped pages, first and as it grows, populated where they are mapped (`device::populate`, `os::populate`). The OS fills
a new page whichever touches it first: nothing more is written.

Mapping commits memory there now only for reservations. A block's rooms stay committed as touched (`map_commits` false):
mapping them as reached as well (rooms grown by their gates, as on Metal) took `closure` 11 launches, each walked again
by the host (49,734 `cuLaunchKernel` in 5 runs), 217 ms of wall; populating a block's wrap was that and more.

| GB10, ms (median of 5) | device before | device after | wall before | wall after |
|---|---|---|---|---|
| closure | 86.9 | 21.4 | 113.4 | 81.8 |
| seeds | 34.6 | 13.9 | 60.1 | 41.4 |
| seeds ×10 | 318.3 | 138.7 | 553.6 | 408.3 |
| leveled reach | 19.6 | 18.2 | 54.5 | 64.3 |
| leveled dist (min) | 18.6 | 18.1 | 63.9 | 80.8 |

`closure`'s device time is now under the M3's (~38 ms). `dist` and `reach` pay their arena's guess populated: `dist`'s
is 64 MB for 81 rows (many jobs' guesses, doubled; Metal maps and commits the same), 14 ms a run on the host. A first
try populating only the guess and mapping the floor past it unpopulated took `closure` back to 78 ms (its claims reach
past its guess), so the arena is populated whole.

`native_code` (a test's PTX of a kernel) compiles relocatable (`-rdc=true`), as the library's cubin does: its source,
preprocessed for the device's `sm_`, declares its kernels' device-side launches, which NVRTC gives only relocatable
code (`matrix_native_forms_take_the_units_instruction` was red since ddbb4acece).

### `seeds ×10`: the GB10 against the M3 (2026-11-29)

With the populate above (`measure_one_program_against_a_launch_a_level`, 5 runs; the M3 at a load of ~20):

| ms | GB10 device | M3 device | GB10 wall | M3 wall |
|---|---|---|---|---|
| closure | 21.4 | 40.8 | 81.8 | 77.9 |
| seeds | 13.9 | 8.3 | 41.4 | 30.6 |
| seeds ×10 | 138.7 | 74.9 | 408.3 | 288.0 |
| leveled reach | 18.2 | 25.9 | 64.3 | 45.7 |
| leveled dist (min) | 18.1 | 20.4 | 80.8 | 35.5 |

There is a gap at `seeds`' size: the GB10's device time is 1.7-1.85 times the M3's. Under the re-dispatcher (each phase its
own kernel, so CUPTI times each), 5 of a run's 78 phase dispatches take ~145 ms of its ~160: two `PK_SCAN_SUMS` phases
(18 scans each, 902 groups) at ~43 and ~38 ms, a `PK_STAGE_SCATTER` at ~25, a one-item `PK_SCAN_SUMS` at 2,716 groups
at ~21 and a `PK_DEDUP_MARK` at ~18. Registers are not it: `--maxrregcount` 128 and 64 made `seeds ×10` slower
(163, 195 ms). Not yet known: what each of those scans' tiles reads per row. `RERAIL_INDIRECT=redispatch` and a phase's
kind and grid (a temporary print in `metal_join.rs`'s walk) found them.

### OpenCL's device-side enqueue: which devices offer it (2026-11-29)

`opencl_devices_device_enqueue` (rerail-device, ignored: run by name) prints each OpenCL GPU's versions and
its device enqueue (OpenCL 3.0's `CL_DEVICE_DEVICE_ENQUEUE_CAPABILITIES`, 2.x's queue on the device). The GB10:
`OpenCL 3.0 CUDA`, OpenCL C 1.2, no device enqueue (capabilities 0, queues 0). The Linux guests of the Intel and AMD
PCs have no OpenCL driver, and the Windows sides could not build the probe that day (`rustc` exited
`STATUS_ILLEGAL_INSTRUCTION` compiling `rerail-tape-format`, on both). OpenCL keeps the re-dispatcher until a device
that offers enqueue can run the program.

### `seeds ×10`: the gap closed (2026-11-29)

Three causes, each found by a measure, not a profile's bucket:

1. **A row-free aggregate folded by every binding.** `seeds ×10`'s `count {b} _ _` has no key a binding gives: its value
   is the same for each of its 3,000 bindings, and each folded all 40,000 rows itself. Now the group folds them once
   (`agg_group`, `join_stages.uglykl`): each lane a stride of the candidates, a butterfly over each SIMD group, the
   SIMD groups' partials staged in the radix's counts (free while a stage runs), and the group's fold left there for
   its bindings to take (`agg_get`), not held in registers through the bindings' loop. It is a call (`UKL_RARE`), so
   its frame is not the loop's: `join_phase` keeps CUDA's 238 registers and 1,168 bytes of stack (inlined, 1,272).
   An aggregate qualifies (`agg_row_free`) when it is mode 4, binds no value or parent, and has no key from a slot;
   its candidates a scan or an index's group (`how <= 1`), else each binding folds them as before. A sum is refused
   when its values' magnitudes pass 64 bits: a running sum that passes them in any order implies that, so it refuses
   every sum the rows' order would. The CPU device's copy (`join_program.rs`, `St::agg_once`) folds once a range.
   GB10 138.7 -> 47.4 ms, M3 74.9 -> 12.5.
2. **Pages given back between launches.** The host side's drops (`Region`s, `rows::Held`, a setfix `Run`'s vectors,
   a sort's scratch) gave 359 ranges back to the OS (`MADV_FREE`, 256 KB each) in a measure, none while a GPU use was
   queued. On a GB10 the device reads the CPU's own page tables (ATS), and each give flushes its translations of the
   whole process and splits the huge page the range lies in, so each launch after walks the tables again, over 4 KB
   pages. A standalone kernel's scattered reads of a populated 128 MB took 0.32 ms, and 38.7 ms while a thread of the
   same process mapped and unmapped 64 KB in a loop (huge pages: 0.33 ms either way; another process's churn: 0.36).
   Over 1 GB of 4 KB pages they took 34 ms against 3.5 on huge pages. So where the device reads the CPU's page tables
   (`rerail_device::device::populates`), the device layer holds give-backs (`ledger::hold_give_backs`): a free keeps
   its pages, and a run's end gives them (`trim_all`, the only give a hold lets through). Linux counts pages given by
   `MADV_FREE` in a process's memory until it reclaims them anyway. 47 -> 8.9 ms.
3. **The head's pages faulted in by the device.** `populate_room` populates a head's room's first rows (its guess) on
   the host before the program writes them, with `populate`'s huge-page advice: 15 ms without it, 8.9 with it.

Ruled out on the way: the head's block is anonymous (not a file mapping that writeback would protect again) and not
in a slab; a host thread reading or writing the line of a header the GPU reads costs 0.04 ms; another process on the
GPU (the other GB10 has none, and measures the same); the CPU's load and the GPU's clock (6% busy, 2,424 MHz, same
times).

With all three (`measure_one_program_against_a_launch_a_level`, 5 runs; device time, then wall):

| ms | GB10 device | M3 device | GB10 wall | M3 wall |
|---|---|---|---|---|
| closure | 25.1 | 44.9 | 48.6 | 81.0 |
| seeds | 3.1 | 4.9 | 25.5 | 26.7 |
| seeds ×10 | 8.9 | 12.1 | 204.9 | 211.4 |
| leveled reach | 19.7 | 25.6 | 51.7 | 44.9 |
| leveled dist (min) | 18.7 | 20.1 | 59.9 | 33.8 |

The fold's cost to the programs without one, the shader before it and after it, interleaved on one GB10 (10 runs,
two each, the hold in both): closure 24.9, 23.4 -> 25.4, 25.2; leveled reach 19.2, 19.0 -> 19.6, 19.6; leveled dist
18.3, 18.2 -> 18.6, 18.6: 1-4%, with the same registers and stack. Single runs of closure vary ±3 ms.

### 0641's hang, reproduced (2026-11-29)

0641's tree (27e6a52042) with its program's calls left in (`UKL_COLD` and `UKL_ONCE` not inlined), on the M3, fails
0641's test (`a_strata_seeds_on_the_device_are_the_cpus_rows_and_counts`) with `kIOGPUCommandBufferCallbackErrorHang`
in under 2 s, every run. The macOS has not changed since May (15.7.7), so the code had. The program's pipeline
compiled in the run (no kernel store, `RERAIL_METAL_KERNELS=off`), at each `maxCallStackDepth` (a temporary override):

| Library | Depth 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 16 |
|---|---|---|---|---|---|---|---|---|---|
| split (decision 0571, which sets 4) | ran | ran | ran | **hung** | ran | ran | ran | ran | ran |
| whole (`RERAIL_METAL_UNITS=off`) | ran | ran | | ran | | | | | ran |

So the hang was the split library's pipeline at its own depth of 4, not calls under an indirect dispatch: 0641's
inlined program had no call depth to set. The same program today splits at a depth of 7 (0731's reached code), and
runs split or whole at 3, 4 and 5 and its own 7. Below the split's depth it runs too, where 0571 found a split
library's calls page-fault past Metal's default of 1: Metal's compiler may size the stack itself where the
descriptor's depth is less than the calls'. Which property of that one pipeline at depth 4 the driver hangs on is
not visible from outside it.

Two traps on the way, both in how the trees ran: a `--tree` run of the old tree from inside this checkout built into
the checkout's target directory on the host, and each tree's next build then took the other's `bitlex`
(`rerail-compiler` refused to compile, `Gram` variants missing) until its sources were touched. The first runs of the
current tree that seemed to hang ran the old tree's binary (`ls -t` of the deps); a test run's own binary is the one
its build names (`Executable ...`).

### Windows: `rerail-tape-format`'s crash and the probe's links (2026-11-29)

`rustc` exited `STATUS_ILLEGAL_INSTRUCTION` compiling `rerail-tape-format` for `x86_64-pc-windows-msvc` at every opt
level, and `cargo check` passed. `-C llvm-args=-debug-pass=Executions` (one codegen unit) showed every function
through the assembly printer, then the crash at the module's end, where its globals are written. The codes'
directory (`codes_dir::DIR`, decision 0697) is a 16 KiB-aligned static, and Windows' objects (COFF) align a section
to 8 KiB at most. On Windows it is aligned to its 4 KiB pages now, its length still a multiple of 16 KiB. Past it,
`rerail-vector`'s probe called `pthread_self` and `dladdr`, which Windows has not: its thread's id
(`GetCurrentThreadId`) and its module's base (`GetModuleHandleExW`) there.

### OpenCL's device-side enqueue: the AMD GPU offers it (2026-11-29)

The probe (`opencl_devices_device_enqueue`) had read the wrong 2.0 constants (0x1052 is the most events on a device,
0x1054 a global variables' size); it reads the on-device queue's properties, largest size and number now (0x104E,
0x1050, 0x1051). The AMD PC's GPU, a Radeon 680M (`gfx1035`, OpenCL 2.0 AMD-APP 3652.0, OpenCL C 2.0): an on-device
queue (properties 0x3: out of order, profiling), up to 8 MiB, one. The 3.0 capabilities query reads 0 there, as a
2.0 driver answers none. The Intel PC lists no OpenCL GPU; the GB10's OpenCL is C 1.2 with none.

### OpenCL's device-side enqueue, built (2026-11-29)

0731's open item, OpenCL 2.x device enqueue, is built, framework-provided as CUDA's is (no caller changed):

- **Device side** (`ukl_opencl_shim.h`, `__UKL_ENQUEUE`, under `UKL_HAS_DEVICE_ENQUEUE`). Beside each kernel,
  `Name__ukl_enqueue`: one work-item, with the kernel's own arguments, the counts' buffer and word, and the group's
  size. It reads the counts where the device wrote them and enqueues the kernel at exactly that grid on the device's
  default queue (`enqueue_kernel(get_default_queue(), CLK_ENQUEUE_FLAGS_NO_WAIT, ndrange_3D(...), ^{ Name(...); })`),
  with no counts, so the child's groups are the grid's. A parent completes once its children have, so the host
  queue's next work waits for it: the shape of CUDA's tail launch.
- **Host side** (`compute_kernel_opencl.rs`). At the device's opening, `on_device_queue` makes its default queue on
  the device (`clCreateCommandQueueWithProperties`, `ON_DEVICE | ON_DEVICE_DEFAULT`, out of order) where it offers one:
  OpenCL 2.x's on-device queue properties and at least one queue, or 3.0's `CL_DEVICE_QUEUE_SUPPORTED`; never with
  emulated SIMD groups, whose kernels build as OpenCL C 1.2. The device then defines `UKL_HAS_DEVICE_ENQUEUE`, and
  each function takes its trampoline beside it. `launch_indirect` launches the trampoline as one work-item where the
  function has one and `RERAIL_INDIRECT` is not `redispatch`; else the re-dispatcher, as before. A kernel with
  `__local` arguments has no trampoline (a child does not share its parent's group memory), and
  `RERAIL_OPENCL_ENQUEUE=off` makes no queue.

Checked:

- `an_indirect_launch_is_enqueued_on_the_device_at_the_counts_grid` (rerail-device): counts of 3,000 groups of 32 under
  a bound of 4,096; every work-item runs once, and the kernel's `get_num_groups(0)` is 3,000 where the device enqueues.
  The AMD PC's Radeon 680M (OpenCL 2.0): enqueued, 3,000 groups. The GB10's OpenCL (C 1.2, no device queue):
  re-dispatched, 1,536 groups.
- `device_tests` with `RERAIL_GPU=opencl` on the Radeon: 10 of 10 pass by the enqueue, 10 of 10 by the
  re-dispatcher.
- The join program's measure on the Radeon did not run: the engine's test build there stops at `rerail-ukl`'s build
  script, which the PC's Application Control policy blocks (os error 4551; the device crates' builds pass it). On
  the way, `rerail-atoms` named `windows-sys` without depending on it; it does now.
- Then (the user: "please allow the build script on the PC") the PC's Smart App Control, which has no per-file
  exceptions, was turned off, and the engine's tests build there: `rerail-facts`' device reads were gated to macOS and
  Linux though their module was Windows' too (widened), and a measure's `getrusage` is Unix's (the test is). The
  program then refuses on the Radeon, as on the GB10's OpenCL: `UnsupportedBackend` (decision 0601: a buffer with
  no device address, OpenCL's without Intel's unified shared memory, runs no join on the device). So the join
  program on OpenCL waits for its buffers' addresses (OpenCL 2.0's shared virtual memory, `clSVMAlloc`, where the
  device has it), not for the enqueue.

### The join program on plain OpenCL (2026-11-30)

The user: "the join program needs to run on openCL even without extensions / the extension should be an
optimization, not a requirement". The program's kernels follow addresses that its tables hold (decision 0601's
jobs, a view's directory, the arena's claims), and OpenCL 1.2 gives the host no buffer's address: before, only
Intel's unified shared memory gave one, and the program refused (`UnsupportedBackend`) everywhere else.

- **Every buffer's address, read by a kernel** (`AddressProbe`, `compute_kernel_opencl.rs`). A one-work-item kernel
  that takes the buffer as an argument writes `(ulong)` of it; the address is read once, at the first ask, and kept
  with the buffer (a region's: its buffer's plus its offset). At the device's opening a check asks what this needs of
  the driver: a buffer's address read twice, other buffers made between, is the same, and a launch writes through it
  from a table with the buffer an argument and with it not. NVIDIA's OpenCL on the GB10 and AMD's on the Radeon 680M
  pass. Where the check fails, buffers have no address and the program runs on the host, as before. Intel's unified
  shared memory stays, an optimization: its host allocations are their own addresses.
- **The device's enqueue keeps the re-dispatcher's bound.** The enqueued child (`__UKL_ENQUEUE`) launches at most the
  groups the device holds at once (the host's `resident`, passed to the launcher), and each runs the virtual groups
  below the counts, as the kernel's entry does: a launch of more groups than the device holds deadlocks a kernel
  whose groups wait on each other (a program's chain). A kernel's group memory (`SHARED` rows) is the block's local
  parameters, as OpenCL 2.0 has it: a kernel's own `__local` arrays are not valid in a block, and the first form, a
  call of the kernel from the block, ran nothing (an index "marked built" was not).
- **No enqueue for a kernel with group memory.** Enqueued in the block form, the program's `join_phase` hung the
  Radeon past its driver's recovery, and Windows stopped (bugcheck 0x133, `DPC_WATCHDOG_VIOLATION`), twice, at the
  same driver address; within the bound the re-dispatcher's launches are at, which ran it. Such kernels take the
  re-dispatcher on OpenCL. Why the driver hangs on the enqueued form is not visible from outside it.
- `RERAIL_OPENCL_FINISH_EACH=1` waits for each launch, so a failed one is named; a submission's own error is now
  reported before its wait's.

Checked: `a_kernel_writes_through_every_buffers_address` (a buffer made here and memory wrapped in place, reached
through a table, the addresses the same after a submission) and the enqueue's test (counts of 100 enqueue 100 groups
on the Radeon, 3,000 the 192 it holds; the GB10's re-dispatcher launches its 1,536) pass on both; `device_tests` 10 of
10 on both. On the Radeon, `stages_on_the_device_are_the_nested_loops_rows` passes, and the program's measure
(`measure_one_program_against_a_launch_a_level`, 3 runs, its rows checked against the CPU's):

| | GPU | wall |
|---|---|---|
| seeds | 10.4 ms | 58.8 ms |
| seeds ×10 | 72.2 ms | 706.1 ms |
| closure | 58.2 ms | 381.8 ms |
| leveled reach | 45.3 ms | 325.3 ms |
| leveled dist (min) | 34.0 ms | 219.1 ms |

On the GB10's OpenCL the program's `join_phase` faulted (`-9999`, after which the context is lost) at its first
launch, in each of the join's tests, while the fused joins' tests (`rerail-accel-gpu`, 22) passed there. Ruled out
first, each by a temporary check in one run of `stages_on_the_device_are_the_nested_loops_rows`: two wraps of the
same host pages (none overlapped); a buffer reached by address and never made current (every live buffer made current
at each submission: the same fault); a bad address in what the host wrote (every word near the device's addresses in
a live buffer); a read or write past an allocation's end (every allocation 1 MiB longer: the same fault).
compute-sanitizer does not instrument OpenCL.

### The join program on the GB10's OpenCL (2026-11-30)

Two causes, each fixed; the join's 16 device tests pass there, three runs in parallel, as on the Radeon (16 of 16),
and rerail-device's OpenCL tests on both (4).

- **The emulated SIMD group.** NVIDIA's OpenCL has no sub-groups, so its SIMD groups were the shim's emulation, whose
  exchange is the threadgroup's barrier: right only where every SIMD group of a threadgroup reaches each operation.
  The program's are not: `row_strjoin` returns the groups past its rows (`if (sg >= groups) return;`) and each group
  loops over its own (`for (row = sg; row < n; row += groups)`), its bitonic sort's shuffles inside, so the groups'
  barriers pair wrongly. Now NVIDIA's warps are the groups (`Groups::Nvidia`, `UKL_OPENCL_NVIDIA`): their
  shuffle and ballot in inline PTX (`shfl.sync`, `vote.sync`), each group's its own, as CUDA's; the device's opening
  checks that a thread's warp lane is its index mod 32 and that a shuffle reads the lane it names (`nv_warps_are`).
  The emulation (`RERAIL_OPENCL_SUBGROUPS=0`, and Apple's OpenCL, which has no SIMD group of its own) runs the
  program at a threadgroup of one SIMD group, with its exchange never inlined (below, "The emulated SIMD group's
  fault").
- **The driver's images.** NVIDIA's OpenCL keeps its own image of a buffer over host pages, made current at each
  submission's edges by a map (`synced`): the end's map writes the whole image back over the host's pages, so a
  descriptor another thread wrote into the same block meanwhile went back to its old bytes ("a relation's
  descriptor overwritten while its index was built", Q265's check), in the tests run in parallel. The GB10's GPU
  follows the host's own addresses (as CUDA's kernels there read the host's memory): an OpenCL kernel given one as an
  integer reads and writes the host's pages, in the heap and in mapped pages, with no map. So on such a device
  (`follows_host_addresses`, checked at the opening in a context of its own; `RERAIL_OPENCL_HOST_ADDRESSES=0` keeps
  the images) no OpenCL buffer is made: every buffer is bound as its host address, which the kernel takes as an
  integer and casts (`UKL_OPENCL_HOST_ADDRESSES`, the shim), and copied by a kernel (`ukl_copy`). Nothing is synced.

A reservation (`device::reserve`) on OpenCL with addresses is the host's pages wrapped, as macOS 15's Metal's is: each
`map` a larger wrap, at another address where buffers' addresses are probed (the Radeon), at the same where they are
the host's (the GB10). Before, a fixed allocation, so a program's arena past its first bytes could only run again
(`a_program_cut_from_one_that_parks_reads_its_rows` failed on OpenCL).

### A device with no SIMD group of its own: two spikes (2026-11-30)

The emulated SIMD group is wrong for the join program (above), so two forms were tried on the GB10's OpenCL, which
can lose only its own context to a fault.

- **One lane a group** (`RERAIL_OPENCL_SIMD_WIDTH=1`): no exchange, no barrier, right for any program. It was refused
  by one sizing only: `agg_group` staged every SIMD group's fold at once in the radix's counts (2,048 words), and at
  one lane a group of 256 threads is 256 groups of 12 words. Now it stages `AGG_SLOTS` (64) at a time, every thread
  joining each round's: one round at 8 groups of 32 lanes, as before; four at one lane. With that the join's 16 device
  tests pass at one lane, in parallel, twice; and with NVIDIA's warps, on CUDA, and on Metal (M1 Max, M3). The Rust
  join program folds sequentially, so only its digests changed. Not measured: a one-lane group's speed, and which of
  the program's per-group bounds (`row_strjoin`'s matches a lane each, `k == SGW`) send more rows to their overflow
  paths at one lane.
- **One SIMD group a threadgroup** (`JOIN_TG` 32 and the host's `join::GROUP` 32, a switch in the spike): the
  emulation's barrier is then the group's. 1 of 16 tests passed: the radix tile runs `UKL_RADIX_THREADS` (256) threads'
  work, and a GPU's narrower group only its first (`UKL_RADIX_VT_MAX` 1: the CPU's groups take 8 a thread), so an
  index's histogram was partial and its build did not run. With `UKL_RADIX_VT_MAX` 8, 0 of 16, faulting: the host sizes
  the scan's and the sort's tiles for 256 threads (`SCAN_TILE`, `SORT_TILE`: 1,024 values; the size scripts'
  `Late::Abs(256)`), the kernels' at 32 threads 128, so their tile counts pass the buffers sized for them. The spike's
  code is not kept.

One lane a group measured on the GB10's OpenCL (`measure_one_program_against_a_launch_a_level`, 5 runs a measure, the
median; three measures each way, in turn, at a load of 1.2 to 1.8; GPU ms, the three measures):

| | NVIDIA's warps (32 lanes) | one lane a group |
|---|---|---|
| seeds | 31.3, 27.8, 30.0 | 27.7, 27.7, 32.2 |
| seeds ×10 | 247.1, 262.8, 254.4 | 266.3, 268.4, 268.9 |
| closure | 189.1, 188.2, 192.8 | 173.0, 192.2, 188.8 |
| leveled reach | 55.5, 53.7, 55.2 | 53.9, 55.1, 54.8 |
| leveled dist (min) | 31.9, 31.8, 31.8 | 31.9, 31.9, 32.0 |

Each stratum's rows (checked against the CPU's), launches, rounds and remaps are the same at both widths. Only
`seeds ×10` is slower at one lane, by about 5%. These strata take little of the program's SIMD-group work: the
measure's columns are integers (no text join: `row_strjoin`, `row_text_one`) and its aggregates are keyed by a
binding (`min {a} _ v0 ...`: none row-free, `agg_group`), and which of its
rows go to a per-group bound's overflow path (`row_strjoin`'s `k == SGW`) the program does not count. The width was
checked in the measuring process (`RERAIL_OPENCL_SIMD_WIDTH=7` panics there).

### The threadgroup's shape, a parameter (`UKL_MAX_BARRIER_WIDTH`)

The kernels' threadgroup shape is one constant, `UKL_MAX_BARRIER_WIDTH` (ukl/backend.h, 256 unless the device
defines it): the most threads one threadgroup barrier spans. What was 256 threads follows it, and each tile keeps its
values whatever its threads:

- the join kernels' group (`JOIN_TG`; accel's `join.uglykl`, `join_sort.uglykl`, the generated tile join): a tile of
  `JOIN_TILE` (1,024) rows, `JOIN_PER` a thread; the small sort's 2,048 rows, `SORT_PER` a thread (at most 64);
- the scan's threads (`UKL_SCAN_THREADS`), its tile 1,024 values (`UKL_SCAN_ITEMS` a thread);
- the radix kernels' threads (`UKL_RADIX_LSZ`), the tile's 256 rows over a narrower group as `UKL_RADIX_VT_MAX`
  virtual threads each.

The host launches at the same width (`join::group()`, `library::scan_threads()`, `radix_threads()`), from
`Device::max_barrier_width()`: OpenCL's is `RERAIL_MAX_BARRIER_WIDTH` when set (a power of two from the SIMD width to
256), else the SIMD width for the emulated SIMD group, else 256; every other backend's is 256 (its kernels are built
ahead for their target).

Measured on the GB10's OpenCL (the join program's tests, 16; `rerail-accel-gpu`'s, 22):

| | join program | accel |
|---|---|---|
| NVIDIA's warps, width 256, 128, 64, 32 | 16 / 16 each | 22 / 22 (256, 32) |
| one lane a group, width 256, 32 | 16 / 16 each | |
| the emulated SIMD group, width 32 (its default) and 256 | 1 / 16 (faults, `-36`); 16 / 16 since its exchange is not inlined (below) | 22 / 22 (256) |
| CUDA (256) | 16 / 16 | |

At 256 the Mac's Metal passes both (16, 29), and the Radeon's OpenCL the join program's (16) and the device's (4).

The emulated SIMD group's fault at a width of 32 is the next section's.

The join program at each width on NVIDIA's warps (`measure_one_program_against_a_launch_a_level`, 5 runs a measure, the
median; two measures each, in turn, at a load of 2.3 to 4.8; GPU ms):

| | 256 | 128 | 64 | 32 |
|---|---|---|---|---|
| seeds | 31.0, 31.5 | 27.6, 30.6 | 29.1, 34.5 | 27.5, 35.8 |
| seeds ×10 | 251.6, 263.9 | 268.4, 273.6 | 264.3, 276.8 | 274.0, 292.6 |
| closure | 189.6, 190.2 | 188.2, 195.8 | 191.1, 198.4 | 194.7, 192.1 |
| leveled reach | 54.6, 55.4 | 54.4, 55.1 | 56.4, 56.7 | 55.2, 55.2 |
| leveled dist (min) | 31.8, 32.0 | 31.3, 31.8 | 31.9, 31.9 | 30.9, 31.0 |

Rows, launches, rounds and remaps are the same at every width. Only `seeds ×10` moves past the noise, about 10%
slower at 32 than at 256.

The Radeon's OpenCL fails two of `rerail-accel-gpu`'s tests (`a_levels_staged_probes_are_the_hosts_joins_batch_after_batch`:
a probe's pairs 0 where the host has 155; `a_started_batch_of_joins_is_charged_on_a_thread_with_no_evaluation`) at
256, and the commit before this change fails them the same way: they are not this change's.

### The Radeon's fused probes: an in-order queue its driver ordered by arguments

The two `rerail-accel-gpu` tests the Radeon failed (above) were one fault: a batch's fused small sort (`sort_all`)
and its fused probe (`probe_all`), launched one after the other on an in-order queue, ran at once. Each reaches the
sort's rows by their addresses, through its job table, and neither binds them; AMD's driver orders an in-order
queue's kernels by their arguments alone, and the two shared none, so the probe read the sort's outputs before they
were written and found no pairs. A sort of 1 row and a probe of 104 found 0 pairs of 19
(`a_fused_small_sort_and_probe_find_the_hosts_pairs`, new). The sort and the probe in two submissions, or every
launch waited for, or `AMD_SERIALIZE_KERNEL=3`, gave the pairs; a barrier (`clEnqueueBarrierWithWaitList`) between
the launches, or each launch waiting on the event of the one before, did not.

Every OpenCL kernel now takes one more hidden parameter after the group counts: the queue's order word
(`__ukl_order`, `ClComputeQueue::order`), which every launch binds and its first work-item writes. Each launch's
arguments then overlap the one's before it, a write after a write, and the driver orders every launch after the one
before it, as an in-order queue asks. On the GB10 it is bound as an address, as every buffer there. Results: the
Radeon 23 of 23 `rerail-accel-gpu` tests, 16 of 16 of the join program, 4 of 4 of the device's OpenCL; the GB10's
OpenCL the same with host addresses and without (16, 23, 23); CUDA 16.

### The emulated SIMD group's fault: NVIDIA's compiler, with the exchange inlined

At a width of 32, where the threadgroup is the SIMD group, the emulated SIMD group still faulted the join program on
the GB10's OpenCL (`-36` after about 8.5 s of `join_phase`, 1 of 16 tests). It was not a divergent exchange: a count
of each exchange's call sites, by lane, found every lane of a group at every site it reached, and a native shuffle of
the site's id in every exchange (`shfl.sync`) agreed. The exchange's values were right too: native shuffles and
ballots in place of the emulation's passed, and the emulation's barriers and stores beside them (their values
compared) still hung. The barrier's form did not matter: `barrier.sync` not aligned, or a `bar.warp.sync` before it,
failed the same. The program's own barriers (`ukl_tg_barrier`, `ukl_tg_barrier_device`) are OpenCL's `barrier` on
every backend, and its waits are bounded.

It is NVIDIA's OpenCL compiler (the driver's of 580.95.05): with its optimizations off (`-cl-opt-disable`) the program
passed, and so it did with only the exchange and the ballot made functions of their own, never inlined
(`__UKL_CL_EXCHANGE`, `static __attribute__((noinline))`, ukl/backend.h). Inlined into the program's stages, their
barriers were placed where the lanes did not all reach them. Every SIMD-group operation of the emulation is one of
those two, so each barrier pair is now one function's, which every operation calls.

On the GB10's OpenCL with the emulation (`RERAIL_OPENCL_SUBGROUPS=0`): the join program 16 of 16 in three runs in a
row, at its default width (32), and at 256 before that width was refused (below); `rerail-accel-gpu` 23 of 23. The join program's 16 tests took 3.18 s,
against NVIDIA's warps' 2.80 s; the index test that hung for 11.3 s took 0.35 s. The emulation's default width stays
32: at 256 a threadgroup holds 8 SIMD groups, and `row_strjoin`'s groups past its rows return before their
exchanges (above), which these tests do not reach.

That width is now the emulation's only one. The join program's text stages (`row_strjoin`, `row_text_one`) run a
SIMD group a row, each group on its own path: past its rows it returns, and over a row it walks that row's
candidates or bytes, with exchanges inside, or leaves early. Each group's exchanges are its own on every backend
whose SIMD group is the device's (Metal, CUDA, HIP, NVIDIA's warps, sub-groups), and so they are written. The
emulation's exchange is the threadgroup's barrier, so a threadgroup of several groups would pair different groups'
barriers. Making the stages threadgroup-uniform would put every group through every exchange of the widest row, on
every backend, for a shape no device needs. So the emulation's threadgroup is one SIMD group: `UKL_MAX_BARRIER_WIDTH`
defaults to `UKL_SIMD_WIDTH` under it (ukl/backend.h), its headers do not build at another (`#error`), and the host
refuses `RERAIL_MAX_BARRIER_WIDTH` at another (`max_barrier_width`). On the GB10's OpenCL: the join program 16 of 16
emulated and on the warps, `RERAIL_MAX_BARRIER_WIDTH=256` emulated refused with its message, the ukl crate's OpenCL
headers' checks 4 of 4.

### Loops the device ends, launched in batches (2026-12-02)

The user, of the delta wave's Δfix rounds (abstraction-design, 2026-12-02): "Do you think 2700 kernel launches, most of
which are wasted, and waiting for all of the launches, is competent?", then "do 1": the wave's run as an UglyCL
program, UglyCL's device loops no longer launched to their most.

- A loop whose end, or a break, the device decides was launched its most turns, those after the end running no
  groups. It is now launched in batches (`Launcher::batch`, by default 1, 1, 2, 4, ... turns: as many as so far),
  and after each the lowering parks (`Launcher::park`) and reads every guard the loop runs under: its flag, cleared
  first where its `until` holds now, and each condition of the device's around it. It ends once one fails. A loop of
  `R` turns launches at most `2R + 1` and parks `O(log R)` times; a launcher whose park costs nothing (the host's
  memory) can park each turn (`batch` 1). `Report::polls` counts these parks.
- `(at w)`: word `w`'s first control word's index, a host value, for a kernel that writes the word in a buffer of
  the control words and is told where.
- Tests: `rerail-uglycl`'s `a_loop_until_a_word_ends_on_the_device` (8 launches for 3 turns, at a most of 10 and of
  100,000; 6 with a park each turn), `a_long_loop_launches_twice_its_turns_at_most` (1 to 1,000 turns),
  `at_gives_a_words_control_index`, and the break and drain tests' counts; `rerail-gpu`'s 9 `uglycl_tests` on the
  CPU device and Metal (the M5).
