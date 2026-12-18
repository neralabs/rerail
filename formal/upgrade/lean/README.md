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
| `UpgradeProofs/Schema.lean` | `migrate` in `src/engine/storage/migrations.ts` | idempotent; steps without a floor keep the floor (downgrade safe) |
| `UpgradeProofs/Migration.lean` | the five steps together, machine and repository | `--apply` alone writes no repository file; the whole run is idempotent and resumes from a crash in any step when the rule-syntax step reads the packs as the configuration step leaves them |

## Build

```
lake build                                              # the proofs
lake exe semver-diff | node scripts/semver-diff.mjs     # the semver model against node-semver
node scripts/semver-sets.mjs                            # node-semver's comparator sets for the ranges the proofs use
```

The Node scripts resolve `semver` from the working directory, or from `SEMVER_PATH` (a folder holding
`node_modules/semver`, version 7.8.6 as `package-lock.json` pins it). `lean-toolchain` pins Lean; `elan` installs it.
