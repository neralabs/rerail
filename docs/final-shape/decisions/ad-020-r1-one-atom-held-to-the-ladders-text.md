# AD-020: R1, one atom, held to the ladder's text

Status: built (2026-12-03) on the CPU's twins, the CPU's vector device and Metal.

## Why

R1 was listed as built (J3's `starts(x) :- edge(x, _)`), but it had only a grid. Measured against the *Delta Join
Ladder*'s text, it fell short in these ways:

- none of its named cases existed;
- the draws were not §2's and §4's;
- C4, C5, C6, C7, C11, C12 and C14 ran narrower than §3 says;
- `h(x) :- e(x, _)`, the ladder's counted head, was a set head.

## The draws (§2, §4)

- **Domain:** each case draws its values from 8 to 32 (`DOMAIN`, the stream's first draw). It was 5.
- **Chain length:** 4 to 8 steps. It was 4 to 7.
- **Edit kinds by rung** (`draw::kinds`):
  - R1: add, remove, identity, to ∅, rewrite and undo;
  - R2 adds both sides;
  - R10 adds another support;
  - R12 adds the documents' kinds;
  - R8's recursion only adds.

  Before, R1 drew R2's both-sides edit.
- **Identity by value** (`Kind::Again`): every live row gone and added again in one step, as a module read again
  whole. Its layer cancels. A step's rows gone come before its rows added.
- **Keyed draws at every rung:** every other seed draws until its program is keyed, so C8 compares one case in eight
  at least. With the new seeds, R7 had drawn none.

## The checkers (§3)

- **C4** (`harness_on`): every input is the identity by value, its head unchanged or its layers between the heads
  cancelling. C11's launches line is judged the same way (`draw::changes`).
- **C5** (`Drops::Each`): the cache is dropped at every step. One instance drops at the odd steps and one at the even,
  so every step also runs warm on a rebuilt cache. One more instance has its cache left open before each step: a run
  that opened it and stopped before its commit (`Instance::leave_cache_open`).
- **C6:** the chain is composed in pairs from the first step and from the second, so every edit is composed with its
  undo, and C4 then holds that pair to the identity.
- **C7** (S2, `live_twice`): every output's state is a set, each key live once.
- **C10** (`r1_holds_on_the_device_or_mixed`): R1's grid at a quarter of its seeds, on the device and on a mixed
  runner.
- **C12, as the user ruled (2026-12-03):** the computation takes no heap, and no block is copied.
  - The ladder's text said no heap in a step's twins or executor path. The user chose 0736's rule: "Rust
    heap-allocated objects may be used to keep track of the actual operation graph, etc but not to perform the actual
    computation."
  - The computation is every twin's phase, which the heap watch already fails on any allocation in every run.
  - The host's bookkeeping of blocks and launches may use the heap: the directory, pins, slot lists, the ledger and
    the walk of the wave's program. A watch around each whole step found about 500 allocations a step there.
  - The block-copy check is the rule pack's `engine-block-copies-kept` (0353's amendment).
- **C14** (`r1_each_refusal_names_its_reason`): a program refused for each reason a rule's text over the schema can
  have, each refusal naming its reason. Three reasons have no such text, as the test says: too wide, no known
  operator, no term. Recursion through negation is R11's.
- **A failure prints a named case:** `check::named(program, chain, edits)`, its chains as text (`draw::chain_text`,
  `parse_chain`). A named case runs every checker (`check::case`).

## The named cases (§5)

Each has its rows written by hand at every state, then every checker:

- a projection's counts through an add, a remove and two rewrites;
- a repeated variable's filter, in a pair and in a triple;
- `e(x, x)` on the change side;
- two cases from the grid's sweep: a constant in the head found by its whole row (seed 12), and a set head after a
  constant (seed 123).

## The engine

- **A head row is found by its whole row.** `settle`'s count, `claim`'s and `settle`'s held, and `write`'s kept row
  all probed the head's before state by its first two columns, then compared the rest row by row: the device's probe
  carries two values. A head whose first columns are constants (`s(3, 0, x)`) shares them with every row, so each
  probe walked every row. At 2N, where the copy's rows share the constants, the work grew (22 rows walked at N, 34 at
  2N).
  - Now `claim`'s winner writes its row once into its set entry (`set_row_at`, `wv_set_row`; the set's header gives the
    widest head row, `SET_WIDTH_AT`).
  - The probes take that row as their whole key (`probe_of_words`, `Probe::flat`: the key's values in a block's words).
  - The twin probes by every column (`held_in`).
- **`_` projects.** A `_` of a positive atom projects its column away, as a variable the head does not read does. The
  head is counted (twin `projects`, UKL `ch_projects`, the oracle's `counted`), as the ladder's R1 has it. This
  supersedes AD-008's "a source of `_` (a set head)". A negation's `_` multiplies nothing. The oracle's own test now
  counts `s(x, y, 7) :- e(x, y), g(_)` (two derivations a row, one for each of `g`'s rows). The UKL fixture `two_rules`
  binds `starts`' counts.

## C8's k at R1

At 200 seeds every case holds every checker, and C8 compares every case. The largest k is 4.00 an atom (seed 24),
within `K_PER_ATOM` (6.0).

## Checked by

- `ladder::tests`: R1's named cases, `r1_grid`, `r1_each_refusal_names_its_reason`, every rung's grid (R2 to R12)
  under the new checkers, and the checkers catching a wrong engine on a chain by hand.
- `chains_tests`, `wave_tests`, `contract::tests` and `l1::tests::the_harness_passes_*`.
- On the CPU's vector device and on Metal: `every_ukl_version_checks_against_its_twin`,
  `the_ladder_holds_on_the_device_or_mixed`, `r1_holds_on_the_device_or_mixed`; on Metal,
  `the_laws_hold_on_the_device_or_mixed`.
- Budgets: R1's named cases 1.4 s together, its grid 1.6 s.
