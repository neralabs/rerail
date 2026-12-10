import { readFileSync } from "node:fs";

export interface DaemonRecord {
  readonly pid: number;
  readonly startedAt: number;
}

let recordReadWarned = false;

/** Tells stderr, the first time only, that the daemon record could not be read. */
const noteRecordReadFailure = (failure: unknown): void => {
  if (!recordReadWarned) {
    recordReadWarned = true;
    const text = failure instanceof Error ? failure.message : String(failure);
    process.stderr.write(`rerail: the daemon record could not be read, so Rerail could not tell whether the recorded daemon is still running: ${text}\n`);
  }
};

/** The daemon record at `path`, or nothing when it cannot be read or parsed. */
export function readDaemonRecord(path: string): DaemonRecord | undefined {
  try {
    const parsed = JSON.parse(readFileSync(path, "utf8")) as Partial<DaemonRecord>;
    if (typeof parsed.pid !== "number" || typeof parsed.startedAt !== "number") {
      throw new Error(`the record at ${path} names no pid and start`);
    }
    return { pid: parsed.pid, startedAt: parsed.startedAt };
  } catch (error) {
    noteRecordReadFailure(error);
    return undefined;
  }
}
