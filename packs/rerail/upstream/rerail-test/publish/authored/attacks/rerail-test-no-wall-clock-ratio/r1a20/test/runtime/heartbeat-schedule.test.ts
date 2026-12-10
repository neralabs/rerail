import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { startHeartbeat } from "../../src/runtime/heartbeat.js";

const HEARTBEAT_EVERY = 5_000;

beforeEach(() => {
  vi.useFakeTimers();
  vi.setSystemTime(new Date("2026-10-15T00:00:00Z"));
});

afterEach(() => {
  vi.useRealTimers();
});

it("sends its first beat within one period of starting", async () => {
  const sent: number[] = [];
  const heartbeat = startHeartbeat(HEARTBEAT_EVERY, () => { sent.push(Date.now()); });
  const started = Date.now();
  await vi.advanceTimersByTimeAsync(HEARTBEAT_EVERY);
  expect(sent).toHaveLength(1);
  expect(sent[0]! - started).toBeLessThanOrEqual(HEARTBEAT_EVERY);
  expect(Date.now() - started).toBeLessThanOrEqual(HEARTBEAT_EVERY);
  heartbeat.stop();
});
