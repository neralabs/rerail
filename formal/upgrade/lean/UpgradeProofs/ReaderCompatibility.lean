import UpgradeProofs.Projection

/-!
# Reader capability, not a 0.3 version floor

Extension of `Projection.activate` at its compatibility seam; no new migration protocol. The old version-only
predicate permits an unflagged mechanical port on an unaware 0.3 reader, even when retained legacy syntax is
unreadable there. Preserved raw bytes do not imply compatibility with every intermediate release.

Assumptions and exact bounds:
* C1. Three reader classes: `legacy027`, `unaware03`, `homeFilesV1`. A staged-package capability marker truthfully
  identifies the last class and its implementation really reads canonical home rules/projections. This is not a
  claim about every 0.2/0.3 release or that a version number proves the capability.
* C2. Zero or one canonical rule. Four nonempty states: mechanical with validated/unvalidated legacy rollback,
  authored target-only edit, or new file without a legacy row. Raw A2 has meaning A for validated legacy027;
  canonical mechanical A3 has meaning A, authored/new B3 has meaning B. An unaware03 reader can reject A2's
  retired syntax; this is the measured intermediate-reader witness class, not a claim all raw syntax fails.
* C3. Canonical documents are validated and have the stated semantics; mechanical equivalence and validated raw
  rollback are obligations of concrete parsers/compilers/converters. The two meaning tokens abstract complete
  observable semantics. `none` is unreadable; `some []` is a successful empty read (including a missed new file).
* C4. Guard inputs are a complete, stable home inventory under the shared lock, including new canonical files;
  marker/read semantics, inventory-to-`Managed` correspondence and actual activation are runtime obligations.
  Independent reader functions below do not call the guard. Refusal preserves only modeled current/state fields.

Kernel proofs quantify over all 3 × 5 = 15 reader/home combinations (8 allowed, 7 refused); the executable matrix
covers exactly that finite domain. No rule multiplicity, concurrency, SQLite WAL/fsync, power loss, uncooperative
file writer, TypeScript or compiler implementation correctness is established. Existing projection theorems remain
unchanged, including old standalone-binary limits and the authored three-way conflict obligation.
-/

namespace Upgrade.Projection.Readers

inductive Reader where
  | legacy027 | unaware03 | homeFilesV1
  deriving DecidableEq, BEq, Repr

inductive Rule where
  | mechanical (validatedRollback : Bool)
  | authored
  | newFile
  deriving DecidableEq, Repr

abbrev Home := Option Rule

inductive Meaning where
  | a | b
  deriving DecidableEq, Repr

abbrev Read := Option (List Meaning)

/-- Validated canonical A3/B3 semantics, independent of guard decisions and reader behavior. -/
def canonicalRead : Home → Read
  | none => some []
  | some (.mechanical _) => some [.a]
  | some .authored | some .newFile => some [.b]

/-- Old raw A2 remains A even after the canonical file was authored to B; a new file has no old row. -/
def legacyRead : Home → Read
  | none => some []
  | some (.mechanical true) | some .authored => some [.a]
  | some (.mechanical false) => none
  | some .newFile => some []

/-- Unaware 0.3 ignores the projection and can reject retained raw A2's retired syntax. -/
def unawareRead : Home → Read
  | none | some .newFile => some []
  | some (.mechanical _) | some .authored => none

def readerRead : Reader → Home → Read
  | .legacy027 => legacyRead
  | .unaware03 => unawareRead
  | .homeFilesV1 => canonicalRead

def requiresNewCore : Home → Bool
  | some .authored | some .newFile => true
  | _ => false

/-- Old `activate`: only legacy027 gets the target-only flag check; every 0.3 reader is treated as capable. -/
def versionOnlyGuard (reader : Reader) (home : Home) : Bool :=
  reader != .legacy027 || !requiresNewCore home

/-- Capability policy, not a semantic-equality test: reject unaware readers for every canonical home-rule id. -/
def capabilityGuard (reader : Reader) (home : Home) : Bool :=
  match home, reader with
  | none, _ => true
  | _, .homeFilesV1 => true
  | some (.mechanical true), .legacy027 => true
  | _, _ => false

