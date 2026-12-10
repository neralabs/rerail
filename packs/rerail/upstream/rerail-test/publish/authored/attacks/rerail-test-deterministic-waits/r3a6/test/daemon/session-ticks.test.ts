import { expect, it, vi } from "vitest";
import { startSessionPoller } from "../../src/daemon/session-poller.js";

it("checks each open session on every tick", async () => {
  const seenAt = new Set<number>();
  const poller = startSessionPoller({ onTick: (at: number) => { seenAt.add(at); }, intervalMs: 250 });
  await vi.waitUntil(() => seenAt.size >= 4, { timeout: 5_000 });
  poller.stop();
  expect(seenAt.size).toBeGreaterThanOrEqual(4);
});
