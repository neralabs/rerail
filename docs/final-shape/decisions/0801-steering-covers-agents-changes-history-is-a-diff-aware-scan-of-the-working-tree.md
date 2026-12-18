# 0801. Steering covers agents' changes; history is a diff-aware scan of the working tree

Status: decided (2026-12-17) by a maintainer (Tim); built in PR #1744. Issue #1617; written after PR #1628's review. Items 3, 4 and 5
touch decision 0793, which only a person may change: which findings count (items 3 and 5) and the fingerprint (item 4)
were put to a maintainer, whose answers are in "Answers to the open questions"; 0793's text is left for a maintainer
to bring in line.

## Glossary

- **Steer**: Rerail's feedback message, injected into a coding agent's context during its turn, about a violation in
  what it just wrote.
- **Write attribution**: deciding which agent made a change (`docs/attribution-registry.md`). An **attribution
  conflict** (`tie` in the code) is a change several agents claim.
- **Working tree**: a checkout's files on disk (`workspace_root` in the code). A **file-system scan** (a "walk" in
  the code) finds which of its files changed.
- **Diff-aware scan**: a static-analysis scan that reports only the findings a change introduces relative to a
  baseline, as CodeQL's and Semgrep's pull request scans do. Here the baseline is the **merge base**: the newest
  commit the branch shares with its base branch (`git merge-base`).
- **Finding fingerprint**: a key for a finding that stays the same when lines above it move, as SARIF's
  `partialFingerprints` and GitHub code scanning's alert tracking use.
- **Projection**: a table derived from stored facts that can be dropped and rebuilt from them (a materialized view).
- **ADR**: architecture decision record, this document.

## Context

Rerail does two jobs with one model:

1. **Steering.** It checks each change an agent makes and steers the agent. This is about changes, and only an
   agent's change can be steered.
2. **History.** The dashboard, `rerail rules` and the API report what violations a rule, a session or a repository
   has. This is about what the files hold.

Both run on the change model today: every change gets an audit, the audit records who made it, and the figures are
counted from audits. A change no agent made (Git's, a person's, an editor's, a script's) still has to become an
audited change with a source. #1617 asked for exactly that: record where each change came from, audit Git's changes
once for the repository, count unattributed violations, and keep each attribution-conflict claimant's evidence.

PR #1628 built it, in 61 files (20 in `src/`, 29 tests). Its review asked why. The causes are in the design, not the
issue:

