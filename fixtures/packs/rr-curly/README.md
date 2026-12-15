# rr-curly

A fixture pack whose one rule, `eslint-curly`, is a copy of the JavaScript pack's
`packs/javascript/rules/eslint-curly.rerail` as the rule translations write it: the translation of ESLint's `curly`
rule, written in `.rerail`. To it the copy adds only
a `.test` block. The rule reads two options (`option`, `option2`), offers a fix on each finding
(`fix add_braces`, `fix drop_braces`) and names ESLint's, Oxlint's and Biome's suppression comments (`suppress eslint
"curly"`, …). It includes core's `tsx/statements.rerail` library, as `packs/javascript/rules/eslint-curly.rerail` does.

`rules/eslint-curly.rerail` is derived from ESLint (MIT, OpenJS Foundation and other contributors), as its source is,
and `REUSE.toml` annotates it so; the pack's `license` names both licences. The pack is never published and never
validated as a whole pack: its core range is `>=0.3.0-0`, the `rerail.core` it states, as a pack's range is once core
is at the release it states. `package.stale.json` is a manifest whose range admits a core older than
the `rerail.core` it states, which pack validation refuses.
