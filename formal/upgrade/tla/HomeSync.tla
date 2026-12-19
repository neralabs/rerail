----------------------------- MODULE HomeSync -----------------------------
(***************************************************************************
 One rule id on one home. A digest represents source, helper bytes and the
 attachment entry together; prepare-helper/config writes are abstract stages,
 not a model of their individual byte contents. The row, file and last agreed
 stamp survive a crash. A 0.2.7 daemon ignores the new lock and can edit/delete
 the row BETWEEN planning and EVERY apply stage. A file editor can do likewise.
 Recheck=TRUE requires compare-and-write of the row in one immediate SQLite
 transaction. File compare-and-replace is an ASSUMPTION, not guaranteed by an
 ordinary stat/read followed by rename; an uncooperative filesystem writer can
 violate it. Recheck=FALSE is the stale-plan negative control.
 ***************************************************************************)
EXTENDS Naturals
CONSTANTS Recheck, ExternalFileWrites
Values == {"base", "row-edit", "file-edit", "absent"}
Present(v) == IF v = "absent" THEN {} ELSE {v}
VARIABLES row, file, stamp, phase, op, pr, pf, expected,
          backup, reported, rowEdited, fileEdited, crashes, edits, acknowledged, stale
vars == <<row, file, stamp, phase, op, pr, pf, expected,
          backup, reported, rowEdited, fileEdited, crashes, edits, acknowledged, stale>>

Init ==
  /\ \/ row = "base" /\ file = "base" /\ stamp = "base"
     \/ row = "base" /\ file = "absent" /\ stamp = "absent"
     \/ row = "absent" /\ file = "base" /\ stamp = "absent"
  /\ phase = "idle" /\ op = "none"
  /\ pr = "absent" /\ pf = "absent" /\ expected = "absent"
  /\ backup = {} /\ reported = FALSE
  /\ rowEdited = FALSE /\ fileEdited = FALSE /\ crashes = 0
  /\ edits = {} /\ acknowledged = {} /\ stale = FALSE

\* External writers are enabled at every phase, including between the last
\* preparation write and the final row transaction or stamp update.
OldDaemonWrite ==
  /\ ~rowEdited
  /\ row' \in {"row-edit", "absent"}
  /\ rowEdited' = TRUE
  /\ edits' = edits \cup Present(row')
  /\ reported' = FALSE
  /\ UNCHANGED <<file, stamp, phase, op, pr, pf, expected, backup,
                  fileEdited, crashes, acknowledged, stale>>
FileEditorWrite ==
  /\ ExternalFileWrites /\ ~fileEdited
  /\ file' \in {"file-edit", "absent"}
  /\ fileEdited' = TRUE
  /\ edits' = edits \cup Present(file')
  /\ reported' = FALSE
  /\ UNCHANGED <<row, stamp, phase, op, pr, pf, expected, backup,
                  rowEdited, crashes, acknowledged, stale>>

Plan ==
  /\ phase = "idle" /\ ~reported
  /\ ~(row = file /\ file = stamp)
  /\ pr' = row /\ pf' = file /\ expected' = file
  /\ op' = CASE row = file -> "stamp"
             [] row = stamp -> "import"
             [] file = stamp -> "export"
             [] OTHER -> "conflict"
  /\ phase' = "backup"
  /\ UNCHANGED <<row, file, stamp, backup, reported,
                  rowEdited, fileEdited, crashes, edits, acknowledged, stale>>
Fresh == row = pr /\ file = expected

\* Saving both versions and reporting is terminal until another edit or an
\* explicit user resolution (not modeled); this is not silent convergence.
Abort ==
  /\ phase # "idle" /\ Recheck /\ ~Fresh
  /\ backup' = backup \cup Present(row) \cup Present(file)
  /\ reported' = TRUE /\ phase' = "idle"
  /\ UNCHANGED <<row, file, stamp, op, pr, pf, expected,
                  rowEdited, fileEdited, crashes, edits, acknowledged, stale>>

