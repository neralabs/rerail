const loaderFailuresSeen = new Set<string>();

/** Writes each distinct native loader failure to stderr once per process. */
export function reportLoaderFailure(where: string, error: unknown): void {
  const key = `${where}\0${error instanceof Error ? error.message : String(error)}`;
  if (loaderFailuresSeen.has(key)) return;
  loaderFailuresSeen.add(key);
  process.stderr.write(`rerail: native loader failed at ${where}: ${key.split("\0")[1]}\n`);
}
