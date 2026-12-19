import { lstatSync, mkdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

/**
 * The folder Node's compile cache of the Claude Code hook and of launched daemons is kept in: this account's alone. On
 * Windows it is Node's own `node-compile-cache` in the account's temporary folder, as the hook launcher has it. Elsewhere
 * the temporary folder can be every account's (`/tmp` on Linux), where another account could make Node's folder first
 * and write the code this account's Node then loads, so the cache goes in `rerail-<uid>`, the folder the engine socket
 * takes, made 0700 here. It is used only when that folder is a real folder this account owns with no group or other
 * permission, the rule `preparePrivateDirectory` applies before the socket listens; undefined when it is not, and the
 * hook and daemon then run without the cache. Kept free of other modules: the hook calls it before it loads its body.
 */
export function compileCacheFolder(): string | undefined {
  const uid = process.getuid?.();
  if (uid === undefined) return join(tmpdir(), "node-compile-cache");
  const own = join(tmpdir(), `rerail-${uid}`);
  return ownFolder(own, uid) ? join(own, "node-compile-cache") : undefined;
}

/** Makes `folder` (0700) when missing; whether it is then a real folder, not a link, that `uid` alone may open. */
function ownFolder(folder: string, uid: number): boolean {
  try {
    mkdirSync(folder, { recursive: true, mode: 0o700 });
    const info = lstatSync(folder);
    return info.isDirectory() && info.uid === uid && (info.mode & 0o077) === 0;
  } catch {
    // A file holds the name, or the folder cannot be made: no cache.
    return false;
  }
}
