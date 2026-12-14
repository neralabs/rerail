# 0094: One shape for phases, keys, libraries and scope

Status: partly built (audited 2026-11-23, corrected 2026-11-24). Left: the incremental layout-invariance gate (§8),
written as a test (`a_moved_definition_costs_about_itself`, ignored until met) that counts the joins' work. A reach
index made again has its delta (2026-11-24); left is the maintain mode's lines that a delta leads but that walk whole
documents (0364 R4 at scale), edit-cost's work.
§5's searches are 0144's demand rules (built); §6's stored answers and read record are t24's step 1 (built), keyed by
the module graph since t25. Accepted (2026-11-08). A map, not a mechanism: it says which decision answers each question,
settles where two disagreed, and keeps the numbers in one register.

## Intro

Seven worktrees worked on the same questions at once: how typing runs in phases, what an edit invalidates, how a
node is named, how libraries are shared, how a policy's scope limits its rules, and when a fact is computed lazily
(a search) rather than eagerly. Each answered part of it, and some answered the same part twice. This record is
the single answer. Where it names a decision, that decision holds the detail.

The questions, and who answers them:

| Question | Answer | Status |
| --- | --- | --- |
| How do typing and libraries run? | 0083: phases over separate fact spaces, each to its fixed point | proposed, spikes done |
| What does an edit invalidate? | 0092: a fact's key is its definition's content and the outputs it read | accepted |
| Where may a fact over every document be read? | 0093: only by findings (reports) | accepted, not built |
| How is a library held? | 0089: a module, held once per run; equal requests share one cone | stages 1–2 built |
| What does a policy's scope limit? | 0091: its own rules and findings, never which facts exist | built |
| How is a changed fact maintained? | deferred: exact maintenance (counting or another), or 0077's DRed | DRed built; 0090 steps 1 and 3 |
| When is a fact a search? | 0083 §4: `.search`, memoised, after maintenance | not built |
| How is a node named? | §2 below | flag only |
| What does a run load, and what changed? | §6 below (phase 0) | being designed |

## Decision

### 1. The frame: phases, keys, and two classes of fact

A run is phases of one engine over namespaced fact spaces (0083), each to its fixed point: P1 structure over every
document read, P2 declared types, P3 analysis over the checked files. A phase hands the next only its exports,
named by symbol. The bridge between phases is the delta of their final results.

A fact's key is the content of its definition plus the exported rows it read from other definitions (0092 §1). A
definition is a function, a class, a method, or a module-level binding (an import, an assignment). Comments,
layout and positions are not content; positions are facts of their own, read only by findings.

Facts come in two classes (0092): unit facts, whose rows each belong to one definition, and global facts, where an
edit anywhere can change a row. A global fact feeds only findings (0093), so no unit fact pays for the repository.

### 2. Identity is the symbol; a node id is a storage address

Across phases and runs a definition is its symbol (`module.qualname#k`, `#k` for redefinitions). Inside a phase a
node id is where its rows are stored. The two jobs are kept apart:

