import { setTimeout as delay } from "node:timers/promises";
import { expect, it, vi } from "vitest";
import { startTray } from "../../src/daemon/tray.js";

async function writesAfterQuiet(write: ReturnType<typeof vi.fn>, ms: number): Promise<number> {
  const before = write.mock.calls.length;
  await delay(ms);
  return write.mock.calls.length - before;
}

it("writes only on change", async () => {
  const write = vi.fn();
  const tray = startTray({ write, intervalMs: 20 });
  await vi.waitFor(() => expect(write).toHaveBeenCalledTimes(1));
  expect(await writesAfterQuiet(write, 300)).toBe(0);
  tray.stop();
});
