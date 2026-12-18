/-!
# Composing migration steps

`rerail migrate` (`src/engine/migration/upgrade-migration.ts`, `applyMigration`) runs its steps in
`UPGRADE_STEP_ORDER`, each one's writes in order through `ctx.writer`, and a crash (`beforeWrite` throwing in the
fuzz seam, or a kill) can stop it after any write. This file proves, for any list of steps, what the composition
inherits from properties of the steps one by one:

* each step idempotent and every two steps commuting ⇒ the composition is idempotent (`run_idem`), and any order of
  the steps gives the same result (`run_perm`);
* in addition each step resumable (running it from a state one of its own crashes left gives what running it from
  where it started gives) ⇒ a crash anywhere, then the whole migration again, equals the whole migration once
  (`crash_resume`), also across any number of crashes (`crash_chain`).

A state invariant `P` (what every reachable state satisfies: the lock held, the files parse, …) restricts every
hypothesis to the states the steps can meet. The steps' own files instantiate these hypotheses.
-/

namespace Upgrade.Framework

variable {σ : Type}

/-- The steps run in list order: `UPGRADE_STEP_ORDER.forEach(step => apply(step))`. -/
def run : List (σ → σ) → σ → σ
  | [], x => x
  | f :: l, x => run l (f x)

theorem run_append (l1 l2 : List (σ → σ)) (x : σ) : run (l1 ++ l2) x = run l2 (run l1 x) := by
  induction l1 generalizing x with
  | nil => rfl
  | cons f l ih => exact ih (f x)

/-- What a list of steps needs, on the states satisfying `P`. -/
structure Steps (P : σ → Prop) (l : List (σ → σ)) : Prop where
  /-- every step keeps the invariant -/
  keeps : ∀ f ∈ l, ∀ x, P x → P (f x)
  /-- every step is idempotent -/
  idem : ∀ f ∈ l, ∀ x, P x → f (f x) = f x
  /-- every two steps commute -/
  comm : ∀ f ∈ l, ∀ g ∈ l, ∀ x, P x → f (g x) = g (f x)

theorem run_keeps {P : σ → Prop} {l : List (σ → σ)} (keeps : ∀ f ∈ l, ∀ x, P x → P (f x)) (x : σ) (hx : P x) :
    P (run l x) := by
  induction l generalizing x with
  | nil => exact hx
  | cons f l ih =>
    exact ih (fun g hg y hy => keeps g (List.mem_cons_of_mem _ hg) y hy) (f x) (keeps f (by simp) x hx)

/-- A step that commutes with every step of a list commutes with running the list. -/
theorem comm_run {P : σ → Prop} {l : List (σ → σ)} {f : σ → σ} (keeps : ∀ g ∈ l, ∀ x, P x → P (g x))
    (hf : ∀ g ∈ l, ∀ x, P x → f (g x) = g (f x)) (_fkeeps : ∀ x, P x → P (f x)) (x : σ) (hx : P x) :
    f (run l x) = run l (f x) := by
  induction l generalizing x with
  | nil => rfl
  | cons g l ih =>
    simp only [run]
    rw [ih (fun h hh y hy => keeps h (List.mem_cons_of_mem _ hh) y hy) (fun h hh y hy => hf h (List.mem_cons_of_mem _ hh) y hy)
      (g x) (keeps g (by simp) x hx)]
    rw [hf g (by simp) x hx]

theorem Steps.sub {P : σ → Prop} {l l' : List (σ → σ)} (h : Steps P l) (sub : ∀ f ∈ l', f ∈ l) : Steps P l' where
  keeps f hf := h.keeps f (sub f hf)
  idem f hf := h.idem f (sub f hf)
  comm f hf g hg := h.comm f (sub f hf) g (sub g hg)

