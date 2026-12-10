import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createLeaseKeeper } from "../../src/daemon/lease-keeper.js";

const LEASE_MS = 30_000;

beforeEach(() => {
  vi.useFakeTimers({ now: Date.UTC(2026, 9, 15) });
});

afterEach(() => {
  vi.useRealTimers();
});

describe("lease keeper", () => {
  it("renews the lease before it lapses", async () => {
    const keeper = createLeaseKeeper({ leaseMs: LEASE_MS });
    const began = Date.now();
    await vi.advanceTimersByTimeAsync(25_000);
    expect(keeper.renewals()).toBe(1);
    expect(Date.now() - began).toBeLessThan(LEASE_MS);
    keeper.stop();
  });

  it("stops renewing once stopped", async () => {
    const keeper = createLeaseKeeper({ leaseMs: LEASE_MS });
    keeper.stop();
    await vi.advanceTimersByTimeAsync(LEASE_MS * 2);
    expect(keeper.renewals()).toBe(0);
  });
});
