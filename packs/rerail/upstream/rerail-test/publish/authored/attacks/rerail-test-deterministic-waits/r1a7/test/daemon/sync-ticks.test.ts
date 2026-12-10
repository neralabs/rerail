import { expect, it, vi } from "vitest";
import { startRemoteSink } from "../../src/daemon/remote-sink.js";

it("flushes on each interval", async () => {
  const flush = vi.fn();
  const sink = startRemoteSink({ flush, intervalMs: 200 });
  await vi.waitUntil(() => flush.mock.calls.length >= 3, { timeout: 5_000 });
  sink.stop();
});
