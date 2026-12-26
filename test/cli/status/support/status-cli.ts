/** `rerail status` run from the source, as test/cli/status/'s files run it. */
import { spawnSync, type SpawnSyncReturns } from "node:child_process";
import { createRequire } from "node:module";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { PACKAGE_ROOT } from "../../../../src/engine/index.js";

// By its file URL: the run starts outside the package, where a bare `tsx` does not resolve.
const TSX = pathToFileURL(createRequire(import.meta.url).resolve("tsx")).href;

/** `rerail status` from the source in `cwd`, with `env` over this process's environment and no daemon started. */
export function status(cwd: string, env: NodeJS.ProcessEnv): SpawnSyncReturns<string> {
  return spawnSync(process.execPath, ["--import", TSX, join(PACKAGE_ROOT, "src/cli/cli.ts"), "--rerail-managed-child", "status"], {
    cwd,
    encoding: "utf8",
    env: { ...process.env, ...env, RERAIL_AUTOSTART: "0" },
    // The test's own timeout cannot end a synchronous spawn, so a hung child is ended here, before it.
    timeout: 50_000,
  });
}
