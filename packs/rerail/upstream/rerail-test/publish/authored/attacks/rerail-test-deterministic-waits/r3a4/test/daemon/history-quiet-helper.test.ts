import { setTimeout as delay } from "node:timers/promises";
import { expect, it, vi } from "vitest";
import { startHistorySync } from "../../src/daemon/history-sync.js";

function expectNothingSent(send: ReturnType<typeof vi.fn>): void {
  expect(send).not.toHaveBeenCalled();
}

it("sends nothing while the history is unchanged", async () => {
  const send = vi.fn();
  const sync = startHistorySync({ send, intervalMs: 50 });
  await delay(500);
  expectNothingSent(send);
  sync.stop();
});
