# AD-007: A class cuts at its budget, and reads and keeps its texts in the store's cache

**Status:** decided, 2026-12-01. Amends 0724 (the classes are the CPU's joins) where it left two of the walk's
duties undone; 0750's commit had nine setfix tests failing with the classes on and passing with them off.

## The problems

- **Budgets (decision 0206).** Under a budget a class's scan went a window at a time and cut between windows, but
  its window was `CHUNK` (1,024 rows): a delta smaller than a window was never cut, whatever its budget, and a larger
  one overshot it by up to a window's work.
- **Kept texts (decision 0478 step 2e).** A CPU text function of a symbol reads its text from the store's rolling
  cache and keeps what it makes there, by the id the device keeps it by (`Step::Func`'s `kept`). The class's function
  part (`func_call`) evaluated every call and kept nothing.

## The decision

- Under a budget, each window of a class's scan is sized to the budget left at the work a row took so far
  (`FIRST_WINDOW` rows first): a cut overshoots it by a window's rows at most, and falls between windows, so no row is
  read twice (the walk read its cut row twice).
- The class's function part takes the cache's text for its first argument's symbol where the cache holds one, and
  keeps a text it makes, as the walk's `func_value` does.
- The tests of the walk's own mechanics (a fused chunk's derived asks, morsels, a lookup's span inside a probe) run
  by the walk (`with_join_classes(false, …)`): the walk runs every shape with no class.

## Measured

`all` corpus, a Linux farm host, `idc_tree_new`: findings identical to cf0c463a78's. setfix's library tests: 175
passed, none failing (nine failed before).
