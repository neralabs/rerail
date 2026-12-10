import { readdirSync, rmSync } from "node:fs";
import { join } from "node:path";

let pumping = false;

/** Sends every queued file in `folder`; a call while a pump runs returns at once, and the running pump takes the new files. */
export async function pumpOutbox(folder: string, send: (path: string) => Promise<void>): Promise<void> {
  if (pumping) return;
  pumping = true;
  try {
    for (const name of readdirSync(folder)) {
      const path = join(folder, name);
      try {
        await send(path);
        rmSync(path, { force: true });
      } catch (error) {
        process.stderr.write(`rerail: could not send ${path}: ${error instanceof Error ? error.message : String(error)}\n`);
      }
    }
  } finally {
    pumping = false;
  }
}
