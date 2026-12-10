import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { startTray } from "../../src/daemon/tray.js";

beforeEach(() => {
  vi.useFakeTimers();
});
afterEach(() => {
  vi.useRealTimers();
});

it("shows the running state while a slow update runs", async () => {
  const labels: string[] = [];
  const tray = startTray({
    intervalMs: 1_000,
    send: (line: string) => labels.push(line),
    runUpdate: async () => {
      await new Promise(resolve => setTimeout(resolve, 2_000));
      return 0;
    },
  });
  tray.click("update");
  await vi.advanceTimersByTimeAsync(1_000);
  expect(labels.at(-1)).toContain("Updating");
  await vi.advanceTimersByTimeAsync(2_000);
  expect(labels.at(-1)).toContain("Updated");
  tray.stop();
});
