import { mkdir, mkdtemp, realpath, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it, onTestFinished } from "vitest";
import type { AdapterDelivery, CodeRuleAuditor } from "../../../src/engine/index.js";

type CodeRuleEditBatch = Parameters<CodeRuleAuditor["auditGeneratedEdits"]>[1];
type CodeRuleResponse = Awaited<ReturnType<CodeRuleAuditor["auditGeneratedEdits"]>>;
import { ingestEngineEvent, startEngineService } from "../../../src/runtime/engine-service.js";
import { RerailRuntime } from "../../../src/runtime/runtime.js";
import { testEmbedder } from "../../support/hook-events.js";
import { testEngineEndpoint } from "../../support/platform/engine-endpoint.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { startTestRepository } from "../../support/started-repository.js";

/**
 * Resolves to `"answered"` as soon as `work` settles, or `"blocked"` if `work` stays stalled past `ms`.
 * When `work` does not block behind an open gate, it finishes in a few ms with no real timer wait.
 */
async function answerState(work: Promise<unknown>, ms = 300): Promise<"answered" | "blocked"> {
  let timer: NodeJS.Timeout | undefined;
  const blocked = new Promise<"blocked">(done => {
    timer = setTimeout(() => done("blocked"), ms);
    timer.unref();
  });
  try {
    return await Promise.race([work.then(() => "answered" as const), blocked]);
  } finally {
    clearTimeout(timer);
  }
}

function emptyResponse(revision: number): CodeRuleResponse {
  return { revision, disposition: "continue", violations: [], failures: [] };
}

interface HarnessOptions {
  readonly sessionId?: string;
  readonly steerStrategy?: "message" | "rewind";
  readonly onSettle?: (
    only: "steering" | undefined,
    steer: (content: string, options?: { revision?: number; scope?: string[]; agentId?: string; generated?: boolean }) => Promise<void>,
  ) => Promise<void>;
  readonly onAudit?: (
    batch: CodeRuleEditBatch,
    steer: (content: string, options?: { revision?: number; scope?: string[]; agentId?: string; generated?: boolean }) => Promise<void>,
  ) => Promise<void>;
}

async function openSessionRuntime(options: HarnessOptions = {}) {
  const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-session-order-")));
  onTestFinished(async () => {
    await removeFolder(root);
  });
  const work = join(root, "work");
  await mkdir(work);
  await writeFile(join(work, "a.ts"), "export const a = 1;\n");
  await writeFile(join(work, "b.ts"), "export const b = 1;\n");
  const sessionId = options.sessionId ?? "order-s1";
  const session = { host: "claude-code" as const, sessionId, cwd: work };

  const runtime = new RerailRuntime({
    autostart: false,
    workspaceRoot: work,
    storageRoot: join(root, "sessions"),
    databasePath: join(root, "rerail.sqlite"),
    embedder: testEmbedder,
    createAuditor: ({ steerDelivery }): CodeRuleAuditor => {
      const steer = async (
        content: string,
        steerOptions: { revision?: number; scope?: string[]; agentId?: string; generated?: boolean } = {},
      ) => {
        const revision = steerOptions.revision ?? 0;
        const scope = steerOptions.scope ?? [];
        const generatedEdit = steerOptions.generated === true
          ? { sourceOf: () => undefined, violations: [] }
          : undefined;
        await steerDelivery.requestSteer(sessionId, "steer", content, {
          revision,
          scope,
          ...(steerOptions.agentId === undefined ? {} : { agents: [{ sessionId, agentId: steerOptions.agentId }] }),
          ...(generatedEdit === undefined ? {} : { generatedEdit }),
        });
      };
      return {
        openWorkspace: async () => undefined,
        acceptsPath: () => true,
        auditGeneratedEdits: async (_sid, batch) => {
          await options.onAudit?.(batch, steer);
          return emptyResponse(batch.revision);
        },
        settleGeneratedEdits: async only => {
          await options.onSettle?.(only, steer);
        },
        close: async () => undefined,
      };
    },
  });
  onTestFinished(async () => {
    await runtime.dispose();
  });

  await runtime.ingest({ kind: "session-start", eventId: "start", session });
  await runtime.codeRulesOpened(sessionId);
  return { root, work, sessionId, session, runtime };
}

