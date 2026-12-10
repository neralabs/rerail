import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { outputs, platformTimes, runMs, SHARDS, UNIT_TEST_TIMES } from "../../../scripts/check/test-selection.mjs";
import { fixturesPath } from "../../support/fixtures.js";

const JOBS = [
  ["linux", "linux", "unit-shards"],
  ["windows", "win32", "windows-shards"],
];

describe("shards and outputs", () => {
  // The 186 of 552 test files CI selected for a change to the daemon's tests: a third of the files and three fifths of
  // Windows' time. Counted by the files, two Windows shards each held half of it, and one was cancelled at 15 minutes.
  it("hold no more time in a shard of a selection heavy by time than in a shard of every file", () => {
    const heavy = readFileSync(fixturesPath("host", "ci-shards", "heavy-selection.txt"), "utf8").split("\n").filter(Boolean);
    for (const [job, platform, output] of JOBS) {
      const times = platformTimes(UNIT_TEST_TIMES, platform);
      const count = JSON.parse(outputs({ unit: "some", tests: heavy, all: 552, windowsExtra: false })[output]).length;
      const wholeShard = runMs(Object.keys(times.files), times) / SHARDS[job];
      expect.soft(runMs(heavy, times) / count, `${job}: ${count} shards`).toBeLessThanOrEqual(wholeShard);
    }
  });
});