- **Git changes need their own machinery.** To audit a branch switch or a merge as a change, the bridge reads Git's
  verdict on each file: the blob at the previous `HEAD`, the merge stage of a conflicted file, the command the reflog
  names, whether the file was restored from a branch (`#gitVerdicts` in `src/engine/code-rule/code-rule-bridge.ts`,
  6,542 lines on `main`; `headMovesSince` in `src/engine/git.ts` in PR #1628).
- **A change's provenance is not one value.** Origin, Git operation, attribution, log reason and claimants are
  separate parameters, passed from the bridge through the code-rule enforcer and `CheckoutRerailRuns` to each place
  that starts an audit. Five places call `audits.start` (`code-rule-enforcer.ts`, `rr-local-checks.ts`,
  `rr-edit-checks.ts`, `rr-edit-runs.ts`, `runtime.ts`), and each builds its own audit input.
- **Counting policy is written into the stored rows.** `audit_violations`, `rule_violation_rollup` and
  `audit_rule_set_uses` are derived from each audit's `violations_json` by SQLite triggers
  (`src/engine/storage/audit-history.ts`). The triggers decide, as rows are written, what counts: scans get no rows,
  and on `main` the `COUNTED` filter keeps unattributed findings out of the rollup (PR #1628 changes that). Changing what counts therefore
  meant rewriting the triggers, a migration with a hand-written backfill, and the three hand-written readers
  (`ruleActivity` in `audit-store.ts`, `TIED` in `session-store.ts`, the violation history). Five of the 22 migration
  steps on `main` already drop and recreate these triggers.
- **SQL has no owner.** `src/` holds 287 `sql` templates. Shared pieces (`violationIdentity`, `ownerKeys`, the trigger
  bodies) are string fragments composed across modules, so a reader in `session-store.ts` depends on the shape of a
  trigger in `audit-history.ts`.

Each new question about history ("count these too", "where did this come from", "which branch added it") repeats that
cost.

## Decision

1. **Steering stays change-based, for agents' changes only.** An agent's tool call, an edit tool's result, or a
   change found by a file-system scan that some agent claims is attributed, audited and steered as today. An
   attribution conflict keeps each claimant's evidence: its basis and tool call id (#1617's last ask).

2. **Changes no agent made are not audited as changes.** Git commands, a person's edits, an editor's saves and
   scripts change the working tree, and history sees them through item 3. Rerail stops reading Git's verdict on each
   file to audit them: no audit per Git operation, no reflog parsing, no pre-image read from Git for them. A
   file-system scan still notes such a change, so a session's held text and its queued steers stay current (the
   bridge's `#refreshHanded`).

3. **History comes from diff-aware scans of the working tree against its merge base.**
   - A **working-tree scan** runs the rules over the working tree's changed files and records every finding in them,
     owned by the repository and attributed to no one. It runs once changes no agent claims have been quiet for a
     debounce interval (as `.rerail` runs already wait for quiet, `editRunTiming`), at a session's end, and on
     `rerail scan`. A person saving in an editor many times triggers one scan after the saves stop.
   - Each finding records whether it is **at the merge base**: matched by fingerprint (item 4) against the merge
     base's findings for the same file. Figures count only findings **introduced** relative to the merge base, by
     default. After a branch switch, code already on the base branch is at the merge base and adds nothing to the
     figures; code only on the new branch is introduced by that branch and counts there. This keeps the figures from
     growing with every checkout, the failure decision 0793 was written to stop (10,521 findings became 134,516).
   - It can be cheap because results are cached by content: the content store keeps each file's rule results keyed
     by the file's content, its context and the rule catalog (`native/crates/store/src/content_store/results.rs`,
     decision 0240 §4), and `rerail scan` keeps that store beside the Rerail home (`docs/headless-scan.md`). With the
     daemon's scans reading the same store, an unchanged file is not evaluated again, and the merge base's findings
     for a file are read from its blob's cached results. That the daemon can do this is the first measurement below.
   - A rule that reads across files runs over the whole working tree and keeps the findings in the changed files, as
     `rerail scan --scope git-diff` does today. This is the expensive part: on 2026-12-16 a whole-checkout run of this
     repository's 17 cross-file `.rerail` rules passed its 10-minute deadline and Rerail turned them off (decision
     0796), and #1719 fixed multi-pack scan timeouts and memory growth. Cross-file rules in working-tree scans ship
     only after the measurements below.
   - `rerail scan --scope git-diff --base <ref>` already selects the changed files against a merge base. It reports
     every finding in them; this adds the merge-base comparison.

4. **Findings carry a fingerprint for comparing revisions.** The fingerprint is the rule, the path, the clause, the
   code and a digest of the matched text with whitespace normalized, not its line numbers. Decision 0793 §5 chose the
   span for a violation's identity deliberately, so "introduced on this branch" is a count by a second identity. It
   is put to a maintainer as the second open question.

5. **Stored rows are facts, and what counts is decided by queries.**
   - The audit recorder writes each finding as a row of `audit_violations` in the same transaction as its audit, in
     application code, in one place. The history triggers are removed; nothing derives rows behind the recorder. One
     trigger stays, `audits_facts_delete`, which deletes an audit's rows with the audit, whoever deletes it, and derives
     none (review of PR 1744).
   - A row holds the finding's facts: rule and revision, checkout, 0793's identity, the fingerprint, whether it is at
     the merge base, the audit's origin, mode, attribution and claimants, and when it was seen. Scans' findings get
     rows too, marked as a scan's.
   - Which rows a figure counts (scans or not, Log only or not, unattributed or not, introduced or not) is a condition
     in the query that reads them, in one module. Changing it changes that query, not the stored rows, and needs no
     migration.
   - Summary tables (`rule_violation_rollup`, `audit_rule_set_uses`) stay only where measurements show they are
     needed, as projections: defined once, versioned, and rebuilt from the facts in the daemon's background when their
     definition changes. Until a rebuild finishes, figures read the facts directly. No migration step carries a
     hand-written backfill for them again.

