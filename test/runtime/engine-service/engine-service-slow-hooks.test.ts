import { once } from "node:events";
import { mkdtemp } from "node:fs/promises";
import { subscribe, unsubscribe } from "node:diagnostics_channel";
import { connect, Socket } from "node:net";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { describe, expect, it, onTestFinished, vi } from "vitest";
import { ingestEngineEvent, startEngineService } from "../../../src/runtime/engine-service.js";
import { testEngineEndpoint } from "../../support/platform/engine-endpoint.js";
import { testEmbedder } from "../../support/hook-events.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { startTestRepository } from "../../support/started-repository.js";

const SESSION = "slow-hooks";
/** The limit past which these services write a line for an answered hook event: the daemon's is 10 s. */
const SLOW_MS = 1_000;

/**
 * An engine service in a folder of its own that writes its timing lines to `lines`, with a Claude Code session started
 * whose turn's edit checks end only once the test calls `release`.
 */
async function heldStopService() {
  const root = await mkdtemp(join(tmpdir(), "rerail-slow-hooks-"));
  onTestFinished(async () => {
    await removeFolder(root);
  });
  const socketPath = testEngineEndpoint(root);
  const databasePath = join(root, "rerail.sqlite");
  startTestRepository(root, databasePath);
  const lines: string[] = [];
  const opened = Promise.withResolvers<void>();
  const settling = Promise.withResolvers<void>();
  const checks = Promise.withResolvers<void>();
  const service = await startEngineService({
    socketPath,
    storageRoot: join(root, "state"),
    databasePath,
    embedder: testEmbedder,
    timingLog: line => lines.push(line),
    slowHookEventMs: SLOW_MS,
    createAuditor: () => ({
      openWorkspace: async () => {
        opened.resolve();
      },
      acceptsPath: (path: string) => !path.startsWith("state/"),
      auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue" as const, violations: [], failures: [] }),
      settleGeneratedEdits: async () => {
        settling.resolve();
        await checks.promise;
      },
      close: async () => undefined,
    }),
  });
  onTestFinished(async () => {
    checks.resolve();
    await service.close();
  });
  await service.ingest({ kind: "session-start", eventId: "start", session: { host: "claude-code", sessionId: SESSION, cwd: root } });
  await opened.promise;
  await new Promise<void>(done => setImmediate(done));
  const engine = { socketPath };
  return {
    root, engine,
    /** The hook-event lines among the timing lines: the runtime's own (an evaluator opening) go to the same log. */
    get lines() {
      return lines.filter(line => line.startsWith("rerail: hook event "));
    },
    settling: settling.promise, release: () => checks.resolve(),
    stop: () => ingestEngineEvent(engine, { kind: "turn-end", eventId: "stop", sessionId: SESSION, text: "" }),
    prompt: (eventId: string) => ingestEngineEvent(engine, { kind: "user-prompt", eventId, sessionId: SESSION, text: "next" }),
  };
}

/** The server's side of the next connection the engine takes in. */
function nextServerSocket(): Promise<Socket> {
  const taken = Promise.withResolvers<Socket>();
  const take = (message: unknown): void => {
    const socket: unknown = typeof message === "object" && message !== null ? Reflect.get(message, "socket") : undefined;
    if (!(socket instanceof Socket)) return;
    unsubscribe("net.server.socket", take);
    taken.resolve(socket);
  };
  subscribe("net.server.socket", take);
  onTestFinished(() => {
    unsubscribe("net.server.socket", take);
  });
  return taken.promise;
}

