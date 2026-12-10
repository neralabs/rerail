import { describe, expect, it } from "vitest";
import { parseRuleId } from "../../src/engine/index.js";

describe("parseRuleId rejects", () => {
  it.each([
    ["", "is empty"],
    ["python print", "has spaces"],
    [":print", "has no pack"],
  ])("%j", (input, said) => {
    const result = parseRuleId(input);
    expect(result.ok).toBe(false);
    expect(result.error).toContain(said);
  });

  it("a pack with no rule name after the colon", () => {
    const result = parseRuleId("python:");
    expect(result.ok).toBe(false);
    expect(result.error).toContain("has no name");
  });
});
