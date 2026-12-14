# 0724. Node ids are the batch's, and lines, matches and tokens are types of their own

Status: accepted (2026-11-27). The user's model and choices: "32 bit ids. 2 bits for kind. One of four schemes";
"embedded documents can be small or large and sometimes numerous so we will need something flexible for those"; "I
don't want things being coerced. If we need to coerce a node to a line number or back, that is a function"; on tokens,
"we already removed tokens from nodes already. We are not going back on that. Have a separate token type, and
functions to convert between tokens and nodes"; on the names, "make the function names longer, more consistent, and
match souffle where there is a precedent there". The page size, the reserve and shared projections (§2) were left to
me ("sure, your call"). The function names in §4 are mine, written to that direction.

It replaces the plan of 2026-11-26 for chunk node numbers (a document base plus a local id in one 32-bit space per
chunk, roles as regions of ids) and its run-wide numbering. Steps 1 and 1b of that plan (897ba03ccd, 1a97a41368,
1a5a0bd3ae) stand: the ids' encodings defined once, and the check that refuses a shift by 32 elsewhere. It amends
0431 (embedded code takes room in its batch by its size) and keeps 0677 (no node id crosses into the cross part).

## Intro

Node columns are to be 4 bytes. Since 0677 a node id never leaves its file's part, so it needs meaning only inside its
batch. A node id is then its document's slot in the batch and its tape preorder number, read straight from the tape.
Lines, matches and the tokens the tape leaves out are not tape nodes. Today they share the node's id space as spans,
and core's `.type loc = node | span` lets one column hold either. A survey of the rule tree (RR201, §5) finds 95 head
arguments that put a line, a token or a match into a column that holds nodes elsewhere. This decision gives each its
own type, and makes every crossing between types a function a rule calls.

## 1. The id

- 32 bits: the slot (the document in the batch), the preorder number, and 2 kind bits.
- The split is one of four schemes, a constant of the batch passed to every launch and to the CPU executor, never
  stored in an id: 2, 6, 10 or 14 slot bits against 28, 24, 20 or 16 preorder bits.
