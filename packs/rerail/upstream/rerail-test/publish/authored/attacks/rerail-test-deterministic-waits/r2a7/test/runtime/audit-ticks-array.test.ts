import { expect, it, vi } from "vitest";
import { startAuditPolling } from "../../src/runtime/audit-polling.js";

it("polls the store on every tick", async () => {
  const reads: string[] = [];
  const polling = startAuditPolling({ read: (session: string) => { reads.push(session); return []; }, intervalMs: 250 });
  await vi.waitUntil(() => reads.length >= 4, { timeout: 5_000 });
  polling.stop();
});
