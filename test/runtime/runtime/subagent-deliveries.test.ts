import { mkdtemp, realpath } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { CodeRuleBridge, type AdapterDelivery, type AdapterEvent, type RuleSteerDelivery } from "../../../src/engine/index.js";
import { RerailRuntime } from "../../../src/runtime/runtime.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

// A change goes to the agent that made it: a Claude Code subagent's steer reaches that subagent at its own next call,
// its call's result or its SubagentStop, and never the agent that dispatched it.

const SESSION = "subagent-deliveries";
const SUB = "agent-a";

const directories: string[] = [];
afterEach(async () => {
  vi.restoreAllMocks();
  await Promise.all(directories.splice(0).map(async path => await removeFolder(path)));
});

/**
 * A Claude Code session whose auditor steers only when the test asks (`steer`), and whose bridge says the change a
 * steer's sources came from is the agents `owners` names for them (`agentsOf`): the session's own for a source it does
 * not name.
 */
async function session(owners: Readonly<Record<string, readonly (string | undefined)[]>>) {
  const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-subagent-deliveries-")));
  directories.push(root);
  vi.spyOn(CodeRuleBridge.prototype, "agentsOf").mockImplementation(paths => [...new Set(paths.flatMap(path => owners[path] ?? []))]);
  let delivery: RuleSteerDelivery | undefined;
  const runtime = new RerailRuntime({
    autostart: false,
    workspaceRoot: root,
    storageRoot: join(root, "sessions"),
    databasePath: join(root, "rerail.sqlite"),
    embedder: {
      fingerprint: () => ({ modelId: "test", revision: "1", dimensions: 2, weightsSha256: "test", tokenizerSha256: "test", kernelFormatVersion: 1 }),
      embed: async texts => texts.map(() => new Float32Array([1, 0])),
    },
    createAuditor: ({ steerDelivery }) => {
      delivery = steerDelivery;
      return {
        openWorkspace: async () => undefined,
        acceptsPath: () => true,
        auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue", violations: [], failures: [] }),
        close: async () => undefined,
      };
    },
  });
  await runtime.ingest({ kind: "session-start", eventId: "start", session: { host: "claude-code", sessionId: SESSION, cwd: root } });
  await runtime.codeRulesOpened(SESSION);
  await runtime.ingest({ kind: "turn-end", eventId: "baseline", sessionId: SESSION, text: "" });
  let events = 0;
  const id = (kind: string) => `${kind}-${++events}`;
  return {
    runtime,
    steer: async (content: string, path: string) => await delivery!.requestSteer(SESSION, "steer", content, { revision: 0, scope: [path] }),
    answer: async (event: AdapterEvent) => (await runtime.ingest(event)).map(({ content, agentId }: AdapterDelivery) => ({ content, agentId })),
    call: (toolCallId: string, agentId?: string): AdapterEvent => ({
      kind: "call", eventId: id("call"), sessionId: SESSION, toolCallId, toolName: "Read", input: {}, effect: { kind: "read" },
      ...(agentId === undefined ? {} : { agentId }),
    }),
    result: (toolCallId: string): AdapterEvent => ({ kind: "result", eventId: id("result"), sessionId: SESSION, toolCallId, toolName: "Read", output: "" }),
    stop: (): AdapterEvent => ({ kind: "turn-end", eventId: id("stop"), sessionId: SESSION, text: "" }),
    agentStop: (agentId: string): AdapterEvent => ({ kind: "agent-stop", eventId: id("agent-stop"), sessionId: SESSION, agentId }),
  };
}

describe("a steer for a subagent", () => {
  it("is not in the session's own agent's answers, and reaches the subagent at its next call", async () => {
    const { runtime, steer, answer, call, stop } = await session({ "sub.ts": [SUB] });
    try {
      expect(await steer("Fix sub.ts", "sub.ts")).toBe("queued");
      expect(await steer("Fix main.ts", "main.ts")).toBe("queued");

      expect(await answer(call("main-read"))).toEqual([{ content: "Fix main.ts", agentId: undefined }]);
      // The main agent's stop does not carry it either: it stays queued for the subagent.
      expect(await answer(stop())).toEqual([]);

      expect(await answer(call("sub-read", SUB))).toEqual([{ content: "Fix sub.ts", agentId: SUB }]);
      // Handed out once.
      expect(await answer(call("sub-read-2", SUB))).toEqual([]);
    } finally {
      await runtime.dispose();
    }
  }, 30_000);

  it("rides the result of the subagent's call, not the result of the main agent's", async () => {
    const { runtime, steer, answer, call, result } = await session({ "sub.ts": [SUB] });
    try {
      expect(await answer(call("main-read"))).toEqual([]);
      expect(await answer(call("sub-read", SUB))).toEqual([]);
      expect(await steer("Fix sub.ts", "sub.ts")).toBe("queued");

      expect(await answer(result("main-read"))).toEqual([]);
      expect(await answer(result("sub-read"))).toEqual([{ content: "Fix sub.ts", agentId: SUB }]);
    } finally {
      await runtime.dispose();
    }
  }, 30_000);

  it("reaches the subagent at its stop, and no other subagent's stop", async () => {
    const { runtime, steer, answer, agentStop } = await session({ "sub.ts": [SUB] });
    try {
      expect(await steer("Fix sub.ts", "sub.ts")).toBe("queued");

      expect(await answer(agentStop("agent-b"))).toEqual([]);
      expect(await answer(agentStop(SUB))).toEqual([{ content: "Fix sub.ts", agentId: SUB }]);
    } finally {
      await runtime.dispose();
    }
  }, 30_000);

  it("goes to each agent whose change its sources came from, once each", async () => {
    const { runtime, steer, answer, call, stop } = await session({ "shared.ts": [SUB, undefined] });
    try {
      expect(await steer("Fix shared.ts", "shared.ts")).toBe("queued");

      expect(await answer(stop())).toEqual([{ content: "Fix shared.ts", agentId: undefined }]);
      expect(await answer(call("sub-read", SUB))).toEqual([{ content: "Fix shared.ts", agentId: SUB }]);
      expect(await answer(call("main-read"))).toEqual([]);
    } finally {
      await runtime.dispose();
    }
  }, 30_000);
});
