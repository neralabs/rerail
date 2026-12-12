# 0770. The shipped `.rerail` rules are proven against their JSON originals

Numbered 0723 where it was written.

Status: built. Builds on 0720 (a pack's `.rerail` rules take options, offer fixes and name suppression comments), 0721
(tool calls and parts) and 0722 (the shipped packs' rules are their `.rerail` translations; the originals are pinned
for the proof).

## Intro

The shipped packs' rules move from JSON documents to their hand translations in `.rerail` (0722). The translation
suite (`scripts/ship/translations.ts`) compares each rule's findings both ways on the pack's examples, its recorded
upstream fixtures and real code. It does not compare what else a user meets of a rule: the upstream conformance suite's
cases, the messages and fixes of its findings, its options, what the catalog states of it, the suppression comments it
honours, and what set-up reads of a repository's lint config for it. And the runners that stand for the product
(`scripts/ship/product-run.ts`, `conformance/languages/`) ran JSON documents only, so a switched pack could not be
measured or scored at all.

## Decision

1. **The product-path runners run `.rerail` rules as the product does.** `product-run.ts` reads a rules dir's
   `.rerail` rules as the catalog reads a pack's (`describeRerailPolicies`; a file with no `.policy` line is a table,
   not a rule; a part is the rule whose `.policy` it names) and runs them as an audit does (`runRerailPolicies`: a child
   process with the runner's budgets), with the same output as for JSON documents; `--options` sets option values as
   a rule setting's `config` does on either kind, `--details` adds each finding's message and fix. The conformance
   runner scores a port whose `policy` is `rules/<id>.rerail` (with the `parts` pack.json lists) through the same
   runner, per upstream case: a fixture unit's files are the run's `inputFiles` in the tool's fixtures directory, and a
   sample rule's samples in its samples tree. A run reads its policies once, most of a small unit's cost, so the units a
   set of `.rerail` rules covers run together, 500 to a run (`RERAIL_BATCH_UNITS`), each unit's findings and failures
   shared back to it by path. A unit's recorded `languageOptions` reach only JSON documents: a `.rerail` run parses each
   file by its extension and has no per-file parser option. The gates read a `.rerail` port: `loads` is the engine
   reading every document and what it includes, each of the rule's id, a mode a pack can ship, and a run that reads
   each file type upstream lints (`rerailSelects`); `compact` reports its documents' size, since the expansion checks
   measure a JSON document's clauses; `bundled-load` reads the pack whole as the catalog does (`readRulePack`).
2. **Parity checks compare what the translation suite does not** (`scripts/ship/parity/parity.ts`, `npm run parity:check`;
   decisions in `parity/parity-model.ts`; the originals and translations found by `parity/parity-layout.ts`). `conformance` scores
   the pack both ways (`RunOptions.documents`), every fixture unit and judged sample a case (`RunOptions.cases`): each
   case the original passes, the translation must pass. `messages` and `fixes` pair the findings both sides report at
   one place (rule, path, line, code, column) on the translation suite's corpora: the rendered messages equal, and the
   fixes, each applied to its file, make the same file; a translation's fix that differs or is the translation's alone
   must parse (no syntax error the file did not have, by the conformance runner's syntax probes) and, run again on the
   fixed file, its rule must no longer report there. `options` checks that every option an original declares is one
   its translation reads, and runs both sides with each option alone at each value its type and document give (its
   default set explicitly, each `$option` case, a flipped boolean, each enum value, boundary integers, a list and a
   pattern) and at upstream's recommended options. `metadata`, `suppression` and `lintConfig` read both sides as pack
   directories through the product's catalog (`readRuleCatalog`): each rule's mode, description and codes, each
   port's suppression names per linter (`portsOf`), and set-up's reading (`readRepositoryLintConfig`) of two
   repositories' lint configs naming every ported rule, all on with options other than their defaults, then all off.
3. **Every difference is listed with who is right.** A pack's `docs/rule-syntax/packs/<pack>/parity.json`
   (`rerail.translation-parity/v1`) lists, by check and rule, each difference with `right`, `reason` (its evidence)
   and `observed`, the run's own account of it. A check fails on a difference not listed, one listed as anything but
   `right: translation`, one whose observation changed, and an entry the run no longer finds; `--record` writes the
   run's observations in, new ones `right: unknown`. No upstream fixed output is recorded in the test data (expected
   findings only), so fixes are judged by parsing and by the finding going, not against upstream's text. A
   tool-call rule is compared on calls by the translation suite, not run here, and a corpus the pack has none of (no
   examples, no upstream recording) is not compared: each is a note in the report, not a problem. An original with no
   translation, or a corpus the run should have and finds not prepared, fails the checks.

## Consequences

A switched pack is measured (`shipbar.ts`'s `ships` slice runs its `.rerail` rules through `product-run.ts`), scored by
the conformance gate in CI as its JSON rules were, and proven against its originals by `npm run parity:check -- --all`
beside `npm run translations:check -- --all`. The fixture units of one `.rerail` run share its corpus: a rule that reads
across files sees the other units', which ESLint's cases, linted one by one, never do; a case that passes alone and
fails in a run, or the other way, shows as a difference from its original in the conformance check.
