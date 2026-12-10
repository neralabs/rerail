import { expect, it, vi } from "vitest";
import { startPoller } from "../../src/runtime/poller.js";

async function readsInHalfASecond(): Promise<number> {
  const read = vi.fn(() => []);
  const poller = startPoller({ read, intervalMs: 100 });
  await new Promise(resolve => setTimeout(resolve, 450));
  poller.stop();
  return read.mock.calls.length;
}

it("reads about once per interval", async () => {
  expect(await readsInHalfASecond()).toBe(4);
});
