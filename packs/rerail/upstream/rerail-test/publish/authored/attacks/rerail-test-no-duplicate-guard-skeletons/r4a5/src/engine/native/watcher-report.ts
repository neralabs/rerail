let watcherFailureReportedAt: number | undefined;

function reportWatcherFailure(error: unknown): void {
  if (watcherFailureReportedAt !== undefined) return;
  watcherFailureReportedAt = Date.now();
  const reason = error instanceof Error ? error.message : String(error);
  process.stderr.write(`rerail: the file watcher failed, so edits are found by polling: ${reason}\n`);
}

export function startWatcher(start: () => void): boolean {
  try {
    start();
    return true;
  } catch (error) {
    reportWatcherFailure(error);
    return false;
  }
}

export function watcherFailedAt(): number | undefined {
  return watcherFailureReportedAt;
}