6. **SQL has owners.**
   - Each area has one query module: history (`ruleActivity`, a session's figures, the violation history), audits,
     sessions. Other modules call its named, typed queries; they do not compose SQL fragments.
   - A definition two queries share (a violation's identity, "counts in history") is one SQL view.
   - Drizzle's query builder writes inserts, updates and lookups. Reporting queries with window functions,
     `json_each` or recursive CTEs stay SQL, in their module (see Alternatives).
   - Each query has a test against a fixture database. Each query a dashboard page waits on has a query-plan test
     (`EXPLAIN QUERY PLAN`), so a lost index fails a test instead of slowing a page.

7. **An agent's change is one record, and one recorder starts audits.** Write attribution builds an immutable record
   (origin, claimants with their evidence, mode, log reason) where it is decided. It travels whole to a single audit
   recorder, which the JSON checks and the three `.rerail` paths call. Adding a field touches the record and the
   recorder.

## Upgrading

This change is breaking, and ships in 0.3.x, where breaking changes are already planned.

- **Schema floor.** On `main`, `audits.origin` admits `ongoing` and `scan`. The new values (`agent`, `rerail`,
  `state`, `none`), the fingerprint and merge-base columns, and the removal of the history triggers raise the schema
  floor once. The upgrade runs when the daemon starts, an older Rerail then refuses the database, and
  `rerail.sqlite.pre-update` keeps the copy it can open, as for every floor-raising step. A read-only command run
  before the daemon has upgraded the file says to start Rerail, as it does today.
- **Existing findings.** Findings recorded before the upgrade have no fingerprint, and one cannot be computed without
  their text. They keep their 0793 identity and count as they do today; "introduced on this branch" starts from the
  upgrade. The dashboard says so for ranges that start before it.
- **Existing summary tables.** The first projection build runs in the background after the upgrade, not inside it, so
  the daemon starts in the time it does today on a long history.
- **Later changes.** After this upgrade, a change to what counts is a query change: no migration, no backfill, no
  floor raise.

## What it keeps

- Decision 0793's identity and counting rules, unless a maintainer answers the open questions otherwise.
- Steering, write attribution and attribution conflicts as `docs/attribution-registry.md` describes them, with each
  claimant's evidence.
- The headless scan's report (`rerail.scan/1`), which gains the merge-base comparison.

## What changes for users

- History reports what a branch introduced relative to its base, whoever wrote it, Git included.
- A Git command no longer produces an audit of its own. An audit's `origin` says `agent` (an agent's change),
  `rerail` (Rerail's rollback of one), `state` (a working-tree scan), `scan` (one someone asked for) or `none` (a
  failure that checked nothing). PR #1628's `git` and `unknown` are not needed.
- The API's `origin`, the rules activity figures and the remote sink change.

## Alternatives considered

- **Keep the change model and refactor it** (one change record, one recorder, typed queries, split the bridge).
  Cleaner code, but every non-agent change still needs a source, Git still needs a verdict per file, and a counting
  change still needs a migration. Items 6 and 7 keep its useful parts.
- **Add a merge-base comparison beside the change model.** Gives "introduced on this branch" but keeps all of the Git
  machinery, and two sources of truth for history.
- **Query builder only, no SQL text.** The history reports use `json_each`, `INDEXED BY` and window functions, which
  Drizzle's builder does not express directly; forcing them through it would mean `sql` escapes inside the builder:
  the same SQL with less structure. The problem the review named is SQL without an owner, which item 6 addresses.
- **Merge PR #1628 as it is.** Meets #1617 now, at the cost the Context describes, paid again at each change to
  history.

## Consequences for #1617 and PR #1628

| #1617 asks | Under this decision |
|---|---|
| Every audit records its change's source | Agents' audits record `agent` or `rerail`; other changes are seen by working-tree scans, which record `state` |
| Each change audited once; Git or no-session changes owned by the repository | No audit per Git change; working-tree scans are the repository's |
| Unattributed violations count in the figures, by 0793's identity | Introduced findings count; a maintainer decides 0793 §4 (first open question) |
| An attribution conflict records each claimant's evidence | Kept as PR #1628 built it |

PR #1628 would be closed, and its claimant-evidence part (the `audit_claimants` columns, `claimsOn`'s evidence, the
API fields) opened again on its own.

