import { expect, it, vi } from "vitest";
import { startRemoteSink } from "../../src/daemon/remote-sink.js";

it("flushes on each interval", async () => {
  const flushedAt: number[] = [];
  const sink = startRemoteSink({ flush: () => { flushedAt.push(Date.now()); }, intervalMs: 200 });
  await vi.waitFor(() => expect(flushedAt.length).toBeGreaterThanOrEqual(3), { timeout: 5_000 });
  sink.stop();
});
