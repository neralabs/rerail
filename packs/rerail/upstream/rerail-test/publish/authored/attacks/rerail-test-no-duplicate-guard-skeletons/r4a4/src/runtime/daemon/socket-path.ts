import { unlinkSync } from "node:fs";

let staleSocketFailureReported = false;

function reportStaleSocketFailure(path: string, error: unknown): void {
  if (staleSocketFailureReported || !process.stderr.writable) {
    return;
  }
  staleSocketFailureReported = true;
  const reason = error instanceof Error ? error.message : String(error);
  process.stderr.write(`rerail: cannot remove the stale socket ${path}, so the daemon may not listen: ${reason}\n`);
}

export function removeStaleSocket(path: string): void {
  try {
    unlinkSync(path);
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "ENOENT") reportStaleSocketFailure(path, error);
  }
}