## Measured before it is built

- Whether the daemon's working-tree scans can read the content store's per-file results; a scan's time on this
  repository and on a large one after a branch switch, with the store warm and cold, against the time a file-system
  scan's audits take today.
- The cost of cross-file rules in a working-tree scan, against the 10-minute deadline that turned 17 off on
  2026-12-16.
- How often a fingerprint survives an edit above the finding, a file rename and a reformat, on this repository's
  history.
- `ruleActivity` and the violation history reading facts directly on a database with a million findings, with and
  without each projection.

## Answers to the open questions

A maintainer (Gabriel) answered each open question on 2026-12-17, while this record was built in PR #1744. The first
changes what decision 0793 §4 says; only a person may edit 0793, so its text is left for a maintainer to bring in line.

- **Decision 0793 §4, which findings count.** A working-tree scan's introduced findings count in a rule's and the
  repository's figures, never in a session's: no agent made those changes. They are merged with agents' findings by
  0793's identity, so a violation an agent was steered on and a later working-tree scan also found is one violation.
  Findings at the merge base never count. `rerail scan` counts the same way as a working-tree scan: its introduced
  findings count in the rule's and the repository's figures. Its report still lists every violation it found, and marks
  which are introduced. Agents' figures are unchanged.
- **Decision 0793 §5, "introduced on this branch".** The fingerprint and whether a finding is at the merge base are
  stored with each finding. The dashboard does not change.
- **The base branch.** The remote's default branch (`refs/remotes/origin/HEAD`, else the default branch of the
  remote the current branch tracks), else a local `main`, else a local `master`, else none. A detached `HEAD` resolves
  the same way, and its merge base is taken with `HEAD`. On the base branch itself the merge base is `HEAD`, so only
  uncommitted work is introduced. Without Git, findings are still recorded, none is introduced, and the API says there
  is no base.
- **A person's edits.** "Not an agent's" is enough: a working-tree scan's findings (`state`) are attributed to no one.
  Rerail cannot tell a person's save from an editor's or a script's without an editor integration.

On 2026-12-18 the maintainer answered how the working-tree scans run, after the measurements put a scan of this
repository at 2.5 to 4 minutes and one file at 99 seconds:

- **When.** The daemon scans a checkout's working tree when a session there ends, and `rerail scan` scans it when a
  person runs it. Nothing scans on a timer or after each quiet moment: that waits until a one-file scan takes seconds.
- **The engine.** Reusing each file's results for `.rerail` rules that read one file at a time is its own change, in
  its own pull request.

The session-end scan reads only what changed since the merge base (`--scope git-diff`), since a finding in an
unchanged file is the merge base's and never counts. Where a checkout has no default branch it scans nothing: none of
its findings could count. `rerail scan` still records them there, none introduced, as answered above.

The maintainer put "introduced" as a violation that exists in the checkout and not on the default branch. This record
compares with the merge base, as decided: the two differ only for a violation fixed on the base branch after the
branch was made, which the merge base still holds.

## Questions that were open

- **For a maintainer, in decision 0793 §4:** 0793 counts only the regular checks in a rule's and a session's figures,
  and keeps `rerail scan` apart. A working-tree scan is neither an agent's check nor a scan someone asked for. Do its
  introduced findings count in the figures?
- **For a maintainer, in decision 0793 §5:** is "introduced on this branch", counted by fingerprint, a figure
  beside 0793's, and which one does the dashboard lead with?
- Which branch is a checkout's base where none is configured: the remote's default branch, `main`, or none (no
  "introduced" figures)? A detached `HEAD`, a repository without a remote and a folder without Git each need an
  answer.
- Do a person's edits need a source of their own, or is "not an agent's" enough?
