/**
 * The one reader of a file a check owes from disk (the native check from disk, and the `.rerail` checks that compare
 * the file with the text its edit wrote): the regular file of at most `MAX_SOURCE_BYTES` that a path names inside a
 * checkout, read only while the path holds it there. A link at the name is refused (`openNoFollowSync`), and the file
 * is opened without waiting, so a FIFO is refused rather than read. A link in a folder of the path is followed by the
 * open, so where the opened file lies is asked of its handle where the system can say it (Linux's `/proc/self/fd`);
 * elsewhere the path is resolved before and again after the read, so a folder swapped for a link out of the checkout
 * and back meanwhile shows. Synchronous: a retry that kept its turn in a queue asks for its check before its caller
 * returns (`rr-local-pool.ts`).
 */
import { type BigIntStats, closeSync, constants, fstatSync, lstatSync, readFileSync, realpathSync } from "node:fs";
import { resolve } from "node:path";
import { withinCheckout } from "../../catalog/checkout-control.js";
import { openNoFollowSync } from "../../no-follow.js";

/** The largest source file the repository walk and the checks from disk read. */
export const MAX_SOURCE_BYTES = 32_000_000;

const MOVED = "Source changed location before it could be checked";

/** Where the open file `fd` lies, where the system can say it (Linux); undefined elsewhere. */
function handlePlace(fd: number): string | undefined {
  if (process.platform !== "linux") return undefined;
  try {
    return realpathSync(`/proc/self/fd/${fd}`);
  } catch {
    return undefined;
  }
}

/** The opened file's identity, where it is a regular file within the byte cap. */
function regularFile(fd: number): BigIntStats {
  const opened = fstatSync(fd, { bigint: true });
  if (!opened.isFile()) throw new Error("Source is not a regular file");
  if (opened.size > BigInt(MAX_SOURCE_BYTES)) throw new Error("Source exceeds the per-file byte budget");
  return opened;
}

/** Whether `absolute` names the file `opened`, not another one put at its name since it was opened. */
function names(absolute: string, opened: BigIntStats): boolean {
  const named = lstatSync(absolute, { bigint: true });
  return named.dev === opened.dev && named.ino === opened.ino;
}

/**
 * The bytes of the regular file `path` names in the checkout at `root`. Throws the system's error where it cannot be
 * opened (`ENOENT` where it is gone, `ELOOP` at a link), and an error saying why where it is no regular file, passes
 * the byte cap, or does not lie inside the checkout under that name while it is read.
 */
export function readInCheckout(root: string, path: string): Buffer {
  const absolute = resolve(root, path);
  const realRoot = realpathSync(root);
  const fd = openNoFollowSync(absolute, constants.O_RDONLY | constants.O_NONBLOCK);
  try {
    const opened = regularFile(fd);
    const handle = handlePlace(fd);
    const place = handle ?? realpathSync(absolute);
    if (!withinCheckout(realRoot, place) || !names(absolute, opened)) throw new Error(MOVED);
    const bytes = readFileSync(fd);
    if (handle === undefined && realpathSync(absolute) !== place) throw new Error(MOVED);
    return bytes;
  } finally {
    closeSync(fd);
  }
}
