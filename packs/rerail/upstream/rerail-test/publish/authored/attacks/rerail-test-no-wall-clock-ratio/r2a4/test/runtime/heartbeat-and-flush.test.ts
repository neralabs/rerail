import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { Heartbeat } from "../../src/runtime/heartbeat.js";
import { flushHistory } from "../../src/runtime/history.js";

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

describe("heartbeat", () => {
  it("beats every second", () => {
    const beats: number[] = [];
    const heart = new Heartbeat(1_000, () => beats.push(Date.now()));
    vi.advanceTimersByTime(3_000);
    heart.stop();
    expect(beats).toHaveLength(3);
  });
});

describe("history flush on the real clock", () => {
  beforeEach(() => {
    vi.useRealTimers();
  });

  it("flushes a thousand events quickly", async () => {
    const started = performance.now();
    await flushHistory(Array.from({ length: 1_000 }, (_, i) => ({ id: i })));
    expect(performance.now() - started).toBeLessThan(300);
  });
});
