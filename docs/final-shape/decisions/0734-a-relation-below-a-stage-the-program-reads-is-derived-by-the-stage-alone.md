# 0734. A relation below a stage that the program reads is derived by the stage alone

Status: decided (2026-11-29), by the user's plan for the dead-code program's stage ("fix A", option (a): the program
reads the stage's rows from its files' memo entries). It amends 0709 (a stage is cut with everything below it, and the
program left keeps its own copy of those rules).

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
not listed; the program's cut never reaches it.

The stage's run holds a listed relation (`calls::SharedInner::held`) where all of these hold:

- its own split puts it per file, with a location column, so each row is one file's (an entry's);
- it is not one of the stage's exports, whose rows the stage's cross part may have cut to its own demand
  (`DemandExports`, `FactorizeExports`);
- its ids are the same in both runs: node and token ids are tape positions (`NodeIds::Tape`, 0724 §1) and a line's id
  its number, whatever the projection, but a match's or a place's span takes a slot among the spans its run's
  projection makes, so a relation with such a column is not held.

The program's run takes a held relation that its own split puts per file.

### 2. When the program takes them

Only where every file has its entry: the stage's run was memoised (its memo program is then set), and none of its
chunks left its files without entries (a chunk whose rows are not attributable to its files; `complete`). Otherwise the
program takes nothing and derives every relation itself, as before this decision. The projections of the two runs need
not agree (§1's ids).

### 3. How they are read

The program's run reads the stage's entries once, before its first wave (0104: no SQL inside the waves), after the
stage's queued writes are applied, decoding only the taken relations (`memo::entries_of_plan`). The decoded rows are
the load from disk (0353's list: not a copy). Each chunk binds a taken relation as its files' rows one after another
(`calls::Parts` over `calls::Flat`), read where they were decoded. The program's file-local part is cut at them
(`wanted_cone_keeping`): they are its inputs, and an output among them stays an output.

`RERAIL_STAGE_SHARED=off` turns this off, for comparison.

## Evidence

- `a_relation_below_a_stage_the_program_reads_is_derived_by_the_stage_alone`: the program reads `def` from the
  stage's entries, cold and after an edit, with the same rows.
- The dead-code program on `all` (m3, load 11–12): the same findings as W, and as with this off; 1408 G instructions
  and 127.8 s CPU, against 1431 G and 130.4 s off.
