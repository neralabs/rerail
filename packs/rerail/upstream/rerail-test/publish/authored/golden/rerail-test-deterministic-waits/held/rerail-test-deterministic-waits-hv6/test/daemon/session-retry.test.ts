import { describe, expect, it, vi } from "vitest";
import { SessionRetrier } from "../../src/daemon/session-retry.js";

function tick(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

describe("SessionRetrier", () => {
  it("keeps retrying a session whose start failed until it is stopped", async () => {
    const attempts: number[] = [];
    const start = vi.fn(async () => {
      attempts.push(Date.now());
      throw new Error("database is locked");
    });
    const retrier = new SessionRetrier({ start, delayMs: 20 });
    retrier.begin();
    try {
      const deadline = Date.now() + 10_000;
      while (attempts.length < 3 && Date.now() < deadline) {
        await tick(25);
      }
      expect(attempts.length).toBeGreaterThanOrEqual(3);
    } finally {
      retrier.stop();
    }
  }, 15_000);
});
