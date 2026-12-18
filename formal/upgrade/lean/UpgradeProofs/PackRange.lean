import UpgradeProofs.Semver

/-!
# Core ranges of repository packs and of `.rerail/rerail.json`

Which Rerail runs a repository pack, by the range in its `package.json`
(`peerDependencies["@neralabs/rerail"]`), and which ranges `rerail config migrate` writes.

Models:

* `loads027` — Rerail 0.2.7's `packProblem` (tag `v0.2.7`, `src/engine/catalog/rule-catalog.ts` line 246): a pack runs
  when `semver.satisfies("0.2.7", range, { includePrerelease: true })`.
* `gate03` — main's `packProblem` (`rule-catalog.ts`, lines 340-343): the range must admit the core
  (`satisfiesCoreRange`), and a pack that ships `.rerail` rules is refused on a core at or past 0.3.0-0
  (`atOrPastBreakingCore`) when its range intersects `<0.3.0-0` (`admitsPreBreakingCore`).
* `gateRepo` — the contract spec.md §3 proposes for repository (`path`) packs (option (a)): the range must admit the
  core, and each rule compiles on its own; the pre-0.3.0 heuristic is kept for published packs only.
* `admitsCoreBeforePacksFloor` / `admitsCoreBeforeChannelFloor` (`repository-manifest.ts`), and the `core` values
  `REPOSITORY_MANIFEST_PACKS_CORE` (`>=0.3.2-0`) and `REPOSITORY_MANIFEST_CHANNEL_CORE` (`>=0.3.3-0`).

Assumption A5: every range here is valid (`semver.validRange(range) !== null`); an invalid one is refused by every
release alike, which no migration writes.
-/

set_option linter.unusedSimpArgs false

namespace Upgrade.PackRange

open Upgrade Upgrade.Semver

/-- `0.2.7`, the customer's release and npm's `latest` today. -/
def v027 : Version := v 0 2 7
/-- `RERAIL_PACK_CORE_FLOOR`, as the gate writes it: `0.3.0-0`. -/
def floor030 : Version := v0 0 3 0
/-- `>=0.2.1`: the range the customer's packs (and Rerail's own 0.2.x packs) were written with. -/
def r021 : Range := ge (v 0 2 1)
/-- `>=0.3.0-0`: the range that makes 0.3.x accept such a pack today. -/
def r030 : Range := ge floor030
/-- `>=0.3.0`, written without `-0`. -/
def r030rel : Range := ge (v 0 3 0)

/-- `admitsPreBreakingCore(range)`: `semver.intersects(range, "<0.3.0-0", { includePrerelease: true })`. -/
def admitsPreBreakingCore (r : Range) : Bool := intersects r (lt floor030)

/-- `atOrPastBreakingCore(core)`: `semver.gte(core, "0.3.0-0")`. -/
def atOrPastBreakingCore (c : Version) : Bool := cmp c floor030 != .lt

/-- Rerail 0.2.7's verdict on a pack with core range `r`. -/
def loads027 (r : Range) : Bool := satisfies v027 r

/-- Main's verdict on a pack with core range `r` on core `c`; `rerail` says whether it ships `.rerail` rules. -/
def gate03 (c : Version) (rerail : Bool) (r : Range) : Bool :=
  satisfies c r && !(atOrPastBreakingCore c && rerail && admitsPreBreakingCore r)

/-- The proposed contract for a repository pack: the range alone (each rule then compiles, or is quarantined, on its
own). -/
def gateRepo (c : Version) (r : Range) : Bool := satisfies c r

/-! ## Exact intersection of a lower and an upper bound -/

