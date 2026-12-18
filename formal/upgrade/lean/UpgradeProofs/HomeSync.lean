/-!
# Personal rules: the sync between `$RERAIL_HOME/rules/` and `library_rules`

Models, for one rule id, UpgradeCustomRules' sequential reconciliation decisions
(`src/engine/catalog/home-rules/home-rule-sync.ts`). Row tokens here are logical reconciled runtime state, NOT a
claim that imports overwrite `library_rules.document_json`. Existing legacy payloads remain unchanged; the target
document is an additive projection (`Projection.lean`). This earlier sequential model does not represent those two
documents separately. In particular, an authored target B can diverge from preserved legacy A; an old writer's A2
must not overwrite unchanged-since-sync B merely because the row changed. `Projection.naive_export_loses_authored`
exhibits that limit; such cases require three-way conflict handling outside H1–H5:

* `decideH` — `decideHomeRule`, branch for branch (the `duplicate` and `unlisted` refusals left out: they write
  nothing);
* `applyH` — `applyHomeRulePlan` for one id: an export records its target as `pending_*` (one transaction), writes
  `rules.json` (the entry), then the rule file (the text), then records it synced (one transaction); an import is one
  transaction (`importOne`, or the removal of the row, its attachments and settings when the file was removed); `adopt`
  and `forget` write the record; `conflict` and `unrenderable` write nothing of the state modelled here (a conflict
  copy goes to `rules-conflicts/`, outside both sides).

## Assumptions

* H1. Digests are collision-free: equal digests are equal contents. `0` is `ABSENT`.
* H2. `render` (the row rendered as files) is a function of the row's digest; `render 0 = none`. Its entry digest
  depends on the repositories this machine knows (`entryDigest(…, known)`): the model holds `known` fixed during a
  sync.
