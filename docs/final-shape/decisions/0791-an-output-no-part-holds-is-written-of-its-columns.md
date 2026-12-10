# 0791. An output no part holds is written of its columns, so a check after an undo reads every finding whole

Status: built. Builds on 0727 (a checkout's `.rerail` rules check each edit in a resident session), 0239 (a run's
outputs as one flat image) and 0168 (a batch's policies run as one pack).

## Intro

On the repository that showed it (a 1,769-file TypeScript repository's `web/`, the React pack), a session's check after
an edit was fine, and the check after the edit was undone (the file back to the text the first run read) panicked:
`RrSessionRunTask panicked: range start index 5 out of range for slice of length 0` (`output.rs`'s `Rel::col`). The
check failed and the session was lost (decision 0727 §6), so in the daemon an agent's edit followed by an undo failed
that check.

The pack runs once a dialect: the React pack's members as one program over the `.ts` files into `out/pack-<first>`,
and again over the `.tsx` files into `out/pack-<first>/tsx`. `tools::run_pack` then writes each member's own outputs
(`out/<k>`), a base of its findings alone: each finding relation's rows from every dialect's run, under the columns
of the first run that holds the relation (`outputs.iter().find_map(|o| o.get(rel))`).

After the undo every `.ts` file came from the memo whole, and a memo entry holds a file's output only where the file
made a row of it. A finding relation no `.ts` file makes a row of reached the writer with no part, and
`Builder::put` of no part writes a relation of no columns. The member's base then took those columns (none) for the
`.tsx` run's rows, and `Builder::entry` wrote rows of no columns as one bare row. `findings::of` reads a finding's
`at` (column 5) of every row: column 5 of a row of no columns sliced past the image's columns (none). The first run
and the check after the edit evaluated the `.ts` run's program, which types every output it makes, so their images
held the relation with its columns.

## Decision

1. **An output no part holds is written of the columns an evaluated run types it with** (`corpus.rs`, where the
   outputs are written): its domains', as `decoded_outputs` types a made output's columns (`Domain::column`, now the
   one place that says how a domain is typed). A finding relation is then composed as any empty part is (its holes
   dropped), so a run read whole from the memo writes the image an evaluated run writes. The findings form of
   `finding` is left as it was: an evaluated run writes it as `finding_at`.
2. **The member's base is unchanged.** With every run's relation typed, the first run that holds it gives the
   columns the rows have.

Rejected: taking a member's columns from the rows (or from a run whose relation has rows) in `tools::run_pack` alone
(the `.ts` run's own image would still hold the relation with no columns, unlike a fresh run's, for any other reader
that takes columns from it); refusing rows wider than the columns given in `Builder::entry` (it would fail the same
check with another message); keeping a typed empty part in every memo entry (it grows every entry for each output a
file does not make).

## Checked

- `rr_host/tests.rs` `a_sessions_run_after_a_file_is_restored_finds_what_a_run_with_nothing_kept_finds`: two
  `.language typescript` policies as one pack over `a.ts` (no finding) and `b.js` (one of each); a session's cold
  run, a check after `a.ts` is edited, a check after it is restored, each into an outputs folder of its own. Each
  finds the two findings in `b.js`, and the restored check's findings are a fresh run's. Before, the restored check
  panicked in `findings::of` with the message above.
- That repository's `web/` with the React pack (32 rules) through `RrSession`, editing and then restoring
  `src/App.tsx`: the cold run, the check after the edit and the check after the restore each find 65 findings with no
  failure, and the restored check's findings (policy, path, line, column, code, message, span) are a one-shot run's.
  Before, the restored check panicked.
