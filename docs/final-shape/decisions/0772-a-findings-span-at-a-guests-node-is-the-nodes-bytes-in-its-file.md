# 0772. A finding's span at a guest's node is the node's bytes in its file

Numbered 0725 where it was written.

Status: built. Builds on 0055 (guest documents), 0222 (embedded programs: a Vue component's view, a Blade view's
PHP), 0720 (a `.rerail` finding's span and fix, `runRr`) and 0723 (the shipped rules proven against their originals).

## Intro

`runRr` gives each finding the span of the node its `at` names, read after the run from the file: the file is parsed
again and projected as the run projected it, so the node id's low bits name the same node (`rr_host::spans`). A node
of a guest document (decision 0055: a Vue `<script>` or `{{ }}`, a Blade view's compiled PHP, a string parsed as code)
is no node of the file's tree. The output image shows it as `Node::Guest { doc, local }`, with no path and nothing of
what made the guest, so the finding's span fell back to its line's text: column 1. The JSON path gives such a finding
its node's own place, and a fix on a guest's node could not be composed at all, since it needs the node's bytes.

On the Vue pack's recorded fixtures, 275 of the 1,031 findings both sides report at one place had the original's
column (most of the others are in a component's code), and on Blade's 60 of 65.

## Decision

1. **The run records the guests it makes.** While a `guests::Recording` lives (`runRr` starts one for its runs), every
   guest a run makes over a host's node (`Guests::guest`) is recorded under its key: its file's path and what it was
   made from, the host node, the grammar asked for, the role, and the text where a rule gave one. The record is the
   run context's (a carried thread-local, `run_state`), so the chunks' jobs on the pool record into it. A key two
   guests took (each chunk keys its own guests) is recorded as none's.
2. **A reader makes the guest again.** `FileSpans::add_guest` makes the guest from its record over the file's tree as
   the run read it (`guests::remake`: the run's own guest maker, the host under the run's key, each guest of a chain
   in turn, a string inside a parsed annotation under the annotation's guest), projects it as the run did (its root's
   subtree, `core.rerail`'s shape), and places each node's bytes in the file through the guest's placement
   (`Guest::in_file`: a copied stretch, a decoded string's pieces, an embedder's segments). A node's span, its range
   for a fix's edit and its siblings (a list's separators) are read there; the host's own nodes are read as before.
3. **What is not recorded keeps its line.** A guest of a run whose outputs came whole from its store (the whole-run
   cutoff, a memo hit), or that no longer makes again, gives its findings their line's span, as before.

The image is left as it is: making its writer name guests would change the run's own write, and the record is what
the reader needs.

## Measured

`scripts/ship/product-run.ts` of each pack's JSON originals and its `.rerail` translations over the pack's recorded
fixtures; the findings both sides report at one rule, path, line and code paired, and their columns compared.

| pack | pairs | same column before | same column after |
|---|---:|---:|---:|
| vue | 1,031 | 275 | 1,019 |
| blade | 65 | 60 | 65 |

The 12 Vue pairs that still differ are one rule's (`no-child-content`), whose finding is at a match span (`at: span`, a
regex group), which a reader places by its line as before; none is at a guest's node. The host documents' spans are
unchanged: a node of a file's own tree is read as it was.

## Consequences

- A finding in a Vue component's code or a Blade view's PHP is placed at its node, and a fix there is offered.
- The guests a request's runs make are held until its findings are read: their keys and what made them.
