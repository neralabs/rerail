import UpgradeProofs.HomeSync

/-!
# External old-version writes between planning and application

`applyHomeRulePlan` plans under the new home lock, which a 0.2.7 daemon does not honor. `importRules` and
`importOne` must recheck the planned row digest inside the same IMMEDIATE transaction as the row update/deletion.
The sequential `HomeSync` proofs do not establish this property. `stale_import_loses_edit` and
`stale_delete_loses_edit` show the unguarded behavior with an old daemon write AFTER planning.

`checked` specifies a guarded-action contract: before each action compare the observed row and file digests with
that action's expected state; refuse and report stale when either differs. `external` permits an arbitrary old-daemon
row write before EVERY action, not just between complete rounds. Collision freedom is assumed. For conservation of
all overwritten/deleted data the row token must cover that complete footprint, including settings/attachments.
The earlier `rowStates` omitted `rule_settings`; `row_guard_misses_settings` retains that historical counterexample.
The revised source fingerprints exact raw document/hash/revision/kind/copied-from/agent provenance, sorted
attachments and sorted full settings rows. `Projection.lean` models that complete import guard separately from
runtime source/hash substitution. Digest collision freedom and concrete serialization remain implementation
obligations. File digests include the entry and included files. Record-only actions are modeled too.

This is a specification for the revised implementation, not a proof of its TS correspondence. Assumptions:
* Q1: row comparison and any row write are one IMMEDIATE transaction, so the old writer cannot interleave WITHIN it.
* Q2: a file comparison and replacement have no intervening file editor. Plain read-then-rename does not provide
  compare-and-swap; a non-cooperating file editor can violate Q2. The row writer modeled here changes no home file.
* Q3: each action is atomic. The expected state advances after each accepted action; refusal stops this plan and is
  surfaced to the caller, rather than counted as convergence.
Safety needs no fairness or quiescence: a changed observed row is preserved and reported for every action. Progress
is only conditional: after external writers quiesce, a fresh plan and a scheduled complete application can finish.
`quiescent_run` proves execution of a fixed finite plan under that condition, not eventual quiescence or scheduler
fairness. Continuous edits may prevent termination indefinitely.
-/

namespace Upgrade.ConcurrentSync

open Upgrade.HomeSync

inductive Action where
  | row (value : Nat)
  | text (value : Nat)
  | entry (value : Nat)
  | record (value : Option Record)
  deriving DecidableEq, Repr

def applyAction (a : Action) (s : St) : St :=
  match a with
  | .row v => { s with row := v }
  | .text v => { s with file := { s.file with text := v } }
  | .entry v => { s with file := { s.file with entry := v } }
  | .record v => { s with record := v }

/-- An old daemon may write any row contents just before any migration action. -/
def external (value : Nat) (s : St) : St := { s with row := value }

structure Result where
  state : St
  stale : Bool
  deriving DecidableEq, Repr

/-- Guarded action contract. The result's `stale` bit must be reported as refusal/replan, not success. -/
def checked (expected : St) (a : Action) (current : St) : Result :=
  if current.row == expected.row && current.file == expected.file then ⟨applyAction a current, false⟩
  else ⟨current, true⟩

/-- No action can silently overwrite a changed row, even an import or explicit deletion (`row 0`). -/
theorem changed_row_preserved (expected current : St) (a : Action) (h : current.row ≠ expected.row) :
    checked expected a current = ⟨current, true⟩ := by
  simp [checked, h]

/-- The same guarantee for a changed file/entry, subject to Q2's comparison/replacement boundary. -/
theorem changed_file_preserved (expected current : St) (a : Action) (h : current.file ≠ expected.file) :
    checked expected a current = ⟨current, true⟩ := by
  simp [checked, h]

/-- Universal old-writer interleaving: any new row value before any kind of action is kept and reported. -/
theorem external_before_action (expected current : St) (a : Action) (value : Nat)
    (h : value ≠ expected.row) : checked expected a (external value current) = ⟨external value current, true⟩ := by
  exact changed_row_preserved expected (external value current) a h

/-- Even when the row matches again, accepting an action requires the observed file to match too. -/
theorem accepted_only_matching (expected current : St) (a : Action) (h : (checked expected a current).stale = false) :
    current.row = expected.row ∧ current.file = expected.file := by
  unfold checked at h
  split at h
  · rename_i hg
    simpa only [Bool.and_eq_true, beq_iff_eq] using hg
  · cases h

def runUnchecked : List Action → St → St
  | [], s => s
  | a :: rest, s => runUnchecked rest (applyAction a s)

/-- A writer schedule has an optional external row write immediately before each action. -/
def runScheduled : List (Action × Option Nat) → St → St → Result
  | [], _, current => ⟨current, false⟩
  | (a, writer) :: rest, expected, current =>
    let observed := writer.map (fun v => external v current) |>.getD current
    let result := checked expected a observed
    if result.stale then result
    else runScheduled rest (applyAction a expected) result.state

/-- Once writers quiesce and a fresh plan is taken, every action succeeds and the finite plan completes. -/
theorem quiescent_run (actions : List Action) (s : St) :
    runScheduled (actions.map (fun a => (a, none))) s s = ⟨runUnchecked actions s, false⟩ := by
  induction actions generalizing s with
  | nil => rfl
  | cons a rest ih =>
    simpa [runScheduled, checked, runUnchecked] using ih (applyAction a s)

/-- A stale schedule stops at its first action; later actions cannot erase the refusal or the external edit. -/
theorem stale_schedule_stops (expected current : St) (a : Action) (value : Nat)
    (rest : List (Action × Option Nat)) (h : value ≠ expected.row) :
    runScheduled ((a, some value) :: rest) expected current = ⟨external value current, true⟩ := by
  simp [runScheduled, external_before_action expected current a value h]

def plannedImport : St := ⟨⟨4, 3⟩, 3, some ⟨3, 3, 3, none⟩⟩
def plannedDelete : St := ⟨⟨0, 3⟩, 3, some ⟨3, 3, 3, none⟩⟩

/-- Old code imports the plan's file unconditionally: the old daemon's newer row 5 disappears. -/
theorem stale_import_loses_edit : decideH renderEx plannedImport = .import ∧
    (applyAction (.row 4) (external 5 plannedImport)).row = 4 := by decide

/-- The same race when a missing file planned deletion: even the newer row is removed. -/
theorem stale_delete_loses_edit : decideH renderEx plannedDelete = .import ∧
    (applyAction (.row 0) (external 5 plannedDelete)).row = 0 := by decide

/-- Guarding import/delete instead keeps the external edit and reports it. -/
theorem guarded_import_delete :
    checked plannedImport (.row 4) (external 5 plannedImport) = ⟨external 5 plannedImport, true⟩ ∧
    checked plannedDelete (.row 0) (external 5 plannedDelete) = ⟨external 5 plannedDelete, true⟩ := by decide

/-- The existing missing-file import deletes settings too, but the inspected row digest omits them. -/
def deleteWithRowGuard (expected current : St) (settings : Nat) : Result × Nat :=
  let result := checked expected (.row 0) current
  (result, if result.stale then settings else 0)

/-- An external settings-only edit does not change the observed row/file digests, so the row-only guard accepts
deletion and discards the edited setting. A complete-footprint guard is required for a stronger no-loss claim. -/
theorem row_guard_misses_settings :
    let afterSettingsEdit := deleteWithRowGuard plannedDelete plannedDelete 8
    afterSettingsEdit.1.stale = false ∧ afterSettingsEdit.1.state.row = 0 ∧ afterSettingsEdit.2 = 0 := by
  decide

end Upgrade.ConcurrentSync
