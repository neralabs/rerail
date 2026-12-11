import { describe, expect, it } from "vitest";

const FIX_CODES: Record<string, string> = { FIX001: "FIXME", FIX002: "TODO", FIX003: "XXX" };

describe("ruff FIX003", () => {
  // XXX counts too: ruff reports it under its own code, apart from FIXME.
  it("has its own code", () => {
    expect(FIX_CODES.FIX003).toBe("XXX");
  });
});
