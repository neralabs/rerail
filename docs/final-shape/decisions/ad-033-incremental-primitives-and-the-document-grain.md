# AD-033: incremental primitives, and the document as the grain inside a document

Status: design agreed (2026-12-04). The page *Incremental Primitives* (the design for R13 to R19 of the *Delta Join
Ladder*), which replaces the first R13 draft (*Fused Terms*). Nothing is built here.

## Why

The first R13 draft fused one term at a time and took a program to be joins, negation and recursion. The sibling
worktrees fuse whole cones (decision 0765: every relation that reaches a set of exits and is read by nothing else,
its internal relations never made), and their programs use far more:

- aggregates (480 of the 7,959 rules of the Python library, the data layer and the Python packs);
- functions (520 rules);
- tree axes (`nearest` read 230 times, `within` 214);
- 13 tape forms and the Python adapter's own;
- two cone executors (`python.scopes`, `python.refs`);
- the rank form (0361), the reach index (0119) and the cone of requests (0145).

This engine refuses aggregates, functions, arithmetic and disjunction, and reads no axis beyond its seven views.

## The decision

**Two grains.**

- **Inside a document, the document** (the user's choice, 2026-12-04, over granules). An edited document runs its
  single-file cones again whole. Their internal relations live in scratch rooms and are never kept. Only their exits
  are kept, a run a document, and `exit_diff` compares the new run with the kept one by value. An edit that changes
  no exit sends no delta on. Node ids stay free to renumber.
- **Across documents, the row.** Traces with their deltas, as R1 to R12.

**The primitives and their incremental versions**, by family (the page's §3):

- tape reads: views, axes and forms, made of three tree operations (`climb`, ranges, `descend`);
- cones: single-file ones generated from their rules and run whole; cross-file ones with each internal relation
  held or unfolded, priced by the planner;
- recursion: counts where support is acyclic, levels on cycles (the reach index dropped, below);
- aggregates: `group` and `rank`;
- functions and texts: `map`, and `intern` extended to made texts;
- demand and requests: `ask`, answered by the host;
- what the planner keeps.

**Settled by rules already set, not chosen:**

- The planner prices every alternative form: held or unfolded, levels or reach, one or two passes. Today's shape is
  always among them.
- Rows come out in the same order on every device and every run.
- An operation writes the generated text, not a printer on the host.
- Cones' executors are generated from their rules ("Where order pays" §3). `python.scopes` and `python.refs` are the
  oracles.
- The rungs come in the order of what each uses.

**The ladder from R13:** R13 functions and texts, R14 aggregates, R15 tape axes and forms with `exit_diff`, R16
single-file cones, R17 cross-file cones and fused terms, R18 closures under P1-rec, R19 demand and requests.

## Complexity requirements (the page's §10)

Each requirement is checked by C8 with its own measure:

- **P1**, as built, for everything non-recursive across documents.
- **P1-doc** inside a document: work ≤ K × (the changed documents' nodes + their cones' rows) + exits × log. Zero
  cross-file work when the exits are equal.
- **P1-rec** for recursion: P1 plus the rows whose level changes. Dynamic reachability has conditional lower bounds
  (OMv; Henzinger, Krinninger, Nanongkai and Saranurak, 2015), so no engine meets P1 for every recursive program.

How each primitive meets its requirement:

- Views read by a key are O(1 + matches), through a per-document index of kind and text built in O(nodes). Today's
  single-file wave walks every node for a step with no bound node or parent, which is quadratic.
- `climb` uses pointer jumping, O(nodes × log depth). `descend` takes each node's steps once.
- `intern` keeps its table at most half full, amortized as traces' folds are.
- `group` and `rank` are P1, times a log where they probe.
- An unfolded relation is priced with P1 against the program as written, as a constraint.

**Two changes to the agreed design, found by this analysis:**

- **The reach index is dropped.** Its delta costs n/64 words for each affected start, which grows with the state and
  breaks C8's doubling.
- **R18 adds counts where support is acyclic**, so that only rows on cycles carry levels. Today every recursive row
  has a level, so removing a chain's shortcut raises every row behind it (AD-019) while δout is 0. C8's measure does
  not count that work. R18 adds the case.

## Checked

Nothing yet: each rung's record holds its checks. R16 measures cone work per changed document on the corpus's largest
files, so the granule grain can be weighed against measured numbers.
