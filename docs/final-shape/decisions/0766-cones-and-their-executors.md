# 0766: Cones, and executors that make them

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

Each relation's **digest** (`Graph::digest`) is its content, not its names: its rules' texts (`show_rule`) with the
split's id-range guards (`$d < 1610612736`) dropped and its body's literals sorted (`cones::canonical`), its own name
as `rr_self`, each derived relation it reads outside its recursive component as that relation's digest (`rr_d…`), and
the literals sorted again under those names; a relation with no rules is its name. Components are digested in
dependency order, over the whole program, whatever an executor takes. The same rules give the same digest in every
program:

- the guards differed between two programs holding the same cone;
- a program holding two identical relations merges them (`MergeIdentical`) under one name: the dead-code program's
  python.refs `rf_start` is its `start`, read so by every reader, and a digest by name matched none of python.refs'
  cones there. Names left in, a read's new name also moved it in the sorted body;
- a stage's copy (`staged_<hash>__NAME`) is the relation it copies: the stage cut records each copy's relation's digest
  in the program reading it (setting `cone_copy_digest`, `cones::COPY_DIGEST`), and the copy digests as that;
- an executor's reads are its inputs however the program makes them: in the swap's graph they digest by their name
  (`Graph::taking_named`), as do their copies. `rf_module_alias`, derived across files in one program and a copy in
  another, gave python.refs' readers of it two digests.

## Executors

An **executor** (`facts::vtab::syntax::cones::Executor`) makes a cone's exits in Rust. It names the relations whose
rules it makes, each with its digest (`relations`), the exits it can make (with their column types), the relations it
reads as rows (`reads`), those it answers from the tape itself (`tape`, e.g. `kind`), and the executors whose values
it reads (`calls`). It runs once a batch (`run`, its value kept on the `Batch`), and each exit's rows are read off
that value (`rows`). Each exit is a Rust form, `cone.NAME.EXIT` (`forms::form`), so the planner, the Forms pass and
the run take it as any form.

The **swap** (`corpus::swap_cones`) runs on each program the stage cut makes (decision 0764), after the run's options
and `.references` are stated: for each registered executor, those with no calls first,

1. its cone is drawn with what it reads as rows, what it answers from the tape, and the exits of executors already
   matched as inputs (`Graph::taking`): what it does not make is not in its cone. A read the program derives from the
   executor's own relations is no input there: `rf_module_alias`, made across files from python.refs'
   `rf_member_import` in the stage that makes it, reads the cone. Cut there, the exits it reads looked unread, and the
   cone took their inputs in and dropped their rules;
