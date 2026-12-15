/**
 * The locks that let one Rerail process at a time do a piece of work on a Rerail home: start its daemon, update it,
 * change its installed rule packs, activate one of its profiles.
 *
 * Each is the OS lock `main-instance.ts` holds (`flock` / `LockFileEx`, through the engine) on a file in the home's
 * `locks/` folder. The OS drops it when its holder ends, however it ends, so a lock is free the moment its holder is
 * gone and no process ever judges another's lock abandoned: two processes that judge one dead holder's lock at the same
 * moment could both take it over, one removing the lock the other has just made in its place.
 *
 * A lock file is never removed while Rerail may take it: a process holding the lock on a removed file and one holding
 * it on the file made in its place would both hold it. (A first install that fails removes the `locks/` it made, while
 * it still holds its lock: `removeMadeFolderOnFailure`.) The holder records itself beside the lock (`<name>.json`: pid,
 * since when) so a process that gave up waiting can say who holds it, and a person can look; the record decides nothing.
 *
 * Without the engine there is no OS lock. `rerail update` is how a person replaces a Rerail whose engine does not
 * load, so the update lock alone asks for a lock that works without it ({@link takeFolderLock}). An update that loads
 * its engine and one that cannot do not see each other's lock; both run from one package, and so agree, unless two
 * Rerail versions update the home at the same moment.
 */
import { randomUUID } from "node:crypto";
import { mkdirSync, readdirSync, readFileSync, rmdirSync, rmSync, unlinkSync } from "node:fs";
import { mkdir, readdir, readFile, rm, rmdir, unlink } from "node:fs/promises";
import { join } from "node:path";
import { heldOnWindows, removeWithRetry, renameWithRetry, renameWithRetrySync, replaceFile, replaceFileSync } from "../file-replace.js";
import { processState } from "../process-liveness.js";
import { keepFolderPrivate, type PrivateMachine } from "../storage/private-files.js";
import { loadNativeBinding, type NativeBinding } from "./native.js";

/** In the Rerail home: the lock files. */
export const LOCKS_DIR = "locks";

/** Who holds a lock, as its holder recorded itself. */
export interface LockHolder {
  readonly pid: number;
  /** ISO-8601 time it took the lock. */
  readonly since: string;
}

/** What the OS lock comes from: the engine, which tests stand in for or make fail to load. */
export type LockEngine = Pick<NativeBinding, "lockExclusive">;

export interface LockRequest {
  /** The lock file is `locks/<name>.lock`. */
  readonly name: string;
  /** The error for a lock another process still holds after the wait, given who holds it if that is known. */
  readonly busy: (holder: LockHolder | undefined) => Error;
  /**
   * How long to wait while another process holds the OS lock; 0, the default, tries once. The OS hands the lock to the
   * waiter the moment its holder lets go or ends. The folder lock, which only an update takes and never waits for,
   * tries once.
   */
  readonly waitMs?: number | undefined;
  /** Loads the engine; `loadNativeBinding` unless given. */
  readonly engine?: (() => LockEngine) | undefined;
  /** Where the engine does not load, take the folder lock rather than fail: the update lock only. */
  readonly withoutEngine?: "fail" | "folder" | undefined;
  /**
   * Where `action` fails and this call made `locks/` (a first install into a fresh home): remove this lock's files while
   * it is still held, then `locks/` if that leaves it empty, so the failure leaves no Rerail home behind. A process that
   * also found no `locks/` and lost the lock removes nothing: it holds nothing it made.
   */
  readonly removeMadeFolderOnFailure?: boolean | undefined;
  /** The system the home is kept private on (`keepFolderPrivate`); tests pass their own. */
  readonly machine?: PrivateMachine | undefined;
}

/** A lock this process holds: `release` lets go; `forget` removes its files first, while it is still held. */
interface Held {
  readonly kind: "held";
  release(): void;
  forget(): Promise<void>;
}

type Taken = Held | { readonly kind: "busy"; readonly holder: LockHolder | undefined };

const heldSyncLocks = new Set<string>();
const SLEEP_BUFFER = new Int32Array(new SharedArrayBuffer(4));

function sleepSync(ms: number): void {
  Atomics.wait(SLEEP_BUFFER, 0, 0, Math.max(1, ms));
}

/**
 * Synchronous home lock for short read-modify-write sections (such as `$RERAIL_HOME/config.json`).
 * Re-entrant for the same `(home, name)` within one JS thread; uses OS `tryLockExclusive` (polling briefly up to
 * `request.waitMs`) and falls back to a folder lock when `withoutEngine: "folder"` and the native addon is unavailable.
 */
