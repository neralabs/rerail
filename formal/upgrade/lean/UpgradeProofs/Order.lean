/-!
# Lawful three-way comparisons

The orders node-semver uses are built from three pieces: a comparison of naturals, the lexicographic comparison of
lists (prerelease identifiers, and the code units of an alphanumeric identifier, which JavaScript's `<` on strings
compares), and the "then" chaining of `compareMain`. This file proves each piece is a strict total order, so the
semver proofs can use transitivity and antisymmetry.
-/

set_option linter.unusedSimpArgs false

namespace Upgrade

/-- `thn a b`: `a` unless it is `.eq`, then `b` (node-semver's `this.compareMain(other) || this.comparePre(other)`). -/
def thn : Ordering → Ordering → Ordering
  | .eq, b => b
  | a, _ => a

@[simp] theorem thn_eq (b : Ordering) : thn .eq b = b := rfl
@[simp] theorem thn_lt (b : Ordering) : thn .lt b = .lt := rfl
@[simp] theorem thn_gt (b : Ordering) : thn .gt b = .gt := rfl
/-- A comparison that is a strict total order with `.eq` exactly on equal values. -/
structure Lawful {α : Type} (cmp : α → α → Ordering) : Prop where
  eq_iff : ∀ a b, cmp a b = .eq ↔ a = b
  swap : ∀ a b, cmp b a = (cmp a b).swap
  trans : ∀ a b c, cmp a b = .lt → cmp b c = .lt → cmp a c = .lt

namespace Lawful

variable {α : Type} {cmp : α → α → Ordering}

theorem refl (h : Lawful cmp) (a : α) : cmp a a = .eq := (h.eq_iff a a).2 rfl

theorem gt_iff_lt (h : Lawful cmp) (a b : α) : cmp a b = .gt ↔ cmp b a = .lt := by
  rw [h.swap a b]; cases cmp a b <;> simp [Ordering.swap]

/-- `a ≤ b` and `b < c` give `a < c`. -/
theorem le_lt (h : Lawful cmp) (a b c : α) (hab : cmp a b ≠ .gt) (hbc : cmp b c = .lt) : cmp a c = .lt := by
  cases e : cmp a b
  · exact h.trans a b c e hbc
  · have := (h.eq_iff a b).1 e; subst this; exact hbc
  · exact absurd e hab

/-- `a < b` and `b ≤ c` give `a < c`. -/
theorem lt_le (h : Lawful cmp) (a b c : α) (hab : cmp a b = .lt) (hbc : cmp b c ≠ .gt) : cmp a c = .lt := by
  cases e : cmp b c
  · exact h.trans a b c hab e
  · have := (h.eq_iff b c).1 e; subst this; exact hab
  · exact absurd e hbc

/-- `a ≤ b` and `b ≤ c` give `a ≤ c`. -/
theorem le_le (h : Lawful cmp) (a b c : α) (hab : cmp a b ≠ .gt) (hbc : cmp b c ≠ .gt) : cmp a c ≠ .gt := by
  cases e : cmp a b
  · rw [h.lt_le a b c e hbc]; simp
  · have := (h.eq_iff a b).1 e; subst this; exact hbc
  · exact absurd e hab

theorem lt_ne_gt (_h : Lawful cmp) (a b : α) (hab : cmp a b = .lt) : cmp a b ≠ .gt := by
  rw [hab]; simp

theorem not_gt_of_not_lt (h : Lawful cmp) (a b : α) (hab : cmp a b ≠ .lt) : cmp b a ≠ .gt := by
  intro e; exact hab ((h.gt_iff_lt b a).1 e)

end Lawful

/-- Comparison of naturals: `a === b ? 0 : a < b ? -1 : 1` in `compareIdentifiers` and `compareMain`. -/
def natCmp (a b : Nat) : Ordering := if a < b then .lt else if a = b then .eq else .gt

theorem natCmp_lt {a b : Nat} : natCmp a b = .lt ↔ a < b := by
  unfold natCmp; by_cases h1 : a < b <;> by_cases h2 : a = b <;> simp [h1, h2]

theorem natCmp_eq {a b : Nat} : natCmp a b = .eq ↔ a = b := by
  unfold natCmp; by_cases h1 : a < b <;> by_cases h2 : a = b <;> simp [h1, h2] <;> omega

theorem natCmp_lawful : Lawful natCmp where
  eq_iff _ _ := natCmp_eq
  swap a b := by
    unfold natCmp
    by_cases h1 : a < b <;> by_cases h2 : b < a <;> by_cases h3 : a = b <;> simp [h1, h2, h3, Ordering.swap] <;> omega
  trans a b c h1 h2 := by
    rw [natCmp_lt] at *; omega

/-- Lexicographic comparison of lists, a proper prefix first: `comparePre`'s identifier loop once both lists are
non-empty, and JavaScript's `<` on two strings of ASCII code units. -/
def lexCmp {α : Type} (c : α → α → Ordering) : List α → List α → Ordering
  | [], [] => .eq
  | [], _ :: _ => .lt
  | _ :: _, [] => .gt
  | a :: as, b :: bs => thn (c a b) (lexCmp c as bs)

theorem lexCmp_lawful {α : Type} {c : α → α → Ordering} (h : Lawful c) : Lawful (lexCmp c) where
  eq_iff := by
    intro as
    induction as with
    | nil => intro bs; cases bs <;> simp [lexCmp]
    | cons a as ih =>
      intro bs
      cases bs with
      | nil => simp [lexCmp]
      | cons b bs =>
        simp only [lexCmp]
        constructor
        · intro hh
          cases e : c a b with
          | lt => simp [e] at hh
          | eq => simp [e] at hh; rw [(h.eq_iff a b).1 e, (ih bs).1 hh]
          | gt => simp [e] at hh
        · intro hh; cases hh; simp [h.refl, (ih as).2 rfl]
  swap := by
    intro as
    induction as with
    | nil => intro bs; cases bs <;> simp [lexCmp, Ordering.swap]
    | cons a as ih =>
      intro bs
      cases bs with
      | nil => simp [lexCmp, Ordering.swap]
      | cons b bs =>
        simp only [lexCmp]
        rw [h.swap a b, ih bs]
        cases c a b <;> simp [Ordering.swap]
  trans := by
    intro as
    induction as with
    | nil =>
      intro bs cs h1 h2
      cases bs <;> cases cs <;> simp_all [lexCmp]
    | cons a as ih =>
      intro bs cs h1 h2
      cases bs with
      | nil => simp [lexCmp] at h1
      | cons b bs =>
        cases cs with
        | nil => simp [lexCmp] at h2
        | cons d ds =>
          simp only [lexCmp] at *
          cases e1 : c a b with
          | lt =>
            cases e2 : c b d with
            | lt => simp [h.trans a b d e1 e2]
            | eq => have := (h.eq_iff b d).1 e2; subst this; simp [e1]
            | gt => simp [e2] at h2
          | eq =>
            have := (h.eq_iff a b).1 e1; subst this
            cases e2 : c a d with
            | lt => simp [e2]
            | eq =>
              have := (h.eq_iff a d).1 e2; subst this
              simp [h.refl] at h1 h2 ⊢; exact ih _ _ h1 h2
            | gt => simp [e2] at h2
          | gt => simp [e1] at h1

/-- Two lawful comparisons chained: a lexicographic order on pairs. -/
def pairCmp {α β : Type} (c : α → α → Ordering) (d : β → β → Ordering) (x y : α × β) : Ordering :=
  thn (c x.1 y.1) (d x.2 y.2)

theorem pairCmp_lawful {α β : Type} {c : α → α → Ordering} {d : β → β → Ordering} (hc : Lawful c) (hd : Lawful d) :
    Lawful (pairCmp c d) where
  eq_iff := by
    intro ⟨a1, a2⟩ ⟨b1, b2⟩
    simp only [pairCmp]
    constructor
    · intro hh
      cases e : c a1 b1 with
      | lt => simp [e] at hh
      | eq => simp [e] at hh; rw [(hc.eq_iff a1 b1).1 e, (hd.eq_iff a2 b2).1 hh]
      | gt => simp [e] at hh
    · intro hh; cases hh; simp [hc.refl, hd.refl]
  swap := by
    intro ⟨a1, a2⟩ ⟨b1, b2⟩
    simp only [pairCmp]
    rw [hc.swap a1 b1, hd.swap a2 b2]
    cases c a1 b1 <;> simp [Ordering.swap]
  trans := by
    intro ⟨a1, a2⟩ ⟨b1, b2⟩ ⟨c1, c2⟩ h1 h2
    simp only [pairCmp] at *
    cases e1 : c a1 b1 with
    | lt =>
      cases e2 : c b1 c1 with
      | lt => simp [hc.trans _ _ _ e1 e2]
      | eq => have := (hc.eq_iff b1 c1).1 e2; subst this; simp [e1]
      | gt => simp [e2] at h2
    | eq =>
      have := (hc.eq_iff a1 b1).1 e1; subst this
      cases e2 : c a1 c1 with
      | lt => simp [e2]
      | eq =>
        have := (hc.eq_iff a1 c1).1 e2; subst this
        simp [hc.refl] at h1 h2 ⊢; exact hd.trans _ _ _ h1 h2
      | gt => simp [e2] at h2
    | gt => simp [e1] at h1

/-- A comparison pulled back along an injective map is lawful. -/
theorem Lawful.comap {α β : Type} {c : β → β → Ordering} (h : Lawful c) (f : α → β) (inj : ∀ a b, f a = f b → a = b) :
    Lawful (fun a b => c (f a) (f b)) where
  eq_iff a b := by rw [h.eq_iff]; exact ⟨inj a b, fun e => e ▸ rfl⟩
  swap a b := h.swap (f a) (f b)
  trans a b d := h.trans (f a) (f b) (f d)

end Upgrade
