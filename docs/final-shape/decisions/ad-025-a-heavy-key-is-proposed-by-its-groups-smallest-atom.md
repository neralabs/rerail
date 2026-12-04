# AD-025: a heavy key is proposed by its group's smallest atom

Status: built (2026-12-04) on the CPU's twins and the CPU's vector device. P7 of the *Priced Chain Orders* page
(PZ5NZ9G72mFKWy7RzNRh2w), §5a.

## The problem

A join walks every row its key matches. When a later atom of the line holds the same new variables, most of those
rows can fail its test. `q(x, y) :- g(x), e(x, y), f(x, y)` with `e(1, _)` a hundred rows and `f(1, _)` three:
`g(1)` coming walks `e`'s hundred to keep two. C8 breaks with k 39 per atom, past 6.

## The group

A join and the semis after it that bind the same variables form a group. Each binding is proposed by the group's
atom that has the fewest matches. The others check it.

- **Members.** A join's group is the positive semis of a trace after it, before the next join, that read its frame
  column for every variable it binds. Their offsets (1 to 8) are a bitmask in the join's `wh`, bits 17 to 24
  (`chains::WH_GROUP_*`). `insert_patterns` marks them (`mark_groups`, the UKL's `ch_mark_groups`) whenever the
  patterns' table is built, at `finish` and after `plan_order` rewrites a line.
- **What a group excludes.**
  - The join, or a member, with a free column (`_`). A member with a free column would propose one binding once per
    row, and the outputs would repeat.
  - A member that probes by no column bound before the group. Its proposal would walk its whole relation, which grows
    with the state. C8's no-growth check forbids that.
  - At run time, an atom of the run's own relation, or one read as a change. Rows the run added are found by the run's
    pattern index, which holds its terms' patterns, not a member's.
- **Count.** For each binding, the frame's bound is the fewest of the join's matches and each member's matches by its
  pattern before the group. Each is counted by its runs' lengths (one probe a member, no row walked). The fewest
  proposes; the join wins a tie (`wave::proposer`, the UKL's `wv_proposer`).
- **Write.** When the join proposes, the step runs as before. When a member proposes, its matches are walked. Each
  match sets the join's bound columns from the member's row, and the join is probed by its whole key
  (`each_proposed`, `wv_proposed`). The members' semi steps then check as before, so the frame's columns are the
  same whichever atom proposed.
  - The rows written differ: only the join's rows the member holds.
  - The UKL's `Xt` carries the member's row (`ps`, `pe`, `ph`, `pid`, `pf`) and the frame column read as unknown
    (`uf`), so `wv_xprobe` and `wv_xfits` serve both walks.
- **Work.** Each member's count is a probe. Where a member proposed, each of its matches is a probe of the join
  (`CD_PROBES_AT`, twin and UKL alike).
- **Patterns.** A member's pattern before the group (its pattern less the columns it reads from the join) is put in
  the patterns' table, so §5's whole fold indexes it.

## The price

A group is priced at the expected fewest (`Line::price`, the UKL's `po_price`). Its walk a binding is the fewest of the
join's and each member's fan-out before the group, by the sketches, with each member's probe added. Observed fan-outs
are left out of the walk: a group's observed fan-out is the group's output, not its walk. The bindings carried are
still the join's fan-out, so `Priced` gains `walk` beside `fan`, and `added` charges `walk`. A member, for the price,
has the same rules as for the run: a trace atom with rows and no free column, not placed, whose variables are all bound
once the join runs, holding every variable the join binds, with a column bound before it.

## Tests

- `ladder::tests::p7_a_heavy_key_is_proposed_by_its_smaller_atom`: the case above, every checker. k is 4.33 at N and
  2N with groups, 39.00 without (checked with the groups switched off).
- `p7_a_heavy_key_holds_on_the_device_or_mixed` (delta_device): the same case on the device's runner and a mixed one
  (`check::heavy_key_case`).
- C9: `wave_join_heavy`, the wave join's launch over the heavy key, its UKL version against its twin.
- `ukl::tests::a_reordered_lines_pattern_is_built_before_it_runs_and_an_unread_one_dropped` (P5) now uses
  `p(x, y, z, v) :- a(x, y), b(y, z, v), c(x, z)`. Under groups, every pattern of the triangle is read, by the planned
  line's group count, and key order's triangle line costs what the planned one does. `b` binding `v` too keeps `a` out
  of both orders' groups, so a reordered line still drops the patterns key order read. The harness's traces take any
  width (`bare_rule_over`).
- Green on the CPU's twins: the ladder's suite, the wave's, the contract's, the toys', the laws', `ukl::tests`,
  `chains::tests` and `trace::tests`, all but R9's closure (seed 2, k 20.65, as before: P9's).
- Green on the CPU's vector device: C9, every order, R1 to R4, the whole ladder and the P7 case.

## Found on the way

The vector Rust backend (`ukl_vec`) refused `plan_order_order` ("a double word of a thread's array at byte 0"). The
cause: a local only its address passed (a callee writes it, nothing here loads or stores it) had no access to type
it, and `rs::locals` typed it 32 bits whatever its size. The pricing's `int64_t` passed to `po_term` and never read was
4 bytes, and the callee's 8-byte store through it was refused. Fixed (2026-12-04): such a local takes the unsigned
integer of its size (`ukl_vec::tests::a_variable_only_its_address_passed_takes_its_size`). The regenerated Rust changed
in one more place: `semi_group`'s `int64_t k`, filled by `cand_key`, in `change_rows_change`'s instance, where its read
folds away (no B side). It was 32 bits there, latent; now 64.
