import { createHash, randomUUID } from "node:crypto";
import { existsSync, readdirSync } from "node:fs";
import { appendFile, mkdir, readdir, readFile, rename, rm, symlink, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { basename, dirname, join, resolve } from "node:path";
import { Readable, Writable } from "node:stream";
import { fileURLToPath } from "node:url";
import { afterEach, describe, expect, it, vi } from "vitest";
import { stubDaemonRequest } from "../runtime/support/daemon-request.js";
import { type AdapterDelivery, sessionStartNote } from "../../src/engine/index.js";
import { ENGINE_CHALLENGE_HEADER, ENGINE_PROOF_PATH, encodeRerailEventResult, engineProof, HELD_STEERS, type DaemonMachine, type EngineEndpoint } from "../../src/runtime/index.js";
import { defaultEngineSocketPath } from "../../src/daemon/index.js";
import {
  emitHookOutput,
  holdStopSteers,
  pendingPath,
  persistPending,
  readPending,
  replacePending,
  routeDeliveries,
  serveHook,
  takePending,
  withPendingFileLock,
  withSessionLock,
  type HookInput,
  type HookOutput,
} from "../../src/harness/hook-adapter.js";
import { runHostHook, unreachable, type HookOptions } from "../../src/harness/hook-host.js";
import { HOOK_FAILURES_FILE, UNTAKEN_EVENTS_DIR } from "../../src/engine/index.js";
import { runClaudeHook } from "../../src/hosts/claude/index.js";
import { runCodexHook } from "../../src/hosts/codex/index.js";
import { markCursorCloud, runCursorHook } from "../../src/hosts/cursor/index.js";
import { hookOptions, serveText, temporaryDirectories, sessionDatabaseQuery } from "../support/hook-events.js";
import { closeNativeTestDaemons, daemonRequests, startNativeTestDaemon } from "../support/native-daemon.js";
import { startTestRepository } from "../support/started-repository.js";
import { dashboardOrigin, presentedSessionNoteRules } from "../../src/presentation/index.js";
import { fakeMachine } from "../support/platform/daemon-machine.js";
import { gitRepository } from "../support/repository-setup.js";
import { DEAD_PID } from "../support/processes/daemon-home.js";

/** Resolves once `acquireLock` sees `EEXIST` on `path`, proving a contender reached the held session lock file. */
const lockContended = vi.hoisted(() => ({ path: undefined as string | undefined, onContended: undefined as (() => void) | undefined }));
vi.mock("node:fs/promises", async () => {
  const actual = await vi.importActual<typeof import("node:fs/promises")>("node:fs/promises");
  return {
    ...actual,
    writeFile: async (...args: Parameters<typeof actual.writeFile>) => {
      try {
        return await actual.writeFile(...args);
      } catch (error) {
        if (args[0] === lockContended.path && (error as NodeJS.ErrnoException).code === "EEXIST") lockContended.onContended?.();
        throw error;
      }
    },
  };
});

// The lookup of a named engine socket, a session start's lookup of the daemon, and a later hook's lookup of the running
// daemon work as they do; a test stands in for one call of any of them at a time. So does the background start a hook
// that finds no daemon hands off, which would otherwise launch one.
const lookups = vi.hoisted(() => ({
  engineEndpointAt: vi.fn<(socketPath: string, deadline?: number) => Promise<EngineEndpoint>>(),
  daemonEngineEndpoint: vi.fn<(replaceOtherPackage: boolean, deadline?: number) => Promise<EngineEndpoint>>(),
  runningDaemonEngineEndpoint: vi.fn<(deadline?: number) => Promise<unknown>>(),
  autostartDaemon: vi.fn<() => void>(),
}));
vi.mock("../../src/runtime/daemon-control.js", async () => {
  const actual = await vi.importActual<typeof import("../../src/runtime/daemon-control.js")>("../../src/runtime/daemon-control.js");
  lookups.engineEndpointAt.mockImplementation((socketPath, deadline) => actual.engineEndpointAt(socketPath, deadline));
  lookups.daemonEngineEndpoint.mockImplementation((replace, deadline) => actual.daemonEngineEndpoint(replace, deadline));
  lookups.runningDaemonEngineEndpoint.mockImplementation(deadline => actual.runningDaemonEngineEndpoint(deadline));
  lookups.autostartDaemon.mockImplementation(() => actual.autostartDaemon());
  return {
    ...actual,
    engineEndpointAt: lookups.engineEndpointAt,
    daemonEngineEndpoint: lookups.daemonEngineEndpoint,
    runningDaemonEngineEndpoint: lookups.runningDaemonEngineEndpoint,
    autostartDaemon: lookups.autostartDaemon,
  };
});

const temporaryDirectory = temporaryDirectories("rerail-hook-host-");

function delivery(content: string, ruleIds: readonly string[] = []): AdapterDelivery {
  return { sessionId: "session-1", requested: "steer", mechanism: "deferred-context", content, ruleIds, rules: [] };
}

interface HeldEngine {
  socketPath: string;
  /** The ids of the events that reached it, in the order they came. */
  received: string[];
  firstArrived: Promise<void>;
  answerFirst(): void;
  close(): Promise<void>;
}

/** The capability the held engine holds, which daemon.json records for its socket. */
const HELD_CAPABILITY = "held-engine-capability";

/**
 * A daemon's engine socket that answers the first event only once `answerFirst` is called, as a busy daemon checking an
 * edit does, and every later event at once. daemon.json records it with its capability until it closes, as the daemon
 * records itself: this process's pid and a start stamped after the process began, so Windows names the recorded daemon
 * as the pipe's holder. It proves it holds that capability, as a hook's start check asks.
 */
async function heldEngine(root: string): Promise<HeldEngine> {
  const socketPath = process.platform === "win32" ? `\\\\.\\pipe\\rerail-held-engine-${randomUUID()}` : join(root, "engine.sock");
  const received: string[] = [];
  const firstArrived = Promise.withResolvers<void>();
  const first = Promise.withResolvers<void>();
  const server = createServer(async (request, response) => {
    if (request.url === ENGINE_PROOF_PATH) {
      request.resume();
      response.end(JSON.stringify({ proof: engineProof(HELD_CAPABILITY, String(request.headers[ENGINE_CHALLENGE_HEADER])) }));
      return;
    }
    let body = "";
    for await (const chunk of request) body += String(chunk);
    const { event } = JSON.parse(body) as { event: { eventId: string } };
    received.push(event.eventId);
    if (received.length === 1) {
      firstArrived.resolve();
      await first.promise;
    }
    response.end(encodeRerailEventResult({ eventId: event.eventId, deliveries: [] }));
  });
  await new Promise<void>(resolve => server.listen(socketPath, resolve));
  const stateFile = join(process.env.RERAIL_HOME!, "daemon.json");
  await mkdir(process.env.RERAIL_HOME!, { recursive: true });
  await writeFile(stateFile, JSON.stringify({ pid: process.pid, host: "127.0.0.1", port: 1, url: "http://127.0.0.1:1/", version: "test",
    databasePath: join(root, "rerail.sqlite"), kernelSocketPath: socketPath, ui: "bundled", startedAt: Date.now(), packageRoot: root, accessToken: HELD_CAPABILITY }));
  return {
    socketPath,
    received,
    firstArrived: firstArrived.promise,
    answerFirst: () => first.resolve(),
    close: async () => {
      await rm(stateFile, { force: true });
      await new Promise<void>(resolve => server.close(() => resolve()));
    },
  };
}

/** Words no other place in a case writes, which open a held steer's text, where a parser's message quotes them. */
const HELD_MARK = ["Qm7Lx2Vb9", "Rk4Tz8Wp3Hs"].join("");

/** A held-steers file left by a hand edit, a write the system lost the end of, a crash after its rename, or a writer of another shape. */
const damagedHeld: Array<{ damage: string; why: string; damaged: (text: string) => string }> = [
  { damage: "a hand edit", why: "is not valid JSON", damaged: text => text.replace(`"content":"`, `"content":#`) },
  { damage: "a write cut short", why: "is not valid JSON", damaged: text => text.slice(0, text.indexOf(HELD_MARK) + 6) },
  { damage: "no bytes", why: "is not valid JSON", damaged: () => "" },
  { damage: "an object", why: "is valid JSON but not in the format Rerail writes", damaged: () => JSON.stringify({ steers: 1 }) },
];

/** Holds `held` at `path` as Rerail writes it, one steer of the session's own agent unless named, then leaves the file as `damaged` makes it. */
async function damageHeld(
  path: string,
  damaged: (text: string) => string,
  held: readonly AdapterDelivery[] = [delivery(`${HELD_MARK} is the build tag; log through the project logger.`)],
): Promise<void> {
  await persistPending(path, held);
  await writeFile(path, damaged(await readFile(path, "utf8")));
}

/** The reason the hook failure log gives for the held-steers file at `path`, which `why` does not parse. */
const droppedReason = (path: string, why: string): string =>
  `Damaged file ${path} (steers held for the coding agent's next turn) ${why}. Rerail removed it; the steers it held are lost`;

/** The host, event and reason of each line of this test's hook failure log whose reason names `path`. */
async function failuresNaming(path: string): Promise<Array<{ host: string; event: string; reason: string }>> {
  const log = join(process.env.RERAIL_HOME!, HOOK_FAILURES_FILE);
  const lines = existsSync(log) ? (await readFile(log, "utf8")).split("\n").filter(line => line !== "") : [];
  return lines
    .map(line => JSON.parse(line) as { host: string; event: string; reason: string })
    .filter(failure => failure.reason.includes(path))
    .map(({ host, event, reason }) => ({ host, event, reason }));
}

function receiptCount(root: string): number {
  return sessionDatabaseQuery<{ total: number }>(root, "SELECT COUNT(*) AS total FROM events WHERE kind = 'steering-delivered'")[0]!.total;
}

function receiptPayloads(root: string): unknown[] {
  const sql = "SELECT payload_json AS payloadJson FROM events WHERE kind = 'steering-delivered' ORDER BY sequence";
  return sessionDatabaseQuery<{ payloadJson: string }>(root, sql).map(row => JSON.parse(row.payloadJson));
}

// SessionStart carries Rerail's session-start note ahead of any guidance; only the guidance earns a receipt.
const sessionStart = (host: "claude-code" | "codex") => ({
  input: (cwd: string): HookInput => ({ cwd, session_id: "session-1", hook_event_name: "SessionStart", source: "startup" }),
  expected: {
    hookSpecificOutput: { hookEventName: "SessionStart", additionalContext: `${sessionStartNote(undefined, host, "session-1", { setUp: true, ruleCount: null })}\n\nfirst\n\nsecond` },
  },
});
const hookCases: Array<{
  host: "claude-code" | "codex" | "cursor";
  run: (input: HookInput, options: HookOptions) => Promise<HookOutput>;
  input: (root: string) => HookInput;
  expected: HookOutput;
}> = [
  { host: "claude-code", run: runClaudeHook, ...sessionStart("claude-code") },
  { host: "codex", run: runCodexHook, ...sessionStart("codex") },
  {
    host: "cursor", run: runCursorHook,
    input: cwd => ({ workspace_roots: [cwd], conversation_id: "session-1", hook_event_name: "sessionStart" }),
    expected: { additional_context: `${sessionStartNote(undefined, "cursor", "session-1", { setUp: true, ruleCount: null })}\n\nfirst\n\nsecond` },
  },
];

describe("hook steers", () => {
  it.each(hookCases)("counts one $host output only after bundled guidance is written", async ({ host, run, input, expected }) => {
    const root = await temporaryDirectory();
    const options = hookOptions(root);
    const path = pendingPath(options.storageRoot!, host, "session-1");
    await persistPending(path, [
      delivery("first", ["rule:a"]),
      delivery("second", ["rule:b", "rule:a"]),
      delivery(" ", ["rule:blank"]),
      { ...delivery("recorded only", ["rule:log"]), requested: "log" },
    ]);
    const output = await run(input(root), options);
    expect(output).toEqual(expected);
    expect(receiptCount(root)).toBe(0);

    let finish: (() => void) | undefined;
    let text = "";
    const stdout = new Writable({
      highWaterMark: 1,
      write(chunk: Buffer, _encoding, callback) {
        text += chunk.toString();
        finish = callback;
      },
    });
    const emitted = emitHookOutput(output, stdout);
    expect(receiptCount(root)).toBe(0);
    finish!();
    await emitted;
    expect(JSON.parse(text)).toEqual(expected);
    expect(receiptCount(root)).toBe(1);
    // The receipt credits only the rules behind the guidance that was written, in first-seen order.
    expect(receiptPayloads(root)).toEqual([{ ruleIds: ["rule:a", "rule:b"] }]);
    expect(await readPending(path)).toEqual([]);

    await persistPending(path, [delivery(" "), { ...delivery("log only"), requested: "log" }]);
    const empty = await run(input(root), options);
    await emitHookOutput(empty, new Writable({ write(_chunk, _encoding, callback) { callback(); } }));
    expect(receiptCount(root)).toBe(1);
  });

  it.each(hookCases)("counts no $host output whose only delivery is a note naming no rule (a Merge Assist note)", async ({ host, run, input }) => {
    const root = await temporaryDirectory();
    const options = hookOptions(root);
    const conflict = { id: "conflict:overlap:abc:12345678", text: "your edit overlaps jdoe-1: retry.ts" };
    await persistPending(pendingPath(options.storageRoot!, host, "session-1"), [{ ...delivery("Your edit overlaps open work."), conflict }]);
    const output = await run(input(root), options);
    expect(JSON.stringify(output)).toContain("Your edit overlaps open work.");
    await emitHookOutput(output, new Writable({ write(_chunk, _encoding, callback) { callback(); } }));
    expect(receiptCount(root)).toBe(0);
  });

  it("hands a held note on whose conflict is not one, without its line", async () => {
    const root = await temporaryDirectory();
    const options = hookOptions(root);
    const path = pendingPath(options.storageRoot!, "claude-code", "session-1");
    const conflict = { id: "conflict:overlap:abc:12345678", text: "your edit overlaps jdoe-1: retry.ts" };
    await mkdir(join(path, ".."), { recursive: true });
    await writeFile(path, JSON.stringify([{ ...delivery("kept"), conflict }, { ...delivery("unlinked"), conflict: { ...conflict, url: null } }, { ...delivery("unnamed"), conflict: "x" }]));
    expect(await readPending(path)).toEqual([{ ...delivery("kept"), conflict }, delivery("unlinked"), delivery("unnamed")]);
    const output = await runClaudeHook({ cwd: root, session_id: "session-1", hook_event_name: "SessionStart", source: "startup" }, options);
    expect(output).toMatchObject({ hookSpecificOutput: { additionalContext: expect.stringContaining("kept\n\nunlinked\n\nunnamed") } });
  });

  it("keeps a held steer's rules, so its lines can still be drawn, and reads a steer held before they were kept as naming none", async () => {
    const root = await temporaryDirectory();
    const path = pendingPath(hookOptions(root).storageRoot!, "claude-code", "session-1");
    const held: AdapterDelivery = { ...delivery("first", ["rule:a"]), rules: [{ id: "rule:a", state: "steered", origin: "From your rule library." }] };
    await persistPending(path, [held]);
    expect(await readPending(path)).toEqual([held]);
    const { rules: _rules, ...older } = delivery("older", ["rule:b"]);
    await writeFile(path, JSON.stringify([older, { ...older, rules: [{ id: 3 }, { id: "rule:b", state: "steered" }] }]));
    expect(await readPending(path)).toEqual([{ ...older, rules: [] }, { ...older, rules: [{ id: "rule:b", state: "steered" }] }]);
  });

  it("reads a steer the 0.1.2 hook held at Stop, marked shown, as held late, and drops a mark that is not true", async () => {
    const path = pendingPath(await temporaryDirectory(), "claude-code", "session-1");
    await mkdir(join(path, ".."), { recursive: true });
    await writeFile(path, JSON.stringify([{ ...delivery("old"), shown: true }, { ...delivery("new"), late: true }, { ...delivery("plain"), late: "yes" }]));
    expect(await readPending(path)).toEqual([{ ...delivery("old"), late: true }, { ...delivery("new"), late: true }, delivery("plain")]);
  });

  it("does not count synchronous, asynchronous or serialization failures", async () => {
    const root = await temporaryDirectory();
    const options = hookOptions(root);
    const path = pendingPath(options.storageRoot!, "claude-code", "session-1");
    await persistPending(path, [{ ...delivery("guidance"), requested: "steer" }]);
    const output = await runClaudeHook({ cwd: root, session_id: "session-1", hook_event_name: "SessionStart" }, options);
    await expect(emitHookOutput(output, { write() { throw new Error("write failed"); } })).rejects.toThrow("write failed");
    await expect(emitHookOutput(output, new Writable({
      write(_chunk, _encoding, callback) { callback(new Error("flush failed")); },
    }))).rejects.toThrow("flush failed");
    let failedWrite = "";
    await serveHook(async () => output, {
      stdin: Readable.from(["{}"]),
      stdout: new Writable({
        write(chunk: Buffer, _encoding, callback) {
          failedWrite += chunk.toString();
          callback(new Error("flush failed"));
        },
      }),
      stderr: { write() {} },
    });
    expect(JSON.parse(failedWrite)).toEqual({ hookSpecificOutput: { hookEventName: "SessionStart", additionalContext: `${sessionStartNote(undefined, "claude-code", "session-1", { setUp: true, ruleCount: null })}\n\nguidance` } });
    output.circular = output;
    await expect(emitHookOutput(output)).rejects.toThrow(/circular/i);
    const fallback = await serveText(async () => output, "{}");
    expect(JSON.parse(fallback.stdout)).toEqual({});
    expect(fallback.stderr).toMatch(/^rerail hook: /);
    expect(receiptCount(root)).toBe(0);
  });

  it("does not emit a second JSON answer when receipt persistence fails after stdout succeeds", async () => {
    const root = await temporaryDirectory();
    const options = hookOptions(root);
    // A delivery that names a rule, so writing the answer records a receipt: one that names none is never counted.
    await persistPending(pendingPath(options.storageRoot!, "claude-code", "session-1"), [
      { ...delivery("guidance", ["rule:a"]), requested: "steer" },
    ]);
    const output = await runClaudeHook({ cwd: root, session_id: "session-1", hook_event_name: "SessionStart" }, options);
    const databasePath = join(root, "rerail.sqlite");
    await rename(databasePath, `${databasePath}.backup`);
    await mkdir(databasePath);
    const served = await serveText(async () => output, "{}");
    expect(JSON.parse(served.stdout)).toEqual({ hookSpecificOutput: { hookEventName: "SessionStart", additionalContext: `${sessionStartNote(undefined, "claude-code", "session-1", { setUp: true, ruleCount: null })}\n\nguidance` } });
    expect(served.stderr).toMatch(/^rerail hook: /);
  });

  it("does nothing on a Node older than Rerail runs on, and says so in one line on stderr", async () => {
    const written = { stdout: "", stderr: "" };
    let ran = false;
    await serveHook(async () => {
      ran = true;
      return { decision: "block" };
    }, {
      stdin: Readable.from([JSON.stringify({ session_id: "session-1", hook_event_name: "SessionStart" })]),
      stdout: { write: (chunk, callback) => { written.stdout += chunk; callback(); } },
      stderr: { write: chunk => (written.stderr += chunk) },
    }, "22.23.4");
    expect(ran).toBe(false);
    expect(written.stdout).toBe("{}\n");
    expect(written.stderr).toMatch(/^rerail hook: Rerail needs Node 24 or newer and this is Node 22\.23\.4[^\n]*\n$/u);
  });
});

describe("hook host durable state", () => {
  // A parser's message quotes the text it could not parse, which can be a file's: a hook that throws one logs the
  // parser's kind in fixed words, and any other error by its message.
  it("logs a hook that failed on text that does not parse without that text, and any other failure by its message", async () => {
    const root = await temporaryDirectory();
    const failing = (fail: () => unknown) => runHostHook("codex", root, "session-1", false, hookOptions(root), async () => {
      fail();
      return {};
    }, "PreToolUse");
    await expect(failing(() => JSON.parse(`#${HELD_MARK}`))).rejects.toThrow(SyntaxError);
    await expect(failing(() => {
      throw new Error("the daemon went away");
    })).rejects.toThrow("the daemon went away");

    const log = await readFile(join(process.env.RERAIL_HOME!, HOOK_FAILURES_FILE), "utf8");
    const failures = log.split("\n").filter(line => line !== "").map(line => JSON.parse(line) as { event: string; reason: string });
    expect(failures.map(({ event, reason }) => ({ event, reason }))).toEqual([
      { event: "PreToolUse", reason: "SyntaxError: Rerail could not parse a text it read (the parser's message is omitted because it quotes that text)" },
      { event: "PreToolUse", reason: "the daemon went away" },
    ]);
    expect(log).not.toContain(HELD_MARK.slice(0, 6));
  });

  it("preserves queued deliveries across appends until the receiving hook consumes them", async () => {
    const root = await temporaryDirectory();
    const path = pendingPath(root, "claude-code", "session-1");

    await persistPending(path, [delivery("first")]);
    await persistPending(path, [delivery("second")]);

    expect(await readPending(path)).toEqual([delivery("first"), delivery("second")]);
    expect(JSON.parse(await readFile(path, "utf8"))).toEqual([delivery("first"), delivery("second")]);
    expect(await takePending(path)).toEqual([delivery("first"), delivery("second")]);
    expect(await readPending(path)).toEqual([]);
  });

  it.each(damagedHeld)("goes on past held steers left as $damage: holds the hook's own there and names the file once, never its text", async ({ why, damaged }) => {
    const root = await temporaryDirectory();
    const path = pendingPath(root, "claude-code", "session-1");
    await damageHeld(path, damaged);
    expect(await routeDeliveries(path, "UserPromptSubmit", [delivery("found at the prompt")], { PreToolUse: true })).toEqual([]);
    expect(await readPending(path)).toEqual([delivery("found at the prompt")]);
    expect(await routeDeliveries(path, "PreToolUse", [delivery("found at the call")], { PreToolUse: true }))
      .toEqual([delivery("found at the prompt"), delivery("found at the call")]);
    expect(existsSync(path)).toBe(false);
    expect(await failuresNaming(path)).toEqual([{ host: "claude-code", event: "UserPromptSubmit", reason: droppedReason(path, why) }]);
    expect(await readFile(join(process.env.RERAIL_HOME!, HOOK_FAILURES_FILE), "utf8")).not.toContain(HELD_MARK.slice(0, 6));
  });

  it("holds a Stop's steers in place of held steers that do not parse, naming the file for that Stop", async () => {
    const root = await temporaryDirectory();
    const path = pendingPath(root, "codex", "session-1");
    await damageHeld(path, damagedHeld[0]!.damaged);
    await holdStopSteers(path, [delivery("found at the turn's end")]);
    expect(await readPending(path)).toEqual([{ ...delivery("found at the turn's end"), late: true }]);
    expect(await failuresNaming(path)).toEqual([{ host: "codex", event: "Stop", reason: droppedReason(path, "is not valid JSON") }]);
  });

  it("drops every agent's held steers from a file that does not parse, and gives each agent the steers found for it from then on", async () => {
    const root = await temporaryDirectory();
    const path = pendingPath(root, "claude-code", "session-1");
    const subagent = (content: string) => ({ ...delivery(content), agentId: "agent-1" });
    await damageHeld(path, damagedHeld[0]!.damaged, [delivery(`${HELD_MARK} is the build tag.`), subagent("held for the subagent")]);
    const contextEvents = { PreToolUse: true, SubagentStop: true } as const;
    expect(await routeDeliveries(path, "SubagentStop", [subagent("found at its end"), delivery("found for the session")], contextEvents, "agent-1"))
      .toEqual([subagent("found at its end")]);
    expect(await readPending(path)).toEqual([delivery("found for the session")]);
    expect(await routeDeliveries(path, "PreToolUse", [], contextEvents)).toEqual([delivery("found for the session")]);
    expect(existsSync(path)).toBe(false);
    expect(await failuresNaming(path)).toEqual([{ host: "claude-code", event: "SubagentStop", reason: droppedReason(path, "is not valid JSON") }]);
  });

  it.each(hookCases)("answers a $host hook past held steers that do not parse with its own answer, naming the file once", async ({ host, run, input }) => {
    const root = await temporaryDirectory();
    const options = hookOptions(root);
    const path = pendingPath(options.storageRoot!, host, "session-1");
    await damageHeld(path, damagedHeld[0]!.damaged);
    const note = sessionStartNote(undefined, host, "session-1", { setUp: true, ruleCount: null });
    const event = String(input(root).hook_event_name);
    expect(await run(input(root), options)).toEqual(host === "cursor" ? { additional_context: note } : { hookSpecificOutput: { hookEventName: event, additionalContext: note } });
    expect(await failuresNaming(path)).toEqual([{ host, event, reason: droppedReason(path, "is not valid JSON") }]);
  });

  it("keeps only steer entries from a pending file", async () => {
    const root = await temporaryDirectory();
    const path = pendingPath(root, "codex", "session-1");
    await mkdir(join(path, ".."), { recursive: true });
    await writeFile(path, JSON.stringify(["steer", "block", "log", "followUp", "nextTurn", "observe"].map(requested => ({
      ...delivery(requested), requested,
    }))));

    expect(await readPending(path)).toEqual([delivery("steer"), { ...delivery("block"), requested: "block" }]);
  });

  it("hands each agent only its own held steers, keeps every other agent's held, and reads a steer naming no agent as the session's own", async () => {
    const path = pendingPath(await temporaryDirectory(), "claude-code", "session-1");
    const subagent = { ...delivery("for the subagent"), agentId: "agent-1" };
    await mkdir(join(path, ".."), { recursive: true });
    // A file the hook wrote before deliveries named their agent holds the session's own steers.
    await writeFile(path, JSON.stringify([delivery("held before agents"), subagent, { ...delivery("unnamed"), agentId: 7 }]));
    expect(await readPending(path)).toEqual([delivery("held before agents"), subagent]);

    const contextEvents = { PreToolUse: true, SubagentStop: true } as const;
    expect(await routeDeliveries(path, "PreToolUse", [delivery("found now")], contextEvents)).toEqual([delivery("held before agents"), delivery("found now")]);
    expect(await readPending(path)).toEqual([subagent]);
    // Another subagent's event, or one that carries no context, takes nothing.
    expect(await routeDeliveries(path, "PreToolUse", [], contextEvents, "agent-2")).toEqual([]);
    expect(await routeDeliveries(path, "SubagentStart", [], contextEvents, "agent-1")).toEqual([]);
    expect(await routeDeliveries(path, "SubagentStop", [], contextEvents, "agent-1")).toEqual([subagent]);
    expect(await readPending(path)).toEqual([]);
  });

  // A host's id for a subagent, or a rule's id, may hold what the scrub takes for a token: the held file keeps each id
  // as written, so a later hook hands the steer to its subagent and credits its rules.
  it("hands a subagent whose id holds a token the steer held for it, with its rule's id, at its next context event", async () => {
    const path = pendingPath(await temporaryDirectory(), "claude-code", "session-1");
    const madeToken = () => ["glpat", `-${randomUUID().replaceAll("-", "").slice(0, 20)}`].join("");
    const ruleId = `acme:${madeToken()}`;
    const subagent = { ...delivery("for the subagent", [ruleId]), rules: [{ id: ruleId, state: "steered" as const }], agentId: madeToken() };

    await holdStopSteers(path, [subagent], "SubagentStop");

    expect(await routeDeliveries(path, "PreToolUse", [], { PreToolUse: true }, subagent.agentId)).toEqual([{ ...subagent, late: true }]);
  });

  it.skipIf(process.platform === "win32")("refuses held steers through a symlink under .rerail, says so, and writes nothing where it leads", async () => {
    const root = await temporaryDirectory();
    const storageRoot = join(root, ".rerail", "sessions");
    const elsewhere = join(root, "elsewhere");
    await mkdir(storageRoot, { recursive: true });
    await mkdir(elsewhere);
    await symlink(elsewhere, join(storageRoot, "claude-code-pending"));
    const path = pendingPath(storageRoot, "claude-code", "session-1");
    const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    try {
      await expect(persistPending(path, [delivery("first")])).rejects.toThrow(`through ${join(storageRoot, "claude-code-pending")}: it is a symbolic link`);
      expect(await readdir(elsewhere)).toEqual([]);
      // Nor is a steer planted there read back as one Rerail held.
      await writeFile(join(elsewhere, basename(path)), JSON.stringify([delivery("planted")]));
      await expect(readPending(path)).rejects.toThrow("it is a symbolic link");
      expect(stderr).toHaveBeenCalledWith(expect.stringContaining("it is a symbolic link"));
    } finally {
      stderr.mockRestore();
    }
  });

  it("serializes one-shot work per host session and releases the lock after failure", async () => {
    const root = await temporaryDirectory();
    const order: string[] = [];
    const firstEntered = Promise.withResolvers<void>();
    const releaseFirst = Promise.withResolvers<void>();

    const first = withSessionLock(root, "codex", "session-1", async () => {
      order.push("first-start");
      firstEntered.resolve();
      await releaseFirst.promise;
      order.push("first-end");
    });
    await firstEntered.promise;
    const second = withSessionLock(root, "codex", "session-1", async () => {
      order.push("second");
    });
    releaseFirst.resolve();
    await Promise.all([first, second]);

    expect(order).toEqual(["first-start", "first-end", "second"]);
    await expect(withSessionLock(root, "codex", "session-1", async () => {
      throw new Error("ingest failed");
    })).rejects.toThrow("ingest failed");
    await expect(withSessionLock(root, "codex", "session-1", async () => "recovered")).resolves.toBe("recovered");
  });

  it("lets the session's other hooks reach the daemon while one waits for the daemon's answer, as parallel subagents' hooks do", { timeout: 20_000 }, async () => {
    const root = await temporaryDirectory();
    const engine = await heldEngine(root);
    const hooks: Promise<unknown>[] = [];
    try {
      const { embedder: _embedder, ...options } = hookOptions(root);
      // Every subagent's tool call reaches Rerail under its parent's session id.
      const toolCall = (agent: string) => runClaudeHook({
        session_id: "parent-session", cwd: root, hook_event_name: "PreToolUse", agent_id: agent, agent_type: "general-purpose",
        tool_name: "Write", tool_use_id: `${agent}-write`, tool_input: { file_path: join(root, `${agent}.py`), content: "x = 1\n" },
      }, { ...options, kernelSocketPath: engine.socketPath });
      hooks.push(toolCall("agent-a"));
      await engine.firstArrived;
      hooks.push(toolCall("agent-b"));
      await vi.waitFor(() => expect(engine.received).toEqual(["parent-session:tool-call:agent-a-write", "parent-session:tool-call:agent-b-write"]), { timeout: 5_000 });
      engine.answerFirst();
      await expect(Promise.all(hooks)).resolves.toEqual([{}, {}]);
    } finally {
      engine.answerFirst();
      await Promise.allSettled(hooks);
      await engine.close();
    }
  });

  it("looks up the engine socket the hook is given with the hook's deadline, so a proof its start check had since the event arrived answers for it", async () => {
    const root = await temporaryDirectory();
    const deadlines: number[] = [];
    // The hook ends at its lookup, which is all this case reads: the deadline it hands the lookup.
    lookups.engineEndpointAt.mockImplementationOnce(async (_socketPath, deadline) => {
      deadlines.push(deadline ?? Number.NaN);
      throw new Error("the lookup this case stands in for");
    });
    const { embedder: _embedder, ...options } = hookOptions(root);
    const before = Date.now();
    await expect(runClaudeHook({ session_id: "s", cwd: root, hook_event_name: "UserPromptSubmit", prompt_id: "p", prompt: "go" }, { ...options, kernelSocketPath: join(root, "named.sock") }))
      .rejects.toThrow("the lookup this case stands in for");
    expect(deadlines).toHaveLength(1);
    // The hook's deadline: 12 s from the event's arrival, the start check's read of the daemon included.
    expect(deadlines[0]).toBeGreaterThanOrEqual(before + 12_000);
    expect(deadlines[0]).toBeLessThanOrEqual(Date.now() + 12_000);
  });

  it("finds the daemon before it takes the session's lock, so a hook waiting on a busy daemon's probe holds up no other hook", { timeout: 20_000 }, async () => {
    const root = await temporaryDirectory();
    const engine = await heldEngine(root);
    engine.answerFirst();
    const lookupStarted = Promise.withResolvers<void>();
    const lookupDone = Promise.withResolvers<void>();
    // The first hook's lookup waits as one does on a daemon too busy to answer its health probe at once.
    lookups.engineEndpointAt.mockImplementationOnce(async socketPath => {
      lookupStarted.resolve();
      await lookupDone.promise;
      return { socketPath };
    });
    const hooks: Promise<unknown>[] = [];
    try {
      const { embedder: _embedder, ...options } = hookOptions(root);
      const toolCall = (agent: string) => runClaudeHook({
        session_id: "parent-session", cwd: root, hook_event_name: "PreToolUse", agent_id: agent, agent_type: "general-purpose",
        tool_name: "Write", tool_use_id: `${agent}-write`, tool_input: { file_path: join(root, `${agent}.py`), content: "x = 1\n" },
      }, { ...options, kernelSocketPath: engine.socketPath });
      hooks.push(toolCall("agent-a"));
      await lookupStarted.promise;
      hooks.push(toolCall("agent-b"));
      await vi.waitFor(() => expect(engine.received).toEqual(["parent-session:tool-call:agent-b-write"]), { timeout: 5_000 });
      lookupDone.resolve();
      await expect(Promise.all(hooks)).resolves.toEqual([{}, {}]);
      expect(engine.received).toEqual(["parent-session:tool-call:agent-b-write", "parent-session:tool-call:agent-a-write"]);
    } finally {
      lookupDone.resolve();
      await Promise.allSettled(hooks);
      await engine.close();
    }
  });

  it("charges no time for the Cursor session lock to the daemon's event read", async () => {
    const cwd = await temporaryDirectory({ started: false });
    startTestRepository(cwd);
    vi.stubEnv("RERAIL_ENGINE_SOCKET", undefined);
    await startNativeTestDaemon(cwd);
    const log = vi.spyOn(process.stderr, "write");
    const contended = Promise.withResolvers<void>();
    lockContended.path = join(cwd, "cursor-locks", `${createHash("sha256").update("s").digest("hex")}.lock`);
    lockContended.onContended = contended.resolve;
    vi.useFakeTimers({ toFake: ["Date", "performance"] });
    try {
      const asked = vi.fn();
      const { result: { hook } } = await daemonRequests(() => withSessionLock(cwd, "cursor", "s", async () => {
        const hook = runCursorHook({ workspace_roots: [cwd], conversation_id: "s", hook_event_name: "sessionStart" }, { storageRoot: cwd });
        await Promise.race([contended.promise, hook.then(() => { throw new Error("Cursor skipped the lock"); })]);
        // Asked before the lock, so parallel hooks of one session wait for the daemon together.
        expect(asked).toHaveBeenCalledOnce();
        vi.advanceTimersByTime(29_000);
        return { hook };
      }), asked);
      const output = await hook;
      const rules = await presentedSessionNoteRules({ host: "cursor", sessionId: "s", cwd });
      expect(output).toEqual({ additional_context: sessionStartNote(await dashboardOrigin(cwd), "cursor", "s", rules) });
      expect(log.mock.calls.filter(([line]) => String(line).startsWith("rerail: hook event "))).toEqual([]);
    } finally {
      lockContended.path = lockContended.onContended = undefined;
      vi.useRealTimers();
      log.mockRestore();
      vi.unstubAllEnvs();
      await closeNativeTestDaemons();
    }
  });

  it("keeps a Cursor session's lock while its transcript's lines are checked, so a prompt meanwhile still turns transcript reading off", { timeout: 20_000 }, async () => {
    const root = await temporaryDirectory();
    const engine = await heldEngine(root);
    const transcript = join(root, "transcript.jsonl");
    const reply = (text: string) => `${JSON.stringify({ role: "assistant", message: { content: [{ type: "text", text }] } })}\n`;
    await writeFile(transcript, reply("Reading the file."));
    const { embedder: _embedder, ...options } = hookOptions(root);
    const session = { conversation_id: "session-1", workspace_roots: [root], transcript_path: transcript };
    const run = (input: HookInput) => runCursorHook({ ...session, ...input }, { ...options, kernelSocketPath: engine.socketPath });
    const toolResult = (id: string) => run({ hook_event_name: "postToolUse", tool_use_id: id, tool_name: "Read", tool_output: "x = 1" });
    const hooks: Promise<unknown>[] = [];
    try {
      // A tool result's hook checks the transcript's new reply, and the daemon holds that check.
      hooks.push(toolResult("read-1"));
      await engine.firstArrived;
      // The person's next prompt reaches Rerail through Cursor's own prompt hook, so the transcript is read no more.
      const contended = Promise.withResolvers<void>();
      lockContended.path = join(options.storageRoot!, "cursor-locks", `${createHash("sha256").update("session-1").digest("hex")}.lock`);
      lockContended.onContended = contended.resolve;
      hooks.push(run({ hook_event_name: "beforeSubmitPrompt", prompt: "Next." }));
      // Wait until the prompt's hook tries the session's lock and finds it held.
      await contended.promise;
      expect(engine.received).toHaveLength(1);
      engine.answerFirst();
      await Promise.all(hooks);
      await appendFile(transcript, reply("Done."));
      await toolResult("read-2");
      expect(engine.received.filter(id => id.includes(":transcript:"))).toHaveLength(1);
    } finally {
      lockContended.path = undefined;
      lockContended.onContended = undefined;
      engine.answerFirst();
      await Promise.allSettled(hooks);
      await engine.close();
    }
  });

  it("holds steers on disk scrubbed of secrets and hands the hook their original text", async () => {
    const root = await temporaryDirectory();
    const path = pendingPath(root, "claude-code", "session-1");
    // Assembled from parts, so no secret scanner takes this file for one holding a key.
    const secret = ["glpat", "-x7Kq2mZ9vL4pR8tN1wB6"].join("");
    const leaky = delivery(`Move the key in \`const key = "${secret}"\` to the environment.`);
    const stored = { ...leaky, content: leaky.content.replace(secret, `[redacted:gitlab-token:${createHash("sha256").update(secret).digest("hex").slice(0, 6)}]`) };

    await holdStopSteers(path, [leaky]);
    expect(await readFile(path, "utf8")).not.toContain(secret);
    expect(await readPending(path)).toEqual([{ ...stored, late: true }]);

    await replacePending(path, [leaky, delivery("plain")]);
    expect(await readFile(path, "utf8")).not.toContain(secret);
    expect(await readPending(path)).toEqual([stored, delivery("plain")]);

    // A context event delivers the steers it carries as they came; the one held earlier comes back as it was stored.
    expect(await routeDeliveries(path, "SessionStart", [leaky], { SessionStart: true })).toEqual([stored, delivery("plain"), leaky]);
    await persistPending(path, [leaky]);
    expect(await readFile(path, "utf8")).not.toContain(secret);
  });

  // A steer holds more text than its content: its rules' titles, origins and pages, a conflict's line, and a key a later
  // build may add. Each hook that writes held steers writes them as `rerail scrub` does, so the scrub finds nothing left
  // to do in a file a hook wrote. The added key is named for each run, so a writer that scrubs a list of names, however
  // long, fails this case.
  it("holds steers on disk as rerail scrub writes them, every string of a steer scrubbed whatever its key", async () => {
    const root = await temporaryDirectory();
    const path = pendingPath(root, "claude-code", "session-1");
    // Assembled from parts, so no secret scanner takes this file for one holding a key.
    const secret = ["glpat", "-x7Kq2mZ9vL4pR8tN1wB6"].join("");
    const added = `note-${randomUUID().slice(0, 8)}`;
    const rule = { id: "acme:no-key", state: "steered", title: `Never paste ${secret}`, origin: `From ${secret}`, url: `http://127.0.0.1:4000/rules/${secret}` } as const;
    const conflict = { id: "c1", text: `your edit overlaps ${secret}`, url: `http://127.0.0.1:4000/conflicts/${secret}` };
    const titled: AdapterDelivery = { ...delivery("plain"), rules: [{ ...rule, [added]: `key ${secret}` }], conflict, [added]: `key ${secret}` };
    const marker = `[redacted:gitlab-token:${createHash("sha256").update(secret).digest("hex").slice(0, 6)}]`;
    const stored = JSON.parse(JSON.stringify(titled).replaceAll(secret, marker)) as AdapterDelivery;
    const asTheScrubWrites = async () => {
      const text = await readFile(path, "utf8");
      expect(text).not.toContain(secret);
      // Each text is written, scrubbed: none is dropped.
      expect(JSON.parse(text)).toContainEqual(expect.objectContaining(stored));
      const held: unknown = JSON.parse(text);
      expect(HELD_STEERS.form(held)).toBe(held);
    };

    await holdStopSteers(path, [titled]);
    await asTheScrubWrites();
    await persistPending(path, [titled]);
    await asTheScrubWrites();
    await replacePending(path, [titled, delivery("plain")]);
    await asTheScrubWrites();
    // An event that carries no steer holds them all again.
    await routeDeliveries(path, "PostToolUse", [titled], {});
    await asTheScrubWrites();
  });

  // A file a hand edit left holding no list, or no JSON, is the scrub's to name or walk (test/cli/scrub-cli.test.ts).
  it("rewrites a pending file held before steers were scrubbed, and leaves a clean one", async () => {
    const secret = ["glpat", "-x7Kq2mZ9vL4pR8tN1wB6"].join("");
    const older: unknown = [delivery(`key ${secret}`), delivery("plain"), "stray"];
    const rewritten = HELD_STEERS.form(older);
    expect(JSON.stringify(rewritten)).not.toContain(secret);
    expect(rewritten).toEqual([
      delivery(`key [redacted:gitlab-token:${createHash("sha256").update(secret).digest("hex").slice(0, 6)}]`), delivery("plain"), "stray",
    ]);
    expect(HELD_STEERS.form(rewritten)).toBe(rewritten);
  });

  it("locks a pending file with the lock its session's hooks hold", async () => {
    const root = await temporaryDirectory();
    const order: string[] = [];
    const hookEntered = Promise.withResolvers<void>();
    const releaseHook = Promise.withResolvers<void>();

    const hook = withSessionLock(root, "cursor", "session-1", async () => {
      order.push("hook-start");
      hookEntered.resolve();
      await releaseHook.promise;
      order.push("hook-end");
    });
    await hookEntered.promise;
    const scrub = withPendingFileLock(pendingPath(root, "cursor", "session-1"), async () => {
      order.push("scrub");
    });
    releaseHook.resolve();
    await Promise.all([hook, scrub]);

    expect(order).toEqual(["hook-start", "hook-end", "scrub"]);
    await expect(withPendingFileLock(join(root, "cursor-pending", "notes.json"), async () => undefined)).rejects.toThrow("Not a pending steer file");
  });
});

describe("a session's start where RERAIL_AUTOSTART keeps hooks from starting or replacing a daemon", () => {
  afterEach(() => {
    vi.unstubAllEnvs();
    vi.restoreAllMocks();
  });

  const notRunning = (setting: string) =>
    `The Rerail daemon is not running, and RERAIL_AUTOSTART=${setting} keeps hooks from starting it, so nothing is recorded until it runs. Start it with rerail daemon start.`;
  const sessionStarts: Array<{
    host: "claude-code" | "codex" | "cursor";
    run: (input: HookInput, options: HookOptions) => Promise<HookOutput>;
    input: (root: string) => HookInput;
    told: (line: string) => HookOutput;
  }> = [
    { host: "claude-code", run: runClaudeHook, input: cwd => ({ cwd, session_id: "s", hook_event_name: "SessionStart", source: "startup" }), told: line => ({ systemMessage: line }) },
    { host: "codex", run: runCodexHook, input: cwd => ({ cwd, session_id: "s", hook_event_name: "SessionStart", source: "startup" }), told: line => ({ systemMessage: line }) },
    {
      host: "cursor", run: runCursorHook,
      input: cwd => ({ workspace_roots: [cwd], conversation_id: "s", hook_event_name: "sessionStart" }),
      told: line => ({
        additional_context: `Rerail checks nothing until its daemon runs, and Cursor shows the user nothing from Rerail. Begin your first reply with this line, exactly as written:\n${line}`,
      }),
    },
  ];

  // Nothing is recorded or checked while no daemon runs, and a person who set `false` may not know it keeps the daemon
  // off: the session's start says so where the person reads it, so they need not run `rerail status` to find out.
  it.each(sessionStarts.flatMap(start => ["0", "false"].map(setting => ({ ...start, setting }))))(
    "tells the person in $host that nothing is recorded until the daemon runs, with RERAIL_AUTOSTART=$setting",
    async ({ run, input, told, setting }) => {
      const root = await temporaryDirectory();
      vi.stubEnv("RERAIL_ENGINE_SOCKET", undefined);
      vi.stubEnv("RERAIL_AUTOSTART", setting);
      const { embedder: _testRuntime, ...daemonPath } = hookOptions(root);
      expect(await run(input(root), daemonPath)).toEqual(told(notRunning(setting)));
      // What the person asked for is no failure, and nothing started a daemon.
      expect(existsSync(join(process.env.RERAIL_HOME!, HOOK_FAILURES_FILE))).toBe(false);
      expect(existsSync(join(process.env.RERAIL_HOME!, "daemon.json"))).toBe(false);
    },
  );

  const keptLine = (setting: string) =>
    `The running Rerail daemon is from another Rerail package or an earlier release, and RERAIL_AUTOSTART=${setting} keeps hooks from replacing it, so nothing is recorded until a daemon from the active package runs. Run rerail daemon stop, then rerail daemon start.`;
  /** This checkout: the package the hooks under test run from. */
  const OWN_ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
  const PIPE = defaultEngineSocketPath(String.raw`C:\Users\me\.rerail\rerail.sqlite`, "win32");
  /** The engine pipe as `\\.\pipe\` lists it. */
  const PIPE_NAME = PIPE.slice(PIPE.lastIndexOf("\\") + 1);
  /** When the kept daemon stamped `startedAt`; its process started 0.6 s before. */
  const STARTED_AT = 1_700_000_000_000;
  // A daemon of Rerail 0.1.4 or earlier, whose engine has no proof, launched from the hooks' own package as an upgrade
  // in place leaves its record; and a daemon of another install, whose engine proves itself.
  const keptDaemons = [
    { daemon: "of Rerail 0.1.4 or earlier from the hooks' own package", version: "0.1.4", packageRoot: OWN_ROOT, proof: "no-proof" },
    { daemon: "of another install", version: "0.1.6", packageRoot: String.raw`C:\Users\me\AppData\Roaming\npm\node_modules\@neralabs\rerail`, proof: "proved" },
  ] as const;

  /**
   * A Windows machine with RERAIL_AUTOSTART set to `setting` whose daemon.json, in this test's Rerail home, names `kept`
   * running; each request to its URL goes to `asked`.
   */
  async function besideKeptDaemon(kept: (typeof keptDaemons)[number], setting: string, asked: string[]): Promise<DaemonMachine> {
    const home = process.env.RERAIL_HOME!;
    await mkdir(home, { recursive: true });
    const state = {
      pid: DEAD_PID, host: "127.0.0.1", port: 1, url: "http://127.0.0.1:1/", version: kept.version, databasePath: join(home, "rerail.sqlite"),
      kernelSocketPath: PIPE, ui: "dev", startedAt: STARTED_AT, packageRoot: kept.packageRoot, accessToken: "capability", nativeToken: "native",
    };
    await writeFile(join(home, "daemon.json"), JSON.stringify(state));
    stubDaemonRequest(vi.fn(async (url: URL) => {
      const path = new URL(url).pathname;
      asked.push(path);
      return path === "/healthz" ? Response.json({ status: "ok", pid: DEAD_PID }) : new Response(null, { status: 404 });
    }));
    return fakeMachine("win32", {
      env: { RERAIL_HOME: home, RERAIL_AUTOSTART: setting },
      kill: pid => {
        if (pid !== DEAD_PID) throw Object.assign(new Error("kill ESRCH"), { code: "ESRCH" });
        return true;
      },
      pipes: () => [PIPE_NAME],
      capabilityProof: async () => kept.proof,
      processStartedAt: pid => (pid === DEAD_PID ? STARTED_AT - 600 : undefined),
    });
  }

  // A daemon runs that the hooks may not send events to: one of Rerail 0.1.4 or earlier predates the fields they send
  // (told apart on Windows), and one of another install is not the active package's. RERAIL_AUTOSTART=0 keeps the hooks
  // from replacing it, so nothing is recorded while it runs. The session's start says so where the person reads it, with
  // the stop before the start, since a start beside a running daemon answers that one already runs; each lost event is
  // a failure `rerail status` names. The line names the setting as the person set it.
  it.each(sessionStarts.flatMap(start => keptDaemons.flatMap(kept => ["0", "false"].map(setting => ({ ...start, kept, setting })))))(
    "tells the person in $host that nothing is recorded beside a daemon $kept.daemon that the hooks may not replace, with RERAIL_AUTOSTART=$setting",
    async ({ run, input, told, kept, setting }) => {
      const root = await temporaryDirectory();
      vi.stubEnv("RERAIL_ENGINE_SOCKET", undefined);
      vi.stubEnv("RERAIL_AUTOSTART", setting);
      const asked: string[] = [];
      const machine = await besideKeptDaemon(kept, setting, asked);
      const { daemonEngineEndpoint } = await vi.importActual<typeof import("../../src/runtime/daemon-control.js")>("../../src/runtime/daemon-control.js");
      lookups.daemonEngineEndpoint.mockClear().mockImplementationOnce((replace, deadline) => daemonEngineEndpoint(replace, deadline, machine));
      const { embedder: _testRuntime, ...daemonPath } = hookOptions(root);
      const served = await serveText(parsed => run(parsed, daemonPath), JSON.stringify(input(root)));
      expect(served).toEqual({ stdout: `${JSON.stringify(told(keptLine(setting)))}\n`, stderr: "" });
      expect(lookups.daemonEngineEndpoint).toHaveBeenCalledTimes(1);
      // The kept daemon is sent nothing, its record stays for `rerail daemon stop`, and the lost event is logged.
      expect(asked.filter(path => path !== "/healthz")).toEqual([]);
      expect(existsSync(join(process.env.RERAIL_HOME!, "daemon.json"))).toBe(true);
      expect(existsSync(join(process.env.RERAIL_HOME!, HOOK_FAILURES_FILE))).toBe(true);
    },
  );

  const laterPrompts: Record<(typeof sessionStarts)[number]["host"], (cwd: string) => HookInput> = {
    "claude-code": cwd => ({ cwd, session_id: "s", hook_event_name: "UserPromptSubmit", prompt_id: "p1", prompt: "hi" }),
    codex: cwd => ({ cwd, session_id: "s", hook_event_name: "UserPromptSubmit", turn_id: "t1", prompt: "hi" }),
    cursor: cwd => ({ workspace_roots: [cwd], conversation_id: "s", generation_id: "g1", hook_event_name: "beforeSubmitPrompt", prompt: "hi" }),
  };

  // The start's one lookup found no daemon, and one can come up later in the same session: a `rerail daemon start` that
  // was in flight, the daemon's own restart at its heap ceiling, or the person following the line. The session's later
  // events are then recorded, so the start says only what its lookup found, and nothing of the rest of the session.
  it.each(sessionStarts)(
    "tells the person in $host only what its lookup found, since a daemon that comes up records the session's later events",
    { timeout: 20_000 },
    async ({ host, run, input }) => {
      const root = await temporaryDirectory();
      vi.stubEnv("RERAIL_ENGINE_SOCKET", undefined);
      vi.stubEnv("RERAIL_AUTOSTART", "0");
      const { embedder: _testRuntime, ...daemonPath } = hookOptions(root);
      const said = JSON.stringify(await run(input(root), daemonPath));
      const engine = await heldEngine(root);
      engine.answerFirst();
      try {
        // The daemon is up by the session's next hook, which finds it and sends its event there.
        lookups.runningDaemonEngineEndpoint.mockClear().mockResolvedValueOnce({ status: "running", endpoint: { socketPath: engine.socketPath } });
        await run(laterPrompts[host](root), daemonPath);
        expect(engine.received.length).toBeGreaterThan(0);
        expect(said).toContain("nothing is recorded until it runs");
        expect(said).not.toContain("in this session");
      } finally {
        await engine.close();
      }
    },
  );

  const laterHooks: Array<Omit<(typeof sessionStarts)[number], "told">> = [
    { host: "claude-code", run: runClaudeHook, input: cwd => ({ cwd, session_id: "s", hook_event_name: "UserPromptSubmit", prompt_id: "p1", prompt: "hi" }) },
    { host: "codex", run: runCodexHook, input: cwd => ({ cwd, session_id: "s", hook_event_name: "UserPromptSubmit", prompt: "hi" }) },
    { host: "cursor", run: runCursorHook, input: cwd => ({ workspace_roots: [cwd], conversation_id: "s", hook_event_name: "beforeSubmitPrompt", prompt: "hi" }) },
  ];

  // A later hook meets the same error when a daemon of another package, which it went to replace, is gone before the
  // replacement looks again. That hook answers as any failed hook does (`serveHook` writes `{}`, the reason goes to
  // stderr), and only the session's start tells the person.
  it.each(laterHooks)("answers a later $host hook as any failed hook when the daemon it went to replace is gone", async ({ run, input }) => {
    const root = await temporaryDirectory();
    vi.stubEnv("RERAIL_ENGINE_SOCKET", undefined);
    vi.stubEnv("RERAIL_AUTOSTART", "0");
    const { AutostartOffError } = await vi.importActual<typeof import("../../src/runtime/daemon-control.js")>("../../src/runtime/daemon-control.js");
    const reason = "RERAIL_AUTOSTART=0 requires a running daemon; run rerail daemon start or set RERAIL_ENGINE_SOCKET";
    lookups.runningDaemonEngineEndpoint.mockClear().mockRejectedValueOnce(new AutostartOffError(reason));
    const { embedder: _testRuntime, ...daemonPath } = hookOptions(root);
    expect(await serveText(parsed => run(parsed, daemonPath), JSON.stringify(input(root)))).toEqual({ stdout: "{}\n", stderr: `rerail hook: ${reason}\n` });
    expect(lookups.runningDaemonEngineEndpoint).toHaveBeenCalledTimes(1);
    expect(existsSync(join(process.env.RERAIL_HOME!, HOOK_FAILURES_FILE))).toBe(false);
  });

  // Beside a daemon it may neither use nor replace, a later hook answers as any failed hook does and logs the event it
  // lost, which `rerail status` names: only the session's start tells the person, once.
  it.each(laterHooks)("answers a later $host hook beside a daemon it may not replace as any failed hook, and logs it", async ({ run, input }) => {
    const root = await temporaryDirectory();
    vi.stubEnv("RERAIL_ENGINE_SOCKET", undefined);
    vi.stubEnv("RERAIL_AUTOSTART", "0");
    const { OtherDaemonKeptError } = await vi.importActual<typeof import("../../src/runtime/daemon-control.js")>("../../src/runtime/daemon-control.js");
    const reason = "RERAIL_AUTOSTART=0 requires a daemon from the active Rerail package; run rerail daemon stop, then rerail daemon start, or set RERAIL_ENGINE_SOCKET";
    lookups.runningDaemonEngineEndpoint.mockClear().mockRejectedValueOnce(new OtherDaemonKeptError(reason));
    const { embedder: _testRuntime, ...daemonPath } = hookOptions(root);
    expect(await serveText(parsed => run(parsed, daemonPath), JSON.stringify(input(root)))).toEqual({ stdout: "{}\n", stderr: `rerail hook: ${reason}\n` });
    expect(existsSync(join(process.env.RERAIL_HOME!, HOOK_FAILURES_FILE))).toBe(true);
  });
});

describe("a session's start where Rerail is off and the module holding its note does not load", () => {
  afterEach(() => {
    vi.doUnmock("../../src/presentation/hook-presentation.js");
    vi.doUnmock("../../src/harness/hook-fallback.js");
  });

  // The running daemon answers that Rerail is off in the repository, so only the note loads the hook's local module, which
  // an update can leave missing. The session starts with no note, as `offHereNote` gives one where it cannot tell.
  it("answers nothing and writes no hook error", async () => {
    const repository = gitRepository(join(await temporaryDirectory({ started: false }), "acme-api"));
    vi.resetModules();
    vi.doMock("../../src/presentation/hook-presentation.js", async importOriginal => ({ ...await importOriginal<object>(), readRepositoryState: async () => "stopped" }));
    vi.doMock("../../src/harness/hook-fallback.js", () => {
      throw new Error("Cannot find module 'dist/harness/hook-fallback.js'");
    });
    const fresh = await import("../../src/hosts/claude/index.js");
    const start = JSON.stringify({ session_id: "s", cwd: repository, hook_event_name: "SessionStart", source: "startup" });
    expect(await serveText(input => fresh.runClaudeHook(input), start)).toEqual({ stdout: "{}\n", stderr: "" });
  });
});

describe("a Cursor hook that finds no daemon on a Cursor cloud agent's VM, where Cursor fires no sessionStart", () => {
  afterEach(() => {
    vi.unstubAllEnvs();
  });

  const toolResult = (cwd: string): HookInput => ({
    workspace_roots: [cwd], conversation_id: "s", hook_event_name: "postToolUse", tool_use_id: "t1", tool_name: "Read", tool_output: "x = 1",
  });

  // Every hook there may be the session's first, and the daemon `rerail start --cursor-cloud` started may be booting or
  // restarting: a hook that answered at once would lose the event, as no session start comes to wait for the daemon.
  it("waits for the daemon it starts, as a session's start does, and sends it the session's start and its own event", { timeout: 20_000 }, async () => {
    const root = await temporaryDirectory();
    vi.stubEnv("RERAIL_ENGINE_SOCKET", undefined);
    vi.stubEnv("RERAIL_AUTOSTART", "1");
    const { embedder: _testRuntime, ...daemonPath } = hookOptions(root);
    await markCursorCloud(daemonPath.databasePath);
    const engine = await heldEngine(root);
    engine.answerFirst();
    try {
      lookups.runningDaemonEngineEndpoint.mockClear().mockResolvedValueOnce({ status: "absent" });
      lookups.daemonEngineEndpoint.mockClear().mockResolvedValueOnce({ socketPath: engine.socketPath });
      lookups.autostartDaemon.mockClear().mockImplementationOnce(() => {});
      const output = await runCursorHook(toolResult(root), daemonPath);
      expect(lookups.daemonEngineEndpoint).toHaveBeenCalledTimes(1);
      expect(lookups.daemonEngineEndpoint.mock.calls[0]![0]).toBe(true);
      // The session's start, the placeholder for the opening prompt no hook carried (CC-6), then the hook's own event.
      expect(engine.received).toEqual(["s:session-start", "s:prompt:not-captured", "s:tool-result:t1:Read:success"]);
      // The first postToolUse carries the note the session's start owes.
      expect(String(output.additional_context)).toContain("Rerail is on");
      expect(lookups.autostartDaemon).not.toHaveBeenCalled();
      expect(existsSync(join(process.env.RERAIL_HOME!, HOOK_FAILURES_FILE))).toBe(false);
    } finally {
      await engine.close();
    }
  });

  // A start is not cut at the hook's deadline: where the daemon fails to start, every tool call would wait through one.
  it("answers at once for a minute after its start of the daemon failed, starting one in the background instead", async () => {
    const root = await temporaryDirectory();
    vi.stubEnv("RERAIL_ENGINE_SOCKET", undefined);
    vi.stubEnv("RERAIL_AUTOSTART", "1");
    const { embedder: _testRuntime, ...daemonPath } = hookOptions(root);
    await markCursorCloud(daemonPath.databasePath);
    await mkdir(process.env.RERAIL_HOME!, { recursive: true });
    lookups.runningDaemonEngineEndpoint.mockClear().mockResolvedValueOnce({ status: "absent" }).mockResolvedValueOnce({ status: "absent" });
    lookups.daemonEngineEndpoint.mockClear().mockRejectedValueOnce(new Error("the daemon exited at its start"));
    lookups.autostartDaemon.mockClear().mockImplementationOnce(() => {});
    await expect(runCursorHook(toolResult(root), daemonPath)).rejects.toThrow(/exited at its start/u);
    expect(await runCursorHook(toolResult(root), daemonPath)).toEqual({});
    expect(lookups.daemonEngineEndpoint).toHaveBeenCalledTimes(1);
    expect(lookups.autostartDaemon).toHaveBeenCalledTimes(1);
  });

  it("answers at once without the marker, leaving the event for the daemon it starts in the background", async () => {
    const root = await temporaryDirectory();
    vi.stubEnv("RERAIL_ENGINE_SOCKET", undefined);
    vi.stubEnv("RERAIL_AUTOSTART", "1");
    const { embedder: _testRuntime, ...daemonPath } = hookOptions(root);
    lookups.runningDaemonEngineEndpoint.mockClear().mockResolvedValueOnce({ status: "absent" });
    lookups.daemonEngineEndpoint.mockClear();
    lookups.autostartDaemon.mockClear().mockImplementationOnce(() => {});
    expect(await runCursorHook(toolResult(root), daemonPath)).toEqual({});
    expect(lookups.daemonEngineEndpoint).not.toHaveBeenCalled();
    expect(lookups.autostartDaemon).toHaveBeenCalledTimes(1);
    expect(readdirSync(join(process.env.RERAIL_HOME!, UNTAKEN_EVENTS_DIR)).filter(name => name.endsWith(".json"))).toHaveLength(1);
    expect(existsSync(join(process.env.RERAIL_HOME!, HOOK_FAILURES_FILE))).toBe(false);
  });
});

it("reads a daemon's cut of the request it admitted as no daemon listening", () => {
  // The code the engine link gives such a cut (`ADMISSION_CUT`).
  const cut = Object.assign(new Error("socket hang up"), { code: "ERR_RERAIL_ADMISSION_CUT" });
  expect(unreachable(cut)).toMatchObject({ name: "DaemonUnreachableError", message: "socket hang up", cause: cut });
});
