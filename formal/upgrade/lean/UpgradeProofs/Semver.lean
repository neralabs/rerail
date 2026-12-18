import UpgradeProofs.Order

/-!
# node-semver 7.8.6, as Rerail calls it

Rerail checks every core range with the `semver` package (`package-lock.json`: 7.8.6), always with
`{ includePrerelease: true }` and never `loose`:

* `satisfiesCoreRange` (`src/engine/catalog/rule-catalog.ts`): `semver.satisfies(core, range, { includePrerelease })`;
* `admitsPreBreakingCore` (same file): `semver.intersects(range, "<0.3.0-0", { includePrerelease })`;
* `admitsCoreBeforePacksFloor` / `admitsCoreBeforeChannelFloor` (`repository-manifest.ts`):
  `semver.intersects(range, "<0.3.2-0" | "<0.3.3-0", { includePrerelease })`;
* Rerail 0.2.7's `packProblem` (tag `v0.2.7`, `rule-catalog.ts` line 246): `semver.satisfies(core, range, { includePrerelease })`.

This file models, line for line:

* `SemVer.compare` = `compareMain || comparePre` (`classes/semver.js`) and `compareIdentifiers`
  (`internal/identifiers.js`): `cmp`, `preCmp`, `identCmp`;
* `Comparator.test` (`classes/comparator.js`) through `functions/cmp.js`: `Comp.test`;
* `Comparator.intersects` (`classes/comparator.js`): `Comp.intersects`;
* `Range.test` / `testSet` with `includePrerelease` (no prerelease tuple filter): `satisfies`, `testSet`;
* `Range.intersects` and `isSatisfiable` (`classes/range.js`): `intersects`, `isSatisfiable`.

## Assumptions

* A1. A range is given as the comparator sets `new Range(raw, { includePrerelease: true }).set` holds: the string
  parser (carets, tildes, x-ranges, hyphens, `replaceGTE0`) is not modelled. Each literal range used below names the
  set it desugars to, and `scripts/semver-sets.mjs` in this folder prints node-semver's own sets for them.
