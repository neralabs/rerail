# AD-030: R6, strata, held to the ladder's text

Status: built (2026-12-04) on the CPU's twins, the CPU's vector device and Metal. Rung R6 of the *Delta Join Ladder*.
The strata themselves were built at AD-011 (a wave each, in K order); this record holds them to the rung's text.

## The rung

- **Feature:** a head read by a later rule. The strata run in order (Δphase), each stratum's δ the next one's input,
  with an early cutoff when a stratum's δ is the identity.
- **Cases:** an edit that changes stratum 1 and cancels in stratum 2, so stratum 3 does nothing; a counted head read by
  a set head.
- **Checkers:** all, and L6 (`strata_run`: each stratum's output the composed function's at every state, and a stratum
  whose every input is the identity cut off, with no work and no launch).

## Named cases

- `r6_a_change_that_cancels_cuts_the_next_stratum_off` (AD-011): `e(1, 2)` added beside `e(1, 1)` changes `q` but not
  `r`, so `s`'s stratum does no work. Then `e(1, 1)` goes, and `s`'s stratum works.
- `r6_a_counted_head_read_by_a_set_head` (new): `p(x) :- e(x, _)` counted, and `q(x, x) :- p(x)` a set head in the
  next stratum. `p(1)`'s count goes 1, 2, 1 with `q` unchanged, then its last derivation goes and `q(1, 1)` with it.
  The earlier test's comment claimed this case, but `R6_PROGRAM`'s counted heads (`s`, `p`) read set heads, never the
  reverse.
- `r6_three_strata_keep_every_invariant`: `R6_PROGRAM` over random chains, every checker.

## C8's k

The new case has k 4.00 over two atoms. The grid at 64 seeds compared 41 cases, with k at most 6.19 an atom (seed 6,
four atoms, AD-028's case). By longest body: 1: 1.50, 2: 2.50, 3: 5.00, 4: 6.19, 5: 1.56. All under `K_PER_ATOM` 6.5.

## Tests

- The three named cases and `ladder::tests::r6_grid` (16 seeds; 64 run once).
- `r6_holds_on_the_device_or_mixed` (C10 at R6): on the CPU's vector device and on Metal (M5).
- R6 adds no operation, so C9 is unchanged.
