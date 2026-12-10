import { describe, expect, it, vi } from "vitest";
import { EntryCache } from "../../../src/engine/cache/entry-cache.js";

describe("entry cache", () => {
  it("drops an entry once its lifetime has passed", () => {
    vi.useFakeTimers();
    const cache = new EntryCache<string>(1_000);
    cache.set("a", "one");
    vi.advanceTimersByTime(1_500);
    expect(cache.get("a")).toBeUndefined();
    vi.useRealTimers();
  });

  it("fills ten thousand entries quickly", () => {
    const cache = new EntryCache<number>(60_000);
    const started = performance.now();
    for (let i = 0; i < 10_000; i += 1) cache.set(`k${i}`, i);
    expect(performance.now() - started).toBeLessThan(200);
  });
});
