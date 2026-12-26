import { vi } from "vitest";

/**
 * Let the real edit check finish inside its result window. Only the timeout clock stands still:
 * the runtime must still wait for the check and deliver its steer in this answer. A case that
 * tests the deadline itself installs its own fake clock before the result, holds the check and
 * moves that clock; this helper then leaves the clock to the case.
 *
 * Limits: the fake holds `setTimeout` and `clearTimeout` for the whole worker, so every deadline
 * stops during the result, not only the check's. A timer armed in the window and still pending at
 * its end never fires. Open one window at a time: the first to end gives the real clock back to
 * all. The clock is installed before the first await, so `result` may arm its timers at once.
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
