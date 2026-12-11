import { mkdir, mkdtemp, open, readFile, readdir, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { leaveUntaken, UNTAKEN_EVENTS_DIR, UNTAKEN_WATCH_MARK } from "../../src/engine/index.js";
import { runClaudeHook } from "../../src/hosts/claude/index.js";
import { daemonLeftEventUntaken, engineRequestBody, parseEngineRequest, readDaemonState } from "../../src/runtime/index.js";
import { listenAsEngine, recordAsDaemon, testEngineEndpoint } from "../support/platform/engine-endpoint.js";
import { removeFolder } from "../support/platform/remove-folder.js";

vi.mock("node:fs/promises", { spy: true });
const readRepositoryState = vi.hoisted(() => vi.fn());
vi.mock("../../src/presentation/session-presentation.js", async () => ({
  ...await vi.importActual<typeof import("../../src/presentation/session-presentation.js")>("../../src/presentation/session-presentation.js"),
  readRepositoryState,
}));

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
  vi.restoreAllMocks();
  vi.unstubAllEnvs();
  vi.unstubAllGlobals();
  await removeFolder(home);
});

function promptHook() {
  return runClaudeHook({
    cwd: home, session_id: "s", hook_event_name: "UserPromptSubmit", prompt_id: "next", prompt: "Continue",
  }, { storageRoot: join(home, "sessions"), daemonDeadline: 0, arrivedAt: 2_000 });
}

async function recordWatchingDaemon(socketPath: string): Promise<string> {
  const stateFile = await recordAsDaemon(home, { socketPath, accessToken: "test-token", databasePath: join(home, "rerail.sqlite") });
  const state = await readDaemonState(stateFile);
  await writeFile(stateFile, JSON.stringify({ ...state, untakenFolder: "test-watch" }));
  return stateFile;
}

it("does not open the daemon record when checking for an untaken event that is not there", async () => {
  const stateFile = await recordWatchingDaemon(testEngineEndpoint(home));
  const stateUrl = pathToFileURL(stateFile).href;
  vi.mocked(readFile).mockClear();
  vi.mocked(open).mockClear();

  expect(await daemonLeftEventUntaken()).toBeUndefined();
  const opens = [...vi.mocked(readFile).mock.calls, ...vi.mocked(open).mock.calls]
    .filter(([path]) => path instanceof URL ? path.href === stateUrl : String(path) === stateFile);
  expect(opens).toHaveLength(0);
});

it("leaves its event behind one that arrives during the repository-start request", async () => {
  const socketPath = testEngineEndpoint(home);
  await recordWatchingDaemon(socketPath);
  const closeEngine = await listenAsEngine(socketPath, "test-token");
  // Write the earlier event after the first look, before the same hook gets its start answer.
  readRepositoryState.mockImplementationOnce(async () => {
    const earlier = engineRequestBody({ kind: "user-prompt", eventId: "earlier", sessionId: "s", text: "Start" });
    await leaveUntaken(home, process.pid, earlier, 1_000);
    return "started";
  });
  const fetch = vi.fn(() => Promise.resolve(new Response(null, { status: 503 })));
  vi.stubGlobal("fetch", fetch);
  try {
    expect(await promptHook()).toEqual({});
    expect(fetch).not.toHaveBeenCalled();
    const files = (await readdir(folder)).filter(name => name.endsWith(".json")).sort();
    const events = await Promise.all(files.map(async name => parseEngineRequest(JSON.parse(await readFile(join(folder, name), "utf8"))).event));
    expect(events.map(event => event.eventId)).toEqual(["earlier", "s:prompt:next"]);
  } finally {
    await closeEngine();
  }
});
