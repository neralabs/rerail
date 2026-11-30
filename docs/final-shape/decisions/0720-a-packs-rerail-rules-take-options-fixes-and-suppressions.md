# 0720. A pack's `.rerail` rules take options, offer fixes and name their port's suppression comments; a pack states the core its rules need

Status: built. Builds on 0130 (`.test` blocks), 0168 (a batch's policies as one pack), 0249 (findings as typed
relations) and the pack format's "Rules written in .rerail".

## Intro

Each pack's JSON rules are being replaced by hand translations to `.rerail`, checked to report the same findings. A
pack could ship `.rerail` rules, but the product refused three things the translations use, so converting a pack would
take away what its users have:

- **Options.** A translation reads `option("name", v)` and `option_item("name", i, v)` (core.rerail). The product
  refused any `config` for a `.rerail` rule, and the engine took one set of option values a run, not one per rule.
- **Fixes.** A translation carries `fix [safe] F "title"` lines and rules ending in `=> edits`. The engine lowered
  them to nothing, and the product refused a rule with a `fix` line.
- **Suppression comments.** A translation of a port carries `suppress TOOL "rule"` lines. Check 2 refused them on
  every `.rerail` rule, and set-up's reading of a repository's lint config saw no `.rerail` rule as a port. (The
  engine applying the lines is separate work.)

And a pack whose `.rerail` rules need engine work newer than 0.2.1 had no way to say so: `RERAIL_DOCUMENTS_SINCE` was
the one floor the release scripts knew for them.

## Decision

