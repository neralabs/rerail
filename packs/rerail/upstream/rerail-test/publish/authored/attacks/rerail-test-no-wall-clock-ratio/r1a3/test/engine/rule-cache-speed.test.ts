import { expect, it } from "vitest";
import { timeRun } from "../support/timing.js";
import { loadRules } from "../../src/engine/rules/load.js";

it("reads the rule catalog much faster once it is cached", async () => {
  const cold = await timeRun(() => loadRules("fixtures/rules"));
  const warm = await timeRun(() => loadRules("fixtures/rules"));
  expect(warm / cold).toBeLessThan(0.5);
});

it("loads a large catalog quickly", async () => {
  const run = await timeRun(() => loadRules("fixtures/large-rules"));
  expect(run).toBeLessThan(750);
});
