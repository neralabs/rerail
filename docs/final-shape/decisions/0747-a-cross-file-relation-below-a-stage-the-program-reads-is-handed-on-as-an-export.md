# 0747. A cross-file relation below a stage that the program reads is handed on as an export

Status: decided (2026-12-01), by the user's choice of option 1 on the solver hand-off survey. It amends 0734 (only a
per-file relation below a stage is derived by the stage alone) and follows 0709 (a stage is cut with everything below
it).

## Intro

0709 cuts a stage from a program: the staged relations and every relation below them, run first, as a phase. 0734 has
the stage derive the per-file relations below it for the program too, through each file's memo entry. A cross-file
relation has no file's entry, so the program, and every later stage cut from it, derived it again.

Points-to's solver is such a set: `pt_bv`, `pt_pv`, `pt_anc`, `pt_base` and the rest of a 72-relation recursive
component, with `pt_lres`, `pt_wres` and their chain. The Python typing program (`calls_p3`) is cut into five stage
layers, and each layer's staged relations read the solver (`pt_mro_kept <- pt_bv`, `pt_call_target_all <- pt_bv`,
`pt_metacls <- pt_pv <- pt_bv`). So the solver was derived six times: in each layer's cross part and in the program's.
The solver's relations are declared `staged`, but staging refuses them (0065 §2a): the request `pt_vopen` derives from
them, through a rule whose callable read's body reads `pt_ext_attr <- … <- pt_bv`.

In `a_moved_definition_costs_about_itself` (0094 §8: a move costs at most 3× an edit in place), the solver's component
cost 1,958 per copy in the move, 11,748 of the move's 28,548 joins' work, against 9 per copy in the edit: 3.004×.

## Decision

### 1. Which relations

A stage exports, beside its staged relations, every relation below them (`below`) that:

- a rule of the program outside the stage reads;
- is not per file (`FileLocal`'s split puts it in no file: 0734's route holds those);
- has no located column, and no column of nodes, matches, places, lines, tokens or documents: an export is read by
  name across files, and a location read there is refused (0727). `pt_isasync_t(d: doc, …)` was the case that showed it;
- is not a request (0065 §2a: the program's asks derive it, and may bring in documents the stage does not have);
- is not one of the program's outputs: the program writes those. Handed on, the data layer's `base_edges` was written
  empty.

### 2. How they are read

They take the staged relations' route: the stage outputs them, the program left drops their rules, and its reads of
them read `<stage>__<relation>`, an input. A later stage cut from the program reads the input too, so it derives them no
more either. They are probed and read whole as a staged export is (0729 rule 4): a per-file reader's entry is keyed by
the rows it reads.

The `cross_file` qualifier a one-document staged relation drops in the stage (0727) is not dropped from a handed one.

### 3. The staging decision

The profile's `staging` decision names them: `<stage>: N staged, M handed on (…), …`.

## Evidence

All local Relax, `RERAIL_GPU=cpu`, on the hub at 7c50dd87c6.

| | Cold | Edit | Move | Move ÷ edit |
|---|---|---|---|---|
| Before | 208,471 | 9,504 | 28,548 | 3.004× |
| Handed on (§1–§3) | 174,236 | 7,127 | 16,574 | 2.33× |
| And the exports' constants unknown (§4) | 174,311 | 7,127 | 14,711 | 2.06× |

The typing program's first stage hands on 32 relations, a later one 1 (`pt_tv`); five stage layers become three, and the
solver runs once. The data layer's dead-code program hands on none: only programs cut into several layers change.

Tests: tests_corpus 348 pass and none red (before: the move test red); tests_logic the same 7 reds as before; tests_rr
the same reds as before. `a_cross_file_relation_the_program_reads_below_a_staged_one_is_handed_on` locks §1.

Not measured: a large corpus (`idc_0729` on `all`). Writing exports and reading them back is what holding every relation
below the stage cost 0734 (215 relations, +29%); here it is the cross-file relations the program reads, and the move
test's cold run fell 16%.

Rejected (the survey page): cutting each stage to what its exports read (a stage is already its exports' cone, and every
layer's cone holds the solver); narrowing 0065 §2a so the solver is staged as declared (the callable read's own body
reads the solver; spiked, 3.02×).

### 4. A phase's export: its constants are unknown, not absent

A phase's export the program reads is measured with no constant counted (`corpus.rs`' `repository`). Its constants were
read as counted, and so as absent: one row each. Two rechecks of `pt_vopen` in the move then started from
`staged_…__pt_pv($o, "fn", _)`, once per candidate (949 rows, 962 work each), where the derived `pt_pv` had been priced at
rows ÷ distinct (60 a value) and read after the bound `pt_vopen_l_5(_, $n, $o)`. The exports are marked `estimated`
(`Stats::estimated`): a constant missing from the memo is priced as one value's share. The move: 16,574 → 14,711
(2.06×).

Marking every relation measured without constants (in `Stats::measured`) gave the same move, but broke
`a_header_edit_asks_again_only_for_the_units_that_read_it`: an edit run's kept inputs no longer found the edited
file's counted entry. Only the exports are marked.
