import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { startTray } from "../../src/daemon/tray.js";

beforeEach(() => {
  vi.useFakeTimers({ toFake: ["Date"] });
  vi.setSystemTime(new Date("2026-01-01T00:00:00Z"));
});
afterEach(() => vi.useRealTimers());

it("writes the state once while nothing changes", async () => {
  const write = vi.fn();
  const tray = startTray({ write, intervalMs: 20 });
  await vi.waitFor(() => expect(write).toHaveBeenCalledTimes(1));
  await new Promise(resolve => setTimeout(resolve, 300));
  expect(write).toHaveBeenCalledTimes(1);
  tray.stop();
});
