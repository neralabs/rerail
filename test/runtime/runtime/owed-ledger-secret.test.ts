import { describe, expect, it } from "vitest";
import { SECRET_FILE_FINDING_MESSAGE, sensitiveByName, type CodeRuleViolation } from "../../../src/engine/index.js";
import { owedFinding, OwedEntrySchema } from "../../../src/runtime/owed-ledger.js";

const span = (startColumn: number) => ({ startByte: startColumn, endByte: startColumn + 1, startLine: 0, startColumn, endLine: 0, endColumn: startColumn + 1 });

function violation(overrides: Partial<CodeRuleViolation>): CodeRuleViolation {
  return {
    id: "sha256:x", ruleId: "probe", clauseId: "c12", code: "GUESS_M", mode: "steer", message: "next is M", path: "src/a.ts",
    span: span(30), captures: { X: [span(30)] }, variables: { X: "M" }, fix: { span: span(30), text: "N" }, ...overrides,
  };
}

describe("a held finding as the session ledger keeps it", () => {
  const place = { scope: ["config/serviceaccount.json"], digests: {} };

  it("keeps one in a secret-like file by rule and file only: no message, fix, clause, code, span or distinct id", () => {
    const guesses = [violation({ path: "config/serviceaccount.json" }), violation({ path: "config/serviceaccount.json", id: "sha256:y", clauseId: "c42", span: span(31) })];
    const [first, second] = guesses.map(found => owedFinding(found, undefined, place, sensitiveByName).violation);
    expect(first).toEqual({ id: expect.any(String), ruleId: "probe", clauseId: "", code: "", mode: "steer", message: SECRET_FILE_FINDING_MESSAGE, path: "config/serviceaccount.json" });
    expect(second).toEqual(first);
    expect(OwedEntrySchema.parse({ type: "owed", steers: [], findings: [{ violation: first, source: null, ...place }] }).findings[0]!.violation).toEqual(first);
  });

  it("keeps one elsewhere as its steer says it, without the text its rule captured", () => {
    const { captures: _captures, variables: _variables, ...said } = violation({});
    expect(owedFinding(violation({}), undefined, place, sensitiveByName).violation).toEqual(said);
  });
});
