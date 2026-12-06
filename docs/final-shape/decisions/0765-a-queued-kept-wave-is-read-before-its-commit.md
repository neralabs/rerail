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

## The hang's cause, and three more races (2026-12-04)

The hang above came back once in four to five runs when four runs of the 50-file data layer ran at once. A sample of
one caught it: a phase thread in `settle` for a kept frame (`constants::fold`), and every writer idle. Four races, each
fixed where it lies:

- **A job joins its wave in the lock its keys are queued in** (`Writer::queue`). It was queued apart from them: a read's
  `settle` between the two sealed the wave without the job (nothing sent), the job joined the wave after, and the read
  waited for a key no seal would write. That was the hang.
- **`settle` seals again** what joined an open wave after its seals: it waits until the key is written or is in a wave
  still open, and seals that one too. A push into an open wave wakes it.
- **A kept wave is readable before its keys are queued.** `Gather::reserve`, in `take_gathers` under the writer's lock,
  registers a kept gather's pending waves. Registered as it closed, after, a read between the two found the space's
  write queued and no wave to read, and waited for the commit (`settle`, a strict run's violation).
- **A wave is let go of once its space is queued no more** (`ContentStore::when_written`, run by `finish`), not in its
  job after its commit: a read between that and the job's finish found the same. A job's handle of the store has no
  writer (`sibling`); the writer's thread names its own (`OWN_WRITER`).
- **A kept write's replaced files are removed once the store has committed them** (`connection::after_commit`). In the
  writer's batch a job's transaction is a savepoint: removed as it was released, before the batch's commit, a reader of
  the store's last commit, which still named them, found them gone ("corrupt content store: a space's kept facts: …
  No such file or directory").

Measured, four runs at once, `RERAIL_SQL_STRICT`: the build before, 2 of 32 runs hung (one in 16 of another 16).
After: 24 runs, none hung or refused, each 48 rows. Tests: `what_a_job_lets_go_of_runs_once_its_key_is_queued_no_more`,
`what_a_batch_leaves_for_its_commit_runs_once_it_has_committed`; the store's `kept` and `write_back` tests, 38 pass.

## Two more reads and writes inside the waves (2026-12-04)

Found by the same stress, `RERAIL_SQL_STRICT`, four runs at once:

- **A reader whose files a merge of this process's writer replaced** between its rows and their mapping (the cone of
  requests' `Bound::of`, a run's waves) read the space's rows from the store, opening the thread's connection
  (`PRAGMA page_count`). The process's rows already name the replacements: its writer updates them as its job ends,
  before the batch commits and `after_commit` removes the files. `open_kept` asks them again (`kept_row`) and maps
  those; the store is read only for a writer this process does not follow. Test:
  `rows_this_processs_merge_replaced_open_by_the_rows_it_holds` (the store's chain rows deleted behind the process).
- **A store handle with a writer, dropped while atoms were pending**, wrote them itself: its `Drop` asked whether any
  were pending twice, and another thread's, pending an instant after the first, sent it down the branch of a handle
  with no writer. Dropped last by a kept gather's job, the choices' handle (`choices::Durable`) wrote in another run's
  waves; dropped by the constants' fold on a phase's preparing thread, outside them, not the writer's. A handle with a
  writer now queues what is pending and leaves the rest to the writer's next batch or the next open (decision 0049
  §4.3: nothing durable names them meanwhile).

- **A run that gave its atoms' lease back mid-run took it again inside its waves.** A run keeps the lease to its end
  unless another holder waits for it (`committed`: `runs == 0 || wanted()`); then it yields at its next commit. Its
  next string new to it, inside the waves, took the lease again (`Atoms::acquire`), which reads where the store's ids
  end: SQL in a wave. Seen once, the cone of requests interning a kept plan's strings, with a waiter on the lease at
  that moment (its `-atoms.want` was made then); any second process on the store meets it by design. Such a run now
  gives out provisional ids inside its waves (`Atoms::yielded_in_waves`, part of `provisional`), as a lease-free run
  does (decision 0160): its misses are final there, and its ids are checked against the store's end as they are
  written (`write_pending`), forking where another process stored meanwhile (decision 0170). Test:
  `a_run_whose_lease_another_process_took_makes_atoms_in_its_waves_without_sql`.

Measured: 2 of 4 runs refused before; after, 32 runs, none refused, each 48 rows. The waiter in the run that took the
lease inside its waves was the process's own child: the CPU device's open probed for a C++ compiler (`c++`, by
`posix_spawnp`) while the run held the lease, and the child inherited the lease's `flock` on `-atoms.lock`, so the
lease seemed held by another while it ran. The CPU device now compiles no C++ at run time (its kernels are the vector
path's, decision 0567, and the AOT Rust; `compile_from_source` is the tests' and the AOT build's), so it spawns
nothing. With the yield handled as well, a waiter of any kind no longer sends a run to SQL.