export function withHomeLockSync<T>(home: string, request: LockRequest, action: () => T): T {
  const locks = join(home, LOCKS_DIR);
  const key = `${locks}\0${request.name}`;
  if (heldSyncLocks.has(key)) return action();

  const made = mkdirSync(locks, { recursive: true, mode: 0o700 }) !== undefined;
  keepFolderPrivate(home, { ...request.machine, made });

  const deadline = Date.now() + (request.waitMs ?? 0);
  const lockPath = join(locks, `${request.name}.lock`);
  const recordPath = join(locks, `${request.name}.json`);

  let tryLock: ((path: string) => ReturnType<NativeBinding["tryLockExclusive"]>) | undefined;
  try {
    const binding = (request.engine ?? loadNativeBinding)() as Partial<NativeBinding>;
    if (typeof binding.tryLockExclusive === "function") tryLock = p => binding.tryLockExclusive!(p);
  } catch (error) {
    if (request.withoutEngine !== "folder") throw error;
  }

  let release: (() => void) | undefined;
  if (tryLock !== undefined) {
    for (;;) {
      const lock = tryLock(lockPath);
      if (lock !== null) {
        try {
          replaceFileSync(recordPath, holderText(), { mode: 0o600 });
        } catch {
          // Lock is held even if the advisory holder record could not be written.
        }
        release = () => {
          try {
            rmSync(recordPath, { force: true });
          } catch {
            // Release OS lock regardless.
          } finally {
            lock.release();
          }
        };
        break;
      }
      if (Date.now() >= deadline) throw request.busy(runningHolder(recordPath));
      sleepSync(15);
    }
  } else {
    const folder = join(locks, `${request.name}-without-engine`);
    const taken = takeFolderLockSync(folder, deadline);
    if (taken.kind === "busy") throw request.busy(taken.holder);
    release = taken.release;
  }

  heldSyncLocks.add(key);
  try {
    return action();
  } finally {
    heldSyncLocks.delete(key);
    release();
  }
}

/**
 * Runs `action` holding `home`'s lock `request.name`, waiting up to `request.waitMs`; throws `request.busy` past that.
 * A lock is often the first thing to make a fresh home (`rerail install`, `rerail activate`, a packs change), so the
 * process that makes `locks/` keeps the home private as `makeRerailHome` does: on Windows a home made elsewhere than
 * the profile would otherwise keep its parent's ACL, readable by every local user, and so would all written in it.
 */
export async function withHomeLock<T>(home: string, request: LockRequest, action: () => Promise<T>): Promise<T> {
  const locks = join(home, LOCKS_DIR);
  // The first folder it made, which is `locks/` or above it, only for the one process that made it.
  const made = await mkdir(locks, { recursive: true, mode: 0o700 }) !== undefined;
  keepFolderPrivate(home, { ...request.machine, made });
  const taken = await take(locks, request);
  if (taken.kind === "busy") throw request.busy(taken.holder);
  if (made && request.removeMadeFolderOnFailure === true) return await holdingMadeFolder(locks, taken, action);
  try {
    return await action();
  } finally {
    taken.release();
  }
}

/** Runs `action` holding `taken` in the `locks/` this process made; where it fails, removes what the lock left there. */
async function holdingMadeFolder<T>(locks: string, taken: Held, action: () => Promise<T>): Promise<T> {
  let result: T;
  try {
    result = await action();
  } catch (error) {
    // While still held: a process that takes this lock from here on makes its files again.
    await taken.forget();
    taken.release();
    // Only an empty folder: another lock taken in it meanwhile keeps it.
    await rmdir(locks).catch(() => undefined);
    throw error;
  }
  taken.release();
  return result;
}

/** The OS lock, or the folder lock where the engine does not load and the request allows it. */
async function take(locks: string, request: LockRequest): Promise<Taken> {
  let engine: LockEngine;
  try {
    engine = (request.engine ?? loadNativeBinding)();
  } catch (error) {
    if (request.withoutEngine !== "folder") throw error;
    return await takeFolderLock(join(locks, `${request.name}-without-engine`));
  }
  return await takeOsLock(engine, locks, request);
}

function parseHolder(text: string): LockHolder | undefined {
  try {
    const value: unknown = JSON.parse(text);
    if (typeof value !== "object" || value === null) return undefined;
    const { pid, since } = value as Record<string, unknown>;
    return typeof pid === "number" && typeof since === "string" ? { pid, since } : undefined;
  } catch {
    return undefined;
  }
}

const holderText = (): string => `${JSON.stringify({ pid: process.pid, since: new Date().toISOString() } satisfies LockHolder)}\n`;

