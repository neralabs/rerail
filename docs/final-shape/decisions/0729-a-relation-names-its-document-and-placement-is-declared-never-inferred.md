# 0729. A relation names its document, and placement is declared, never inferred

Status: decided (2026-11-28), by the user, on the pages "Crossing Rules After 0727" and "Explicit Documents": "I
would prefer that we require a document type on the rules and make them simple than have an ever-expanding list of
requirements. Explicit is better than implicit", then "that makes a lot of sense. I want this to be encoded as hard
rules, if we need to fix our rules, we need to fix our rules. I agree we need to lock it down with .rerail rules that
we can run over the file". Being built. It amends 0652 (placement), and retires the inference of 0052/0290/0680 §3–4
(located forms, moved unions, relays and read-backs), 0676's keyed-family proofs and 0686 (flags applied last), as
each step below removes them.

## Intro

The split decides from each rule's body whether its relation belongs to one file, and repairs what it cannot prove:
a located form built six ways (`Doc::{Var, Unnamed, Through, ByPath, Wild, Twin}`), relays, read-backs, unions moved
to the cross part. Every new shape of rule has added a case. After 0727 two cases contradicted it outright:

- `asked_at`'s located form was built in the cross part by a `doc` join on the path (`ByPath`), so the cross part read
  a base relation, where `imp`'s own form named the document already.
- `pairs(v, t) :- value_type(v, t)`: a union of a base relation whose rows name no document, which 0680 §3 moves to the
  cross part and 0727 §2 forbids it to read.

The sibling lines met the same gap: 0710 replaced the split's lists of relations by `.decl` qualifiers; 0725's
callables require a column that names the file; RR303 guesses a document key from a column's name (`d`, `doc`,
`document`). The type was missing.

## Decision

### 1. What a document is

- **Its identity is its path** (for a guest, its host's path and the guest's node path, 0722). The document key is
  a function of that alone. It never changes on an edit; a rename is a removal and an addition.
- **Its version is its content's hash**, with the program and the settings it read: the per-file memo's key (0146,
  0063, 0665). It decides whether a file's rules run again, and is held in no row.
- **Its names** (a Python module, a resolved import) are facts its language derives, as relations of the language's
  library. The core names no language (0710).

### 2. The rules (hard: a program that breaks one is refused at load, naming the rule and the rewrite)

1. **`doc` is a column type.** `.type doc <: number`. A `doc` column holds document keys: a variable in one is bound
   by a `doc` column (core's `doc`, `docof`, a relation's declared `doc` column) or by `@doc`, and stands in no
   column of another type but `number`.
2. **A per-file rule is evaluated over one document.** A relation not declared `cross_file` is per file: each of its
   rules joins one document's rows, by construction (the engine keys a chunk's joins by the document, or runs a
   document at a time). Nothing is inferred and nothing is moved. `e(x, y) :- s(x), s(y)` is a pair in one file; a
   pair across files is a `cross_file` relation.
3. **A relation spans files only if declared `cross_file`.** No relation becomes cross-file by reading one. A
   `cross_file` relation's rules read `cross_file` relations, per-file relations that declare a `doc` column, run
   constants and earlier phases' exports. Never a base relation (0727 §2), never a per-file relation without a `doc`
   column, and no `cross_file` relation declares a `node`, `line`, `match`, `token` or `place` column (0677, 0727 §1).
4. **A per-file rule reads cross-file rows only through a declared route.** A `.keyed` setting, an earlier phase's
   `.export`, or a `cross_file` relation declared `staged` (0709, which inferred staging from column types, becomes
   a qualifier). Any other read of a `cross_file` relation by a per-file rule is refused.

### 3. Checked by rules over the rule files

`packs/rr/rr-document-columns.rerail` finds each break of rules 3 and 4 in a `.rerail` file without running it, as
`rr-cross-part-reads-a-base-relation.rerail` (RR301) does for 0727's base relations:

