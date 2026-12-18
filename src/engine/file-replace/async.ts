import { open, rm } from "node:fs/promises";
import { createRequire } from "node:module";
import { renameWithRetry, type RenameOptions } from "../file-replace.js";

const replaceCryptoRequire = createRequire(import.meta.url);
let replaceCryptoModule: typeof import("node:crypto") | undefined;
function replaceCrypto(): typeof import("node:crypto") {
  return (replaceCryptoModule ??= replaceCryptoRequire("node:crypto") as typeof import("node:crypto"));
}

/** A new name beside `path`. Uninstall recognizes it as a write that may have been cut short. */
export const sidecarOf = (path: string): string => `${path}.${process.pid}.${replaceCrypto().randomUUID()}.tmp`;

export interface ReplaceFileOptions extends RenameOptions {
  /** The exact permission bits, independent of the umask. Windows keeps only the read-only bit. */
  mode: number;
}

async function writeReplacement(path: string, text: string, options: ReplaceFileOptions, sync: boolean): Promise<void> {
  const { mode, ...renameOptions } = options;
  const sidecar = sidecarOf(path);
  const handle = await open(sidecar, "wx", mode);
  try {
    try {
      await handle.writeFile(text, "utf8");
      if (sync) await handle.sync();
      await handle.chmod(mode);
    } finally {
      await handle.close();
    }
    await renameWithRetry(sidecar, path, renameOptions);
  } catch (error) {
    // Keep the failure of the write or rename, not that of a later removal.
    await rm(sidecar, { force: true }).catch(() => undefined);
    throw error;
  }
}

/**
 * Makes `text` the whole of the file at `path`. A reader sees the old file or the new one, never parts of either.
 * The folder must exist. The new file is synced before {@link renameWithRetry} moves it over the old one. If the
 * write, sync or rename fails, the old file stays and removal of the new file cannot hide the original error.
 */
export function replaceFile(path: string, text: string, options: ReplaceFileOptions): Promise<void> {
  return writeReplacement(path, text, options, true);
}

/** An empty marker records only its presence. A hook need not wait for a sync when there are no bytes to lose. */
export function replaceLedgerFile(path: string, text: string, mode: number): Promise<void> {
  return writeReplacement(path, text, { mode }, text !== "");
}
