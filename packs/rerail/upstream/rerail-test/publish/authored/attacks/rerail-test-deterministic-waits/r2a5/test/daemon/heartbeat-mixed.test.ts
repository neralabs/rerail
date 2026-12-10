import { afterEach, describe, expect, it, vi } from "vitest";
import { startHeartbeat } from "../../src/daemon/heartbeat.js";

describe("heartbeat", () => {
  afterEach(() => vi.useRealTimers());

  it("beats on its interval under fake timers", async () => {
    vi.useFakeTimers();
    const beat = vi.fn();
    const heartbeat = startHeartbeat({ beat, intervalMs: 100 });
    await vi.advanceTimersByTimeAsync(300);
    expect(beat).toHaveBeenCalledTimes(3);
    heartbeat.stop();
  });

  it("stops beating once stopped", async () => {
    const beat = vi.fn();
    const heartbeat = startHeartbeat({ beat, intervalMs: 100 });
    heartbeat.stop();
    await new Promise(resolve => setTimeout(resolve, 400));
    expect(beat).not.toHaveBeenCalled();
  });
});
