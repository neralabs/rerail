# Team upgrade model

These are bounded executable TLA+ models, not proofs of the TypeScript filesystem implementation.

## Run

Requires Bash, Python 3, Java 17+ and [TLA+ tools](https://github.com/tlaplus/tlaplus/releases).
Verification used TLC `2026.12.16.022133` (`7c00e6c`), Java 21, with jar SHA-256
`b6cd3c359d6b9f5ee8af6699fb8e0e87606cbbff644954fbe79fd8f4b68da6f7`.
Keep `tla2tools.jar` outside the checkout; no dependency download occurs in the runners.

```sh
export TLA2TOOLS=/absolute/path/to/tla2tools.jar
bash formal/upgrade/tla/run-all.sh /tmp/upgrade-tlc formal/upgrade/tla/jobs/designs.txt
```

The runner exits nonzero for an unexpected result, including a parser error, a failed positive check, or a
negative control that no longer produces its named invariant violation. It saves TLC output, JSON counterexamples
and readable `.steps` traces outside the checkout. Negative controls are intentional specifications of unsafe
policies; they do not suppress violations in the guarded configurations. Commands run at nice 19, with two workers
and a 2 GiB heap each; `PARALLEL`, `TLC_WORKERS` and `TLC_HEAP` override these defaults.

Individual checks:

```sh
bash formal/upgrade/tla/check.sh current --scenario configuration MigrationIdempotent
bash formal/upgrade/tla/check.sh current --scenario personal NoRuleLost
bash formal/upgrade/tla/check.sh current --scenario rollout --fair EveryRuleRunsEventually
bash formal/upgrade/tla/check-home.sh guarded
bash formal/upgrade/tla/check-home.sh reader-capability
TLC_TRACE=/tmp/home-stale.json bash formal/upgrade/tla/check-home.sh stale
python3 formal/upgrade/tla/trace.py /tmp/home-stale.json --final
```

A failing direct TLC invocation exits nonzero; only `run-all.sh` recognizes the explicitly named expected failures.

## `UpgradeTeam.tla`

`MC.tla` instantiates two people and three checkouts: p1 has main c1 and linked worktree w1; p2 has main c2.
The shared remote stands for its default branch. Commit and fast-forward push are one action; pull performs a
field-wise three-way merge, resolving conflicts to the remote side. Arbitrary manual conflict resolutions and
independent concurrent byte edits are not modeled here.

State includes each person's core and installed-pack generation, repository-applicable legacy library text, home
rule files, a separately published validated runtime projection, recorded main-checkout rules, working trees and
merge bases, invocation/crash state and historical rule ids. Retirement clears this repository's applicability;
it does not claim to delete retained legacy payloads, identities or settings from the actual database.
Versions are **0.2.7** and **the target with the repository-pack fix**, not every intervening released 0.3.x reader.
The target accepts the initial open repository-pack ranges by ordinary semver; this model does not evaluate semver
or simulate the pack step's widening of initially incompatible ranges.

Each repository write, personal file write, personal import, update, installed-pack update, downgrade, daemon
recording, team move, retirement, push and pull is a separate action. A crash clears the repository invocation,
leaving completed writes intact. Personal writes are restartable from durable state after any action. Rule text is
abstracted to legacy, ported, both (a hypothetical version-selecting loader), or absent. `Compat` says which legacy
texts retain meaning on the target; this is an input assumption, not a compiler/semantic-equivalence proof.

The default **CI bounds** retain two people and all three checkouts, one pack rule, one incompatible personal rule
and one shared movable rule, one downgrade and one repository crash. `--bounds full` also enables a second pack,
an initial team rule and a library rule created on 0.2.7. `--compat customer` means every legacy text is compatible;
it is a generic shared-text case, with no customer material. `--rename` deliberately changes a moved rule's id.

Focused scenarios exhaust all reachable states for their enabled actions, not all possible compositions:

| Scenario | Enabled actions |
|---|---|
| update | core update/downgrade, installed-pack update |
| personal | core update/downgrade, personal sync, legacy rule creation |
| configuration | core update/downgrade, repository migration/crash, push/pull |
| retirement | core update, team move, push/pull, record, retire |
| identity | core update, team move |
| rollout | update, packs, personal sync, repository migration/crash, push/pull, record |
| all | every action, including migration in any configured migrator checkout |

The full action composition remains available (`--scenario all --bounds full`) but can be very large. Passing
focused checks is not a compositional proof of it. No depth constraint silently cuts off a focused graph.

### Design configurations

- `today`: historical unsafe policy combination: strict repository-pack floor, range rewrite, in-place ports,
  non-resumable config move, no repository consent, and a hypothetical destructive once-only personal migration.
  The destructive personal policy was an early proposal, **not shipped 0.2.7/main behavior**.
- `before-home-fixes`: earlier slice contract, retained to reproduce T4/T5: ported text overwrites the compatibility
  row, and retirement has no durable-recording prerequisite.
- `current`: revised slice contract: repository-pack floor fixed, in-place repository syntax port, resumable config
  move, explicit all-scanners-updated consent, unchanged legacy personal text with a separately validated target
  projection, and recording-before-retirement. The projection-publication action is separate from file creation,
  so a crash can leave a file that is not yet published. This models mechanical ports; authored target-only edits
  and their `requires_new_core` managed-downgrade lock are outside this team graph.
- `proposed`: **counterfactual**, not the chosen implementation: current projection/recording safeguards plus a
  version-selecting beside-file repository loader, delayed config conversion and local repository-downgrade guard.
  Its additional assumptions must not be mistaken for implemented fixes.
- `proposed-m6`: the same hypothetical design with the final config move enabled.

Repository consent is modeled as truthful knowledge that every person/scanner is updated at each migration write.
Real flags are human assertions, not distributed version discovery. A later downgrade is still enabled unless the
configuration explicitly guards it. The target reports unreadable rules; 0.2.7's silent skips and ignored manifest
are intentional negative behavior, not repaired by `.engine` or a `core` key that 0.2.7 never reads.

### Properties

- `NoRuleLost`: each historically present id runs or is explicitly refused in that checkout; silent absence fails.
- `NoDoubleRule`: no two running source copies have the same id.
- `IdStable`: loaded/refused ids remain original ids. Settings are assumed to keep resolving by unchanged id;
  attachments, modes and settings payloads themselves are not modeled.
- `MigrationIdempotent`: an uninterrupted retry from every reachable state completes and a second retry is a no-op.
  This functional check assumes no external edit during that retry. It does not prove scheduler progress.
- `MixedTeamRuns`: every shared-compatible legacy rule runs for both versions throughout; stronger than reporting.
- `UpdateWritesNoRepoFile`: update/downgrade, pack update, personal sync, retirement and recording preserve all trees.
- `EveryRuleRunsEventually`: eventually every historical rule runs permanently under weak fairness of each enabled
  update, pack update, sync, record, push, pull and configured migration action. Rollout checks exclude new user
  edits, moves and downgrades; crashes are bounded. Fairness is an explicit eventual-cooperation assumption.

Rule identity stability is only the modeled id property, not a proof of equality of arbitrary rule bodies. Recorded
rules abstract one last-good main-checkout copy per id. Reader compile/quarantine decisions are assumed correct.
Projection publication assumes the implementation atomically compares the actual raw document/hash/fingerprint,
then records matching `runtime_source_document_json`/`runtime_source_hash` with the projection and attachments.
Readers must invalidate that projection when the raw source changes. The team graph has no in-place raw-row edit;
`HomeSync` separately explores stale-plan external writers, not the full projection-cache invalidation algorithm.
Neither graph proves that arbitrary old binaries can run newly authored target-only semantics. Those readers see
the preserved older payload. A `requires_new_core`/version-threshold check alone does not establish support for an
intermediate reader without the projection capability; the additional reader seam below covers that distinction.

## `HomeSync.tla`

A separate one-id model tests concurrency **within** a sync round. File/row/stamp digests represent rule content and
attachments; backup, helper preparation, payload replacement/import, config and stamp are separate apply stages.
An old daemon can change or delete the row after planning and between **any** apply stages without taking the new
lock. A file editor can change or delete the file similarly. One edit per writer and one crash bound the graph;
these edits may occur in either order, including at the final stamp boundary.

`HomeSync.cfg` checks type safety, preservation of every unacknowledged external revision, absence of stale writes,
and eventual agreement **or an explicit preserved/reported conflict**. Conflicts are not called successful syncs.
`HomeSync-stale.cfg` removes revalidation to expose a stale-plan overwrite; `HomeSync-stale-row.cfg` disables only
external file edits to isolate the old-daemon row-overwrite witness. Each digest revision is unique; this
small graph is not an unbounded ABA proof. Explicit later deletion of an already propagated revision is not loss.

Critical refinement obligations for an implementation:

1. Row digest comparison and row import/delete happen in **one immediate SQLite transaction**. A check outside the
   transaction is insufficient against the old daemon. The modeled stamp uses the transaction's resulting digest.
2. Each file apply stage observes the expected file revision, including the sync's own previous write. An atomic
   compare-and-replace or coordinated file writer is assumed. Checking bytes and later doing an unconditional rename
   does **not** satisfy this against an uncooperative editor; the model must not be cited as proving it does.
3. Abort preserves current versions and reports conflict. Backups and stamps are durable. Helper/config bytes,
   helper-path collisions, folder unreadability, multi-id shared config updates and actual filesystem atomicity are
   abstracted, not verified by these digest transitions.
4. Eventual settling assumes both external writers quiesce, finitely many crashes, and weak fairness of planning,
   applying and conflict reporting. With a writer editing forever, convergence is neither required nor claimed.

## `ReaderCapability.tla`

This small extension refines the `UpgradeTeam.NewLib`/personal-projection compatibility seam, not the full upgrade
protocol. The earlier two-reader graphs and their results remain unchanged: their `new` reader means one that
actually implements the home-files/projection contract, **not every release >=0.3**.

Three abstract readers are explicit: `legacy027` reads preserved raw text; `unaware03` lacks home-files/projection
support and reads raw text; `homeFilesV1` reads the validated canonical rule. The measured intermediate-reader case
motivates allowing raw legacy text to be unreadable to `unaware03` even when `legacy027` reads it. No native probe
is rerun by these checks, and no private rule source is included.

Finite state: one migrated home, zero or one rule, four home shapes (`empty`, `mechanical`, `authored`, `newFile`).
Mechanical raw A2 and canonical A3 both have meaning A; authored canonical B3 has meaning B while raw remains A2;
a new file has B3 with no raw row. For mechanical/authored cases the intermediate reader's raw loadability is both
true and false. There are 18 initial combinations (three readers times six home/loadability cases), followed only
by selection and, when accepted, one session. No crash, filesystem or repository state is added.

- `ReaderCapability.cfg`: the corrected capability guard permits empty homes for all readers, mechanical rollback
  for `legacy027`, and all canonical states for `homeFilesV1`. It refuses nonempty canonical homes for `unaware03`
  even if that particular raw rule happens to load, and refuses authored/new files for `legacy027`.
  `MeaningPreserved` checks every admitted session's meaning; the two refusal invariants check unsupported readers.
  `SupportedCaseNotRefused`, fair `SupportedCaseRuns` and `Completion` require actual supported progress, not just
  refusal-based safety. Weak fairness covers only the two selection/session actions, with no external edits.
- `ReaderCapability-version-only.cfg`: the old >=0.3 exemption admits `unaware03`. This targeted negative check
  starts from the mechanical home only (six initial reader/loadability cases), retaining the same meaning invariant:
  the unaware reader can accept A2, then observe `unreadable` instead of A. This is an expected counterexample.
- `ReaderCapability-deny-all.cfg`: rejecting every reader must violate `SupportedCaseNotRefused`; this negative
  control prevents a fail-closed policy from vacuously satisfying the corrected-positive completion requirements.

All three cases are registered in `jobs/designs.txt` and use the existing `run-all.sh`/`check-home.sh` driver. Run
only this extension without repeating the earlier graphs:

```sh
grep '^reader-' formal/upgrade/tla/jobs/designs.txt > /tmp/reader-capability.jobs
bash formal/upgrade/tla/run-all.sh /tmp/reader-tlc /tmp/reader-capability.jobs
```

Assumptions: reader classification/marker truth and the staged reader implementation match these abstract kinds;
validated A2/A3 have the same meaning; `homeFilesV1` faithfully evaluates canonical text. The guard knows the
canonical IDs and distinguishes validated mechanical rollback from authored/new state. This does not prove marker
detection, compiler/semantic correctness, TypeScript integration, atomic locking, SQLite WAL/fsync, power-loss
durability, or correctness against an uncooperative file writer. Existing concurrency-model limitations still apply.

No `sorry`, skipped counterexamples, axioms asserting safety, or claims of filesystem implementation proof are used.