Apply ==
  /\ phase # "idle" /\ (~Recheck \/ Fresh)
  /\ CASE phase = "backup" ->
       /\ backup' = backup \cup Present(pf)
       /\ phase' = "helpers"
       /\ UNCHANGED <<row, file, stamp, expected, reported, acknowledged, stale>>
     [] phase = "helpers" ->
       /\ phase' = "payload"
       /\ UNCHANGED <<row, file, stamp, expected, backup, reported, acknowledged, stale>>
     [] phase = "payload" ->
       /\ IF op = "export" THEN
            /\ file' = pr /\ expected' = pr
            /\ stale' = (stale \/ file # expected)
            /\ UNCHANGED row
          ELSE
            /\ UNCHANGED <<row, file, expected, stale>>
       /\ phase' = "config"
       /\ UNCHANGED <<stamp, backup, reported, acknowledged>>
     [] phase = "config" ->
       /\ phase' = "stamp"
       /\ UNCHANGED <<row, file, stamp, expected, backup, reported, acknowledged, stale>>
     [] phase = "stamp" ->
       /\ IF op = "conflict" THEN
            /\ backup' = backup \cup Present(row) \cup Present(file)
            /\ reported' = TRUE /\ UNCHANGED <<stamp, acknowledged>>
          ELSE
            /\ stamp' = IF op = "import" THEN pf ELSE pr
            /\ acknowledged' = acknowledged \cup (Present(row) \cap Present(file))
            /\ reported' = FALSE /\ UNCHANGED backup
       /\ phase' = "idle"
       /\ UNCHANGED <<row, file, expected, stale>>
  /\ UNCHANGED <<op, pr, pf, rowEdited, fileEdited, crashes, edits>>

\* After importing, the expected row is the imported digest, not the plan's
\* old row. Advancing the snapshot belongs to the same transaction.
Import ==
  /\ phase = "payload" /\ op = "import" /\ (~Recheck \/ Fresh)
  /\ row' = pf /\ pr' = pf
  /\ stale' = (stale \/ row # pr)
  /\ phase' = "config"
  /\ UNCHANGED <<file, stamp, op, pf, expected, backup, reported,
                  rowEdited, fileEdited, crashes, edits, acknowledged>>

Crash ==
  /\ phase # "idle" /\ crashes < 1
  /\ phase' = "idle" /\ crashes' = crashes + 1
  /\ UNCHANGED <<row, file, stamp, op, pr, pf, expected, backup,
                  reported, rowEdited, fileEdited, edits, acknowledged, stale>>

DoApply == IF phase = "payload" /\ op = "import" THEN Import ELSE Apply
Next == Plan \/ DoApply \/ Abort \/ Crash \/ OldDaemonWrite \/ FileEditorWrite
Spec == Init /\ [][Next]_vars
FairSpec == Spec /\ WF_vars(Plan) /\ WF_vars(DoApply) /\ WF_vars(Abort)

TypeOK ==
  /\ row \in Values /\ file \in Values /\ stamp \in Values
  /\ pr \in Values /\ pf \in Values /\ expected \in Values
  /\ phase \in {"idle", "backup", "helpers", "payload", "config", "stamp"}
  /\ op \in {"none", "stamp", "import", "export", "conflict"}
  /\ backup \subseteq Values /\ edits \subseteq Values /\ acknowledged \subseteq Values
  /\ rowEdited \in BOOLEAN /\ fileEdited \in BOOLEAN /\ reported \in BOOLEAN
  /\ stale \in BOOLEAN /\ crashes \in 0..1
\* An edit is protected until it was propagated to both sides or preserved in
\* the conflict/backup record. A subsequent explicit deletion is not loss.
NoSilentOverwrite == edits \subseteq Present(row) \cup Present(file) \cup backup \cup acknowledged
NoStaleWrite == ~stale
Settled == phase = "idle" /\ ((row = file /\ file = stamp) \/ reported)
EventuallySettled == <>[]Settled
=============================================================================
