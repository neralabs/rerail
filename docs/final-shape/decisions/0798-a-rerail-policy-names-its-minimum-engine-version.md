# 0798 — A `.rerail` file names its target engine version with `.engine "<semver>"`

Numbered 0796 where it was written (unicornfish-rollup-2); 0798 since main's 0796 is a `.rerail` rule turned off over budget.

**Status:** built (2026-12-07)

## Context

Rerail `0.3.0` changes `.rerail` language semantics and library contracts in ways that are not backward compatible with `0.2.x` policies or engines. Rule authors, packs, and customers need a file-level compatibility contract so an older engine never silently mis-evaluates a policy written for a newer engine, and so policies written for an older engine surface a clear upgrade signal.

We considered shipping a separate `@neralabs/rerail-lang` dependency package, or a separate language-version counter decoupled from Rerail's core release version. Neither fits repositories with standalone `.rerail` files in `.rerail/rules/` (which have no `package.json` or lockfile) and both add a second version number for users to track.

## Decision

1. **Directive syntax:** A `.rerail` rule or library file may declare `.engine "<semver>"` (one quoted valid SemVer 2.0 version without a leading `v`, at most once per file, checked by `rr::lower::engine_version`).
2. **Compatibility semantics:**
   - **Forward compatibility (hard error):** A file declaring an `.engine` version newer than `CURRENT` (in `native/crates/rr/src/code_rule_dsl/logic/rr/lower/engine_version.rs`) is refused at lowering / `describeRr` time so an older engine never silently mis-evaluates newer semantics.
   - **Backward compatibility (warning during transition):** A file declaring an `.engine` version older than `CURRENT` is allowed to run and surfaces an `engineWarning` through `describeRr` and the catalog. Omitting `.engine` is allowed for now and flagged by the `rr-engine-version` rule (`RR407` / `RR408`) in `packs/rerail`.
3. **Pack & release integration:**
   - All shipped packs stamp `.engine "0.3.0"` on their rules and pack libraries and declare `"rerail": { "core": "0.3.0" }` in `package.json`.
   - Pack conformance (`rerailEngineCoreFailure` in `conformance/pack-validation.ts`) fails any pack whose `rerail.core` is older than the highest `.engine` version declared by its `.rerail` rules.
   - `scripts/release/release-version.mjs` updates `CURRENT` in `engine_version.rs` whenever core releases a new version (`setRustEngineVersion` in `scripts/release/core.mjs`).

## Consequences

- Standalone `.rerail` files carry their own engine requirement without needing a `package.json` or external language package.
- Future engine releases automatically keep `CURRENT` in sync via the Release PR, and older cores refuse newer packs cleanly both at install/load time and in `release-packs.yml`'s released-core check.
