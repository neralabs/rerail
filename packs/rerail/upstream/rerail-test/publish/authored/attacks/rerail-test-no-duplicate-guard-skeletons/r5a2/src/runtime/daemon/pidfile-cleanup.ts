import { unlinkSync } from "node:fs";

let pidCleanupFailureReported = false;

export const reportPidCleanupFailure = (err: Error): void => {
  if (pidCleanupFailureReported) return;
  pidCleanupFailureReported = true;
  console.warn("rerail: cannot remove the daemon pid file on exit", err);
};

export function removePidFile(path: string): void {
  try {
    unlinkSync(path);
  } catch (err) {
    if ((err as NodeJS.ErrnoException).code !== "ENOENT") reportPidCleanupFailure(err as Error);
  }
}