- **Exports never carry node ids.** Then ids need not survive a move: a moved definition gets new ids, the phase
  re-derives its rows, and the exports, keyed by symbol, stop the delta there (t22's move test asks for this).
- **Findings a session keeps are keyed by symbol too**, for the same reason.

The id keeps the document in its high half, because many readers depend on that: `@doc`, memo ownership, the
cross memo's guards, 0091's scope guards, range reads per document, and O136's document rule. The low half becomes
a definition slot and an index inside the definition:

```
63            32 31              k  k-1             0
[  document    ][ definition slot ][ index in slot ]
                  hash of the symbol,  preorder inside
                  clashes settled by   the granule
                  symbol order
```

These are requirements, not details:

- **The slot comes from a hash of the symbol, clashes settled by symbol order.** An ordinal slot, or probing in
  insertion order (as the `RERAIL_NODE_IDS=definition` flag does today), shifts other definitions on an insert.
- **The granule is the innermost function or method.** A class header is its own granule. A module-level statement
  is one too, keyed by content: an import by the name it binds, any other statement by its digest and `#k`.
- **The bit widths come from data.** The flag uses a 14-bit slot and an 18-bit index. Replaying the data layer's
  history with this exact encoding (O126's replay) counts renumbered rows and slot clashes, and sizes the fields.
- **Readers that assume preorder ids are replaced first:** subtree-as-interval (`extension.rs`), the cycle check's
  "down is a later id" (`cycles.rs`), and contiguous id ranges per document.

The id scheme is part of the per-file memo's plan key, so a change of scheme misses the memo once, as it should.

### 2a. Built: definition ids are the default (2026-11-10)

Node ids are now numbered per definition by default (`syntax/granules.rs`). `RERAIL_NODE_IDS=preorder` keeps
preorder ids, to compare. This section says how the numbering works in each language, how it meets §2's
requirements, what had to change in the readers, and what it costs.

**Granules.** A document is cut into granules the same way in every language:

- A definition starts a granule wherever it is, so the granule is the innermost one. A wrapper that only adds to a
  definition (a decorator, an `export`, the SQL statement around a `CREATE`) is part of its granule.
- Each statement of a container is a granule of its own. A container is the document's top level, or a class-like
  body: a class, an interface, a Rust `impl` or `mod`, a namespace. So a class header and its fields are apart
  from its methods, and an edit to one module-level statement renumbers that statement only.
- Everything else belongs to the granule it is in: a function's body, a JSX tree, an anonymous callback.

| language | definitions | containers |
| --- | --- | --- |
| Python | `def`, `class` (with their decorators) | the module, a class body |
| JavaScript, TypeScript, TSX | functions, generators, classes, methods, interfaces, type aliases, enums, namespaces (with `export`) | the program, a class body, a namespace body |
| PHP | functions, classes, interfaces, traits, enums, methods | the program, a declaration list, a namespace body |
| Rust | `fn`, `struct`, `enum`, `union`, `trait`, `impl`, `mod`, `macro_rules!`, `const`, `static`, `type` | the file, an `impl`/`trait`/`mod` body |
| SQL | `CREATE TABLE`, `VIEW`, `FUNCTION`, `PROCEDURE`, `INDEX`, `TRIGGER`, `TYPE`, … | the script |
| Vue | — | the file: its template, script and style are granules |
| others (`.rr`, Blade) | — | the top level |

**Keys.** A granule's key is its parent's key, its kind, its name and an ordinal among siblings of the same kind
and name, for example `/class_definition:C#0/function_definition:m#0`. The name is, in order:

- a definition's own name (its `name` field; an `impl`'s trait and type; a SQL object's reference);
- the names a declaration binds: `const App = () => …`, `export const X = …`, `X = 1`, a class field. A React
  component or a constant then keeps its granule when its value is edited;
- an import's text;
- for any other statement, a digest of its own text with nested granules cut out. An unchanged statement keeps
  its granule wherever it moves.

**Slots, by symbol order.** A granule's home slot is a hash of its key, and clashes are settled in key order:
granules are placed by (home, key), each in the first free slot from its home. So the slots are a function of the
set of keys. Moving definitions keeps every id, and adding one moves at most a granule it clashes with. The flag's
old probing in document order did not have this.

**Overflow never falls back to preorder.** The flag kept preorder ids for a document that overflowed, which mixed
the two schemes and showed them wrongly (`slot.index`). Now:
- a granule past one slot's 2^18 indexes goes on in further slots, keyed by its key and a count. They are placed
  after every granule's first slot, nodes before tokens, so a token never moves a node;
- a document with more granules than slots folds its statement granules into their parents, then, past that,
  every granule into its root;
- spans (a document's text, lines and matches) take the top 16 slots, down from the last: 4 M spans a document.

**Embedded documents** (guests: SQL in a Python string, a Vue file's script) are numbered by the same rules in
their own grammar. A guest's document key is a hash of its host node's id (`corpus::guests`), so it is as stable
as that node, which is now stable across edits elsewhere in the host. The flag left guests in preorder.

**The bit widths, from data** (`definition_ids_census`, every source file of the data layer at `82f8be6eb0`, an
internal app, and this repository):

| corpus | language | files | granules p50 / p99 / max | largest granule (nodes and tokens) | spilled |
| --- | --- | ---: | --- | ---: | ---: |
| data layer | Python | 8,927 | 27 / 372 / 7,996 | 43,583 (generated facades) | 0 |
| data layer | Rust | 1,186 | 9 / 307 / 6,912 | 147,070 (a generated grammar shard) | 0 |
| data layer | JavaScript | 49 | 15 / 257 / 257 | 410,252 (Sphinx's `searchindex.js`) | 1 |
| landing, this repo | TypeScript | 1,210 | 14 / 143 / 4,741 | 45,353 (a test catalog) | 0 |
| landing | TSX | 510 | 11 / 51 / 87 | 8,395 (a page component) | 0 |
| this repo | Rust | 1,189 | 33 / 307 / 731 | 70,584 (`corpus.rs`) | 0 |
| both | PHP, SQL, Vue | 169 | ≤ 118 granules | 15,352 | 0 |

So 14 bits of slot (16,366 for granules) hold the most granules seen with room to spare, and 18 bits of index hold
every granule but one generated file's, which spills into a second slot as designed. No document folded. The
widths stay 14 and 18.

**Readers that assumed preorder ids**, found by running the rule and syntax tests under the new default:
- `within_stop` over a relation of nodes lowered "the nearest stop is `a` or above it" to `stop <= a`. Now it is
  `stop = a` or `within(a, stop)`, as the kind-set form already was (`rr/lower.rs`).
- **Rules that order nodes by id**: `b < n` (a binding before its use: pyflakes, misc2-perf, misc2-self), `c < o`
  (misc2-todo), `max k : { binding(…k…) }`. Inside one granule ids still follow preorder; across granules they do
  not. `front::finish` now rewrites a comparison of two node-typed variables, and a `min`/`max` over a node
  variable, to read the nodes' preorder keys from a new relation, `node_order(n, k)` (`k` is
  `document << 32 | preorder index`, the old id). So these rules mean exactly what they did.
- Two tests read ids as preorder indexes: the T exporter comparison (now through `local_of`) and the Python string
  parts helper.
- `native/extension.rs`'s subtree intervals are rdl's SQL backend over its own tape tables, a separate id space;
  they are unchanged. The cycle check already treats `<` as its own order (`front/cycles.rs`).

**Measured** (debug build, CPU, load 28–70):
- Numbering costs 5–7% of a file's parse and projection: 0.65 of 9.7 s for 1,400 Python files, 0.97 of 15.3 s
  for 1,189 Rust files, 0.47 of 8.2 s for 1,210 TypeScript files.
- The gate is unchanged under the new default: `total (all): 3988 303 298 0`.
- O125 replay steps 01–03 (load 70–100): session CPU 13.6, 11.8 and 9.0 s, and step 03 equals a full run.
  Step 01 under preorder ids, at the same load, is 21.1 s.
- The cold run's first output has 2,577 rows under preorder ids. Under definition ids it had 2,576 before rules
  that order nodes read `node_order`, and 2,577 after: `calls.rr` orders nodes across granules.

**Open.**
- **Inside a granule, ids are preorder.** An edit inside a large function or JSX component renumbers the rest of
  it. The census's largest hand-written granules are 8–9 K nodes (a TSX page, a Python script). A finer cut needs
  keys that survive edits; JSX elements have none in general (a `key` or `id` attribute sometimes).
- **Clash rates on history** (O126) are unmeasured: how often an added definition moves another's slot.
- **Range reads over ids** (`Batch::between`) scan a document's nodes under definition ids. Nothing in the gate or
  the replay asks for one narrower than a document.
- `def_digest`'s units (0083 §0: the root, functions, classes) are unchanged. Granules are finer, as addresses
  need, and phases keep their units.

**Other popular languages.** The cut is the same for any language with named definitions, so adding a grammar
means listing its definition and body kinds:
- **Go:** functions, methods and type declarations; the file is the container.
- **Java, C#, Kotlin:** classes, interfaces, enums, records and methods; class bodies and namespaces are
  containers, so a field is its own granule.
- **C and C++:** function definitions, structs, classes and enums; namespace and class bodies are containers.
  Preprocessor blocks (`#if`) are statements keyed by their text.
- **Ruby, Swift:** methods, classes and modules or extensions, the same way.

Embedded languages:
- **SQL in strings** is a guest, numbered as a SQL script: each statement a granule, a `CREATE` named by its
  object. Its document key follows its host node, so an edit elsewhere in the host leaves the SQL's ids alone.
- **JSX** is part of the TSX and JavaScript grammars, not a guest. A component is its function's or declaration's
  granule, named by the component's name.
- **HTML, Vue templates, CSS:** a template is one granule today. CSS rules could be keyed by their selectors, the
  way statements are keyed by their text.

### 3. Libraries and scope

- **A library is a module, held once per run** (0089), under its own names. A program that adds to a library
  relation gets the cone of that relation; equal requests share one cone (stage 2).
- **A library's facts are made over every document the run reads** (0091 §3). A policy's scope limits where its
  own rules apply and which findings it reports, by a negated check of each read's document
  (`!p<i>_rr_scope_not(@doc(n))`). One source of facts and one filter keeps rules over two languages, or over
  documents outside every scope, open. Scope is never part of a key (prior work F6, T2).
- **A policy may share its own relation** with `.global r` when every policy's definition is alike; a different
  definition is an error. The word clashes with 0093's "global facts" (a class of fact, not a sharing mark); the
  directive's name is open (§9).

### 4. Maintenance and stored state

- **SQLite holds the durable state.** Its writes may lag: valid state that a later write will make durable may be
  in memory only. (Already decided; restated so the rest reads against it.)
- **The maintenance mechanism is deferred.** The owner leans towards no DRed: maintenance kept exact, by counting
  derivations or another mechanism. Until it is decided, 0077's delete-and-rederive stays as built (O125: right on
  18 of 19 real commits, the two departures O137; over-deletion 1.23–1.35x). Whatever is chosen is judged by its
  own work, not by today's overhead around it.
- **0090's route is needed by any mechanism:** the engine's relations kept and read in place, base deltas per
  file and then per definition, a stratum's net delta as the cutoff, a size threshold to derive again, memoised
  rewrites. Today a maintained run costs 2.5–4x a cold one; the target is under 5% of cold. On O125's step 17 the
  maintenance proper (over-delete, insert, rederive) is 5% of cold already; the rest is overhead linear in the
  stored fixpoint (deltas as anti-joins of whole relations, survivor copies, binding, re-planning), plus input
  deltas inflated by preorder ids (§2).
- **Where DRed stands (2026-11-08)**, on `session_costs` (3,000 files, one edit, a 9,000,000-row closure): 14.2 s
  CPU before, 2.2 s after, cold about 2 s. Three changes: a maintained relation's net delta from its own
  del, redo and ins rows (0090 step 1); relations kept as the engine held them, with their indexes, and read
  in place next run (step 3); and an insert that stops at rows that survived. Without that stop, one new edge
  inserted the whole closure again: a bug, not DRed's cost. What is left is the survivors' copy (`h :- h__old,
  !h__del`, 1.8 s here), which costs what deriving `h` cold does. Reading the survivors in place needs a relation
  with deleted rows in the engine's core: any mechanism needs it, counting included.
- **Survivors in place (spike, same day)**: a maintained relation starts from the kept one, its deleted rows
  marked dead in a bitset every reader skips. `session_costs` edit: 1.67 s with the copy, 0.82 s in place (cold
  1.8 s); 0.47 s of it is still copying the kept relation's memory.
- **DRed against counting (same day)**. Counting is built as support relations (`RERAIL_MAINTAIN=count`): each
  rule of a non-recursive stratum keeps one row per derivation, so its deletes are exact and nothing is
  rederived; a recursive stratum is derived again (counting over cycles needs a level witness). Both give a full
  run's answers at all 20 steps of O125's replay (`calls.rr`, 84 files, real commits).

  | | synthetic closure, one edit | O125 replay, session per step | full run |
  | --- | --- | --- | --- |
  | DRed | 0.9–1.4 s | 3.3–10.2 s (cross 2.5–8.4 s) | 1.1–2.0 s (cross 0.6–1.1 s) |
  | counting | 5.4–7.4 s | 3.0–5.9 s (cross 2.1–4.4 s) | same |

  On the closure DRed wins: counting derives `reach` again (1.6 s) and then diffs 9,000,000 rows old against new
  (3.0 s). On the replay counting is about 1.5x cheaper. Neither result is about the mechanism yet: on a replay
  step DRed spends 3.3 of 6.4 s planning its 14,800 rewritten rules and 0.7 s joining, and counting 1.2 s
  planning and 0.5 s joining. A one-file edit changes about 230 inputs and 450,000 input rows, because preorder
  ids move (§2). DRed's over-deletion there is 1.23–1.27x the rows truly deleted. A fair verdict needs memoised
  rewrites and plans (0090 step 5) and per-definition input deltas (§2) first; then the mechanisms differ only in
  their joins and stored rows.
- **Plans kept and inputs by definition (same day)**. A session's plans and derived join values now carry across
  its runs, keyed by the session. Definition ids (`RERAIL_NODE_IDS=definition`) were built only in `core.rr`'s
  shape. The replay reads T's shape and kept preorder ids. With them in T's shape too, the session still equals
  a full run. Changed rows, preorder against definition ids:

  | step | input delta rows | truly changed derived rows |
  | --- | --- | --- |
  | 13 | 735,517 → 136,980 | 290,520 → 51,322 |
  | 14 | 79,349 → 17,092 | 28,649 → 5,598 |

  Session CPU over steps 13–15 (load 40–170):

  | | DRed | counting |
  | --- | --- | --- |
  | session | 4.0–6.2 s | 3.1–4.2 s |
  | cross part | 3.2–5.3 s | 2.4–3.3 s |

  A full run's cross part is about 1.0 s. On step 14, DRed's joins take 0.58 s and counting's 0.32 s. The rest
  is work per run whose size follows the number of rules, not the delta: join specs (0.65 s DRed, 0.22 s
  counting), planning (0.57 s, 0.16 s), statistics, key analysis, opening the engine and binding (about 0.2 s
  each). The input delta that remains comes from `node`'s `start` and `end_` columns. They are positions, so
  every node after an edit changes its row even when its id holds (§1: positions are facts of their own, read
  only by findings).
- **The fair comparison (same day, later)**. The overhead around both mechanisms was taken out:
  - the cross part holds no positions: `start` was held only for an old decoder;
  - a kept plan's price is kept with the sizes it read, and reused while none moved over 2x;
  - a stratum's replans between waves are kept the same way;
  - a kept relation measures its statistics once;
  - four passes that were quadratic in rules or strata are now linear (key analysis, first and last reads, input
    loading, native releases).

  Both mechanisms give a full run's answers at all 20 steps. CPU, load 13–50:

  | | O125 replay, session per step | its cross part | synthetic closure, one edit |
  | --- | --- | --- | --- |
  | DRed | 2.1–4.2 s | 1.2–3.4 s | 0.94 s |
  | counting | 1.6–2.3 s | 0.9–1.4 s | 4.7 s |
  | full run (cold) | 1.2–2.1 s | 0.5–0.8 s | 2.2 s |

  Step 15's cross part, split:

  | | DRed | counting |
  | --- | --- | --- |
  | joins | 0.41 s | 0.29 s |
  | planning and specs | 0.35 s | 0.14 s |
  | opening the engine | 0.15 s | 0.17 s |
  | binding kept relations | 0.16 s | 0.17 s |

  What is left differs by the mechanisms themselves:
  - DRed writes 14,800 rules, and their delta relations' sizes move from step to step, so some plans are searched
    again.
  - Counting runs 830 strata against DRed's 215, and derives its 21 recursive strata again.
  - On the closure, counting derives the 9,000,000-row `reach` again and diffs it, so DRed wins 5x.
  - On real commits, counting wins about 1.5x: it maintains the non-recursive majority with fewer rules and no
    rederivation.

  Neither beats a cold run's cross part here (0.5–0.8 s). A one-file edit still runs 202–210 of DRed's 215 strata,
  because the tree relations every stratum reads change. The cutoff of 0090 §3 (a stratum whose net delta is empty
  stops) is what bounds that, not the mechanism.
- **Statistics are maintained like data**: stored counts updated by deltas, not measured again on a warm run.
- **Every keyed read from SQLite has a test of its plan** (`SEARCH … USING PRIMARY KEY`). SQLite falls back to a
  scan without saying so; one such read took 33 s.

### 5. Searches

A search (`.search`, 0083 §4) answers a negation or a type variable's resolution on demand, memoised by the
granules it probed. It is built after 0090's maintenance, because its memo is maintained the same way. Until then
a negation is eager, with demand (0048, and O136's rule that a document variable does not connect atoms).

### 6. Phase 0: what a run loads, and what changed

Phase 0 is being designed in its own session; note t23 records the constraints this record keeps:

- **One loader, run twice**: over the `.rr` modules first (with a fixed set of include rules built in, as
  `core.rr` is), then over the sources. Phases, not new evaluators.
- **Rules ask, a native loader answers**, as `world.rs` does for libraries, keeping root confinement and budgets.
- **Git, stat and a rotating rehash give the same answer**: these directories are unchanged, these paths changed.
  Each git pitfall (filters, line endings, uninitialised submodules) falls back to stat for that path.
- **The loader records what it read, misses included.** A miss is a read of its parent directory, so a new file
  that would shadow a library is noticed. These are hundreds of reads, not millions of rows, so 0090's objection
  to recording reads does not apply.
- **The prepared program is keyed by the module graph**, not the flattened pack. Deletes are written as deletes.

### 7. Retired and kept

- **0076 is retired for typing**: one added import re-derived 41 of 133 components, and splitting by component
  cost about 30 s cold. Kept from it: the `cross_rows` store (keyed tables read in one query, with its plan test)
  and the persisted tree counts.
- Withdrawn earlier and still withdrawn: 0058/0059 (library rows as one derivation), 0064 (recorded reads per
  document), 0065 step 2 (whole-part derivations).

### 8. Gates

- The replay gate (`converted_rules_give_the_recorded_findings`: 3988 303 298 0) on every merge.
- **Layout invariance, cold**: answers and work equal across layouts (t22's scripts). Holds today; a gate.
- **Layout invariance, incremental**: a move costs about the moved definitions. Fails today (72.5 s for the cross
  part against 2.5 s warm); tracked as the target for P1–P3, not yet a gate.
  - **Measured again (2026-11-23), and written as a test.** t22's move on corpus0's `conform` package (95 files;
    8 definitions moved, the 8 that other files import by name most, since the Jedi recording is not at hand),
    calls_cx, a farm M1 Max, profiling build. The scripts are `docs/rule-syntax/site/bench/layout-invariance`.
    - Answers: `call_target` (1,279) and `call_open` (5,798) are equal across layouts once mapped back, warm and
      cold. `type_of` differs in 158 rows, each a moved class's qualified name (`conform.conftest.RawSqlForTests`
      against `conform._moved_3.RawSqlForTests`): the name a module gives it, which the move changes. Cold work is
      equal across layouts (16–19 s CPU each).
    - Work: warm with nothing changed, 0.1 s CPU. The move, warm on the original's store: 87 of 103 files from the
      memo, as they should be, and 11.4 s CPU against a cold run's 16.2 s. Its cross part took 3.0 s against a cold
      run's 1.7 s, and its statistics 1.2 s against 0.2 s. Of the program's 216 strata it maintained 123 and derived
      62 again; 1.7 M rows of change were queued to the store.
    - What the 62 strata derived again stood for, read again by `RERAIL_MODE_TRACE` (2026-11-24; the first reading,
      of the same day before, gave a second cause that was wrong):
      - 3 native operators' strata made again, and 15 readers of theirs. The move changes the import graph, so the
        reach indexes over it (`rr_cx_reach`, `rr_cx_sees`, `rr_in_annotation_0_anc`, decision 0119) are made
        again. Made in place, they keep no rows of the last run (`m.kept` is none in the level driver), so none
        had a delta (`no_delta`), and each reader derived again: `rr_cx_reach changed without a version`
        (10 strata), `rr_cx_sees` (4), `rr_in_annotation_0_anc` (1).
      - 44 past the threshold (0090 §4), most by its priced clause (the mode's lines priced above a fresh derive),
        not by the deltas' size. The deltas are not wider than the moved definitions: node ids are by definition
        already (§2a: a granule's slot is a hash of its key, a document's of its path), and `kind`'s delta is the
        moved definitions' nodes (11,268 rows). Many of the 44 are cheap to derive (`tvarq` 25 rows of work,
        `mtvar` 30), and deriving them is right. Two of their deltas are wide for another reason: `node_order`'s
        keys are run ranks (decision 0121), which a granule taken out of a file moves for every later granule
        (77,454 rows changed), past θ's size clause for `shadowed`.
      - Beside the strata: the base relations' versions for the changed documents (0458) took 1.05 s against the
        whole of a cold run's statistics' 0.2 s; the file-local joins over the 16 changed files (`walk` 0.70 s,
        `rotgt` 0.54 s) cost more than a cold run's over all 95 (0.17 s, 0.14 s); 1.7 M rows of change were queued
        to the frames, before t33's K4 was merged.
    - **A reach index made again has its delta (2026-11-24).** Made in place it keeps no rows (decision 0119 §3),
      so its old index is made again from its reads' old rows (their versions, read in place), and its rows gone
      and added are read only at the starts that can differ: those whose seeds changed, and those that reach,
      before or after, the source of an edge gone or added (`plan::reach_was`, `Closed::changed_since`). A relation
      through a reach (`rr_cx_sees`) the same way over its map. Its readers are maintained from that delta, the old
      index given as their old rows. Decision 0331's case, old rows kept in memory, is unchanged.
    - **The gate counts work, not strata.** A stratum derived again is not a cost: one cheap to derive is derived
      (the priced clause), and the reach indexes are made again whenever the import graph changes. The test
      counts the native joins' work (`shape::join_work`: the rows into each step and those its last step makes,
      as the planner prices a plan), every line of the run's strata, and sets the move's against an edit of the
      same definition in place and against a cold run. Its answers are a fresh run's (`fresh_tier`).
    - The test (`maintain_tests::a_moved_definition_costs_about_itself`) is t22's move in small: calls_cx over 26
      files, a definition 12 files call moved to `_moved_0.py` and re-exported, θ at its defaults. With the reach
      indexes' delta and t33's K4 merged, the move derives nothing again but the two reach indexes, and maintains
      145 strata. Its work: cold 61,264, the edit in place 17,738, the move 93,291. Four lines of the big recursive
      component (`bv`, `pv` and their 39 companions) cost 58,623 of the move's, and 10,142 of the edit's. Each is
      led by its delta, `docof`'s changed nodes, and then reads `rr_cx_reach` and `docof` by document: every node of
      every file that imports the changed one, before `qv` binds the changed node to nothing (`bv(s, x, k, v) :-
      ibind(s, x, q), qv(m9, q, k, v), docof(s, d9), docof(m9, e9), rr_cx_reach(d9, e9)`; `pv`'s through `litq`
      and `qn` alike). That is 0364 R4 at scale: the order after the driver, priced. The test is ignored until the
      move costs at most 3 times the edit in place and at most half a cold run.
    - **corpus0 again (2026-11-24),** after the hub's roll-up 112 (K4) and the reach indexes' delta, same scripts and
      host. Answers as before. Cold 9.3 s CPU (16.2 s before the roll-ups), warm 0.0 s, the move 12.6 s: its cross
      part 7.7 s, against 3.0 s when the reach indexes' readers derived again. Of the move's 42.0 M rows of joins'
      work, the big recursive component's maintain mode did 35.3 M; derived cold it does 202,510. Its heaviest lines
      are led by `rr_cx_reach`'s delta (156 rows) and then scan `pann` whole before `docof` binds it to the
      document (`bv(f, x, "inst", s) :- pann(f, x, t), pread(f, x), uinst(t, c), anc(s, c), docof(f, d9), docof(s,
      e9), rr_cx_reach(d9, e9)`: 9.96 M each). 0090 §4's priced clause let it through: it priced the mode at
      1.9e12 against a derive at 2.0e12, both far from the work done. So the reach index's delta is right, and its
      readers' lines and their price are now the cost: 0364 R4 at scale and the clause's price, edit-cost's next.
    - **The mode's lines priced under the floor (2026-11-24).** Under θ's floor (1,024 changed rows) a mode's line was
      led by its delta and taken as the program planned it, unpriced: cheap whatever its order where the delta binds
      the rest. The `bv` lines above bound only documents from `rr_cx_reach`'s 156 rows and read `pann` whole for
      each; led by `pann`'s 37, others walked every reached document's nodes (`docof` from its document). Now a
      line's delta-led order is priced with the run's sizes, and planned free to start, as past the floor, where
      it is over `REPLAN_ROWS` or reads a relation whole a delta row; the cheaper is taken, and θ's price of the
      mode prices it alike (`Model::under_floor_line`). And a stratum's own relations are sized and measured as
      kept before its lines are planned (`kept_card`): unsized, `pv` read whole was priced nearly free (2,852 for
      177,625 rows of work done), and the name walks' rechecks descended each scope (453,672 each).
      - corpus0, M1 Max, loads 9 to 24, answers as before: the move's joins' work 42.0 M → 17.4 M → 7.7 M → 4.2 M,
        against a cold run's 9.9 M; the big recursive component's mode 35.3 M → 0.28 M. CPU: cold 9.4 to 10.1 s,
        the move 8.7 to 9.0 s; its cross part 3.1 to 3.4 s against cold's 2.1 s, of which the joins 1.2 s over
        127 maintained strata, their opening 0.4 s, and the 62 strata derived again 0.7 s (3.3 M rows of work,
        `attr_open` and its companions 0.75 M of them). Outside the cross part, the base relations' versions
        (0458) take 1.35 s, against the whole of a cold run's statistics' 0.26 s: now the largest single piece.
      - The test: cold 61,261, the edit in place 6,821, the move 24,658. The move is under half a cold run, and 3.6
        times the edit in place, past the test's 3: its heaviest lines are led by `rr_cx_reach`'s 15 changed rows and
        read the documents those pairs join, which an edit in place, changing no import, does not pay.
    - **The test again, by its lines' rows (2026-11-24).** The trace now prints each heavy line's steps' rows in and
      out, and each run of the test starts with a marker (`0094 §8 run: …`), so a run's lines are read apart.
      - A mode line's `docof($n, $d)`, `$d` bound by `rr_cx_reach`'s pair and `$n` not, walked every node of the
        document to probe the next atom by each: `pv`'s line read 433 nodes for 50 of `qn`'s rows. It is now put
        after that atom, as a test of `$n`'s document, and the engine reads the atom's rows in the document's range
        of ids, `[d << 32, (d + 1) << 32)`, in an order on that column alone (`setfix::Ranged::doc`,
        `InRel::index_then` with no key): `pv` 523 → 105, `tsub` 562 → 144 twice, `rr_in_annotation_0_bv` 502 → 84,
        `bknown` 300 → 104. A stratum's own relation (`bv`'s `qv`) is not read so yet.
      - The sources phase's first run is not maintained: a stratum whose reads changed is derived whole. A path
        added derived `sl_match` again, every path against every suffix (1,297). It now cuts each name at the
        suffix lengths the registry has and looks the cut up (`sl_cut` 456 and `sl_match` 99).
      - Cold 60,594, the edit in place 6,822, the move 21,994: 3.2 times the edit. The rest of the move's excess is
        the import's: the callers' `pv` rows change with the moved name (24 gone and added, each probed into about
        15 rules, and rechecked against each of `pv`'s), and the strata over imports (`run_import`, `ext_import`,
        `open_sync`, `xknown`) are reached, which an edit in place does not reach.
      - Then (2026-11-24): a stratum's own relation read the same way (`bv`'s `qv`: `Rel::scan_within` over an order
        the plan asks for, led by the range's column); a row gone from a recursive component by levels is checked
        again at the end only by the rules that read the component (one that reads lower strata alone derived it no
        more then than now). The move 21,737, the edit 6,821.
      - Where the rest is. The sources phase's cones run their gated fixpoint over kept strata, not their rounds
        (decision 0145): with their gates ungated, the Python and C import programs do not stratify (`py_admitted`
        reads `py_listed_above` negatively in its component). So a path added derives the source-language chain whole
        (973 rows against the edit's 162). The cross part, 17,708 against 3,970, is proportional to what changed: its
        maintain mode does 4.4 rows of work per delta row read in the move and 5.5 in the edit, and the move reads
        4,062 delta rows against 720. Those are the moved definition's nodes (35 against the edit's 6, every relation
        keyed by node), the callers' references to its new id (`pv`: node ids carry the document, §2a), and the
        import's 15 pairs, each with what it derives. Its rechecks are 3,000 rows: each row gone tried by each rule of
        its relation, most by rules that never derived it, where the run's deltas say nothing of where a body fails
        (testing the changed reads' atoms first was tried and cost more).
      - The device reads the same ranges (2026-11-29). An order with no key serves every keyless scan with a range
        between constants, `lt v1 i:800` too, not a document's alone. So the CPU read 800 rows of an input where the
        device's first stage read all 2,005 and its next stage dropped the rest. The two engines then counted
        different work per step, and `text_tests_on_the_device_are_the_cpus` and
        `text_functions_on_the_device_are_the_cpus` were red from the merge into abstraction-design on.
        - A keyless stage now reads the rows of its range alone. The kernel finds them with two binary searches of
          the rows in the column's order (`join_stages.uglykl`'s `scan_rows`, and `ranged_bound` in
          `rerail_ukl_rust::join_program`). The order it searches is the rows themselves, where they are in it
          (`Stage::g_how` 1), or the CPU's order of the column in the relation's directory (2, `Relation::find_order`),
          whose entries it then walks (walk 6).
        - The host only names that order: setfix's `JoinRule::ranged_scan`, the CPU's scan's own facts, makes the
          order as the CPU's scan does. Where neither order is there to search (an order kept outside its block, or
          a view's range read through its source), the device still reads every row.
- O125's replay (`spike_o125_replay`): a session's answers equal a full run's on real commits.

### 9. One register for numbers

Decision and open-item numbers collided three times in one day (0082, O133, O135; this merge renumbered 0089 to
0091 and O133 to O137). From now on a branch reserves a number by adding a one-line stub to the trunk's register
(the decisions README, or the open items' table) before writing the record. The highest numbers after this merge
are 0094 and O141.

Open: the name of `.global` (§3), against 0093's global facts. `.shared` says what it does.

## Order of work

1. Phase 0's stored answers and read record (t23 a): removes the warm run's 4.3 s of re-measurement.
2. `#include` loading in phase 0, keyed by the module graph; 0089 stage 3.
3. 0090 steps 2–3 (in place, per-file deltas), then the replay with preorder against definition ids, sizing §2.
4. Definition ids by §2's encoding, after the preorder readers are replaced. *Built* (§2a): the default.
5. Searches (§5).
6. The git provider; events later.

## What the prior work says

- **SQL index prototype** (history index §2.16(d), D74): key by what a thing is a function of, never object identity.
  *Agrees*: §2's symbol and content keys.
- **Trap T2** (union-scoped sharing lost through scope inflation): *agrees* with §3, where each policy's rules read
  only its scope; it does not argue for narrowing the library.
- **Target architecture (03) §2**: "No DRed and no level witness". *Departs*: O125 measured DRed right and its
  over-deletion mild. 0090 §6 left the conflict to the architecture owner, who deferred it (2026-11-08), leaning
  towards exact maintenance without DRed.
