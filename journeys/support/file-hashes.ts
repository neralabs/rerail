/**
 * What a folder holds, file by file, so a journey can tell whether a step changed anything: each file's SHA-256, and
 * each symbolic link's target.
 */
import { createHash } from "node:crypto";
import { existsSync, lstatSync, readdirSync, readFileSync, readlinkSync } from "node:fs";
import { join } from "node:path";

/** What {@link fileHashes} records for a file another process holds a lock on, so it cannot be read. */
export const LOCKED = "locked by another process";

/**
 * The SHA-256 of the file at `path`, or {@link LOCKED} where Windows refuses the read because another process holds a
 * lock on the file (`EBUSY`), such as the running daemon's on its lock files in the Rerail home.
 */
function hashOf(path: string): string {
  try {
    return createHash("sha256").update(readFileSync(path)).digest("hex");
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "EBUSY") return LOCKED;
    throw error;
  }
}

/**
 * Each file and symbolic link under `folders` (a folder missing holds none), by its path, with its SHA-256 or its link's
 * target. A file locked by another process is recorded as {@link LOCKED}: it is there, and its content is unknown.
 */
export function fileHashes(folders: readonly string[]): Map<string, string> {
  const hashes = new Map<string, string>();
  const visit = (path: string): void => {
    const stat = lstatSync(path);
    if (stat.isSymbolicLink()) hashes.set(path, `link to ${readlinkSync(path)}`);
    else if (stat.isDirectory()) for (const name of readdirSync(path)) visit(join(path, name));
    else if (stat.isFile()) hashes.set(path, hashOf(path));
  };
  for (const folder of folders) if (existsSync(folder)) visit(folder);
  return hashes;
}

/** The paths added, removed or changed between two {@link fileHashes}, each once, in order. */
export function changedFiles(before: ReadonlyMap<string, string>, after: ReadonlyMap<string, string>): string[] {
  return [...new Set([...before.keys(), ...after.keys()])].filter((path) => before.get(path) !== after.get(path)).sort();
}
