import UpgradeProofs.Config

/-!
# `rerail migrate`: the steps together

Models the runner (`src/engine/migration/upgrade-migration.ts`, `applyMigration`, decision 0809 §4) over one state
holding this computer's part (the database and the home) and the repository's part (its rule files, its
configuration files):

* `personalRules` (machine): the home sync (`HomeSync.lean`), abstract here as `sync`;
* `customRules` (repository): rules a person chose for the team (`--team`, `chosen`) written into `.rerail/rules/`
  as the converter ports them, unless the id is taken there (refused);
* `repositoryPacks` (repository): reports only (`repositoryPackRanges`); writes nothing;
* `ruleSyntax` (repository): every `.rerail` file in scope ported (`planRuleSyntaxPorts`); a file in a `path` pack's
  folder is in scope only when the configuration lists the packs (`view`);
* `configuration` (repository): `Config.migrateFixed` (`planConfigMigration` with F1's fix).

`--apply` runs the machine steps; the repository steps run only with `--repository-files` too.

## Assumptions

* M1. `sync` is idempotent, and resumable (`sync (c) = sync m` for a state `c` its crash left): `HomeSync.converges`
  and `HomeSync.export_resume`, per rule id, lift to the whole home because ids are judged independently.
* M2. `port` (UpgradeSyntax's `migrateRerailSource` with its checks; a refused file is left as it is) is idempotent:
  a ported file, or one refused, is kept by a second port. `customRules` writes `port` of the row's text (the
  custom-rules step routes exports through the same converter).
* M3. Files are keyed by rule id (`ruleIdOfText`); a step changes a file's text, never its id (0797 §3).
* M4. Each file write is atomic (temporary file renamed over), so a crash in a step leaves each file either as before
  or as after the step.
-/

set_option linter.unusedSimpArgs false

namespace Upgrade.Migration

open Upgrade Upgrade.Config

structure World (M : Type) where
  machine : M
  /-- rule files by id (`.rerail/rules/` and the `path` packs' folders); `none`: no file -/
  rules : Nat → Option Nat
  config : Files

variable {M : Type} (sync : M → M) (rows : M → Nat → Option Nat) (chosen : Nat → Bool) (port : Nat → Nat)
  (inPack : Nat → Bool) (view : Files → Option (List Entry)) (fits : Manifest → Bool) (c : Semver.Version)

def personalRules (w : World M) : World M := { w with machine := sync w.machine }

def customRules (w : World M) : World M :=
  { w with rules := fun i => if chosen i && (w.rules i).isNone then (rows w.machine i).map port else w.rules i }

def repositoryPacks (w : World M) : World M := w

/-- Whether file `i` is in the rule-syntax step's scope: `.rerail/rules/` always, a pack's folder when the packs are
read. -/
def inScope (w : World M) (i : Nat) : Bool := !inPack i || (view w.config).isSome

def ruleSyntax (w : World M) : World M :=
  { w with rules := fun i => if inScope inPack view w i then (w.rules i).map port else w.rules i }

def configuration (w : World M) : World M := { w with config := migrateFixed fits c w.config }

/-- `UPGRADE_STEP_ORDER` with each step's scope, filtered by the flags. -/
def steps (apply repositoryFiles : Bool) : List (World M → World M) :=
  (if apply then [personalRules sync] else []) ++
  (if apply && repositoryFiles then
    [customRules rows chosen port, repositoryPacks, ruleSyntax port inPack view, configuration fits c] else [])

def run (l : List (World M → World M)) (w : World M) : World M := l.foldl (fun x f => f x) w

/-- `--apply` without `--repository-files` changes no repository file. -/
theorem machine_only_frame (w : World M) :
    (run (steps sync rows chosen port inPack view fits c true false) w).rules = w.rules ∧
    (run (steps sync rows chosen port inPack view fits c true false) w).config = w.config := by
  simp [run, steps, personalRules]

/-! ## The whole run, in one formula -/

/-- The rules after `customRules` from rules `R` with rows `rs`. -/
def moved (rs : Nat → Option Nat) (R : Nat → Option Nat) : Nat → Option Nat :=
  fun i => if chosen i && (R i).isNone then (rs i).map port else R i

/-- The rules after `ruleSyntax` with scope `sc`. -/
def ported (sc : Nat → Bool) (R : Nat → Option Nat) : Nat → Option Nat :=
  fun i => if sc i then (R i).map port else R i

def scope (cfg : Files) (i : Nat) : Bool := !inPack i || (view cfg).isSome

theorem run_all (w : World M) :
    run (steps sync rows chosen port inPack view fits c true true) w =
      ⟨sync w.machine,
       ported port (scope inPack view w.config) (moved chosen port (rows (sync w.machine)) w.rules),
       migrateFixed fits c w.config⟩ := by
  rfl

/-! ## Idempotence -/

theorem moved_idem (rs : Nat → Option Nat) (R : Nat → Option Nat) : moved chosen port rs (moved chosen port rs R) = moved chosen port rs R := by
  funext i; simp only [moved]
  by_cases hc : chosen i = true <;> by_cases hr : R i = none <;> by_cases hs : rs i = none <;> simp_all

theorem moved_ported (hport : ∀ t, port (port t) = port t) (rs : Nat → Option Nat) (sc : Nat → Bool) (R : Nat → Option Nat) :
    moved chosen port rs (ported port sc (moved chosen port rs R)) = ported port sc (moved chosen port rs R) := by
  funext i; simp only [moved, ported]
  by_cases hc : chosen i = true <;> by_cases hr : R i = none <;> by_cases hs : rs i = none <;> by_cases hsc : sc i = true <;> simp_all [Option.map_map, show port ∘ port = port from funext hport]

theorem ported_idem (hport : ∀ t, port (port t) = port t) (sc : Nat → Bool) (R : Nat → Option Nat) :
    ported port sc (ported port sc R) = ported port sc R := by
  funext i; simp only [ported]
  by_cases hsc : sc i = true <;> by_cases hr : R i = none <;> simp_all [Option.map_map, show port ∘ port = port from funext hport]

/-- **Idempotence of `rerail migrate --apply --repository-files`**, when the rule-syntax step reads the packs through a
view the configuration step does not change. -/
theorem run_idem (hsync : ∀ m, sync (sync m) = sync m) (hport : ∀ t, port (port t) = port t)
    (hview : ∀ x, view (migrateFixed fits c x) = view x) (w : World M) :
    run (steps sync rows chosen port inPack view fits c true true) (run (steps sync rows chosen port inPack view fits c true true) w) =
      run (steps sync rows chosen port inPack view fits c true true) w := by
  rw [run_all, run_all]
  simp only [hsync, migrateFixed_idem]
  have hs : scope inPack view (migrateFixed fits c w.config) = scope inPack view w.config := by
    funext i; simp [scope, hview]
  rw [hs, moved_ported chosen port hport, ported_idem port hport]

/-! ## The view the rule-syntax step must read -/

/-- The packs a configuration declares, as `treeConfiguration` reads them today (`.packs?.packs ?? []` in
`planRuleSyntaxPorts`): none when both files list packs. -/
def declared (s : Files) : Option (List Entry) :=
  match s.manifest.bind (·.packs), s.packsFile with
  | some _, some _ => none
  | some a, none => some a
  | none, b => b

/-- The fix: read the packs as the configuration step will leave them. -/
def planned (s : Files) : Option (List Entry) := declared (migrateFixed fits c s)

theorem planned_stable (x : Files) : planned fits c (migrateFixed fits c x) = planned fits c x := by
  simp [planned, migrateFixed_idem]

theorem planned_crash (x : Files) (k : Nat) : planned fits c (crashedFixed fits c x k) = planned fits c x := by
  simp [planned, migrateFixed_resume]

theorem run_idem_planned (hsync : ∀ m, sync (sync m) = sync m) (hport : ∀ t, port (port t) = port t) (w : World M) :
    run (steps sync rows chosen port inPack (planned fits c) fits c true true)
        (run (steps sync rows chosen port inPack (planned fits c) fits c true true) w) =
      run (steps sync rows chosen port inPack (planned fits c) fits c true true) w :=
  run_idem sync rows chosen port inPack (planned fits c) fits c hsync hport (planned_stable fits c) w

/-- **Finding (F5).** With the view as built (`declared`), a repository whose two files list the same packs (an
interrupted `rerail config migrate`, or a merge) is ported in two runs: the first ports `.rerail/rules/` only and
says every file is ported, the configuration step then finishes the move, and the second run ports the packs' files. -/
def exPort (t : Nat) : Nat := if t = 5 then 6 else t
def exWorld : World Unit :=
  ⟨(), fun i => if i = 1 then some 5 else none,
   ⟨some [⟨1, true⟩], some ⟨PackRange.packsCore, none, some [⟨1, true⟩], none⟩⟩⟩

theorem declared_two_runs :
    let once := run (steps id (fun _ _ => none) (fun _ => false) exPort (· == 1) declared (fun _ => true) (Semver.v 0 3 3) true true) exWorld
    let twice := run (steps id (fun _ _ => none) (fun _ => false) exPort (· == 1) declared (fun _ => true) (Semver.v 0 3 3) true true) once
    once.rules 1 = some 5 ∧ twice.rules 1 = some 6 := by
  decide

/-! ## Crash and resume of the whole run -/

/-- A crash in `personalRules` (M1), in `customRules` or `ruleSyntax` (some files written, M4), or in `configuration`
(`k` of its writes), then a whole run, equals one whole run. -/
theorem resume_personal (w : World M) (mc : M) (hmc : sync mc = sync w.machine) :
    run (steps sync rows chosen port inPack view fits c true true) { w with machine := mc } =
      run (steps sync rows chosen port inPack view fits c true true) w := by
  rw [run_all, run_all]; simp [hmc]

theorem resume_custom (hsync : ∀ m, sync (sync m) = sync m) (w : World M) (Rc : Nat → Option Nat)
    (hRc : ∀ i, Rc i = w.rules i ∨ Rc i = moved chosen port (rows (sync w.machine)) w.rules i) :
    run (steps sync rows chosen port inPack view fits c true true) ⟨sync w.machine, Rc, w.config⟩ =
      run (steps sync rows chosen port inPack view fits c true true) w := by
  rw [run_all, run_all]
  simp only [hsync]
  have : moved chosen port (rows (sync w.machine)) Rc = moved chosen port (rows (sync w.machine)) w.rules := by
    funext i
    rcases hRc i with h | h
    · simp [moved, h]
    · have := congrFun (moved_idem chosen port (rows (sync w.machine)) w.rules) i
      simp only [moved] at this h ⊢
      rw [h]
      by_cases hc : chosen i = true <;> by_cases hr : w.rules i = none <;> by_cases hs : rows (sync w.machine) i = none <;> simp_all
  rw [this]

theorem resume_syntax (hsync : ∀ m, sync (sync m) = sync m) (hport : ∀ t, port (port t) = port t) (w : World M)
    (Rc : Nat → Option Nat)
    (hRc : ∀ i, Rc i = moved chosen port (rows (sync w.machine)) w.rules i ∨
      Rc i = ported port (scope inPack view w.config) (moved chosen port (rows (sync w.machine)) w.rules) i) :
    run (steps sync rows chosen port inPack view fits c true true) ⟨sync w.machine, Rc, w.config⟩ =
      run (steps sync rows chosen port inPack view fits c true true) w := by
  rw [run_all, run_all]
  simp only [hsync]
  congr 1
  funext i
  have hm := congrFun (moved_ported chosen port hport (rows (sync w.machine)) (scope inPack view w.config) w.rules) i
  rcases hRc i with h | h
  · simp only [ported, moved] at h hm ⊢
    rw [h]
    by_cases hc : chosen i = true <;> by_cases hr : w.rules i = none <;> by_cases hs : rows (sync w.machine) i = none <;>
      by_cases hsc : scope inPack view w.config i = true <;> simp_all [Option.map_map, show port ∘ port = port from funext hport]
  · simp only [ported, moved] at h hm ⊢
    rw [h]
    by_cases hc : chosen i = true <;> by_cases hr : w.rules i = none <;> by_cases hs : rows (sync w.machine) i = none <;>
      by_cases hsc : scope inPack view w.config i = true <;> simp_all [Option.map_map, show port ∘ port = port from funext hport]

theorem resume_configuration (hsync : ∀ m, sync (sync m) = sync m) (hport : ∀ t, port (port t) = port t)
    (hview : ∀ x k, view (crashedFixed fits c x k) = view x) (w : World M) (k : Nat) :
    run (steps sync rows chosen port inPack view fits c true true)
        ⟨sync w.machine, ported port (scope inPack view w.config) (moved chosen port (rows (sync w.machine)) w.rules),
         crashedFixed fits c w.config k⟩ =
      run (steps sync rows chosen port inPack view fits c true true) w := by
  rw [run_all, run_all]
  simp only [hsync, migrateFixed_resume]
  have hs : scope inPack view (crashedFixed fits c w.config k) = scope inPack view w.config := by
    funext i; simp [scope, hview]
  rw [hs, moved_ported chosen port hport, ported_idem port hport]

/-- With the fixed view, every crash point of the run resumes. -/
theorem resume_configuration_planned (hsync : ∀ m, sync (sync m) = sync m) (hport : ∀ t, port (port t) = port t)
    (w : World M) (k : Nat) :
    run (steps sync rows chosen port inPack (planned fits c) fits c true true)
        ⟨sync w.machine, ported port (scope inPack (planned fits c) w.config) (moved chosen port (rows (sync w.machine)) w.rules),
         crashedFixed fits c w.config k⟩ =
      run (steps sync rows chosen port inPack (planned fits c) fits c true true) w :=
  resume_configuration sync rows chosen port inPack (planned fits c) fits c hsync hport (planned_crash fits c) w k

/-! ## Ids: none lost, and the team move's report is exactly what it refused -/

/-- No step removes a rule file: an id with a file before has one after (M3). -/
theorem ids_kept (w : World M) (i : Nat) (h : (w.rules i).isSome) :
    ((run (steps sync rows chosen port inPack view fits c true true) w).rules i).isSome := by
  rw [run_all]
  simp only [ported, moved]
  by_cases hc : chosen i = true <;> by_cases hr : w.rules i = none <;> by_cases hsc : scope inPack view w.config i = true <;> simp_all

/-- A rule chosen for the team is moved exactly when its id is free in the repository (and its row is readable); the
rest are the step's refusals, and keep their file as it was (then ported like any). -/
def teamRefused (w : World M) (i : Nat) : Bool := chosen i && ((w.rules i).isSome || (rows (sync w.machine) i).isNone)

theorem team_report_exact (w : World M) (i : Nat) (hc : chosen i = true) :
    moved chosen port (rows (sync w.machine)) w.rules i =
      if teamRefused sync rows chosen w i then w.rules i else (rows (sync w.machine) i).map port := by
  simp only [moved, teamRefused, hc]
  by_cases hr : w.rules i = none <;> by_cases hs : rows (sync w.machine) i = none <;> simp_all

end Upgrade.Migration
