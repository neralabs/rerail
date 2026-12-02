# AD-008: the cross-file wave runs terms and rechecks over traces

Status: J3 built (2026-12-02). Trace steps, terms, the cross-file wave and heads by recheck (0328) are built, each
operator checked against its twin on the CPU device and Metal. Two points of the build differ from the agreed "Join
Phase Build" page and await the user's decision ("J3: two divergences", below). J4 and J5 follow.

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

**Terms.** A term's other steps read the side of the tuple's sign: a row added joins the after state, a row gone the
before state (0328, "A non-recursive stratum"). This differs from the page (divergence 1).

**Heads.** Every chain ends at the last position: a chain's end is carried there by `filter`, and `head` launches
once a group of outputs (`OUTS`, 8) per run, its set the run's rows (the page's §6). This differs from the page's
launch order (divergence 2). In the cross-file wave a +1 row is written unless the head's before state holds it; a
−1 row the before state holds becomes a candidate (its relation's entry and its row id). A delta's launches: the
terms' positions and head; then the candidates × the recheck chains, their positions and head (each `OP_CHECK`
marks its candidate); then `retract` once a group, −1 for each candidate no recheck derived.

**The operator** (`wave::Cross<P>`) is a delta operator over a port set: each port bound to a relation by its name's
symbol, the document set's port named. Its work is all operations. Its refusals: a head whose relation the run binds
no output, and a term whose source is a negation (J4's).

## J3: two divergences

1. **A term's sides.** The page (§7, O1 F1): "Steps before i read their after side, and steps after i read their
   before side." With the page's heads (a +1 written when the before state lacks it; a −1 a candidate when it holds
   it), that is unsound: `two(x, z) :- edge(x, y), edge(y, z)`, before `{(2,3)}`, after `{(1,2)}`. Term 0 joins the
   added `(1,2)` with the before side's `(2,3)`: `two(1,3)` +1. Term 1 joins the after side's `(1,2)` with the gone
   `(2,3)`: `two(1,3)` −1. The sum is right, but the +1 is written (the before state lacks the row) and the −1 is no
   candidate, so `two(1,3)` is added and stays. Built: 0328's sides, by the tuple's sign.
2. **When `head` launches.** The page (§5): each operator, `head` among them, launches once a position. With a set
   per launch, a row two chains of different lengths derive is written twice, which the page's §6 forbids. Built: a
   chain's end carried to the last position, `head` once a run.

## Checked

- l0's chains against hand-written ones (`l0s_chains_are_the_hand_written_ones`): 17 chains (`k_order` a cold
  chain, two terms and a recheck chain), two patterns of `boot`, the four lists' counts.
- Two rules over a few facts (`two_rules_over_a_few_facts_keep_the_laws`): a self-join, and a join with a filter,
  over random chains of edits of `edge` and `label` (rows gone and added, every fourth step the identity), four
  seeds, the cache dropped at two steps: every law (L1–L5), and the cold rows at each state the rules' joins.
- `k_order` over `boot` and the document set (`k_order_over_boot_and_doc_keeps_the_laws`): l0's program, the
  documents l0 and two data-layer lint programs in two versions each, a hand-written chain of edits of both (a file
  edited, gone, back; a file's stratum moved): every law, and the cold rows the join's.
- Each operator's UKL version against its twin on the CPU device and Metal (`every_ukl_version_checks_against_its_twin`):
  J2's cases, and a delta of the two rules and of `k_order` (its document set read through the blobs' rows), each
  operator at its first launch with work: the terms, the recheck, `retract`.
- P2 reads P2 and the edited l0's delta (J2's checks), with the heads at the last position.

## Found on the way

- J2's `head`: a duplicate's tag (count 0) read as a writer at place 0, so every duplicate overwrote place 0's row.
  P2's rows have no duplicates, so J2's checks did not see it. A duplicate's place is now `UNPLACED`.
- The CPU device's vector Rust refuses a thread variable's address used at one lane: an out-pointer to a scalar, and
  a struct chosen by a lane between two values (`cond ? probe_a : probe_b`). The kernels pass neither: a probe's key
  is set on one probe.
