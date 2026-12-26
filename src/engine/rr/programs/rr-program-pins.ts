/** An OS lock per open use. An installer can see other processes' uses, and a crash releases them without a timer. */
import { randomUUID } from "node:crypto";
import { existsSync, mkdirSync, readdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import { LOCKS_DIR } from "../../native/file-lock.js";
import { loadNativeBinding, type NativeExclusiveFileLock } from "../../native/native.js";

const folder = (home: string): string => join(home, LOCKS_DIR, "rr-programs");

/** A fresh name is never reused, so deleting a released lock cannot strand a waiter on the old file. */
function release(path: string, lock: NativeExclusiveFileLock): void {
  lock.release();
  try {
    rmSync(path, { force: true });
  } catch {
    // A later eviction can take and remove this unlocked file.
  }
}

export function pinImage(home: string, key: string): () => void {
  const path = join(folder(home), `${key}.${randomUUID()}`);
  try {
    mkdirSync(folder(home), { recursive: true, mode: 0o700 });
    const lock = loadNativeBinding().tryLockExclusive(path);
    if (lock !== null && existsSync(path)) return () => release(path, lock);
    lock?.release();
  } catch {
    // A read-only home can still supply an image. This process also tracks its own open sessions.
  }
  return () => undefined;
}

/** Called under the publication lock. A lock we can take belongs to a session that ended. */
export function pinnedImages(home: string): Set<string> {
  const pins = new Set<string>();
  const directory = folder(home);
  if (!existsSync(directory)) return pins;
  for (const name of readdirSync(directory)) {
    const key = /^([0-9a-f]{64})\.[0-9a-f-]{36}$/u.exec(name)?.[1];
    if (key === undefined) continue;
    const path = join(directory, name);
    const lock = loadNativeBinding().tryLockExclusive(path);
    if (lock === null) pins.add(key);
    else release(path, lock);
  }
  return pins;
}