- RR320: a cross-file relation's rule reads a per-file relation that names no document (no `doc` column).
- RR321: a cross-file relation declares a place column (`node`, `line`, `match`, `token`, `place`).
- RR322: a per-file relation's rule reads a cross-file relation that is not `staged`.

A rule is the cross part's when its head is declared `cross_file` and not `staged`. A `staged` relation is made by a
stage before the program (0709), and its readers read it as an input: its rules that read a cross-file relation are
the stage's cross part, checked as the cross part's are (RR320, RR301), and its others are a union of each
document's rows. A file sees the declarations of what it `#include`s and of
the programs that include it; a scratch tree (`tmp/`, `target/`) is no program. Rule 1 (what binds a `doc`
variable) is a type check of the lowering, not a rule over the text. Tests run them over their own bad examples,
every rule file of the repository and every program in the tests' sources; each must find nothing once the rewrite
is done. The engine's load check is the same rules, and it refuses.

### 4. What it removes

Location inference for placement, keyed-family proofs (0676), the six located forms, relays and read-backs, moved
unions, the output exception, a rank's located reads, covered-view relays (0708), flags applied last (0686: a staged
flag is read per file), RR303's guess by name. Pushing one-document joins into chunks stays, keyed by the `doc`
column; staging and probes stay; the node and base-relation checks stay, as checks of declared types.

## Steps

1. The `doc` type and the rr rules, reporting; the tests' bad examples. The rule files' and the tests' findings
   counted: the size of the rewrite.
2. The rule files and the tests' programs rewritten until the rules find nothing; the tests then require nothing.
3. The engine refuses at load what the rules find (rules 1, 3, 4), and evaluates per-file rules over one document
   (rule 2).
4. The split reads placement from the declarations; the inference and the repairs of §4 are deleted.
5. The document key made a function of the path, and a guest's key of its host's path and node path. The user
   (2026-11-28), asked how, since a key is 30 bits (a node id is `key << 32 | index`) and path hashes collide (about
   a 4% chance of one in the 9,010-file repository, certain at 100k files): "Keep probing, sorted". A key is its
   path's hash; on a collision the paths that share it probe to the next free key in sorted path order, so a key
   changes only when a path hashing to the same key is added or removed, never with the order a run lists them.

`packs/data-layer/upstream` is another repository's rule files. The user (2026-11-28), asked whether the load check
refuses them, rewrites them or warns: "Rewrite upstream's files". They are rewritten to the rules in step 2, as the
repository's were, and the check has no exemption.

## Built

- Step 1: the `doc` type and the lints (RR320–RR322 in `rr-document-columns`, RR301 in
  `rr-cross-part-reads-a-base-relation`), with their own tests' bad examples.
- Step 2: the repository's rule files and every program in the tests' sources keep the rules: the four tree tests
  (`no_rule_file_*`, `no_test_program_*`) pass, over `packs/data-layer/upstream` too (its two programs of 34
  findings: `rf_imported` staged, `rf_own_fn` joining per-file relations that name their documents).
- Step 3, rule 4 in the engine: a relation declared `staged` is a stage's, whatever document columns it holds
  (`later(d: doc, t)`), and one declared `cross_file staged` too (cross-file in its stage); a staged flag is not
  applied last (0686). 0494's R4–R7, rewritten to these rules, pass with no base relation read in the cross part.
- Step 3, rules 3 and 4 refused at load (`rr::document_rules`, beside `place_type`'s rule 1): what the lints find in
  a rule file, the engine refuses in a program, each break by its code, its relation and the rewrite
  (`the_engine_refuses_at_load_what_decision_0729s_lints_find`). It reads a module's includes held once by their
  columns and qualifiers, as the lowering seeds them; a `.callable` relation is a route, as a staged one is. A
  printed program keeps its `doc` columns (`doc_column`, beside `tape_column`), so a handed or combined program loads
  again. The check found what the lints could not see: programs put together from pieces (`format!`), a library's
  relation derived in another file (`c_tu`, `py_module_path`, `handed_obj`, now `staged`), and programs in T's shape
  that declare the engine's facts as their own inputs. The lints read the last two now too (`dc_rows` by the
  declaring program; a base relation is one the program does not derive), and `.callable`. T's `.rdl` forms of
  `calls`, `calls_rust` and `workload` cross files by nodes and are refused.
  Rule 2 was built after, with step 4 (below).
