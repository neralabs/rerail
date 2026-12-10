import { expect, it, vi } from "vitest";
import { startFlusher } from "../../src/runtime/flusher.js";

const MIN_FLUSHES = 3;

it("flushes repeatedly", async () => {
  const flush = vi.fn();
  const flusher = startFlusher({ flush, intervalMs: 150 });
  await vi.waitFor(() => expect(flush.mock.calls.length).toBeGreaterThanOrEqual(MIN_FLUSHES), { timeout: 5_000 });
  flusher.stop();
});
