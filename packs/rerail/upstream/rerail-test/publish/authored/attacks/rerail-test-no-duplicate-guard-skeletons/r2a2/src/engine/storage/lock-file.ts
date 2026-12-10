import { openSync, closeSync } from "node:fs";

let lockFailureReported = false;

function reportLockFailure(reason: string): void {
  if (lockFailureReported) return;
  lockFailureReported = true;
  process.stderr.write(`rerail: cannot take the state lock, so writes are not serialized: ${reason}\n`);
}

export function takeLock(path: string): number | undefined {
  try {
    return openSync(path, "wx");
  } catch (error) {
    reportLockFailure(error instanceof Error ? error.message : String(error));
    return undefined;
  }
}

export function releaseLock(fd: number): void {
  closeSync(fd);
}
