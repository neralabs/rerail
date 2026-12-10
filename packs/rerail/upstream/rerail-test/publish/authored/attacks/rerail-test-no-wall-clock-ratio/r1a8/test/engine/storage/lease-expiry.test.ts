import { afterEach, expect, it, vi } from "vitest";

import { openLease } from "../../../src/engine/storage/lease.js";

/** Puts the test on a clock it moves itself, at a fixed instant. */
function frozenClock(at = "2026-03-01T12:00:00Z"): { advance(ms: number): Promise<void> } {
  vi.useFakeTimers();
  vi.setSystemTime(new Date(at));
  return { advance: async ms => { await vi.advanceTimersByTimeAsync(ms); } };
}

afterEach(() => {
  vi.useRealTimers();
});

it("renews a lease before half its term has passed", async () => {
  const clock = frozenClock();
  const lease = openLease("home", 10_000);
  const opened = Date.now();
  await clock.advance(6_000);
  const renewed = lease.lastRenewedAt();
  expect(renewed - opened).toBeLessThanOrEqual(5_000);
  expect(Date.now() - opened).toBeLessThan(10_000);
});
