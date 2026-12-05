import { constants, fstatSync, lstatSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { onTestFinished, vi } from "vitest";

/** The durable file and the inode at the watched name when its contents reached storage. */
export interface Synced {
  readonly ino: bigint;
  readonly size: bigint;
  readonly there: bigint | undefined;
}

type BindingCall = (...args: unknown[]) => unknown;
const flushNames = ["fsync", "fdatasync"] as const;
const opens = ["open", "openFileHandle"] as const;
const writes = [["writeBuffer", 5], ["writeString", 4], ["writeBuffers", 3], ["writeFileUtf8", -1]] as const;
const bindingNames = [...flushNames, ...opens, ...writes.map(([name]) => name)] as const;
type Filesystem = Record<typeof bindingNames[number], BindingCall>;

function hasFilesystemCalls(value: unknown): value is Filesystem {
  return typeof value === "object" && value !== null && bindingNames.every(name => typeof Reflect.get(value, name) === "function");
}

/** The shared boundary below Node's synchronous, callback, promise and buffered filesystem APIs. */
function nativeFilesystem(): Filesystem {
  const binding: unknown = Reflect.get(process, "binding");
  if (typeof binding !== "function") throw new Error("Node no longer exposes its filesystem binding to tests");
  const fs: unknown = Reflect.apply(binding, process, ["fs"]);
  if (!hasFilesystemCalls(fs)) throw new Error("Node's filesystem binding no longer exposes the calls these tests observe");
  return fs;
}

function statAt(path: string) {
  return lstatSync(path, { bigint: true, throwIfNoEntry: false });
}

function watchCallback(request: unknown, completed: (result: unknown) => void): void {
  if (typeof request !== "object" || request === null || !("oncomplete" in request)) return;
  const callback = request.oncomplete;
  if (typeof callback !== "function") return;
  request.oncomplete = function (this: object, ...args: unknown[]) {
    if (args[0] == null) completed(args[1]);
    return Reflect.apply(callback, this, args);
  };
}

function observeCompletion(call: BindingCall, requestIndex: number, record: (args: unknown[], result: unknown) => void): BindingCall {
  return (...args) => {
    const request = args[requestIndex];
    watchCallback(request, value => record(args, value));
    const result = call(...args);
    if (request === undefined) record(args, result);
    if (!(result instanceof Promise)) return result;
    return result.then((value: unknown) => {
      record(args, value);
      return value;
    });
  };
}

function spy(name: keyof Filesystem, change: (call: BindingCall) => BindingCall): void {
  const fs = nativeFilesystem();
  const original = fs[name];
  const mock = vi.spyOn(fs, name).mockImplementation(change(original));
  onTestFinished(() => { mock.mockRestore(); });
}

function watchFlushes(record: (descriptor: number) => void): void {
  for (const name of flushNames) {
    spy(name, call => observeCompletion(call, 1, ([fd]) => {
      if (typeof fd === "number") record(fd);
    }));
  }
}

function descriptorOf(opened: unknown): number | undefined {
  if (typeof opened === "number") return opened;
  if (typeof opened === "object" && opened !== null && "fd" in opened && typeof opened.fd === "number") return opened.fd;
  return undefined;
}

/** The OS can promise durability at write completion instead of through a separate flush. */
function writeThrough(flags: unknown): boolean {
  if (typeof flags !== "number") return false;
  return [constants.O_SYNC, constants.O_DSYNC].some(bit => bit > 0 && (flags & bit) === bit);
}

type Written = { readonly file: number | string; readonly durable: boolean };

function writtenFile(file: unknown): number | string | undefined {
  if (typeof file === "number" || typeof file === "string") return file;
  if (Buffer.isBuffer(file)) return file.toString();
  return undefined;
}

function watchOpenFlags(): Set<number> {
  const synchronous = new Set<number>();
  for (const name of opens) {
    spy(name, call => observeCompletion(call, 3, ([, flags], opened) => {
      const fd = descriptorOf(opened);
      if (fd === undefined || fd < 0) return;
      // A later open can reuse the number of a descriptor that has closed.
      synchronous.delete(fd);
      if (writeThrough(flags)) synchronous.add(fd);
    }));
  }
  return synchronous;
}

function writeAt([first, , flags]: unknown[], synchronous: ReadonlySet<number>): Written | undefined {
  const file = writtenFile(first);
  if (file === undefined) return undefined;
  return { file, durable: typeof file === "number" ? synchronous.has(file) : writeThrough(flags) };
}

function watchWrites(record: (write: Written) => void): void {
  const synchronous = watchOpenFlags();
  for (const [name, request] of writes) {
    spy(name, call => observeCompletion(call, request, (args, count) => {
      if (name !== "writeFileUtf8" && !(typeof count === "number" && count > 0)) return;
      const write = writeAt(args, synchronous);
      if (write !== undefined) record(write);
    }));
  }
}

function statOf(file: Written["file"]) {
  return typeof file === "number" ? fstatSync(file, { bigint: true }) : statAt(file);
}

/** Records successful durability barriers, together with the file and the name visible at completion. */
export function watchFileSyncs(watched: string): Synced[] {
  const seen: Synced[] = [];
  const record = (file: Written["file"]): void => {
    const stat = statOf(file);
    if (stat?.isFile()) seen.push({ ino: stat.ino, size: stat.size, there: statAt(watched)?.ino });
  };
  watchFlushes(record);
  watchWrites(({ file, durable }) => { if (durable) record(file); });
  return seen;
}

function fileWithInode(folder: string, ino: bigint): string | undefined {
  if (!statAt(folder)?.isDirectory()) return undefined;
  return readdirSync(folder).map(name => join(folder, name)).find(path => statAt(path)?.ino === ino);
}

/** Read the durable bytes of a newly published file. An ordinary write after a flush invalidates those bytes. */
export function watchNewFileContents(watched: string): () => string | undefined {
  const contents = new Map<bigint, string>();
  const record = ({ file, durable }: Written): void => {
    const stat = statOf(file);
    if (!stat?.isFile()) return;
    if (!durable) {
      contents.delete(stat.ino);
      return;
    }
    if (statAt(watched) !== undefined) return;
    const path = fileWithInode(dirname(watched), stat.ino);
    if (path !== undefined) contents.set(stat.ino, readFileSync(path, "utf8"));
  };
  watchFlushes(file => record({ file, durable: true }));
  watchWrites(record);
  return () => {
    const published = statAt(watched);
    return published === undefined ? undefined : contents.get(published.ino);
  };
}

function refuseWrites(refuse: (args: unknown[]) => void): void {
  for (const [name] of writes) {
    spy(name, call => (...args) => {
      refuse(args);
      return call(...args);
    });
  }
}

function failOnce(error: Error): () => void {
  let armed = true;
  return () => {
    if (!armed) return;
    armed = false;
    throw error;
  };
}

/** Refuse the next data write, including a direct write, a vector write or the UTF-8 fast path. */
export function refuseFileWriteOnce(error: Error): void {
  refuseWrites(failOnce(error));
}

/** Refuse the next durability barrier, whether it is a flush or a write that would wait for storage. */
export function refuseFileSyncOnce(error: Error): void {
  const fail = failOnce(error);
  const synchronous = watchOpenFlags();
  for (const name of flushNames) {
    spy(name, call => (...args) => {
      fail();
      return call(...args);
    });
  }
  refuseWrites(args => { if (writeAt(args, synchronous)?.durable) fail(); });
}