async function takeOsLock(engine: LockEngine, locks: string, request: LockRequest): Promise<Taken> {
  const path = join(locks, `${request.name}.lock`);
  const record = join(locks, `${request.name}.json`);
  // The engine tries first and waits only while another process holds the lock: the OS hands it over the moment that
  // holder lets go or ends, and no clock paces the take.
  const lock = await engine.lockExclusive(path, request.waitMs ?? 0);
  if (lock === null) return { kind: "busy", holder: runningHolder(record) };
  await writeRecord(record);
  return {
    kind: "held",
    release() {
      try {
        // Still the holder here, so the record is this process's own. On Windows a waiter reading it may hold it past
        // the removal; left behind, it names a process that is gone, and must never replace the work's result.
        rmSync(record, { force: true });
      } catch {
        // As `forget`: the OS lock below is released all the same.
      } finally {
        lock.release();
      }
    },
    async forget() {
      await rm(record, { force: true }).catch(() => undefined);
      await rm(path, { force: true }).catch(() => undefined);
    },
  };
}

/**
 * Records this process as the holder, whole: a waiter may read the record at any moment. Never fails the work it
 * names: on Windows the rename may meet a reader for longer than it retries, and a holder that could not record itself
 * holds the lock all the same.
 */
async function writeRecord(record: string): Promise<void> {
  try {
    await replaceFile(record, holderText(), { mode: 0o600 });
  } catch {
    // replaceFile removed its new file; the lock is held without a record.
  }
}

/** The recorded holder while its process runs: one the OS ended without letting go leaves its record behind. */
function runningHolder(record: string): LockHolder | undefined {
  let text: string;
  try {
    text = readFileSync(record, "utf8");
  } catch {
    return undefined;
  }
  const holder = parseHolder(text);
  return holder !== undefined && processState(holder.pid) !== "gone" ? holder : undefined;
}

/**
 * The lock where there is no OS lock: the folder `folder`, holding one file, `owner-<token>.json`, that names its
 * holder. A holder that dies leaves its folder, so a taker clears a folder whose holder's process is gone, and no two
 * takers that find one dead holder can both win:
 *
 * - The folder appears whole, its owner inside, by one rename of a folder made beside it, so a taker never finds a
 *   folder being made. The rename fails onto a folder with an owner in it; on Windows it fails onto any folder. The
 *   owner is written by `replaceFile`, which syncs it to the disk first: a power cut just after the rename could
 *   otherwise leave it empty, which every taker reads as an unknown holder's, so none would take the lock again.
 * - A taker clears a dead holder's folder by removing that holder's owner file, named by its token, so it never removes
 *   a later holder's; one that finds the file gone tries again. It then removes the folder only if it is empty.
 * - A folder with no owner in it has no holder, and any taker may remove it.
 *
 * Whether a holder runs is `processState`'s answer, as everywhere in Rerail. A process running on this machine never
 * reads as gone, so a live holder is never cleared; one that exited and that nothing reaped (a zombie, in a container
 * without an init process) reads as gone, as it holds no lock. A dead one whose pid the system has given to another
 * process reads as running: its lock stays until a person removes the folder.
 */
async function takeFolderLock(folder: string): Promise<Taken> {
  const token = randomUUID();
  const owner = `owner-${token}.json`;
  const staged = `${folder}.${token}.tmp`;
  await mkdir(staged, { mode: 0o700 });
  try {
    await replaceFile(join(staged, owner), holderText(), { mode: 0o600 });
    for (;;) {
      // Letting go removes the folder, so there is nothing to remove before.
      if (await moveIn(staged, folder)) return { kind: "held", release: () => { letGo(folder, owner); }, forget: async () => {} };
      const found = await folderOwner(folder);
      if (found.kind !== "held" && await clear(folder, found)) continue;
      return { kind: "busy", holder: found.kind === "empty" ? undefined : found.holder };
    }
  } finally {
    // Gone already once moved in. Otherwise it holds the owner file this process just wrote, which a virus scan on
    // Windows may still hold: the removal waits that out, as nothing else would ever remove the folder.
    await removeWithRetry(staged);
  }
}

/** Renames the staged folder to `folder`; false when another holder's folder is there. */
async function moveIn(staged: string, folder: string): Promise<boolean> {
  try {
    await renameWithRetry(staged, folder);
    return true;
  } catch (error) {
    // ENOTEMPTY or EEXIST: a folder with an owner in it. On Windows, any folder there, or one being deleted.
    const code = (error as NodeJS.ErrnoException).code;
    if (code === "ENOTEMPTY" || code === "EEXIST" || heldOnWindows(error)) return false;
    throw error;
  }
}

type FolderOwner =
  | { readonly kind: "empty" }
  | { readonly kind: "dead"; readonly file: string; readonly holder: LockHolder }
  | { readonly kind: "held"; readonly holder: LockHolder | undefined };

const OWNER_FILE = /^owner-[0-9a-f-]+\.json$/u;

