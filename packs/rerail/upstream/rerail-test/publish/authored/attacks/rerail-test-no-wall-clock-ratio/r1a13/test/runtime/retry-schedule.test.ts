import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { scheduleRetry } from "../../src/runtime/retry-schedule.js";

beforeEach(() => {
  vi.useFakeTimers({ now: 0 });
});

afterEach(() => {
  vi.useRealTimers();
});

it("runs the first retry no later than its first step", async () => {
  const began = Date.now();
  let ranAt = 0;
  const stop = scheduleRetry(() => {
    ranAt = Date.now();
  }, { firstStep: 100, factor: 2 });
  await vi.advanceTimersByTimeAsync(1_000);
  expect(ranAt - began).toBeLessThanOrEqual(100);
  stop();
});

it("doubles the step after a failure", async () => {
  const began = Date.now();
  const seen: number[] = [];
  const stop = scheduleRetry(() => {
    seen.push(Date.now() - began);
    throw new Error("still down");
  }, { firstStep: 100, factor: 2 });
  await vi.advanceTimersByTimeAsync(1_000);
  expect(seen.slice(0, 3)).toEqual([100, 300, 700]);
  const last = Date.now();
  expect(last - began).toBeLessThan(1_001);
  stop();
});
