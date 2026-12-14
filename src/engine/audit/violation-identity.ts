import type { CodeRuleViolation } from "../code-rule/code-rule.js";

/** The keys of a violation kept unredacted so stored violations stay identifiable in audits and ledgers. */
export const VIOLATION_IDENTITY: ReadonlySet<keyof CodeRuleViolation> = new Set(
  ["id", "ruleId", "clauseId", "code", "mode", "path", "span"] satisfies Array<keyof CodeRuleViolation>,
);
