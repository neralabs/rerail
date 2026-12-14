# AD-017: A document's key is numbered by the store

**Status:** decided, 2026-12-02. Amends 0052 §3 (document keys) and 0729 step 5 ("keep probing, sorted") for a corpus
run's documents. The user, on the dead-code program's probe keys spanning 30 bits: "why are there 30 bit ids? there
probably shouldnt be".

## The problem

A corpus run gave each document its path's hash, in `1..2^30` (`rerail_blocks::blob::doc_key`), the next free key on
a collision. That was decision 0052 §3: memoised rows are replayed as they are stored, so a key must mean the same in
every run, and a position in the file list does not.

A hashed key is spread over the whole range, however few documents a run has. Every `doc` column the cross part joins
on, and every node id (`key << 32 | index`), carried 30 bits of key. The class probe of a relation's sorted runs packs a
chunk's key columns into a u64 to sort them (`setfix::keysort`). On the dead-code program, a fully keyed per-file
relation `(p: node_path, d: doc, s)` packed to 74 bits: its doc column spanned 11,432,324 to 1,039,648,035 within a
chunk of 818 keys. Thousands of chunks needed that column replaced by its ranks first.

## The decision

**A document's key is its path's in the store's key registry** (`GuestKeys`, decision 0391): one key per path, claimed
the first time the store sees the path, never given out again, the way atoms are (decision 0049). Keys are numbered
from 1, so they take as many bits as the store has seen paths. A run claims its new paths in path order, whatever order
it lists them in (`memo::doc_keys`, `GuestKeys::next`).

- **The same in every run** (0052 §3 kept): the store holds each path's key. A memoised row's doc columns and node ids
  stay valid, and an entry under another key is still a miss.
- **Documents take `1..2^30`, guests `2^30..2^31`** as before (decision 0055): one registry, two ranges.
- **Claims are written as guests' are**: in the run's record (decision 0306). A claim another process wrote first
  loses: its path's memo entries go, and its next run takes the store's key (0052 §3: a moved key only misses).
- **A run without a store** numbers its documents 1..N, its own, as its guests already were.

## What changes for existing stores

A store's memo entries were made under hashed keys. Each misses once and is made again under the store's key. The
cross part's kept inputs see every document's rows change once.

## The delta executor's document set

Its documents are numbered the same way, from its own set (`DocSet::key`): a path the set holds keeps its row's key;
a new one takes the least key from 1 that no document of the set holds and the set has not given, and the same path
asked again before its row is written takes the same key. Its store (`objects.db`) is its own: no corpus run reads its
keys. `files::key_of` (a path's hash) is left to the tests that name a document they load.

## Checked

- `memo::tests::keys_are_stable` and `keys_are_numbered_densely_in_path_order`; the store's registry tests.
- The corpus tests of memo and kept-row reuse across runs and processes (`cross_file_strata_are_kept_across_runs_in_the_tape_cache`,
  `a_new_process_maintains_the_cross_file_part_from_the_kept_rows`,
  `a_file_read_from_the_memo_has_its_tape_values_for_a_cross_file_rule`,
  `a_second_run_in_one_process_records_the_first_runs_manifest`).
- The delta executor's `l1`, `files`, `contract` and `op` tests; its law of letting one document go checks the set's
  keys are 1..n.
- The dead-code program over the corpus: the same rows (by hash). Chunks whose probe keys need a column ranked fell
  from thousands to under 64, none of them for a doc column.
