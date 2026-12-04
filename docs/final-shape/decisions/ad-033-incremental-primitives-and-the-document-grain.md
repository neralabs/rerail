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
- recursion: levels, or the reach index priced against them;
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
single-file cones, R17 cross-file cones and fused terms, R18 the reach index, R19 demand and requests.

## Checked

Nothing yet: each rung's record holds its checks. R16 measures cone work per changed document on the corpus's largest
files, so the granule grain can be weighed against measured numbers.
