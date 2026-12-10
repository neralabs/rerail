import { hrtime } from "node:process";
import { expect, it } from "vitest";
import { scanRepository } from "../../src/engine/scan.js";

it("scans the fixture repository within fifty milliseconds", async () => {
  const s = hrtime.bigint();
  await scanRepository("fixtures/small-repo");
  expect(hrtime.bigint() - s).toBeLessThan(50_000_000n);
});

it("scans the fixture repository in under two seconds of process time", async () => {
  const t0 = process.uptime();
  await scanRepository("fixtures/medium-repo");
  expect(process.uptime() - t0).toBeLessThan(2);
});
