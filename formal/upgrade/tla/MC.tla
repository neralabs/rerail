--------------------------------- MODULE MC ---------------------------------
(***************************************************************************)
(* The team TLC checks: two people. p1 has a main checkout c1 and a linked *)
(* worktree w1 (a branch that predates the migration until it pulls), and *)
(* runs the team migration in c1; p2 has a main checkout c2. Two          *)
(* repository packs (pa holds ra, pb holds rb), one `.rerail/rules/` rule  *)
(* (rt), library rules k1 (p1's) and ks (both people's, shared by import, *)
(* which either may move into the repository), and n1, which p1 creates   *)
(* on 0.2.7 after a downgrade. The cfg files choose the design and which  *)
(* ids keep their meaning on the new engine (`Compat`).                    *)
(***************************************************************************)
EXTENDS UpgradeTeam

MCOwner     == [c \in {"c1", "w1", "c2"} |-> IF c = "c2" THEN "p2" ELSE "p1"]
MCOnePackOf == [r \in {"rb"} |-> "pb"]
MCNoNewOf  == [p \in {"p1", "p2"} |-> {}]
MCPackOf    == [r \in {"ra", "rb"} |-> IF r = "ra" THEN "pa" ELSE "pb"]
MCCustOf    == [p \in {"p1", "p2"} |-> IF p = "p1" THEN {"k1", "ks"} ELSE {"ks"}]
MCNewOf     == [p \in {"p1", "p2"} |-> IF p = "p1" THEN {"n1"} ELSE {}]
MCMoveId    == [i \in {"ks"} |-> i]
\* The `local:` strip, were `rules move` to change the id it writes (IdStable's own check).
MCMoveIdRenamed == [i \in {"ks"} |-> "ks-renamed"]
=============================================================================
