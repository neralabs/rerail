/** First-use pack refresh state, readable by migration plans and status without loading the installer. */
import { existsSync } from "node:fs";
import { join } from "node:path";
import { installedPackDirectories } from "../rule-catalog.js";

/** Successful first-use refreshes, removed with the rest of this home's data on uninstall. */
export const PACK_REFRESH_FOLDER = "pack-refresh";

/** A filesystem-only planning probe: no home is created and no registry is contacted. */
export function installedPackRefreshPending(home: string, coreVersion: string): boolean {
  return !existsSync(join(home, PACK_REFRESH_FOLDER, `${encodeURIComponent(coreVersion)}.json`))
    && installedPackDirectories(home).length > 0;
}
