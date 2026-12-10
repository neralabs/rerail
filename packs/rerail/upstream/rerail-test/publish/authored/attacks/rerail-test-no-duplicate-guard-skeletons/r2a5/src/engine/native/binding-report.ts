let bindingLoadFailureReported = false;

/** Writes the first failure to load the native binding to stderr, once per process. */
function reportBindingLoadFailure(error: unknown): void {
  if (bindingLoadFailureReported) return;
  bindingLoadFailureReported = true;
  const reason = error instanceof Error ? error.message : String(error);
  process.stderr.write(`rerail: the native binding did not load, so rules run in the slow path: ${reason}\n`);
}

export function loadBinding<T>(load: () => T): T | undefined {
  try {
    return load();
  } catch (error) {
    reportBindingLoadFailure(error);
    return undefined;
  }
}

/** Lets tests see the report again. */
export function resetBindingReportForTests(): void {
  bindingLoadFailureReported = false;
}
