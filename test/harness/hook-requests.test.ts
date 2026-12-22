import { readFile } from "node:fs/promises";
import { once } from "node:events";
import { type IncomingMessage, request } from "node:http";
import { setImmediate } from "node:timers/promises";
import { join } from "node:path";
import { PassThrough, Readable } from "node:stream";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { runRerailEventStream } from "../../src/harness/event-stream.js";
import { runClaudeHook } from "../../src/hosts/claude/index.js";
import { runCodexHook } from "../../src/hosts/codex/index.js";
import { runCursorHook } from "../../src/hosts/cursor/index.js";
import { pendingPath } from "../../src/harness/index.js";
import * as fallback from "../../src/harness/hook-fallback.js";
import { DAEMON_ACCESS_HEADER, engineRequestBody, readDaemonState, RERAIL_EVENT_PROTOCOL_PREFACE } from "../../src/runtime/index.js";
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

/** A POST /events to the test daemon; with `pid`, its headers ask the start check first; without `access`, no capability. */
async function postEvent(pid?: number, access = true) {
  const state = await readDaemonState(join(process.env.RERAIL_HOME!, "daemon.json"));
  if (state?.accessToken === undefined) throw new Error("No daemon record");
  const start = pid === undefined ? {} : { "x-rerail-hook-start": new URLSearchParams({ pid: String(pid), repository: cwd }).toString() };
  return request({
    socketPath: state.kernelSocketPath, method: "POST", path: "/events", agent: false,
    headers: { ...(access ? { [DAEMON_ACCESS_HEADER]: state.accessToken } : {}), ...start },
  });
}

it("refuses a start check for another pid before asking for an event", async () => {
  const sent = await postEvent(process.pid + 1);
  const statuses: number[] = [];
  sent.on("information", info => statuses.push(info.statusCode));
  const response = Promise.withResolvers<IncomingMessage>();
  const body = engineRequestBody({ kind: "session-start", eventId: "start", session: { sessionId: "s", host: "claude-code", cwd } });
  sent.on("response", response.resolve).on("error", response.reject).end(body);
  const answer = await response.promise;
  answer.resume();
  expect([...statuses, answer.statusCode]).toEqual([400]);
});

// `cutMs` counts from the headers; with no `firstByteMs` the sender never sends a byte of its body.
it.each([
  { request: "an ordinary event late to its body", from: "its headers", pid: undefined, access: true, firstByteMs: 29_000, cutMs: 30_000 },
  { request: "a request that stops after its headers", from: "its headers", pid: undefined, access: true, firstByteMs: undefined, cutMs: 30_000 },
  { request: "a request refused with 401", from: "its headers", pid: undefined, access: false, firstByteMs: undefined, cutMs: 30_000 },
  { request: "an event after its start check", from: "its first byte", pid: process.pid, access: true, firstByteMs: 29_000, cutMs: 59_000 },
])("cuts off $request 30 seconds after $from", async ({ pid, access, firstByteMs, cutMs }) => {
  const sent = await postEvent(pid, access);
  sent.on("error", () => {}); // The daemon will close the unfinished request.
  const arrived = Promise.withResolvers<IncomingMessage>();
  vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
  try {
    await daemonRequests(async () => {
      sent.flushHeaders();
      const incoming = await arrived.promise;
      if (firstByteMs !== undefined) {
        vi.advanceTimersByTime(firstByteMs);
        const body = once(incoming, "readable");
        sent.write("{");
        await body;
        await setImmediate();
      }
      vi.advanceTimersByTime(cutMs - (firstByteMs ?? 0) - 1);
      expect(incoming.destroyed).toBe(false);
      vi.advanceTimersByTime(1);
      expect(incoming.destroyed).toBe(true);
    }, arrived.resolve);
  } finally {
    vi.useRealTimers();
    sent.destroy();
  }
});

it("gives the engine socket's headers 30 seconds and the whole request no Node deadline", async () => {
  const sent = await postEvent();
  sent.on("error", () => {}); // Closed below with its body unsent.
  const arrived = Promise.withResolvers<IncomingMessage>();
  await daemonRequests(async () => {
    sent.flushHeaders();
    const { socket } = await arrived.promise;
    sent.destroy();
    expect(socket.server).toMatchObject({ headersTimeout: 30_000, requestTimeout: 0 });
  }, arrived.resolve);
});

it("finishes unused requests quietly when subagent hooks have no agent id", async () => {
  const log = vi.spyOn(process.stderr, "write");
  const { requests, eventAnswers } = await daemonRequests(async () => {
    for (const hook_event_name of ["SubagentStart", "SubagentStop"]) {
      expect(await runClaudeHook({ cwd, session_id: "s", hook_event_name })).toEqual({});
    }
  });
  expect(eventAnswers).toEqual(requests.filter(line => line === "POST /events").map(() => 204));
  await closeNativeTestDaemons();
  expect(log.mock.calls.filter(([line]) => String(line).startsWith("rerail: hook event "))).toEqual([]);
});
