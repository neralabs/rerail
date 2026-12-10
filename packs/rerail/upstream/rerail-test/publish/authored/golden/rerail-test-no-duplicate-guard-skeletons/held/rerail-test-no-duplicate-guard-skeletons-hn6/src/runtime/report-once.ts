/** Keys of failures already reported in this process. */
const reported = new Set<string>();

/**
 * Writes `message` and the error's reason to stderr the first time `key` is reported in this process, and does nothing
 * on later calls with the same key.
 */
export function reportOnce(key: string, message: string, error: unknown): void {
  if (reported.has(key)) return;
  reported.add(key);
  const reason = error instanceof Error ? error.message : String(error);
  process.stderr.write(`rerail: ${message}: ${reason}\n`);
}

/** Forgets every reported key; for tests. */
export function resetReportedForTests(): void {
  reported.clear();
}
