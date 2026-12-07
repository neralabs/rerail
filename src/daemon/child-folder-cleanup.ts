import { once } from "node:events";
import { join } from "node:path";
import { setImmediate } from "node:timers/promises";
import { Worker } from "node:worker_threads";
import { ENTRY_POINTS, PACKAGE_ROOT } from "../engine/package-root.js";

function cleanupWorker(): Worker {
  if (import.meta.url.endsWith(".ts")) {
    return new Worker(new URL("./child-folder-cleanup-worker.ts", import.meta.url), { execArgv: ["--import", "tsx"] });
  }
  // The daemon bundle can live in dist/cli. The worker is compiled into dist/daemon.
  return new Worker(join(PACKAGE_ROOT, ENTRY_POINTS.childFolderCleanupWorker), { execArgv: [] });
}

/** Remove abandoned child folders without waiting for the scan on the daemon's thread. */
export async function cleanAbandonedChildFolders(): Promise<void> {
  await setImmediate();
  try {
    const [code]: unknown[] = await once(cleanupWorker(), "exit");
    if (code !== 0) throw new Error(`cleanup worker exited with code ${String(code)}`);
  } catch (error) {
    process.stderr.write(`rerail daemon: could not clean abandoned child folders: ${error instanceof Error ? error.message : String(error)}\n`);
  }
}
