# 0764: A program's stage cut is kept in the store beside its combined program

Status: accepted (2026-12-03).

A run cuts its program's stage layers (decision 0729 rule 4) before it runs: `phases::stage`, again on the program each
layer leaves, until one stages nothing. Each call splits the whole program (`FileLocal`), stages it, and builds the
program it leaves. On the 317-program step pack's one-file edit, the combined program came from the store
(decision 0094 §6), but the cut ran every time: two calls, about 0.3 s of the main thread before phase 1, of an edit's
1.8 s.

The cut is a function of the combined program, of the phases' reader keys bound for it (`phases::reader_keys`, read
from the phase programs' declared exports), and of the switches that change it (`RERAIL_STAGE`,
`RERAIL_PUSH_EQUAL_COLUMNS`). `phases::cut` keeps it under those: the combined program's texts digest (its key in
`combined`), the reader keys' digest and the switches.

- The program the cut leaves is an entry of `combined`'s kind (`record_version_rows`), with two relations beside it:
  `rr_stage_cut_layer` (each layer's place, name, whether it has a program, exports, exports read whole, relations
  shared) and `rr_stage_cut_probe` (each layer's probes).
- Each layer's program is an entry of its own, under the cut's key and the layer's place.
- The run names every entry it reads or writes (`combined::read_before_the_run`), as it names its combined program, so
  collection keeps them while it keeps the run.
- On a hit the layers are bound as `stage` binds them (`bind_staged`), and the profile records one decision, "the
  program's stages", in place of the staging decisions a cut records.

Only a run's own program is kept so: not inside a phase, under another stage, phase 0, or a constants run. A cut with
an entry missing or a layer lost is cut again.

`tests::a_second_run_reads_its_stage_cut_from_the_store`: a second run reads its one layer back, and both runs' outputs
are a fresh store's.

## Measured

The step pack's edit (a function appended to one of 300 files), x86 bench host, unprofiled: 1.80 s wall and 3.75 s
CPU before, 1.52–1.57 s and 3.44 s after. No split of the cut's programs is made later in the run.
