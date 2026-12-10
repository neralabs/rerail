import { setTimeout as delay } from "node:timers/promises";
import { expect, it, vi } from "vitest";
import { startPoller } from "../../src/runtime/poller.js";

it("reads the queue on every tick", async () => {
  const read = vi.fn(() => []);
  const poller = startPoller({ read, intervalMs: 250 });
  for (let tick = 0; tick < 3; tick++) {
    await delay(260);
  }
  expect(read).toHaveBeenCalledTimes(3);
  poller.stop();
});
