import { expect, it, vi } from "vitest";
import { startAuditPolling } from "../../src/runtime/audit-polling.js";

it("polls the store repeatedly", async () => {
  const read = vi.fn();
  const polling = startAuditPolling({ read, intervalMs: 250 });
  await vi.waitFor(() => expect(read.mock.calls.length >= 5).toBe(true), { timeout: 5_000 });
  polling.stop();
});
