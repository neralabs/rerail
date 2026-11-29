# 0740: A block is named by its descriptor, the same on every launch and every executor

Status: being built (2026-11-29). Steps 1 to 3 built. Asked by the user: "It should be impossible for a pointer to get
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

6. **On the CPU device the launch's table is the host's** (`descriptor::host_table`, wrapped in place once): it
   reaches every block at its host address, so every live word is right, and a view's homes resolve whether or not
   the launch binds their blocks. No per-launch words are written there.
7. **A view directory's home is a reference** (`ViewHome { r }`, 8 bytes), nothing else. The reads written once take
   the launch's table (`view_home(T, d, h, at)`, and `view_tape`, `view_source`, `view_lines_base`, `view_codes`); the
   join program passes `JB`, the axis kernels bind a table and their record's directory is a reference, the Rust join
   program resolves through `BASES`, and the host's reads through the host's table. A home no block holds (a tape's
   own vector, a cache of the host's words) gets a ledger of its own (`Tracked<()>`) for the reads layer's life. The
   codes' directory's home is its fixed descriptor (`descriptor::fixed`, one per base).

## Steps

| # | Step | State |
|---|---|---|
| 1 | Descriptors on the ledger; the host's table | built |
| 2 | The join program's references are (descriptor, offset); its table by descriptor | built |
| 3 | A view directory's homes are references; the reads take the table; the axis solve's record holds one | built |
| 4 | Placed directories and the atoms directory hold references | |
| 5 | Documents name their homes by descriptor, not addresses apart; the preprocessor's kernels take a table | |
| 6 | Offsets within blocks narrowed to 32 bits | |
| 7 | A pre-commit check refuses an address written where a device reads it | |

## Measured

The join capture counts the addresses a program's encoding wrote into memory a launch reads without naming them
(`a_launch_captured_names_its_shapes_and_regions`, on the CPU device): 89 at 0737, 43 after step 2, 159 after step 3,
which the capture now lists by region (`unbound_in`): every one lies in two of the program's 16 KB holds, past
the records written there (a lease's bytes from before, not zeroed), none in a directory. It is 0 when the steps are
done and the capture reads a hold's written bytes alone. (That test, and `an_index_past_a_full_directory_goes_in_a_block_beside`, fail on the CPU device at
0737 already.)

`all` on m3, the CPU device (`wvh`), findings 15,028 before and after step 3: 631 G at step 2 (load about 26), 642 G
after (load about 13).
