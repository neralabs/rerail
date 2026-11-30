# 0744: A kept output is put when its last reader ends, and the frame takes the outputs as the run wrote them

Status: decided (2026-11-29), by the user: "shorten the serial tail after the cross run: the kept part's changes, put
as each kept stratum ends; overlap the kept plans with the writer". Built.

## What was there

The tail from the cross run's end to the report took 1.84 s on a DGX Spark (the data layer's rules over the
corpus, `occ.sh`: wall 20.42 s):

1. **A relation the run keeps and also writes out was put only after the run.** At a relation's last reader the
   cross block hands it off (`retain::Handed::of`), and its kept put is queued while the run goes on. A relation held
   to the end (wanted, or an output) was not handed off: `write_kept` put it whole after the cross run, 0.5 s of puts.
2. **The "kept plans" gap was not the plans.** The plans take 2 ms. The 0.37 s between them and the observations was
   `reuse::record`: it read the outputs back from `out` (`outputs_of`, 0.27 s) to store the run's image in its frame
   (`frame::put`, 0.09 s), bytes the run had just written.

## The decision

1. **A relation held to the end is handed off at its last reader too** (`put_early`): its kept put is queued then,
   and it stays in the run for the outputs. `write_kept` puts none of the handed relations whole again.
2. **The run's outputs, as written, are moved to the frame** (`Report::outputs_image`), only where the outermost run
   names one (`reuse::Naming`). `reuse::record` reads `out` back only where the run wrote none (nested or
   capturing). A frame borrows its image (`Frame::image`, a `Cow`) where its caller holds it: the run's capture, the
   constants' rows. Phase 1's frame is moved its image. The record no longer copies the outputs (`to_vec`), nor do the
   constants' and phase 1's puts (`clone`).

## Measured

On the DGX Spark, the cross run's end to the report: 1.84 s before, 0.71 s after. The kept plans to the
observations: 0.37 s before, 0.13 s after. The wall is within its noise (19.7–22.3 s).

## Tests

Library tests of rr-root, tests-corpus, tests-rr and tests-logic: 856 of 856 pass.

## What was not changed, and why

- **Splitting `flow0`'s launches across cores.** `flow0`/`flowd` derives 2.17 M rows in 0.73 s of CPU on the cross
  run's thread, in launches of fewer than `INLINE_POOL_GROUPS` (4096) groups, which run inline. Offering them to the
  pool from 32 groups (`cores_map` gives them only to idle threads): wall 19.13 s against 19.20 s and 20.04 s at
  4096, the cross run's CPU 26.1 s against 21.1 s. One of the two runs at 32 hung until its 600 s cap. The threshold
  stays at 4096.
- **`rf_method`** (0.97 s) is off the cross run's critical chain: `rf_super_method` → `rf_target` → `reach_edges` →
  `flow0`. It runs beside it.
- **The WAL checkpoint as the writer ends** (about 0.3 s after the report) is a durability choice, the user's.
