# AD-008: the cross-file wave runs terms and rechecks over traces

Status: J3 built (2026-12-02). Trace steps, terms, the cross-file wave and heads by their kind are built, each operator
checked against its twin on the CPU device and Metal, and P1's work measured by the doubling test. The two points where
the first build differed from the "Join Phase Build" page are resolved ("J3: the two divergences, resolved", below).
J4 and J5 follow.

## Why

A rule that reads a relation other than one document's views runs in the cross-file wave ("Join Phase Build", §7):
over the traces a run binds, a cold run from ∅ or a delta from a before state, its head's change found by terms and
its lost rows by a recheck (0328). The operators are J2's, over frames of row ids; a trace step reads its trace where
its layers lie, through AD-005's indexes.

## What was built

**The chain block** (AD-006's) holds, for a cross-file rule, a cold chain (every step on the after side), a term
chain per step that reads a relation (that step's change first), and a recheck chain: the head given (`OP_GIVEN`: a
candidate's row id of the head's before state, its columns bound there, its constants tested), the body over the
after side, and an end that marks the candidate derived (`OP_CHECK`). A chain's wave word says which (`WAVE_SINGLE`,
`WAVE_CROSS`, `WAVE_RECHECK`). `finish` lists the chains four ways, back to back in the single-file list's room:
single-file, cold, terms, rechecks. A recheck chain adds a pattern per rule: its head's columns bound.

**The relations block** (a control block the host writes and freezes, each head named in it): per relation its
symbol, arity, before and after heads (none: the empty state), its output (its δ runs; none: an input), its kind (a
trace, or the document set), and the document set's blobs' rows' head; then each output's runs shape. A launch's
`RUNS` row of kind `rel` (`RunsShape::Rel`) begins output K of the launch's group from that table, in the twin's
header and the device's. The single-file wave binds the K-form relations' shapes the same way.

**Trace steps.** A step on a side probes that state by its known columns (the device by its first two, through
AD-005's indexes) and checks every column. A term's source walks its relation's change: each row added (+1: the
after state's ids past the before state's), then each gone (−1: each id a member above the before state kills,
counted at the lowest that does; the before state's ids walked when a merge folded the members between). A column's
value is read through the row id its frame column holds, in the state the step that added it read. `doc(d, path,
module)` reads the document set's tape port in place: its document and path columns, and its module from its symbols
blob, found by its name in the blobs' rows.

**Terms, in kept form** (0678 step 5). A term's steps before its source in key order read the rows kept (live in both
states, `SIDE_KEPT`); those after it read the side of the tuple's sign (`SIDE_SIGNED`: a row added joins the after
state, a row gone the before state). So each derivation gained or lost is in one term, once, with its sign: a +1 tuple
is a derivation of the after state alone, a −1 one of the before state alone. A derivation is a tuple of body rows: a
cross-file step that binds nothing new but has a `_` joins (each row its own derivation), where a set head's recheck
keeps it a `semi`.

**Heads by their kind** ("Changes in their size" §A, built as 0678 step 9). A relation one of whose rules projects a
body variable away is **counted**: the head step carries `COUNTED`, and the relation has a counts relation of its
columns and a count, an output of its own in its head's group (its entry the head's `RL_COUNTS`). Its rows' signs are
summed in the set; its count before is one probe of its counts; its row comes (+1) when the count leaves 0 and goes
(−1) when it reaches 0, and its counts' rows are −1 for the count before and +1 for the count after (each above 0). Its
chains have no recheck (`finish` lists none). A count below 0 is refused (`WHY_COUNT_BELOW`), and counts bound outside
the head's group too (`WHY_COUNTS_GROUP`). A relation whose every rule keeps every body variable is a **set**: a +1
row is written unless the head's before state holds it; a −1 row the before state holds becomes a candidate unless the
run derived the same row +1 (0328's gain rule); its recheck is a keyed probe a step. So every recheck stays one probe
with the head bound, as P1 requires ("Deltas at the core", P1).

**The ends frame.** `filter` moves each chain's end into an ends frame (its own scratch block), and `head` launches
once a group of outputs (`OUTS`, 8) per run, over the ends frame, its set the run's rows (the page's §6). A run's
positions: each frame operator once a position up to the longest chain's end, `filter` once more there, then `head`. A
delta's launches: the terms' positions and head; then the candidates × the recheck chains, their positions and head
(each `OP_CHECK` marks its candidate); then `retract` once a group, −1 for each candidate no recheck derived.

**P1's counters.** The operators count the run's work in the candidates' header: the rows each `source` and `join`
step reads (its outputs), a probe a tuple at each `source`, `join` and `semi` step, and the rows `head` and `retract`
write. A seed but a recheck's starts the count; the host reads it after the run, and `Cross::delta` returns it as its
`Work`.

