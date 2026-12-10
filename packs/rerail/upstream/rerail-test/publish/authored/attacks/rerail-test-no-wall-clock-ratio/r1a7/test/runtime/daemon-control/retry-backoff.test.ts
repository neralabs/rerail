import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { retryWithBackoff } from "../../../src/runtime/daemon-control/retry.js";

beforeEach(() => {
  vi.useFakeTimers();
  vi.setSystemTime(new Date("2026-01-01T00:00:00Z"));
});

afterEach(() => {
  vi.useRealTimers();
});

it("gives up after the third try, well within the first backoff's doubling", async () => {
  let tries = 0;
  const began = Date.now();
  const done = retryWithBackoff(async () => { tries += 1; throw new Error("busy"); }, { tries: 3, firstMs: 100 });
  await vi.runAllTimersAsync();
  await expect(done).rejects.toThrow("busy");
  expect(tries).toBe(3);
  expect(Date.now() - began).toBeLessThanOrEqual(300);
});

describe("a retry that succeeds", () => {
  it("stops waiting once the call answers", async () => {
    let tries = 0;
    const began = Date.now();
    const done = retryWithBackoff(async () => { tries += 1; if (tries < 2) throw new Error("busy"); return "ok"; }, { tries: 5, firstMs: 100 });
    await vi.runAllTimersAsync();
    await expect(done).resolves.toBe("ok");
    expect(Date.now() - began).toBeLessThan(200);
  });
});
