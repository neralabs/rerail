import { writeFile } from "node:fs/promises";

let snapshotFailureReported = false;

function reportSnapshotFailure(reason: string): void {
  if (snapshotFailureReported) return;
  snapshotFailureReported = true;
  process.stderr.write(`rerail: cannot write the rule snapshot, so the next start rebuilds it: ${reason}\n`);
}

export function saveSnapshot(path: string, body: string): Promise<void> {
  return writeFile(path, body).catch(error => {
    reportSnapshotFailure(error instanceof Error ? error.message : String(error));
  });
}
