/** How long a window of poll failures runs before its count is written. */
export const POLL_FAILURE_WINDOW_MS = 60_000;

interface FailureWindow {
  openedAt: number;
  count: number;
  last: string;
}

let window: FailureWindow | undefined;

/**
 * Counts a failed poll of the daemon; when a window of {@link POLL_FAILURE_WINDOW_MS} has passed since the first
 * failure counted, writes how many failed and the last reason, and starts counting again.
 */
export function countPollFailure(error: unknown, now: number = Date.now()): void {
  const last = error instanceof Error ? error.message : String(error);
  if (window === undefined) {
    window = { openedAt: now, count: 1, last };
    return;
  }
  window.count += 1;
  window.last = last;
  if (now - window.openedAt < POLL_FAILURE_WINDOW_MS) return;
  process.stderr.write(`rerail: ${window.count} polls of the daemon failed in the last minute; the last: ${window.last}\n`);
  window = undefined;
}