/-- **Idempotence of the composition.** -/
theorem run_idem {P : σ → Prop} {l : List (σ → σ)} (h : Steps P l) (x : σ) (hx : P x) : run l (run l x) = run l x := by
  induction l generalizing x with
  | nil => rfl
  | cons f l ih =>
    have h' : Steps P l := h.sub (fun g hg => List.mem_cons_of_mem _ hg)
    simp only [run]
    have hfx : P (f x) := h.keeps f (by simp) x hx
    -- move `f` past `run l`, use `f ∘ f = f`, then the induction hypothesis
    rw [comm_run h'.keeps (fun g hg y hy => h.comm f (by simp) g (List.mem_cons_of_mem _ hg) y hy) (h.keeps f (by simp)) _ hfx]
    rw [h.idem f (by simp) x hx]
    exact ih h' (f x) hfx

/-- **Order independence.** Any permutation of the steps gives the same result. -/
theorem run_perm {P : σ → Prop} {l l' : List (σ → σ)} (h : Steps P l) (p : l.Perm l') (x : σ) (hx : P x) :
    run l x = run l' x := by
  induction p generalizing x with
  | nil => rfl
  | cons f p ih =>
    simp only [run]
    exact ih (h.sub (fun g hg => List.mem_cons_of_mem _ hg)) (f x) (h.keeps f (by simp) x hx)
  | swap f g l =>
    simp only [run]
    rw [h.comm g (by simp) f (by simp) x hx]
  | trans p1 p2 ih1 ih2 =>
    rw [ih1 h x hx]
    exact ih2 (h.sub (fun f hf => p1.mem_iff.2 hf)) x hx

/-- Running a list twice over a prefix of it: the prefix's second run changes nothing. -/
theorem run_prefix_twice {P : σ → Prop} {pre post : List (σ → σ)} (h : Steps P (pre ++ post)) (z : σ) (hz : P z) :
    run (pre ++ post) (run pre z) = run (pre ++ post) z := by
  have hp : Steps P pre := h.sub (fun f hf => List.mem_append_left _ hf)
  rw [run_append, run_append, run_idem hp z hz]

/-- **Crash and resume.** A crash in step `f` (the steps `pre` before it done) leaves `c`; when `f` resumed from `c`
gives what `f` gives from where it started (`resume`), the whole migration from `c` equals the whole migration from
the start. -/
theorem crash_resume {P : σ → Prop} {pre post : List (σ → σ)} {f : σ → σ} (h : Steps P (pre ++ f :: post))
    (x c : σ) (hx : P x) (hc : P c) (resume : f c = f (run pre x)) :
    run (pre ++ f :: post) c = run (pre ++ f :: post) x := by
  have perm : (pre ++ f :: post).Perm (f :: (pre ++ post)) := List.perm_middle
  have hrest : Steps P (pre ++ post) := h.sub (fun g hg => by
    rcases List.mem_append.1 hg with hg | hg
    · exact List.mem_append_left _ hg
    · exact List.mem_append_right _ (List.mem_cons_of_mem _ hg))
  have hfmem : f ∈ pre ++ f :: post := by simp
  have hpre : ∀ g ∈ pre, g ∈ pre ++ f :: post := fun g hg => List.mem_append_left _ hg
  rw [run_perm h perm c hc, run_perm h perm x hx]
  simp only [run]
  rw [resume]
  -- `f (run pre x) = run pre (f x)`, then `pre`'s second run changes nothing
  rw [comm_run (l := pre) (fun g hg y hy => h.keeps g (hpre g hg) y hy)
    (fun g hg y hy => h.comm f hfmem g (hpre g hg) y hy) (h.keeps f hfmem) x hx]
  exact run_prefix_twice hrest (f x) (h.keeps f hfmem x hx)

/-- A state a crash in some step of `l` left, from a start `x`: `f` is the step, `pre` the steps before it. -/
inductive CrashState {P : σ → Prop} (l : List (σ → σ)) (x : σ) : σ → Prop where
  | start : CrashState l x x
  | crash (pre post : List (σ → σ)) (f : σ → σ) (y c : σ) :
      l = pre ++ f :: post → CrashState l x y → P c → f c = f (run pre y) → CrashState l x c

/-- **Any number of crashes.** Each rerun may crash again, in any step: the run that finally completes gives what one
uninterrupted run gives. -/
theorem crash_chain {P : σ → Prop} {l : List (σ → σ)} (h : Steps P l) (x : σ) (hx : P x) (c : σ)
    (hc : CrashState (P := P) l x c) : P c ∧ run l c = run l x := by
  induction hc with
  | start => exact ⟨hx, rfl⟩
  | crash pre post f y c hl _ hPc hres ih =>
    subst hl
    exact ⟨hPc, (crash_resume h y c ih.1 hPc hres).trans ih.2⟩

end Upgrade.Framework
