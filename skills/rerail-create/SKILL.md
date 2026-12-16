---
name: rerail-create
description: Suggest, write, test and tune Rerail rules for the repository you are in. Suggests rules from this repo's own sessions (the person's corrections, risky commands, which rules already steer) and its written standards, drafts each rule as a code rule or a command rule, tests it against cases and the whole repo, and reads it back. Suggest lists the rules that pass their tests and asks before writing them into .rerail/rules/; a rule the person asked for is added after its read-back. Every rule it adds runs as it is set at once. Also writes architecture rules (where code belongs, which way dependencies run) from the repo's design docs and maintainers' review comments, proved against the repo's history. Changes where a rule applies, shipped rules included. Use for /rerail-create, "suggest rules", "what rules should we have", "make a rule that…", "architecture rules", "layering rules", "this rule is wrong", "update the rule … I want it to apply to", or "exclude tests from this rule".
---

# Create a Rerail rule

A Rerail rule checks the coding agent's work while it works, and tells the agent ("steers" it) when the work breaks the rule. A
good rule catches what a reviewer of this repo would catch, and is right every time it fires. One that steers the agent to break
working code is worse than no rule.

You do three things here. You suggest rules from evidence, you write and test one, and you tune a rule that misfires.
A rule you add runs as it is set at once: one set to Steer tells every coding agent at work in this repo, you included,
when its work breaks the rule; one set to Log records what it would catch and tells no one. Rerail asks no one first,
so Suggest lists the passing rules and asks before writing them into `.rerail/rules/`, and Write adds a rule only after
the person says yes.

An edit changes the rule in place, at once. An edit of a By Rerail rule is saved as the person's copy (`<id>-copy`),
which turns the original off where the copy is added. A rule's page in the dashboard changes its mode or turns it off,
and removes a rule kept on this computer; a rule in the repo is removed by deleting its file. `rules add` prints the
page's link while the Rerail daemon runs. A dashboard link you pass on
shows the dashboard only in a browser connected to Rerail since the daemon last started: say so with it, and that for another browser the
person runs `rerail manage` in a terminal.

## Before you start

- **The launcher.** Use the one your `/rerail-create` command named. Without one, use `~/.rerail/bin/rerail` if it exists, else
  `rerail`. Below it is written `rerail`. Paste it in full each time; it may start with an environment assignment, which does not
  survive being put in a shell variable.
- **Drafts live outside the repo**, in a temporary directory: a code rule is `<tmp>/<short-kebab-name>.rerail`, the rule
  and its tests in one file. Never write rule files, instruction files (CLAUDE.md, AGENTS.md, Cursor rules) or tests into
  the repository. The only rule files you write in the repo are rules written into its `.rerail/rules/` once the person
  says yes — those [Suggest](#suggest) found and tested (step 5), and a rule the person asked for ([Write](#write),
  step 7).
- **References.** Read each one when you reach the step that names it, not before:

| File | Read it when |
|---|---|
| [references/suggesting-rules.md](references/suggesting-rules.md) | you suggest rules: evidence, the value model, the shortlist |
| [references/code-rules.md](references/code-rules.md) | you draft a rule over the code in files |
| [references/conversation-rules.md](references/conversation-rules.md) | you draft a rule over a command the agent runs (internal testing) |
| [references/architecture-rules.md](references/architecture-rules.md) | the rule is about where code belongs or which way dependencies run, or the person asks for architecture rules |
| [references/rule-quality.md](references/rule-quality.md) | you check a draft before showing it, and when you tune a rule |

## Which path

