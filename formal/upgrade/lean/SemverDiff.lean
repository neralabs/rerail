import UpgradeProofs.Semver

/-!
# Differential check of the semver model against node-semver

Prints test lines the model decides; `scripts/semver-diff.mjs` recomputes each with node-semver 7.8.6
(`{ includePrerelease: true }`) and fails on any difference:

* `S <version> <range> <bool>` — `satisfies`;
* `I <range> <range> <bool>` — `intersects`.

Ranges are printed in node-semver's own desugared form (operator and full version per comparator, `||` between
sets), which it parses back to the same comparator sets (assumption A1). Comparators node-semver normalises away
(`>=0.0.0-0` becomes `*`; a set holding `<0.0.0-0` or `*` beside others is collapsed) are generated only where the
parse keeps them as written.
-/

open Upgrade.Semver

def identStr : Ident → String
  | .num n => toString n
  | .alnum s => String.ofList (s.map Char.ofNat)

def versionStr (v : Version) : String :=
  s!"{v.major}.{v.minor}.{v.patch}" ++ (if v.pre = [] then "" else "-" ++ ".".intercalate (v.pre.map identStr))

def opStr : Op → String
  | .lt => "<" | .le => "<=" | .gt => ">" | .ge => ">=" | .eq => "="

def compStr : Comp → String
  | .any => "*"
  | .mk o v => opStr o ++ versionStr v

def rangeStr (r : Range) : String := " || ".intercalate (r.map fun s => " ".intercalate (s.map compStr))

def alnum (s : String) : Ident := .alnum (s.toList.map Char.toNat)

def pres : List (List Ident) :=
  [[], [.num 0], [.num 1], [.num 2], [.num 10], [alnum "a"], [alnum "b"], [alnum "beta", .num 2], [alnum "canary", .num 4],
   [alnum "canary", .num 10], [.num 1, alnum "a"], [.num 0, .num 0], [alnum "a", .num 1, .num 0], [alnum "A"], [alnum "a-b"]]

def versions : List Version := Id.run do
  let mut out := []
  for M in [0, 1] do
    for m in [0, 2, 3] do
      for p in [0, 1, 7] do
        for pre in pres do
          out := ⟨M, m, p, pre⟩ :: out
  return out.reverse

def ops : List Op := [.lt, .le, .gt, .ge, .eq]

/-- A small linear congruential generator, so the cases are the same on every run. -/
def next (s : Nat) : Nat := (s * 6364136223846793005 + 1442695040888963407) % 18446744073709551616

def pick {α : Type} [Inhabited α] (l : List α) (s : Nat) : α := l.getD ((s / 65536) % l.length) default

instance : Inhabited Version := ⟨⟨0, 0, 0, []⟩⟩
instance : Inhabited Op := ⟨.lt⟩

/-- A comparator safe to place in a multi-comparator set: never `*`, `<0.0.0-0` or `>=0.0.0-0`. -/
def safeComp (s : Nat) : Comp × Nat :=
  let s1 := next s
  let s2 := next s1
  let v := pick versions s1
  let o := pick ops s2
  if v = nullVersion && (o == .lt || o == .ge) then (.mk .gt v, s2) else (.mk o v, s2)

def randSet (s : Nat) : CompSet × Nat := Id.run do
  let mut s := next s
  let n := 1 + (s / 65536) % 3
  let mut out : CompSet := []
  for _ in [0:n] do
    let (c, s') := safeComp s
    out := out ++ [c]
    s := s'
  return (out, s)

def randRange (s : Nat) : Range × Nat := Id.run do
  let mut s := next s
  let n := 1 + (s / 65536) % 3
  let mut out : Range := []
  for _ in [0:n] do
    let (c, s') := randSet s
    out := out ++ [c]
    s := s'
  return (out, s)

def boolStr (b : Bool) : String := if b then "true" else "false"

def main : IO Unit := do
  let out ← IO.getStdout
  -- every version against every single comparator (the special ones included, each alone)
  let singles : List Range :=
    [[[.any]]] ++ [[[.mk .lt nullVersion]]] ++ versions.flatMap fun v => (ops.filter fun o => !(v = nullVersion && o == .ge)).map fun o => [[.mk o v]]
  for v in versions do
    for r in singles do
      out.putStrLn s!"S\t{versionStr v}\t{rangeStr r}\t{boolStr (satisfies v r)}"
  -- every pair of single comparators
  for r1 in singles do
    for r2 in singles do
      out.putStrLn s!"I\t{rangeStr r1}\t{rangeStr r2}\t{boolStr (intersects r1 r2)}"
  -- random unions of comparator sets
  let mut s := 42
  for _ in [0:20000] do
    let (r1, s1) := randRange s
    let (r2, s2) := randRange s1
    let v := pick versions (next s2)
    out.putStrLn s!"S\t{versionStr v}\t{rangeStr r1}\t{boolStr (satisfies v r1)}"
    out.putStrLn s!"I\t{rangeStr r1}\t{rangeStr r2}\t{boolStr (intersects r1 r2)}"
    s := next (next s2)
