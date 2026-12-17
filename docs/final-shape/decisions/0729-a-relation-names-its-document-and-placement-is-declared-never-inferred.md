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
  printed program keeps its `doc` columns (`column_type`, beside `tape_column`), so a handed or combined program loads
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
    relation with a rule that reads a staged one (its route) and binds no document by a document's facts; one whose
    rule binds its document (`limit(d, x) :- doc(d, "b.py", _), web_lim(x)`) is keyed.
  - In a policy's findings' cone (what the checks of unplaced findings read, decision 0431 R9: every finding and
    what it reads), only one shape is keyed: a placeless relation (no place or `doc` column) with a rule that binds
    a document and reads a placeless relation sharing no variable with what binds it, as `seen(d: number, x) :-
    doc(d, _, _), local_def(x)` reads `local_def`. The reader, the read relation and the placeless relations that
    one reads are keyed (unless a rule of theirs reads two documents as written: two groups of document facts that
    no place or document variable joins, or a link to another document), so `seen` reads `local_def` at `d`,
    where unkeyed it read every file its chunk held. Everything else in the cone stays unkeyed, as written: a join
    of placeless relations by a value (`foreign(x, p) :- calls(x, p), defs(m, x), m != p`, decision 0677's
    questions of other files by symbol, as the pytest, SQLAlchemy and Django packs' cross-file rules ask), a finding
    or a relation with a place or `doc` column (`seen(d: doc, x)`) that reads `local_def`, and a rule written across
    documents (`SeesA(n) :- kind(n, "program"), doc(d, "a.ts", _), src_line(d, 1, _)`, which keeps its matches in
    every file). Those read the rows their chunk holds.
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
    HEAD. Left then, built since (next item): inference in the split's own causes, staging's undeclared candidates,
    RR303, and RR320's read through a lowered request.
- The four left of rule 2 and step 4:
  - The split infers nothing (`on_version::split`): a per-file relation reading the run's relation of no document,
    and a per-file output whose rows read none, are refused (RR323), never moved. Such outputs in the repository's
    and the tests' programs are declared `cross_file` (the tool-call findings, `dfs_first`'s searches, `n_loaded`,
    `total` as the sum of each file's count).
  - Staging takes the relations declared `staged` and nothing else (`FileLocal::staging`); one no stage can make is
    the union of every file's rows, its readers cross-file. A stage is one program run before the program: a staged
    relation reading a per-file relation the stage does not take, that reads one it makes, is refused. RR325: a
    relation declared `staged` that reads a document's rows, in a program that derives `load`, is refused (its stage
    runs before any document is loaded). A stage reading a guest holds the guest requests, and the program keeps its
    own (`phases::still_read`, the `DEMANDS`): a context's roots, read through no staged rule, asked no guest.
  - RR303, in the engine (`rr::document_rules`) and the lint (`rr-document-columns`): a per-file relation naming two
    documents by `doc` columns no place ties. The lint follows links (a guest's node is its host's document).
    `vmi_seen`'s shape (a per-file rule joining a file's rows with every file's) is rewritten in
    `versioned-merged-identity` (`vmi_caller_at`, `vmi_graph_at` by document; `vmi_report_path`, `vmi_in_graph`
    `cross_file staged`), and `text_contract_has_cls` and `spta_rc_union` upstream are `cross_file staged` (negated
    by findings that bind no document, RR324).
  - RR320 reads through a lowered request: the helpers a cross head reads (`rr_h_*`, `rr_demand_*`) are the cross
    part's, so a cross-file rule's read of a per-file relation through its aggregate's helper is checked, and the
    helper is not a per-file relation RR320 or RR322 flags. The graph searches (`dfs_first`, `dfs_first_memo`) are no
    document's relations in both lints and in RR301's.
  - `doc_key` follows a guest's nodes through `nearest`, and reads a keyed atom whose every place is another
    document's at any document (`Ties::apart`): a guest's rows are keyed by the host that holds them.
  - Programs kept to the rules: `tape_at`, `pt_tm_file_path`, `dc_lib_defined`, the tests' listing (`defined(d:
    doc, x)`, `listed` `cross_file`), `slot`'s rank (`fmt_field` `cross_file`), the asked reader (`answered`,
    `asks`), the staged guest test (`inner` declared `staged`; with no annotation context, since under 0597 step 4 a
    host rule's reads of a context's guest are bounded to the host's).
- The tests left red, fixed:
  - A constant world request is a rule (`rr::lower`'s `world_demand`): `dir_entry("sub", n, 0)` asks with
    `rr_dir_req(k) :- k = "sub"`, as a computed key asks. Stated as a fact, no rule derived the request, and each
    check of what derives one (`answers::cone`, a part's answers in `PartOf`, its asked record) left it out: the cone
    was empty, and the cross part's first run planned `listed` with `dir_entry` unanswered ("no statistics for
    dir_entry.c0"; `an_unchanged_constant_directory_listing_is_no_change_of_the_cross_part`).
  - A view of an input held in place (`Run::input_view`) keeps its input bound to the view's last reader, as a SQL
    view does (`last_reads` over the held views): `def_line` was let go after the view's own stratum, so the
    maintained stratum that read `rr_any_def_line_1_2_rr_dk` measured its rows now as none, and an edit of 84 rows
    of 542 reached "all" of them (0090 §4). `a_finding_s_places_moved_are_maintained` is kept to rule 4: the places
    cross as each document's lines (`def_line(d, q, l)`), `used` is `cross_file staged`, `placed` `cross_file`.
  - The text pass reads a typed read by its node read's counterpart (`facts::core::counterpart`): `line_text(s, t)`
    of a line is read off the source as `text` of a line was (0353 row 7); matched by its own name it made rows
    (`text_of_a_bound_node_is_read_in_place`, written with 0724's readers).
  - `within_pairs_in_batches_give_each_pairs_rows`: `held_in`'s candidates inlined in its per-file rule, it is
    planned as `within`'s walk from the bound function, and `held_out_rr_dk` was placed on the device, so the CPU
    walk asked no pair. The test keeps its strata off the device (`RERAIL_DEVICE_JOINS=off`), and each function has
    four parameters, so `held_out` asks 500 pairs.
  - A pass relation reading a stage's export is not its tape's (`preparation::kept::tape_local`): with `defined`
    declared `cross_file staged`, a context's `resolved(x) :- …, defined(x)` read `staged_…__defined`, an input the
    program does not derive, and was taken as a function of the annotation's text (0597 rule 8), its row kept under
    the text after the class it named was renamed, in the session and in a full run on the same store. An earlier
    phase's export, the runner's inputs and a setting are the run's rows, never a tape's
    (`a_contexts_staged_read_is_made_again_on_an_edit`).
- Step 5, a file's key (`memo::doc_keys`): its path's hash whatever the run's other paths and their order; of paths
  of one hash the least keeps it and the others probe, in path order, to keys no path hashes to
  (`colliding_paths_are_keyed_in_path_order`). A program a file holds is keyed by its host's path and its host
  node's path (`Numbering::node_path`, `DocPaths::spelled`: the base's text and steps, no run's atom), where it was
  keyed by the node's id, which an edit above it in its granule moved (`an_edit_above_a_program_keeps_its_key`). A
  tape value stays keyed by its text; a host whose ids are not by definition keeps the id.
- Rule 2 over a guest's places: a keyed relation's column that holds another document's place in every rule of it
  (a guest's node, reached through a link) is that document's to a reader asking its document (`docof(m, a)`), as
  the link itself is (`doc_key::far_columns`). `ann_at(x, a) :- ann_node(m, x), docof(m, a)` was tied to the host's
  key and made no row (`a_file_read_from_the_memo_has_its_tape_values_for_a_cross_file_rule`).
- The data layer over 50 files (2026-11-29), with the engine implementing the programs that keep the rules, not the
  rules bent to it:
  - Stages in layers. "A stage is one program" (step 3) holds per stage: a staged relation whose cone holds a
    per-file relation reading another staged one (`la_over` over `la_hit`, the lists over their payloads) is made by
    a later stage, cut from the program the earlier one left (`corpus::prepare`'s loop over `phases::stage`), each
    file's rule reading the earlier stage's export. The bindings drop in reverse (0442). A run runs each stage once
    (`phases::facts_in`): a later stage reads the earlier one as an upstream phase, and the program reads both.
  - A stage holds a native's inputs (`dfs_first_memo`'s edges, targets and roots: its reads) as a rule's reads, in
    the stage and in what the program still reads. `doc_key` keeps a native's own rule reading them by name, each
    the projection of its keyed form (`named_outside`).
  - In its stage, a `cross_file staged` relation's rules run per document unless they read a cross-file relation,
    as `rr::document_rules` and its lint place them (RR324's rewrite): the stage drops the declaration for its own
    exports, and the split places a reader of a cross-file relation in the cross part by itself.
  - `stageable` refuses a column that may hold a position (`position_columns`: a position relation's column,
    carried through positive atoms, aggregates over it and equalities into heads), not every relation with a number
    column: a count of names is staged (`ndefs`), a line is not (`plp_found`, now per file, its list reading the
    count `plp_found_n`).
  - A finding of the run (`@place` of a path, binding no document) reading the scope's drop negated writes the
    finding itself (`doc_key`'s run-level rule), its head the finding's own relation; RR324 does not refuse the
    lowering's scope drop in a lowered program printed and read again. `.violation … cross_file` declares a finding
    the run's (rule 3), in the grammar, the lean parser, the statement parser, the lowering and the load check, which
    reads a printed program's findings by their places (`rr_place_…`).
  - The rule files kept to it: `pos_any` and `pos_allow_broken` (`cross_file staged`, by name), `ca_valid`
    (`cross_file staged`), `MA033`, `EAGER_ALLOWLIST` and `FACT_EXTRACTION_FAILED` (`cross_file`), `plp_found` per
    file. RR301's lint reads a relation of core's name the program states itself as its own, as the engine does.
- RR326, a staged relation's document explicit (2026-11-30). The user: "We should require a document column, and it
  should be explicit." A `staged` relation's rule its stage runs per document (it reads a document's rows by a
  binding atom, and no cross-file relation of every file's rows nor the run's) declares a `doc` column and fills it
  from `docof` or `doc`; its readers read it at `_` where every file's rows are asked. Refused at load
  (`rr::document_rules`) and found by the lint (`staged_rows_name_no_document` in `rr-document-columns`). Not asked of
  a lifted relation, nor of a `.callable` one (answered per call from its file's own relations, it reads no `docof`).
  - A read of a `cross_file` relation with no `doc` column (every file's rows, named by no document: `pc_mans`
    through a class's bases, read by its own recursive rule) makes the clause the stage's cross part, as a read of the
    run's relations does.
  - The rewrite, over every rule file (332 rules in 49 files, `packs/data-layer/upstream` too): the column put on the
    leaf facts, staged (`tk_*`, `pt_*_l_N`, `rf_*`, `py_names`' 44 relations), and taken by the joins above them from
    the read that names the document; a relation whose clauses are some per document and some over staged or
    cross-file relations is split (`located_col_at`, `plp_shared_at`, `pos_signed_at`, `mixed_function`, `pc_mans_own`
    under `pc_mans`); a disjunction whose branches bind different documents is two rules (`touch_pair` in `eslint-yoda`).
    A phase export keeps its granule first, its `doc` column last (`struct__member(c, x, t, d)`). An input keyed by a
    path takes its document from `doc(d, p, _)` (`data_layer_module`, upstream's `text_contract_*`). `class_extends`
    is gone: its one reader reads `subclass(d, q, b)`, the same rows by document.
  - What the rewrite exposed in the stage: a rule the stage alone needs, reading a staged relation, was kept in the
    program as well, renamed and read by nothing (`pub_member`'s count helper `rr_h_agg_…`, refused as RR323);
    `phases::stage`'s loop re-adding readers of staged relations now skips the stage's own.
  - A clause that joins two documents' rows (`used(q) :- imp_at(_, q), def_at(_, q)`: two documents it ties by no
    variable), or aggregates a document's relation at `_`, is the stage's cross part as written: it names no one
    document to fill a column from. The load check, the lint (`dc_staged_two_documents`) and the stage's
    `one_document` count it alike (a read with every placing column `_` is a document of its own).
  - The engine past the stage: `existence_reads` no longer turns a read at `_` of a staged or `cross_file` relation
    into its `rr_any_` relation (keyed by document, it put `doc` in the cross part); an export of no rows reads as
    empty at any width (a per-document export of none has none); and a view its level's change does not reach is
    held in place, as one it reaches is, not derived again.
  - The test programs that made a staged relation per document with no column (24 found by
    `no_test_program_breaks_the_document_rules`, 5 built at run time) name it.
  - Planning a recheck (`a_moved_definition_costs_about_itself`): `pt_modname_t`, now the file part's, made held,
    was charged an order to probe by `m`, and the recheck, priced as one candidate, scanned it instead (26 rows
    against 4 and the order's 23). The move ran it for each of 27 candidates: 702 rows of work, the move 3.03 times
    the edit. A recheck is now priced over its candidates (`Stats::recheck_rows`, the rows its changed reads lost),
    which are in its sizes, and its kept plan is keyed at their scale (`scale`, as a part's plans are at its nodes').
    Joins' work: cold 120,717, edit 5,302, move 14,568 (HEAD: 121,830, 11,695, 19,671).
  - The tree test (`no_rule_file_breaks_the_document_rules`) finds nothing; the data layer over 50 files under
    `RERAIL_SQL_STRICT=1` exits 0 with its 48 violation rows, its output identical to HEAD's, 547.09 G instructions
    (HEAD 546.82 G).
- The reds left after the rules (tests_rr's C programs and value documents, tests_logic's oracles, the corpus's
  session tests):
  - The C programs declare their placement (`c_inc_listed cross_file`; `entered`, `seen` per document), and a
    request names its document (`rr_demand_at_doc` through `docof`).
  - A keyed form read inside another (`.form … within rel`) is read in place past its document
    (`NativeSpec::Form::within_skip`), as its reads are (`skip`): the rewrite no longer projects it.
  - `doc_key`'s ties: a keyed relation's place column read at a guest's place (another keyed read binds it there) is
    apart from the rule's document, and so is every place of a keyed read whose other places are apart or read once
    (`quoted_annotations_are_read_as_their_code`'s missing line 5).
  - The stage's `one_document` counts an existence read (`rr_any_imp_at_1(q) :- imp_at(_, q)`, `phases::ANY`) as a
    document of its own: two such reads made `used` per document, and a session evaluating only the edited file lost
    the names another file imports (`a_finding_s_places_moved_are_maintained`). Only those: counting every placeless
    derived read so kept the data layer's `bcgp_method` (`bcgp_first_def(p, …)`, tied by `doc(d, p, _)`) in the
    cross part, refused for its `doc` read (0727).
  - A session's kept inputs take every document a chunk evaluated as this run's, rows or none: a partial hit (keyed
    past its content by the stage rows its probes read) that now derives no row kept its old ones (the `wave0_*`
    cases' `a.py` finding).
  - The tests read a staged cross part's maintained strata from the phase's report
    (`an_edits_cross_part_asks_no_statistics_for_the_plans_it_keeps`).
  - tests_rr: 360 of 371 pass; the 11 red are red at HEAD. tests_corpus 336 of 336; tests_logic 245 of 251 (the 6
    red at HEAD too).
  - The data layer over 50 files under `RERAIL_SQL_STRICT=1`: exit 0, its output identical to HEAD's, 546.33 G
    instructions (HEAD 547.09 G).
  - The plp stage's rise (its rows' making 0.32 G to 2.10 G, once the stages came in layers): every stage's
    projection took the program's AST patterns and regex spans (`Projection::of_parts`), read by `versioned-table-names`
    alone. Each stage scanned every file for each span (1.1 G a stage) and matched each pattern over each document,
    and the plp stage, holding no tape of its documents, parsed every file again for it (`CoreRows::patterns`,
    `pattern_doc`: 50 parses). A projection now keeps its spans only where it reads `rx_span`, its patterns only where
    it reads `ast_match` (a match's id and a pattern's node are found only in those). The data layer: 541.76 G
    instructions, output identical.

## Each column's declared type (2026-12-02)

`doc_column` became `column_type` (`Field::ColumnTypes`): each column's declared type where the engine's names
collapse it (`rr::lower::ty`), so the program keeps a place's (`node`, `line`, `match`, `token`, `place`), a document
key's (`doc`), a `float`'s, an `unsigned`'s, a `tape`'s, a `digest`'s and a `blob`'s type, not `doc` alone. `docs` reads
its `doc` columns. A program prints each column as it was declared; only a column no declaration typed (a relation
a pass made) is printed as `place`. A corpus run records each memo relation's columns by these types, and the SQL
executor's corpus reads a value of a place or `doc` column as naming one document: a lookup on either decodes that
document's frame alone (`a_corpus_runs_memoised_rows_bind_by_name_from_their_frames`,
`a_columns_declared_type_is_the_programs_and_prints_as_declared`).

## The stage cut in one pass (2026-12-03)

The user chose, 2026-12-03, to cut a program's stage layers (rule 4) in one pass, fitted to "Cones and executors" (one
read graph, one split, a stage being the cone of its exports). Before, each layer analysed the program the last one
left from nothing: its existence reads' fixpoints, a whole split, `stageable`, a second split without its staged
relations, about 0.25 s a layer of the 50-file data layer's ~6,100 rules, the main thread's alone, before phase 1.

- **Existence reads once**, on the first layer's program: a later layer reads the earlier stages' exports, placeless
  inputs, and adds none (`RERAIL_CUT_CHECK` runs them and fails on one).
- **One program for every layer** (`FileLocal::staging_after`): a later layer stages over the first layer's program,
  the earlier layers' staged and handed-on relations derived by no rule, read as placeless inputs
  (`Program::without`), and each stage's own relations (`stage_alone`) with no rule, read by none
  (`Program::without_dropping`), as the program they left holds them. The program's rules' forms (a function of the
  version and the rule) and its column domains are made once for all layers (`Layered`).
- **A later layer's split is carried** from the last layer's (`FileLocal::in_waves_ids`, the edit's carry, seeded with
  what the last layer took and the readers' cone of it), by relation id. A cone of what the last layer took is not
  enough alone: a relation declared `staged` and made by no stage is every file's rows, so taking one moves relations
  that do not read it, and a pass reads its own relations (`rr_pass_…`) by name, outside any rule
  (`RERAIL_SPLIT_CHECK` found both); the waves find those. A relation declared `staged` whose stage was refused is
  derived again by the next layer's program and was by none of the last's: every relation the last split holds no
  place of is split again (`ById::derived`). Carried by name, each wave split every relation's columns, causes and
  places by name, about 7 ms, where a later layer's whole split is 18 ms (sampled: 148 against 124). By id
  (`ById`: every fixpoint, `run_only`, `of_run` and `one_row` among them, seeded outside the scope from the last
  split, the split by name made once, of the last wave), with the program's settings, its `staged` flags and the
  version's readers made once (`Program::made`, `Layered`): 72 samples where the whole split took 124, 9 to 53
  relations split again a layer. The whole run of the 50-file data layer is the same within noise (330.51 → 330.51
  G and 330.59 → 329.27 G instructions, two pairs).
- **The read graph is the cones' one** (`program_image::cones::Graph`, decision 0765, held by the version): its
  components, their reads (rules' and natives') and readers, what leaves the program, and each relation's rules and
  their reads, which the cut's walks read. A layer's walk of the program it leaves builds the next layer's.
- **A stage's relations alone are the internals of the cone of its exports** (`Graph::cone_leaving`), where what
  leaves is what the stage leaves the program: its exports, every relation the program keeps (a rule's or a native's,
  live or not), and the guest requests the run reads by name. It replaced the walk from the program's outputs and
  kept rules (`still_read`); under `RERAIL_CUT_CHECK` the two were compared on every stage of the data layer's 43
  programs and the stage tests, the same. An exit is a relation, not its component: a stage hands on some of
  points-to's one component (decision 0747) and holds the rest alone; by component, `cone_of` took all 48 others for
  exits.
- **The versions are built per layer** (each stage's program and the program it leaves), from the program the last
  left, so every stage's program, name, exports, probes and shares are the loop's byte for byte, and the cut's kept
  rows (`rerail/stage-cut/v1`, decision 0764) are unchanged. The user asked, 2026-12-04, to build them once. Timed
  section by section (the data layer's later layers, about 85 ms each): building them is about 11 ms a layer (the left
  program 7, its read graph 4) and the stage's program 4.5; what was a layer's cost besides its split was passes over
  the whole program, each layer: a map of every relation's rules (8 ms), the outputs' read cone walked twice, `Shape::of`
  twice (once inside `constants::foldable_of`), scans of every rule for the left program's removals, rewrites and probes,
  for the name's digest, for the program's reads and for `rules_read`. Those now ask the version's read graph
  (`cones::Graph`), which indexes each relation's rules and reads (`rules_of`, `rule_reads_of`), for the relations they
  touch: `demanded` once, `world::wanted_by`, `constants::foldable_in` (the graph's reads for `Shape`'s), the left
  program's removals by id (`Builder::remove`), `simplify::rules_read_of` over the shared relations' readers. Rules are
  taken in the version's order (ids ascend in `rules`' order), so the stages are the same byte for byte: every staging
  decision of the data layer's run the same as before (403 lines), its output the same, `RERAIL_CUT_CHECK` and
  `RERAIL_SPLIT_CHECK` passing on its 43 programs and on the stage and session tests. Later layers 80–90 ms → about
  61 ms; the cut's layers in all 613 → 496 ms of the main thread. Built once, through a view of the first program, the
  versions would save the ~11 ms a layer of their building alone, for a rewrite of `stage` and of every reader it
  calls (the fields, the callables, the guests, the folds) over the view: not done.
- **Checked:** `RERAIL_CUT_CHECK=1` (a test's switch too, `switches::set`) cuts by the loop of whole stages too, a
  kept cut read from the store compared as a made one, and fails on any difference in a layer (its
  name, exports, probes, exports read whole, shares, its program's image) or the program left. The data layer: 43
  programs, the 5-layer one included, the same, under `RERAIL_SPLIT_CHECK=1` too; the stage tests the same,
  `three_stage_layers_are_cut_in_one_pass_as_the_loop_cuts_them` and the two-layer test checking it.
  In a session too: a session's run takes its session after its phases (decision 0738, 2026-12-03); before, the
  check's slower cut let the run hold it while it waited for its phases, which waited for it.
- **Measured**, the 50-file data layer, same-time pairs against the loop: later layers 0.25 s → 0.15 s each, the cut
  1.30 s → 0.92 s of the main thread; the run 338–339 G → 331–332 G instructions; the same findings.
