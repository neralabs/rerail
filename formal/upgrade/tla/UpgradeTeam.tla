---------------------------- MODULE UpgradeTeam ----------------------------
(***************************************************************************)
(* A team upgrading Rerail from 0.2.7 ("old") to the next release          *)
(* ("new"), one person at a time, while sharing one Git remote.            *)
(*                                                                         *)
(* What one person has:                                                    *)
(*   - an installed core (`ver`) and installed Rerail packs (`ipk`), each  *)
(*     old or new; `rerail update` and `rerail packs update` are separate  *)
(*     steps, so a crash between them is a state;                          *)
(*   - a home: legacy database text applicable to this repository (`db`), *)
(*     personal files (`home`), a validated target projection (`runtime`), *)
(*     the once-per-machine marker of                                    *)
(*     the "once" personal migration (`mark`), and the daemon's recorded   *)
(*     copies of a main checkout's `.rerail/rules/` (`rec`, the table      *)
(*     `checkout_rule_files`, 0797 §1);                                    *)
(*   - checkouts of the shared repository: a working tree (`wt`, its       *)
(*     local commits included) and the remote tree it last synced with     *)
(*     (`sync`, the merge base of its next pull).                          *)
(*                                                                         *)
(* A tree is the `.rerail/` folder of a commit, abstracted to what decides *)
(* which rules load: whether `.rerail/packs.json` exists (`pj`), whether   *)
(* `.rerail/rerail.json` lists the packs (`mf`), each repository pack's    *)
(* package.json core range (`range`), whether a packs migration added a   *)
(* 0.3-only copy of a pack (`dual`), and the text of every rule file      *)
(* (`syn`: "L" is 0.2.x text, "N" is text ported to 0.3, "LN" is the     *)
(* 0.2.x file kept with the port beside it where 0.2.7 does not look).    *)
(*                                                                         *)
(* Two classes of migration step (the Integrator's `rerail migrate`):      *)
(*   - machine steps (the personal rules: `library_rules` <-> `~/.rerail`),*)
(*     run by new on its own and by `rerail migrate --apply`; they write   *)
(*     the home, never a repository;                                       *)
(*   - repository steps (repository packs, rule syntax, configuration),    *)
(*     run in one checkout with `--repository-files`, the person's word    *)
(*     that the whole team runs the release, then committed and pushed.    *)
(*                                                                         *)
(* Every write is its own step, so a crash between two writes is a state, *)
(* and running the command again is a resume. Every design choice is a    *)
(* constant, so one configuration checks one design (README.md).          *)
(***************************************************************************)
EXTENDS Naturals, FiniteSets, TLC

CONSTANTS
  Actions,         \* enabled actions; focused configurations restrict interleavings explicitly
  People,          \* the team
  Checkouts,       \* every checkout of the shared repository, on anyone's machine
  Owner,           \* [Checkouts -> People]
  Main,            \* the main checkouts (one per person); the others are linked worktrees
  Migrators,       \* checkouts whose owner runs the repository steps (fair)
  Packs,           \* the repository's rule packs (`path` packs listed by `.rerail/packs.json`)
  PackOf,          \* [PackIds -> Packs]: the pack each pack rule is in
  TeamIds,         \* ids in `.rerail/rules/` at the start
  CustOf,          \* [People -> SUBSET LibIds]: each person's `library_rules` at the start
  NewOf,           \* [People -> SUBSET LibIds]: library rules a person creates later, on 0.2.7
  MoveIds,         \* library rules a person may `rerail rules move` into the repository
  Compat,          \* ids whose 0.2.x text runs unchanged on the new engine
  MaxDowngrades,   \* bound on downgrades (`rerail update --version 0.2.7`)
  MaxCrashes,      \* bound on crashes inside a repository-step run
  OldReportsSkips, \* whether 0.2.7 reports a rule file or library row it cannot load (it does not:
                   \* #1736, after 0.2.7, stopped skipping them silently)
  \* ---- the design under check ----
  PackFloor,       \* "strict": new refuses a pack whose range admits < 0.3.0 (main today);
                   \* "compile": new loads a repository pack whose rules compile (M1)
  PackMig,         \* repository-packs step: "none" | "range" (package.json -> >=0.3.0-0) | "dual" (0.3 copy)
  RewriteAll,      \* rule-syntax step ports every rule, not only those `Compat` leaves out
  PortMode,        \* "inPlace": the port replaces the 0.2.x text; "beside": the port is written
                   \* where 0.2.7 does not read (a subfolder) and new prefers it, the 0.2.x file kept
  ConfigMove,      \* configuration step (`rerail config migrate`: packs.json -> rerail.json) runs
  ConfigResumable, \* `config migrate` finishes a tree a crashed run left with both files
  RepoStepsWait,   \* repository steps run only while everyone is on new (`--repository-files` is true)
  DowngradeGuard,  \* a downgrade is refused while this machine holds a migrated file 0.2.7 would skip
  Personal,        \* machine step: "once" (rejected destructive proposal) | "sync" (earlier contract:
                   \* ported text overwrites the compatibility row) | "projection" (current contract:
                   \* raw row stays legacy; new reads a separately validated runtime projection)
  RetireWaitsForRecord, \* update's retirement of a moved library rule waits for the daemon's copy
  MoveId           \* [MoveIds -> Ids]: the id `rules move` writes (the rule's own in the real design)

PackIds  == DOMAIN PackOf
LibIds   == (UNION {CustOf[p] : p \in People}) \cup (UNION {NewOf[p] : p \in People}) \cup MoveIds
RepoIds  == TeamIds \cup MoveIds \cup {MoveId[i] : i \in MoveIds}   \* ids that can be in `.rerail/rules/`
TreeIds  == PackIds \cup RepoIds
IP       == "installed"                                              \* the Rerail packs the home selected
Ids      == TreeIds \cup LibIds \cup {IP}
\* The ids anyone has at the start or creates later: a migration must not bring a new one in (IdStable).
OrigIds  == PackIds \cup TeamIds \cup LibIds \cup {IP}

Versions == {"old", "new"}
Forms    == {"absent", "L", "N", "LN"}

Tree == [pj : BOOLEAN, mf : {"none", "packs"}, range : [Packs -> {"open", "ge030"}],
         dual : [Packs -> BOOLEAN], syn : [TreeIds -> Forms]]

T0 == [pj |-> TRUE, mf |-> "none", range |-> [k \in Packs |-> "open"],
       dual |-> [k \in Packs |-> FALSE],
       syn |-> [i \in TreeIds |-> IF i \in PackIds \cup TeamIds THEN "L" ELSE "absent"]]

VARIABLES ver, ipk, db, home, runtime, mark, rec, wt, sync, remote, run, hadC, downs, crashes, made

vars == <<ver, ipk, db, home, runtime, mark, rec, wt, sync, remote, run, hadC, downs, crashes, made>>
repo == <<wt, sync, remote>>

----------------------------------------------------------------------------
(* What a version loads.                                                   *)

\* Whether version v runs rule text s: old runs 0.2.x text only (a port uses what 0.2.7 lacks);
\* new runs ported text, and 0.2.x text whose meaning 0.3.0 kept.
Runs(v, id, s) == s = "LN" \/ IF v = "old" THEN s = "L" ELSE (s = "N" \/ (s = "L" /\ id \in Compat))

\* Whether version v loads a repository pack with core range r.
RangeOk(v, r) == IF v = "old" THEN r = "open" ELSE (r = "ge030" \/ PackFloor = "compile")

\* A copy of a rule as read: run, refused with a reason, or skipped without a word ("silent").
\* `quiet` marks the copies 0.2.7 skips silently when it cannot load them (rule files, library rows).
Entry(i, s, ok, v, quiet) ==
  [id |-> i, src |-> s,
   st |-> IF ok THEN "run" ELSE IF v = "old" /\ quiet /\ ~OldReportsSkips THEN "silent" ELSE "refused"]

\* What new reads of a person's custom rules: id -> text ("absent" when it reads none).
NewLib(p, i) ==
  CASE Personal = "once"        -> IF mark[p] THEN home[p][i] ELSE db[p][i]
    [] Personal = "sync"        -> db[p][i]
    [] Personal = "projection"  -> IF runtime[p][i] # "absent" THEN runtime[p][i] ELSE db[p][i]

\* What the person owning checkout c runs there now: one entry per copy of a rule it reads.
Entries(c) ==
  LET p == Owner[c]
      v == ver[p]
      t == wt[c]
      \* new refuses `.rerail/` with a reason when both files list the packs (0800 §3)
      gate == v = "new" /\ t.pj /\ t.mf = "packs"
      \* 0.2.7 reads only `.rerail/packs.json`; new reads either
      listed == IF v = "old" THEN t.pj ELSE (t.pj \/ t.mf = "packs")
      packs == IF ~listed THEN {} ELSE
                 {Entry(r, <<"pack", "orig">>,
                        ~gate /\ RangeOk(v, t.range[PackOf[r]]) /\ Runs(v, r, t.syn[r]), v, FALSE) : r \in PackIds}
                 \cup {Entry(r, <<"pack", "copy">>, ~gate /\ RangeOk(v, "ge030") /\ Runs(v, r, "N"), v, FALSE)
                         : r \in {x \in PackIds : t.dual[PackOf[x]]}}
      own == {i \in RepoIds : t.syn[i] # "absent"}
      team == {Entry(i, <<"team", "own">>, ~gate /\ Runs(v, i, t.syn[i]), v, TRUE) : i \in own}
      \* a linked worktree runs its main checkout's recorded copies of the ids it does not name (0797 §1)
      recIds == IF c \in Main THEN {} ELSE {i \in RepoIds : rec[p][i] # "absent" /\ i \notin own}
      recd == {Entry(i, <<"team", "recorded">>, ~gate /\ Runs(v, i, rec[p][i]), v, TRUE) : i \in recIds}
      \* a loaded `.rerail/rules/` rule wins over a library or personal rule of its id (0797 §4)
      shadow == {e.id : e \in {x \in team \cup recd : x.st = "run"}}
      libText == [i \in LibIds |-> IF v = "old" THEN db[p][i] ELSE NewLib(p, i)]
      lib == {Entry(i, <<"lib", "lib">>, Runs(v, i, libText[i]), v, TRUE)
                : i \in {x \in LibIds \ shadow : libText[x] # "absent"}}
      inst == {Entry(IP, <<"installed", "home">>, ipk[p] = v, v, FALSE)}
  IN packs \cup team \cup recd \cup lib \cup inst

RunIds(c)     == {e.id : e \in {x \in Entries(c) : x.st = "run"}}
RefusedIds(c) == {e.id : e \in {x \in Entries(c) : x.st = "refused"}}

\* Every rule the person owning c has, wherever it is kept, whether or not this version reads it.
Vis(c) ==
  LET p == Owner[c] IN
  PackIds \cup {IP}
  \cup {i \in RepoIds : wt[c].syn[i] # "absent"}
  \cup (IF c \in Main THEN {} ELSE {i \in RepoIds : rec[p][i] # "absent"})
  \cup {i \in LibIds : db[p][i] # "absent" \/ home[p][i] # "absent"}

----------------------------------------------------------------------------
(* The repository steps on one tree, in `rerail migrate`'s order:          *)
(* repository-packs, rule-syntax, configuration; one write per step.       *)
(* `inRun` is whether this invocation made the previous write: a crash    *)
(* ends the invocation, and the next one sees only the tree.               *)

NeedsPort(i) == RewriteAll \/ i \notin Compat

TeamNext(t, inRun) ==
  IF PackMig = "range" /\ \E k \in Packs : t.range[k] = "open"
  THEN (LET k == CHOOSE x \in Packs : t.range[x] = "open" IN [t EXCEPT !.range[k] = "ge030"])
  ELSE IF PackMig = "dual" /\ \E k \in Packs : ~t.dual[k]
  THEN (LET k == CHOOSE x \in Packs : ~t.dual[x] IN [t EXCEPT !.dual[k] = TRUE])
  ELSE IF \E i \in TreeIds : t.syn[i] = "L" /\ NeedsPort(i)
  THEN (LET i == CHOOSE x \in TreeIds : t.syn[x] = "L" /\ NeedsPort(x) IN
        [t EXCEPT !.syn[i] = IF PortMode = "beside" THEN "LN" ELSE "N"])
  ELSE IF ConfigMove /\ t.pj /\ t.mf = "none" THEN [t EXCEPT !.mf = "packs"]
  ELSE IF ConfigMove /\ t.pj /\ t.mf = "packs"
  THEN (IF ConfigResumable \/ inRun THEN [t EXCEPT !.pj = FALSE] ELSE t)   \* else refused: "both files"
  ELSE t

\* A fresh, uninterrupted run from t: its first write is a new invocation's.
\* This assumes no concurrent Git/user edit during this invocation; HomeSync separately
\* models old-daemon writes between personal-sync planning and each apply action.
RECURSIVE RunFrom(_, _)
RunFrom(t, inRun) == IF TeamNext(t, inRun) = t THEN t ELSE RunFrom(TeamNext(t, inRun), TRUE)
TeamMigrate(t) == RunFrom(t, FALSE)

TeamMigrated(t) ==
  /\ ConfigMove => (~t.pj /\ t.mf = "packs")
  /\ \A i \in TreeIds : t.syn[i] = "L" => ~NeedsPort(i)
  /\ PackMig = "range" => \A k \in Packs : t.range[k] = "ge030"
  /\ PackMig = "dual" => \A k \in Packs : t.dual[k]

\* A tree holding a repository step's write that 0.2.7 does not follow.
OldMisses(t) == ~t.pj \/ (\E i \in TreeIds : t.syn[i] = "N") \/ (\E k \in Packs : t.range[k] = "ge030")

\* Three-way merge, file by file; a conflict is resolved by taking the remote's side.
M3(o, b, r) == IF b = o THEN r ELSE IF r = o THEN b ELSE r
Merge(o, b, r) ==
  [pj |-> M3(o.pj, b.pj, r.pj), mf |-> M3(o.mf, b.mf, r.mf),
   range |-> [k \in Packs |-> M3(o.range[k], b.range[k], r.range[k])],
   dual |-> [k \in Packs |-> M3(o.dual[k], b.dual[k], r.dual[k])],
   syn |-> [i \in TreeIds |-> M3(o.syn[i], b.syn[i], r.syn[i])]]

----------------------------------------------------------------------------
(* The machine step: a person's custom rules, `library_rules` <-> files.   *)
(* One write per step. The ported text of a rule 0.3.0 changed is "N".     *)

\* The file the machine step writes for a row: the row's text, ported when 0.3.0 changed its meaning.
Ported(i) == IF i \in Compat THEN "L" ELSE "N"

HomeState(p) == [db |-> db[p], home |-> home[p], runtime |-> runtime[p], mark |-> mark[p]]

\* One write of the machine step on a home s = [db, home, runtime, mark].
PStep(s) ==
  LET export == {i \in LibIds : s.db[i] # "absent" /\ s.home[i] = "absent"} IN
  IF Personal = "once" THEN
    IF export # {} /\ ~s.mark
    THEN (LET i == CHOOSE x \in export : TRUE IN [s EXCEPT !.home[i] = Ported(i)])
    ELSE IF ~s.mark THEN [s EXCEPT !.mark = TRUE]
    ELSE IF \E i \in LibIds : s.db[i] # "absent" /\ s.home[i] # "absent"
    THEN (LET i == CHOOSE x \in LibIds : s.db[x] # "absent" /\ s.home[x] # "absent" IN
          [s EXCEPT !.db[i] = "absent"])
    ELSE s
  ELSE \* "sync" and "projection": export any row without a file, including legacy-created rules
    IF export # {}
    THEN (LET i == CHOOSE x \in export : TRUE IN [s EXCEPT !.home[i] = Ported(i)])
    ELSE IF Personal = "sync" /\ \E i \in LibIds : s.db[i] = "L" /\ s.home[i] = "N"
    \* the ported file is imported: the row now holds the ported text
    THEN (LET i == CHOOSE x \in LibIds : s.db[x] = "L" /\ s.home[x] = "N" IN [s EXCEPT !.db[i] = "N"])
    ELSE IF Personal = "projection" /\ \E i \in LibIds : s.home[i] # "absent" /\ s.runtime[i] # s.home[i]
    \* Atomic validated projection publication; raw compatibility text is unchanged.
    \* Source-document/hash revalidation is an implementation obligation (HomeSync's
    \* row fingerprint abstraction), not an assumed direct read of unvalidated files.
    THEN (LET i == CHOOSE x \in LibIds : s.home[x] # "absent" /\ s.runtime[x] # s.home[x] IN
          [s EXCEPT !.runtime[i] = s.home[i]])
    ELSE s

PNext(p) == PStep(HomeState(p))
PersonalMigrate(p) == PNext(p) = HomeState(p)

RECURSIVE PRun(_)
PRun(s) == IF PStep(s) = s THEN s ELSE PRun(PStep(s))

\* A home the machine step has finished: every row has its file, and the design's last writes done.
PDone(s) ==
  /\ \A i \in LibIds : s.db[i] # "absent" => s.home[i] # "absent"
  /\ Personal = "once" => (s.mark /\ \A i \in LibIds : s.db[i] = "absent")
  /\ Personal = "sync" => \A i \in LibIds : ~(s.db[i] = "L" /\ s.home[i] = "N")
  /\ Personal = "projection" => \A i \in LibIds : s.home[i] = s.runtime[i]

\* What this machine holds that 0.2.7 would skip: a migrated tree, or a library row in ported text.
MachineOldMisses(p) ==
  \/ \E c \in Checkouts : Owner[c] = p /\ OldMisses(wt[c])
  \/ \E i \in LibIds : db[p][i] = "N"
  \/ (Personal = "once" /\ mark[p])

----------------------------------------------------------------------------
Init ==
  /\ ver = [p \in People |-> "old"]
  /\ ipk = [p \in People |-> "old"]
  /\ db = [p \in People |-> [i \in LibIds |-> IF i \in CustOf[p] THEN "L" ELSE "absent"]]
  /\ home = [p \in People |-> [i \in LibIds |-> "absent"]]
  /\ runtime = [p \in People |-> [i \in LibIds |-> "absent"]]
  /\ mark = [p \in People |-> FALSE]
  /\ rec = [p \in People |-> [i \in RepoIds |-> IF i \in TeamIds THEN "L" ELSE "absent"]]
  /\ wt = [c \in Checkouts |-> T0]
  /\ sync = [c \in Checkouts |-> T0]
  /\ remote = T0
  /\ run = [c \in Checkouts |-> FALSE]
  /\ downs = 0
  /\ crashes = 0
  /\ made = {}
  /\ hadC = [c \in Checkouts |-> Vis(c)]

\* --- Rerail on one machine -------------------------------------------------

\* `rerail update`: the core only. It writes nothing in a repository (0797 §3).
Update(p) ==
  /\ ver[p] = "old"
  /\ ver' = [ver EXCEPT ![p] = "new"]
  /\ UNCHANGED <<ipk, db, home, runtime, mark, rec, repo, run, downs, crashes, made>>

\* `rerail update --version 0.2.7`, run by new, at most MaxDowngrades times in all.
Downgrade(p) ==
  /\ ver[p] = "new" /\ downs < MaxDowngrades
  /\ DowngradeGuard => ~MachineOldMisses(p)
  /\ ver' = [ver EXCEPT ![p] = "old"]
  /\ downs' = downs + 1
  /\ UNCHANGED <<ipk, db, home, runtime, mark, rec, repo, run, crashes, made>>

\* `rerail packs update`, which `rerail update` runs after the core: the installed packs follow it.
PacksUpdate(p) ==
  /\ ipk[p] # ver[p]
  /\ ipk' = [ipk EXCEPT ![p] = ver[p]]
  /\ UNCHANGED <<ver, db, home, runtime, mark, rec, repo, run, downs, crashes, made>>

\* Update-time retirement detaches a personal rule from this repository once
\* the main checkout and default branch hold matching text. The current
\* contract retains raw legacy payloads elsewhere; only applicability is removed.
Retire(p, i) ==
  \E c \in Main :
    /\ Owner[c] = p /\ ver[p] = "new" /\ i \in MoveIds
    /\ db[p][i] # "absent"
    /\ wt[c].syn[i] = db[p][i] /\ remote.syn[i] = db[p][i] /\ Runs("new", i, db[p][i])
    /\ RetireWaitsForRecord => rec[p][i] = wt[c].syn[i]
    /\ db' = [db EXCEPT ![p][i] = "absent"]
    \* These maps describe rules attached to THIS shared repository. Retirement
    \* removes applicability here, not the retained legacy payload/files on disk.
    /\ home' = IF Personal = "once" THEN home ELSE [home EXCEPT ![p][i] = "absent"]
    /\ runtime' = [runtime EXCEPT ![p][i] = "absent"]
    /\ UNCHANGED <<ver, ipk, mark, rec, repo, run, downs, crashes, made>>

\* The machine step, run by new on its own (daemon start, update's refresh) or by `--apply`.
PersonalStep(p) ==
  /\ ver[p] = "new"
  /\ ~PersonalMigrate(p)
  /\ LET n == PNext(p) IN
       /\ db' = [db EXCEPT ![p] = n.db]
       /\ home' = [home EXCEPT ![p] = n.home]
       /\ runtime' = [runtime EXCEPT ![p] = n.runtime]
       /\ mark' = [mark EXCEPT ![p] = n.mark]
  /\ UNCHANGED <<ver, ipk, rec, repo, run, downs, crashes, made>>

\* A person creates a library rule on 0.2.7 (after a downgrade, or before updating).
AddCustom(p, i) ==
  /\ ver[p] = "old" /\ i \in NewOf[p] /\ i \notin made
  /\ db' = [db EXCEPT ![p][i] = "L"]
  /\ made' = made \cup {i}
  /\ UNCHANGED <<ver, ipk, home, runtime, mark, rec, repo, run, downs, crashes>>

\* The daemon records a main checkout's `.rerail/rules/` (0797 §1): a file the running version
\* cannot load keeps its last good copy (`rowStands`); a removed file drops its row.
Record(c) ==
  /\ c \in Main
  /\ LET p == Owner[c]
         v == ver[p]
         n == [i \in RepoIds |-> IF wt[c].syn[i] = "absent" THEN "absent"
                                 ELSE IF Runs(v, i, wt[c].syn[i]) THEN wt[c].syn[i] ELSE rec[p][i]]
     IN /\ n # rec[p]
        /\ rec' = [rec EXCEPT ![p] = n]
  /\ UNCHANGED <<ver, ipk, db, home, runtime, mark, repo, run, downs, crashes, made>>

\* --- Commands a person runs in a checkout -------------------------------------

\* One write of the repository steps (`rerail migrate --repository-files`, new only).
MigrateStep(c) ==
  /\ ver[Owner[c]] = "new"
  /\ RepoStepsWait => \A p \in People : ver[p] = "new"
  /\ TeamNext(wt[c], run[c]) # wt[c]
  /\ wt' = [wt EXCEPT ![c] = TeamNext(wt[c], run[c])]
  /\ run' = [run EXCEPT ![c] = TRUE]
  /\ UNCHANGED <<ver, ipk, db, home, runtime, mark, rec, sync, remote, downs, crashes, made>>

\* The migration process dies between two writes.
Crash(c) ==
  /\ run[c] /\ crashes < MaxCrashes
  /\ run' = [run EXCEPT ![c] = FALSE]
  /\ crashes' = crashes + 1
  /\ UNCHANGED <<ver, ipk, db, home, runtime, mark, rec, repo, downs, made>>

\* `rerail rules move` (or `rerail migrate --team`): a library rule into the main checkout's
\* `.rerail/rules/`, in the text the person's Rerail runs.
MoveToRepo(c, i) ==
  /\ c \in Main /\ i \in MoveIds
  /\ LET p == Owner[c]
         s == IF ver[p] = "old" THEN db[p][i] ELSE NewLib(p, i)
     IN /\ s # "absent"
        /\ wt[c].syn[MoveId[i]] = "absent"
        /\ wt' = [wt EXCEPT ![c].syn[MoveId[i]] = s]
  /\ run' = [run EXCEPT ![c] = FALSE]
  /\ UNCHANGED <<ver, ipk, db, home, runtime, mark, rec, sync, remote, downs, crashes, made>>

\* --- Git ----------------------------------------------------------------------

\* Commit and push (fast-forward only): the checkout's changes become the remote's tree.
Push(c) ==
  /\ wt[c] # remote /\ sync[c] = remote
  /\ remote' = wt[c]
  /\ sync' = [sync EXCEPT ![c] = wt[c]]
  /\ run' = [run EXCEPT ![c] = FALSE]
  /\ UNCHANGED <<ver, ipk, db, home, runtime, mark, rec, wt, downs, crashes, made>>

\* Commit and pull: the remote's changes merged into the checkout's.
Pull(c) ==
  /\ sync[c] # remote
  /\ wt' = [wt EXCEPT ![c] = Merge(sync[c], wt[c], remote)]
  /\ sync' = [sync EXCEPT ![c] = remote]
  /\ run' = [run EXCEPT ![c] = FALSE]
  /\ UNCHANGED <<ver, ipk, db, home, runtime, mark, rec, remote, downs, crashes, made>>

----------------------------------------------------------------------------
\* `hadC[c]`: every rule the owner of c has had in c, wherever it was kept (a history variable).
Had == hadC' = [c \in Checkouts |-> hadC[c] \cup Vis(c)']

\* Each step with the history variable kept, named so TLC's traces name the step.
DoUpdate(p) == Update(p) /\ Had
DoDowngrade(p) == Downgrade(p) /\ Had
DoPacksUpdate(p) == PacksUpdate(p) /\ Had
DoPersonalStep(p) == PersonalStep(p) /\ Had
DoAddCustom(p, i) == AddCustom(p, i) /\ Had
DoRetire(p, i) == Retire(p, i) /\ Had
DoRecord(c) == Record(c) /\ Had
DoMigrateStep(c) == MigrateStep(c) /\ Had
DoCrash(c) == Crash(c) /\ Had
DoPush(c) == Push(c) /\ Had
DoPull(c) == Pull(c) /\ Had
DoMoveToRepo(c, i) == MoveToRepo(c, i) /\ Had

Next ==
  \/ "update" \in Actions /\ \E p \in People : DoUpdate(p)
  \/ "downgrade" \in Actions /\ \E p \in People : DoDowngrade(p)
  \/ "packs" \in Actions /\ \E p \in People : DoPacksUpdate(p)
  \/ "personal" \in Actions /\ \E p \in People : DoPersonalStep(p)
  \/ "add" \in Actions /\ \E p \in People, i \in LibIds : DoAddCustom(p, i)
  \/ "retire" \in Actions /\ \E p \in People, i \in LibIds : DoRetire(p, i)
  \/ "record" \in Actions /\ \E c \in Checkouts : DoRecord(c)
  \/ "migrate" \in Actions /\ \E c \in Migrators : DoMigrateStep(c)
  \/ "crash" \in Actions /\ \E c \in Checkouts : DoCrash(c)
  \/ "push" \in Actions /\ \E c \in Checkouts : DoPush(c)
  \/ "pull" \in Actions /\ \E c \in Checkouts : DoPull(c)
  \/ "move" \in Actions /\ \E c \in Checkouts, i \in MoveIds : DoMoveToRepo(c, i)

Fair ==
  /\ "update" \in Actions => \A p \in People : WF_vars(DoUpdate(p))
  /\ "packs" \in Actions => \A p \in People : WF_vars(DoPacksUpdate(p))
  /\ "personal" \in Actions => \A p \in People : WF_vars(DoPersonalStep(p))
  /\ "record" \in Actions => \A c \in Checkouts : WF_vars(DoRecord(c))
  /\ "push" \in Actions => \A c \in Checkouts : WF_vars(DoPush(c))
  /\ "pull" \in Actions => \A c \in Checkouts : WF_vars(DoPull(c))
  /\ "migrate" \in Actions => \A c \in Migrators : WF_vars(DoMigrateStep(c))

Spec == Init /\ [][Next]_vars
FairSpec == Spec /\ Fair

----------------------------------------------------------------------------
(* Properties.                                                             *)

TypeOK ==
  /\ ver \in [People -> Versions] /\ ipk \in [People -> Versions]
  /\ db \in [People -> [LibIds -> Forms]] /\ home \in [People -> [LibIds -> Forms]]
  /\ runtime \in [People -> [LibIds -> Forms]]
  /\ mark \in [People -> BOOLEAN] /\ rec \in [People -> [RepoIds -> Forms]]
  /\ wt \in [Checkouts -> Tree] /\ sync \in [Checkouts -> Tree]
  /\ remote \in Tree /\ run \in [Checkouts -> BOOLEAN]
  /\ hadC \in [Checkouts -> SUBSET Ids]
  /\ downs \in 0..MaxDowngrades /\ crashes \in 0..MaxCrashes /\ made \subseteq LibIds

\* Every rule a person has had in a checkout is run there by their running version, or reported
\* there as refused with a reason: never silently missing.
NoRuleLost == \A c \in Checkouts : hadC[c] \subseteq RunIds(c) \cup RefusedIds(c)

\* A session never runs two copies of one rule id.
NoDoubleRule ==
  \A c \in Checkouts : \A e1, e2 \in Entries(c) :
    (e1.st = "run" /\ e2.st = "run" /\ e1.id = e2.id) => e1 = e2

\* No migration brings in an id nobody had: rules keep their ids, so settings keyed by id keep applying.
IdStable == \A c \in Checkouts : RunIds(c) \cup RefusedIds(c) \subseteq OrigIds

\* Running the repository steps again from any tree reached (after a crash, a merge, a downgrade)
\* finishes them, and running them on a finished tree writes nothing; the machine step converges
\* from every home reached.
MigrationIdempotent ==
  /\ \A c \in Checkouts : LET m == TeamMigrate(wt[c]) IN TeamMigrated(m) /\ TeamMigrate(m) = m
  /\ LET m == TeamMigrate(remote) IN TeamMigrated(m) /\ TeamMigrate(m) = m
  /\ \A p \in People : LET m == PRun(HomeState(p)) IN PDone(m) /\ PStep(m) = m

\* The goal for a team on two versions at once: a rule both versions can run, runs for everyone,
\* whatever version each is on and whatever state the migration is in.
MixedTeamRuns == \A c \in Checkouts : (hadC[c] \cap Compat) \subseteq RunIds(c)

\* `rerail update`, a downgrade, `rerail packs update`, the machine step, the update-time retirement
\* and the daemon never write a repository file.
UpdateWritesNoRepoFile ==
  [][\A p \in People : (Update(p) \/ Downgrade(p) \/ PacksUpdate(p) \/ PersonalStep(p)
                        \/ (\E i \in LibIds : Retire(p, i)) \/ (\E c \in Main : Owner[c] = p /\ Record(c)))
                       => UNCHANGED repo]_vars

\* Liveness: once everyone is on new and has pulled the migration, every rule runs everywhere.
AllRun == \A c \in Checkouts : hadC[c] \subseteq RunIds(c)
EveryRuleRunsEventually == <>[]AllRun

=============================================================================
