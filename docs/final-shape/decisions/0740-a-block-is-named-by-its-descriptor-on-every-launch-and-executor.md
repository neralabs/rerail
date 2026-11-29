# 0740: A block is named by its descriptor, the same on every launch and every executor

Status: being built (2026-11-29). Steps 1 and 2 built. Asked by the user: "It should be impossible for a pointer to get
into a device", then "most GPUs can only use a small number of blocks (31 or so), but we need a way to address them
that is stable across launches and GPUs, so blocks will need to map to descriptors. Go ahead and build it". Answers
0260 §4's open question (the block table's form on a device). Follows 0737 (references, not addresses, in a program's
records), 0487 (one ledger owns a block's memory).

## The problem

The same block can be mapped on the CPU and on one or more GPUs, each at its own address. An address written into a
block or a record is right for one of them at most. 0260 §4 already says a block never stores an address. Several do:
a view directory's homes (a host and a device address each), a placed directory, the atoms directory, the axis
solve's record, documents' offsets ("addresses apart"), the preprocessor's arena table. 0737 took addresses out of the
join program's own records, but numbered buffers per program, so a block that lives across programs could not use
its numbers.

A GPU binds a few buffers per launch (about 31). So a launch binds one table, and reaches every block through it.

## The shape

1. **A descriptor for every block.** Every block and pooled lease already registers a ledger (0487). The ledger takes a
   dense descriptor when it is made (`descriptor::take`) and gives it back when its memory goes, after the last GPU
   use (`Ledger::let_go`'s release, R5): a descriptor is never reused while queued work reads it. The binary's own
   memory a device wraps (`wrap_static`: the codes' directory) gets a fixed descriptor, once (`descriptor::fixed`).
2. **A reference is (descriptor, offset from the block's base)**, 32 bits each (`descriptor::refer`). It is the same on
   every launch and every executor, so a block may store one.
3. **The host's table.** Word `d` is descriptor `d`'s block's host address, written when the ledger is made
   (`descriptor::host_table`, reserved once, `MAX` = 2^24 descriptors).
4. **Each launch's table** (the join program's, 0737's `Binds`) is indexed by descriptor: word `d` is the base of
   descriptor `d`'s block as this launch reaches it (its wrap's address less the wrap's offset in the block). It holds
   words for the blocks the launch binds alone, one wrap a block (its longest), which the launch makes resident. The
   rest of the table is a lease's bytes no launch reads, never zeroed.
5. **Why a table per launch, not one per device.** A block can have several device wraps at once, at different
   addresses (room growth, 0603, 0735). A device-wide word would move under a program in flight to a wrap that program
   never made resident. A launch's own word moves only when its own program is parked (`Binds::rewrap`).

## Steps

| # | Step | State |
|---|---|---|
| 1 | Descriptors on the ledger; the host's table | built |
| 2 | The join program's references are (descriptor, offset); its table by descriptor | built |
| 3 | A view directory's rows name their homes by descriptor; nothing else is stored for a home; the reads take the table | |
| 4 | Placed directories, the atoms directory, the axis solve's record hold references | |
| 5 | Documents name their homes by descriptor, not addresses apart; the preprocessor's kernels take a table | |
| 6 | Offsets within blocks narrowed to 32 bits | |
| 7 | A pre-commit check refuses an address written where a device reads it | |

## Measured

The join capture counts the addresses a program's encoding wrote into memory a launch reads without naming them
(`a_launch_captured_names_its_shapes_and_regions`, on the CPU device): 89 at 0737, 43 after step 2. It is 0 when the
steps are done. (That test, and `an_index_past_a_full_directory_goes_in_a_block_beside`, fail on the CPU device at
0737 already.)
