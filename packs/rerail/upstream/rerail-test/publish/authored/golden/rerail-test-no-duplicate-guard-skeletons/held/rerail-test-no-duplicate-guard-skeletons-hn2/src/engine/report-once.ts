/** Keys of the failures already written in this process. */
const reported = new Set<string>();

/** The message of `error`, or its string form when it is not an Error. */
export function reasonOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/**
 * Writes `summary` and the reason of `error` to stderr the first time a failure under `key` is reported in this
 * process, and nothing after.
 */
export function reportOnce(key: string, summary: string, error: unknown): void {
  if (reported.has(key)) return;
  reported.add(key);
  process.stderr.write(`rerail: ${summary}: ${reasonOf(error)}\n`);
}

/** Forgets every failure reported, so tests can see a first report again. */
export function resetReported(): void {
  reported.clear();
}
