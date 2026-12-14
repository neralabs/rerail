# AD-024: plans run at a step's end, and C8 checks the complexity guarantees

Status: built (2026-12-04) on the CPU's twins and the CPU's vector device. P6 of the *Priced Chain Orders* page
(PZ5NZ9G72mFKWy7RzNRh2w).

## Plans run at a step's end, for the next

The page had `plan_lines` and `plan_order` run before the wave. But the wave probes each input's before state as
well as its after state, and a whole fold rebuilds only the head. A pattern new to a line would be probed by a scan on
the before side for one edit. Decided (2026-12-04): the plan runs at the step's end, for the next edit.

- `wave::plan_step` binds every relation the program's waves read or write and launches `plan_lines`, then
  `plan_order` over the listed lines. It reads the fold list from the memo and returns the relations to fold whole.
  - An input is bound between its head before the step and its head now.
  - An output is bound at its head now. Its roll-ups have let its before go.
- The driver folds each listed trace whole (`Trace::fold_whole`). The next step's change is pushed on the fold, so
  the next edit's before and after states both carry the indexes.
  - A line's first change runs in key order; planning starts from the edit after it.
- An identity step plans nothing, so it launches nothing (C4). `doubling` checks this: the program's launches at an
  identity step, its plan's included, are 0.
  - The feed's push of a change that nets to nothing is the driver's, not the program's.
- Every trace a program's wave reads or writes reads the chain block's patterns' table (`DeltaOp::patterns`):
  - its output traces from `Instance::new`;
  - its input traces from the harness (`contract::in_patterns`, `Feed`, `inputs_with`).

  The host's `wave::indexed` is gone. Each fold builds the orders the table names (P5's `trace::spec`).
- The harness feeds inputs a step at a time (`contract::Feed`), as a driver does. Previously it made every state's
  layers before the first step, so a fold between steps could not carry the next change.
  - `pipeline_laws_with` takes a feed and a step-end hook.
  - The l1 pipeline's document set feeds its made heads (`Feed::kept`).

## C8 checks the complexity guarantees

C8 compared each edit's work, phase by phase, at N and at 2N (AD-010). With plans in, that equality is not a
guarantee.

- 0122's growth rule plans a line again when its work, grown by its relations' growth since it was priced, passes a
  search's. The ratio differs with the state, so a line can be planned again at a different edit at N and at 2N.
- R11 seed 8's line 8 was reordered before edit 4 at N and not at 2N: 138 items against 134.
- A roll-up of the base lands among the edits at one size and not the other.

The user's direction: the checks validate the complexity guarantees, over the amortized work. `check::guarantees`
checks them at N and at 2N:

- **P1, edit by edit.** Each edit's own work (rows read, probes, rows written, rows walked) is within `K_PER_ATOM` per
  atom of its measure (|δin| + |δout| + |touched|), where the program is keyed.
- **Amortized** (`amortized_holds`). The run's total is within the bound of its total measure. The total includes
  each step's amortized work (`check::amortized`):
  - the traces' log-structured work;
  - the plan's items (`plan_lines`, `plan_order`);
  - the whole folds;
  - in a staged run, each step's end (`strata_run_ends`).
- **Not growing with the state.** Where C8 compares, the edits' own work summed over the run is not more at 2N than
  at N. A scan's would be. The run's sum is compared, not each edit's, because a plan's timing moves work between
  edits.

Over the 129 cases the suite compares, the edits' own work over the run is equal at N and 2N in 128. R11 seed 8 is
1176 at N and 1170 at 2N.

## Tests

- The ladder's suite, the wave's, the contract's, the toys', the laws', `ukl::tests`, `chains::tests` and
  `trace::tests`: all green but R9's closure.
- R9's closure (seed 2) still breaks C8's k: 20.65 per atom, past 6, as before P6.
  - Its lines are planned (key order priced cheapest), and nothing is folded.
  - Its recheck lines record no measures (their memo entries show no work), so they are never planned again.
  - The page's §1 order (the edges into `z` first) is P9's.