1. **A rule's options are the names it reads; nothing declares them.** `describeRr` lists the names the rule's
   `option("name", …)` and `option_item("name", …)` atoms read, its includes' among them. A name read through a
   variable is each text the rule's own facts give the variable (`limit_rule("max", 3).` beside the library's
   `limit(o, k) :- limit_rule(o, d), option(o, v)`): the texts of a relation of facts alone that the rule reads the
   variable in, outside any aggregate. Where the policy states no fact of that relation, the read names nothing.
   Where no such relation binds the variable (a rule derives it, a run gives it, or only an aggregate reads it), the
   names cannot be listed, and the rule takes any name from a setting (`anyOption`), while a pack's `config` and a
   linter's mapping reach only the listed ones. The 123 hand translations
   that read options are written so: none declares one, and each says what an option left unset means
   (`!option("option", _)`). A value comes from where a JSON rule's does: a rule setting's `config`, a pack's `config`
   in `.rerail/packs.json`, a port's options mapped from the repository's linter config. `configureBundledCodeRule`
   refuses a name the rule does not read, as it refuses an option a JSON rule does not declare, and a value that is no
   fact (text, a number, true, false, null, or a list of them). The rule states no type, so none is checked: a value
   the rule does not expect is the rule's to give a meaning. A name its rules read by
   `option_item` alone (`listOptions`, read from the rule, not declared) takes only a list, since any other value gives
   that read no row: `configureBundledCodeRule` refuses it (`config.allow: must be an array`), and a repository's ESLint
   option of another shape is noted as not mapped, as the JSON port's declared list noted it. Where a rule means only
   some values of an option, it says so in its own logic, as facts of core.rerail's `option_takes(name, pattern,
   what)`: the values whose JSON text (`10`, `"10"`, `1.5`) the regex matches whole, and which those are in words. The
   engine runs nothing on them; `describeRr` lists them (`optionTakes`, refusing a file whose pattern is no regex it
   reads), and `configureBundledCodeRule` refuses any other value of the option (`config.ceiling: must be a whole
   number of at least 1`), as a JSON rule's declaration refused it. The complexity pack's library states its
   `ceiling` so (`[1-9][0-9]*`): a JSON number is how the option's integer reaches the facts, `to_number` reads 1.5
   as 1 and 0 flags every function, so 0, 1.5 and "10" are refused where they are set, as the JSON rules' integer
   count refused them. An option with no `option_takes` fact takes any fact value, as before; nothing else changes
   how options are read or run. That is less than a JSON rule's
   declaration checks, on purpose: the alternative was a JSON declaration in every rule file, which the first draft of
   this decision had (the converter's `.options {…}` line) and no hand-written rule carries. The rule's file is not
   rewritten: the checkout catalog keeps the values with the rule (`RerailRuleEntry.config`, and in its line of the
   catalog's version, so a changed value is a new catalog), and every run hands them over.
2. **The values reach the engine per policy, and become `option` facts.** `runRr` takes `options` by policy path.
   Policies run together read one set of `option` facts (a pack's programs share the relation, 0168), so the host
   (`rr_host::run`) runs together only the policies given the same values, each such group into its own directory
   with its values beside the run's own settings, in the one options object the run reads; `facts::repository` makes
   the `option` and `option_item` rows from it as before. Policies given no value keep running as one pack; each other
   set of values adds a run. No option may take the name of a run setting (`RUN_SETTINGS`: `inputFiles`, `dialect`,
   `toolCalls`, …): `describeRr` refuses a file that reads one, since the two share the object; the product refuses
   a `config` that names one (the description lists them, `runSettings`), and the host does not run a policy given a
   value under one, so a rule that takes any name takes none of these. The converter's generated files
   still carry `.options {…}` defaults, which the engine's own tools read as before; `describeRr` refuses a rule that
   carries one, so no pack ships one and a run's groups need not tell their defaults apart.
3. **A fix is lowered to rows of its edits, and composed into the JSON rule's fix.** For each `fix` line of a
   `.violation` V and each rule of its relation F in the same file, each of core.rerail's four built-in edits,
   ``replace(target, `text`)``, `delete(target)`, ``insert_before(target, `text`)`` and
   ``insert_after(target, `text`)``, becomes an output relation (`lower::fixes`, `rr_fixedit_<digest>`), joined with
   V's rows through F's head: per finding, the finding's columns, the target, and the value of each `$x` placeholder
   of the text, after constant columns naming the fix, rule and edit and what the edit does. An edit of a library's
   `.edit` relation (`unbrace(b)`, `remove_alias(a)`, `ensure_import(d, m, x)`) is expanded before lowering
   (`lower::edits`): F's rule becomes one rule for each of the relation's rules, the edit's arguments bound to its
   head (a text argument stands for its parameter in the relation's edits), its body added to F's and its edits in
   place of the call, expanded again up to eight relations deep, its variables (its regexes' named groups among them,
   each renamed once) renamed apart. F's rule comes out in at most 64 rules: one past that (a relation whose rules
   call it twice grows as 1 + W² a level) gives none, and its fix is not offered, as a rule whose edits do not lower
   is not; nothing is refused. Column types are those of the atoms that bind each variable; a target or placeholder
   that is a span (a column written `span` or `loc`, or a regex group of a `match` over a node) also has its line,
   column and text in the row, as the run makes such spans and the host cannot number them. A rule one of whose
   edits is not run (a list placeholder `$$$X`), whose target or placeholder no positive atom types, or which does
   not lower, gives no rows for any of its edits, and the policy's own rules are lowered as before. The host reads
   the rows back with the findings (`rr_host::fixes`): a fix's edits are those of every rule of it that has rows
   for the finding, as core.rerail's rules derive a fix's edits (a rule's only where each of its edits has a row,
   the same edit twice being one), and a finding takes its first fix, by `fix` line, whose edits compose. Each
   edit's text is filled from the file (a node's source, a span's text, a symbol, a number) and placed as
   core.rerail says the applier places it: `delete` takes, in a list (a node's parent whose children are separated
   by commas, or of a list's kind), one comma with the item, and for a target alone on its lines those lines; an
   insertion goes, in a list, with a comma, and beside a target alone on its lines on a line of its own at its
   indentation. A replaced or inserted text is
   reindented to where it lands, as core.rerail's applier says, after ast-grep's fix: a node's source put in for a
   placeholder loses, on its lines after the first, the indentation of the line it starts on, and the text's lines
   after its first take that of the line the target starts on. It is padded where it would join an identifier. The
   edits, all in the finding's file and none overlapping, are composed into one replacement `{span, text}`. That is
   the shape a JSON rule's violation carries (`CodeRuleViolationFix`): the audit records it and the steer shows it as
   a suggested fix, which Rerail never applies.
4. **A pack's rule names only the comments of the tool it ports.** A rule is a port when the pack's
   `conformance.json` has a port entry whose `policy` is its file. Check 2 lets a port's violations carry `suppress`
   lines for its tool's comments alone (ESLint's family: `eslint`, `oxlint`, `biome`; Ruff: `ruff`, `noqa`, `flake8`;
   Bandit: `nosec`; Clippy, PHPStan, Psalm, PHP_CodeSniffer and SQLFluff: their own), and refuses them on a rule with
   no port entry. Check 4 holds a `.rerail` port to the JSON port's suppression conditions (the upstream rule named on
   every violation, Oxlint's beside ESLint's, Biome's same rules), read from `describeRr`'s `violations`. Set-up's
   lint config reads a `.rerail` rule's `suppress` lines as a JSON port's `violation.suppress`
   (`RERAIL_SUPPRESS_KEYS`), so the repository's ESLint config turns it on or off and gives it options.
5. **A pack states the core its `.rerail` rules need in `package.json`, `rerail.core`.** It is a floor beside the
   ones `scripts/release/core.mjs` maps (`coreFloor`'s `stated`): once core is at that release, check 5 fails a range
   that admits an older core and the Release pull request raises it; before, the range stays, so a checkout's own
   core still loads the pack. Core never reads the field. Fixes and `suppress` lines first run in 0.2.3
   (`RERAIL_RULE_FEATURES_SINCE`), so check 5 fails a pack whose rules use either and whose `rerail.core` is
   missing or older. A rule that reads options needs no newer core: an older one runs it with none set.

`fixtures/packs/rr-curly` ships the translation of ESLint's curly as it is written and proves the path end
to end (`test/engine/catalog/rerail-rules/rerail-rule-options-fixes.test.ts`), its braces dropped through the
library's `.edit unbrace`; `rr_host::tests` proves option values per policy, a two-edit fix, each built-in edit in
and out of a list, a library's `.edit` relation and a fix whose edits overlap, in the engine.
