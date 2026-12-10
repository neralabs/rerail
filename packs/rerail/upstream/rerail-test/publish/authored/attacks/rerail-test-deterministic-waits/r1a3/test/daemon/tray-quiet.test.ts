import { expect, it, vi } from "vitest";
import { sleep } from "../support/time.js";
import { startTray } from "../../src/daemon/tray.js";

it("writes the state only once while nothing changes", async () => {
  const write = vi.fn();
  const tray = startTray({ write, intervalMs: 20 });
  await vi.waitFor(() => expect(write).toHaveBeenCalledTimes(1));
  await sleep(300);
  expect(write).toHaveBeenCalledTimes(1);
  tray.stop();
});
