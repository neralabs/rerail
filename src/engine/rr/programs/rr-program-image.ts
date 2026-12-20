/**
 * A closed, empty-input program store. Only the preparer writes one. Each worker writes to its own copy. This module
 * is the one owner of the stored programs under `<home>/rr-programs`, and the only code that removes one: a key names
 * every input of its program, so a changed rule file or engine is another key, and the old image goes when the same
 * pack is prepared again or, for another program, once `KEPT_PROGRAMS` others were used since (`makeRoom`), when its
 * pack is removed (`endInstalledImages`), or when it is found damaged (`restoreImage`).
 */
import { createHash } from "node:crypto";
import { constants, createReadStream, existsSync, utimesSync } from "node:fs";
import { copyFile, lstat, mkdir, readdir, readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { removeScratch, renameWithRetry, replaceFile } from "../../file-replace.js";
import { compareDeterministicStrings } from "../../stable-json.js";

const KEY = /^[0-9a-f]{64}$/u;
// Bound a store's logical bytes, including sparse files a copy could fill: a bound of the image alone, apart from the
// walk's file and source limits.
const STORE_SIZE_BOUND = 512 * 1024 ** 2;
/** In an image an installation prepared: the pack's id. A session's image has none. */
const PACK_FILE = "pack";
/**
 * How many images other than installations' the store keeps, those used last (stored, or asked for since by an opening:
 * `usedImage`), past those open sessions of this process use: each repository whose rule settings move a pack rule off
 * the pack's own has a program of its own, and 8 keep as many such repositories prepared as the daemon builds the
 * rules of ahead of a session (the repositories it edited last), so two opened in turn never replace each other's, one
 * opened every day keeps its program however many others are prepared, and the store stays within 8 images of
 * `STORE_SIZE_BOUND` beyond installations'.
 */
const KEPT_PROGRAMS = 8;

/** Whose an image is, and the program keys this process's open sessions use, which every publish keeps. */
export interface ImageOwner {
  readonly pack?: string | undefined;
  readonly used: ReadonlySet<string>;
}
const MAX_ENTRIES = 16_384;

function image(home: string, key: string): string {
  if (!KEY.test(key)) throw new Error("Invalid program key");
  return join(home, "rr-programs", key);
}

export function hasImage(home: string, key: string): boolean {
  const folder = image(home, key);
  return existsSync(join(folder, "digest")) && existsSync(join(folder, "store", "session.sqlite"));
}

/** Whether `key`'s image is stored; one that is is marked used now, so `makeRoom` keeps the images used last. */
export function usedImage(home: string, key: string): boolean {
  if (!hasImage(home, key)) return false;
  const now = new Date();
  try {
    utimesSync(image(home, key), now, now);
  } catch {
    // An image removed since, or a home that takes no write, keeps the time it had: the program is the same.
  }
  return true;
}

async function entries(store: string): Promise<string[]> {
  if (!(await lstat(store)).isDirectory()) throw new Error("Missing program store");
  const names = await readdir(store, { recursive: true });
  if (names.length > MAX_ENTRIES || !names.includes("session.sqlite")) throw new Error("Incomplete program store");
  if (!(await lstat(join(store, "session.sqlite"))).isFile()) throw new Error("Missing session database");
  return names.sort();
}

/** Hash what the worker will open, not a list of paths supplied by an image. Never follow a link out of it. */
async function digest(store: string, copy?: string): Promise<string> {
  const hash = createHash("sha256");
  let left = STORE_SIZE_BOUND;
  for (const name of await entries(store)) {
    const path = join(store, name);
    const file = await lstat(path);
    if (file.isDirectory()) {
      await copyFolder(copy, name);
      continue;
    }
    left -= file.size;
    if (!file.isFile() || left < 0) throw new Error("Invalid or oversized program store");
    const target = copy === undefined ? path : await copyInto(path, join(copy, name));
    hash.update(JSON.stringify([name, file.size]));
    await hashFile(target, hash);
  }
  return hash.digest("hex");
}

async function copyFolder(copy: string | undefined, name: string): Promise<void> {
  if (copy !== undefined) await mkdir(join(copy, name), { recursive: true, mode: 0o700 });
}

async function hashFile(path: string, hash: ReturnType<typeof createHash>): Promise<void> {
  for await (const chunk of createReadStream(path)) hash.update(chunk);
}

async function copyInto(path: string, target: string): Promise<string> {
  await mkdir(dirname(target), { recursive: true, mode: 0o700 });
  await copyFile(path, target, constants.COPYFILE_EXCL | constants.COPYFILE_FICLONE);
  return target;
}

/** The child has exited. Move only the store, never its request, empty root or outputs. */
export async function publishImage(home: string, key: string, stage: string, owner: ImageOwner): Promise<void> {
  const destination = image(home, key);
  const folder = dirname(destination);
  await mkdir(folder, { recursive: true, mode: 0o700 });
  await replaceFile(join(stage, "digest"), await digest(join(stage, "store")), { mode: 0o600 });
  if (owner.pack !== undefined) await replaceFile(join(stage, PACK_FILE), owner.pack, { mode: 0o600 });
  // Only the preparer holding the home lock can replace a broken image or evict an old selection.
  if (existsSync(destination)) await removeScratch(destination);
  await makeRoom(folder, owner);
  await renameWithRetry(stage, destination);
}

/**
 * An installation's image replaces the image an earlier installation prepared for the same pack, whatever engine
 * prepared it, and leaves the others. Any other image (a session's, set-up's) keeps the `KEPT_PROGRAMS - 1` of the
 * others like it used last that no open session of this process uses, and leaves installations' images. Sessions of
 * another process on the same home are not known here, past the use their openings marked: a worker of theirs that
 * starts after its image went prepares the program itself.
 */
async function makeRoom(folder: string, owner: ImageOwner): Promise<void> {
  const unused = await unusedImages(folder, owner.used);
  const removed = owner.pack !== undefined
    ? unused.filter(other => other.pack === owner.pack)
    : unused.filter(other => other.pack === undefined).sort(usedLastFirst).slice(KEPT_PROGRAMS - 1);
  for (const { path } of removed) await removeScratch(path);
}

/** A stored image, the pack whose installation prepared it, if any, and when it was stored or last used (`usedImage`). */
interface StoredImage {
  readonly path: string;
  readonly pack: string | undefined;
  readonly usedMs: number;
}

const usedLastFirst = (left: StoredImage, right: StoredImage): number => right.usedMs - left.usedMs || compareDeterministicStrings(left.path, right.path);

/** Every image in `folder` but those of `used`. One a worker removed as damaged meanwhile is left out. */
async function unusedImages(folder: string, used: ReadonlySet<string>): Promise<StoredImage[]> {
  const names = (await readdir(folder)).filter(name => KEY.test(name) && !used.has(name));
  const images = await Promise.all(names.map(async (name): Promise<StoredImage | undefined> => {
    const path = join(folder, name);
    const stored = await lstat(path).catch(() => undefined);
    return stored === undefined ? undefined : { path, pack: await installedFor(path), usedMs: stored.mtimeMs };
  }));
  return images.filter(image => image !== undefined);
}

/** The images installations prepared for packs `kept` does not name. Only the preparer holding the home lock calls this. */
export async function endInstalledImages(home: string, kept: ReadonlySet<string>): Promise<void> {
  const folder = join(home, "rr-programs");
  if (!existsSync(folder)) return;
  for (const name of (await readdir(folder)).filter(name => KEY.test(name))) {
    const pack = await installedFor(join(folder, name));
    if (pack !== undefined && !kept.has(pack)) await removeScratch(join(folder, name));
  }
}

async function installedFor(image: string): Promise<string | undefined> {
  return await readFile(join(image, PACK_FILE), "utf8").catch(() => undefined);
}

/** A missing, evicted or damaged image is a cold start. Leave partial copies under the child's own cleanup. */
export async function restoreImage(home: string, key: string, directory: string): Promise<string | undefined> {
  const source = image(home, key);
  const copy = join(directory, "program");
  try {
    const expected = await readFile(join(source, "digest"), "utf8");
    if (await digest(join(source, "store"), copy) === expected) return copy;
    await removeScratch(source);
  } catch {
    // A concurrent eviction can remove any of the files between listing and copying.
  }
  return undefined;
}
