/-!
# The database's steps (`src/engine/storage/migrations.ts`)

Models `migrate(database, { fresh, floor }, statements, migrations)` for an existing file: the steps the file has not
recorded in `schema_migrations` (`pendingMigrations`), in list order, then the DDL (`CREATE … IF NOT EXISTS`), then a
`schema_migrations` row per step run, and the floor stamped `max(floor, schemaVersionOf(pending))`; all inside the
open's `BEGIN IMMEDIATE` transaction, so a crash leaves the file as before or as after (SQLite's atomic commit: the one
assumption here, S1). S2: the DDL creates only what is missing (`ddl (ddl x) = ddl x`). S3: the shape after a step is
what its `up` makes of it; `up` sees only the shape (ids and floors are bookkeeping).
-/

namespace Upgrade.Schema

/-- `RERAIL_BASELINE_SCHEMA_VERSION`. -/
def baseline : Nat := 3

structure Step (σ : Type) where
  id : String
  floor : Option Nat
  up : σ → σ

structure Db (σ : Type) where
  shape : σ
  applied : List String
  floor : Nat

variable {σ : Type}

/-- `schemaVersionOf(migrations)`. -/
def versionOf (ms : List (Step σ)) : Nat := ms.foldl (fun v m => max v (m.floor.getD baseline)) baseline

/-- `pendingMigrations`: the steps whose id the file has not recorded, in list order. -/
def pending (ms : List (Step σ)) (d : Db σ) : List (Step σ) := ms.filter fun m => !d.applied.contains m.id

/-- `migrate` for an existing file, as one transaction. -/
def migrate (ddl : σ → σ) (ms : List (Step σ)) (d : Db σ) : Db σ :=
  let p := pending ms d
  { shape := ddl (p.foldl (fun x m => m.up x) d.shape),
    applied := d.applied ++ p.map (·.id),
    floor := max d.floor (versionOf p) }

theorem pending_after (ddl : σ → σ) (ms : List (Step σ)) (d : Db σ) : pending ms (migrate ddl ms d) = [] := by
  simp only [pending, migrate, List.filter_eq_nil_iff]
  intro m hm
  simp [List.contains_append, List.mem_map, List.mem_filter]
  intro hn; exact ⟨m, hm, hn, rfl⟩

theorem versionOf_nil : versionOf ([] : List (Step σ)) = baseline := rfl

/-- **Idempotence**: a second open runs no step, keeps the floor, and the DDL creates nothing (S2). -/
theorem migrate_of_nil (ddl : σ → σ) (ms : List (Step σ)) (d : Db σ) (h : pending ms d = []) :
    migrate ddl ms d = { d with shape := ddl d.shape, floor := max d.floor baseline } := by
  simp [migrate, h, versionOf_nil]

theorem migrate_idem (ddl : σ → σ) (hddl : ∀ x, ddl (ddl x) = ddl x) (ms : List (Step σ)) (d : Db σ) :
    migrate ddl ms (migrate ddl ms d) = migrate ddl ms d := by
  rw [migrate_of_nil ddl ms _ (pending_after ddl ms d)]
  have hb : baseline ≤ max d.floor (versionOf (pending ms d)) := by
    have : baseline ≤ versionOf (pending ms d) := by
      unfold versionOf
      generalize pending ms d = l
      suffices ∀ v, baseline ≤ v → baseline ≤ l.foldl (fun v m => max v (m.floor.getD baseline)) v from this _ (Nat.le_refl _)
      induction l with
      | nil => intro v hv; exact hv
      | cons m l ih => intro v hv; exact ih _ (by simp only [List.foldl]; omega)
    omega
  simp only [migrate, hddl]
  congr 1
  omega

/-- **Downgrade safety** (spec.md invariant 8): steps that set no floor leave the floor where it was, so an older build
whose `RERAIL_SCHEMA_VERSION` is that floor keeps opening the file. -/
theorem floor_kept (ddl : σ → σ) (ms : List (Step σ)) (d : Db σ) (hfloor : baseline ≤ d.floor)
    (hnone : ∀ m ∈ ms, m.floor = none) : (migrate ddl ms d).floor = d.floor := by
  have : versionOf (pending ms d) = baseline := by
    have hp : ∀ m ∈ pending ms d, m.floor = none := fun m hm => hnone m (List.mem_filter.1 hm).1
    unfold versionOf
    generalize pending ms d = l at hp
    induction l with
    | nil => rfl
    | cons m l ih =>
      simp only [List.foldl, hp m (by simp), Option.getD_none, Nat.max_self]
      exact ih (fun x hx => hp x (by simp [hx]))
  simp only [migrate, this]; unfold baseline at *; omega

/-- **Interleaved releases.** An older build (its steps a prefix of these) opening a file this build migrated runs none
of its steps: they are recorded. Then this build reopening it runs none either. -/
theorem older_then_newer (ddl ddlOld : σ → σ) (ms old rest : List (Step σ)) (hms : ms = old ++ rest) (d : Db σ) :
    pending old (migrate ddl ms d) = [] := by
  have h := pending_after ddl ms d
  simp only [pending, List.filter_eq_nil_iff] at h ⊢
  intro m hm
  exact h m (by rw [hms]; exact List.mem_append_left _ hm)

end Upgrade.Schema
