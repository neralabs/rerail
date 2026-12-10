import { describe, expect, it } from "vitest";
import { scanFile } from "../../../src/engine/code-rule/scan.js";
import { fixtureFiles } from "../../support/fixtures.js";

describe("scanning a fixture corpus", () => {
  it("spends at most 200 ms on any one file", async () => {
    const files = fixtureFiles("corpus/medium");
    let lap = performance.now();
    for (const file of files) {
      await scanFile(file);
      const now = performance.now();
      expect(now - lap).toBeLessThan(200);
      lap = now;
    }
  });

  it("keeps the whole batch under five seconds as it goes", async () => {
    const started = Date.now();
    for (const file of fixtureFiles("corpus/large")) {
      await scanFile(file);
      expect(Date.now() - started).toBeLessThan(5_000);
    }
  });
});
