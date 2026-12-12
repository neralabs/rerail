# 0796. Rerail turns an over-budget `.rerail` rule off until the person acts, and says so everywhere

Status: built (2026-12-11). Supersedes decision 0781 §3, and revises 0781 §5 (where the stop is shown, and what each
surface says). Builds on 0727 (a checkout's `.rerail` rules check each edit in a resident session), 0790 (the
repository's checkouts share one session) and 0795 (rules whose findings for a file depend on that file alone run on
the edited files, outside the shared session).

## Intro

0781 §3 kept a rule set whose run passed its deadline or memory from running again: in that checkout until the rules
changed or the daemon started again and, for a first run, in every checkout of the repository for the daemon's life.
On a TypeScript repository with the complexity pack, one first run past its 600 s deadline kept eight rules from every
worktree for the rest of the day, while the dashboard listed them as on. Nothing told the person, the agent did not
know, and a daemon restart brought the rules back only to stop again at the same first run, holding the pool's one
turn for another ten minutes.

Turning such a set off is right: running it again costs every checkout of the repository the same ten minutes for the
same end. What was wrong is that nobody could see it, and that a restart undid it. So Rerail turns the set off, keeps
it off, and says so on every surface the person and the agent read, with what brings it back.

## Decision

1. **A run past a budget turns its rule set off for the repository, until the person acts** (`rr-over-budget.ts`). A
   run of a set that passes its deadline or memory, whether a first run or a check, stops the set for the repository
   (its common Git folder): no checkout of it runs the set again. The stop is kept in the Rerail home
   (`rr-budget-stops.json`), so a restarted daemon does not make the same run again. It ends only where:
   - the budget the run passed is set higher (`RERAIL_RR_DEADLINE_MS`, `RERAIL_RR_MEMORY_MB`) than when the stop was
     made, or an override that set it lower is taken away, read once the daemon restarts with the new value;
   - a rule file of the set changes (a pack update or an edit), or its options, or a rule is turned off or on: that is
     another set, which runs. A set is its rules, each as it is (`ruleFingerprint`): the SHA-256 of each file it was
     read from as the catalog read it, which a run checks before reading them, and its option values. A worktree whose
     own copy of a rule differs runs it too, and leaves the other checkouts' stop alone;
   - the person chooses Try again in the dashboard (`repository_rules_try_again`, people only), for the set holding a
     rule, all its rules, or for every set of the repository Rerail turned off.
   No time ends it. A rule a cold run of any set completed with, or that a later stop names, is taken out of a stop,
   on disk, where the run held it as the stop does (each of its files' bytes and values), and a stop none of whose
   rules is left ends (`clearStop`, `rememberStop`).
2. **Each check of the set is recorded as not checked**, a `budget-exceeded` coverage gap of each rule, as 0781 §5
   records it, saying that Rerail turned the rules off in every checkout of the repository, when, which checkout's run
   passed which budget, that they stay on in the person's settings, and what brings them back (`budgetStopMessage`).
   No run after edits is made for the set: it would read the checkout cold too.
3. **On means running** (`repository_rules_get`). A `.rerail` rule of a stopped set has `inactive` with code
   `budget-stop`: a reason saying when Rerail turned it off, which run passed which budget, in which checkouts checks
   were skipped since and what brings it back, and the same facts as fields (`since`, `checkouts`, `passedIn`, and
   `budget`: which budget the run passed and what it was then). It is not counted
   among the rules that are on, in the rules list or the repository list (`repositoryRuleCounts`). The answer's entity
   tag carries `budgetStopsVersion`, since the stops are not in the database. The rule's own setting is untouched.
   A rule reads as turned off only where a stop holds it as it is now: an edited rule, or one with other values,
   runs at its next check, so it reads as running at once, though the stop of its old version stays for any checkout
   that still holds that version. A checkout's answer, and a session's status line, read the rule as that checkout
   holds it: its own `.rerail/rules` copy and its own values. The repository's answer, and its count of rules that
   are on, read it as the repository's rules hold it or as a checkout the stop names still does, so a worktree's own
   copy turned off there reads as turned off for the repository too; that answer's entity tag reads those checkouts'
   rules as well (`stoppedCheckoutsDigest`).
4. **The dashboard says so where the person looks.** The Overview opens with a banner naming the rules Rerail turned
   off, each opening its panel, with Try again for all of them; the rules list badges each `Turned off by Rerail`; its
   panel heads `Turned off by Rerail: over budget.` with Try again. The dashboard words the stop itself from those
   fields, in two short sentences (`budgetStopWords`): which checkout's run passed which budget and when, that it stays
   on in the person's settings but no checkout runs it, and the setting to raise or Try again after narrowing it. The
   API's `reason` is written for a coding agent and the command line, which read it whole. The fix sentence names the
   setting's value to beat in its own unit, since the limit is shown rounded. The badge's hover says the same two
   sentences.
5. **The status line says `N rules turned off by Rerail: over budget`**, linked to the dashboard, counting the
   session's repository's rules that are on and that a stop names (`turnedOffRuleCount`), and `N rules` no longer
   counts them. A rule the person turns off, or a pack taken out, is not counted. The latest audit's own item, `N
   rules over budget in this checkout`, stays: it also counts rules killed in that audit and rules whose turn never
   came.
6. **The agent is told, once per stop** (`budgetStopNote`, `RuleSteerDelivery.requestNote`). After a check of a
   session's own edits that the stop kept from running, the session's agent gets a note naming the rules, that Rerail
   turned them off and why, and asking it to tell the person, who decides. The note names no rule as a steer does (no
   finding), rides the agent's next answer, and is said again only for a new stop.
7. **The person decides what brings the rules back.** Every surface names the same choices: raise the budget and
   restart the daemon, or narrow the rules to fewer folders and choose Try again, or turn them off.
8. **`daemon.log` says so once per stop**, with the checkout and the figures, and once when a run of a stopped set
   completes.

Rejected: trying the set again on a timer (each try holds the pool's one turn for the whole budget, in a repository
where the set has already shown it does not fit); keeping stops in memory only (a restart ran the same slow first run
again, the behaviour this replaces); stopping a set only in the checkout whose check passed a budget, as 0781 §3 did
for a check (another checkout's cold run of the same set reads more, under a longer deadline).

## Checked

- `rr-over-budget.test.ts`: a stop holds until a run completes, keeping when it began; it is kept across a restart in
  the Rerail home; it ends where a low override is taken away, for a first run and a check, and where its budget is
  set higher, not where it is lowered or the other budget raised; a changed rule file or other values is another set,
  while the stop keeps the rule as it was; Try again ends
  the stops of the rule named or all of the repository's; in a Git repository a stop holds in a worktree, a run
  completing in either ends it for both, and a worktree whose own copy of a rule differs runs it and leaves the stop;
  a completed run takes its rules out of other stops, which stays so after a restart; a later stop takes over its
  rules; the version changes with each change a reader shows; the stops file that cannot be read or written says so
  in the daemon's log; a checkout path reused by a worktree of another repository is read as that repository's.
- `rr-checkout-session.test.ts`: a first run past its memory stops the set, its checks unrun with the new message; a
  day later a check still runs nothing, and after Try again the next check reads the checkout cold and runs as before;
  a worktree skips the set, the log told once; a check past its memory in one checkout stops the set in the other too.
- `rr-edit-checks.test.ts`: a check killed at its deadline records a gap, the next one the stop's message; after Try
  again a check starts a new child, reports its findings, and the next check runs at once.
- `rr-checkout-runs.test.ts`: the agent is told once per stop, after a check of its session's own edits, again at a
  new stop, and not for a change no session made.
- `runtime.test.ts`: the note is handed to the session's agent with its next answer, naming no rule, once.
- `api-rule-settings.test.ts`: a `.rerail` rule of a stopped set reads as on, `inactive` `budget-stop` with its
  reason, since and checkouts, under a new entity tag; the repository's count of rules that are on drops by one; a
  session's status line answer counts it apart, and no longer once the person turns it off; Try again is refused to a coding agent and, from a person, runs it
  again; a stop made through a link to the checkout is still the repository's; once the rule is edited, it reads as
  running and counts as on, and the status line counts it no longer; a worktree's own differing copy turned off
  there reads as turned off in that worktree, its session's status line and the repository, not in the main
  checkout or its session, and reads as running everywhere once that copy is edited, the repository view's tag
  reading that worktree's rules.
- `ui-rule-not-running.test.ts`: the dashboard reads such a rule as not running, turned off by Rerail, with the API's
  reason, and does not count it as on; its row's badge and its Enforcement tag, in every rule table, say "Turned off
  by Rerail" with the dashboard's two sentences on hover.
- `ui-rule-not-running.test.ts`, rendered: the rule's panel heads `Turned off by Rerail: over budget.` with the
  dashboard's two sentences, not the API's reason, and Try again for that rule, also after another rule of the same
  stop; the Overview's banner names each rule, each opening its panel, with Try again for all; the rules list badges
  each row, the same sentences on hover; a memory stop is worded for memory, and a stop without its facts reads the
  API's reason.
- `api-agent-scope.test.ts`: Try again is refused to a coding agent naming another repository.
- `setup-cli.test.ts`: `--delete-data` deletes the stops file.
- `session-presentation.test.ts`: the status line's item and its link.
