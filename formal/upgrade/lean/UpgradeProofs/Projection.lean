import UpgradeProofs.HomeSync

/-!
# Existing personal rules: legacy payload and target projection (T4)

Source correspondence: `rowStates` / `importOne` in `home-rule-sync.ts`, `storedLibraryRows` followed by
`readLibraryRow` in `rule-library.ts`, and `withCompatiblePersonalRules` in `src/setup/updater.ts`.

* P1. `Raw` represents one existing id's exact raw document bytes and complete guarded fingerprint. Attachments and
  full settings rows are canonical sorted tokens; token equality means content equality (collision freedom).
  `install` compares that fingerprint and writes atomically, as the IMMEDIATE import transaction must do.
* P2. `Target` is supplied only after loading/validating the canonical file and checking id/kind compatibility.
  Document/hash/settings tokens do not prove parser, compiler, converter equivalence or serialization correctness.
* P3. `projection` models substitution only: exact source bytes AND raw payload hash must match. The actual reader
  then validates the selected document (`readLibraryRow`); `none` means raw fallback, not that the rule cannot run.
  Raw revision/settings/attachments are checked at import, NOT rechecked by the runtime selector. Runtime revision
  is separate from the preserved raw revision. Revision-only or settings-only edits do not invalidate substitution.
* P4. Mechanical means the completed converter export's CONVERTED stamp, not arbitrary authored target syntax.
  `importOne` preserves an existing flag; authored imports conservatively set it, including JSON. New-row imports
  also set it but are outside this existing-row installation model. Export gaps/refusals are not imports.
* P5. Managed activation holds the home-rules lock across flag detection and activation; detector failures abort.
  The model covers current/state mutation, not package downloads or other preparatory effects. It does not gate
  standalone old binaries, which ignore the additive record and read the legacy payload.
* P6. An old writer editing retained legacy A has never seen authored target B. After A changes to A2, invalidating
  B's projection is necessary but NOT sufficient: a row-only reconciliation must preserve/report the conflict with
  canonical B, even if B's file is unchanged since sync. The earlier `HomeSync` no-conversion model cannot establish
  that property. `naive_export_loses_authored` is its counterexample when this distinction is omitted. Mechanical
  conversion alone is different: without authored target-only edits, exporting a new conversion can be safe.

These are abstract contract proofs, not a proof that the TypeScript/SQLite/filesystem code implements P1–P6.
-/

namespace Upgrade.Projection

structure Raw where
  document : String
  hash : Nat
  revision : Nat
  kind : Nat
  copiedFrom : Option Nat
  changedByAgent : Bool
  attachments : List (Nat × Nat)
  settings : List Nat
  deriving DecidableEq, Repr

structure Record where
  document : Nat
  sourceDocument : String
  sourceHash : Nat
  revision : Nat
  requiresNewCore : Bool
  deriving DecidableEq, Repr

structure State where
  raw : Raw
  record : Option Record
  deriving DecidableEq, Repr

/-- Validated target document and compatible attachment metadata, not a replacement legacy payload. -/
structure Target where
  document : Nat
  hash : Nat
  revision : Nat
  copiedFrom : Option Nat
  attachments : List (Nat × Nat)
  deriving DecidableEq, Repr

/-- `storedLibraryRows` substitution; validation of the chosen document is a subsequent runtime obligation. -/
def projection (s : State) : Option (Nat × Nat) :=
  s.record.bind fun r =>
    if r.sourceDocument = s.raw.document ∧ r.sourceHash = s.raw.hash then some (r.document, r.revision)
    else none

/-- `importOne` for an existing row, after the transaction's expected-fingerprint check. -/
def install (mechanical : Bool) (t : Target) (s : State) : State :=
  { raw := { s.raw with hash := t.hash, copiedFrom := t.copiedFrom, attachments := t.attachments }
    record := some ⟨t.document, s.raw.document, t.hash, t.revision,
      !mechanical || s.record.any (·.requiresNewCore)⟩ }

/-- Stale import reports refusal and preserves both the legacy row and additive record. -/
def guardedInstall (expected : Raw) (mechanical : Bool) (t : Target) (s : State) : State × Bool :=
  if s.raw = expected then (install mechanical t s, false) else (s, true)

theorem keeps_legacy_payload (mechanical : Bool) (t : Target) (s : State) :
    (install mechanical t s).raw.document = s.raw.document ∧
    (install mechanical t s).raw.revision = s.raw.revision ∧
    (install mechanical t s).raw.settings = s.raw.settings ∧
    (install mechanical t s).raw.kind = s.raw.kind ∧
    (install mechanical t s).raw.changedByAgent = s.raw.changedByAgent := by
  simp [install]

theorem installed_projection (mechanical : Bool) (t : Target) (s : State) :
    projection (install mechanical t s) = some (t.document, t.revision) := by
  simp [projection, install]

theorem stale_source (raw : Raw) (r : Record) (h : r.sourceDocument ≠ raw.document) :
    projection ⟨raw, some r⟩ = none := by
  simp [projection, h]

theorem stale_hash (raw : Raw) (r : Record) (h : r.sourceHash ≠ raw.hash) :
    projection ⟨raw, some r⟩ = none := by
  simp [projection, h]

