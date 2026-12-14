import * as fs from "node:fs";
import * as fsPromises from "node:fs/promises";
import { mkdir, mkdtemp, readFile, readdir, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { leaveUntaken, UNTAKEN_EVENTS_DIR, UNTAKEN_WATCH_MARK } from "../../src/engine/index.js";
import { runClaudeHook } from "../../src/hosts/claude/index.js";
import { daemonLeftEventUntaken, engineRequestBody, parseEngineRequest, readDaemonState } from "../../src/runtime/index.js";
import { listenAsEngine, recordAsDaemon, testEngineEndpoint } from "../support/platform/engine-endpoint.js";
import { removeFolder } from "../support/platform/remove-folder.js";

// Share the spies across named and default imports and fs.promises. Each spy still runs the real operation.
vi.mock("node:fs/promises", async importOriginal => {
  const actual = await importOriginal<typeof fsPromises>();
  const readers = { open: vi.fn(actual.open), readFile: vi.fn(actual.readFile) };
  const observed = { ...actual, ...readers };
  return { ...observed, default: observed };
});
vi.mock("node:fs", async importOriginal => {
  const actual = await importOriginal<typeof fs>();
  const readers = {
    open: vi.fn(actual.open), openSync: vi.fn(actual.openSync),
    readFile: vi.fn(actual.readFile), readFileSync: vi.fn(actual.readFileSync),
    createReadStream: vi.fn(actual.createReadStream), openAsBlob: vi.fn(actual.openAsBlob),
    promises: (await import("node:fs/promises")).default,
  };
  const observed = { ...actual, ...readers };
  return { ...observed, default: observed };
});

const readers = [fsPromises.readFile, fsPromises.open, fs.readFile, fs.readFileSync,
  fs.open, fs.openSync, fs.createReadStream, fs.openAsBlob].map(reader => vi.mocked(reader));

let home: string;
let folder: string;
beforeEach(async () => {
  home = await mkdtemp(join(tmpdir(), "rr-untaken-"));
  folder = join(home, UNTAKEN_EVENTS_DIR);
  await mkdir(folder);
  await writeFile(join(folder, UNTAKEN_WATCH_MARK), "test-watch");
  vi.stubEnv("RERAIL_HOME", home);
  vi.stubEnv("RERAIL_ENGINE_SOCKET", undefined);
  vi.stubEnv("RERAIL_AUTOSTART", "0");
});

afterEach(async () => {
  for (const reader of readers) reader.mockReset();
  vi.unstubAllEnvs();
  await removeFolder(home);
});

function promptHook() {
  return runClaudeHook({
    cwd: home, session_id: "s", hook_event_name: "UserPromptSubmit", prompt_id: "next", prompt: "Continue",
  }, { storageRoot: join(home, "sessions"), daemonDeadline: 0, arrivedAt: 2_000 });
}

async function recordWatchingDaemon(socketPath: string, port?: number): Promise<string> {
  const stateFile = await recordAsDaemon(home, { socketPath, accessToken: "test-token", databasePath: join(home, "rerail.sqlite") });
  const state = await readDaemonState(stateFile);
  const listener = port === undefined ? {} : { port, url: `http://127.0.0.1:${port}/` };
  await writeFile(stateFile, JSON.stringify({ ...state, ...listener, untakenFolder: "test-watch" }));
  return stateFile;
}

it("does not open the daemon record when only the watch and taken markers remain", async () => {
  const stateFile = await recordWatchingDaemon(testEngineEndpoint(home));
  await writeFile(join(folder, "taken"), "0000000001000-1-1-1-2.json");
  for (const reader of readers) reader.mockClear();

  expect(await daemonLeftEventUntaken()).toBeUndefined();
  const opens = readers.flatMap(reader => reader.mock.calls.map(([path]) => path))
    .filter(path => resolve(path instanceof URL ? fileURLToPath(path) : String(path)) === stateFile);
  expect(opens).toHaveLength(0);
});

it("leaves its event behind one that arrives during the repository-start request", async () => {
  const socketPath = testEngineEndpoint(home);
  const closeEngine = await listenAsEngine(socketPath, "test-token");
  const requests: string[] = [];
  const server = createServer((request, response) => {
    const { pathname } = new URL(request.url ?? "/", "http://127.0.0.1");
    requests.push(`${request.method} ${pathname}`);
    if (requests.length !== 1 || requests[0] !== "GET /api/presentation") {
      response.writeHead(503).end();
      return;
    }
    // Leave the earlier event before the daemon answers the repository-start check.
    const earlier = engineRequestBody({ kind: "user-prompt", eventId: "earlier", sessionId: "s", text: "Start" });
    // This test assumes the hook still makes the repository-start request after its deadline expires. A hook
    // that skips it, or a file write and rename that outlast the presentation client's two-second timeout on a
    // busy runner, can fail the test even if the events stay in order.
    void leaveUntaken(home, process.pid, earlier, 1_000).then(
      () => response.writeHead(200, { "Content-Type": "application/json" }).end('{"presence":"compact","repositoryState":"started"}'),
      () => response.writeHead(500).end(),
    );
  });
  try {
    await new Promise<void>((resolve, reject) => server.once("error", reject).listen(0, "127.0.0.1", resolve));
    const address = server.address();
    if (address === null || typeof address === "string") throw new Error("Expected a loopback listener");
    await recordWatchingDaemon(socketPath, address.port);
    expect(await promptHook()).toEqual({});
    expect(requests).toEqual(["GET /api/presentation"]);
    const files = (await readdir(folder)).filter(name => name.endsWith(".json")).sort();
    const events = await Promise.all(files.map(async name => parseEngineRequest(JSON.parse(await readFile(join(folder, name), "utf8"))).event));
    expect(events.map(event => event.eventId)).toEqual(["earlier", "s:prompt:next"]);
  } finally {
    server.closeAllConnections();
    await Promise.all([new Promise(resolve => server.close(resolve)), closeEngine()]);
  }
});
