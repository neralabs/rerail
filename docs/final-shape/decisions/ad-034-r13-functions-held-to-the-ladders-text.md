# AD-034: R13, functions, held to the ladder's text

Status: built (2026-12-05) on the CPU's twins, the CPU's vector device and Metal. Rung R13 of the *Delta Join
Ladder*, as the page *Incremental Primitives* (§7, §9) sets it out under AD-033.

## The rung

- **Feature:** a function's call as a step of a rule: read forwards (its arguments bound, its result bound or
  tested), or backwards by an inverse (`+`, `-`, `@str_concat`); made texts given atoms by `intern`.
- **Cases:** a made text interned by two documents; a text gone and back keeps its atom; an arithmetic filter flipped
  by a rewrite; a concatenation run backwards.
- **Checkers:** all of R1 to R12's. Edits add *retext* (a key kept, its text changed).

## What was built

- **S1 (56dd8b7a01).** The K-form gains a step kind `fn`, named by the text the tape holds: the function's name for
  `v = @f(a, b)`, the operator for `v = a + b`. Arguments are `0..`, the result is argument −1. The K-form keeps its
  nine relations.
- **S2 (0ff2dd1457).** One table of functions in the twins (`delta_twins::functions`, no_std): 52 functions
  (integer arithmetic, places, floats as keys, SQLite's string functions, core.rerail's text functors, SHA-256),
  their names (operators, `.rerail`'s, the data layer's SQL names) and their inverses. The main engine's cases are
  copied in: 1,435 calls.
- **S3 (c3565cbae2).** `chains` lowers an `fn` step into a map step (`OP_MAP`), placed once its pattern is bound,
  forwards or by an inverse, priced as a comparison. Refusals: `WHY_FN_UNKNOWN`, `WHY_FN_UNBOUND`.
- **S4, S5 (4639a20455).** The value room (entries and a texts block, reset each pass); the `map` operation (count,
  scan, write) and `intern_made` (the room's texts interned, each entry's value its atom), as twins and in UKL
  (`ukl/delta/fns.h`, the table's functions, binary64 in integers for Metal).
- **S6 (4ef3ff0eec).** The ladder reads calls: the oracle's functions over atoms' texts, R13's draw (calls outside
  recursion; values are texts' atoms), `Kind::Retext`, the named cases and the grid.

## C8's k

The named cases' k: at most 2.5 an atom. R13's grid at 16 seeds compared 8 cases, k at most 2.96 an atom. All under
`K_PER_ATOM` 6.5. A map step's work is its rows; a text function's bytes are counted with them.

## Tests

- `ladder::tests::r13_*`: the four named cases, `r13_draws_calls_of_every_form` and `r13_grid`.
- C9: `wave_map` and `intern_made` against their twins, with every wave op, chains, plan_order, plan_lines, intern
  and k0_pass, on the vector CPU and on Metal.
- C10: `r13_holds_on_the_device_or_mixed` and `r13_named_cases_hold_on_the_device_or_mixed`, vec and Metal.

## What R13 is not

R13 is the map step, not the main engine's function library. A port of the rest of that library, one function at a
time (Unicode case tables, nfkc, `py_repr`, `to_precision`, ed25519, semver, a regex compiler and VM), with eight
rewritten main-engine rules and their move into the product pack, was built after S6 and reverted (98f5de6e79): none
of it composes delta operators, and none was asked for. A function the table lacks is refused (`WHY_FN_UNKNOWN`)
until a rung needs it.
