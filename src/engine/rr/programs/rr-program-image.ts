/**
 * A closed, empty-input program store. Only the preparer writes one. Each worker writes to its own copy. This module
 * is the one owner of the stored programs under `<home>/rr-programs`, and the only code that removes one: a key names
 * every input of its program, so a changed rule file or engine is another key, and the old image goes when the same
 * pack is prepared again or, for another program, once `KEPT_PROGRAMS` others were used since (`makeRoom`), when its
 * pack is removed (`endInstalledImages`), or when the next build replaces one a worker found damaged (`restoreImage`).
 */
import { createHash } from "node:crypto";
import { constants, createReadStream, existsSync, readFileSync, utimesSync } from "node:fs";
import { copyFile, lstat, mkdir, readdir, readFile, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { removeScratch, renameWithRetry, replaceFile } from "../../file-replace.js";
import { compareDeterministicStrings } from "../../stable-json.js";
import { pinnedImages } from "./rr-program-pins.js";

const KEY = /^[0-9a-f]{64}$/u;
// Bound a store's logical bytes, including sparse files a copy could fill: a bound of the image alone, apart from the
// walk's file and source limits.
const STORE_SIZE_BOUND = 512 * 1024 ** 2;
/** In an image an installation prepared: the pack's id. A session's image has none. */
const PACK_FILE = "pack";
/** In an image whose copy failed its digest in a worker: the digest that worker read, naming the image it copied. */
const DAMAGED_FILE = "damaged";
/**
 * How many images other than installations' the store keeps, those used last (stored, or asked for since by an opening:
 * `usedImage`), besides the ones open sessions use. Each selection counts once even when it spans several stores.
 * Eight keeps as many selections as the daemon has recent repositories to prepare ahead of opening.
 */
const KEPT_PROGRAMS = 8;

/** Whose an image is, and the program keys this process's open sessions use, which every publish keeps. */
export interface ImageOwner {
  readonly pack?: string | undefined;
  readonly used: ReadonlySet<string>;
}
const MAX_ENTRIES = 16_384;

function image(home: string, key: string): string {
  // A split program's two halves are directories 0 and 1 under the original key.
  if (!/^[0-9a-f]{64}(?:\/[01])*$/u.test(key)) throw new Error("Invalid program key");
  return join(home, "rr-programs", key);
}

export function splitImage(home: string, key: string): boolean {
  return existsSync(join(image(home, key), "0"));
}

/** A stored image no worker found damaged: one a worker did is not stored, so the next build replaces it. */
export function hasImage(home: string, key: string): boolean {
  const folder = image(home, key);
  return existsSync(join(folder, "digest")) && existsSync(join(folder, "store", "session.sqlite")) && !foundDamaged(folder);
}

/** Whether a worker found this image damaged: a mark left in an image published since names another digest. */
function foundDamaged(folder: string): boolean {
  try {
    return readFileSync(join(folder, DAMAGED_FILE), "utf8") === readFileSync(join(folder, "digest"), "utf8");
  } catch {
    return false;
  }
}

/** Mark the whole selection used, even if its images are stored in parts. */
export function usedImage(home: string, key: string): void {
  const now = new Date();
  try {
    utimesSync(image(home, key), now, now);
  } catch {
    // An image removed since, or a home that takes no write, keeps the time it had: the program is the same.
  }
}

/** Only a size refusal calls for smaller groups. A broken or unwritable store must not start more children. */
export class ImageTooLarge extends Error {}

async function entries(store: string): Promise<string[]> {
  if (!(await lstat(store)).isDirectory()) throw new Error("Missing program store");
  const names = await readdir(store, { recursive: true });
  if (names.length > MAX_ENTRIES) throw new ImageTooLarge("Too many program store entries");
  if (!names.includes("session.sqlite")) throw new Error("Incomplete program store");
  if (!(await lstat(join(store, "session.sqlite"))).isFile()) throw new Error("Missing session database");
  return names.sort();
}

/** How one file of an image's store is copied into a worker's folder (`copyInto`), returning the copy's path. */
export type StoreFileCopy = (path: string, target: string) => Promise<string>;

/** Hash what the worker will open, not a list of paths supplied by an image. Never follow a link out of it. */
async function digest(store: string, copy: string | undefined, copyStoreFile: StoreFileCopy): Promise<string> {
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
    if (!file.isFile()) throw new Error("Invalid program store");
    if (left < 0) throw new ImageTooLarge("Oversized program store");
    hash.update(JSON.stringify([name, file.size]));
    if (copy === undefined) await hashFile(path, hash);
    else await hashCopy(path, join(copy, name), copyStoreFile, hash);
  }
  return hash.digest("hex");
}

/** A copy that failed on the worker's side, its disk full or the name in its folder: the store's own file reads whole. */
class CopyFailed extends Error {}

