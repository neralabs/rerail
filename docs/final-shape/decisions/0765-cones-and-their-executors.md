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

Measured (the dead-code program over the data-layer repository, one cold run each, an x86_64 Linux host, release;
`work.tsv` samples):

| | wall | CPU (user + sys) | samples | `look` cone's strata |
|---|---|---|---|---|
| `RERAIL_CONES=rules` | 26.6 s | 136.3 s | 132.9 s | 5.87 s |
| `python.look` | 24.7 s | 131.6 s | 127.9 s | 1.58 s (the executor) |

The findings are the same (14,668 each). The cone's strata cost 4.3 s less, the run's samples 5.0 s (3.8 %). This run
holds the cone in three programs; a fourth declares `look` but reads it nowhere, so it has no live cone and makes
nothing. The 16.2 s the one-chunk run gave the `look` cone included `wstart`'s guest parse, still rules here.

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