/**
 * What holds `folder`: no owner ("empty", also for a folder gone since), an owner whose process is gone ("dead"), or
 * a running owner ("held"). A folder with anything else in it, or an owner file that cannot be read, reads as held by
 * an unknown holder and is left alone.
 */
async function folderOwner(folder: string): Promise<FolderOwner> {
  let entries: string[];
  try {
    entries = await readdir(folder);
  } catch {
    // Gone since the rename failed, or on Windows being deleted: the next rename tells which.
    return { kind: "empty" };
  }
  const [file] = entries;
  if (file === undefined) return { kind: "empty" };
  if (entries.length > 1 || !OWNER_FILE.test(file)) return { kind: "held", holder: undefined };
  const holder = parseHolder(await readFile(join(folder, file), "utf8").catch(() => ""));
  if (holder === undefined || processState(holder.pid) !== "gone") return { kind: "held", holder };
  return { kind: "dead", file, holder };
}

/**
 * Clears a folder with no owner, or one whose owner is gone; true when the next rename may take it, false while another
 * process deletes it or has it open (Windows), which the taker answers as busy.
 */
async function clear(folder: string, found: Exclude<FolderOwner, { kind: "held" }>): Promise<boolean> {
  try {
    if (found.kind === "dead") await unlink(join(folder, found.file));
    await rmdir(folder);
    return true;
  } catch (error) {
    // Another taker cleared it first and may hold it now (ENOENT, ENOTEMPTY or EEXIST): the next rename tells.
    const code = (error as NodeJS.ErrnoException).code;
    if (code === "ENOENT" || code === "ENOTEMPTY" || code === "EEXIST") return true;
    // On Windows, another process is deleting it or has it open: wait.
    if (heldOnWindows(error)) return false;
    throw error;
  }
}

/** Synchronous counterpart to {@link takeFolderLock} for {@link withHomeLockSync} when the native engine is unavailable. */
function takeFolderLockSync(
  folder: string,
  deadline: number,
): { readonly kind: "held"; readonly release: () => void } | { readonly kind: "busy"; readonly holder: LockHolder | undefined } {
  const token = randomUUID();
  const owner = `owner-${token}.json`;
  const staged = `${folder}.${token}.tmp`;
  mkdirSync(staged, { mode: 0o700 });
  try {
    replaceFileSync(join(staged, owner), holderText(), { mode: 0o600 });
    for (;;) {
      if (moveInSync(staged, folder)) {
        return { kind: "held", release: () => { letGo(folder, owner); } };
      }
      const found = folderOwnerSync(folder);
      if (found.kind !== "held" && clearSync(folder, found)) continue;
      if (Date.now() >= deadline) {
        return { kind: "busy", holder: found.kind === "empty" ? undefined : found.holder };
      }
      sleepSync(15);
    }
  } finally {
    try {
      rmSync(staged, { recursive: true, force: true });
    } catch {
      // Already moved into place or removed.
    }
  }
}

function moveInSync(staged: string, folder: string): boolean {
  try {
    renameWithRetrySync(staged, folder);
    return true;
  } catch (error) {
    const code = (error as NodeJS.ErrnoException).code;
    if (code === "ENOTEMPTY" || code === "EEXIST" || heldOnWindows(error)) return false;
    throw error;
  }
}

function folderOwnerSync(folder: string): FolderOwner {
  let entries: string[];
  try {
    entries = readdirSync(folder);
  } catch {
    return { kind: "empty" };
  }
  const [file] = entries;
  if (file === undefined) return { kind: "empty" };
  if (entries.length > 1 || !OWNER_FILE.test(file)) return { kind: "held", holder: undefined };
  let text = "";
  try {
    text = readFileSync(join(folder, file), "utf8");
  } catch {
    text = "";
  }
  const holder = parseHolder(text);
  if (holder === undefined || processState(holder.pid) !== "gone") return { kind: "held", holder };
  return { kind: "dead", file, holder };
}

function clearSync(folder: string, found: Exclude<FolderOwner, { kind: "held" }>): boolean {
  try {
    if (found.kind === "dead") unlinkSync(join(folder, found.file));
    rmdirSync(folder);
    return true;
  } catch (error) {
    const code = (error as NodeJS.ErrnoException).code;
    if (code === "ENOENT" || code === "ENOTEMPTY" || code === "EEXIST") return true;
    if (heldOnWindows(error)) return false;
    throw error;
  }
}

/** Removes this holder's owner file, then the folder unless a taker has moved its own in since. */
function letGo(folder: string, owner: string): void {
  try {
    unlinkSync(join(folder, owner));
  } catch {
    // Left in place, it names a process that ends soon, and the next taker after that clears it.
    return;
  }
  try {
    rmdirSync(folder);
  } catch {
    // Another's folder now, or on Windows held open a moment: an empty folder is cleared by the next taker.
  }
}
