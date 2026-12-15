# Rule quality: gates, harmful steering, and the fix ladder

A lint rule has to be right most of the time. A steering rule has to be right every time it fires, or say clearly when it might
not be. The agent obeys a steer in its very next edit about 62% of the time. A wrong steer is therefore not noise: it is a change
to working code.

## Gates

A draft goes to the read-back only when it passes all of these.

| Gate | Pass | Otherwise |
|---|---|---|
| Valid | `rules test` reads the rule (a JSON draft: `valid: true`); a `.rerail` rule declares `.engine "0.3.0"` and uses nothing [Rules written before 0.3.0](code-rules.md#rules-written-before-030) lists as removed | Fix what the error names. It gives the line, or a JSON draft's field path. `valid: null` is not checked, not invalid: the engine is unavailable, a feature is off, or the compiler does not support a language or feature the draft uses yet, as `error` or `inactive` says; tell the person, and change nothing |
| Description | `.description` is the rule in the person's words, plain text, as [Writing the description](code-rules.md#writing-the-description) says (a JSON rule's `title`) | Rewrite it. Without one, `rules test` reports a `refusal` and `rules add` refuses the rule |
| Tests | Every test passes, each marked `exactly`; at least 2 places reported and 2 let through, one of them a near miss (a JSON draft: every case `ok`, none `notChecked`) | Fix the rule, or the fixture if it does not parse: a file that does not parse is withheld, and reads as let through |
| Evidence | The code or command the person corrected is a place the rule reports | The rule does not catch what was asked for: rework it |
| Across files | A rule that reads one file against another has a test holding both a file with its pair and one without | Without it, nothing but the repo pass shows the pairing works: add that test. A JSON `require_each` or `budget` clause cannot have one (its cases are single files), so read its repo pass in full |
| Completed | The report has no `repository.notCompleted` | The run stopped past its deadline or memory budget, or failed, listed no match, and is never a pass: past a budget, make the rule cheaper ([Cost](#cost)), and test again |
| Repo matches | You read every match in `repository.matches`, and each is a real violation | Narrow the rule, and add the false positive to a test it must let through |
| Repo agreement | Matches in no more than about 25 files, or the person is adopting this convention | Many matches mean the code mostly does the opposite. Unless the person said they are adopting the convention, show them 2 or 3 and ask once whether they are ([Write](../SKILL.md#write) step 4). If they are, the matches are code that has not changed yet: offer Log first, or a scope that leaves the existing code alone. If not, the repo's convention says otherwise: narrow the rule or drop it. |
| Command rules | No repo pass runs; the cases carry the proof, so include the tools of every agent (`Edit`, `write`, `apply_patch`, `bash`) | — |
| Zero matches | Fine when the person asked for it, a standard states it, or the evidence shows the agent breaking it: the repo already follows it | With none of those, the rule may be aimed at nothing: mark the Tested row `Not sure` |
| Standard vs. safety | Following the steer is safe everywhere in the scope | A written standard can still be unsafe in part of its scope (a Node-only logger steered into browser components). Narrow the scope to where it is safe and say so in the read-back |
| History (architecture rules) | Reports the first draft the maintainers sent back; nothing in the merge; quiet on recent merged work in its scope, as in [architecture-rules.md](architecture-rules.md#check-it-against-history) | Rework the rule. A rule that reports the accepted merge steers against the maintainers' own design |
| Unchecked | `repository.unchecked` is empty, or names files the rule does not care about. A `.rerail` rule's counts for the whole rule (`unchecked.unattributed`), not per file | A JSON rule ran out of its work budget on those files, and they have no matches whatever they hold: make the rule cheaper ([Cost](#cost)), or say in the read-back that it cannot check them |
| Left out | `repository.leftOut` is 0, or the rule's scope is not about hidden, secret-named or Git-ignored files | The repo pass does not read those files; Rerail enforces this in code. Hidden and secret-named files are never read, and a rule added from a coding agent's session never runs on secret-named files; Git-ignored ones are read only after a person turns the repository's Follow .gitignore off. Zero matches then says nothing about them: mark the Tested row `Not sure` and say the repo pass could not check them |
| Safe to obey | No item in [Harmful steering](#harmful-steering) applies | Use the fix ladder below, or Log |

## Harmful steering

These are the five ways a steer makes code worse, each with a case found in Rerail's own rule packs:

1. **It breaks behaviour, because a deliberate idiom looks like a mistake.**
   - "Hoist `count()` out of the loop" breaks a fixed-point loop that re-reads the size of a collection it grows.
   - "Remove `var_dump`" breaks code that captures its output with `ob_start`.
   - "Delete the `if (false) { class X {} }`" removes a declaration stub that tools read.
2. **It breaks the build or the runtime, because it depends on settings the rule cannot see.**
   - The promise form of `fs.watch` is an async iterator, not a drop-in replacement for the callback form.
   - A fix that is only valid under one compiler setting breaks under another.
   - The fix needs a dependency the repo does not have yet. The message must say to add it where it is missing.
3. **It fights the repo's own convention.** The rule is generic and the repo chose otherwise. The agent rewrites working code
   into a style nobody here uses, and is steered again. A convention the person is adopting is not this: the team has
   chosen to change, and the matches are the code that has not changed yet.
4. **The matcher is wrong.**
   - The regex is unbounded on the left.
   - The pattern matches in strings.
   - The rule tests a name it cannot resolve. For example, it flags every `.extra(`, not only Django's.
5. **It over-corrects or loops.** The steer repeats in the same run, or the "fix" deletes tests or checks to make the message go
   away.

Questions to ask of every draft:

- **Is there any code this matches where following the message is wrong?** Write that code as a passed case. If the matcher
  cannot tell it apart, the message must say when to leave the code alone.
- **Does the message say "remove" or "delete"?** Prefer naming what to use instead.
- **Does the message claim something the rule did not check?**
- **Does the description agree with the matcher?** Check every alternative in the regex, and every scope glob.
- **Is the message tied to one literal spelling** of something that has several?

## The fix ladder

When a rule misfires, take the most targeted step that removes the misfire and keeps the rule's intent. "The intent of the rule
is fine, but the rule itself is harmful" is the usual finding.

1. **Exempt the idiom.** Add a negated condition (`!`, or a JSON `not`) for the shape that is legitimately different, plus a
   passing fixture for it.
2. **Narrow the scope.** Exclude the folders where the rule does not apply: tests, scripts, generated code.
3. **Tighten the matcher.** Bound the regex, match a code pattern rather than text so strings and comments stop matching, or
   require the import that makes the name what the rule thinks it is.
4. **Reword the message so it informs.** Replace a command with a statement plus a condition: "`@` hides errors. If this call can
   fail in normal operation, keep it." instead of "Remove the `@` operator."
5. **Set it to Log.** Rerail only records it, for the person to review, and the agent is not told. This is right when the repo's existing code chose
   otherwise, when the person is adopting a convention and wants to see where it fires first, or when the matcher cannot
   be made safe.
6. **Remove the rule.**

Each step needs a fixture the rule now lets through that it reported before, and a raised revision (a copy of a rule
that ships with Rerail keeps the original's).

## Cost

A rule runs after every edit inside its scope, so cost matters. A `.rerail` rule reads every file in its scope each time
it runs.

- **Scope narrowly.** `src/components/**/*.tsx` costs less than `**/*`. A rule across files reads both sides: scope it to
  exactly those folders.
- **Give each pattern a literal.** A code pattern is tried only where the code holds its literal text: `` `console.log($$$A)` ``
  is cheap, and `` `$F($$$A)` `` is tried at every call.
- **Bind both ends of `within`,** or use `nearest`, `inside` or `has` with a small set of kinds: unbound, `within` lists every
  node with every ancestor.

**The sign of a rule that costs too much** is its repo pass:

- **A `.rerail` rule:** the run does not complete. It stops at its deadline or memory budget (`RERAIL_RR_DEADLINE_MS`,
  `RERAIL_RR_MEMORY_MB`), and the report gives `repository.notCompleted` with why, and no match. After edits, Rerail gives such a run up the same way and records a
  `budget-exceeded` failure for the rule instead of its findings, so the agent is never steered by it.
- **A JSON rule:** wall time is not the sign. A rule whose matcher grows with each file (`utils` that each search every
  descendant, chained) stops at its per-file work budget at about the same time, and the files it gave up on grow in
  `repository.unchecked.files` while it still reports `ok` with no matches. Make it cheaper while that list is not empty.
