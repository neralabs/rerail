------------------------- MODULE ReaderCapability -------------------------
(***************************************************************************
 Refines only the personal projection/reader seam of UpgradeTeam.NewLib.
 One migrated home, zero or one rule, three reader kinds; no upgrade protocol
 is duplicated here. A2 is preserved legacy text, A3 a validated mechanical
 projection with the same meaning A, B3 an authored/new canonical rule with
 meaning B. An intermediate reader may fail to read A2 even though 0.2.7 can.
 Marker truth, reader behavior and validated A2/A3 equivalence are assumptions;
 no compiler, TypeScript, lock, filesystem or power-loss proof is claimed.
 ***************************************************************************)
EXTENDS Naturals
CONSTANTS GuardPolicy, HomesToCheck
Readers == {"legacy027", "unaware03", "homeFilesV1"}
Homes == {"empty", "mechanical", "authored", "newFile"}

Raw(h) == IF h \in {"mechanical", "authored"} THEN "A2" ELSE "absent"
Canonical(h) == CASE h = "empty" -> "absent"
                 [] h = "mechanical" -> "A3"
                 [] OTHER -> "B3"
Meaning(text) == CASE text = "absent" -> "none"
                  [] text \in {"A2", "A3"} -> "A"
                  [] text = "B3" -> "B"
Expected(h) == Meaning(Canonical(h))

\* The old version threshold exempts unaware03 despite its missing capability.
Permit(h, r) ==
  IF GuardPolicy = "denyAll" THEN FALSE
  ELSE h = "empty"
       \/ r = "homeFilesV1"
       \/ (r = "legacy027" /\ h = "mechanical")
       \/ (GuardPolicy = "versionOnly" /\ r = "unaware03")

\* Both unreadable and coincidentally readable raw legacy text are explored.
\* Even the latter does not make unaware03 a canonical-files reader.
Read(h, r, raw03Loads) ==
  CASE r = "homeFilesV1" -> Meaning(Canonical(h))
    [] r = "legacy027" -> Meaning(Raw(h))
    [] r = "unaware03" -> IF Raw(h) = "absent" THEN "none"
                           ELSE IF raw03Loads THEN Meaning(Raw(h)) ELSE "unreadable"

\* Positive obligations are specified independently of the guard switch:
\* refusing everything must fail, not vacuously establish guarded safety.
Supported == ({"empty"} \X Readers)
             \cup {<<"mechanical", "legacy027">>, <<"mechanical", "homeFilesV1">>,
                   <<"authored", "homeFilesV1">>, <<"newFile", "homeFilesV1">>}

VARIABLES home, reader, raw03Loads, phase, observed
vars == <<home, reader, raw03Loads, phase, observed>>
Init ==
  /\ home \in HomesToCheck
  /\ reader \in Readers
  /\ raw03Loads \in IF home \in {"mechanical", "authored"} THEN BOOLEAN ELSE {FALSE}
  /\ phase = "ready"
  /\ observed = "notRun"

SelectReader ==
  /\ phase = "ready"
  /\ phase' = IF Permit(home, reader) THEN "accepted" ELSE "refused"
  /\ UNCHANGED <<home, reader, raw03Loads, observed>>
Session ==
  /\ phase = "accepted"
  /\ observed' = Read(home, reader, raw03Loads)
  /\ phase' = "ran"
  /\ UNCHANGED <<home, reader, raw03Loads>>
Next == SelectReader \/ Session
Spec == Init /\ [][Next]_vars
FairSpec == Spec /\ WF_vars(SelectReader) /\ WF_vars(Session)

TypeOK ==
  /\ home \in Homes /\ reader \in Readers /\ raw03Loads \in BOOLEAN
  /\ phase \in {"ready", "accepted", "refused", "ran"}
  /\ observed \in {"notRun", "none", "A", "B", "unreadable"}
MeaningPreserved == phase = "ran" => observed = Expected(home)
SupportedCaseNotRefused == <<home, reader>> \in Supported => phase # "refused"
UnawareCanonicalNotAdmitted ==
  (reader = "unaware03" /\ home # "empty") => phase \notin {"accepted", "ran"}
LegacyAuthoredNotAdmitted ==
  (reader = "legacy027" /\ home \in {"authored", "newFile"}) => phase \notin {"accepted", "ran"}
Completion == <>(phase \in {"refused", "ran"})
SupportedCaseRuns == <<home, reader>> \in Supported => <>(phase = "ran")
=============================================================================
