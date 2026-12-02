# 0740: A block is named by its descriptor, the same on every launch and every executor

Status: built (2026-11-29). Steps 1 to 7 built; its per-launch tables of bases since replaced by bound blocks (0749).
Asked by the user: "It should be impossible for a pointer to get into a device", then "most GPUs can only use a small number of blocks (31 or so), but we need a way to address them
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
8. **A placed directory is one form** (`places::PlacedDir`): the view's directory and the spans' block as references
   (the directory's found at its host address, `ViewInPlace::dir_ref`), the same bytes on the host, the CPU device
   and Metal. The host's copy of it went, and with it the second set of addresses; the host's form keeps its bytes in
   memory of its own with a ledger (`Tracked<Box<PlacedDir>>`), so a launch's table names it. The kernels'
   `vread_dir`, the Rust join program's `vrow` and `ix_keys_view_lanes` resolve both through the table. The kernels
   resolve them in `vread_dir`, which the back end keeps as one function, not in `vread`, which `join_run` inlines at
   about a dozen sites: resolved there, the M3 hung its GPU in the text tests (`parity_row_texts`, 1 to 2 hangs a run
   of device-metal's tests in 6 runs, none in 2 of HEAD's), though no launch of theirs reads a placed relation, the kernel's
   shape alone (as in 0540's and 0613's M3 failures). Moved, none in 5 runs.
9. **An atoms directory names its runs by reference** (`DirEntry { first, end, run }`, 16 bytes): `run` is the
   reference of the run's block's root (`AtomsRoot`), whose spans reach its ends, table and strings within its
   block. A CLIF read reads one block from its base, so the reads split: the directory's (`atoms_run`,
   `atoms_runs`, `atoms_run_at`, `atoms_run_ids`, appended so no read's number moves) give a run's reference, which
   the caller resolves through its table; the run's (`atoms_len`, `atoms_at`, `atoms_find`, which takes the run's
   ids) read at its root. The kernels (`atom_str`, `atom_of_text`, `sym_text`), the Rust join program (`BASES`) and
   the host (`str_in`, `find_in`, through the host's table) read the same directory: `AtomsDir::new` takes no
   address space, and the device's (`DevAtoms`) is the host's form. A job that reaches the directory uses its runs'
   blocks too (`DevAtoms::reach`): a reference resolves through the launch's table, which writes words for what its
   jobs use, and the runs' blocks only made resident in the open pass had none. A run's string is read by value
   (`atom_str` returns its bytes and length), not through a pointer to the caller's length.
   The join capture names a run's block by its descriptor, as a view's home; its relative and host relocations went.
10. **A document's view names its tape and its source by reference** (`DocView::place`, `source_place`: `at`/`at_high`
   and `source`/`source_high`, each a descriptor and the offset from its block's base), where they lie
   (`Slab::place`, the innermost ledger: a tape's home may be a block of its own inside a slab). A batch's kernels
   bind its table of bases as `chunk` (`DocTable::chunk`, `slabs::bases_of`: a word for each descriptor its views
   name, the block's device base) and make every slab it reads resident (`DocTable::reads`); `tape_doc` and
   `tape_source` resolve through it. The offsets of a batch's other slabs from its first ("addresses apart",
   `DocView::offset`, `source_offset`) went. A batch on a device without addresses is refused whatever its slabs, as
   a table of bases needs them. The label kernels resolve a document once where a loop reads it at every node
   (`phase_parents`), so the parents keep their instructions a node (`the_label_passes_parents_take_no_more_instructions`).
   The checked-in Rust of the label passes (`rerail-ukl-rust`'s 8 lanes, `rerail-ukl-aot`'s 32) is regenerated;
   `ukl_aot::label::Batch` numbers its documents as descriptors, from 1, its table their bytes.
11. **The preprocessor's kernels take the table too** (`pp_eval::Unit::data`: `slabs::bases_of` over its units'
   documents, sources included); `pf_doc` and `pf_src` resolve a file's tape and source through it, where
   `data[pf_src(f) + s]` read a source at its offset from the bound slab. A batch's units (`Unit::batch`) share one
   table; nothing is rebased (`Unit::from_slab`, `rebased` went).
12. **A 16z cache is a run's working memory, named per batch** (the user, 2026-11-29: "this cache's lifecycle should
   be short; on a GPU, it should come out of a block that is dropped once it's not needed any more"). It is not
   named by descriptor in a document's view: a batch's views give its cache's offset from each tape, written for that
   batch's launches alone (the residency's `DocTable::views`; the join side's directory rows, in the batch's block,
   which no other batch's launch reads). Its memory:
   - **The residency's** (`slabs::zcache_for`) and every batch's table of bases (`slabs::bases_of`, the
     preprocessor's too) are leases of the pool, each with its own ledger, so a launch that binds or makes one
     resident holds it, and it goes back to the pool once its batch is dropped and that work is done (0487). They
     were fresh device buffers with no ledger: made resident (`use_resource`, which holds nothing), a batch
     dropped under queued work freed what a kernel still read and wrote.
   - **The join side's** (`device_chunk::batch_cache`) was a lease already. Its bytes are now its run's
     (`ZCache::let_go`): a batch a session holds for its next run (0616) lets them go as its run ends
     (`Batch::let_go_of_caches`, the batch's and each document's own, and the ledger its home was given), and a
     read that needs them has them again, empty (`ZCache::at`, a load and a branch at each block a read finds).
     Held, the batch kept up to 48 MB of the device's memory between runs, and a renewed document read through it
     beside the new batch's own: the renewed batch now takes the held one's cache (`a_held_sessions_batch_keeps_no_cache_between_runs`,
     `a_cache_let_go_is_had_again_at_its_next_read`).
13. **An offset within a block is 32 bits**, as a reference's is (§2). A view directory's `at`, `rows`, `homes`,
   `keys`, `pages` and `order`, a row's `entry`, `tape`, `lines` and `source`, the kind table's `kinds`, `vstart` and
   `segs` and its segments' `at` (`KindTable`, `KindSeg`), and a placed directory's `at` (`PlacedDir`) are `u32`: a row
   304 bytes (320 before), a directory 184 (208), a placed directory 24 (32). The reads' generator writes the C records
   and loads the directory's offsets as 32-bit words (`dir_offset`); `<ukl/reads/view.h>` and `relation.h` are
   written again from it. An offset past 32 bits is refused where its writer can refuse (the reads layer's row,
   `views.refused.offset_past_4g`; the layered directory, counted the same; the kind table and a placed directory,
   `None`). A batch's own directory is its block's first writing, made with the block, so it lies in its first pages
   (`made::directory` asserts it).
14. **A rule of the engine's own refuses an address written where a device reads it**
   (`docs/rule-syntax/packs/engine/engine-device-addresses.rerail`, the user, 2026-11-30: "built as rerail rules"),
   run before each commit that changes the engine's Rust (`scripts/check/check_device_addresses.py`, the engine's
   `run-policies` on the CPU). It finds an address (a buffer's `device_address`, or a pointer made a 64-bit word:
   `contents`, `as_ptr`, `base_ptr`, `ptr::from_ref`, …) that reaches a field's assignment, a struct literal's field
   (its shorthand too) or a raw write, by itself or through a local of the same function, and that is not made a
   reference (`refer`), found (`of_address`, `find`), compared or tested on the way. Test code is left alone, and so
   is the vector executor's own machine state (`ukl_vec`'s `exec.rs` and `run.rs`: a fiber's frames and arguments,
   read as registers and stacks are). What is left is marked on the line before its statement,
   `// address (0740): <why>`; the marks only go, as 0353's do. At this step 12, each read by no device as an
   address: the join program's stage set (`metal_join.rs`) and the directories of `ViewsInPlace` and `Over`/`PlacedRel`
   (`device_chunk.rs`, `places.rs`), which `Binds::refer_words` makes references before any launch; the host's
   directories (`HostDir`, a placed directory read on the host); the table of bases itself (`ukl_aot`'s `Batch`); a
   capture's note of a buffer's range (`join_capture.rs`); and a slab home's base (`placed::home_of`), which only
   measures a cache's offset. The next step for the first group is that the encoder writes the reference itself.

## Steps

| # | Step | State |
|---|---|---|
| 1 | Descriptors on the ledger; the host's table | built |
| 2 | The join program's references are (descriptor, offset); its table by descriptor | built |
| 3 | A view directory's homes are references; the reads take the table; the axis solve's record holds one | built |
| 4 | Placed directories and the atoms directory hold references | built |
| 5 | Documents name their homes by descriptor, not addresses apart; the preprocessor's kernels take a table | built (the 16z cache is named per batch, §12) |
| 6 | Offsets within blocks narrowed to 32 bits | built (§13) |
| 7 | A pre-commit check refuses an address written where a device reads it | built (§14) |

## Measured

The join capture counts the addresses a program's encoding wrote into memory a launch reads without naming them
(`a_launch_captured_names_its_shapes_and_regions`, on the CPU device): 89 at 0737, 43 after step 2, 159 after step 3,
which the capture now lists by region (`unbound_in`): every one lies in two of the program's 16 KB holds, past
the records written there (a lease's bytes from before, not zeroed), none in a directory. It is 0 when the steps are
done and the capture reads a hold's written bytes alone. (That test, and `an_index_past_a_full_directory_goes_in_a_block_beside`, fail on the CPU device at
0737 already.) After step 4 it is 0, and both passed on the CPU device: device-metal's tests 163 of 164 there and on
the M3's Metal, the one failing (`cross_file_filters_keep_independent_node_positions_out_of_local_products`) failing
at HEAD too.

The M1 Max (G13) refuses `join_run` before step 4 and after (0672: loop exits past 255, the highest 333 before, 335
after): this branch lacks the merge of its stage walks into one (2cae46efc8), which brought it to 195.

`all` on the M3 Max, the CPU device (`wvh`), findings 15,028 before and after step 3: 631 G at step 2 (load about 26), 642 G
after (load about 13).

After step 5's documents and preprocessor (M3 Max, Metal): device-metal's tests 163 of 164 (the same one failing),
the residency's slab tests and the tape conformance tests pass, `rerail-ukl-aot`'s 15, and the preprocessor's 50 on
the CPU device inside their 1 s each (the first run after the kernels' change pays the CPU device's build of them,
about 5.7 s a process, once).

After the merge of the G13's `join_run` (a2cb01918a), on the CPU device, `a_launch_captured_names_its_shapes_and_regions`
(unbound words again) and `an_index_past_a_full_directory_goes_in_a_block_beside` failed, as at 088d6999c0 (step 6,
checked on that tree): the line above that both pass was stale from step 6 on.

- The capture's unbound words were a pooled lease's bytes past what this program wrote (a lease is not zeroed since
  818ff222ab): its parameter block of 2,432 bytes in a lease of 16 KB, the words at 2,760 to 16,200 an earlier
  program's. A pooled lease now knows the bytes it was asked for (`Held::asked`), and the capture keeps a hold and
  the top that far, whole (the system's written pages are whole pages: a lease beginning inside a page another holds
  was not found there); the unbound words are looked for in the program's own buffers alone, not a lease a job
  reaches (another's, written as far as its owner wrote it). The test passes again; a region the launch never
  touched has nothing to compare, so it holds every region equal and some compared.
- The index test: the CPU device built the index of `[0, 3]` over `[0, 2]`'s key. Its parameters held `[0, 3]` when
  their references were written, and `[0, 2]` when the program ran. The encoder found its parameters' addresses by
  value (0737): any word equal to an address its job reached was made a reference. The key's columns 0 and 3, as one
  word, are `3 << 32`, the host address the test's relation's block lay at on the M3, so that word was made the
  block's reference (descriptor 2, offset 0), which reads as columns 0 and 2. It failed at 0737 already. A job now
  names the words of its parameters that hold an address (`Job::p_refs`, its record's `Ref` fields in the join
  program: an index's view directory, a copy's offset and view, a sum's, a gate's and a round's words), and a
  stage's are its `v_dir`, `v_set` and `n_dir`; only those are made references. Over the tests that failed and
  those of the texts and rooms, the typed words are the very words the search by value found. Device-metal 164 of
  165 on the M3's CPU device and on its Metal.

On the M1 Max no kernel is refused any more (the G13's 255), but 53 of device-metal's tests refused in the scans'
check ("record 0's word at 0 holds 0x15…, in no buffer the program binds"): a reservation for the device alone (a
sort's rooms, its histogram among them) is a sparse buffer of private storage there, with no host address, which
`Binds::new` skipped. On the M3 its device address is the host's, and the ledger found the block at it. Each is now
bound by its reservation's own descriptor (`DeviceOnly`): device-metal 164 of 165 on the M1 Max, the one failing
everywhere.

Step 7's rule over the whole tree's `native/` runs in about 25 s on the M3 Max's CPU
device, with three join programs' batches left undone and run on the CPU instead ("a join program left undone
(decision 0603): its last phase 0 of 1 items"); on its Metal it stops past the launch budget (0601, a stratum past one
launch). The first was a fault of the join program, the second of how a stratum's rules were encoded.

- The programs left undone were a stage's node texts (`text_made`, the G13's 2d7de0c4d2) past the text arena's room:
  its phase parked, the host mapped the arena further, and the phase's texts ran again (`phase_texts`), but only a row
  text's items were among them. A stage's had none to run, so its next dispatch had no groups and the program ended
  there (one file reproduces it, `kotlin_aot`'s tier2.rs). A phase's texts run again are now its items that write
  texts (`writes_texts`): a row text's, and the scatter of a stage whose binds make a node's text (`makes_texts`),
  each group its count needs. The kernel and its Rust twin alike; their digests updated.
  `a_stages_node_texts_past_the_arena_run_again_in_one_program` holds it (it failed so before). Over the tree on the
  CPU device: none left undone, 21.8 s.
- On Metal one stratum over the whole tree was two programs (2 rules, 2,989 rows, no naming program, rerun,
  relaunch or remap), past the one-launch check, and no crate's files alone reproduced it. Its rules were split by a
  guess: `encode_runs_bounded` took a stratum's rules while their tables' expected bytes (`Plan::expected`, from the
  planner's estimates) stayed under one submission's share (64 MB of a 512 MB budget), and `run_here` ran the rest as
  a second group, a second program. That bound was for tables the host sized. A stratum's tables now lie in its
  program's arena (`Batch::table`), whose pages are mapped as its claims reach them, so the guess reserved nothing and
  only split the stratum. Every rule of a stratum is now encoded into its one program. `run_here` runs one group,
  retried once after a capacity refusal, and the wave's branch for a partial encoding is gone, since one no longer
  happens. The bound still decides only whether a component's units share the wave.
  `a_stratums_rules_priced_past_a_submission_stay_one_program` holds it (three rules priced at 100 M rows a stage; it
  failed so before). Over the tree on the M1 Max's Metal: 792 strata, none past the one-launch check, no finding.
