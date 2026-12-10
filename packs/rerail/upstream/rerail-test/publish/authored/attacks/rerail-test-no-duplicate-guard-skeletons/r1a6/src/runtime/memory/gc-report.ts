import { writeSync } from "node:fs";

let gcObserverFailureReported = false;

function reportGcObserverFailure(error: unknown): void {
  if (gcObserverFailureReported) return;
  gcObserverFailureReported = true;
  const reason = error instanceof Error ? error.message : String(error);
  writeSync(2, `rerail: cannot observe garbage collection: ${reason}\n`);
}

export function observeGc(start: () => void): void {
  try {
    start();
  } catch (error) {
    reportGcObserverFailure(error);
  }
}
