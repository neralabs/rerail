# AD-027: the planner prices every line it runs, and R9's closure holds

Status: built (2026-12-04) on the CPU's twins and the CPU's vector device. P9 of the *Priced Chain Orders* page
(PZ5NZ9G72mFKWy7RzNRh2w), its first part: R9's closure green. `Program::keyed` by connectivity is its second part.

## R9's closure

R9's closure (seed 2) broke C8 at k 20.65 an atom, past 6. Its removal check `q(x, z) :- q(x, y), e(y, z)` walked
every row `x` reaches instead of the edges into `z`, in its first run, at edit 2.

- The line was priced at the base's end, over `q` of 11 rows and `e` of 9. Key order and "edges into `z` first" were
  priced alike, and a tie keeps key order.
- Edit 1 grew `q` to 60 rows and `e` to 19. Nothing planned the line again. 0122's budget counts a line that has not
  run as one row: 1 × 5.5 × 2.1 is far under 250.
- 0122's "one row" bounds nothing for such a line. Its next run is driven by its change (a recheck's candidates are
  the next edit's removals), which no work of its own has measured.

**A line that has never run is priced again once a relation its order was priced over has doubled** (`plan_fold`'s
`doubled`, the UKL's `pl_fold`). Greedy, not a search: 0122's budget still gates searches. A relation doubles a
logarithm of its rows' times, so each line's prices are paid for by the rows that doubled it. Only lines that have not
run: a line that has run has measured work, and 0122's rule stands for it. (Applied to every line, it planned R11 seed
8's line at a different edit at N than at 2N, and the edits' own work came out 6 rows more at 2N.)

## Found on the way, each a planner bug

Keying programs by connectivity (P9's second part) let C8 compare many more programs. Their failures found these.

- **A comparison was never priced.** `priced` looked up the step's relation among the relations bound before asking
  whether it is a comparison. A comparison has none, so every line of a rule with one was `PLANNED_UNPRICED` and ran in
  key order for good. A comparison is now priced first: no probe, fan-out one or what it passed.
- **A cross product could win on price.** Orders were compared by price alone. Over a dozen rows, reading a relation
  whole can price no higher than a chain of keyed probes. But its work grows with the state and the probes' does not.
  Orders now compare by their cross products (joins placed with no column bound) first, then price (`cheaper`,
  `po_cheaper`). This is 0137's rule, which greedy's pick already kept.
- **Prices were compared rounded.** `walk` returned its price in whole rows. Two orders 1.4 and 1.6 rows apart tied at
  1, and key order won. A walk's price stays at `Q` a row until it is kept in the memo.
- **A negated term bound nothing.** `Line::bound` counted only placed joins. A negation's flip, placed at the line's
  start, binds its change's variables: the lowering reads them from the change's frame as it does a positive term's.
  The planner thought them unbound and kept a cross product first. Now every placed step's variables count. A
  comparison or a negation is placed only once its variables are bound, so nothing else changes.
- **A planned line could be wider than the frame.** The frame's stride is the widest chain's width (`CH_WIDEST_AT`),
  set at `finish` over key order's chains. A planned order can add a frame column key order did not: a join where key
  order tested. R11's flip `q(x, z) :- q(x, y), e(y, z), !p(z)`, planned to join `e` by `z` before `q` by `y`, wrote
  `q`'s row past the frame, and every removal read one `q` row: wrong answers (L6). `plan_order`'s `patterns` phase now
  sets the widest again, the planned lines' widths among it. Plans run between steps, so a step's frames keep one stride.
- **A line was planned only once its change came.** A plan runs at a step's end. So a term whose change first comes
  at an edit ran that edit in key order. A line is now due once its change has rows or a relation it joins has rows.
  A line over empty relations is still not planned; `doubled` prices it again as they fill.

## Tests

- `ukl::tests::a_line_whose_relation_doubled_is_priced_again`: terms priced over `b` of 4 rows; at 7 not due, at 10
  due; `b`'s own term not.
- `ukl::tests::a_rule_with_a_comparison_is_priced`.
- `ukl::tests::an_order_with_fewer_cross_products_is_chosen`: `p(x) :- a(x), c(y), b(x, y)` from `a`, priced above key
  order's cross product of a one-row `c`, and chosen.
- `ukl::tests::a_wider_planned_order_widens_the_frame`: widest 2, then 3.
- `ladder::tests::r11_a_planned_flip_widens_the_frame`: the flip case, every checker. It broke (L6) without the
  widening.
- C9: `plan_lines` over a doubled relation (`lines_doubled_case`); `plan_order` over a comparison, a cross product and
  the wider flip (`plan_cmp_case`, `plan_cross_case`, `plan_wider_case`). UKL against twin.
- Green on the CPU's twins: the engine library's whole suite, R9's closure included (all four seeds).
- Green on the CPU's vector device: C9, every order, R1 to R4, the whole ladder, P7's and P8's cases.