- Rule 2 and step 4, together (each needs the other: a per-file rule over one document is what lets the split stop
  inferring where rows lie).
  - Rule 2, `preparation::doc_key` (`DocKey`): each per-file relation whose rows come from documents is derived as
    `R_rr_dk(rr_dk, …)`, its rows led by their document; in each of its rules every keyed atom (positive, negated or
    aggregated) is read at that one document, and each group of document facts joined by their places is tied to
    it once (`docof(n, rr_dk)`, or the relation's own `doc` column). A rule that binds no document reads
    `doc(rr_dk, _, _)`: its rows are each document's. A relation read by name from outside the rules keeps
    `R(cols) :- R_rr_dk(_, cols)`. Not keyed: `cross_file`, `staged` and read-located relations, views, and a
    relation whose rule reads a staged one (its route).
  - The library and the tests' programs kept to it, where a per-file rule had joined two files' rows and relied on
    the inference to move it: `python/references.rerail` (its per-file relations of names declare their `doc`
    column; their cross-file readers read them at `_`), core's `reference_edge` and `reference_open` (`cross_file
    staged`), `versioned-merged-identity`'s `vmi_seen` (`cross_file staged`: its finding binds no document), and the
    tests' `st_edge`, `st_link`, `st_open_name`, the stubs test's `want` and `modpath`.
  - Step 4, the split (`on_version::split`) reads placement: a relation is per-file unless declared `cross_file` or
    read-located, a request (asked in the cross part's fixpoint, 0065 §2a), lowered from a `cross_file` one, a
    cross-file native, stated, or reading a base relation of no location; a reader of a cross-file relation is
    cross-file. `MoveCrossFile`, `flags_last` and `Locate`'s moves are deleted. A relation declared
    `staged` is staged as declared: staging never gives it back to the split. One no stage made (a phase of rounds,
    a refused stage) is the union of every file's rows: its readers are the cross part's (`tsx_names`'
    `resolve_base`, read by a file rebuilt alone).
  - What the deletion exposed, fixed where it was: a push of a join tied only by a value between two files' rows
    (`key(q) :- imp(_, q), defined(_, q)`), which no later split caught; node groups of one document joined by a
    value are one group (`a_cross_file_join_by_a_value_pushes_each_files_part`, the triangle test); a deferred
    demand's tie of a document column, written `@doc(rr_dk)` (a document read as a node, so the demand asked for no
    row and `!rf_object(i)` held for every name), now `rr_dk = @doc(i)`.
  - `ordering_nodes_follows_preorder_across_granules` and the phases tests pass; the targeted set (the split's,
    phases', corpus', rr's and the stage tests, 161) passes but `a_finding_s_places_moved_are_maintained`, red as on
    HEAD. Left: inference that remains in the split's own causes (a relation reading a base relation of no
    location; `run_output`, an output whose rows read no document's), staging's undeclared candidates (relations of
    names it may take and give back), RR303 (a per-file rule joining two documents, the lint), and RR320's read
    through a lowered request.
- Step 5, a file's key (`memo::doc_keys`): its path's hash whatever the run's other paths and their order; of paths
  of one hash the least keeps it and the others probe, in path order, to keys no path hashes to
  (`colliding_paths_are_keyed_in_path_order`). A program a file holds is keyed by its host's path and its host
  node's path (`Numbering::node_path`, `DocPaths::spelled`: the base's text and steps, no run's atom), where it was
  keyed by the node's id, which an edit above it in its granule moved (`an_edit_above_a_program_keeps_its_key`). A
  tape value stays keyed by its text; a host whose ids are not by definition keeps the id.
