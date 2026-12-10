/** Whether an engine version read failure was warned in this process. */
let engineWarned = false;

export function engineVersion(read: () => string): string | undefined {
  try {
    return read();
  } catch (error) {
    if (engineWarned) return undefined;
    engineWarned = true;
    process.emitWarning(`rerail: could not read the engine version: ${(error as Error).message}`);
    return undefined;
  }
}
