# Upgrade path proofs (Lean 4)

Machine-checked models of the upgrade from Rerail 0.2.x to 0.3.x (decision 0809, `rerail migrate`), each definition
naming the TypeScript function it models, and each file listing its assumptions. No Mathlib, no `sorry`, no
`native_decide`: every `decide` is checked by the kernel.

| File | Models | Proves |
|---|---|---|
| `UpgradeProofs/Order.lean` | three-way comparisons | natural, lexicographic and chained comparisons are strict total orders |
| `UpgradeProofs/Semver.lean` | node-semver 7.8.6 with `includePrerelease` (`compare`, `Comparator.test`/`intersects`, `Range.test`/`intersects`) | `cmp` is a total order; `intersects` is sound for a common witness |
| `UpgradeProofs/PackRange.lean` | `packProblem`'s core range checks (0.2.7 and main), the manifest floors | no range runs a `.rerail` pack on both 0.2.7 and 0.3.x under main's gate; `>=0.2.1` admits every 0.3.x; the ranges `config migrate` writes pass the floors they are checked against |
| `UpgradeProofs/Framework.lean` | `rerail migrate`'s runner over abstract steps | idempotent, commuting steps compose idempotently and in any order; with resumable steps a crash anywhere then a rerun equals one run |
| `UpgradeProofs/Config.lean` | `planConfigMigration`, `checkRepositoryManifestText`, each release's reader of the two files | idempotence, no loss, the crash window between writing `rerail.json` and removing `packs.json`, and a planner that closes it |
| `UpgradeProofs/HomeSync.lean` | sequential reconciliation decisions, with runtime-state tokens rather than raw legacy payloads | one round converges; neither side's change is overwritten; an export cut short resumes |
| `UpgradeProofs/Projection.lean` | existing-row `importOne`, `storedLibraryRows` substitution and managed activation guard | exact legacy bytes retained; stale source/hash rejects substitution; full stale fingerprint refuses import; authored flags refuse managed downgrade without current/state mutation |
| `UpgradeProofs/ConcurrentSync.lean` | guarded actions with an external old-daemon row writer before every action | stale import/delete counterexamples; matching-state guards preserve concurrent edits and report refusal; progress only after writer quiescence |
| `UpgradeProofs/Schema.lean` | `migrate` in `src/engine/storage/migrations.ts` | idempotent; steps without a floor keep the floor (downgrade safe) |
| `UpgradeProofs/Migration.lean` | the five steps together, machine and repository | each step and the whole run are idempotent; exact ids/settings under the stated projection assumption; crash resume with the fixed union view; personal sync must precede the team move |

## Scope and obligations

These are proofs of the definitions here, not a proof of the TypeScript filesystem implementation. JSON parsing,
path resolution, digest collision freedom, SQLite transactions, atomic replacement, settings-preserving conversion
and correspondence between tokens and complete documents are assumptions, explicitly listed beside the definitions.
The personal-rule sync is proved per id without conversion; conversion requires the subsequent import round.
Those sequential proofs do not cover concurrent old-daemon edits. `ConcurrentSync` specifies an additional guard
contract, with atomic row check/write transactions and no file editor between file check/replacement. It proves
safety under arbitrary external row writes before every action; termination requires quiescence, a fresh plan and
fair scheduling. A row fingerprint must cover all overwritten/deleted data: the revised `rowStates` includes full
`rule_settings` rows, exact raw document/hash/revision, kind, copied-from, agent provenance and attachments.
`row_guard_misses_settings` retains the earlier incomplete-guard counterexample, not a claim about that revised
source. This is not a claim that a filesystem read followed by rename implements compare-and-swap.
Rule-syntax scope abstracts path membership to whether packs are listed, so discovery/deduplication remain runtime
obligations. Settings conservation uses an explicit projection preserved by the converter, not a claim that every
converter preserves every setting.

### Legacy compatibility and target projection

Existing `library_rules.document_json` stays byte-for-byte legacy-compatible during mechanical conversion and
authored file imports. Target runtime selects `home_rule_records.runtime_document_json` only when its recorded
source document equals the exact raw bytes and its source hash equals the current raw payload hash, then
`readLibraryRow` validates the selected document. Runtime revision comes from the projection; raw revision remains
unchanged. Import checks the full expected fingerprint in the same IMMEDIATE transaction as projection/hash/
attachment/record updates. Runtime substitution does **not** recheck revision, settings or attachments: those are
import guards, not additional selector predicates.

Mechanical converter imports leave an unflagged rule unflagged; authored imports (JSON too) conservatively set
`requires_new_core`. Existing flags survive imports. Under the shared home lock, the managed updater refuses older
activation of flagged rules before changing current/state. Downloads and other preparation are outside that
no-mutation statement. Arbitrary old binaries ignore the new table/flag: preserved legacy payload is available to
them, but they cannot be forced to refuse or execute authored target-only semantics. Validation, converter semantic
equivalence, concrete hash coverage and OS/SQLite locking remain runtime obligations, not Lean-proved TS facts.

Projection invalidation alone is not reconciliation safety: after legacy A is mechanically ported, an author can
edit canonical target B while legacy stays A; an old binary subsequently edits stale A to A2. Row-only export must
not overwrite unchanged-since-sync B with A2's rendering. `naive_export_loses_authored` demonstrates that loss in the
earlier sequential policy. Preserving/reporting this authored three-way conflict is a required correspondence
obligation, not proved by `HomeSync.converges` or by stale projection rejection. Mechanical-only row edits do not
have this authored-base divergence.

The generic framework proves order independence only for commuting steps. The actual five-step model uses the
required order; `order_matters` exhibits stale text if the team move precedes personal sync. `run_all` proves the
result in the required order. Conflicts/refusals keep both sources in the model; reporting is separate from runnable
selection. The old-gate and interrupted-write counterexamples retain pre-fix definitions intentionally.

## Build

```
nice -n 19 lake build                                  # the proofs
set -o pipefail
nice -n 19 lake exe semver-diff | nice -n 19 node scripts/semver-diff.mjs
node scripts/semver-sets.mjs                            # node-semver's comparator sets for the ranges the proofs use
```

The Node scripts resolve `semver` from the working directory, or from `SEMVER_PATH` (a folder holding
`node_modules/semver`, version 7.8.6 as `package-lock.json` pins it). `lean-toolchain` pins Lean; `elan` installs it.