**The operator** (`wave::Cross<P>`) is a delta operator over a port set: each port bound to a relation by its name's
symbol, the document set's port named, each counted output's counts port given (`counts`). Its work is all
operations. Its refusals: a head whose relation the run binds no output, a counted head whose counts are bound outside
its group, a count below 0, and a term whose source is a negation (J4's).

## J3: the two divergences, resolved

The first build differed from the page in two places. Both are settled by the first upload of "Delta-first engine
primitives" ("Deltas at the core", 0678's introduction) and "Changes in their size" §A, and built as above.

1. **A term's sides.** The page (§7, O1 F1): "Steps before i read their after side, and steps after i read their
   before side." With the page's heads (a +1 written when the before state lacks it; a −1 a candidate when it holds
   it), that is unsound: `two(x, z) :- edge(x, y), edge(y, z)`, before `{(2,3)}`, after `{(1,2)}`. Term 0 joins the
   added `(1,2)` with the before side's `(2,3)`: `two(1,3)` +1. Term 1 joins the after side's `(1,2)` with the gone
   `(2,3)`: `two(1,3)` −1. The sum is right, but the +1 is written (the before state lacks the row) and the −1 is no
   candidate, so `two(1,3)` is added and stays. The first build used 0328's sides by the tuple's sign; that is exact
   for a set head's presence but counts a derivation that reads two changed rows twice. Resolved: the kept form (0678
   step 5), exact per derivation, which a counted head needs.
2. **When `head` launches.** The page (§5): each operator, `head` among them, launches once a position. With a set
   per launch, a row two chains of different lengths derive is written twice, which the page's §6 forbids. Resolved:
   the ends frame, `head` once a run over it (the first build carried each end to the last position through every
   frame).

Heads were the open question behind both: the join design pass chose a recheck for every head, which for a head that
projects a variable is a search, outside P1. Heads by their kind keep every recheck one probe.

## Checked

- l0's chains against hand-written ones (`l0s_chains_are_the_hand_written_ones`): 17 chains (`k_order` a counted
  head: a cold chain, two terms, the second's `boot` step on the kept rows, and a recheck chain listed in none), one
  pattern of `boot`, the four lists' counts.
- Four rules over a few facts (`two_rules_over_a_few_facts_keep_the_laws`): a self-join and a join with a filter
  (counted), a join keeping every variable and a source of `_` (set heads, the second's lost rows often derived
  again), over random chains of edits of `edge` and `label` (rows gone and added, every fourth step the identity),
  four seeds, the cache dropped at two steps: every law (L1–L5), and the cold rows at each state the rules' joins,
  with the counted heads' counts.
- `k_order` over `boot` and the document set (`k_order_over_boot_and_doc_keeps_the_laws`): l0's program, the
  documents l0 and two data-layer lint programs in two versions each, a hand-written chain of edits of both (a file
  edited, gone, back; a file's stratum moved): every law, and the cold rows and counts the join's.
- P1's doubling test (`work_is_the_edits_not_the_state`, "Deltas at the core" §15): the four rules, a chain of edits
  over a state of N facts and over one of 2N (a disjoint copy beside them). Each edit's rows read, probes and rows
  written are the same at N and 2N; only the first step, which loads the state, doubles. On the CPU device:
  `(71, 47, 88)` at N and `(142, 87, 176)` at 2N for the load, then `(19, 21, 22)`, `(40, 21, 62)`, `(0, 0, 0)`,
  `(66, 44, 86)`, … at both.
- Each operator's UKL version against its twin on the CPU device and Metal (`every_ukl_version_checks_against_its_twin`):
  J2's cases, and a delta of the four rules and of `k_order` (its document set read through the blobs' rows), each
  operator at its first launch with work: the terms (counted heads' sums and counts), the recheck, `retract` (the
  four rules' only: `k_order` has no recheck).
- P2 reads P2 and the edited l0's delta (J2's checks), their heads over the ends frame, on the CPU device and Metal.

## Found on the way

- J2's `head`: a duplicate's tag (count 0) read as a writer at place 0, so every duplicate overwrote place 0's row.
  P2's rows have no duplicates, so J2's checks did not see it. A duplicate's place is now `UNPLACED`.
- The CPU device's vector Rust refuses a thread variable's address used at one lane: an out-pointer to a scalar, and
  a struct chosen by a lane between two values (`cond ? probe_a : probe_b`). The kernels pass neither: a probe's key
  is set on one probe.
- A kernel's local named `p` shadows its params (`PARAMS(T)` reads `p`): `uint32_t p = PARAMS(WaveP).p` read the new
  local, and the generated Rust read through a null pointer (a trap on the CPU device). Neither UKL nor the Rust
  backend reports a variable read in its own initializer. The frame operators' locals are named `at`.
