/**
 * What a crash-safe write must show: the file it put in place reached the disk, whole, before it was put in place.
 * A sync and a datasync each make a file's text durable, so either counts, and a writer may call either. Each watcher
 * stands in for those calls until the case ends, recording at each one the file it syncs and what stood at the watched
 * path at that moment; nothing reaches the disk, which no case here needs.
 */
import { type BigIntStats, fstatSync, lstatSync } from "node:fs";
import { lstat, open, rm } from "node:fs/promises";
import { join } from "node:path";
import { type MockedFunction, onTestFinished, vi } from "vitest";

/** One sync or datasync as it ran: the synced file's inode and size, and the inode then at the watched path. */
export interface Synced {
  readonly ino: bigint;
  readonly size: bigint;
  /** The inode at the watched path as the sync ran; undefined while no file was there. */
  readonly there: bigint | undefined;
}

const missing = (error: unknown): boolean => error instanceof Error && "code" in error && error.code === "ENOENT";

async function inodeAt(path: string): Promise<bigint | undefined> {
  try {
    return (await lstat(path, { bigint: true })).ino;
  } catch (error) {
    if (missing(error)) return undefined;
    throw error;
  }
}

function inodeAtSync(path: string): bigint | undefined {
  try {
    return lstatSync(path, { bigint: true }).ino;
  } catch (error) {
    if (missing(error)) return undefined;
    throw error;
  }
}

/** The part of an open file handle a sync is watched through. */
interface WatchedHandle {
  sync(): Promise<void>;
  datasync(): Promise<void>;
  stat(options: { bigint: true }): Promise<BigIntStats>;
}

/**
 * Records each sync and datasync of an open file handle (node:fs/promises) until the case ends. `folder` holds a probe
 * file for a moment: FileHandle is not exported, and its prototype is that of any open handle.
 */
export async function watchHandleSyncs(folder: string, watched: string): Promise<Synced[]> {
  const probe = await open(join(folder, "durable-writes-probe"), "w");
  const prototype = Object.getPrototypeOf(probe) as WatchedHandle;
  await probe.close();
  await rm(join(folder, "durable-writes-probe"));
  const seen: Synced[] = [];
  for (const call of ["sync", "datasync"] as const) {
    const spy = vi.spyOn(prototype, call).mockImplementation(async function (this: WatchedHandle) {
      const { ino, size } = await this.stat({ bigint: true });
      seen.push({ ino, size, there: await inodeAt(watched) });
    });
    onTestFinished(() => {
      spy.mockRestore();
    });
  }
  return seen;
}

/**
 * Records each call of `syncs`, the test file's mocked `fsyncSync` and `fdatasyncSync` (`vi.mock("node:fs", { spy:
 * true })`), until the case ends.
 */
export function watchDescriptorSyncs(syncs: readonly MockedFunction<(descriptor: number) => void>[], watched: string): Synced[] {
  const seen: Synced[] = [];
  for (const sync of syncs) {
    sync.mockImplementation((descriptor) => {
      const { ino, size } = fstatSync(descriptor, { bigint: true });
      seen.push({ ino, size, there: inodeAtSync(watched) });
    });
    onTestFinished(() => {
      sync.mockReset();
    });
  }
  return seen;
}
