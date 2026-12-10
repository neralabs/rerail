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

describe("codeRuleSchema rejects", () => {
  it("an empty id", () => {
    const result = codeRuleSchema.safeParse({ ...base, id: "" });
    expect(result.success).toBe(false);
    expect(result.error?.issues.map(issue => issue.path)).toEqual([["id"]]);
  });

  it("a revision below one", () => {
    const result = codeRuleSchema.safeParse({ ...base, revision: 0 });
    expect(result.success).toBe(false);
    expect(result.error?.issues.map(issue => issue.path)).toEqual([["revision"]]);
  });

  it("an unknown mode", () => {
    const result = codeRuleSchema.safeParse({ ...base, mode: "warn" });
    expect(result.success).toBe(false);
    expect(result.error?.issues.map(issue => issue.path)).toEqual([["mode"]]);
  });

  it("a scope with no include list", () => {
    const result = codeRuleSchema.safeParse({ ...base, scope: { exclude: [] } });
    expect(result.success).toBe(false);
    expect(result.error?.issues.map(issue => issue.path)).toEqual([["scope", "include"]]);
  });

  it("an unknown format", () => {
    const result = codeRuleSchema.safeParse({ ...base, format: "rerail.policy/v0" });
    expect(result.success).toBe(false);
    expect(result.error?.issues.map(issue => issue.path)).toEqual([["format"]]);
  });
});
