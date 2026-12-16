import { mkdir, mkdtemp, realpath, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { CodeRuleBridge, type AdapterEvent, type CodeRuleAuditor, type CodeRuleViolation, type RerailHost } from "../../../src/engine/index.js";
import { RerailRuntime } from "../../../src/runtime/runtime.js";
import { testEmbedder } from "../../support/hook-events.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { editSteer } from "../../support/steers.js";

const tempDirs: string[] = [];

afterEach(async () => {
  vi.useRealTimers();
  vi.restoreAllMocks();
  while (tempDirs.length > 0) await removeFolder(tempDirs.pop()!);
});

function badViolation(path: string): CodeRuleViolation {
  return {
    id: `v:${path}`,
    ruleId: "test:no-bad",
    clauseId: "no-bad",
    code: "NO_BAD",
    message: "Do not write bad.",
    path,
    mode: "steer",
    span: { startByte: 0, endByte: 3, startLine: 0, startColumn: 0, endLine: 0, endColumn: 3 },
    captures: {},
    variables: {},
  };
}

function renderFinding(path: string): string {
  return editSteer("test:no-bad", `Do not write bad in ${path}.`);
}

async function createStopHarness(host: RerailHost, options: { unwaited?: boolean } = {}) {
  const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-stop-budget-")));
  tempDirs.push(root);
  const work = join(root, "work");
  await mkdir(work);
  await writeFile(join(work, "a.ts"), "export const a = 1;\n");

  const check = Promise.withResolvers<void>();
  const steered = Promise.withResolvers<void>();
  const logBatch = Promise.withResolvers<void>();
  const turnEnded = Promise.withResolvers<void>();
  const unwaitedAsked = Promise.withResolvers<void>();
  const settleModes: Array<"steering" | undefined> = [];
  let unwaitedCalls = 0;
  let lastUnwaitedBudget: number | undefined;
  let turnEndedCount = 0;
  const checks: Promise<void>[] = [];
  const unwaitedChecks: Promise<void>[] = [];
  const logChecks: Promise<void>[] = [];
  let auditor: CodeRuleAuditor | undefined;

  const runtime = new RerailRuntime({
    autostart: false,
    workspaceRoot: work,
    storageRoot: join(root, "sessions"),
    databasePath: join(root, "rerail.sqlite"),
    embedder: testEmbedder,
    createAuditor: ({ steerDelivery }) => (auditor = {
      openWorkspace: async () => undefined,
      acceptsPath: path => path.endsWith(".ts"),
      auditGeneratedEdits: async (sessionId, batch) => {
        if (batch.mode === "log") {
          logChecks.push(logBatch.promise);
          return { revision: batch.revision, disposition: "continue", violations: [], failures: [] };
        }
        const violations = batch.edits.filter(edit => edit.generatedText?.includes("bad")).map(edit => badViolation(edit.path));
        const bucket = options.unwaited === true ? unwaitedChecks : checks;
        bucket.push((async () => {
          await check.promise;
          if (violations.length === 0) return;
          const steer = renderFinding(violations[0]!.path!);
          await steerDelivery.requestSteer(sessionId, "steer", steer, {
            revision: batch.revision,
            scope: batch.edits.map(edit => edit.path),
            ruleIds: ["test:no-bad"],
            rules: [{ id: "test:no-bad", state: "steered" }],
            background: true,
            generatedEdit: { violations, sourceOf: () => undefined },
          });
          steered.resolve();
        })());
        return { revision: batch.revision, disposition: "continue", violations: [], failures: [] };
      },
      settleGeneratedEdits: async only => {
        settleModes.push(only);
        await Promise.all(only === "steering" ? checks : [...checks, ...logChecks]);
      },
      settleUnwaitedChecks: async (budgetMs?: number) => {
        unwaitedCalls += 1;
        lastUnwaitedBudget = budgetMs;
        unwaitedAsked.resolve();
        await Promise.all(unwaitedChecks);
      },
      turnEnded: () => {
        turnEndedCount += 1;
        turnEnded.resolve();
      },
      close: async () => undefined,
    }),
  });

  const session = { host, sessionId: `s-${host}`, cwd: work };
  await runtime.ingest({ kind: "session-start", eventId: "start", session });
  await runtime.codeRulesOpened(session.sessionId);

  const editBad = async (id = "t1", agentId?: string) => {
    const filePath = join(work, "a.ts");
    const content = "export const bad = 1;\n";
    await runtime.ingest({
      kind: "call",
      eventId: `call-${id}`,
      sessionId: session.sessionId,
      session,
      toolCallId: id,
      toolName: "Write",
      input: { file_path: filePath, content },
      effect: { kind: "edit", files: [filePath] },
      ...(agentId === undefined ? {} : { agentId }),
    });
    await writeFile(filePath, content);
    return runtime.ingest({
      kind: "result",
      eventId: `result-${id}`,
      sessionId: session.sessionId,
      session,
      toolCallId: id,
      toolName: "Write",
      output: "ok",
    });
  };

  const queueLogEdit = async () => {
    await auditor!.auditGeneratedEdits(session.sessionId, {
      revision: 0,
      checkpoints: ["edit"],
      mode: "log",
      edits: [{ path: "other.ts", language: "typescript", generatedText: "export const x = 1;\n" }],
    });
  };

  const nextEvent = (eventId: string, kind: "user-prompt" | "call" = "user-prompt", agentId?: string) => {
    const event: AdapterEvent = kind === "user-prompt"
      ? { kind: "user-prompt", eventId, sessionId: session.sessionId, session, text: "next" }
      : { kind: "call", eventId, sessionId: session.sessionId, session, toolCallId: eventId, toolName: "Read", input: {}, effect: { kind: "read" }, ...(agentId === undefined ? {} : { agentId }) };
    return runtime.ingest(event);
  };

  return {
    runtime,
    work,
    session,
    check,
    steered,
    logBatch,
    turnEnded,
    unwaitedAsked,
    settleModes,
    get unwaitedCalls() { return unwaitedCalls; },
    get lastUnwaitedBudget() { return lastUnwaitedBudget; },
    get turnEndedCount() { return turnEndedCount; },
    editBad,
    queueLogEdit,
    nextEvent,
  };
}

/** Waits for `work` while fake timers are frozen, failing fast after `ceilingMs` of real time if a fake timer blocks it. */
function settledWithoutTimers<T>(work: Promise<T>, realSetTimeout: typeof setTimeout, ceilingMs = 500): Promise<{ done: true; value: T } | { done: false }> {
  return new Promise(resolve => {
    const timer = realSetTimeout(() => resolve({ done: false }), ceilingMs);
    void work.then(value => {
      clearTimeout(timer);
      resolve({ done: true, value });
    }, () => {
      clearTimeout(timer);
      resolve({ done: false });
    });
  });
}

describe("Stop waits only for deliverable checks under one end-to-end budget", () => {
  it("does not wait on Codex Stop, keeps the ordered checkpoint, and delivers findings at the next event", async () => {
    const h = await createStopHarness("codex", { unwaited: true });
    const realSetTimeout = globalThis.setTimeout;
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    let stopPromise: Promise<readonly unknown[]> | undefined;
    try {
      const resultDeliveries = await h.editBad("t1");
      expect(resultDeliveries).toEqual([]);

      stopPromise = h.runtime.ingest({
        kind: "turn-end",
        eventId: `${h.session.sessionId}:turn:t1`,
        sessionId: h.session.sessionId,
        session: h.session,
        text: "Done.",
      });

      const outcome = await settledWithoutTimers(stopPromise, realSetTimeout);
      expect(outcome).toEqual({ done: true, value: [] });
      expect(h.settleModes).toEqual(["steering"]);
      expect(h.unwaitedCalls).toBe(0);

      vi.useRealTimers();
      await h.turnEnded.promise;
      expect(h.turnEndedCount).toBe(1);

      h.check.resolve();
      await h.steered.promise;
      const next = await h.nextEvent("next-prompt", "user-prompt");
      expect(next).toHaveLength(1);
      expect(next[0]!.content).toContain("Do not write bad");
      expect(await h.nextEvent("after-prompt", "user-prompt")).toEqual([]);
    } finally {
      vi.useRealTimers();
      h.check.resolve();
      h.logBatch.resolve();
      await stopPromise?.catch(() => undefined);
      await h.runtime.dispose();
    }
  });

  it.each([
    {
      name: "Claude Code continued Stop (stop_hook_active: true)",
      event: (session: { host: RerailHost; sessionId: string; cwd: string }): AdapterEvent => ({
        kind: "turn-end", eventId: `${session.sessionId}:turn:p1:continued:abcdef0123456789`, sessionId: session.sessionId, session, text: "Done.",
      }),
      agentId: undefined,
    },
    {
      name: "Claude Code StopFailure",
      event: (session: { host: RerailHost; sessionId: string; cwd: string }): AdapterEvent => ({
        kind: "turn-end", eventId: `${session.sessionId}:turn-failure:p1`, sessionId: session.sessionId, session, text: "",
      }),
      agentId: undefined,
    },
    {
      name: "Claude Code continued SubagentStop (stop_hook_active: true)",
      event: (session: { host: RerailHost; sessionId: string; cwd: string }): AdapterEvent => ({
        kind: "agent-stop", eventId: `${session.sessionId}:agent-stop:agent-1:p1:continued:abcdef0123456789`, sessionId: session.sessionId, session, agentId: "agent-1",
      }),
      agentId: "agent-1",
    },
  ])("does not wait on $name and delivers unfinished findings at the next event", async ({ event, agentId }) => {
    const h = await createStopHarness("claude-code", { unwaited: true });
    const realSetTimeout = globalThis.setTimeout;
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    let stopping: Promise<readonly unknown[]> | undefined;
    try {
      await h.editBad("t1", agentId);
      stopping = h.runtime.ingest(event(h.session));
      const outcome = await settledWithoutTimers(stopping, realSetTimeout);
      expect(outcome).toEqual({ done: true, value: [] });
      expect(h.unwaitedCalls).toBe(0);

      vi.useRealTimers();
      h.check.resolve();
      await h.steered.promise;
      const next = await h.nextEvent("next-call", "call", agentId);
      expect(next).toHaveLength(1);
      expect(next[0]!.content).toContain("Do not write bad");
    } finally {
      vi.useRealTimers();
      h.check.resolve();
      h.logBatch.resolve();
      await stopping?.catch(() => undefined);
      await h.runtime.dispose();
    }
  });

  it("caps a deliverable Claude Code Stop under its tight budget instead of 15 s, and delivers late findings at the next event", async () => {
    const h = await createStopHarness("claude-code", { unwaited: true });
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    let stopping: Promise<unknown> | undefined;
    try {
      await h.editBad("t1");
      let answered = false;
      stopping = h.runtime.ingest({
        kind: "turn-end",
        eventId: `${h.session.sessionId}:turn:p1`,
        sessionId: h.session.sessionId,
        session: h.session,
        text: "Done.",
      }).then(deliveries => {
        answered = true;
        return deliveries;
      });

      await h.unwaitedAsked.promise;
      await vi.advanceTimersByTimeAsync(49);
      expect(answered).toBe(false);
      await vi.advanceTimersByTimeAsync(1);
      expect(await stopping).toEqual([]);
      expect(answered).toBe(true);
      expect(h.unwaitedCalls).toBe(1);
      expect(h.lastUnwaitedBudget).toBeDefined();
      expect(h.lastUnwaitedBudget!).toBeGreaterThan(0);
      expect(h.lastUnwaitedBudget!).toBeLessThanOrEqual(50);

      vi.useRealTimers();
      h.check.resolve();
      await h.steered.promise;
      const next = await h.nextEvent("next-call", "call");
      expect(next).toHaveLength(1);
      expect(next[0]!.content).toContain("Do not write bad");
    } finally {
      vi.useRealTimers();
      h.check.resolve();
      h.logBatch.resolve();
      await stopping?.catch(() => undefined);
      await h.runtime.dispose();
    }
  });

  it("shares one end-to-end 50 ms budget across the walk and edit-check wait at a deliverable Stop", async () => {
    const h = await createStopHarness("claude-code", { unwaited: true });
    const realCheckpoint = CodeRuleBridge.prototype.checkpoint;
    const walkStarted = Promise.withResolvers<void>();
    const walkGate = Promise.withResolvers<void>();
    vi.spyOn(CodeRuleBridge.prototype, "checkpoint").mockImplementation(async function (this: CodeRuleBridge, kind, options) {
      const response = await realCheckpoint.call(this, kind, options);
      walkStarted.resolve();
      await walkGate.promise;
      return response;
    });
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    let stopping: Promise<unknown> | undefined;
    try {
      await h.editBad("t1");
      let answered = false;
      stopping = h.runtime.ingest({
        kind: "turn-end",
        eventId: `${h.session.sessionId}:turn:p1`,
        sessionId: h.session.sessionId,
        session: h.session,
        text: "Done.",
      }).then(deliveries => {
        answered = true;
        return deliveries;
      });

      await walkStarted.promise;
      // Spend 35 ms of the 50 ms budget during the walk.
      await vi.advanceTimersByTimeAsync(35);
      expect(answered).toBe(false);
      walkGate.resolve();

      await h.unwaitedAsked.promise;
      // Only 15 ms remain for settling unwaited checks, not another 50 ms.
      await vi.advanceTimersByTimeAsync(14);
      expect(answered).toBe(false);
      await vi.advanceTimersByTimeAsync(1);
      expect(await stopping).toEqual([]);
      expect(answered).toBe(true);
    } finally {
      vi.useRealTimers();
      walkGate.resolve();
      h.check.resolve();
      h.logBatch.resolve();
      await stopping?.catch(() => undefined);
      await h.runtime.dispose();
    }
  });

  it("delivers a quick check at a deliverable Claude Code Stop without waiting for queued log-only walk edits", async () => {
    const h = await createStopHarness("claude-code");
    try {
      await h.queueLogEdit();
      const post = h.editBad("t1");
      h.check.resolve();
      expect(await post).toHaveLength(1);

      const stopDeliveries = await h.runtime.ingest({
        kind: "turn-end",
        eventId: `${h.session.sessionId}:turn:p1`,
        sessionId: h.session.sessionId,
        session: h.session,
        text: "Done.",
      });
      expect(stopDeliveries).toEqual([]);
      expect(h.settleModes).toEqual(["steering", "steering"]);
    } finally {
      h.check.resolve();
      h.logBatch.resolve();
      await h.runtime.dispose();
    }
  });

  it("passes preferNoticed on hook Stops but leaves native turn-end checkpoints whole", async () => {
    const calls: Array<{ host: RerailHost; options: unknown }> = [];
    const realCheckpoint = CodeRuleBridge.prototype.checkpoint;
    let currentHost: RerailHost = "claude-code";
    vi.spyOn(CodeRuleBridge.prototype, "checkpoint").mockImplementation(async function (this: CodeRuleBridge, kind, options) {
      calls.push({ host: currentHost, options });
      return await realCheckpoint.call(this, kind, options);
    });
    for (const host of ["claude-code", "codex", "omp"] as const) {
      currentHost = host;
      const h = await createStopHarness(host);
      try {
        await h.runtime.ingest({
          kind: "turn-end",
          eventId: `${h.session.sessionId}:turn:p1`,
          sessionId: h.session.sessionId,
          session: h.session,
          text: "Done.",
        });
      } finally {
        h.check.resolve();
        h.logBatch.resolve();
        await h.runtime.dispose();
      }
    }
    expect(calls).toEqual([
      { host: "claude-code", options: expect.objectContaining({ preferNoticed: true }) },
      { host: "codex", options: expect.objectContaining({ preferNoticed: true, waitMs: 0 }) },
      { host: "omp", options: undefined },
    ]);
  });

  it("delivers an in-flight deferred turn-end finding on the session's next event even when that event arrives immediately after Stop", async () => {
    const h = await createStopHarness("codex");
    const realSetTimeout = globalThis.setTimeout;
    try {
      // Write a file outside an edit tool so the turn-end walk discovers and checks it asynchronously.
      await h.runtime.ingest({ kind: "user-prompt", eventId: "p0", sessionId: h.session.sessionId, session: h.session, text: "start" });
      await writeFile(join(h.work, "a.ts"), "export const bad = 1;\n");

      const stopDeliveries = await h.runtime.ingest({
        kind: "turn-end",
        eventId: `${h.session.sessionId}:turn:t0`,
        sessionId: h.session.sessionId,
        session: h.session,
        text: "Done.",
      });
      // Codex Stop returns immediately without waiting for the walk or edit check.
      expect(stopDeliveries).toEqual([]);

      // Next event arrives immediately while the turn-end edit check is still in flight.
      const nextPromise = h.nextEvent("next-prompt", "user-prompt");
      // Finish the in-flight check shortly after the next event starts.
      realSetTimeout(() => h.check.resolve(), 25);

      const next = await nextPromise;
      expect(next).toHaveLength(1);
      expect(next[0]!.content).toContain("Do not write bad");
    } finally {
      h.check.resolve();
      h.logBatch.resolve();
      await h.runtime.dispose();
    }
  });
});