/-- `semver.intersects(">=x", "<y")` is exactly `x < y`: node-semver's answer is the true one for this shape. -/
theorem intersects_ge_lt (x y : Version) : intersects (ge x) (lt y) = true ↔ cmp x y = .lt := by
  constructor
  · intro h
    by_cases hy : y = nullVersion
    · subst hy; simp [intersects, ge, lt, isSatisfiable, isSatRev, Comp.intersects] at h
    · have hy' : (y == nullVersion) = false := by simp [hy]
      simp [intersects, ge, lt, isSatisfiable, isSatRev, Comp.intersects, hy', Op.isGt, Op.isLt, Op.hasEq] at h
      exact h.2
  · intro h
    exact intersects_of_satisfies (v := x) (satisfies_ge.2 (by rw [cmp_refl]; simp)) (satisfies_lt.2 h)

/-! ## The customer's blocker -/

/-- `>=0.2.1` admits every core at or past 0.3.0-0: every 0.3.x release and canary, and every later one. -/
theorem r021_admits_every_breaking_core (c : Version) (h : atOrPastBreakingCore c = true) : satisfies c r021 = true := by
  have hlt : cmp c floor030 ≠ .lt := by simpa [atOrPastBreakingCore] using h
  apply satisfies_ge.2
  have h1 : cmp (v 0 2 1) floor030 = .lt := by decide
  have h2 : cmp floor030 c ≠ .gt := cmp_lawful.not_gt_of_not_lt c floor030 hlt
  have h4 : cmp c (v 0 2 1) = .gt := cmp_gt_iff.2 (cmp_lawful.lt_le _ _ _ h1 h2)
  rw [h4]; simp

/-- So by semver alone 0.3.x would run it, and 0.2.7 runs it. -/
theorem r021_loads_on_027 : loads027 r021 = true := by decide

/-- But it intersects `<0.3.0-0`, so main refuses it on every 0.3.x core when it ships `.rerail` rules. -/
theorem r021_admits_pre_breaking : admitsPreBreakingCore r021 = true := by decide

theorem r021_refused_on_every_breaking_core (c : Version) (h : atOrPastBreakingCore c = true) :
    gate03 c true r021 = false := by
  simp [gate03, h, r021_admits_pre_breaking]

/-- `>=0.3.0-0`, which main accepts, is refused by 0.2.7. -/
theorem r030_refused_by_027 : loads027 r030 = false := by decide

theorem r030_accepted_on_every_breaking_core (c : Version) (h : atOrPastBreakingCore c = true) :
    gate03 c true r030 = true := by
  have hs : satisfies c r030 = true := satisfies_ge.2 (by simpa [atOrPastBreakingCore] using h)
  have hn : admitsPreBreakingCore r030 = false := by decide
  simp [gate03, hs, hn]

/-- **No range serves both.** Whatever range a pack that ships `.rerail` rules writes, if 0.2.7 runs it then main
refuses it on every core at or past 0.3.0-0. It holds for any release below 0.3.0-0 in place of 0.2.7, and for
ranges of any shape (unions, caret, tilde, hyphen), because `intersects` finds the witness. -/
theorem no_range_serves_both (r : Range) (old c : Version) (hold : cmp old floor030 = .lt)
    (h1 : satisfies old r = true) (hc : atOrPastBreakingCore c = true) : gate03 c true r = false := by
  have : admitsPreBreakingCore r = true := intersects_of_satisfies h1 (satisfies_lt.2 hold)
  simp [gate03, hc, this]

theorem no_range_serves_027_and_03 (r : Range) (c : Version) (h1 : loads027 r = true) (hc : atOrPastBreakingCore c = true) :
    gate03 c true r = false :=
  no_range_serves_both r v027 c (by decide) h1 hc

/-- spec.md §3 (c): the union `>=0.2.1 <0.3.0-0 || >=0.3.0-0` is refused too. -/
def unionTrick : Range := [[.mk .ge (v 0 2 1), .mk .lt floor030], [.mk .ge floor030]]

theorem union_trick_refused (c : Version) (hc : atOrPastBreakingCore c = true) : gate03 c true unionTrick = false :=
  no_range_serves_027_and_03 unionTrick c (by decide) hc

/-- A pack with JSON rules only is not subject to the heuristic: `>=0.2.1` runs on 0.2.7 and on every 0.3.x. -/
theorem json_only_pack_runs_on_both (c : Version) (hc : atOrPastBreakingCore c = true) :
    loads027 r021 = true ∧ gate03 c false r021 = true := by
  refine ⟨by decide, ?_⟩
  simp [gate03, r021_admits_every_breaking_core c hc]

/-! ## The proposed contract for repository packs (spec.md §3, option (a)) -/

/-- Under the proposed contract, a repository pack's acceptance on any core is exactly its range's semantics. -/
theorem gateRepo_is_range (c : Version) (r : Range) : gateRepo c r = satisfies c r := rfl

/-- …so the customer's `>=0.2.1` runs, unchanged, on 0.2.7 and on every core at or past 0.3.0-0: no file is
edited, and teams upgrade one machine at a time. -/
theorem r021_runs_everywhere_under_repo_contract (c : Version) (hc : cmp c (v 0 2 1) ≠ .lt) :
    loads027 r021 = true ∧ gateRepo c r021 = true :=
  ⟨by decide, satisfies_ge.2 hc⟩

/-- And a range still refuses a core it does not admit: a pack that says `>=0.4.0` is refused by 0.3.3. -/
example : gateRepo (v 0 3 3) (ge (v 0 4 0)) = false := by decide

/-! ## Prerelease edges -/

/-- `>=0.3.0` written without `-0` leaves out every 0.3.0 canary and beta (`0.3.0-beta.2` is on npm). -/
def beta2 : Version := ⟨0, 3, 0, [.alnum [98, 101, 116, 97] /- "beta" -/, .num 2]⟩

theorem r030rel_excludes_030_prereleases : satisfies beta2 r030rel = false ∧ satisfies beta2 r030 = true := by decide

/-- `0.3.3-canary.4` (npm's `canary` today) is past the 0.3.0 floor and before the 0.3.3 release. -/
def canary334 : Version := ⟨0, 3, 3, [.alnum [99, 97, 110, 97, 114, 121] /- "canary" -/, .num 4]⟩

theorem canary_ordering :
    atOrPastBreakingCore canary334 = true ∧ cmp canary334 (v 0 3 3) = .lt ∧ cmp (v 0 3 2) canary334 = .lt := by decide

/-! ## The ranges `rerail config migrate` writes into `.rerail/rerail.json` -/

/-- `REPOSITORY_MANIFEST_PACKS_FLOOR` and `REPOSITORY_MANIFEST_CHANNEL_FLOOR`, as the checks write them (`-0`). -/
def packsFloor : Version := v0 0 3 2
def channelFloor : Version := v0 0 3 3

/-- `REPOSITORY_MANIFEST_PACKS_CORE` = `>=0.3.2-0`, `REPOSITORY_MANIFEST_CHANNEL_CORE` = `>=0.3.3-0`. -/
def packsCore : Range := ge packsFloor
def channelCore : Range := ge channelFloor

def admitsCoreBeforePacksFloor (r : Range) : Bool := intersects r (lt packsFloor)
def admitsCoreBeforeChannelFloor (r : Range) : Bool := intersects r (lt channelFloor)

/-- The written values pass the checks the written file is then held to (else `config migrate` would write a file
`config check` refuses, and refuse its own output on a rerun). -/
theorem written_cores_pass_their_floors :
    admitsCoreBeforePacksFloor packsCore = false ∧ admitsCoreBeforePacksFloor channelCore = false ∧
    admitsCoreBeforeChannelFloor channelCore = false := by decide

/-- The packs core does not pass the channel floor: a manifest naming a `channel` needs the raise to `>=0.3.3-0`. -/
theorem packs_core_needs_raise_for_channel : admitsCoreBeforeChannelFloor packsCore = true := by decide

/-- Exactly the intended set: `>=0.3.2-0` admits a version iff it is at or past 0.3.2-0, so every 0.3.2 canary and
every later release, and no 0.3.1, 0.3.0 or 0.2.x. -/
theorem packsCore_admits_exactly (c : Version) : satisfies c packsCore = true ↔ cmp c packsFloor ≠ .lt := satisfies_ge

/-- A `core` the floors refuse is exactly one admitting some release below the floor (the check is a true
`intersects`, not a syntactic one, for lower-bound cores). -/
theorem lower_bound_core_floor (x : Version) : admitsCoreBeforePacksFloor (ge x) = true ↔ cmp x packsFloor = .lt :=
  intersects_ge_lt x packsFloor

/-- The 0.2.7 reader has no manifest gate at all, and no `core` excludes it (0800 §7): `>=0.3.2-0` does not admit
0.2.7, but 0.2.7 never reads it. Recorded as the model's reader matrix in `Config.lean`. -/
theorem packsCore_excludes_027 : satisfies v027 packsCore = false := by decide

end Upgrade.PackRange
