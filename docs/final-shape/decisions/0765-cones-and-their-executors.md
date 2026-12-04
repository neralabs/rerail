# 0765: Cones, and executors that make them

Status: accepted (2026-12-03).

The rules' reference graph (python/references.rerail over scopes, names and imports) costs more CPU than W's Rust
on the dead-code program: on the data-layer repository's one-chunk run, its strata took 90 s of the run's 139.5 s of
samples, W's run none of them. The two make the same graph, but they agree only there: inside, the rules keep
scopes.rerail's may-precise LEGB and doc-keyed symbol relations, W's Rust Ruff's order-based scope table and resolved
names. No W function makes a part of the rules' graph, so a part of it is made faster by Rust that implements those
rules exactly, part by part, with the rules kept as its definition and its tests' oracle.

## Cones

A program's **cone** of exits E (`program_image::cones`, `Graph::cone_of`) is every derived relation that reaches
E and reaches nothing that leaves the program but through E. Nothing outside it reads a relation of it but its
exits, so it can be made as one unit, and its other relations need never be made: no rows, no symbols interned, no
store entries. It is convex by construction.

The analysis is the program's, shared (`Graph::of`): its strata's read graph (natives' reads included), what leaves
it (its outputs, and what a caller names), and three proposals, each checked by `cone_of`:

- each relation's subtree of the post-dominator tree (the cone of one exit);
- children of one post-dominator whose subtrees read each other (a cone of several exits read by the same reader);
- each library module's relations that other modules read or that leave (a cone whose exits have different
  readers: scopes.rerail's, read across the reference graph's per-file part).

Each cone lists its exits, inputs (derived relations outside it that it reads) and bases, the smallest cone holding
it (`parent`), and the cones it reads exits of (`Call`). `RERAIL_CONES_REPORT=FILE` writes a run's table, before the
stage cut.

A cone's **key** digests its relations by name and their rules as written: each rule's text (`show_rule`) with the
split's id-range guards (`$d < 1610612736`) dropped and its body's literals sorted (`cones::canonical`). The same
rules give the same key in every program; the guards differed between two programs holding the same cone.

## Executors

An **executor** (`facts::vtab::syntax::cones::Executor`) makes a cone's exits in Rust. It names its key, the exits it
can make (with their column types), the relations it reads as rows (`reads`), those it answers from the tape itself
(`tape`, e.g. `kind`), and the executors whose values it reads (`calls`). It runs once a batch (`run`, its value kept
on the `Batch`), and each exit's rows are read off that value (`rows`). Each exit is a Rust form, `cone.NAME.EXIT`
(`forms::form`), so the planner, the Forms pass and the run take it as any form.

The **swap** (`corpus::swap_cones`), after the run's options and `.references` are stated: for each registered
executor, those with no calls first,

1. its cone is drawn with what it reads as rows, what it answers from the tape, and the exits of executors already
   matched as inputs (`Graph::taking`): what it does not make is not in its cone;
2. the cone's key must be the executor's, else the cone runs by its rules (with `RERAIL_CONES_REPORT` set, the
   cone, its key and its rules are written, to pin a key);
3. every matched cone's relations lose their rules, but for its exits that a rule left reads, or that leave the
   program: each of those is a `.form`. An exit read only by an executor that calls it is not made as rows: the
   caller reads the callee's value (`ExecCall::value`), typed, made once a batch for both.

`RERAIL_CONES=rules` runs every cone by its rules. The stage cut kept in the store (decision 0764) is keyed by the
swap too: `RERAIL_CONES` and each registered executor's name, version and key.

Executors are Rust written to the rules for now. Generating an executor from its cone's rules is the later step this
interface is shaped for: its inputs, exits and key are the cone's.

## The first executor: `python.look`

The samples (`work.tsv`, one-chunk run) put scopes.rerail's module cone (71 relations, 11 exits) at 24.0 s, and its
`look` sub-cone at 16.2 s. `python.look` makes `look` with `walk`, `bound_in`, `scope_up`, the class-body cases
(`cls_read`, `cls_early`, `cls_late`), the global ones (`gbind`, `gbefore`), `otgt`, `ibind` and `lscope`: twelve
relations, from fourteen read as rows (`wstart`, the bindings, `nameref`, `tp_ref`) and the tape's kinds, texts and
nesting. `wstart` is read as rows: its cone holds the string annotations' guest parse, which stays rules until it has
an executor of its own.

Measured (the dead-code program over the data-layer repository, an x86_64 Linux host, release, three cold rounds of
each mode alternated; `work.tsv` samples; rounds within 0.3 s of each other):

| | wall | samples | `look`'s cone |
|---|---|---|---|
| `RERAIL_CONES=rules` | 25.1 s | 116.9 s | 5.85 s (`wstart` made inside its stratum) |
| `python.look` | 23.1 s | 111.3 s | 1.35 s (0.78 s the executor, 0.57 s `wstart`'s own stratum) |

The findings are the same (14,668 in every round). The cone costs 4.3 times less; the run 5.6 s of samples (4.8 %) and
2.0 s of wall (8 %). It saved less than the 16.2 s the cone was chosen by, for these reasons:

- that figure was an earlier engine's, for the 27 relations of `look`'s whole cone, `wstart` and the string
  annotations' guest parse included (9.5 s today); the executor's twelve relations cost 8.7 s then, 5.9 s today;
- the rules made `walk` and the other internal relations inside `look`'s stratum: not making them saved what they
  cost there (1.6 s), not a stratum or store entry each;
- the executor's first version placed a cell on the tape at every step of every walk (8.8 million placements, about
  120 ns each) and built each document's nearest-scope array whole: 1.58 s. Each scope is now placed once a batch
  (about 1,000 a batch), and its `scope_up` climbs its parents: 0.78 s.

The run is flat: 68 s of its samples in strata, 48 s outside them (documents made, parsed, waited for, statistics).
The reference graph's per-file part (the group of exits under `rf_target`, 250 relations) is 46 s of the strata,
scopes.rerail's module cone 18 s of that; no other cone in it costs over 6.4 s. An executor saves what its cone
costs, less its own cost: a sub-cone at a time is a few per cent of the run each, and the reference graph made by
executors, at this one's ratio, about a third of it.

Tests (rerail-boot, `tests::reference_tests`):

- `a_cone_with_an_executors_key_is_made_by_the_executor`: a toy executor's cone is swapped, its internal relations
  have no rules, and the outputs are the rules' run's;
- `the_look_executor_makes_the_rules_rows`: `look`'s rows by the executor and by the rules are equal on files with
  each case its rules tell apart, and the cone has the pinned key;
- `the_reference_graph_is_the_same_with_the_look_executor`: under `internal_dead_code`'s policy;
- `the_dead_code_programs_cones_hold_scopes_as_one_module`, and rerail-tests-rr's
  `a_programs_cones_are_found_by_their_exits`, for the analysis.

Relax's std gained the x86 integer intrinsics the engine's kernels use (`scripts/dev/relax/std.patch`), so these run
under Relax on an x86_64 Linux host.
