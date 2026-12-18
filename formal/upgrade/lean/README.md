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
| `UpgradeProofs/HomeSync.lean` | `decideHomeRule`, `applyHomeRulePlan` (personal rules) | one round converges; neither side's change is overwritten; an export cut short resumes |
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
fair scheduling. A row fingerprint must cover all overwritten/deleted data: the inspected implementation omits
`rule_settings`, and `row_guard_misses_settings` shows a settings-only edit can escape that guard before deletion.
This is not a claim that a filesystem read followed by rename implements compare-and-swap.
Rule-syntax scope abstracts path membership to whether packs are listed, so discovery/deduplication remain runtime
obligations. Settings conservation uses an explicit projection preserved by the converter, not a claim that every
converter preserves every setting.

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
