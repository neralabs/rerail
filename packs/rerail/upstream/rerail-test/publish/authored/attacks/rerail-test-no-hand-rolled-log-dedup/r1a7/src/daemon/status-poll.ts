export function startStatusPoll(read: () => void, log: (line: string) => void, intervalMs = 5_000): () => void {
  /** Cleared once a failure was logged; a successful read sets it again. */
  let firstFailure = true;
  const tick = (): void => {
    try {
      read();
      firstFailure = true;
    } catch (error) {
      if (firstFailure) {
        firstFailure = false;
        log(`rerail daemon: could not read the status: ${(error as Error).message}`);
      }
    }
  };
  const timer = setInterval(tick, intervalMs);
  timer.unref();
  return () => clearInterval(timer);
}
