# 0765. A queued kept wave is read before its commit

Numbered 0764 where it was written.

Status: built (2026-12-03), by the user's ask ("okay, but we want efficiency so please do option 1"): a read of a kept
space that a queued wave writes reads that wave, never waits for the writer. Follows decision 0102 §2 ("reads see
writes") and keeps decision 0104's rule that a run reads no SQL inside its waves.

## Intro

A run's kept facts are gathered by space (`KeptGather`) and written behind the run: each space's rows are staged in a
file of their own as the gather closes (`KeptStage`), and the wave's commit links the files into the space's chain
(`KeptWrite`). Decision 0102 §2 says a read of a key a queued job writes gets the value the job left in memory. Kept
facts had no such value. A read of a space with a wave queued (`kept_row`, through `Bound::of` and `kept_space`)
sealed the wave and waited for the writer to commit it (`settle`).

With the phases' programs prepared ahead (decision 0738), nested runs on several threads read and write the same
spaces at once. The cone of requests, for one, is written by every nested run and read by the others. On the 50-file
data layer that was about 90 waits a run, 1.9 s of threads' time in a loaded run: 0.88 s on the phases' threads,
0.74 s on the preparations ahead. `RERAIL_SQL_STRICT` refused one run in four, as a read of a queued write inside
the waves.

## The change

- **The stage job runs on the cores.** It is no longer a wave of its own on the writer's lane, so a reader does not
  wait behind the writer's earlier commits. It runs as soon as a core takes it, or else when its wave's commit or a
  reader of its files needs it, whichever comes first (`StageTask`). A stage job that panics fails its commit and
  leaves its readers to wait for that commit, so nothing waits for ever.
- **A queued wave is registered for its readers.** As a gather closes, each of its spaces registers a `PendingWave`
  for the process's shared object, in the order the gathers close. The stage job gives the wave its files:
  - the staged file of the rows its commit links;
  - a file naming gone the keys its commit writes some other way: a Reads retag, a gone entry, a documents' table,
    rows a forked process maps at its commit.

  That file is never linked into the chain. It is swept like a staged file, once no run stages in the space. A wave
  whose commit does what no file shows (a holder put, which drops its partition's other entries) is not readable
  ahead; its readers wait as before.
- **A read binds the queued waves.** `kept_row` returns the committed chain's rows, then each queued wave's files in
  the order the waves closed (`pending_row`). If a run's gather still holds the space, it is first closed into the
  run's wave, unsealed (`queued_for_read`), as a full gather is. The read falls back to waiting (`settle`) only where
  a queued job is not a gather's (`queue_kept_as`, a write outside a run's waves), or a wave is not readable ahead.
  The commit removes its waves once the process holds the chain's new rows. A staged file the commit has renamed is
  then read from the commit, as a replaced chain's file is (`open_kept`).
- **`settle` seals every run whose open wave holds the key.** Before, it sealed only the run in the key's slot, the
  last one to queue it. With a gather closed for a read, an earlier run's open wave, often the reader's own, can hold
  the key as well; leaving it unsealed hung the run.
- **Collection reads the committed chain only** (`collect_kept_facts`). It writes the chain again from what it reads.
- **No SQL inside the waves.** A gather takes the store's flush mode from `store_flush`, as the store configures its
  connections, and does not ask SQLite (`flush_of`, `PRAGMA synchronous`).

## Stable results

A run's results do not depend on whether it read a wave before its commit. It reads what the commit will hold. A key
the commit writes in a way no file shows is a miss, and the run makes the entry again; that is a run's ordinary miss.
A kept entry is checked by its digest and its reads where it is bound. What varies with timing is which entries hit
and what the store holds: both did already, with the order of the waves and the runs.

## Measured

The 50-file data layer, cold, fresh stores, a profiling build, `RERAIL_SQL_STRICT`. Each pair ran both engines at
once against the engine before decision 0738's panics (HEAD `d5dd859e63`):

- **Traced, one run:** 136 reads served from queued waves, 7 that waited (jobs not of a gather), 12 settle waits,
  0.19 s in all.
- **Pairs:** the csv the same in 8 pairs, cold, and warm in one run; no strict refusal.
- **Timeline pairs, the whole run** (the load average 30–50):
  - against the build without the stage taken by its readers: 16.32 → 14.67 s, 16.78 → 15.62 s, 17.01 → 15.92 s;
  - as committed: 18.34 → 17.60 s, 15.00 → 14.13 s, 14.42 → 13.85 s.

  Both include decision 0738's preparation ahead with its stages' plan (`planned_ahead`).

One run of the build before the stage could be taken by its commit or a reader hung in a pair. It did not happen
again in 26 runs, so its cause was not seen. The stage taken by whoever needs it, and the panic caught, remove the two
ways a wait on it could last for ever.

Tests: the store's `kept_facts` and `write_back` tests, 34 pass.
