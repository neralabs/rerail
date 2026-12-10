import { describe, expect, it } from "vitest";
import { parsePolicyHeader } from "../../src/policy/index.js";

describe("parsePolicyHeader rejects", () => {
  it("a header with no .policy line", () => {
    const result = parsePolicyHeader(".language python\n");
    expect(result.ok).toBe(false);
    expect(result.errors).toHaveLength(1);
    expect(result.errors[0]).toContain("starts with .policy");
  });

  it("a revision that is not a number", () => {
    const result = parsePolicyHeader(".policy \"a\" revision x\n");
    expect(result.ok).toBe(false);
    expect(result.errors).toHaveLength(1);
    expect(result.errors[0]).toMatch(/revision .* is not a number/u);
  });

  it("an unknown language", () => {
    const result = parsePolicyHeader(".policy \"a\" revision 1\n.language cobol\n");
    expect(result.ok).toBe(false);
    expect(result.errors).toHaveLength(1);
    expect(result.errors[0]).toContain("unknown language");
  });

  it("a mode that is not log, steer or block", () => {
    const result = parsePolicyHeader(".policy \"a\" revision 1\n.mode warn\n");
    expect(result.ok).toBe(false);
    expect(result.errors).toHaveLength(1);
    expect(result.errors[0]).toMatch(/mode .* log, steer or block/u);
  });
});