theorem stale_fingerprint (expected : Raw) (mechanical : Bool) (t : Target) (s : State)
    (h : s.raw ≠ expected) : guardedInstall expected mechanical t s = (s, true) := by
  simp [guardedInstall, h]

theorem accepted_only_matching (expected : Raw) (mechanical : Bool) (t : Target) (s : State)
    (h : (guardedInstall expected mechanical t s).2 = false) : s.raw = expected := by
  unfold guardedInstall at h
  split at h
  · assumption
  · cases h

theorem mechanical_unflagged (t : Target) (s : State) (h : s.record.any (·.requiresNewCore) = false) :
    (install true t s).record.any (·.requiresNewCore) = false := by
  simp [install, h]

theorem authored_flagged (t : Target) (s : State) :
    (install false t s).record.any (·.requiresNewCore) = true := by
  simp [install]

theorem flag_sticky (mechanical : Bool) (t : Target) (s : State)
    (h : s.record.any (·.requiresNewCore) = true) :
    (install mechanical t s).record.any (·.requiresNewCore) = true := by
  simp [install, h]

structure Managed where
  rules : List State
  current : Nat
  stateFile : Nat
  deriving DecidableEq, Repr

def flagged (s : Managed) : Bool := s.rules.any fun r => r.record.any (·.requiresNewCore)

/-- `older` is the updater's version comparison; the abstract lock is held throughout this transition. -/
def activate (older : Bool) (target : Nat) (s : Managed) : Managed × Bool :=
  if older && flagged s then (s, true) else ({ s with current := target, stateFile := target }, false)

theorem downgrade_refuses_without_mutation (target : Nat) (s : Managed) (h : flagged s = true) :
    activate true target s = (s, true) := by
  simp [activate, h]

/-- Old binaries have no projection/flag check. Preservation is readability, not semantic equivalence. -/
def standaloneOldRead (s : State) : String := s.raw.document

theorem standalone_reads_preserved (mechanical : Bool) (t : Target) (s : State) :
    standaloneOldRead (install mechanical t s) = standaloneOldRead s := by
  rfl

/-! Synthetic executable examples; no customer rule documents. -/
def legacy : State := ⟨⟨"legacy bytes", 10, 2, 0, none, false, [(1, 0)], [7]⟩, none⟩
def target : Target := ⟨30, 11, 3, none, [(1, 1)]⟩
def converted : State := install true target legacy

/-- Canonical authored B (digest 30) unchanged since sync; an old writer changes retained A's row (11 -> 12).
A naïve row-only policy renders A2 as digest 40 and overwrites B. This is NOT a proposed reconciler. -/
def naiveRender (row : Nat) : Option HomeSync.FD := if row = 12 then some ⟨40, 1⟩ else none
def authoredOldEdit : HomeSync.St := ⟨⟨30, 1⟩, 12, some ⟨30, 1, 11, none⟩⟩
def naiveAfter : HomeSync.St := HomeSync.applyH naiveRender (fun f => f.text) authoredOldEdit

theorem naive_export_loses_authored :
    HomeSync.decideH naiveRender authoredOldEdit = .export ∧
    naiveAfter.file.text = 40 ∧ naiveAfter.file.text ≠ authoredOldEdit.file.text := by
  decide

def examples : List (String × Bool) :=
  [("mechanical retains exact bytes", converted.raw.document == legacy.raw.document),
   ("mechanical target revision, raw revision retained", projection converted == some (30, 3) && converted.raw.revision == 2),
   ("mechanical downgrade allowed", !(activate true 27 ⟨[converted], 33, 33⟩).2),
   ("authored downgrade refuses without mutation", let s : Managed := ⟨[install false target legacy], 33, 33⟩; activate true 27 s == (s, true)),
   ("mechanical cannot clear authored flag", (install true target (install false target legacy)).record.any (·.requiresNewCore)),
   ("old daemon document edit invalidates", projection { converted with raw := { converted.raw with document := "old daemon edit" } } == none),
   ("old daemon hash edit invalidates", projection { converted with raw := { converted.raw with hash := 12 } } == none),
   ("revision alone is not selector freshness", projection { converted with raw := { converted.raw with revision := 9 } } == some (30, 3)),
   ("settings edit refuses import", let s := { legacy with raw := { legacy.raw with settings := [8] } }; guardedInstall legacy.raw true target s == (s, true)),
   ("attachment edit refuses import", let s := { legacy with raw := { legacy.raw with attachments := [] } }; guardedInstall legacy.raw true target s == (s, true)),
   ("revision edit refuses import", let s := { legacy with raw := { legacy.raw with revision := 9 } }; guardedInstall legacy.raw true target s == (s, true)),
   ("provenance edit refuses import", let s := { legacy with raw := { legacy.raw with changedByAgent := true } }; guardedInstall legacy.raw true target s == (s, true)),
   ("standalone old binary ignores authored flag", standaloneOldRead (install false target legacy) == "legacy bytes"),
   ("naive row-only export overwrites canonical authored B", naiveAfter.file.text == 40 && naiveAfter.file.text != authoredOldEdit.file.text)]

example : examples.all (·.2) = true := by decide

end Upgrade.Projection
