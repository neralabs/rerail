# AD-019: a removal rises a row a level, and C8 counts the folds over the run

Status: built (2026-12-03), on the CPU's twins, the CPU's vector device and Metal.

## Why

C8 broke on one case of the ladder's sweep: the closure `q(x, y) :- e(x, y). q(x, z) :- q(x, y), q(y, z).`, named seed
3, edit 5, `e(1, 3)-`. It is a removal that changes no output row: `q(1, 3)` keeps a derivation (`q(1, 2), q(2, 3)`),
one level up. Its work was 72 (18 rows read, 26 probes, 4 written, 24 walked) over a measure of 2: k 12 an atom, past
6.

AD-013's removal had no verdict for a row that only changes level. A candidate the check at `L` did not derive below
`L` went gone for now, every reader through it became a candidate, and `PH_READD` rechecked it uncapped and added it
back, its +1 then propagated through every reader. This was DRed's overdeletion inside 0364: work for rows that never
leave. The fix is in the algorithm: a removal round decides a row's new level, not only whether it stays.

The traces' folds were also left out of C8 entirely ("their own law"). Log-structured work is now counted, amortized
over the run.

## Rising

- **The check's cap** (0364's, `Env::present`, `wv_present`, `below`, `each_run_match`): a removal round's check at
  `L` reads the component's rows below `L`, and those at `L` that are none of the round's candidates. Rounds go lowest
  first and a reader becomes a candidate only above the level of the row it lost (below), so after round `L` starts no
  row at `L` or below changes. A row at `L` that is no candidate therefore keeps the derivation from below that gave
  it `L`. A check that reads it derives `L + 1` at most. The rows the run added (risen rows, by the pattern indexes)
  are read up to `L`.
- **The verdict** (`retract`'s scan): derived at `L` or below → kept; at `L + 1` → rising (`CS_RISING`); none → going,
  as before. `L + 1` is exact: a derivation at `L` reads only rows below `L`, all read.
- **A rising row** writes two rows in its round: its −1 at its kept level and its +1 at `L + 1` (`CW_PLACE`, `CW_UP`).
  Its key's map entry is the +1, which goes on its patterns' buckets as a row levelled again does. Each round places
  every output's −1s first and its +1s after them. `CD_UP_AT` (a word an output) counts the +1s that end the round's
  rows.
- **A removal round's terms** (`Fix::removing`, `fx_removing`) find the readers of the round's rows through the
  derivations the before state held:
  - their source is `LO..N − UP` (`Fix::source`, `fx_hi`): the −1s alone;
  - no row the run added is a step's match;
  - a row risen in this round is read at its old level in a step past a gone row's source, as a row gone in it is
    (0328 §3).
- **A reader becomes a candidate only at the level its lost derivation held** (`settle`'s witness test). The head's
  claim keeps the least level among a key's lost derivations (`SET_LEVEL`). `settle` probes the before state once and
  keeps the candidate only when that least level is at most the row's kept level. A derivation above a row's level held
  it at no level: the row stands on its others (0364's witness). This also means no candidate is ever made below the
  round's level.
- **Checks read risen rows.** `PH_READD`'s recheck of a row gone for now must find a risen row at its new level: no
  round takes a risen row's +1 as a source. So the pattern indexes now serve the recheck chains' steps as well as the
  terms' (`px_patterns`, `wv_px_chain`).
- **A round chain's seed** is skipped when its source holds no row (`terms_from`, `wv_terms_from`): the first round,
  as before, and any round whose rows are none. Before, `PH_READD` seeded the round chains for nothing.

The closure's edit 5 is now 35 (9 read, 11 probes, 4 written, 11 walked), k 5.83 an atom. Its edit 2 went from 1,079
to 1,067. Every other case of the sweep holds every law.

## Log-structured work, amortized

- **Counted** (`Table::unfolding`, `State::unfold`, `delta_unfold`, `PhaseWork::unfolded`): every read of a version
  that a fold has not yet removed, i.e. a key-equal row killed above, which a probe walks past. The device adds it at
  word 2 of the work block, which is now 12 bytes. The ledger also holds the traces' consolidates' and roll-up merges'
  rows in.
- **C8 over the run** (`check::lsm`, `amortized_k`): every step's own work, the cold run's included, plus every step's
  log-structured work, over the sum of every step's measure, at the same `K_PER_ATOM` for each atom. This is checked
  for one-wave programs, staged ones and the strata. An edit's own k still leaves the folds out: their cost is
  amortized, so the bound is on the run's total.
- **The trace** has an `lsm` column for each stage.

At the sweep the worst run is the closure's seed 3: 2.72 an atom with its log-structured work, 2.58 without.

## Checked by

- The ladder's sweep: every case, every law, and C8 both per edit and over the run.
- Each UKL version against its twin.
  - The removal fixture's round 3, where `reach(0, 3)` rises: its check's join, its retract, and its terms' source.
  - A second fixture (`2 → 5 → 3`) whose `reach(0, 3)` goes for now and comes back in `PH_READD`, for the re-add's
    check and terms. The first fixture no longer has a row that does.