- **The person said what the rule should check:** go to [Write](#write).
- **No words, or "suggest", "what rules should we have":** go to [Suggest](#suggest). It writes and tests each candidate, lists
  those that pass, and writes them into `.rerail/rules/` in the mode each draft sets once the person says yes.
- **"Architecture rules", layering, or where code belongs:** read
  [references/architecture-rules.md](references/architecture-rules.md), then go to [Suggest](#suggest) or [Write](#write) as
  above. It adds evidence to gather in Suggest and a history check in Write.
- **A rule misfires, or should check something more or different** ("this rule is wrong", "stop telling me X", "a test
  beside the module counts too", a `◆ Rerail` message the person disputes): go to [Tune](#tune). A change the person
  asks for is its misfire: the code the rule now gets wrong.
- **Only where a rule applies changes** ("exclude tests from this rule", the dashboard's "Using Rerail, update the rule …
  I want it to apply to: …"): go to [Scope](#scope). This holds for a rule that ships with Rerail too.

## Suggest

Read [references/suggesting-rules.md](references/suggesting-rules.md) first, and the
[Harmful steering](references/rule-quality.md#harmful-steering) section of rule-quality.md, which the scoring needs.

1. **Gather the evidence. Do these at the same time:**
   - `rerail rules evidence --json`. This returns the person's corrections in this repo's sessions with what the agent had just
     done, risky commands the agent ran, how often each rule steered, and the files where the repo writes down its standards.
     It covers every coding agent and every worktree of the repo, for the last 30 days. Add `--days 90` if that is thin.
     `repository.known: false` means Rerail has recorded no session here yet; suggest from the standards and the code, and
     mention that `/rerail-start` lets Rerail gather evidence for next time.
   - Read the standards files it lists, and take every statement that can be checked mechanically.
   - Look at the code for conventions it already keeps. Count both forms with a search: for example, 140 files call `logger`
     and 3 call `console.log`.
   - Check existing files in `.rerail/rules/` (if the folder exists) and run `rerail rules export --output <tmp>/rules.json`,
     to see existing rules in the repo and on this computer and avoid duplicating them or colliding with an existing id.
   - For architecture rules, also read the design docs and the maintainers' review comments that
     [Where the intent is written](references/architecture-rules.md#find-the-intent) lists.
2. **Turn the evidence into candidates.** Write one checkable sentence each, in the person's own words. Never turn a "should" into
   a "must". Score each candidate with the value model and drop the ones it says to skip.
3. **Pick the shortlist:** at most five, best first. If nothing is worth a rule, say so in one line, ask what the person finds
   themselves correcting, and add nothing.
4. **Write and test each one**, as [Write](#write) steps 1 to 5, without the read-back: pin down what it means, choose the kind,
   write the cases, test, get it reviewed. Only code rules: leave out a candidate that would be a conversation rule, and name
   it under Left out. A candidate that fails a gate, or does not pass after about five rounds, is left out too. Write
   step 4's question about a convention being adopted is Write's alone: a candidate most of the repo breaks is no
   convention it keeps, so leave it out.
5. **Confirm, then write the ones that pass into `.rerail/rules/`, in the mode each draft sets.**
   - First leave out a candidate that does the same as an existing rule in `.rerail/rules/` or `rules export`, and say so
     under Left out.
   - Give each a new id (and file name) if its id or file name is taken — by a file in `.rerail/rules/`, a rule in `rules
     export`, or a By Rerail rule (`rerail rules show <id>` prints one) — so you never overwrite an existing rule or
     collide with its id.
   - A candidate with a row you are unsure of gets `.mode log` in its draft.
   - Before writing any file into the repository, list the passing rules (title, planned `.rerail/rules/<file name>`, and
     mode) and ask once: `Add these <N> rules to .rerail/rules/?` (the person can say yes, pick a subset, ask to change
     one, or cancel).
   - Once the person says yes, write each confirmed rule into `.rerail/rules/` following [Write](#write) step 7 (which
     covers both `.rerail` and JSON rules, `rerail packs list` verification, and `git check-ignore`); if `rerail packs
     list` names a file under `left out:`, fix it or delete it and name it under Left out. Each loaded rule runs as it
     is set from the next edit here: a Steer rule tells the coding agent as it works, and a Log rule records what it
     would catch and tells no one.
6. **List them, in exactly this form.** One block per rule added, in the order added:

   ```text
   I added <N> rules to <repo> in .rerail/rules/. Each runs as it is set from the next edit here.

     1. <the title, as the dashboard will list it>
        File             .rerail/rules/<file name>
        From             <the evidence, e.g. "you corrected this 3 times">
        Where it runs    When I edit a file under <folder>
        Tells the agent  "<its message, quoted exactly>"
        Mode             Steer: I'm told in the session and fix it | Log: Rerail keeps a record. I'm not told.
        Tested           Would have caught <N> places in this repo (<path:line>, …)

     2. …

   Left out: <candidate>: <why, in one line>

   Commit the files in .rerail/rules/ on this branch, like any other change, to share them with everyone using Rerail in
   this repo (if you are working in a linked worktree, uncommitted rules stay in this worktree until merged into a main
   checkout). To change a rule, edit its file; to remove one, delete its file. You can also change a rule's mode or turn
   it off on its page in the dashboard (Custom rules; `rerail manage` opens it). Want one changed, or to see one's rule
   file? Say which.
   ```

   - Each block opens with the rule's `.description` word for word, so the person finds it by that name in Custom
     rules. The rows follow Write step 6's card: name the excludes that matter in Where it runs, and the folders in Tested
     where `repository.folders` is not `[""]`. A row you are unsure of reads `Not sure`, and that rule's Mode is Log.
   - **Tells the agent** is every message the rule can steer with, quoted exactly: a rule set to Steer sends it to the
     coding agent from now on. Put `Reviewed: by me only` above the list when no fresh subagent reviewed the drafts.
   - Leave out the Left out line when nothing was left out. Pass on any `Not running:` line `rerail packs list` printed.
     Commit nothing yourself unless the person asks.
7. **Answer what the person says.** To see a rule, print its file. To change one, change it as [Tune](#tune) does (raise
   its revision, test again), write it over its file in `.rerail/rules/`, and show its block alone. A rule in
   `.rerail/rules/` is changed by editing its file and removed by deleting its file; its mode and on/off can still be
   toggled from its page in the dashboard.
8. **Offer to show one working**, as Write step 8, for a rule added in Steer.

## Write

1. **Pin down what it means.** Restate the rule to yourself as one sentence: what is forbidden, where, and what to do instead. If
   the person's words can be read two ways, ask one question. If it cannot be checked mechanically ("write clean code", "good
   names"), say "I can't check this reliably", offer a narrower version that can be checked, and add nothing. Check
   existing files in `.rerail/rules/` and `rerail rules export --output <tmp>/rules.json` for a rule that already does
   this; offer to change that one instead.
   - **A convention being adopted.** Wanting a rule before the code follows it ("use Pydantic instead of dataclasses" in
     a repo of dataclasses) is a normal reason for one: never ask the person to argue for it. Words like "from now on" or
     "we're moving to" say it is being adopted. Otherwise step 4's repo pass shows whether the code mostly does the
     opposite, and you ask there, once.
   - **What following it needs.** Look for what the repo lacks to follow the rule, such as a dependency (`pydantic` not
     in `pyproject.toml`). Name it instead of treating it as a reason against the rule (step 2 says where).
2. **Choose the kind.** A code rule checks files, and is written in `.rerail`; read
   [references/code-rules.md](references/code-rules.md). Write it in JSON only for what `.rerail` cannot do yet
   ([When to write JSON](references/code-rules.md#when-to-write-json)), and say why in the read-back. A conversation rule
   checks a command the agent runs, and is JSON; read [references/conversation-rules.md](references/conversation-rules.md). Conversation
   rules are experimental and off unless `RERAIL_EXPERIMENTAL_CONVERSATION_RULES=1` is set; Rerail's latest release ships
   code rules only. Write one only when the person asks for a rule over a command, and only while `rerail rules test`
   accepts the draft: when it answers that conversation rules are experimental and off, tell the person in one line and
   offer a code rule if one would do.
   - Give it the id `local:<short-kebab-name>` and revision 1 (`.policy "local:<short-kebab-name>" revision 1`), followed
     by `.engine "0.3.0"`, and write it in 0.3.0's language: never copy a construct from an older rule that
     [Rules written before 0.3.0](references/code-rules.md#rules-written-before-030) lists as removed. Check
     the id is free: not in `.rerail/rules/`, not in `rules export`, and `rerail rules show <id>` finds no rule.
   - Write its `.description` in the person's own words, as they wrote or said it, cut down to the rule itself: the
     dashboard lists the rule by it, and `rules add` refuses a rule without one. With no words of theirs (a rule from
     evidence), write the sentence they would put in a list of house rules.
     [Writing the description](references/code-rules.md#writing-the-description) says how. A JSON rule carries the same
     words as its `title`.
   - Set its mode (`.mode`). Use `steer` when you are sure of the rule. Use `log` when the repo pass or the meaning leaves
     doubt. Never use `block`.
   - Give it the tags that fit, one to three, from Rerail's fixed list only: `accessibility`, `architecture`, `async`,
     `authentication`, `authorization`, `caching`, `collections`, `comparisons`, `compatibility`, `complexity`,
     `component-state`, `concurrency`, `control-flow`, `cryptography`, `database-queries`, `datetime`, `dead-code`,
     `debug-code`, `dependencies`, `deprecation`, `documentation`, `encapsulation`, `error-handling`, `filesystem`,
     `formatting`, `http`, `idioms`, `imports`, `injection`, `logging`, `mutability`, `naming`, `null-handling`,
     `numbers`, `processes`, `rendering`, `resource-management`, `scope`, `secrets`, `serialization`, `side-effects`,
     `strings`, `suppressions`, `templates`, `testing`, `transactions`, `types`, `validation`.
     Write them as `.tags "logging", "error-handling"` (a JSON rule: `"tags": [...]`). `rerail rules test` refuses any
     other word, and Rerail leaves out a rule in `.rerail/rules/` that names one; where none fits, give none.
   - **For a convention being adopted,** set it to Log, and say why in one line above the card: set to Steer over the
     existing code, it tells an agent that changes a line holding the old form to rewrite it, which can turn a small
     edit into a migration, and Log shows where it would fire before anyone is told. Where new code goes in folders of
     its own, offer Steer with a scope that leaves the existing code's folders out instead.
     That reason holds for the default audit scope, `ai-output`, which reports only the lines an edit adds or changes.
     `rerail settings --session "$RERAIL_SESSION_ID" --json` gives this checkout's `settings.scope`: under
     `touched-files`, a Steer rule tells an agent about every old-form place in any file it edits, so offer Steer only
     with a scope that leaves the existing code out.
   - **When following it needs something the repo lacks** (step 1), write the message so it is true before and after
     that lands: "Use a Pydantic model. If `pydantic` is not a dependency yet, add it to `pyproject.toml`." Put one line
     above the card: `Needs: pydantic is not in pyproject.toml; I'll need to add it the first time this steers.`
3. **Write the tests before the rule.** A code rule's cases are its `.test` blocks
   ([Tests](references/code-rules.md#tests)); a JSON rule's are its `cases`. You need at least two places the rule must
   report and at least two it must let through.
   - Include a near miss: code or a command that looks like a violation but is not.
   - Take them from this repo's own code where you can, and match its import style and aliases.
   - When the rule came from evidence, the code or command the person corrected must be one it reports.
   - Mark every test `exactly`, so a test of what it reports also shows what it lets through.
   - A file outside the scope is fine as a passing fixture, and shows the scope works, but it is not the near miss.
   - A rule over more than one file proves itself in one test that holds both a file with its pair and one without
     ([Rules across files](references/code-rules.md#rules-across-files)).
4. **Test, and fix the draft until it passes:**

   ```sh
   rerail rules test <tmp>/<name>.rerail --json
   ```

   It runs the file's tests, then the rule over the repository (a JSON draft: its cases, then the same repo pass). Then
   apply the gates in [references/rule-quality.md](references/rule-quality.md#gates):
   - Every test in `tests` passes, and the tests you wrote are among them: a test in `testsNotRun` did not run and proves
     nothing (a JSON draft: every one of `cases` comes out right; one marked not checked, `notChecked`, is not right).
   - Read every match in `repository.matches`, and decide whether each is a real violation. A match with no `line` is the
     file's path. A rule across files reports one side: check the other side is there for each match.
   - `repository.folders` are the folders the repo pass covered: where `rules add` would have the rule run (`""` is the
     whole repo). A match outside them is not counted, since the added rule would not catch it.
   - `refusal`, when the report has one, is why `rules add` would refuse the draft as it is. Fix the draft and test it
     again before the card. `repository.notNarrowed`, when there, means the count may not be what the rule would catch:
     say so on the card.
   - **`valid: null`** (with `ok: false`): the draft was not checked, so it is neither invalid nor passing. `error` says
     why: the engine is unavailable, a feature the draft needs is experimental and off, or the compiler stops at a language
     or feature it does not support yet (`inactive` then gives the code and reason, and `error` is absent). Do not change the draft for
     it, and never set an experimental variable yourself. Tell the person the reason in one line; a draft that was never
     checked does not reach the card. An engine that stays unavailable is for `/rerail-bug-report`.
   - An `error` that names a relation, a column type or a directive 0.3.0 removed: change it as
     [Rules written before 0.3.0](references/code-rules.md#rules-written-before-030) says. Where `rerail packs list`
     lists the `rerail` pack, a steer from one of its `rr-*` rules about a rule file is the same check: fix what it names
     and test again.
   - **`repository.notCompleted`**: the run stopped past its deadline or memory budget, or failed, and says why. It lists
     no match and is never a pass. Past a budget, the rule costs too much: make it cheaper
     ([Cost](references/rule-quality.md#cost)) and test again.
   - `repository.unchecked` is what the rule could not check: per file for a JSON draft (`unchecked.files`), for the
     whole rule for a `.rerail` one (`unchecked.unattributed`). `repository.leftOut` counts files and folders the repo pass did not read: hidden, secret-named, or ignored
     by Git. Its matches say nothing about those. `repository.binary` counts files in scope it skipped as binary.
   - Matches in more than about 25 files mean the code mostly does the opposite
     ([Repo agreement](references/rule-quality.md#gates)). Unless the person already said they are adopting this
     convention (step 1), show 2 or 3 of them and ask once: `Most of this repo does the opposite today (<N> places, such
     as <path:line>). Is this a convention you're adopting?` Yes: the matches are code that has not changed yet, not a
     reason against the rule; set its mode or scope now, as step 2 says for a convention being adopted, and go on. No: the repo's convention says
     otherwise, so narrow the rule or drop it.
   - The message passes the harmful-steering check.
   - An architecture rule passes [Proving it against history](references/architecture-rules.md#check-it-against-history):
     it reports the first draft the maintainers sent back, and nothing in the merge or in recent merged work.

   After about five rounds without passing, stop and tell the person what does not work.
5. **Get it reviewed.** If you can start a fresh subagent, give it the draft, the test report and
   [references/rule-quality.md](references/rule-quality.md), and ask it to find a way the rule misfires or misleads. Tell
   it when the person is adopting the convention, so it does not read the repo's matches as a convention the rule
   fights. Fix what it finds, then test again. If you cannot, make a separate pass yourself: go through every question under
   [Harmful steering](references/rule-quality.md#harmful-steering) against the draft, try to write one case that breaks it, and
   put `Reviewed: by me only` above the card.
6. **Read it back, in exactly this form, and ask once:**

   ```text
   Here is the rule as I understand it.

     Listed as        <the description, as the dashboard will list it>
     Tags             <its tags, comma-separated, or None>
     What it checks   <in plain words>
     Where it runs    When I edit a file under <folder> | When I run <command> | When you or I say <…>
     Where it lives   In the repo, in .rerail/rules/<file name>
     What happens     Steer: Rerail tells me as I work, and I fix it.
     How often        Every time | The first time only
     Tested           Would have caught <N> places in this repo | Would have caught <N> places under <folder>/

   Add this rule?
     1. Yes, add it
     2. Change something
     3. Show me the rule
     4. Cancel
   ```

   - **Rows.** Listed as is the rule's `.description` word for word (a JSON rule's `title`), so the person sees the name
     they will find in the dashboard. Tags are the ones you gave it; when the person asks to change them under Change
     something, offer the whole list above and take only words from it.
     Where it lives is always `In the repo, in .rerail/rules/<file name>`, named for what it checks: new rules go in the
     repo's `.rerail/rules/` folder, and the dashboard lists them in Custom rules. Where it runs names the
     excludes that matter: "When I edit a file under src/ (not src/scripts/ or tests)", "When I edit any .py file (not
     under .venv/)", and both sides of a rule across
     files: "When I edit a module in src/cli/ or its test in test/cli/". How often is "Every time" for a code
     rule; for a command rule it follows `repeat.mode` (`always`: Every time, `once`: The first time only).
   - **Tested.** Names the places: "Would have caught 2 places in this repo (src/api/refunds.ts:2, …)"; with none,
     "Matches nothing in this repo today: the code already follows it". Where `repository.folders` is not `[""]`, the
     count covers only those folders, so name them in place of "in this repo": "Would have caught 2 places under src/,
     web/ (…)". A rule across files says what is missing, as the whole row: "3 modules in src/cli have no test in
     test/cli (src/cli/deploy-cli.ts:1, …)". For a convention being adopted, the row reads "Would have caught 312
     existing places; they stay as they are until someone edits them." (under the folders, as above, where they
     narrow it): a Log rule tells no one, and with the default `ai-output` audit scope a Steer rule tells an agent only
     about lines it adds or changes (step 2). A run
     that did not complete makes the row `Not sure: its run over this repo did not complete`, and the rule Log. A command
     rule gets no repo pass, so its Tested row gives the cases: "Caught 4 of 4 cases, let 5 of 5 through". That alone is
     no reason for `Not sure`.
   - **Log rules.** The What happens row reads "Log: Rerail only records it, for you to review. I'm not told."
   - **In the repo.** Before the card, check it can run here: `rerail state` must print `started` and `rerail state
     --set-up` must print `set-up`. Otherwise put one line above the card: the rule will not run until Rerail is started
     here and the repo set up (`/rerail-start` does both; where `rerail status` says this checkout is not accepted, the
     person runs `rerail start` in a terminal of their own).
   - **Rows you are unsure of.** Mark the row `Not sure`. Below the card, show one line from this repo that the rule catches and
     one that it misses, and set the rule to Log.
   - **Architecture rules.** Put the history result above the card in one line: `Checked against history: caught the first
     draft of #123; quiet on its merge and on 15 recent merged PRs.`
   - **Conversation rules** (command or similarity). Put one line above the card: `Experimental: this kind of rule is not
     part of Rerail's latest release, and runs only while RERAIL_EXPERIMENTAL_CONVERSATION_RULES=1 is set for the daemon, or
     for Pi itself when Pi runs Rerail in process.`
   - **"Change something".** Offer Steer and Log, each with what it means; the file name under `.rerail/rules/`; the
     title; and any other row the person names.
   - **"Show me the rule".** Print the rule file (the draft's JSON for a JSON rule), then ask again.
7. **Add it, only after the person says yes.** Write the rule into the repository's `.rerail/rules/` folder:
   - Copy the rule file, tests and all, to `<checkout top level>/.rerail/rules/<short-kebab-name>.rerail` (`git rev-parse
     --show-toplevel` gives the top level). A file it includes from beside it goes in `.rerail/rules/lib/`. A JSON rule is
     the draft's `rule` object alone, without `kind` or `cases`, in `.rerail/rules/<short-kebab-name>.json`.
   - Run `rerail packs list` there. The rule must be listed under "This repository's own rules". A `left out:` line naming the
     file says why it did not load; fix the file, or delete it and tell the person. A `Not running:` line means Rerail is off
     here or the repo is not set up; pass it on as written.
   - If `git check-ignore -q .rerail/rules/<short-kebab-name>.rerail` succeeds, Git ignores the file: tell the person
     clearly that Git ignores it so it runs in this checkout only until unignored, and change nothing in Git.
   - Reply in one line, `● <what it checks> is in the repo, in .rerail/rules/<file name>, set to <Steer|Log>.` It runs as
     it is set from the next edit here. Then say that committing the file on this branch, like any other change, gives
     the rule to everyone using Rerail in the repo once it is merged. Commit nothing yourself unless the person asks.
8. **Offer to show it working (code rules only)**, for a rule set to Steer. Ask: "Want to see it fire?
   I'll write a throwaway file that breaks the rule, show you Rerail's message, then delete it."
   - On yes, write the file under the rule's scope. A `.rerail` rule runs once the checkout has had no write for 10 seconds,
     or your turn ends, and its `◆ Rerail` message reaches you at your next step after that: wait about 15 seconds without
     writing, then check. Show the message, then delete the file. This file is the one exception to not writing in the
     repository, and it must be gone before you reply.
   - If no message comes, say so. The repo may not be started; `/rerail-start` starts it, or, where `rerail status` says this
     checkout is not accepted, the person runs `rerail start` in a terminal of their own.
   - Never run a command a command rule forbids to demonstrate it.

A rule the person wrote by hand into `.rerail/rules/` can be checked as it is: `rerail rules test
.rerail/rules/<name>.rerail --json` runs its tests and the repo pass, and `rerail rules test .rerail/rules/<name>.json
--json` validates a JSON one and runs the repo pass, with no cases. To prove or tune a JSON one, build a draft with cases
around it. A `.rerail` one written before 0.3.0, which `rules test` refuses or `rerail packs list` leaves out, is
brought up to 0.3.0 as [Rules written before 0.3.0](references/code-rules.md#rules-written-before-030) says, then read
back and written over its file as [Tune](#tune) does.

## Tune

1. **Find the rule and the misfire.** A `◆ Rerail` message names the rule id and the `path:line`. Without one, ask for the code
   it fired on, or reproduce it: a probe draft with the rule and the suspect code as cases. If what the person describes does
   not reproduce, show what does fire and ask before changing anything.
2. **Find out whose rule it is.**
   - A rule in this repository's `.rerail/rules/` (`rerail packs list` lists them under "This repository's own rules", and
     `rules show` says so) is the person's, whatever its id. Copy its file to `<tmp>`, change and test the copy, and after
     the read-back write it over the file; Rerail reads it again at the next edit.
   - Any other `local:` rule, or any rule in `rerail rules export`, is the person's existing rule kept on this computer.
     `rerail rules show <id>` prints it: a rule written in `.rerail` as its file, tests included, which you save as
     `<tmp>/<name>.rerail` and change; a JSON rule as a draft. `rerail rules add` only edits existing rules kept on this
     computer or creates edited copies of By Rerail rules; new custom rules always go in `.rerail/rules/`. When tuning
     one, offer to let the person move it into `.rerail/rules/` instead of keeping it on this computer; to move an
     existing rule kept on this computer into `.rerail/rules/`, tell the person to run `rerail rules move`
     in a terminal of their own (never run it from the agent session).
   - Any other rule ships with Rerail. Its file can't change, but the person can run their own copy of it in this repo:
     `rerail rules show <id>` prints it (a rule written in `.rerail` as its file, a JSON one as a draft), and `rules add` of
     it with its id kept stores the person's copy (`<id>-copy`) where the original is, and turns the original off
     there. Save a pack's `.rerail` rule as `<tmp>/<name>.rerail` and work on that copy: the files it includes
     from beside it in the pack (`lib/<name>.rerail`) come with it. A test of the pack's that reads its files from beside
     it in the pack (`from "…"`) cannot run from your copy, whose folder does not have those files: remove it first, write the
     cases your change touches inline (`rules test` fails, and `rules add` refuses the copy, until one of its tests
     runs), and say in the read-back that the pack's own tests are left out. To read what a
     relation such as `dj_qs` means, look in the installed pack's library
     (`~/.rerail/packs/node_modules/<package>/rules/lib/`, such as `@neralabs/rerail-pack-django`) and in core's library
     ([More](references/code-rules.md#more)). If the person's change goes against what the rule's description or
     comments say it reports, say so in one line before the card. Offer that, or setting it to Log or off in
     this repo from the dashboard (`rerail manage --print` gives the link). If the person wants it changed for everyone,
     `/rerail-bug-report` reports it to the Rerail team in an issue.
3. **Fix it** with the most targeted step on the fix ladder in
   [references/rule-quality.md](references/rule-quality.md#the-fix-ladder). Add the misfire to an `exactly` test as a file it
   must let through (a `passed` case in a JSON draft), and show it was wrong before: run it against the current rule and see
   it reported. Code it should report and misses is the other way round: an `.expect` (a `caught` case) that fails
   against the current rule. Keep every earlier test, except a pack's test that reads files from beside it (step 2); a
   JSON rule's cases come from its draft file or, without it, are rebuilt from the rule's description and the repo. A change to what the rule checks may need its scope too (a rule across files reads
   both sides): change both here, not in Scope. Where what it catches changes, rewrite its description and message to
   match, and name a new description in the Changed line. Raise the revision by one for the person's own rule; keep it
   for a rule that ships with Rerail, whose copy is new. For such a copy, add a line above the card: `Saved as your copy
   <id>-copy; adding it turns <id> off here.` A JSON rule from before titles has none: add one, as Write
   step 2 says, and show it in the read-back.
4. **Test, read back and add** as in Write, steps 4 to 7, except that the rule stays where it lives:
   - A repository's own rule's file in `.rerail/rules/` is written over in place, and checked with `rerail packs list`.
   - An existing rule kept on this computer, or an edited copy of a rule that ships with Rerail (`<id>-copy`), is saved
     with `rerail rules add <tmp>/<name>.rerail` (or `<tmp>/draft.json` for a JSON rule). It runs the tests again,
     refuses the rule if one fails, and runs at once in every repository the rule is added to; pass on the dashboard link
     `rules add` printed (or say `rerail manage` opens the dashboard when the daemon is not running).
   - The `Where it lives` row says where it is now (`In the repo, in .rerail/rules/<file name>`, or `On this computer,
     for <repo>` for an existing rule kept on this computer or a copy of a By Rerail rule). In the read-back, add one
     line above the card, at most two sentences:
     `Changed: inline type imports (import { type User }) now pass; a mixed import is still caught.`

## Scope

The person changes only where a rule applies. Change its `scope` and nothing else: what it checks, its message, its
mode, its title and its id stay as they are. Write's review and quality gates are about those, so skip them; this takes a
handful of commands, not a new rule. `rules show` gives a rule that ships with Rerail the title its pack lists.

1. **Read the rule:** `rerail rules show <id>`. It prints a rule written in `.rerail` as its file, which you save as
   `<tmp>/<name>.rerail`, and a JSON rule as a draft, as it runs in this repo, which you save as `<tmp>/draft.json`. A line
   on stderr says what saving does. Go on after the first three lines below, start again with
   the rule they name after the next two, and after the rest say what the line says, and stop:
   - "is yours, added to <repo>": saving changes the person's rule where it is. If the line says it is also added to
     other repositories, saving changes it there too: the card's Saved as row names them.
   - "ships with Rerail": saved as the person's copy, added where it is; saving the copy turns the original off there.
   - "is this repository's own rule": change the file it names, as Tune does for such a rule.
   - "already has your copy … Change that one": run `rules show` on the copy's id and start again with that one.
   - "is your copy of <original> for another repository": run `rules show <original>` and start again with that one.
   - "is not added to <repo>": the rule does not run here, so there is no scope to change here.
   - "is off in <repo>": a copy would run where the person has the rule off. Ask whether they want it on first.

   A rule with no scope (one about commands, not files) has no paths to change: say so, and stop. A second line, "has no
   title", means a rule of the person's from before titles: `rules add` refuses it without one, so add a `title` as Write
   step 2 says, and show it in the card's diff as `title  + "<title>"`.
2. **Change only the scope:** the `.scope include` and `.scope exclude` lines of a `.rerail` rule, or `rule.scope` of a
   JSON one. Turn the person's words into include and exclude globs (an exclude wins; `**/` matches any folder). Name what this repo really has: one listing of its files shows, for example, where tests live
   (`tests/`, `test_*.py`, `*_test.py`, `conftest.py`, `*.test.ts`, `__tests__/`). If the words can be read two ways, ask
   one question. If the scope already does what they ask, say so with the globs that do it, and stop. Raise the revision
   by one for the person's own rule; keep it for a rule that ships with Rerail.
3. **Check the paths.** For each path the change keeps or leaves out, one file at that path with the same content, a
   line the rule catches (take it from the rule's description, its tests or one of its matches). In a `.rerail` rule,
   add one `exactly` test holding them all, with an `.expect` for each path still in scope and none for a path left out.
   In a JSON draft, add them as `cases`: a path still in scope is `caught`, a path left out `passed`, and reads "(outside
   the files this rule covers)". Run `rerail rules test <tmp>/<name>.rerail --json` (or `<tmp>/draft.json`) once. Every
   test or case must come out right. Count `repository.matches` for the card; do not review them. The repo pass covers
   only the folders the rule runs in (`repository.folders`), so the count is what the saved rule will catch. Where they
   are not `[""]`, the Tested row names them in place of "in this repo": "Would catch 2 places under src/, web/".
4. **Show the change, in this form, and ask once:**

   ```text
   Change where <id> applies?

     exclude        + "**/tests/**"
                    + "**/conftest.py"

     Still checked  src/app/models.py, scripts/sync.py
     Left out now   tests/test_api.py, conftest.py
     Tested         Would catch <N> places in this repo | Would catch <N> places under <folder>/
     Unchanged      What it checks, its message, <Steer|Log>
     Saved as       Your copy of <id>; the original turns off where the copy is added
                    | <id>, revision <n>, here (and in <other repositories>)

     1. Yes, save it
     2. Change something
     3. Cancel
   ```

   The diff lists only the globs added (`+`) and removed (`-`). If the person already said yes in this conversation to
   exactly these globs, every test or case passed, and that earlier preview said what saving does (what the Saved as row says),
   that yes stands: show the card without its question and save. Otherwise ask.
5. **Save it, only after the person says yes.** `rerail rules add <tmp>/<name>.rerail`, or `<tmp>/draft.json` for a JSON
   rule. The change runs at once, and a copy turns the original off where it is added. A rule in `.rerail/rules/` is
   saved by writing its file. Reply in one line: `● <id> now applies to <the person's words>.`

Anything else you notice on the way (a message you would word differently, a match that looks wrong) is one line after
the reply, offered as its own change. Never fold it into this one.

## Never

- Add, change or remove a rule the person has not confirmed in this session.
- Import a rules dump: `rerail rules import` replaces the person's rule library, so it is theirs, and refused from your
  session. Never get around that: not by unsetting the variable that marks your session, nor through the dashboard's
  API or Rerail's database.
- Offer "every repo" or saving a new rule on this computer only. New rules go in the repo's `.rerail/rules/`.
- Use `block` mode.
- Invent evidence, cases or test numbers, or quote the person beyond what the evidence shows.
- Write instruction files, rule files or tests into the repository, or leave any file there. The exceptions: rules written
  to `.rerail/rules/` after the person says yes (in [Suggest](#suggest) or [Write](#write)), and Write step 8's
  throwaway file, deleted before you reply.
