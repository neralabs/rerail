import UpgradeProofs.PackRange
import UpgradeProofs.Framework

/-!
# `rerail config migrate`: `.rerail/packs.json` → `.rerail/rerail.json`

Models `planConfigMigration` (`src/cli/config/config-cli.ts` on the parent branch, split out of `runMigrate`; the
configuration step `src/cli/migration/steps/configuration-step.ts` applies its `writes` in order) and the manifest
check it relies on, `checkRepositoryManifestText` (`repository-manifest.ts`):

* `check` — `checkRepositoryManifestText` once the JSON parses: the running core must satisfy `core` (first); with
  `packs` or `configs`, `core` must admit no release before 0.3.2 (`admitsCoreBeforePacksFloor`); with a `channel`
  or a following pack, no release before 0.3.3, else `floored`;
* `plan` — `planConfigMigration`, branch for branch (`invalid`, `usesChannel`, `written`, `fromPacksFile`,
  `raiseCore`, `kept`, `writtenManifestProblems`);
* `apply` — the configuration step: the plan's `writes`, in order (`rerail.json` written, then `packs.json` removed).

## Assumptions

* C1. Both files parse, and every entry passes `parseDeclaredPacks` and the folder checks
  (`declaredFolderProblems`): a file that does not is refused by the planner and by every reader alike, and the planner
  writes nothing for it.
* C2. A manifest's referenced folders (`configs`) are valid under every `core` considered (`referencedFloored` and
  `referencedConfigurationProblem` are not modelled).
* C3. A range is compared as written (`written !== manifest.core` compares strings); the model's `Range` is the
  string's parse, and two different strings with one parse are not distinguished.
* C4. `fits` (at most 16 KiB) is an opaque predicate of the written manifest.
* C5. An entry's `id` is an opaque token for its identity and complete payload (path, version, folders and config);
  equal tokens mean equal complete entries. `pinned` separately exposes only the version-presence bit needed by the
  floor check. List equality preserves that payload and ordering; this model does not parse or validate it.
-/

set_option linter.unusedSimpArgs false

namespace Upgrade.Config

open Upgrade Upgrade.Semver Upgrade.PackRange Upgrade.Framework

/-- A `packs` entry (C5); `pinned` = it names a `version` (else it follows the channel, 0807). -/
structure Entry where
  id : Nat
  pinned : Bool
  deriving DecidableEq, Repr

/-- `.rerail/rerail.json`, parsed. -/
structure Manifest where
  core : Range
  channel : Option Nat
  packs : Option (List Entry)
  configs : Option (List Nat)
  deriving DecidableEq, Repr

/-- A repository's configuration files. -/
structure Files where
  packsFile : Option (List Entry)
  manifest : Option Manifest
  deriving DecidableEq, Repr

/-- `channelFloorUse`: a `channel`, or a pack without `version`. -/
def usesFloor (m : Manifest) : Bool := m.channel.isSome || (m.packs.getD []).any (fun e => !e.pinned)

inductive Check where
  | ok | floored | bad
  deriving DecidableEq, Repr

/-- `checkRepositoryManifestText` on core `c`. -/
def check (c : Version) (m : Manifest) : Check :=
  if !satisfies c m.core then .bad
  else if (m.packs.isSome || m.configs.isSome) && admitsCoreBeforePacksFloor m.core then .bad
  else if usesFloor m && admitsCoreBeforeChannelFloor m.core then .floored
  else .ok

/-- What the planner decides. -/
inductive Plan where
  | refuse
  | nothing
  /-- `raiseCore`: the manifest written back with `core` raised. -/
  | raise (m : Manifest)
  /-- the move: `rerail.json` written, then `packs.json` removed. -/
  | move (m : Manifest)
  /-- (the fix below only) `packs.json` removed. -/
  | finish
  deriving DecidableEq, Repr

/-- `writtenManifestProblems(root, text, core, packsFileStays)` is empty. -/
def writable (fits : Manifest → Bool) (c : Version) (m : Manifest) (packsFileStays : Bool) : Bool :=
  fits m && check c m == .ok && !(m.packs.isSome && packsFileStays)

