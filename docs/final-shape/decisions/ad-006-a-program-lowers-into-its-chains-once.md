# AD-006: a program lowers into its chains once, on the device

Status: J1 built (2026-12-02): `chains`, its twin and its UKL version, checked against the twin on Metal and the CPU
device. J2 to J5 follow ("Join Phase Build", agreed 2026-12-02).

## Why

The join phase runs a program's rules as chains of operators over frames ("Join Phase Build", J1). The operators
read a chain's steps, columns and locations from a block, so a program's K-form is lowered once, each time the
program changes, into one chain block that every reader reads in place: the operators on the device, the CPU
device's vector Rust, and the host's one read of its answer.

## The decision

`chains` (`delta_exec::chains`, `rerail_delta_twins::chains`, `ukl/chains.uglykl`) reads the eight K-form
relations' states (by their heads, each layer reached by reference), the atoms and the language's table, and writes
the chain block. Its five phases:

- `names` (one item): the symbols of the views (`node`, `kind`, `field`, `child`, `text`, `value`, `doc`), the
  comparison operators and the step kinds, found in the atoms by the language table's last names.
- `count` (a lane a rule): the rule's chains and their words, its steps and trace steps, or why it is refused.
- `scan` (one item): each rule's first chain, the directory of chain places, the patterns' table, the block grown
  to its end.
- `place` (a lane a rule): each chain written, or a refusal its walk finds.
- `finish` (one item): the patterns (each trace step's relation, arity and bound columns, once), the refused rules
  counted and the first by (module, rule) named; the block sealed; a refusal raised when any rule is refused.

A rule whose every step that reads a relation reads a view, the document one variable, is single-file: one chain.
Any other rule is cross-file: a cold chain, then a term chain per step that reads a relation, that step first (the
side that changed), the steps before it in key order read after, those past it read before. A cross-file rule may
step on no view but `doc`.

A chain is its own binding table: each column's entry is a tag (bound, read, the same step's, a symbol, a number,
`_`) and a location (a frame column, the step's source, the column). A view step whose row is the node an earlier
step's column holds reads through that column and adds none. No private array holds a step's columns.

The host reads four words of the answer: the chains, the longest chain's steps (the positions the operators launch
for), the patterns (the indexes the traces need), and the refusal, named. (AD-007 grows the block, with the
language's symbols, the single-file chains' list, the widest chain and each chain's port, and the read to eight
words.)

The refusals: more than 64 steps; a step or head of more than 16 columns; a cross-file rule stepping on a node
view; a `not`, a comparison or a head reading a variable nothing bound (or `_`); an operator or term the walk does
not know.

A probe of two columns' values (`probe_of2`, `<ukl/delta/trace.h>`) reads a K-form relation's rows of a rule or a
term: the key's second value is a field of the probe, not an array.

## Checked

- l0's 16 chains against hand-written ones (`l0s_chains_are_the_hand_written_ones`): 16 chains, the longest 7
  steps, one pattern.
- Each refusal named (`each_refusal_names_its_rule`): 7 rules refused, the first named.
- Real programs (`real_programs_lower_or_name_their_refusals`): the 18 data-layer lint programs whose statements are
  all K0 once their declarations are left out (no aggregate, disjunction, functor or arithmetic), 1331 rules. 1083
  lowered into 2922 chains (the longest 10 steps, 176 patterns); 248 refused, every one a cross-file rule stepping
  on a node view (the programs' `node(_, n, …)` reads a node of any document), none for another reason. Every
  chain's columns read only what an earlier step bound.
- The UKL version against the twin, on the CPU device and on Metal (`every_ukl_version_checks_against_its_twin`),
  on three cases: l0, rules refused for each reason beside rules that lower, and two of the data-layer programs (150
  statements, more rules than a group of lanes).

A stratum that negates its own head is not refused here: it is the strata's to order (J4).
