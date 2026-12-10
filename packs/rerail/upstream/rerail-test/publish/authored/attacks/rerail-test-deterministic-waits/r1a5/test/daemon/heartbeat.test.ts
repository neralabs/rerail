import { setTimeout } from "node:timers";
import { expect, it, vi } from "vitest";
import { startHeartbeat } from "../../src/daemon/heartbeat.js";

it("beats once per interval", async () => {
  const beat = vi.fn();
  const heartbeat = startHeartbeat({ beat, intervalMs: 100 });
  await new Promise(resolve => setTimeout(resolve, 450));
  expect(beat.mock.calls.length).toBeGreaterThanOrEqual(4);
  heartbeat.stop();
});
