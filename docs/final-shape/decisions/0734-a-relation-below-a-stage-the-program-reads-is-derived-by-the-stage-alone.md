# 0734. A relation below a stage that the program reads is derived by the stage alone

Status: decided (2026-11-29), by the user's plan for the dead-code program's stage ("fix A", option (a): the program
reads the stage's rows from its files' memo entries). It amends 0709 (a stage is cut with everything below it, and the
program left keeps its own copy of those rules).

Amended by 0747: a cross-file relation below the stage that the program reads is handed on as one of its exports.

## Intro

0709 cuts a stage from a program: the staged relations and every relation below them, run first, as a phase. The
program left keeps the rest of its rules, and with them its own copy of every rule below the stage that it reads too.
So a per-file relation such as the dead-code program's class definitions was derived twice for every file: once in the
stage's run and once in the program's. Both runs read the same documents.

This decision has the stage's run derive such a relation for the program. The stage's run holds the relation's rows
in each file's memo entry, as 0705 holds an asked phase's relations. The program's run reads those rows from the
entries, and its file-local part stops at them.

## Decision

### 1. Which relations

`phases::Staged::shared` lists the relations below the staged ones that the program left both derives and reads: a
rule of the program outside that set reads it, or the program outputs it. A relation read only by others of the set is
not listed; the program's cut never reaches it. Two more rules:

- A relation one of whose rules has an `ast` atom (`raw_class`, `raw_function`) is listed too. The program's split is
  made after the stage has run, and it may put a listed relation in its cross part (`param`, `binding`, `look`). Then
  the program's file-local part reads the relations under it, down to the matchers. Holding the matchers' readers
  keeps the program from running those matchers a second time (§4).
- A relation each rule of which reads one input alone (`kind(n, k) :- node(_, n, k, _, _)`) is not listed. It is a
  read of the tape (a view, 0353), and an entry would hold its rows a second time.

The stage's run holds a listed relation (`calls::SharedInner::held`) where all of these hold:

- its own split puts it per file, with a location column, so each row is one file's (an entry's);
- it is not one of the stage's exports, whose rows the stage's cross part may have cut to its own demand
  (`DemandExports`, `FactorizeExports`);
- its ids are the same in both runs: node and token ids are tape positions (`NodeIds::Tape`, 0724 §1) and a line's id
  its number, whatever the projection, but a match's or a place's span takes a slot among the spans its run's
  projection makes, so a relation with such a column is not held.

The program's run takes a held relation that its own split puts per file, with the same columns as in the stage's
prepared file-local part. The stage's preparation drops a column that no stage rule reads (`raw_parameter`'s `name`,
"columns no reader reads", 0098) and keeps the relation's name. Such a relation is the program's own.

### 2. When the program takes them

Only where every file has its entry: the stage's run was memoised (its memo program is then set), and none of its
chunks left its files without entries (a chunk whose rows are not attributable to its files; `complete`). Otherwise the
program takes nothing and derives every relation itself, as before this decision. The projections of the two runs need
not agree (§1's ids).

### 3. How they are read

The program's run reads each file's entry in the stage's plan for the file's content now. It reads them where its own
lookups find its entries, before its first wave (0104: no SQL inside the waves), and decodes only the taken relations
(`memo::Found::projected`). Reading the stage's space whole would be wrong: a file edited since the stage's run has its
old entries in that space beside the new one. The decoded rows are the load from disk (0353's list: not a copy). Each chunk binds a taken relation as its files' rows one after another
(`calls::Parts` over `calls::Flat`), read where they were decoded. The program's file-local part is cut at them
(`wanted_cone_keeping`): they are its inputs, and an output among them stays an output.

A stage's run that made guests (a tape value admitted in its fixpoint, or a hit whose file asked one) holds no
relation with a node column: a guest takes the next base of its host's unit (0724 §9), and the program's chunk binds
the stage's rows before its own fixpoint has made it. Decided by what the run made, not by the stage's requests: held
back for any stage with a guest request, the Python program's names were derived again and a moved definition cost
3.6 times its edit in place. A span a node column holds (a line `docof` answers) keeps its document's key, as the
chunk's own rows name it, and is bound as it is. The program's demand keeps the held relations whole
(`demand::kept_whole`): cut to the stage's own readers' keys, `troot` held 8 rows and the program's `xprim`, reading it
whole, found no `&str` parameter (`rust_calls_program_agrees_with_rust_analyzer`).

`RERAIL_STAGE_SHARED=off` turns this off, for comparison. It changes the run's cut, not the prepared program
(`NOT_PREPARING`).

### 4. The program's matchers

The program runs no `ast` matcher whose relation only the rules its cut removed read (`corpus.rs`, before the chunks'
matchers are compiled). The stage's run already ran that matcher, and the program reads what the matcher's readers
made. With nothing taken, the program's matchers are left as they were.

## Evidence

- `a_relation_below_a_stage_the_program_reads_is_derived_by_the_stage_alone`: the program reads `def` from the
  stage's entries, cold and after an edit, with the same rows.
- `a_maintained_strata_pieces_run_as_one_component`: after an edit, the program reads the entry of the file's new
  content (§3), not its old one.
- `python_names_through_the_phase_are_the_cross_file_rules_answers`: a relation that the stage narrowed is not
  taken (§1).
- The dead-code program on `all` (m3), with the same findings as W:
  - before this decision: 1431 G instructions, 130.4 s CPU;
  - with §1–§3 alone (14 relations taken, load 11–12): 1408 G, 127.8 s;
  - with the matchers' readers, views and §4 (18–21 relations taken, 15 of the program's 25 matchers not run again;
    the program's `ast` matching 3.3 s against 6.9 s, load 23): 1318 G, 116.9 s, 2874 MB peak.
- Tried and refused:
  - Holding every relation below the stage (215 relations): the program's matching fell to 0.96 s, but the run took
    1696 G and a 3.7 GB peak, writing the entries.
  - Keeping the held relations' columns as written in the stage (`BY_NAME`), so that `raw_parameter` could be taken:
    1700 G. Fifty relations kept as written cost the stage more than the one matcher saves.
