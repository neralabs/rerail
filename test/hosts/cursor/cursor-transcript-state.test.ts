// Cursor's transcript state is replaced through a temporary file: a rename that fails leaves none behind. A state that
// does not parse costs the session a second read of its transcript, never a hook, and is named once without its text.
// node:fs/promises is spied on so the test can make the rename fail.
import { createHash } from "node:crypto";
import { fstatSync, fsync, fsyncSync, readdirSync, readFileSync, statSync, type BigIntStats } from "node:fs";
import { mkdir, mkdtemp, open, readdir, readFile, rename, writeFile } from "node:fs/promises";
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

/** Read the bytes submitted to a sync, without assuming the temporary file's name. */
function syncSnapshot(fd: number, folder: string): readonly [string, string] | undefined {
  const stats = fstatSync(fd, { bigint: true });
  if (!stats.isFile()) return undefined;
  const id = fileId(stats);
  for (const name of readdirSync(folder)) {
    const path = join(folder, name);
    if (fileId(statSync(path, { bigint: true })) === id) return [id, readFileSync(path, "utf8")];
  }
  return undefined;
}

/** A file counts as synced only after the sync completes, and only for the bytes submitted to it. */
async function watchSyncs(probe: string, folder: string): Promise<ReadonlyMap<string, string>> {
  const actual = await vi.importActual<typeof import("node:fs")>("node:fs");
  const synced = new Map<string, string>();
  const remember = (snapshot: ReturnType<typeof syncSnapshot>) => {
    if (snapshot !== undefined) synced.set(...snapshot);
  };
  vi.mocked(fsync).mockImplementation((fd, done) => {
    const snapshot = syncSnapshot(fd, folder);
    actual.fsync(fd, error => {
      if (!error) remember(snapshot);
      done(error);
    });
  });
  vi.mocked(fsyncSync).mockImplementation(fd => {
    const snapshot = syncSnapshot(fd, folder);
    actual.fsyncSync(fd);
    remember(snapshot);
  });
  const handle = await open(probe, "w");
  // Node does not export the FileHandle constructor.
  const prototype = Object.getPrototypeOf(handle) as Pick<typeof handle, "sync">;
  const sync = prototype.sync;
  vi.spyOn(prototype, "sync").mockImplementation(async function (this: typeof handle) {
    const snapshot = syncSnapshot(this.fd, folder);
    await sync.call(this);
    remember(snapshot);
  });
  await handle.close();
  return synced;
}

const roots: string[] = [];
afterEach(async () => {
  vi.mocked(rename).mockReset();
  vi.mocked(fsync).mockReset();
  vi.mocked(fsyncSync).mockReset();
  vi.restoreAllMocks();
  vi.unstubAllEnvs();
  await Promise.all(roots.splice(0).map(root => removeFolder(root)));
});

describe("Cursor's transcript state", () => {
  it("publishes the complete transcript mark only after those bytes have been synced", async () => {
    const storageRoot = await mkdtemp(join(tmpdir(), "rerail-cursor-state-"));
    roots.push(storageRoot);
    const session = { host: "cursor", sessionId: "session-1", cwd: storageRoot } satisfies AdapterSession;
    const folder = join(storageRoot, "cursor-pending");
    const mark = join(folder, `${createHash("sha256").update(session.sessionId).digest("hex")}.json.transcript`);
    const synced = await watchSyncs(join(storageRoot, "probe"), folder);
    const fs = await vi.importActual<typeof import("node:fs/promises")>("node:fs/promises");
    let published: string | undefined;
    vi.mocked(rename).mockImplementation(async (from, to) => {
      if (to === mark) {
        const id = fileId(statSync(from, { bigint: true }));
        published = readFileSync(from, "utf8");
        expect(synced.get(id), "bytes synced before publishing the transcript mark").toBe(published);
      }
      await fs.rename(from, to);
    });
    await ingestCursorTranscript({ hook_event_name: "beforeSubmitPrompt" }, session, { async ingest() { return []; } }, storageRoot);
    expect(published).toBeDefined();
    const installed = await readFile(mark, "utf8");
    expect(installed).toBe(published);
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
  const readAgain = ": Rerail starts it again from the transcript's first line";
  const where = ", where Rerail keeps how far it read this Cursor session's transcript, ";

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
    expect(logged).toEqual([expect.objectContaining({ host: "cursor", event: "postToolUse", reason: `${state}${where}is no JSON${readAgain}` })]);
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
    expect(await failures(home)).toEqual([expect.objectContaining({ event: "preToolUse", reason: `${state}${where}is not what Rerail writes there${readAgain}` })]);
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
