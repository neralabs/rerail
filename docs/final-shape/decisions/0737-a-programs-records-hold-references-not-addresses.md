# 0737: A program's records hold references, not addresses

Status: built (2026-11-29). Asked by the user: "pointers should never be stored on the device, only offsets", then
"please build and test 3". Follows 0603 and 0648 (one program per component, room growth), 0735 (its rebind fix) and
0310 (the reads written once).

## The problem

The join program's records (its jobs, stages, copies, sums, scans, sorts and size ops) held the addresses of the
buffers they read and wrote, written by the host into the records as 64-bit pointers. When a buffer was wrapped again
(room growth, a text arena grown, a block re-placed) every record that named it had to be found and rewritten
(`rebase`, `retext`, `readdress`, `rebind`), and a record missed was a read of freed memory: 0735's lost rows were one.

## The shape

1. A record's field that names memory is a *reference*: `slot << 32 | offset`, in 64 bits; 0 is none.
2. The program has one *base table*, a buffer bound as its tenth argument: one word per buffer the program reaches
   (by slot), word 0 is 0. It is the only place an address is stored, and the host writes it (`Binds`).
3. Wrapping a buffer again rewrites its one word (`Binds::rewrap`); no record changes.
4. An offset past 32 bits is refused (`BackendCapacity`: the stratum runs on the CPU).
5. The UKL resolves a reference with `ref_p(JB, r)` (`REF(T, r)`); Metal has no integer-to-pointer cast, so the table
   is an array of `struct Base { JSPACE uint8_t* p; }`. A job's references are resolved once at its start
   (`jr_*` in `prog_item`).
6. The Rust join program (`ukl_rust::join_program`) mirrors it: `Ref<T>` over a `u64`, resolved through the thread's
   table (`BASES`, set by `join_run_timed` from argument 9); `JobAt` is the stored job, `JobAt::job` the resolved one.
7. The host builds the references in `finish`: it gathers every address the records name, binds the buffers that hold
   them (the program's uses, its resident buffers, its own, the folds', dedups', relocs' and the text arena's; on the
   CPU device the host-read view directories through `ledger::placed_at`), and rewrites each record in place.
   A name in no bound buffer panics: it would be a read outside the program's memory.

## Not changed

- Pointers inside blocks: a placed directory's, a view directory's, the axis kernels' own records. They are the
  blocks' layout, not the program's records.
- References are 64 bits. Offsets fit 32 (item 4), so a 32-bit offset with the slot elsewhere is possible later.

## Measured

`all` on m3, the CPU device (`wvh`), findings 15,028 before and after:

| | instructions |
|---|---|
| before (0735) | 626–627 G |
| references | 636–641 G |

About +10–14 G (2%): on the CPU each `Ref` resolution reads the thread-local table (`tlv_get_addr` on macOS) where a
stored pointer was a plain load. The device tests (device_metal, found/named × rooms default/64) pass but for
`file_local::cross_file_filters_keep_independent_node_positions_out_of_local_products`, red before; once in about 21
runs `parity_random_mixed` gave a duplicate text row (device 414, CPU 413), never alone, not yet found.
