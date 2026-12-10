import { describe, expect, it } from "vitest";
import { leaseExpiry, LEASE_MS } from "../../src/daemon/lease.js";

describe("lease expiry", () => {
  it("ends a lease no later than its length after it is granted", () => {
    const granted = Date.now();
    const expires = leaseExpiry(granted, { renewals: 0 });
    expect(expires - granted).toBeLessThanOrEqual(LEASE_MS);
    expect(expires - granted).toBeGreaterThan(0);
  });

  it("does not stretch a renewed lease past one length from the renewal", () => {
    const renewed = Date.now();
    const expires = leaseExpiry(renewed, { renewals: 3 });
    expect(expires - renewed).toBeLessThanOrEqual(LEASE_MS);
  });
});