2. every relation of the cone must be in the executor's table with an equal digest, else the cone runs by its rules
   (with `RERAIL_CONES_REPORT` set, the cone, its relations' digests and its rules are written, to pin a table). A
   stage holds some of an executor's relations; matching by relation, one table serves every stage;
3. a cone input that is one of the executor's relations by digest (`start`, which other rules read too) is no read: it
   makes it itself. Any other input it does not read refuses the cone: the exits need what it would not have;
4. its reads are resolved against the cone's inputs and bases, and those of the executors it calls: by name, or by a
   stage's copy (`staged_…__NAME`). One no cone reaches here is not given (`ExecCall::read_opt` is `None`): what
   reads it is not made here;
5. every matched cone's relations lose their rules (and any `.form` of theirs), but for its exits that a rule left
   reads, or that leave the program: each of those is a `.form`, with the reads it is given. An exit read only by an
   executor that calls it is not made as rows: the caller reads the callee's value (`ExecCall::value`), typed.

A value is kept for the run (`cones::held`), not on one program's batch: each program the stage cut makes runs over
batches of its own, and three stages each holding part of python.refs' cone made its value three times a batch (19.2 s
of the executors' 24.4 s, measured below). A value is found by its executor, the atom table its symbols are of, the
batch's documents as they are (key, digest, path, tag: `made::same_input`), and its reads, each by name and the digest
of its rows: a value made with reads that hold every one given here alike is this one, as a read not given here is one
no exit made here needs. At most 4096 are kept, the least lately used dropped first. So the swap gives each read the
program holds as a base relation (`references_sibling`, `tape_error`), though no exit made here needs it: the first
stage's value then serves every stage. A read made across files from the executor's own exits (`rf_module_alias`, from
python.refs' `rf_member_import`) exists only in later stages; what reads it is an executor of its own that calls the
first (python.aliases), so the first's value is one.

An exit keyed by its document (`rf_doc_name(d: doc, n)`) is a base relation once swapped. The file-local split places a
Rust form's relation by its `doc` columns (`file_local::formed_docs`), as the rules' relation was placed; without
them it was taken for the run's, no document's, and its per-file readers broke rule 3 (RR323).

`RERAIL_CONES=rules` runs every cone by its rules. The stage cut kept in the store (decision 0764) is keyed by the
swap too: `RERAIL_CONES` and each registered executor's name, version and relation table.

Executors are Rust written to the rules for now. Generating an executor from its cone's rules is the later step this
interface is shaped for: its inputs, exits and relations are the cone's.

## The executors

`python.scopes` (P1) makes all of python/scopes.rerail's module cone (64 relations, 11 exits: `nameref`, `param`,
`param_list`, `defn`, `asg`, `tp_ref`, `bind_only`, `look`, `binding`, `del_site`, `del_unbinds`). Its value is each
document's rows in local ids. It replaced `python.look` (below), which made `look`'s sub-cone alone.

`python.refs` (P3) makes the reference graph's per-file part: python/references.rerail's and references-defs.rerail's
per-file relations (143), with 27 exits that the cross-file rules read (`rf_ref_sym`, `rf_member_import`,
`rf_named_sym`, ...) and `reference_def`. It calls python.scopes and reads its value, not its rows: none of
python.scopes' exits is made as rows where python.refs is matched. It reads `doc`, the imports' `import_alias`,
`builtin`, `guest_of`, `unpackaged`, `tape_error` and the `references` setting's relations.

`python.aliases` makes `rf_alias_target`, `rf_aliased` and `rf_binder`, the three of the per-file part that read
`rf_module_alias` (made across files from python.refs' `rf_member_import`, so only in a later stage). It calls
python.refs and reads its value: `rf_member_import`'s rows, and the parts of `rf_aliased` and `rf_binder` that do not
read `rf_module_alias`, which python.refs keeps in its value and does not exit.

Measured (the dead-code program over the data-layer repository, an arm64 Linux host, release, ten big cores, three
cold rounds of each mode alternated, load 6-9; `work.tsv` samples; findings, `reference_edge` and `reference_open`
identical in every run, 14,668 findings):

| | wall | samples | P1 + P3 | peak memory |
|---|---|---|---|---|
| rules | 26.6, 28.6, 39.1 s | 104.1, 103.6, 108.1 s | 41.6 s (rules) | 4.46-4.57 GB |
| executors | 16.2, 18.9, 18.6 s | 53.1, 53.0, 54.5 s | 8.2 s (executors) + 1.1 s (rules left) | 3.30-3.34 GB |

Before the values were kept for the run, the executors' samples were 68.6-69.2 s: python.refs' value made three times a
batch, python.scopes' three. The strata outside P1 and P3 are 20-21 s in both modes; outside strata, 23.5 s against
39.9 s, as the rules' run interns and stores the cone's internal relations' rows.

`python.links` makes the reference graph's cross-file part: references.rerail's "across files" and "the graph" sections
(74 relations: the classes' orders, the names' chains, `rf_target`, `rf_open` and the `rr_any_*` projections of their
reads), exits `reference_edge` and `reference_open`, and the chains (`rf_want`, `rf_link_via`, `rf_hit`, ...) where a
later stage reads them. It is the first cross-file executor (`Executor::cross`): it runs in the run's cross part over
no batch, reads every file's rows of python.refs' and python.aliases' exits and the cross part's staged relations a
stage before made, and makes one value a run (`forms::CrossFormCall::values`, kept in the planner's `Run` and shared
with its strands), each exit's rows read off it. Each relation is computed as its rules state it, over symbols' texts
(routes are the shortlex least, `split_dot` splits at the last dot, a symbol comparison is of texts).

Composing it took three changes to the swap, each found by a wrong run:

- executors are matched in dependency order: a callee before its callers, and the maker of an exit before an executor
  that reads it as rows. Matched first, python.links took the rules that read python.refs' exits, and python.refs'
  cone, found from what reads its exits, shrank to `reference_def`: the exits' rules were left in the program, reading
  relations no longer made (RR323);
- an exit another matched executor's form reads is made as rows: the swap had counted only rules' and the program's
  natives' reads, so python.refs' exits read by python.links alone were taken as read by value and dropped (python.links
  read them empty);
- a cross-file executor's exits are declared `cross_file`: a relation made by a form from per-file relations alone is
  placed by the split in each chunk, so python.links ran 65 times, each over one chunk's files (75,059 edges of
  182,626). The test runs in chunks of a file each, so an exit made per chunk differs from the rules'.

Measured as above (load 1-8), with python.links:

| | wall | samples | peak memory |
|---|---|---|---|
| rules | 26.9, 31.6, 26.6 s | 102.7, 105.2, 103.1 s | 4.43-4.68 GB |
| executors | 15.9, 24.4, 16.0 s | 46.0, 50.7, 46.2 s | 2.87-2.97 GB |

182,626 edges and 14,668 findings in both modes. python.links' value is 0.76 s of samples, once a run; the cross part's
rules it replaces were 6.8 s. The executors' run was 53.0-54.5 s before it: the other strata are 14.6 s (from 20-21 s),
outside strata 22.2 s (from 23.5 s). The second executors' round's wall (24.4 s, at the same CPU) is the host's.

The imports' cone is made by python.scopes: `impmod` (a document's module imports) and `import_alias` (each import
binding's module, name and alias, a relative one's base by `pkg_up` from the document's `pkg` rows) are two more of its
exits, and python.refs reads `import_alias` from python.scopes' value rather than as rows. Its scopes' `with_module` and
`site_of` come from the document's own rows. Every table is repinned (scopes 69, refs 144, aliases 3, links 185 pins).
Over the dead-code program's corpus both modes give 182,626 edges and 14,668 findings, none apart.

Done when the dead-code program's reference cone is all executors, and `reference_edge` / `reference_at` are its only
rows: the annotations' (1.2 s) and the modules' and `public` cones (about 4 s) are
next.

## The first executor: `python.look` (replaced by python.scopes)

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

- `a_cone_of_an_executors_relations_is_made_by_the_executor`: a toy executor's cone (its table from the program's
  digests) is swapped, its internal relations have no rules, and the outputs are the rules' run's;
- `the_scopes_executor_makes_its_cones_exits_and_the_graph`: under `internal_dead_code`'s policy, on files with each
  case the rules tell apart, both executors run, no cone is reported as another's, and python.scopes' 11 exits,
  python.refs' 30, `rf_module_alias`, `reference_edge` and `reference_open` equal the rules' rows;
- `the_dead_code_programs_cones_hold_scopes_as_one_module`, and rerail-tests-rr's
  `a_programs_cones_are_found_by_their_exits`, for the analysis.

Relax's std gained the x86 integer intrinsics the engine's kernels use (`scripts/dev/relax/std.patch`), so these run
under Relax on an x86_64 Linux host.
