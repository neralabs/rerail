import { describe, expect, it } from "vitest";

function merge(a: string[], b: string[]): string[] {
  return [...new Set([...a, ...b])];
}

describe("merge", () => {
  // TODO tests for empty and duplicate-only inputs
  it("keeps the first occurrence", () => {
    expect(merge(["a", "b"], ["b", "c"])).toEqual(["a", "b", "c"]);
  });
});
