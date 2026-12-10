import { describe, expect, it } from "vitest";
import { hrtime } from "node:process";
import { findCandidates } from "../../src/review/candidates.js";

function measureMs(run: () => void): number {
  const t0 = hrtime.bigint();
  run();
  return Number(hrtime.bigint() - t0) / 1e6;
}

function buildSource(lines: number): string {
  const out: string[] = [];
  for (let i = 0; i < lines; i++) {
    out.push(`const value${i} = compute(${i}); // note ${i}`);
  }
  return out.join("\n");
}

describe("findCandidates scaling", () => {
  it("grows roughly linearly with input size", () => {
    const small = buildSource(5_000);
    const large = buildSource(40_000);
    findCandidates(small);
    const smallCost = measureMs(() => findCandidates(small));
    const largeCost = measureMs(() => findCandidates(large));
    const ratio = largeCost / Math.max(smallCost, 0.1);
    expect(ratio).toBeLessThan(16);
  });
});
