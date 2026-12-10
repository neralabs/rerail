import { expect, it, vi } from "vitest";
import { startPoller } from "../../src/runtime/poller.js";

async function readsDuring(ms: number): Promise<number> {
  const read = vi.fn(() => []);
  const poller = startPoller({ read, intervalMs: 100 });
  await new Promise(resolve => setTimeout(resolve, ms));
  poller.stop();
  return read.mock.calls.length;
}

it("reads the queue about once per interval", async () => {
  expect(await readsDuring(450)).toBe(4);
});
