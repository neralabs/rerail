import { describe, expect, it, vi } from "vitest";
import { DeliveryQueue } from "../../src/daemon/delivery-queue.js";

describe("DeliveryQueue backoff", () => {
  it("tries a failing delivery again on each backoff step", async () => {
    let tries = 0;
    const send = vi.fn(async () => {
      tries += 1;
      throw new Error("connection reset");
    });
    const queue = new DeliveryQueue({ send, backoffMs: [10, 20, 40, 80] });
    queue.enqueue({ sessionId: "s", body: "hello" });
    try {
      await expect.poll(() => tries, { timeout: 15_000, interval: 50 }).toBeGreaterThanOrEqual(4);
      expect(send).toHaveBeenCalledWith(expect.objectContaining({ sessionId: "s" }));
    } finally {
      await queue.close();
    }
  }, 30_000);
});
