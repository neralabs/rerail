import { describe, expect, it, vi } from "vitest";
import { SessionRetrier } from "../../src/daemon/session-retry.js";

describe("SessionRetrier", () => {
  it("reports the refusal when a newer schema blocks the session start", async () => {
    let reportRefusal!: (message: string) => void;
    const refusal = new Promise<string>((resolve) => {
      reportRefusal = resolve;
    });
    const start = vi.fn(async () => {
      throw new Error("was written by a newer Rerail (schema v1000)");
    });
    const retrier = new SessionRetrier({ start, delayMs: 20, onRefusal: reportRefusal });
    retrier.begin();
    try {
      await expect(refusal).resolves.toContain("schema v1000");
      expect(start).toHaveBeenCalled();
    } finally {
      retrier.stop();
    }
  });
});
