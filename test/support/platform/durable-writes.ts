import { fstatSync, lstatSync } from "node:fs";
import { onTestFinished, vi } from "vitest";

/** The synced file and the inode at the watched name when the flush finished. */
export interface Synced {
  readonly ino: bigint;
  readonly size: bigint;
  readonly there: bigint | undefined;
}

type Flush = (descriptor: number, request?: unknown) => unknown;
interface NativeFlushes {
  fsync: Flush;
  fdatasync: Flush;
}

const flushNames = ["fsync", "fdatasync"] as const;

function hasFlushes(value: unknown): value is NativeFlushes {
  return typeof value === "object" && value !== null && flushNames.every(name => typeof Reflect.get(value, name) === "function");
}

/** Node's shared filesystem binding, below the callback, promise, and synchronous JS APIs. */
function nativeFlushes(): NativeFlushes {
  const binding: unknown = Reflect.get(process, "binding");
  if (typeof binding !== "function") throw new Error("Node no longer exposes its filesystem binding to tests");
  const fs: unknown = Reflect.apply(binding, process, ["fs"]);
  if (!hasFlushes(fs)) throw new Error("Node's filesystem binding no longer exposes fsync and fdatasync");
  return fs;
}

function inodeAt(path: string): bigint | undefined {
  try {
    return lstatSync(path, { bigint: true }).ino;
  } catch (error) {
    if (error instanceof Error && "code" in error && error.code === "ENOENT") return undefined;
    throw error;
  }
}

function watchCallback(request: unknown, completed: () => void): void {
  if (typeof request !== "object" || request === null || !("oncomplete" in request)) return;
  const callback = request.oncomplete;
  if (typeof callback !== "function") return;
  request.oncomplete = function (this: object, ...args: unknown[]) {
    if (args[0] == null) completed();
    return Reflect.apply(callback, this, args);
  };
}

function observeFlush(flush: Flush, record: (descriptor: number) => void): Flush {
  return (descriptor, request) => {
    const completed = (): void => record(descriptor);
    if (request === undefined) {
      const result = flush(descriptor);
      completed();
      return result;
    }
    watchCallback(request, completed);
    const result = flush(descriptor, request);
    if (!(result instanceof Promise)) return result;
    return result.then((value: unknown) => {
      completed();
      return value;
    });
  };
}

/**
 * Observe real flushes at the point Node reports success. This also sees a flush inside writeFile and checks the
 * actual descriptor and destination name, without inferring durability from a call to a particular JS export.
 */
export function watchFileSyncs(watched: string): Synced[] {
  const seen: Synced[] = [];
  const record = (descriptor: number): void => {
    const { ino, size } = fstatSync(descriptor, { bigint: true });
    seen.push({ ino, size, there: inodeAt(watched) });
  };
  const fs = nativeFlushes();
  for (const name of flushNames) {
    const flush = observeFlush(fs[name], record);
    const observer = vi.spyOn(fs, name).mockImplementation(flush);
    onTestFinished(() => { observer.mockRestore(); });
  }
  return seen;
}

/** Refuses the next flush, whichever Node API requested it. */
export function refuseFileSyncOnce(error: Error): void {
  const fs = nativeFlushes();
  for (const name of flushNames) {
    const spy = vi.spyOn(fs, name).mockImplementationOnce(() => { throw error; });
    onTestFinished(() => { spy.mockRestore(); });
  }
}
