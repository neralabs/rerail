# AD-032: R8 to R12 held to the ladder's text, with R9's ring and deep cut

Status: built (2026-12-04) on the CPU's twins, the CPU's vector device and Metal. Rungs R8 to R12 of the *Delta Join
Ladder*. Each was built at AD-012 to AD-016 (the wave on UglyCL at AD-017), before the *Priced Chain Orders* (AD-024
to AD-028) changed how every chain is ordered. This record checks each rung's text again over the planned chains, adds
the one edit the text asks for that the generator lacked, and runs each rung's grid on the devices.

## What each rung's text asks, and where it is held

- **R8, recursion that only adds.** Cases: `r8_a_closure_over_a_40_edge_chain`, `r8_an_edge_joining_two_closed_parts`,
  and C13's cold levels after an add from ∅ (`check`'s C13, every recursive case). C11: the host reads one word a step
  (AD-017 replaced the batches of rounds).
- **R9, recursion that removes.** Cases: `r9_the_ring`, `r9_a_deep_cut_and_its_undo`, `r9_a_diamond`. Edits add
  *ring* and *deep cut*, new here (below).
- **R10, rewrites, mutual and non-linear recursion.** Cases: `r10_other_support`, `r10_a_row_back_at_its_old_level`.
  Edits add *other support* (`Kind::Support`, AD-014).
- **R11, recursion among strata.** Cases: `r11_an_edit_below_flips_a_negation`,
  `r11_recursion_through_negation_is_refused`.
- **R12, documents.** Cases: `r12_one_document_of_many_edited`, `r12_a_document_gone`,
  `r12_support_moves_between_documents`. L7, L9 and D5 as AD-016 holds them.

## R9's edits: the ring and a deep cut

`draw::Kind::Ring` and `Kind::DeepCut`, drawn from R9 on (R8's recursion only adds). Each works on a pair input (`e`
or `f`) as a graph, since a recursive rule's edges come from one:

- **Ring:** a live edge `(x, y)` into a cycle that does not reach `x` (the ring's way in) is taken, and none of the
  ring's rows has support from below. Where there is none, a ring of three nodes is added off a live node, for a later
  step to cut off.
- **Deep cut:** the middle edge of the longest simple path (four edges or more; a bounded search) is taken, and every
  row across the cut goes, a level a round. Where no path is that long, a path of six edges is added off a live node.
  `Undo` brings it back, levelled again.

`r9_rings_and_deep_cuts_take_their_rows`: over chains of one kind alone, no step is empty and at least a third take a
row.

## C8's k

The grids at 16 seeds: R8 2.75, R10 2.70, R11 2.60, R12 2.59 an atom at most. R9 with the new edits at 64 seeds
compared 33 cases, with k at most 4.06 an atom (seed 36). All under `K_PER_ATOM` 6.5.

## Tests

- `r8_holds_on_the_device_or_mixed` to `r12_holds_on_the_device_or_mixed` (C10 at each rung, new): four seeds of the
  rung's grid on the device and on a mixed runner, on the CPU's vector device and on Metal (M5).
- The engine library's whole suite green (216).
