import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { describe, expect, it, onTestFinished, vi } from "vitest";
import { ingestEngineEvent, startEngineService } from "../../../src/runtime/engine-service.js";
import { testEngineEndpoint } from "../../support/platform/engine-endpoint.js";
import { testEmbedder } from "../../support/hook-events.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { startTestRepository } from "../../support/started-repository.js";
import { stopHook } from "./support/stop-hook.js";

const SESSION = "slow-hooks";

/**
 * An engine service in a folder of its own that writes its timing lines to `lines`, with a Claude Code session started
 * whose turn's edit checks end only once the test calls `release`. The limits of a slow event are the unit tests'
 * (`hook-event-timing.test.ts`); these check what the service times and when it writes.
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
    root, engine, settling: settling.promise, release: () => checks.resolve(),
    /** The hook-event lines among the timing lines: the runtime's own (an evaluator opening) go to the same log. */
    get lines() {
      return lines.filter(line => line.startsWith("rerail: hook event "));
    },
    stop: () => ingestEngineEvent(engine, { kind: "turn-end", eventId: "stop", sessionId: SESSION, text: "" }),
    prompt: (eventId: string) => ingestEngineEvent(engine, { kind: "user-prompt", eventId, sessionId: SESSION, text: "next" }),
  };
}

describe("an engine service's line for a hook event whose hook disconnected", () => {
  // A hook that timed out said "Kernel request timed out" and the daemon log said nothing of the event (#1042).
  it("names the session, the event and the wait in progress when its hook disconnected", async () => {
    const held = await heldStopService();
    const { giveUp } = await stopHook(held.engine.socketPath, SESSION, held.root);
    await held.settling;
    await giveUp();
    await vi.waitFor(() => expect(held.lines).toHaveLength(1));
    expect(held.lines[0]).toMatch(
      /^rerail: hook event turn-end of session slow-hooks took \d+ ms in the daemon, the hook disconnected before the answer: \d+ ms waiting for edit checks \(in progress\)/u,
    );
  });

  it("writes none for events answered within the limit", async () => {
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
