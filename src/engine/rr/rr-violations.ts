/**
 * What a `.rerail` run found, as the audit records and the session is told it: each finding a `CodeRuleViolation` of
 * its rule at the mode its rule's placement gives the finding's path, and each policy the run could not run an
 * `AuditFailure` of its rule.
 */
import { createHash } from "node:crypto";
import { type AuditFailure, RERAIL_RUN_CLAUSE } from "../audit/audit.js";
import type { CodeRuleViolation } from "../code-rule/code-rule.js";
import type { RerailRuleEntry } from "../code-rule/code-rule-dsl-catalog.js";
import type { RrUnrun } from "./rr-checkout-session.js";
import type { BudgetStop } from "./rr-over-budget.js";
import type { RrBudgets, RrFinding, RrRunOutcome, RrSourceGap } from "./rr-runner.js";
import type { RrWaited } from "./rr-run-slots.js";
import { modeAt } from "./rr-rule-scope.js";

/**
 * The finding's id, as the native evaluation makes a violation's (`violation_id`, `eval/output.rs`): from its rule,
 * clause, code, path and span, the empty range at the file's start for a finding with no span.
 */
export function rrFindingId(finding: RrFinding): string {
  const source = [finding.policy, finding.clause, finding.code, finding.path, finding.span?.startByte ?? 0, finding.span?.endByte ?? 0].join("\0");
  return `sha256:${createHash("sha256").update(source).digest("hex")}`;
}

/**
 * `finding` as a violation of `rule`, with the fix its first applicable `fix` line makes, as a JSON rule's violation
 * carries one; undefined where the rule's placement does not put it on at the finding's path.
 */
function violationOf(finding: RrFinding, rule: RerailRuleEntry): CodeRuleViolation | undefined {
  const mode = modeAt(rule.placement, finding.path);
  if (mode === undefined) return undefined;
  return {
    id: rrFindingId(finding),
    ruleId: rule.id,
    clauseId: finding.clause,
    code: finding.code,
    mode,
    message: finding.message,
    path: finding.path,
    ...(finding.span === null ? {} : { span: finding.span }),
    captures: {},
    variables: {},
    ...(finding.fix === null ? {} : { fix: finding.fix }),
  };
}

/**
 * The violations of `findings` (paths relative to the checkout the run read) by the rules of `rules`, those `keeps`
 * keeps: a finding of a rule the run did not carry, in no file, or where its rule's placement does not put it on is
 * dropped.
 */
export function rrViolations(
  findings: readonly RrFinding[],
  rules: readonly RerailRuleEntry[],
  keeps: (path: string) => boolean,
): CodeRuleViolation[] {
  const byId = new Map(rules.map(rule => [rule.id, rule]));
  return findings.flatMap(finding => {
    const rule = byId.get(finding.policy);
    if (rule === undefined || finding.path === "" || !keeps(finding.path)) return [];
    return violationOf(finding, rule) ?? [];
  });
}

/** A failure of `rule` as a whole: it ran on no file. */
function ruleFailure(rule: RerailRuleEntry | undefined, code: AuditFailure["code"], message: string, stage: AuditFailure["stage"]): AuditFailure {
  return { ...(rule === undefined ? {} : { ruleId: rule.id }), clauseId: RERAIL_RUN_CLAUSE, code, message, stage };
}

/** The failures a completed run reported: each policy it could not run (named by its file, one of a rule's documents), with the engine's reason. */
export function rrRunFailures(failures: readonly { policy: string | null; message: string }[], rules: readonly RerailRuleEntry[]): AuditFailure[] {
  const byPath = new Map(rules.flatMap(rule => rule.documents.map(document => [document.path, rule] as const)));
  return failures.map(failure =>
    ruleFailure(failure.policy === null ? undefined : byPath.get(failure.policy), "adapter-error", `The .rerail engine could not run this rule: ${failure.message}`, "evaluate"));
}

/** Per-file syntax or parse gaps reported by a `.rerail` run, restricted to files `keeps` covers. */
export function rrSourceGapFailures(gaps: readonly RrSourceGap[] | undefined, keeps: (path: string) => boolean): AuditFailure[] {
  return (gaps ?? [])
    .filter(gap => gap.path !== "" && keeps(gap.path))
    .map(gap => ({ clauseId: "source", code: gap.code, message: gap.message, path: gap.path, stage: "parse" as const }));
}

/** Why a run that was killed past a budget (`budgets`, those it was given) gave no findings, and how to raise it. */
function killedMessage(reason: "deadline" | "memory", budgets: RrBudgets): string {
  if (reason === "deadline")
    return `The .rerail run was stopped: it ran past its deadline of ${budgets.deadlineMs} ms. ${raised(reason)}`;
  return `The .rerail run was stopped: its memory passed ${Math.round(budgets.memoryBytes / 1024 ** 2)} MiB. ${raised(reason)}`;
}

/** How to raise the budget a run passed for `reason`. */
function raised(reason: "deadline" | "memory"): string {
  return reason === "deadline"
    ? "Set RERAIL_RR_DEADLINE_MS (milliseconds) in the daemon's environment to raise it."
    : "Set RERAIL_RR_MEMORY_MB in the daemon's environment to raise it.";
}

/**
 * What brings back rules Rerail turned off for a budget (`reason`), `them` the rule or rules: a bigger budget, which a
 * restart applies, or fewer folders and Try again; or the person turns them off (decision 0796).
 */
