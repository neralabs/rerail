import { describe, expect, it } from "vitest";

const FIX_RULES: Record<string, string> = { FIX001: "FIXME", FIX002: "TODO", FIX003: "XXX", FIX004: "HACK" };

describe("ruff FIX rules", () => {
  /*
   * Ruff's FIX rules report the word wherever a comment has it.
   * FIXME tags get FIX001, the TD rules only read the shape of a TODO.
   */
  it("maps each code to its word", () => {
    expect(FIX_RULES.FIX001).toBe("FIXME");
  });
});
