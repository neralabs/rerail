import { type ChildProcess, execFileSync, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { once } from "node:events";
import { setTimeout as delay } from "node:timers/promises";
import { mkdir, readdir, readFile, realpath, rm, writeFile } from "node:fs/promises";
import { createServer as createHttpServer, type IncomingMessage, type Server, ServerResponse } from "node:http";
import type { AddressInfo } from "node:net";
import { join } from "node:path";
import { createInterface } from "node:readline";
import Database from "better-sqlite3";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { z } from "zod";
import { type AdapterDelivery, codeRuleSchema, conflictNote, defaultRerailDatabasePath, type RerailEventLoop, sessionStartNote } from "../../../src/engine/index.js";
import { DAEMON_ACCESS_HEADER, RerailRuntime, SqliteSessionReader } from "../../../src/runtime/index.js";
import { claudeHookOutput, handleClaudeEvent } from "../../../src/hosts/claude/claude-hook-adapter.js";
import { runClaudeHook } from "../../../src/hosts/claude/claude-hook.js";
import { bindSteerReceipt, type HookInput, type HookOptions } from "../../../src/harness/index.js";
import { dashboardOrigin, presentedSessionNoteRules } from "../../../src/presentation/index.js";
import { answering, countingDaemon, type CountingDaemon, hookOptions, scriptedLoop, serveText, temporaryDirectories, sessionDatabaseQuery, eventRows } from "../../support/hook-events.js";
import { startTestRepository, stopTestRepository } from "../../support/started-repository.js";
import { setUpTestRepository } from "../../support/repository-rules.js";
import { gitRepository } from "../../support/repository-setup.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { startChurn } from "../../support/processes/churn.js";
import { denyAccess, restoreAccess } from "../../support/platform/deny-access.js";
import { editSteer, steeredRules } from "../../support/steers.js";
import { closeNativeTestDaemons, daemonRequests, eventRequests, startNativeTestDaemon, UNFINISHED } from "../../support/native-daemon.js";
import { testEngineEndpoint } from "../../support/platform/engine-endpoint.js";

/**
 * How long each event's request waits before it goes out on the hook's engine link (`engineLink`): none, unless a test
 * sets it, as for a hook slow to reach the daemon.
 */
const links = vi.hoisted(() => ({ beforeSendMs: 0 }));
vi.mock("../../../src/runtime/daemon/engine-link.js", async () => {
  const actual = await vi.importActual<typeof import("../../../src/runtime/daemon/engine-link.js")>("../../../src/runtime/daemon/engine-link.js");
  return {
    ...actual,
    engineLink: (...args: Parameters<typeof actual.engineLink>) => {
      const link = actual.engineLink(...args);
      return {
        ...link,
        ingest: async (...request: Parameters<typeof link.ingest>) => {
          if (links.beforeSendMs > 0) await delay(links.beforeSendMs);
          return await link.ingest(...request);
        },
      };
    },
  };
});

/**
 * The daemon's waits (`daemon-waits.ts`) as the hook reads them, each as it waits: the product's, unless a test sets
 * its own, as the tests that wait out a busy or silent daemon do.
 */
const waits = vi.hoisted(() => ({ probeMs: undefined as number | undefined, busyMs: undefined as number | undefined }));
vi.mock("../../../src/runtime/daemon/daemon-waits.js", async () => {
  const actual = await vi.importActual<typeof import("../../../src/runtime/daemon/daemon-waits.js")>("../../../src/runtime/daemon/daemon-waits.js");
  return {
    ...actual,
    get PROBE_TIMEOUT_MS() { return waits.probeMs ?? actual.PROBE_TIMEOUT_MS; },
    get BUSY_DAEMON_WAIT_MS() { return waits.busyMs ?? actual.BUSY_DAEMON_WAIT_MS; },
    get HOOK_DAEMON_WAIT_MS() { return (waits.probeMs ?? actual.PROBE_TIMEOUT_MS) + (waits.busyMs ?? actual.BUSY_DAEMON_WAIT_MS); },
  };
});

/**
 * The pipe or socket of each proof this process asks an engine for (`engineCapabilityProof`) and of each question it
 * asks Windows of who serves a pipe (`pipeServer`); both answer as they do.
 */
const asked = vi.hoisted(() => ({ proofs: [] as string[], holders: [] as string[] }));
vi.mock("../../../src/runtime/daemon/engine-proof.js", async () => {
  const actual = await vi.importActual<typeof import("../../../src/runtime/daemon/engine-proof.js")>("../../../src/runtime/daemon/engine-proof.js");
  return {
    ...actual,
    engineCapabilityProof: async (...args: Parameters<typeof actual.engineCapabilityProof>) => {
      asked.proofs.push(args[0]);
      return await actual.engineCapabilityProof(...args);
    },
  };
});
vi.mock("../../../src/runtime/daemon/engine-pipe.js", async () => {
  const actual = await vi.importActual<typeof import("../../../src/runtime/daemon/engine-pipe.js")>("../../../src/runtime/daemon/engine-pipe.js");
  return {
    ...actual,
    pipeServer: async (...args: Parameters<typeof actual.pipeServer>) => {
      asked.holders.push(args[0]);
      return await actual.pipeServer(...args);
    },
  };
});

const temporaryDirectory = temporaryDirectories("rerail-claude-hook-");

/** A code rule that steers every `print(` in a Python file. */
const NO_PRINT = codeRuleSchema.parse({
  format: "rerail.policy/v1", id: "test:no-print", revision: 1, mode: "steer",
  scope: { include: ["**/*.py"], exclude: [] },
  clauses: [{
    id: "no-print",
    violation: { code: "PRINT", anchor: "witness.span", message: "Use logging" },
    forbid: { regex: { pattern: "\\bprint\\(", source: "file.content" } },
  }],
});

/**
 * `hookOptions` without the test's embedder, so a hook takes the daemon path a coding agent's hook takes, and, unless
 * `keepDatabase`, without the test's database, so the hook reads the one the daemon serves.
 */
function daemonHookOptions(root: string, { keepDatabase }: { keepDatabase: boolean }): HookOptions {
  const options = hookOptions(root);
  delete options.embedder;
  if (!keepDatabase) delete options.databasePath;
  return options;
}

function delivery(requested: AdapterDelivery["requested"], content: string, ruleIds: readonly string[] = [], rules = steeredRules(ruleIds)): AdapterDelivery {
  return { sessionId: "claude-session", requested, mechanism: "additional-context", content, ruleIds, rules };
}

/** Serves hook events through the harness entry as the hook process does, collecting each steer receipt's rule ids. */
function receiptServer(storageRoot: string) {
  const receipts: Array<readonly string[]> = [];
  const serve = async (input: HookInput, loop: RerailEventLoop) => JSON.parse((await serveText(
    parsed => handleClaudeEvent(parsed, loop, storageRoot, { NO_COLOR: "1" }).then(output => bindSteerReceipt(output, (_receipt, ruleIds) => { receipts.push(ruleIds); })),
    JSON.stringify(input),
  )).stdout) as unknown;
  return { receipts, serve };
}

describe("Claude Code hook without a daemon", () => {
  it.each(["", "\n"])("starts a new line after another hook's export ending in %j", async ending => {
    const root = await temporaryDirectory({ started: false });
    const file = join(root, "env");
    await writeFile(file, `export FOO=bar${ending}`);
    const start = { session_id: "s", cwd: root, hook_event_name: "SessionStart", source: "startup" };
    await handleClaudeEvent(start, scriptedLoop({}), join(root, "sessions"), { CLAUDE_ENV_FILE: file });
    expect(await readFile(file, "utf8")).toBe("export FOO=bar\nexport RERAIL_SESSION_ID=s\n");
  });

  it("answers {} at once after the session's start, without starting a daemon, so no tool call shows a hook error", async () => {
    const root = await temporaryDirectory();
    vi.stubEnv("RERAIL_ENGINE_SOCKET", undefined);
    try {
      // The test runtime's embedder is left out, so the hook takes the daemon path a coding agent's hook takes.
      const daemonPath = daemonHookOptions(root, { keepDatabase: true });
      const output = await runClaudeHook({
        session_id: "s", cwd: root, hook_event_name: "PostToolUse", tool_name: "Write", tool_use_id: "t", tool_input: {}, tool_response: "ok",
      }, daemonPath);
      expect(output).toEqual({});
      await expect(readFile(join(process.env.RERAIL_HOME!, "daemon.json"))).rejects.toMatchObject({ code: "ENOENT" });
    } finally {
      vi.unstubAllEnvs();
    }
  });
});

/**
 * A listener on an engine pipe in a process of its own (`path`, then `mode`): another process answers 500; the home's
 * older daemon answers the proof 404, as Rerail 0.1.4's did, and each event as an engine does. Each request is written
 * out as its method, path and capability. It ends once its stdin does.
 */
const LISTENER_APART = `
const server = require("node:http").createServer((request, response) => {
  let body = "";
  request.setEncoding("utf8").on("data", chunk => { body += chunk; });
  request.on("end", () => {
    process.stdout.write(request.method + " " + request.url + " " + (request.headers["x-rerail-access"] ?? "no capability") + "\\n");
    if (process.argv[2] !== "older daemon" || request.url !== "/events") return void response.writeHead(process.argv[2] === "older daemon" ? 404 : 500).end();
    response.writeHead(200, { "content-type": "application/json" }).end(JSON.stringify({ eventId: JSON.parse(body).event.eventId, deliveries: [] }));
  });
});
server.listen(process.argv[1], () => process.stdout.write("listening\\n"));
process.stdin.on("end", () => { server.close(); server.closeAllConnections(); }).resume();
`;

interface ListenerApart {
  pid: number;
  /** Ends it, and gives every request it got. */
  stop(): Promise<string[]>;
}

async function listenerApart(path: string, mode: "other process" | "older daemon", started: ChildProcess[]): Promise<ListenerApart> {
  const child = spawn(process.execPath, ["-e", LISTENER_APART, path, mode], { stdio: ["pipe", "pipe", "inherit"], windowsHide: true });
  started.push(child);
  const received: string[] = [];
  const listening = Promise.withResolvers<void>();
  createInterface({ input: child.stdout }).on("line", line => (line === "listening" ? listening.resolve() : received.push(line)));
  child.once("exit", () => listening.reject(new Error(`the ${mode} ended before it listened`)));
  await listening.promise;
  return {
    pid: child.pid!,
    stop: async () => {
      const closed = once(child, "close");
      child.stdin.end();
      await closed;
      return received;
    },
  };
}

describe("Claude Code hook with a daemon that misses its health probe", () => {
  // The hook's waits for the daemon, shorter than the product's 2 s probe and 10 s busy wait, in the same order and
  // with the same 2 s start check (`READ_TIMEOUT_MS`) before them: a hook waits `HOOK_WAIT_MS` from the event's arrival.
  // The probe stays long enough that hooks waiting in turn would finish a second or more apart.
  const PROBE_MS = 1_000;
  const BUSY_MS = 6_000;
  const HOOK_WAIT_MS = PROBE_MS + BUSY_MS;
  const servers: Server[] = [];
  const apart: ChildProcess[] = [];
  beforeEach(() => {
    waits.probeMs = PROBE_MS;
    waits.busyMs = BUSY_MS;
  });
  afterEach(async () => {
    for (const child of apart.splice(0)) child.kill();
    waits.probeMs = undefined;
    waits.busyMs = undefined;
    vi.unstubAllEnvs();
    await Promise.all(servers.splice(0).map(server => {
      server.closeAllConnections();
      return new Promise(resolve => server.close(resolve));
    }));
    await closeNativeTestDaemons();
  });

  /** A listener at a new loopback URL that answers each request as `upstream` does, `delayMs` late: a busy daemon. */
  async function slowFront(upstream: string, delayMs: number): Promise<string> {
    const server = createHttpServer((request, response) => {
      setTimeout(() => {
        const headers = Object.fromEntries(Object.entries(request.headers).filter((entry): entry is [string, string] => typeof entry[1] === "string"));
        fetch(new URL(request.url ?? "/", upstream), { headers }).then(async answer => {
          response.writeHead(answer.status, { "content-type": answer.headers.get("content-type") ?? "application/json" });
          response.end(await answer.text());
        }, () => response.destroy());
      }, delayMs);
    });
    servers.push(server);
    await new Promise<void>(resolve => server.listen(0, "127.0.0.1", resolve));
    return `http://127.0.0.1:${(server.address() as AddressInfo).port}/`;
  }

  /** Rewrites the home's daemon.json with `change` applied; returns the state as the daemon wrote it. */
  async function rewriteState(change: (state: Record<string, unknown>) => Record<string, unknown>): Promise<Record<string, unknown>> {
    const stateFile = join(process.env.RERAIL_HOME!, "daemon.json");
    const state = JSON.parse(await readFile(stateFile, "utf8")) as Record<string, unknown>;
    await writeFile(stateFile, JSON.stringify(change(state)));
    return state;
  }

  function eventIds(): string[] {
    const database = new Database(defaultRerailDatabasePath(), { readonly: true });
    try {
      return database.prepare<[], { eventId: string }>("SELECT event_id AS eventId FROM events ORDER BY sequence").all().map(row => row.eventId);
    } finally {
      database.close();
    }
  }

  /** The daemon's own refusal of the start check as it arrives: 401 without the capability, 400 for a header it cannot read. */
  const refusedStartCheck = (status: 400 | 401) => (incoming: IncomingMessage): void => {
    if (incoming.headers["x-rerail-hook-start"] === undefined) return;
    if (status === 401) delete incoming.headers[DAEMON_ACCESS_HEADER];
    else incoming.headers["x-rerail-hook-start"] = "";
  };

  it.each([
    { when: "the daemon record has no hookAddress", daemon: "older", first: "GET /api/presentation", answers: [200] },
    { when: "the start check gets no 102 in time", daemon: "silent", first: "POST /events", answers: [UNFINISHED, 200] },
    { when: "the start check gets a 401", daemon: 401, first: "POST /events", answers: [401, 200] },
    { when: "the start check gets a 400", daemon: 400, first: "POST /events", answers: [400, 200] },
  ] as const)("sends the event once through the ordinary lookup when $when", async ({ daemon, first, answers }) => {
    const cwd = await temporaryDirectory({ started: false });
    startTestRepository(cwd);
    vi.stubEnv("RERAIL_ENGINE_SOCKET", undefined);
    await startNativeTestDaemon(cwd);
    const processing = vi.spyOn(ServerResponse.prototype, "writeProcessing");
    try {
      if (daemon === "older") await rewriteState(({ hookAddress: _address, ...state }) => state);
      if (daemon === "silent") {
        vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
        processing.mockImplementationOnce(() => {
          vi.advanceTimersByTime(PROBE_MS);
          vi.useRealTimers();
        });
      }
      const refuse = typeof daemon === "number" ? refusedStartCheck(daemon) : undefined;
      const { requests, eventAnswers } = await daemonRequests(() => runClaudeHook({ cwd, session_id: "s", hook_event_name: "SessionStart", source: "startup" }), refuse);
      expect(requests.filter(read => read !== "POST /proof")).toEqual([first, "GET /healthz", "POST /events"]);
      expect(eventAnswers).toEqual(answers);
      expect(eventIds().filter(id => id === "s:SessionStart")).toEqual(["s:SessionStart"]);
    } finally {
      vi.useRealTimers();
      processing.mockRestore();
    }
  });

  // RERAIL_AUTOSTART=1 is a person's session, where the session-start hook may start a daemon; 0 starts none.
  it.each(["1", "0"])("waits for a busy daemon to answer as itself, then records the session (RERAIL_AUTOSTART=%s)", { timeout: 60_000 }, async autostart => {
    const root = await temporaryDirectory();
    startTestRepository(root);
    vi.stubEnv("RERAIL_ENGINE_SOCKET", undefined);
    vi.stubEnv("RERAIL_AUTOSTART", autostart);
    const daemon = await startNativeTestDaemon(root);
    // The daemon answers 2.5 s late, past the start check's 2 s and the first probe's, as one does while an audit holds
    // its event loop.
    const front = await slowFront(daemon.url, 2_500);
    await rewriteState(state => ({ ...state, url: front, port: Number(new URL(front).port) }));
    const daemonPath = daemonHookOptions(root, { keepDatabase: false });
    const common = { session_id: "busy-session", cwd: root };
    await runClaudeHook({ ...common, hook_event_name: "SessionStart", source: "startup" }, daemonPath);
    await runClaudeHook({ ...common, hook_event_name: "UserPromptSubmit", prompt_id: "p1", prompt: "hi" }, daemonPath);
    expect(eventIds()).toEqual(expect.arrayContaining(["busy-session:SessionStart", "busy-session:prompt:p1"]));
  });

  it("sends no capability to an engine socket whose daemon never answers as itself, so a squatter gets none", { timeout: 60_000 }, async () => {
    const root = await temporaryDirectory();
    startTestRepository(root);
    vi.stubEnv("RERAIL_ENGINE_SOCKET", undefined);
    vi.stubEnv("RERAIL_AUTOSTART", "0");
    await startNativeTestDaemon(root);
    // Something else listens where the state file says the engine is, and nothing answers at the recorded URL.
    const received: string[] = [];
    const squatter = createHttpServer((request, response) => {
      received.push(`${request.method} ${request.url} ${String(request.headers["x-rerail-access"] ?? "no capability")}`);
      response.writeHead(500).end();
    });
    servers.push(squatter);
    const squatted = process.platform === "win32" ? `\\\\.\\pipe\\rerail-squatted-${process.pid}-${Date.now()}` : join(root, "squatted.sock");
    await new Promise<void>(resolve => squatter.listen(squatted, resolve));
    await rewriteState(state => ({ ...state, url: "http://127.0.0.1:1/", port: 1, kernelSocketPath: squatted }));
    const daemonPath = daemonHookOptions(root, { keepDatabase: false });
    const common = { session_id: "squatted-session", cwd: root };
    const start = await runClaudeHook({ ...common, hook_event_name: "SessionStart", source: "startup" }, daemonPath)
      .catch((error: unknown) => error);
    // Neither start records the session. Elsewhere the recorded pid is alive and its URL never answers, so the start
    // fails for that daemon; on Windows no engine on the recorded pipe proves itself, so no daemon runs, and the start
    // says that nothing is recorded, as it does for any start RERAIL_AUTOSTART keeps without a daemon.
    if (process.platform === "win32") expect(start).toEqual({ systemMessage: expect.stringContaining("so nothing is recorded") });
    else expect(start).toMatchObject({ name: "DaemonUnreachableError", cause: { name: "LiveDaemonError" } });
    expect(await runClaudeHook({ ...common, hook_event_name: "UserPromptSubmit", prompt_id: "p1", prompt: "hi" }, daemonPath)).toEqual({});
    // On Windows the hook asks the engine there to prove it holds the capability, which sends only a challenge.
    expect(received.filter(line => process.platform !== "win32" || line !== "POST /proof no capability")).toEqual([]);
  });

  /**
   * Another process listening on a new engine pipe, which Windows names as the pipe's holder; each request it gets is
   * kept as its method, path and capability, and answered 500. `received` gives every request once it is ended.
   */
  async function listenerInAnotherProcess(started: ChildProcess[]): Promise<{ otherProcessPipe: string; received: () => Promise<string[]> }> {
    const otherProcessPipe = `\\\\.\\pipe\\rerail-other-process-${process.pid}-${Date.now()}`;
    return { otherProcessPipe, received: (await listenerApart(otherProcessPipe, "other process", started)).stop };
  }

  /** daemon.json naming `pipe` as its engine's pipe, with nothing answering at the recorded URL. */
  async function recordEnginePipe(pipe: string): Promise<void> {
    await rewriteState(state => ({ ...state, url: "http://127.0.0.1:1/", port: 1, kernelSocketPath: pipe }));
  }

  // Off Windows the daemon's socket sits in a folder only the person can open, so no other account can hold it.
  it.runIf(process.platform === "win32").each([
    // As daemon.json does once a logoff or a reboot ended the daemon that wrote it.
    { names: "the pipe another process holds", inDaemonJson: true },
    // As daemon.json does when another process held the default pipe's name as the daemon started.
    { names: "the daemon's own pipe", inDaemonJson: false },
  ])("sends nothing to the engine pipe RERAIL_ENGINE_SOCKET names, its lookup not even a proof's challenge, when Windows names another process as its holder (daemon.json names $names)", { timeout: 60_000 }, async ({ inDaemonJson }) => {
    const root = await temporaryDirectory();
    startTestRepository(root);
    vi.stubEnv("RERAIL_AUTOSTART", "0");
    // The listener began before the daemon stamped its start in daemon.json, so only its pid tells it from the daemon.
    const { otherProcessPipe, received: otherProcessReceived } = await listenerInAnotherProcess(apart);
    await startNativeTestDaemon(root);
    if (inDaemonJson) await recordEnginePipe(otherProcessPipe);
    vi.stubEnv("RERAIL_ENGINE_SOCKET", otherProcessPipe);
    const daemonPath = daemonHookOptions(root, { keepDatabase: false });
    const common = { session_id: "other-process-session", cwd: root };
    const answers = [
      await runClaudeHook({ ...common, hook_event_name: "SessionStart", source: "startup" }, daemonPath).catch((error: unknown) => error),
      await runClaudeHook({ ...common, hook_event_name: "UserPromptSubmit", prompt_id: "p1", prompt: "hi" }, daemonPath).catch((error: unknown) => error),
    ];
    // Neither the capability nor an event reached the pipe. The hook's lookup wrote nothing to it; where daemon.json
    // names it, each hook's start check asked it for one proof, as it does at main (docs/threat-model.md, what remains).
    const received = await otherProcessReceived();
    expect(received).toEqual(inDaemonJson ? ["POST /proof no capability", "POST /proof no capability"] : []);
    const notThisHome = { name: "DaemonUnreachableError", message: expect.stringContaining(`${otherProcessPipe} is not this Rerail home's daemon`) };
    expect(answers).toEqual([expect.objectContaining(notThisHome), expect.objectContaining(notThisHome)]);
    // Each event lost so is in the hook failure log `rerail status` reads, with that reason.
    const notThisHomeLogged = (event: string) => expect.objectContaining({ event, reason: expect.stringContaining(`${otherProcessPipe} is not this Rerail home's daemon`) });
    const log = await readFile(join(process.env.RERAIL_HOME!, "hook-failures.jsonl"), "utf8");
    const failures = log.split("\n").filter(line => line !== "").map(line => JSON.parse(line) as { reason: string });
    expect(failures.filter(failure => failure.reason.includes(otherProcessPipe))).toEqual([notThisHomeLogged("SessionStart"), notThisHomeLogged("UserPromptSubmit")]);
  });

  it.runIf(process.platform === "win32")("sends a session's events to the home's own daemon of Rerail 0.1.4 or earlier on the pipe RERAIL_ENGINE_SOCKET names, which gives no proof, since Windows names that daemon as the pipe's holder", { timeout: 60_000 }, async () => {
    const root = await temporaryDirectory();
    startTestRepository(root);
    vi.stubEnv("RERAIL_AUTOSTART", "0");
    const pipe = `\\\\.\\pipe\\rerail-older-${process.pid}-${Date.now()}`;
    const older = await listenerApart(pipe, "older daemon", apart);
    // daemon.json as that daemon wrote it: its pid, its pipe and capability, and a start stamped after its process began.
    await mkdir(process.env.RERAIL_HOME!, { recursive: true });
    await writeFile(join(process.env.RERAIL_HOME!, "daemon.json"), JSON.stringify({ pid: older.pid, host: "127.0.0.1", port: 1, url: "http://127.0.0.1:1/",
      version: "0.1.4", databasePath: defaultRerailDatabasePath(), kernelSocketPath: pipe, ui: "bundled", startedAt: Date.now(), packageRoot: root, accessToken: "older-capability" }));
    vi.stubEnv("RERAIL_ENGINE_SOCKET", pipe);
    const daemonPath = daemonHookOptions(root, { keepDatabase: false });
    const common = { session_id: "older-session", cwd: root };
    await runClaudeHook({ ...common, hook_event_name: "SessionStart", source: "startup" }, daemonPath);
    await runClaudeHook({ ...common, hook_event_name: "UserPromptSubmit", prompt_id: "p1", prompt: "hi" }, daemonPath);
    expect((await older.stop()).filter(line => line.startsWith("POST /events"))).toEqual(["POST /events older-capability", "POST /events older-capability"]);
  });

  it("records a session's events at the daemon's engine socket RERAIL_ENGINE_SOCKET names, which on Windows proves itself first", { timeout: 60_000 }, async () => {
    const root = await temporaryDirectory();
    startTestRepository(root);
    vi.stubEnv("RERAIL_AUTOSTART", "0");
    const daemon = await startNativeTestDaemon(root);
    vi.stubEnv("RERAIL_ENGINE_SOCKET", daemon.kernelSocketPath);
    const daemonPath = daemonHookOptions(root, { keepDatabase: false });
    const common = { session_id: "named-session", cwd: root };
    await runClaudeHook({ ...common, hook_event_name: "SessionStart", source: "startup" }, daemonPath);
    await runClaudeHook({ ...common, hook_event_name: "UserPromptSubmit", prompt_id: "p1", prompt: "hi" }, daemonPath);
    expect(eventIds()).toEqual(expect.arrayContaining(["named-session:SessionStart", "named-session:prompt:p1"]));
  });

  // On Windows the proof the hook's start check asks of the pipe daemon.json names also shows the pipe the variable
  // names to be the daemon's, for an event that arrived before it: the hook asks no second proof and does not ask
  // Windows. Off Windows the daemon's socket sits in a folder only the person can open, and nothing is asked.
  it("asks one proof, its start check's, and Windows nothing, for a prompt hook whose RERAIL_ENGINE_SOCKET names the daemon's pipe", { timeout: 60_000 }, async () => {
    const root = await temporaryDirectory();
    startTestRepository(root);
    vi.stubEnv("RERAIL_AUTOSTART", "0");
    const daemon = await startNativeTestDaemon(root);
    vi.stubEnv("RERAIL_ENGINE_SOCKET", daemon.kernelSocketPath);
    const daemonPath = daemonHookOptions(root, { keepDatabase: false });
    const common = { session_id: "one-proof-session", cwd: root };
    await runClaudeHook({ ...common, hook_event_name: "SessionStart", source: "startup" }, daemonPath);
    asked.proofs.length = 0;
    asked.holders.length = 0;
    await runClaudeHook({ ...common, hook_event_name: "UserPromptSubmit", prompt_id: "p1", prompt: "hi" }, daemonPath);
    expect(asked.proofs).toEqual(process.platform === "win32" ? [daemon.kernelSocketPath] : []);
    expect(asked.holders).toEqual([]);
    expect(eventIds()).toContain("one-proof-session:prompt:p1");
  });

  /** A listener at a new loopback URL that takes every request and answers none: a daemon whose event loop is held. */
  async function silentFront(): Promise<string> {
    const server = createHttpServer(() => undefined);
    servers.push(server);
    await new Promise<void>(resolve => server.listen(0, "127.0.0.1", resolve));
    return `http://127.0.0.1:${(server.address() as AddressInfo).port}/`;
  }

  it("waits out a silent daemon once for a session's concurrent hooks, not once per hook in turn", { timeout: 90_000 }, async () => {
    const root = await temporaryDirectory();
    startTestRepository(root);
    vi.stubEnv("RERAIL_ENGINE_SOCKET", undefined);
    await startNativeTestDaemon(root);
    const daemonPath = daemonHookOptions(root, { keepDatabase: false });
    const common = { session_id: "parallel-session", cwd: root };
    await runClaudeHook({ ...common, hook_event_name: "SessionStart", source: "startup" }, daemonPath);
    // Parallel tool calls and subagents send one session's PreToolUse hooks at once, while a walk holds the daemon.
    const front = await silentFront();
    await rewriteState(state => ({ ...state, url: front, port: Number(new URL(front).port) }));
    const started = performance.now();
    const toolCall = async (id: string): Promise<number> => {
      await runClaudeHook({ ...common, hook_event_name: "PreToolUse", tool_name: "Read", tool_use_id: id, tool_input: { file_path: "a.ts" } }, daemonPath);
      return performance.now() - started;
    };
    const finished = await Promise.all([toolCall("t1"), toolCall("t2"), toolCall("t3")]);
    // Each hook gives up on the silent daemon `HOOK_WAIT_MS` after its event arrives. Under the session's lock each
    // would begin its wait when the one before it gave up, and the three would finish a probe or more apart.
    expect(Math.max(...finished) - Math.min(...finished)).toBeLessThan(PROBE_MS);
  });

  it("gives up on a silent daemon at the hook's wait after the event arrives, the start check's read of it included", { timeout: 60_000 }, async () => {
    const root = await temporaryDirectory();
    startTestRepository(root);
    vi.stubEnv("RERAIL_ENGINE_SOCKET", undefined);
    await startNativeTestDaemon(root);
    const daemonPath = daemonHookOptions(root, { keepDatabase: false });
    const common = { session_id: "silent-session", cwd: root };
    await runClaudeHook({ ...common, hook_event_name: "SessionStart", source: "startup" }, daemonPath);
    const front = await silentFront();
    await rewriteState(state => ({ ...state, url: front, port: Number(new URL(front).port) }));
    const timeouts = vi.spyOn(AbortSignal, "timeout");
    try {
      expect(await runClaudeHook({ ...common, hook_event_name: "PreToolUse", tool_name: "Read", tool_use_id: "t1", tool_input: { file_path: "a.ts" } }, daemonPath)).toEqual({});
      // Had the wait begun after the start check, the check would have requested 2 s and the endpoint lookup its own
      // `HOOK_WAIT_MS` on top; sharing one arrival deadline keeps every timeout budget within `HOOK_WAIT_MS`.
      const budgets = timeouts.mock.calls.map(([ms]) => ms);
      expect(budgets.length).toBeGreaterThanOrEqual(2);
      expect(budgets.reduce((total, ms) => total + ms, 0)).toBeLessThanOrEqual(HOOK_WAIT_MS + 100);
    } finally {
      timeouts.mockRestore();
    }
  });

  // RERAIL_AUTOSTART=1 is a person's session, where the start finds the daemon alive and waits for it; 0 starts none.
  it.each(["1", "0"])("gives up on a silent daemon at a session's start at the hook's wait after the event arrives (RERAIL_AUTOSTART=%s)", { timeout: 60_000 }, async autostart => {
    const root = await temporaryDirectory();
    startTestRepository(root);
    vi.stubEnv("RERAIL_ENGINE_SOCKET", undefined);
    vi.stubEnv("RERAIL_AUTOSTART", autostart);
    await startNativeTestDaemon(root);
    const front = await silentFront();
    await rewriteState(state => ({ ...state, url: front, port: Number(new URL(front).port) }));
    const daemonPath = daemonHookOptions(root, { keepDatabase: false });
    const timeouts = vi.spyOn(AbortSignal, "timeout");
    try {
      await expect(runClaudeHook({ session_id: "silent-start", cwd: root, hook_event_name: "SessionStart", source: "startup" }, daemonPath))
        .rejects.toThrow(/is alive but not answering/u);
      // Had the wait begun after the start check, the check would have requested 2 s and the start's lookup its own
      // `HOOK_WAIT_MS`, and with RERAIL_AUTOSTART=0 the busy wait twice.
      const budgets = timeouts.mock.calls.map(([ms]) => ms);
      expect(budgets.length).toBeGreaterThanOrEqual(2);
      expect(budgets.reduce((total, ms) => total + ms, 0)).toBeLessThanOrEqual(HOOK_WAIT_MS + 100);
    } finally {
      timeouts.mockRestore();
    }
  });
});

describe("Claude Code hook with a running daemon", () => {
  afterEach(async () => {
    vi.unstubAllEnvs();
    await closeNativeTestDaemons();
  });

  const LedgerSample = z.object({
    type: z.literal("sample"),
    item: z.object({ text: z.string(), metadata: z.object({ fields: z.object({ eventId: z.string(), boundary: z.string() }) }) }),
  });

  /** Each sample of `sessionId` the session's ledger under `root` holds at `boundary`, with the event that made it. */
  async function ledgerSamples(root: string, sessionId: string, boundary: string): Promise<Array<{ eventId: string; text: string }>> {
    const folder = createHash("sha256").update(sessionId).digest("hex");
    const lines = (await readFile(join(root, "sessions", folder, "events.jsonl"), "utf8")).split("\n").filter(Boolean);
    return lines.flatMap(line => {
      const entry = LedgerSample.safeParse(JSON.parse(line));
      if (!entry.success || entry.data.item.metadata.fields.boundary !== boundary) return [];
      return [{ eventId: entry.data.item.metadata.fields.eventId, text: entry.data.item.text }];
    });
  }

  it("gives the session note its link and rules from the daemon's answer to the session's start, reading neither again", { timeout: 60_000 }, async () => {
    const root = await temporaryDirectory();
    startTestRepository(root);
    vi.stubEnv("RERAIL_ENGINE_SOCKET", undefined);
    await startNativeTestDaemon(root);
    const options = daemonHookOptions(root, { keepDatabase: false });
    const session = { session_id: "noted-session", cwd: root };
    const { requests, result: start } = await daemonRequests(async () => {
      const output = await runClaudeHook({ ...session, hook_event_name: "SessionStart", source: "startup" }, options);
      await runClaudeHook({ ...session, hook_event_name: "UserPromptSubmit", prompt_id: "p1", prompt: "hi" }, options);
      return output;
    });
    // The same note the daemon's HTTP API gives, read here after the hook.
    const note = sessionStartNote(await dashboardOrigin(root), "claude-code", "noted-session", await presentedSessionNoteRules({ host: "claude-code", sessionId: "noted-session", cwd: root }));
    expect(start).toEqual({ hookSpecificOutput: { hookEventName: "SessionStart", additionalContext: note } });
    expect(requests).toEqual([...eventRequests, ...eventRequests]);

    stopTestRepository(root);
    expect(await runClaudeHook({ session_id: "stopped", cwd: root, hook_event_name: "SessionStart", source: "startup" }, options)).toEqual({});
  });

  // Claude Code cancels a SessionEnd hook past 1.5 s and tells the person it failed. A parent session's end waited 2 to
  // 6 s for the daemon to record and close it; it is the daemon's to finish, and nothing comes back to deliver.
  it("hands a session's end to a daemon that takes long over it, ending the hook, and the daemon still ends the session", { timeout: 60_000 }, async () => {
    const root = await temporaryDirectory();
    startTestRepository(root);
    vi.stubEnv("RERAIL_ENGINE_SOCKET", undefined);
    await startNativeTestDaemon(root);
    const options = daemonHookOptions(root, { keepDatabase: false });
    const common = { session_id: "ending-session", cwd: root };
    await runClaudeHook({ ...common, hook_event_name: "SessionStart", source: "startup" }, options);
    const held = Promise.withResolvers<void>();
    const ingest = RerailRuntime.prototype.ingest;
    const holding = vi.spyOn(RerailRuntime.prototype, "ingest").mockImplementation(async function (this: RerailRuntime, ...args) {
      if (args[0].kind === "session-end") await held.promise;
      return await ingest.apply(this, args);
    });
    const query = <Row>(sql: string): Row[] => {
      const database = new Database(defaultRerailDatabasePath(), { readonly: true });
      try {
        return database.prepare<[], Row>(sql).all();
      } finally {
        database.close();
      }
    };
    const ended = () => query<{ ended: number | null }>("SELECT ended_at AS ended FROM sessions WHERE session_id = 'ending-session'")[0]?.ended ?? null;
    try {
      // The hook process as Claude Code runs it, so its end is its process's.
      const hook = spawn(process.execPath, ["--import", "tsx", join(process.cwd(), "src", "hosts", "claude", "claude-hook.ts")], {
        env: { ...process.env, CLAUDE_PROJECT_DIR: root, RERAIL_STORAGE_ROOT: options.storageRoot }, stdio: ["pipe", "pipe", "inherit"], windowsHide: true,
      });
      const stdout: Buffer[] = [];
      hook.stdout.on("data", (chunk: Buffer) => stdout.push(chunk));
      hook.stdin.end(JSON.stringify({ ...common, hook_event_name: "SessionEnd", reason: "exit" }));
      const [code] = await once(hook, "close") as [number | null];
      // The hook ended while the daemon still held its end.
      expect({ code, stdout: Buffer.concat(stdout).toString("utf8") }).toEqual({ code: 0, stdout: "{}\n" });
      expect(ended()).toBeNull();
    } finally {
      held.resolve();
      holding.mockRestore();
    }
    await vi.waitFor(() => expect(ended()).not.toBeNull(), { timeout: 10_000, interval: 20 });
    expect(query("SELECT event_id AS eventId FROM events WHERE session_id = 'ending-session' AND kind = 'session-end'")).toEqual([{ eventId: "ending-session:SessionEnd" }]);
  });

  it("ends a reply at its empty last batch and stores the whole reply, blank line kept, as one message", { timeout: 60_000 }, async () => {
    const root = await temporaryDirectory();
    startTestRepository(root);
    vi.stubEnv("RERAIL_ENGINE_SOCKET", undefined);
    await startNativeTestDaemon(root);
    // Claude Code runs the hook once per batch, so only the daemon holds a reply from one batch to the next.
    const daemonPath = daemonHookOptions(root, { keepDatabase: false });
    const common = { session_id: "reply-session", cwd: root };
    await runClaudeHook({ ...common, hook_event_name: "SessionStart", source: "startup" }, daemonPath);

    const reply = { ...common, hook_event_name: "MessageDisplay", turn_id: "turn-1", message_id: "m1" };
    for (const [index, delta, final] of [[0, "Here is the plan:\n", false], [1, "\n", false], [2, "Fix the test.\n", false], [3, "", true]] as const) {
      expect(await runClaudeHook({ ...reply, index, delta, final }, daemonPath)).toEqual({});
    }

    // The empty last batch ends the reply: the session's record gains it whole, once, as the message every conversation
    // rule on a whole message checks.
    expect(await ledgerSamples(root, "reply-session", "message")).toEqual([
      { eventId: "reply-session:message:m1:3", text: "Here is the plan:\n\nFix the test." },
    ]);
  });

  it("records and checks a session in a worktree whose main checkout was deleted, under the repository it was recorded in", { timeout: 60_000 }, async () => {
    const root = await temporaryDirectory({ started: false });
    const main = join(root, "main");
    const worktree = join(root, "feature");
    await mkdir(main);
    const git = (cwd: string, ...args: string[]) => execFileSync("git", ["-c", "user.name=t", "-c", "user.email=t@t", ...args], { cwd, stdio: "ignore" });
    git(main, "init", "-q", "-b", "main");
    git(main, "commit", "-q", "--allow-empty", "-m", "first");
    git(main, "worktree", "add", "-q", "-b", "feature", worktree);
    setUpTestRepository(main, { library: [{ kind: "code", rule: NO_PRINT }] });
    startTestRepository(worktree);
    // Git refuses the worktree from here on: its .git file names a Git folder that went with the main checkout.
    await removeFolder(main);
    vi.stubEnv("RERAIL_ENGINE_SOCKET", undefined);
    await startNativeTestDaemon(root);
    const daemonPath = daemonHookOptions(root, { keepDatabase: false });

    const common = { session_id: "gone-main-session", cwd: worktree };
    const file = join(worktree, "app.py");
    const content = "print(1)\n";
    const write = { ...common, tool_name: "Write", tool_use_id: "tool-1", tool_input: { file_path: file, content } };
    await runClaudeHook({ ...common, hook_event_name: "SessionStart", source: "startup" }, daemonPath);
    await runClaudeHook({ ...write, hook_event_name: "PreToolUse" }, daemonPath);
    await writeFile(file, content);
    const result = await runClaudeHook({ ...write, hook_event_name: "PostToolUse", tool_response: "ok" }, daemonPath);
    const stop = await runClaudeHook({ ...common, hook_event_name: "Stop", prompt_id: "p1", stop_hook_active: false }, daemonPath);

    const database = new Database(defaultRerailDatabasePath(), { readonly: true });
    try {
      expect(database.prepare("SELECT kind FROM events WHERE session_id = ? AND kind IN ('call', 'result', 'turn-end') ORDER BY sequence")
        .all("gone-main-session")).toEqual([{ kind: "call" }, { kind: "result" }, { kind: "turn-end" }]);
    } finally {
      database.close();
    }
    expect(JSON.stringify([result, stop])).toContain("test:no-print");
  });

  describe("a session whose turn ends cannot check part of the repository", () => {
    /** A regex rule on every Python file, so the session's code rules run and its turn ends walk the repository. */
    const PYTHON_RULE = codeRuleSchema.parse({
      format: "rerail.policy/v1", id: "test:needle", revision: 1, mode: "log", scope: { include: ["**/*.py"], exclude: [] },
      clauses: [{ id: "needle", violation: { code: "NEEDLE", anchor: "witness.span", message: "No needle" }, forbid: { regex: { pattern: "NEEDLE", source: "file.content" } } }],
    });
    const denied: string[] = [];
    afterEach(async () => {
      for (const folder of denied.splice(0)) await restoreAccess(folder);
    });

    /** A Git repository under `root` with the rule on, and a daemon serving it, as a person's started repository is. */
    async function startedRepository(root: string): Promise<string> {
      const repository = join(root, "repository");
      await mkdir(join(repository, "src"), { recursive: true });
      await writeFile(join(repository, "src", "app.py"), "def app():\n    return 1\n");
      execFileSync("git", ["init", "-q"], { cwd: repository });
      setUpTestRepository(repository, { library: [{ kind: "code", rule: PYTHON_RULE }] });
      vi.stubEnv("RERAIL_ENGINE_SOCKET", undefined);
      await startNativeTestDaemon(repository);
      return repository;
    }
    /** A replayed Claude Code session in `repository`: its start, then each turn's prompt and the Stop that ends it. */
    function claudeSession(repository: string, id: string) {
      const options = daemonHookOptions(repository, { keepDatabase: false });
      const common = { session_id: id, cwd: repository };
      let turn = 0;
      return {
        start: (source = "startup") => runClaudeHook({ ...common, hook_event_name: "SessionStart", source }, options),
        async turn() {
          turn += 1;
          await runClaudeHook({ ...common, hook_event_name: "UserPromptSubmit", prompt_id: `p${turn}`, prompt: "Tidy the app." }, options);
          return await runClaudeHook({ ...common, hook_event_name: "Stop", prompt_id: `p${turn}`, stop_hook_active: false, last_assistant_message: "Done." }, options);
        },
        /** Ends turns until one ends with the session's code rules running, so its walk ran; at most 30. */
        async walked() {
          for (let tries = 0; tries < 30; tries += 1) {
            const pending = kindCount(id, "code-rules-pending");
            await this.turn();
            if (kindCount(id, "code-rules-pending") === pending) return;
          }
          throw new Error(`${id}: the session's code rules never ran`);
        },
      };
    }
    function kindCount(sessionId: string, kind: string): number {
      const database = new Database(defaultRerailDatabasePath(), { readonly: true });
      try {
        return database.prepare<[string, string], { n: number }>("SELECT count(*) AS n FROM events WHERE session_id = ? AND kind = ?").get(sessionId, kind)!.n;
      } finally {
        database.close();
      }
    }
    /** The session's `source-discovery-gap` rows, each payload but its boundary, in the order recorded. */
    function gapRows(sessionId: string): unknown[] {
      const database = new Database(defaultRerailDatabasePath(), { readonly: true });
      try {
        return database.prepare<[string], { payload: string }>(
          "SELECT payload_json AS payload FROM events WHERE session_id = ? AND kind = 'source-discovery-gap' ORDER BY sequence",
        ).all(sessionId).map(row => {
          const { boundary: _boundary, ...place } = JSON.parse(row.payload) as Record<string, unknown>;
          return place;
        });
      } finally {
        database.close();
      }
    }
    /** The places recorded for the session, each with why, once what a person reads (count and list) says the same. */
    function gapPlaces(sessionId: string): unknown[] {
      const rows = gapRows(sessionId);
      const reader = new SqliteSessionReader(defaultRerailDatabasePath());
      try {
        expect(reader.gaps(sessionId).discoveryGaps).toBe(rows.length);
        expect(reader.discoveryGaps(sessionId, 1_000).map(({ path, reason }) => ({ path, reason }))).toEqual(rows);
        return rows;
      } finally {
        reader.close();
      }
    }
    /** Takes the folder's rights away (`denyAccess`); whether that holds for the daemon these tests start. */
    async function deny(folder: string): Promise<boolean> {
      denied.push(folder);
      return await denyAccess(folder);
    }
    /** Whether a denial holds for this process, asked of a scratch folder under `root` before any session walks. */
    async function denialHolds(root: string): Promise<boolean> {
      const scratch = join(root, "denial-probe");
      await mkdir(scratch);
      const holds = await deny(scratch);
      await restoreAccess(scratch);
      return holds;
    }
    /**
     * Why `place` in `repository` is a place when the user is denied it: EACCES on POSIX; on Windows EPERM, whose look
     * again finds it still there. The error names the folder the walk opened, below the session folder's real path
     * (macOS's /tmp is /private/tmp).
     */
    async function deniedReason(repository: string, place: string): Promise<unknown> {
      if (process.platform !== "win32") return `EACCES: permission denied, opendir '${join(await realpath(repository), place)}'`;
      return expect.stringMatching(new RegExp(`^EPERM: operation not permitted, opendir '.+[\\\\/]${place.replaceAll("/", "[\\\\/]")}'$`));
    }

    it("records ten places that never change once each over 20 turn ends, and answers each Stop as before", { timeout: 180_000 }, async () => {
      const root = await temporaryDirectory({ started: false });
      const repository = await startedRepository(root);
      // Folders the user may not read, where a denial holds for this process; where it does not (root, or a Windows token
      // holding the backup privilege), Python files too large to read.
      const denies = await denialHolds(root);
      const places = Array.from({ length: 10 }, (_, index) => `src/pkg${index}`);
      for (const place of places) {
        await mkdir(join(repository, place));
        await writeFile(join(repository, place, "a.py"), "a = 1\n");
        if (!denies) await writeFile(join(repository, place, "big.py"), "x = 1\n".repeat(170_000));
      }
      const session = claudeSession(repository, "places-session");
      await session.start();
      await session.walked();
      if (denies) for (const place of places) expect(await deny(join(repository, place))).toBe(true);
      for (let turn = 0; turn < 20; turn += 1) expect(await session.turn()).toEqual({});

      const reasons = await Promise.all(places.map(async place => (denies ? await deniedReason(repository, place) : "Source exceeds 1000000 byte policy limit")));
      expect(gapRows("places-session")).toHaveLength(10);
      expect(gapPlaces("places-session")).toEqual(places.map((place, index) => ({ path: denies ? place : `${place}/big.py`, reason: reasons[index] })));
    });

    it("records nothing of the folders and files a running process makes and removes beside 30 turn ends", { timeout: 180_000 }, async () => {
      const root = await temporaryDirectory({ started: false });
      const repository = await startedRepository(root);
      const churn = join(repository, "src", "churn");
      await mkdir(churn);
      const session = claudeSession(repository, "churn-session");
      await session.start();
      await session.walked();
      const loop = startChurn(churn);
      let rounds = 0;
      try {
        for (let turn = 0; turn < 30; turn += 1) {
          expect(await session.turn()).toEqual({});
          // The next turn end meets folders and files the process made and removed since this one. Without the wait the
          // 30 turn ends ran before the process's first round on a Windows runner (0 rounds, #1413).
          await loop.after(1);
        }
      } finally {
        rounds = await loop.stop();
      }
      expect(rounds).toBeGreaterThan(30);
      expect(gapRows("churn-session")).toEqual([]);
      expect(gapPlaces("churn-session")).toEqual([]);
    });

    it("records no second copy of a folder whose files it saw, after the daemon restarts and the session resumes", { timeout: 180_000 }, async ({ skip }) => {
      const root = await temporaryDirectory({ started: false });
      const repository = await startedRepository(root);
      const locked = join(repository, "src", "locked");
      await mkdir(locked);
      await writeFile(join(locked, "a.py"), "a = 1\n");
      const session = claudeSession(repository, "restart-session");
      await session.start();
      await session.walked();
      if (!await deny(locked)) skip("this process reads a folder its user is denied: root, or a Windows token holding the backup privilege");
      for (let turn = 0; turn < 2; turn += 1) await session.turn();
      const recorded = gapRows("restart-session");
      // The parent lists the folder and the folder refuses its own listing.
      expect(recorded).toEqual([{ path: "src/locked", reason: await deniedReason(repository, "src/locked") }]);

      await closeNativeTestDaemons();
      await startNativeTestDaemon(repository);
      await session.start("resume");
      await session.walked();
      for (let turn = 0; turn < 3; turn += 1) await session.turn();
      expect(gapPlaces("restart-session")).toEqual(recorded);
    });
  });
});

describe("Claude Code one-shot hook", () => {
  it("persists the documented hook lifecycle into the SQLite session store across separate hook processes", async () => {
    const root = await temporaryDirectory();
    const options = hookOptions(root);
    const common = { session_id: "claude-session", cwd: root, transcript_path: "/tmp/transcript.jsonl", permission_mode: "default" };

    const note = sessionStartNote(await dashboardOrigin(root), "claude-code", "claude-session", await presentedSessionNoteRules({ host: "claude-code", sessionId: "claude-session", cwd: root }));
    expect(await runClaudeHook({ ...common, hook_event_name: "SessionStart", source: "startup" }, options)).toEqual({
      hookSpecificOutput: { hookEventName: "SessionStart", additionalContext: note },
    });
    expect(await runClaudeHook({ ...common, hook_event_name: "UserPromptSubmit", prompt_id: "p1", prompt: "Refactor auth" }, options)).toEqual({});
    expect(await runClaudeHook({
      ...common,
      hook_event_name: "PreToolUse",
      tool_name: "Read",
      tool_use_id: "tool-1",
      tool_input: { file_path: "src/auth.ts" },
    }, options)).toEqual({});
    expect(await runClaudeHook({
      ...common,
      hook_event_name: "Stop",
      prompt_id: "p1",
      stop_hook_active: false,
      last_assistant_message: "Done.",
      background_tasks: [],
    }, options)).toEqual({});

    expect(eventRows(root, ["session-start", "user-prompt", "call", "turn-end"])).toEqual([
      ["claude-session:SessionStart", "session-start"],
      ["claude-session:prompt:p1", "user-prompt"],
      ["claude-session:tool-call:tool-1", "call"],
      ["claude-session:turn:p1", "turn-end"],
    ]);
    // The session left no command running, so its Stop ends none.
    expect(eventRows(root, ["background-ended"])).toEqual([]);
  });

  it("records each Stop of a turn other Stop hooks keep going as a turn end of its own, and one Stop delivered twice once", async () => {
    const root = await temporaryDirectory();
    const options = hookOptions(root);
    const common = { session_id: "claude-session", cwd: root, hook_event_name: "Stop", prompt_id: "p1" };
    await runClaudeHook({ session_id: "claude-session", cwd: root, hook_event_name: "SessionStart", source: "startup" }, options);
    await runClaudeHook({ ...common, stop_hook_active: false, last_assistant_message: "Done." }, options);
    await runClaudeHook({ ...common, stop_hook_active: true, last_assistant_message: "Fixed the test." }, options);
    await runClaudeHook({ ...common, stop_hook_active: true, last_assistant_message: "Goal met." }, options);
    await runClaudeHook({ ...common, stop_hook_active: true, last_assistant_message: "Goal met." }, options);

    const turnEnds = eventRows(root, ["turn-end"]).map(([eventId]) => eventId);
    expect(turnEnds).toEqual([
      "claude-session:turn:p1",
      expect.stringMatching(/^claude-session:turn:p1:continued:/),
      expect.stringMatching(/^claude-session:turn:p1:continued:/),
    ]);
    expect(new Set(turnEnds).size).toBe(3);
  });

  it("records each batch of a reply, a blank line and the empty last batch of a reply that ends on a newline included", async () => {
    const root = await temporaryDirectory();
    const options = hookOptions(root);
    const common = { session_id: "claude-session", cwd: root };
    await runClaudeHook({ ...common, hook_event_name: "SessionStart", source: "startup" }, options);

    // Interactive Claude Code sends whole lines per batch, so a batch can be a blank line, and the last batch's delta
    // is empty when the reply ends on a newline: `final` marks the end, not the text.
    const reply = { ...common, hook_event_name: "MessageDisplay", turn_id: "turn-1", message_id: "m1" };
    for (const [index, delta, final] of [[0, "Here is the plan:\n", false], [1, "\n", false], [2, "", true]] as const) {
      expect(await runClaudeHook({ ...reply, index, delta, final }, options)).toEqual({});
    }

    const batches = sessionDatabaseQuery<{ eventId: string; payload: string }>(
      root,
      "SELECT event_id AS eventId, payload_json AS payload FROM events WHERE kind = 'assistant-delta' ORDER BY sequence",
    );
    expect(batches.map(({ eventId, payload }) => [eventId, JSON.parse(payload) as unknown])).toEqual([
      ["claude-session:message:m1:0", expect.objectContaining({ delta: "Here is the plan:\n", final: false })],
      ["claude-session:message:m1:1", expect.objectContaining({ delta: "\n", final: false })],
      ["claude-session:message:m1:2", expect.objectContaining({ delta: "", final: true })],
    ]);
  });

  it("ignores hook events the adapter does not model without touching storage", async () => {
    const root = await temporaryDirectory();
    const output = await runClaudeHook(
      { session_id: "claude-session", cwd: root, hook_event_name: "Notification", message: "hi" },
      hookOptions(root),
    );
    expect(output).toEqual({});
    expect(sessionDatabaseQuery(root, "SELECT session_id FROM sessions")).toEqual([]);
  });

  it("records the session at CLAUDE_PROJECT_DIR when the hook cwd has moved below it", async () => {
    const root = await temporaryDirectory();
    const nested = join(root, "nested");
    await mkdir(nested);
    process.env.CLAUDE_PROJECT_DIR = root;
    try {
      await runClaudeHook({ session_id: "claude-session", cwd: nested, hook_event_name: "SessionStart", source: "startup" }, hookOptions(root));
    } finally {
      delete process.env.CLAUDE_PROJECT_DIR;
    }
    expect(sessionDatabaseQuery(root, "SELECT cwd FROM sessions")).toEqual([{ cwd: root }]);
  });

  it("does not start or record hook activity where Rerail is not started", async () => {
    const root = await temporaryDirectory({ started: false });
    const start = { session_id: "claude-session", cwd: root, hook_event_name: "SessionStart" as const, source: "startup" };

    expect(await runClaudeHook(start, hookOptions(root))).toEqual({});
    await expect(readFile(join(root, "rerail.sqlite"))).rejects.toMatchObject({ code: "ENOENT" });

    startTestRepository(root, hookOptions(root).databasePath);
    stopTestRepository(root, hookOptions(root).databasePath);
    expect(await runClaudeHook(start, hookOptions(root))).toEqual({});
    expect(sessionDatabaseQuery(root, "SELECT session_id FROM sessions")).toEqual([]);
  });

  it("says once, at a session's start, that Rerail is off in a Git repository nobody ever started it in, writing nothing", async () => {
    const root = await temporaryDirectory({ started: false });
    const { databasePath } = hookOptions(root);
    const repository = gitRepository(join(root, "acme-api"));
    const nested = join(repository, "src");
    await mkdir(nested);
    const common = { session_id: "claude-session", cwd: nested };
    const start = { ...common, hook_event_name: "SessionStart" as const, source: "startup" };

    expect(await runClaudeHook(start, hookOptions(root))).toEqual({ systemMessage: "Rerail ○ off in this repo · /rerail-start turns it on · /rerail-stop hides this note" });
    await expect(readFile(databasePath!)).rejects.toMatchObject({ code: "ENOENT" });
    // Only the start says it: every later hook of the session stays silent.
    expect(await runClaudeHook({ ...common, hook_event_name: "UserPromptSubmit", prompt_id: "p1", prompt: "Refactor auth" }, hookOptions(root))).toEqual({});
    // A resumed or compacted session starts again without saying it again; a cleared one, or one with no source, says it.
    expect(await runClaudeHook({ ...start, source: "compact" }, hookOptions(root))).toEqual({});
    expect(await runClaudeHook({ ...start, source: "resume" }, hookOptions(root))).toEqual({});
    expect(await runClaudeHook({ ...start, source: "clear" }, hookOptions(root))).toEqual({ systemMessage: "Rerail ○ off in this repo · /rerail-start turns it on · /rerail-stop hides this note" });
    expect(await runClaudeHook({ ...common, hook_event_name: "SessionStart" }, hookOptions(root))).toEqual({ systemMessage: "Rerail ○ off in this repo · /rerail-start turns it on · /rerail-stop hides this note" });

    // A repository the person stopped stays silent at its start too.
    startTestRepository(repository, databasePath);
    stopTestRepository(repository, databasePath);
    expect(await runClaudeHook(start, hookOptions(root))).toEqual({});
    expect(sessionDatabaseQuery(root, "SELECT session_id FROM sessions")).toEqual([]);
  });

  it("answers {} on stdout and exits cleanly when stdin is malformed or the runtime fails", async () => {
    const root = await temporaryDirectory();
    // The runtime failure below reads the default database, so the repository is started there too.
    startTestRepository(root);
    const serve = (stdin: string, options: HookOptions) => serveText(input => runClaudeHook(input, options), stdin);

    const malformed = await serve("{not json", hookOptions(root));
    expect(JSON.parse(malformed.stdout)).toEqual({});
    expect(malformed.stderr).toMatch(/^rerail hook: /);

    const runtimeFailure = await serve(
      JSON.stringify({ hook_event_name: "SessionStart", session_id: "s", cwd: root, source: "startup" }),
      { storageRoot: join(root, "sessions"), kernelSocketPath: join(root, "missing-engine.sock") },
    );
    expect(JSON.parse(runtimeFailure.stdout)).toEqual({});
    expect(runtimeFailure.stderr).toMatch(/^rerail hook: /);
  });

  it("links the session note and a steer's why? to the checkout's dashboard when the daemon is on loopback", async () => {
    const root = await temporaryDirectory();
    const home = join(root, "home");
    await mkdir(home);
    await writeFile(join(home, "daemon.json"), JSON.stringify({ pid: process.pid, host: "127.0.0.1", port: 4791, url: "http://127.0.0.1:4791/",
      version: "test", databasePath: join(home, "rerail.sqlite"), kernelSocketPath: testEngineEndpoint(home), ui: "bundled", startedAt: 1, packageRoot: home }));
    vi.stubEnv("RERAIL_HOME", home);
    try {
      const common = { session_id: "claude-session", cwd: root };
      const start = await handleClaudeEvent({ ...common, hook_event_name: "SessionStart", source: "startup" }, scriptedLoop({}), join(root, "sessions"));
      expect(JSON.stringify(start)).toContain("http://127.0.0.1:4791/?sessionId=claude-session&host=claude-code#sessions");

      const steer = scriptedLoop({ result: [delivery("steer", editSteer("acme:no-print", "Remove print."), ["acme:no-print"])] });
      const output = await handleClaudeEvent({
        ...common, hook_event_name: "PostToolUse", tool_name: "Write", tool_use_id: "tool-1", tool_input: {}, tool_response: "ok",
      }, steer, join(root, "sessions"), { TERM_PROGRAM: "iTerm.app", COLORTERM: "truecolor" });
      expect(output).toMatchObject({
        // Claude Code draws ANSI colour, so Rerail is its coloured mark, each letter its own colour.
        systemMessage: expect.stringMatching(/^◆ \u001b\[38;2;165;173;251mR\u001b\[39m .* · acme:no-print {2}steered {2}· {2}\u001b\]8;;http:\/\/127\.0\.0\.1:4791\/#rule\/acme%3Ano-print\u0007\u001b\[4mwhy\?\u001b\[24m\u001b\]8;;\u0007$/u),
        hookSpecificOutput: {
          hookEventName: "PostToolUse",
          additionalContext: editSteer("acme:no-print", "Remove print."),
        },
      });
    } finally {
      vi.unstubAllEnvs();
    }
  });

  it("builds the session note and a steer's why? from the daemon's answer, asking it nothing more, and reads an older daemon after it", async () => {
    const root = await temporaryDirectory();
    const daemon = await countingDaemon(join(root, "home"));
    vi.stubEnv("RERAIL_HOME", join(root, "home"));
    try {
      const common = { session_id: "claude-session", cwd: root };
      const dashboard = "http://127.0.0.1:4791/?repository=clone%3Aapp&checkout=%2Fwork%2Fapp";
      const sessionNote = { setUp: true as const, ruleCount: 26 };
      const start = await handleClaudeEvent({ ...common, hook_event_name: "SessionStart", source: "startup" }, answering(scriptedLoop({}), { dashboard, sessionNote }), join(root, "sessions"));
      expect(start).toEqual({ hookSpecificOutput: { hookEventName: "SessionStart", additionalContext: sessionStartNote(dashboard, "claude-code", "claude-session", sessionNote) } });

      const steer = [delivery("steer", editSteer("acme:no-print", "Remove print."), ["acme:no-print"])];
      const result = { ...common, hook_event_name: "PostToolUse", tool_name: "Write", tool_input: {}, tool_response: "ok" };
      const linked = await handleClaudeEvent({ ...result, tool_use_id: "tool-1" }, answering(scriptedLoop({ result: steer }), { dashboard }), join(root, "sessions"));
      expect(JSON.stringify(linked)).toContain(`${dashboard}#rule/acme%3Ano-print`);
      expect(daemon.requests).toEqual([]);

      // A daemon older than these facts answers without them: the hook reads the dashboard from it, as before.
      const older = await handleClaudeEvent({ ...result, tool_use_id: "tool-2" }, scriptedLoop({ result: steer }), join(root, "sessions"));
      expect(JSON.stringify(older)).toContain(`${daemon.origin}#rule/acme%3Ano-print`);
      expect(daemon.requests).toContain("/api/repository");
    } finally {
      vi.unstubAllEnvs();
      await daemon.close();
    }
  });

  it("links a steer it holds with the answer that found it, so the next tool call's hook asks the daemon nothing after its answer", async () => {
    const root = await temporaryDirectory();
    const daemon = await countingDaemon(join(root, "home"));
    vi.stubEnv("RERAIL_HOME", join(root, "home"));
    try {
      const common = { session_id: "claude-session", cwd: root };
      const dashboard = `${daemon.origin}?repository=clone%3Aapp&checkout=%2Fwork%2Fapp`;
      const steer = [delivery("steer", editSteer("acme:no-print", "Remove print."), ["acme:no-print"])];
      const storageRoot = join(root, "sessions");
      await handleClaudeEvent({ ...common, hook_event_name: "Stop", prompt_id: "p1", stop_hook_active: true }, answering(scriptedLoop({ "turn-end": steer }), { dashboard }), storageRoot);
      await handleClaudeEvent({ ...common, hook_event_name: "UserPromptSubmit", prompt_id: "p2", prompt: "next" }, answering(scriptedLoop({ "user-prompt": steer }), { dashboard }), storageRoot);

      // The tool call's answer links nothing of its own, so it carries no dashboard.
      const call = await handleClaudeEvent({ ...common, hook_event_name: "PreToolUse", tool_name: "Read", tool_use_id: "tool-1", tool_input: {} }, scriptedLoop({}), storageRoot);
      // Either steer held unlinked would have the hook read the dashboard from the daemon.
      expect(JSON.stringify(call)).toContain(`${dashboard}#rule/acme%3Ano-print`);
      expect(daemon.requests).toEqual([]);
    } finally {
      vi.unstubAllEnvs();
      await daemon.close();
    }
  });

  it("links a held steer again from the daemon that answers when the daemon restarted at another origin", async () => {
    const root = await temporaryDirectory();
    const home = join(root, "home");
    const before = await countingDaemon(home);
    vi.stubEnv("RERAIL_HOME", home);
    let after: CountingDaemon | undefined;
    try {
      const common = { session_id: "claude-session", cwd: root };
      const steer = [delivery("steer", editSteer("acme:no-print", "Remove print."), ["acme:no-print"])];
      const storageRoot = join(root, "sessions");
      await handleClaudeEvent({ ...common, hook_event_name: "Stop", prompt_id: "p1", stop_hook_active: true }, answering(scriptedLoop({ "turn-end": steer }), { dashboard: before.origin }), storageRoot);
      // The daemon restarts on another port: its state file names the new origin, and the old one listens no more.
      after = await countingDaemon(home);
      await before.close();
      const call = await handleClaudeEvent({ ...common, hook_event_name: "PreToolUse", tool_name: "Read", tool_use_id: "tool-1", tool_input: {} }, scriptedLoop({}), storageRoot);
      expect(JSON.stringify(call)).toContain(`${after.origin}#rule/acme%3Ano-print`);
      expect(JSON.stringify(call)).not.toContain(before.origin);
    } finally {
      vi.unstubAllEnvs();
      await before.close();
      await after?.close();
    }
  });

  it("gives a turn-end steer to the coding agent at Stop, with the person's line and its count, and nothing at the next prompt", async () => {
    const root = await temporaryDirectory();
    const common = { session_id: "claude-session", cwd: root };
    const { receipts, serve } = receiptServer(join(root, "sessions"));
    const turnEnd = [delivery("steer", editSteer("a", "Fix a."), ["a"]), delivery("steer", editSteer("b", "Fix b."), ["b"])];

    // Without a daemon the rules stay unlinked, so each line is the header alone; without colour the mark is plain.
    expect(await serve({ ...common, hook_event_name: "Stop", prompt_id: "p1", stop_hook_active: false }, scriptedLoop({ "turn-end": turnEnd }))).toEqual({
      systemMessage: "\n◆ R E R A I L · a  steered\n◆ R E R A I L · b  steered",
      hookSpecificOutput: { hookEventName: "Stop", additionalContext: [editSteer("a", "Fix a."), editSteer("b", "Fix b.")].join("\n\n") },
    });
    expect(receipts).toEqual([["a", "b"]]);

    // Delivered at Stop, nothing of them is left for the person's next prompt or its first tool call.
    expect(await serve({ ...common, hook_event_name: "UserPromptSubmit", prompt_id: "p2", prompt: "next" }, scriptedLoop({}))).toEqual({});
    expect(await serve({ ...common, hook_event_name: "PreToolUse", tool_name: "Bash", tool_use_id: "tool-2", tool_input: { command: "git log" } }, scriptedLoop({}))).toEqual({});
    expect(receipts).toEqual([["a", "b"]]);
  });

  it("keeps a turn going once: a continued Stop holds its steer, which goes out late with its line and count at the next tool call", async () => {
    const root = await temporaryDirectory();
    const common = { session_id: "claude-session", cwd: root };
    const { receipts, serve } = receiptServer(join(root, "sessions"));

    expect(await serve({ ...common, hook_event_name: "Stop", prompt_id: "p1", stop_hook_active: true }, scriptedLoop({ "turn-end": [delivery("steer", editSteer("a", "Fix a."), ["a"])] })))
      .toEqual({});
    expect(receipts).toEqual([]);

    expect(await serve({ ...common, hook_event_name: "PreToolUse", tool_name: "Read", tool_use_id: "tool-2", tool_input: {} }, scriptedLoop({}))).toEqual({
      systemMessage: "◆ R E R A I L · a  steered",
      hookSpecificOutput: {
        hookEventName: "PreToolUse",
        additionalContext: editSteer("a", "Fix a.").replace("Rerail found 1 problem in your last edit:", "Rerail finished checking your earlier edits after you moved on:"),
      },
    });
    expect(receipts).toEqual([["a"]]);
  });

  it("carries a subagent's held steer at its own SubagentStop, keeping it working, and never at the session's Stop", async () => {
    const root = await temporaryDirectory();
    const common = { session_id: "claude-session", cwd: root };
    const { receipts, serve } = receiptServer(join(root, "sessions"));
    const forSubagent = { ...delivery("steer", editSteer("a", "Fix a."), ["a"]), agentId: "agent-1" };

    // Found at the session's own call, it is the subagent's: the call that found it does not carry it, nor its Stop.
    expect(await serve({ ...common, hook_event_name: "PreToolUse", tool_name: "Read", tool_use_id: "tool-1", tool_input: {} }, scriptedLoop({ call: [forSubagent] })))
      .toEqual({});
    expect(await serve({ ...common, hook_event_name: "Stop", prompt_id: "p1", stop_hook_active: false, last_assistant_message: "Done." }, scriptedLoop({})))
      .toEqual({});
    // Starting, the subagent has done nothing yet: its steer waits on.
    expect(await serve({ ...common, hook_event_name: "SubagentStart", agent_id: "agent-1", agent_type: "Explore" }, scriptedLoop({}))).toEqual({});
    expect(receipts).toEqual([]);

    const subagentStop = { ...common, hook_event_name: "SubagentStop", agent_id: "agent-1", agent_type: "Explore", last_assistant_message: "Done." };
    expect(await serve({ ...subagentStop, stop_hook_active: false }, scriptedLoop({}))).toEqual({
      systemMessage: "◆ R E R A I L · a  steered",
      hookSpecificOutput: { hookEventName: "SubagentStop", additionalContext: editSteer("a", "Fix a.") },
    });
    expect(receipts).toEqual([["a"]]);
    expect(await serve({ ...common, hook_event_name: "PreToolUse", tool_name: "Read", tool_use_id: "tool-2", tool_input: {} }, scriptedLoop({}))).toEqual({});
  });

  it("keeps a subagent going once, its steer held for its own next call, which the session's own call does not take", async () => {
    const root = await temporaryDirectory();
    const common = { session_id: "claude-session", cwd: root };
    const { receipts, serve } = receiptServer(join(root, "sessions"));
    const forSubagent = { ...delivery("steer", editSteer("a", "Fix a."), ["a"]), agentId: "agent-1" };
    const subagentStop = { ...common, hook_event_name: "SubagentStop", agent_id: "agent-1", agent_type: "Explore", last_assistant_message: "Fixed." };

    expect(await serve({ ...subagentStop, stop_hook_active: true }, scriptedLoop({ "agent-stop": [forSubagent] }))).toEqual({});
    // The session's own agent holds a steer of its own meanwhile.
    expect(await serve({ ...common, hook_event_name: "UserPromptSubmit", prompt_id: "p2", prompt: "next" }, scriptedLoop({ "user-prompt": [delivery("steer", editSteer("b", "Fix b."), ["b"])] })))
      .toEqual({});
    expect(receipts).toEqual([]);

    const call = { ...common, hook_event_name: "PreToolUse", tool_name: "Read", tool_input: {} };
    expect(await serve({ ...call, tool_use_id: "tool-1" }, scriptedLoop({}))).toEqual({
      systemMessage: "◆ R E R A I L · b  steered",
      hookSpecificOutput: { hookEventName: "PreToolUse", additionalContext: editSteer("b", "Fix b.") },
    });
    expect(await serve({ ...call, tool_use_id: "tool-2", agent_id: "agent-1", agent_type: "Explore" }, scriptedLoop({}))).toEqual({
      systemMessage: "◆ R E R A I L · a  steered",
      hookSpecificOutput: {
        hookEventName: "PreToolUse",
        additionalContext: editSteer("a", "Fix a.").replace("Rerail found 1 problem in your last edit:", "Rerail finished checking your earlier edits after you moved on:"),
      },
    });
    expect(receipts).toEqual([["b"], ["a"]]);
  });

  it("keeps a subagent going once past held steers that do not parse, naming the file for its SubagentStop, and gives it its steer at its next call", async () => {
    const root = await temporaryDirectory();
    const common = { session_id: "claude-session", cwd: root };
    const { serve } = receiptServer(join(root, "sessions"));
    const held = join(root, "sessions", "claude-code-pending", `${createHash("sha256").update("claude-session").digest("hex")}.json`);
    await mkdir(join(held, ".."), { recursive: true });
    // A hand edit left the session's held steers no JSON.
    await writeFile(held, `[{"sessionId":"claude-session","requested":"steer","content":#Fix b."}]`);
    const forSubagent = { ...delivery("steer", editSteer("a", "Fix a."), ["a"]), agentId: "agent-1" };
    const subagent = { agent_id: "agent-1", agent_type: "Explore" };

    expect(await serve({ ...common, ...subagent, hook_event_name: "SubagentStop", last_assistant_message: "Fixed.", stop_hook_active: true }, scriptedLoop({ "agent-stop": [forSubagent] })))
      .toEqual({});
    const log = await readFile(join(process.env.RERAIL_HOME!, "hook-failures.jsonl"), "utf8");
    const reason = `Damaged file ${held} (steers held for the coding agent's next turn) is not valid JSON. Rerail removed it; the steers it held are lost`;
    expect(log.split("\n").filter(line => line !== "").map(line => JSON.parse(line) as unknown))
      .toEqual([expect.objectContaining({ host: "claude-code", event: "SubagentStop", reason })]);
    expect(await serve({ ...common, ...subagent, hook_event_name: "PreToolUse", tool_name: "Read", tool_use_id: "tool-1", tool_input: {} }, scriptedLoop({}))).toEqual({
      systemMessage: "◆ R E R A I L · a  steered",
      hookSpecificOutput: {
        hookEventName: "PreToolUse",
        additionalContext: editSteer("a", "Fix a.").replace("Rerail found 1 problem in your last edit:", "Rerail finished checking your earlier edits after you moved on:"),
      },
    });
  });

  it("leaves held steers held and counts nothing at a Stop without prompt_id, as Claude Code before 2.1.196 sends it", async () => {
    const root = await temporaryDirectory();
    const common = { session_id: "claude-session", cwd: root };
    const { receipts, serve } = receiptServer(join(root, "sessions"));
    await serve(
      { ...common, hook_event_name: "MessageDisplay", message_id: "m1", index: "0", delta: "text", final: true },
      scriptedLoop({ "assistant-delta": [delivery("steer", editSteer("a", "Fix a."), ["a"])] }),
    );

    // Claude Code drops Stop context before 2.1.163 and sends no prompt_id before 2.1.196: such a Stop must not
    // spend the held steer on an agent that cannot be told.
    expect(await serve({ ...common, hook_event_name: "Stop", stop_hook_active: false }, scriptedLoop({}))).toEqual({});
    expect(receipts).toEqual([]);

    expect(await serve({ ...common, hook_event_name: "PreToolUse", tool_name: "Read", tool_use_id: "tool-2", tool_input: {} }, scriptedLoop({})))
      .toEqual({ systemMessage: "◆ R E R A I L · a  steered", hookSpecificOutput: { hookEventName: "PreToolUse", additionalContext: editSteer("a", "Fix a.") } });
    expect(receipts).toEqual([["a"]]);
  });

  it("holds a steer found at the person's prompt, line and all, for the next tool call", async () => {
    const root = await temporaryDirectory();
    const storageRoot = join(root, "sessions");
    const common = { session_id: "claude-session", cwd: root };
    const prompted = scriptedLoop({ "user-prompt": [delivery("steer", editSteer("c", "Fix c."), ["c"])] });

    // UserPromptSubmit's context lands inside the person's turn.
    expect(await handleClaudeEvent({ ...common, hook_event_name: "UserPromptSubmit", prompt_id: "p1", prompt: "next" }, prompted, storageRoot, { NO_COLOR: "1" })).toEqual({});
    expect(await handleClaudeEvent({ ...common, hook_event_name: "PreToolUse", tool_name: "Read", tool_use_id: "tool-1", tool_input: {} }, scriptedLoop({}), storageRoot, { NO_COLOR: "1" }))
      .toEqual({ systemMessage: "◆ R E R A I L · c  steered", hookSpecificOutput: { hookEventName: "PreToolUse", additionalContext: editSteer("c", "Fix c.") } });
  });

  it("prints the why link after the word when the terminal cannot draw links", () => {
    const linked = delivery("steer", editSteer("a", "Fix a."), ["a"], steeredRules(["a"], "http://127.0.0.1:4791/"));
    expect(claudeHookOutput("PostToolUse", [linked], { links: "plain" })).toMatchObject({
      systemMessage: "◆ Rerail · a  steered  ·  why? → http://127.0.0.1:4791/#rule/a",
    });
  });

  it("gives the agent a conflict note as context and the person its line, beside a rule's, with the card linked as open", () => {
    const note = conflictNote({ file: "src/model.ts", peer: "PR #398", author: "Sam", summary: "Share compiled matchers", pullRequest: true });
    const conflict = { id: "conflict:overlap:abc:12345678", text: "your edit overlaps PR #398 (Sam): model.ts", url: "http://127.0.0.1:4791/#merge?conflict=conflict:overlap:abc:12345678" };
    const rule = delivery("steer", editSteer("a", "Fix a."), ["a"], steeredRules(["a"], "http://127.0.0.1:4791/"));
    const output = claudeHookOutput("PostToolUse", [rule, { ...delivery("steer", note), conflict }], { links: "plain", mark: "RERAIL" });
    expect(output).toEqual({
      systemMessage: "\n◆ RERAIL · a  steered  ·  why? → http://127.0.0.1:4791/#rule/a"
        + "\n◆ RERAIL · your edit overlaps PR #398 (Sam): model.ts  ·  open → http://127.0.0.1:4791/#merge?conflict=conflict:overlap:abc:12345678",
      hookSpecificOutput: { hookEventName: "PostToolUse", additionalContext: `${editSteer("a", "Fix a.")}\n\n${note}` },
    });
  });

  it("routes steer and block deliveries through additionalContext or the pending file, never the person's prompt", async () => {
    const root = await temporaryDirectory();
    const storageRoot = join(root, "sessions");
    const common = { session_id: "claude-session", cwd: root };
    const ContextOutput = z.object({
      hookSpecificOutput: z.object({ hookEventName: z.string(), additionalContext: z.string() }),
    });

    const startLoop = scriptedLoop({ "session-start": [delivery("steer", "Read the conventions."), delivery("log", "hidden")] });
    expect(await handleClaudeEvent({ ...common, hook_event_name: "SessionStart", source: "startup" }, startLoop, storageRoot)).toEqual({
      hookSpecificOutput: {
        hookEventName: "SessionStart",
        additionalContext: `${sessionStartNote(await dashboardOrigin(root), "claude-code", "claude-session", await presentedSessionNoteRules({ host: "claude-code", sessionId: "claude-session", cwd: root }))}\n\nRead the conventions.`,
      },
    });

    const toolLoop = scriptedLoop({
      call: [delivery("steer", "Careful with auth."), delivery("block", "Do not edit generated files."), delivery("log", "Recorded only.")],
    });
    const toolOutput = ContextOutput.parse(await handleClaudeEvent({
      ...common,
      hook_event_name: "PreToolUse",
      tool_name: "Edit",
      tool_use_id: "tool-1",
      tool_input: {},
    }, toolLoop, storageRoot));
    expect(toolOutput.hookSpecificOutput).toEqual({
      hookEventName: "PreToolUse",
      additionalContext: "Careful with auth.\n\nDo not edit generated files.",
    });

    const displayLoop = scriptedLoop({ "assistant-delta": [delivery("steer", "Deferred steer."), delivery("block", "Deferred block.")] });
    expect(await handleClaudeEvent({
      ...common,
      hook_event_name: "MessageDisplay",
      message_id: "m1",
      index: "0",
      delta: "text",
      final: true,
    }, displayLoop, storageRoot)).toEqual({});

    // A turn that ends with steers still held hands them to the agent at Stop, which continues the turn.
    expect(await handleClaudeEvent({ ...common, hook_event_name: "Stop", prompt_id: "p1" }, scriptedLoop({}), storageRoot)).toEqual({
      hookSpecificOutput: { hookEventName: "Stop", additionalContext: "Deferred steer.\n\nDeferred block." },
    });

    expect(await handleClaudeEvent({ ...common, hook_event_name: "UserPromptSubmit", prompt_id: "p2", prompt: "next" }, scriptedLoop({}), storageRoot)).toEqual({});
    expect(await handleClaudeEvent({
      ...common, hook_event_name: "PostToolUse", tool_name: "Read", tool_use_id: "tool-2", tool_input: {}, tool_response: "ok",
    }, scriptedLoop({}), storageRoot)).toEqual({});

    expect(await handleClaudeEvent({ ...common, hook_event_name: "Stop", prompt_id: "p2" }, scriptedLoop({}), storageRoot)).toEqual({});
    expect(claudeHookOutput("SessionEnd", [delivery("steer", "ignored")])).toEqual({});
  });

  it("discards pending context when Claude reports that the session has ended", async () => {
    const root = await temporaryDirectory();
    const storageRoot = join(root, "sessions");
    const common = { session_id: "claude-session", cwd: root };

    expect(await handleClaudeEvent(
      { ...common, hook_event_name: "UserPromptSubmit", prompt_id: "p1", prompt: "next" },
      scriptedLoop({ "user-prompt": [delivery("steer", "Do not reuse this.")] }),
      storageRoot,
    )).toEqual({});
    expect(await handleClaudeEvent(
      { ...common, hook_event_name: "SessionEnd", reason: "clear" },
      scriptedLoop({}),
      storageRoot,
    )).toEqual({});
    expect(await handleClaudeEvent(
      { ...common, hook_event_name: "PreToolUse", tool_name: "Read", tool_use_id: "tool-1", tool_input: {} },
      scriptedLoop({}),
      storageRoot,
    )).toEqual({});
  });

  // Every Stop that listed no shell task sent `background-ended`, one event row per turn, in sessions that never left a
  // command running.
  it("ends background commands at a Stop only in a session that started one, once each", async () => {
    const root = await temporaryDirectory();
    const storageRoot = join(root, "sessions");
    const common = { session_id: "claude-session", cwd: root };
    const kinds = async (input: HookInput): Promise<string[]> => {
      const loop = scriptedLoop({});
      await handleClaudeEvent({ ...common, ...input }, loop, storageRoot);
      return loop.events.map(event => event.kind);
    };
    const stop = (prompt: string, tasks: unknown[]) => kinds({ hook_event_name: "Stop", prompt_id: prompt, last_assistant_message: "Done.", background_tasks: tasks });
    const call = (id: string, background: boolean) => kinds({
      hook_event_name: "PreToolUse", tool_name: "Bash", tool_use_id: id, tool_input: { command: "npm run dev", run_in_background: background },
    });

    expect(await call("t1", false)).toEqual(["call"]);
    expect(await stop("p1", [])).toEqual(["turn-end"]);
    expect(await call("t2", true)).toEqual(["call"]);
    expect(await stop("p2", [{ id: "b", type: "shell", status: "running" }])).toEqual(["turn-end"]);
    expect(await stop("p3", [{ id: "a", type: "subagent", status: "running" }])).toEqual(["background-ended", "turn-end"]);
    expect(await stop("p4", [])).toEqual(["turn-end"]);
    // A session that ends forgets its command: one resumed under the same id starts none.
    expect(await call("t3", true)).toEqual(["call"]);
    expect(await kinds({ hook_event_name: "SessionEnd", reason: "exit" })).toEqual(["session-end"]);
    expect(await stop("p5", [])).toEqual(["turn-end"]);
  });

  // The marker was written before the call was sent, so a marker that could not be written dropped the call.
  it("sends a call that asks for the background when the session's marker cannot be written", async () => {
    const root = await temporaryDirectory();
    const storageRoot = join(root, "sessions");
    const background = (id: string): HookInput => ({
      session_id: "claude-session", cwd: root, hook_event_name: "PreToolUse", tool_name: "Bash", tool_use_id: id,
      tool_input: { command: "npm run dev", run_in_background: true },
    });
    await handleClaudeEvent(background("t1"), scriptedLoop({}), storageRoot);
    const marker = (await readdir(storageRoot, { recursive: true })).find(path => path.endsWith(".background"));
    if (marker === undefined) throw new Error("expected the session's background marker");
    // A folder where the marker goes: writing it fails.
    await rm(join(storageRoot, marker));
    await mkdir(join(storageRoot, marker));
    const loop = scriptedLoop({});
    await handleClaudeEvent(background("t2"), loop, storageRoot);
    expect(loop.events.map(event => event.kind)).toEqual(["call"]);
  });
});

describe("a Claude Code hook while the daemon is not reading", () => {
  it("leaves its event and answers as with nothing to deliver, keeping the steers held for the session for the next hook the daemon answers", async () => {
    const root = await temporaryDirectory();
    const storageRoot = join(root, "sessions");
    const common = { session_id: "claude-session", cwd: root };
    const stopLoop = scriptedLoop({ "turn-end": [delivery("steer", "Deferred steer.")] });
    expect(await handleClaudeEvent({ ...common, hook_event_name: "Stop", prompt_id: "p1", stop_hook_active: true }, stopLoop, storageRoot)).toEqual({});
    const left = { ...scriptedLoop({}), untaken: true as const };
    // Without its own branch, the hook would route the held steer into its answer and empty the session's file.
    const call = { ...common, hook_event_name: "PreToolUse", tool_name: "Read", tool_input: {} };
    expect(await handleClaudeEvent({ ...call, tool_use_id: "tool-1" }, left, storageRoot)).toEqual({});
    expect(left.events.map(event => event.kind)).toEqual(["call"]);
    expect(await handleClaudeEvent({ ...call, tool_use_id: "tool-2" }, scriptedLoop({}), storageRoot, { NO_COLOR: "1" }))
      .toEqual({ hookSpecificOutput: { hookEventName: "PreToolUse", additionalContext: expect.stringContaining("Deferred steer.") } });
  });

  it("removes the steers held for the session at its end, as one the daemon answers does, since no later hook of it reads them", async () => {
    const root = await temporaryDirectory();
    const storageRoot = join(root, "sessions");
    const common = { session_id: "claude-session", cwd: root };
    const stopLoop = scriptedLoop({ "turn-end": [delivery("steer", "Deferred steer.")] });
    expect(await handleClaudeEvent({ ...common, hook_event_name: "Stop", prompt_id: "p1", stop_hook_active: true }, stopLoop, storageRoot)).toEqual({});
    const left = { ...scriptedLoop({}), untaken: true as const };
    expect(await handleClaudeEvent({ ...common, hook_event_name: "SessionEnd", reason: "exit" }, left, storageRoot)).toEqual({});
    expect(left.events).not.toEqual([]);
    // A session resumed under the same id: before, its first answer carried the steer held for the session that ended.
    const call = { ...common, hook_event_name: "PreToolUse", tool_name: "Read", tool_use_id: "tool-1", tool_input: {} };
    expect(await handleClaudeEvent(call, scriptedLoop({}), storageRoot, { NO_COLOR: "1" })).toEqual({});
  });
});

// The hook stopped waiting 500 ms after it began to send a session's end, whether or not the request was out, and its
// process ended at once: a request still connecting was lost, and a failure that came later was recorded nowhere. Real
// time throughout: the wait under test is the hook's own against a real socket, which fake timers would not drive.
describe.skipIf(process.platform === "win32")("a Claude Code session's end handed to the daemon", () => {
  /**
   * An engine socket at `root` that answers each event `answer`, a failure of the daemon's unless given, `answerMs` after
   * its request is read, and the requests read.
   */
  async function slowEngine(root: string, answerMs: number, answer = { status: 500, text: "the daemon broke" }) {
    const socketPath = join(root, "engine.sock");
    const read: string[] = [];
    const server = createHttpServer((request, response) => {
      request.resume();
      request.on("end", () => {
        read.push(request.url ?? "");
        void delay(answerMs).then(() => response.writeHead(answer.status).end(answer.text));
      });
    });
    server.listen(socketPath);
    await once(server, "listening");
    const close = async (): Promise<void> => {
      server.closeAllConnections();
      server.close();
      await once(server, "close");
    };
    return { read, close, options: { ...daemonHookOptions(root, { keepDatabase: true }), kernelSocketPath: socketPath } };
  }

  const failures = async (): Promise<{ event: string; reason: string }[]> => {
    const log = await readFile(join(process.env.RERAIL_HOME!, "hook-failures.jsonl"), "utf8").catch(() => "");
    return log.split("\n").filter(line => line !== "").map(line => JSON.parse(line) as { event: string; reason: string });
  };

  afterEach(() => {
    links.beforeSendMs = 0;
  });

  it("records in the hook failure log a daemon's failure that comes after the hook stopped waiting", async () => {
    const root = await temporaryDirectory();
    const engine = await slowEngine(root, 600);
    try {
      expect(await runClaudeHook({ session_id: "ending", cwd: root, hook_event_name: "SessionEnd", reason: "exit" }, engine.options)).toEqual({});
      await vi.waitFor(async () => expect(await failures()).toContainEqual(
        expect.objectContaining({ event: "SessionEnd", reason: expect.stringContaining("the daemon broke") }),
      ), { timeout: 5_000, interval: 20 });
    } finally {
      await engine.close();
    }
  });

  // A late answer that does not parse throws the parser's error, whose message quotes the answer's text: the log names
  // the error's kind in fixed words, as for a hook that waited for its answer (`runHostHook`).
  it("records a late answer that does not parse by the parser's kind, never the answer's text", async () => {
    const root = await temporaryDirectory();
    const mark = ["Lx2Wp3", "Hs8Qm7"].join("");
    const engine = await slowEngine(root, 600, { status: 200, text: `#${mark}` });
    try {
      expect(await runClaudeHook({ session_id: "ending", cwd: root, hook_event_name: "SessionEnd", reason: "exit" }, engine.options)).toEqual({});
      await vi.waitFor(async () => expect((await failures()).map(({ event }) => event)).toContain("SessionEnd"), { timeout: 5_000, interval: 20 });
      expect((await failures()).filter(({ event }) => event === "SessionEnd").map(({ reason }) => reason)).toEqual([
        "SyntaxError: Rerail could not parse a text it read (the parser's message is omitted because it quotes that text)",
      ]);
    } finally {
      await engine.close();
    }
  });

  it("stops waiting for a session's end only once its request is written to the daemon", async () => {
    const root = await temporaryDirectory();
    const engine = await slowEngine(root, 2_000);
    // The request goes out after the hook's whole wait for the answer.
    links.beforeSendMs = 700;
    try {
      expect(await runClaudeHook({ session_id: "ending", cwd: root, hook_event_name: "SessionEnd", reason: "exit" }, engine.options)).toEqual({});
      expect(engine.read).toEqual(["/events"]);
    } finally {
      await engine.close();
    }
  });
});
