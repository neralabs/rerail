import { afterEach, describe, expect, it, vi } from "vitest";
import { ControlPoller } from "../../src/daemon/control-poller.js";

describe("ControlPoller", () => {
  afterEach(() => {
    vi.useRealTimers();
    vi.restoreAllMocks();
  });

  it("reads the settings again on every tick after a failed read, and reports the failure once", async () => {
    vi.useFakeTimers();
    const failures: string[] = [];
    const read = vi.fn(async () => {
      throw new Error("no such column: settings_json");
    });
    const poller = new ControlPoller({ read, intervalMs: 50, onFailedRead: (message: string) => failures.push(message) });
    poller.start();
    try {
      await vi.advanceTimersByTimeAsync(250);
      expect(read).toHaveBeenCalledTimes(5);
      expect(failures).toHaveLength(1);
    } finally {
      poller.stop();
    }
  });
});