describe("session event ordering", () => {
  it("lets later events of the same session answer while Stop waits on edit checks, and still delivers Stop's finding", async () => {
    const settling = Promise.withResolvers<void>();
    const gate = Promise.withResolvers<void>();
    let stopSettleCount = 0;

    const { runtime, session, sessionId, work } = await openSessionRuntime({
      onSettle: async (only, steer) => {
        if (only !== undefined || stopSettleCount++ > 0) return;
        settling.resolve();
        await gate.promise;
        await steer("turn-0 finding");
      },
    });
    onTestFinished(() => gate.resolve());

    let stopAnswer: readonly AdapterDelivery[] | undefined;
    const stopPromise = runtime.ingest({ kind: "turn-end", eventId: "stop-0", sessionId, session, text: "" }).then(d => {
      stopAnswer = d;
      return d;
    });
    await settling.promise;

    // While Stop waits on edit checks, a subagent PreToolUse, a main Read Pre/PostToolUse, and the next prompt all answer without waiting.
    const subCall = runtime.ingest({
      kind: "call",
      eventId: "sub-call",
      sessionId,
      session,
      agentId: "sub-1",
      toolCallId: "tc-sub-1",
      toolName: "Read",
      input: { file_path: join(work, "a.ts") },
      effect: { kind: "read" },
    });
    const subResult = runtime.ingest({
      kind: "result",
      eventId: "sub-result",
      sessionId,
      session,
      toolCallId: "tc-sub-1",
      toolName: "Read",
      output: "ok",
    });
    const readCall = runtime.ingest({
      kind: "call",
      eventId: "read-call",
      sessionId,
      session,
      toolCallId: "tc-read-1",
      toolName: "Read",
      input: { file_path: join(work, "a.ts") },
      effect: { kind: "read" },
    });
    const readResult = runtime.ingest({
      kind: "result",
      eventId: "read-result",
      sessionId,
      session,
      toolCallId: "tc-read-1",
      toolName: "Read",
      output: "ok",
    });
    const prompt = runtime.ingest({
      kind: "user-prompt",
      eventId: "prompt-1",
      sessionId,
      session,
      text: "next turn",
    });

    const laterAnswers = Promise.all([subCall, subResult, readCall, readResult, prompt]);
    onTestFinished(async () => {
      gate.resolve();
      await Promise.allSettled([stopPromise, laterAnswers]);
    });

    expect(await answerState(laterAnswers)).toBe("answered");
    expect(stopAnswer).toBeUndefined();
    expect(await laterAnswers).toEqual([[], [], [], [], []]);
    // With all tool calls finished, only Stop's out-of-lane wait remains; an idle close still treats the session as owing.
    expect(await runtime.closeIdleSession(sessionId)).toEqual({ kind: "owing" });

    gate.resolve();
    const stopDeliveries = await stopPromise;
    expect(stopDeliveries.map(d => d.content)).toEqual(["turn-0 finding"]);
    // Delivered once: the session's next event receives no duplicate.
    expect(await runtime.ingest({ kind: "user-prompt", eventId: "prompt-2", sessionId, session, text: "after" })).toEqual([]);
  });

  it("lets a Read PostToolUse and later PreToolUse answer while an Edit PostToolUse waits on its edit check, keeping Edit's own steer", async () => {
    const editSettling = Promise.withResolvers<void>();
    const editGate = Promise.withResolvers<void>();
    let editRevision = 0;

    const { runtime, session, sessionId, work } = await openSessionRuntime({
      onAudit: async batch => {
        editRevision = batch.revision;
      },
      onSettle: async (only, steer) => {
        if (only !== "steering") return;
        editSettling.resolve();
        await editGate.promise;
        await steer("edit-1 finding", { revision: editRevision, scope: ["a.ts"], generated: true });
      },
    });
    onTestFinished(() => editGate.resolve());

    const editPath = join(work, "a.ts");
    await runtime.ingest({
      kind: "call",
      eventId: "edit-call-1",
      sessionId,
      session,
      toolCallId: "tc-edit-1",
      toolName: "Edit",
      input: { file_path: editPath },
      effect: { kind: "edit", files: [editPath] },
    });
    await writeFile(editPath, "export const a = 2;\n");

    let editResultDeliveries: readonly AdapterDelivery[] | undefined;
    const editResultPromise = runtime.ingest({
      kind: "result",
      eventId: "edit-result-1",
      sessionId,
      session,
      toolCallId: "tc-edit-1",
      toolName: "Edit",
      output: "ok",
    }).then(d => {
      editResultDeliveries = d;
      return d;
    });
    await editSettling.promise;

    // A Read call + Read result arrive while the Edit result is still waiting for its edit check.
    const readFlow = (async () => {
      const c = await runtime.ingest({
        kind: "call",
        eventId: "read-call-2",
        sessionId,
        session,
        toolCallId: "tc-read-2",
        toolName: "Read",
        input: { file_path: join(work, "b.ts") },
        effect: { kind: "read" },
      });
      const r = await runtime.ingest({
        kind: "result",
        eventId: "read-result-2",
        sessionId,
        session,
        toolCallId: "tc-read-2",
        toolName: "Read",
        output: "ok",
      });
      return [c, r];
    })();
    onTestFinished(async () => {
      editGate.resolve();
      await Promise.allSettled([editResultPromise, readFlow]);
    });

    expect(await answerState(readFlow)).toBe("answered");
    expect(editResultDeliveries).toBeUndefined();
    expect(await readFlow).toEqual([[], []]);

    editGate.resolve();
    const deliveries = await editResultPromise;
    expect(deliveries.map(d => ({ content: d.content, toolCallId: d.toolCallId }))).toEqual([
      { content: "edit-1 finding", toolCallId: "tc-edit-1" },
    ]);
  });

  it("does not let an unchecked Read PostToolUse wait for an edit check", async () => {
    let settleCalls = 0;
    const { runtime, session, sessionId, work } = await openSessionRuntime({
      onSettle: async () => {
        settleCalls += 1;
      },
    });

    await runtime.ingest({
      kind: "call",
      eventId: "read-only-call",
      sessionId,
      session,
      toolCallId: "tc-read-only",
      toolName: "Read",
      input: { file_path: join(work, "a.ts") },
      effect: { kind: "read" },
    });
    await runtime.ingest({
      kind: "result",
      eventId: "read-only-result",
      sessionId,
      session,
      toolCallId: "tc-read-only",
      toolName: "Read",
      output: "ok",
    });

    expect(settleCalls).toBe(0);
  });

  it("does not let a concurrent Read steal an Edit result's reserved steer while Edit's result window is open", async () => {
    const editSettling = Promise.withResolvers<void>();
    const steerPosted = Promise.withResolvers<void>();
    const finishSettle = Promise.withResolvers<void>();
    let editRevision = 0;

    const { runtime, session, sessionId, work } = await openSessionRuntime({
      onAudit: async batch => {
        editRevision = batch.revision;
      },
      onSettle: async (only, steer) => {
        if (only !== "steering") return;
        editSettling.resolve();
        await steer("reserved edit steer", { revision: editRevision, scope: ["a.ts"], generated: true });
        steerPosted.resolve();
        await finishSettle.promise;
      },
    });
    onTestFinished(() => finishSettle.resolve());

    const editPath = join(work, "a.ts");
    await runtime.ingest({
      kind: "call",
      eventId: "edit-call-r",
      sessionId,
      session,
      toolCallId: "tc-edit-r",
      toolName: "Edit",
      input: { file_path: editPath },
      effect: { kind: "edit", files: [editPath] },
    });
    await writeFile(editPath, "export const a = 3;\n");

    const editResultPromise = runtime.ingest({
      kind: "result",
      eventId: "edit-result-r",
      sessionId,
      session,
      toolCallId: "tc-edit-r",
      toolName: "Edit",
      output: "ok",
    });
    await editSettling.promise;
    await steerPosted.promise;

    // Even after the steer is placed into pendingSteers, a concurrent Read must NOT steal Edit's reserved steer.
    const readPromise = runtime.ingest({
      kind: "call",
      eventId: "read-during-window",
      sessionId,
      session,
      toolCallId: "tc-read-w",
      toolName: "Read",
      input: { file_path: join(work, "b.ts") },
      effect: { kind: "read" },
    });
    onTestFinished(async () => {
      finishSettle.resolve();
      await Promise.allSettled([editResultPromise, readPromise]);
    });
    expect(await answerState(readPromise)).toBe("answered");
    expect(await readPromise).toEqual([]);

    finishSettle.resolve();
    const editDeliveries = await editResultPromise;
    expect(editDeliveries.map(d => ({ content: d.content, toolCallId: d.toolCallId }))).toEqual([
      { content: "reserved edit steer", toolCallId: "tc-edit-r" },
    ]);
  });

  it("does not advance yieldRevision past a later turn's edit when an earlier Stop finishes late", async () => {
    const stop0Settling = Promise.withResolvers<void>();
    const stop0Gate = Promise.withResolvers<void>();
    const stop1Settling = Promise.withResolvers<void>();
    const stop1Gate = Promise.withResolvers<void>();
    let latestRevision = 0;
    let stopCount = 0;

    const freshSteer = "Rerail found 1 problem in your last edit:\n- b.ts:1:1 — fix it";
    const { runtime, session, sessionId, work } = await openSessionRuntime({
      onAudit: async batch => {
        latestRevision = batch.revision;
      },
      onSettle: async (only, steer) => {
        if (only === "steering") return;
        const turn = stopCount++;
        if (turn === 0) {
          stop0Settling.resolve();
          await stop0Gate.promise;
        } else if (turn === 1) {
          stop1Settling.resolve();
          await stop1Gate.promise;
          await steer(freshSteer, { revision: latestRevision, scope: ["b.ts"], generated: true });
        }
      },
    });
    onTestFinished(() => {
      stop0Gate.resolve();
      stop1Gate.resolve();
    });

    // Turn 0 Stop begins waiting.
    const stop0 = runtime.ingest({ kind: "turn-end", eventId: "stop-t0", sessionId, session, text: "" });
    await stop0Settling.promise;

    // Turn 1 begins and edits b.ts while Turn 0's Stop is still waiting.
    const bPath = join(work, "b.ts");
    const turn1Call = runtime.ingest({
      kind: "call",
      eventId: "edit-t1-call",
      sessionId,
      session,
      toolCallId: "tc-t1-edit",
      toolName: "Edit",
      input: { file_path: bPath },
      effect: { kind: "edit", files: [bPath] },
    });
    onTestFinished(async () => {
      stop0Gate.resolve();
      stop1Gate.resolve();
      await Promise.allSettled([stop0, turn1Call]);
    });
    expect(await answerState(turn1Call)).toBe("answered");
    await turn1Call;
    await writeFile(bPath, "export const b = 2;\n");
    await runtime.ingest({
      kind: "result",
      eventId: "edit-t1-result",
      sessionId,
      session,
      toolCallId: "tc-t1-edit",
      toolName: "Edit",
      output: "ok",
    });

    // Turn 0's Stop finishes AFTER Turn 1's edit raised codeRuleRevision.
    stop0Gate.resolve();
    await stop0;

    // Turn 1's own Stop waits for Turn 1's edit check; the steer must keep its fresh edit lead, not the late lead.
    const stop1 = runtime.ingest({ kind: "turn-end", eventId: "stop-t1", sessionId, session, text: "" });
    onTestFinished(async () => {
      stop1Gate.resolve();
      await Promise.allSettled([stop1]);
    });
    await stop1Settling.promise;
    stop1Gate.resolve();
    const stop1Deliveries = await stop1;
    expect(stop1Deliveries.map(d => d.content)).toEqual([freshSteer]);
  });

  it("aborts an in-flight Stop wait cleanly when SessionEnd arrives", async () => {
    const settling = Promise.withResolvers<void>();
    const neverEnding = Promise.withResolvers<void>();

    const { runtime, session, sessionId } = await openSessionRuntime({
      onSettle: async only => {
        if (only !== undefined) return;
        settling.resolve();
        await neverEnding.promise;
      },
    });
    onTestFinished(() => neverEnding.resolve());

    const stopPromise = runtime.ingest({ kind: "turn-end", eventId: "stop-before-end", sessionId, session, text: "" });
    await settling.promise;

    // SessionEnd must not block behind Stop's open wait, and must end the session cleanly.
    const endPromise = runtime.ingest({ kind: "session-end", eventId: "end-now", sessionId, session });
    onTestFinished(async () => {
      neverEnding.resolve();
      await Promise.allSettled([stopPromise, endPromise]);
    });

    expect(await answerState(Promise.all([endPromise, stopPromise]))).toBe("answered");
    expect(await endPromise).toEqual([]);
    expect(await stopPromise).toEqual([]);
  });

  it("over EngineService, lets later events of the same session answer while Stop waits on edit checks", async () => {
    const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-es-order-")));
    const work = join(root, "work");
    await mkdir(work);
    await writeFile(join(work, "a.ts"), "export const a = 1;\n");
    const socketPath = testEngineEndpoint(root);
    const engine = { socketPath };
    const databasePath = join(root, "rerail.sqlite");
    startTestRepository(work, databasePath);

    const settling = Promise.withResolvers<void>();
    const gate = Promise.withResolvers<void>();
    let stopSettleCount = 0;

    const service = await startEngineService({
      socketPath,
      storageRoot: join(root, "state"),
      databasePath,
      workspaceRoot: work,
      embedder: testEmbedder,
      createAuditor: ({ steerDelivery }) => ({
        openWorkspace: async () => undefined,
        acceptsPath: () => true,
        auditGeneratedEdits: async (_sid, batch) => emptyResponse(batch.revision),
        settleGeneratedEdits: async only => {
          if (only !== undefined || stopSettleCount++ > 0) return;
          settling.resolve();
          await gate.promise;
          await steerDelivery.requestSteer("es-s1", "steer", "socket stop finding", { revision: 0, scope: [] });
        },
        close: async () => undefined,
      }),
    });
    onTestFinished(async () => {
      gate.resolve();
      await service.close();
      await removeFolder(root);
    });

    const session = { host: "claude-code" as const, sessionId: "es-s1", cwd: work };
    await ingestEngineEvent(engine, { kind: "session-start", eventId: "es-start", session });

    // Trigger Stop and wait until it is inside settleGeneratedEdits.
    let stopDone = false;
    const stopPromise = ingestEngineEvent(engine, { kind: "turn-end", eventId: "es-stop", sessionId: "es-s1", session, text: "" }).then(d => {
      stopDone = true;
      return d;
    });
    await settling.promise;

    // Later events of the SAME session over the real engine socket must answer without waiting behind Stop.
    const laterWork = (async () => {
      const laterPrompt = await ingestEngineEvent(engine, {
        kind: "user-prompt",
        eventId: "es-prompt",
        sessionId: "es-s1",
        session,
        text: "while stop waits",
      });
      const laterReadCall = await ingestEngineEvent(engine, {
        kind: "call",
        eventId: "es-read-call",
        sessionId: "es-s1",
        session,
        toolCallId: "es-tc-1",
        toolName: "Read",
        input: { file_path: join(work, "a.ts") },
        effect: { kind: "read" },
      });
      const laterReadResult = await ingestEngineEvent(engine, {
        kind: "result",
        eventId: "es-read-result",
        sessionId: "es-s1",
        session,
        toolCallId: "es-tc-1",
        toolName: "Read",
        output: "ok",
      });
      return { laterPrompt, laterReadCall, laterReadResult };
    })();
    onTestFinished(async () => {
      gate.resolve();
      await Promise.allSettled([stopPromise, laterWork]);
    });

    expect(await answerState(laterWork)).toBe("answered");
    expect(stopDone).toBe(false);
    const { laterPrompt, laterReadCall, laterReadResult } = await laterWork;
    expect(laterPrompt).toEqual([]);
    expect(laterReadCall).toEqual([]);
    expect(laterReadResult).toEqual([]);

    gate.resolve();
    const stopDeliveries = await stopPromise;
    expect(stopDeliveries.map(d => d.content)).toEqual(["socket stop finding"]);
  });

  it("lets concurrent Read PreToolUse and PostToolUse answer while an Edit PostToolUse runs auditGeneratedEdits, keeping Edit's own steer", async () => {
    const auditing = Promise.withResolvers<void>();
    const auditGate = Promise.withResolvers<void>();

    const { runtime, session, sessionId, work } = await openSessionRuntime({
      onAudit: async (batch, steer) => {
        auditing.resolve();
        await auditGate.promise;
        await steer("edit-audit finding", { revision: batch.revision, scope: ["a.ts"], generated: true });
      },
    });
    onTestFinished(() => auditGate.resolve());

    const editPath = join(work, "a.ts");
    await runtime.ingest({
      kind: "call",
      eventId: "edit-audit-call",
      sessionId,
      session,
      toolCallId: "tc-edit-audit",
      toolName: "Edit",
      input: { file_path: editPath },
      effect: { kind: "edit", files: [editPath] },
    });
    await writeFile(editPath, "export const a = 42;\n");

    let editDone = false;
    const editResultPromise = runtime.ingest({
      kind: "result",
      eventId: "edit-audit-result",
      sessionId,
      session,
      toolCallId: "tc-edit-audit",
      toolName: "Edit",
      output: "ok",
    }).then(d => {
      editDone = true;
      return d;
    });
    await auditing.promise;

    const readFlow = (async () => {
      const c = await runtime.ingest({
        kind: "call",
        eventId: "read-during-audit-call",
        sessionId,
        session,
        toolCallId: "tc-read-during-audit",
        toolName: "Read",
        input: { file_path: join(work, "b.ts") },
        effect: { kind: "read" },
      });
      const r = await runtime.ingest({
        kind: "result",
        eventId: "read-during-audit-result",
        sessionId,
        session,
        toolCallId: "tc-read-during-audit",
        toolName: "Read",
        output: "ok",
      });
      return [c, r];
    })();
    onTestFinished(async () => {
      auditGate.resolve();
      await Promise.allSettled([editResultPromise, readFlow]);
    });

    expect(await answerState(readFlow)).toBe("answered");
    expect(editDone).toBe(false);
    expect(await readFlow).toEqual([[], []]);

    auditGate.resolve();
    const deliveries = await editResultPromise;
    expect(deliveries.map(d => ({ content: d.content, toolCallId: d.toolCallId }))).toEqual([
      { content: "edit-audit finding", toolCallId: "tc-edit-audit" },
    ]);
  });

  it("over EngineService, lets Read PreToolUse and PostToolUse answer while an Edit PostToolUse runs auditGeneratedEdits", async () => {
    const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-es-edit-order-")));
    const work = join(root, "work");
    await mkdir(work);
    await writeFile(join(work, "a.ts"), "export const a = 1;\n");
    await writeFile(join(work, "b.ts"), "export const b = 1;\n");
    const socketPath = testEngineEndpoint(root);
    const engine = { socketPath };
    const databasePath = join(root, "rerail.sqlite");
    startTestRepository(work, databasePath);

    const auditing = Promise.withResolvers<void>();
    const auditGate = Promise.withResolvers<void>();

    const service = await startEngineService({
      socketPath,
      storageRoot: join(root, "state"),
      databasePath,
      workspaceRoot: work,
      embedder: testEmbedder,
      createAuditor: ({ steerDelivery }) => ({
        openWorkspace: async () => undefined,
        acceptsPath: () => true,
        auditGeneratedEdits: async (sid, batch) => {
          auditing.resolve();
          await auditGate.promise;
          await steerDelivery.requestSteer(sid, "steer", "socket edit audit finding", {
            revision: batch.revision,
            scope: ["a.ts"],
            generatedEdit: { sourceOf: () => undefined, violations: [] },
          });
          return emptyResponse(batch.revision);
        },
        close: async () => undefined,
      }),
    });
    onTestFinished(async () => {
      auditGate.resolve();
      await service.close();
      await removeFolder(root);
    });

    const session = { host: "claude-code" as const, sessionId: "es-edit-s1", cwd: work };
    await ingestEngineEvent(engine, { kind: "session-start", eventId: "es-e-start", session });
    const editPath = join(work, "a.ts");
    await ingestEngineEvent(engine, {
      kind: "call",
      eventId: "es-e-call",
      sessionId: "es-edit-s1",
      session,
      toolCallId: "es-tc-edit",
      toolName: "Edit",
      input: { file_path: editPath },
      effect: { kind: "edit", files: [editPath] },
    });
    await writeFile(editPath, "export const a = 99;\n");

    let editDone = false;
    const editResultPromise = ingestEngineEvent(engine, {
      kind: "result",
      eventId: "es-e-result",
      sessionId: "es-edit-s1",
      session,
      toolCallId: "es-tc-edit",
      toolName: "Edit",
      output: "ok",
    }).then(d => {
      editDone = true;
      return d;
    });
    await auditing.promise;

    const readFlow = (async () => {
      const c = await ingestEngineEvent(engine, {
        kind: "call",
        eventId: "es-r-call",
        sessionId: "es-edit-s1",
        session,
        toolCallId: "es-tc-read",
        toolName: "Read",
        input: { file_path: join(work, "b.ts") },
        effect: { kind: "read" },
      });
      const r = await ingestEngineEvent(engine, {
        kind: "result",
        eventId: "es-r-result",
        sessionId: "es-edit-s1",
        session,
        toolCallId: "es-tc-read",
        toolName: "Read",
        output: "ok",
      });
      return [c, r];
    })();
    onTestFinished(async () => {
      auditGate.resolve();
      await Promise.allSettled([editResultPromise, readFlow]);
    });

    expect(await answerState(readFlow)).toBe("answered");
    expect(editDone).toBe(false);
    expect(await readFlow).toEqual([[], []]);

    auditGate.resolve();
    const deliveries = await editResultPromise;
    expect(deliveries.map(d => ({ content: d.content, toolCallId: d.toolCallId }))).toEqual([
      { content: "socket edit audit finding", toolCallId: "es-tc-edit" },
    ]);
  });
});
