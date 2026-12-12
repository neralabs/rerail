# 0769. The shipped packs are their `.rerail` translations; the JSON originals are kept for the proof

Numbered 0722 where it was written.

Status: built. Builds on 0720 (a pack's `.rerail` rules take options, offer fixes and name suppression comments), 0721
(a `.rerail` rule may read tool calls, or be several documents) and the pack format's "Rules written in .rerail".

## Intro

Every JSON rule of the thirteen packs that shipped JSON (blade, complexity, javascript, next, node, php, python, react,
rerail, rust, sql, typescript, vue: 977 rules) has a hand translation to `.rerail`, checked by the translation suite
(`scripts/ship/translations.ts`) against its original. The translations lived in the workbench,
`docs/rule-syntax/packs/<pack>/<id>.rerail`, beside notes and scripts, while the packs still shipped the JSON. With
0720 and 0721 the product runs everything the translations use, so the translations can ship. The django pack was
written in `.rerail` from the start and keeps its layout, which the others now take.

## Decision

1. **The translations move into the packs; the JSON rules move out.** Each `packs/<pack>/rules/<id>.json` moves, byte
   for byte, to `docs/rule-syntax/packs/<pack>/originals/<id>.json`. Each translation moves to
   `packs/<pack>/rules/<id>.rerail`, a rule of several documents with its parts (`rules/<id>.<part>.rerail`, the
   Rerail pack's seven, 0721). There is one copy of each: the alternative, keeping the translations in the workbench
   and copying them into the packs, makes two files to keep equal, and the shipped one is the one that matters.
2. **A table a translation includes is the pack's library.** The tables generated from the JSON rules (a `.rerail`
   file with no `.policy` line: 18 that rules include, in javascript, next, node, php, python, react and sql) were
   named `<id>.<table>.rerail`, as a part is. They move to `packs/<pack>/rules/lib/`, as django's library does, and
   their includes read `#include "lib/<file>"` (a pack's library file is found beside the including file). A part and
   a table so never share a name pattern, and check 1 does not take a table for a part. A generated table no rule
   includes (`eslint-no-irregular-whitespace.chars.rerail`, which its rule's regex restates and its check script
   compares) is no library: it stays a translation record, beside its scripts.
3. **The originals are proof material.** No pack lists them, no catalog loads them, no package publishes them. They
   are the translation suite's original side, run through the product's path with `originals/` as the rules
   directory; the translation side runs the shipped `.rerail` files of `packs/<pack>/rules` (parts and library
   included). `docs/rule-syntax/packs/<pack>/` keeps `originals/`, the pack's `equivalence.json` and the translation
   records (notes, batch results, and each table's generator and check script, which read the originals and write
   or check `packs/<pack>/rules/lib/`); the pack generators that wrote shipped JSON rules (`scripts/generate/packs/`)
   write the originals. The structure checks let the originals through as kept records, and REUSE annotates them
   with their pack's rules.
4. **The packs' metadata names the `.rerail` files.** `pack.json`'s `document` is `rules/<id>.rerail` (with `parts`
   where a rule has them), every other field unchanged; a `conformance.json` port's `policy` is the `.rerail` file,
   which makes the rule a port (0720 §4). Every pack states `rerail.core` 0.2.3, the release whose engine runs the
   translations as written (fixes, suppression comments, parts and tool calls need it, and every translation was
   checked on that engine), and its core range admits no core older than 0.2.1, the first that reads a rule written
   in `.rerail`. A pack below 0.2 takes a `minor` changeset, as a pack that needs a newer Rerail line does.
5. **Every consumer treats every pack alike.** The engine's tests over the translations (check-rr, their own `.test`
   blocks, lowering, dropping unreached clauses, the pack split, operation coverage) read `packs/<pack>/rules`,
   covering the same files as before. The ship bar's `rr` slice reads the shipped `.rerail` files, its `ships` slice
   the packs as the product runs them. django is one of the packs everywhere it was a pack before.
6. **A candidate ships as its translation.** Candidates stay JSON under `candidates/`. Promoting one translates it to
   `rules/<id>.rerail`, keeps its JSON as `originals/<id>.json`, and points its port at the `.rerail` file; moving a
   shipped rule back moves its original back to `candidates/rules/` and its translation out of `rules/`
   (docs/adding-rules-to-a-pack.md).
7. **A `.rerail` port is proven by its port; a rule that ports no tool, by its `.test` blocks.** Check 2 asked every
   `.rerail` rule for a `.test` block, which the translations of ports mostly do not carry (blade, complexity,
   javascript, next, node, php, rust and sql none; 869 ports in all). A JSON port was never asked for one: its port
   entry was its proof, scored against its tool's findings by check 4 and the conformance gate. A `.rerail` port is
   proven the same way, and, in a pack Rerail ships, by the translation suite against the original it replaced; check
   2 asks only a rule with no port entry for a `.test` block. The alternative, writing a `.test` block for each of the
   869 ports from the fixtures their tool's findings already score, would restate the conformance gate's evidence in
   each file. Every shipped rule that ports no tool carries one: the React pack's ten practice rules that had none take
   their `pack.json` example pair as their tests.

The proof that the translations report what the originals did (findings on the examples, tool calls, the recorded
upstream fixtures and real-code corpora; upstream conformance; fixes; options; messages and modes; suppression
comments and lint-config reading) runs from committed scripts over these two places; speed and memory against the
JSON packs are measured and reported by the ship bar, not gated.
