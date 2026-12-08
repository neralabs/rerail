# 0793. What one violation is

**Only a person may change or supersede this decision. A coding agent must not revise these rules, or code that contradicts them. If a change seems to need it, stop and ask a maintainer.**

Status: decided (2026-12-08) by a maintainer. Issue #1426, PR #1430.

## Intro

Rerail records each check as an audit, and each problem the audit reports as a finding (an `audit_violations` row).
The figures the dashboard and `rerail rules` show (a rule's violations, a session's violations, the repository's
unattributed violations) were counted from those findings by rules that kept changing. Before #1426 a rule's
violations were counted by a key without the checkout, so the same file in two worktrees read as one violation. The
first fix for #1426 counted every finding, so each check of an unfixed violation added one more: the repository's own
checks went from 10,521 to 134,516.

This record fixes what one violation is, so every count is built on the same identity.

## Decision

1. **One violation is a rule broken at one place in one file in one checkout.** `worktreea/foo.bar.ts` and
   `worktreeb/foo.bar.ts` are separate files, so they are two violations.
2. **Checking it again does not add another one.** If the engine checks that file at 10:31, 10:32 and 10:33 and the
   violation is still there, it is still one. That holds for the agent's own checks and for checks of changes no
   agent explains (git sync, a script, a person).
3. **Reporting it to more sessions does not add another one.** A violation reported to sessions A, B and C is one
   violation in the rule's figures. Each of those sessions counts it once in its own figures.
4. **`rerail scan` stays apart from the engine's regular checking.** A rule's and a session's figures count only the
   regular checks (`origin = 'ongoing'`); a scan's findings stay on the scan.
5. **The place is the finding's span: editing near a violation can count it again.** The identity is the rule, the
   checkout, and the finding's path, clause, code and span. Two breaks of one rule in one file stay two violations.
   Editing the broken lines, or adding or removing code above them, moves the span, and the moved violation counts as
   a new one.

   Why the span: a line-free identity (rule, checkout, path, clause, code) would count two breaks of a rule in one
   file as one violation, and the span is already part of the key every finding is stored with, so counting by it
   needs no new key or migration. The cost is that an edit above an unfixed violation counts it again.

## How the code follows

- `violationIdentity` (`src/engine/storage/audit-history.ts`) is the identity: the rule, the audit's
  `workspace_root` and the finding's `violation_key` (path, clause, code and span).
- `ruleActivity` (`src/engine/audit/audit-store.ts`) counts a rule's violations, Log only violations and unattributed
  violations as distinct identities. The session counts in `src/runtime/session-store.ts` (a session's violations,
  steered, shared, delivered and declined violations, and the per-rule delivered and declined counts) do the same.
- The violation history lists one row per identity, with each of its findings.
- Steers are events, not violations: a session's steers and a rule's rerails count each steer delivered, and one
  violation steered twice is one violation with two steers.
