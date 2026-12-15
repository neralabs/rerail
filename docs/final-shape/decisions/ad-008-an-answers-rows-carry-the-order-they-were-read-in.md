# AD-008: An answer's rows carry the order they were read in

**Status:** decided, 2026-12-01. Follows AD-005 (a writer notes the order its rows arrive in): the rows a component's
answers give its produced relations (decision 0065 §2a, `add`) came as bare rows, so `add` pushed them in no order
known and close sorted them (`py_from_imported`, 108,414 rows a run; `py_imported`, 46,098).

## The decision

**An answer's rows of a relation are a `Given`** (`component::Given`): the rows, and their runs, each in order on its
columns or in none. It reads as the rows (`Deref`); nothing reorders them in place (no `DerefMut`), so the runs stay
true. The answer types (`plan::Answer`, `AnswerTogether`, the workers' replies, the cone rounds') carry it.

- **Answers merged** (`add_answers`, by relation) append, each answer's runs after the last (`Given::append`); a
  request's share of rows made for many (`Given::filtered`) keeps each run's order over the rows it keeps.
- **`add`** notes each run as its rows land; a row held already is left out, which keeps the order.
- **A load's rows** (`Exports::rows_of`): an export records each chunk's relation's runs where its segment lands
  (decision 0353: appended whole, in place), and a load's rows of some documents come as the runs they fall in. The
  rows a memo or another source gave, and an earlier run's kept rows, are runs in no order.
- **The callables' answers** (`calls::answer_all`): each callee run's derived relation's runs (`derived_runs`), the
  last run's answers in no order.
- Every other answerer gives its rows in no order (`Given::new`), as before.

## Measured

`all` corpus, a Linux farm host, `idc_tree_new`: findings identical to cf0c463a78's. Rows close found in no first
order: `py_from_imported` 108,414 → 0, `py_imported` 46,098 → 0.

## Tests

`order_at_close_tests::an_answers_rows_are_recorded_in_the_order_its_answerer_gave_them` (fails without `add`'s
notes); `exports::tests::a_loads_rows_keep_the_order_their_chunks_relations_lie_in`.
