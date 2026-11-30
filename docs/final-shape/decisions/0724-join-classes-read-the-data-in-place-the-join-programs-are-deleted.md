# 0724. Join classes read the data in place; the join programs are deleted

Status: decided (2026-11-29), by the user: "Option 1, and that should also happen for Metal, which should read the
data in place. The \"join programs\" are fucking wrong, they were always supposed to read the data in place, and
never to transform it on the CPU with 10x the amount of work than the actual GPU kernel. I want the \"join programs\"
FUCKING DELETED and the classes implementable DIRECTLY on the GPU with NO conversion." Earlier the same day: "they are
supposed to adapt to the EXACT shape that the data comes in, reading it directly in the input format. Not to
transform it."

Reverses the user decision of 2026-11-27 recorded at `placement::host_joins` (the join program as the CPU's join
engine). Supersedes the device site of the design "Drop-in Join Classes" (the class job inside the join program, its
stages encoded "exactly as today"), which kept the conversion this decision removes. Holds decisions 0353 (blocks
never copied), "tape read in place" and "slabs: host blocks, device-compatible".

## Intro

A join class is generated code for one join shape. It reads a join's inputs as the store holds them (its relations'
block parts, their indexes, the atoms) and writes the head's rows into the store. The join programs
(`rerail_ukl_rust::join_program` on the CPU, the Metal join program) did not: each run's inputs were encoded into a
batch, uploaded, sorted, run as stages, and its rows decoded back into the store. On the small corpus that host work
(encode 368 ms CPU, decode 75 ms) was larger than the joins themselves, and setfix's plain walk beat the program on
the CPU (8.7 s against 10.3 s process CPU).

## What is decided

1. **CPU.** A stratum bound to the CPU runs at setfix's site, its rules' classes called where the walk is, over
   `store.rels` as they lie, their rows offered through `Fresh`. No encoding, uploads, sorts or decoding. A shape with
   no class is work to close (its parts built), not a reason to keep another route.
2. **Metal.** The classes are implementable directly on the GPU: generated kernels per shape that read the same blocks
   in place (shared memory: the slabs are host blocks, device-compatible), probe the relations' own indexes, and write
   the head's rows where the store reads them. No conversion on the CPU before or after a launch.
3. **The join programs are deleted**: the CPU's (`join_program`, its class items and class jobs, `host_joins`,
   `RERAIL_CPU_JOINS`, `RERAIL_CLASS_ITEM`, `RERAIL_JOIN_CLASSES`) and the Metal one with its batch encode, uploads,
   sorts and decode, each removed whole once nothing runs it.

## Order of work

1. CPU: setfix with its classes is the CPU's join engine; every refused shape gets its class (`rr_node_text_any` and
   views a range narrows, the chains not built, `let` and `to_string`, `sql_instr`, regex tests, string joins), each
   held to the walk by check mode on the corpora.
2. The CPU join program and its class items removed.
3. The GPU classes' design, as a page: the block layouts a kernel reads in place, the indexes it probes, where its
   rows go, launches per stratum.
4. The GPU classes built; the Metal join program removed.

## Progress

- Step 1 (2026-11-30): setfix's classes are on by default at its site; the CPU binding never places a stratum on a
  device program; whole-key probes of a key a column read the relation's sorted hash (`Form::Hashed`).
- Step 2 (2026-11-30): `rerail_ukl_rust::join_program` is deleted, with its class items, the Metal class jobs
  (`class_item`, `ClassRecord`, `PK_CLASS_*`), `join_classes::item`, the host layer (`shared::on_host`,
  `host_layer`, the inline CPU queue, `host_program_with`) and the switches `RERAIL_CPU_JOINS`,
  `RERAIL_CLASS_ITEM`, `RERAIL_JOIN_CLASSES`. The CPU device refuses the join program
  (`metal_join::available` is false on it). The join lab keeps the Metal and scalar engines and the generator; the
  program's record layout it reads is its own (`join_lab::layout`) until step 4.
- Step 3 (2026-11-30): the GPU classes' design, as a page ("GPU Join Classes").
- Step 4, the parts that read relations (2026-11-30): `join_classes/src/parts.uglykl` holds the device's `Scan`,
  `Filter`, `Map`, `Pass`, `Probe`, `Semi`, `Anti` and `Emit`, each the CPU part of its name over a binding a lane,
  reading relations and their hashed indexes where their blocks lie (`clif_rel_*`) and writing the head's rows into
  the head's block (`Rows.len` claimed, `clif_rows_put`, `needed` past the reserve). `join-lab gen-classes` writes
  `classes.uglykl` beside `classes.rs`, from the same chains: a kernel a chain of those parts, its phases ended by
  probes, each phase's queue claimed by a threadgroup's prefix sum, the phases one chain of dispatches (decision 0674).
  `join_classes::device` holds the records (`ClassPart`) and the run, which launches again only to grow a queue or the
  head. Tests: `Scan, Filter`, `Scan, Semi, Filter` and `Scan, Probe, Probe, Anti` on Metal, each the CPU class's
  rows, each part's rows out (the kernel's own counts) its CPU part's.
- Step 4, the head's rows distinct and new (2026-11-30): each chain's last phase takes the emit's rows from its
  queue, keeps the first of each set of equal rows (a table of item places taken by compare and swap: no lock, no
  wait) less those the head's relation holds already (its index of every column probed where it lies), and writes
  them into the head's block. So the head's relation is distinct and new, as `Fresh::place` takes a lot. Test: `Scan,
  Map` of 5,000 rows, 35 distinct, 4 held: 31 written.
- Step 4, `Agg` (2026-11-30): the device's aggregate folds a binding's matches (a count, a sum, the least, the most)
  as the CPU's does, bound or tested; a sum past 64 bits sets the run's `over`. 128 of the catalogue's chains have a
  kernel. Test: each fold bound and a count tested, each the CPU class's rows.
