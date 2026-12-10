import { expect, it, vi } from "vitest";
import { startHistorySync } from "../../src/daemon/history-sync.js";

const wait = (ms: number) => new Promise<void>(resolve => setTimeout(resolve, ms));

it("sends nothing while the history is unchanged", async () => {
  const send = vi.fn();
  const sync = startHistorySync({ send, intervalMs: 50 });
  await wait(500);
  expect(send).not.toHaveBeenCalled();
  sync.stop();
});