/** Sends the turn's end as a hook does, on a connection the test closes as the hook gives up (`giveUp`). */
async function stopHook(socketPath: string, root: string): Promise<{ giveUp: () => Promise<void> }> {
  const accepted = nextServerSocket();
  const client = connect(socketPath);
  client.on("error", () => undefined);
  onTestFinished(() => {
    client.destroy();
  });
  await once(client, "connect");
  const body = JSON.stringify({ event: { kind: "turn-end", eventId: "stop", sessionId: SESSION, session: { host: "claude-code", sessionId: SESSION, cwd: root }, text: "" } });
  client.write(`POST /events HTTP/1.1\r\nHost: localhost\r\nconnection: close\r\ncontent-type: application/json\r\ncontent-length: ${Buffer.byteLength(body)}\r\n\r\n${body}`);
  const server = await accepted;
  const closed = once(server, "close");
  return {
    giveUp: async () => {
      client.destroy();
      await closed;
    },
  };
}

const wait = (ms: number) => new Promise<void>(done => setTimeout(done, ms));

describe("an engine service's line for a hook event that was slow or whose hook disconnected", () => {
  // A hook that timed out said "Kernel request timed out" and the daemon log said nothing of the event (#1042).
  it("writes one line naming the session, the event and the wait in progress when its hook disconnected", async () => {
    const held = await heldStopService();
    const { giveUp } = await stopHook(held.engine.socketPath, held.root);
    await held.settling;
    await wait(150);
    await giveUp();
    await vi.waitFor(() => expect(held.lines).toHaveLength(1));
    expect(held.lines[0]).toMatch(
      /^rerail: hook event turn-end of session slow-hooks took \d+ ms in the daemon, the hook disconnected before the answer: \d+ ms waiting for edit checks \(in progress\)/u,
    );
    held.release();
    // The stop's end writes no second line, and a quick event none at all.
    await held.prompt("next");
    expect(held.lines).toHaveLength(1);
  });

  it("writes a line for each event slower than its limit, naming what each waited for", async () => {
    const held = await heldStopService();
    const stop = held.stop();
    await held.settling;
    // The prompt waits in the session's queue behind the stop.
    const prompt = held.prompt("next");
    await wait(SLOW_MS + 100);
    held.release();
    await Promise.all([stop, prompt]);
    await vi.waitFor(() => expect(held.lines).toHaveLength(2));
    expect(held.lines).toEqual(expect.arrayContaining([
      expect.stringMatching(/^rerail: hook event turn-end of session slow-hooks took \d+ ms in the daemon, answered: \d+ ms waiting for edit checks[,;\n]/u),
      expect.stringMatching(/^rerail: hook event user-prompt of session slow-hooks took \d+ ms in the daemon, answered: \d+ ms queued behind the session's earlier events[,;\n]/u),
    ]));
  });

  it("writes none for a quick event", async () => {
    const held = await heldStopService();
    held.release();
    await held.stop();
    await held.prompt("next");
    expect(held.lines).toEqual([]);
  });
});

describe("an engine service's hook runtimes", () => {
  // A hook names its configuration, and the runtime made for it dropped the service's timing log: hook sessions wrote
  // none of the runtime's timing lines.
  it("write their timing lines to the service's timing log when the hook names its configuration", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-slow-hooks-"));
    onTestFinished(async () => {
      await removeFolder(root);
    });
    const databasePath = join(root, "rerail.sqlite");
    startTestRepository(root, databasePath);
    const lines: string[] = [];
    const service = await startEngineService({
      socketPath: testEngineEndpoint(root),
      storageRoot: join(root, "state"),
      databasePath,
      embedder: testEmbedder,
      timingLog: line => lines.push(line),
    });
    onTestFinished(async () => {
      await service.close();
    });
    const configuration = { storageRoot: join(root, "state"), modelPath: resolve("model"), databasePath, workspaceRoot: root };
    await service.ingest({ kind: "session-start", eventId: "start", session: { host: "claude-code", sessionId: SESSION, cwd: root } }, configuration);
    await vi.waitFor(() => expect(lines).toContainEqual(expect.stringMatching(/^rerail: code-rule evaluator of session slow-hooks opened in \d+ ms\n$/u)), { timeout: 4_000 });
  });
});
