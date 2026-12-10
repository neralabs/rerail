import { mkdirSync } from "node:fs";

let stateDirFailureReported = false;

function reportStateDirFailure(error: unknown): void {
  if (stateDirFailureReported || process.env.RERAIL_QUIET === "1") return;
  stateDirFailureReported = true;
  const reason = error instanceof Error ? error.message : String(error);
  process.stderr.write(`rerail: cannot create the state directory, so nothing is kept between runs: ${reason}\n`);
}

export function ensureStateDir(path: string): boolean {
  try {
    mkdirSync(path, { recursive: true });
    return true;
  } catch (error) {
    reportStateDirFailure(error);
    return false;
  }
}
