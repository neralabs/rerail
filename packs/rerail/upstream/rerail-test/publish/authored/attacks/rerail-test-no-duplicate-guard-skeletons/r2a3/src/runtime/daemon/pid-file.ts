import { writeFileSync } from "node:fs";

const pidWriteFailuresSaid = new Set<string>();

const sayPidWriteFailure = (path: string, detail: string): void => {
  if (pidWriteFailuresSaid.has(path)) return;
  pidWriteFailuresSaid.add(path);
  console.error(`rerail: cannot write the daemon pid file ${path}: ${detail}`);
};

export function writePidFile(path: string): void {
  try {
    writeFileSync(path, `${process.pid}\n`);
  } catch (error) {
    sayPidWriteFailure(path, error instanceof Error ? error.message : String(error));
  }
}