* A2. A numeric prerelease identifier is below `Number.MAX_SAFE_INTEGER` (node-semver keeps a larger one as a string
  and compares it as a float; Rust's `.engine` parser as a string: both differ from SemVer 2.0 there).
* A3. An alphanumeric identifier is ASCII (the SemVer grammar's `[0-9A-Za-z-]`), so JavaScript's `<` on strings is
  the lexicographic order on code points, `lexCmp natCmp`.
* A4. Build metadata is dropped by the parser (`BUILDSTRIPRE`, and `compare` ignores it), so it is not modelled.
-/

set_option linter.unusedSimpArgs false

namespace Upgrade.Semver

open Upgrade

/-- A prerelease identifier as `new SemVer` parses it: digits become a number, anything else stays a string (its
ASCII code units). -/
inductive Ident where
  | num (n : Nat)
  | alnum (s : List Nat)
  deriving DecidableEq, Repr

/-- `compareIdentifiers`: numbers numerically, a number before a string, strings by code unit. -/
def identCmp : Ident → Ident → Ordering
  | .num a, .num b => natCmp a b
  | .num _, .alnum _ => .lt
  | .alnum _, .num _ => .gt
  | .alnum a, .alnum b => lexCmp natCmp a b

theorem identCmp_lawful : Lawful identCmp where
  eq_iff a b := by
    cases a <;> cases b <;> simp [identCmp, natCmp_eq, (lexCmp_lawful natCmp_lawful).eq_iff]
  swap a b := by
    cases a <;> cases b
    · exact natCmp_lawful.swap _ _
    · rfl
    · rfl
    · exact (lexCmp_lawful natCmp_lawful).swap _ _
  trans a b c h1 h2 := by
    cases a <;> cases b <;> cases c <;> simp only [identCmp] at h1 h2 ⊢ <;>
      first
        | rfl
        | exact natCmp_lawful.trans _ _ _ h1 h2
        | exact (lexCmp_lawful natCmp_lawful).trans _ _ _ h1 h2
        | contradiction

/-- `comparePre`: a release (no identifiers) after every prerelease of the same `major.minor.patch`; two
prereleases by their identifiers, a proper prefix first. -/
def preCmp : List Ident → List Ident → Ordering
  | [], [] => .eq
  | [], _ :: _ => .gt
  | _ :: _, [] => .lt
  | a :: as, b :: bs => lexCmp identCmp (a :: as) (b :: bs)

/-- `preCmp` is the order on (is a release, identifiers). -/
def preKey (p : List Ident) : Nat × List Ident := (if p = [] then 1 else 0, p)

theorem preCmp_eq_key (a b : List Ident) : preCmp a b = pairCmp natCmp (lexCmp identCmp) (preKey a) (preKey b) := by
  cases a <;> cases b <;> simp [preCmp, preKey, pairCmp, natCmp, lexCmp]

theorem preCmp_lawful : Lawful preCmp := by
  have h := (pairCmp_lawful natCmp_lawful (lexCmp_lawful identCmp_lawful)).comap preKey
    (fun a b e => by simp only [preKey, Prod.mk.injEq] at e; exact e.2)
  have e : preCmp = fun a b => pairCmp natCmp (lexCmp identCmp) (preKey a) (preKey b) := by
    funext a b; exact preCmp_eq_key a b
  rw [e]; exact h

/-- A parsed version, `major.minor.patch[-prerelease]`. -/
structure Version where
  major : Nat
  minor : Nat
  patch : Nat
  pre : List Ident := []
  deriving DecidableEq, Repr

/-- `SemVer.compare`: `compareMain(other) || comparePre(other)`. -/
def cmp (v w : Version) : Ordering :=
  thn (natCmp v.major w.major) (thn (natCmp v.minor w.minor) (thn (natCmp v.patch w.patch) (preCmp v.pre w.pre)))

def Version.key (v : Version) : Nat × Nat × Nat × List Ident := (v.major, v.minor, v.patch, v.pre)

theorem cmp_lawful : Lawful cmp := by
  have h := (pairCmp_lawful natCmp_lawful (pairCmp_lawful natCmp_lawful (pairCmp_lawful natCmp_lawful preCmp_lawful))).comap
    Version.key (fun a b e => by
      cases a; cases b; simp only [Version.key, Prod.mk.injEq] at e; obtain ⟨h1, h2, h3, h4⟩ := e; subst h1 h2 h3 h4; rfl)
  exact h

/-- `<0.0.0-0`, node-semver's empty range (`isNullSet`). -/
def nullVersion : Version := ⟨0, 0, 0, [.num 0]⟩

/-- `0.0.0-0` is the least version: nothing compares below it. -/
theorem not_lt_null (v : Version) : cmp v nullVersion ≠ .lt := by
  obtain ⟨M, m, p, pre⟩ := v
  simp only [cmp, nullVersion]
  rcases Nat.eq_zero_or_pos M with hM | hM
  · subst hM
    rcases Nat.eq_zero_or_pos m with hm | hm
    · subst hm
      rcases Nat.eq_zero_or_pos p with hp | hp
      · subst hp
        simp only [natCmp, Nat.lt_irrefl, ite_false, ite_true, thn_eq]
        cases pre with
        | nil => simp [preCmp]
        | cons x xs =>
          cases x with
          | num n =>
            simp only [preCmp, lexCmp, identCmp]
            rcases Nat.eq_zero_or_pos n with hn | hn
            · subst hn; cases xs <;> simp [natCmp, lexCmp]
            · simp [natCmp, show ¬ n < 0 by omega, show n ≠ 0 by omega]
          | alnum s => simp [preCmp, lexCmp, identCmp]
      · simp [natCmp, show ¬ p < 0 by omega, show p ≠ 0 by omega]
    · simp [natCmp, show ¬ m < 0 by omega, show m ≠ 0 by omega]
  · simp [natCmp, show ¬ M < 0 by omega, show M ≠ 0 by omega]

/-- A comparator's operator; `=` and `` are one (`Comparator.parse` maps `=` to ``). -/
inductive Op where
  | lt | le | gt | ge | eq
  deriving DecidableEq, Repr

/-- A comparator: `ANY` (the empty comparator), or an operator and a version. -/
inductive Comp where
  | any
  | mk (op : Op) (v : Version)
  deriving DecidableEq, Repr

/-- `Comparator.test`: `cmp(version, operator, this.semver)` (`functions/cmp.js`). -/
def Comp.test : Comp → Version → Bool
  | .any, _ => true
  | .mk .lt s, v => cmp v s == .lt
  | .mk .le s, v => cmp v s != .gt
  | .mk .gt s, v => cmp v s == .gt
  | .mk .ge s, v => cmp v s != .lt
  | .mk .eq s, v => cmp v s == .eq

/-- `operator.startsWith('>')`. -/
def Op.isGt : Op → Bool
  | .gt | .ge => true
  | _ => false

/-- `operator.startsWith('<')`. -/
def Op.isLt : Op → Bool
  | .lt | .le => true
  | _ => false

/-- `operator.includes('=')` (`=` itself was normalised to ``). -/
def Op.hasEq : Op → Bool
  | .le | .ge => true
  | _ => false

/-- `Comparator.intersects`, with `includePrerelease`. -/
def Comp.intersects : Comp → Comp → Bool
  | .any, _ => true
  | .mk .eq s, c => c.test s
  | .mk _ _, .any => true
  | c, .mk .eq s => c.test s
  | .mk o1 s1, .mk o2 s2 =>
    if (o1 == .lt && s1 == nullVersion) || (o2 == .lt && s2 == nullVersion) then false
    else if o1.isGt && o2.isGt then true
    else if o1.isLt && o2.isLt then true
    else if s1 == s2 && o1.hasEq && o2.hasEq then true
    else if cmp s1 s2 == .lt && o1.isGt && o2.isLt then true
    else if cmp s1 s2 == .gt && o1.isLt && o2.isGt then true
    else false

abbrev CompSet := List Comp
abbrev Range := List CompSet

/-- `testSet` with `includePrerelease`: every comparator holds (the prerelease tuple filter is off). -/
def testSet (set : CompSet) (v : Version) : Bool := set.all (·.test v)

/-- `Range.test` = `semver.satisfies(v, range, { includePrerelease: true })`. -/
def satisfies (v : Version) (r : Range) : Bool := r.any (testSet · v)

/-- `isSatisfiable`'s loop, on the set reversed: each comparator popped from the end against those before it. -/
def isSatRev : List Comp → Bool
  | [] => true
  | t :: rest => rest.all (fun o => t.intersects o) && isSatRev rest

def isSatisfiable (s : CompSet) : Bool := isSatRev s.reverse

/-- `Range.intersects` = `semver.intersects(r1, r2, { includePrerelease: true })`. -/
def intersects (r1 r2 : Range) : Bool :=
  r1.any fun s1 => isSatisfiable s1 && r2.any fun s2 =>
    isSatisfiable s2 && s1.all fun c1 => s2.all fun c2 => c1.intersects c2

/-! ## Order facts -/

theorem cmp_refl (v : Version) : cmp v v = .eq := cmp_lawful.refl v

theorem cmp_eq_iff {v w : Version} : cmp v w = .eq ↔ v = w := cmp_lawful.eq_iff v w

theorem cmp_gt_iff {v w : Version} : cmp v w = .gt ↔ cmp w v = .lt := cmp_lawful.gt_iff_lt v w

/-! ## `Comparator.intersects` is sound for a common witness

When one version passes two comparators, node-semver says they intersect. This is the direction every
"admits a release before X" check below relies on. -/

theorem test_lt_ne_null {s v : Version} (h : (Comp.mk .lt s).test v = true) : s ≠ nullVersion := by
  intro e; subst e; simp [Comp.test] at h; exact not_lt_null v h

/-- From `v` passing a lower-bound comparator, the bound is at most `v` (strictly for `>`). -/
theorem lower_of_test {o : Op} {s v : Version} (ho : o.isGt = true) (h : (Comp.mk o s).test v = true) :
    cmp s v = .lt ∨ (cmp s v = .eq ∧ o = .ge) := by
  cases o <;> simp [Op.isGt] at ho <;> simp [Comp.test] at h
  · exact .inl (cmp_gt_iff.1 h)
  · cases e : cmp v s
    · exact absurd e h
    · have := cmp_eq_iff.1 e; subst this; exact .inr ⟨cmp_refl _, rfl⟩
    · exact .inl (cmp_gt_iff.1 e)

/-- From `v` passing an upper-bound comparator, `v` is at most the bound (strictly for `<`). -/
theorem upper_of_test {o : Op} {s v : Version} (ho : o.isLt = true) (h : (Comp.mk o s).test v = true) :
    cmp v s = .lt ∨ (cmp v s = .eq ∧ o = .le) := by
  cases o <;> simp [Op.isLt] at ho <;> simp [Comp.test] at h
  · exact .inl h
  · cases e : cmp v s
    · exact .inl rfl
    · exact .inr ⟨rfl, rfl⟩
    · exact absurd e h

/-- A lower bound and an upper bound both passed by `v` intersect as node-semver decides it. -/
theorem cross_of_tests {o1 o2 : Op} {s1 s2 v : Version} (h1o : o1.isGt = true) (h2o : o2.isLt = true)
    (h1 : (Comp.mk o1 s1).test v = true) (h2 : (Comp.mk o2 s2).test v = true) :
    cmp s1 s2 = .lt ∨ (s1 = s2 ∧ o1.hasEq = true ∧ o2.hasEq = true) := by
  rcases lower_of_test h1o h1 with l | ⟨l, lo⟩ <;> rcases upper_of_test h2o h2 with u | ⟨u, uo⟩
  · exact .inl (cmp_lawful.trans _ _ _ l u)
  · have := cmp_eq_iff.1 u; subst this; exact .inl l
  · have := cmp_eq_iff.1 l; subst this; exact .inl u
  · have e1 := cmp_eq_iff.1 l; have e2 := cmp_eq_iff.1 u; subst e1 e2 lo uo
    exact .inr ⟨rfl, rfl, rfl⟩

theorem Comp.intersects_of_tests {c1 c2 : Comp} {v : Version} (h1 : c1.test v = true) (h2 : c2.test v = true) :
    c1.intersects c2 = true := by
  cases c1 with
  | any => rfl
  | mk o1 s1 =>
    cases c2 with
    | any => cases o1 <;> rfl
    | mk o2 s2 =>
      -- an `=` comparator pins the witness
      by_cases e1 : o1 = .eq
      · subst e1
        simp [Comp.test] at h1; have := cmp_eq_iff.1 h1; subst this
        simp [Comp.intersects, h2]
      by_cases e2 : o2 = .eq
      · subst e2
        simp [Comp.test] at h2; have := cmp_eq_iff.1 h2; subst this
        cases o1 <;> simp_all [Comp.intersects]
      have n1 : (o1 == .lt && s1 == nullVersion) = false := by
        cases o1 <;> simp
        exact test_lt_ne_null h1
      have n2 : (o2 == .lt && s2 == nullVersion) = false := by
        cases o2 <;> simp
        exact test_lt_ne_null h2
      have hx : Comp.intersects (.mk o1 s1) (.mk o2 s2) =
          (if o1.isGt && o2.isGt then true
          else if o1.isLt && o2.isLt then true
          else if s1 == s2 && o1.hasEq && o2.hasEq then true
          else if cmp s1 s2 == .lt && o1.isGt && o2.isLt then true
          else if cmp s1 s2 == .gt && o1.isLt && o2.isGt then true
          else false) := by
        cases o1 <;> cases o2 <;> simp_all [Comp.intersects]
      rw [hx]; clear hx n1 n2
      cases o1 <;> cases o2 <;> (try contradiction)
      -- two lower bounds or two upper bounds; then a lower bound against an upper bound, either way round
      all_goals first
        | (simp [Op.isGt, Op.isLt]; done)
        | (rcases cross_of_tests (o1 := _) (o2 := _) rfl rfl h1 h2 with l | ⟨e, a, b⟩
           · simp [l, Op.isGt, Op.isLt]
           · subst e; simp_all [Op.isGt, Op.isLt, Op.hasEq])
        | (rcases cross_of_tests (o1 := _) (o2 := _) rfl rfl h2 h1 with l | ⟨e, a, b⟩
           · simp [cmp_gt_iff.2 l, Op.isGt, Op.isLt]
           · subst e; simp_all [Op.isGt, Op.isLt, Op.hasEq])

/-- Two comparator sets both passed by `v`: node-semver finds them satisfiable and intersecting. -/
theorem isSatRev_of_tests {l : List Comp} {v : Version} (h : ∀ c ∈ l, c.test v = true) : isSatRev l = true := by
  induction l with
  | nil => rfl
  | cons t rest ih =>
    simp only [isSatRev, Bool.and_eq_true, List.all_eq_true]
    exact ⟨fun o ho => Comp.intersects_of_tests (h t (by simp)) (h o (by simp [ho])),
      ih (fun c hc => h c (by simp [hc]))⟩

theorem isSatisfiable_of_testSet {s : CompSet} {v : Version} (h : testSet s v = true) : isSatisfiable s = true := by
  unfold isSatisfiable; apply isSatRev_of_tests (v := v)
  intro c hc; simp only [testSet, List.all_eq_true] at h; exact h c (List.mem_reverse.1 hc)

/-- **Soundness of `semver.intersects`**: a version that satisfies both ranges makes them intersect. -/
theorem intersects_of_satisfies {r1 r2 : Range} {v : Version} (h1 : satisfies v r1 = true) (h2 : satisfies v r2 = true) :
    intersects r1 r2 = true := by
  simp only [satisfies, List.any_eq_true] at h1 h2
  obtain ⟨s1, m1, t1⟩ := h1
  obtain ⟨s2, m2, t2⟩ := h2
  simp only [intersects, List.any_eq_true, Bool.and_eq_true, List.all_eq_true]
  refine ⟨s1, m1, isSatisfiable_of_testSet t1, s2, m2, isSatisfiable_of_testSet t2, ?_⟩
  intro c1 hc1 c2 hc2
  simp only [testSet, List.all_eq_true] at t1 t2
  exact Comp.intersects_of_tests (t1 c1 hc1) (t2 c2 hc2)

/-! ## Literals

The versions and ranges Rerail writes, each with the comparator sets node-semver parses it to (A1). -/

/-- `M.m.p` -/
def v (M m p : Nat) : Version := ⟨M, m, p, []⟩
/-- `M.m.p-0`: the least prerelease of `M.m.p`. -/
def v0 (M m p : Nat) : Version := ⟨M, m, p, [.num 0]⟩

/-- `>=V` -/
def ge (x : Version) : Range := [[.mk .ge x]]
/-- `<V` -/
def lt (x : Version) : Range := [[.mk .lt x]]

theorem satisfies_ge {x w : Version} : satisfies w (ge x) = true ↔ cmp w x ≠ .lt := by
  simp [satisfies, ge, testSet, Comp.test]

theorem satisfies_lt {x w : Version} : satisfies w (lt x) = true ↔ cmp w x = .lt := by
  simp [satisfies, lt, testSet, Comp.test]

end Upgrade.Semver
