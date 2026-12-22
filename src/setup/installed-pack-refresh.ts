/** First use of a core refreshes the home's installed packs, independent of how core was installed. */
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { installedPackDirectories } from "../engine/catalog/rule-catalog.js";
import { removeWithRetry, replaceFile } from "../engine/file-replace.js";
import { withHomeLock } from "../engine/native/file-lock.js";
import { packsLockWaitMs } from "./packs-lock.js";
import { installedPackRefreshPending, PACK_REFRESH_FOLDER } from "../engine/catalog/migration/installed-pack-refresh-state.js";

/** Commands that start using installed rules; planning and configuration checks never fetch packs. */
export function needsInstalledPackRefresh(args: readonly string[], managedChild = false): boolean {
  if (args.some(arg => ["--help", "-h", "--dry-run", "--check"].includes(arg))) return false;
  const [command, action] = args;
  if (command === "install") return !args.includes("--remove") && !(managedChild && args.includes("--refresh"));
  if (command === "daemon") return action === "start";
  return ["setup", "start", "scan", "events", "manage"].includes(command ?? "");
}

/**
 * Records that `coreVersion` has a fresh installed pack set in `home`, so subsequent commands do not re-check npm for
 * a first-use refresh. Safe to call after installing into an empty pack store or after a successful refresh.
 */
export async function recordInstalledPackRefresh(home: string, coreVersion: string): Promise<void> {
  const receipt = join(home, PACK_REFRESH_FOLDER, `${encodeURIComponent(coreVersion)}.json`);
  mkdirSync(join(home, PACK_REFRESH_FOLDER), { recursive: true });
  await replaceFile(receipt, `${JSON.stringify({ coreVersion })}\n`, { mode: 0o600 });
}

/**
 * The success receipt is per core version, written only after the existing update really succeeded. A failed or
 * offline check leaves no receipt and the next invocation tries again. Explicit packs updates force the same path,
 * so the updater's explicit child records success without an automatic update during install --refresh as well.
 */
export async function refreshInstalledPacks(
  home: string,
  coreVersion: string,
  update: () => Promise<number>,
  { force = false }: { readonly force?: boolean } = {},
): Promise<number> {
  if (!force && !installedPackRefreshPending(home, coreVersion)) return 0;
  if (force && installedPackDirectories(home).length === 0) return 0;
  const receipt = join(home, PACK_REFRESH_FOLDER, `${encodeURIComponent(coreVersion)}.json`);
  return await withHomeLock(home, {
    name: "pack-refresh",
    waitMs: packsLockWaitMs(),
    busy: holder => new Error(`Another Rerail process (${holder === undefined ? "starting" : `pid ${holder.pid}`}) is refreshing installed packs; run this command again once it finishes.`),
  }, async () => {
    if (!force && !installedPackRefreshPending(home, coreVersion)) return 0;
    if (force) await removeWithRetry(receipt);
    const code = await update();
    if (code !== 0) return code;
    await recordInstalledPackRefresh(home, coreVersion);
    return 0;
  });
}