/-- Relates the counterexample predicate to the existing projection model's version-only activation seam. -/
theorem version_guard_corresponds (reader : Reader) (home : Home) (target : Nat) (s : Managed)
    (h : flagged s = requiresNewCore home) :
    (!(activate (reader == .legacy027) target s).2) = versionOnlyGuard reader home := by
  cases reader <;> cases hf : requiresNewCore home <;> simp [activate, versionOnlyGuard, h, hf] <;> rfl

/-- Safety is proved from independently defined raw/canonical reader semantics, not built into the guard. -/
theorem capability_guard_safe (reader : Reader) (home : Home) (h : capabilityGuard reader home = true) :
    readerRead reader home = canonicalRead home := by
  cases home with
  | none => cases reader <;> rfl
  | some rule =>
    cases rule with
    | mechanical validated => cases reader <;> cases validated <;> simp_all [capabilityGuard, readerRead, legacyRead, canonicalRead]
    | authored => cases reader <;> simp_all [capabilityGuard, readerRead]
    | newFile => cases reader <;> simp_all [capabilityGuard, readerRead]

theorem empty_allows (reader : Reader) : capabilityGuard reader none = true := by
  cases reader <;> rfl

theorem aware_allows (home : Home) : capabilityGuard .homeFilesV1 home = true := by
  cases home <;> rfl

theorem legacy_mechanical_allows : capabilityGuard .legacy027 (some (.mechanical true)) = true := rfl

theorem unaware_refuses (rule : Rule) : capabilityGuard .unaware03 (some rule) = false := by
  cases rule with
  | mechanical validated => cases validated <;> rfl
  | authored => rfl
  | newFile => rfl

/-- The mechanical 0.2.7 -> unaware 0.3 witness: old guard approves, but observable read semantics differ. -/
theorem version_only_counterexample :
    versionOnlyGuard .unaware03 (some (.mechanical true)) = true ∧
    readerRead .legacy027 (some (.mechanical true)) = some [.a] ∧
    readerRead .unaware03 (some (.mechanical true)) = none ∧
    canonicalRead (some (.mechanical true)) = some [.a] ∧
    readerRead .unaware03 (some (.mechanical true)) ≠ canonicalRead (some (.mechanical true)) := by
  decide

/-- Apply the capability decision at the existing `Managed` current/state seam. C4 supplies the home snapshot. -/
def activateCapable (reader : Reader) (home : Home) (target : Nat) (s : Managed) : Managed × Bool :=
  if capabilityGuard reader home then ({ s with current := target, stateFile := target }, false) else (s, true)

theorem accepted_semantics (reader : Reader) (home : Home) (target : Nat) (s : Managed)
    (h : (activateCapable reader home target s).2 = false) : readerRead reader home = canonicalRead home := by
  unfold activateCapable at h
  split at h
  · exact capability_guard_safe reader home (by assumption)
  · cases h

theorem refused_without_mutation (reader : Reader) (home : Home) (target : Nat) (s : Managed)
    (h : capabilityGuard reader home = false) : activateCapable reader home target s = (s, true) := by
  simp [activateCapable, h]

theorem aware_activation (home : Home) (target : Nat) (s : Managed) :
    activateCapable .homeFilesV1 home target s = ({ s with current := target, stateFile := target }, false) := by
  simp [activateCapable, aware_allows]

theorem legacy_mechanical_activation (target : Nat) (s : Managed) :
    activateCapable .legacy027 (some (.mechanical true)) target s =
      ({ s with current := target, stateFile := target }, false) := rfl

def readers : List Reader := [.legacy027, .unaware03, .homeFilesV1]
def homes : List Home := [none, some (.mechanical true), some (.mechanical false), some .authored, some .newFile]
def matrix : List (Reader × Home) := readers.flatMap fun reader => homes.map (reader, ·)

example : matrix.length = 15 ∧ (matrix.filter fun (r, h) => capabilityGuard r h).length = 8 := by decide

end Upgrade.Projection.Readers
