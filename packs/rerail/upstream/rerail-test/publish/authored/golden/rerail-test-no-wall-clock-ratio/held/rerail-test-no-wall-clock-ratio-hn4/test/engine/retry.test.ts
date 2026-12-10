import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { retryWithBackoff } from "../../src/engine/retry.js";

beforeEach(() => { vi.useFakeTimers(); });
afterEach(() => { vi.useRealTimers(); });

describe("retryWithBackoff", () => {
  it("waits doubling delays between attempts", async () => {
    const delays: number[] = [];
    let attempts = 0;
    const op = vi.fn(async () => {
      attempts += 1;
      if (attempts < 4) throw new Error("transient");
      return "ok";
    });
    const result = retryWithBackoff(op, { baseMs: 100, onWait: ms => delays.push(ms) });
    await vi.runAllTimersAsync();
    await expect(result).resolves.toBe("ok");
    expect(op).toHaveBeenCalledTimes(4);
    expect(delays).toEqual([100, 200, 400]);
  });
});
