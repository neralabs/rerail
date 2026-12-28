import { readFile } from "node:fs/promises";
import { PassThrough, Readable } from "node:stream";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { runRerailEventStream } from "../../src/harness/event-stream.js";
import { runClaudeHook } from "../../src/hosts/claude/index.js";
import { runCodexHook } from "../../src/hosts/codex/index.js";
import { runCursorHook } from "../../src/hosts/cursor/index.js";
import { pendingPath } from "../../src/harness/index.js";
import * as fallback from "../../src/harness/hook-fallback.js";
import { RERAIL_EVENT_PROTOCOL_PREFACE } from "../../src/runtime/index.js";
import { temporaryDirectories } from "../support/hook-events.js";
import { closeNativeTestDaemons, daemonRequests, eventRequests, startNativeTestDaemon } from "../support/native-daemon.js";
import { startTestRepository, stopTestRepository } from "../support/started-repository.js";

// An installed event stream sends its frames to the daemon. A development checkout runs them in process.
vi.mock("../../src/engine/native/rerail-build.js", async importOriginal => ({
  ...await importOriginal<Record<string, unknown>>(),
  isMainRerailBuild: () => true,
}));

const temporaryDirectory = temporaryDirectories("rerail-requests-");
let cwd: string;

beforeEach(async () => {
  cwd = await temporaryDirectory({ started: false });
  startTestRepository(cwd);
  vi.stubEnv("RERAIL_ENGINE_SOCKET", undefined);
  await startNativeTestDaemon(cwd);
});

afterEach(async () => {
  vi.restoreAllMocks();
  vi.unstubAllEnvs();
  await closeNativeTestDaemons();
});

it.each([
  { host: "Codex", run: async () => {
    const session = { session_id: "s", cwd };
    await runCodexHook({ ...session, hook_event_name: "SessionStart", source: "startup" });
    await runCodexHook({ ...session, hook_event_name: "UserPromptSubmit", turn_id: "t", prompt: "hi" });
  } },
  { host: "Cursor", run: async () => {
    const session = { conversation_id: "s", workspace_roots: [cwd] };
    await runCursorHook({ ...session, hook_event_name: "sessionStart" });
    await runCursorHook({ ...session, hook_event_name: "beforeSubmitPrompt", prompt: "hi" });
  } },
  { host: "event stream", run: async () => {
    const session = { sessionId: "s", host: "claude-code", cwd };
    const input = Readable.from([
      `${RERAIL_EVENT_PROTOCOL_PREFACE}\n`,
      `${JSON.stringify({ event: { kind: "session-start", eventId: "start", session } })}\n`,
      `${JSON.stringify({ event: { kind: "user-prompt", eventId: "prompt", sessionId: "s", text: "hi" } })}\n`,
    ]);
    const output = new PassThrough();
    await runRerailEventStream({ workspaceRoot: cwd, input, output });
    expect(String(output.read())).toBe('{"eventId":"start","deliveries":[]}\n{"eventId":"prompt","deliveries":[]}\n');
  } },
])("$host sends the start and prompt without separate reads", async ({ run }) => {
  const { requests, eventAnswers } = await daemonRequests(run);
  expect(requests).toEqual([...eventRequests, ...eventRequests]);
  expect(eventAnswers).toEqual([200, 200]);
});

it("leaves Codex's waiting patch alone on a 204 without reading the start state again", async () => {
  const options = { storageRoot: cwd };
  const session = { cwd, session_id: "s", turn_id: "t" };
  const command = "apply_patch <<'PATCH'\n*** Begin Patch\n*** Update File: a.py\n@@\n-a\n+b\n*** End Patch\nPATCH";
  await runCodexHook({ ...session, hook_event_name: "PreToolUse", tool_name: "Bash", tool_use_id: "patch", tool_input: { command } }, options);
  const patches = pendingPath(cwd, "codex", "s").replace(/\.json$/, ".patches");
  const before = await readFile(patches);
  stopTestRepository(cwd);
  const local = vi.spyOn(fallback, "isRerailStarted");
  const { result, requests, eventAnswers } = await daemonRequests(() => runCodexHook({ ...session, hook_event_name: "Stop" }, options));
  expect(result).toEqual({});
  expect(requests).toEqual(eventRequests);
  expect(eventAnswers).toEqual([204]);
  expect(local).not.toHaveBeenCalled();
  expect(await readFile(patches)).toEqual(before);
});

it("finishes unused requests quietly when subagent hooks have no agent id", async () => {
  const log = vi.spyOn(process.stderr, "write");
  const { requests, eventAnswers } = await daemonRequests(async () => {
    for (const hook_event_name of ["SubagentStart", "SubagentStop"]) {
      expect(await runClaudeHook({ cwd, session_id: "s", hook_event_name })).toEqual({});
    }
  });
  expect(requests).toEqual([...eventRequests, ...eventRequests]);
  expect(eventAnswers).toEqual([204, 204]);
  await closeNativeTestDaemons();
  expect(log.mock.calls.filter(([line]) => String(line).startsWith("rerail: hook event "))).toEqual([]);
});
