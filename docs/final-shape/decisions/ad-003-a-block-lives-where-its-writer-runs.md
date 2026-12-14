# AD-003: A block lives where its writer runs

**Status:** decided, 2026-11-30: AD-003's step A2 (the host code into operations), as its residency design; then step A4
(below). Builds on
0440 §7.2 (memory domains, replicas by the directory), 0491 (the region's versions and mirrors) and AD-001. The user:
"the memory is already on the GPU so the next step should stay there; getting GPU memory onto the host can be terribly
expensive"; "On some GPUs we do have device memory, and some devices don't support coherent or host access at all. We
will need to do explicit replicas, with a fast-path coherent/shared path"; "It needs to be possible to read back only
a part of a block to the host, for example a result code."

## The problem

A2 was to remove the `sync_host` loops at a flush and at a launch's end. Those loops ran only in a device domain of
its own (`Gpu::discrete`), which one test made. Every run used `Gpu::host()`, domain 0: on a discrete card every
block was host memory the GPU read over the bus (CUDA's `cuMemHostRegister`), so no block was ever in the card's
memory, and removing the loops changed nothing. Nothing placed a block in a device's memory, a freeze dropped a block's
copies and read its length from the host's bytes, and a host read of one word moved its whole block.

## The decision

**A device says what its memory is** (`rerail_gpu::device::MemoryKind`, from the device's attributes, never its name):

| Kind | Devices | Where a block lives |
|---|---|---|
| `Unified` | Apple's, a GB10's, an integrated GPU, the CPU device | the host's memory, read in place (domain 0) |
| `Managed` | NVIDIA's discrete cards on Linux | the card's managed memory, which the host addresses and the driver migrates (domain 0) |
| `Mapped` | a discrete card beside pinned host memory it reads at the host's address | a replica in the card's memory (domain 1) |
| `Private` | a device with no coherent host access (an OpenCL driver's image; HIP on Windows, which maps registered memory elsewhere than the host's address) | a replica in its memory (domain 1) |

A CUDA or HIP device's kind is `MemoryKind::of_attributes(pageable, managed, host_pointer)`, the table of the farm's
devices its test.

`Gpu::new` takes the domain the kind calls for; `RERAIL_DEVICE_MEMORY=replicas`, `host` or `device` forces one path
on any device (`device`: every block in the device's own memory, the managed path; `Gpu::in_device_memory`). On a managed
device the directory makes every block in the device's memory (`Kernels::memory`, `Directory::with_memory`,
`region::DeviceMemory`): one copy, read in place by both, which the driver moves (0353: the memory hierarchy).

**A block is born in its writer's domain.** In a domain of its own, a launch places every block it reaches before it
binds them (`op::place`, `Directory::place`): a copy in the device's memory (`region::DeviceCopy`, private storage),
handed over as it lies (nothing fills it: amended 2026-12-03, below), sized to the block's capacity. A write leaves the latest version there. A block read there goes
up once a version. When a block's capacity grows (`Directory::grow`), its copies grow on the device
(`Region::grow_copies`, `Mirror::grown`), nothing through the host. A copy holds its block's capacity and moves whole:
a kernel writes anywhere within it, past the block's used bytes too (`order` appends at its cache's own cursor).

**Nothing comes back when a launch or a flush ends.** The two `sync_host` loops are gone. A host use brings what it
names, at the moment it starts: a CPU-placed launch or a host read pins for the host (`Pins::Host`) and moves each
block a device holds the latest of (`Directory::to_host`); a device's launch pins for the device (`Pins::Device`,
`Pins::Queued`) and moves nothing. Each move is counted (`Directory::moved`), by the host use that named it
(`Directory::moves_by_use`).
`engine-no-device-readback` is a Steer rule at zero findings: a readback (`sync_host`, `sync_host_range`, `drop_copy`'s
write-back) anywhere but the directory's three moves (`to_host`, `read_range`, `reserve_room`'s eviction) is refused
(amended 2026-12-01: the `// host point` marks that once excused a move are gone).

**A host read may name a range.** `Directory::read_range(op, id, at, len)` moves those bytes alone, from the domain that
holds the latest version into the block's own host bytes at the same offset (`Region::sync_host_range`,
`Mirror::download(at, ..)`, `rerail_gpu::device::copy_to_host_sync`). The region records the ranges the host holds
(`Access::host_ranges`, cleared when the version moves); a range pin (`pin_range`) reads a range it holds; a whole pin
still needs the whole block. The validation mode's count is read this way (4 bytes).

**A freeze keeps the copies.** `Directory::freeze` reads the body's length word as a range (8 bytes; the residency
design took the length from the launch's meter, but the meter's front is the block's, and the freeze trims to the
body's own length, which its writer leaves in that word), carries the
open block's copies to the frozen block's region (`Region::carry`, `Region::adopt`; 0440: a frozen version's replicas
are never invalidated), and freezes the block where it lies. A host read moves all the copy holds, as a write does: a block's own structures may lie past what its kernels
claim (an operator's cache keeps its entries at its own cursor, past the block's used bytes), and the cache's host
readers read them there. The region can hand a read the used bytes alone (`Region::try_begin_read_of`: a read pin
of a block whose host bytes hold its used bytes is given those, and no more); the directory takes it once the cache's
kernels claim their bytes. A block frozen with its host bytes behind is a record: it
is not writable, and its header's stamp and page protection wait for the download that brings its bytes. A read in
place of a block whose host bytes are behind panics (`Block::bytes`): a stale read is never silent. A kept block's
file is the host's, so its bytes come back before it is frozen.