/-- `planConfigMigration` without a manifest: the packs file's entries, under `>=0.3.2-0`. -/
def planNone (fits : Manifest → Bool) (c : Version) : Option (List Entry) → Plan
  | none => .nothing
  | some es =>
    if writable fits c ⟨packsCore, none, some es, none⟩ false then .move ⟨packsCore, none, some es, none⟩ else .refuse

/-- `written`: with a `channel` (or a manifest `floored` for one), the manifest's `core` when it passes the channel
floor, else `>=0.3.3-0`. -/
def writtenCore (floored : Bool) (m : Manifest) : Option Range :=
  if floored || m.channel.isSome then some (if admitsCoreBeforeChannelFloor m.core then channelCore else m.core) else none

/-- `planConfigMigration` past the manifest's check (`floored` or `ok`). -/
def planRead (fits : Manifest → Bool) (c : Version) (floored : Bool) (m : Manifest) (pf : Option (List Entry)) : Plan :=
  -- `configuration.problem`: packs listed in both files
  if !floored && m.packs.isSome && pf.isSome then .refuse
  -- `!fromPacksFile`: raise `core` when `written` differs, else nothing to move
  else if m.packs.isSome || pf.isNone then
    match writtenCore floored m with
    | some w =>
      if w != m.core then
        (if writable fits c { m with core := w } pf.isSome then .raise { m with core := w } else .refuse)
      else .nothing
    | none => .nothing
  -- `kept` must admit no release before 0.3.2 unless it was just written
  else if (writtenCore floored m).isNone && admitsCoreBeforePacksFloor m.core then .refuse
  else
    if writable fits c ⟨(writtenCore floored m).getD m.core, m.channel, pf, m.configs⟩ false
    then .move ⟨(writtenCore floored m).getD m.core, m.channel, pf, m.configs⟩ else .refuse

/-- `planConfigMigration(root, coreVersion)`. -/
def planSome (fits : Manifest → Bool) (c : Version) (m : Manifest) (pf : Option (List Entry)) : Plan :=
  match check c m with
  | .bad => .refuse
  | .floored => planRead fits c true m pf
  | .ok => planRead fits c false m pf

def plan (fits : Manifest → Bool) (c : Version) (s : Files) : Plan :=
  match s.manifest with
  | none => planNone fits c s.packsFile
  | some m => planSome fits c m s.packsFile

/-- The writes a plan makes, in order (`ConfigMigrationPlan.writes`, applied by the configuration step). -/
def writes : Plan → List (Files → Files)
  | .move m => [fun s => { s with manifest := some m }, fun s => { s with packsFile := none }]
  | .raise m => [fun s => { s with manifest := some m }]
  | .finish => [fun s => { s with packsFile := none }]
  | _ => []

def applyWrites (ws : List (Files → Files)) (s : Files) : Files := ws.foldl (fun x w => w x) s

/-- The configuration step on core `c`. -/
def migrate (fits : Manifest → Bool) (c : Version) (s : Files) : Files := applyWrites (writes (plan fits c s)) s

/-! ## Facts about the check -/

theorem check_ok_channel {c : Version} {m : Manifest} (h : check c m = .ok) (hc : m.channel.isSome = true) :
    admitsCoreBeforeChannelFloor m.core = false := by
  cases ha : admitsCoreBeforeChannelFloor m.core
  · rfl
  · unfold check at h
    simp only [usesFloor, hc, Bool.true_or, ha, Bool.and_true] at h
    split at h <;> (try split at h) <;> simp_all

