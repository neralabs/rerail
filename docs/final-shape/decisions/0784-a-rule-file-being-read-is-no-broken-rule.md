# 0784. A rule file the daemon is still reading is no broken rule, and `rules add` leaves the daemon its reading

Status: built. Builds on 0724 (a pack's `.rerail` rules are described at once and their readings kept) and the
daemon's reads of rule files off its thread (`rr-rule-reads.ts`).

## Intro

The daemon reads `.rerail` rule files in a child process, never on its thread: a file it has no reading of yet is
answered as being read (`READING_IN_BACKGROUND`) while a child reads it, 0.4 s to 2.2 s on an idle Mac and longer on a
loaded one. That answer was an engine refusal like any other. A rule created by you was quarantined with no code, the
checkout catalog passed it on, and the enforcer's `#reportQuarantined` recorded a `failed` audit at once ("policy rule
… is skipped: Rerail is still reading this rule file"), before the wait that would have loaded it. A pack with such a
file was "left out" in `daemon.log`, a worktree's `.rerail/rules` file was shown on the dashboard as left out ("fix the
file"), `GET /api/library-rules` listed the rule as quarantined and `GET /api/repository/rules` as `missing`.

The window opened at every `rerail rules add`: the command reads the rule in its own process (`readCreatedRerailRule`)
and kept that reading only in its memory, so the daemon had none for the new file under `created-rules/`. A person
who added five rules saw the checks of that second fail; the release journeys saw the rule `missing` for up to 2.2 s
(#1440). Each daemon start opened it again for every created rule.

## Decision

1. **Being read is typed at its source.** `describeRuleFiles` answers such a file with a row carrying `beingRead:
   true` (`isBeingRead`), not a refusal; a flag, not the text, says so.
2. **Inactive, with a code, wherever it is read.** `createdRerailRuleOf` gives `beingRead`; the library quarantines
   such a row with the inactive code `being-read` (`BEING_READ_CODE`, in `INACTIVE_CODE_RULE_CODES`), which no check
   counts as a failure, as `language-not-supported` and `reads-left-out-token` are not. The repository's rules list
   it as unavailable for `being-read`, not `missing`, so the checkout catalog does not pass it on. A pack with such a
   file is skipped as `beingRead` (`RulePackBeingReadError`), a worktree's file too; `daemon.log` says `rule pack still
   being read`, and the dashboard's left-out notice leaves the file out.
3. **`rules add` leaves the daemon its reading.** The engine's reading of a rule created by you is kept beside its
   folder, `<folder>.readings.json` (0600), per engine build (`engineBuild`, at most `KEPT_BUILDS`), as a pack's
   readings are kept in `pack-compile-checks.json`. Any process that reads the rule writes it (`describeCreated`), and
   a process with no reading of the rule takes it from there while the files it came from keep their bytes and its
   path is the rule's. So the daemon runs a rule as soon as `rules add` returns, and a daemon started again reads no
   created rule again. The folder is named by its content, so no file the rule includes can be at that path.
4. **What is left.** A daemon of another engine build than the command's, and a worktree's new `.rerail/rules` file,
   still wait for their own read; the rule is then listed as being read and runs from the next event after the read.

Rejected: matching `READING_IN_BACKGROUND` in `#reportQuarantined` (text, and it would leave the listings wrong);
having `rules add` wait for the daemon (it may not run, and a command would need a new endpoint and a wait loop for
what the reading it already made settles); keeping the readings in `pack-compile-checks.json` (that file keeps only
what one catalog read used, so every pack read would drop them).

## Checked

- `test/api/quarantined-rule-surfacing.test.ts` "fails no check and is listed as being read, not as broken or missing,
  then runs once read": the daemon's modules afresh with background reads, the rule's child held by a preload until
  released; the catalog quarantines nothing, the enforcer records no failed audit, `GET /api/library-rules` lists it
  with code `being-read` and `GET /api/repository/rules` as `being-read`; once released and read, the next refresh
  places the rule.
- `test/cli/rule-drafts/rule-draft-rerail.test.ts` "is the daemon's once it returns": after `rules add`, a fresh
  daemon's checkout catalog places the rule at its first read.
- `test/engine/catalog/rerail-rules/created-rerail-rules.test.ts` "keeps the engine's reading beside its folder": the
  reading file is 0600, a fresh daemon reads the rule from it, and without it the rule is being read until its read
  lands, which writes the file again.
- `rerail-pack-rules.test.ts`, `worktree-pack.test.ts`, `ui-packs.test.ts`, `rr-rule-reads*.test.ts`: a pack, a
  worktree file and the dashboard notice for a being-read row; the row's flag.
