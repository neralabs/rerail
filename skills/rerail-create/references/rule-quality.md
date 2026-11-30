# Rule quality: gates, harmful steering, and the fix ladder

A lint rule has to be right most of the time. A steering rule has to be right every time it fires, or say clearly when it might
not be. The agent obeys a steer in its very next edit about 62% of the time. A wrong steer is therefore not noise: it is a change
to working code.

## Gates

A draft goes to the read-back only when it passes all of these.

| Gate | Pass | Otherwise |
|---|---|---|
| Valid | `rules test` reads the rule (a JSON draft: `valid: true`) | Fix what the error names. It gives the line, or a JSON draft's field path |
| Description | `.description` is the rule in the person's words, plain text, as [Writing the description](code-rules.md#writing-the-description) says (a JSON rule's `title`) | Rewrite it. `rules add` refuses a rule without one |
| Tests | Every test passes, each marked `exactly`; at least 2 places reported and 2 let through, one of them a near miss (a JSON draft: every case `ok`, none `notChecked`) | Fix the rule, or the fixture if it does not parse: a file that does not parse is withheld, and reads as let through |
| Evidence | The code or command the person corrected is a place the rule reports | The rule does not catch what was asked for: rework it |
| Across files | A rule that reads one file against another has a test holding both a file with its pair and one without | Without it, nothing shows the pairing works: add that test |
| Search | You searched the repo for what the rule reports and read every hit, and the rule would report each real one | Narrow the rule, and add the false positive to a test it must let through |
| Repo agreement | The search finds the construct in no more than about 25 files | Many hits mean the repo's convention says otherwise. Show the person 2 or 3, and ask whether the existing code is wrong. If not, narrow the rule or drop it. If it is but fixing is not the agent's job now, use Log. |
| Command rules | No repo pass runs; the cases carry the proof, so include the tools of every agent (`Edit`, `write`, `apply_patch`, `bash`) | — |
| None found | Fine when the person asked for it, a standard states it, or the evidence shows the agent breaking it: the repo already follows it | With none of those, the rule may be aimed at nothing: mark the Tested row `Not sure` |
| Standard vs. safety | Following the steer is safe everywhere in the scope | A written standard can still be unsafe in part of its scope (a Node-only logger steered into browser components). Narrow the scope to where it is safe and say so in the read-back |
| History (architecture rules) | Reports the first draft the maintainers sent back; nothing in the merge; nothing in recent merged work in its scope, as in [architecture-rules.md](architecture-rules.md#check-it-against-history) | Rework the rule. A rule that reports the accepted merge steers against the maintainers' own design |
| Safe to obey | No item in [Harmful steering](#harmful-steering) applies | Use the fix ladder below, or Log |

A JSON code rule's draft also runs over the repo, and has these gates in place of Search and Repo agreement:

| Gate | Pass | Otherwise |
|---|---|---|
| Repo matches | You read every match in `repository.matches`, and each is a real violation | Narrow the matcher, and add the false positive as a passed case |
| Repo agreement | Matches in no more than about 25 files | As above |
| Unchecked files | `repository.unchecked.files` is empty, or the files are ones the rule does not care about | The rule ran out of its work budget on those files, and they have no matches whatever they hold: make the rule cheaper ([Cost](#cost)), or say in the read-back that it cannot check them |
| Left out | `repository.leftOut` is 0, or the rule's scope is not about hidden, secret-named or Git-ignored files | The repo pass does not read those files; Rerail enforces this in code. Hidden and secret-named files are never read; Git-ignored ones are read only after a person turns the repository's Follow .gitignore off. Zero matches then says nothing about them: mark the Tested row `Not sure` and say the repo pass could not check them |
| Cases across files | A `require_each` or `budget` clause, whose cases cannot hold both sides, has its repo pass read in full | Its cases are single files: the repo pass is its only proof |

## Harmful steering

These are the five ways a steer makes code worse, each with a case found in Rerail's own rule packs:

1. **It breaks behaviour, because a deliberate idiom looks like a mistake.**
   - "Hoist `count()` out of the loop" breaks a fixed-point loop that re-reads the size of a collection it grows.
   - "Remove `var_dump`" breaks code that captures its output with `ob_start`.
   - "Delete the `if (false) { class X {} }`" removes a declaration stub that tools read.
2. **It breaks the build or the runtime, because it depends on settings the rule cannot see.**
   - The promise form of `fs.watch` is an async iterator, not a drop-in replacement for the callback form.
   - A fix that is only valid under one compiler setting breaks under another.
3. **It fights the repo's own convention.** The rule is generic and the repo chose otherwise. The agent rewrites working code
   into a style nobody here uses, and is steered again.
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
   otherwise, or when the matcher cannot be made safe.
6. **Remove the rule.**

Each step needs a fixture the rule now lets through that it reported before, and a raised revision.

## Cost

A rule runs after every edit inside its scope, so cost matters. A `.rerail` rule reads every file in its scope each time
it runs.

- **Scope narrowly.** `src/components/**/*.tsx` costs less than `**/*`. A rule across files reads both sides: scope it to
  exactly those folders.
- **Give each pattern a literal.** A code pattern is tried only where the code holds its literal text: `` `console.log($$$A)` ``
  is cheap, and `` `$F($$$A)` `` is tried at every call.
- **Bind both ends of `within`,** or use `nearest`, `inside` or `has` with a small set of kinds: unbound, `within` lists every
  node with every ancestor.
- **The sign of a rule that costs too much** is a run that stops at its budget: Rerail records a `budget-exceeded` failure
  for the rule, in place of its findings, and names the setting to raise. A rule's run after edits may take 5 minutes.

For a JSON rule, wall time is not the sign: a rule whose matcher grows with each file (`utils` that each search every
descendant, chained) stops at its per-file work budget at about the same time, and the files it gave up on grow in
`repository.unchecked.files` while it still reports `ok` with no matches. Read `repository.unchecked.files` in its repo pass,
and make the rule cheaper while it is not empty.