**A device domain holds its copies within a budget** (0440 §7.3): the least of `RERAIL_DEVICE_MB` and what the device
can hold (`Device::memory_budget`: CUDA's and HIP's free memory, Metal's recommended working set). Placing a copy past
it evicts the copies no launch reached for longest (`Directory::reserve_room`; `Directory::reached` stamps each launch's
blocks), never one of the launch's own; a copy a queued launch uses goes once the batch's launches are done. A copy
that alone holds its block's latest version is brought to the host first (`Region::drop_copy`), a move counted.
When no copy can go, the launch fails naming the budget: nothing falls back to the host on its own.

## What it measures

The boot run of l0 on the M5's Metal, three ways, each finds what the CPU finds:

| Path | Blocks | Moves to the host | Time (Relax, best of 2) |
|---|---|---|---|
| The host's memory, read in place (`Gpu::host`) | 0 in the device's memory | 0 | 57-295 ms |
| The device's own memory (`Gpu::in_device_memory`: the managed path) | 96 made there | 0 | 98-136 ms |
| Replicas (`Gpu::discrete(1)`) | 74 copies placed, 252 MB | 40, 114 MB | 159-189 ms |

The times are Relax's, on a loaded machine, and moved by a factor of up to 5 from run to run: they rank nothing. The
moves are the measure: each is a host read the B steps of AD-003 remove. By the use that named it: `atoms` 1 (102
MB, the whole copy: the reason above), `read` 9 (10.6 MB), `digest` 1 (1.2 MB), `L1's runs` 8, `a parts block` 4,
`freeze` 11 (88 bytes: the length words), and 6 more of one or two each. Within a budget of 192 MB, 12 copies are
evicted (115 MB), one move more. With launches placed on the CPU or the device by a seed (2 seeds, 8 on the CPU and
6 on the device each), replicas find what the CPU finds: 21 and 29 moves.

## A4: a block begins in the operation that fills it

The host makes a block and names it in the launch's descriptor table; it no longer pins a new block to write its
header. The operation that fills the block writes it, from its signature. Nothing is read from zeros: a block's state
is what its writer wrote, and a reader asserts what it needs is there.

**The header phase.** An operation's interface (`operations.uglykl`) declares the headers it writes, beside its
slots: `REFERS, slot, field, "n"` (a slot's references, the params' pairs from `field` on) and `RUNS, slot, of,
"field"` or `RUNS, slot, shape, "name"` (a δ runs block it writes: its rows' shape that of the layer whose id params
field `field` holds, or a fixed shape, `op::fixed_shape`: `kform K`, `asks`). `Registry::declare` checks each row: a
written slot, a block-id field, a shape it knows. The runner adds the phase (`op::HEADER`) before the operation's own:
on the CPU `twin_header`, on a device `<name>_header`, generated from the same rows (`ukl::header_kernels`, over
`<ukl/delta/op.h>`'s `delta_refer`, `delta_runs_shape_of` and `delta_begin_runs`). It is charged as any phase's turn.
An operation whose signature declares no header rows has an empty header phase, and nothing is dispatched for it.

- **References.** A new block's reference table is written empty as the directory adopts it (its mark, no
  references: `Directory::adopt_new`), so a chunk taken again never shows an earlier block's table.
  `Directory::refer` keeps the directory's own record (the referred block held, frozen, fixed, at most
  `MAX_REFS`, 32-bit offsets) and writes nothing. The reference table is the operation's: `consolidate` and `merge`
  write their layer's reference to the layer below; `refs` (no phase but the header) writes a block's whole table
  (`Runner::refer`: k0's holders, the docs block, the pins block). `refs` reads a table only where its writer wrote
  one (its mark), and says none otherwise (`Option`): a layer with a layer below and no table is refused
  (`ChainError::Unreferenced`).
- **Runs blocks.** `open_runs` reserves the block and notes its room (`runs_cap` of the block's length); it writes
  nothing and records nothing else. The directory records whether a block was begun (`Directory::begun`). A launch
  that writes a `RUNS` slot whose block is not begun begins it: a bit in its params' tail (`op::with_begins`, a word
  at `begins_at`), and its header phase writes the header from the row's shape and the block's length (the
  descriptor's). Its index (the slots' keys and nets, the key columns' buckets: `runs_index`) is cleared by the clear
  phase after the header (`op::CLEAR`, a word an item), only for a block whose memory may hold earlier bytes: the
  params' tail's second word (`Block::holds_earlier`, or a copy in a domain of the device's own). The host's begins
  (`runs_pin`, the plan block's sections) clear it the same way (`clear_runs_index`). A runs block the host fills with its own rows (RunsW pushes: AD-003 rule 4's inputs, which A5 moves
  into the plan block) is begun by its filler, at that write pin (`Directory::runs_pin(id, shape, ..)`, marked
  `host point: launch`). `Runs::new` asserts the runs mark. A runs block nothing began is never read: its commit
  commits nothing (`Trace::commit_wide`), and every reader asks `begun` first (an operator's output and asks,
  `Out::room`, the leaves, L1's selection and runs, `drop_parts`, `facts`).
- **Control and docs blocks.** The host's own inputs enter once, as a launch's input (`Runner::input`: the load plan,
  the parse control, intern's names). A control block whose counts an operation adds to has them written zero as
  it enters, by the host (`answer_load`'s counts, through `Runner::input`), never read from the memory as made. `docs_of` opens its docs block itself. With no rows, `DocsIn::launch` launches nothing and says so
  (`DocsOf::opened`, `DocsIn::written`): the docs block is not read, and a `k0_pass` over it is refused.
- **intern's symbols block** holds only what intern computes: the path's and module's symbols, then each node's
  symbol (`PATH_SYM_AT`, `MODULE_SYM_AT`, `NODES_AT`, 8 bytes a node). It has no header of its own. The node count is
  the tape's (its header's word, read where the tape lies), the names the names block's, the view the tape's: a
  reader reads each in its own block. The host reserves `syms_bytes(n)` from the tape's node count.
- **The validation word** is zeroed by the first count kernel (`delta_work_reset`), not by the host.

**The seal is explicit.** A writer that knows its used length says it (`Ctx::seal`, `DELTA_SEAL(k, used)`: the
meter's word for slot `k`): `consolidate`/`merge` the layer's length, `docs_of` the docs block's, intern the symbols
block's. The directory records it (`Directory::sealed_at`), and `freeze` trims to it with no read; a block no writer
sealed keeps its whole body. The freeze's 8-byte read of A2 is gone. A block's facts (the version check's) are read
whole, with its seal beside it (`FactsFn`'s `sealed`): intern's symbols block counts its nodes by it; a layer's body is
its header alone, its rows past it. The meter is the launch's word the runner reads
already; A3's answer block takes these lengths into its let-go list.

**Amended 2026-12-03: nothing is zeroed as it is handed over.** The port's region chunks (0749 3'a) hand memory
out again, so a structure that read zero as its empty state read an earlier block's bytes. Each now writes its own
clear state where its memory is not fresh, and nothing else is zeroed: the directory no longer clears a new block's
body (`adopt_new`) or a grown one (`grow_body`), a device copy (`DeviceCopy::new`) and the device's own memory
(`DeviceMemory::new`, which no longer says it reads zero) are not filled, and the runs index (the clear phase), the
reference table (written empty), `answer_load`'s counts and the atoms table (`AtomsW::lay_out`: its root written
whole, its slots cleared where used) write their own.

## A5, B6, A3, A1, B3, B8, C2, A6: built so far

**A5, the plan block** (`plan.rs`). A run's host-originated relations enter once, at binding, as one block of
sections, each a runs region of its shape (`Plan::write`, through `Runner::input`: `host point: launch`): the want
(`Tag::Want`), the documents a run names (`Tag::Asked`), and the rows a trace is given (`Tag::Given`). An operation
reads a section as an input like any runs block: `replace_rows`' given rows lie at `given_at` in their slot, and its
runs header's shape is the section's (`RUNS, runs, like, "given"`: `RunsShape::Like`, `delta_runs_shape_like`).

**B6, probes into `replace_rows`.** `replace_rows` gained a whole mode (`ReplaceP::whole`), the anti step of each
side against the other: a given row the state lacks comes, a row of the state no given row is goes. With it:
- `Instance::set_want` is one launch over the plan's want; no probe of the want. The host's own record of what it last
  gave, at the head it left, skips the launch when the want is the same (the identity run's one launch stays one).
- `run`'s check of the asks against the documents it names is one launch (`Asked::of`): rows gone are requests it
  names no path for, a row come a named document not asked. Read at the run's answer; kept while the asks' head and
  the names stay.
- `put_row` and the leaves no longer probe: the host gives a keyed row (`Trace::give`), and its change is found on
  the device at the commit. A read's commit gives every trace's rows, the document set's tape among them, in one wide
  launch (`Trace::given_runs_wide`), then one `consolidate` (the edit's read stays at 5 launches). A key given the same
  row it last committed gives nothing (`Trace::gave`, cleared by any commit of rows not given).
- `Trace::holds` and the run-end roll-up count are the host's record of the layers it made (`Trace::chain`), never a
  walk of the layers.
- An empty change is a commit of nothing (B1): the commit's check reads consolidate's control, added and gone, and on
  zero the trace stays where it was.

**A3, the answer.** The batch's words begin with the run's answer: the refusal word (AD-001's stop word), its reason
(the refusing launch's place, fault or overflow) and a counter of launches run (`ANSWER_*` in `<ukl/delta/op.h>`).
The host reads it once per flush (`Kernels::flush_batch` returns `BatchAnswer`), and the flush's refused launch is
the answer's.

**A1, placement** (`place.rs`). The runner chooses each launch's side by cost: its work (the bytes it reads) times
the side's measured cost per byte for the operation, plus the bytes of its inputs with no copy on that side times the
link's cost per byte. A side not yet measured for the operation is tried first. A mixed runner keeps its seeded
choice.

**B3, the state digest.** A layer's header holds `state_digest`, its own digest plus the layer below's, written by
`seal` (twin and UKL); `Trace::digest` reads that one word.

**B8, the tape's counts.** `parse` writes each tape's node count and first ERROR node beside its place
(`PARSE_WORDS` 7, `ParsedTape`); `parsed_tape` reads those, and the tape only to name a refused statement.

**C2 (part).** `facts_of` is the twins crate's (`trace::facts_of`, its `facts` feature, which allocates).

**A6 (part).** The pins block is written through `Runner::input_placed`; reading it back, and a kept folder's
reference tables, are marked `host point: enters the engine`.

**Found on replicas.** A runs block a device launch began and wrote, committed by a launch queued behind it, read as
zeros in the commit's check: the directory dropped the block's copies when it let the block go
(`Directory::release`), while the check still held it and the latest bytes were the device's copy alone. A block's
copies now go with its last holder (`sweep`). A runs slot's whole region is its launch's written bytes (its rows are
claimed in the runs' own counter, not the block's front), so a host read brings back the header and the rows.
`replace_rows` takes a given row of −1 as its key taken out (the state's rows of the key go, none comes), in the twin
and the kernel.

Rules: host reads 69 → 64, host writes 40 → 33, host compute 106 → 98.

Verified: delta_exec 116, delta_twins, delta_core 35, delta_device 19 on Metal (the M5), the CPU program's Rust
check under cargo; clippy clean.

## B2: roll-ups decided by consolidate, gated on the device

`consolidate` applies the geometric policy (`due_to_merge`) over the layers below the one it writes and puts the
decision in its control: how many layers are due, and the layer below that range (`DUE_BELOW_AT`). A `merge` is
queued after every geometric trace's `consolidate`, in the same batch, with nothing read between them. It gates
itself on those words (`MergeP::gate`): with fewer than 2 due, every phase has no item (twin and kernel alike). It
reads its count and the layer below from control, and writes its own reference to that layer, which its params
cannot name. Its room is the most the merged rows can be: the new layer's room and the host's record of every
layer's rows below it (`Trace::rows`; below a resumed head, the bytes the directory holds there).

Each launch writes a head word into control (`HEAD_AT`). It says which layer the trace's state is at: the one below
(an empty change, B1), the commit's own, or the merge's. The commit's layer is the head until that word is read,
since it holds the same state. `Trace::take_answer` reads the word at the commit, when its launches are done there
(host point: the run's answer): on the CPU, always. Merged, the merge's layer is held by its reference and becomes
the head, and the chain drops the layers it merged. A commit whose launches are still queued keeps its own layer
and lets the merge's go. Its answer is then not taken later (`Trace::settle`, at the next commit), because the
commit's layer has been handed out by then as a head (a run's `from`, its pins), and letting it go would free a
block its holder reads. `roll_up_run` is the same decision at a run's end:
the run's layers merged (`merge` with its own control, which decides the range over the merged layer), then a gated
merge queued after it.

A run's δ that outgrew its runs block is `consolidate`'s refusal (`REFUSED_OUTGREW`). The twin's refusal is a
fault (`Fault::Refused`), as the kernel's is. So the commit has no check: AD-002's `may_roll` bound, its
`check_after` and its due and empty cells are gone. The refusal's message is read only on the error path.

A registry case each for a gated merge that merges (two layers over the first) and one with none due.

**Where the page does not hold.** The page says the P1 tests stay unchanged. But a commit is now two launches,
`consolidate` and its gated merge, so the edit's read takes 6 launches, not 5 (`l1::tests`). The P1 comparison
across sizes subtracts only a run end's roll-ups (`laws::merges`, the `rolled up` phase). A gated merge is launched
at every size, whether or not it merges. A gated merge's rows taken in are not in the validation ledger's
`rows in`: the host does not know them.

On a device, a commit's launches are queued, so its answer is ready at the commit only when a host point flushed
the batch first. So a device's trace mostly keeps each commit's layer, and the geometric policy merges only where
the answer was ready. The page's roll-ups decided on the device then do not bound a device's chains yet. Bounding
them needs the answer taken where no head of the trace is held outside it.

## B4: house is an operation

`house` names a run's new blobs and houses them in one launch, one item per blob. Their places, `(block, at, len)`
rows, enter through the plan block (`Tag::Places`). `hash` gives each blob a lane, which computes the SHA-256 of
its bytes where they lie: the twin's by hand (FIPS 180-4, checked against the NIST vectors) and the kernel's.
`probe` is one threadgroup. An item adds a row when it is the first of its bytes in the launch, new to the rows'
open runs (blobs housed earlier in the run) and new to the rows' state. It writes the rows into the open runs in
the items' order (an exclusive scan per round), which the run commits with its other traces.

The names block refers to the blobs' blocks (a `REFERS` row: 16 blocks at most per launch; past that, a launch
more), so the launch reaches their bytes. The host reads the names once the launch is done (host point: the run's
answer). They key the documents' rows and the store's objects.

The host keeps its own record of the pairs claimed in a trace's open runs and of their room (`Trace::room_for`). An
operation writing there gets room without a read.

`forget_dead` is an anti step, `anti_rows`: the blob rows' state against the directory's live blocks on its block
column. The live blocks enter through the plan block (`Tag::Live`), in id order as the directory lists them, so the
step finds a block by binary search (nothing sorted). It shares `replace_rows`' twin and kernel (`ReplaceP::anti`),
but is its own signature, because its runs are the state's rows, not the given keys'. It commits the open runs
first, and its kills right after, so a blob re-housed after its slab went is new again. It runs only when the
residency changed since the last look, as before.

`BlobRows::len` is now a test's reading only.

Registry cases cover blobs that are new, known, in the open runs, repeated, empty and on each side of a padding
block, plus 300 blobs of up to 700 bytes. `anti_rows` has a case of 300 rows over two layers against live blocks with gaps.

**Not yet as the page says.** The page asks for one `house` over all the run's blobs. An edit's read still houses
twice: the parse answer's source and tape, then intern's symbols. The parse answer gives the tape's name, and intern
is keyed by it, so housing all three in one launch after intern needs the answers to give places, not names. The
edit's read is 8 launches (`l1::tests`). `BlobRows::get` (its `row`, a probe by `Trace::now`) is still a host read:
the answers decide by it whether a document's blobs are resident.

## B5: the producing operation writes its own pairs

The product has no host push into a runs block or a parts block left. Its rows were already written by operations
or given through the plan block (B6's `give`: a leaf, the document set's answers). What remained:

- `Parts::open` makes the block and writes nothing. Its writer seals it (`semi_change`, `change_rows`,
  `named_blocks`, `docs_of` each seal in every path: the count and the length, twin and kernel). A block no launch
  wrote is never read. `semi::select` says whether it launched, and `parts_of` gives a parts block it did not launch
  as none (`Parts::bounded` at 0). L1's selection keeps its parts' bound at 0 then, so `room_of` does not read them.
  `DocsOf`'s list is bound only when `docs_of` wrote it.
- `k0_pass` always takes its documents gone. L1's cold run gives it the selection's parts: none retracted from ∅,
  sealed by `change_rows`, which ran whenever there is a document. The host's empty parts block is gone.
- `Trace::write`, `written_diff`, the operators' `Writer` (`Out::writer`, `Asks::writer`), `push_layer`, `push_with`
  and `Parts::write` are test support: tests' operators (`toys`), the harness's inputs and the registry cases (C1).

## B9: names stay in intern

The host no longer looks a name up in the atoms block. A name it has (a path, a module) is turned into its symbol by an
operation, as intern turns a document's:

- `intern` answers the host. Its symbols block's head holds the path's and the module's symbols (as before), and its
  names block, now read-write, gets one word past the names given: the atoms' count once its scan is done
  (`intern::count_at`). The host reads both once the batch is done (`intern::interned`, the run's answer).
- `names` (`intern.rs`, `ukl/intern.uglykl`): names the host has enter through the plan block, two sections
  (`Tag::NameLens`, a length a row; `Tag::NameBytes`, their bytes back to back in a column of words, read in place:
  a column's cells lie back to back), and are found (or made, where its params say) in the atoms by one lane, their
  symbols and the atoms' count written into its answer. It runs for a name the
  host has no answer for: a path asked before any intern named it (`DocSet::key`, `row_at`), the atoms' count before a
  run's first intern.
- `sym::Answered` (in `World`) is the host's record of the answers it read: a symbol keeps its id while its atoms block
  lasts, so a path's symbol read once holds, and the count is the last answer's. An identity run reads it and launches
  nothing for its names. A name found missing is recorded too, while the count is the one it was missing at; an
  intern key with a name recorded missing launches nothing (`Answered::all`). An edit that adds a module asks
  `names` once for its new path (P1's bound on an edit's read is 9: before B9 the host's own lookup was free).
- `language`: the language's table is written by an operation (`intern::LANGUAGE`, one lane), once a directory, then
  frozen (A4).
- `Atoms::find`, `Atoms::count`, `sym::find` and `Names::new` are test readings (`cfg(test-hooks)`); `Atoms::name`, for
  a message, keeps its mark.

## A6: the marks, and the kept blocks named by an anti step

- The reads and compute rules take all five marks (`host point: leaves the engine | enters the engine | a message |
  the run's answer | launch`); the writes rule takes `launch` alone. `Pins::open` and `Directory::open_kept` are the
  run's state entering the engine.
- `BlobRows::named_beyond` (`files.rs`): the blobs' rows whose blocks the directory no longer holds are found by
  `anti_rows` over the plan's `Tag::Live` keys, and `Bench::open` reads its runs as they enter the engine.

## B6: probes are lookups

- `Trace::lookup` (`trace.rs`): a key's row is the host's record when it gave or found the row since the last commit
  (`Trace::gave`), else one `replace_rows` over the head with the key given as taken out (−1): its runs hold the
  state's rows of that key, read as the lookup's answer and recorded. `files::lookup`, `by_content`, `resident`'s
  places, `intern_answer` and `DocSet::walk` (`row_at`, `key`: the names symbol, then lookups from `doc_key`,
  `next_key` on another path's row) use it. `Trace::now`, `probe`, `reading` and `Row::of` are test readings.
- `BlobRows::known` records where each blob it housed or looked up lies (`house` now answers whether it added each
  blob's row: its names block's stride is 40, the word at 32), so `BlobRows::get` launches nothing for a blob the run
  has placed. `place_now` is the tests' reading.
- Sizes are the host's record (`Trace::bound`): `Read::end` on a view is gone from `boot.rs`, `set_want_planned` and
  L1's selection and run (`In::bound`, `At::bound`, `Out::kept_rows`).

## B1: counts after a launch are the commit's

- `Instance::step` commits its outputs and asks as their runs lie, in one `commit_wide_rooms`: a runs block that
  outgrew its room comes back from its refused commit's answer with the room its writers needed, and the step runs
  again there. Its own room check, `holds_rows` (a test reading now) and the empty-runs filter in `commit_open` go: an
  empty runs block is a commit of nothing.
- `drop_parts` returns nothing: the pairs it pushes are its own count. L1's `read_docs` counts no pushed pairs, and its
  kept relations' rooms are `Out::kept_rows`.
- A parts block passes to the next operation at its room (`semi::parts_of`, `named_blocks`, `Selected::sealed`):
  `Parts::sealed` and `Parts::each` are test readings. `resident` reads the documents to load and the blocks to keep
  resident once, as the run's answer (the host loads files: outside the engine).

## B3: the cache key is read where the heads lie

- `cache_open` and `cache_commit` take a key block that refers to the inputs' and the want's heads, and their params
  name the heads (`CacheP`: the host's part, the globals' counts, and up to eight heads). Each reads every head's
  state digest word where it lies and mixes them (`cache::key`, `ukl/cache.uglykl`'s `cache_key`), so the host reads no
  digest and compares none. `inputs_digest` became `inputs_key`; `Trace::digest`, `CacheW::read`, `CacheW::body` and
  `SizesRead::of` are test readings, and `OpCache::open` (which reads `held`) the registry's.

## C2: L9 is an operation

- `l9_check` (`semi.rs`, `ukl/semi.uglykl`): one threadgroup walks the output's change and seeks each changed row's
  partition among its inputs' and its demand's changes, where their layers lie (a key block refers to every head); its
  answer is one word, read as the validation mode's. `Instance::changed_within` launches it once an output.
  Cases: `l9_beyond_case`, `l9_within_case`.

## C1: the registry's cases are short runs

- A case's given pairs enter as a plan block of one section (`given_runs`: its block start the block's); parts blocks
  are made by `change_rows` (`parts_block`); docs blocks by `docs_of` from a selection of the documents' rows
  (`k0_docs`); L1's cache's sizes by a `k0_pass` of the case's own (`k0_launch`, `room_of_case`); the house case's
  known and open rows by `house` launches; the merge's room from the pairs the case pushed.

## B2: the commit's answer is read at the commit

- The page reads each commit's answer once, at the run's end. The host still compares heads within a run: the set's
  coverage against the asks (`DocSet::forget_unasked`), the asks' answer against the names (`Asked::of`) and a round's
  end (`docs.tape.head() == from`). With the answer put off, an empty change left its layer as the head on a device,
  so those compares missed, the run took another round, and its launches were not the CPU's. So `commit_wide_rooms`
  and `roll_up_run` read the answer at the commit, after flushing the batch for its control (host point: the run's
  answer). An answer read later (`settle`) still counts its pairs, and an empty change gives the trace back its record
  of rows found (`Pending::gave`). To read it at the run's end, those compares have to move to the device first.
- `DocSet::rolled_up` carries the asks' answer (`asked_at`) to the rolled-up head, as it carries the set's coverage.

## Device fixes found by this step's removed host reads

- `region::try_pin_in`: handing a queued write's pin (`pin_block_queued`) to its fence ended a CPU write that never
  happened. The host's bytes were marked the latest, so the next upload overwrote the device's copy, which held the
  latest, with the host's stale bytes. A host read in between (the removed room checks) used to bring the copy back
  first and hid this.
- `Directory::queue`: a queued launch's blocks are the batch's when it is queued. `place` may flush the batch for room
  in a device domain, which forgot the blocks the launch had pinned, so a later host use did not wait for it.
- `probe_of_key` (`ukl/delta/trace.h`): `replace_rows`' probe seeks the whole key, where the layer's order begins with
  the key's columns, as the twin's `Read::matching` does. Seeking its first column alone walked a whole partition
  (the answers' answerer), so a lookup's reads grew with the set (P1).

## Not yet: two host points the runner cannot remove alone

- B1's rooms before a launch: `room_read` and `cache_held` read `room_of`'s words and the cache's held word to size
  L1's runs. The page's design has the next launch's reservation read the room on the device (an indirect size);
  the runner reserves a block at its making, on the host, today. Settled 2026-12-01: they stay, as counters the host
  sizes by, read at the one host point L1's run already has, each a range read of its words (`Directory::words`:
  7 words and 1), with the parts block's count beside them.
- B7: done by names (below, "Unwound"): a launch reaches a block a held block names (`Directory::name`).

## Unwound, 2026-12-01

These steps moved host reads into operations where the host read only its own answers or a lookup, and made the
engine worse for it. They are removed. The design page stays as agreed.

- B2: `consolidate` no longer decides roll-ups for a gated merge after every commit. There is no head word, no
  `take_answer`, `settle` or `Pending`, and no launch past the commit. The host reads the commit's control once the
  commit is done: refused, rows changed, pairs taken, and `due`, as AD-002 has it. An empty change drops the layer.
  When `due` is 2 or more, the host launches a merge of those layers over its own record of their rows. A run's
  end rolls up the same way (`Trace::due`). Merge has no control slot. B1's outgrown refusal and `PAIRS_AT` stay.
  One consolidate and one commit per run comes later, as a design page.
- B3: there are no key blocks and no heads named in `CacheP`. The host reads each head's 8-byte digest word where it
  lies (`CacheKey::digest`, one `read_range` each) and gives the cache's operations the key. The layer header keeps
  its digest word.
- B6's lookups: a lookup is no longer a `replace_rows` launch with key −1. `Trace::now` probes the state where it
  lies, then the run's open runs. The `gave` and `known` records, which only saved those launches, are gone. Given
  rows, `set_want` and the wide give stay.
- B9: there is no `names` operation, no `NameLens` or `NameBytes` plan sections, no `sym::Answered`, and intern
  writes no count word. The host finds a name in the atoms block where it lies (`Atoms::find`, `Atoms::count`). The
  `language` operation stays.
- C1: the registry's cases write their inputs directly: runs, parts, docs and caches by pin, and the blobs' rows
  without a `house` launch of their own.
- C2: L9 is the host's check in the validation mode (`changed_within`), not the `l9_check` operation.
- B7's holders are names (`Directory::name`): no holder blocks, no `bind`, no 31-reference limit. Each parse pass
  makes one `house`.

## A host read moves the bytes it reads, 2026-12-01

A lookup, an answer, a count or a control word is a range read (`Directory::read_range`, `Directory::words`), not a
pin of the whole block:

- `Atoms::find`, `name` and `count` read the atoms by ranges (`atoms::Ranged`): the root, each slot probed, the ends
  and the string compared.
- The commit's answer: four words of each control (added, gone, due, pairs).
- `k0_pass`'s refusal and rows placed (four words), its docs block's count, missing document and nodes (three), the
  cache's `held` word, and a parts block's count and partitions.

On the M5's Metal, the replicas boot run moves 9.6 MB of 273 MB placed (44 moves), against 112 MB before: the atoms'
lookups 183 bytes (101 MB before), the commit's answers 512 bytes (512 KB). What still moves a whole copy: the test's
own `read` of the K-form (7.3 MB), an operator's inputs (2 MB, step 3), and three lookups over runs blocks (the blobs'
names, the asks against their names, a trace's open runs: 180 KB). The replicas test bounds the ranged uses' bytes.

## L1 reads none of its inputs on the host, 2026-12-01

The contract pinned every operator's input heads and want on the host to build their bistates
(`"an operator's inputs"`), and L1 read only counts from them: whether a port moved, its rows gone and added,
the want's. An operator now declares whether its delta reads states on the host (`DeltaOp::READS_STATES`, true
for the contract's test operators). L1's is false: nothing of its inputs is pinned, and its rooms come from the
host's record of the layers between each port's heads (`Trace::changed_between`, `In::changed`,
`In::want_changed`): a bound, a row gone and added again counted twice; none gone from the empty state. Its
partitions are counted by the parts block's count word, read at the host point that already reads the rooms and
the cache's `held` word. On the M5's Metal the replicas boot run moves 7.5 MB, 7.3 MB of it the test's own
`read`; `"an operator's inputs"` is no longer an allowed move.

## Tests

- `rerail_gpu::device::memory_kind_tests`: a CUDA or HIP device's kind by its attributes (the GB10, the V100 on
  Linux, NVIDIA's cards and HIP on Windows); each backend this machine has reports its kind and budget (the CPU's,
  Metal's on the M5: unified, its recommended working set; OpenCL's).
- `region::tests::a_host_read_needs_the_used_bytes_alone_and_a_write_the_whole_copy`.
- `region::tests::a_range_comes_back_alone_and_a_freeze_keeps_the_device_copy`: a range moves alone, the rest stays
  behind, a read in place of stale bytes panics, a freeze carries the copy with nothing moved, the first download
  stamps the frozen header.
- `op_tests::a_block_a_device_wrote_stays_there_until_a_host_use_names_it`: nothing comes back at a launch's end; a
  range read moves 8 bytes; the freeze moves nothing (A4) and keeps the copy; the next device read uploads nothing; a
  host launch brings the block once.
- `op_tests::a_device_domains_copies_stay_within_its_budget`: the copy reached longest ago goes, an owner's version
  brought to the host first; with every copy kept, the placement fails naming the budget.
- `delta_device::tests::the_boot_run_on_replicas_moves_only_what_the_host_reads` (every move a host use's, named;
  mixed runs too), `the_boot_run_on_replicas_within_a_small_budget_is_the_cpus`,
  `the_boot_run_in_the_devices_memory_is_the_cpus`, `the_boot_run_three_ways_measured` and
  `a_result_word_a_device_wrote_comes_back_alone` (a square's count and last value, 8 bytes each, from a Metal copy):
  on Metal.

A4's (Relax, the twins; `delta_device`'s on the M5's Metal, and the CPU device's two under cargo):

- `op_tests::references_are_to_frozen_blocks_and_reading_one_pins_what_it_refers_to`: `Directory::refer` writes no
  table; `Runner::refer` writes it in `refs`' header phase; a 31st reference is refused.
- `delta_device::tests::every_ukl_version_checks_against_its_twin` (the header phases byte-equal on the twin and the
  UKL: `consolidate`'s and `merge`'s references, `refs`, the runs begun by `drop_parts`, `k0_pass`, `semi_change`,
  `change_rows`, `replace_rows`, each from its `RUNS` row's shape; intern's symbols block, sealed),
  `a_kernel_follows_references_through_the_device_table`.
- `delta_core::tests::a_reference_table_read_in_place`: a block its writer gave no table has none.
- `drop::tests::past_its_room_the_claims_are_counted_as_needed`,
  `trace::tests::consolidate_refuses_what_is_not_a_set_change`: a runs block's room is its block's (at least what was
  asked), and past it a push is counted.
- `tests::one_k0_pass_launch_reads_every_document`: its header phase begins its eight runs blocks (5 turns).
- `op_tests::a_block_a_device_wrote_stays_there_until_a_host_use_names_it`: the freeze moves nothing.
- The cut-off laws (`contract::tests`, `l1::tests`, L6): an identity run launches nothing for runs it never writes.
- `the_boot_run_on_replicas_moves_only_what_the_host_reads`: 29 moves (A2's 40, its 11 freezes' length words gone).

## Open

- The three ways on a discrete card (the V100: pinned, managed, replicas) are measured on the M5 only, where the
  device's memory is the host's: the managed path's and the replicas' code ran there, CUDA's and HIP's attributes and
  budget query did not run on a card.
- A pin of a whole block (an operator's inputs, a lookup over a runs block) moves the whole copy until the cache's
  kernels claim the bytes they write (above). Lookups, answers and control words read ranges.
- Under Relax the CPU device's kernels wrote other facts than their twins at R1's tree (`order`, `semi_change`; a bus
  error once): the generated CPU Rust was behind its kernels. Regenerated at A4, the CPU device's version check and boot
  run pass under cargo.

## Closed, 2026-12-01

AD-003 is done. A block lives where its writer runs, nothing comes back when a launch or a flush ends, and the host
reads the words it needs, each as a range: counters, lookups, answers and lengths.

**What AD-004 changed here.** "The commit's answer" (B2, and "A host read moves the bytes it reads") is gone with the
commit. A step's answer is now each runs block's counters, `claimed`, `needed` and `changed`: one 8-byte range read
each, which the replicas test allows as "a runs block's counters". Roll-ups are folds by size (AD-004's steps 3 and 4),
not decided at a commit. The record above stays as it was built.

**The rules** (`scripts/check/check_engine_rules.py`, over the new engine's crates at aea36abbf1 and later):
- Every Steer rule has 0 findings: `engine-no-device-readback`, `engine-host-never-sorts`, `engine-no-global-state`,
  `engine-block-layout-fields`, `engine-no-git-processes`, `engine-no-machine-paths`, `engine-no-language-labels`,
  `engine-no-opt-out-marks`, `engine-no-zeroing-on-hand-out`.
- The Log rules name code for a design, not a count to drive to zero: `engine-block-copies-kept` 28,
  `engine-host-computes-over-blocks` 6, `engine-host-hashes` 3. None of their findings came from AD-004.

**The gate** (`cargo nextest run --profile gate --lib --features test-hooks`, on this phase's crates, on the M5):
- blocks, delta_core, delta_twins and delta_exec: 322 tests passed, 2 skipped, in 9.7 s.
- delta_device on Metal, 4 at a time: 19 tests passed, 1 skipped, in 57 s. These include the replicas' moves, the
  boot run three ways, the boot run in the device's memory, the laws, L9 and the pipelines on the device or mixed,
  and every UKL version against its twin.

**Carried forward**, from **Open** above:
- the three ways on a discrete card;
- the whole-block pins an operator's inputs still take where its delta reads states on the host.
