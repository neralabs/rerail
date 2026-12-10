import { mkdirSync } from "node:fs";
import { join } from "node:path";

const STATE_DIR = join(process.env.RERAIL_HOME ?? ".rerail", "state");

/** Whether the state directory was made in this process. */
let stateDirReady = false;

/** Makes the state directory the first time anything stores into it, and says where it is. */
export function ensureStateDir(): string {
  if (!stateDirReady) {
    stateDirReady = true;
    mkdirSync(STATE_DIR, { recursive: true });
    if (process.env.RERAIL_DEBUG) process.stderr.write(`rerail: state in ${STATE_DIR}\n`);
  }
  return STATE_DIR;
}
