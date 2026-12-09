/**
 * Port blocks for sandboxes: each sandbox owns a block of consecutive ports for its daemon and servers, so sandboxes
 * running at once, in separate vitest workers (processes), never overlap. A state file records the blocks taken,
 * guarded by a lock file holding its owner's pid. Both live in a folder of the current user inside the temp folder
 * (`os.tmpdir()`, which a run may have pointed elsewhere), created private and refused if another user or a symlink
 * holds the path. A block whose owner process is gone is free again, so a crashed run does not leak ports.
 */
import { randomUUID } from "node:crypto";
import { lstatSync, mkdirSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir, userInfo } from "node:os";
import { join } from "node:path";

export const BLOCK_SIZE = 20;
/** Above the registered ports and below the OS's ephemeral range (32768 on Linux), so a block is rarely taken by a stray socket. */
const FIRST_PORT = 20000;
const BLOCK_COUNT = 500;
const LOCK_TIMEOUT_MS = 15_000;
/** A lock file nobody has written a pid into yet is its creator's, until it has stood this long. */
const UNWRITTEN_LOCK_MS = 5_000;

interface Entry {
  first: number;
  pid: number;
  id: string;
}

const sleep = (ms: number): Promise<void> => new Promise((resolve) => setTimeout(resolve, ms));

/** The folder's name carries the user, so two users of one machine never share one. */
function userId(): string {
  return typeof process.getuid === "function" ? String(process.getuid()) : userInfo().username.replace(/[^A-Za-z0-9._-]/gu, "_");
}

/** The user's private folder for port state; it is created on first use and refused when it is not ours. */
export function stateFolder(): string {
  const folder = join(tmpdir(), `rerail-journeys-${userId()}`);
  try {
    mkdirSync(folder, { mode: 0o700 });
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
  }
  requireOwnPlainFolder(folder);
  return folder;
}

/** Throws unless `folder` is a real folder (not a link) that the current user owns. */
function requireOwnPlainFolder(folder: string): void {
  const found = lstatSync(folder);
  if (found.isSymbolicLink() || !found.isDirectory()) throw new Error(`${folder} is not a plain folder; refusing to keep port state in it`);
  if (typeof process.getuid === "function" && found.uid !== process.getuid()) throw new Error(`${folder} belongs to another user; refusing to keep port state in it`);
}

function alive(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch (error) {
    return (error as NodeJS.ErrnoException).code === "EPERM";
  }
}

/** The pid a lock file names, or undefined while its creator has not written it (or when it holds nothing a pid reads from). */
function lockOwner(lock: string): number | undefined {
  const pid = Number.parseInt(readFileSync(lock, "utf8"), 10);
  return Number.isInteger(pid) && pid > 0 ? pid : undefined;
}

/** Whether `lock` was left by a process that is gone. */
function stale(lock: string): boolean {
  try {
    const pid = lockOwner(lock);
    return pid === undefined ? Date.now() - statSync(lock).mtimeMs > UNWRITTEN_LOCK_MS : !alive(pid);
  } catch {
    return false;
  }
}

/**
 * Removes `file` if it is a dead holder's, as the one worker holding the exclusive file `guard`, and answers whether
 * this worker held the guard. Only the guard's holder judges `file` and removes it, so what it removes is what it
 * judged, never a file another worker wrote meanwhile.
 */
function removeIfStale(file: string, guard: string): boolean {
  try {
    writeFileSync(guard, String(process.pid), { flag: "wx", mode: 0o600 });
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
    return false;
  }
  try {
    if (stale(file)) rmSync(file, { force: true });
  } finally {
    rmSync(guard, { force: true });
  }
  return true;
}

/**
 * Removes `lock` if it is still a dead holder's. Breaking a lock is exclusive: only the worker holding `lock.break`
 * judges the lock again and removes it, and nothing else removes a dead holder's lock. A `.break` whose holder is gone
 * (it died while breaking) is cleared the same way, by the one worker holding `lock.break.clear`: two workers that
 * both judged it a dead breaker's could otherwise remove, one after the other, the dead breaker's and then a live
 * breaker's. A `.clear` whose holder died is left. Nothing clears it, so nothing clears it wrongly; from then on a
 * dead breaker's `.break` stays, and a lock whose holder dies after that is waited for until `withLock` gives up.
 */
export function removeStale(lock: string): void {
  const breaking = `${lock}.break`;
  if (removeIfStale(lock, breaking)) return;
  if (stale(breaking)) removeIfStale(breaking, `${breaking}.clear`);
}

/** Takes the lock, or false when a live process holds it; a dead holder's lock is removed first. */
function tryLock(lock: string): boolean {
  try {
    writeFileSync(lock, String(process.pid), { flag: "wx", mode: 0o600 });
    return true;
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
    if (stale(lock)) removeStale(lock);
    return false;
  }
}

async function withLock<T>(folder: string, action: () => T): Promise<T> {
  const lock = join(folder, "lock");
  const deadline = Date.now() + LOCK_TIMEOUT_MS;
  while (!tryLock(lock)) {
    if (Date.now() > deadline) throw new Error(`timed out waiting for the port block lock ${lock}; when no journey is running, the lock files beside it are left over and can be removed`);
    await sleep(20);
  }
  try {
    return action();
  } finally {
    rmSync(lock, { force: true });
  }
}

function readEntries(folder: string): Entry[] {
  try {
    const parsed = JSON.parse(readFileSync(join(folder, "ports.json"), "utf8")) as unknown;
    return Array.isArray(parsed) ? (parsed as Entry[]).filter((entry) => alive(entry.pid)) : [];
  } catch {
    return [];
  }
}

/** Writes the state beside itself and renames it in, so a reader never sees half of it and a planted link is replaced, not followed. */
function writeEntries(folder: string, entries: Entry[]): void {
  const temporary = join(folder, `ports.${process.pid}.${randomUUID()}.tmp`);
  writeFileSync(temporary, JSON.stringify(entries), { flag: "wx", mode: 0o600 });
  renameSync(temporary, join(folder, "ports.json"));
}

export interface PortBlock {
  first: number;
  count: number;
  release(): Promise<void>;
}

/** Takes the lowest free block of `BLOCK_SIZE` ports. */
export async function takePortBlock(): Promise<PortBlock> {
  const folder = stateFolder();
  const id = randomUUID();
  const first = await withLock(folder, () => {
    const entries = readEntries(folder);
    const taken = new Set(entries.map((entry) => entry.first));
    for (let index = 0; index < BLOCK_COUNT; index += 1) {
      const candidate = FIRST_PORT + index * BLOCK_SIZE;
      if (taken.has(candidate)) continue;
      writeEntries(folder, [...entries, { first: candidate, pid: process.pid, id }]);
      return candidate;
    }
    throw new Error(`all ${BLOCK_COUNT} port blocks are taken`);
  });
  return {
    first,
    count: BLOCK_SIZE,
    release: () => withLock(folder, () => writeEntries(folder, readEntries(folder).filter((entry) => entry.id !== id))),
  };
}