theorem writable_check {fits : Manifest → Bool} {c : Version} {m : Manifest} {b : Bool}
    (h : writable fits c m b = true) : check c m = .ok ∧ fits m = true ∧ (m.packs.isSome && b) = false := by
  simp only [writable, Bool.and_eq_true, beq_iff_eq, Bool.not_eq_true'] at h
  exact ⟨h.1.2, h.1.1, h.2⟩

/-- A manifest the check accepts, whose packs are not also in a packs file and which has nothing to move, is done. -/
theorem planRead_done {fits : Manifest → Bool} {c : Version} {m : Manifest} {pf : Option (List Entry)}
    (hc : check c m = .ok) (hmove : (m.packs.isSome || pf.isNone) = true) (htwice : (m.packs.isSome && pf.isSome) = false) :
    planRead fits c false m pf = .nothing := by
  unfold planRead
  simp only [Bool.not_false, Bool.true_and, htwice, hmove, ite_true]
  simp only [Bool.false_eq_true, ite_false]
  unfold writtenCore
  cases hch : m.channel.isSome
  · simp
  · simp [check_ok_channel hc hch]

/-! ## (1) Idempotence: a move or a raise leaves nothing to do -/

theorem plan_move {fits : Manifest → Bool} {c : Version} {s : Files} {m : Manifest} (h : plan fits c s = .move m) :
    check c m = .ok ∧ m.packs = s.packsFile ∧ s.packsFile.isSome = true ∧
    m.channel = s.manifest.bind (·.channel) ∧ m.configs = s.manifest.bind (·.configs) ∧
    (s.manifest.bind (·.packs)) = none := by
  unfold plan at h
  split at h
  · rename_i hm
    unfold planNone at h
    split at h
    · cases h
    · rename_i es
      split at h
      · cases h; rename_i hw
        exact ⟨(writable_check hw).1, by simp_all, by simp_all, by simp [hm], by simp [hm], by simp [hm]⟩
      · cases h
  · rename_i m0 hm
    unfold planSome at h
    split at h
    · cases h
    all_goals
      unfold planRead at h
      split at h; · cases h
      split at h
      · split at h
        · split at h
          · split at h <;> cases h
          · cases h
        · cases h
      split at h; · cases h
      split at h
      · cases h; rename_i hw
        rename_i _ hfrom _
        simp only [Bool.or_eq_true, Option.isSome_iff_ne_none, Option.isNone_iff_eq_none, not_or] at hfrom
        obtain ⟨hp, hpf⟩ := hfrom
        refine ⟨(writable_check hw).1, rfl, ?_, by simp [hm], by simp [hm], by simp [hm]; simpa using hp⟩
        cases hq : s.packsFile
        · exact absurd hq (by simpa using hpf)
        · rfl
      · cases h

theorem plan_raise {fits : Manifest → Bool} {c : Version} {s : Files} {m : Manifest} (h : plan fits c s = .raise m) :
    check c m = .ok ∧ (m.packs.isSome || s.packsFile.isNone) = true ∧ (m.packs.isSome && s.packsFile.isSome) = false ∧
    ∃ m0, s.manifest = some m0 ∧ m = { m0 with core := m.core } := by
  unfold plan at h
  split at h
  · unfold planNone at h; split at h; · cases h
    split at h <;> cases h
  · rename_i m0 hm
    unfold planSome at h
    split at h
    · cases h
    all_goals
      unfold planRead at h
      split at h; · cases h
      split at h
      · rename_i hfrom
        split at h
        · split at h
          · split at h
            · cases h; rename_i hw
              obtain ⟨hc, _, htw⟩ := writable_check hw
              exact ⟨hc, by simpa using hfrom, htw, m0, hm, rfl⟩
            · cases h
          · cases h
        · cases h
      split at h; · cases h
      split at h <;> cases h

/-- The planner as built never plans `finish` (only the fix does). -/
theorem plan_ne_finish (fits : Manifest → Bool) (c : Version) (s : Files) : plan fits c s ≠ .finish := by
  intro hp
  unfold plan at hp; split at hp
  · unfold planNone at hp; split at hp; · cases hp
    split at hp <;> cases hp
  · unfold planSome at hp; split at hp
    · cases hp
    all_goals
      unfold planRead at hp
      split at hp; · cases hp
      split at hp
      · split at hp
        · split at hp
          · split at hp <;> cases hp
          · cases hp
        · cases hp
      split at hp; · cases hp
      split at hp <;> cases hp

theorem plan_after_move {fits : Manifest → Bool} {c : Version} {s : Files} {m : Manifest} (h : plan fits c s = .move m) :
    plan fits c ⟨none, some m⟩ = .nothing := by
  obtain ⟨hc, _⟩ := plan_move h
  simp only [plan, planSome, hc]
  exact planRead_done hc (by simp) (by simp)

theorem plan_after_raise {fits : Manifest → Bool} {c : Version} {s : Files} {m : Manifest} (h : plan fits c s = .raise m) :
    plan fits c { s with manifest := some m } = .nothing := by
  obtain ⟨hc, hfrom, htw, _⟩ := plan_raise h
  simp only [plan, planSome, hc]
  exact planRead_done hc hfrom htw

theorem migrate_of_move {fits : Manifest → Bool} {c : Version} {s : Files} {m : Manifest} (h : plan fits c s = .move m) :
    migrate fits c s = ⟨none, some m⟩ := by
  simp [migrate, h, writes, applyWrites]

/-- **Idempotence** of the configuration step. -/
theorem migrate_idem (fits : Manifest → Bool) (c : Version) (s : Files) :
    migrate fits c (migrate fits c s) = migrate fits c s := by
  cases hp : plan fits c s with
  | move m =>
    rw [migrate_of_move hp]
    simp [migrate, plan_after_move hp, writes, applyWrites]
  | raise m =>
    have : migrate fits c s = { s with manifest := some m } := by simp [migrate, hp, writes, applyWrites]
    rw [this]; simp [migrate, plan_after_raise hp, writes, applyWrites]
  | refuse => simp [migrate, hp, writes, applyWrites]
  | nothing => simp [migrate, hp, writes, applyWrites]
  | finish => exact absurd hp (plan_ne_finish fits c s)

/-! ## (3) No loss: the move carries every entry, in order, and the manifest's other values -/

/-- After a move, `.rerail/rerail.json` lists exactly `.rerail/packs.json`'s entries, as written and in their order,
keeps the `channel` and `configs` the manifest had, and nothing else lists packs. A refusal writes nothing. -/
theorem move_keeps_entries {fits : Manifest → Bool} {c : Version} {s : Files} {m : Manifest} (h : plan fits c s = .move m) :
    (migrate fits c s).manifest.bind (·.packs) = s.packsFile ∧ (migrate fits c s).packsFile = none ∧
    m.channel = s.manifest.bind (·.channel) ∧ m.configs = s.manifest.bind (·.configs) := by
  obtain ⟨_, hp, _, hch, hcf, _⟩ := plan_move h
  rw [migrate_of_move h]
  exact ⟨by simp [hp], rfl, hch, hcf⟩

theorem refuse_writes_nothing (fits : Manifest → Bool) (c : Version) (s : Files) (h : plan fits c s = .refuse) :
    migrate fits c s = s := by simp [migrate, h, writes, applyWrites]

/-! ## (5) Crash and resume: the planner as built is not resumable -/

/-- The state a crash after the first `k` writes leaves. -/
def crashed (fits : Manifest → Bool) (c : Version) (s : Files) (k : Nat) : Files :=
  applyWrites ((writes (plan fits c s)).take k) s

/-- **Counterexample (finding).** Whenever the planner moves the packs, a crash after `rerail.json` is written and
before `packs.json` is removed leaves both files listing the same packs; every later run refuses the tree, so the
migration never completes from there and the state stays one every 0.3.2+ reader refuses. -/
theorem move_crash_not_resumable {fits : Manifest → Bool} {c : Version} {s : Files} {m : Manifest}
    (h : plan fits c s = .move m) :
    plan fits c (crashed fits c s 1) = .refuse ∧ migrate fits c (crashed fits c s 1) = crashed fits c s 1 ∧
    migrate fits c (crashed fits c s 1) ≠ migrate fits c s := by
  obtain ⟨hc, hp, hpf, _⟩ := plan_move h
  have hcr : crashed fits c s 1 = ⟨s.packsFile, some m⟩ := by simp [crashed, h, writes, applyWrites]
  have hpl : plan fits c (crashed fits c s 1) = .refuse := by
    rw [hcr]; simp only [plan, planSome, hc, planRead]
    simp [hp, hpf]
  refine ⟨hpl, refuse_writes_nothing fits c _ hpl, ?_⟩
  rw [refuse_writes_nothing fits c _ hpl, migrate_of_move h, hcr]
  intro e
  have := congrArg Files.packsFile e
  simp at this
  rw [this] at hpf; simp at hpf

/-- A concrete instance: a repository with no manifest and a packs file listing two repository packs, on 0.3.3. -/
def example033 : Version := v 0 3 3
def twoPacks : Files := ⟨some [⟨1, true⟩, ⟨2, true⟩], none⟩

example : plan (fun _ => true) example033 twoPacks = .move ⟨packsCore, none, some [⟨1, true⟩, ⟨2, true⟩], none⟩ := by decide
example : plan (fun _ => true) example033 (crashed (fun _ => true) example033 twoPacks 1) = .refuse := by decide

/-! ## The fix: a rerun that finds both files listing the same packs finishes the move -/

/-- `planConfigMigration` with the fix: when the manifest the check accepts lists exactly the packs file's entries,
remove the packs file (what the interrupted move had left to do); every other state plans as before. -/
def planFixed (fits : Manifest → Bool) (c : Version) (s : Files) : Plan :=
  match s.manifest, s.packsFile with
  | some m, some es => if m.packs == some es && check c m == .ok then .finish else plan fits c s
  | _, _ => plan fits c s

def migrateFixed (fits : Manifest → Bool) (c : Version) (s : Files) : Files := applyWrites (writes (planFixed fits c s)) s

def crashedFixed (fits : Manifest → Bool) (c : Version) (s : Files) (k : Nat) : Files :=
  applyWrites ((writes (planFixed fits c s)).take k) s

/-- The fix changes the plan only where the planner refused: both files listing the same packs. -/
theorem planFixed_eq {fits : Manifest → Bool} {c : Version} {s : Files} (h : planFixed fits c s ≠ plan fits c s) :
    ∃ m es, s.manifest = some m ∧ s.packsFile = some es ∧ m.packs = some es ∧ plan fits c s = .refuse := by
  unfold planFixed at h
  split at h
  · rename_i m es hm hpf
    split at h
    · rename_i hc
      simp only [Bool.and_eq_true, beq_iff_eq] at hc
      refine ⟨m, es, hm, hpf, hc.1, ?_⟩
      simp only [plan, hm, hpf, planSome, hc.2, planRead]
      simp [hc.1]
    · exact absurd rfl h
  · exact absurd rfl h

theorem planFixed_done {fits : Manifest → Bool} {c : Version} {m : Manifest} (hc : check c m = .ok) :
    planFixed fits c ⟨none, some m⟩ = .nothing := by
  simp only [planFixed, plan, planSome, hc]
  exact planRead_done hc (by simp) (by simp)

theorem planFixed_move {fits : Manifest → Bool} {c : Version} {s : Files} {m : Manifest} (h : planFixed fits c s = .move m) :
    plan fits c s = .move m := by
  unfold planFixed at h
  split at h
  · split at h
    · cases h
    · exact h
  · exact h

theorem migrateFixed_move {fits : Manifest → Bool} {c : Version} {s : Files} {m : Manifest} (h : plan fits c s = .move m) :
    planFixed fits c s = .move m := by
  obtain ⟨_, _, _, _, _, hnp⟩ := plan_move h
  unfold planFixed
  split
  · rename_i m0 es hm _
    simp [hm] at hnp
    simp [hnp, h]
  · exact h

/-- **Idempotence** with the fix. -/
theorem migrateFixed_idem (fits : Manifest → Bool) (c : Version) (s : Files) :
    migrateFixed fits c (migrateFixed fits c s) = migrateFixed fits c s := by
  by_cases hfix : planFixed fits c s = plan fits c s
  · have e : migrateFixed fits c s = migrate fits c s := by simp [migrateFixed, migrate, hfix]
    rw [e]
    cases hp : plan fits c s with
    | move m =>
      rw [migrate_of_move hp]; obtain ⟨hc, _⟩ := plan_move hp
      simp [migrateFixed, planFixed_done hc, writes, applyWrites]
    | raise m =>
      obtain ⟨hc, hfrom, htw, _⟩ := plan_raise hp
      have : migrate fits c s = { s with manifest := some m } := by simp [migrate, hp, writes, applyWrites]
      rw [this]
      have hn : planFixed fits c { s with manifest := some m } = .nothing := by
        unfold planFixed
        split
        · rename_i m1 es hm hpf
          simp at hm; subst hm
          have hpf' : s.packsFile = some es := hpf
          have : (m.packs == some es && check c m == .ok) = false := by
            cases hmp : m.packs with
            | none => simp
            | some l => rw [hmp, hpf'] at htw; simp at htw
          simp only [this]
          exact plan_after_raise hp
        · exact plan_after_raise hp
      simp [migrateFixed, hn, writes, applyWrites]
    | refuse => have := refuse_writes_nothing fits c s hp; rw [this]; simp [migrateFixed, hfix, hp, writes, applyWrites]
    | nothing => simp [migrate, hp, writes, applyWrites, migrateFixed, hfix]
    | finish => exact absurd hp (plan_ne_finish fits c s)
  · obtain ⟨m, es, hm, hpf, hpk, _⟩ := planFixed_eq hfix
    have hc : check c m = .ok := by
      cases hq : check c m with
      | ok => rfl
      | _ => exfalso; apply hfix; simp [planFixed, hm, hpf, hpk, hq]
    have hf : planFixed fits c s = .finish := by simp [planFixed, hm, hpf, hpk, hc]
    have : migrateFixed fits c s = ⟨none, some m⟩ := by
      simp [migrateFixed, hf, writes, applyWrites]; cases s; simp_all
    rw [this]; simp [migrateFixed, planFixed_done hc, writes, applyWrites]

/-- **Crash and resume, with the fix.** A crash after any number of the step's writes, then the step again, gives
what the step gives uninterrupted. -/
theorem migrateFixed_resume (fits : Manifest → Bool) (c : Version) (s : Files) (k : Nat) :
    migrateFixed fits c (crashedFixed fits c s k) = migrateFixed fits c s := by
  cases hp : planFixed fits c s with
  | move m =>
    have hm : plan fits c s = .move m := planFixed_move hp
    obtain ⟨hc, hpk, hpf, _⟩ := plan_move hm
    have full : migrateFixed fits c s = ⟨none, some m⟩ := by
      simp [migrateFixed, hp, writes, applyWrites]
    rw [full]
    match k with
    | 0 => simp [crashedFixed, applyWrites, ← full]
    | 1 =>
      have : crashedFixed fits c s 1 = ⟨s.packsFile, some m⟩ := by simp [crashedFixed, hp, writes, applyWrites]
      rw [this]
      obtain ⟨es, hes⟩ : ∃ es, s.packsFile = some es := Option.isSome_iff_exists.1 hpf
      have hfin : planFixed fits c ⟨s.packsFile, some m⟩ = .finish := by
        rw [hes]; simp only [planFixed]; rw [hes] at hpk; simp [hpk, hc]
      simp [migrateFixed, hfin, writes, applyWrites]
    | k + 2 =>
      have : crashedFixed fits c s (k + 2) = ⟨none, some m⟩ := by
        simp [crashedFixed, hp, writes, applyWrites]
      rw [this]; simp [migrateFixed, planFixed_done hc, writes, applyWrites]
  | raise m =>
    match k with
    | 0 => simp [crashedFixed, applyWrites]
    | k + 1 =>
      have : crashedFixed fits c s (k + 1) = migrateFixed fits c s := by
        simp [crashedFixed, migrateFixed, hp, writes, applyWrites]
      rw [this, migrateFixed_idem]
  | finish =>
    match k with
    | 0 => simp [crashedFixed, applyWrites]
    | k + 1 =>
      have : crashedFixed fits c s (k + 1) = migrateFixed fits c s := by
        simp [crashedFixed, migrateFixed, hp, writes, applyWrites]
      rw [this, migrateFixed_idem]
  | refuse => simp [crashedFixed, applyWrites, hp, writes]
  | nothing => simp [crashedFixed, applyWrites, hp, writes]

/-! ## Mixed versions: what each release reads after the move

Each release's reader of the two files (spec.md §0's matrix, from the tags): 0.2.x reads `.rerail/packs.json` only
and has no manifest reader; 0.3.0 and 0.3.1 check `core` and refuse any key past it; 0.3.2 reads `packs` and
`configs`, and refuses `channel` and a pack without `version`; 0.3.3 and later read everything. `loud` is a refusal
with a message (an upgrade message or a named problem): the scan fails and sessions say why. -/

inductive Read where
  | runs (es : List Entry)
  | loud
  deriving DecidableEq, Repr

def reads (r : Version) (s : Files) : Read :=
  if cmp r floor030 == .lt then .runs (s.packsFile.getD [])
  else match s.manifest with
    | none => .runs (s.packsFile.getD [])
    | some m =>
      if !satisfies r m.core then .loud
      else if cmp r packsFloor == .lt then
        (if m.packs.isSome || m.configs.isSome || m.channel.isSome then .loud else .runs (s.packsFile.getD []))
      else if cmp r channelFloor == .lt && usesFloor m then .loud
      else if (m.packs.isSome || m.configs.isSome) && admitsCoreBeforePacksFloor m.core then .loud
      else if usesFloor m && admitsCoreBeforeChannelFloor m.core then .loud
      else if m.packs.isSome && s.packsFile.isSome then .loud
      else .runs (m.packs.getD (s.packsFile.getD []))

/-- **Mixed versions after the move.** A release before 0.3.0 reads no packs at all: the repository's packs are
silently gone for it (0800 §7, the documented limit; spec.md invariant 7's one exception). Every later release
either runs exactly the entries `.rerail/packs.json` had, or refuses loudly: none runs a part of them. -/
theorem move_readers {fits : Manifest → Bool} {c : Version} {s : Files} {m : Manifest} (h : plan fits c s = .move m)
    (r : Version) :
    (cmp r floor030 = .lt → reads r (migrate fits c s) = .runs [] ∧ reads r s = .runs (s.packsFile.getD [])) ∧
    (cmp r floor030 ≠ .lt → reads r (migrate fits c s) = .loud ∨ reads r (migrate fits c s) = .runs (s.packsFile.getD [])) := by
  obtain ⟨_, hpk, _⟩ := plan_move h
  rw [migrate_of_move h]
  refine ⟨fun hr => by simp [reads, hr], fun hr => ?_⟩
  have hr' : (cmp r floor030 == .lt) = false := by simpa using hr
  simp only [reads, hr', Bool.false_eq_true, ite_false, hpk]
  split <;> (try split) <;> (try split) <;> (try split) <;> (try split) <;> (try split) <;> simp_all

/-- On a release the written manifest admits, at or past the channel floor, the move changes nothing that runs. -/
theorem move_runs_same {fits : Manifest → Bool} {c : Version} {s : Files} {m : Manifest} (h : plan fits c s = .move m)
    (r : Version) (hr : check r m = .ok) (h33 : cmp r channelFloor ≠ .lt) :
    reads r (migrate fits c s) = .runs (s.packsFile.getD []) := by
  obtain ⟨_, hpk, _⟩ := plan_move h
  rw [migrate_of_move h]
  have h30 : (cmp r floor030 == .lt) = false := by
    have : cmp floor030 channelFloor = .lt := by decide
    have := cmp_lawful.lt_le _ _ _ this (cmp_lawful.not_gt_of_not_lt _ _ h33)
    simp [cmp_gt_iff.2 this]
  have h32 : (cmp r packsFloor == .lt) = false := by
    have : cmp packsFloor channelFloor = .lt := by decide
    have := cmp_lawful.lt_le _ _ _ this (cmp_lawful.not_gt_of_not_lt _ _ h33)
    simp [cmp_gt_iff.2 this]
  have h33' : (cmp r channelFloor == .lt) = false := by simpa using h33
  unfold check at hr
  simp only [reads, h30, h32, h33', hpk, Bool.false_eq_true, ite_false, Bool.false_and]
  split at hr <;> (try split at hr) <;> (try split at hr) <;> simp_all

/-- That repository on each release: 0.2.7 loses both packs silently; 0.3.0 and 0.3.1 refuse loudly; 0.3.2 and
0.3.3 run both. -/
example :
    reads v027 (migrate (fun _ => true) example033 twoPacks) = .runs [] ∧
    reads (v 0 3 1) (migrate (fun _ => true) example033 twoPacks) = .loud ∧
    reads (v 0 3 2) (migrate (fun _ => true) example033 twoPacks) = .runs [⟨1, true⟩, ⟨2, true⟩] ∧
    reads (v 0 3 3) (migrate (fun _ => true) example033 twoPacks) = .runs [⟨1, true⟩, ⟨2, true⟩] := by decide

end Upgrade.Config
