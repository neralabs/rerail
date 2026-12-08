// Cursor's transcript state is replaced through a temporary file: a rename that fails leaves none behind. A state that
// does not parse costs the session a second read of its transcript, never a hook, and is named once without its text.
// node:fs/promises is spied on so the test can make the rename fail.
import { createHash } from "node:crypto";
import {
  close, closeSync, constants, fdatasync, fdatasyncSync, fstatSync, fsync, fsyncSync, openSync, readdirSync, readFileSync, statSync, type BigIntStats,
} from "node:fs";
import { type FileHandle, mkdir, mkdtemp, open, readdir, readFile, rename, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { AdapterEvent, AdapterSession, RerailEventLoop } from "../../../src/engine/index.js";
import { handleCursorEvent } from "../../../src/hosts/cursor/cursor-hook.js";
import { ingestCursorTranscript } from "../../../src/hosts/cursor/cursor-transcript.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

vi.mock("node:fs", { spy: true });
vi.mock("node:fs/promises", { spy: true });

const fileId = ({ dev, ino }: BigIntStats): string => `${dev}:${ino}`;

/** Whether the file whose id is `id` is at `path` now. */
function isAt(path: string, id: string): boolean {
  const stats = statSync(path, { bigint: true, throwIfNoEntry: false });
  return stats !== undefined && fileId(stats) === id;
}

/** The id of the file open as `fd` and the bytes it holds now, read at its path in `folder`, without assuming its name. */
function fileSnapshot(fd: number, folder: string): readonly [id: string, text: string] | undefined {
  const stats = fstatSync(fd, { bigint: true });
  if (!stats.isFile()) return undefined;
  const id = fileId(stats);
  const path = readdirSync(folder).map(name => join(folder, name)).find(each => isAt(each, id));
  return path === undefined ? undefined : [id, readFileSync(path, "utf8")];
}

/** Resolves once no file operation of this process is in flight: a step a writer took meanwhile has landed. */
async function fileOperationsSettled(): Promise<void> {
  for (let turn = 0; process.getActiveResourcesInfo().some(name => name.startsWith("FSReq")); turn += 1) {
    if (turn === 100_000) throw new Error("a file operation stayed in flight");
    await new Promise(resolve => setImmediate(resolve));
  }
}

/** Takes the bytes a snapshot read as on the disk, unless its file is at the published path by then. */
type Credit = (snapshot: ReturnType<typeof fileSnapshot>) => void;

/**
 * `fsync`, `fdatasync` and their synchronous forms: each covers the bytes its file held when it was asked for, and is
 * credited once it has completed and no other file operation is in flight, so a writer that put the file at its
 * path without waiting for the sync has it there by then.
 */
function watchFileSyncs(actual: typeof import("node:fs"), folder: string, credit: Credit): void {
  for (const [mocked, real] of [[fsync, actual.fsync], [fdatasync, actual.fdatasync]] as const) {
    vi.mocked(mocked).mockImplementation((fd, done) => {
      const snapshot = fileSnapshot(fd, folder);
      real(fd, error => {
        void fileOperationsSettled().then(() => {
          if (!error) credit(snapshot);
          done(error);
        }, (stuck: Error) => done(stuck));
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
      await fileOperationsSettled();
      credit(snapshot);
    });
  }
}

// Windows has neither flag: there a write-through open is asked for by a string flag with `s`.
const { O_SYNC = 0, O_DSYNC = 0 } = constants as Partial<typeof constants>;

/** Whether `flags`, as `open` takes them, open a file each write to which is on the disk once it completes. */
function writesThrough(flags: unknown): boolean {
  if (typeof flags === "string") return flags.includes("s");
  return typeof flags === "number" && (flags & (O_SYNC | O_DSYNC)) !== 0;
}

/**
 * Files opened with O_SYNC or O_DSYNC (`open` of node:fs/promises, `openSync`): every write through such a descriptor
 * is on the disk once it completes, so the bytes its file holds as it closes are credited once it has closed.
 */
function watchWriteThroughOpens(
  folder: string,
  credit: Credit,
  actual: { fs: typeof import("node:fs"); promises: typeof import("node:fs/promises") },
): void {
  const through = new Set<number>();
  const closing = (fd: number): (() => void) => {
    const snapshot = through.delete(fd) ? fileSnapshot(fd, folder) : undefined;
    return () => credit(snapshot);
  };
  vi.mocked(open).mockImplementation(async (path, flags, mode) => {
    const handle = await actual.promises.open(path, flags, mode);
    if (!writesThrough(flags)) return handle;
    through.add(handle.fd);
    // A FileHandle's close is a field of each handle, not a method of its prototype.
    const realClose = handle.close;
    vi.spyOn(handle, "close").mockImplementation(async () => {
      const closed = closing(handle.fd);
      await realClose();
      closed();
    });
    return handle;
  });
  vi.mocked(openSync).mockImplementation((path, flags, mode) => {
    const fd = actual.fs.openSync(path, flags, mode);
    if (writesThrough(flags)) through.add(fd);
    return fd;
  });
  vi.mocked(closeSync).mockImplementation(fd => {
    const closed = closing(fd);
    actual.fs.closeSync(fd);
    closed();
  });
  vi.mocked(close).mockImplementation((fd, done) => {
    const closed = closing(fd);
    actual.fs.close(fd, error => {
      if (!error) closed();
      done?.(error);
    });
  });
}

/**
 * The bytes each file in `folder` had on the disk while it was not at `published`, by file id, whichever way Node put
 * them there: a sync of the file (`watchFileSyncs`, `watchHandleSyncs`), or writes through a descriptor opened to
 * write through (`watchWriteThroughOpens`). A file already at `published` gets no credit: a crash before its bytes
 * reached the disk leaves a partial file at that path.
 */
async function watchDurableBytes(probe: string, folder: string, published: string): Promise<ReadonlyMap<string, string>> {
  const fs = await vi.importActual<typeof import("node:fs")>("node:fs");
  const promises = await vi.importActual<typeof import("node:fs/promises")>("node:fs/promises");
  const durable = new Map<string, string>();
  const credit: Credit = snapshot => {
    if (snapshot !== undefined && !isAt(published, snapshot[0])) durable.set(snapshot[0], snapshot[1]);
  };
  const handle = await open(probe, "w");
  await handle.close();
  // Node does not export the FileHandle constructor.
  const prototype = Object.getPrototypeOf(handle) as Pick<FileHandle, "sync" | "datasync">;
  watchFileSyncs(fs, folder, credit);
  watchHandleSyncs(prototype, folder, credit);
  watchWriteThroughOpens(folder, credit, { fs, promises });
  return durable;
}

const roots: string[] = [];
afterEach(async () => {
  for (const mocked of [rename, open]) vi.mocked(mocked).mockReset();
  for (const mocked of [fsync, fsyncSync, fdatasync, fdatasyncSync, openSync, close, closeSync]) vi.mocked(mocked).mockReset();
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
    const durable = await watchDurableBytes(join(storageRoot, "probe"), folder, mark);
    await ingestCursorTranscript({ hook_event_name: "beforeSubmitPrompt" }, session, { async ingest() { return []; } }, storageRoot);
    // Whatever call put the file there, the mark's path holds bytes that were on the disk before the file was there.
    const installed = await readFile(mark, "utf8");
    expect(durable.get(fileId(statSync(mark, { bigint: true }))), "bytes on the disk before publishing the transcript mark").toBe(installed);
    expect(JSON.parse(installed)).toEqual({ path: null, offset: 0, latestAssistantText: "", nativeTextMode: true });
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