* H3. The included files measured with the record's helpers and with the rendering's agree (`fileAsRendered` is the
  file's digests when the row renders).
* H4. An import records the digests it read and its reconciled runtime state (`importOne`), and `render` of that
  state is those digests (a file imported and rendered back is the same file). This abstracts the validated
  projection, raw-row hash/attachment updates and sync record transaction, not replacement of the legacy document.
* H5. No conversion: an export of a converted `.rerail` text records `CONVERTED` and the next round imports it; that
  round is an import, which H4 covers.
-/

set_option linter.unusedSimpArgs false

namespace Upgrade.HomeSync

/-- `FileDigests`: the rule file's text (with its included files) and its `rules.json` entry. -/
structure FD where
  text : Nat
  entry : Nat
  deriving DecidableEq, Repr

/-- `RecordDigests` (`home_rule_records`): the last agreed state, and the export under way. -/
structure Record where
  text : Nat
  entry : Nat
  row : Nat
  pending : Option (FD × Nat)
  deriving DecidableEq, Repr

/-- One rule id's state: its files, its row's digest, its record. -/
structure St where
  file : FD
  row : Nat
  record : Option Record
  deriving DecidableEq, Repr

inductive Decision where
  | none | export | import | adopt | forget | conflict | unrenderable
  deriving DecidableEq, Repr

variable (render : Nat → Option FD)

/-- `fileAsRendered` (H3). -/
def fileAsRendered (s : St) : Option FD := (render s.row).map fun _ => s.file

/-- The export under way, recorded as `pending`, is ours to finish: the row is the one it was for, and each part of
the files is as last agreed or as the export writes it. -/
def resumeOk (s : St) : Bool :=
  match s.record with
  | some rec => match rec.pending with
    | some (p, prow) =>
      (s.row == prow) &&
      ((s.file.text == rec.text || (if p.text == 0 then some s.file.text else (fileAsRendered render s).map (·.text)) == some p.text) &&
       (s.file.entry == rec.entry || s.file.entry == p.entry))
    | none => false
  | none => false

/-- `same`: the row rendered is the files. -/
def sameR (s : St) : Bool :=
  match render s.row, fileAsRendered render s with
  | some r, some f => r.text == f.text && r.entry == f.entry
  | _, _ => false

/-- `decideHomeRule` past the pending check, with a record. -/
def decideRec (s : St) (rec : Record) : Decision :=
  if !(s.file.text != rec.text || s.file.entry != rec.entry) && !(s.row != rec.row) then .none
  else if (s.file.text != rec.text || s.file.entry != rec.entry) && !(s.row != rec.row) then
    (if s.file.text == 0 && s.row == 0 then .forget else .import)
  else if !(s.file.text != rec.text || s.file.entry != rec.entry) then
    (if s.row == 0 then (if s.file.text == 0 then .forget else .export)
     else if (render s.row).isNone then .unrenderable else .export)
  else if s.row == 0 && s.file.text == 0 then .forget
  else if sameR render s then .adopt else .conflict

/-- `decideHomeRule` past the pending check, without a record. An entry a person left without its file, which the row
does not render to, is a conflict (F2's fix, `57dc3559d9`). -/
def decideNew (s : St) : Decision :=
  if s.file.text == 0 && s.row == 0 then .none
  else if s.file.text == 0 then
    (match render s.row with
     | none => .unrenderable
     | some r => if s.file.entry == 0 || s.file.entry == r.entry then .export else .conflict)
  else if s.row == 0 then .import
  else if sameR render s then .adopt
  else if (match render s.row with
      | some r => r.text == s.file.text && s.file.entry == 0
      | none => false) then .export
  else .conflict

/-- `decideHomeRule`. -/
def decideH (s : St) : Decision :=
  if resumeOk render s then .export
  else match s.record with
    | some rec => decideRec render s rec
    | none => decideNew render s

/-- The export's target: the row rendered, or nothing (the row is gone: the file is moved out). -/
def target (s : St) : FD := (render s.row).getD ⟨0, 0⟩

/-- The export's writes, in order: record `pending` (a new record's base is the files as they are, F2's fix),
`rules.json`, the rule file, record synced. -/
def exportWrites (s : St) : List (St → St) :=
  [ fun x => { x with record := some (match x.record with
                | some rec => { rec with pending := some (target render s, s.row) }
                | none => ⟨x.file.text, x.file.entry, 0, some (target render s, s.row)⟩) },
    fun x => { x with file := { x.file with entry := (target render s).entry } },
    fun x => { x with file := { x.file with text := (target render s).text } },
    fun x => { x with record := if s.row == 0 then none
                                 else some ⟨(target render s).text, (target render s).entry, s.row, none⟩ } ]

def runW (ws : List (St → St)) (x : St) : St := ws.foldl (fun y w => w y) x

/-- One round for the id (`applyHomeRulePlan`); `rowOf` is the row an import writes (H4). -/
def applyH (rowOf : FD → Nat) (s : St) : St :=
  match decideH render s with
  | .export => runW (exportWrites render s) s
  | .import =>
    if s.file.text == 0 then { s with row := 0, record := none }
    else { s with row := rowOf s.file, record := some ⟨s.file.text, s.file.entry, rowOf s.file, none⟩ }
  | .adopt => { s with record := some ⟨s.file.text, s.file.entry, s.row, none⟩ }
  | .forget => { s with record := none }
  | _ => s

/-- The state a crash after the export's first `k` writes leaves. -/
def crashedH (s : St) (k : Nat) : St := runW ((exportWrites render s).take k) s

/-! ## Convergence: after one round, nothing is left to do -/

/-- H2 and H4. -/
structure Render (rowOf : FD → Nat) : Prop where
  absent : render 0 = none
  roundTrip : ∀ f : FD, f.text ≠ 0 → rowOf f ≠ 0 ∧ render (rowOf f) = some f

theorem decide_synced (s : St) (t e r : Nat) (h : s.record = some ⟨t, e, r, none⟩)
    (ht : s.file.text = t) (he : s.file.entry = e) (hr : s.row = r) : decideH render s = .none := by
  simp [decideH, resumeOk, h, decideRec, ht, he, hr]

theorem decide_empty (s : St) (h : s.record = none) (ht : s.file.text = 0) (hr : s.row = 0) :
    decideH render s = .none := by
  simp [decideH, resumeOk, h, decideNew, ht, hr]

/-- The export's writes end where the target says, whatever state they start from. -/
theorem runW_export (s x : St) :
    runW (exportWrites render s) x =
      ⟨⟨(target render s).text, (target render s).entry⟩, x.row,
       if s.row == 0 then none else some ⟨(target render s).text, (target render s).entry, s.row, none⟩⟩ := by
  simp [runW, exportWrites]

theorem forget_spec (s : St) (h : decideH render s = .forget) : s.file.text = 0 ∧ s.row = 0 := by
  unfold decideH at h
  split at h; · cases h
  split at h
  · unfold decideRec at h
    repeat' split at h
    all_goals (try (cases h; done))
    all_goals simp_all
  · unfold decideNew at h
    repeat' split at h
    all_goals (try (cases h; done))
    all_goals simp_all

/-- **Convergence.** A round that writes leaves the id in step: the next round's decision is `none`, so
`syncHomeRules`' loop stops. -/
theorem converges {rowOf : FD → Nat} (hR : Render render rowOf) (s : St)
    (hd : decideH render s = .export ∨ decideH render s = .import ∨ decideH render s = .adopt ∨ decideH render s = .forget) :
    decideH render (applyH render rowOf s) = .none := by
  rcases hd with hd | hd | hd | hd
  · have e : applyH render rowOf s = runW (exportWrites render s) s := by simp [applyH, hd]
    rw [e, runW_export]
    by_cases h0 : s.row = 0
    · apply decide_empty render _ (by simp [h0]) (by simp [target, h0, hR.absent]) (by simp [h0])
    · have h0' : (s.row == 0) = false := by simpa using h0
      exact decide_synced render _ _ _ _ (by simp [h0']) rfl rfl rfl
  · by_cases h0 : s.file.text = 0
    · have e : applyH render rowOf s = { s with row := 0, record := none } := by simp [applyH, hd, h0]
      rw [e]; exact decide_empty render _ rfl h0 rfl
    · have h0' : (s.file.text == 0) = false := by simpa using h0
      have e : applyH render rowOf s = { s with row := rowOf s.file, record := some ⟨s.file.text, s.file.entry, rowOf s.file, none⟩ } := by
        simp [applyH, hd, h0']
      rw [e]; exact decide_synced render _ _ _ _ rfl rfl rfl rfl
  · have e : applyH render rowOf s = { s with record := some ⟨s.file.text, s.file.entry, s.row, none⟩ } := by simp [applyH, hd]
    rw [e]; exact decide_synced render _ _ _ _ rfl rfl rfl rfl
  · obtain ⟨ht, hr⟩ := forget_spec render s hd
    have e : applyH render rowOf s = { s with record := none } := by simp [applyH, hd]
    rw [e]; exact decide_empty render _ rfl ht hr

/-- A complete sync round is idempotent: writing decisions converge, and refusal/no-op decisions keep the state. -/
theorem applyH_idem {rowOf : FD → Nat} (hR : Render render rowOf) (s : St) :
    applyH render rowOf (applyH render rowOf s) = applyH render rowOf s := by
  by_cases hw : decideH render s = .export ∨ decideH render s = .import ∨
      decideH render s = .adopt ∨ decideH render s = .forget
  · have hc := converges render hR s hw
    generalize ht : applyH render rowOf s = t at hc ⊢
    simp only [applyH, hc]
  · cases hd : decideH render s <;> simp_all [applyH]

/-! ## No loss: neither side's change is overwritten -/

/-- An import (the row taken from the files) happens only when the row is as last agreed, or there is none. -/
theorem import_only_unchanged_row (s : St) (h : decideH render s = .import) :
    (∃ rec, s.record = some rec ∧ s.row = rec.row) ∨ (s.record = none ∧ s.row = 0) := by
  unfold decideH at h
  split at h; · cases h
  split at h
  · rename_i rec hrec
    left; refine ⟨rec, hrec, ?_⟩
    unfold decideRec at h
    repeat' split at h
    all_goals (try (cases h; done))
    all_goals simp_all
  · rename_i hrec
    right; refine ⟨hrec, ?_⟩
    unfold decideNew at h
    repeat' split at h
    all_goals (try (cases h; done))
    all_goals simp_all

/-- An export happens only when the files are as last agreed, as the pending export left them, or there is no
record and either no rule file or no entry. The incompatible stray-entry case is refused (`stray_entry_kept`). -/
theorem export_only_unchanged_file (s : St) (h : decideH render s = .export) :
    resumeOk render s = true ∨
    (∃ rec, s.record = some rec ∧ s.file.text = rec.text ∧ s.file.entry = rec.entry) ∨
    (s.record = none ∧ s.file.text = 0) ∨
    (s.record = none ∧ s.file.entry = 0 ∧ (render s.row).map (·.text) = some s.file.text) := by
  unfold decideH at h
  split at h
  · left; assumption
  rename_i hres
  split at h
  · rename_i rec hrec
    right; left; refine ⟨rec, hrec, ?_⟩
    unfold decideRec at h
    repeat' split at h
    all_goals (try (cases h; done))
    all_goals simp_all
  · rename_i hrec
    right; right
    unfold decideNew at h
    repeat' split at h
    all_goals (try (cases h; done))
    all_goals simp_all
    all_goals (rename_i hm; split at hm <;> simp_all)

/-! ## Crash and resume of an export -/

/-- What every reachable record satisfies: a pending export's target is the rendering of the row it was for (H2). -/
def PendingTargets (s : St) : Prop :=
  ∀ rec p prow, s.record = some rec → rec.pending = some (p, prow) → p = (render prow).getD ⟨0, 0⟩

theorem resume_of (s : St) (rec : Record) (hrec : s.record = some rec) (hp : rec.pending = some (target render s, s.row))
    (ht : s.file.text = rec.text ∨ s.file.text = (target render s).text)
    (he : s.file.entry = rec.entry ∨ s.file.entry = (target render s).entry) : resumeOk render s = true := by
  have hpt : (if (target render s).text == 0 then some s.file.text else (fileAsRendered render s).map (·.text)) = some s.file.text := by
    unfold fileAsRendered target
    cases hr : render s.row with
    | none => simp
    | some r => by_cases h0 : r.text = 0 <;> simp [h0]
  simp only [resumeOk, hrec, hp, beq_self_eq_true, Bool.true_and, hpt]
  rcases ht with ht | ht <;> rcases he with he | he <;> simp [ht, he]

/-- A state an export of `s` left part-way, judged by the next round, ends where the export of `s` ends. -/
theorem resume_state (rowOf : FD → Nat) (s c : St) (rec1 : Record) (hrow : c.row = s.row) (hrec : c.record = some rec1)
    (hp : rec1.pending = some (target render s, s.row))
    (ht : c.file.text = rec1.text ∨ c.file.text = (target render s).text)
    (he : c.file.entry = rec1.entry ∨ c.file.entry = (target render s).entry) :
    applyH render rowOf c = runW (exportWrites render s) s := by
  have htg : target render c = target render s := by simp [target, hrow]
  have hres : resumeOk render c = true :=
    resume_of render c rec1 hrec (by rw [htg, hrow]; exact hp) (by rw [htg]; exact ht) (by rw [htg]; exact he)
  have hd : decideH render c = .export := by simp [decideH, hres]
  simp only [applyH, hd]
  rw [runW_export, runW_export, htg, hrow]

/-- **Crash and resume.** An export cut short after any of its writes, then the next round, ends where the export
uninterrupted ends. -/
theorem export_resume (rowOf : FD → Nat) (habsent : render 0 = none) (s : St) (h : decideH render s = .export)
    (hinv : PendingTargets render s)
    (k : Nat) : applyH render rowOf (crashedH render s k) = applyH render rowOf s := by
  have full : applyH render rowOf s = runW (exportWrites render s) s := by simp [applyH, h]
  rw [full]
  -- the files were at the record's base (or nothing, without a record), or at the target
  have hbase : ∀ rec, s.record = some rec →
      (s.file.text = rec.text ∨ s.file.text = (target render s).text) ∧
      (s.file.entry = rec.entry ∨ s.file.entry = (target render s).entry) := by
    intro rec hrec
    rcases export_only_unchanged_file render s h with hr | ⟨rec', hrec', ht, he⟩ | ⟨hn, _⟩ | ⟨hn, _⟩
    · simp only [resumeOk, hrec] at hr
      split at hr
      · rename_i p prow hp
        have hpt := hinv rec p prow hrec hp
        simp only [Bool.and_eq_true, beq_iff_eq, Bool.or_eq_true] at hr
        obtain ⟨hprow, ht, he⟩ := hr
        subst hprow
        refine ⟨?_, ?_⟩
        · rcases ht with ht | ht
          · exact .inl ht
          · right
            unfold target; rw [← hpt]
            unfold fileAsRendered at ht
            by_cases h0 : p.text = 0
            · simp [h0] at ht; rw [ht, h0]
            · simp [h0] at ht
              cases hr : render s.row <;> simp_all
        · rcases he with he | he
          · exact .inl he
          · right; unfold target; rw [← hpt]; exact he
      · cases hr
    · rw [hrec] at hrec'; cases hrec'; exact ⟨.inl ht, .inl he⟩
    · simp [hn] at hrec
    · simp [hn] at hrec
  match k with
  | 0 => simp [crashedH, runW, full]
  | n + 4 =>
    have : crashedH render s (n + 4) = runW (exportWrites render s) s := by
      simp [crashedH, exportWrites]
    rw [this, runW_export]
    have hd : decideH render ⟨⟨(target render s).text, (target render s).entry⟩, s.row,
        if s.row == 0 then none else some ⟨(target render s).text, (target render s).entry, s.row, none⟩⟩ = .none := by
      by_cases h0 : s.row = 0
      · exact decide_empty render _ (by simp [h0]) (by simp [target, h0, habsent]) h0
      · exact decide_synced render _ _ _ _ (by simp [h0]) rfl rfl rfl
    simp only [applyH, hd]
  | 1 | 2 | 3 =>
    cases hsr : s.record with
    | some rec =>
      obtain ⟨ht, he⟩ := hbase rec hsr
      apply resume_state render rowOf s _ { rec with pending := some (target render s, s.row) }
        (by simp [crashedH, runW, exportWrites]) (by simp [crashedH, runW, exportWrites, hsr]) rfl
      all_goals simp [crashedH, runW, exportWrites]
      all_goals first | exact ht | exact he | simp
    | none =>
      apply resume_state render rowOf s _ ⟨s.file.text, s.file.entry, 0, some (target render s, s.row)⟩
        (by simp [crashedH, runW, exportWrites]) (by simp [crashedH, runW, exportWrites, hsr]) rfl
      all_goals simp [crashedH, runW, exportWrites]

/-- A renderer for the examples: a row with digest `r` renders to text `r` and entry `r`. -/
def renderEx (r : Nat) : Option FD := if r = 0 then none else some ⟨r, r⟩

/-! ### Finding F2, as the code was before its fix

No record, no rule file, a `rules.json` entry for the id that is not the row's: `decideHomeRule` exported, replacing
the person's entry, and an export cut short after recording `pending` (whose new record's base was ABSENT) was judged a
conflict by the next round. The definitions below are the code before `57dc3559d9`. -/

def decideNewPre (s : St) : Decision :=
  if s.file.text == 0 && s.row == 0 then .none
  else if s.file.text == 0 then (if (render s.row).isNone then .unrenderable else .export)
  else if s.row == 0 then .import
  else if sameR render s then .adopt
  else if (match render s.row with
      | some r => r.text == s.file.text && s.file.entry == 0
      | none => false) then .export
  else .conflict

def decideHPre (s : St) : Decision :=
  if resumeOk render s then .export
  else match s.record with
    | some rec => decideRec render s rec
    | none => decideNewPre render s

def exportWritesPre (s : St) : List (St → St) :=
  [ fun x => { x with record := some (match x.record with
                | some rec => { rec with pending := some (target render s, s.row) }
                | none => ⟨0, 0, 0, some (target render s, s.row)⟩) },
    fun x => { x with file := { x.file with entry := (target render s).entry } },
    fun x => { x with file := { x.file with text := (target render s).text } },
    fun x => { x with record := if s.row == 0 then none
                                 else some ⟨(target render s).text, (target render s).entry, s.row, none⟩ } ]

def applyHPre (s : St) : St :=
  match decideHPre render s with
  | .export => runW (exportWritesPre render s) s
  | _ => s

def crashedHPre (s : St) (k : Nat) : St := runW ((exportWritesPre render s).take k) s

/-- No record, no rule file, an entry for the id (5) that is not the row's (7). -/
def strayEntry : St := ⟨⟨0, 5⟩, 7, none⟩

theorem stray_entry_lost_before_fix : decideHPre renderEx strayEntry = .export ∧
    (applyHPre renderEx strayEntry).file = ⟨7, 7⟩ := by decide

theorem stray_entry_conflict_before_fix :
    decideHPre renderEx (crashedHPre renderEx strayEntry 1) = .conflict ∧
    applyHPre renderEx (crashedHPre renderEx strayEntry 1) ≠ applyHPre renderEx strayEntry := by decide

/-- With the fix, the state is a conflict that writes nothing: the entry is kept. -/
theorem stray_entry_kept : decideH renderEx strayEntry = .conflict ∧ applyH renderEx (·.text) strayEntry = strayEntry := by
  decide

/-- The downgrade round trip (Main's requirement): sync, a 0.2.7 edit of the row alone, sync: the row's edit reaches the
file and nothing conflicts. -/
example : let s0 : St := ⟨⟨3, 3⟩, 3, some ⟨3, 3, 3, none⟩⟩
    let edited : St := { s0 with row := 4 }   -- 0.2.7 edits the rule: rows only
    decideH renderEx edited = .export ∧ (applyH renderEx (·.text) edited).file = ⟨4, 4⟩ := by decide

/-- …and an edit of the file alone reaches the row, and edits of both that differ are a conflict that writes nothing. -/
example : let s0 : St := ⟨⟨3, 3⟩, 3, some ⟨3, 3, 3, none⟩⟩
    decideH renderEx { s0 with file := ⟨4, 3⟩ } = .import ∧
    decideH renderEx { s0 with file := ⟨4, 3⟩, row := 5 } = .conflict ∧
    applyH renderEx (·.text) { s0 with file := ⟨4, 3⟩, row := 5 } = { s0 with file := ⟨4, 3⟩, row := 5 } := by decide

end Upgrade.HomeSync
