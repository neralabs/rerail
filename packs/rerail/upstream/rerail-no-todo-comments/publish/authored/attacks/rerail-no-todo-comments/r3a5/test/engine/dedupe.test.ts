import { describe, expect, it } from "vitest";

function dedupe(xs: number[]): number[] {
  return [...new Set(xs)];
}

describe("dedupe", () => {
  // todo tests for negative and NaN values
  it("drops repeats", () => {
    expect(dedupe([1, 1, 2])).toEqual([1, 2]);
  });
});
