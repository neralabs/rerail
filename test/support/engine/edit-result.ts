import { vi } from "vitest";

/**
 * Let the real edit check finish inside its result window. Only the timeout clock stands still:
 * the runtime must still wait for the check and deliver its steer in this answer. A case that
 * tests the deadline itself holds the check and moves this clock, or one of its own.
 */
export async function inResultWindow<T>(result: () => Promise<T>): Promise<T> {
  if (vi.isFakeTimers()) return await result();
  vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
  try {
    return await result();
  } finally {
    vi.useRealTimers();
  }
}
