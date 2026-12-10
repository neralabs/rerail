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
 * Why a check of rules whose run over a checkout passed a budget (`reason`, of `budgets`) is not run (decision 0781):
 * a run of them over this checkout did (`elsewhere` undefined), or the first run of them over `elsewhere`, another
 * checkout of the same repository, did. Either way, until the rules change or the daemon starts again.
 */
export function overBudgetMessage(reason: "deadline" | "memory", budgets: RrBudgets, elsewhere: string | undefined): string {
  const passed = reason === "deadline" ? `passed its deadline of ${budgets.deadlineMs} ms` : `passed its memory cap of ${Math.round(budgets.memoryBytes / 1024 ** 2)} MiB`;
  const run = elsewhere === undefined
    ? `a run of these .rerail rules over this checkout ${passed}, so they do not run here again`
    : `the first run of these .rerail rules over ${elsewhere}, another checkout of this repository, ${passed}, so they do not run here either`;
  return `Not checked: ${run} until the rules change or the Rerail daemon starts again. ${raised(reason)}`;
}

/** Why a run that did not get its turn within its wait (`waited`) gave no findings. */
function waitedMessage(waited: RrWaited): string {
  const behind = `${waited.behind} other .rerail ${waited.behind === 1 ? "run" : "runs"}`;
  return `Not checked: the .rerail run waited ${Math.round(waited.waitedMs / 1000)} s for its turn behind ${behind} and did not start: a run waits no longer than its deadline of ${waited.waitMs} ms.`;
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
