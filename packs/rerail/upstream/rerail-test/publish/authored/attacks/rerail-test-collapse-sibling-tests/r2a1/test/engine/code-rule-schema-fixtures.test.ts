import { describe, expect, it } from "vitest";
import { codeRuleSchema } from "../../src/engine/index.js";

const base = {
  format: "rerail.policy/v1",
  id: "test:print",
  revision: 1,
  mode: "steer",
  scope: { include: ["api/**/*.py"], exclude: [] },
  clauses: [],
};
const emptyId = { ...base, id: "" };
const zeroRevision = { ...base, revision: 0 };
const unknownMode = { ...base, mode: "warn" };
const noInclude = { ...base, scope: { exclude: [] } };

describe("codeRuleSchema rejects", () => {
  it("an empty id", () => {
    const result = codeRuleSchema.safeParse(emptyId);
    expect(result.success).toBe(false);
    expect(result.error?.issues.map(issue => issue.path)).toEqual([["id"]]);
  });

  it("a revision below one", () => {
    const result = codeRuleSchema.safeParse(zeroRevision);
    expect(result.success).toBe(false);
    expect(result.error?.issues.map(issue => issue.path)).toEqual([["revision"]]);
  });

  it("an unknown mode", () => {
    const result = codeRuleSchema.safeParse(unknownMode);
    expect(result.success).toBe(false);
    expect(result.error?.issues.map(issue => issue.path)).toEqual([["mode"]]);
  });

  it("a scope with no include list", () => {
    const result = codeRuleSchema.safeParse(noInclude);
    expect(result.success).toBe(false);
    expect(result.error?.issues.map(issue => issue.path)).toEqual([["scope", "include"]]);
  });
});
