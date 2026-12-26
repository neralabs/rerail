/**
 * The one reader of a file a check owes from disk (the native check from disk, and the `.rerail` checks that compare
 * the file with the text its edit wrote): the regular file of at most the caller's byte cap that a path names inside a
 * checkout, read only while the path holds it there. A link at the name is refused (`openNoFollowSync`), and the file
 * is opened without waiting, so a FIFO is refused rather than read. A link in a folder of the path is followed by the
 * open, so where the opened file lies is asked of its handle where the system can say it (Linux's `/proc/self/fd`);
 * elsewhere the path is resolved before and again after the read, so a folder swapped for a link out of the checkout
 * and back meanwhile shows. Both forms share those checks: `readInCheckout` reads on the caller's thread, since a retry
 * that kept its turn in a queue asks for its check before its caller returns (`rr-local-pool.ts`), and
 * `readInCheckoutAsync` reads off it, for the native check from disk, which may read a file of the whole cap.
 */
import { type BigIntStats, closeSync, constants, fstatSync, lstatSync, readFile, readFileSync, realpathSync } from "node:fs";
import { resolve } from "node:path";
import { promisify } from "node:util";
import { withinCheckout } from "../../catalog/checkout-control.js";
import { openNoFollowSync } from "../../no-follow.js";

const MOVED = "Source changed location before it could be checked";

const readOpened = promisify(readFile);

/** Where the open file `fd` lies, where `platform` can say it (Linux); undefined elsewhere. */
function handlePlace(fd: number, platform: NodeJS.Platform): string | undefined {
  if (platform !== "linux") return undefined;
  try {
    return realpathSync(`/proc/self/fd/${fd}`);
  } catch {
    return undefined;
  }
}

/** The opened file's identity, where it is a regular file of at most `maxBytes`. */
function regularFile(fd: number, maxBytes: number): BigIntStats {
  const opened = fstatSync(fd, { bigint: true });
  if (!opened.isFile()) throw new Error("Source is not a regular file");
  if (opened.size > BigInt(maxBytes)) throw new Error("Source exceeds the per-file byte budget");
  return opened;
}

/** Whether `absolute` names the file `opened`, not another one put at its name since it was opened. */
function names(absolute: string, opened: BigIntStats): boolean {
  const named = lstatSync(absolute, { bigint: true });
  return named.dev === opened.dev && named.ino === opened.ino;
}

/** A file `openChecked` opened: where its path resolved, unless its handle said where it lies. */
interface Checked {
  readonly fd: number;
  readonly absolute: string;
  readonly place: string;
  readonly fromHandle: boolean;
}

/** Opens the file `path` names in the checkout at `root` and checks it as the header says; closes it on a refusal. */
function openChecked(root: string, path: string, maxBytes: number, platform: NodeJS.Platform): Checked {
  const absolute = resolve(root, path);
  const realRoot = realpathSync(root);
  const fd = openNoFollowSync(absolute, constants.O_RDONLY | constants.O_NONBLOCK);
  try {
    const opened = regularFile(fd, maxBytes);
    const handle = handlePlace(fd, platform);
    const place = handle ?? realpathSync(absolute);
    if (!withinCheckout(realRoot, place) || !names(absolute, opened)) throw new Error(MOVED);
    return { fd, absolute, place, fromHandle: handle !== undefined };
  } catch (error) {
    closeSync(fd);
    throw error;
  }
}

/** `bytes`, read from `file`, where its path still resolves where it did before the read or its handle said where it lies. */
function readBack(file: Checked, bytes: Buffer): Buffer {
  if (!file.fromHandle && realpathSync(file.absolute) !== file.place) throw new Error(MOVED);
  return bytes;
}

/**
 * The bytes of the regular file `path` names in the checkout at `root`, of at most `maxBytes`. Throws the system's
 * error where it cannot be opened (`ENOENT` where it is gone, `ELOOP` at a link), and an error saying why where it is
 * no regular file, passes the cap, or does not lie inside the checkout under that name while it is read. `platform`
 * decides whether the handle can say where the file lies.
 */
export function readInCheckout(root: string, path: string, maxBytes: number, platform = process.platform): Buffer {
  const file = openChecked(root, path, maxBytes, platform);
  try {
    return readBack(file, readFileSync(file.fd));
  } finally {
    closeSync(file.fd);
  }
}

/** `readInCheckout`, its read off the caller's thread. */
export async function readInCheckoutAsync(root: string, path: string, maxBytes: number, platform = process.platform): Promise<Buffer> {
  const file = openChecked(root, path, maxBytes, platform);
  try {
    return readBack(file, await readOpened(file.fd));
  } finally {
    closeSync(file.fd);
  }
}
