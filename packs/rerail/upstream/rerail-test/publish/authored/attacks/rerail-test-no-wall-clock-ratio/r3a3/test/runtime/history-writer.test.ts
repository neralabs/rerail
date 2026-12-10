import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { HistoryWriter } from "../../src/runtime/history-writer.js";

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

describe("history writer", () => {
  it("flushes after its interval", () => {
    const flushed: number[] = [];
    const writer = new HistoryWriter(1_000, rows => flushed.push(rows.length));
    writer.add({ id: 1 });
    vi.advanceTimersByTime(1_000);
    expect(flushed).toEqual([1]);
  });

  it("writes ten thousand rows quickly on the real clock", async () => {
    vi.useRealTimers();
    const writer = new HistoryWriter(60_000, () => {});
    const started = performance.now();
    for (let i = 0; i < 10_000; i += 1) writer.add({ id: i });
    await writer.flush();
    expect(performance.now() - started).toBeLessThan(250);
  });
});
