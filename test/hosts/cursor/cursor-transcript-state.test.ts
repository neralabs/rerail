// Cursor's transcript state is replaced through a temporary file: a rename that fails leaves none behind. A state that
// does not parse costs the session a second read of its transcript, never a hook, and is named once without its text.
// node:fs/promises is spied on so the test can make the rename fail.
import { createHash } from "node:crypto";
import * as observedFs from "node:fs";
import {
  close, closeSync, constants, createWriteStream, fdatasync, fdatasyncSync, fstatSync, fsync, fsyncSync, open as openCallback, openSync,
  readdirSync, readFileSync, rename as renameCallback, renameSync, statSync, type BigIntStats, type Mode, type OpenMode, type PathLike,
} from "node:fs";
import { appendFile, type FileHandle, mkdir, mkdtemp, open, readdir, readFile, rename, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { AdapterEvent, AdapterSession, RerailEventLoop } from "../../../src/engine/index.js";
import { handleCursorEvent } from "../../../src/hosts/cursor/cursor-hook.js";
import { ingestCursorTranscript } from "../../../src/hosts/cursor/cursor-transcript.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

// Each function of node:fs is a spy over Node's own, and its classes stay Node's: `{ spy: true }` spies on the methods
// of Node's own WriteStream.prototype, and a stream whose `open` is not Node's waits for it to emit "open", which
// Node's never does, so a write stream never opens.
vi.mock("node:fs", async importOriginal => {
  const actual = await importOriginal<typeof import("node:fs")>();
  const spied: Record<string, unknown> = { ...actual };
  for (const [name, value] of Object.entries(actual)) {
    if (typeof value !== "function" || /^[A-Z]/u.test(name)) continue;
    // A function's own members, as `realpathSync.native`, stay on its spy.
    spied[name] = Object.assign(vi.fn(function (this: unknown, ...args: unknown[]): unknown {
      return Reflect.apply(value, this, args);
    }), value);
  }
  return { ...spied, default: spied };
});
vi.mock("node:fs/promises", { spy: true });

const fileId = ({ dev, ino }: BigIntStats): string => `${dev}:${ino}`;

/** Whether the file whose id is `id` is at `path` now. */
function isAt(path: string, id: string): boolean {
  const stats = statSync(path, { bigint: true, throwIfNoEntry: false });
  return stats !== undefined && fileId(stats) === id;
}

/** The id of the file open as `fd` and the bytes it holds now, read at its path in `folder`, without assuming its name. */
function fileSnapshot(fd: number, folder: string): readonly [id: string, bytes: Buffer] | undefined {
  const stats = fstatSync(fd, { bigint: true });
  if (!stats.isFile()) return undefined;
  const id = fileId(stats);
  const path = readdirSync(folder).map(name => join(folder, name)).find(each => isAt(each, id));
  return path === undefined ? undefined : [id, readFileSync(path)];
}

/** Takes the bytes a snapshot read as on the disk, unless its file is at the published path by then. */
type Credit = (snapshot: ReturnType<typeof fileSnapshot>) => void;

/** Credit the bytes each sync covers when that operation completes. Unrelated file operations do not matter. */
function watchFileSyncs(actual: typeof import("node:fs"), folder: string, credit: Credit): void {
  for (const [mocked, real] of [[fsync, actual.fsync], [fdatasync, actual.fdatasync]] as const) {
    vi.mocked(mocked).mockImplementation((fd, done) => {
      const snapshot = fileSnapshot(fd, folder);
      real(fd, error => {
        if (!error) credit(snapshot);
        done(error);
      });
    });
  }
  for (const [mocked, real] of [[fsyncSync, actual.fsyncSync], [fdatasyncSync, actual.fdatasyncSync]] as const) {
    vi.mocked(mocked).mockImplementation(fd => {
      const snapshot = fileSnapshot(fd, folder);
      real(fd);
      credit(snapshot);
    });
  }
}

/** A FileHandle's `sync` and `datasync`, each credited as `watchFileSyncs` credits a sync. */
function watchHandleSyncs(prototype: Pick<FileHandle, "sync" | "datasync">, folder: string, credit: Credit): void {
  for (const method of ["sync", "datasync"] as const) {
    const real = prototype[method];
    vi.spyOn(prototype, method).mockImplementation(async function (this: FileHandle) {
      const snapshot = fileSnapshot(this.fd, folder);
      await real.call(this);
      credit(snapshot);
    });
  }
}

// Windows has neither constant. There libuv reads two bits of its own as FILE_FLAG_WRITE_THROUGH: UV_FS_O_DSYNC
// (0x04000000) and UV_FS_O_SYNC (0x08000000). A string flag with `s` asks for a write-through open on every system.
const { O_SYNC = 0, O_DSYNC = 0 } = constants as Partial<typeof constants>;
const WRITE_THROUGH = process.platform === "win32" ? 0x0400_0000 | 0x0800_0000 : O_SYNC | O_DSYNC;

/** Whether `flags`, as `open` takes them, open a file each write to which is on the disk once it completes. */
function writesThrough(flags: unknown): boolean {
  if (typeof flags === "string") return flags.includes("s");
  return typeof flags === "number" && (flags & WRITE_THROUGH) !== 0;
}

type OpenDone = (error: NodeJS.ErrnoException | null, fd: number) => void;
type FinishWrite = (success: boolean) => void;
type BeginWrite = (fd: unknown) => FinishWrite | undefined;
type WriteState = { pending: number; failed: boolean };
/** Records that `fd` was opened with `flags`: whether each write through it is on the disk once it completes. */
type Opened = (fd: number, flags: unknown) => void;

function watchCallbackOpens(realOpen: typeof openCallback, opened: Opened): void {
  vi.mocked(openCallback).mockImplementation((...args:
    | [PathLike, OpenDone]
    | [PathLike, OpenMode | undefined, OpenDone]
    | [PathLike, OpenMode | undefined, Mode | undefined | null, OpenDone]
  ) => {
    if (args.length === 2) return realOpen(...args);
    const [path, flags] = args;
    const done = args.length === 3 ? args[2] : args[3];
    const settled: OpenDone = (error, fd) => {
      if (error === null) opened(fd, flags);
      done(error, fd);
    };
    if (args.length === 3) realOpen(path, flags, settled);
    else realOpen(path, flags, args[2], settled);
  });
}

function watchHandleWrites(handle: FileHandle, beginWrite: BeginWrite): void {
  for (const name of ["write", "writev", "writeFile", "appendFile"] as const) {
    // Keep Node's overloads. All of them return a promise that settles after the write.
    const real = handle[name];
    vi.spyOn(handle, name).mockImplementation(new Proxy(real, {
      async apply(target, receiver, args: unknown[]) {
        const finish = beginWrite(handle.fd);
        let success = false;
        try {
          const result: unknown = await Reflect.apply(target, receiver, args);
          success = true;
          return result;
        } finally {
          finish?.(success);
        }
      },
    }));
  }
}

const CALLBACK_WRITES = ["write", "writev", "writeFile", "appendFile"] as const;
const SYNC_WRITES = ["writeSync", "writevSync", "writeFileSync", "appendFileSync"] as const;

function watchDescriptorWrites(fs: typeof observedFs, beginWrite: (args: readonly unknown[]) => FinishWrite | undefined): void {
  for (const name of CALLBACK_WRITES) {
    vi.spyOn(observedFs, name).mockImplementation(new Proxy(fs[name], {
      apply(target, receiver, args: unknown[]) {
        const done = args.at(-1);
        if (typeof done !== "function") return Reflect.apply(target, receiver, args);
        const finish = beginWrite(args);
        if (!finish) return Reflect.apply(target, receiver, args);
        const completed = (error: unknown, ...values: unknown[]): void => {
          finish(error == null);
          Reflect.apply(done, undefined, [error, ...values]);
        };
        try {
          return Reflect.apply(target, receiver, [...args.slice(0, -1), completed]);
        } catch (error) {
          finish(false);
          throw error;
        }
      },
    }));
  }
  for (const name of SYNC_WRITES) {
    vi.spyOn(observedFs, name).mockImplementation(new Proxy(fs[name], {
      apply(target, receiver, args: unknown[]) {
        const finish = beginWrite(args);
        let success = false;
        try {
          const result: unknown = Reflect.apply(target, receiver, args);
          success = true;
          return result;
        } finally {
          finish?.(success);
        }
      },
    }));
  }
}

function observeWrites(through: Map<number, WriteState>, folder: string, credit: Credit): BeginWrite {
  return fd => {
    if (typeof fd !== "number") return undefined;
    const state = through.get(fd);
    if (state === undefined) return undefined;
    state.pending += 1;
    return success => {
      state.pending -= 1;
      if (!success) state.failed = true;
      // A snapshot might include bytes from another write that has not completed or that failed.
      if (state.pending === 0 && !state.failed && through.get(fd) === state) credit(fileSnapshot(fd, folder));
    };
  };
}

type BeginCall = (args: readonly unknown[]) => FinishWrite | undefined;

const isPathLike = (value: unknown): value is PathLike => typeof value === "string" || value instanceof URL || Buffer.isBuffer(value);

/** Whether `options`, as `writeFile` and `appendFile` take them, have the call sync the file before it completes. */
const flushes = (options: unknown): boolean => typeof options === "object" && options !== null && "flush" in options && options.flush === true;

/** The id of the file at `path` and the bytes it holds now; undefined when no file is there. */
function pathSnapshot(path: PathLike): ReturnType<typeof fileSnapshot> {
  const stats = statSync(path, { bigint: true, throwIfNoEntry: false });
  return stats?.isFile() === true ? [fileId(stats), readFileSync(path)] : undefined;
}

/**
 * A `writeFile` or `appendFile` to a path with `flush: true` syncs the file before it completes, so the bytes it leaves
 * are on the disk once it succeeds, as a synced descriptor's are, whether it takes a callback, returns or settles.
 */
function observeFlushedPathWrites(credit: Credit): BeginCall {
  return ([path, , options]) => {
    if (!isPathLike(path) || !flushes(options)) return undefined;
    return success => {
      if (success) credit(pathSnapshot(path));
    };
  };
}

/**
 * When a write stream made with `options` has its bytes on the disk: once it finishes, when each of its writes is on
 * the disk as it completes, through an `fd` option (a number or a FileHandle) opened to write through or `flags` that
 * open one so; else once it closes with no error, when it syncs its descriptor before closing it (`flush: true`).
 * Given an `fd`, Node ignores `flags`.
 */
function durableAt(options: unknown, through: ReadonlyMap<number, WriteState>): "finish" | "close" | undefined {
  if (typeof options !== "object" || options === null) return undefined;
  const fd: unknown = Reflect.get(options, "fd");
  const number: unknown = typeof fd === "object" && fd !== null ? Reflect.get(fd, "fd") : fd;
  const eachThrough = fd === undefined ? writesThrough(Reflect.get(options, "flags")) : typeof number === "number" && through.has(number);
  if (eachThrough) return "finish";
  return flushes(options) ? "close" : undefined;
}

/**
 * The bytes of a durable stream's file are on the disk when `durableAt` says. The file is the descriptor's, read when
 * the stream has finished writing and before Node syncs and closes it: given an `fd` option, Node writes there and
 * ignores the path. Node's stream writes through its own `fs`, which no spy here sees. A stream that is not durable
 * leaves its bytes in the cache until its descriptor is synced.
 */
function watchDurableStreams(real: typeof createWriteStream, folder: string, credit: Credit, through: ReadonlyMap<number, WriteState>): void {
  vi.mocked(createWriteStream).mockImplementation((path, options) => {
    const stream = real(path, options);
    const at = durableAt(options, through);
    if (at !== undefined) {
      let written: ReturnType<typeof fileSnapshot>;
      stream.once("finish", () => {
        // Node sets `fd` on an open stream; its types do not declare it.
        const fd: unknown = Reflect.get(stream, "fd");
        written = typeof fd === "number" ? fileSnapshot(fd, folder) : undefined;
        if (at === "finish") credit(written);
      });
      stream.once("close", () => {
        if (at === "close" && stream.errored === null) credit(written);
      });
    }
    return stream;
  });
}

/** `real`, a promise write, with `beginWrite` told of each call and whether it succeeded. */
function settledWrites<A extends unknown[]>(real: (...args: A) => Promise<void>, beginWrite: BeginCall): (...args: A) => Promise<void> {
  return async (...args) => {
    const finish = beginWrite(args);
    let success = false;
    try {
      await real(...args);
      success = true;
    } finally {
      finish?.(success);
    }
  };
}

/**
 * A write-through descriptor's completed writes are durable even if the descriptor is still open, and so are those of a
 * completed write to a path that flushes (`observeFlushedPathWrites`) and of a durable stream closed with no error
 * (`watchDurableStreams`). A descriptor number opened again without writing through loses its mark.
 */
function watchWriteThroughOpens(
  folder: string,
  credit: Credit,
  actual: { fs: typeof observedFs; promises: typeof import("node:fs/promises") },
): void {
  const through = new Map<number, WriteState>();
  const opened: Opened = (fd, flags) => {
    if (writesThrough(flags)) through.set(fd, { pending: 0, failed: false });
    else through.delete(fd);
  };
  const beginWrite = observeWrites(through, folder, credit);
  const beginFlushed = observeFlushedPathWrites(credit);
  watchCallbackOpens(actual.fs.open, opened);
  watchDurableStreams(actual.fs.createWriteStream, folder, credit, through);
  watchDescriptorWrites(actual.fs, args => beginWrite(args[0]) ?? beginFlushed(args));
  vi.mocked(writeFile).mockImplementation(settledWrites(actual.promises.writeFile, beginFlushed));
  vi.mocked(appendFile).mockImplementation(settledWrites(actual.promises.appendFile, beginFlushed));
  vi.mocked(open).mockImplementation(async (path, flags, mode) => {
    const handle = await actual.promises.open(path, flags, mode);
    opened(handle.fd, flags);
    if (writesThrough(flags)) {
      watchHandleWrites(handle, beginWrite);
      const realClose = handle.close;
      vi.spyOn(handle, "close").mockImplementation(() => {
        through.delete(handle.fd);
        return realClose();
      });
    }
    return handle;
  });
  vi.mocked(openSync).mockImplementation((path, flags, mode) => {
    const fd = actual.fs.openSync(path, flags, mode);
    opened(fd, flags);
    return fd;
  });
  vi.mocked(closeSync).mockImplementation(fd => {
    through.delete(fd);
    actual.fs.closeSync(fd);
  });
  vi.mocked(close).mockImplementation((fd, done) => {
    through.delete(fd);
    actual.fs.close(fd, done);
  });
}

function resolvedPath(path: PathLike): string {
  if (typeof path === "string") return resolve(path);
  if (Buffer.isBuffer(path)) return resolve(path.toString());
  return resolve(fileURLToPath(path));
}

/**
 * A sync that completes while a rename is in flight did not make publication safe. `renaming` is told the id of each
 * file a rename is about to put at the published path.
 */
function watchMarkRenames(
  actual: { fs: typeof import("node:fs"); promises: typeof import("node:fs/promises") },
  published: string,
  durable: Map<string, Buffer>,
  renaming: (id: string, from: PathLike) => void,
): void {
  const publishedPath = resolve(published);
  const beforeRename = (from: PathLike, to: PathLike): (() => void) | undefined => {
    if (resolvedPath(to) !== publishedPath) return undefined;
    const stats = statSync(from, { bigint: true, throwIfNoEntry: false });
    if (stats === undefined) return undefined;
    const id = fileId(stats);
    renaming(id, from);
    const bytes = durable.get(id);
    return () => {
      if (bytes === undefined) durable.delete(id);
      else durable.set(id, bytes);
    };
  };
  vi.mocked(rename).mockImplementation(async (from, to) => {
    const commit = beforeRename(from, to);
    await actual.promises.rename(from, to);
    commit?.();
  });
  vi.mocked(renameCallback).mockImplementation((from, to, done) => {
    const commit = beforeRename(from, to);
    actual.fs.rename(from, to, error => {
      if (!error) commit?.();
      done(error);
    });
  });
  vi.mocked(renameSync).mockImplementation((from, to) => {
    const commit = beforeRename(from, to);
    actual.fs.renameSync(from, to);
    commit?.();
  });
}

/** A file a rename put at the published path: its bytes, and those of them on the disk when it was renamed in. */
interface Install {
  readonly bytes: Buffer;
  readonly durable: Buffer | undefined;
}

/**
 * What a reader could see at the published path, and what was on the disk first. `durable`: the bytes a sync or
 * write-through open put on disk before the file was published, by file id. `early`: the bytes of each file found at
 * the published path that no rename put there, looked for at each sync, each durable write and each rename to that
 * path, which is where a writer that makes the file there before its rename shows it to readers. `installs`: each file
 * a rename put there, as a reader then saw it, and what of it was on the disk.
 */
async function watchDurableBytes(
  probe: string,
  folder: string,
  published: string,
): Promise<{ durable: ReadonlyMap<string, Buffer>; early: readonly Buffer[]; installs: readonly Install[] }> {
  const fs = await vi.importActual<typeof import("node:fs")>("node:fs");
  const promises = await vi.importActual<typeof import("node:fs/promises")>("node:fs/promises");
  const durable = new Map<string, Buffer>();
  const renamedIn = new Set<string>();
  const early: Buffer[] = [];
  const installs: Install[] = [];
  const look = (): void => {
    const stats = statSync(published, { bigint: true, throwIfNoEntry: false });
    if (stats !== undefined && !renamedIn.has(fileId(stats))) early.push(readFileSync(published));
  };
  const credit: Credit = snapshot => {
    look();
    if (snapshot !== undefined && !isAt(published, snapshot[0])) durable.set(snapshot[0], snapshot[1]);
  };
  const handle = await open(probe, "w");
  await handle.close();
  // Node does not export the FileHandle constructor.
  const prototype = Object.getPrototypeOf(handle) as Pick<FileHandle, "sync" | "datasync">;
  watchFileSyncs(fs, folder, credit);
  watchHandleSyncs(prototype, folder, credit);
  watchWriteThroughOpens(folder, credit, { fs, promises });
  watchMarkRenames({ fs, promises }, published, durable, (id, from) => {
    look();
    renamedIn.add(id);
    installs.push({ bytes: readFileSync(from), durable: durable.get(id) });
  });
  return { durable, early, installs };
}

const roots: string[] = [];
afterEach(async () => {
  for (const mocked of [rename, renameCallback, renameSync, open, writeFile, appendFile]) vi.mocked(mocked).mockReset();
  for (const mocked of [fsync, fsyncSync, fdatasync, fdatasyncSync, openCallback, openSync, close, closeSync, createWriteStream]) vi.mocked(mocked).mockReset();
  for (const name of [...CALLBACK_WRITES, ...SYNC_WRITES]) vi.mocked(observedFs[name]).mockReset();
  vi.restoreAllMocks();
  vi.unstubAllEnvs();
  await Promise.all(roots.splice(0).map(root => removeFolder(root)));
});

describe("Cursor's transcript state", () => {
  it("publishes the complete transcript mark only after those bytes are on the disk", async () => {
    const storageRoot = await mkdtemp(join(tmpdir(), "rerail-cursor-state-"));
    roots.push(storageRoot);
    const session = { host: "cursor", sessionId: "session-1", cwd: storageRoot } satisfies AdapterSession;
    const folder = join(storageRoot, "cursor-pending");
    const mark = join(folder, `${createHash("sha256").update(session.sessionId).digest("hex")}.json.transcript`);
    const { durable, early, installs } = await watchDurableBytes(join(storageRoot, "probe"), folder, mark);
    await ingestCursorTranscript({ hook_event_name: "beforeSubmitPrompt" }, session, { async ingest() { return []; } }, storageRoot);
    const installed = await readFile(mark);
    expect(early.map(bytes => bytes.toString("utf8")), "transcript marks a reader saw before the durable one was renamed in").toEqual([]);
    expect(durable.get(fileId(statSync(mark, { bigint: true }))), "bytes on the disk before publishing the transcript mark").toEqual(installed);
    expect(installs.length, "renames that installed the transcript mark").toBeGreaterThan(0);
    expect(installs, "each transcript mark a rename installed, and its bytes on the disk then").toEqual(installs.map(() => ({ bytes: installed, durable: installed })));
    expect(JSON.parse(installed.toString("utf8"))).toEqual({ path: null, offset: 0, latestAssistantText: "", nativeTextMode: true });
  });

  it("leaves no temporary file behind a rename that failed", async () => {
    const storageRoot = await mkdtemp(join(tmpdir(), "rerail-cursor-state-"));
    roots.push(storageRoot);
    vi.mocked(rename).mockRejectedValueOnce(Object.assign(new Error("EXDEV: cross-device link not permitted"), { code: "EXDEV" }));
    const session = { host: "cursor", sessionId: "session-1", cwd: storageRoot } satisfies AdapterSession;
    const runtime = {} as RerailEventLoop; // Never reached: a prompt submission only records Cursor's text mode.
    await expect(ingestCursorTranscript({ hook_event_name: "beforeSubmitPrompt" }, session, runtime, storageRoot)).rejects.toThrow(/EXDEV/u);
    const temporary = (await readdir(storageRoot, { recursive: true })).filter(name => name.endsWith(".tmp"));
    expect(temporary).toEqual([]);
  });
});

describe("a Cursor transcript state that does not parse", () => {
  const line = (role: string, text: string) => JSON.stringify({ role, message: { content: [{ type: "text", text }] } });
  const prompt = (text: string) => line("user", `<timestamp>t</timestamp>\n<user_query>\n${text}\n</user_query>`);
  const tool = (id: string) => ({ tool_use_id: id, tool_name: "Shell", tool_input: { command: "ls" } });
  /** What Rerail writes after the state's path and reason. */
  const readAgain = ". Rerail rewrote it; the transcript is read again from its first line";
  const where = " (how far Rerail has read this Cursor session's transcript) ";

  function recordingLoop(): RerailEventLoop & { events: AdapterEvent[] } {
    const events: AdapterEvent[] = [];
    return {
      events,
      async ingest(event) {
        events.push(event);
        return [];
      },
    };
  }

  /** A session in a Rerail home of its own, its transcript holding `text`. */
  async function session(text: string): Promise<{ home: string; storage: string; state: string; transcript: string; common: Record<string, unknown> }> {
    const root = await mkdtemp(join(tmpdir(), "rerail-cursor-state-"));
    roots.push(root);
    const home = join(root, "home");
    vi.stubEnv("RERAIL_HOME", home);
    const transcript = join(root, "transcript.jsonl");
    await writeFile(transcript, text);
    const storage = join(root, "sessions");
    const state = join(storage, "cursor-pending", `${createHash("sha256").update("cursor-session").digest("hex")}.json.transcript`);
    return { home, storage, state, transcript, common: { conversation_id: "cursor-session", generation_id: "g1", cwd: root } };
  }

  /** The lines of the hook failure log in `home`, which `rerail status` reads. */
  async function failures(home: string): Promise<unknown[]> {
    return (await readFile(join(home, "hook-failures.jsonl"), "utf8")).trim().split("\n").map(entry => JSON.parse(entry) as unknown);
  }

  it("costs the session a second read of its transcript, never a hook, and is named once without its text", async () => {
    const { home, storage, state, transcript, common } = await session(`${prompt("prompt one")}\n${line("assistant", "Qm7Lx2Vb9Rk4 is the build tag.")}\n`);
    const hook = { ...common, transcript_path: transcript };
    const loop = recordingLoop();
    await handleCursorEvent({ ...hook, ...tool("t1"), hook_event_name: "preToolUse" }, loop, storage);
    const before = loop.events.map(event => event.eventId);
    // The quote that opens the kept reply changed, as a hand edit leaves it: the parser's message quotes the reply.
    await writeFile(state, (await readFile(state, "utf8")).replace('"latestAssistantText":"', '"latestAssistantText":#'));
    await writeFile(transcript, `${prompt("prompt two")}\n${line("assistant", "answer two")}\n`, { flag: "a" });
    await handleCursorEvent({ ...hook, ...tool("t1"), hook_event_name: "postToolUse", tool_output: "a" }, loop, storage);
    await handleCursorEvent({ ...hook, ...tool("t2"), hook_event_name: "preToolUse" }, loop, storage);

    // Before, every hook from the result on failed on the state, and none of these events after the first call was recorded.
    const after = loop.events.slice(before.length);
    expect(after.map(event => event.kind)).toEqual(["user-prompt", "assistant-message", "user-prompt", "assistant-message", "result", "call"]);
    // The lines read again keep their ids, so the daemon, which drops an id it holds, records each line once.
    expect(after.slice(0, 2).map(event => event.eventId)).toEqual(before.slice(0, 2));
    const logged = await failures(home);
    expect(logged).toEqual([expect.objectContaining({ host: "cursor", event: "postToolUse", reason: `Damaged file ${state}${where}is not valid JSON${readAgain}` })]);
    expect(JSON.stringify(logged)).not.toContain("Qm7Lx2");
    expect(JSON.parse(await readFile(state, "utf8"))).toMatchObject({ latestAssistantText: "answer two" });
  });

  it("is named once, and put back to the start, by hooks that name no transcript", async () => {
    const { home, storage, state, common } = await session("");
    // JSON, but not what Rerail writes there: a field taken out by hand.
    await mkdir(dirname(state), { recursive: true });
    await writeFile(state, JSON.stringify({ path: null, offset: 0, nativeTextMode: false }));
    const loop = recordingLoop();
    await handleCursorEvent({ ...common, ...tool("t1"), hook_event_name: "preToolUse" }, loop, storage);
    await handleCursorEvent({ ...common, ...tool("t1"), hook_event_name: "postToolUse", tool_output: "a" }, loop, storage);

    expect(loop.events.map(event => event.kind)).toEqual(["call", "result"]);
    expect(await failures(home)).toEqual([expect.objectContaining({ event: "preToolUse", reason: `Damaged file ${state}${where}is valid JSON but not in the format Rerail writes${readAgain}` })]);
    expect(JSON.parse(await readFile(state, "utf8"))).toEqual({ path: null, offset: 0, latestAssistantText: "", nativeTextMode: false });
  });

  it("reads the transcript of a session that sends its own text only until its next prompt marks it again", async () => {
    const { storage, state, transcript, common } = await session(`${prompt("prompt one")}\n${line("assistant", "answer one")}\n`);
    const hook = { ...common, transcript_path: transcript };
    const loop = recordingLoop();
    await handleCursorEvent({ ...hook, hook_event_name: "beforeSubmitPrompt", prompt: "prompt one" }, loop, storage);
    await handleCursorEvent({ ...hook, hook_event_name: "afterAgentResponse", text: "answer one" }, loop, storage);
    const sent = loop.events.length;
    // The state no longer parses, though its text still reads "nativeTextMode":true: nothing is read from it.
    await writeFile(state, (await readFile(state, "utf8")).replace('"latestAssistantText":"', '"latestAssistantText":#'));
    await handleCursorEvent({ ...hook, ...tool("t1"), hook_event_name: "preToolUse" }, loop, storage);

    // The cost the docs name: the prompt and reply its hooks sent come again, under the transcript's ids.
    expect(loop.events.slice(sent).map(event => event.kind)).toEqual(["user-prompt", "assistant-message", "call"]);
    const read = loop.events.length;
    await writeFile(transcript, `${prompt("prompt two")}\n${line("assistant", "answer two")}\n`, { flag: "a" });
    await handleCursorEvent({ ...hook, hook_event_name: "beforeSubmitPrompt", prompt: "prompt two" }, loop, storage);
    await handleCursorEvent({ ...hook, ...tool("t2"), hook_event_name: "preToolUse" }, loop, storage);

    // Its next prompt marks it again, and the transcript is read no more.
    expect(loop.events.slice(read).map(event => event.kind)).toEqual(["user-prompt", "call"]);
    expect(JSON.parse(await readFile(state, "utf8"))).toMatchObject({ nativeTextMode: true });
  });
});
