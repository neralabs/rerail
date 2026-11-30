/**
 * Port blocks for sandboxes: each sandbox owns a block of consecutive ports for its daemon and servers, so sandboxes
 * running at once, in separate vitest workers (processes), never overlap. A state file in the OS temp folder records the
 * blocks taken, guarded by a lock folder (mkdir is atomic). A block whose owner process is gone is free again, so a
 * crashed run does not leak ports.
 */
import { mkdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { randomUUID } from "node:crypto";

export const BLOCK_SIZE = 20;
/** Above the registered ports and below the OS's ephemeral range (32768 on Linux), so a block is rarely taken by a stray socket. */
const FIRST_PORT = 20000;
const BLOCK_COUNT = 500;
const LOCK_TIMEOUT_MS = 15_000;
/** A lock older than this was left by a process that died holding it. */
const STALE_LOCK_MS = 30_000;

interface Entry {
  first: number;
  pid: number;
  id: string;
}

const stateFile = (): string => join(tmpdir(), "rerail-journeys-ports.json");
const lockFolder = (): string => join(tmpdir(), "rerail-journeys-ports.lock");

const sleep = (ms: number): Promise<void> => new Promise((resolve) => setTimeout(resolve, ms));

function alive(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch (error) {
    return (error as NodeJS.ErrnoException).code === "EPERM";
  }
}

/** Removes the lock when its holder died with it held. */
function removeStaleLock(): void {
  try {
    if (Date.now() - statSync(lockFolder()).mtimeMs > STALE_LOCK_MS) rmSync(lockFolder(), { recursive: true, force: true });
  } catch {
    // The holder released it between our two calls: try again.
  }
}

/** Takes the lock, or false when another process holds it. */
function tryLock(): boolean {
  try {
    mkdirSync(lockFolder());
    return true;
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
    removeStaleLock();
    return false;
  }
}

async function withLock<T>(action: () => T): Promise<T> {
  const deadline = Date.now() + LOCK_TIMEOUT_MS;
  while (!tryLock()) {
    if (Date.now() > deadline) throw new Error(`timed out waiting for the port block lock ${lockFolder()}`);
    await sleep(20);
  }
  try {
    return action();
  } finally {
    rmSync(lockFolder(), { recursive: true, force: true });
  }
}

function readEntries(): Entry[] {
  try {
    const parsed = JSON.parse(readFileSync(stateFile(), "utf8")) as unknown;
    return Array.isArray(parsed) ? (parsed as Entry[]).filter((entry) => alive(entry.pid)) : [];
  } catch {
    return [];
  }
}

export interface PortBlock {
  first: number;
  count: number;
  release(): Promise<void>;
}

/** Takes the lowest free block of `BLOCK_SIZE` ports. */
export async function takePortBlock(): Promise<PortBlock> {
  const id = randomUUID();
  const first = await withLock(() => {
    const entries = readEntries();
    const taken = new Set(entries.map((entry) => entry.first));
    for (let index = 0; index < BLOCK_COUNT; index += 1) {
      const candidate = FIRST_PORT + index * BLOCK_SIZE;
      if (taken.has(candidate)) continue;
      writeFileSync(stateFile(), JSON.stringify([...entries, { first: candidate, pid: process.pid, id }]));
      return candidate;
    }
    throw new Error(`all ${BLOCK_COUNT} port blocks are taken`);
  });
  return {
    first,
    count: BLOCK_SIZE,
    release: () =>
      withLock(() => {
        writeFileSync(stateFile(), JSON.stringify(readEntries().filter((entry) => entry.id !== id)));
      }),
  };
}
