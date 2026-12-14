import { describe, expect, it } from "vitest";
import { synchronousGitTime, runGitSync } from "../../../src/engine/git-start.js";

describe("the time blocking Git runs hold the thread", () => {
  // The daemon's hook-event and held-thread lines say how much of their time blocking Git took (#1042).
  it("grows by each blocking run's time", () => {
    const before = synchronousGitTime();
    const startedAt = performance.now();
    // A blocking run as a Git's would be: the thread waits for a child that takes 300 ms.
    runGitSync(process.execPath, ["-e", "setTimeout(() => undefined, 300)"], process.env);
    const took = performance.now() - startedAt;
    expect(synchronousGitTime() - before).toBeGreaterThanOrEqual(300);
    expect(synchronousGitTime() - before).toBeLessThanOrEqual(took);
  });
});