/** Copy one file of the store for a worker and hash the copy. A failure the store's own file shares is the store's. */
async function hashCopy(path: string, target: string, copyStoreFile: StoreFileCopy, hash: ReturnType<typeof createHash>): Promise<void> {
  try {
    await hashFile(await copyStoreFile(path, target), hash);
  } catch (error) {
    await hashFile(path, createHash("sha256"));
    copyFailed(error);
  }
}

async function copyFolder(copy: string | undefined, name: string): Promise<void> {
  if (copy !== undefined) await mkdir(join(copy, name), { recursive: true, mode: 0o700 }).catch(copyFailed);
}

function copyFailed(error: unknown): never {
  throw new CopyFailed("The worker's copy of a program store failed", { cause: error });
}

async function hashFile(path: string, hash: ReturnType<typeof createHash>): Promise<void> {
  for await (const chunk of createReadStream(path)) hash.update(chunk);
}

async function copyInto(path: string, target: string): Promise<string> {
  await mkdir(dirname(target), { recursive: true, mode: 0o700 });
  await copyFile(path, target, constants.COPYFILE_EXCL | constants.COPYFILE_FICLONE);
  return target;
}

/** Size and hash each closed store before it can become part of a published program. */
export async function sealImage(stage: string): Promise<void> {
  await replaceFile(join(stage, "digest"), await digest(join(stage, "store"), undefined, copyInto), { mode: 0o600 });
}

/** Move a closed child store under the still-private parent before publishing the selection. */
export function stageHalf(stage: string, side: number, part: string): Promise<void> {
  return renameWithRetry(part, join(stage, String(side)));
}

/** Move the complete selection at once. No reader can see just the first half of a split. */
export async function publishImage(home: string, key: string, stage: string, owner: ImageOwner): Promise<void> {
  const destination = image(home, key);
  const folder = dirname(destination);
  await mkdir(folder, { recursive: true, mode: 0o700 });
  if (owner.pack !== undefined) await replaceFile(join(stage, PACK_FILE), owner.pack, { mode: 0o600 });
  // Only the preparer holding the home lock can replace a broken image or evict an old selection.
  if (existsSync(destination)) await removeScratch(destination);
  await makeRoom(folder, owner);
  await renameWithRetry(stage, destination);
}

/**
 * An installation's image replaces the image an earlier installation prepared for the same pack, whatever engine
 * prepared it, and leaves the others. Any other image (a session's, set-up's) keeps the `KEPT_PROGRAMS - 1` of the
 * others like it used last, plus every selection held by an open session in any process using this home.
 */
async function makeRoom(folder: string, owner: ImageOwner): Promise<void> {
  const used = pinnedImages(dirname(folder));
  for (const key of owner.used) used.add(key);
  const unused = await unusedImages(folder, used);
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
  const used = pinnedImages(home);
  for (const name of (await readdir(folder)).filter(name => KEY.test(name) && !used.has(name))) {
    const pack = await installedFor(join(folder, name));
    if (pack !== undefined && !kept.has(pack)) await removeScratch(join(folder, name));
  }
}

async function installedFor(image: string): Promise<string | undefined> {
  return await readFile(join(image, PACK_FILE), "utf8").catch(() => undefined);
}

/**
 * A missing, evicted or damaged image is a cold start, and so is a copy that fails on the worker's side. Leave partial
 * copies under the child's own cleanup. A worker holds no lock, so it leaves a damaged image where it is and marks it
 * with the digest it read (`hasImage`): the next build replaces it under the home's lock, and an image published since
 * that read keeps its place. A copy that fails on the worker's side marks nothing: the image is sound.
 */
export async function restoreImage(home: string, key: string, directory: string, copyStoreFile: StoreFileCopy = copyInto): Promise<string | undefined> {
  const source = image(home, key);
  const copy = join(directory, "program");
  try {
    const expected = await readFile(join(source, "digest"), "utf8");
    if (await copiedWhole(source, copy, copyStoreFile, expected)) return copy;
    await writeFile(join(source, DAMAGED_FILE), expected, { mode: 0o600 });
  } catch {
    // A concurrent eviction can remove any of the files between listing and copying.
  }
  return undefined;
}

/** Whether the copy of `source`'s store holds what its digest names: a walk that stops at the store's damage does not. */
async function copiedWhole(source: string, copy: string, copyStoreFile: StoreFileCopy, expected: string): Promise<boolean> {
  try {
    return await digest(join(source, "store"), copy, copyStoreFile) === expected;
  } catch (error) {
    if (!storeDamage(error)) throw error;
    return false;
  }
}

/** Whether a walk stopped at the store's damage: neither at a file an eviction removed nor at the worker's copy. */
function storeDamage(error: unknown): boolean {
  return !(error instanceof CopyFailed) && (error as NodeJS.ErrnoException).code !== "ENOENT";
}
