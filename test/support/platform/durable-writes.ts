import type * as Fs from "node:fs";
import type * as Promises from "node:fs/promises";
import { isAbsolute, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { onTestFinished, vi } from "vitest";

const fs = await vi.importActual<typeof Fs>("node:fs");

type Flags = string | number | undefined;
type OpenedFile = { path: string; flags: Flags };
type FileCall =
  | ({ kind: "open" } & OpenedFile)
  | { kind: "write"; path: string; durable: boolean; flags: Flags }
  | { kind: "flush"; path: string }
  | { kind: "publish"; path: string; from: string };

type After = (result: unknown) => void;
type Before = (call: FileCall) => After | void;
type Prepare = (args: unknown[]) => After | void;

let watching: { root: string; before: Before } | undefined;
const opened = new Map<number, OpenedFile>();

/** A fault or observation is scoped to one test's scratch folder, including its descendants. */
export function watchFileCalls(root: string, before: Before): void {
  watching = { root, before };
  onTestFinished(() => {
    watching = undefined;
    opened.clear();
  });
}

function report(call: FileCall): After | void {
  if (!watching) return;
  const rel = relative(watching.root, call.path);
  if (rel === ".." || rel.startsWith(`..${sep}`) || isAbsolute(rel)) return;
  return watching.before(call);
}

export function filePath(value: unknown): string | undefined {
  if (typeof value === "string") return resolve(value);
  if (Buffer.isBuffer(value)) return resolve(value.toString());
  if (value instanceof URL) return fileURLToPath(value);
  return undefined;
}

function flagsOf(value: unknown): Flags {
  return typeof value === "string" || typeof value === "number" ? value : undefined;
}

export function exclusiveFile(flags: Flags): boolean {
  if (typeof flags === "string") return /^(?:[wa]x|x[wa])\+?$/u.test(flags);
  const { O_CREAT, O_EXCL } = fs.constants;
  return flags !== undefined && (flags & (O_CREAT | O_EXCL)) === (O_CREAT | O_EXCL);
}

function writesThrough(flags: Flags): boolean {
  if (typeof flags === "string") return /^(?:rs|sr|as|sa)\+?$/u.test(flags);
  if (flags === undefined) return false;
  return [fs.constants.O_SYNC, fs.constants.O_DSYNC].some(bit => bit > 0 && (flags & bit) === bit);
}

function fileOf(value: unknown): OpenedFile | undefined {
  if (typeof value === "number") return opened.get(value);
  const path = filePath(value);
  return path === undefined ? undefined : { path, flags: undefined };
}

function opening([value, mode]: unknown[]): After | void {
  const path = filePath(value);
  if (path === undefined) return;
  const file = { path, flags: flagsOf(mode) };
  const after = report({ ...file, kind: "open" });
  return result => {
    if (typeof result === "number") opened.set(result, file);
    after?.(result);
  };
}

function writing(file: OpenedFile | undefined, options: unknown): After | void {
  if (!file) return;
  const opts = typeof options === "object" && options !== null ? options : {};
  const flags = file.flags ?? flagsOf(Reflect.get(opts, "flag"));
  const durable = Reflect.get(opts, "flush") === true || writesThrough(flags);
  return report({ kind: "write", path: file.path, flags, durable });
}

function flush(file: OpenedFile | undefined): After | void {
  if (file) return report({ kind: "flush", path: file.path });
}

function publishing([source, target]: unknown[]): After | void {
  const from = filePath(source);
  const path = filePath(target);
  if (from !== undefined && path !== undefined) return report({ kind: "publish", from, path });
}

type Callable = (...args: never[]) => unknown;

function callWithCallback(fn: Callable, receiver: unknown, args: unknown[], prepare: Prepare): unknown {
  const callback: unknown = args.at(-1);
  if (typeof callback !== "function") return Reflect.apply(fn, receiver, args);
  let after: ReturnType<Prepare>;
  try {
    after = prepare(args);
  } catch (error) {
    queueMicrotask(() => Reflect.apply(callback, undefined, [error]));
    return;
  }
  return Reflect.apply(fn, receiver, [...args.slice(0, -1), (error: unknown, ...values: unknown[]) => {
    if (error == null) after?.(values[0]);
    return Reflect.apply(callback, undefined, [error, ...values]);
  }]);
}

function finish(result: unknown, after: ReturnType<Prepare>): unknown {
  if (result instanceof Promise) return result.then((value: unknown) => { after?.(value); return value; });
  after?.(result);
  return result;
}

function wrap<F extends Callable>(fn: F, prepare: Prepare, style: "sync" | "promise" | "callback" = "sync"): F {
  function run(receiver: unknown, args: unknown[]): unknown {
    const after = prepare(args);
    return finish(Reflect.apply(fn, receiver, args), after);
  }
  async function promised(receiver: unknown, args: unknown[]): Promise<unknown> {
    return await run(receiver, args);
  }
  return new Proxy(fn, {
    apply(target, receiver: unknown, args: unknown[]): unknown {
      if (!watching) return Reflect.apply(target, receiver, args);
      if (style === "callback") return callWithCallback(target, receiver, args, prepare);
      return style === "promise" ? promised(receiver, args) : run(receiver, args);
    },
  });
}

function trackedHandle(handle: Promises.FileHandle, file: OpenedFile): Promises.FileHandle {
  const written = () => writing(file, undefined);
  const writeFile: Prepare = ([, options]) => writing(file, options);
  const flushed = () => flush(file);
  const fd = handle.fd;
  return Object.assign(handle, {
    close: wrap(handle.close, () => () => { opened.delete(fd); }, "promise"),
    sync: wrap(handle.sync, flushed, "promise"),
    datasync: wrap(handle.datasync, flushed, "promise"),
    write: wrap(handle.write, written, "promise"),
    writev: wrap(handle.writev, written, "promise"),
    writeFile: wrap(handle.writeFile, writeFile, "promise"),
    appendFile: wrap(handle.appendFile, writeFile, "promise"),
  });
}

/** Use Node's public promise calls and the methods on the handle actually returned by open. */
export function observingPromises(real: typeof Promises) {
  const publishingAsync = (fn: typeof real.rename) => wrap(fn, publishing, "promise");
  const writingAsync = <F extends Callable>(fn: F) => wrap(fn, ([file, , options]) => writing(fileOf(file), options), "promise");
  return {
    ...real,
    open: async (path: Fs.PathLike, flags?: string | number, mode?: Fs.Mode) => {
      if (!watching) return await real.open(path, flags, mode);
      const after = opening([path, flags]);
      const handle = await real.open(path, flags, mode);
      after?.(handle.fd);
      return trackedHandle(handle, { path: resolve(path instanceof URL ? fileURLToPath(path) : path.toString()), flags });
    },
    writeFile: writingAsync(real.writeFile),
    appendFile: writingAsync(real.appendFile),
    rename: publishingAsync(real.rename),
    link: publishingAsync(real.link),
  };
}

/** Both named and default imports reach the same public calls. */
export function observingFs(real: typeof Fs) {
  const written: Prepare = ([file]) => writing(fileOf(file), undefined);
  const writeFile: Prepare = ([file, , options]) => writing(fileOf(file), options);
  const flushed: Prepare = ([fd]) => flush(fileOf(fd));
  const closed: Prepare = ([fd]) => () => { if (typeof fd === "number") opened.delete(fd); };
  const calls = {
    ...real,
    openSync: wrap(real.openSync, opening),
    open: wrap(real.open, opening, "callback"),
    closeSync: wrap(real.closeSync, closed),
    close: wrap(real.close, closed, "callback"),
    writeSync: wrap(real.writeSync, written),
    write: wrap(real.write, written, "callback"),
    writevSync: wrap(real.writevSync, written),
    writev: wrap(real.writev, written, "callback"),
    writeFileSync: wrap(real.writeFileSync, writeFile),
    writeFile: wrap(real.writeFile, writeFile, "callback"),
    appendFileSync: wrap(real.appendFileSync, writeFile),
    appendFile: wrap(real.appendFile, writeFile, "callback"),
    fsyncSync: wrap(real.fsyncSync, flushed),
    fsync: wrap(real.fsync, flushed, "callback"),
    fdatasyncSync: wrap(real.fdatasyncSync, flushed),
    fdatasync: wrap(real.fdatasync, flushed, "callback"),
    renameSync: wrap(real.renameSync, publishing),
    rename: wrap(real.rename, publishing, "callback"),
    linkSync: wrap(real.linkSync, publishing),
    link: wrap(real.link, publishing, "callback"),
    promises: observingPromises(real.promises),
  };
  return { ...calls, default: calls };
}

function identity(stat: Fs.BigIntStats): string {
  return `${stat.dev}:${stat.ino}`;
}

function statAt(path: string) {
  return fs.lstatSync(path, { bigint: true, throwIfNoEntry: false });
}

/** Read an image of a scratch file without requiring the writer to grant read access before publishing. */
function image(path: string, stat: Fs.BigIntStats): Buffer {
  const mode = Number(stat.mode & 0o7777n);
  if (process.platform === "win32" || (mode & 0o400) !== 0) return fs.readFileSync(path);
  fs.chmodSync(path, mode | 0o400);
  try {
    return fs.readFileSync(path);
  } finally {
    fs.chmodSync(path, mode);
  }
}

export function onlyFileIn(folder: string): string | undefined {
  if (!statAt(folder)?.isDirectory()) return undefined;
  const entries = fs.readdirSync(folder);
  return entries.length === 1 && entries[0] !== undefined ? join(folder, entries[0]) : undefined;
}

function readImage(path: string | undefined): Buffer | undefined {
  if (path === undefined) return undefined;
  const stat = statAt(path);
  return stat?.isFile() ? image(path, stat) : undefined;
}

function waitsForDisk(call: FileCall): boolean {
  return call.kind === "flush" || (call.kind === "write" && call.durable);
}

/**
 * Model a crash just as the destination is published, assuming its directory entry survives. Read the real bytes
 * at each successful durability barrier. The crash image contains only those bytes, not later buffered writes.
 */
export function watchPublication(root: string, target: string, member: (path: string) => string | undefined = path => path) {
  const synced = new Map<string, Buffer>();
  let first: { hadTarget: boolean; old: Buffer | undefined; recovered: Buffer | undefined } | undefined;
  let barriers = 0;
  function save(path: string): void {
    barriers += 1;
    const stat = statAt(path);
    if (stat?.isFile()) synced.set(identity(stat), image(path, stat));
  }
  function beforePublish(from: string): After {
    const staged = member(from);
    const stat = staged === undefined ? undefined : statAt(staged);
    const recovered = stat === undefined ? undefined : synced.get(identity(stat));
    const old = readImage(member(target));
    const hadTarget = statAt(target) !== undefined;
    return () => { first ??= { hadTarget, old, recovered }; };
  }
  watchFileCalls(root, call => {
    if (waitsForDisk(call)) return () => { save(call.path); };
    if (call.kind === "publish" && relative(target, call.path) === "") return beforePublish(call.from);
  });
  return { publication: () => first, barriers: () => barriers };
}

export function refuseFileOperation(root: string, kind: "write" | "flush" | "publish", error: Error): () => boolean {
  let refused = false;
  watchFileCalls(root, call => {
    if (refused || !matches(call)) return;
    refused = true;
    throw error;
  });
  function matches(call: FileCall): boolean {
    return kind === "flush" ? waitsForDisk(call) : call.kind === kind;
  }
  return () => refused;
}
