# 0773. A finding's span at a match span starts at the column the run gave it; a complex type string stands whole

Numbered 0726 where it was written.

Status: built. Builds on 0058 (guest strings), 0081 (regex groups as spans), 0720 (a `.rerail` finding's span and fix,
`runRr`), 0723 (the shipped rules proven against their originals) and 0725 (a finding's span at a guest's node).

## Intro

`runRr` gives each finding the span of the node its `at` names, read after the run from the file parsed and projected
again (`rr_host::spans`). A span a run makes, a `match` group's (`match("(?<kw>except)\\b.*", x)`, decision 0081), is
no node of the file's tree: its id numbers it among the spans the run's projection made for the program's patterns,
which a reader projecting the file alone does not make. Such a finding fell back to its line's text, column 1. Many
library relations place a finding at a group: Python's `bare_except(x, kw)` (E722, F707), the tsx library's
`keyword(d, t)` (a `var` in a for head), and others. The JSON originals reported the token's own column, so with the
packs shipping their `.rerail` translations (decision 0722) the conformance check found each such finding as a false
positive at column 1 beside a miss at the right column.

The run knows the column: every finding in a file has its row in the `violation` index, an output of every run
(`rr::lower`), whose `col` is the `at`'s 0-based byte column in its line, read by the run from its own `col` rows. Each
finding's own row (its relation's, `rr::lower::findings`) holds the same column beside its message.

The same check showed a second difference: a Python type string that is no plain copy of its text (escaped, or a
concatenation, `x: "Li" "st[str]"`) was a guest whose nodes were mapped into the string's pieces (decision 0058 §3),
so a finding inside it stood one byte or more into the quotes. Ruff parses such a string as a complex annotation and
places every node of it at the whole string; the JSON originals did the same.

## Decision

1. **A finding placed at its line takes the run's column.** After the findings' spans are read, each finding whose span
   is its line's text (its `at` names no node the reader can place) starts at the column the run gave its `at`: its
   line's text from that byte on, its end the line's end, as before.
2. **A finding takes its own row's column.** The column is read from the finding's own row (`col`, after `message`),
   where the run read it beside its `at`, line and message: a reader never pairs findings with columns by order. A
   first build read the columns from the `violation` index, which keys a finding by its policy, clause, code, path and
   line only, and gave a key's columns to its findings in the order of their `at`s; a group's spans are not numbered
   along the text (one pattern matched over several nodes), so findings of one line took each other's columns, each
   message beside another finding's place. A place's row and a tool call's have column 0.
3. **Nothing else moves.** A finding placed at its node (of the file or a guest, decision 0725) keeps its span; a
   finding at a `@place`, whose column is 0, keeps its line's.
4. **A complex type string stands whole.** A guest in the `annotation` grammar whose text is no plain copy of its
   string stands at the whole string (`Placement::At`), every node of it, in the run and when the reader makes it
   again (`guests::annotation_place`). A plain one is copied, as before; other grammars' strings keep their map.

The run's image is left as it is: the column is a column of the finding's row, written by every run, memo hits
included, so no recording is needed (0725's record serves guests, which the reader must make again; a column needs no
making).

## Consequences

- A finding at a regex group, a keyword token among them, is placed at the token, as the JSON original placed it.
- A rule needs no stored token (`.stored`) or `token_before` work-around to report a keyword's column in the product.
- A finding in an escaped or concatenated type string is at the string, as Ruff reports it.
- The span's end is still its line's end: the run gives no end column.