export function budgetStopFixes(reason: "deadline" | "memory", them = "them"): string {
  const raise = reason === "deadline" ? "raise RERAIL_RR_DEADLINE_MS (milliseconds)" : "raise RERAIL_RR_MEMORY_MB";
  return `To run ${them} again, ${raise} in the Rerail daemon's environment and restart the daemon, or narrow ${them} to fewer folders and choose Try again on the rule in the dashboard. Or turn ${them} off there.`;
}

/** Which budget a stopped set's run passed, as `passed its deadline of 600000 ms`. */
function stopPassed(stop: BudgetStop): string {
  return stop.reason === "deadline" ? `passed its deadline of ${stop.budgets.deadlineMs} ms` : `passed its memory cap of ${Math.round(stop.budgets.memoryBytes / 1024 ** 2)} MiB`;
}

/** When a stop began, as the person reads it: `2026-12-11 12:00 UTC`. */
function stopTime(stop: BudgetStop): string {
  return `${new Date(stop.since).toISOString().slice(0, 16).replace("T", " ")} UTC`;
}

/**
 * What the agent of a session whose edits a stopped set (`stop`) did not check is told, once per stop: which rules
 * Rerail turned off, why, and that the person decides what to do (decision 0796).
 */
export function budgetStopNote(stop: BudgetStop): string {
  const one = stop.ruleIds.length === 1;
  const rules = one ? `the .rerail rule ${stop.ruleIds[0]}` : `${stop.ruleIds.length} .rerail rules (${stop.ruleIds.join(", ")})`;
  const them = one ? "it" : "them";
  return `Rerail: Rerail turned ${rules} off in every checkout of this repository at ${stopTime(stop)}, because a run of ${them} over ${stop.passedIn} ${stopPassed(stop)}. Your edits are not checked by ${them}. Tell the user, who decides what to do. ${budgetStopFixes(stop.reason, them)}`;
}

/**
 * Why a check of a rule set Rerail turned off for its repository (`stop`, decision 0796) is not run in the checkout at
 * `root`: which checkout's run passed which budget, that the person's setting keeps the rules on, and what to do.
 */
export function budgetStopMessage(stop: BudgetStop, root: string): string {
  const where = stop.passedIn === root ? "this checkout" : `${stop.passedIn}, another checkout of this repository,`;
  return `Not checked: Rerail turned these .rerail rules off in every checkout of this repository at ${stopTime(stop)}, because a run of them over ${where} ${stopPassed(stop)}. They stay on in your settings. ${budgetStopFixes(stop.reason)}`;
}

/**
 * Why a rule of a set Rerail turned off (`stop`) does not run, as the dashboard says it: since when, which run passed
 * which budget, in which checkouts its checks were skipped, and what to do.
 */
export function budgetStopReason(stop: BudgetStop): string {
  const skipped = stop.checkouts.length === 1 ? stop.checkouts[0] : `${stop.checkouts.length} checkouts (${stop.checkouts.join(", ")})`;
  return `Rerail turned it off in every checkout of this repository at ${stopTime(stop)}, because a run of it over ${stop.passedIn} ${stopPassed(stop)}. Checks skipped since in ${skipped}. It stays on in your settings. ${budgetStopFixes(stop.reason, "it")}`;
}

/**
 * Why a run that did not get its turn within its wait (`waited`) gave no findings, and how to raise it: the wait is the
 * run's deadline, so an edit whose rules run in several programs on one file-local worker can meet it behind its own.
 */
function waitedMessage(waited: RrWaited): string {
  const behind = `${waited.behind} other .rerail ${waited.behind === 1 ? "run" : "runs"}`;
  return `Not checked: the .rerail run waited ${Math.round(waited.waitedMs / 1000)} s for its turn behind ${behind} and did not start: a run waits no longer than its deadline of ${waited.waitMs} ms. ${raised("deadline")}`;
}

/** How a run that gave no findings ended: the runner's outcome, a turn not taken within its wait, or a check not run. */
export type RrStopped = Exclude<RrRunOutcome, { status: "completed" }> | RrWaited | RrUnrun;

/**
 * A failure of each rule of `rules` for a run that gave no findings. A run killed past its deadline or its memory, one
 * that did not get its turn within its wait, and a check not run because its rules passed a budget before, leave their
 * rules out of work: a coverage gap of each, which fails no audit by itself, as a native rule out of its own work is. A
 * run that failed, and a check not run for another reason, fail them. A run stopped on purpose (`aborted`) is no
 * failure of its rules: none.
 */
export function rrStoppedFailures(outcome: RrStopped, rules: readonly RerailRuleEntry[]): AuditFailure[] {
  const each = (code: AuditFailure["code"], message: string, stage: AuditFailure["stage"]): AuditFailure[] =>
    rules.map(rule => ruleFailure(rule, code, message, stage));
  switch (outcome.status) {
    case "failed":
      return each("adapter-error", `The .rerail run failed: ${outcome.message}`, "scan");
    case "waited":
      return each("budget-exceeded", waitedMessage(outcome), "evaluate");
    case "unrun":
      return outcome.overBudget
        ? each("budget-exceeded", outcome.message, "evaluate")
        : each("adapter-error", `The .rerail check did not run: ${outcome.message}`, "scan");
    case "killed":
      return outcome.reason === "aborted" ? [] : each("budget-exceeded", killedMessage(outcome.reason, outcome.budgets), "evaluate");
  }
}
