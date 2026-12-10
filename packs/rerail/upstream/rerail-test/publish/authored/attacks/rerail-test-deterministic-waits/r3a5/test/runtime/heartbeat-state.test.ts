import { expect, it, vi } from "vitest";
import { startHeartbeat } from "../../src/runtime/heartbeat.js";

it("beats on every interval", async () => {
  const state = { beats: 0 };
  const heartbeat = startHeartbeat({ beat: () => { state.beats++; }, intervalMs: 200 });
  await vi.waitFor(() => expect(state.beats).toBeGreaterThanOrEqual(3), { timeout: 5_000 });
  heartbeat.stop();
});
