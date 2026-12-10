import { setTimeout as delay } from "node:timers/promises";
import { expect, it, vi } from "vitest";
import { LOCK_PAST_STOP_WAIT_MS } from "./support/service-stop-helpers.js";
import { startLockWatcher } from "../../../src/runtime/merge-assist/lock-watcher.js";

it("does not retake the lock after stop", async () => {
  const take = vi.fn();
  const watcher = startLockWatcher({ take, intervalMs: 250 });
  watcher.stop();
  await delay(LOCK_PAST_STOP_WAIT_MS);
  expect(take).not.toHaveBeenCalled();
});
