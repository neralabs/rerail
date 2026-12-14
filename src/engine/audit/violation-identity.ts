import type { CodeRuleViolation } from "../code-rule/code-rule.js";

/**
 * The values that identify a violation across audits (`violationKeySql`: clause, path, span, code), and its id, rule
 * and mode: `storedViolations` keeps them as they are, so history counts it as before, and so does a session ledger in
 * a finding a closed session owes, which the session reads back.
 */
export const VIOLATION_IDENTITY: ReadonlySet<keyof CodeRuleViolation> = new Set(
  ["id", "ruleId", "clauseId", "code", "mode", "path", "span"] satisfies Array<keyof CodeRuleViolation>,
);
