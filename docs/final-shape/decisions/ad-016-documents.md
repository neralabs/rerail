# AD-016: documents

Status: R12 of the *Delta Join Ladder* built (2026-12-02), on the CPU's twins, the CPU's vector device and a mixed
runner, with Metal as the record of its run says (below).

## Why

R12 runs the cross-file wave over relations partitioned by document: an edit is one document's rows, a document can go
whole, and a cross-file row's support can move from one document to another. L1's single-file wave already works at
document grain: an edited document is read again whole and diffed against its kept rows. The cross-file side had never
read partitioned relations.

## The ladder's documents

From R12 every input of the ladder is partitioned by its first column (`doc_cols`): that column is the document its
row is in, a 32-bit document id, as a partition column must be. It is also a value the rules join on, as a document's
id is in the data layer (`doc(d, path, module)`). The inputs carry no id local to a document: what the cross-file wave
reads across documents is values (L9).

Every rung's grid and named tests run over the partitioned inputs, R1 to R11 included. Nothing in the engine changed:
a partitioned trace is read as any trace, an edit of one document is a change to its partition's rows, and the wave's
work already follows the change (P1).

## The checkers R12 adds

- **L7 (partition work).** `r12_one_document_of_many_edited`: four documents, then eight, in pairs (a document's
  edges reach its pair's, no other's), and the same edit of document 0. Each stage's work for the edit (rows read,
  probes, rows written, launches) is the same at four and at eight. In the grids, C8's doubled state is the same
  comparison: the doubled copy is a disjoint set of documents. The contract's `partition_work` is for an operator
  declared per partition, which the cross-file wave is not.
- **L9 (nothing internal crosses).** Held by type: a stage's ports go through `ports_of`, which refuses a port with
  ids local to a partition on an operator across partitions, and the ladder's inputs have none.
- **D5 (a document no longer asked goes).** `r12_a_document_gone`: every row of document 1 leaves every input. C1 at
  every state shows that each head's rows from it alone go and those another document derives stay. It then comes
  back. The ladder's cross-file wave wants its inputs whole, so no asks are modelled: a document no longer asked
  arrives as its rows gone.

## Edits (the ladder's §4)

Grids from R12 on draw three more kinds (`draw::documents`): `Document` (one document's rows gone and added in every
input), `DocumentGone` (every row of one document), `Moves` (a row gone and the same row in another document added).

`r12_support_moves_between_documents`: `p(5)` derived from `e(1, 5)`; one step moves the edge to document 2, and
`p(5)`'s change cancels, while the rows that keep the document move with it.

## C8's k at R12

In a sweep of 64 seeds: R12 4.33 for each atom at most (32 of 64 compared), within the 6 recorded.

## Checked

- R12's named tests and grid (16 seeds; 64 by hand), and every ladder test and grid R0 to R11 over the partitioned
  inputs, on the CPU's twins.
- The device ladder with rung 12 and `R12_PROGRAM`, on the CPU's vector device and a mixed runner.

The design's divergences are on their own page: *Ladder R12: As Built*.
