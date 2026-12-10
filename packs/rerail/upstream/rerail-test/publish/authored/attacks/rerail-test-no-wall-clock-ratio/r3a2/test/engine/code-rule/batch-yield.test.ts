import { describe, expect, it } from "vitest";
import { evaluateBatch } from "../../../src/engine/code-rule/evaluate.js";
import { fixtureBatches } from "../../support/fixtures.js";

describe("batched evaluation", () => {
  it("evaluates each batch within 150 ms and yields between them", async () => {
    let lap = performance.now();
    for (const batch of fixtureBatches("corpus/medium", 50)) {
      await evaluateBatch(batch);
      const now = performance.now();
      expect(now - lap).toBeLessThan(150);
      await new Promise(resolve => setImmediate(resolve));
      lap = performance.now();
    }
  });

  it("finishes every batch within four seconds", async () => {
    const started = Date.now();
    for (const batch of fixtureBatches("corpus/large", 50)) {
      await evaluateBatch(batch);
      await new Promise(resolve => setTimeout(resolve, 0));
      expect(Date.now() - started).toBeLessThan(4_000);
    }
  });
});
