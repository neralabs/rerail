import { readFileSync } from "node:fs";

let historyReadFailureReported = false;

export function reportHistoryReadFailure(error: unknown): void {
  if (historyReadFailureReported) return;
  historyReadFailureReported = true;
  console.error("rerail: cannot read the edit history, so earlier findings are not shown:", error);
}

export function readHistory(path: string): string[] {
  try {
    return readFileSync(path, "utf8").split("\n").filter(line => line.length > 0);
  } catch (error) {
    reportHistoryReadFailure(error);
    return [];
  }
}