- Kind 0 is the node, 1 the gap before it, 2 its end point, 3 a zero-width position (as after a node's last child).
  `end_point` has no ids of its own.
- The batch's directory has one row per slot, in the batch's block: the document, its tape's home, the first preorder
  number, and a page table for a paged slot. A tape read loads that row anyway, so finding the document costs no extra
  load.
- Comments and the tokens the tape stores are tape nodes, kind 0.

## 2. Embedded code and room in a batch

- A program over half a slot takes whole slots, like a file. A smaller one takes pages of 256 preorder numbers in a
  paged slot, at a second load.
- The chunker classes a file by the largest of its nodes, lines, tokens and largest program, and cuts each class by
  nodes and by slots. Files and programs take at most 15/16 of a batch's slots. The rest, at least one slot, is for
  tape values and the programs a rule asks for (Vue's view and expressions), which a cold run can't count before it
  runs. A warm run counts them from the documents table.
- A batch that runs out of slots stops with an error naming it. The corpus phase cuts its chunk in two and runs both
  halves again.
- A projection holds preorder numbers only, never a slot. A batch puts its own slot in through its directory as it
  reads, so a projection shared between batches (0616's renewed batch, 0683's corpus batch) is right in each, with no
  numbering of its own.

Measured on m3: 99.895% of files are under 65,536 nodes (scheme 3). Python's string annotations use 92 scheme-3 slots
per million host nodes at 256-node pages, Markdown's inline text 215, and the Vue pack's programs 293 (1,455 files,
22,468 programs, 87% made when a rule asks), against a reserve of 1,024.

## 3. The types

| Type | What it is | Its 32 bits |
|---|---|---|
| `node` | a tape node, or a position on the tape by its kind | slot, preorder, kind |
| `line` | a line of a document, or its whole source | slot, line number, kind |
| `match` | a row of the batch's match relation (slot, start, end): a derived fact, written once (0353) | a row number |
| `token` | a token the tape leaves out, numbered per document in source order | slot, ordinal |

Tokens stay off the tape. On a 1% sample of the mirrors, left-out tokens are 31% as many as stored nodes, and 15% of
the gaps that hold any hold two or more, so a gap's kind can't name each one.

`loc` goes. Every column has one type, and a column that would get two is a compile error. Nothing converts
implicitly.

## 4. The functions

The pattern follows Soufflé's `to_number` and `to_string`: a conversion is named `<from>_to_<to>`, and takes its
input first and its output last. A conversion is a relation, since it can fail or give several answers. A reader of a
type other than `node` is named `<type>_<what>`. The node's own relations keep their names (`text`, `kind`, `field`,
`child`, `docof`, `within`, `precedes`). Soufflé's `match(re, s)` stays as it is, over a symbol.

| Function | Was | Gives |
|---|---|---|
| `node_to_line(n, l)` | `line(n, l)` (a number) | the line n starts on |
| `node_to_end_line(n, l)` | `end_line(n, l)` | the line n ends on |
| `line_to_node(l, n)` | (none) | each node that starts on l |
| `node_to_first_token(n, t)` | `first_token` | n's first left-out token |
| `node_to_last_token(n, t)` | `last_token` | n's last |
| `node_to_token_before(n, t)` | `token_before` on a node | the token just before n |
| `node_to_token_after(n, t)` | `token_after` on a node | the token just after n |
| `token_to_node(t, n)` | (none) | the innermost node whose span holds t |
| `match_to_node(m, n)` | (none: a match was used as a node) | the node whose span is exactly m; none when no node is |
| `node_to_end_position(n, p)` | `end_point` | n's end point, a `node` of kind 2 |
| `node_to_gap_before(n, p)` | (none) | the gap before n, a `node` of kind 1 |
| `node_start_column(n, c)` | `col(n, c)` | n's 0-based byte column |
| `line_number(l, k)`, `line_text(l, s)`, `line_document(l, d)` | `line`'s number, `src_line`'s text | |
| `document_line(d, l)` | `src_line(d, k, sp)` | each line of d |
| `document_source(d, l)` | `source(d, sp)` | d's whole source, a `line` of its own kind |
| `token_text(t, s)`, `token_kind(t, k)`, `token_document(t, d)` | `text` of a token | |
| `token_previous(t, p)`, `token_next(t, x)` | `token_before`, `token_after` on a token | |
| `match_text(m, s)`, `match_start(m, b)`, `match_end(m, b)`, `match_document(m, d)` | `text` of a span | |
| `node_regex_match(re, n, m)`, `line_regex_match(re, l, m)` | `match_all` over a node or span | each match of re in the subject's text |
| `node_regex_group(re, n, m, name, g)`, `line_regex_group(re, l, m, name, g)` | `match_group` | the named group of match m |

A regex's named group over a symbol (`match(re, s)`) binds a symbol, as in Soufflé. Over a node it is a `match`, taken
through `node_regex_group`.

## 5. Finding and fixing the rules that mix types

`docs/rule-syntax/packs/rr/rr-node-span-columns.rerail` (RR201) reads each program's declarations and rules, through
every rule's head to a fixpoint, and reports a head argument that puts a line, a token, an end point or a match into a
column that holds nodes elsewhere. Over `docs/rule-syntax` it finds 95: 80 matches (python-main's capture groups, and
keyword captures such as `module_var`), 11 tokens (the TypeScript `add_*` rules, Rust's `elem_loc`, `member_head`) and
4 lines (`fn_head`, D412's `doc_at`, `return_head`, `no_unexpected_multiline`). Each is rewritten to the functions of
§4, with a `fix` in the policy wherever the rewrite is exact. Once they are, the lowering's type check refuses a mixed
column, and RR201 stays as the lint that names the site.

## 6. Leaving the batch

A node leaves as its document's key and its preorder and kind, `key << 32 | preorder-and-kind`, in findings, outputs
and the place output. A tape value's node leaves as its tape's key and preorder, placed through its string (0431 §3).
Kept per-file facts are kept in that form, and a batch that reads them puts its own slot in as it reads.

## 7. Order

Built straight through, with no compatibility kept: the types and functions (§3, §4), the 95 rewrites (§5), lines,
matches and tokens out of the node space, the batch ids (§1), the chunker (§2), leaving (§6), the 4-byte node columns,
and the bench (300 files on the M1 Max, CPU: 463 violations and the same relation rows, then CPU, wall and peak).

## 8. As built: the types and functions (step 2)

What building §3 to §5 settled that the text above did not say:

- **No `place` (2026-11-27, superseding step 2's).** The user: "No fucking "place" types. We have nodes, lines,
  matches, or tokens. No places." Step 2 had added a `place` type that held any of the four, for the 108 columns RR201
  names (a finding reported at a node in one clause and at a match in another, a JSON rule's metavariable bound by a
  pattern or by a regex's group), with `place_*` reads over it. It goes, with its reads. A column that gets two types
  is split into one relation per type, through its readers; a finding is one `.violation` per type under the same
  code, so each finding keeps its place exactly. Nothing is made a node to fit a column.
- **Text tests stay.** `match(re, x)` and `glob` over a node read its text, as before. Over a node, line, match or token a
  named group of `match` is a `match`.
- **The engine's reads are refused by name.** A rule that reads `line`, `end_line`, `col`, `source`, `src_line`,
  `first_token`, `last_token`, `token_before`, `token_after` or `end_point` is a compile error naming the typed read
  to use (`node_line_number`, `document_line`, `node_to_first_token`, …). The typed names lower to the engine's reads
  in the lowering (`lower/core.rs`, as `next_sibling` does), so nothing is made for them. `text`, `docof` and the
  node's other relations keep their names over nodes.
- **Every regex form is typed.** `<type>_regex_match(re, x, m)` and `<type>_regex_group(re, x, m, name, g)` for each
  of node, line, match and token, which lower to `match_all` and `match_group`.
- **The rules were rewritten by a type inference, not by hand.** Each variable's type is inferred through every rule's
  head to a fixpoint, per program and its includes. The rewrite left no site for a hand fix: 619 files.
- **The JSON translator writes the types.** Its passes write a metavariable's column `place`, and a last pass
  (`json_rules::place_columns`) narrows each to the one type its rows hold, so the python-main pack stays the
  translator's output.
- **A line by its number.** `document_line_by_number(d, k, l)` is line `l` of document `d`, numbered `k`: the read
  a rule wrote as `src_line(d, k, l)`.
- **How the check reads columns.** Each alternative of a disjunction is checked on its own (up to 64 per clause),
  as a variable may be a node in one and a line in another. A `.violation`'s columns are typed as a `.decl`'s are. A
  program that declares a relation under an engine read's name (a T program's own `line`), or under one of core's
  names with another arity, reads it as its own.
- **The type names `loc` and `span` are gone** from the engine as from the rules.

## 9. One document active (step 4, 2026-11-28)

The user's choices for the 4-byte node columns, superseding §1's slot bits and §2's slots:

- **A node's id is its tape position, 32 bits.** "We want node IDs as tape positions"; "node ids should now be 32 bits
  as only one document can be active when there is a node ID". No document's key, slot or kind is in a node's id, and
  no relation holds a document column beside it.
- **One document per evaluation, many per launch.** "One document per evaluation, except don't do it in the most
  inefficient manner possible and have the work be set up so that a single launch can have multiple documents that are
  iterated and/or parallelized in an outer loop." An evaluation's document is its active one: `docof` of a node is
  the active document, never read from the node's bits.
- **A host and its guests are one unit.** A guest's nodes are joined with its host's in one clause (`parsed`,
  `host_node`, `guest_of`), so the active unit is a file and its guests: the host's tape positions, then each guest's
  above a base past the host's and the guests' before it, in the one 32-bit space. `docof` of a guest's node reads the
  base it is above. A guest made inside the fixpoint takes the next base.
- **A cell is branded.** A node column's bits in a file's part are a `NodeCell` (`blocks::node_id`): `node()` gives
  the `NodeId`, and `document()` panics, so no reader takes a document from a cell's bits. A node that leaves its file
  is a `Located` (§6), made with the active document's key.

**As built (2026-11-29, Claude's approach).** The chunk's per-file program runs over the whole chunk in one instance
per component. A node column holds the node's cell: its document's base in the chunk plus its tape position, 32 bits,
and a cell's document is read from the chunk's cells' directory (`vtab::Cells`), not from its bits. Files never join
there because of the file-local split (`typing::file_local`, `FileLocal`). The split admits a rule only when every
relation it reads, positive, negated or aggregated, has a location (a node or a document), with those locations joined
only within one component through location-joining atoms. A string two atoms share is not such a join, so a rule
joining by one is cross-file. The work is then one launch over every file's rows. Host setup grows with rules, stages
and relations, not files.

From 2026-11-28 a component ran one file at a time instead (`UnitLoop`, each file's batch of its own, per-file
templates and instances, `submit_units`). On 40 Rust files it gave the same 286 relations as the whole run, and on 40
Python files every relation the same, at 3.0 s user against 2.2 s. It was removed on 2026-11-29: the split already
keeps files apart, so the loop added only cost.

**The SQL executor's documents (2026-12-02).** The SQL executor makes each document a batch of its own
(`sql_executor::documents`), so each batch's cells start from the same base, and its families (`documents::shards`),
one part per document, held equal cells of different documents. Edits lost rows, and lookups routed by a node's
document found none. A node now leaves its part located, as it leaves a chunk (§6). The part locates its own
document's cells inline (`shards::Locate`: its key above the cell less its base), and a guest's through the batch's
`Cells`. A located node is read back as the part's cell at a lookup. The run's change of a family is taken in the
same form. Which columns hold cells comes from the batch:
- `syntax::node_columns`: its relations', its views' and its tape rows'.
- `syntax::source_node_columns`: those, a token read's tokens, else a first column `n`.
- The executor's own routed locations.

A batch bound whole (`bind_stored`) keeps its cells and reads them in place: one batch's cells never collide.

A wave program's file-local chunks (`waves::schedule::batches::run_over`) are batches of their own too, so their
relations' rows leave each chunk located. The program names its relations' node columns (`Program::node_columns`). A
chunk reads none of another's rows, so its rows are located and set aside at its end, and they come back after the
last chunk. A located node of a document keyed 0 is no larger than a cell, so no value could tell them apart.
