import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { FlushScheduler } from "../../src/runtime/flush-scheduler.js";

beforeEach(() => {
  vi.useFakeTimers();
});
afterEach(() => {
  vi.useRealTimers();
});

describe("FlushScheduler", () => {
  it("does not flush again inside the quiet window", async () => {
    const flushed: number[] = [];
    const scheduler = new FlushScheduler({ quietMs: 200, flush: batch => { flushed.push(batch.length); } });

    scheduler.enqueue({ id: 1 });
    scheduler.enqueue({ id: 2 });
    await vi.advanceTimersByTimeAsync(199);
    expect(flushed).toEqual([]);

    await vi.advanceTimersByTimeAsync(1);
    expect(flushed).toEqual([2]);
    scheduler.stop();
  });
});
